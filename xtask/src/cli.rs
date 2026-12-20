//! `cargo xtask cli`: writes what is generated from the `hpr` command's own code, so the README and
//! the guide can't claim a command, a format or an output the tool doesn't have (Loft lesson P10):
//!
//! - `schema/cli/*.schema.json`: the JSON Schema of each `--json` output (`hpr_cli::schemas`);
//! - the command table in `README.md` and `docs/cli.md`, from the registered commands
//!   (`hpr_cli::registry::command_table`);
//! - `docs/images/sim-plot.svg`, the guide's `hpr sim --plot` figure ([`FIGURE`]), drawn by the
//!   command run in-process and held to the figure check (`crate::figures`): nothing it draws
//!   leaves its frame or a clip, and no text overlaps other text. The flights of [`PLOTS`] and
//!   `hpr compare --plot`'s figure ([`COMPARISON`]) are drawn and checked too, not committed, so
//!   a plot that only some flights clip fails here. Each plot's words are held to the writing
//!   rules as well (`crate::said`);
//! - the terminal figures of [`SHOTS`], each drawn from the same run as an example on its page
//!   (`terminal`), so the picture and the text agree, and held to the figure check;
//! - each example in `README.md`, `docs/cli.md` and the how-to guides ([`GUIDES`]): the command
//!   run in-process, with what it printed on both streams in the order it wrote them, as a
//!   terminal shows them ([`Terminal`]). An argument with a `/` in it is a file of the
//!   repository, given from its root, as a reader who runs the example from a copy of it types it.
//!   One without a `/` that ends in a file extension of letters, such as `F15.eng`, is a file the
//!   command writes: it goes to a scratch folder, so running the page never writes into the
//!   repository, and the page shows that folder's path, which changes from run to run, as
//!   `<the scratch folder>`. Each example's output is held to the writing rules as it runs
//!   (`crate::said`).
//!
//! `--check` (and the test below, which the gate runs) fails when a committed copy differs. A guide
//! that runs the least-squares fit ([`FITTED_GUIDES`]) is held exactly on the platform that writes
//! it and by its words on the others ([`words`]).

use std::cell::RefCell;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use hpr_cli::registry::{Links, command_table};

mod terminal;

use terminal::Shot;

/// The usage line in `cargo xtask help`.
pub const USAGE: &str = "  \
cli [--check]            Write the `hpr` command's generated outputs: its JSON Schemas in
                           schema/cli/, the command tables in README.md and docs/cli.md,
                           the example outputs of README.md, docs/cli.md and the how-to
                           guides, and the --plot figure. --check fails if one is stale.";

/// Where the schemas go.
const SCHEMAS: &str = "schema/cli";
/// The guide's page.
const PAGE: &str = "docs/cli.md";
/// The how-to guides, whose examples are run as the guide's are.
const GUIDES: [&str; 10] = [
    "docs/fly-your-ork.md",
    "docs/physics/motor.md",
    "docs/pick-a-motor.md",
    "docs/stability-for-certification.md",
    "docs/trusting-a-simulation.md",
    "docs/simulator-tour.md",
    "docs/your-own-logger.md",
    "docs/comparing-a-flight.md",
    "docs/fitting-a-flight.md",
    "docs/analyzer-tour.md",
];
/// The guides whose examples run the least-squares fit. Its last digits differ from one platform
/// to another: of one run, Windows printed a burn time scale of 1.036 where macOS printed 1.037.
/// The platforms' math libraries are the likely cause, which hasn't been isolated. Their committed
/// outputs are held exactly on the platform that writes them ([`WRITING_PLATFORM`]) and by their
/// words on the others ([`words`]), as the fit's own reports are
/// (`cargo xtask fit --other-platform`).
const FITTED_GUIDES: [&str; 1] = ["docs/fitting-a-flight.md"];

/// Whether this build is the one the committed outputs are written on: macOS on Apple silicon,
/// which CI's macOS runners are too.
const WRITING_PLATFORM: bool = cfg!(all(target_os = "macos", target_arch = "aarch64"));

/// `text` without what a fit's last digits can move: each number is a `#`, with the minus sign
/// before it if a space or a bracket comes before that; each run of spaces is one space, since a
/// column is as wide as its widest number; and each `warning:` line is left out, since a known
/// issue's warning turns on at a Mach number and a fitted flight can sit on one. So a number's
/// sign is held on the writing platform only.
fn words(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines().filter(|line| !line.starts_with("warning: ")) {
        let chars: Vec<char> = line.chars().collect();
        let digit = |at: usize| chars.get(at).is_some_and(char::is_ascii_digit);
        let mut at = 0;
        while at < chars.len() {
            let c = chars[at];
            at += 1;
            if c.is_ascii_digit() {
                // The rest of the number: its digits, and a point or comma between two of them.
                while digit(at) || (matches!(chars.get(at), Some('.' | ',')) && digit(at + 1)) {
                    at += 1;
                }
                // The sign before it, after a space or a bracket: a value that rounds to zero
                // can lose its own. A hyphen inside a name stays.
                if [" -", "(-", " −", "(−"]
                    .iter()
                    .any(|sign| out.ends_with(sign))
                {
                    out.pop();
                }
                out.push('#');
            } else if c != ' ' || !out.ends_with(' ') {
                out.push(c);
            }
        }
        out.push('\n');
    }
    out
}

