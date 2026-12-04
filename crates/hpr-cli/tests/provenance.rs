//! Where a result comes from, carried with it (#380, ADR-214): the product system's
//! `principles.md` §2 (*Show the working*) and `data.md` (*Files and exports*, *Copying and typing
//! numbers*). Each export carries the bundled motor catalog's as-of date and how far to trust it;
//! the text names the catalog's date beside a motor taken from it; a CSV header gives each unit in
//! brackets; and every JSON document `hpr` writes is ASCII.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests run the binary and read the files it writes; not the pure core"
)]
#![allow(
    clippy::unwrap_used,
    reason = "the helpers stop at the failure, as `#[test]` functions may (clippy.toml)"
)]

#[path = "support/bin.rs"]
mod bin;
#[path = "support/dates.rs"]
mod dates;

use std::path::{Path, PathBuf};
use std::process::Output;

use hpr::hpr_motor::Catalog;
use serde_json::Value;

/// A design that flies offline with `--motor H54`.
const PROBE: &str = "validation/fixtures/ork/pod-flights/pods-none.ork";

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `args` with `--no-spread` after `sim`, unless it is there. These tests aren't about the
/// apogee's ranges, and the 1,000 more flights behind them would take most of a run's time
/// (decision record ADR-387). The tests of the ranges themselves are `cli.rs`'s, which run
/// `hpr sim` whole.
fn no_spread<'a>(args: &[&'a str]) -> Vec<&'a str> {
    let mut args = args.to_vec();
    if let Some(sim) = args.iter().position(|arg| *arg == "sim")
        && !args.contains(&"--no-spread")
    {
        args.insert(sim + 1, "--no-spread");
    }
    args
}

/// Runs `hpr` offline with an empty cache, its streams piped.
fn run(args: &[&str]) -> Output {
    let cache = tempfile::tempdir().unwrap();
    let output = bin::hpr_command()
        .args(no_spread(args))
        .env("HPR_CACHE_DIR", cache.path())
        .env("HPR_OFFLINE", "1")
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
    output
}

/// The bundled catalog's as-of date: the day its curve files were downloaded.
fn as_of() -> String {
    Catalog::bundled().unwrap().snapshot.captured.clone()
}

/// A JSON file `hpr` wrote, held to be ASCII, then read.
fn ascii_json(text: &str, what: &str) -> Value {
    assert!(text.is_ascii(), "{what} isn't ASCII: {text:.400}");
    serde_json::from_str(text).unwrap()
}

/// `hpr sim`'s JSON recording and the sidecar beside its CSV carry the bundled catalog's as-of
/// date and the trust note `hpr sim --json` has, as `kind` and `trust`; `hpr mc`'s sidecar
/// carries its own note. Before #380 none had a date or a note.
#[test]
fn every_export_carries_the_catalogs_date_and_how_far_to_trust_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let probe = root().join(PROBE).to_string_lossy().into_owned();
    let flight = &["sim", &probe, "--motor", "H54"];
    let printed = ascii_json(
        &String::from_utf8(run(&[&flight[..], &["--json"]].concat()).stdout).unwrap(),
        "hpr sim --json",
    );
    assert_eq!(printed["kind"], "simulated");
    let trust = printed["trust"].as_str().unwrap();
    assert!(trust.starts_with("How far to trust it."), "{trust}");
    run(&[
        &flight[..],
        &["--export", &path("f.csv"), "--export", &path("f.json")],
    ]
    .concat());
    let as_of = as_of();
    for name in ["f.meta.json", "f.json"] {
        let document = ascii_json(&std::fs::read_to_string(path(name)).unwrap(), name);
        assert_eq!(document["catalog_as_of"], as_of.as_str(), "{name}");
        assert_eq!(document["kind"], "simulated", "{name}");
        assert_eq!(document["trust"], trust, "{name}");
        assert_eq!(document["design"], "pods-none.ork", "{name}");
        assert_eq!(
            document["configuration"], printed["design"]["configuration_label"],
            "{name}"
        );
    }
    let recording = ascii_json(&std::fs::read_to_string(path("f.json")).unwrap(), "f.json");
    let keys: Vec<&String> = recording.as_object().unwrap().keys().collect();
    assert_eq!(keys.len(), 8, "{keys:?}");

    let runs = &[
        "mc",
        &probe,
        "--motor",
        "H54",
        "--runs",
        "4",
        "--impulse-sd",
        "0.03",
    ];
    let printed = ascii_json(
        &String::from_utf8(run(&[&runs[..], &["--json"]].concat()).stdout).unwrap(),
        "hpr mc --json",
    );
    run(&[&runs[..], &["--export", &path("runs.csv")]].concat());
    let meta = ascii_json(
        &std::fs::read_to_string(path("runs.meta.json")).unwrap(),
        "runs.meta.json",
    );
    assert_eq!(meta["catalog_as_of"], as_of.as_str());
    assert_eq!(meta["kind"], "simulated");
    assert_eq!(meta["trust"], printed["trust"]);
    assert_ne!(meta["trust"], trust);
}

