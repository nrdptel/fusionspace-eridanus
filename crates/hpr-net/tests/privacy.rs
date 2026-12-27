//! Holds [the privacy page](https://hpr.fusionspace.co/privacy.html) to what this crate sends: the
//! hosts it can reach (#1996), and what each request in the table below carries. The page is the
//! program's privacy policy, so a new host, or a new field or header of a request in the table, fails
//! here. A new kind of request to a host the page has isn't seen until the table lists it, nor is a
//! host written with no scheme before it.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests read the page and the crate's source, and serve over a socket; not the \
              pure core"
)]
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "the helpers stop at the failure, as `#[test]` functions may (clippy.toml)"
)]

use std::collections::BTreeSet;
use std::path::Path;

use hpr_net::elevation::{ElevationRequest, Place};
use hpr_net::motor_finder::Endpoint;
use hpr_net::nomads::{NomadsModel, NomadsRequest};
use hpr_net::open_meteo::{OpenMeteoApi, OpenMeteoRequest};
use hpr_net::thrustcurve::{Download, Format, Search};
use hpr_net::wyoming::WyomingRequest;

/// The page's section on what is sent, each run of white space one space.
fn what_it_sends() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/privacy.md");
    let page = std::fs::read_to_string(path).unwrap();
    let (_, from) = page
        .split_once("\n## What it sends, and to whom\n")
        .unwrap();
    let (section, _) = from.split_once("\n## ").unwrap();
    section.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The host of each web address in `text`, or [`UNREAD`] for one that is put together elsewhere.
fn hosts(text: &str) -> BTreeSet<String> {
    ["https://", "http://"]
        .into_iter()
        .flat_map(|scheme| text.split(scheme).skip(1))
        // `"https://"` alone, a scheme that http.rs compares with, names none.
        .filter(|rest| !rest.starts_with("\"))"))
        .map(|rest| {
            let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || ".-:".contains(c)));
            match &rest[..end.unwrap_or(rest.len())] {
                "" => UNREAD.to_owned(),
                host => host.to_ascii_lowercase(),
            }
        })
        .collect()
}

/// What [`hosts`] gives for an address whose host isn't written after its scheme, as in
/// `format!("https://{HOST}/")`: no page names it, so it fails the check.
const UNREAD: &str = "a host that isn't written out";

/// The hosts this crate's source names outside its comments and its unit tests, but for the
/// two links it only shows, in its `User-Agent` line and in a credit.
fn hosts_in_the_source() -> BTreeSet<String> {
    const LINKS: [&str; 2] = [
        "\" (+https://hpr.fusionspace.co)\"",
        "(https://creativecommons.org/licenses/by/4.0/). It is",
    ];
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = BTreeSet::new();
    for entry in std::fs::read_dir(source).unwrap() {
        let path = entry.unwrap().path();
        // A folder's files would go unread.
        assert_eq!(path.extension().unwrap(), "rs", "{}", path.display());
        let text = std::fs::read_to_string(&path).unwrap();
        let code: String = text
            .split("\n#[cfg(test)]\nmod tests {")
            .next()
            .unwrap()
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .flat_map(|line| [line, "\n"])
            .collect();
        let code = LINKS.iter().fold(code, |code, link| code.replace(link, ""));
        found.extend(hosts(&code));
    }
    found
}

