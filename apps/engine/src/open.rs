//! A design file's bytes turned into a design the app can show and fly.

use hpr::hpr_format::{DesignFile, FormatError, container, read_json};
use hpr::hpr_io::ork::{MotorConfiguration, WarningKind};
use hpr::hpr_motor::Delay;
use schemars::JsonSchema;
use serde::Serialize;

use crate::{Problem, named, printable};

/// An open design. It is never half there: a file that doesn't read gives a [`Problem`] and no
/// design, and the one open before stays as it was.
#[derive(Debug, Clone)]
pub struct Design {
    file: DesignFile,
    opened: Opened,
}

/// What the app shows of a file as soon as it is read, before anything flies.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Opened {
    /// The design's own name, or the file's where it has none.
    pub name: String,
    /// The file's name, without its folder.
    pub file_name: String,
    /// The format it was read as.
    pub format: FileFormat,
    /// Its motor configurations, in the file's order.
    pub choices: Vec<Choice>,
    /// The configuration to show first, by its id: the file's own choice, else the first that
    /// flies, else the first. `None` for a design with no motor.
    pub first: Option<String>,
    /// What the reader left out or found unusual, in the file's order.
    pub notes: Vec<FileNote>,
}

/// A design file's format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileFormat {
    /// OpenRocket's `.ork`.
    Ork,
    /// An HPR design as text, `.hpr`.
    Hpr,
    /// An HPR design with its attachments, `.hprz`.
    Hprz,
}

/// One motor configuration to choose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Choice {
    /// Its id in the file.
    pub id: String,
    /// Its name, or its motors where the file gives it none: `H170M-10`.
    pub label: String,
    /// Why it doesn't fly here, where it doesn't.
    pub refused: Option<String>,
}

/// Something the reader left out or found unusual.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct FileNote {
    /// Where in the file.
    pub at: String,
    /// Whether anything was lost.
    pub kind: NoteKind,
    /// What was read, and how.
    pub message: String,
}

/// How much a [`FileNote`] matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum NoteKind {
    /// A whole part of the file was left out.
    Skipped,
    /// A value was left out.
    Dropped,
    /// Something unusual was read as it stands.
    Unusual,
}

impl Design {
    /// Reads the design in `bytes`, the contents of the file `file_name`. The extension says which
    /// format it is, as it does for `hpr`.
    ///
    /// # Errors
    ///
    /// A [`Problem`] for a file of another kind, a damaged one, or one from a newer version.
    pub fn open(file_name: &str, bytes: &[u8]) -> Result<Self, Problem> {
        // Shown by its own name alone, whichever way the system writes a folder.
        let file_name = file_name.rsplit(['/', '\\']).next().unwrap_or(file_name);
        let extension = file_name
            .rsplit_once('.')
            .map(|(_, extension)| extension.trim().to_ascii_lowercase());
        let file_name = named(file_name);
        let cant = |why: String, fix: &str| {
            Problem::new(format!("Can’t open {file_name}"), sentence(&why), fix)
        };
        let (file, format, notes) = match extension.as_deref() {
            Some("ork") => {
                let read = DesignFile::from_ork(bytes).map_err(|error| {
                    cant(
                        error.to_string(),
                        "Open it in OpenRocket and save it again, then open the new copy here. If \
                         OpenRocket can’t open it either, the file is damaged: go back to an \
                         earlier copy.",
                    )
                })?;
                let notes = read
                    .warnings
                    .into_iter()
                    .map(|warning| FileNote {
                        at: printable(&warning.at),
                        kind: match warning.kind {
                            WarningKind::Skipped => NoteKind::Skipped,
                            WarningKind::Dropped => NoteKind::Dropped,
                            // `WarningKind` can gain members; each is at least unusual.
                            _ => NoteKind::Unusual,
                        },
                        message: printable(&warning.message),
                    })
                    .collect();
                (read.value, FileFormat::Ork, notes)
            }
            Some("hpr") => {
                let text = std::str::from_utf8(bytes).map_err(|_| {
                    cant(
                        "it isn’t text, and an .hpr file is".to_owned(),
                        "Go back to an earlier copy, or to the file it was converted from.",
                    )
                })?;
                let read = read_json(text).map_err(|e| cant(e.to_string(), fix_for(&e)))?;
                (read.value, FileFormat::Hpr, Vec::new())
            }
            Some("hprz") => {
                let read = container::read(bytes).map_err(|e| cant(e.to_string(), fix_for(&e)))?;
                (read.value.design, FileFormat::Hprz, Vec::new())
            }
            _ => {
                return Err(cant(
                    "the app opens OpenRocket’s .ork files and HPR’s own .hpr and .hprz files"
                        .to_owned(),
                    "If another program made it, open it in OpenRocket and save it as .ork.",
                ));
            }
        };
        let choices: Vec<Choice> = file.motors.configurations.iter().map(choice).collect();
        let first = file
            .motors
            .default_configuration()
            .map(|configuration| configuration.id.clone())
            .or_else(|| {
                let flies = choices.iter().find(|choice| choice.refused.is_none());
                flies.or(choices.first()).map(|choice| choice.id.clone())
            });
        let name = match named(&file.rocket.name) {
            name if name.is_empty() => file_name.clone(),
            name => name,
        };
        Ok(Self {
            opened: Opened {
                name,
                file_name,
                format,
                choices,
                first,
                notes,
            },
            file,
        })
    }

