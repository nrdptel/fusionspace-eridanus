//! The client: the cache in front of a transport, and the rule for when the transport is called.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::{Cache, NetError, ServerRefusal, TransportError};

/// The longest wait a [`Client`] makes when a server asks it to wait and ask again, s. Past it the
/// client doesn't wait: it answers from the cache, or fails and says what the server asked for.
///
/// Ten seconds is a choice, not a standard's: about as long as a person at a terminal sits through
/// before they'd rather be told, and enough for the pause of a busy server.
pub const RETRY_WITHIN_S: u64 = 10;

/// How long a [`Client`] leaves alone a server it couldn't reach
/// ([`TransportError::Unreached`]), s, from when it gave up.
///
/// A network that is gone for one address is gone for the next, and finding that out takes as long
/// each time: a motor is looked up in up to four requests. So the first one's wait is the only one,
/// and the rest answer from the cache at once. Thirty seconds is a choice: the rest of one look-up
/// follows within a moment, and a person who mends the connection doesn't wait long to ask again. A
/// new client asks at once.
pub const UNREACHED_S: u64 = 30;

/// Whether the client may use the network.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    /// Fetch when the cache holds no fresh copy.
    Online,
    /// Never call the transport; answer from the cache or fail with [`NetError::NotCached`].
    Offline,
}

/// Something that fetches a URL's bytes: `Http` with the `http` feature, [`Replay`]'s recorded
/// responses in tests.
pub trait Transport {
    /// The body at `url`.
    ///
    /// # Errors
    /// [`TransportError::Status`] when the server answers with an HTTP status other than a success,
    /// which the client reports as [`NetError::Status`]; [`TransportError::Unreached`] when it can't
    /// be reached or stops answering, so that the client leaves it alone for [`UNREACHED_S`]; and
    /// [`TransportError::Failed`] for an answer that can't be used. The client reports both of those
    /// as [`NetError::Transport`], with their short reason.
    fn get(&self, url: &str) -> Result<Vec<u8>, TransportError>;

    /// Waits for `pause` before `url` is asked for again, as its server asked: [`Client`] calls it
    /// at most once a fetch, for [`RETRY_WITHIN_S`] at most. It sleeps, unless the transport says
    /// otherwise: one can show the wait to a person, or, in a test, only note it.
    fn wait(&self, url: &str, pause: Duration) {
        let _ = url;
        std::thread::sleep(pause);
    }
}

/// One online data source: its name, the credit its terms ask for, and how long a copy stays fresh.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// A short name, such as `"Open-Meteo"`.
    pub name: String,
    /// The attribution to show wherever its data is shown, such as `"Weather data by Open-Meteo.com
    /// (CC BY 4.0)"`.
    pub attribution: String,
    /// How long a cached copy counts as fresh, in seconds.
    pub ttl_s: u64,
}

/// How a [`Fetched`] body relates to its source.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Freshness {
    /// Fetched by this call.
    Fetched,
    /// From the cache, younger than the source's TTL.
    Cached,
    /// From the cache, older than the TTL: offline, or the fetch failed or its answer was refused.
    Stale,
}

/// A body and where it came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fetched {
    /// The response body.
    pub body: Vec<u8>,
    /// When it was fetched, in seconds since the Unix epoch.
    pub fetched_at_s: u64,
    /// Fetched now, cached and fresh, or cached and stale.
    pub freshness: Freshness,
    /// The source's attribution, to show with the data.
    pub attribution: String,
    /// Online, why the fetch failed, why the server refused it ([`ServerRefusal::words`]), or why
    /// its answer was refused, when a stale copy was returned in its place. In either mode, that the
    /// copy is dated after the clock, when it is.
    pub stale_reason: Option<String>,
    /// Why this answer, fetched now, isn't in the cache: a full disk, a folder that can't be
    /// written. It is as good as any other fetched answer, but the next run won't find it, offline
    /// least of all. `None` for one that was saved, or read from the cache.
    #[serde(default)]
    pub not_saved: Option<String>,
}

