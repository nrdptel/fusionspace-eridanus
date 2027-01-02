//! `hpr sim`'s text form: the figures a flyer checks first, then what flew, from where, what the
//! flight leaves out, its events and its other figures.
//!
//! The summary leads with the static margin, the apogee, the rail exit speed, the ejection delay
//! and the descent rate (ADR-144 §8d), each in a sentence. Configurations and parts are called by
//! their names ([`crate::choose`]), never by an OpenRocket UUID; `--json` prints the same flight
//! as data, ids and all.
//!
//! Heights, distances and speeds are SI first with US units in brackets, `1065.1 m (3494 ft)`
//! ([`crate::units`]; ADR-164 §6, ADR-210): feet, feet per second, miles per hour for the wind and
//! inches for the stations along the rocket.
//!
//! The flight goes to standard output; its `warning:`, `note:` and `help:` lines go to standard
//! error ([`Diagnostics`]), so a file the text is redirected to holds the flight alone.

use std::collections::BTreeMap;
use std::io::{self, Write};

use crate::console::{Diagnostics, Level, Text};
use crate::output::{
    CgSource, Delay, DeviceEvent, EventKind, FlagKind, InputWarning, IssueKind, Launch,
    LeastMargin, ReadingIssue, ReferenceKind, SimAirframeDrag, SimDesign, SimDevice, SimEvent,
    SimFlight, SimIssue, SimMotor, SimMotorSource, SimReference, Summary, Termination,
};
use crate::sim::{braked, first_opened, in_fall};
use crate::units::{
    FOOT_M, calibers_down, calibers_from, feet, fixed, inches, meters, miles_per_hour,
    rounded_down, rounded_up, speed_down, speed_up, typed_bearing,
};

/// The width of a figure's name in the summary's columns.
const NAME: usize = 22;

/// The text form of `flight`: the flight on `out`, its warnings, notes and hints on
/// `diagnostics`.
pub(crate) fn print(
    flight: &SimFlight,
    out: &mut Text<'_>,
    diagnostics: &mut Diagnostics<'_>,
) -> io::Result<()> {
    design_lines(&flight.design, out, diagnostics)?;
    writeln!(out, "a simulated flight, not a measurement")?;
    writeln!(out)?;
    lead(flight, out)?;
    writeln!(out)?;
    motor_lines(&flight.motors, out)?;
    for device in &flight.recovery {
        let event = match device.opens_at {
            DeviceEvent::Apogee => "apogee".to_owned(),
            DeviceEvent::Altitude => {
                let height_m = device.height_above_ground_m.unwrap_or(f64::NAN);
                format!("{height_m} m ({}) on the way down", feet(height_m))
            }
            DeviceEvent::Ejection => "the ejection charge".to_owned(),
            DeviceEvent::Launch => "launch".to_owned(),
            DeviceEvent::Separation => "the separation".to_owned(),
        };
        let delay = if device.delay_s > 0.0 {
            format!(" + {} s", device.delay_s)
        } else {
            String::new()
        };
        let opened = device.opened_s.map_or_else(
            || "never opened".to_owned(),
            |time_s| format!("opened at {time_s:.2} s"),
        );
        // The events are the rocket's, a deployment's airspeed among them. A dropped part's
        // parachute has no row there, so its line says how fast it opened. A tumble HPR Sim adds is
        // no canopy to load.
        let airspeed = device
            .opened_airspeed_m_s
            .filter(|_| device.body.is_some() && !device.added)
            .map_or_else(String::new, |airspeed_m_s| {
                format!(", airspeed {}", speed_up(airspeed_m_s))
            });
        let part = device
            .body
            .map_or_else(String::new, |body| format!(" on part {body}"));
        writeln!(
            out,
            "recovery: `{}`{part} at {event}{delay}, {:.3} m² of drag area, {opened}{airspeed}",
            device.name, device.drag_area_m2
        )?;
    }
    launch_lines(&flight.launch, out)?;
    note_lines(&flight.notes, &flight.warnings, diagnostics)?;
    for flag in &flight.flags {
        let kind = flag_prefix(flag.flag);
        diagnostics.line(Level::Warning, &format!("{kind}: {}", flag.message))?;
    }
    let kinds: Vec<FlagKind> = flight.flags.iter().map(|flag| flag.flag).collect();
    flag_help(&kinds, diagnostics)?;
    ranges_issue_lines(flight, diagnostics)?;
    issue_lines(&flight.issues, diagnostics)?;
    writeln!(out)?;
    events(&flight.events, out)?;
    writeln!(out)?;
    rest(flight, out)?;
    trust_lines(&flight.trust, out)
}

/// The width of the trust note's lines.
const NOTE: usize = 100;

/// `note`, how far to trust the result, after a blank line, as the result's last lines: the
/// command-line guide puts what to trust last. Its link to read more gets a line of its own.
pub(crate) fn trust_lines(note: &str, out: &mut dyn Write) -> io::Result<()> {
    writeln!(out)?;
    let (body, more) = note
        .rsplit_once(crate::trust::MORE)
        .map_or((note, None), |(body, url)| (body, Some(url)));
    for line in crate::trust::wrap(body, NOTE) {
        writeln!(out, "{line}")?;
    }
    if let Some(url) = more {
        writeln!(out, "{}{url}", crate::trust::MORE.trim_start())?;
    }
    Ok(())
}

/// The design and the configuration flown, and a hint naming the others on `diagnostics`.
pub(crate) fn design_lines(
    design: &SimDesign,
    out: &mut dyn Write,
    diagnostics: &mut Diagnostics<'_>,
) -> io::Result<()> {
    writeln!(out, "{} ({})", design.name, design.file)?;
    let flown = design
        .configurations
        .iter()
        .position(|c| c.id == design.configuration);
    match flown {
        Some(index) => writeln!(
            out,
            "configuration {} of {}: {}",
            index + 1,
            design.configurations.len(),
            design.configuration_label
        )?,
        None => writeln!(out, "configuration {}", design.configuration_label)?,
    }
    let others: Vec<String> = design
        .configurations
        .iter()
        .enumerate()
        .filter(|(index, _)| Some(*index) != flown)
        .map(|(index, c)| {
            let unflown = c
                .not_flown
                .as_ref()
                .map_or_else(String::new, |why| format!(" ({why})"));
            format!("{} {}{unflown}", index + 1, c.label)
        })
        .collect();
    if !others.is_empty() {
        diagnostics.line(
            Level::Help,
            &format!(
                "--config flies the others, by number or name: {}",
                others.join(", ")
            ),
        )?;
    }
    Ok(())
}

/// A line for each motor flown, and one more for a motor fetched from ThrustCurve.org whose copy
/// is stale, the file's or the search's that found it: how old, and why it wasn't fetched again.
pub(crate) fn motor_lines(motors: &[SimMotor], out: &mut dyn Write) -> io::Result<()> {
    for motor in motors {
        let source = match &motor.source {
            SimMotorSource::Design => "the design's".to_owned(),
            SimMotorSource::Catalog { as_of, .. } => {
                format!(
                    "from the bundled catalog, as of {}",
                    crate::dates::in_words(as_of)
                )
            }
            SimMotorSource::File { file, .. } => format!("from {file}"),
            SimMotorSource::ThrustCurve(fetched) => format!(
                "ThrustCurve.org's {}, file {}",
                crate::printable(&fetched.designation),
                crate::motor_fetch::file_words(fetched)
            ),
        };
        let unlit = if motor.unlit > 0 {
            format!(", {} never lit", motor.unlit)
        } else {
            String::new()
        };
        let mount = if motor.mount_name.trim().is_empty() {
            &motor.mount
        } else {
            &motor.mount_name
        };
        writeln!(
            out,
            "motor: {} × {} ({source}) in `{mount}`, lit {}{unlit}",
            motor.count, motor.designation, motor.ignition
        )?;
        if let SimMotorSource::ThrustCurve(fetched) = &motor.source {
            for words in crate::motor_fetch::age_words(fetched) {
                writeln!(out, "motor: {words}")?;
            }
        }
    }
    Ok(())
}

