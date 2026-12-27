# NOAA forecasts: GFS and RAP

Fetch NOAA's GFS and RAP forecasts over a launch site and fly a rocket through the weather they
predict.

These are the United States weather service's own forecasts. NOAA's National Centers for
Environmental Prediction (NCEP) run two weather models whose output HPR Sim reads:

- The **Global Forecast System (GFS)** covers the whole Earth on a grid of cells a quarter of a
  degree across, about 28 km (17 mi).
- The **Rapid Refresh (RAP)** covers the contiguous United States and nearby parts of Canada and
  Mexico, on a grid of cells 13 km (8.1 mi) across. It's started again every hour.

The simulator asks NOAA's download server, NOMADS (NOAA Operational Model Archive and Distribution
System), for a small piece of one forecast around the site. The piece arrives as a
[GRIB2](glossary.md#grib2) file, the World Meteorological Organization's binary format for weather
on a grid. The simulator reads it with its own decoder.

The result is a [sounding](glossary.md#sounding): temperature, pressure, humidity and wind at a
column of heights. The sounding runs from the ground up to about 31 km (102,000 ft) in GFS or
16 km (52,000 ft) in RAP. You can also download a whole GFS file and read it offline
([A whole GFS file](#a-whole-gfs-file)). That file's sounding goes up to about 79 km
(259,000 ft).

This page is for anyone who wants a flight in a named NOAA model's forecast. Open-Meteo's choice
of model is on [Launch-day weather](weather.md), and a weather balloon's measurement on
[Weather-balloon soundings](soundings.md).

> **How far to trust it.** A weather model's forecast, read as the model wrote it.
>
> - HPR Sim's decoder gives every value in the two recorded files that ecCodes, the European weather
>   center's reference decoder, gives. All 6,123 agree within 3e-16, relatively ([how it is
>   checked](#how-it-is-checked)).
> - A whole GFS file reads ([A whole GFS file](#a-whole-gfs-file)): all 746,770,303
>   values of one are within 5e-16, relatively, of ecCodes', checked once outside CI.
> - Four public RAP fields packed as JPEG 2000 images match ecCodes in CI
>   ([Files in JPEG 2000](#files-in-jpeg-2000)). No whole RAP file has been tried.
> - How good a forecast is depends on the model, and nothing here measures that. No forecast has
>   been compared with a weather balloon or a flight log.

In the recorded files, the difference from ecCodes is one rounding in the last binary digit. The
profile gives back those values, interpolated to the site, at every level it keeps. CI checks
eight messages of the whole GFS file, and the 182,443 grid points of the four RAP fields, packed
as JPEG 2000 images as in RAP's whole files. The whole GFS file's profile at Spaceport America is
the recorded cut's to 2e-7, by a test skipped in CI, since CI doesn't have the file. The tests
replay two recorded answers. The live connection to NOMADS isn't tested in CI.

The pad sits on the model's smoothed ground. At Spaceport America the two recorded weather files
put that ground at 1,476 m (4,843 ft) in GFS and 1,429 m (4,688 ft) in RAP. Open-Meteo's sounding
puts it at 1,400 m (4,593 ft), as in [Launch-day weather's example](weather.md#an-example).

Code: `hpr_net::nomads` ([API reference](api/hpr_net/nomads/index.html)), with the decoder in
`hpr_io::grib2` ([API reference](api/hpr_io/grib2/index.html)). It was written for
[the third weather increment](decisions-and-roadmap.md#m5-2c). Later increments extended it
[to whole GFS files](decisions-and-roadmap.md#m5-2d2) and
[to JPEG 2000](decisions-and-roadmap.md#m5-2d3). It needs the `net` feature of the `hpr` crate.
The choices are in three decision records:

- [GFS and RAP from NOMADS' grib filter, read by an in-house GRIB2 decoder](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0121-gfs-and-rap-from-nomads-grib-filter-read-by-an.md)
- [Complex packing, and a whole GFS file](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0123-complex-packing-and-a-whole-gfs-file.md)
- [JPEG 2000 packing](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0124-jpeg-2000-packing-through-hayro-jpeg2000.md)

## What the simulator asks for

A forecast comes from a *run*: the model starts from the weather observed at one hour, its
[cycle](glossary.md#forecast-run-cycle), and steps forward. Each *forecast hour* is the forecast
for that many hours after the cycle. Times are in UTC (universal time, the time at Greenwich) and
given in seconds since 1 January 1970 UTC (Unix time). Pressures are in hectopascals (hPa, 100 Pa;
sea-level pressure is about 1,013 hPa). A *pressure level* is a height named by the pressure there.

| model | grid | runs start | forecast hours | pressure levels asked for |
|---|---|---|---|---|
| GFS | 0.25° of latitude and longitude, the whole Earth | every 6 hours (00, 06, 12, 18 UTC) | every hour to 120, then every third hour to 384 | 28, from 1,000 to 10 hPa, about 31 km (102,000 ft) |
| RAP | cells 13 km (8.1 mi) across, on a [Lambert conformal](glossary.md#lambert-conformal-projection) map of the contiguous United States and nearby parts of Canada and Mexico (not Alaska or Hawaii) | every hour | every hour to 21; to 51 only from the 03, 09, 15 and 21 UTC runs | 37, from 1,000 to 100 hPa in steps of 25, about 16 km (52,000 ft) |

`NomadsRequest::new(latitude, longitude, model, cycle, forecast_hour)` says what to ask for, and
it can't fail. The request's `url()`, and so `nomads::fetch`, refuse a cycle the model doesn't run
or a forecast hour its run doesn't have. `NomadsModel::has_forecast_hour(cycle_hour, hour)` says
which hours a run has.

The simulator picks neither for you. To fly at 18 UTC, ask for GFS's 00 UTC run at hour 18, say,
or RAP's 12 UTC run at hour 6. A site outside the model's grid is refused once the answer arrives.

The request's address is NOMADS' *grib filter*. It's a web form that cuts chosen variables, levels
and a box of latitude and longitude out of a run's file. The simulator asks for a box 0.3° each
way around the site. The box holds 9 GFS or about 25 RAP [grid points](glossary.md#grid-point),
among them the four around the site. That's about 28 KB for GFS and 40 KB for RAP.

The box's edges are written to hundredths of a degree, worked out from the site rounded to
5 decimals, about 1 m (3.3 ft). Your program keeps the site in radians and turns it back into
degrees, which can change its last digits. The rounding absorbs that: a site given to 8 decimals
or fewer asks for the same box and finds its saved answer. The simulator asks for:

| variable | where |
|---|---|
| [geopotential height](glossary.md#geopotential-height) | the ground (the model's terrain) and each pressure level |
| pressure | the ground |
| temperature and relative humidity | 2 m (6.6 ft) above the ground and each pressure level |
| wind, as two components | 10 m (33 ft) above the ground and each pressure level |

GRIB2 fixes each variable's unit, so there are no units to check. The filter also sends the
ground's own (skin) temperature, since the request asks for temperature at the surface. The
simulator decodes it but doesn't use it. With the skin temperature, a cut holds 147 GFS or 192 RAP
[messages](glossary.md#grib2), one variable on one level each. A cut of more than 1,000 is refused
unread.

The answer goes through `hpr-net`'s cache ([Online data and the cache](online-data.md)).
`nomads::fetch(&client, &request, now)` takes the time now, in Unix seconds, to judge how fresh a
saved copy is. A run's files don't change once NOAA writes them, so a saved copy stays fresh in
the cache for 30 days.

NOMADS keeps only recent runs. On September 30, 2026 its grib filters listed 10 days of GFS runs and 2 of
RAP. So a past launch needs a copy saved while NOMADS still had it. A run appears on NOMADS some
hours after its start time. NOMADS limits how often you can ask, so keep to that.

Offline mode answers from the disk only. Only an answer that decodes, makes a sounding, and is for
the run and hour asked for is saved. So a bad answer can't replace a good copy.

NCEP's forecasts are U.S. government works, free of copyright. Every answer carries the credit
"Forecast data from NOAA/NCEP (GFS, RAP), via NOMADS". Show it wherever you show the forecast.

## How the answer becomes a sounding

**Between grid points.** A model gives each value only at its grid points. The simulator takes the
four around the site and blends them *bilinearly*. Each point's weight grows as the site nears it,
in the grid's own rows and columns. The four weights add up to 1.

A cut is refused and not saved when its grid steps and projection aren't the model's. GFS's grid
has steps of 0.25° of latitude and longitude, and RAP's has cells 13,545 m (44,439 ft) across,
on a map whose central meridian is longitude 265° E.

**The ground** is at the model's terrain height at the site. It takes the surface pressure, the
2 m (6.6 ft) temperature and humidity, and the 10 m (33 ft) wind. Putting the 10 m (33 ft) wind at
the ground makes it the wind on the launch rail. The profile doesn't jump from there to the lowest
level's wind above it ([a Loft lesson](decisions-and-roadmap.md#l6): a forecast profile that
stepped at its lowest level). Open-Meteo's page does the same.

**Levels below the ground are left out.** The models give every level everywhere, inventing values
beneath high ground. A level is kept only when its pressure is below the ground's and its height is
above the ground. A level is left out too when a value is missing at any of the four grid points,
or when one of its five values isn't in the file at all.

**A level no air on Earth has is left out.** One changed bit in a file can make a wind of
18,882 m/s (42,238 mph). So a level is left out when a number is past the Earth's records, or when its
height or temperature doesn't fit its neighbors'. A file whose ground is so, or half its
levels or more, is refused. When one mistaken unit explains the numbers, the refusal says so, such as
pressures in hPa read as Pa
([the limits, and where they come from](physics/atmosphere.md#could-these-levels-be-air-on-earth)).

At Spaceport America, a site about 1,400 m (4,593 ft) above sea level, six levels are underground
in each model. They're the pressure levels from 1,000 to 850 hPa in GFS and 1,000 to 875 hPa in
RAP. GFS keeps 22 of its 28 levels and RAP 31 of its 37. The profile lists every level it left
out, and why.

**A file that claims too many points is refused.** A file of 90 kB can claim a thousand fields
of millions of points each. A file may hold 300 million points in the fields read, counted before
any is decoded. From a whole GFS file the profile reads 211 of its fields, each
of 1,038,240 grid points. That is 219 million.

**Heights.** GRIB2 gives heights in geopotential meters. The simulator converts them to heights
above sea level at the site's latitude. It uses the World Meteorological Organization's formula
(WMO-No. 8 eq. 12.16, as the [atmosphere page](physics/atmosphere.md) explains).

The model's terrain height is also given in geopotential meters and converted the same way. At
this latitude that adds about 2 m (6.6 ft): the 1,474.5 gpm from GFS's weather file becomes
1,476.4 m (4,844 ft). Were the model's terrain really a height above sea level, as for
[Open-Meteo's elevation](weather.md#how-the-answer-becomes-a-sounding), the ground would sit that
much too high.

**RAP's winds are turned to east and north.** RAP's map is a cone unrolled flat (a
[Lambert conformal](glossary.md#lambert-conformal-projection) projection). RAP gives each wind as
two components along its map's rows and columns, not east and north.

"Up" on that map points true north only along 95° W, one line of longitude. Elsewhere the lines of
longitude lean towards the map's center. So the map's "up" is turned from true north by an angle
that grows with the distance from the 95° W line:

$$
\begin{aligned}
\theta &= n\,(\lambda - \lambda_0), \\
n &= \sin 25^\circ, \\
\lambda_0 &= 265^\circ\ (95^\circ\,\mathrm{W})
\end{aligned}
$$

Here $\lambda$ is the site's longitude, and 25° N is where RAP's cone touches the Earth. At Spaceport
America, 106.97° W (253.03° E),

$$
\begin{aligned}
\theta &= 0.4226 \times (253.03^\circ - 265^\circ) \\
&= -5.06^\circ,
\end{aligned}
$$

so the map's "up" points west of true north by an angle of 5.06°. The simulator turns the wind by
that angle, with
$u$ and $v$ the components along the map's rows and columns:

$$
\begin{aligned}
\mathrm{east} &= u \cos\theta + v \sin\theta, \\
\mathrm{north} &= -u \sin\theta + v \cos\theta
\end{aligned}
$$

Left unturned, a 20 m/s (45 mph) wind would be about 1.8 m/s (4.0 mph) off sideways (20 m/s × sin
5.06°). The components are blended between grid points first and turned once, at the site. Across
one 13 km (8.1 mi) cell, $\theta$ changes by about 0.06°. GFS gives its winds east and north
already.

**Humidity** is taken as relative to liquid water, as for Open-Meteo. If NCEP's models give it
relative to ice at cold levels, the density there moves by under 0.1%
([Launch-day weather](weather.md#how-the-answer-becomes-a-sounding) explains the bound). A
humidity of more than 100% is kept in the level as given and taken as 100% in the sounding, and one
below zero is taken as zero.

**Between levels** the sounding works as for any other: the temperature and humidity are linear,
and the pressure is hydrostatic. The wind is interpolated by its speed and direction. Pass
`WindInterpolation::Components` to interpolate its east and north parts instead, as
[RocketPy](glossary.md#rocketpy) does.

## An example

[`crates/hpr/examples/nomads_forecast.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/nomads_forecast.rs)
fetches both models' forecasts for Spaceport America at 18 UTC (noon local) on 30 September 2026.
They're GFS's 00 UTC run at hour 18 and RAP's 12 UTC run at hour 6. It flies Calisto (one of the
[example rockets](glossary.md#example-rockets)) through each, without its parachutes. It makes
these calls:

1. `Client::new(transport, Cache::new(folder), Mode::Online)` sets up the fetching. A real
   program passes `hpr_net::Http::new()` as the *transport* (what fetches) and keeps its cache in
   `Cache::platform_dir()`. This one never uses the network: a stand-in transport answers with
   the two files recorded for the tests.
2. `NomadsRequest::new(latitude, longitude, NomadsModel::Gfs, cycle, 18)` says what to ask for
   (and `NomadsModel::Rap` for RAP), and `nomads::fetch(&client, &request, now)` fetches it and
   reads it at the site. Here it reads the two recorded forecasts, as a real program would fetch
   them.
3. `profile.sounding(WindInterpolation::SpeedDirection)` makes the sounding, and
   `sounding.wind()` its wind.
4. `hpr_sim::Environment::new(earth, sounding, wind)` puts both in a flight's environment.

It prints each model's ground and, above it, the standard pressure levels 850, 700, 500, 250 and
100 hPa.
Heights are in meters above sea level. The wind's direction is where it blows from, clockwise from
north. Then it prints where Calisto is at apogee: east and north of the pad, negative for west and
south.

Each flight starts on its own model's ground, and the standard-atmosphere flight on GFS's.
Run it from a copy of the repository with
`cargo run --example nomads_forecast -p fusionspace-hpr --features net`. It prints:

<!-- quote: crates/hpr/examples/nomads_forecast.output.txt -->
```text
Spaceport America, 2026-09-30 18 UTC
Forecast data from NOAA/NCEP (GFS, RAP), via NOMADS
freshness: Fetched
GFS: run of 00 UTC, hour 18: 22 levels kept, 6 left out
RAP: run of 12 UTC, hour 6: 31 levels kept, 6 left out
RAP's winds turned by -5.06° to east and north

GFS   level (hPa)   height (m)   temperature (°C)   humidity (%)   wind (m/s)   from (°)
              848         1476               19.3             42          5.5        242   the ground
              700         3077                2.8             90          7.3        262
              500         5720              -12.9             55         17.0        246
              250        10822              -32.7              1         45.8        230
              100        16741              -70.6             17         17.7        209

RAP   level (hPa)   height (m)   temperature (°C)   humidity (%)   wind (m/s)   from (°)
              854         1429               16.9             70          3.7        246   the ground
              850         1463               16.1             67          4.4        249
              700         3076                2.6             77          8.1        272
              500         5722              -12.0             39         20.5        242
              250        10822              -32.6              1         42.9        231
              100        16739              -70.8             10         13.0        211

Calisto to apogee      apogee (m above the pad)   east of the pad (m)   north (m)
GFS                                        2876.2                -250.8      -130.1
RAP                                        2874.4                -204.6       -83.4
standard, calm                             2860.0                  -5.3         0.0
```

`freshness: Fetched` means the answer came from the transport, not the cache. A second call within
the cache's 30 days would say `Cached`. GFS has no row for the 850 hPa pressure level because its
ground, at a surface pressure of 848 hPa, is above that level.

The two models agree closely aloft: at the 500 hPa pressure level their heights differ by 2 m
(6.6 ft) and their temperatures by 0.9 °C. Near the ground they differ more. GFS's ground is higher
by 47 m (154 ft) and warmer by 2.4 °C. Its wind at the ground is 1.8 m/s (4.0 mph) stronger.

Calisto climbs 14–16 m (46–52 ft) higher in either forecast than in the standard atmosphere with no
wind. At apogee it's west-southwest of the pad, upwind. The wind at the ground blows from the
west-southwest. The two soundings put it at 242° and 246°. A rocket just off the rail, still slow,
turns into the wind ([weathercocking](glossary.md#weathercocking)) and flies that way.

GFS's stronger wind near the ground turns Calisto further into the wind. Calisto ends 46 m (151 ft)
further west of the pad and 47 m (154 ft) further south than in RAP's forecast. How much of that
comes from the ground's wind and how much from the winds aloft isn't separated.

The calm flight's 5.3 m (17 ft) west of the pad is Earth's rotation, as on the
[Launch-day weather](weather.md#an-example) page. A climbing rocket is pushed west (the Coriolis
effect). Which model is nearer the air Calisto would have met isn't measured.

## Whole files offline

A whole downloaded GFS file reads with no network. Fields packed as JPEG 2000 images, as RAP's
whole files are, read too, though no whole RAP file has been tried.

### A whole GFS file

Instead of asking NOMADS for a cut, you can download a whole GFS file and read it offline. Do it,
for example, before driving out to a launch with no signal. NOMADS keeps the most recent runs, and
NOAA's open data bucket on Amazon's cloud older ones. A file holds one run's forecast for one hour
over the whole Earth, about 550 MB:

```text
https://nomads.ncep.noaa.gov/pub/data/nccf/com/gfs/prod/gfs.20260930/00/atmos/gfs.t00z.pgrb2.0p25.f018
https://noaa-gfs-bdp-pds.s3.amazonaws.com/gfs.20260930/00/atmos/gfs.t00z.pgrb2.0p25.f018
```

Here `20260930/00` and `t00z` are the run (00 UTC on 30 September 2026) and `f018` the forecast
hour. Only the files with a grid point every 0.25° (`pgrb2.0p25`) read. The smaller files, with
one every 0.5° or 1°, are refused. The
[command line](cli.md#hpr-weather) reads the file as it reads a saved cut, with the site you want:
`hpr weather gfs --latitude 32.99 --longitude -106.97 --cycle 2026-09-30T00Z --hour 18 --from
gfs.t00z.pgrb2.0p25.f018 --output profile.json`. It took about a third of a second on a Mac.

NCEP packs whole files more tightly than the grib filter's cuts, with GRIB2's *complex packing*.
The values are split into groups, each with its own smallest value and number of bits. Most fields
store the differences between neighboring values rather than the values (*spatial differencing*).

GRIB2 numbers these packings as templates 5.2 and 5.3. The simulator's decoder reads both. A whole
file also holds 743 [messages](glossary.md#grib2) where a cut holds 147:

- Totals and averages over a time span, such as the rain that fell in the last six hours. The
  simulator reads these, but the profile doesn't use them.
- Values for a layer between two heights, such as the humidity from the ground to mid-air. The
  simulator skips these, because they don't belong to one level.
- Every pressure level up to 0.01 hPa, so the profile goes on above 10 hPa, where a cut stops. In
  the profile the simulator writes from this file, the 0.01 hPa pressure level is 79.2 km
  (259,800 ft) above sea level. The highest levels are near the top of the model, and nothing here
  checks how good its forecast is there.

The grid runs all the way round the Earth, so the simulator joins its last column to its first. A
site between 359.75° and 0° of longitude still has four grid points around it. That's checked by
`a_grid_round_the_earth_wraps_its_columns` in `crates/hpr-net/tests/nomads.rs`.

For that run and hour at Spaceport America, the whole file's profile has the cut's 22 levels. Each
of their values is within 2e-7 of the cut's, relatively, and 13 more levels sit above them. Why
they differ at all: NOMADS packs its cuts again in fewer bits. Read with ecCodes, without HPR Sim,
the two files already differ by up to 3e-6, relatively, at the cut's grid points.

### Files in JPEG 2000

Some of NCEP's files compress each field as a picture. The packed whole numbers become a grayscale
image, stored in the JPEG 2000 image format (GRIB2's template 5.40). RAP's whole pressure-level
files are packed this way. The simulator decodes them with
[`hayro-jpeg2000`](https://crates.io/crates/hayro-jpeg2000), a JPEG 2000 decoder written in Rust.
Then it turns each whole number into a value, as it does for the other packings.

A *lossless* image gives back exactly the numbers packed into it. A *lossy* one gives back
approximations. The simulator reads lossless images of up to 21 bits a value, coded the way NCEP
codes them. The four RAP fields below have 6 to 16 bits. Anything else is refused, naming what it
is: a lossy image, one with more bits, or one coded some other way.

The limit of 21 bits comes from the decoder's arithmetic. It works in 32-bit floats, which keep
whole numbers exact only up to 16,777,216. Its intermediate sums run about 8 times larger than the
values. A field with a bitmap is stored as one row of its values. The decoder takes at most 60,000
in a row, so such a field of more values is refused too.

A picture has to be decoded whole, so reading one point decodes the whole field. Read all the
values you need in one go
([`Field::values_at`](api/hpr_io/grib2/struct.Field.html#method.values_at)), as `hpr weather` does.
A whole RAP file through `hpr weather rap --from` hasn't been tried. No whole RAP file was
downloaded, only four of its fields ([How it is checked](#how-it-is-checked)).

## How it is checked

The tests in [`crates/hpr-net/tests/nomads.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-net/tests/nomads.rs)
use the two files the example reads. They were recorded unchanged from NOMADS' grib filter on
30 September 2026 for Spaceport America (latitude 32.99° N, longitude 106.97° W). One is GFS's
00 UTC run at hour 18 (27,586 bytes). The other is RAP's 12 UTC run at hour 6 (40,026 bytes), both
for 18 UTC.
No test uses the network.

The expected values come from [ecCodes](https://confluence.ecmwf.int/display/ECC) 2.49.0, the European Centre
for Medium-Range Weather Forecasts' decoder.
[`validation/oracles/grib2/eccodes_dump.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/grib2/eccodes_dump.py)
ran it on the same files, and its output is committed as
`crates/hpr-net/tests/fixtures/nomads-eccodes.json`. The tests read that file directly, not
through the decoder under test.

Each line gives what was measured, then the bound the test holds it to, or one figure where the
two are the same to one digit. A bound is written to one digit, rounded up
([the digits rule](writing.md#digits)). All the measurements below were made on macOS. CI runs the same
tests with the same bounds on Linux and Windows.

- The cuts hold 147 GFS messages (9 grid points each) and 192 RAP messages (25 grid points each).
  Each names the same variable, level and times as ecCodes. All 6,123 values are within 3e-16 of
  ecCodes', relatively. The difference is one rounding: ecCodes multiplies by an inexact
  $10^{-D}$ where HPR Sim divides by an exact $10^{D}$. Decoding a value uses only basic
  arithmetic, which is the same on every platform.
- Every grid point's position is within 6e-14° of ecCodes' (bound 1e-12°, since other
  platforms' maths libraries can differ in the last digits). The four points' weights add up to 1,
  and the blend of their positions is the site, to 1e-5°.
- RAP's wind turn is $\sin 25^\circ \times (\lambda - 265^\circ)$, −5.06° at the site. The
  positions ecCodes gives two neighboring grid points show the map's rows bearing
  $90^\circ + \theta$ from north, to 3e-6°. That pins the sign. GFS's winds aren't
  turned.
- The sounding is sampled at the ground and every kept level's height. It gives back ecCodes'
  values interpolated to the site. The pressure is within a relative 1e-13, the temperature within
  1e-11 K and the wind within 1e-11 m/s. Each level holds the humidity within 1e-14. The six
  underground levels of each model are the ones left out.
- The heights are geopotential meters. From the 500 hPa pressure level up, each layer's thickness
  matches what the
  [hypsometric equation](glossary.md#hypsometric-equation) gives it, with the file's heights read
  as geopotential meters. On average the match is to −0.002% (GFS, 15 layers to 10 hPa) and −0.08%
  (RAP, 16 layers to 100 hPa). Read as meters above sea level, the layers would be 0.63% and 0.51%
  too thin. The test holds each average to those figures as rounded.
- The two models read alike for the same hour. Their temperatures at the ground differ by less
  than 3 K, their 500 hPa heights by less than 30 m (98 ft), and their 500 hPa winds by less than
  5 m/s (11 mph). Those are the test's limits, a guard against a misread file, not a check of
  either forecast.
- The request's address is the one recorded, so a replayed answer fills the cache. A second
  request is answered from the cache. Offline mode answers without the network from a cached copy
  40 days old, [marked stale](online-data.md#what-it-promises).
- Wrong answers aren't saved. A RAP request answered with a GFS cut is refused. So is a cut of
  another run or hour than the one asked for. A GFS cut changed to a grid point every 0.5°
  still reads, but isn't GFS's grid, so it would be refused too.
- A humidity of more than 100% is kept in the level and taken as 100% in the sounding (a unit
  test).
- A level whose field has no value at one of the four points around the site is left out as
  missing data. A hostile cut of more than 1,000 fields is refused before it's read (a real one has
  147 or 192).
- A whole GFS file was checked too (the 00 UTC run of 30 September 2026 at hour 18, 550 MB, not
  committed):

  | check | where it runs | measured | bound |
  |---|---|---|---|
  | every one of its 746,770,303 values against ecCodes', relatively | a script, run once outside CI | 5e-16 | none |
  | its 24,642,017 grid points without a value are ecCodes' | the same script | all the same | all |
  | eight whole messages cut from it, one of each kind: which field each is, its points without a value, and every 997th value | CI | within the bound | 5e-16 |
  | the same eight messages: two sums over all their values | CI | within the bound | 2e-15 of the terms' sizes |
  | `hpr weather` writes the cut's profile from it, relatively | a test skipped in CI, which doesn't have the file | within the bound | 2e-7 |

  The script is
  [`validation/oracles/grib2/whole_file.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/grib2/whole_file.py).
  Its record, with ecCodes' survey of the file, is
  [`gfs-whole-file.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/grib2/gfs-whole-file.json).
  The sums catch a value decoded wrong anywhere in a message. A value off by a single packing step
  would move a sum far more than the bound allows.
- Complex packing is checked in CI on the recorded GFS cut, packed again by ecCodes with complex
  packing and both orders of differencing
  ([`repack.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/grib2/repack.py)).
  The repacked cut goes through every check above. Its 1,323 values match ecCodes' to one rounding
  (bound 3e-16), and its profile matches at every level. From it, `hpr weather` writes a profile
  within 7e-8 of the cut's, relatively.
- JPEG 2000 is checked in CI on four fields cut unchanged from RAP's run of 00 UTC,
  30 September 2026. Two are the temperature at the 500 hPa pressure level, on RAP's grid of cells
  13 km (8.1 mi) across (151,987 grid points) and on a coarser one (10,152). The other two are the
  heights of cloud base and cloud top. They have a value only where there's cloud (6,824 and 434
  grid points of 10,152).

  Their 182,443 grid points match ecCodes' reading: which points have no value, and the plain sum
  of every value. So do a sum weighted by each point's position, which catches a value in the
  wrong place, and every 13th value alone. The test is
  `rap_messages_in_jpeg2000_decode_to_eccodes_values` in `crates/hpr-io/tests/grib2_gfs.rs`.
  `validation/oracles/grib2/whole_file.py cut-rap` writes ecCodes' reading
  ([the decision record on JPEG 2000 packing](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0124-jpeg-2000-packing-through-hayro-jpeg2000.md)).
- A damaged JPEG 2000 image is refused, never a crash. `damaged_jpeg2000_never_panics` in
  `crates/hpr-io/src/grib2/tests.rs` changes bytes of one at random, 256 times in CI. Another test
  cuts one short at every length.
- The simulator refuses a site outside the file's grid and text that isn't GRIB2. It also refuses
  a cycle the model doesn't run and a forecast hour its run doesn't have. The decoder's own tests
  build small files by hand. They pin the unpacking formula, bitmaps (masks of grid points with no
  value), both kinds of grid and complex packing's groups. They also pin missing values, both
  orders of differencing, and refusals of every other kind of file by name.

## What it leaves out

- A lossy JPEG 2000 image, one of more than 21 bits a value, or one coded otherwise than NCEP codes
  is refused by name. So is a bitmap field of more than 60,000 values
  ([Files in JPEG 2000](#files-in-jpeg-2000)).
- Whole RAP files' packing is read, but a whole file hasn't been run through `hpr weather`.
- GFS's coarser files, with a grid point every 0.5° or 1°, are refused: the simulator checks for
  one every 0.25°.
- Nothing here checks a forecast's accuracy against the weather that came.
- Each request is for one forecast hour, with no interpolation between hours.
- RAP's pressure levels stop at 100 hPa, about 16 km (52,000 ft), and GFS's as asked for here at
  10 hPa, about 31 km (102,000 ft). A whole GFS file's pressure levels go on to 0.01 hPa, about
  79 km (259,000 ft). The layer thickness check above stops at the 10 hPa pressure level.
- Above the top level, the sounding continues as the
  [standard atmosphere](glossary.md#standard-atmosphere), shifted to pass through the top level's
  temperature and pressure. It keeps the top level's share of water vapor, capped where the air
  saturates. The wind holds the top level's wind. A flight above RAP's top pressure level, about
  16 km (52,000 ft), is flying on that guess, and `hpr sim` and `hpr mc` print a warning that says
  how far above the top it went.
- A kept level is blended from the four grid points even where one of them has that level
  underground. In the RAP cut, the 850 hPa pressure level takes a 13% share of its weight from a
  point whose surface pressure is 845.8 hPa. That moves its temperature here by about 0.02 K, and
  by more in steep terrain.
- The pad is placed on the model's smoothed terrain, not the site's real height. The simulator
  doesn't shift the profile to the real ground.
- Whether NCEP gives humidity over ice at cold levels is unsettled here. The difference moves the
  density by under 0.1%.
- Nothing tells you which runs NOMADS still holds before you ask.
- The Python package doesn't fetch NOAA's forecasts. The command line fetches them with
  [`hpr weather gfs` and `rap`](cli.md#hpr-weather).
