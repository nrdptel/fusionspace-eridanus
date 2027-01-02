//! `hpr mc`'s text form: the spreads a flyer checks first, the apogee's and the landing's, then
//! the landing ellipses, what flew, from where, what was scattered, and what failed.
//!
//! Heights and distances are SI first, then in feet: each cell of the spreads' table gives the
//! meters and then the feet in brackets, and the landing's lines put feet in brackets
//! ([`crate::units`]; ADR-164 §6, ADR-210).
//!
//! The run goes to standard output; its `warning:`, `note:` and `help:` lines go to standard
//! error ([`Diagnostics`]).

use std::io::{self, Write};

use crate::console::{Diagnostics, Level, Text};
use crate::output::{
    EllipseKind, FlagKind, IssueKind, McCountedQuantile, McDispersion, McEllipse, McIssueCount,
    McRun, McSpread,
};
use crate::sim_text::{
    caliber, cg_source, design_lines, flag_help, flag_prefix, issue_help, issue_text, launch_lines,
    lower_at_speed, motor_lines, note_lines,
};
use crate::units::{
    FOOT_M, STANDARD_GRAVITY_M_S2, bearing, bracketed, calibers_down, fixed, meters, meters_bound,
    rounded_down, rounded_up,
};

/// The width of a landing ellipse's label in its table.
const NAME: usize = 22;
/// The width of an ellipse's semi-axis, `10000.0 m (32808 ft)` with two spaces before it.
const AXIS: usize = 22;

/// The text form of `run`: the run on `out`, its warnings, notes and hints on `diagnostics`.
pub(crate) fn print(
    run: &McRun,
    out: &mut Text<'_>,
    diagnostics: &mut Diagnostics<'_>,
) -> io::Result<()> {
    design_lines(&run.design, out, diagnostics)?;
    writeln!(out)?;
    let failed = format!(
        "{} failed, up to {} of flights at 95%",
        run.failed.count,
        percent_up(run.failed.up_to)
    );
    writeln!(
        out,
        "{} simulated flights, seed {}: {failed}",
        run.runs, run.seed
    )?;
    let figures = figures(run);
    let (heads, rows) = spreads_table(&figures);
    for head in &heads {
        out.heading(head)?;
    }
    for row in &rows {
        writeln!(out, "{row}")?;
    }
    // The opening columns read as the whole flight's, and a dropped part can open its parachute
    // faster (a booster's just after a split under power), so they say whose they are.
    let openings = figures
        .iter()
        .any(|figure| figure.name.starts_with("opening"));
    if run.landing.separates && openings {
        writeln!(
            out,
            "opening figures: the stack's, or the part's that keeps the nose; a dropped part's are left out"
        )?;
    }
    counting_missing(run, &figures, out)?;
    upper_95_95(run, out)?;
    margins(run, out)?;
    writeln!(out)?;
    landing(run, out)?;
    writeln!(out)?;
    motor_lines(&run.motors, out)?;
    launch_lines(&run.launch, out)?;
    let scattered = scattered(&run.dispersion, &run.idle_options);
    if !scattered.is_empty() {
        writeln!(
            out,
            "scattered, one standard deviation each: {}",
            scattered.join(", ")
        )?;
    }
    note_lines(&run.notes, &run.warnings, diagnostics)?;
    for failure in &run.failed.reasons {
        let flights = if failure.count == 1 {
            format!("flight {} failed", failure.first_index)
        } else {
            format!(
                "{} flights failed, the first flight {}",
                failure.count, failure.first_index
            )
        };
        diagnostics.line(
            Level::Warning,
            &format!(
                "{flights}, up to {} of flights at 95%; {}",
                percent_up(failure.up_to),
                crate::printable(&crate::sim::rounded(&failure.reason))
            ),
        )?;
    }
    if let Some(said) = never_left_the_rail(run) {
        diagnostics.line(Level::Warning, &said)?;
    }
    for flag in &run.flags {
        let failed = match flag.failed {
            0 => String::new(),
            failed => format!(
                ", or {} counting the {failed} that failed",
                flag.flights + failed
            ),
        };
        diagnostics.line(
            Level::Warning,
            &format!(
                "{}: {} in {} of {} flights{failed}; up to {} at 95%",
                flag_prefix(flag.flag),
                flag_words(flag.flag),
                flag.flights,
                run.runs,
                percent_up(flag.up_to)
            ),
        )?;
    }
    unraised(run, out)?;
    at_the_low_end(run, out)?;
    let kinds: Vec<FlagKind> = run.flags.iter().map(|flag| flag.flag).collect();
    flag_help(&kinds, diagnostics)?;
    for count in &run.issue_counts {
        let kind = match count.warning.kind {
            IssueKind::Drag => "drag",
            IssueKind::Stability => "stability",
            IssueKind::Flight => "flight",
        };
        diagnostics.line(
            Level::Warning,
            &format!(
                "{kind} of {}, {}",
                met_by(count, run.runs),
                issue_text(&count.warning)
            ),
        )?;
    }
    issue_help(
        run.issue_counts.iter().map(|count| &count.warning),
        diagnostics,
    )?;
    if let Some(export) = &run.export {
        writeln!(
            out,
            "wrote {} ({} flights){}",
            export.path,
            export.rows,
            export
                .meta
                .as_ref()
                .map_or_else(String::new, |meta| format!(" and {meta}"))
        )?;
    }
    crate::sim_text::trust_lines(&run.trust, out)
}

/// Which flights of a run of `runs` meet a known issue: the nominal one, how many of the scattered
/// ones, with the failed counted beside them as the flags' are, and the share's bound where the
/// flights leave room for one.
fn met_by(count: &McIssueCount, runs: u64) -> String {
    let scattered = format!("{} of {runs} scattered", count.flights);
    let mut met = if count.nominal {
        format!("the nominal flight and {scattered}")
    } else {
        format!("{scattered} flights, not the nominal one")
    };
    if count.failed > 0 {
        met.push_str(&format!(
            ", or {} counting the {} that failed",
            count.flights + count.failed,
            count.failed
        ));
    }
    if count.up_to < 1.0 {
        met.push_str(&format!(", up to {} at 95%", percent_up(count.up_to)));
    }
    if let (false, Some(first)) = (count.nominal, count.first_flight) {
        met.push_str(&format!(", first in flight {first}"));
    }
    met
}

