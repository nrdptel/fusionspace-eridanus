//! What a fetch does when the server refuses it by HTTP status: 401, 403, 404, 410, 429 and 503,
//! on ThrustCurve.org's two addresses, the search and the download (#880).
//!
//! The refusals are `tests/fixtures/refusals/*.http`, **written by hand after the standards' forms,
//! not captured**: no one can ask a live service to refuse on demand (its `README.md` says which
//! standard each follows). A server on the loopback interface sends them as raw HTTP answers to
//! the real [`Http`] transport. No test leaves the machine, and none sleeps through a wait a server
//! asks for: the transport's `wait` only notes it.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests serve committed fixtures over a socket and write a cache; not the pure core"
)]
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "the helpers stop at the failure, as `#[test]` functions may (clippy.toml)"
)]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use hpr_net::on_demand::{self, Wanted};
use hpr_net::thrustcurve::{self, Download, Format, Search, TTL_S, ThrustCurveError};
use hpr_net::{
    Cache, Client, Fetched, Freshness, Http, HttpConfig, Mode, NetError, RETRY_WITHIN_S,
    ServerRefusal, Transport, TransportError,
};

/// 2026-10-24 11:58 UTC, two minutes before the date in `429-retry-after-date.http`.
const NOW_S: u64 = 1_792_843_080;

/// The invented Z20-INVENTED's id, as `thrustcurve-standin-search-Z20.json` has it.
const Z20: &str = "e000000000000000000000f4";

/// The file `name` under `tests/fixtures/`.
fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name),
    )
    .unwrap()
}

/// The hand-written answer `refusals/<name>.http`, as it goes on the wire.
fn refusal(name: &str) -> Vec<u8> {
    on_the_wire(&String::from_utf8(fixture(&format!("refusals/{name}.http"))).unwrap())
}

/// An answer written with LF line ends, its head's lines ended with CRLF as RFC 9112 §2.2 asks.
fn on_the_wire(answer: &str) -> Vec<u8> {
    let (head, body) = answer.split_once("\n\n").unwrap();
    format!("{}\r\n\r\n{body}", head.replace('\n', "\r\n")).into_bytes()
}

/// A 200 answer with `replay/<name>`'s body.
fn served(name: &str) -> Vec<u8> {
    let mut answer = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n".to_vec();
    answer.extend(fixture(&format!("replay/{name}")));
    answer
}

/// The two addresses a motor is looked up at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Address {
    Search,
    Download,
}

impl Address {
    const BOTH: [Self; 2] = [Self::Search, Self::Download];

    /// The replayed answer for Z20-INVENTED here, in `fixtures/replay`.
    fn answer(self) -> &'static str {
        match self {
            Self::Search => "thrustcurve-standin-search-Z20.json",
            Self::Download => "thrustcurve-standin-download-Z20.json",
        }
    }

    /// What is asked for Z20-INVENTED here.
    fn url(self) -> String {
        match self {
            Self::Search => search("Z20-INVENTED").url(),
            Self::Download => download().url(),
        }
    }

    /// Asks for Z20-INVENTED here through `client`.
    fn fetch(self, client: &Client<&Loopback>, now_s: u64) -> Result<Fetched, ThrustCurveError> {
        match self {
            Self::Search => thrustcurve::fetch_search(client, &search("Z20-INVENTED"), now_s)
                .map(|(_, fetched)| fetched),
            Self::Download => {
                thrustcurve::fetch_download(client, &download(), now_s).map(|(_, fetched)| fetched)
            }
        }
    }
}

fn search(designation: &str) -> Search {
    let mut search = Search::default();
    search.designation = Some(designation.to_owned());
    search
}

fn download() -> Download {
    Download::new(Z20, Format::Rasp).unwrap()
}

/// The real HTTP transport, sent to a server on 127.0.0.1 in place of whatever host a URL names:
/// the client keeps ThrustCurve.org's addresses, and nothing leaves the machine. Its waits are
/// noted, not slept through.
struct Loopback {
    http: Http,
    addr: SocketAddr,
    /// The path and query of each request the server got.
    requests: Arc<Mutex<Vec<String>>>,
    waits: Mutex<Vec<Duration>>,
}

