//! What a fetch does at a launch site, where the network is slow, half there or gone, the disk is
//! full and the clock may be wrong (hard rule 5, offline first): it ends within a stated time, a
//! good copy is never lost, an answer in hand is never thrown away, and an old copy says its age.
//!
//! The servers here are on the loopback interface, and most cases need none: the transport is a
//! closure that says what the network did. No test leaves the machine.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests write a cache and serve over a socket; not the pure core"
)]
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "the helpers stop at the failure, as `#[test]` functions may (clippy.toml)"
)]

use std::cell::RefCell;
use std::path::Path;
use std::time::Duration;

use hpr_net::on_demand::{self, Wanted};
use hpr_net::wyoming::{self, WyomingError, WyomingRequest};
use hpr_net::{
    Cache, Client, Fetched, Freshness, Mode, NetError, Replay, Source, Transport, TransportError,
    UNREACHED_S, WEB_PAGE,
};

/// 2026-10-24 12:00 UTC.
const NOW_S: u64 = 1_792_843_200;
const DAY_S: u64 = 86_400;
const URL: &str = "https://a.test/forecast";

fn source() -> Source {
    Source {
        name: "Example".to_owned(),
        attribution: "Sample data (test)".to_owned(),
        ttl_s: 3_600,
    }
}

/// A network that does what `answers` says for each URL, and notes each one asked for.
struct Network<F> {
    answers: F,
    asked: RefCell<Vec<String>>,
}

impl<F: Fn(&str) -> Result<Vec<u8>, TransportError>> Network<F> {
    fn new(answers: F) -> Self {
        Self {
            answers,
            asked: RefCell::default(),
        }
    }

    fn requests(&self) -> usize {
        self.asked.borrow().len()
    }
}

impl<F: Fn(&str) -> Result<Vec<u8>, TransportError>> Transport for Network<F> {
    fn get(&self, url: &str) -> Result<Vec<u8>, TransportError> {
        self.asked.borrow_mut().push(url.to_owned());
        (self.answers)(url)
    }

    fn wait(&self, _url: &str, _pause: Duration) {}
}

/// The network gone, as `Http` reports it.
fn gone(_: &str) -> Result<Vec<u8>, TransportError> {
    Err(TransportError::Unreached(
        "timeout: no connection within 20 s".to_owned(),
    ))
}

