//! How the pages read: the voice check and its report (M0.14a; ADR-284; the voice section of
//! `docs/writing.md`).
//!
//! A page can be correct and still read as if nobody in particular wrote it. `cargo xtask voice`
//! counts, per page and per 100 words, the patterns behind that ([`Pattern`]): bold-label list
//! items (less the four labels of a model page's *In short* box, [`read_page`]), internal labels, sentences over 25 words, hedges and stacked hedges, minimizers
//! ("simply", "just"), signposts ("In this section"), and first person on a reference page. It
//! also reports the register, which has no limit of its own beyond first person on a reference
//! page: "I", "we", "you" and contractions per 100 words,
//! the mean sentence length and the share of sentences over 25 words (the guide's sentence
//! targets). The counted patterns are held to the limits the guide sets ([`Pattern::limit`]) in
//! the report, and on a held page they fail the check (ADR-285): every page the site's table of
//! contents lists ([`CONTENTS`]) and the two it shows beside it ([`HELD_BESIDE`]) stays within
//! every limit and both sentence targets. So do the help snapshots ([`HELP`]), the census of the
//! commands' messages ([`crate::messages`]), the Python package's README and docstrings
//! ([`PYTHON_README`], [`DOCSTRINGS`]) and each crate's front page ([`front_page`]).
//!
//! It fails on every page on [`STOCK`], the stock phrases: puffery ("seamless"), inflated words
//! ("pivotal"), the vocabulary that spread with generated text ("delve"), buzz verbs
//! ("leverages"), "it's important to note", vague sources ("research has shown"), wordy phrases
//! ("in order to"), recaps ("In conclusion") and chat residue ("I hope this helps"). Each entry
//! cites the published lists that name it, and a test fails without it. A word with a technical
//! sense in this project stays off the list, or keeps only its other forms: "robust", "deploy",
//! "streamline", "boost" and "powerful" (a more powerful motor) are off it, and "leverage" (a
//! lever arm), "utilization", and the bare "garner" and "foster" (also surnames) are left out of
//! their entries
//! (`docs/research/plain-voice-docs.md`).
//!
//! With no path it reads this repository's pages ([`SCOPE`], less [`LEFT_OUT`]), prints the
//! per-page report, and fails on a stock phrase in them or a held page that misses ([`page_misses`]);
//! `cargo xtask site` fails on the same two ([`check`]). The report isn't committed (#1495): the
//! site's build writes it onto [`PAGE`] each time ([`site_report`]), so no two pull requests
//! conflict on it. Given paths, it reads each file, or each page under a directory (Markdown, HTML
//! or text), and prints the report, so fusionspace.co's pages and the design system's are read the
//! same way; only a stock phrase fails there.
//!
//! What it reads as prose is the text a reader sees: not code (blocks or inline), math, HTML
//! tags, images or link addresses. Headings and table cells count toward words, labels and stock
//! phrases; only paragraphs and list items count as sentences, and only they are read for hedges,
//! minimizers, signposts and the register.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use pulldown_cmark::{Event, LinkType, Parser, Tag, TagEnd};

use crate::markdown as site;

/// The `voice` command's line in `cargo xtask help`; `cargo voice` takes the same arguments.
pub const USAGE: &str =
    "  voice [PATH...]          Report how the pages read (M0.14a): per page and per 100 words,
                           bold-label items, labels, long sentences, hedges, minimizers and
                           signposts against the writing guide's limits, and the register. With
                           no path it reads this repository's pages and prints the report the
                           site's docs/voice-report.md shows; given paths, it reads each file, or each
                           page under a directory (a `.help` file as a command's help, a `.rs`
                           file given as its path as a crate's front page), and
                           prints the report (after `--`, a path may start with `-`). Fails on
                           a stock phrase, and with no path on a held page over a limit or
                           missing a sentence target (ADR-285). The held pages include
                           the census of the commands' messages (ADR-292), one
                           page a crate, read from its source, the Python package's
                           README and docstrings, and each crate's front page.
  voice --long --messages  List each sentence over 25 words in that census, one a line with
                           the file and line of its literal.
  voice --messages         Print the whole census, a crate at a time: each line it read, with
                           the file and line of its literal, code shown as `…`. For reading
                           the messages through.
  voice --long [--] PATH...
                           List each sentence over 25 words on the pages at PATH, one a line
                           with its file, line and length, code and math shown as `…`. It
                           fails only on bad usage or a missing path.";

/// The paths read when no path is given, relative to the workspace root: the pages people read,
/// and the pull request and issue templates.
const SCOPE: [&str; 8] = [
    "README.md",
    "CHANGELOG.md",
    "CONTRIBUTING.md",
    "docs",
    ".github",
    HELP,
    PYTHON_README,
    DOCSTRINGS,
];

/// The snapshots of each `hpr` command's `--help` (`crates/hpr-cli/tests/help.rs`), read by
/// [`read_help`] and held, every one, beside the site's pages (M0.14d1).
const HELP: &str = "crates/hpr-cli/tests/help/";

/// The Python package's README, its front page on PyPI, held beside the site's pages (M0.14d4).
const PYTHON_README: &str = "crates/hpr-py/README.md";

/// The snapshot of the Python package's docstrings as `help()` shows them
/// (`crates/hpr-py/tests/test_docstrings.py`), held beside the site's pages (M0.14d4).
const DOCSTRINGS: &str = "crates/hpr-py/tests/docstrings.md";

/// Where the crates are: each directory under it with a `Cargo.toml` is one, and its `src/lib.rs`
/// opens with the `//!` docs docs.rs shows as its front page ([`front_page`]), held (M0.14d4).
const CRATES_DIR: &str = "crates/";

/// Pages under [`SCOPE`] left as they are (ADR-284 §5), each with the reason.
const LEFT_OUT: [(&str, &str); 7] = [
    ("docs/decisions/", "decision records are history"),
    (
        "docs/DECISIONS.md",
        "the decision records' index, written from their titles",
    ),
    ("docs/decisions-and-roadmap.md", "a records page"),
    (
        "docs/ROADMAP.md",
        "the open work a records page is written from",
    ),
    ("docs/roadmap-done.md", "the done-work archive"),
    (
        "docs/research/",
        "research notes keep their wording until they're next edited",
    ),
    (
        "docs/SUMMARY.md",
        "the site's table of contents: links, not prose",
    ),
];

/// Reference pages, which stay impersonal (ADR-284 §2): a model's equations, a file format, a
/// command's options, a glossary. First person on one counts against a limit of zero.
const REFERENCE: [&str; 6] = [
    "docs/physics/",
    "docs/format/",
    "docs/cli.md",
    "docs/glossary.md",
    HELP,
    DOCSTRINGS,
];

/// The site's table of contents. Every page it lists is held to every limit and both sentence
/// targets (ADR-285 §1), less [`LEFT_OUT`], so a page added to it is held from its first commit.
/// One that misses ([`page_misses`]) fails the check.
const CONTENTS: &str = "docs/SUMMARY.md";

/// The pages the site shows outside its table of contents, held with it: the README, the
/// repository's front page (M0.14b), and the site's 404 page (M0.14c1).
const HELD_BESIDE: [&str; 2] = ["README.md", "docs/404.md"];

/// The one page [`LEFT_OUT`] names that the table of contents lists: the records page, which
/// ADR-284 §5 leaves as it is. Any other link to a page [`LEFT_OUT`] covers is refused, so a site
/// page can't leave the hold by moving under a left-out directory.
const LISTED_LEFT_OUT: &str = "docs/decisions-and-roadmap.md";

/// The writing guide's sentence targets: at most this many words a sentence on average...
const MEAN_TARGET: usize = 20;

/// ...and fewer than one sentence in this many over 25 words (under 10%).
const LONG_SHARE_TARGET: usize = 10;

/// A sentence longer than this many words is a long one, for the report and for `--long`.
const LONG_WORDS: usize = 25;

/// The site's page for the per-page report, relative to the workspace root. Its file is a stub;
/// the site's build puts [`site_report`] in its place, so the page is always the pages' own.
pub const PAGE: &str = "docs/voice-report.md";

/// The line on [`PAGE`]'s stub that marks it as one: the site's build refuses a page at that
/// path without it, so a page written there by hand can't be replaced unseen.
pub const STUB_MARKER: &str = "<!-- voice-report: the site's build writes this page -->";

/// The report's lead, the one sentence under its title (the site's pages open so); the stub
/// carries it too.
pub const LEAD: &str = "How each page reads against the writing guide's voice limits, written from \
    the pages by the site's build each time it runs.";

/// The report's trust note, after its lead, as every site page opens (the stub carries it too).
pub const TRUST_NOTE: &str = "> **How far to trust it.** The counts find the patterns the writing \
    guide lists in each page's words. They miss other awkward sentences, so a page within every \
    limit can still read badly. The build writes them from the pages each time, so they match the \
    pages the site shows.";

/// The report's `##` sections, in order: [`PAGE`]'s stub carries the same headings, so the site's
/// checks of a page's sections read the stub as the page it becomes.
pub const SECTIONS: [&str; 3] = ["The limits", "Each page", "What the commands say"];

/// The writing guide's voice section, as a link from [`PAGE`], which sits beside it in `docs/`.
const GUIDE_VOICE: &str = "writing.md#voice";

/// The writing guide's voice section on the site, for a report on pages given as paths.
const GUIDE_URL: &str = "https://hpr.fusionspace.co/writing.html#voice";

/// Where the decision records [`report`] cites are read: on GitHub, as the site links them.
const DECISIONS_URL: &str =
    "https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions";

/// The file extensions read under a directory given as a path.
const EXTENSIONS: [&str; 6] = ["md", "markdown", "html", "htm", "txt", "help"];

/// How a file is read, by its extension: HTML, a help snapshot, or else Markdown (plain text
/// included). A `.rs` file given as a path is read as Markdown, as its front page ([`front_page`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    Markdown,
    Html,
    Help,
}

impl Format {
    fn of(path: &Path) -> Self {
        match extension(path).as_deref() {
            Some("html" | "htm") => Format::Html,
            Some("help") => Format::Help,
            _ => Format::Markdown,
        }
    }

    fn read(self, source: &str) -> Reading {
        match self {
            Format::Markdown => read_markdown(source),
            Format::Html => read_html(source),
            Format::Help => read_help(source),
        }
    }
}

/// Directories never walked into, besides hidden ones: build output and dependencies.
const SKIPPED_DIRS: [&str; 3] = ["node_modules", "target", "_build"];

/// What stands in for code and math in the prose: one word in a sentence's length, and never part
/// of a phrase.
pub const CODE: char = '\u{E000}';

/// Why a stock phrase is on the list: the rows of `docs/research/plain-voice-docs.md` §1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Puffery,
    Inflated,
    Vocabulary,
    BuzzVerb,
    NoteThat,
    VagueSource,
    Wordy,
    Recap,
    ChatResidue,
}

impl Kind {
    fn says(self) -> &'static str {
        match self {
            Kind::Puffery => "puffery: say what it does, with a number if there is one",
            Kind::Inflated => "an inflated word: say what happened",
            Kind::Vocabulary => "a word that spread with generated text: use the plain one",
            Kind::BuzzVerb => "a buzz verb: use, help, let or allow",
            Kind::NoteThat => "a note-that phrase: just say it",
            Kind::VagueSource => "a vague source: name the study and its number",
            Kind::Wordy => "a wordy phrase: to, because, now, can",
            Kind::Recap => "a recap: say it once, where it belongs",
            Kind::ChatResidue => "chat residue: a page isn't a conversation",
        }
    }
}

/// One entry of the stock-phrase list.
struct Stock {
    /// The forms matched, in lower case, each a whole word or a run of whole words with no
    /// punctuation between them. The first names the entry.
    forms: &'static [&'static str],
    kind: Kind,
    /// Phrases that start with one of [`Self::forms`] and are left alone: technical terms.
    allowed: &'static [&'static str],
    /// The published lists that name it, numbered as `docs/research/plain-voice-docs.md`'s
    /// sources are: 1 and 2 Wikipedia's "Words to watch" and its signs of generated writing, 3
    /// Google's and 4 Microsoft's style guides, 5 GOV.UK's, 6 to 8 the studies of excess
    /// vocabulary, 9 the design system's writing rules, 10 the Federal Plain Language
    /// Guidelines.
    sources: &'static [u8],
}

/// The stock phrases: the only patterns that fail a build. Each has a test that fails without it
/// (`every_stock_entry_catches_its_sample`), and none is on a model page
/// (`no_stock_phrase_on_the_model_pages`).
const STOCK: &[Stock] = &[
    Stock {
        forms: &["seamless", "seamlessly"],
        kind: Kind::Puffery,
        allowed: &["seamless tube", "seamless tubes", "seamless tubing"],
        sources: &[6, 9],
    },
    Stock {
        forms: &[
            "revolutionary",
            "revolutionize",
            "revolutionizes",
            "revolutionized",
        ],
        kind: Kind::Puffery,
        allowed: &[],
        sources: &[1, 6, 9],
    },
    Stock {
        forms: &["cutting-edge", "cutting edge"],
        kind: Kind::Puffery,
        allowed: &[],
        sources: &[1],
    },
    Stock {
        forms: &["world-class", "world class"],
        kind: Kind::Puffery,
        allowed: &[],
        sources: &[1],
    },
    Stock {
        forms: &["groundbreaking", "ground-breaking"],
        kind: Kind::Puffery,
        allowed: &[],
        sources: &[2, 6, 8],
    },
    Stock {
        forms: &["innovative"],
        kind: Kind::Puffery,
        allowed: &[],
        sources: &[1, 6],
    },
    Stock {
        forms: &["effortless", "effortlessly"],
        kind: Kind::Puffery,
        allowed: &[],
        sources: &[9],
    },
    Stock {
        forms: &["magic", "magical"],
        kind: Kind::Puffery,
        allowed: &["magic bytes", "magic byte", "magic number", "magic numbers"],
        sources: &[9],
    },
    Stock {
        forms: &["vibrant"],
        kind: Kind::Puffery,
        allowed: &[],
        sources: &[2],
    },
    Stock {
        forms: &["nestled"],
        kind: Kind::Puffery,
        allowed: &[],
        sources: &[2],
    },
    Stock {
        forms: &["in the heart of"],
        kind: Kind::Puffery,
        allowed: &[],
        sources: &[2],
    },
    Stock {
        forms: &["testament"],
        kind: Kind::Inflated,
        allowed: &[],
        sources: &[2],
    },
    Stock {
        forms: &["pivotal"],
        kind: Kind::Inflated,
        allowed: &[],
        sources: &[2, 6],
    },
    Stock {
        forms: &["tapestry"],
        kind: Kind::Inflated,
        allowed: &[],
        sources: &[2],
    },
    Stock {
        forms: &[
            "plays a key role",
            "plays a crucial role",
            "plays a vital role",
            "plays a pivotal role",
            "plays a significant role",
            "play a key role",
            "play a crucial role",
            "play a vital role",
            "play a pivotal role",
            "play a significant role",
        ],
        kind: Kind::Inflated,
        allowed: &[],
        sources: &[2],
    },
    Stock {
        forms: &["delve", "delves", "delved", "delving"],
        kind: Kind::Vocabulary,
        allowed: &[],
        sources: &[2, 6, 8],
    },
    Stock {
        forms: &["showcase", "showcases", "showcased", "showcasing"],
        kind: Kind::Vocabulary,
        allowed: &[],
        sources: &[2, 6, 8],
    },
    Stock {
        forms: &["garners", "garnered", "garnering"],
        kind: Kind::Vocabulary,
        allowed: &[],
        sources: &[2, 6, 8],
    },
    Stock {
        forms: &["boast", "boasts", "boasted", "boasting"],
        kind: Kind::Vocabulary,
        allowed: &[],
        sources: &[2, 8],
    },
    Stock {
        forms: &["intricate", "intricacies"],
        kind: Kind::Vocabulary,
        allowed: &[],
        sources: &[2, 6, 8],
    },
    Stock {
        forms: &["realm", "realms"],
        kind: Kind::Vocabulary,
        allowed: &[],
        sources: &[6, 8],
    },
    Stock {
        forms: &["meticulous", "meticulously"],
        kind: Kind::Vocabulary,
        allowed: &[],
        sources: &[2, 6],
    },
    Stock {
        forms: &["commendable"],
        kind: Kind::Vocabulary,
        allowed: &[],
        sources: &[6],
    },
    Stock {
        forms: &["leverages", "leveraged", "leveraging"],
        kind: Kind::BuzzVerb,
        allowed: &[],
        sources: &[2, 3, 5, 6],
    },
    Stock {
        forms: &["utilize", "utilizes", "utilized", "utilizing"],
        kind: Kind::BuzzVerb,
        allowed: &[],
        sources: &[3, 4, 5, 6],
    },
    Stock {
        forms: &["facilitate", "facilitates", "facilitated", "facilitating"],
        kind: Kind::BuzzVerb,
        allowed: &[],
        sources: &[5, 6],
    },
    Stock {
        forms: &["empower", "empowers", "empowered", "empowering"],
        kind: Kind::BuzzVerb,
        allowed: &[],
        sources: &[5, 6],
    },
    Stock {
        forms: &["fosters", "fostered", "fostering"],
        kind: Kind::BuzzVerb,
        allowed: &[],
        sources: &[2, 5, 6],
    },
    Stock {
        forms: &["it's important to note", "it is important to note"],
        kind: Kind::NoteThat,
        allowed: &[],
        sources: &[2],
    },
    Stock {
        forms: &["worth noting"],
        kind: Kind::NoteThat,
        allowed: &[],
        sources: &[2],
    },
    Stock {
        forms: &["it should be noted"],
        kind: Kind::NoteThat,
        allowed: &[],
        sources: &[1],
    },
    Stock {
        forms: &["please note"],
        kind: Kind::NoteThat,
        allowed: &[],
        sources: &[3],
    },
    Stock {
        forms: &["research has shown"],
        kind: Kind::VagueSource,
        allowed: &[],
        sources: &[1],
    },
    Stock {
        forms: &["experts argue", "experts declare"],
        kind: Kind::VagueSource,
        allowed: &[],
        sources: &[1, 2],
    },
    Stock {
        forms: &["in order to"],
        kind: Kind::Wordy,
        allowed: &[],
        sources: &[3, 4, 5, 10],
    },
    Stock {
        forms: &["a number of"],
        kind: Kind::Wordy,
        allowed: &[],
        sources: &[10],
    },
    Stock {
        forms: &["is able to", "are able to"],
        kind: Kind::Wordy,
        allowed: &[],
        sources: &[10],
    },
    Stock {
        forms: &["at this point in time"],
        kind: Kind::Wordy,
        allowed: &[],
        sources: &[10],
    },
    Stock {
        forms: &["in summary"],
        kind: Kind::Recap,
        allowed: &[],
        sources: &[2],
    },
    Stock {
        forms: &["in conclusion"],
        kind: Kind::Recap,
        allowed: &[],
        sources: &[2],
    },
    Stock {
        forms: &["i hope this helps"],
        kind: Kind::ChatResidue,
        allowed: &[],
        sources: &[2],
    },
];

