//! The digits a page may quote for each kind of figure (M0.9g4, #966, ADR-389 decision 5).
//!
//! A figure on a page claims half a unit in its last digit, so a figure quoted to more digits
//! than its kind is known to claims more than anyone knows. This check reads every figure in the
//! text of every page of the site's contents (since M0.9g7; a page added to [`HELD_LATER`] or
//! [`HELD_FROM`] would be held later, or in part) and of both READMEs, places each one, and fails
//! three of them:
//!
//! - **a figure of a known kind quoted past it.** [`KINDS`] is the table of kinds, each with its
//!   standard uncertainty and the note that sources it (`docs/research/figure-digits-by-kind.md`
//!   §4 and `docs/research/cg-known-to.md`). The rule is the GUM's ceiling (JCGM 100:2008
//!   §7.2.6, "at most two significant digits" of an uncertainty; the digits note's Rule G): with
//!   `u` the kind's uncertainty in the figure's own unit and `k = floor(log10(u))`, a figure with
//!   more than `1 − k` decimals fails ([`most_decimals`]). A whole number's trailing zeros aren't
//!   counted as digits, so `3,400 m` has −2 decimals. Where a note gives a range for `u`, the
//!   table takes its smallest value, which allows the most digits, so the check fails no
//!   figure that keeps to the ceiling on any value of the range;
//! - **a code-to-code bound quoted past one significant digit** (`within 0.019 m`; ADR-396): a
//!   bound on how far two codes, or two runs of one code, agree keeps one digit, rounded
//!   outward ([`bounded`] tells it from a difference between two codes' results, which is a
//!   kind with no sourced uncertainty yet);
//! - **a figure whose kind it can't tell.** A figure with a unit, or with decimals, is placed by
//!   the words of its own sentence ([`RULES`]), or by its column's head and its row's label in a
//!   table. One that no rule places fails until a rule, a reworded sentence or a line of
//!   [`LISTED`] places it.
//!
//! What it leaves alone, each counted and printed ([`Left`]): code and math, which quote
//! programs, files and derivations; names and numbers of things (a version, a date, a decision
//! record, a motor's size); counts; values someone chose (a setting, a limit, a nominal size);
//! constants and conversions; and the figures [`LISTED`] names one by one, each with its reason.
//! A kind with no sourced uncertainty can't fail on its digits: the check prints each such kind
//! the pages have a figure of, how many, and the issue that asks for its source.
//!
//! The check reads words, not meaning: a sentence that names two quantities places a figure by
//! the nearer word, and a figure placed as a setting by its sentence's words is not held to a
//! kind. Reviews hold the rest, as `docs/writing.md` says of every check.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use serde::Deserialize;

use super::words::Renderer;

/// The pages of the site's contents the check doesn't hold yet, by name or, for a folder's other
/// pages, by prefix, each with the increment that brings it in. A page held in part is in
/// [`HELD_FROM`] instead. A line that names a page goes before its folder's. Since M0.9g7 the
/// check holds every page and the list is empty (ADR-389, ADR-403). It stays for a page brought
/// in later the same way: a line added to it fails `the_check_holds_every_page_of_the_contents`
/// until the increment that adds it changes that test, whose loops then fail a line whose
/// increment has no open roadmap entry.
pub(super) const HELD_LATER: [(&str, &str); 0] = [];

/// The pages of the site's contents the check holds in part, from their top down to a heading:
/// each page, the heading's words where the part held later starts (as written after its `#`s),
/// and the increment that brings that part in. The aerodynamics page came in over three
/// increments, a part of its sections each (ADR-393 decision 1); since M0.9g16 the check holds
/// it whole, and no page is held in part. The list stays for a later page brought in the same
/// way: [`held_part_in`]'s tests split a page on a list of their own, but the counts of a part
/// held later run only while this list names a page.
pub(super) const HELD_FROM: [(&str, &str, &str); 0] = [];

/// A page's text as [`held_part`] splits it: the part the check holds, and the part held later
/// with the increment that brings it in.
pub(super) type Split<'a> = (String, Option<(&'a str, &'static str)>);

/// A page's `text` split where [`HELD_FROM`] says the part held later starts: the part the check
/// holds, and the part held later with the increment that brings it in (`None` for a page held
/// whole).
///
/// The part held keeps the page's lines above the heading, so its line numbers are the page's,
/// and then the link definitions (`[name]: target`) of the lines below, outside fenced code: a
/// link above may use one, and a definition renders nothing. A footnote's definition
/// (`[^name]:`) renders its words, so it isn't kept. Fails if the page has no such heading outside a fenced block of code, or
/// more than one, so a renamed heading can't move where the part held stops.
pub(super) fn held_part<'a>(name: &str, text: &'a str) -> Result<Split<'a>, String> {
    held_part_in(&HELD_FROM, name, text)
}

/// [`held_part`] with `held_from` in place of [`HELD_FROM`], so a test can split a page on a
/// list of its own.
fn held_part_in<'a>(
    held_from: &[(&str, &str, &'static str)],
    name: &str,
    text: &'a str,
) -> Result<Split<'a>, String> {
    let Some((_, heading, increment)) = held_from.iter().find(|(page, _, _)| *page == name) else {
        return Ok((text.to_owned(), None));
    };
    let mut fenced = false;
    let mut starts = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
        } else if !fenced && is_heading(trimmed, heading) {
            starts.push(at);
        }
        at += line.len();
    }
    let [start] = starts[..] else {
        return Err(format!(
            "{name}: the digits check holds it down to its heading `{heading}` (HELD_FROM), and \
             the page has {} such headings, not one",
            starts.len()
        ));
    };
    let (above, below) = text.split_at(start);
    let mut held = above.to_owned();
    if !held.ends_with('\n') {
        held.push('\n');
    }
    held.push('\n');
    // The heading stands outside any fence, so the part below starts unfenced.
    let mut fenced = false;
    for line in below.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
        } else if !fenced && is_link_definition(line) {
            held.push_str(line);
            held.push('\n');
        }
    }
    Ok((held, Some((below, increment))))
}

/// Whether the trimmed line `line` is an ATX heading whose words are `words`: `#`s, a space,
/// then the words, with any closing `#`s left off.
fn is_heading(line: &str, words: &str) -> bool {
    let rest = line.trim_start_matches('#');
    let level = line.len() - rest.len();
    (1..=6).contains(&level)
        && rest.starts_with(' ')
        && rest.trim().trim_end_matches('#').trim_end() == words
}

/// Whether `line` defines a link, `[name]: target`, with up to three spaces before it, and isn't
/// a footnote's definition.
fn is_link_definition(line: &str) -> bool {
    let indent = line.len() - line.trim_start_matches(' ').len();
    let line = line.trim_start_matches(' ');
    indent <= 3
        && line.starts_with('[')
        && !line.starts_with("[^")
        && line
            .find("]:")
            .is_some_and(|end| end > 1 && !line[1..end].contains(['[', ']']))
}

/// The figures placed one by one, from the workspace root: a TOML file of `[[figure]]` tables.
pub(super) const LISTED: &str = "xtask/src/site/digits-listed.toml";

/// Whether the check holds the page `name` of the site's contents (relative to the book's
/// source), whole or in part ([`HELD_FROM`]): every page but those [`HELD_LATER`] names.
#[cfg(test)]
pub(super) fn held(name: &str) -> bool {
    brought_in_by(name).is_none()
}

/// The increment that brings the page `name` under the check, if the check doesn't hold it yet.
#[cfg(test)]
fn brought_in_by(name: &str) -> Option<&'static str> {
    brought_in_by_in(&HELD_LATER, name)
}

