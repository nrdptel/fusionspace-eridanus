//! An offline motor catalog: motor metadata, thrust curves, and each curve's provenance and
//! license.
//!
//! [`Catalog::bundled`] is the catalog compiled into the crate: ThrustCurve.org's whole solid
//! catalog, captured 2026-10-28, with 1,004 motors and 1,701 curve files; 80 of the motors have no
//! file that reads, and can't fly. Every lookup reads it ([ADR-302][adr-302]). The decision record
//! on solid motors and the first bundled catalog is [ADR-005][adr-005]. Newer curves are fetched
//! and cached by `hpr-net`, the online layer that starts at [M5.1][m5-1].
//!
//! Every figure a motor lists in the bundled index comes from its curve file alone, written by
//! `cargo xtask motor-catalog` (the rule [ADR-186][adr-186] set, issue #295). ThrustCurve.org
//! grants no license for its API's motor records and reserves copyright. [ADR-287][adr-287] lets
//! the project use those records as published facts, with credit, so each motor also carries its
//! record's [`StatedFigures`], and each curve file its [`CurveCheck`] against them, the 1% rule
//! of [ADR-005][adr-005]. A motor flies its [`CatalogMotor::default_curve`], a passing file
//! where it has one ([ADR-298][adr-298]). [ADR-288][adr-288] plans the whole solid catalog for
//! [M5.7][m5-7].
//!
//! Size, masses and delays are the file header's; total impulse, average and peak thrust and burn
//! time are worked out from the curve by [`ThrustCurve`]'s own methods, the ones the simulator
//! flies (the trapezoid integral and the NFPA 1125 burn window; their definitions and sources are
//! on [`crate::curve`]). Only the
//! names that identify a motor (ThrustCurve.org's id for it, designation, maker, single-use or
//! reload, case, propellant) and the file's provenance (its ThrustCurve.org data-file id, who
//! produced the data, its license and the download date) are written by hand, in the command's
//! table.
//!
//! The index keeps the units motor files and catalogs use (mm, g, N·s, N, s), in fields named for
//! them. [`CatalogMotor::motor`] converts to SI and takes the envelope (diameter, length and
//! masses) from the index rather than the curve file's header. In the bundled index the two are
//! the same; another index (from [`Catalog::from_json`]) can correct a header that is wrong
//! ([Loft lesson L43][l43]: one said 75 mm for a 54 mm motor).
//!
//! [adr-005]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-005-solid-motors-statistics-consumption-grains-file-models-and-the-bundled-catalog-2026-09-17
//! [adr-186]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-186-the-data-network-and-python-fixes-of-release-01-2026-10-06
//! [adr-287]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-287-thrustcurveorgs-motor-records-used-as-published-facts-2026-10-20
//! [adr-288]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-288-every-solid-motor-ships-in-the-package-2026-10-21
//! [adr-298]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0298-every-solid-motor-in-four-increments.md
//! [adr-302]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0302-every-motor-by-name.md
//! [l43]: https://hpr.fusionspace.co/decisions-and-roadmap.html#l43
//! [m5-1]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m5-1
//! [m5-7]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m5-7

use serde::{Deserialize, Serialize};

use std::borrow::Cow;
use std::collections::BTreeSet;

use crate::bundled;
use crate::class::ImpulseClass;
use crate::curve::ThrustCurve;
use crate::delay::{Delay, DelayList};
use crate::error::MotorError;
use crate::motor::SolidMotor;
use crate::text::{ParseWarning, WarningKind};
use crate::{eng, rse};

/// The bundled index's text, as a static: each use of the constant compiled apart would add
/// another copy of its 2 MB to the binary.
static BUNDLED_INDEX: &str = bundled::CATALOG_JSON;

/// A motor catalog.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Catalog {
    /// Where the curve files come from.
    pub source: String,
    /// Where and when the curve files were downloaded.
    pub snapshot: Snapshot,
    /// The rule that chose the curves.
    pub selection: String,
    /// The motors.
    pub motors: Vec<CatalogMotor>,
    /// The snapshot's files the index leaves out, each with its reason.
    #[serde(default)]
    pub left_out: Vec<LeftOut>,
}

/// A snapshot file a catalog leaves out, and why: a file whose uploader restricted it, or one
/// that can't be read as one motor's curve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftOut {
    /// ThrustCurve.org's data-file id.
    pub simfile_id: String,
    /// ThrustCurve.org's id for the motor the file is listed under.
    pub motor_id: String,
    /// Why it is left out.
    pub reason: String,
}

/// Where and when a catalog's curve files were downloaded. Each file's own URL and SHA-256 are on
/// its [`CatalogCurve`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    /// The site the files were downloaded from.
    pub files_url: String,
    /// The download date, `YYYY-MM-DD` (the latest, if the files were downloaded on several).
    pub captured: String,
}

/// Whether a motor is used once or reloaded into a reusable case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum MotorType {
    /// A single-use motor (ThrustCurve `SU`).
    #[serde(rename = "SU")]
    SingleUse,
    /// A reload for a reusable case (ThrustCurve `reload`).
    #[serde(rename = "reload")]
    Reload,
    /// A hybrid motor (ThrustCurve `hybrid`). ThrustCurve lists them; HPR Sim doesn't model them (COTS
    /// solids only), and the bundled catalog has none.
    #[serde(rename = "hybrid")]
    Hybrid,
}

/// One motor's catalog entry, in the units motor files use.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatalogMotor {
    /// ThrustCurve.org's id for the motor.
    pub motor_id: String,
    /// Manufacturer name.
    pub manufacturer: String,
    /// Manufacturer abbreviation.
    pub manufacturer_abbrev: String,
    /// Full designation, such as `1266J760-19A`.
    pub designation: String,
    /// Common name, such as `J760`.
    pub common_name: String,
    /// Impulse class letter.
    pub impulse_class: ImpulseClass,
    /// Single-use or reload.
    pub motor_type: MotorType,
    /// The case a reload fits, such as `Pro54-3G`.
    pub case_info: Option<String>,
    /// The propellant.
    pub prop_info: Option<String>,
    /// Available delays as written (`6,10,14`, `4-6`, `P`; the bundled index copies the curve
    /// file's header); see [`CatalogMotor::delays`].
    pub delays: Option<String>,
    /// Diameter, mm.
    pub diameter_mm: f64,
    /// Length, mm.
    pub length_mm: f64,
    /// Total impulse, N·s ([`ThrustCurve::total_impulse_ns`] in the bundled index).
    pub total_impulse_ns: f64,
    /// Average thrust, N ([`ThrustCurve::average_thrust_n`] in the bundled index).
    pub average_thrust_n: f64,
    /// Peak thrust, N ([`ThrustCurve::peak_thrust_n`] in the bundled index).
    pub max_thrust_n: Option<f64>,
    /// Burn time, s ([`ThrustCurve::burn_time_s`], the NFPA 1125 window, in the bundled index).
    pub burn_time_s: f64,
    /// Propellant mass, g.
    pub propellant_mass_g: Option<f64>,
    /// Loaded mass, g.
    pub total_mass_g: Option<f64>,
    /// The figures ThrustCurve.org's record states for the motor, which each curve file is
    /// checked against ([`CurveCheck`]).
    pub stated: StatedFigures,
    /// The motor's curves.
    pub curves: Vec<CatalogCurve>,
}

/// The figures ThrustCurve.org's record of a motor states (its API's `totImpulseNs`,
/// `avgThrustN`, `burnTimeS` and `maxThrustN`), copied unchanged: published facts, used with
/// credit ([ADR-287][adr-287]). ThrustCurve.org stores them with the motor, from the certifying
/// body or derived from its data or a curve, not worked out from each file; some are printed
/// coarser than 1%. Its *Motor Statistics* page
/// (<https://www.thrustcurve.org/info/motorstats.html>) defines the burn time between the
/// 5%-of-peak crossings.
///
/// [adr-287]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0287-thrustcurve-orgs-motor-records-used-as-published-facts.md
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StatedFigures {
    /// Total impulse, N·s.
    pub total_impulse_ns: f64,
    /// Average thrust, N.
    pub average_thrust_n: f64,
    /// Burn time, s.
    pub burn_time_s: f64,
    /// Peak thrust, N, where the record states one. No file is checked against it.
    pub max_thrust_n: Option<f64>,
    /// Propellant mass, g, where the record states one. A file isn't checked against it, but
    /// flying with a propellant mass more than [`PROPELLANT_SHORT_BOUND`] less (the entry's, else
    /// the file header's) warns ([`CatalogMotor::propellant_warning`]).
    #[serde(default)]
    pub propellant_mass_g: Option<f64>,
    /// Loaded mass, g, propellant and case, where the record states one (its API's
    /// `totalWeightG`). Flying a file whose loaded mass is more than [`LOADED_MASS_BOUND`] from it
    /// warns ([`CatalogMotor::mass_warnings`]).
    #[serde(default)]
    pub total_mass_g: Option<f64>,
}

/// What a warning for flying a catalog motor's file is about
/// ([`CatalogMotor::flight_warning_kinds`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum MotorWarningKind {
    /// The file's total impulse, average thrust or burn time is more than 1% from the record's
    /// ([`CatalogMotor::check_warning`]).
    FailedCheck,
    /// The propellant mass flown is more than [`PROPELLANT_SHORT_BOUND`] below the record's
    /// ([`CatalogMotor::propellant_warning`]).
    LightPropellant,
    /// The loaded mass flown is more than [`LOADED_MASS_BOUND`] above the record's.
    HeavyLoadedMass,
    /// The loaded mass flown is more than [`LOADED_MASS_BOUND`] below the record's.
    LightLoadedMass,
    /// With the loaded mass within its bound, the burnout mass is more than
    /// [`BURNOUT_MASS_BOUND`] from the record's, either way. Where the record states no loaded mass,
    /// it is more than that lighter than the flown loaded mass less the record's propellant.
    BurnoutMass,
    /// The propellant's share of the loaded mass is outside [`PROPELLANT_SHARE_SPAN`].
    PropellantShare,
}

/// A warning for flying a catalog motor's file, with what it is about.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MotorWarning {
    /// What the warning is about.
    pub kind: MotorWarningKind,
    /// The warning, in words.
    pub message: String,
}

impl MotorWarning {
    fn new(kind: MotorWarningKind, message: String) -> Self {
        Self { kind, message }
    }
}

/// The masses flying a motor file takes, g, for [`file_mass_warnings`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FlownMasses {
    /// Propellant mass, g.
    pub propellant_g: f64,
    /// Loaded mass, g: propellant and case.
    pub total_g: f64,
}

/// The masses ThrustCurve.org's record of a motor states, g, where it states them, for
/// [`file_mass_warnings`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RecordMasses {
    /// Propellant mass, g (its API's `propWeightG`).
    pub propellant_g: Option<f64>,
    /// Loaded mass, g (its API's `totalWeightG`).
    pub total_g: Option<f64>,
}

impl RecordMasses {
    /// The record's loaded mass, where it is a mass: finite and above zero.
    fn loaded_g(&self) -> Option<f64> {
        self.total_g.filter(|g| g.is_finite() && *g > 0.0)
    }

    /// The record's burnout mass, loaded less propellant, where it states both and leaves a case.
    fn burnout_g(&self) -> Option<f64> {
        let loaded_g = self.loaded_g()?;
        let propellant_g = self
            .propellant_g
            .filter(|g| g.is_finite() && *g >= 0.0 && *g < loaded_g)?;
        Some(loaded_g - propellant_g)
    }
}

/// Which way a motor mass that is wrong moves the numbers a flight prints, for each of its two
/// parts with the other right. Every warning of a mass off its record's ends with it, since a
/// loaded mass can be off by either part or both.
///
/// - **The burnout mass** (loaded less propellant): the apogee's side depends on the rocket. A
///   heavier one leaves the burn slower, and then loses less to drag on the way up. On a light
///   rocket the coast wins and the apogee rises. With the propellant light at a fixed loaded mass,
///   which is a heavy burnout mass, the side turned once the propellant was more than 10% to 27%
///   of the liftoff mass ([fetched-mass survey][survey], §5).
/// - **The propellant**: heavier, it leaves the burn slower and the coast no heavier, so the
///   apogee falls on a light rocket and a heavy one.
///
/// `crates/hpr/src/tests/motor_mass.rs` flies each on a light rocket and a heavy one. A motor sits
/// aft of the center of gravity on nearly every rocket, so either part too light puts it forward
/// and the margin high while that part is aboard.
///
/// [survey]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/fetched-mass-survey.md
const WHICH_WAY: &str = "Too heavy a burnout mass reads the apogee low on a heavy rocket and high \
                         on a light one; too heavy a propellant mass reads it low on either. Too \
                         light does the reverse, and reads the margin high";

/// The warning for a file whose propellant mass is more than [`PROPELLANT_SHORT_BOUND`] below its
/// record's, or `None`: `flies` says whose mass it is, up to the mass. Where the record gives a
/// burnout mass too, the warning says how far the flown one is from it; else it can only say what
/// a right loaded mass would mean.
fn light_propellant_warning(
    flies: &str,
    masses: &FlownMasses,
    record: &RecordMasses,
) -> Option<String> {
    let record_g = record.propellant_g.filter(|g| g.is_finite() && *g > 0.0)?;
    let flown_g = masses.propellant_g;
    // Compared as masses, so a mass exactly at the bound doesn't warn; a NaN warns, as nothing
    // says it is close.
    if flown_g >= record_g * (1.0 - PROPELLANT_SHORT_BOUND) {
        return None;
    }
    let burnout = match record.burnout_g() {
        Some(burnout_g) => format!(
            ", and a burnout mass {:+.1}% from its {burnout_g:.1} g. ",
            ((masses.total_g - flown_g) / burnout_g - 1.0) * 100.0
        ),
        None => ". If the loaded mass is right, that is too heavy a burnout mass. ".to_owned(),
    };
    Some(format!(
        "{flies} {flown_g:.1} g of propellant, {:+.2}% from ThrustCurve.org's record of \
         {record_g:.1} g{burnout}{WHICH_WAY}",
        (flown_g / record_g - 1.0) * 100.0
    ))
}

/// The warnings for flying the curve file `file_id` with its own header's `masses`, where
/// ThrustCurve.org's record of its motor, named `motor`, states `record`'s. One rule for a file a
/// design's digest names ([`DesignCurve::warnings`]) and a fetched one
/// (`hpr_net::on_demand::Found::mass_warnings`):
///
/// - a propellant mass more than [`PROPELLANT_SHORT_BOUND`] below the record's;
/// - a loaded mass more than [`LOADED_MASS_BOUND`] from the record's, either way, or else a burnout
///   mass, loaded less propellant, more than [`BURNOUT_MASS_BOUND`] from it, either way;
/// - where the record states no loaded mass, a burnout mass more than [`BURNOUT_MASS_BOUND`] lighter
///   than the file's loaded mass less the record's propellant;
/// - a propellant share outside [`PROPELLANT_SHARE_SPAN`].
///
/// Each names the file's mass and the record's. Masses are compared as [`CatalogMotor::mass_warnings`]
/// compares them, which holds a bundled motor to the same rule.
pub fn file_mass_warnings(
    motor: &str,
    file_id: &str,
    masses: &FlownMasses,
    record: &RecordMasses,
) -> Vec<MotorWarning> {
    light_propellant_warning(
        &format!("{motor}'s curve file {file_id} gives"),
        masses,
        record,
    )
    .map(|message| MotorWarning::new(MotorWarningKind::LightPropellant, message))
    .into_iter()
    .chain(record_mass_warnings(motor, masses, record))
    .collect()
}

/// The warnings for flying `masses` where ThrustCurve.org's record of the motor, named `motor`,
/// states `record`'s:
///
/// - a loaded mass more than [`LOADED_MASS_BOUND`] from the record's, either way, naming both,
///   with how far the propellant and the burnout mass each are from the record's where it states
///   them, since the apogee's side turns on which is off ([`WHICH_WAY`]);
/// - else a burnout mass, loaded less propellant, more than [`BURNOUT_MASS_BOUND`] of the
///   record's from it, either way, naming both;
/// - where the record states no loaded mass, a burnout mass more than [`BURNOUT_MASS_BOUND`]
///   lighter than the flown loaded mass less the record's propellant;
/// - a propellant share outside [`PROPELLANT_SHARE_SPAN`], the span the records state.
///
/// Compared as masses, so a mass exactly at its bound draws none. A NaN flown mass warns. A
/// record loaded mass that is NaN, infinite or not above zero, or a record propellant mass that is
/// NaN, infinite, below zero or not below the loaded mass, counts as no record.
fn record_mass_warnings(
    motor: &str,
    masses: &FlownMasses,
    record: &RecordMasses,
) -> Vec<MotorWarning> {
    let FlownMasses {
        propellant_g,
        total_g,
    } = *masses;
    let flown_burnout_g = total_g - propellant_g;
    // The burnout mass, loaded less propellant, held to its own share of the record's burnout
    // mass: it is what sets the center of gravity after burnout (issue #1294).
    let burnout_off = record.burnout_g().filter(|&burnout_g| {
        !within_share(flown_burnout_g - burnout_g, burnout_g, BURNOUT_MASS_BOUND)
    });
    let loaded_off = record
        .loaded_g()
        .filter(|&loaded_g| !within_share(total_g - loaded_g, loaded_g, LOADED_MASS_BOUND));
    let mut warnings = Vec::new();
    match (loaded_off, burnout_off) {
        (Some(record_g), _) => {
            let kind = if total_g > record_g {
                MotorWarningKind::HeavyLoadedMass
            } else {
                MotorWarningKind::LightLoadedMass
            };
            let parts = match (record.propellant_g, record.burnout_g()) {
                (Some(recorded_g), Some(burnout_g)) if recorded_g > 0.0 => format!(
                    ": {:+.1}% in propellant, and a burnout mass, loaded less propellant, of \
                     {flown_burnout_g:.1} g where it gives {burnout_g:.1} g, {:+.1}%",
                    (propellant_g / recorded_g - 1.0) * 100.0,
                    (flown_burnout_g / burnout_g - 1.0) * 100.0
                ),
                _ => String::new(),
            };
            warnings.push(MotorWarning::new(
                kind,
                format!(
                    "{motor} flies a loaded mass of {total_g:.1} g, {:+.1}% from ThrustCurve.org's \
                     record of {record_g:.1} g{parts}; the two disagree, so check which describes \
                     the motor you fly. {WHICH_WAY}",
                    (total_g / record_g - 1.0) * 100.0
                ),
            ));
        }
        (None, Some(burnout_g)) => warnings.push(MotorWarning::new(
            MotorWarningKind::BurnoutMass,
            format!(
                "{motor} flies a burnout mass, loaded less propellant, of {flown_burnout_g:.1} g \
                 where ThrustCurve.org's record gives {burnout_g:.1} g, {:+.2}%, more than {:.0}% \
                 apart. {WHICH_WAY}",
                (flown_burnout_g / burnout_g - 1.0) * 100.0,
                BURNOUT_MASS_BOUND * 100.0
            ),
        )),
        (None, None) => {}
    }
    // A record with no loaded mass holds no burnout mass: say what the file's own loaded mass
    // means. Too light a burnout mass reads the margin high. A file that counts other mass the
    // motor loses as propellant is right in both, so the bound is the burnout mass's own.
    if record.loaded_g().is_none()
        && let Some(record_g) = record
            .propellant_g
            .filter(|g| g.is_finite() && *g > 0.0 && *g < total_g)
        && flown_burnout_g < (total_g - record_g) * (1.0 - BURNOUT_MASS_BOUND)
    {
        warnings.push(MotorWarning::new(
            MotorWarningKind::BurnoutMass,
            format!(
                "{motor} flies {propellant_g:.1} g of propellant, {:+.1}% from ThrustCurve.org's \
                 record of {record_g:.1} g, which gives no loaded mass. If the file's loaded mass \
                 of {total_g:.1} g is right, its burnout mass of {flown_burnout_g:.1} g is {:.1}% \
                 too light, unless the file counts other mass the motor loses as propellant. \
                 {WHICH_WAY}",
                (propellant_g / record_g - 1.0) * 100.0,
                (1.0 - flown_burnout_g / (total_g - record_g)) * 100.0
            ),
        ));
    }
    let share = propellant_g / total_g;
    let (low, high) = PROPELLANT_SHARE_SPAN;
    if !(low..=high).contains(&share) {
        warnings.push(MotorWarning::new(
            MotorWarningKind::PropellantShare,
            format!(
                "{motor} flies {propellant_g:.1} g of propellant in a loaded mass of {total_g:.1} g, \
                 a propellant share of {:.1}%, outside the {:.1}% to {:.0}% ThrustCurve.org's records \
                 span; check the motor's masses",
                share * 100.0,
                low * 100.0,
                high * 100.0
            ),
        ));
    }
    warnings
}

/// How far a flown loaded mass may be from its motor's record, either way, as a share of the
/// record's, before flying it warns: 5%, the bound a file's propellant mass has had since issue
/// #578 ([`PROPELLANT_SHORT_BOUND`]). Which way the apogee moves depends on which part of the mass
/// is off, the propellant or the case, and for the case on the rocket; either can read it low, the
/// side that flatters a waiver. A light motor also puts the center of gravity forward, so the
/// margin reads high. Of the 840 bundled motors whose default file and record both give one, 36 are
/// further apart than this (issue #1233); the Quest D8's file gives 454 g against 45.6 g.
pub const LOADED_MASS_BOUND: f64 = 0.05;

/// How far a flown burnout mass (loaded less propellant: the empty case) may be from its record's,
/// either way, as a share of the record's burnout mass, before flying it warns: 5%, the share
/// [`LOADED_MASS_BOUND`] and [`PROPELLANT_SHORT_BOUND`] hold, applied to the motor's mass after
/// burnout. For a motor aft of the center of gravity, as on nearly every rocket, a light burnout
/// mass puts the center of gravity forward after burnout, so the margin then reads high, the
/// flattering side; a heavy one gives too low a margin. Either can read the apogee low, the side
/// that flatters a waiver: a heavy one on a heavy rocket, a light one on a light rocket.
///
/// The margin it moves: a mass `Δm` missing at the motor's center of gravity moves the rocket's
/// center of gravity forward by `Δm·(x_motor − x_cg)/(M − Δm)`, `x` measured aft from the nose and `M` the rocket's
/// mass after burnout with the case at its record's mass, so the margin in calibers rises by that
/// over the reference diameter. On RocketPy's Calisto (its getting-started design,
/// `validation/designs/rocketpy-calisto-getting-started-motor-at-minus-1.255.json`, from RocketPy
/// 1.13.0's getting-started notebook; the project's paper is G. H. Ceotto et al., "RocketPy: Six
/// Degree-of-Freedom Rocket Trajectory Simulator", *J. Aerosp. Eng.* 34(6), 2021), whose motor
/// inputs (RocketPy's 1.815 kg case and five grains, 4.771 kg loaded, flown on an M1378LR thrust
/// curve) leave the case in a 16.24 kg rocket after burnout, a case 5% light raises the margin
/// after burnout by 0.037 calibers (3.1786 to 3.2155); the earlier bound, 5% of the loaded mass
/// (the case and the grains' 2.956 kg), let the case be 13.1% light, 0.098 calibers. A rocket whose case is a larger share
/// of its mass after burnout, sits further aft of its center of gravity, or has a smaller reference
/// diameter moves further in calibers (not measured here).
pub const BURNOUT_MASS_BOUND: f64 = 0.05;

/// Whether a mass gap `gap_g` is within `bound` of a record's mass `record_g`,
/// `|gap| ≤ bound × record`; a NaN either side isn't.
fn within_share(gap_g: f64, record_g: f64, bound: f64) -> bool {
    gap_g.abs() <= bound * record_g
}

/// The span of propellant shares, propellant over loaded mass, that the bundled ThrustCurve.org
/// records state: from 2.1 g of 18.2 g (Quest A3) to 0.75 (Jambol B1, Ultra B1, AMW
/// GG-75-6000), over the 878 records giving both masses, leaving out one whose propellant is twice its loaded mass,
/// which no motor can be. A flown share outside it warns ([`CatalogMotor::mass_warnings`]).
pub const PROPELLANT_SHARE_SPAN: (f64, f64) = (2.1 / 18.2, 0.75);

