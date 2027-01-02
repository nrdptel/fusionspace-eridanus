//! Fin flutter held to measurement: HPR Sim's flutter readings on published fins and wings whose
//! flutter onset was measured ([ADR-279]; the guide's [Fin flutter][page] page).
//!
//! `validation/fixtures/flutter/measured-onsets.toml` holds the fins, each with its table and
//! page, in its source's own units, its outline, its moduli and the test's air each marked
//! measured, stated, derived or assumed.
//! [`score`] puts each through [`FlutterPanel::of_fins`], the path a design's fins take, and
//! `cargo xtask validate` prints the result in `validation/reports/latest.md`.
//!
//! **Which fins.** A test enters when its report tabulates the onset, in air and at no angle to it
//! above 3° that the report gives, and one shear modulus follows from its text, its tables, a
//! handbook or lamination theory. A fin's size is no reason to leave it out, and neither is its
//! answer. What was read and left out is listed with its reason. Three kinds stay out all the
//! same: a wing that may be one of the points Martin drew his line through, an outline that isn't a
//! trapezoid, and a fin whose root was cut away or freed as the thing under test.
//!
//! **Which onset.** Eq. 18 of Martin's NACA TN 4197 sees the air only through its pressure, so it
//! fixes one flutter dynamic pressure `q_f` for a fin at every height and Mach number
//! ([`FlutterPanel::flutter_dynamic_pressure_pa`]). Its speed over a measured onset is
//! `√(q_f / q)`, with `q` the onset's own dynamic pressure, so of several onsets of one fin the
//! one at the lowest dynamic pressure shows the largest flattering error. That one is scored: in
//! still air of one density it is the lowest onset speed.
//!
//! **The error** is `V_f / V − 1` in that onset's own air: above zero HPR Sim calls a speed safe
//! at which the fin fluttered, the flattering side. Every reading of the shear modulus is scored.
//!
//! **Martin's line.** The figure 3 ratio `D/G_E` ([`FlutterPanel::figure_3_ratio`]) is taken at
//! each onset's own pressure, as Martin takes it, and the least of a fin's is given, the nearest
//! to the safe side. A fin that fluttered below [`FIGURE_3_BAND`] is a flattering error of the
//! reading that decides.
//!
//! **A measured stiffness.** A wing built up from a spar and a skin has no one material. Its
//! effective shear modulus comes from its measured torsional stiffness by TN 4197's eq. 12,
//! `G_E = 6 J G / (c t³)` ([`WingSet`]). A solid fin's or a laminate's is its material's, as
//! [`FlutterPanel`] takes a design's: for a laminate `12 D₆₆ / t³`. On a flat plate, whose `J` is
//! `c t³/3`, eq. 12 would give twice that and a speed √2 times as high, a reading HPR Sim doesn't
//! take.
//!
//! [ADR-279]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0279-the-2026-10-17-review-fin-flutter-held-to-measurement.md
//! [page]: https://hpr.fusionspace.co/physics/flutter.html

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use hpr_atmos::ussa76::SEA_LEVEL_PRESSURE_PA;
use hpr_design::{FinPlanform, FinSet};
use hpr_sim::FlutterPanel;
use hpr_sim::flutter::{FIGURE_3_BAND, HEAT_CAPACITY_RATIO};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::known_issues::NO_HOBBY_FIN_MEASURED;
use crate::report::same_but_for_platform_rounding;
use crate::run::ValidateError;

/// The measured fins, relative to the repository root.
pub const ONSETS: &str = "validation/fixtures/flutter/measured-onsets.toml";
/// What two other calculators make of the same fins, written by
/// `validation/oracles/flutter/calculators.py`.
pub const CALCULATORS: &str = "validation/fixtures/flutter/calculators.json";

/// The speed of sound at sea level in the 1976 standard atmosphere, m/s.
const SEA_LEVEL_SOUND_SPEED_M_S: f64 = 340.294;
/// The gas constant of dry air, J/(kg·K), for a tabulated speed of sound's temperature.
const AIR_GAS_CONSTANT_J_KG_K: f64 = 287.053;
/// Pascals in a pound per square foot and a pound per square inch.
const LB_FT2_PA: f64 = 47.880_259;
const PSI_PA: f64 = 6_894.757_293;
/// Kilograms per cubic meter in a slug per cubic foot.
const SLUG_FT3_KG_M3: f64 = 515.378_818;
/// Meters in a foot.
const FT_M: f64 = 0.3048;
/// Newton meters in a pound foot.
const LB_FT_NM: f64 = 1.355_818;

/// How far a tabulated dynamic pressure may sit from `½ρV²` of its own row before the row is
/// refused. NASA TM 100492 puts its dynamic pressures within 2 lb/ft², 3.3% of the least it tabulates,
/// and TN D-1594 prints density to two digits, 2.8% at 0.0018 slug/ft³. The furthest row taken is
/// 3.6% off, and the two refused are 13% and 19% off.
const ROW_AGREES: f64 = 0.04;

/// The measured fins as `measured-onsets.toml` holds them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Onsets {
    /// The reports read.
    pub source: Vec<SourceRecord>,
    /// Fins with a shear modulus of their material or layup.
    pub fin: Vec<Fin>,
    /// Wings of one outline with a measured torsional stiffness each.
    pub wing_set: Vec<WingSet>,
    /// Wings seen fluttering whose onset no table gives: figure 3's check only.
    pub seen: Vec<Seen>,
    /// Plates that diverged, a static failure eq. 18 has no term for.
    pub diverged: Vec<Diverged>,
    /// What was read and left out, and why.
    pub left_out: Vec<LeftOut>,
}

/// A report the fins come from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRecord {
    /// Its key in this file.
    pub id: String,
    /// The research group that ran the test.
    pub group: String,
    /// Authors, title, report and year.
    pub cite: String,
    /// Where it can be read.
    pub url: String,
    /// On what terms its numbers are used.
    pub license: String,
}

/// How an input is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    /// Measured on the model or in the test, and given in the report.
    Measured,
    /// Given in the report as the model's design or as a constant.
    Stated,
    /// Worked out from what the report gives.
    Derived,
    /// Not in the report: taken from a handbook or a standard.
    Assumed,
}

impl Basis {
    fn words(self) -> &'static str {
        match self {
            Self::Measured => "measured",
            Self::Stated => "stated",
            Self::Derived => "derived",
            Self::Assumed => "assumed",
        }
    }
}

/// A unit of length in a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LengthUnit {
    /// Millimeters.
    Mm,
    /// Inches.
    In,
    /// Feet.
    Ft,
}

impl LengthUnit {
    fn meters(self) -> f64 {
        match self {
            Self::Mm => 1e-3,
            Self::In => 0.0254,
            Self::Ft => FT_M,
        }
    }
}

/// One fin's outline and thickness, in its source's unit.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outline {
    /// The unit of the lengths.
    pub unit: LengthUnit,
    /// Root chord, along the stream.
    pub root: f64,
    /// Tip chord, along the stream.
    pub tip: f64,
    /// Exposed span, square to the root.
    pub span: f64,
    /// Thickness, of a fin of one thickness.
    pub thickness: Option<f64>,
    /// Thickness over the chord, of a wing of one ratio.
    pub thickness_ratio: Option<f64>,
    /// Sweep of the leading edge, degrees. Eq. 18 has no sweep: this sets the second calculator's
    /// centroid, and the modulus of a wing whose stiffness was measured square to the sweep.
    pub le_sweep_deg: f64,
    /// How the outline is known.
    pub basis: Basis,
}