/// The terminal figures (ADR-247 §3): each drawn from its page's example of the same command, with
/// lettered callouts at the lines the page explains.
const SHOTS: [Shot; 3] = [
    Shot {
        page: "docs/simulator-tour.md",
        command: "hpr sim validation/fixtures/ork/guides/level-1.ork",
        path: "docs/images/tour-sim.svg",
        callouts: &[
            ('A', "configuration "),
            ('B', "static margin "),
            ('C', "warning: "),
            ('D', "event "),
        ],
    },
    Shot {
        page: "docs/simulator-tour.md",
        command: "hpr mc validation/fixtures/ork/guides/level-1.ork --runs 200 --seed 2026 \
                  --mass-sd 0.02 --drag-sd 0.05 --impulse-sd 0.03",
        path: "docs/images/tour-mc.svg",
        callouts: &[
            ('A', "nominal "),
            ('B', "landing ellipse "),
            ('C', "How far to trust it."),
        ],
    },
    Shot {
        page: "docs/analyzer-tour.md",
        command: "hpr analyze validation/fixtures/logs/compare/level-1-flown.csv --mapping \
                  validation/fixtures/logs/compare/level-1.mapping.json",
        path: "docs/images/analyzer-tour-analyze.svg",
        callouts: &[
            ('A', "level-1-flown.csv: read by"),
            ('B', "apogee "),
            ('C', "smoothed apogee"),
            ('D', "How far to trust it."),
            ('E', "warning: "),
        ],
    },
];
/// The guide's `--plot` figure: where it goes, and the command that draws it, its last argument
/// the file it writes.
const FIGURE: (&str, &str) = (
    "docs/images/sim-plot.svg",
    "hpr sim validation/fixtures/ork/loft-demo/demo-dual-deploy.ork --motor H54 --plot sim-plot.svg",
);
/// More `--plot` figures to draw and hold to the figure check, each a flight that draws what
/// [`FIGURE`]'s doesn't: a fall on the airframe alone, hatched "not a prediction"; a long descent
/// under one parachute, in a wind off a leaning rail, whose liftoff and rail exit share a marker.
/// Their last argument is the file each writes, to a scratch folder.
const PLOTS: [&str; 2] = [
    "hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --plot pods-none.svg",
    "hpr sim validation/fixtures/ork/guides/level-1.ork --wind 6 --inclination 84 --plot level-1.svg",
];
/// `hpr compare --plot`'s figure, the comparison guide's own example with the plot asked for:
/// drawn so its words are read as the other figures' are ([`crate::said::figure`]). Its last
/// argument is the file it writes, to a scratch folder.
const COMPARISON: &str = "hpr compare validation/fixtures/logs/compare/level-1-flown.csv \
                          validation/fixtures/ork/guides/level-1.ork --mapping \
                          validation/fixtures/logs/compare/level-1.mapping.json --plot \
                          level-1-compared.svg";
/// The start of a command table.
const TABLE: &str = "<!-- cli: commands, written by `cargo xtask cli` from the registered commands; do not edit -->";
/// The start of an example, before the command line in backticks. After them, `exits N` names
/// the exit status the example is meant to show; without it, the example must succeed.
const EXAMPLE: &str = "<!-- cli: example `";
/// What every generated block's markers start with.
const MARKER: &str = "<!-- cli:";
/// The end of a generated block.
const END: &str = "<!-- cli: end -->";

