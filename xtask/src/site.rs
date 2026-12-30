//! The documentation site (M0.4a; ADR-016 in `docs/DECISIONS.md`). mdBook builds it from `docs/`,
//! and the checks here hold every page to what a reader needs.
//!
//! `docs/SUMMARY.md` lists the pages. Each page has one source, which GitHub and the site both
//! render, so the checks hold it to both:
//!
//! - **Links.** A relative link reaches another page of the site, or a file under `docs/` that
//!   mdBook copies, and its `#fragment` a heading there, or an `<a id="...">` such as a table
//!   row's. The rest of the repository is linked by
//!   its `https://github.com/nrdptel/fusionspace-eridanus/blob/main/...` URL, which is checked against the
//!   working tree, fragment included, so a PR that moves or renames a file fails until its links
//!   follow. Other web links are counted, not fetched: a PR's checks don't depend on the network.
//! - **Bare labels.** An internal label (`L12`, a Loft lesson; `ADR-008`; a milestone id such as
//!   `M1.5b`) means nothing to a reader on its own, so outside a link's text it fails (ADR-016):
//!   in prose, tables, headings, inline code, raw HTML and image alt text. Fenced code blocks are
//!   exempt: they quote files and output verbatim. A link inside a heading fails
//!   too, since mdBook makes every heading a link.
//! - **Equations** are LaTeX between dollar signs, `$x$` in a sentence and `$$…$$` as a display
//!   equation, which the site typesets ([`math`]) and GitHub renders too. GitHub's other two
//!   forms, `` $`x`$ `` and a ```` ```math ```` block, the site would show as code, so they fail.
//! - **Coverage.** Every page under `docs/physics/` and `docs/format/` is in the summary.
//! - **In short** (M0.4b). Every model page, one per file under `docs/physics/`, opens with a
//!   `## In short` section right under its title: a bulleted list of four items, each opening with
//!   its label in bold, saying what it models, its sources, how well it is validated and what it
//!   leaves out ([`xtask_voice::markdown::IN_SHORT_ITEMS`]). A reader who stops there knows how
//!   far to trust the page. Each number it quotes must be in the rest of the page, or in a file
//!   its item links to.
//! - **Accuracy** (`docs/accuracy.md`) gives every validation result. Each number it quotes must
//!   appear, written the same way, in a file that the same paragraph, list item or table row links
//!   to (a model page less its *In short*, the report, a case file; not a page of the site's top
//!   level); its results tables must match the committed report cell by cell, and hold every
//!   result; and it links every model page. So a number that moves at its source fails here
//!   until the page follows (ADR-017).
//! - **Summaries of the report** ([`CITING`]: *Start here*, *How a flight is simulated* and the
//!   validation plan). Each number that a paragraph, list item or table row linking the report
//!   quotes must be in the report, written the same way, or in another file it links (#298).
//! - **Decisions and the roadmap** (`docs/decisions-and-roadmap.md`) links every decision record
//!   under `docs/decisions/` and every phase of `docs/ROADMAP.md`, so a new one can't be missed.
//!   Its table of milestones has a row for each milestone and increment of the roadmap, anchored
//!   by its id (`M1.10` as `#m1-10`) and with the roadmap's status, so pages can link a label to
//!   a line of plain words, and a milestone checked off in the roadmap fails here until its row
//!   follows (M0.4e).
//! - **Quotes** (M0.4c). A fenced code block right under a `<!-- quote: <path> -->` comment must
//!   be that file of the repository, line for line. So the code and output a page shows, such as
//!   *Getting started*'s example and what it prints, can't drift from the files CI compiles and
//!   runs. mdBook's `{{#include}}` would render on the site only, not on GitHub.
//! - **Trust notes** (#379), on the guide's pages (the API reference's module docs follow the
//!   same shape, kept by hand, unchecked). A result someone might fly on says how far to trust it
//!   in one shape:
//!   a quote block whose first paragraph opens with exactly `**How far to trust it.**`, then what
//!   kind of figure it is, what it was checked against with numbers, and what to rely on instead
//!   (`docs/writing.md`). The label "How far to trust" fails anywhere else: bold in other words or
//!   in another place, in plain text or a link's, or as a heading, which says what its section
//!   covers instead. So does a quote block that opens with a bold "not validated" sentence, the
//!   note's older shape. Code is exempt. Text is read as it renders, wrapped lines joined. The
//!   check holds the label, its place, headings and that opener, not the note's three parts,
//!   which a reviewer reads ([`trust_notes`]).
//! - **Parts** (#384, ADR-343). Every page has two to six `##` sections, each a part, with no
//!   exceptions ([`parts::part_counts`]).
//! - **Openings** (#384). Every page but a model page holds a trust note before its first part,
//!   as `web.md` asks every docs page to start with what works and how far to trust it; a model
//!   page opens with *In short* ([`trust_opening`]).
//!
//! `cargo test` runs these on the real pages. `cargo xtask site` runs them, builds the site into
//! `target/site` with mdBook, and checks the built HTML as well: every relative `href` and `src`
//! must reach a file, and every fragment an `id`, in the output, which catches what mdBook itself
//! rewrites.
//!
//! **The API reference** (M0.4d; ADR-019). `cargo xtask site` also builds the rustdoc of every
//! library in the workspace into `target/site/api`, so the site serves it beside the guide, and
//! the two must link each other: a page of the site links each crate's front page, and each
//! crate's documentation links the guide by its published address, [`SITE_URL`], which the check
//! reads as a page of the built site. Its pages are held to the guide's rule on **bare labels**
//! (M0.4e): a label in the text a reader sees fails, and one in a link's text, in code, or on
//! rustdoc's source pages, which quote the code as written, does not. A doc comment links a label
//! to its row in *Decisions and the roadmap* by the site's address, and a decision record by its
//! GitHub URL, which is checked against the working tree as the guide's are. CI deploys
//! `target/site` to GitHub Pages from `main`.
//!
//! **Layout** (M0.7a1; `pages`). Last, `cargo xtask site` loads every page of the built guide in
//! headless Chrome at each window width from 320 to 1,920 px in 40 px steps, and fails a page
//! wider than the window, with text cut off by its box, or with text over text, so nothing a
//! reader needs is clipped by an edge at any width. Pages built to fail, loaded on every run,
//! prove the check still finds each problem. With `--cache` ([`cache`]), a run lays out and
//! measures again only the pages whose HTML, or a figure in it, changed since its last passing run
//! (the date of issue left out), and loads the pages built to fail only when it has no usable
//! cache, or the checker, the browser, the part, the operating system or processor, or another
//! file of the built site changed: all but its pages, the figures only the pages naming them show,
//! the search index, `api/` and the data files nothing loads.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use pulldown_cmark::{
    Alignment, BrokenLink, CodeBlockKind, Event, HeadingLevel, LinkType, Parser, Tag, TagEnd,
};

use crate::workspace::{Package, Workspace};
// The Markdown a page is read as, shared with the voice check (#1459).
pub(crate) use xtask_voice::markdown::{
    MODELS, SOURCE, in_short, in_short_span, labels, line_index, options,
};

pub(crate) use figures::iso_dates;
pub(crate) use numbers::{plain_head_fault, plain_number_column};
pub(crate) use words::{first_unspelled, joined_pairs, unspelled};

mod bundle;
mod cache;
mod cdp;
mod chrome;
mod digits;
mod figures;
mod frame;
mod italics;
mod joins;
pub(crate) mod math;
mod notes;
mod numbers;
mod packed;
mod pages;
mod parts;
mod print;
mod quotes;
mod search;
mod searched;
mod switch;
pub(crate) mod theme;
pub(crate) mod units;
mod vitals;
mod voice_page;
mod words;

pub const USAGE: &str = "  site [--no-build] [--locked] [--widths K/N] [--cache] [--digits]
                           Check the documentation site's pages, build the site with
                           mdBook 0.5 into target/site and the workspace's rustdoc into
                           target/site/api, and check the built HTML. --no-build checks the
                           pages only; --locked is passed on to `cargo doc`; --widths K/N
                           checks the built pages' layout at part K of N of the widths,
                           for CI to spread over N machines; --cache keeps passing results
                           in the checkout's git folder (site-check-cache under
                           `git rev-parse --git-dir`) and checks again only the pages whose
                           HTML, or a figure in it, changed (the date of issue left
                           out), or every page if the checker, Chrome, the part, the
                           operating system or processor changed, or a built file
                           other than the pages, the figures only the pages naming
                           them show, the search index, api/ and the data files
                           (.toml, .txt) nothing loads (delete the folder to check
                           every page). --digits runs the digits check alone and
                           lists every figure it read outside code and math, with where
                           it placed each.";

/// The site's list of pages, relative to [`SOURCE`].
const SUMMARY: &str = "SUMMARY.md";
/// Where `book.toml` has mdBook write the site, relative to the workspace root.
const OUTPUT: &str = "target/site";
/// The repository on GitHub. A page links anything that isn't a page of the site this way.
const GITHUB: &str = "https://github.com/nrdptel/fusionspace-eridanus/";
/// How a GitHub URL of this repository names a file or folder on `main`.
const ON_MAIN: [&str; 3] = ["blob/main/", "tree/main/", "raw/main/"];
/// Directories under [`SOURCE`] whose every page must be in the summary.
const COVERED: [&str; 2] = ["physics", "format"];
/// The page that gives every validation result, relative to [`SOURCE`]. Every number it quotes is
/// traced to a file it links ([`untraced_numbers`]).
const ACCURACY: &str = "accuracy.md";
/// The changelog, relative to the workspace root: each release's entry ([`check_changelog`]).
const CHANGELOG: &str = "CHANGELOG.md";
/// The committed validation report, relative to the workspace root. [`ACCURACY`] names every case.
const REPORT: &str = "validation/reports/latest.md";
/// The pages, besides [`ACCURACY`], that sum up the report's results: each number a paragraph,
/// list item or table row of theirs quotes, if it links [`REPORT`], must be in the report or in
/// another file it links (#298).
const CITING: [&str; 3] = [
    "start-here.md",
    "how-a-flight-is-simulated.md",
    "VALIDATION.md",
];
/// The page that indexes the decisions and the roadmap, relative to [`SOURCE`].
const RECORDS: &str = "decisions-and-roadmap.md";
/// The roadmap, relative to the workspace root, whose milestones [`RECORDS`] has a row for each.
const ROADMAP: &str = "docs/ROADMAP.md";
/// The files [`RECORDS`] indexes, relative to the workspace root, and the prefix of the level-2
/// headings in each that it must link: every phase of the roadmap. It links every decision
/// record's file too ([`crate::records::DECISIONS_DIR`]).
const INDEXED: [(&str, &str); 1] = [(ROADMAP, "Phase ")];
/// Where GitHub Pages serves the site: the repository's custom domain, at its root, so that a
/// rename of the repository moves no link (ADR-199 §5). The crates' documentation links the guide
/// by this address, and the README's first lines link it.
const SITE_URL: &str = "https://hpr.fusionspace.co/";
/// The path of [`SITE_URL`] on its host, which `book.toml` gives mdBook as `site-url`. A
/// root-absolute link on the built site, such as those on mdBook's 404 page, starts with it.
const SITE_PATH: &str = "/";
/// The hosts that serve the site: [`SITE_URL`]'s, and GitHub Pages' own, which redirects to it. A
/// link to either written any other way than by [`SITE_URL`] is refused in [`CHANGELOG`].
const SITE_HOSTS: [&str; 2] = ["hpr.fusionspace.co", "nrdptel.github.io"];
/// Where the site holds the workspace's rustdoc, relative to [`OUTPUT`]: the API reference.
const API: &str = "api";
/// Cargo's target directory for building the API reference, relative to the workspace root. It
/// is the site's own, so clearing its documentation touches no other build.
const RUSTDOC_TARGET: &str = "target/site-rustdoc";
/// What `mdbook --version` prints for the release series `book.toml` is written for.
const MDBOOK_SERIES: &str = "mdbook v0.5.";
/// How to install the mdBook release CI uses.
const MDBOOK_INSTALL: &str = "install mdBook 0.5.4: `cargo install mdbook --version 0.5.4 --locked` or `brew install mdbook`";

pub fn run(args: &[String]) -> Result<(), String> {
    let Args {
        build,
        locked,
        part,
        cache,
        digits_only,
    } = parse_args(args)?;
    let root = crate::designs::root()?;
    if digits_only {
        return check_digits(&root, true);
    }
    // Every check of the sources runs, and one failure carries all their findings
    // ([`all_failed`]). None needs another's findings fixed first; only the parts and the
    // openings need the pages' report, so they alone are left out when the contents can't be read.
    let mut failed: Vec<(&str, String)> = Vec::new();
    if let Err(message) = crate::spelling::run(&[]) {
        failed.push(("the spelling", message));
    }
    if let Err(message) = xtask_voice::voice::check(&root) {
        failed.push(("the voice", message));
    }
    // An error here is not a finding but the contents (`SUMMARY.md`) not read: its message says
    // so, and says that the parts and the openings, which read the pages' report, were not checked.
    let report = match check_sources(&root) {
        Ok(report) => Some(report),
        Err(message) => {
            failed.push((
                IN_PAGES,
                format!("{message}\n  (the pages' parts and openings were not checked)"),
            ));
            None
        }
    };
    if let Some(report) = &report
        && !report.problems.is_empty()
    {
        failed.push((IN_PAGES, failure(IN_PAGES, &report.problems)));
    }
    let readmes = check_readmes(&root);
    if !readmes.is_empty() {
        failed.push((IN_READMES, failure(IN_READMES, &readmes)));
    }
    if let Some(report) = &report
        && report.problems.is_empty()
        && readmes.is_empty()
    {
        println!(
            "site pages: {} pages, {} links ({} to the web, not fetched), no problems",
            report.pages, report.links, report.web
        );
    }
    if let Err(message) = check_digits(&root, false) {
        failed.push((IN_DIGITS, message));
    }
    if let Some(report) = &report {
        let parts = parts::part_counts(&report.sheets);
        if parts.is_empty() {
            println!(
                "site parts: every page {} to {} parts",
                parts::PARTS.start(),
                parts::PARTS.end()
            );
        } else {
            failed.push((IN_PARTS, failure(IN_PARTS, &parts)));
        }
        if report.openings.is_empty() {
            println!("site openings: every page opens with how far to trust it");
        } else {
            failed.push((IN_OPENINGS, failure(IN_OPENINGS, &report.openings)));
        }
    }
    match theme::check_sources(&root, &root.join(SOURCE)) {
        Ok(looks) if looks.problems.is_empty() => {
            println!(
                "site theme: the product system's mdBook theme and fonts, each copied file {}; the \
             title block is on the landing page",
                if looks.compared {
                    "the same as refs/fusionspace-design's"
                } else {
                    "opening with its license line (refs/fusionspace-design is not checked out, so not \
                 compared with it)"
                }
            );
        }
        Ok(looks) => failed.push((IN_THEME, failure(IN_THEME, &looks.problems))),
        Err(message) => failed.push((IN_THEME, message)),
    }
    all_failed(&failed)?;
    if !build {
        return Ok(());
    }
    mdbook_build(&root)?;
    let output = root.join(OUTPUT);
    voice_page::check_built(&output)?;
    let (index, plain_index) = search::rebuild(&output)?;
    println!(
        "site search: {} sections indexed, each field with its own words only (issue #414): {} \
         postings, not mdBook's {}; packed to {} bytes (at most {}), not {}: room for {} days at \
         the growth last measured (ADR-481); {} compressed with gzip, which passes what a reader \
         downloaded before the packing in {} days",
        index.sections,
        index.postings,
        index.mdbook_postings,
        index.bytes,
        search::LIMIT_BYTES,
        index.mdbook_bytes,
        index.days_of_room(),
        index.gzip_bytes,
        index.days_of_lighter_downloads()
    );
    let issued = theme::commit_date(&root)?;
    let dated = theme::fill_issue_date(&output, &issued)?;
    let status = frame::site_status(&output)?;
    let notes = notes::draw(&output)?;
    let glyphs = chrome::draw(&output)?;
    chrome::draw_toc(&output)?;
    let framed = frame::draw(&output, &status)?;
    let switches = switch::draw(&output)?;
    let (intros, sections) = parts::draw(&output)?;
    let chapters = print::draw(&output)?;
    let bundled = bundle::draw(&output)?;
    // Last of the drawing, after mdBook's search index: each figure joined to its unit (#476).
    let units_joined = joins::join(&output)?;
    let workspace = crate::workspace::load(&root)?;
    let crates = rustdoc_build(&root, &workspace, &output.join(API), locked)?;
    let mut built = check_html(&root, &output, &crates)?;
    built.problems.extend(theme::check_built(&root, &output)?);
    built.problems.extend(chrome::check(&output)?);
    built.problems.extend(frame::check(&output, &status)?);
    built.problems.extend(switch::check(&output)?);
    built.problems.extend(parts::check(&output)?);
    built.problems.extend(print::check(&output)?);
    built.problems.extend(bundle::check(&output)?);
    built.problems.extend(joins::check(&output)?);
    if !built.problems.is_empty() {
        return Err(failure("the built site", &built.problems));
    }
    // After every check that reads the chapters in the print page; the browser's checks read the
    // site as it is published.
    print::split(&output)?;
    println!(
        "built theme: every page links the theme and its fonts and names the link preview's \
         card, which the site serves, and nothing a page or stylesheet loads comes from another \
         server"
    );
    println!(
        "built frame: {framed} pages open with a `header` drawing the lockup, show the sidebar \
         from 720 px and end with the one-line footer, the print page with the title block, \
         issued {issued} (written on {dated} pages), status {status}"
    );
    println!(
        "built anatomy: {intros} pages open with their titles and a lead of one sentence under \
         them, their {sections} sections drawn as parts and their headings in order, with no \
         designation tag or sheet number; {switches} pages switch themes with Auto, Light, Dark \
         and Field"
    );
    println!(
        "built stylesheet: {bundled} pages link one stylesheet, {}, the {} files they linked \
         joined in their order",
        bundle::BUNDLE,
        bundle::parts().count()
    );
    println!(
        "built print page: {} shows a cover on screen, its {chapters} chapters in {}, \
         which the site's script loads after the page and places in it when it is printed",
        print::PAGE,
        print::BOOK_FILE
    );
    println!(
        "built units: {} figures joined to their units and {} spaces between a figure's groups \
         (`22 632 Pa`) joined by a no-break space on the pages, and {} and {} on {} (its \
         chapters), none left split by a breaking one; the search index keeps the plain space",
        units_joined.0.units,
        units_joined.0.groups,
        units_joined.1.units,
        units_joined.1.groups,
        print::PAGE
    );
    println!(
        "built notes: {notes} quote blocks drawn as the system's notes, none left as a plain quote"
    );
    println!(
        "built chrome: {glyphs} glyphs drawn as the system's icons, none left from Font Awesome, \
         and one `h1` a page, its title (every chapter's on the print page)"
    );
    println!(
        "built site: {} HTML files in {OUTPUT}, every relative link resolves",
        built.pages
    );
    println!(
        "API reference: {} crates in {OUTPUT}/{API} ({} HTML files), every link resolves, each \
         crate is linked from the site and links the guide, and no page has a bare label",
        crates.len(),
        built.api
    );
    let listed = searched::check(&output, plain_index)?;
    println!(
        "built search: Chrome unpacks the index to the one that was packed, every section, word, \
         weight and address, and a page's search box lists {listed} sections for a word"
    );
    // With `--cache`, each check takes from its cache the pages it needn't check again.
    let caches = cache
        .then(|| cache::Run::start(&root, &output, part))
        .transpose()?;
    let all = pages::pages(&output)?;
    let layout_cache = caches
        .as_ref()
        .map(|run| run.plan::<pages::Lines>(cache::Check::Layout, &all))
        .transpose()?;
    let (unchecked, canaries) = layout_cache
        .as_ref()
        .map_or((&all, true), |plan| (&plan.check, plan.canaries));
    let laid_out = if unchecked.is_empty() && !canaries {
        pages::Report::nothing(part)
    } else {
        pages::check(&output, part, unchecked, canaries)?
    };
    if let (Some(run), Some(plan)) = (&caches, &layout_cache) {
        let passed = laid_out.problems.is_empty();
        run.keep(cache::Check::Layout, plan, &laid_out.lines, passed)?;
        println!("{}", plan.describe(cache::Check::Layout));
    }
    if !laid_out.problems.is_empty() {
        return Err(failure("the pages' layout", &laid_out.problems));
    }
    // Every page's lines, checked now or reused.
    let mut lines: Vec<&pages::Lines> = laid_out.lines.values().collect();
    if let Some(plan) = &layout_cache {
        lines.extend(plan.reused.values().map(|entry| &entry.result));
    }
    let laid_out_pages = laid_out.pages + layout_cache.as_ref().map_or(0, |plan| plan.reused.len());
    let measures = pages::Measures::of(lines);
    println!(
        "page layout: {} pages{} at {}, in {:.0} s: none wider than \
         the window, no text or box cut off, no text over other text, no formula letter over its \
         superscript or past an inline formula's end, no menu bar left mid-window by a scroll, no figure shrunk with room \
         for it or without a zoom that shows it as drawn, no color off the system's roles, rounded corner, shadow or \
         motion off its durations in any theme or with reduced motion, no text off the type \
         scale at the window's reading scale, prose held narrower than its column, column off \
         1,120 px, gutter off the system's or column off center, or code block held narrower \
         than the column, no table scrolling sideways in its box, no quote block or note off the system's, no text under the contrast floor, \
         focus ring off the system's, box or icon forced colors would erase, sticky bar taller \
         than the scroll padding or fixed in a box the page carries, icon off the system's sizes or selection off the action role, no header, footer or title block off \
         the system's, no sidebar the menu button or a drag to the side leaves drawn, no page \
         arrows off the column or naming no page, no intro, part or theme switch off the system's and every switch \
         setting the theme it is pressed for, no text mark drawn as an icon, no text or top \
         rule hidden by the strip along the window's top or text cut by a box left scrolled, \
         every link to a heading landing on it at the narrowest width, every page \
         printing in the light \
         theme's colors without navigation or anything fixed over its sheets, with its links' \
         addresses, its rows and title block whole, and {}",
        laid_out_pages,
        reuse_words(
            laid_out.pages,
            layout_cache.as_ref().map_or(0, |plan| plan.reused.len())
        ),
        if part == pages::Part::WHOLE {
            format!("{} widths from 320 to 1,920 px", laid_out.widths)
        } else {
            let checked = part.widths();
            format!(
                "{} widths from {} to {} px, every {} px (part {} of {})",
                laid_out.widths,
                checked.first().copied().unwrap_or_default(),
                checked.last().copied().unwrap_or_default(),
                part.step_px(),
                part.index,
                part.count
            )
        },
        laid_out.seconds,
        canary_words(canaries, "every canary found")
    );
    println!(
        "line length: {} of {} pages set 20 lines of prose or more at one or more of these \
         widths, {}; the longest line of prose on any page {} characters (the system's counter, a \
         report, not a rule, ADR-250)",
        measures.judged,
        laid_out_pages,
        measures.medians.map_or_else(
            || "none judged".to_string(),
            |(low, high)| format!("their medians {low} to {high} characters")
        ),
        measures.longest
    );
    let ours = vitals::pages(&output, part)?;
    let vitals_cache = caches
        .as_ref()
        .map(|run| run.plan::<vitals::Reading>(cache::Check::Vitals, &ours))
        .transpose()?;
    let (unmeasured, canaries) = vitals_cache
        .as_ref()
        .map_or((&ours, true), |plan| (&plan.check, plan.canaries));
    let measured = if unmeasured.is_empty() && !canaries {
        None
    } else {
        Some(vitals::check(&output, unmeasured, canaries)?)
    };
    if let (Some(run), Some(plan)) = (&caches, &vitals_cache) {
        let none = BTreeMap::new();
        let (readings, passed) = measured
            .as_ref()
            .map_or((&none, true), |m| (&m.readings, m.problems.is_empty()));
        run.keep(cache::Check::Vitals, plan, readings, passed)?;
        println!("{}{}", plan.describe(cache::Check::Vitals), slowed(plan));
    }
    if let Some(measured) = &measured
        && !measured.problems.is_empty()
    {
        let what = format!(
            "the pages' vitals (the CPU slowed {:.1}×, and {:.1}× for the inputs; this machine's \
             BenchmarkIndex {:.0})",
            measured.slowdown,
            vitals::input_slowdown(measured.slowdown),
            measured.benchmark
        );
        return Err(failure(&what, &measured.problems));
    }
    // Every page's vitals, measured now or reused, and the machine's: this run's when it
    // measured any, else that of the latest run the cache holds.
    let mut readings: BTreeMap<&String, &vitals::Reading> = BTreeMap::new();
    if let Some(plan) = &vitals_cache {
        readings.extend(
            plan.reused
                .iter()
                .map(|(page, entry)| (page, &entry.result)),
        );
    }
    let (measured_pages, browsers, benchmark, slowdown, seconds) = match &measured {
        Some(measured) => {
            readings.extend(&measured.readings);
            (
                measured.pages,
                measured.browsers,
                measured.benchmark,
                measured.slowdown,
                measured.seconds,
            )
        }
        None => {
            let latest = vitals_cache.as_ref().and_then(|plan| {
                plan.reused
                    .values()
                    .max_by(|a, b| a.checked.cmp(&b.checked))
                    .map(|entry| entry.result)
            });
            (
                0,
                vitals::BROWSERS,
                latest.map_or(0.0, |reading| reading.benchmark),
                latest.map_or(0.0, |reading| reading.slowdown),
                0.0,
            )
        }
    };
    let vitals_pages = measured_pages + vitals_cache.as_ref().map_or(0, |plan| plan.reused.len());
    // The pages whose readings come from the cache, so the line names the worst value that does.
    let reused: BTreeSet<&String> = vitals_cache
        .as_ref()
        .map_or_else(BTreeSet::new, |plan| plan.reused.keys().collect());
    let from_cache = |page: &str| {
        if reused.iter().any(|reused| reused.as_str() == page) {
            ", reused"
        } else {
            ""
        }
    };
    let part_words = if part == pages::Part::WHOLE {
        String::new()
    } else {
        format!(" (part {} of {})", part.index, part.count)
    };
    let browser_words = format!(
        "{browsers} {}",
        if browsers == 1 { "browser" } else { "browsers" }
    );
    let width = vitals::WIDTH_PX;
    let inputs = vitals::input_slowdown(slowdown);
    // Without reused pages, the line it always printed; with them, which pages this run measured
    // and which it reused, with the slowdowns they were measured at, so no figure is credited to
    // a run that didn't take it.
    let how = match &vitals_cache {
        Some(plan) if !plan.reused.is_empty() && measured_pages > 0 => format!(
            "{vitals_pages} pages{part_words}: {measured_pages} loaded cold now by \
             {browser_words}, each a phone ({width} px wide) on slow 4G with the CPU slowed \
             {slowdown:.1}× (this machine's BenchmarkIndex {benchmark:.0}) and {inputs:.1}× for its \
             inputs, in {seconds:.0} s, \
             and {} reused from passing runs, measured with the CPU slowed {}",
            plan.reused.len(),
            slowdowns_and_inputs(plan)
        ),
        Some(plan) if !plan.reused.is_empty() => format!(
            "{vitals_pages} pages{part_words}, all reused from passing runs, measured with the CPU \
             slowed {} (each loaded cold by {browser_words} as a phone {width} px wide on slow 4G)",
            slowdowns_and_inputs(plan)
        ),
        _ => format!(
            "{vitals_pages} pages{part_words} loaded cold by {browser_words}, each a phone \
             ({width} px wide) on slow 4G with the CPU slowed {slowdown:.1}× (this machine's \
             BenchmarkIndex {benchmark:.0}) and {inputs:.1}× for its inputs, in {seconds:.0} s"
        ),
    };
    let [(lcp, lcp_page), (cls, cls_page), (inp, inp_page)] = &vitals::worst(readings);
    println!(
        "page vitals: {how}: LCP at most {:.2} s ({lcp_page}{}), CLS at most {cls:.3} \
         ({cls_page}{}), INP at most {inp:.0} ms ({inp_page}{}), and {}",
        lcp / 1000.0,
        from_cache(lcp_page),
        from_cache(cls_page),
        from_cache(inp_page),
        canary_words(canaries, "every canary failing its vital")
    );
    Ok(())
}

/// What the layout line adds after its page count when the cache gave some pages: how many were
/// checked now and how many reused; nothing otherwise, so a run without the cache prints the line
/// it always did.
fn reuse_words(checked: usize, reused: usize) -> String {
    if reused == 0 {
        String::new()
    } else {
        format!(" ({checked} checked now, {reused} reused from passing runs)")
    }
}

/// What a summary says of the canaries: `ran` when they ran, and otherwise that they didn't, so a
/// run that reused the cache never claims a check it skipped.
fn canary_words(ran: bool, ran_words: &'static str) -> &'static str {
    if ran {
        ran_words
    } else {
        "the canaries not run (the checker and Chrome are as at the cached run)"
    }
}

/// `site`'s arguments ([`USAGE`]).
#[derive(Debug, PartialEq, Eq)]
struct Args {
    /// Whether to build the site and check the built pages.
    build: bool,
    /// Whether `cargo doc` runs `--locked`.
    locked: bool,
    /// Which part of the widths the layout check takes, and of the pages the vitals check.
    part: pages::Part,
    /// Whether the page checks reuse their passing results for pages that didn't change
    /// ([`cache`]).
    cache: bool,
    /// Whether to run the digits check alone ([`digits`]).
    digits_only: bool,
}

/// Reads `site`'s arguments.
fn parse_args(args: &[String]) -> Result<Args, String> {
    let mut build = true;
    let mut locked = false;
    let mut part = None;
    let mut cache = false;
    let mut digits_only = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--no-build" => build = false,
            "--locked" => locked = true,
            "--cache" => cache = true,
            "--digits" => digits_only = true,
            "--widths" if part.is_none() => {
                let text = args
                    .next()
                    .ok_or_else(|| format!("`--widths` needs a part, K/N\n\n{USAGE}"))?;
                part = Some(pages::Part::parse(text)?);
            }
            _ => return Err(format!("unexpected argument `{arg}`\n\n{USAGE}")),
        }
    }
    let part = part.unwrap_or(pages::Part::WHOLE);
    if !build && part != pages::Part::WHOLE {
        return Err(format!(
            "`--widths` picks the widths of the built site's layout check, which `--no-build` \
             skips\n\n{USAGE}"
        ));
    }
    if !build && cache {
        return Err(format!(
            "`--cache` keeps the results of the built site's layout and vitals checks, which \
             `--no-build` skips\n\n{USAGE}"
        ));
    }
    Ok(Args {
        build,
        locked,
        part,
        cache,
        digits_only,
    })
}