/// A unit of stiffness in a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ModulusUnit {
    /// Gigapascals.
    #[serde(rename = "GPa")]
    Gpa,
    /// Megapascals.
    #[serde(rename = "MPa")]
    Mpa,
    /// 10⁶ pounds per square inch.
    #[serde(rename = "Msi")]
    Msi,
}

impl ModulusUnit {
    fn pascals(self) -> f64 {
        match self {
            Self::Gpa => 1e9,
            Self::Mpa => 1e6,
            Self::Msi => 1e6 * PSI_PA,
        }
    }
}

/// One reading of a fin's shear modulus.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Modulus {
    /// Which modulus this is, in a few words.
    pub reading: String,
    /// The number, in `unit`.
    pub value: f64,
    /// Its unit.
    pub unit: ModulusUnit,
    /// How it is known.
    pub basis: Basis,
    /// Where it is printed or how it follows.
    #[serde(rename = "where")]
    pub place: String,
}

/// The test's air.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Air {
    /// Tabulated with each onset ([`Basis::Measured`]), or taken as standard sea level
    /// ([`Basis::Assumed`]).
    pub basis: Basis,
    /// What the report says of it.
    pub note: String,
}

/// A column of an onset table, in the source's unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Column {
    /// Mach number.
    #[serde(rename = "mach")]
    Mach,
    /// Air density, slug/ft³.
    #[serde(rename = "density_slug_ft3")]
    DensitySlugFt3,
    /// Speed of sound, ft/s.
    #[serde(rename = "sound_speed_ft_s")]
    SoundSpeedFtS,
    /// Airspeed, ft/s.
    #[serde(rename = "speed_ft_s")]
    SpeedFtS,
    /// Airspeed, m/s.
    #[serde(rename = "speed_m_s")]
    SpeedMS,
    /// Dynamic pressure, lb/ft².
    #[serde(rename = "dynamic_pressure_lb_ft2")]
    DynamicPressureLbFt2,
}

/// A fin's measured onsets, as its table prints them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnsetTable {
    /// What each number of a row is.
    pub columns: Vec<Column>,
    /// One row an onset.
    pub rows: Vec<Vec<f64>>,
}

/// A fin of one material or layup whose flutter onset was measured.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fin {
    /// Stable id.
    pub id: String,
    /// The report's key in [`Onsets::source`].
    pub source: String,
    /// Tables and pages.
    #[serde(rename = "where")]
    pub place: String,
    /// What it is, in a few words.
    pub what: String,
    /// Outline and thickness.
    pub planform: Outline,
    /// How its root is held.
    pub mounting: String,
    /// Its material, and its plies where it has them.
    pub material: String,
    /// The readings of its shear modulus, HPR Sim's own first: a solid fin's material, or a
    /// laminate's effective one.
    pub modulus: Vec<Modulus>,
    /// The test's air.
    pub air: Air,
    /// How finely the test stepped up to the onset.
    pub step: String,
    /// The onsets.
    pub onset: OnsetTable,
    /// Rows of the same fin that contradict themselves, with the reason: not scored.
    #[serde(default)]
    pub refused: Vec<RefusedRow>,
    /// What a reader needs beside the numbers.
    pub note: Option<String>,
}

/// An onset row left out because its own numbers disagree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefusedRow {
    /// The row, in the table's columns.
    pub row: Vec<f64>,
    /// Why it is left out.
    pub why: String,
}

/// Wings of one outline, each with its own measured torsional stiffness and onset.
///
/// The stiffness `m` is a torque over the twist it gives at a share `arm` of the span, the root
/// held. For a uniform wing that is `m = JG / (arm · s)`, so `JG = arm · s · m`, and TN 4197's
/// eq. 12 (p. 13) gives the effective shear modulus `G_E = 6 J G / (c t³)`. A tapered wing twists by
/// `∫ 6 m / (G_E c t³) dy` out to the arm, so `G_E = 6 m ∫ dy / (c t³)`, with `t / c` constant and
/// `c` linear. A stiffness measured square to an untapered wing swept by `Λ` acts over a beam
/// `s / cos Λ` long on a chord `c cos Λ`, so it gives
/// `6 · arm · (s / cos Λ) · m / (c cos Λ · t³)`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WingSet {
    /// Stable id, the first part of each wing's.
    pub id: String,
    /// The report's key in [`Onsets::source`].
    pub source: String,
    /// Tables and pages.
    #[serde(rename = "where")]
    pub place: String,
    /// What they are, in a few words.
    pub what: String,
    /// The outline and thickness ratio they share.
    pub planform: Outline,
    /// How the root is held.
    pub mounting: String,
    /// The share of the span at which the stiffness was measured.
    pub stiffness_arm: f64,
    /// The test's air.
    pub air: Air,
    /// How finely the speed is known.
    pub step: String,
    /// The wings that fluttered.
    pub wing: Vec<Wing>,
    /// What a reader needs beside the numbers.
    pub note: Option<String>,
}

/// One rocket-flown wing of a [`WingSet`].
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wing {
    /// The report's model number.
    pub model: u32,
    /// The lowest model number built to the same design: a repeat counts as one fin.
    pub design: u32,
    /// Torsional stiffness in the line of flight, lb·ft/rad.
    pub stiffness_lb_ft: f64,
    /// Torsional stiffness square to the sweep, lb·ft/rad, where it was measured too.
    pub stiffness_normal_lb_ft: Option<f64>,
    /// Onset speed, ft/s.
    pub speed_ft_s: f64,
    /// Onset Mach number as printed; the speed is scored.
    pub mach: f64,
}

/// A wing seen fluttering whose onset is not tabulated: figure 3's check needs only its outline,
/// its stiffness and the air's pressure.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seen {
    /// Stable id.
    pub id: String,
    /// The report's key in [`Onsets::source`].
    pub source: String,
    /// Tables, figures and pages.
    #[serde(rename = "where")]
    pub place: String,
    /// What it is, in a few words.
    pub what: String,
    /// Outline and thickness.
    pub planform: Outline,
    /// The readings of its effective shear modulus.
    pub modulus: Vec<Modulus>,
    /// What was seen of its flutter.
    pub flutter: String,
}

/// A plate that diverged before it could flutter.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Diverged {
    /// Stable id.
    pub id: String,
    /// The report's key in [`Onsets::source`].
    pub source: String,
    /// Tables and pages.
    #[serde(rename = "where")]
    pub place: String,
    /// What it is, in a few words.
    pub what: String,
    /// Outline and thickness.
    pub planform: Outline,
    /// The readings of its shear modulus.
    pub modulus: Vec<Modulus>,
    /// The measured divergence speed, m/s.
    pub speed_m_s: f64,
}

/// A test read and not scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeftOut {
    /// What it is.
    pub what: String,
    /// Why it isn't scored.
    pub why: String,
    /// What HPR Sim's speed over its onset would be, or that there is nothing to work it out from,
    /// so that leaving it out hides nothing.
    pub reads: String,
}

/// Which side of Martin's figure 3 line a fin that fluttered is placed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// Above the band, with the wings that fluttered.
    Flutter,
    /// Inside the band.
    Band,
    /// Below the band, with the wings that didn't: a flattering error, since this one did.
    Safe,
}