impl Loopback {
    /// A server whose `n`th answer, counted from 0, to a request for a path is `answer(path, n)`.
    fn start(answer: impl Fn(&str, usize) -> Vec<u8> + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&requests);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let Some(path) = asked(&mut stream) else {
                    continue;
                };
                let count = {
                    let mut seen = seen.lock().unwrap();
                    seen.push(path.clone());
                    seen.len() - 1
                };
                // Then the stream closes, which ends the body.
                let _ = stream.write_all(&answer(&path, count));
            }
        });
        let mut config = HttpConfig::default();
        config.proxy_from_env = false;
        Self {
            http: Http::with_config(config),
            addr,
            requests,
            waits: Mutex::default(),
        }
    }

    /// A server that gives every request the same `answer`.
    fn always(answer: Vec<u8>) -> Self {
        Self::start(move |_, _| answer.clone())
    }

    fn requests(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    /// The waits made, in seconds.
    fn waits_s(&self) -> Vec<u64> {
        let waits = self.waits.lock().unwrap();
        waits.iter().map(Duration::as_secs).collect()
    }
}

/// The path and query of the request on `stream`, read to its head's end.
fn asked(stream: &mut TcpStream) -> Option<String> {
    let mut head = Vec::new();
    let mut byte = [0_u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        match stream.read(&mut byte) {
            Ok(1) => head.push(byte[0]),
            _ => return None,
        }
    }
    let head = String::from_utf8_lossy(&head).into_owned();
    head.split_whitespace().nth(1).map(str::to_owned)
}

impl Transport for Loopback {
    fn get(&self, url: &str) -> Result<Vec<u8>, TransportError> {
        let (_, rest) = url.split_once("://").unwrap();
        let path = &rest[rest.find('/').unwrap()..];
        self.http.get(&format!("http://{}{path}", self.addr))
    }

    fn wait(&self, _url: &str, pause: Duration) {
        self.waits.lock().unwrap().push(pause);
    }
}

fn online<'a>(transport: &'a Loopback, cache: &Path) -> Client<&'a Loopback> {
    Client::new(transport, Cache::new(cache), Mode::Online)
}

/// The server's refusal a failed fetch carries, with the URL it was for.
fn refused(error: &ThrustCurveError) -> (&str, ServerRefusal) {
    match error {
        ThrustCurveError::Net(NetError::Status { url, refusal }) => (url, *refusal),
        other => panic!("expected a refusal by status, got {other:?}"),
    }
}

/// A refusal and what a fetch does about it.
struct Case {
    /// The file under `fixtures/refusals`, less `.http`.
    file: &'static str,
    status: u16,
    /// The wait the refusal asks for, s.
    retry_after_s: Option<u64>,
    /// The waits made before asking again, s: one request more each.
    waits_s: &'static [u64],
    /// The refusal in words.
    words: &'static str,
}

const CASES: [Case; 11] = [
    Case {
        file: "401",
        status: 401,
        retry_after_s: None,
        waits_s: &[],
        words: "ThrustCurve.org refused to answer, as it wants a key HPR Sim doesn't have (HTTP \
                status 401)",
    },
    Case {
        file: "403",
        status: 403,
        retry_after_s: None,
        waits_s: &[],
        words: "ThrustCurve.org refused to answer, as it doesn't allow this request (HTTP status \
                403)",
    },
    Case {
        file: "404",
        status: 404,
        retry_after_s: None,
        waits_s: &[],
        words: "ThrustCurve.org refused to answer, as it has nothing at this address (HTTP status \
                404)",
    },
    Case {
        file: "410",
        status: 410,
        retry_after_s: None,
        waits_s: &[],
        words: "ThrustCurve.org refused to answer, as it has taken this address away for good \
                (HTTP status 410)",
    },
    Case {
        file: "429",
        status: 429,
        retry_after_s: None,
        waits_s: &[],
        words: "ThrustCurve.org refused to answer, as it has had too many requests (HTTP status \
                429)",
    },
    Case {
        file: "429-retry-after-2",
        status: 429,
        retry_after_s: Some(2),
        waits_s: &[2],
        words: "ThrustCurve.org refused to answer, as it has had too many requests (HTTP status \
                429), and asks for a wait of 2 seconds",
    },
    Case {
        file: "429-retry-after-120",
        status: 429,
        retry_after_s: Some(120),
        waits_s: &[],
        words: "ThrustCurve.org refused to answer, as it has had too many requests (HTTP status \
                429), and asks for a wait of 2 minutes",
    },
    // The date is two minutes after `NOW_S`.
    Case {
        file: "429-retry-after-date",
        status: 429,
        retry_after_s: Some(120),
        waits_s: &[],
        words: "ThrustCurve.org refused to answer, as it has had too many requests (HTTP status \
                429), and asks for a wait of 2 minutes",
    },
    Case {
        file: "429-retry-after-unreadable",
        status: 429,
        retry_after_s: None,
        waits_s: &[],
        words: "ThrustCurve.org refused to answer, as it has had too many requests (HTTP status \
                429)",
    },
    Case {
        file: "503",
        status: 503,
        retry_after_s: None,
        waits_s: &[],
        words: "ThrustCurve.org couldn't answer, as it is out of service for now (HTTP status 503)",
    },
    Case {
        file: "503-retry-after-3600",
        status: 503,
        retry_after_s: Some(3_600),
        waits_s: &[],
        words: "ThrustCurve.org couldn't answer, as it is out of service for now (HTTP status \
                503), and asks for a wait of 60 minutes",
    },
];

