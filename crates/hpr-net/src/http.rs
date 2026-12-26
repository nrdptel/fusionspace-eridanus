//! The HTTP transport: blocking HTTP/1.1 through `ureq`, TLS through rustls.

use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use ureq::tls::TlsConfig;
use ureq::{Proxy, ProxyProtocol, Timeout};

use crate::{RetryAfter, Transport, TransportError};

/// How an [`Http`] transport behaves. Start from [`HttpConfig::default`] and change fields.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpConfig {
    /// The time a whole request may take: finding the host, connecting, every redirect and
    /// reading the body. It holds whatever the server does: a request that hasn't ended by then is
    /// given up on. Longer than [`Http::MAX_TIMEOUT`] counts as that. Default 60 s.
    pub timeout: Duration,
    /// The time finding the host may take, and then the time connecting to it may take, the
    /// encryption's handshake included, each inside [`HttpConfig::timeout`]. Default 20 s: where the
    /// network is gone, a request gives up here and not after the whole request's time. A host with
    /// several addresses shares it among them, the first getting the most, so much less would fail
    /// a slow connection whose first address leads nowhere.
    pub connect_timeout: Duration,
    /// The longest body accepted, counted after any gzip unpacking; one byte more is refused.
    /// Default 64 MiB, room for a forecast grid and far past any JSON answer.
    pub max_body_bytes: u64,
    /// Whether to use the proxy the environment names (`ALL_PROXY`, `HTTPS_PROXY` or
    /// `HTTP_PROXY`, the first set, in either case, for every URL, bar hosts in `NO_PROXY`).
    /// Default `true`.
    pub proxy_from_env: bool,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(60),
            connect_timeout: Duration::from_secs(20),
            max_body_bytes: 64 * 1024 * 1024,
            proxy_from_env: true,
        }
    }
}

/// A [`Transport`] that fetches over HTTP and HTTPS, behind the crate's `http` feature.
///
/// TLS is rustls with Mozilla's root certificates compiled in (the `webpki-roots` crate), so it
/// needs no OpenSSL and ignores the operating system's certificate store. It follows up to ten
/// redirects, but none from an `https` address to one without encryption, and sends
/// `Accept-Encoding: gzip`, unpacking gzip bodies. Any status but 2xx is a
/// [`TransportError::Status`], with the answer's `Retry-After` when it has one. A timeout and a body
/// that unpacks to more than the limit are errors too. An HTTP or HTTPS proxy
/// from the environment is used. A SOCKS one is refused with an error rather than bypassed, since
/// this build cannot speak SOCKS; hosts `NO_PROXY` exempts are fetched directly, with no redirect
/// followed, since the next address might not be exempt.
///
/// Cloning is cheap and the clones share one pool of connections.
///
/// Each request runs on a thread of its own, so that [`HttpConfig::timeout`] holds whatever a server
/// does. `ureq` reads no clock inside an encrypted connection's handshake or one of its records, so a
/// server that sends either a byte at a time would hold it for hours. A request given up on ends
/// after its handshake or record, or with its connection; its thread waits for that and does nothing
/// else.
///
/// ```no_run
/// use hpr_net::{Cache, Client, Http, Mode, Source};
///
/// let dir = Cache::platform_dir().expect("a home or local app data folder");
/// let client = Client::new(Http::new(), Cache::new(dir), Mode::Online);
/// let source = Source {
///     name: "Example".into(),
///     attribution: "Example data".into(),
///     ttl_s: 3600,
/// };
/// let now_s = std::time::SystemTime::now()
///     .duration_since(std::time::UNIX_EPOCH)
///     .map_or(0, |d| d.as_secs());
/// let answer = client.fetch(&source, "https://example.com/", now_s)?;
/// println!("{} bytes, {:?}", answer.body.len(), answer.freshness);
/// # Ok::<(), hpr_net::NetError>(())
/// ```
#[derive(Debug, Clone)]
pub struct Http {
    agent: ureq::Agent,
    max_body_bytes: u64,
    /// The time a whole request may take, for the reason given when it passes.
    timeout: Duration,
    /// The time finding the host, or connecting to it, may take, for the same.
    connect_timeout: Duration,
    /// A SOCKS proxy the environment names, which every URL it covers is refused under.
    socks: Option<Proxy>,
    /// The body bytes the fetch in progress has read so far ([`Http::received`]).
    received: Arc<AtomicU64>,
}

