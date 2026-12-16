//! Which bundled ThrustCurve.org file holds the curve OpenRocket flies, for every solid motor of
//! OpenRocket's database (ADR-161, ADR-434): the table `hpr sim` and the `.ork` reader pick a
//! design file's curve by, from the digest the file records.
//!
//! For each solid digest of OpenRocket 24.12's database (`corpus-out/openrocket-motors.json`,
//! ADR-067), the command takes the bundled catalog's motors of that maker and designation, and
//! compares the curve of each of their files with OpenRocket's: the largest difference in thrust
//! at any sample time of either curve, over OpenRocket's peak thrust. A file matches when that is
//! under [`MATCH`]; of the matches, the one with the least difference is written, and of files
//! equal in thrust, the one whose masses (the propellant's and the dry motor's, as its own header
//! gives them) are nearest OpenRocket's. A digest with no match is listed with why. Every solid
//! motor's files ship in the package (ADR-288), so nothing is fetched.
//!
//! The database files some digests under two names. Each name is matched alone, among its own
//! motor's files, since a design finds its motor by name first. Two names of two motors get a row
//! each; two names of one motor share a row.
//!
//! [`TABLE`] holds ids, names and differences only, no curve, as ADR-161 §3 set. OpenRocket's
//! database states no terms (ADR-067), so none of its curves is copied. The database is
//! OpenRocket's own, so the table says nothing of any private design.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use hpr_motor::catalog::{Catalog, CurveFormat, bundled_curve_text};
use hpr_motor::{SolidMotor, ThrustCurve};
use serde_json::{Value, json};

/// The table, as `hpr sim` reads it.
pub(crate) const TABLE: &str = "crates/hpr-motor/data/openrocket-curves.json";

/// A file matches OpenRocket's curve when no thrust differs by more than this share of
/// OpenRocket's peak thrust. On 2026-12-16 the matched files were within 0.76% of it, all but two
/// of them within a thousandth of a percent. Of the motors' other files the farthest inside the
/// bound was 0.95% from it, and the nearest outside 1.15%.
const MATCH: f64 = 0.01;

pub const USAGE: &str = "\
  ork-curves [--check]     Match every solid motor of OpenRocket 24.12's database to the
                           bundled ThrustCurve.org file holding its curve, and write
                           crates/hpr-motor/data/openrocket-curves.json, the table a .ork
                           motor's curve is picked by. Needs corpus-out/openrocket-motors.json.
                           --check writes nothing, and fails if the table would change.";

/// Runs `cargo xtask ork-curves`.
pub fn run(args: &[String]) -> Result<(), String> {
    let check = match args {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => return Err(format!("ork-curves takes only --check\n\n{USAGE}")),
    };
    let root = crate::ork::root()?;
    let matches = match_all(&root)?;
    let text = matches.table()?;
    let path = root.join(TABLE);
    if check {
        let committed =
            fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        if committed != text {
            return Err(format!("{TABLE} is stale; run `cargo xtask ork-curves`"));
        }
    } else {
        fs::write(&path, text).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    matches.print(if check { "checked" } else { "wrote" });
    Ok(())
}

/// A bundled file of a motor the catalog gives for a name, as the file alone describes it.
struct Candidate {
    motor_id: String,
    simfile_id: String,
    /// Its curve, its case and its header's masses.
    own: SolidMotor,
    /// The same file with the masses of the catalog's entry, which are its default file's.
    entry: SolidMotor,
    /// Whether it is the entry's default file.
    default: bool,
}

/// A digest with a matching file.
struct Matched {
    digest: String,
    /// The names the database files the digest under that are this file's motor.
    motors: Vec<String>,
    /// Its other names for the digest, where the bundled catalog has no motor of the name.
    also_named: Vec<String>,
    simfile_id: String,
    /// The largest difference in thrust from OpenRocket's curve, over its peak.
    thrust: f64,
    /// The larger difference of the propellant's and the dry motor's mass from OpenRocket's, over
    /// its loaded mass, with the file's own masses, and with the catalog entry's.
    mass: f64,
    entry_mass: f64,
    default: bool,
    /// The difference in thrust of the motor's default file, which flew for the digest before the
    /// table held it.
    default_thrust: f64,
    /// The other candidates' differences in thrust.
    others: Vec<f64>,
}

/// Why a digest has no match, for the table's counts.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Why {
    /// Two different motors of the database share the digest, or HPR Sim refuses its motor.
    NotSupplied,
    /// The bundled catalog has no motor of the maker and designation with a file that flies.
    NoMotor,
    /// It has, but none of its files is within [`MATCH`].
    NoFile,
}