impl Side {
    /// The side of [`FIGURE_3_BAND`] a ratio `D/G_E` is on.
    #[must_use]
    pub fn of(figure_3_ratio: f64) -> Self {
        if figure_3_ratio < FIGURE_3_BAND[0] {
            Self::Safe
        } else if figure_3_ratio <= FIGURE_3_BAND[1] {
            Self::Band
        } else {
            Self::Flutter
        }
    }

    fn words(self) -> &'static str {
        match self {
            Self::Flutter => "flutter side",
            Self::Band => "in the band",
            Self::Safe => "**safe side**",
        }
    }
}

/// One onset, in SI.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Onset {
    /// Airspeed, m/s.
    pub speed_m_s: f64,
    /// Mach number.
    pub mach: f64,
    /// Static pressure, Pa.
    pub pressure_pa: f64,
    /// Air temperature, K, from the speed of sound.
    pub temperature_k: f64,
    /// Dynamic pressure, Pa.
    pub dynamic_pressure_pa: f64,
}

impl Onset {
    fn sound_speed_m_s(&self) -> f64 {
        self.speed_m_s / self.mach
    }

    /// The onset at `speed` and `mach` with dynamic pressure `q`: `q = ½ γ p M²` gives the
    /// pressure, whatever the table prints beside it.
    fn from_dynamic_pressure(speed_m_s: f64, mach: f64, dynamic_pressure_pa: f64) -> Self {
        Self {
            speed_m_s,
            mach,
            pressure_pa: 2.0 * dynamic_pressure_pa / (HEAT_CAPACITY_RATIO * mach * mach),
            temperature_k: temperature_k(speed_m_s / mach),
            dynamic_pressure_pa,
        }
    }

    /// The onset at `speed` and `mach` in air at standard sea-level pressure.
    fn at_sea_level(speed_m_s: f64, mach: f64) -> Self {
        Self {
            speed_m_s,
            mach,
            pressure_pa: SEA_LEVEL_PRESSURE_PA,
            temperature_k: temperature_k(speed_m_s / mach),
            dynamic_pressure_pa: 0.5 * HEAT_CAPACITY_RATIO * SEA_LEVEL_PRESSURE_PA * mach * mach,
        }
    }
}

/// `T = a² / (γ R)`.
fn temperature_k(sound_speed_m_s: f64) -> f64 {
    sound_speed_m_s * sound_speed_m_s / (HEAT_CAPACITY_RATIO * AIR_GAS_CONSTANT_J_KG_K)
}

/// One reading of the modulus, scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReadingScore {
    /// Which modulus.
    pub reading: String,
    /// The effective shear modulus, Pa.
    pub shear_modulus_pa: f64,
    /// How it is known.
    pub basis: Basis,
    /// HPR Sim's flutter speed in the onset's own air, m/s.
    pub flutter_speed_m_s: f64,
    /// `V_f / V − 1`: above zero, the flattering side.
    pub relative_error: f64,
    /// The least figure 3 ratio over the fin's onsets, each at its own pressure.
    pub figure_3_ratio: f64,
    /// The side of Martin's line that ratio is on.
    pub side: Side,
}

/// One fin or wing, scored.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinScore {
    /// The fin's id.
    pub id: String,
    /// The design it is a sample of: its own id, but for a repeat of another's.
    pub design: String,
    /// The set of wings it is one of, if it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set: Option<String>,
    /// The report's key.
    pub source: String,
    /// The research group.
    pub group: String,
    /// What it is.
    pub what: String,
    /// Panel aspect ratio.
    pub aspect_ratio: f64,
    /// Taper ratio.
    pub taper_ratio: f64,
    /// Thickness over the root chord.
    pub thickness_ratio: f64,
    /// How the root is held.
    pub mounting: String,
    /// How the air is known.
    pub air: Basis,
    /// How finely the onset is known.
    pub step: String,
    /// The onsets measured, of which the one below is scored.
    pub onsets: usize,
    /// The least and the greatest Mach number among them.
    pub mach_range: [f64; 2],
    /// The onset at the lowest dynamic pressure.
    pub onset: Onset,
    /// Each reading of the modulus, HPR Sim's first.
    pub readings: Vec<ReadingScore>,
    /// Onset rows of the fin's table that contradict themselves, not scored.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<RefusedRow>,
}

/// A wing seen fluttering, on figure 3 alone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeenScore {
    /// The wing's id.
    pub id: String,
    /// The report's key.
    pub source: String,
    /// The research group.
    pub group: String,
    /// What it is.
    pub what: String,
    /// Thickness over the root chord.
    pub thickness_ratio: f64,
    /// What was seen of its flutter.
    pub flutter: String,
    /// Which modulus.
    pub reading: String,
    /// The effective shear modulus, Pa.
    pub shear_modulus_pa: f64,
    /// `D/G_E` at sea-level pressure, as HPR Sim takes it at launch.
    pub figure_3_ratio: f64,
    /// The side of Martin's line.
    pub side: Side,
}

/// A plate that diverged, with eq. 18's speed over its divergence speed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DivergedScore {
    /// The plate's id.
    pub id: String,
    /// The report's key.
    pub source: String,
    /// What it is.
    pub what: String,
    /// The measured divergence speed, m/s.
    pub divergence_speed_m_s: f64,
    /// Which modulus.
    pub reading: String,
    /// The effective shear modulus, Pa.
    pub shear_modulus_pa: f64,
    /// HPR Sim's flutter speed, m/s.
    pub flutter_speed_m_s: f64,
}

/// The worst reading of a tool on the scored fins.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Worst {
    /// The tool, with its release.
    pub tool: String,
    /// `V_f / V − 1`, the largest over the fins and their readings.
    pub relative_error: f64,
    /// The fin.
    pub fin: String,
    /// Which modulus.
    pub reading: String,
    /// Why another tool's differs from HPR Sim's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// HPR Sim's flutter readings on every measured fin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlutterReport {
    /// The reports read.
    pub sources: Vec<SourceRecord>,
    /// The scored fins and wings.
    pub fins: Vec<FinScore>,
    /// The wings on figure 3 alone.
    pub seen: Vec<SeenScore>,
    /// The plates that diverged.
    pub diverged: Vec<DivergedScore>,
    /// What was read and left out.
    pub left_out: Vec<LeftOut>,
    /// HPR Sim's largest flattering-side error, then RocketPy's and Bennett's calculator's on the same
    /// fins.
    pub worst: Vec<Worst>,
}

/// What `calculators.json` holds: two other calculators' answers for each fin and reading.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Calculators {
    /// RocketPy's answers.
    pub rocketpy: RocketpyAnswers,
    /// Bennett's calculator's answers.
    pub bennett: BennettAnswers,
}

/// RocketPy's flutter function, run on each fin.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RocketpyAnswers {
    /// The release that ran.
    pub version: String,
    /// One answer a fin and reading.
    pub fins: Vec<RocketpyFin>,
}

/// One fin's flutter Mach number by RocketPy.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RocketpyFin {
    /// The fin's id.
    pub id: String,
    /// Which modulus.
    pub reading: String,
    /// The effective shear modulus the script worked out, Pa.
    pub shear_modulus_pa: f64,
    /// RocketPy's flutter Mach number at 101,325 Pa.
    pub flutter_mach: f64,
}

/// Bennett's calculator, run on each fin and on its own examples.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BennettAnswers {
    /// The commit that ran.
    pub commit: String,
    /// The measured fins, at sea level in its standard air.
    pub fins: Vec<BennettFin>,
    /// Its own worked examples.
    pub examples: Vec<BennettExample>,
}