/// Runs the digits check ([`digits`]) on both READMEs and the pages of the contents it holds,
/// and prints what it counted.
fn check_digits(root: &Path, list: bool) -> Result<(), String> {
    let tally = digits::check(root, SOURCE, &contents(root)?)?;
    if list {
        for line in tally.placed.iter().chain(&tally.later_pages) {
            println!("{line}");
        }
    }
    if !tally.problems.is_empty() {
        return Err(failure(IN_DIGITS, &tally.problems));
    }
    for line in tally.lines() {
        println!("{line}");
    }
    Ok(())
}

/// The pages the site's contents list, each relative to the book's source.
fn contents(root: &Path) -> Result<Vec<String>, String> {
    let summary = fs::read_to_string(root.join(SOURCE).join(SUMMARY))
        .map_err(|err| format!("could not read {SOURCE}/{SUMMARY}: {err}"))?;
    Ok(read_page(&summary)
        .links
        .iter()
        .filter_map(|(_, dest)| summary_entry(dest))
        .collect())
}

/// What the CPU was slowed by for the vitals a run reuses: `; the reused pages measured with the
/// CPU slowed 15.9×`, or a range; nothing when it reuses none.
fn slowed(plan: &cache::Plan<vitals::Reading>) -> String {
    if plan.reused.is_empty() {
        String::new()
    } else {
        format!(
            "; the reused pages measured with the CPU slowed {}",
            slowdowns(plan, |loaded| loaded)
        )
    }
}

/// The CPU slowdowns the reused pages were loaded at, and those their inputs were timed at.
fn slowdowns_and_inputs(plan: &cache::Plan<vitals::Reading>) -> String {
    format!(
        "{} and {} for the inputs",
        slowdowns(plan, |loaded| loaded),
        slowdowns(plan, vitals::input_slowdown)
    )
}

/// The reused pages' CPU slowdowns, each as `of` gives it from the one the page was loaded at:
/// `15.2×`, or `15.2× to 16.1×`.
fn slowdowns(plan: &cache::Plan<vitals::Reading>, of: fn(f64) -> f64) -> String {
    let slowdowns = plan.reused.values().map(|entry| of(entry.result.slowdown));
    let least = slowdowns.clone().fold(f64::INFINITY, f64::min);
    let most = slowdowns.fold(f64::NEG_INFINITY, f64::max);
    if format!("{least:.1}") == format!("{most:.1}") {
        format!("{least:.1}×")
    } else {
        format!("{least:.1}× to {most:.1}×")
    }
}

// What [`failure`] calls each check of the sources, and [`all_failed`]'s last line with it.
/// The pages' own sources: links, units, tables, sentences.
const IN_PAGES: &str = "the site's pages";
/// The two READMEs, held to the pages' rules.
const IN_READMES: &str = "the READMEs";
/// The digits check of the pages' and the READMEs' figures.
const IN_DIGITS: &str = "the figures' digits";
/// How many parts each page has.
const IN_PARTS: &str = "the site's parts";
/// Each page's opening, which says how far to trust it.
const IN_OPENINGS: &str = "the site's openings";
/// The copied theme and the landing page's title block.
const IN_THEME: &str = "the site's theme and title block";

/// One failure for every check of the sources that failed, each with its own findings, in the
/// order the checks ran, so a single run shows all there is to fix. One check's failure is passed
/// on as it is. With more, a last line names the checks, so the end of the output, which
/// `scripts/gate.sh` repeats, says how much lies above it.
///
/// Until 2026-12-19 the checks stopped at the first that failed, and a change with a finding of
/// each kind took a run for each.
fn all_failed(failed: &[(&str, String)]) -> Result<(), String> {
    match failed {
        [] => Ok(()),
        [(_, message)] => Err(message.clone()),
        many => {
            let messages: Vec<&str> = many.iter().map(|(_, message)| message.as_str()).collect();
            let names: Vec<&str> = many.iter().map(|(name, _)| *name).collect();
            Err(format!(
                "{}\n\n{} checks of the pages failed, each above with its own findings: {}. Fix \
                 them all, then run again",
                messages.join("\n\n"),
                many.len(),
                names.join("; ")
            ))
        }
    }
}

/// The error for `problems` in `what`: a count, then each problem on its own line. With more than
/// one, the count again last, so a look at only the end of the output (the gate repeats a failed
/// step's last line) knows there are more above than it shows.
fn failure(what: &str, problems: &[String]) -> String {
    let mut message = format!(
        "{} problem(s) in {what}:\n  {}",
        problems.len(),
        problems.join("\n  ")
    );
    if problems.len() > 1 {
        message.push_str(&format!(
            "\n{} problem(s) in {what}, each above with where it is",
            problems.len()
        ));
    }
    message
}

/// Builds the site with mdBook into [`OUTPUT`], from scratch so no page of an earlier build
/// survives to hide a broken link. A warning fails the build like an error does, but mdBook's
/// warning about the size of the search index, which `search::rebuild` replaces ([`complaint`]).
fn mdbook_build(root: &Path) -> Result<(), String> {
    let version = Command::new("mdbook")
        .arg("--version")
        .output()
        .map_err(|err| format!("could not run mdbook ({err}); {MDBOOK_INSTALL}"))?;
    let version = String::from_utf8_lossy(&version.stdout).trim().to_owned();
    if !version.starts_with(MDBOOK_SERIES) {
        return Err(format!(
            "book.toml is written for mdBook 0.5, and `mdbook --version` says `{version}`; \
             {MDBOOK_INSTALL}"
        ));
    }
    let output_dir = root.join(OUTPUT);
    if output_dir.exists() {
        fs::remove_dir_all(&output_dir)
            .map_err(|err| format!("could not clear {OUTPUT}: {err}"))?;
    }
    // mdBook's log level comes from the environment; a quieter one would hide the warnings.
    let output = Command::new("mdbook")
        .args(["build", "--dest-dir", OUTPUT])
        .env(math::COMMAND_ENV, math_command()?)
        .env_remove("MDBOOK_LOG")
        .env_remove("RUST_LOG")
        .current_dir(root)
        .output()
        .map_err(|err| format!("could not run `mdbook build`: {err}"))?;
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // mdBook's warning that its search index passed 10 MB is about the index `search::rebuild`
    // replaces (#414); the rebuilt file's own limit is checked there. Any other warning fails.
    let complaints: Vec<&str> = log.lines().filter(|line| complaint(line)).collect();
    if !output.status.success() || !complaints.is_empty() {
        return Err(format!("`mdbook build` failed or warned:\n{log}"));
    }
    Ok(())
}

/// Whether a line of mdBook's log fails the build: any warning or error, but the warning about
/// the size of the search index `search::rebuild` replaces.
fn complaint(line: &str) -> bool {
    let warning = line.contains("WARN");
    (warning || line.contains("ERROR")) && !(warning && line.contains(search::MDBOOK_SIZE_WARNING))
}

/// The command mdBook runs for the site's equations: this `xtask` itself, so the build doesn't
/// compile it again through `book.toml`'s `cargo xtask site-math`. mdBook splits the command as
/// a POSIX shell does (the `shlex` crate, on every platform), so the path goes in single quotes,
/// which keep a Windows path's backslashes as written.
fn math_command() -> Result<String, String> {
    let exe = std::env::current_exe()
        .map_err(|err| format!("could not find the running xtask for mdBook: {err}"))?;
    let exe = exe
        .to_str()
        .ok_or_else(|| format!("xtask's path {} isn't UTF-8", exe.display()))?;
    if exe.contains('\'') {
        return Err(format!(
            "xtask's path {exe} has a single quote, which mdBook's command would misread"
        ));
    }
    Ok(format!("'{exe}' site-math"))
}

/// Builds the rustdoc of every library in the workspace and copies it to `dest`, under the site,
/// so the site serves the API reference beside the guide. Returns the libraries' crate names,
/// which name rustdoc's directories (`hpr_core`), sorted.
///
/// - **Its own target directory,** [`RUSTDOC_TARGET`], which starts without documentation each
///   time: rustdoc merges its search index and list of crates with whatever an earlier run left,
///   so a crate since renamed, or `xtask`, would be published too. Only the documentation is
///   cleared, so the dependencies stay built and a rebuild takes seconds.
/// - **One crate at a time, each after the crates it depends on.** Rustdoc links another crate's
///   item (`[hpr_design::Layout]`) only if that crate's pages are already there, and otherwise
///   leaves the link as text, without a warning; with `--no-deps`, cargo documents the crates in
///   no set order.
/// - A warning fails, as in CI's `doc` job.
fn rustdoc_build(
    root: &Path,
    workspace: &Workspace,
    dest: &Path,
    locked: bool,
) -> Result<Vec<String>, String> {
    let target = root.join(RUSTDOC_TARGET);
    for doc in doc_dirs(&target) {
        fs::remove_dir_all(&doc)
            .map_err(|err| format!("could not clear {}: {err}", doc.display()))?;
    }
    for package in doc_order(&workspace.packages)? {
        let mut command = Command::new(crate::workspace::cargo());
        command.args(["doc", "--no-deps", "--all-features", "--lib", "--package"]);
        command.arg(&package.name).arg("--target-dir").arg(&target);
        if locked {
            command.arg("--locked");
        }
        let output = command
            .env("RUSTDOCFLAGS", "-D warnings")
            .current_dir(root)
            .output()
            .map_err(|err| format!("could not run `cargo doc`: {err}"))?;
        if !output.status.success() {
            return Err(format!(
                "`cargo doc --package {}` failed ({}):\n{}",
                package.name,
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ));
        }
    }
    // `target/doc`, or `target/<triple>/doc` when a cargo config sets `build.target`.
    let doc = match doc_dirs(&target).as_slice() {
        [doc] => doc.clone(),
        found => {
            return Err(format!(
                "expected rustdoc's output in one directory under {}, found {found:?}",
                target.display()
            ));
        }
    };
    if dest.exists() {
        return Err(format!(
            "{} already exists; the API reference is copied into a fresh site",
            dest.display()
        ));
    }
    copy_dir(&doc, dest)?;
    // Rustdoc writes no page for the directory itself, and its help and settings pages link one.
    fs::write(dest.join("index.html"), API_INDEX)
        .map_err(|err| format!("could not write {}/index.html: {err}", dest.display()))?;
    let mut crates: Vec<String> = workspace
        .packages
        .iter()
        .filter_map(|package| package.lib.clone())
        .collect();
    crates.sort();
    Ok(crates)
}

/// The front page of [`API`]: it sends a reader to the guide's page that lists the crates.
const API_INDEX: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>FusionSpace HPR: the API reference</title>
<meta http-equiv="refresh" content="0; url=../api.html">
</head>
<body>
<p>The API reference starts at <a href="../api.html">its page in the guide</a>, which lists every
crate.</p>
</body>
</html>
"#;

/// The directories under `target` that hold rustdoc's output: `doc`, and `<triple>/doc` for a
/// build for a named target.
fn doc_dirs(target: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(target)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .flat_map(|path| {
            let own = path.file_name().is_some_and(|name| name == "doc");
            if own {
                vec![path]
            } else {
                vec![path.join("doc")]
            }
        })
        .filter(|path| path.is_dir())
        .collect();
    found.sort();
    found
}

/// The workspace's packages that have a library, each after the others it depends on, and
/// otherwise by name, so rustdoc can link from each to what it uses.
fn doc_order(packages: &[Package]) -> Result<Vec<&Package>, String> {
    let mut left: Vec<&Package> = packages.iter().filter(|p| p.lib.is_some()).collect();
    left.sort_by(|a, b| a.name.cmp(&b.name));
    let mut order: Vec<&Package> = Vec::new();
    while !left.is_empty() {
        let waits = |package: &Package| {
            package
                .dependencies
                .iter()
                .any(|dependency| left.iter().any(|other| &other.name == dependency))
        };
        let Some(at) = left.iter().position(|package| !waits(package)) else {
            let names: Vec<&str> = left.iter().map(|package| package.name.as_str()).collect();
            return Err(format!(
                "the libraries {names:?} depend on each other in a cycle"
            ));
        };
        order.push(left.remove(at));
    }
    Ok(order)
}

/// Copies the directory `from` to `to`, recursively, leaving out the `.lock` file cargo keeps in
/// `target/doc`.
fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|err| format!("could not create {}: {err}", to.display()))?;
    let entries =
        fs::read_dir(from).map_err(|err| format!("could not read {}: {err}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|err| format!("could not read {}: {err}", from.display()))?;
        let path = entry.path();
        let dest = to.join(entry.file_name());
        if path.is_dir() {
            copy_dir(&path, &dest)?;
        } else if entry.file_name() != ".lock" {
            fs::copy(&path, &dest)
                .map_err(|err| format!("could not copy {}: {err}", path.display()))?;
        }
    }
    Ok(())
}

/// What checking the pages found.
#[derive(Debug, Default)]
struct Report {
    /// Pages in the summary.
    pages: usize,
    /// Links and images on them.
    links: usize,
    /// Of those, links to the web outside this repository, which are not fetched.
    web: usize,
    /// One line each, `docs/<page>:<line>: <what is wrong>`.
    problems: Vec<String>,
    /// Each page of the summary with its number of `##` sections, its parts, for
    /// [`parts::part_counts`].
    sheets: Vec<(String, usize)>,
    /// Each page of the summary that doesn't open with how far to trust it, one line each as
    /// `problems`, from [`trust_opening`].
    openings: Vec<String>,
}

/// Checks the pages `docs/SUMMARY.md` lists, and the summary itself. Fails only when the summary
/// can't be read; everything else is a problem in the report.
fn check_sources(root: &Path) -> Result<Report, String> {
    let source = root.join(SOURCE);
    let summary = fs::read_to_string(source.join(SUMMARY))
        .map_err(|err| format!("could not read {SOURCE}/{SUMMARY}: {err}"))?;
    let mut report = Report::default();

    let mut names = vec![SUMMARY.to_owned()];
    for (line, dest) in read_page(&summary).links {
        match summary_entry(&dest) {
            Some(name) if names.contains(&name) => report.problems.push(format!(
                "{SOURCE}/{SUMMARY}:{line}: `{name}` is listed twice"
            )),
            Some(name) => names.push(name),
            None => report.problems.push(format!(
                "{SOURCE}/{SUMMARY}:{line}: `{dest}` is not a page: the summary lists `.md` files \
                 under `{SOURCE}/` by relative path, without a `#fragment`"
            )),
        }
    }
    report.pages = names.len() - 1;
    // The pages that hold the site's own rules can't leave the summary, and with it the checks.
    for required in [ACCURACY, RECORDS] {
        if source.join(required).is_file() && !names.iter().any(|name| name == required) {
            report.problems.push(format!(
                "{SOURCE}/{required}: not in {SOURCE}/{SUMMARY}, so the site doesn't show it"
            ));
        }
    }
    // The pages at the top of the site, which guide a reader and are not sources of numbers.
    let guides: BTreeSet<String> = names
        .iter()
        .filter(|name| parent(name).is_empty() && *name != SUMMARY)
        .cloned()
        .collect();
    for dir in COVERED {
        for file in markdown_files(&source.join(dir)) {
            let name = format!("{dir}/{file}");
            if !names.contains(&name) {
                report.problems.push(format!(
                    "{SOURCE}/{name}: not in {SOURCE}/{SUMMARY}, so the site doesn't show it"
                ));
            }
        }
    }

    let mut pages = BTreeMap::new();
    for name in &names {
        match fs::read_to_string(source.join(name)) {
            Ok(text) => {
                let mut page = read_page(&text);
                page.problems
                    .extend(page_rules(root, name, &text, &page.links, &guides));
                if name != SUMMARY {
                    let count = headings(&text, Some(HeadingLevel::H2)).len();
                    report.sheets.push((name.clone(), count));
                    if parent(name) != MODELS
                        && let Some((line, problem)) = trust_opening(&text)
                    {
                        report
                            .openings
                            .push(format!("{SOURCE}/{name}:{line}: {problem}"));
                    }
                }
                page.problems.sort_by_key(|(line, _)| *line);
                pages.insert(name.clone(), page);
            }
            Err(err) => report.problems.push(format!(
                "{SOURCE}/{name}: listed in {SOURCE}/{SUMMARY}, but can't be read: {err}"
            )),
        }
    }

    // The anchors of the other Markdown files that GitHub URLs point into, read once each.
    let mut others = BTreeMap::new();
    for (name, page) in &pages {
        for (line, problem) in &page.problems {
            report
                .problems
                .push(format!("{SOURCE}/{name}:{line}: {problem}"));
        }
        for (line, dest) in &page.links {
            report.links += 1;
            match check_link(root, &pages, &mut others, name, dest) {
                Ok(Reach::Web) => report.web += 1,
                Ok(Reach::Repository) => {}
                Err(why) => report
                    .problems
                    .push(format!("{SOURCE}/{name}:{line}: link `{dest}`: {why}")),
            }
        }
    }
    check_changelog(root, &pages, &mut others, &mut report);
    Ok(report)
}

/// Checks [`CHANGELOG`], if the workspace has one, as a page is checked: its labels must be links,
/// and each link must reach what it names. A release's notes are copied from it, where a relative
/// link would break, so it links a page by the site's address, [`SITE_URL`], and a file of the
/// repository by its GitHub URL, and a relative link is refused.
fn check_changelog(
    root: &Path,
    pages: &BTreeMap<String, Page>,
    others: &mut BTreeMap<String, BTreeSet<String>>,
    report: &mut Report,
) {
    let text = match fs::read_to_string(root.join(CHANGELOG)) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return,
        Err(err) => {
            report
                .problems
                .push(format!("{CHANGELOG}: can't be read: {err}"));
            return;
        }
    };
    let page = read_page(&text);
    for (line, problem) in &page.problems {
        report
            .problems
            .push(format!("{CHANGELOG}:{line}: {problem}"));
    }
    for (line, dest) in &page.links {
        report.links += 1;
        match changelog_link(root, pages, others, dest) {
            Ok(Reach::Web) => report.web += 1,
            Ok(Reach::Repository) => {}
            Err(why) => report
                .problems
                .push(format!("{CHANGELOG}:{line}: link `{dest}`: {why}")),
        }
    }
}

/// Checks one link of [`CHANGELOG`]. A link by the site's address names a page as `page.html`,
/// read as the page `page.md` of [`SOURCE`]. A link to the site or the repository written any other
/// way (`http://`, capitals, another path) would pass unchecked as a web link, so it is refused, as
/// is a link to one of the changelog's own headings, which breaks in a release's notes.
fn changelog_link(
    root: &Path,
    pages: &BTreeMap<String, Page>,
    others: &mut BTreeMap<String, BTreeSet<String>>,
    dest: &str,
) -> Result<Reach, String> {
    let lower = dest.to_ascii_lowercase();
    let address = ["https://", "http://", "//"]
        .iter()
        .find_map(|scheme| lower.strip_prefix(scheme))
        .unwrap_or(&lower);
    if SITE_HOSTS.iter().any(|host| address.starts_with(host)) && by_address(dest).is_none() {
        return Err(format!(
            "a link to the site is checked only when written by the site's address, {SITE_URL}..."
        ));
    }
    let repository = GITHUB.trim_start_matches("https://").trim_end_matches('/');
    if address.starts_with(repository) && under(dest, GITHUB).is_none() {
        return Err(format!(
            "a link to the repository is checked only when written by its URL, {GITHUB}..."
        ));
    }
    if let Some(rest) = by_address(dest) {
        let (path, fragment) = match rest.split_once('#') {
            Some((path, fragment)) => (path, Some(fragment)),
            None => (rest, None),
        };
        let path = path.split_once('?').map_or(path, |(path, _)| path);
        let name = path.strip_suffix(".html").unwrap_or_default();
        let plain = |segment: &str| !matches!(segment, "" | "." | "..") && !segment.contains('%');
        if name.is_empty() || name == "index" || !name.split('/').all(plain) {
            return Err(format!(
                "a link by the site's address names a page by its own name, as \
                 {SITE_URL}start-here.html"
            ));
        }
        if name.starts_with(&format!("{API}/")) {
            return Err(
                "the API reference is checked only in the built site: link the guide's page that \
                 links it"
                    .to_owned(),
            );
        }
        let page = match fragment {
            Some(fragment) => format!("{name}.md#{fragment}"),
            None => format!("{name}.md"),
        };
        return check_link(root, pages, others, "", &page);
    }
    if dest.starts_with('#') {
        return Err(format!(
            "a link to a heading of {CHANGELOG} breaks in a release's notes: link it by its GitHub \
             URL, {GITHUB}blob/main/{CHANGELOG}#..."
        ));
    }
    if dest.starts_with(GITHUB) || is_web(dest) {
        return check_link(root, pages, others, "", dest);
    }
    Err(format!(
        "a release's notes are copied from {CHANGELOG}, where a relative link breaks: link a page \
         by the site's address, {SITE_URL}..., and a file by its GitHub URL, {GITHUB}blob/main/..."
    ))
}

/// The page a summary entry names, relative to [`SOURCE`], if it names one.
fn summary_entry(dest: &str) -> Option<String> {
    if is_web(dest) || dest.starts_with('/') || dest.contains('#') || !dest.ends_with(".md") {
        return None;
    }
    join("", dest)
}

/// The `.md` files directly in `dir`, sorted; none if it doesn't exist.
fn markdown_files(dir: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.ends_with(".md"))
        .collect();
    names.sort();
    names
}

/// Where a link that passed its check goes.
#[derive(Debug, PartialEq)]
enum Reach {
    /// A page or file of this repository, checked against the working tree.
    Repository,
    /// The web outside this repository, not fetched.
    Web,
}

/// Checks one link on page `from` (relative to [`SOURCE`]). `pages` are the site's pages;
/// `others` caches the anchors of the other Markdown files a GitHub URL points into.
fn check_link(
    root: &Path,
    pages: &BTreeMap<String, Page>,
    others: &mut BTreeMap<String, BTreeSet<String>>,
    from: &str,
    dest: &str,
) -> Result<Reach, String> {
    if dest.is_empty() {
        return Err("empty destination".to_owned());
    }
    if let Some(rest) = dest.strip_prefix(GITHUB) {
        return on_main(root, Some(pages), others, rest).map(|checked| {
            if checked {
                Reach::Repository
            } else {
                Reach::Web
            }
        });
    }
    if is_web(dest) {
        return Ok(Reach::Web);
    }
    if dest.starts_with('/') {
        return Err(
            "an absolute path means different things on GitHub and on the site; use a relative \
             link"
                .to_owned(),
        );
    }
    let (path, fragment) = split_target(dest);
    let name = if path.is_empty() {
        from.to_owned()
    } else {
        join(parent(from), &path).ok_or_else(|| {
            format!(
                "leaves `{SOURCE}/`, which the site can't follow: link it by its GitHub URL, \
                 {GITHUB}blob/main/..."
            )
        })?
    };
    if name == SUMMARY {
        return Err(format!(
            "`{SOURCE}/{SUMMARY}` is the site's table of contents, which mdBook doesn't write as a \
             page"
        ));
    }
    // The API reference is rustdoc's output, which `cargo xtask site` builds into the site under
    // `api/`; the check of the built site follows these links (`check_html`).
    if name.starts_with(&format!("{API}/")) && name.ends_with(".html") {
        return Ok(Reach::Repository);
    }
    if let Some(page) = pages.get(&name) {
        return match fragment {
            Some(fragment) => has_anchor(&page.anchors, fragment, &format!("{SOURCE}/{name}"))
                .map(|()| Reach::Repository),
            None => Ok(Reach::Repository),
        };
    }
    let file = root.join(SOURCE).join(&name);
    if name.ends_with(".md") {
        return Err(if file.is_file() {
            format!(
                "`{SOURCE}/{name}` is not a page of the site ({SUMMARY} doesn't list it): link it \
                 by its GitHub URL, {GITHUB}blob/main/{SOURCE}/{name}"
            )
        } else {
            format!("no page `{SOURCE}/{name}`")
        });
    }
    if file.is_dir() {
        return Err(format!(
            "`{SOURCE}/{name}` is a directory, which has no page on the site"
        ));
    }
    if !file.is_file() {
        return Err(format!("no file `{SOURCE}/{name}`"));
    }
    if fragment.is_some() {
        return Err("only a page has anchors".to_owned());
    }
    Ok(Reach::Repository)
}

/// Checks a link into this repository, `rest` being what follows [`GITHUB`]. A file on `main` must
/// be in the working tree, and a fragment in a Markdown file must name one of its anchors; the
/// result is `true` once checked. Issues, pull requests and the like are on the web: `false`.
/// `pages`, the site's pages if read, and `others` hold the anchors of the files already read.
fn on_main(
    root: &Path,
    pages: Option<&BTreeMap<String, Page>>,
    others: &mut BTreeMap<String, BTreeSet<String>>,
    rest: &str,
) -> Result<bool, String> {
    let Some(target) = ON_MAIN.iter().find_map(|prefix| rest.strip_prefix(prefix)) else {
        return Ok(false);
    };
    let (path, fragment) = split_target(target);
    let path = path.trim_end_matches('/');
    if path.is_empty() || join("", path).as_deref() != Some(path) || !root.join(path).exists() {
        return Err(format!("no `{path}` in the repository"));
    }
    if let Some(fragment) = fragment
        && path.ends_with(".md")
    {
        let page = path
            .strip_prefix(SOURCE)
            .and_then(|name| name.strip_prefix('/'))
            .and_then(|name| pages?.get(name));
        let anchors = match page {
            Some(page) => &page.anchors,
            None => {
                if !others.contains_key(path) {
                    let text = fs::read_to_string(root.join(path))
                        .map_err(|err| format!("can't read `{path}`: {err}"))?;
                    others.insert(path.to_owned(), anchors_of(&text));
                }
                &others[path]
            }
        };
        has_anchor(anchors, fragment, path)?;
    }
    Ok(true)
}

/// Whether `anchors` (of the file `what`) has `fragment`, which may be percent-encoded.
fn has_anchor(anchors: &BTreeSet<String>, fragment: &str, what: &str) -> Result<(), String> {
    if anchors.contains(fragment) || anchors.contains(&percent_decode(fragment)) {
        Ok(())
    } else {
        Err(format!(
            "`{what}` has no heading or `<a id>` with the anchor `#{fragment}`"
        ))
    }
}

/// A link to another site: it names a scheme, or is protocol-relative.
fn is_web(dest: &str) -> bool {
    dest.contains("://") || dest.starts_with("//") || dest.starts_with("mailto:")
}

/// Splits `path?query#fragment` into the path, percent-decoded, and the fragment. The query
/// (`?plain=1`, `?raw=true`) is dropped, and an empty fragment is none.
fn split_target(dest: &str) -> (String, Option<&str>) {
    let (path, fragment) = match dest.split_once('#') {
        Some((path, fragment)) => (path, Some(fragment).filter(|f| !f.is_empty())),
        None => (dest, None),
    };
    let path = path.split_once('?').map_or(path, |(path, _)| path);
    (percent_decode(path), fragment)
}

/// The directory of a `/`-separated relative path: `physics` for `physics/aero.md`.
fn parent(name: &str) -> &str {
    name.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// Resolves the relative path `rel` against the directory `dir`, both `/`-separated, without
/// touching the filesystem. `None` if it climbs out of the root they are relative to.
fn join(dir: &str, rel: &str) -> Option<String> {
    let mut parts: Vec<&str> = dir.split('/').filter(|part| !part.is_empty()).collect();
    for part in rel.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    let mut joined = parts.join("/");
    if rel.ends_with('/') && !joined.is_empty() {
        joined.push('/');
    }
    Some(joined)
}

/// What the checks need from one Markdown file.
#[derive(Debug, Default)]
struct Page {
    /// The anchors of its headings, as GitHub derives them, and the `id`s of its `<a id="...">`
    /// elements, which label a table's rows.
    anchors: BTreeSet<String>,
    /// Its links and images, as (line, destination).
    links: Vec<(usize, String)>,
    /// What is wrong on the page itself, as (line, message): bare labels, math only GitHub
    /// renders, and references to link definitions that don't exist.
    problems: Vec<(usize, String)>,
}

const MATH: &str = "GitHub renders this math and the site doesn't: write it as `$…$` in a \
                    sentence or `$$…$$` on its own, which the site typesets (ADR-264)";

/// Reads a page: its anchors, its links and images, and what is wrong on it by itself.
fn read_page(text: &str) -> Page {
    let line = line_index(text);
    let mut page = Page::default();
    let mut undefined = Vec::new();
    let mut headings = Vec::new();
    {
        // `[text][ref]` and `[ref][]` are meant as links. `[ref]` alone may be a citation key such
        // as `[NGA]`, which GitHub and the site both show as text.
        let callback = |link: BrokenLink<'_>| {
            if matches!(
                link.link_type,
                LinkType::Reference
                    | LinkType::ReferenceUnknown
                    | LinkType::Collapsed
                    | LinkType::CollapsedUnknown
            ) {
                undefined.push((link.span.start, link.reference.to_string()));
            }
            None
        };
        let parser = Parser::new_with_broken_link_callback(text, options(), Some(callback));
        // A label belongs in a link's text. An image's alt text is read like prose.
        let mut in_link = 0usize;
        let mut in_code_block = false;
        let mut heading: Option<String> = None;
        // Consecutive text outside links is scanned as one, however the parser splits it.
        let mut prose = String::new();
        let mut prose_at = 0;
        for (event, range) in parser.into_offset_iter() {
            let is_prose = matches!(event, Event::Text(_)) && in_link == 0 && !in_code_block;
            // GitHub's other inline math: a dollar sign right before a code span, `` $`x^2`$ ``.
            let dollar_code = matches!(event, Event::Code(_)) && prose.ends_with('$');
            if !is_prose && !prose.is_empty() {
                scan(&prose, line(prose_at), &mut page.problems);
                prose.clear();
            }
            // With math on, the parser may read `` $`x^2`$ `` as math whose text is a code span.
            let math_code = matches!(&event, Event::InlineMath(m) if m.starts_with('`'));
            if dollar_code || math_code {
                page.problems.push((line(range.start), MATH.to_owned()));
            }
            match event {
                Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    ..
                }) => {
                    if heading.is_some() {
                        page.problems
                            .push((line(range.start), HEADING_LINK.to_owned()));
                    }
                    // An email autolink's destination is the bare address.
                    let dest = if matches!(link_type, LinkType::Email) {
                        format!("mailto:{dest_url}")
                    } else {
                        dest_url.into_string()
                    };
                    page.links.push((line(range.start), dest));
                    in_link += 1;
                }
                Event::End(TagEnd::Link) => in_link = in_link.saturating_sub(1),
                Event::Start(Tag::Image { dest_url, .. }) => {
                    page.links.push((line(range.start), dest_url.into_string()));
                }
                Event::Start(Tag::CodeBlock(kind)) => {
                    in_code_block = true;
                    if let CodeBlockKind::Fenced(info) = kind
                        && info.split_whitespace().next() == Some("math")
                    {
                        page.problems.push((line(range.start), MATH.to_owned()));
                    }
                }
                Event::End(TagEnd::CodeBlock) => in_code_block = false,
                Event::Start(Tag::Heading { .. }) => heading = Some(String::new()),
                Event::End(TagEnd::Heading(_)) => headings.extend(heading.take()),
                Event::Text(text) => {
                    if let Some(heading) = heading.as_mut() {
                        heading.push_str(&text);
                    }
                    if is_prose {
                        if prose.is_empty() {
                            prose_at = range.start;
                        }
                        prose.push_str(&text);
                    }
                }
                Event::Code(code) => {
                    if let Some(heading) = heading.as_mut() {
                        heading.push_str(&code);
                    }
                    if in_link == 0 {
                        scan_labels(&code, line(range.start), &mut page.problems);
                    }
                }
                // Raw HTML shows its text too, and a label there is as bare as anywhere.
                Event::Html(html) | Event::InlineHtml(html) if in_link == 0 => {
                    scan_labels(&visible_text(&html), line(range.start), &mut page.problems);
                }
                _ => {}
            }
        }
        if !prose.is_empty() {
            scan(&prose, line(prose_at), &mut page.problems);
        }
    }
    for (at, reference) in undefined {
        page.problems.push((
            line(at),
            format!("`[{reference}]` is used as a link, and no `[{reference}]: ...` defines it"),
        ));
    }
    page.problems.sort_by_key(|(line, _)| *line);
    page.anchors = anchors(headings);
    page.anchors.extend(raw_html_ids(text));
    page
}

