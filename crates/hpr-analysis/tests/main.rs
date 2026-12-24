//! The optimizers, NSGA-II and the sensitivity methods, held to published test problems and to other programs.
//!
//! The crate's one integration-test program: every file beside this one is a module of it, so cargo
//! links one program here, not one a file. A new test file needs its `mod` line below; without one it
//! would never run, which `xtask/src/test_programs.rs` fails on.

mod constrained;
mod ego;
mod mixed;
mod nsga2;
mod optimize;
mod sensitivity;