/// One fin's flutter speed by Bennett's calculator.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BennettFin {
    /// The fin's id.
    pub id: String,
    /// Which modulus.
    pub reading: String,
    /// The centroid's place behind the quarter chord, over the root chord.
    pub epsilon: f64,
    /// Static pressure, Pa.
    pub pressure_pa: f64,
    /// Speed of sound, m/s; none without a speed.
    pub sound_speed_m_s: Option<f64>,
    /// Flutter speed, m/s. None where `epsilon` is negative, as on a plate turned forward: the
    /// speed is then the root of a negative number, and the program stops.
    pub flutter_speed_m_s: Option<f64>,
}

/// One of Bennett's own examples.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BennettExample {
    /// Its input file.
    pub file: String,
    /// The fin's outline as its vertices give it, `[root, tip, span, sweep, thickness]`, m; none
    /// where they aren't a trapezoid's.
    pub trapezoid_m: Option<[f64; 5]>,
    /// Span squared over area, the area its vertices'.
    pub aspect_ratio: f64,
    /// The shear modulus its run used, doubled where it has tip-to-tip reinforcement, Pa.
    pub shear_modulus_pa: f64,
    /// The centroid's place behind the quarter chord, over the root chord.
    pub epsilon: f64,
    /// Static pressure, Pa.
    pub pressure_pa: f64,
    /// Speed of sound, m/s.
    pub sound_speed_m_s: f64,
    /// Flutter speed, m/s.
    pub flutter_speed_m_s: f64,
}

/// Reads the measured fins.
///
/// # Errors
///
/// [`ValidateError`] if the file can't be read or isn't what [`Onsets`] describes.
pub fn read_onsets(root: &Path) -> Result<Onsets, ValidateError> {
    let path = root.join(ONSETS);
    let text = read(&path)?;
    toml::from_str(&text).map_err(|source| ValidateError::Toml {
        path: path.display().to_string(),
        source: Box::new(source),
    })
}

/// Reads the other calculators' answers.
///
/// # Errors
///
/// [`ValidateError`] if the file can't be read or isn't what [`Calculators`] describes.
pub fn read_calculators(root: &Path) -> Result<Calculators, ValidateError> {
    let path = root.join(CALCULATORS);
    let text = read(&path)?;
    serde_json::from_str(&text).map_err(|source| ValidateError::Json {
        path: path.display().to_string(),
        source: Box::new(source),
    })
}

fn read(path: &Path) -> Result<String, ValidateError> {
    std::fs::read_to_string(path).map_err(|source| ValidateError::Io {
        what: "reading the flutter onsets",
        path: path.display().to_string(),
        source,
    })
}

/// The flutter panel of an outline, by the path a design's fins take
/// ([`FlutterPanel::of_fins`]).
///
/// # Errors
///
/// [`ValidateError::Case`] for an outline with both or neither of a thickness and a ratio, or one
/// HPR Sim refuses.
pub fn panel(id: &str, outline: &Outline) -> Result<FlutterPanel, ValidateError> {
    let refuse = |what: String| ValidateError::Case(format!("{ONSETS}: {id}: {what}"));
    let m = outline.unit.meters();
    let root_chord_m = outline.root * m;
    let thickness_m = match (outline.thickness, outline.thickness_ratio) {
        (Some(thickness), None) => thickness * m,
        (None, Some(ratio)) => ratio * root_chord_m,
        _ => {
            return Err(refuse(
                "give a thickness or a thickness ratio, one".to_owned(),
            ));
        }
    };
    let fins: FinSet = serde_json::from_value(serde_json::json!({
        "count": 1,
        "planform": {"kind": "trapezoidal", "root_chord_m": 1.0, "tip_chord_m": 1.0,
                     "span_m": 1.0, "sweep_m": 0.0},
        "thickness_m": thickness_m,
        "material": {"name": id, "density": {"kind": "bulk", "kg_m3": 1.0}}
    }))
    .map_err(|error| refuse(error.to_string()))?;
    let fins = FinSet {
        planform: FinPlanform::Trapezoidal {
            root_chord_m,
            tip_chord_m: outline.tip * m,
            span_m: outline.span * m,
            sweep_m: outline.span * m * outline.le_sweep_deg.to_radians().tan(),
        },
        ..fins
    };
    FlutterPanel::of_fins(&fins).map_err(|error| refuse(error.to_string()))
}

/// The onsets of a table, in SI, in its order.
fn onsets(id: &str, table: &OnsetTable, air: &Air) -> Result<Vec<Onset>, ValidateError> {
    let refuse = |what: String| ValidateError::Case(format!("{ONSETS}: {id}: {what}"));
    if table.rows.is_empty() {
        return Err(refuse("no onset".to_owned()));
    }
    let mut found = Vec::new();
    for row in &table.rows {
        if row.len() != table.columns.len() {
            return Err(refuse(format!("a row of {} numbers: {row:?}", row.len())));
        }
        let get = |wanted: Column| {
            table
                .columns
                .iter()
                .zip(row)
                .find(|(column, _)| **column == wanted)
                .map(|(_, value)| *value)
        };
        let mach = get(Column::Mach);
        let sound = get(Column::SoundSpeedFtS).map(|a| a * FT_M);
        let speed = get(Column::SpeedMS)
            .or(get(Column::SpeedFtS).map(|v| v * FT_M))
            .or(mach.zip(sound).map(|(mach, a)| mach * a))
            .ok_or_else(|| refuse("neither a speed nor a speed of sound".to_owned()))?;
        found.push(match air.basis {
            Basis::Assumed => Onset::at_sea_level(speed, speed / SEA_LEVEL_SOUND_SPEED_M_S),
            _ => {
                let mach =
                    mach.ok_or_else(|| refuse("measured air without a Mach number".into()))?;
                let from_density = get(Column::DensitySlugFt3)
                    .map(|rho| 0.5 * rho * SLUG_FT3_KG_M3 * speed * speed);
                let tabulated = get(Column::DynamicPressureLbFt2).map(|q| q * LB_FT2_PA);
                if let Some((q, check)) = tabulated.zip(from_density)
                    && (q / check - 1.0).abs() > ROW_AGREES
                {
                    return Err(refuse(format!(
                        "{row:?} contradicts itself: q is {:+.1}% off ρV²/2",
                        100.0 * (q / check - 1.0)
                    )));
                }
                let q = tabulated
                    .or(from_density)
                    .ok_or_else(|| refuse("measured air without a density".to_owned()))?;
                Onset::from_dynamic_pressure(speed, mach, q)
            }
        });
    }
    Ok(found)
}

/// One modulus scored on a panel over its onsets, of which `scored` is the one at the lowest
/// dynamic pressure.
fn reading_score(
    panel: &FlutterPanel,
    reading: &str,
    shear_modulus_pa: f64,
    basis: Basis,
    scored: &Onset,
    every: &[Onset],
) -> Result<ReadingScore, ValidateError> {
    let refuse = |error: hpr_sim::SimError| ValidateError::Case(format!("{ONSETS}: {error}"));
    let flutter_speed_m_s = panel
        .flutter_speed_m_s(
            shear_modulus_pa,
            scored.pressure_pa,
            scored.sound_speed_m_s(),
        )
        .map_err(refuse)?;
    let mut least = f64::INFINITY;
    for onset in every {
        let ratio = panel
            .figure_3_ratio(shear_modulus_pa, onset.pressure_pa)
            .map_err(refuse)?;
        least = least.min(ratio);
    }
    Ok(ReadingScore {
        reading: reading.to_owned(),
        shear_modulus_pa,
        basis,
        flutter_speed_m_s,
        relative_error: flutter_speed_m_s / scored.speed_m_s - 1.0,
        figure_3_ratio: least,
        side: Side::of(least),
    })
}