/// With a copy a day old, each refusal of the search and of the download gives that copy, stale,
/// with who refused and why in words. The server gets one request, or two when it asked for a
/// short wait, and the copy stays as it was.
#[test]
fn each_refusal_gives_the_cached_copy_when_there_is_one() {
    for address in Address::BOTH {
        for case in &CASES {
            let at = format!("{} on the {address:?}", case.file);
            let dir = tempfile::tempdir().unwrap();
            let copy = fixture(&format!("replay/{}", address.answer()));
            let cache = Cache::new(dir.path());
            cache.put(&address.url(), &copy, NOW_S - TTL_S).unwrap();
            let server = Loopback::always(refusal(case.file));

            let fetched = address.fetch(&online(&server, dir.path()), NOW_S).unwrap();
            assert_eq!(
                (fetched.freshness, fetched.fetched_at_s),
                (Freshness::Stale, NOW_S - TTL_S),
                "{at}"
            );
            assert_eq!(fetched.body, copy, "{at}");
            assert_eq!(fetched.stale_reason.as_deref(), Some(case.words), "{at}");
            assert_eq!(server.waits_s(), case.waits_s, "{at}");
            assert_eq!(server.requests(), 1 + case.waits_s.len(), "{at}");
            let kept = cache.get(&address.url()).unwrap().unwrap();
            assert_eq!(kept.fetched_at_s, NOW_S - TTL_S, "{at}");
        }
    }
}

/// With no copy, each refusal is the error, typed: the status and the wait it asks for, and the
/// same words. The requests are as many as with a copy, and nothing is cached.
#[test]
fn each_refusal_without_a_copy_is_an_error_that_says_why() {
    for address in Address::BOTH {
        for case in &CASES {
            let at = format!("{} on the {address:?}", case.file);
            let dir = tempfile::tempdir().unwrap();
            let server = Loopback::always(refusal(case.file));

            let error = address
                .fetch(&online(&server, dir.path()), NOW_S)
                .unwrap_err();
            let (url, by) = refused(&error);
            assert_eq!(url, address.url(), "{at}");
            assert_eq!(
                (by.status, by.retry_after_s),
                (case.status, case.retry_after_s),
                "{at}"
            );
            assert_eq!(by.words("ThrustCurve.org"), case.words, "{at}");
            assert!(
                error.to_string().starts_with(&format!(
                    "fetching {url} failed; {}",
                    case.words.replace("ThrustCurve.org", "the server")
                )),
                "{at}: {error}"
            );
            assert_eq!(server.waits_s(), case.waits_s, "{at}");
            assert_eq!(server.requests(), 1 + case.waits_s.len(), "{at}");
            let cached = Cache::new(dir.path()).get(&address.url()).unwrap();
            assert_eq!(cached, None, "{at}");
        }
    }
}

/// `429-retry-after-2.http` with `value` as its `Retry-After`.
fn asking_for(value: &str) -> Vec<u8> {
    let text = String::from_utf8(fixture("refusals/429-retry-after-2.http")).unwrap();
    assert_eq!(text.matches("Retry-After: 2\n").count(), 1);
    on_the_wire(&text.replace("Retry-After: 2\n", &format!("Retry-After: {value}\n")))
}

/// A wait of up to ten seconds, in either form, is made and the server asked once more: its
/// answer is fetched and cached as any is, and the next request goes out as usual. One second
/// longer and the server isn't asked again.
#[test]
fn a_short_wait_is_made_once_and_the_answer_taken() {
    for (value, wait_s) in [
        ("0", 0),
        ("2", 2),
        ("10", RETRY_WITHIN_S),
        // 2026-10-24 11:58:07 UTC, seven seconds on, and a moment already past.
        ("Sat, 24 Oct 2026 11:58:07 GMT", 7),
        ("Sat, 24 Oct 2026 11:00:00 GMT", 0),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let busy = asking_for(value);
        let server = Loopback::start(move |path, count| match count {
            0 => busy.clone(),
            _ if path.contains("/search.json") => served(Address::Search.answer()),
            _ => served(Address::Download.answer()),
        });
        let client = online(&server, dir.path());
        let fetched = Address::Search.fetch(&client, NOW_S).unwrap();
        assert_eq!(fetched.freshness, Freshness::Fetched, "{value}");
        assert_eq!(server.waits_s(), [wait_s], "{value}");
        assert_eq!(server.requests(), 2, "{value}");
        let next = Address::Download.fetch(&client, NOW_S).unwrap();
        assert_eq!(next.freshness, Freshness::Fetched, "{value}");
        assert_eq!(server.requests(), 3, "{value}");
    }
    for value in ["11", "Sat, 24 Oct 2026 11:58:11 GMT"] {
        let dir = tempfile::tempdir().unwrap();
        let server = Loopback::always(asking_for(value));
        let error = Address::Search
            .fetch(&online(&server, dir.path()), NOW_S)
            .unwrap_err();
        assert_eq!(refused(&error).1.retry_after_s, Some(11), "{value}");
        assert_eq!(
            (server.requests(), server.waits_s()),
            (1, vec![]),
            "{value}"
        );
    }
}

