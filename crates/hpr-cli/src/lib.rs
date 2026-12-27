//! The `hpr` command-line tool: its commands, the types their `--json` output takes, and the
//! registry the README's command table is generated from.
//!
//! The guide's page on [the command line][guide-cli] says what each command does, shows its
//! output, and lists the exit codes. This crate is the tool's own code; programs should use the
//! [`hpr`] library instead, which this crate calls.
//!
//! [guide-cli]: https://hpr.fusionspace.co/cli.html
//!
//! [`run`] is the whole tool: the `hpr` binary is a `main` that hands it the process's arguments
//! and exits with the [`Exit`] it returns. Tests and `cargo xtask cli` call it the same way, so the
//! output they check is the output a user sees.
//!
//! Every command prints text for a person, or, with `--json`, exactly one JSON document on
//! standard output. That document is the command's own output type ([`output`]) when it succeeds,
//! and an [`output::ErrorDocument`] when it doesn't. A command that has a result to give and still
//! fails ([`Failure::Printed`]) gives its own, which says why. [`schemas`] generates the published JSON
//! Schema of each, which `cargo xtask cli` writes to `schema/cli/`. The text puts the result alone
//! on standard output and every `error:`, `warning:`, `note:` and `help:` line on standard error
//! ([`console`]).
//!
//! Commands whose milestone hasn't come yet are registered with the rest, so `hpr --help`, the
//! completions and the README list them. They refuse with [`Exit::NotAvailable`] and name the
//! milestone that brings them ([`registry::availability`]).

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the command-line tool reads files; it is not part of the pure core"
)]

pub mod analyze;
mod choose;
pub mod compare;
pub mod console;
pub mod convert;
mod convert_design;
mod dates;
pub mod fit;
#[allow(
    missing_docs,
    reason = "copied unchanged from the product system (ADR-164), whose `ColorWhen` variants \
              carry no doc comments; `--color`'s help says what they mean"
)]
// Kept byte for byte as the system writes it, so `cargo fmt` doesn't rewrap it.
#[rustfmt::skip]
pub mod fs_style;
mod help;
mod launch_notes;
#[cfg(test)]
mod launch_site;
pub mod mc;
mod mc_text;
mod motor_cg;
pub mod motor_fetch;
pub mod motor_search;
pub mod motors;
pub mod motors_update;
pub mod output;
mod plot;
pub mod registry;
pub mod sim;
mod sim_text;
mod spread;
pub mod trust;
mod typed;
mod units;
mod waiting;
pub mod weather;

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use clap_complete::Shell;
use serde::Serialize;

use crate::console::{Console, Diagnostics, Level, Paint, Paints, Text};
use crate::fs_style::ColorWhen;
use crate::output::{Completions, ErrorDocument, ErrorKind};
use crate::registry::Availability;

/// What `hpr --version` prints after the name: the version and the designation (ADR-164).
/// A test holds it to [`hpr::hpr_core::tool`]'s.
const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), " · FS-ACHERNAR · SW · TOOL 001");

/// The name `hpr --version` prints before [`VERSION`], and each command's `--version` too:
/// `FusionSpace HPR` ([ADR-199][adr-199] §3), so the line is the stamp files carry
/// ([`hpr::hpr_core::tool::stamp`]). The command itself stays `hpr`.
///
/// [adr-199]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0199-the-2026-10-07-fusionspace-hpr.md
const DISPLAY_NAME: &str = hpr::hpr_core::tool::NAME;

/// The command line as clap parses it: [`Cli`]'s derived command, with [`DISPLAY_NAME`] on it and
/// on every command under it, and each command's examples and guide after its help
/// ([`help::with_examples`]). Without the name, clap names a command's version by its
/// binary's name and the command's, joined with a hyphen. The binary's name is set to `hpr`, so
/// the usage lines say `hpr` whatever the file is called (`hpr.exe` on Windows).
pub fn command() -> clap::Command {
    fn named(command: clap::Command) -> clap::Command {
        command.display_name(DISPLAY_NAME).mut_subcommands(named)
    }
    help::with_examples(named(Cli::command())).bin_name("hpr")
}

/// How a run of `hpr` ended: its process exit status.
///
/// | code | meaning |
/// |---|---|
/// | 0 | the command did what was asked |
/// | 1 | it couldn't: an input was missing, unreadable or refused |
/// | 2 | the command line was wrong: an unknown command or option, or a missing argument |
/// | 3 | the command is registered but its milestone hasn't come yet |
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    /// The command did what was asked.
    Success,
    /// The command couldn't do it: an input was missing, unreadable or refused.
    Failure,
    /// The command line was wrong. Clap's own convention, which its usage errors keep.
    Usage,
    /// The command exists but isn't available yet.
    NotAvailable,
}

impl Exit {
    /// The process exit status.
    pub fn code(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::Failure => 1,
            Self::Usage => 2,
            Self::NotAvailable => 3,
        }
    }
}

/// The command line: global options and one command.
#[derive(Debug, Parser)]
#[command(
    name = "hpr",
    version = VERSION,
    about = "FusionSpace HPR · Sim simulates the flights of hobby and high-power rockets",
    long_about = "FusionSpace HPR · Sim simulates the flights of hobby and high-power rockets.\n\n\
                  Every command prints text, or one JSON document with --json. \
                  Run a command marked \"not available yet\" and it names the milestone that \
                  brings it.",
    propagate_version = true,
    arg_required_else_help = true,
    styles = fs_style::CLAP_STYLES
)]
pub struct Cli {
    /// Print one JSON document on standard output instead of text, errors included.
    #[arg(long, global = true)]
    pub json: bool,
    /// When to use color. With auto, output to a terminal is colored, and NO_COLOR, FORCE_COLOR
    /// and CLICOLOR_FORCE are followed. JSON output never has color
    #[arg(long, global = true, value_enum, default_value_t = ColorWhen::Auto, value_name = "WHEN")]
    pub color: ColorWhen,
    /// The command to run.
    #[command(subcommand)]
    pub command: Command,
}

