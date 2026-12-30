//! What the page can ask for. Each answer is plain data, or a [`Problem`] to show.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use app_engine::{Design, Drawing, Flown, Launch, Opened, Problem, RangeRun};
use hpr::hpr_analysis::montecarlo::Climb;
use hpr::ranges::ApogeeRanges;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::menu;
use crate::selftest::{Seen, SelfTest};
use crate::settings::{Preferences, RecentFile, Settings};

/// The rocket the app opens to show itself: the guide's Level 1 design.
const EXAMPLE: &[u8] = include_bytes!("../../../validation/fixtures/ork/guides/level-1.ork");
const EXAMPLE_NAME: &str = "level-1.ork";

/// The largest design file read. It bounds the memory a wrong file can ask for.
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

/// The open design, and what is on its way.
#[derive(Debug, Default)]
pub struct Session {
    open: Mutex<Option<(u32, Arc<Design>)>>,
    /// A file named on the command line or dropped on the window, until the page asks for it.
    waiting: Mutex<Option<PathBuf>>,
    /// Which file is wanted: one still being read when another is asked for takes no place.
    asked: AtomicU64,
    /// Which run of scattered flights is wanted: one started under an older number stops.
    run: AtomicU64,
}

impl Session {
    /// A session with `file` to open first, if there is one.
    pub fn waiting_for(file: Option<PathBuf>) -> Self {
        Self {
            waiting: Mutex::new(file),
            ..Self::default()
        }
    }

    /// The open design, if it is still the one the page means.
    fn design(&self, document: u32) -> Result<Arc<Design>, Problem> {
        match &*held(&self.open) {
            Some((id, design)) if *id == document => Ok(Arc::clone(design)),
            _ => Err(stopped()),
        }
    }

    /// The number a file asked for now is known by, until it is kept.
    fn ask(&self) -> u64 {
        self.asked.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// `problem` with the file asked for as `mine`, if that is still the file wanted.
    fn or_stopped(&self, mine: u64, problem: Problem) -> Problem {
        if self.asked.load(Ordering::Relaxed) == mine {
            problem
        } else {
            stopped()
        }
    }

    /// Takes `design`, asked for as `mine`, as the open one, and gives its number. It is refused,
    /// and the open one stays, if another file was asked for since.
    fn keep(&self, mine: u64, design: Design) -> Result<u32, Problem> {
        let mut open = held(&self.open);
        if self.asked.load(Ordering::Relaxed) != mine {
            return Err(stopped());
        }
        self.run.fetch_add(1, Ordering::Relaxed);
        let id = open.as_ref().map_or(1, |(id, _)| id.wrapping_add(1));
        *open = Some((id, Arc::new(design)));
        Ok(id)
    }
}

/// A lock whose last holder panicked still holds whole values here: each is set in one move.
fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What an answer nobody waits for any more says. The page drops it.
fn stopped() -> Problem {
    Problem::new("Stopped", "another design or flight took its place", "")
}

/// What the page needs before it draws anything.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Start {
    version: &'static str,
    preferences: Preferences,
    recent: Vec<RecentFile>,
    launch: Launch,
    /// Whether a file named on the command line is waiting to be opened.
    waiting: bool,
    self_test: bool,
}

/// An open file, by the number its later questions carry.
#[derive(Debug, Serialize)]
pub struct Document {
    id: u32,
    opened: Opened,
    recent: Vec<RecentFile>,
}

/// Where a design comes from. The page names no path.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "from", rename_all = "snake_case")]
pub enum Source {
    /// The system's open dialog.
    Dialog,
    /// The recent list, by its place in it and the name shown there.
    Recent {
        /// Its place.
        index: usize,
        /// The name the page showed.
        name: String,
    },
    /// The file dropped on the window or named on the command line.
    Waiting,
    /// The built-in rocket.
    Example,
}

#[tauri::command]
pub fn start(
    settings: State<'_, Mutex<Settings>>,
    session: State<'_, Session>,
    self_test: State<'_, Option<SelfTest>>,
) -> Start {
    let settings = held(&settings);
    Start {
        version: env!("CARGO_PKG_VERSION"),
        preferences: settings.preferences,
        recent: settings.recent_files(),
        launch: Launch::default(),
        waiting: held(&session.waiting).is_some(),
        self_test: self_test.is_some(),
    }
}

