//! The types `--json` prints: one per command's output, and [`ErrorDocument`] for a failure.
//!
//! They belong to this crate, not the libraries', so that the published schemas change only when
//! the command's output does. Each derives [`JsonSchema`]; [`schemas`] generates the documents
//! `cargo xtask cli` writes to `schema/cli/`, and the tests check every output against them.
//!
//! Units are SI and named in the field, except where a motor's catalog states millimeters or
//! grams, as its field names say.
//!
//! Every document also opens with a `tool` object, [`Tool`]: the program that wrote it, its
//! version and its designation, as a drawing's title block names them (ADR-164).

use hpr::hpr_core::tool;
use schemars::JsonSchema;
use serde::Serialize;

/// The program that wrote a document or a file: the title block every `--json` document, every
/// file `hpr` writes and `hpr --version` carry (ADR-164; the product system's `data.md`: "Every
/// export carries the designation and version of the tool that made it").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Tool {
    /// The program: `FusionSpace HPR`.
    pub name: &'static str,
    /// Its version, such as `0.2.3`.
    pub version: &'static str,
    /// Its designation in the FusionSpace product system: `FS-ACHERNAR · SW · TOOL 001`.
    pub designation: &'static str,
}

/// FusionSpace HPR, at this build's version ([`hpr::hpr_core::tool`]).
pub const TOOL: Tool = Tool {
    name: tool::NAME,
    version: tool::VERSION,
    designation: tool::DESIGNATION,
};

/// A document as `--json` prints it: [`TOOL`] first, then the command's own fields.
#[derive(Debug, Serialize)]
pub(crate) struct Stamped<'a, T> {
    /// The program that wrote it.
    pub(crate) tool: Tool,
    /// The command's output.
    #[serde(flatten)]
    pub(crate) document: &'a T,
}

/// `hpr motors list`: the bundled catalog's motors, with the figures their curve files give.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct MotorList {
    /// Where the catalog comes from.
    pub catalog: CatalogInfo,
    /// The motors that pass the filters, in catalog order (by impulse class).
    pub motors: Vec<ListedMotor>,
}

/// Where the bundled catalog comes from.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct CatalogInfo {
    /// The source, such as `ThrustCurve.org data files marked public domain`.
    pub source: String,
    /// The date the curve files were downloaded, `YYYY-MM-DD`.
    pub captured: String,
    /// Which motors were taken, and why.
    pub selection: String,
}

/// One motor in the catalog: size and delays from its curve file's header, impulse, thrust and burn
/// time worked out from its curve, as `hpr motors show` and the simulator work them out.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ListedMotor {
    /// The manufacturer's full designation, such as `1266J760-19A`.
    pub designation: String,
    /// The name that selects this motor alone in `hpr sim --motor` and `hpr motors show`: its
    /// designation, or its maker's short name and its designation where makers share it, such
    /// as `Estes C6` (ADR-302).
    pub selector: String,
    /// The common name, such as `J760`.
    pub common_name: String,
    /// The manufacturer.
    pub manufacturer: String,
    /// The manufacturer's abbreviation, such as `CTI`.
    pub manufacturer_abbrev: String,
    /// The impulse class its designation gives, such as `J`, which certification levels go by
    /// and `--class` takes (issue #1831).
    pub impulse_class: String,
    /// `single_use`, `reload` or `hybrid`.
    pub motor_type: MotorKind,
    /// Casing diameter, mm.
    pub diameter_mm: f64,
    /// Casing length, mm.
    pub length_mm: f64,
    /// Total impulse, N·s, from the curve, or ThrustCurve.org's record's where `curve` is false.
    pub total_impulse_ns: f64,
    /// Average thrust, N, from the curve (total impulse over the burn time), or ThrustCurve.org's
    /// record's where `curve` is false.
    pub average_thrust_n: f64,
    /// Burn time, s, from the curve by NFPA 1125, or ThrustCurve.org's record's where `curve` is
    /// false.
    pub burn_time_s: f64,
    /// The delays as the curve file's header writes them, such as `6,8,10`, `4-6` or `P`
    /// (plugged).
    pub delays: Option<String>,
    /// Whether a curve file of it is bundled, so `hpr sim --motor` flies it. Without one, its
    /// size and figures are ThrustCurve.org's record's, and it can't fly.
    pub curve: bool,
}

/// Whether a motor is used once or reloaded into a reusable case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MotorKind {
    /// A single-use motor.
    SingleUse,
    /// A reload for a reusable case.
    Reload,
    /// A hybrid: listed, but HPR Sim models solid motors only.
    Hybrid,
}

/// `hpr motors search`: motor.fusionspace.co's motors that pass the filters, with their stock and
/// prices.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct MotorSearch {
    /// The credits, shown with every list: motor.fusionspace.co's, as its data license (CC BY
    /// 4.0) asks, with its caution to check stock and price on the vendor's own page; then
    /// ThrustCurve.org's, whose figures the site repeats.
    pub attribution: Vec<String>,
    /// Where the list was read from.
    pub read_from: ReadFrom,
    /// Why an answer it rests on couldn't be saved in the cache, so that a later run offline won't
    /// have it; absent when all were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_saved: Option<String>,
    /// When motor.fusionspace.co built the list, ISO 8601 UTC as the site writes it.
    pub generated_at: String,
    /// The motors that pass the filters, cheapest first: by one motor's price at the cheapest
    /// vendor with it in stock, then by maker and designation. Motors with no such price in U.S.
    /// dollars come last, by maker and designation.
    pub motors: Vec<FoundMotor>,
}

/// `hpr motors fetch`: a motor fetched from ThrustCurve.org into the cache, so `hpr sim` flies it
/// with no network after.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct MotorFetch {
    /// ThrustCurve.org's credit, shown with every fetched motor.
    pub attribution: Vec<String>,
    /// The motor, and the curve file HPR Sim flies it by.
    pub motor: ThrustCurveMotor,
    /// What to check before flying the file: masses too far from ThrustCurve.org's record of the
    /// motor (`hpr_motor::catalog::file_mass_warnings`). They are a light propellant mass, a loaded
    /// or burnout mass off either way, and a propellant share no record has. A file asked for with
    /// `--file` that ThrustCurve.org's refusal kept from being looked for is among them too.
    pub warnings: Vec<InputWarning>,
}

/// `hpr motors update`: the bundled catalog, and the motors and files ThrustCurve.org lists that
/// it lacks, fetched into the cache.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct MotorsUpdate {
    /// ThrustCurve.org's credit, shown with its data.
    pub attribution: Vec<String>,
    /// The catalog compiled into HPR Sim.
    pub bundle: BundledCatalog,
    /// What ThrustCurve.org lists, compared with the bundle; `null` offline with no update in the
    /// cache.
    pub checked: Option<CatalogCheck>,
}

/// The catalog compiled into HPR Sim: ThrustCurve.org's solid motors as of one snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct BundledCatalog {
    /// The snapshot's date, `YYYY-MM-DD`.
    pub captured: String,
    /// Every motor listed.
    pub motors: usize,
    /// The motors with a file that reads, which fly.
    pub motors_flying: usize,
    /// The data files indexed.
    pub files: usize,
    /// The snapshot's files left out, each listed in the index with its reason.
    pub left_out: usize,
    /// The files whose total impulse, average thrust and burn time are each within 1% of their
    /// motor's ThrustCurve.org record.
    pub files_passing: usize,
    /// The motors with at least one such file.
    pub motors_passing: usize,
    /// The bytes of data compiled in: the index and every curve file it reads.
    pub size_bytes: usize,
}

/// ThrustCurve.org's catalog, compared with the bundle.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct CatalogCheck {
    /// Where its answers were read from: the first stale copy among them, when there is one, else
    /// its search, fetched now or from the cache.
    pub read_from: ReadFrom,
    /// Why an answer it rests on couldn't be saved in the cache, so that a later run offline won't
    /// have it; absent when all were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_saved: Option<String>,
    /// The solid motors (single-use and reload) it lists.
    pub listed: usize,
    /// The motors whose files were downloaded: the bundle lacks the motor, holds another number of
    /// its files than its record lists, or its record was updated on or after the bundle's date.
    pub looked_at: usize,
    /// The motors with a file, or the motor itself, newer than the bundle, in ThrustCurve.org's
    /// order.
    pub newer: Vec<NewerMotor>,
    /// The ThrustCurve.org ids of the bundle's motors it no longer lists. They stay in the bundle.
    pub unlisted: Vec<String>,
}

/// A motor ThrustCurve.org lists with something the bundle lacks.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct NewerMotor {
    /// The manufacturer, as ThrustCurve.org abbreviates it, such as `AeroTech`.
    pub manufacturer: String,
    /// The designation, as ThrustCurve.org spells it.
    pub designation: String,
    /// The common name, when ThrustCurve.org gives one.
    pub common_name: Option<String>,
    /// ThrustCurve.org's id of the motor.
    pub motor_id: String,
    /// Whether the bundle lacks the motor itself, not only some of its files.
    pub new_motor: bool,
    /// For a motor the bundle lacks, the `hpr motors fetch` command that reads it from the cache;
    /// `null` when no file of it makes a motor HPR Sim flies, or the name needs quoting.
    pub command: Option<String>,
    /// For a motor the bundle lacks, the `hpr sim` command that flies it from the cache, `DESIGN`
    /// standing for a design file. Given only when `command` reads the motor by its designation
    /// alone and the bundled catalog finds no motor by that name (`hpr sim --motor` looks there
    /// first, and for a name it finds there never reads the cache); else `null`.
    pub sim: Option<String>,
    /// Its RASP and RockSim files the bundle lacks.
    pub files: Vec<NewerFile>,
}

/// A data file the bundle lacks.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct NewerFile {
    /// ThrustCurve.org's id of the file.
    pub file_id: String,
    /// The file's format: `eng` or `rse`.
    pub format: FileFormat,
    /// Who measured the curve, as ThrustCurve.org says: `cert`, `mfr` or `user`; `null` when it
    /// doesn't say.
    pub measured_by: Option<String>,
    /// The file's license, as ThrustCurve.org says; `null` when its contributor named none.
    pub license: Option<String>,
    /// For a newer file of a bundled motor, the `hpr motors fetch` command that reads it from the
    /// cache (`hpr sim --motor` flies the bundle's file); `null` for a motor the bundle lacks, or
    /// when the file makes no motor HPR Sim flies.
    pub command: Option<String>,
}

/// A motor found on ThrustCurve.org by name, and the curve file HPR Sim flies it by: the first RASP
/// file that reads, ranked by who measured it (a certification test, the manufacturer, a user),
/// else the first RockSim file the same way.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ThrustCurveMotor {
    /// The manufacturer, as ThrustCurve.org names it, such as `AeroTech`.
    pub manufacturer: String,
    /// The designation, as ThrustCurve.org spells it, such as `F27R/L`.
    pub designation: String,
    /// The common name, such as `F27`, when ThrustCurve.org gives one.
    pub common_name: Option<String>,
    /// ThrustCurve.org's id of the motor.
    pub motor_id: String,
    /// ThrustCurve.org's id of the curve file flown.
    pub file_id: String,
    /// The file's format: `eng` or `rse`.
    pub format: FileFormat,
    /// Who measured the curve, as ThrustCurve.org says: `cert` (a certification test), `mfr`
    /// (the manufacturer) or `user`; `null` when it doesn't say.
    pub measured_by: Option<String>,
    /// The file's license, as ThrustCurve.org says: `PD` (public domain), `free` or `other`;
    /// `null` when its contributor named none.
    pub license: Option<String>,
    /// The file's page on ThrustCurve.org, when it gives one.
    pub page: Option<String>,
    /// Where the answers that gave it were read from: the first stale copy among them, when there
    /// is one, else the file, fetched now or from the cache.
    pub read_from: ReadFrom,
    /// Why an answer it rests on couldn't be saved in the cache, so that a later run offline won't
    /// have it; absent when all were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_saved: Option<String>,
}

/// One motor that passed `hpr motors search`'s filters, as motor.fusionspace.co lists it. The
/// figures are ThrustCurve.org's published ones, which the site repeats.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct FoundMotor {
    /// The manufacturer, as the site names it, such as `Cesaroni Technology`.
    pub manufacturer: String,
    /// The designation, as ThrustCurve.org spells it, such as `3683L851-P`.
    pub designation: String,
    /// The designation without its propellant code, such as `L851`.
    pub common_name: Option<String>,
    /// The impulse class, such as `L`.
    pub impulse_class: String,
    /// `single_use`, `reload` or `hybrid`, when the site says.
    pub motor_type: Option<MotorKind>,
    /// Diameter, mm.
    pub diameter_mm: f64,
    /// Total impulse, N·s, as stated.
    pub total_impulse_ns: Option<f64>,
    /// Average thrust, N, as stated.
    pub average_thrust_n: Option<f64>,
    /// Burn time, s, as stated.
    pub burn_time_s: Option<f64>,
    /// The propellant's trade name, such as `White Lightning`.
    pub propellant: Option<String>,
    /// The delays it comes with, s, comma-separated, or `P` for plugged.
    pub delays: Option<String>,
    /// In stock at one vendor or more.
    pub in_stock: bool,
    /// How many vendors have it in stock.
    pub in_stock_vendor_count: u32,
    /// The vendor with it in stock at the lowest price of one motor; null when out of stock.
    pub cheapest_in_stock: Option<FoundOffer>,
}

/// A vendor's offer of a motor in stock, as motor.fusionspace.co lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FoundOffer {
    /// The vendor's name.
    pub vendor: String,
    /// The product page, where stock and price are the vendor's to say.
    pub url: String,
    /// The price of one motor, in hundredths of the currency (cents), when the page shows one.
    pub unit_price_cents: Option<u64>,
    /// The price of the pack, in hundredths of the currency, when the page shows one.
    pub price_cents: Option<u64>,
    /// How many motors the pack holds.
    pub pack_size: u32,
    /// The currency, such as `USD`.
    pub currency: String,
}

/// `hpr motors show`: each motor's figures, worked out from its thrust curve.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct MotorShow {
    /// What kind of result this is: copied from a curve file, or computed from it.
    pub kind: crate::trust::Kind,
    /// The trust note the text form ends with: where the figures come from, what they were
    /// checked against, and what to go by instead (decision record ADR-213).
    pub trust: String,
    /// The motors found: every catalog match for a name, or every motor in a file.
    pub motors: Vec<MotorFigures>,
    /// What the reader accepted with a caveat, in file order.
    pub warnings: Vec<Warning>,
}

/// One motor's figures, worked out by HPR Sim from its thrust curve.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct MotorFigures {
    /// The motor's name: the catalog's designation, or the file's.
    pub name: String,
    /// The manufacturer, as the catalog or the file writes it.
    pub manufacturer: String,
    /// Where the motor and its curve come from.
    pub source: MotorSource,
    /// Casing diameter, m.
    pub diameter_m: f64,
    /// Casing length, m.
    pub length_m: f64,
    /// Propellant mass, kg.
    pub propellant_mass_kg: f64,
    /// Loaded motor mass, kg.
    pub loaded_mass_kg: f64,
    /// Total impulse, N·s: the thrust curve's area, joining its points with straight lines.
    pub total_impulse_ns: f64,
    /// The impulse class, such as `J`: for a catalog motor the one its designation gives, which
    /// certification levels go by (issue #1831); for a motor from a file the one its total
    /// impulse falls in.
    pub impulse_class: String,
    /// The impulse class the total impulse falls in, which differs from `impulse_class` on 20 of
    /// the catalog's motors with a curve file (issue #1831).
    pub curve_impulse_class: String,
    /// Average thrust, N: total impulse over the burn time.
    pub average_thrust_n: f64,
    /// Peak thrust, N: the curve's largest point.
    pub peak_thrust_n: f64,
    /// Burn time, s, by NFPA 1125: from when thrust first reaches 5% of its peak to when it last
    /// falls to it.
    pub burn_time_s: f64,
    /// When the NFPA 1125 burn starts, s.
    pub burn_start_s: f64,
    /// When the NFPA 1125 burn ends, s.
    pub burn_end_s: f64,
    /// The curve's last time, s.
    pub curve_end_s: f64,
    /// The ejection delays offered.
    pub delays: Vec<Delay>,
}

/// Where a motor comes from.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MotorSource {
    /// The bundled catalog, with a curve file from ThrustCurve.org.
    Catalog {
        /// The flown curve's format: `eng` or `rse`.
        format: FileFormat,
        /// Every curve file the catalog lists for the motor, in the order its default is taken
        /// (decision record ADR-298): a file whose check passes first, then RASP before RockSim,
        /// each by who measured it.
        files: Vec<CatalogFile>,
    },
    /// A motor file named on the command line.
    File {
        /// The path as given.
        path: String,
        /// The file's format: `eng` or `rse`.
        format: FileFormat,
    },
}

/// One of a catalog motor's curve files, with its check against the motor's stated figures.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct CatalogFile {
    /// ThrustCurve.org's id for the file.
    pub simfile_id: String,
    /// The file's ThrustCurve.org page.
    pub page_url: String,
    /// The file's format: `eng` or `rse`.
    pub format: FileFormat,
    /// Who measured the curve.
    pub measured_by: MeasuredBy,
    /// The data license its uploader chose, as ThrustCurve.org records it.
    pub license: FileLicense,
    /// Whether this is the file the motor flies: the first bundled file in this order.
    pub flown: bool,
    /// The file's check: its figures against the stated ones, each held to 1%.
    pub check: FileCheck,
}

/// Who measured a curve, as ThrustCurve.org records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MeasuredBy {
    /// A certification body's test.
    CertificationTest,
    /// The manufacturer.
    Manufacturer,
    /// A ThrustCurve.org user.
    User,
}

/// A curve file's data license, as ThrustCurve.org records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileLicense {
    /// Public domain.
    PublicDomain,
    /// "Free usage": by ThrustCurve.org's definition, terms such as GPL or Creative Commons.
    FreeUsage,
    /// Other, restricted terms.
    Restricted,
    /// No license recorded.
    NotStated,
}

/// A curve file's check (decision records ADR-005 and ADR-298): its total impulse over the whole
/// curve, its NFPA 1125 burn time and its average thrust (that impulse over that burn time),
/// each against the figure ThrustCurve.org's record of the motor states. A figure passes when
/// `|file - stated|` is at most 1% of `stated`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct FileCheck {
    /// Whether all three pass.
    pub passes: bool,
    /// Total impulse, N·s.
    pub total_impulse_ns: CheckedPair,
    /// Average thrust, N.
    pub average_thrust_n: CheckedPair,
    /// Burn time, s.
    pub burn_time_s: CheckedPair,
}

/// One figure of a curve file's check, in the unit its key names.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct CheckedPair {
    /// The file's figure, worked out from its curve as the simulator flies it.
    pub file: f64,
    /// ThrustCurve.org's stated figure.
    pub stated: f64,
}

/// A motor file format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileFormat {
    /// RASP `.eng`.
    Eng,
    /// RockSim `.rse`.
    Rse,
}

/// One ejection delay setting.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Delay {
    /// The ejection charge fires this many seconds after the burn ends, where the thrust falls to
    /// 5% of its peak, and no sooner than burnout.
    Seconds(f64),
    /// No ejection charge: the forward closure is plugged.
    Plugged,
    /// A `0`: the RASP format means a charge at burnout, but most files mean plugged.
    ZeroOrPlugged,
}

/// Something a reader accepted with a caveat.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Warning {
    /// The motor it is about, when it is about one.
    pub motor: Option<String>,
    /// The 1-based line in the file, when it is about one.
    pub line: Option<usize>,
    /// How serious it is.
    pub kind: WarningKind,
    /// What was found, and how it was read.
    pub message: String,
}

/// How serious a warning is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WarningKind {
    /// A whole motor had an error and was left out.
    Skipped,
    /// A value was left out.
    Dropped,
    /// Something unusual was read as it stands.
    Unusual,
}