/// The onset at the lowest dynamic pressure.
fn lowest(every: &[Onset]) -> Option<Onset> {
    every
        .iter()
        .copied()
        .min_by(|a, b| a.dynamic_pressure_pa.total_cmp(&b.dynamic_pressure_pa))
}

/// Refuses inputs that would score without a word and come out wrong: a source or a fin named twice,
/// a fin with no modulus, a column given twice, a wing whose design isn't the first of its kind in
/// its set, air that isn't what `basis` says, and a number no test can give.
fn check(data: &Onsets) -> Result<(), ValidateError> {
    let refuse = |id: &str, what: &str| Err(ValidateError::Case(format!("{ONSETS}: {id}: {what}")));
    let positive = |value: f64| value.is_finite() && value > 0.0;
    let mut sources = BTreeSet::new();
    for source in &data.source {
        if !sources.insert(source.id.as_str()) {
            return refuse(&source.id, "a source named twice");
        }
    }
    let mut names = BTreeSet::new();
    let fins = data.fin.iter().map(|fin| (&fin.id, &fin.modulus));
    let seen = data.seen.iter().map(|wing| (&wing.id, &wing.modulus));
    let diverged = data
        .diverged
        .iter()
        .map(|plate| (&plate.id, &plate.modulus));
    for (id, moduli) in fins.chain(seen).chain(diverged) {
        if !names.insert(id.clone()) {
            return refuse(id, "named twice");
        }
        let readings: BTreeSet<&str> = moduli.iter().map(|m| m.reading.as_str()).collect();
        if moduli.is_empty() || readings.len() != moduli.len() {
            return refuse(id, "no modulus, or two readings of one name");
        }
        if !moduli.iter().all(|modulus| positive(modulus.value)) {
            return refuse(id, "a modulus that isn't positive");
        }
    }
    for fin in &data.fin {
        let speed = |column: &&Column| matches!(column, Column::SpeedMS | Column::SpeedFtS);
        let columns = &fin.onset.columns;
        let twice = (1..columns.len()).any(|at| columns[..at].contains(&columns[at]));
        if twice || columns.iter().filter(speed).count() > 1 {
            return refuse(&fin.id, "a column given twice");
        }
        // A Mach number beside the speed would say something of the air, so the speed stands alone.
        if fin.air.basis == Basis::Assumed && !columns.iter().all(|column| speed(&column)) {
            return refuse(&fin.id, "its air is tabulated, and taken as assumed");
        }
        if !fin
            .onset
            .rows
            .iter()
            .flatten()
            .all(|value| positive(*value))
        {
            return refuse(&fin.id, "an onset that isn't positive");
        }
    }
    for set in &data.wing_set {
        if set.air.basis != Basis::Assumed {
            return refuse(&set.id, "a set of wings is scored at sea level only");
        }
        if !(positive(set.stiffness_arm) && set.stiffness_arm <= 1.0) {
            return refuse(&set.id, "a stiffness measured off the wing");
        }
        for wing in &set.wing {
            let id = format!("{}-{}", set.id, wing.model);
            if !names.insert(id.clone()) {
                return refuse(&id, "named twice");
            }
            // The design's name is its first wing's, which is its own design.
            if !set.wing.iter().any(|other| {
                other.model == wing.design
                    && other.design == wing.design
                    && wing.design <= wing.model
            }) {
                return refuse(&id, "its design is no wing of the set that names itself");
            }
            if !(positive(wing.speed_ft_s) && positive(wing.stiffness_lb_ft)) {
                return refuse(&id, "a speed or a stiffness that isn't positive");
            }
        }
    }
    for plate in &data.diverged {
        if !positive(plate.speed_m_s) {
            return refuse(&plate.id, "a divergence speed that isn't positive");
        }
    }
    Ok(())
}

/// Scores every fin of `data`, with RocketPy's and Bennett's calculator's worst readings on the same
/// fins from `calculators`.
///
/// # Errors
///
/// [`ValidateError`] for a fin whose source isn't listed, whose numbers contradict themselves, or
/// that HPR Sim refuses.
pub fn score(data: &Onsets, calculators: &Calculators) -> Result<FlutterReport, ValidateError> {
    check(data)?;
    let source = |key: &str| {
        data.source
            .iter()
            .find(|source| source.id == key)
            .ok_or_else(|| ValidateError::Case(format!("{ONSETS} lists no source {key}")))
    };
    let mut fins = Vec::new();
    for fin in &data.fin {
        let every = onsets(&fin.id, &fin.onset, &fin.air)?;
        let modulus: Vec<(&str, f64, Basis)> = fin
            .modulus
            .iter()
            .map(|m| (m.reading.as_str(), m.value * m.unit.pascals(), m.basis))
            .collect();
        fins.push(fin_score(
            FinHead {
                id: fin.id.clone(),
                design: fin.id.clone(),
                set: None,
                source: source(&fin.source)?,
                what: &fin.what,
                outline: &fin.planform,
                mounting: &fin.mounting,
                air: fin.air.basis,
                step: &fin.step,
                refused: &fin.refused,
            },
            &modulus,
            &every,
        )?);
    }
    for set in &data.wing_set {
        for wing in &set.wing {
            let speed = wing.speed_ft_s * FT_M;
            fins.push(fin_score(
                FinHead {
                    id: format!("{}-{}", set.id, wing.model),
                    design: format!("{}-{}", set.id, wing.design),
                    set: Some(set.id.clone()),
                    source: source(&set.source)?,
                    what: &set.what,
                    outline: &set.planform,
                    mounting: &set.mounting,
                    air: set.air.basis,
                    step: &set.step,
                    refused: &[],
                },
                &wing_moduli(set, wing)?,
                // On the speed: a printed Mach number is this over a standard day's speed of sound,
                // rounded, and one of them is misprinted.
                &[Onset::at_sea_level(
                    speed,
                    speed / SEA_LEVEL_SOUND_SPEED_M_S,
                )],
            )?);
        }
    }
    let mut seen = Vec::new();
    for wing in &data.seen {
        let panel = panel(&wing.id, &wing.planform)?;
        for modulus in &wing.modulus {
            let shear_modulus_pa = modulus.value * modulus.unit.pascals();
            let figure_3_ratio = panel
                .figure_3_ratio(shear_modulus_pa, SEA_LEVEL_PRESSURE_PA)
                .map_err(|error| ValidateError::Case(format!("{ONSETS}: {}: {error}", wing.id)))?;
            let source = source(&wing.source)?;
            seen.push(SeenScore {
                id: wing.id.clone(),
                source: source.id.clone(),
                group: source.group.clone(),
                what: wing.what.clone(),
                thickness_ratio: panel.thickness_ratio(),
                flutter: wing.flutter.clone(),
                reading: modulus.reading.clone(),
                shear_modulus_pa,
                figure_3_ratio,
                side: Side::of(figure_3_ratio),
            });
        }
    }
    let mut diverged = Vec::new();
    for plate in &data.diverged {
        let panel = panel(&plate.id, &plate.planform)?;
        source(&plate.source)?;
        for modulus in &plate.modulus {
            let shear_modulus_pa = modulus.value * modulus.unit.pascals();
            diverged.push(DivergedScore {
                id: plate.id.clone(),
                source: plate.source.clone(),
                what: plate.what.clone(),
                divergence_speed_m_s: plate.speed_m_s,
                reading: modulus.reading.clone(),
                shear_modulus_pa,
                flutter_speed_m_s: panel
                    .flutter_speed_m_s(
                        shear_modulus_pa,
                        SEA_LEVEL_PRESSURE_PA,
                        SEA_LEVEL_SOUND_SPEED_M_S,
                    )
                    .map_err(|error| {
                        ValidateError::Case(format!("{ONSETS}: {}: {error}", plate.id))
                    })?,
            });
        }
    }
    let worst_of = |tool: String, why: Option<&str>, error: &ToolError<'_>| {
        worst_reading(&fins, error).map(|found| {
            found.map(|(relative_error, fin, reading)| Worst {
                tool,
                relative_error,
                fin: fin.id.clone(),
                reading: reading.reading.clone(),
                why: why.map(str::to_owned),
            })
        })
    };
    let worst = [
        worst_of("HPR Sim".to_owned(), None, &|_, reading| {
            Ok(Some(reading.relative_error))
        })?,
        worst_of(
            format!("RocketPy {}", calculators.rocketpy.version),
            Some("Its constant is half of eq. 18's, so its speed is √2 times HPR Sim's."),
            &|fin, reading| rocketpy_error(calculators, fin, reading).map(Some),
        )?,
        worst_of(
            "Bennett's Fin Flutter Velocity Calculator".to_owned(),
            Some(
                "It takes ε from the outline's centroid, where HPR Sim keeps Martin's 0.25: the same \
                 on a fin symmetric about its mid-chord, lower on a swept one, and no answer at all \
                 on the plates turned 30° forward.",
            ),
            &|fin, reading| bennett_error(calculators, fin, reading),
        )?,
    ]
    .into_iter()
    .flatten()
    .collect();
    Ok(FlutterReport {
        sources: data.source.clone(),
        fins,
        seen,
        diverged,
        left_out: data.left_out.clone(),
        worst,
    })
}

