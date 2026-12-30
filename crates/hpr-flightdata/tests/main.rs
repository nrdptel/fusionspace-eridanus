//! The flight-log readers and the readings made from a log, on invented samples, and on a few real
//! logs where `refs/` holds them.
//!
//! The crate's one integration-test program: every file beside this one is a module of it, so cargo
//! links one program here, not one a file. A new test file needs its `mod` line below; without one it
//! would never run, which `xtask/src/test_programs.rs` fails on.

mod aerospacenu_fcb_csv;
mod aerospacenu_gs_text;
mod altimax_als;
mod altimax_xls;
mod altimetercloud_csv;
mod altos_csv;
mod altos_eeprom;
mod altos_telemetry;
mod altos_telemetry_csv;
mod arts2_csv;
mod arts2_raw;
mod blue_raven_csv;
mod blueraven_usb;
mod eggtimer_csv;
mod eggtimer_rtf;
mod eggtimer_text;
mod entacore_aim_csv;
mod entacore_raw;
mod featherweight_gps_csv;
mod featherweight_summary;
mod fluctus_csv;
mod gaps;
mod generic_table;
mod gpx;
mod kml;
mod log_start;
mod marsa;
mod nmea;
mod packets;
mod perfectflite_export;
mod perfectflite_pfa;
mod phone_launch_csv;
mod raven_fip;
mod raven_fipa;
mod rdas_text;
mod rrc3_csv;
mod rrc3_rff;
mod rtx;
mod several_records;
mod sillygoose_text;
mod slow_logs;
mod slow_top;
mod teensy;