/// `hpr sim`: what was flown, from where, and how the flight went.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimFlight {
    /// The design and the configuration flown.
    pub design: SimDesign,
    /// What kind of result this is: every figure in it is simulated, none measured.
    pub kind: crate::trust::Kind,
    /// The trust note the text form ends with: what the figures are, what HPR Sim's apogee
    /// was checked against, with the committed report's numbers, and what to rely on instead
    /// (decision record ADR-211).
    pub trust: String,
    /// The motors flown.
    pub motors: Vec<SimMotor>,
    /// The recovery devices flown, in the file's order: a `.ork`'s parachutes and streamers as
    /// OpenRocket flies them (decision record ADR-153). Empty when none is flown; the notes say
    /// why.
    pub recovery: Vec<SimDevice>,
    /// The launch site, rail and wind.
    pub launch: Launch,
    /// The flight's metrics.
    pub summary: Summary,
    /// The flight's events, in order.
    pub events: Vec<SimEvent>,
    /// The recording files written, in the order given.
    pub exports: Vec<Export>,
    /// The `--plot` figure written, if one was: an SVG of the altitude, speed and acceleration
    /// against time, the events marked.
    pub plot: Option<String>,
    /// The figure's data, written beside it with `--plot`: a CSV of the values it draws.
    pub plot_data: Option<PlotData>,
    /// What the flight leaves out of the design, such as its parachutes, and what to make of the
    /// numbers it leaves out.
    pub notes: Vec<String>,
    /// What the design's or the motor file's reader accepted with a caveat, and what the design's
    /// checks found unusual but buildable.
    pub warnings: Vec<InputWarning>,
    /// Where the flight went past what HPR Sim's numbers have been checked for (the operating
    /// envelope, decision record ADR-179): empty for a flight inside it all.
    pub flags: Vec<SimFlag>,
    /// The known errors in HPR Sim's drag the flight meets, each by its issue number (decision
    /// record ADR-180): empty for a flight that meets none.
    pub issues: Vec<SimIssue>,
    /// The same flight with every recovery charge held, which the `delay` line reads: a charge
    /// that fires before apogee cuts the coast short, so the coast, and the delay that would fire
    /// at apogee, come from this flight (Loft lesson L94). `None` where it reaches no apogee, no
    /// motor burns out before it, or it can't be flown.
    pub held: Option<SimHeld>,
    /// What the airframe's own drag, which the descent leaves out, could do to the landing: given
    /// where a stretch of the descent has little enough drag area open for it to matter (a steady
    /// descent 1.1 times as long or more), the descent was braked soon after apogee, and the
    /// flight ended on the ground as the stack or, after a powered separation, the sustainer.
    /// `None` otherwise.
    pub airframe_drag: Option<SimAirframeDrag>,
    /// The apogee's 50% and 90% ranges over scattered flights of this one, each with how many
    /// logged flights such a range held (decision record ADR-387). `None` when the scattered
    /// flights weren't flown or couldn't be ranked; `apogee_spread_not_given` then says why.
    pub apogee_spread: Option<SimApogeeSpread>,
    /// Why the apogee has no ranges: the flight reached no apogee, `--no-spread` was given, the
    /// apogee itself is not a prediction, a motor lit after it, the scattered flights couldn't be
    /// set up or ranked, or too many of them have no apogee a range can rank to bound both
    /// ranges. `None` when `apogee_spread` gives both ranges.
    pub apogee_spread_not_given: Option<String>,
    /// The stages the file sets to come away at or after apogee, which the flight leaves on: the
    /// descent, the landing and the drift are one stack's under every device that opens. Apart, a
    /// part can land faster than the landing speed given, and another can drift farther. Empty for
    /// a flight with none.
    pub separations_left_out: Vec<String>,
}

/// The spread of the apogee over scattered flights of the flight `hpr sim` flew: the same flight
/// again, each time with six inputs drawn about their values, as for a rocket known only by its
/// design file and its motor's published curve. A run on these spreads, of this size, was counted
/// against each of 60 logged flights (`validation/reports/apogee-ranges.md`, decision record
/// ADR-386), and `hpr mc --runs 1000` with the same six standard deviations flies the same
/// flights. The spread comes from the inputs' scatter alone, not from the model's error.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimApogeeSpread {
    /// The scattered flights flown or tried.
    pub runs: u64,
    /// The random seed.
    pub seed: u64,
    /// Of the flights tried, the ones that gave no apogee: they failed, or flew and never reached
    /// one. Each is counted beyond both ends of a range, so each end of a range is as far out as
    /// those flights could have put it.
    pub without_apogee: u64,
    /// Of the flights tried, the ones that reached an apogee unstable under power, so that it is
    /// not a prediction. Each is counted beyond both ends of a range too.
    pub unstable: u64,
    /// Of the other flights that reached an apogee, the ones that lit a motor after it, so that it
    /// is their first peak and not their top. Each is counted beyond both ends of a range too.
    pub motor_lit_after_apogee: u64,
    /// One standard deviation of each input scattered, in the units of `hpr mc`'s options.
    pub dispersion: McDispersion,
    /// The median of the apogees the ranges rank, m above the site, the flights of the three
    /// counts above left out; `None` when none is left.
    pub median_m: Option<f64>,
    /// The 50% range, then the 90% range; empty when too many flights are counted beyond both
    /// ends to bound both.
    pub ranges: Vec<SimApogeeRange>,
    /// The known issues the ranges and the counts beside them meet, each beside the ranges it
    /// bears on; empty when no range is given.
    pub issues: Vec<SimRangesIssue>,
}

/// A known issue the apogee's ranges, or the counts of logged flights beside them, meet: 1814
/// for counts that treat the logged flights as independent, 1815 for the burn time's spread
/// taken at the low end of its range, 1878 for the mass's spread from the first reading of its
/// source.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimRangesIssue {
    /// The issue's number on GitHub.
    pub issue: u32,
    /// What it means for the ranges, starting `issue #<number>: `.
    pub message: String,
    /// The issue's page.
    pub url: String,
}

/// One range of the apogee over the scattered flights, with the count of logged flights such a
/// range held.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct SimApogeeRange {
    /// The range's level: 0.5 for the range from the flights' 25% point to their 75% point, 0.9
    /// for the one from their 5% point to their 95% point, a flight without an apogee counted
    /// below the low point and above the high one. The level is the least share of the scattered
    /// flights inside, not the share of real flights: `logs_held` of `logs` is that.
    pub level: f64,
    /// The range's low edge, m above the site.
    pub low_m: f64,
    /// The range's high edge, m above the site.
    pub high_m: f64,
    /// Of `logs` logged flights, each flown as such a run, how many had their logged apogee
    /// inside the run's range at this level.
    pub logs_held: usize,
    /// The logged flights the count is over.
    pub logs: usize,
}

/// The airframe's own drag under the recovery devices, which the descent leaves out, so the fall
/// reads fast and the landing's drift short: how much it could be, and the same flight's landing
/// with it added. Knacke's steady descent adds the load's drag to the canopy's (*Parachute
/// Recovery Systems Design Manual*, NWC TP 6575, 1991, §4.5.1).
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimAirframeDrag {
    /// The airframe's side area, m²: its length times its largest body diameter, fins and pods
    /// left out.
    pub side_area_m2: f64,
    /// The drag area taken for the airframe hanging level under a canopy, m²: 1.2 times its side
    /// area, a long cylinder's drag across the air below its critical Reynolds number (Jorgensen,
    /// NASA TR R-474, 1977, p. 15). It is a high end for the body, not a bound: an airframe that
    /// trails nose down adds a small part of it, and fins across the air add more.
    pub drag_area_m2: f64,
    /// The device whose opening began the stretch of the descent with the least drag area open,
    /// by name.
    pub under: String,
    /// The drag area open in that stretch, m²: its open devices' areas added.
    pub open_drag_area_m2: f64,
    /// How many times as long that stretch's steady descent takes with the airframe's drag area
    /// added: `√(1 + drag_area_m2 / open_drag_area_m2)`.
    pub descent_time_ratio: f64,
    /// Where the same flight lands with the airframe's drag area added from its first opening
    /// on, or from its apogee where that opening came on the way up. `None` if that flight
    /// failed or didn't reach the ground.
    pub landing: Option<Landing>,
}

/// The flight with every recovery charge held: its apogee and coast, and where a delay fires.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimHeld {
    /// Its apogee, s after launch.
    pub apogee_s: f64,
    /// The coast: from the last burnout before that apogee to the apogee, s. Burnout is the thrust
    /// curve's last point.
    pub coast_s: f64,
    /// The ejection delay that would fire a charge at apogee, s, for the motor whose burn ends last
    /// before it: from where that motor's thrust falls to 5% of its peak. A certified delay's clock
    /// starts there (NFPA 1125, §7.8.4), a little before burnout. In a cluster of unlike motors
    /// that can be another motor than `coast_s`'s.
    pub optimum_delay_s: f64,
    /// For a single motor lit at launch with a delay in seconds: how far that delay may run long
    /// or short, and how fast the rocket climbs or falls at either end. `None` otherwise.
    pub delay_band: Option<SimDelayBand>,
}

/// NFPA 1125's tolerance for a motor's ejection delay in the firings that certify its type (§8.1.7
/// and §8.2.7): its label, give or take 1.5 s or 20 %, whichever is greater, but not more than 3 s.
/// It bounds no single motor, nor a delay drilled to a time no label gives. Some flown delays leave it, most of those early: 9 of 69 logged field flights, and
/// 12 of 40 certified motors re-fired by Tripoli Motor Testing, 11 of them early.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimDelayBand {
    /// The motor's set delay, s after the end of its burn (as `optimum_delay_s` counts it).
    pub delay_s: f64,
    /// How far the delay may fire either side of it, s.
    pub tolerance_s: f64,
    /// When a delay that short fires, s after launch: no sooner than burnout.
    pub shortest_s: f64,
    /// When a delay that long fires, s after launch.
    pub longest_s: f64,
    /// Until when the flight with the charges held is the flight a charge firing then meets, s
    /// after launch: the first opening of the stack's devices not on a motor's charge (on the
    /// apogee, a height, the launch or a split), and no later than
    /// [`BRAKED_WITHIN_S`](crate::sim::BRAKED_WITHIN_S) after its apogee, past which its fall, tail
    /// first with nothing open, is no prediction.
    pub speeds_until_s: f64,
    /// The device whose opening ends `speeds_until_s`, by name; `None` where the second after the
    /// held apogee does.
    pub until_opens: Option<String>,
    /// The rocket's vertical speed when a delay that short fires, m/s, up positive. `None` past
    /// `speeds_until_s`.
    pub shortest_vertical_speed_m_s: Option<f64>,
    /// The same, for a delay that long.
    pub longest_vertical_speed_m_s: Option<f64>,
    /// The rocket's airspeed when a delay that short fires, m/s: the speed its parachute opens at.
    /// A flight that leans moves sideways at its apogee, so this can be far over the vertical
    /// speed. `None` past `speeds_until_s`.
    pub shortest_airspeed_m_s: Option<f64>,
    /// The same, for a delay that long.
    pub longest_airspeed_m_s: Option<f64>,
}

/// `hpr mc`: a design flown many times, each flight's inputs scattered at random about the
/// nominal flight's, and how far its apogee and landing spread.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct McRun {
    /// The design and the configuration flown.
    pub design: SimDesign,
    /// What kind of result this is: every figure in it is simulated, none measured.
    pub kind: crate::trust::Kind,
    /// The trust note the text form ends with: what the figures are, what HPR Sim's apogee
    /// was checked against, with the committed report's numbers, and what to rely on instead
    /// (decision record ADR-211).
    pub trust: String,
    /// The motors flown.
    pub motors: Vec<SimMotor>,
    /// The nominal launch site, rail and wind, which the flights scatter about.
    pub launch: Launch,
    /// One standard deviation of each scattered input, as given; zero leaves it at its nominal
    /// value.
    pub dispersion: McDispersion,
    /// The options given above zero that this run knows change no flight, each also warned of in
    /// `warnings`: `--delay-sd` when no recovery device or separation fires on a motor's timed
    /// ejection delay, `--wind-sd` and `--wind-from-sd` when the nominal wind is calm at every
    /// height, `--deployment-lag-sd` when no recovery device deploys, and `--fin-angle-sd` when the
    /// airframe has no flat fins. An option that changes nothing in another case isn't listed.
    /// `dispersion` still gives them as given; the text's `scattered` line leaves them out.
    pub idle_options: Vec<String>,
    /// The run's seed: the same seed, design and options fly the same flights, bit for bit, on
    /// one platform and build.
    pub seed: u64,
    /// The flights tried.
    pub runs: u64,
    /// The flights that ran without an error: `runs` less `failed.count`. One that never left the
    /// rail is among them (`never_left_the_rail`).
    pub flown: usize,
    /// The flights that failed, counted, with why. Each spread counts them as tried with no
    /// value.
    pub failed: McFailed,
    /// The flights that ran without an error and never left the rail, which have no apogee and no
    /// landing. Each spread counts them as tried with no value too.
    pub never_left_the_rail: McNeverLeftTheRail,
    /// The nominal flight's figures: the flight `hpr sim` flies with the same options.
    pub nominal: McNominal,
    /// The apogee's spread, m above the site.
    pub apogee_m: McSpread,
    /// The spread of the landing's distance from the pad, m. Each flight's parachutes keep the
    /// design's one drag coefficient at every speed, which can read every drift short
    /// ([#741](https://github.com/nrdptel/fusionspace-eridanus/issues/741)).
    pub landing_distance_m: McSpread,
    /// The spread of the opening shock, m/s²: each flight's top specific force under its
    /// recovery devices, the opening load over the mass, the part that keeps the nose counting
    /// after a separation with nothing left to burn. A flight that opened none on the stack or
    /// on that part has no value, nor has one where an ejection parted the stack, or that part,
    /// before either flew under a device.
    pub opening_shock_m_s2: McSpread,
    /// The spread of the top airspeed at which each flight opened a recovery device on its stack,
    /// or on the part that keeps the nose, m/s.
    pub deployment_airspeed_m_s: McSpread,
    /// The spread of the low end of the static margin on the pad, calibers: read it before
    /// `pad_margin_cal`, which reads high on a rocket with one fin set behind another (#730).
    /// `null` for any other rocket.
    pub pad_margin_low_end_cal: Option<McSpread>,
    /// The spread of the static margin on the pad, every motor loaded, calibers (#1249): the
    /// scattered center of gravity and mass move it. A flight that failed, or whose margin is
    /// undefined there, has no value.
    pub pad_margin_cal: McSpread,
    /// The spread of the low end of the static margin as each flight left the rail, calibers, as
    /// `pad_margin_low_end_cal`.
    pub rail_exit_margin_low_end_cal: Option<McSpread>,
    /// The spread of the static margin as each flight left the rail, calibers.
    pub rail_exit_margin_cal: McSpread,
    /// The spread of the low end of each flight's least static margin, calibers, as
    /// `pad_margin_low_end_cal`.
    pub min_margin_low_end_cal: Option<McSpread>,
    /// The spread of each flight's least static margin from the rail exit to apogee or the first
    /// deployment, calibers.
    pub min_margin_cal: McSpread,
    /// The spread of the low end of each flight's least flight margin, calibers, as
    /// `pad_margin_low_end_cal`.
    pub min_flight_margin_low_end_cal: Option<McSpread>,
    /// The spread of each flight's least flight margin over the same span, calibers: the margin
    /// at the flight's own Mach number, where `min_margin_cal`'s is at Mach 0. The text gives it
    /// where it, or its low end, prints lower.
    pub min_flight_margin_cal: McSpread,
    /// Where the flights landed, as ellipses.
    pub landing: McLanding,
    /// The operating envelope's flags the flights raise, each with how many raised it.
    pub flags: Vec<McFlag>,
    /// The flags no flight that flew raised, each with its upper bound: a run of 100 that
    /// raises none still allows up to 2.95%, and a failed flight may have raised any of them.
    pub unraised_flags: Vec<McFlag>,
    /// How many flights are unstable under power with the margin read at its low end, on a rocket with
    /// one fin set behind another (#730): `flags` reads the margin itself, which reads high there. A
    /// low end that can't be given counts, as does a flight `flags` counts as unstable. `null` for
    /// any other rocket.
    pub unstable_at_low_end: Option<McFlag>,
    /// The known errors in HPR Sim's drag, stability or flight path that the nominal flight
    /// meets.
    pub issues: Vec<SimIssue>,
    /// The known errors the nominal flight or any scattered flight meets, each with how many
    /// scattered flights meet it: `issues`' first, in its order, then those only scattered flights
    /// meet, by the first that does. Issue 1264 can be here twice, once for a streamer past its
    /// drag's fit and once for a motor's curve flown as measured, each counted on its own.
    pub issue_counts: Vec<McIssueCount>,
    /// The `--export` file of every flight's draw and outcome, if one was written.
    pub export: Option<Export>,
    /// What the flights leave out of the design, and what to make of their numbers.
    pub notes: Vec<String>,
    /// Problems with the inputs that the flights went ahead despite.
    pub warnings: Vec<InputWarning>,
}

/// One standard deviation of each input `hpr mc` scatters, in the units of its option.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, JsonSchema)]
pub struct McDispersion {
    /// Each stage's mass without motors, as a fraction of it (0.02 is 2%).
    pub mass_sd_fraction: f64,
    /// Each stage's center of mass along the axis, m.
    pub cg_sd_m: f64,
    /// The rocket's zero-lift drag coefficient, as a fraction of it.
    pub drag_sd_fraction: f64,
    /// Each motor's total impulse, as a fraction of it, its propellant mass with it.
    pub impulse_sd_fraction: f64,
    /// Each motor's burn time, as a fraction of it, at the same impulse.
    pub burn_time_sd_fraction: f64,
    /// Each motor's ejection delay, s.
    pub delay_sd_s: f64,
    /// The wind's speed at every height, as a fraction of it.
    pub wind_sd_fraction: f64,
    /// The wind's direction, degrees, about the nominal one.
    pub wind_from_sd_deg: f64,
    /// The rail's angle above the horizon, degrees.
    pub inclination_sd_deg: f64,
    /// The rail's heading, degrees.
    pub heading_sd_deg: f64,
    /// Each recovery device's lag after its trigger, s.
    pub deployment_lag_sd_s: f64,
    /// Each stage's center of mass off the axis, along each of two directions across it, m.
    pub cg_lateral_sd_m: f64,
    /// Each motor's thrust off the axis, in each of two directions across it, degrees.
    pub thrust_tilt_sd_deg: f64,
    /// Each motor's thrust line at the nozzle, along each of two directions across the axis, m.
    pub thrust_offset_sd_m: f64,
    /// Each fin's angle to the airframe about its set's cant, degrees.
    pub fin_angle_sd_deg: f64,
}

impl McDispersion {
    /// Each option as the command line names it, with its value, in the order of the fields.
    pub(crate) fn options(&self) -> [(&'static str, f64); 15] {
        [
            ("--mass-sd", self.mass_sd_fraction),
            ("--cg-sd", self.cg_sd_m),
            ("--drag-sd", self.drag_sd_fraction),
            ("--impulse-sd", self.impulse_sd_fraction),
            ("--burn-time-sd", self.burn_time_sd_fraction),
            ("--delay-sd", self.delay_sd_s),
            ("--wind-sd", self.wind_sd_fraction),
            ("--wind-from-sd", self.wind_from_sd_deg),
            ("--inclination-sd", self.inclination_sd_deg),
            ("--heading-sd", self.heading_sd_deg),
            ("--deployment-lag-sd", self.deployment_lag_sd_s),
            ("--cg-lateral-sd", self.cg_lateral_sd_m),
            ("--thrust-tilt-sd", self.thrust_tilt_sd_deg),
            ("--thrust-offset-sd", self.thrust_offset_sd_m),
            ("--fin-angle-sd", self.fin_angle_sd_deg),
        ]
    }
}

/// The flights of a run that failed.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct McFailed {
    /// How many failed.
    pub count: usize,
    /// The most of all the flights the same scatter could give that may fail, at 95% confidence:
    /// the one-sided Clopper–Pearson upper bound on `count` of the flights tried
    /// (`hpr_analysis::statistics::Share`). With none failed of 100, 2.95%: none failing in a
    /// run doesn't make a failure impossible.
    pub up_to: f64,
    /// Why, one entry for each cause, in the order each first happened. Flights whose errors
    /// differ only in a value they state, such as the mass each drew, are of one cause.
    pub reasons: Vec<McFailure>,
}