/// Where and how the rocket is launched.
pub(crate) fn launch_lines(launch: &Launch, out: &mut dyn Write) -> io::Result<()> {
    // A rail is sold and set up by its length in feet (6 ft, 8 ft, 12 ft), so to a tenth.
    let rail_length = format!(
        "{} m ({} ft)",
        launch.rail_length_m,
        fixed(launch.rail_length_m / crate::units::FOOT_M, 1)
    );
    // The length runs from the rocket's aft end, where it stands, to the rail's top: a standoff
    // or a blast deflector under the rocket shortens it (#1254).
    let rail = if launch.inclination_deg == 90.0 {
        format!("{rail_length} of vertical rail above its aft end")
    } else {
        format!(
            "{rail_length} of rail above its aft end, {}° above the horizon, leaning toward {}",
            launch.inclination_deg,
            typed_bearing(launch.heading_deg)
        )
    };
    let wind = match (launch.wind_speed_m_s, launch.wind_from_deg) {
        // One speed at every height (#1251): the launch line says so, and a note says what a
        // ground reading flown so does to the drift (`crate::launch_notes`).
        (Some(speed), Some(from)) if speed != 0.0 => format!(
            "a {speed} m/s ({}) wind from {}, the same at every height",
            miles_per_hour(speed),
            typed_bearing(from)
        ),
        (Some(_), _) => "calm air".to_owned(),
        // A weather profile's air and winds: `atmosphere` names its file, its control
        // characters shown as `?` so that none reaches the terminal.
        _ => format!(
            "the air and winds of {}",
            crate::printable(
                launch
                    .atmosphere
                    .strip_prefix("profile ")
                    .unwrap_or(&launch.atmosphere)
            )
        ),
    };
    writeln!(
        out,
        "launched at {}, {}, {} m ({}) above sea level, from {rail}, in {wind}",
        hemisphere(launch.latitude_deg, "N", "S"),
        hemisphere(launch.longitude_deg, "E", "W"),
        launch.elevation_m,
        feet(launch.elevation_m),
    )?;
    if let (Some(kelvin), Some(pascal)) = (launch.pad_temperature_k, launch.pad_pressure_pa) {
        writeln!(
            out,
            "in air of {} °C ({} °F) and {} hPa at the pad: the 1976 standard atmosphere shifted \
             to pass through them, its temperature still falling as the standard's does, 6.5 °C a \
             kilometer (3.6 °F per 1,000 ft) up to 11 km (36089 ft) above sea level",
            crate::units::fixed(kelvin - 273.15, 1),
            crate::units::fahrenheit_figure(kelvin),
            crate::units::fixed(pascal / 100.0, 1),
        )?;
    }
    Ok(())
}

/// The notes, then the warnings, the same warning about several parts once.
pub(crate) fn note_lines(
    notes: &[String],
    given: &[InputWarning],
    diagnostics: &mut Diagnostics<'_>,
) -> io::Result<()> {
    for note in notes {
        diagnostics.line(Level::Note, note)?;
    }
    // The same words about several parts of one name, such as a coupler in each tube, once. Each
    // is looked up, as a small file can hold 100,000 of them (#2211).
    let mut warnings: Vec<(&str, &str, usize)> = Vec::new();
    let mut places: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for warning in given {
        let (at, message) = (warning.at.as_str(), warning.message.as_str());
        let place = *places.entry((at, message)).or_insert(warnings.len());
        match warnings.get_mut(place) {
            Some((_, _, times)) => *times += 1,
            None => warnings.push((at, message, 1)),
        }
    }
    for (at, message, times) in warnings {
        let times = if times > 1 {
            format!(" (×{times})")
        } else {
            String::new()
        };
        diagnostics.line(Level::Warning, &format!("{at}, {message}{times}"))?;
    }
    Ok(())
}

/// Whether a flag says the rocket is unstable under power, by its static margin, by its pitching
/// moment where it has none, or by its margin at the flight's own Mach number.
pub(crate) fn is_unstable(flag: FlagKind) -> bool {
    matches!(
        flag,
        FlagKind::UnstableUnderPower | FlagKind::UnstableWithoutMargin
    )
}

/// The word a flag's warning starts with: `unstable` for a rocket unstable under power,
/// `envelope` for the operating envelope's flags.
pub(crate) fn flag_prefix(flag: FlagKind) -> &'static str {
    match flag {
        FlagKind::UnstableUnderPower | FlagKind::UnstableWithoutMargin => "unstable",
        FlagKind::BeyondValidatedRange
        | FlagKind::HighAngleOfAttack
        | FlagKind::OutsideCoreBand
        | FlagKind::BeyondEnvelope => "envelope",
    }
}

/// The `help:` lines after the flags `kinds`: the page on stability under power, and the
/// operating envelope's, each once, when a flag of its kind is raised.
pub(crate) fn flag_help(kinds: &[FlagKind], diagnostics: &mut Diagnostics<'_>) -> io::Result<()> {
    if kinds.iter().any(|kind| is_unstable(*kind)) {
        diagnostics.line(
            Level::Help,
            "unstable under power: \
             https://hpr.fusionspace.co/physics/metrics.html#unstable-under-power",
        )?;
    }
    if kinds.iter().any(|kind| !is_unstable(*kind)) {
        diagnostics.line(
            Level::Help,
            "the operating envelope: \
             https://hpr.fusionspace.co/VALIDATION.html#operating-envelope",
        )?;
    }
    Ok(())
}

/// Where every known issue's page is: its number after this address
/// ([`hpr::hpr_sim::issues::KnownIssue::url`]).
pub(crate) const ISSUES_URL: &str = "https://github.com/nrdptel/fusionspace-eridanus/issues/";

/// A known issue's warning as the text output prints it: its message less the closing
/// `(address)`, which [`issue_help`] gives once for every issue, so a flight with several
/// warnings doesn't repeat it on each. A message that doesn't end with its own address, under
/// [`ISSUES_URL`], prints whole.
pub(crate) fn issue_text(issue: &SimIssue) -> &str {
    let own = format!("{ISSUES_URL}{}", issue.issue);
    if issue.url != own {
        return &issue.message;
    }
    issue
        .message
        .strip_suffix(&format!(" ({own})"))
        .unwrap_or(&issue.message)
}

/// Each known issue the flight meets as a `warning:` line, its kind first, then [`issue_help`]'s
/// line: how `hpr sim` prints its own flight's, and `hpr compare` and `hpr fit` the flight their
/// numbers are against.
pub(crate) fn issue_lines(
    issues: &[SimIssue],
    diagnostics: &mut Diagnostics<'_>,
) -> io::Result<()> {
    for issue in issues {
        diagnostics.line(Level::Warning, &issue_words(issue))?;
    }
    issue_help(issues, diagnostics)
}

/// A known issue the flight meets as a warning's words: its kind first.
pub(crate) fn issue_words(issue: &SimIssue) -> String {
    let kind = match issue.kind {
        IssueKind::Drag => "drag",
        IssueKind::Stability => "stability",
        IssueKind::Flight => "flight",
    };
    format!("{kind}, {}", issue_text(issue))
}

/// Each known issue a result itself meets as a `warning:` line, what it is about first (`fit`,
/// `comparison`, `smoother`), then each the flight meets as [`issue_lines`] prints them, then one
/// `help:` line saying where each issue's page is: how `hpr fit` and `hpr compare` print theirs.
pub(crate) fn issue_lines_after(
    own: &[(&str, &[ReadingIssue])],
    issues: &[SimIssue],
    diagnostics: &mut Diagnostics<'_>,
) -> io::Result<()> {
    for (about, of) in own {
        for issue in *of {
            diagnostics.line(Level::Warning, &format!("{about}, {}", issue.message))?;
        }
    }
    if issues.is_empty() && own.iter().any(|(_, of)| !of.is_empty()) {
        return diagnostics.line(Level::Help, &format!("issues: {ISSUES_URL}<number>"));
    }
    issue_lines(issues, diagnostics)
}