/// What a fin or a wing of a set gives its score besides its modulus and onsets.
struct FinHead<'a> {
    id: String,
    design: String,
    set: Option<String>,
    source: &'a SourceRecord,
    what: &'a str,
    outline: &'a Outline,
    mounting: &'a str,
    air: Basis,
    step: &'a str,
    refused: &'a [RefusedRow],
}

fn fin_score(
    head: FinHead<'_>,
    moduli: &[(&str, f64, Basis)],
    every: &[Onset],
) -> Result<FinScore, ValidateError> {
    let panel = panel(&head.id, head.outline)?;
    let onset = lowest(every)
        .ok_or_else(|| ValidateError::Case(format!("{ONSETS}: {}: no onset", head.id)))?;
    let readings = moduli
        .iter()
        .map(|&(reading, pa, basis)| reading_score(&panel, reading, pa, basis, &onset, every))
        .collect::<Result<Vec<_>, _>>()?;
    let machs = every.iter().map(|onset| onset.mach);
    Ok(FinScore {
        id: head.id,
        design: head.design,
        set: head.set,
        source: head.source.id.clone(),
        group: head.source.group.clone(),
        what: head.what.to_owned(),
        aspect_ratio: panel.aspect_ratio(),
        taper_ratio: panel.taper_ratio(),
        thickness_ratio: panel.thickness_ratio(),
        mounting: head.mounting.to_owned(),
        air: head.air,
        step: head.step.to_owned(),
        onsets: every.len(),
        mach_range: [
            machs.clone().fold(f64::INFINITY, f64::min),
            machs.fold(f64::NEG_INFINITY, f64::max),
        ],
        onset,
        readings,
        refused: head.refused.to_vec(),
    })
}

/// The effective shear moduli of one wing of a set, from its measured stiffness ([`WingSet`]).
fn wing_moduli(
    set: &WingSet,
    wing: &Wing,
) -> Result<Vec<(&'static str, f64, Basis)>, ValidateError> {
    let m = set.planform.unit.meters();
    let ratio = set.planform.thickness_ratio.ok_or_else(|| {
        ValidateError::Case(format!("{ONSETS}: {} gives no thickness ratio", set.id))
    })?;
    let (root, tip) = (set.planform.root * m, set.planform.tip * m);
    let (span, there) = (
        set.planform.span * m,
        root - (root - tip) * set.stiffness_arm,
    );
    // TN 4197 eqs. 11 and 12, p. 13, for a torque at the arm: its twist is 6 M/G_E times the
    // integral of dy/(c t³) from the root to there, with t/c constant and c linear.
    let effective = |stiffness: f64, integral: f64| 6.0 * stiffness * integral / ratio.powi(3);
    let uniform = |span: f64, chord: f64| set.stiffness_arm * span / chord.powi(4);
    let straight = if root == tip {
        uniform(span, root)
    } else {
        span * (there.powi(-3) - root.powi(-3)) / (3.0 * (root - tip))
    };
    let mut found = vec![(
        "stiffness in the line of flight",
        effective(wing.stiffness_lb_ft * LB_FT_NM, straight),
        Basis::Derived,
    )];
    if let Some(normal) = wing.stiffness_normal_lb_ft {
        if root != tip {
            return Err(ValidateError::Case(format!(
                "{ONSETS}: {} is tapered, so it has no one stiffness square to the sweep",
                set.id
            )));
        }
        let cos = set.planform.le_sweep_deg.to_radians().cos();
        // The wing's own beam: longer by 1/cos, on a chord shorter by cos, as thick as it is.
        let turned = uniform(span / cos, root * cos) * cos.powi(3);
        found.push((
            "stiffness square to the sweep",
            effective(normal * LB_FT_NM, turned),
            Basis::Derived,
        ));
    }
    Ok(found)
}

/// A tool's `V_f / V − 1` on one reading of one fin, or none where it gives no speed.
type ToolError<'a> = dyn Fn(&FinScore, &ReadingScore) -> Result<Option<f64>, ValidateError> + 'a;

/// The largest of `error` over the fins' readings, with its fin and reading.
fn worst_reading<'a>(
    fins: &'a [FinScore],
    error: &ToolError<'_>,
) -> Result<Option<(f64, &'a FinScore, &'a ReadingScore)>, ValidateError> {
    let mut worst: Option<(f64, &FinScore, &ReadingScore)> = None;
    for fin in fins {
        for reading in &fin.readings {
            let Some(error) = error(fin, reading)? else {
                continue;
            };
            if worst.is_none_or(|(most, _, _)| error > most) {
                worst = Some((error, fin, reading));
            }
        }
    }
    Ok(worst)
}

/// A flutter Mach number worked out at `pressure_pa`, against a fin's scored onset. Every form of
/// eq. 18 has it go as `1/√p`, which carries it to the onset's own air.
fn carried(flutter_mach: f64, pressure_pa: f64, onset: &Onset) -> f64 {
    flutter_mach * (pressure_pa / onset.pressure_pa).sqrt() / onset.mach - 1.0
}

fn unanswered(tool: &str, fin: &FinScore, reading: &ReadingScore) -> ValidateError {
    ValidateError::Case(format!(
        "{CALCULATORS} holds no answer of {tool} for {}, {}: run \
         validation/oracles/flutter/calculators.py",
        fin.id, reading.reading
    ))
}