struct Matches {
    as_of: String,
    matched: Vec<Matched>,
    /// Each digest with no match, its motor, and why.
    unmatched: Vec<(String, String, Why, String)>,
}

/// Every solid digest of OpenRocket's database against the bundled files.
fn match_all(root: &Path) -> Result<Matches, String> {
    let supply = crate::ork_supply::Supply::load(root, true)?;
    if !supply.is_present() {
        return Err(format!(
            "{} is missing: run validation/oracles/openrocket/motor_database.py (ADR-067)",
            crate::ork_supply::RECORD
        ));
    }
    if let Some(problem) = supply.failure() {
        return Err(problem);
    }
    let catalog = Catalog::bundled().map_err(|error| error.to_string())?;
    let mut matches = Matches {
        as_of: catalog.snapshot.captured.clone(),
        matched: Vec::new(),
        unmatched: Vec::new(),
    };
    for (digest, names) in supply.solids() {
        // A file for each name, among that name's own motor's: a design finds its motor by name,
        // and takes the digest's file only where it is that motor's.
        let mut rows: Vec<Matched> = Vec::new();
        let mut failed: Vec<(String, Why, String)> = Vec::new();
        for (maker, designation) in names {
            let name = format!("{maker} {designation}");
            let found = match (supply.why_not_supplied(digest), supply.curves().get(digest)) {
                (None, Some(openrocket)) => {
                    let candidates = bundled_files(catalog, maker, designation)?;
                    nearest(digest, &name, openrocket, &candidates)
                }
                (why, _) => Err((
                    Why::NotSupplied,
                    why.unwrap_or_else(|| "the survey supplies no curve for it".to_owned()),
                )),
            };
            match found {
                Ok(found) => match rows.iter_mut().find(|r| r.simfile_id == found.simfile_id) {
                    Some(row) => row.motors.push(name),
                    None => rows.push(found),
                },
                Err((kind, why)) => failed.push((name, kind, why)),
            }
        }
        if let Some(first) = rows.first_mut() {
            for (name, kind, why) in failed {
                if kind != Why::NoMotor {
                    return Err(format!(
                        "{digest}: {name} has no match where another of its names has ({why}); the \
                         table has no row that says so"
                    ));
                }
                first.also_named.push(name);
            }
            matches.matched.append(&mut rows);
        } else {
            let names: Vec<&str> = failed.iter().map(|row| row.0.as_str()).collect();
            let names = names.join(", ");
            let (_, kind, why) = failed
                .into_iter()
                .max_by_key(|row| row.1)
                .ok_or_else(|| format!("{digest}: the database gives it no name"))?;
            matches.unmatched.push((digest.clone(), names, kind, why));
        }
    }
    Ok(matches)
}

/// The candidate whose curve is OpenRocket's; why, where none is.
fn nearest(
    digest: &str,
    motor: &str,
    openrocket: &SolidMotor,
    candidates: &[Candidate],
) -> Result<Matched, (Why, String)> {
    // Rounded, so a difference under a millionth decides nothing.
    let mut compared: Vec<(&Candidate, f64, f64)> = candidates
        .iter()
        .map(|candidate| {
            (
                candidate,
                rounded(largest_difference(
                    openrocket.curve(),
                    candidate.own.curve(),
                )),
                rounded(mass_difference(openrocket, &candidate.own)),
            )
        })
        .collect();
    // Stable: of files alike in both, the order `hpr sim` would take them in.
    compared.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)));
    match compared.first() {
        None => Err((
            Why::NoMotor,
            "the bundled catalog has no motor of that maker and designation with a file that flies"
                .to_owned(),
        )),
        Some((found, thrust, mass)) if *thrust < MATCH => Ok(Matched {
            digest: digest.to_owned(),
            motors: vec![motor.to_owned()],
            also_named: Vec::new(),
            simfile_id: found.simfile_id.clone(),
            thrust: *thrust,
            mass: *mass,
            entry_mass: rounded(mass_difference(openrocket, &found.entry)),
            default: found.default,
            default_thrust: compared
                .iter()
                .find(|c| c.0.default && c.0.motor_id == found.motor_id)
                .map_or(f64::NAN, |c| c.1),
            others: compared.iter().skip(1).map(|c| c.1).collect(),
        }),
        Some(_) => Err((
            Why::NoFile,
            format!(
                "none of the motor's bundled files is within {MATCH} of the peak thrust: {}",
                compared
                    .iter()
                    .map(|c| format!("{} is {:.3} from it", c.0.simfile_id, c.1))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )),
    }
}