/// The increment that brings the page `name` under the check, read from `held_later` in place
/// of [`HELD_LATER`], so a test can hold a page later on a list of its own while [`HELD_LATER`]
/// itself is empty.
fn brought_in_by_in(held_later: &[(&str, &'static str)], name: &str) -> Option<&'static str> {
    held_later
        .iter()
        .find(|(page, _)| name == *page || (page.ends_with('/') && name.starts_with(page)))
        .map(|(_, increment)| *increment)
}

/// What a figure measures, as its unit says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Dim {
    /// No unit: a pure number.
    Pure,
    /// A percentage, or points of one written `points` (`percentage points` is read as no unit).
    Percent,
    /// A length, a height or a distance; base unit the meter.
    Length,
    /// A length in a small unit (millimeters, centimeters, micrometers, inches), which gives a
    /// part's size or a place along the rocket, not a height; base unit the meter.
    Size,
    /// A speed; base unit m/s.
    Speed,
    /// An acceleration; base unit m/s².
    Acceleration,
    /// A mass; base unit the kilogram.
    Mass,
    /// A time; base unit the second.
    Time,
    /// A temperature or a difference of two; base unit the kelvin.
    Temperature,
    /// A pressure; base unit the pascal.
    Pressure,
    /// An angle; base unit the degree.
    Angle,
    /// Calibers: a length in body diameters.
    Calibers,
    /// A force; base unit the newton.
    Force,
    /// An impulse; base unit the newton second.
    Impulse,
    /// Any other unit the check reads (an area, a density, a frequency, bytes, pixels, money).
    Other,
}

/// A unit as written, what it measures and how many base units one is.
type Unit = (&'static str, Dim, f64);

/// The units the check reads after a figure: as written, what each measures and how many base
/// units one is. Spelled-out forms are listed beside the symbols.
const UNITS: [(&str, Dim, f64); 124] = [
    ("%", Dim::Percent, 1.0),
    ("percent", Dim::Percent, 1.0),
    ("point", Dim::Percent, 1.0),
    ("points", Dim::Percent, 1.0),
    ("m", Dim::Length, 1.0),
    ("meter", Dim::Length, 1.0),
    ("meters", Dim::Length, 1.0),
    ("km", Dim::Length, 1000.0),
    ("kilometers", Dim::Length, 1000.0),
    ("cm", Dim::Size, 0.01),
    ("mm", Dim::Size, 0.001),
    ("µm", Dim::Size, 1e-6),
    ("ft", Dim::Length, 0.3048),
    ("foot", Dim::Length, 0.3048),
    ("feet", Dim::Length, 0.3048),
    ("in", Dim::Size, 0.0254),
    ("inch", Dim::Size, 0.0254),
    ("inches", Dim::Size, 0.0254),
    ("mi", Dim::Length, 1609.344),
    ("mile", Dim::Length, 1609.344),
    ("miles", Dim::Length, 1609.344),
    ("nmi", Dim::Length, 1852.0),
    ("m/s", Dim::Speed, 1.0),
    ("ft/s", Dim::Speed, 0.3048),
    ("km/h", Dim::Speed, 1.0 / 3.6),
    ("mph", Dim::Speed, 0.44704),
    ("kt", Dim::Speed, 0.514_444),
    ("kn", Dim::Speed, 0.514_444),
    ("knots", Dim::Speed, 0.514_444),
    ("m/s²", Dim::Acceleration, 1.0),
    ("ft/s²", Dim::Acceleration, 0.3048),
    ("g", Dim::Mass, 0.001),
    ("kg", Dim::Mass, 1.0),
    ("lb", Dim::Mass, 0.453_592_37),
    ("lbs", Dim::Mass, 0.453_592_37),
    ("pounds", Dim::Mass, 0.453_592_37),
    ("oz", Dim::Mass, 0.028_349_523),
    ("grams", Dim::Mass, 0.001),
    ("kilograms", Dim::Mass, 1.0),
    ("s", Dim::Time, 1.0),
    ("second", Dim::Time, 1.0),
    ("seconds", Dim::Time, 1.0),
    ("ms", Dim::Time, 0.001),
    ("millisecond", Dim::Time, 0.001),
    ("milliseconds", Dim::Time, 0.001),
    ("µs", Dim::Time, 1e-6),
    ("ns", Dim::Time, 1e-9),
    ("min", Dim::Time, 60.0),
    ("minute", Dim::Time, 60.0),
    ("minutes", Dim::Time, 60.0),
    ("h", Dim::Time, 3600.0),
    ("hour", Dim::Time, 3600.0),
    ("hours", Dim::Time, 3600.0),
    ("day", Dim::Time, 86_400.0),
    ("days", Dim::Time, 86_400.0),
    ("week", Dim::Time, 604_800.0),
    ("weeks", Dim::Time, 604_800.0),
    ("month", Dim::Time, 2_629_800.0),
    ("months", Dim::Time, 2_629_800.0),
    ("year", Dim::Time, 31_557_600.0),
    ("years", Dim::Time, 31_557_600.0),
    ("K", Dim::Temperature, 1.0),
    ("°C", Dim::Temperature, 1.0),
    ("°F", Dim::Temperature, 5.0 / 9.0),
    ("Pa", Dim::Pressure, 1.0),
    ("hPa", Dim::Pressure, 100.0),
    ("kPa", Dim::Pressure, 1000.0),
    ("MPa", Dim::Pressure, 1e6),
    ("GPa", Dim::Pressure, 1e9),
    ("mbar", Dim::Pressure, 100.0),
    ("psi", Dim::Pressure, 6894.757),
    ("ksi", Dim::Pressure, 6_894_757.0),
    ("Msi", Dim::Pressure, 6.894_757e9),
    ("inHg", Dim::Pressure, 3386.389),
    ("°", Dim::Angle, 1.0),
    ("deg", Dim::Angle, 1.0),
    ("degree", Dim::Angle, 1.0),
    ("degrees", Dim::Angle, 1.0),
    ("rad", Dim::Angle, 57.295_779_513),
    ("mrad", Dim::Angle, 0.057_295_779_513),
    ("′", Dim::Angle, 1.0 / 60.0),
    ("″", Dim::Angle, 1.0 / 3600.0),
    ("cal", Dim::Calibers, 1.0),
    ("caliber", Dim::Calibers, 1.0),
    ("calibers", Dim::Calibers, 1.0),
    ("N", Dim::Force, 1.0),
    ("kN", Dim::Force, 1000.0),
    ("lbf", Dim::Force, 4.448_221_6),
    ("newtons", Dim::Force, 1.0),
    ("N·s", Dim::Impulse, 1.0),
    ("Ns", Dim::Impulse, 1.0),
    ("lbf·s", Dim::Impulse, 4.448_221_6),
    ("m²", Dim::Other, 1.0),
    ("m³", Dim::Other, 1.0),
    ("ft²", Dim::Other, 1.0),
    ("cm²", Dim::Other, 1.0),
    ("mm²", Dim::Other, 1.0),
    ("kg/m³", Dim::Other, 1.0),
    ("g/cm³", Dim::Other, 1.0),
    ("kg·m²", Dim::Other, 1.0),
    ("N·m", Dim::Other, 1.0),
    ("Hz", Dim::Other, 1.0),
    ("kHz", Dim::Other, 1.0),
    ("MHz", Dim::Other, 1.0),
    ("rpm", Dim::Other, 1.0),
    ("px", Dim::Other, 1.0),
    ("B", Dim::Other, 1.0),
    ("kB", Dim::Other, 1.0),
    ("MB", Dim::Other, 1.0),
    ("GB", Dim::Other, 1.0),
    ("KiB", Dim::Other, 1.0),
    ("MiB", Dim::Other, 1.0),
    ("GiB", Dim::Other, 1.0),
    ("bytes", Dim::Other, 1.0),
    ("bits", Dim::Other, 1.0),
    ("J", Dim::Other, 1.0),
    ("W", Dim::Other, 1.0),
    ("V", Dim::Other, 1.0),
    ("mV", Dim::Other, 1.0),
    ("mA", Dim::Other, 1.0),
    ("mAh", Dim::Other, 1.0),
    ("K/km", Dim::Other, 1.0),
    ("USD", Dim::Other, 1.0),
    ("deg/s", Dim::Other, 1.0),
];

/// What a kind of figure is known to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Known {
    /// A standard uncertainty as a fraction of the value.
    Relative(f64),
    /// A standard uncertainty in the kind's base unit ([`Dim`]).
    Absolute(f64),
    /// No note sources an uncertainty yet; the open issue that asks for one.
    Unsourced(u32),
    /// A code-to-code agreement: a bound on the code, not digits of the rocket, quoted to one
    /// significant digit and rounded outward (`docs/research/figure-digits-by-kind.md` §3, after
    /// ISO B.5; ADR-389 decision 5, ADR-393, M0.9g5).
    Bound,
}

/// A kind of figure: a row of the table `docs/writing.md` shows.
#[derive(Debug, PartialEq)]
pub(super) struct Kind {
    /// The kind's name, as the writing page's table gives it.
    pub(super) name: &'static str,
    /// What it is known to.
    pub(super) known: Known,
    /// The uncertainty in words, as the writing page's table gives it.
    pub(super) words: &'static str,
    /// The research note that sources it, under `docs/research/`, or the issue that will.
    pub(super) source: &'static str,
}

/// The issue that asks for the sources of the kinds no note sizes yet.
const UNSOURCED: u32 = 1694;

macro_rules! kinds {
    ($($id:ident: $name:literal, $known:expr, $words:literal, $source:literal;)*) => {
        $(
            #[doc = concat!("The kind \"", $name, "\".")]
            pub(super) const $id: Kind =
                Kind { name: $name, known: $known, words: $words, source: $source };
        )*
        /// Every kind of figure the check knows, in the order `docs/writing.md` lists them.
        pub(super) const KINDS: &[&Kind] = &[$(&$id),*];
    };
}

kinds! {
    APOGEE_LOGGED: "a logged apogee or height, from a barometric altimeter",
        Known::Relative(0.004), "0.4% of the height", "dual-altimeter-spread.md";
    APOGEE_SIMULATED: "a simulated apogee or height, as a prediction",
        Known::Relative(0.133), "13.3% of the height (60 flights)", "figure-digits-by-kind.md";
    ERROR_MEAN: "a mean, median or RMS apogee error over several flights",
        Known::Absolute(1.7), "1.7 to 2.8 points", "figure-digits-by-kind.md";
    ERROR_FLIGHT: "one flight's apogee error",
        Known::Absolute(0.4), "0.4 point", "dual-altimeter-spread.md";
    SPEED_LOGGED: "a logged speed or Mach number, from an accelerometer",
        Known::Relative(0.009), "0.9% to 1.1% of the speed", "accel-scale-at-boost.md";
    MASS_WEIGHED: "a weighed mass",
        Known::Relative(0.0033), "0.33% to 0.5% of the mass", "dispersion-sigmas.md";
    MASS_FILE: "a mass from a design file",
        Known::Relative(0.11), "11% of the mass", "as-built-mass-growth.md";
    CG_BALANCED: "a balanced center of gravity, as a length",
        Known::Absolute(0.0007), "0.7 to 4.3 mm (0.028 to 0.17 in), by the method",
        "cg-known-to.md";
    MARGIN: "a center of pressure, a design file's center of gravity or a stability margin, in calibers",
        Known::Absolute(0.15), "0.15 to 0.95 caliber", "cg-known-to.md";
    DRAG_COEFFICIENT: "a whole rocket's drag coefficient, from a code",
        Known::Relative(0.16), "16% of the coefficient", "flight-derived-cd.md";
    IMPULSE: "a motor's total impulse, from one certification test",
        Known::Relative(0.025), "2.5% to 3.1% of the impulse", "hpr-lot-impulse.md";
    BURN_TIME: "a motor's burn time",
        Known::Relative(0.02), "2.0% to 9.2% of the time", "hpr-burn-time-scatter.md";
    AIR_TEMPERATURE: "an air temperature, measured or from a weather model",
        Known::Absolute(0.9),
        "0.9 to 1.35 K for a weather model's layer mean; whole degrees for a sensor in the bay",
        "figure-digits-by-kind.md";
    WIND: "a wind speed",
        Known::Absolute(1.4), "1.4 to 1.9 m/s (3.1 to 4.3 mph)", "era5-wind-direction-us.md";
    DESCENT_RATE: "a descent rate under a rated parachute",
        Known::Relative(0.07), "7% of the rate", "hobby-parachute-cd.md";
    SIMULATED_OTHER: "a simulated speed, Mach number, acceleration, time, distance, position, angle, \
                      force or pressure",
        Known::Unsourced(UNSOURCED), "no flight check yet", "#1694";
    LOGGED_OTHER: "a logged time, distance, acceleration, pressure or angle",
        Known::Unsourced(UNSOURCED), "none found", "#1694";
    TRACE_RMS: "a logged trace's RMS difference, as a share of the apogee",
        Known::Unsourced(UNSOURCED), "none found", "#1694";
    WEATHER_OTHER: "a pressure, a humidity, a wind direction or a height from a weather file or a \
                    sounding",
        Known::Unsourced(UNSOURCED), "none found", "#1694";
    TERRAIN: "a ground elevation from a terrain model",
        Known::Unsourced(UNSOURCED), "none found", "#1694";
    STATISTIC: "a share, a probability, a spread or a ratio computed from results",
        Known::Unsourced(UNSOURCED), "none found", "#1694";
    FLUTTER: "a flutter speed or its margin",
        Known::Unsourced(UNSOURCED), "none found", "#1694";
    MEASURED_OTHER: "a measurement quoted from a published source",
        Known::Unsourced(UNSOURCED), "as its source gives it; none found here", "#1694";
    DIFFERENCE: "a difference from a tunnel's, a test's or a published figure",
        Known::Unsourced(UNSOURCED), "none found", "#1694";
    CODE_DIFFERENCE: "a difference between two codes' or two runs' results, not a bound",
        Known::Unsourced(UNSOURCED), "none found", "#1694";
    AGREEMENT: "how far two codes, or two runs of one code, agree",
        Known::Bound, "a bound, to one digit", "figure-digits-by-kind.md";
}

/// Why a figure is left alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Left {
    /// In a code span or a code block.
    Code,
    /// In typeset math.
    Math,
    /// A thing's name or its number.
    Name,
    /// A count.
    Count,
    /// A value someone chose.
    Chosen,
    /// A constant or a conversion.
    Constant,
    /// A worked example's term.
    Worked,
    /// Listed one by one.
    Listed,
}

impl Left {
    /// Every class, in the order the check prints them.
    pub(super) const ALL: [Self; 8] = [
        Self::Code,
        Self::Math,
        Self::Name,
        Self::Count,
        Self::Chosen,
        Self::Constant,
        Self::Worked,
        Self::Listed,
    ];

    /// The class in a few words, with why its figures are left alone, as the check prints it and
    /// the writing page lists it.
    pub(super) fn why(self) -> &'static str {
        match self {
            Self::Code => "in code, which quotes a program, a file or output as written",
            Self::Math => "in math, a formula's terms or a derivation's",
            Self::Name => {
                "a thing's name or its number (a version, a date, a time of day, a record, a \
                 motor's size, a standard, an order, an equation, a price)"
            }
            Self::Count => "a count: a whole number with no unit, or a ratio of two",
            Self::Chosen => {
                "a value someone chose (a setting, an input, a limit, a target, a nominal size, \
                 a range's level)"
            }
            Self::Constant => "a constant, a definition or a conversion",
            Self::Worked => "a worked example's term or an illustration, not a result",
            Self::Listed => "listed one by one, each with its reason",
        }
    }
}

/// Where the check put a figure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Placed {
    /// A kind of [`KINDS`].
    Kind(&'static Kind),
    /// Left alone.
    Left(Left),
    /// No rule places it.
    Unknown,
}

/// A rule: a figure of one of `dims` whose nearest cue in its sentence is one of `cues` is
/// placed at `to`. A cue matches at the start of a word, in any letter case, so `apogee` matches
/// `apogees`; a cue ending in a space matches the whole word only.
struct Rule {
    dims: &'static [Dim],
    cues: &'static [&'static str],
    to: To,
}

