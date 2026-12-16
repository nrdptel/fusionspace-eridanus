//! Which ThrustCurve.org data file holds the curve OpenRocket flies for a `.ork` motor's digest
//! ([ADR-161](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0161-openrocket-curves-by-digest.md)):
//! a `.ork` motor takes that file first, from the bundled catalog or when it is fetched, where
//! ThrustCurve holds several files of it with different curves
//! ([ADR-288](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0288-every-solid-motor-ships-in-the-package.md) §3).
//!
//! The table, `data/openrocket-curves.json`, is written by `cargo xtask ork-curves`. It covers
//! every solid motor of OpenRocket 24.12's database
//! ([ADR-434](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0434-m10-2b17-in-three-and-the-motors-a-file-names.md)),
//! each matched by comparing OpenRocket's curve with every bundled file of the motor. Where
//! OpenRocket files one digest under two motors, each has a file of its own. The table holds ids,
//! names and differences, no curve, and lists each digest that matches none. A motor whose digest it lacks
//! takes the bundled catalog's default file with a warning
//! ([`crate::catalog::DesignCurve::warnings`]), or is fetched by name
//! ([ADR-154](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0154-motors-fetched-from-thrustcurve-by-name.md),
//! fetching a motor from ThrustCurve.org by its name).

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

/// The table as committed.
const TABLE: &str = include_str!("../data/openrocket-curves.json");

#[derive(Deserialize)]
struct Table {
    files: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    digest: String,
    simfile_id: String,
}

/// The ThrustCurve ids of the files holding OpenRocket's curve for `digest`: one for each motor
/// OpenRocket files it under, and none where the table lacks it. The digest's letters may be in
/// either case.
pub fn files_for(digest: &str) -> &'static [String] {
    static FILES: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    // The committed table parses (the test below holds it to), so an empty one is never taken.
    let files = FILES.get_or_init(|| {
        serde_json::from_str::<Table>(TABLE).map_or_else(
            |_| HashMap::new(),
            |table| {
                let mut files = HashMap::<String, Vec<String>>::new();
                for entry in table.files {
                    files
                        .entry(entry.digest.to_ascii_lowercase())
                        .or_default()
                        .push(entry.simfile_id);
                }
                files
            },
        )
    });
    files
        .get(&digest.to_ascii_lowercase())
        .map_or(&[], Vec::as_slice)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table parses, gives each digest one file a motor, and gives the three-stage example's A8 the file
    /// whose curve is OpenRocket's (the other certification file of the A8 burns 0.2 s shorter).
    /// It was written from the catalog the crate ships: the catalog's date, and each file one of
    /// its own. Its counts are its rows', and no digest is both matched and unmatched.
    #[test]
    fn the_table_is_the_bundled_catalogs_and_names_openrockets_a8() {
        let table: serde_json::Value = serde_json::from_str(TABLE).unwrap();
        let catalog = crate::catalog::Catalog::bundled().unwrap();
        assert_eq!(
            table["catalog_as_of"], catalog.snapshot.captured,
            "run `cargo xtask ork-curves`"
        );
        let bundled: std::collections::HashSet<&str> = catalog
            .motors
            .iter()
            .flat_map(|motor| &motor.curves)
            .map(|curve| curve.simfile_id.as_str())
            .collect();
        let bound = table["match_bound"].as_f64().unwrap();
        let mut digests = std::collections::HashSet::new();
        let mut shared = Vec::new();
        for row in table["files"].as_array().unwrap() {
            let digest = row["digest"].as_str().unwrap();
            let id = row["simfile_id"].as_str().unwrap();
            assert_eq!(digest, digest.to_ascii_lowercase());
            if !digests.insert(digest) {
                shared.push(row["motor"].as_str().unwrap());
            }
            assert!(bundled.contains(id), "{id} is not a bundled file");
            assert!(row["largest_difference"].as_f64().unwrap() < bound, "{row}");
            assert_eq!(files_for(digest).iter().filter(|f| *f == id).count(), 1);
        }
        // Two digests are two motors' each: the second of each pair.
        assert_eq!(shared, ["Animal Motor Works WT-54-1400", "AeroTech G80T"]);
        let matched = digests.len();
        for row in table["unmatched"].as_array().unwrap() {
            let digest = row["digest"].as_str().unwrap();
            assert!(digests.insert(digest), "{digest} twice");
            assert!(!row["why"].as_str().unwrap().is_empty(), "{row}");
            assert!(files_for(digest).is_empty());
        }
        assert_eq!(table["counts"]["matched"], matched);
        assert_eq!(table["counts"]["unmatched"], digests.len() - matched);
        assert_eq!(table["counts"]["digests"], digests.len());
        // Every solid digest of OpenRocket 24.12's database, not the examples' alone (#1412).
        assert_eq!((digests.len(), matched), (1228, 1142));
        assert_eq!(
            files_for("22aec01287ea1e3b8c6f66b26fe5fea6"),
            ["5f4294d20002e900000004e3"]
        );
        assert_eq!(
            files_for("F3A785E1523935CAF239C7366CF81FEE"),
            ["5f4294d20002e90000000897"]
        );
        assert!(files_for("00000000000000000000000000000000").is_empty());
    }
}