fn replay() -> Replay {
    Replay::open(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/replay")).unwrap()
}

fn invented_z20() -> Wanted {
    Wanted::named("Z20-INVENTED")
}

/// A folder no cache can be made in: a file is in the way. It stands for a full disk and a folder
/// that can't be written to, which fail the same call, and does so on every system.
fn blocked(dir: &Path) -> Cache {
    let file = dir.join("a-file");
    std::fs::write(&file, "in the way").unwrap();
    Cache::new(file.join("cache"))
}

/// An answer the cache can't keep is still the answer: it is returned as fetched, and says that it
/// wasn't saved and why. Every request of a look-up that makes several goes through.
#[test]
fn an_answer_that_cant_be_saved_is_still_the_answer() {
    let dir = tempfile::tempdir().unwrap();
    let network = Network::new(|_: &str| Ok(b"calm".to_vec()));
    let client = Client::new(&network, blocked(dir.path()), Mode::Online);
    let got = client.fetch(&source(), URL, NOW_S).unwrap();
    assert_eq!(got.body, b"calm");
    assert_eq!(got.freshness, Freshness::Fetched);
    assert_eq!(got.stale_reason, None);
    let why = got.not_saved.expect("it wasn't saved");
    assert!(why.contains("a-file"), "{why}");
    assert_eq!((client.saved(), client.not_saved()), (0, Some(why)));

    let replay = replay();
    let client = Client::new(&replay, blocked(dir.path()), Mode::Online);
    let found = on_demand::find(&client, &invented_z20(), NOW_S).unwrap();
    assert_eq!(found.record.designation, "Z20-INVENTED");
    assert!(found.fetched.iter().all(|one| one.not_saved.is_some()));

    // One that was saved says nothing, nor does its copy.
    let client = Client::new(&network, Cache::new(dir.path().join("cache")), Mode::Online);
    for freshness in [Freshness::Fetched, Freshness::Cached] {
        let got = client.fetch(&source(), URL, NOW_S).unwrap();
        assert_eq!((got.freshness, got.not_saved), (freshness, None));
        assert_eq!((client.saved(), client.not_saved()), (1, None));
    }
}

/// With the network gone, the first request's wait is the only one: the rest of the look-up, and
/// every later one within [`UNREACHED_S`], answer from the cache at once or fail with the same
/// reason. After that the server is asked again, and another server was never held back.
#[test]
fn a_server_that_cant_be_reached_is_asked_once() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::new(dir.path());
    // Yesterday, with a network: the search and both formats' files are kept.
    let online = Client::new(replay(), cache.clone(), Mode::Online);
    let unknown_file = invented_z20().preferring("f00000000000000000000000");
    let before = on_demand::find(&online, &unknown_file, NOW_S - 2 * DAY_S).unwrap();
    assert_eq!(before.fetched.len(), 3, "the search and two lists of files");

    let network = Network::new(gone);
    let client = Client::new(&network, cache, Mode::Online);
    let found = on_demand::find(&client, &unknown_file, NOW_S).unwrap();
    assert_eq!(found.file, before.file);
    assert_eq!(network.requests(), 1);
    for answer in &found.fetched {
        assert_eq!(answer.freshness, Freshness::Stale);
        assert_eq!(
            answer.stale_reason.as_deref(),
            Some("timeout: no connection within 20 s")
        );
    }

    // Three more motors, none in the cache: no request more, and each says why.
    for name in ["Z7-INVENTED", "Z8-INVENTED", "Z9-INVENTED"] {
        let error = on_demand::find(&client, &Wanted::named(name), NOW_S + 5).unwrap_err();
        assert!(error.to_string().contains("no connection"), "{error}");
    }
    assert_eq!(network.requests(), 1);

    let error = client.fetch(&source(), URL, NOW_S + 5).unwrap_err();
    assert!(matches!(error, NetError::Transport { .. }), "{error}");
    assert_eq!(network.requests(), 2, "another server is asked");
    for (now_s, requests) in [(NOW_S + UNREACHED_S - 1, 2), (NOW_S + UNREACHED_S, 3)] {
        on_demand::find(&client, &invented_z20(), now_s).unwrap();
        assert_eq!(network.requests(), requests, "{} s on", now_s - NOW_S);
    }
}

/// A server left alone while the clock ran years ahead is asked again once the clock is set right,
/// and then left alone by the right time. The rest is thirty seconds, never as long as the clock was
/// wrong. A clock a second or two behind, as another thread's may be, changes nothing.
#[test]
fn a_clock_set_back_opens_a_server_again() {
    let dir = tempfile::tempdir().unwrap();
    let network = Network::new(gone);
    let client = Client::new(&network, Cache::new(dir.path()), Mode::Online);
    let ask = |now_s: u64| client.fetch(&source(), URL, now_s).unwrap_err();
    let wrong_s = NOW_S + 7 * 365 * DAY_S;
    for (now_s, asked) in [
        (wrong_s, 1),
        (wrong_s - 2, 1),
        (wrong_s + 1, 1),
        (NOW_S, 2),
        (NOW_S + 1, 2),
        (NOW_S + UNREACHED_S, 3),
    ] {
        ask(now_s);
        assert_eq!(network.requests(), asked, "at {now_s}");
    }
}