/// A pattern counted per 100 words and held to a limit in the report, and in the build on a
/// held page (ADR-285, [`held_paths`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pattern {
    BoldLabels,
    Labels,
    LongSentences,
    Hedges,
    StackedHedges,
    Minimizers,
    Signposts,
    FirstPersonOnReference,
}

impl Pattern {
    const ALL: [Pattern; 8] = [
        Pattern::BoldLabels,
        Pattern::Labels,
        Pattern::LongSentences,
        Pattern::Hedges,
        Pattern::StackedHedges,
        Pattern::Minimizers,
        Pattern::Signposts,
        Pattern::FirstPersonOnReference,
    ];

    fn name(self) -> &'static str {
        match self {
            Pattern::BoldLabels => "Bold-label items",
            Pattern::Labels => "Labels",
            Pattern::LongSentences => "Sentences over 25 words",
            Pattern::Hedges => "Hedges",
            Pattern::StackedHedges => "Stacked hedges",
            Pattern::Minimizers => "Minimizers",
            Pattern::Signposts => "Signposts",
            Pattern::FirstPersonOnReference => "First person on a reference page",
        }
    }

    /// The most a page may hold per 100 words, as the writing guide's voice section sets it.
    fn limit(self) -> f64 {
        match self {
            Pattern::BoldLabels => 0.5,
            Pattern::Labels => 0.5,
            Pattern::LongSentences => 0.5,
            Pattern::Hedges => 1.0,
            Pattern::StackedHedges => 0.1,
            Pattern::Minimizers => 0.1,
            Pattern::Signposts => 0.1,
            Pattern::FirstPersonOnReference => 0.0,
        }
    }

    /// How many the page holds, or `None` where the pattern doesn't apply.
    fn count(self, page: &Page) -> Option<usize> {
        Some(match self {
            Pattern::BoldLabels => page.bold_labels,
            Pattern::Labels => page.labels,
            Pattern::LongSentences => page.long,
            Pattern::Hedges => page.hedges,
            Pattern::StackedHedges => page.stacked,
            Pattern::Minimizers => page.minimizers,
            Pattern::Signposts => page.signposts,
            Pattern::FirstPersonOnReference if page.reference => page.first_person,
            Pattern::FirstPersonOnReference => return None,
        })
    }

    /// Whether the page holds more than the limit allows: `count × 100 > limit × words`, exactly.
    fn over(self, page: &Page) -> bool {
        self.count(page)
            .is_some_and(|count| count as f64 * 100.0 > self.limit() * page.words as f64)
    }

    /// How many more the page holds than the limit allows at its length: the fewest to take
    /// out, the words staying as they are, for [`Pattern::over`] to pass. It steps down with
    /// `over`'s own comparison, so the two can't disagree; 0 when the page is within it.
    fn excess(self, page: &Page) -> usize {
        let Some(count) = self.count(page) else {
            return 0;
        };
        let mut within = count;
        while within > 0 && within as f64 * 100.0 > self.limit() * page.words as f64 {
            within -= 1;
        }
        count - within
    }
}

/// Hedge words (the honesty rule's limits use them; stacked in one sentence, they read as
/// defensive). "may" counts only in lower case, so the month doesn't.
const HEDGES: [&str; 15] = [
    "may",
    "might",
    "could",
    "possibly",
    "perhaps",
    "probably",
    "likely",
    "seems",
    "seem",
    "seemed",
    "appears",
    "apparently",
    "presumably",
    "potentially",
    "arguably",
];

/// Minimizers: words that tell the reader a thing is easy (research note §1, sources 3 and 4).
/// "just" before a word of place or time ("just below the speed of sound") and "how quickly"
/// measure something, so they don't count.
const MINIMIZERS: [&str; 6] = ["simply", "just", "easy", "easily", "quick", "quickly"];

/// Words after "just" that make it a measure of place or time, not a minimizer.
const JUST_WHERE: [&str; 16] = [
    "below", "above", "after", "before", "under", "over", "past", "outside", "inside", "short",
    "beyond", "behind", "ahead", "aft", "forward", "off",
];

/// Signposts: sentences about the page instead of its subject. A page's opening sentence on what
/// it covers is the house style, so "this page" isn't one. A form starting `^` counts only at the
/// start of a sentence ("This section compares ...", not "the tests that pin this section"). "In
/// short" counts only as a recap, before a comma: a heading isn't read for signposts, and "In
/// short." is the label of a model page's summary box.
const SIGNPOSTS: [&str; 18] = [
    "in this section",
    "^this section",
    "in the next section",
    "^the next section",
    "the following section",
    "as mentioned",
    "as noted above",
    "as noted earlier",
    "as discussed",
    "as we saw",
    "as you can see",
    "as shown above",
    "as described above",
    "let's",
    "let us",
    "in short",
    "we will now",
    "now we will",
];

/// Words before a capital I that make it a numeral, a name or a motor's impulse class, not the
/// writer: "Type I", "Saturn I", "an I motor".
const NUMERAL_BEFORE_I: [&str; 27] = [
    "type", "types", "class", "classes", "level", "levels", "phase", "part", "parts", "appendix",
    "stage", "grade", "mark", "case", "region", "zone", "model", "series", "saturn", "titan", "an",
    "table", "tables", "figure", "figures", "volume", "chapter",
];

/// Words after a capital I that make it a motor's impulse class: "I motors", "I impulse".
const CLASS_AFTER_I: [&str; 5] = ["motor", "motors", "class", "impulse", "reload"];

/// Contractions ending in `'s` (the rest are told by their ending): pronouns and the like, not
/// possessives.
const S_CONTRACTIONS: [&str; 11] = [
    "it's", "that's", "there's", "here's", "what's", "who's", "where's", "let's", "he's", "she's",
    "how's",
];

/// Words ending in a period that don't end a sentence.
const ABBREVIATIONS: [&str; 23] = [
    "e.g.", "i.e.", "etc.", "vs.", "cf.", "al.", "approx.", "fig.", "figs.", "eq.", "eqs.", "no.",
    "nos.", "dr.", "mr.", "ms.", "st.", "jr.", "ca.", "p.", "pp.", "vol.", "ref.",
];

/// What the check found on one page.
#[derive(Clone, Debug, Default, PartialEq)]
struct Page {
    path: String,
    reference: bool,
    /// Held ([`held_paths`]), and read as one of this repository's pages, so the check holds it.
    held: bool,
    words: usize,
    sentences: usize,
    sentence_words: usize,
    long: usize,
    bold_labels: usize,
    labels: usize,
    hedges: usize,
    stacked: usize,
    minimizers: usize,
    signposts: usize,
    first_person: usize,
    we: usize,
    you: usize,
    contractions: usize,
    stock: Vec<Hit>,
    /// On a census page ([`census_page`]), where each of its lines was read: `file:line`. Empty on
    /// a page read from a file.
    origins: Vec<String>,
    /// On a census page, what the census read.
    census: Option<CensusCounts>,
}

/// What the message census read in one crate ([`crate::messages::Census`]), for the report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct CensusCounts {
    files: usize,
    literals: usize,
    errors: usize,
    forwarded: usize,
    with_placeholder: usize,
}

impl Page {
    /// Where line `line` of the page is: `path:line`, or on a census page the file and line the
    /// census read it from.
    fn place(&self, line: usize) -> String {
        match line.checked_sub(1).and_then(|k| self.origins.get(k)) {
            Some(origin) => origin.clone(),
            None => format!("{}:{line}", self.path),
        }
    }
}

/// A stock phrase found.
#[derive(Clone, Debug, PartialEq)]
struct Hit {
    line: usize,
    found: String,
    /// The entry's first form.
    entry: &'static str,
    kind: Kind,
    /// The lists that name it ([`Stock::sources`]).
    sources: &'static [u8],
}

/// What a run of text is, for what it's read for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Block {
    Prose,
    Heading,
    Cell,
}

/// A run of text a reader sees, with where its pieces came from in the source.
#[derive(Debug)]
struct Run {
    block: Block,
    text: String,
    /// `(offset in text, offset in source)` at each piece of text appended.
    marks: Vec<(usize, usize)>,
}

/// The runs of a page and its bold-label list items.
#[derive(Debug, Default)]
struct Reading {
    runs: Vec<Run>,
    bold_labels: usize,
}

impl Reading {
    fn open(&mut self, block: Block) {
        self.runs.push(Run {
            block,
            text: String::new(),
            marks: Vec::new(),
        });
    }

    /// Appends text read at `source` in the file, to the open run or a new paragraph.
    fn push(&mut self, text: &str, source: usize) {
        if self.runs.is_empty() {
            self.open(Block::Prose);
        }
        if let Some(run) = self.runs.last_mut() {
            run.marks.push((run.text.len(), source));
            run.text.push_str(text);
        }
    }
}

/// `cargo xtask voice`: with no path, prints the report for the repository's pages, as the site's
/// [`PAGE`] shows it; with paths, prints the report for those. Fails on a stock phrase, a missing path or bad usage, and with no
/// path on a held page that misses.
pub fn run(args: &[String]) -> Result<(), String> {
    let (long, args) = match args.split_first() {
        Some((first, rest)) if first == "--long" => (true, rest),
        _ => (false, args),
    };
    if long && args.first().is_some_and(|arg| arg == "--messages") {
        if args.len() > 1 {
            return Err(format!("usage:\n{USAGE}"));
        }
        let root = crate::root()?;
        let mut count = 0;
        for census in crate::messages::census(&root)? {
            for line in census_long(&census) {
                println!("{line}");
                count += 1;
            }
        }
        let noun = if count == 1 { "sentence" } else { "sentences" };
        println!("{count} {noun} over {LONG_WORDS} words in the message census");
        return Ok(());
    }
    if !long && args.first().is_some_and(|arg| arg == "--messages") {
        if args.len() > 1 {
            return Err(format!("usage:\n{USAGE}"));
        }
        let root = crate::root()?;
        let mut count = 0;
        for census in crate::messages::census(&root)? {
            println!("## {}", census.dir);
            for line in census_lines(&census) {
                println!("{line}");
                count += 1;
            }
        }
        println!("{count} lines in the message census");
        return Ok(());
    }
    // After `--`, every argument is a path, even one that starts with `-`.
    let args = match args.split_first() {
        Some((first, rest)) if first == "--" => rest,
        _ if args.iter().any(|arg| arg.starts_with('-')) => {
            return Err(format!("usage:\n{USAGE}"));
        }
        _ => args,
    };
    if long {
        if args.is_empty() {
            return Err(format!("usage:\n{USAGE}"));
        }
        let mut count = 0;
        for (shown, text, format) in given_files(args)? {
            for line in long_sentences(&shown, &text, format) {
                println!("{line}");
                count += 1;
            }
        }
        let noun = if count == 1 { "sentence" } else { "sentences" };
        println!("{count} {noun} over {LONG_WORDS} words");
        return Ok(());
    }
    let root = crate::root()?;
    if args.is_empty() {
        let held = held_paths(&root)?;
        let pages = repository_pages(&root, &held)?;
        print!("{}", report(&pages, Opening::Site));
        println!("{}", summary(&pages));
        return failures(&pages, &held);
    }
    let pages = given_pages(&root, args)?;
    print!("{}", report(&pages, Opening::Given));
    println!("{}", summary(&pages));
    stock_failure(&pages)
}

/// The report the site's build puts on [`PAGE`]: the one `cargo xtask voice` prints for this
/// repository's pages. It doesn't fail on a page that misses; [`check`], which `cargo xtask site`
/// runs before it builds, does.
pub fn site_report(root: &Path) -> Result<String, String> {
    let held = held_paths(root)?;
    Ok(report(&repository_pages(root, &held)?, Opening::Site))
}

/// The check `cargo xtask site` runs: a stock phrase on one of this repository's pages fails it,
/// and so does a held page that misses.
pub fn check(root: &Path) -> Result<(), String> {
    let held = held_paths(root)?;
    let pages = repository_pages(root, &held)?;
    println!("{}", summary(&pages));
    failures(&pages, &held)
}

/// Both failures on this repository's pages: the stock phrases and the held pages that miss.
fn failures(pages: &[Page], held: &[String]) -> Result<(), String> {
    let errors: Vec<String> = [stock_failure(pages), held_failure(pages, held)]
        .into_iter()
        .filter_map(Result::err)
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

/// The held pages, as paths from `root`: [`held_from`] on [`CONTENTS`], and every help snapshot
/// under [`HELP`]; none there is refused.
fn held_paths(root: &Path) -> Result<Vec<String>, String> {
    let contents =
        fs::read_to_string(root.join(CONTENTS)).map_err(|e| format!("{CONTENTS}: {e}"))?;
    let mut held = with_help(held_from(&contents)?, help_paths(root)?)?;
    held.extend(census_paths());
    held.extend([PYTHON_README, DOCSTRINGS].map(str::to_owned));
    held.extend(front_page_paths(root)?);
    held.sort();
    Ok(held)
}

/// Each crate's `src/lib.rs`, relative to `root`: one for each tracked `Cargo.toml` directly in a
/// directory under [`CRATES_DIR`]. A crate without a tracked `src/lib.rs` is refused, so no
/// crate's front page leaves the hold unnoticed, and so is finding none.
fn front_page_paths(root: &Path) -> Result<Vec<String>, String> {
    front_pages_from(&tracked(root, &[CRATES_DIR])?)
}

/// [`front_page_paths`] from the tracked files under [`CRATES_DIR`].
fn front_pages_from(tracked: &[String]) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    for manifest in tracked {
        let Some(name) = manifest
            .strip_prefix(CRATES_DIR)
            .and_then(|rest| rest.strip_suffix("/Cargo.toml"))
            .filter(|name| !name.contains('/'))
        else {
            continue;
        };
        let lib = format!("{CRATES_DIR}{name}/src/lib.rs");
        if !tracked.contains(&lib) {
            return Err(format!(
                "{CRATES_DIR}{name} has no tracked src/lib.rs, so the voice check can't hold the \
                 front page docs.rs shows for it"
            ));
        }
        paths.push(lib);
    }
    if paths.is_empty() {
        return Err(format!(
            "no crate under {CRATES_DIR}, so the voice check would hold no crate's front page"
        ));
    }
    paths.sort();
    Ok(paths)
}

/// The `//!` docs at the top of a crate's `lib.rs` as the Markdown rustdoc reads: each `//!`
/// line less the marker and one space, up to the first line of code. Inner attributes (`#![…]`,
/// on one line or several), blank lines and `//` comments may sit among them, as rustdoc allows,
/// and are read past. Each line that isn't a `//!` line is left blank, so a line of the page is
/// the same line of the file.
///
/// One rule keeps every word docs.rs shows in the hold: what the check can't read is refused,
/// never skipped. That's an inner attribute that sets `doc = …` anywhere in it (`#![doc = …]`,
/// `#![cfg_attr(docsrs, doc = …)]`), one whose end can't be found for sure (a raw string or a
/// character literal in it, or no closing bracket), and a block comment before the first item.
fn front_page(source: &str) -> Result<String, String> {
    let mut page = String::new();
    // An inner attribute that spans lines: the line it starts on, its text so far, and how many
    // of its brackets are still open.
    let mut attribute: Option<(usize, String, usize)> = None;
    for (index, line) in source.lines().enumerate() {
        let trimmed = line.trim_start();
        if let Some((start, mut text, open)) = attribute.take() {
            text.push('\n');
            text.push_str(trimmed);
            let open = brackets_open(trimmed, open).map_err(|why| at_line(start, &why))?;
            attribute = closed_attribute(start, text, open)?;
        } else if let Some(doc) = trimmed.strip_prefix("//!") {
            page.push_str(doc.strip_prefix(' ').unwrap_or(doc));
        } else if let Some(rest) = trimmed.strip_prefix("#!") {
            let open = brackets_open(rest, 0).map_err(|why| at_line(index, &why))?;
            attribute = closed_attribute(index, rest.to_owned(), open)?;
        } else if trimmed.starts_with("/*") {
            return Err(at_line(
                index,
                "a block comment before the crate's first item; write the crate's docs as `//!` \
                 lines and other notes as `//` ones",
            ));
        } else if !(trimmed.is_empty() || trimmed.starts_with("//")) {
            break;
        }
        page.push('\n');
    }
    if let Some((start, ..)) = attribute {
        return Err(at_line(start, "an inner attribute with no closing bracket"));
    }
    Ok(page)
}

/// An error at line `index` (from 0) of a crate's `lib.rs`, which the voice check can't read.
fn at_line(index: usize, what: &str) -> String {
    format!(
        "line {}: {what}, which the voice check can't read, so it would leave text docs.rs \
         shows out of the hold",
        index + 1
    )
}

/// The attribute that started at line `start`, its `text` read so far, still open while `open`
/// brackets are; once they're closed, `None`, or an error if it sets `doc = …` ([`sets_doc`]).
fn closed_attribute(
    start: usize,
    text: String,
    open: usize,
) -> Result<Option<(usize, String, usize)>, String> {
    if open > 0 {
        return Ok(Some((start, text, open)));
    }
    if sets_doc(&text) {
        return Err(at_line(
            start,
            "an inner attribute that sets `doc = …`; write the crate's docs as `//!` lines",
        ));
    }
    Ok(None)
}