/// The flights of a run that never left the rail: their motors burned out before lifting them off
/// the pad, or off the rail.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct McNeverLeftTheRail {
    /// How many never left it.
    pub flights: usize,
    /// How many of the run's flights failed: any of them may have been another.
    pub failed: usize,
    /// The most of all the flights the same scatter could give that may never leave it, at 95%
    /// confidence: the one-sided Clopper–Pearson upper bound on `flights` and `failed` together of
    /// the flights tried.
    pub up_to: f64,
    /// Whether the nominal flight never left it.
    pub nominal: bool,
}

/// A reason flights of a run failed.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct McFailure {
    /// Where: making the flight's inputs from its draw, or flying them.
    pub at: McFailedAt,
    /// The first such flight's error. The others' may state other values.
    pub reason: String,
    /// How many flights failed so.
    pub count: usize,
    /// The most of all the flights the same scatter could give that may fail so, at 95%
    /// confidence: the one-sided Clopper–Pearson upper bound on `count` of the flights tried.
    pub up_to: f64,
    /// The first such flight's index, from 0: its row in the `--export` file.
    pub first_index: u64,
}

/// Where a flight of a run failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum McFailedAt {
    /// Making its inputs: its draw left one impossible, such as a motor with no impulse.
    Inputs,
    /// Flying them: the flight refused them, such as a negative mass, or stopped with an error.
    Flight,
}

/// The nominal flight's figures, beside the spreads.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct McNominal {
    /// Its apogee, m above the site, if it has one.
    pub apogee_m: Option<f64>,
    /// Its landing's distance from the pad, m, if it landed.
    pub landing_distance_m: Option<f64>,
    /// Its landing, m east of the pad.
    pub landing_east_m: Option<f64>,
    /// Its landing, m north of the pad.
    pub landing_north_m: Option<f64>,
    /// Its opening shock, m/s², if its stack flew under a recovery device or, after a separation
    /// with nothing left to burn, the part that keeps the nose did before an ejection parted the
    /// stack or that part.
    pub opening_shock_m_s2: Option<f64>,
    /// The top airspeed at which it opened a recovery device on its stack, or on the part that
    /// keeps the nose, m/s.
    pub deployment_airspeed_m_s: Option<f64>,
    /// The low end of its static margin on the pad, calibers, for a rocket with one fin set behind
    /// another (#730).
    pub pad_margin_low_end_cal: Option<f64>,
    /// Its static margin on the pad, every motor loaded, calibers (#1249).
    pub pad_margin_cal: Option<f64>,
    /// The low end of its static margin as it left the rail, calibers, as
    /// `pad_margin_low_end_cal`.
    pub rail_exit_margin_low_end_cal: Option<f64>,
    /// Its static margin as it left the rail, calibers.
    pub rail_exit_margin_cal: Option<f64>,
    /// The low end of its least static margin, calibers, as `pad_margin_low_end_cal`.
    pub min_margin_low_end_cal: Option<f64>,
    /// Its least static margin from the rail exit to apogee or the first deployment, calibers.
    pub min_margin_cal: Option<f64>,
    /// The low end of its least flight margin, calibers, as `pad_margin_low_end_cal`.
    pub min_flight_margin_low_end_cal: Option<f64>,
    /// Its least flight margin over the same span, calibers: the margin at the flight's own Mach
    /// number.
    pub min_flight_margin_cal: Option<f64>,
}

/// How a figure spreads over a run's flights. A failed flight, or one without the figure, counts
/// as tried with no value; a statistic is `null` when too few flights have one.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct McSpread {
    /// The flights tried.
    pub attempted: usize,
    /// The flights with a value.
    pub count: usize,
    /// The most of all the flights the same scatter could give that may have no value, at 95%
    /// confidence: the one-sided Clopper–Pearson upper bound on `attempted − count` of
    /// `attempted`; 1 with none tried.
    pub missing_up_to: f64,
    /// The mean.
    pub mean: Option<f64>,
    /// The sample standard deviation (`n − 1`), `null` with fewer than two values.
    pub standard_deviation: Option<f64>,
    /// The smallest value.
    pub min: Option<f64>,
    /// The 5th percentile.
    pub p05: Option<f64>,
    /// The median.
    pub p50: Option<f64>,
    /// The 95th percentile.
    pub p95: Option<f64>,
    /// The largest value.
    pub max: Option<f64>,
    /// The 5th percentile of every flight tried, each flight with no value placed below the
    /// smallest: the lowest the 5th percentile can be, whatever the missing flights would have
    /// given. `null` when every flight tried has a value, as it is then `p05`.
    pub p05_counting_missing: Option<McCountedQuantile>,
    /// The 95th percentile of every flight tried, each flight with no value placed above the
    /// largest: the highest it can be. `null` when every flight tried has a value.
    pub p95_counting_missing: Option<McCountedQuantile>,
    /// Wilks's one-sided 95/95 upper tolerance bound: with 95% confidence, at least 95% of all
    /// the flights the same scatter could give lie at or below it
    /// (`hpr_analysis::statistics::Distribution::upper_95_95`). The second largest of 100
    /// flights, each flight with no value placed above the largest; `null` with fewer than 59
    /// flights tried. `p95`, the table's 95% row, is a sample percentile, which lies below the
    /// true one more often than not.
    pub upper_95_95: Option<McCountedQuantile>,
    /// Wilks's one-sided 95/95 lower tolerance bound, `upper_95_95`'s mirror: with 95%
    /// confidence, at least 95% of all the flights the same scatter could give lie at or above it
    /// (`hpr_analysis::statistics::Distribution::lower_95_95`). The second smallest of 100
    /// flights, each flight with no value placed below the smallest; `null` with fewer than 59
    /// flights tried. The one to read for a stability margin.
    pub lower_95_95: Option<McCountedQuantile>,
}

/// A percentile that counts the flights with no value as past one end
/// (`hpr_analysis::statistics::Distribution::quantile_counting_missing`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum McCountedQuantile {
    /// The percentile, `{"value": 1134.0}`.
    Value(f64),
    /// `"unbounded"`: so many flights have no value that the percentile's interpolation puts
    /// weight on one of them, and the flights with a value can't bound it.
    Unbounded,
}

/// Where a run's flights landed: the part that keeps the nose, the flight itself until a split
/// with nothing left to burn, and the sustainer after a powered separation.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct McLanding {
    /// Whether a flight can land in more than one piece: the stack flown has a separation, under
    /// power or with nothing left to burn, whether or not a flight reaches it. The landings are
    /// each flight's part that keeps the nose, as `landing_distance_m` is: the sustainer after a
    /// powered separation, the forward part after a separation with nothing left to burn. The
    /// other parts' landings are left out.
    pub separates: bool,
    /// The flights that landed.
    pub count: usize,
    /// The flights that fell from apogee on the airframe alone, with no recovery device open to
    /// the ground or for more than 1 s. Their landings are not a prediction, so with any of them
    /// neither are the landing distance's spread and bounds, the center and the ellipses. A tumble
    /// HPR Sim adds to a part with no device of the file's isn't counted as one open.
    pub unbraked: usize,
    /// The most of all the flights the same scatter could give that may not land, a failed
    /// flight among them, at 95% confidence: the one-sided Clopper–Pearson upper bound on the
    /// flights tried less `count`.
    pub not_landed_up_to: f64,
    /// The landings' mean, m east of the pad; `null` with none.
    pub center_east_m: Option<f64>,
    /// The landings' mean, m north of the pad; `null` with none.
    pub center_north_m: Option<f64>,
    /// The 50% and 95% ellipses of the scatter, then the 95% ellipse for the next flight; the
    /// scatter's need two landings, the next flight's three.
    pub ellipses: Vec<McEllipse>,
}

/// An ellipse on the ground about a run's landings.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct McEllipse {
    /// Which kind it is.
    pub kind: EllipseKind,
    /// Its level: the share of a normal scatter it holds, or for the next flight the chance it
    /// lands inside, were the landings normal.
    pub level: f64,
    /// Its center, m east of the pad.
    pub center_east_m: f64,
    /// Its center, m north of the pad.
    pub center_north_m: f64,
    /// Half its long axis, m.
    pub semi_major_m: f64,
    /// Half its short axis, m.
    pub semi_minor_m: f64,
    /// Its long axis's heading, degrees clockwise from true north, in `[0, 180)`.
    pub major_heading_deg: f64,
    /// The share of the flights tried that landed inside it, a failed flight counted outside.
    pub inside: f64,
    /// The share of all the flights the same scatter could give that land inside it is at least
    /// this, with about 95% confidence: the one-sided Clopper–Pearson lower bound on the flights
    /// that land inside the ellipse of the others, a failed flight counted outside. The ellipse is
    /// fitted to these same landings, so the count in `inside` runs high with few of them, and
    /// this one leaves each landing out of the ellipse it is judged by.
    pub inside_at_least: f64,
    /// For a `scatter` ellipse, the chance the next flight lands inside it, were the landings
    /// normal, given how many landed (`hpr_analysis::ellipse::prediction_level`, issue #1253):
    /// less than its level, much less with few landings. `null` for the next flight's ellipse,
    /// whose level is that chance, and with fewer than 3 landings, which can't size it.
    pub next_flight_share: Option<f64>,
}

/// What an ellipse about a run's landings holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EllipseKind {
    /// A share of the landings, were they a normal scatter with the run's mean and covariance.
    Scatter,
    /// Where the next flight lands with the ellipse's chance, allowing for the run's spread being
    /// only an estimate, were the landings normal. It can hold less of landings along an arc, or
    /// from a wind cut off at calm.
    NextFlight,
}

/// An envelope flag and the flights of a run that raise it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct McFlag {
    /// Which flag.
    pub flag: FlagKind,
    /// How many flights that flew to the ground raise it.
    pub flights: usize,
    /// How many flights failed: each may have raised it before it failed, so the run supports
    /// anything from `flights` to `flights + failed`.
    pub failed: usize,
    /// The share of all the flights the same scatter could give that raise it is at most this,
    /// with 95% confidence: the one-sided Clopper–Pearson upper bound on `flights + failed` of
    /// the flights tried. With none of 100 it is 2.95%, not zero.
    pub up_to: f64,
}

/// A known error in HPR Sim, and the flights of a run that meet it.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct McIssueCount {
    /// The error, with the figures of the nominal flight, or where that doesn't meet it, of flight
    /// `first_flight`.
    pub warning: SimIssue,
    /// Whether the nominal flight meets it.
    pub nominal: bool,
    /// How many scattered flights that flew to the ground meet it.
    pub flights: usize,
    /// How many scattered flights failed, or flew but couldn't be asked for their issues: each may
    /// have met it, so the run supports anything from `flights` to `flights + failed`.
    pub failed: usize,
    /// The share of all the flights the same scatter could give that meet it is at most this,
    /// with 95% confidence: the one-sided Clopper–Pearson upper bound on `flights + failed` of
    /// the flights tried.
    pub up_to: f64,
    /// The index of the first scattered flight that meets it, its row in the `--export` file;
    /// `null` where none does.
    pub first_flight: Option<u64>,
}

/// The sidecar `hpr mc --export` writes beside its CSV, `runs.meta.json` for `runs.csv`: the
/// program that wrote it, the run it holds, the bundled catalog's as-of date and how far to trust
/// the figures (the product system's `data.md`, ADR-174, ADR-214).
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct McExportMeta {
    /// The CSV, by its file name.
    pub file: String,
    /// The design flown, by its file name.
    pub design: String,
    /// The configuration flown, as `hpr mc` names it, such as `[C6-5]`.
    pub configuration: String,
    /// The run's seed.
    pub seed: u64,
    /// The flights tried: the CSV's rows after its header.
    pub runs: u64,
    /// One standard deviation of each scattered input.
    pub dispersion: McDispersion,
    /// The bundled motor catalog's as-of date, `YYYY-MM-DD`: the day its curve files were
    /// downloaded. A build fixes it; whether a motor flown came from the catalog is `hpr mc
    /// --json`'s `motors[].source`.
    pub catalog_as_of: String,
    /// What kind of figures the CSV holds: `simulated`.
    pub kind: crate::trust::Kind,
    /// The trust note `hpr mc` ends with: the spread is its inputs', not the model's error.
    pub trust: String,
}

/// A flag the flight raises, with the peak that raised it.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimFlag {
    /// Which flag.
    pub flag: FlagKind,
    /// For `unstable_under_power` on a rocket with one fin set behind another, the low end of the
    /// margin in `peak`, which reads high there (#730): read it first. `null` for any other flag or
    /// rocket.
    pub low_end: Option<LeastLowEnd>,
    /// The peak that raised it: the top Mach number, for `high_angle_of_attack` the largest
    /// angle of attack that counts, rad, for `unstable_under_power` the least margin while a
    /// motor burns, calibers (the static one when it is below zero, else the one at the flight's
    /// own Mach number, as `message` says), or for `unstable_without_margin` the largest
    /// pitch-moment slope C_mα where the margin is undefined while a motor burns, per radian.
    pub peak: Peak,
    /// What the flag means for this flight, in a sentence.
    pub message: String,
}

/// A known error in HPR Sim's drag, stability or flight path that the flight meets.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimIssue {
    /// The issue's number on GitHub: 18, 67, 68, 69, 70, 72, 73, 228, 667, 858, 870,
    /// 1513, 1514, 1572 or 1984 for drag; 179 or 354 for a separated part's drag, also of kind drag; 64,
    /// 87, 120, 121, 172, 325, 326, 672, 679, 680, 681, 730, 1020, 1198, 1290, 1777, 2127, 2139,
    /// 2140 or 2169 for stability; 741, 756, 1038, 1165 or 2133 for the descent, of kind drag too; 8, 106,
    /// 213, 219, 1424
    /// or 1432 for the flight's path, whose signs depend on the case, 666 or 673 for a dropped
    /// part's flight or a pushed parting's path, 1264 for a streamer past its fit or a motor's
    /// curve flown as measured, 2073 for a motor's thrust corrected from a test stand taken to be
    /// at sea level, 1201 for a rail-exit speed that reads high, 1019 for the top Mach number,
    /// 670 for a sustainer unstable after the split, 1236 for a motor lit after the apogee,
    /// 1538 for a steep angle from tip-off to 1 s off the rail, 595 for air from a weather profile
    /// with no humidity, 890 for a wind from a table, 1033 or 1348 for the roll damping canted
    /// fins spin against, 1521 for the Earth's rate the rotational equations leave out, 2137 for
    /// the pitch damping, 2134 for a built rocket's center of gravity off its axis, 2135 for a
    /// tilted rail's guide play and launcher motion, and 2124 for a motor lit falling with no
    /// apogee before it, of kind flight. Some messages name another
    /// issue on the same condition: 18's names 585 and 782, 67's names 1828, 68's names 635, 709
    /// and 1812, 69's names 484, 70's names 1826, 72's names 1827, 1201's names 2114,
    /// 228's names 767, 679's names 228, 234 and 767, 858's names 614, 1198's names 618, 619, 710
    /// and 1346, 219's names 668, 1513's names 678, 1514's names 622, 1033's names 2138, 1348's names 2080, 1424's names 2078, and 2137's names
    /// 2136 past Mach 1.
    pub issue: u32,
    /// Which numbers it bears on.
    pub kind: IssueKind,
    /// The issue's address.
    pub url: String,
    /// The flight's top Mach number.
    pub max_mach: Peak,
    /// The ids of the parts whose shape meets the issue's condition; empty for base drag (68, 667),
    /// friction (18) and the whole drag faster than sound (1513), which every rocket has, for 121,
    /// 172, 672, 1019, 1198, 1290 and 2169, for a separated part's (179, 354, 666) and a pushed parting's
    /// (673), for the descent's (741, 756, 1038, 1165), the motor's (1264, 2073), for the wind's
    /// (8) and the center of gravity's (219), for 670 and 1538, for the weather's (595, 890), for
    /// the Earth's rate (1521), for the pitch damping (2137), the launch's (2134, 2135) and a
    /// drogue beside a main (2133), and for a design with no rail guides (1201). For 1033 and 1348
    /// the canted fin sets, for 1236 and 2124 the mounts of the motors lit late, for 2127 the flare, for 2139 and 2140 the
    /// nose, for 213
    /// the single pod sets, for 106 the body parts the supersonic join covers,
    /// for 1572 the bases behind a boattail, and for 1424 and 1432 the stages
    /// whose overrides meet it.
    pub parts: Vec<String>,
    /// What the issue means for this flight, with which way its numbers lean.
    pub message: String,
}

/// Which numbers a known issue bears on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IssueKind {
    /// The drag: the apogee, the top speed, the drift, the flutter margin.
    Drag,
    /// The stability margin and the center of pressure.
    Stability,
    /// The flight's path, through something other than the drag or the margin, such as a
    /// moment, the damping or the wind: the apogee and the drift. It also covers the top Mach
    /// number (#1019) and the rail-exit speed (#1201, #2073). Some other warnings start
    /// or turn at a Mach number, and the envelope's bands end at one, so a flight whose top Mach
    /// number reads low may be past an edge it seems to fall short of.
    Flight,
}

/// The library's kind, matched whole: `hpr_sim`'s kind isn't `#[non_exhaustive]`, so a new one
/// fails to compile here rather than print as another.
impl From<hpr::hpr_sim::issues::IssueKind> for IssueKind {
    fn from(kind: hpr::hpr_sim::issues::IssueKind) -> Self {
        match kind {
            hpr::hpr_sim::issues::IssueKind::Drag => Self::Drag,
            hpr::hpr_sim::issues::IssueKind::Stability => Self::Stability,
            hpr::hpr_sim::issues::IssueKind::Flight => Self::Flight,
        }
    }
}

/// The flags a flight raises: the operating envelope's (decision records ADR-143 and ADR-179),
/// and a rocket unstable under power (issue 335), by its static margin, by its pitching moment
/// where it has none, or by its margin at the flight's own Mach number (ADR-477).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FlagKind {
    /// A static margin, or a margin at the flight's own Mach number, below zero in the weakest
    /// plane, from the rail exit to apogee or the first deployment while a motor burns: the
    /// rocket is unstable under power, and its apogee is not a prediction.
    UnstableUnderPower,
    /// A pitch-moment slope C_mα above zero, from the rail exit to apogee or the first
    /// deployment while a motor burns, where HPR Sim can give no static margin: the rocket is
    /// unstable under power, and its apogee is not a prediction. Raised only when
    /// `unstable_under_power` isn't.
    UnstableWithoutMargin,
    /// Faster than the fastest public flight HPR Sim has been compared with an independent
    /// reference on.
    BeyondValidatedRange,
    /// Above 15° more than 1 s after the rail exit and before apogee or the first deployment,
    /// where a 15° angle would give a normal force of at least a fifth of the rocket's weight.
    HighAngleOfAttack,
    /// Past Mach 2.5, the core band's top.
    OutsideCoreBand,
    /// Past Mach 3.5, the envelope's top.
    BeyondEnvelope,
}