/// Each known issue the apogee's ranges meet (`hpr::ranges::RangesIssue`) as a `warning:`
/// line, `apogee's ranges` first; then, when the flight itself meets none of its own, the
/// `help:` line [`issue_help`] gives after those. None where no range is given.
fn ranges_issue_lines(flight: &SimFlight, diagnostics: &mut Diagnostics<'_>) -> io::Result<()> {
    let issues = flight
        .apogee_spread
        .as_ref()
        .map_or(&[][..], |spread| &spread.issues[..]);
    for issue in issues {
        diagnostics.line(
            Level::Warning,
            &format!("apogee's ranges, {}", issue.message),
        )?;
    }
    if !issues.is_empty() && flight.issues.is_empty() {
        diagnostics.line(Level::Help, &format!("issues: {ISSUES_URL}<number>"))?;
    }
    Ok(())
}

/// After the known issues' warnings, one `help:` line saying where each issue's page is; none
/// when the flight meets none.
pub(crate) fn issue_help<'a>(
    issues: impl IntoIterator<Item = &'a SimIssue>,
    diagnostics: &mut Diagnostics<'_>,
) -> io::Result<()> {
    if issues.into_iter().next().is_none() {
        return Ok(());
    }
    diagnostics.line(Level::Help, &format!("issues: {ISSUES_URL}<number>"))
}

/// Whether the least flight margin, at the flight's own Mach number, prints lower than the least
/// static margin, at Mach 0, which the readout gives; or there is no static one to give. Well past
/// Mach 1 the center of pressure can sit forward of Mach 0's, so on a sustainer lit fast the
/// static margin alone reads high, the side that flatters.
pub(crate) fn lower_at_speed(least_static: Option<f64>, least_flight: Option<f64>) -> bool {
    least_flight.is_some_and(|flight| {
        least_static.is_none_or(|at_rest| rounded_down(flight, 2) < rounded_down(at_rest, 2))
    })
}

/// Whether a flight's least margin at its own Mach number prints lower than its least static margin
/// ([`lower_at_speed`]), or its low end does than that one's (#730): the two figures a line gives. A
/// low end that can't be given at speed counts as lower than one that can at rest.
fn least_lower_at_speed(at_rest: Option<&LeastMargin>, at_speed: &LeastMargin) -> bool {
    let low = |margin: &LeastMargin| {
        let low_end = margin.low_end?;
        Some(low_end.value.filter(|low| !low.is_nan()))
    };
    lower_at_speed(at_rest.map(|least| least.value), Some(at_speed.value))
        || low(at_speed).is_some_and(|at_speed| {
            let at_rest = at_rest.and_then(low).flatten();
            lower_at_speed(at_rest, at_speed) || (at_speed.is_none() && at_rest.is_some())
        })
}

/// The figures a flyer checks first: margin, apogee, rail exit speed, delay and descent. The
/// margins and the rail exit speed are rounded down and each descent rate up, so a figure just
/// short of a rule's round number never prints as meeting it (#1223). On a rocket with one fin set
/// behind another each margin prints from its low end up, never alone (#730).
fn lead(flight: &SimFlight, out: &mut dyn Write) -> io::Result<()> {
    let summary = &flight.summary;
    let static_margin = |stability: &Option<crate::output::Stability>| {
        let margin = stability.as_ref()?.static_margin;
        let low_end = margin.low_end.map(|low| low.margin_cal);
        Some(calibers_from(low_end, margin.margin_cal?, " calibers"))
    };
    // On the pad first, every motor loaded, then off the rail (#1249).
    let mut at = Vec::new();
    if let Some(pad) = static_margin(&summary.pad_stability) {
        at.push(format!("{pad} on the pad"));
    }
    if let Some(rail) = static_margin(&summary.rail_exit_stability) {
        at.push(format!("{rail} off the rail"));
    }
    let mut parts = Vec::new();
    if !at.is_empty() {
        parts.push(at.join(", "));
    }
    if let Some(margin) = &summary.min_static_margin_cal {
        parts.push(format!("{}, before apogee", least_in_flight(margin)));
    }
    let flagged = flight.flags.iter().any(|flag| is_unstable(flag.flag));
    let mut low_ends = Vec::new();
    if !parts.is_empty() {
        low_ends = margins_with_low_ends(summary);
        parts.extend(low_end_words(&low_ends, flagged));
        if let Some(caliber) = caliber(&flight.design.reference) {
            parts.push(caliber);
        }
        figure(out, "static margin", &parts.join("; "))?;
    }
    if let Some(margin) = &summary.min_flight_margin_cal
        && least_lower_at_speed(summary.min_static_margin_cal.as_ref(), margin)
    {
        // What its low end adds to the line above (#730).
        let words = at_speed_words(&low_ends, margin, flagged)
            .map_or_else(String::new, |words| format!("; {words}"));
        figure(
            out,
            "flight margin",
            &format!(
                "{}: at the flight's own Mach number, not Mach 0{words}",
                least_in_flight(margin)
            ),
        )?;
    }
    // The stations the margin off the rail came from, measured aft of the nose tip, and whose
    // center of gravity it is (#1354).
    if let Some(stability) = summary
        .rail_exit_stability
        .filter(|stability| stability.static_margin.margin_cal.is_some())
        && let Some(cp_m) = stability.static_margin.cp_station_m
    {
        figure(
            out,
            "CG and CP",
            &format!(
                "{} and {} aft of the nose tip, off the rail; {}",
                station(stability.cg_station_m),
                // From the low end's, ahead of it, as the margin's (#730).
                match stability.static_margin.low_end {
                    None => station(cp_m),
                    Some(low) => match low.cp_station_m {
                        Some(low_m) => format!("{} to {}", station(low_m), station(cp_m)),
                        None => format!("{} at most", station(cp_m)),
                    },
                },
                cg_source(&flight.design.center_of_gravity)
            ),
        )?;
    }
    if let Some(apogee) = &summary.apogee {
        figure(
            out,
            "apogee",
            &format!(
                "{} above the site at {:.2} s{}",
                meters(apogee.height_above_ground_m),
                apogee.time_s,
                if flight.flags.iter().any(|flag| is_unstable(flag.flag)) {
                    ", not a prediction: unstable under power"
                } else {
                    ""
                }
            ),
        )?;
        ranges(flight, out)?;
    }
    if let Some(rail_exit) = &summary.rail_exit_speed_m_s {
        figure(out, "rail exit speed", &speed_down(rail_exit.value))?;
        // The earlier, slower instant IREC's minimum counts, rounded down as well.
        if let Some(tip_off) = &summary.tip_off_speed_m_s {
            figure(out, "with one guide left", &speed_down(tip_off.value))?;
        }
    }
    if let Some(delay) = delay(flight) {
        figure(out, "delay", &delay)?;
    }
    let braked = braked(
        &flight.recovery,
        summary.apogee.as_ref().map(|apogee| apogee.time_s),
    );
    figure(out, "vertical descent", &descent(flight, braked))
}

/// A least margin in flight and when it came. With a low end, that comes first, with its own time
/// where the two differ to the hundredth of a second printed.
fn least_in_flight(margin: &LeastMargin) -> String {
    let at = |time_s: f64| format!("{time_s:.2} s");
    let when = at(margin.time_s);
    let high = calibers_down(margin.value);
    let low = margin
        .low_end
        .and_then(|low| Some((low.value?, at(low.time_s))));
    match low {
        Some((low, then)) if !low.is_nan() && then != when && calibers_down(low) != high => {
            format!(
                "least in flight {} calibers, at {then}, to {high}, at {when}",
                calibers_down(low)
            )
        }
        _ => format!(
            "least in flight {}, at {when}",
            calibers_from(
                margin.low_end.map(|low| low.value),
                margin.value,
                " calibers"
            )
        ),
    }
}