/// Runs the command.
pub fn run(args: &[String]) -> Result<(), String> {
    let check_only = match args {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => return Err(format!("unknown arguments {args:?}\n\n{USAGE}")),
    };
    let root = crate::designs::root()?;
    if check_only {
        return check(&root);
    }
    let (outputs, read) = outputs_read(&root)?;
    for (path, text) in outputs {
        let path = root.join(path);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    for extra in extra_schemas(&root)? {
        let path = root.join(extra);
        std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    println!(
        "cli: wrote the schemas, the command tables and the examples; {}",
        read_words(&read)
    );
    Ok(())
}

/// Fails unless the commands' messages and help text pass the writing rules
/// (`crate::said::check`) and every output is committed as `cargo xtask cli` writes it.
pub(crate) fn check(root: &Path) -> Result<(), String> {
    crate::said::check(root)?;
    let (outputs, read) = outputs_read(root)?;
    println!("cli: {}", read_words(&read));
    check_against(
        root,
        &outputs,
        &|path| std::fs::read_to_string(root.join(path)).ok(),
        WRITING_PLATFORM,
    )
}

/// [`check`] of `outputs`, each output's committed text as `committed` reads it, by its path from
/// the root. With `exact`, every output is held character for character; without, as on a
/// platform that doesn't write them, a guide of [`FITTED_GUIDES`] is held by its [`words`].
fn check_against(
    root: &Path,
    outputs: &[(PathBuf, String)],
    committed: &dyn Fn(&Path) -> Option<String>,
    exact: bool,
) -> Result<(), String> {
    let mut stale = Vec::new();
    for (path, text) in outputs {
        let committed = committed(path);
        let by_words = !exact && FITTED_GUIDES.iter().any(|guide| Path::new(guide) == path);
        let same = match &committed {
            Some(committed) if by_words => words(committed) == words(text),
            other => other.as_deref() == Some(text),
        };
        if !same {
            stale.push(format!(
                "{}{}",
                path.display(),
                first_difference(committed.as_deref(), text)
            ));
        }
    }
    for extra in extra_schemas(root)? {
        stale.push(format!("{} (no output type makes it)", extra.display()));
    }
    if stale.is_empty() {
        println!("cli: the schemas, command tables, examples and figures are current");
        Ok(())
    } else {
        Err(format!(
            "stale: {}; run `cargo xtask cli` and commit the result",
            stale.join(", ")
        ))
    }
}

/// Where a committed output first differs from what `cargo xtask cli` would write: its line, and
/// from 40 characters before it, 160 of each, so a failure on another platform shows which number
/// moved without a rerun there.
fn first_difference(committed: Option<&str>, expected: &str) -> String {
    let Some(committed) = committed else {
        return " (not committed)".to_owned();
    };
    let at = committed
        .char_indices()
        .zip(expected.chars())
        .find(|((_, a), b)| a != b)
        .map_or(committed.len().min(expected.len()), |((i, _), _)| i);
    let line = committed[..at].matches('\n').count() + 1;
    let window = |text: &str| -> String {
        let start = text[..at.min(text.len())]
            .char_indices()
            .rev()
            .nth(39)
            .map_or(0, |(i, _)| i);
        text[start..]
            .chars()
            .take(160)
            .collect::<String>()
            .escape_debug()
            .to_string()
    };
    format!(
        " (line {line}: committed \"{}\", now \"{}\")",
        window(committed),
        window(expected)
    )
}

/// A table whose heads were read: where it is (the page and the example's command, or the
/// plot's command), and the table.
type Read = (String, crate::said::tables::Table);

/// What one run of every example and plot gives: each generated file, by its path from the
/// root, with the text it should hold; and each table read on the way.
type Outputs = (Vec<(PathBuf, String)>, Vec<Read>);

/// How many tables `read` holds and how many columns of numbers in them, in words: what a run
/// says it read, so a reader gone blind shows in the count.
fn read_words(read: &[Read]) -> String {
    let columns: usize = read.iter().map(|(_, table)| table.number_columns()).sum();
    format!(
        "{} tables' heads read, {columns} columns of numbers",
        read.len()
    )
}

/// Every generated file, by its path from the root, with the text it should hold; and every
/// table the examples print and the plots draw, as read ([`crate::said::tables`]).
fn outputs_read(root: &Path) -> Result<Outputs, String> {
    let mut read_tables: Vec<Read> = Vec::new();
    let mut outputs: Vec<(PathBuf, String)> = hpr_cli::schemas()
        .into_iter()
        .map(|(name, text)| (Path::new(SCHEMAS).join(name), text))
        .collect();
    let read =
        |path: &str| std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"));
    let readme = read("README.md")?;
    let readme = splice_table(&readme, &command_table(Links::Readme), "README.md")?;
    // Each page's examples as they ran, by page and command: the guides' for the terminal
    // figures, and every one's tables for the count.
    let mut ran: Vec<(&str, String, String)> = Vec::new();
    let mut pages: Vec<(&str, String)> = vec![
        ("README.md", readme),
        (
            PAGE,
            splice_table(&read(PAGE)?, &command_table(Links::Guide), PAGE)?,
        ),
    ];
    for guide in GUIDES {
        pages.push((guide, read(guide)?));
    }
    for (file, text) in pages {
        let mut runs = Vec::new();
        outputs.push((
            PathBuf::from(file),
            examples_ran(&text, file, root, &mut runs)?,
        ));
        for example in runs {
            read_tables.extend(
                example
                    .tables
                    .into_iter()
                    .map(|table| (format!("{file}: `{}`", example.command), table)),
            );
            if GUIDES.contains(&file) {
                ran.push((file, example.command, example.block));
            }
        }
    }
    for shot in &SHOTS {
        outputs.push((PathBuf::from(shot.path), shot_figure(shot, &ran)?));
    }
    let mut drawn = |command: &str| -> Result<String, String> {
        let figure = figure(command, root)?;
        read_tables.extend(
            crate::said::tables::drawn(&figure)
                .into_iter()
                .map(|table| (format!("`{command}`"), table)),
        );
        Ok(figure)
    };
    outputs.push((PathBuf::from(FIGURE.0), drawn(FIGURE.1)?));
    for command in PLOTS {
        drawn(command)?;
    }
    drawn(COMPARISON)?;
    Ok((outputs, read_tables))
}

/// The file `command` writes, its last argument, as [`example`] runs it, once the figure check
/// finds nothing wrong with it.
fn figure(command: &str, root: &Path) -> Result<String, String> {
    let name = command.split_whitespace().last().unwrap_or_default();
    let mut drawn = None;
    let Ran {
        block, code: exit, ..
    } = example(command, root, &mut |scratch| {
        drawn = std::fs::read_to_string(scratch.join(name)).ok();
    });
    match drawn {
        Some(figure) if exit == 0 => held_figure(command, figure),
        _ => Err(format!("`{command}` drew no figure:\n{block}")),
    }
}

/// `figure`, which `command` drew, once neither the writing rules nor the figure check finds
/// anything wrong with it. Its own function so a test can show that a figure with a wrong word
/// is refused (#1682): every figure `hpr` draws today is clean, so no run would notice the
/// reading gone.
fn held_figure(command: &str, figure: String) -> Result<String, String> {
    // The plot's words are held to the writing rules `crate::said` reads.
    let said = crate::said::figure(&figure);
    if !said.is_empty() {
        return Err(format!(
            "`{command}` draws a figure whose words break a writing rule; change the words in \
             the plot's code:\n  {}",
            said.join("\n  ")
        ));
    }
    // Its tables' heads are held as a page's are.
    let tables = crate::said::figure_tables(&figure);
    if !tables.is_empty() {
        return Err(format!(
            "`{command}` draws a table whose head breaks the rule for a column of numbers; \
             change the head in the plot's code:\n  {}",
            tables.join("\n  ")
        ));
    }
    let mut problems = crate::figures::check(&figure);
    problems.extend(crate::figures::drawing::check(&figure));
    if problems.is_empty() {
        Ok(figure)
    } else {
        let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
        Err(format!(
            "`{command}` draws a figure the figure check refuses; change the plot's layout so it \
             fits, never the crop, and draw in the tokens:\n  {}",
            problems.join("\n  ")
        ))
    }
}

/// The terminal figure `shot` names, drawn from its page's run of its command in `ran` (each
/// guide's examples: its page, the command and the block), once the figure check finds nothing
/// wrong with it; an error if the page runs no example of the command.
fn shot_figure(shot: &Shot, ran: &[(&str, String, String)]) -> Result<String, String> {
    let command = shot
        .command
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let (.., block) = ran
        .iter()
        .find(|(page, run, _)| *page == shot.page && *run == command)
        .ok_or_else(|| {
            format!(
                "{}: the terminal figure {} draws `{command}`, which no example on the page runs",
                shot.page, shot.path
            )
        })?;
    let figure =
        terminal::draw(block, shot.callouts).map_err(|error| format!("{}: {error}", shot.path))?;
    let mut problems = crate::figures::check(&figure);
    problems.extend(crate::figures::drawing::check(&figure));
    if problems.is_empty() {
        Ok(figure)
    } else {
        let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
        Err(format!(
            "{} draws a figure the figure check refuses; change its layout so it fits, never the \
             crop:\n  {}",
            shot.path,
            problems.join("\n  ")
        ))
    }
}

/// Schema files (`*.schema.json`) no output type makes any more. Other files there are left be.
fn extra_schemas(root: &Path) -> Result<Vec<PathBuf>, String> {
    let dir = root.join(SCHEMAS);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let names: Vec<&str> = hpr_cli::schemas().iter().map(|(name, _)| *name).collect();
    let mut extra = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".schema.json") && !names.contains(&name.as_str()) {
            extra.push(Path::new(SCHEMAS).join(name));
        }
    }
    extra.sort();
    Ok(extra)
}

/// `text` with its one command table replaced by `table`.
fn splice_table(text: &str, table: &str, file: &str) -> Result<String, String> {
    let start = text
        .find(TABLE)
        .ok_or_else(|| format!("{file} has no command table (`{TABLE}`)"))?;
    if text[start + TABLE.len()..].contains(TABLE) {
        return Err(format!("{file} has two command tables"));
    }
    let body = start + TABLE.len();
    let end = block_end(text, body, file, "the command table")?;
    Ok(format!("{}\n\n{table}\n{}", &text[..body], &text[end..]))
}

/// Where the block whose body starts at `body` ends: its `END`, with no other marker before it,
/// so that a lost `END` can't make a block swallow the page up to the next block's.
fn block_end(text: &str, body: usize, file: &str, what: &str) -> Result<usize, String> {
    let end = text[body..]
        .find(END)
        .map(|at| body + at)
        .ok_or_else(|| format!("{file}: {what} has no `{END}`"))?;
    if text[body..end].contains(MARKER) {
        return Err(format!(
            "{file}: {what} holds another `{MARKER}` marker before its `{END}`: an end is missing"
        ));
    }
    Ok(end)
}