/// An answer that can't be used is about its one URL: the next URL of its server is asked for.
#[test]
fn an_unusable_answer_doesnt_close_its_server() {
    let dir = tempfile::tempdir().unwrap();
    let network = Network::new(|_: &str| Err("the answer was cut off".into()));
    let client = Client::new(&network, Cache::new(dir.path()), Mode::Online);
    for url in [URL, "https://a.test/another", URL] {
        client.fetch(&source(), url, NOW_S).unwrap_err();
    }
    assert_eq!(network.requests(), 3);
}

/// Once a client has waited its patience on a server that is slow but answers, adding up every
/// request, it asks nothing more of it: a copy answers, stale, with the reason, and with none the
/// fetch fails with it. The request that passes the limit is let finish.
#[test]
fn a_slow_server_is_waited_on_for_a_stated_time_in_all() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::new(dir.path());
    let kept = "https://a.test/kept";
    cache.put(kept, b"old", NOW_S - DAY_S).unwrap();
    // Forty milliseconds at least for each: ten pass 400 ms in all, whatever else the machine does.
    let network = Network::new(|_: &str| {
        std::thread::sleep(Duration::from_millis(40));
        Ok(b"slow".to_vec())
    });
    let client = Client::new(&network, cache.clone(), Mode::Online)
        .with_patience(Duration::from_millis(400));
    let ask = |client: &Client<_>, n: usize| {
        client.fetch(&source(), &format!("https://a.test/{n}"), NOW_S)
    };
    let error = (0..11).find_map(|n| ask(&client, n).err()).unwrap();
    assert!(
        error
            .to_string()
            .contains("not asked for, as this run has waited"),
        "{error}"
    );
    let made = network.requests();
    assert!((1..=10).contains(&made), "{made}");
    let stale = client.fetch(&source(), kept, NOW_S).unwrap();
    assert_eq!(
        (&stale.body[..], stale.freshness),
        (&b"old"[..], Freshness::Stale)
    );
    assert!(stale.stale_reason.unwrap().contains("not asked for"));
    assert_eq!(network.requests(), made);

    // Another server has its own time, and a client given no limit has none.
    client.fetch(&source(), "https://b.test/1", NOW_S).unwrap();
    let unhurried = Client::new(&network, cache, Mode::Online);
    for n in 20..32 {
        ask(&unhurried, n).unwrap();
    }
    assert_eq!(network.requests(), made + 13);
}

/// A server that asks for a short wait is asked again after it, but not where that wait would pass
/// the client's patience: the two requests and the wait would then add up to more than was promised.
#[test]
fn a_second_request_never_passes_the_patience() {
    use hpr_net::RetryAfter;
    let dir = tempfile::tempdir().unwrap();
    let busy = |_: &str| {
        Err(TransportError::Status {
            status: 503,
            retry_after: Some(RetryAfter::Seconds(5)),
        })
    };
    for (patience, requests) in [(None, 2), (Some(3_600), 2), (Some(5), 1)] {
        let network = Network::new(busy);
        let mut client = Client::new(&network, Cache::new(dir.path()), Mode::Online);
        if let Some(longest_s) = patience {
            client = client.with_patience(Duration::from_secs(longest_s));
        }
        client.fetch(&source(), URL, NOW_S).unwrap_err();
        assert_eq!(network.requests(), requests, "{patience:?}");
    }
}