impl FlagKind {
    /// Every flag, in the order the output lists them.
    pub const ALL: [Self; 6] = [
        Self::UnstableUnderPower,
        Self::UnstableWithoutMargin,
        Self::BeyondValidatedRange,
        Self::HighAngleOfAttack,
        Self::OutsideCoreBand,
        Self::BeyondEnvelope,
    ];
}

#[cfg(test)]
mod flag_kind_tests {
    use super::FlagKind;

    #[test]
    fn flags_are_listed_in_declaration_order() {
        // `hpr mc` counts flags against `ALL`, so one missing from it would drop out of both
        // `flags` and `unraised_flags`. The match has no wildcard, so a new flag fails to compile
        // here until it is given a place. The loop then checks each flag `ALL` lists sits at that
        // place, so it catches a mis-ordered `ALL`, not a flag left off its end; the CLI test
        // `mc_bounds_its_flags_and_shares` counts all six.
        for (at, flag) in FlagKind::ALL.iter().enumerate() {
            let place = match flag {
                FlagKind::UnstableUnderPower => 0,
                FlagKind::UnstableWithoutMargin => 1,
                FlagKind::BeyondValidatedRange => 2,
                FlagKind::HighAngleOfAttack => 3,
                FlagKind::OutsideCoreBand => 4,
                FlagKind::BeyondEnvelope => 5,
            };
            assert_eq!(place, at, "{flag:?}");
        }
    }
}

/// The design flown.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimDesign {
    /// The file's name, without its folder.
    pub file: String,
    /// The file's format.
    pub format: DesignFormat,
    /// The rocket's name, as the file writes it.
    pub name: String,
    /// The id of the motor configuration flown.
    pub configuration: String,
    /// Its name, as the file writes it; often empty.
    pub configuration_name: String,
    /// What the text output calls it: its name, or where it has none its motors and delays in
    /// brackets, such as `[H128W-14]`. After `--motor`, the file's configuration and the motor
    /// given, such as `[H128W-14] with --motor H54`, or the motor's name where the file has none.
    pub configuration_label: String,
    /// Every motor configuration the file holds, the one flown among them, before `--motor`
    /// changed any.
    pub configurations: Vec<DesignConfiguration>,
    /// The diameter a caliber of the margins is, and how the file chose it (#1249).
    pub reference: SimReference,
    /// Where the center of gravity the margins are counted from comes from (#1354).
    pub center_of_gravity: CgSource,
}

/// The diameter the stability margins are counted in, calibers of it, and how the file chose it.
/// A smaller one than the widest body's reads every margin larger in calibers.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimReference {
    /// How the file chose it.
    pub kind: ReferenceKind,
    /// The diameter, m: the launch stack's. After a powered separation, a margin is counted in
    /// the sustainer's, which each margin's `reference_diameter_m` gives.
    pub diameter_m: f64,
    /// The widest body part's diameter, m: the default, and the diameter a caliber means in the
    /// published stability rules. The diameter above where the design has no widest body.
    pub widest_body_diameter_m: f64,
}

/// How a design chooses its reference diameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceKind {
    /// The widest body part (nose cone, body tube or transition) in any stage.
    WidestBody,
    /// The base of the first nose cone.
    NoseBase,
    /// A diameter the file gives.
    Custom,
}

/// Where the center of gravity the margins are counted from comes from: a center of gravity the
/// design file states for a stage, which is the flier's measured balance if that is where its
/// figure came from, or the stage's parts as the file draws them. A drawn center of gravity
/// sits a median 0.23 caliber from the built rocket's measured one on 13 public designs, and up
/// to 0.96 caliber forward of it, where the margin reads high (`docs/research/cg-known-to.md`).
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct CgSource {
    /// The stages whose center of gravity the file states (an override of the stage's), by
    /// name, in the file's order. A stage's stated center of gravity is without its motors,
    /// which are added to it.
    pub stated: Vec<String>,
    /// The stages whose center of gravity comes from their parts as drawn, by name, in the
    /// file's order.
    pub drawn: Vec<String>,
    /// How many parts of those drawn stages state a center of gravity of their own.
    pub parts_stated: usize,
}

/// A motor configuration of the design file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DesignConfiguration {
    /// Its id, which `--config` also takes.
    pub id: String,
    /// Its name, as the file writes it; often empty.
    pub name: String,
    /// What the text output calls it: its name, or where it has none its motors and delays in
    /// brackets, such as `[H128W-14]`. `--config` takes it, its id, or its place in this list
    /// counting from 1.
    pub label: String,
    /// Whether `hpr sim` flies it as the file has it, without `--motor`, with the curves this
    /// run read: a motor whose curve wasn't fetched in this run leaves it out.
    pub flies: bool,
    /// Why it isn't flown as read, in a few words, such as `its motor's curve to fetch`; `None`
    /// when it flies.
    pub not_flown: Option<String>,
}

/// A design file format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DesignFormat {
    /// An OpenRocket `.ork` file.
    Ork,
    /// A rocket's JSON (`.json`): a `hpr_design::Rocket` alone.
    HprJson,
    /// A document of the HPR design format (`.hpr`).
    Hpr,
    /// A design in the HPR design format's zip container (`.hprz`).
    Hprz,
}

/// A recovery device flown.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimDevice {
    /// Its name, as the file writes it, or its id where the name is empty.
    pub name: String,
    /// The part that carries it: `null` for the rocket, or the sustainer that keeps its nose;
    /// otherwise the index of the part that came apart from it, as a landing's `body` numbers it.
    pub body: Option<usize>,
    /// Whether HPR Sim added it rather than read it from the file: a tumble a separated part needs,
    /// as a part flies alone with only its devices' drag. It brakes no fall HPR Sim counts as
    /// predicted.
    pub added: bool,
    /// What opens it.
    pub opens_at: DeviceEvent,
    /// For a device set to a height, that height above the launch site, m.
    pub height_above_ground_m: Option<f64>,
    /// Seconds from its event to its opening; for `launch`, from the launch.
    pub delay_s: f64,
    /// Its drag area once open, `C_D S`, m².
    pub drag_area_m2: f64,
    /// When it opened, s after launch; `None` if it never did in this flight.
    pub opened_s: Option<f64>,
    /// The speed through the air of the part that carries it as it opened, m/s: the speed its
    /// opening load follows. `None` if it never opened.
    pub opened_airspeed_m_s: Option<f64>,
}

/// What opens a recovery device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DeviceEvent {
    /// The apogee.
    Apogee,
    /// A height on the way down, or the apogee if that is lower.
    Altitude,
    /// The ejection charge of its stage's motor.
    Ejection,
    /// The launch.
    Launch,
    /// The separation that frees its part, when the part flies on its own.
    Separation,
}

/// One motor flown.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SimMotor {
    /// Its designation, such as `168H54-10A`.
    pub designation: String,
    /// The id of the motor mount it is in, which `--mount` takes, as it takes the mount's name.
    pub mount: String,
    /// The mount's name, as the file writes it.
    pub mount_name: String,
    /// How many of it fly: one per tube of a cluster, and one per pod of a pod set.
    pub count: usize,
    /// How many of those never light: in a tube the design marks failed, or set never to light.
    pub unlit: usize,
    /// Where it comes from.
    pub source: SimMotorSource,
    /// When it lights, in words: `at launch`, or as the design says.
    pub ignition: String,
    /// Its ejection delay as the design sets it, if it does; `--motor` sets none.
    pub delay: Option<Delay>,
}

/// Where a flown motor comes from.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SimMotorSource {
    /// The design file's own configuration.
    Design,
    /// The bundled catalog: named with `--motor`, or a `.ork` file's motor with no curve in the
    /// file, found there by its manufacturer and designation.
    Catalog {
        /// The catalog's as-of date, `YYYY-MM-DD`: the day its curve files were downloaded.
        as_of: String,
        /// ThrustCurve.org's id of the motor flown.
        motor_id: String,
        /// ThrustCurve.org's id of the curve file flown.
        simfile_id: String,
    },
    /// A motor file named with `--motor`.
    File {
        /// The file's name, without its folder.
        file: String,
        /// The file's format: `eng` or `rse`.
        format: FileFormat,
    },
    /// A curve fetched from ThrustCurve.org: a `--motor` name the bundled catalog lacks, or a
    /// design's motor with no curve of its own, found by its manufacturer and designation.
    ThrustCurve(Box<ThrustCurveMotor>),
}

/// Where and how the rocket was launched.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Launch {
    /// The site's latitude, degrees north.
    pub latitude_deg: f64,
    /// The site's longitude, degrees east.
    pub longitude_deg: f64,
    /// The site's elevation above sea level, m.
    pub elevation_m: f64,
    /// The rail's length, m, from the rocket's aft end at the start to the rail's top.
    pub rail_length_m: f64,
    /// The rail's angle above the horizon, degrees: 90 is vertical.
    pub inclination_deg: f64,
    /// The direction the rail leans toward, clockwise from true north, degrees.
    pub heading_deg: f64,
    /// The wind's speed, m/s, the same at every height; 0 for calm air; null when a weather
    /// profile gives the winds (`atmosphere`).
    pub wind_speed_m_s: Option<f64>,
    /// The direction the wind blows from, clockwise from true north, degrees; null when a
    /// weather profile gives the winds.
    pub wind_from_deg: Option<f64>,
    /// The air flown: `standard`, the 1976 US Standard Atmosphere; `standard shifted`, the
    /// standard shifted to pass through the pad's air that `--temperature` or `--pressure` gave
    /// (`pad_temperature_k`, `pad_pressure_pa`); or `profile <file>`, the air and winds of the
    /// weather profile `--weather` gave, by its file name.
    pub atmosphere: String,
    /// The air's temperature at the pad that the standard was shifted to pass through, K: the one
    /// `--temperature` gave, else the standard's there; null unless the atmosphere is
    /// `standard shifted`.
    pub pad_temperature_k: Option<f64>,
    /// The air's pressure at the pad that the standard was shifted to pass through, Pa: the one
    /// `--pressure` gave, else the standard's there; null unless the atmosphere is
    /// `standard shifted`.
    pub pad_pressure_pa: Option<f64>,
    /// Whether the flight tips off the rail on its last guide where the design has two or more
    /// guides: true unless `--no-tip-off` was given.
    pub tip_off: bool,
}

/// A flight's metrics, as the library's `hpr_sim::metrics::FlightSummary` gives them, each peak
/// marked if it came after apogee. Heights are the center of gravity's above the launch site;
/// speeds are relative to the ground.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Summary {
    /// Why the flight ended.
    pub termination: Termination,
    /// The center of gravity's height above the launch site at launch, m: not zero, as the rocket
    /// stands on the rail.
    pub launch_height_m: Option<f64>,
    /// The speed as the last rail guide left the rail, m/s, or the aft end with no guides.
    pub rail_exit_speed_m_s: Option<Peak>,
    /// The speed as the guide ahead of the last one left the rail, m/s: with one guide left the
    /// rocket is first free to turn. IREC's minimum speed counts that instant, and so does EuRoC's with
    /// two guides; with more, EuRoC's can come earlier, and this speed then reads high for it.
    /// `null` with fewer than two guides at different stations, with `--no-tip-off`, and for a
    /// rocket that never got that far.
    pub tip_off_speed_m_s: Option<Peak>,
    /// The highest point.
    pub apogee: Option<Apogee>,
    /// The top speed, m/s.
    pub max_speed_m_s: Option<Peak>,
    /// The top Mach number.
    pub max_mach: Option<Peak>,
    /// The top dynamic pressure, Pa.
    pub max_dynamic_pressure_pa: Option<Peak>,
    /// The top acceleration of the nose tip relative to the launch site's frame, from liftoff
    /// until a recovery device opens, m/s²: the motion's, not what an accelerometer reads.
    pub max_acceleration_m_s2: Option<Peak>,
    /// The opening shock, m/s²: the top specific force under the recovery devices, `(drag +
    /// thrust)/m`, the opening load over the mass. Gravity is not in it, so with no motor burning
    /// the mass times it is the opening force; a canopy's steady fall alone reads 1 g. After a
    /// separation with no motor left, the part that keeps the nose counts too, under its own
    /// devices, until an ejection parts it. The part dropped aft never counts, nor does any
    /// piece once an ejection parts the stack or the part that keeps the nose: each of those
    /// has its own in `body_max_descent_acceleration_m_s2`.
    pub max_descent_acceleration_m_s2: Option<Peak>,
    /// Each part's own opening shock, m/s², once it flies apart from the rocket, in the parts'
    /// order: the top drag of its own open recovery devices over its mass at that instant. A
    /// part that lets a piece go at an ejection keeps its index, and its figure is the larger
    /// of before and after. A tumble counts as a device: a part that tumbles from a fast split
    /// has the tumble's drag there, which can be above its parachute's opening later and is no
    /// bound either way, and a parachute that opens after such a tumble likely reads low. A
    /// part with no device of its own open has no entry; empty when nothing came apart. What a
    /// device did while the rocket was still whole is in `max_descent_acceleration_m_s2`.
    pub body_max_descent_acceleration_m_s2: Vec<BodyPeak>,
    /// The top airspeed at which a recovery device on the stack, or on the part that keeps the
    /// nose, opened, m/s: the speed the opening load follows. `null` when none opened. A dropped
    /// part's devices aren't in it: `recovery` gives each device's own, `opened_airspeed_m_s`.
    pub max_deployment_airspeed_m_s: Option<Peak>,
    /// The least static stability margin, calibers, from the rail exit to apogee or the first
    /// deployment. On a rocket with one fin set behind another, read its `low_end` first (#730).
    pub min_static_margin_cal: Option<LeastMargin>,
    /// The least flight margin, calibers, over the same span: the margin at the flight's Mach
    /// number, along the axis. The text gives it where it, or its `low_end`, prints lower than
    /// `min_static_margin_cal`'s.
    pub min_flight_margin_cal: Option<LeastMargin>,
    /// The least static margin, calibers, over the same span while a motor burns: below zero, the
    /// rocket is unstable under power and `flags` has `unstable_under_power`.
    pub min_powered_static_margin_cal: Option<LeastMargin>,
    /// The least flight margin, calibers, over the same span while a motor burns. Below zero the
    /// rocket is unstable under power at its own speed, though its static margin, at Mach 0, may
    /// stay above zero; `flags` then has `unstable_under_power` too.
    pub min_powered_flight_margin_cal: Option<LeastMargin>,
    /// The largest pitch-moment slope C_mα, per radian, over the same span while a motor burns,
    /// at instants where the static margin is undefined; null when the margin is defined at
    /// every such instant. Above zero, the air turns the rocket away from its path and `flags`
    /// has `unstable_without_margin`.
    pub max_powered_moment_slope_per_rad: Option<Peak>,
    /// The stability on the pad, at the flight's first instant, with every motor loaded and none
    /// yet burned: the margin a rule for the pad asks for. As the motors burn, the center of
    /// gravity moves forward on most rockets, so this margin is below the rail exit's (#1249).
    pub pad_stability: Option<Stability>,
    /// The stability as the rocket left the rail.
    pub rail_exit_stability: Option<Stability>,
    /// The largest angle of attack, rad, more than 1 s after the rail exit and before apogee or
    /// the first deployment, counting only instants where a 15° angle would give a normal force of
    /// at least a fifth of the rocket's weight.
    pub max_angle_of_attack_rad: Option<Peak>,
    /// The largest angle of attack, rad, from when the rocket is first free to turn to 1 s after
    /// the rail exit, before apogee. That is the start of tip-off, with one rail guide left, or the
    /// rail exit with no tip-off. `max_angle_of_attack_rad` leaves this time out, where a crosswind
    /// turns a rocket just off the rail. Past 5°, `issues` has #1538. Null for a flight that never
    /// left a rail.
    pub max_angle_of_attack_off_rail_rad: Option<Peak>,
    /// The least static margin, calibers, from the first separation to apogee or the first
    /// deployment: the sustainer's, on its own diameter. Below zero, `issues` has #670.
    /// Null when no sustainer flew on before apogee.
    pub min_sustainer_static_margin_cal: Option<LeastMargin>,
    /// The least flight margin, calibers, over the same span: the sustainer's at the flight's own
    /// Mach number. Below zero, `issues` has #670 too.
    pub min_sustainer_flight_margin_cal: Option<LeastMargin>,
    /// The largest static pitch-moment slope per radian over the same span where the sustainer's
    /// margin is undefined. Above zero, `issues` has #670. Null when the margin is
    /// defined throughout, or no sustainer flew on before apogee.
    pub max_sustainer_moment_slope_per_rad: Option<Peak>,
    /// The motors lit after the apogee, in the order they lit; `issues` then has #1236.
    pub late_ignitions: Vec<LateIgnition>,
    /// The highest the rocket reached, m above the site, from the first motor lit after the
    /// apogee on. The apogee stays the first peak; a second climb above it shows here. Null when
    /// no motor lit after the apogee.
    pub max_height_after_late_ignition_m: Option<Peak>,
    /// Where and how fast the rocket landed. With no recovery device opened, the fall from apogee
    /// rests on aerodynamics far outside the angles they were checked at: not a prediction (the
    /// notes say so).
    pub landing: Option<Landing>,
    /// Where each part that came apart from the rocket landed, if any did.
    pub body_landings: Vec<Landing>,
}

/// A motor lit after the flight's apogee (#1236).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct LateIgnition {
    /// Which motor, by its index among the design's motors.
    pub motor: usize,
    /// When it lit, s after launch.
    pub time_s: f64,
    /// How long after the apogee it lit, s.
    pub after_apogee_s: f64,
}

/// Why a flight ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Termination {
    /// The center of mass reached the ground.
    GroundHit,
    /// Every motor burned out before the rocket lifted off.
    NoLiftoff,
    /// The rocket lifted off but stopped on the rail after every motor burned out.
    StalledOnRail,
    /// The time cap was reached.
    TimeCap,
    /// The integrator's step limit was reached.
    StepLimit,
    /// The stack separated, and each part flew on as its own descent.
    Separated,
    /// A way of ending this build of `hpr` doesn't name.
    Other,
}

/// A metric's extreme and when it came.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct Peak {
    /// The value, in the unit the field's name gives.
    pub value: f64,
    /// When, s after launch.
    pub time_s: f64,
    /// The height above the launch site then, m.
    pub height_above_ground_m: f64,
    /// Whether it came after apogee, in the fall. With no recovery device opened, a peak in the
    /// fall is not a prediction: the fall rests on aerodynamics far outside the angles they were
    /// checked at.
    pub after_apogee: bool,
}

/// The least of a stability margin over part of the flight, and when it came.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct LeastMargin {
    /// The least of the margin's low end over the same span: read it first, as `value` counts each
    /// fin set as if it flew alone and so reads high (#730). `null` for a rocket with no fin set
    /// behind another.
    pub low_end: Option<LeastLowEnd>,
    /// The least margin, calibers.
    pub value: f64,
    /// When, s after launch.
    pub time_s: f64,
    /// The height above the launch site then, m.
    pub height_above_ground_m: f64,
    /// Whether it came after apogee, in the fall: never, as the span ends there.
    pub after_apogee: bool,
}

/// The least of a margin's low end over part of the flight.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct LeastLowEnd {
    /// The least low end, calibers, never above the least margin beside it; `null` when at some
    /// instant no margin can be given at the low end.
    pub value: Option<f64>,
    /// When, s after launch.
    pub time_s: f64,
    /// The height above the launch site then, m.
    pub height_above_ground_m: f64,
}

/// A metric's extreme over the flight of one part that came apart from the rocket.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct BodyPeak {
    /// The part's index, as in `body_landings`: 0 keeps the nose.
    pub body: usize,
    /// The value, in the unit the field's name gives.
    pub value: f64,
    /// When, s after launch.
    pub time_s: f64,
    /// That part's height above the launch site then, m.
    pub height_above_ground_m: f64,
}

/// The highest point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct Apogee {
    /// When, s after launch.
    pub time_s: f64,
    /// The height above the launch site, m.
    pub height_above_ground_m: f64,
    /// The height gained from where the center of gravity stood at launch, m, as OpenRocket's
    /// altitude counts.
    pub gain_m: Option<f64>,
}