/// The commands, in the order `hpr --help` lists them.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Fly a design (.ork, .hpr, .hprz or a rocket's .json) off a rail and print its flight; save
    /// its recording with --export
    Sim(sim::SimArgs),
    /// Convert a motor file between .eng and .rse, write a catalog motor as either, or convert a
    /// design between .ork, .hpr and .hprz
    Convert(convert::ConvertArgs),
    /// Look up motors in the bundled catalog, read a .eng or .rse motor file, fetch a curve from
    /// ThrustCurve.org, or search vendors' stock and prices
    #[command(subcommand)]
    Motors(motors::MotorsCommand),
    /// Fetch a launch day's weather, or read a weather file, as a profile of air and wind
    ///
    /// For a launch still to come, use `open-meteo` or `gfs`, or `rap` in the contiguous U.S. and
    /// nearby. For one already flown, use `open-meteo --historical`, `wyoming` or `era5`.
    #[command(subcommand)]
    Weather(weather::WeatherCommand),
    /// Fly a design many times with its inputs scattered at random, and print how its apogee and
    /// landing spread; save every flight with --export
    ///
    /// A spread given as a fraction is one standard deviation as a share of the value: 0.03 is
    /// 3%. Every spread is 0 unless given, so only the inputs given one are scattered.
    Mc(mc::McArgs),
    /// Search a design's parameters for a goal (not available yet)
    Optimize(Planned),
    /// Set a flight log against a simulation of it: how far the logged height and speed lie from
    /// the simulated, and each reading beside the simulation's
    Compare(compare::CompareArgs),
    /// Fit a design's simulation to its flight's log: the drag, impulse, wind and mass it points
    /// to, most with a 90% interval
    Fit(fit::FitArgs),
    /// Read a flight log and print its readings, with no design file
    Analyze(analyze::AnalyzeArgs),
    /// Diagnose what went wrong in a flight from its log (not available yet)
    Diagnose(Planned),
    /// Print a shell completion script for `hpr`
    Completions(CompletionsArgs),
}

impl Command {
    /// The command's name, as typed.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Sim(_) => "sim",
            Self::Convert(_) => "convert",
            Self::Motors(_) => "motors",
            Self::Weather(_) => "weather",
            Self::Mc(_) => "mc",
            Self::Optimize(_) => "optimize",
            Self::Compare(_) => "compare",
            Self::Fit(_) => "fit",
            Self::Analyze(_) => "analyze",
            Self::Diagnose(_) => "diagnose",
            Self::Completions(_) => "completions",
        }
    }
}

/// The arguments of a command that isn't available yet: anything, so that the refusal names the
/// milestone instead of complaining about an option the command will one day have.
#[derive(Debug, clap::Args)]
pub struct Planned {
    /// Accepted and ignored until the command arrives.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, hide = true)]
    pub args: Vec<OsString>,
}

/// `hpr completions`'s arguments.
#[derive(Debug, clap::Args)]
pub struct CompletionsArgs {
    /// The shell to write the script for.
    #[arg(value_enum)]
    pub shell: Shell,
}

/// Why a command stopped. [`run`] reports it as text or as an [`ErrorDocument`].
#[derive(Debug)]
///
/// A refusal is always [`Failure::Helped`]: there is no variant for one that says only what went
/// wrong, so a new refusal without a next step doesn't compile, as the product system's `cli.md`
/// (*Errors*) asks of every one (#410).
pub(crate) enum Failure {
    /// An input was missing, unreadable or refused: the message, then each thing to do about it,
    /// written as `help:` lines after the `error:` line; never none.
    Helped {
        /// What went wrong.
        message: String,
        /// What to do, the most useful last.
        help: Vec<String>,
    },
    /// The command printed its whole result and has still failed. In text this is told as
    /// [`Failure::Helped`] is. With `--json` the document printed already says why, and one more
    /// would leave two on standard output, so the exit status alone is left to add.
    Printed {
        /// What went wrong.
        message: String,
        /// What to do, the most useful last.
        help: Vec<String>,
    },
    /// The command's milestone hasn't come yet.
    NotAvailable {
        /// The command.
        command: &'static str,
        /// The milestone that brings it.
        milestone: &'static str,
    },
    /// Standard output, or standard error beside it, couldn't be written, such as a closed pipe.
    Output(io::Error),
}

impl Failure {
    /// An input refused with one thing to do about it.
    pub(crate) fn helped(message: impl Into<String>, help: impl Into<String>) -> Self {
        Self::Helped {
            message: message.into(),
            help: vec![help.into()],
        }
    }

    /// A refusal whose message comes from a library and may end in that library's hint
    /// ([`library_hint`]): the hint is the `help:` line when there is one, else `help`.
    pub(crate) fn library(message: impl Into<String>, help: impl Into<String>) -> Self {
        let (message, hints) = library_hint(message.into());
        let help = if hints.is_empty() {
            vec![help.into()]
        } else {
            hints
        };
        Self::Helped { message, help }
    }
}

/// The `help:` line of a refusal only a fault in HPR Sim itself can cause.
pub(crate) const BUG_HELP: &str = "this is a bug in HPR Sim; report it with the command line at \
                                   https://github.com/nrdptel/fusionspace-eridanus/issues";