/// Each margin the line prints on a rocket with one fin set behind another: its low end, where one can
/// be given, and the margin itself. Empty on any other rocket.
fn margins_with_low_ends(summary: &Summary) -> Vec<(Option<f64>, Option<f64>)> {
    let least = summary
        .min_static_margin_cal
        .as_ref()
        .and_then(|least| Some((least.low_end?.value, Some(least.value))));
    [&summary.pad_stability, &summary.rail_exit_stability]
        .into_iter()
        .flatten()
        .map(|stability| &stability.static_margin)
        .filter_map(|margin| Some((margin.low_end?.margin_cal, margin.margin_cal)))
        .chain(least)
        .map(|(low, high)| (low.filter(|low| !low.is_nan()), high))
        .collect()
}

/// What the flight margin's line says of its low end, beside what the static margin's line says of
/// `at_rest`, the margins it prints ([`low_end_words`]): nothing where that line says it already.
fn at_speed_words(
    at_rest: &[(Option<f64>, Option<f64>)],
    at_speed: &LeastMargin,
    flagged: bool,
) -> Option<String> {
    let low = at_speed.low_end?.value.filter(|low| !low.is_nan());
    let own = (low, Some(at_speed.value));
    let both: Vec<_> = at_rest.iter().copied().chain([own]).collect();
    if low_end_words(&both, flagged) == low_end_words(at_rest, flagged) {
        return None;
    }
    low_end_words(&[own], flagged)
}

/// Which of the margins' two figures to read, for a rocket with one fin set behind another (#730), and
/// that it may be unstable where the low end is below zero, or can't be given, and no flag says so
/// already (`flagged`).
fn low_end_words(margins: &[(Option<f64>, Option<f64>)], flagged: bool) -> Option<String> {
    if margins.is_empty() {
        return None;
    }
    let below = margins
        .iter()
        .any(|(low, _)| low.is_some_and(|low| low < 0.0));
    let missing = margins.iter().any(|(low, _)| low.is_none());
    let unstable = "may be unstable, and its apogee is then not a prediction";
    // Alike as printed, as where the second stage's own margin is the least, the two are one figure.
    let two_figures = margins.iter().any(|(low, high)| {
        low.zip(*high)
            .is_some_and(|(low, high)| calibers_down(low) != calibers_down(high))
    });
    let mut words = if two_figures {
        "read the low end, given first: the second figure counts each fin set as if alone, and \
         reads high (#730)"
    } else {
        "a margin counts each fin set as if alone, and reads high (#730)"
    }
    .to_owned();
    if below && !flagged {
        words.push_str(&format!(
            ". The low end is below zero: the rocket {unstable}"
        ));
    } else if missing && !flagged {
        words.push_str(&format!(
            ". No low end can be given at some point: the rocket {unstable}"
        ));
    }
    Some(words)
}

/// The apogee's ranges, under the apogee (decision record ADR-387): each range's edges with, on
/// the same line, the count of logged flights such a range held, so no level stands without it;
/// the scattered flights no range could rank, when there are any; or why no range is given.
fn ranges(flight: &SimFlight, out: &mut dyn Write) -> io::Result<()> {
    if let Some(why) = &flight.apogee_spread_not_given {
        figure(out, "apogee's ranges", &format!("not given: {why}"))?;
    }
    let Some(spread) = &flight.apogee_spread else {
        return Ok(());
    };
    for range in &spread.ranges {
        figure(
            out,
            &format!("apogee, {}% range", crate::spread::percent(range.level)),
            &format!(
                "{}; {}",
                crate::spread::edges(range),
                crate::spread::held(range)
            ),
        )?;
    }
    if !spread.ranges.is_empty()
        && let Some(unranked) = crate::spread::unranked_words(spread)
    {
        figure(out, "apogee's ranges", &unranked)?;
    }
    Ok(())
}

/// A station along the rocket, m aft of the nose tip to the millimeter, with inches:
/// `0.912 m (35.9 in)`.
fn station(station_m: f64) -> String {
    format!("{} m ({})", fixed(station_m, 3), inches(station_m, 1))
}

/// What a caliber of the margins is, where it isn't the widest body's diameter (#1249): a
/// smaller reference reads every margin larger, as a 98 mm nose base on a 115 mm body reads 1.17
/// calibers where the widest body gives 1.00. `None` where the reference is the widest body's, to
/// the tenth of a millimeter the text gives.
pub(crate) fn caliber(reference: &SimReference) -> Option<String> {
    let millimeters = |diameter_m: f64| {
        format!(
            "{} mm ({})",
            fixed(1000.0 * diameter_m, 1),
            inches(diameter_m, 2)
        )
    };
    let chosen = match reference.kind {
        ReferenceKind::WidestBody => return None,
        ReferenceKind::NoseBase => "the nose base's diameter",
        ReferenceKind::Custom => "the diameter the file gives",
    };
    // A NaN diameter is named, so a broken one can't pass for the widest body's.
    if (1000.0 * (reference.diameter_m - reference.widest_body_diameter_m)).abs() < 0.05 {
        return None;
    }
    Some(format!(
        "a caliber here is {chosen}, {}, not the widest body's, {}",
        millimeters(reference.diameter_m),
        millimeters(reference.widest_body_diameter_m)
    ))
}