/// What a request's parameter, or its path, carries.
enum Carries {
    /// This and nothing else, in every request: how the answer is written, not who asks for what.
    Always(&'static str),
    /// What the page's section names in these words.
    Said(&'static str),
}
use Carries::{Always, Said};

/// One kind of request, with every field it has filled in.
struct Request {
    what: &'static str,
    url: String,
    /// The names of the request type's fields, so that a new one isn't left out of `url` unseen;
    /// `None` for a request that has none.
    fields: Option<(serde_json::Value, &'static [&'static str])>,
    /// What the address's path carries.
    path: Carries,
    /// Each query parameter, in order, with what it carries.
    query: Vec<(&'static str, Carries)>,
}

/// Every kind of request the crate makes.
fn requests() -> Vec<Request> {
    let site = "the site's latitude and longitude, rounded to 5 decimal places";
    let (lat, lon) = (32.990_123_4, -106.969_876_5);
    let mut all = Vec::new();

    for (api, path) in [
        (OpenMeteoApi::Forecast, "/v1/forecast"),
        (OpenMeteoApi::HistoricalForecast, "/v1/forecast"),
    ] {
        let mut request = OpenMeteoRequest::new(lat, lon, 1_750_519_800, api);
        request.model = Some("gfs_seamless".to_owned());
        all.push(Request {
            what: "Open-Meteo's weather",
            url: request.url().unwrap(),
            fields: Some((
                serde_json::to_value(&request).unwrap(),
                &[
                    "latitude_deg",
                    "longitude_deg",
                    "time_unix_s",
                    "api",
                    "model",
                    "endpoint",
                ],
            )),
            path: Always(path),
            query: vec![
                ("latitude", Said(site)),
                ("longitude", Said(site)),
                ("hourly", Said("which weather values")),
                ("wind_speed_unit", Always("ms")),
                ("timeformat", Always("unixtime")),
                ("timezone", Always("GMT")),
                ("start_hour", Said("the first and last hour wanted")),
                ("end_hour", Said("the first and last hour wanted")),
                ("models", Said("the weather model's name")),
            ],
        });
    }

    let request = ElevationRequest::new(vec![Place::new(lat, lon)]);
    let place = "For elevation, it sends the latitude and longitude alone";
    all.push(Request {
        what: "Open-Meteo's elevation",
        url: request.url().unwrap(),
        fields: Some((
            serde_json::to_value(&request).unwrap(),
            &["places", "endpoint"],
        )),
        path: Always("/v1/elevation"),
        query: vec![("latitude", Said(place)), ("longitude", Said(place))],
    });

    // 2026-09-30, 12Z: a run of both models.
    let run = "It also sends the forecast's run and hour";
    let edges = "the edges of a box around the site";
    for (model, path) in [
        (NomadsModel::Gfs, "/cgi-bin/filter_gfs_0p25.pl"),
        (NomadsModel::Rap, "/cgi-bin/filter_rap.pl"),
    ] {
        let request = NomadsRequest::new(lat, lon, model, 1_790_769_600, 6);
        let url = request.url().unwrap();
        let mut query = vec![("dir", Said(run)), ("file", Said(run))];
        // Which values, at which heights: the same in every request for the model.
        query.extend(
            [
                "var_HGT",
                "var_PRES",
                "var_RH",
                "var_TMP",
                "var_UGRD",
                "var_VGRD",
                "lev_surface",
                "lev_2_m_above_ground",
                "lev_10_m_above_ground",
            ]
            .map(|name| (name, Always("on"))),
        );
        query.extend(
            model
                .levels_hpa()
                .iter()
                .map(|_| ("lev_*_mb", Always("on"))),
        );
        query.push(("subregion", Always("")));
        query
            .extend(["toplat", "leftlon", "rightlon", "bottomlat"].map(|name| (name, Said(edges))));
        all.push(Request {
            what: "NOMADS",
            url,
            fields: Some((
                serde_json::to_value(&request).unwrap(),
                &[
                    "latitude_deg",
                    "longitude_deg",
                    "model",
                    "cycle_unix_s",
                    "forecast_hour",
                    "endpoint",
                ],
            )),
            path: Always(path),
            query,
        });
    }

    let request = WyomingRequest::new("72364", 1_750_507_200);
    all.push(Request {
        what: "the University of Wyoming",
        url: request.url().unwrap(),
        fields: Some((
            serde_json::to_value(&request).unwrap(),
            &["station", "time_unix_s", "version", "endpoint"],
        )),
        path: Always("/wsgi/sounding"),
        query: vec![
            ("datetime", Said("the date and hour")),
            ("id", Said("a launch station's number")),
            ("type", Always("TEXT:CSV")),
            ("src", Said("the sounding's format")),
        ],
    });

    for (endpoint, path) in [
        (Endpoint::Meta, Always("/api/v1/meta.json")),
        (Endpoint::Vendors, Always("/api/v1/vendors.json")),
        (
            Endpoint::Motors,
            Said("its list of motors, all of them or those in stock"),
        ),
        (
            Endpoint::InStock,
            Said("its list of motors, all of them or those in stock"),
        ),
        (
            Endpoint::motor("AeroTech", "H128W").unwrap(),
            Said("one motor by its maker and designation"),
        ),
    ] {
        all.push(Request {
            what: "motor.fusionspace.co",
            url: endpoint.url(),
            fields: None,
            path,
            query: Vec::new(),
        });
    }

    let mut search = Search::manufacturer("AeroTech");
    search.designation = Some("H128W".to_owned());
    search.common_name = Some("H128".to_owned());
    search.impulse_class = Some("H".to_owned());
    let named = "a search by maker and name";
    all.push(Request {
        what: "ThrustCurve.org's search",
        url: search.url(),
        fields: Some((
            serde_json::to_value(&search).unwrap(),
            &[
                "manufacturer",
                "designation",
                "common_name",
                "impulse_class",
                "max_results",
            ],
        )),
        path: Always("/api/v1/search.json"),
        query: vec![
            ("manufacturer", Said(named)),
            ("designation", Said(named)),
            ("commonName", Said(named)),
            ("impulseClass", Said("can also search by impulse class")),
            ("maxResults", Said("a request for the whole list")),
        ],
    });
    let download = Download::new("5f4294d2000231000000044f", Format::Rasp).unwrap();
    all.push(Request {
        what: "ThrustCurve.org's files",
        url: download.url(),
        fields: Some((
            serde_json::to_value(&download).unwrap(),
            &["motor_id", "format"],
        )),
        path: Always("/api/v1/download.json"),
        query: vec![
            ("motorId", Said("a motor's ThrustCurve.org ID")),
            ("format", Always("RASP")),
            ("data", Always("file")),
        ],
    });
    all
}

/// A host put together from a constant is one no page names, so it can't pass unseen; the bare scheme
/// that `http.rs` compares with is none.
#[test]
fn an_address_whose_host_isnt_written_out_fails_the_check() {
    let unread = BTreeSet::from([UNREAD.to_owned()]);
    for code in [
        "format!(\"https://{HOST}/x\")",
        "\"https://\".to_owned() + HOST",
    ] {
        assert_eq!(hosts(code), unread, "{code}");
    }
    assert_eq!(
        hosts("eq_ignore_ascii_case(\"https://\"))"),
        BTreeSet::new()
    );
    let page = what_it_sends();
    assert!(!hosts(&page).contains(UNREAD) && !page.contains(UNREAD));
}

/// Every host the crate's source names is on the page, among what is sent and to whom; every one is
/// asked over HTTPS; and the table of requests here covers them all, so the next test does.
#[test]
fn the_privacy_page_names_every_host_the_program_can_reach() {
    let page = what_it_sends();
    let reached = hosts_in_the_source();
    assert!(
        reached.len() >= 6,
        "the source names its hosts: {reached:?}"
    );
    let named = hosts(&page);
    for host in &reached {
        assert!(
            named.contains(host) || page.contains(&format!("`{host}`")),
            "{host}: docs/privacy.md's \"What it sends, and to whom\" doesn't name it"
        );
    }
    assert!(
        page.contains("at an address that uses HTTPS"),
        "the page says HTTPS"
    );
    let asked: BTreeSet<String> = requests()
        .iter()
        .map(|request| {
            let rest = request.url.strip_prefix("https://").unwrap();
            rest.split('/').next().unwrap().to_owned()
        })
        .collect();
    assert_eq!(
        asked, reached,
        "a host with no request in this file's table"
    );
}

/// Each request carries what the page says and nothing else: its path and each parameter either
/// hold a value that never changes, checked here, or are named on the page in the words here.
#[test]
fn the_privacy_page_says_what_each_request_carries() {
    let page = what_it_sends();
    let check = |what: &str, name: &str, value: &str, carries: &Carries| match carries {
        Always(fixed) => assert_eq!(value, *fixed, "{what}: {name}"),
        Said(words) => assert!(
            page.contains(words),
            "{what} carries {name}={value}, and docs/privacy.md doesn't say \"{words}\""
        ),
    };
    for request in requests() {
        let what = request.what;
        if let Some((value, fields)) = &request.fields {
            let has: BTreeSet<&str> = value
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .collect();
            let known: BTreeSet<&str> = fields.iter().copied().collect();
            assert_eq!(has, known, "{what}: a field this table doesn't fill in");
        }
        let (_, rest) = request.url.split_once("://").unwrap();
        let (address, query) = rest.split_once('?').unwrap_or((rest, ""));
        let path = &address[address.find('/').unwrap()..];
        check(what, "its path", path, &request.path);
        let carried: Vec<(&str, &str)> = query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .map(|pair| pair.split_once('=').unwrap())
            .collect();
        let level = |name: &str| {
            name.strip_prefix("lev_")
                .and_then(|name| name.strip_suffix("_mb"))
                .is_some_and(|hpa| hpa.bytes().all(|b| b.is_ascii_digit()))
        };
        let names: Vec<&str> = carried
            .iter()
            .map(|(name, _)| if level(name) { "lev_*_mb" } else { *name })
            .collect();
        let known: Vec<&str> = request.query.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, known, "{what}: {}", request.url);
        for ((name, value), (_, carries)) in carried.iter().zip(&request.query) {
            check(what, name, value, carries);
        }
    }
}

/// The site goes out as rounded as the page says: to 5 decimal places for Open-Meteo, and as a box
/// 0.6° across, to hundredths, for NOMADS.
#[test]
fn the_site_is_sent_as_rounded_as_the_privacy_page_says() {
    let page = what_it_sends();
    assert!(page.contains("rounded to 5 decimal places: about 1 m (3.3 ft)"));
    assert!(page.contains("0.6° of latitude and of longitude across"));
    let (lat, lon) = (32.990_123_49, -106.969_876_51);
    let weather = OpenMeteoRequest::new(lat, lon, 1_750_519_800, OpenMeteoApi::Forecast);
    let url = weather.url().unwrap();
    assert!(
        url.contains("?latitude=32.99012&longitude=-106.96988&"),
        "{url}"
    );
    let elevation = ElevationRequest::new(vec![Place::new(lat, lon)]);
    let url = elevation.url().unwrap();
    assert!(
        url.ends_with("?latitude=32.99012&longitude=-106.96988"),
        "{url}"
    );
    let forecast = NomadsRequest::new(lat, lon, NomadsModel::Gfs, 1_790_769_600, 6);
    let url = forecast.url().unwrap();
    assert!(
        url.ends_with("&toplat=33.29&leftlon=-107.27&rightlon=-106.67&bottomlat=32.69"),
        "{url}"
    );
}

#[cfg(feature = "http")]
mod over_a_socket {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    use hpr_net::{Http, HttpConfig, Transport};