impl Http {
    /// The `User-Agent` header sent: the package's name and version and the docs' address, so a
    /// data provider can tell who is calling: `fusionspace-hpr/0.2.3 (+https://hpr.fusionspace.co)`
    /// ([ADR-199][adr-199] §4).
    ///
    /// [adr-199]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0199-the-2026-10-07-fusionspace-hpr.md
    pub const USER_AGENT: &str = concat!(
        "fusionspace-hpr/",
        env!("CARGO_PKG_VERSION"),
        " (+https://hpr.fusionspace.co)"
    );
    /// The longest timeout used: 30 days. A longer one, such as [`Duration::MAX`] for "none",
    /// counts as this, since a deadline past the clock's range would overflow.
    pub const MAX_TIMEOUT: Duration = Duration::from_secs(30 * 24 * 3600);

    /// A transport with [`HttpConfig::default`].
    pub fn new() -> Self {
        Self::with_config(HttpConfig::default())
    }

    /// A transport with `config`.
    pub fn with_config(config: HttpConfig) -> Self {
        let proxy = if config.proxy_from_env {
            Proxy::try_from_env()
        } else {
            None
        };
        Self::with_proxy(&config, proxy)
    }

    fn with_proxy(config: &HttpConfig, proxy: Option<Proxy>) -> Self {
        Self::trusting(config, proxy, TlsConfig::default())
    }

    /// A transport that trusts the certificates `tls` says: a test's own, for a server on its
    /// machine.
    fn trusting(config: &HttpConfig, proxy: Option<Proxy>, tls: TlsConfig) -> Self {
        let socks = proxy
            .clone()
            .filter(|p| !matches!(p.protocol(), ProxyProtocol::Http | ProxyProtocol::Https));
        // Under a SOCKS proxy a redirect is refused, not followed: `NO_PROXY` could exempt the
        // first address and not the next, which ureq would then reach directly.
        let redirects = if socks.is_some() { 0 } else { 10 };
        let timeout = config.timeout.min(Self::MAX_TIMEOUT);
        let connect_timeout = config.connect_timeout.min(timeout);
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .timeout_resolve(Some(connect_timeout))
            .timeout_connect(Some(connect_timeout))
            .user_agent(Self::USER_AGENT)
            .max_redirects(redirects)
            // An error status comes back as the answer it is, so its `Retry-After` can be read.
            .http_status_as_error(false)
            .proxy(proxy)
            .tls_config(tls)
            .build()
            .new_agent();
        Self {
            agent,
            max_body_bytes: config.max_body_bytes,
            timeout,
            connect_timeout,
            socks,
            received: Arc::default(),
        }
    }
}

/// The words a [`TransportError::Failed`] reason holds when the environment's proxy is SOCKS,
/// which this transport doesn't speak: `reason.contains(SOCKS_REFUSED)` tells that refusal from a
/// failed connection.
pub const SOCKS_REFUSED: &str = "is SOCKS, which HPR Sim can't use";

/// The words a [`Transport::get`] failure holds when the server's certificate isn't one this
/// transport trusts: `reason.contains(CERTIFICATE_UNTRUSTED)`. The site itself seldom causes it. A
/// network that wants its users to sign in answers in every site's place, and one that inspects
/// encrypted traffic does so for good.
pub const CERTIFICATE_UNTRUSTED: &str = "the certificate it sent isn't one HPR Sim trusts";

/// The words a [`Transport::get`] failure holds when the server's certificate isn't valid on this
/// computer's date: `reason.contains(CERTIFICATE_DATE)`. A computer whose clock lost its time finds
/// every site's so.
pub const CERTIFICATE_DATE: &str = "the certificate it sent isn't valid on this computer's date";

impl Http {
    /// The body bytes, unpacked, that the fetch in progress has read so far, or the last fetch
    /// read in all: set to 0 as a fetch starts and counted up as its body arrives, so another
    /// thread can show a long fetch's progress while [`Transport::get`] waits. A clone of this
    /// transport shares the count.
    pub fn received(&self) -> Arc<AtomicU64> {
        Arc::clone(&self.received)
    }