/// Every file that flies of the motors the bundled catalog holds for `manufacturer` and
/// `designation`, in the order `hpr sim` takes them.
fn bundled_files(
    catalog: &Catalog,
    manufacturer: &str,
    designation: &str,
) -> Result<Vec<Candidate>, String> {
    let mut files = Vec::new();
    for motor in catalog.find_for_design(manufacturer, designation, None, None) {
        let default = motor.default_curve().map(|curve| curve.simfile_id.clone());
        for curve in motor.ranked_curves() {
            let text = bundled_curve_text(&curve.file).ok_or_else(|| {
                format!("the bundled catalog lists {} without its file", curve.file)
            })?;
            let own = match curve.format {
                CurveFormat::Rasp => hpr::Motor::from_eng(text),
                CurveFormat::RockSim => hpr::Motor::from_rse(text),
                other => return Err(format!("{}: a format of its own, {other:?}", curve.file)),
            };
            // A file that makes no motor by its own header (one calls itself a hybrid's) is no
            // candidate: its curve would fly with masses that aren't its own.
            let (Ok(own), Ok(entry)) = (own, motor.motor(curve, text)) else {
                continue;
            };
            files.push(Candidate {
                motor_id: motor.motor_id.clone(),
                default: default.as_deref() == Some(curve.simfile_id.as_str()),
                simfile_id: curve.simfile_id.clone(),
                own: own.solid_motor().clone(),
                entry,
            });
        }
    }
    Ok(files)
}

