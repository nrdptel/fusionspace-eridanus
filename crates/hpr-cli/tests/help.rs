//! Each command's `--help`, pinned: the text `hpr` prints is compared with the snapshot in
//! `tests/help/`, one file a command, named by its path (`hpr-motors-show.help`). A change to a
//! command's help fails here until its snapshot is written again:
//! `HPR_BLESS=1 cargo test -p fusionspace-hpr-cli --test integration help::`. `cargo xtask voice` reads the
//! snapshots and holds each one to the writing guide's voice limits (M0.14d1), and `cargo xtask
//! cli --check` holds each to the rules for what `hpr` says (`xtask/src/said.rs`, #1682).

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests run the built `hpr` and read and write the snapshots; not the pure core"
)]
#![allow(
    clippy::panic,
    reason = "the helpers stop at the failure, as `#[test]` functions may (clippy.toml)"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::bin;

/// Where the snapshots are.
fn snapshots() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/help")
}

/// Every command's path from `hpr`, `hpr` itself first, less clap's own `help` command (its
/// `--help` is refused: it has none).
fn commands() -> Vec<Vec<String>> {
    fn walk(command: &clap::Command, path: &[String], found: &mut Vec<Vec<String>>) {
        found.push(path.to_vec());
        for sub in command.get_subcommands() {
            if sub.get_name() == "help" {
                continue;
            }
            let mut next = path.to_vec();
            next.push(sub.get_name().to_owned());
            walk(sub, &next, found);
        }
    }
    let mut found = Vec::new();
    walk(&hpr_cli::command(), &[], &mut found);
    found
}

/// The snapshot's file name for a command's path: `hpr`, then each command, joined by hyphens.
fn file_name(path: &[String]) -> String {
    let mut name = String::from("hpr");
    for part in path {
        name.push('-');
        name.push_str(part);
    }
    name.push_str(".help");
    name
}

