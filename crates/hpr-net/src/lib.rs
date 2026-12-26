//! Optional online data sources with an on-disk cache and an explicit offline mode: weather,
//! soundings, elevation, ThrustCurve and motor stock.
//!
//! [Online data and the cache][guide-page] says what works today and what is planned.
//!
//! [guide-page]: https://hpr.fusionspace.co/online-data.html
//! [weather]: https://hpr.fusionspace.co/weather.html
//! [soundings]: https://hpr.fusionspace.co/soundings.html
//! [nomads]: https://hpr.fusionspace.co/nomads.html
//! [elevation]: https://hpr.fusionspace.co/elevation.html
//! [motor-stock]: https://hpr.fusionspace.co/motor-stock.html
//!
//! Status: pre-alpha, with six data sources:
//!
//! - [`open_meteo`]: a launch site's weather as a sounding, the first of the weather sources. The
//!   [weather page][weather] explains it.
//! - [`wyoming`]: weather-balloon soundings from the University of Wyoming's archive (the
//!   [soundings page][soundings]).
//! - [`nomads`]: NOAA's GFS and RAP forecasts as GRIB2 cuts from NOMADS (the [NOAA forecasts
//!   page][nomads]).
//! - [`elevation`]: a site's ground height from Open-Meteo (the [elevation page][elevation]).
//! - [`motor_finder`]: motor stock and prices from motor.fusionspace.co (the [motor stock
//!   page][motor-stock]).
//! - [`thrustcurve`]: motor records and thrust curves from ThrustCurve.org, matched to the motors
//!   in stock (the same page). [`on_demand`] finds one motor there by name, for a simulator that
//!   lacks its curve.
//!
//! This crate does network and file I/O, so it's never a dependency of the pure core. A
//! [`Client`] asks a [`Transport`] for a URL's bytes only when it's [`Mode::Online`] and its
//! [`Cache`] holds no fresh copy. In [`Mode::Offline`] it never calls the transport. It answers
//! from the cache, stale or not, and says which. A server that refuses
//! ([`NetError::Status`]) is asked again at most once, and only after the short wait it asks for
//! ([`RETRY_WITHIN_S`]). The `http` feature adds `Http`, the transport
//! over HTTP and HTTPS (rustls, no OpenSSL). [`Cache::platform_dir`] names the platform's usual
//! cache folder.
//!
//! ```
//! use hpr_net::{Cache, Client, Freshness, Mode, NetError, Source, Transport, TransportError};
//!
//! /// A transport that answers every URL with the same bytes.
//! struct Canned;
//! impl Transport for Canned {
//!     fn get(&self, _url: &str) -> Result<Vec<u8>, TransportError> {
//!         Ok(b"42".to_vec())
//!     }
//! }
//!
//! let dir = std::env::temp_dir().join(format!("hpr-net-doc-{}", std::process::id()));
//! let source = Source {
//!     name: "Example".into(),
//!     attribution: "Example data".into(),
//!     ttl_s: 3600,
//! };
//! let url = "https://example.test/x";
//! let online = Client::new(Canned, Cache::new(&dir), Mode::Online);
//! assert_eq!(online.fetch(&source, url, 1_000)?.freshness, Freshness::Fetched);
//!
//! let offline = Client::new(Canned, Cache::new(&dir), Mode::Offline);
//! let later = offline.fetch(&source, url, 1_000 + 7_200)?;
//! assert_eq!((later.freshness, later.body.as_slice()), (Freshness::Stale, &b"42"[..]));
//! # std::fs::remove_dir_all(&dir).ok();
//! # Ok::<(), NetError>(())
//! ```

// Outside bytes reach casts here. An `as` cast of a length or count truncates silently where
// `usize` is 32 bits (wasm32), and one from a float saturates: each cast is checked with
// `try_from`, or its `allow` says why it is exact or meant.
#![warn(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
#![cfg_attr(
    test,
    allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::panic_in_result_fn,
        reason = "a test builds its own inputs and fails by panicking"
    )
)]
#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the online layer does network and cache I/O; it is not part of the pure core"
)]

mod cache;
pub mod catalog_update;
mod civil;
mod client;
mod coordinate;
pub mod elevation;
#[cfg(feature = "http")]
mod http;
pub mod motor_finder;
pub mod nomads;
pub mod on_demand;
pub mod open_meteo;
mod refusal;
pub mod thrustcurve;
pub mod wyoming;

pub use cache::{Cache, CacheEntry};
pub use client::{
    Client, Fetched, Freshness, Mode, RETRY_WITHIN_S, Replay, Source, Transport, UNREACHED_S,
    WEB_PAGE,
};
#[cfg(feature = "http")]
pub use http::{CERTIFICATE_DATE, CERTIFICATE_UNTRUSTED, Http, HttpConfig, SOCKS_REFUSED};
pub use refusal::{RetryAfter, ServerRefusal, TransportError};

/// Why a fetch failed.
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum NetError {
    /// Offline, and the cache holds no copy of the URL.
    #[error("offline and {url} is not in the cache")]
    NotCached {
        /// The URL asked for.
        url: String,
    },
    /// The transport failed: no connection, a timeout, an answer cut off or too long.
    #[error("fetching {url} failed: {reason}")]
    Transport {
        /// The URL asked for.
        url: String,
        /// What the transport said.
        reason: String,
    },
    /// The server answered with an HTTP status other than a success, such as 403 or 429, or it did
    /// so a moment ago and the client is leaving it alone ([`Client::fetch`]). No body was read and
    /// nothing was cached.
    #[error("fetching {url} failed; {}", refusal.words("the server"))]
    Status {
        /// The URL asked for.
        url: String,
        /// The status, and the wait the server asks for.
        refusal: ServerRefusal,
    },
    /// A body was fetched or cached, but the data source's check refused it
    /// ([`Client::fetch_checked`]); nothing was cached.
    #[error("the answer for {url} was refused: {reason}")]
    Refused {
        /// The URL asked for.
        url: String,
        /// Why the check refused it.
        reason: String,
    },
    /// Reading or writing the cache failed.
    #[error("cache I/O at {path}: {source}")]
    Cache {
        /// The file involved.
        path: std::path::PathBuf,
        /// The underlying error.
        source: std::io::Error,
    },
    /// A cache entry's metadata did not parse.
    #[error("cache entry {path} is corrupt: {reason}")]
    CorruptEntry {
        /// The metadata file.
        path: std::path::PathBuf,
        /// What was wrong.
        reason: String,
    },
}

impl NetError {
    /// The server's refusal, when that's why the fetch failed.
    #[must_use]
    pub fn refusal(&self) -> Option<ServerRefusal> {
        match self {
            Self::Status { refusal, .. } => Some(*refusal),
            _ => None,
        }
    }
}