/// Five motors looked up through one client, none cached: a refusal that is about every request
/// sends one, and gives all five the same reason. A short wait adds the one retry, for the first
/// motor alone. A 404, a 410 or a 503 that asks for no wait may be about the one address, so each
/// motor's search is sent, once.
#[test]
fn five_motors_after_a_refusal_send_one_request() {
    for (file, requests) in [
        ("401", 1),
        ("403", 1),
        ("429", 1),
        ("429-retry-after-120", 1),
        ("429-retry-after-date", 1),
        ("503-retry-after-3600", 1),
        ("429-retry-after-2", 2),
        ("404", 5),
        ("410", 5),
        ("503", 5),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let server = Loopback::always(refusal(file));
        let client = online(&server, dir.path());
        let first = on_demand::find(&client, &Wanted::named("Z20-INVENTED"), NOW_S).unwrap_err();
        for name in [
            "Z21-INVENTED",
            "Z22-INVENTED",
            "Z23-INVENTED",
            "Z24-INVENTED",
        ] {
            let error = on_demand::find(&client, &Wanted::named(name), NOW_S).unwrap_err();
            assert_eq!(
                error.refusal().map(|by| by.status),
                first.refusal().map(|by| by.status),
                "{file}: {name}"
            );
            assert!(error.to_string().contains(name), "{file}: {error}");
        }
        assert_eq!(server.requests(), requests, "{file}");
    }
}

/// A motor whose search and download were both cached is found whole from the copies after one
/// refused request: the download isn't asked for. With no copy of the download, the search's copy
/// is read and the download refused, still after one request.
#[test]
fn a_refused_search_sends_no_download() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::new(dir.path());
    let put = |address: Address| {
        let copy = fixture(&format!("replay/{}", address.answer()));
        cache.put(&address.url(), &copy, NOW_S - TTL_S).unwrap();
    };
    put(Address::Search);
    let server = Loopback::always(refusal("403"));
    let wanted = Wanted::named("Z20-INVENTED");
    let error = on_demand::find(&online(&server, dir.path()), &wanted, NOW_S).unwrap_err();
    assert_eq!(error.refusal(), Some(ServerRefusal::new(403, None)));
    assert!(error.to_string().contains("/download.json"), "{error}");
    assert_eq!(server.requests(), 1);

    put(Address::Download);
    let server = Loopback::always(refusal("403"));
    let found = on_demand::find(&online(&server, dir.path()), &wanted, NOW_S).unwrap();
    assert_eq!(found.record.motor_id, Z20);
    assert_eq!(found.fetched.len(), 2);
    for fetched in &found.fetched {
        assert_eq!(fetched.freshness, Freshness::Stale);
        let reason = fetched.stale_reason.as_deref().unwrap();
        assert!(reason.starts_with("ThrustCurve.org refused"), "{reason}");
    }
    assert_eq!(server.requests(), 1);
}

