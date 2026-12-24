//! What the app does with a file it can't read, and what it says of one it can.

#![allow(
    clippy::panic,
    clippy::panic_in_result_fn,
    reason = "a test fails by panicking"
)]

use app_engine::{Design, FileFormat, NoteKind, Problem};

type Failure = Box<dyn std::error::Error>;

const LEVEL_1: &[u8] = include_bytes!("../../../validation/fixtures/ork/guides/level-1.ork");
const QUIRKS: &[u8] = include_bytes!("../../../validation/fixtures/ork/loft-demo/demo-quirks.ork");
const NO_CURVE: &[u8] = include_bytes!("../../../validation/fixtures/ork/guides/no-curve.ork");

/// The problem a file gives, checked for its three parts.
fn problem(name: &str, bytes: &[u8]) -> Problem {
    match Design::open(name, bytes) {
        Ok(design) => panic!("{name} opened: {:?}", design.opened()),
        Err(problem) => {
            assert!(
                problem.what.contains(name),
                "{problem:?} doesn't name {name}"
            );
            assert!(
                !problem.why.is_empty() && !problem.why.ends_with('.'),
                "{problem:?}"
            );
            assert!(
                problem.why.starts_with(|c: char| !c.is_lowercase()),
                "{problem:?}"
            );
            assert!(problem.fix.ends_with('.'), "{problem:?}");
            problem
        }
    }
}

#[test]
fn a_damaged_file_says_what_happened_why_and_what_to_do() {
    // Cut short at every kind of place a copy or a download stops.
    for length in [0, 1, 100, LEVEL_1.len() / 2, LEVEL_1.len() - 3] {
        let half = LEVEL_1.get(..length).unwrap_or_default();
        assert!(
            problem("half.ork", half).fix.contains("OpenRocket"),
            "{length}"
        );
    }
    problem("noise.ork", &[0xA5; 4096]);
    problem("noise.hpr", &[0xA5; 4096]);
    problem("noise.hprz", &[0xA5; 4096]);
    problem("empty.hpr", b"");
}

#[test]
fn another_kind_of_file_is_named_and_not_guessed_at() {
    for name in ["flight.csv", "design.rkt", "notes", "level-1.ork.txt"] {
        assert!(problem(name, LEVEL_1).why.contains(".hprz"), "{name}");
    }
}

#[test]
fn a_file_is_shown_by_its_own_name_and_never_by_its_folder() -> Result<(), Failure> {
    for path in [
        "/one/two/level-1.ork",
        "C:\\one\\level-1.ork",
        "level-1.ork",
        "LEVEL-1.ORK",
    ] {
        let design = Design::open(path, LEVEL_1)?;
        assert!(
            design
                .opened()
                .file_name
                .eq_ignore_ascii_case("level-1.ork"),
            "{path}"
        );
        assert_eq!(design.opened().format, FileFormat::Ork);
    }
    Ok(())
}

#[test]
fn a_name_of_thousands_of_characters_is_cut_short_and_says_so() -> Result<(), Failure> {
    let name = "é".repeat(5_000);
    let level_1 = std::str::from_utf8(LEVEL_1)?;
    let text = level_1.replacen("Level 1 guide rocket", &name, 1);
    let opened = Design::open("level-1.ork", text.as_bytes())?;
    assert_eq!(opened.opened().name, format!("{}…", "é".repeat(119)));
    // One that fits is given whole, and a file's kind is read from all of its name.
    let text = level_1.replacen("Level 1 guide rocket", &"é".repeat(120), 1);
    let opened = Design::open("level-1.ork", text.as_bytes())?;
    assert_eq!(opened.opened().name, "é".repeat(120));
    let long = format!("{}.ork", "x".repeat(300));
    assert!(Design::open(&long, LEVEL_1).is_ok());
    let refused = Design::open(&long, b"nothing").err().ok_or("opened")?;
    assert!(refused.what.chars().count() < 150, "{}", refused.what);
    Ok(())
}

#[test]
fn an_hpr_file_from_a_newer_version_asks_for_an_update() -> Result<(), Failure> {
    let written = hpr::hpr_format::to_json(Design::open("level-1.ork", LEVEL_1)?.file())?;
    // The same design comes back from the app's own format.
    let again = Design::open("level-1.hpr", written.as_bytes())?;
    assert_eq!(again.opened().format, FileFormat::Hpr);
    assert!(again.opened().notes.is_empty());
    assert_eq!(
        again.opened().choices,
        Design::open("level-1.ork", LEVEL_1)?.opened().choices
    );

    let mut newer: serde_json::Value = serde_json::from_str(&written)?;
    let version = newer.get_mut("version").ok_or("the format's version")?;
    *version = serde_json::json!("9999.0");
    let problem = problem("later.hpr", newer.to_string().as_bytes());
    assert!(problem.fix.contains("Update"), "{problem:?}");
    Ok(())
}

#[test]
fn a_configuration_that_cant_fly_says_why_and_is_never_flown() -> Result<(), Failure> {
    let design = Design::open("no-curve.ork", NO_CURVE)?;
    let refused: Vec<_> = design
        .opened()
        .choices
        .iter()
        .filter_map(|choice| choice.refused.as_ref())
        .collect();
    assert!(!refused.is_empty(), "{:?}", design.opened());
    for why in refused {
        assert!(
            why.starts_with(|c: char| !c.is_lowercase()) && !why.ends_with('.'),
            "{why}"
        );
    }
    Ok(())
}

#[test]
fn a_part_the_reader_left_out_is_in_the_notes() -> Result<(), Failure> {
    // Its booster sits where OpenRocket's format has no place for one, and is skipped.
    let notes = Design::open("demo-quirks.ork", QUIRKS)?
        .opened()
        .notes
        .clone();
    let skipped: Vec<_> = notes
        .iter()
        .filter(|note| note.kind == NoteKind::Skipped)
        .collect();
    assert!(!skipped.is_empty(), "{notes:?}");
    assert!(
        skipped
            .iter()
            .all(|note| !note.at.is_empty() && !note.message.is_empty())
    );
    Ok(())
}