/// `path` couldn't be written, with what to do about it: a folder given for a file, a folder
/// that doesn't exist, or one that can't be written to.
pub(crate) fn unwritable(path: &str, error: &io::Error) -> Failure {
    let file = Path::new(path);
    let help = if file.is_dir() {
        "give the path of a file, not a folder".to_owned()
    } else {
        match error.kind() {
            io::ErrorKind::NotFound => match file.parent() {
                Some(folder) if !folder.as_os_str().is_empty() => format!(
                    "make the folder {} first, or write the file somewhere else",
                    printable(&folder.to_string_lossy())
                ),
                _ => "check the path; one that doesn't start at the root starts from the current \
                      folder"
                    .to_owned(),
            },
            io::ErrorKind::PermissionDenied => {
                "write it to a folder you can write to, such as one in your home folder".to_owned()
            }
            _ => "check the path, that its folder can be written to, and that the disk has room"
                .to_owned(),
        }
    };
    Failure::helped(format!("{}: {error}", printable(path)), help)
}

/// Whether a fetch was refused before it left, the environment's proxy being SOCKS
/// ([`hpr::hpr_net::SOCKS_REFUSED`]): the help is then about the proxy, not the connection.
pub(crate) fn refused_for_socks(error: &hpr::hpr_net::NetError) -> bool {
    matches!(
        error,
        hpr::hpr_net::NetError::Transport { reason, .. }
            if reason.contains(hpr::hpr_net::SOCKS_REFUSED)
    )
}

/// When to run a command again after a refusal that passes, by whether the server asked for a wait.
pub(crate) fn run_later(refusal: &hpr::hpr_net::ServerRefusal) -> &'static str {
    match refusal.retry_after_s {
        None | Some(0) => "run it again later",
        Some(_) => "run it again once that wait is over",
    }
}

/// What to do about a fetch that failed, as its refusal's `help:` line, by why it failed.
pub(crate) fn fetch_help(error: &hpr::hpr_net::NetError) -> String {
    use hpr::hpr_net::{CERTIFICATE_DATE, CERTIFICATE_UNTRUSTED, NetError, WEB_PAGE};
    match error {
        NetError::NotCached { .. } => format!(
            "run it again without --offline, and with {} unset, to fetch it; offline, HPR Sim \
             answers only from what it fetched before",
            weather::OFFLINE_VARIABLE
        ),
        // The source was reached, so the connection isn't what to check.
        NetError::Status { refusal, .. } => match refusal.status {
            401 => "the source wants a key HPR Sim doesn't have, so no option changes that; with \
                    --offline, HPR Sim answers from what it fetched before"
                .to_owned(),
            _ if refusal.passes() => format!(
                "{}; with --offline, HPR Sim answers from what it fetched before",
                run_later(refusal)
            ),
            status => format!(
                "the source answered but refused the request (HTTP status {status}): check the \
                 options it was asked with, or run it again later"
            ),
        },
        NetError::Transport { .. } if refused_for_socks(error) => {
            "unset ALL_PROXY, HTTPS_PROXY and HTTP_PROXY where they name a SOCKS proxy, or add the \
             host to NO_PROXY, then run it again. With --offline, HPR Sim answers from what it \
             fetched before"
                .to_owned()
        }
        // A sign-in page can't show itself on an encrypted connection: its network's certificate is
        // refused first.
        NetError::Transport { reason, .. } if reason.contains(CERTIFICATE_UNTRUSTED) => {
            "the network answered in the site's place, as one does that wants you to sign in or \
             that inspects encrypted traffic: open a web page in a browser and sign in, or use \
             another connection, then run it again. With --offline, HPR Sim answers from what it \
             fetched before"
                .to_owned()
        }
        NetError::Transport { reason, .. } if reason.contains(CERTIFICATE_DATE) => {
            "set this computer's date and time, then run it again; with --offline, HPR Sim answers \
             from what it fetched before"
                .to_owned()
        }
        NetError::Transport { .. } => "check the connection and run it again; with --offline, \
             HPR Sim answers from what it fetched before"
            .to_owned(),
        NetError::Refused { reason, .. } if reason.contains(WEB_PAGE) => {
            "if this network wants you to sign in, open a web page in a browser and do so, then run \
             it again. If not, the source is out of order: run it again later"
                .to_owned()
        }
        NetError::Refused { .. } => "the source answered with something HPR Sim can't use; run \
             it again later, and if it stays refused, report it at \
             https://github.com/nrdptel/fusionspace-eridanus/issues"
            .to_owned(),
        NetError::Cache { path, .. } => format!(
            "check that {} can be written to, or set HPR_CACHE_DIR to a folder that can",
            printable(&path.parent().unwrap_or(path).to_string_lossy())
        ),
        NetError::CorruptEntry { path, .. } => format!(
            "delete {} and run it again to fetch a fresh copy",
            printable(&path.to_string_lossy())
        ),
        _ => "run it again; with --offline, HPR Sim answers from what it fetched before".to_owned(),
    }
}

/// Where a command's output goes, and in which form.
pub(crate) struct Out<'a> {
    /// Standard output: the result alone.
    pub(crate) out: &'a mut dyn Write,
    /// Whether `--json` was given.
    pub(crate) json: bool,
    /// Standard output's color, for a text result's first line and table headers ([`Text`]).
    pub(crate) paint: Paint,
    /// Standard error, for the text's `warning:`, `note:` and `help:` lines.
    pub(crate) diagnostics: Diagnostics<'a>,
    /// After how long a long run draws its progress on standard error ([`Console::progress`]);
    /// `None` when it doesn't.
    pub(crate) progress: Option<std::time::Duration>,
}