/// A sign-in page answers in the place of data, as 200: it's refused in those words, never kept, and
/// a good copy stays as it was and answers.
#[test]
fn a_sign_in_page_is_never_taken_for_data() {
    let page = b"<!DOCTYPE html><title>Sign in</title>".to_vec();
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::new(dir.path());
    let network = Network::new(|_: &str| Ok(page.clone()));
    let client = Client::new(&network, cache.clone(), Mode::Online);
    let error = on_demand::find(&client, &invented_z20(), NOW_S).unwrap_err();
    assert!(error.to_string().contains(WEB_PAGE), "{error}");
    let empty = std::fs::read_dir(dir.path()).map_or(0, Iterator::count);
    assert_eq!(empty, 0, "nothing was kept");

    let online = Client::new(replay(), cache.clone(), Mode::Online);
    let good = on_demand::find(&online, &invented_z20(), NOW_S - 2 * DAY_S).unwrap();
    let found = on_demand::find(&client, &invented_z20(), NOW_S).unwrap();
    assert_eq!(found.file, good.file);
    for answer in &found.fetched {
        assert_eq!(answer.freshness, Freshness::Stale);
        let why = answer.stale_reason.as_deref().unwrap();
        assert!(why.contains(WEB_PAGE), "{why}");
    }
    let offline = Client::new(replay(), cache, Mode::Offline);
    let again = on_demand::find(&offline, &invented_z20(), NOW_S).unwrap();
    assert_eq!(again.file, good.file, "the page didn't replace it");
}

/// A sounding sent without its length and cut inside a line is refused, wherever the line is cut, and
/// the good copy before stays and answers. Its reader takes a row with fewer cells, so one cut there
/// read as whole, with a number short of its digits.
#[test]
fn a_sounding_cut_inside_a_line_never_replaces_a_good_one() {
    // 2025-06-21 12:00 UTC, the recorded sounding's own hour.
    let request = WyomingRequest::new("72364", 1_750_507_200);
    let (whole, good) = {
        let dir = tempfile::tempdir().unwrap();
        let online = Client::new(replay(), Cache::new(dir.path()), Mode::Online);
        let (sounding, fetched) = wyoming::fetch(&online, &request, NOW_S).unwrap();
        (fetched.body, sounding)
    };
    let last_line = whole[..whole.len() - 1]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .unwrap();
    for cut in last_line + 2..whole.len() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        let part = whole[..cut].to_vec();
        let client = Client::new(
            Network::new(|_: &str| Ok(part.clone())),
            cache.clone(),
            Mode::Online,
        );
        let error = wyoming::fetch(&client, &request, NOW_S).unwrap_err();
        assert!(
            matches!(error, WyomingError::Net(NetError::Refused { .. })),
            "{cut}: {error}"
        );
        let then_s = NOW_S - 40 * DAY_S;
        cache.put(&request.url().unwrap(), &whole, then_s).unwrap();
        let (sounding, fetched) = wyoming::fetch(&client, &request, NOW_S).unwrap();
        assert_eq!(
            (sounding, fetched.freshness),
            (good.clone(), Freshness::Stale),
            "{cut}"
        );
    }
}

/// A sounding cut exactly between two lines reads as one that stops lower. The good copy before shows
/// that it goes on, so it stays and answers. With no copy nothing shows it, and the part is taken,
/// which docs/online-data.md says.
#[test]
fn a_sounding_cut_between_two_lines_never_replaces_a_whole_one() {
    let request = WyomingRequest::new("72364", 1_750_507_200);
    let dir = tempfile::tempdir().unwrap();
    let online = Client::new(replay(), Cache::new(dir.path()), Mode::Online);
    let (good, fetched) = wyoming::fetch(&online, &request, NOW_S).unwrap();
    let whole = fetched.body;
    let ends: Vec<usize> = (1..whole.len())
        .filter(|end| whole[end - 1] == b'\n')
        .collect();
    assert!(ends.len() > 100, "{}", ends.len());
    // The recording's last line has no wind, so the reader takes no level from it.
    for cut in [ends[ends.len() / 2], ends[ends.len() * 9 / 10]] {
        let dir = tempfile::tempdir().unwrap();
        let cache = Cache::new(dir.path());
        let part = whole[..cut].to_vec();
        let client = Client::new(
            Network::new(|_: &str| Ok(part.clone())),
            cache.clone(),
            Mode::Online,
        );
        let url = request.url().unwrap();
        cache.put(&url, &whole, NOW_S - 40 * DAY_S).unwrap();
        let (sounding, fetched) = wyoming::fetch(&client, &request, NOW_S).unwrap();
        assert_eq!(sounding, good, "{cut}");
        assert_eq!(fetched.freshness, Freshness::Stale, "{cut}");
        let reason = fetched.stale_reason.unwrap();
        assert!(reason.contains("may have been cut short"), "{reason}");
        assert_eq!(cache.get(&url).unwrap().unwrap().body, whole, "{cut}");

        let dir = tempfile::tempdir().unwrap();
        let client = Client::new(
            Network::new(|_: &str| Ok(part.clone())),
            Cache::new(dir.path()),
            Mode::Online,
        );
        let (sounding, fetched) = wyoming::fetch(&client, &request, NOW_S).unwrap();
        assert!(sounding.levels.len() < good.levels.len(), "{cut}");
        assert_eq!(fetched.freshness, Freshness::Fetched, "{cut}");
    }
}