/// The READMEs held to [`word_rules`]: the project's, which every published crate shows, and
/// the Python package's.
const READMES: [&str; 2] = ["README.md", "crates/hpr-py/README.md"];

/// The problems [`word_rules`] finds in the [`READMES`] of the repository at `root`, as
/// `file:line: message`; a README that can't be read is one.
fn check_readmes(root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    for readme in READMES {
        match fs::read_to_string(root.join(readme)) {
            Ok(text) => problems.extend(
                word_rules(&text, words::Renderer::GitHub)
                    .into_iter()
                    // The site's pages are joined when they are built; the READMEs, shown as
                    // written, hold the no-break space in their source.
                    .chain(joins::readme_splits(&text, words::Renderer::GitHub))
                    .map(|(line, problem)| format!("{readme}:{line}: {problem}")),
            ),
            Err(err) => problems.push(format!("{readme}: can't be read: {err}")),
        }
    }
    problems
}

/// The writing rules every page of the site and the [`READMES`] keep (#476, ADR-295), as (line,
/// message), as `renderer` shows the text: no en dash joining two words, no note or table cell
/// over [`words::MOST_WORDS`] words, a label and a unit over each column of numbers, no figure of
/// four or more digits ungrouped, no ISO date in prose, and each role's name spelled out where
/// it is first used (#1681).
fn word_rules(text: &str, renderer: words::Renderer) -> Vec<(usize, String)> {
    let mut problems = words::joined_words(text, renderer);
    problems.extend(words::unspelled_roles(text, renderer));
    problems.extend(words::long_blocks(text, renderer));
    problems.extend(numbers::number_heads(text));
    problems.extend(figures::ungrouped_figures(text, renderer));
    problems.extend(figures::prose_dates(text, renderer));
    problems
}

const HEADING_LINK: &str = "a link inside a heading: mdBook already makes each heading a link, and \
                            a link inside a link is invalid HTML; move it to the text below";

/// The rules beyond [`read_page`]'s, as (line, message): every page's quotes and, but on
/// [`RECORDS`], its [`trust_notes`]; then those only some pages follow: a model page opens with
/// *In short*;
/// [`ACCURACY`] traces its numbers, names every case of the report and links every model page;
/// [`RECORDS`] links every decision and every phase of the roadmap. `links` are the page's, and
/// `guides` the pages of the site at the top of [`SOURCE`], which are not sources of numbers.
fn page_rules(
    root: &Path,
    name: &str,
    text: &str,
    links: &[(usize, String)],
    guides: &BTreeSet<String>,
) -> Vec<(usize, String)> {
    let mut problems = quotes(root, text);
    // The records page quotes milestones' and decisions' titles as the roadmap and the records
    // write them, which may name the note.
    if name != RECORDS {
        problems.extend(trust_notes(text));
    }
    // Heights, distances, sizes and speeds with their US units in brackets (#400).
    problems.extend(units::si_alone(text));
    // Minus signs, and columns of numbers right-aligned (#386).
    problems.extend(numbers::minus_signs(text));
    problems.extend(numbers::number_columns(text));
    problems.extend(word_rules(text, words::Renderer::Site));
    if parent(name) == MODELS {
        problems.extend(in_short(text));
        // Each number *In short* quotes is in the rest of the page, or in a file its item links.
        if let Some(span) = in_short_span(text) {
            let rest = format!("{}{}", &text[..span.start], &text[span.end..]);
            problems.extend(untraced_numbers(
                root,
                name,
                text,
                Traced::Span(span),
                guides,
                // A converted figure's US units are not a source: the SI figure is.
                &quoted(&units::without_conversions(&rest)),
                "the rest of this page, or in a file this item links to",
            ));
        }
    }
    // A paragraph, list item or table row of a page that sums the results up, linking the report,
    // quotes it: each number it quotes is there, or in another file it links (#298).
    if CITING.contains(&name) {
        problems.extend(untraced_numbers(
            root,
            name,
            text,
            Traced::Citing(REPORT),
            guides,
            &[],
            "the report or another file that this paragraph, list item or table row links to",
        ));
    }
    let linked: BTreeSet<(String, Option<String>)> = links
        .iter()
        .filter_map(|(_, dest)| repository_file(name, dest))
        .collect();
    if name == ACCURACY {
        let (results, shown) = match fs::read_to_string(root.join(REPORT)) {
            Ok(report) => results_tables(text, &report),
            Err(err) => (vec![(1, format!("can't read {REPORT}: {err}"))], Vec::new()),
        };
        // A results table's cell rounded from the report is traced by the check of its case
        // and metric, which allows the rounding, not by a quote of the report's digits. Its
        // digits then count as traced anywhere on the page, as a quoted file's do.
        problems.extend(untraced_numbers(
            root,
            name,
            text,
            Traced::Page,
            guides,
            &quoted(&shown.join(" ")),
            "a file that this paragraph, list item or table row links to",
        ));
        problems.extend(results);
        for file in markdown_files(&root.join(SOURCE).join(MODELS)) {
            let model = format!("{SOURCE}/{MODELS}/{file}");
            if !linked.iter().any(|(path, _)| *path == model) {
                problems.push((
                    1,
                    format!("no link to the model page `{model}`, whose checks this page gives"),
                ));
            }
        }
    }
    if name == RECORDS {
        let mut roadmap = None;
        for (file, prefix) in INDEXED {
            let indexed = match fs::read_to_string(root.join(file)) {
                Ok(indexed) => indexed,
                Err(err) => {
                    problems.push((1, format!("can't read {file}: {err}")));
                    continue;
                }
            };
            for heading in headings(&indexed, Some(HeadingLevel::H2)) {
                let anchor = slug(&heading);
                if heading.starts_with(prefix)
                    && !linked.contains(&(file.to_owned(), Some(anchor.clone())))
                {
                    problems.push((
                        1,
                        format!(
                            "no link to `{heading}` in {file}: link it as \
                             {GITHUB}blob/main/{file}#{anchor}"
                        ),
                    ));
                }
            }
            if file == ROADMAP {
                roadmap = Some(indexed);
            }
        }
        match crate::records::read_adrs(&root.join(crate::records::DECISIONS_DIR)) {
            Ok(adrs) => {
                for adr in adrs {
                    let file = format!("{}/{}", crate::records::DECISIONS_DIR, adr.file);
                    if !linked.contains(&(file.clone(), None)) {
                        problems.push((
                            1,
                            format!(
                                "no link to `{}`: link it as {GITHUB}blob/main/{file}",
                                adr.id
                            ),
                        ));
                    }
                }
            }
            Err(err) => problems.push((1, err)),
        }
        // A roadmap that can't be read is reported above. Done milestones are in its archive.
        if let Some(roadmap) = roadmap {
            let archive =
                fs::read_to_string(root.join(crate::roadmap::ARCHIVE)).unwrap_or_default();
            problems.extend(milestone_rows(text, &format!("{roadmap}\n{archive}")));
        }
    }
    problems
}

/// The words a trust note opens with, in bold: the one place on a page the label "How far to
/// trust" may appear (#379).
const TRUST_LABEL: &str = "How far to trust it.";

/// What a trust note looks like, for the messages of [`trust_notes`].
const TRUST_SHAPE: &str = "a trust note is a quote block whose first paragraph opens with exactly \
                           `**How far to trust it.**`, then says what kind of figure it is, what \
                           it was checked against, with numbers, and what to rely on instead \
                           (docs/writing.md)";

/// Where a page's trust notes leave their one shape, as (line, message). The design's writing
/// rules (`principles.md` §3, `writing.md`'s *How far to trust it*) give every result someone
/// might fly on a short note in one fixed shape: a quote block whose first paragraph opens with
/// the bold label [`TRUST_LABEL`], then three parts in order: what kind of figure it is, what it
/// was checked against with numbers, and what to rely on instead. The label "How far to trust"
/// fails anywhere else:
///
/// - in bold, in any letter case, as other words (`**How far to trust the margin.**`) or in
///   another place (a paragraph outside a quote block, or later in one);
/// - as the start of a heading, which says what its section covers instead;
/// - in plain text or a link's text, capitalized as a label is. Lower case reads as prose ("how
///   far to trust each result").
///
/// A quote block that opens with a bold sentence saying "not validated" fails too: it is the
/// note's older shape. Code, fenced or inline, and raw HTML are exempt: they quote programs and
/// output as written. Text is read a block at a time, as it renders: a line break is a space,
/// and emphasis doesn't split a block's words.
///
/// The check holds the label, its place, headings and the "not validated" opener; it doesn't
/// read the note's three parts, which a reviewer checks.
fn trust_notes(text: &str) -> Vec<(usize, String)> {
    let line = line_index(text);
    let mut problems = Vec::new();
    let is_label = |words: &str| {
        words
            .trim_start()
            .to_lowercase()
            .starts_with("how far to trust")
    };
    // A quote block has started, and no block in it yet.
    let mut quote_opens = false;
    // The event just read opened the first paragraph of a quote block, so the next one, the
    // paragraph's first inline, may be the note's label.
    let mut note_slot = false;
    // The bold text being read: where it starts, whether it opens a quote block's first
    // paragraph, and its words. Bold inside bold reads into the outermost.
    let mut strong: Option<(usize, bool, String)> = None;
    let mut strong_depth = 0usize;
    let mut heading: Option<(usize, String)> = None;
    let mut in_code_block = false;
    // The text of the block being read (a paragraph, a list item's, a table cell's), however
    // line breaks and emphasis split it.
    let mut block = BlockText::default();
    for (event, range) in Parser::new_ext(text, options()).into_offset_iter() {
        let opens_note = std::mem::take(&mut note_slot);
        // A block starts or ends: the text read so far is whole.
        let block_edge = match &event {
            Event::Start(tag) => !inline_tag(&tag.to_end()),
            Event::End(tag) => !inline_tag(tag),
            _ => false,
        };
        if block_edge {
            for at in std::mem::take(&mut block).plain_labels() {
                problems.push((
                    line(at),
                    format!("the label \"How far to trust\" in plain text: {TRUST_SHAPE}"),
                ));
            }
        }
        let in_block = heading.is_none() && !in_code_block;
        match event {
            Event::Start(Tag::BlockQuote(_)) => quote_opens = true,
            Event::Start(Tag::Paragraph) => note_slot = std::mem::take(&mut quote_opens),
            Event::Start(Tag::CodeBlock(_)) => {
                quote_opens = false;
                in_code_block = true;
            }
            Event::End(TagEnd::CodeBlock) => in_code_block = false,
            Event::Start(Tag::Heading { .. }) => {
                quote_opens = false;
                heading = Some((range.start, String::new()));
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((at, words)) = heading.take()
                    && is_label(&words)
                {
                    problems.push((
                        line(at),
                        format!(
                            "the heading \"{}\" opens with the trust note's label: name what the \
                             section covers, such as \"Accuracy of the margin\"; {TRUST_SHAPE}",
                            words.trim()
                        ),
                    ));
                }
            }
            Event::Start(Tag::Strong) => {
                strong_depth += 1;
                if strong_depth == 1 {
                    strong = Some((range.start, opens_note, String::new()));
                    if in_block {
                        block.bold_from = Some(block.text.len());
                    }
                }
            }
            Event::End(TagEnd::Strong) => {
                strong_depth = strong_depth.saturating_sub(1);
                if strong_depth == 0
                    && let Some((at, opens, words)) = strong.take()
                {
                    if let Some(from) = block.bold_from.take() {
                        block.bold.push((from, block.text.len()));
                    }
                    if opens && words.to_lowercase().contains("not validated") {
                        problems.push((
                            line(at),
                            format!(
                                "a quote block opens with \"{}\": write it as a trust note; \
                                 {TRUST_SHAPE}",
                                words.trim()
                            ),
                        ));
                    } else if is_label(&words) && !(opens && words == TRUST_LABEL) {
                        problems.push((
                            line(at),
                            format!(
                                "the bold label \"{}\" outside a trust note's opening: \
                                 {TRUST_SHAPE}",
                                words.trim()
                            ),
                        ));
                    }
                }
            }
            // A line break inside a paragraph is a space between its words.
            Event::Text(_) | Event::Code(_) | Event::SoftBreak | Event::HardBreak => {
                let words: &str = match &event {
                    Event::Text(words) | Event::Code(words) => words,
                    _ => " ",
                };
                if let Some((_, _, bold)) = strong.as_mut() {
                    push_words(bold, words);
                }
                if let Some((_, title)) = heading.as_mut() {
                    push_words(title, words);
                }
                if in_block {
                    // Inline code inside bold or a heading is part of what it says; on its own
                    // it quotes code, is exempt, and joins no words around it.
                    let words = if matches!(event, Event::Code(_)) && strong.is_none() {
                        CODE_GAP
                    } else {
                        words
                    };
                    block.chunks.push((block.text.len(), range.start));
                    push_words(&mut block.text, words);
                }
            }
            // Raw HTML quotes markup as written, and joins no words around it.
            Event::InlineHtml(_) | Event::InlineMath(_) | Event::DisplayMath(_) if in_block => {
                push_words(&mut block.text, CODE_GAP);
            }
            // Any other block opens the quote block instead of a paragraph.
            Event::Start(_) => quote_opens = false,
            _ => {}
        }
    }
    for at in block.plain_labels() {
        problems.push((
            line(at),
            format!("the label \"How far to trust\" in plain text: {TRUST_SHAPE}"),
        ));
    }
    // A block's plain labels come after its bold ones; the page's order is the lines'.
    problems.sort_by_key(|(at, _)| *at);
    problems
}

/// What stands for a code span or raw HTML in a block's text for [`trust_notes`]: no words, and
/// not a space, so the words on either side don't join into a label.
const CODE_GAP: &str = "\u{1}";

/// Appends `words` to `text` with each run of white space, a line break's included, as one space
/// and none at the start, so wrapped text reads as it renders.
fn push_words(text: &mut String, words: &str) {
    for c in words.chars() {
        if !c.is_whitespace() {
            text.push(c);
        } else if !text.is_empty() && !text.ends_with(' ') {
            text.push(' ');
        }
    }
}

/// Whether a tag is an inline one, inside a block's text, rather than a block.
fn inline_tag(tag: &TagEnd) -> bool {
    matches!(
        tag,
        TagEnd::Emphasis
            | TagEnd::Strong
            | TagEnd::Strikethrough
            | TagEnd::Superscript
            | TagEnd::Subscript
            | TagEnd::Link
            | TagEnd::Image
    )
}

/// The text of one block for [`trust_notes`], bold and emphasis included, white space as
/// [`push_words`] leaves it.
#[derive(Default)]
struct BlockText {
    text: String,
    /// The bold runs in `text`, as byte ranges; [`trust_notes`] reads their words as bold.
    bold: Vec<(usize, usize)>,
    /// Where the bold run being read starts in `text`.
    bold_from: Option<usize>,
    /// Where each piece of `text` starts, in `text` and in the page.
    chunks: Vec<(usize, usize)>,
}

impl BlockText {
    /// The page offsets of each "How far to trust" in the block not wholly inside bold, which
    /// [`trust_notes`] reports as bold.
    fn plain_labels(&self) -> Vec<usize> {
        const LABEL: &str = "How far to trust";
        self.text
            .match_indices(LABEL)
            .filter(|(at, _)| {
                !self
                    .bold
                    .iter()
                    .any(|&(from, to)| from <= *at && at + LABEL.len() <= to)
            })
            .map(|(at, _)| {
                self.chunks
                    .iter()
                    .rev()
                    .find(|(start, _)| *start <= at)
                    .map_or(0, |&(_, page)| page)
            })
            .collect()
    }
}

/// What a line of the roadmap says about a milestone.
enum MilestoneLine {
    /// A milestone or increment: its id and status.
    Read(String, &'static str),
    /// A task-list item whose bold text opens with `M` and a digit, which can't be read.
    Unreadable,
}

/// Reads a line of the roadmap: a task-list item (`-`, `*`, `+` or `1.`, then a box) whose bold
/// text opens with the milestone's id, `- [x] **M1.1 Core math.**` or
/// `- [ ] [blocked] **M0.4d Publish.**`. `None` for any other line.
fn milestone_line(line: &str) -> Option<MilestoneLine> {
    let item = line.trim_start();
    let item = item.strip_prefix(['-', '*', '+']).or_else(|| {
        let rest = item.trim_start_matches(|c: char| c.is_ascii_digit());
        (rest.len() < item.len())
            .then_some(rest)?
            .strip_prefix(['.', ')'])
    })?;
    let (mark, rest) = item.trim_start().strip_prefix('[')?.split_once(']')?;
    let rest = rest.trim_start();
    let (blocked, rest) = match rest.strip_prefix("[blocked]") {
        Some(rest) => (true, rest.trim_start()),
        None => (false, rest),
    };
    let bold = rest.strip_prefix("**")?;
    if !bold
        .strip_prefix('M')
        .is_some_and(|after| after.starts_with(|c: char| c.is_ascii_digit()))
    {
        return None;
    }
    let id = bold.split_whitespace().next().unwrap_or_default();
    let status = match (mark, blocked) {
        ("x" | "X", _) => "done",
        (" ", true) => "blocked",
        (" ", false) => "not yet done",
        _ => return Some(MilestoneLine::Unreadable),
    };
    Some(if is_milestone_id(id) {
        MilestoneLine::Read(id.to_owned(), status)
    } else {
        MilestoneLine::Unreadable
    })
}

/// Whether the site reads `line` as a milestone line, readable or not ([`milestone_line`]). The
/// roadmap's own parser is stricter, and refuses a line this accepts and it doesn't
/// (`crate::roadmap::parse`), so the two can't disagree on what is a milestone.
pub(crate) fn reads_as_milestone(line: &str) -> bool {
    milestone_line(line).is_some()
}

/// The milestones and increments of the roadmap, in order, as (id, status): `done` once checked
/// off, `blocked` when marked so, and `not yet done` otherwise ([`milestone_line`]).
fn roadmap_milestones(roadmap: &str) -> Vec<(String, &'static str)> {
    roadmap
        .lines()
        .filter_map(|line| match milestone_line(line)? {
            MilestoneLine::Read(id, status) => Some((id, status)),
            MilestoneLine::Unreadable => None,
        })
        .collect()
}

/// The roadmap's lines that look like a milestone and can't be read, as (line, text): an id
/// [`is_milestone_id`] doesn't accept (`**M1.11** Foo`, `**M1.11: Foo**`), or a mark other than
/// `x`, `X` or a space. Each would need no row, so each is a problem.
fn unreadable_milestones(roadmap: &str) -> Vec<(usize, String)> {
    roadmap
        .lines()
        .enumerate()
        .filter(|(_, line)| matches!(milestone_line(line), Some(MilestoneLine::Unreadable)))
        .map(|(index, line)| (index + 1, line.trim().to_owned()))
        .collect()
}

/// Whether `id` is a milestone's: `M`, a number, a dot, a number, and an increment's letter and
/// number if any (`M1.10`, `M2.1b2`).
fn is_milestone_id(id: &str) -> bool {
    let Some((topic, rest)) = id.strip_prefix('M').and_then(|rest| rest.split_once('.')) else {
        return false;
    };
    let number = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
    // After the place, an increment is a letter and perhaps a number.
    let increment = rest.trim_start_matches(|c: char| c.is_ascii_digit());
    let after_letter = increment.strip_prefix(|c: char| c.is_ascii_lowercase());
    number(topic)
        && increment.len() < rest.len()
        && match after_letter {
            None => increment.is_empty(),
            Some(after) => after.is_empty() || number(after),
        }
}

/// The anchor of a milestone's row in [`RECORDS`]: its id in lower case, the dot a hyphen.
pub(crate) fn milestone_anchor(id: &str) -> String {
    id.to_lowercase().replace('.', "-")
}

/// Holds [`RECORDS`]'s table of milestones to the roadmap, as (line, message). A row opens with
/// `| <a id="<anchor>"></a>[<id>]...` and ends with the status; rows whose label is not a
/// milestone id, such as the Loft lessons', are someone else's.
fn milestone_rows(text: &str, roadmap: &str) -> Vec<(usize, String)> {
    let expected = roadmap_milestones(roadmap);
    let mut problems: Vec<(usize, String)> = unreadable_milestones(roadmap)
        .into_iter()
        .map(|(at, line)| {
            (
                1,
                format!(
                    "{ROADMAP}:{at} has `{line}`, which reads like a milestone and isn't one: \
                     write it `- [ ] **M<topic>.<place> Title.**`, with `x` in the box once it is \
                     done"
                ),
            )
        })
        .collect();
    let mut rows = BTreeSet::new();
    for (index, line) in text.lines().enumerate() {
        let Some(row) = line.strip_prefix("| <a id=\"") else {
            continue;
        };
        let Some((anchor, rest)) = row.split_once('"') else {
            continue;
        };
        let Some(id) = rest
            .split_once('[')
            .and_then(|(_, label)| label.split_once(']'))
            .map(|(id, _)| id)
            .filter(|id| is_milestone_id(id))
        else {
            continue;
        };
        let at = index + 1;
        let status = line.trim_end().trim_end_matches('|').rsplit('|').next();
        let status = status.map_or("", str::trim);
        match expected.iter().find(|(milestone, _)| milestone == id) {
            None => problems.push((at, format!("`{id}` is not a milestone of {ROADMAP}"))),
            Some((_, want)) if *want != status => problems.push((
                at,
                format!("`{id}` is {want} in {ROADMAP}, and its row says `{status}`"),
            )),
            Some(_) => {}
        }
        let want = milestone_anchor(id);
        if anchor != want {
            problems.push((
                at,
                format!("`{id}`'s row is anchored `#{anchor}`: anchor it `#{want}`"),
            ));
        }
        if !rows.insert(id.to_owned()) {
            problems.push((at, format!("`{id}` has two rows")));
        }
    }
    for (id, status) in &expected {
        if !rows.contains(id) {
            problems.push((
                1,
                format!(
                    "`{id}`, {status} in {ROADMAP}, has no row in the table of milestones: add \
                     `| <a id=\"{}\"></a>[{id}][phase-N] | what it covers | {status} |`",
                    milestone_anchor(id)
                ),
            ));
        }
    }
    problems
}

/// What opens the comment that marks a quote: `<!-- quote: <path> -->`.
const QUOTE: &str = "quote:";

/// Each fenced code block marked as a quote, by a `<!-- quote: <path> -->` comment on its own
/// right above it, must be that file of the repository, `path` relative to the workspace root, line
/// for line. A comment that mentions `quote:` and isn't such a marker fails too, so a mistyped
/// marker can't leave its block unchecked. Problems as (line of the marker, message).
fn quotes(root: &Path, text: &str) -> Vec<(usize, String)> {
    let line = line_index(text);
    let mut problems = Vec::new();
    let unused = |at: usize, path: &str| {
        (
            at,
            format!(
                "`<!-- {QUOTE} {path} -->` marks the block right after it as a quote of that \
                 file, and no fenced code block follows it"
            ),
        )
    };
    let malformed = |at: usize| {
        (
            at,
            format!(
                "this looks like a quote marker, and isn't one: a marker is a comment \
                 `<!-- {QUOTE} <path> -->` on its own, right above a fenced code block"
            ),
        )
    };
    // The quote a marker is waiting to see, then the one being read, as (line, path, text).
    let mut marked: Option<(usize, String)> = None;
    let mut quoting: Option<(usize, String, String)> = None;
    // An HTML block's text, which the parser hands over a line at a time, and its first line.
    let mut html: Option<(usize, String)> = None;
    for (event, range) in Parser::new_ext(text, options()).into_offset_iter() {
        match event {
            Event::Start(Tag::HtmlBlock) => html = Some((line(range.start), String::new())),
            Event::Html(part) if html.is_some() => {
                if let Some((_, block)) = html.as_mut() {
                    block.push_str(&part);
                }
            }
            Event::End(TagEnd::HtmlBlock) => {
                // Any HTML between a marker and its block parts them.
                if let Some((at, path)) = marked.take() {
                    problems.push(unused(at, &path));
                }
                if let Some((at, block)) = html.take() {
                    match quote_marker(&block) {
                        Some(path) => marked = Some((at, path)),
                        None if mentions_quote(&block) => problems.push(malformed(at)),
                        None => {}
                    }
                }
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(_))) if marked.is_some() => {
                quoting = marked.take().map(|(at, path)| (at, path, String::new()));
            }
            Event::Text(code) if quoting.is_some() => {
                if let Some((_, _, quoted)) = quoting.as_mut() {
                    quoted.push_str(&code);
                }
            }
            Event::End(TagEnd::CodeBlock) if quoting.is_some() => {
                if let Some((at, path, quoted)) = quoting.take()
                    && let Err(why) = quote_matches(root, &path, &quoted)
                {
                    problems.push((at, why));
                }
            }
            other => {
                if let Some((at, path)) = marked.take() {
                    problems.push(unused(at, &path));
                }
                // A marker inside a paragraph is inline HTML, and marks nothing.
                if let Event::InlineHtml(inline) | Event::Html(inline) = other
                    && mentions_quote(&inline)
                {
                    problems.push(malformed(line(range.start)));
                }
            }
        }
    }
    if let Some((at, path)) = marked {
        problems.push(unused(at, &path));
    }
    problems
}

/// The path an HTML block names, if the block is only a quote marker, `<!-- quote: <path> -->`,
/// on one line or several.
fn quote_marker(block: &str) -> Option<String> {
    let path = block
        .trim()
        .strip_prefix("<!--")?
        .strip_suffix("-->")?
        .trim()
        .strip_prefix(QUOTE)?
        .trim();
    Some(path.to_owned())
}

/// Whether HTML holds a comment that mentions `quote:`, in any case.
fn mentions_quote(html: &str) -> bool {
    let html = html.to_ascii_lowercase();
    html.contains("<!--") && html.contains(QUOTE)
}

/// Whether `quoted` is the file `path` of the repository, line for line (a `\r\n` reads as `\n`).
fn quote_matches(root: &Path, path: &str, quoted: &str) -> Result<(), String> {
    let Some(file) = join("", path).filter(|file| !file.is_empty() && !path.starts_with('/'))
    else {
        return Err(format!(
            "`{path}` is not a file of the repository: a quote names one by its path from the \
             workspace root"
        ));
    };
    let text = fs::read_to_string(root.join(&file))
        .map_err(|err| format!("the quote of `{file}` can't be checked: {err}"))?;
    let (text, quoted) = (text.replace("\r\n", "\n"), quoted.replace("\r\n", "\n"));
    if text == quoted {
        return Ok(());
    }
    let (ours, theirs): (Vec<&str>, Vec<&str>) = (quoted.lines().collect(), text.lines().collect());
    let Some(n) = (0..ours.len().max(theirs.len())).find(|&n| ours.get(n) != theirs.get(n)) else {
        return Err(format!(
            "the quote of `{file}` differs from it only in its final newline; a fenced code block \
             ends with one, so the file must too"
        ));
    };
    let shown = |line: Option<&&str>| line.map_or("nothing".to_owned(), |line| format!("`{line}`"));
    Err(format!(
        "the quote of `{file}` differs from it at its line {}: the page has {}, the file {}; copy \
         the file into the block again",
        n + 1,
        shown(ours.get(n)),
        shown(theirs.get(n)),
    ))
}

/// The file of the repository a link on page `from` reaches, relative to the workspace root, and
/// its fragment: a page or file under [`SOURCE`] by a relative link, or anything by its GitHub
/// URL. `None` for the web and for links that reach nothing.
fn repository_file(from: &str, dest: &str) -> Option<(String, Option<String>)> {
    let (path, fragment) = if let Some(rest) = dest.strip_prefix(GITHUB) {
        let target = ON_MAIN
            .iter()
            .find_map(|prefix| rest.strip_prefix(prefix))?;
        let (path, fragment) = split_target(target);
        (join("", &path)?, fragment)
    } else if is_web(dest) || dest.starts_with('/') {
        return None;
    } else {
        let (path, fragment) = split_target(dest);
        let name = if path.is_empty() {
            from.to_owned()
        } else {
            join(parent(from), &path)?
        };
        (format!("{SOURCE}/{name}"), fragment)
    };
    Some((path, fragment.map(percent_decode)))
}

/// A cell of a Markdown table: its text, the code spans in it, its text outside code and math
/// (a space where each was), and its Markdown as written.
#[derive(Debug, Default)]
struct Cell {
    text: String,
    code: Vec<String>,
    prose: String,
    source: String,
}

/// A Markdown table: its first line, its columns' alignments, its header's cells, and each row's
/// line and cells.
#[derive(Debug, Default)]
struct Table {
    line: usize,
    alignments: Vec<Alignment>,
    header: Vec<Cell>,
    rows: Vec<(usize, Vec<Cell>)>,
}

