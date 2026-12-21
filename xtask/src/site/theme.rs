//! The documentation site's look (M0.6a, ADR-164): the FusionSpace product system's mdBook theme
//! and fonts in `theme/`, every font served from the site, and the title block on the landing
//! page, the site's about box (ADR-343).
//!
//! - **Copied files stay as the system wrote them.** Each text file copied from the system opens
//!   with its SPDX line, and hpr-sim's own files with theirs. When `refs/fusionspace-design` is
//!   checked out (the local gate), every copied file is compared with the pinned revision byte for
//!   byte; CI has no `refs/`, and says so.
//! - **No request leaves the site.** No built page loads a stylesheet, script, image or frame from
//!   another server, and no built stylesheet names one in `url()` or `@import`; every `url()` the
//!   theme's stylesheets give resolves to a file the site serves.
//! - **Every brace closes.** A stylesheet of the theme with a `}` that closes nothing, a `{` left
//!   open, or a comment or string that never ends, fails: a browser drops the rules after it
//!   without a word, as it would have dropped any rule added after the stray `}` that ended
//!   `hpr.css` until 2026-10-14.
//! - **A link preview on every page.** Every page's head names the brand kit's card for HPR as
//!   its Open Graph image, by the site's whole address, with the page's own title; the site serves
//!   the card as committed, and the card is compared with the pinned revision like the theme.
//! - **The strip and the fonts on every page.** Every page of the guide links the theme, whose
//!   `body::before` draws the gradient strip, and `fonts/fonts.css`.
//! - **A title block on the landing page**, with its fields from ISO 7200 as the system's
//!   `web.md` lists them; `frame.rs` reads it for every page's footer line and ends the print page
//!   with it. Its designation is hpr-sim's, its version the workspace's, its data row
//!   names the date of the bundled motor catalog, and its date of issue is filled in at build time
//!   with the date of the commit the site is built from.

use std::fs;
use std::path::Path;
use std::process::Command;

use super::{attributes, html_files, is_web, unescape};

/// The theme folder, relative to the workspace root: mdBook's `theme/` beside `book.toml`.
const THEME: &str = "theme";
/// The product system's repository, checked out under `refs/` by `cargo xtask refs`.
pub(crate) const DESIGN_REFS: &str = "refs/fusionspace-design";
/// The revision of the product system the copied files come from (the notice strip, added
/// 2026-12-21 for ADR-275), as ADR-164 pins it (moved by ADR-198, ADR-250, ADR-343 and each revision since).
/// `refs.lock.toml`'s pin must start with it.
pub(crate) const DESIGN_REV: &str = "9e06699";
/// The lock file that pins the `refs/` checkouts, relative to the workspace root.
pub(crate) const REFS_LOCK: &str = "validation/refs.lock.toml";
/// The product system's name in [`REFS_LOCK`].
const DESIGN_NAME: &str = "fusionspace-design";
/// hpr-sim's `@font-face` rules, relative to [`THEME`]. mdBook serves the folder it is in as
/// `fonts/`.
const FONTS_CSS: &str = "fonts/fonts.css";
/// The SPDX line a stylesheet copied from the product system opens with.
const SYSTEM_SPDX: &str = "/* SPDX-License-Identifier: Apache-2.0 · Copyright 2026 Neer Patel */";
/// The SPDX line hpr-sim's own stylesheets open with.
const OWN_SPDX: &str = "/* SPDX-License-Identifier: MIT OR Apache-2.0 */";
/// The product system's page check, copied unchanged from its repository: where it sits in this
/// workspace, and where in the system's repository. It holds the numbers the system's web rules
/// set (the type scale, the reading scale, the measure, the widths) and the code that measures
/// them, which the page check's harness (`pages.js`) reads.
pub(crate) const CHECK_JS: (&str, &str) = (
    "xtask/src/site/fusionspace-check.js",
    "product/web/check/fusionspace-check.js",
);
/// The files copied unchanged from the product system: where each sits under [`THEME`], and where
/// it sits in the system's repository. The icons are the ones `chrome.rs` draws in each page's
/// chrome, and `ok` and `info`, which `parts.rs` draws in each page's status chip, in its footer; the favicon is the system's web kit's, its PNG the 32 px one; the lockup and the mark
/// are the brand kit's one-color files, which `frame.rs` draws in each page's header, its footer
/// line and the print page's title block.
pub(crate) const COPIED: [(&str, &str); 30] = [
    (
        "fusionspace-mdbook.css",
        "product/web/mdbook/fusionspace-mdbook.css",
    ),
    (
        "fonts/Archivo-Regular.woff2",
        "product/web/fonts/Archivo-Regular.woff2",
    ),
    (
        "fonts/Archivo-Italic.woff2",
        "product/web/fonts/Archivo-Italic.woff2",
    ),
    (
        "fonts/Archivo-SemiBold.woff2",
        "product/web/fonts/Archivo-SemiBold.woff2",
    ),
    (
        "fonts/Archivo-WideSemiBold.woff2",
        "product/web/fonts/Archivo-WideSemiBold.woff2",
    ),
    (
        "fonts/CascadiaMono-Regular.woff2",
        "product/web/fonts/CascadiaMono-Regular.woff2",
    ),
    (
        "fonts/CascadiaMono-SemiBold.woff2",
        "product/web/fonts/CascadiaMono-SemiBold.woff2",
    ),
    ("fonts/OFL-Archivo.txt", "product/web/fonts/OFL-Archivo.txt"),
    (
        "fonts/OFL-CascadiaMono.txt",
        "product/web/fonts/OFL-CascadiaMono.txt",
    ),
    (
        "fonts/NewCMMathSubset-Book.woff2",
        "product/web/fonts/NewCMMathSubset-Book.woff2",
    ),
    (
        "fonts/GUST-FONT-LICENSE-NewCMMath.txt",
        "product/web/fonts/GUST-FONT-LICENSE-NewCMMath.txt",
    ),
    ("fonts/LPPL-1.3c.txt", "product/web/fonts/LPPL-1.3c.txt"),
    ("favicon.svg", "kit/web/favicon.svg"),
    ("favicon.png", "kit/web/favicon-32.png"),
    ("icons/chevron.svg", "product/icons/chevron.svg"),
    ("icons/copy.svg", "product/icons/copy.svg"),
    ("icons/edit.svg", "product/icons/edit.svg"),
    ("icons/external.svg", "product/icons/external.svg"),
    ("icons/info.svg", "product/icons/info.svg"),
    ("icons/menu.svg", "product/icons/menu.svg"),
    ("icons/minus.svg", "product/icons/minus.svg"),
    ("icons/ok.svg", "product/icons/ok.svg"),
    ("icons/plus.svg", "product/icons/plus.svg"),
    ("icons/print.svg", "product/icons/print.svg"),
    ("icons/refresh.svg", "product/icons/refresh.svg"),
    ("icons/search.svg", "product/icons/search.svg"),
    ("icons/simulate.svg", "product/icons/simulate.svg"),
    ("icons/sun.svg", "product/icons/sun.svg"),
    (
        "logo/fusion-space-horizontal-void.svg",
        "kit/logo/svg/fusion-space-horizontal-void.svg",
    ),
    (
        "logo/fusion-space-mark-void.svg",
        "kit/logo/svg/fusion-space-mark-void.svg",
    ),
];
/// The brand kit's card for HPR, the link preview's image, copied unchanged from the product
/// system: where it sits under the site's source, which mdBook copies to the site as it is (so the
/// site serves it at the same path), and where it sits in the system's repository. It lives in
/// the guide's images rather than in [`THEME`], as mdBook serves no image from the theme but the
/// favicon; `cargo xtask figures` reads only SVGs, so it isn't held to the figures' colors.
pub(crate) const CARD: (&str, &str) = (
    "images/og-image-dark.png",
    "kit/projects/achernar/og-image-dark.png",
);
/// The Open Graph and X tags every page's head holds (`head.hbs`) so that a shared address draws
/// a preview, with the value each must have; `None` for those that only must not be empty.
/// `og:title` must be the page's own `<title>`, and `og:image` the site's address of [`CARD`],
/// with its width and height as the served file gives them.
const PREVIEW: [(&str, Option<&str>); 9] = [
    ("og:type", Some("website")),
    ("og:site_name", Some("FusionSpace HPR")),
    ("og:title", None),
    ("og:description", None),
    ("og:image", None),
    ("og:image:width", None),
    ("og:image:height", None),
    ("og:image:alt", None),
    ("twitter:card", Some("summary_large_image")),
];
/// The sidebar alone, which mdBook loads in a frame for a reader without scripts: no page to
/// share, with no title, so `head.hbs` gives it no preview.
const SIDEBAR_FRAME: &str = "toc.html";
/// hpr-sim's own stylesheets under [`THEME`].
const OWN: [&str; 1] = ["hpr.css"];
/// hpr-sim's own files under [`THEME`] that aren't stylesheets, each with the license line it
/// opens with: the scripts mdBook adds to every page (the notice strip's among them, ADR-275),
/// and what it adds to every page's head.
const OWN_OTHER: [(&str, &str); 3] = [
    ("hpr.js", "// SPDX-License-Identifier: MIT OR Apache-2.0"),
    (
        "awareness.js",
        "// SPDX-License-Identifier: MIT OR Apache-2.0",
    ),
    (
        "head.hbs",
        "{{!-- SPDX-License-Identifier: MIT OR Apache-2.0 --}}",
    ),
];
/// The product system's `@font-face` rules, which [`FONTS_CSS`] holds with the system's folder
/// ([`FONTS_FOLDER`]) dropped from each address: mdBook serves the file beside the fonts.
const SYSTEM_FONTS_CSS: &str = "product/web/fonts.css";
/// How the system's font addresses start, and how hpr-sim's start.
const FONTS_FOLDER: (&str, &str) = ("url('fonts/", "url('");
/// The colors the browser's own bar takes on a light system and on a dark one, Paper and Void
/// (`web.md`, *Theme*; the system's `kit/web/head.html`).
const THEME_COLORS: [(&str, &str); 2] = [("light", "#F3F4F7"), ("dark", "#0B0F1C")];
/// The theme's stylesheet, which draws the strip, and the fonts' stylesheet, as every built page
/// of the guide links them.
const PAGE_STYLES: [&str; 2] = ["theme/fusionspace-mdbook.css", "fonts/fonts.css"];
/// The landing page's source, relative to the site's source folder; mdBook builds it as both
/// `start-here.html` and `index.html`.
const LANDING: &str = "start-here.md";
/// The built landing page, relative to the site's output folder.
const LANDING_HTML: &str = "index.html";
/// How the landing page's source opens the title block, and how its HTML does.
const BLOCK_OPEN: &str = "<div class=\"title-block\">";
/// hpr-sim's designation in the product system's register (ADR-164).
pub(super) const DESIGNATION: &str = "`FS-ACHERNAR · SW · TOOL 001`";
/// The title block's fields, in order: ISO 7200's, as the product system's `web.md` names them.
pub(super) const FIELDS: [&str; 9] = [
    "Owner",
    "Title",
    "Designation",
    "Version",
    "Date of issue",
    "Status",
    "Units",
    "Data",
    "Fonts",
];
/// The statuses the product system gives a tool.
pub(super) const STATUSES: [&str; 2] = ["RELEASED", "IN PREPARATION"];
/// The date of issue as the source writes it, which the build replaces with the commit's date.
const ISSUE_DATE: &str =
    "<span id=\"issue-date\">the date of the commit the site is built from</span>";
