//! A window of the app's size whose page is one word, made with the crates the app's own window is
//! made with, and nothing of the app in it. It prints the time its page was first drawn, in Unix
//! milliseconds, and exits. `ui/scripts/self-test.mjs` runs it beside the app, so a launch time can
//! be told apart from what the system takes to show any web page (ADR-465 decision 11).
//!
//! `blank-window FOLDER` keeps the web view's files in `FOLDER`.

use std::path::PathBuf;

use tao::dpi::LogicalSize;
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;
use wry::{WebContext, WebViewBuilder};

/// Says when the frame that holds the word has been drawn, as the app's page does for its apogee.
const PAGE: &str = "<!doctype html><title>Blank</title><p>Blank</p><script>
requestAnimationFrame(() => requestAnimationFrame(() => window.ipc.postMessage(String(Date.now()))));
</script>";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut context = WebContext::new(std::env::args_os().nth(1).map(PathBuf::from));
    let events = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Blank")
        .with_inner_size(LogicalSize::new(1440.0, 900.0))
        .build(&events)?;
    let page = WebViewBuilder::new_with_web_context(&mut context)
        .with_html(PAGE)
        .with_ipc_handler(|drawn| {
            #[allow(clippy::print_stdout, reason = "the time is what this program is for")]
            {
                println!("{}", drawn.body());
            }
            std::process::exit(0);
        });
    #[cfg(not(target_os = "linux"))]
    let _view = page.build(&window)?;
    #[cfg(target_os = "linux")]
    let _view = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        page.build_gtk(
            window
                .default_vbox()
                .ok_or("the window has no room for a page")?,
        )?
    };
    events.run(|_, _, flow| *flow = ControlFlow::Wait)
}