    /// Why a request brought no answer, in words, and whether that is about its server
    /// ([`TransportError::Unreached`]) or its one URL ([`TransportError::Failed`]). A server that
    /// hangs up is asked again for the next URL: it takes no time to find that out, and it may answer.
    fn unanswered(&self, error: ureq::Error) -> TransportError {
        use std::io::ErrorKind;
        use ureq::Error;
        let seconds = |limit: Duration| format!("{} s", limit.as_secs_f64());
        TransportError::Unreached(match &error {
            Error::RequireHttpsOnly(_) => {
                return TransportError::Failed(
                    "it sent the request on to an address without encryption, which HPR Sim \
                     doesn't follow"
                        .to_owned(),
                );
            }
            Error::Timeout(Timeout::Resolve) => format!(
                "timeout: its address wasn't found within {}",
                seconds(self.connect_timeout)
            ),
            Error::Timeout(Timeout::Connect) => {
                format!(
                    "timeout: no connection within {}",
                    seconds(self.connect_timeout)
                )
            }
            Error::Timeout(_) => {
                format!("timeout: no whole answer within {}", seconds(self.timeout))
            }
            // An answer came that can't be read, or the server hung up.
            Error::Protocol(_)
            | Error::Http(_)
            | Error::LargeResponseHeader(..)
            | Error::Decompress(..)
            | Error::TooManyRedirects
            | Error::RedirectFailed
            | Error::BadUri(_) => return TransportError::Failed(error.to_string()),
            Error::Io(io)
                if matches!(
                    io.kind(),
                    ErrorKind::UnexpectedEof
                        | ErrorKind::ConnectionReset
                        | ErrorKind::ConnectionAborted
                        | ErrorKind::BrokenPipe
                ) =>
            {
                return TransportError::Failed(error.to_string());
            }
            // No address, no connection or no trust.
            other => match refused_certificate(other) {
                Some((words, certificate)) => format!("{words} ({certificate})"),
                None => other.to_string(),
            },
        })
    }

    /// Why `url` is refused, when the environment's proxy is SOCKS and `NO_PROXY` doesn't exempt
    /// it. Without ureq's SOCKS support, ureq would warn and connect directly, around the proxy.
    /// The reason holds [`SOCKS_REFUSED`]. A program can also leave the environment's proxy
    /// unread ([`HttpConfig::proxy_from_env`]); the reason doesn't say so, as it reaches the
    /// command line's users too.
    fn socks_refusal(&self, url: &str) -> Option<String> {
        let socks = self.socks.as_ref()?;
        let uri = url.parse::<ureq::http::Uri>().ok()?;
        if socks.is_no_proxy(&uri) {
            return None;
        }
        // The protocol alone: the address may carry a user name and password, and one with an
        // unescaped `/` or `#` in the password ends early, leaving the user name as the "host".
        Some(format!(
            "the environment's proxy ({:?}) {SOCKS_REFUSED}. Unset the variable naming it \
             (ALL_PROXY, HTTPS_PROXY or HTTP_PROXY), or add the host to NO_PROXY",
            socks.protocol(),
        ))
    }
}

impl Default for Http {
    fn default() -> Self {
        Self::new()
    }
}

impl Transport for Http {
    fn get(&self, url: &str) -> Result<Vec<u8>, TransportError> {
        self.received.store(0, Ordering::Relaxed);
        if let Some(refusal) = self.socks_refusal(url) {
            return Err(refusal.into());
        }
        let given_up = Arc::new(AtomicBool::new(false));
        let (sender, answer) = mpsc::channel();
        let request = std::thread::Builder::new()
            .name("hpr-net".to_owned())
            .spawn({
                let (http, url, given_up) = (self.clone(), url.to_owned(), Arc::clone(&given_up));
                move || {
                    // No one hears an answer that comes after the time is up.
                    let _ = sender.send(http.request(&url, &given_up));
                }
            });
        let Ok(request) = request else {
            // No thread to be had: `ureq`'s own limits hold for all but a server that trickles its
            // handshake or an encrypted record.
            return self.request(url, &given_up);
        };
        // `ureq`'s own limit ends almost every request, and says at which step: this lets it go first.
        const AFTER_ITS_OWN: Duration = Duration::from_millis(250);
        match answer.recv_timeout(self.timeout.saturating_add(AFTER_ITS_OWN)) {
            Ok(answer) => answer,
            Err(RecvTimeoutError::Timeout) => {
                given_up.store(true, Ordering::Relaxed);
                Err(self.unanswered(ureq::Error::Timeout(Timeout::Global)))
            }
            // The thread ended without an answer: it panicked, and so does its caller.
            Err(RecvTimeoutError::Disconnected) => match request.join() {
                Err(panic) => std::panic::resume_unwind(panic),
                Ok(()) => Err("the request ended without an answer".into()),
            },
        }
    }
}