/// The bundled motor catalog, relative to the workspace root, whose capture date the data row
/// names.
const CATALOG: &str = "crates/hpr-motor/data/thrustcurve/catalog.json";

/// What [`check_sources`] found: the problems, and whether the copies were compared with the
/// product system's checkout.
pub(super) struct Sources {
    pub problems: Vec<String>,
    pub compared: bool,
}

/// Checks `theme/` and the landing page's title block, before anything is built.
pub(super) fn check_sources(root: &Path, source: &Path) -> Result<Sources, String> {
    let theme = root.join(THEME);
    let mut problems = Vec::new();
    let copied_css = COPIED
        .iter()
        .map(|(file, _)| *file)
        .filter(|file| file.ends_with(".css"));
    for file in copied_css.chain([FONTS_CSS]) {
        let text = read(&theme.join(file))?;
        if text.lines().next() != Some(SYSTEM_SPDX) {
            problems.push(format!(
                "{THEME}/{file}: a file copied from the product system keeps its first line, \
                 `{SYSTEM_SPDX}`"
            ));
        }
    }
    problems.extend(missing_copies(&theme));
    if !source.join(CARD.0).is_file() {
        problems.push(format!(
            "docs/{} is missing: copy it unchanged from the system's {}",
            CARD.0, CARD.1
        ));
    }
    for (file, spdx) in OWN_OTHER {
        if read(&theme.join(file))?.lines().next() != Some(spdx) {
            problems.push(format!(
                "{THEME}/{file}: hpr-sim's own file opens with `{spdx}`"
            ));
        }
    }
    for file in OWN.into_iter().chain([FONTS_CSS]) {
        let text = read(&theme.join(file))?;
        if OWN.contains(&file) && text.lines().next() != Some(OWN_SPDX) {
            problems.push(format!(
                "{THEME}/{file}: hpr-sim's own stylesheet opens with `{OWN_SPDX}`"
            ));
        }
        let dir = Path::new(file).parent().unwrap_or(Path::new(""));
        for url in css_urls(&text) {
            let target = theme.join(dir).join(&url);
            // mdBook serves a stylesheet at the theme's root from `theme/` in the site, so `../`
            // from it reaches the guide's own files, under `docs/`.
            let in_guide = dir.as_os_str().is_empty()
                && url
                    .strip_prefix("../")
                    .is_some_and(|rest| !rest.contains("..") && source.join(rest).is_file());
            if is_web(&url) || !(target.is_file() || in_guide) {
                problems.push(format!(
                    "{THEME}/{file}: `url({url})` is not a file in {THEME}/, so the site would \
                     not serve it"
                ));
            }
        }
    }
    problems.extend(fonts_without_license(&theme)?);
    let commit = locked_commit(&read(&root.join(REFS_LOCK))?)?;
    if !commit.starts_with(DESIGN_REV) {
        problems.push(format!(
            "{REFS_LOCK} pins {DESIGN_NAME} at {commit}, and the theme was copied from \
             {DESIGN_REV}: copy the theme and {} again from the new revision and update \
             {DESIGN_REV} here, in {THEME}/README.md and in THIRD-PARTY-NOTICES.md",
            CHECK_JS.0
        ));
    }
    let design = root.join(DESIGN_REFS);
    let compared = design.is_dir();
    if compared {
        for (file, original) in COPIED {
            let ours = fs::read(theme.join(file))
                .map_err(|err| format!("could not read {THEME}/{file}: {err}"))?;
            match committed_file(&design, &commit, original) {
                Ok(theirs) if theirs == ours => {}
                Ok(_) => problems.push(format!(
                    "{THEME}/{file} differs from {original} at {commit}: copy it unchanged from \
                     the pinned revision"
                )),
                Err(why) => problems.push(format!(
                    "could not read {original} at {commit} to compare with {THEME}/{file}: {why}"
                )),
            }
        }
        let (card, original) = CARD;
        let ours = fs::read(source.join(card))
            .map_err(|err| format!("could not read docs/{card}: {err}"))?;
        match committed_file(&design, &commit, original) {
            Ok(theirs) if theirs == ours => {}
            Ok(_) => problems.push(format!(
                "docs/{card} differs from {original} at {commit}: copy it unchanged from the \
                 pinned revision"
            )),
            Err(why) => problems.push(format!(
                "could not read {original} at {commit} to compare with docs/{card}: {why}"
            )),
        }
        let (local, original) = CHECK_JS;
        let ours =
            fs::read(root.join(local)).map_err(|err| format!("could not read {local}: {err}"))?;
        match committed_file(&design, &commit, original) {
            Ok(theirs) if theirs == ours => {}
            Ok(_) => problems.push(format!(
                "{local} differs from {original} at {commit}: copy it unchanged from the pinned \
                 revision"
            )),
            Err(why) => problems.push(format!(
                "could not read {original} at {commit} to compare with {local}: {why}"
            )),
        }
        match committed_file(&design, &commit, SYSTEM_FONTS_CSS) {
            Ok(theirs) => problems.extend(
                fonts_problems(
                    &read(&theme.join(FONTS_CSS))?,
                    &String::from_utf8_lossy(&theirs),
                )
                .into_iter()
                .map(|why| format!("{THEME}/{FONTS_CSS}: {why} ({SYSTEM_FONTS_CSS} at {commit})")),
            ),
            Err(why) => problems.push(format!(
                "could not read {SYSTEM_FONTS_CSS} at {commit} to compare with \
                 {THEME}/{FONTS_CSS}: {why}"
            )),
        }
    }
    let faces = font_faces(&read(&theme.join(FONTS_CSS))?);
    for file in ["fusionspace-mdbook.css", "hpr.css"] {
        if let Some(why) = brace_problem(&read(&theme.join(file))?) {
            problems.push(format!(
                "{THEME}/{file}: {why}, so a browser drops the rules it swallows"
            ));
        }
        for family in first_families(&read(&theme.join(file))?) {
            if !faces.contains(&family) {
                problems.push(format!(
                    "{THEME}/{file} sets the font `{family}`, and {THEME}/{FONTS_CSS} has no \
                     `@font-face` for it, so the site would not serve it"
                ));
            }
        }
    }
    let landing = read(&source.join(LANDING))?;
    let catalog = read(&root.join(CATALOG))?;
    let captured = catalog_date(&catalog)?;
    problems.extend(
        title_block_problems(&landing, env!("CARGO_PKG_VERSION"), &captured)
            .into_iter()
            .map(|why| format!("{LANDING}: the title block {why}")),
    );
    Ok(Sources { problems, compared })
}

