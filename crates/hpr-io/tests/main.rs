//! The file readers held to outside programs' reading of the same files.
//!
//! The crate's one integration-test program: every file beside this one is a module of it, so cargo
//! links one program here, not one a file. A new test file needs its `mod` line below; without one it
//! would never run, which `xtask/src/test_programs.rs` fails on.

mod geotiff_rasterio;
mod grib2_gfs;
mod orc_openrocket;
