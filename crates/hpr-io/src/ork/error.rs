//! Why a `.ork` file could not be read at all.

use hpr_core::xml::CROWDED;
use thiserror::Error;

/// A `.ork` file that could not be opened or whose design document could not be parsed.
///
/// A reader that *can* go on raises a [`Warning`](super::Warning) instead: only the faults listed
/// here stop the read, and each one leaves nothing useful behind.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum OrkError {
    /// The bytes start with neither a zip signature, a gzip signature, nor XML.
    #[error("not a .ork file: it begins with {head}, which is neither zip, gzip nor XML")]
    UnknownContainer {
        /// The first bytes, printed as hex, to say what was seen instead.
        head: String,
    },
    /// The zip container could not be read.
    #[error("the zip container could not be read: {reason}")]
    Zip {
        /// What the zip reader said.
        reason: String,
    },
    /// The gzip stream could not be decompressed.
    #[error("the gzip stream could not be decompressed: {reason}")]
    Gzip {
        /// What the decompressor said.
        reason: String,
    },
    /// The zip container holds no entry that could be the design document.
    #[error("the zip container holds no design document (no `rocket.ork`, `.ork` or `.xml` entry)")]
    NoDesign,
    /// The design document is not UTF-8. OpenRocket writes UTF-8 and declares it.
    #[error("the design document is not UTF-8")]
    NotUtf8,
    /// The design document is not well-formed XML.
    #[error("the design document is not XML: {reason}")]
    Xml {
        /// What the XML parser said.
        reason: String,
    },
    /// The document's root element is not `<openrocket>`.
    #[error("the design document's root element is `{root}`, not `openrocket`")]
    NotOpenRocket {
        /// The root element's name.
        root: String,
    },
    /// The container decompresses to more than
    /// [`MAX_UNPACKED_BYTES`](super::container::MAX_UNPACKED_BYTES).
    #[error("the file decompresses to more than the {limit}-byte limit")]
    TooBig {
        /// The limit that was passed.
        limit: u64,
    },
    /// The document nests deeper than [`MAX_DEPTH`](super::MAX_DEPTH).
    #[error("elements nest {depth} deep, past the limit of {limit}")]
    TooDeep {
        /// The limit that was passed.
        limit: usize,
        /// How deep the document nests.
        depth: usize,
    },
    /// The document's tags hold too many attributes or namespaces to check in reasonable time
    /// ([`hpr_core::xml::crowded_tag`]).
    #[error("the tag on line {line} {CROWDED}")]
    CrowdedTag {
        /// The line of the tag that passes the bound, from 1.
        line: usize,
    },
    /// The document holds more elements and pieces of text than
    /// [`MAX_NODES`](super::document::MAX_NODES).
    #[error(
        "the design document holds more than {limit} elements and pieces of text, and most of a \
         large design's are its stored flights: delete simulations, or their stored data, in \
         OpenRocket and save it again"
    )]
    TooManyNodes {
        /// The limit that was passed.
        limit: usize,
    },
    /// A name or word of the document is longer than any file gives it: a path of element names
    /// past [`MAX_PATH_BYTES`](super::document::MAX_PATH_BYTES), or an id or an event past
    /// [`MAX_WORD_BYTES`](super::document::MAX_WORD_BYTES).
    #[error("the design document has {bytes} bytes in one {what}, past the limit of {limit}")]
    TooLong {
        /// What is too long: `configid`, `id`, `ignitionevent`, `deployevent`, `separationevent`,
        /// or `path of element names`.
        what: &'static str,
        /// The limit that was passed.
        limit: usize,
        /// How long it is.
        bytes: usize,
    },
    /// The design keeps more of its source file than a `.ork` is written with
    /// ([`MAX_KEPT`](super::extensions::MAX_KEPT)).
    #[error(
        "it keeps {count} elements, attributes and pieces of text of its source file that HPR Sim \
         doesn't read, past the limit of {limit}"
    )]
    TooManyKept {
        /// The limit that was passed.
        limit: usize,
        /// How many the design keeps.
        count: usize,
    },
    /// The design holds more components than [`MAX_COMPONENTS`](hpr_design::tree::MAX_COMPONENTS),
    /// counting every element inside a `<subcomponents>`, its stages too.
    #[error("the design holds {count} components and stages, past the limit of {limit}")]
    TooManyComponents {
        /// The limit that was passed.
        limit: usize,
        /// How many components the document holds.
        count: usize,
    },
    /// The root element carries no `version` attribute, or one that is not `major.minor`.
    #[error("the schema version `{text}` is not `major.minor`")]
    Version {
        /// The attribute as written, or the empty string when it is missing.
        text: String,
    },
}
