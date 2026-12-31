//! `hpr motors fetch`, and the motors `hpr sim` fetches: a motor the bundled catalog lacks, found
//! on ThrustCurve.org by name ([`hpr::hpr_net::on_demand`]) and kept in the cache, so it flies with
//! no network after ([M4.5b](https://hpr.fusionspace.co/decisions-and-roadmap.html#m4-5b),
//! motors on demand; [ADR-154](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0154-motors-fetched-from-thrustcurve-by-name.md),
//! the decision on fetching them). Offline with no copy in the cache, the refusal names the exact
//! command that fetches it.

use std::io::Write;

use hpr::Motor;
use hpr::hpr_net::on_demand::{self, FindError, Found, Wanted};
use hpr::hpr_net::thrustcurve::{self, DataFile, Format, ThrustCurveError};
use hpr::hpr_net::{
    CERTIFICATE_DATE, CERTIFICATE_UNTRUSTED, Client, NetError, ServerRefusal, Transport,
};

use crate::compare::lowercase_first;
use crate::console::Level;
use crate::output::{
    FileFormat, InputWarning, MotorFetch, ReadFrom, ThrustCurveMotor, WarningKind,
};
use crate::units::inches_figure;
use crate::weather::{client, now_s, read_from_any, read_from_line};
use crate::{Failure, Out, printable};

/// `hpr motors fetch`'s arguments.
#[derive(Debug, clap::Args)]
pub struct FetchArgs {
    /// The motor: its designation (F27R/L) or common name (H128), as ThrustCurve.org spells it
    pub motor: String,
    /// Its manufacturer, by name or abbreviation, where the name alone matches several motors
    #[arg(long)]
    pub manufacturer: Option<String>,
    /// The ThrustCurve.org data file to take first, by its id, when the motor has it and it can be
    /// read. Otherwise the fetch takes the files in the usual order
    #[arg(long, value_name = "ID")]
    pub file: Option<String>,
    /// Answer from the cache only, never the network
    #[arg(long)]
    pub offline: bool,
}

/// Runs `hpr motors fetch`.
pub(crate) fn run(args: &FetchArgs, to: &mut Out<'_>) -> Result<(), Failure> {
    let mut wanted = match &args.manufacturer {
        Some(maker) => Wanted::by(maker, &args.motor),
        None => Wanted::named(&args.motor),
    };
    if let Some(file) = &args.file {
        wanted = wanted.preferring(file);
    }
    let client = client(args.offline, "hpr motors fetch")?;
    let (motor, mut fetched, warnings) = fetch_with(&client, &wanted)?;
    let mut flies = sim_lines(&args.motor, &wanted, &fetched, &client);
    // Any answer of these: the search, the files, or the search by the name `hpr sim` would use. A
    // motor with one of them missing may not fly offline, so nothing says that it does.
    let not_saved = client.not_saved();
    if not_saved.is_some() {
        flies.retain(|(level, _)| matches!(level, Level::Note));
        fetched.not_saved.clone_from(&not_saved);
    }
    let document = MotorFetch {
        attribution: vec![thrustcurve::ATTRIBUTION.to_owned()],
        motor: fetched,
        warnings,
    };
    let lines = [
        format!(
            "{} ({}), from ThrustCurve.org: {}",
            printable(&document.motor.designation),
            printable(&document.motor.manufacturer),
            lowercase_first(&read_from_line(&document.motor.read_from))
        ),
        format!("  curve file       {}", file_words(&document.motor)),
        format!(
            "  case             {:.0} × {:.0} mm ({} × {} in)",
            motor.diameter_m() * 1000.0,
            motor.length_m() * 1000.0,
            inches_figure(motor.diameter_m(), 2),
            inches_figure(motor.length_m(), 1)
        ),
    ];
    to.emit(&document, |out, diagnostics| {
        out.lines(&lines, &[])?;
        for warning in &document.warnings {
            diagnostics.line(
                Level::Warning,
                &format!("{}, {}", warning.at, warning.message),
            )?;
        }
        flies
            .iter()
            .try_for_each(|(level, line)| diagnostics.line(*level, line))?;
        writeln!(out, "{}", document.attribution.join(" "))
    })?;
    // The command is run to have the motor at the field, so without that it has failed, whatever it
    // printed: a script that fills a field laptop's cache has the exit code to go by.
    not_saved.map_or(Ok(()), |why| {
        Err(Failure::Printed {
            message: printable(&format!(
                "{} was fetched but not all of it was saved, so it may not fly offline: {why}",
                document.motor.designation
            )),
            help: vec![
                "make room on the disk, or set HPR_CACHE_DIR to a folder that can be written to, \
                 then fetch it again"
                    .to_owned(),
            ],
        })
    })
}

