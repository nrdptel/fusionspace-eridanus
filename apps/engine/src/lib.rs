//! What the FusionSpace HPR app asks of the engine: open a design file, draw it, fly it, and say
//! how far to trust the answer.
//!
//! The desktop shell calls this crate as native code and the web build calls it compiled to
//! WebAssembly (`apps/engine-web`), so the interface sees one engine whichever way it runs
//! (ADR-456 decision 3). It does no I/O: bytes come in, plain data goes out, and the types the
//! interface reads are written from these (`cargo run -p fusionspace-app-engine --example schema`).
//!
//! > **How far to trust it.** This crate adds no physics. A flight is
//! > [`hpr::request`]'s, the ranges are [`hpr::ranges`]'s, and `tests/parity.rs` holds both to what
//! > `hpr sim` prints for the same file, to the last digit. What those numbers are worth is on the
//! > guide's [Accuracy](https://hpr.fusionspace.co/accuracy.html) page.

mod drawing;
mod flight;
mod open;
mod stored;

pub use drawing::{Drawing, DrawnPart, Fact, FinDrawing, Place, Post, Quantity, Shape, Turned};
pub use flight::{Caliber, Flown, Launch, RangeRun};
pub use hpr::hpr_analysis::montecarlo::Climb;
pub use open::{Choice, Design, FileFormat, FileNote, NoteKind, Opened};
pub use stored::OwnLaunch;

use schemars::JsonSchema;
use serde::Serialize;

/// Why something couldn't be done, in the three parts every message of the app has: what happened,
/// why, and what to do about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Problem {
    /// What happened, naming the file or the thing as the user knows it.
    pub what: String,
    /// Why, in the engine's words.
    pub why: String,
    /// What to do about it.
    pub fix: String,
}

impl Problem {
    /// A problem in its three parts.
    pub fn new(what: impl Into<String>, why: impl Into<String>, fix: impl Into<String>) -> Self {
        Self {
            what: what.into(),
            why: why.into(),
            fix: fix.into(),
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}. {}", self.what, self.why, self.fix)
    }
}

impl std::error::Error for Problem {}

/// `text` with every control character shown as `?`, as `hpr` prints a name from a file: a name
/// can't break a line or hide part of itself. One past 1,000 characters ends in `…`.
fn printable(text: &str) -> String {
    within(text, 1_000)
}

/// A name from a file, as [`printable`], and no longer than the window has room for: one of
/// thousands of characters would push everything else out of it.
fn named(text: &str) -> String {
    within(text, 120)
}

fn within(text: &str, most: usize) -> String {
    let text = text.trim();
    let shown = text.chars().map(|c| if c.is_control() { '?' } else { c });
    if text.chars().nth(most).is_none() {
        shown.collect()
    } else {
        shown.take(most - 1).chain(['…']).collect()
    }
}
