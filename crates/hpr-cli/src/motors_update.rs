//! `hpr motors update`: the bundled catalog described (its date, counts, passing files and size),
//! and the motors and files ThrustCurve.org lists that it lacks, fetched into the cache so they
//! are found offline after ([M5.7d](https://hpr.fusionspace.co/decisions-and-roadmap.html#m5-7d);
//! [ADR-288](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0288-every-solid-motor-ships-in-the-package.md)
//! §4). [`hpr::hpr_net::catalog_update`] does the comparison. Offline, it reads what an earlier
//! update cached, or with any answer it needs missing from the cache names the bundle's date.

use std::io::Write;

use hpr::hpr_motor::Catalog;
use hpr::hpr_motor::catalog::bundled_size_bytes;
use hpr::hpr_net::catalog_update::{self, Bundle, Newer};
use hpr::hpr_net::on_demand::{self, Wanted};
use hpr::hpr_net::thrustcurve::{self, Format, ThrustCurveError};
use hpr::hpr_net::{Client, Http, NetError, Transport};

use crate::compare::lowercase_first;
use crate::console::Level;
use crate::motor_fetch::{build, command, refusal_words, shell_word};
use crate::output::{
    BundledCatalog, CatalogCheck, FileFormat, MotorsUpdate, NewerFile, NewerMotor, ReadFrom,
};
use crate::waiting::Waiting;
use crate::weather::{not_saved_line, now_s, read_from_any, read_from_line, unhurried_client};
use crate::{Failure, Out, printable};

/// `hpr motors update`'s arguments.
#[derive(Debug, clap::Args)]
pub struct UpdateArgs {
    /// Answer from the cache only, never the network: an earlier update's answers, or the bundled
    /// catalog alone when one is missing
    #[arg(long)]
    pub offline: bool,
}

/// How long the update waits on ThrustCurve.org in all before it stops. It asks for two files of each
/// motor that may be newer, one after another, so on a slow connection it takes far longer than any
/// other command. What it read is kept for a day, so an update that stops here goes on from there
/// when it's run again.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(600);

/// Runs `hpr motors update`.
pub(crate) fn run(args: &UpdateArgs, to: &mut Out<'_>) -> Result<(), Failure> {
    let catalog = crate::motors::catalog()?;
    let client = update_client(args.offline)?;
    let document = update(&client, catalog, &Bundle::of(catalog))?;
    to.emit(&document, |out, diagnostics| {
        out.lines(&bundle_lines(&document.bundle), &[])?;
        match &document.checked {
            Some(checked) => {
                out.lines(&check_lines(checked), &[])?;
            }
            None => diagnostics.line(
                Level::Note,
                &format!(
                    "offline, with no whole update cached; online, `hpr motors update` looks \
                     for motors and files newer than {}",
                    crate::dates::in_words(&document.bundle.captured)
                ),
            )?,
        }
        writeln!(out, "{}", document.attribution.join(" "))
    })
}

/// A client with the update's own patience.
pub(crate) fn update_client(offline: bool) -> Result<Client<Waiting<Http>>, Failure> {
    Ok(unhurried_client(offline, "hpr motors update")?.with_patience(PATIENCE))
}