/// The tables of a Markdown file, in order.
fn tables(text: &str) -> Vec<Table> {
    let line = line_index(text);
    let mut found: Vec<Table> = Vec::new();
    // The cells of the header or row being read, and where it starts.
    let mut row: Option<(usize, Vec<Cell>)> = None;
    for (event, range) in Parser::new_ext(text, options()).into_offset_iter() {
        match event {
            Event::Start(Tag::Table(alignments)) => found.push(Table {
                line: line(range.start),
                alignments,
                ..Table::default()
            }),
            Event::Start(Tag::TableHead | Tag::TableRow) => row = Some((range.start, Vec::new())),
            Event::End(TagEnd::TableHead) => {
                if let (Some(table), Some((_, cells))) = (found.last_mut(), row.take()) {
                    table.header = cells;
                }
            }
            Event::End(TagEnd::TableRow) => {
                if let (Some(table), Some((at, cells))) = (found.last_mut(), row.take()) {
                    table.rows.push((line(at), cells));
                }
            }
            Event::Start(Tag::TableCell) => {
                if let Some((_, cells)) = row.as_mut() {
                    cells.push(Cell {
                        source: text[range].to_owned(),
                        ..Cell::default()
                    });
                }
            }
            Event::Text(words) => {
                if let Some(cell) = row.as_mut().and_then(|(_, cells)| cells.last_mut()) {
                    cell.text.push_str(&words);
                    cell.prose.push_str(&words);
                }
            }
            Event::Code(code) => {
                if let Some(cell) = row.as_mut().and_then(|(_, cells)| cells.last_mut()) {
                    cell.text.push_str(&code);
                    cell.prose.push(' ');
                    cell.code.push(code.into_string());
                }
            }
            Event::InlineMath(_) => {
                if let Some(cell) = row.as_mut().and_then(|(_, cells)| cells.last_mut()) {
                    cell.prose.push(' ');
                }
            }
            _ => {}
        }
    }
    found
}

/// The results of the committed report, in order: each row's case, metric and difference, as
/// the report writes them.
fn report_results(report: &str) -> Vec<(String, String, String)> {
    let mut results = Vec::new();
    for table in tables(report) {
        let column = |name: &str| {
            table
                .header
                .iter()
                .position(|cell| cell.text.trim() == name)
        };
        let (Some(case), Some(metric), Some(difference)) =
            (column("case"), column("metric"), column("difference"))
        else {
            continue;
        };
        for (_, row) in &table.rows {
            if let (Some(c), Some(m), Some(d)) =
                (row.get(case), row.get(metric), row.get(difference))
            {
                results.push((
                    c.text.trim().to_owned(),
                    m.text.trim().to_owned(),
                    d.text.trim().to_owned(),
                ));
            }
        }
    }
    results
}

/// Checks the results tables on [`ACCURACY`] against the committed `report`, as (line, message).
/// A results table's header opens with `case`, and its other columns each name a metric in code,
/// such as `` `drift_m` ``; each row names its case in code in its first cell. Every such cell
/// must be the report's difference for its case and metric, as the report writes it (a minus may
/// be `−`) or [`rounds_to`] fewer digits (`data.md`: precision that matches what is known), and
/// every result of the report must be in one: the page gives every result, and each exactly or
/// rounded. Also returns each cell that gives its result, as written.
fn results_tables(page: &str, report: &str) -> (Vec<(usize, String)>, Vec<String>) {
    let results = report_results(report);
    let mut shown = BTreeSet::new();
    let mut cells = Vec::new();
    let mut problems = Vec::new();
    if results.is_empty() {
        problems.push((
            1,
            format!(
                "{REPORT} has no table of results, with `case`, `metric` and `difference` columns"
            ),
        ));
    }
    let mut keys = BTreeSet::new();
    for (case, metric, _) in &results {
        if !keys.insert((case, metric)) {
            problems.push((
                1,
                format!(
                    "{REPORT} gives `{metric}` of `{case}` twice, so the page can't give it once"
                ),
            ));
        }
    }
    for table in tables(page) {
        if table
            .header
            .first()
            .is_none_or(|cell| cell.text.trim() != "case")
        {
            continue;
        }
        let metrics: Vec<Option<&String>> = table
            .header
            .iter()
            .skip(1)
            .map(|cell| cell.code.first())
            .collect();
        for (line, row) in &table.rows {
            let Some(case) = row.first().and_then(|cell| cell.code.first()) else {
                problems.push((
                    *line,
                    "a row of a results table names no case in code, such as `descent-valetudo`"
                        .to_owned(),
                ));
                continue;
            };
            for (cell, metric) in row.iter().skip(1).zip(&metrics) {
                let written = cell.text.trim();
                // An empty cell gives no result; the report's must then be in another row.
                let Some(metric) = metric.filter(|_| !written.is_empty()) else {
                    continue;
                };
                match results.iter().find(|(c, m, _)| c == case && m == metric) {
                    Some((c, m, difference))
                        if normalized(difference) == normalized(written)
                            || rounds_to(difference, written)
                            || rounds_to_kind(difference, written) =>
                    {
                        shown.insert((c.as_str(), m.as_str()));
                        cells.push(written.to_owned());
                    }
                    Some((_, _, difference)) => problems.push((
                        *line,
                        format!(
                            "`{metric}` of `{case}` is {difference} in {REPORT}, and {written} here \
                             (a cell gives it as written, or rounded half away from zero to fewer \
                             decimals, keeping {KEPT_DIGITS} significant digits; or, signed, a \
                             percentage rounded to 0.1 point, or, with no sign, rounded outward \
                             to one significant digit as a bound)"
                        ),
                    )),
                    None => {
                        problems.push((*line, format!("{REPORT} has no `{metric}` for `{case}`")))
                    }
                }
            }
        }
    }
    for (case, metric, difference) in &results {
        if !shown.contains(&(case.as_str(), metric.as_str())) {
            problems.push((
                1,
                format!(
                    "`{metric}` of `{case}` ({difference} in {REPORT}) is in no results table: \
                     the page gives every validation result"
                ),
            ));
        }
    }
    (problems, cells)
}

/// The fewest significant digits a page keeps when it rounds a report's figure ([`rounds_to`]).
const KEPT_DIGITS: usize = 3;

/// Whether `written`, on a page, is the report's figure `reported` rounded half away from zero
/// to fewer decimals, keeping at least [`KEPT_DIGITS`] significant digits, with the same sign and
/// the same unit after it: `+35.4` and `+35.35` are `+35.350931`, but `+35.3`, `35.4`, `+35`
/// (two digits) and `+35.4%` are not. A minus may be `−`, and grouping commas are dropped.
fn rounds_to(reported: &str, written: &str) -> bool {
    rounds_with(reported, written, KEPT_DIGITS)
}

/// Whether `written`, in a results cell, is the report's figure `reported` rounded to its kind's
/// place as the digits check holds it (M0.9g8, ADR-393). The report's own form gives the kind:
/// a signed percentage is a difference with its direction, rounded half away from zero to one
/// decimal, the place of an apogee error (`+8.8%` is `+8.83%`, `+0.1%` is `+0.052%`); a figure
/// with no sign is a bound on how far two codes agree, rounded outward to one significant digit
/// (`0.02 m` is `0.019 m`, `8e-4` is `7.18e-4`; ADR-396), never toward agreement. A signed
/// figure never becomes a bound by losing its sign. The unit after the figure is the same; a
/// rounding to nothing, `+0.0%`, is not a figure.
fn rounds_to_kind(reported: &str, written: &str) -> bool {
    let (reported, written) = (normalized(reported), normalized(written));
    let signed = reported.trim_start().starts_with(['+', '-']);
    let error = signed
        && written.trim_end().ends_with('%')
        && written
            .split_once('.')
            .is_some_and(|(_, decimals)| decimals.trim_end_matches('%').trim_end().len() == 1)
        && rounds_with(&reported, &written, 1);
    let unit = |text: &str| {
        text.trim()
            .trim_start_matches(|c: char| {
                c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E' | ',')
            })
            .to_owned()
    };
    let bound = match (quoted(&written).as_slice(), quoted(&reported).as_slice()) {
        ([page], [source]) => {
            unit(&written) == unit(&reported)
                && Quoted {
                    bound: true,
                    ..page.clone()
                }
                .bounds(source)
                && source.sign.is_none()
                && page.sign.is_none()
        }
        _ => false,
    };
    error || bound
}

/// [`rounds_to`], keeping at least `kept_digits` significant digits.
fn rounds_with(reported: &str, written: &str, kept_digits: usize) -> bool {
    /// A figure's sign, whole digits, decimals and what follows them.
    fn parts(text: &str) -> Option<(&str, &str, &str, &str)> {
        let text = text.trim();
        let sign_end = text
            .find(|c: char| c != '+' && c != '-')
            .unwrap_or(text.len());
        let (sign, rest) = text.split_at(sign_end);
        let whole_end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        let (whole, rest) = rest.split_at(whole_end);
        let (decimals, unit) = match rest.strip_prefix('.') {
            Some(rest) => rest.split_at(
                rest.find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(rest.len()),
            ),
            None => ("", rest),
        };
        (sign.len() <= 1 && !whole.is_empty()).then_some((sign, whole, decimals, unit))
    }
    let (reported, written) = (normalized(reported), normalized(written));
    let (Some((sign, whole, decimals, unit)), Some((w_sign, w_whole, w_decimals, w_unit))) =
        (parts(&reported), parts(&written))
    else {
        return false;
    };
    let kept = w_decimals.len();
    // A point with no decimals after it (`+351.`) isn't a rounding anyone writes.
    let bare_point = kept == 0 && written.contains('.');
    if sign != w_sign || unit != w_unit || kept >= decimals.len() || bare_point {
        return false;
    }
    // Round the digits as a whole number of the kept decimals, then put the point back.
    let digits: Vec<u8> = format!("{whole}{}", &decimals[..kept])
        .bytes()
        .map(|b| b - b'0')
        .collect();
    let mut rounded = digits.clone();
    if decimals.as_bytes()[kept] >= b'5' {
        let mut at = rounded.len();
        loop {
            if at == 0 {
                rounded.insert(0, 1);
                break;
            }
            at -= 1;
            if rounded[at] == 9 {
                rounded[at] = 0;
            } else {
                rounded[at] += 1;
                break;
            }
        }
    }
    let text: String = rounded.iter().map(|d| char::from(b'0' + d)).collect();
    let (r_whole, r_decimals) = text.split_at(text.len() - kept);
    let r_whole = r_whole.trim_start_matches('0');
    let r_whole = if r_whole.is_empty() { "0" } else { r_whole };
    let significant = format!("{w_whole}{w_decimals}")
        .trim_start_matches('0')
        .len();
    r_whole == w_whole && r_decimals == w_decimals && significant >= kept_digits
}

/// The texts of a Markdown file's headings, in order: all of them, or those of one level.
fn headings(text: &str, level: Option<HeadingLevel>) -> Vec<String> {
    let mut found = Vec::new();
    let mut heading: Option<String> = None;
    for event in Parser::new_ext(text, options()) {
        match event {
            Event::Start(Tag::Heading { level: this, .. }) => {
                heading = level.is_none_or(|level| level == this).then(String::new);
            }
            Event::End(TagEnd::Heading(_)) => found.extend(heading.take()),
            Event::Text(text) | Event::Code(text) => {
                if let Some(heading) = heading.as_mut() {
                    heading.push_str(&text);
                }
            }
            _ => {}
        }
    }
    found
}

/// Which of a page's numbers [`untraced_numbers`] traces.
enum Traced<'a> {
    /// All of them.
    Page,
    /// Those in the blocks that start in these bytes of the page, and in its headings there.
    Span(std::ops::Range<usize>),
    /// Those in the blocks that link this file of the repository; not the headings, which link
    /// nothing.
    Citing(&'a str),
}

/// The numbers on page `name` (its `text`, or the part `traced` of it) that can't be traced, as
/// (line, message). Every number a paragraph, list item or table row quotes, outside code, must
/// appear among the
/// `known` numbers or in a file of the repository that the same paragraph, item or row links
/// to: a model page (less its *In short*, which is what is being traced), the report, a case
/// file; but not a page among the `guides`, which would let a page vouch for itself. A number
/// matches one written the same way there ([`Quoted::matches`]). That is how a reader checks it
/// in one click, and how a number that moves at its source fails here until the page follows
/// (ADR-017). A heading can't link a source, so it quotes no numbers. `missing` says where a
/// number should have been.
fn untraced_numbers(
    root: &Path,
    name: &str,
    text: &str,
    traced: Traced,
    guides: &BTreeSet<String>,
    known: &[Quoted],
    missing: &str,
) -> Vec<(usize, String)> {
    let line = line_index(text);
    /// A paragraph, list item or table row: where it starts, what it quotes and what it links.
    struct Block {
        at: usize,
        text: String,
        links: Vec<String>,
    }
    let mut problems = Vec::new();
    // Each source's numbers, read once; `None` if it can't be read.
    let mut files: BTreeMap<String, Option<Vec<Quoted>>> = BTreeMap::new();
    let mut blocks: Vec<Block> = Vec::new();
    let mut in_heading = false;
    // A heading's text, and where it starts.
    let mut heading = String::new();
    let mut heading_at = 0;
    let mut in_code_block = false;
    for (event, range) in Parser::new_ext(text, options()).into_offset_iter() {
        match event {
            Event::Start(Tag::Paragraph | Tag::Item | Tag::TableHead | Tag::TableRow) => {
                blocks.push(Block {
                    at: range.start,
                    text: String::new(),
                    links: Vec::new(),
                });
            }
            Event::End(TagEnd::Paragraph | TagEnd::Item | TagEnd::TableHead | TagEnd::TableRow) => {
                let Some(block) = blocks.pop() else { continue };
                if let Traced::Span(span) = &traced
                    && !span.contains(&block.at)
                {
                    continue;
                }
                let paths: Vec<String> = block
                    .links
                    .iter()
                    .filter_map(|dest| repository_file(name, dest))
                    .map(|(path, _)| path)
                    .filter(|path| {
                        !guides
                            .iter()
                            .any(|guide| *path == format!("{SOURCE}/{guide}"))
                    })
                    .collect();
                let cited = match traced {
                    Traced::Citing(cited) if !paths.iter().any(|path| path == cited) => continue,
                    Traced::Citing(cited) => Some(cited),
                    _ => None,
                };
                for path in &paths {
                    files.entry(path.clone()).or_insert_with(|| {
                        let text = fs::read_to_string(root.join(path)).ok()?;
                        // The US units in a file's brackets are conversions, not sources.
                        let text = units::without_conversions(&text);
                        let model = parent(path) == format!("{SOURCE}/{MODELS}");
                        Some(match in_short_span(&text).filter(|_| model) {
                            Some(span) => {
                                quoted(&format!("{}{}", &text[..span.start], &text[span.end..]))
                            }
                            None => quoted(&text),
                        })
                    });
                }
                let sources: Vec<&[Quoted]> = std::iter::once(known)
                    .chain(paths.iter().filter_map(|path| files.get(path)?.as_deref()))
                    .collect();
                // In a block that cites the report, a signed percentage, the form the report gives
                // its differences in, must be the report's: another file the block links, such as
                // a decision record frozen with an older run's figures, can't vouch for it (#298).
                let report: Vec<&[Quoted]> = cited
                    .and_then(|cited| files.get(cited)?.as_deref())
                    .into_iter()
                    .collect();
                // A quantity's US units in brackets are its SI figure converted, traced with it.
                let text = units::without_conversions(&block.text);
                for number in quoted(&text).into_iter().filter(Quoted::is_checked) {
                    let from = if cited.is_some() && number.sign.is_some() && number.percent {
                        &report
                    } else {
                        &sources
                    };
                    if !from
                        .iter()
                        .any(|source| source.iter().any(|there| number.matches(there)))
                    {
                        problems.push((
                            line(block.at),
                            format!(
                                "`{number}` is not in {missing}: link where the number comes \
                                 from (a model page, the report, a case file), and quote it as \
                                 it is there"
                            ),
                        ));
                    }
                }
            }
            Event::Start(Tag::Heading { .. }) => {
                in_heading = true;
                heading.clear();
                heading_at = range.start;
            }
            Event::End(TagEnd::Heading(_)) => {
                in_heading = false;
                let inside = match &traced {
                    Traced::Page => true,
                    Traced::Span(span) => span.contains(&heading_at),
                    Traced::Citing(_) => false,
                };
                for number in quoted(&heading).into_iter().filter(Quoted::is_checked) {
                    if inside {
                        problems.push((
                            line(heading_at),
                            format!(
                                "a heading quotes `{number}`, and can't link where it comes \
                                 from: move the number to the text below"
                            ),
                        ));
                    }
                }
            }
            Event::Text(words) if in_heading => heading.push_str(&words),
            Event::Start(Tag::CodeBlock(_)) => in_code_block = true,
            Event::End(TagEnd::CodeBlock) => in_code_block = false,
            Event::Start(Tag::Link { dest_url, .. }) => {
                if let Some(block) = blocks.last_mut() {
                    block.links.push(dest_url.into_string());
                    block.text.push(' ');
                }
            }
            Event::Text(words) if !in_heading && !in_code_block => {
                if let Some(block) = blocks.last_mut() {
                    block.text.push_str(&words);
                }
            }
            // Nothing else joins the words on either side into one number: code, breaks, the
            // edges of links, images and table cells, raw HTML such as `<br>`, footnote marks.
            Event::End(TagEnd::Link)
            | Event::Start(Tag::TableCell)
            | Event::End(TagEnd::TableCell)
            | Event::Start(Tag::Image { .. })
            | Event::End(TagEnd::Image)
            | Event::Code(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_) => {
                if let Some(block) = blocks.last_mut() {
                    block.text.push(' ');
                }
            }
            _ => {}
        }
    }
    problems
}

/// A number as a page or a source writes it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Quoted {
    /// Its digits, with any decimal point and exponent: `2.865`, `1e-6`, `10⁻¹²`, `1.2×10⁻⁶`.
    /// Thousands separators are dropped, and a minus is always `-`.
    digits: String,
    /// The `+` or `-` written just before it, if any.
    sign: Option<char>,
    /// Whether a `%` follows it.
    percent: bool,
    /// Whether the words before it make it a bound (`within 0.02 m`; [`digits::bounded`]), which
    /// the digits check holds to one significant digit, rounded outward (ADR-396).
    bound: bool,
}

impl Quoted {
    /// Whether a reader would check it: it has a decimal point, an exponent, a percent sign or
    /// at least two digits, so "6-DOF", "Level 2" and "3 fins" are words, and "3%", "0.28",
    /// "1e-6" and "1,708" are numbers.
    fn is_checked(&self) -> bool {
        self.percent || self.digits.len() >= 2 || self.digits.contains(['.', 'e', 'E', '×'])
    }

    /// Whether `there`, in a source, is this number: the same digits, as a whole number, with the
    /// same sign and percent sign when this one writes them. So `30%` is not "30 metrics", and
    /// `−2.865%` is not `+2.865%`.
    ///
    /// A page holds a figure to the digits its kind is known to ([`digits`]), so this number may
    /// also be the source's rounded once, half away from zero, to fewer decimals, keeping at
    /// least one decimal or [`KEPT_DIGITS`] significant digits (ADR-393): `8.8%` is `8.83%` and
    /// `0.73` is `0.728`, but `2.8` is not `2.865` (that rounds to `2.9`), and `9%` is not
    /// `8.83%`.
    ///
    /// A bound may also be the source's figure rounded outward to one significant digit, as the
    /// digits check writes it (ADR-396): `within 0.02 m` is the report's `0.019 m`, and `within
    /// 0.2%` its `0.12%`. A bound is never rounded toward the agreement it bounds, so `within
    /// 0.1%` is not `0.12%`, though `0.1%` with no bound's word before it is; and `0.2%` with
    /// no bound's word before it is not `0.12%`.
    fn matches(&self, there: &Self) -> bool {
        let inward = || {
            self.bound
                && matches!(
                    (self.digits.parse::<f64>(), there.digits.parse::<f64>()),
                    (Ok(written), Ok(source)) if written < source
                )
        };
        (self.digits == there.digits || (self.rounds(there) && !inward()) || self.bounds(there))
            && self.sign.is_none_or(|sign| there.sign == Some(sign))
            && (!self.percent || there.percent)
    }

    /// Whether this number is a bound ([`Quoted::bound`]) of one significant digit that is
    /// `there` rounded away from zero to its first significant digit. Either may be written with
    /// a decimal point or as a power of ten in `e` (`8e-4` is `7.18e-4`, M0.9g8), and this one
    /// has no sign.
    fn bounds(&self, there: &Self) -> bool {
        let plain = |digits: &str| {
            let (mantissa, power) = digits
                .split_once(['e', 'E'])
                .map_or((digits, None), |(m, p)| (m, Some(p)));
            !mantissa.is_empty()
                && mantissa.chars().all(|c| c.is_ascii_digit() || c == '.')
                && power.is_none_or(|power| {
                    let power = power.strip_prefix('-').unwrap_or(power);
                    !power.is_empty() && power.chars().all(|c| c.is_ascii_digit())
                })
        };
        if !self.bound || self.sign.is_some() || !plain(&self.digits) || !plain(&there.digits) {
            return false;
        }
        // The significant digits are the mantissa's.
        let mantissa = self.digits.split(['e', 'E']).next().unwrap_or("");
        let significant: String = mantissa
            .chars()
            .filter(char::is_ascii_digit)
            .collect::<String>()
            .trim_matches('0')
            .to_owned();
        let (Ok(written), Ok(source)) = (self.digits.parse::<f64>(), there.digits.parse::<f64>())
        else {
            return false;
        };
        if significant.len() != 1 || !(source.is_finite() && source > 0.0) {
            return false;
        }
        // `8e-4` and `0.0008` parse to the same double, but the outward rounding is a product of
        // a power of ten, which can sit an ulp or two off it: equal to a billionth of the bound.
        let outward = digits::outward(source);
        (written - outward).abs() <= 1e-9 * outward
    }

    /// Whether this number is `there` rounded once, half away from zero, to fewer decimals, with
    /// at least one decimal kept or [`KEPT_DIGITS`] significant digits; or, a whole number
    /// ending in zeros, `there` rounded to its tens or more with at least [`KEPT_DIGITS`] digits
    /// written ahead of the places dropped (M0.9g8): `3,540` is `3,536.6`, as a simulated apogee
    /// is known only to its tens, and `1,000` is `996` to its tens, but `4,000` is not `3,536.6`,
    /// `100` is not `95` and `90` is not `89.8`. Neither is in exponent form.
    fn rounds(&self, there: &Self) -> bool {
        let plain = |digits: &str| digits.chars().all(|c| c.is_ascii_digit() || c == '.');
        if !plain(&self.digits) || !plain(&there.digits) {
            return false;
        }
        if !self.digits.contains('.') {
            let zeros = self.digits.len() - self.digits.trim_end_matches('0').len();
            let most = zeros.min(self.digits.len().saturating_sub(KEPT_DIGITS));
            if (1..=most).any(|places| {
                tens_rounded(&there.digits, places).as_deref() == Some(self.digits.as_str())
            }) {
                return true;
            }
        }
        let kept = self
            .digits
            .split_once('.')
            .map_or(0, |(_, decimals)| decimals.len());
        rounds_with(
            &there.digits,
            &self.digits,
            if kept > 0 { 1 } else { KEPT_DIGITS },
        )
    }
}

/// `digits`, a plain figure, rounded half away from zero to `zeros` places before the point and
/// written as a whole number: `3536.6` to one place is `3540`, `99.96` to two is `100`. Done on
/// the digits, so no binary fraction moves a tie.
fn tens_rounded(digits: &str, zeros: usize) -> Option<String> {
    let (whole, decimals) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let whole = whole.trim_start_matches('0');
    if whole.len() < zeros {
        return None;
    }
    let (kept, dropped) = whole.split_at(whole.len() - zeros);
    let first_dropped = dropped.bytes().next().or_else(|| decimals.bytes().next());
    let mut digits: Vec<u8> = kept.bytes().map(|b| b - b'0').collect();
    if first_dropped.is_some_and(|d| d >= b'5') {
        let mut at = digits.len();
        loop {
            if at == 0 {
                digits.insert(0, 1);
                break;
            }
            at -= 1;
            if digits[at] == 9 {
                digits[at] = 0;
            } else {
                digits[at] += 1;
                break;
            }
        }
    }
    let kept: String = digits.iter().map(|d| char::from(b'0' + d)).collect();
    let kept = kept.trim_start_matches('0');
    (!kept.is_empty()).then(|| format!("{kept}{}", "0".repeat(zeros)))
}

impl std::fmt::Display for Quoted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let sign = self.sign.map(String::from).unwrap_or_default();
        let percent = if self.percent { "%" } else { "" };
        write!(f, "{sign}{}{percent}", self.digits)
    }
}

/// What glued to the end of a whole number makes it part of a word, as in `3D`, `1st` or
/// `32bit`, rather than a number with its unit.
const WORD_SUFFIXES: [&str; 7] = ["D", "DOF", "st", "nd", "rd", "th", "bit"];

/// The superscripts that write a power of ten, `10⁻¹²`.
const SUPERSCRIPTS: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹⁻⁺";

/// A bound as a held page writes it: `value` rounded away from zero to its first significant
/// digit ([`digits::outward`], ADR-396), so a test that pins a page to a report can pin a bound
/// as the digits check lets the page quote it.
#[cfg(test)]
pub(crate) fn bound_outward(value: f64) -> f64 {
    digits::outward(value)
}

/// Every number in `text`, as [`Quoted`]. Digits glued to a word before them are part of it
/// (`M1.8`, `C_D0`, `v1.13.0`), and so is a whole number glued to a [`WORD_SUFFIXES`] after it
/// (`3D`, `1st`); one glued to its unit (`12.5m`, `3048m`) is a number. A `#` makes an issue's
/// number (`#39`), which is not quoted.
pub(crate) fn quoted(text: &str) -> Vec<Quoted> {
    let chars: Vec<char> = normalized(text).chars().collect();
    let digit = |at: usize| chars.get(at).is_some_and(char::is_ascii_digit);
    let superscript = |at: usize| chars.get(at).is_some_and(|c| SUPERSCRIPTS.contains(*c));
    // The end of the digits and dotted digits from `at`: `1.13.0` is one number.
    let digits_end = |mut end: usize| {
        while digit(end) || (chars.get(end) == Some(&'.') && digit(end + 1)) {
            end += 1;
        }
        end
    };
    let mut found = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        if !digit(at) {
            at += 1;
            continue;
        }
        let before = at.checked_sub(1).map(|before| chars[before]);
        if before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '#') {
            at = digits_end(at);
            continue;
        }
        let mut end = digits_end(at);
        let mut scaled = chars[at..end].contains(&'.');
        // An exponent: `e-6`, `E9`, a power of ten in superscripts, or `×10⁻⁶`.
        if matches!(chars.get(end), Some('e' | 'E')) {
            let from = if matches!(chars.get(end + 1), Some('-' | '+')) {
                end + 2
            } else {
                end + 1
            };
            if digit(from) {
                end = digits_end(from);
                scaled = true;
            }
        }
        if chars.get(end) == Some(&'×') && chars.get(end + 1) == Some(&'1') && digit(end + 2) {
            let from = digits_end(end + 1);
            if superscript(from) {
                end = from;
            }
        }
        while superscript(end) {
            end += 1;
            scaled = true;
        }
        // A whole number glued to a word suffix is part of a word (`3D`, `1st`); glued to a unit
        // (`3048m`, `20kg`) it is a number.
        let suffix: String = chars[end..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .collect();
        if !scaled && WORD_SUFFIXES.contains(&suffix.as_str()) {
            at = end;
            continue;
        }
        // A `-` is a sign only where it doesn't join two words, as in `2026-09-17` or `WGS-84`.
        let joins = at >= 2 && chars[at - 2].is_alphanumeric();
        let sign = before.filter(|c| matches!(c, '+' | '-') && !joins);
        // The words before it, for a bound's: some forty characters are enough for the word
        // before it and the one before that.
        let words_end = at - usize::from(sign.is_some());
        let words: String = chars[words_end.saturating_sub(40)..words_end]
            .iter()
            .collect();
        found.push(Quoted {
            digits: chars[at..end].iter().collect(),
            sign,
            percent: chars.get(end) == Some(&'%'),
            bound: digits::bounded(words.trim_end()),
        });
        at = end;
    }
    found
}

/// `text` with numbers written one way: without the commas that separate thousands (`1,708`
/// reads as `1708`, while `0.5,12.3` keeps its comma), with `−` as `-`, and with no spaces around
/// a `×`.
fn normalized(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let digit = |at: usize| chars.get(at).is_some_and(char::is_ascii_digit);
    let mut out = String::with_capacity(text.len());
    for (at, &c) in chars.iter().enumerate() {
        let separator = c == ','
            && at > 0
            && digit(at - 1)
            && (1..=3).all(|ahead| digit(at + ahead))
            && !digit(at + 4);
        let around_times =
            c == ' ' && (chars.get(at + 1) == Some(&'×') || at > 0 && chars[at - 1] == '×');
        if separator || around_times {
            continue;
        }
        out.push(if c == '−' { '-' } else { c });
    }
    out
}

/// How a page other than a model page opens, for the messages of [`trust_opening`].
const TRUST_OPENING: &str = "every page opens with how far to trust it (`web.md`, *Documentation \
                             sites*): between its title and its first `##` part, a trust note, a \
                             quote block whose first paragraph opens with `**How far to trust \
                             it.**`; a model page says it in `## In short` instead";