/// What flies the motor fetched: `hpr sim --motor` names a motor alone, so a fetch by maker also
/// caches the search for its designation alone, when that finds the same motor. So does one by a
/// name with a delay after it, which `hpr sim --motor` refuses (`H14-8`, ADR-464). A name the
/// bundled catalog has flies the catalog's curve, which comes first. A file taken by `--file`
/// flies only for a `.ork` motor HPR Sim matches to it: `hpr sim --motor` takes files in the usual
/// order. A `--file` file not taken says so, ahead of the usual line.
///
/// Each is a line with its prefix: what flies it a `help:` line, a file not taken a `note:`.
fn sim_lines<T: Transport>(
    name: &str,
    wanted: &Wanted,
    fetched: &ThrustCurveMotor,
    client: &Client<T>,
) -> Vec<(Level, String)> {
    match &wanted.prefer {
        Some(asked) if *asked == fetched.file_id => {
            return vec![(
                Level::Help,
                "kept in the cache: a .ork motor HPR Sim matches to this file flies it, offline too"
                    .to_owned(),
            )];
        }
        Some(asked) => {
            let mut unasked = wanted.clone();
            unasked.prefer = None;
            let mut lines = vec![(
                Level::Note,
                format!(
                    "file {} was not taken: it is not among the motor's files HPR Sim read, or \
                     makes no motor HPR Sim flies. The file taken instead is the first by the usual \
                     order",
                    printable(asked)
                ),
            )];
            lines.extend(sim_lines(name, &unasked, fetched, client));
            return lines;
        }
        None => {}
    }
    // A name `hpr sim --motor` refuses before it reads the cache: the catalog has the motor less a
    // delay.
    let refused = |name: &str| {
        matches!(
            Motor::from_catalog(name),
            Err(hpr::Error::DelayInName { .. })
        )
    };
    let by_designation;
    // The search kept is the one by the name asked for, so a .ork naming the designation searches
    // once more.
    let (wanted, offline_too) = if refused(name) {
        by_designation = Wanted::by(&fetched.manufacturer, &fetched.designation);
        (&by_designation, "")
    } else {
        (wanted, ", offline too")
    };
    let alone = if wanted.manufacturer.is_none() {
        Some(name.to_owned())
    } else {
        let designation = Wanted::named(&fetched.designation);
        fetch_with(client, &designation)
            .ok()
            .filter(|(_, again, _)| again.motor_id == fetched.motor_id)
            .map(|_| fetched.designation.clone())
    };
    let sim = |alone: &str| shell_word(alone).map(|word| format!("hpr sim --motor {word}"));
    let line = match alone {
        Some(alone) if Motor::from_catalog(&alone).is_ok() => format!(
            "the bundled catalog has {} too, and `hpr sim --motor` flies the catalog's curve",
            printable(&alone)
        ),
        Some(alone)
            if !refused(&alone)
                && let Some(sim) = sim(&alone) =>
        {
            format!("kept in the cache: `{sim}` flies it, offline too")
        }
        _ => format!(
            "kept in the cache: a .ork naming it {} flies it{offline_too}",
            printable(&wanted.words())
        ),
    };
    vec![(Level::Help, line)]
}

/// `wanted`, found on ThrustCurve.org through the platform's cache (offline, the cache alone),
/// with the first file, in [`on_demand::find`]'s order, that makes a motor HPR Sim flies; `command`
/// names the command running, for a refusal. With it, the warnings for flying that file: a file asked
/// for that ThrustCurve.org's refusal kept from being looked for (issue #880), what its reader warned
/// of ([`Motor::warnings`]), a curve too far from ThrustCurve.org's record
/// ([`Found::check_warning`]), and masses too far from it ([`Found::mass_warnings`], issues #578 and
/// #994).
pub(crate) fn fetch(
    wanted: &Wanted,
    offline: bool,
    command: &str,
) -> Result<(Motor, ThrustCurveMotor, Vec<InputWarning>), Failure> {
    fetch_with(&client(offline, command)?, wanted)
}

/// As [`fetch`], through `client`. A command that looks for several motors asks through one client,
/// which stops asking a server that refuses or can't be reached ([`Client::fetch`]). A name that is a
/// path is refused before anything is asked ([`no_motors_name`]).
pub(crate) fn fetch_with<T: Transport>(
    client: &Client<T>,
    wanted: &Wanted,
) -> Result<(Motor, ThrustCurveMotor, Vec<InputWarning>), Failure> {
    let maker = wanted.manufacturer.as_deref();
    if let Some(refused) = no_motors_name(&wanted.name).or_else(|| maker.and_then(no_makers_name)) {
        return Err(refused);
    }
    let (found, motor) = on_demand::find_with(client, wanted, now_s(), build)
        .map_err(|error| refused(wanted, &error))?;
    let read = motor
        .warnings()
        .iter()
        .map(|warning| format!("curve file {}, {warning}", found.file.simfile_id));
    let not_looked_for = wanted
        .prefer
        .as_ref()
        .zip(
            found
                .preferred_refused
                .as_ref()
                .map(|refusal| refusal_words("ThrustCurve.org", refusal))
                .or_else(|| found.preferred_failed.clone()),
        )
        .map(|(asked, why)| {
            format!(
                "file {asked} couldn't be looked for: {why}. HPR Sim takes the motor's file {} \
                 instead, whose curve may differ",
                found.file.simfile_id
            )
        });
    let warnings = not_looked_for
        .into_iter()
        .chain(read)
        .chain(found.check_warning())
        .chain(found.mass_warnings())
        .map(|message| InputWarning {
            at: "ThrustCurve.org".to_owned(),
            kind: WarningKind::Unusual,
            message: printable(&message),
        })
        .collect();
    Ok((motor, described(&found)?, warnings))
}

/// The refusal of a motor's name that isn't written as one is ([`no_name`]): it may be a file's path,
/// and asking ThrustCurve.org for it would send the path there and find nothing. A blank one is
/// refused too, as it names nothing.
pub(crate) fn no_motors_name(name: &str) -> Option<Failure> {
    no_name(
        name,
        "motor",
        |word| marked_designation(word) || joined_makers(word) || initials(word),
        "a motor is named by its designation alone, in capitals, such as H128W or F27R/L, and a motor \
         file by its path, which ends in .eng or .rse and which `hpr sim --motor` reads",
    )
}

/// The same for a maker's name. A blank one passes, since a design can leave its motor's maker out.
pub(crate) fn no_makers_name(name: &str) -> Option<Failure> {
    if name.trim().is_empty() {
        return None;
    }
    no_name(
        name,
        "maker",
        |word| joined_makers(word) || initials(word),
        "a maker is named by its name or its abbreviation alone, such as AeroTech or Cesaroni",
    )
}