/// How far below its motor's record a file's propellant mass may be, as a share of the record's,
/// before flying it warns: 5%, the rule a fetched file has had since issue #578 (the reasoning,
/// with its survey, is `hpr_net::on_demand::PROPELLANT_SHORT_BOUND`'s, which is this). A light
/// propellant mass with a right loaded mass flies too heavy a burnout mass: too low an apogee, the
/// side that flatters a waiver, where the propellant is a small share of the rocket's liftoff
/// mass, and too high a one on a light rocket. A heavy propellant mass draws no warning here; the
/// burnout mass it leaves is held to the record's either way ([`BURNOUT_MASS_BOUND`]).
pub const PROPELLANT_SHORT_BOUND: f64 = 0.05;

/// The relative bound of a curve file's check: each figure within 1% of the motor's stated one
/// ([ADR-005][adr-005], [ADR-298][adr-298]).
///
/// [adr-005]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0005-solid-motors-statistics-consumption-grains-file.md
/// [adr-298]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0298-every-solid-motor-in-four-increments.md
pub const CHECK_BOUND: f64 = 0.01;

/// How far, in mm, a motor named for a mount may be wider than its bore and still fit, and by how
/// much another motor must fit more closely to make the name ambiguous
/// ([`Catalog::find_for_bore`]): the 1 mm [`Catalog::find_for_design`] allows between a design's
/// case and a catalog motor ([ADR-302][adr-302] §1).
///
/// [adr-302]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0302-every-motor-by-name.md
pub const BORE_TOLERANCE_MM: f64 = 1.0;

/// A curve file's check against its motor's [`StatedFigures`] ([ADR-005][adr-005]'s 1% rule,
/// definition A of the ThrustCurve.org data notes): the file's total impulse over its whole
/// curve, its NFPA 1125 burn time between the 5%-of-peak crossings, and its average thrust as
/// that impulse over that burn time, each worked out by [`ThrustCurve`]'s own methods, the ones
/// the simulator flies. The file passes when all three are within [`CHECK_BOUND`] of the stated
/// figures: `|file − stated| ≤ 0.01 × stated`, so a gap of exactly 1% passes. A pass says the
/// file agrees with the published figures; it says nothing about the curve's shape between them.
///
/// [adr-005]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0005-solid-motors-statistics-consumption-grains-file.md
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CurveCheck {
    /// The file's total impulse, N·s ([`ThrustCurve::total_impulse_ns`]).
    pub total_impulse_ns: f64,
    /// The file's average thrust, N ([`ThrustCurve::average_thrust_n`]).
    pub average_thrust_n: f64,
    /// The file's burn time, s ([`ThrustCurve::burn_time_s`]).
    pub burn_time_s: f64,
    /// Whether all three are within [`CHECK_BOUND`] of the motor's stated figures.
    pub passes: bool,
}

/// A figure a curve file's check compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum CheckedFigure {
    /// Total impulse.
    TotalImpulse,
    /// Average thrust.
    AverageThrust,
    /// Burn time.
    BurnTime,
}

impl CheckedFigure {
    /// The figure's name in words: `total impulse`, `average thrust`, `burn time`.
    pub fn name(self) -> &'static str {
        match self {
            Self::TotalImpulse => "total impulse",
            Self::AverageThrust => "average thrust",
            Self::BurnTime => "burn time",
        }
    }
}

/// One figure of a curve file's check: the file's value and the motor's stated one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FigureGap {
    /// Which figure.
    pub figure: CheckedFigure,
    /// The file's value.
    pub file: f64,
    /// ThrustCurve.org's stated value.
    pub stated: f64,
}

impl FigureGap {
    /// The signed relative gap, `(file − stated) / stated`: positive when the file's figure is
    /// the larger.
    pub fn relative(&self) -> f64 {
        (self.file - self.stated) / self.stated
    }

    /// The signed gap in percent, as the warning and `hpr motors show` print it: two decimals,
    /// and more for a figure that fails, so it never prints as within 1% (`+1.004%`, not
    /// `+1.00%`). A failing gap so close to 1% that its quotient rounds to it prints as `>+1%` or
    /// `<-1%`, and one against a stated figure that isn't positive as `n/a`.
    pub fn percent_text(&self) -> String {
        let percent = 100.0 * self.relative();
        let mut decimals = 2;
        let mut text = format!("{percent:+.decimals$}%");
        if self.within_bound() {
            return text;
        }
        if self.stated.is_nan() || self.stated <= 0.0 {
            return "n/a".to_owned();
        }
        while decimals < 17 && rounds_inside(&text) {
            decimals += 1;
            text = format!("{percent:+.decimals$}%");
        }
        // `within_bound` compares the difference with 1% of the stated figure, and the quotient
        // can round onto 1% when the difference is one unit past it.
        if rounds_inside(&text) {
            let over = if self.file > self.stated {
                ">+1%"
            } else {
                "<-1%"
            };
            return over.to_owned();
        }
        text
    }

    /// Whether the file's figure is within [`CHECK_BOUND`] of the stated one,
    /// `|file − stated| ≤ 0.01 × stated`. A stated figure that isn't positive, or a NaN either
    /// side, fails.
    pub fn within_bound(&self) -> bool {
        self.stated > 0.0 && (self.file - self.stated).abs() <= CHECK_BOUND * self.stated
    }
}

/// Whether a signed percentage as text (`+1.00%`) reads as within 1%.
fn rounds_inside(text: &str) -> bool {
    text.trim_start_matches(['+', '-'])
        .trim_end_matches('%')
        .parse::<f64>()
        .is_ok_and(|magnitude| magnitude <= 100.0 * CHECK_BOUND)
}

impl CurveCheck {
    /// The check of a curve against a motor's stated figures.
    pub fn of(thrust: &ThrustCurve, stated: &StatedFigures) -> Self {
        let mut check = Self {
            total_impulse_ns: thrust.total_impulse_ns(),
            average_thrust_n: thrust.average_thrust_n(),
            burn_time_s: thrust.burn_time_s(),
            passes: false,
        };
        check.passes = check.gaps(stated).iter().all(FigureGap::within_bound);
        check
    }

    /// The three figures against `stated`: total impulse, average thrust, burn time.
    pub fn gaps(&self, stated: &StatedFigures) -> [FigureGap; 3] {
        [
            FigureGap {
                figure: CheckedFigure::TotalImpulse,
                file: self.total_impulse_ns,
                stated: stated.total_impulse_ns,
            },
            FigureGap {
                figure: CheckedFigure::AverageThrust,
                file: self.average_thrust_n,
                stated: stated.average_thrust_n,
            },
            FigureGap {
                figure: CheckedFigure::BurnTime,
                file: self.burn_time_s,
                stated: stated.burn_time_s,
            },
        ]
    }
}

/// Where a thrust curve came from, under what terms, and how it compares with its motor's stated
/// figures.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatalogCurve {
    /// ThrustCurve's simfile id.
    pub simfile_id: String,
    /// The file format.
    pub format: CurveFormat,
    /// Who produced the data.
    pub source: CurveSource,
    /// The data license.
    #[serde(default)]
    pub license: CurveLicense,
    /// The file's path relative to the catalog index.
    pub file: String,
    /// SHA-256 of the file's bytes, hex.
    pub sha256: String,
    /// Where the file was downloaded from.
    pub url: String,
    /// ThrustCurve's page for the file.
    pub info_url: Option<String>,
    /// The download date, `YYYY-MM-DD`.
    pub retrieved: String,
    /// The file's check against its motor's stated figures, worked out when the index is written.
    pub check: CurveCheck,
}

/// A thrust-curve file format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CurveFormat {
    /// RASP `.eng`.
    #[serde(rename = "RASP")]
    Rasp,
    /// RockSim `.rse`.
    #[serde(rename = "RockSim")]
    RockSim,
}

/// Who produced a curve (ThrustCurve's `source`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CurveSource {
    /// A certification body's test data.
    #[serde(rename = "cert")]
    Certification,
    /// The manufacturer.
    #[serde(rename = "mfr")]
    Manufacturer,
    /// A ThrustCurve user.
    #[serde(rename = "user")]
    User,
}

/// A curve's data license, as ThrustCurve records it. ThrustCurve's API leaves the key out when no
/// license is recorded, which reads as [`CurveLicense::Unknown`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum CurveLicense {
    /// Public domain.
    #[serde(rename = "PD")]
    PublicDomain,
    /// "Free": by ThrustCurve's definition this includes GPL and Creative Commons terms.
    #[serde(rename = "free")]
    Free,
    /// Other, restricted terms.
    #[serde(rename = "other")]
    Other,
    /// No license recorded.
    #[default]
    #[serde(rename = "unknown", alias = "")]
    Unknown,
}

impl CurveLicense {
    /// Whether a curve under this license is bundled: every one but a file its uploader marked
    /// "other", restricted ([ADR-288][adr-288] §1). A file's measured points are used as facts,
    /// as ThrustCurve.org's records are ([ADR-287]); free-usage files and files with no license
    /// go in like the rest, each with its label kept beside it ([ADR-288][adr-288] §2).
    ///
    /// [ADR-287]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0287-thrustcurve-orgs-motor-records-used-as-published-facts.md
    ///
    /// [adr-288]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0288-every-solid-motor-ships-in-the-package.md
    pub fn is_bundleable(self) -> bool {
        self != Self::Other
    }
}

impl Catalog {
    /// The catalog compiled into this crate, which `hpr motors`, `hpr sim --motor` and a design's
    /// motors are looked up in: ThrustCurve.org's whole solid catalog ([M5.7][m5-7]), every solid
    /// motor in the snapshot and every file but a restricted one, each with its stored check, and
    /// each file left out with its reason ([ADR-301][adr-301]).
    ///
    /// [m5-7]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m5-7
    /// [adr-301]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0301-the-whole-catalog-in-two-increments.md
    ///
    /// # Errors
    ///
    /// [`MotorError::Catalog`] if the index doesn't deserialize, which a test rules out.
    pub fn bundled() -> Result<&'static Self, MotorError> {
        // Read once and shared: the index of every solid motor is a few megabytes of JSON.
        static BUNDLED: std::sync::OnceLock<Result<Catalog, MotorError>> =
            std::sync::OnceLock::new();
        BUNDLED
            .get_or_init(|| Self::from_json(BUNDLED_INDEX))
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Reads a catalog index.
    ///
    /// # Errors
    ///
    /// [`MotorError::Catalog`] if the text isn't a catalog index, or a curve's stored
    /// [`CurveCheck::passes`] isn't what its stored figures give against its motor's stated ones:
    /// the flag ranks the files, so one that says a failing file passes would fly it silently.
    pub fn from_json(text: &str) -> Result<Self, MotorError> {
        let catalog: Self =
            serde_json::from_str(text).map_err(|error| MotorError::Catalog(error.to_string()))?;
        catalog.motors.iter().try_for_each(stored_passes_hold)?;
        Ok(catalog)
    }

    /// The bundled catalog holding only the motors `name` lookups can find: those whose
    /// designation or common name is one of `names`, by [`same_motor_name`]'s rule.
    ///
    /// [`Catalog::find_for_design`] answers each of `names` here as it does in
    /// [`Catalog::bundled`], which reading a design needs. Nothing else is promised: a listing of
    /// this catalog is not the catalog's. It isn't shared either: each call reads the index again.
    ///
    /// # Errors
    ///
    /// As [`Catalog::from_json`], for the motors kept (the bundled index's tests read them all).
    pub fn bundled_named<'a>(names: impl IntoIterator<Item = &'a str>) -> Result<Self, MotorError> {
        let names: BTreeSet<String> = names.into_iter().map(built_key).collect();
        Self::narrowed(BUNDLED_INDEX, &|motor| {
            names.contains(&built_key(&motor.designation))
                || names.contains(&built_key(&motor.common_name))
        })
    }

    /// The bundled catalog holding only the motors with one of `ids`, as
    /// [`Catalog::bundled_named`] holds those of its names.
    ///
    /// # Errors
    ///
    /// As [`Catalog::from_json`], for the motors kept.
    pub fn bundled_with_ids<'a>(
        ids: impl IntoIterator<Item = &'a str>,
    ) -> Result<Self, MotorError> {
        let ids: BTreeSet<&str> = ids.into_iter().collect();
        Self::narrowed(BUNDLED_INDEX, &|motor| {
            ids.contains(motor.motor_id.as_ref())
        })
    }

    /// The bundled catalog's [`Snapshot`], without reading its motors: every `hpr sim` states the
    /// catalog's date, whether a motor came from it or not.
    ///
    /// # Errors
    ///
    /// As [`Catalog::bundled`], when the index's head can't be read alone and the whole is read.
    pub fn bundled_snapshot() -> Result<Snapshot, MotorError> {
        match snapshot_in_head(BUNDLED_INDEX) {
            Some(snapshot) => Ok(snapshot),
            None => Self::bundled().map(|catalog| catalog.snapshot.clone()),
        }
    }

    /// Reads a catalog index as JSON's pretty writer lays it out, as the bundled one is, building
    /// only the motors `keep` takes. The others cost a look at their lines, 0.45 ms for the bundled
    /// index against 1.65 ms to parse it whole, and no memory. A test holds the bundled index to
    /// this reading of it.
    fn narrowed(text: &str, keep: &dyn Fn(&MotorKeys<'_>) -> bool) -> Result<Self, MotorError> {
        let invalid = |what: String| MotorError::Catalog(what);
        let not_laid_out =
            || invalid("the index isn't laid out as JSON's pretty writer does".to_owned());
        let (head, rest) = text.split_once("\"motors\":").ok_or_else(not_laid_out)?;
        let head = format!(
            "{}}}",
            head.trim_end().strip_suffix(',').ok_or_else(not_laid_out)?
        );
        let head: IndexHead =
            serde_json::from_str(&head).map_err(|error| invalid(error.to_string()))?;
        let mut motors = Vec::new();
        // No line of a motor but its own last starts `    }`: its fields are indented further and
        // a JSON string can't hold a line break. The search is `memchr`'s: with `str`'s, this read
        // took 1.44 ms.
        const END: &str = "\n    }";
        let ends = memchr::memmem::Finder::new(END);
        let mut left = rest;
        loop {
            // A list with no end isn't read as a shorter one, nor as none.
            let end = ends.find(left.as_bytes()).ok_or_else(not_laid_out)?;
            let entry = left
                .find('{')
                .and_then(|start| left.get(start..end + END.len()))
                .ok_or_else(not_laid_out)?;
            let keys = MotorKeys::in_lines(entry).ok_or_else(not_laid_out)?;
            if keep(&keys) {
                let motor: CatalogMotor =
                    serde_json::from_str(entry).map_err(|error| invalid(error.to_string()))?;
                stored_passes_hold(&motor)?;
                motors.push(motor);
            }
            left = &left[end + END.len()..];
            // A comma ahead of the next motor; anything else closes the list.
            if !left.starts_with(',') {
                break;
            }
        }
        Ok(Self {
            source: head.source,
            snapshot: head.snapshot,
            selection: head.selection,
            motors,
            left_out: Vec::new(),
        })
    }

    /// The motors `name` names ([ADR-302][adr-302]): those whose designation or common name
    /// matches it, ignoring ASCII case, spaces and hyphens (`j760`, `1266J760-19A`, `K 940`), but
    /// for one between two digits ([`same_motor_name`]). So `G12-5`, a G12 typed with a delay, is
    /// not the G125T; it finds nothing, and [`Catalog::find_less_delay`] reads it.
    ///
    /// - A name may start with a maker, its full name or short one and a space, such as
    ///   `AeroTech H128W` or `Estes Industries C6`: then only that maker's motors match.
    /// - Of one maker's matches, a motor whose designation is the name is the one it names: `D5`
    ///   is Quest's D5, not the D5-P whose common name is D5. Matches of different makers all
    ///   stay, whether by designation or common name: `G80` finds Roadrunner's and Estes' G80 and
    ///   AeroTech's G80T, so a caller that wants one refuses it as ambiguous rather than flying a
    ///   maker the name didn't say. Each maker's short name and designation names one alone, as
    ///   no maker has two motors of one designation (a test holds it).
    /// - A few designations end as a delay does. `A8-3` is Quest's A8-3, and Estes' A8 with its
    ///   3 s delay, so it finds both: another maker's motor counts where the rest of the name is
    ///   its name and the delay is one it is listed with ([ADR-464][adr-464]).
    ///
    /// [adr-302]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0302-every-motor-by-name.md
    /// [adr-464]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0464-a-delay-typed-after-a-motors-name.md
    pub fn find<'a>(&'a self, name: &str) -> impl Iterator<Item = &'a CatalogMotor> + 'a {
        let (maker, rest) = self.maker_and_name(name);
        self.typed(maker, rest).1.into_iter()
    }

    /// The motors `name` names once the ejection delay typed after it is taken off, and that
    /// delay as typed, less a trailing letter: `G12-5` gives AeroTech's two G12s and `5`, and
    /// `H128W-14A` the H128W and `14`. `None` where the name doesn't end as a delay does
    /// ([`split_delay`]), or the rest names no motor ([`Catalog::find`]).
    ///
    /// It is for a caller whose name [`Catalog::find`] doesn't know, to say what the name could
    /// mean. Flying one of these on its own would drop the delay that was asked for. So it gives
    /// every motor of that name, by designation or common name: `J360-15A` is Cesaroni's 54 mm
    /// `1016J360-15A`, though `J360` alone is its 38 mm motor. The motors listed with that delay
    /// come first; the others stay, as a curve file's header can list fewer delays than the maker
    /// sells.
    #[must_use]
    pub fn find_less_delay<'a, 'n>(
        &'a self,
        name: &'n str,
    ) -> Option<(Vec<&'a CatalogMotor>, &'n str)> {
        let (rest, delay) = split_delay(name)?;
        let (maker, rest) = self.maker_and_name(rest);
        let (mut motors, _) = self.typed(maker, rest);
        motors.sort_by_key(|motor| !motor.is_listed_with(delay));
        (!motors.is_empty()).then_some((motors, delay))
    }

    /// Every motor `name`, typed with no maker but `maker`, matches, and those of them it names,
    /// as [`Catalog::find`] says.
    fn typed(&self, maker: Option<&str>, name: &str) -> (Vec<&CatalogMotor>, Vec<&CatalogMotor>) {
        let of = |motor: &CatalogMotor| maker.is_none_or(|maker| maker == motor.manufacturer);
        let mut all = self.matching(name, of);
        let mut picked = prefer_designations(all.clone(), name);
        if !all.is_empty()
            && let Some((rest, delay)) = split_delay(name)
        {
            let others = self.matching(rest, |motor| {
                of(motor)
                    && motor.is_listed_with(delay)
                    && !all
                        .iter()
                        .any(|found| found.manufacturer == motor.manufacturer)
            });
            picked.extend(prefer_designations(others.clone(), rest));
            all.extend(others);
        }
        (all, picked)
    }

    /// As [`Catalog::find`], among the motors of the maker `maker` names, by its full or short
    /// name with only its ASCII letters and digits compared, ignoring case (`Cesaroni
    /// Technology Inc.` is Cesaroni Technology's, `AEROTECH` AeroTech's): the lookup a design
    /// file's motor, which names its maker apart, takes.
    pub fn find_by_maker<'a>(
        &'a self,
        maker: &str,
        name: &str,
    ) -> impl Iterator<Item = &'a CatalogMotor> + 'a {
        let maker = maker_key(maker);
        self.named(name, move |motor| {
            maker_key(&motor.manufacturer) == maker
                || maker_key(&motor.manufacturer_abbrev) == maker
        })
    }

    /// As [`Catalog::find_by_maker`], for a design file's motor, which may also give its curve's
    /// `digest` and its case's `diameter_mm`. Cesaroni's 54 mm `1016J360-15A` has the common
    /// name `J360`, which is the designation of a 38 mm Cesaroni motor; a file that saved the
    /// first as `J360` must not fly the second, about 20% short on impulse:
    ///
    /// - where `digest` maps to a bundled file ([`crate::openrocket_curves::files_for`]) of
    ///   exactly one motor the name matches by designation or common name, that motor alone;
    /// - else, where every motor [`Catalog::find_by_maker`] gives is more than 1 mm from
    ///   `diameter_mm` and another the name matches is within it, every match, so the caller
    ///   refuses the motor as ambiguous rather than flying a case the design doesn't hold.
    pub fn find_for_design<'a>(
        &'a self,
        maker: &str,
        name: &str,
        digest: Option<&str>,
        diameter_mm: Option<f64>,
    ) -> Vec<&'a CatalogMotor> {
        let maker = maker_key(maker);
        let of = |motor: &CatalogMotor| {
            maker_key(&motor.manufacturer) == maker
                || maker_key(&motor.manufacturer_abbrev) == maker
        };
        let all = self.matching(name, of);
        let files = digest.map_or(&[][..], crate::openrocket_curves::files_for);
        let owners: Vec<&CatalogMotor> = all
            .iter()
            .copied()
            .filter(|motor| motor.curve_in(files).is_some())
            .collect();
        if let [owner] = owners[..] {
            return vec![owner];
        }
        let picked = prefer_designations(all.clone(), name);
        let fits = |motor: &&CatalogMotor| {
            diameter_mm.is_some_and(|mm| (motor.diameter_mm - mm).abs() <= 1.0)
        };
        let misfit = diameter_mm.is_some() && !picked.iter().any(fits);
        if misfit
            && all
                .iter()
                .any(|motor| fits(motor) && !picked.iter().any(|kept| std::ptr::eq(*kept, *motor)))
        {
            return all;
        }
        picked
    }

    /// As [`Catalog::find`], for a motor named by hand to go into a mount whose bore is `bore_mm`
    /// across. It follows the diameter guard of [ADR-302][adr-302] §1, on looking a motor up by
    /// name, which [`Catalog::find_for_design`] applies to a design file's motor against the file's
    /// case diameter; here it is measured against the mount's bore. Where another motor the name matches, by designation or
    /// common name, fits the bore more closely by more than [`BORE_TOLERANCE_MM`] than every motor
    /// [`Catalog::find`] gives (or where none of those fits and another does), every match, so the
    /// caller refuses the name as ambiguous; else what [`Catalog::find`] gives. A motor fits when
    /// it is no wider than the bore and the tolerance; the closer fit leaves less room around it.
    /// So `J360` in a 54 mm mount names both Cesaroni's 38 mm `J360` and its 54 mm `1016J360-15A`,
    /// and in a 38 mm mount the `J360` alone.
    ///
    /// [adr-302]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0302-every-motor-by-name.md
    pub fn find_for_bore<'a>(&'a self, name: &str, bore_mm: f64) -> Vec<&'a CatalogMotor> {
        let (maker, rest) = self.maker_and_name(name);
        let (all, picked) = self.typed(maker, rest);
        let room = |motor: &CatalogMotor| {
            (motor.diameter_mm <= bore_mm + BORE_TOLERANCE_MM)
                .then_some(bore_mm - motor.diameter_mm)
        };
        let best = picked
            .iter()
            .filter_map(|motor| room(motor))
            .fold(f64::INFINITY, f64::min);
        let closer = all.iter().any(|motor| {
            !picked.iter().any(|kept| std::ptr::eq(*kept, *motor))
                && room(motor).is_some_and(|room| room + BORE_TOLERANCE_MM < best)
        });
        if closer { all } else { picked }
    }

    /// The motors `of` keeps whose designation or common name is `name`, narrowed as
    /// [`Catalog::find`] says: within one maker, those whose designation is the name if any is.
    fn named<'a>(
        &'a self,
        name: &str,
        of: impl Fn(&CatalogMotor) -> bool,
    ) -> std::vec::IntoIter<&'a CatalogMotor> {
        prefer_designations(self.matching(name, of), name).into_iter()
    }

    /// Every motor `of` keeps whose designation or common name is `name`.
    fn matching(&self, name: &str, of: impl Fn(&CatalogMotor) -> bool) -> Vec<&CatalogMotor> {
        let key = built_key(name);
        self.motors
            .iter()
            .filter(|motor| {
                (has_key(&motor.designation, &key) || has_key(&motor.common_name, &key))
                    && of(motor)
            })
            .collect()
    }

    /// The maker `name` starts with, by full or short name, followed by a space, and the rest of
    /// the name; or no maker and the whole name. The longest maker's name that fits is taken.
    fn maker_and_name<'a>(&'a self, name: &'a str) -> (Option<&'a str>, &'a str) {
        let name = name.trim();
        let mut best: Option<(&str, &str, usize)> = None;
        for motor in &self.motors {
            for said in [&motor.manufacturer, &motor.manufacturer_abbrev] {
                let Some(head) = name.get(..said.len()) else {
                    continue;
                };
                let rest = &name[said.len()..];
                if head.eq_ignore_ascii_case(said)
                    && rest.starts_with(char::is_whitespace)
                    && best.is_none_or(|(_, _, length)| said.len() > length)
                {
                    best = Some((motor.manufacturer.as_str(), rest.trim_start(), said.len()));
                }
            }
        }
        best.map_or((None, name), |(maker, rest, _)| (Some(maker), rest))
    }

    /// The name that selects `motor` alone through [`Catalog::find`]: its designation where that
    /// finds it alone, else its maker's short name and its designation, such as `Estes C6`.
    pub fn selector(&self, motor: &CatalogMotor) -> String {
        let alone = self.find(&motor.designation).count() == 1;
        if alone {
            motor.designation.clone()
        } else {
            format!("{} {}", motor.manufacturer_abbrev, motor.designation)
        }
    }
}

