//! `hpr analyze` with more than one log: the logs on one timeline by a shared liftoff, read side
//! by side and never averaged (`hpr_flightdata::timeline`).

use std::path::Path;

use hpr::hpr_flightdata::log::FlightLog;
use hpr::hpr_flightdata::readings::{self, Reading, Readings};
use hpr::hpr_flightdata::timeline::{self, Cell, Flew, Offset, SideBySide, What};

use super::{AnalyzeArgs, document, interval, provenance, read_log, reading, source, source_words};
use super::{height_interval, rate_interval, time_interval};
use crate::console::Level;
use crate::output::{
    AnalyzeTogether, ClockOffset, LogReading, ReadingInterval, ReadingProvenance, TimelineCell,
    TimelineFlew, TimelineRow, TimelineWhat,
};
use crate::units::{
    acceleration_bound, acceleration_interval, gravities, meters, meters_bound, seconds_bound,
    speed, speed_bound, speed_down, speed_up,
};
use crate::{Failure, Out};

/// Runs `hpr analyze` on `args.log` and `args.with`.
pub(super) fn run(args: &AnalyzeArgs, to: &mut Out<'_>) -> Result<(), Failure> {
    let paths: Vec<&String> = std::iter::once(&args.log).chain(&args.with).collect();
    let each: Vec<AnalyzeArgs> = paths.iter().map(|path| one_log(path)).collect();
    let logs = each
        .iter()
        .map(read_log)
        .collect::<Result<Vec<FlightLog>, Failure>>()?;
    let reads: Vec<Readings> = logs.iter().map(readings::read).collect();
    let pairs: Vec<(&FlightLog, &Readings)> = logs.iter().zip(&reads).collect();
    let inputs: Vec<(&str, &FlightLog, &Readings)> = paths
        .iter()
        .zip(&pairs)
        .map(|(path, (log, read))| (path.as_str(), *log, *read))
        .collect();
    let ghosts = super::ghost::write(args, &inputs)?;
    let flew = if args.stages {
        Flew::Stages
    } else {
        Flew::OneAirframe
    };
    let side = timeline::side_by_side_read(&pairs, flew);
    let together = AnalyzeTogether {
        kind: crate::trust::Kind::Measured,
        trust: crate::trust::logs_together(),
        method: side.method.clone(),
        flew: match side.flew {
            Flew::OneAirframe => TimelineFlew::OneAirframe,
            Flew::Stages => TimelineFlew::Stages,
        },
        logs: each
            .iter()
            .zip(&logs)
            .zip(&reads)
            .map(|((args, log), read)| document(args, log, read))
            .collect(),
        offsets: side
            .offsets
            .iter()
            .map(|offset| reading(offset, clock_offset))
            .collect(),
        rows: side.rows.iter().map(row).collect(),
    };
    let lines: Vec<String> = text_lines(&together, &side)
        .iter()
        .map(|line| crate::printable(line))
        .collect();
    to.emit(&together, |out, diagnostics| {
        out.lines(&lines, &[])?;
        crate::sim_text::trust_lines(&together.trust, out)?;
        for (index, log) in together.logs.iter().enumerate() {
            for note in &log.log.notes {
                diagnostics.line(Level::Note, &format!("log {}: {note}", index + 1))?;
            }
        }
        ghosts
            .lines
            .iter()
            .try_for_each(|line| diagnostics.line(Level::Note, line))?;
        // Each log's smoothed apogee has a cell in the rows above: its known issues, by log.
        let mut warned = false;
        for (index, log) in together.logs.iter().enumerate() {
            // A comma after the log, so each warning keeps the one colon after its issue.
            warned |= super::issue_lines(log, &format!("log {}, ", index + 1), diagnostics)?;
        }
        // The ghost file's tracks' known issues (#1817), by log.
        for line in &ghosts.warnings {
            diagnostics.line(Level::Warning, line)?;
            warned = true;
        }
        super::issues_help_line(warned, diagnostics)
    })
}

/// The arguments that read one log by its format's own reader.
pub(crate) fn one_log(path: &str) -> AnalyzeArgs {
    AnalyzeArgs {
        log: path.to_owned(),
        with: Vec::new(),
        stages: false,
        mapping: None,
        layout: None,
        sheet: None,
        recording: None,
        fip_header: None,
        print_mapping: false,
        record: false,
        ghost: Vec::new(),
        pad: None,
        beside: super::ghost::Beside::default(),
        height_reads: None,
        temperature: None,
        pressure: None,
    }
}

/// An offset as the document holds it.
fn clock_offset(offset: &Offset) -> ClockOffset {
    ClockOffset {
        offset_s: offset.offset_s,
        bound_s: offset.bound_s,
        unfitted_s: offset.unfitted_s,
        interval_s: offset.interval_s.map(interval),
    }
}

