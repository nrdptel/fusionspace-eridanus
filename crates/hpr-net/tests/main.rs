//! The online sources, on recorded answers and a loopback server.
//!
//! The crate's one integration-test program: every file beside this one is a module of it, so cargo
//! links one program here, not one a file. A new test file needs its `mod` line below; without one it
//! would never run, which `xtask/src/test_programs.rs` fails on.

mod catalog_update;
mod elevation;
#[cfg(feature = "http")]
mod http;
mod launch_site;
mod motor_finder;
mod nomads;
mod offline;
mod on_demand;
mod open_meteo;
mod privacy;
#[cfg(feature = "http")]
mod refusals;
mod thrustcurve;
mod wyoming;
