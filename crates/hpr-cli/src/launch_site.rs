//! `hpr` run whole, in this process, at a launch site: the network gone or answering in a site's
//! place, and a cache that can't be written. No test reaches the network: each says what the
//! network answers. How a fetch itself bears up is tested in `hpr-net`'s `tests/launch_site.rs`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use hpr::hpr_net::{Cache, Replay, Transport, TransportError};

use crate::Exit;

/// What a run of `hpr` did.
struct Ran {
    exit: Exit,
    out: String,
    err: String,
    /// The URLs it asked for.
    asked: Vec<String>,
}

type Answer = Result<Vec<u8>, TransportError>;

/// Runs `hpr` with `args`, online over `cache`, `network` answering every request.
fn hpr(args: &[&str], cache: &Path, network: impl Fn(&str) -> Answer + 'static) -> Ran {
    let asked = Rc::new(RefCell::new(Vec::new()));
    let noted = Rc::clone(&asked);
    let answer = move |url: &str| {
        noted.borrow_mut().push(url.to_owned());
        network(url)
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let args = ["hpr"].iter().chain(args);
    let exit = crate::weather::with_online_cache(cache, || {
        crate::waiting::with_answers(answer, || crate::run(args, &mut out, &mut err))
    });
    Ran {
        exit,
        out: String::from_utf8(out).unwrap(),
        err: String::from_utf8(err).unwrap(),
        asked: asked.take(),
    }
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The network working, as `hpr-net`'s recorded and stand-in answers have it.
fn working() -> impl Fn(&str) -> Answer {
    let folder = repository().join("crates/hpr-net/tests/fixtures/replay");
    let replay = Replay::open(folder).unwrap();
    move |url| replay.get(url)
}

/// The network gone, as `hpr-net`'s HTTP transport reports it.
fn gone(_: &str) -> Answer {
    Err(TransportError::Unreached(
        "timeout: no connection within 20 s".to_owned(),
    ))
}

/// A cache folder that can't be made, as a file is in the way: it fails the same call as a full
/// disk or a folder that can't be written to, on every system.
fn blocked(folder: &Path) -> PathBuf {
    let file = folder.join("a-file");
    std::fs::write(&file, "in the way").unwrap();
    file.join("cache")
}

fn design() -> String {
    let design = repository().join("validation/fixtures/ork/pod-flights/pods-none.ork");
    design.to_str().unwrap().to_owned()
}

/// Each command that goes online and flies or prints what it fetched, with the words its output has
/// when it worked.
fn commands<'a>(design: &'a str, log: &'a Log) -> Vec<(Vec<&'a str>, &'static str)> {
    vec![
        (
            vec![
                "weather",
                "open-meteo",
                "--latitude",
                "32.99",
                "--longitude",
                "-106.97",
                "--time",
                "2025-06-21T15:30Z",
                "--historical",
            ],
            "Open-Meteo",
        ),
        (
            vec![
                "weather",
                "wyoming",
                "--station",
                "72364",
                "--time",
                "2025-06-21T15:00Z",
            ],
            "University of Wyoming sounding",
        ),
        (
            vec![
                "weather",
                "gfs",
                "--latitude",
                "32.99",
                "--longitude",
                "-106.97",
                "--cycle",
                "2026-09-30T00Z",
                "--hour",
                "18",
            ],
            "GFS",
        ),
        (vec!["motors", "search", "--class", "L"], "motor"),
        (
            vec!["motors", "search", "--in-stock", "--class", "L"],
            "motor",
        ),
        (
            vec!["sim", design, "--motor", "Z20-INVENTED"],
            "Z20-INVENTED",
        ),
        (
            vec![
                "compare",
                &log.log,
                design,
                "--mapping",
                &log.mapping,
                "--motor",
                "Z20-INVENTED",
            ],
            "Z20-INVENTED",
        ),
    ]
}

/// A log of a simulated flight, in a table of two columns, and the mapping that reads it.
struct Log {
    log: String,
    mapping: String,
}

/// The log of `hpr sim`'s own flight of `design` on Z20-INVENTED, written in `folder`.
fn log(folder: &Path, design: &str) -> Log {
    let export = folder.join("flown.csv").to_str().unwrap().to_owned();
    let args = [
        "sim",
        design,
        "--motor",
        "Z20-INVENTED",
        "--export",
        &export,
        "--interval",
        "0.1",
    ];
    let ran = hpr(&args, &folder.join("log-cache"), working());
    assert_eq!(ran.exit, Exit::Success, "{}", ran.err);
    let flown = std::fs::read_to_string(export).unwrap();
    let mut lines = flown.lines();
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    let at = |name: &str| header.iter().position(|column| *column == name).unwrap();
    let (time, height) = (at("time [s]"), at("height above ground [m]"));
    let rows: Vec<(f64, &str)> = lines
        .map(|line| line.split(',').collect::<Vec<_>>())
        .map(|cells| (cells[time].parse().unwrap(), cells[height]))
        .collect();
    // On the pad for 10 s first and on the ground for 10 s after, as a logger is.
    let (first, last) = (rows[0], rows[rows.len() - 1]);
    let before = (0..100).map(|step| (f64::from(step) * 0.1, first.1));
    let flight = rows.iter().map(|(t, h)| (t + 10.0, *h));
    let after = (1..=100).map(|step| (last.0 + 10.0 + f64::from(step) * 0.1, last.1));
    let table: String = before
        .chain(flight)
        .chain(after)
        .map(|(t, h)| format!("{t},{h}\n"))
        .collect();
    let mapping = serde_json::json!({
        "header_line": 1,
        "separator": ",",
        "decimal_comma": false,
        "clock": 0,
        "columns": [
            {"name": "Time", "quantity": null, "unit": "s"},
            {"name": "Altitude", "quantity": "altitude_above_ground", "unit": "m"},
        ],
    });
    let (log, map) = (folder.join("log.csv"), folder.join("mapping.json"));
    std::fs::write(&log, format!("Time,Altitude\n{table}")).unwrap();
    std::fs::write(&map, mapping.to_string()).unwrap();
    Log {
        log: log.to_str().unwrap().to_owned(),
        mapping: map.to_str().unwrap().to_owned(),
    }
}

/// A cache that can't be written loses no answer: every command uses what it fetched, exits as it
/// does when it's saved, and says that it wasn't saved and why. A later run without a network
/// won't have it, so none may pass that over.
#[test]
fn what_cant_be_saved_is_used_and_said() {
    let folder = tempfile::tempdir().unwrap();
    let design = design();
    let log = log(folder.path(), &design);
    for (args, words) in commands(&design, &log) {
        let ran = hpr(&args, &blocked(folder.path()), working());
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {}{}", ran.out, ran.err);
        let all = format!("{}{}", ran.out, ran.err);
        for said in [words, "ot saved for later or offline", "a-file"] {
            assert!(all.contains(said), "{args:?}, {said}: {all}");
        }
        let json: Vec<&str> = args.iter().copied().chain(["--json"]).collect();
        let ran = hpr(&json, &blocked(folder.path()), working());
        let document: serde_json::Value = serde_json::from_str(&ran.out).unwrap();
        let said = ["\"not_saved\"", "not saved for later or offline"];
        assert!(
            said.iter().any(|said| ran.out.contains(said)),
            "{document:#}"
        );

        // Saved, it says nothing of the kind.
        let ran = hpr(&args, &folder.path().join("cache"), working());
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {}", ran.err);
        let all = format!("{}{}", ran.out, ran.err);
        assert!(!all.contains("ot saved for later"), "{args:?}: {all}");
    }
}

/// `hpr motors fetch` is run to have a motor at the field. One that couldn't be saved is shown, and
/// the command fails: a script that fills a laptop's cache mustn't take it for done. Nothing says
/// that it flies offline.
#[test]
fn a_motor_fetched_and_not_saved_is_a_failure() {
    let folder = tempfile::tempdir().unwrap();
    let args = ["motors", "fetch", "Z20-INVENTED"];
    let ran = hpr(&args, &blocked(folder.path()), working());
    assert_eq!(ran.exit, Exit::Failure, "{}", ran.err);
    assert!(
        ran.out
            .contains("Z20-INVENTED (Invented Motors), from ThrustCurve.org"),
        "{}",
        ran.out
    );
    assert!(
        ran.err.contains(
            "Z20-INVENTED was fetched but not all of it was saved, so it may not fly offline"
        ) && ran.err.contains("HPR_CACHE_DIR"),
        "{}",
        ran.err
    );
    let all = format!("{}{}", ran.out, ran.err);
    assert!(!all.contains("offline too"), "{all}");

    // A file asked for and not taken is still said.
    let mut other = args.to_vec();
    other.extend(["--file", "f00000000000000000000000"]);
    let ran = hpr(&other, &blocked(folder.path()), working());
    assert_eq!(ran.exit, Exit::Failure, "{}", ran.err);
    let all = format!("{}{}", ran.out, ran.err);
    assert!(
        all.contains("f00000000000000000000000 was not taken"),
        "{all}"
    );
    assert!(!all.contains("offline too"), "{all}");

    // In JSON, one document with the motor and why, and the same exit status.
    let ran = hpr(
        &["motors", "fetch", "Z20-INVENTED", "--json"],
        &blocked(folder.path()),
        working(),
    );
    assert_eq!((ran.exit, ran.err.as_str()), (Exit::Failure, ""));
    let document: serde_json::Value = serde_json::from_str(&ran.out).unwrap();
    assert_eq!(document["motor"]["designation"], "Z20-INVENTED");
    let why = document["motor"]["not_saved"].as_str().unwrap();
    assert!(why.contains("a-file"), "{why}");

    let ran = hpr(&args, &folder.path().join("cache"), working());
    assert_eq!(ran.exit, Exit::Success, "{}", ran.err);
    assert!(ran.err.contains("offline too"), "{}", ran.err);
}

/// The search can't be had and its old copy answers, then the files come and can't be saved: that
/// motor is as unsaved as one with no copy at all, though its answer counts as old.
#[test]
fn a_motor_saved_in_part_is_a_failure_too() {
    let folder = tempfile::tempdir().unwrap();
    let cache = folder.path().join("cache");
    let kept = Rc::new(RefCell::new(Vec::new()));
    let keep = Rc::clone(&kept);
    let network = working();
    let args = ["motors", "fetch", "Z20-INVENTED"];
    let ran = hpr(&args, &cache, move |url| {
        let body = network(url)?;
        keep.borrow_mut().push((url.to_owned(), body.clone()));
        Ok(body)
    });
    assert_eq!(ran.exit, Exit::Success, "{}", ran.err);
    // Only the search is left, two days old, and a folder is in the way of the files' answer.
    let kept = kept.take();
    std::fs::remove_dir_all(&cache).unwrap();
    let old = Cache::new(&cache);
    for (url, body) in kept
        .iter()
        .filter(|(url, _)| url.contains("/download.json"))
    {
        old.put(url, body, 0).unwrap();
        for entry in std::fs::read_dir(&cache).unwrap() {
            let file = entry.unwrap().path();
            std::fs::remove_file(&file).unwrap();
            std::fs::create_dir_all(file.join("in-the-way")).unwrap();
        }
    }
    let (search, body) = kept
        .iter()
        .find(|(url, _)| url.contains("/search.json"))
        .unwrap();
    old.put(search, body, crate::weather::now_s() - 2 * 86_400)
        .unwrap();
    let network = working();
    let ran = hpr(&args, &cache, move |url| {
        if url.contains("/search.json") {
            return gone(url);
        }
        network(url)
    });
    let all = format!("{}{}", ran.out, ran.err);
    // The server counts as gone after the search, so the files can't come from it either.
    assert_eq!(ran.exit, Exit::Failure, "{all}");
    let network = working();
    let ran = hpr(&args, &cache, move |url| {
        if url.contains("/search.json") {
            return Err(TransportError::Status {
                status: 500,
                retry_after: None,
            });
        }
        network(url)
    });
    let all = format!("{}{}", ran.out, ran.err);
    assert_eq!(ran.exit, Exit::Failure, "{all}");
    assert!(all.contains("may not fly offline"), "{all}");
    assert!(!all.contains("offline too"), "{all}");
}

/// The times that docs/online-data.md gives for a bad network, from the limits the commands run
/// under: a request's own, and the client's patience with one server.
#[test]
fn the_page_gives_the_times_the_commands_keep() {
    let request = hpr::hpr_net::HttpConfig::default();
    let command_s = crate::weather::client(true, "hpr weather").ok().unwrap();
    let update_s = crate::motors_update::update_client(true).ok().unwrap();
    let [command_s, update_s] =
        [command_s, update_s].map(|client| client.patience().unwrap().as_secs());
    let (request_s, connect_s) = (request.timeout.as_secs(), request.connect_timeout.as_secs());
    assert_eq!((request_s, connect_s), (60, 20));
    assert_eq!(
        (command_s + request_s, update_s + request_s),
        (2 * 60, 11 * 60)
    );
    let page = std::fs::read_to_string(repository().join("docs/online-data.md")).unwrap();
    for words in [
        "| 40 s: 20 s to find it and 20 s to connect.",
        "| 60 s, and the service isn't asked again for 30 s.",
        "| two minutes: after 60 s in all it asks for nothing more,",
        "| 11 minutes. What it read is saved for a day,",
    ] {
        assert!(page.contains(words), "{words}");
    }
    assert_eq!(hpr::hpr_net::UNREACHED_S, 30);
}

/// With the network gone, a command asks a server once and then answers from what it has, saying
/// that the copy is stale, its date and why; with no copy it fails and says what to do. It isn't
/// asked again for a second URL of the same server, as each wait may be long.
#[test]
fn a_command_with_the_network_gone_asks_once_and_uses_its_copy() {
    let folder = tempfile::tempdir().unwrap();
    let design = design();
    let log = log(folder.path(), &design);
    for (n, (args, words)) in commands(&design, &log).into_iter().enumerate() {
        let cache = folder.path().join(n.to_string());
        let ran = hpr(&args, &cache, gone);
        assert_eq!(ran.exit, Exit::Failure, "{args:?}: {}", ran.out);
        assert!(ran.err.contains("no connection within 20 s"), "{}", ran.err);
        assert_eq!(ran.asked.len(), 1, "{args:?}: {:?}", ran.asked);

        // Two months ago, with a network.
        let kept = Rc::new(RefCell::new(Vec::new()));
        let keep = Rc::clone(&kept);
        let network = working();
        let ran = hpr(&args, &cache, move |url| {
            let body = network(url)?;
            keep.borrow_mut().push((url.to_owned(), body.clone()));
            Ok(body)
        });
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {}", ran.err);
        let then_s = crate::weather::now_s() - 60 * 86_400;
        for (url, body) in kept.take() {
            Cache::new(&cache).put(&url, &body, then_s).unwrap();
        }
        let ran = hpr(&args, &cache, gone);
        assert_eq!(ran.exit, Exit::Success, "{args:?}: {}", ran.err);
        assert_eq!(ran.asked.len(), 1, "{args:?}: {:?}", ran.asked);
        let all = format!("{}{}", ran.out, ran.err);
        for said in [words, "stale, fetched 2", "no connection within 20 s"] {
            assert!(all.contains(said), "{args:?}, {said}: {all}");
        }
        let json: Vec<&str> = args.iter().copied().chain(["--json"]).collect();
        let ran = hpr(&json, &cache, gone);
        assert!(
            ran.out.contains("\"stale_cache\"") || ran.out.contains("stale, fetched 2"),
            "{args:?}: {}",
            ran.out
        );
    }
}

/// `hpr fit` and `hpr mc` fly their motor many times over, and say that its copy is old, or that
/// it couldn't be saved.
#[test]
fn a_fit_and_a_monte_carlo_say_their_motors_age_too() {
    let folder = tempfile::tempdir().unwrap();
    let design = design();
    let log = log(folder.path(), &design);
    let fit = [
        "fit",
        &log.log,
        design.as_str(),
        "--mapping",
        &log.mapping,
        "--motor",
        "Z20-INVENTED",
    ];
    let mc = [
        "mc",
        design.as_str(),
        "--motor",
        "Z20-INVENTED",
        "--runs",
        "2",
        "--impulse-sd",
        "0.02",
    ];
    let cache = folder.path().join("cache");
    let kept = Rc::new(RefCell::new(Vec::new()));
    let keep = Rc::clone(&kept);
    let network = working();
    let fetch = ["motors", "fetch", "Z20-INVENTED"];
    let ran = hpr(&fetch, &cache, move |url| {
        let body = network(url)?;
        keep.borrow_mut().push((url.to_owned(), body.clone()));
        Ok(body)
    });
    assert_eq!(ran.exit, Exit::Success, "{}", ran.err);
    let then_s = crate::weather::now_s() - 60 * 86_400;
    for (url, body) in kept.take() {
        Cache::new(&cache).put(&url, &body, then_s).unwrap();
    }
    for args in [&fit[..], &mc[..]] {
        for (ran, said) in [
            (
                hpr(args, &blocked(folder.path()), working()),
                "not saved for later or offline",
            ),
            (hpr(args, &cache, gone), "stale, fetched 2"),
        ] {
            assert_eq!(ran.exit, Exit::Success, "{args:?}: {}", ran.err);
            let all = format!("{}{}", ran.out, ran.err);
            assert!(all.contains(said), "{args:?}: {all}");
        }
    }
}

/// `hpr motors search --in-stock` asks for a list of its own. With the network gone and only the
/// whole list in the cache, that one answers the same search.
#[test]
fn a_search_in_stock_is_answered_by_the_whole_lists_copy() {
    let folder = tempfile::tempdir().unwrap();
    let whole = ["motors", "search", "--class", "L"];
    assert_eq!(hpr(&whole, folder.path(), working()).exit, Exit::Success);
    let in_stock = ["motors", "search", "--in-stock", "--class", "L"];
    let ran = hpr(&in_stock, folder.path(), gone);
    assert_eq!(ran.exit, Exit::Success, "{}", ran.err);
    assert!(ran.out.contains("rom the cache, fetched 2"), "{}", ran.out);
    // Its own list answers when it can.
    let ran = hpr(&in_stock, folder.path(), working());
    assert!(ran.asked[0].ends_with("/in-stock.json"), "{:?}", ran.asked);
}

/// The paths and options below, typed where a motor's name goes, are refused here, and never sent to
/// ThrustCurve.org: a path can hold a person's name. Every name the bundled
/// catalog has still goes.
#[test]
fn a_path_given_as_a_motor_is_never_sent() {
    let folder = tempfile::tempdir().unwrap();
    let design = design();
    let paths = [
        "/home/someone/motors/H128W",
        "~/motors/H128W",
        "./H128W",
        "../H128W",
        "motors/aerotech/H128W",
        "motrs/H128W",
        " ~/motors/H128W",
        "29mm/H128W",
        "L3/H128W",
        "2026/H128W",
        "F27R/L/H128W",
        "My motors/H128W",
        "C:\\Users\\someone\\H128W",
        "C:/Users/someone/H128W",
        "motors\\H128W",
        "someone.eng ",
        "someone.eng.txt",
        "Someone.RSE.bak",
        "someone-H128W.txt",
        "someone.zip",
        "file:H128W",
        "m1/ab",
        "someone F27/ab",
        "ab cd L1/me",
        "ab 2/54mm H128W",
        "1/2024 ab H128",
        "3/38mm",
        "1/2ab",
        "someone.numbers",
        "someone.7z",
        "someone.txt~",
        "someone.txt (1)",
        "a.txt",
        "m1a/ab",
        "ab cd k54mm/me",
        "ab-cd-m1a/ab",
        "flights-2024.7z",
        "clip2.3gp",
        "a2.7z",
        "..",
        "motors\u{2044}H128W",
        "motors\u{a5}H128W",
        "%2FUsers%2Fsomeone",
        "$HOME",
        // A motor's form with something before or after it, or not quite one.
        "someone-motors-L3-HP/AB",
        "ab-cd-M1A/AB",
        "M1A/AB",
        "someone-F27R/L",
        "F27R/L-flights",
        "F27R/LMS29",
        "1/2A3-someone",
        "1/2A3-abc",
        "K54MM/AB-ABC",
        "F27R/L-123",
        "1/4A2024_someone",
        "1/2A3,someone",
        "1/2B3",
        "someone_J350.001",
        "someone_H128.1",
        "H128.001",
        "J35.7",
        "someone-K2.7Z",
        "A2.7Z",
        "A2.77",
        "a.c",
    ];
    let options = ["someone.eng --delay 0", "H128W --delay 14", "--someone"];
    for (names, words) in [
        (&paths[..], "may be a file's path"),
        (&options[..], "this holds an option"),
    ] {
        for name in names {
            let sim = format!("--motor={name}");
            for args in [
                vec!["sim", design.as_str(), sim.as_str()],
                vec!["motors", "fetch", "--", name],
            ] {
                let ran = hpr(&args, &folder.path().join("cache"), working());
                assert_eq!(ran.asked, Vec::<String>::new(), "{args:?}");
                assert_eq!(ran.exit, Exit::Failure, "{args:?}: {}", ran.out);
                assert!(ran.err.contains(words), "{args:?}: {}", ran.err);
            }
            let ran = hpr(&["motors", "show", "--", name], folder.path(), working());
            assert_eq!(ran.asked, Vec::<String>::new(), "{name}");
            assert!(!ran.err.contains("motors fetch"), "{name}: {}", ran.err);
        }
    }

    // Every name in these still goes: the bundled catalog's and all of ThrustCurve.org's as recorded.
    use crate::motor_fetch::{no_makers_name, no_motors_name};
    let catalog = crate::motors::catalog().unwrap();
    for motor in &catalog.motors {
        for name in [&motor.designation, &motor.common_name] {
            assert!(no_motors_name(name).is_none(), "{name} is a motor's name");
        }
        assert!(no_makers_name(&motor.manufacturer).is_none());
    }
    let read = |path: &str| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(repository().join(path)).unwrap()).unwrap()
    };
    let recorded = "crates/hpr-net/tests/fixtures/replay/thrustcurve-search-all.json";
    let recorded = read(recorded)["results"].as_array().unwrap().clone();
    assert!(recorded.len() > 1_000, "{}", recorded.len());
    for motor in &recorded {
        for key in ["designation", "commonName"] {
            let name = motor[key].as_str().unwrap();
            assert!(no_motors_name(name).is_none(), "{name} is a motor's name");
        }
        for key in ["manufacturer", "manufacturerAbbrev"] {
            let name = motor[key].as_str().unwrap();
            assert!(no_makers_name(name).is_none(), "{name} is a maker's name");
        }
    }
    // Forms from curve files and designs that neither list has.
    for name in [
        "F27R/L-8",
        "7521-M840-WH/LB-P",
        "1/4A3-3T",
        "1/2A0.6",
        "AeroTech 1/2A3",
        "D2.3T",
        "C3.4T",
        "1/2a3t",
        "1/2A3-4",
        "F27R/L-10W",
        "1/2a0.6",
        "F23FJ/L",
        "7521-M840-WH/LB",
        "K570+",
        "M840-WH(P)",
        "R.A.T.T. K600",
        "AMW/ProX K570",
        "Public Missiles, Ltd. K600",
    ] {
        assert!(no_motors_name(name).is_none(), "{name} is a motor's name");
    }
    for name in [
        "AMW/ProX",
        "AT/RCS",
        "RCS/Aerotech",
        "ZEVETA Bojkovice, a.s.",
        "",
    ] {
        assert!(no_makers_name(name).is_none(), "{name} is a maker's name");
    }
    for path in [
        "Users/someone",
        "motors/aerotech",
        "Motors/CTI",
        "someone Documents/HPR",
        "AMW/",
        "~/motors",
        "/home/someone",
        "motors/aerotech/",
        "a/b/c",
        "C:\\motors",
        "someone.txt",
        "a.c",
        "F27R/L",
    ] {
        assert!(no_makers_name(path).is_some(), "{path}");
    }

    // A maker typed beside a motor's name, and both as a design gives them, are held to it too, and a
    // blank name asks for nothing.
    let blank = ["motors", "fetch", "--", " "];
    let maker = ["motors", "fetch", "H128W", "--manufacturer", "~/motors"];
    let text = repository().join("validation/fixtures/ork/guides/no-curve.ork");
    let text = std::fs::read_to_string(text).unwrap();
    let written = |name: &str, from: &str, to: &str| {
        assert_eq!(text.matches(from).count(), 1, "{from}");
        let path = folder.path().join(name);
        std::fs::write(&path, text.replace(from, to)).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let by_maker = written("maker.ork", ">Invented<", ">/home/someone/motors<");
    let by_name = written("name.ork", ">Z9-INVENTED<", ">motors/someone<");
    for (args, words) in [
        (&blank[..], "the motor's name is blank"),
        (&maker[..], "written as a maker's name"),
        (&["sim", &by_maker][..], "written as a maker's name"),
        (&["sim", &by_name][..], "written as a motor's name"),
    ] {
        let ran = hpr(args, &folder.path().join("cache"), working());
        assert_eq!(ran.asked, Vec::<String>::new(), "{args:?}");
        assert_eq!(ran.exit, Exit::Failure, "{args:?}: {}", ran.out);
        assert!(ran.err.contains(words), "{args:?}: {}", ran.err);
    }
    // A motor's name is offered the command that fetches it, and the command does.
    let show = ["motors", "show", "Z20-INVENTED"];
    let ran = hpr(&show, &folder.path().join("cache"), working());
    assert_eq!(ran.asked, Vec::<String>::new());
    let offered = ran.err.contains("`hpr motors fetch Z20-INVENTED` fetches");
    assert!(offered, "{}", ran.err);
    let ran = hpr(
        &["motors", "fetch", "Z20-INVENTED"],
        &folder.path().join("cache"),
        working(),
    );
    assert_eq!(ran.exit, Exit::Success, "{}", ran.err);
}