/// Opens a design. `None` when the dialog was closed without a choice. A file that doesn't open
/// leaves the one before it open.
#[tauri::command]
pub async fn open(app: AppHandle, source: Source) -> Result<Option<Document>, Problem> {
    working(move || {
        let path = match source {
            Source::Example => None,
            Source::Dialog => match picked(&app) {
                Some(path) => Some(path),
                None => return Ok(None),
            },
            Source::Waiting => match held(&app.state::<Session>().waiting).take() {
                Some(path) => Some(path),
                None => return Ok(None),
            },
            Source::Recent { index, name } => {
                let settings = app.state::<Mutex<Settings>>();
                let path = held(&settings).recent.get(index).cloned();
                // By the name as the page was given it: `file_name` below.
                match path.filter(|path| file_name(path) == name) {
                    Some(path) => Some(path),
                    None => {
                        return Err(Problem::new(
                            format!("Can’t open {name}"),
                            "The list of recent files has changed",
                            "Choose it with Open… instead.",
                        ));
                    }
                }
            }
        };
        // Counted once the file is known, so that a dialog left standing holds up nothing.
        let mine = app.state::<Session>().ask();
        let read = match &path {
            Some(path) => read(path),
            None => Design::open(EXAMPLE_NAME, EXAMPLE),
        };
        // What is wrong with a file nobody waits for any more is nobody's news.
        let design = read.map_err(|problem| app.state::<Session>().or_stopped(mine, problem))?;
        let opened = design.opened().clone();
        let id = app.state::<Session>().keep(mine, design)?;
        let state = app.state::<Mutex<Settings>>();
        let settings = {
            let mut settings = held(&state);
            if let Some(path) = &path {
                settings.opened(path);
                if app.state::<Option<SelfTest>>().is_none() {
                    settings.save(&app);
                }
            }
            settings.clone()
        };
        if path.is_some() {
            // Out of the lock: building a menu waits for the window's thread, which may be waiting
            // for the settings. The menus are only a second way to the recent files, so one that
            // isn't built is no reason to stop.
            let _ = menu::set(&app, &settings);
        }
        Ok(Some(Document {
            id,
            opened,
            recent: settings.recent_files(),
        }))
    })
    .await
}

/// The file the user picks.
fn picked(app: &AppHandle) -> Option<PathBuf> {
    let mut dialog = app
        .dialog()
        .file()
        .set_title("Open a rocket design")
        .add_filter("Rocket designs", &["ork", "hpr", "hprz"]);
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    dialog.blocking_pick_file()?.into_path().ok()
}

/// A file's name without its folder, as the page shows it.
pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or(String::new(), |name| name.to_string_lossy().into_owned())
}

fn read(path: &Path) -> Result<Design, Problem> {
    let name = file_name(path);
    let cant = |why: &str, fix: &str| Problem::new(format!("Can’t open {name}"), why, fix);
    let size = std::fs::metadata(path).and_then(|about| {
        if about.is_file() {
            Ok(about.len())
        } else {
            Err(std::io::ErrorKind::IsADirectory.into())
        }
    });
    match size {
        Ok(size) if size > MAX_FILE_BYTES => {
            return Err(cant(
                "It is over 64 MB, which no rocket design is",
                "Check that it is the file you meant.",
            ));
        }
        Ok(_) => {}
        Err(error) => {
            return Err(cant(
                &reason(&error),
                "Check that it is still there, then open it again.",
            ));
        }
    }
    let bytes = std::fs::read(path).map_err(|error| {
        cant(
            &reason(&error),
            "Check that it is still there, then open it again.",
        )
    })?;
    Design::open(&name, &bytes)
}

/// Why the system wouldn't read a file, in plain words.
fn reason(error: &std::io::Error) -> String {
    use std::io::ErrorKind;
    match error.kind() {
        ErrorKind::NotFound => "It has been moved, renamed or deleted".to_owned(),
        ErrorKind::PermissionDenied => "The system won’t let the app read it".to_owned(),
        ErrorKind::IsADirectory => "It is a folder, not a file".to_owned(),
        _ => format!("The system couldn’t read it ({error})"),
    }
}

/// The open design to draw, in a configuration or without its motors.
#[tauri::command]
pub async fn drawing(
    app: AppHandle,
    document: u32,
    configuration: Option<String>,
) -> Result<Drawing, Problem> {
    working(move || {
        app.state::<Session>()
            .design(document)?
            .drawing(configuration.as_deref())
    })
    .await
}

/// Flies the open design.
#[tauri::command]
pub async fn fly(
    app: AppHandle,
    document: u32,
    configuration: String,
    launch: Launch,
) -> Result<Flown, Problem> {
    working(move || {
        app.state::<Session>()
            .design(document)?
            .fly(&configuration, launch)
    })
    .await
}