/// A copy dated after the computer's clock says so, online with the network gone and offline too:
/// the copy may be far older than its date makes it look, or the clock may be wrong. One dated now
/// or before says nothing of the kind.
#[test]
fn a_copy_from_the_future_says_that_a_date_is_wrong() {
    let dir = tempfile::tempdir().unwrap();
    let cache = Cache::new(dir.path());
    cache.put(URL, b"calm", NOW_S).unwrap();
    let get = |mode: Mode, now_s: u64| -> Fetched {
        Client::new(Network::new(gone), cache.clone(), mode)
            .fetch(&source(), URL, now_s)
            .unwrap()
    };
    for mode in [Mode::Online, Mode::Offline] {
        // A clock that lost its time starts at 1970.
        for now_s in [0, NOW_S - 1] {
            let got = get(mode, now_s);
            assert_eq!(got.freshness, Freshness::Stale);
            let why = got.stale_reason.unwrap();
            assert!(why.contains("dated after this computer's clock"), "{why}");
        }
        assert_eq!(get(mode, NOW_S).freshness, Freshness::Cached);
        let old = get(mode, NOW_S + DAY_S);
        assert_eq!(old.freshness, Freshness::Stale);
        let why = old.stale_reason.unwrap_or_default();
        assert!(!why.contains("dated after"), "{why}");
    }
}

/// The network goes after the RASP files are in hand, and before the look for a file asked for by
/// its id among the RockSim ones: the motor still flies, by the usual order, and says why the file
/// asked for wasn't looked for.
#[test]
fn a_motor_in_hand_isnt_lost_with_the_network() {
    let replay = replay();
    let dir = tempfile::tempdir().unwrap();
    let network = Network::new(|url: &str| match url.contains("format=RockSim") {
        true => gone(url),
        false => replay.get(url),
    });
    let client = Client::new(&network, Cache::new(dir.path()), Mode::Online);
    let found = on_demand::find(
        &client,
        &invented_z20().preferring("f00000000000000000000000"),
        NOW_S,
    )
    .unwrap();
    assert_eq!(found.record.designation, "Z20-INVENTED");
    assert_eq!(found.preferred_refused, None);
    let why = found.preferred_failed.expect("it wasn't looked for");
    assert!(why.contains("no connection"), "{why}");
}

#[cfg(feature = "http")]
mod over_a_socket {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::time::Instant;

    use hpr_net::{Http, HttpConfig};

    use super::*;

