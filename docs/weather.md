# Launch-day weather

Fetch the weather over a launch site at launch time from Open-Meteo, and fly a rocket through it
instead of a standard atmosphere.

[Open-Meteo](https://open-meteo.com) is a free weather service. Its weather arrives as a
[sounding](glossary.md#sounding): temperature, pressure, humidity and wind at a column of heights.
The sounding runs from the ground up to about 24 km (79,000 ft). This page is for anyone who wants a
flight in a day's forecast instead of the [standard atmosphere](glossary.md#standard-atmosphere)
with one wind.

> **How far to trust it.** A weather model's forecast. HPR Sim turns Open-Meteo's answer into a
> profile. At every level it keeps, the profile gives back the pressure, temperature, humidity and
> wind, to rounding error. That's checked on two recorded answers, below.
>
> How good the forecast is depends on the weather model behind it, and nothing here measures that.
> No flight has been flown in Open-Meteo's weather and compared with its log. Nor has any forecast
> been compared with a weather balloon.
>
> The wind on the launch rail is the model's wind 10 m (33 ft) above the ground. The tests replay
> recorded answers. The live, encrypted (HTTPS) connection to Open-Meteo was checked once by hand,
> not in CI.

Code: `hpr_net::open_meteo` ([API reference](api/hpr_net/open_meteo/index.html)), written for
[the first weather increment](decisions-and-roadmap.md#m5-2a). It needs the `net` feature of the
`hpr` crate. The choices are in
[the decision record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0119-m5-2-split-open-meteos-pressure-levels-as-a.md).

Weather from a file you download is on [ERA5 weather files](format/era5.md). The air a weather
balloon measured is on [Weather-balloon soundings](soundings.md). NOAA's own GFS and RAP forecasts
are on [NOAA forecasts: GFS and RAP](nomads.md).

## What the simulator asks for

Open-Meteo has two services with winds above the ground ([its documentation](https://open-meteo.com/en/docs)).
Both give numerical weather models' output, hour by hour, on 19 *pressure levels*. A pressure level
is a height named by the air pressure there, in hectopascals (hPa; sea-level pressure is about
1,013 hPa). The pressure levels run from 1,000 hPa, about sea level, to 30 hPa, about 24 km
(79,000 ft) up.

| service | covers | a saved answer stays fresh in the cache for |
|---|---|---|
| Forecast | a range from about 3 months back to the next 16 days | 1 hour |
| Historical forecast | the same forecasts, archived, for a past launch | 30 days |

The simulator asks for the two whole hours around the launch time, in UTC (universal time, the time
at Greenwich). On each level it asks for the temperature, relative humidity, wind speed and
direction, and the level's [geopotential height](glossary.md#geopotential-height). At the ground
it asks for the pressure, the temperature and humidity 2 m (6.6 ft) up, and the wind 10 m (33 ft)
up. The request names the units, and the simulator refuses an answer in any other. Wind directions
are where the wind blows from, clockwise from north, as weather services give them.

The answer goes through `hpr-net`'s cache ([Online data and the cache](online-data.md)). So a
second request within the "stays fresh" time above is answered from the disk. Offline mode answers
from the disk only. An answer the simulator can't read is never saved, so it can't replace a good
copy.

The simulator writes the site's latitude and longitude to 5 decimal places. That's about 1 m
(3.3 ft) on the ground, far finer than any model's grid. Your program keeps the site in radians and
turns it back into degrees, which can change its last digits. The rounding absorbs that: a site
given to 8 decimals or fewer still finds its saved answer.

Open-Meteo's data is licensed
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/): show the
credit "Weather data by Open-Meteo.com (CC BY 4.0)" wherever you show the weather. Every answer
carries it. The free service is for non-commercial use, under 10,000 calls a day
([Open-Meteo's terms](https://open-meteo.com/en/terms)). A self-hosted Open-Meteo server can stand
in for Open-Meteo's own: set the request's `endpoint`.

## How the answer becomes a sounding

**The ground** is at the answer's elevation. It takes the ground pressure, the 2 m (6.6 ft)
temperature and humidity, and the 10 m (33 ft) wind. Putting the 10 m (33 ft) wind at the ground
makes it the wind on the launch rail. The profile doesn't jump from there to the lowest level's
wind above it ([a Loft lesson](decisions-and-roadmap.md#l6): a forecast profile that stepped at its
lowest level).

**Levels below the ground are left out.** The weather models report all 19 levels everywhere,
inventing values beneath high ground. A level is kept only when its pressure is below the
ground's and its height is above the ground.

A level with a missing value at either hour is left out too. So is one whose relative humidity is
outside 0 to 100%. So is one no air on Earth has: a number past the Earth's records, or a height
or temperature that doesn't fit its neighbors'. The profile lists every level it left out,
and why.

An answer is refused when its ground, or half its levels or more, can't be air on Earth. The refusal
says what the numbers look like, such as a ground pressure in Pa read as hPa
([the limits, and where they come from](physics/atmosphere.md#could-these-levels-be-air-on-earth)).

**Heights.** The models give a level's height in geopotential meters. The simulator converts them
to heights above sea level at the site's latitude. It uses the World Meteorological Organization's
formula (WMO-No. 8 eq. 12.16, as the [atmosphere page](physics/atmosphere.md) explains).

Open-Meteo's documentation calls the value an altitude above sea level. So HPR Sim checks which it
is on the two recorded answers. Air pressure falls with height at a rate set by the air's
temperature and humidity (the *hypsometric equation*). That fixes how thick each layer between two
levels must be, in geopotential meters.

Between the 500 and 30 hPa pressure levels, a test finds the recorded layers match that to within
0.03% to 0.13% on average. Read as
meters above sea level instead, they'd be 0.58% to 0.68% too thin. So they're geopotential meters.

**Between the two hours** every value is linear in time. The wind is interpolated by its east and
north parts. So a wind that turns through the hour takes the shorter way round.

**Between levels** the sounding works as for any other. The temperature and humidity are linear,
and the pressure is hydrostatic. The wind is interpolated by its speed and direction, or, if you
ask, by its east and north parts, as RocketPy does. Above the top level the standard atmosphere
continues and the top level's wind is held. When a flight rises past the top level, `hpr sim` and
`hpr mc` print a warning that says how far past it went
([what the profile leaves out](cli.md#what-the-profile-leaves-out)). `hpr sim` checks the
scattered flights behind its apogee's ranges too, and says how many rose past.

**Humidity** is taken as relative to liquid water. A model that reports it relative to ice at cold
levels changes the density there very little. The two are at most 27 Pa of vapor pressure apart
(near −12 °C). That moves the density by under 0.03% at the 400 hPa pressure level. Higher up the
air is colder and the gap smaller: about 6 Pa of vapor pressure at −40 °C, 0.08% even at the 30 hPa
pressure level.

## An example

[`crates/hpr/examples/open_meteo_weather.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/open_meteo_weather.rs)
asks for the weather over Spaceport America at 15:30 UTC (9:30 local) on 21 June 2025. It makes
these calls:

1. `Client::new(transport, Cache::new(folder), Mode::Online)` sets up the fetching. The
   *transport* is what fetches ([Online data and the cache](online-data.md)). A real program
   passes `hpr_net::Http::new()` and keeps its cache in `Cache::platform_dir()`. This one never
   uses the network. A stand-in transport answers with the historical-forecast answer recorded for
   the tests, which holds 15:00 and 16:00.
2. `OpenMeteoRequest::new(latitude, longitude, time, OpenMeteoApi::HistoricalForecast)` says what
   to ask for, and `open_meteo::fetch(&client, &request, now)` fetches and reads it at the launch
   time.
3. `profile.sounding(WindInterpolation::SpeedDirection)` makes the sounding, and
   `sounding.wind()` its wind.
4. `hpr_sim::Environment::new(earth, sounding, wind)` puts both in a flight's environment.

The program prints the ground and the levels below 6 km (19,685 ft). Then it prints the air at the
pad and above it, beside the standard atmosphere. Last, it flies RocketPy's Calisto (one of the
[example rockets](glossary.md#example-rockets)) in both, without its parachutes. Run it from a
copy of the repository with `cargo run --example open_meteo_weather -p fusionspace-hpr --features net`. It
prints:

<!-- quote: crates/hpr/examples/open_meteo_weather.output.txt -->
```text
Open-Meteo over 32.99° N, 106.97° W at 2025-06-21 15:30 UTC
Weather data by Open-Meteo.com (CC BY 4.0)
freshness: Fetched

level (hPa)   height (m)   temperature (°C)   humidity (%)   wind (m/s)   from (°)
      859.5         1400               29.6             18          3.3        162   the ground
        850         1482               28.2             16          2.9        189
        800         2014               23.4             16          2.8        225
        700         3161               14.5             28          6.8        236
        600         4439                3.3             60          9.8        219
        500         5895               -7.0             70          9.9        200
Below the ground, left out: 1000, 975, 950, 925, 900 hPa

height above the pad (m)   pressure (hPa)   temperature (°C)   density (kg/m³)
     0 Open-Meteo                   859.5               29.6            0.9858
     0 standard                     856.0                5.9            1.0687
  1000 Open-Meteo                   765.2               20.4            0.9058
  1000 standard                     756.3               -0.6            0.9667
  3000 Open-Meteo                   602.9                3.6            0.7565
  3000 standard                     585.2              -13.6            0.7854

Calisto to apogee      apogee (m above the pad)   east of the pad (m)   north (m)
Open-Meteo                                 2913.6                  14.2      -155.0
standard, calm                             2854.5                  -5.3         0.0
```

`freshness: Fetched` means the answer came from the transport, not the cache. A second call within
the hour would say `Cached`. The answer's ground is at 1,400 m (4,593 ft), so the five pressure
levels from 1,000 to 900 hPa are left out.

That June morning was 24 °C hotter at the pad than the standard atmosphere. The sounding's air was
8% less dense there, and 4% less dense 3 km (9,843 ft) above the pad. Calisto's apogee is 2.1%
higher in it.

Calisto is 155 m (509 ft) south of the pad and 14 m (46 ft) east at apogee, upwind. The wind blows
from the south-southeast at the ground. It turns to the southwest by the pressure level about 600 m
(1,969 ft) over the pad, the sounding's 2,014 m (6,608 ft) above sea level. A rocket just off the
rail, still slow, turns into the wind ([weathercocking](glossary.md#weathercocking)) and flies that way.

The calm flight's drift of 5.3 m (17 ft) west is Earth's rotation: a climbing rocket is pushed west
(the Coriolis effect). With the rotation turned off, the calm flight drifts 0.006 m (0.2 in).

## How it is checked

The tests in [`crates/hpr-net/tests/open_meteo.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-net/tests/open_meteo.rs)
use two answers recorded from Open-Meteo for Spaceport America. One is from the
historical-forecast service (21 June 2025, 15:00 and 16:00 UTC). The other is from the forecast
service (2 October 2026, 18:00 and 19:00 UTC). No test uses the network.

- At each recorded hour, the sounding is sampled at every kept level's height. It gives back the
  recorded pressure to a relative 1e-12, the temperature to 1e-9 K and the wind to 1e-9 m/s. It
  also holds the recorded humidity. The test reads the expected values from the recording itself,
  not through the code under test. The ground is checked the same way.
- Both answers leave out exactly the five pressure levels below their 1,400 m (4,593 ft) ground, and
  keep 14.
  Each half of the rule (the pressure, the height) leaves a level out on its own, in an edited
  answer.
- Sampled at 10 and 30 minutes into the hour, every value is the weighted average of the two hours.
  So is each part of the wind. A wind from 350° then 10° is from due north at half past, and a
  direction never reads 360°.
- A humidity of 100% at both hours stays 100% at any time between. At more than 100%, a level is
  left out and the ground refused.
- The request's address is the one recorded, so a replayed answer fills the cache. A second
  request is answered from the cache, and offline mode answers without the network.
  [`tests/http.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-net/tests/http.rs)
  does the same over HTTP, from a test server on the machine's own address.
- An answer with an hour's values missing isn't saved. With no earlier copy the request fails.
  With one, the earlier copy comes back, marked stale, and stays saved. A saved answer that can't
  be read at a later launch time in the same hour is fetched again online. Offline, the request
  fails with the reason that answer can't be read.
- The simulator refuses text that isn't JSON, Open-Meteo's error answer, and a unit other than the
  one asked for. It also refuses a missing field, hours outside the years `1970` to `9999`, and a time outside
  the answer's hours.
- The heights are geopotential, by the hypsometric check above. The test holds each average to the
  ranges quoted there.

## What it leaves out

- A damaged answer gets an error, or a value from what was left, on the damage the tests try: the
  parser is tried on cut, changed and arbitrary bytes. That doesn't test whether a well-formed answer is true. [Damaged
  files](format/damaged-files.md) says what the tests cover and leave out.
- Nothing checks a forecast against the weather that came. Weather-balloon soundings, the
  measured air, can be fetched too ([Weather-balloon soundings](soundings.md)), but no forecast has
  been compared with one. NOAA's Global Forecast System and Rapid Refresh (GFS and RAP) can be
  fetched by name. A whole GFS file you download can be read too ([NOAA forecasts: GFS and
  RAP](nomads.md)).
- The ground takes the 2 m (6.6 ft) temperature and humidity and the 10 m (33 ft) wind. So the
  whole launch rail sees the 10 m (33 ft) wind. A real wind is weaker close to the
  ground. How much that changes a rocket's turn into the wind off the rail isn't measured.
- The ground's pressure can be 2% off at a high site, and 6% on the coldest. Open-Meteo works it out from sea level's
  pressure and the 2 m (6.6 ft) temperature, not from the levels above. On January 20, 2026 it was
  1.5% below what the next level gives at Black Rock, Nevada, and 2.1% below at Alamosa, Colorado.
  In July it was 2.4% above at Lhasa, Tibet. At Vostok, Antarctica, the ground misses the next level by
  391 m (1,283 ft), about 6%. The profile keeps it as given, so the air below that level is as far off.
  A pressure that is too high makes that air too dense, and the apogee read low. By how much isn't measured.
- A relative humidity of more than 100% at the ground refuses the answer rather than trimming it.
- When Open-Meteo refuses a request (a place or date it doesn't cover), the error names the HTTP
  status but not Open-Meteo's reason. That's because the HTTP transport drops the body of a
  failed answer.
- Each request is for only one place and one launch time. It takes Open-Meteo's own choice of
  weather model unless you name one.
- The Python package doesn't fetch weather. The command line fetches it with
  [`hpr weather open-meteo`](cli.md#hpr-weather).