/// A figure of the spreads' table: its name, its units (SI first, then the US or the gravities in
/// which a flier reads it, where it has a second), each with the factor from SI and its decimals,
/// its nominal value and its spread, what a flight with a value has, for the count of them, and
/// which way its cells round.
struct Figure<'a> {
    name: &'static str,
    units: (Unit, Option<Unit>),
    nominal: Option<f64>,
    spread: &'a McSpread,
    has: &'static str,
    rounding: Rounding,
}

/// A unit a figure is given in: its name, the factor from SI, and its decimals.
type Unit = (&'static str, f64, usize);

/// Which way a figure's cells round.
#[derive(Clone, Copy, PartialEq)]
enum Rounding {
    /// To the nearest last digit.
    Nearest,
    /// A value down and the standard deviation up, for a figure that flatters when it reads high,
    /// as the margin does (#1223): a margin just short of a round number never prints as it,
    /// and the spread never as narrower than it is.
    Down,
    /// A value and the standard deviation up, for a figure that flatters when it reads low, as the
    /// opening shock and airspeed do: `hpr sim` rounds the airspeed so (#2041).
    Up,
}

/// The figures the table gives: the apogee and the landing distance, then the opening shock and the
/// airspeed a device opened at, each when any flight, or the nominal one, has a value for it
/// (#1258).
fn figures(run: &McRun) -> Vec<Figure<'_>> {
    let length = |datum| ((datum, 1.0, 1), Some(("ft", 1.0 / FOOT_M, 0)));
    let mut figures = vec![
        Figure {
            name: "apogee",
            units: length("m AGL"),
            nominal: run.nominal.apogee_m,
            spread: &run.apogee_m,
            has: "an apogee",
            rounding: Rounding::Nearest,
        },
        Figure {
            name: "landing distance",
            units: length("m"),
            nominal: run.nominal.landing_distance_m,
            spread: &run.landing_distance_m,
            has: "a landing",
            rounding: Rounding::Nearest,
        },
    ];
    if run.opening_shock_m_s2.count > 0 || run.nominal.opening_shock_m_s2.is_some() {
        figures.push(Figure {
            name: "opening shock",
            units: (
                ("m/s²", 1.0, 1),
                Some(("g", 1.0 / STANDARD_GRAVITY_M_S2, 1)),
            ),
            nominal: run.nominal.opening_shock_m_s2,
            spread: &run.opening_shock_m_s2,
            has: "an opening shock",
            rounding: Rounding::Up,
        });
    }
    if run.deployment_airspeed_m_s.count > 0 || run.nominal.deployment_airspeed_m_s.is_some() {
        figures.push(Figure {
            name: "opening airspeed",
            units: (("m/s", 1.0, 1), Some(("ft/s", 1.0 / FOOT_M, 0))),
            nominal: run.nominal.deployment_airspeed_m_s,
            spread: &run.deployment_airspeed_m_s,
            has: "a device opened",
            rounding: Rounding::Up,
        });
    }
    figures
}

/// The name of the column for the least margin at each flight's own Mach number.
const FLIGHT_MARGIN: &str = "flight margin";

/// Whether the least flight margin, at each flight's own Mach number, prints lower than the least
/// static margin anywhere the margins' table or the line under it gives both ([`reads_lower`]), or
/// its low end does in theirs, or can be given for fewer flights (#730). Then both tables have it.
fn flight_margin_shown(run: &McRun) -> bool {
    let nominal = &run.nominal;
    let low_ends = run
        .min_margin_low_end_cal
        .as_ref()
        .zip(run.min_flight_margin_low_end_cal.as_ref());
    reads_lower(
        (nominal.min_margin_cal, &run.min_margin_cal),
        (nominal.min_flight_margin_cal, &run.min_flight_margin_cal),
    ) || low_ends.is_some_and(|(at_rest, at_speed)| {
        at_speed.count < at_rest.count
            || reads_lower(
                (nominal.min_margin_low_end_cal, at_rest),
                (nominal.min_flight_margin_low_end_cal, at_speed),
            )
    })
}

/// Whether the second of two margins, each the nominal flight's and its spread, prints lower than
/// the first in any row of the table, or in the bound under it, as [`lower_at_speed`] tells for
/// one flight. A row *at worst* or a bound counts where both have a value.
fn reads_lower(at_rest: (Option<f64>, &McSpread), at_speed: (Option<f64>, &McSpread)) -> bool {
    let ((nominal_at_rest, at_rest), (nominal_at_speed, at_speed)) = (at_rest, at_speed);
    let rows = [
        (nominal_at_rest, nominal_at_speed),
        (at_rest.mean, at_speed.mean),
        (at_rest.p05, at_speed.p05),
        (at_rest.p50, at_speed.p50),
        (at_rest.p95, at_speed.p95),
    ];
    let counted = [
        (at_rest.p05_counting_missing, at_speed.p05_counting_missing),
        (at_rest.p95_counting_missing, at_speed.p95_counting_missing),
        (at_rest.lower_95_95, at_speed.lower_95_95),
    ];
    let counted = counted.into_iter().filter_map(|pair| match pair {
        (Some(McCountedQuantile::Value(at_rest)), Some(McCountedQuantile::Value(at_speed))) => {
            Some((Some(at_rest), Some(at_speed)))
        }
        _ => None,
    });
    rows.into_iter()
        .chain(counted)
        .any(|(at_rest, at_speed)| lower_at_speed(at_rest, at_speed))
}