impl Matches {
    /// How many digests have a matching file: fewer than the rows, as a digest two motors share
    /// has a row for each.
    fn matched_digests(&self) -> usize {
        self.matched
            .iter()
            .map(|row| row.digest.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    }

    /// How many digests are unmatched for each reason.
    fn count(&self, kind: Why) -> usize {
        self.unmatched.iter().filter(|row| row.2 == kind).count()
    }

    /// The matched motors whose catalog entry's masses are more than `share` of the loaded mass
    /// from OpenRocket's.
    fn entry_masses_off(&self, share: f64) -> usize {
        self.matched.iter().filter(|m| m.entry_mass > share).count()
    }

    /// The table's text: a row a line, so a change shows as the rows it moves.
    fn table(&self) -> Result<String, String> {
        let about = "For every solid motor of OpenRocket 24.12's database, by the digest a .ork \
                     records, the bundled ThrustCurve.org file holding the curve OpenRocket flies, \
                     one for each motor OpenRocket files the digest under: written by `cargo xtask ork-curves` (ADR-161, ADR-434). largest_difference is \
                     the largest difference in thrust from OpenRocket's curve, over its peak \
                     thrust; mass_difference the larger difference of the propellant's and the dry \
                     motor's mass, as the file's own header gives them, from OpenRocket's, over its \
                     loaded mass. also_named gives a digest's names that no bundled motor has. \
                     unmatched lists each digest with no such file, and why.";
        let head = [
            ("about", json!(about)),
            ("openrocket", json!("24.12")),
            ("catalog_as_of", json!(self.as_of)),
            ("match_bound", json!(MATCH)),
            (
                "counts",
                json!(BTreeMap::from([
                    ("digests", self.matched_digests() + self.unmatched.len()),
                    ("matched", self.matched_digests()),
                    ("unmatched", self.unmatched.len()),
                ])),
            ),
        ];
        let files: Vec<Value> = self
            .matched
            .iter()
            .map(|m| {
                let mut row = json!({
                    "digest": m.digest,
                    "motor": m.motors.join(", "),
                    "simfile_id": m.simfile_id,
                    "largest_difference": m.thrust,
                    "mass_difference": m.mass,
                });
                if !m.also_named.is_empty() {
                    row["also_named"] = json!(m.also_named.join(", "));
                }
                row
            })
            .collect();
        let unmatched: Vec<Value> = self
            .unmatched
            .iter()
            .map(|(digest, motor, _, why)| json!({"digest": digest, "motor": motor, "why": why}))
            .collect();
        let mut text = String::from("{\n");
        let written = |error: std::fmt::Error| error.to_string();
        for (key, value) in head {
            writeln!(text, "  \"{key}\": {value},").map_err(written)?;
        }
        for (key, rows, end) in [("files", files, ","), ("unmatched", unmatched, "")] {
            let rows: Vec<String> = rows.iter().map(|row| format!("    {row}")).collect();
            writeln!(text, "  \"{key}\": [\n{}\n  ]{end}", rows.join(",\n")).map_err(written)?;
        }
        text.push_str("}\n");
        Ok(text)
    }

    /// The counts the pages and ADR-434 quote.
    fn print(&self, verb: &str) {
        let others: Vec<f64> = self.matched.iter().flat_map(|m| m.others.clone()).collect();
        let largest = |values: &mut dyn Iterator<Item = f64>| values.fold(0.0, larger);
        println!(
            "{verb} {TABLE}: {} solid digests of OpenRocket 24.12's database, {} matched to a \
             bundled file, {} not ({} with no motor of the name in the catalog, {} with no file \
             within {MATCH}, {} whose digest two motors share or whose motor HPR Sim refuses)",
            self.matched_digests() + self.unmatched.len(),
            self.matched_digests(),
            self.unmatched.len(),
            self.count(Why::NoMotor),
            self.count(Why::NoFile),
            self.count(Why::NotSupplied),
        );
        println!(
            "  names: {} files, as {} of the matched digests are two motors'; {} more names are no \
             bundled motor's",
            self.matched.len(),
            self.matched.len() - self.matched_digests(),
            self.matched
                .iter()
                .map(|m| m.also_named.len())
                .sum::<usize>(),
        );
        println!(
            "  thrust: the files' largest difference {}, {} of them above 0.00001; the motors' {} \
             other files: {} within {MATCH}, the farthest of those {}, the nearest beyond it {}",
            largest(&mut self.matched.iter().map(|m| m.thrust)),
            self.matched.iter().filter(|m| m.thrust > 1e-5).count(),
            others.len(),
            others.iter().filter(|&&d| d < MATCH).count(),
            largest(&mut others.iter().copied().filter(|&d| d < MATCH)),
            others
                .iter()
                .copied()
                .filter(|&d| d >= MATCH)
                .fold(f64::INFINITY, f64::min),
        );
        println!(
            "  files: {} of them are not their motor's default file; {} of those hold another curve \
             than the default's, {MATCH} of the peak or more apart",
            self.matched.iter().filter(|m| !m.default).count(),
            self.matched
                .iter()
                .filter(|m| !m.default && (m.default_thrust >= MATCH || m.default_thrust.is_nan()))
                .count(),
        );
        println!(
            "  masses, over the loaded mass: the file's own are OpenRocket's to 0.000001 on {} of \
             the {} (the largest difference {}); the catalog entry's are more than 0.001 off on \
             {}, 0.01 on {}, 0.05 on {} (the largest {})",
            self.matched.iter().filter(|m| m.mass <= 1e-6).count(),
            self.matched.len(),
            largest(&mut self.matched.iter().map(|m| m.mass)),
            self.entry_masses_off(0.001),
            self.entry_masses_off(0.01),
            self.entry_masses_off(0.05),
            largest(&mut self.matched.iter().map(|m| m.entry_mass)),
        );
    }
}

/// The largest difference in thrust between two curves at any sample time of either, over the
/// first's peak thrust.
fn largest_difference(reference: &ThrustCurve, other: &ThrustCurve) -> f64 {
    let largest = reference
        .times_s()
        .iter()
        .chain(other.times_s())
        .map(|&t| (reference.thrust_n(t) - other.thrust_n(t)).abs())
        .fold(0.0, larger);
    largest / reference.peak_thrust_n()
}

/// The larger of two numbers, or NaN where either is: `f64::max` would drop it, and a curve that
/// gives no thrust somewhere would read as a match.
fn larger(a: f64, b: f64) -> f64 {
    if a.is_nan() || a > b { a } else { b }
}

/// The larger difference of the propellant's and the dry motor's mass between two motors, over
/// the first's loaded mass.
fn mass_difference(reference: &SolidMotor, other: &SolidMotor) -> f64 {
    let propellant =
        (reference.propellant_initial_mass_kg() - other.propellant_initial_mass_kg()).abs();
    let dry = (reference.dry().mass_kg - other.dry().mass_kg).abs();
    propellant.max(dry) / (reference.propellant_initial_mass_kg() + reference.dry().mass_kg)
}

/// Six decimals: the table's differences, short enough to read.
fn rounded(value: f64) -> f64 {
    (value * 1e6).round() / 1e6
}