/// A cache in front of a transport, which leaves alone a server that refuses it or can't be reached
/// ([`Client::fetch`]).
#[derive(Debug)]
pub struct Client<T> {
    transport: T,
    cache: Cache,
    mode: Mode,
    /// How long to wait on one server in all ([`Client::with_patience`]).
    patience: Option<Duration>,
    /// The servers asked, each by its [`server`].
    servers: Mutex<BTreeMap<String, Server>>,
    /// What became of the answers fetched.
    kept: Mutex<Kept>,
}

/// The answers a client has fetched, by whether the cache took them.
#[derive(Debug, Default)]
struct Kept {
    /// How many were saved.
    saved: usize,
    /// Why the first that wasn't, wasn't.
    not_saved: Option<String>,
}

/// What a client has met at one server.
#[derive(Debug, Default)]
struct Server {
    /// How long it has waited on it, in all.
    waited: Duration,
    /// Why it isn't asked for now, if it isn't.
    closed: Option<Closed>,
}

/// Why a server isn't asked, and when it may be asked again.
#[derive(Debug, Clone)]
struct Closed {
    why: Why,
    /// The caller's time as the request that closed it began, in seconds since the Unix epoch.
    from_s: u64,
    /// When this client may ask it again, in seconds since the Unix epoch: [`u64::MAX`] for never.
    until_s: u64,
}

impl Closed {
    /// Whether the server is still to be left alone at `now_s`. One closed at a later time than that,
    /// by more than callers' clocks differ, was closed under a clock since set back. Its wait would
    /// last as long as the clock was wrong, so it's over.
    fn in_force(&self, now_s: u64) -> bool {
        let set_back = now_s.saturating_add(UNREACHED_S) < self.from_s;
        now_s < self.until_s && (self.until_s == u64::MAX || !set_back)
    }
}

#[derive(Debug, Clone)]
enum Why {
    /// It refused.
    Refused {
        /// The status it refused with.
        status: u16,
        /// When the wait it asked for is over, if it asked for one, in seconds since the Unix epoch.
        asked_until_s: Option<u64>,
    },
    /// It couldn't be reached, for this reason.
    Unreached(String),
}

impl<T: Transport> Client<T> {
    /// A client over `transport` and `cache`, in `mode`.
    pub fn new(transport: T, cache: Cache, mode: Mode) -> Self {
        Self {
            transport,
            cache,
            mode,
            patience: None,
            servers: Mutex::default(),
            kept: Mutex::default(),
        }
    }

    /// This client, asking a server nothing more once it has waited on it for `longest` in all. A
    /// command that makes several requests is then held to a time whatever the server does: each
    /// one may be slow and still answer, so the transport's own limit bounds one request and not
    /// their number. The request that passes `longest` is let finish, so the client waits on one
    /// server for `longest` and one request more at the most. Every later one fails, or answers
    /// from the cache as stale, with the reason, and a server that asks for a short wait isn't asked
    /// again if that would pass it. No limit unless this sets one: it's for a client that lives as
    /// long as one task, as the time never starts over.
    #[must_use]
    pub fn with_patience(mut self, longest: Duration) -> Self {
        self.patience = Some(longest);
        self
    }

    /// The mode the client is in.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// How long this client waits on one server in all ([`Client::with_patience`]); `None` for no
    /// limit.
    pub fn patience(&self) -> Option<Duration> {
        self.patience
    }

    /// How many answers this client has fetched and saved, for a task of many requests that failed
    /// part way: with one or more, asking again goes on from them.
    pub fn saved(&self) -> usize {
        self.kept(|kept| kept.saved)
    }

    /// Why the first answer this client fetched and couldn't save wasn't saved
    /// ([`Fetched::not_saved`]); `None` when each was.
    pub fn not_saved(&self) -> Option<String> {
        self.kept(|kept| kept.not_saved.clone())
    }