/// The static margin's figures (#1249): on the pad, off the rail and the least in flight, each in
/// calibers, rounded down (#1223), then the least flight margin where it reads lower
/// ([`flight_margin_shown`]). Empty when neither the nominal flight nor any other has one.
fn margin_figures(run: &McRun) -> Vec<Figure<'_>> {
    let nominal = &run.nominal;
    let at_speed = flight_margin_shown(run).then_some((
        FLIGHT_MARGIN,
        nominal.min_flight_margin_cal,
        Some(&run.min_flight_margin_cal),
        "a flight margin",
    ));
    let at_rest = [
        (
            "on the pad",
            nominal.pad_margin_cal,
            Some(&run.pad_margin_cal),
            "a margin on the pad",
        ),
        (
            "off the rail",
            nominal.rail_exit_margin_cal,
            Some(&run.rail_exit_margin_cal),
            "a margin off the rail",
        ),
        (
            "least in flight",
            nominal.min_margin_cal,
            Some(&run.min_margin_cal),
            "a margin in flight",
        ),
    ];
    calibers_figures(at_rest.into_iter().chain(at_speed))
        .filter(|figure| figure.nominal.is_some() || figure.spread.count > 0)
        .collect()
}

/// Each of `margins`, the figures of [`margin_figures`], at its low end, for a rocket with one fin set
/// behind another (#730); empty for any other. One that no flight can give a low end for stays, its
/// cells empty and its count 0, so the margin never stands without a word of it.
fn low_end_figures<'a>(run: &'a McRun, margins: &[Figure<'_>]) -> Vec<Figure<'a>> {
    let nominal = &run.nominal;
    let at_speed = flight_margin_shown(run).then_some((
        FLIGHT_MARGIN,
        nominal.min_flight_margin_low_end_cal,
        run.min_flight_margin_low_end_cal.as_ref(),
        "a low end of the flight margin",
    ));
    let at_rest = [
        (
            "on the pad",
            nominal.pad_margin_low_end_cal,
            run.pad_margin_low_end_cal.as_ref(),
            "a low end on the pad",
        ),
        (
            "off the rail",
            nominal.rail_exit_margin_low_end_cal,
            run.rail_exit_margin_low_end_cal.as_ref(),
            "a low end off the rail",
        ),
        (
            "least in flight",
            nominal.min_margin_low_end_cal,
            run.min_margin_low_end_cal.as_ref(),
            "a low end in flight",
        ),
    ];
    calibers_figures(at_rest.into_iter().chain(at_speed))
        .filter(|low_end| margins.iter().any(|margin| margin.name == low_end.name))
        .collect()
}

/// A margin's name, the nominal flight's value, its spread and what a flight with a value has.
type Margin<'a> = (
    &'static str,
    Option<f64>,
    Option<&'a McSpread>,
    &'static str,
);

/// Each of `margins` with a spread, as a figure in calibers.
fn calibers_figures<'a>(
    margins: impl Iterator<Item = Margin<'a>>,
) -> impl Iterator<Item = Figure<'a>> {
    margins.filter_map(|(name, nominal, spread, has)| {
        Some(Figure {
            name,
            units: (("calibers", 1.0, 2), None),
            nominal,
            spread: spread?,
            has,
            rounding: Rounding::Down,
        })
    })
}

/// The static margin's table, under its own heading, then what its rows count where a flight
/// gave no margin (#1249): the margin on the pad, off the rail and the least in flight, each
/// rounded down and its spread up (#1223), and the least flight margin where it reads lower, with
/// what it is. Nothing when no flight has a margin. For a rocket with one fin set behind another a
/// table of the low ends comes first, so the margins that read high never stand alone (#730).
fn margins(run: &McRun, out: &mut Text<'_>) -> io::Result<()> {
    let figures = margin_figures(run);
    if figures.is_empty() {
        return Ok(());
    }
    writeln!(out)?;
    // What a caliber is, where it isn't the widest body's diameter, and whose center of gravity
    // the margins come from (#1354), as `hpr sim` says.
    let cg = cg_source(&run.design.center_of_gravity);
    let caliber =
        caliber(&run.design.reference).map_or_else(String::new, |caliber| format!("; {caliber}"));
    let in_line = run.pad_margin_low_end_cal.is_some();
    if in_line {
        writeln!(
            out,
            "static margin at its low end, where a fin set behind another keeps only a low share \
             of its lift; read it first, as the margin below reads high (#730){caliber}; {cg}"
        )?;
        let low_ends = low_end_figures(run, &figures);
        let given = |figure: &Figure<'_>| figure.nominal.is_some() || figure.spread.count > 0;
        if !low_ends.iter().any(given) {
            writeln!(out, "no low end can be given")?;
        } else {
            margins_table(run, &low_ends, out)?;
        }
        writeln!(out)?;
        writeln!(
            out,
            "static margin with each fin set counted as if alone, which reads high"
        )?;
    } else {
        writeln!(out, "static margin{caliber}; {cg}")?;
    }
    margins_table(run, &figures, out)
}