/// `hpr motors update` with a cache that can't be written still lists what is newer, once, and
/// gives no command that would find it offline.
#[test]
fn an_update_that_cant_be_saved_promises_nothing_offline() {
    let folder = tempfile::tempdir().unwrap();
    let ran = hpr(&["motors", "update"], &blocked(folder.path()), working());
    assert_eq!(ran.exit, Exit::Success, "{}", ran.err);
    let all = format!("{}{}", ran.out, ran.err);
    assert!(all.contains("not saved for later or offline"), "{all}");
    assert!(!all.contains("offline too"), "{all}");
    let mut once = ran.asked.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), ran.asked.len(), "{:?}", ran.asked);
}

/// Beside a certificate that isn't trusted or isn't valid today, and a web page in the place of
/// data, the help says what to do about each.
#[test]
fn what_a_launch_sites_network_does_has_its_own_help() {
    use hpr::hpr_net::{CERTIFICATE_DATE, CERTIFICATE_UNTRUSTED};
    let folder = tempfile::tempdir().unwrap();
    let args = ["motors", "fetch", "Z20-INVENTED"];
    let refused = |words: &'static str| {
        move |_: &str| -> Answer { Err(TransportError::Unreached(format!("{words} (a fault)"))) }
    };
    let search = ["motors", "search", "--class", "L"];
    for args in [&args[..], &search[..]] {
        let untrusted = hpr(args, folder.path(), refused(CERTIFICATE_UNTRUSTED));
        let dated = hpr(args, folder.path(), refused(CERTIFICATE_DATE));
        let page = hpr(args, folder.path(), |_: &str| -> Answer {
            Ok(b"<html>Sign in".to_vec())
        });
        for (ran, words) in [
            (untrusted, "sign in"),
            (dated, "set this computer's date and time"),
            (page, "sign in"),
        ] {
            assert_eq!(ran.exit, Exit::Failure, "{args:?}: {}", ran.out);
            assert!(ran.err.contains(words), "{args:?}, {words}: {}", ran.err);
        }
    }
}