/// The rocket's stability at one instant.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct Stability {
    /// When, s after launch.
    pub time_s: f64,
    /// The height above the launch site, m.
    pub height_above_ground_m: f64,
    /// The dynamic pressure, Pa.
    pub dynamic_pressure_pa: f64,
    /// The center of gravity, m aft of the nose tip.
    pub cg_station_m: f64,
    /// The reference diameter the margins are counted in, m.
    pub reference_diameter_m: f64,
    /// The static margin: the air along the axis, at Mach 0, in the rocket's weakest plane.
    pub static_margin: Margin,
    /// The flight margin: the air along the axis, at the flight's Mach number, in the rocket's
    /// weakest plane. The angle of attack is left out.
    pub flight_margin: Margin,
}

/// A stability margin and what it rests on.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct Margin {
    /// The Mach number.
    pub mach: f64,
    /// The total angle of attack, rad.
    pub angle_of_attack_rad: f64,
    /// The direction the air crosses the rocket in, rad from the body's `x` axis toward its `y`:
    /// the weakest plane's. A rocket with a fin set of one or two fins has a margin in each
    /// plane, and this is its least; any other has one margin, given at 0.
    pub roll_rad: f64,
    /// The margin's low end: read it first, as the figures below count each fin set as if it flew
    /// alone, so the margin reads high (#730). `null` for a rocket with no fin set behind another.
    pub low_end: Option<LowEnd>,
    /// The normal-force slope `C_Nα` on the reference area, per radian.
    pub normal_force_slope_per_rad: f64,
    /// The sum of the parts' slope magnitudes, per radian: the scale the net slope is judged by.
    pub slope_magnitude_sum_per_rad: f64,
    /// The pitch-moment slope about the center of mass, per radian; negative restores.
    pub pitch_moment_slope_per_rad: f64,
    /// The center of pressure, m aft of the nose tip; `null` when the margin is.
    pub cp_station_m: Option<f64>,
    /// The margin, calibers: positive with the center of pressure aft of the center of mass;
    /// `null` when the net slope is too small for the quotient to mean anything.
    pub margin_cal: Option<f64>,
}

/// The low end of a stability margin: each fin set that flies behind another keeps only a low
/// share of its lift, set from two tunnel tests and theory, where that lowers the margin. They cover few models,
/// so it is no bound.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct LowEnd {
    /// The direction the air crosses the rocket in, rad: the low end's own weakest plane's.
    pub roll_rad: f64,
    /// The normal-force slope `C_Nα` then, per radian.
    pub normal_force_slope_per_rad: f64,
    /// The pitch-moment slope about the center of mass then, per radian; negative restores.
    pub pitch_moment_slope_per_rad: f64,
    /// The center of pressure then, m aft of the nose tip; `null` when the margin is.
    pub cp_station_m: Option<f64>,
    /// The margin's low end, calibers, never above the margin; `null` when the net slope is then
    /// too small for the quotient to mean anything.
    pub margin_cal: Option<f64>,
}

/// Where and how fast a body landed: where its center of mass came down to the launch site's
/// height on the ellipsoid. There is no terrain. Under a parachute the time, the drift and the
/// speeds rest on one drag coefficient at every speed: the file's, or OpenRocket's own for a `.ork`
/// that states none. Against Knacke's curves by speed, a flat circular canopy on the middle of his
/// table's range reads the time and the drift short on lines about as long as it is wide, and the
/// landing speed low on lines 0.6 as long
/// ([#741](https://github.com/nrdptel/fusionspace-eridanus/issues/741)).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct Landing {
    /// The body: `null` for the rocket, or the index of a part that came apart from it.
    pub body: Option<usize>,
    /// When, s after launch.
    pub time_s: f64,
    /// Latitude, degrees north.
    pub latitude_deg: f64,
    /// Longitude, degrees east.
    pub longitude_deg: f64,
    /// Distance east of the launch site, m.
    pub east_m: f64,
    /// Distance north of the launch site, m.
    pub north_m: f64,
    /// Horizontal distance from the launch site, m.
    pub distance_m: f64,
    /// The speed at the ground, m/s.
    pub ground_hit_speed_m_s: f64,
    /// The rate of descent at the ground, m/s.
    pub descent_rate_m_s: f64,
}

/// One event of a flight.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct SimEvent {
    /// What happened.
    pub kind: EventKind,
    /// The device, part or motor it is about, by its index, for the kinds that have one.
    pub index: Option<usize>,
    /// When, s after launch.
    pub time_s: f64,
    /// The center of gravity's height above the launch site, m.
    pub height_above_ground_m: f64,
    /// The speed relative to the ground, m/s.
    pub speed_m_s: f64,
    /// The center of gravity's vertical velocity, m/s, positive up: a descent's rate is its
    /// negative.
    pub vertical_velocity_m_s: f64,
    /// The speed through the air, m/s: at a deployment, the speed the opening load follows. It
    /// differs from `speed_m_s` by the wind's part.
    pub airspeed_m_s: f64,
}

/// What happened at an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EventKind {
    /// The rocket started to move along the rail.
    Liftoff,
    /// The rocket left the rail.
    RailExit,
    /// Every motor lit, or due to light at a known time, has burned out.
    Burnout,
    /// The highest point.
    Apogee,
    /// The center of mass came down to the launch site's height.
    GroundHit,
    /// A recovery device's charge fired.
    Trigger,
    /// A recovery device deployed.
    Deployment,
    /// A recovery device was released.
    Release,
    /// The stack came apart.
    Separation,
    /// A piece left the airframe at an ejection.
    Ejection,
    /// A part started to move along the airframe.
    Shift,
    /// A part left the airframe.
    MassRelease,
    /// A user event.
    User,
    /// A motor lit after launch.
    Ignition,
    /// An event this build of `hpr` doesn't name.
    Other,
}

/// A recording file written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Export {
    /// The path as given.
    pub path: String,
    /// The file's format.
    pub format: ExportFormat,
    /// The rows recorded: one every `--interval` seconds and one at every event.
    pub rows: usize,
    /// For a CSV file, the sidecar written beside it, which names the program that wrote it
    /// ([`ExportMeta`]); `null` for the other formats, which name it inside.
    pub meta: Option<String>,
}

/// The `--plot` figure's data, a CSV file beside it, `flight.plot.csv` for `flight.svg`: a header row
/// with units in brackets, then the time, altitude, speed and acceleration of each point drawn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PlotData {
    /// The CSV file's path.
    pub path: String,
    /// The rows written: one every `--interval` seconds, one at every event, and one at each
    /// integration step's start and end, the points the figure draws.
    pub rows: usize,
    /// Its sidecar, which names the program that wrote it ([`ExportMeta`]).
    pub meta: String,
}

/// The sidecar `hpr sim --export` writes beside a CSV recording, `flight.meta.json` for
/// `flight.csv`: the program that wrote the recording (the `tool` every document opens with),
/// what it records, the bundled catalog's as-of date and how far to trust it. A CSV opens cleanly
/// in a spreadsheet only without comment lines, so these go here (the product system's
/// `data.md`, ADR-174, ADR-214). A JSON recording carries the same in its own fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ExportMeta {
    /// The recording, by its file name.
    pub file: String,
    /// The design flown, by its file name.
    pub design: String,
    /// The configuration flown, as `hpr sim` names it, such as `[C6-5]`.
    pub configuration: String,
    /// The rows recorded.
    pub rows: usize,
    /// The bundled motor catalog's as-of date, `YYYY-MM-DD`: the day its curve files were
    /// downloaded. A build fixes it; whether a motor flown came from the catalog is `hpr sim
    /// --json`'s `motors[].source`.
    pub catalog_as_of: String,
    /// What kind of figures the recording holds: `simulated`.
    pub kind: crate::trust::Kind,
    /// The trust note `hpr sim` ends with.
    pub trust: String,
}

/// A recording file's format, from its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    /// `.csv`: a header of column names with their units, then one line per row.
    Csv,
    /// `.json`: `{"columns": [...], "rows": [[...], ...]}`.
    Json,
    /// `.parquet`: Apache Parquet.
    Parquet,
    /// `.geojson`: the center of mass's path on the Earth.
    Geojson,
    /// `.kml`: the same path, for Google Earth.
    Kml,
}

/// Something a reader accepted with a caveat, or the design's checks found unusual.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct InputWarning {
    /// Where: in a `.ork` file, a path of element names from the root or a zip entry's name; in a
    /// motor file, its name and line; `design checks` for a check's finding; `ThrustCurve.org`
    /// for a fetched file checked against ThrustCurve.org's record; `the simulated flight` or `the
    /// fitted flight` for one unstable under power, in `hpr compare` and `hpr fit`.
    pub at: String,
    /// How serious it is.
    pub kind: WarningKind,
    /// What was found, and how it was read.
    pub message: String,
}

/// `hpr convert`: a motor file converted, which has `motors`, or a design, which has `rocket`.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(untagged)]
pub enum Convert {
    /// Motors, written as a `.eng` or `.rse` file.
    Motors(ConvertMotors),
    /// A design, written as a `.ork`, `.hpr` or `.hprz` file.
    Design(ConvertDesign),
}

/// `hpr convert` of motors: the motors read, and the file they were written to.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ConvertMotors {
    /// Where the motors came from: a motor file, or the bundled catalog.
    pub input: MotorSource,
    /// The file written.
    pub output: ConvertedFile,
    /// The motors written, by the names the file gives them, in its order.
    pub motors: Vec<String>,
    /// What the reader flagged in the input, then what the conversion dropped or wrote
    /// differently, such as `.rse` figures a `.eng` file has no place for.
    pub warnings: Vec<Warning>,
}

/// `hpr convert` of a design: the design read, and the file it was written to.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ConvertDesign {
    /// The design file read.
    pub input: DesignFilePath,
    /// The design file written.
    pub output: DesignFilePath,
    /// The rocket's name, as the design writes it.
    pub rocket: String,
    /// How many motor configurations the design holds, flyable or not.
    pub configurations: usize,
    /// The version of the HPR design format a `.hpr` or `.hprz` input was written in, when it was
    /// older than the version written and was migrated to it; `null` otherwise.
    pub migrated_from: Option<String>,
    /// The files written into a `.hprz` beside the design, by name, in order; empty for any other
    /// output.
    pub attachments: Vec<String>,
    /// What the `.ork` reader flagged in the input, what the `.ork` writer flagged in the output,
    /// and each attachment of a `.hprz` input that the output has no place for.
    pub warnings: Vec<InputWarning>,
}

/// A design file `hpr convert` read or wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct DesignFilePath {
    /// The path as given.
    pub path: String,
    /// Its format: `ork`, `hpr` or `hprz`.
    pub format: DesignFormat,
}

/// A motor file `hpr convert` wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ConvertedFile {
    /// The path as given.
    pub path: String,
    /// Its format: `eng` or `rse`.
    pub format: FileFormat,
}

/// `hpr weather`: a site's air and wind, level by level, from one source.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Weather {
    /// The source, and the credit its terms ask for wherever the data is shown.
    pub source: WeatherSource,
    /// What kind of result this is: a forecast, a balloon's measurement or a reanalysis.
    pub kind: crate::trust::Kind,
    /// The trust note the text form ends with: what the profile is, what it was checked
    /// against, and what to go by instead (decision record ADR-213).
    pub trust: String,
    /// Where the source's answer was read from.
    pub read_from: ReadFrom,
    /// Why an answer it rests on couldn't be saved in the cache, so that a later run offline won't
    /// have it; absent when all were.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_saved: Option<String>,
    /// Where the profile is: Open-Meteo's grid point, the balloon's release, or the site the
    /// forecast or file was read at.
    pub position: WeatherPosition,
    /// The time the profile is for, UTC, `YYYY-MM-DDTHH:MM:SSZ`: the launch time asked for, the
    /// balloon's release, or the time a forecast run is for.
    pub time: String,
    /// The start of the forecast run, for GFS and RAP.
    pub run: Option<String>,
    /// The profile's levels, lowest first: the ground, then the levels above it; ERA5's levels
    /// are pressure levels only, from 1000 hPa up, some of them below the ground where it is high.
    pub levels: Vec<ProfileLevel>,
    /// The levels the source gave but the profile leaves out, and why.
    pub dropped: Vec<DroppedLevel>,
    /// What looks odd in the source's answer but is kept as it reads, such as a sounding that stops
    /// inside its last row. Empty for most.
    pub notes: Vec<String>,
    /// The file the profile was written to, as given.
    pub profile: Option<String>,
}

/// A weather source and its credit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct WeatherSource {
    /// Which source.
    pub name: WeatherSourceName,
    /// The credit to show with its data.
    pub attribution: String,
}

/// The weather sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WeatherSourceName {
    /// Open-Meteo's forecast or historical-forecast API.
    OpenMeteo,
    /// The University of Wyoming's radiosonde archive.
    Wyoming,
    /// NOAA's GFS forecast, from NOMADS.
    Gfs,
    /// NOAA's RAP forecast, from NOMADS.
    Rap,
    /// An ECMWF ERA5 pressure-level file.
    Era5,
}

/// Where a source's answer was read from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ReadFrom {
    /// A file given on the command line: `--from`, or an ERA5 file.
    File {
        /// The path as given.
        path: String,
    },
    /// Fetched now, and saved in the cache unless the document's `not_saved` says why not.
    Network {
        /// When, in seconds since the Unix epoch.
        fetched_at_unix_s: u64,
    },
    /// The cache, still fresh.
    Cache {
        /// When the copy was fetched, in seconds since the Unix epoch.
        fetched_at_unix_s: u64,
    },
    /// The cache, older than the source keeps a copy fresh: offline, or the fetch failed.
    StaleCache {
        /// When the copy was fetched, in seconds since the Unix epoch.
        fetched_at_unix_s: u64,
        /// Online, why the fetch failed or its answer was refused. In either mode, that the copy is
        /// dated after this computer's clock, when it is.
        reason: Option<String>,
    },
}

/// Where a weather profile is.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct WeatherPosition {
    /// Degrees north.
    pub latitude_deg: f64,
    /// Degrees east.
    pub longitude_deg: f64,
}

/// One level of a weather profile.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct ProfileLevel {
    /// Geometric height above mean sea level, m.
    pub height_msl_m: f64,
    /// Pressure, Pa.
    pub pressure_pa: Option<f64>,
    /// Temperature, K.
    pub temperature_k: f64,
    /// Relative humidity over liquid water, a fraction; absent where the source gives none
    /// (ERA5 as read, dry air).
    pub relative_humidity: Option<f64>,
    /// Wind speed, m/s.
    pub wind_speed_m_s: Option<f64>,
    /// The direction the wind blows from, degrees clockwise from true north.
    pub wind_from_deg: Option<f64>,
}

/// A level a weather source gave that the profile leaves out.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct DroppedLevel {
    /// Its pressure, Pa, for a forecast's pressure level.
    pub pressure_pa: Option<f64>,
    /// Its line in the answer, for a sounding's row (the header is line 1).
    pub line: Option<usize>,
    /// Why it was left out.
    pub reason: DropReason,
}

/// Why a weather level was left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DropReason {
    /// Its pressure is not below the ground's, or its height not above it: the model's values
    /// under high ground.
    BelowGround,
    /// A value is missing.
    NoData,
    /// A value is out of range.
    OutOfRange,
    /// A sounding's row with the same pressure as its neighbors, not the middle one.
    SamePressure,
    /// A sounding's row not above the last one kept.
    NotAbove,
    /// A level whose height or temperature doesn't fit the levels beside it.
    Thickness,
    /// A reason this build of `hpr` doesn't name.
    Other,
}

impl DropReason {
    /// A few words for the text output.
    pub fn describe(self) -> &'static str {
        match self {
            Self::BelowGround => "below the ground",
            Self::NoData => "a value is missing",
            Self::OutOfRange => "a value is out of range",
            Self::SamePressure => "a repeat of its pressure",
            Self::NotAbove => "not above the row before",
            Self::Thickness => "its height or temperature doesn't fit the levels beside it",
            Self::Other => "another reason",
        }
    }
}

/// `hpr analyze`: a flight log's readings, taken from the log alone, with no design file and no
/// simulation. Heights are meters above the pad, altitudes meters on the height track's own
/// scale (above the logger's zero for its own altitude); times are seconds on the log's clock.
/// Each reading states the bound its error stays within.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Analyze {
    /// What kind of result this is: every reading is measured, from the log.
    pub kind: crate::trust::Kind,
    /// The trust note the text form ends with: what the readings are, what they were checked
    /// against, and what to go by instead (decision record ADR-213).
    pub trust: String,
    /// The log read.
    pub log: AnalyzedLog,
    /// What the file states about the flight: the logger's own figures, printed beside HPR Sim's
    /// readings and never in place of them.
    pub stated: LoggerStated,
    /// How the readings were taken.
    pub method: AnalyzeMethod,
    /// Liftoff.
    pub liftoff: LogReading<LiftoffReading>,
    /// The highest point.
    pub apogee: LogReading<ApogeeReading>,
    /// The top vertical speed from liftoff to apogee.
    pub max_speed: LogReading<MaxSpeedReading>,
    /// The top acceleration, from the axial accelerometer.
    pub max_acceleration: LogReading<MaxAccelerationReading>,
    /// Burnout, from the axial accelerometer or the speed's peak.
    pub burnout: LogReading<BurnoutReading>,
    /// Landing, and the descent before it.
    pub landing: LogReading<LandingReading>,
    /// The flight time, liftoff to landing.
    pub flight_time: LogReading<FlightTimeReading>,
    /// The descent under the drogue: from apogee to the main's opening.
    pub drogue_descent: LogReading<DescentReading>,
    /// The descent under the main, the canopy the rocket landed under. Its rate is the leg's mean,
    /// withheld as `lands_faster` where the last seconds before landing fell faster than it allows.
    pub main_descent: LogReading<DescentReading>,
    /// The day's air at the pad, from the log's own temperature against the 1976 standard
    /// atmosphere's, and whether the bounds' 15 K allowance for it covers it; `null` where the log
    /// has no temperature, no height above sea level for the pad, a temperature outside −100 to
    /// 100 °C, a column of one value at a unit's zero (0 K, 0 °C or 0 °F: no sensor), or the pad
    /// isn't found (issue #1259).
    pub day_air: Option<DayAirReading>,
    /// The apogee height, the top speed and the mean descent rate corrected for the day's air
    /// that `--temperature` gives, each with a 90% interval of its own (issues #1055 and #1061,
    /// decision record ADR-409); `null` without `--temperature`.
    pub known_air: Option<KnownAirReading>,
    /// The altimeter's own temperature from the pad to apogee, and whether it moved further or
    /// faster than the lines at which a research note on public logs asks for a note beside the
    /// apogee (issue #871); `null` where the log has no temperature, one that isn't a sensor's,
    /// or no apogee.
    pub sensor_temperature: Option<SensorTemperatureReading>,
    /// The known issues the readings above meet, in the order of their numbers: where a reading
    /// off the height track or the accelerometer, its bound or its 90% interval is known to lean,
    /// or isn't checked (decision records ADR-417 and ADR-418). Each lists the readings it bears
    /// on. Empty for a log with no reading off its height track or its accelerometer.
    pub reading_issues: Vec<ReadingIssue>,
    /// The smoother's run over every sensor, with its health card (decision record ADR-300).
    pub smoother: SmootherOutcome,
}

