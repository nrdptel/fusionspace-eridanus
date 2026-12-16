//! Which ThrustCurve.org data file holds the curve OpenRocket flies for a `.ork` motor's digest
//! ([ADR-161](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0161-openrocket-curves-by-digest.md)):
//! a `.ork` motor takes that file first, from the bundled catalog or when it is fetched, where
//! ThrustCurve holds several files of it with different curves
//! ([ADR-288](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0288-every-solid-motor-ships-in-the-package.md) §3).
//!
//! The table, `data/openrocket-curves.json`, is written by `cargo xtask ork-curves`. It covers
//! every solid motor of OpenRocket 24.12's database
//! ([ADR-434](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0434-m10-2b17-in-three-and-the-motors-a-file-names.md)),
//! each matched by comparing OpenRocket's curve with every bundled file of the motor; it holds
//! ids alone, no curve, and lists each digest that matches none. A motor whose digest it lacks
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

/// The ThrustCurve id of the file holding OpenRocket's curve for `digest`, if the table has it;
/// the digest's letters in either case.
pub fn file_for(digest: &str) -> Option<String> {
    static FILES: OnceLock<HashMap<String, String>> = OnceLock::new();
    // The committed table parses (the test below holds it to), so an empty one is never taken.
    let files = FILES.get_or_init(|| {
        serde_json::from_str::<Table>(TABLE).map_or_else(
            |_| HashMap::new(),
            |table| {
                table
                    .files
                    .into_iter()
                    .map(|entry| (entry.digest.to_ascii_lowercase(), entry.simfile_id))
                    .collect()
            },
        )
    });
    files.get(&digest.to_ascii_lowercase()).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table parses, names each digest once, and gives the three-stage example's A8 the file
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
        for row in table["files"].as_array().unwrap() {
            let digest = row["digest"].as_str().unwrap();
            let id = row["simfile_id"].as_str().unwrap();
            assert!(digests.insert(digest), "{digest} twice");
            assert!(bundled.contains(id), "{id} is not a bundled file");
            assert!(row["largest_difference"].as_f64().unwrap() < bound, "{row}");
            assert_eq!(file_for(digest).as_deref(), Some(id));
        }
        let matched = digests.len();
        for row in table["unmatched"].as_array().unwrap() {
            let digest = row["digest"].as_str().unwrap();
            assert!(digests.insert(digest), "{digest} twice");
            assert!(!row["why"].as_str().unwrap().is_empty(), "{row}");
            assert_eq!(file_for(digest), None);
        }
        assert_eq!(table["counts"]["matched"], matched);
        assert_eq!(table["counts"]["unmatched"], digests.len() - matched);
        assert_eq!(table["counts"]["digests"], digests.len());
        // Every solid digest of OpenRocket 24.12's database, not the examples' alone (#1412).
        assert_eq!((digests.len(), matched), (1228, 1142));
        assert_eq!(
            file_for("22aec01287ea1e3b8c6f66b26fe5fea6").as_deref(),
            Some("5f4294d20002e900000004e3")
        );
        assert_eq!(
            file_for("F3A785E1523935CAF239C7366CF81FEE").as_deref(),
            Some("5f4294d20002e90000000897")
        );
        assert_eq!(file_for("00000000000000000000000000000000"), None);
    }
}