fn rocketpy_error(
    calculators: &Calculators,
    fin: &FinScore,
    reading: &ReadingScore,
) -> Result<f64, ValidateError> {
    let answer = calculators
        .rocketpy
        .fins
        .iter()
        .find(|answer| answer.id == fin.id && answer.reading == reading.reading)
        .ok_or_else(|| unanswered("RocketPy", fin, reading))?;
    Ok(carried(
        answer.flutter_mach,
        SEA_LEVEL_PRESSURE_PA,
        &fin.onset,
    ))
}

fn bennett_error(
    calculators: &Calculators,
    fin: &FinScore,
    reading: &ReadingScore,
) -> Result<Option<f64>, ValidateError> {
    let answer = calculators
        .bennett
        .fins
        .iter()
        .find(|answer| answer.id == fin.id && answer.reading == reading.reading)
        .ok_or_else(|| unanswered("Bennett's calculator", fin, reading))?;
    Ok(answer
        .flutter_speed_m_s
        .zip(answer.sound_speed_m_s)
        .map(|(speed, sound)| carried(speed / sound, answer.pressure_pa, &fin.onset)))
}

impl FlutterReport {
    /// HPR Sim's largest error on the flattering side.
    #[must_use]
    pub fn worst(&self) -> Option<&Worst> {
        self.worst.first()
    }

    /// How many distinct designs are scored: a repeat of a design counts once.
    #[must_use]
    pub fn designs(&self) -> usize {
        self.fins
            .iter()
            .map(|fin| fin.design.as_str())
            .collect::<BTreeSet<_>>()
            .len()
    }

    /// The research groups the scored fins come from.
    #[must_use]
    pub fn groups(&self) -> BTreeSet<&str> {
        self.fins.iter().map(|fin| fin.group.as_str()).collect()
    }

    /// The least and greatest of `value` over the scored fins.
    fn range(&self, value: impl Fn(&FinScore) -> [f64; 2]) -> [f64; 2] {
        self.fins
            .iter()
            .map(value)
            .fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], [a, b]| {
                [low.min(a), high.max(b)]
            })
    }

    /// The Mach numbers every onset of the scored fins spans, scored or not.
    #[must_use]
    pub fn mach_range(&self) -> [f64; 2] {
        self.range(|fin| fin.mach_range)
    }

    /// The Mach numbers the scored onsets span: one a fin, at its lowest dynamic pressure.
    #[must_use]
    pub fn scored_mach_range(&self) -> [f64; 2] {
        self.range(|fin| [fin.onset.mach, fin.onset.mach])
    }

    /// The thickness ratios the scored fins span.
    #[must_use]
    pub fn thickness_range(&self) -> [f64; 2] {
        self.range(|fin| [fin.thickness_ratio, fin.thickness_ratio])
    }

    /// Why `committed` isn't this report, if it isn't: words and counts must match exactly, and
    /// numbers to the digits the platforms share, as [`crate::Report::reproduces`] holds them.
    #[must_use]
    pub fn difference(&self, committed: &Self) -> Option<String> {
        match (serde_json::to_value(self), serde_json::to_value(committed)) {
            (Ok(now), Ok(then)) => difference("flutter", &then, &now),
            _ => Some("flutter doesn't serialize".to_owned()),
        }
    }

    /// The report's section of `latest.md`.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        let mut out = String::from("\n## Fin flutter, held to measured onsets\n\n");
        let percent = |fraction: f64| 100.0 * fraction;
        let [mach_low, mach_high] = self.scored_mach_range();
        let [_, mach_top] = self.mach_range();
        let [thin, thick] = self.thickness_range();
        if let Some(worst) = self.worst() {
            let _ = writeln!(
                out,
                "HPR Sim's flutter speed on {} published fins and wings from {} research groups ({}), \
                 {} with repeats of a design, each at the measured onset of the lowest dynamic \
                 pressure. An error above zero is on the flattering side: HPR Sim's speed is higher \
                 than one at which the fin fluttered. The largest is {:+.1}%, on {} ({}). The \
                 scored onsets lie at Mach \
                 {:.2} to {:.2}, on fins {:.2}% to {:.1}% thick over the root chord; the same fins' \
                 other onsets reach Mach {:.2}. None of this \
                 is a bound: another fin may flutter further below HPR Sim's speed.\n",
                self.designs(),
                self.groups().len(),
                self.groups().into_iter().collect::<Vec<_>>().join(", "),
                self.fins.len(),
                percent(worst.relative_error),
                worst.fin,
                worst.reading,
                mach_low,
                mach_high,
                percent(thin),
                percent(thick),
                mach_top,
            );
        }
        let issue = NO_HOBBY_FIN_MEASURED;
        let _ = writeln!(
            out,
            "Open issue: [#{}]({}), {}.\n",
            issue.number,
            issue.url(),
            issue.what()
        );
        let _ = writeln!(
            out,
            "The onset scored is the one at the fin's lowest dynamic pressure, where the \
             flattering error is largest, and HPR Sim's speed is taken in that onset's own air. \
             *D/G_E* is Martin's figure 3 ratio, the least over the fin's onsets: a fin that \
             fluttered belongs above his band, {} to {}, and one placed on the safe side is a \
             flattering error of the reading that decides. That can only happen where the fin's \
             Mach number at the onset times HPR Sim's speed over the onset is above 2, so \
             a fin that fluttered slower tests the line weakly. Air marked *assumed* is standard \
             sea level; thinner air would raise the error. A plate's modulus is its material's, or \
             its laminate's 12 D66/t³. TN 4197's eq. 12 reads a flat plate as twice that, and its \
             speed as √2 times these. The inputs, with their tables and pages, are in \
             `{ONSETS}`.\n",
            FIGURE_3_BAND[0], FIGURE_3_BAND[1]
        );
        let _ = writeln!(
            out,
            "| fin | A | taper | t/c | onsets | onset, m/s | Mach | air | modulus, GPa | HPR Sim, m/s | \
             error | D/G_E | Martin's line |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|"
        );
        for fin in self.fins.iter().filter(|fin| fin.set.is_none()) {
            for reading in &fin.readings {
                let _ = writeln!(
                    out,
                    "| {} | {:.3} | {:.3} | {:.2}% | {} | {:.1} | {:.3} | {}: {:.1} kPa, {:.0} K | \
                     {}, {} ({}) | {:.1} | {:+.1}% | {} | {} |",
                    fin.id,
                    fin.aspect_ratio,
                    fin.taper_ratio,
                    percent(fin.thickness_ratio),
                    fin.onsets,
                    fin.onset.speed_m_s,
                    fin.onset.mach,
                    fin.air.words(),
                    fin.onset.pressure_pa / 1e3,
                    fin.onset.temperature_k,
                    gpa(reading.shear_modulus_pa),
                    reading.reading,
                    reading.basis.words(),
                    reading.flutter_speed_m_s,
                    percent(reading.relative_error),
                    digits(reading.figure_3_ratio),
                    reading.side.words(),
                );
            }
        }
        self.write_wings(&mut out);
        self.write_steps(&mut out);
        self.write_rest(&mut out);
        out
    }

    /// The wings with a measured stiffness, one row each.
    fn write_wings(&self, out: &mut String) {
        let wings: Vec<&FinScore> = self.fins.iter().filter(|fin| fin.set.is_some()).collect();
        if wings.is_empty() {
            return;
        }
        let _ = writeln!(
            out,
            "\n### Wings with a measured stiffness\n\nFlown on rockets, most built up from a spar \
             and a skin, each with its own measured torsional stiffness. It gives the modulus by \
             TN 4197's eqs. 11 and 12, as if the wing were of one material. *Square to the sweep* uses the stiffness \
             the report also measured across the wing. A repeat names its design. The air is \
             assumed at sea-level pressure.\n\n| wing | design | A | t/c | onset, m/s | Mach | \
             modulus, GPa | HPR Sim, m/s | error | square to the sweep: GPa | m/s | error | least \
             D/G_E | Martin's line |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"
        );
        for fin in wings {
            let cells = |reading: Option<&ReadingScore>| {
                reading.map_or_else(
                    || "– | – | –".to_owned(),
                    |reading| {
                        format!(
                            "{} | {:.1} | {:+.1}%",
                            gpa(reading.shear_modulus_pa),
                            reading.flutter_speed_m_s,
                            100.0 * reading.relative_error
                        )
                    },
                )
            };
            let least = fin
                .readings
                .iter()
                .map(|reading| reading.figure_3_ratio)
                .fold(f64::INFINITY, f64::min);
            let _ = writeln!(
                out,
                "| {} | {} | {:.2} | {:.1}% | {:.1} | {:.2} | {} | {} | {} | {} |",
                fin.id,
                if fin.design == fin.id {
                    "its own"
                } else {
                    &fin.design
                },
                fin.aspect_ratio,
                100.0 * fin.thickness_ratio,
                fin.onset.speed_m_s,
                fin.onset.mach,
                cells(fin.readings.first()),
                cells(fin.readings.get(1)),
                digits(least),
                Side::of(least).words(),
            );
        }
    }

    /// How finely each test knew its onset, the fins that share an answer together.
    fn write_steps(&self, out: &mut String) {
        let mut steps: Vec<(&str, Vec<&str>)> = Vec::new();
        for fin in &self.fins {
            let name = fin.set.as_deref().unwrap_or(&fin.id);
            match steps.iter_mut().find(|(step, _)| *step == fin.step) {
                Some((_, names)) if names.contains(&name) => {}
                Some((_, names)) => names.push(name),
                None => steps.push((&fin.step, vec![name])),
            }
        }
        out.push_str(
            "\n### How finely each onset is known\n\nHow each test came up to its onset, and by what \
             step, as its report gives it.\n\n",
        );
        for (step, names) in steps {
            let _ = writeln!(out, "- {}: {step}.", names.join(", "));
        }
    }

    /// Figure 3 alone, the plates that diverged, what was left out, the other tool, the sources.
    fn write_rest(&self, out: &mut String) {
        if !self.seen.is_empty() {
            let _ = writeln!(
                out,
                "\n### Seen fluttering, on Martin's line only\n\nNo table gives the \
                 onset of these rocket-flown wings, or the report doubts that it was flutter, so \
                 their speed isn't scored. Martin's line needs only the wing: the ratio is taken \
                 at sea-level pressure, as HPR Sim takes it at launch.\n\n| wing | t/c | seen | modulus, GPa | D/G_E | Martin's line \
                 |\n|---|---|---|---|---|---|"
            );
            for wing in &self.seen {
                let _ = writeln!(
                    out,
                    "| {}: {} | {:.1}% | {} | {}, {} | {} | {} |",
                    wing.id,
                    wing.what,
                    100.0 * wing.thickness_ratio,
                    wing.flutter,
                    gpa(wing.shear_modulus_pa),
                    wing.reading,
                    digits(wing.figure_3_ratio),
                    wing.side.words()
                );
            }
        }
        if !self.diverged.is_empty() {
            let _ = writeln!(
                out,
                "\n### Plates that diverged\n\nPlies that twist a plate's leading edge up as it \
                 bends, or a plate turned forward into the wind, can make it bend away and stay \
                 there, a static failure that eq. 18 has no term for. These are not flutter \
                 onsets and are not in the largest error above. HPR Sim's flutter speed is over \
                 each plate's divergence speed.\n\n| plate | diverged, \
                 m/s | modulus, GPa | HPR Sim, m/s | over the divergence speed |\n|---|---|---|---|---|"
            );
            for plate in &self.diverged {
                let _ = writeln!(
                    out,
                    "| {}: {} | {:.1} | {}, {} | {:.1} | {:.2} times |",
                    plate.id,
                    plate.what,
                    plate.divergence_speed_m_s,
                    gpa(plate.shear_modulus_pa),
                    plate.reading,
                    plate.flutter_speed_m_s,
                    plate.flutter_speed_m_s / plate.divergence_speed_m_s
                );
            }
        }
        if !self.left_out.is_empty() {
            out.push_str("\n### Read and not scored\n\n");
            for test in &self.left_out {
                let _ = writeln!(out, "- **{}**: {} {}", test.what, test.why, test.reads);
            }
            for fin in &self.fins {
                for row in &fin.refused {
                    let _ = writeln!(out, "- **A row of {}'s table**: {}", fin.id, row.why);
                }
            }
        }
        if let [_, others @ ..] = &self.worst[..]
            && !others.is_empty()
        {
            out.push_str("\n### Other tools on the same fins\n\n");
            for worst in others {
                let _ = writeln!(
                    out,
                    "- **{}**, run on the same fins and moduli: {:+.1}% at most, on {} ({}). {}",
                    worst.tool,
                    100.0 * worst.relative_error,
                    worst.fin,
                    worst.reading,
                    worst.why.as_deref().unwrap_or_default()
                );
            }
        }
        out.push_str("\n### Where the measurements come from\n\n");
        for source in &self.sources {
            let _ = writeln!(
                out,
                "- **{}** ({}): {} <{}>. {}.",
                source.id, source.group, source.cite, source.url, source.license
            );
        }
    }
}