/// The refusal of `name`, unless it's written as a `whose` ("motor", "maker") name is, or if an option
/// was run into it. A name starts with a letter or a digit, and has only letters, digits, spaces and
/// the marks that real ones have. A word of it with a slash, or a dot before its end (`Inc.`), passes
/// only if the whole word is a form that real names have one in, which `marked` tells: whatever stands
/// before or after such a form makes it a path. `help` says how a name is written.
fn no_name(name: &str, whose: &str, marked: impl Fn(&str) -> bool, help: &str) -> Option<Failure> {
    let name = name.trim();
    let shown = printable(name);
    let refused = |what: String, help: &str| {
        let unasked = "HPR Sim hasn't asked ThrustCurve.org for this one";
        Some(Failure::helped(what, format!("{help}. {unasked}")))
    };
    if name.is_empty() {
        return refused(format!("the {whose}'s name is blank"), help);
    }
    if name.starts_with('-') || name.contains(" --") {
        return refused(
            format!("{shown}: this holds an option, so it is no {whose}'s name"),
            "give the name and the option apart: quotes around both make them one name",
        );
    }
    let marks = |c: char| c.is_alphanumeric() || " -_.,+()/&'".contains(c);
    let written = |word: &str| {
        let word = word.trim_end_matches(',');
        !word.strip_suffix('.').unwrap_or(word).contains(['/', '.']) || marked(word)
    };
    if name.starts_with(char::is_alphanumeric)
        && name.chars().all(marks)
        && name.split(' ').all(written)
    {
        return None;
    }
    refused(
        format!("{shown}: this isn't written as a {whose}'s name is, and may be a file's path"),
        help,
    )
}

/// Whether the whole of `word` is a motor's designation of a kind that has a slash or a dot in it:
///
/// - half, a quarter or an eighth of an A, in either case, with the T of a thin motor or none:
///   `1/2A3T`, `1/8A0.2`, `1/4A3-3T`;
/// - a thrust in tenths of a newton, below 10 N: `A0.6`, `D2.3T`;
/// - two propellants, a letter or two each: `F27R/L`, `F23FJ/L`, `7521-M840-WH/LB-P`, whose first
///   number is its maker's.
///
/// A delay can follow each: two digits at most, then a letter or none. From class H up a thrust has at least two digits, as
/// every one in ThrustCurve.org's catalog has, so the folder of an `L3-HP/AB` is no motor.
fn marked_designation(word: &str) -> bool {
    let capitals =
        |text: &str| (1..=2).contains(&text.len()) && text.bytes().all(|c| c.is_ascii_uppercase());
    let delay = |text: &str| {
        let letter = text.trim_start_matches(|c: char| c.is_ascii_digit());
        !text.is_empty()
            && text.len() - letter.len() <= 2
            && (letter.is_empty() || letter.len() == 1 && letter.as_bytes()[0].is_ascii_uppercase())
    };
    let part_of_an_a = ["1/2", "1/4", "1/8"]
        .iter()
        .find_map(|part| word.strip_prefix(part));
    let whole = part_of_an_a.map_or_else(|| word.to_owned(), str::to_ascii_uppercase);
    let whole = match whole.split_once('-') {
        Some((number, after))
            if part_of_an_a.is_none()
                && !number.is_empty()
                && number.bytes().all(|c| c.is_ascii_digit()) =>
        {
            after
        }
        _ => whole.as_str(),
    };
    let Some(class) = whole.chars().next().filter(char::is_ascii_uppercase) else {
        return false;
    };
    let digits = whole[1..]
        .bytes()
        .take_while(|c| c.is_ascii_digit())
        .count();
    let after = &whole[1 + digits..];
    let least = if class < 'H' { 1 } else { 2 };
    if !(least..=5).contains(&digits) || (part_of_an_a.is_some() && (class != 'A' || digits > 2)) {
        return false;
    }
    if part_of_an_a.is_none()
        && let Some((first, second)) = after.split_once('/')
    {
        let (second, ends) = second
            .split_once('-')
            .map_or((second, None), |(second, ends)| (second, Some(ends)));
        return capitals(first.strip_prefix('-').unwrap_or(first))
            && capitals(second)
            && ends.is_none_or(delay);
    }
    let after = match after.strip_prefix('.') {
        Some(tenths) if digits == 1 && tenths.starts_with(|c: char| c.is_ascii_digit()) => {
            &tenths[1..]
        }
        Some(_) => return false,
        None => after,
    };
    let after = after.strip_prefix('T').unwrap_or(after);
    after.is_empty() || after.strip_prefix('-').is_some_and(delay)
}

/// Whether `word` is two makers or brands joined by a slash, as OpenRocket's `AMW/ProX` and `AT/RCS`.
fn joined_makers(word: &str) -> bool {
    const JOINED: [&str; 8] = [
        "AeroTech", "AMW", "AT", "Cesaroni", "CTI", "Kosdon", "ProX", "RCS",
    ];
    let known = |side: &str| JOINED.iter().any(|maker| maker.eq_ignore_ascii_case(side));
    word.split_once('/')
        .is_some_and(|(before, after)| known(before) && known(after))
}

/// Whether `word` is initials, each letter with its dot, as in `R.A.T.T.` and `a.s.`.
fn initials(word: &str) -> bool {
    word.strip_suffix('.').is_some_and(|letters| {
        letters
            .split('.')
            .all(|letter| letter.chars().count() == 1 && letter.chars().all(char::is_alphabetic))
    })
}