/// The altimeter's own temperature from the pad to apogee
/// (`hpr_flightdata::readings::SensorTemperature`).
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SensorTemperatureReading {
    /// The temperature's column, as the file writes it.
    pub column: String,
    /// Its value at the pad, K: the median over the pad's last 5 s, or the sample nearest the
    /// log's start where the log holds no pad.
    pub pad_k: f64,
    /// The temperature furthest from the pad's before apogee, less the pad's, K: positive where
    /// the sensor warmed. A running median over 1 s is taken first.
    pub largest_move_k: f64,
    /// When it read that, s on the log's clock.
    pub largest_move_time_s: f64,
    /// The fastest it changed before apogee, K/s, between samples at least 1 s apart; `null`
    /// where no two lie that far apart.
    pub fastest_rate_k_per_s: Option<f64>,
    /// Whether the move passes 3 K or the rate 1 K/s: the lines at which the research note
    /// behind leaving the sensor's temperature out of the apogee asks for a note.
    pub past_the_lines: bool,
    /// The note the text form prints under the apogee where `past_the_lines` holds; `null`
    /// inside both lines.
    pub note: Option<String>,
}

/// The readings corrected for the day's air the flyer gives. A barometric logger reads heights by
/// the 1976 standard atmosphere; the day's air keeping the standard's lapse through the pad's
/// temperature, a height above the pad is the logged one times the pad's temperature over the
/// standard's at the pad's pressure altitude, turned to geometric height. Each interval is fitted
/// on synthetic flights with the thermometer's error and the real air's lapse drawn.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct KnownAirReading {
    /// The pad's temperature given, K.
    pub pad_temperature_k: f64,
    /// The pad's pressure altitude, m above sea level.
    pub pad_pressure_altitude_m: f64,
    /// Where that came from.
    pub pad_altitude_from: PadAltitudeSource,
    /// The standard atmosphere's temperature at the pad's pressure altitude, K.
    pub pad_standard_temperature_k: f64,
    /// The pad's temperature less the standard's, K: positive on a warm day, which the logger's
    /// heights, speeds and rates read low.
    pub offset_k: f64,
    /// The heights' factor before the turn to geometric height: the pad's temperature over the
    /// standard's.
    pub factor: f64,
    /// The apogee's height above the pad, m.
    pub apogee_height_m: CorrectedReading,
    /// The top vertical speed, m/s.
    pub top_speed_m_s: CorrectedReading,
    /// The mean descent rate from apogee to landing, m/s.
    pub descent_rate_m_s: CorrectedReading,
    /// The known issues the corrected readings meet, in the order of their numbers: where one of
    /// them or its interval is known to lean, or isn't checked. Empty when nothing is corrected.
    pub issues: Vec<ReadingIssue>,
}

/// A known issue a number read from a log, fitted to one or compared with one meets: the
/// readings' own (`hpr_flightdata::readings::ReadingsIssue`), the readings corrected for the
/// day's air (`hpr_flightdata::readings::KnownAirIssue`), the
/// smoother's (`hpr_flightdata::smoother::SmootherIssue`), a fit's (`hpr::fit::FitIssue`) or a
/// comparison's (`hpr_forensics::residuals::ComparisonIssue`).
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ReadingIssue {
    /// The issue's number on GitHub.
    pub issue: u32,
    /// What it means for the numbers beside it, starting `issue #<number>: `.
    pub message: String,
    /// The issue's page.
    pub url: String,
    /// The readings it bears on, for an issue of a log's readings
    /// (`hpr_flightdata::readings::ReadingsIssue`): those the surface prints that meet it. Left
    /// out for the other kinds, which bear on the one result they are listed under.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bears_on: Vec<ReadingPart>,
}

/// A part of a log's readings a known issue bears on (`hpr_flightdata::readings::Part`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReadingPart {
    /// Liftoff's time and its bound.
    Liftoff,
    /// Liftoff's 90% interval.
    LiftoffInterval,
    /// The apogee's height and its bound.
    ApogeeHeight,
    /// The apogee height's 90% interval.
    ApogeeHeightInterval,
    /// The apogee's time and its bound.
    ApogeeTime,
    /// The apogee time's 90% interval.
    ApogeeTimeInterval,
    /// The top speed, its bound and its 90% interval.
    TopSpeed,
    /// The top acceleration and its bound.
    TopAcceleration,
    /// The top acceleration's 90% interval.
    TopAccelerationInterval,
    /// A clipped top acceleration's lower end.
    TopAccelerationLowerEnd,
    /// Burnout's time and its bound, and the burn's length after liftoff.
    Burnout,
    /// Burnout's 90% interval.
    BurnoutInterval,
    /// A burnout floor's lower end.
    BurnoutLowerEnd,
    /// Landing's time and its bound.
    Landing,
    /// Landing's 90% interval.
    LandingInterval,
    /// The mean descent rate from apogee to landing, its bound and its 90% interval.
    DescentRate,
    /// The flight time and its bound.
    FlightTime,
    /// The flight time's 90% interval.
    FlightTimeInterval,
    /// The drogue's descent rate, its bound and its 90% interval.
    DrogueRate,
    /// The main's opening: its time, its bound, its 90% interval and its height.
    MainOpening,
    /// The main's descent rate, its bound and its 90% interval.
    MainRate,
    /// A part this build of `hpr` doesn't name.
    Other,
}

/// Where a correction's pad pressure altitude came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PadAltitudeSource {
    /// The log's pressure over the pad, by the standard atmosphere.
    LogPressure,
    /// The log's barometric altitude above sea level over the pad.
    LogAltitudeMsl,
    /// The pad's pressure `--pressure` gave, by the standard atmosphere.
    GivenPressure,
}

/// A reading corrected for the day's air, or why it isn't.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum CorrectedReading {
    /// The corrected value with its 90% interval.
    Read(CorrectedValue),
    /// Not corrected.
    Uncorrected(UncorrectedReading),
}

/// A corrected value.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct CorrectedValue {
    /// The value, in the reading's unit.
    pub value: f64,
    /// Its 90% interval: on the synthetic flights, with the air's errors drawn, the truth lay
    /// below it about 5% of the time and above it about 5%.
    pub interval: ReadingInterval,
}

/// Why a reading isn't corrected.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct UncorrectedReading {
    /// The reason, as a code.
    pub reason: UncorrectedReason,
}

/// Why a reading isn't corrected, as a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UncorrectedReason {
    /// The log withheld the reading, or read it only as a floor: nothing to correct.
    NotRead,
    /// The flight's top, as logged or corrected, passes the standard's tropopause, 11 km of
    /// pressure altitude, above which the formula's lapse doesn't hold.
    AboveTropopause,
    /// The corrected top speed reaches 227.7 m/s, where the barometer's port may read the
    /// transonic flow over the nose.
    Transonic,
}

/// The day's air at the pad. By the hypsometric equation a barometric height, speed or rate of
/// descent read by the standard atmosphere is off by about `ΔT/T` of itself; each bound allows
/// 15 K of it. The log's temperature channel may be the electronics bay's rather than the air's, so the
/// bounds stay as they are and the text prints a note beside each such reading when `covered` is
/// false.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct DayAirReading {
    /// The log's temperature at the pad, K: the median of its samples over the span the pad was
    /// read from.
    pub pad_temperature_k: f64,
    /// The temperature channel it came from, as the file names it.
    pub temperature_column: String,
    /// The pad's height above sea level, m.
    pub pad_height_msl_m: f64,
    /// Where that height came from.
    pub pad_height_from: PadHeightSource,
    /// The standard atmosphere's temperature at the pad's height, K.
    pub pad_standard_temperature_k: f64,
    /// The log's temperature less the standard's, K: positive on a hot day, which reads
    /// barometric heights, speeds and rates low.
    pub offset_k: f64,
    /// Whether the bounds' allowance for the day's air, 15 K, covers the offset.
    pub covered: bool,
    /// The standard temperature the share is taken at, K: at the apogee's height above sea level,
    /// or the standard's coldest, 216.65 K, with no apogee read or an apogee that is only a floor.
    pub top_standard_temperature_k: f64,
    /// The share the day's air may move a barometric height, speed or rate by, `|ΔT| / T`: up
    /// from the reading on a hot day, down on a cold one. The bounds allow 15/216.65 = 6.92%.
    pub share: f64,
}

/// Where the pad's height above sea level came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PadHeightSource {
    /// A pressure channel over the pad's span, turned into a height by the standard atmosphere.
    Pressure,
    /// A barometric altitude channel above sea level.
    AltitudeMsl,
    /// The ground elevation the logger states.
    StatedGroundElevation,
    /// A source this build of `hpr` doesn't name.
    Other,
}

/// What the smoother made of the log.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum SmootherOutcome {
    /// Smoothed.
    Read(Box<SmootherReading>),
    /// Not smoothed.
    Withheld(hpr::hpr_flightdata::smoother::Withheld),
}

/// The smoothed flight at apogee and how each sensor fared. The whole track is in Python's
/// `FlightLog.smoothed()`.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct SmootherReading {
    /// The smoothed apogee: when the smoothed height after liftoff is highest, s on the log's
    /// clock.
    pub apogee_time_s: f64,
    /// The smoothed height there, m above the pad, or on an assumed pad above the readings' zero.
    pub apogee_height_m: f64,
    /// Its standard error, m: on a floor, about the track's top and not the rocket's.
    pub apogee_height_sd_m: f64,
    /// Its 90% interval, m: the height ± 1.645 standard errors. It tends wide on the synthetic
    /// flights, where 94% to 99% of truths lie inside; the reading's own interval is the calibrated
    /// one. `null` when the height is a floor.
    pub apogee_height_interval_m: Option<ReadingInterval>,
    /// Whether the log may have ended before the peak, so the height is a floor.
    pub apogee_is_floor: bool,
    /// Liftoff, as the smoother holds it.
    pub liftoff: hpr::hpr_flightdata::smoother::Liftoff,
    /// The health card's figures.
    pub health: hpr::hpr_flightdata::smoother::Health,
    /// The health card as text, one entry a line.
    pub card: Vec<String>,
    /// The known issues the smoothed apogee and its interval meet, in the order of their
    /// numbers: where they are known to lean, or aren't checked.
    pub issues: Vec<ReadingIssue>,
}

/// The log `hpr analyze` read.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct AnalyzedLog {
    /// The file, as given.
    pub path: String,
    /// Its format.
    pub format: hpr::hpr_flightdata::log::LogFormat,
    /// The column mapping file it was read by, as given (`--mapping`); `null` for a log read by
    /// its format's own reader.
    pub mapping: Option<String>,
    /// The record layout file it was read by, as given (`--layout`); `null` for a log read
    /// otherwise.
    pub layout: Option<String>,
    /// The FIP header file it was read under, as given (`--fip-header`); `null` for a log read
    /// otherwise.
    pub fip_header: Option<String>,
    /// The workbook's sheet chosen, from 0 (`--sheet`); `null` for a file that isn't a
    /// workbook, or a workbook read with none chosen, whose one sheet that reads is read and
    /// named in the log's first note.
    pub sheet: Option<usize>,
    /// The dump's recording chosen, from 0 (`--recording`); `null` for a file of one recording.
    pub recording: Option<usize>,
    /// The logger, as the file names it; `unknown` for a log read by a mapping or a layout.
    pub logger: String,
    /// The logger's serial number, as the file states it.
    pub serial_number: Option<String>,
    /// The logger's firmware version, as the file states it.
    pub firmware: Option<String>,
    /// The flight's number in the logger's memory, as the file states it.
    pub flight_number: Option<u32>,
    /// How many samples the primary track holds, the barometric altitude above the pad the
    /// readings are taken from; 0 for a log that has none, such as a table read by a mapping
    /// that marks none.
    pub samples: usize,
    /// The primary track's first sample's time, s; 0 for a log that has none.
    pub first_time_s: f64,
    /// The primary track's last sample's time, s; 0 for a log that has none.
    pub last_time_s: f64,
    /// Every column the log holds, the primary track's among them, in the file's order:
    /// `--record` prints their samples.
    pub channels: Vec<AnalyzedChannel>,
    /// What the reader noticed and worked around, such as a sample count that differs from the
    /// one the file states.
    pub notes: Vec<String>,
}

/// One column of the log `hpr analyze` read.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct AnalyzedChannel {
    /// The column's name, as the file or the mapping writes it.
    pub column: String,
    /// What it measures, which sets its unit: SI, but degrees for angles.
    pub quantity: hpr::hpr_flightdata::log::Quantity,
    /// How many samples it holds, gaps among them.
    pub samples: usize,
}

/// What a flight log states about the flight.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct LoggerStated {
    /// The apogee the logger computed, m above its own zero; `null` if the file states none, or
    /// states something that isn't a height, such as a PerfectFlite's `PWRLOSS`.
    pub apogee_m: Option<f64>,
    /// The launch site's elevation, m above mean sea level, as the logger states it.
    pub ground_elevation_msl_m: Option<f64>,
}

/// How the readings were taken. `source` is `null` for a log with no height track, or one
/// withheld whole as `bad_record`; the other fields but `altitude_resolution_m` are `null` too
/// for a track too short to read, a GNSS track, or one withheld whole for its sampling or its
/// step, but for the interval or the step that withheld it; and `pad_altitude_m` and
/// `pad_bound_m` for one whose start gives no pad, withheld whole as `no_climb`, `short_pad`,
/// `starts_off_the_pad` or `disturbed_pad`.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct AnalyzeMethod {
    /// The height track the readings were taken from.
    pub source: Option<ReadingSource>,
    /// The median interval between the track's samples, s.
    pub sample_interval_s: Option<f64>,
    /// The track's step, m: the format's stated resolution, else the smallest gap between two of
    /// its values; at the pad for a pressure track, whose step in height grows with height.
    pub step_m: Option<f64>,
    /// The running median's span, s: every height and time is read from the altitude after it.
    pub median_window_s: Option<f64>,
    /// How far below its true peak the running median can read a peak bent by gravity alone, m, at the
    /// rate the log samples at about its top.
    pub peak_bound_m: Option<f64>,
    /// The altitude's resolution in the log's format, m: a PerfectFlite writes whole feet.
    pub altitude_resolution_m: f64,
    /// The pad, on the track's own scale, m: the median of the samples on it, or the track's
    /// zero where they hold too little of it.
    pub pad_altitude_m: Option<f64>,
    /// How far the pad may stand from there, m, either way. The readings' bounds hold it already.
    pub pad_bound_m: Option<f64>,
    /// The axial accelerometer the top acceleration and burnout came from; `null` when the log
    /// has none, or none settled.
    pub accelerometer: Option<AnalyzedAccelerometer>,
}

/// `hpr compare`, as JSON: a log against a simulation of it, each residual logged less simulated.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Compare {
    /// What kind of result this is: a measurement set against a model.
    pub kind: crate::trust::Kind,
    /// The trust note the text form ends with.
    pub trust: String,
    /// The log, as given.
    pub log: String,
    /// The logger, as the log names it.
    pub logger: String,
    /// The design's file.
    pub design: String,
    /// The configuration flown.
    pub configuration: String,
    /// The launch site flown from, and where its place came from.
    pub site: CompareSite,
    /// The conditions the simulation the residuals are against flew in: the launch day's where
    /// any are given, else as designed.
    pub flown_in: CompareFlownIn,
    /// How the clocks were lined up: `shared liftoff`.
    pub method: String,
    /// What the log's height stands for, and so how the simulation's is read.
    pub height_read_as: HeightReadAs,
    /// The log's liftoff, s on its own clock.
    pub log_liftoff_s: f64,
    /// The simulated liftoff, as the same reader finds it, s after ignition.
    pub simulated_liftoff_s: f64,
    /// How well the two clocks are lined up, s.
    pub clock_bound_s: f64,
    /// The sample interval the simulated heights were read at, s: the log's median from its liftoff to
    /// its apogee, or its highest sample where no apogee is read, or over its whole track where that
    /// holds no step; held between 0.01 s and the reader's coarsest. A simulated accelerometer is read
    /// every 0.01 s, so that it holds a motor's short peak.
    pub simulated_interval_s: f64,
    /// Whether the residuals run to a landing read from the log, not just to the log's end.
    pub reaches_landing: bool,
    /// The log's samples less the simulated height, m above the pad.
    pub height_m: CompareResiduals,
    /// The smoother's vertical speed less the simulated, m/s, up; or why it is withheld.
    pub speed_m_s: CompareSpeed,
    /// Each reading beside the simulation's.
    pub rows: Vec<CompareRow>,
    /// The figure `--plot` drew, its data and their sidecar; null without `--plot`.
    pub plot: Option<ComparePlot>,
    /// The known issues the simulated flight the residuals are against meets: where HPR Sim's
    /// drag, stability or flight path is known to read wrong, or may, on a flight like this one.
    /// A drag issue's error goes into the simulated side of each residual. Empty for a flight
    /// that meets none.
    pub issues: Vec<SimIssue>,
    /// The known issues the comparison itself meets, where it is known to look closer than the
    /// data support: the log's liftoff read more loosely than the simulation's, and a barometric
    /// reading's interval that is mostly the day's air. Empty for a comparison that meets none.
    pub comparison_issues: Vec<ReadingIssue>,
    /// The known issues the log's readings in `rows` meet, and its liftoff, which sets the clock
    /// the residuals are on: where a reading, its bound or its 90% interval is known to lean, or
    /// isn't checked, as `hpr analyze` warns of them. Each lists the readings it bears on.
    pub reading_issues: Vec<ReadingIssue>,
    /// The known issues the smoothed speeds meet, which the speed's residuals are taken from.
    /// Empty where the smoother is withheld.
    pub speed_issues: Vec<ReadingIssue>,
    /// What to bear in mind in reading them, as the text form's notes say.
    pub notes: Vec<String>,
    /// What the design's or the motor file's reader accepted with a caveat, what the design's
    /// checks found unusual, and what the launch day's profile can't vouch for: a site far from
    /// where it was measured, or a simulated flight that went past one of its ends. As `hpr sim`
    /// gives them.
    pub warnings: Vec<InputWarning>,
}

/// `hpr fit`, as JSON: a design's simulation fitted to its flight's log by least squares, each
/// parameter with its 90% interval, each thing read from the log with where it came from.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Fit {
    /// What kind of result this is: a model fitted to a measurement.
    pub kind: crate::trust::Kind,
    /// The trust note the text form ends with.
    pub trust: String,
    /// The log, as given.
    pub log: String,
    /// The logger, as the log names it.
    pub logger: String,
    /// The design's file.
    pub design: String,
    /// The configuration flown.
    pub configuration: String,
    /// The launch site flown from, and where its place came from.
    pub site: CompareSite,
    /// The conditions the fit's flights flew in, but for the wind, which the fit moves: the
    /// launch day's where any are given, else as designed.
    pub flown_in: CompareFlownIn,
    /// What the log's height stands for, and so how each simulated flight's is read.
    pub height_read_as: HeightReadAs,
    /// What the fit read from the log, each with its source and provenance.
    pub readings: FitReadings,
    /// Each parameter, in the fit's order: the drag scale, the impulse scale, the burn time's
    /// scale, the wind toward the east and the north, and the structure's mass scale.
    pub parameters: Vec<FitParameter>,
    /// The heights' residual's RMS, m: the log's height less the fitted flight's, over the bins
    /// read.
    pub rms_m: f64,
    /// That residual as a share of the spread of the heights read.
    pub misfit_share: f64,
    /// Whether the fit ended where no step lowered its misfit further.
    pub converged: bool,
    /// The log's clock at the simulation's zero, s.
    pub clock_offset_s: f64,
    /// What the log's pad reads above the simulation's, m.
    pub height_offset_m: f64,
    /// Simulations flown for the fit.
    pub flights_flown: u64,
    /// The apogee of the climb as stated, before the fit, m above the pad: flown as the fit flies
    /// it, with no recovery device opening.
    pub stated_apogee_m: f64,
    /// The apogee of the climb at the fitted parameters, m above the pad, flown the same way;
    /// null if it reaches none.
    pub fitted_apogee_m: Option<f64>,
    /// When that climb reaches its apogee, s after ignition.
    pub fitted_apogee_time_s: Option<f64>,
    /// The top Mach number of the flight at the fitted parameters, flown to the ground with the
    /// design's recovery: the Mach number its warnings speak of.
    pub fitted_max_mach: Option<f64>,
    /// A second answer in the wind that fits the log better than the wind in `parameters` and
    /// wasn't taken, as it lies past the 12 m/s the fit's scan of the wind reaches. Null where
    /// the fit found none, as on every log of height alone. Where it is given, the fitted wind
    /// and the scales fitted with it are unsettled.
    pub wind_past_scan: Option<FitWindPastScan>,
    /// The known issues the flight at the fitted parameters meets: where HPR Sim's drag or
    /// stability is known to read wrong on this flight, the fit's numbers take that error in.
    pub issues: Vec<SimIssue>,
    /// The known issues the fit itself meets: where a fitted value or its interval is known to
    /// lean, or isn't checked. Empty for a fit that meets none.
    pub fit_issues: Vec<ReadingIssue>,
    /// The known issues the log's liftoff and apogee in `readings` meet, each read with a bound:
    /// where one is known to lean, or isn't checked, as `hpr analyze` warns of them. Each lists
    /// the readings it bears on.
    pub reading_issues: Vec<ReadingIssue>,
    /// What to bear in mind in reading them, as the text form's notes say.
    pub notes: Vec<String>,
    /// What the design's or the motor file's reader accepted with a caveat, what the design's
    /// checks found unusual, and what the launch day's profile can't vouch for: a site far from
    /// where it was measured, or a fitted flight that went past one of its ends. As `hpr sim`
    /// gives them.
    pub warnings: Vec<InputWarning>,
}