impl Out<'_> {
    /// Writes `value` as one JSON document, or `text` when `--json` wasn't given, and flushes.
    /// `text` writes the result to standard output, its first argument ([`Text`], which puts
    /// the first line and table headers in the Heading role), and its `warning:`,
    /// `note:` and `help:` lines to standard error, its second; a JSON document carries those
    /// in its own fields, so with `--json` standard error stays empty. Only a failure to write
    /// either stream is a [`Failure::Output`]; one on standard error waits until the result is
    /// written, and a closed standard error ends quietly.
    pub(crate) fn emit<T: Serialize>(
        &mut self,
        value: &T,
        text: impl FnOnce(&mut Text<'_>, &mut Diagnostics<'_>) -> io::Result<()>,
    ) -> Result<(), Failure> {
        let written = if self.json {
            write_json(self.out, value)
        } else {
            let mut result = Text::new(self.out, self.paint);
            text(&mut result, &mut self.diagnostics).and_then(|()| result.finish())
        };
        written
            .and_then(|()| self.out.flush())
            .map_err(Failure::Output)?;
        // Standard error is reported only once the result is out. A reader that closed it
        // early stopped reading the messages, not the result, so that ends quietly, as a
        // closed standard output does.
        self.diagnostics.flush();
        match self.diagnostics.failure() {
            Some(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(Failure::Output(error)),
            _ => Ok(()),
        }
    }
}

impl Out<'_> {
    /// Writes `document`, a file the command makes, such as a column mapping to edit, as it is
    /// with `--json` or without, and a newline: not stamped as [`Out::emit`]'s documents are, so
    /// that it reads back as the file it is. `text` writes the text form's `note:` and `help:`
    /// lines to standard error; with `--json` they are left out, so that standard error stays
    /// empty. Fails as [`Out::emit`] does.
    pub(crate) fn emit_file(
        &mut self,
        document: &str,
        text: impl FnOnce(&mut Diagnostics<'_>) -> io::Result<()>,
    ) -> Result<(), Failure> {
        writeln!(self.out, "{document}")
            .and_then(|()| self.out.flush())
            .map_err(Failure::Output)?;
        if !self.json {
            text(&mut self.diagnostics).map_err(Failure::Output)?;
        }
        self.diagnostics.flush();
        match self.diagnostics.failure() {
            Some(error) if error.kind() != io::ErrorKind::BrokenPipe => Err(Failure::Output(error)),
            _ => Ok(()),
        }
    }
}

/// Writes one pretty-printed JSON document, stamped with [`output::TOOL`], and a newline. The
/// text is ASCII, as the product system's `data.md` asks: any other character, such as the
/// designation's middle dot, is written as its `\u` escape ([`hpr::hpr_sim::export::ascii`]).
pub(crate) fn write_json<T: Serialize>(out: &mut dyn Write, value: &T) -> io::Result<()> {
    let stamped = output::Stamped {
        tool: output::TOOL,
        document: value,
    };
    let text = serde_json::to_string_pretty(&stamped).map_err(io::Error::from)?;
    writeln!(out, "{}", hpr::hpr_sim::export::ascii(&text))
}

/// A ghost file's JSON as `hpr analyze --ghost` writes it, stamped, for tools that make one.
pub fn ghost_json(ghost: &hpr::hpr_flightdata::ghost::Ghost) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    write_json(&mut bytes, ghost)?;
    Ok(bytes)
}

/// The bytes of the file at `path`, as the user typed it, or why not in words with what to do:
/// a file that isn't there is named with the closest name in its folder ([`closest_file`]), a
/// folder given for a file is called one, as the product system's `cli.md` asks (*Errors*).
pub(crate) fn read_file(path: &str) -> Result<Vec<u8>, Failure> {
    std::fs::read(path).map_err(|error| {
        let shown = printable(path);
        match error.kind() {
            io::ErrorKind::NotFound => {
                let file = Path::new(path);
                let folder = file
                    .parent()
                    .filter(|folder| !folder.as_os_str().is_empty())
                    .unwrap_or(Path::new("."));
                let help = match closest_file(file, folder) {
                    Some(closest) => format!(
                        "is it {}? It is the closest name in that folder",
                        printable(&closest)
                    ),
                    None if !folder.is_dir() => format!(
                        "there is no folder {} either; a path that doesn't start at the root \
                         starts from the current folder",
                        printable(&folder.to_string_lossy())
                    ),
                    None => "check the name; a path that doesn't start at the root starts from \
                             the current folder"
                        .to_owned(),
                };
                Failure::helped(format!("{shown}: there is no such file"), help)
            }
            // Asked of the path, as Windows refuses to read a folder as access denied.
            _ if Path::new(path).is_dir() => Failure::helped(
                format!("{shown} is a folder, not a file"),
                "give the path of a file inside it",
            ),
            io::ErrorKind::PermissionDenied => Failure::helped(
                format!("{shown}: {error}"),
                "check that you can read the file, or copy it somewhere you can",
            ),
            _ => Failure::helped(
                format!("{shown}: {error}"),
                "check the path, and that the file can be read",
            ),
        }
    })
}

/// The most entries of a folder [`closest_file`] reads, so a huge folder can't stall an error.
const MOST_ENTRIES_COMPARED: usize = 10_000;

