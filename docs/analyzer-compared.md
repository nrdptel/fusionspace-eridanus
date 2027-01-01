# Compared with other log tools

What the analyzer can do beside the tools fliers read their logs with, what has been measured, and
where it has less.

This page is for a flier or a team choosing a tool for their logs. It's also for one who already
uses a maker's program or a simulator's log view and wants to know what the analyzer would add.
It's the third page of the analyzer's guide, after
[FusionSpace HPR · Analyzer](the-analyzer.md) and [A tour of the analyzer](analyzer-tour.md).
[The flyers' pass](analyzer-flyers-pass.md) follows it.

The table sets HPR Sim beside six other tools:
[RocketPy](https://docs.rocketpy.org/en/latest/index.html),
[Pocket Rocket Flight Lab](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/README.md),
[Astraea](https://github.com/akhan157/astraea/blob/main/README.md),
[Altimeter Cloud](https://www.altimetercloud.com/upload/),
Jolly Logic's [FlightLab](https://flightlab.jollylogic.com/) and
[Featherweight UI](https://apps.apple.com/us/app/featherweight-ui/id1641310058). Each does at
least one of these: sets a log beside a simulation, fits drag, reads several makers' logs or gives
a summary at the field. They are among the tools in the
[analyzer's survey](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/analyzer-survey.md),
which covers the rest.

> **How far to trust it.** The table says whether each tool can do a thing, not how well it does
> it. Its answers come from each tool's own documentation, as read on the date given below it.
> Altimeter Cloud is a web service with no version, so each of its cells carries that date too. A
> *no* means the documentation shows no way to do it, not that the tool can't.
>
> No result of the analyzer has been measured against another tool's yet, so nothing here says
> one reads a log better. The safety code and the range safety officer (the RSO) decide whether a
> rocket flies.

## What each does

A *yes* links the page that shows it. A *partly* or a *no* links the page that shows what the
tool does instead, and says it in words below the table. HPR Sim's command line holds the
analyzer. Its *yes* links the page of this site that covers it, and its *no* the roadmap entry that
brings it.

<!-- features: table; written by `cargo xtask guides` from validation/features/analyzer.toml; do not edit -->

| Capability | Each tool |
|---|---|
| Reads logs from more than one maker's altimeters | HPR Sim [yes](reading-a-flight-log.md); RocketPy [partly](https://docs.rocketpy.org/en/latest/examples/hedy_flight_sim.html); Pocket Rocket Flight Lab [yes](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/README.md); Astraea [partly](https://github.com/akhan157/astraea/blob/main/CHANGELOG.md); Altimeter Cloud [yes](https://www.altimetercloud.com/upload/) (read December 19, 2026); FlightLab (Jolly Logic) [yes](https://flightlab.jollylogic.com/changelog.html); Featherweight UI [no](https://apps.apple.com/us/app/featherweight-ui/id1641310058) |
| States a bound on each reading it takes from a log | HPR Sim [yes](reading-a-flight-log.md); RocketPy [no](https://docs.rocketpy.org/en/latest/user/flight_comparator.html); Pocket Rocket Flight Lab [no](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/CHANGELOG.md); Astraea [no](https://github.com/akhan157/astraea/blob/main/README.md); Altimeter Cloud [partly](https://www.altimetercloud.com/flights/1691/) (read December 19, 2026); FlightLab (Jolly Logic) [no](https://flightlab.jollylogic.com/changelog.html); Featherweight UI [no](https://www.featherweightaltimeters.com/blue-raven-altimeter.html) |
| Sets a log beside its simulation | HPR Sim [yes](comparing-a-flight.md); RocketPy [yes](https://docs.rocketpy.org/en/latest/user/flight_comparator.html); Pocket Rocket Flight Lab [yes](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/README.md); Astraea [yes](https://github.com/akhan157/astraea/blob/main/README.md); Altimeter Cloud [no](https://www.altimetercloud.com/flights/1691/) (read December 19, 2026); FlightLab (Jolly Logic) [partly](https://flightlab.jollylogic.com/modes/rockets.html); Featherweight UI [no](https://www.featherweightaltimeters.com/blue-raven-altimeter.html) |
| Fits drag to a log | HPR Sim [yes](fitting-a-flight.md#the-caveat); RocketPy [no](https://docs.rocketpy.org/en/latest/user/flight_comparator.html); Pocket Rocket Flight Lab [yes](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/README.md); Astraea [yes](https://github.com/akhan157/astraea/blob/main/CHANGELOG.md); Altimeter Cloud [yes](https://www.altimetercloud.com/rocketry-news/calculating-a-flights-motor-impulse-from-the-flight-data/) (read December 19, 2026); FlightLab (Jolly Logic) [no](https://flightlab.jollylogic.com/changelog.html); Featherweight UI [no](https://www.featherweightaltimeters.com/blue-raven-altimeter.html) |
| Fits drag and impulse to a log, with an interval on each | HPR Sim [yes](fitting-a-flight.md#the-warnings); RocketPy [no](https://docs.rocketpy.org/en/latest/user/flight_comparator.html); Pocket Rocket Flight Lab [no](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/README.md); Astraea [no](https://github.com/akhan157/astraea/blob/main/CHANGELOG.md); Altimeter Cloud [no](https://www.altimetercloud.com/rocketry-news/calculating-a-flights-motor-impulse-from-the-flight-data/) (read December 19, 2026); FlightLab (Jolly Logic) [no](https://flightlab.jollylogic.com/changelog.html); Featherweight UI [no](https://www.featherweightaltimeters.com/blue-raven-altimeter.html) |
| Reads a log offline, from a command line or a library | HPR Sim [yes](python.md); RocketPy [yes](https://pypi.org/project/rocketpy/); Pocket Rocket Flight Lab [partly](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/README.md); Astraea [partly](https://github.com/akhan157/astraea/blob/main/CHANGELOG.md); Altimeter Cloud [no](https://www.altimetercloud.com/upload/) (read December 19, 2026); FlightLab (Jolly Logic) [no](https://flightlab.jollylogic.com/faq.html); Featherweight UI [partly](https://apps.apple.com/us/app/featherweight-ui/id1641310058) |
| Gives a flight's summary on a phone at the field | HPR Sim [no](decisions-and-roadmap.md#m9-4); RocketPy [no](https://docs.rocketpy.org/en/latest/index.html); Pocket Rocket Flight Lab [yes](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/README.md); Astraea [no](https://github.com/akhan157/astraea/blob/main/CHANGELOG.md); Altimeter Cloud [partly](https://www.altimetercloud.com/support/nano-v1/flight-info-page/) (read December 19, 2026); FlightLab (Jolly Logic) [partly](https://flightlab.jollylogic.com/faq.html); Featherweight UI [yes](https://www.featherweightaltimeters.com/blue-raven-altimeter.html) |
| Replays a flight in 3D | HPR Sim [partly](format/ghost-files.md); RocketPy [no](https://docs.rocketpy.org/en/latest/user/flight.html); Pocket Rocket Flight Lab [no](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/CHANGELOG.md); Astraea [no](https://github.com/akhan157/astraea/blob/main/CHANGELOG.md); Altimeter Cloud [yes](https://www.altimetercloud.com/flights/1691/) (read December 19, 2026); FlightLab (Jolly Logic) [no](https://flightlab.jollylogic.com/changelog.html); Featherweight UI [no](https://www.featherweightaltimeters.com/blue-raven-altimeter.html) |

**What none of the others has.** Of the capabilities above, as far as each tool's documentation shows, HPR Sim alone of the seven tools in the table *fits drag and impulse to a log, with an interval on each*: each of the others' cells in that row says no.

**Where HPR Sim has less.** Each row where another tool says yes and HPR Sim doesn't, with the step of the roadmap that brings it:

- Gives a flight's summary on a phone at the field: Pocket Rocket Flight Lab and Featherweight UI do. HPR Sim doesn't yet; [Mobile](decisions-and-roadmap.md#m9-4) on the roadmap brings it.
- Replays a flight in 3D: Altimeter Cloud does. HPR Sim does in part; [3D flight replay with a ghost](decisions-and-roadmap.md#m9-2) on the roadmap brings it.

**Each cell's note.** Every partly and no says what the page its cell links to shows, or that it shows none; a yes may carry a limit its documentation states.

- Reads logs from more than one maker's altimeters:
  - RocketPy (partly): it reads a CSV table through a column map the user writes, as this example does for a CATS Vega export. Its documents name no maker's layout read as it comes.
  - Pocket Rocket Flight Lab (yes): it names Featherweight, Altus Metrum, Eggtimer, PerfectFlite, Missile Works, Jolly Logic and Apogee files.
  - Astraea (partly): it imports an altimeter or GPS log as a CSV or GPX file; its documents name no maker's layout.
  - Altimeter Cloud (yes): its upload box reads other makes' logs after a sign-in, from the nine file types it lists.
  - Featherweight UI (no): it connects Featherweight's own Bluetooth devices and names no other maker's log.
- States a bound on each reading it takes from a log:
  - RocketPy (no): it reports the errors between data and a simulation, and no range on a measured reading.
  - Pocket Rocket Flight Lab (no): the ± it shows is on the predicted apogee; it documents no range on a reading from a log.
  - Astraea (no): its 90% interval is on the predicted apogee; it documents no range on a reading from a log.
  - Altimeter Cloud (partly): it gives a ± on the rail angle only; the apogee, speeds and descent rates carry none.
  - FlightLab (Jolly Logic) (no): it filters spikes and marks events, and documents no range on a reading.
  - Featherweight UI (no): its flight summary lists maxima and rates with no range.
- Sets a log beside its simulation:
  - RocketPy (yes): with the mean and root-mean-square errors and four events.
  - Pocket Rocket Flight Lab (yes): event by event, the design flown the same way.
  - Altimeter Cloud (no): its flight page sets no simulation of the design beside the log, only an apogee worked out with no drag.
  - FlightLab (Jolly Logic) (partly): this page says it checks flight data against OpenRocket or RockSim predictions; its changelog lists no import of a simulation.
  - Featherweight UI (no): its simulated flight tests the deployment settings before a flight and is not set beside a log.
- Fits drag to a log:
  - HPR Sim (yes): its interval fails one of its synthetic tests, so the fitted drag can read high.
  - RocketPy (no): its comparison reports differences and fits nothing.
  - Pocket Rocket Flight Lab (yes): from the apogee, or from the coast an accelerometer logged.
  - Astraea (yes): a drag scale fitted to the coast.
  - Altimeter Cloud (yes): a drag constant fitted to the coast.
  - FlightLab (Jolly Logic) (no): it lists no drag figure or fit.
  - Featherweight UI (no): its summary gives the largest drag deceleration in the coast as a reading, and fits nothing.
- Fits drag and impulse to a log, with an interval on each:
  - HPR Sim (yes): both intervals have a known limit. The drag's fails one of its synthetic tests. The impulse's held the true value fewer than 90 times in 100 on at least one design of one synthetic set. So either fitted value can read high. It fits wind and mass too, but the wind has an interval only from a log with a track, and the one on the wind toward the east fails a synthetic test too.
  - RocketPy (no): its comparison reports differences and fits nothing.
  - Pocket Rocket Flight Lab (no): it calibrates drag only, with no interval on it.
  - Astraea (no): it fits a drag scale only, with no interval on it.
  - Altimeter Cloud (no): it fits a drag constant and works out the motor's impulse, with no interval on either.
  - FlightLab (Jolly Logic) (no): it lists no fit.
  - Featherweight UI (no): it lists no fit.
- Reads a log offline, from a command line or a library:
  - RocketPy (yes): a Python library.
  - Pocket Rocket Flight Lab (partly): it reads a log offline in its app, on a phone or in a browser; it documents no command line or library for it.
  - Astraea (partly): it reads a log offline in its desktop app or its installed browser app; it documents no command line or library for it.
  - Altimeter Cloud (no): it is a web service; its upload takes another make's log only after a sign-in and publishes it.
  - FlightLab (Jolly Logic) (no): it is a web application that needs a connection and a sign-in.
  - Featherweight UI (partly): a phone app downloads its own devices' logs by Bluetooth; it documents no command line or library.
- Gives a flight's summary on a phone at the field:
  - HPR Sim (no): it is a command line, a Python package and a Rust library.
  - RocketPy (no): it is a Python library and documents no phone app.
  - Pocket Rocket Flight Lab (yes): it runs on a phone with no connection, and an imported log opens beside its prediction.
  - Astraea (no): phones get a notice that it needs a desktop-size window.
  - Altimeter Cloud (partly): its own Nano altimeter writes a flight page that opens on a phone offline; another make's log is read on the website, which needs a connection.
  - FlightLab (Jolly Logic) (partly): it works in a phone's browser but needs a connection; offline, only the AltimeterThree app shows that altimeter's own flights.
  - Featherweight UI (yes): a summary downloaded and shown after the flight, for its own devices.
- Replays a flight in 3D:
  - HPR Sim (partly): it writes a flight's path, and a design's simulated flight beside it, for another program to replay, and has no viewer of its own.
  - RocketPy (no): its 3D plot and animation draw a simulated flight, and its comparison draws paths in 2D.
  - Pocket Rocket Flight Lab (no): its 3D view flies the simulated path; it documents no 3D view of a logged flight.
  - Astraea (no): its 3D playback flies a simulated run; it documents none of a logged flight.
  - Altimeter Cloud (yes): its Animation tab plays the logged flight with its tilt, pitch, roll and yaw, given the altimeter's mounting, in a page that loads a 3D library.
  - FlightLab (Jolly Logic) (no): its charts are flat; it lists no 3D view.
  - Featherweight UI (no): the app graphs the logged data; its rocket picture is of a simulated flight.

**The pages read.**

- HPR Sim: each cell links the page of this site that shows it, or the step of the roadmap that brings it.
- RocketPy 1.14.0, released December 2, 2026, read on December 19, 2026. Its FlightComparator is the part that meets a log. Its documentation was searched for a fit of drag, wind or mass for the flight-log tools table of December 11, 2026. The pages below were read again on December 19, 2026.
  - [RocketPy's guide: Flight Comparator](https://docs.rocketpy.org/en/latest/user/flight_comparator.html)
  - [RocketPy's examples: Hedy, TU Wien Space Team, 2025](https://docs.rocketpy.org/en/latest/examples/hedy_flight_sim.html)
  - [RocketPy's guide: Flight Class Usage](https://docs.rocketpy.org/en/latest/user/flight.html)
  - [RocketPy on the Python Package Index](https://pypi.org/project/rocketpy/)
  - [RocketPy's documentation: home](https://docs.rocketpy.org/en/latest/index.html)
- Pocket Rocket Flight Lab version 1.0, build 354, released December 6, 2026, read on December 19, 2026. It is GPL-3.0-or-later, so only its Markdown documents were read, never its code. They were unchanged on December 19, 2026 since its last commit of December 8, 2026.
  - [Pocket Rocket Flight Lab's README](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/README.md)
  - [Pocket Rocket Flight Lab's changelog](https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/CHANGELOG.md)
- Astraea 2.0.0, dated December 15, 2026 in its changelog, read on December 19, 2026. No 2.0.0 tag or release existed when it was read; its newest tag then was 1.0.0 of December 12, 2026. Its README and changelog were read on its main branch.
  - [Astraea's README](https://github.com/akhan157/astraea/blob/main/README.md)
  - [Astraea's changelog](https://github.com/akhan157/astraea/blob/main/CHANGELOG.md)
- Altimeter Cloud web service, no version given, read on December 19, 2026. Its public pages were read; its upload box takes another make's log only after a sign-in and publishes each upload on a public flight page.
  - [Altimeter Cloud: flight 1691](https://www.altimetercloud.com/flights/1691/)
  - [Altimeter Cloud: flight log upload](https://www.altimetercloud.com/upload/)
  - [Altimeter Cloud: calculating a flight's motor impulse from the flight data](https://www.altimetercloud.com/rocketry-news/calculating-a-flights-motor-impulse-from-the-flight-data/)
  - [Altimeter Cloud's Nano V1 manual: the flight info page](https://www.altimetercloud.com/support/nano-v1/flight-info-page/)
- FlightLab (Jolly Logic) 1.2.454, released December 18, 2026, read on December 19, 2026. The app itself needs a sign-in, so only its public pages were read.
  - [FlightLab's changelog](https://flightlab.jollylogic.com/changelog.html)
  - [FlightLab's FAQ](https://flightlab.jollylogic.com/faq.html)
  - [FlightLab's flight modes: Rockets](https://flightlab.jollylogic.com/modes/rockets.html)
- Featherweight UI 1.1.11, released December 16, 2026, read on December 19, 2026. Its store listing and the Blue Raven page that lists the app's features were read; the app itself was not run.
  - [Featherweight UI on Apple's App Store](https://apps.apple.com/us/app/featherweight-ui/id1641310058)
  - [Featherweight: Blue Raven altimeter, phone app features](https://www.featherweightaltimeters.com/blue-raven-altimeter.html)

<!-- features: end -->

## Measured side by side

Nothing yet. The
[scoreboard](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md)
holds the project's comparisons with OpenRocket and RocketPy. None of its rows, and no other
committed report, sets the analyzer's readings or fits beside another tool's on the same logs. So each lead in the table is an absence in another
tool's documentation, not a measured win.

What has been compared is the analyzer's readings with HPR Sim's flights, and its bounds with
synthetic logs. It has read 6 public teams' logs, each beside HPR Sim's flight of the
team's design. Where it read the apogee, HPR Sim's simulated apogee missed the logged one by 6.4%
on average without signs. That's the simulator's error against the logs, not the analyzer's
([report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md)).
A seventh log starts at launch, too late for its
liftoff to be read, so nothing lines its clock up with a flight.
Its bounds were set and checked on synthetic flights. No real flight with a truth apart from its
log has checked them yet
([the issue that tracks it](https://github.com/nrdptel/fusionspace-eridanus/issues/1052)).

RocketPy's flight comparator looks the cheapest comparison to add, as it is MIT-licensed and runs
from a script. Running it on the same public logs would give the first measured row.

## Where it has less

Beyond the table's rows, these are gaps the other tools' documentation shows:

- It has no download from the altimeter: the analyzer reads files. Altimeter Cloud, Featherweight UI
  and Jolly Logic's AltimeterThree app take a log from the device.
- It names no flight faults. Altimeter Cloud runs named checks on a flight, from a pressure dip
  at ignition to a slow parachute. It also sets a measured impulse beside the motor's rating. The
  analyzer withholds a reading with its reason and warns of known issues, but names no fault.
- It reads one flight at a time. FlightLab compares many flights at once. The analyzer puts two logs of
  one flight on one clock.
- It takes no weather model's pressure. Altimeter Cloud can take a weather model's sea-level
  pressure. The analyzer corrects a log's heights only from what the flier gives: the day's
  temperature, and the pad's pressure where the log gives neither a pressure nor an altitude
  above sea level.

[The analyzer's survey](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/analyzer-survey.md)
sets out these gaps, with the sources and the dates they were read.

## What it means for you

- If your altimeter's maker has a program, keep using it to download the log and for what it
  shows at the field. The analyzer reads the files of the makers it knows, with a bound on each
  reading. It reads any table whose columns you describe too
  ([Reading your own logger](your-own-logger.md)).
- The analyzer sets a flight beside its simulation from the command line. It fits the
  simulation to it from the command line or Python. Both run offline, unless you ask for the
  launch day's weather, or the design's motor has a curve in neither its file nor the bundled catalog. Its fitted drag can read high
  ([the caveat](fitting-a-flight.md#the-caveat)).
- If you want a summary on your phone or a replay in 3D with a viewer of its own, it doesn't have
  them yet. The table names the tools that do and the roadmap step that brings each.

## Where next

- To see it work, take [A tour of the analyzer](analyzer-tour.md).
- [Reading a flight log](reading-a-flight-log.md) says how each reading and its bound are taken.
- [Decisions and roadmap](decisions-and-roadmap.md) says what comes next and when.

**Sources.** The public flights are among those RocketPy's documentation flies against their
teams' logs. HPR Sim flies each in ERA5 weather: generated using Copernicus Climate Change Service
information 2026, and contains modified Copernicus Climate Change Service information 2026.
Neither the European Commission nor ECMWF is responsible for any use made of it. The
[residuals report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md)
gives the full attribution and the ERA5 citation.