/// The commit [`REFS_LOCK`] pins [`DESIGN_NAME`] at.
pub(crate) fn locked_commit(lock: &str) -> Result<String, String> {
    let lock: toml::Value = toml::from_str(lock).map_err(|err| format!("{REFS_LOCK}: {err}"))?;
    lock.get("git")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .find(|entry| entry.get("name").and_then(toml::Value::as_str) == Some(DESIGN_NAME))
        .and_then(|entry| entry.get("commit"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{REFS_LOCK} pins no commit for {DESIGN_NAME}"))
}

/// A file's bytes as `commit` holds it in the git checkout at `design`: what was committed, not
/// what the working tree holds, so neither a later checkout nor a line-ending conversion moves
/// the comparison.
pub(crate) fn committed_file(design: &Path, commit: &str, path: &str) -> Result<Vec<u8>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(design)
        .args(["show", &format!("{commit}:{path}")])
        .output()
        .map_err(|err| format!("could not run git: {err}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(output.stdout)
}

/// Where a stylesheet's braces don't pair, outside comments and quoted strings: the line of the
/// first `}` that closes nothing, of a comment or string that never ends, or how many `{` are
/// left open at its end. A backslash escapes the character after it, in a string or out.
fn brace_problem(css: &str) -> Option<String> {
    let mut depth = 0usize;
    let mut line = 1;
    let mut chars = css.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\n' => line += 1,
            '\\' => {
                if chars.next() == Some('\n') {
                    line += 1;
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let from = line;
                let mut star = false;
                let mut closed = false;
                for c in chars.by_ref() {
                    if c == '\n' {
                        line += 1;
                    }
                    if star && c == '/' {
                        closed = true;
                        break;
                    }
                    star = c == '*';
                }
                if !closed {
                    return Some(format!("line {from} opens a comment that never ends"));
                }
            }
            '"' | '\'' => {
                let from = line;
                let mut closed = false;
                while let Some(d) = chars.next() {
                    match d {
                        '\\' => {
                            if chars.next() == Some('\n') {
                                line += 1;
                            }
                        }
                        '\n' => {
                            line += 1;
                            closed = true;
                            break;
                        }
                        _ if d == c => {
                            closed = true;
                            break;
                        }
                        _ => {}
                    }
                }
                if !closed {
                    return Some(format!("line {from} opens a string that never ends"));
                }
            }
            '{' => depth += 1,
            '}' if depth == 0 => {
                return Some(format!("line {line} has a `}}` that closes nothing"));
            }
            '}' => depth -= 1,
            _ => {}
        }
    }
    (depth > 0).then(|| format!("{depth} `{{` left open at its end"))
}

/// The font each `font-family` declaration of a stylesheet asks for first, its others being the
/// fallbacks, outside `@font-face` rules.
fn first_families(css: &str) -> Vec<String> {
    let mut families = Vec::new();
    for rule in css.split('}') {
        if rule.contains("@font-face") {
            continue;
        }
        for (at, _) in rule.match_indices("font-family:") {
            let value = &rule[at + "font-family:".len()..];
            let value = value.split([';', '}']).next().unwrap_or("");
            let first = value.split(',').next().unwrap_or("").trim();
            let family = first.trim_matches(['\'', '"']).to_owned();
            if !family.is_empty() && !families.contains(&family) {
                families.push(family);
            }
        }
    }
    families
}

/// Each `@font-face` rule of a stylesheet, from its at-keyword to its closing brace.
fn face_rules(css: &str) -> Vec<&str> {
    css.split_inclusive('}')
        .filter_map(|chunk| chunk.rfind("@font-face").map(|at| chunk[at..].trim()))
        .collect()
}

/// How hpr-sim's `@font-face` rules (`ours`) differ from the product system's (`theirs`), each
/// of the system's taken with [`FONTS_FOLDER`]'s change to its addresses: the same rules, in the
/// same order, character for character, so the system's `unicode-range` and metric-matched
/// fallback faces come with them (#383).
fn fonts_problems(ours: &str, theirs: &str) -> Vec<String> {
    let (folder, here) = FONTS_FOLDER;
    let wanted: Vec<String> = face_rules(theirs)
        .into_iter()
        .map(|rule| rule.replace(folder, here))
        .collect();
    let got = face_rules(ours);
    let mut problems = Vec::new();
    for (i, rule) in wanted.iter().enumerate() {
        match got.get(i) {
            Some(have) if have == rule => {}
            Some(have) => problems.push(format!(
                "`@font-face` rule {} is `{have}`, and the system's is `{rule}`",
                i + 1
            )),
            None => problems.push(format!("lacks the system's `{rule}`")),
        }
    }
    for extra in got.iter().skip(wanted.len()) {
        problems.push(format!("has `{extra}`, which the system's file lacks"));
    }
    problems
}

/// The families a stylesheet's `@font-face` rules declare.
fn font_faces(css: &str) -> Vec<String> {
    css.split('}')
        .filter(|rule| rule.contains("@font-face"))
        .flat_map(first_families_in_face)
        .collect()
}

/// The `font-family` an `@font-face` rule declares.
fn first_families_in_face(rule: &str) -> Option<String> {
    let (_, value) = rule.split_once("font-family:")?;
    let value = value.split(';').next()?.trim();
    Some(value.trim_matches(['\'', '"']).to_owned())
}

/// Reads a text file, naming it in the error.
fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|err| format!("could not read {}: {err}", path.display()))
}