/// A row as the document holds it.
fn row(row: &timeline::Row) -> TimelineRow {
    TimelineRow {
        what: match row.what {
            What::ApogeeHeight => TimelineWhat::ApogeeHeight,
            What::ApogeeTime => TimelineWhat::ApogeeTime,
            What::SmoothedApogee => TimelineWhat::SmoothedApogee,
            What::TopSpeed => TimelineWhat::TopSpeed,
            What::TopAcceleration => TimelineWhat::TopAcceleration,
            What::Burnout => TimelineWhat::Burnout,
            What::FlightTime => TimelineWhat::FlightTime,
            What::DrogueRate => TimelineWhat::DrogueRate,
            What::MainOpening => TimelineWhat::MainOpening,
            What::MainRate => TimelineWhat::MainRate,
        },
        cells: row.cells.iter().map(cell).collect(),
        spread: row.spread,
    }
}

/// A cell as the document holds it.
pub(crate) fn cell(cell: &Cell) -> TimelineCell {
    match cell {
        Cell::Read(given) => TimelineCell::Read {
            value: given.value,
            bound: given.bound,
            interval: given.interval.map(interval),
            is_floor: given.is_floor,
            source: given.source.map(source),
            provenance: given.provenance.map(provenance),
        },
        Cell::Withheld { detail } => TimelineCell::Withheld {
            detail: detail.clone(),
        },
    }
}

/// A row's name in the text.
fn row_name(what: TimelineWhat) -> &'static str {
    match what {
        TimelineWhat::ApogeeHeight => "apogee, above each log's own pad",
        TimelineWhat::ApogeeTime => "apogee's time, after each log's liftoff",
        TimelineWhat::SmoothedApogee => "smoothed apogee",
        TimelineWhat::TopSpeed => "top speed",
        TimelineWhat::TopAcceleration => "top acceleration",
        TimelineWhat::Burnout => "burnout, after each log's liftoff",
        TimelineWhat::FlightTime => "flight time",
        TimelineWhat::DrogueRate => "drogue descent",
        TimelineWhat::MainOpening => "main's opening, above each log's own pad",
        TimelineWhat::MainRate => "main descent",
    }
}

/// A value of a row, in its unit.
///
/// A log's speeds round to their cautious side, as `hpr analyze` on one log rounds them (decision
/// record ADR-429, issue #2041): the top speed down, the descent rates up, since a descent rate
/// that reads low flatters a landing.
pub(crate) fn value_text(what: TimelineWhat, value: f64) -> String {
    match what {
        TimelineWhat::TopSpeed => speed_down(value),
        TimelineWhat::DrogueRate | TimelineWhat::MainRate => speed_up(value),
        _ => nearest_text(what, value),
    }
}

/// A simulation's value of a row, in its unit, for `hpr compare`: its speeds round to their
/// cautious side as `hpr sim`'s do (issue #2041): the top speed up, since a top speed that reads
/// low flatters a fin's flutter margin, and the descent rates up.
pub(crate) fn simulated_value_text(what: TimelineWhat, value: f64) -> String {
    match what {
        TimelineWhat::TopSpeed | TimelineWhat::DrogueRate | TimelineWhat::MainRate => {
            speed_up(value)
        }
        _ => nearest_text(what, value),
    }
}

/// A value of a row, in its unit, rounded to nearest: a difference or a spread, which no rule's
/// round number is read against.
fn nearest_text(what: TimelineWhat, value: f64) -> String {
    match what {
        TimelineWhat::ApogeeHeight | TimelineWhat::SmoothedApogee | TimelineWhat::MainOpening => {
            meters(value)
        }
        TimelineWhat::TopSpeed | TimelineWhat::DrogueRate | TimelineWhat::MainRate => speed(value),
        TimelineWhat::TopAcceleration => {
            format!("{value:.1} m/s² ({})", gravities(value))
        }
        TimelineWhat::ApogeeTime | TimelineWhat::Burnout | TimelineWhat::FlightTime => {
            format!("{value:.2} s")
        }
    }
}

/// A bound of a row, in its unit.
fn bound_text(what: TimelineWhat, bound: f64) -> String {
    match what {
        TimelineWhat::ApogeeHeight | TimelineWhat::SmoothedApogee | TimelineWhat::MainOpening => {
            meters_bound(bound)
        }
        TimelineWhat::TopSpeed | TimelineWhat::DrogueRate | TimelineWhat::MainRate => {
            speed_bound(bound)
        }
        TimelineWhat::TopAcceleration => format!("{} m/s²", acceleration_bound(bound)),
        TimelineWhat::ApogeeTime | TimelineWhat::Burnout | TimelineWhat::FlightTime => {
            format!("{} s", seconds_bound(bound))
        }
    }
}

