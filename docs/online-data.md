# Online data and the cache

See how HPR Sim fetches weather, elevation and motor data over the network, and how its cache keeps
those answers working offline.

This page covers `hpr-net`, the one crate that uses the network, and the cache that makes its
answers work offline. It's for anyone who will pull weather, elevation or motor data into a
flight.

**Today the crate holds the cache, the offline rule and an HTTP client**
([the online layer](decisions-and-roadmap.md#m5-1)), **and six data sources:**

- Open-Meteo's weather ([Launch-day weather](weather.md));
- weather-balloon soundings from the University of Wyoming
  ([Weather-balloon soundings](soundings.md));
- NOAA's GFS and RAP forecasts ([NOAA forecasts: GFS and RAP](nomads.md));
- Open-Meteo's ground elevation ([A launch site's elevation](elevation.md));
- motor.fusionspace.co's motor stock and prices ([Motor stock and prices](motor-stock.md));
- ThrustCurve.org's motor records and thrust curves (also on
  [Motor stock and prices](motor-stock.md)). `hpr sim` and `hpr motors fetch` fetch a curve the
  bundled catalog lacks ([Motors from ThrustCurve.org](cli.md#motors-from-thrustcurveorg)).

> **How far to trust it.** What the crate returns is a copy of what each source served, not a
> measurement by HPR Sim. Each answer says how fresh it is. The crate's tests replay a few
> hand-written answers, every refusal among them, and answers recorded from each of the six sources.
> They come from a folder and from a web server on the test machine, never the network.
>
> Those tests speak plain HTTP only. Encrypted HTTPS was checked by hand against Open-Meteo
> first, then through the command line's [`hpr weather`](cli.md#hpr-weather) against all four of
> its online sources, not in CI. When it matters, rely on the source itself and on the day's
> conditions at the field, not a cached copy.

## What it promises

The simulation itself never touches the network ([the architecture's pure-core rule: no filesystem, network or clock](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/ARCHITECTURE.md#principles)).
Anything fetched from the internet goes through a *client*. The client puts a *cache* (a folder of
saved responses) in front of a *transport* (the thing that fetches). It runs in one of
two modes:

- **Online:** if the cache holds a fresh copy, the client returns it without fetching. Otherwise it
  fetches, saves the response, and returns it. If the fetch fails or the service refuses it
  ([below](#when-a-service-refuses)) and an old copy exists, it
  returns the old copy, marked stale, with the reason. With no old copy, it
  returns the fetch's error.
- **Offline:** it never calls the transport. It returns whatever the cache holds, marked stale if
  it's old, or an error saying the URL isn't cached.

Each answer says how fresh it is (`Fetched`, `Cached` or `Stale`) and when it was fetched. It
gives the data source's attribution, the credit line its terms ask you to show with the data.

A data source can also give the client a check, its own parser (`Client::fetch_checked`). Then an
answer the parser refuses is never saved, so it can't take a good copy's place. Examples are an
error page sent as a success and a forecast whose hours are still empty. Online, a good copy that
has gone stale comes back instead, with the reason; with no copy, the fetch fails. A saved copy
the check refuses counts as missing online, and is the error offline.

## How long a copy stays fresh

Each source has a *time to live* (TTL): how many seconds a saved copy counts as fresh. A copy
exactly one TTL old is no longer fresh: online it's fetched again, offline it comes back marked
`Stale`. A copy dated later than the time asked (saved while the clock ran fast) is never fresh.
The caller passes the time, in seconds since 1 January 1970 (Unix time). The crate reads no clock,
so the tests can use small numbers.

Here's a worked example with a one-hour TTL (3,600 s), from the tests. Each scenario starts with
an empty cache and fills it at 1,000 s:

| scenario | time the cache is asked (s) | cache holds | answer | fetches made |
|---|---|---|---|---|
| A, online | 1,000 | nothing | `Fetched`, from 1,000 | 1 |
| A, online | 4,599 | copy from 1,000 (3,599 s old) | `Cached`, from 1,000 | 1 |
| A, online | 4,600 | copy from 1,000 (3,600 s old) | `Fetched`, from 4,600 | 2 |
| B, offline | 1,000, with the cache not yet filled | nothing | error: not cached | none |
| B, offline | 1,010 | copy from 1,000 | `Cached`, from 1,000 | none |
| B, offline | 2,593,000 (1,000 plus 30 days) | copy from 1,000 | `Stale`, from 1,000 | none |
| C, online, network down | 8,200 | copy from 1,000 | `Stale`, from 1,000, with the reason | one failed |
| C, online, network down | 1,000 | nothing, for another URL | error: the fetch's | one failed |

## Fetching over HTTP

The HTTP client is [`Http`](api/hpr_net/struct.Http.html). It's behind `hpr-net`'s `http` cargo
feature. So a program that depends on `hpr-net` alone and needs only the cache and saved responses
builds no network code.

The `hpr` library's `net` feature turns HTTP on: with
`fusionspace-hpr = { version = "0.1", features = ["net"] }` in `Cargo.toml` it's
`hpr::hpr_net::Http`. Its API page has
an example, compiled in CI, that fetches into the platform's cache folder. Building with HTTP needs
a C compiler, since the encryption library compiles some C and assembly.

| behavior | what it does | checked by |
|---|---|---|
| encryption (TLS) | rustls, a TLS library written in Rust, with Mozilla's list of trusted certificate authorities built in: no OpenSSL, and the computer's own certificate store is not read | one manual fetch; not in CI |
| time allowed | 60 s for the whole request: finding the host, connecting, redirects and reading; at most 30 days | a test, at 0.3 s |
| largest answer | 64 MiB, counted after any unpacking; one byte more is refused | a test, at and one byte past a limit set to the sample's size |
| compression | asks for gzip and unpacks it | a test |
| error status | anything but a 2xx success, such as 404 or 304, is a refusal ([below](#when-a-service-refuses)) | a test each for 401, 403, 404, 410, 429, 503 and 304 |
| redirects | followed, up to ten; the cache files the answer under the address you asked for | a test with one redirect; the cap of ten is `ureq`'s default, not tested |
| proxy | the first set of `ALL_PROXY`, `HTTPS_PROXY` and `HTTP_PROXY` (either case), for both `http` and `https` addresses; hosts listed in `NO_PROXY` connect directly; an unreadable value is ignored. A SOCKS proxy is refused with an error, not bypassed, and under one no redirect is followed | tests that a SOCKS proxy is refused, that `NO_PROXY` exempts a host, and that the error doesn't show the proxy's password; the rest is `ureq`'s, not tested |
| identification | sends `User-Agent: fusionspace-hpr/<version> (+https://hpr.fusionspace.co)`, so a data provider can see who is asking | a test |
| bytes so far | counts the answer's bytes as they arrive, after any unpacking, for a caller to show while it waits ([`Http::received`](api/hpr_net/struct.Http.html#method.received)); each fetch starts from 0 | tests of the count and of its start |

A failed fetch (an error status, a timeout, a refused or dropped connection, a too-long answer)
is handled as above. Online, the client falls back to an old copy marked stale.

On the command line, a fetch that waits more than a tenth of a second says so on standard error,
when that's a terminal. It shows `waiting for nomads.ncep.noaa.gov, 1 s` until the answer starts,
then `fetching from nomads.ncep.noaa.gov: 48.2 kB so far, 2 s`. Each line is drawn over the one
before and is gone once the answer is in. A copy read from the cache, standard error
into a file or a pipe, `--json`, and a terminal with `TERM=dumb` draw nothing.

A fetch that waits longer than the time allowed (the table above) fails. A failed or refused
fetch, including an `--offline` run with nothing cached, ends with `help:` lines. They say what to
do, such as running it again without `--offline`.

### When a service refuses

A service can be up and still not answer. It may want a key, have had too many requests, or have
moved. HPR Sim then uses a saved copy if there is one, and says why. With no copy the fetch fails,
and the message says who refused and why.

It doesn't keep asking. An address that refuses is asked once, or twice after a 429 or a 503 that asks for
a wait of ten seconds or less. A refusal that is about every request, such as a wanted key or too many
requests, also stops HPR Sim asking the service's other addresses:

| HTTP status | what it means | asked again | the service's other addresses |
|---|---|---|---|
| 401 | it wants a key | no | not asked |
| 403 | it doesn't allow the request | no | not asked |
| 404 or 410 | it has nothing at this address; 410 means for good | no | asked as usual |
| 429 | it has had too many requests | once, after a wait of 10 s or less, if it asks for one | not asked |
| 503 | it is out of service for now | the same as 429 | not asked if it asked for a wait, otherwise as usual |
| any other but 2xx | varies | no | asked as usual |

A service asks for a wait with a `Retry-After` header, in seconds or as a date. HPR Sim
reads both forms, by [the HTTP standard](https://www.rfc-editor.org/rfc/rfc9110#section-10.2.3).
One it can't read counts as none. A service whose second answer is a 401, 403, 429 or 503 is left alone for at least 10 s more.

"Not asked" lasts until the wait the service asked for is over. If it asked for none, it lasts as long
as the client does, which on the command line is one command. So a design with five motors the bundled
catalog lacks sends ThrustCurve.org one request that is refused with a 401, a 403 or a 429 with no wait, not five, and the next command asks again. A
program that keeps one `Client` makes a new one to ask again.

**Flying when ThrustCurve.org refuses.** `hpr sim` asks it only for a motor that is neither in the
design file nor in the bundled catalog. If it refuses:

- fly a motor from the bundled catalog, which `hpr motors list` lists;
- give `hpr sim --motor FILE` the motor's `.eng` or `.rse` file, from its maker or another flier;
- or fly a motor fetched before, from the cache. `--offline`, or `HPR_OFFLINE=1`, does it without
  asking ThrustCurve.org first.

This is what a refusal looks like. The motor is an invented one, and the answer is a test's, not
ThrustCurve.org's:

```text,wrap
$ hpr motors fetch Z20-INVENTED
error: Z20-INVENTED: ThrustCurve.org refused to answer, as it has had too many requests (HTTP status 429), and asks for a wait of 2 minutes
help: run it again once that wait is over
help: a motor in the bundled catalog flies with no network; `hpr motors list` lists them
help: this motor's .eng or .rse file, from its maker or another flier, flies with `hpr sim --motor FILE`
help: motors fetched before still fly from the cache; --offline, or HPR_OFFLINE=1, uses them without asking ThrustCurve.org
```

With a copy, the fetch succeeds, and the line that says where the answer came from gives the reason:
`from the cache, stale, fetched 2026-12-21T09:30:00Z: ThrustCurve.org refused to answer, …`.
`hpr sim` says the same on a line under the motor's, and its `--json` has it in the motor's
`read_from`. An answer made from several, some of them old copies, counts as stale: `hpr motors update`
says so when it compared any motor's files from an old copy.

Sometimes HPR Sim wants one curve file by its id: the one `hpr motors fetch --file` names, or the one
that matches a `.ork`'s motor. If ThrustCurve.org refuses the list of files that may hold it and the cache has no copy
of that list, another of the motor's files is taken, if it has one. A warning names both files and gives
the refusal.

### Settings and certificates

The time and size limits, and whether to use the environment's proxy, are fields of
[`HttpConfig`](api/hpr_net/struct.HttpConfig.html). Start from `HttpConfig::default()`, change a
field (for example `config.timeout = Duration::from_secs(300)`), and pass it to
`Http::with_config(config)`.

The computer's certificate store isn't read. So a network that inspects encrypted traffic with
its own certificate (common on company and school networks) makes every HTTPS fetch fail. There's
no setting yet to add a certificate.

## Where the cache lives

The cache folder is whatever you pass. [`Cache::platform_dir`](api/hpr_net/struct.Cache.html#method.platform_dir)
gives the usual place for caches on each system, and the folder is created on the first save:

| system | folder |
|---|---|
| macOS | `$HOME/Library/Caches/co.fusionspace.hpr` |
| Windows | `%LOCALAPPDATA%\FusionSpace\hpr\cache` |
| Linux and other Unix | `$XDG_CACHE_HOME/fusionspace-hpr` if that variable holds a full path, otherwise `$HOME/.cache/fusionspace-hpr` |

The folders carry FusionSpace HPR's name
([the decision on the public name](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0199-the-2026-10-07-fusionspace-hpr.md)).
Builds from before release 0.1 used folders named `hpr-sim`; those are not read. So a cache from
one of them fills again from the network, and the old folder can be deleted.

Setting the environment variable `HPR_CACHE_DIR` puts the cache in that folder instead, on every
system. A relative path there is taken from the current folder. The folders come from environment
variables alone. On Windows, `LOCALAPPDATA` is read rather than asking the system, which gives the
same folder unless the variable was changed. If `HPR_CACHE_DIR` isn't set and `HOME` (macOS,
Linux) or `LOCALAPPDATA` (Windows) is unset or empty, `Cache::platform_dir` returns nothing and you
must name a folder.

Setting `HPR_OFFLINE` to anything but empty or `0` makes every `hpr` command answer from the
cache alone, as each command's `--offline` does. It's for a script, or a field laptop, that must
not reach the network.

## How it is checked

The tests in [`crates/hpr-net/tests/offline.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-net/tests/offline.rs)
replay a hand-written sample from a folder:

- The offline test gives the client a transport that fails the test if it's ever called. Then the
  test asks for a URL before and after it's cached, fresh and thirty days stale.
- Offline, a corrupt entry is an error; online, it's fetched again and overwritten.
- The checked fetch is tested through Open-Meteo's source
  ([Launch-day weather](weather.md#how-it-is-checked)). An answer with an hour's values missing
  isn't saved, and an earlier good copy comes back and stays saved.
- The soundings' source is tested the same way
  ([Weather-balloon soundings](soundings.md#how-it-is-checked)).
- NOAA's forecasts refuse, and don't save, a file for another run or hour than the one asked for
  ([NOAA forecasts: GFS and RAP](nomads.md#how-it-is-checked)).
- The elevation source refuses an answer with no heights, and a lookup made once works offline
  ([A launch site's elevation](elevation.md#how-it-is-checked)).
- The motor-stock source refuses, and doesn't save, a motor's page that holds another motor. The
  ThrustCurve.org source does the same with a download of another motor's file
  ([Motor stock and prices](motor-stock.md#how-it-is-checked)).

The cache's own tests check that a saved body reads back, and that another URL's entry in the same
file reads as a miss. They check the hash that names each file against its published test
values. It's FNV-1a, a standard 64-bit hash, so names stay the same on every platform. The cache
folder rules are checked for each system with a made-up environment, `HPR_CACHE_DIR` included; the
`XDG_CACHE_HOME` case runs only on Unix test machines.

The API reference for [`hpr_net`](api/hpr_net/index.html) has a runnable example.

The HTTP tests in [`crates/hpr-net/tests/http.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-net/tests/http.rs)
start a small web server inside the test, serving the same sample on the computer's own loopback
address (`127.0.0.1`). Nothing leaves the machine, and the tests turn off any proxy the
environment names. They check that:

- a fetch saves the sample in the cache, and a second fetch inside the time to live sends no
  request;
- offline mode answers from the cache without a request while the server is still running;
- a compressed answer arrives unpacked, and the request names `fusionspace-hpr` and asks for gzip;
- a redirect is followed and saved under the address asked for;
- a 404 and a 304 are refusals and save nothing;
- an answer one byte over the limit is refused and one at the limit passes;
- a megabyte of zeros that compresses to under 64 KiB is refused at a 64 KiB limit;
- a server that never answers is cut off at a 0.3 s limit. The test requires under 5 s, and the
  server stalls for 10 s;
- a timeout of `Duration::MAX` (the usual way to say "no limit"), which the transport treats as
  30 days, doesn't crash;
- when the server hangs up without answering, an old copy comes back marked stale, with the
  reason.

The refusals are tested in [`crates/hpr-net/tests/refusals.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-net/tests/refusals.rs),
at ThrustCurve.org's two addresses, its search and its download. The test server sends
[answers written by hand](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-net/tests/fixtures/refusals/README.md)
after the HTTP standards: 401, 403, 404, 410, 429 with and without a `Retry-After`, and 503. None was
captured from ThrustCurve.org, so what it would send isn't known, except that it answered 503 for a
time on October 24, 2026. The tests note the wait instead of sleeping through it. They check that:

- each refusal gives the saved copy, marked stale with the reason, or with no copy the error, and that
  the server counts one request for that address, or two after a short wait;
- five motors looked up send one request in all after a 401, a 403, a 429 with no wait or a long one,
  or a 503 that asks for a long wait, and five after a 404, a 410 or a 503 with no wait;
- a refused search sends no download;
- the service is asked again when its wait is over, and not a second before.

[`crates/hpr-cli/tests/network.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-cli/tests/network.rs)
runs `hpr sim` online, with every proxy variable pointing at a counter on the same machine. A design
with a bundled motor makes no connection. A design whose motor no catalog holds makes one. The counter
sees only connections that obey those variables, and the one way `hpr` fetches does.

## What it leaves out

- One retry at most, and only when a service asks for a short wait
  ([above](#when-a-service-refuses)). A fetch that gets no answer is tried once.
- It can't send a key. If ThrustCurve.org or another service starts to want one, HPR Sim can't fetch
  from it until a new version can.
- Plain, unencrypted `http://` addresses are accepted; nothing forces HTTPS.
- The 60 s limit covers the whole transfer, so a large answer on a slow connection can time
  out. Raise it in `HttpConfig`.
- No test makes an encrypted (HTTPS) connection. The test server speaks plain HTTP, since a local
  encrypted server would need certificates made for the test. One manual run on a Mac fetched a
  real Open-Meteo forecast over HTTPS. The same run refused a site with an expired certificate
  ([the decision record on HTTP over the cache](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0118-m5-1b-http-over-the-cache.md)).
- Freshness comes only from the source's TTL: a server's cache headers are ignored, and the cache
  key is the URL alone.
- If saving a fetched body fails (a full disk, a read-only folder), the fetch fails too.
- Nothing prunes old entries, and nothing locks the cache. Each file is written whole under a
  temporary name and renamed, so no file is ever half written. But two programs saving the
  same URL at once, or a crash between the two renames, can leave a body beside another fetch's
  time. Temporary files a crash leaves behind aren't cleaned up.