/// Whose center of gravity the margins are counted from (#1354): a center of gravity the file
/// states for each stage, which is a measured balance if the flier entered one, or the parts as
/// the file draws them.
pub(crate) fn cg_source(source: &CgSource) -> String {
    let quoted = |names: &[String]| {
        names
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let parts = match source.parts_stated {
        0 => String::new(),
        1 => ", one part with a CG of its own stated".to_owned(),
        n => format!(", {n} parts with a CG of their own stated"),
    };
    match (source.stated.is_empty(), source.drawn.is_empty()) {
        (false, true) => "the CG the file states for the rocket, the motor's added".to_owned(),
        (true, _) => format!("the CG from the parts as the file draws them{parts}"),
        (false, false) => format!(
            "the CG the file states for {}, the motor's added, and from the parts as drawn for \
             {}{parts}",
            quoted(&source.stated),
            quoted(&source.drawn)
        ),
    }
}

/// One figure of the summary, its name in a column.
fn figure(out: &mut dyn Write, name: &str, value: &str) -> io::Result<()> {
    writeln!(out, "{name:<NAME$}{value}")
}

/// The ejection delay: how long after its last burn ends the rocket reaches apogee, beside the
/// delays the design sets and, for one motor lit at launch, when its charge fires against apogee
/// and how fast the rocket moves at either end of the delay's tolerance, where the flight with the
/// charges held predicts it ([`crate::output::SimDelayBand::speeds_until_s`]).
///
/// The coast is the flight's with every recovery charge held ([`SimFlight::held`], Loft lesson
/// L94): a charge that fires before apogee cuts the flown coast short, and would make a delay that
/// is too short look nearly right. With a motor still burning at apogee there is no coast to tell.
/// When the stack comes apart before its apogee with nothing left to burn, that is said too.
/// `None` with neither a coast nor a delay to tell.
fn delay(flight: &SimFlight) -> Option<String> {
    let apogee_s = flight.summary.apogee.as_ref().map(|apogee| apogee.time_s);
    // A stack that flies on after its split, a sustainer's, has its own apogee.
    let split_s = flight
        .events
        .iter()
        .find(|e| e.kind == EventKind::Separation)
        .map(|e| e.time_s)
        .filter(|_| flight.summary.termination == Termination::Separated)
        .filter(|split_s| apogee_s.is_some_and(|apogee_s| *split_s < apogee_s));
    let burnouts = || {
        flight
            .events
            .iter()
            .filter(|e| e.kind == EventKind::Burnout)
    };
    // Every burn ends before the held apogee, or there is no coast to tell.
    let held = flight
        .held
        .as_ref()
        .filter(|held| burnouts().all(|e| e.time_s <= held.apogee_s));
    // A delay runs from the end of the burn, where the thrust falls to 5% of its peak (NFPA 1125,
    // §7.8.4), not from the curve's last point, the burnout: so this is the delay to fire there.
    let coast = held.map(|held| {
        format!(
            "apogee {:.2} s after {} burn ends (thrust at 5% of its peak, where a delay starts), \
             with the charges held",
            held.optimum_delay_s,
            match &flight.motors[..] {
                [_] => "the",
                _ => "the last",
            }
        )
    });
    let mut set: Vec<String> = Vec::new();
    for (designation, delay) in flight
        .motors
        .iter()
        .filter_map(|motor| Some((motor.designation.as_str(), motor.delay?)))
    {
        let delay = match delay {
            Delay::Seconds(s) => format!("{s} s"),
            Delay::Plugged => "plugged".to_owned(),
            Delay::ZeroOrPlugged => "0 (at burnout, or plugged)".to_owned(),
        };
        let words = if flight.motors.len() == 1 {
            format!("the motor's delay is {delay}")
        } else {
            format!("{designation}'s delay is {delay}")
        };
        // The same motor in two mounts, once.
        if !set.contains(&words) {
            set.push(words);
        }
    }
    let set = (!set.is_empty()).then(|| set.join(", "));
    // One motor, lit at launch: the coast ends where its burn does.
    let fires = match (&flight.motors[..], held) {
        ([motor], Some(held)) if motor.ignition == "at launch" => match motor.delay {
            Some(Delay::Seconds(s)) if s > 0.0 => {
                // The charge fires no sooner than burnout, whatever its delay.
                let after_burnout_s = (s - (held.optimum_delay_s - held.coast_s)).max(0.0);
                let early_s = held.coast_s - after_burnout_s;
                Some(if early_s.abs() < 0.005 {
                    "its charge fires at apogee".to_owned()
                } else if early_s > 0.0 {
                    format!("its charge fires {early_s:.2} s before apogee")
                } else {
                    format!("its charge fires {:.2} s after apogee", -early_s)
                })
            }
            _ => None,
        },
        _ => None,
    };
    // How far the delay may run short or long, and how fast the rocket moves then, where the
    // flight with the charges held predicts it.
    let band = held.and_then(|held| Some((held, held.delay_band.as_ref()?))).map(|(held, band)| {
        // A canopy opens at the airspeed, which on a flight that leans is well over the vertical
        // speed, so both are given.
        let through_the_air = |airspeed_m_s: Option<f64>| {
            airspeed_m_s.map_or_else(String::new, |v| format!(" with an airspeed of {}", speed_up(v)))
        };
        let moving = |time_s: f64, speed_m_s: Option<f64>, airspeed_m_s: Option<f64>| match speed_m_s {
            // A deployment speed that reads low flatters the harness and the canopy, so each
            // rounds up (issue #2041).
            Some(v) if v >= 0.0 => {
                format!("climbing at {}{}", speed_up(v), through_the_air(airspeed_m_s))
            }
            Some(v) => format!("falling at {}{}", speed_up(-v), through_the_air(airspeed_m_s)),
            None => match &band.until_opens {
                Some(name) if time_s > band.speeds_until_s => format!(
                    "past {:.2} s, when `{name}` opens as flown (no speed, since the flight with \
                     the charges held leaves it shut)",
                    band.speeds_until_s
                ),
                _ if time_s > held.apogee_s => {
                    format!("{:.2} s after apogee", time_s - held.apogee_s)
                }
                _ => "at a time the flight doesn't give a speed for".to_owned(),
            },
        };
        // Rounded up: a band printed narrower than it is would flatter the delay.
        let tolerance_s = (band.tolerance_s * 10.0 - 1e-9).ceil() / 10.0;
        let shortest_s =
            held.apogee_s - held.optimum_delay_s + (band.delay_s - band.tolerance_s);
        let soonest = if band.shortest_s > shortest_s + 1e-6 {
            ", but no sooner than burnout"
        } else {
            ""
        };
        // Past the held apogee with no device to name, the held flight falls with nothing open.
        let unbraked = band.until_opens.is_none()
            && [band.shortest_vertical_speed_m_s, band.longest_vertical_speed_m_s].contains(&None)
            && band.longest_s > held.apogee_s;
        let (shortest, longest) = (
            moving(
                band.shortest_s,
                band.shortest_vertical_speed_m_s,
                band.shortest_airspeed_m_s,
            ),
            moving(
                band.longest_s,
                band.longest_vertical_speed_m_s,
                band.longest_airspeed_m_s,
            ),
        );
        let ends = if shortest == longest {
            format!("{shortest} at either end")
        } else {
            format!("{shortest} to {longest}")
        };
        // The band is NFPA 1125's tolerance for a motor type's certification firings, which
        // some flown delays leave, most of those early: 9 of 69 logged field flights, and 12 of
        // 40 certified motors Tripoli Motor Testing re-fired, 11 of them early
        // (`docs/research/delay-offset-in-flight-logs.md`, `docs/research/tmt-delay-study-2018.md`).
        format!(
            "the delay may fire {tolerance_s:.1} s short or long by NFPA 1125's tolerance for \
             certification firings (some flown delays leave it, most of those early){soonest}: \
             {ends}{}",
            if unbraked {
                " (no speed for a fall with nothing open, which HPR Sim doesn't predict)"
            } else {
                ""
            }
        )
    });
    let apart = split_s.map(|split_s| {
        let last_s = burnouts().map(|e| e.time_s).reduce(f64::max);
        match last_s.filter(|last_s| *last_s <= split_s) {
            Some(last_s) => format!(
                "the stack comes apart {:.2} s after burnout, before apogee",
                split_s - last_s
            ),
            None => format!("the stack comes apart at {split_s:.2} s, before apogee"),
        }
    });
    let parts: Vec<String> = [coast, apart, set, fires, band]
        .into_iter()
        .flatten()
        .collect();
    (!parts.is_empty()).then(|| parts.join("; "))
}

/// How fast the rocket comes down under each set of recovery devices open, as the next opens or
/// as it lands: the vertical speed, not the speed over the ground a wind adds to. Unless
/// `braked`, a device opened soon after apogee, the descent carries the landing's caveat.
fn descent(flight: &SimFlight, braked: bool) -> String {
    // The rocket's, or its sustainer's: a separated part's devices are its own descent's.
    let mut opened: Vec<(&SimDevice, f64)> = flight
        .recovery
        .iter()
        .filter(|device| device.body.is_none())
        .filter_map(|device| Some((device, device.opened_s?)))
        .collect();
    opened.sort_by(|a, b| a.1.total_cmp(&b.1));
    let ground = flight
        .events
        .iter()
        .find(|e| e.kind == EventKind::GroundHit);
    let end = |event: Option<&SimEvent>| {
        event.map_or_else(
            || "the flight ended before landing".to_owned(),
            |e| format!("{} at landing", speed_up(-e.vertical_velocity_m_s)),
        )
    };
    if opened.is_empty() {
        return "no recovery device opened, so the fall is not a prediction".to_owned();
    }
    // Devices that open together descend together.
    let mut sets: Vec<(Vec<&str>, f64)> = Vec::new();
    for (device, opened_s) in opened {
        match sets.last_mut() {
            Some((names, at_s)) if *at_s == opened_s => names.push(&device.name),
            _ => sets.push((vec![&device.name], opened_s)),
        }
    }
    let quoted = |names: &[&str]| {
        names
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(" and ")
    };
    let mut parts = Vec::new();
    for (index, (names, _)) in sets.iter().enumerate() {
        let until = match sets.get(index + 1) {
            Some((_, next_s)) => flight
                .events
                .iter()
                .find(|e| e.kind == EventKind::Deployment && e.time_s == *next_s)
                .map(|e| {
                    let height_m = e.height_above_ground_m.max(0.0) + 0.0;
                    // A set can open on the way up, before apogee.
                    if e.vertical_velocity_m_s < 0.0 {
                        format!(
                            "{} at {}",
                            speed_up(-e.vertical_velocity_m_s),
                            meters(height_m)
                        )
                    } else {
                        format!("still rising at {}", meters(height_m))
                    }
                }),
            None => Some(end(ground)),
        };
        let Some(until) = until else { continue };
        parts.push(if index == 0 {
            format!("{until} under {}", quoted(names))
        } else {
            format!("{until} with {} open too", quoted(names))
        });
    }
    format!(
        "{}{}",
        parts.join("; "),
        landing_caveat(braked, &flight.separations_left_out)
    )
}

/// What a descent rate's and a landing's line ends with: what they are not, when the fall is on the
/// airframe alone, or on one stack that the file parts on the way down (`left_out`, its stages that
/// come away).
fn landing_caveat(braked: bool, left_out: &[String]) -> &'static str {
    if !braked {
        ": with no recovery device opened soon after apogee, not a prediction"
    } else if left_out.is_empty() {
        ""
    } else {
        ": as one stack; apart, a part can land faster (see the note)"
    }
}