/// Where a [`Rule`] places a figure.
#[derive(Debug, Clone, Copy, PartialEq)]
enum To {
    /// One kind.
    Kind(&'static Kind),
    /// A quantity that is logged or simulated: the nearer of [`LOGGED`]'s and [`SIMULATED`]'s
    /// words picks. With no word for either, a figure is read as `simulated`: for a height that
    /// is the stricter kind, so a logged apogee has to say that it was logged.
    Flown {
        logged: &'static Kind,
        simulated: &'static Kind,
    },
    /// A difference between two results: what it is compared with picks its kind
    /// ([`compared`]).
    Compared,
    /// Left alone.
    Left(Left),
}

/// The words that say a figure was logged in flight or measured.
const LOGGED: &[&str] = &[
    "logged",
    "log ",
    "logs ",
    "log's",
    "logger",
    "altimeter",
    "barometer",
    "barometric",
    "accelerometer",
    "measured",
    "recorded",
    "flew",
    "flown",
    "gps",
    "tracker",
    "real flight",
    "weighed",
    "scale ",
    "as built",
    "balanced",
];

/// The words that say a figure was computed.
const SIMULATED: &[&str] = &[
    "simulat",
    "predict",
    "hpr sim",
    "hpr ",
    "openrocket",
    "rocketpy",
    "rasaero",
    "rocksim",
    "comput",
    "model",
    "calculat",
    "estimate",
    "example",
    "design",
    "file",
    "reads",
    "gives",
    "prints",
    "says",
    "shows",
    "run ",
    "runs ",
    "monte carlo",
];

/// What a difference is taken against: a flight's log.
const AGAINST_LOGS: &[&str] = &[
    "apogee error",
    "logged",
    "log ",
    "logs ",
    "log's",
    "altimeter",
    "real flight",
    "public flight",
    "private flight",
    "flights of fliers",
    "logged flight",
    "truth",
];

/// What a difference is taken against: another code, or another run of the same one. A code's
/// name counts only after one of [`TOWARD`]'s words (`of OpenRocket's`, `than RocketPy`), so a
/// sentence that gives two codes' errors against a log isn't read as comparing the codes.
const AGAINST_CODES: &[&str] = &[
    "each other",
    "agree",
    "differ",
    "code",
    "program",
    "forward simulation",
    "leaving",
    "without",
    "override",
    "changes",
    "move",
    "adds",
    "lifts",
    "term",
    "theirs",
    "step",
    "swap",
    "part ",
    "parts ",
];

/// The codes HPR Sim is compared with.
const CODES: [&str; 6] = [
    "openrocket",
    "rocketpy",
    "rasaero",
    "rocksim",
    "mapleaf",
    "hpr sim",
];

/// The words before a code's name that make it what a figure is compared with.
const TOWARD: [&str; 15] = [
    "of", "than", "from", "below", "above", "with", "against", "to", "under", "over", "behind",
    "in", "as", "on", "own",
];

/// What a difference is taken against: a measurement or a figure someone published.
const AGAINST_REFERENCES: &[&str] = &[
    "tunnel",
    "printed",
    "published",
    "source",
    "drop test",
    "curve",
    "file's",
    "nasa",
    "naca",
    "barrowman",
    "handbook",
    "measure",
    "thrustcurve",
    "certif",
    "test",
    "era5",
    "radiosonde",
    "sounding",
];

/// The words that make a figure a limit or a level someone set, not a result.
const SET: &[&str] = &[
    "target",
    "tolerance",
    "bar ",
    "gate",
    "limit",
    "at least",
    "minimum",
    "maximum",
    "not less than",
    "no more than",
    "more than",
    "less than",
    "asks for",
    "ask for",
    "allow",
    "requires",
    "require",
    "whichever",
    "set their own",
    "threshold",
    "interval",
    "apogee range",
    "range",
    "confidence",
    "percentile",
    "band",
    "default",
    "setting",
    "choose",
    "chosen",
    "for example",
    "such as",
    "nominal",
    "waiver",
    "ceiling",
    "every ",
    "bound ",
    "bounds ",
    "flights within",
    "flights where",
];

const LENGTHS: &[Dim] = &[Dim::Length];
const PLACES: &[Dim] = &[Dim::Length, Dim::Size];
const SPEEDS: &[Dim] = &[Dim::Speed];
const PERCENT: &[Dim] = &[Dim::Percent];
const PURE: &[Dim] = &[Dim::Pure];
const TIMES: &[Dim] = &[Dim::Time];
const ANGLES: &[Dim] = &[Dim::Angle];
const MASSES: &[Dim] = &[Dim::Mass];
const CALIBERS: &[Dim] = &[Dim::Calibers, Dim::Pure];
const TEMPERATURES: &[Dim] = &[Dim::Temperature];
const MEASURES: &[Dim] = &[
    Dim::Length,
    Dim::Size,
    Dim::Speed,
    Dim::Acceleration,
    Dim::Mass,
    Dim::Time,
    Dim::Temperature,
    Dim::Pressure,
    Dim::Angle,
    Dim::Calibers,
    Dim::Force,
    Dim::Impulse,
    Dim::Other,
];
const ANY: &[Dim] = &[
    Dim::Pure,
    Dim::Percent,
    Dim::Length,
    Dim::Size,
    Dim::Speed,
    Dim::Acceleration,
    Dim::Mass,
    Dim::Time,
    Dim::Temperature,
    Dim::Pressure,
    Dim::Angle,
    Dim::Calibers,
    Dim::Force,
    Dim::Impulse,
    Dim::Other,
];

/// The rules, by what a figure measures. The nearest cue in the figure's sentence decides; of
/// two cues as near, the earlier rule's.
const RULES: &[Rule] = &[
    // A limit, a level or a setting, whatever it measures.
    Rule {
        dims: ANY,
        cues: SET,
        to: To::Left(Left::Chosen),
    },
    // A normal force's slope or coefficient, per radian (a column's `per rad`), or a roll
    // forcing per degree of cant: a tunnel's or a paper's when its words say it was measured,
    // else a code's.
    Rule {
        dims: PURE,
        cues: &["per radian", "per rad ", "per degree of cant"],
        to: To::Flown {
            logged: &MEASURED_OTHER,
            simulated: &SIMULATED_OTHER,
        },
    },
    // A share or a ratio computed from results.
    Rule {
        dims: &[Dim::Percent, Dim::Pure],
        cues: &[
            "held it",
            "held the",
            "hold between",
            "of the truths",
            "share",
            "ratio",
            "factor",
        ],
        to: To::Kind(&STATISTIC),
    },
    // Percentages: differences, by what they are taken against.
    Rule {
        dims: PERCENT,
        cues: &[
            "error", "miss", "apogee", "off ", "differ", "agree", "above", "below", "high", "low",
            "within", "under", "over", "averaged", "average", "read", "drag", "mass", "inertia",
            "speed", "drift", "landing", "height", "narrower", "by ", "part ", "parts ",
        ],
        to: To::Compared,
    },
    Rule {
        dims: PERCENT,
        cues: &["humidity"],
        to: To::Kind(&WEATHER_OTHER),
    },
    Rule {
        dims: PERCENT,
        cues: &["rms height", "climb rms", "trace"],
        to: To::Kind(&TRACE_RMS),
    },
    // Heights.
    Rule {
        dims: LENGTHS,
        cues: &[
            "apogee",
            "altitude",
            "height",
            "how high",
            "peak",
            "climb",
            "agl",
            "above ground",
            "reached",
            "reaches",
            "higher",
            "flies to",
            "flew to",
        ],
        to: To::Flown {
            logged: &APOGEE_LOGGED,
            simulated: &APOGEE_SIMULATED,
        },
    },
    // A center of gravity as a length: balanced, or from a design.
    Rule {
        dims: PLACES,
        cues: &[
            "center of gravity",
            "center of mass",
            "cg ",
            "balance point",
            "balances",
        ],
        to: To::Flown {
            logged: &CG_BALANCED,
            simulated: &SIMULATED_OTHER,
        },
    },
    Rule {
        dims: PLACES,
        cues: &["terrain", "elevation model", "srtm", "3dep"],
        to: To::Kind(&TERRAIN),
    },
    // Distances over the ground and positions along the rocket.
    Rule {
        dims: PLACES,
        cues: &[
            "drift",
            "landing",
            "lands",
            "landed",
            "came down",
            "comes down",
            "downrange",
            "from the pad",
            "east of",
            "west of",
            "north of",
            "south of",
            "upwind",
            "downwind",
            "center of pressure",
            "apart",
        ],
        to: To::Flown {
            logged: &LOGGED_OTHER,
            simulated: &SIMULATED_OTHER,
        },
    },
    // Sizes and settings.
    Rule {
        dims: PLACES,
        cues: &[
            "rail",
            "rod ",
            "the site",
            "a site",
            "a field",
            "sea level",
            "above the pad",
            "elevation",
            "launches from",
            "diameter",
            "across",
            "wide",
            "thick",
            "tall",
            "span",
            "chord",
            "tube",
            "wall",
            "bore",
            "mount",
            "motor case",
            "the case",
            "mm motor",
            "parachute",
            "drogue",
            "main's",
            "canopy",
            "roughness",
            "finish",
            "write them",
            "written as",
            "airframe",
            "ellipsoid",
            "it starts",
            "rocket with",
        ],
        to: To::Left(Left::Chosen),
    },
    Rule {
        dims: LENGTHS,
        cues: &["standard atmosphere", "by definition", "defined", "wgs"],
        to: To::Left(Left::Constant),
    },
    Rule {
        dims: PLACES,
        cues: &["geoid", "undulation", "curvature"],
        to: To::Kind(&MEASURED_OTHER),
    },
    // Speeds.
    Rule {
        dims: SPEEDS,
        cues: &[
            "wind",
            "crosswind",
            "gust",
            "breeze",
            "blows",
            "calm",
            "airspeed",
            "era5",
        ],
        to: To::Kind(&WIND),
    },
    Rule {
        dims: SPEEDS,
        cues: &[
            "falls",
            "fall ",
            "descent",
            "descend",
            "lands",
            "landing",
            "drogue",
            "main",
            "parachute",
            "canopy",
            "comes down",
            "slows",
        ],
        to: To::Flown {
            logged: &DESCENT_RATE,
            simulated: &DESCENT_RATE,
        },
    },
    Rule {
        dims: SPEEDS,
        cues: &[
            "burnout",
            "top speed",
            "max",
            "leaves the rail",
            "off the rail",
            "rail",
            "rod",
            "climbing",
            "climb",
            "moving",
            "sideways",
            "speed",
            "velocity",
            "fast",
        ],
        to: To::Flown {
            logged: &SPEED_LOGGED,
            simulated: &SIMULATED_OTHER,
        },
    },
    Rule {
        dims: SPEEDS,
        cues: &["flutter"],
        to: To::Kind(&FLUTTER),
    },
    // Calibers, and a margin with no unit.
    Rule {
        dims: CALIBERS,
        cues: &[
            "margin",
            "stability",
            "stable",
            "center of pressure",
            "center of gravity",
            "center of mass",
            "cp ",
            "cg ",
        ],
        to: To::Kind(&MARGIN),
    },
    // Pure numbers.
    Rule {
        dims: PURE,
        cues: &["drag coefficient", "drag", "c_d", "curve"],
        to: To::Kind(&DRAG_COEFFICIENT),
    },
    // A Mach number in a list after its first (`Mach 0.8, 0.9 and 1.2`), or named before it:
    // [`by_rules`] reads [`MACH`] only before the figure, so `0.5566 at Mach 0.3` is the drag
    // coefficient its sentence names, not the Mach number it is taken at.
    Rule {
        dims: PURE,
        cues: MACH,
        to: To::Left(Left::Chosen),
    },
    Rule {
        dims: PURE,
        cues: &["tangent", "sine", "cosine"],
        to: To::Left(Left::Worked),
    },
    // Times.
    Rule {
        dims: TIMES,
        cues: &["burn time", "burns for", "burn of"],
        to: To::Kind(&BURN_TIME),
    },
    Rule {
        dims: TIMES,
        cues: &[
            "delay", "fires", "charge", "label", "sample", "timeout", "wait", "cache", "older",
            "step", "rate", "window", "long",
        ],
        to: To::Left(Left::Chosen),
    },
    Rule {
        dims: TIMES,
        cues: &[
            "apogee", "flight", "liftoff", "burnout", "lands", "landing", "ignition", "coast",
            "after", "before", "later", "earlier", "early", "late", "takes", "opens", "row",
            "time", "short", "past", "peak",
        ],
        to: To::Flown {
            logged: &LOGGED_OTHER,
            simulated: &SIMULATED_OTHER,
        },
    },
    // Angles.
    Rule {
        dims: ANGLES,
        cues: &[
            "tilted",
            "tilt",
            "rail",
            "rod",
            "launch",
            "wind",
            "from the",
            "latitude",
            "longitude",
            "vertical",
            "lean",
            "clockwise",
            "north",
            "west",
            "east",
            "south",
        ],
        to: To::Left(Left::Chosen),
    },
    Rule {
        dims: ANGLES,
        cues: &[
            "bearing",
            "attack",
            "heading",
            "weathercock",
            "turn",
            "angle",
            "slope",
        ],
        to: To::Flown {
            logged: &LOGGED_OTHER,
            simulated: &SIMULATED_OTHER,
        },
    },
    // Masses.
    Rule {
        dims: MASSES,
        cues: &[
            "mass",
            "weigh",
            "weight",
            "heav",
            "propellant",
            "ballast",
            "light",
            "rocket",
        ],
        to: To::Flown {
            logged: &MASS_WEIGHED,
            simulated: &MASS_FILE,
        },
    },
    // Temperatures.
    Rule {
        dims: TEMPERATURES,
        cues: &["warmer", "colder", "offset", "standard", "difference"],
        to: To::Left(Left::Chosen),
    },
    Rule {
        dims: TEMPERATURES,
        cues: &["temperature", "air", "day", "morning", "sensor", "bay"],
        to: To::Kind(&AIR_TEMPERATURE),
    },
    // A weather file's or a sounding's pressures, heights and directions, before the rule for
    // a pressure in flight, so `surface pressure` wins over its own last word.
    Rule {
        dims: &[Dim::Pressure, Dim::Length, Dim::Angle],
        cues: &[
            "sounding",
            "radiosonde",
            "surface pressure",
            "pressure level",
            "weather file",
        ],
        to: To::Kind(&WEATHER_OTHER),
    },
    // Forces, impulses, accelerations and pressures.
    Rule {
        dims: &[Dim::Impulse],
        cues: &["impulse"],
        to: To::Kind(&IMPULSE),
    },
    Rule {
        dims: &[Dim::Force, Dim::Acceleration, Dim::Pressure, Dim::Other],
        cues: &[
            "thrust",
            "weight",
            "push",
            "drag",
            "force",
            "accelerat",
            "pressure",
            "inertia",
            "gravity",
            "turn rate",
        ],
        to: To::Flown {
            logged: &LOGGED_OTHER,
            simulated: &SIMULATED_OTHER,
        },
    },
    // A difference in any other unit, by what it is taken against; an RMS is of a difference.
    Rule {
        dims: MEASURES,
        cues: &["within", "differ", "agree", "rms"],
        to: To::Compared,
    },
    // A length in a small unit that a part's word names is that part's size, as its design or
    // its maker gives it; last, so a word of any rule above that stands as near wins. A small
    // length with no word for it at all can't be told, and fails.
    Rule {
        dims: &[Dim::Size],
        cues: PARTS,
        to: To::Left(Left::Chosen),
    },
];

/// The word that names a Mach number a check is made at, read only before the figure.
const MACH: &[&str] = &["mach"];

/// The words for a part of a rocket, a motor or a launcher whose size its design or its maker
/// gives.
const PARTS: &[&str] = &[
    "mount",
    "motor",
    "diameter",
    "bore",
    "finish",
    "rough",
    "thick",
    "wall",
    "tube",
    "airframe",
    "body",
    "nose",
    "fin",
    "span",
    "chord",
    "root",
    "tip",
    "rail",
    "rod",
    "button",
    "lug",
    "coupler",
    "shoulder",
    "bulkhead",
    "ring",
    "pin",
    "chute",
    "parachute",
    "radius",
    "wide",
    "long",
];

/// The units whose figures are placed whatever their sentence says: a size on a screen is the
/// design's own, and a file's size counts its bytes.
const BY_UNIT: [(&str, Left); 14] = [
    ("px", Left::Chosen),
    ("Hz", Left::Chosen),
    ("kHz", Left::Chosen),
    ("MHz", Left::Chosen),
    ("B", Left::Count),
    ("kB", Left::Count),
    ("MB", Left::Count),
    ("GB", Left::Count),
    ("KiB", Left::Count),
    ("MiB", Left::Count),
    ("GiB", Left::Count),
    ("bytes", Left::Count),
    ("bits", Left::Count),
    ("USD", Left::Name),
];

/// The marks and words that number a thing only where they stand right before the figure, with
/// no comma or colon between, and no unit follows it: a price's dollar sign (`$38.49`), a
/// license's short name before its version (`CC BY 4.0`), and an equation's, a template's or an
/// issue's word (`eq. 12.16`, `templates 5.2 and 5.3`, `issue 5.0`). `One issue: 0.43 is the
/// drag coefficient` keeps its figure a result. A price is an amount of money, as a figure in
/// `USD` is ([`BY_UNIT`]).
const NUMBERED_CLOSE: [&str; 7] = ["$", "BY", "eq.", "eqs.", "template", "templates", "issue"];

/// The words right before a figure that make it a thing's number or a version when no unit
/// follows it: `release 0.2`, `OpenRocket 24.12`, `Level 1`, `section 6.1`.
const NUMBERED: [&str; 38] = [
    "Level",
    "level",
    "step",
    "Step",
    "release",
    "Release",
    "releases",
    "version",
    "Version",
    "OpenRocket",
    "Node.js",
    "Python",
    "CPython",
    "mdBook",
    "glibc",
    "Phase",
    "Ubuntu",
    "Debian",
    "CentOS",
    "GPX",
    "KML",
    "License",
    "Rust",
    "macOS",
    "RockSim",
    "RASAero",
    "section",
    "Section",
    "page",
    "pages",
    "RFC",
    "ISO",
    "NFPA",
    "WGS",
    "EGM",
    "EPSG",
    "Table",
    "table",
];

/// The heads of a table's column that make each figure in it with no unit a thing's number:
/// `0.2 the flight analyzer` under `release`. Only words that number things, never a product's
/// name, whose column holds its results (`OpenRocket`).
const NUMBERED_HEADS: [&str; 8] = [
    "release", "Release", "version", "Version", "section", "Section", "page", "pages",
];

/// The words right after a figure that make it a difference from something, whatever it
/// measures: `0.07 calibers above OpenRocket's`, `1.9% under the file's`.
const DIFFERS_AFTER: [&str; 17] = [
    "above",
    "below",
    "under",
    "over",
    "high",
    "low",
    "higher",
    "lower",
    "behind",
    "ahead",
    "aft",
    "forward",
    "further",
    "off",
    "rms",
    "more stable",
    "less stable",
];

/// The words before a figure that make it a difference: `within 0.016 calibers`, `by up to 0.2`.
const DIFFERS_BEFORE: [&str; 2] = ["within", "by"];

/// The words that may stand between [`DIFFERS_BEFORE`]'s and the figure.
const HEDGES: [&str; 12] = [
    "about", "roughly", "at", "most", "up", "to", "under", "over", "only", "nearly", "almost",
    "just",
];

/// A run of a page's text as it renders, with a mark where each code span or formula stood.
#[derive(Debug, Default)]
struct Passage {
    /// The text. [`HOLE`] stands where a code span, a formula or a tag was.
    text: String,
    /// Each piece's start: (byte offset in `text`, byte offset in the page).
    pieces: Vec<(usize, usize)>,
    /// The head of the column, for a cell of a table's body.
    head: Option<String>,
    /// The first cell of the row, for a later cell of a table's body.
    row: Option<String>,
    /// The whole row, for a cell of a table's body.
    across: Option<String>,
    /// The passage just before the table, for a cell of a table's body: the paragraph that says
    /// what its figures are (`Every result of the report, as HPR Sim's difference from
    /// RocketPy:`).
    intro: Option<String>,
    /// Whether it is part of a worked example ([`opens_worked`]).
    worked: bool,
    /// Whether it opens with words in bold (`**How well.** Nine probes…`), as a paragraph that
    /// starts a topic of its own does.
    bold_lead: bool,
}

impl Passage {
    /// The byte offset in the page of the byte at `at` in the passage.
    fn source(&self, at: usize) -> usize {
        self.pieces
            .iter()
            .rev()
            .find(|(start, _)| *start <= at)
            .map_or(0, |(start, source)| source + (at - start))
    }
}

/// What stands in a passage's text where a code span or a formula was: a word of its own, so the
/// sentence around it reads on and no figure joins across it.
const HOLE: &str = " ⌷ ";

/// A page's passages, and how many figures its code and its math hold.
#[derive(Debug, Default)]
struct Read {
    passages: Vec<Passage>,
    code: usize,
    math: usize,
}

/// Reads a page as `renderer` shows it: its text in passages (a paragraph, a heading, a list
/// item's text, a table cell or an image's description), its code and its math apart.
fn read(text: &str, renderer: Renderer) -> Read {
    let mut read = Read::default();
    let mut passage = Passage::default();
    // The heads of the table being read, the column of the cell being read, whether the row is
    // the head, and the row's first cell.
    let mut heads: Vec<String> = Vec::new();
    let mut column = 0;
    let mut in_head = false;
    let mut label: Option<String> = None;
    let mut in_table = false;
    let mut in_code = false;
    // Where the passages of the table row being read start.
    let mut row_from = 0;
    // The passage just before the table being read.
    let mut intro: Option<String> = None;
    // The worked example being read, if any, whether a heading is being read, and how deep in
    // list items.
    let mut span = Span::None;
    let mut in_heading = false;
    let mut items = 0_usize;
    let flush = |passage: &mut Passage, read: &mut Read, span: &mut Span, at: At| {
        let mut done = std::mem::take(passage);
        if !done.text.trim().is_empty() {
            *span = span.after(&done, at);
            done.worked = *span != Span::None;
            read.passages.push(done);
        }
    };
    for (event, range) in Parser::new_ext(text, renderer.options()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(_)) => {
                flush(
                    &mut passage,
                    &mut read,
                    &mut span,
                    At::of(in_heading, items, in_table),
                );
                in_code = true;
            }
            Event::End(TagEnd::CodeBlock) => in_code = false,
            // A heading ends a worked example, and a heading that names one starts it.
            Event::Start(Tag::Heading { .. }) => {
                flush(
                    &mut passage,
                    &mut read,
                    &mut span,
                    At::of(in_heading, items, in_table),
                );
                in_heading = true;
            }
            Event::End(TagEnd::Heading(_)) => {
                flush(
                    &mut passage,
                    &mut read,
                    &mut span,
                    At::of(in_heading, items, in_table),
                );
                in_heading = false;
            }
            Event::Text(words) if in_code => read.code += figures(&words).len(),
            Event::Text(words) => {
                passage.pieces.push((passage.text.len(), range.start));
                passage.text.push_str(&words);
            }
            Event::Code(code) => {
                read.code += figures(&code).len();
                passage.text.push_str(HOLE);
            }
            Event::InlineMath(math) | Event::DisplayMath(math) => {
                read.math += figures(&math).len();
                passage.text.push_str(HOLE);
            }
            Event::SoftBreak | Event::HardBreak | Event::InlineHtml(_) => passage.text.push(' '),
            Event::Start(Tag::Strong) => {
                passage.bold_lead |= !in_table && passage.text.trim().is_empty();
            }
            Event::Start(Tag::Item) => {
                flush(
                    &mut passage,
                    &mut read,
                    &mut span,
                    At::of(in_heading, items, in_table),
                );
                items += 1;
            }
            Event::End(TagEnd::Item) => {
                flush(
                    &mut passage,
                    &mut read,
                    &mut span,
                    At::of(in_heading, items, in_table),
                );
                items = items.saturating_sub(1);
            }
            Event::Start(Tag::Emphasis | Tag::Strikethrough | Tag::Link { .. })
            | Event::End(
                TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link,
            ) => {}
            Event::Start(Tag::Table(_)) => {
                flush(
                    &mut passage,
                    &mut read,
                    &mut span,
                    At::of(in_heading, items, in_table),
                );
                // A table right after another shares its introducing passage.
                if let Some(before) = read.passages.last()
                    && before.across.is_none()
                {
                    intro = Some(before.text.replace(HOLE, " "));
                }
                heads.clear();
                in_table = true;
            }
            Event::End(TagEnd::Table) => in_table = false,
            Event::Start(Tag::TableHead) => {
                in_head = true;
                column = 0;
            }
            Event::End(TagEnd::TableHead) => in_head = false,
            Event::Start(Tag::TableRow) => {
                column = 0;
                label = None;
                row_from = read.passages.len();
            }
            Event::End(TagEnd::TableRow) => {
                let across = read.passages[row_from..]
                    .iter()
                    .map(|cell| cell.text.replace(HOLE, " "))
                    .collect::<Vec<_>>()
                    .join("; ");
                for cell in &mut read.passages[row_from..] {
                    cell.across = Some(across.clone());
                    cell.intro.clone_from(&intro);
                }
            }
            Event::End(TagEnd::TableCell) => {
                let cell = passage.text.replace(HOLE, " ").trim().to_owned();
                if in_head {
                    heads.push(cell);
                } else {
                    passage.head = heads.get(column).cloned();
                    if column == 0 {
                        label = Some(cell);
                    } else {
                        passage.row.clone_from(&label);
                    }
                }
                column += 1;
                flush(
                    &mut passage,
                    &mut read,
                    &mut span,
                    At::of(in_heading, items, in_table),
                );
            }
            _ => {
                if !in_table {
                    flush(
                        &mut passage,
                        &mut read,
                        &mut span,
                        At::of(in_heading, items, in_table),
                    );
                }
            }
        }
    }
    flush(
        &mut passage,
        &mut read,
        &mut span,
        At::of(in_heading, items, in_table),
    );
    read
}