/// The maps carry them too: a GeoJSON file as foreign members beside `tool` (RFC 7946 section
/// 6.1), a KML file in its `Document`'s description. Before #403 each named only the program.
#[test]
fn the_maps_carry_the_catalogs_date_and_how_far_to_trust_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let probe = root().join(PROBE).to_string_lossy().into_owned();
    let flight = &["sim", &probe, "--motor", "H54"];
    let printed = ascii_json(
        &String::from_utf8(run(&[&flight[..], &["--json"]].concat()).stdout).unwrap(),
        "hpr sim --json",
    );
    let trust = printed["trust"].as_str().unwrap();
    run(&[
        &flight[..],
        &["--export", &path("f.geojson"), "--export", &path("f.kml")],
    ]
    .concat());
    let as_of = as_of();
    let map = ascii_json(
        &std::fs::read_to_string(path("f.geojson")).unwrap(),
        "f.geojson",
    );
    assert_eq!(map["type"], "FeatureCollection");
    assert_eq!(map["catalog_as_of"], as_of.as_str());
    assert_eq!(map["kind"], "simulated");
    assert_eq!(map["trust"], trust);
    let text = std::fs::read_to_string(path("f.geojson")).unwrap();
    let at = |key: &str| text.find(&format!("\"{key}\":")).unwrap();
    assert!(
        at("tool") < at("catalog_as_of") && at("trust") < at("features"),
        "{text:.300}"
    );

    let kml = std::fs::read_to_string(path("f.kml")).unwrap();
    let document = kml.split("<Placemark>").next().unwrap();
    let escaped = trust
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;");
    assert!(
        document.contains(&format!(
            "<description>Motor catalog as of {as_of}. {escaped}</description>"
        )),
        "{document}"
    );
}

/// A Thrift compact-protocol varint: seven bits a byte, low first, the high bit set on all but
/// the last.
fn varint(mut n: usize) -> Vec<u8> {
    let mut out = Vec::new();
    while n >= 0x80 {
        out.push((n & 0x7f) as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
    out
}

/// A Parquet file carries the JSON recording's fields, in its order, as key-value metadata after
/// the program's three pairs; the plot gives the catalog's date above its title block's line.
/// Before #403 the Parquet file named only the program and the plot gave no date.
#[test]
fn the_parquet_file_and_the_plot_carry_the_catalogs_date() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let probe = root().join(PROBE).to_string_lossy().into_owned();
    run(&[
        "sim",
        &probe,
        "--motor",
        "H54",
        "--export",
        &path("f.json"),
        "--export",
        &path("f.parquet"),
        "--plot",
        &path("f.svg"),
    ]);
    let recording = ascii_json(&std::fs::read_to_string(path("f.json")).unwrap(), "f.json");
    // Each `KeyValue` as `parquet.thrift` and the compact protocol write it: the key (field 1, a
    // binary: 0x18) and the value (field 2 by delta 1: 0x18), each a varint length and its bytes,
    // then a stop; the five one after another, after the program's `designation`.
    let mut pairs = b"FS-ACHERNAR \xc2\xb7 SW \xc2\xb7 TOOL 001\x00".to_vec();
    for key in ["design", "configuration", "catalog_as_of", "kind", "trust"] {
        let value = recording[key].as_str().unwrap();
        pairs.push(0x18);
        pairs.extend(varint(key.len()));
        pairs.extend(key.as_bytes());
        pairs.push(0x18);
        pairs.extend(varint(value.len()));
        pairs.extend(value.as_bytes());
        pairs.push(0x00);
    }
    assert_eq!(recording["catalog_as_of"], as_of().as_str());
    assert!(recording["trust"].as_str().unwrap().len() > 127);
    let parquet = std::fs::read(path("f.parquet")).unwrap();
    assert!(
        parquet.windows(pairs.len()).any(|w| w == pairs.as_slice()),
        "f.parquet lacks the recording's pairs"
    );

    // The figure's title block ends with its data: its CSV and the catalog's date, which the
    // CSV's sidecar carries too.
    let svg = std::fs::read_to_string(path("f.svg")).unwrap();
    let date = format!(">as of {}</text>\n</g>\n</svg>\n", as_of());
    assert!(svg.ends_with(&date), "{svg}");
    assert!(svg.contains(">DATA</text>"), "{svg}");
    assert!(svg.contains(">f.plot.csv</text>"), "{svg}");
    assert!(svg.contains(">MOTOR CATALOG</text>"), "{svg}");
    assert_eq!(svg.matches(&as_of()).count(), 1);
    let meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path("f.plot.meta.json")).unwrap()).unwrap();
    assert_eq!(meta["catalog_as_of"], as_of().as_str());
    assert_eq!(meta["kind"], "simulated");
}