    fn kept<R>(&self, with: impl FnOnce(&mut Kept) -> R) -> R {
        with(&mut self.kept.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// The body at `url` from `source`, at time `now_s` (seconds since the Unix epoch).
    ///
    /// A cached copy younger than `source.ttl_s` is returned as [`Freshness::Cached`] without a
    /// fetch. Otherwise, online, the transport is called and its body cached; if it fails, a stale
    /// copy is returned as [`Freshness::Stale`] when there is one. Offline, the transport is never
    /// called: any cached copy is returned, [`Freshness::Stale`] if it is past its TTL.
    ///
    /// A copy dated after `now_s` is never fresh. Online, a cache entry that cannot be read is
    /// treated as missing and overwritten by the fetch.
    ///
    /// A server that refuses, by its HTTP status, is not asked over and over:
    ///
    /// - Only a 429 (too many requests, [RFC 6585 §4][rfc-6585]) or a 503 (out of service) whose
    ///   [`Retry-After`](crate::RetryAfter) is [`RETRY_WITHIN_S`] or less is asked again, once,
    ///   after that wait ([`Transport::wait`]).
    /// - After a 401, a 403, a 429, or a 503 with a `Retry-After`, this client sends that server
    ///   nothing more until the wait it asked for is over, or for the client's life when it asked
    ///   for none. One that refused the second time too is left at least [`RETRY_WITHIN_S`]. Every
    ///   URL of it meanwhile gets a stale copy, or the same refusal.
    /// - Any other status, such as a 404 or a 410, is about the one URL, and the next is asked.
    ///
    /// A server that can't be reached ([`TransportError::Unreached`]) is left alone too: for [`UNREACHED_S`] after,
    /// every URL of it gets a stale copy, or the same reason, without a wait. The client measures
    /// how long a request took with the system's own steady clock, never by the date.
    ///
    /// An answer that is only the start of a stale copy may have been cut short, so it doesn't
    /// replace it: the copy answers, with that reason.
    ///
    /// An answer that can't be saved, on a full disk or in a folder that can't be written, is
    /// returned all the same, with the reason in [`Fetched::not_saved`].
    ///
    /// [rfc-6585]: https://www.rfc-editor.org/rfc/rfc6585#section-4
    ///
    /// # Errors
    /// [`NetError::NotCached`] offline with no copy; online with no copy, [`NetError::Status`] when
    /// the server refuses and [`NetError::Transport`] when the fetch fails. Offline, a copy that
    /// can't be read is [`Cache::get`]'s error.
    pub fn fetch(&self, source: &Source, url: &str, now_s: u64) -> Result<Fetched, NetError> {
        self.fetch_checked(source, url, now_s, |_| Ok(()))
    }

    /// As [`Client::fetch`], but only a body that `check` accepts is cached or returned: a data
    /// source passes its parser, so an answer it can't read (an error page served as 200, a
    /// forecast with its hours still empty) is never kept in place of a good copy. A web page is
    /// refused in those words ([`WEB_PAGE`]), as no source of data answers with one.
    ///
    /// Online, a fetched body the check refuses is not cached; a stale copy is returned in its
    /// place, with the reason, when there is one. So it is for a body that is only the start of the
    /// stale copy, which was cut short where the check can't see it. A cached copy the check refuses
    /// counts as missing online, and is the error offline.
    ///
    /// # Errors
    /// As [`Client::fetch`], and [`NetError::Refused`] when the check refuses the only body there
    /// is.
    pub fn fetch_checked(
        &self,
        source: &Source,
        url: &str,
        now_s: u64,
        check: impl Fn(&[u8]) -> Result<(), String>,
    ) -> Result<Fetched, NetError> {
        let refused = |reason: String| NetError::Refused {
            url: url.to_owned(),
            reason,
        };
        let check = |body: &[u8]| {
            check(body).map_err(|reason| match is_web_page(body) {
                true => format!("{reason}; {WEB_PAGE}"),
                false => reason,
            })
        };
        // Online, an unreadable entry is a miss: the fetch below overwrites it. Offline it is the
        // error, since there is nothing else to answer with. The same goes for a copy the check
        // refuses.
        let cached = match (self.cache.get(url), self.mode) {
            (Ok(Some(entry)), mode) => match (check(&entry.body), mode) {
                (Ok(()), _) => Some(entry),
                (Err(_), Mode::Online) => None,
                (Err(reason), Mode::Offline) => return Err(refused(reason)),
            },
            (Ok(None), _) | (Err(_), Mode::Online) => None,
            (Err(e), Mode::Offline) => return Err(e),
        };
        let answer = |entry: crate::CacheEntry, fresh: bool, failed: Option<String>| {
            // One of two dates is wrong, and which can't be told from here. Said even when nothing
            // failed, as a clock that lost its time also makes an old copy look newer than it is.
            let ahead = (entry.fetched_at_s > now_s).then(|| {
                "it is dated after this computer's clock, so one of the two is wrong".to_owned()
            });
            let reasons: Vec<String> = failed.into_iter().chain(ahead).collect();
            Fetched {
                body: entry.body,
                fetched_at_s: entry.fetched_at_s,
                freshness: if fresh {
                    Freshness::Cached
                } else {
                    Freshness::Stale
                },
                attribution: source.attribution.clone(),
                stale_reason: (!reasons.is_empty()).then(|| reasons.join("; ")),
                not_saved: None,
            }
        };
        // A copy dated after `now_s` (saved while the clock ran fast) is not fresh.
        let is_fresh = |entry: &crate::CacheEntry| {
            entry.fetched_at_s <= now_s && now_s - entry.fetched_at_s < source.ttl_s
        };
        if let Some(entry) = cached {
            if is_fresh(&entry) {
                return Ok(answer(entry, true, None));
            }
            if self.mode == Mode::Offline {
                return Ok(answer(entry, false, None));
            }
            return match self.ask(url, now_s).map(|body| (check(&body), body)) {
                Ok((Ok(()), body)) if cut_short(&body, &entry.body) => {
                    Ok(answer(entry, false, Some(CUT_SHORT.to_owned())))
                }
                Ok((Ok(()), body)) => Ok(self.store(source, url, body, now_s)),
                Ok((Err(reason), _)) => Ok(answer(
                    entry,
                    false,
                    Some(format!("the answer was refused: {reason}")),
                )),
                Err(NetError::Status { refusal, .. }) => {
                    Ok(answer(entry, false, Some(refusal.words(&source.name))))
                }
                Err(NetError::Transport { reason, .. }) => Ok(answer(entry, false, Some(reason))),
                Err(other) => Err(other),
            };
        }
        if self.mode == Mode::Offline {
            return Err(NetError::NotCached {
                url: url.to_owned(),
            });
        }
        let body = self.ask(url, now_s)?;
        check(&body).map_err(refused)?;
        Ok(self.store(source, url, body, now_s))
    }

    /// The body at `url` from the transport, by [`Client::fetch`]'s rules for a server that refuses
    /// or can't be reached.
    ///
    /// # Errors
    /// [`NetError::Transport`] and [`NetError::Status`] only.
    fn ask(&self, url: &str, now_s: u64) -> Result<Vec<u8>, NetError> {
        let server = server(url);
        if let Some(closed) = self.closed(&server, url, now_s) {
            return Err(closed);
        }
        let before = self.servers(|servers| servers.get(&server).map(|met| met.waited));
        let began = Instant::now();
        let mut answer = self.transport.get(url);
        let retry_in_s = match &answer {
            Err(TransportError::Status {
                status: 429 | 503,
                retry_after: Some(after),
            }) => Some(after.wait_s(now_s)).filter(|wait_s| {
                // A second request after the client's patience would be one too many.
                let waited = before.unwrap_or_default() + began.elapsed();
                *wait_s <= RETRY_WITHIN_S
                    && self
                        .patience
                        .is_none_or(|longest| waited + Duration::from_secs(*wait_s) < longest)
            }),
            _ => None,
        };
        if let Some(wait_s) = retry_in_s {
            self.transport.wait(url, Duration::from_secs(wait_s));
            answer = self.transport.get(url);
        }
        let took = began.elapsed();
        self.servers(|servers| {
            let waited = &mut servers.entry(server.clone()).or_default().waited;
            *waited = waited.saturating_add(took);
        });
        let from_s = now_s;
        // A transport may only note a wait, in a test, so the wait asked for counts at least.
        let now_s = now_s.saturating_add(took.as_secs().max(retry_in_s.unwrap_or(0)));
        answer.map_err(|error| match error {
            TransportError::Failed(reason) => NetError::Transport {
                url: url.to_owned(),
                reason,
            },
            TransportError::Unreached(reason) => {
                let closed = Closed {
                    why: Why::Unreached(reason.clone()),
                    from_s,
                    until_s: now_s.saturating_add(UNREACHED_S),
                };
                self.close(server, closed);
                NetError::Transport {
                    url: url.to_owned(),
                    reason,
                }
            }
            TransportError::Status {
                status,
                retry_after,
            } => {
                let asked_s = retry_after.map(|after| after.wait_s(now_s));
                self.leave_alone(server, status, asked_s, from_s, now_s, retry_in_s.is_some());
                NetError::Status {
                    url: url.to_owned(),
                    refusal: ServerRefusal::new(status, asked_s),
                }
            }
        })
    }

    /// Runs `with` on the servers met so far. A panic while they were held leaves them as good as
    /// before: each change is one assignment.
    fn servers<R>(&self, with: impl FnOnce(&mut BTreeMap<String, Server>) -> R) -> R {
        with(&mut self.servers.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Why `url` isn't asked of its `server` at `now_s`: its refusal, with what is left of the wait
    /// it asked for, or the reason it couldn't be reached, while it's still to be left alone; or the
    /// client's patience being spent. `None` when it may be asked.
    fn closed(&self, server: &str, url: &str, now_s: u64) -> Option<NetError> {
        let (waited, closed) = self.servers(|servers| {
            let met = servers.get(server)?;
            let closed = met.closed.clone().filter(|by| by.in_force(now_s));
            Some((met.waited, closed))
        })?;
        let url = url.to_owned();
        match closed.map(|by| by.why) {
            Some(Why::Refused {
                status,
                asked_until_s,
            }) => {
                let left_s = asked_until_s.map(|until_s| until_s.saturating_sub(now_s));
                Some(NetError::Status {
                    url,
                    refusal: ServerRefusal::new(status, left_s),
                })
            }
            Some(Why::Unreached(reason)) => Some(NetError::Transport { url, reason }),
            None if self.patience.is_some_and(|longest| waited >= longest) => {
                Some(NetError::Transport {
                    url,
                    reason: format!(
                        "not asked for, as this run has waited {} s on this server already",
                        waited.as_secs()
                    ),
                })
            }
            None => None,
        }
    }

    /// Notes that `server` refused a request begun at `from_s` with `status` at `now_s`, asking for a
    /// wait of `asked_s`, when that is about every request and not the one URL; `again` when it
    /// refused the second time.
    fn leave_alone(
        &self,
        server: String,
        status: u16,
        asked_s: Option<u64>,
        from_s: u64,
        now_s: u64,
        again: bool,
    ) {
        let least_s = if again { RETRY_WITHIN_S } else { 0 };
        let until_s = match (status, asked_s) {
            (401 | 403 | 429, None) => u64::MAX,
            (401 | 403 | 429 | 503, Some(wait_s)) => now_s.saturating_add(wait_s.max(least_s)),
            (503, None) if again => now_s.saturating_add(least_s),
            _ => return,
        };
        let why = Why::Refused {
            status,
            asked_until_s: asked_s.map(|wait_s| now_s.saturating_add(wait_s)),
        };
        let closed = Closed {
            why,
            from_s,
            until_s,
        };
        self.close(server, closed);
    }

    /// Asks `server` nothing more until `closed` is over. Requests in flight together can each end
    /// so: the one that lasts longest stands.
    fn close(&self, server: String, closed: Closed) {
        self.servers(|servers| {
            let met = servers.entry(server).or_default();
            if met
                .closed
                .as_ref()
                .is_none_or(|by| !by.in_force(closed.from_s) || by.until_s <= closed.until_s)
            {
                met.closed = Some(closed);
            }
        });
    }

    /// `body`, fetched at `now_s` and accepted, saved in the cache if it can be.
    fn store(&self, source: &Source, url: &str, body: Vec<u8>, now_s: u64) -> Fetched {
        let not_saved = self.cache.put(url, &body, now_s).err();
        let not_saved = not_saved.map(|error| error.to_string());
        self.kept(|kept| match &not_saved {
            None => kept.saved += 1,
            Some(why) => {
                kept.not_saved.get_or_insert_with(|| why.clone());
            }
        });
        Fetched {
            body,
            fetched_at_s: now_s,
            freshness: Freshness::Fetched,
            attribution: source.attribution.clone(),
            stale_reason: None,
            not_saved,
        }
    }
}

/// The words that a web page in place of data is refused in, after what the source's own reader made
/// of it ([`Client::fetch_checked`]): `reason.contains(WEB_PAGE)`.
pub const WEB_PAGE: &str = "it is a web page, not data, as a network's sign-in page would be";

/// Why a body that is only the start of the copy in hand isn't taken in its place.
const CUT_SHORT: &str =
    "the answer stops where the saved copy goes on, so it may have been cut short";

/// Whether `body` is the start of `copy`, an earlier answer of the same URL, and no more. An answer
/// that ends only where its connection does looks whole when it's a part.
fn cut_short(body: &[u8], copy: &[u8]) -> bool {
    body.len() < copy.len() && copy.starts_with(body)
}

/// Whether `body` starts as an HTML page does: `<!doctype html` or `<html`, in any case, after a
/// byte order mark and white space.
fn is_web_page(body: &[u8]) -> bool {
    let start = body
        .strip_prefix(b"\xef\xbb\xbf")
        .unwrap_or(body)
        .trim_ascii_start();
    [&b"<!doctype html"[..], b"<html"].iter().any(|tag| {
        start
            .get(..tag.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(tag))
    })
}

/// The server `url` names, as `scheme://host:port` in lower case, with no user name or password;
/// the URL whole when it has no `://`.
fn server(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_owned();
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    format!("{scheme}://{host}").to_ascii_lowercase()
}

/// A transport that replays recorded responses from a directory, for tests and offline demos.
///
/// The directory holds `index.json`, an object from URL to a file name in the same directory. A
/// URL not in the index fails like a network error. It counts its calls, so a test can assert
/// that none were made.
#[derive(Debug)]
pub struct Replay {
    dir: PathBuf,
    index: BTreeMap<String, String>,
    calls: Cell<usize>,
}

impl Replay {
    /// Reads `dir/index.json`.
    ///
    /// # Errors
    /// [`NetError::Cache`] if the index cannot be read; [`NetError::CorruptEntry`] if it does not
    /// parse.
    pub fn open(dir: impl Into<PathBuf>) -> Result<Self, NetError> {
        let dir = dir.into();
        let path = dir.join("index.json");
        let bytes = std::fs::read(&path).map_err(|source| NetError::Cache {
            path: path.clone(),
            source,
        })?;
        let index = serde_json::from_slice(&bytes).map_err(|e| NetError::CorruptEntry {
            path,
            reason: e.to_string(),
        })?;
        Ok(Self {
            dir,
            index,
            calls: Cell::new(0),
        })
    }

    /// How many times [`Transport::get`] has been called.
    pub fn calls(&self) -> usize {
        self.calls.get()
    }
}

impl Transport for Replay {
    fn get(&self, url: &str) -> Result<Vec<u8>, TransportError> {
        self.calls.set(self.calls.get() + 1);
        let file = self
            .index
            .get(url)
            .ok_or_else(|| format!("no recording of {url}"))?;
        std::fs::read(self.dir.join(file)).map_err(|e| e.to_string().into())
    }
}

impl<T: Transport + ?Sized> Transport for &T {
    fn get(&self, url: &str) -> Result<Vec<u8>, TransportError> {
        (**self).get(url)
    }

    fn wait(&self, url: &str, pause: Duration) {
        (**self).wait(url, pause);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every URL of a server names one server, however it's written; another port is another.
    #[test]
    fn a_urls_server_is_its_scheme_host_and_port() {
        for url in [
            "https://www.thrustcurve.org/api/v1/search.json?designation=F27R%2FL",
            "https://WWW.ThrustCurve.org?x=a@b",
            "https://name:word@www.thrustcurve.org/",
        ] {
            assert_eq!(server(url), "https://www.thrustcurve.org", "{url}");
        }
        assert_eq!(server("http://127.0.0.1:8080/x"), "http://127.0.0.1:8080");
        assert_eq!(server("no scheme"), "no scheme");
    }

    #[test]
    fn a_web_page_is_told_from_data() {
        for page in [
            "<!DOCTYPE html><title>Sign in</title>",
            "\u{feff}\r\n <HTML lang=en>",
            "<html>",
        ] {
            assert!(is_web_page(page.as_bytes()), "{page}");
        }
        for data in [
            "",
            "{}",
            "<engine-database>",
            "GRIB",
            "time,longitude",
            "<htm",
        ] {
            assert!(!is_web_page(data.as_bytes()), "{data}");
        }
    }

    /// A transport no test asks anything of.
    struct Unasked;

    impl Transport for Unasked {
        fn get(&self, url: &str) -> Result<Vec<u8>, TransportError> {
            Err(format!("{url} asked for").into())
        }
    }

    /// The refusal `client` answers with in place of asking `server` at `now_s`.
    fn refusing(client: &Client<Unasked>, server: &str, now_s: u64) -> Option<ServerRefusal> {
        client.closed(server, server, now_s)?.refusal()
    }

    /// Two requests sent together can both be refused. Whichever answer comes last, the server is
    /// left alone for the longer of the two waits, and the refusal told is that one's.
    #[test]
    fn of_two_refusals_the_longer_wait_stands() {
        let long = (403, None);
        let short = (429, Some(120));
        for order in [[long, short], [short, long]] {
            let client = Client::new(Unasked, Cache::new("unused"), Mode::Online);
            for (status, asked_s) in order {
                client.leave_alone(
                    "https://a.test".to_owned(),
                    status,
                    asked_s,
                    1_000,
                    1_000,
                    false,
                );
            }
            for now_s in [1_000, 1_119, 1_120, 1_000_000] {
                assert_eq!(
                    refusing(&client, "https://a.test", now_s),
                    Some(ServerRefusal::new(403, None)),
                    "{order:?} at {now_s}"
                );
            }
        }
        // One that is over gives way to the next.
        let client = Client::new(Unasked, Cache::new("unused"), Mode::Online);
        client.leave_alone("a".to_owned(), 429, Some(120), 1_000, 1_000, false);
        client.leave_alone("a".to_owned(), 429, Some(5), 1_200, 1_200, false);
        assert_eq!(
            refusing(&client, "a", 1_204),
            Some(ServerRefusal::new(429, Some(1)))
        );
        assert_eq!(refusing(&client, "a", 1_205), None);
    }
}