/// An interval of a row, in its unit, after what comes before it.
fn interval_text(what: TimelineWhat, interval: Option<ReadingInterval>) -> String {
    match what {
        TimelineWhat::ApogeeHeight | TimelineWhat::SmoothedApogee | TimelineWhat::MainOpening => {
            height_interval(interval)
        }
        TimelineWhat::TopSpeed | TimelineWhat::DrogueRate | TimelineWhat::MainRate => {
            rate_interval(interval)
        }
        TimelineWhat::TopAcceleration => interval
            .map(|i| format!(", 90% interval {}", acceleration_interval(i.low, i.high)))
            .unwrap_or_default(),
        TimelineWhat::ApogeeTime | TimelineWhat::Burnout | TimelineWhat::FlightTime => {
            time_interval(interval)
        }
    }
}

/// A difference of a row, in its unit, with its sign.
pub(crate) fn signed_text(what: TimelineWhat, value: f64) -> String {
    let sign = if value < 0.0 { "" } else { "+" };
    format!("{sign}{}", nearest_text(what, value))
}

/// A log's cell, its value with its bound, its interval and whether it is a floor, but not what it
/// came from, on one line; a withheld cell says why.
pub(crate) fn value_bound_text(what: TimelineWhat, cell: &TimelineCell) -> String {
    match cell {
        TimelineCell::Read {
            value,
            bound,
            interval,
            is_floor,
            ..
        } => {
            let within = bound
                .map(|bound| format!(", within {}", bound_text(what, bound)))
                .unwrap_or_default();
            let floor = if *is_floor {
                ", a floor: the true value may lie any amount above it"
            } else {
                ""
            };
            format!(
                "{}{within}{}{floor}",
                value_text(what, *value),
                interval_text(what, *interval)
            )
        }
        TimelineCell::Withheld { detail } => format!("withheld: {detail}"),
    }
}

/// A log's cell, with its bound, its interval and what it came from, on one line.
pub(crate) fn cell_text(what: TimelineWhat, cell: &TimelineCell) -> String {
    match cell {
        TimelineCell::Read {
            value,
            bound,
            interval,
            is_floor,
            provenance,
            ..
        } => {
            let within = bound
                .map(|bound| format!(", within {}", bound_text(what, bound)))
                .unwrap_or_default();
            let floor = if *is_floor {
                ", a floor: the true value may lie any amount above it"
            } else {
                ""
            };
            let measured = provenance
                .map(|provenance| format!(" ({})", provenance_words(provenance)))
                .unwrap_or_default();
            format!(
                "{}{measured}{within}{}{floor}",
                value_text(what, *value),
                interval_text(what, *interval)
            )
        }
        TimelineCell::Withheld { detail } => format!("withheld: {detail}"),
    }
}

/// A reading's provenance, in a word or two.
pub(crate) fn provenance_words(provenance: ReadingProvenance) -> &'static str {
    match provenance {
        ReadingProvenance::Measured => "measured",
        ReadingProvenance::Derived => "derived",
        ReadingProvenance::Clipped => "clipped",
        ReadingProvenance::Other => "other",
    }
}