/// What `hpr <path> --help` prints, piped, so with no color whatever the environment says.
fn help(path: &[String]) -> String {
    let output = Command::new(bin::hpr_path())
        .args(path)
        .arg("--help")
        .env("NO_COLOR", "1")
        .env_remove("FORCE_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .output()
        .unwrap_or_else(|e| panic!("running hpr {path:?} --help: {e}"));
    assert_eq!(output.status.code(), Some(0), "{path:?}: {output:?}");
    assert!(output.stderr.is_empty(), "{path:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap_or_else(|e| panic!("{path:?}: {e}"))
}

#[test]
fn each_help_matches_its_snapshot() {
    let bless = std::env::var_os("HPR_BLESS").is_some();
    let mut stale = Vec::new();
    for path in commands() {
        let file = snapshots().join(file_name(&path));
        let printed = help(&path);
        if bless {
            fs::create_dir_all(snapshots()).unwrap_or_else(|e| panic!("{e}"));
            fs::write(&file, &printed).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
            continue;
        }
        // Git may check a snapshot out with CRLF line ends on Windows; the help has LF.
        let pinned = fs::read_to_string(&file)
            .unwrap_or_else(|e| panic!("{}: {e}", file.display()))
            .replace("\r\n", "\n");
        if pinned != printed {
            let at = pinned
                .lines()
                .zip(printed.lines())
                .position(|(a, b)| a != b)
                .unwrap_or_else(|| pinned.lines().count().min(printed.lines().count()));
            stale.push(format!(
                "{}: line {}\n  pinned:  {:?}\n  printed: {:?}",
                file_name(&path),
                at + 1,
                pinned.lines().nth(at).unwrap_or(""),
                printed.lines().nth(at).unwrap_or("")
            ));
        }
    }
    assert!(
        stale.is_empty(),
        "help that differs from its snapshot; if the change is meant, write the snapshots again \
         with `HPR_BLESS=1 cargo test -p fusionspace-hpr-cli --test integration help::` and review the diff:\n{}",
        stale.join("\n")
    );
}

/// Each snapshot is a command's: one left behind by a removed or renamed command fails, so the
/// voice check doesn't hold help that `hpr` no longer prints.
#[test]
fn each_snapshot_is_a_commands() {
    let expected: Vec<String> = commands().iter().map(|path| file_name(path)).collect();
    let mut found: Vec<String> = fs::read_dir(snapshots())
        .unwrap_or_else(|e| panic!("{}: {e}", snapshots().display()))
        .map(|entry| {
            entry
                .unwrap_or_else(|e| panic!("{e}"))
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".help"))
        .collect();
    found.sort();
    let mut sorted = expected.clone();
    sorted.sort();
    assert_eq!(
        found, sorted,
        "the snapshots in tests/help/ and the commands"
    );
    // The walk reaches the nested commands too.
    assert!(expected.contains(&"hpr-motors-show.help".to_owned()));
    assert!(expected.contains(&"hpr-weather-era5.help".to_owned()));
}

/// The usage lines say `hpr` whatever the binary's file is called, as on Windows, where it's
/// `hpr.exe`: clap would otherwise take the name it was started by.
#[test]
fn the_usage_line_says_hpr_whatever_the_file_is_called() {
    for args in [
        &["C:\\tools\\hpr.exe", "--help"][..],
        &["/usr/local/bin/hpr.exe", "sim", "--help"],
        &["hpr-0.2", "motors", "show", "--help"],
    ] {
        let Err(error) = hpr_cli::command().try_get_matches_from(args) else {
            panic!("{args:?}: no help");
        };
        assert_eq!(
            error.kind(),
            clap::error::ErrorKind::DisplayHelp,
            "{args:?}"
        );
        let help = error.render().to_string();
        let usage = help
            .lines()
            .find(|line| line.starts_with("Usage: "))
            .unwrap_or_else(|| panic!("{args:?}\n{help}"));
        let words: Vec<&str> = usage.split(' ').collect();
        assert_eq!(words[1], "hpr", "{args:?}: {usage}");
    }
}

/// The privacy page's *When it goes online* names every command that can: the ones that take
/// `--offline`. One left out would send a motor's name, a site or a flight's hour that the page
/// says nothing of.
#[test]
fn the_privacy_page_names_every_command_that_goes_online() {
    fn online(command: &clap::Command, path: &str, found: &mut Vec<String>) {
        let mut subcommands = command
            .get_subcommands()
            .filter(|sub| sub.get_name() != "help")
            .peekable();
        // A command of commands counts by the commands under it.
        if subcommands.peek().is_none()
            && command
                .get_arguments()
                .any(|argument| argument.get_long() == Some("offline"))
        {
            found.push(path.to_owned());
        }
        for sub in subcommands {
            online(sub, &format!("{path} {}", sub.get_name()), found);
        }
    }
    let mut commands = Vec::new();
    online(&hpr_cli::command(), "hpr", &mut commands);
    for expected in ["hpr sim", "hpr mc", "hpr compare", "hpr fit", "hpr analyze"] {
        assert!(
            commands.iter().any(|path| path == expected),
            "{expected} takes no --offline: {commands:?}"
        );
    }
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/privacy.md");
    let page = fs::read_to_string(&page).unwrap_or_else(|e| panic!("{}: {e}", page.display()));
    let (_, section) = page
        .split_once("\n## When it goes online\n")
        .unwrap_or_else(|| panic!("the page's section moved"));
    let section = section.split("\n## ").next().unwrap_or(section);
    let missing: Vec<&String> = commands
        .iter()
        // `hpr weather` stands for the services under it.
        .filter(|path| {
            let group = path.split(' ').take(2).collect::<Vec<_>>().join(" ");
            !section.contains(&format!("`{path}`")) && !section.contains(&format!("`{group}`"))
        })
        .collect();
    assert!(
        missing.is_empty(),
        "docs/privacy.md names no {missing:?} among the commands that go online"
    );
}

/// Each example of `hpr motors fetch` names one motor, or it is refused: ThrustCurve.org's whole
/// list, as recorded, holds one solid motor of that designation, or failing that of that common
/// name, and of the maker where the example gives one.
#[test]
fn each_motor_the_fetch_examples_name_is_one_motor() {
    let list = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../hpr-net/tests/fixtures/replay/thrustcurve-search-all.json");
    let list = fs::read(&list).unwrap_or_else(|e| panic!("{}: {e}", list.display()));
    let list = hpr::hpr_net::thrustcurve::parse_search(&list).unwrap_or_else(|e| panic!("{e}"));
    let text = help(&["motors".to_owned(), "fetch".to_owned()]);
    let examples: Vec<Vec<&str>> = text
        .lines()
        .filter_map(|line| line.strip_prefix("      hpr motors fetch "))
        .map(|line| line.split(' ').collect())
        .collect();
    assert_eq!(examples.len(), 2, "{text}");
    for example in examples {
        let (name, maker) = match example[..] {
            [name] => (name, None),
            [name, "--manufacturer", maker] => (name, Some(maker)),
            _ => panic!("an example this test can't read: {example:?}"),
        };
        let same = |stated: Option<&str>, wanted: &str| {
            stated.is_some_and(|stated| stated.eq_ignore_ascii_case(wanted))
        };
        let of = |by_designation: bool| {
            list.results
                .iter()
                .filter(|motor| {
                    let stated = if by_designation {
                        Some(motor.designation.as_str())
                    } else {
                        motor.common_name.as_deref()
                    };
                    let made = maker.is_none_or(|maker| {
                        same(Some(&motor.manufacturer), maker)
                            || same(motor.manufacturer_abbrev.as_deref(), maker)
                    });
                    same(stated, name) && made && !same(motor.motor_type.as_deref(), "hybrid")
                })
                .map(|motor| format!("{} {}", motor.manufacturer, motor.designation))
                .collect::<Vec<_>>()
        };
        let found = match of(true) {
            none if none.is_empty() => of(false),
            found => found,
        };
        assert_eq!(
            found.len(),
            1,
            "`hpr motors fetch {}`: {found:?}",
            example.join(" ")
        );
    }
}
