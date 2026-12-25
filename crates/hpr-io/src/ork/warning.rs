//! What a reader accepted but wants to say out loud.

use serde::{Deserialize, Serialize};

/// Something the reader accepted and flagged, rather than failing over.
///
/// The roadmap asks the `.ork` importer for "graceful warnings instead of failures": a real design
/// written by an older OpenRocket, or by another program, should still open. Every departure from
/// what the file format documents is reported here, with the place in the file it happened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Warning {
    /// Where it happened: a zip entry name, or a slash-separated path of element names from the
    /// root, such as `openrocket/rocket/subcomponents/nosecone`.
    pub at: String,
    /// Whether anything was lost.
    pub kind: WarningKind,
    /// What was read, and how.
    pub message: String,
}

/// How serious a [`Warning`] is.
///
/// The same three levels `hpr_motor::WarningKind` uses for `.eng` and `.rse` files. The two enums
/// are kept apart because their readers report different places (a line number there, a path into
/// an archive or an element tree here) and because `hpr-io` does not otherwise need `hpr-motor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum WarningKind {
    /// A whole part of the file was left out of the result, such as an archive entry compressed
    /// by a method this reader does not implement.
    Skipped,
    /// A value was left out.
    Dropped,
    /// Something unusual was read as it stands, such as a schema version newer than any documented.
    Unusual,
}

/// The most characters a warning's message runs to, and its place; a longer one is cut there and ends in `…`.
///
/// A message quotes what the file wrote, which can be megabytes of text, and the reason a design
/// isn't flown repeats one in every configuration. The longest a design at hand raises is 657.
pub const MAX_MESSAGE_CHARS: usize = 2_000;

/// `text`, or its first `most` characters and a `…` when it has more.
pub(crate) fn shortened(text: String, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((cut, _)) => format!("{}…", &text[..cut]),
        None => text,
    }
}

impl Warning {
    /// Records a warning at `at`, that and its message each at most [`MAX_MESSAGE_CHARS`] long.
    pub(crate) fn new(
        at: impl Into<String>,
        kind: WarningKind,
        message: impl Into<String>,
    ) -> Self {
        Self {
            at: shortened(at.into(), MAX_MESSAGE_CHARS),
            kind,
            message: shortened(message.into(), MAX_MESSAGE_CHARS),
        }
    }
}

/// A value read from a `.ork` file and the warnings its reader raised, in the order they arose.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Imported<T> {
    /// The value read.
    pub value: T,
    /// The warnings, in file order.
    pub warnings: Vec<Warning>,
}

impl<T> Imported<T> {
    /// Wraps a value with no warnings.
    pub(crate) fn clean(value: T) -> Self {
        Self {
            value,
            warnings: Vec::new(),
        }
    }

    /// Counts the warnings of one kind.
    pub fn count(&self, kind: WarningKind) -> usize {
        self.warnings.iter().filter(|w| w.kind == kind).count()
    }
}

/// What follows "it was left out" for a value that isn't the number, count or flag its tag
/// holds: the reader goes on as if the tag weren't there, and what a missing tag means applies.
pub(crate) const AS_IF_NOT_GIVEN: &str = "as if the file didn't give it";

/// What follows a thrust curve left out: where the motor's curve comes from instead
/// (`super::motors`: a supplied curve, then the bundled catalog's; a configuration none is found
/// for isn't flown).
pub(crate) const ANOTHER_CURVE: &str =
    "the motor flies another curve if one is found, or its configuration isn't flown";