impl Http {
    /// [`Transport::get`], within `ureq`'s own limits. Once `given_up` is set the body is read no
    /// further, and no byte of it counts as received.
    fn request(&self, url: &str, given_up: &AtomicBool) -> Result<Vec<u8>, TransportError> {
        // What a request over https says stays encrypted: no redirect takes it out into the open.
        let encrypted = url
            .get(..8)
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"));
        let mut response = self
            .agent
            .get(url)
            .config()
            .https_only(encrypted)
            .build()
            .call()
            .map_err(|error| self.unanswered(error))?;
        // Any other status has no data: a 304 or an unfollowed 3xx would read as an empty body, and
        // a refusal's page as an answer.
        let status = response.status();
        if !status.is_success() {
            let retry_after = response
                .headers()
                .get(ureq::http::header::RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(RetryAfter::parse);
            return Err(TransportError::Status {
                status: status.as_u16(),
                retry_after,
            });
        }
        // The limit is on the unpacked body, read one byte past it to tell "at" from "over".
        // ureq's own limit counts bytes on the wire, inside its gzip decoder, so a small compressed
        // body could unpack past it. Wire bytes that unpack to nothing are bounded by the timeout.
        let unpacked = response.body_mut().with_config().limit(u64::MAX).reader();
        let mut body = Vec::new();
        Counted {
            inner: unpacked,
            received: &self.received,
            given_up,
        }
        .take(self.max_body_bytes.saturating_add(1))
        .read_to_end(&mut body)
        .map_err(|error| match ureq::Error::from(error) {
            error @ ureq::Error::Timeout(_) => self.unanswered(error),
            // The server was reached and began to answer: about this answer, not every one.
            error => TransportError::Failed(format!("the answer was cut off: {error}")),
        })?;
        if body.len() as u64 > self.max_body_bytes {
            return Err(format!(
                "the body is longer than the {} bytes allowed",
                self.max_body_bytes
            )
            .into());
        }
        Ok(body)
    }
}

/// What [`CERTIFICATE_DATE`] or [`CERTIFICATE_UNTRUSTED`] `error` is, with the certificate's own
/// fault, when the server's certificate is why it failed. `ureq` hands on the handshake's error
/// inside an I/O error.
fn refused_certificate(error: &ureq::Error) -> Option<(&'static str, &rustls::CertificateError)> {
    use rustls::CertificateError as Fault;
    let refused = match error {
        ureq::Error::Rustls(error) => error,
        ureq::Error::Io(error) => error.get_ref()?.downcast_ref::<rustls::Error>()?,
        _ => return None,
    };
    let rustls::Error::InvalidCertificate(fault) = refused else {
        return None;
    };
    let words = match fault {
        Fault::Expired
        | Fault::ExpiredContext { .. }
        | Fault::NotValidYet
        | Fault::NotValidYetContext { .. } => CERTIFICATE_DATE,
        _ => CERTIFICATE_UNTRUSTED,
    };
    Some((words, fault))
}

/// A reader that adds each read's length to `received`, and stops with an error once `given_up`.
struct Counted<'a, R> {
    inner: R,
    received: &'a AtomicU64,
    given_up: &'a AtomicBool,
}