/// Every font file in `theme/fonts/` without its license beside it: `Family-Style.woff2` needs
/// `OFL-Family.txt`, as the product system ships them.
/// Each file of [`COPIED`] missing from `theme`. Where the system's checkout is absent, as in CI,
/// nothing else would see one gone: mdBook serves its own book as the favicon when the theme has
/// none, and the served-file check compares only the files the theme holds.
fn missing_copies(theme: &Path) -> Vec<String> {
    COPIED
        .iter()
        .filter(|(file, _)| !theme.join(file).is_file())
        .map(|(file, original)| {
            format!("{THEME}/{file} is missing: copy it unchanged from the system's {original}")
        })
        .collect()
}

fn fonts_without_license(theme: &Path) -> Result<Vec<String>, String> {
    let fonts = theme.join("fonts");
    let entries =
        fs::read_dir(&fonts).map_err(|err| format!("could not list {}: {err}", fonts.display()))?;
    let mut problems = Vec::new();
    for entry in entries {
        let name = entry
            .map_err(|err| format!("could not list {}: {err}", fonts.display()))?
            .file_name()
            .to_string_lossy()
            .into_owned();
        let Some(stem) = name.strip_suffix(".woff2") else {
            continue;
        };
        let family = stem.split_once('-').map_or(stem, |(family, _)| family);
        let licenses = match NON_OFL_FONTS.iter().find(|(face, _)| *face == family) {
            Some((_, licenses)) => licenses.iter().map(|l| (*l).to_owned()).collect(),
            None => vec![format!("OFL-{family}.txt")],
        };
        for license in licenses {
            if !fonts.join(&license).is_file() {
                problems.push(format!(
                    "{THEME}/fonts/{name}: no `{license}` beside it; a font's license travels \
                     with the font"
                ));
            }
        }
    }
    Ok(problems)
}

/// The faces under a license other than the SIL Open Font License, each with the files its
/// license asks to travel with it: the math face, a renamed subset of New Computer Modern Math
/// under the GUST Font License, which is the LPPL 1.3c with a request to rename a changed font.
const NON_OFL_FONTS: [(&str, &[&str]); 1] = [(
    "NewCMMathSubset",
    &["GUST-FONT-LICENSE-NewCMMath.txt", "LPPL-1.3c.txt"],
)];

/// The addresses a stylesheet names in `url(...)` and `@import`, unquoted.
fn css_urls(css: &str) -> Vec<String> {
    // CSS keywords ignore case. ASCII lowercasing keeps every byte where it was, so the matches
    // in `lower` index `css` too.
    let lower = css.to_ascii_lowercase();
    let mut urls = Vec::new();
    for (at, _) in lower.match_indices("url(") {
        let rest = &css[at + 4..];
        if let Some((inside, _)) = rest.split_once(')') {
            urls.push(inside.trim().trim_matches(['\'', '"']).to_owned());
        }
    }
    for (at, _) in lower.match_indices("@import") {
        let rest = css[at + 7..].trim_start();
        if rest.to_ascii_lowercase().starts_with("url(") {
            continue;
        }
        let quote = rest.chars().next().filter(|c| *c == '"' || *c == '\'');
        if let Some(quote) = quote
            && let Some((inside, _)) = rest[1..].split_once(quote)
        {
            urls.push(inside.to_owned());
        }
    }
    urls
}

/// The date `catalog.json` records for its snapshot of ThrustCurve.org, `snapshot.captured`.
fn catalog_date(catalog: &str) -> Result<String, String> {
    let json: serde_json::Value =
        serde_json::from_str(catalog).map_err(|err| format!("{CATALOG}: {err}"))?;
    json.pointer("/snapshot/captured")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{CATALOG} has no `snapshot.captured` date"))
}

/// What is wrong with the landing page's title block, as phrases following "the title block":
/// it is missing or not last, a field is missing, out of order or extra, or an entry disagrees
/// with the workspace (`version`) or the motor catalog (`captured`).
fn title_block_problems(page: &str, version: &str, captured: &str) -> Vec<String> {
    let Some((_, block)) = page.split_once(BLOCK_OPEN) else {
        return vec![format!("is missing: open it with `{BLOCK_OPEN}`")];
    };
    let Some((block, after)) = block.split_once("</div>") else {
        return vec!["has no closing `</div>`".to_owned()];
    };
    let mut problems = Vec::new();
    // Link reference definitions print nothing, so they may follow it.
    let trailing = after
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !(line.starts_with('[') && line.contains("]: ")));
    if let Some(line) = trailing {
        problems.push(format!("must end the page, and `{line}` follows it"));
    }
    let rows: Vec<(String, String)> = block
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with('|'))
        .skip(2)
        .filter_map(|line| {
            let cells: Vec<&str> = line.trim_matches('|').split(" | ").collect();
            match cells.as_slice() {
                [field, entry] => Some((field.trim().to_owned(), entry.trim().to_owned())),
                _ => None,
            }
        })
        .collect();
    let fields: Vec<&str> = rows.iter().map(|(field, _)| field.as_str()).collect();
    if fields != FIELDS {
        problems.push(format!(
            "has the fields {fields:?}; it needs {FIELDS:?}, in that order, one row each"
        ));
    }
    let entry = |name: &str| {
        rows.iter()
            .find(|(field, _)| field == name)
            .map_or("", |(_, entry)| entry.as_str())
    };
    if entry("Designation") != DESIGNATION {
        problems.push(format!("gives the designation as {DESIGNATION}"));
    }
    let given = entry("Version");
    let number = given.split_once(',').map_or(given, |(number, _)| number);
    if number != version {
        problems.push(format!(
            "gives version `{number}`, and the workspace is at {version}"
        ));
    }
    if entry("Date of issue") != ISSUE_DATE {
        problems.push(format!(
            "gives its date of issue as `{ISSUE_DATE}`, which the build fills in"
        ));
    }
    // The status may be followed by a colon and what it means.
    let status = entry("Status");
    let status = status.split_once(':').map_or(status, |(word, _)| word);
    if !STATUSES.contains(&status) {
        problems.push(format!("gives a status from {STATUSES:?}, first"));
    }
    if !entry("Data").contains(&format!("catalog captured {captured}")) {
        problems.push(format!(
            "names the motor catalog's date, `catalog captured {captured}`, from {CATALOG}"
        ));
    }
    problems
}