/// Where a page that isn't a model page fails to open with how far to trust it, as (line,
/// message): the product system's `web.md` asks every docs page to start "with what works and how
/// far to trust it". The lead under the title says what the page covers; the page's opening, the
/// text before its first `##` part, must hold a trust note: a quote block standing on the page
/// itself, inside no other block, whose first paragraph opens with the bold [`TRUST_LABEL`]. One
/// rule decides what is the page's: a quote block in a list, another quote block or a footnote
/// isn't, and an alert (`> [!NOTE]`) is another kind of note. Model pages open with *In short*
/// instead, whose *How well it is validated* item says it ([`in_short`]). The note's three parts
/// are a reviewer's, as in [`trust_notes`], which holds the label's shape wherever it appears.
fn trust_opening(text: &str) -> Option<(usize, String)> {
    let line = line_index(text);
    // How many blocks are open around the event being read; the page's own blocks are at none.
    let mut depth = 0usize;
    // A page-level quote block's first paragraph has just opened, or its bold text is being read.
    let mut slot = false;
    let mut label: Option<String> = None;
    let mut first_part = text.len();
    for (event, range) in Parser::new_ext(text, options()).into_offset_iter() {
        let opens = std::mem::take(&mut slot);
        let nesting = match &event {
            Event::Start(tag) if !inline_tag(&tag.to_end()) => Some(true),
            Event::End(tag) if !inline_tag(tag) => Some(false),
            _ => None,
        };
        match event {
            Event::Start(Tag::Heading {
                level: HeadingLevel::H2,
                ..
            }) => {
                first_part = range.start;
                break;
            }
            // The quote block's first event decides; anything but a paragraph isn't a note.
            Event::Start(Tag::BlockQuote(None)) if depth == 0 => slot = true,
            Event::Start(Tag::Paragraph) if opens => slot = true,
            Event::Start(Tag::Strong) if opens => label = Some(String::new()),
            Event::Text(words) | Event::Code(words) => {
                if let Some(label) = label.as_mut() {
                    label.push_str(&words);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if let Some(label) = label.as_mut() {
                    label.push(' ');
                }
            }
            // The guard takes the bold text read, whether or not it is the label.
            Event::End(TagEnd::Strong)
                if label.take().is_some_and(|words| words == TRUST_LABEL) =>
            {
                return None;
            }
            _ => {}
        }
        match nesting {
            Some(true) => depth += 1,
            Some(false) => depth = depth.saturating_sub(1),
            None => {}
        }
    }
    Some((
        line(first_part.min(text.len().saturating_sub(1))),
        format!("no trust note before the first part: {TRUST_OPENING}"),
    ))
}

/// The anchors GitHub gives the headings of a Markdown file, which is read for nothing else, and
/// the `id`s of its `<a id="...">` elements.
pub(crate) fn anchors_of(text: &str) -> BTreeSet<String> {
    let mut found = anchors(headings(text, None));
    found.extend(raw_html_ids(text));
    found
}

/// The [`anchor_ids`] of a Markdown file's raw HTML, and of nothing else: code may show a tag as an
/// example. An HTML block arrives a line at a time, so its lines are read together, and a comment
/// across them hides what it holds.
fn raw_html_ids(text: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut block: Option<String> = None;
    for event in Parser::new_ext(text, options()) {
        match event {
            Event::Start(Tag::HtmlBlock) => block = Some(String::new()),
            Event::End(TagEnd::HtmlBlock) => {
                ids.extend(anchor_ids(&block.take().unwrap_or_default()))
            }
            Event::Html(html) => match block.as_mut() {
                Some(block) => block.push_str(&html),
                None => ids.extend(anchor_ids(&html)),
            },
            Event::InlineHtml(html) => ids.extend(anchor_ids(&html)),
            _ => {}
        }
    }
    ids
}

/// The anchors of headings with these texts, in order: each one's [`slug`], a repeat numbered
/// `-1`, `-2` and so on, as GitHub numbers them.
fn anchors(headings: Vec<String>) -> BTreeSet<String> {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut out = BTreeSet::new();
    for heading in headings {
        let base = slug(&heading);
        let count = seen.entry(base.clone()).or_insert(0);
        out.insert(if *count == 0 {
            base
        } else {
            format!("{base}-{count}")
        });
        *count += 1;
    }
    out
}

/// The text a reader sees in raw HTML: without its tags and comments.
fn visible_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while !rest.is_empty() {
        if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.split_once("-->").map_or("", |(_, after)| after);
        } else if let Some(tag) = rest.strip_prefix('<') {
            rest = tag.split_once('>').map_or("", |(_, after)| after);
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            out.push_str(&rest[..end]);
            rest = &rest[end..];
        }
    }
    out
}

/// The elements of a built page whose text isn't prose to scan for bare labels: a link's text
/// already leads to what the label means, code and preformatted blocks quote code as written, and
/// no reader sees a script or a style.
const NOT_PROSE: [&str; 5] = ["a", "code", "pre", "script", "style"];

/// The prose a reader sees on a built page: its [`visible_text`], without the text of its
/// comments and of its [`NOT_PROSE`] elements. An element ends at the first closing tag of its
/// name, as none of them nests in itself.
fn prose_text(html: &str) -> String {
    let mut kept = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        kept.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.split_once("-->").map_or("", |(_, after)| after);
        } else if let Some(name) = NOT_PROSE.into_iter().find(|name| opens(rest, name)) {
            let close = format!("</{name}>");
            rest = rest.split_once(&close).map_or("", |(_, after)| after);
            // What was on either side of the element stays two words.
            kept.push(' ');
        } else {
            // Any other tag goes through, for `visible_text` to drop. A block's leaves a space:
            // rustdoc closes a heading, a summary or a table cell right before the next text,
            // which is a word of its own. An inline one doesn't, since rustdoc puts `<wbr>` and
            // `<span>` inside a name (`Component<wbr>Drag`).
            let end = rest.find('>').map_or(rest.len(), |end| end + 1);
            kept.push_str(&rest[..end]);
            if !INLINE.iter().any(|name| is_tag(&rest[..end], name)) {
                kept.push(' ');
            }
            rest = &rest[end..];
        }
    }
    kept.push_str(rest);
    visible_text(&kept)
}

/// The inline elements [`prose_text`] reads as part of the words around them.
const INLINE: [&str; 11] = [
    "wbr", "span", "em", "strong", "b", "i", "small", "sub", "sup", "abbr", "mark",
];

/// Whether `tag`, a whole tag such as `<em>` or `</em>`, opens or closes the element `name`.
fn is_tag(tag: &str, name: &str) -> bool {
    let inside = tag.trim_start_matches('<').trim_start_matches('/');
    inside
        .strip_prefix(name)
        .is_some_and(|after| after.starts_with(['>', '/', ' ', '\t', '\n', '\r']))
}

/// Whether `html` starts with a start tag of the element `name`: `<a>` or `<a href="...">` for
/// `a`, but not `<abbr>`.
fn opens(html: &str, name: &str) -> bool {
    html.strip_prefix('<')
        .and_then(|tag| tag.strip_prefix(name))
        .is_some_and(|after| after.starts_with(['>', ' ', '\t', '\n', '\r']))
}

/// The `id` of each `<a id="...">` in raw HTML: an anchor for a place that isn't a heading, such
/// as a row of a table. mdBook keeps the `id`; GitHub prefixes it with `user-content-` and still
/// scrolls to `#id`.
fn anchor_ids(html: &str) -> Vec<String> {
    let mut ids = Vec::new();
    // A tag inside a comment is not in the page.
    let mut uncommented = String::with_capacity(html.len());
    let mut rest = html;
    while let Some((before, after)) = rest.split_once("<!--") {
        uncommented.push_str(before);
        rest = after.split_once("-->").map_or("", |(_, after)| after);
    }
    uncommented.push_str(rest);
    let mut rest = uncommented.as_str();
    while let Some(start) = rest.find("<a ") {
        let tag = &rest[start + 3..];
        let tag = tag.split_once('>').map_or(tag, |(inside, _)| inside);
        if let Some(id) = tag
            .split_whitespace()
            .find_map(|attribute| attribute.strip_prefix("id=\""))
            .and_then(|value| value.split_once('"'))
            .map(|(id, _)| id)
            .filter(|id| !id.is_empty())
        {
            ids.push(id.to_owned());
        }
        rest = &rest[start + 3 + tag.len()..];
    }
    ids
}

/// Scans prose (text outside links, code and math) for bare labels.
fn scan(text: &str, line: usize, problems: &mut Vec<(usize, String)>) {
    scan_labels(text, line, problems);
}

fn scan_labels(text: &str, line: usize, problems: &mut Vec<(usize, String)>) {
    for label in labels(text) {
        problems.push((
            line,
            format!(
                "bare label `{label}`: make it a link, with a few words saying what it is \
                 (ADR-016). A motor designation is written in full, such as `L1150R`, and a \
                 certification level in words, such as \"Level 2\""
            ),
        ));
    }
}

/// The anchor GitHub gives a heading with this text: lower case; letters, digits, `-` and `_`
/// kept; each space a `-`; everything else dropped. A repeated heading's anchor is numbered
/// (`-1`, `-2`) by [`anchors`]. mdBook derives the same ids for this site's headings, which the
/// check of the built pages confirms.
pub(crate) fn slug(heading: &str) -> String {
    heading
        .trim()
        .chars()
        .flat_map(char::to_lowercase)
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            _ if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .collect()
}

/// What checking the built site found.
#[derive(Debug, Default)]
struct Built {
    /// The site's own HTML files.
    pages: usize,
    /// The HTML files of the API reference under [`API`].
    api: usize,
    /// One line each, `<file>: <what is wrong>`.
    problems: Vec<String>,
}

/// mdBook's page for an address the site doesn't have. It links its own heading, which its
/// `<base href>` sends to the front page instead, as on every mdBook site; nothing else it links
/// is exempt.
const MDBOOK_404: &str = "404.html";

/// Checks the built site in `dir`: every `href` and `src` that stays on the site reaches a file,
/// and its `#fragment` an `id` in that file.
///
/// - A root-absolute link, and a link by the site's address, [`SITE_URL`], are read under the
///   path Pages serves the site at, [`SITE_PATH`]; a `<base href>` moves where relative links and
///   fragments start, as in a browser.
/// - The API reference under [`API`] is held to the same, with four exceptions for what rustdoc
///   writes and a browser forgives ([`rustdoc_may_miss`], [`names_itself`]). Each library of `crates` (rustdoc's
///   names, `hpr_core`) has a front page there, which a page of the site links and which links
///   the guide by [`SITE_URL`]. No page leaves a link to another crate as text, which rustdoc
///   does without a warning when that crate's pages aren't built yet. And no page but a source
///   page (under `api/src/`) has a bare label in its [`prose_text`], as [`scan_labels`] finds
///   them on the guide's pages. Its links into this repository on GitHub must reach a file of
///   `root`, the workspace, and a fragment an anchor there, as the guide's must ([`on_main`]).
fn check_html(root: &Path, dir: &Path, crates: &[String]) -> Result<Built, String> {
    let mut names = Vec::new();
    html_files(dir, "", &mut names)?;
    let api_dir = format!("{API}/");
    let (api, site): (Vec<String>, Vec<String>) = names
        .into_iter()
        .partition(|name| name.starts_with(&api_dir));
    if site.is_empty() {
        return Err(format!("no HTML files in {}", dir.display()));
    }
    let mut built = Built {
        pages: site.len(),
        api: api.len(),
        problems: Vec::new(),
    };
    let mut ids: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // The anchors of the repository's Markdown files that the API reference links on GitHub.
    let mut repository = BTreeMap::new();
    // The files the site's own pages link, so a crate's front page can't go unlinked.
    let mut linked = BTreeSet::new();
    for name in site.iter().chain(&api) {
        let in_api = name.starts_with(&api_dir);
        let text = read_html(dir, name)?;
        let base = match base_of(&text) {
            Ok(base) => base,
            Err(why) => {
                built.problems.push(format!("{name}: {why}"));
                continue;
            }
        };
        // Rustdoc's source pages quote the code, doc comments included, as written.
        if in_api && !name.starts_with(&format!("{API}/src/")) {
            for path in unplaced_links(&text, crates) {
                built.problems.push(format!(
                    "{name}: rustdoc left the link to `{path}` unresolved, because that crate's \
                     pages weren't built before this one's"
                ));
            }
            let mut bare = Vec::new();
            scan_labels(&prose_text(&text), 0, &mut bare);
            built.problems.extend(
                bare.into_iter()
                    .map(|(_, why)| format!("{name}: a doc comment has a {why}")),
            );
        }
        let links = attributes(&text, "href")
            .map(|raw| ("href", raw))
            .chain(attributes(&text, "src").map(|raw| ("src", raw)));
        for (attribute, raw) in links {
            let value = unescape(raw);
            if in_api
                && (rustdoc_may_miss(attribute, &value) || names_itself(&text, attribute, &value))
            {
                continue;
            }
            let link = format!("`{attribute}=\"{value}\"`");
            // The guide's links into the repository are checked on its pages; the API
            // reference's are checked here, against the same working tree.
            if in_api && let Some(rest) = value.strip_prefix(GITHUB) {
                if let Err(why) = on_main(root, None, &mut repository, rest) {
                    built.problems.push(format!("{name}: {link}: {why}"));
                }
                continue;
            }
            let (target, fragment) = match html_target(dir, name, base.as_deref(), &value) {
                Ok(Some(found)) => found,
                Ok(None) => continue,
                Err(why) => {
                    built.problems.push(format!("{name}: {link} {why}"));
                    continue;
                }
            };
            if !in_api {
                linked.insert(target.clone());
            }
            if !dir.join(&target).is_file() {
                built
                    .problems
                    .push(format!("{name}: {link}: no `{target}` in the site"));
                continue;
            }
            let Some(fragment) = fragment.filter(|_| target.ends_with(".html")) else {
                continue;
            };
            // Rustdoc's source pages take a range of lines, `#12-40`, which their script reads.
            if target.starts_with(&format!("{API}/src/")) {
                continue;
            }
            let own_heading = || {
                attributes(&text, "id")
                    .any(|id| percent_decode(&unescape(id)) == percent_decode(&fragment))
            };
            if name == MDBOOK_404 && value.starts_with('#') && own_heading() {
                continue;
            }
            if !ids.contains_key(&target) {
                let found = attributes(&read_html(dir, &target)?, "id")
                    .map(|id| percent_decode(&unescape(id)))
                    .collect();
                ids.insert(target.clone(), found);
            }
            if !ids[&target].contains(&percent_decode(&fragment)) {
                built.problems.push(format!(
                    "{name}: {link}: `{target}` has no `id=\"{fragment}\"`"
                ));
            }
        }
    }
    for krate in crates {
        let front = format!("{API}/{krate}/index.html");
        if !dir.join(&front).is_file() {
            built.problems.push(format!(
                "{front}: missing, so the crate `{krate}` has no API reference"
            ));
            continue;
        }
        if !linked.contains(&front) {
            built.problems.push(format!(
                "{front}: no page of the site links it, so a reader of the guide can't find it"
            ));
        }
        let text = read_html(dir, &front)?;
        if !attributes(&text, "href").any(|href| by_address(&unescape(href)).is_some()) {
            built.problems.push(format!(
                "{front}: doesn't link the guide: the crate's documentation (`//!` in its \
                 `lib.rs`) must link a page of {SITE_URL}"
            ));
        }
    }
    Ok(built)
}

/// Whether a link on a page of the API reference is one that rustdoc writes without its target,
/// and a reader never misses:
///
/// - the implementors of a trait, or the implementations of a type alias, in other crates, which
///   its pages load from `trait.impl/` and `type.impl/` when there are any;
/// - a link in documentation that rustdoc copies from a dependency, such as glam's for
///   `hpr_core::DVec3`, which it passes on as written (`crate::DAffine2`) when it can't place it.
///   A path into one of the workspace's crates is reported by [`unplaced_links`] instead, and a
///   link in hpr's own documentation that doesn't resolve at all fails `cargo doc`.
fn rustdoc_may_miss(attribute: &str, value: &str) -> bool {
    let optional_script = attribute == "src"
        && (value.contains("trait.impl/") || value.contains("type.impl/"))
        && value.ends_with(".js");
    let copied_path = is_path(value) && value.contains("::");
    optional_script || copied_path
}

/// Whether a link on `page` is a method's own name, pointed by rustdoc at the method its trait
/// declares, on a page that has only the implementation. That is what it writes for a trait whose
/// methods are hidden from the documentation, as `wasm-bindgen`'s are: the reader is already there.
fn names_itself(page: &str, attribute: &str, value: &str) -> bool {
    attribute == "href"
        && value.strip_prefix("#tymethod.").is_some_and(|method| {
            is_path(method) && page.contains(&format!("id=\"method.{method}\""))
        })
}

/// Whether `text` is a name or a path of names (`hpr_design::Layout`).
fn is_path(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == ':')
}

/// Whether the path `text` starts with one of the workspace's `crates`.
fn is_ours(text: &str, crates: &[String]) -> bool {
    text.split("::")
        .next()
        .is_some_and(|first| crates.iter().any(|krate| krate == first))
}

/// The paths of the links to items that rustdoc couldn't place on a page, which it does without a
/// warning when the item's crate has no pages yet. It leaves them as text, `[<code>path</code>]`
/// or `[hpr_design::Layout]`, or as a link to the path itself, `href="hpr_design::Layout"`. Other
/// code in brackets (`[self.xy()]`) is not a link.
fn unplaced_links<'a>(html: &'a str, crates: &[String]) -> Vec<&'a str> {
    let in_code = html.match_indices("[<code>").filter_map(|(at, open)| {
        let rest = &html[at + open.len()..];
        Some(&rest[..rest.find("</code>]")?]).filter(|path| is_path(path))
    });
    let in_text = html.match_indices('[').filter_map(|(at, _)| {
        let rest = &html[at + 1..];
        Some(&rest[..rest.find(']')?]).filter(|path| is_path(path) && is_ours(path, crates))
    });
    let as_href = attributes(html, "href")
        .filter(|href| is_path(href) && href.contains("::") && is_ours(href, crates));
    in_code.chain(in_text).chain(as_href).collect()
}

/// Reads the built file `name` (relative to `dir`).
fn read_html(dir: &Path, name: &str) -> Result<String, String> {
    fs::read_to_string(dir.join(name))
        .map_err(|err| format!("could not read {}: {err}", dir.join(name).display()))
}

/// What follows the site's root in `value`, a link by the site's address, [`SITE_URL`], with or
/// without its last `/`; `None` for any other link.
fn by_address(value: &str) -> Option<&str> {
    under(value, SITE_URL)
}

/// What follows `root` in `value`: the rest of a link under it, such as `physics/aero.html`, or
/// what follows the root itself without its last `/` (nothing, `?...` or `#...`).
fn under<'a>(value: &'a str, root: &str) -> Option<&'a str> {
    if let Some(rest) = value.strip_prefix(root) {
        return Some(rest);
    }
    let rest = value.strip_prefix(root.trim_end_matches('/'))?;
    (rest.is_empty() || rest.starts_with(['?', '#'])).then_some(rest)
}

/// The path, relative to the site's root, of a page's `<base href>`, if it has one. mdBook's 404
/// page has one, [`SITE_PATH`], so that it works at any address.
fn base_of(html: &str) -> Result<Option<String>, String> {
    let Some(at) = html.find("<base ") else {
        return Ok(None);
    };
    let tag = &html[at..at + html[at..].find('>').unwrap_or(html.len() - at)];
    let Some(value) = attributes(tag, "href").next() else {
        return Ok(None);
    };
    let value = unescape(value);
    // A base starting `//` names another host, though it starts with `SITE_PATH`'s `/`.
    let host = value.starts_with("//");
    let outside = || {
        format!("`<base href=\"{value}\">` isn't under `{SITE_PATH}`, where Pages serves the site")
    };
    // Unlike a link, a base must keep `SITE_PATH`'s last `/`: without it, a base under a path
    // names a file in the folder above.
    if host {
        return Err(outside());
    }
    let rest = value
        .strip_prefix(SITE_URL)
        .or_else(|| value.strip_prefix(SITE_PATH))
        .ok_or_else(outside)?;
    let (path, _) = split_target(rest);
    join("", &path).map(Some).ok_or_else(outside)
}

/// The file that `value`, an `href` or `src` on the built page `name`, reaches in the site
/// (relative to its root, `dir`), with its fragment; `None` if it leaves for the web, which isn't
/// fetched. `base` is the page's `<base href>`, relative to the site's root, if it has one.
fn html_target(
    dir: &Path,
    name: &str,
    base: Option<&str>,
    value: &str,
) -> Result<Option<(String, Option<String>)>, String> {
    let (start, rest) = if let Some(rest) = by_address(value) {
        ("", rest)
    } else if is_web(value) || value.starts_with("javascript:") || value.starts_with("data:") {
        return Ok(None);
    } else if value.starts_with('/') {
        let rest = under(value, SITE_PATH)
            .ok_or_else(|| format!("isn't under `{SITE_PATH}`, where Pages serves the site"))?;
        ("", rest)
    } else {
        let (path, fragment) = split_target(value);
        // A fragment alone names an `id` on the page, or, under a `<base href>`, on the base.
        if path.is_empty() {
            let page = base.map_or_else(|| name.to_owned(), |base| page_of(dir, base));
            return Ok(Some((page, fragment.map(str::to_owned))));
        }
        (base.map_or_else(|| parent(name), parent), value)
    };
    let (path, fragment) = split_target(rest);
    let target = join(start, &path).ok_or_else(|| "climbs out of the site".to_owned())?;
    Ok(Some((page_of(dir, &target), fragment.map(str::to_owned))))
}

/// The file a path of the site (relative to its root, `dir`) serves: itself, or the `index.html`
/// of a directory.
fn page_of(dir: &Path, path: &str) -> String {
    if path.is_empty() || path.ends_with('/') || dir.join(path).is_dir() {
        format!("{}/index.html", path.trim_end_matches('/'))
            .trim_start_matches('/')
            .to_owned()
    } else {
        path.to_owned()
    }
}

/// The `.html` files under `dir`, as `/`-separated paths relative to it, appended to `out`.
fn html_files(dir: &Path, prefix: &str, out: &mut Vec<String>) -> Result<(), String> {
    let entries =
        fs::read_dir(dir).map_err(|err| format!("could not read {}: {err}", dir.display()))?;
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let Ok(file_name) = entry.file_name().into_string() else {
            continue;
        };
        let name = if prefix.is_empty() {
            file_name
        } else {
            format!("{prefix}/{file_name}")
        };
        let path = entry.path();
        if path.is_dir() {
            html_files(&path, &name, out)?;
        } else if name.ends_with(".html") {
            out.push(name);
        }
    }
    Ok(())
}

/// The values of the double-quoted attribute `name` in `html`, wherever it follows whitespace.
fn attributes<'a>(html: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> + 'a {
    let needle = format!("{name}=\"");
    let starts: Vec<usize> = html
        .match_indices(&needle)
        .filter(|(at, _)| {
            html.as_bytes()
                .get(at.wrapping_sub(1))
                .is_some_and(u8::is_ascii_whitespace)
        })
        .map(|(at, _)| at + needle.len())
        .collect();
    starts
        .into_iter()
        .filter_map(move |start| html[start..].split_once('"').map(|(value, _)| value))
}

