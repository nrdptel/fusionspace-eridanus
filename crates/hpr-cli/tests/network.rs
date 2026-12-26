//! What `hpr` asks the network for, run online as a user runs it (#880): nothing, for a design whose
//! motor is bundled.
//!
//! Every variable that names a proxy points at a listener on this machine, and none exempts a host,
//! so any request made through `Http::new()`, the only transport `hpr` builds, would come to the
//! listener, which counts it and hangs up. A connection that ignored those variables would not be
//! heard. No test reaches the network.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests listen on a socket and keep a cache; not the pure core"
)]
#![allow(
    clippy::unwrap_used,
    reason = "the helpers stop at the failure, as `#[test]` functions may (clippy.toml)"
)]

use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::path::Path;
use std::process::Output;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::bin;

/// A proxy that carries nothing: it notes the first line of each connection and hangs up.
struct Listener {
    url: String,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Listener {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&asked);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                // A connection that says nothing counts too, and doesn't hold up the next.
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let (mut reader, mut line) = (BufReader::new(stream), String::new());
                let _ = reader.read_line(&mut line);
                // Noted before the connection closes, which `hpr` waits for: so by the time it
                // exits, every connection it made is counted.
                seen.lock().unwrap().push(line.trim().to_owned());
            }
        });
        Self { url, asked }
    }

    /// The first line of each connection so far.
    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

/// Runs `hpr sim` whole on a design of the repository, online: neither `--offline` nor
/// `HPR_OFFLINE`, an empty cache of its own, and `proxy` in every variable that names a proxy.
fn sim_online(design: &str, proxy: &Listener) -> Output {
    let cache = tempfile::tempdir().unwrap();
    let design = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../validation/fixtures/ork")
        .join(design);
    let mut hpr = bin::hpr_command();
    hpr.arg("sim")
        .arg(design)
        .env("HPR_CACHE_DIR", cache.path())
        .env_remove("HPR_OFFLINE")
        .env_remove("NO_PROXY")
        .env_remove("no_proxy");
    for variable in ["ALL_PROXY", "HTTPS_PROXY", "HTTP_PROXY"] {
        hpr.env(variable, &proxy.url)
            .env(variable.to_ascii_lowercase(), &proxy.url);
    }
    hpr.output().unwrap()
}

/// A plain `hpr sim` of a design whose motor is bundled flies without one connection. The same run
/// of a design whose motor no catalog holds does ask, for ThrustCurve.org and once, so the first
/// count is zero because nothing was asked, not because nothing was heard.
#[test]
fn a_bundled_motor_flies_with_no_network_call() {
    let proxy = Listener::start();
    let flown = sim_online("pod-flights/pods-none.ork", &proxy);
    let text = String::from_utf8_lossy(&flown.stdout);
    assert_eq!(flown.status.code(), Some(0), "{flown:?}");
    assert!(
        text.contains("H128W (from the bundled catalog"),
        "it flies the bundled motor: {text}"
    );
    assert_eq!(proxy.asked(), Vec::<String>::new());

    let refused = sim_online("guides/no-curve.ork", &proxy);
    let error = String::from_utf8_lossy(&refused.stderr);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(error.contains("Z9-INVENTED"), "{error}");
    assert_eq!(
        proxy.asked(),
        ["CONNECT www.thrustcurve.org:443 HTTP/1.1"],
        "{error}"
    );
}
