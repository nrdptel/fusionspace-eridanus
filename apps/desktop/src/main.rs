//! The FusionSpace HPR desktop app: one window, its native menus and dialogs, and the engine behind
//! a few commands (ADR-456).
//!
//! The page never names a file. A design comes from the system's dialog, a drop on the window, the
//! recent list or the command line, each of which this side holds as a path, so a page that went
//! wrong could still read nothing the user hadn't picked.
//!
//! `--self-test REPORT.json [FILE...]` opens the built-in example in the real window, checks that it
//! drew and flew, drops each file on the window in turn, writes what it saw and exits 0 or 1. CI runs it on the built program on each system.

// No console window beside the app on Windows, in what ships.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod menu;
mod selftest;
mod settings;

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

use tauri::{Emitter, LogicalSize, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use commands::Session;
use selftest::SelfTest;
use settings::Settings;

/// The page's size in a new window, in logical pixels.
const PAGE: LogicalSize<f64> = LogicalSize::new(1440.0, 900.0);
/// The smallest page a window can be drawn down to, in logical pixels.
const LEAST: LogicalSize<f64> = LogicalSize::new(640.0, 480.0);
/// Room left for what a system draws around the page: a title bar above, and edges at the sides.
const FRAME: LogicalSize<f64> = LogicalSize::new(16.0, 40.0);

/// Whether a new window fits whole in `room`, which is the screen without its menu bar, taskbar or
/// dock.
fn has_room(room: LogicalSize<f64>) -> bool {
    room.width >= PAGE.width + FRAME.width && room.height >= PAGE.height + FRAME.height
}

/// The page's size in a new window that fits whole in `room`: [`PAGE`], or what there is room for.
/// A window that opens maximized is put back to this size, so it too must keep its title bar and its
/// foot on the screen.
fn page_in(room: LogicalSize<f64>) -> LogicalSize<f64> {
    LogicalSize::new(
        PAGE.width.min(room.width - FRAME.width).max(LEAST.width),
        PAGE.height
            .min(room.height - FRAME.height)
            .max(LEAST.height),
    )
}

/// When the program started, for the self-test's report.
struct Started(Instant);

fn main() {
    let started = Started(Instant::now());
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    let self_test = first
        .as_ref()
        .filter(|arg| *arg == "--self-test")
        .and_then(|_| args.next())
        .map(|report| SelfTest::new(PathBuf::from(report), args.map(PathBuf::from).collect()));
    // A design named on the command line, as a system hands over one opened with the app.
    let named = first
        .filter(|arg| !arg.to_string_lossy().starts_with('-'))
        // Whole, since the recent list outlives the folder the program was started in.
        .map(|arg| std::path::absolute(&arg).unwrap_or_else(|_| PathBuf::from(arg)));

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(started)
        .manage(Session::waiting_for(named))
        .manage(self_test)
        .invoke_handler(tauri::generate_handler![
            commands::start,
            commands::open,
            commands::drawing,
            commands::fly,
            commands::ranges,
            commands::stop_ranges,
            commands::save_preferences,
            commands::self_test_drop,
            commands::self_test_done,
        ])
        .on_menu_event(|app, event| {
            // The page does what the menu says, so a menu item and a button are one action. A page
            // that isn't listening yet has nothing to act on.
            let _ = app.emit("menu", event.id().as_ref());
        })
        .on_window_event(|window, event| {
            if let WindowEvent::DragDrop(drag) = event {
                commands::dragged(window.app_handle(), drag);
            }
        })
        .setup(|app| {
            let handle = app.handle();
            let settings = match app.state::<Option<SelfTest>>().inner() {
                // The self-test starts as a first launch does, and leaves nothing behind.
                Some(_) => Settings::default(),
                None => Settings::load(handle),
            };
            menu::set(handle, &settings)?;
            let theme = settings.preferences.theme;
            // Before the window: its page asks for them as soon as it runs.
            app.manage(Mutex::new(settings));
            // A screen without room for the size asked for gets a window that fits it. Asked before
            // the window is made.
            let room = app
                .primary_monitor()?
                .map(|screen| screen.work_area().size.to_logical(screen.scale_factor()));
            let small = room.is_some_and(|room| !has_room(room));
            let page = room.map_or(PAGE, page_in);
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("FusionSpace HPR")
                .inner_size(page.width, page.height)
                .min_inner_size(LEAST.width, LEAST.height)
                .maximized(small)
                // Where the system would put it, its foot could still be under a taskbar.
                .center()
                .theme(theme.window())
                .build()?;
            if let Some(test) = app.state::<Option<SelfTest>>().inner() {
                test.watch(handle.clone());
            }
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(error) = app {
        #[allow(clippy::print_stderr, reason = "there is no window to say it in")]
        {
            eprintln!("FusionSpace HPR couldn't open its window: {error}");
        }
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_a_taskbar_would_cover_is_not_opened_at_its_full_size() {
        assert!(has_room(LogicalSize::new(1920.0, 1032.0)));
        // A 1440 by 900 screen with a 48-pixel taskbar, and one with room for the page alone.
        assert!(!has_room(LogicalSize::new(1440.0, 852.0)));
        assert!(!has_room(PAGE));
        assert!(!has_room(LogicalSize::new(1456.0, 939.0)));
        assert!(has_room(LogicalSize::new(1456.0, 940.0)));
    }

    #[test]
    fn a_window_put_back_from_maximized_is_whole_on_its_screen() {
        // A 1440 by 900 screen with a taskbar, and a 1920 by 1080 one at 150%.
        for room in [(1440.0, 852.0), (1280.0, 672.0), (1920.0, 1032.0)] {
            let room = LogicalSize::new(room.0, room.1);
            let page = page_in(room);
            assert!(
                page.width + FRAME.width <= room.width,
                "{page:?} in {room:?}"
            );
            assert!(
                page.height + FRAME.height <= room.height,
                "{page:?} in {room:?}"
            );
        }
        assert_eq!(page_in(LogicalSize::new(1920.0, 1032.0)), PAGE);
        // Never smaller than the page is laid out for.
        assert_eq!(page_in(LogicalSize::new(300.0, 200.0)), LEAST);
    }
}