/// What a passage is, for where a worked example ends ([`Span`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum At {
    /// A heading.
    Heading,
    /// A paragraph of its own, outside a list and a table.
    Paragraph,
    /// A list item's text or a table's cell.
    Inside,
}

impl At {
    fn of(in_heading: bool, items: usize, in_table: bool) -> Self {
        if in_heading {
            Self::Heading
        } else if items > 0 || in_table {
            Self::Inside
        } else {
            Self::Paragraph
        }
    }
}

/// The worked example a passage is part of, by what opened it ([`opens_worked`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Span {
    /// None.
    #[default]
    None,
    /// One a heading opened: it runs to the next heading or the next paragraph that opens with
    /// words in bold.
    Heading,
    /// One a paragraph opened: that paragraph, and the lists, tables and formulas right after it,
    /// to the next paragraph or heading.
    Paragraph,
}

impl Span {
    /// The span after `passage`, which is `at`, given the span before it.
    fn after(self, passage: &Passage, at: At) -> Self {
        let opens = opens_worked(&passage.text);
        // A paragraph that is only a formula belongs to the passage before it.
        let only_math = passage.text.replace(HOLE, "").trim().is_empty();
        match at {
            At::Heading if opens => Self::Heading,
            At::Heading => Self::None,
            At::Paragraph if opens => Self::Paragraph,
            At::Paragraph if only_math => self,
            At::Paragraph if self == Self::Heading && !passage.bold_lead => self,
            At::Paragraph => Self::None,
            At::Inside => self,
        }
    }
}

/// Whether a passage opens a worked example: its words start with `Worked example` or `A
/// worked example` (`**A worked example.** An altimeter on a pad…`, a heading `## A worked
/// example`). A list item or a table's cell doesn't open one. Its figures, and those of the
/// passages [`Span`] says it runs over, are the example's terms, written to the digits its
/// arithmetic needs.
fn opens_worked(text: &str) -> bool {
    let words = text.trim_start().to_lowercase();
    let words = words.strip_prefix("a ").unwrap_or(&words);
    // `Worked examples follow` names several to come, and opens none.
    words
        .strip_prefix("worked example")
        .is_some_and(|rest| rest.chars().next().is_none_or(|c| !c.is_alphanumeric()))
}

/// A figure in a run of text.
#[derive(Debug, Clone, PartialEq)]
struct Figure {
    /// Where its first character is, its sign included.
    at: usize,
    /// Where its digits end.
    end: usize,
    /// Its value.
    value: f64,
    /// Its decimals: the digits after its point, or minus the trailing zeros of a whole number.
    decimals: i32,
    /// What its form alone says it is, if anything.
    form: Form,
}

/// What a figure's form says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// A number.
    Number,
    /// A number in exponent form, `1e-9`.
    Exponent,
    /// A ratio of two whole numbers, `1/4`: the second is part of it.
    Ratio,
    /// Part of a name, a version, a date, a time of day or an order.
    Name,
}

/// The months, for a date in words.
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Whether `c` can be part of a word or a name a figure is written into.
fn wordy(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

/// The largest power of ten a figure in e-notation is read with. An `f64` ends near 1e308, so
/// for a figure a page could write a larger one reads the same, and it would overflow the count
/// of the figure's decimals.
const MOST_POWER: i32 = 400;

/// Every figure in `text`, in order.
fn figures(text: &str) -> Vec<Figure> {
    let bytes = text.as_bytes();
    let mut found: Vec<Figure> = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if !bytes[at].is_ascii_digit() {
            at += text[at..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        let start = at;
        // Whole digits, with grouping commas.
        let mut end = at;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        let grouped = |from: usize| {
            from + 3 < bytes.len()
                && bytes[from] == b','
                && bytes[from + 1..from + 4].iter().all(u8::is_ascii_digit)
                && bytes.get(from + 4).is_none_or(|b| !b.is_ascii_digit())
        };
        if end - start <= 3 {
            while grouped(end) {
                end += 4;
            }
        }
        let whole_end = end;
        // Decimals, and more dotted groups (a version).
        let mut dots = 0;
        let mut decimal_end = end;
        while end + 1 < bytes.len() && bytes[end] == b'.' && bytes[end + 1].is_ascii_digit() {
            end += 1;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            dots += 1;
            if dots == 1 {
                decimal_end = end;
            }
        }
        let mut form = if dots > 1 { Form::Name } else { Form::Number };
        // An exponent.
        let mut exponent = 0_i32;
        if form == Form::Number && end < bytes.len() && matches!(bytes[end], b'e' | b'E') {
            let rest = &text[end + 1..];
            let sign_len = rest
                .chars()
                .next()
                .filter(|c| matches!(c, '+' | '-' | '−'))
                .map_or(0, char::len_utf8);
            let digits = rest[sign_len..]
                .bytes()
                .take_while(u8::is_ascii_digit)
                .count();
            let after = rest[sign_len + digits..].chars().next();
            if digits > 0 && after.is_none_or(|c| !wordy(c)) {
                // A power too long to parse is past any number's range, as 400 is: an `f64`
                // ends near 1e308, and the cap keeps the arithmetic on the decimals in range.
                let power = rest[sign_len..sign_len + digits]
                    .parse::<i32>()
                    .map_or(MOST_POWER, |power| power.min(MOST_POWER));
                exponent = if sign_len > 0 && !rest.starts_with('+') {
                    -power
                } else {
                    power
                };
                end += 1 + sign_len + digits;
                form = Form::Exponent;
            }
        }
        let before = text[..start].chars().next_back();
        let before2 = before.and_then(|b| text[..start - b.len_utf8()].chars().next_back());
        let after = text[end..].chars().next();
        let after2 = after.and_then(|a| text[end + a.len_utf8()..].chars().next());
        // A sign: a minus or a plus that doesn't join the figure to what is before it.
        let mut sign = 1.0;
        let mut first = start;
        if let Some(b) = before
            && matches!(b, '-' | '−' | '+')
            && before2.is_none_or(|c| !(c.is_alphanumeric() || matches!(c, ')' | ']' | '_')))
        {
            first = start - b.len_utf8();
            if b != '+' {
                sign = -1.0;
            }
        }
        let joined_before = match before {
            Some(b) if wordy(b) || matches!(b, '#' | '§' | '@' | '^' | '=' | '\\') => true,
            // `ADR-389`, `x86-64`, `2026-10-04`, `M0.9`: a hyphen, a point, a colon or a slash
            // after a letter or a digit, with no space, joins a name's parts.
            Some('-' | '.' | ':' | '/' | '_') => before2.is_some_and(|c| c.is_alphanumeric()),
            _ => false,
        };
        let joined_after = match after {
            // `17th`, `131G84`, `3D`, `2x`.
            Some(a) if wordy(a) => true,
            // `64-bit`, `2026-10-04`, `15:30`, `1/4`.
            Some('-' | ':') => after2.is_some_and(|c| c.is_alphanumeric()),
            _ => false,
        };
        // A figure glued to a word is part of a name, an exponent's too: `RM A52E22` is a
        // report's number, not 52 × 10²².
        if matches!(form, Form::Number | Form::Exponent) && (joined_before || joined_after) {
            form = Form::Name;
        }
        if form == Form::Number && after == Some('/') && after2.is_some_and(|c| c.is_ascii_digit())
        {
            form = Form::Ratio;
        }
        let digits: String = text[start..decimal_end]
            .chars()
            .filter(|c| *c != ',')
            .collect();
        let magnitude: f64 = digits.parse().unwrap_or(0.0);
        let mut decimals = i32::try_from(decimal_end.saturating_sub(whole_end + 1)).unwrap_or(0);
        if decimal_end == whole_end {
            let whole: String = text[start..whole_end]
                .chars()
                .filter(|c| *c != ',')
                .collect();
            let zeros = whole.len() - whole.trim_end_matches('0').len();
            decimals = if whole.trim_end_matches('0').is_empty() {
                0
            } else {
                -i32::try_from(zeros).unwrap_or(0)
            };
        }
        found.push(Figure {
            at: first,
            end,
            value: sign * magnitude * 10f64.powi(exponent),
            decimals: decimals.saturating_sub(exponent),
            form,
        });
        at = end.max(at + 1);
    }
    found
}

/// The unit right after a figure that ends at `end`, if [`UNITS`] has it: the unit as written,
/// its row, and where it ends. A space, a no-break space or a hyphen may stand between.
fn unit_after(text: &str, end: usize) -> Option<(&'static str, Dim, f64, usize)> {
    let rest = &text[end..];
    let gap = rest
        .chars()
        .next()
        .filter(|c| matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '-'))
        .map_or(0, char::len_utf8);
    let rest = &rest[gap..];
    UNITS
        .iter()
        .filter(|(unit, _, _)| {
            rest.starts_with(unit)
                && rest[unit.len()..].chars().next().is_none_or(|c| {
                    !(c.is_alphanumeric() || matches!(c, '/' | '²' | '³' | '·' | '°'))
                        || (*unit == "°" && !matches!(c, 'C' | 'F'))
                })
        })
        .max_by_key(|(unit, _, _)| unit.len())
        .map(|(unit, dim, factor)| (*unit, *dim, *factor, end + gap + unit.len()))
        // `in` is a word far more often than inches: inches only after a figure with a space or
        // in a bracket's conversion, never before another word that makes it a preposition.
        .filter(|(unit, _, _, unit_end)| *unit != "in" || !preposition(&text[*unit_end..]))
}

/// Whether the text after an `in` reads on as a sentence does (`3 in a row`, `2 in every 5`), so
/// the `in` is a word, not inches: a space and then a letter or a digit.
fn preposition(after: &str) -> bool {
    let mut chars = after.chars();
    chars.next() == Some(' ')
        && chars
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '⌷')
}

