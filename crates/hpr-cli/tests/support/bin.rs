//! Where the `hpr` program under test is, for the test files that run it (`mod bin`).

use std::path::PathBuf;

/// The path of the `hpr` program these tests run.
///
/// `CARGO_BIN_EXE_hpr` as the test's own process has it, when it is set, and otherwise the path
/// cargo gave when it compiled the test. cargo-nextest sets the variable for each test it runs,
/// and a test run from an archive (`cargo nextest run --archive-file`, as CI's test parts run)
/// has the program only where the archive was unpacked: the path from compile time names the
/// build directory of the job that built it, which the job running the test doesn't have.
#[allow(
    clippy::disallowed_methods,
    reason = "the tests ask where the built `hpr` is; not the pure core"
)]
pub fn hpr_path() -> PathBuf {
    std::env::var_os("CARGO_BIN_EXE_hpr")
        .map_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_hpr")), PathBuf::from)
}

/// A command that runs the `hpr` program under test ([`hpr_path`]), with no arguments yet.
pub fn hpr_command() -> assert_cmd::Command {
    assert_cmd::Command::new(hpr_path())
}
