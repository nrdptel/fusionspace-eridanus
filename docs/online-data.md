# Online data and the cache

See how HPR Sim fetches weather, elevation and motor data over the network, and how its cache keeps
those answers working offline.

This page covers `hpr-net`, the one crate that uses the network, and the cache that makes its
answers work offline. It's for anyone who will pull weather, elevation or motor data into a
flight. At the field, start with [At a launch site](#at-a-launch-site).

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
> measurement by HPR Sim. Each answer says how fresh it is. The crate's tests replay answers recorded from
> each of the six sources and a few written by hand. They come from a folder and from a web server on the
> test machine, never the network.
>
> HTTPS to the real services was checked by hand, not in CI: against Open-Meteo, then through
> [`hpr weather`](cli.md#hpr-weather) against its four online sources. When it matters, rely on the source
> itself and on the day's conditions at the field, not a cached copy.

## At a launch site

A field's network can be slow, half there or gone, so do the fetching before you leave:

1. **Save the forecast to a file,** with `hpr weather … --output day.json`. `hpr sim --weather day.json`
   then flies it with no network. Give it `--elevation` too, your pad's height, which must lie within the
   forecast's heights. The file doesn't keep the date it was fetched
   ([#1263](https://github.com/nrdptel/fusionspace-eridanus/issues/1263)), so put that in its name.
2. **Fly the design once online,** with each motor you may fly. That saves any thrust curve the bundled
   catalog lacks.
3. **Run the same commands again with `--offline`.** A saved copy answers the same question only. Another
   launch hour, site, forecast model or motor isn't in the cache.

The times below are the program's limits on the main branch, and no release has them yet. With release 0.2, use
`--offline`.

At the field, `--offline` or `HPR_OFFLINE=1` answers from the cache at once. Online, a command ends in the
time below, whatever the network does:

| the network | the longest a command waits on one service |
|---|---|
| gone, or can't reach the service | 40 s: 20 s to find it and 20 s to connect. The service isn't asked again for 30 s |
| connects, then goes quiet or sends a byte at a time | 60 s, and the service isn't asked again for 30 s. If the answers before it were slow, the next row's time |
| slow, but each request is answered | two minutes: after 60 s in all it asks for nothing more, and lets the request under way finish |
| the same, for `hpr motors update`, which makes many requests | 11 minutes. What it read is saved for a day, so running it again goes on from there |

`hpr compare` and `hpr fit` can ask two services: ThrustCurve.org for a motor and, with `--launch-time`,
Open-Meteo for that day's weather. Each has its own time, so the two can add up. `hpr sim` fetches a motor only. After any of
these, a saved copy answers, marked stale with its date and the reason. With no copy, the command fails and
says why.

Other things go wrong there too:

- **A network that wants you to sign in** answers in the service's place. Its certificate is refused, and
  the help says to sign in from a browser. Nothing it sent is saved or used.
- **An answer cut short** is an error, not the part that came, with one exception. A service may send an
  answer that ends only where its connection does. A University of Wyoming sounding sent so, and cut exactly at the end of a
  line, is accepted with its top missing, unless it's only the start of a copy you saved. Then the
  copy stays and answers. So check the highest level it prints.
- **A wrong clock,** far enough off, makes a site's certificate fail the check of its dates, and the help says to set the date and
  time. A saved copy dated after the clock says that one of the two dates is wrong. A clock that is only
  days slow makes an old copy look newer than it is, and nothing can tell.
- **A full disk, or a cache folder that can't be written:** the answer is used, and the output says that it
  wasn't saved and why. `hpr motors fetch` then fails, with exit status 1, since the motor may not fly
  offline.
- **A damaged copy** isn't used. Each copy carries a check of its own bytes, but for those that
  release 0.2 or earlier saved. Online it's fetched again, and
  offline the error names the file, or says that nothing is saved.

## What it promises

The simulation itself never touches the network ([the architecture's pure-core rule: no filesystem, network or clock](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/ARCHITECTURE.md#principles)).
Anything fetched from the internet goes through a *client*. The client puts a *cache* (a folder of
saved responses) in front of a *transport* (the thing that fetches). It runs in one of
two modes:

- **Online:** if the cache holds a fresh copy, the client returns it without fetching. Otherwise it
  fetches, saves the response, and returns it. If the fetch fails or the service refuses it
  ([below](#when-a-service-refuses)) and an old copy exists, it
  returns the old copy, marked stale, with the reason. With no old copy, it
  returns the fetch's error. A response that can't be saved, on a full disk for one, is returned
  all the same, with the reason it wasn't saved.
- **Offline:** it never calls the transport. It returns whatever the cache holds, marked stale if
  it's old, or an error saying the URL isn't cached.

Each answer says how fresh it is (`Fetched`, `Cached` or `Stale`) and when it was fetched. It
gives the data source's attribution, the credit line its terms ask you to show with the data.

A data source can also give the client a check, its own parser (`Client::fetch_checked`). Then an
answer the parser refuses is never saved, so it can't take a good copy's place. Examples are an
error page sent as a success and a forecast whose hours are still empty. A web page in the place of
data, such as a network's sign-in page, is refused in those words. Online, a good copy that
has gone stale comes back instead, with the reason; with no copy, the fetch fails. A saved copy
the check refuses counts as missing online, and is the error offline.

### How long a copy stays fresh

Each source has a *time to live* (TTL): how many seconds a saved copy counts as fresh. A copy
exactly one TTL old is no longer fresh: online it's fetched again, offline it comes back marked
`Stale`. A copy dated later than the time asked is never fresh, and says that its date or the
computer's clock is wrong.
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
| encryption (TLS) | rustls, a TLS library written in Rust, with Mozilla's list of trusted certificate authorities built in: no OpenSSL, and the computer's own certificate store is not read | tests against a server with a certificate that is trusted, untrusted, expired and not valid yet; one manual fetch |
| time allowed | 60 s for the whole request: finding the host, connecting, redirects and reading; at most 30 days. Inside that, 20 s to find the host and 20 s to connect | tests, at limits of 0.3 s to 2 s, over HTTP and HTTPS; finding the host isn't tested |
| largest answer | 64 MiB, counted after any unpacking; one byte more is refused | a test, at and one byte past a limit set to the sample's size |
| compression | asks for gzip and unpacks it | a test |
| error status | anything but a 2xx success, such as 404 or 304, is a refusal ([below](#when-a-service-refuses)) | a test each for 401, 403, 404, 410, 429, 503 and 304 |
| redirects | followed, up to ten, but never from an encrypted address to an unencrypted one; the cache files the answer under the address you asked for | a test each for one redirect, one that never ends, and one out of encryption |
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
as the client does, which on the command line is one command. So when the refusal is a 401, a 403 or a 429 with no wait, a design
with five motors the bundled catalog lacks sends ThrustCurve.org one request, not five, and the next command
asks again. A program that keeps one `Client` makes a new one to ask again.

A service that can't be reached at all is left alone the same way, for a wait of 30 s
([At a launch site](#at-a-launch-site)).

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
that matches a `.ork`'s motor. If the list that may hold it can't be had, as ThrustCurve.org refuses it or
the network goes, and the cache has no copy, another of the motor's files is taken, if it has one. A
warning names both files and gives the reason.

### Settings and certificates

The time and size limits, and whether to use the environment's proxy, are fields of
[`HttpConfig`](api/hpr_net/struct.HttpConfig.html). Start from `HttpConfig::default()`, change a
field (for example `config.timeout = Duration::from_secs(300)`), and pass it to
`Http::with_config(config)`. These bound one request. A program that makes several bounds them all with
[`Client::with_patience`](api/hpr_net/struct.Client.html#method.with_patience), as the command line does.

The computer's certificate store isn't read. So a network that inspects encrypted traffic with
its own certificate (common on company and school networks) makes every HTTPS fetch fail, with the same
help as a network that wants you to sign in. There's no setting yet to add a certificate.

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

[`launch_site.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-net/tests/launch_site.rs),
beside it, holds what [a launch site](#at-a-launch-site) does to a fetch. A server goes quiet, sends a
byte at a time, cuts its answer short, redirects without end or answers with a sign-in page. The
network goes before a look-up and in the middle of one, the cache can't be written, and the clock is
wrong. In `hpr`'s own tests, most commands that go online are run whole with the network gone, and with a
cache that can't be written. Two are run with a certificate refused and with a sign-in page.

The cache's own tests check that a saved body reads back, and that another URL's entry in the same
file reads as a miss. They cut a saved answer at every length and change each of its bytes in turn:
none reads as an answer. One writer cut off and two writers at once leave a whole answer. They check
the hash that names each file against its published test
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
- Plain, unencrypted `http://` addresses are accepted from a program that gives one. Every service here
  is asked over HTTPS, and a request sent so is never redirected out of it.
- The 60 s limit covers the whole transfer, so a large answer on a slow connection can time
  out. Raise it in `HttpConfig`.
- An answer that ends only where its connection does, encrypted or not, can't be told from a whole one when it's cut short. Its
  source's own check may still refuse it, and one that is only the start of the saved copy never replaces it.
  Should a service shorten an answer for good, delete the saved file.
- Freshness comes only from the source's TTL: a server's cache headers are ignored, and the cache
  key is the URL alone.
- Nothing prunes old entries, and nothing locks the cache. Each answer is one file with its address, its
  date and a check of its bytes. It's written whole under a temporary name and renamed, so of two
  programs saving one address at once, one's answer stands whole. A temporary file that a crash leaves
  behind isn't cleaned up. Release 0.2 and earlier saved an answer as two files. Those are still read, though
  a release that old doesn't read the new ones.