/// Undoes the HTML escapes mdBook writes in attribute values.
fn unescape(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// Decodes `%XX` escapes; anything that doesn't decode to UTF-8 is left as it was.
fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = bytes
            .get(at + 1..at + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (bytes[at], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_failed_check_of_the_sources_is_in_the_one_failure() {
        // None failed: the checks pass. One failed: its failure as it is, nothing added.
        assert_eq!(all_failed(&[]), Ok(()));
        let digits = failure(IN_DIGITS, &["a.md:1: x".to_owned()]);
        assert_eq!(
            all_failed(&[(IN_DIGITS, digits.clone())]),
            Err(digits.clone())
        );
        // Several: each one's findings whole, in the order they ran, and a last line naming them.
        let pages = failure(IN_PAGES, &["b.md:2: y".to_owned(), "b.md:3: z".to_owned()]);
        let joined = all_failed(&[
            ("the spelling", "c.md:4: w".to_owned()),
            (IN_PAGES, pages.clone()),
            (IN_DIGITS, digits.clone()),
        ])
        .unwrap_err();
        assert_eq!(
            joined,
            format!(
                "c.md:4: w\n\n{pages}\n\n{digits}\n\n3 checks of the pages failed, each above with \
                 its own findings: the spelling; the site's pages; the figures' digits. Fix them all, \
                 then run again"
            )
        );
        assert!(
            joined
                .lines()
                .last()
                .is_some_and(|last| last.starts_with("3 checks"))
        );
    }

    #[test]
    fn only_mdbooks_search_size_warning_passes() {
        // Lines in mdBook's log format; the size warning's words are mdBook 0.5.4's.
        assert!(!complaint(
            " WARN search index is very large (12003726 bytes)"
        ));
        assert!(complaint(" WARN Couldn't find a chapter for `x.md`"));
        assert!(complaint(
            "ERROR search index is very large (12003726 bytes)"
        ));
        assert!(complaint("ERROR Rendering failed"));
        assert!(!complaint(" INFO HTML book written to `target/site`"));
    }

    /// One problem ends the error itself; with more, the count comes again last, so the gate's
    /// repeat of a failed step's last line says how many there are.
    #[test]
    fn a_failure_with_more_than_one_problem_ends_on_its_count() {
        assert_eq!(
            failure("the figures' digits", &["a.md:1: x".to_owned()]),
            "1 problem(s) in the figures' digits:\n  a.md:1: x"
        );
        let two = failure(
            "the figures' digits",
            &["a.md:1: x".to_owned(), "b.md:2: y".to_owned()],
        );
        assert!(
            two.starts_with("2 problem(s) in the figures' digits:\n  a.md:1: x\n  b.md:2: y\n")
        );
        assert_eq!(
            two.lines().last(),
            Some("2 problem(s) in the figures' digits, each above with where it is")
        );
    }

    /// A workspace in a temporary directory holding `files`, as (path, contents).
    fn workspace(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (path, text) in files {
            let path = dir.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        dir
    }

    const SUMMARY_TWO_PAGES: &str =
        "# Summary\n\n[Start here](start-here.md)\n\n- [Gravity](physics/gravity.md)\n";

    fn problems(files: &[(&str, &str)]) -> Vec<String> {
        let dir = workspace(files);
        check_sources(dir.path()).unwrap().problems
    }

    #[test]
    fn the_site_passes() {
        let report = check_sources(&crate::designs::root().unwrap()).unwrap();
        assert!(
            report.problems.is_empty(),
            "{}",
            failure("the site's pages", &report.problems)
        );
        assert!(report.pages >= 19, "{} pages", report.pages);
    }

    #[test]
    fn every_page_is_held_to_the_writing_rules() {
        // The site's pages keep the same writing rules as the READMEs (#476, ADR-295): a page
        // with a long note, a column of numbers headed by code and a joined name fails each.
        let long = vec!["word"; words::MOST_WORDS + 1].join(" ");
        let page = format!(
            "# A page\n\n> {long}\n\n| case | `apogee_agl_m` |\n|---|---:|\n| a | 1.5 m |\n\n\
             The Dormand–Prince pair, 1500 m up on 2026-10-04.\n"
        );
        let root = crate::designs::root().unwrap();
        let problems = page_rules(&root, "a-page.md", &page, &[], &BTreeSet::new());
        for rule in [
            "a note of 121 words",
            "has no label",
            "joins two words",
            "four or more digits ungrouped",
            "is an ISO date in prose",
        ] {
            assert!(
                problems.iter().any(|(_, message)| message.contains(rule)),
                "{rule}: {problems:#?}"
            );
        }
    }

    /// The pages and the READMEs both read the role rule (#1681): a short name first used
    /// unspelled fails through [`word_rules`], as each shows the text.
    #[test]
    fn the_word_rules_hold_the_role_names() {
        for renderer in [words::Renderer::Site, words::Renderer::GitHub] {
            let found = word_rules("Ask first.\n\nThe RSO decides.\n", renderer);
            assert_eq!(found.len(), 1, "{found:?}");
            assert_eq!(found[0].0, 3, "{found:?}");
            assert!(found[0].1.contains("`RSO` is used before"), "{found:?}");
            assert!(word_rules("The range safety officer (RSO) decides.\n", renderer).is_empty());
        }
    }

    #[test]
    fn the_readmes_pass() {
        // The READMEs keep the site's writing rules (#476, ADR-295).
        let problems = check_readmes(&crate::designs::root().unwrap());
        assert!(problems.is_empty(), "{}", failure("the READMEs", &problems));
        // A README with a joined name fails, and one missing fails too.
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("crates/hpr-py")).unwrap();
        fs::write(dir.path().join("README.md"), "The Dormand–Prince pair.\n").unwrap();
        let problems = check_readmes(dir.path());
        assert_eq!(problems.len(), 2, "{problems:#?}");
        assert!(problems[0].starts_with("README.md:1: `Dormand–Prince` joins two words"));
        assert!(problems[1].starts_with("crates/hpr-py/README.md: can't be read"));
        // So does a README with a note over 120 words, a cell over 120 words, or a column of
        // numbers headed by a code identifier or by a label without a unit.
        let long = vec!["word"; words::MOST_WORDS + 1].join(" ");
        fs::write(
            dir.path().join("crates/hpr-py/README.md"),
            format!(
                "> {long}\n\n| case | `apogee_agl_m` | HPR Sim |\n|---|---:|---:|\n\
                 | {long} | 1.5 | 2.5 |\n"
            ),
        )
        .unwrap();
        let problems = check_readmes(dir.path());
        assert_eq!(problems.len(), 5, "{problems:#?}");
        assert!(problems[1].starts_with("crates/hpr-py/README.md:1: a note of 121 words"));
        assert!(problems[2].starts_with("crates/hpr-py/README.md:5: a table cell of 121 words"));
        assert!(problems[3].contains("(\"`apogee_agl_m`\") has no label"));
        assert!(problems[4].contains("(\"HPR Sim\") gives no unit"));
        // And a README with an ungrouped figure, an ISO date in its prose, or a figure a
        // breaking space parts from its unit, which a README joins in its source.
        fs::write(
            dir.path().join("crates/hpr-py/README.md"),
            "It reaches 1500 m.\n\nRead on 2026-10-04.\n",
        )
        .unwrap();
        let problems = check_readmes(dir.path());
        assert_eq!(problems.len(), 4, "{problems:#?}");
        assert!(problems[1].starts_with("crates/hpr-py/README.md:1: `1500` in"));
        assert!(problems[2].starts_with("crates/hpr-py/README.md:3: `2026-10-04` is an ISO date"));
        assert!(problems[3].starts_with("crates/hpr-py/README.md:1: `1500 m` in"));
        assert!(problems[3].ends_with("`1500&nbsp;m`"), "{}", problems[3]);
    }

    #[test]
    fn every_page_has_two_to_six_parts() {
        // Two to six parts a page (#384, ADR-234, ADR-343), on every real page.
        let report = check_sources(&crate::designs::root().unwrap()).unwrap();
        assert_eq!(report.sheets.len(), report.pages);
        let problems = parts::part_counts(&report.sheets);
        assert!(problems.is_empty(), "{}", failure(IN_PARTS, &problems));
    }

    #[test]
    fn every_page_opens_with_how_far_to_trust_it() {
        // `web.md`'s "every docs page starts with what works and how far to trust it" (#384), on
        // the real pages: a trust note before the first part, or *In short* on a model page.
        let report = check_sources(&crate::designs::root().unwrap()).unwrap();
        assert!(
            report.openings.is_empty(),
            "{}",
            failure("the site's openings", &report.openings)
        );
    }

    #[test]
    fn a_page_without_a_trust_note_in_its_opening_fails() {
        let note = "> **How far to trust it.** An estimate, checked against 3 flights.\n";
        let page = |opening: &str| format!("# Title\n\nThe lead.\n\n{opening}\n## One\n\nText.\n");
        // The note under the lead, after more of the opening, wrapped, or with a list after its
        // label, passes.
        for opening in [
            note.to_owned(),
            format!("A paragraph.\n\n- an item\n\n{note}"),
            "> **How far to trust\n> it.** Wrapped.\n".to_owned(),
            "> **How far to trust it.**\n>\n> - A list.\n".to_owned(),
        ] {
            assert_eq!(trust_opening(&page(&opening)), None, "{opening}");
        }
        // No note; a note only after the first part; a note in a list, another quote block or a
        // footnote; an alert, even with the label; a label that isn't the note's, or not where the
        // note's is; no part at all.
        for text in [
            page(""),
            format!("{}\n{note}", page("")),
            page(&format!("- {note}")),
            page(&format!("> > {}", &note[2..])),
            page("> [!NOTE]\n> **How far to trust it.** An alert.\n"),
            page("> [!CAUTION]\n> **How far to trust it.** An alert.\n"),
            page(&format!("Body[^1].\n\n[^1]: {note}")),
            page("> **How far to trust the margin.** Text.\n"),
            page("> First. **How far to trust it.** Text.\n"),
            page("> Para.\n>\n> **How far to trust it.** Text.\n"),
            "# Title\n\nThe lead.\n".to_owned(),
        ] {
            // Reported at the first part's heading, or the page's last line without one.
            let line = 1 + text[..text.find("## One").unwrap_or(text.len() - 1)]
                .matches('\n')
                .count();
            let found = trust_opening(&text);
            assert_eq!(found.as_ref().map(|(at, _)| *at), Some(line), "{text}");
            assert!(
                found.unwrap().1.contains("**How far to trust it.**"),
                "{text}"
            );
        }
        // The site's run reports it, on every page but a model page.
        let report = check_sources(
            workspace(&[
                ("docs/SUMMARY.md", SUMMARY_TWO_PAGES),
                ("docs/start-here.md", "# Start here\n\nA lead.\n\n## One\n"),
                ("docs/physics/gravity.md", IN_SHORT_OK),
            ])
            .path(),
        )
        .unwrap();
        assert_eq!(report.openings.len(), 1, "{:?}", report.openings);
        assert!(
            report.openings[0].starts_with("docs/start-here.md:5: no trust note"),
            "{:?}",
            report.openings
        );
    }

    #[test]
    fn model_pages_give_us_units_too() {
        // No page is left out of the units check (#400, M0.9c16): a model page's height in SI
        // alone fails like a guide's, and so does a part's size in millimeters.
        let report = check_sources(
            workspace(&[
                ("docs/SUMMARY.md", SUMMARY_TWO_PAGES),
                (
                    "docs/start-here.md",
                    "# Start here\n\nSee [gravity](physics/gravity.md).\n",
                ),
                (
                    "docs/physics/gravity.md",
                    &format!("{IN_SHORT_OK}\nA 30 m drop onto a 2 mm wall, from a 54 mm motor.\n"),
                ),
            ])
            .path(),
        )
        .unwrap();
        let units: Vec<&String> = report
            .problems
            .iter()
            .filter(|problem| problem.contains("(#400, ADR-210)"))
            .collect();
        assert_eq!(units.len(), 2, "{units:?}");
        assert!(units[0].starts_with("docs/physics/gravity.md:") && units[0].contains("`30 m`"));
        assert!(units[1].contains("`2 mm`"), "{units:?}");
    }

    #[test]
    fn a_consistent_site_passes() {
        let report = check_sources(
            workspace(&[
                ("docs/SUMMARY.md", SUMMARY_TWO_PAGES),
                (
                    "docs/start-here.md",
                    "# Start here\n\nSee [gravity](physics/gravity.md#formulas), \
                     [the decision][adr-003] and [Loft lesson L1][lessons], and [the web](https://example.com).\n\n\
                     ```text\nL1150 M1.8 ADR-001 in a code block are quoted verbatim\n```\n\n\
                     [adr-003]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-003-frames-2026-09-17\n\
                     [lessons]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/loft-lessons.md\n",
                ),
                (
                    "docs/physics/gravity.md",
                    &format!("{IN_SHORT_OK}\nBack to [the start](../start-here.md#start-here), \
                     [here](#formulas), [NGA] as a citation, and [the crate](https://github.com/nrdptel/fusionspace-eridanus/tree/main/crates/).\n\n\
                     ![A plot of gravity](plot%20one.png?raw=true), <neer@example.com>, \
                     [the source](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md?plain=1#adr-003-frames-2026-09-17) \
                     and [raw](https://github.com/nrdptel/fusionspace-eridanus/raw/main/crates/README.md).\n"),
                ),
                ("docs/physics/plot one.png", "png"),
                ("docs/DECISIONS.md", "# Decisions\n\n## ADR-003: Frames (2026-09-17)\n"),
                ("docs/research/loft-lessons.md", "# Lessons\n"),
                ("crates/README.md", "crates\n"),
            ])
            .path(),
        )
        .unwrap();
        assert_eq!(report.problems, Vec::<String>::new());
        // The summary's two links count too; the email address is on the web.
        assert_eq!((report.pages, report.links, report.web), (2, 13, 2));
    }

    #[test]
    fn broken_links_are_reported_exactly() {
        let page = "# Start here\n\n\
                    [a](missing.md)\n\
                    [b](physics/gravity.md#nowhere)\n\
                    [c](../ROADMAP.md)\n\
                    [d](notes.md)\n\
                    [e](/physics/gravity.md)\n\
                    [f](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/nope.rs)\n\
                    [g](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-999)\n\
                    [h][undefined]\n\
                    [i](#nowhere)\n\
                    [j](physics)\n\
                    [k](SUMMARY.md)\n\n\
                    ## Drag ([a link](physics/gravity.md))\n";
        assert_eq!(
            problems(&[
                ("docs/SUMMARY.md", SUMMARY_TWO_PAGES),
                ("docs/start-here.md", page),
                ("docs/physics/gravity.md", IN_SHORT_OK),
                ("docs/notes.md", "# Notes\n"),
                ("docs/DECISIONS.md", "# Decisions\n\n## ADR-001: One\n"),
                ("ROADMAP.md", "# Roadmap\n"),
            ]),
            [
                // What is wrong on the page itself comes first, then its links, each by line.
                "docs/start-here.md:10: `[undefined]` is used as a link, and no `[undefined]: ...` \
                 defines it",
                "docs/start-here.md:15: a link inside a heading: mdBook already makes each \
                 heading a link, and a link inside a link is invalid HTML; move it to the text \
                 below",
                "docs/start-here.md:3: link `missing.md`: no page `docs/missing.md`",
                "docs/start-here.md:4: link `physics/gravity.md#nowhere`: \
                 `docs/physics/gravity.md` has no heading or `<a id>` with the anchor `#nowhere`",
                "docs/start-here.md:5: link `../ROADMAP.md`: leaves `docs/`, which the site can't \
                 follow: link it by its GitHub URL, https://github.com/nrdptel/fusionspace-eridanus/blob/main/...",
                "docs/start-here.md:6: link `notes.md`: `docs/notes.md` is not a page of the site \
                 (SUMMARY.md doesn't list it): link it by its GitHub URL, \
                 https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/notes.md",
                "docs/start-here.md:7: link `/physics/gravity.md`: an absolute path means \
                 different things on GitHub and on the site; use a relative link",
                "docs/start-here.md:8: link \
                 `https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/nope.rs`: no \
                 `crates/nope.rs` in the repository",
                "docs/start-here.md:9: link \
                 `https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-999`: \
                 `docs/DECISIONS.md` has no heading or `<a id>` with the anchor `#adr-999`",
                "docs/start-here.md:11: link `#nowhere`: `docs/start-here.md` has no heading or \
                 `<a id>` with the anchor `#nowhere`",
                "docs/start-here.md:12: link `physics`: `docs/physics` is a directory, which has \
                 no page on the site",
                "docs/start-here.md:13: link `SUMMARY.md`: `docs/SUMMARY.md` is the site's table \
                 of contents, which mdBook doesn't write as a page",
            ]
        );
    }

    #[test]
    fn the_changelogs_links_are_checked_by_the_sites_address() {
        let changelog = "# Changelog\n\n\
                         ## 0.1.0\n\n\
                         [a](https://hpr.fusionspace.co/physics/gravity.html#formulas)\n\
                         [b](https://hpr.fusionspace.co/physics/gravity.html#nowhere)\n\
                         [c](https://hpr.fusionspace.co/missing.html)\n\
                         [d](https://hpr.fusionspace.co/physics/)\n\
                         [e](https://hpr.fusionspace.co/api/hpr/index.html)\n\
                         [f](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/nope.rs)\n\
                         [g](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-001-one)\n\
                         [h](docs/start-here.md)\n\
                         [i](#010)\n\
                         [j](#nowhere)\n\
                         [k](https://example.com) and M1.8 bare.\n\
                         [l](http://hpr.fusionspace.co/missing.html)\n\
                         [m](HTTPS://hpr.fusionspace.co/start-here.html)\n\
                         [n](https://hpr.fusionspace.co/nope%2F..%2Fstart-here.html)\n\
                         [o](https://hpr.fusionspace.co/)\n\
                         [p](https://hpr.fusionspace.co/index.html)\n\
                         [q](https://hpr.fusionspace.co/notes.html)\n\
                         [r](https://hpr.fusionspace.co/start-here.html?x=1#start-here)\n\
                         [s](https://hpr.fusionspace.co/start-here.html)\n\
                         [t](http://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/nope.rs)\n\
                         [u](https://github.com/nrdptel/fusionspace-eridanus/blob/main/CHANGELOG.md#010)\n\
                         [v](https://nrdptel.github.io/fusionspace-eridanus/start-here.html)\n";
        let found = problems(&[
            ("docs/SUMMARY.md", SUMMARY_TWO_PAGES),
            ("docs/start-here.md", "# Start here\n"),
            ("docs/physics/gravity.md", IN_SHORT_OK),
            ("docs/DECISIONS.md", "# Decisions\n\n## ADR-001: One\n"),
            ("docs/notes.md", "# Notes\n"),
            ("CHANGELOG.md", changelog),
        ]);
        let page = "a link by the site's address names a page by its own name, as \
                    https://hpr.fusionspace.co/start-here.html";
        assert_eq!(
            found,
            [
                "CHANGELOG.md:15: bare label `M1.8`: make it a link, with a few words saying \
                 what it is (ADR-016). A motor designation is written in full, such as `L1150R`, \
                 and a certification level in words, such as \"Level 2\"",
                "CHANGELOG.md:6: link \
                 `https://hpr.fusionspace.co/physics/gravity.html#nowhere`: \
                 `docs/physics/gravity.md` has no heading or `<a id>` with the anchor `#nowhere`",
                "CHANGELOG.md:7: link `https://hpr.fusionspace.co/missing.html`: no page \
                 `docs/missing.md`",
                &format!("CHANGELOG.md:8: link `https://hpr.fusionspace.co/physics/`: {page}"),
                "CHANGELOG.md:9: link `https://hpr.fusionspace.co/api/hpr/index.html`: \
                 the API reference is checked only in the built site: link the guide's page that \
                 links it",
                "CHANGELOG.md:10: link \
                 `https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/nope.rs`: no \
                 `crates/nope.rs` in the repository",
                "CHANGELOG.md:12: link `docs/start-here.md`: a release's notes are copied from \
                 CHANGELOG.md, where a relative link breaks: link a page by the site's address, \
                 https://hpr.fusionspace.co/..., and a file by its GitHub URL, \
                 https://github.com/nrdptel/fusionspace-eridanus/blob/main/...",
                "CHANGELOG.md:13: link `#010`: a link to a heading of CHANGELOG.md breaks in a \
                 release's notes: link it by its GitHub URL, \
                 https://github.com/nrdptel/fusionspace-eridanus/blob/main/CHANGELOG.md#...",
                "CHANGELOG.md:14: link `#nowhere`: a link to a heading of CHANGELOG.md breaks in \
                 a release's notes: link it by its GitHub URL, \
                 https://github.com/nrdptel/fusionspace-eridanus/blob/main/CHANGELOG.md#...",
                "CHANGELOG.md:16: link `http://hpr.fusionspace.co/missing.html`: a link to \
                 the site is checked only when written by the site's address, \
                 https://hpr.fusionspace.co/...",
                "CHANGELOG.md:17: link `HTTPS://hpr.fusionspace.co/start-here.html`: a \
                 link to the site is checked only when written by the site's address, \
                 https://hpr.fusionspace.co/...",
                &format!(
                    "CHANGELOG.md:18: link \
                     `https://hpr.fusionspace.co/nope%2F..%2Fstart-here.html`: {page}"
                ),
                &format!("CHANGELOG.md:19: link `https://hpr.fusionspace.co/`: {page}"),
                &format!("CHANGELOG.md:20: link `https://hpr.fusionspace.co/index.html`: {page}"),
                "CHANGELOG.md:21: link `https://hpr.fusionspace.co/notes.html`: \
                 `docs/notes.md` is not a page of the site (SUMMARY.md doesn't list it): link it \
                 by its GitHub URL, https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/notes.md",
                "CHANGELOG.md:24: link \
                 `http://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/nope.rs`: a link to the \
                 repository is checked only when written by its URL, \
                 https://github.com/nrdptel/fusionspace-eridanus/...",
                "CHANGELOG.md:26: link \
                 `https://nrdptel.github.io/fusionspace-eridanus/start-here.html`: a link to the \
                 site is checked only when written by the site's address, \
                 https://hpr.fusionspace.co/...",
            ]
        );
    }

    /// The changelog has an entry for the version the workspace builds, which every crate, the
    /// command line and the Python package share (ADR-162 §2).
    #[test]
    fn the_changelog_has_an_entry_for_the_workspaces_version() {
        let root = crate::designs::root().unwrap();
        let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
        let manifest: toml::Table = manifest.parse().unwrap();
        let version = manifest["workspace"]["package"]["version"]
            .as_str()
            .expect("Cargo.toml's [workspace.package] has a version");
        let changelog = fs::read_to_string(root.join(CHANGELOG)).unwrap();
        assert!(
            headings(&changelog, Some(HeadingLevel::H2))
                .iter()
                .any(|heading| heading.split_whitespace().next() == Some(version)),
            "{CHANGELOG} has no `## {version}` entry"
        );
    }

    #[test]
    fn bare_labels_fail_and_linked_ones_pass() {
        let page = "# Start here\n\n\
                    Loft lesson L12 is bare.\n\
                    So is ADR-008.\n\
                    And `M1.5b` in code.\n\
                    | table | M2.1b1 |\n|---|---|\n\n\
                    ## Heading for M1.8\n\n\
                    [Loft lesson L12](https://example.com), [ADR-008][d] and [M1.5b](https://example.com) \
                    are links.\n\n\
                    ```text\nL12 in a fenced block is quoted verbatim\n```\n\n\
                    L1150R and M1297 are motors, Mach 1.8 a speed, XL12 and L12x and M2 and ADR- nothing.\n\n\
                    ![A diagram for ADR-008](x.png)\n\n\
                    <details>\nThe L12 fix <!-- and L13, which no reader sees -->\n</details>\n\n\
                    [d]: https://example.com\n";
        let found = problems(&[
            ("docs/SUMMARY.md", "[Start here](start-here.md)\n"),
            ("docs/start-here.md", page),
            ("docs/x.png", "png"),
        ]);
        let labels: Vec<(&str, &str)> = found
            .iter()
            .map(|problem| {
                let (at, rest) = problem.split_once(": bare label `").unwrap();
                (at, rest.split_once('`').unwrap().0)
            })
            .collect();
        assert_eq!(
            labels,
            [
                ("docs/start-here.md:3", "L12"),
                ("docs/start-here.md:4", "ADR-008"),
                ("docs/start-here.md:5", "M1.5b"),
                ("docs/start-here.md:6", "M2.1b1"),
                ("docs/start-here.md:9", "M1.8"),
                ("docs/start-here.md:19", "ADR-008"),
                ("docs/start-here.md:22", "L12"),
            ]
        );
    }

    /// The lines [`trust_notes`] reports on `page`.
    fn trust_lines(page: &str) -> Vec<usize> {
        trust_notes(page)
            .into_iter()
            .map(|(line, _)| line)
            .collect()
    }

    #[test]
    fn a_trust_note_in_its_shape_passes() {
        let page = "# A page\n\n\
                    > **How far to trust it.** A simulation, not validated. Checked against 7\n\
                    > flights: 6.04% apart on average. Rely on your own log.\n\n\
                    > **How far to trust it.**\n>\n> - A list, after the label alone.\n\n\
                    - > **How far to trust it.** A note inside a list item.\n\n\
                    It says how far to trust each result, in lower case, as prose.\n\n\
                    > **Note.** A quote block that says nothing is **not validated** in its opening.\n\n\
                    ## Accuracy of the margin\n\n\
                    `**How far to trust it:**` and `## How far to trust it` in code.\n\n\
                    ```text\n**How far to trust the margin.**\nHow far to trust it:\n\
                    > **The numbers are not validated.**\n```\n\n\
                    <!-- How far to trust it: in a comment no reader sees -->\n";
        assert_eq!(trust_notes(page), Vec::<(usize, String)>::new());
        // Through the site's checks too, on a page of the summary.
        assert_eq!(
            problems(&[
                ("docs/SUMMARY.md", "[Start here](start-here.md)\n"),
                ("docs/start-here.md", page),
            ]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn the_trust_label_anywhere_but_a_notes_opening_fails() {
        let page = "# A page\n\n\
                    > **How far to trust these numbers.** A variant label.\n\n\
                    **How far to trust it.** The right words, outside a quote block.\n\n\
                    > A quote block that opens otherwise.\n>\n> **How far to trust it.** Later.\n\n\
                    > Text, then **How far to trust it.** in the middle.\n\n\
                    A paragraph. **how far to trust it:** in bold, in lower case.\n\n\
                    A paragraph. How far to trust it: in plain text.\n\n\
                    See [How far to trust it](x.md) as a link's text.\n";
        let found = trust_notes(page);
        assert_eq!(
            found.iter().map(|(line, _)| *line).collect::<Vec<_>>(),
            [3, 5, 9, 11, 13, 15, 17]
        );
        assert!(
            found[..5]
                .iter()
                .all(|(_, why)| why.starts_with("the bold label")),
            "{found:?}"
        );
        assert!(
            found[5..]
                .iter()
                .all(|(_, why)| why.starts_with("the label \"How far to trust\" in plain text")),
            "{found:?}"
        );
        // The site's checks report it with the page and the line.
        let reported = problems(&[
            ("docs/SUMMARY.md", "[Start here](start-here.md)\n"),
            (
                "docs/start-here.md",
                "# Start here\n\n**How far to trust it.** Bare.\n",
            ),
        ]);
        assert_eq!(reported.len(), 1, "{reported:?}");
        assert!(
            reported[0].starts_with("docs/start-here.md:3: the bold label"),
            "{reported:?}"
        );
    }

    #[test]
    fn a_trust_note_wrapped_across_lines_passes() {
        assert_eq!(
            trust_notes("> **How far to trust\n> it.** A real note.\n"),
            Vec::<(usize, String)>::new()
        );
    }

    #[test]
    fn a_plain_label_wrapped_across_lines_fails() {
        let found = trust_notes("Prose. How far to\ntrust it: plain.\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, 1);
        assert!(
            found[0]
                .1
                .starts_with("the label \"How far to trust\" in plain text"),
            "{found:?}"
        );
    }

    #[test]
    fn a_bold_label_wrapped_across_lines_fails() {
        let found = trust_notes("Prose **How far to\ntrust the margin.** bold.\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0]
                .1
                .starts_with("the bold label \"How far to trust the margin.\""),
            "{found:?}"
        );
    }

    #[test]
    fn a_not_validated_opener_wrapped_across_lines_fails() {
        let found = trust_notes("> **The numbers are not\n> validated.** Old opener.\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0]
                .1
                .starts_with("a quote block opens with \"The numbers are not validated.\""),
            "{found:?}"
        );
    }

    #[test]
    fn a_plain_label_split_by_emphasis_fails() {
        let found = trust_notes("How *far* to trust it.\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0]
                .1
                .starts_with("the label \"How far to trust\" in plain text"),
            "{found:?}"
        );
        // Bold that covers only part of the label leaves the label in plain text.
        let found = trust_notes("How far **to trust** it.\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.starts_with("the label"), "{found:?}");
    }

    #[test]
    fn a_heading_named_for_the_trust_note_fails() {
        let page = "# A page\n\n## How far to trust the margin\n\nText.\n\n\
                    ### How far to trust `hpr sim`\n\nText.\n\n#### Accuracy of the margin\n";
        let found = trust_notes(page);
        assert_eq!(
            found.iter().map(|(line, _)| *line).collect::<Vec<_>>(),
            [3, 7]
        );
        assert!(
            found[0]
                .1
                .starts_with("the heading \"How far to trust the margin\" opens with"),
            "{found:?}"
        );
        assert!(
            found[1]
                .1
                .starts_with("the heading \"How far to trust hpr sim\" opens with"),
            "{found:?}"
        );
    }

    #[test]
    fn a_quote_block_that_opens_not_validated_fails() {
        let page = "# A page\n\n\
                    > **The numbers this example prints are not validated.** They match a\n\
                    > second program's.\n\n\
                    > **The files are exact, the flight is Not Validated.** Copies.\n\n\
                    > **How far to trust it.** A simulation, not validated: a later **not\n\
                    > validated** in bold is the note's own words.\n";
        let found = trust_notes(page);
        assert_eq!(
            found.iter().map(|(line, _)| *line).collect::<Vec<_>>(),
            [3, 6]
        );
        assert!(
            found
                .iter()
                .all(|(_, why)| why.starts_with("a quote block opens with \"The")),
            "{found:?}"
        );
        assert_eq!(
            trust_lines("> **How far to trust it.** Not validated.\n"),
            [0usize; 0]
        );
    }

    #[test]
    fn labels_are_whole_words() {
        assert_eq!(
            labels("L10, ADR-008 and M1.5b's; L41–L43; M0.4a-e; M2.1b1. (L7)"),
            [
                "L10", "ADR-008", "M1.5b", "L41", "L43", "M0.4a", "M2.1b1", "L7"
            ]
        );
        assert_eq!(
            labels(
                "L1150R M1297 Mach 1.8 ADR- XL10 L10x M1 M1.x ADR-7b L 1 M.1 ML1 eq. A1.3 A2.1b"
            ),
            Vec::<&str>::new()
        );
        // A certification level looks like a lesson, so pages write "Level 2" (ADR-016).
        assert_eq!(labels("an L2 certified flyer"), ["L2"]);
    }

    #[test]
    fn math_that_only_github_renders_fails_and_dollar_math_passes() {
        let page = "# Start here\n\n$$x = 1$$\n\nInline $\\alpha$ too.\n\n```math\nx\n```\n\n\
                    Unicode `γ = GM/r²`, a price of $5, and $5 and $10 and $5-$10 are fine.\n\n\
                    But $F = ma$ is math,\n\nand so is $`x^2`$ and $\\{x\\}$.\n";
        let found = problems(&[
            ("docs/SUMMARY.md", "[Start here](start-here.md)\n"),
            ("docs/start-here.md", page),
        ]);
        let lines: Vec<&str> = found
            .iter()
            .map(|problem| problem.split_once(": GitHub renders").unwrap().0)
            .collect();
        assert_eq!(
            lines,
            // The ```` ```math ```` block and `` $`x^2`$ ``; `$$`, `$\\alpha$`, `$F = ma$` and
            // `$\\{x\\}$` are the site's own math, and the prices are prose.
            ["docs/start-here.md:7", "docs/start-here.md:15"]
        );
    }

    #[test]
    fn every_model_and_format_page_is_in_the_summary() {
        assert_eq!(
            problems(&[
                ("docs/SUMMARY.md", SUMMARY_TWO_PAGES),
                ("docs/start-here.md", "# Start here\n"),
                ("docs/physics/gravity.md", IN_SHORT_OK),
                ("docs/physics/wind.md", "# Wind\n"),
                ("docs/format/eng.md", "# eng\n"),
            ]),
            [
                "docs/physics/wind.md: not in docs/SUMMARY.md, so the site doesn't show it",
                "docs/format/eng.md: not in docs/SUMMARY.md, so the site doesn't show it",
            ]
        );
    }

    /// A model page's opening, as the check wants it.
    const IN_SHORT_OK: &str = "# Gravity\n\n## In short\n\n\
                               - **What it models:** the pull of the Earth.\n\
                               - **Sources:** the NGA's standard.\n\
                               - **How well it is validated:** against its printed values.\n\
                               - **What it leaves out:** the Moon.\n\n\
                               ## Formulas\n";

    /// The line and first words of each problem on a site whose one model page is `gravity`.
    fn in_short_problems(gravity: &str) -> Vec<String> {
        problems(&[
            ("docs/SUMMARY.md", SUMMARY_TWO_PAGES),
            ("docs/start-here.md", "# Start here\n"),
            ("docs/physics/gravity.md", gravity),
        ])
        .iter()
        .map(|problem| {
            problem
                .split(": a model page opens")
                .next()
                .unwrap()
                .to_owned()
        })
        .collect()
    }

    #[test]
    fn a_conversion_doesnt_trace_a_number() {
        // *In short*'s 98.4 m must be an SI figure in the rest of the page: the 98.4 ft that
        // converts a 30 m drop is not one (#400). With the meters there, it is traced.
        let page = |rest: &str| {
            IN_SHORT_OK.replace(
                "against its printed values.",
                "within 98.4 m (323 ft) of its printed values.",
            ) + rest
        };
        let untraced = in_short_problems(&page("\nA 30 m (98.4 ft) drop.\n"));
        assert_eq!(untraced.len(), 1, "{untraced:?}");
        assert!(untraced[0].contains("98.4"), "{untraced:?}");
        assert_eq!(
            in_short_problems(&page("\nA 98.4 m (323 ft) drop.\n")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_model_page_without_in_short_fails() {
        assert_eq!(in_short_problems(IN_SHORT_OK), Vec::<String>::new());
        // A loose list, links and code in the answers, a label wrapped over two lines, and nothing
        // after the list are fine too.
        assert_eq!(
            in_short_problems(
                "# Gravity\n\n## In short\n\n- **What it models:** `γ(φ, h)`.\n\n\
                 - **Sources:** [NGA](https://example.com).\n\n\
                 - **How well it is\n  validated:** [well](#in-short).\n\n\
                 - **What it leaves out:** tides,\n  - and the Moon.\n"
            ),
            Vec::<String>::new()
        );
        // The lead, one paragraph, may stand between the title and *In short*; no more.
        assert_eq!(
            in_short_problems(&IN_SHORT_OK.replace(
                "# Gravity\n\n",
                "# Gravity\n\nThe pull a rocket feels, by place.\n\n"
            )),
            Vec::<String>::new()
        );
        for (page, problem) in [
            (
                "# Gravity\n\nCode: `hpr_core::gravity`.\n\n## Formulas\n",
                "docs/physics/gravity.md:5: the first section is `## Formulas`, not `## In short`",
            ),
            (
                "# Gravity\n\nThe lead.\n\nA second paragraph.\n\n## In short\n",
                "docs/physics/gravity.md:5: the title is not followed by `## In short`",
            ),
            (
                "Gravity, with no title.\n",
                "docs/physics/gravity.md:1: the page doesn't open with its title, `# ...`",
            ),
            (
                "# Gravity\n\n## Formulas\n\n## In short\n",
                "docs/physics/gravity.md:3: the first section is `## Formulas`, not `## In short`",
            ),
            (
                "# Gravity\n\n### In short\n",
                "docs/physics/gravity.md:3: the title is not followed by `## In short`",
            ),
            (
                "# Gravity\n\n## In short\n\nIt pulls.\n",
                "docs/physics/gravity.md:5: `## In short` doesn't open with a bulleted list",
            ),
            (
                "# Gravity\n\n## In short\n\n1. **What it models:** the pull.\n",
                "docs/physics/gravity.md:5: `## In short` doesn't open with a bulleted list",
            ),
            (
                &IN_SHORT_OK.replace("## Formulas", "More words."),
                "docs/physics/gravity.md:10: `## In short` holds more than its list; move the \
                 rest under a heading of its own",
            ),
            // A lower heading doesn't end the section.
            (
                &IN_SHORT_OK.replace("## Formulas", "### Also\n\nMore words."),
                "docs/physics/gravity.md:10: `## In short` holds more than its list; move the \
                 rest under a heading of its own",
            ),
            (
                &IN_SHORT_OK.replace("the Moon.", ""),
                "docs/physics/gravity.md:8: `**What it leaves out:**` has no answer after it",
            ),
            (
                &IN_SHORT_OK.replace("the Moon.", "."),
                "docs/physics/gravity.md:8: `**What it leaves out:**` has no answer after it",
            ),
            (
                &IN_SHORT_OK.replace("**Sources:**", "Sources:"),
                "docs/physics/gravity.md:6: an item doesn't open with its label in bold",
            ),
            (
                &IN_SHORT_OK.replace("**Sources:**", "**Sources**:"),
                "docs/physics/gravity.md:5: its items open with `**What it models:**`, \
                 `**Sources**`, `**How well it is validated:**`, `**What it leaves out:**`",
            ),
            (
                &IN_SHORT_OK.replace("- **What it leaves out:** the Moon.\n", ""),
                "docs/physics/gravity.md:5: its items open with `**What it models:**`, \
                 `**Sources:**`, `**How well it is validated:**`",
            ),
        ] {
            assert_eq!(in_short_problems(page), [problem], "{page}");
        }
        // Only model pages open with it: not *Start here*, and not a file format's page.
        assert_eq!(
            problems(&[
                (
                    "docs/SUMMARY.md",
                    "[Start here](start-here.md)\n- [eng](format/eng.md)\n"
                ),
                ("docs/start-here.md", "# Start here\n\nWords.\n"),
                ("docs/format/eng.md", "# eng\n\nWords.\n"),
            ]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn in_short_quotes_only_numbers_its_page_or_links_give() {
        let page = |validated: &str| {
            IN_SHORT_OK
                .replace("against its printed values.", validated)
                .replace(
                    "## Formulas\n",
                    "## Formulas\n\nTable 3.6, to 1e-6.\n\n[wind]: wind.md\n",
                )
        };
        let found = |validated: &str| {
            problems(&[
                (
                    "docs/SUMMARY.md",
                    "[Start here](start-here.md)\n- [Gravity](physics/gravity.md)\n\
                     - [Wind](physics/wind.md)\n",
                ),
                ("docs/start-here.md", "# Start here\n"),
                ("docs/physics/gravity.md", &page(validated)),
                (
                    "docs/physics/wind.md",
                    &IN_SHORT_OK.replace("## Formulas\n", "## Tests\n\nWithin 0.28%.\n"),
                ),
            ])
        };
        // From the page's own body, or from a page the item links, by reference or inline.
        assert_eq!(found("Table 3.6, to 1e-6."), Vec::<String>::new());
        assert_eq!(
            found("drift within 0.28% ([Wind][wind])."),
            Vec::<String>::new()
        );
        assert_eq!(
            found("to 1e-7, and within 0.29% ([Wind](wind.md))."),
            [
                "docs/physics/gravity.md:7: `1e-7` is not in the rest of this page, or in a file \
                 this item links to: link where the number comes from (a model page, the report, \
                 a case file), and quote it as it is there",
                "docs/physics/gravity.md:7: `0.29%` is not in the rest of this page, or in a file \
                 this item links to: link where the number comes from (a model page, the report, \
                 a case file), and quote it as it is there",
            ]
        );
        // A linked model page's own *In short* is not a source: that would trace a summary to a
        // summary.
        assert_eq!(
            problems(&[
                (
                    "docs/SUMMARY.md",
                    "[Start here](start-here.md)\n- [Gravity](physics/gravity.md)\n\
                     - [Wind](physics/wind.md)\n",
                ),
                ("docs/start-here.md", "# Start here\n"),
                (
                    "docs/physics/gravity.md",
                    &IN_SHORT_OK.replace("printed values.", "values, 0.28% ([Wind](wind.md))."),
                ),
                (
                    "docs/physics/wind.md",
                    &IN_SHORT_OK.replace("printed values.", "values, 0.28% (in short only)."),
                ),
            ])
            .iter()
            .map(|problem| problem.split(" is not in").next().unwrap())
            .collect::<Vec<_>>(),
            [
                "docs/physics/gravity.md:7: `0.28%`",
                "docs/physics/wind.md:7: `0.28%`"
            ]
        );
    }

    #[test]
    fn numbers_are_read_as_a_reader_would_check_them() {
        let read = |text: &str| -> Vec<String> {
            quoted(text)
                .iter()
                .filter(|number| number.is_checked())
                .map(ToString::to_string)
                .collect()
        };
        assert_eq!(
            read(
                "Within 3% on 30 numbers; +2.865% and −10% to +19%; 1e-6, 2e−16, 1E-9 and 1,708 \
                 motors; RocketPy 1.13.0 and 2026-09-17."
            ),
            [
                "3%", "30", "+2.865%", "-10%", "+19%", "1e-6", "2e-16", "1E-9", "1708", "1.13.0",
                "2026", "09", "17"
            ]
        );
        // A decimal or exponent glued to its unit is a number; powers of ten in superscripts are
        // one number with their base.
        assert_eq!(
            read("12.5m, 3048m, 20kg, 1.2 × 10⁻⁶, 10⁻¹² and 2²⁰ samples"),
            ["12.5", "3048", "20", "1.2×10⁻⁶", "10⁻¹²", "2²⁰"]
        );
        // A hyphen that joins two words is no minus sign.
        assert_eq!(read("10-20%, WGS-84 and x −5%"), ["10", "20%", "84", "-5%"]);
        assert_eq!(
            read("6-DOF, Level 2, 3 fins, M1.8, C_D0, v0.5.4, L1150R, 3D, 21st, x2.5, #39 and 4."),
            Vec::<String>::new()
        );
        // Commas separate thousands only before exactly three digits.
        assert_eq!(read("0.5,12.3"), ["0.5", "12.3"]);
        let one = |text: &str| quoted(text).remove(0);
        let found =
            |page: &str, source: &str| quoted(source).iter().any(|there| one(page).matches(there));
        assert!(found("+2.865%", "at +2.865% against"));
        assert!(found("2.865%", "at +2.865% against"));
        assert!(found("2e−16", "to 2e-16"));
        assert!(!found("−2.865%", "at +2.865% against"));
        assert!(!found("30%", "5 cases, 30 metrics"));
        assert!(!found("2.865", "2.865e-3"));
        assert!(!found("2.8", "2.865"));
        assert!(!found("30", "M30 and 130"));
    }

    /// A site with an Accuracy page, one model page and a report of the cases `alpha` and `beta`.
    fn accuracy_problems(accuracy: &str, extra: &[(&str, &str)]) -> Vec<String> {
        let gravity = format!("{IN_SHORT_OK}\nIt is 9.780 m/s² at the equator, to 1e-6.\n");
        let mut files = vec![
            (
                "docs/SUMMARY.md",
                "[Start here](start-here.md)\n[Accuracy](accuracy.md)\n\
                 - [Gravity](physics/gravity.md)\n",
            ),
            ("docs/start-here.md", "# Start here\n\nIt is 12.5% off.\n"),
            ("docs/accuracy.md", accuracy),
            ("docs/physics/gravity.md", gravity.as_str()),
            (
                "validation/reports/latest.md",
                "# Report\n\n5 cases.\n\n| case | metric | hpr | difference |\n|---|---|---|---|\n\
                 | alpha | drift_m | 1.0 | +2.865% |\n| alpha | time_s | 2.0 | -0.019% |\n\
                 | beta | drift_m | 3.0 | +0.075% |\n",
            ),
        ];
        files.extend_from_slice(extra);
        problems(&files)
    }

    const REPORT_LINK: &str =
        "https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/latest.md";

    /// The link to [`accuracy_problems`]'s one model page that *Accuracy* must have.
    const GRAVITY: &str = "[Gravity](physics/gravity.md).\n\n";

    /// A results table giving all of [`accuracy_problems`]'s report, as it should.
    const RESULTS: &str = "| case | drift (`drift_m`) | time (`time_s`) |\n|---|---:|---:|\n\
                           | [`alpha`][report] | +2.865% | −0.019% |\n\
                           | [`beta`][report] | +0.075% | |\n\n\
                           [report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/latest.md\n";

    #[test]
    fn the_accuracy_page_traces_every_number_it_quotes() {
        let page = format!(
            "# Accuracy\n\n\
             The descent agrees within +2.865% ([the report]({REPORT_LINK})).\n\n\
             Gravity matches to 1e-6 ([Gravity](physics/gravity.md)).\n\n\
             Gravity matches to 1e-7 ([Gravity](physics/gravity.md)).\n\n\
             | model | how well |\n|---|---|\n\
             | [Gravity](physics/gravity.md) | 9.780 and 9.781 |\n\n\
             - An item quoting 12.5% with no link.\n\
             - Level 2, 6-DOF, 3 fins and `0.123` in code are not quoted numbers.\n\
             - Nor is a block of code in an item:\n\n  ```text\n  apogee 1234.5 m\n  ```\n\n\
             A link to this page is no source: 9.99% ([below](#details)), nor is a guide page: \
             12.5% ([Start here](start-here.md)).\n\n\
             Numbers in link text count: [within 9.98%](physics/gravity.md).\n\n\
             Nothing glues numbers: 9.780<br>1e-6 and 9[.](physics/gravity.md)780 \
             ([Gravity](physics/gravity.md)).\n\n\
             {RESULTS}\n\
             ## Details\n\nNo numbers here.\n\n## Within 88.8% everywhere\n"
        );
        let found: Vec<String> = accuracy_problems(&page, &[])
            .iter()
            .map(|problem| problem.split(" is not in").next().unwrap().to_owned())
            .collect();
        assert_eq!(
            found,
            [
                "docs/accuracy.md:7: `1e-7`",
                "docs/accuracy.md:11: `9.781`",
                "docs/accuracy.md:13: `12.5%`",
                "docs/accuracy.md:21: `9.99%`",
                "docs/accuracy.md:21: `12.5%`",
                "docs/accuracy.md:23: `9.98%`",
                // `9[.](...)780` is `9` and `780`, not `9.780`.
                "docs/accuracy.md:25: `780`",
                "docs/accuracy.md:38: a heading quotes `88.8%`, and can't link where it comes \
                 from: move the number to the text below",
            ]
        );
    }

    #[test]
    fn the_pages_that_sum_up_the_report_trace_what_they_quote_from_it() {
        const ADR_028: &str =
            "https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0028-drag.md";
        let start = format!(
            "# Start here\n\n\
             The descent agrees within +2.865% ([report]({REPORT_LINK})).\n\n\
             Heights differ by +2.856% ([report]({REPORT_LINK})).\n\n\
             It is 12.5% off, citing nothing.\n\n\
             Apogees from −6.985% ([report]({REPORT_LINK}), [a decision]({ADR_028})).\n\n\
             ## Within 88.8% everywhere\n"
        );
        let found: Vec<String> = accuracy_problems(
            &format!("# Accuracy\n\n{GRAVITY}{RESULTS}"),
            &[
                ("docs/start-here.md", &start),
                (
                    "docs/decisions/0028-drag.md",
                    "# ADR-028\n\nApogee −6.985%.\n",
                ),
            ],
        )
        .iter()
        .map(|problem| problem.split(" is not in").next().unwrap().to_owned())
        .collect();
        // The decision record holds −6.985%, an older run's figure, but only the report counts.
        assert_eq!(
            found,
            [
                "docs/start-here.md:5: `+2.856%`",
                "docs/start-here.md:9: `-6.985%`"
            ]
        );
    }

    #[test]
    fn a_pages_number_may_be_its_source_s_rounded_once() {
        let one = |text: &str| {
            let mut all = quoted(text);
            assert_eq!(all.len(), 1, "{text}: {all:?}");
            all.remove(0)
        };
        // A figure held to its kind's digits (ADR-393): a decimal kept, or three digits.
        for (page, source) in [
            ("8.8%", "8.83%"),
            ("8.0%", "8.01%"),
            ("12.1%", "12.10%"),
            ("+8.0%", "+8.01%"),
            ("−9.2%", "-9.22%"),
            ("0.73", "0.728"),
            ("0.557", "0.5566"),
            ("2.9", "2.865"),
            ("713", "712.7"),
            ("780", "780.0"),
            ("1,235", "1234.56"),
            // A whole number ending in zeros, to its tens or more, keeping three digits (M0.9g8).
            ("3,540", "3536.6"),
            ("2,790", "2785.0"),
            ("12,800", "12783"),
            ("1,000", "996"),
            ("100", "99.96"),
            ("10,000", "9996"),
            // And its own digits, as before.
            ("8.83%", "8.83%"),
            ("30", "30"),
        ] {
            assert!(one(page).matches(&one(source)), "{page} from {source}");
        }
        for (page, source, why) in [
            ("2.8", "2.865", "rounded down"),
            ("8.9%", "8.83%", "rounded up"),
            ("9%", "8.83%", "one significant digit and no decimal"),
            ("88", "87.6", "two significant digits and no decimal"),
            ("0.0", "0.04", "no significant digit"),
            ("8.83%", "8.8%", "more decimals than the source"),
            ("8.8%", "8.83", "a percent sign the source lacks"),
            ("−8.8%", "+8.83%", "the other sign"),
            ("+8.8%", "8.83%", "a sign the source lacks"),
            ("1e-6", "1.2e-6", "an exponent isn't rounded"),
            ("9.0", "8.94", "rounded up twice over"),
            ("90", "89.8", "two digits written, though it ends in a zero"),
            ("3,530", "3536.6", "tens rounded down"),
            ("3,600", "3536.6", "hundreds rounded up"),
            ("3,000", "3536.6", "thousands rounded down"),
            ("1,000", "99.6", "a digit more than the source's"),
            ("3,500", "3536.6", "two digits ahead of the places dropped"),
            ("4,000", "3536.6", "one digit ahead of the places dropped"),
            ("100", "95.0", "one digit ahead of the place dropped"),
            ("1,000", "500", "one digit ahead of the places dropped"),
            ("10,000", "5000", "two digits ahead of the places dropped"),
        ] {
            assert!(
                !one(page).matches(&one(source)),
                "{page} from {source}: {why}"
            );
        }
        // A bound may be the source's figure rounded outward to one significant digit, as the
        // digits check writes it (ADR-396), and only a bound.
        for (page, source) in [
            ("within 0.02 m", "0.019 m"),
            ("within 0.2%", "0.12%"),
            ("at most 4%", "3.765%"),
            ("up to 200 mm", "105.0 mm"),
            ("within 1 m", "0.95 m"),
            ("agrees to 0.3", "0.3"),
            ("within 0.019", "0.0186"),
            ("by less than 0.2%", "0.12%"),
            ("by no more than 0.2%", "0.12%"),
            // In a power of ten too (M0.9g8).
            ("up to 8e-4", "7.18e-4"),
            ("within 3e-9", "2.5e-9"),
            ("within 1e-3", "9.7e-4"),
            ("within 2e-5", "0.0000146"),
            ("within 0.0002", "1.5e-4"),
        ] {
            assert!(one(page).matches(&one(source)), "{page} from {source}");
        }
        for (page, source, why) in [
            ("within 0.1%", "0.12%", "rounded toward agreement"),
            ("within 0.04%", "0.021%", "rounded outward by two steps"),
            ("within 0.019", "0.0194", "rounded once, toward agreement"),
            (
                "within 0.2 m",
                "0.019 m",
                "rounded outward past its first digit",
            ),
            ("0.2%", "0.12%", "no bound's word before it"),
            ("by 0.2%", "0.12%", "a difference, not a bound"),
            ("within 0.025 m", "0.019 m", "two significant digits"),
            ("within +0.2%", "+0.12%", "a signed figure"),
            (
                "by more than 0.2%",
                "0.12%",
                "a lower bound, false of the source",
            ),
            ("within 2%", "0.019 m", "a percent sign the source lacks"),
            (
                "up to 7e-4",
                "7.18e-4",
                "a power of ten rounded toward agreement",
            ),
            ("up to 7.2e-4", "7.18e-4", "a power of ten with two digits"),
            ("7e-4", "6.3e-4", "no bound's word before it"),
        ] {
            assert!(
                !one(page).matches(&one(source)),
                "{page} from {source}: {why}"
            );
        }
    }

    #[test]
    fn a_rounded_result_is_the_report_s_figure_rounded_half_away_from_zero() {
        for (reported, written) in [
            ("+35.350931", "+35.4"),
            ("+35.350931", "+35.35"),
            ("+0.089668", "+0.0897"),
            ("-0.2355%", "−0.236%"),
            ("+2.003892", "+2.00"),
            ("+9.996", "+10.00"),
            ("+99.96", "+100.0"),
            ("+0.0995", "+0.100"),
            ("+1234.56", "+1,234.6"),
            ("+263.920111", "+264"),
        ] {
            assert!(rounds_to(reported, written), "{reported} -> {written}");
        }
        for (reported, written, why) in [
            ("+35.350931", "+35.3", "rounded down"),
            ("+35.350931", "35.4", "no sign"),
            ("+35.350931", "−35.4", "the other sign"),
            ("+35.350931", "+35", "two significant digits"),
            ("+0.089668", "+0.090", "two significant digits"),
            ("+35.350931", "+35.4%", "another unit"),
            ("-0.2355%", "−0.236", "no unit"),
            ("-0.235%", "−0.24%", "two significant digits"),
            ("+35.35", "+35.35", "not fewer decimals"),
            ("+35.35", "+35.350", "more decimals"),
            ("+35.35", "+35.", "no decimals after the point"),
            ("+350.5", "+351.", "a bare point"),
            ("+9.996", "+9.99", "rounded down at a carry"),
            ("n/a", "n/a", "no figure"),
        ] {
            assert!(
                !rounds_to(reported, written),
                "{reported} -> {written}: {why}"
            );
        }
    }

    #[test]
    fn a_results_cell_may_be_rounded_to_its_kind_s_place() {
        // A percentage to 0.1 point, an apogee error's place, or a bound outward to one digit.
        for (reported, written) in [
            ("+8.83%", "+8.8%"),
            ("+0.052%", "+0.1%"),
            ("-11.17%", "−11.2%"),
            ("+9.96%", "+10.0%"),
            ("0.019 m", "0.02 m"),
            ("0.0897", "0.09"),
            ("7.18e-4", "8e-4"),
            ("0.12%", "0.2%"),
        ] {
            assert!(
                rounds_to(reported, written) || rounds_to_kind(reported, written),
                "{reported} -> {written}"
            );
        }
        for (reported, written, why) in [
            ("+8.83%", "+8.9%", "rounded up"),
            ("+8.83%", "+9%", "no decimal"),
            ("+0.012%", "+0.0%", "rounded to nothing"),
            ("+8.83", "+8.8", "not a percentage, and two digits"),
            ("+8.83%", "−8.8%", "the other sign"),
            ("0.019 m", "0.01 m", "a bound rounded toward agreement"),
            ("0.019 m", "0.02", "another unit"),
            ("0.019 m", "0.025 m", "two digits"),
            ("-0.019 m", "0.02 m", "a negative figure isn't a bound"),
            ("+0.12%", "+0.2%", "a signed figure rounded up"),
            ("+0.12%", "0.2%", "a signed figure isn't a bound"),
            ("+8.83%", "9%", "a signed error written as a bound"),
            ("+1.208%", "2%", "a signed difference written as a bound"),
            ("+35.350931", "40", "a signed difference written as a bound"),
            ("-1.208%", "2%", "a negative difference written as a bound"),
            ("0.12%", "0.1%", "a bound rounded toward agreement"),
            ("0.12%", "+0.1%", "a bound given a sign"),
        ] {
            assert!(
                !rounds_to(reported, written) && !rounds_to_kind(reported, written),
                "{reported} -> {written}: {why}"
            );
        }
    }

    #[test]
    fn the_accuracy_page_gives_every_result_of_the_report_exactly() {
        assert_eq!(
            accuracy_problems(&format!("# Accuracy\n\n{GRAVITY}{RESULTS}"), &[]),
            Vec::<String>::new()
        );
        // A cell may round the report's figure to its kind's place: an error to 0.1 point.
        assert_eq!(
            accuracy_problems(
                &format!(
                    "# Accuracy\n\n{GRAVITY}{}",
                    RESULTS.replace("| +2.865% |", "| +2.9% |")
                ),
                &[]
            ),
            Vec::<String>::new()
        );
        // A cell may round the report's figure, to fewer decimals that keep three digits.
        assert_eq!(
            accuracy_problems(
                &format!(
                    "# Accuracy\n\n{GRAVITY}{}",
                    RESULTS.replace("| +2.865% |", "| +2.87% |")
                ),
                &[]
            ),
            Vec::<String>::new()
        );
        for (table, problem) in [
            (
                RESULTS.replace("| −0.019% |", "| +0.019% |"),
                "docs/accuracy.md:7: `time_s` of `alpha` is -0.019% in \
                 validation/reports/latest.md, and +0.019% here (a cell gives it as written, or \
                 rounded half away from zero to fewer decimals, keeping 3 significant digits; or, \
                 signed, a percentage rounded to 0.1 point, or, with no sign, rounded outward \
                 to one significant digit as a bound)",
            ),
            (
                RESULTS.replace("| +2.865% |", "| +2.86% |"),
                "docs/accuracy.md:7: `drift_m` of `alpha` is +2.865% in \
                 validation/reports/latest.md, and +2.86% here (a cell gives it as written, or \
                 rounded half away from zero to fewer decimals, keeping 3 significant digits; or, \
                 signed, a percentage rounded to 0.1 point, or, with no sign, rounded outward \
                 to one significant digit as a bound)",
            ),
            (
                RESULTS.replace("| [`beta`][report] | +0.075% | |\n", ""),
                "docs/accuracy.md:1: `drift_m` of `beta` (+0.075% in validation/reports/latest.md) \
                 is in no results table: the page gives every validation result",
            ),
            (
                RESULTS.replace("+0.075% | |", "+0.075% | +1.000% |"),
                "docs/accuracy.md:8: validation/reports/latest.md has no `time_s` for `beta`",
            ),
            (
                RESULTS.replace("| [`beta`][report] |", "| [beta][report] |"),
                "docs/accuracy.md:8: a row of a results table names no case in code, such as \
                 `descent-valetudo`",
            ),
        ] {
            let found = accuracy_problems(&format!("# Accuracy\n\n{GRAVITY}{table}"), &[]);
            assert!(found.iter().any(|found| found == problem), "{found:#?}");
        }
        // A report that gives a result twice, or none at all, can't be checked against.
        let twice = "# Report\n\n| case | metric | difference |\n|---|---|---|\n\
                     | alpha | drift_m | +2.865% |\n\n| case | metric | difference |\n|---|---|---|\n\
                     | alpha | drift_m | +9.999% |\n";
        let none =
            "# Report\n\n| Case | Metric | Diff |\n|---|---|---|\n| alpha | drift_m | +2.865% |\n";
        for (report, problem) in [
            (
                twice,
                "docs/accuracy.md:1: validation/reports/latest.md gives `drift_m` of `alpha` twice, \
                 so the page can't give it once",
            ),
            (
                none,
                "docs/accuracy.md:1: validation/reports/latest.md has no table of results, with \
                 `case`, `metric` and `difference` columns",
            ),
        ] {
            let found = accuracy_problems(
                &format!("# Accuracy\n\n{GRAVITY}"),
                &[("validation/reports/latest.md", report)],
            );
            assert!(found.iter().any(|found| found == problem), "{found:#?}");
        }
    }

    #[test]
    fn the_accuracy_page_links_every_model_page() {
        let wind = IN_SHORT_OK.replace("# Gravity", "# Wind");
        assert_eq!(
            accuracy_problems(
                &format!("# Accuracy\n\n[Gravity](physics/gravity.md).\n\n{RESULTS}"),
                &[("docs/physics/wind.md", &wind)]
            ),
            [
                "docs/physics/wind.md: not in docs/SUMMARY.md, so the site doesn't show it",
                "docs/accuracy.md:1: no link to the model page `docs/physics/wind.md`, whose \
                 checks this page gives",
            ]
        );
    }

    #[test]
    fn the_pages_that_hold_the_rules_stay_in_the_summary() {
        assert_eq!(
            problems(&[
                ("docs/SUMMARY.md", "[Start here](start-here.md)\n"),
                ("docs/start-here.md", "# Start here\n"),
                (
                    "docs/accuracy.md",
                    "# Accuracy\n\nWithin 99.9% with no link.\n"
                ),
                ("docs/decisions-and-roadmap.md", "# Records\n"),
            ]),
            [
                "docs/accuracy.md: not in docs/SUMMARY.md, so the site doesn't show it",
                "docs/decisions-and-roadmap.md: not in docs/SUMMARY.md, so the site doesn't show it",
            ]
        );
    }

    #[test]
    fn the_records_page_links_every_decision_and_phase() {
        let blob = "https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs";
        let page = format!(
            "# Decisions and the roadmap\n\n\
             [ADR-000: kickoff]({blob}/decisions/0000-kickoff.md) and \
             [Phase 0]({blob}/ROADMAP.md#phase-0-foundations).\n"
        );
        let record = |id: &str, title: &str| {
            format!(
                "# {id}: {title} (2026-09-16)\n\n- **Status:** accepted\n- **Summary:** s\n\n\
                 **Context.** c\n"
            )
        };
        assert_eq!(
            problems(&[
                (
                    "docs/SUMMARY.md",
                    "[Decisions and the roadmap](decisions-and-roadmap.md)\n"
                ),
                ("docs/decisions-and-roadmap.md", &page),
                (
                    "docs/decisions/0000-kickoff.md",
                    &record("ADR-000", "Kickoff")
                ),
                (
                    "docs/decisions/0001-licence.md",
                    &record("ADR-001", "Licence")
                ),
                (
                    "docs/ROADMAP.md",
                    "# Roadmap\n\n## Phase 0: Foundations\n\n## Phase 1: Physics\n\n## Notes\n",
                ),
            ]),
            [
                "docs/decisions-and-roadmap.md:1: no link to `Phase 1: Physics` in \
                 docs/ROADMAP.md: link it as \
                 https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/ROADMAP.md#phase-1-physics",
                "docs/decisions-and-roadmap.md:1: no link to `ADR-001`: link it as \
                 https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0001-licence.md",
            ]
        );
    }

    #[test]
    fn the_records_page_has_a_row_for_every_milestone_with_its_status() {
        let roadmap = "# Roadmap\n\n## Phase 0: Foundations\n\n\
                       - [x] **M0.1 Workspace.**\n\
                       - [ ] **M0.4 A site.**\n  - [x] **M0.4a Checks.**\n\
                       \x20 - [ ] [blocked] **M0.4d Publish.**\n\
                       - [ ] **M1.10 Outputs.**\n- [ ] **Not a milestone.**\n";
        assert_eq!(
            roadmap_milestones(roadmap),
            [
                ("M0.1".to_owned(), "done"),
                ("M0.4".to_owned(), "not yet done"),
                ("M0.4a".to_owned(), "done"),
                ("M0.4d".to_owned(), "blocked"),
                ("M1.10".to_owned(), "not yet done"),
            ]
        );
        let page = "| milestone | what | status |\n|---|---|---|\n\
                    | <a id=\"m0-1\"></a>[M0.1][phase-0] | the workspace | done |\n\
                    | <a id=\"m0-4\"></a>[M0.4][phase-0] | a site | done |\n\
                    | <a id=\"m04a\"></a>[M0.4a][phase-0] | checks | done |\n\
                    | <a id=\"m0-4d\"></a>[M0.4d][phase-0] | publish | blocked |\n\
                    | <a id=\"m0-4d\"></a>[M0.4d][phase-0] | publish | blocked |\n\
                    | <a id=\"m9-9\"></a>[M9.9][phase-9] | nothing | not yet done |\n\
                    | <a id=\"l15\"></a>[L15][lessons] | a lesson | [M1.5b](#m1-5b) |\n";
        assert_eq!(
            milestone_rows(page, roadmap),
            [
                (
                    4,
                    "`M0.4` is not yet done in docs/ROADMAP.md, and its row says `done`".to_owned()
                ),
                (
                    5,
                    "`M0.4a`'s row is anchored `#m04a`: anchor it `#m0-4a`".to_owned()
                ),
                (7, "`M0.4d` has two rows".to_owned()),
                (8, "`M9.9` is not a milestone of docs/ROADMAP.md".to_owned()),
                (
                    1,
                    "`M1.10`, not yet done in docs/ROADMAP.md, has no row in the table of \
                     milestones: add `| <a id=\"m1-10\"></a>[M1.10][phase-N] | what it covers | \
                     not yet done |`"
                        .to_owned()
                ),
            ]
        );
        let odd = "- [X] **M0.1 Done.**\n- [ ] **M1.11** Foo\n- [ ] **M1.12: Bar.**\n\
                   - [?] **M1.13 Baz.**\n- [ ] **Mars.**\n* [ ]  **M1.14 Star.**\n\
                   1. [x] **M1.15 Numbered.**\n- [?] **M0.1 Again.**\n";
        assert_eq!(
            roadmap_milestones(odd),
            [
                ("M0.1".to_owned(), "done"),
                ("M1.14".to_owned(), "not yet done"),
                ("M1.15".to_owned(), "done"),
            ]
        );
        assert_eq!(
            unreadable_milestones(odd),
            [
                (2, "- [ ] **M1.11** Foo".to_owned()),
                (3, "- [ ] **M1.12: Bar.**".to_owned()),
                (4, "- [?] **M1.13 Baz.**".to_owned()),
                (8, "- [?] **M0.1 Again.**".to_owned()),
            ]
        );
        let unreadable = |at: usize, line: &str| {
            (
                1,
                format!(
                    "docs/ROADMAP.md:{at} has `{line}`, which reads like a milestone and isn't \
                     one: write it `- [ ] **M<topic>.<place> Title.**`, with `x` in the box once \
                     it is done"
                ),
            )
        };
        let missing = |id: &str, status: &str| {
            (
                1,
                format!(
                    "`{id}`, {status} in docs/ROADMAP.md, has no row in the table of milestones: \
                     add `| <a id=\"{}\"></a>[{id}][phase-N] | what it covers | {status} |`",
                    milestone_anchor(id)
                ),
            )
        };
        assert_eq!(
            milestone_rows("", odd),
            [
                unreadable(2, "- [ ] **M1.11** Foo"),
                unreadable(3, "- [ ] **M1.12: Bar.**"),
                unreadable(4, "- [?] **M1.13 Baz.**"),
                unreadable(8, "- [?] **M0.1 Again.**"),
                missing("M0.1", "done"),
                missing("M1.14", "not yet done"),
                missing("M1.15", "done"),
            ]
        );
        for id in ["M1.1", "M1.10", "M2.1b2", "M0.4e"] {
            assert!(is_milestone_id(id), "{id}");
        }
        for id in ["M1", "M.1", "Mx.1", "M1.", "M1.1bb", "M1.1b2c", "L15"] {
            assert!(!is_milestone_id(id), "{id}");
        }
    }

    #[test]
    fn the_summary_lists_pages_once_by_relative_path() {
        assert_eq!(
            problems(&[
                (
                    "docs/SUMMARY.md",
                    "[A](start-here.md)\n[B](start-here.md)\n[C](https://example.com)\n[D](gone.md)\n"
                ),
                ("docs/start-here.md", "# Start here\n"),
            ])
            .iter()
            .map(|problem| problem.split(": ").take(2).collect::<Vec<_>>().join(": "))
            .collect::<Vec<_>>(),
            [
                "docs/SUMMARY.md:2: `start-here.md` is listed twice",
                "docs/SUMMARY.md:3: `https://example.com` is not a page",
                "docs/gone.md: listed in docs/SUMMARY.md, but can't be read",
                "docs/SUMMARY.md:4: link `gone.md`",
            ]
        );
    }

    #[test]
    fn a_quote_is_its_file_line_for_line() {
        let dir = workspace(&[
            ("crates/a/examples/fly.rs", "fn main() {\n    fly();\n}\n"),
            ("crates/a/examples/crlf.rs", "fn main() {}\r\n"),
        ]);
        let check = |page: &str| -> Vec<String> {
            quotes(dir.path(), page)
                .into_iter()
                .map(|(line, why)| format!("{line}: {why}"))
                .collect()
        };
        let quote = |path: &str, block: &str| {
            format!("# Page\n\nThe example:\n\n<!-- quote: {path} -->\n```rust\n{block}```\n")
        };
        // The file as it is, whatever its line endings; an unmarked block isn't a quote.
        assert!(
            check(&quote(
                "crates/a/examples/fly.rs",
                "fn main() {\n    fly();\n}\n"
            ))
            .is_empty()
        );
        assert!(check(&quote("crates/a/examples/crlf.rs", "fn main() {}\n")).is_empty());
        assert!(check("# Page\n\n```rust\nanything\n```\n").is_empty());

        assert_eq!(
            check(&quote(
                "crates/a/examples/fly.rs",
                "fn main() {\n    walk();\n}\n"
            )),
            [
                "5: the quote of `crates/a/examples/fly.rs` differs from it at its line 2: the page \
              has `    walk();`, the file `    fly();`; copy the file into the block again"
            ]
        );
        assert_eq!(
            check(&quote("crates/a/examples/fly.rs", "fn main() {\n")),
            [
                "5: the quote of `crates/a/examples/fly.rs` differs from it at its line 2: the page \
              has nothing, the file `    fly();`; copy the file into the block again"
            ]
        );
        let missing = check(&quote("crates/a/examples/walk.rs", "fn main() {}\n"));
        assert!(
            missing[0].starts_with("5: the quote of `crates/a/examples/walk.rs` can't be checked"),
            "{missing:?}"
        );
        for path in ["../outside.rs", "/etc/hosts", ""] {
            let outside = check(&quote(path, "x\n"));
            assert!(
                outside[0].contains("is not a file of the repository"),
                "{path}: {outside:?}"
            );
        }
    }

    #[test]
    fn a_quote_marker_needs_a_fenced_block_right_after_it() {
        let dir = workspace(&[("fly.rs", "x\n")]);
        let lines = |page: &str| -> Vec<usize> {
            quotes(dir.path(), page)
                .into_iter()
                .inspect(|(_, why)| {
                    assert!(why.contains("no fenced code block follows it"), "{why}")
                })
                .map(|(line, _)| line)
                .collect()
        };
        // Prose in between, an indented block, another marker, or the end of the page.
        assert_eq!(
            lines("<!-- quote: fly.rs -->\n\nSome prose.\n\n```\nx\n```\n"),
            [1]
        );
        assert_eq!(lines("<!-- quote: fly.rs -->\n\n    x\n"), [1]);
        assert_eq!(
            lines("<!-- quote: fly.rs -->\n<!-- quote: fly.rs -->\n```\nx\n```\n"),
            [1]
        );
        assert_eq!(lines("Text.\n\n<!-- quote: fly.rs -->\n"), [3]);
        // Other comments are not markers, and a blank line before the block is fine.
        assert!(lines("<!-- a note -->\n```\ny\n```\n").is_empty());
        assert!(lines("<!-- quote: fly.rs -->\n\n```text\nx\n```\n").is_empty());
    }

    #[test]
    fn a_mistyped_quote_marker_fails_rather_than_checking_nothing() {
        let dir = workspace(&[("fly.rs", "x\n")]);
        let found = |page: &str| -> Vec<(usize, bool)> {
            quotes(dir.path(), page)
                .into_iter()
                .map(|(line, why)| (line, why.contains("looks like a quote marker")))
                .collect()
        };
        // A marker may span lines.
        assert!(found("<!--\nquote: fly.rs\n-->\n```\nx\n```\n").is_empty());
        // Text after it, a capital letter, or a marker inside a paragraph are mistakes.
        assert_eq!(
            found("<!-- quote: fly.rs --> note\n```\nx\n```\n"),
            [(1, true)]
        );
        assert_eq!(found("<!-- Quote: fly.rs -->\n```\nx\n```\n"), [(1, true)]);
        assert_eq!(
            found("Some text <!-- quote: fly.rs --> here.\n\n```\nx\n```\n"),
            [(1, true)]
        );
        // Other HTML between a marker and its block parts them.
        assert_eq!(
            found("<!-- quote: fly.rs -->\n<!-- a note -->\n```\nx\n```\n"),
            [(1, false)]
        );
        assert_eq!(
            found("<!-- quote: fly.rs -->\n<div>\n\n```\nx\n```\n"),
            [(1, false)]
        );
    }

    #[test]
    fn a_page_that_misquotes_a_file_fails_the_site() {
        let found = problems(&[
            (
                "docs/SUMMARY.md",
                "# Summary\n\n[Start here](start-here.md)\n",
            ),
            (
                "docs/start-here.md",
                "# Start here\n\n<!-- quote: out.txt -->\n```text\nold\n```\n",
            ),
            ("out.txt", "new\n"),
        ]);
        assert_eq!(
            found,
            [
                "docs/start-here.md:3: the quote of `out.txt` differs from it at its line 1: the page \
              has `old`, the file `new`; copy the file into the block again"
            ]
        );
    }

    #[test]
    fn slugs_match_githubs() {
        for (heading, anchor) in [
            (
                "The 1976 standard, −5 km to 86 km",
                "the-1976-standard-5-km-to-86-km",
            ),
            (
                "Geodetic to ECEF ([NGA] eqs. 4-14, 4-15)",
                "geodetic-to-ecef-nga-eqs-4-14-4-15",
            ),
            (
                "ADR-008: Body CP, fins and interference (2026-09-17)",
                "adr-008-body-cp-fins-and-interference-2026-09-17",
            ),
            ("snake_case and µ", "snake_case-and-µ"),
        ] {
            assert_eq!(slug(heading), anchor);
        }
        let page = read_page("# Tests\n\n## Tests\n\n## Tests\n");
        assert_eq!(
            page.anchors.into_iter().collect::<Vec<_>>(),
            ["tests", "tests-1", "tests-2"]
        );
    }

    #[test]
    fn an_a_id_is_an_anchor_and_other_ids_are_not() {
        let page = read_page(
            "# Records\n\n| id | what |\n|---|---|\n| <a id=\"m1-9\"></a>M | staging |\n\
             | <a  href=\"x.md\" id=\"l15\">L</a> | a lesson |\n\n<span id=\"not-a\"></span>\n\
             <a id=\"\"></a> <a name=\"old\"></a> <abbr id=\"abbr\">x</abbr>\n",
        );
        assert_eq!(
            page.anchors.into_iter().collect::<Vec<_>>(),
            ["l15", "m1-9", "records"]
        );
        assert_eq!(anchor_ids("<a id=\"a\"><a id=\"b\">"), ["a", "b"]);
        // A tag shown in code, or inside a comment, names no anchor, even a comment across the
        // lines of an HTML block.
        let text = "# T\n\n`<a id=\"code\">`\n\n```html\n<a id=\"block\"></a>\n```\n\n\
                    <!-- <a id=\"comment\"></a> -->\n\n<!--\n<a id=\"hidden\"></a>\n-->\n\n\
                    <a id=\"real\"></a>\n";
        assert_eq!(
            anchors_of(text).into_iter().collect::<Vec<_>>(),
            ["real", "t"]
        );
        assert_eq!(
            read_page(text).anchors.into_iter().collect::<Vec<_>>(),
            ["real", "t"]
        );
    }

    #[test]
    fn broken_links_in_the_built_site_are_reported() {
        let dir = workspace(&[
            (
                "index.html",
                "<a href=\"physics/aero.html#lift\">ok</a> <a href=\"physics/aero.html#drag\">x</a>\n\
                 <a href=\"physics/wind.html\">x</a> <a href=\"../outside.html\">x</a>\n\
                 <a href=\"https://example.com/nowhere.html\">web</a> <a href=\"#top\">ok</a>\n\
                 <a href=\"physics/\">ok</a> <a href=\"physics/aero.html#%C2%B5-term\">ok</a>\n\
                 <link rel=\"stylesheet\" href=\"css/site.css\"><h1 id=\"top\">t</h1>\n\
                 <script src=\"css/site.css\"></script><img src=\"missing.png\">",
            ),
            (
                "physics/aero.html",
                "<h2 id=\"lift\">Lift</h2><h2 id=\"µ-term\">µ</h2><a href=\"../index.html#top\">ok</a>",
            ),
            ("physics/index.html", "<p>index</p>"),
            ("css/site.css", "body {}"),
        ]);
        let built = check_html(dir.path(), dir.path(), &[]).unwrap();
        assert_eq!((built.pages, built.api), (3, 0));
        assert_eq!(
            built.problems,
            [
                "index.html: `href=\"physics/aero.html#drag\"`: `physics/aero.html` has no \
                 `id=\"drag\"`",
                "index.html: `href=\"physics/wind.html\"`: no `physics/wind.html` in the site",
                "index.html: `href=\"../outside.html\"` climbs out of the site",
                "index.html: `src=\"missing.png\"`: no `missing.png` in the site",
            ]
        );
    }

    #[test]
    fn root_absolute_links_and_a_base_are_read_under_the_site_path() {
        // Pages serves the site at its host's root (ADR-199 §5).
        assert_eq!(SITE_PATH, "/");
        let dir = workspace(&[
            // As mdBook writes its 404 page when `book.toml` sets `site-url`.
            (
                "404.html",
                "<base href=\"/\"><link href=\"css/site.css\">\n\
                 <h1 id=\"not-found\"><a href=\"#not-found\">Not found</a></h1> <a href=\"#gone\">x</a>\n\
                 <a href=\"/\">ok</a> <a href=\"/#top\">ok</a>\n\
                 <a href=\"/?q=1\">ok</a> <a href=\"/physics/aero.html#lift\">ok</a>\n\
                 <a href=\"/elsewhere/\">x</a> <a href=\"/hpr-sim/\">x</a>\n\
                 <a href=\"https://hpr.fusionspace.co/physics/aero.html#drag\">x</a>\n\
                 <a href=\"https://hpr.fusionspace.co\">ok</a>",
            ),
            // Under a base, a fragment alone names an `id` on the base's page, not this one.
            (
                "physics/aero.html",
                "<base href=\"/physics/\"><a href=\"../index.html\">ok</a>\n\
                 <h2 id=\"lift\">Lift</h2><a href=\"aero.html#lift\">ok</a> <a href=\"#lift\">x</a>",
            ),
            ("physics/climbs.html", "<base href=\"/../\">"),
            ("physics/moved.html", "<base href=\"/other/\">"),
            ("physics/relative.html", "<base href=\"physics/\">"),
            ("physics/host.html", "<base href=\"//evil.example/\">"),
            // A base without an `href` moves nothing; the next tag's `href` is not the base.
            (
                "physics/tagged.html",
                "<base target=\"_blank\"><a href=\"/physics/aero.html\">ok</a>\n\
                 <a href=\"aero.html\">ok</a>",
            ),
            // A base is an `href` too, so it must reach a page.
            ("physics/index.html", "<p>physics</p>"),
            ("index.html", "<h1 id=\"top\">home</h1>"),
            ("css/site.css", "body {}"),
        ]);
        let built = check_html(dir.path(), dir.path(), &[]).unwrap();
        assert_eq!(
            built.problems,
            [
                "404.html: `href=\"#gone\"`: `index.html` has no `id=\"gone\"`",
                "404.html: `href=\"/elsewhere/\"`: no `elsewhere/index.html` in the site",
                // The path the site was served at before the custom domain.
                "404.html: `href=\"/hpr-sim/\"`: no `hpr-sim/index.html` in the site",
                "404.html: `href=\"https://hpr.fusionspace.co/physics/aero.html#drag\"`: \
                 `physics/aero.html` has no `id=\"drag\"`",
                "physics/aero.html: `href=\"#lift\"`: `physics/index.html` has no `id=\"lift\"`",
                "physics/climbs.html: `<base href=\"/../\">` isn't under `/`, where Pages serves \
                 the site",
                "physics/host.html: `<base href=\"//evil.example/\">` isn't under `/`, where \
                 Pages serves the site",
                "physics/moved.html: `href=\"/other/\"`: no `other/index.html` in the site",
                "physics/relative.html: `<base href=\"physics/\">` isn't under `/`, where Pages \
                 serves the site",
            ]
        );
    }

    #[test]
    fn links_resolve_as_a_browser_reads_them_on_the_site() {
        let dir = workspace(&[("physics/index.html", ""), ("index.html", "")]);
        let target = |name: &str, base: Option<&str>, value: &str| {
            html_target(dir.path(), name, base, value)
        };
        let found = |target: &str, fragment: Option<&str>| {
            Ok(Some((target.to_owned(), fragment.map(str::to_owned))))
        };
        let aero = "physics/aero.html";
        assert_eq!(
            target(aero, None, "wind.html#gust"),
            found("physics/wind.html", Some("gust"))
        );
        assert_eq!(target(aero, None, "#lift"), found(aero, Some("lift")));
        assert_eq!(
            target(aero, Some(""), "#lift"),
            found("index.html", Some("lift"))
        );
        assert_eq!(
            target(aero, Some(""), "wind.html"),
            found("wind.html", None)
        );
        // A directory, with or without its `/`.
        assert_eq!(
            target("a.html", None, "physics"),
            found("physics/index.html", None)
        );
        assert_eq!(
            target("a.html", None, "physics/"),
            found("physics/index.html", None)
        );
        assert_eq!(target("a.html", None, SITE_URL), found("index.html", None));
        assert_eq!(
            target(
                "a.html",
                None,
                &format!("{SITE_URL}physics/aero.html?x=1#drag")
            ),
            found(aero, Some("drag"))
        );
        assert_eq!(
            target("a.html", None, "physics/%C2%B5.html"),
            found("physics/µ.html", None)
        );
        assert_eq!(
            target("a.html", None, &format!("{SITE_URL}../x.html")),
            Err("climbs out of the site".to_owned())
        );
        assert_eq!(target("a.html", None, "https://example.com/"), Ok(None));
        assert_eq!(target("a.html", None, "mailto:neer@example.com"), Ok(None));
    }

    /// A built site with the API reference of the crates `a` and `b` under `api/`, where `b`'s
    /// front page says `b_front`, and whose guide page says `guide`.
    fn api_problems(guide: &str, b_front: &str) -> Vec<String> {
        let dir = workspace(&[
            ("index.html", "<h1 id=\"start\">Start</h1>"),
            ("api.html", guide),
            (
                "api/a/index.html",
                "<a href=\"https://hpr.fusionspace.co/#start\">guide</a>\n\
                 <link href=\"../static.files/x.css\"> <a href=\"https://docs.rs/\">web</a>\n\
                 <a href=\"struct.A.html#method.fly\">ok</a> <a href=\"../src/a/lib.rs.html#10-20\">ok</a>\n\
                 <script src=\"../trait.impl/a/trait.T.js\" async></script>\n\
                 <a href=\"crate::DAffine2\">copied from a dependency's documentation</a>",
            ),
            (
                "api/a/struct.A.html",
                "<h4 id=\"method.fly\">fly</h4>\n\
                 <a href=\"https://hpr.fusionspace.co/api.html\">ok</a>",
            ),
            ("api/src/a/lib.rs.html", "<a href=\"#10\" id=\"10\">10</a>"),
            ("api/static.files/x.css", "body {}"),
            ("api/b/index.html", b_front),
        ]);
        let built = check_html(dir.path(), dir.path(), &["a".to_owned(), "b".to_owned()]).unwrap();
        assert_eq!((built.pages, built.api), (2, 4));
        built.problems
    }

    #[test]
    fn the_api_reference_and_the_guide_link_each_other() {
        let guide = "<a href=\"api/a/index.html\">a</a> <a href=\"api/b/\">b</a>";
        let b_front = "<a href=\"https://hpr.fusionspace.co/api.html\">guide</a>";
        assert_eq!(api_problems(guide, b_front), Vec::<String>::new());
        // `b` doesn't link the guide, and the guide doesn't link `b`.
        assert_eq!(
            api_problems(
                "<a href=\"api/a/index.html\">a</a> <a href=\"api/b/struct.B.html\">b</a>",
                "<a href=\"https://nrdptel.github.io/fusionspace-eridanus/\">elsewhere</a>"
            ),
            [
                "api.html: `href=\"api/b/struct.B.html\"`: no `api/b/struct.B.html` in the site",
                "api/b/index.html: no page of the site links it, so a reader of the guide can't \
                 find it",
                "api/b/index.html: doesn't link the guide: the crate's documentation (`//!` in its \
                 `lib.rs`) must link a page of https://hpr.fusionspace.co/",
            ]
        );
        // A link from the API reference to a page the guide doesn't have.
        assert_eq!(
            api_problems(
                guide,
                "<a href=\"https://hpr.fusionspace.co/physics/gone.html\">x</a>"
            ),
            [
                "api/b/index.html: `href=\"https://hpr.fusionspace.co/physics/gone.html\"`: \
                 no `physics/gone.html` in the site"
            ]
        );
    }

    #[test]
    fn the_api_reference_is_checked_like_the_guide() {
        let guide = "<a href=\"api/a/index.html\">a</a> <a href=\"api/b/\">b</a>";
        let front = |rest: &str| format!("<a href=\"{SITE_URL}api.html\">guide</a>\n{rest}");
        assert_eq!(
            api_problems(
                guide,
                &front(
                    "<a href=\"struct.Gone.html\">x</a> <a href=\"../a/struct.A.html#method.run\">x</a>\n\
                     <script src=\"../static.files/gone.js\"></script>"
                )
            ),
            [
                "api/b/index.html: `href=\"struct.Gone.html\"`: no `api/b/struct.Gone.html` in the \
                 site",
                "api/b/index.html: `href=\"../a/struct.A.html#method.run\"`: `api/a/struct.A.html` \
                 has no `id=\"method.run\"`",
                "api/b/index.html: `src=\"../static.files/gone.js\"`: no `api/static.files/gone.js` \
                 in the site",
            ]
        );
        // A method's own name, where its trait's page isn't built; not another's.
        assert_eq!(
            api_problems(
                guide,
                &front(
                    "<section id=\"method.describe\"><a href=\"#tymethod.describe\">x</a></section>\n\
                     <a href=\"#tymethod.gone\">x</a>"
                )
            ),
            [
                "api/b/index.html: `href=\"#tymethod.gone\"`: `api/b/index.html` has no \
                 `id=\"tymethod.gone\"`",
            ]
        );
        // A link to another crate's item that rustdoc could only leave as text; a list of code
        // in brackets is not one.
        assert_eq!(
            api_problems(
                guide,
                &front(
                    "<p>From a [<code>a::Layout</code>], [a::Thing], [<code>x</code>, <code>y</code>], \
                     [<code>self.xy()</code>] and [glam::Vec3]</p>\n\
                     <a href=\"a::Model\">x</a> <a href=\"crate::DAffine2\">copied</a>"
                )
            ),
            [
                "api/b/index.html: rustdoc left the link to `a::Layout` unresolved, because that \
                 crate's pages weren't built before this one's",
                "api/b/index.html: rustdoc left the link to `a::Thing` unresolved, because that \
                 crate's pages weren't built before this one's",
                "api/b/index.html: rustdoc left the link to `a::Model` unresolved, because that \
                 crate's pages weren't built before this one's",
            ]
        );
    }

    /// The problems of a built site with the API reference of one crate, `b`, whose page for an
    /// item says `item` and whose source page says `source`.
    fn api_label_problems(item: &str, source: &str) -> Vec<String> {
        let front = format!("<a href=\"{SITE_URL}\">guide</a>");
        let dir = workspace(&[
            ("index.html", "<a href=\"api/b/index.html\">b</a>"),
            ("api/b/index.html", &front),
            ("api/b/struct.B.html", item),
            ("api/src/b/lib.rs.html", source),
            // A file its GitHub links may reach, in the workspace the check reads.
            ("docs/research/loft-lessons.md", "# Lessons\n"),
        ]);
        let built = check_html(dir.path(), dir.path(), &["b".to_owned()]).unwrap();
        assert_eq!((built.pages, built.api), (1, 3));
        built.problems
    }

    #[test]
    fn a_bare_label_in_the_api_reference_fails() {
        // Seen as the guide's pages are: in prose, headings and tables, and in any element but a
        // link, code, a script or a style, whatever comes before it.
        let item = "<h1>Struct <span>B</span></h1>\n\
                    <p>Staging comes with M1.9 (ADR-014).</p><!-- <code> -->\n\
                    <h2 id=\"x\"><a class=\"doc-anchor\" href=\"#x\">§</a>Loft lesson L25</h2>\n\
                    <table><tr><td><abbr>M2.1b1</abbr></td></tr></table>\n\
                    <pre><code>L77</code></pre><em>M1.8</em>";
        let found = api_label_problems(item, "");
        let labels: Vec<(&str, &str)> = found
            .iter()
            .map(|problem| {
                let (at, rest) = problem
                    .split_once(": a doc comment has a bare label `")
                    .unwrap();
                (at, rest.split_once('`').unwrap().0)
            })
            .collect();
        let at = "api/b/struct.B.html";
        assert_eq!(
            labels,
            [
                (at, "M1.9"),
                (at, "ADR-014"),
                (at, "L25"),
                (at, "M2.1b1"),
                (at, "M1.8")
            ]
        );
        assert_eq!(
            found[0],
            "api/b/struct.B.html: a doc comment has a bare label `M1.9`: make it a link, with a \
             few words saying what it is (ADR-016). A motor designation is written in full, such \
             as `L1150R`, and a certification level in words, such as \"Level 2\""
        );
    }

    #[test]
    fn a_linked_or_quoted_label_in_the_api_reference_passes() {
        let item = "<p>A value needs a source \
                    (<a href=\"https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/loft-lessons.md\">\
                    Loft lesson L77</a>), and staging comes with <a href=\"index.html\">\
                    <code>M1.9</code></a>.</p>\n\
                    <pre class=\"rust\"><code>// ADR-009, <span>M1.8</span></code></pre> \
                    <code>M1.5b</code>\n\
                    <script>let m = \"M1.9\";</script><style>/* L6 */</style>\n\
                    <!-- L25, which no reader sees --> L1150R and M1297 are motors, Mach 1.8 a speed";
        assert_eq!(api_label_problems(item, ""), Vec::<String>::new());
    }

    #[test]
    fn the_api_references_source_pages_quote_labels_as_written() {
        let source =
            "<p>/// Loft lesson L77: Loft shipped hand-written results (ADR-015, M2.1a).</p>";
        assert_eq!(api_label_problems("", source), Vec::<String>::new());
        // The same text on an item's page fails.
        assert_eq!(api_label_problems(source, "").len(), 3);
    }

    #[test]
    fn prose_is_what_a_reader_sees_outside_links_and_code() {
        assert_eq!(
            prose_text(
                "<p>A <a href=\"x\">L1</a> b <abbr>c</abbr> <code>L2</code>d<pre>L3</pre>\
                 <!-- <a> --> e <aside>f</aside> <script>L4</script><style>L5</style>g</p> h"
            ),
            " A   b c  d  e  f    g  h"
        );
        // Rustdoc closes one element right before the next text; the two stay apart, so a doc
        // comment that opens with a label is seen.
        let glued = "<span>Expand description</span></summary><div class=\"docblock\"><p>M1.9 adds\
                     </p><table><tr><td>x</td><td>L25</td></tr></table>";
        let mut bare = Vec::new();
        scan_labels(&prose_text(glued), 0, &mut bare);
        assert_eq!(bare.len(), 2, "{bare:?}");
        // An inline tag inside a name leaves it one word: rustdoc writes `Norm<wbr>L2`.
        let mut bare = Vec::new();
        let name = "<h1>Struct <span>Norm<wbr>L2</span></h1><p><em>Curve</em>L3 and <b>x</b></p>";
        scan_labels(&prose_text(name), 0, &mut bare);
        assert_eq!(bare, Vec::new());
        assert!(is_tag("</em>", "em") && is_tag("<wbr>", "wbr") && is_tag("<b class=\"x\">", "b"));
        assert!(!is_tag("<br>", "b") && !is_tag("<embed>", "em"));
        // An element that never closes hides the rest of the page, as an unclosed tag does.
        assert_eq!(prose_text("a <code>b c"), "a  ");
        assert!(opens("<a>", "a") && opens("<a\nhref=\"x\">", "a"));
        assert!(!opens("<abbr>", "a") && !opens("</a>", "a") && !opens("<code/>", "code"));
    }

    #[test]
    fn the_api_references_links_into_the_repository_are_checked() {
        let front = format!(
            "<a href=\"https://hpr.fusionspace.co/start-here.html\">guide</a>\
             <a href=\"{GITHUB}blob/main/docs/DECISIONS.md#adr-001-licence\">ok</a>\
             <a href=\"{GITHUB}blob/main/docs/DECISIONS.md#adr-999\">x</a>\
             <a href=\"{GITHUB}blob/main/crates/nope.rs\">x</a>\
             <a href=\"{GITHUB}issues/27\">web</a>"
        );
        let dir = workspace(&[
            ("start-here.html", "<a href=\"api/a/index.html\">api</a>"),
            ("api/a/index.html", &front),
            ("docs/DECISIONS.md", "# Decisions\n\n## ADR-001: Licence\n"),
        ]);
        let built = check_html(dir.path(), dir.path(), &["a".to_owned()]).unwrap();
        assert_eq!(
            built.problems,
            [
                format!(
                    "api/a/index.html: `href=\"{GITHUB}blob/main/docs/DECISIONS.md#adr-999\"`: \
                     `docs/DECISIONS.md` has no heading or `<a id>` with the anchor `#adr-999`"
                ),
                format!(
                    "api/a/index.html: `href=\"{GITHUB}blob/main/crates/nope.rs\"`: no \
                     `crates/nope.rs` in the repository"
                ),
            ]
        );
    }

    #[test]
    fn a_crate_without_an_api_reference_fails() {
        let dir = workspace(&[("index.html", "<p>home</p>")]);
        let built = check_html(dir.path(), dir.path(), &["hpr_core".to_owned()]).unwrap();
        assert_eq!(
            built.problems,
            ["api/hpr_core/index.html: missing, so the crate `hpr_core` has no API reference"]
        );
    }

    fn package(name: &str, lib: bool, dependencies: &[&str]) -> Package {
        Package {
            forbids: Vec::new(),
            name: name.to_owned(),
            wasm: false,
            lib: lib.then(|| name.replace('-', "_")),
            dependencies: dependencies.iter().map(|&d| d.to_owned()).collect(),
            examples: Vec::new(),
        }
    }

    #[test]
    fn crates_are_documented_after_the_crates_they_use() {
        let packages = [
            package("sim", true, &["core", "aero", "serde"]),
            package("cli", false, &["sim"]),
            package("aero", true, &["core"]),
            package("core", true, &[]),
            package("atmos", true, &["core"]),
        ];
        let order: Vec<&str> = doc_order(&packages)
            .unwrap()
            .iter()
            .map(|package| package.name.as_str())
            .collect();
        assert_eq!(order, ["core", "aero", "atmos", "sim"]);
        let cycle = [package("a", true, &["b"]), package("b", true, &["a"])];
        assert_eq!(
            doc_order(&cycle).unwrap_err(),
            "the libraries [\"a\", \"b\"] depend on each other in a cycle"
        );
    }

    #[test]
    fn rustdocs_output_is_found_for_any_target() {
        let host = workspace(&[("doc/a/index.html", ""), ("debug/x", "")]);
        assert_eq!(doc_dirs(host.path()), [host.path().join("doc")]);
        let named = workspace(&[("x86_64-unknown-linux-gnu/doc/a/index.html", "")]);
        assert_eq!(
            doc_dirs(named.path()),
            [named.path().join("x86_64-unknown-linux-gnu").join("doc")]
        );
        assert!(doc_dirs(&host.path().join("missing")).is_empty());
    }

    #[test]
    fn copying_the_reference_leaves_out_cargos_lock() {
        let from = workspace(&[
            ("doc/.lock", ""),
            ("doc/a/index.html", "a"),
            ("doc/a/b/c.js", "c"),
        ]);
        let to = tempfile::tempdir().unwrap();
        let dest = to.path().join("api");
        copy_dir(&from.path().join("doc"), &dest).unwrap();
        assert_eq!(fs::read_to_string(dest.join("a/index.html")).unwrap(), "a");
        assert_eq!(fs::read_to_string(dest.join("a/b/c.js")).unwrap(), "c");
        assert!(!dest.join(".lock").exists());
    }

    #[test]
    fn the_arguments_are_read_in_any_order() {
        let args =
            |list: &[&str]| parse_args(&list.iter().map(|&arg| arg.to_owned()).collect::<Vec<_>>());
        let read = |build, locked, part, cache| {
            Ok(Args {
                build,
                locked,
                part,
                cache,
                digits_only: false,
            })
        };
        let whole = pages::Part::WHOLE;
        assert_eq!(args(&[]), read(true, false, whole, false));
        assert_eq!(args(&["--locked"]), read(true, true, whole, false));
        assert_eq!(
            args(&["--locked", "--no-build"]),
            read(false, true, whole, false)
        );
        let two_of_three = pages::Part { index: 2, count: 3 };
        assert_eq!(
            args(&["--widths", "2/3", "--locked"]),
            read(true, true, two_of_three, false)
        );
        assert_eq!(
            args(&["--locked", "--widths", "2/3"]),
            read(true, true, two_of_three, false)
        );
        assert_eq!(
            args(&["--cache", "--locked"]),
            read(true, true, whole, true)
        );
        assert_eq!(
            args(&["--widths", "2/3", "--cache"]),
            read(true, false, two_of_three, true)
        );
        assert_eq!(
            args(&["--digits"]),
            Ok(Args {
                build: true,
                locked: false,
                part: whole,
                cache: false,
                digits_only: true,
            })
        );
        let err = args(&["--fast"]).unwrap_err();
        assert!(err.starts_with("unexpected argument `--fast`"), "{err}");
        let err = args(&["--widths"]).unwrap_err();
        assert!(err.starts_with("`--widths` needs a part"), "{err}");
        let err = args(&["--widths", "4/3"]).unwrap_err();
        assert!(err.starts_with("`4/3` isn't a part"), "{err}");
        let err = args(&["--widths", "1/3", "--widths", "2/3"]).unwrap_err();
        assert!(err.starts_with("unexpected argument `--widths`"), "{err}");
        let err = args(&["--no-build", "--widths", "1/3"]).unwrap_err();
        assert!(err.starts_with("`--widths` picks"), "{err}");
        let err = args(&["--cache", "--no-build"]).unwrap_err();
        assert!(err.starts_with("`--cache` keeps"), "{err}");
    }

    #[test]
    fn the_site_is_built_for_the_address_pages_serves_it_at() {
        assert!(SITE_URL.ends_with(SITE_PATH), "{SITE_URL} {SITE_PATH}");
        let root = crate::designs::root().unwrap();
        let book = fs::read_to_string(root.join("book.toml")).unwrap();
        let site_url = format!("site-url = \"{SITE_PATH}\"");
        assert!(
            book.lines().any(|line| line.trim() == site_url),
            "book.toml must set `{site_url}` under [output.html]"
        );
        // The README's first lines link the published site (M0.4d).
        let readme = fs::read_to_string(root.join("README.md")).unwrap();
        let top: String = readme.lines().take(8).collect::<Vec<_>>().join("\n");
        assert!(
            top.contains(SITE_URL),
            "README.md's first lines must link {SITE_URL}"
        );
    }

    #[test]
    fn paths_resolve_without_the_filesystem() {
        assert_eq!(
            join("physics", "../start-here.md").as_deref(),
            Some("start-here.md")
        );
        assert_eq!(
            join("physics", "./aero.md").as_deref(),
            Some("physics/aero.md")
        );
        assert_eq!(join("", "../ROADMAP.md"), None);
        assert_eq!(join("a", "b/").as_deref(), Some("a/b/"));
        assert_eq!(percent_decode("%C2%B5-term"), "µ-term");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(unescape("a&amp;b"), "a&b");
    }
}