/// The date of the commit the site is built from, `YYYY-MM-DD`, as git gives it.
pub(super) fn commit_date(root: &Path) -> Result<String, String> {
    let output = Command::new("git")
        .args(["log", "-1", "--format=%cs", "HEAD"])
        .current_dir(root)
        .output()
        .map_err(|err| format!("could not run git for the title block's date: {err}"))?;
    let date = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if !output.status.success() || !is_date(&date) {
        return Err(format!(
            "git gave no commit date for the title block (`{date}`): {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(date)
}

/// Whether `text` is a date as `YYYY-MM-DD`.
pub(super) fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

/// Fills the title block's date of issue with `date` on every built page of the guide that
/// carries it (the landing page twice, as `index.html` and `start-here.html`, and the print
/// page). Returns how many pages it filled; the landing page must be one.
pub(super) fn fill_issue_date(output: &Path, date: &str) -> Result<usize, String> {
    let mut names = Vec::new();
    html_files(output, "", &mut names)?;
    let filled = ISSUE_DATE.replace("the date of the commit the site is built from", date);
    let mut count = 0;
    let mut landing = false;
    for name in names.iter().filter(|name| !name.starts_with("api/")) {
        let path = output.join(name);
        let html = read(&path)?;
        if !html.contains(ISSUE_DATE) {
            continue;
        }
        fs::write(&path, html.replace(ISSUE_DATE, &filled))
            .map_err(|err| format!("could not write {}: {err}", path.display()))?;
        count += 1;
        landing |= name == LANDING_HTML;
    }
    if !landing {
        return Err(format!(
            "{LANDING_HTML} has no `{ISSUE_DATE}` to fill with the date of issue"
        ));
    }
    Ok(count)
}

/// Checks the built site: every page of the guide links the theme and the fonts, no page or
/// stylesheet makes a request that leaves the site. `frame.rs` checks what every page ends with:
/// the one-line footer, and on the print page the title block.
pub(super) fn check_built(root: &Path, output: &Path) -> Result<Vec<String>, String> {
    let mut problems = served_unchanged(&root.join(THEME), output)?;
    let card = fs::read(root.join(super::SOURCE).join(CARD.0))
        .map_err(|err| format!("could not read {}/{}: {err}", super::SOURCE, CARD.0))?;
    let served = fs::read(output.join(CARD.0)).ok();
    if served.as_deref() != Some(card.as_slice()) {
        problems.push(format!(
            "{} is not {}/{} as committed: mdBook didn't serve the link preview's image",
            CARD.0,
            super::SOURCE,
            CARD.0
        ));
    }
    let size = png_size(&card).ok_or_else(|| {
        format!(
            "{}/{} is not a PNG whose size can be read",
            super::SOURCE,
            CARD.0
        )
    })?;
    let mut names = Vec::new();
    html_files(output, "", &mut names)?;
    for name in &names {
        let html = read(&output.join(name))?;
        for request in outside_requests(&html) {
            problems.push(format!("{name}: {request} leaves the site"));
        }
        if !name.starts_with("api/") {
            problems.extend(
                missing_page_styles(&html)
                    .into_iter()
                    .map(|wanted| format!("{name}: no stylesheet link to `{wanted}`")),
            );
            problems.extend(
                head_problems(&html)
                    .into_iter()
                    .chain(if name == SIDEBAR_FRAME {
                        Vec::new()
                    } else {
                        preview_problems(&html, size)
                    })
                    .map(|why| format!("{name}: {why}")),
            );
        }
    }
    let mut sheets = Vec::new();
    css_files(output, "", &mut sheets)?;
    for name in &sheets {
        let css = read(&output.join(name))?;
        let dir = output.join(Path::new(name).parent().unwrap_or(Path::new("")));
        let ours = name.starts_with("theme/") || name.starts_with("fonts/");
        problems.extend(stylesheet_problems(name, &css, ours, |path| {
            dir.join(path).is_file()
        }));
    }
    Ok(problems)
}

/// Whether the site serves `theme/` as it is committed: each file under `theme/fonts/` as
/// `fonts/` in the site, each stylesheet and script in `theme/` as `theme/`, and the favicons
/// at the site's root. mdBook serves its own fonts at the same address, `fonts/fonts.css`, when
/// it doesn't take the theme's, and its own book as the favicon when the theme has none.
fn served_unchanged(theme: &Path, output: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let mut served = Vec::new();
    for (dir, site) in [("fonts", "fonts"), ("", "theme")] {
        let from = theme.join(dir);
        let entries = fs::read_dir(&from)
            .map_err(|err| format!("could not list {}: {err}", from.display()))?;
        for entry in entries {
            let entry = entry.map_err(|err| format!("could not list {}: {err}", from.display()))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            let favicon = dir.is_empty() && name.starts_with("favicon.");
            if path.is_dir()
                || (dir.is_empty() && !(name.ends_with(".css") || name.ends_with(".js") || favicon))
            {
                continue;
            }
            let committed = if dir.is_empty() {
                format!("{THEME}/{name}")
            } else {
                format!("{THEME}/{dir}/{name}")
            };
            let at = if favicon {
                name.clone()
            } else {
                format!("{site}/{name}")
            };
            served.push((path, committed, at));
        }
    }
    for (path, committed, site) in served {
        let ours =
            fs::read(&path).map_err(|err| format!("could not read {}: {err}", path.display()))?;
        if fs::read(output.join(&site)).ok().as_deref() != Some(ours.as_slice()) {
            problems.push(format!(
                "{site} is not {committed} as committed: mdBook didn't serve the theme's file"
            ));
        }
    }
    Ok(problems)
}

/// What a built page's head lacks (#383; `web.md`, *Using it in a project* and *Theme*): a
/// `color-scheme` meta of `light dark`, and the `theme-color` a browser takes on a light system
/// and on a dark one, [`THEME_COLORS`]. A browser takes the first `theme-color` meta whose
/// `media` matches, or that has none, so mdBook's own white one, after hpr-sim's, is never
/// taken. A `media` other than a color scheme is a problem: the check can't say when it holds.
fn head_problems(html: &str) -> Vec<String> {
    let metas: Vec<&str> = tags(html, "meta").collect();
    let named = |name: &str| {
        metas
            .iter()
            .filter(|tag| attributes(tag, "name").any(|value| value == name))
            .copied()
            .collect::<Vec<&str>>()
    };
    let mut problems = Vec::new();
    let schemes = named("color-scheme");
    if !schemes
        .iter()
        .any(|tag| attributes(tag, "content").any(|value| value == "light dark"))
    {
        problems.push("no `<meta name=\"color-scheme\" content=\"light dark\">`".to_owned());
    }
    let colors = named("theme-color");
    for (scheme, wanted) in THEME_COLORS {
        let mut taken = None;
        for tag in &colors {
            let media = attributes(tag, "media").map(unescape).next();
            let matches = match media.as_deref().map(str::trim) {
                None | Some("") => true,
                Some(media) => match media
                    .strip_prefix('(')
                    .and_then(|rest| rest.strip_suffix(')'))
                    .and_then(|rest| rest.split_once(':'))
                    .map(|(feature, value)| (feature.trim(), value.trim()))
                {
                    Some(("prefers-color-scheme", value)) => value == scheme,
                    _ => {
                        problems.push(format!(
                            "a `theme-color` meta for `{media}`, which the check can't read"
                        ));
                        false
                    }
                },
            };
            if matches {
                taken = attributes(tag, "content").map(unescape).next();
                break;
            }
        }
        match taken {
            Some(color) if color.eq_ignore_ascii_case(wanted) => {}
            Some(color) => problems.push(format!(
                "a browser on a {scheme} system takes the `theme-color` `{color}`, not `{wanted}`"
            )),
            None => problems.push(format!(
                "no `theme-color` meta for a {scheme} system (`{wanted}`)"
            )),
        }
    }
    problems.dedup();
    problems
}

/// What is wrong with a built page's link preview, the tags of [`PREVIEW`]: a tag missing or
/// given twice, or a value off what it must be. `og:title` must be the page's own `<title>`, as
/// mdBook writes both; `og:image` the site's address of [`CARD`], whole, as a preview's reader
/// fetches it from another server; and the image's width and height `size`, the served file's.
fn preview_problems(html: &str, size: (u32, u32)) -> Vec<String> {
    let metas: Vec<&str> = tags(html, "meta").collect();
    let title = html
        .split_once("<title>")
        .and_then(|(_, rest)| rest.split_once("</title>"))
        .map(|(title, _)| title.trim());
    let image = format!("{}{}", super::SITE_URL, CARD.0);
    let (width, height) = (size.0.to_string(), size.1.to_string());
    let mut problems = Vec::new();
    for (key, wanted) in PREVIEW {
        let attribute = if key.starts_with("og:") {
            "property"
        } else {
            "name"
        };
        let values: Vec<&str> = metas
            .iter()
            .filter(|tag| attributes(tag, attribute).any(|value| value == key))
            .filter_map(|tag| attributes(tag, "content").next())
            .collect();
        let [value] = values.as_slice() else {
            problems.push(if values.is_empty() {
                format!("no `<meta {attribute}=\"{key}\">` for the link preview")
            } else {
                format!(
                    "{} `<meta {attribute}=\"{key}\">` tags, where a preview takes one",
                    values.len()
                )
            });
            continue;
        };
        let wanted = match key {
            "og:title" => title,
            "og:image" => Some(image.as_str()),
            "og:image:width" => Some(width.as_str()),
            "og:image:height" => Some(height.as_str()),
            _ => wanted,
        };
        match wanted {
            Some(wanted) if *value != wanted => {
                problems.push(format!("`{key}` is `{value}`, not `{wanted}`"));
            }
            None if value.trim().is_empty() => problems.push(format!("`{key}` is empty")),
            _ => {}
        }
    }
    problems
}

/// A PNG's width and height in pixels, from its header; `None` if `bytes` isn't a PNG.
fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
    if !bytes.starts_with(SIGNATURE) || bytes.get(12..16) != Some(b"IHDR".as_slice()) {
        return None;
    }
    let word = |at: usize| {
        bytes
            .get(at..at + 4)
            .and_then(|word| word.try_into().ok())
            .map(u32::from_be_bytes)
    };
    Some((word(16)?, word(20)?))
}

/// The stylesheets of [`PAGE_STYLES`] a built page of the guide doesn't link. A page that links
/// the bundle links each file it joins (`bundle.rs`, which checks it joins them as served).
fn missing_page_styles(html: &str) -> Vec<&'static str> {
    let mut styles: Vec<String> = tags(html, "link")
        .filter(|tag| attributes(tag, "rel").any(|rel| rel == "stylesheet"))
        .flat_map(|tag| attributes(tag, "href").map(unescape).collect::<Vec<_>>())
        .collect();
    let bundle = super::bundle::BUNDLE;
    if styles
        .iter()
        .any(|href| href == bundle || href.ends_with(&format!("/{bundle}")))
    {
        styles.extend(super::bundle::parts().map(str::to_owned));
    }
    PAGE_STYLES
        .into_iter()
        .filter(|wanted| {
            !styles
                .iter()
                .any(|href| href == wanted || href.ends_with(&format!("/{wanted}")))
        })
        .collect()
}

/// What is wrong with a built stylesheet, `name`: an address on another server in `url()` or
/// `@import`, and, for the theme's own (`ours`), an address that names no file the site serves
/// (`exists` answers for a path relative to the stylesheet).
fn stylesheet_problems(
    name: &str,
    css: &str,
    ours: bool,
    exists: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut problems = Vec::new();
    for url in css_urls(css) {
        if url.starts_with("data:") {
            continue;
        }
        if is_web(&url) {
            problems.push(format!("{name}: `{url}` leaves the site"));
        } else if ours && !exists(url.split(['?', '#']).next().unwrap_or("")) {
            problems.push(format!("{name}: `url({url})`: no such file in the site"));
        }
    }
    problems
}

/// The elements named `name` in `html`, each from its `<` to its `>`.
fn tags<'a>(html: &'a str, name: &str) -> impl Iterator<Item = &'a str> + 'a {
    let open = format!("<{name}");
    let starts: Vec<usize> = html
        .match_indices(&open)
        .filter(|(at, _)| {
            html.as_bytes()
                .get(at + open.len())
                .is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b'>')
        })
        .map(|(at, _)| at)
        .collect();
    starts.into_iter().filter_map(move |start| {
        html[start..]
            .find('>')
            .map(|end| &html[start..=start + end])
    })
}