/// The events, as a table: each height and speed in SI, then in US units in brackets.
fn events(events: &[SimEvent], out: &mut Text<'_>) -> io::Result<()> {
    out.heading(&format!(
        "{:<18} {:>9} {:>22} {:>24}",
        "event", "time", "height", "speed"
    ))?;
    for event in events {
        let name = match event.kind {
            EventKind::Liftoff => "liftoff",
            EventKind::RailExit => "rail exit",
            EventKind::Burnout => "burnout",
            EventKind::Apogee => "apogee",
            EventKind::GroundHit => "ground hit",
            EventKind::Trigger => "charge",
            EventKind::Deployment => "deployment",
            EventKind::Release => "release",
            EventKind::Separation => "separation",
            EventKind::Ejection => "ejection",
            EventKind::Shift => "mass shift",
            EventKind::MassRelease => "mass release",
            EventKind::User => "user event",
            EventKind::Ignition => "ignition",
            EventKind::Other => "other",
        };
        // The flight ends a hair below the ground: its height is drawn as zero.
        let height_m = event.height_above_ground_m.max(0.0);
        // The rail exit's speed rounds down and the landing's up, as the summary's do (#1223);
        // a charge's and a deployment's up too, since a deployment speed that reads low flatters
        // the harness and the canopy (#2041); the rest to nearest.
        let round = |value: f64, decimals: i32| match event.kind {
            EventKind::RailExit => rounded_down(value, decimals),
            EventKind::GroundHit | EventKind::Trigger | EventKind::Deployment => {
                rounded_up(value, decimals)
            }
            _ => value,
        };
        write!(
            out,
            // The feet fit `(100000 ft)` with a space before it, the height of a flight past 30 km.
            "{name:<18} {:>7.2} s {:>8} m {:>11} {:>7} m/s {:>12}",
            event.time_s,
            fixed(height_m, 1),
            format!("({})", feet(height_m)),
            fixed(round(event.speed_m_s, 1), 1),
            format!("({} ft/s)", fixed(round(event.speed_m_s / FOOT_M, 0), 0)),
        )?;
        // A device opens at its airspeed, which sets its load; over the ground the wind adds or
        // takes away (#1258).
        if event.kind == EventKind::Deployment {
            write!(
                out,
                ", airspeed {} m/s ({} ft/s)",
                fixed(rounded_up(event.airspeed_m_s, 1), 1),
                fixed(rounded_up(event.airspeed_m_s / FOOT_M, 0), 0)
            )?;
        }
        writeln!(out)?;
    }
    let footnote = "(heights are the center of gravity's above the site; speeds are over the ground, \
                    and a deployment's airspeed through the air)";
    for line in crate::trust::wrap(footnote, NOTE) {
        writeln!(out, "{line}")?;
    }
    Ok(())
}

/// Where the recovery page sets out what the airframe's own drag would add to a descent.
const AIRFRAME_DRAG_GUIDE: &str = "https://hpr.fusionspace.co/physics/recovery.html#airframe-drag";

/// The note under the landing line where the airframe's own drag, which the descent leaves out,
/// could matter: which way the fall and the drift err, how much drag the airframe could add
/// under which device, where the same flight lands with it added, and how far to trust that.
fn airframe_drag(airframe: &SimAirframeDrag) -> String {
    let landing = airframe.landing.as_ref().map_or_else(
        || "that flight couldn't be flown to the ground".to_owned(),
        |landing| {
            // Added drag can bring a landing nearer the pad as well as push it out (#1623).
            format!(
                "the rocket lands {} from the pad at {:.2} s. That landing can be nearer the pad \
                 than the one above, or farther",
                meters(landing.distance_m),
                landing.time_s
            )
        },
    );
    format!(
        "(the descent leaves out the airframe's own drag, so the fall reads fast and a wind's \
         drift short. Hanging level under `{}` it could add {:.3} m² to the {:.3} m² open, and a \
         steady fall there would take {:.2} times as long. Flown with that drag added, \
         {landing}. That is one model's high end for the body, not a bound, and no logged \
         descent has checked it: {AIRFRAME_DRAG_GUIDE})",
        airframe.under,
        airframe.drag_area_m2,
        airframe.open_drag_area_m2,
        airframe.descent_time_ratio,
    )
}

/// The figures after the events: top speed and Mach number, the landing, how the flight ended
/// and the files written.
fn rest(flight: &SimFlight, out: &mut dyn Write) -> io::Result<()> {
    let first_opened_s = first_opened(&flight.recovery).map(|(_, opened_s)| opened_s);
    let summary = &flight.summary;
    let braked = braked(
        &flight.recovery,
        summary.apogee.as_ref().map(|apogee| apogee.time_s),
    );
    if let Some(top) = &summary.max_speed_m_s {
        figure(
            out,
            "top speed",
            &format!(
                "{} at {:.2} s{}",
                // Rounded up: a top speed that reads low flatters a fin's flutter margin (issue
                // #2041).
                speed_up(top.value),
                top.time_s,
                in_fall(top, first_opened_s)
            ),
        )?;
    }
    if let Some(mach) = &summary.max_mach {
        figure(
            out,
            "top Mach number",
            // Rounded up, as the top speed is.
            &format!(
                "{}{}",
                fixed(rounded_up(mach.value, 3), 3),
                in_fall(mach, first_opened_s)
            ),
        )?;
    }
    if let Some(landing) = &summary.landing {
        figure(
            out,
            "landing",
            &format!(
                "{} from the pad at {:.2} s, at {}{}",
                meters(landing.distance_m),
                landing.time_s,
                speed_up(landing.ground_hit_speed_m_s),
                landing_caveat(braked, &flight.separations_left_out)
            ),
        )?;
        if let Some(airframe) = &flight.airframe_drag {
            for line in crate::trust::wrap(&airframe_drag(airframe), NOTE) {
                writeln!(out, "{line}")?;
            }
        }
    }
    for landing in &summary.body_landings {
        let part = landing
            .body
            .map_or_else(|| "rocket".to_owned(), |body| body.to_string());
        figure(
            out,
            &format!("landing, part {part}"),
            &format!(
                "{} from the pad at {:.2} s, at {}: rough, as it flew as a point with only its \
                 devices' drag",
                meters(landing.distance_m),
                landing.time_s,
                speed_up(landing.ground_hit_speed_m_s),
            ),
        )?;
    }
    let ended = match summary.termination {
        Termination::GroundHit => None,
        Termination::NoLiftoff => Some("the rocket never left the rail's foot"),
        Termination::StalledOnRail => Some("the rocket stalled on the rail"),
        Termination::TimeCap => Some("the flight reached its time limit before landing"),
        Termination::StepLimit => Some("the integrator reached its step limit before landing"),
        // The part that keeps the nose landing is the flight's landing, printed above.
        Termination::Separated if summary.body_landings.iter().any(|l| l.body == Some(0)) => None,
        Termination::Separated => Some("the stack separated"),
        Termination::Other => Some("the flight ended in a way this build doesn't name"),
    };
    if let Some(ended) = ended {
        writeln!(out, "the flight ended: {ended}")?;
    }
    for export in &flight.exports {
        writeln!(out, "wrote {} ({} rows)", export.path, export.rows)?;
        if let Some(meta) = &export.meta {
            writeln!(out, "wrote {meta} (the program that wrote {})", export.path)?;
        }
    }
    if let Some(plot) = &flight.plot {
        writeln!(
            out,
            "wrote {plot} (altitude, speed and acceleration against time)"
        )?;
    }
    if let Some(data) = &flight.plot_data {
        writeln!(
            out,
            "wrote {} (the figure's data, {} rows)",
            data.path, data.rows
        )?;
        writeln!(
            out,
            "wrote {} (the program that wrote {})",
            data.meta, data.path
        )?;
    }
    Ok(())
}