/// A shear modulus in GPa: to two places, or to four where two would print it as nothing.
fn gpa(shear_modulus_pa: f64) -> String {
    let gpa = shear_modulus_pa / 1e9;
    if gpa < 0.01 {
        format!("{gpa:.4}")
    } else {
        format!("{gpa:.2}")
    }
}

/// A figure 3 ratio to three digits, or whole once it is past a hundred.
fn digits(ratio: f64) -> String {
    if ratio >= 100.0 {
        format!("{ratio:.0}")
    } else if ratio >= 10.0 {
        format!("{ratio:.1}")
    } else {
        format!("{ratio:.3}")
    }
}

/// Where two JSON values differ, but for the last digits the platforms round differently.
fn difference(at: &str, then: &Value, now: &Value) -> Option<String> {
    match (then, now) {
        (Value::Number(then), Value::Number(now)) => {
            let same = match (then.as_f64(), now.as_f64()) {
                (Some(then), Some(now)) => same_but_for_platform_rounding(then, now),
                _ => then == now,
            };
            (!same).then(|| format!("{at} is {then} there and {now} in this run"))
        }
        (Value::Array(then), Value::Array(now)) if then.len() == now.len() => then
            .iter()
            .zip(now)
            .enumerate()
            .find_map(|(i, (then, now))| difference(&format!("{at}[{i}]"), then, now)),
        (Value::Object(then), Value::Object(now)) if then.len() == now.len() => {
            then.iter().find_map(|(key, then)| match now.get(key) {
                Some(now) => difference(&format!("{at}.{key}"), then, now),
                None => Some(format!("{at}.{key} is gone from this run")),
            })
        }
        _ => (then != now).then(|| format!("{at} differs")),
    }
}

#[cfg(test)]
mod tests;