/// Whether an attribute's text holds the word `doc` followed by `=`, wherever it sits:
/// `[doc = "…"]` and `[cfg_attr(docsrs, doc = include_str!("…"))]`, not `[doc(html_root_url =
/// "…")]` or `feature(doc_cfg)`.
fn sets_doc(text: &str) -> bool {
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices("doc").any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = &text[at + 3..];
        !before.is_some_and(is_word)
            && !after.starts_with(is_word)
            && after.trim_start().starts_with('=')
    })
}

/// How many brackets are open after `text`, starting from `open`: each `[` opens one and each `]`
/// closes one, except inside a string literal or after a `//` comment starts. A raw string or a
/// character literal, whose end this doesn't find, is an error, and so is a `//!` or a `/*` on
/// the line, which rustdoc may read as docs.
fn brackets_open(text: &str, mut open: usize) -> Result<usize, String> {
    let mut quoted = false;
    let mut escaped = false;
    let chars: Vec<char> = text.chars().collect();
    for (at, &c) in chars.iter().enumerate() {
        if quoted {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                quoted = false;
            }
            continue;
        }
        let next = |k: usize| chars.get(at + k).copied();
        let starts_word = at
            .checked_sub(1)
            .and_then(|k| chars.get(k))
            .is_none_or(|b| !(b.is_alphanumeric() || *b == '_'));
        // `r"…"`, `r#"…"#`, `b"…"`, `br"…"`: a string whose end this doesn't look for.
        let raw = matches!(
            (c, next(1), next(2)),
            ('r', Some('"' | '#'), _) | ('b', Some('"'), _) | ('b', Some('r'), Some('"' | '#'))
        );
        match c {
            _ if starts_word && raw => {
                return Err("a raw or byte string in an inner attribute".to_owned());
            }
            '\'' => return Err("a character literal in an inner attribute".to_owned()),
            '"' => quoted = true,
            '[' => open += 1,
            ']' => open = open.saturating_sub(1),
            '/' if next(1) == Some('/') && next(2) == Some('!') || next(1) == Some('*') => {
                return Err("a doc or block comment on an inner attribute's line".to_owned());
            }
            '/' if next(1) == Some('/') => break,
            _ => {}
        }
    }
    Ok(open)
}

/// Whether `path`, from the workspace root, is a crate's `src/lib.rs`, read as its front page.
fn is_front_page(path: &str) -> bool {
    path.strip_prefix(CRATES_DIR)
        .and_then(|rest| rest.strip_suffix("/src/lib.rs"))
        .is_some_and(|name| !name.is_empty() && !name.contains('/'))
}

/// A file's text as the check reads it: a crate's `lib.rs` (or any `.rs` file given) as its front
/// page ([`front_page`]), anything else as it is.
fn as_read(path: &Path, text: String) -> Result<String, String> {
    if extension(path).as_deref() == Some("rs") {
        front_page(&text).map_err(|e| format!("{}: {e}", path.display()))
    } else {
        Ok(text)
    }
}

/// The census pages' paths, each crate's `src/` directory ([`crate::messages::CRATES`]).
fn census_paths() -> Vec<String> {
    crate::messages::CRATES
        .iter()
        .map(|name| format!("crates/{name}/src/"))
        .collect()
}

/// The held pages `held` and the help snapshots `help`, sorted. No snapshot is refused, so the
/// help's hold can't vanish unnoticed.
fn with_help(mut held: Vec<String>, help: Vec<String>) -> Result<Vec<String>, String> {
    if help.is_empty() {
        return Err(format!(
            "no help snapshot under {HELP}, so the voice check would hold none"
        ));
    }
    held.extend(help);
    held.sort();
    Ok(held)
}

/// The tracked help snapshots under [`HELP`], relative to `root`.
fn help_paths(root: &Path) -> Result<Vec<String>, String> {
    Ok(tracked(root, &[HELP])?
        .into_iter()
        .filter(|path| path.ends_with(".help"))
        .collect())
}

/// The held pages, given the table of contents: each page it links, as a path from the
/// workspace root, less [`LISTED_LEFT_OUT`], and [`HELD_BESIDE`], sorted. A draft entry, which
/// links nothing, has no page. A link that isn't a Markdown page under `docs/` is refused, and so
/// are a link to any other page [`LEFT_OUT`] covers and a table of contents that links no page,
/// so the hold can't shrink unnoticed.
fn held_from(contents: &str) -> Result<Vec<String>, String> {
    let mut held: Vec<String> = HELD_BESIDE.iter().map(|path| (*path).to_owned()).collect();
    let mut listed = 0;
    for event in Parser::new(contents) {
        let Event::Start(Tag::Link { dest_url, .. }) = event else {
            continue;
        };
        if dest_url.is_empty() {
            continue;
        }
        let page = dest_url.split('#').next().unwrap_or_default();
        let page = page.strip_prefix("./").unwrap_or(page);
        let outside = page.starts_with('/')
            || page.contains(':')
            || page.split('/').any(|part| part == ".." || part.is_empty());
        if outside || !page.ends_with(".md") {
            return Err(format!(
                "{CONTENTS} links `{dest_url}`, which isn't a page under docs/ the voice check \
                 can hold"
            ));
        }
        listed += 1;
        let path = format!("docs/{page}");
        if let Some((_, reason)) = LEFT_OUT.iter().find(|(left, _)| leaves(left, &path)) {
            if path != LISTED_LEFT_OUT {
                return Err(format!(
                    "{CONTENTS} links `{dest_url}`, a page the voice check leaves out ({reason}); \
                     a site page is held, so it can't sit there"
                ));
            }
        } else if !held.contains(&path) {
            held.push(path);
        }
    }
    if listed == 0 {
        return Err(format!(
            "{CONTENTS} links no page, so the voice check would hold none"
        ));
    }
    held.sort();
    Ok(held)
}

/// One way a held page misses: what the failure says of it, the short form its last line gives,
/// and whether `cargo xtask voice --long` lists the sentences to rewrite.
struct Miss {
    /// The miss in full: the count, the page's length and the limit or target, and how many
    /// more the page holds than it allows.
    said: String,
    /// The miss in a few words and how far over, for the failure's last line, which is what a
    /// look at only the end of the output keeps.
    short: String,
    /// Whether the miss is in the sentences' length, so `--long` lists what to rewrite.
    long: bool,
}

/// What keeps a page from passing: each rate over its limit, and each sentence target missed,
/// each with how many more the page holds than it allows at its length. The comparisons are
/// exact, on the counts, where the report rounds up.
fn page_misses(page: &Page) -> Vec<Miss> {
    let mut found = Vec::new();
    for pattern in Pattern::ALL {
        if let Some(count) = pattern.count(page).filter(|_| pattern.over(page)) {
            let excess = pattern.excess(page);
            let name = pattern.name();
            let mut lower = name.to_owned();
            lower[..1].make_ascii_lowercase();
            found.push(Miss {
                said: format!(
                    "{name}: {count} in {} words, over the limit of {:.2} per 100 words, {excess} \
                     more than it allows",
                    page.words,
                    pattern.limit()
                ),
                short: format!("{lower}, {excess} over"),
                long: pattern == Pattern::LongSentences,
            });
        }
    }
    if page.sentence_words > MEAN_TARGET * page.sentences {
        let excess = page.sentence_words - MEAN_TARGET * page.sentences;
        let unit = if excess == 1 { "word" } else { "words" };
        found.push(Miss {
            said: format!(
                "{} words in {} sentences, over the target of {MEAN_TARGET} words a sentence, \
                 {excess} {unit} more than it allows",
                page.sentence_words, page.sentences
            ),
            short: format!("words a sentence, {excess} {unit} over"),
            long: true,
        });
    }
    if page.long > 0 && page.long * LONG_SHARE_TARGET >= page.sentences {
        // Under the target is `long × target < sentences`, so at most `(sentences − 1) / target`.
        let excess = page.long - page.sentences.saturating_sub(1) / LONG_SHARE_TARGET;
        found.push(Miss {
            said: format!(
                "{} of {} sentences over 25 words, not under the target of 1 in \
                 {LONG_SHARE_TARGET}, {excess} more than it allows",
                page.long, page.sentences
            ),
            short: format!("share of sentences over 25 words, {excess} over"),
            long: true,
        });
    }
    found
}

/// [`page_misses`] as the failure says each.
#[cfg(test)]
fn misses(page: &Page) -> Vec<String> {
    page_misses(page)
        .into_iter()
        .map(|miss| miss.said)
        .collect()
}

/// An error naming each way a held page misses, and each held page that isn't read, or `Ok`.
/// Its last line names each page that misses with how far over, and the command that lists the
/// long sentences to rewrite, so a look at only the end of the output knows what to fix.
fn held_failure(pages: &[Page], held: &[String]) -> Result<(), String> {
    let mut message = String::new();
    let mut failing = 0;
    let mut over = Vec::new();
    let mut listed = Vec::new();
    let mut census = false;
    for path in held {
        let Some(page) = pages.iter().find(|page| &page.path == path) else {
            failing += 1;
            let _ = writeln!(
                message,
                "{path} is held, but it isn't one of the pages read"
            );
            continue;
        };
        let found = page_misses(page);
        if found.is_empty() {
            continue;
        }
        failing += 1;
        let shorts: Vec<&str> = found.iter().map(|miss| miss.short.as_str()).collect();
        over.push(format!("{path} ({})", shorts.join("; ")));
        if found.iter().any(|miss| miss.long) {
            // A census is a crate's messages, named by its `src/` folder, not a file to read.
            if path.ends_with('/') {
                census = true;
            } else {
                listed.push(path.as_str());
            }
        }
        for miss in found {
            let _ = writeln!(message, "{path}: {}", miss.said);
        }
    }
    if failing == 0 {
        return Ok(());
    }
    let _ = write!(
        message,
        "held pages that miss the voice section's limits or its sentence targets: {failing} of {} \
         (docs/writing.md#voice; ADR-285); rewrite the sentences, don't drop the page",
        held.len()
    );
    // The commands before the pages, so a cut of the line's end (the gate repeats 600
    // characters) keeps them.
    if !listed.is_empty() {
        let _ = write!(
            message,
            ". `cargo xtask voice --long -- {}` lists the sentences over 25 words",
            listed.join(" ")
        );
    }
    if census {
        let _ = write!(
            message,
            ". `cargo xtask voice --long --messages` lists a crate's messages over 25 words"
        );
    }
    if !over.is_empty() {
        let _ = write!(
            message,
            ". Over, at each page's length: {}",
            over.join(", ")
        );
    }
    Err(message)
}

/// The line printed after a run.
fn summary(pages: &[Page]) -> String {
    let words: usize = pages.iter().map(|page| page.words).sum();
    let stock: usize = pages.iter().map(|page| page.stock.len()).sum();
    let within = pages
        .iter()
        .filter(|page| !Pattern::ALL.iter().any(|pattern| pattern.over(page)))
        .count();
    format!(
        "voice: {} pages, {words} words, {stock} stock phrases; {within} pages within every limit \
         of the writing guide's voice section, {} held; the stock-phrase list holds {} entries in \
         {} groups",
        pages.len(),
        pages.iter().filter(|page| page.held).count(),
        STOCK.len(),
        groups()
    )
}

/// How many groups ([`Kind`]) the stock-phrase list's entries fall in.
fn groups() -> usize {
    let mut kinds: Vec<Kind> = Vec::new();
    for entry in STOCK {
        if !kinds.contains(&entry.kind) {
            kinds.push(entry.kind);
        }
    }
    kinds.len()
}

/// An error naming each stock phrase found, or `Ok` when there is none.
fn stock_failure(pages: &[Page]) -> Result<(), String> {
    let mut message = String::new();
    let mut count = 0;
    for page in pages {
        for hit in &page.stock {
            count += 1;
            let sources: Vec<String> = hit.sources.iter().map(u8::to_string).collect();
            let _ = writeln!(
                message,
                "{}: \"{}\" is on the stock-phrase list (`{}`, named by sources {} of \
                 docs/research/plain-voice-docs.md): {}",
                page.place(hit.line),
                hit.found,
                hit.entry,
                sources.join(", "),
                hit.kind.says()
            );
        }
    }
    if count == 0 {
        return Ok(());
    }
    let _ = write!(
        message,
        "{count} stock phrases; docs/writing.md's voice section says what to write instead"
    );
    Err(message)
}

/// This repository's pages: the tracked Markdown under [`SCOPE`], less [`LEFT_OUT`], each marked
/// held when it's on `held`.
fn repository_pages(root: &Path, held: &[String]) -> Result<Vec<Page>, String> {
    let mut pages = Vec::new();
    for path in repository_paths(root)? {
        let text = fs::read_to_string(root.join(&path)).map_err(|e| format!("{path}: {e}"))?;
        let mut page = if Format::of(Path::new(&path)) == Format::Help {
            page_from(&path, &text, read_help(&text), is_reference(&path))
        } else {
            read_page(&path, &text, is_reference(&path), is_model_page(&path))
        };
        page.held = held.contains(&path);
        pages.push(page);
    }
    for census in crate::messages::census(root)? {
        let mut page = census_page(&census);
        page.held = held.contains(&page.path);
        pages.push(page);
    }
    for path in front_page_paths(root)? {
        let text = fs::read_to_string(root.join(&path)).map_err(|e| format!("{path}: {e}"))?;
        let mut page = front_page_from(&path, &text)?;
        page.held = held.contains(&path);
        pages.push(page);
    }
    Ok(pages)
}

/// A crate's front page, read from its `lib.rs` at `path`, a reference page ([`front_page`]).
/// One with no word of `//!` docs is refused: docs.rs would show the crate with no front page.
fn front_page_from(path: &str, text: &str) -> Result<Page, String> {
    let source = front_page(text).map_err(|e| format!("{path}: {e}"))?;
    if !source.chars().any(char::is_alphabetic) {
        return Err(format!(
            "{path} opens with no `//!` docs, so docs.rs shows its crate with no front page"
        ));
    }
    Ok(read_page(path, &source, true, false))
}

/// A crate's message census as text a reader sees, one run a line of a literal: the text, the
/// reading, and the `file:line` each line came from.
fn census_reading(census: &crate::messages::Census) -> (String, Reading, Vec<String>) {
    let mut source = String::new();
    let mut reading = Reading::default();
    let mut origins = Vec::new();
    for message in &census.messages {
        for line in &message.lines {
            reading.open(Block::Prose);
            reading.push(&addresses_as_code(line), source.len());
            source.push_str(line);
            source.push('\n');
            origins.push(format!("{}:{}", message.file, message.line));
        }
    }
    (source, reading, origins)
}

/// A crate's message census read as a reference page (ADR-292 §5): first person counts against a
/// limit of zero, as on a command's help.
fn census_page(census: &crate::messages::Census) -> Page {
    let (source, reading, origins) = census_reading(census);
    let mut page = page_from(&census.dir, &source, reading, true);
    page.origins = origins;
    page.census = Some(CensusCounts {
        files: census.files,
        literals: census.messages.len(),
        errors: census.errors(),
        forwarded: census.forwarded,
        with_placeholder: census.with_placeholder,
    });
    page
}

/// Each line of a crate's message census, as `file:line: text`, code shown as `…`.
fn census_lines(census: &crate::messages::Census) -> Vec<String> {
    census
        .messages
        .iter()
        .flat_map(|message| {
            message.lines.iter().map(|line| {
                let shown: Vec<String> = line
                    .split_whitespace()
                    .map(|token| token.replace(CODE, "`…`"))
                    .collect();
                format!("{}:{}: {}", message.file, message.line, shown.join(" "))
            })
        })
        .collect()
}

/// Each sentence over 25 words in a crate's message census, as `file:line: N words: sentence`.
fn census_long(census: &crate::messages::Census) -> Vec<String> {
    let (_, reading, origins) = census_reading(census);
    let mut found = Vec::new();
    for (run, origin) in reading.runs.iter().zip(&origins) {
        for sentence in sentences(&run.text) {
            let length = word_count(sentence);
            if length > LONG_WORDS {
                let shown: Vec<String> = sentence
                    .split_whitespace()
                    .map(|token| token.replace(CODE, "`…`"))
                    .collect();
                found.push(format!("{origin}: {length} words: {}", shown.join(" ")));
            }
        }
    }
    found
}

/// The tracked files under [`SCOPE`] the check reads, relative to `root`, sorted.
fn repository_paths(root: &Path) -> Result<Vec<String>, String> {
    let mut paths: Vec<String> = tracked(root, &SCOPE)?
        .into_iter()
        .filter(|path| path.ends_with(".md") || (leaves(HELP, path) && path.ends_with(".help")))
        .filter(|path| !LEFT_OUT.iter().any(|(left, _)| leaves(left, path)))
        .collect();
    paths.sort();
    Ok(paths)
}