/// A latitude or longitude, north or south, east or west, in decimal degrees to five places,
/// about a meter, as the product system's `data.md` (*Maps*) writes one: `32.99000° N`,
/// `106.97000° W`.
pub(crate) fn hemisphere(value: f64, positive: &str, negative: &str) -> String {
    let shown = fixed(value.abs(), 5);
    // A value that rounds to zero is on the line, not south or west of it.
    let side = if value < 0.0 && shown != fixed(0.0, 5) {
        negative
    } else {
        positive
    };
    format!("{shown}° {side}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::Paint;

    /// The lines [`note_lines`] writes for `given`.
    fn lines_of(given: &[InputWarning]) -> String {
        let mut said = Vec::new();
        note_lines(
            &[],
            given,
            &mut Diagnostics::new(&mut said, Paint { on: false }),
        )
        .unwrap();
        String::from_utf8(said).unwrap()
    }

    /// A warning in the words of a design's reader.
    fn warning(at: &str, message: String) -> InputWarning {
        InputWarning {
            at: at.to_owned(),
            kind: crate::output::WarningKind::Unusual,
            message,
        }
    }

    /// The same words at the same place are one line that counts them, where they were first said;
    /// the same words at another place are a line of their own.
    #[test]
    fn a_warning_said_twice_is_one_line_in_its_first_place() {
        let given = [
            ("tube", "b"),
            ("tube", "a"),
            ("tube", "b"),
            ("nose", "a"),
            ("tube", "b"),
        ];
        let given = given.map(|(at, message)| warning(at, message.to_owned()));
        assert_eq!(
            lines_of(&given),
            "warning: tube, b (×3)\nwarning: tube, a\nwarning: nose, a\n"
        );
    }

    /// Issue #2211: the time the warnings take to print grows with their number and not with its
    /// square. A design of 258 kB whose mount names 100,000 configurations took 34 s to print.
    #[test]
    fn many_warnings_print_in_linear_time() {
        let given: Vec<InputWarning> = (0..48_000)
            .map(|i| {
                let message = format!("a mount puts a motor in configuration `c{i}`");
                warning("openrocket/rocket", message)
            })
            .collect();
        let least_s = |given: &[InputWarning]| {
            (0..3)
                .map(|_| {
                    let start = std::time::Instant::now();
                    assert_eq!(lines_of(given).lines().count(), given.len());
                    start.elapsed().as_secs_f64()
                })
                .fold(f64::INFINITY, f64::min)
        };
        let (quarter, whole) = (least_s(&given[..12_000]), least_s(&given));
        // Four times the quarter's where the time grows with the number, sixteen with its square.
        assert!(
            whole < 8.0 * quarter + 1.0,
            "{whole:.2} s for 48,000 warnings, {quarter:.2} s for 12,000"
        );
    }

    /// The flight margin's line comes where its least prints lower than the static margin's, by a
    /// hundredth or by a hair across one, and not where the two print the same or it is higher.
    /// Both print rounded down, so 0.2100 and 0.2199 print the same and 0.2100 and 0.2099 don't.
    /// With no static margin to print, a flight margin always gets its line.
    #[test]
    fn the_flight_margins_line_comes_where_it_prints_lower() {
        for (at_rest, at_speed, shown) in [
            (Some(0.21), Some(0.2099), true),
            (Some(0.21), Some(0.21), false),
            (Some(0.2199), Some(0.21), false),
            (Some(0.21), Some(0.2199), false),
            (Some(0.21), Some(-1.105), true),
            (Some(0.0), Some(-1e-6), true),
            (Some(1.0), Some(1.5), false),
            (None, Some(1.5), true),
            (Some(0.21), None, false),
            (None, None, false),
        ] {
            assert_eq!(
                lower_at_speed(at_rest, at_speed),
                shown,
                "{at_rest:?} {at_speed:?}"
            );
        }
    }

    /// A least margin of `value` calibers at 2.44 s whose low end is `low_end` at 0.11 s.
    fn least(low_end: Option<Option<f64>>, value: f64) -> LeastMargin {
        LeastMargin {
            low_end: low_end.map(|value| crate::output::LeastLowEnd {
                value,
                time_s: 0.11,
                height_above_ground_m: 2.0,
            }),
            value,
            time_s: 2.44,
            height_above_ground_m: 900.0,
            after_apogee: false,
        }
    }

    /// Issue #730: the flight margin's line comes where either of its two figures prints lower than
    /// the static margin's, or where no low end can be given for it alone. Without a low end it is the
    /// margins' own rule.
    #[test]
    fn the_flight_margins_line_comes_where_its_low_end_prints_lower() {
        let low = |value: f64| Some(Some(value));
        let at_rest = least(low(0.1), 0.9);
        for (at_speed, shown) in [
            (least(low(0.1), 0.9), false),
            (least(low(0.2), 1.2), false),
            (least(low(0.2), 0.8), true),
            (least(low(0.0999), 1.2), true),
            (least(low(-2.0), 1.2), true),
            (least(Some(None), 1.2), true),
            (least(low(f64::NAN), 1.2), true),
        ] {
            assert_eq!(
                least_lower_at_speed(Some(&at_rest), &at_speed),
                shown,
                "{at_speed:?}"
            );
        }
        let (at_rest, none) = (least(None, 0.9), least(Some(None), 0.9));
        assert!(!least_lower_at_speed(Some(&at_rest), &least(None, 0.9)));
        assert!(least_lower_at_speed(Some(&at_rest), &least(None, 0.8)));
        assert!(!least_lower_at_speed(Some(&none), &least(Some(None), 0.9)));
        assert!(least_lower_at_speed(None, &least(None, 5.0)));
    }

    /// Issue #730: the flight margin prints from its low end up, and its line says what the static
    /// margin's line has not: that a low end is below zero, or can't be given.
    #[test]
    fn the_flight_margins_line_never_gives_the_high_figure_alone() {
        let low = |value: f64| Some(Some(value));
        for (margin, expected) in [
            (
                least(low(-4.851), 0.21),
                "least in flight -4.86 calibers, at 0.11 s, to 0.21, at 2.44 s",
            ),
            (
                least(Some(None), 0.21),
                "least in flight 0.21 calibers at most (no low end can be given), at 2.44 s",
            ),
            (
                least(None, 0.21),
                "least in flight 0.21 calibers, at 2.44 s",
            ),
        ] {
            assert_eq!(least_in_flight(&margin), expected);
        }
        let positive = [(Some(0.1), Some(0.9))];
        let below = [(Some(-0.1), Some(0.9))];
        let at_speed = least(low(-0.5), 0.7);
        // Said once: not again where the static margin's low end is below zero too.
        assert_eq!(at_speed_words(&below, &at_speed, false), None);
        assert_eq!(at_speed_words(&positive, &at_speed, true), None);
        let words = at_speed_words(&positive, &at_speed, false).unwrap();
        assert!(
            words.starts_with("read the low end, given first")
                && words.ends_with(
                    "The low end is below zero: the rocket may be unstable, and its apogee is then \
                     not a prediction"
                ),
            "{words}"
        );
        let words = at_speed_words(&positive, &least(Some(None), 0.7), false).unwrap();
        assert!(words.contains("No low end can be given"), "{words}");
        // With no static margin to print, it says which figure to read itself.
        assert!(at_speed_words(&[], &least(low(0.5), 0.7), false).is_some());
        assert_eq!(at_speed_words(&[], &least(None, 0.7), false), None);
    }

    /// Issue #730: the margins' line names the low end wherever two figures print, and says that the
    /// rocket may be unstable where a low end is below zero or can't be given, unless a flag already
    /// says so.
    #[test]
    fn the_margins_line_says_which_figure_to_read() {
        let read = "read the low end, given first: the second figure counts each fin set as if \
                    alone, and reads high (#730)";
        let one = "a margin counts each fin set as if alone, and reads high (#730)";
        let unstable = "the rocket may be unstable, and its apogee is then not a prediction";
        let below = format!(". The low end is below zero: {unstable}");
        let missing = format!(". No low end can be given at some point: {unstable}");
        let high = Some(1.92);
        for (margins, flagged, expected) in [
            (vec![], false, None),
            (vec![(Some(0.41), high)], false, Some(read.to_owned())),
            (vec![(Some(1.921), high)], false, Some(one.to_owned())),
            (
                vec![(Some(0.41), high), (Some(-0.01), high)],
                false,
                Some(format!("{read}{below}")),
            ),
            (
                vec![(Some(0.41), high), (None, high)],
                false,
                Some(format!("{read}{missing}")),
            ),
            (vec![(None, high)], false, Some(format!("{one}{missing}"))),
            // Neither figure can be given on the pad, as where the rocket's net slope is too small.
            (
                vec![(None, None), (Some(-1.0), high)],
                false,
                Some(format!("{read}{below}")),
            ),
            (vec![(Some(-1.0), high)], true, Some(read.to_owned())),
            (vec![(None, high)], true, Some(one.to_owned())),
        ] {
            assert_eq!(low_end_words(&margins, flagged), expected, "{margins:?}");
        }
    }

    /// Issue #2041: the events table rounds a charge's and a deployment's speed up, airspeed too,
    /// as it does the ground hit's, and the rail exit's down; the rest to nearest. 15.09 m/s is
    /// 49.51 ft/s.
    #[test]
    fn the_events_rows_round_their_speeds_to_the_cautious_side() {
        let event = |kind: EventKind| SimEvent {
            kind,
            index: None,
            time_s: 1.0,
            height_above_ground_m: 100.0,
            speed_m_s: 15.09,
            vertical_velocity_m_s: -15.09,
            airspeed_m_s: 15.09,
        };
        let kinds = [
            EventKind::RailExit,
            EventKind::Trigger,
            EventKind::Deployment,
            EventKind::GroundHit,
            EventKind::Apogee,
        ];
        let events_list: Vec<SimEvent> = kinds.iter().map(|&kind| event(kind)).collect();
        let mut bytes = Vec::new();
        events(
            &events_list,
            &mut Text::new(&mut bytes, crate::console::Paint { on: false }),
        )
        .unwrap();
        let printed = String::from_utf8(bytes).unwrap();
        let row = |name: &str| {
            printed
                .lines()
                .find(|line| line.starts_with(&format!("{name} ")))
                .unwrap_or_else(|| panic!("no {name} row in {printed}"))
                .to_owned()
        };
        assert!(
            row("rail exit").contains(" 15.0 m/s    (49 ft/s)"),
            "{printed}"
        );
        for up in ["charge", "deployment", "ground hit"] {
            assert!(
                row(up).contains(" 15.1 m/s    (50 ft/s)"),
                "{up}: {printed}"
            );
        }
        assert!(
            row("deployment").ends_with(", airspeed 15.1 m/s (50 ft/s)"),
            "{printed}"
        );
        assert!(
            row("apogee").contains(" 15.1 m/s    (50 ft/s)"),
            "{printed}"
        );
        // 15.04 m/s, 49.34 ft/s: to nearest at apogee, up at a deployment.
        let slow = SimEvent {
            speed_m_s: 15.04,
            ..event(EventKind::Apogee)
        };
        let mut bytes = Vec::new();
        events(
            &[
                slow,
                SimEvent {
                    kind: EventKind::Deployment,
                    ..slow
                },
            ],
            &mut Text::new(&mut bytes, crate::console::Paint { on: false }),
        )
        .unwrap();
        let printed = String::from_utf8(bytes).unwrap();
        assert!(
            printed.contains("apogee") && printed.contains(" 15.0 m/s    (49 ft/s)"),
            "{printed}"
        );
        assert!(
            printed.contains(" 15.1 m/s    (50 ft/s), airspeed"),
            "{printed}"
        );
    }

    /// A latitude or longitude prints to five places with its side, and one that rounds to zero
    /// is on the line, not south or west of it.
    #[test]
    fn coordinates_print_to_five_places() {
        for (value, expected) in [
            (40.865_123_4, "40.86512° N"),
            (-32.99, "32.99000° S"),
            (0.0, "0.00000° N"),
            (-0.000_001, "0.00000° N"),
            (-0.000_006, "0.00001° S"),
        ] {
            assert_eq!(hemisphere(value, "N", "S"), expected, "{value}");
        }
        assert_eq!(hemisphere(-106.97, "E", "W"), "106.97000° W");
    }

    fn issue(number: u32, url: &str, message: &str) -> SimIssue {
        SimIssue {
            issue: number,
            kind: IssueKind::Stability,
            url: url.to_owned(),
            max_mach: crate::output::Peak {
                value: 0.9,
                time_s: 1.0,
                height_above_ground_m: 100.0,
                after_apogee: false,
            },
            parts: Vec::new(),
            message: message.to_owned(),
        }
    }

    /// A known issue's text line leaves its own address to the one `help:` line after the
    /// issues; a message closing on another address, or none, prints whole. Every known issue's
    /// address is [`ISSUES_URL`] and its number (`KnownIssue::url`), so every one is shortened.
    #[test]
    fn an_issue_line_leaves_its_address_to_one_help_line() {
        let own = format!("{ISSUES_URL}1198");
        let full = format!("issue #1198: the margin may read high ({own})");
        assert_eq!(
            issue_text(&issue(1198, &own, &full)),
            "issue #1198: the margin may read high"
        );
        let elsewhere = "issue #1198: the margin may read high (https://example.com/1198)";
        assert_eq!(issue_text(&issue(1198, &own, elsewhere)), elsewhere);
        assert_eq!(issue_text(&issue(172, &own, &full)), full);
        let help = |issues: &[SimIssue]| {
            let mut bytes = Vec::new();
            let mut diagnostics = Diagnostics::new(&mut bytes, crate::console::Paint { on: false });
            issue_help(issues, &mut diagnostics).unwrap();
            assert!(diagnostics.failure().is_none());
            String::from_utf8(bytes).unwrap()
        };
        assert_eq!(help(&[]), "");
        assert_eq!(
            help(&[issue(1198, &own, &full), issue(172, &own, &full)]),
            "help: issues: \
             https://github.com/nrdptel/fusionspace-eridanus/issues/<number>\n"
        );
        use hpr::hpr_sim::issues::KnownIssue;
        for known in [
            KnownIssue::MarginReadsHigh,
            KnownIssue::SubsonicCenterOfPressure,
            KnownIssue::TransonicCenterOfPressure,
        ] {
            assert_eq!(known.url(), format!("{ISSUES_URL}{}", known.number()));
        }
    }

    /// Issue #1249: a caliber that isn't the widest body's diameter is named wherever the tenth
    /// of a millimeter printed tells the two apart, and whatever the file chose it by. A
    /// narrower one reads every margin high.
    #[test]
    fn a_caliber_is_named_unless_it_is_the_widest_bodys() {
        let reference = |kind: ReferenceKind, diameter_m: f64| SimReference {
            kind,
            diameter_m,
            widest_body_diameter_m: 0.0563,
        };
        let nose = |diameter_m: f64| caliber(&reference(ReferenceKind::NoseBase, diameter_m));
        assert_eq!(
            nose(0.0543).as_deref(),
            Some(
                "a caliber here is the nose base's diameter, 54.3 mm (2.14 in), not the widest \
                 body's, 56.3 mm (2.22 in)"
            )
        );
        // The edge, 0.05 mm: 0.06 narrower is named, 0.04 is the same diameter as printed.
        assert!(nose(0.056_24).is_some());
        assert_eq!(nose(0.056_26), None);
        assert!(nose(f64::NAN).is_some());
        assert!(caliber(&reference(ReferenceKind::Custom, 0.0543)).is_some());
        assert_eq!(caliber(&reference(ReferenceKind::WidestBody, 0.0563)), None);
    }
}
