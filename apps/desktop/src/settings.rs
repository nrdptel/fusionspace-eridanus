//! What the app remembers between launches: units, theme and the files opened lately. One small
//! JSON file in the system's settings folder for the app. A file that doesn't read is as good as
//! none: the app starts with what a first launch has.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

/// How many files the recent list keeps.
const RECENT: usize = 8;

/// Everything remembered.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Units and theme.
    pub preferences: Preferences,
    /// The files opened lately, the newest first.
    pub recent: Vec<PathBuf>,
}

/// What the user chose for how things look.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    /// The units numbers are shown in.
    pub units: Units,
    /// The colors.
    pub theme: Theme,
}

/// Units to show.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Units {
    /// Meters, kilograms, newtons.
    #[default]
    Metric,
    /// Feet, inches, pounds.
    Us,
}

/// Colors to show.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Whatever the system is set to.
    #[default]
    System,
    /// Dark on light.
    Light,
    /// Light on dark.
    Dark,
    /// For full sun: the strongest contrast.
    Field,
}

impl Theme {
    /// The window's own title bar and menus to go with it.
    pub fn window(self) -> Option<tauri::Theme> {
        match self {
            Self::System => None,
            Self::Light | Self::Field => Some(tauri::Theme::Light),
            Self::Dark => Some(tauri::Theme::Dark),
        }
    }
}

/// A recent file as the page shows it: never the whole path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecentFile {
    /// The file's name.
    pub name: String,
    /// The folder it is in, by its own name.
    pub folder: String,
}

impl Settings {
    /// What the last launch left, or a first launch's.
    pub fn load(app: &AppHandle) -> Self {
        file(app)
            .and_then(|file| std::fs::read(file).ok())
            .map(|bytes| Self::read(&bytes))
            .unwrap_or_default()
    }

    fn read(bytes: &[u8]) -> Self {
        let mut read: Self = serde_json::from_slice(bytes).unwrap_or_default();
        read.recent.truncate(RECENT);
        read
    }

    /// Writes them, beside the old ones first, so a crash halfway leaves the old ones whole. A
    /// disk that refuses costs a remembered choice and nothing else, so it isn't an error to show.
    pub fn save(&self, app: &AppHandle) {
        let Some(file) = file(app) else { return };
        let Ok(text) = serde_json::to_vec_pretty(self) else {
            return;
        };
        let written = file.with_extension("json.new");
        let _ = file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&written, text))
            .and_then(|()| std::fs::rename(&written, &file));
    }

    /// Puts `file` first in the recent list, once. A path that isn't Unicode can't be written as
    /// JSON, and would keep every other choice from being saved, so it isn't remembered.
    pub fn opened(&mut self, file: &Path) {
        if file.to_str().is_none() {
            return;
        }
        self.recent.retain(|recent| recent != file);
        self.recent.insert(0, file.to_owned());
        self.recent.truncate(RECENT);
    }

    /// The recent list as the page shows it.
    pub fn recent_files(&self) -> Vec<RecentFile> {
        self.recent.iter().map(|file| shown(file)).collect()
    }
}

fn shown(file: &Path) -> RecentFile {
    let name = |part: Option<&std::ffi::OsStr>| {
        part.map_or(String::new(), |part| part.to_string_lossy().into_owned())
    };
    RecentFile {
        name: name(file.file_name()),
        folder: name(file.parent().and_then(Path::file_name)),
    }
}

fn file(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|folder| folder.join("settings.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_recent_list_keeps_the_newest_eight_once_each() {
        let mut settings = Settings::default();
        for index in 0..12 {
            settings.opened(Path::new(&format!("/rockets/{index}.ork")));
        }
        settings.opened(Path::new("/rockets/9.ork"));
        let names: Vec<String> = settings
            .recent_files()
            .into_iter()
            .map(|file| file.name)
            .collect();
        assert_eq!(
            names,
            [
                "9.ork", "11.ork", "10.ork", "8.ork", "7.ork", "6.ork", "5.ork", "4.ork"
            ]
        );
        assert!(
            settings
                .recent_files()
                .iter()
                .all(|file| file.folder == "rockets")
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_name_that_isnt_unicode_costs_no_other_setting() {
        use std::os::unix::ffi::OsStrExt;
        let mut settings = Settings::default();
        settings.opened(Path::new("/rockets/one.ork"));
        settings.opened(Path::new(std::ffi::OsStr::from_bytes(b"/rockets/\xff.ork")));
        assert_eq!(settings.recent, [Path::new("/rockets/one.ork")]);
        assert!(serde_json::to_vec(&settings).is_ok());
    }

    #[test]
    fn settings_that_dont_read_are_a_first_launchs() {
        for bytes in [
            &b""[..],
            b"{",
            b"[]",
            b"{\"preferences\":{\"units\":\"cubits\"}}",
        ] {
            assert_eq!(Settings::read(bytes), Settings::default());
        }
        // One from a later version, with more in it, keeps what this one knows.
        let later = br#"{"preferences":{"units":"us","accent":"red"},"window":3}"#;
        assert_eq!(Settings::read(later).preferences.units, Units::Us);
    }
}