/// The tracked files under `paths`, relative to `root`.
pub fn tracked(root: &Path, paths: &[&str]) -> Result<Vec<String>, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--"])
        .args(paths)
        .output()
        .map_err(|e| format!("running `git ls-files`: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "`git ls-files` failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let listing = String::from_utf8(output.stdout).map_err(|e| format!("git ls-files: {e}"))?;
    Ok(listing
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect())
}

/// Whether `entry` (a directory ending in `/`, or a file) covers `path`.
fn leaves(entry: &str, path: &str) -> bool {
    if entry.ends_with('/') {
        path.starts_with(entry)
    } else {
        path == entry
    }
}

/// Whether a page is a reference page, where first person counts against its limit of 0.
fn is_reference(path: &str) -> bool {
    REFERENCE.iter().any(|entry| leaves(entry, path)) || is_front_page(path)
}

/// Whether a page, by its path from the repository's root, is a model page: a file directly under
/// `docs/physics/`, which opens with *In short* (`site.rs`). The four labels of that box aren't
/// counted as bold-label items ([`read_page`], ADR-285 §5).
fn is_model_page(path: &str) -> bool {
    path.strip_prefix(&format!("{}/{}/", site::SOURCE, site::MODELS))
        .is_some_and(|name| name.ends_with(".md") && !name.contains('/'))
}

/// The pages at `args`: each file, and each page under each directory, read whether tracked or
/// not. A path inside this repository is classed as its pages are; any other is not a reference
/// page.
fn given_pages(root: &Path, args: &[String]) -> Result<Vec<Page>, String> {
    let files = given_paths(args)?;
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut pages = Vec::new();
    for file in files {
        let bytes = fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let text = as_read(&file, String::from_utf8_lossy(&bytes).into_owned())?;
        let shown = file.display().to_string();
        let inside = fs::canonicalize(&file).ok().and_then(|full| {
            full.strip_prefix(&root)
                .ok()
                .map(|p| p.to_string_lossy().replace('\\', "/"))
        });
        let reference = inside.as_deref().is_some_and(is_reference)
            || extension(&file).as_deref() == Some("rs");
        let model = inside.as_deref().is_some_and(is_model_page);
        let mut page = match Format::of(&file) {
            Format::Markdown => read_page(&shown, &text, reference, model),
            format => page_from(&shown, &text, format.read(&text), reference),
        };
        page.path = shown;
        pages.push(page);
    }
    Ok(pages)
}

/// Each file at `args`, and each page under each directory.
fn given_paths(args: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for arg in args {
        let path = PathBuf::from(arg);
        if path.is_dir() {
            walk(&path, &mut files)?;
        } else if path.is_file() {
            files.push(path);
        } else {
            return Err(format!("{arg}: no such file or directory"));
        }
    }
    Ok(files)
}

/// Each page at `args` as `(path shown, text, how it's read)`.
fn given_files(args: &[String]) -> Result<Vec<(String, String, Format)>, String> {
    let mut found = Vec::new();
    for file in given_paths(args)? {
        let bytes = fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        found.push((
            file.display().to_string(),
            as_read(&file, String::from_utf8_lossy(&bytes).into_owned())?,
            Format::of(&file),
        ));
    }
    Ok(found)
}

/// Each sentence over 25 words in `source`, as `path:line: N words: sentence`, read as the
/// report reads it: prose only, with code and math shown as `…`.
fn long_sentences(path: &str, source: &str, format: Format) -> Vec<String> {
    let reading = format.read(source);
    let line_starts = line_starts(source);
    let mut found = Vec::new();
    for run in reading.runs.iter().filter(|run| run.block == Block::Prose) {
        for sentence in sentences(&run.text) {
            let length = word_count(sentence);
            if length <= LONG_WORDS {
                continue;
            }
            // `sentences` returns slices of `run.text`, so the pointers' difference is the
            // sentence's offset in it.
            let at = sentence.as_ptr() as usize - run.text.as_ptr() as usize;
            let shown: Vec<String> = sentence
                .split_whitespace()
                .map(|token| token.replace(CODE, "`…`"))
                .collect();
            found.push(format!(
                "{path}:{}: {length} words: {}",
                source_line(run, at, &line_starts),
                shown.join(" ")
            ));
        }
    }
    found
}

/// Where each line of `source` starts.
fn line_starts(source: &str) -> Vec<usize> {
    std::iter::once(0)
        .chain(source.match_indices('\n').map(|(i, _)| i + 1))
        .collect()
}

/// The source line, from 1, of offset `at` in `run`'s text.
fn source_line(run: &Run, at: usize, line_starts: &[usize]) -> usize {
    // The marks are in text order, so the last one at or before `at` is a binary search.
    let source_at = run
        .marks
        .partition_point(|&(offset, _)| offset <= at)
        .checked_sub(1)
        .map_or(0, |k| run.marks[k].1 + (at - run.marks[k].0));
    line_starts.partition_point(|&start| start <= source_at)
}

/// A path's extension in lower case.
fn extension(path: &Path) -> Option<String> {
    path.extension()
        .map(|ext| ext.to_string_lossy().to_ascii_lowercase())
}

/// The pages under `dir`, sorted, skipping hidden directories and [`SKIPPED_DIRS`].
fn walk(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for path in entries {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        // A linked folder isn't followed, so a link back up can't loop.
        let linked = fs::symlink_metadata(&path).is_ok_and(|meta| meta.file_type().is_symlink());
        if path.is_dir() {
            if !linked && !name.starts_with('.') && !SKIPPED_DIRS.contains(&name.as_str()) {
                walk(&path, files)?;
            }
        } else if extension(&path).is_some_and(|ext| EXTENSIONS.contains(&ext.as_str())) {
            files.push(path);
        }
    }
    Ok(())
}

/// A Markdown (or plain text) page, read; `model` if it's a model page ([`is_model_page`]).
///
/// A model page's *In short* box is the one list the guide asks every model page to open with,
/// and a reader scans it; on a short page its four labels alone would pass the bold-label limit.
/// So on a model page whose box has the form `site.rs` holds it to ([`site::in_short`]), the
/// count leaves out four: that form is four top-level items, each opening with one of
/// [`site::IN_SHORT_ITEMS`] in bold, which [`read_markdown`] counted (ADR-285 §5). A box the
/// site refuses, or the same box on any other page, keeps its labels in the count.
fn read_page(path: &str, text: &str, reference: bool, model: bool) -> Page {
    let mut reading = read_markdown(text);
    if model && site::in_short(text).is_none() {
        reading.bold_labels = reading
            .bold_labels
            .saturating_sub(site::IN_SHORT_ITEMS.len());
    }
    page_from(path, text, reading, reference)
}

/// The text a reader sees on a Markdown page, as runs.
fn read_markdown(source: &str) -> Reading {
    let mut reading = Reading::default();
    let mut code_block = 0usize;
    let mut image = 0usize;
    let mut item_opening = false;
    let mut autolink = 0usize;
    for (event, range) in Parser::new_ext(source, crate::markdown::options()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(_)) => code_block += 1,
            Event::End(TagEnd::CodeBlock) => code_block = code_block.saturating_sub(1),
            Event::Start(Tag::Image { .. }) => image += 1,
            Event::End(TagEnd::Image) => image = image.saturating_sub(1),
            _ if code_block > 0 || image > 0 => {}
            // An HTML block's text shows on the page, so the HTML reader reads it, its marks moved
            // to the block's place in the file.
            Event::Start(Tag::HtmlBlock) => {
                let block = read_html(&source[range.clone()]);
                reading.bold_labels += block.bold_labels;
                for mut run in block.runs {
                    for mark in &mut run.marks {
                        mark.1 += range.start;
                    }
                    reading.runs.push(run);
                }
                reading.open(Block::Prose);
            }
            // An autolink's or email link's text is its address, which no writer can reword.
            Event::Start(Tag::Link {
                link_type: LinkType::Autolink | LinkType::Email,
                ..
            }) => autolink += 1,
            Event::End(TagEnd::Link) if autolink > 0 => autolink -= 1,
            Event::Text(text) if autolink > 0 => {
                item_opening = false;
                reading.push(&as_code(&text), range.start);
            }
            Event::Start(Tag::Heading { .. }) => reading.open(Block::Heading),
            Event::Start(Tag::TableCell) => reading.open(Block::Cell),
            Event::Start(Tag::Paragraph) => reading.open(Block::Prose),
            Event::Start(Tag::Item) => {
                reading.open(Block::Prose);
                item_opening = true;
            }
            Event::Start(Tag::Strong) => {
                if item_opening {
                    reading.bold_labels += 1;
                }
                item_opening = false;
            }
            Event::Text(text) => {
                if !text.trim().is_empty() {
                    item_opening = false;
                }
                reading.push(&addresses_as_code(&text), range.start);
            }
            Event::Code(_) | Event::InlineMath(_) | Event::DisplayMath(_) => {
                item_opening = false;
                reading.push(&format!(" {CODE} "), range.start);
            }
            Event::SoftBreak | Event::HardBreak => reading.push(" ", range.start),
            Event::End(
                TagEnd::Heading(_) | TagEnd::TableCell | TagEnd::Paragraph | TagEnd::Item,
            ) => reading.open(Block::Prose),
            _ => {}
        }
    }
    reading
}

/// `text` read as one code word, padded with spaces to its length so later marks still line up.
fn as_code(text: &str) -> String {
    let mut out = String::from(CODE);
    let pad = text.len().saturating_sub(CODE.len_utf8());
    out.extend(std::iter::repeat_n(' ', pad));
    out
}

/// `text` with each web address in it ("https://...", "www....") read as one code word, its
/// length kept: an address isn't prose, and no writer can reword it.
fn addresses_as_code(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let token_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let token = &rest[..token_end];
        if token.contains("://") || token.starts_with("www.") {
            out.push_str(&as_code(token));
        } else {
            out.push_str(token);
        }
        rest = &rest[token_end..];
        let space_end = rest
            .find(|c: char| !c.is_whitespace())
            .unwrap_or(rest.len());
        out.push_str(&rest[..space_end]);
        rest = &rest[space_end..];
    }
    out
}

/// Elements whose content a reader doesn't read as prose. `code` stands in as one word.
const HTML_SKIPPED: [&str; 10] = [
    "script", "style", "code", "pre", "svg", "head", "noscript", "template", "math", "kbd",
];

/// Elements that start or end a run of text.
const HTML_BLOCKS: [&str; 30] = [
    "p",
    "div",
    "li",
    "ul",
    "ol",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "td",
    "th",
    "tr",
    "table",
    "section",
    "article",
    "header",
    "footer",
    "nav",
    "main",
    "aside",
    "blockquote",
    "dt",
    "dd",
    "figcaption",
    "caption",
    "summary",
    "details",
    "button",
];

/// Where a description sits in clap's help: an option's or argument's name is indented less, and
/// what it says about it more.
const HELP_DESCRIPTION_INDENT: usize = 8;

/// How far clap indents a command's name in a list of commands.
const HELP_NAME_INDENT: usize = 2;

/// The notes clap adds in brackets after an option's description, which are its values, not prose.
const HELP_NOTES: [&str; 4] = ["default: ", "possible values: ", "aliases: ", "env: "];

/// The prose of a command's `--help`, as clap lays it out, as runs (M0.14d1). Clap doesn't wrap
/// a piped help, so each line is its own run: the command's description, each paragraph about an
/// option or an argument, each command's summary in a list of commands, and each example's
/// caption. Left out, as code: the `Usage:` line, the section titles (`Options:`), the names of
/// options, arguments and commands, clap's bracketed notes (`[default: auto]`), the example
/// commands (`hpr ...`) and the guide's address. Text in backticks is code, as on a page.
fn read_help(source: &str) -> Reading {
    let mut reading = Reading::default();
    let mut section = "";
    let mut start = 0;
    for line in source.split_inclusive('\n') {
        let at = start;
        start += line.len();
        let body = line.trim_end();
        let text = body.trim_start();
        let indent = body.len() - text.len();
        if text.is_empty() {
            continue;
        }
        let prose = if indent == 0 {
            if let Some(title) = text.strip_suffix(':').filter(|title| !title.contains(' ')) {
                section = title;
                continue;
            }
            if text.starts_with("Usage: ") || text.starts_with("Guide: ") {
                continue;
            }
            text
        } else {
            match section {
                // `  name  summary`: the name is code. A name too long for the column has its
                // summary on the next line, indented deeper.
                "Commands" => match text.split_once("  ") {
                    Some((_, summary)) => summary.trim_start(),
                    None if indent > HELP_NAME_INDENT => text,
                    None => continue,
                },
                "Options" | "Arguments" if indent < HELP_DESCRIPTION_INDENT => {
                    // `-o, --output <FILE>`, and in a short help its description after it.
                    match text.split_once("  ") {
                        Some((_, description)) => description.trim_start(),
                        None => continue,
                    }
                }
                "Examples" if text.starts_with("hpr ") => continue,
                _ => text,
            }
        };
        let prose = without_help_notes(prose);
        if prose.is_empty() {
            continue;
        }
        // `prose` is a slice of `source` (every step above trims or splits it, never copies), so
        // the pointers' difference is its offset; were it ever a copy, the offset would point
        // elsewhere, so this holds the invariant in every build.
        let offset = prose.as_ptr() as usize - source.as_ptr() as usize;
        assert!(
            offset >= at && offset < start,
            "help prose outside its line"
        );
        reading.open(Block::Prose);
        let mut rest = prose;
        let mut from = offset;
        // Backticked spans are code, one word each.
        while let Some(open) = rest.find('`') {
            let Some(len) = rest[open + 1..].find('`') else {
                break;
            };
            reading.push(&addresses_as_code(&rest[..open]), from);
            reading.push(&format!(" {CODE} "), from + open);
            let close = open + 1 + len + 1;
            from += close;
            rest = &rest[close..];
        }
        reading.push(&addresses_as_code(rest), from);
    }
    reading
}

/// `text` less clap's bracketed notes at its end ([`HELP_NOTES`]), trimmed.
fn without_help_notes(text: &str) -> &str {
    let mut text = text.trim_end();
    while text.ends_with(']') {
        let Some(open) = text.rfind('[') else {
            break;
        };
        if !HELP_NOTES
            .iter()
            .any(|note| text[open + 1..].starts_with(note))
        {
            break;
        }
        text = text[..open].trim_end();
    }
    text
}

/// The text a reader sees on an HTML page, as runs.
fn read_html(source: &str) -> Reading {
    let mut reading = Reading::default();
    let lower = source.to_ascii_lowercase();
    let mut item_opening = false;
    let mut at = 0;
    let mut text_from = 0;
    while let Some(found) = source[at..].find('<') {
        let start = at + found;
        // A `<` that opens no tag, comment or declaration ("if a < b") is text.
        if !source[start + 1..]
            .starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'))
        {
            at = start + 1;
            continue;
        }
        let text = &source[text_from..start];
        if !text.is_empty() {
            if !decode_entities(text).trim().is_empty() {
                item_opening = false;
            }
            push_decoded(&mut reading, text, text_from);
        }
        if lower[start..].starts_with("<!--") {
            at = lower[start..]
                .find("-->")
                .map_or(source.len(), |end| start + end + 3);
            text_from = at;
            continue;
        }
        let end = tag_end(source, start);
        // A tag the file cuts off has no `>` to drop, and its last character may be several bytes.
        let inner_end = if source[..end].ends_with('>') {
            end - 1
        } else {
            end
        };
        let tag = &lower[start + 1..inner_end.max(start + 1)];
        let closing = tag.starts_with('/');
        let name: String = tag
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        at = end;
        text_from = end;
        if name.is_empty() {
            continue;
        }
        if !closing && HTML_SKIPPED.contains(&name.as_str()) && !tag.ends_with('/') {
            let close = format!("</{name}");
            let stop = lower[at..].find(&close).map_or(source.len(), |i| at + i);
            if name == "code" {
                item_opening = false;
                reading.push(&format!(" {CODE} "), start);
            }
            at = if stop < source.len() {
                tag_end(source, stop)
            } else {
                stop
            };
            text_from = at;
            continue;
        }
        if HTML_BLOCKS.contains(&name.as_str()) {
            let block = match name.as_str() {
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" if !closing => Block::Heading,
                "td" | "th" if !closing => Block::Cell,
                _ => Block::Prose,
            };
            reading.open(block);
            item_opening = name == "li" && !closing;
        } else if name == "br" {
            reading.push(" ", start);
        } else if (name == "strong" || name == "b") && !closing {
            if item_opening {
                reading.bold_labels += 1;
            }
            item_opening = false;
        }
    }
    let rest = &source[text_from.min(source.len())..];
    push_decoded(&mut reading, rest, text_from);
    reading
}

/// Pushes HTML text read at `source` in the file with its entities decoded. Each entity and each
/// stretch between entities gets its own mark, so a hit's line stays exact after an entity that
/// decodes shorter than it's written.
fn push_decoded(reading: &mut Reading, text: &str, source: usize) {
    // The text is cut only before a `&` and after an entity's `;`, both one byte, so every cut
    // falls between characters.
    let mut piece = 0;
    for end in text.match_indices('&').map(|(i, _)| i).chain([text.len()]) {
        let part = &text[piece..end];
        // A piece holds at most one entity, at its start, since it ends at the next `&`.
        let written = decode_entity(part).map_or(0, |(c, written)| {
            reading.push(c.encode_utf8(&mut [0; 4]), source + piece);
            written
        });
        if written < part.len() {
            reading.push(&part[written..], source + piece + written);
        }
        piece = end;
    }
}

/// The offset just past the `>` that closes the tag starting at `start`, skipping quoted values.
fn tag_end(source: &str, start: usize) -> usize {
    let mut quote = None;
    for (i, c) in source[start..].char_indices() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return start + i + 1,
            _ => {}
        }
    }
    source.len()
}

/// HTML text with its character references replaced: the named ones prose uses, and numbers.
fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match decode_entity(rest) {
            Some((c, written)) => {
                out.push(c);
                rest = &rest[written..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The character a reference at the start of `text` ("&amp;", "&#8230;") stands for, and how many
/// bytes it's written in; `None` if `text` doesn't open with one this reader knows.
fn decode_entity(text: &str) -> Option<(char, usize)> {
    let rest = text.strip_prefix('&')?;
    let end = rest
        .char_indices()
        .take(11)
        .find(|&(_, c)| c == ';')
        .map(|(i, _)| i)?;
    let name = &rest[..end];
    let decoded = match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" | "#39" => Some('\''),
        "nbsp" => Some(' '),
        "rsquo" => Some('\u{2019}'),
        "lsquo" => Some('\u{2018}'),
        "ldquo" => Some('\u{201C}'),
        "rdquo" => Some('\u{201D}'),
        "mdash" => Some('\u{2014}'),
        "ndash" => Some('\u{2013}'),
        "hellip" => Some('\u{2026}'),
        "middot" => Some('\u{B7}'),
        _ => name
            .strip_prefix("#x")
            .or_else(|| name.strip_prefix("#X"))
            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
            .or_else(|| name.strip_prefix('#').and_then(|dec| dec.parse().ok()))
            .and_then(char::from_u32),
    };
    decoded.map(|c| (c, end + 2))
}

/// One word of a run: where it starts, as written, in lower case, and the stretch of text with no
/// punctuation it sits in (a phrase never spans two).
#[derive(Debug)]
struct Word<'a> {
    at: usize,
    raw: &'a str,
    lower: String,
    stretch: usize,
}

/// The words of `text`: letters and digits, with apostrophes and hyphens inside a word kept. A
/// curly apostrophe reads as a straight one.
fn words(text: &str) -> Vec<Word<'_>> {
    let mut found = Vec::new();
    let mut stretch = 0;
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        let inside = c.is_alphanumeric() || matches!(c, '\'' | '\u{2019}' | '-');
        match (inside, start) {
            (true, None) => start = Some(i),
            (false, Some(from)) => {
                push_word(text, from, i, stretch, &mut found);
                start = None;
            }
            _ => {}
        }
        if !inside && !c.is_whitespace() {
            stretch += 1;
        }
    }
    if let Some(from) = start {
        push_word(text, from, text.len(), stretch, &mut found);
    }
    found
}