/// The text names the catalog's as-of date beside a motor taken from it, as JSON does.
#[test]
fn the_text_dates_a_motor_from_the_bundled_catalog() {
    let probe = root().join(PROBE).to_string_lossy().into_owned();
    let text = String::from_utf8(run(&["sim", &probe, "--motor", "H54"]).stdout).unwrap();
    let as_of = as_of();
    // The text writes the day in words, as a sentence does; the JSON below keeps it as stored.
    assert!(
        text.contains(&format!(
            "168H54-10A (from the bundled catalog, as of {})",
            dates::in_words(&as_of)
        )),
        "{text}"
    );
    let document = ascii_json(
        &String::from_utf8(run(&["sim", &probe, "--motor", "H54", "--json"]).stdout).unwrap(),
        "hpr sim --json",
    );
    assert_catalog_source(&document["motors"][0]["source"], "H54", &as_of);
}

/// Both CSV files give each column's unit in brackets after its words, in ASCII, as `data.md`
/// writes a header (`time [s]`); before #380 the header was the names, `time_s`.
#[test]
fn a_csv_header_gives_each_unit_in_brackets() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let probe = root().join(PROBE).to_string_lossy().into_owned();
    run(&["sim", &probe, "--motor", "H54", "--export", &path("f.csv")]);
    run(&[
        "mc",
        &probe,
        "--motor",
        "H54",
        "--runs",
        "2",
        "--export",
        &path("runs.csv"),
    ]);
    // The columns with no unit: numbers of their own kind, scales, words and counts.
    let unitless = |cell: &str| {
        cell == "mach"
            || cell.starts_with("attitude ")
            || cell.ends_with(" coefficient")
            || cell.ends_with(" scale")
            || cell.ends_with(" mach")
            || [
                "index",
                "outcome",
                "failed at",
                "reason",
                "termination",
                "flags",
            ]
            .contains(&cell)
    };
    for (name, first) in [("f.csv", "time [s]"), ("runs.csv", "index")] {
        let text = std::fs::read_to_string(path(name)).unwrap();
        let header = text.lines().next().unwrap();
        assert!(header.is_ascii(), "{name}: {header}");
        let cells: Vec<&str> = header.split(',').collect();
        assert_eq!(cells[0], first, "{name}");
        for cell in &cells {
            assert!(!cell.contains('_'), "{name}: {cell}");
            let bracketed = cell.ends_with(']') && cell.contains(" [");
            assert!(bracketed || unitless(cell), "{name}: {cell}");
        }
    }
}

/// Every JSON document `hpr` writes is ASCII: `--json`, the recordings and the sidecars, even
/// with the designation's middle dots and a design whose file name has a letter outside ASCII,
/// each written as its escape and read back as itself.
#[test]
fn every_json_document_is_ascii() {
    let folder = tempfile::tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_string_lossy().into_owned();
    let design = path("Mjölnir.ork");
    std::fs::copy(root().join(PROBE), &design).unwrap();
    let printed = String::from_utf8(
        run(&[
            "sim",
            &design,
            "--motor",
            "H54",
            "--json",
            "--export",
            &path("f.csv"),
            "--export",
            &path("f.json"),
            "--export",
            &path("f.geojson"),
        ])
        .stdout,
    )
    .unwrap();
    let printed = ascii_json(&printed, "hpr sim --json");
    assert_eq!(
        printed["tool"]["designation"],
        "FS-ACHERNAR · SW · TOOL 001"
    );
    assert_eq!(printed["design"]["file"], "Mjölnir.ork");
    for name in ["f.meta.json", "f.json", "f.geojson"] {
        let text = std::fs::read_to_string(path(name)).unwrap();
        assert!(text.contains("FS-ACHERNAR \\u00b7 SW"), "{name}");
        let document = ascii_json(&text, name);
        assert_eq!(
            document["tool"]["designation"], "FS-ACHERNAR · SW · TOOL 001",
            "{name}"
        );
    }
    let meta = ascii_json(
        &std::fs::read_to_string(path("f.meta.json")).unwrap(),
        "f.meta.json",
    );
    assert_eq!(meta["design"], "Mjölnir.ork");
}