/// A table of `figures`, what its flight margin is where it has one, its lower bounds, and what its
/// rows count.
fn margins_table(run: &McRun, figures: &[Figure<'_>], out: &mut Text<'_>) -> io::Result<()> {
    let (heads, rows) = spreads_table(figures);
    for head in &heads {
        out.heading(head)?;
    }
    for row in &rows {
        writeln!(out, "{row}")?;
    }
    if figures.iter().any(|figure| figure.name == FLIGHT_MARGIN) {
        writeln!(
            out,
            "flight margin: the least at each flight's own Mach number; the others are at Mach 0"
        )?;
    }
    lower_95_95(figures, out)?;
    counting_missing(run, figures, out)
}

/// The margins' 95/95 lower bounds (Wilks), beside the 5% row, which is a sample percentile: the
/// low side is the one that matters for a margin.
fn lower_95_95(figures: &[Figure<'_>], out: &mut dyn Write) -> io::Result<()> {
    let bounds: Vec<String> = figures
        .iter()
        .map(|figure| {
            let bound = match figure.spread.lower_95_95 {
                Some(McCountedQuantile::Value(value)) => calibers_down(value),
                Some(McCountedQuantile::Unbounded) => "unbounded, too many without one".to_owned(),
                None => "none, it takes 59 flights".to_owned(),
            };
            format!("{} {bound}", figure.name)
        })
        .collect();
    let said = format!(
        "95/95 lower bounds, calibers (at least 95% of flights above, at 95% confidence; a flight \
         without one counted below): {}",
        bounds.join("; ")
    );
    for line in crate::trust::wrap(&said, 96) {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

/// The rows of the spreads' table, in order: the nominal flight's value, then the scattered
/// flights' statistics.
const STATISTICS: [&str; 6] = ["nominal", "mean", "std dev", "5%", "median", "95%"];

/// The two rows the table gains when a flight gave no value: the 5% and 95% with each such
/// flight placed past that end ([`counting_missing`]).
const AT_WORST: [&str; 2] = ["5%, at worst", "95%, at worst"];

/// The spreads' table: its two head lines, then its rows. A column a figure, a row a statistic
/// ([`STATISTICS`]), so each column holds one quantity, its values over each other.
/// The first head line names each figure and the second gives its units, the SI unit and in
/// brackets the US one or the gravities, as each cell gives the two values
/// ([`bracketed`]): `apogee` over `m AGL (ft)` over `1065.1 (3494)`. `m AGL` names the height's
/// datum, as `data.md` does. A value no flight gave is `-`.
///
/// When a flight failed or gave no value, two more rows ([`AT_WORST`]) give the 5% and 95% with
/// each such flight placed past that end, `unbounded` where the missing flights are too many
/// for one (#1200); a figure every flight gave a value for has `-` there.
fn spreads_table(figures: &[Figure<'_>]) -> ([String; 2], Vec<String>) {
    let missing = figures
        .iter()
        .any(|figure| figure.spread.count != figure.spread.attempted);
    let labels: Vec<&str> = STATISTICS
        .iter()
        .chain(AT_WORST.iter().filter(|_| missing))
        .copied()
        .collect();
    let width = |text: &str| text.chars().count();
    let label_width = labels.iter().map(|label| width(label)).max().unwrap_or(0);
    // Each figure's column: its name, its units, and a cell a row.
    let columns: Vec<(String, String, Vec<String>)> = figures
        .iter()
        .map(|figure| {
            let spread = figure.spread;
            let ((si, si_per, si_decimals), us) = figure.units;
            // A cell's digits, rounded as the figure rounds: `up` for its standard deviation.
            let digits = |value: f64, decimals: usize, up: bool| {
                let places = i32::try_from(decimals).unwrap_or(0);
                let value = match (figure.rounding, up) {
                    (Rounding::Nearest, _) => value,
                    (Rounding::Down, false) => rounded_down(value, places),
                    (Rounding::Down, true) | (Rounding::Up, _) => rounded_up(value, places),
                };
                fixed(value, decimals)
            };
            let cell = |value: Option<f64>, up: bool| match value {
                Some(v) => (
                    digits(v * si_per, si_decimals, up),
                    us.map_or_else(String::new, |(_, us_per, us_decimals)| {
                        digits(v * us_per, us_decimals, up)
                    }),
                ),
                None => ("-".to_owned(), String::new()),
            };
            let pair = |value: Option<f64>| cell(value, false);
            let counted = |cell: Option<McCountedQuantile>| match cell {
                Some(McCountedQuantile::Value(v)) => pair(Some(v)),
                Some(McCountedQuantile::Unbounded) => ("unbounded".to_owned(), String::new()),
                None => pair(None),
            };
            let mut pairs: Vec<(String, String)> = vec![
                pair(figure.nominal),
                pair(spread.mean),
                cell(spread.standard_deviation, true),
                pair(spread.p05),
                pair(spread.p50),
                pair(spread.p95),
            ];
            if missing {
                let gave_all = spread.count == spread.attempted;
                for cell in [spread.p05_counting_missing, spread.p95_counting_missing] {
                    pairs.push(if gave_all { pair(None) } else { counted(cell) });
                }
            }
            // A figure in one unit has no brackets to align.
            let cells = if us.is_some() {
                bracketed(&pairs)
            } else {
                pairs.into_iter().map(|(si, _)| si).collect()
            };
            (
                figure.name.to_owned(),
                us.map_or_else(|| si.to_owned(), |(us, _, _)| format!("{si} ({us})")),
                cells,
            )
        })
        .collect();
    let widths: Vec<usize> = columns
        .iter()
        .map(|(name, units, cells)| {
            cells
                .iter()
                .map(|cell| width(cell))
                .chain([width(name), width(units)])
                .max()
                .unwrap_or(0)
        })
        .collect();
    let line = |label: &str, cells: &mut dyn Iterator<Item = &str>| {
        let mut text = format!("{label:<label_width$}");
        for (cell, width) in cells.zip(&widths) {
            text.push_str(&format!("  {cell:>width$}"));
        }
        // A cell with no bracket ends in the spaces one would take.
        text.trim_end().to_owned()
    };
    let heads = [
        line("", &mut columns.iter().map(|(name, _, _)| name.as_str())),
        line("", &mut columns.iter().map(|(_, units, _)| units.as_str())),
    ];
    let rows = labels
        .iter()
        .enumerate()
        .map(|(row, label)| {
            line(
                label,
                &mut columns.iter().map(|(_, _, cells)| cells[row].as_str()),
            )
        })
        .collect();
    (heads, rows)
}

/// When a flight failed or gave no value, what the spreads' rows are taken over, and what the
/// two rows `at worst` are: the 5% and 95% with each such flight placed past that end, the worst
/// case the missing flights allow (#1200). Nothing when every flight gave every value.
fn counting_missing(run: &McRun, figures: &[Figure<'_>], out: &mut dyn Write) -> io::Result<()> {
    if figures
        .iter()
        .all(|figure| figure.spread.count == figure.spread.attempted)
    {
        return Ok(());
    }
    let counts: Vec<String> = figures
        .iter()
        .map(|figure| {
            format!(
                "{} with {} (the rest up to {} of flights at 95%)",
                figure.spread.count,
                figure.has,
                percent_up(figure.spread.missing_up_to)
            )
        })
        .collect();
    let said = format!(
        "the rows from mean to 95% count only the flights with a value, of {}: {}; the two rows \
         at worst are the 5% and 95% with each of the others placed past that end",
        run.runs,
        counts.join(", ")
    );
    for line in crate::trust::wrap(&said, 96) {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

/// Where the flights landed, and the ellipses about the landings; under a heading that names
/// the part, the one that keeps the nose, when a flight can land in more than one piece.
fn landing(run: &McRun, out: &mut Text<'_>) -> io::Result<()> {
    let landing = &run.landing;
    if landing.separates {
        out.heading(
            "where each flight's part that keeps the nose landed; the other parts are left out",
        )?;
    }
    let marked = |of: &str, out: &mut Text<'_>| -> io::Result<()> {
        let why: Vec<String> = unstable(run).into_iter().chain(unbraked(run)).collect();
        if why.is_empty() {
            return Ok(());
        }
        let said = format!("the {of} are not a prediction, as {}", why.join(", and "));
        for line in crate::trust::wrap(&said, 96) {
            writeln!(out, "{line}")?;
        }
        Ok(())
    };
    let (Some(east), Some(north)) = (landing.center_east_m, landing.center_north_m) else {
        return writeln!(out, "no flight landed");
    };
    let (north, north_or_south) = if north < 0.0 {
        (-north, "south")
    } else {
        (north, "north")
    };
    let (east, east_or_west) = if east < 0.0 {
        (-east, "west")
    } else {
        (east, "east")
    };
    writeln!(
        out,
        "{} of {} flights landed, centered {} {east_or_west} and {} {north_or_south} of the pad",
        landing.count,
        run.runs,
        meters(east),
        meters(north),
    )?;
    writeln!(
        out,
        "{} didn't land, up to {} of flights at 95%",
        run.runs
            .saturating_sub(u64::try_from(landing.count).unwrap_or(run.runs)),
        percent_up(landing.not_landed_up_to)
    )?;
    if landing.ellipses.is_empty() {
        writeln!(
            out,
            "too few landings for an ellipse: it takes two, and three for the next flight's"
        )?;
        return marked("landings", out);
    }
    out.heading(&format!(
        "{:<NAME$}{:>AXIS$}{:>AXIS$}{:>9}{:>18}",
        "landing ellipse", "semi-major", "semi-minor", "heading", "flights inside"
    ))?;
    for ellipse in &landing.ellipses {
        let name = match ellipse.kind {
            EllipseKind::Scatter => format!("{:.0}%", 100.0 * ellipse.level),
            EllipseKind::NextFlight => format!("{:.0}%, the next flight", 100.0 * ellipse.level),
        };
        let inside = format!(
            "{:.1}% (≥ {})",
            100.0 * ellipse.inside,
            percent_down(ellipse.inside_at_least)
        );
        writeln!(
            out,
            "{name:<NAME$}{:>AXIS$}{:>AXIS$}{:>9}{inside:>18}",
            meters(ellipse.semi_major_m),
            meters(ellipse.semi_minor_m),
            bearing(ellipse.major_heading_deg, 0),
        )?;
    }
    for line in crate::trust::wrap(
        "(≥ …) is a lower bound on the share of all the flights this scatter could give, at about \
         95%, each landing judged by the ellipse of the others, a failed flight counted outside",
        96,
    ) {
        writeln!(out, "{line}")?;
    }
    if let Some(note) = few_landings(landing.count, run.runs, &landing.ellipses) {
        for line in crate::trust::wrap(&note, 96) {
            writeln!(out, "{line}")?;
        }
    }
    marked("ellipses", out)
}

/// Below this many landings the plain ellipses come with a note of how much of the next flight
/// they hold (#1253): at 95%, under 93.4% from 49 landings, 84.9% from 10. The issue's own example
/// of a line; the next flight's row holds its level at any count from 3 landings.
pub(crate) const FEW_LANDINGS: usize = 50;

/// The note under ellipses drawn from fewer than [`FEW_LANDINGS`] landings (#1253): the plain
/// ellipses hold less of the next flight than their levels, how much at this count, each rounded
/// down, and which row to plan by. Where some of the `tried` flights never landed, every ellipse,
/// the next flight's too, speaks only of a flight that lands, and the note says so at any count.
fn few_landings(count: usize, tried: u64, ellipses: &[McEllipse]) -> Option<String> {
    if ellipses.is_empty() {
        return None;
    }
    let all_landed = u64::try_from(count).is_ok_and(|count| count >= tried);
    if count >= FEW_LANDINGS {
        return (!all_landed).then(|| {
            format!(
                "{count} of {tried} flights landed, and each ellipse, the next flight's too, says \
                 where a flight that lands comes down"
            )
        });
    }
    let (next, comes_down) = if all_landed {
        ("the next flight", "the next flight lands")
    } else {
        (
            "the next flight that lands",
            "the next flight that lands comes down",
        )
    };
    let shares: Vec<String> = ellipses
        .iter()
        .filter(|ellipse| ellipse.kind == EllipseKind::Scatter)
        .filter_map(|ellipse| {
            let share = ellipse.next_flight_share?;
            Some(format!(
                "the {:.0}% holds {}",
                100.0 * ellipse.level,
                percent_down(share)
            ))
        })
        .collect();
    let lead = format!(
        "from {count} landings, fewer than {FEW_LANDINGS}, the plain ellipses hold less of {next} \
         than their levels"
    );
    Some(if shares.is_empty() {
        format!("{lead}, by how much {count} landings can't say; the next flight's takes three")
    } else {
        format!(
            "{lead}, were the landings normal: {}; for where {comes_down}, use `95%, the next \
             flight`",
            shares.join(" and ")
        )
    })
}

/// The flags no flight raised, each with its upper bound at 95%: a run that raises none still
/// allows a few percent, and a failed flight may have raised any of them (#1260).
fn unraised(run: &McRun, out: &mut dyn Write) -> io::Result<()> {
    let Some(first) = run.unraised_flags.first() else {
        return Ok(());
    };
    let names: Vec<&str> = run
        .unraised_flags
        .iter()
        .map(|flag| flag_words(flag.flag))
        .collect();
    let failed = match first.failed {
        0 => String::new(),
        1 => ", counting the 1 that failed".to_owned(),
        failed => format!(", counting the {failed} that failed"),
    };
    let said = format!(
        "no flight raised these flags; each could still be up to {} of flights at 95%{failed}: {}",
        percent_up(first.up_to),
        names.join("; ")
    );
    for line in crate::trust::wrap(&said, 96) {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

/// What to say of the flights that never left the rail, the nominal one among them or not: they
/// ran without an error, so the count of failed flights leaves them out, and every figure above is
/// of the flights that did leave it. Nothing when none stayed.
fn never_left_the_rail(run: &McRun) -> Option<String> {
    let stayed = &run.never_left_the_rail;
    if stayed.flights == 0 {
        // The scattered flights all left it; the nominal one may not have.
        return stayed.nominal.then(|| {
            "the nominal flight never left the rail: it has no apogee and no landing".to_owned()
        });
    }
    let failed = match stayed.failed {
        0 => String::new(),
        failed => format!(
            ", or {} counting the {failed} that failed",
            stayed.flights + failed
        ),
    };
    Some(format!(
        "{} of {} flights never left the rail{failed}, up to {} of flights at 95%{}; they have no \
         apogee and no landing, and aren't among the failed",
        stayed.flights,
        run.runs,
        percent_up(stayed.up_to),
        if stayed.nominal {
            ", and the nominal flight never left it either"
        } else {
            ""
        }
    ))
}

/// How many flights are unstable under power at the margin's low end, on a rocket with one fin set
/// behind another: the flags above read the margin itself, which reads high there (#730).
fn at_the_low_end(run: &McRun, out: &mut dyn Write) -> io::Result<()> {
    let Some(low) = run.unstable_at_low_end else {
        return Ok(());
    };
    let failed = match low.failed {
        0 => String::new(),
        failed => format!(
            ", or {} counting the {failed} that failed",
            low.flights + failed
        ),
    };
    let said = format!(
        "the flags read the high margin; at its low end {} of {} flights have a margin below zero \
         under power, or none to give{failed}; up to {} at 95% (#730)",
        low.flights,
        run.runs,
        percent_up(low.up_to)
    );
    for line in crate::trust::wrap(&said, 96) {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

/// The apogee's and the landing distance's 95/95 upper bounds (Wilks), beside the 95% row,
/// which is a sample percentile: the figures for a waiver's ceiling or a field's edge (#1260).
fn upper_95_95(run: &McRun, out: &mut dyn Write) -> io::Result<()> {
    let said = format!(
        "95/95 upper bounds (at least 95% of flights below, at 95% confidence; a flight that \
         gave no value counts above): apogee {}; landing distance {}{}{}",
        upper_bound(run.apogee_m.upper_95_95),
        upper_bound(run.landing_distance_m.upper_95_95),
        unstable(run).map_or_else(String::new, |why| format!("; not a prediction, as {why}")),
        unbraked(run).map_or_else(String::new, |why| format!(
            "; the landing distance is not a prediction, as {why}"
        ))
    );
    for line in crate::trust::wrap(&said, 96) {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

/// Why what a run says of its flights' apogees and landings is not a prediction, when some are
/// unstable under power, as `hpr sim` marks such a flight's apogee: how far a rocket that turns over
/// climbs and drifts is no prediction, so no share of such flights bounds a real one. A flight
/// raises one of the two flags at most. `None` where none does.
fn unstable(run: &McRun) -> Option<String> {
    let unstable: usize = run
        .flags
        .iter()
        .filter(|flag| crate::sim_text::is_unstable(flag.flag))
        .map(|flag| flag.flights)
        .sum();
    (unstable > 0).then(|| {
        format!(
            "{unstable} of {} flights are unstable under power",
            run.runs
        )
    })
}

/// Why what a run says of its flights' landings is not a prediction, when some fell from apogee on
/// the airframe alone, as `hpr sim` marks such a flight's landing. `None` where none did.
fn unbraked(run: &McRun) -> Option<String> {
    let fell = run.landing.unbraked;
    (fell > 0).then(|| {
        format!(
            "{fell} of {} flights had no recovery device open soon after apogee",
            run.runs
        )
    })
}

/// A 95/95 upper bound on a height or a distance, rounded up, or why there is none.
fn upper_bound(bound: Option<McCountedQuantile>) -> String {
    match bound {
        Some(McCountedQuantile::Value(value)) => meters_bound(value),
        Some(McCountedQuantile::Unbounded) => {
            "unbounded, too many flights gave no value".to_owned()
        }
        None => "none, it takes 59 flights".to_owned(),
    }
}

/// A share as a percentage rounded up, for an upper bound: to a tenth from 1%, and to two
/// significant figures below it, so that a small bound isn't printed as zero.
fn percent_up(share: f64) -> String {
    let percent = 100.0 * share;
    if percent <= 0.0 {
        return "0%".to_owned();
    }
    let decimals = if percent >= 1.0 {
        1
    } else {
        // Two significant figures: 0.0030% at 100,000 flights.
        1 - percent.log10().floor() as i32
    };
    format!(
        "{}%",
        fixed(rounded_up(percent, decimals), decimals.max(0) as usize)
    )
}

/// A share as a percentage rounded down to a tenth, for a lower bound.
fn percent_down(share: f64) -> String {
    format!("{}%", fixed(rounded_down(100.0 * share, 1), 1))
}

/// The options that scattered an input, with their values, as given: each above zero but
/// those the run knows change no flight (`idle`).
fn scattered(given: &McDispersion, idle: &[String]) -> Vec<String> {
    given
        .options()
        .into_iter()
        .filter(|(option, value)| *value > 0.0 && !idle.iter().any(|idle| idle == option))
        .map(|(option, value)| format!("{option} {value}"))
        .collect()
}

/// A flag, in words.
fn flag_words(flag: FlagKind) -> &'static str {
    match flag {
        FlagKind::UnstableUnderPower => "a margin below zero under power",
        FlagKind::UnstableWithoutMargin => {
            "a pitching moment that turns it away under power, with no margin"
        }
        FlagKind::BeyondValidatedRange => {
            "faster than any public flight HPR Sim has been checked against"
        }
        FlagKind::HighAngleOfAttack => "above 15° angle of attack after the rail",
        FlagKind::OutsideCoreBand => "past Mach 2.5, the core band's top",
        FlagKind::BeyondEnvelope => "past Mach 3.5, the envelope's top",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::Paint;
    use crate::output::{
        CgSource, DesignFormat, Launch, McFailed, McLanding, McNeverLeftTheRail, McNominal,
        ReferenceKind, SimDesign, SimReference,
    };

    /// A hundred flights, all but one with a value, and that value `value` for each.
    fn alike(value: f64) -> McSpread {
        let counted = Some(McCountedQuantile::Value(value));
        McSpread {
            attempted: 100,
            count: 99,
            missing_up_to: 0.05,
            mean: Some(value),
            standard_deviation: Some(0.0),
            min: Some(value),
            p05: Some(value),
            p50: Some(value),
            p95: Some(value),
            max: Some(value),
            p05_counting_missing: counted,
            p95_counting_missing: counted,
            upper_95_95: counted,
            lower_95_95: counted,
        }
    }

    /// A run of a hundred flights of a rocket with one fin set behind another: on the pad, off the
    /// rail and least in flight a static margin of 1.00 calibers, 0.50 at its low end, and the least
    /// flight margin `flight_cal`, `flight_low_cal` at its low end.
    fn run_in_line(flight_cal: f64, flight_low_cal: f64) -> McRun {
        McRun {
            design: SimDesign {
                file: "stack.json".to_owned(),
                format: DesignFormat::HprJson,
                name: "Stack".to_owned(),
                configuration: "a".to_owned(),
                configuration_name: String::new(),
                configuration_label: "a".to_owned(),
                configurations: Vec::new(),
                reference: SimReference {
                    kind: ReferenceKind::WidestBody,
                    diameter_m: 0.075,
                    widest_body_diameter_m: 0.075,
                },
                center_of_gravity: CgSource {
                    stated: Vec::new(),
                    drawn: vec!["Sustainer".to_owned(), "Booster".to_owned()],
                    parts_stated: 0,
                },
            },
            kind: crate::trust::Kind::Simulated,
            trust: String::new(),
            motors: Vec::new(),
            launch: Launch {
                latitude_deg: 33.0,
                longitude_deg: -107.0,
                elevation_m: 1400.0,
                rail_length_m: 3.0,
                inclination_deg: 90.0,
                heading_deg: 0.0,
                wind_speed_m_s: None,
                wind_from_deg: None,
                atmosphere: String::new(),
                pad_temperature_k: None,
                pad_pressure_pa: None,
                tip_off: true,
            },
            dispersion: McDispersion::default(),
            idle_options: Vec::new(),
            seed: 1,
            runs: 100,
            flown: 99,
            failed: McFailed {
                count: 1,
                up_to: 0.05,
                reasons: Vec::new(),
            },
            never_left_the_rail: McNeverLeftTheRail {
                flights: 0,
                failed: 1,
                up_to: 0.05,
                nominal: false,
            },
            nominal: McNominal {
                apogee_m: Some(1000.0),
                landing_distance_m: None,
                landing_east_m: None,
                landing_north_m: None,
                opening_shock_m_s2: None,
                deployment_airspeed_m_s: None,
                pad_margin_low_end_cal: Some(0.5),
                pad_margin_cal: Some(1.0),
                rail_exit_margin_low_end_cal: Some(0.5),
                rail_exit_margin_cal: Some(1.0),
                min_margin_low_end_cal: Some(0.5),
                min_margin_cal: Some(1.0),
                min_flight_margin_low_end_cal: Some(flight_low_cal),
                min_flight_margin_cal: Some(flight_cal),
            },
            apogee_m: alike(1000.0),
            landing_distance_m: alike(100.0),
            opening_shock_m_s2: alike(100.0),
            deployment_airspeed_m_s: alike(20.0),
            pad_margin_low_end_cal: Some(alike(0.5)),
            pad_margin_cal: alike(1.0),
            rail_exit_margin_low_end_cal: Some(alike(0.5)),
            rail_exit_margin_cal: alike(1.0),
            min_margin_low_end_cal: Some(alike(0.5)),
            min_margin_cal: alike(1.0),
            min_flight_margin_low_end_cal: Some(alike(flight_low_cal)),
            min_flight_margin_cal: alike(flight_cal),
            landing: McLanding {
                separates: false,
                count: 0,
                unbraked: 0,
                not_landed_up_to: 1.0,
                center_east_m: None,
                center_north_m: None,
                ellipses: Vec::new(),
            },
            flags: Vec::new(),
            unraised_flags: Vec::new(),
            unstable_at_low_end: None,
            issues: Vec::new(),
            issue_counts: Vec::new(),
            export: None,
            notes: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Issue #730: where only the low end of the flight margin reads lower than the static margin's,
    /// and the flight margin itself higher, both tables still get its column, so the lower figure is
    /// never left out. Where neither reads lower, neither table does.
    #[test]
    fn the_flight_margin_is_shown_where_only_its_low_end_reads_lower() {
        let tables = |run: &McRun| {
            let mut bytes = Vec::new();
            margins(run, &mut Text::new(&mut bytes, Paint { on: false })).unwrap();
            let text = String::from_utf8(bytes).unwrap();
            let (low_ends, high) = text
                .split_once("static margin with each fin set counted as if alone")
                .unwrap();
            // The line under a table with the column, and the nominal flight's row.
            let column = |table: &str| {
                let nominal = table.lines().find(|line| line.starts_with("nominal"));
                let last = nominal.and_then(|row| row.split_whitespace().last());
                (
                    table.contains("flight margin: the least at each flight's own Mach number"),
                    last.unwrap().to_owned(),
                )
            };
            (column(low_ends), column(high))
        };
        let shown = |low: &str, high: &str| ((true, low.to_owned()), (true, high.to_owned()));
        let left_out = ((false, "0.50".to_owned()), (false, "1.00".to_owned()));

        assert_eq!(tables(&run_in_line(1.2, 0.2)), shown("0.20", "1.20"));
        assert_eq!(tables(&run_in_line(1.2, 0.6)), left_out);
        assert_eq!(tables(&run_in_line(1.0, 0.5)), left_out);

        // One more flight without a low end at its own Mach number than at Mach 0 is lower too.
        let mut fewer = run_in_line(1.2, 0.6);
        fewer.min_flight_margin_low_end_cal = Some(McSpread {
            count: 98,
            ..alike(0.6)
        });
        assert_eq!(tables(&fewer), shown("0.60", "1.20"));
    }

    /// A plain or next-flight ellipse with `level` and the share of the next flight it holds.
    fn ellipse(kind: EllipseKind, level: f64, next_flight_share: Option<f64>) -> McEllipse {
        McEllipse {
            kind,
            level,
            center_east_m: 0.0,
            center_north_m: 0.0,
            semi_major_m: 100.0,
            semi_minor_m: 50.0,
            major_heading_deg: 0.0,
            inside: 1.0,
            inside_at_least: 0.5,
            next_flight_share,
        }
    }

    /// The flight margin gets its column when any one row reads it lower: the nominal flight's
    /// alone, or one of the scattered flights' statistics alone, as when only the flights that
    /// scatter lands past Mach 2 are lower. A row where one spread has no value adds nothing.
    #[test]
    fn the_flight_margin_is_shown_where_any_row_reads_lower() {
        let even = alike(1.0);
        let shown = |nominal: f64, spread: McSpread| {
            reads_lower((Some(1.0), &even), (Some(nominal), &spread))
        };
        assert!(!shown(1.0, even));
        assert!(!shown(1.2, even));
        assert!(shown(0.99, even));
        let low = Some(0.99);
        let counted = Some(McCountedQuantile::Value(0.99));
        for (row, spread) in [
            ("mean", McSpread { mean: low, ..even }),
            ("5%", McSpread { p05: low, ..even }),
            ("median", McSpread { p50: low, ..even }),
            ("95%", McSpread { p95: low, ..even }),
            (
                "5%, at worst",
                McSpread {
                    p05_counting_missing: counted,
                    ..even
                },
            ),
            (
                "95%, at worst",
                McSpread {
                    p95_counting_missing: counted,
                    ..even
                },
            ),
            (
                "95/95 lower bound",
                McSpread {
                    lower_95_95: counted,
                    ..even
                },
            ),
        ] {
            assert!(shown(1.0, spread), "{row}");
        }
        for gone in [None, Some(McCountedQuantile::Unbounded)] {
            let spread = McSpread {
                p05_counting_missing: gone,
                p95_counting_missing: gone,
                lower_95_95: gone,
                ..even
            };
            assert!(!shown(1.0, spread));
        }
    }

    /// Issue #1253's note: from two landings the plain ellipses are drawn but no share can be
    /// given, and the note says so; from 3 to 49 it gives each share rounded down; from 50, or
    /// with no ellipse, none.
    #[test]
    fn the_few_landings_note_on_each_side_of_its_counts() {
        let two = [
            ellipse(EllipseKind::Scatter, 0.5, None),
            ellipse(EllipseKind::Scatter, 0.95, None),
        ];
        assert_eq!(
            few_landings(2, 2, &two).as_deref(),
            Some(
                "from 2 landings, fewer than 50, the plain ellipses hold less of the next flight \
                 than their levels, by how much 2 landings can't say; the next flight's takes three"
            )
        );
        let many = [
            ellipse(EllipseKind::Scatter, 0.5, Some(0.407_981)),
            ellipse(EllipseKind::Scatter, 0.95, Some(0.849_379)),
            ellipse(EllipseKind::NextFlight, 0.95, None),
        ];
        let note = few_landings(10, 10, &many).unwrap();
        assert!(
            note.ends_with(
                "were the landings normal: the 50% holds 40.7% and the 95% holds 84.9%; for where \
                 the next flight lands, use `95%, the next flight`"
            ),
            "{note}"
        );
        assert_eq!(few_landings(49, 49, &many).map(|_| ()), Some(()));
        assert_eq!(few_landings(FEW_LANDINGS, 50, &many), None);
        assert_eq!(few_landings(1, 1, &[]), None);
        // Where some flights never landed, the shares are of those that do: of 100 flights, 40
        // landing, a 95% ellipse that holds 92.9% of the landings holds 37% of the flights.
        let some = few_landings(40, 100, &many).unwrap();
        assert!(
            some.contains("hold less of the next flight that lands than their levels"),
            "{some}"
        );
        assert!(
            some.ends_with(
                "for where the next flight that lands comes down, use `95%, the next flight`"
            ),
            "{some}"
        );
        assert_eq!(
            few_landings(90, 100, &many).as_deref(),
            Some(
                "90 of 100 flights landed, and each ellipse, the next flight's too, says where a \
                 flight that lands comes down"
            )
        );
        assert_eq!(few_landings(90, 100, &[]), None);
    }

    /// The 95/95 bound of an apogee against a waiver, or of a landing against a field, rounds up
    /// in both units, never to nearest: 1033.42 m is 3390.49 ft.
    #[test]
    fn the_95_95_bound_rounds_up() {
        let said = |value: f64| upper_bound(Some(McCountedQuantile::Value(value)));
        assert_eq!(said(1033.42), "1033.5 m (3391 ft)");
        assert_eq!(said(304.8), "304.8 m (1000 ft)");
        let unbounded = upper_bound(Some(McCountedQuantile::Unbounded));
        assert_eq!(unbounded, "unbounded, too many flights gave no value");
        assert_eq!(upper_bound(None), "none, it takes 59 flights");
    }
}
