# Privacy

See what FusionSpace HPR sends over the network, what it keeps on your computer and how to delete
it.

This page covers every release of FusionSpace HPR's simulator, HPR Sim: the `hpr` command line,
the Rust library and the Python package. It covers this website too.

> **How far to trust it.** This page was written on December 13, 2026, from a reading of every
> request in the program's source.
> [Tests in `privacy.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-net/tests/privacy.rs)
> hold the page to the program's services and to the requests they list: a new host
> in a web address, or a new parameter or header on a listed request, fails them. Another
> test holds the list of commands below to the program.
> [Online data and the cache](online-data.md) has the technical detail.

HPR Sim collects nothing about you. It has no accounts, analytics, telemetry, crash reports or ads.
It never uploads your designs, flight logs or results. It goes online only to answer a command you
ran, and then it asks a public data service for what that answer needs and nothing more.

## When it goes online

HPR Sim goes online when a command needs data it doesn't have yet. That's a launch day's weather,
a site's elevation, or a motor's thrust curve, stock or price. The simulation itself never touches
the network. These commands can:

- `hpr weather` fetches weather, unless it reads a file you name.
- `hpr motors search`, `hpr motors fetch` and `hpr motors update` fetch motor data.
- `hpr sim`, `hpr mc`, `hpr compare`, `hpr fit` and, with `--design`, `hpr analyze` fetch a thrust
  curve when neither your design file nor the bundled catalog has it. They send the motor's maker and
  name, as you gave them or as your design file has them.
- `hpr compare` and `hpr fit` also fetch the launch day's weather when you give `--launch-time`. If
  you don't type the launch site, they take it from the GPS fixes in your flight log. With
  `--launch-time log` they take the hour from the log too. So the place you launched from, and
  the day and hour, are sent. The log itself isn't.

No command asks for a site's elevation. Only a program that uses the Rust library can.

Nothing runs in the background. HPR Sim doesn't check for updates, and it doesn't report errors or
usage.

The `--offline` flag keeps a command off the network. Setting the environment variable
`HPR_OFFLINE` to `1` does the same for every command. HPR Sim then answers from its cache alone.

The Python package never goes online, since it's built without the network code. The Rust library
goes online only with its `net` feature, which is off unless you turn it on. Even then, it fetches
only when your program asks it to.

## What it sends, and to whom

Each request goes to one of five services, at an address that uses HTTPS. It carries what the
question needs, listed below. It also carries a `User-Agent` line with the program's name and
version, such as `fusionspace-hpr/0.1.0 (+https://hpr.fusionspace.co)`. Like any web request, it
shows the service your IP address, or your proxy's if you set one. It carries no cookie, account,
key or other identifier.

- [Open-Meteo](https://open-meteo.com) gives weather and ground elevation. For weather, HPR Sim
  sends the site's latitude and longitude, rounded to 5 decimal places: about 1 m (3.3 ft). When
  the site comes from your flight log, that can be your launch pad to within the GPS's own error. It also
  sends the day, the first and last hour wanted, which weather values, and the weather model's name if you
  gave one. With `--historical` or `--launch-time` the request goes to
  `historical-forecast-api.open-meteo.com`, and otherwise to `api.open-meteo.com`. For elevation,
  it sends the latitude and longitude alone.
- The US National Weather Service's [NOMADS server](https://nomads.ncep.noaa.gov) gives NOAA's GFS
  and RAP forecasts. HPR Sim sends the edges of a box around the site, 0.6° of latitude and of
  longitude across. The box is centered on the site, so its edges give the site to about
  1 km (0.6 mi). It also sends the forecast's run and hour.
- The [University of Wyoming](https://weather.uwyo.edu/upperair/sounding.shtml) gives
  weather-balloon soundings. HPR Sim sends a launch station's number, the date and hour, and the
  sounding's format. A launch station is a public weather station, not your site.
- [motor.fusionspace.co](https://motor.fusionspace.co), FusionSpace's own service, gives motor
  stock and prices. HPR Sim asks for its list of motors, all of them or those in stock. The Rust
  library can also ask for one motor by its maker and designation.
- [ThrustCurve.org](https://www.thrustcurve.org) gives motor records and thrust curves. HPR Sim
  sends a search by maker and name, a request for the whole list, or a motor's ThrustCurve.org ID.
  The Rust library can also search by impulse class.

HPR Sim sends these requests for one purpose: to answer the command you ran. They go straight to
each service, and FusionSpace sees only the ones made to motor.fusionspace.co. Cloudflare hosts
that service and handles its requests for FusionSpace, which uses them only to run the service.

Each service keeps and uses what it receives under its own terms:
[Open-Meteo's](https://open-meteo.com/en/terms),
[the National Weather Service's](https://www.weather.gov/privacy),
[ThrustCurve.org's](https://www.thrustcurve.org/info/privacy.html),
[motor.fusionspace.co's](https://motor.fusionspace.co/privacy) and
[Cloudflare's](https://www.cloudflare.com/privacypolicy/). For the University of Wyoming's, see
[its website](https://www.uwyo.edu).

## What it keeps on your computer

HPR Sim saves each answer in a cache folder on your computer, with the address it came from. So
the cache shows which sites, times and motors you looked up to anyone who can read your files.
The commands and libraries keep no other data: no settings, history or logs. They write other files
only where you tell them to, such as a recording or an export.

[The app](app.md) keeps one small settings file: your units, your theme and where the last eight
files you opened are. It sends nothing. The file is `settings.json`, in the folder
`co.fusionspace.hpr`:

- on macOS, under `~/Library/Application Support`;
- on Windows, under `%APPDATA%`;
- on Linux, under `$XDG_CONFIG_HOME`, or `~/.config` when that variable isn't set.

The system's web view, which draws the app's window, keeps files of its own on your computer too:

- on macOS, in folders named `co.fusionspace.hpr`, or `fusionspace-hpr` for a program run straight
  from its build, under `~/Library/WebKit` and `~/Library/Caches`;
- on Windows, under `%LOCALAPPDATA%\co.fusionspace.hpr`;
- on Linux, in `co.fusionspace.hpr` under `$XDG_DATA_HOME`, or `~/.local/share` when that variable
  isn't set.

Run in a browser instead, the app keeps your units and theme in that browser's storage.

The simulator's cache folder is:

- on macOS, `~/Library/Caches/co.fusionspace.hpr`;
- on Windows, `%LOCALAPPDATA%\FusionSpace\hpr\cache`;
- on Linux and other Unix systems, `$XDG_CACHE_HOME/fusionspace-hpr`, or
  `~/.cache/fusionspace-hpr` when that variable isn't set;
- wherever you choose, if you set the environment variable `HPR_CACHE_DIR`.

An answer stays fresh for a time that depends on its source. That's an hour for an
Open-Meteo forecast, a motor's stock or a balloon sounding less than a day old, and a day for an answer
from ThrustCurve.org. It's 30 days for a GFS or RAP forecast, Open-Meteo's archive of past forecasts or
an older sounding, and a year for a site's elevation. Online, HPR Sim fetches a stale answer again.
Offline, it uses the old one and says so. Nothing deletes old answers: the cache keeps everything
until you delete it.

To delete what the commands and the libraries keep, delete the simulator's cache folder. HPR Sim
fills it again the next time it fetches. If you use the app, also delete the folders listed for it
above: the one that holds `settings.json` and the web view's. If you ran the app in a browser, clear
that site's data there.

## This website

This site, hpr.fusionspace.co, is a set of static pages that GitHub Pages hosts. It sets no
cookies, runs no analytics or ads, and loads nothing from other sites. Your browser remembers your
color theme and whether the sidebar is open, in its own storage. Until you close the tab, it also
remembers how far down the sidebar was scrolled and whether you last used a link in it. None of that
leaves the browser.
The short notice under the page's header is picked by your browser from today's date, with no
look-up of where you are. To hide a notice, press the × at its end. It stays hidden in this
browser until its dates next come round, and other notices still show. For that your browser
keeps the notice's name and the day it began, and neither leaves it. If you clear this site's
data, or your browser blocks storage, the notice can show again sooner.
GitHub serves the pages and sees what any web request carries, such as your IP address. It handles
that under
[GitHub's privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).

## Downloads

HPR Sim comes from [GitHub's releases](https://github.com/nrdptel/fusionspace-eridanus/releases),
[PyPI](https://pypi.org/project/fusionspace-hpr/) and
[crates.io](https://crates.io/crates/fusionspace-hpr). Homebrew, Scoop, winget and `cargo binstall`
download the command line from GitHub. PyPI holds the Python package, and crates.io the source of the
Rust library and the command line. Each handles your download under its own privacy
policy. They tell FusionSpace how many times a release was downloaded, never who downloaded it.

## Changes and questions

A release that changes what HPR Sim sends or keeps changes this page in the same release. The
page's history is its
[source's history on GitHub](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/privacy.md).
It last changed on December 31, 2026.

Questions about privacy go in an
[issue on GitHub](https://github.com/nrdptel/fusionspace-eridanus/issues).
