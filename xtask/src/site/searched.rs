//! The search as a reader's browser runs it (#1522, ADR-481): headless Chrome unpacks the built
//! site's `searchindex.js`, and what it gets must be, whole, the index the build packed; then a
//! page's own search box must list sections for a word.
//!
//! [`super::packed`] writes the file in a form of the site's own, and only its script can read it
//! back. So this reads it with that script, in a browser, on every build of the site: each
//! section's text, each word's sections and weights, each address. The comparison is tried on
//! four changed copies too, and fails if it misses one.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::pages::{self, CHECK_PREFIX, Scratch, Server};
use super::vitals::{BLANK, Browser};

/// The functions the check calls in the page.
const SCRIPT: &str = include_str!("searched.js");

/// A word the guide will always have, for the search box.
const WORD: &str = "parachute";

/// How long either read may take in the page.
const MOST: Duration = Duration::from_secs(60);

/// Checks the search of the site built in `output` against `plain`, the JSON of the index the
/// build packed. Gives how many sections the search box listed for [`WORD`].
pub(super) fn check(output: &Path, plain: String) -> Result<u64, String> {
    let chrome = pages::find_chrome()?;
    let server = Server::start_beside(output.to_path_buf(), plain)?;
    let origin = format!("http://{}", server.address);
    let scratch = Scratch::new()?;
    let mut browser = Browser::launch(&chrome, &scratch, 0)?;

    browser.load(&origin, &format!("{origin}/{CHECK_PREFIX}{BLANK}"))?;
    let differs = browser.evaluate(&format!("{SCRIPT}.same()"), MOST)?;
    match differs.as_str() {
        Some("") => {}
        Some(differs) => {
            return Err(format!(
                "the search index the site ships doesn't unpack to the one it was packed from \
                 (xtask/src/site/packed.rs and search-unpack.js): {differs}"
            ));
        }
        None => return Err(format!("the search check gave no answer: {differs}")),
    }

    browser.load(&origin, &format!("{origin}/index.html"))?;
    let listed = browser.evaluate(&format!("{SCRIPT}.listed({})", Value::from(WORD)), MOST)?;
    match listed.as_u64() {
        Some(sections) if sections > 0 => Ok(sections),
        _ => Err(format!(
            "the site's search box listed nothing for \"{WORD}\": {listed}"
        )),
    }
}