/// The unit a table's head gives its column: in brackets, or after its last comma.
fn head_unit(head: &str) -> Option<Unit> {
    let candidates = [
        head.rfind('(').map(|at| &head[at + 1..]),
        head.rfind(", ").map(|at| &head[at + 2..]),
        head.rfind(" in ").map(|at| &head[at + 4..]),
    ];
    candidates.into_iter().flatten().find_map(|place| {
        // The unit, as if a figure stood right before it.
        let text = format!("0 {place}");
        unit_after(&text, 1).map(|(unit, dim, factor, _)| (unit, dim, factor))
    })
}

/// A figure with what the check read around it.
#[derive(Debug)]
struct Seen<'a> {
    figure: Figure,
    /// Its unit, as written, with what it measures and its size in base units.
    unit: Option<Unit>,
    /// The figure as written, with its unit if one follows it.
    written: String,
    /// The sentence it is in.
    sentence: &'a str,
    /// Where in the sentence it starts and ends (its unit included).
    span: (usize, usize),
    /// Where in its passage it starts and ends (its unit included).
    place: (usize, usize),
    /// The word before it, or before the first figure of the range or the list it is in.
    lead: &'a str,
    /// Whether the words beside it make it a difference from something.
    differs: bool,
    /// Whether the words before it make it a bound ([`bounded`]): `within 1e-9`, `at most 0.2`.
    bounded: bool,
    /// Whether `times` follows it, or the last figure of its range: a ratio.
    times: bool,
    /// For a bracket's conversion, the place of the figure it converts, in base units: `10.0`
    /// for the tens of meters of `3,890 m (12,760 ft)`.
    converts: Option<f64>,
    /// For a bracket's conversion of one figure (not a range's or a list's), the figure it
    /// converts: its value in base units (`3,890.0` there), as written with no sign, and its
    /// unit's size in base units.
    converted: Option<(f64, &'a str, f64)>,
}

/// The start and end of the sentence around the bytes `at..end` of `text`. A sentence ends at a
/// point, a question mark or an exclamation mark before a space and a capital, a bracket, a
/// quote or the text's end; a point inside a figure or after a short form (`e.g.`) isn't one.
fn sentence_bounds(text: &str, at: usize, end: usize) -> (usize, usize) {
    let stops = |index: usize, c: char| -> bool {
        if !matches!(c, '.' | '?' | '!') {
            return false;
        }
        let mut after = text[index + c.len_utf8()..].chars();
        let (Some(space), next) = (after.next(), after.next()) else {
            return true;
        };
        let before = &text[..index];
        space.is_whitespace()
            && next.is_none_or(|n| n.is_uppercase() || matches!(n, '(' | '[' | '"' | '“' | '⌷'))
            && ![
                "e.g", "i.e", " vs", " pp", " p", " No", " approx", " Fig", " Eq", " St",
            ]
            .iter()
            .any(|short| before.ends_with(short))
    };
    let start = text[..at]
        .char_indices()
        .rev()
        .find(|(index, c)| stops(*index, *c))
        .map_or(0, |(index, c)| index + c.len_utf8());
    let stop = text[end..]
        .char_indices()
        .find(|(index, c)| stops(end + index, *c))
        .map_or(text.len(), |(index, _)| end + index);
    (start, stop)
}

/// Words a figure is placed by, in lower case, and where the figure stands in them. `label` is
/// set for a table's head or a row's label, which name what their cells hold in fewer words.
struct Context {
    words: String,
    span: (usize, usize),
    label: bool,
}

impl Context {
    fn new(words: &str, span: (usize, usize), label: bool) -> Self {
        // Lower-casing and the straight apostrophe change a text's length, so the words before
        // the figure, the figure and the words after it are each changed apart, and the span is
        // where the figure then stands.
        let plain = |text: &str| text.to_lowercase().replace('’', "'");
        let boundary = |at: usize| {
            let mut at = at.min(words.len());
            while !words.is_char_boundary(at) {
                at -= 1;
            }
            at
        };
        let (start, end) = (boundary(span.0), boundary(span.1.max(span.0)));
        let before = plain(&words[..start]);
        let figure = plain(&words[start..end]);
        let span = (before.len(), before.len() + figure.len());
        Self {
            words: format!("{before}{figure}{}", plain(&words[end..])),
            span,
            label,
        }
    }

    /// How far the nearest of `cues` stands from the figure, in bytes, if any is there. A cue
    /// after the figure counts half as far again as one before it, since a sentence names a
    /// quantity before its value more often than after.
    fn nearest(&self, cues: &[&str]) -> Option<usize> {
        cues.iter()
            .flat_map(|cue| self.found(cue.trim_end(), cue.ends_with(' ')))
            .min()
    }

    /// How far the nearest of `cues` that stands before the figure is from it, if any is there.
    fn nearest_before(&self, cues: &[&str]) -> Option<usize> {
        Self {
            words: self.words[..self.span.0].to_owned(),
            span: (self.span.0, self.span.0),
            label: self.label,
        }
        .nearest(cues)
    }

    /// The distances of each place `cue` stands at a word's start; with `whole`, as a whole word.
    fn found(&self, cue: &str, whole: bool) -> Vec<usize> {
        let words = self.words.as_str();
        let mut distances = Vec::new();
        let mut from = 0;
        while let Some(found) = words[from..].find(cue) {
            let start = from + found;
            let stop = start + cue.len();
            from = stop;
            let starts = words[..start].chars().next_back().is_none_or(|c| !wordy(c));
            let ends = !whole || words[stop..].chars().next().is_none_or(|c| !wordy(c));
            if starts && ends {
                distances.push(if stop + 1 >= self.span.0 && stop <= self.span.0 {
                    // The very word before the figure: `more than 5%`.
                    0
                } else if stop <= self.span.0 {
                    self.span.0 - stop
                } else if start <= self.span.1 + 1 {
                    // Inside the figure's own words, or the very next word after it: `0.58 s
                    // after apogee`, `a 90% interval`.
                    0
                } else {
                    (start - self.span.1) * 3 / 2 + 1
                });
            }
        }
        distances
    }

    /// Whether one of [`AVERAGED`]'s words stands in the figure's own clause: the part of these
    /// words, between semicolons, that holds the figure.
    fn averaged(&self) -> bool {
        let start = self.words[..self.span.0].rfind(';').map_or(0, |at| at + 1);
        let end = self.words[self.span.1..]
            .find(';')
            .map_or(self.words.len(), |at| self.span.1 + at);
        let clause = Self {
            words: self.words[start..end].to_owned(),
            span: (self.span.0 - start, self.span.1 - start),
            label: false,
        };
        clause.nearest(AVERAGED).is_some()
    }

    /// How far the nearest code's name that a figure is compared with stands: any name in a
    /// label, and in a sentence one right after one of [`TOWARD`]'s words.
    fn nearest_code(&self) -> Option<usize> {
        let words = self.words.as_str();
        let mut best: Option<usize> = None;
        for code in CODES {
            let mut from = 0;
            while let Some(found) = words[from..].find(code) {
                let start = from + found;
                from = start + code.len();
                let toward = words[..start]
                    .split_whitespace()
                    .next_back()
                    .is_some_and(|word| TOWARD.contains(&word));
                if self.label || toward {
                    let distance = if from <= self.span.0 {
                        self.span.0 - from
                    } else if start >= self.span.1 {
                        (start - self.span.1) * 3 / 2 + 1
                    } else {
                        0
                    };
                    best = Some(best.map_or(distance, |b| b.min(distance)));
                }
            }
        }
        best
    }
}

/// The words that make an error against logs a mean's, a median's or an RMS's.
const AVERAGED: &[&str] = &["average", "mean ", "median", "rms", "typical", "overall"];

/// The kind of a difference, by what the nearest words say it is taken against: a log (an
/// apogee error, for a percentage), another code or run, or a published figure. The first of
/// `contexts` that names any of the three decides.
fn compared(contexts: &[Context], dim: Dim) -> Placed {
    for context in contexts {
        let logs = context.nearest(AGAINST_LOGS);
        let codes = [context.nearest(AGAINST_CODES), context.nearest_code()]
            .into_iter()
            .flatten()
            .min();
        let references = context.nearest(AGAINST_REFERENCES);
        let Some(least) = [logs, codes, references].into_iter().flatten().min() else {
            continue;
        };
        // An error against a log is the one percentage with a sourced uncertainty, so a log's
        // word in the context wins over a word that only hints at another run (`without`,
        // `moves`); a code's name the figure is compared with still wins if it is nearer.
        let named = context.nearest_code();
        let logs_win = logs.is_some() && named.is_none_or(|n| logs.is_some_and(|l| l <= n));
        return Placed::Kind(if logs_win || logs == Some(least) {
            if dim != Dim::Percent {
                &DIFFERENCE
            } else if contexts.first().is_some_and(Context::averaged) {
                &ERROR_MEAN
            } else {
                &ERROR_FLIGHT
            }
        } else if codes == Some(least) {
            &AGREEMENT
        } else {
            &DIFFERENCE
        });
    }
    Placed::Unknown
}

/// Which of a quantity's two kinds a figure is: the nearer of [`LOGGED`]'s and [`SIMULATED`]'s
/// words in the first of `contexts` that holds either, and `simulated` if none does.
fn flown(contexts: &[Context], logged: &'static Kind, simulated: &'static Kind) -> Placed {
    for context in contexts {
        match (context.nearest(LOGGED), context.nearest(SIMULATED)) {
            (Some(l), Some(s)) => return Placed::Kind(if l <= s { logged } else { simulated }),
            (Some(_), None) => return Placed::Kind(logged),
            (None, Some(_)) => return Placed::Kind(simulated),
            (None, None) => {}
        }
    }
    Placed::Kind(simulated)
}

/// The place [`RULES`] give a figure of `dim`: the rule whose cue is nearest in the first of
/// `contexts` that holds a cue of any rule for `dim`. The first of `contexts` is the figure's
/// sentence. [`SET`]'s words count only there and in a table's head or row, which speak of the
/// figure itself; a limit named elsewhere in the paragraph (`the 5% target`) sets nothing about
/// a result beside it. [`MACH`] counts only before the figure.
fn by_rules(contexts: &[Context], dim: Dim) -> Placed {
    by_rules_without(contexts, dim, None)
}

/// [`by_rules`] with the rules of one list of cues left out: `Some(SET)` asks what a figure
/// would be but for a setting's words ([`placed_by_words`]).
fn by_rules_without(contexts: &[Context], dim: Dim, without: Option<&[&str]>) -> Placed {
    for (index, context) in contexts.iter().enumerate() {
        let own = index == 0 || context.label;
        let mut best: Option<(usize, To)> = None;
        for rule in RULES {
            if without.is_some_and(|cues| rule.cues == cues) {
                continue;
            }
            let distance = if rule.cues == MACH {
                context.nearest_before(rule.cues)
            } else if rule.cues == SET && !own {
                None
            } else {
                context.nearest(rule.cues)
            };
            if rule.dims.contains(&dim)
                && let Some(distance) = distance
                && best.is_none_or(|(b, _)| distance < b)
            {
                best = Some((distance, rule.to));
            }
        }
        if let Some((_, to)) = best {
            return match to {
                To::Kind(kind) => Placed::Kind(kind),
                To::Left(left) => Placed::Left(left),
                To::Flown { logged, simulated } => flown(contexts, logged, simulated),
                To::Compared => compared(contexts, dim),
            };
        }
    }
    Placed::Unknown
}

/// The most decimals a figure of `value`, in a unit of `factor` base units, may have for a kind
/// known to `known`: the GUM's ceiling, `1 − floor(log10(u))` with `u` the uncertainty in the
/// figure's unit. A bound ([`Known::Bound`]) keeps one significant digit, `−floor(log10(|value|))`
/// decimals: `1e-9`, `0.3 m` and `2%` pass, `2.5e-9`, `0.25 m` and `1.25%` don't. `None` where
/// the kind has no uncertainty to hold it to, or the value is zero and the uncertainty a share of
/// it or the bound itself.
pub(super) fn most_decimals(known: Known, value: f64, factor: f64) -> Option<i32> {
    let u = match known {
        Known::Relative(share) => share * value.abs(),
        Known::Absolute(u) => u / factor,
        Known::Bound => {
            let size = value.abs();
            return if size.is_finite() && size > 0.0 {
                Some(-exponent(size)?)
            } else {
                None
            };
        }
        Known::Unsourced(_) => return None,
    };
    if !(u.is_finite() && u > 0.0) {
        return None;
    }
    Some(1 - exponent(u)?)
}

/// The floor of the base-10 logarithm of a positive, finite `u`: the power of ten of its first
/// significant digit. It is read from the number's shortest decimal form, which is the same on
/// every platform, where `log10` of a number one step below a power of ten is not.
fn exponent(u: f64) -> Option<i32> {
    let written = format!("{u:e}");
    written
        .split_once('e')
        .and_then(|(_, power)| power.parse().ok())
}

/// `value` rounded half away from zero to `decimals` (negative: to tens, hundreds), as a page
/// writes it: digits grouped in threes, a real minus sign.
pub(super) fn rounded(value: f64, decimals: i32) -> String {
    let scale = 10f64.powi(decimals);
    let scaled = (value.abs() * scale).round() / scale;
    let shown = usize::try_from(decimals.max(0)).unwrap_or(0);
    let plain = format!("{scaled:.shown$}");
    let (whole, fraction) = plain.split_once('.').unwrap_or((&plain, ""));
    let mut grouped = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) && whole.len() > 3 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    let sign = if value < 0.0 && scaled != 0.0 {
        "−"
    } else {
        ""
    };
    if fraction.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}.{fraction}")
    }
}

