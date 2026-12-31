# Ghost files

A ghost file holds one flight's path in 3D from its logs, and its simulated flight beside them if you
give the design.

`hpr analyze --ghost` writes it, on one clock and in one frame at the pad.
It holds the path for a viewer to replay: as JSON for your own program, as CZML for
[Cesium](https://cesium.com/platform/cesiumjs/) (a free 3D globe), or as glTF for any 3D tool. This page covers what each holds, where each number comes from
and what the file assumes when a log can't say. It is for anyone who wants to see a flight in 3D or
load its path into a program. [The app's replay](../decisions-and-roadmap.md#m9-2) will read it too.
It is called a ghost for the simulated flight that flies beside the real one
([below](#a-simulated-flight-beside-the-log)).

> **How far to trust it.** A ghost file lays out what a log holds and adds no measurement, so it is
> as good as the log. RocketPy's repository holds 22 real flight logs with an altitude or a GNSS
> track. Each gives a ghost file, and outside readers read each back
> ([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/ghost-files.md),
> [evidence row G37](../evidence.md#g37)).
>
> A simulated track is HPR Sim's model of the flight, not a measurement
> ([how far off that can be](../accuracy.md)). On a real log, nothing has checked that the clocks and
> the pad are lined up right ([evidence row G44](../evidence.md#g44)). Don't take an apogee off either
> track: use [the readings](../reading-a-flight-log.md) or `hpr sim`.

## Writing one

```bash
hpr analyze flight.csv \
  --ghost flight.czml

hpr analyze telemetrum.csv \
  telemega.csv \
  --ghost flight.json \
  --ghost flight.gltf

hpr analyze flight.csv \
  --ghost flight.czml \
  --pad 39.39,-8.29,120

hpr analyze flight.csv \
  --ghost flight.czml \
  --design rocket.ork \
  --wind 3 --wind-from 250
```

The file's extension picks its format: `.json`, `.czml` or `.gltf`. Give `--ghost` again for another
format. `--pad` states the
pad's latitude and longitude in degrees, then its height in meters above the WGS 84 ellipsoid if you
know it. It overrides what the log's fixes say. Each option of [`hpr
analyze`](../cli.md#hpr-analyze) that reads a log, such as `--mapping`, works with it. `--design`
adds [the simulated flight](#a-simulated-flight-beside-the-log).

In Python, `log.ghost()` gives the same file from a [`FlightLog`](../python.md#every-class-and-method),
and `log.ghost(rocket, environment, rail_length_m)` adds the simulated flight. Its `to_json()`,
`to_czml()` and `to_gltf()` give the text to write to a file. It takes one log.

### Looking at one

For a `.czml`, open [Cesium Viewer](https://cesium.com/cesiumjs/cesium-viewer/) in a browser and drop
the file on the globe. Double-click a track's colored dot to fly to it, zoom out, and press play. If all you
see is one color, you are probably under the ground, as when the file doesn't know the pad's height.
`--pad` with one puts that right.

For a `.gltf`, open [glTF Viewer](https://gltf-viewer.donmccurdy.com/) and choose the file. Both need
a connection. A log's line is solid, and the simulated flight's is dashed and pink. Invented flights' files
have been opened in both, and no real log's yet.

## What a track holds

Each log gives one track, named by its file's name. Where logs share a file name, each of them
takes as many of the folders above it as tell it apart from the others, such as `d1/x.csv` and
`d2/x.csv`. Paths whose folders match, such as one given twice, are numbered: `x.csv (1)` and
`x.csv (2)`. A track is a list of moments, each with these numbers.

| Number | Where it comes from |
|---|---|
| Time, s | Counted from the log's [liftoff](../reading-a-flight-log.md), so that two logs of one flight share a clock. A log with no liftoff stands alone on its own clock, marked `"synced": false`. It can't join other logs in one file. |
| Up, m | The log's own altitude above the pad. An RRC3's counts from its file's first row, usually in the climb, so it is raised to stand on [the pad the readings place](../physics/log-readings.md#before-the-first-sample), or is `null` where they place none. A column above sea level, or with no stated zero, is taken less its own reading on the pad: the median of its last 20 samples before liftoff, or of its first 20 with no liftoff. A log with no altitude takes its GNSS altitude less the receiver's on the pad. With none of these, every height is `null`. |
| East and north, m | The log's GNSS fixes (a fix is one position from the receiver) in the frame at the pad, in a straight line between fixes. Both are `null` before the first fix and after the last. A log with no fixes has none. |

Why the log's altitude and not [the smoother's](../physics/smoother.md): on a barometer alone the
smoother can run far from the log through a sudden swing. On RocketPy's Lince flight, as its
recovery fires, it runs to 10,200 m (33,500 ft), 6,620 m (21,720 ft) past the flight card
([#1073](https://github.com/nrdptel/fusionspace-eridanus/issues/1073)). `hpr analyze`'s health card
says to go by the reading there, and a file for a viewer has no card. So a barometer's smaller
spikes stay in the height, and a receiver's lag on the climb stays in east and north.

### The pad

The pad is the frame's origin: a flat east, north and up grid there, on the
[WGS 84](../glossary.md#wgs-84) ellipsoid ([the frame's equations](../physics/geodesy.md)). It comes from the first of these a flight has:

- `--pad`;
- the median of the last 20 fixes before liftoff. On the 180° meridian some fixes read near +180°
  and some near −180°. With as many of one as of the other, the two middle values lie one each side,
  and a plain median lands near 0°. So each longitude's distance from the plain median is found
  first. If the median of those distances is over 90°, the negative (western) longitudes are moved
  up by 360°, the median is taken, and the result is brought back into the range from −180° up to,
  but not including, 180°. Otherwise the plain median stands. Fixes close together have a median distance
  over 90° only when the meridian splits them, or near a pole. For fixes at 179.9°E, 179.9°W, 179.8°E
  and 179.8°W, the plain median is 0°; this one is 180°, written −180°;
- the first fix, and how long after liftoff that was, where the log can tell;
- with `--design` and no fix in any log, the site `--latitude` and `--longitude` give (in Python, the
  `Environment`'s).

A pad from the first fix may be off by what the rocket has already flown. With none of these, nothing
says where the flight was, and the file says that (below).

The pad's height comes from the same place, and never from a fix in flight. So fixes before liftoff
with no height, or a first fix after liftoff, leave it unknown. A receiver's height stands in for one
above the ellipsoid. Most receivers state sea level, which is off from the ellipsoid by the local
geoid, within about 110 m (361 ft). Up isn't affected: it is measured from the receiver's own reading.

### What is left out

Each track counts what it leaves out, in `fixes`, `heights_too_fast`, `heights_below_pad` and
`moments_left_out`. CZML and glTF say how many rows went. A fix goes when any of these holds:

- it is empty, out of range, or within 0.01° of latitude 0° and longitude 0°, which is a receiver's way of saying no fix;
- its receiver marks it as not measured. In an NMEA 0183 log that is a `GGA` of fix quality 0
  (no fix) or 6 (dead reckoning), or an `RMC` of status `V` (void) or mode `N` (no fix) or `E`
  (dead reckoning). The reader keeps its position
  as a gap ([#1818](https://github.com/nrdptel/fusionspace-eridanus/issues/1818)). These have a count
  of their own, `fixes.not_measured`, apart from the empty cells' `fixes.not_a_place`, and CZML
  and glTF say how many went;
- its clock didn't go forward;
- it lies more than 200 km (124 mi) from the track's median (taken across the 180° meridian as
  [the pad's](#the-pad) is), as a longitude with its sign flipped does;
- reaching it from the last fix kept would take more than 1,500 m/s (4,921 ft/s), plus 200 m (656 ft) allowed for a receiver's scatter.

A height goes on the same speed, plus 50 m (164 ft). The first kept is the first that agrees with the
middle of the log's first 9 usable rows, so one bad first row can't shut out the flight. That catches a logger's garbage rows, such as the last
two of Juno III's altimeter file, at 10,700 m (35,105 ft) and −2,490 m (−8,169 ft). It also took 57 of the 44,454 rows of
Lince's height, in the swing as its recovery fires.

Three more go, each counted:

- A height over 500 m (1,640 ft) under the pad. A receiver with no lock can write a height near sea
  level. One of Juno III's files does that for 3,400 rows, 1.4 km (0.87 mi) under its pad. They come
  close enough in time to pass the speed test.
- A moment with no height, or a height of exactly 0 from a receiver, in a track that has heights. Each
  track has a height at every moment or at none, and a viewer's line crosses the gap.
- A clock past about 317 years, or about 116 days from the log's opening.

### A simulated flight beside the log

`--design` flies a design and lays that flight beside the logs, as one more track. Its name ends in
`(simulated)`. Its launch takes `hpr sim`'s options ([the launch](../cli.md#the-launch)): the rail,
the wind, the motor and the weather. Without them it flies in calm, standard air off a vertical rail
1.5 m (4.9 ft) long, so give the day's.

`--temperature` and `--pressure` are the pad's air on the day. They serve the log's readings and the
simulated flight alike, so they go with one log. `--pressure` is the air's own, in hPa, not the sea-level
figure of a weather report, and it needs `--temperature`. A log that holds only a height above the
ground takes both or neither. `--weather` is for the simulated flight alone, so it can go with several logs.
`--stages` can't go with `--design`.

**Give `--elevation` for a field well above sea level.** The flight launches from the pad's place, but
at the height you give, by `--elevation` or in `--pad`. Without either it launches at sea level, and the
file says so. The air there is thicker than a high field's, so the apogee reads low, unless you gave the
pad's own `--pressure`.

`--elevation` is above sea level. The height in `--pad` places the drawing, and is above the WGS 84
ellipsoid. With no `--elevation`, the flight takes that one as if it were above sea level, and a note
says so. The two differ by the local geoid, within about 110 m (361 ft), so give both if you know both.

A log's own height is never taken by itself. A receiver can be switched on in flight, and a logger can
restart there, so its height may be far above the pad. The flight would then be in air too thin, and its
apogee would read high with nothing to show it. The note offers the receiver's first height, unless the
log shows a liftoff before it. A log that starts in flight can still offer a height in flight, so type it
in only if the rocket stood on the pad there.

A `--weather` profile of a field above sea level needs the field's height, and so does a `--pressure` from
above about 1,350 m (4,430 ft). In Python, the `Environment` gives the place and the height.

The track is marked as simulated in every format. A viewer can still leave the marks out of what it shows:

| Format | A log's track | A simulated track |
|---|---|---|
| JSON | `"simulated": null` | `"simulated"` holds what flew (`design`), in what air and off what rail (`flown_in`), how its clock was set (`beside`, `clock_from`, `clock_bound_s`), what was `assumed`, and `cautions` |
| CZML | a solid path; `properties.simulated` is false | a dashed path in another color; `properties.simulated` is true; its text says it was simulated |
| glTF | a solid line; `extras.simulated` is false | a dashed line in another color; `extras.simulated` is true; its text says it was simulated |

**The clock.** Its time counts from liftoff, like the log's. One reader finds liftoff on both: on the
log, and on the simulated flight written out as a log. So a delay in the reader falls on both sides.
With several logs, the first one sets the clock and how the height is read.

The two clocks can be apart by the two liftoffs' bounds added up, and the file gives that sum as
`clock_bound_s`. On [six public flights](../comparing-a-flight.md#how-the-two-are-made-comparable)
it is 1.63 to 3.14 s. At 250 m/s (820 ft/s) that is about 400 to 800 m (1,300 to 2,600 ft) of height. It is
what the reader can promise, not a measured error. So a gap between the tracks in the boost can be the
clocks' alone.

**The height** is read as the log's own is. Beside a barometer's height it is what a barometer would
read in the air the simulated flight flew in. Beside a receiver's it is the height climbed.

So give the day's air, by `--temperature` and `--pressure` or by `--weather`, and a warm day bends both
alike. Without it the simulated flight is in standard air. On a day 20 °C (36 °F) warmer than that, the
log alone reads low, by about 7%.

**So beside a barometer's height, a simulated track's top isn't the apogee
[`hpr sim`](../cli.md#the-apogees-ranges) predicts.** On a warm day it is lower. Take the flight below from a field at 1,400 m (4,593 ft),
at an air temperature of 35 °C (95 °F) and a pressure of 850 hPa. Its track peaks at 1,120 m (3,670 ft),
and `hpr sim` gives an apogee of 1,240 m (4,070 ft).
For a waiver or a ceiling, use `hpr sim`'s.

A log's main altitude, or a column you mapped, is taken as a barometer's, and a note says so. If it is
a GPS receiver's, give `--height-reads height-climbed` (in Python, `height_reads="height_climbed"`).

**East and north** are the point on the ground under the rocket, laid out as a receiver's fix is.

**Which way it points** is in `attitude_wxyz` at each moment. It is a unit quaternion: four numbers that
describe a turn, the scalar first. The turn is from the rocket's own axes to east, north and up
([the frames](../physics/frames.md)). The rocket's +z is its nose. CZML and glTF draw a dart and turn
it by this.

It is `null` once the rocket is coming down under a parachute or streamer, or
tumbling, since HPR Sim doesn't model how it hangs or turns there. The two drawings hold the last
attitude from there, and their text says so. No log's track has an attitude.

Where a log lacks what the two are lined up by, the file is still written, and says what it assumed. Each
sentence is in the JSON's `assumed`, in the CZML's and glTF's text, and in a note from `hpr analyze`:

| What the log lacks | What the file takes instead |
|---|---|
| A liftoff, though its climb is like the simulated one | The two climbs pass one height together, the log's first over 30 m (98 ft) above the pad. The clocks can be seconds apart, and no bound is given. |
| A liftoff, and any climb like the simulated one | The simulated flight launches at the log's first moment. The clocks can be far apart. |
| What measured the height, in a column you mapped or a plain `Altitude` one | It is a barometer's. |
| A fix known to be on the pad | The flight starts at the first fix, which can be hundreds of meters downrange. |
| Any position | The flight starts at `--pad`, or else at the site `--latitude` and `--longitude` give (in Python, the `Environment`'s). With neither, the pad's place isn't known, and the flight is flown as if at latitude 0° and longitude 0°. The site saved in a design file isn't used. |

It says as well when you gave no height for the field: the flight is launched from sea level, and the pad's
height isn't taken from it.

A climb counts from where the log's height last stood still, so the wander of a receiver still finding
itself isn't taken for a launch. A log that starts in flight counts from its own zero, if its altitude
is one above the pad. A receiver that loses its satellites in the boost stands still in flight as well.
So where there is more than one such place, the climb nearest the simulated one in its time to the top
is taken. Any climb must come within a third of the simulated one's time.

The file also says:

- when the flight was flown from more than 5 km (3.1 mi) from the pad, or 150 m (492 ft) above or below
  its stated height or the receiver's first, if the log shows no liftoff before it;
- when a log lined up by its climb is counted from a standstill more than 10 m (33 ft) off its own zero;
- when the simulated stack comes apart: the track follows the uppermost part, or ends there if no motor
  is left to burn;
- when the design opens no parachute or streamer.

A rocket that is unstable under power is refused, with no file written: its simulated path is no
prediction. A flight can leave the range HPR Sim's models hold in, as at a high angle of attack. The
JSON's `cautions` say so, and so do the drawings' text and a warning.

The [known issues](../accuracy.md) it meets are printed as warnings, as `hpr sim` prints them. The file
doesn't hold those. In Python they are the ghost's `issue_warnings`.

Here is one, with an invented log in the project's repository. The log was made from HPR Sim's own flight
of the same design, with a logger's noise added:

```bash
hpr analyze validation/fixtures/logs/ghost/level-1-tracked.csv \
  --ghost level-1.czml \
  --design validation/fixtures/ork/guides/level-1.ork \
  --wind 3 --wind-from 250
```

The file holds two tracks. The log's peaks at 1,062.5 m (3,486 ft), which its noise lifts a little above
the simulated one's top. The file and a note say that the simulated flight is launched
from sea level, as the command gives no height for the field.

The clocks can be up to 2.0 s apart, by the file. Here they are off by far less, since both liftoffs were
read the same way from the same flight.

On a log of your own, two tracks that don't lie together can mean the simulation is off,
the logger is off, or the clocks are. The file doesn't say which. If one track runs ahead of the other by
the same time all the way up, suspect the clocks.

## The three formats

JSON follows [`schema/cli/ghost.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/ghost.schema.json).
Every number is the track's own, with `null` where a log can't say. Use this one for a program.

CZML is [Cesium's scene format](https://github.com/AnalyticalGraphicsInc/czml-writer/wiki/CZML-Guide).
Each track is an entity with an Earth-fixed position, a point and a path. A simulated one has an
orientation as well, and a dart that turns with it.

glTF is [Khronos's 3D scene format](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html), one
file with its numbers inside. Each track is a line along its whole path, with a marker 10 m (33 ft) across
moving along it. A simulated track's marker is a dart 20 m (66 ft) long, and it turns. In meters, +x is
east, +y is up and −z is north.

These last two have no `null`, and a drawing needs a number at every moment. So they draw something
where a log can't say, and each track's own text says what it drew:

| Where the log can't say | CZML and glTF draw |
|---|---|
| No fix yet, or no longer | The nearest fix. A log with no fixes is a straight vertical line over the pad. |
| No height in the whole track | 0 |
| No place for the pad | CZML: latitude 0°, longitude 0°. glTF has no globe, so it needs none. |
| No height for the pad | CZML: the path starts on the ellipsoid, which can be far under or over the ground. glTF needs none. |
| Which way a simulated rocket points, once it comes down under a parachute or streamer, or tumbling | As it last pointed. |

Each also has a limit of its own:

- CZML needs a date, and most logs hold none, so liftoff, or a log's first moment if it has none, is
  always noon on 1 January 2000. The time on its clock is seconds from then, not the day of the flight.
- glTF's times can't be negative, so its clock starts at the earliest moment. The file's
  `extras.first_moment_s` says which that was.
- glTF stores 32-bit numbers, which stand about 0.06 ms apart at 1,000 s and 2 mm (0.079 in) apart at 30 km (19 mi). Two
  moments it can't tell apart become one.
- East, north and up are on the flat plane at the pad, which rises off the curved ground as you go.
  So a height is drawn about 31 m (102 ft) too high at 20 km (12 mi) downrange.

## A worked example

[RocketPy's repository](https://github.com/RocketPy-Team/RocketPy/tree/master/data/rockets/prometheus)
holds two boards' logs of its Prometheus flight, shortened here. Reading them both:

```bash
hpr analyze \
  5115-TeleMetrum.csv \
  6583-TeleMega.csv \
  --ghost prometheus.json
```

The TeleMetrum's liftoff, at 0.23 s on its clock, is 0 in the file. It holds 5,710 moments. Its logged height
peaks at 3,904 m (12,808 ft), the apogee RocketPy's notebook states from the same column. It kept 5,712 of its
7,081 fixes, which is normal: the other 1,369 rows repeat the time of the row before them. The fixes put the rocket at
most 1,170 m (3,839 ft) from the pad, and the fixes before liftoff put the pad at 1,390 m (4,560 ft) above sea level. The
TeleMega's logged track sits on the same clock and in the same frame, and peaks at 3,898 m (12,789 ft).

## How it's checked

`cargo xtask ghost` writes each file of each of the 22 logs, then reads them back with open-source
readers this project didn't write. CI runs the same on four invented flights, as `refs/` isn't there.
Two of those have a simulated flight beside the log, one of them a log with no liftoff and no position.

- Ajv, a JSON Schema checker, holds the JSON to the schema.
- Cesium's own `CzmlDataSource` loads the CZML. Cesium's own transform takes each position to the
  pad's frame, where it comes within 1 cm (0.4 in) of the JSON's at every moment. The file's count of
  them matches.
- Khronos's glTF-Validator finds no error in the glTF. glTF-Transform's animation comes within 1 cm (0.4 in)
  and 1 ms of the JSON's at every moment, none missing. Its path's line holds the same places.

So the formats agree with each other. What ties them to the log is pinned apart from that:

- A foot read as a meter would miss by a factor of 3.28. So each height is held to an apogee from
  RocketPy's notebooks that wasn't read off that column. Of the 16 logs with a barometer's or a
  filtered height, 13 peak within 2% of a flight card or another board's record. Valkyrie's log, at
  1.9% under, is the widest. The other 3 have no such figure, so they are held to RocketPy's
  simulated apogee above the pad, the widest 0.3% off. The two with only a receiver's altitude, on Juno III, peak
  4.9% and 5.9% over its altimeter's card.
- East and north match the ellipsoid's radii of curvature, by a route that doesn't use the rotation
  under test, to 5 mm (0.20 in).
- The bytes of a small CZML and glTF file are worked out by hand from each format's spec.

A simulated track is checked on invented flights, each a log made from a flight HPR Sim knows, with a
logger's noise added. That checks how the two are lined up, and not the prediction, as both come from HPR
Sim.

On four of them the two clocks were within 0.05 s of each other, where the file
gives a bound of 1.8 s. At 250 m/s (820 ft/s) 0.05 s is 12.5 m (41 ft). With that known error taken out,
what was left between the two tracks was the noise put in: in height, a scatter of
0.39 to 0.41 m (15 to 16 in) for 0.4 m (16 in) of noise, and east and north 1.39 to 1.53 m
(4.6 to 5.0 ft) for 1.5 m (4.9 ft).

Seven of the 22 real logs have had their flight's simulation laid beside them too, the seven that were
[compared](../comparing-a-flight.md) first. The outside readers read those files back.
That shows each file holds what was laid out, and not that the clocks or the pad are right. Nothing apart from
those logs says when their rockets lifted off.

The outside readers find each simulated track marked in each format, and no log's. Each track is one
color in CZML and glTF, and has a place at the moment the CZML opens on. Cesium's scene and glTF-Transform both turn the nose and the side of the rocket to where the JSON's quaternion does,
within 0.001 of a unit vector's length (0.06°).

## What it leaves out

- A GNSS log and an altimeter log of one flight joined up
  ([#1086](https://github.com/nrdptel/fusionspace-eridanus/issues/1086)). Each of RocketPy's split
  files gives its own ghost, as a GPS track has no liftoff.
- A log's attitude: only a simulated track turns its marker.
- A liftoff you know from elsewhere, such as from a video: a log whose liftoff can't be read is lined
  up only by the assumptions above.
- Which of two flights in one log is yours: a log with no liftoff to read is lined up by the higher one.
- How a simulated rocket hangs under its parachute, and where the parts of one that comes apart land.
- The rocket's own position where a log holds another first
  ([#1817](https://github.com/nrdptel/fusionspace-eridanus/issues/1817)). The track takes the
  log's first latitude and longitude. A Featherweight ground station's log writes the station's
  own position before the tracker's. A GPX file of several track segments gives the first
  segment's alone, which can stop short in the boost. `hpr analyze --ghost` prints a warning
  naming the issue on any log with more than one latitude or longitude channel. An NMEA 0183
  log is the exception, as its positions are one receiver's.
- Several logs in one file from Python, which takes one
  ([#1085](https://github.com/nrdptel/fusionspace-eridanus/issues/1085)).