    use super::*;

    /// Beside its address a request carries the program's name and version and what kinds of answer
    /// it takes, and nothing else: no cookie, not even one the server set a moment before, no
    /// account and no key.
    #[test]
    fn a_request_carries_no_header_the_privacy_page_leaves_out() {
        let page = what_it_sends();
        assert!(page.contains("It carries no cookie, account, key or other identifier."));
        // The page's example has a release's number, which this one's may be past.
        let (before, after) = Http::USER_AGENT
            .split_once(env!("CARGO_PKG_VERSION"))
            .unwrap();
        let shown = page
            .split('`')
            .find(|code| code.starts_with(before) && code.ends_with(after))
            .expect("the page shows the User-Agent line");
        let version = &shown[before.len()..shown.len() - after.len()];
        assert!(
            version.split('.').count() == 3 && version.split('.').all(|n| n.parse::<u32>().is_ok()),
            "{shown}"
        );

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let heads = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&heads);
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
                seen.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&head).into_owned());
                let _ = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nSet-Cookie: who=you; Path=/\r\nETag: \"you\"\r\n\
                      Content-Length: 2\r\nConnection: close\r\n\r\n{}",
                );
            }
        });
        let mut config = HttpConfig::default();
        config.proxy_from_env = false;
        let http = Http::with_config(config);
        for _ in 0..2 {
            assert_eq!(http.get(&format!("http://{address}/x?a=b")).unwrap(), b"{}");
        }
        let heads = heads.lock().unwrap();
        assert_eq!(heads.len(), 2);
        for head in heads.iter() {
            let mut lines = head.trim_end().lines();
            assert_eq!(lines.next(), Some("GET /x?a=b HTTP/1.1"));
            let headers: BTreeSet<(String, &str)> = lines
                .map(|line| line.split_once(':').unwrap())
                .map(|(name, value)| (name.to_ascii_lowercase(), value.trim()))
                .collect();
            let known = [
                ("accept", "*/*"),
                ("accept-encoding", "gzip"),
                ("host", address.as_str()),
                ("user-agent", Http::USER_AGENT),
            ]
            .map(|(name, value)| (name.to_owned(), value));
            assert_eq!(headers, BTreeSet::from(known));
        }
    }
}