impl<R: Read> Read for Counted<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let read = self.inner.read(buf)?;
        if self.given_up.load(Ordering::Relaxed) {
            return Err(std::io::Error::other("given up on"));
        }
        self.received.fetch_add(read as u64, Ordering::Relaxed);
        Ok(read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The count is each read's length, added up, whatever the reads' sizes.
    #[test]
    fn a_counted_reader_adds_up_what_it_reads() {
        let received = AtomicU64::new(0);
        let mut body = Vec::new();
        Counted {
            inner: &[7_u8; 10_000][..],
            received: &received,
            given_up: &AtomicBool::new(false),
        }
        .read_to_end(&mut body)
        .unwrap();
        assert_eq!(body.len(), 10_000);
        assert_eq!(received.load(Ordering::Relaxed), 10_000);

        // One given up on stops, and leaves the count to the request after it.
        let stopped = Counted {
            inner: &[7_u8; 10_000][..],
            received: &received,
            given_up: &AtomicBool::new(true),
        }
        .read_to_end(&mut body);
        assert!(stopped.is_err());
        assert_eq!(received.load(Ordering::Relaxed), 10_000);
    }

    /// A fetch starts its count from 0, even one refused before it reaches the network.
    #[test]
    fn a_fetch_starts_its_count_from_zero() {
        let http = under(Proxy::new("socks5://127.0.0.1:9").unwrap());
        http.received().store(99, Ordering::Relaxed);
        assert!(http.get("http://127.0.0.1:1/x").is_err());
        assert_eq!(http.received().load(Ordering::Relaxed), 0);
    }

    fn under(proxy: Proxy) -> Http {
        Http::with_proxy(&HttpConfig::default(), Some(proxy))
    }

    #[test]
    fn a_socks_proxy_is_refused_not_bypassed() {
        let http = under(Proxy::new("socks5://127.0.0.1:9").unwrap());
        let error = http.get("http://127.0.0.1:1/x").unwrap_err();
        let TransportError::Failed(reason) = error else {
            panic!("no server answered: {error:?}");
        };
        assert!(reason.contains("is SOCKS"), "{reason}");
    }

    #[test]
    fn the_refusal_never_repeats_the_proxys_credentials() {
        // Well formed, and with an unescaped `/` that ends the address inside the password.
        for url in [
            "socks5://alice:s3cret@proxy.example:1080",
            "socks5://alice:12/cret@proxy.example:1080",
        ] {
            let reason = under(Proxy::new(url).unwrap())
                .socks_refusal("https://example.test/x")
                .unwrap();
            assert!(
                !reason.contains("cret") && !reason.contains("alice"),
                "{reason}"
            );
            assert!(reason.contains(SOCKS_REFUSED), "{reason}");
        }
    }

    #[test]
    fn no_proxy_exempts_a_host_from_the_refusal() {
        let proxy = Proxy::builder(ProxyProtocol::Socks5)
            .host("proxy.example")
            .no_proxy("near.example")
            .build()
            .unwrap();
        let http = under(proxy);
        assert_eq!(http.socks_refusal("https://near.example/x"), None);
        assert!(http.socks_refusal("https://far.example/x").is_some());
    }

    #[test]
    fn under_a_socks_proxy_redirects_are_not_followed() {
        // A request can't be made here: ureq panics on a SOCKS proxy not read from the
        // environment, and only the environment makes one. With no redirects followed, a 3xx
        // comes back as the response and fails as any status but 2xx does (`tests/http.rs`, 304).
        let socks = under(Proxy::new("socks5://127.0.0.1:9").unwrap());
        assert_eq!(socks.agent.config().max_redirects(), 0);
        let http = under(Proxy::new("http://127.0.0.1:9").unwrap());
        assert_eq!(http.agent.config().max_redirects(), 10);
    }

    /// How a TLS server on the loopback interface behaves.
    struct Site {
        /// The first years its certificate is valid from the start of, and to.
        valid: (i32, i32),
        /// Whether the transport trusts that certificate alone, or the public ones alone.
        trusted: bool,
        answer: &'static [u8],
        /// From the handshake's bytes (0) or the answer's (1) on, it sends one byte at a time.
        trickles_from: Option<usize>,
    }

    /// A site that works: trusted, in date, and answering `calm` at once.
    const GOOD: Site = Site {
        valid: (2000, 3000),
        trusted: true,
        answer: b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\ncalm",
        trickles_from: None,
    };

    /// A connection that sends one byte every 20 ms while `slowly`.
    struct Trickle {
        stream: std::net::TcpStream,
        slowly: bool,
    }

    impl Read for Trickle {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.stream.read(buf)
        }
    }

    impl std::io::Write for Trickle {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            if !self.slowly {
                return self.stream.write(buf);
            }
            std::thread::sleep(Duration::from_millis(20));
            self.stream.write(&buf[..buf.len().min(1)])
        }

        fn flush(&mut self) -> std::io::Result<()> {
            self.stream.flush()
        }
    }

    /// `site`'s address, with a certificate made for it, and a transport for it with `timeout`.
    fn encrypted(site: Site, timeout: Duration) -> (Http, String) {
        use std::io::Write;
        use ureq::tls::{Certificate, RootCerts};

        let key = rcgen::KeyPair::generate().unwrap();
        let mut made = rcgen::CertificateParams::new(vec!["127.0.0.1".to_owned()]).unwrap();
        made.not_before = rcgen::date_time_ymd(site.valid.0, 1, 1);
        made.not_after = rcgen::date_time_ymd(site.valid.1, 1, 1);
        let certificate = made.self_signed(&key).unwrap();
        let config = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(
                vec![certificate.der().clone()],
                rustls::pki_types::PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
            )
            .unwrap();
        let config = Arc::new(config);
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("https://{}/data", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                let session = rustls::ServerConnection::new(Arc::clone(&config)).unwrap();
                let stream = Trickle {
                    stream,
                    slowly: site.trickles_from == Some(0),
                };
                let mut stream = rustls::StreamOwned::new(session, stream);
                let mut head = [0_u8; 4096];
                // A refused certificate ends it here.
                if stream.read(&mut head).is_ok_and(|read| read > 0) {
                    stream.sock.slowly = site.trickles_from.is_some();
                    let _ = stream.write_all(site.answer);
                    stream.conn.send_close_notify();
                    let _ = stream.flush();
                }
            }
        });
        let tls = if site.trusted {
            let der = certificate.der().to_vec();
            let roots = RootCerts::new_with_certs(&[Certificate::from_der(&der).to_owned()]);
            TlsConfig::builder().root_certs(roots).build()
        } else {
            TlsConfig::default()
        };
        let config = HttpConfig {
            timeout,
            ..HttpConfig::default()
        };
        (Http::trusting(&config, None, tls), url)
    }

    /// Longer than any request here takes on a busy machine.
    const LONG: Duration = Duration::from_secs(60);

    /// A network that answers in a site's place shows a certificate no one vouches for, and a
    /// computer whose clock is wrong finds a good one expired or not valid yet. Each is told from a
    /// connection that failed, in its own words, and is about the whole server.
    #[test]
    fn a_refused_certificate_says_why() {
        let (http, url) = encrypted(GOOD, LONG);
        assert_eq!(http.get(&url), Ok(b"calm".to_vec()));
        for (valid, trusted, words) in [
            ((2000, 3000), false, CERTIFICATE_UNTRUSTED),
            ((2001, 2002), true, CERTIFICATE_DATE),
            ((3000, 3001), true, CERTIFICATE_DATE),
        ] {
            let site = Site {
                valid,
                trusted,
                ..GOOD
            };
            let (http, url) = encrypted(site, LONG);
            let error = http.get(&url).unwrap_err();
            let TransportError::Unreached(reason) = &error else {
                panic!("{error:?}");
            };
            assert!(reason.starts_with(words), "{valid:?}: {reason}");
        }
    }

    /// A request sent over HTTPS is never carried on in the open: a redirect to an `http://`
    /// address is refused before anything is sent there.
    #[test]
    fn a_redirect_never_leaves_encryption() {
        let open = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let answer = format!(
            "HTTP/1.1 302 Found\r\nLocation: http://{}/data\r\nContent-Length: 0\r\n\r\n",
            open.local_addr().unwrap()
        );
        let site = Site {
            answer: answer.leak().as_bytes(),
            ..GOOD
        };
        let (http, url) = encrypted(site, LONG);
        let error = http.get(&url).unwrap_err();
        let TransportError::Failed(reason) = &error else {
            panic!("{error:?}");
        };
        assert!(reason.contains("without encryption"), "{reason}");
        open.set_nonblocking(true).unwrap();
        assert!(open.accept().is_err(), "nothing was sent there");
    }

    /// The limit holds inside a handshake and an encrypted record, where `ureq` reads no clock: a server
    /// that sends its handshake, or its answer, a byte at a time is given up on when the time is up.
    /// Each byte here comes long before the limit, so no wait for one ends it.
    #[test]
    fn a_trickle_under_encryption_ends_at_the_limit() {
        // About a minute's worth, at 20 ms a byte.
        const SLOW: &[u8] = &[b'x'; 3_000];
        for trickles_from in [Some(0), Some(1)] {
            let site = Site {
                answer: SLOW,
                trickles_from,
                ..GOOD
            };
            let (http, url) = encrypted(site, Duration::from_secs(2));
            let began = std::time::Instant::now();
            let error = http.get(&url).unwrap_err();
            let took = began.elapsed();
            assert!(
                took < Duration::from_secs(10),
                "{trickles_from:?}: {took:?}"
            );
            assert!(
                matches!(&error, TransportError::Unreached(why) if why.starts_with("timeout: ")),
                "{trickles_from:?}: {error:?}"
            );
        }
    }

    #[test]
    fn an_http_proxy_is_used_not_refused() {
        for url in ["http://127.0.0.1:9", "https://127.0.0.1:9"] {
            let http = under(Proxy::new(url).unwrap());
            assert_eq!(http.socks_refusal("https://example.test/x"), None, "{url}");
        }
    }
}