/// The name in `folder` closest to `file`'s, as `folder/name` (the folder as given), when one is
/// within two edits and under half the name's length ([`edits`]), ignoring case, so a name
/// typed in another case is found too; ties go to the first in sorted order. `None` when the folder can't be read or no name is that close.
fn closest_file(file: &Path, folder: &Path) -> Option<String> {
    let wanted = file.file_name()?.to_string_lossy().to_lowercase();
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .ok()?
        .take(MOST_ENTRIES_COMPARED)
        .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
        // The name asked for is listed when it is a link to nothing; it isn't a suggestion.
        .filter(|name| Some(name.as_str()) != file.file_name().and_then(|name| name.to_str()))
        .collect();
    names.sort();
    let most = 2.min((wanted.chars().count().saturating_sub(1)) / 2);
    let (distance, name) = names
        .iter()
        .map(|name| (edits(&wanted, &name.to_lowercase()), name))
        .min_by_key(|(distance, _)| *distance)?;
    (distance <= most).then(|| match file.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            parent.join(name).to_string_lossy().into_owned()
        }
        _ => name.clone(),
    })
}

/// The edit distance between `a` and `b`: the fewest characters inserted, deleted or replaced
/// that turn one into the other (Levenshtein, 1966).
fn edits(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (above + 1)
                .min(row[j] + 1)
                .min(diagonal + usize::from(ca != *cb));
            diagonal = above;
        }
    }
    row[b.len()]
}

/// `text` with each control character, such as an escape that would reach the terminal from a
/// vendor's page or a fetched answer, shown as `?`.
pub(crate) fn printable(text: &str) -> String {
    text.chars()
        .map(|c| if c.is_control() { '?' } else { c })
        .collect()
}

/// Runs `hpr` as [`run`] does, but offline with `cache` as its cache: every fetch answers from
/// `cache` alone, whatever `--offline` says. For a caller that runs commands in-process and must
/// not reach the network, such as the documentation's examples; it holds for this call on this
/// thread only.
pub fn run_offline<I, T>(args: I, out: &mut dyn Write, err: &mut dyn Write, cache: &Path) -> Exit
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    weather::with_offline_cache(cache, || run(args, out, err))
}

/// Runs `hpr` on a command line, `args[0]` being the program's name, writing to `out` (standard
/// output) and `err` (standard error), both taken for pipes: [`run_with`] on [`Console::PIPED`].
pub fn run<I, T>(args: I, out: &mut dyn Write, err: &mut dyn Write) -> Exit
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    run_with(args, out, err, Console::PIPED)
}

/// Runs `hpr` on a command line, `args[0]` being the program's name, writing to `out` (standard
/// output) and `err` (standard error), which `console` describes; it and `--color` decide each
/// stream's color ([`console`]).
///
/// With `--json` anywhere on the line before a `--`, standard output gets exactly one JSON
/// document, success or failure, and standard error stays empty; `--help` and `--version` still
/// print text. That scan decides, not [`Cli::json`]: a command that isn't available yet takes
/// every argument after its name as its own, `--json` included. `--color` is scanned the same
/// way, so a usage error is colored as asked.
pub fn run_with<I, T>(args: I, out: &mut dyn Write, err: &mut dyn Write, console: Console) -> Exit
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    run_waiting(args, out, err, console, Box::new(io::stderr()))
}

/// [`run_with`], a fetch that waits saying so on `waits` ([`waiting`]): the process's standard
/// error, which is `err` wherever [`Console::progress`] lets a wait draw; a buffer in a test.
fn run_waiting<I, T>(
    args: I,
    out: &mut dyn Write,
    err: &mut dyn Write,
    console: Console,
    waits: Box<dyn Write>,
) -> Exit
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    // Scanned before parsing so that a usage error can be reported as JSON too. After `--`,
    // `--json` is an argument, such as a file's name.
    let options: Vec<&OsString> = args.iter().skip(1).take_while(|arg| *arg != "--").collect();
    let json = options.iter().any(|arg| *arg == "--json");
    let paints = console.paints(color_flag(&options), json);
    let parsed = command()
        .try_get_matches_from(&args)
        .and_then(|matches| Ok((Cli::from_arg_matches(&matches)?, matches)))
        .map_err(|error| error.format(&mut command()));
    let (cli, matches) = match parsed {
        Ok(parsed) => parsed,
        Err(error) => return usage(&error, json, paints, out, err),
    };
    let command = cli.command.name();
    let mut to = Out {
        out,
        json,
        paint: paints.out,
        diagnostics: Diagnostics::new(err, paints.err),
        progress: console.progress(json),
    };
    // A number typed with a thousands separator is shown as it was read before anything else,
    // as `data.md` asks; a JSON document carries the value itself.
    if !json {
        for note in typed::read_as(&self::command(), &matches) {
            let _ = to.diagnostics.line(Level::Note, &note);
        }
    }
    // A fetch that waits says so on standard error itself: `to` is borrowed by the command, and
    // the wait is installed only where standard error is the process's own terminal.
    let wait = waiting::Wait::on(console, json, waits);
    // The registry decides what refuses, so the table and the tool can't disagree.
    let outcome = waiting::with_wait(wait, || match registry::availability(command) {
        Some(Availability::Planned { milestone }) => {
            Err(Failure::NotAvailable { command, milestone })
        }
        Some(Availability::Available { .. }) => match cli.command {
            Command::Motors(motors) => motors::run(&motors, &mut to),
            Command::Sim(args) => sim::run(&args, &mut to),
            Command::Mc(args) => mc::run(&args, &mut to),
            Command::Convert(args) => convert::run(&args, &mut to),
            Command::Analyze(args) => analyze::run(&args, &mut to),
            Command::Compare(args) => compare::run(&args, &mut to),
            Command::Fit(args) => fit::run(&args, &mut to),
            Command::Weather(weather) => weather::run(&weather, &mut to),
            Command::Completions(args) => completions(args.shell, &mut to),
            Command::Optimize(_) | Command::Diagnose(_) => Err(Failure::helped(
                format!(
                    "hpr {command} is marked available in the command registry, but this \
                         build has no code for it"
                ),
                BUG_HELP,
            )),
        },
        None => Err(Failure::helped(
            format!("hpr {command} has no entry in the command registry"),
            BUG_HELP,
        )),
    });
    match outcome {
        Ok(()) => Exit::Success,
        Err(failure) => report(failure, command, json, paints.err, out, err),
    }
}