/// The motor HPR Sim flies from a ThrustCurve.org file: [`on_demand::find_with`]'s reading of each
/// file, so a fetch takes the first file that makes one. A file that holds a second motor, one that
/// can't be read among them, is passed over as [`on_demand::find`] does: the motor that reads may
/// not be the one asked for.
pub(crate) fn build(file: &DataFile) -> Result<Motor, String> {
    on_demand::reads_as_one_motor(file)?;
    let text = file.text().map_err(|error| error.to_string())?;
    match file.format {
        Format::Rasp => Motor::from_eng(&text),
        Format::RockSim => Motor::from_rse(&text),
        // `find_with` asks for these two formats alone.
        other => return Err(format!("{} is not a format HPR Sim reads", other.as_str())),
    }
    .map_err(|error| error.to_string())
}

/// What HPR Sim's cache of ThrustCurve.org says about `name`, read with no network, as a `help:`
/// line for a command that didn't find it elsewhere: the motors ThrustCurve.org answered it
/// with, or the one it found, or the command that fetches it. `None` when the cache can't be
/// read, ThrustCurve.org answered that no motor has the name, or it isn't written as a motor's
/// is ([`no_motors_name`]).
pub(crate) fn cached_answer(name: &str) -> Option<String> {
    // A path is never fetched, so no command that fetches it is offered.
    if no_motors_name(name).is_some() {
        return None;
    }
    let wanted = Wanted::named(name);
    let client = client(true, "hpr motors show").ok()?;
    let line = match on_demand::find(&client, &wanted, now_s()) {
        Ok(found) => {
            let record = &found.record;
            let maker = record
                .manufacturer_abbrev
                .as_deref()
                .unwrap_or(&record.manufacturer);
            let flies = match shell_word(name) {
                Some(word) => format!("`hpr sim --motor {word}` flies it"),
                None => "`hpr sim --motor` given its name flies it".to_owned(),
            };
            format!(
                "ThrustCurve.org's {maker} {} is in HPR Sim's cache: {flies}",
                record.designation
            )
        }
        Err(FindError::Ambiguous {
            matches,
            candidates,
            ..
        }) => format!(
            "ThrustCurve.org answers {name} with {matches} motors, as HPR Sim's cache holds it: \
             {}; `hpr sim --motor` flies one named in full",
            candidates.join(", ")
        ),
        Err(error) if error.is_not_cached() => format!(
            "with a network connection, `{}` fetches it from ThrustCurve.org, and `hpr sim \
             --motor` flies it",
            command(&wanted)?
        ),
        Err(_) => return None,
    };
    Some(printable(&line))
}

/// The command that fetches `wanted`, if every word of it is one any shell takes as it is
/// ([`shell_word`]).
pub(crate) fn command(wanted: &Wanted) -> Option<String> {
    let name = shell_word(&wanted.name)?;
    let file = match &wanted.prefer {
        Some(file) => format!("--file {} ", shell_word(file)?),
        None => String::new(),
    };
    Some(match &wanted.manufacturer {
        Some(maker) => format!(
            "hpr motors fetch --manufacturer {} {file}{name}",
            shell_word(maker)?
        ),
        None => format!("hpr motors fetch {file}{name}"),
    })
}

/// What to do about a name ThrustCurve.org has no motor for.
const NOT_FOUND_HELP: &str = "check the name as ThrustCurve.org spells it, its designation \
                              (F27R/L) or common name (H128); `hpr motors list` lists the bundled \
                              catalog's motors";

/// ThrustCurve.org's refusal by its HTTP status, as a sentence with no end stop; `service` names
/// it. Every request goes to one of two addresses, so nothing at one of them (404, or 410 for
/// good) is the service moved or closed, not a motor it lacks: it answers a search that finds none
/// with an empty list.
pub(crate) fn refusal_words(service: &str, refusal: &ServerRefusal) -> String {
    let said = refusal.words(service);
    match refusal.status {
        404 | 410 => format!("{said}, so its motor service may have moved or closed"),
        _ => said,
    }
}

/// How to fly a motor without ThrustCurve.org, when it refuses, as `help:` lines.
fn without_thrustcurve(refusal: &ServerRefusal) -> Vec<String> {
    let mut help = Vec::new();
    if refusal.passes() {
        help.push(crate::run_later(refusal).to_owned());
    }
    help.extend([
        "a motor in the bundled catalog flies with no network; `hpr motors list` lists them"
            .to_owned(),
        "this motor's .eng or .rse file, from its maker or another flier, flies with `hpr sim \
         --motor FILE`"
            .to_owned(),
        format!(
            "motors fetched before still fly from the cache; --offline, or {}=1, uses them without \
             asking ThrustCurve.org",
            crate::weather::OFFLINE_VARIABLE
        ),
    ]);
    help
}