/// `page` with each example's output replaced by what the command prints now; the repository's
/// root is at `root`.
#[cfg(test)]
fn examples(page: &str, file: &str, root: &Path) -> Result<String, String> {
    examples_ran(page, file, root, &mut Vec::new())
}

/// `page` with each example's output replaced by what the command prints now, each run's command
/// and block pushed onto `ran` as well; the repository's root is at `root`.
fn examples_ran(
    page: &str,
    file: &str,
    root: &Path,
    ran: &mut Vec<Example>,
) -> Result<String, String> {
    examples_run(page, file, root, ran, &mut |command| {
        example(command, root, &mut |_| {})
    })
}

/// [`examples_ran`], each command run by `run`, which gives its block and its exit status as
/// [`example`] does. Its own function so a test can run a command that prints a wrong word and
/// show the page refused (#1682): every example's output today is clean, so no run would notice
/// the reading gone.
fn examples_run(
    page: &str,
    file: &str,
    root: &Path,
    ran: &mut Vec<Example>,
    run: &mut dyn FnMut(&str) -> Ran,
) -> Result<String, String> {
    let mut result = String::new();
    let mut rest = page;
    while let Some(start) = rest.find(EXAMPLE) {
        let line_end = rest[start..]
            .find('\n')
            .map(|at| start + at)
            .ok_or_else(|| format!("{file}: an example's opening line doesn't end"))?;
        let opening = &rest[start..line_end];
        let (command, after) = opening[EXAMPLE.len()..]
            .split_once('`')
            .filter(|(command, _)| command.starts_with("hpr "))
            .ok_or_else(|| format!("{file}: `{opening}` names no `hpr` command"))?;
        // Split on spaces, run in-process: quotes would be passed on as part of an argument, and a
        // backslash is a path only on Windows.
        if command.contains(['"', '\'', '\\']) {
            return Err(format!(
                "{file}: the example `{command}` has a quote or a backslash, which examples can't \
                 take"
            ));
        }
        // A path is a file of the repository, from its root: the xtask runs from the root, or
        // from `xtask/` under the tests, so it is given to the command whole.
        for path in command.split_whitespace().filter(|arg| arg.contains('/')) {
            if !tracked(root, path) {
                return Err(format!(
                    "{file}: the example `{command}` names `{path}`, which isn't a file of the \
                     repository given from its root (an argument with a `/` is a path)"
                ));
            }
        }
        let expected = match after.split_once("exits ") {
            Some((_, code)) => code
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .and_then(|code| code.parse::<u8>().ok())
                .ok_or_else(|| format!("{file}: `{opening}` says `exits` without a status"))?,
            None => 0,
        };
        let end = block_end(rest, line_end, file, &format!("the example `{command}`"))?;
        let Ran { block, code, heads } = run(command);
        // The command was given the root's whole path; the page must not show it.
        if block.contains(&*root.to_string_lossy()) {
            return Err(format!(
                "{file}: the example `{command}` prints the repository's own path, which differs \
                 from machine to machine"
            ));
        }
        if code != expected {
            return Err(format!(
                "{file}: the example `{command}` exits {code}, not {expected}: fix the command, or \
                 say `exits {code}` after it if that is what it is meant to show"
            ));
        }
        // What the command says is held to the writing rules `crate::said` reads.
        let said = crate::said::output(&block);
        if !said.is_empty() {
            return Err(format!(
                "{file}: the example `{command}` prints words that break a writing rule; change \
                 the message in the command's code:\n  {}",
                said.join("\n  ")
            ));
        }
        // Each table it prints has a label and a unit over every column of numbers.
        let tables = crate::said::output_tables(&block, &heads);
        if !tables.is_empty() {
            return Err(format!(
                "{file}: the example `{command}` prints a table whose head breaks the rule for a \
                 column of numbers; change the head in the command's code:\n  {}",
                tables.join("\n  ")
            ));
        }
        result.push_str(&rest[..=line_end]);
        result.push('\n');
        result.push_str(&block);
        result.push('\n');
        ran.push(Example {
            command: command.to_owned(),
            tables: crate::said::tables::printed(&block, &heads),
            block,
        });
        rest = &rest[end..];
    }
    result.push_str(rest);
    Ok(result)
}

/// Whether `path`, given from the repository's root, is a file git tracks there: never a
/// gitignored one, such as the private designs under `refs/`, and nothing outside the root.
fn tracked(root: &Path, path: &str) -> bool {
    let relative = Path::new(path)
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    relative
        && root.join(path).is_file()
        && std::process::Command::new("git")
            .args(["ls-files", "--error-unmatch", "--", path])
            .current_dir(root)
            .output()
            .is_ok_and(|output| output.status.success())
}

/// Whether an argument without a `/` names a file the command writes: it ends in an extension of
/// letters, as `F15.eng` does and `0.01` doesn't.
fn written(arg: &str) -> bool {
    !arg.contains('/')
        && !arg.starts_with('-')
        && Path::new(arg)
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.chars().all(|c| c.is_ascii_alphabetic()))
}

/// Standard output and standard error written into one buffer, in the order `hpr` writes them, as
/// a terminal shows a run: a result's `warning:`, `note:` and `help:` lines go to standard error,
/// between the result's own lines on standard output, and a page's example shows them where the
/// reader will see them. Each clone writes to the same buffer.
#[derive(Clone, Default)]
struct Terminal(Rc<RefCell<Vec<u8>>>);