/// A `.ork` motor with no curve in the file, which the reader finds in the bundled catalog, is
/// dated as one named with `--motor` is: before this, `level-1.ork`'s H170M printed as "the
/// design's" with no date.
#[test]
fn a_design_motor_found_in_the_catalog_is_dated() {
    let design = root()
        .join("validation/fixtures/ork/guides/level-1.ork")
        .to_string_lossy()
        .into_owned();
    let as_of = as_of();
    let text = String::from_utf8(run(&["sim", &design]).stdout).unwrap();
    assert!(
        text.contains(&format!(
            "motor: 1 × H170M (from the bundled catalog, as of {})",
            dates::in_words(&as_of)
        )),
        "{text}"
    );
    let document = ascii_json(
        &String::from_utf8(run(&["sim", &design, "--json"]).stdout).unwrap(),
        "hpr sim --json",
    );
    assert_catalog_source(&document["motors"][0]["source"], "H170M", &as_of);
    // A motor whose curve the file holds stays the design's.
    let embedded = root()
        .join("crates/hpr-format/fixtures/embedded-curve-0.1.hpr")
        .to_string_lossy()
        .into_owned();
    let document = ascii_json(
        &String::from_utf8(run(&["sim", &embedded, "--json"]).stdout).unwrap(),
        "hpr sim --json",
    );
    assert_eq!(document["motors"][0]["source"]["kind"], "design");
}

/// A catalog motor `hpr convert` writes says the catalog's date after the line naming the program:
/// a `;` comment in a `.eng` file and an XML comment in a `.rse` file, each read back as the motor
/// it was. The Estes F15's curve is a `.rse` file and the H54's a `.eng` one, so both are written
/// both ways. A motor file given on the command line says nothing of the catalog. Before #409
/// none had a date.
#[test]
fn a_converted_catalog_motor_carries_the_catalogs_date() {
    let scratch = tempfile::tempdir().unwrap();
    let line = format!(
        "Copied from the bundled motor catalog as of {}, the day its curve files were downloaded",
        as_of()
    );
    for motor in ["F15", "H54"] {
        for (extension, expected) in [
            ("eng", format!("; {line}")),
            ("rse", format!("<!-- {line} -->")),
        ] {
            let path = scratch.path().join(format!("{motor}.{extension}"));
            run(&["convert", motor, path.to_str().unwrap()]);
            let text = std::fs::read_to_string(&path).unwrap();
            let lines: Vec<&str> = text.lines().collect();
            assert!(
                hpr::hpr_core::tool::is_stamp(
                    lines[0]
                        .trim_start_matches(';')
                        .trim_start_matches("<!--")
                        .trim_end_matches("-->")
                ),
                "{motor}.{extension}: {text:.300}"
            );
            assert_eq!(lines[1], expected, "{motor}.{extension}");
            // The file still reads, and a .eng file keeps the line with its first motor.
            if extension == "eng" {
                let read = hpr::hpr_motor::eng::parse(&text).unwrap().value;
                assert_eq!(read.entries[0].comments[0], format!(" {line}"));
            } else {
                hpr::hpr_motor::rse::parse(&text).unwrap();
            }
        }
    }
    let from_file = scratch.path().join("from-file.rse");
    run(&[
        "convert",
        root()
            .join("crates/hpr-motor/data/thrustcurve/curves/5f923edb1bca5800041716ab.rse")
            .to_str()
            .unwrap(),
        from_file.to_str().unwrap(),
    ]);
    let text = std::fs::read_to_string(&from_file).unwrap();
    assert!(!text.contains("motor catalog"), "{text:.300}");
}

/// A flight's catalog motor source: dated by the catalog, and naming by ThrustCurve.org's ids the
/// one motor `name` finds and one of that motor's own curve files.
fn assert_catalog_source(source: &serde_json::Value, name: &str, as_of: &str) {
    let catalog = hpr::hpr_motor::Catalog::bundled().unwrap();
    let found = catalog.find(name).collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "{name} finds one motor");
    let motor = found[0];
    assert_eq!(source["kind"], "catalog", "{source}");
    assert_eq!(source["as_of"], as_of, "{source}");
    assert_eq!(source["motor_id"], motor.motor_id.as_str(), "{source}");
    let simfile_id = source["simfile_id"].as_str().unwrap();
    assert!(
        motor
            .curves
            .iter()
            .any(|curve| curve.simfile_id == simfile_id),
        "{source}"
    );
}