/// Of `matches` for `name`, each maker's motors whose designation is the name where that maker
/// has one, and the rest of its matches where it hasn't: a name never picks one maker over
/// another.
fn prefer_designations<'a>(matches: Vec<&'a CatalogMotor>, name: &str) -> Vec<&'a CatalogMotor> {
    let key = built_key(name);
    let exact = |motor: &CatalogMotor| has_key(&motor.designation, &key);
    let makers_with_exact: Vec<&str> = matches
        .iter()
        .filter(|motor| exact(motor))
        .map(|motor| motor.manufacturer.as_str())
        .collect();
    matches
        .into_iter()
        .filter(|motor| exact(motor) || !makers_with_exact.contains(&motor.manufacturer.as_str()))
        .collect()
}

/// A maker's name with only its ASCII letters and digits, lowercase, and a trailing company
/// suffix (`Inc`, `Ltd`, `LLC`) dropped: `Cesaroni Technology Inc.` compares as Cesaroni
/// Technology.
fn maker_key(text: &str) -> String {
    let key: String = text
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect();
    ["inc", "ltd", "llc"]
        .iter()
        .find_map(|suffix| key.strip_suffix(suffix).filter(|rest| !rest.is_empty()))
        .map_or_else(|| key.clone(), str::to_owned)
}

/// Whether two motor names are one, by the rule every lookup here compares names with: ASCII case,
/// spaces and hyphens don't count, except a space or hyphen between two digits, which does. `J-360`
/// is `J360`, `K 940` is `K940` and `1266j760 19a` is `1266J760-19A`; but `G12-5`, a G12 typed with
/// a delay, isn't `G125`, whose thrust is about twelve times a G12's ([ADR-464][adr-464]).
///
/// [adr-464]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0464-a-delay-typed-after-a-motors-name.md
#[must_use]
pub fn same_motor_name(a: &str, b: &str) -> bool {
    name_key(a).eq(name_key(b))
}

/// A typed name's [`name_key`], built ahead of the motors it is compared with: a design file can hold a
/// name of millions of hyphens, too long to read again for each motor.
fn built_key(name: &str) -> String {
    name_key(name).collect()
}

/// Whether the catalog's `name` has the key `key` ([`built_key`]). It builds no string for the
/// catalog's name, as `hpr motors list` looks every motor up among all of them.
fn has_key(name: &str, key: &str) -> bool {
    name_key(name).eq(key.chars())
}

/// Whether the motor name `name` starts with `start`, as [`same_motor_name`] compares them: `J350`
/// starts `J350W-L`, and `G12-5` doesn't start `G125T`. Every name starts with nothing.
#[must_use]
pub fn motor_name_starts_with(name: &str, start: &str) -> bool {
    let mut name = name_key(name);
    name_key(start).all(|c| name.next() == Some(c))
}

/// A motor name's characters as [`same_motor_name`] compares them: lowercase, with each run of
/// spaces and hyphens left out, or one `-` where it is between two digits.
fn name_key(name: &str) -> impl Iterator<Item = char> + '_ {
    let mut chars = name.chars().peekable();
    let mut after_digit = false;
    std::iter::from_fn(move || {
        let mut parted = false;
        while chars.next_if(|c| *c == '-' || c.is_whitespace()).is_some() {
            parted = true;
        }
        if parted && after_digit && chars.peek().is_some_and(char::is_ascii_digit) {
            after_digit = false;
            return Some('-');
        }
        let c = chars.next()?.to_ascii_lowercase();
        after_digit = c.is_ascii_digit();
        Some(c)
    })
}

/// A motor's name typed with its ejection delay after it, as the two parts: `G12-5` as `G12` and
/// `5`. The delay is what follows the last hyphen or space: one or two digits, `P` for a plugged
/// motor, or the `S`, `M` or `L` (short, medium, long) that ThrustCurve.org's records give six of
/// Kosdon by AeroTech's motors (`K400S-M`). One letter after the digits is left off: the `A` of an
/// adjustable delay (`H128W-14A`, `J760-19A`), or the `T` Estes writes after the delay of a 13 mm
/// motor (`A10-3T`). `None` for any other name.
///
/// It only reads the text. A designation can end the same way (`1266J760-19A`, Quest's `B4-4`), so
/// look the whole name up first ([`Catalog::find_less_delay`]).
#[must_use]
pub fn split_delay(name: &str) -> Option<(&str, &str)> {
    let parts = |c: char| c == '-' || c.is_whitespace();
    let (rest, last) = name.trim().rsplit_once(parts)?;
    let rest = rest.trim_end_matches(parts);
    let digits = last.strip_suffix(['A', 'a', 'T', 't']).unwrap_or(last);
    let seconds = matches!(digits.len(), 1 | 2) && digits.bytes().all(|b| b.is_ascii_digit());
    let delay = if seconds {
        digits
    } else if ["P", "S", "M", "L"]
        .iter()
        .any(|known| last.eq_ignore_ascii_case(known))
    {
        last
    } else {
        return None;
    };
    (!rest.is_empty()).then_some((rest, delay))
}

/// The snapshot of an index that states it ahead of its motors, read from the text before them;
/// `None` for any other index, which has to be read whole.
fn snapshot_in_head(text: &str) -> Option<Snapshot> {
    #[derive(Deserialize)]
    struct Head {
        snapshot: Snapshot,
    }
    let (head, _) = text.split_once("\"motors\":")?;
    let head = format!("{}}}", head.trim_end().strip_suffix(',')?);
    serde_json::from_str::<Head>(&head)
        .ok()
        .map(|head| head.snapshot)
}

/// What an index states ahead of its motors ([`Catalog::narrowed`]).
#[derive(Deserialize)]
struct IndexHead {
    source: String,
    snapshot: Snapshot,
    selection: String,
}

/// What [`Catalog::narrowed`] decides on, read from an unbuilt motor's lines. `Cow`, as a name with
/// an escape in it can't be borrowed from the text.
struct MotorKeys<'a> {
    motor_id: Cow<'a, str>,
    designation: Cow<'a, str>,
    common_name: Cow<'a, str>,
}

impl<'a> MotorKeys<'a> {
    /// The keys in a motor's text, each on its own line as the motor's own field.
    fn in_lines(entry: &'a str) -> Option<Self> {
        let field = |key: &str| -> Option<Cow<'a, str>> {
            let (_, value) = entry.split_once(key)?;
            let line = value.split('\n').next()?;
            let line = line.strip_suffix(',').unwrap_or(line);
            if line.contains('\\') {
                return serde_json::from_str::<String>(line).ok().map(Cow::Owned);
            }
            line.strip_prefix('"')?.strip_suffix('"').map(Cow::Borrowed)
        };
        Some(Self {
            motor_id: field("\n      \"motor_id\": ")?,
            designation: field("\n      \"designation\": ")?,
            common_name: field("\n      \"common_name\": ")?,
        })
    }
}

/// Refuses a motor whose curve stores a pass its figures contradict ([`Catalog::from_json`]).
fn stored_passes_hold(motor: &CatalogMotor) -> Result<(), MotorError> {
    for curve in &motor.curves {
        let passes = curve
            .check
            .gaps(&motor.stated)
            .iter()
            .all(FigureGap::within_bound);
        if passes != curve.check.passes {
            return Err(MotorError::Catalog(format!(
                "{}'s curve {} stores passes: {}, but its figures give {passes}",
                motor.designation, curve.simfile_id, curve.check.passes
            )));
        }
    }
    Ok(())
}

/// A curve file's thrust curve and its header's propellant and loaded masses, kg.
fn read_curve_file(
    curve: &CatalogCurve,
    text: &str,
) -> Result<(ThrustCurve, f64, f64), MotorError> {
    let one = |count: usize| {
        if count == 1 {
            Ok(())
        } else {
            Err(MotorError::Inconsistent(format!(
                "the curve file {} holds {count} motors, not one",
                curve.file
            )))
        }
    };
    // One that couldn't be read is one the file holds.
    let left_out = |warnings: &[ParseWarning]| {
        let skipped = |warning: &&ParseWarning| warning.kind == WarningKind::Skipped;
        warnings.iter().filter(skipped).count()
    };
    match curve.format {
        CurveFormat::Rasp => {
            let parsed = eng::parse(text)?;
            let file = parsed.value;
            one(file.entries.len() + left_out(&parsed.warnings))?;
            let entry = &file.entries[0];
            Ok((
                entry.thrust_curve()?,
                entry.propellant_mass_kg,
                entry.total_mass_kg,
            ))
        }
        CurveFormat::RockSim => {
            let parsed = rse::parse(text)?;
            let file = parsed.value;
            one(file.engines.len() + left_out(&parsed.warnings))?;
            let engine = &file.engines[0];
            Ok((
                engine.thrust_curve()?,
                engine.propellant_mass_g * 1e-3,
                engine.initial_mass_g * 1e-3,
            ))
        }
    }
}

/// How many motors and files a catalog holds, and how many of them pass their check: the figures
/// `cargo xtask motor-catalog` and `hpr motors update` print for the bundled catalog.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogCounts {
    /// Every motor listed.
    pub motors: usize,
    /// The motors with a file that reads, which fly.
    pub motors_flying: usize,
    /// The files indexed.
    pub files: usize,
    /// The snapshot's files the index leaves out, each with its reason ([`Catalog::left_out`]).
    pub left_out: usize,
    /// The files whose [`CurveCheck::passes`].
    pub files_passing: usize,
    /// The motors with at least one passing file.
    pub motors_passing: usize,
}

impl Catalog {
    /// Its [`CatalogCounts`].
    #[must_use]
    pub fn counts(&self) -> CatalogCounts {
        let curves = || self.motors.iter().flat_map(|m| &m.curves);
        CatalogCounts {
            motors: self.motors.len(),
            motors_flying: self.motors.iter().filter(|m| !m.curves.is_empty()).count(),
            files: curves().count(),
            left_out: self.left_out.len(),
            files_passing: curves().filter(|c| c.check.passes).count(),
            motors_passing: self
                .motors
                .iter()
                .filter(|m| m.curves.iter().any(|c| c.check.passes))
                .count(),
        }
    }
}

/// The bytes of data compiled into the crate for [`Catalog::bundled`]: the index and every curve
/// file it reads, as UTF-8 text. It counts the data alone, not the code that reads it; how much a
/// binary grows by it isn't measured.
#[must_use]
pub fn bundled_size_bytes() -> usize {
    bundled::CATALOG_JSON.len()
        + bundled::CURVE_FILES
            .iter()
            .map(|(_, text)| text.len())
            .sum::<usize>()
}

/// The text of a bundled curve file, by its path in the bundled index.
pub fn bundled_curve_text(file: &str) -> Option<&'static str> {
    bundled::CURVE_FILES
        .iter()
        .find(|(path, _)| *path == file)
        .map(|(_, text)| *text)
}

impl CatalogMotor {
    /// The impulse class its designation gives: the class that leads its common name, such as
    /// `I` for `I218`; `None` where the name leads with none. Certification levels go by this
    /// class, not by the impulse measured (issue
    /// [#1831](https://github.com/nrdptel/fusionspace-eridanus/issues/1831)): the NAR's Level 1
    /// procedures (revision of January 1, 2022) say "Manufacturer's designations, not
    /// certification test data, will be used to identify suitability for the certification level
    /// being attempted". [`CatalogMotor::impulse_class`] is the default curve file's integrated
    /// impulse's class instead, which lies in another class on 20 of the bundled 1,004 motors: 6
    /// a class lower (the AeroTech I218R's curve gives 319.15 N·s, an H) and 14 higher. Two more,
    /// the K1000S and the K1400F, have no curve file, and their records' impulse is a class higher.
    pub fn designated_class(&self) -> Option<ImpulseClass> {
        let name = self.common_name.trim();
        let (label, rest) = ["1/8A", "1/4A", "1/2A"]
            .iter()
            .find_map(|fraction| name.strip_prefix(fraction).map(|rest| (*fraction, rest)))
            .or_else(|| {
                let letter = name.get(..1)?;
                Some((letter, name.get(1..)?))
            })?;
        // A class letter is followed by the average thrust's digits, as in `I218` or `1/2A3`.
        if !rest.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        label.parse().ok()
    }

    /// The delay settings read from [`CatalogMotor::delays`]; empty when none are recorded.
    pub fn delays(&self) -> DelayList {
        DelayList::parse(self.delays.as_deref().unwrap_or(""))
    }

    /// Reads a curve of this motor from its file's text.
    ///
    /// # Errors
    ///
    /// - [`MotorError::Inconsistent`] if `curve` is not one of this motor's curves, or the file
    ///   doesn't hold exactly one motor.
    /// - The format's parse error ([`eng::parse`], [`rse::parse`]).
    /// - [`ThrustCurve::new`]'s errors.
    pub fn thrust_curve(
        &self,
        curve: &CatalogCurve,
        text: &str,
    ) -> Result<ThrustCurve, MotorError> {
        self.check_own(curve)?;
        read_curve_file(curve, text).map(|(thrust, _, _)| thrust)
    }

    /// Refuses a curve listed under another motor, which would pair this motor's masses and
    /// envelope with the wrong thrust.
    fn check_own(&self, curve: &CatalogCurve) -> Result<(), MotorError> {
        if self.curves.contains(curve) {
            Ok(())
        } else {
            Err(MotorError::Inconsistent(format!(
                "curve {} is not one of {}'s curves",
                curve.simfile_id, self.designation
            )))
        }
    }

    /// The motor with the curve read from `text`, built with [`SolidMotor::from_envelope`] from
    /// this entry's diameter, length and masses. The curve file's header is used only for a mass
    /// the metadata lacks.
    ///
    /// # Errors
    ///
    /// As [`CatalogMotor::thrust_curve`] and [`SolidMotor::from_envelope`], and
    /// [`MotorError::Inconsistent`] for a hybrid (HPR Sim models solids only) or when neither the
    /// metadata nor the file gives the masses. The text is not checked against the curve's SHA-256:
    /// pass the file the curve names.
    pub fn motor(&self, curve: &CatalogCurve, text: &str) -> Result<SolidMotor, MotorError> {
        self.check_solid()?;
        self.check_own(curve)?;
        let (thrust, header_propellant_kg, header_total_kg) = read_curve_file(curve, text)?;
        let propellant_kg = self
            .propellant_mass_g
            .map_or(header_propellant_kg, |g| g * 1e-3);
        let total_kg = self.total_mass_g.map_or(header_total_kg, |g| g * 1e-3);
        self.with_envelope(thrust, propellant_kg, total_kg)
    }

    /// [`CatalogMotor::motor`] with `masses` in place of the entry's.
    fn motor_with(
        &self,
        curve: &CatalogCurve,
        text: &str,
        masses: &FlownMasses,
    ) -> Result<SolidMotor, MotorError> {
        self.check_solid()?;
        self.check_own(curve)?;
        let (thrust, _, _) = read_curve_file(curve, text)?;
        self.with_envelope(thrust, masses.propellant_g * 1e-3, masses.total_g * 1e-3)
    }

    /// Refuses a hybrid.
    fn check_solid(&self) -> Result<(), MotorError> {
        if self.motor_type == MotorType::Hybrid {
            return Err(MotorError::Inconsistent(format!(
                "{} is a hybrid; HPR Sim models solid motors only",
                self.designation
            )));
        }
        Ok(())
    }

    /// The motor of `thrust` in this entry's case, with these masses.
    fn with_envelope(
        &self,
        thrust: ThrustCurve,
        propellant_kg: f64,
        total_kg: f64,
    ) -> Result<SolidMotor, MotorError> {
        if !(propellant_kg > 0.0 && total_kg > 0.0) {
            return Err(MotorError::Inconsistent(format!(
                "{} has no propellant and loaded masses",
                self.designation
            )));
        }
        SolidMotor::from_envelope(
            thrust,
            self.diameter_mm * 1e-3,
            self.length_mm * 1e-3,
            propellant_kg,
            total_kg,
        )
    }

    /// The motor with its default curve ([`CatalogMotor::default_curve`]).
    ///
    /// # Errors
    ///
    /// [`MotorError::Inconsistent`] if the entry has no bundled curve file, and
    /// [`CatalogMotor::motor`]'s errors.
    pub fn bundled_motor(&self) -> Result<SolidMotor, MotorError> {
        let (curve, text) = self.default_curve_text().ok_or_else(|| {
            MotorError::Inconsistent(format!("{} has no bundled curve", self.designation))
        })?;
        self.motor(curve, text)
    }

    /// The motor's curves in the order its default is taken ([ADR-298][adr-298] §5): a file
    /// whose check passes first, then the order [ADR-154][adr-154] fetches in, RASP before
    /// RockSim, each ranked by who measured it (a certification test, the maker, then a user),
    /// the index's order within a rank.
    ///
    /// [adr-154]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0154-motors-fetched-from-thrustcurve-by-name.md
    /// [adr-298]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0298-every-solid-motor-in-four-increments.md
    pub fn ranked_curves(&self) -> Vec<&CatalogCurve> {
        let mut curves: Vec<&CatalogCurve> = self.curves.iter().collect();
        // Stable: within a rank, the index's order.
        curves.sort_by_key(|curve| {
            let format = match curve.format {
                CurveFormat::Rasp => 0,
                CurveFormat::RockSim => 1,
            };
            let source = match curve.source {
                CurveSource::Certification => 0,
                CurveSource::Manufacturer => 1,
                CurveSource::User => 2,
            };
            (!curve.check.passes, format, source)
        });
        curves
    }

    /// The curve a flight takes when none is named: the first of
    /// [`CatalogMotor::ranked_curves`] whose file is bundled, so a passing file where one is.
    pub fn default_curve(&self) -> Option<&CatalogCurve> {
        self.default_curve_text().map(|(curve, _)| curve)
    }

    /// The curve a design file's motor flies: the file OpenRocket's curve for `digest` maps to
    /// ([`crate::openrocket_curves::files_for`]) where it is one of this motor's bundled files
    /// ([ADR-288][adr-288] §3), with that file's own masses ([ADR-434][adr-434]); else
    /// [`CatalogMotor::default_curve`], as [`CatalogMotor::motor`] flies it. `None` when the motor
    /// has no bundled file.
    ///
    /// [adr-288]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0288-every-solid-motor-ships-in-the-package.md
    /// [adr-434]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0434-m10-2b17-in-three-and-the-motors-a-file-names.md
    pub fn curve_for_digest<'a>(&'a self, digest: Option<&str>) -> Option<DesignCurve<'a>> {
        let named = digest
            .and_then(|digest| self.curve_in(crate::openrocket_curves::files_for(digest)))
            .and_then(|curve| Some((curve, bundled_curve_text(&curve.file)?)));
        let source = match (named, digest) {
            (Some(_), _) => DesignCurveSource::Digest,
            (None, Some(_)) => DesignCurveSource::UnmatchedDigest,
            (None, None) => DesignCurveSource::NoDigest,
        };
        let (curve, text) = named.or_else(|| self.default_curve_text())?;
        Some(DesignCurve {
            motor: self,
            curve,
            text,
            source,
        })
    }

    /// The motor's curve whose file's id is one of `files`.
    fn curve_in(&self, files: &[String]) -> Option<&CatalogCurve> {
        self.curves
            .iter()
            .find(|curve| files.contains(&curve.simfile_id))
    }

    /// [`CatalogMotor::default_curve`] with its bundled file's text.
    pub fn default_curve_text(&self) -> Option<(&CatalogCurve, &'static str)> {
        self.ranked_curves()
            .into_iter()
            .find_map(|curve| Some((curve, bundled_curve_text(&curve.file)?)))
    }

    /// The figures of `curve`'s check outside [`CHECK_BOUND`] of this motor's stated ones, in the
    /// order total impulse, average thrust, burn time; empty when the file passes.
    pub fn failing_figures(&self, curve: &CatalogCurve) -> Vec<FigureGap> {
        curve
            .check
            .gaps(&self.stated)
            .into_iter()
            .filter(|gap| !gap.within_bound())
            .collect()
    }

    /// The warning for flying `curve` when the propellant mass it flies with (the entry's, else
    /// its header's; [`CatalogMotor::motor`]) is more than [`PROPELLANT_SHORT_BOUND`] below the
    /// record's, naming both masses and the gap; `None` when
    /// it isn't (a file exactly at the bound draws none), when the record states no propellant
    /// mass, or when the file isn't bundled or doesn't read.
    pub fn propellant_warning(&self, curve: &CatalogCurve) -> Option<String> {
        self.propellant_warning_for(curve, &self.flown_masses(curve)?)
    }

    /// The masses flying `curve` takes ([`CatalogMotor::motor`]), read from its file once: the
    /// entry's, which are its default file's, where it gives them, else the file header's, so a
    /// file other than the default is held to the masses it flies with. `None` when the file
    /// isn't bundled or doesn't read.
    fn flown_masses(&self, curve: &CatalogCurve) -> Option<FlownMasses> {
        let text = bundled_curve_text(&curve.file)?;
        let (_, propellant_kg, total_kg) = read_curve_file(curve, text).ok()?;
        Some(FlownMasses {
            propellant_g: self.propellant_mass_g.unwrap_or(propellant_kg * 1000.0),
            total_g: self.total_mass_g.unwrap_or(total_kg * 1000.0),
        })
    }

    /// [`CatalogMotor::propellant_warning`] on masses already read.
    fn propellant_warning_for(&self, curve: &CatalogCurve, masses: &FlownMasses) -> Option<String> {
        // The entry's masses are its default file's, so that file, or any where the entry gives
        // none, flies its own.
        let own = self.propellant_mass_g.is_none()
            || self
                .default_curve()
                .is_some_and(|default| default.simfile_id == curve.simfile_id);
        let name = self.name();
        let flies = if own {
            format!("{name}'s curve file {} gives", curve.simfile_id)
        } else {
            format!(
                "{name} flies curve file {} with the default file's",
                curve.simfile_id
            )
        };
        light_propellant_warning(&flies, masses, &self.record_masses())
    }

    /// Whether [`CatalogMotor::delays`] lists the delay typed as `delay` ([`split_delay`]), or the
    /// designation ends with it, as `168H54-10A` does though its file lists no 10. A listed `0` is
    /// either no delay or a plugged motor, so it is both. `S`, `M` and `L` have no seconds to
    /// compare, so none is listed. A file can list fewer delays than the maker sells, so `false`
    /// doesn't say the motor has no such delay.
    #[must_use]
    pub fn is_listed_with(&self, delay: &str) -> bool {
        let own = split_delay(&self.designation).is_some_and(|(_, own)| {
            own.eq_ignore_ascii_case(delay)
                || own
                    .parse::<u8>()
                    .is_ok_and(|seconds| delay.parse() == Ok(seconds))
        });
        own || self.delays().delays.iter().any(|listed| match listed {
            Delay::Seconds(seconds) => delay.parse() == Ok(*seconds),
            Delay::Plugged => delay.eq_ignore_ascii_case("P"),
            Delay::ZeroOrPlugged => delay.eq_ignore_ascii_case("P") || delay.parse() == Ok(0.0),
        })
    }

    /// The motor as a warning names it: its maker's short name and its designation.
    fn name(&self) -> String {
        format!("{} {}", self.manufacturer_abbrev, self.designation)
    }

    /// The masses its record states.
    fn record_masses(&self) -> RecordMasses {
        RecordMasses {
            propellant_g: self.stated.propellant_mass_g,
            total_g: self.stated.total_mass_g,
        }
    }

    /// The warnings for the masses flying `curve` takes ([`CatalogMotor::motor`]): a loaded mass
    /// more than [`LOADED_MASS_BOUND`] from the record's, either way, naming both, and how far the
    /// propellant and the burnout mass each are from it where it states them; else a burnout mass,
    /// loaded less propellant, more than [`BURNOUT_MASS_BOUND`] of the record's from it, either way,
    /// naming both, or, where the record states no loaded mass, that much lighter than the flown loaded
    /// mass less the record's propellant; and a propellant share outside [`PROPELLANT_SHARE_SPAN`],
    /// the span the records state. Empty when none holds, or when the file isn't bundled or doesn't read. Compared as
    /// masses, so one exactly at its bound draws none. A NaN flown mass warns. A record loaded
    /// mass that is NaN, infinite or not above zero, or a record propellant mass that is NaN,
    /// infinite, below zero or not below the loaded mass, counts as no record.
    pub fn mass_warnings(&self, curve: &CatalogCurve) -> Vec<String> {
        self.flown_masses(curve)
            .map(|masses| record_mass_warnings(&self.name(), &masses, &self.record_masses()))
            .unwrap_or_default()
            .into_iter()
            .map(|warning| warning.message)
            .collect()
    }

    /// Every warning flying `curve` draws: its failing check ([`CatalogMotor::check_warning`]),
    /// a light propellant mass ([`CatalogMotor::propellant_warning`]) and its masses against the
    /// record ([`CatalogMotor::mass_warnings`]), in that order.
    pub fn flight_warnings(&self, curve: &CatalogCurve) -> Vec<String> {
        self.flight_warning_kinds(curve)
            .into_iter()
            .map(|warning| warning.message)
            .collect()
    }

    /// [`CatalogMotor::flight_warnings`], each with its kind, so a count by kind doesn't hang on
    /// the words (issue #1287). The file is read once.
    pub fn flight_warning_kinds(&self, curve: &CatalogCurve) -> Vec<MotorWarning> {
        let mut warnings: Vec<MotorWarning> = self
            .check_warning(curve)
            .map(|message| MotorWarning::new(MotorWarningKind::FailedCheck, message))
            .into_iter()
            .collect();
        if let Some(masses) = self.flown_masses(curve) {
            warnings.extend(
                self.propellant_warning_for(curve, &masses)
                    .map(|message| MotorWarning::new(MotorWarningKind::LightPropellant, message)),
            );
            warnings.extend(record_mass_warnings(
                &self.name(),
                &masses,
                &self.record_masses(),
            ));
        }
        warnings
    }

    /// The warning for flying `curve` when its check fails, naming the motor, the file and each
    /// failing figure's signed gap, file against ThrustCurve.org's stated figure; `None` when it
    /// passes.
    pub fn check_warning(&self, curve: &CatalogCurve) -> Option<String> {
        if curve.check.passes {
            return None;
        }
        let gaps: Vec<String> = self
            .failing_figures(curve)
            .iter()
            .map(|gap| format!("{} {}", gap.figure.name(), gap.percent_text()))
            .collect();
        Some(format!(
            "{}'s curve file {} is more than 1% from ThrustCurve.org's figures for it: {}",
            self.designation,
            curve.simfile_id,
            gaps.join(", ")
        ))
    }
}