/// Why `wanted` wasn't fetched: offline with no copy, or the network failing, names the command
/// that fetches it; ThrustCurve.org refusing says how to fly without it; any other refusal says
/// what to do about it. ThrustCurve's words and the file's reach the terminal as [`printable`] text.
pub(crate) fn refused(wanted: &Wanted, error: &FindError) -> Failure {
    // A certificate refused has a cause of its own, and a cure: a sign-in page, or the clock.
    let certificate = match error {
        FindError::ThrustCurve(ThrustCurveError::Net(net @ NetError::Transport { reason, .. }))
            if reason.contains(CERTIFICATE_UNTRUSTED) || reason.contains(CERTIFICATE_DATE) =>
        {
            Some(crate::fetch_help(net))
        }
        _ => None,
    };
    let hint = || match command(wanted) {
        Some(command) => {
            format!("with a network connection, `{command}` fetches it into the cache")
        }
        None => "with a network connection, `hpr motors fetch` given its manufacturer and \
                 designation fetches it into the cache"
            .to_owned(),
    };
    let words = wanted.words();
    if error.is_not_cached() {
        let why = if crate::weather::offline_by_environment() {
            format!(" ({} is set)", crate::weather::OFFLINE_VARIABLE)
        } else {
            String::new()
        };
        Failure::helped(
            printable(&format!(
                "{words} is not in HPR Sim's cache of ThrustCurve.org, and the run is offline{why}"
            )),
            printable(&hint()),
        )
    } else if matches!(
        error,
        FindError::ThrustCurve(ThrustCurveError::Net(net @ NetError::Transport { .. }))
            if !crate::refused_for_socks(net)
    ) {
        Failure::Helped {
            message: printable(&format!("{words}: {error}")),
            help: certificate
                .into_iter()
                .chain([printable(&hint())])
                .collect(),
        }
    } else if let Some(refusal) = error.refusal() {
        if refusal.status == 400 {
            // ThrustCurve.org answers a search with 400 when it reads the name as no motor's name
            // (`commonName=NOPE`: "Invalid commonName value"), so the name is what to check.
            Failure::library(
                printable(&format!(
                    "{words}: ThrustCurve.org refused the search for this name (it answered with \
                     http status 400)"
                )),
                NOT_FOUND_HELP,
            )
        } else {
            Failure::Helped {
                message: printable(&format!(
                    "{words}: {}",
                    refusal_words("ThrustCurve.org", &refusal)
                )),
                help: without_thrustcurve(&refusal),
            }
        }
    } else {
        let help = match error {
            FindError::NotFound { .. } => NOT_FOUND_HELP.to_owned(),
            FindError::Ambiguous { .. } => {
                "name one of them by its designation in full, or give `hpr motors fetch` its \
                 --manufacturer"
                    .to_owned()
            }
            FindError::Hybrid { .. } => "fly a solid motor; `hpr motors list` lists the bundled \
                 catalog's"
                .to_owned(),
            FindError::NoFile { .. } => "fly another motor, or give `hpr sim --motor` a .eng or \
                 .rse file of this one's curve"
                .to_owned(),
            FindError::ThrustCurve(ThrustCurveError::Net(net)) => crate::fetch_help(net),
            // Anything else is ThrustCurve.org's answer that HPR Sim can't use.
            _ => "ThrustCurve.org's answer can't be used; run it again later, and if it stays \
                  refused, report it at https://github.com/nrdptel/fusionspace-eridanus/issues"
                .to_owned(),
        };
        Failure::library(printable(&format!("{words}: {error}")), printable(&help))
    }
}

/// The output's record of a motor found.
fn described(found: &Found) -> Result<ThrustCurveMotor, Failure> {
    let read_from = read_from_any(&found.fetched, found.fetched.last())
        .ok_or_else(|| Failure::helped("ThrustCurve.org's answer was not read", crate::BUG_HELP))?;
    Ok(ThrustCurveMotor {
        manufacturer: found
            .record
            .manufacturer_abbrev
            .clone()
            .unwrap_or_else(|| found.record.manufacturer.clone()),
        designation: found.record.designation.clone(),
        common_name: found.record.common_name.clone(),
        motor_id: found.record.motor_id.clone(),
        file_id: found.file.simfile_id.clone(),
        format: match found.file.format {
            Format::RockSim => FileFormat::Rse,
            _ => FileFormat::Eng,
        },
        measured_by: found.file.source.clone(),
        license: found.file.license.clone(),
        page: found.file.source_url.clone(),
        read_from,
        not_saved: found.fetched.iter().find_map(|one| one.not_saved.clone()),
    })
}

/// What there is to say of the answers that gave `motor`, each a sentence with no full stop: that
/// it rests on an old copy, with its date and why, and that it couldn't be saved. Every command
/// that flies a fetched motor says these; none for a motor fetched and saved now, or whose copy is
/// fresh.
pub(crate) fn age_words(motor: &ThrustCurveMotor) -> Vec<String> {
    let name = printable(&motor.designation);
    let stale = matches!(motor.read_from, ReadFrom::StaleCache { .. }).then(|| {
        let read = lowercase_first(&read_from_line(&motor.read_from));
        printable(&format!(
            "ThrustCurve.org's {name} rests on an answer {read}"
        ))
    });
    let unsaved = motor.not_saved.as_ref().map(|why| {
        printable(&format!(
            "ThrustCurve.org's {name} was not saved for later or offline: {why}"
        ))
    });
    stale.into_iter().chain(unsaved).collect()
}

/// A curve file in words, as [`printable`] text: `5f42…, RockSim (.rse), from a user, public
/// domain`.
pub(crate) fn file_words(motor: &ThrustCurveMotor) -> String {
    let format = match motor.format {
        FileFormat::Eng => "RASP (.eng)",
        FileFormat::Rse => "RockSim (.rse)",
    };
    let measured = match motor.measured_by.as_deref() {
        Some("cert") => "from a certification test".to_owned(),
        Some("mfr") => "from the manufacturer".to_owned(),
        Some("user") => "from a user".to_owned(),
        Some(other) => format!("from `{other}`"),
        None => "its source not stated".to_owned(),
    };
    let license = match motor.license.as_deref() {
        Some("PD") => "public domain".to_owned(),
        Some(other) => format!("license `{other}`"),
        None => "no license stated".to_owned(),
    };
    printable(&format!(
        "{}, {format}, {measured}, {license}",
        motor.file_id
    ))
}