impl Write for Terminal {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.borrow_mut().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A fenced block with the command line and what it printed, and its exit status if not 0; and
/// that status. The command's paths are read from `root`; the files it writes go to a scratch
/// folder of this call's own, shown to `read` and then removed, whose path the block must not
/// show.
fn example(command: &str, root: &Path, read: &mut dyn FnMut(&Path)) -> Ran {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let terminal = Terminal::default();
    let (mut out, mut err) = (terminal.clone(), terminal.clone());
    let scratch = std::env::temp_dir().join(format!(
        "hpr-cli-examples-{}-{}",
        std::process::id(),
        CALLS.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::create_dir_all(&scratch);
    let args = command.split_whitespace().map(|arg| {
        if arg.contains('/') {
            root.join(arg).into_os_string()
        } else if written(arg) {
            scratch.join(arg).into_os_string()
        } else {
            arg.into()
        }
    });
    // With color on, so a table's header row shows in the Heading role and its heads can be
    // read (`crate::said::tables`); the page gets the text without the styles.
    let args = args.chain(["--color", "always"].map(Into::into));
    // Offline, over an empty cache: a page's example never reaches the network, so it prints
    // the same on every run.
    let exit = hpr_cli::run_offline(args, &mut out, &mut err, &scratch.join("cache"));
    read(&scratch);
    let _ = std::fs::remove_dir_all(&scratch);
    // A written file's path differs from run to run and by platform: the page shows it in the
    // scratch folder, with `/`, as text and as JSON writes it (with `\\` escaped on Windows).
    let folder = format!("{}{}", scratch.to_string_lossy(), std::path::MAIN_SEPARATOR);
    let (mut printed, heads) =
        crate::said::tables::styled(&String::from_utf8_lossy(&terminal.0.borrow()));
    for spelled in [folder.clone(), folder.replace('\\', "\\\\")] {
        printed = printed.replace(&spelled, "<the scratch folder>/");
    }
    let mut body = format!("$ {command}\n");
    body.push_str(&printed);
    if exit.code() != 0 {
        body.push_str(&format!("$ echo $?\n{}\n", exit.code()));
    }
    Ran {
        block: fenced(&body),
        code: exit.code(),
        // The block opens with its fence and the command as typed, two lines.
        heads: heads.into_iter().map(|line| line + 2).collect(),
    }
}

/// An example a page ran: its command, its fenced block, and the tables in it as read
/// ([`crate::said::tables::printed`]).
struct Example {
    command: String,
    block: String,
    tables: Vec<crate::said::tables::Table>,
}

/// An example as run: its fenced block for the page, its exit status, and which of the block's
/// lines are a table's head (from 0; [`crate::said::tables::styled`]).
struct Ran {
    block: String,
    code: u8,
    heads: Vec<usize>,
}

impl Ran {
    /// A run with no table: a block and its exit status.
    #[cfg(test)]
    fn plain(block: &str, code: u8) -> Self {
        Self {
            block: block.to_owned(),
            code,
            heads: Vec::new(),
        }
    }
}

/// The widest line of an example that a page's code block shows whole in a 1280 px window, in
/// characters: on `cli.html` the box measures 692 px there with 10 px of padding a side, and a
/// character 8.654 px, so 672 px hold 77.6 of them. A wider line would run off the box's edge, so
/// its block wraps instead. It counts characters, not cells, so a wide glyph counts short.
const EXAMPLE_FITS_CHARS: usize = 77;

/// An example's text as a page's fenced block: one with a line too wide for the box is a `text,wrap`
/// fence, as the writing guide asks of a long line of data, so no reading runs out of sight.
fn fenced(body: &str) -> String {
    let wide = body
        .lines()
        .any(|line| line.chars().count() > EXAMPLE_FITS_CHARS);
    let fence = if wide { "text,wrap" } else { "text" };
    format!("```{fence}\n{body}```\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_too_wide_for_the_box_wraps_its_block() {
        let fits = "x".repeat(EXAMPLE_FITS_CHARS);
        assert_eq!(
            fenced(&format!("{fits}\n")),
            format!("```text\n{fits}\n```\n")
        );
        let wide = format!("{fits}x\n");
        assert_eq!(fenced(&wide), format!("```text,wrap\n{wide}```\n"));
    }

    #[test]
    fn a_written_file_is_a_name_with_a_letter_extension() {
        assert!(written("F15.eng"));
        assert!(written("flight.csv"));
        assert!(!written("0.01"));
        assert!(!written("H170M"));
        assert!(!written("--json"));
        assert!(!written("curves/x.rse"));
    }

    #[test]
    fn a_stale_output_names_its_first_difference() {
        let found = first_difference(Some("a\nM1.0 2.0L3.0"), "a\nM1.0 2.1L3.0");
        assert_eq!(
            found,
            " (line 2: committed \"a\\nM1.0 2.0L3.0\", now \"a\\nM1.0 2.1L3.0\")"
        );
        assert_eq!(first_difference(None, "x"), " (not committed)");
        // One text a prefix of the other: the difference is where the shorter ends.
        assert_eq!(
            first_difference(Some("ab"), "abc"),
            " (line 1: committed \"ab\", now \"abc\")"
        );
        // Multi-byte characters around the difference stay whole.
        assert_eq!(
            first_difference(Some("é°1"), "é°2"),
            " (line 1: committed \"é°1\", now \"é°2\")"
        );
    }

    /// What a fit's last digits can move is taken out of a text, and nothing else is.
    #[test]
    fn words_keep_all_but_numbers_widths_and_warnings() {
        let one = "  drag scale   1.038 †   0.984 to 1.086 *  1.000 ± 0.109\n  wind  -0.1 m/s (0 ft/s)\n\
                   warning: drag: issue #67: reads high from Mach 0.8\nnote: 1,000 flights\n";
        let other = "  drag scale  0.99 †  0.9 to 12.25 *  1.000 ± 0.109\n  wind 0.1 m/s (−3 ft/s)\n\
                     note: 999 flights\n";
        assert_eq!(
            words(one),
            "\x20drag scale # † # to # * # ± #\n wind # m/s (# ft/s)\nnote: # flights\n"
        );
        assert_eq!(words(one), words(other));
        // A point, a comma or a hyphen that isn't part of a number stays.
        assert_eq!(words("H170M-10, 3.\n"), "H#M-#, #.\n");
        assert_ne!(words("leaves 50.\n"), words("leaves 50\n"));
        assert_ne!(words("1, 2\n"), words("1 2\n"));
        // A word, a mark or a line that differs still differs.
        for moved in [
            one.replace("drag scale", "drag factor"),
            one.replace(" †", ""),
            one.replace("note: 1,000 flights\n", ""),
            one.replace("warning: drag", "note: drag"),
        ] {
            assert_ne!(words(&moved), words(one), "{moved}");
        }
    }

    /// Every output and every table read, from one run of the examples and the plots that the
    /// tests below share.
    fn ran() -> &'static Outputs {
        static RAN: std::sync::OnceLock<Outputs> = std::sync::OnceLock::new();
        RAN.get_or_init(|| outputs_read(&crate::designs::root().unwrap()).unwrap())
    }

    /// M0.9g3's reading, on the real outputs: every table the examples print and the plots draw
    /// is read, and each column of numbers in them has a head with a label and a unit. The
    /// heads are pinned, so a table the readers stop finding fails here, and so does a new one
    /// until it is listed.
    #[test]
    fn every_table_hpr_prints_and_draws_is_read_and_passes() {
        let (_, read) = ran();
        for (whence, table) in read {
            assert_eq!(table.problems(), Vec::<String>::new(), "{whence}");
            assert!(!table.rows.is_empty(), "{whence}: {:?}", table.heads);
        }
        let mut heads: Vec<String> = read
            .iter()
            .map(|(_, table)| table.heads.join(" | "))
            .collect();
        heads.sort();
        heads.dedup();
        assert_eq!(
            heads,
            [
                // `hpr fit`'s parameters and `hpr mc`'s spreads, without and with a device's
                // opening: no head over the rows' labels.
                " | apogee, m AGL (ft) | landing distance, m (ft)",
                " | apogee, m AGL (ft) | landing distance, m (ft) | opening shock, m/s² (g) | \
                 opening airspeed, m/s (ft/s)",
                " | fitted, factor | 90% interval, factor | told before the log, factor",
                // `hpr mc`'s static margins: the pad's, the rail exit's and the least (#1249).
                " | on the pad, calibers | off the rail, calibers | least in flight, calibers",
                // The plots' tables: `hpr sim --plot`'s events and `hpr compare --plot`'s readings.
                "NUMBER | TIME · s | ALTITUDE · m AGL | ALTITUDE · ft AGL | EVENT",
                "READING | LOGGED | FROM | AS DESIGNED",
                // `hpr motors list` and `hpr motors search`.
                "designation | maker | class | diameter, mm (in) | impulse, N·s | average, N | \
                 burn, s | each, USD | pack, motors | vendor",
                "designation | maker | class | diameter, mm (in) | length, mm (in) | impulse, N·s \
                 | average, N | burn, s | delays, s",
                // `hpr sim`'s events, `hpr weather`'s levels and `hpr mc`'s ellipses.
                "event | time | height | speed",
                "height, m MSL (ft) | pressure, hPa | temp, °C (°F) | humidity, % | wind, m/s \
                 (mph) | from, ° T",
                "landing ellipse | semi-major | semi-minor | heading | flights inside",
            ]
        );
        // Every copy of each kind with its columns of numbers, so a column the reader stops
        // taking for one shows, in any one table.
        let numbers = |first: &str| -> Vec<usize> {
            let mut counts: Vec<usize> = read
                .iter()
                .filter(|(_, table)| table.heads.join(" | ").starts_with(first))
                .map(|(_, table)| table.number_columns())
                .collect();
            counts.sort_unstable();
            counts
        };
        // A kind's first heads, and its copies' columns of numbers in rising order.
        let kinds: [(&str, &[usize]); 10] = [
            // `hpr mc`'s spreads, without and with a device's opening, and its margins.
            (" | apogee", &[2, 2, 4, 4]),
            (" | on the pad", &[3, 3, 3, 3]),
            (" | fitted", &[2]),
            ("NUMBER", &[4, 4, 4]),
            // `hpr compare --plot`'s readings give a value with its interval in words, or say
            // it is withheld: no column is numbers alone.
            ("READING", &[0]),
            // `hpr motors search`, then `hpr motors list`.
            (
                "designation | maker | class | diameter, mm (in) | impulse",
                &[6],
            ),
            (
                "designation | maker | class | diameter, mm (in) | length",
                &[5, 5],
            ),
            // The events' speed holds a deployment's airspeed in words where a device opens.
            ("event", &[2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3]),
            ("height, m MSL", &[6]),
            ("landing ellipse", &[3, 3, 3, 3]),
        ];
        for (kind, columns) in kinds {
            assert_eq!(numbers(kind), columns, "{kind:?}");
        }
        assert_eq!(
            kinds
                .iter()
                .map(|(_, columns)| columns.len())
                .sum::<usize>(),
            read.len(),
            "a table of no kind above"
        );
        assert_eq!(
            read_words(read),
            "34 tables' heads read, 100 columns of numbers"
        );
    }

    /// A table's head is held where the table is made: an example that prints a column of
    /// numbers under a head with no unit fails its page, one whose rows stand under no head in
    /// the Heading role fails it too, and a plot that draws such a head is refused. Every
    /// committed output is clean, so no run would notice the reading gone.
    #[test]
    fn a_table_head_without_a_unit_fails_its_page_and_its_plot() {
        let root = crate::designs::root().unwrap();
        let page = format!("{EXAMPLE}hpr motors list` -->\n{END}\n");
        let printing = |head: &'static str, heads: &'static [usize]| {
            let block = fenced(&format!(
                "$ hpr motors list\n2 motors\n\n{head}\nH128W        378.7    2.60\nJ350         791.1    1.45\n"
            ));
            examples_run(&page, PAGE, &root, &mut Vec::new(), &mut |_| Ran {
                block: block.clone(),
                code: 0,
                heads: heads.to_vec(),
            })
        };
        // The head is the block's fifth line: the fence, the command, a line and a blank first.
        printing("designation  avg, N  burn, s", &[4]).unwrap();
        let error = printing("designation   avg N   burn s", &[4]).unwrap_err();
        assert!(
            error.contains("prints a table whose head breaks the rule for a column of numbers")
                && error.contains("line 5: the table's column 2 (\"avg N\") gives no unit")
                && error.contains("column 3 (\"burn s\") gives no unit"),
            "{error}"
        );
        let error = printing("designation  avg, N  burn, s", &[]).unwrap_err();
        assert!(
            error.contains("line 5: \"designation  avg, N  burn, s\" reads as a table's row")
                && error.contains("line 6: \"H128W        378.7    2.60\" reads as a table's row"),
            "{error}"
        );

        let plot = |head: &str| {
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\"><g>\
                 <text x=\"100\" y=\"20\" text-anchor=\"end\">{head}</text>\
                 <line x1=\"0\" y1=\"28\" x2=\"200\" y2=\"28\" stroke-width=\"2\"/>\
                 <text x=\"100\" y=\"46\" text-anchor=\"end\">1065.1</text>\
                 <line x1=\"0\" y1=\"54\" x2=\"200\" y2=\"54\" stroke-width=\"1\"/></g></svg>"
            )
        };
        let error = held_figure("hpr sim --plot a.svg", plot("ALTITUDE")).unwrap_err();
        assert!(
            error.contains("draws a table whose head breaks the rule for a column of numbers")
                && error.contains("column 1 (\"ALTITUDE\") gives no unit"),
            "{error}"
        );
        // With its unit the head passes, and the bare drawing reaches the figure check.
        let error = held_figure("hpr sim --plot a.svg", plot("ALTITUDE · m AGL")).unwrap_err();
        assert!(error.contains("the figure check refuses"), "{error}");
    }

    /// Every output is committed as the command writes it; and the check fails a terminal figure
    /// whose committed copy differs from what the run draws, naming it.
    #[test]
    fn the_cli_outputs_are_current() {
        let root = crate::designs::root().unwrap();
        let (outputs, _) = ran();
        let on_disk = |path: &Path| std::fs::read_to_string(root.join(path)).ok();
        check_against(&root, outputs, &on_disk, WRITING_PLATFORM).unwrap();
        // A guide that runs the fit is held by its words on another platform: a digit that moved
        // passes there and fails here, and a word that moved fails on both.
        for guide in FITTED_GUIDES {
            let guide = Path::new(guide);
            let fitted_row = "\n  impulse scale          0.";
            let digit = |path: &Path| {
                let text = on_disk(path)?;
                Some(if path == guide {
                    assert!(text.contains(fitted_row), "{}", guide.display());
                    text.replacen(fitted_row, "\n  impulse scale          1.", 1)
                } else {
                    text
                })
            };
            check_against(&root, outputs, &digit, false).unwrap();
            let error = check_against(&root, outputs, &digit, true).unwrap_err();
            assert!(
                error.contains(&format!("stale: {}", guide.display())),
                "{error}"
            );
            let word = |path: &Path| {
                let text = on_disk(path)?;
                Some(if path == guide {
                    text.replacen(fitted_row, "\n  impulse  scale         0.", 1)
                        .replacen("\n  impulse  scale", "\n  thrust scale", 1)
                } else {
                    text
                })
            };
            for exact in [false, true] {
                let error = check_against(&root, outputs, &word, exact).unwrap_err();
                assert!(
                    error.contains(&format!("stale: {}", guide.display())),
                    "{error}"
                );
            }
        }
        for shot in &SHOTS {
            let figure = Path::new(shot.path);
            assert!(
                outputs.iter().any(|(path, _)| path == figure),
                "{}",
                shot.path
            );
            // The committed figure with one line of the run moved, as an older run drew it.
            let moved = |path: &Path| {
                let text = on_disk(path)?;
                Some(if path == figure {
                    text.replacen("</text>", " </text>", 2)
                } else {
                    text
                })
            };
            let error = check_against(&root, outputs, &moved, WRITING_PLATFORM).unwrap_err();
            assert!(error.contains(&format!("stale: {}", shot.path)), "{error}");
            let missing = |path: &Path| if path == figure { None } else { on_disk(path) };
            let error = check_against(&root, outputs, &missing, WRITING_PLATFORM).unwrap_err();
            assert!(
                error.contains(&format!("{} (not committed)", shot.path)),
                "{error}"
            );
        }
    }

    /// A terminal figure is drawn from its own page's run of its command, and one whose command no
    /// example on its page runs fails rather than drawing another run.
    #[test]
    fn a_terminal_figure_draws_its_pages_run_or_fails() {
        let shot = &SHOTS[0];
        let block = "```text\n$ hpr sim x\nconfiguration 1\n\nstatic margin 1\n\nwarning: w\n\nevent t\n```\n";
        let ran = vec![(shot.page, shot.command.to_owned(), block.to_owned())];
        let figure = shot_figure(shot, &ran).unwrap();
        assert!(figure.contains(">$ hpr sim x</text>"), "{figure}");
        let elsewhere = vec![("docs/cli.md", shot.command.to_owned(), block.to_owned())];
        let error = shot_figure(shot, &elsewhere).unwrap_err();
        assert!(
            error.contains("which no example on the page runs"),
            "{error}"
        );
        let other = vec![(shot.page, "hpr sim y".to_owned(), block.to_owned())];
        let error = shot_figure(shot, &other).unwrap_err();
        assert!(
            error.contains("which no example on the page runs"),
            "{error}"
        );
    }

    /// Each page lists its figures' balloons, `- **A, …**`, as the figures draw them, in order,
    /// so the words beside a picture can't drift from its letters.
    #[test]
    fn each_page_explains_its_figures_balloons_in_order() {
        let root = crate::designs::root().unwrap();
        let mut pages: Vec<&str> = SHOTS.iter().map(|shot| shot.page).collect();
        pages.dedup();
        for page in pages {
            let text = std::fs::read_to_string(root.join(page)).unwrap();
            let listed: String = text
                .lines()
                .filter_map(|line| line.strip_prefix("- **"))
                .filter_map(|rest| {
                    let mut chars = rest.chars();
                    let letter = chars.next()?;
                    (letter.is_ascii_uppercase() && chars.next() == Some(',')).then_some(letter)
                })
                .collect();
            let drawn: String = SHOTS
                .iter()
                .filter(|shot| shot.page == page)
                .flat_map(|shot| shot.callouts.iter().map(|(letter, _)| *letter))
                .collect();
            assert_eq!(listed, drawn, "{page}");
        }
    }

    /// The extra plots draw what the guide's doesn't, as [`PLOTS`] says, and pass the figure
    /// check.
    #[test]
    fn the_extra_plots_draw_what_the_guide_figure_doesnt() {
        let root = crate::designs::root().unwrap();
        let guide = figure(FIGURE.1, &root).unwrap();
        let [fall, wind] = PLOTS.map(|command| figure(command, &root).unwrap());
        assert!(!guide.contains("url(#hatch)"));
        assert!(fall.contains("url(#hatch)") && fall.contains(">not a prediction<"));
        assert!(!guide.contains("<title>liftoff at 0.00\u{a0}s; "));
        assert!(wind.contains("<title>liftoff at 0.00\u{a0}s; "), "{wind}");
    }

    #[test]
    fn a_table_is_replaced_whole_and_only_once() {
        let text = format!("before\n{TABLE}\nold\n{END}\nafter\n");
        assert_eq!(
            splice_table(&text, "new\n", "f").unwrap(),
            format!("before\n{TABLE}\n\nnew\n\n{END}\nafter\n")
        );
        assert!(
            splice_table("none", "new\n", "f")
                .unwrap_err()
                .contains("no command table")
        );
        let twice = format!("{text}{text}");
        assert!(
            splice_table(&twice, "new\n", "f")
                .unwrap_err()
                .contains("two")
        );
        let open = format!("{TABLE}\nold");
        assert!(
            splice_table(&open, "new\n", "f")
                .unwrap_err()
                .contains("no `")
        );
    }

    #[test]
    fn a_lost_end_is_refused_not_swallowed() {
        let text = format!("{TABLE}\nold\n\n{EXAMPLE}hpr optimize x`, exits 3 -->\nold\n{END}\n");
        assert!(
            splice_table(&text, "new\n", "f")
                .unwrap_err()
                .contains("an end is missing")
        );
        let page = format!(
            "{EXAMPLE}hpr optimize x`, exits 3 -->\n\n{EXAMPLE}hpr optimize`, exits 3 -->\n{END}\n"
        );
        assert!(
            examples(&page, PAGE, &crate::designs::root().unwrap())
                .unwrap_err()
                .contains("an end is missing")
        );
    }

    #[test]
    fn an_example_exits_as_its_marker_says() {
        let unsaid = format!("{EXAMPLE}hpr optimize x` -->\n{END}\n");
        assert!(
            examples(&unsaid, PAGE, &crate::designs::root().unwrap())
                .unwrap_err()
                .contains("exits 3, not 0")
        );
        let wrong = format!("{EXAMPLE}hpr motors list`, exits 3 -->\n{END}\n");
        assert!(
            examples(&wrong, PAGE, &crate::designs::root().unwrap())
                .unwrap_err()
                .contains("exits 0, not 3")
        );
        let root = crate::designs::root().unwrap();
        for (command, why) in [
            ("hpr motors show \"J 760\"", "a quote or a backslash"),
            ("hpr motors show a\\b.eng", "a quote or a backslash"),
            (
                "hpr motors show a/b.eng",
                "`a/b.eng`, which isn't a file of the repository",
            ),
            ("hpr motors show /etc/hosts", "`/etc/hosts`, which isn't"),
            (
                "hpr motors show xtask/../README.md",
                "which isn't a file of the repository",
            ),
            ("hpr motors show xtask/", "`xtask/`, which isn't"),
            (
                "hpr motors show C:/Windows/win.ini",
                "`C:/Windows/win.ini`, which isn't",
            ),
            (
                "hpr motors show target/nothing.eng",
                "which isn't a file of the repository",
            ),
        ] {
            let page = format!("{EXAMPLE}{command}` -->\n{END}\n");
            assert!(
                examples(&page, PAGE, &root).unwrap_err().contains(why),
                "{command}"
            );
        }
        // A file of the repository is read from the root wherever the xtask runs, and the page
        // shows the path as given; an output that shows the root's own path is refused.
        let command = "hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54";
        let page = format!("{EXAMPLE}{command}` -->\n{END}\n");
        let written = examples(&page, PAGE, &root).unwrap();
        assert!(written.contains(&format!("$ {command}\n")), "{written}");
        assert!(written.contains("168H54-10A"), "{written}");
        let command =
            "hpr motors show crates/hpr-motor/data/thrustcurve/curves/5f4294d20002e90000000735.eng";
        let page = format!("{EXAMPLE}{command}` -->\n{END}\n");
        assert!(
            examples(&page, PAGE, &root)
                .unwrap_err()
                .contains("prints the repository's own path")
        );
    }

    /// What an example prints and what a plot says are held to the writing rules where they
    /// are made (#1682). Every committed output and figure is clean, so these show each reading
    /// on a wrong word: a run that prints one fails its page, and a figure that says one is
    /// refused.
    #[test]
    fn an_example_s_wrong_word_fails_its_page_and_a_figure_s_fails_its_plot() {
        let root = crate::designs::root().unwrap();
        let page = format!("{EXAMPLE}hpr motors list` -->\n{END}\n");
        let printing = |line: &'static str| {
            let page = page.clone();
            let root = root.clone();
            move || {
                examples_run(&page, PAGE, &root, &mut Vec::new(), &mut |command| {
                    Ran::plain(&fenced(&format!("$ {command}\n{line}\n")), 0)
                })
            }
        };
        let written = printing("the bundled catalog reads well")().unwrap();
        assert!(
            written.contains("the bundled catalog reads well"),
            "{written}"
        );
        for (line, problem) in [
            (
                "its files were captured 2026-10-28",
                "`2026-10-28` is an ISO date in prose",
            ),
            (
                "the bounds are Clopper–Pearson's",
                "`Clopper–Pearson` joins two words",
            ),
            ("flight.csv: line 3: a bad value", "has 2 colons"),
            ("the RSO decides", "RSO"),
        ] {
            let error = printing(line)().unwrap_err();
            assert!(
                error.contains("prints words that break a writing rule") && error.contains(problem),
                "{line}: {error}"
            );
        }

        let svg = |caption: &str| {
            format!("<svg xmlns=\"http://www.w3.org/2000/svg\"><text>{caption}</text></svg>")
        };
        for (caption, problem) in [
            (
                "Motor data as of 2026-10-28",
                "`2026-10-28` is an ISO date in prose",
            ),
            ("a Dormand–Prince step", "`Dormand–Prince` joins two words"),
            ("flight.csv: line 3: a bad value", "has 2 colons"),
        ] {
            let error = held_figure("hpr sim --plot a.svg", svg(caption)).unwrap_err();
            assert!(
                error.contains("draws a figure whose words break a writing rule")
                    && error.contains(problem),
                "{caption}: {error}"
            );
        }
        // Clean words reach the figure check, which refuses this bare drawing for its own
        // reasons: the writing rules found nothing.
        let error = held_figure("hpr sim --plot a.svg", svg("ALTITUDE")).unwrap_err();
        assert!(error.contains("the figure check refuses"), "{error}");
    }

    #[test]
    fn an_example_is_run_and_its_output_replaced() {
        let page = format!("a\n{EXAMPLE}hpr optimize x`, exits 3 -->\nstale\n{END}\nb\n");
        let written = examples(&page, PAGE, &crate::designs::root().unwrap()).unwrap();
        assert!(written.starts_with(&format!(
            "a\n{EXAMPLE}hpr optimize x`, exits 3 -->\n\n```text,wrap\n$ hpr optimize x\n"
        )));
        assert!(written.contains("error: hpr optimize is not available yet"));
        assert!(written.ends_with("$ echo $?\n3\n```\n\n<!-- cli: end -->\nb\n"));
        assert!(!written.contains("stale"));
        let bad = format!("{EXAMPLE}ls` -->\n{END}\n");
        assert!(
            examples(&bad, PAGE, &crate::designs::root().unwrap())
                .unwrap_err()
                .contains("names no `hpr` command")
        );
    }
}