/// Why a design file's motor flies the bundled file it does ([`CatalogMotor::curve_for_digest`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DesignCurveSource {
    /// The design's digest names the file: its curve is the one OpenRocket flies.
    Digest,
    /// The design gives a digest no bundled file of the motor is matched to, so the motor's default
    /// file flies, which may not be the curve OpenRocket flies.
    UnmatchedDigest,
    /// The design gives no digest, so the motor's default file flies.
    NoDigest,
}

/// The bundled file a design file's motor flies, and why ([`CatalogMotor::curve_for_digest`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DesignCurve<'a> {
    motor: &'a CatalogMotor,
    /// The file's entry in the catalog.
    pub curve: &'a CatalogCurve,
    text: &'static str,
    /// Why this file flies.
    pub source: DesignCurveSource,
}

impl DesignCurve<'_> {
    /// The motor flown. A file the digest names flies its own header's masses, which are the ones
    /// OpenRocket flies with that curve: the entry's are its default file's, up to 67% of the loaded
    /// mass apart. A header with no masses, and any other file, flies the entry's
    /// ([`CatalogMotor::motor`]).
    ///
    /// # Errors
    /// As [`CatalogMotor::motor`].
    pub fn motor(&self) -> Result<SolidMotor, MotorError> {
        match self.own_masses() {
            Some(masses) => self.motor.motor_with(self.curve, self.text, &masses),
            None => self.motor.motor(self.curve, self.text),
        }
    }

    /// Every warning flying it draws: one for a digest no bundled file is matched to, then
    /// [`DesignCurve::length_warning`]'s, then [`CatalogMotor::flight_warnings`]'s, on the masses
    /// [`DesignCurve::motor`] flies.
    pub fn warnings(&self) -> Vec<String> {
        let name = self.motor.name();
        let mut warnings = Vec::new();
        if self.source == DesignCurveSource::UnmatchedDigest {
            warnings.push(format!(
                "no bundled curve file of {name} is matched to the curve the design's digest \
                 names, so it flies file {}, the catalog's own choice: its thrust and masses may \
                 not be the ones OpenRocket flies",
                self.curve.simfile_id
            ));
        }
        warnings.extend(self.length_warning());
        let Some(masses) = self.own_masses() else {
            warnings.extend(self.motor.flight_warnings(self.curve));
            return warnings;
        };
        warnings.extend(self.motor.check_warning(self.curve));
        warnings.extend(
            file_mass_warnings(
                &name,
                &self.curve.simfile_id,
                &masses,
                &self.motor.record_masses(),
            )
            .into_iter()
            .map(|warning| warning.message),
        );
        warnings
    }

    /// The case length the file's own header gives, mm: a `.eng` header's third field, a `.rse`
    /// engine's `len`. `None` for a file that doesn't read or holds other than one motor, as
    /// [`DesignCurve::motor`] refuses one.
    pub fn file_length_mm(&self) -> Option<f64> {
        match self.curve.format {
            CurveFormat::Rasp => match eng::parse(self.text).ok()?.value.entries.as_slice() {
                [entry] => Some(entry.length_mm),
                _ => None,
            },
            CurveFormat::RockSim => match rse::parse(self.text).ok()?.value.engines.as_slice() {
                [engine] => Some(engine.length_mm),
                _ => None,
            },
        }
    }

    /// The warning for a file whose own header gives a case length 1 mm or more from the catalog
    /// entry's ([issue #2067][i2067], [ADR-439][adr-439]); `None` for one within it.
    ///
    /// The motor flies the entry's length, as every catalog motor does
    /// ([`SolidMotor::from_envelope`]): its mass is centered half that length forward of the
    /// nozzle, and HPR Sim places a case of any length with its aft end at the nozzle
    /// (`hpr_design::PlacedMotor`). A file the digest names that isn't the motor's default can
    /// give another length. If that length is the right one, the mass sits `(L_file − L_entry)/2`
    /// farther forward than it flies: a longer file reads the stability margin low, the safe side,
    /// and a shorter one high, the side that flatters. The entry's length is the motor's default
    /// file's header, so only a file the digest names can draw this. The `.ork` reader's own
    /// size check, on the case a design records, warns above 1 mm rather than at it.
    ///
    /// Neither length need be the certified one, so the warning names [issue #2109][i2109] too:
    /// on 43 rows checked against certification figures, the catalog's length agreed on 27 and
    /// ThrustCurve.org's record length on 34 (`docs/research/digest-file-case-lengths.md`). Where
    /// the certified length is neither, the mass sits elsewhere again, and which way the margin
    /// then errs isn't known.
    ///
    /// [i2067]: https://github.com/nrdptel/fusionspace-eridanus/issues/2067
    /// [i2109]: https://github.com/nrdptel/fusionspace-eridanus/issues/2109
    /// [adr-439]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0439-a-digest-named-file-flies-the-catalog-s-case-length.md
    pub fn length_warning(&self) -> Option<String> {
        let file_mm = self.file_length_mm()?;
        let entry_mm = self.motor.length_mm;
        let longer_mm = file_mm - entry_mm;
        // Headers give lengths to a thousandth of a millimeter or coarser; the allowance keeps a
        // difference of exactly 1 mm from falling under it in floating point.
        if !longer_mm.is_finite() || longer_mm.abs() < 1.0 - 1e-9 {
            return None;
        }
        let (side, margin) = if longer_mm > 0.0 {
            ("forward", "low, the safe side")
        } else {
            ("aft", "high, the side that flatters")
        };
        Some(format!(
            "{}: its curve file {} gives the case as {file_mm} mm long, and HPR Sim's motor \
             catalog as {entry_mm} mm. HPR Sim flies {entry_mm} mm, with the case's aft end at \
             the nozzle. If {file_mm} mm is right, the motor's mass sits {:.1} mm farther {side} \
             than flown, and the stability margin reads {margin}. OpenRocket 24.12 places the \
             mass elsewhere, so its margin differs too (issue #2067). Neither length need be the \
             certified one: on 43 motors checked, the catalog's agreed with the certification \
             figure on 27 and ThrustCurve.org's record on 34, and where the certified length is \
             neither, the margin may read high or low (issue #2109)",
            self.motor.name(),
            self.curve.simfile_id,
            0.5 * longer_mm.abs(),
        ))
    }

    /// The file's own header masses, where the digest names the file and its header gives both.
    fn own_masses(&self) -> Option<FlownMasses> {
        if self.source != DesignCurveSource::Digest {
            return None;
        }
        let (_, propellant_kg, total_kg) = read_curve_file(self.curve, self.text).ok()?;
        (propellant_kg > 0.0 && total_kg > 0.0).then_some(FlownMasses {
            propellant_g: propellant_kg * 1e3,
            total_g: total_kg * 1e3,
        })
    }
}

#[cfg(test)]
mod tests {
    use sha2::{Digest, Sha256};

    use super::*;