/// The text form.
fn text_lines(together: &AnalyzeTogether, side: &SideBySide) -> Vec<String> {
    let count = together.logs.len();
    let mut lines = vec![match together.flew {
        TimelineFlew::OneAirframe => format!(
            "{count} logs of one flight on one timeline, by a {}: read side by side, never \
             averaged",
            together.method
        ),
        TimelineFlew::Stages => format!(
            "{count} stages' logs of one flight on one timeline, by a {}: their readings are of \
             different bodies, so no spread",
            together.method
        ),
    }];
    for (index, document) in together.logs.iter().enumerate() {
        let log = &document.log;
        let name = Path::new(&log.path).file_name().map_or_else(
            || log.path.clone(),
            |name| name.to_string_lossy().into_owned(),
        );
        let mut about = format!("log {}  {name}: {}", index + 1, log.logger);
        if let Some(serial) = &log.serial_number {
            about.push_str(&format!(", serial {serial}"));
        }
        if let Some(flight) = log.flight_number {
            about.push_str(&format!(", flight {flight}"));
        }
        lines.push(about);
        if let Some(track) = document.method.source {
            lines.push(format!("       readings from {}", source_words(track)));
        }
        lines.push(match &side.placed[index] {
            Reading::Read(placed) => format!(
                "       liftoff {:.2} s on its clock, within {} s{}",
                placed.zero_s,
                seconds_bound(placed.bound_s),
                time_interval(placed.interval_s.map(interval))
            ),
            Reading::Withheld(withheld) => format!(
                "       on no timeline, liftoff withheld: {}",
                withheld.detail
            ),
        });
        // As `hpr analyze` says it of one log, above its readings.
        if let Some(air) = super::uncovered_air(document) {
            lines.push(format!("       {}", super::day_air_line(air)));
            lines.push(format!("       {}", super::day_air_reach(air)));
        }
    }
    lines.push(String::new());
    for (index, offset) in together.offsets.iter().enumerate() {
        let name = format!("log {}'s clock less log 1's", index + 2);
        lines.push(match offset {
            LogReading::Read(offset) => format!(
                "{name}: {:.2} s, within {} s{}",
                offset.offset_s,
                seconds_bound(offset.bound_s),
                time_interval(offset.interval_s)
            ),
            LogReading::Withheld(withheld) => format!("{name}, withheld: {}", withheld.detail),
        });
    }
    // A reason already given for a log isn't printed again: a log with no track says the same of
    // every reading.
    let mut said: Vec<Vec<&str>> = vec![Vec::new(); count];
    if let [LogReading::Withheld(withheld), ..] = together.offsets.as_slice() {
        said.iter_mut()
            .for_each(|log| log.push(withheld.detail.as_str()));
    }
    for row in &together.rows {
        lines.push(String::new());
        lines.push(row_name(row.what).to_owned());
        for (index, cell) in row.cells.iter().enumerate() {
            let text = match cell {
                TimelineCell::Read {
                    value,
                    bound,
                    interval,
                    is_floor,
                    ..
                } => {
                    let within = bound
                        .map(|bound| format!(", within {}", bound_text(row.what, bound)))
                        .unwrap_or_default();
                    let floor = if *is_floor {
                        ", a floor: the true value may lie any amount above it"
                    } else {
                        ""
                    };
                    format!(
                        "{}{within}{}{floor}",
                        value_text(row.what, *value),
                        interval_text(row.what, *interval)
                    )
                }
                TimelineCell::Withheld { detail } if said[index].contains(&detail.as_str()) => {
                    "withheld, as above".to_owned()
                }
                TimelineCell::Withheld { detail } => {
                    said[index].push(detail);
                    format!("withheld: {detail}")
                }
            };
            lines.push(format!("  log {}  {text}", index + 1));
        }
        if let Some(spread) = row.spread {
            lines.push(format!("  spread {}", nearest_text(row.what, spread)));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Issue #2041: a log's top speed rounds down and its descent rates up, as `hpr analyze` on one
    /// log rounds them; a simulation's top speed and descent rates round up, as `hpr sim`'s do; a
    /// difference and a spread round to nearest. 15.09 m/s is 49.51 ft/s.
    #[test]
    fn each_speed_rounds_to_its_cautious_side() {
        let (top, drogue, main) = (
            TimelineWhat::TopSpeed,
            TimelineWhat::DrogueRate,
            TimelineWhat::MainRate,
        );
        assert_eq!(value_text(top, 15.09), "15.0 m/s (49 ft/s)");
        for rate in [drogue, main] {
            assert_eq!(value_text(rate, 15.04), "15.1 m/s (50 ft/s)");
            assert_eq!(simulated_value_text(rate, 15.04), "15.1 m/s (50 ft/s)");
        }
        assert_eq!(simulated_value_text(top, 15.04), "15.1 m/s (50 ft/s)");
        assert_eq!(signed_text(top, 15.04), "+15.0 m/s (49 ft/s)");
        assert_eq!(nearest_text(main, 15.04), "15.0 m/s (49 ft/s)");
        // Heights keep to nearest everywhere.
        let apogee = TimelineWhat::ApogeeHeight;
        assert_eq!(
            value_text(apogee, 100.04),
            simulated_value_text(apogee, 100.04)
        );
        assert_eq!(value_text(apogee, 100.04), meters(100.04));
    }

    /// A log cut on the climb gives a floor, and its cell keeps the mark whether or not the reading
    /// has a bound: with a bound alone, the text would put the true apogee within it.
    #[test]
    fn a_floor_with_a_bound_stays_a_floor() {
        for bound in [None, Some(12.0)] {
            let cell = cell(&Cell::Read(timeline::Given {
                value: 300.0,
                bound,
                interval: None,
                is_floor: true,
                source: None,
                provenance: None,
            }));
            let text = value_bound_text(TimelineWhat::ApogeeHeight, &cell);
            assert_eq!(cell_text(TimelineWhat::ApogeeHeight, &cell), text);
            assert!(
                text.ends_with("a floor: the true value may lie any amount above it"),
                "{text}"
            );
        }
    }
}