/// `value` rounded away from zero to `decimals`, as a bound is (one digit, rounded outward:
/// `docs/research/figure-digits-by-kind.md` §3), and written as [`rounded`] writes it: `0.25` to
/// one decimal is `0.3`, `0.21` is `0.3` too, and `0.95` is `1`. A value already at `decimals` is kept: it is read from
/// its shortest decimal form, so `0.3` isn't pushed to `0.4` by its binary error.
pub(super) fn rounded_outward(value: f64, decimals: i32) -> String {
    let size = value.abs();
    let written = rounded(size, decimals);
    let kept: f64 = written.replace(',', "").parse().unwrap_or(f64::NAN);
    let up = if kept >= size {
        kept
    } else {
        kept + 10f64.powi(-decimals)
    };
    // A bound that rounds up to the next power of ten has one digit fewer after the point. It
    // is read from `up` as written, since `0.09 + 0.01` falls just short of `0.1` in binary.
    let written: f64 = rounded(up, decimals).replace(',', "").parse().unwrap_or(up);
    let decimals = match exponent(written) {
        Some(power) if -power < decimals => -power,
        _ => decimals,
    };
    let sign = if value < 0.0 { "−" } else { "" };
    format!("{sign}{}", rounded(up, decimals))
}

/// A positive `value` rounded away from zero to its first significant digit, as a bound is
/// written: `0.019` is `0.02`, `0.12` is `0.2`, `0.95` is `1` and `0.3` stays `0.3`. It is read
/// from the value's shortest decimal form, so a value already at one digit isn't pushed up by
/// its binary error. `NaN` where `value` isn't positive and finite.
pub(super) fn outward(value: f64) -> f64 {
    if !(value.is_finite() && value > 0.0) {
        return f64::NAN;
    }
    let Some(power) = exponent(value) else {
        return f64::NAN;
    };
    rounded_outward(value, -power)
        .replace(',', "")
        .parse()
        .unwrap_or(f64::NAN)
}

/// A bound in exponent form rounded outward to one digit and written as a page writes it:
/// `2.5e-9` is `3e-9`, `9.5e-7` is `1e-6`.
fn exponent_outward(value: f64) -> String {
    let rounded = outward(value.abs());
    let sign = if value < 0.0 { "−" } else { "" };
    match exponent(rounded) {
        Some(power) => {
            let mantissa = (rounded / 10f64.powi(power)).round();
            format!("{sign}{mantissa}e{power}")
        }
        None => rounded.to_string(),
    }
}

/// One figure placed one by one, a `[[figure]]` table of [`LISTED`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Listing {
    /// The file, from the workspace root.
    page: String,
    /// The figure as written, with its unit if it has one: `1.6 milliseconds`.
    figure: String,
    /// Words of the figure's sentence that tell it from the page's other figures written the
    /// same, or, for a cell of a table's body, its row's first cell whole; empty when it is the
    /// only one. A line that places two figures fails.
    #[serde(default)]
    near: String,
    /// Where it goes: a kind's name, or `name`, `count`, `chosen`, `constant` or `worked`.
    is: String,
    /// Why, in a sentence.
    why: String,
    /// How many figures it placed, counted as the check runs.
    #[serde(skip)]
    used: std::cell::Cell<usize>,
}

/// [`LISTED`]'s file.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Listings {
    #[serde(default)]
    figure: Vec<Listing>,
}

impl Listing {
    /// Whether this line places `seen`, a figure of `passage` on `file`: the same page, the
    /// figure as written, and `near` empty, words of the figure's sentence, or a table cell's
    /// row label whole. The check and its probe test both ask this, so the test skips exactly
    /// the figures the check places by a line (#1732).
    fn places(&self, file: &str, passage: &Passage, seen: &Seen<'_>) -> bool {
        self.page == file
            && self.figure == seen.written
            && (self.near.is_empty()
                || seen.sentence.contains(&self.near)
                || passage.row.as_deref() == Some(self.near.as_str()))
    }

    /// Where the listing puts its figure, or what is wrong with its `is`.
    fn place(&self) -> Result<Placed, String> {
        let left = match self.is.as_str() {
            "name" => Some(Left::Name),
            "count" => Some(Left::Count),
            "chosen" => Some(Left::Chosen),
            "constant" => Some(Left::Constant),
            "worked" => Some(Left::Worked),
            _ => None,
        };
        if left.is_some() {
            // One by one is its own class in the counts, whatever reason the line gives.
            return Ok(Placed::Left(Left::Listed));
        }
        KINDS
            .iter()
            .find(|kind| kind.name == self.is)
            .map(|kind| Placed::Kind(kind))
            .ok_or_else(|| {
                format!(
                    "{LISTED}: `{}` on {}: `is = \"{}\"` is no kind's name, nor `name`, `count`, \
                     `chosen`, `constant` or `worked`",
                    self.figure, self.page, self.is
                )
            })
    }
}

/// What the pages an increment brings in hold today, read by the rules as they stand.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Later {
    /// The pages, whole or in part.
    pub(super) pages: usize,
    /// Of those, the pages whose part from a heading on is all that is held later
    /// ([`HELD_FROM`]).
    pub(super) parts: usize,
    /// Their figures outside code and math.
    pub(super) figures: usize,
    /// Those no rule places yet.
    pub(super) unplaced: usize,
    /// Those placed in a kind and quoted past it.
    pub(super) past: usize,
}

impl Later {
    /// The pages in words: `1 page`, `9 pages`, `part of 1 page`, `10 pages, 1 of them in part`.
    fn pages_words(&self) -> String {
        let pages = if self.pages == 1 {
            "1 page".to_owned()
        } else {
            format!("{} pages", self.pages)
        };
        match self.parts {
            0 => pages,
            parts if parts == self.pages => format!("part of {pages}"),
            parts => format!("{pages}, {parts} of them in part"),
        }
    }
}

/// What the check counted.
#[derive(Debug, Default)]
pub(super) struct Tally {
    /// The files read.
    pub(super) files: usize,
    /// Every figure read, code and math included.
    pub(super) figures: usize,
    /// Figures held to a kind with a sourced uncertainty, by the kind's name.
    pub(super) held: BTreeMap<&'static str, usize>,
    /// Figures no kind's digits hold, by the kind's name: of a kind with no sourced uncertainty,
    /// or a zero in [`Tally::zeros`].
    pub(super) unheld: BTreeMap<&'static str, usize>,
    /// Of [`Tally::unheld`], the zeros of a kind known to a share of its value, or of a bound,
    /// which hold no digits of a zero, by the kind's name.
    pub(super) zeros: BTreeMap<&'static str, usize>,
    /// Figures left alone, by class.
    pub(super) left: BTreeMap<Left, usize>,
    /// The pages of the contents the check doesn't hold yet, by the increment that brings them
    /// in.
    pub(super) later: BTreeMap<&'static str, Later>,
    /// Each page the check doesn't hold yet, as `file: counts`, for `site --digits`.
    pub(super) later_pages: Vec<String>,
    /// What is wrong, as `file:line: message`.
    pub(super) problems: Vec<String>,
    /// Every figure outside code and math with where it was placed, as `file:line: figure:
    /// place`, for `site --digits`.
    pub(super) placed: Vec<String>,
}

impl Tally {
    /// The lines the site check prints when the pages pass.
    pub(super) fn lines(&self) -> Vec<String> {
        let held: usize = self.held.values().sum();
        let zeros: usize = self.zeros.values().sum();
        // The figures no kind's digits hold, by why: their kind's uncertainty is unsourced; the
        // rest are the zeros.
        let unsourced: usize = self
            .unheld
            .iter()
            .filter(|(name, _)| {
                KINDS
                    .iter()
                    .any(|kind| kind.name == **name && matches!(kind.known, Known::Unsourced(_)))
            })
            .map(|(_, count)| count)
            .sum();
        let left: usize = self.left.values().sum();
        let scope = if self.later_pages.is_empty() {
            "both READMEs and every page of the contents"
        } else {
            "both READMEs and every page of the contents but those a later increment brings in"
        };
        let mut lines = vec![format!(
            "site digits: {} figures read in {} files ({scope}): {held} held to their kind's \
             digits, {unsourced} of a kind with no sourced uncertainty yet, {zeros} zeros of a \
             kind known to a share of its value or bounds of zero, {left} left alone, none of a kind the check can't tell",
            self.figures, self.files
        )];
        for (name, count) in &self.held {
            lines.push(format!("  held: {count} of the kind \"{name}\""));
        }
        for (name, count) in &self.unheld {
            let kind = KINDS.iter().find(|kind| kind.name == *name);
            let why = match kind.map(|kind| kind.known) {
                Some(Known::Unsourced(issue)) => format!("no sourced uncertainty, #{issue}"),
                Some(Known::Bound) => "zeros, which a bound's one digit doesn't hold".to_owned(),
                _ => "zeros, which a share of the value holds to no digits".to_owned(),
            };
            lines.push(format!(
                "  not held: {count} of the kind \"{name}\" ({why})"
            ));
        }
        for class in Left::ALL {
            let count = self.left.get(&class).copied().unwrap_or(0);
            lines.push(format!("  left alone: {count} {}", class.why()));
        }
        let mut later: Vec<_> = self.later.iter().collect();
        // By the increment's number: `M0.9g10` after `M0.9g9`.
        later.sort_by_key(|(increment, _)| {
            let number: String = increment
                .split('g')
                .nth(1)
                .unwrap_or("")
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            number.parse::<u32>().ok()
        });
        let mut all = Later::default();
        for held in self.later.values() {
            all.pages += held.pages;
            all.parts += held.parts;
            all.figures += held.figures;
            all.unplaced += held.unplaced;
            all.past += held.past;
        }
        if all.pages > 0 {
            lines.push(format!(
                "  not held yet, in all: {} of the contents, with {} figures outside code and \
                 math; read by today's rules, {} of them have no kind and {} are past their \
                 kind's digits",
                all.pages_words(),
                all.figures,
                all.unplaced,
                all.past
            ));
        }
        for (increment, held) in later {
            lines.push(format!(
                "  not held yet ({increment}): {} of the contents, with {} figures outside code \
                 and math; read by today's rules, {} of them have no kind and {} are past their \
                 kind's digits",
                held.pages_words(),
                held.figures,
                held.unplaced,
                held.past
            ));
        }
        lines
    }
}

/// Reads `text`, a page or the part of one (`part`) the check doesn't hold yet, apart from the
/// pages held, so nothing in it fails the check or uses a line of the list, and adds what it
/// holds to `tally`'s count for `increment`.
fn later(file: &str, text: &str, increment: &'static str, part: bool, tally: &mut Tally) {
    let mut apart = Tally::default();
    check_text(file, text, Renderer::Site, &[], &mut apart);
    let unplaced = apart
        .problems
        .iter()
        .filter(|problem| problem.contains("can't tell what kind"))
        .count();
    let page = Later {
        pages: 1,
        parts: usize::from(part),
        figures: apart.placed.len(),
        unplaced,
        past: apart.problems.len() - unplaced,
    };
    tally.later_pages.push(format!(
        "{file}: {}not held until {increment}: {} figures outside code and math, {} with no \
         kind, {} past their kind's digits",
        if part {
            "its part from a heading on "
        } else {
            ""
        },
        page.figures,
        page.unplaced,
        page.past
    ));
    let sum = tally.later.entry(increment).or_default();
    sum.pages += page.pages;
    sum.parts += page.parts;
    sum.figures += page.figures;
    sum.unplaced += page.unplaced;
    sum.past += page.past;
}

/// Reads [`LISTED`].
fn listings(root: &Path) -> Result<Listings, String> {
    let text = fs::read_to_string(root.join(LISTED))
        .map_err(|err| format!("could not read {LISTED}: {err}"))?;
    toml::from_str(&text).map_err(|err| format!("{LISTED}: {err}"))
}

/// Checks the files the digits rule holds: both READMEs and each page of `pages` (the site's
/// contents, relative to `source`) that [`HELD_LATER`] doesn't name, of a page [`HELD_FROM`]
/// names only its part held.
pub(super) fn check(root: &Path, source: &str, pages: &[String]) -> Result<Tally, String> {
    check_in(root, source, pages, &HELD_LATER)
}