/// Adds `text[from..to]` to `found` as a word, trimmed of hyphens and apostrophes at its ends, if
/// a letter or digit is left.
fn push_word<'a>(text: &'a str, from: usize, to: usize, stretch: usize, found: &mut Vec<Word<'a>>) {
    let piece = &text[from..to];
    let raw = piece.trim_matches(|c| matches!(c, '-' | '\'' | '\u{2019}'));
    if raw.chars().any(char::is_alphanumeric) {
        let at = from + piece.find(raw).unwrap_or(0);
        found.push(Word {
            at,
            raw,
            lower: raw.to_lowercase().replace('\u{2019}', "'"),
            stretch,
        });
    }
}

/// How many words `text` holds for its length: tokens between spaces with a letter, a digit or
/// code in them.
fn word_count(text: &str) -> usize {
    text.split_whitespace()
        .filter(|token| token.chars().any(|c| c.is_alphanumeric() || c == CODE))
        .count()
}

/// The sentences of a paragraph or list item. A sentence ends at `.`, `!` or `?` before a space
/// (closing quotes and brackets allowed between) and a word that doesn't start in lower case;
/// not after an abbreviation ([`ABBREVIATIONS`]), an initial ("A."), or a word with a period
/// before a letter inside it ("U.S."). A decimal or a version can end one ("Mach 0.9."), and so
/// can an ellipsis ("rises... Then").
fn sentences(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut from = 0;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for (k, &(i, c)) in chars.iter().enumerate() {
        if !matches!(c, '.' | '!' | '?') {
            continue;
        }
        let mut next = k + 1;
        while chars
            .get(next)
            .is_some_and(|&(_, c)| matches!(c, ')' | ']' | '"' | '\u{201D}' | '\u{2019}' | '\''))
        {
            next += 1;
        }
        let end = chars.get(next).map_or(text.len(), |&(j, _)| j);
        if chars.get(next).is_some_and(|&(_, c)| !c.is_whitespace()) {
            continue;
        }
        let following = chars[next..].iter().find(|(_, c)| !c.is_whitespace());
        if following.is_some_and(|&(_, c)| c.is_lowercase()) {
            continue;
        }
        if c == '.' {
            let word_start = text[..i]
                .char_indices()
                .rev()
                .find(|&(_, c)| c.is_whitespace())
                .map_or(0, |(s, c)| s + c.len_utf8());
            let word = text[word_start..=i].trim_start_matches(['(', '"', '\u{201C}']);
            let lower = word.to_lowercase();
            let initial = word.len() == 2 && word.starts_with(|c: char| c.is_uppercase());
            // A stop inside the word before a letter makes it an abbreviation ("e.g.", "U.S.");
            // one before a digit is a decimal or a version ("Mach 0.9.", "release 0.1."), which
            // can end a sentence.
            let dotted = word[..word.len() - 1]
                .split('.')
                .skip(1)
                .any(|rest| rest.starts_with(char::is_alphabetic));
            if ABBREVIATIONS.contains(&lower.as_str()) || initial || dotted {
                continue;
            }
        }
        found.push(&text[from..end]);
        from = end;
    }
    found.push(&text[from..]);
    found
        .into_iter()
        .map(str::trim)
        .filter(|sentence| word_count(sentence) > 0)
        .collect()
}

/// Whether `form`'s words start at `words[i]`, all in one stretch.
fn matches_at(words: &[Word<'_>], i: usize, form: &str) -> bool {
    let mut parts = form.split(' ');
    let mut k = i;
    let stretch = words[i].stretch;
    for part in parts.by_ref() {
        match words.get(k) {
            Some(word) if word.lower == part && word.stretch == stretch => k += 1,
            _ => return false,
        }
    }
    true
}

/// The stock phrases in one run's words, as `(word index, entry)`.
fn stock_in<'w>(words: &[Word<'w>]) -> Vec<(usize, &'static Stock, String)> {
    let mut hits = Vec::new();
    for i in 0..words.len() {
        for entry in STOCK {
            let Some(form) = entry.forms.iter().find(|form| matches_at(words, i, form)) else {
                continue;
            };
            if entry
                .allowed
                .iter()
                .any(|allowed| matches_at(words, i, allowed))
            {
                continue;
            }
            let length = form.split(' ').count();
            let found = words[i..i + length]
                .iter()
                .map(|word| word.raw)
                .collect::<Vec<_>>()
                .join(" ");
            hits.push((i, entry, found));
        }
    }
    hits
}

/// The page's counts, from its runs.
fn page_from(path: &str, source: &str, reading: Reading, reference: bool) -> Page {
    let mut page = Page {
        path: path.to_owned(),
        reference,
        bold_labels: reading.bold_labels,
        ..Page::default()
    };
    let line_starts = line_starts(source);
    for run in &reading.runs {
        page.words += word_count(&run.text);
        page.labels += crate::markdown::labels(&run.text).len();
        let all = words(&run.text);
        for (i, entry, found) in stock_in(&all) {
            page.stock.push(Hit {
                line: source_line(run, all[i].at, &line_starts),
                found,
                entry: entry.forms[0],
                kind: entry.kind,
                sources: entry.sources,
            });
        }
        if run.block != Block::Prose {
            continue;
        }
        for sentence in sentences(&run.text) {
            let length = word_count(sentence);
            page.sentences += 1;
            page.sentence_words += length;
            if length > LONG_WORDS {
                page.long += 1;
            }
            read_sentence(sentence, &mut page);
        }
    }
    page
}

/// Counts one sentence's hedges, minimizers, signposts and register. Quoted words aren't the
/// writer's, so they aren't read.
fn read_sentence(sentence: &str, page: &mut Page) {
    let text = unquoted(sentence);
    let words = words(&text);
    let mut hedges = 0;
    for (i, word) in words.iter().enumerate() {
        let next = words.get(i + 1).filter(|next| next.stretch == word.stretch);
        let before = i
            .checked_sub(1)
            .and_then(|k| words.get(k))
            .filter(|before| before.stretch == word.stretch);
        let lower = word.lower.as_str();
        let hedge = if lower == "may" {
            word.raw == "may"
        } else if lower == "could" {
            next.is_none_or(|next| next.lower != "not")
        } else {
            HEDGES.contains(&lower)
        };
        if hedge {
            hedges += 1;
        }
        let minimizer = match lower {
            "just" => next.is_none_or(|next| !JUST_WHERE.contains(&next.lower.as_str())),
            "quick" | "quickly" => before.is_none_or(|before| before.lower != "how"),
            _ => MINIMIZERS.contains(&lower),
        };
        if minimizer {
            page.minimizers += 1;
        }
        if signpost(&text, &words, i) {
            page.signposts += 1;
        }
        if first_person(word, before, next) {
            page.first_person += 1;
        }
        if matches!(
            lower,
            "we" | "we're" | "we've" | "we'll" | "we'd" | "our" | "ours" | "ourselves"
        ) || word.raw == "us"
        {
            page.we += 1;
        }
        if matches!(
            lower,
            "you"
                | "your"
                | "yours"
                | "yourself"
                | "yourselves"
                | "you're"
                | "you've"
                | "you'll"
                | "you'd"
        ) {
            page.you += 1;
        }
        if contraction(lower) {
            page.contractions += 1;
        }
    }
    page.hedges += hedges;
    if hedges >= 2 {
        page.stacked += 1;
    }
}

/// `sentence` with each quotation (a pair of straight or curly double quotes and what's between)
/// replaced by a comma, so its words aren't read and no phrase spans it. An unpaired quote mark,
/// such as an inch mark, is left.
fn unquoted(sentence: &str) -> String {
    let mut out = String::with_capacity(sentence.len());
    let mut rest = sentence;
    loop {
        let open = rest
            .char_indices()
            .find(|&(_, c)| matches!(c, '"' | '\u{201C}'));
        let Some((at, mark)) = open else {
            out.push_str(rest);
            return out;
        };
        let close = if mark == '"' { '"' } else { '\u{201D}' };
        let after = at + mark.len_utf8();
        match rest[after..].find(close) {
            Some(end) => {
                out.push_str(&rest[..at]);
                out.push_str(" , ");
                rest = &rest[after + end + close.len_utf8()..];
            }
            None => {
                out.push_str(rest);
                return out;
            }
        }
    }
}

/// Whether a signpost ([`SIGNPOSTS`]) starts at `words[i]` of `text`.
fn signpost(text: &str, words: &[Word<'_>], i: usize) -> bool {
    SIGNPOSTS.iter().any(|form| {
        let (form, at_start) = match form.strip_prefix('^') {
            Some(form) => (form, true),
            None => (*form, false),
        };
        if (at_start && i > 0) || !matches_at(words, i, form) {
            return false;
        }
        if form == "in short" {
            let last = &words[i + 1];
            return text[last.at + last.raw.len()..].starts_with(',');
        }
        true
    })
}

/// Whether a word is the writer speaking of themself. A capital I counts before a lower-case word
/// other than "is" (not a symbol, as in "where I is the inertia"), and not as a numeral or a
/// motor's class ("Type I", "an I motor", "I motors").
fn first_person(word: &Word<'_>, before: Option<&Word<'_>>, next: Option<&Word<'_>>) -> bool {
    if matches!(word.lower.as_str(), "i'm" | "i've" | "i'd" | "i'll") && word.raw.starts_with('I') {
        return true;
    }
    if matches!(word.lower.as_str(), "me" | "my" | "mine" | "myself") {
        return word.raw != "ME";
    }
    word.raw == "I"
        && next.is_some_and(|next| {
            next.raw.starts_with(char::is_lowercase)
                && next.raw != "is"
                && !CLASS_AFTER_I.contains(&next.lower.as_str())
        })
        && !before.is_some_and(|before| NUMERAL_BEFORE_I.contains(&before.lower.as_str()))
}

/// Whether a lower-case word is a contraction ("don't", "it's"), for the register's count.
fn contraction(lower: &str) -> bool {
    ["n't", "'re", "'ve", "'ll", "'m", "'d"]
        .iter()
        .any(|ending| lower.ends_with(ending) && lower.len() > ending.len())
        || S_CONTRACTIONS.contains(&lower)
}

/// A rate per 100 words, rounded up to two decimals, so a page over a limit never shows a rate
/// at or under it. On a page with no words, a count above 0 is over its limit and shows as `inf`.
fn rate(count: usize, words: usize) -> f64 {
    if words == 0 {
        return if count == 0 { 0.0 } else { f64::INFINITY };
    }
    (count as f64 * 10_000.0 / words as f64).ceil() / 100.0
}

/// How the report opens: as the site's page shows it (this repository's pages), or for pages given
/// as paths, which no build writes and whose guide is on the site, not beside them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Opening {
    Site,
    Given,
}

/// The report: the patterns and their limits, then a row for each page.
fn report(pages: &[Page], opening: Opening) -> String {
    let mut out = String::new();
    let words: usize = pages.iter().map(|page| page.words).sum();
    let stock: usize = pages.iter().map(|page| page.stock.len()).sum();
    let within = pages
        .iter()
        .filter(|page| !Pattern::ALL.iter().any(|pattern| pattern.over(page)))
        .count();
    let opening = match opening {
        Opening::Site => format!(
            "{LEAD}\n\n{TRUST_NOTE}\n\n`cargo xtask voice` prints the same report from a copy of \
             the repository. [The writing guide's voice section]({GUIDE_VOICE}) says what the \
             pattern columns count and why, and sets the limits.\n\n"
        ),
        Opening::Given => format!(
            "`cargo xtask voice` read the pages given. [The writing guide's voice \
             section]({GUIDE_URL}) says what the pattern columns count and why, and sets the \
             limits.\n\n"
        ),
    };
    let _ = writeln!(
        out,
        "# How the pages read\n\n{opening}\
         Rates are per 100 words, rounded up to two decimals, so a page over a limit never shows \
         a rate at or under it; a rate over its limit is in bold. Words a sentence and the share \
         of sentences over 25 words are rounded up too, to 0.1 and to 1%, so neither shows a page \
         inside a target it misses. A stock phrase fails the build, and so does a page marked \
         `held` that's over a limit or misses a sentence target. The {} held pages are every page \
         the site's table of contents lists, with the README and the 404 page, less the records \
         page \
         ([ADR-285]({DECISIONS_URL}/0285-the-rest-of-the-site-in-nine.md)), each \
         snapshot of an `hpr` command's `--help`, the census of what the commands say, a page for \
         each crate's `src/` directory, the Python package's README and its docstrings as \
         `help()` shows them, and each crate's front page, the `//!` docs of its `src/lib.rs` \
         ([ADR-292]({DECISIONS_URL}/0292-the-programs-words-in-four.md)).\n\n\
         {} pages, {words} words, {stock} stock phrases. {within} pages are within every limit.\n\n\
         ## The limits\n",
        pages.iter().filter(|page| page.held).count(),
        pages.len()
    );
    let _ = writeln!(
        out,
        "| Pattern | Limit per 100 words | Pages over it | Highest rate |\n|---|---:|---:|---|"
    );
    for pattern in Pattern::ALL {
        let over = pages.iter().filter(|page| pattern.over(page)).count();
        let highest = pages
            .iter()
            .filter_map(|page| Some((rate(pattern.count(page)?, page.words), page)))
            .filter(|(rate, _)| *rate > 0.0)
            .max_by(|a, b| a.0.total_cmp(&b.0).then_with(|| b.1.path.cmp(&a.1.path)));
        let highest = highest.map_or_else(
            || "none".to_owned(),
            |(rate, page)| format!("{rate:.2}, `{}`", page.path),
        );
        let _ = writeln!(
            out,
            "| {} | {:.2} | {over} | {highest} |",
            pattern.name(),
            pattern.limit()
        );
    }
    let _ = writeln!(
        out,
        "\nThe register has no limit of its own (first person on a reference page, above, is the one \
         limit on it): \"I\", \"we\", \"you\" and contractions per 100 words, \
         and the guide's sentence targets (at most 20 words a sentence on average, fewer than \
         10% of sentences over 25 words). A reference page is marked `ref`.\n\n\
         ## Each page\n"
    );
    let mut header = String::from("| Page | Words | Words a sentence | Over 25 words |");
    let mut rule = String::from("|---|---:|---:|---:|");
    for pattern in Pattern::ALL {
        let _ = write!(header, " {} |", pattern.name());
        rule.push_str("---:|");
    }
    header.push_str(" I | We | You | Contractions |");
    rule.push_str("---:|---:|---:|---:|");
    let _ = writeln!(out, "{header}\n{rule}");
    for page in pages {
        // Rounded up in whole numbers, as the rates are: tenths of a word, whole percent.
        let mean_tenths = (page.sentence_words * 10).div_ceil(page.sentences.max(1));
        let share = (page.long * 100).div_ceil(page.sentences.max(1));
        let mean = format!("{}.{}", mean_tenths / 10, mean_tenths % 10);
        let marks: Vec<&str> = [(page.reference, "`ref`"), (page.held, "`held`")]
            .into_iter()
            .filter_map(|(on, mark)| on.then_some(mark))
            .collect();
        let kind = if marks.is_empty() {
            String::new()
        } else {
            format!(" ({})", marks.join(", "))
        };
        let _ = write!(
            out,
            "| `{}`{kind} | {} | {mean} | {share}% |",
            page.path, page.words
        );
        for pattern in Pattern::ALL {
            match pattern.count(page) {
                Some(count) if pattern.over(page) => {
                    let _ = write!(out, " **{:.2}** |", rate(count, page.words));
                }
                Some(count) => {
                    let _ = write!(out, " {:.2} |", rate(count, page.words));
                }
                None => out.push_str(" |"),
            }
        }
        let _ = writeln!(
            out,
            " {:.2} | {:.2} | {:.2} | {:.2} |",
            rate(page.first_person, page.words),
            rate(page.we, page.words),
            rate(page.you, page.words),
            rate(page.contractions, page.words)
        );
    }
    census_table(&mut out, pages);
    out
}