/// The last `--color` on the command line, as `--color WHEN` or `--color=WHEN`; auto when there
/// is none or clap will refuse its value.
fn color_flag(options: &[&OsString]) -> ColorWhen {
    use clap::ValueEnum;
    let mut flag = ColorWhen::Auto;
    let mut pairs = options.iter().map(|arg| arg.to_str()).peekable();
    while let Some(arg) = pairs.next() {
        let value = match arg {
            Some("--color") => pairs.peek().copied().flatten(),
            Some(other) => other.strip_prefix("--color="),
            None => None,
        };
        if let Some(value) = value {
            flag = ColorWhen::from_str(value, false).unwrap_or(ColorWhen::Auto);
        }
    }
    flag
}

/// Reports a failure on standard error, or as an [`ErrorDocument`] with `--json`.
fn report(
    failure: Failure,
    command: &'static str,
    json: bool,
    paint: Paint,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let (document, exit) = match failure {
        Failure::Printed { .. } if json => return Exit::Failure,
        Failure::Helped { message, mut help } | Failure::Printed { message, mut help } => {
            debug_assert!(
                help.iter().any(|line| !line.trim().is_empty()),
                "a refusal says what to do: {message}"
            );
            // A refusal built with nothing to say is a fault here, so a release build says that
            // rather than end at the `error:` line.
            help.retain(|line| !line.trim().is_empty());
            if help.is_empty() {
                help.push(BUG_HELP.to_owned());
            }
            (
                ErrorDocument::new(ErrorKind::Input, message, Some(command), None).with_help(help),
                Exit::Failure,
            )
        }
        Failure::NotAvailable { command, milestone } => {
            let message = format!(
                "hpr {command} is not available yet: it arrives with milestone {milestone}"
            );
            let help = format!(
                "follow {milestone} on the roadmap: \
                 https://hpr.fusionspace.co/decisions-and-roadmap.html#{}",
                registry::anchor(milestone)
            );
            (
                ErrorDocument::new(
                    ErrorKind::NotAvailable,
                    message,
                    Some(command),
                    Some(milestone),
                )
                .with_help(vec![help]),
                Exit::NotAvailable,
            )
        }
        // A closed pipe (`hpr motors list | head -1`): the reader stopped reading, which is its
        // choice, not a failure, and whether it happens depends on the pipe's buffer. Anything
        // else goes to standard error, as JSON can't be written to the stream that just failed.
        Failure::Output(error) => {
            if error.kind() == io::ErrorKind::BrokenPipe {
                return Exit::Success;
            }
            let _ = paint
                .line(
                    err,
                    Level::Error,
                    &format!("couldn't write the output: {error}"),
                )
                .and_then(|()| {
                    paint.line(
                        err,
                        Level::Help,
                        "check that where the output goes, such as a file after `>`, can be \
                         written to and its disk has room",
                    )
                });
            return Exit::Failure;
        }
    };
    // Nowhere is left to report a failure to write the report; the exit status still says it.
    let _ = if json {
        write_json(out, &document)
    } else {
        paint
            .line(err, Level::Error, &document.error.message)
            .and_then(|()| {
                document
                    .error
                    .help
                    .iter()
                    .try_for_each(|help| paint.line(err, Level::Help, help))
            })
    };
    exit
}

/// Reports clap's usage error, help or version text.
fn usage(
    error: &clap::Error,
    json: bool,
    paints: Paints,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let rendered = |paint: Paint| {
        let text = error.render();
        let text = if paint.on {
            text.ansi().to_string()
        } else {
            text.to_string()
        };
        clap_hints(&text, paint)
    };
    // Help and version requests are not errors: clap sends them to standard output with status 0.
    if !error.use_stderr() {
        let _ = write!(out, "{}", rendered(paints.out));
        return Exit::Success;
    }
    // As in `report`: the exit status is all that is left if this fails.
    let _ = if json {
        let text = clap_hints(&error.render().to_string(), Paint::default());
        let (message, help): (Vec<&str>, Vec<&str>) = text
            .lines()
            .partition(|line| !line.starts_with(HELP_PREFIX));
        let help = help
            .iter()
            .map(|line| line.trim_start_matches(HELP_PREFIX).to_owned())
            .collect();
        let mut message = message;
        message.dedup_by(|line, before| line.is_empty() && before.is_empty());
        let message = message.join("\n");
        let document =
            ErrorDocument::new(ErrorKind::Usage, message.trim(), None, None).with_help(help);
        write_json(out, &document)
    } else {
        write!(err, "{}", rendered(paints.err))
    };
    Exit::Usage
}

/// The hints the libraries end some of their messages with, after `"; "`: each is split off and
/// written as a `help:` line, as `product/cli.md` asks (ADR-174).
fn library_hints() -> impl Iterator<Item = &'static str> {
    [
        hpr::hpr_motor::motor::UNITS_HINT,
        hpr::hpr_atmos::error::INCOMPLETE_COLUMN_HINT,
    ]
    .into_iter()
}