/// The requests a page makes to another server: a `<link>`'s `href` (a stylesheet, an icon, a
/// preloaded font) and any element's `src` or `srcset`, when it names an address on the web. A
/// link a reader follows, `<a href>`, is not a request.
fn outside_requests(html: &str) -> Vec<String> {
    let mut requests = Vec::new();
    for tag in tags(html, "link") {
        for href in attributes(tag, "href").map(unescape) {
            if is_web(&href) {
                requests.push(format!("`<link href=\"{href}\">`"));
            }
        }
    }
    for name in ["src", "srcset"] {
        for value in attributes(html, name).map(unescape) {
            if value.split(',').any(|candidate| is_web(candidate.trim())) {
                requests.push(format!("`{name}=\"{value}\"`"));
            }
        }
    }
    requests
}

/// Lists the stylesheets under `dir`, relative to it, into `out`.
fn css_files(dir: &Path, prefix: &str, out: &mut Vec<String>) -> Result<(), String> {
    let entries =
        fs::read_dir(dir).map_err(|err| format!("could not list {}: {err}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|err| format!("could not list {}: {err}", dir.display()))?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        let path = entry.path();
        if path.is_dir() {
            css_files(&path, &format!("{name}/"), out)?;
        } else if name.ends_with(".css") {
            out.push(name);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_brace_that_closes_nothing_or_one_left_open_fails() {
        let ok = "a { b: c; }\n@media print { a { b: '}'; } }\n/* } { */ d { e: \"{\"; }\n";
        assert_eq!(brace_problem(ok), None);
        assert_eq!(
            brace_problem("a { b: c; }\n  d { e: f; }\n}\ng { h: i; }\n").as_deref(),
            Some("line 3 has a `}` that closes nothing")
        );
        assert_eq!(
            brace_problem("@container (x) {\n a { b: c; }\n").as_deref(),
            Some("1 `{` left open at its end")
        );
        assert_eq!(brace_problem("/* a\n} */ b { c: 'd\\'}'; }\n"), None);
        assert_eq!(brace_problem(".a\\} { b: c; }\n"), None);
        assert_eq!(
            brace_problem("a {}\n/* a note\nb { c: d; }\n").as_deref(),
            Some("line 2 opens a comment that never ends")
        );
        assert_eq!(
            brace_problem("a { b: c; }\nd { e: 'f; }").as_deref(),
            Some("line 2 opens a string that never ends")
        );
        assert_eq!(
            brace_problem("a { b: 'c\\\nd'; }\n}\n").as_deref(),
            Some("line 3 has a `}` that closes nothing")
        );
    }

    /// A title block as the landing page writes it, for version 1.2.3 and a catalog captured on
    /// 2026-01-02, followed by a link definition.
    fn block() -> String {
        format!(
            "Prose.\n\n{BLOCK_OPEN}\n\n| Field | Entry |\n|---|---|\n| Owner | FusionSpace |\n\
             | Title | t |\n| Designation | {DESIGNATION} |\n| Version | 1.2.3, not yet released |\n\
             | Date of issue | {ISSUE_DATE} |\n| Status | IN PREPARATION |\n| Units | SI |\n\
             | Data | Thrust curves: catalog captured 2026-01-02. |\n| Fonts | f |\n\n</div>\n\n\
             [x]: https://example.com\n"
        )
    }

    #[test]
    fn a_title_block_as_the_page_writes_it_passes() {
        assert_eq!(
            title_block_problems(&block(), "1.2.3", "2026-01-02"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_title_block_must_be_there_and_last() {
        let missing = title_block_problems("Prose.\n", "1.2.3", "2026-01-02");
        assert!(missing[0].starts_with("is missing"), "{missing:?}");
        let followed = format!("{}\nMore prose.\n", block());
        let problems = title_block_problems(&followed, "1.2.3", "2026-01-02");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("`More prose.` follows it"),
            "{problems:?}"
        );
    }

    #[test]
    fn a_title_block_names_every_field_in_order() {
        let dropped = block().replace("| Units | SI |\n", "");
        let problems = title_block_problems(&dropped, "1.2.3", "2026-01-02");
        assert!(problems[0].starts_with("has the fields"), "{problems:?}");
        let swapped = block().replace(
            "| Owner | FusionSpace |\n| Title | t |",
            "| Title | t |\n| Owner | FusionSpace |",
        );
        let problems = title_block_problems(&swapped, "1.2.3", "2026-01-02");
        assert!(problems[0].starts_with("has the fields"), "{problems:?}");
    }

    #[test]
    fn a_title_block_agrees_with_the_workspace_and_the_catalog() {
        let problems = title_block_problems(&block(), "1.2.4", "2026-01-02");
        assert_eq!(
            problems,
            ["gives version `1.2.3`, and the workspace is at 1.2.4"]
        );
        let problems = title_block_problems(&block(), "1.2.3", "2026-01-03");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("catalog captured 2026-01-03"),
            "{problems:?}"
        );
        let other = block().replace(DESIGNATION, "`FS · SW · TOOL 004`");
        assert_eq!(
            title_block_problems(&other, "1.2.3", "2026-01-02"),
            [format!("gives the designation as {DESIGNATION}")]
        );
        let explained = block().replace("IN PREPARATION", "IN PREPARATION: no release yet");
        assert!(title_block_problems(&explained, "1.2.3", "2026-01-02").is_empty());
        let status = block().replace("IN PREPARATION", "BETA: IN PREPARATION");
        assert_eq!(
            title_block_problems(&status, "1.2.3", "2026-01-02").len(),
            1
        );
        let date = block().replace(ISSUE_DATE, "2026-10-05");
        assert_eq!(title_block_problems(&date, "1.2.3", "2026-01-02").len(), 1);
    }

    #[test]
    fn requests_to_other_servers_are_found_and_links_are_not() {
        let html = "<link rel=\"stylesheet\" href=\"https://fonts.example/a.css\">\
                    <link rel=\"icon\" href=\"favicon.svg\">\
                    <script src=\"//cdn.example/x.js\"></script><img src=\"a.png\">\
                    <img srcset=\"a.png 1x, https://cdn.example/b.png 2x\">\
                    <a href=\"https://github.com/\">a link</a>";
        let requests = outside_requests(html);
        assert_eq!(requests.len(), 3, "{requests:?}");
        assert!(requests[0].contains("fonts.example"));
        assert!(requests[1].contains("//cdn.example/x.js"));
        assert!(requests[2].contains("srcset"));
        assert!(outside_requests("<a href=\"https://github.com/\">x</a>").is_empty());
    }

    #[test]
    fn stylesheet_addresses_are_read_from_url_and_import() {
        let css = "@import \"https://fonts.example/a.css\";\n@import url('b.css');\n\
                   @font-face { src: url('A.woff2') format('woff2'); }\n\
                   body { background: url(\"data:image/png;base64,xx\"); }";
        assert_eq!(
            css_urls(css),
            [
                "b.css",
                "A.woff2",
                "data:image/png;base64,xx",
                "https://fonts.example/a.css"
            ]
        );
    }

    #[test]
    fn a_page_links_the_theme_and_the_fonts_by_their_own_names() {
        let link = |href: &str| format!("<link rel=\"stylesheet\" href=\"{href}\">");
        let both = format!(
            "{}{}",
            link("../theme/fusionspace-mdbook.css"),
            link("../fonts/fonts.css")
        );
        assert!(missing_page_styles(&both).is_empty());
        // A hashed name is not the theme's, and an icon is not a stylesheet.
        let hashed = format!(
            "{}{}<link rel=\"icon\" href=\"fonts/fonts.css\">",
            link("theme/fusionspace-mdbook-1a2b.css"),
            link("myfonts/fonts.css")
        );
        assert_eq!(missing_page_styles(&hashed), PAGE_STYLES);
        // The bundle carries both; a file of another name ending in its name doesn't.
        assert!(missing_page_styles(&link("../theme/site.css")).is_empty());
        assert_eq!(
            missing_page_styles(&link("../theme/mysite.css")),
            PAGE_STYLES
        );
    }

    #[test]
    fn a_page_head_names_the_scheme_and_the_bar_colors_first() {
        let scheme = "<meta name=\"color-scheme\" content=\"light dark\">";
        let light = "<meta name=\"theme-color\" content=\"#F3F4F7\" \
                     media=\"(prefers-color-scheme: light)\">";
        let dark = "<meta name=\"theme-color\" content=\"#0b0f1c\" \
                    media=\"(prefers-color-scheme: dark)\">";
        let mdbook = "<meta name=\"theme-color\" content=\"#ffffff\">";
        let ours = format!("{scheme}{light}{dark}{mdbook}");
        assert_eq!(head_problems(&ours), Vec::<String>::new());
        // mdBook's head alone: its white bar on both systems, and no scheme.
        assert_eq!(
            head_problems(mdbook),
            [
                "no `<meta name=\"color-scheme\" content=\"light dark\">`",
                "a browser on a light system takes the `theme-color` `#ffffff`, not `#F3F4F7`",
                "a browser on a dark system takes the `theme-color` `#ffffff`, not `#0B0F1C`",
            ]
        );
        // mdBook's meta first is taken first, on both systems.
        let late = format!("{scheme}{mdbook}{light}{dark}");
        assert_eq!(head_problems(&late).len(), 2, "{:?}", head_problems(&late));
        // Only the light one: a dark system takes mdBook's.
        let half = format!("{scheme}{light}{mdbook}");
        assert_eq!(
            head_problems(&half),
            ["a browser on a dark system takes the `theme-color` `#ffffff`, not `#0B0F1C`"]
        );
        // Without mdBook's, a dark system has none.
        assert_eq!(
            head_problems(&format!("{scheme}{light}")),
            ["no `theme-color` meta for a dark system (`#0B0F1C`)"]
        );
        // A media the check can't read is named, once.
        let wide = "<meta name=\"theme-color\" content=\"#F3F4F7\" media=\"(min-width: 9px)\">";
        let problems = head_problems(&format!("{scheme}{wide}{light}{dark}"));
        assert_eq!(
            problems,
            ["a `theme-color` meta for `(min-width: 9px)`, which the check can't read"]
        );
    }

    /// A page's head as `head.hbs` and mdBook write it, with the link preview's tags.
    fn previewed(title: &str) -> String {
        format!(
            "<title>{title}</title>\
             <meta property=\"og:type\" content=\"website\">\
             <meta property=\"og:site_name\" content=\"FusionSpace HPR\">\
             <meta property=\"og:title\" content=\"{title}\">\
             <meta property=\"og:description\" content=\"A simulator.\">\
             <meta property=\"og:image\" content=\"https://hpr.fusionspace.co/{}\">\
             <meta property=\"og:image:width\" content=\"1200\">\
             <meta property=\"og:image:height\" content=\"630\">\
             <meta property=\"og:image:alt\" content=\"The card.\">\
             <meta name=\"twitter:card\" content=\"summary_large_image\">",
            CARD.0
        )
    }

    #[test]
    fn a_page_head_draws_the_link_preview() {
        let ours = previewed("Getting started - FusionSpace HPR");
        assert_eq!(preview_problems(&ours, (1200, 630)), Vec::<String>::new());
        // mdBook's head alone draws no preview.
        let problems = preview_problems("<title>Aerodynamics</title>", (1200, 630));
        assert_eq!(problems.len(), PREVIEW.len(), "{problems:?}");
        assert_eq!(
            problems[0],
            "no `<meta property=\"og:type\">` for the link preview"
        );
        assert_eq!(
            problems[8],
            "no `<meta name=\"twitter:card\">` for the link preview"
        );
        // Another page's title, an image by its path alone, and a card of another size.
        let other = ours.replace(
            "og:title\" content=\"Getting started",
            "og:title\" content=\"Start here",
        );
        let relative = ours.replace("https://hpr.fusionspace.co/images/", "images/");
        assert_eq!(
            preview_problems(&other, (1200, 630)),
            [
                "`og:title` is `Start here - FusionSpace HPR`, not `Getting started - FusionSpace HPR`"
            ]
        );
        assert_eq!(
            preview_problems(&relative, (1200, 630)),
            [format!(
                "`og:image` is `{}`, not `https://hpr.fusionspace.co/{}`",
                CARD.0, CARD.0
            )]
        );
        assert_eq!(
            preview_problems(&ours, (1280, 640)),
            [
                "`og:image:width` is `1200`, not `1280`",
                "`og:image:height` is `630`, not `640`"
            ]
        );
        // A tag given twice, an empty one, and X's small card.
        let twice = format!("{ours}<meta property=\"og:type\" content=\"article\">");
        assert_eq!(
            preview_problems(&twice, (1200, 630)),
            ["2 `<meta property=\"og:type\">` tags, where a preview takes one"]
        );
        let empty = ours.replace("content=\"The card.\"", "content=\" \"");
        assert_eq!(
            preview_problems(&empty, (1200, 630)),
            ["`og:image:alt` is empty"]
        );
        let small = ours.replace("summary_large_image", "summary");
        assert_eq!(
            preview_problems(&small, (1200, 630)),
            ["`twitter:card` is `summary`, not `summary_large_image`"]
        );
    }

    #[test]
    fn the_card_is_a_png_of_1200_by_630() {
        let root = crate::designs::root().unwrap();
        let card = fs::read(root.join(super::super::SOURCE).join(CARD.0)).unwrap();
        assert_eq!(png_size(&card), Some((1200, 630)));
        assert_eq!(png_size(b"GIF89a"), None);
        assert_eq!(png_size(&card[..20]), None);
    }

    #[test]
    fn the_fonts_are_the_systems_with_their_folder_dropped() {
        let theirs = "/* the system's */\n\
            @font-face { font-family: 'Archivo'; src: url('fonts/Archivo-Regular.woff2') \
            format('woff2'); unicode-range: U+0000-00FF; }\n\
            @font-face { font-family: 'Archivo Fallback'; src: local('Arial'); size-adjust: 101%; }\n";
        let ours = "/* hpr-sim's, naming its `@font-face` rules */\n\
            @font-face { font-family: 'Archivo'; src: url('Archivo-Regular.woff2') \
            format('woff2'); unicode-range: U+0000-00FF; }\n\
            @font-face { font-family: 'Archivo Fallback'; src: local('Arial'); size-adjust: 101%; }\n";
        assert_eq!(fonts_problems(ours, theirs), Vec::<String>::new());
        // A hand-written file: no `unicode-range`, no fallback face.
        let own = "@font-face { font-family: 'Archivo'; src: url('Archivo-Regular.woff2') \
            format('woff2'); }\n";
        let problems = fonts_problems(own, theirs);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(
            problems[0].starts_with("`@font-face` rule 1 is"),
            "{}",
            problems[0]
        );
        assert!(problems[1].contains("Archivo Fallback"), "{}", problems[1]);
        // The system's addresses as they are name a folder mdBook doesn't serve.
        assert_eq!(fonts_problems(theirs, theirs).len(), 1);
        // A face the system lacks.
        let extra = format!("{ours}@font-face {{ font-family: 'Georgia'; }}\n");
        assert_eq!(
            fonts_problems(&extra, theirs),
            ["has `@font-face { font-family: 'Georgia'; }`, which the system's file lacks"]
        );
    }

    #[test]
    fn a_stylesheet_names_only_files_the_site_serves() {
        let css = "@font-face { src: url('A.woff2'); }\n@font-face { src: URL('B.woff2'); }\n\
                   @IMPORT \"https://fonts.example/c.css\";";
        let exists = |path: &str| path == "A.woff2";
        assert_eq!(
            stylesheet_problems("fonts/fonts.css", css, true, exists),
            [
                "fonts/fonts.css: `url(B.woff2)`: no such file in the site",
                "fonts/fonts.css: `https://fonts.example/c.css` leaves the site"
            ]
        );
        // mdBook's own stylesheets name files only it knows about; only their requests count.
        assert_eq!(
            stylesheet_problems("css/general.css", css, false, exists),
            ["css/general.css: `https://fonts.example/c.css` leaves the site"]
        );
    }

    #[test]
    fn every_font_the_theme_sets_has_a_face() {
        let theme = "html { font-family: 'Archivo', system-ui, sans-serif; }\n\
                     code, pre { font-family: 'Cascadia Mono', Menlo !important; }\n\
                     h1 { font-family: \"Cascadia Mono\", monospace; }";
        assert_eq!(first_families(theme), ["Archivo", "Cascadia Mono"]);
        let faces = "@font-face { font-family: 'Archivo'; src: url('a.woff2'); }";
        assert_eq!(font_faces(faces), ["Archivo"]);
        assert!(first_families(faces).is_empty());
    }

    #[test]
    fn the_served_theme_must_be_the_committed_one() {
        let dir = std::env::temp_dir().join(format!("hpr-served-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let (theme, site) = (dir.join("theme"), dir.join("site"));
        for path in [theme.join("fonts"), site.join("fonts"), site.join("theme")] {
            fs::create_dir_all(path).unwrap();
        }
        fs::write(theme.join("fonts/fonts.css"), "ours").unwrap();
        fs::write(theme.join("x.css"), "x").unwrap();
        fs::write(theme.join("README.md"), "not served").unwrap();
        fs::write(site.join("fonts/fonts.css"), "ours").unwrap();
        fs::write(site.join("theme/x.css"), "x").unwrap();
        fs::write(theme.join("favicon.svg"), "the mark").unwrap();
        fs::write(site.join("favicon.svg"), "the mark").unwrap();
        assert!(served_unchanged(&theme, &site).unwrap().is_empty());
        // mdBook's own book as the favicon.
        fs::write(site.join("favicon.svg"), "a book").unwrap();
        let problems = served_unchanged(&theme, &site).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("favicon.svg is not theme/favicon.svg"),
            "{problems:?}"
        );
        fs::write(site.join("favicon.svg"), "the mark").unwrap();
        // mdBook's own fonts at the same address.
        fs::write(site.join("fonts/fonts.css"), "open sans").unwrap();
        let problems = served_unchanged(&theme, &site).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("fonts/fonts.css is not"),
            "{problems:?}"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_copy_missing_from_the_theme_fails() {
        assert!(missing_copies(&crate::designs::root().unwrap().join(THEME)).is_empty());
        let dir = std::env::temp_dir().join(format!("hpr-copies-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (file, _) in COPIED {
            let path = dir.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "x").unwrap();
        }
        assert!(missing_copies(&dir).is_empty());
        fs::remove_file(dir.join("favicon.png")).unwrap();
        let problems = missing_copies(&dir);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].starts_with("theme/favicon.png is missing"),
            "{problems:?}"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_lock_names_the_design_commit() {
        let lock = "[[git]]\nname = \"other\"\ncommit = \"aaa\"\n\n[[git]]\n\
                    name = \"fusionspace-design\"\ncommit = \"32770a4f\"\n";
        assert_eq!(locked_commit(lock).unwrap(), "32770a4f");
        assert!(locked_commit("[[git]]\nname = \"other\"\n").is_err());
    }

    #[test]
    fn dates_are_iso() {
        assert!(is_date("2026-10-05"));
        assert!(!is_date("2026-10-5"));
        assert!(!is_date("2026/10/05"));
        assert!(!is_date("the date"));
    }

    #[test]
    fn a_font_needs_its_license_beside_it() {
        let dir = std::env::temp_dir().join(format!("hpr-theme-{}", std::process::id()));
        let fonts = dir.join("fonts");
        // A run that panicked here may have left the folder behind under the same process id.
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&fonts).unwrap();
        fs::write(fonts.join("Face-Regular.woff2"), b"x").unwrap();
        let problems = fonts_without_license(&dir).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("OFL-Face.txt"), "{problems:?}");
        fs::write(fonts.join("OFL-Face.txt"), b"license").unwrap();
        assert!(fonts_without_license(&dir).unwrap().is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    /// The committed theme passes its own source checks, and the copied stylesheet still draws
    /// the strip.
    #[test]
    fn the_committed_theme_passes() {
        let root = crate::designs::root().unwrap();
        let sources = check_sources(&root, &root.join(super::super::SOURCE)).unwrap();
        assert_eq!(sources.problems, Vec::<String>::new());
        let css = read(&root.join(THEME).join("fusionspace-mdbook.css")).unwrap();
        assert!(
            css.contains("body::before"),
            "the theme no longer draws the strip"
        );
    }
}