/// A file asked for by id that the cached RASP answer lacks is looked for in the RockSim one. When
/// the server refuses that and the cache has no copy, the RASP file flies, as it does offline: a
/// cached motor isn't lost for a preference. The refusal comes back with it, so the caller can say
/// the file asked for wasn't looked for; offline, and with no file asked for, there is none.
#[test]
fn a_preferred_file_the_server_refuses_leaves_the_cached_motor() {
    let dir = tempfile::tempdir().unwrap();
    for address in Address::BOTH {
        let copy = fixture(&format!("replay/{}", address.answer()));
        Cache::new(dir.path())
            .put(&address.url(), &copy, NOW_S - TTL_S)
            .unwrap();
    }
    let wanted = Wanted::named("Z20-INVENTED");
    let asked = wanted.clone().preferring("f00000000000000000000099");
    for (file, status) in [("403", 403), ("404", 404)] {
        let server = Loopback::always(refusal(file));
        let client = online(&server, dir.path());
        let usual = on_demand::find(&client, &wanted, NOW_S).unwrap();
        assert_eq!(usual.preferred_refused, None, "{file}");
        let found = on_demand::find(&client, &asked, NOW_S).unwrap();
        assert_eq!(found.file, usual.file, "{file}");
        assert_eq!(
            found.preferred_refused,
            Some(ServerRefusal::new(status, None)),
            "{file}"
        );
    }
    let server = Loopback::always(refusal("403"));
    let offline = Client::new(&server, Cache::new(dir.path()), Mode::Offline);
    let found = on_demand::find(&offline, &asked, NOW_S).unwrap();
    assert_eq!(found.preferred_refused, None);
    assert_eq!(server.requests(), 0);
}

/// The server is asked again once the wait it asked for is over and not a second before, with the
/// wait left counted down until then. One that asked for no wait isn't asked again by this client;
/// a new client asks.
#[test]
fn a_server_is_asked_again_when_its_wait_is_over() {
    let dir = tempfile::tempdir().unwrap();
    let server = Loopback::always(refusal("429-retry-after-120"));
    let client = online(&server, dir.path());
    for (after_s, left_s, requests) in [(0, 120, 1), (1, 119, 1), (119, 1, 1), (120, 120, 2)] {
        // The other address, too, is the same server's.
        let address = Address::BOTH[usize::from(after_s == 1)];
        let error = address.fetch(&client, NOW_S + after_s).unwrap_err();
        assert_eq!(refused(&error).0, address.url());
        assert_eq!(
            refused(&error).1,
            ServerRefusal::new(429, Some(left_s)),
            "{after_s} s on"
        );
        assert_eq!(server.requests(), requests, "{after_s} s on");
    }

    for file in ["401", "403", "429"] {
        let server = Loopback::always(refusal(file));
        let client = online(&server, dir.path());
        for now_s in [NOW_S, NOW_S + 10 * 365 * 86_400] {
            Address::Search.fetch(&client, now_s).unwrap_err();
            assert_eq!(server.requests(), 1, "{file}");
        }
        Address::Search
            .fetch(&online(&server, dir.path()), NOW_S)
            .unwrap_err();
        assert_eq!(server.requests(), 2, "{file}: a new client");
    }
}

/// A server that refuses the one retry too is left alone ten seconds from then at least, however
/// short a wait it asks for, so a server that always says "now" isn't asked twice for every motor.
#[test]
fn a_server_that_refuses_the_retry_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    for (value, wait_s) in [("0", 0), ("2", 2)] {
        let server = Loopback::always(asking_for(value));
        let client = online(&server, dir.path());
        for (after_s, requests) in [
            (0, 2),
            (wait_s + RETRY_WITHIN_S - 1, 2),
            (wait_s + RETRY_WITHIN_S, 4),
        ] {
            Address::Search.fetch(&client, NOW_S + after_s).unwrap_err();
            assert_eq!(server.requests(), requests, "{value}: {after_s} s on");
        }
    }
}

/// A refusal closes its own server only, and only to the client's requests: another server is
/// asked, and a fresh copy of the first one's answers is read as it always is.
#[test]
fn a_refusal_closes_no_other_server_and_no_fresh_copy() {
    let dir = tempfile::tempdir().unwrap();
    let server = Loopback::start(|path, _| match path {
        "/elsewhere" => served("forecast.json"),
        _ => refusal("403"),
    });
    let client = online(&server, dir.path());
    let copy = fixture(&format!("replay/{}", Address::Download.answer()));
    Cache::new(dir.path())
        .put(&Address::Download.url(), &copy, NOW_S)
        .unwrap();
    Address::Search.fetch(&client, NOW_S).unwrap_err();

    let fresh = Address::Download.fetch(&client, NOW_S).unwrap();
    assert_eq!(
        (fresh.freshness, fresh.stale_reason),
        (Freshness::Cached, None)
    );
    let other = client
        .fetch(
            &thrustcurve::source(),
            "https://example.test/elsewhere",
            NOW_S,
        )
        .unwrap();
    assert_eq!(other.freshness, Freshness::Fetched);
    assert_eq!(server.requests(), 2);
}

/// Unless a transport says otherwise, the wait a server asks for is slept through.
#[test]
fn by_default_a_wait_is_slept_through() {
    let started = Instant::now();
    Http::new().wait("https://example.test/", Duration::from_millis(30));
    assert!(started.elapsed() >= Duration::from_millis(30));
}