    /// A server that does `act` with each connection, once its request's head has come. Its
    /// `http://` address.
    fn serve(act: impl Fn(&mut TcpStream) + Send + 'static) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/data", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let (mut head, mut byte) = (Vec::new(), [0_u8; 1]);
                while !head.ends_with(b"\r\n\r\n") {
                    match stream.read(&mut byte) {
                        Ok(1) => head.push(byte[0]),
                        _ => break,
                    }
                }
                act(&mut stream);
            }
        });
        url
    }

    /// A transport with `timeout` for a request and `connect` for reaching its server, ms.
    fn http(timeout_ms: u64, connect_ms: u64) -> Http {
        let mut config = HttpConfig::default();
        config.timeout = Duration::from_millis(timeout_ms);
        config.connect_timeout = Duration::from_millis(connect_ms);
        config.proxy_from_env = false;
        Http::with_config(config)
    }

    /// What `http` made of `url`, and how long that took.
    fn timed(http: &Http, url: &str) -> (TransportError, Duration) {
        let began = Instant::now();
        let error = http.get(url).unwrap_err();
        (error, began.elapsed())
    }

    /// A server that goes quiet, before its answer or half way through it, and one that sends a
    /// byte at a time, are each given up on at the request's limit, as servers that can't be
    /// reached: the client then leaves them alone.
    #[test]
    fn a_stalled_or_trickling_answer_ends_at_the_limit() {
        const HEAD: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n";
        let hold = || std::thread::sleep(Duration::from_secs(8));
        type Act = Box<dyn Fn(&mut TcpStream) + Send>;
        let acts: [(&str, Act); 3] = [
            ("quiet", Box::new(move |_| hold())),
            (
                "quiet half way",
                Box::new(move |stream| {
                    let _ = stream
                        .write_all(HEAD)
                        .and_then(|()| stream.write_all(&[7; 500]));
                    hold();
                }),
            ),
            (
                "a trickle",
                Box::new(|stream| {
                    let _ = stream.write_all(HEAD);
                    while stream.write_all(&[7]).is_ok() {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                }),
            ),
        ];
        for (what, act) in acts {
            let (error, took) = timed(&http(2_000, 2_000), &serve(act));
            assert_eq!(
                error,
                TransportError::Unreached("timeout: no whole answer within 2 s".to_owned()),
                "{what}"
            );
            assert!(took < Duration::from_secs(7), "{what}: {took:?}");
        }
    }

    /// A server that takes the connection and never answers the encryption's greeting is given up
    /// on at the limit for connecting, long before the request's.
    #[test]
    fn a_connection_that_never_forms_ends_at_its_own_limit() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("https://{}/data", listener.local_addr().unwrap());
        let (error, took) = timed(&http(60_000, 2_000), &url);
        assert_eq!(
            error,
            TransportError::Unreached("timeout: no connection within 2 s".to_owned())
        );
        assert!(took < Duration::from_secs(30), "{took:?}");
        drop(listener);
    }

    /// An answer cut short of the length it gave, or in the middle of a chunk, is no answer: never
    /// the part that came. It is about this answer, so the server isn't left alone for it.
    #[test]
    fn an_answer_cut_short_is_an_error() {
        for cut in [
            &b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\nhalf of it"[..],
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\na\r\nhalf of it\r\n",
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n64\r\nhalf of it",
        ] {
            let url = serve(move |stream| {
                let _ = stream.write_all(cut);
            });
            let (error, _) = timed(&http(10_000, 10_000), &url);
            let TransportError::Failed(reason) = &error else {
                panic!("{error:?}");
            };
            assert!(reason.starts_with("the answer was cut off: "), "{reason}");
        }
    }

    /// A server that hangs up with no answer is about the one URL: finding out took no time, and it may
    /// answer the next.
    #[test]
    fn a_server_that_hangs_up_is_asked_for_the_next_url() {
        let (error, _) = timed(&http(10_000, 10_000), &serve(|_| {}));
        assert!(matches!(error, TransportError::Failed(_)), "{error:?}");
    }

    /// A redirect that never ends is given up on, about its one URL.
    #[test]
    fn a_redirect_that_never_ends_is_an_error() {
        let url = serve(|stream| {
            let _ = stream.write_all(
                b"HTTP/1.1 302 Found\r\nLocation: /data\r\nContent-Length: 0\r\n\
                  Connection: close\r\n\r\n",
            );
        });
        let (error, _) = timed(&http(10_000, 10_000), &url);
        assert!(matches!(error, TransportError::Failed(_)), "{error:?}");
    }
}