/// The census's counts, one row a crate, after the pages' table.
fn census_table(out: &mut String, pages: &[Page]) {
    let rows: Vec<(&Page, CensusCounts)> = pages
        .iter()
        .filter_map(|page| Some((page, page.census?)))
        .collect();
    if rows.is_empty() {
        return;
    }
    let _ = writeln!(
        out,
        "\n## What the commands say\n\n\
         Each `src/` page above is a crate's message census ([ADR-292]({DECISIONS_URL}/\
         0292-the-programs-words-in-four.md), the plan for the program's words): its `#[error]` \
         texts and the other string literals in its code that read as prose, less its tests \
         and its markup. A forwarded error \
         passes on another's text. A literal with a placeholder is read in pieces, and the census \
         doesn't see what fills it. `cargo xtask voice --messages` prints every line it read.\n\n\
         | Crate | Files | Literals read | `#[error]` texts | Forwarded | With a placeholder |\n\
         |---|---:|---:|---:|---:|---:|"
    );
    for (page, counts) in rows {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} |",
            page.path,
            counts.files,
            counts.literals,
            counts.errors,
            counts.forwarded,
            counts.with_placeholder
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn markdown(text: &str) -> Page {
        read_page("page.md", text, false, false)
    }

    /// `--long` lists the sentences the report counts as long, each at its own source line, and
    /// shows code as `…`.
    #[test]
    fn long_sentences_are_the_ones_the_report_counts() {
        let long = "This sentence runs on and on with one word after another, more words than the \
                    writing guide's target allows, past twenty-five of them `here` in all.";
        let text = format!(
            "# A page\n\nA short one. {long}\n\n- A list item.\n  {long}\n\n| {long} |\n|---|\n"
        );
        let found = long_sentences("page.md", &text, Format::Markdown);
        assert_eq!(found.len(), markdown(&text).long);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found[0].starts_with("page.md:3: 26 words: This sentence"),
            "{found:?}"
        );
        assert!(found[0].ends_with("of them `…` in all."), "{found:?}");
        assert!(found[1].starts_with("page.md:6: 26 words: "), "{found:?}");
        let html = format!("<p>A short one.</p>\n<p>{long}</p>");
        let found = long_sentences("page.html", &html, Format::Html);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("page.html:2: "), "{found:?}");
    }

    fn entries(text: &str) -> Vec<&'static str> {
        markdown(text).stock.iter().map(|hit| hit.entry).collect()
    }

    /// One sentence for each stock entry, by its first form. Deleting an entry from [`STOCK`]
    /// fails its sentence here, and an entry added without a sentence fails too.
    const SAMPLES: &[(&str, &str)] = &[
        ("seamless", "It moves seamlessly between the two tools."),
        (
            "revolutionary",
            "This revolutionizes how flights are planned.",
        ),
        ("cutting-edge", "It uses cutting-edge aerodynamics."),
        ("world-class", "A world-class tool for rocketry."),
        ("groundbreaking", "A groundbreaking drag model."),
        ("innovative", "An innovative way to plan a flight."),
        ("effortless", "Planning a flight is effortless."),
        ("magic", "The fit works like magic."),
        ("vibrant", "A vibrant community of flyers."),
        ("nestled", "The pad is nestled in the desert."),
        ("in the heart of", "In the heart of the launch season."),
        ("testament", "The result is a testament to the model."),
        ("pivotal", "Drag is pivotal here."),
        ("tapestry", "A rich tapestry of flights."),
        (
            "plays a key role",
            "The fin flutter plays a key role in the design.",
        ),
        ("delve", "We delve into the drag model."),
        ("showcase", "This page showcases the tools."),
        ("garners", "The release garnered attention."),
        ("boast", "The catalog boasts 32 motors."),
        ("intricate", "The intricacies of staging."),
        ("realm", "In the realm of rocketry."),
        ("meticulous", "Each flight is meticulously checked."),
        ("commendable", "A commendable result."),
        ("leverages", "It leverages the motor catalog."),
        ("utilize", "Utilize the catalog to choose a motor."),
        ("facilitate", "This facilitates checking a design."),
        ("empower", "It empowers flyers to check a design."),
        ("fosters", "The project fosters careful flying."),
        (
            "it's important to note",
            "It\u{2019}s important to note the wind.",
        ),
        ("worth noting", "It's worth noting that the wind changes."),
        (
            "it should be noted",
            "It should be noted that the wind changes.",
        ),
        ("please note", "Please note the limits."),
        ("research has shown", "Research has shown that drag rises."),
        ("experts argue", "Experts argue over the margin."),
        ("in order to", "Run it in order to check the margin."),
        ("a number of", "A number of flights were read."),
        ("is able to", "The reader is able to check it."),
        (
            "at this point in time",
            "At this point in time the model is checked.",
        ),
        ("in summary", "In summary, the drag is right."),
        ("in conclusion", "In conclusion, it works."),
        ("i hope this helps", "I hope this helps you fly."),
    ];

    #[test]
    fn every_stock_entry_catches_its_sample() {
        for entry in STOCK {
            assert!(
                SAMPLES.iter().any(|(name, _)| *name == entry.forms[0]),
                "stock entry `{}` has no sample sentence",
                entry.forms[0]
            );
        }
        for (name, sentence) in SAMPLES {
            assert!(
                entries(sentence).contains(name),
                "`{sentence}` should hit the stock entry `{name}`, and hits {:?}",
                entries(sentence)
            );
        }
        assert!(STOCK.len() >= 30, "the list holds {} entries", STOCK.len());
    }

    #[test]
    fn every_stock_entry_cites_a_source_and_its_allowances_start_with_a_form() {
        for entry in STOCK {
            assert!(
                !entry.sources.is_empty(),
                "{} cites nothing",
                entry.forms[0]
            );
            assert!(entry.sources.iter().all(|s| (1..=10).contains(s)));
            for allowed in entry.allowed {
                assert!(
                    entry.forms.iter().any(|form| allowed.starts_with(form)),
                    "{allowed} starts with no form of {}",
                    entry.forms[0]
                );
            }
        }
    }

    #[test]
    fn technical_terms_pass_and_phrases_stop_at_punctuation() {
        assert!(entries("Read the magic bytes and the magic number first.").is_empty());
        assert!(entries("A seamless tube makes a stronger body.").is_empty());
        assert_eq!(entries("It is magic."), ["magic"]);
        // The stock list reads quoted words, which the counted patterns skip.
        assert_eq!(entries("Don't call it \"seamless\" here."), ["seamless"]);
        assert!(entries("Fly them in order. To check one, run it.").is_empty());
        assert_eq!(
            entries("A number, of course, is one number. A number of flights."),
            ["a number of"]
        );
        assert!(
            entries("Robust fins deploy the main at 500 ft; the streamlined boost.").is_empty()
        );
    }

    #[test]
    fn code_math_and_link_addresses_are_not_prose() {
        let text = "Run `delve` with $x$.\n\n```\nleverage\n```\n\n\
                    See [the page](https://example.com/seamless).\n\n![magic](img.png)\n";
        assert!(entries(text).is_empty());
        assert_eq!(markdown("Run `hpr sim` now.").words, 3);
    }

    #[test]
    fn stock_hits_carry_their_line() {
        let page = markdown("# Title\n\nFirst line.\nIt leverages\nthe catalog.\n");
        assert_eq!(page.stock.len(), 1);
        assert_eq!(page.stock[0].line, 4);
        assert_eq!(page.stock[0].found, "leverages");
        let html = page_from(
            "p.html",
            "<p>One.</p>\n<p>It is\npivotal.</p>",
            read_html("<p>One.</p>\n<p>It is\npivotal.</p>"),
            false,
        );
        assert_eq!(html.stock[0].line, 3);
        // One paragraph of many marks, each shifting the text against the source, with a hit on
        // each of its lines after the first.
        let lines: Vec<String> = (0..40)
            .map(|k| format!("**a** {}", if k == 0 { "c" } else { "delve" }))
            .collect();
        let many = markdown(&lines.join("\n"));
        let found: Vec<usize> = many.stock.iter().map(|hit| hit.line).collect();
        assert_eq!(found, (2..=40).collect::<Vec<_>>());
    }

    #[test]
    fn bold_label_items_are_counted() {
        let page = markdown(
            "- **Plain.** Short words.\n- A plain item.\n- An item with **bold** inside.\n\
             1. **Status:** done.\n\nA **bold** word in a paragraph.\n",
        );
        assert_eq!(page.bold_labels, 2);
        let loose = markdown("- **First.** One.\n\n- **Second.** Two.\n");
        assert_eq!(loose.bold_labels, 2);
        let html = read_html("<ul><li><strong>A:</strong> b</li><li>c <b>d</b></li></ul>");
        assert_eq!(html.bold_labels, 1);
    }

    /// A model page's opening, `box_` its *In short* list, then a section with `after` in it.
    fn model_with(box_: &str, after: &str) -> String {
        format!(
            "# A model\n\nWhat it covers.\n\n## In short\n\n{box_}\n## Method\n\nWords.\n\n{after}"
        )
    }

    /// The *In short* list as `site.rs` holds it.
    const BOX: &str = "- **What it models:** a thing.\n- **Sources:** a paper.\n\
                       - **How well it is validated:** tests.\n- **What it leaves out:** the rest.\n";

    /// `text` read as a model page.
    fn model_page(text: &str) -> Page {
        read_page("docs/physics/a-model.md", text, true, true)
    }

    #[test]
    fn a_model_pages_in_short_labels_are_left_out_only_in_the_form_the_site_holds() {
        // The box as the site holds it: its four labels are left out on a model page, and only
        // those four; on any other page they count.
        let held = model_with(BOX, "- **Option.** One.\n- **Other.** Two.\n");
        assert_eq!(site::in_short(&held), None);
        assert_eq!(model_page(&held).bold_labels, 2);
        assert_eq!(markdown(&held).bold_labels, 6);
        // A label wrapped over two lines, or written in code, is one the site reads as its own.
        for box_ in [
            BOX.replace("is validated:**", "is\n  validated:**"),
            BOX.replace("**Sources:**", "**`Sources:`**"),
        ] {
            let text = model_with(&box_, "");
            assert_eq!(site::in_short(&text), None, "{box_:?}");
            assert_eq!(model_page(&text).bold_labels, 0, "{box_:?}");
        }
        // A box the site refuses keeps every label in the count: a fifth item, a renamed or
        // nested label, the labels out of order, `### In short`, the box after another section,
        // in a quote or in a numbered list.
        let refused = [
            (format!("{BOX}- **Also:** more.\n"), 5),
            (BOX.replace("**Sources:**", "**Source:**"), 4),
            (
                BOX.replace(
                    "- **Sources:** a paper.",
                    "- **Other:** x.\n  - **Sources:** a paper.",
                ),
                5,
            ),
            (BOX.replace("**Sources:**", "**Sources: `a`**"), 4),
            (
                BOX.replace("**What it models:** a thing.", "**Sources:** a thing.")
                    .replacen("**Sources:** a paper.", "**What it models:** a paper.", 1),
                4,
            ),
            (BOX.replace("- ", "1. "), 4),
            (BOX.lines().map(|line| format!("> {line}\n")).collect(), 4),
        ];
        for (box_, labels) in &refused {
            let text = model_with(box_, "");
            assert!(site::in_short(&text).is_some(), "{box_:?}");
            assert_eq!(model_page(&text).bold_labels, *labels, "{box_:?}");
        }
        let deeper = model_with(BOX, "").replace("## In short", "### In short");
        assert!(site::in_short(&deeper).is_some());
        assert_eq!(model_page(&deeper).bold_labels, 4);
        let later =
            model_with(BOX, "").replace("## In short", "## Before\n\nWords.\n\n## In short");
        assert!(site::in_short(&later).is_some());
        assert_eq!(model_page(&later).bold_labels, 4);
    }

    #[test]
    fn every_model_page_leaves_out_exactly_its_boxs_four_labels() {
        let root = crate::root().unwrap();
        let physics = tracked(&root, &["docs/physics"]).unwrap();
        let models: Vec<&String> = physics.iter().filter(|path| is_model_page(path)).collect();
        assert!(models.len() >= 20, "{} model pages", models.len());
        assert!(!is_model_page("docs/physics/sub/page.md"));
        assert!(!is_model_page("docs/physics.md"));
        assert!(!is_model_page("docs/glossary.md"));
        for path in models {
            let text = fs::read_to_string(root.join(path)).unwrap();
            // The site holds the box, so its four items each open with a bold label, which the
            // count leaves out; a bold label nested in an answer still counts.
            assert_eq!(site::in_short(&text), None, "{path}");
            let span = site::in_short_span(&text).unwrap();
            assert!(read_markdown(&text[span]).bold_labels >= 4, "{path}");
            let counted = read_page(path, &text, true, false).bold_labels;
            let model = read_page(path, &text, true, true).bold_labels;
            assert_eq!(model + 4, counted, "{path}");
        }
        // A model page given by its path, as `cargo xtask voice docs/physics/...` reads it, is
        // read as one.
        let path = "docs/physics/quadrature.md";
        let given = given_pages(&root, &[root.join(path).display().to_string()]).unwrap();
        let text = fs::read_to_string(root.join(path)).unwrap();
        assert_eq!(
            given[0].bold_labels,
            read_page(path, &text, true, true).bold_labels
        );
    }

    #[test]
    fn a_decimal_or_a_version_can_end_a_sentence() {
        let text = "Drag peaks near Mach 1.05. It falls after. The rise is 3.2%. Release 0.1.0. \
                    It reads ork.md. Then it flies. The drag rises... It peaks.";
        assert_eq!(
            sentences(text),
            [
                "Drag peaks near Mach 1.05.",
                "It falls after.",
                "The rise is 3.2%.",
                "Release 0.1.0.",
                "It reads ork.md. Then it flies.",
                "The drag rises...",
                "It peaks."
            ]
        );
    }

    #[test]
    fn sentences_end_at_stops_not_abbreviations() {
        let text = "Use a margin, e.g. two calibers. Compare it vs. OpenRocket in Fig. 3. \
                    A. C. Carruthers measured 1.5 m. It works (mostly). Done! Is it? yes it is. \
                    The report says so (p. 49) and shows it (pp. 3-4).";
        let found = sentences(text);
        assert_eq!(
            found,
            [
                "Use a margin, e.g. two calibers.",
                "Compare it vs. OpenRocket in Fig. 3.",
                "A. C. Carruthers measured 1.5 m.",
                "It works (mostly).",
                "Done!",
                "Is it? yes it is.",
                "The report says so (p. 49) and shows it (pp. 3-4)."
            ]
        );
    }

    #[test]
    fn long_sentences_and_their_mean() {
        let long = vec!["word"; 26].join(" ") + ".";
        let page = markdown(&format!("{long} Short one here.\n"));
        assert_eq!(page.sentences, 2);
        assert_eq!(page.long, 1);
        assert_eq!(page.sentence_words, 29);
        let headings = markdown(&format!("# {long}\n\n| {long} |\n|---|\n| a |\n"));
        assert_eq!(headings.sentences, 0);
    }

    #[test]
    fn hedges_stack_only_within_a_sentence() {
        let page =
            markdown("It may possibly fail. It might fail. It could not fail. In May it flew.\n");
        assert_eq!(page.hedges, 3);
        assert_eq!(page.stacked, 1);
    }

    #[test]
    fn first_person_skips_numerals_and_symbols() {
        let count = |text: &str| markdown(text).first_person;
        assert_eq!(
            count("I built it, and I\u{2019}m keeping it. My notes say so."),
            3
        );
        assert_eq!(count("A Type I motor, where I is the inertia."), 0);
        assert_eq!(count("Saturn I flew. The ME column."), 0);
        assert_eq!(
            count("It works out 525.8 N·s, an I motor; I motors burn longer."),
            0
        );
        assert_eq!(
            count("It answers \"what did my rocket do?\" for anyone. I checked."),
            1
        );
        assert_eq!(count("A 12\" tube, and I measured it. I was wrong."), 2);
        assert_eq!(count("Its Tables I and II, and types I and III."), 0);
    }

    #[test]
    fn register_counts() {
        let page = markdown(
            "We think you'll like it. It's ours, and the rocket's fins aren't ours; tell us.\n",
        );
        assert_eq!(page.we, 4);
        assert_eq!(page.you, 1);
        assert_eq!(page.contractions, 3);
    }

    #[test]
    fn signposts_skip_headings_and_page_openings() {
        let page = markdown(
            "## In short\n\nThis page covers drag. In short, it rises. \
             As mentioned, it falls. Let's fly.\n\n**In short.** The box. Its In short says so.\n\n\
             This section compares two. The tests that pin this section pass.\n",
        );
        assert_eq!(page.signposts, 4);
        let minimizers = markdown(
            "Simply run it; it's just easy to do quickly. It flies just below Mach 1, \
             and how quickly it settles depends on its mass.\n",
        );
        assert_eq!(minimizers.minimizers, 4);
    }

    #[test]
    fn labels_count_linked_and_bare() {
        let page = markdown("See [M7.2c](x.md) and ADR-284, not M7 or L.\n");
        assert_eq!(page.labels, 2);
    }

    #[test]
    fn html_reads_text_not_code_scripts_or_styles() {
        let source = "<html><head><title>delve</title><style>p{}</style></head><body>\
                      <script>leverage()</script><p>Plain &amp; short &hellip; <code>utilize</code> \
                      it&rsquo;s fine.</p><!-- seamless --><pre>pivotal</pre></body></html>";
        let page = page_from("p.html", source, read_html(source), false);
        assert!(page.stock.is_empty(), "{:?}", page.stock);
        assert_eq!(page.contractions, 1);
        assert_eq!(page.words, 5);
        assert_eq!(
            decode_entities("a &#8230; b &#x2019; &bogus; &"),
            "a \u{2026} b \u{2019} &bogus; &"
        );
    }

    #[test]
    fn wide_characters_and_stray_marks_are_read_whole() {
        // A non-breaking or thin space before a sentence's last word, as the guide joins a
        // number and its unit.
        for space in ["\u{A0}", "\u{2009}", "\u{202F}"] {
            let text = format!("It flew 1.5{space}m. Then it fell.");
            assert_eq!(
                sentences(&text),
                [format!("It flew 1.5{space}m."), "Then it fell.".to_string()]
            );
        }
        let source = "<p>It flew 1.5&nbsp;m. Then it fell.</p>";
        assert_eq!(
            page_from("p.html", source, read_html(source), false).sentences,
            2
        );
        // An entity cut off by a wide character inside its first 12 bytes.
        assert_eq!(
            decode_entities("x &aaaaaaaaaa\u{E9}; y"),
            "x &aaaaaaaaaa\u{E9}; y"
        );
        // A tag the file cuts off, ending in a wide character.
        let cut = "<p>x</p><a \u{E9}";
        assert_eq!(page_from("p.html", cut, read_html(cut), false).words, 1);
        // A `<` that opens no tag is text, and what follows it is read.
        let stray = "<p>If a < b, it is pivotal.</p>";
        let page = page_from("p.html", stray, read_html(stray), false);
        assert_eq!(page.words, 6);
        assert_eq!(page.stock.len(), 1);
    }

    #[test]
    fn over_a_limit_is_exact_and_shown_rounded_up() {
        let page = Page {
            words: 201,
            long: 1,
            reference: true,
            first_person: 0,
            ..Page::default()
        };
        assert!(!Pattern::LongSentences.over(&page));
        assert_eq!(rate(1, 201), 0.5);
        let over = Page {
            words: 199,
            ..page.clone()
        };
        assert!(Pattern::LongSentences.over(&over));
        assert_eq!(rate(1, 199), 0.51);
        assert_eq!(rate(1, 30_000), 0.01);
        assert!(!Pattern::FirstPersonOnReference.over(&page));
        let speaking = Page {
            first_person: 1,
            ..page.clone()
        };
        assert!(Pattern::FirstPersonOnReference.over(&speaking));
        let elsewhere = Page {
            reference: false,
            ..speaking
        };
        assert_eq!(Pattern::FirstPersonOnReference.count(&elsewhere), None);
        // A bold label with no words is over the limit, and shows a rate over it.
        let empty = markdown("- **:**\n");
        assert_eq!((empty.words, empty.bold_labels), (0, 1));
        assert!(Pattern::BoldLabels.over(&empty));
        assert_eq!(rate(1, 0), f64::INFINITY);
        assert_eq!(rate(0, 0), 0.0);
        assert!(report(&[empty], Opening::Given).contains("| **inf** |"));
    }

    #[test]
    fn sentence_mean_and_share_are_shown_rounded_up() {
        let row = |sentence_words, sentences, long| {
            let page = Page {
                path: "p.md".to_string(),
                words: 100,
                sentences,
                sentence_words,
                long,
                ..Page::default()
            };
            let text = report(&[page], Opening::Given);
            let line = text
                .lines()
                .find(|l| l.starts_with("| `p.md`"))
                .map(str::to_string);
            line.unwrap_or_default()
        };
        // 20.01 words a sentence shows 20.1, past the target, and 1 long in 101 shows 1%.
        assert!(row(2021, 101, 1).starts_with("| `p.md` | 100 | 20.1 | 1% |"));
        // Exact values stay as they are.
        assert!(row(60, 3, 0).starts_with("| `p.md` | 100 | 20.0 | 0% |"));
        assert!(row(0, 0, 0).starts_with("| `p.md` | 100 | 0.0 | 0% |"));
        // 9.1% of sentences over 25 words shows 10%, not inside "less than 10%".
        assert!(row(220, 11, 1).starts_with("| `p.md` | 100 | 20.0 | 10% |"));
    }

    #[test]
    fn html_blocks_are_read_and_addresses_are_not() {
        let block = markdown("Before.\n\n<div>\nIt is pivotal.\n</div>\n\n<!-- delve -->\n");
        assert_eq!(block.stock.len(), 1, "{:?}", block.stock);
        assert_eq!(block.stock[0].line, 4);
        assert_eq!(block.words, 4);
        for text in [
            "See <https://example.com/innovative/thing>.",
            "Mail <someone@seamless.example>.",
            "See https://example.com/innovative/thing for it.",
            "See www.innovative.example for it.",
        ] {
            assert!(entries(text).is_empty(), "{text}: {:?}", entries(text));
        }
        assert_eq!(
            entries("An innovative tool, at https://example.com/x."),
            ["innovative"]
        );
        // After entities that decode shorter than they're written, a hit keeps its line.
        let source = format!("<p>a\n{}\nb\nc\nIt is pivotal.</p>", "&rsquo;".repeat(30));
        let page = page_from("p.html", &source, read_html(&source), false);
        assert_eq!(page.stock[0].line, 5);
        // So does a hit on a line after an entity, in an HTML page, an HTML block or the text
        // after the last tag.
        for (path, source, line) in [
            ("a.html", "<p>&amp;\nIt is pivotal.</p>", 2),
            ("b.html", "<p>x &rsquo; &bogus;\ny\nIt is pivotal.</p>", 3),
            ("c.html", "<p>x</p>&amp;\nIt is pivotal.", 2),
            ("e.html", "<p>x\nIt is &#112;ivotal.</p>", 2),
            (
                "f.html",
                "<p>\u{E9}t\u{E9}\n\u{201C}x\u{201D} &amp;\u{E9}\nIt is pivotal.</p>",
                3,
            ),
            (
                "g.html",
                "<p>x</p>\u{2014}&amp;\u{E9}&bogus;\u{E9}\nIt is pivotal.",
                2,
            ),
            (
                "d.md",
                "Intro.\n\n<div>\n&amp;\nIt is pivotal.\n</div>\n",
                5,
            ),
        ] {
            let page = if path.ends_with(".md") {
                markdown(source)
            } else {
                page_from(path, source, read_html(source), false)
            };
            assert_eq!(page.stock.len(), 1, "{path}");
            assert_eq!(page.stock[0].line, line, "{path}");
        }
        assert_eq!(decode_entity("&amp;x"), Some(('&', 5)));
        assert_eq!(decode_entity("&#8230;"), Some(('\u{2026}', 7)));
        assert_eq!(decode_entity("&bogus;"), None);
        assert_eq!(decode_entity("&aaaaaaaaaa;"), None);
        assert_eq!(decode_entity("amp;"), None);
    }

    #[test]
    fn given_paths_read_files_and_folders_but_not_linked_folders() {
        let dir = std::env::temp_dir().join(format!("voice-given-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("a.md"), "We delve.\n").unwrap();
        fs::write(dir.join("b.html"), "<p>It is pivotal.</p>").unwrap();
        fs::write(dir.join("c.txt"), "Plain words.\n").unwrap();
        fs::write(dir.join("sub/d.md"), "Short.\n").unwrap();
        fs::write(dir.join("e.rs"), "// delve\n").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&dir, dir.join("sub/up")).unwrap();
        let root = crate::root().unwrap();
        let pages = given_pages(&root, &[dir.to_string_lossy().into_owned()]).unwrap();
        assert_eq!(pages.len(), 4);
        assert_eq!(pages.iter().map(|page| page.stock.len()).sum::<usize>(), 2);
        let one = given_pages(&root, &[dir.join("b.html").to_string_lossy().into_owned()]);
        assert_eq!(one.unwrap()[0].stock.len(), 1);
        let missing = given_pages(&root, &[dir.join("none.md").to_string_lossy().into_owned()]);
        assert!(missing.unwrap_err().contains("no such file or directory"));
        fs::remove_dir_all(&dir).unwrap();
        assert!(
            run(&["-x.md".to_string()])
                .unwrap_err()
                .starts_with("usage")
        );
        let after = run(&["--".to_string(), "/no/such/-x.md".to_string()]);
        assert!(after.unwrap_err().contains("no such file or directory"));
        let args = |list: &[&str]| list.iter().map(|arg| arg.to_string()).collect::<Vec<_>>();
        assert!(run(&args(&["--long"])).unwrap_err().starts_with("usage"));
        assert!(
            run(&args(&["a.md", "--long"]))
                .unwrap_err()
                .starts_with("usage")
        );
        let missing = run(&args(&["--long", "--", "/no/such/-x.md"])).unwrap_err();
        assert!(
            missing.contains("/no/such/-x.md: no such file"),
            "{missing}"
        );
    }

    #[test]
    fn the_guide_states_the_limits_and_the_list_as_the_code_has_them() {
        let root = crate::root().unwrap();
        let guide = fs::read_to_string(root.join("docs/writing.md")).unwrap();
        for pattern in Pattern::ALL {
            let limit = match pattern.limit() {
                0.0 => "0".to_string(),
                limit => format!("{limit:.1}"),
            };
            assert!(
                guide
                    .lines()
                    .any(|line| line.starts_with(&format!("| {} |", pattern.name()))
                        && line.ends_with(&format!("| {limit} |"))),
                "the guide's limits table has no row `| {} | ... | {limit} |`",
                pattern.name()
            );
        }
        let list = format!("It holds {} entries in {} groups", STOCK.len(), groups());
        assert!(guide.contains(&list), "the guide doesn't say \"{list}\"");
    }

    #[test]
    fn the_left_out_and_reference_paths_exist() {
        let root = crate::root().unwrap();
        let all = tracked(&root, &SCOPE).unwrap();
        for (entry, _) in LEFT_OUT {
            assert!(
                all.iter().any(|path| leaves(entry, path)),
                "{entry} matches nothing"
            );
        }
        for entry in REFERENCE {
            assert!(
                all.iter().any(|path| leaves(entry, path)),
                "{entry} matches nothing"
            );
        }
    }

    #[test]
    fn no_stock_phrase_on_the_model_pages() {
        let root = crate::root().unwrap();
        let physics = tracked(&root, &["docs/physics"]).unwrap();
        assert!(physics.len() >= 20, "{} model pages", physics.len());
        for path in physics.iter().filter(|path| path.ends_with(".md")) {
            let text = fs::read_to_string(root.join(path)).unwrap();
            let page = read_page(path, &text, true, is_model_page(path));
            assert!(page.stock.is_empty(), "{path}: {:?}", page.stock);
        }
    }

    /// A page of 1,000 words in 50 sentences of 20 words, none long: within everything.
    fn counted(path: &str) -> Page {
        Page {
            path: path.to_owned(),
            words: 1000,
            sentences: 50,
            sentence_words: 1000,
            ..Page::default()
        }
    }

    #[test]
    fn a_page_misses_each_limit_and_target_only_past_its_edge() {
        let at_edges = Page {
            bold_labels: 5,
            hedges: 10,
            long: 4,
            ..counted("page.md")
        };
        assert!(misses(&at_edges).is_empty(), "{:?}", misses(&at_edges));
        let over = Page {
            bold_labels: 6,
            ..counted("page.md")
        };
        assert_eq!(
            misses(&over),
            [
                "Bold-label items: 6 in 1000 words, over the limit of 0.50 per 100 words, 1 more \
                 than it allows"
            ]
        );
        let wordy = Page {
            sentence_words: 1001,
            ..counted("page.md")
        };
        assert_eq!(
            misses(&wordy),
            [
                "1001 words in 50 sentences, over the target of 20 words a sentence, 1 word more \
                 than it allows"
            ]
        );
        // One sentence in ten over 25 words isn't under the target; 5 in 51 is.
        let long = Page {
            long: 5,
            ..counted("page.md")
        };
        assert_eq!(
            misses(&long),
            [
                "5 of 50 sentences over 25 words, not under the target of 1 in 10, 1 more than it allows"
            ]
        );
        let under = Page {
            long: 5,
            sentences: 51,
            sentence_words: 1020,
            ..counted("page.md")
        };
        assert!(misses(&under).is_empty(), "{:?}", misses(&under));
        // First person counts only on a reference page.
        let personal = Page {
            first_person: 1,
            ..counted("page.md")
        };
        assert!(misses(&personal).is_empty());
        let reference = Page {
            reference: true,
            ..personal
        };
        assert_eq!(
            misses(&reference),
            [
                "First person on a reference page: 1 in 1000 words, over the limit of 0.00 per 100 \
                 words, 1 more than it allows"
            ]
        );
        // A page with no sentences meets both targets.
        let empty = Page {
            path: "page.md".to_owned(),
            ..Page::default()
        };
        assert!(misses(&empty).is_empty());
    }

    /// A held list for the tests: the two pages held beside the table of contents and one it lists.
    /// A census page names the file and line of a stock phrase, `--long --messages` lists the
    /// sentence over 25 words and not the one of 25, and `--messages` prints every line, a code
    /// word as `…`.
    #[test]
    fn a_census_page_points_at_its_source() {
        let message = |line: usize, text: &str| crate::messages::Message {
            file: "crates/x/src/a.rs".to_owned(),
            line,
            error: false,
            lines: vec![text.to_owned()],
        };
        let twenty_five = vec!["word"; 25].join(" ");
        let twenty_six = vec!["word"; 26].join(" ");
        let census = crate::messages::Census {
            dir: "crates/x/src/".to_owned(),
            files: 1,
            messages: vec![
                message(3, &format!("{twenty_five}.")),
                message(9, "give a number of meters"),
                message(14, &format!("{twenty_six}. A short one")),
                message(20, &format!("the {CODE} file")),
            ],
            forwarded: 0,
            with_placeholder: 1,
        };
        let long = census_long(&census);
        assert_eq!(long.len(), 1, "{long:?}");
        assert!(
            long[0].starts_with("crates/x/src/a.rs:14: 26 words: "),
            "{long:?}"
        );
        let error = stock_failure(&[census_page(&census)]).unwrap_err();
        assert!(
            error.starts_with("crates/x/src/a.rs:9: \"a number of\""),
            "{error}"
        );
        let lines = census_lines(&census);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[3], "crates/x/src/a.rs:20: the `…` file");
    }

    /// `excess` is the fewest hits to take out for `over` to pass: taking that many out passes,
    /// one fewer doesn't, at every count and length around each limit's edge.
    #[test]
    fn the_excess_is_what_takes_a_page_back_within_its_limit() {
        for pattern in Pattern::ALL {
            for words in [1, 7, 99, 100, 101, 999, 1000, 1001, 9460] {
                for count in 0..60 {
                    let page = Page {
                        bold_labels: count,
                        labels: count,
                        long: count,
                        hedges: count,
                        stacked: count,
                        minimizers: count,
                        signposts: count,
                        first_person: count,
                        reference: true,
                        words,
                        ..Page::default()
                    };
                    let excess = pattern.excess(&page);
                    let less = |n: usize| Page {
                        bold_labels: count - n,
                        labels: count - n,
                        long: count - n,
                        hedges: count - n,
                        stacked: count - n,
                        minimizers: count - n,
                        signposts: count - n,
                        first_person: count - n,
                        ..page.clone()
                    };
                    assert_eq!(
                        excess == 0,
                        !pattern.over(&page),
                        "{pattern:?} {count} {words}"
                    );
                    assert!(!pattern.over(&less(excess)), "{pattern:?} {count} {words}");
                    if excess > 0 {
                        assert!(
                            pattern.over(&less(excess - 1)),
                            "{pattern:?} {count} {words}"
                        );
                    }
                }
            }
        }
        // The example the failure gave before it said how far over: 48 in 9,460 words over 0.50.
        let page = Page {
            long: 48,
            words: 9460,
            ..Page::default()
        };
        assert_eq!(Pattern::LongSentences.excess(&page), 1);
        // The two sentence targets: taking the excess out (long sentences, or words) meets the
        // target, one fewer doesn't, as `page_misses` itself decides.
        let target = |page: &Page, kind: &str| {
            page_misses(page)
                .into_iter()
                .find(|miss| miss.short.starts_with(kind))
                .map(|miss| miss.short)
        };
        let over_by = |short: String| -> usize {
            short
                .rsplit(", ")
                .next()
                .and_then(|tail| tail.split(' ').next())
                .unwrap()
                .parse()
                .unwrap()
        };
        for sentences in 0..61 {
            for long in 0..=sentences {
                let page = Page {
                    sentences,
                    long,
                    ..Page::default()
                };
                let Some(short) = target(&page, "share") else {
                    continue;
                };
                let excess = over_by(short);
                let fixed = Page {
                    long: long - excess,
                    ..page.clone()
                };
                assert!(target(&fixed, "share").is_none(), "{sentences} {long}");
                let short_of = Page {
                    long: long - excess + 1,
                    ..page.clone()
                };
                assert!(target(&short_of, "share").is_some(), "{sentences} {long}");
            }
            for words in 0..1300 {
                let page = Page {
                    sentences,
                    sentence_words: words,
                    ..Page::default()
                };
                let Some(short) = target(&page, "words a sentence") else {
                    continue;
                };
                let excess = over_by(short);
                let fixed = Page {
                    sentence_words: words - excess,
                    ..page.clone()
                };
                assert!(
                    target(&fixed, "words a sentence").is_none(),
                    "{sentences} {words}"
                );
                let short_of = Page {
                    sentence_words: words - excess + 1,
                    ..page.clone()
                };
                assert!(
                    target(&short_of, "words a sentence").is_some(),
                    "{sentences} {words}"
                );
            }
        }
    }

    fn held_for_tests() -> Vec<String> {
        held_from("# Summary\n\n[Start here](start-here.md)\n").unwrap()
    }

    #[test]
    fn a_held_page_that_misses_or_isnt_read_fails_and_an_unheld_one_does_not() {
        let held = held_for_tests();
        let mut pages: Vec<Page> = held.iter().map(|path| counted(path)).collect();
        pages.push(Page {
            bold_labels: 50,
            ..counted("docs/unheld.md")
        });
        assert_eq!(held_failure(&pages, &held), Ok(()));
        pages[0].long = 5;
        let error = held_failure(&pages, &held).unwrap_err();
        assert!(
            error.starts_with(&format!("{}: 5 of 50 sentences over 25 words", held[0])),
            "{error}"
        );
        // The last line, all a look at the end of the output keeps, says how far over and how
        // to list the sentences.
        let last = error.lines().last().unwrap_or_default();
        assert_eq!(
            last,
            format!(
                "held pages that miss the voice section's limits or its sentence targets: 1 of 3 \
                 (docs/writing.md#voice; ADR-285); rewrite the sentences, don't drop the page. \
                 `cargo xtask voice --long -- {0}` lists the sentences over 25 words. Over, at \
                 each page's length: {0} (share of sentences over 25 words, 1 over)",
                held[0]
            )
        );
        // A miss that `--long` doesn't list names no command; a crate's census names its own.
        pages[0].long = 0;
        pages[0].hedges = 12;
        let error = held_failure(&pages, &held).unwrap_err();
        assert!(
            error.ends_with(&format!(
                "don't drop the page. Over, at each page's length: {} (hedges, 2 over)",
                held[0]
            )),
            "{error}"
        );
        let census = "crates/x/src/".to_owned();
        let mut with_census = held.clone();
        with_census.push(census.clone());
        let mut census_pages = pages.clone();
        census_pages[0].hedges = 0;
        census_pages.push(Page {
            long: 6,
            ..counted(&census)
        });
        let error = held_failure(&census_pages, &with_census).unwrap_err();
        assert!(
            error.ends_with(
                "`cargo xtask voice --long --messages` lists a crate's messages over 25 words. \
                 Over, at each page's length: crates/x/src/ (sentences over 25 words, 1 over; \
                 share of sentences over 25 words, 2 over)"
            ),
            "{error}"
        );
        pages.remove(0);
        let error = held_failure(&pages, &held).unwrap_err();
        assert!(
            error.starts_with(&format!(
                "{} is held, but it isn't one of the pages read",
                held[0]
            )),
            "{error}"
        );
    }

    /// The site's check reports both failures at once: a stock phrase and a held page that misses.
    #[test]
    fn the_check_fails_on_a_stock_phrase_and_on_a_held_page() {
        let held = held_for_tests();
        let mut pages: Vec<Page> = held.iter().map(|path| counted(path)).collect();
        assert_eq!(failures(&pages, &held), Ok(()));
        pages[0].long = 5;
        pages.push(markdown("Run it in order to check the margin."));
        let error = failures(&pages, &held).unwrap_err();
        assert!(error.contains("is on the stock-phrase list"), "{error}");
        assert!(error.contains("held pages that miss"), "{error}");
    }

    /// Every page the table of contents links is held, a nested entry and one with a link title
    /// too, a draft entry has no page, the records page [`LEFT_OUT`] names isn't, and the two
    /// pages beside it are. A link in an HTML comment or in inline code isn't an entry, and
    /// holds nothing.
    #[test]
    fn the_table_of_contents_holds_its_pages() {
        let contents = "# Summary\n\n[Start here](start-here.md)\n\n# Formats\n\n\
                        - [Flight logs](format/flight-logs.md)\n  \
                        - [A part of it](./format/flight-logs.md#gps-logs)\n    \
                        - [Nested deeper](format/ork.md \"With a title\")\n\
                        - [A draft]()\n\
                        <!-- - [Hidden](hidden.md) -->\n\
                        - `[In code](code.md)`\n\
                        - [Decisions and the roadmap](decisions-and-roadmap.md)\n";
        assert_eq!(
            held_from(contents).unwrap(),
            [
                "README.md",
                "docs/404.md",
                "docs/format/flight-logs.md",
                "docs/format/ork.md",
                "docs/start-here.md"
            ]
        );
    }

    /// A page added to the table of contents is held from that commit, before anything else
    /// names it: on a scratch copy of the repository's contents with a new page, the new page is
    /// held, and when it misses a target the check fails on it.
    #[test]
    fn a_new_page_in_the_contents_is_held() {
        let root = crate::root().unwrap();
        let contents = fs::read_to_string(root.join(CONTENTS)).unwrap();
        let before = held_from(&contents).unwrap();
        let added = format!("{contents}\n- [A new page](a-new-page.md)\n");
        let after = held_from(&added).unwrap();
        assert!(!before.contains(&"docs/a-new-page.md".to_owned()));
        assert!(after.contains(&"docs/a-new-page.md".to_owned()));
        assert_eq!(after.len(), before.len() + 1);
        let mut pages: Vec<Page> = after.iter().map(|path| counted(path)).collect();
        assert_eq!(held_failure(&pages, &after), Ok(()));
        let new = pages
            .iter_mut()
            .find(|page| page.path == "docs/a-new-page.md")
            .unwrap();
        new.sentence_words = 1001;
        let error = held_failure(&pages, &after).unwrap_err();
        assert!(
            error.starts_with(
                "docs/a-new-page.md: 1001 words in 50 sentences, over the target of 20 words a \
                 sentence"
            ),
            "{error}"
        );
    }

    /// A link the hold can't read as a page under `docs/` is refused, and so are a link to a page
    /// the check leaves out, other than the records page, and a table of contents that links none,
    /// rather than holding fewer pages.
    #[test]
    fn the_hold_refuses_a_contents_it_cannot_read() {
        for link in [
            "https://example.com/page.md",
            "mailto:x.md",
            "C:x.md",
            "research/a-note.md",
            "ROADMAP.md",
            "/abs/page.md",
            "../README.md",
            "format//ork.md",
            "page.html",
            "format/",
        ] {
            let contents = format!("# Summary\n\n[Start here](start-here.md)\n- [Bad]({link})\n");
            let error = held_from(&contents).unwrap_err();
            assert!(error.contains(&format!("`{link}`")), "{link}: {error}");
        }
        for contents in ["", "# Summary\n\nNo links here.\n", "- [Draft]()\n"] {
            let error = held_from(contents).unwrap_err();
            assert!(error.contains("links no page"), "{contents:?}: {error}");
        }
    }

    /// The repository's hold: every page the site's table of contents lists, less the records
    /// page, and the README and the 404 page; each one read, and each one passing.
    #[test]
    fn the_held_pages_pass() {
        let root = crate::root().unwrap();
        let held = held_paths(&root).unwrap();
        assert!(held.contains(&"docs/format/flight-logs.md".to_owned()));
        assert!(held.contains(&"README.md".to_owned()));
        assert!(!held.contains(&"docs/decisions-and-roadmap.md".to_owned()));
        let sim = format!("{HELP}hpr-sim.help");
        assert!(held.contains(&sim) && is_reference(&sim), "{held:?}");
        // The Python package's pages and every crate's front page (M0.14d4).
        assert!(held.contains(&DOCSTRINGS.to_owned()) && is_reference(DOCSTRINGS));
        assert!(held.contains(&PYTHON_README.to_owned()) && !is_reference(PYTHON_README));
        let crates = tracked(&root, &[CRATES_DIR])
            .unwrap()
            .into_iter()
            .filter(|path| {
                path.strip_suffix("/Cargo.toml")
                    .and_then(|rest| rest.strip_prefix(CRATES_DIR))
                    .is_some_and(|name| !name.contains('/'))
            })
            .count();
        let fronts: Vec<&String> = held.iter().filter(|path| is_front_page(path)).collect();
        assert_eq!(fronts.len(), crates, "{fronts:?}");
        assert!(crates >= 18, "{crates}");
        assert!(fronts.iter().all(|path| is_reference(path)));
        assert!(held.contains(&"crates/hpr-validate/src/lib.rs".to_owned()));
        let pages = repository_pages(&root, &held).unwrap();
        assert_eq!(
            pages.iter().filter(|page| page.held).count(),
            held.len(),
            "a held page isn't read"
        );
        assert_eq!(held_failure(&pages, &held), Ok(()));
    }

    /// A report on pages given as paths says what read them, links the guide on the site, and
    /// opens without the site page's lead and trust note.
    #[test]
    fn a_report_on_given_pages_opens_without_the_sites_words() {
        let text = report(&[markdown("# A page\n\nShort words.\n")], Opening::Given);
        assert!(text.contains(&format!("]({GUIDE_URL})")));
        assert!(!text.contains(LEAD) && !text.contains(TRUST_NOTE));
        assert!(!text.contains(&format!("]({GUIDE_VOICE})")));
    }

    /// The report isn't committed (#1495): the site's page is a stub the build fills, listed in
    /// the table of contents, and the report it gets opens with the page's title and links only
    /// what the site can reach from it.
    #[test]
    fn the_site_page_is_a_stub_the_build_fills_with_the_report() {
        let root = crate::root().unwrap();
        assert!(
            tracked(&root, &["validation/reports/voice.md"])
                .unwrap()
                .is_empty(),
            "the voice report is tracked again; the site's build writes it (#1495)"
        );
        let stub = fs::read_to_string(root.join(PAGE)).unwrap();
        assert!(stub.contains(STUB_MARKER), "{PAGE} lost its marker");
        let contents = fs::read_to_string(root.join(CONTENTS)).unwrap();
        let listed = PAGE.strip_prefix("docs/").unwrap();
        assert!(
            contents.contains(&format!("]({listed})")),
            "{CONTENTS} doesn't list {PAGE}"
        );
        let report = site_report(&root).unwrap();
        assert!(report.starts_with("# How the pages read\n"));
        assert!(
            !report.contains("../"),
            "a link the site can't reach from {PAGE}"
        );
        assert!(report.contains(&format!("]({GUIDE_VOICE})")));
        assert!(report.contains(&format!("({DECISIONS_URL}/0285-")));
        assert!(report.contains(&format!("| `{PAGE}` (`held`) |")));
        let headings = |text: &str| -> Vec<String> {
            text.lines()
                .filter_map(|line| line.strip_prefix("## "))
                .map(str::to_owned)
                .collect()
        };
        assert_eq!(headings(&report), SECTIONS);
        assert_eq!(
            headings(&stub),
            SECTIONS,
            "{PAGE}'s sections aren't the report's"
        );
        assert!(report.contains(TRUST_NOTE));
        assert!(report.contains(&format!("\n\n{LEAD}\n\n")));
        assert!(
            stub.contains(&format!("\n\n{LEAD}\n\n")),
            "{PAGE}'s lead isn't the report's"
        );
        assert!(
            stub.contains(TRUST_NOTE),
            "{PAGE}'s trust note isn't the report's"
        );
    }

    /// A help screen as clap lays it out, piped: a long help with every part, and a short help's
    /// option beside its description.
    const HELP_SAMPLE: &str = "Fly a design and print its flight\n\
        \n\
        It reads `.ork` files.\n\
        \n\
        Usage: hpr sim [OPTIONS] <DESIGN>\n\
        \n\
        Commands:\n\
        \x20 list    List the motors, with their figures\n\
        \x20 a-command-name-too-long-for-the-column\n\
        \x20         Fly it the long way\n\
        \x20 help    Print this message\n\
        \n\
        Arguments:\n\
        \x20 <DESIGN>\n\
        \x20         The design to fly\n\
        \n\
        Options:\n\
        \x20     --wind <M_S>\n\
        \x20         A wind at every height, m/s [default: calm]\n\
        \n\
        \x20     --interval <S>\n\
        \x20         The recording's interval, s\n\
        \x20         \n\
        \x20         [default: 0.01]\n\
        \x20         [possible values: a, b]\n\
        \n\
        \x20     --json          Print JSON instead of text [default: auto]\n\
        \x20 -h, --help\n\
        \n\
        Examples:\n\
        \x20 Fly it in a wind:\n\
        \x20     hpr sim my-rocket.ork --wind 4\n\
        \n\
        Guide: https://hpr.fusionspace.co/cli.html#hpr-sim\n";

    #[test]
    fn help_reads_its_prose_not_its_names() {
        let reading = read_help(HELP_SAMPLE);
        let runs: Vec<&str> = reading.runs.iter().map(|run| run.text.trim()).collect();
        let code = format!("{CODE}");
        assert_eq!(
            runs,
            [
                "Fly a design and print its flight",
                &format!("It reads  {code}  files.")[..],
                "List the motors, with their figures",
                "Fly it the long way",
                "Print this message",
                "The design to fly",
                "A wind at every height, m/s",
                "The recording's interval, s",
                "Print JSON instead of text",
                "Fly it in a wind:",
            ]
        );
        assert!(reading.runs.iter().all(|run| run.block == Block::Prose));
        // Each run's marks point at its text in the file.
        for run in &reading.runs {
            let (at, from) = run.marks[0];
            let word = run.text[at..].split_whitespace().next().unwrap();
            if !word.contains(CODE) {
                assert!(HELP_SAMPLE[from..].starts_with(word), "{word}");
            }
        }
    }

    #[test]
    fn help_notes_are_only_clap_s() {
        assert_eq!(
            without_help_notes("A wind, m/s [default: calm]"),
            "A wind, m/s"
        );
        assert_eq!(
            without_help_notes("Its shell [default: zsh] [possible values: zsh, fish]"),
            "Its shell"
        );
        assert_eq!(without_help_notes("[default: 0.01]"), "");
        assert_eq!(without_help_notes("Read [FILE]"), "Read [FILE]");
        assert_eq!(
            without_help_notes("Read it [env: X] twice"),
            "Read it [env: X] twice"
        );
    }

    #[test]
    fn a_long_help_sentence_misses_the_hold() {
        let long = "word ".repeat(30);
        let help = format!("Fly it\n\nOptions:\n      --x\n          {}\n", long.trim());
        let page = page_from("hpr-x.help", &help, read_help(&help), true);
        assert_eq!((page.sentences, page.long), (2, 1));
        assert!(!misses(&page).is_empty());
        let found = long_sentences("hpr-x.help", &help, Format::Help);
        assert_eq!(found.len(), 1);
        assert!(
            found[0].starts_with("hpr-x.help:5: 30 words: "),
            "{found:?}"
        );
    }

    #[test]
    fn a_help_file_is_read_as_help() {
        assert_eq!(
            Format::of(Path::new("tests/help/hpr-sim.help")),
            Format::Help
        );
        assert_eq!(Format::of(Path::new("about.txt")), Format::Markdown);
        assert_eq!(Format::of(Path::new("index.HTML")), Format::Html);
        assert!(EXTENSIONS.contains(&"help"));
    }

    /// A front page is the `//!` lines at the top of `lib.rs`, line for line, read as Markdown up
    /// to the first line of code, past inner attributes as rustdoc reads them; a module's `//!`
    /// further down isn't on it.
    #[test]
    fn a_front_page_is_the_leading_doc_block() {
        let source = "//! The crate, in short.\n//!\n// A comment.\n\n//!     indented code\n\
                      //! `code` and [`Link`].\n#![allow(clippy::foo)]\n//! Read after it.\n\
                      #![allow(\n    clippy::bar, // ] in a comment\n    reason = \"a ] b\",\n)]\n\
                      //! And after this.\npub mod inner {\n    //! Not this.\n}\n";
        let page = front_page(source).unwrap();
        assert_eq!(
            page,
            "The crate, in short.\n\n\n\n    indented code\n`code` and [`Link`].\n\nRead after it.\
             \n\n\n\n\nAnd after this.\n"
        );
        assert_eq!(
            page.lines().count(),
            13,
            "a line of the page is that line of the file"
        );
        assert_eq!(
            front_page("//!No space.\n  //! Indented.\nfn f() {}\n").unwrap(),
            "No space.\nIndented.\n"
        );
        // What rustdoc would show but the check can't read is refused, never skipped.
        for unread in [
            "//! Docs.\n#![doc = include_str!(\"../README.md\")]\n",
            "#![doc= \"Docs.\"]\n",
            "#! [ doc = \"Docs.\"]\n",
            "#![cfg_attr(docsrs, doc = \"Docs.\")]\n",
            "#![cfg_attr(\n    docsrs,\n    doc = include_str!(\"../README.md\")\n)]\n",
            "#![allow(clippy::x, reason = r#\"a \" [ b\"#)]\n//! Docs.\n",
            "#![allow(clippy::x, reason = br\"a [\")]\n",
            "#![cfg(x = '[')]\n",
            "#![allow(\n    clippy::x,\n//! Docs.\n",
            "/*! Docs. */\n",
            "//! Docs.\n/* A note. */\n",
            "#![allow(x)] //! Docs on the attribute's line.\n",
            "#![allow(x /* ] */)]\n//! Docs.\n",
        ] {
            let error = front_page(unread).unwrap_err();
            assert!(error.contains("can't read"), "{unread:?}: {error}");
        }
        for read in [
            "#![doc(html_root_url = \"https://docs.rs\")]\n//! Docs.\n",
            "#![cfg_attr(docsrs, feature(doc_cfg))]\n//! Docs.\n",
            "#![allow(clippy::for_kv_map, reason = \"a \\\" ] b\")]\n//! Docs.\n",
            "#![allow(clippy::branches_sharing_code, clippy::bool_comparison)]\n//! Docs.\n",
            "#![warn(rust_2018_idioms)]\n//! Docs.\n",
        ] {
            assert!(front_page(read).unwrap().contains("Docs."), "{read:?}");
        }
        let read = front_page_from("crates/x/src/lib.rs", source).unwrap();
        assert!(read.reference);
        // Four words, `code` and [`Link`], then the two sentences after the attributes: the
        // indented line is a code block.
        assert_eq!(read.words, 13, "{read:?}");
        let long = long_sentences(
            "lib.rs",
            &front_page(&format!(
                "// x\n//! {}.\nfn f() {{}}\n",
                ["word"; 26].join(" ")
            ))
            .unwrap(),
            Format::Markdown,
        );
        assert_eq!(long.len(), 1, "{long:?}");
        assert!(long[0].starts_with("lib.rs:2: 26 words"), "{long:?}");
        for empty in [
            "",
            "fn f() {}\n//! Too late.\n",
            "//!\n//!\n// A comment.\n",
        ] {
            let error = front_page_from("crates/x/src/lib.rs", empty).unwrap_err();
            assert!(error.contains("no `//!` docs"), "{empty:?}: {error}");
        }
    }

    /// Every crate, one for each `Cargo.toml` directly under `crates/`, has its front page held,
    /// and one without a `src/lib.rs` is refused.
    #[test]
    fn every_crate_has_a_front_page() {
        let files = |paths: &[&str]| {
            paths
                .iter()
                .map(|path| (*path).to_owned())
                .collect::<Vec<_>>()
        };
        let tracked = files(&[
            "crates/b/Cargo.toml",
            "crates/b/src/lib.rs",
            "crates/a/Cargo.toml",
            "crates/a/src/lib.rs",
            "crates/a/src/main.rs",
            "crates/a/fuzz/Cargo.toml",
        ]);
        assert_eq!(
            front_pages_from(&tracked).unwrap(),
            ["crates/a/src/lib.rs", "crates/b/src/lib.rs"]
        );
        let error =
            front_pages_from(&files(&["crates/c/Cargo.toml", "crates/c/src/main.rs"])).unwrap_err();
        assert!(
            error.contains("crates/c has no tracked src/lib.rs"),
            "{error}"
        );
        let none = front_pages_from(&files(&["crates/README.md"])).unwrap_err();
        assert!(none.contains("no crate"), "{none}");
        assert!(is_front_page("crates/hpr-io/src/lib.rs"));
        assert!(!is_front_page("crates/hpr-io/src/ork/lib.rs"));
        assert!(!is_front_page("crates/hpr-io/src/main.rs"));
    }

    #[test]
    fn the_hold_takes_every_help_snapshot_and_refuses_none() {
        let help = vec![format!("{HELP}hpr.help"), format!("{HELP}hpr-sim.help")];
        let held = with_help(vec!["docs/z.md".to_owned(), "README.md".to_owned()], help).unwrap();
        assert_eq!(
            held,
            [
                "README.md".to_owned(),
                format!("{HELP}hpr-sim.help"),
                format!("{HELP}hpr.help"),
                "docs/z.md".to_owned(),
            ]
        );
        let none = with_help(vec!["README.md".to_owned()], Vec::new()).unwrap_err();
        assert!(none.contains("no help snapshot"), "{none}");
    }
}