/// A refusal's message with a library's hint at its end split off, or as it is.
pub(crate) fn library_hint(message: String) -> (String, Vec<String>) {
    for hint in library_hints() {
        if let Some(fact) = message.strip_suffix(&format!("; {hint}")) {
            return (fact.to_owned(), vec![hint.to_owned()]);
        }
    }
    (message, Vec::new())
}

/// How a `help:` line starts on a stream without color.
const HELP_PREFIX: &str = "help: ";

/// Clap's usage error with each of its hints as a `help:` line, as `product/cli.md` asks: its
/// indented `tip:` lines, its indented `[possible values: …]` and its closing "For more
/// information, try '--help'.", in `paint`.
///
/// Clap writes them in its own words and styles, which this matches as text: a test holds them
/// to what a usage error prints, so a clap release that words them otherwise fails it.
fn clap_hints(text: &str, paint: Paint) -> String {
    let help = paint.styled(fs_style::HELP, "help:");
    let tip = format!("  {}", paint.styled(fs_style::OK, "tip:"));
    let text = text.replace(&tip, &help).replace(
        "For more information, try ",
        &format!("{help} for more information, try "),
    );
    let mut lines: Vec<String> = text
        .split('\n')
        .map(|line| {
            match line
                .strip_prefix("  [possible values: ")
                .and_then(|values| values.strip_suffix(']'))
            {
                Some(values) => format!("{help} it takes one of {values}"),
                None => line.to_owned(),
            }
        })
        .collect();
    lines.dedup_by(|line, before| line.is_empty() && before.is_empty());
    lines.join("\n")
}

/// `hpr completions <shell>`.
fn completions(shell: Shell, to: &mut Out<'_>) -> Result<(), Failure> {
    let mut script = Vec::new();
    clap_complete::generate(shell, &mut command(), "hpr", &mut script);
    let script = String::from_utf8(script).map_err(|error| {
        Failure::helped(
            format!("the completion script isn't UTF-8: {error}"),
            BUG_HELP,
        )
    })?;
    let document = Completions {
        shell: shell.to_string(),
        script,
    };
    // A script, not a result: its first line is the shell's (`#compdef hpr`), so never styled.
    to.emit(&document, |out, _| {
        out.raw().write_all(document.script.as_bytes())
    })
}

/// Every JSON Schema `cargo xtask cli` writes to `schema/cli/`, by file name: each `--json`
/// output's ([`output_schemas`]) and each file a command reads ([`input_schemas`]).
pub fn schemas() -> Vec<(&'static str, String)> {
    let mut schemas = output::schemas();
    schemas.extend(output::input_schemas());
    schemas.sort_by_key(|(name, _)| *name);
    schemas
}

/// The JSON Schema of each `--json` output, by file name: each names the tool.
pub fn output_schemas() -> Vec<(&'static str, String)> {
    output::schemas()
}