    /// The bundled catalog, which these tests hold.
    fn bundled() -> &'static Catalog {
        Catalog::bundled().unwrap()
    }

    /// Issue #1831: every bundled motor's common name leads with its designated class, and on
    /// 22 of them the listed impulse's class differs, 6 a class lower and 16 higher, as the issue
    /// counted. Two of the higher have no curve file, so 20 say so when shown.
    #[test]
    fn the_designated_class_leads_the_common_name() {
        let class = |name: &str| bundled().find(name).next().unwrap().designated_class();
        let label = |name: &str| class(name).unwrap().label();
        assert_eq!(label("I218R"), "I");
        assert_eq!(label("BB-38-640"), "J");
        assert_eq!(label("H155F"), "H");
        assert_eq!(label("I600R"), "I");
        assert_eq!(label("1266J760-19A"), "J");
        let (mut lower, mut higher) = (0, 0);
        let mut no_file = Vec::new();
        for motor in &bundled().motors {
            let designated = motor
                .designated_class()
                .unwrap_or_else(|| panic!("{} has no designated class", motor.common_name));
            let curve = motor.impulse_class;
            if curve < designated {
                lower += 1;
            } else if curve > designated {
                higher += 1;
            }
            if curve != designated && motor.curves.is_empty() {
                no_file.push(motor.designation.as_str());
            }
        }
        assert_eq!((lower, higher), (6, 16));
        assert_eq!(no_file, ["K1000S", "K1400F"]);
        // The fractions of an A class, and a name that doesn't lead with a class.
        let named = |common_name: &str| CatalogMotor {
            common_name: common_name.to_owned(),
            ..bundled().motors[0].clone()
        };
        assert_eq!(named("1/2A3").designated_class().unwrap().label(), "1/2A");
        assert_eq!(named("1/8A0.3").designated_class().unwrap().label(), "1/8A");
        assert_eq!(named("MICRO_MAXX").designated_class(), None);
        assert_eq!(named("").designated_class(), None);
        assert_eq!(named("J").designated_class(), None);
    }

    /// M5.7a's 32 files, as OpenRocket's fixture lists them, are each indexed under their motor
    /// and pass their check, so none of them warns.
    #[test]
    fn m5_7a_s_32_files_are_indexed_and_pass() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../validation/fixtures/motor/openrocket-curve-stats.json"
        ))
        .unwrap();
        let files: Vec<&str> = fixture["curves"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                c["file"]
                    .as_str()
                    .unwrap()
                    .trim_start_matches("crates/hpr-motor/data/thrustcurve/")
            })
            .collect();
        assert_eq!(files.len(), 32);
        for file in files {
            let (motor, curve) = bundled()
                .motors
                .iter()
                .find_map(|m| m.curves.iter().find(|c| c.file == file).map(|c| (m, c)))
                .unwrap_or_else(|| panic!("{file} isn't indexed"));
            assert!(curve.check.passes, "{file}");
            assert_eq!(motor.check_warning(curve), None, "{file}");
        }
    }

    /// Loft lesson L41: Loft's bundled curves were 45 public domain, 38 with no license, 22
    /// unknown and 3 "free" (which can include GPL), with no label kept. Here every bundled file
    /// carries ThrustCurve.org's label for it, and none is one its uploader restricted
    /// ([ADR-288][adr-288] §1–2 takes in the rest).
    ///
    /// [adr-288]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0288-every-solid-motor-ships-in-the-package.md
    #[test]
    fn bundled_curves_have_permissive_license() {
        let catalog = bundled();
        assert!(!catalog.motors.is_empty());
        let mut files = 0;
        for motor in &catalog.motors {
            for curve in &motor.curves {
                assert!(
                    curve.license.is_bundleable(),
                    "{} {}: {:?}",
                    motor.designation,
                    curve.simfile_id,
                    curve.license
                );
                assert!(bundled_curve_text(&curve.file).is_some(), "{}", curve.file);
                files += 1;
            }
        }
        // Every compiled-in file is indexed, so nothing unlicensed rides along.
        assert_eq!(files, bundled::CURVE_FILES.len());
        // Each file is byte for byte what was downloaded from its recorded URL.
        for motor in &catalog.motors {
            for curve in &motor.curves {
                let text = bundled_curve_text(&curve.file).unwrap();
                let digest: String = Sha256::digest(text.as_bytes())
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect();
                assert_eq!(digest, curve.sha256, "{}", curve.file);
                assert!(curve.url.contains(&curve.simfile_id));
            }
        }
        assert!(!CurveLicense::Other.is_bundleable());
        assert!(CurveLicense::Free.is_bundleable());
        assert!(CurveLicense::Unknown.is_bundleable());
        assert!(CurveLicense::PublicDomain.is_bundleable());
    }

    /// The late starts `docs/format/eng.md` counts: of the 1,701 bundled files, 3 start so late that
    /// the ramp from ignition holds over 5% of the impulse, 12% at most.
    #[test]
    fn three_bundled_curves_start_late() {
        let mut files = 0;
        let mut late = Vec::new();
        for curve in bundled().motors.iter().flat_map(|motor| &motor.curves) {
            let text = bundled_curve_text(&curve.file).unwrap();
            let warnings = if curve.file.ends_with(".rse") {
                crate::rse::parse(text).unwrap().warnings
            } else {
                crate::eng::parse(text).unwrap().warnings
            };
            files += 1;
            late.extend(warnings.into_iter().filter_map(|warning| {
                let (_, share) = warning.message.split_once("to there holds ")?;
                share.split_once('%')?.0.parse::<u32>().ok()
            }));
        }
        late.sort_unstable();
        assert_eq!(
            (files, late.len(), late.last()),
            (1_701, 3, Some(&12)),
            "{late:?}"
        );
    }

    /// Loft lesson L42: Loft's impulse checks allowed −8% to +8%, and a mis-sourced curve flew
    /// about 26% high until caught. Every figure the bundled index lists for a motor is its
    /// default file's own, bit for bit: `cargo xtask motor-catalog` works them out with the
    /// methods the simulator flies (#295), so what `hpr motors` lists is what flies. Every file
    /// stored as passing (M5.7c, [ADR-304][adr-304]) is within 1% of its motor's ThrustCurve.org
    /// record in total impulse, average thrust and burn time, worked out here from its text, and
    /// within 1% of what ThrustCurve.org's own code works out from it in those and its peak
    /// thrust, reading two samples at one time as a step as hpr does (M1.3's bound;
    /// [`every_bundled_curve_matches_thrustcurve_statistics_code`] holds the figures to 1e-12, and
    /// pins the files where the code's standard 50 µs merge moves them). The oracle fixture holds
    /// exactly the files stored as passing.
    ///
    /// [adr-304]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0304-every-passing-file-held-to-the-oracles.md
    #[test]
    fn every_bundled_curve_impulse_within_1pct_of_thrustcurve() {
        let oracle: AnalyzeOracle = serde_json::from_str(include_str!(
            "../../../validation/fixtures/motor/thrustcurve-analyze-stats.json"
        ))
        .unwrap();
        let catalog = bundled();
        let mut checked = 0;
        let mut listed = 0;
        for motor in &catalog.motors {
            for curve in &motor.curves {
                if motor.default_curve() != Some(curve)
                    && !oracle.curves.iter().any(|c| c.file == curve.file)
                {
                    continue;
                }
                let text = bundled_curve_text(&curve.file).unwrap();
                let thrust = motor.thrust_curve(curve, text).unwrap();
                let theirs = oracle
                    .curves
                    .iter()
                    .find(|c| c.file == curve.file)
                    .map(|c| c.unmerged.unwrap_or(c.standard()));
                for (stated, computed, by_thrustcurve, what) in [
                    (
                        motor.total_impulse_ns,
                        thrust.total_impulse_ns(),
                        theirs.map(|t| t.total_impulse_ns),
                        "total impulse",
                    ),
                    (
                        motor.average_thrust_n,
                        thrust.average_thrust_n(),
                        theirs.map(|t| t.average_thrust_n),
                        "average thrust",
                    ),
                    (
                        motor.burn_time_s,
                        thrust.burn_time_s(),
                        theirs.map(|t| t.burn_time_s),
                        "burn time",
                    ),
                    (
                        motor.max_thrust_n.unwrap(),
                        thrust.peak_thrust_n(),
                        theirs.map(|t| t.max_thrust_n),
                        "peak thrust",
                    ),
                ] {
                    if curve.check.passes && what != "peak thrust" {
                        let record = match what {
                            "total impulse" => motor.stated.total_impulse_ns,
                            "average thrust" => motor.stated.average_thrust_n,
                            _ => motor.stated.burn_time_s,
                        };
                        assert!(
                            (computed - record).abs() <= 0.01 * record,
                            "{} ({}) is stored as passing, but its {what} {computed} is {:+.3}% \
                             from its record's {record}",
                            motor.designation,
                            curve.simfile_id,
                            100.0 * (computed - record) / record
                        );
                    }
                    if motor.default_curve() == Some(curve) {
                        assert_eq!(
                            stated.to_bits(),
                            computed.to_bits(),
                            "{} ({}): the index's {what} {stated} is not its curve's {computed}",
                            motor.designation,
                            curve.simfile_id,
                        );
                    }
                    let Some(by_thrustcurve) = by_thrustcurve else {
                        continue;
                    };
                    let error = (computed - by_thrustcurve) / by_thrustcurve;
                    assert!(
                        error.abs() <= 0.01,
                        "{} ({}): {what} {computed} against ThrustCurve's code's {by_thrustcurve} \
                         ({:+.2}%)",
                        motor.designation,
                        curve.simfile_id,
                        100.0 * error
                    );
                }
                if motor.default_curve() == Some(curve) {
                    assert_eq!(
                        ImpulseClass::from_total_impulse(motor.total_impulse_ns).unwrap(),
                        motor.impulse_class,
                        "{}",
                        motor.designation
                    );
                    listed += 1;
                }
                assert_eq!(
                    theirs.is_some(),
                    curve.check.passes,
                    "{} ({}): the oracle fixture should hold exactly the files stored as passing",
                    motor.designation,
                    curve.simfile_id
                );
                checked += usize::from(theirs.is_some());
            }
        }
        assert_eq!(checked, oracle.curves.len());
        let passing = catalog
            .motors
            .iter()
            .flat_map(|m| &m.curves)
            .filter(|c| c.check.passes)
            .count();
        assert_eq!(checked, passing);
        // M5.7b1's snapshot: 412 of its 1,701 files pass (`cargo xtask motor-catalog`).
        assert_eq!(passing, 412);
        assert_eq!(
            listed,
            catalog
                .motors
                .iter()
                .filter(|m| !m.curves.is_empty())
                .count()
        );
    }

    /// The bundled catalog's counts are M5.7b1's snapshot's, each recounted here by hand, and its
    /// size is the bytes of the index and of each curve file it reads, each once.
    #[test]
    fn bundled_counts_and_size_are_the_files() {
        let catalog = Catalog::bundled().unwrap();
        let counts = catalog.counts();
        let mut flying = 0;
        let mut files = 0;
        let mut passing = 0;
        let mut motors_passing = 0;
        let mut bytes = bundled::CATALOG_JSON.len();
        for motor in &catalog.motors {
            flying += usize::from(!motor.curves.is_empty());
            files += motor.curves.len();
            let here = motor.curves.iter().filter(|c| c.check.passes).count();
            passing += here;
            motors_passing += usize::from(here > 0);
            for curve in &motor.curves {
                bytes += bundled_curve_text(&curve.file).unwrap().len();
            }
        }
        assert_eq!(
            (
                counts.motors,
                counts.motors_flying,
                counts.files,
                counts.left_out
            ),
            (catalog.motors.len(), flying, files, catalog.left_out.len())
        );
        assert_eq!(
            (counts.files_passing, counts.motors_passing),
            (passing, motors_passing)
        );
        // M5.7b1's snapshot (`cargo xtask motor-catalog` prints the same).
        assert_eq!(
            (
                counts.motors,
                counts.motors_flying,
                counts.files,
                counts.left_out
            ),
            (1_004, 924, 1_701, 5)
        );
        assert_eq!((counts.files_passing, counts.motors_passing), (412, 239));
        // Every file compiled in is one the index reads, so the two sums agree; and the total is
        // the bytes `wc -c` gives for `data/thrustcurve/catalog.json` and those 1,701 files.
        assert_eq!(bundled::CURVE_FILES.len(), files);
        assert_eq!(bundled_size_bytes(), bytes);
        assert_eq!(bytes, 4_196_056);
    }

    /// #1813: an ejection delay runs from where the thrust falls to 5% of its peak (NFPA 1125,
    /// §7.8.4), not from the curve's last point. AeroTech's L400 has the longest tail of the
    /// catalog's default curves, 3.65 s: its burn ends at 12.29 s and its curve at 15.94 s. No
    /// delay but 0 that a bundled motor offers is shorter than its curve's tail, so the rule that no
    /// charge fires before burnout moves the charge of a zero delay alone.
    #[test]
    fn a_delay_runs_from_the_burns_end_and_no_offered_one_ends_inside_the_tail() {
        let catalog = Catalog::bundled().unwrap();
        let l400 = catalog.find("L400W").next().unwrap();
        let motor = l400.bundled_motor().unwrap();
        assert!((motor.burnout_time_s() - 15.938).abs() < 1e-9);
        assert!((motor.burn_end_s() - 12.286).abs() < 1e-3);
        let peak_n = motor.curve().peak_thrust_n();
        let at_end_n = motor.curve().thrust_n(motor.burn_end_s());
        assert!((at_end_n - 0.05 * peak_n).abs() < 1e-9 * peak_n);
        let fires_s = motor.burnout_time_s() + motor.charge_after_burnout_s(10.0);
        assert!((fires_s - (motor.burn_end_s() + 10.0)).abs() < 1e-12);
        // No charge fires before the propellant has gone.
        for delay_s in [0.0, 1.0, 3.65] {
            assert_eq!(motor.charge_after_burnout_s(delay_s), 0.0);
        }
        assert!(motor.charge_after_burnout_s(f64::NAN).is_nan());

        let (mut tails_s, mut offered) = (Vec::new(), 0);
        for entry in &catalog.motors {
            let Ok(motor) = entry.bundled_motor() else {
                continue;
            };
            let tail_s = motor.burnout_time_s() - motor.burn_end_s();
            assert!(tail_s >= 0.0, "{}", entry.designation);
            tails_s.push((tail_s, entry.designation.as_str()));
            for delay in entry.delays().delays {
                if let Delay::Seconds(delay_s) = delay {
                    offered += 1;
                    assert!(
                        delay_s > tail_s,
                        "{} offers {delay_s} s inside its {tail_s} s tail",
                        entry.designation
                    );
                }
            }
        }
        tails_s.sort_by(|a, b| a.0.total_cmp(&b.0));
        let count = tails_s.len();
        assert_eq!((count, offered), (924, 1_702));
        // The sizes the motor page and `docs/research/delay-clock-start.md` give.
        assert!((tails_s[count / 2].0 - 0.067).abs() < 5e-4);
        assert!((tails_s[count * 9 / 10].0 - 0.300).abs() < 5e-3);
        let (longest_s, name) = tails_s[count - 1];
        assert!((longest_s - 3.65).abs() < 5e-3 && name == "L400W", "{name}");
    }

    /// Every bundled entry's size, masses and delays are its default curve file header's (#295):
    /// the masses to the microgram, as `cargo xtask motor-catalog` writes a `.eng` header's
    /// kilograms in grams. A motor with no file that reads lists its record's (`xtask`'s
    /// `every_record_is_a_motor_and_every_file_is_indexed_or_left_out`).
    #[test]
    fn every_bundled_size_mass_and_delay_is_the_header_s() {
        let catalog = bundled();
        for motor in &catalog.motors {
            let Some(curve) = motor.default_curve() else {
                assert!(motor.curves.is_empty(), "{}", motor.designation);
                continue;
            };
            let text = bundled_curve_text(&curve.file).unwrap();
            let (diameter_mm, length_mm, delays, propellant_g, total_g) = match curve.format {
                CurveFormat::Rasp => {
                    let entry = eng::parse(text).unwrap().value.entries.remove(0);
                    (
                        entry.diameter_mm,
                        entry.length_mm,
                        Some(entry.delays),
                        entry.propellant_mass_kg * 1e3,
                        entry.total_mass_kg * 1e3,
                    )
                }
                CurveFormat::RockSim => {
                    let engine = rse::parse(text).unwrap().value.engines.remove(0);
                    (
                        engine.diameter_mm,
                        engine.length_mm,
                        engine.delays,
                        engine.propellant_mass_g,
                        engine.initial_mass_g,
                    )
                }
            };
            let name = &motor.designation;
            assert_eq!(motor.diameter_mm, diameter_mm, "{name}");
            assert_eq!(motor.length_mm, length_mm, "{name}");
            assert_eq!(motor.delays, delays, "{name}");
            assert!(
                (motor.propellant_mass_g.unwrap() - propellant_g).abs() <= 5e-7,
                "{name}"
            );
            assert!(
                (motor.total_mass_g.unwrap() - total_g).abs() <= 5e-7,
                "{name}"
            );
        }
    }

    /// Of ThrustCurve.org's API records the bundled index copies only each motor's four stated
    /// figures (ADR-298; `records.json` beside the files holds the records unchanged): no
    /// certifying body, update date, availability or adjustable-delay flag, and no API capture.
    #[test]
    fn bundled_index_holds_no_thrustcurve_record_fields() {
        for key in [
            "cert_org",
            "updated_on",
            "availability",
            "delay_adjustable",
            "motors_url",
            "api/v1",
        ] {
            assert!(
                !bundled::CATALOG_JSON.contains(key),
                "the bundled index holds {key}"
            );
        }
        let catalog = bundled();
        assert_eq!(
            catalog.snapshot.files_url,
            "https://www.thrustcurve.org/simfiles/"
        );
        for curve in catalog.motors.iter().flat_map(|m| &m.curves) {
            assert!(curve.url.starts_with(&catalog.snapshot.files_url));
        }
    }

    /// Loft lesson L43: a catalog's envelope overrides the curve file's header; one header said
    /// 75 mm for a 54 mm motor. The bundled index now takes its envelope from the headers
    /// themselves (#295; `cargo xtask motor-catalog` refuses a reload whose case names another
    /// diameter), so the override is shown on an index entry made to differ from its header: an
    /// invented 1000 mm and 12,000 g for the N3300R, whose file says 1060 mm.
    #[test]
    fn metadata_overrides_header_envelope() {
        let catalog = bundled();
        let bundled_entry = catalog.find("N3300R").next().unwrap();
        let curve = &bundled_entry.curves[0];
        let text = bundled_curve_text(&curve.file).unwrap();
        let header = &eng::parse(text).unwrap().value.entries[0];
        assert_eq!(header.length_mm, 1060.0);
        assert_eq!(bundled_entry.length_mm, 1060.0);
        let motor = CatalogMotor {
            length_mm: 1000.0,
            total_mass_g: Some(12000.0),
            ..bundled_entry.clone()
        };
        let built = motor.motor(curve, text).unwrap();
        // The envelope default centers the dry mass on the index's length, not the header's.
        assert!((built.dry().cg_m - 0.500).abs() < 1e-12);
        let loaded = built.state(0.0).total;
        assert!((loaded.mass_kg - 12.000).abs() < 1e-9);
        assert!((bundled_entry.bundled_motor().unwrap().dry().cg_m - 0.530).abs() < 1e-12);
        // With no index masses, the header's are used.
        let bare = CatalogMotor {
            propellant_mass_g: None,
            total_mass_g: None,
            ..motor.clone()
        };
        let fallback = bare.motor(curve, text).unwrap();
        assert!((fallback.state(0.0).total.mass_kg - header.total_mass_kg).abs() < 1e-12);
        assert!((fallback.dry().cg_m - 0.500).abs() < 1e-12);
    }

    /// M1.3's done-when: parse-write-parse round trips are identical, on every bundled file.
    #[test]
    fn every_bundled_file_round_trips_bit_for_bit() {
        let catalog = bundled();
        for motor in &catalog.motors {
            for curve in &motor.curves {
                let text = bundled_curve_text(&curve.file).unwrap();
                match curve.format {
                    CurveFormat::Rasp => {
                        let first = eng::parse(text).unwrap().value;
                        let written = eng::write(&first).unwrap();
                        let second = eng::parse(&written).unwrap().value;
                        assert_eq!(second, first, "{}", curve.file);
                        assert_eq!(eng::tests::bits(&second), eng::tests::bits(&first));
                        assert_eq!(eng::write(&second).unwrap(), written);
                    }
                    CurveFormat::RockSim => {
                        let first = rse::parse(text).unwrap().value;
                        let written = rse::write(&first).unwrap();
                        let second = rse::parse(&written).unwrap().value;
                        assert_eq!(second, first, "{}", curve.file);
                        assert_eq!(rse::tests::bits(&second), rse::tests::bits(&first));
                        assert_eq!(rse::write(&second).unwrap(), written);
                    }
                }
            }
        }
    }

    #[test]
    fn finds_motors_and_reads_delays() {
        let catalog = bundled();
        let j760: Vec<_> = catalog.find("j760").collect();
        assert!(j760.iter().any(|m| m.designation == "1266J760-19A"));
        assert!(j760.iter().all(|m| m.common_name == "J760"));
        assert_eq!(catalog.find("1266J760-19A").count(), 1);
        let plugged = catalog.find("L3200").next().unwrap();
        assert_eq!(plugged.delays().delays, [Delay::Plugged]);
        assert!(catalog.find("no such motor").next().is_none());
        // ADR-302: a maker's name narrows the match, and within one maker a designation beats
        // a common name; across makers both stay, so `C6` finds Southern Cross's SCR-C6 too.
        let c6: Vec<_> = catalog.find("C6").collect();
        assert!(c6.len() > 1 && c6.iter().any(|m| m.designation == "SCR-C6"));
        let estes: Vec<_> = catalog.find("Estes C6").collect();
        assert_eq!(estes.len(), 1);
        assert_eq!(estes[0].manufacturer_abbrev, "Estes");
        assert_eq!(catalog.find("estes industries c6").count(), 1);
        assert_eq!(catalog.find("EstesC6").count(), 0);
        let d5: Vec<_> = catalog.find("D5").collect();
        assert_eq!(d5.len(), 1);
        assert_eq!(d5[0].designation, "D5");
        assert!(catalog.find("D5-P").all(|m| m.designation == "D5-P"));
        assert_eq!(catalog.find("Quest no such motor").count(), 0);
        // Every motor's selector finds it alone, and no maker has two motors of one designation.
        for motor in &catalog.motors {
            let selector = catalog.selector(motor);
            let found: Vec<_> = catalog.find(&selector).collect();
            assert_eq!(found.len(), 1, "{selector}");
            assert_eq!(found[0].motor_id, motor.motor_id, "{selector}");
        }
        // Every bundled motor with a file that reads builds; one with none can't fly.
        for motor in &catalog.motors {
            if motor.curves.is_empty() {
                assert!(motor.bundled_motor().is_err(), "{}", motor.designation);
                continue;
            }
            let built = motor.bundled_motor().unwrap();
            assert!(
                built.propellant_initial_mass_kg() > 0.0,
                "{}",
                motor.designation
            );
        }
    }

    #[test]
    fn catalog_json_reads_thrustcurve_license_values_and_rejects_others() {
        assert!(matches!(
            Catalog::from_json("{}"),
            Err(MotorError::Catalog(_))
        ));
        let with = |license: &str| {
            Catalog::from_json(&bundled::CATALOG_JSON.replacen("\"license\": \"PD\",", license, 1))
        };
        // The index's first public-domain file, the one `with` relabels.
        let first_pd = bundled()
            .motors
            .iter()
            .flat_map(|m| &m.curves)
            .find(|c| c.license == CurveLicense::PublicDomain)
            .unwrap()
            .simfile_id
            .clone();
        let first_license = |catalog: Catalog| {
            catalog
                .motors
                .iter()
                .flat_map(|m| &m.curves)
                .find(|c| c.simfile_id == first_pd)
                .unwrap()
                .license
        };
        assert!(with("\"license\": \"GPL\",").is_err());
        assert_eq!(
            first_license(with("\"license\": \"free\",").unwrap()),
            CurveLicense::Free
        );
        // ThrustCurve's API leaves the key out, or blank, when no license is recorded.
        assert_eq!(first_license(with("").unwrap()), CurveLicense::Unknown);
        assert_eq!(
            first_license(with("\"license\": \"\",").unwrap()),
            CurveLicense::Unknown
        );
        let hybrid = bundled::CATALOG_JSON.replacen(
            "\"motor_type\": \"SU\"",
            "\"motor_type\": \"hybrid\"",
            1,
        );
        let hybrid = Catalog::from_json(&hybrid).unwrap();
        let first_su = bundled()
            .motors
            .iter()
            .position(|m| m.motor_type == MotorType::SingleUse)
            .unwrap();
        assert_eq!(hybrid.motors[first_su].motor_type, MotorType::Hybrid);
        assert!(hybrid.motors[first_su].bundled_motor().is_err());
    }

    #[test]
    fn a_curve_of_another_motor_is_refused() {
        let catalog = Catalog::bundled().unwrap();
        let (this, other) = (&catalog.motors[0], &catalog.motors[1]);
        let curve = &other.curves[0];
        let text = bundled_curve_text(&curve.file).unwrap();
        assert!(other.motor(curve, text).is_ok());
        assert!(matches!(
            this.motor(curve, text),
            Err(MotorError::Inconsistent(message)) if message.contains(&curve.simfile_id)
        ));
        assert!(this.thrust_curve(curve, text).is_err());
    }

    /// A file that holds a second motor isn't taken for a motor's curve, though the second can't
    /// be read: the one that reads may not be the one meant.
    #[test]
    fn a_curve_file_with_a_motor_left_out_is_refused() {
        let catalog = Catalog::bundled().unwrap();
        let mut seen = [false; 2];
        for motor in &catalog.motors {
            for curve in &motor.curves {
                let rasp = curve.format == CurveFormat::Rasp;
                if seen[usize::from(rasp)] {
                    continue;
                }
                let text = bundled_curve_text(&curve.file).unwrap();
                if motor.motor(curve, text).is_err() {
                    continue;
                }
                seen[usize::from(rasp)] = true;
                let two = if rasp {
                    format!("{text}\n;\nX1 29 124 P 0.100 0.200 Invented\n0.05 100.0\n")
                } else {
                    text.replacen("</engine>", "</engine><engine code=\"X1\"/>", 1)
                };
                let refused = motor.motor(curve, &two);
                assert!(
                    matches!(&refused, Err(MotorError::Inconsistent(message))
                        if message.contains("holds 2 motors, not one")),
                    "{}: {refused:?}",
                    curve.file
                );
            }
        }
        assert_eq!(seen, [true; 2]);
    }

    #[derive(Debug, serde::Deserialize)]
    struct AnalyzeOracle {
        oracle: String,
        selection: String,
        curves: Vec<AnalyzeCurve>,
    }

    /// One file's figures from ThrustCurve.org's code: with its standard 50 µs merge, and, where
    /// that merge folded any points, with every sample kept (`unmerged`).
    #[derive(Debug, serde::Deserialize)]
    struct AnalyzeCurve {
        file: String,
        merged_points: usize,
        total_impulse_ns: f64,
        burn_time_s: f64,
        average_thrust_n: f64,
        max_thrust_n: f64,
        burn_start_s: f64,
        burn_end_s: f64,
        unmerged: Option<AnalyzeFigures>,
    }

    #[derive(Debug, Clone, Copy, serde::Deserialize)]
    struct AnalyzeFigures {
        total_impulse_ns: f64,
        burn_time_s: f64,
        average_thrust_n: f64,
        max_thrust_n: f64,
        burn_start_s: f64,
        burn_end_s: f64,
    }

    impl AnalyzeCurve {
        /// The figures with ThrustCurve.org's standard 50 µs merge.
        fn standard(&self) -> AnalyzeFigures {
            AnalyzeFigures {
                total_impulse_ns: self.total_impulse_ns,
                burn_time_s: self.burn_time_s,
                average_thrust_n: self.average_thrust_n,
                max_thrust_n: self.max_thrust_n,
                burn_start_s: self.burn_start_s,
                burn_end_s: self.burn_end_s,
            }
        }
    }

    /// The passing files where ThrustCurve.org's 50 µs merge averages two samples at one time
    /// into one point and so moves a figure past 1e-12, each with that figure's gap there
    /// (ADR-304): hpr reads the two as a step, and matches the code with every sample kept. A
    /// merging file past these must match the merged figures too, and each of these must still
    /// differ.
    /// The figure is the one of total impulse, burn time, average and peak thrust that moves
    /// most, hpr's against the merged, in percent to the digits written.
    const MERGE_MOVES: &[(&str, &str, &str)] = &[
        ("curves/5f4294d20002e9000000013c.eng", "burn time", "+0.50"),
        ("curves/5f4294d20002e90000000591.rse", "peak thrust", "+6.5"),
        ("curves/5f4294d20002e90000000144.eng", "burn time", "+0.61"),
        (
            "curves/5f4294d20002e9000000014b.eng",
            "average thrust",
            "+0.28",
        ),
        ("curves/5f4294d20002e9000000014e.eng", "burn time", "+0.19"),
        (
            "curves/5f4294d20002e900000005a3.rse",
            "average thrust",
            "+0.023",
        ),
    ];

    /// hpr's statistics against ThrustCurve.org's own code (`simulate/analyze/analyze.js`, run
    /// unchanged by `validation/oracles/thrustcurve/analyze_stats.js`) on every file stored as
    /// passing (M5.7c). Unlike the 1% check against the records, which sorts the files, this can
    /// fail: it checks that hpr computes what ThrustCurve computes, to rounding. Where the code's
    /// 50 µs merge folds points, hpr matches it with every sample kept, and moves a figure only on
    /// the files [`MERGE_MOVES`] names.
    #[test]
    fn every_bundled_curve_matches_thrustcurve_statistics_code() {
        let oracle: AnalyzeOracle = serde_json::from_str(include_str!(
            "../../../validation/fixtures/motor/thrustcurve-analyze-stats.json"
        ))
        .unwrap();
        assert!(oracle.oracle.contains("analyze.js at commit 577afa6"));
        assert!(oracle.selection.contains("stores as passing"));
        let catalog = bundled();
        let mut worst = 0.0f64;
        let mut moved = Vec::new();
        for expected in &oracle.curves {
            let (motor, curve) = catalog
                .motors
                .iter()
                .find_map(|m| {
                    m.curves
                        .iter()
                        .find(|c| c.file == expected.file)
                        .map(|c| (m, c))
                })
                .unwrap();
            assert!(curve.check.passes, "{}", expected.file);
            assert_eq!(
                expected.unmerged.is_some(),
                expected.merged_points > 0,
                "{}",
                expected.file
            );
            let thrust = motor
                .thrust_curve(curve, bundled_curve_text(&curve.file).unwrap())
                .unwrap();
            let (start, end) = thrust.burn_window_s();
            let ours = AnalyzeFigures {
                total_impulse_ns: thrust.total_impulse_ns(),
                burn_time_s: thrust.burn_time_s(),
                average_thrust_n: thrust.average_thrust_n(),
                max_thrust_n: thrust.peak_thrust_n(),
                burn_start_s: start,
                burn_end_s: end,
            };
            let gaps = |theirs: AnalyzeFigures| {
                [
                    (
                        ours.total_impulse_ns,
                        theirs.total_impulse_ns,
                        "total impulse",
                    ),
                    (ours.burn_time_s, theirs.burn_time_s, "burn time"),
                    (
                        ours.average_thrust_n,
                        theirs.average_thrust_n,
                        "average thrust",
                    ),
                    (ours.max_thrust_n, theirs.max_thrust_n, "peak thrust"),
                    (ours.burn_start_s, theirs.burn_start_s, "burn start"),
                    (ours.burn_end_s, theirs.burn_end_s, "burn end"),
                ]
                .map(|(ours, theirs, what)| {
                    (
                        (ours - theirs).abs() / theirs.abs().max(1e-3),
                        ours,
                        theirs,
                        what,
                    )
                })
            };
            for (error, ours, theirs, what) in
                gaps(expected.unmerged.unwrap_or(expected.standard()))
            {
                worst = worst.max(error);
                assert!(
                    error <= 1e-12,
                    "{}: {what} {ours} against {theirs}",
                    expected.file
                );
            }
            let merged = gaps(expected.standard());
            if merged.iter().any(|(error, ..)| *error > 1e-12) {
                moved.push(expected.file.as_str());
                // The headline figure the merge moves most, and its signed gap in percent.
                let (_, ours, theirs, what) = merged[..4]
                    .iter()
                    .copied()
                    .max_by(|a, b| a.0.total_cmp(&b.0))
                    .unwrap();
                let named = MERGE_MOVES.iter().find(|(file, ..)| *file == expected.file);
                if let Some((_, figure, percent)) = named {
                    let decimals = percent.split('.').nth(1).map_or(0, str::len);
                    let measured = format!("{:+.decimals$}", 100.0 * (ours - theirs) / theirs);
                    assert_eq!(
                        (what, measured.as_str()),
                        (*figure, *percent),
                        "{}: the merge's largest move",
                        expected.file
                    );
                }
            }
        }
        let named: Vec<&str> = MERGE_MOVES.iter().map(|(file, ..)| *file).collect();
        assert_eq!(
            moved, named,
            "the files whose figures ThrustCurve's 50 µs merge moves aren't the ones named"
        );
        eprintln!("largest relative difference from ThrustCurve's code: {worst:.2e}");
    }

    /// OpenRocket 24.12's record of the same files, written by
    /// `validation/oracles/openrocket/motors.py`.
    #[derive(Debug, serde::Deserialize)]
    struct OpenRocketRecord {
        openrocket: String,
        inputs_sha256: std::collections::BTreeMap<String, String>,
        jar_sha256: String,
        curves: Vec<OpenRocketCurve>,
    }

    #[derive(Debug, serde::Deserialize)]
    struct OpenRocketCurve {
        file: String,
        sha256: String,
        #[serde(default)]
        motors: Vec<OpenRocketMotor>,
        #[serde(default)]
        driver_error: Option<String>,
    }

    #[derive(Debug, serde::Deserialize)]
    struct OpenRocketMotor {
        common_name: String,
        total_impulse_ns: f64,
        max_thrust_n: f64,
        average_thrust_n: f64,
        burn_time_s: f64,
        burn_time_estimate_s: f64,
        first_time_s: f64,
        points: usize,
    }

    /// hpr's total impulse against OpenRocket 24.12's own estimate for the same file, on every
    /// bundled curve (M2.2c1). Both integrate the file's points with the trapezoid rule, so the
    /// milestone's 0.1% is met with room to spare; the check is the bound the milestone names, and
    /// the run prints the spread.
    ///
    /// Three more of OpenRocket's numbers are the same quantity as one of hpr's, so they are held
    /// too: `getMaxThrustEstimate` is the largest *listed* thrust, which is
    /// [`ThrustCurve::peak_thrust_n`] on every bundled curve (none lists a sample a step skips),
    /// `getBurnTimeEstimate` is the 5%-of-peak window ([`ThrustCurve::burn_time_s`], the NFPA 1125
    /// rule), and `getBurnTime` is the curve's whole duration ([`ThrustCurve::end_time_s`]), not a
    /// window. OpenRocket prepends an origin to a file whose first point is after ignition, exactly
    /// as hpr does, so the point counts are held equal as well.
    ///
    /// One quantity is a real difference, printed here and written down with its size in ADR-066
    /// rather than held: OpenRocket's average thrust divides the impulse *inside* the window by the
    /// window, where hpr (with ThrustCurve.org's code) divides the whole curve's impulse by it, so
    /// hpr's is the higher on every curve.
    #[test]
    fn openrocket_s_total_impulse_matches_every_bundled_curve() {
        let record: OpenRocketRecord = serde_json::from_str(include_str!(
            "../../../validation/fixtures/motor/openrocket-curve-stats.json"
        ))
        .unwrap();
        assert_eq!(record.openrocket, "24.12");
        // The record moves only when its script runs, never by hand (Loft lesson L76).
        assert_eq!(
            record.inputs_sha256["motors.py"],
            "1049b94c2c0da896dd84887a06b5ff8fd72865350aa98a2f9e1c8b7e14d5e3e7",
        );
        assert_eq!(
            record.jar_sha256,
            "4959b72f52f5f607941e9722abbb7b7f0c4a38ebbbf84204a329db9f31c4f897",
        );
        // ADR-066's check holds M5.7a's 32 files, and the whole catalog doesn't widen it (ADR-288).
        assert_eq!(record.curves.len(), 32);
        let catalog = bundled();
        let mut worst_impulse = 0.0f64;
        let mut worst_peak = 0.0f64;
        let mut average = Vec::new();
        let mut identical = true;
        let mut files = std::collections::BTreeSet::new();
        for entry in &record.curves {
            let file = entry
                .file
                .strip_prefix("crates/hpr-motor/data/thrustcurve/")
                .expect("the record names the bundled file");
            assert_eq!(entry.driver_error, None, "{file}");
            let [theirs] = &entry.motors[..] else {
                panic!("{file}: OpenRocket read {} motors", entry.motors.len());
            };
            let (motor, curve) = catalog
                .motors
                .iter()
                .find_map(|m| m.curves.iter().find(|c| c.file == file).map(|c| (m, c)))
                .unwrap_or_else(|| panic!("{file} is not a bundled curve"));
            // The record is tied to the bytes OpenRocket read, which are the bytes hpr reads.
            assert_eq!(curve.sha256, entry.sha256, "{file}");
            assert!(files.insert(file.to_owned()), "{file} twice");
            // The two catalogs spell a designation differently (ThrustCurve's `131G84-10A` is
            // OpenRocket's `131-G84-GR-10A`, read from the file's own header), so the common name
            // is what can be compared; the file's SHA-256 is what ties the record to the motor.
            assert_eq!(
                name_key(&motor.common_name).collect::<String>(),
                name_key(&theirs.common_name).collect::<String>(),
                "{file}"
            );
            let text = bundled_curve_text(file).unwrap();
            let thrust = motor.thrust_curve(curve, text).unwrap();
            for (ours, theirs, what, bound) in [
                (
                    thrust.total_impulse_ns(),
                    theirs.total_impulse_ns,
                    "total impulse",
                    1e-3,
                ),
                (
                    thrust.peak_thrust_n(),
                    theirs.max_thrust_n,
                    "peak thrust",
                    1e-12,
                ),
                (
                    thrust.burn_time_s(),
                    theirs.burn_time_estimate_s,
                    "burn time",
                    1e-12,
                ),
                (
                    thrust.end_time_s(),
                    theirs.burn_time_s,
                    "curve duration",
                    1e-12,
                ),
            ] {
                assert!(theirs > 0.0, "{file}: {what} {theirs}");
                let error = (ours - theirs).abs() / theirs;
                if what == "total impulse" {
                    worst_impulse = worst_impulse.max(error);
                } else {
                    worst_peak = worst_peak.max(error);
                }
                assert!(error <= bound, "{file}: {what} {ours} against {theirs}");
                // Each is the same quantity computed twice, and each comes out bit for bit equal,
                // which is what the guide and ADR-066 claim.
                identical &= ours == theirs;
            }
            // Both readers prepend `(0, 0)` to a file whose first point is after ignition (29 of
            // the 32), so both count that point and neither starts late.
            assert_eq!(thrust.times_s()[0], 0.0, "{file}");
            assert_eq!(theirs.first_time_s, 0.0, "{file}");
            assert_eq!(thrust.times_s().len(), theirs.points, "{file}");
            // The one definition that differs, measured rather than held, and signed: hpr's
            // whole-curve numerator makes it the higher on every curve.
            average.push(
                (thrust.average_thrust_n() - theirs.average_thrust_n) / theirs.average_thrust_n,
            );
        }
        assert_eq!(files.len(), record.curves.len(), "a file twice or missing");
        assert!(
            identical,
            "impulse, peak thrust, burn time and duration are no longer bit for bit OpenRocket's"
        );
        average.sort_by(f64::total_cmp);
        let mid = average.len() / 2;
        let median = if average.len().is_multiple_of(2) {
            0.5 * (average[mid - 1] + average[mid])
        } else {
            average[mid]
        };
        let (low, high) = (average[0] * 100.0, average[average.len() - 1] * 100.0);
        assert!(low > 0.0, "hpr's average thrust is no longer the higher");
        eprintln!(
            "against OpenRocket 24.12 on {} curves: total impulse, peak thrust, the 5% burn-time \
             window and the curve's duration are all bit for bit equal (worst relative differences \
             {worst_impulse:.2e} and {worst_peak:.2e}); hpr's average thrust is higher by \
             {low:+.4}% to {high:+.4}% (median {:+.4}%), because its numerator is the whole curve's \
             impulse and OpenRocket's is the window's",
            average.len(),
            median * 100.0,
        );
    }

    /// ADR-298 §4: every bundled file's stored check is its curve's figures against its motor's
    /// stated ones, worked out again here, and the stated figures are the committed record's,
    /// bit for bit, over every file of the whole catalog. A failing file is stored with its
    /// failing check, and its warning names it.
    #[test]
    fn every_bundled_check_is_its_file_against_its_record() {
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../data/thrustcurve/records.json")).unwrap();
        let records = records["records"].as_array().unwrap();
        let bits = |value: &serde_json::Value| value.as_f64().map(f64::to_bits);
        let catalog = bundled();
        let mut checked = 0;
        for motor in &catalog.motors {
            let name = &motor.designation;
            let record = records
                .iter()
                .find(|r| r["motorId"] == motor.motor_id.as_str())
                .unwrap_or_else(|| panic!("{name}: no record"));
            let stated = &motor.stated;
            assert_eq!(
                Some(stated.total_impulse_ns.to_bits()),
                bits(&record["totImpulseNs"])
            );
            assert_eq!(
                Some(stated.average_thrust_n.to_bits()),
                bits(&record["avgThrustN"])
            );
            assert_eq!(
                Some(stated.burn_time_s.to_bits()),
                bits(&record["burnTimeS"])
            );
            assert_eq!(
                stated.max_thrust_n.map(f64::to_bits),
                bits(&record["maxThrustN"])
            );
            for curve in &motor.curves {
                let text = bundled_curve_text(&curve.file).unwrap();
                let thrust = motor.thrust_curve(curve, text).unwrap();
                assert_eq!(CurveCheck::of(&thrust, stated), curve.check, "{name}");
                // A failing file is stored with its check (ADR-298 §2) and warned of when flown.
                assert_eq!(
                    curve.check.passes,
                    motor.failing_figures(curve).is_empty(),
                    "{name}"
                );
                match motor.check_warning(curve) {
                    None => assert!(curve.check.passes, "{name}"),
                    Some(warning) => {
                        assert!(!curve.check.passes, "{name}");
                        assert!(warning.contains(&curve.simfile_id), "{name}: {warning}");
                    }
                }
                checked += 1;
            }
        }
        assert_eq!(checked, bundled::CURVE_FILES.len());
    }

    /// ADR-298 §4: a figure exactly 1% from the stated one passes on either side, and the next
    /// float past it fails. A stated figure that isn't positive, or a NaN, fails.
    #[test]
    fn a_figure_exactly_one_percent_away_passes_and_one_past_fails() {
        let gap = |file: f64, stated: f64| FigureGap {
            figure: CheckedFigure::BurnTime,
            file,
            stated,
        };
        assert!(gap(101.0, 100.0).within_bound());
        assert!(gap(99.0, 100.0).within_bound());
        assert!(gap(100.0, 100.0).within_bound());
        assert!(!gap(101.0_f64.next_up(), 100.0).within_bound());
        assert!(!gap(99.0_f64.next_down(), 100.0).within_bound());
        assert_eq!(gap(101.0, 100.0).relative(), 0.01);
        assert_eq!(gap(99.0, 100.0).relative(), -0.01);
        assert!(!gap(0.0, 0.0).within_bound());
        assert!(!gap(-1.0, -1.0).within_bound());
        assert!(!gap(f64::NAN, 100.0).within_bound());
        assert!(!gap(100.0, f64::NAN).within_bound());
        // A failing figure never prints as within 1%; a passing one keeps two decimals.
        assert_eq!(gap(101.004, 100.0).percent_text(), "+1.004%");
        assert_eq!(gap(98.9996, 100.0).percent_text(), "-1.0004%");
        assert_eq!(
            gap(101.0_f64.next_up(), 100.0).percent_text(),
            "+1.00000000000001%"
        );
        assert_eq!(gap(101.0, 100.0).percent_text(), "+1.00%");
        assert_eq!(gap(100.996, 100.0).percent_text(), "+1.00%");
        assert_eq!(gap(102.0, 100.0).percent_text(), "+2.00%");
        // One unit past 1%, the quotient needs 16 decimals to read as past it.
        let past = gap(242.70152480324737, 240.2985394091558);
        assert!(!past.within_bound());
        assert_eq!(past.percent_text(), "+1.0000000000000002%");
        assert_eq!(gap(-1.0, -1.0).percent_text(), "n/a");
    }

    /// A stored pass its figures contradict is refused when the index is read: the flag ranks the
    /// files, so a wrong one would fly a failing file silently.
    #[test]
    fn a_stored_pass_its_figures_contradict_is_refused() {
        let flipped = bundled::CATALOG_JSON.replacen("\"passes\": true", "\"passes\": false", 1);
        assert!(matches!(
            Catalog::from_json(&flipped),
            Err(MotorError::Catalog(message)) if message.contains("stores passes: false")
        ));
    }

    /// A narrowed read refuses what the whole index's read does, for a motor it keeps.
    #[test]
    fn a_narrowed_read_refuses_a_contradicted_pass_it_keeps() {
        let flipped = bundled::CATALOG_JSON.replacen("\"passes\": true", "\"passes\": false", 1);
        assert!(matches!(
            Catalog::narrowed(&flipped, &|_| true),
            Err(MotorError::Catalog(message)) if message.contains("stores passes: false")
        ));
    }

    /// Reading every motor by the narrowed route builds what the whole index's read builds, so
    /// the bundled index is laid out as that route reads it.
    #[test]
    fn a_narrowed_read_keeping_everything_is_the_catalog() {
        let whole = bundled();
        let narrowed = Catalog::narrowed(bundled::CATALOG_JSON, &|_| true).unwrap();
        assert_eq!(narrowed.motors, whole.motors);
        assert_eq!(narrowed.source, whole.source);
        assert_eq!(narrowed.selection, whole.selection);
        assert_eq!(narrowed.snapshot, whole.snapshot);
    }

    /// A motor's keys are its own, however its strings read: a name with escapes or the text of
    /// another field in it, and a curve's fields, which sit deeper, don't stand in for them.
    #[test]
    fn a_narrowed_read_takes_each_motors_own_keys() {
        let mut catalog = bundled().clone();
        catalog.motors.truncate(3);
        catalog.motors[0].designation = "A\"8\\n\n      \"designation\": \"Z9".to_owned();
        catalog.motors[1].common_name = "\n    }\n  ]".to_owned();
        let text = serde_json::to_string_pretty(&catalog).unwrap();
        let read = Catalog::narrowed(&text, &|_| true).unwrap();
        assert_eq!(read.motors, catalog.motors);
        let named = |name: String| {
            let name = std::cell::RefCell::new(name);
            Catalog::narrowed(&text, &|keys: &MotorKeys<'_>| {
                keys.designation == *name.borrow()
            })
            .unwrap()
            .motors
            .len()
        };
        assert_eq!(named(catalog.motors[0].designation.clone()), 1);
        assert_eq!(named("Z9".to_owned()), 0);
        // Text not laid out so is refused, not read as no motors.
        let compact = serde_json::to_string(&catalog).unwrap();
        assert!(Catalog::narrowed(&compact, &|_| true).is_err());
    }

    /// `bundled_named` must answer a design's lookup as the whole catalog does, whatever the
    /// spelling of the name, for names that a rival or another maker shares as well: spread over
    /// the catalog, each motor by its designation and its common name, respelled, at its own case
    /// size and at another.
    #[test]
    fn a_narrowed_catalog_finds_for_a_design_as_the_whole_one_does() {
        let whole = bundled();
        let ids = |found: Vec<&CatalogMotor>| -> Vec<String> {
            found.iter().map(|motor| motor.motor_id.clone()).collect()
        };
        let mut compared = 0;
        let mut shared = 0;
        for motor in whole.motors.iter().step_by(23) {
            let respelled = motor.designation.to_lowercase().replace('-', " ");
            for name in [
                motor.designation.as_str(),
                motor.common_name.as_str(),
                respelled.as_str(),
            ] {
                let narrow = Catalog::bundled_named([name]).unwrap();
                for maker in [
                    motor.manufacturer.as_str(),
                    motor.manufacturer_abbrev.as_str(),
                ] {
                    for diameter_mm in [None, Some(motor.diameter_mm), Some(1.0)] {
                        let expected = whole.find_for_design(maker, name, None, diameter_mm);
                        shared += usize::from(expected.len() > 1);
                        assert_eq!(
                            ids(narrow.find_for_design(maker, name, None, diameter_mm)),
                            ids(expected),
                            "{maker} {name} at {diameter_mm:?}"
                        );
                        compared += 1;
                    }
                }
            }
        }
        assert!(compared > 500, "{compared}");
        assert!(shared > 0, "no name found two motors, so the check is thin");
        // A name no motor has keeps none, rather than all.
        assert!(Catalog::bundled_named(["Z9999"]).unwrap().motors.is_empty());
    }

    /// The date every `hpr sim` prints is the whole index's, read from its head alone; an index
    /// with its motors first has no head to read, and is read whole.
    #[test]
    fn the_snapshot_is_read_from_the_index_head() {
        assert_eq!(
            snapshot_in_head(bundled::CATALOG_JSON).as_ref(),
            Some(&bundled().snapshot)
        );
        assert_eq!(Catalog::bundled_snapshot().unwrap(), bundled().snapshot);
        let snapshot = r#""snapshot": { "files_url": "u", "captured": "c" }"#;
        assert!(snapshot_in_head(&format!(r#"{{ "motors": [], {snapshot} }}"#)).is_none());
        assert!(snapshot_in_head(&format!(r#"{{ {snapshot} }}"#)).is_none());
        assert!(snapshot_in_head(&format!(r#"{{ {snapshot}, "motors": [] }}"#)).is_some());
    }

    /// The motor with an id, and only that one.
    #[test]
    fn a_catalog_narrowed_by_id_holds_those_motors() {
        let whole = bundled();
        let wanted = [&whole.motors[3], &whole.motors[700]];
        let narrow =
            Catalog::bundled_with_ids(wanted.iter().map(|motor| motor.motor_id.as_str())).unwrap();
        assert_eq!(narrow.motors.len(), 2);
        assert_eq!(&narrow.motors[0], wanted[0]);
        assert_eq!(&narrow.motors[1], wanted[1]);
    }

    /// A failing figure never prints as within 1%: over 20,000 stated figures from 0.1 to about
    /// 40,000, the first few floats past 1% on either side each print past it.
    #[test]
    fn a_failing_gap_never_prints_inside_one_percent() {
        let mut checked = 0;
        for i in 0..20_000 {
            let stated = 0.1 + f64::from(i) * 1.999_37;
            for (start, step) in [(stated * 1.01, 1.0), (stated * 0.99, -1.0)] {
                let mut file: f64 = start;
                for _ in 0..4 {
                    let gap = FigureGap {
                        figure: CheckedFigure::TotalImpulse,
                        file,
                        stated,
                    };
                    if !gap.within_bound() {
                        let text = gap.percent_text();
                        assert!(!rounds_inside(&text), "{file} against {stated}: {text}");
                        checked += 1;
                    }
                    file = if step > 0.0 {
                        file.next_up()
                    } else {
                        file.next_down()
                    };
                }
            }
        }
        assert!(checked > 100_000, "{checked}");
    }

    /// ADR-298 §4 and §6: each checked figure fails the check alone, and the warning names that
    /// figure only, with its signed gap, file against stated. Each case moves one stated figure
    /// of the bundled J760 so its file's figure sits 1.5% to 3% from it.
    #[test]
    fn each_figure_alone_fails_the_check_and_is_named() {
        let catalog = bundled();
        let motor = catalog.find("J760").next().unwrap();
        let curve = &motor.curves[0];
        let thrust = motor
            .thrust_curve(curve, bundled_curve_text(&curve.file).unwrap())
            .unwrap();
        let all = [
            CheckedFigure::TotalImpulse,
            CheckedFigure::AverageThrust,
            CheckedFigure::BurnTime,
        ];
        for (figure, scale, gap) in [
            (CheckedFigure::TotalImpulse, 1.02, "+2.00%"),
            (CheckedFigure::AverageThrust, 0.97, "-3.00%"),
            (CheckedFigure::BurnTime, 1.015, "+1.50%"),
        ] {
            let mut moved = motor.clone();
            let check = &curve.check;
            match figure {
                CheckedFigure::TotalImpulse => {
                    moved.stated.total_impulse_ns = check.total_impulse_ns / scale;
                }
                CheckedFigure::AverageThrust => {
                    moved.stated.average_thrust_n = check.average_thrust_n / scale;
                }
                CheckedFigure::BurnTime => moved.stated.burn_time_s = check.burn_time_s / scale,
            }
            moved.curves[0].check = CurveCheck::of(&thrust, &moved.stated);
            let moved_curve = &moved.curves[0];
            assert!(!moved_curve.check.passes, "{figure:?}");
            let failing = moved.failing_figures(moved_curve);
            assert_eq!(failing.len(), 1, "{figure:?}");
            assert_eq!(failing[0].figure, figure);
            assert!((failing[0].relative() - (scale - 1.0)).abs() < 1e-12);
            let warning = moved.check_warning(moved_curve).unwrap();
            assert_eq!(
                warning,
                format!(
                    "1266J760-19A's curve file {} is more than 1% from ThrustCurve.org's \
                     figures for it: {} {gap}",
                    curve.simfile_id,
                    figure.name()
                )
            );
            for other in all.iter().filter(|other| **other != figure) {
                assert!(!warning.contains(other.name()), "{warning}");
            }
        }
    }

    /// ADR-298 §5: a motor's files rank a passing file first, then RASP before RockSim, each by
    /// who measured it (a certification test, the maker, a user), the index's order within a
    /// rank.
    #[test]
    fn files_rank_passing_first_then_by_format_and_source() {
        let catalog = bundled();
        let base = &catalog.motors[0];
        let file = |id: &str, format, source, passes| {
            let mut curve = base.curves[0].clone();
            curve.simfile_id = id.to_owned();
            curve.format = format;
            curve.source = source;
            curve.check.passes = passes;
            curve
        };
        use CurveFormat::{Rasp, RockSim};
        use CurveSource::{Certification, Manufacturer, User};
        let mut motor = base.clone();
        motor.curves = vec![
            file("user rasp pass", Rasp, User, true),
            file("cert rse fail", RockSim, Certification, false),
            file("cert rasp fail", Rasp, Certification, false),
            file("mfr rse pass", RockSim, Manufacturer, true),
            file("user rasp fail", Rasp, User, false),
            file("mfr rasp pass", Rasp, Manufacturer, true),
            file("user rasp pass 2", Rasp, User, true),
        ];
        let order: Vec<&str> = motor
            .ranked_curves()
            .iter()
            .map(|curve| curve.simfile_id.as_str())
            .collect();
        assert_eq!(
            order,
            [
                "mfr rasp pass",
                "user rasp pass",
                "user rasp pass 2",
                "mfr rse pass",
                "cert rasp fail",
                "user rasp fail",
                "cert rse fail",
            ]
        );
    }

    /// ADR-298 §5's default on the whole catalog: every motor with a bundled file has a default,
    /// and it passes the 1% check wherever one of its files does (M5.7b2).
    #[test]
    fn every_motor_s_default_passes_where_one_of_its_files_does() {
        let catalog = bundled();
        let mut passing = 0;
        for motor in &catalog.motors {
            let default = motor.default_curve();
            assert_eq!(
                default.is_some(),
                !motor.curves.is_empty(),
                "{}",
                motor.designation
            );
            if motor.curves.iter().any(|c| c.check.passes) {
                passing += 1;
                assert!(
                    default.is_some_and(|c| c.check.passes),
                    "{}",
                    motor.designation
                );
            }
        }
        assert_eq!(passing, 239);
    }

    /// A `.ork` motor's digest picks the file OpenRocket's curve maps to, ahead of the default,
    /// only when that file is one of the motor's own (ADR-288 §3, ADR-302 §4).
    #[test]
    fn a_digest_takes_its_own_file_first() {
        let catalog = bundled();
        let table: serde_json::Value =
            serde_json::from_str(include_str!("../data/openrocket-curves.json")).unwrap();
        // Every digest in the table whose file belongs to a motor with another default.
        let mut moved = 0;
        for entry in table["files"].as_array().unwrap() {
            let digest = entry["digest"].as_str().unwrap();
            let mapped = entry["simfile_id"].as_str().unwrap().to_owned();
            let motor = catalog
                .motors
                .iter()
                .find(|m| m.curves.iter().any(|c| c.simfile_id == mapped))
                .unwrap();
            let default = &motor.default_curve().unwrap().simfile_id;
            let picked = |digest| motor.curve_for_digest(digest).map(|c| &c.curve.simfile_id);
            assert_eq!(picked(Some(digest)), Some(&mapped), "{digest}");
            assert_eq!(picked(None), Some(default));
            assert_eq!(
                picked(Some("00000000000000000000000000000000")),
                Some(default)
            );
            if *default != mapped {
                moved += 1;
                // Another motor's digest leaves the default standing.
                let other = table["files"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|e| e["digest"].as_str())
                    .find(|d| {
                        motor
                            .curve_in(crate::openrocket_curves::files_for(d))
                            .is_none()
                    })
                    .unwrap();
                assert_eq!(picked(Some(other)), Some(default));
            }
        }
        assert!(
            moved > 0,
            "no digest in the table picks a file other than its default"
        );
    }

    /// #1412: a file the digest names flies its own header's masses, which are OpenRocket's for
    /// that curve, not the catalog entry's, which are its default file's. The AeroTech L1500T's
    /// differ the most of OpenRocket's database: by 67% of the loaded mass.
    #[test]
    fn a_file_the_digest_names_flies_its_own_masses() {
        let catalog = bundled();
        let l1500 = catalog
            .motors
            .iter()
            .find(|motor| motor.designation == "L1500T" && motor.manufacturer == "AeroTech")
            .expect("the L1500T");
        let table: serde_json::Value =
            serde_json::from_str(include_str!("../data/openrocket-curves.json")).unwrap();
        let default = l1500.default_curve().unwrap();
        let other = table["files"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| {
                row["motor"] == "AeroTech L1500T"
                    && row["simfile_id"].as_str() != Some(default.simfile_id.as_str())
            })
            .expect("a digest naming another of its files");
        let named = l1500.curve_for_digest(other["digest"].as_str()).unwrap();
        assert_eq!(named.source, DesignCurveSource::Digest);
        assert_eq!(
            named.curve.simfile_id,
            other["simfile_id"].as_str().unwrap()
        );
        let text = bundled_curve_text(&named.curve.file).unwrap();
        let (_, propellant_kg, loaded_kg) = read_curve_file(named.curve, text).unwrap();
        let flown = named.motor().unwrap();
        let loaded = |motor: &SolidMotor| motor.propellant_initial_mass_kg() + motor.dry().mass_kg;
        assert!((flown.propellant_initial_mass_kg() - propellant_kg).abs() < 1e-9);
        assert!((loaded(&flown) - loaded_kg).abs() < 1e-9);
        // With the entry's masses the same file is another motor.
        let entrys = l1500.motor(named.curve, text).unwrap();
        assert_eq!(entrys.curve(), flown.curve());
        assert!((loaded(&entrys) / loaded(&flown) - 1.0).abs() > 0.5);
        // With the motor's own default file, or no digest, the entry's masses fly, as before.
        let by_default = l1500.curve_for_digest(None).unwrap();
        assert_eq!(by_default.source, DesignCurveSource::NoDigest);
        assert_eq!(by_default.motor().unwrap(), l1500.bundled_motor().unwrap());
        assert_eq!(by_default.warnings(), l1500.flight_warnings(default));
    }

    /// #1412: a digest no bundled file of the motor is matched to flies the default file and says
    /// so, first; the digest that names the file, and a design with no digest, don't.
    #[test]
    fn a_digest_with_no_matching_file_warns() {
        let catalog = bundled();
        let i154 = catalog.find("AeroTech I154J").next().expect("the I154J");
        let unmatched = i154
            .curve_for_digest(Some("00000000000000000000000000000000"))
            .unwrap();
        assert_eq!(unmatched.source, DesignCurveSource::UnmatchedDigest);
        assert_eq!(unmatched.curve, i154.default_curve().unwrap());
        let warnings = unmatched.warnings();
        assert_eq!(
            warnings[0],
            format!(
                "no bundled curve file of AeroTech I154J is matched to the curve the design's \
                 digest names, so it flies file {}, the catalog's own choice: its thrust and \
                 masses may not be the ones OpenRocket flies",
                unmatched.curve.simfile_id
            )
        );
        assert_eq!(warnings[1..], i154.flight_warnings(unmatched.curve));
        let silent = i154.curve_for_digest(None).unwrap().warnings();
        assert_eq!(warnings[1..], silent);
        // Every name OpenRocket files a matched digest under finds its own motor, and that motor
        // the row's file: so the AeroTech G80T, whose digest is the G78G/L's too, flies its own.
        let table: serde_json::Value =
            serde_json::from_str(include_str!("../data/openrocket-curves.json")).unwrap();
        let mut names = 0;
        for row in table["files"].as_array().unwrap() {
            let digest = row["digest"].as_str();
            // A maker's own name may hold a comma ("Estes Industries, Inc."), so the names are
            // split where a digest's names can be: before a maker.
            for name in row["motor"]
                .as_str()
                .unwrap()
                .replace(", Inc.", " Inc.")
                .split(", ")
            {
                let (maker, designation) = name.rsplit_once(' ').unwrap();
                let found = catalog.find_for_design(maker, designation, digest, None);
                let [motor] = found[..] else {
                    panic!("{name} is {} motors: {row}", found.len());
                };
                let named = motor.curve_for_digest(digest).unwrap();
                assert_eq!(named.source, DesignCurveSource::Digest, "{name}: {row}");
                assert_eq!(named.curve.simfile_id, row["simfile_id"], "{name}");
                assert!(
                    named
                        .warnings()
                        .iter()
                        .all(|w| !w.contains("is matched to")),
                    "{name}: {row}"
                );
                named.motor().unwrap();
                names += 1;
            }
        }
        assert!(names > table["files"].as_array().unwrap().len());
        let g80 = catalog.find("AeroTech G80T").next().expect("the G80T");
        let own = g80
            .curve_for_digest(Some("bc77ef06b0e4f9471985fe24e1d7fbd6"))
            .unwrap();
        assert_eq!(own.source, DesignCurveSource::Digest);
        assert_ne!(own.curve, g80.default_curve().unwrap());
    }

    /// #994 and #1314: the one rule a fetched file and a design's file are held to, on two files
    /// the fetched-mass survey found. Cesaroni's 273H225-14A, whose propellant is the record's and
    /// whose loaded mass is 293 g against 193 g, is warned of with both burnout masses, 144%
    /// apart; a file light on both masses, as Loki's K690-SF, has its light burnout mass given, not
    /// said to be heavy. Neither says the apogee is low without saying on which rocket.
    #[test]
    fn a_mass_warning_names_each_part_and_which_way_it_moves_the_apogee() {
        let warned = |flown: [f64; 2], record: [Option<f64>; 2]| {
            file_mass_warnings(
                "Maker M1",
                "f1",
                &FlownMasses {
                    propellant_g: flown[0],
                    total_g: flown[1],
                },
                &RecordMasses {
                    propellant_g: record[0],
                    total_g: record[1],
                },
            )
        };
        // A burnout mass of 169.4 g against 69.4 g: 144% heavy.
        let heavy = warned([123.6, 293.0], [Some(123.6), Some(193.0)]);
        assert_eq!(heavy.len(), 1, "{heavy:?}");
        assert_eq!(heavy[0].kind, MotorWarningKind::HeavyLoadedMass);
        assert!(
            heavy[0].message.contains(
                "293.0 g, +51.8% from ThrustCurve.org's record of 193.0 g: +0.0% in propellant, \
                 and a burnout mass, loaded less propellant, of 169.4 g where it gives 69.4 g, \
                 +144.1%;"
            ),
            "{heavy:?}"
        );
        // The K690-SF, light on both: the burnout mass is light too, 850 g against 1,000 g.
        let light = warned([950.0, 1800.0], [Some(1400.0), Some(2400.0)]);
        let kinds: Vec<MotorWarningKind> = light.iter().map(|w| w.kind).collect();
        assert_eq!(
            kinds,
            [
                MotorWarningKind::LightPropellant,
                MotorWarningKind::LightLoadedMass
            ]
        );
        assert!(
            light[0]
                .message
                .contains("a burnout mass -15.0% from its 1000.0 g"),
            "{light:?}"
        );
        // With no loaded mass in the record, only what a right one would mean.
        let unstated = warned([90.0, 200.0], [Some(100.0), None]);
        assert_eq!(unstated.len(), 1, "{unstated:?}");
        assert!(
            unstated[0]
                .message
                .contains("If the loaded mass is right, that is too heavy a burnout mass."),
            "{unstated:?}"
        );
        // A loaded mass heavy by its propellant alone, its burnout mass near the record's: the warning
        // says which part is off, so the reader takes the propellant's side, low on any rocket,
        // not the burnout mass's. The Quest F41W's file and the AeroTech M6000ST's are such.
        let by_propellant = warned([112.0, 212.0], [Some(100.0), Some(200.0)]);
        assert_eq!(by_propellant.len(), 1, "{by_propellant:?}");
        assert!(
            by_propellant[0].message.contains(
                "212.0 g, +6.0% from ThrustCurve.org's record of 200.0 g: +12.0% in propellant, \
                 and a burnout mass, loaded less propellant, of 100.0 g where it gives 100.0 g, \
                 +0.0%;"
            ),
            "{by_propellant:?}"
        );
        // With no propellant mass in the record, the loaded mass alone.
        let bare = warned([100.0, 212.0], [None, Some(200.0)]);
        assert_eq!(bare.len(), 1, "{bare:?}");
        assert!(
            bare[0]
                .message
                .contains("record of 200.0 g; the two disagree"),
            "{bare:?}"
        );
        for warning in heavy
            .iter()
            .chain(&light)
            .chain(&unstated)
            .chain(&by_propellant)
            .chain(&bare)
        {
            // Each part's side, whichever is off (`crates/hpr/src/tests/motor_mass.rs`).
            assert!(
                warning.message.ends_with(
                    "Too heavy a burnout mass reads the apogee low on a heavy rocket and high on a \
                     light one; too heavy a propellant mass reads it low on either. Too light does \
                     the reverse, and reads the margin high"
                ),
                "{warning:?}"
            );
        }
        assert!(warned([100.0, 200.0], [Some(100.0), Some(200.0)]).is_empty());
        assert!(warned([100.0, 200.0], [None, None]).is_empty());
    }

    /// A record with no loaded mass holds no burnout mass, so a file with a heavy propellant mass
    /// warns by its own loaded mass, the burnout mass's bound short: the SK-75-3500's file, whose
    /// "propellant" is its record's burnout mass.
    #[test]
    fn a_light_burnout_mass_warns_where_the_record_has_no_loaded_mass() {
        let warned = |propellant_g: f64, total_g: f64, record_g: f64| {
            let record = RecordMasses {
                propellant_g: Some(record_g),
                total_g: None,
            };
            file_mass_warnings(
                "Maker M1",
                "f1",
                &FlownMasses {
                    propellant_g,
                    total_g,
                },
                &record,
            )
        };
        // The SK-75-3500's header, and its record: 1 - 1646.7/1887.7 = 12.8%.
        let l666 = warned(1887.7, 3534.4, 1646.7);
        assert_eq!(l666.len(), 1, "{l666:?}");
        assert_eq!(l666[0].kind, MotorWarningKind::BurnoutMass);
        assert!(
            l666[0]
                .message
                .contains("burnout mass of 1646.7 g is 12.8% too light"),
            "{l666:?}"
        );
        // The 320H565's mass expended (-4.7%) and the 1/4A2's rounding (-1.8%) are inside the bound.
        assert!(warned(174.2, 362.2, 165.0).is_empty());
        assert!(warned(0.8, 3.6, 0.75).is_empty());
        let mut named: Vec<&str> = bundled()
            .motors
            .iter()
            .filter(|motor| motor.stated.total_mass_g.is_none())
            .filter(|motor| {
                motor.default_curve().is_some_and(|curve| {
                    motor
                        .flight_warning_kinds(curve)
                        .iter()
                        .any(|w| w.kind == MotorWarningKind::BurnoutMass)
                })
            })
            .map(|motor| motor.designation.as_str())
            .collect();
        named.sort_unstable();
        // Counted from records.json and the default files' headers by a script of its own.
        assert_eq!(
            named,
            ["G20", "G35", "G37", "H50", "SK-38-640", "SK-75-3500"]
        );
    }

    /// ADR-302's light-propellant warning errs toward warning, the side a light file flatters:
    /// a file more than 5% under the record warns with its negative gap, one at 5% or less, or
    /// heavier, doesn't, and a record with no mass (none, zero or not finite) gives none.
    #[test]
    fn a_light_propellant_file_warns_and_only_then() {
        let catalog = bundled();
        let (base, curve, file_g) = catalog
            .motors
            .iter()
            .find_map(|motor| {
                let (curve, text) = motor.default_curve_text()?;
                let (_, propellant_kg, _) = read_curve_file(curve, text).ok()?;
                (propellant_kg > 0.0).then(|| (motor, curve.clone(), propellant_kg * 1000.0))
            })
            .unwrap();
        let warning = |record_g: Option<f64>| {
            let mut motor = base.clone();
            motor.stated.propellant_mass_g = record_g;
            motor.propellant_warning(&curve)
        };
        let light = warning(Some(file_g / 0.949)).expect("5.1% light warns");
        assert!(light.contains("-5.10%"), "{light}");
        assert!(light.contains(&curve.simfile_id), "{light}");
        assert_eq!(warning(Some(file_g / 0.951)), None, "4.9% light");
        assert_eq!(warning(Some(file_g)), None, "equal");
        assert_eq!(warning(Some(file_g * 0.5)), None, "heavier");
        for record in [None, Some(0.0), Some(f64::NAN), Some(f64::INFINITY)] {
            assert_eq!(warning(record), None, "{record:?}");
        }
        // Both of a flight's warnings come back, the check's first; the record gives no loaded
        // mass, so no mass warning joins them (#1233's have their own test).
        let mut motor = base.clone();
        motor.stated.propellant_mass_g = Some(file_g / 0.9);
        motor.stated.total_mass_g = None;
        assert!(motor.mass_warnings(&curve).is_empty());
        let mut failing = curve.clone();
        failing.check.passes = false;
        let warnings = motor.flight_warnings(&failing);
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(warnings[0].contains("is more than 1% from"), "{warnings:?}");
        assert!(warnings[1].contains("of propellant"), "{warnings:?}");
    }

    /// Issue #1287: each flight warning carries its kind, in the order and with the words
    /// `flight_warnings` gives, so `cargo xtask motor-catalog` counts by kind, not by the words.
    #[test]
    fn flight_warnings_carry_their_kinds() {
        let catalog = bundled();
        let d8 = catalog
            .motors
            .iter()
            .find(|motor| motor.manufacturer_abbrev == "Quest" && motor.designation == "D8")
            .expect("the Quest D8");
        let curve = d8.default_curve().expect("a bundled file");
        let typed = d8.flight_warning_kinds(curve);
        let words: Vec<String> = typed.iter().map(|w| w.message.clone()).collect();
        assert_eq!(words, d8.flight_warnings(curve));
        let kinds: Vec<MotorWarningKind> = typed.iter().map(|w| w.kind).collect();
        assert!(
            kinds.ends_with(&[
                MotorWarningKind::HeavyLoadedMass,
                MotorWarningKind::PropellantShare
            ]),
            "{kinds:?}"
        );
        // Every motor: the typed list and the words agree.
        for motor in &catalog.motors {
            let Some(curve) = motor.default_curve() else {
                continue;
            };
            let typed: Vec<String> = motor
                .flight_warning_kinds(curve)
                .into_iter()
                .map(|w| w.message)
                .collect();
            assert_eq!(typed, motor.flight_warnings(curve), "{}", motor.designation);
        }
    }

    /// Issue #1287: a record whose propellant mass is not below its loaded mass gives no burnout
    /// mass to hold a file to, so the burnout check doesn't run and draws no warning, whatever
    /// the file's burnout mass, rather than one against a burnout mass of zero or less. The
    /// control, a record whose burnout mass is half the file's, does draw it.
    #[test]
    fn a_record_with_no_burnout_mass_draws_no_burnout_warning() {
        let catalog = bundled();
        let (base, curve) = catalog
            .motors
            .iter()
            .find_map(|motor| {
                let curve = motor.default_curve()?;
                (motor.mass_warnings(curve).is_empty()
                    && motor.total_mass_g.is_some()
                    && motor.propellant_mass_g.is_some())
                .then_some((motor, curve))
            })
            .expect("a motor drawing no mass warning");
        let flown_g = base.total_mass_g.expect("a loaded mass");
        let burnout_g = flown_g - base.propellant_mass_g.expect("a propellant mass");
        let kinds = |record_propellant_g: f64| -> Vec<MotorWarning> {
            let mut motor = base.clone();
            motor.stated.total_mass_g = Some(flown_g);
            motor.stated.propellant_mass_g = Some(record_propellant_g);
            motor.flight_warning_kinds(curve)
        };
        let burnout = |warnings: &[MotorWarning]| {
            warnings
                .iter()
                .filter(|w| w.kind == MotorWarningKind::BurnoutMass)
                .count()
        };
        // The control: the record's burnout mass is half the file's, its propellant between the
        // file's and the loaded mass.
        let control = kinds(flown_g - 0.5 * burnout_g);
        assert_eq!(burnout(&control), 1, "{control:?}");
        // No burnout mass in the record: its propellant equals, then exceeds, its loaded mass.
        for record_propellant_g in [flown_g, flown_g * 1.2] {
            let warnings = kinds(record_propellant_g);
            assert_eq!(burnout(&warnings), 0, "{record_propellant_g}: {warnings:?}");
            for warning in &warnings {
                assert!(
                    !warning.message.contains("inf") && !warning.message.contains("NaN"),
                    "{warning:?}"
                );
            }
        }
    }

    /// Issue #1233: the Quest D8's default file gives 454 g loaded where ThrustCurve.org's record
    /// gives 45.6 g, ten times as heavy, so it flew a 32 m apogee where the record's mass gives
    /// about 369 m, with no word. Flying it now warns twice, naming both loaded masses and its
    /// 4.8% propellant share, below every record's. A loaded mass 4.9% from the record draws no
    /// warning, one 5.1% from it either way does, and a record with no mass gives none.
    #[test]
    fn a_loaded_mass_far_from_its_record_warns_naming_both() {
        let catalog = bundled();
        let d8 = catalog
            .motors
            .iter()
            .find(|motor| motor.manufacturer_abbrev == "Quest" && motor.designation == "D8")
            .expect("the Quest D8");
        assert_eq!(d8.stated.total_mass_g, Some(45.6));
        let curve = d8.default_curve().expect("a bundled file");
        let warnings = d8.mass_warnings(curve);
        assert_eq!(warnings.len(), 2, "{warnings:?}");
        assert!(
            warnings[0].contains(
                "a loaded mass of 454.0 g, +895.6% from ThrustCurve.org's record of 45.6 g"
            ),
            "{warnings:?}"
        );
        assert!(
            warnings[1].contains("a propellant share of 4.8%"),
            "{warnings:?}"
        );
        assert!(
            warnings[1].contains("outside the 11.5% to 75%"),
            "{warnings:?}"
        );
        assert!(d8.flight_warnings(curve).ends_with(&warnings));

        // Either side of the bound, on a motor whose share is inside the span.
        let (base, curve) = catalog
            .motors
            .iter()
            .find_map(|motor| {
                let curve = motor.default_curve()?;
                (motor.mass_warnings(curve).is_empty() && motor.stated.total_mass_g.is_some())
                    .then_some((motor, curve))
            })
            .expect("a motor drawing no mass warning");
        let flown_g = base.total_mass_g.expect("a loaded mass");
        let flown_propellant_g = base.propellant_mass_g.expect("a propellant mass");
        // A record scaled as a whole, its propellant with its loaded mass, so that its burnout
        // mass is the same share from the flown one and only the loaded bound is tried.
        let warning = |record_g: Option<f64>| {
            let mut motor = base.clone();
            motor.stated.total_mass_g = record_g;
            motor.stated.propellant_mass_g = record_g.map(|g| flown_propellant_g * g / flown_g);
            motor.mass_warnings(curve)
        };
        let heavy = warning(Some(flown_g / 1.051));
        assert_eq!(heavy.len(), 1, "5.1% heavy: {heavy:?}");
        assert!(heavy[0].contains("a loaded mass of"), "{heavy:?}");
        assert!(heavy[0].contains("+5.1%"), "{heavy:?}");
        let light = warning(Some(flown_g / 0.949));
        assert_eq!(light.len(), 1, "5.1% light: {light:?}");
        assert!(light[0].contains("a loaded mass of"), "{light:?}");
        assert!(light[0].contains("-5.1%"), "{light:?}");
        assert!(warning(Some(flown_g / 1.049)).is_empty(), "4.9% heavy");
        assert!(warning(Some(flown_g / 0.951)).is_empty(), "4.9% light");
        for record in [None, Some(0.0), Some(f64::INFINITY)] {
            assert!(warning(record).is_empty(), "{record:?}");
        }
        assert_eq!(
            warning(Some(f64::NAN)).len(),
            0,
            "a NaN record is no record"
        );

        // The loaded mass the record's, the burnout mass 5.1% of the record's burnout mass from
        // it either way: warns, naming both burnout masses and the gap; at 4.9%, not (issue
        // #1294). The earlier bound, 5% of the loaded mass, warned of neither 5.1% gap.
        let flown_burnout_g = flown_g - flown_propellant_g;
        let burnout = |gap: f64| {
            // The record whose burnout mass the flown one is `gap` of it from.
            let mut motor = base.clone();
            motor.stated.total_mass_g = Some(flown_g);
            motor.stated.propellant_mass_g = Some(flown_g - flown_burnout_g / (1.0 + gap));
            motor.mass_warnings(curve)
        };
        for (gap, said) in [(0.051, "+5.10%"), (-0.051, "-5.10%")] {
            let warnings = burnout(gap);
            assert_eq!(warnings.len(), 1, "{gap}: {warnings:?}");
            let record_burnout = format!("gives {:.1} g", flown_burnout_g / (1.0 + gap));
            assert!(warnings[0].contains("burnout mass"), "{warnings:?}");
            assert!(
                warnings[0].contains(&record_burnout) && warnings[0].contains(said),
                "{record_burnout} {said}: {warnings:?}"
            );
            // History, not the library: the earlier bound, 5% of the loaded mass, passed it.
            assert!(
                (flown_burnout_g / (1.0 + gap) - flown_burnout_g).abs()
                    < LOADED_MASS_BOUND * flown_g,
                "the earlier bound passed it"
            );
        }
        for gap in [0.049, -0.049] {
            assert!(burnout(gap).is_empty(), "{gap}");
        }
        // A loaded mass 4.9% light with the record's propellant: the whole gap falls on the case,
        // more than 5% of its mass, so the burnout mass warns, though the loaded mass doesn't.
        let mut light_case = base.clone();
        light_case.stated.total_mass_g = Some(flown_g / 0.951);
        light_case.stated.propellant_mass_g = Some(flown_propellant_g);
        let warnings = light_case.mass_warnings(curve);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].contains("burnout mass"), "{warnings:?}");
    }

    /// Issue #1233's physics review: a file other than the default flies the entry's propellant
    /// mass (the default file's), so the propellant warning is held to that mass, not the
    /// file's header. AeroTech I225FJ's other file flies 241.7 g against the record's 264 g.
    #[test]
    fn a_non_default_file_is_warned_of_the_propellant_it_flies() {
        let catalog = bundled();
        let mut checked = 0;
        for motor in &catalog.motors {
            let Some(record_g) = motor.stated.propellant_mass_g.filter(|g| *g > 0.0) else {
                continue;
            };
            let Some(flown_g) = motor.propellant_mass_g else {
                continue;
            };
            for curve in &motor.curves {
                if bundled_curve_text(&curve.file).is_none() {
                    continue;
                }
                let short = flown_g < record_g * (1.0 - PROPELLANT_SHORT_BOUND);
                assert_eq!(
                    motor.propellant_warning(curve).is_some(),
                    short,
                    "{} {}",
                    motor.designation,
                    curve.simfile_id
                );
                checked += 1;
            }
        }
        assert!(checked > 1_000, "{checked}");
        let i225 = catalog
            .motors
            .iter()
            .find(|motor| motor.designation == "I225FJ")
            .expect("the I225FJ");
        let other = i225
            .curves
            .iter()
            .find(|curve| {
                Some(curve.simfile_id.as_str())
                    != i225.default_curve().map(|c| c.simfile_id.as_str())
                    && bundled_curve_text(&curve.file).is_some()
            })
            .expect("a second bundled file");
        let warning = i225.propellant_warning(other).expect("warns");
        assert!(
            warning.contains("the default file's 241.7 g of propellant"),
            "{warning}"
        );
        assert!(warning.contains("record of 264.0 g"), "{warning}");
    }

    /// [`PROPELLANT_SHARE_SPAN`] is the span of the bundled records' shares, propellant over
    /// loaded mass, leaving out only shares above 1, which no motor can have.
    #[test]
    fn the_propellant_share_span_is_the_records() {
        let shares: Vec<f64> = bundled()
            .motors
            .iter()
            .filter_map(|motor| Some(motor.stated.propellant_mass_g? / motor.stated.total_mass_g?))
            .filter(|share| share.is_finite() && *share > 0.0)
            .collect();
        let impossible = shares.iter().filter(|share| **share > 1.0).count();
        assert_eq!(impossible, 1);
        let possible = shares.iter().copied().filter(|share| *share <= 1.0);
        let low = possible.clone().fold(f64::INFINITY, f64::min);
        let high = possible.fold(f64::NEG_INFINITY, f64::max);
        assert_eq!((low, high), PROPELLANT_SHARE_SPAN);
    }

    /// ADR-302: a name never picks one maker's motor over another's. Each motor is found by each
    /// of its names, unless its own maker has another motor whose designation is that name; and
    /// a name several makers use finds each of them (`G80`, `J300`).
    #[test]
    fn a_name_never_picks_one_maker_over_another() {
        let catalog = bundled();
        for motor in &catalog.motors {
            for name in [&motor.designation, &motor.common_name] {
                let shadowed = !same_motor_name(name, &motor.designation)
                    && catalog.motors.iter().any(|other| {
                        other.manufacturer == motor.manufacturer
                            && same_motor_name(&other.designation, name)
                    });
                let found = catalog.find(name).any(|other| std::ptr::eq(other, motor));
                assert_eq!(found, !shadowed, "{} by {name}", motor.motor_id);
            }
        }
        for name in ["G80", "J300"] {
            let makers: std::collections::BTreeSet<&str> = catalog
                .find(name)
                .map(|motor| motor.manufacturer.as_str())
                .collect();
            assert!(makers.len() > 1, "{name}: {makers:?}");
        }
    }

    /// A design file can hold a name of millions of hyphens or spaces. A lookup doesn't
    /// read it again for each motor.
    #[test]
    #[expect(
        clippy::disallowed_types,
        reason = "a test timing the lookup, not a result; the core itself reads no clock"
    )]
    fn a_name_of_millions_of_hyphens_is_looked_up_at_once() {
        let catalog = Catalog::bundled().unwrap();
        let hyphens = "-".repeat(10_000_000);
        let begun = std::time::Instant::now();
        for (name, known) in [
            (format!("{hyphens}H128W"), true),
            (format!("H128{hyphens}7"), false),
        ] {
            assert_eq!(catalog.find(&name).count() == 1, known);
            let design = catalog.find_for_design("AeroTech", &name, None, None);
            assert_eq!(design.len() == 1, known);
            let kept = Catalog::bundled_named([name.as_str()]).unwrap();
            assert_eq!(kept.motors.is_empty(), !known);
        }
        assert!(begun.elapsed().as_secs() < 20, "{:?}", begun.elapsed());
    }

    /// One rule for every lookup ([`same_motor_name`]): case, spaces and hyphens don't count, but
    /// for a space or hyphen between two digits.
    #[test]
    fn a_hyphen_or_a_space_counts_only_between_two_digits() {
        for (typed, name) in [
            ("J-360", "J360"),
            ("k 940", "K940"),
            ("J 7 6 0 T", "J7-6-0T"),
            ("1266j760 19a", "1266J760-19A"),
            ("1266-J760--19A", "1266J760-19A"),
            ("K\u{a0}940", "K940"),
            ("wt 54 1050", "WT-54-1050"),
            ("G12 -5", "G12-5"),
            ("-J360-", "J360"),
            ("", " - "),
        ] {
            assert!(same_motor_name(typed, name), "{typed} {name}");
            assert!(same_motor_name(name, typed), "{name} {typed}");
        }
        for (typed, name) in [
            ("G12-5", "G125"),
            ("G12 5", "G125"),
            ("I59-9", "I599"),
            ("H14 - 8", "H148"),
            ("1266J76019A", "1266J760-19A"),
            ("G12-5", "G12"),
            ("G12", "G125"),
            ("J360", ""),
        ] {
            assert!(!same_motor_name(typed, name), "{typed} {name}");
            assert!(!same_motor_name(name, typed), "{name} {typed}");
        }
        for (name, start, starts) in [
            ("J350W-L", "J350", true),
            ("J350W-L", "j-350 w", true),
            ("J350W-L", "J350W-L", true),
            ("J350W-L", "", true),
            ("J350", "J350W", false),
            ("G125T", "G12-5", false),
            ("SK-54-1400", "SK-54-1", true),
        ] {
            assert_eq!(
                motor_name_starts_with(name, start),
                starts,
                "{name} {start}"
            );
        }
    }

    /// A name's delay is its last part after a hyphen or a space ([`split_delay`]).
    #[test]
    fn a_name_is_split_from_the_delay_typed_after_it() {
        for (name, rest, delay) in [
            ("G12-5", "G12", "5"),
            (" AeroTech G12 -14 ", "AeroTech G12", "14"),
            ("H128W-14A", "H128W", "14"),
            ("J760-19a", "J760", "19"),
            ("A10-3T", "A10", "3"),
            ("a10-3t", "a10", "3"),
            ("1/2A3-4T", "1/2A3", "4"),
            ("D12-0", "D12", "0"),
            ("C6-p", "C6", "p"),
            ("K400S-M", "K400S", "M"),
            ("1266J760-19A", "1266J760", "19"),
        ] {
            assert_eq!(split_delay(name), Some((rest, delay)), "{name}");
        }
        for name in [
            "",
            "G12",
            "G12-",
            "-5",
            " - 5",
            "H125-CT",
            "G80-LW",
            "WT-54-1050",
            "G12-A",
            "G12-5AA",
            "G12-5.5",
            "Z20-INVENTED",
            "G12-\u{0665}",
            "J350W-L-X",
        ] {
            assert_eq!(split_delay(name), None, "{name}");
        }
    }

    /// Each way a listed delay is typed after a motor's name: `14` and an adjustable `14A`, `P` for
    /// a plugged one, `0` or `P` for a listed `0`, which means either.
    fn typed_delays(listed: &Delay) -> Vec<String> {
        match listed {
            Delay::Seconds(seconds) => vec![format!("{seconds}"), format!("{seconds}A")],
            Delay::Plugged => vec!["P".to_owned()],
            Delay::ZeroOrPlugged => vec!["0".to_owned(), "P".to_owned()],
        }
    }

    /// ADR-464: a motor named with a delay it is listed with finds that motor, or finds nothing and
    /// [`Catalog::find_less_delay`] names it. Every motor by its designation and its common name,
    /// alone and after its maker's short name, by hand and for a design file.
    ///
    /// Before it, a hyphen between two digits was dropped, and `G12-5` found the G125T.
    #[test]
    fn a_motor_named_with_its_delay_is_found_or_named() {
        let catalog = bundled();
        let holds = |found: &[&CatalogMotor], motor: &CatalogMotor| {
            found.iter().any(|other| std::ptr::eq(*other, motor))
        };
        let records: serde_json::Value =
            serde_json::from_str(include_str!("../data/thrustcurve/records.json")).unwrap();
        let sold: std::collections::BTreeMap<&str, DelayList> = records["records"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|r| Some((r["motorId"].as_str()?, r["delays"].as_str()?)))
            .map(|(id, delays)| (id, DelayList::parse(delays)))
            .collect();
        let (mut typed, mut others) = (0, BTreeSet::new());
        for motor in &catalog.motors {
            // The delays in the motor's file, and those in ThrustCurve.org's record of it, which
            // often has more.
            let record = sold.get(motor.motor_id.as_str());
            let delays: BTreeSet<String> = motor
                .delays()
                .delays
                .iter()
                .chain(record.iter().flat_map(|record| &record.delays))
                .flat_map(typed_delays)
                .collect();
            let names = BTreeSet::from([&motor.designation, &motor.common_name]);
            for (name, delay) in names
                .iter()
                .flat_map(|n| delays.iter().map(move |d| (n, d)))
            {
                let bare = format!("{name}-{delay}");
                for asked in [
                    bare.clone(),
                    format!("{} {bare}", motor.manufacturer_abbrev),
                ] {
                    typed += 1;
                    let found: Vec<&CatalogMotor> = catalog.find(&asked).collect();
                    if found.is_empty() {
                        let (named, read) = catalog.find_less_delay(&asked).unwrap();
                        assert!(
                            holds(&named, motor),
                            "{asked} doesn't name {}",
                            motor.motor_id
                        );
                        assert_eq!(read, delay.trim_end_matches('A'), "{asked}");
                    } else if !holds(&found, motor) {
                        others.insert(asked);
                    }
                }
                // A design file's motor, by its maker: the one of that very designation or none.
                for other in catalog.find_for_design(&motor.manufacturer, &bare, None, None) {
                    assert!(same_motor_name(&other.designation, &bare), "{bare}");
                }
            }
        }
        assert!(typed > 20_000, "{typed}");
        // Quest lists a B4 with a 4 s delay, and has a motor designated `B4-4`. No other name finds
        // the second, so with its maker the name is its own; without, several makers share it.
        assert_eq!(
            others,
            BTreeSet::from(["B4-4".to_owned(), "Quest B4-4".to_owned()])
        );
        assert_eq!(catalog.find("B4-4").count(), 3);
    }

    /// ADR-464: no catalog name with any delay after it, 0 to 30 s, `P`, `S`, `M` or `L`, is the
    /// name of a motor that isn't of the first name too: `G75-M` is AeroTech's G75M, whose common
    /// name is G75. Dropping the hyphen between two digits made 37 of them another motor's.
    #[test]
    fn no_name_with_a_delay_after_it_is_another_motors() {
        let catalog = bundled();
        let key = |name: &str| name_key(name).collect::<String>();
        let dropped = |name: &str| key(name).replace('-', "");
        let mut motors: std::collections::BTreeMap<String, Vec<&CatalogMotor>> =
            std::collections::BTreeMap::new();
        let mut before = motors.clone();
        for motor in &catalog.motors {
            for name in BTreeSet::from([&motor.designation, &motor.common_name]) {
                motors.entry(key(name)).or_default().push(motor);
                before.entry(dropped(name)).or_default().push(motor);
            }
        }
        let names: BTreeSet<&str> = catalog
            .motors
            .iter()
            .flat_map(|motor| [motor.designation.as_str(), motor.common_name.as_str()])
            .collect();
        let delays = (0..=30)
            .map(|seconds| seconds.to_string())
            .chain(["P", "S", "M", "L"].map(str::to_owned));
        let mut were = BTreeSet::new();
        for delay in delays {
            for name in &names {
                let asked = format!("{name}-{delay}");
                let of_name = |motor: &&CatalogMotor| {
                    motor.designation == *name || motor.common_name == *name
                };
                for motor in motors.get(&key(&asked)).into_iter().flatten() {
                    assert!(of_name(motor), "{asked}: {}", motor.designation);
                }
                if before
                    .get(&dropped(&asked))
                    .is_some_and(|found| !found.iter().all(of_name))
                {
                    were.insert(asked);
                }
            }
        }
        assert_eq!(were.len(), 37, "{were:?}");
        for name in ["G12-5", "H14-8", "I59-9"] {
            assert!(were.contains(name), "{name}");
        }
    }

    /// ADR-464 on the names its issue gave: each found another motor, whose thrust is some ten
    /// times as high, and now finds none and is read as the motor and its delay.
    #[test]
    fn the_names_that_flew_another_motor_name_their_own() {
        let catalog = bundled();
        for (name, was, motors, seconds) in [
            ("AeroTech G12-5", "G125T", &["G12-RCT", "G12ST"][..], "5"),
            ("H14-8", "H148R", &["H14ST"], "8"),
            ("I59-9", "I599N", &["I59WN"], "9"),
            ("AeroTech H55-0", "H550ST", &["H55W"], "0"),
        ] {
            assert!(catalog.find(was).next().is_some(), "{was}");
            assert!(catalog.find(name).next().is_none(), "{name}");
            let (found, delay) = catalog.find_less_delay(name).unwrap();
            let found: Vec<&str> = found.iter().map(|m| m.designation.as_str()).collect();
            assert_eq!((&found[..], delay), (motors, seconds), "{name}");
        }
        // Every motor of the rest of the name, though `J360` alone is the 38 mm motor, which has no
        // such delay; and those listed with the delay first.
        let less = |name: &str| -> Vec<String> {
            let (motors, _) = catalog.find_less_delay(name).unwrap();
            motors.iter().map(|motor| catalog.selector(motor)).collect()
        };
        assert_eq!(less("J360-15A"), ["1016J360-15A", "J360"]);
        assert_eq!(less("Quest A3-2"), ["A3T", "Quest A3"]);
        assert_eq!(
            less("C6-5"),
            ["Estes C6", "SCR-C6", "Klima C6", "Quest C6", "Apogee C6"]
        );
        // Another maker's motor of the rest of the name, listed with that delay, counts too, so
        // the most common A8 isn't flown as Quest's.
        let makers = |name: &str| -> Vec<String> {
            catalog
                .find(name)
                .map(|motor| catalog.selector(motor))
                .collect()
        };
        assert_eq!(makers("A8-3"), ["Quest A8-3", "SCR-A8", "Estes A8"]);
        assert_eq!(makers("B4-4"), ["Quest B4-4", "Estes B4", "Klima B4"]);
        assert_eq!(makers("Quest A8-3"), ["Quest A8-3"]);
        // Cesaroni has an H170 too, listed with no such delay.
        assert_eq!(makers("H170-M"), ["H170M"]);
        let bore = catalog.find_for_bore("A8-3", 18.5);
        let bore: Vec<String> = bore.iter().map(|motor| catalog.selector(motor)).collect();
        assert_eq!(bore, makers("A8-3"));
        // Every match a mount's bore can choose from holds what the name finds.
        for name in ["A8-3", "B4-4", "G80", "J360"] {
            let (all, picked) = catalog.typed(None, name);
            assert!(!picked.is_empty(), "{name}");
            for motor in picked {
                assert!(
                    all.iter().any(|other| std::ptr::eq(*other, motor)),
                    "{name}"
                );
            }
        }
        // A number after a class letter is the motor's own, not a delay.
        assert!(catalog.find("C-6").count() > 1);
        assert!(catalog.find_less_delay("C-6").is_none());
        // A listed 0 is either no delay or a plugged motor.
        for (name, delay, listed) in [
            ("H14ST", "p", true),
            ("H14ST", "0", false),
            ("H55W", "0", true),
            ("H55W", "P", true),
            ("H55W", "5", false),
            ("H128W", "14", true),
            ("H128W", "P", false),
            ("K400S", "M", false),
            ("168H54-10A", "10", true),
            ("168H54-10A", "11", false),
            ("144G65-8A", "08", true),
            ("M2050X-P", "p", true),
        ] {
            let motor = catalog.find(name).next().unwrap();
            assert_eq!(motor.is_listed_with(delay), listed, "{name} {delay}");
        }
        // An unknown name with a delay after it stays unknown.
        assert!(catalog.find_less_delay("Z9000-5").is_none());
        assert!(catalog.find_less_delay("G12ST").is_none());
        // The names the catalog found before, it still finds.
        for (name, designation) in [
            ("J-360", "J360"),
            ("K 940", "1633K940-18A"),
            ("1266J760-19A", "1266J760-19A"),
            ("1266 j760 19a", "1266J760-19A"),
        ] {
            let found: Vec<&str> = catalog
                .find(name)
                .map(|motor| motor.designation.as_str())
                .collect();
            assert_eq!(found, [designation], "{name}");
        }
    }

    /// A design's reader holds only the motors its names find, and finds the same ones there: a
    /// name with a delay after it brings none in ([`Catalog::bundled_named`]).
    #[test]
    fn a_narrowed_catalog_reads_a_delay_as_the_whole_one_does() {
        for name in [
            "G12-5",
            "H14-8",
            "I59-9",
            "J-360",
            "K 940",
            "1266J760-19A",
            "B4-4",
        ] {
            let whole = bundled();
            let named = Catalog::bundled_named([name]).unwrap();
            let same = |a: &CatalogMotor, b: &CatalogMotor| a.motor_id == b.motor_id;
            let matched: Vec<&CatalogMotor> = whole.matching(name, |_| true);
            assert_eq!(named.motors.len(), matched.len(), "{name}");
            assert!(
                named.motors.iter().zip(&matched).all(|(a, b)| same(a, b)),
                "{name}"
            );
        }
    }

    /// A design file's `J360` from Cesaroni is the 38 mm motor of that designation where the
    /// design's case is 38 mm or not given, and is refused (both motors given) where the case is
    /// 54 mm, the size of the motor whose common name is `J360`; a maker's company suffix is
    /// ignored.
    #[test]
    fn a_design_s_case_size_keeps_a_common_name_from_flying_another_motor() {
        let catalog = bundled();
        let found = |maker: &str, diameter_mm: Option<f64>| -> Vec<(String, f64)> {
            catalog
                .find_for_design(maker, "J360", None, diameter_mm)
                .into_iter()
                .map(|motor| (motor.designation.clone(), motor.diameter_mm))
                .collect()
        };
        let small = vec![("J360".to_owned(), 38.0)];
        assert_eq!(found("Cesaroni Technology", None), small);
        assert_eq!(found("Cesaroni Technology", Some(38.4)), small);
        assert_eq!(found("Cesaroni Technology Inc.", Some(38.0)), small);
        assert_eq!(found("Cesaroni", Some(54.0)).len(), 2);
        assert_eq!(
            catalog
                .find_by_maker("Cesaroni Technology Inc.", "J360")
                .count(),
            1
        );
    }

    /// ADR-302 §1's guard for a motor named by hand (issue #1261): `J360` in a 54 mm mount names
    /// both Cesaroni motors, the 38 mm `J360` and the 54 mm `1016J360-15A`, so it is refused as
    /// ambiguous; in a 38 mm mount, or one a little narrower than 38 mm, the `J360` alone. A name
    /// the bore doesn't split stays as [`Catalog::find`] gives it.
    #[test]
    fn a_mount_s_bore_keeps_a_common_name_from_flying_another_motor() {
        let catalog = bundled();
        let found = |name: &str, bore_mm: f64| -> Vec<(String, f64)> {
            let mut found: Vec<(String, f64)> = catalog
                .find_for_bore(name, bore_mm)
                .into_iter()
                .map(|motor| (motor.designation.clone(), motor.diameter_mm))
                .collect();
            found.sort_by(|a, b| a.0.cmp(&b.0));
            found
        };
        let both = vec![("1016J360-15A".to_owned(), 54.0), ("J360".to_owned(), 38.0)];
        let small = vec![("J360".to_owned(), 38.0)];
        // A 54 mm mount tube's bore, 2.17 in, and one drawn at the case's own size.
        assert_eq!(found("J360", 55.1), both);
        assert_eq!(found("J360", 54.0), both);
        assert_eq!(found("Cesaroni J360", 54.0), both);
        // A 38 mm bore, and one a little under (a tight fit the design checks warn of).
        assert_eq!(found("J360", 38.4), small);
        assert_eq!(found("J360", 37.5), small);
        // A 76.2 mm bore fits neither closely: the 54 mm motor is closer by 16 mm, so both.
        assert_eq!(found("J360", 76.2), both);
        // Its own designation names the 54 mm motor alone, whatever the bore.
        assert_eq!(
            found("1016J360-15A", 38.4),
            vec![("1016J360-15A".to_owned(), 54.0)]
        );
        // A name the bore doesn't split: what `find` gives.
        for (name, bore_mm) in [("H128W", 29.0), ("G80", 29.0), ("K1100T", 55.1)] {
            let find: Vec<&str> = catalog.find(name).map(|m| m.designation.as_str()).collect();
            let bore: Vec<&str> = catalog
                .find_for_bore(name, bore_mm)
                .into_iter()
                .map(|m| m.designation.as_str())
                .collect();
            assert_eq!(bore, find, "{name}");
        }
    }

    /// ADR-298 §5: the default is the first ranked file that is bundled. A passing file listed
    /// after a failing one flies; a passing file that isn't bundled is passed over for a failing
    /// one that is, and a motor with no bundled file has no default.
    #[test]
    fn the_default_file_passes_where_a_bundled_one_does() {
        let catalog = bundled();
        let base = catalog
            .motors
            .iter()
            .find(|m| m.curves.first().is_some_and(|c| c.check.passes))
            .unwrap();
        let passing = base.curves[0].clone();
        let mut failing = passing.clone();
        failing.simfile_id = "failing".to_owned();
        failing.check.passes = false;
        let mut not_bundled = passing.clone();
        not_bundled.simfile_id = "not bundled".to_owned();
        not_bundled.file = "curves/not-bundled.eng".to_owned();
        let mut motor = base.clone();
        motor.curves = vec![failing.clone(), passing.clone()];
        assert_eq!(motor.default_curve(), Some(&passing));
        motor.curves = vec![not_bundled.clone(), failing.clone()];
        assert_eq!(motor.default_curve(), Some(&failing));
        assert!(motor.bundled_motor().is_ok());
        motor.curves = vec![not_bundled];
        assert_eq!(motor.default_curve(), None);
        assert!(matches!(
            motor.bundled_motor(),
            Err(MotorError::Inconsistent(message)) if message.contains("no bundled curve")
        ));
    }

    /// The bundled motor holding the file `simfile_id`, and the design curve a `.ork` motor with
    /// `digest` flies from it.
    fn flown_for(simfile_id: &str, digest: Option<&str>) -> DesignCurve<'static> {
        let motor = bundled()
            .motors
            .iter()
            .find(|motor| motor.curves.iter().any(|c| c.simfile_id == simfile_id))
            .unwrap();
        motor.curve_for_digest(digest).unwrap()
    }

    /// A file the digest names flies the catalog entry's case length, not its own header's
    /// (ADR-439), and warns which way the margin errs where the two are 1 mm or more apart
    /// (#2067). The AeroTech L1500T's file gives 665 mm against the entry's 443 mm: the mass flies
    /// 111 mm aft of the file's case's middle, the safe side if the file is right. The H70W's
    /// gives 197 mm against 229 mm, the side that flatters. The default file, and a design with no
    /// digest, fly the entry's own header and draw nothing.
    #[test]
    fn a_file_the_digest_names_flies_the_entrys_length_and_warns_which_way() {
        let l1500t = flown_for(
            "5f4294d20002e900000003d3",
            Some("9bb696787cf85979df9ddd41cc04efc4"),
        );
        assert_eq!(l1500t.source, DesignCurveSource::Digest);
        assert_eq!(l1500t.file_length_mm(), Some(665.0));
        assert_eq!(l1500t.motor.length_mm, 443.0);
        // Its dry case and its propellant are centered half the entry's length from the nozzle.
        let motor = l1500t.motor().unwrap();
        assert!(
            (motor.dry().cg_m - 0.2215).abs() < 1e-12,
            "{}",
            motor.dry().cg_m
        );
        let crate::Propellant::Column(column) = motor.propellant() else {
            unreachable!("an envelope motor's propellant is a column")
        };
        assert!(
            (column.center_m - 0.2215).abs() < 1e-12 && (column.length_m - 0.443).abs() < 1e-12
        );
        let warning = l1500t.length_warning().unwrap();
        for part in [
            "AeroTech L1500T: its curve file 5f4294d20002e900000003d3 gives the case as 665 mm \
             long, and HPR Sim's motor catalog as 443 mm",
            "HPR Sim flies 443 mm, with the case's aft end at the nozzle",
            "If 665 mm is right, the motor's mass sits 111.0 mm farther forward than flown",
            "the stability margin reads low, the safe side",
            "(issue #2067)",
            "Neither length need be the certified one: on 43 motors checked, the catalog's agreed \
             with the certification figure on 27 and ThrustCurve.org's record on 34, and where \
             the certified length is neither, the margin may read high or low (issue #2109)",
        ] {
            assert!(warning.contains(part), "{part:?} in {warning}");
        }
        assert!(l1500t.warnings().contains(&warning));
        let h70w = flown_for(
            "5f4294d20002e90000000391",
            Some("72c90278c40ed4d75073f062394fa61a"),
        );
        let warning = h70w.length_warning().unwrap();
        for part in [
            "gives the case as 197 mm long, and HPR Sim's motor catalog as 229 mm",
            "the motor's mass sits 16.0 mm farther aft than flown",
            "the stability margin reads high, the side that flatters",
        ] {
            assert!(warning.contains(part), "{part:?} in {warning}");
        }
        // The G25W's 152.4 mm entry against its file's 124 mm prints to a tenth.
        let g25w = flown_for(
            "5f4294d20002e9000000045f",
            Some("56e65bd8ee64613f9609e090445931b4"),
        );
        assert!(
            g25w.length_warning()
                .unwrap()
                .contains("124 mm long, and HPR Sim's motor catalog as 152.4 mm")
                && g25w
                    .length_warning()
                    .unwrap()
                    .contains("sits 14.2 mm farther aft"),
            "{:?}",
            g25w.length_warning()
        );
        for no_digest in [
            flown_for("5f4294d20002e900000003d3", None),
            flown_for("5f4294d20002e900000003d3", Some("not a digest")),
        ] {
            assert_ne!(no_digest.source, DesignCurveSource::Digest);
            assert_eq!(no_digest.file_length_mm(), Some(443.0));
            assert_eq!(no_digest.length_warning(), None);
            assert!(no_digest.warnings().iter().all(|w| !w.contains("#2067")));
            assert!(no_digest.warnings().iter().all(|w| !w.contains("#2109")));
        }
    }

    /// Of the digest table's rows, the files whose own case length is 1 mm or more from their
    /// entry's are the ones that warn (#2067): 45, 29 longer than the entry and 16 shorter. Every
    /// other row flies a file whose header gives the entry's length, within 1 mm, and draws
    /// nothing. A difference of exactly 1 mm warns.
    #[test]
    fn the_digest_rows_whose_file_gives_another_length_warn() {
        let table: serde_json::Value =
            serde_json::from_str(include_str!("../data/openrocket-curves.json")).unwrap();
        let rows = table["files"].as_array().unwrap();
        let (mut longer, mut shorter, mut one_mm) = (0, 0, 0);
        for row in rows {
            let flown = flown_for(row["simfile_id"].as_str().unwrap(), row["digest"].as_str());
            assert_eq!(flown.source, DesignCurveSource::Digest, "{row}");
            let apart_mm = flown.file_length_mm().unwrap() - flown.motor.length_mm;
            let warned = flown.length_warning().is_some();
            assert_eq!(warned, apart_mm.abs() >= 1.0 - 1e-9, "{row}");
            assert_eq!(
                warned,
                flown.warnings().iter().any(|w| w.contains("#2067")),
                "{row}"
            );
            if warned && apart_mm > 0.0 {
                longer += 1;
            } else if warned {
                shorter += 1;
            }
            if (apart_mm.abs() - 1.0).abs() < 1e-9 {
                one_mm += 1;
                assert!(warned, "{row}");
            }
        }
        assert_eq!(rows.len(), 1_144);
        assert_eq!((longer, shorter), (29, 16));
        assert!(one_mm > 0, "a row 1 mm apart pins the boundary");
    }
}