/// What `hpr fit` read from the log.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct FitReadings {
    /// The liftoff the fit's window starts a second before; null for a log that starts in
    /// flight, whose first sample stands for it.
    pub liftoff: Option<FitLiftoff>,
    /// The apogee the window ends at.
    pub apogee: FitApogee,
    /// The heights read.
    pub height_track: FitTrack,
    /// The horizontal track read, east and north of the pad from the log's latitude and
    /// longitude; null for a log of height alone.
    pub horizontal_track: Option<FitTrack>,
}

/// The liftoff a fit's window starts by.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct FitLiftoff {
    /// Its time, s on the log's clock.
    pub time_s: f64,
    /// The bound its error stays within, s.
    pub bound_s: f64,
    /// The track it was read from.
    pub source: ReadingSource,
    /// Whether it was measured or derived.
    pub provenance: ReadingProvenance,
}

/// The apogee a fit's window ends at.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct FitApogee {
    /// Its time, s on the log's clock.
    pub time_s: f64,
    /// The bound the time's error stays within, s.
    pub time_bound_s: f64,
    /// Its height above the pad, m.
    pub height_m: f64,
    /// The bound the height's error stays within, m.
    pub bound_m: f64,
    /// The track it was read from.
    pub source: ReadingSource,
    /// Whether it was measured or derived.
    pub provenance: ReadingProvenance,
}

/// A track of the log a fit read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FitTrack {
    /// The sensor it came from.
    pub source: ReadingSource,
    /// Whether its values were measured or derived.
    pub provenance: ReadingProvenance,
    /// Its quarter-second bins that hold a sample, from a second before liftoff to apogee.
    pub bins: usize,
    /// The bins the fit read: a barometer's at or past Mach 0.8 on the fitted flight are left
    /// out.
    pub bins_read: usize,
}

/// One parameter as `hpr fit` found it.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct FitParameter {
    /// Which parameter.
    pub parameter: FitParameterName,
    /// The fit's value: a factor, or for the wind a speed in m/s.
    pub value: f64,
    /// Its standard error, from the fit's own residuals.
    pub standard_error: f64,
    /// The middle of what the fit was told of it before the log.
    pub stated_mean: f64,
    /// The standard deviation of what the fit was told of it.
    pub stated_sd: f64,
    /// Its least-squares 90% interval; null where none is stated (`no_interval` says why).
    pub interval_90: Option<ReadingInterval>,
    /// Why it states no interval; null where it states one.
    pub no_interval: Option<FitNoInterval>,
    /// The caveat its interval carries; null for an interval that passes its test.
    pub caveat: Option<FitCaveat>,
    /// The range the fit's intervals were tested over: what the synthetic flights drew its true
    /// value from. For a wind component it is the fastest wind drawn, either way.
    pub tested_range: ReadingInterval,
    /// Whether the fitted value lies outside `tested_range`, or for the wind, whether the fitted
    /// wind is faster than the fastest drawn. No test covers the fit's intervals out there, this
    /// parameter's or another's.
    pub outside_tested_range: bool,
}

/// A parameter of the fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FitParameterName {
    /// The factor on the rocket's zero-lift drag.
    DragScale,
    /// The factor on the motor's total impulse.
    ImpulseScale,
    /// The factor on the motor's burn time: moved by the fit, not asked of it.
    BurnTimeScale,
    /// The constant wind's speed toward the east, m/s.
    WindEastMS,
    /// The constant wind's speed toward the north, m/s.
    WindNorthMS,
    /// The factor on the structure's mass: the rocket without its motors.
    MassScale,
}

/// Why a fitted parameter states no 90% interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FitNoInterval {
    /// The fit isn't asked for it: the burn time's scale.
    NotAsked,
    /// A log of height alone can't tell the wind.
    HeightAlone,
    /// Its standard error sizes no interval: it isn't a number above zero, or an end of the
    /// interval it gives isn't finite.
    NoStandardError,
}

/// The caveat on a fitted parameter's interval that fails its test on the synthetic flights and
/// is recorded as failing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FitCaveat {
    /// The synthetic flights whose truth lay below the interval, as recorded.
    pub below: u64,
    /// The flights counted: the set's, or for a wind those of the logger with a track.
    pub flights: u64,
    /// How many a 90% interval is meant to leave below it.
    pub meant: u64,
    /// The caveat in sentences, with which way the interval errs.
    pub message: String,
}

/// A second answer in the wind that `hpr fit` found on a log with a track and didn't take: a
/// search that ended past the reach of the fit's scan of the wind, at a lower misfit than the
/// answer the fit gives.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct FitWindPastScan {
    /// The wind the search ended at, toward the east, m/s.
    pub wind_east_m_s: f64,
    /// The wind the search ended at, toward the north, m/s.
    pub wind_north_m_s: f64,
    /// That wind's speed, m/s.
    pub speed_m_s: f64,
    /// The way that wind blows from, degrees clockwise from north.
    pub from_deg: f64,
    /// Its misfit, the fit's χ² at its last pass.
    pub chi2: f64,
    /// The χ² there of the answer the fit gives, which is higher.
    pub standing_chi2: f64,
    /// The notice in sentences, with what to do about it.
    pub message: String,
}

/// The launch site `hpr compare` flies from.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct CompareSite {
    /// Latitude, degrees north.
    pub latitude_deg: f64,
    /// Longitude, degrees east.
    pub longitude_deg: f64,
    /// Height above sea level, m, as given.
    pub elevation_m: f64,
    /// Where the latitude and longitude came from.
    pub from: SiteFrom,
}

/// Where a comparison's site came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SiteFrom {
    /// `--latitude` or `--longitude` gave it.
    Given,
    /// The median of the log's last GNSS fixes before liftoff.
    LogFixesBeforeLiftoff,
    /// The log's first GNSS fix: it holds none before liftoff.
    LogFirstFix,
    /// Neither: no site was given and the log holds no GNSS fix, so 0° N, 0° E.
    Default,
}

/// The conditions a comparison's simulation flew in.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct CompareFlownIn {
    /// As designed, or on the launch day.
    pub conditions: CompareConditions,
    /// Where the air and wind came from, in words: the weather source, its time, place and
    /// credit, or the values entered.
    pub detail: String,
}

/// As designed, or on the launch day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompareConditions {
    /// The 1976 standard atmosphere and no wind, at the site.
    AsDesigned,
    /// The launch day's air and wind: from Open-Meteo's archive, a weather profile, or values
    /// entered.
    LaunchDay,
}

/// The files `hpr compare --plot` writes.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ComparePlot {
    /// The figure, an SVG file.
    pub path: String,
    /// The figure's data, a CSV file beside it.
    pub data: String,
    /// The data's sidecar: the program that wrote them, and the trust note.
    pub meta: String,
    /// The data's rows.
    pub rows: usize,
}

/// What a log's height stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HeightReadAs {
    /// A barometer's reading: the standard atmosphere's altitude of the pressure, less the pad's.
    Barometer,
    /// A height climbed: a GNSS receiver's, or the accelerometer's integral.
    HeightClimbed,
}

/// The speed's residuals, which need the smoother.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum CompareSpeed {
    /// The smoother's speed less the simulated.
    Read(CompareResiduals),
    /// Why the smoother gives no speed.
    Withheld {
        /// The reason in words, with the log's own numbers.
        detail: String,
    },
}

/// One quantity's residuals, from liftoff to the log's landing or its end.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct CompareResiduals {
    /// How they fall, by phase.
    pub phases: Vec<ComparePhase>,
    /// The log's samples after the simulated flight had ended: compared with nothing.
    pub past_simulation: usize,
    /// Each sample's.
    pub points: Vec<ComparePoint>,
}

/// A part of the flight, on the log's readings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ResidualPhase {
    /// Liftoff to the log's burnout.
    Boost,
    /// The log's burnout to its apogee.
    Coast,
    /// Liftoff to the log's apogee, where its burnout isn't read.
    Ascent,
    /// The log's apogee to its landing, or its end.
    Descent,
    /// The whole log after liftoff, where its apogee isn't read whole.
    Flight,
}

/// How a phase's residuals fall.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct ComparePhase {
    /// Which part of the flight.
    pub phase: ResidualPhase,
    /// When it starts, s after the log's liftoff.
    pub start_s: f64,
    /// When it ends, s after the log's liftoff.
    pub end_s: f64,
    /// How many samples it compares.
    pub samples: usize,
    /// The mean residual, with its sign.
    pub mean: f64,
    /// The root mean square residual.
    pub rms: f64,
    /// The residual of largest size, with its sign.
    pub largest: f64,
    /// When that residual falls, s after the log's liftoff.
    pub largest_at_s: f64,
}

/// One sample's residual.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct ComparePoint {
    /// When it falls, s after the log's liftoff.
    pub time_after_liftoff_s: f64,
    /// The log's value.
    pub logged: f64,
    /// The log's standard error on it; null for a raw sample, which states none.
    pub logged_sd: Option<f64>,
    /// The simulation's value, read as the log's sensor would read it.
    pub simulated: f64,
    /// Logged less simulated.
    pub residual: f64,
}

/// One reading beside the simulation's.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct CompareRow {
    /// Which reading.
    pub what: TimelineWhat,
    /// The log's, with its bound, 90% interval, source and provenance.
    pub logged: TimelineCell,
    /// The same reader's reading of the simulated flight: no source or provenance, as it wasn't
    /// measured.
    pub simulated: TimelineCell,
    /// Logged less simulated; null if either is withheld or is a floor.
    pub logged_minus_simulated: Option<f64>,
}

/// `hpr analyze` with more than one log, as JSON: the logs on one timeline, side by side, never
/// averaged.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct AnalyzeTogether {
    /// What kind of result this is: every reading is measured, from a log.
    pub kind: crate::trust::Kind,
    /// The trust note the text form ends with.
    pub trust: String,
    /// How the clocks were lined up: `shared liftoff`.
    pub method: String,
    /// What the logs recorded.
    pub flew: TimelineFlew,
    /// Each log as `hpr analyze` reads it alone, in the order given.
    pub logs: Vec<Analyze>,
    /// Each log after the first against the first.
    pub offsets: Vec<LogReading<ClockOffset>>,
    /// The readings across the logs.
    pub rows: Vec<TimelineRow>,
}

/// What the logs on a timeline recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TimelineFlew {
    /// One airframe: each row reports its spread.
    OneAirframe,
    /// One logger to a stage: no spread, the readings being of different bodies.
    Stages,
}

/// One log's clock against the first's.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct ClockOffset {
    /// This log's clock less the first log's at one instant, s.
    pub offset_s: f64,
    /// The bound on its error, s: the sum of the two liftoffs' bounds.
    pub bound_s: f64,
    /// What of the bound the interval leaves out, s: the two liftoffs'.
    pub unfitted_s: f64,
    /// Its 90% interval, s.
    pub interval_s: Option<ReadingInterval>,
}

/// One reading across the logs.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct TimelineRow {
    /// Which reading.
    pub what: TimelineWhat,
    /// Each log's, in the order given.
    pub cells: Vec<TimelineCell>,
    /// The largest less the least, in the reading's unit: a description, not a check. Null for
    /// fewer than two logs reading it whole, and for stages.
    pub spread: Option<f64>,
}

/// A reading on a timeline. Heights are m above each log's own pad, speeds m/s, accelerations
/// m/s², times s after each log's liftoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TimelineWhat {
    /// Apogee's height.
    ApogeeHeight,
    /// Apogee's time.
    ApogeeTime,
    /// The smoother's apogee height.
    SmoothedApogee,
    /// The top vertical speed.
    TopSpeed,
    /// The top acceleration.
    TopAcceleration,
    /// Burnout.
    Burnout,
    /// The flight time, liftoff to landing.
    FlightTime,
    /// The rate of descent under the drogue.
    DrogueRate,
    /// The main's opening's height.
    MainOpening,
    /// The rate of descent under the main.
    MainRate,
}

/// One log's cell in a row.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum TimelineCell {
    /// What the log read.
    Read {
        /// The reading.
        value: f64,
        /// The bound on its error; null where the reading states none.
        bound: Option<f64>,
        /// Its 90% interval; null where the log's own section holds it.
        interval: Option<ReadingInterval>,
        /// Whether the true value may lie any amount above it.
        is_floor: bool,
        /// The track it came from; null for the smoother's fused apogee.
        source: Option<ReadingSource>,
        /// Measured, derived or clipped; null for the smoother's fused apogee.
        provenance: Option<ReadingProvenance>,
    },
    /// Why it read nothing.
    Withheld {
        /// The reason in words, with the log's own numbers.
        detail: String,
    },
}

/// A reading, or why the log can't support it.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum LogReading<T> {
    /// The reading.
    Read(T),
    /// The log can't support the reading.
    Withheld(WithheldReading),
}

/// Why a reading was withheld.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct WithheldReading {
    /// The reason, as a code.
    pub reason: WithheldReason,
    /// The reason in words, with the log's own numbers.
    pub detail: String,
}

/// The reason a reading was withheld.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WithheldReason {
    /// The height track has fewer than three samples.
    TooShort,
    /// The track never climbs 3 m above the pad, or the liftoff allowance and a step if that is
    /// higher; or, for landing, falls too little past its step and noise to time the descent.
    NoClimb,
    /// A track whose heights are above the pad only by a mapping's or a column's word starts
    /// more than 19.9 m from its zero, more than the weather and the noise move a zero in an hour
    /// on the pad: the log didn't start on the pad, or its heights aren't above the pad, as an
    /// altitude above sea level mapped as one above the ground reads.
    StartsOffThePad,
    /// The log ends before the rocket is seen to land.
    EndsBeforeLanding,
    /// The track reaches the ground sooner than a fall from rest at apogee in vacuum could.
    FasterThanFreeFall,
    /// The top speed is above 4,000 m/s.
    ImplausibleSpeed,
    /// The climb's speed swings negative by more than 20% of its top.
    NoisySpeed,
    /// The log has no accelerometer.
    NoAccelerometer,
    /// The reading needs another, which was withheld.
    Needs,
    /// The record breaks what every reader guarantees; only a record built by hand can.
    BadRecord,
    /// The samples come more often than 500 a second, faster than the bounds were checked at.
    SampledTooFast,
    /// The log holds no altitude, pressure or GNSS altitude.
    NoHeightTrack,
    /// The log's only height doesn't say whether a barometer or a GNSS receiver measured it.
    UnstatedSensor,
    /// The track is sampled more slowly than the readings were checked at, 2 s between samples,
    /// or, for the top speed, too slowly for its fit.
    SampledTooSlowly,
    /// The track moves in steps coarser than the readings were checked at: 10 m, or 100 Pa.
    StepTooCoarse,
    /// The climb reaches Mach 0.8 in the coldest air the bounds allow, where the barometer's port
    /// may read the transonic flow over the nose.
    Transonic,
    /// The only height is a GNSS receiver's, whose filter lags a climb and overshoots its top.
    ReceiverLag,
    /// The only height is a GNSS receiver's, whose fix drops out or lags at liftoff.
    ReceiverDropout,
    /// The track loses no more than its noise and step in the 4 s before its top: its clock is
    /// in another unit, such as milliseconds read as seconds, its top isn't a coast's, or it
    /// isn't a height.
    SlowerThanFreeCoast,
    /// The log's first samples can't rule out a rocket already more than 2 m up when it starts:
    /// it starts after liftoff, as a logger that records from launch writes its zero and then the
    /// climb, or holds too little of the pad to tell liftoff by. A track above the logger's own
    /// zero, or one a mapping or a header calls above the ground, still gives its heights from
    /// that zero, with the zero's possible error in their bounds.
    ShortPad,
    /// The height track's clock doesn't increase, so no time can be read off it.
    ClockOutOfOrder,
    /// The track falls past its noise and step below a peak in the 4 s before its top, then
    /// climbs to it: a coast doesn't, and a disturbance after apogee, such as a deployment's, does,
    /// so which is the apogee can't be told.
    DisturbedTop,
    /// The track falls below its start before the climb, then climbs from the fall without
    /// resting again: a disturbance on the pad, such as a pressure pulse at ignition. The top
    /// speed is withheld, and liftoff where no sample before the fall is on the pad; every reading
    /// is withheld when the track has no zero and too little pad before the fall.
    DisturbedPad,
    /// The log's accelerometers don't say which lies along the rocket's axis, such as a board's
    /// three axes: the top acceleration and a burnout from the accelerometer need the axial one.
    AxisUnstated,
    /// The axial accelerometer's readings may or may not hold gravity's 1 g, and none of its
    /// family, its pad and its coast to apogee settles which, or they disagree.
    GravityUnstated,
    /// Which way up the axial accelerometer reads isn't settled, or it shows no thrust. Of its
    /// three witnesses, each on the trace as written, none says or two disagree: the pad (about
    /// 1 g nose up, about −1 g nose down), the coast to apogee (−0.75 g or less nose up, 0.75 g
    /// or more nose down) and the thrust (its first span past 2 g to hold there for 0.5 s,
    /// unless a span the other way comes first). Or, turned as they settle and gravity put back,
    /// it never reads past 2 g from liftoff's earliest time to apogee.
    DirectionUnstated,
    /// The descent shows no drogue's leg: at the ground's density its rate never passes the
    /// main's mark, 1.6 times its rate near the ground or 3 m/s more if that is more, in the 2 s
    /// before the main's leg, or the descent before that leg isn't, on median, 1.4 times that
    /// rate. The rocket came down under one canopy, or under a drogue no faster than the mark,
    /// which reads as one: the main's descent is then the whole descent's, from apogee. There is
    /// no drogue's.
    OneCanopy,
    /// A leg of the descent loses too little height, under 3 m or a tenth of its top's height,
    /// for its rate to be read.
    ShortLeg,
    /// The track holds no height across a gap that could have moved the reading by more than its
    /// bound: samples lost, blank cells, or a clock that jumped on. Or its sensor stays at one height
    /// through the top, in the climb or on the way down, at the end of its range or stuck, or the log holds none of the
    /// climb. The gap is beside the track's
    /// top or the speed's peak, or a motor burned in it elsewhere in the climb; or it may hold
    /// liftoff, landing or the main's opening, or moves a descent rate or the flight time. For
    /// burnout and the top acceleration, it may be a gap in the accelerometer's own samples that the
    /// motor may have burned in.
    TrackGap,
    /// The track comes back within the pad's allowance long after it stopped falling: the rocket
    /// came down on ground above the pad, or the barometer drifted, and when can't be told.
    DownAboveThePad,
    /// The last seconds before landing fell faster than the main's leg does on the whole, past its
    /// bound: a canopy that failed or tangled on the way down, or rising air that held the rocket up
    /// before. The leg's mean is no landing speed,
    /// and the reason gives the rate of those seconds.
    LandsFaster,
    /// A reason this build of `hpr` doesn't name.
    Other,
}

