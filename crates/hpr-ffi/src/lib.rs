//! A C interface to FusionSpace HPR · Sim. One flight goes in as a JSON request, and a JSON report
//! comes out, with the flight's recording as plain arrays of `double`.
//!
//! The guide's [C and the browser][guide-bindings] page shows it in use from C. [Start
//! here][guide-start] says what works today and how far to trust it. The header a C program
//! includes is `crates/hpr-ffi/include/hpr.h`, written from this crate's `abi` module by
//! `cargo xtask bindings`.
//!
//! [guide-bindings]: https://hpr.fusionspace.co/c-and-the-browser.html
//! [guide-start]: https://hpr.fusionspace.co/start-here.html
//!
//! > **How far to trust it.** The interface adds no physics. It hands the request to
//! > [`hpr::request`], which flies what the Rust builder would, and a test holds its report to that
//! > module's, byte for byte. The guide's [Accuracy][guide-accuracy] page says how good the models
//! > themselves are.
//!
//! [guide-accuracy]: https://hpr.fusionspace.co/accuracy.html
//!
//! The rules every function keeps:
//!
//! - Text is UTF-8 and ends in a zero byte. A string a function returns through a `char **` is
//!   the caller's to free with [`hpr_string_free`]; one returned as `const char *` isn't.
//! - Errors come back as a status, [`HPR_OK`] or another `HPR_` code. A call that flies also
//!   gives a message, through its `error` argument, which may be null. [`hpr_flight_column`] and [`hpr_column_name`] return
//!   null instead, for a name or a place no column has.
//! - Threads may each fly their own flights at once. A flight that is made can be read from any
//!   thread, and is freed once.
//! - Panics never cross into C: one is caught and reported as [`HPR_ERROR_INTERNAL`].

#[allow(
    unsafe_code,
    reason = "a C interface takes and returns raw pointers; each unsafe block says why it holds"
)]
mod abi;

pub use abi::*;