    /// What the app shows of it.
    #[must_use]
    pub fn opened(&self) -> &Opened {
        &self.opened
    }

    /// The design as the library holds it.
    #[must_use]
    pub fn file(&self) -> &DesignFile {
        &self.file
    }
}

/// `why`, the engine's words, as the start of a sentence with no full stop.
pub(crate) fn sentence(why: &str) -> String {
    let why = printable(why);
    let why = why.trim_end_matches('.');
    let mut letters = why.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// What to do about an HPR design that doesn't read.
fn fix_for(error: &FormatError) -> &'static str {
    match error {
        FormatError::Unsupported {
            found, supported, ..
        } if found > supported => {
            "A newer version of the app wrote it. Update this one to open it."
        }
        FormatError::Unsupported { .. } => {
            "It is from a version too old for this one to read. Convert it with a version in \
             between first."
        }
        _ => "Go back to an earlier copy, or to the file it was converted from.",
    }
}

fn choice(configuration: &MotorConfiguration) -> Choice {
    let refused = if let Some(left_out) = &configuration.left_out {
        Some(sentence(&left_out.message))
    } else {
        configuration.staging.is_some().then(|| {
            "The app doesn’t fly a rocket that comes apart in flight yet. Try it in `hpr sim`"
                .to_owned()
        })
    };
    Choice {
        id: configuration.id.clone(),
        label: label(configuration),
        refused,
    }
}

/// A configuration's name, or its motors with their delays where the file gives it none.
fn label(configuration: &MotorConfiguration) -> String {
    let name = named(&configuration.name);
    // OpenRocket's own default name is a template that stands for the motors.
    if !name.is_empty() && name != "[{motors}]" {
        return name;
    }
    let mut motors: Vec<(String, usize)> = Vec::new();
    for motor in &configuration.motors {
        let designation = named(&motor.designation);
        let written = match motor.delay {
            _ if designation.contains('-') => designation,
            Some(Delay::Seconds(s)) => format!("{designation}-{s}"),
            Some(Delay::Plugged) => format!("{designation}-P"),
            Some(Delay::ZeroOrPlugged) => format!("{designation}-0"),
            _ => designation,
        };
        match motors.iter_mut().find(|(seen, _)| *seen == written) {
            Some((_, count)) => *count += 1,
            None => motors.push((written, 1)),
        }
    }
    if motors.is_empty() {
        return "No motor".to_owned();
    }
    motors
        .into_iter()
        .map(|(motor, count)| match count {
            1 => motor,
            count => format!("{count} × {motor}"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}