/// Flies the scattered flights on every core and gives the apogee's ranges, telling `progress` how
/// many are done. A later call, another design or [`stop_ranges`] ends it.
#[tauri::command]
pub async fn ranges(
    app: AppHandle,
    document: u32,
    configuration: String,
    launch: Launch,
    progress: Channel<u64>,
) -> Result<ApogeeRanges, Problem> {
    working(move || {
        let session = app.state::<Session>();
        let design = session.design(document)?;
        let mine = session.run.fetch_add(1, Ordering::Relaxed) + 1;
        let wanted = || session.run.load(Ordering::Relaxed) == mine;
        let run = design.range_run(&configuration, launch)?;
        let done = Mutex::new(0_u64);
        let climbs: Option<Vec<Option<Climb>>> = (0..RangeRun::FLIGHTS)
            .into_par_iter()
            .map(|index| {
                // The outer `None` stops the run; the inner is a flight that failed.
                wanted().then(|| {
                    let climb = run.climb(index);
                    // Counted and told under one lock, so the counts arrive in order.
                    let mut count = held(&done);
                    *count += 1;
                    if count.is_multiple_of(50) {
                        // Progress nobody hears is no reason to stop.
                        let _ = progress.send(*count);
                    }
                    climb
                })
            })
            .collect();
        climbs
            .map(|climbs| RangeRun::ranges(&climbs))
            .ok_or_else(stopped)
    })
    .await
}

/// Ends the scattered flights.
#[tauri::command]
pub fn stop_ranges(session: State<'_, Session>) {
    session.run.fetch_add(1, Ordering::Relaxed);
}

/// Remembers the units and the theme, and sets the window and its menus to match.
#[tauri::command]
pub fn save_preferences(
    app: AppHandle,
    settings: State<'_, Mutex<Settings>>,
    self_test: State<'_, Option<SelfTest>>,
    preferences: Preferences,
) {
    let settings = {
        let mut settings = held(&settings);
        settings.preferences = preferences;
        if self_test.is_none() {
            settings.save(&app);
        }
        settings.clone()
    };
    // The page has changed already: a title bar that doesn't follow is no reason to stop.
    let _ = menu::set(&app, &settings);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_theme(preferences.theme.window());
    }
}

/// Ends the self-test with what the page saw. Does nothing in a window a person is using.
#[tauri::command]
pub fn self_test_done(app: AppHandle, self_test: State<'_, Option<SelfTest>>, seen: Seen) {
    if let Some(test) = self_test.inner() {
        test.finish(&app, Some(&seen), Vec::new());
    }
}

/// Drops the self-test's next file on the window, and says whether there was one. It goes the way a
/// user's does: the shell holds the path, and the page is told only that something was dropped.
#[tauri::command]
pub fn self_test_drop(app: AppHandle, self_test: State<'_, Option<SelfTest>>) -> bool {
    let Some(file) = self_test.inner().as_ref().and_then(SelfTest::next_file) else {
        return false;
    };
    dropped(&app, Some(file));
    true
}

/// Holds `file` for the page and tells it so.
fn dropped(app: &AppHandle, file: Option<PathBuf>) {
    *held(&app.state::<Session>().waiting) = file;
    // A page that isn't listening yet asks for a waiting file when it starts.
    let _ = app.emit("drag", "dropped");
}

/// A file dragged over the window: the page shows where to drop it, and opens it once dropped.
pub fn dragged(app: &AppHandle, event: &DragDropEvent) {
    let over = match event {
        DragDropEvent::Enter { .. } => "over",
        DragDropEvent::Drop { paths, .. } => {
            // One at a time: the first, as the system orders them.
            return dropped(app, paths.first().cloned());
        }
        DragDropEvent::Leave => "left",
        _ => return,
    };
    let _ = app.emit("drag", over);
}

/// Runs `work` off the window's thread. A panic in the engine is an error on screen, not the end of
/// the program.
async fn working<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, Problem> + Send + 'static,
) -> Result<T, Problem> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or_else(|_| {
            Err(Problem::new(
                "The engine stopped",
                "It hit a fault of its own on this design",
                "Your file is unchanged. Please report it, with the design if you can share it.",
            ))
        })
}

#[cfg(test)]
#[allow(clippy::panic_in_result_fn, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    /// Two files asked for, the first of them slow to read: the second stays open, whichever comes
    /// back last, and an answer about a design that was replaced is refused.
    #[test]
    fn the_file_asked_for_last_is_the_one_kept() -> Result<(), Problem> {
        let session = Session::default();
        let example = || Design::open(EXAMPLE_NAME, EXAMPLE);
        let first = session.ask();
        let kept = session.keep(first, example()?)?;
        assert!(session.design(kept).is_ok());

        let slow = session.ask();
        let last = session.ask();
        let second = session.keep(last, example()?)?;
        assert_ne!(second, kept);
        // A file kept stops the range of the one before it, and a file refused leaves it running.
        let run = || session.run.load(Ordering::Relaxed);
        assert_eq!(run(), 2);
        assert_eq!(session.keep(slow, example()?), Err(stopped()));
        // Nor is anything said of a file that was given up and then didn't open.
        let damaged = || Problem::new("Can’t open it", "It is cut short", "Save it again.");
        assert_eq!(session.or_stopped(slow, damaged()), stopped());
        assert_eq!(session.or_stopped(last, damaged()), damaged());
        assert_eq!(run(), 2);
        assert!(session.design(second).is_ok());
        assert_eq!(session.design(kept).err(), Some(stopped()));
        Ok(())
    }
}