/// The document for `catalog`, compared with ThrustCurve.org through `client` as `bundle`. Each
/// newer motor and file is then looked up as the commands printed for it look it up, so the
/// answers they read are cached too.
fn update<T: Transport>(
    client: &Client<T>,
    catalog: &Catalog,
    bundle: &Bundle,
) -> Result<MotorsUpdate, Failure> {
    let counts = catalog.counts();
    let bundled = BundledCatalog {
        captured: catalog.snapshot.captured.clone(),
        motors: counts.motors,
        motors_flying: counts.motors_flying,
        files: counts.files,
        left_out: counts.left_out,
        files_passing: counts.files_passing,
        motors_passing: counts.motors_passing,
        size_bytes: bundled_size_bytes(),
    };
    let now = now_s();
    let checked = match catalog_update::update(client, bundle, now) {
        Ok(found) => {
            // With answers that couldn't be saved, a later command may not find a newer motor or file in
            // the cache: they are named with none, and not looked up again.
            let not_saved = found.fetched.iter().find_map(|one| one.not_saved.clone());
            let kept = not_saved.is_none().then_some(client);
            let newer = found
                .newer
                .iter()
                .map(|newer| newer_motor(kept, catalog, newer, now))
                .collect();
            Some(CatalogCheck {
                read_from: read_from_any(&found.fetched, found.fetched.first())
                    .ok_or_else(|| Failure::helped("the update read no answer", crate::BUG_HELP))?,
                not_saved: not_saved.or_else(|| client.not_saved()),
                listed: found.listed,
                looked_at: found.looked_at,
                newer,
                unlisted: found.unlisted,
            })
        }
        Err(ThrustCurveError::Net(NetError::NotCached { .. })) => None,
        Err(error) => {
            // What is saved is there for the next update, unless some of it couldn't be.
            let goes_on = client.saved() > 0 && client.not_saved().is_none();
            return Err(refused(&error, &bundled.captured, goes_on));
        }
    };
    Ok(MotorsUpdate {
        attribution: vec![thrustcurve::ATTRIBUTION.to_owned()],
        bundle: bundled,
        checked,
    })
}

