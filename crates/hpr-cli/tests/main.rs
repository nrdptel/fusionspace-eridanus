//! The `hpr` program, run as a user runs it.
//!
//! The crate's one integration-test program: every file beside this one is a module of it, so cargo
//! links one program here, not one a file. A new test file needs its `mod` line below; without one it
//! would never run, which `xtask/src/test_programs.rs` fails on.

#[path = "support/bin.rs"]
mod bin;
#[path = "support/dates.rs"]
mod dates;

mod cli;
mod help;
mod motors_search;
mod network;
mod provenance;
mod refusals;
mod streams;
mod style;
mod trust;
mod units;
mod weather;