/// [`check`] with `held_later` in place of [`HELD_LATER`], so a test can count a page held later.
pub(super) fn check_in(
    root: &Path,
    source: &str,
    pages: &[String],
    held_later: &[(&str, &'static str)],
) -> Result<Tally, String> {
    let listed = listings(root)?;
    let mut tally = Tally::default();
    for listing in &listed.figure {
        if let Err(problem) = listing.place() {
            tally.problems.push(problem);
        }
        if listing.why.split_whitespace().count() < 3 {
            tally.problems.push(format!(
                "{LISTED}: `{}` on {}: `why` gives no reason",
                listing.figure, listing.page
            ));
        }
    }
    for readme in super::READMES {
        let text = fs::read_to_string(root.join(readme))
            .map_err(|err| format!("could not read {readme}: {err}"))?;
        tally.files += 1;
        check_text(readme, &text, Renderer::GitHub, &listed.figure, &mut tally);
    }
    for page in pages {
        let file = format!("{source}/{page}");
        let text = fs::read_to_string(root.join(&file))
            .map_err(|err| format!("could not read {file}: {err}"))?;
        if let Some(increment) = brought_in_by_in(held_later, page) {
            later(&file, &text, increment, false, &mut tally);
            continue;
        }
        let (part, rest) = match held_part(page, &text) {
            Ok(split) => split,
            Err(problem) => {
                tally.problems.push(problem);
                continue;
            }
        };
        tally.files += 1;
        check_text(&file, &part, Renderer::Site, &listed.figure, &mut tally);
        if let Some((rest, increment)) = rest {
            later(&file, rest, increment, true, &mut tally);
        }
    }
    for listing in &listed.figure {
        let near = if listing.near.is_empty() {
            String::new()
        } else {
            format!(" near `{}`", listing.near)
        };
        if listing.used.get() > 1 {
            tally.problems.push(format!(
                "{LISTED}: `{}` on {}{near} places {} figures, and a line places one: give it \
                 `near` words only one of their sentences has, and the others a line each (two \
                 in one sentence: reword the page)",
                listing.figure,
                listing.page,
                listing.used.get()
            ));
        }
        if listing.used.get() == 0 {
            tally.problems.push(format!(
                "{LISTED}: `{}` on {}{near} places no figure: the page no longer holds it, so \
                 take the line out",
                listing.figure, listing.page
            ));
        }
    }
    Ok(tally)
}

/// Checks one file's text, adding to `tally`.
fn check_text(file: &str, text: &str, renderer: Renderer, listed: &[Listing], tally: &mut Tally) {
    let line = super::line_index(text);
    let read = read(text, renderer);
    tally.figures += read.code + read.math;
    *tally.left.entry(Left::Code).or_default() += read.code;
    *tally.left.entry(Left::Math).or_default() += read.math;
    for passage in &read.passages {
        check_passage(file, &line, passage, listed, tally);
    }
}

/// Checks one passage of a file, adding to `tally` and counting each listing it uses. `line`
/// gives the line of a byte offset in the page. A passage's problems come from what is given
/// here: the passage as [`read`] made it from the whole page (a table's cell carries its row,
/// its column's head and the paragraph before the table), the file's name, `line` and `listed`.
/// [`check_text`] gives a page's problems by calling this on each passage in turn.
fn check_passage(
    file: &str,
    line: &dyn Fn(usize) -> usize,
    passage: &Passage,
    listed: &[Listing],
    tally: &mut Tally,
) {
    for (seen, placed) in place_all(passage) {
        tally.figures += 1;
        let listing = listed
            .iter()
            .find(|listing| listing.places(file, passage, &seen));
        let placed = match listing {
            Some(listing) => {
                listing.used.set(listing.used.get() + 1);
                listing.place().unwrap_or(placed)
            }
            None => placed,
        };
        let at = line(passage.source(seen.figure.at));
        tally.placed.push(format!(
            "{file}:{at}: `{}`: {} | {}",
            seen.written,
            match placed {
                Placed::Kind(kind) => kind.name,
                Placed::Left(left) => left.why(),
                Placed::Unknown => "not placed",
            },
            around(seen.sentence, seen.span)
        ));
        match placed {
            Placed::Left(left) => *tally.left.entry(left).or_default() += 1,
            Placed::Unknown => tally.problems.push(format!(
                "{file}:{at}: `{}`: the digits check can't tell what kind of figure this is \
                     from its sentence, `{}`: name the quantity beside it, or place it in \
                     {LISTED} with the reason (docs/writing.md, *Digits*)",
                seen.written,
                seen.sentence.trim()
            )),
            Placed::Kind(kind) => match allowed_decimals(kind, &seen) {
                None => {
                    *tally.unheld.entry(kind.name).or_default() += 1;
                    if !matches!(kind.known, Known::Unsourced(_)) {
                        *tally.zeros.entry(kind.name).or_default() += 1;
                    }
                }
                Some(most) if seen.figure.decimals <= most => {
                    match inward_conversion(kind, &seen, most) {
                        Some(want) => {
                            let unit = seen.unit.map_or("", |(unit, _, _)| unit);
                            tally.problems.push(format!(
                                "{file}:{at}: `{}` converts a bound inward: a bound is never \
                                 rounded toward agreement, in another unit either, so write \
                                 `{want} {unit}` (ADR-402; docs/writing.md, *Digits*)",
                                seen.written
                            ));
                        }
                        None => *tally.held.entry(kind.name).or_default() += 1,
                    }
                }
                Some(most) => {
                    let unit = seen.unit.map_or("", |(unit, _, _)| unit);
                    let space = if matches!(unit, "%" | "°" | "") {
                        ""
                    } else {
                        " "
                    };
                    tally.problems.push(format!(
                        "{file}:{at}: `{}` has more digits than its kind is known to: \
                                 {} is known to {} ({}), which allows `{}{space}{unit}` \
                                 (docs/writing.md, *Digits*)",
                        seen.written,
                        kind.name,
                        kind.words,
                        kind.source,
                        if kind.known == Known::Bound && seen.figure.form == Form::Exponent {
                            exponent_outward(seen.figure.value)
                        } else if kind.known == Known::Bound {
                            rounded_outward(seen.figure.value, most)
                        } else {
                            rounded(seen.figure.value, most)
                        },
                    ));
                }
            },
        }
    }
}

/// The most decimals a figure placed as `kind` may have: its kind's ([`most_decimals`]); or,
/// for a bracket's conversion of a kind held to its uncertainty, the place of the figure it
/// converts, as the units check holds a conversion to (ADR-393; M0.9g8): the largest power of
/// ten within that place, in the conversion's own unit. So `3,890 m (12,760 ft)` passes, where
/// the feet alone would be held to hundreds and the units check refuses `12,800 ft` for tens of
/// meters. A bound's conversion keeps the fewest decimals at which the units check accepts it
/// rounded outward ([`bound_conversion_decimals`]): one digit where that converts, more where
/// it doesn't, so `3 mm (0.12 in)` passes where `0.2 in` is refused and `0.1 in` is inside the
/// bound (ADR-402).
fn allowed_decimals(kind: &Kind, seen: &Seen<'_>) -> Option<i32> {
    let factor = seen.unit.map_or(1.0, |(_, _, factor)| factor);
    let most = most_decimals(kind.known, seen.figure.value, factor);
    match (most, seen.converts) {
        (Some(most), Some(_)) if kind.known == Known::Bound => {
            Some(seen.converted.map_or(most, |(value, written, si)| {
                bound_conversion_decimals(most, (value / factor).abs(), written, si / factor)
            }))
        }
        (Some(most), Some(place)) => Some(keeps_place(most, place, factor)),
        (most, _) => most,
    }
}

/// `most` decimals, or more where the figure a conversion converts has a finer place, `place`
/// in base units: the largest power of ten within it, in the conversion's unit (`factor`).
fn keeps_place(most: i32, place: f64, factor: f64) -> i32 {
    // The quotient of two powers of ten can land one step below one (`1e-7 / 1e-9` is
    // `99.99999999999999`), so it is rounded to twelve digits before its power is read.
    let quotient: Option<f64> = format!("{:.11e}", place / factor).parse().ok();
    match quotient
        .filter(|q| q.is_finite() && *q > 0.0)
        .and_then(exponent)
    {
        Some(power) => most.max(-power),
        None => most,
    }
}

/// The decimals a bound's conversion keeps (ADR-402): the fewest, from the one digit of the
/// bound converted on, at which the bound converted and rounded up there is one the units check
/// accepts for the figure it converts (`written`, by `factor` into the conversion's unit). `3 mm`
/// is 0.118 in: `0.2 in` is refused and `0.12 in` accepted, so hundredths; `50 m` is 164.0 ft:
/// `200 ft` and `170 ft` are refused, `165 ft` accepted, so ones. `most`, where the conversion is
/// zero or no place within twelve more is accepted.
fn bound_conversion_decimals(most: i32, exact: f64, written: &str, factor: f64) -> i32 {
    let Some(one) = exponent(outward(exact)).map(|power| -power) else {
        return most;
    };
    (one..=one + 12)
        .find(|&decimals| super::units::converts_written(written, &up_at(exact, decimals), factor))
        .unwrap_or(most)
}

/// A positive `value` rounded up at `decimals`, whatever digit that is, and written as
/// [`rounded`] writes it: `0.118` at two decimals is `0.12`, `164.04` at none is `165`. A value
/// already at `decimals` is kept, with room for its binary error.
fn up_at(value: f64, decimals: i32) -> String {
    let scale = 10f64.powi(decimals);
    rounded((value * scale * (1.0 - 1e-12)).ceil() / scale, decimals)
}

/// For a bound's bracketed conversion written smaller than the figure it converts, what to
/// write: the bound converted and rounded up at the decimals allowed (`allowed`). A bound is
/// never rounded toward agreement, in its own unit or another (ADR-402).
fn inward_conversion(kind: &Kind, seen: &Seen<'_>, allowed: i32) -> Option<String> {
    let factor = seen.unit.map_or(1.0, |(_, _, factor)| factor);
    let (value, _, _) = seen.converted?;
    let exact = (value / factor).abs();
    (kind.known == Known::Bound && seen.figure.value.abs() < exact * (1.0 - 1e-9))
        .then(|| up_at(exact, allowed))
}

/// The words around a figure in its sentence, for the listing: some forty characters each way.
fn around(sentence: &str, span: (usize, usize)) -> String {
    let mut start = span.0.saturating_sub(48);
    while !sentence.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = (span.1 + 32).min(sentence.len());
    while !sentence.is_char_boundary(end) {
        end += 1;
    }
    format!(
        "{}[{}]{}",
        &sentence[start..span.0],
        &sentence[span.0..span.1],
        &sentence[span.1..end]
    )
}

/// Every figure of a passage, placed.
fn place_all(passage: &Passage) -> Vec<(Seen<'_>, Placed)> {
    let text = passage.text.as_str();
    let found = figures(text);
    // Each figure's unit and where it ends, read from the last figure back, so a figure before
    // a range's or a list's join takes the unit of the figure after it (`10 to 38%`, `3, 5 and
    // 10 m/s`).
    let mut units: Vec<(Option<Unit>, usize)> = Vec::with_capacity(found.len());
    let mut next: Option<(usize, Option<Unit>)> = None;
    // Whether the figure after this one is itself joined to the one after it: a comma joins a
    // list only when the list goes on to its `and` or `or` (`5, 9 and 13 s`), so `0.714, 1.9%
    // under` stays two figures.
    let mut next_joined = false;
    // For each figure, whether it is joined to the one after it.
    let mut joined_to_next: Vec<bool> = Vec::with_capacity(found.len());
    for figure in found.iter().rev() {
        let own = unit_after(text, figure.end);
        let mut unit = own.map(|(unit, dim, factor, _)| (unit, dim, factor));
        let unit_end = own.map_or(figure.end, |(_, _, _, end)| end);
        // `1 g at rest`: a `g` beside a word for acceleration, an accelerometer or gravity (not
        // a center of gravity) is standard gravity, not a gram, as is one a sentence also gives
        // in m/s², or a signed one (`±50 g`, `−1 g`) in a sentence with no word for a mass: a
        // mass is never negative, but a change in one is (`+12.3 g heavier`).
        if let Some(("g", _, _)) = unit {
            let (start, stop) = sentence_bounds(text, figure.at, unit_end);
            // A center of gravity is a place, often beside a mass in grams.
            let sentence = text[start..stop]
                .to_lowercase()
                .replace("center of gravity", "");
            let signed = (text[..figure.at].ends_with(['±', '−', '+'])
                || text[figure.at..].starts_with(['−', '+']))
                && !["mass", "weigh", "heavier", "lighter"]
                    .iter()
                    .any(|w| sentence.contains(w));
            if signed
                || [
                    "accelerat",
                    "accelerometer",
                    "gravity",
                    "at rest",
                    "zeroed",
                    "g-force",
                    "m/s²",
                ]
                .iter()
                .any(|w| sentence.contains(w))
            {
                unit = Some(("g", Dim::Acceleration, 9.806_65));
            }
        }
        let mut joined = false;
        if let Some((next_at, next_unit)) = next {
            let between = &text[figure.end..next_at];
            joined = joins(between) && (between.trim() != "," || next_joined);
            if unit.is_none() && joined {
                unit = next_unit;
            }
        }
        next_joined = joined;
        joined_to_next.push(joined);
        if unit.is_none()
            && figure.form == Form::Number
            && let Some(head) = &passage.head
        {
            unit = head_unit(head);
        }
        next = Some((figure.at, unit));
        units.push((unit, unit_end));
    }
    units.reverse();
    joined_to_next.reverse();
    // The word before each figure, and whether the words beside it make it a difference; both
    // carry along a range or a list.
    let mut seen: Vec<Seen<'_>> = Vec::with_capacity(found.len());
    for (index, (figure, (unit, unit_end))) in found.into_iter().zip(units).enumerate() {
        let before = text[..figure.at].trim_end();
        let mut lead = before
            .rsplit(|c: char| c.is_whitespace() || matches!(c, '(' | '[' | '"' | '“'))
            .next()
            .unwrap_or("");
        // A length `above` or `behind` something is a place and an angle `off` vertical a
        // setting, not a difference: only the words before either (`within`, `by`) make it one.
        let after = if unit
            .is_some_and(|(_, dim, _)| matches!(dim, Dim::Length | Dim::Size | Dim::Angle))
        {
            ""
        } else {
            &text[unit_end..]
        };
        let mut differs = differs(before, after);
        let mut is_bound = bounded(before) && !signed(text, figure.at);
        if let Some(previous) = seen.last()
            && joined_to_next[index - 1]
        {
            lead = previous.lead;
            differs |= previous.differs;
            is_bound = previous.bounded && !signed(text, figure.at);
        }
        let (start, stop) = sentence_bounds(text, figure.at, unit_end);
        seen.push(Seen {
            written: text[figure.at..unit_end].replace('\u{a0}', " "),
            sentence: &text[start..stop],
            span: (figure.at - start, unit_end - start),
            place: (figure.at, unit_end),
            unit,
            lead,
            differs,
            bounded: is_bound,
            times: text[unit_end..].trim_start().starts_with("times"),
            figure,
            converts: None,
            converted: None,
        });
    }
    // A difference's words may stand after the last figure of a range: `0.04 to 0.06 below`.
    for index in (1..seen.len()).rev() {
        if joined_to_next[index - 1] {
            seen[index - 1].differs |= seen[index].differs;
            seen[index - 1].times |= seen[index].times;
        }
    }
    let mut placed: Vec<(Seen<'_>, Placed)> = Vec::with_capacity(seen.len());
    for mut seen in seen {
        // A bracket's conversion is the figure before it in another unit, and goes where it
        // went: `0.6 m (24 in)`, `−70.5 m (−231 ft)`.
        let converted = placed.last().and_then(|(before, place)| {
            let same = match (before.unit, seen.unit) {
                (Some((_, a, _)), Some((_, b, _))) => {
                    a == b || matches!((a, b), (Dim::Length | Dim::Size, Dim::Length | Dim::Size))
                }
                _ => false,
            };
            let bracket = same && text[before.place.1..seen.place.0].trim() == "(";
            if bracket {
                let factor = before.unit.map_or(1.0, |(_, _, factor)| factor);
                seen.converts = Some(10f64.powi(-before.figure.decimals) * factor);
                // A range's or a list's conversion pairs its ends with the SI figures' ends,
                // which the figure before the bracket alone doesn't give.
                let index = placed.len();
                let one = !(index >= 2 && joined_to_next[index - 2]) && !joined_to_next[index];
                if one {
                    let written = text[before.figure.at..before.figure.end]
                        .trim_start_matches(['−', '-', '+']);
                    seen.converted = Some((before.figure.value * factor, written, factor));
                }
            }
            bracket.then_some(*place)
        });
        let place = converted.unwrap_or_else(|| place(passage, &seen));
        placed.push((seen, place));
    }
    placed
}

/// Whether the text between two figures joins them into a range or a list that shares the
/// second's unit and the first's lead: `to`, an en dash, `±`, `or`, `and`, a comma.
fn joins(between: &str) -> bool {
    matches!(
        between.trim(),
        "to" | "–" | "-" | "±" | "or" | "and" | "," | ", and" | ", or" | "and the"
    )
}

/// Whether the words before a figure (`before`, trimmed at its end) or after its unit make it a
/// difference from something ([`DIFFERS_BEFORE`], [`DIFFERS_AFTER`]).
fn differs(before: &str, after: &str) -> bool {
    let mut words = before
        .rsplit(|c: char| c.is_whitespace())
        .map(|word| {
            word.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|word| !word.is_empty());
    let before = words
        .by_ref()
        .take(4)
        .find(|word| !HEDGES.contains(&word.as_str()))
        .is_some_and(|word| DIFFERS_BEFORE.contains(&word.as_str()));
    // A bracket's conversion may stand between: `0.05 m/s (0.2 ft/s) under`.
    let after = after.trim_start();
    let after = match after.strip_prefix('(') {
        Some(rest) => rest.split_once(')').map_or(after, |(_, rest)| rest),
        None => after,
    };
    let next = after.trim_start().to_lowercase();
    before
        || DIFFERS_AFTER.iter().any(|words| {
            next.strip_prefix(words).is_some_and(|rest| {
                rest.chars().next().is_none_or(|c| !c.is_alphanumeric())
                    && !(ALONG.contains(words) && station(rest))
            })
        })
}

/// The words of [`DIFFERS_AFTER`] that may measure a station along the body rather than a
/// difference, when [`STATIONS`]'s words follow.
const ALONG: [&str; 4] = ["aft", "forward", "behind", "ahead"];

/// The words after one of [`ALONG`]'s that make a figure a station measured from a fixed point,
/// not a difference: `1.38 calibers aft of the tip` is a center of pressure.
const STATIONS: [&str; 2] = ["of the tip", "of the nose"];

/// Whether `rest`, the words after one of [`ALONG`]'s, names one of [`STATIONS`] as a whole
/// word and not as a possessive: `of the nose tip` does, `of the nose's own` and `of the tipped
/// one` don't.
fn station(rest: &str) -> bool {
    let rest = rest.trim_start();
    STATIONS.iter().any(|station| {
        rest.strip_prefix(station).is_some_and(|after| {
            after
                .chars()
                .next()
                .is_none_or(|c| !c.is_alphanumeric() && c != '\'' && c != '’')
        })
    })
}

/// The words right before a figure that make it a bound on how far two things agree, read as
/// [`bounded`] reads them; `than` only after one of [`LESS`]'s words not denied, or a denied
/// [`MORE`]'s.
const BOUND_WORDS: [&str; 5] = ["within", "most", "under", "below", "tolerance"];

/// The words before `to` that make it a bound's: `up to 0.2`, `agrees to 1e-12`.
const BOUND_TO: [&str; 4] = ["up", "agree", "agrees", "agreed"];

/// Whether the words before a figure (`before`, trimmed at its end) make it a bound, not a
/// difference (ADR-396): its nearest word is one of [`BOUND_WORDS`] (`within 0.02 m`, `at most
/// 4e-6`, `under 0.1%`), `to` after one of [`BOUND_TO`] (`up to 4%`, `agrees to 1e-12`), `than`
/// after an upper bound's word (`less than 1%`, `no more than 1%`, never `more than 1%` or `no
/// less than 1%`), `of` after `tolerance`, or `≤` or `<`.
pub(super) fn bounded(before: &str) -> bool {
    let mut words = before
        .rsplit(char::is_whitespace)
        .map(|word| {
            word.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|word| !word.is_empty());
    // `≤ 0.25%` and `< 1e-9` are bounds in symbols, the figure in a code span or not.
    if before
        .trim_end_matches(|c: char| c.is_whitespace() || c == '`')
        .ends_with(['≤', '<'])
    {
        return true;
    }
    let first = words.next();
    let second = words.next();
    match (first.as_deref(), second.as_deref()) {
        (Some("to"), Some(word)) => BOUND_TO.contains(&word),
        // `less than 1%` bounds from above and `more than 1%` from below; a denial turns
        // each: `no more than 1%` bounds from above, `no less than 1%` from below.
        (Some("than"), Some(word)) => {
            let denied = words
                .next()
                .is_some_and(|word| matches!(word.as_str(), "no" | "not"));
            if denied {
                MORE.contains(&word)
            } else {
                LESS.contains(&word)
            }
        }
        // `a tolerance of 3%`.
        (Some("of"), Some("tolerance")) => true,
        (Some(word), _) => BOUND_WORDS.contains(&word),
        (None, _) => false,
    }
}

/// The words before `than` that make an upper bound, unless denied: `less than 1%`, not `no less
/// than 1%`.
const LESS: [&str; 4] = ["less", "fewer", "smaller", "lower"];

/// The words before `than` that make an upper bound only when denied: `no more than 1%`.
const MORE: [&str; 2] = ["more", "greater"];

/// Whether the figure that starts at `at` of `text` is written with a sign, `+` or a minus: a
/// signed figure is a difference with a direction, never a bound.
fn signed(text: &str, at: usize) -> bool {
    text[at..]
        .chars()
        .next()
        .is_some_and(|c| matches!(c, '+' | '-' | '−'))
}

/// Whether a sign of arithmetic stands right before a figure or right after it and its unit:
/// the figure is a term of a sum worked in the text.
fn worked(before: &str, after: &str) -> bool {
    let sign = |c: char| matches!(c, '=' | '×' | '÷' | '/');
    before.trim_end().chars().next_back().is_some_and(sign)
        || after.trim_start().chars().next().is_some_and(sign)
}

/// Whether the words right before a figure (`before`) are `known to`: the figure is how far a
/// kind of figure is known, as the writing page's rule states it.
fn known_to(before: &str) -> bool {
    let mut words = before
        .rsplit(char::is_whitespace)
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase);
    words.next().as_deref() == Some("to") && words.next().as_deref() == Some("known")
}

/// The words that make a Mach number a flight's speed, not the condition a check is made at.
const MACH_REACHED: &[&str] = &["top speed", "reach", "peak", "fastest", "max"];

/// The kinds a worked example still holds: a flight's or a code's results, which an example may
/// quote but doesn't work out.
const HELD_IN_EXAMPLES: [&Kind; 8] = [
    &APOGEE_LOGGED,
    &APOGEE_SIMULATED,
    &ERROR_MEAN,
    &ERROR_FLIGHT,
    &SPEED_LOGGED,
    &DRAG_COEFFICIENT,
    &TRACE_RMS,
    &FLUTTER,
];

/// Places one figure: by its form and its words ([`placed_by_words`]), and then, in a worked
/// example ([`Span`]), as the example's term, unless the example still holds it: its words make
/// it a bound (`agrees to 1.5e-13`), its kind is one of [`HELD_IN_EXAMPLES`], or it is a power
/// of ten no sign of arithmetic stands beside, with no unit or right after `to` (`pins these to
/// 1e-15`, `to 1e-12 m`). A figure a rule leaves alone stays where it was left.
fn place(passage: &Passage, seen: &Seen<'_>) -> Placed {
    let placed = placed_by_words(passage, seen);
    if !passage.worked || seen.bounded {
        return placed;
    }
    let text = passage.text.as_str();
    let (before, after) = (&text[..seen.place.0], &text[seen.place.1..]);
    match placed {
        Placed::Left(_) => placed,
        Placed::Kind(kind)
            if HELD_IN_EXAMPLES
                .iter()
                .any(|held| std::ptr::eq(*held, kind)) =>
        {
            placed
        }
        Placed::Kind(_)
            if seen.figure.form == Form::Exponent
                && !arithmetic(before, after)
                && (seen.unit.is_none() || before.trim_end().ends_with(" to")) =>
        {
            placed
        }
        Placed::Kind(_) | Placed::Unknown => Placed::Left(Left::Worked),
    }
}

/// The words that make a sentence compare two runs of a code: [`compares_codes`].
const RUNS_AGREE: [&str; 4] = ["agree", "each other", "two runs", "both runs"];

/// Whether `sentence`, a figure's sentence as a [`Context`], compares codes or runs, for a bound
/// written with no unit ([`placed_by_words`]): it names a code ([`CODES`]) or has one of
/// [`RUNS_AGREE`]'s words, and no word that takes a difference against a log or a measured or
/// published figure ([`AGAINST_LOGS`], [`AGAINST_REFERENCES`]), which would make the figure a
/// result's error, not two codes' agreement. Words are found as [`compared`] finds them: at a
/// word's start, and whole where a cue ends in a space.
fn compares_codes(sentence: &Context) -> bool {
    let has = |cues: &[&str]| sentence.nearest(cues).is_some();
    (has(&CODES) || has(&RUNS_AGREE)) && !has(AGAINST_LOGS) && !has(AGAINST_REFERENCES)
}

/// Whether the words before a figure (`before`) end in `tolerance of`: the figure is the
/// tolerance someone set, a bound's words or not ([`placed_by_words`]).
fn tolerance_of(before: &str) -> bool {
    let mut words = before
        .rsplit(char::is_whitespace)
        .map(|word| {
            word.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|word| !word.is_empty());
    words.next().as_deref() == Some("of") && words.next().as_deref() == Some("tolerance")
}

/// Whether a sign of arithmetic, `≈`, `+` and `−` among them, stands right before a figure or
/// right after it and its unit: in a worked example, `2 × (2.53675e-4 + 1.6781e-4)`.
fn arithmetic(before: &str, after: &str) -> bool {
    let sign = |c: char| matches!(c, '=' | '×' | '÷' | '/' | '≈' | '+' | '−');
    before.trim_end().chars().next_back().is_some_and(sign)
        || after.trim_start().chars().next().is_some_and(sign)
}

/// Places one figure by its form and its words, wherever it stands.
fn placed_by_words(passage: &Passage, seen: &Seen<'_>) -> Placed {
    let figure = &seen.figure;
    let text = passage.text.as_str();
    match figure.form {
        Form::Name => return Placed::Left(Left::Name),
        Form::Ratio => return Placed::Left(Left::Count),
        // A power of ten is a bound, unless it has a sign: `+3.5e-6` is a difference.
        Form::Exponent => {
            return Placed::Kind(if signed(text, figure.at) {
                &CODE_DIFFERENCE
            } else {
                &AGREEMENT
            });
        }
        Form::Number => {}
    }
    let lead = seen
        .lead
        .trim_matches(|c: char| matches!(c, '*' | '_' | ',' | ':' | ')'));
    // A thing's number has no unit: `OpenRocket 24.12` is a version, `OpenRocket 6.7%` a result.
    // So is a figure with no unit in a column headed by such a word: `0.2 the flight analyzer`
    // under `release`.
    if seen.unit.is_none()
        && (NUMBERED.contains(&lead)
            || MONTHS.contains(&lead)
            || NUMBERED_CLOSE.contains(&seen.lead)
            || passage
                .head
                .as_deref()
                .is_some_and(|head| NUMBERED_HEADS.contains(&head)))
    {
        return Placed::Left(Left::Name);
    }
    // A kind's uncertainty, as the writing page's table and its worked cases state it (`known
    // to 13.3% of the height`), is the rule's own definition, not a result.
    if known_to(&text[..seen.place.0])
        || passage
            .head
            .as_deref()
            .is_some_and(|head| head.eq_ignore_ascii_case("known to"))
    {
        return Placed::Left(Left::Constant);
    }
    if let Some((unit, _, _)) = seen.unit
        && let Some((_, left)) = BY_UNIT.iter().find(|(by, _)| *by == unit)
    {
        return Placed::Left(*left);
    }
    if worked(&text[..seen.place.0], &text[seen.place.1..]) {
        return Placed::Left(Left::Worked);
    }
    let dim = seen.unit.map_or(Dim::Pure, |(_, dim, _)| dim);
    let mut contexts = vec![Context::new(seen.sentence, seen.span, false)];
    if let Some(head) = &passage.head {
        contexts.push(Context::new(head, (head.len(), head.len()), true));
    }
    if let Some(row) = &passage.row {
        contexts.push(Context::new(row, (row.len(), row.len()), true));
    }
    if let Some(across) = &passage.across {
        contexts.push(Context::new(across, (0, 0), false));
    }
    contexts.push(Context::new(text, seen.place, false));
    // The table's introducing passage counts last, from its end, where it says what follows.
    if let Some(intro) = &passage.intro {
        contexts.push(Context::new(intro, (intro.len(), intro.len()), false));
    }
    if dim == Dim::Pure && (lead == "Mach" || lead == "mach") {
        return if contexts[0].nearest(MACH_REACHED).is_some() {
            flown(&contexts, &SPEED_LOGGED, &SIMULATED_OTHER)
        } else {
            Placed::Left(Left::Chosen)
        };
    }
    if dim == Dim::Pure && figure.decimals <= 0 {
        // A year is a name; any other whole number with no unit counts things or orders them.
        let year = (1600.0..=2100.0).contains(&figure.value)
            && figure.end - figure.at == 4
            && !text[figure.at..figure.end].contains(',');
        return Placed::Left(if year { Left::Name } else { Left::Count });
    }
    if seen.times && matches!(dim, Dim::Pure | Dim::Percent) {
        return Placed::Kind(&STATISTIC);
    }
    let placed = if seen.differs && dim != Dim::Percent {
        compared(&contexts, dim)
    } else {
        by_rules(&contexts, dim)
    };
    // A figure with no unit right after a bound's words, in a sentence that compares codes or
    // runs, is a code-to-code bound (ADR-396; #1739): `the lugs, up to 0.08, HPR Sim's own drag
    // being higher`, `agrees to 0.4 percentage points` (`percentage points` is no unit the check
    // reads). No rule for a measure places a pure number by `agree`, `within` or `up to`, so
    // such a figure took the nearest other cue (a margin's, a drag coefficient's) and that
    // kind's digits. A figure the rules leave alone stays left: a Mach number a check is made at
    // (`at every Mach number up to 0.8`), a tolerance someone set. A setting's word elsewhere in
    // the sentence ([`SET`]) doesn't leave it alone: `agree to 0.32 percentage points, inside the
    // 1 percentage point limit` and `agrees with OpenRocket to no more than 0.0123` bound the
    // codes' agreement (#1743). Only a tolerance's own words, `a tolerance of 0.015`, keep the
    // figure the setting it names.
    let left_by_a_setting = matches!(placed, Placed::Left(Left::Chosen))
        && !matches!(by_rules_without(&contexts, dim, Some(SET)), Placed::Left(_))
        && !tolerance_of(&text[..seen.place.0]);
    if seen.bounded
        && dim == Dim::Pure
        && (!matches!(placed, Placed::Left(_)) || left_by_a_setting)
        && compares_codes(&contexts[0])
    {
        return Placed::Kind(&AGREEMENT);
    }
    // A code-to-code figure is held to a bound's one digit only where its words make it one;
    // otherwise it is a difference between two results (ADR-396).
    match placed {
        Placed::Kind(kind) if std::ptr::eq(kind, &AGREEMENT) && !seen.bounded => {
            Placed::Kind(&CODE_DIFFERENCE)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests;