/// A newer motor as the document lists it, with the commands that find it from the cache: for a
/// motor the bundle lacks, `hpr motors fetch` by its designation where that finds it alone and the
/// bundled catalog has no motor by that name ([`flies_by_name`]), with the `hpr sim` command that
/// then flies it, else `hpr motors fetch` with its maker; for a newer file of a bundled motor,
/// `hpr motors fetch` with its maker and the file. Looking it up through `client` caches what those
/// commands read; with `None`, as when nothing can be cached, it is listed with no command.
fn newer_motor<T: Transport>(
    client: Option<&Client<T>>,
    catalog: &Catalog,
    newer: &Newer,
    now: u64,
) -> NewerMotor {
    let record = &newer.record;
    let maker = record
        .manufacturer_abbrev
        .clone()
        .unwrap_or_else(|| record.manufacturer.clone());
    let finds = |wanted: &Wanted| {
        on_demand::find_with(client?, wanted, now, build)
            .ok()
            .filter(|(found, _)| found.record.motor_id == record.motor_id)
            // The commands say "offline too".
            .filter(|(found, _)| found.fetched.iter().all(|one| one.not_saved.is_none()))
            .map(|(found, _)| found.file.simfile_id)
    };
    let files: Vec<NewerFile> = newer
        .files
        .iter()
        .map(|file| {
            let reads = if newer.new_motor {
                None
            } else {
                let wanted = Wanted::by(&maker, &record.designation).preferring(&file.simfile_id);
                (finds(&wanted).as_deref() == Some(file.simfile_id.as_str()))
                    .then(|| command(&wanted))
                    .flatten()
            };
            NewerFile {
                file_id: file.simfile_id.clone(),
                format: match file.format {
                    Format::RockSim => FileFormat::Rse,
                    _ => FileFormat::Eng,
                },
                measured_by: file.source.clone(),
                license: file.license.clone(),
                command: reads,
            }
        })
        .collect();
    let (reads, flies) = if newer.new_motor {
        let alone = Wanted::named(&record.designation);
        let by_maker = Wanted::by(&maker, &record.designation);
        if flies_by_name(catalog, &record.designation)
            && finds(&alone).is_some()
            && let Some(word) = shell_word(&record.designation)
        {
            (
                command(&alone),
                Some(format!("hpr sim DESIGN --motor {word}")),
            )
        } else if finds(&by_maker).is_some() {
            (command(&by_maker), None)
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };
    NewerMotor {
        manufacturer: maker,
        designation: record.designation.clone(),
        common_name: record.common_name.clone(),
        motor_id: record.motor_id.clone(),
        new_motor: newer.new_motor,
        command: reads,
        sim: flies,
        files,
    }
}

/// Whether `hpr sim --motor NAME` reaches the cache for `name`: only when the bundled catalog
/// finds no motor by it ([`crate::sim::catalog_or_fetched`] tries the catalog first). For a new
/// motor whose designation is a bundled motor's designation or common name, `hpr sim` flies the
/// bundled motor or refuses the name (several bundled motors share it, the one it finds has no
/// curve, or the name is a bundled motor's with a delay after it); it never reads the cache.
fn flies_by_name(catalog: &Catalog, name: &str) -> bool {
    matches!(
        hpr::Motor::from_catalog_in(catalog, name),
        Err(hpr::Error::NoSuchMotor(_))
    )
}

/// Why ThrustCurve.org couldn't be checked, with the bundle's date: the bundled catalog flies as
/// it is. `goes_on` when this update saved what it read, for the next to go on from.
fn refused(error: &ThrustCurveError, captured: &str, goes_on: bool) -> Failure {
    let (why, mut help) = match error {
        // The update asks for the same lists every time, so a refusal isn't about its options.
        ThrustCurveError::Net(NetError::Status { refusal, .. }) => (
            refusal_words("it", refusal),
            vec![format!(
                "{}; with --offline, `hpr motors update` reads what an earlier one fetched",
                crate::run_later(refusal)
            )],
        ),
        ThrustCurveError::Net(net) => (
            error.to_string(),
            goes_on
                .then(|| {
                    "what this update read is saved for a day, so the next one goes on from there"
                        .to_owned()
                })
                .into_iter()
                .chain([crate::fetch_help(net)])
                .collect(),
        ),
        _ => (error.to_string(), Vec::new()),
    };
    help.push(format!(
        "the bundled catalog, ThrustCurve.org's of {}, flies with no network as it is",
        crate::dates::in_words(captured)
    ));
    Failure::Helped {
        message: printable(&format!("ThrustCurve.org couldn't be checked: {why}")),
        help,
    }
}

/// The bundled catalog in words.
fn bundle_lines(bundle: &BundledCatalog) -> Vec<String> {
    vec![
        format!(
            "The bundled catalog: ThrustCurve.org's solid motors as of {}",
            crate::dates::in_words(&bundle.captured)
        ),
        format!(
            "  motors           {}, {} with a file that reads",
            bundle.motors, bundle.motors_flying
        ),
        format!(
            "  files            {}, and {} left out",
            bundle.files, bundle.left_out
        ),
        format!(
            "  passing          {} files within 1% of their records, of {} motors",
            bundle.files_passing, bundle.motors_passing
        ),
        format!("  size             {}", megabytes(bundle.size_bytes)),
    ]
}

/// A size in megabytes (10⁶ bytes), to one decimal, with the bytes: `4.2 MB (4164364 bytes)`.
fn megabytes(bytes: usize) -> String {
    // A size well inside f64's exact integers; the bytes print exactly beside it.
    #[allow(clippy::cast_precision_loss, reason = "a few megabytes, exact in f64")]
    let mb = bytes as f64 / 1e6;
    format!("{mb:.1} MB ({bytes} bytes)")
}

/// What ThrustCurve.org's answer showed, in words.
fn check_lines(checked: &CatalogCheck) -> Vec<String> {
    let read = lowercase_first(&read_from_line(&checked.read_from));
    let listed = checked.listed;
    // One answer among several: it may be a motor's files and not the list of motors.
    let mut lines = if matches!(checked.read_from, ReadFrom::StaleCache { .. }) {
        vec![
            format!("ThrustCurve.org lists {listed} solid motors"),
            printable(&format!("  the comparison rests on an answer {read}")),
        ]
    } else {
        vec![format!(
            "ThrustCurve.org lists {listed} solid motors ({read})"
        )]
    };
    if let Some(why) = &checked.not_saved {
        lines.push(format!("  {}", lowercase_first(&not_saved_line(why))));
    }
    if checked.newer.is_empty() {
        lines.push("  none newer than the bundle, and no newer file".to_owned());
    }
    for motor in &checked.newer {
        let what = if motor.new_motor {
            "a motor the bundle lacks"
        } else {
            "the bundled motor's newer files"
        };
        lines.push(printable(&format!(
            "  {} {}, {what}:",
            motor.manufacturer, motor.designation
        )));
        for file in &motor.files {
            let format = match file.format {
                FileFormat::Eng => "RASP (.eng)",
                FileFormat::Rse => "RockSim (.rse)",
            };
            lines.push(printable(&format!(
                "    file {}, {format}, from {}",
                file.file_id,
                file.measured_by.as_deref().unwrap_or("a source not stated")
            )));
            if let Some(command) = &file.command {
                lines.push(format!("      `{command}` reads it, offline too"));
            }
        }
        if let Some(command) = &motor.command {
            lines.push(format!("    `{command}` reads it, offline too"));
        }
        if let Some(sim) = &motor.sim {
            lines.push(format!(
                "    `{sim}` flies it, DESIGN being your design file"
            ));
        }
    }
    if !checked.unlisted.is_empty() {
        lines.push(format!(
            "  {} of the bundle's motors are no longer listed; they stay in the bundle",
            checked.unlisted.len()
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::RefCell;

    use hpr::hpr_net::{Cache, Mode, Replay, TransportError};

    fn replay() -> Replay {
        Replay::open(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../hpr-net/tests/fixtures/replay"),
        )
        .unwrap()
    }

    /// ThrustCurve.org's answers recorded on 2026-10-29 (`hpr-net`'s `tests/catalog_update.rs`)
    /// against the bundle with ZEVETA's ROS-40-5 and AeroTech H128W's RockSim file taken out: the
    /// update lists both, and caches what `hpr motors fetch` reads, so each command it prints
    /// works offline after, over the same cache.
    #[test]
    fn a_newer_motor_and_file_from_recorded_answers_land_in_the_cache() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::bundled().unwrap();
        let mut bundle = Bundle::of(catalog);
        assert!(bundle.remove_motor("6aa672715eabcd0002df9b36"));
        assert!(bundle.remove_file("5f4294d20002e90000000397"));
        let client = Client::new(replay(), Cache::new(dir.path()), Mode::Online);
        let document = update(&client, catalog, &bundle).unwrap();
        let checked = document.checked.as_ref().unwrap();
        assert_eq!((checked.listed, checked.looked_at), (1_004, 2));
        let lines = check_lines(checked).join("\n");
        // The bundled catalog still has a ROS-40-5, which `hpr sim --motor ROS-40-5` would fly,
        // so the command printed for the new motor names its maker and no `hpr sim` is printed.
        assert_eq!(
            lines,
            "ThrustCurve.org lists 1004 solid motors (fetched now)\n  \
             ZEVETA ROS-40-5, a motor the bundle lacks:\n    \
             file 6aa6d2a7593d99000250d4f8, RASP (.eng), from user\n    \
             `hpr motors fetch --manufacturer ZEVETA ROS-40-5` reads it, offline too\n  \
             AeroTech H128W, the bundled motor's newer files:\n    \
             file 5f4294d20002e90000000397, RockSim (.rse), from user\n      \
             `hpr motors fetch --manufacturer AeroTech --file 5f4294d20002e90000000397 H128W` \
             reads it, offline too"
        );

        // Offline over the same cache, each command printed finds its motor and file.
        let printed = [
            (
                checked.newer[0].command.clone().unwrap(),
                &checked.newer[0].files[0].file_id,
            ),
            (
                checked.newer[1].files[0].command.clone().unwrap(),
                &checked.newer[1].files[0].file_id,
            ),
        ];
        for (command, file) in printed {
            let args: Vec<&str> = command.split(' ').collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let exit = crate::run_offline(args, &mut out, &mut err, dir.path());
            let (out, err) = (String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
            assert_eq!(exit, crate::Exit::Success, "{command}: {out} {err}");
            assert!(
                out.contains("from the cache") && out.contains(file.as_str()),
                "{out}"
            );
        }
    }

    /// [`replay`], noting each URL it answers; with `downloads_refused`, ThrustCurve.org's download
    /// address answers 403 instead.
    struct Noting {
        replay: Replay,
        downloads_refused: bool,
        answered: RefCell<Vec<(String, Vec<u8>)>>,
    }

    impl Noting {
        fn new(downloads_refused: bool) -> Self {
            Self {
                replay: replay(),
                downloads_refused,
                answered: RefCell::default(),
            }
        }
    }

    impl Transport for Noting {
        fn get(&self, url: &str) -> Result<Vec<u8>, TransportError> {
            if self.downloads_refused && url.contains("/download.json") {
                return Err(TransportError::Status {
                    status: 403,
                    retry_after: None,
                });
            }
            let body = self.replay.get(url)?;
            self.answered
                .borrow_mut()
                .push((url.to_owned(), body.clone()));
            Ok(body)
        }
    }

    /// ThrustCurve.org answers the search and refuses the files, whose copies are three days old:
    /// what the update says of newer files rests on those copies, so it says they are stale and
    /// why, though the search was fetched now.
    #[test]
    fn an_update_that_rests_on_a_stale_copy_says_so() {
        let catalog = Catalog::bundled().unwrap();
        let mut bundle = Bundle::of(catalog);
        assert!(bundle.remove_file("5f4294d20002e90000000397"));
        let line = |transport: &Noting, cache: &std::path::Path| {
            let client = Client::new(transport, Cache::new(cache), Mode::Online);
            let checked = update(&client, catalog, &bundle).unwrap().checked.unwrap();
            assert_eq!(checked.newer.len(), 1);
            (check_lines(&checked)[..2].join("\n"), checked.read_from)
        };
        let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let answering = Noting::new(false);
        let (said, _) = line(&answering, first.path());
        assert!(
            said.starts_with("ThrustCurve.org lists 1004 solid motors (fetched now)\n"),
            "{said}"
        );
        let old = Cache::new(second.path());
        let three_days_ago = now_s() - 3 * 86_400;
        for (url, body) in answering.answered.borrow().iter() {
            old.put(url, body, three_days_ago).unwrap();
        }

        let refusing = Noting::new(true);
        let (said, read_from) = line(&refusing, second.path());
        assert!(
            said.starts_with(
                "ThrustCurve.org lists 1004 solid motors\n  the comparison rests on an answer \
                 from the cache, stale, fetched 2"
            ) && said.contains("ThrustCurve.org refused to answer, as it doesn't allow"),
            "{said}"
        );
        assert!(
            matches!(read_from, ReadFrom::StaleCache { fetched_at_unix_s, .. }
                if fetched_at_unix_s == three_days_ago),
            "{read_from:?}"
        );
        // The search was answered: it is the files' copies that are stale.
        let answered = refusing.answered.borrow();
        assert!(
            !answered.is_empty() && answered.iter().all(|(url, _)| url.contains("/search.json")),
            "{answered:?}"
        );
    }

    /// With a cache that can't be written, the update still names the new motor and the newer file,
    /// says that nothing was saved, gives no command for either, as none would find it offline, and
    /// asks for each answer once.
    #[test]
    fn an_update_that_cant_be_saved_gives_no_commands() {
        let catalog = Catalog::bundled().unwrap();
        let mut bundle = Bundle::of(catalog);
        assert!(bundle.remove_motor("6aa672715eabcd0002df9b36"));
        assert!(bundle.remove_file("5f4294d20002e90000000397"));
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a-file");
        std::fs::write(&file, "in the way").unwrap();
        let transport = Noting::new(false);
        let client = Client::new(&transport, Cache::new(file.join("cache")), Mode::Online);
        let checked = update(&client, catalog, &bundle).unwrap().checked.unwrap();
        assert_eq!(checked.newer.len(), 2);
        assert!(checked.not_saved.is_some());
        let said = check_lines(&checked).join("\n");
        assert!(
            said.contains("ROS-40-5, a motor the bundle lacks")
                && said.contains("  not saved for later or offline: ")
                && !said.contains('`'),
            "{said}"
        );
        let answered = transport.answered.borrow();
        let mut once: Vec<&String> = answered.iter().map(|(url, _)| url).collect();
        once.sort();
        once.dedup();
        assert_eq!(once.len(), answered.len(), "{once:?}");
    }

    /// An update that runs out of time says that the next goes on from what this one saved, only if
    /// it saved it.
    #[test]
    fn an_update_cut_off_says_whether_the_next_goes_on() {
        let catalog = Catalog::bundled().unwrap();
        let mut bundle = Bundle::of(catalog);
        assert!(bundle.remove_file("5f4294d20002e90000000397"));
        /// Answers the search and then can't be reached.
        struct Dropping(Replay);
        impl Transport for Dropping {
            fn get(&self, url: &str) -> Result<Vec<u8>, TransportError> {
                if url.contains("/download.json") {
                    return Err(TransportError::Unreached("timeout".to_owned()));
                }
                self.0.get(url)
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a-file");
        std::fs::write(&file, "in the way").unwrap();
        for (cache, goes_on) in [
            (dir.path().join("cache"), true),
            (file.join("cache"), false),
        ] {
            let client = Client::new(Dropping(replay()), Cache::new(cache), Mode::Online);
            let Err(Failure::Helped { help, .. }) = update(&client, catalog, &bundle) else {
                panic!("the files can't be had");
            };
            let said = help.iter().any(|line| line.contains("goes on from there"));
            assert_eq!(said, goes_on, "{help:?}");
        }
    }

    /// With a catalog that has no motor by the new motor's name, the update prints `hpr motors
    /// fetch` by the name alone and the `hpr sim` command that flies it. Offline over the same
    /// cache, the fetch command reads it, and `hpr sim`'s lookup of `--motor ROS-40-5` against
    /// that catalog flies the fetched motor.
    #[test]
    fn a_new_motor_by_a_name_the_bundle_lacks_gets_the_sim_command() {
        let dir = tempfile::tempdir().unwrap();
        let bundled = Catalog::bundled().unwrap();
        let mut catalog = bundled.clone();
        catalog
            .motors
            .retain(|motor| motor.motor_id != "6aa672715eabcd0002df9b36");
        assert_eq!(catalog.motors.len(), bundled.motors.len() - 1);
        let mut bundle = Bundle::of(bundled);
        assert!(bundle.remove_motor("6aa672715eabcd0002df9b36"));
        let client = Client::new(replay(), Cache::new(dir.path()), Mode::Online);
        let document = update(&client, &catalog, &bundle).unwrap();
        let checked = document.checked.as_ref().unwrap();
        assert_eq!(
            check_lines(checked).join("\n"),
            "ThrustCurve.org lists 1004 solid motors (fetched now)\n  \
             ZEVETA ROS-40-5, a motor the bundle lacks:\n    \
             file 6aa6d2a7593d99000250d4f8, RASP (.eng), from user\n    \
             `hpr motors fetch ROS-40-5` reads it, offline too\n    \
             `hpr sim DESIGN --motor ROS-40-5` flies it, DESIGN being your design file"
        );

        let fetch = checked.newer[0].command.clone().unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = crate::run_offline(fetch.split(' '), &mut out, &mut err, dir.path());
        let (out, err) = (String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
        assert_eq!(exit, crate::Exit::Success, "{fetch}: {out} {err}");
        assert!(out.contains("6aa6d2a7593d99000250d4f8"), "{out}");

        // `hpr sim` takes its `--motor` from `catalog_or_fetched`; against the catalog the update
        // was given, the name reaches the cache and flies the fetched file.
        let sim = checked.newer[0].sim.clone().unwrap();
        let motor = sim.rsplit(' ').next().unwrap();
        let flown = crate::weather::with_offline_cache(dir.path(), || {
            crate::sim::catalog_or_fetched(motor, true, &catalog)
        });
        let Ok((_, crate::output::SimMotorSource::ThrustCurve(fetched), _)) = flown else {
            panic!("{sim}: the fetched motor should fly, got {flown:?}");
        };
        assert_eq!(
            (fetched.motor_id.as_str(), fetched.file_id.as_str()),
            ("6aa672715eabcd0002df9b36", "6aa6d2a7593d99000250d4f8")
        );
    }

    /// `hpr sim DESIGN --motor NAME` is printed only for a name the bundled catalog finds no motor
    /// by: for a bundled designation or common name, `hpr sim` never reads the cache.
    #[test]
    fn the_sim_command_is_only_for_a_name_the_bundle_lacks() {
        let catalog = Catalog::bundled().unwrap();
        assert!(!flies_by_name(catalog, "ROS-40-5"));
        assert!(!flies_by_name(catalog, "H128W"));
        // A common name another motor's designation shares (`J360`) is in the catalog too.
        assert!(!flies_by_name(catalog, "J360"));
        assert!(flies_by_name(catalog, "Z99-NOT-A-MOTOR"));
    }

    /// Against the bundle as it is, the recorded answers find nothing newer, and offline over that
    /// cache `hpr motors update` reads the same from it.
    #[test]
    fn the_bundle_as_it_is_has_nothing_newer() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::bundled().unwrap();
        let client = Client::new(replay(), Cache::new(dir.path()), Mode::Online);
        let document = update(&client, catalog, &Bundle::of(catalog)).unwrap();
        let checked = document.checked.as_ref().unwrap();
        assert!(checked.newer.is_empty() && checked.unlisted.is_empty());
        assert_eq!(checked.looked_at, 0);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = crate::run_offline(
            vec!["hpr", "motors", "update", "--offline"],
            &mut out,
            &mut err,
            dir.path(),
        );
        assert_eq!(exit, crate::Exit::Success);
        let text = String::from_utf8_lossy(&out);
        assert!(
            text.contains("ThrustCurve.org lists 1004 solid motors (from the cache"),
            "{text}"
        );
        assert!(text.contains("none newer than the bundle"), "{text}");
    }

    /// Offline with nothing cached, the update names the bundle's date and succeeds: the bundle
    /// flies as it is.
    #[test]
    fn offline_with_nothing_cached_names_the_bundles_date() {
        let dir = tempfile::tempdir().unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = crate::run_offline(
            vec!["hpr", "motors", "update", "--offline"],
            &mut out,
            &mut err,
            dir.path(),
        );
        assert_eq!(exit, crate::Exit::Success);
        let (out, err) = (String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
        assert!(
            out.starts_with(
                "The bundled catalog: ThrustCurve.org's solid motors as of October 28, 2026\n"
            ),
            "{out}"
        );
        assert!(
            err.contains("no whole update cached") && err.contains("newer than October 28, 2026"),
            "{err}"
        );
    }

    /// A network failure is a failure that names the bundle's date.
    #[test]
    fn a_failed_check_names_the_bundles_date() {
        struct Down;
        impl Transport for Down {
            fn get(&self, _url: &str) -> Result<Vec<u8>, hpr::hpr_net::TransportError> {
                Err("connection refused".into())
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::bundled().unwrap();
        let client = Client::new(Down, Cache::new(dir.path()), Mode::Online);
        let Err(Failure::Helped { message, help }) = update(&client, catalog, &Bundle::of(catalog))
        else {
            panic!("the update should fail");
        };
        assert!(
            message.starts_with("ThrustCurve.org couldn't be checked"),
            "{message}"
        );
        assert!(
            help.last()
                .unwrap()
                .contains("ThrustCurve.org's of October 28, 2026"),
            "{help:?}"
        );
    }

    /// ThrustCurve.org refusing by status is said in words, once, with when to run it again; the
    /// bundled catalog still flies.
    #[test]
    fn a_refused_check_says_why_and_that_the_bundle_flies() {
        /// ThrustCurve.org having had too many requests.
        struct Busy;
        impl Transport for Busy {
            fn get(&self, _url: &str) -> Result<Vec<u8>, hpr::hpr_net::TransportError> {
                Err(hpr::hpr_net::TransportError::Status {
                    status: 429,
                    retry_after: Some(hpr::hpr_net::RetryAfter::Seconds(120)),
                })
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::bundled().unwrap();
        let client = Client::new(Busy, Cache::new(dir.path()), Mode::Online);
        let Err(Failure::Helped { message, help }) = update(&client, catalog, &Bundle::of(catalog))
        else {
            panic!("the update should fail");
        };
        assert_eq!(
            message,
            "ThrustCurve.org couldn't be checked: it refused to answer, as it has had too many \
             requests (HTTP status 429), and asks for a wait of 2 minutes"
        );
        assert_eq!(
            help,
            [
                "run it again once that wait is over; with --offline, `hpr motors update` reads \
                 what an earlier one fetched",
                "the bundled catalog, ThrustCurve.org's of October 28, 2026, flies with no \
                 network as it is"
            ]
        );
    }

    #[test]
    fn sizes_print_in_megabytes_with_the_bytes() {
        assert_eq!(megabytes(4_170_078), "4.2 MB (4170078 bytes)");
        assert_eq!(megabytes(0), "0.0 MB (0 bytes)");
    }
}