/// `word` as one word that POSIX shells, PowerShell and Windows' `cmd` all take as it is: as it
/// is when it holds only letters, digits and `/._+-`, in double quotes when it also holds spaces;
/// `None` for anything else, or a word that starts with `-` and would read as an option.
pub(crate) fn shell_word(word: &str) -> Option<String> {
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._+-".contains(c);
    if word.is_empty() || word.starts_with('-') || !word.chars().all(|c| plain(c) || c == ' ') {
        return None;
    }
    Some(if word.contains(' ') {
        format!("\"{word}\"")
    } else {
        word.to_owned()
    })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::io::{BufRead, BufReader};
    use std::net::{SocketAddr, TcpListener};
    use std::path::Path;
    use std::rc::Rc;
    use std::time::Duration;

    use hpr::hpr_net::{Cache, Http, HttpConfig, Mode, RetryAfter, TransportError};

    use super::*;

    #[test]
    fn a_word_every_shell_takes_as_it_is_or_none() {
        assert_eq!(shell_word("F27R/L").as_deref(), Some("F27R/L"));
        assert_eq!(
            shell_word("Cesaroni Technology").as_deref(),
            Some("\"Cesaroni Technology\"")
        );
        for unsafe_word in [
            "it's",
            "x & calc & x",
            "a\"b",
            "$(id)",
            "-h",
            "",
            "a\u{1b}b",
        ] {
            assert_eq!(shell_word(unsafe_word), None, "{unsafe_word:?}");
        }
    }

    #[test]
    fn the_command_names_the_maker_when_given() {
        assert_eq!(
            command(&Wanted::named("F27R/L")).as_deref(),
            Some("hpr motors fetch F27R/L")
        );
        assert_eq!(
            command(&Wanted::by("Cesaroni Technology", "1266J760-19A")).as_deref(),
            Some("hpr motors fetch --manufacturer \"Cesaroni Technology\" 1266J760-19A")
        );
        assert_eq!(command(&Wanted::by("x & calc", "H128W")), None);
    }

    /// ThrustCurve.org answering with an error status was reached, so its refusal doesn't send
    /// the user to find a network connection; a fetch that never reached it does.
    #[test]
    fn a_refused_request_is_not_sent_to_find_a_connection() {
        let url = || "https://www.thrustcurve.org/".to_owned();
        let help = |net: NetError| {
            let error = FindError::ThrustCurve(ThrustCurveError::Net(net));
            let Failure::Helped { help, .. } = refused(&Wanted::named("H128W"), &error) else {
                panic!("an input failure");
            };
            help.join("\n")
        };
        let status = |status: u16| NetError::Status {
            url: url(),
            refusal: ServerRefusal::new(status, None),
        };
        for code in [401, 403, 404, 410, 429, 500, 503] {
            let refused_by_status = help(status(code));
            assert!(
                refused_by_status.contains("`hpr motors list` lists them"),
                "{code}: {refused_by_status}"
            );
            assert!(
                !refused_by_status.contains("connection"),
                "{code}: {refused_by_status}"
            );
        }
        // A 400 is ThrustCurve.org reading the name as no motor's: the name is what to check.
        let bad_name = help(status(400));
        assert!(
            bad_name.starts_with("check the name as ThrustCurve.org spells it"),
            "{bad_name}"
        );
        let unreached = help(NetError::Transport {
            url: url(),
            reason: "io: Connection refused".to_owned(),
        });
        assert!(
            unreached.starts_with("with a network connection, `hpr motors fetch H128W`"),
            "{unreached}"
        );
    }

    /// A file under `hpr-net`'s test fixtures.
    fn fixture(name: &str) -> Vec<u8> {
        std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../hpr-net/tests/fixtures")
                .join(name),
        )
        .unwrap()
    }

    /// The real HTTP transport, sent to a server on 127.0.0.1 in place of ThrustCurve.org.
    struct Loopback {
        http: Http,
        addr: SocketAddr,
    }

    impl Loopback {
        /// A server that answers a request whose path holds `refuse` with the hand-written
        /// `refusals/<file>.http` (that folder's `README.md`), and any other with Z20-INVENTED's
        /// replayed search.
        fn start(refuse: &'static str, file: &str) -> Self {
            let refusal = String::from_utf8(fixture(&format!("refusals/{file}.http"))).unwrap();
            let (head, body) = refusal.split_once("\n\n").unwrap();
            let refusal = format!("{}\r\n\r\n{body}", head.replace('\n', "\r\n"));
            let search = fixture("replay/thrustcurve-standin-search-Z20.json");
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    let Ok(mut stream) = stream else { continue };
                    let mut request = String::new();
                    let mut lines = BufReader::new(&stream).lines();
                    while let Some(Ok(line)) = lines.next()
                        && !line.is_empty()
                    {
                        request.push_str(&line);
                    }
                    // Then the stream closes, which ends the body.
                    let _ = if request.contains(refuse) {
                        stream.write_all(refusal.as_bytes())
                    } else {
                        stream
                            .write_all(b"HTTP/1.1 200 OK\r\n\r\n")
                            .and_then(|()| stream.write_all(&search))
                    };
                }
            });
            let mut config = HttpConfig::default();
            config.proxy_from_env = false;
            Self {
                http: Http::with_config(config),
                addr,
            }
        }
    }

    impl Transport for Loopback {
        fn get(&self, url: &str) -> Result<Vec<u8>, TransportError> {
            let path = url
                .strip_prefix("https://www.thrustcurve.org")
                .ok_or("another host")?;
            self.http.get(&format!("http://{}{path}", self.addr))
        }

        fn wait(&self, _url: &str, _pause: Duration) {}
    }

    /// With nothing cached, a refusal of the search or of the download says that ThrustCurve.org
    /// refused, why in plain words and for how long when it says, and then how to fly without it:
    /// a bundled motor, a file, or what the cache holds. The answers are written by hand after the
    /// HTTP standards, not captured, and come over HTTP from a server in the test.
    #[test]
    fn a_refusal_says_who_refused_and_how_to_fly_without_it() {
        let offline = [
            "a motor in the bundled catalog flies with no network; `hpr motors list` lists them",
            "this motor's .eng or .rse file, from its maker or another flier, flies with `hpr sim \
             --motor FILE`",
            "motors fetched before still fly from the cache; --offline, or HPR_OFFLINE=1, uses \
             them without asking ThrustCurve.org",
        ];
        let later = Some("run it again later");
        let after_the_wait = Some("run it again once that wait is over");
        for (file, said, when) in [
            (
                "401",
                "refused to answer, as it wants a key HPR Sim doesn't have (HTTP status 401)",
                None,
            ),
            (
                "403",
                "refused to answer, as it doesn't allow this request (HTTP status 403)",
                None,
            ),
            (
                "404",
                "refused to answer, as it has nothing at this address (HTTP status 404), so its \
                 motor service may have moved or closed",
                None,
            ),
            (
                "410",
                "refused to answer, as it has taken this address away for good (HTTP status 410), \
                 so its motor service may have moved or closed",
                None,
            ),
            (
                "429",
                "refused to answer, as it has had too many requests (HTTP status 429)",
                later,
            ),
            (
                "429-retry-after-2",
                "refused to answer, as it has had too many requests (HTTP status 429), and asks \
                 for a wait of 2 seconds",
                after_the_wait,
            ),
            (
                "429-retry-after-120",
                "refused to answer, as it has had too many requests (HTTP status 429), and asks \
                 for a wait of 2 minutes",
                after_the_wait,
            ),
            (
                "503",
                "couldn't answer, as it is out of service for now (HTTP status 503)",
                later,
            ),
        ] {
            for refuse in ["/search.json", "/download.json"] {
                let cache = tempfile::tempdir().unwrap();
                let client = Client::new(
                    Loopback::start(refuse, file),
                    Cache::new(cache.path()),
                    Mode::Online,
                );
                let Err(Failure::Helped { message, help }) =
                    fetch_with(&client, &Wanted::named("Z20-INVENTED"))
                else {
                    panic!("{file} on {refuse}: refused, with help");
                };
                assert_eq!(
                    message,
                    format!("Z20-INVENTED: ThrustCurve.org {said}"),
                    "{file} on {refuse}"
                );
                let expected: Vec<&str> = when.into_iter().chain(offline).collect();
                assert_eq!(help, expected, "{file} on {refuse}");
            }
        }
    }

    /// Runs `hpr` with `args` in this process, online over `cache`, every request answered 429
    /// with a wait of two minutes in place of the network. The exit, what it wrote on standard
    /// output and standard error, and how many requests it sent.
    fn refused_run(args: &[&str], cache: &Path) -> (crate::Exit, String, String, usize) {
        let requests = Rc::new(Cell::new(0));
        let counted = Rc::clone(&requests);
        let busy = move |_: &str| {
            counted.set(counted.get() + 1);
            Err(TransportError::Status {
                status: 429,
                retry_after: Some(RetryAfter::Seconds(120)),
            })
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit = crate::weather::with_online_cache(cache, || {
            crate::waiting::with_answers(busy, || crate::run(args, &mut out, &mut err))
        });
        let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
        (exit, text(out), text(err), requests.get())
    }

    /// A design with three motors no catalog holds, each in a mount and with a digest of its own,
    /// asks ThrustCurve.org once: the first refusal answers for the rest. The error names each
    /// motor, and says what to do once.
    #[test]
    fn a_design_with_three_unknown_motors_sends_one_refused_request() {
        let ork = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../validation/fixtures/ork/guides/no-curve.ork");
        let xml = std::fs::read_to_string(ork).unwrap();
        let (start, end) = (
            xml.find("<innertube>").unwrap(),
            xml.find("</innertube>").unwrap() + "</innertube>".len(),
        );
        let mount = &xml[start..end];
        let another = |n: u8| {
            mount
                .replace("-000000000003</id>", &format!("-00000000001{n}</id>"))
                .replace("Z9-INVENTED", &format!("Z{n}-INVENTED"))
                .replace(
                    "0123456789abcdef0123456789abcdef",
                    &format!("{n}").repeat(32),
                )
        };
        let folder = tempfile::tempdir().unwrap();
        let design = folder.path().join("three.ork");
        let three = format!("{}{}{}{}", &xml[..end], another(7), another(8), &xml[end..]);
        std::fs::write(&design, three).unwrap();

        let args = ["hpr", "sim", design.to_str().unwrap()];
        let (exit, _, err, requests) = refused_run(&args, &folder.path().join("cache"));
        assert_eq!(exit, crate::Exit::Failure, "{err}");
        assert_eq!(requests, 1, "{err}");
        for name in ["Z7-INVENTED", "Z8-INVENTED", "Z9-INVENTED"] {
            assert!(
                err.contains(&format!("{name}: ThrustCurve.org refused to answer")),
                "{err}"
            );
        }
        for line in [
            "`hpr motors list` lists them",
            "--offline, or HPR_OFFLINE=1",
        ] {
            assert_eq!(err.matches(line).count(), 1, "{err}");
        }
    }

    /// Puts Z20-INVENTED's search and RASP download in `cache`, as fetched `age_s` seconds ago.
    fn keep_z20(cache: &Path, age_s: u64) {
        let cache = Cache::new(cache);
        for (query, answer) in [
            (
                "search.json?manufacturer=Invented&designation=Z20-INVENTED",
                "search",
            ),
            ("search.json?designation=Z20-INVENTED", "search"),
            (
                "download.json?motorId=e000000000000000000000f4&format=RASP&data=file",
                "download",
            ),
        ] {
            let copy = fixture(&format!("replay/thrustcurve-standin-{answer}-Z20.json"));
            let url = format!("{}/{query}", thrustcurve::BASE_URL);
            cache.put(&url, &copy, now_s() - age_s).unwrap();
        }
    }

    /// A file asked for by its id is looked for among the RockSim files when the RASP ones lack it.
    /// ThrustCurve.org refuses that list, with no copy of it: another of the motor's files is
    /// taken, and a warning says which file wasn't looked for, why, and which one is taken.
    #[test]
    fn a_file_a_refusal_kept_from_being_looked_for_is_warned_of() {
        let folder = tempfile::tempdir().unwrap();
        keep_z20(folder.path(), 60);
        let asked = "f00000000000000000000099";
        let fetch = ["hpr", "motors", "fetch", "Z20-INVENTED"];
        let (exit, usual, err, requests) = refused_run(&fetch, folder.path());
        assert_eq!((exit, requests), (crate::Exit::Success, 0), "{err}");
        assert!(!err.contains("looked for"), "{err}");

        let args = ["hpr", "motors", "fetch", "--file", asked, "Z20-INVENTED"];
        let (exit, out, err, requests) = refused_run(&args, folder.path());
        assert_eq!((exit, requests), (crate::Exit::Success, 1), "{err}");
        assert_eq!(out, usual);
        let warned = err
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains(&format!(
                "warning: ThrustCurve.org, file {asked} couldn't be looked for: ThrustCurve.org \
                 refused to answer, as it has had too many requests (HTTP status 429), and asks \
                 for a wait of 2 minutes. HPR Sim takes the motor's file "
            ));
        assert!(warned, "{err}");
    }

    /// A motor flown from a stale copy says so in `hpr sim`'s text, on a line under the motor's,
    /// with the refusal that kept it from being fetched again. A fresh copy has no such line.
    #[test]
    fn a_flight_on_a_stale_copy_says_so() {
        let design = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../validation/fixtures/ork/pod-flights/pods-none.ork");
        let args = [
            "hpr",
            "sim",
            design.to_str().unwrap(),
            "--motor",
            "Z20-INVENTED",
        ];
        for (age_s, stale) in [(60, false), (3 * 86_400, true)] {
            let folder = tempfile::tempdir().unwrap();
            keep_z20(folder.path(), age_s);
            let (exit, out, err, requests) = refused_run(&args, folder.path());
            assert_eq!(exit, crate::Exit::Success, "{err}");
            assert_eq!(requests, usize::from(stale), "{out}{err}");
            let mut motors = out.lines().filter(|line| line.starts_with("motor: "));
            let first = motors.next().unwrap();
            assert!(first.contains("ThrustCurve.org's Z20-INVENTED"), "{first}");
            let second = motors.next();
            assert_eq!(second.is_some(), stale, "{out}");
            if let Some(second) = second {
                assert!(
                    second.starts_with(
                        "motor: ThrustCurve.org's Z20-INVENTED rests on an answer from the cache, \
                         stale, fetched 2"
                    ) && second.contains("ThrustCurve.org refused to answer"),
                    "{second}"
                );
            }
        }
    }

    /// A motor fetched three days ago flies from its copy when ThrustCurve.org refuses, and the
    /// output says that the copy is stale and why, in the refusal's own words. The search and the
    /// download, and the look for the name alone after a fetch by maker, send one request.
    #[test]
    fn a_refusal_with_a_copy_is_said_beside_the_copy() {
        let folder = tempfile::tempdir().unwrap();
        keep_z20(folder.path(), 3 * 86_400);

        let args = [
            "hpr",
            "motors",
            "fetch",
            "--manufacturer",
            "Invented",
            "Z20-INVENTED",
        ];
        let (exit, out, err, requests) = refused_run(&args, folder.path());
        assert_eq!(exit, crate::Exit::Success, "{err}");
        assert_eq!(requests, 1, "{out}{err}");
        let first = out.lines().next().unwrap();
        assert!(
            first.contains("from ThrustCurve.org: from the cache, stale, fetched 2"),
            "{first}"
        );
        assert!(
            first.ends_with(
                "Z: ThrustCurve.org refused to answer, as it has had too many requests (HTTP \
                 status 429), and asks for a wait of 2 minutes"
            ),
            "{first}"
        );
        assert!(
            err.contains("`hpr sim --motor Z20-INVENTED` flies it"),
            "{err}"
        );
    }

    /// A control character from ThrustCurve's answer, such as an escape, never reaches the
    /// terminal.
    #[test]
    fn thrustcurve_text_reaches_the_terminal_printable() {
        let error = FindError::Ambiguous {
            wanted: "G41".to_owned(),
            matches: 2,
            candidates: vec!["A\u{1b}]0;x\u{7} G41".to_owned(), "B G41".to_owned()],
        };
        let Failure::Helped { message, help } = refused(&Wanted::named("G41"), &error) else {
            panic!("an input failure");
        };
        assert!(!message.chars().any(char::is_control), "{message:?}");
        // What to do: name one in full, or give its maker.
        assert_eq!(help.len(), 1, "{help:?}");
        assert!(help[0].contains("--manufacturer"), "{help:?}");
        let motor = ThrustCurveMotor {
            manufacturer: "A".to_owned(),
            designation: "G41".to_owned(),
            common_name: None,
            motor_id: "e00000000000000000000001".to_owned(),
            file_id: "f\u{1b}[2J".to_owned(),
            format: FileFormat::Eng,
            measured_by: Some("x\u{1b}]0;owned\u{7}".to_owned()),
            license: Some("\u{9b}31m".to_owned()),
            page: None,
            read_from: crate::output::ReadFrom::Network {
                fetched_at_unix_s: 0,
            },
            not_saved: None,
        };
        assert!(!file_words(&motor).chars().any(char::is_control));
    }
}