/// The JSON Schema of each file a command reads, `hpr analyze`'s column mapping and record layout,
/// by file name: a person writes the file, so it names no tool and refuses a key it doesn't list.
pub fn input_schemas() -> Vec<(&'static str, String)> {
    output::input_schemas()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_line_is_the_tools_version_and_designation() {
        assert_eq!(
            super::VERSION,
            format!(
                "{} · {}",
                hpr::hpr_core::tool::VERSION,
                hpr::hpr_core::tool::DESIGNATION
            )
        );
    }

    /// ADR-199 §3: `hpr --version`, and every command's, prints the stamp, which opens with
    /// FusionSpace HPR, and `--help` opens with it too; the command is still `hpr`.
    #[test]
    fn version_and_help_open_with_fusionspace_hpr() {
        let line = format!("{}\n", hpr::hpr_core::tool::stamp());
        assert!(line.starts_with("FusionSpace HPR "), "{line}");
        for args in [
            &["hpr", "--version"][..],
            &["hpr", "-V"],
            &["hpr", "sim", "--version"],
            &["hpr", "motors", "list", "--version"],
            &["hpr", "weather", "--version"],
        ] {
            let error = command().try_get_matches_from(args).unwrap_err();
            assert_eq!(
                error.kind(),
                clap::error::ErrorKind::DisplayVersion,
                "{args:?}"
            );
            assert_eq!(error.to_string(), line, "{args:?}");
        }
        for help in [
            command().render_help().to_string(),
            command().render_long_help().to_string(),
        ] {
            assert!(help.starts_with("FusionSpace HPR · Sim "), "{help}");
            assert!(help.contains("Usage: hpr "), "{help}");
        }
    }

    /// A writer whose reader has gone, as `hpr motors list | head -1` leaves standard output.
    struct ClosedPipe;

    impl Write for ClosedPipe {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// A standard error that refuses every write with `kind`.
    struct Refusing(io::ErrorKind);

    impl Write for Refusing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(self.0.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_failing_standard_error_never_cuts_the_result_short() {
        let design = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../validation/fixtures/ork/guides/level-1.ork"
        );
        let args = ["hpr", "sim", design];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run(args, &mut out, &mut err), Exit::Success);
        assert!(
            String::from_utf8_lossy(&err).contains("warning:"),
            "the flight should print warnings for this test to mean anything"
        );
        for (kind, exit) in [
            (io::ErrorKind::BrokenPipe, Exit::Success),
            (io::ErrorKind::Other, Exit::Failure),
        ] {
            let mut cut = Vec::new();
            assert_eq!(run(args, &mut cut, &mut Refusing(kind)), exit, "{kind:?}");
            assert_eq!(
                String::from_utf8_lossy(&cut),
                String::from_utf8_lossy(&out),
                "{kind:?}: the result must be written whole"
            );
        }
    }

    /// Standard output that fails for any reason but a closed pipe is refused on standard error,
    /// with what to do about it.
    #[test]
    fn a_failing_standard_output_says_what_to_do() {
        let mut err = Vec::new();
        let exit = run(
            ["hpr", "motors", "list"],
            &mut Refusing(io::ErrorKind::StorageFull),
            &mut err,
        );
        assert_eq!(exit, Exit::Failure);
        let text = String::from_utf8(err).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert!(
            lines[0].starts_with("error: couldn't write the output"),
            "{text}"
        );
        assert!(
            lines[1].starts_with("help: check that where the output goes"),
            "{text}"
        );
    }

    /// A command run on a terminal, through `run_with`'s own path, draws its fetch's wait and
    /// takes it off again; with `--json` or on a pipe it draws nothing. The fetch is stalled in
    /// place of the network ([`waiting::with_stall`]), online over an empty cache.
    #[test]
    fn a_command_that_fetches_says_what_it_waits_for() {
        let terminal = Console {
            stderr_terminal: true,
            ..Console::PIPED
        };
        for (console, json, drawn) in [
            (terminal, false, true),
            (terminal, true, false),
            (Console::PIPED, false, false),
        ] {
            let cache = tempfile::tempdir().unwrap();
            let waits = waiting::tests::Shared::default();
            let mut args = vec!["hpr", "motors", "fetch", "H128W"];
            if json {
                args.push("--json");
            }
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let exit = weather::with_online_cache(cache.path(), || {
                waiting::with_stall(std::time::Duration::from_millis(400), || {
                    run_waiting(args, &mut out, &mut err, console, Box::new(waits.clone()))
                })
            });
            assert_eq!(
                exit,
                Exit::Failure,
                "the stalled fetch fails: {} {}",
                String::from_utf8_lossy(&out),
                String::from_utf8_lossy(&err)
            );
            let text = waits.text();
            if drawn {
                assert!(
                    text.starts_with("\rwaiting for www.thrustcurve.org, 0 s"),
                    "{text:?}"
                );
                let last = text.rsplit('\r').nth(1).unwrap();
                assert!(last.trim().is_empty(), "the line is cleared: {text:?}");
            } else {
                assert_eq!(text, "", "{console:?}, json {json}");
            }
        }
    }

    /// A source that answers with an error status was reached, so its refusal isn't sent to
    /// check the connection; one that wasn't reached is.
    #[test]
    fn a_refused_request_is_not_called_a_connection_problem() {
        use hpr::hpr_net::{NetError, ServerRefusal};
        let transport = |reason: &str| NetError::Transport {
            url: "https://example.com/".to_owned(),
            reason: reason.to_owned(),
        };
        let status = |status: u16, retry_after_s: Option<u64>| {
            fetch_help(&NetError::Status {
                url: "https://example.com/".to_owned(),
                refusal: ServerRefusal::new(status, retry_after_s),
            })
        };
        let dropped = transport("io: Connection refused");
        for code in [400, 403, 404, 410] {
            assert!(
                status(code, None).starts_with(&format!(
                    "the source answered but refused the request (HTTP status {code}): check the \
                     options"
                )),
                "{}",
                status(code, None)
            );
        }
        // Too many requests, a fault on the source's side or a missing key: no option helps.
        for (help, starts) in [
            (status(429, None), "run it again later; "),
            (
                status(429, Some(120)),
                "run it again once that wait is over; ",
            ),
            (status(503, None), "run it again later; "),
            (status(401, None), "the source wants a key"),
        ] {
            assert!(help.starts_with(starts), "{help}");
            assert!(
                !help.contains("connection") && !help.contains("check"),
                "{help}"
            );
        }
        assert!(fetch_help(&dropped).starts_with("check the connection"));
        // A SOCKS proxy refused before the request left: the help is about the proxy.
        let socks = transport(&format!(
            "the environment's proxy (Socks5) {}",
            hpr::hpr_net::SOCKS_REFUSED
        ));
        assert!(refused_for_socks(&socks) && !refused_for_socks(&dropped));
        assert!(fetch_help(&socks).starts_with("unset ALL_PROXY, HTTPS_PROXY and HTTP_PROXY"));
    }

    /// A closed pipe ends the run with status 0 and says nothing: the reader chose to stop.
    #[test]
    fn a_closed_pipe_ends_quietly() {
        for json in [false, true] {
            let mut args = vec!["hpr", "motors", "list"];
            if json {
                args.push("--json");
            }
            let mut err = Vec::new();
            assert_eq!(run(args, &mut ClosedPipe, &mut err), Exit::Success);
            assert!(err.is_empty(), "{}", String::from_utf8_lossy(&err));
        }
    }

    /// Each library's hint at the end of a refusal is split off as its `help:` line, and a
    /// message without one, or with a hint's words elsewhere, stays whole.
    #[test]
    fn a_librarys_hint_is_split_off() {
        for hint in library_hints() {
            let (message, help) = library_hint(format!("x.eng: it can't be; {hint}"));
            assert_eq!(
                (message.as_str(), help),
                ("x.eng: it can't be", vec![hint.to_owned()])
            );
            let whole = format!("{hint}; and then something else");
            assert_eq!(library_hint(whole.clone()), (whole, Vec::new()));
        }
        assert_eq!(library_hints().count(), 2);
    }

    /// The exit codes the guide's table lists.
    #[test]
    fn exit_codes_are_the_documented_ones() {
        let codes = [
            Exit::Success,
            Exit::Failure,
            Exit::Usage,
            Exit::NotAvailable,
        ]
        .map(Exit::code);
        assert_eq!(codes, [0, 1, 2, 3]);
    }
}