/// The height track a reading came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReadingSource {
    /// The logger's own barometric altitude, the record's primary track.
    Barometer,
    /// A pressure channel, turned into a height by the 1976 standard atmosphere.
    Pressure,
    /// A barometric altitude kept in a channel, above the pad or above sea level.
    AltitudeChannel,
    /// A GNSS receiver's altitude: no reading is taken from it.
    Gnss,
    /// The accelerometer along the rocket's axis.
    Accelerometer,
    /// A source this build of `hpr` doesn't name.
    Other,
}

/// Whether a reading was measured on the track, derived from it, or clipped by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReadingProvenance {
    /// A time or height read off the filtered track.
    Measured,
    /// Worked out from the track, such as a speed from its slope.
    Derived,
    /// Measured, but at the sensor's range, so the true value may lie beyond it.
    Clipped,
    /// A provenance this build of `hpr` doesn't name.
    Other,
}

/// Why a top acceleration is clipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReadingClip {
    /// It reaches the part's range as its family states it, within two steps and 0.25 g: the
    /// part read no more.
    Range,
    /// It holds flat at its top, as a part that clipped holds it, short of any range the family
    /// states or with none stated: the part may have clipped, at a range other than the one
    /// stated.
    Flat,
    /// A cause this build of `hpr` doesn't name.
    Other,
}

/// Whether an accelerometer's readings hold gravity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AccelerometerGravity {
    /// They hold it: the part reads +1 g standing on the pad.
    In,
    /// They were written with it taken out: the part reads 0 on the pad.
    Out,
    /// A word this build of `hpr` doesn't name.
    Other,
}

/// How an accelerometer's gravity was settled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GravitySettledBy {
    /// By its family's word, which its pad and its coast agree with where they say.
    Family,
    /// By its pad, which reads near 1 g or near 0, where its family doesn't say; its coast, where
    /// it says, agrees.
    Pad,
    /// By its coast to apogee, which reads near 0 or near −1 g, where neither its family nor its
    /// pad says.
    Coast,
    /// A way this build of `hpr` doesn't name.
    Other,
}

/// How a reading was read off the track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReadingMethod {
    /// The last sample before apogee within the pad's allowance.
    LastOnThePad,
    /// The filtered track's highest value, at the middle of the run that holds it.
    HighestFiltered,
    /// The steepest least-squares slope of the filtered track over 0.5 s.
    SteepestSlope,
    /// The first sample after apogee back within the pad's allowance that stays down for 1 s.
    BackOnThePad,
    /// The axial accelerometer's highest reading before apogee.
    HighestReading,
    /// The first sample next to the axial accelerometer's least reading after it falls below
    /// zero: the end of the thrust's fall.
    LeastAfterThrust,
    /// The top speed's time, a floor: burnout came no sooner than it less its bound.
    SpeedPeak,
    /// Landing's time less liftoff's.
    LiftoffToLanding,
    /// The height a leg of the descent loses over the time it takes.
    LegChord,
    /// A method this build of `hpr` doesn't name.
    Other,
}

/// Liftoff.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct LiftoffReading {
    /// The last sample before apogee within the pad's allowance, s.
    pub time_s: f64,
    /// The bound on its error, s.
    pub bound_s: f64,
    /// What of the bound the interval leaves out, s, as no synthetic log calls for it: noise that
    /// swings as the rocket leaves, and a pad that drifted.
    pub unfitted_s: f64,
    /// Its 90% interval, s.
    pub interval_s: Option<ReadingInterval>,
    /// Where it came from.
    pub source: ReadingSource,
    /// Measured on the track.
    pub provenance: ReadingProvenance,
    /// How it was read.
    pub method: ReadingMethod,
}

/// The highest point.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct ApogeeReading {
    /// When, s.
    pub time_s: f64,
    /// When, s after liftoff; `null` when liftoff is withheld, or when the log's clock may have
    /// jumped in a gap between them.
    pub time_after_liftoff_s: Option<f64>,
    /// The bound on the time's error, s.
    pub time_bound_s: f64,
    /// The time's 90% interval, s; `null` when the height is a floor.
    pub time_interval_s: Option<ReadingInterval>,
    /// The height above the pad, m.
    pub height_m: f64,
    /// The bound on the height's error, m: most of it the day's air, which moves a barometric
    /// height by up to 6.9% of itself.
    pub bound_m: f64,
    /// The height's 90% interval, m above the pad; `null` when the height is a floor.
    pub height_interval_m: Option<ReadingInterval>,
    /// The filtered track there, on its own scale, m.
    pub altitude_m: f64,
    /// Whether the log may have ended before the peak, so the height is a floor.
    pub is_floor: bool,
    /// The highest sample the track holds before the filter: above the apogee when the median
    /// set a pulse aside.
    pub highest_sample: HighestSample,
    /// Where it came from.
    pub source: ReadingSource,
    /// Measured on the track.
    pub provenance: ReadingProvenance,
    /// How it was read.
    pub method: ReadingMethod,
}

/// A reading's 90% interval: on the synthetic flights, the truth lay below `low` about 5% of the
/// time and above `high` about 5% (`hpr_flightdata::readings::interval`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct ReadingInterval {
    /// Its lower end, in the reading's unit.
    pub low: f64,
    /// Its upper end, in the reading's unit.
    pub high: f64,
}

/// The highest sample of the track.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct HighestSample {
    /// When, s.
    pub time_s: f64,
    /// The track's value, on its own scale, m.
    pub altitude_m: f64,
}

/// The top vertical speed from liftoff to apogee, derived from the height track.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct MaxSpeedReading {
    /// The speed, m/s, up.
    pub speed_m_s: f64,
    /// The bound on its error, m/s.
    pub bound_m_s: f64,
    /// Its 90% interval, m/s; `null` on a floor.
    pub interval_m_s: Option<ReadingInterval>,
    /// Whether the log may have ended on the climb, so the rocket may have gone faster.
    pub is_floor: bool,
    /// When, s.
    pub time_s: f64,
    /// The height above the pad then, m.
    pub height_m: f64,
    /// Where it came from.
    pub source: ReadingSource,
    /// Derived from the track.
    pub provenance: ReadingProvenance,
    /// How it was read.
    pub method: ReadingMethod,
}

/// The top acceleration, from the axial accelerometer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct MaxAccelerationReading {
    /// The acceleration, m/s², along the rocket's axis as an accelerometer reads it: +1 g
    /// standing on the pad, the thrust less the drag over the mass in the climb; less 9.81 m/s²,
    /// the rocket's own acceleration up on a vertical climb.
    pub acceleration_m_s2: f64,
    /// The bound on its error, m/s². When it is clipped, the true top is no lower than the
    /// reading less the bound, and may be higher by any amount.
    pub bound_m_s2: f64,
    /// Its 90% interval, m/s²; `null` on a floor.
    pub interval_m_s2: Option<ReadingInterval>,
    /// A clipped top's lower end, m/s²: the figure the truth lay above in about 19 of 20 of the
    /// tops the part's own scale error could carry to the clip. `null` where it isn't clipped.
    pub lower_end_m_s2: Option<f64>,
    /// When, s on the accelerometer's clock.
    pub time_s: f64,
    /// The range of the part its family states, m/s²; `null` where it doesn't.
    pub range_m_s2: Option<f64>,
    /// Whether the top is a floor: no lower than the reading less its bound, and maybe higher by
    /// any amount. A clipped top is, and so is one whose thrust the accelerometer shows no end to,
    /// never falling through zero on the channel before apogee, and one whose burn it sampled less
    /// often than about 100 times a second, as a motor's peak can lie between two samples: those are
    /// measured, their `clip` `null`.
    pub is_floor: bool,
    /// Whether the accelerometer holds the thrust only in part: with no start to it, no end, or a gap
    /// in it. The top is then a floor, whatever else makes it one.
    pub thrust_in_part: bool,
    /// The interval between the accelerometer's samples over the burn, s: the median or the mean,
    /// whichever is longer, or a slower part's where two long steps follow one another or they cover
    /// more than a tenth of the burn. Past 0.0105 the top is a floor.
    pub burn_interval_s: f64,
    /// Why it is clipped: at the part's stated range, or held flat at its top below it or with
    /// no range stated; `null` where it isn't.
    pub clip: Option<ReadingClip>,
    /// The accelerometer.
    pub source: ReadingSource,
    /// Clipped where `clip` says why; otherwise measured.
    pub provenance: ReadingProvenance,
    /// How it was read.
    pub method: ReadingMethod,
}

/// Burnout: when the motor stopped pushing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct BurnoutReading {
    /// When, s on the clock of the track it came from.
    pub time_s: f64,
    /// The bound on its error, s.
    pub bound_s: f64,
    /// Its 90% interval, s; `null` on a floor.
    pub interval_s: Option<ReadingInterval>,
    /// A floor's lower end, s: the time burnout came after in about 19 of 20 synthetic flights.
    /// `null` where it isn't a floor.
    pub lower_end_s: Option<f64>,
    /// When, s after liftoff: the burn's length; `null` when liftoff is withheld, or when the log's
    /// clock may have jumped in a gap between them.
    pub time_after_liftoff_s: Option<f64>,
    /// Whether the time is a floor: burnout came no sooner than it, less its bound, and may
    /// have come later by any amount. A burnout from the speed's peak is.
    pub is_floor: bool,
    /// The accelerometer, or the height track the speed came from.
    pub source: ReadingSource,
    /// Measured from the accelerometer; derived from the speed's peak.
    pub provenance: ReadingProvenance,
    /// How it was read.
    pub method: ReadingMethod,
}

/// The flight time, liftoff to landing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct FlightTimeReading {
    /// From liftoff to landing, s.
    pub time_s: f64,
    /// The bound on its error, s: liftoff's and landing's.
    pub bound_s: f64,
    /// What of the bound the interval leaves out, s: liftoff's.
    pub unfitted_s: f64,
    /// Its 90% interval, s.
    pub interval_s: Option<ReadingInterval>,
    /// Where it came from.
    pub source: ReadingSource,
    /// Measured on the track.
    pub provenance: ReadingProvenance,
    /// How it was read.
    pub method: ReadingMethod,
}

/// The descent under one canopy.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct DescentReading {
    /// The mean rate of descent over the leg, m/s, down positive.
    pub rate_m_s: f64,
    /// The bound on its error, m/s.
    pub bound_m_s: f64,
    /// Its 90% interval, m/s.
    pub interval_m_s: Option<ReadingInterval>,
    /// Where the leg starts, s: apogee, or the main's opening.
    pub from_s: f64,
    /// Where it ends, s: the main's opening, or landing.
    pub to_s: f64,
    /// The height at its start, m above the pad.
    pub from_height_m: f64,
    /// The height at its end, m above the pad.
    pub to_height_m: f64,
    /// The main's opening, found back from landing, for the main's leg after a drogue's; `null`
    /// for a drogue's leg or a descent under one canopy.
    pub opening: Option<OpeningReading>,
    /// Where it came from.
    pub source: ReadingSource,
    /// Derived from the heights.
    pub provenance: ReadingProvenance,
    /// How it was read.
    pub method: ReadingMethod,
}

/// The main's opening, found back from landing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct OpeningReading {
    /// When, s: the first sample of the run back from landing whose rate stays near the main's.
    pub time_s: f64,
    /// The bound on its error, s.
    pub bound_s: f64,
    /// Its 90% interval, s.
    pub interval_s: Option<ReadingInterval>,
    /// The height then, m above the pad.
    pub height_m: f64,
    /// Whether that height is a floor: a gap in the heights, or a sensor that stopped, may hide the opening, or the main
    /// opened slowly, so it may have opened any amount higher.
    pub height_is_floor: bool,
}

/// The axial accelerometer the top acceleration and burnout came from.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct AnalyzedAccelerometer {
    /// The channel's column, as the file writes it.
    pub column: String,
    /// Whether its readings hold gravity's 1 g, or were written with it taken out; it is put
    /// back for the readings.
    pub gravity: AccelerometerGravity,
    /// How that was settled.
    pub gravity_by: GravitySettledBy,
    /// Whether its readings were turned over, as a part mounted nose down writes the thrust.
    pub turned_over: bool,
    /// The median interval between its samples, s.
    pub sample_interval_s: f64,
    /// Its step, m/s².
    pub step_m_s2: f64,
    /// How many spans its cleaned trace holds past 2 g from liftoff's earliest time to apogee,
    /// each ending where the trace's running mean next falls through zero: the burns, and the
    /// shocks told from a burn by holding past 2 g for 0.5 s. Past one, a short second burn can be
    /// taken for a shock, or a long shock for a burn
    /// ([#789](https://github.com/nrdptel/fusionspace-eridanus/issues/789)).
    pub spans: usize,
}

/// Landing, and the descent before it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, JsonSchema)]
pub struct LandingReading {
    /// The first sample after apogee back within the pad's allowance that stays down for 1 s,
    /// s: before touchdown by the time the last meters took.
    pub time_s: f64,
    /// The bound on its error, s.
    pub bound_s: f64,
    /// Its 90% interval, s.
    pub interval_s: Option<ReadingInterval>,
    /// From apogee to landing, s.
    pub descent_time_s: f64,
    /// The mean rate of descent from apogee to landing, m/s: the height lost over the time
    /// taken, drogue and main together.
    pub mean_descent_rate_m_s: f64,
    /// The bound on the mean rate's error, m/s.
    pub mean_descent_rate_bound_m_s: f64,
    /// The mean rate's 90% interval, m/s.
    pub mean_descent_rate_interval_m_s: Option<ReadingInterval>,
    /// Where it came from.
    pub source: ReadingSource,
    /// Measured on the track.
    pub provenance: ReadingProvenance,
    /// How it was read.
    pub method: ReadingMethod,
}

/// `hpr completions`: a shell completion script.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Completions {
    /// The shell, such as `bash`.
    pub shell: String,
    /// The script.
    pub script: String,
}

/// What `--json` prints when a command fails.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ErrorDocument {
    /// The failure.
    pub error: ErrorBody,
}

/// A failure.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ErrorBody {
    /// What kind of failure it is; the exit status says the same.
    pub kind: ErrorKind,
    /// What went wrong, for a person.
    pub message: String,
    /// The command that failed; `null` for a usage error, where the command line may name none.
    pub command: Option<String>,
    /// For `not_available`, the milestone that brings the command, such as `M4.2b`.
    pub milestone: Option<String>,
    /// What to do about it, each a sentence a person reads, the most useful last; empty when
    /// there is nothing to suggest. The text output writes each as a `help:` line.
    pub help: Vec<String>,
}

/// What kind of failure an error document reports, with its exit status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// Exit 1: an input was missing, unreadable or refused.
    Input,
    /// Exit 2: the command line was wrong.
    Usage,
    /// Exit 3: the command's milestone hasn't come yet.
    NotAvailable,
}

impl ErrorDocument {
    /// A failure of `kind`.
    pub fn new(
        kind: ErrorKind,
        message: impl Into<String>,
        command: Option<&str>,
        milestone: Option<&str>,
    ) -> Self {
        Self {
            error: ErrorBody {
                kind,
                message: message.into(),
                command: command.map(str::to_owned),
                milestone: milestone.map(str::to_owned),
                help: Vec::new(),
            },
        }
    }

    /// The same failure, with `help`: what to do about it.
    #[must_use]
    pub fn with_help(mut self, help: Vec<String>) -> Self {
        self.error.help = help;
        self
    }
}

/// The JSON Schema of each output, by the file name it is published under: each names the tool.
pub fn schemas() -> Vec<(&'static str, String)> {
    let mut schemas = vec![
        ("motors-list.schema.json", schema::<MotorList>()),
        ("motors-show.schema.json", schema::<MotorShow>()),
        ("motors-search.schema.json", schema::<MotorSearch>()),
        ("motors-fetch.schema.json", schema::<MotorFetch>()),
        ("motors-update.schema.json", schema::<MotorsUpdate>()),
        ("sim.schema.json", schema::<SimFlight>()),
        ("sim-export-meta.schema.json", schema::<ExportMeta>()),
        ("mc.schema.json", schema::<McRun>()),
        ("mc-export-meta.schema.json", schema::<McExportMeta>()),
        ("completions.schema.json", schema::<Completions>()),
        ("convert.schema.json", schema::<Convert>()),
        ("analyze.schema.json", schema::<Analyze>()),
        ("analyze-together.schema.json", schema::<AnalyzeTogether>()),
        ("compare.schema.json", schema::<Compare>()),
        ("fit.schema.json", schema::<Fit>()),
        (
            "analyze-record.schema.json",
            schema::<hpr::hpr_flightdata::log::FlightLog>(),
        ),
        (
            "ghost.schema.json",
            schema::<hpr::hpr_flightdata::ghost::Ghost>(),
        ),
        ("weather.schema.json", schema::<Weather>()),
        ("error.schema.json", schema::<ErrorDocument>()),
    ];
    schemas.sort_by_key(|(name, _)| *name);
    schemas
}

/// The JSON Schema of each file a command reads, `hpr analyze`'s column mapping, record layout
/// and FIP header, by the file name it is published under: a person writes the file, so it names no tool.
pub fn input_schemas() -> Vec<(&'static str, String)> {
    vec![
        (
            "analyze-fip-header.schema.json",
            input_schema::<hpr::hpr_flightdata::custom::FipHeader>(),
        ),
        (
            "analyze-layout.schema.json",
            input_schema::<hpr::hpr_flightdata::custom::Layout>(),
        ),
        (
            "analyze-mapping.schema.json",
            input_schema::<hpr::hpr_flightdata::generic::Mapping>(),
        ),
    ]
}

/// The schema of a file a command reads, as [`schema`] but with no `tool`: a person writes the
/// file, and a key the type doesn't name is refused. A column mapping is an output too, as
/// `hpr analyze --print-mapping` prints it, unstamped so that it reads back.
#[expect(
    clippy::expect_used,
    reason = "a `Schema` is a JSON value with string keys, which always serializes"
)]
fn input_schema<T: JsonSchema>() -> String {
    let schema = schemars::schema_for!(T);
    let text = serde_json::to_string_pretty(&schema).expect("a JSON value serializes");
    format!("{text}\n")
}

/// One type's schema, pretty-printed with a trailing newline.
#[expect(
    clippy::expect_used,
    reason = "a `Schema` is a JSON value with string keys, which always serializes"
)]
fn schema<T: JsonSchema>() -> String {
    let mut schema = schemars::schema_for!(T);
    stamp_schema(&mut schema);
    let text = serde_json::to_string_pretty(&schema).expect("a JSON value serializes");
    format!("{text}\n")
}

/// Adds [`Stamped`]'s `tool` to a document's schema: a required property beside the document's
/// own. On a union, such as `hpr convert`'s, it sits beside the `anyOf`, so every branch has it.
fn stamp_schema(schema: &mut schemars::Schema) {
    let mut tool = schemars::schema_for!(Tool);
    tool.remove("$schema");
    let Some(root) = schema.as_object_mut() else {
        return;
    };
    let properties = root
        .entry("properties")
        .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
    if let Some(properties) = properties.as_object_mut() {
        properties.insert("tool".to_owned(), tool.to_value());
    }
    let required = root
        .entry("required")
        .or_insert_with(|| serde_json::Value::Array(Vec::new()));
    if let Some(required) = required.as_array_mut() {
        required.insert(0, serde_json::Value::from("tool"));
    }
}
