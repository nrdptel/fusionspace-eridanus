# The analyzer's survey: the tools it meets, where it aims to win, and where it is behind

Survey taken 2026-12-19.

This note is the analyzer's survey that [ADR-209](../decisions/0209-the-2026-10-08-best-on-the-market-measured.md)
§11 asks for ([M10.2b4][m10-2b4]). The analyzer is `hpr analyze` (a log read alone, no design file), `hpr compare` (a
log beside its simulation) and `hpr fit` (a simulation fitted to a log). It builds on [what each flight-log tool
does](log-analyzer-tools.md) and [its table](log-analyzer-tools-table.md), whose keys, such as [AC1], it uses. Each
statement about another tool was re-checked against its public documents on 2026-12-19, unless a date says otherwise.
Each figure about the analyzer comes from a committed report, named by path and key. Under ADR-209 §2, "better" stands
only beside a committed comparison; none exists for the analyzer, so its axes are aims. **Inference** marks reasoning.

**In short.**

- **The field is 23 tools**: 15 makers' programs and log services, a new log-book app and 7 simulators. Since
  2026-12-11, FlightLab reworked six makers' imports, Astraea rewrote its accuracy page, and SDSHub replaced
  Fluctus Control Center. The new app, Fili Rocketry, claims at least 12 types of altimeter.
- **Axis 1, a reading with its error stated.** Twelve readings carry 90% intervals, and all 24 rows of the
  synthetic sets' coverage test hold. No other tool documents a range on a logged apogee, speed or descent rate.
- **Axis 2, a log explained by its simulation.** Seven public flights are compared phase by phase, and a fit gives
  drag, impulse, wind and mass with tested intervals. Four tools compare and four fit drag; none fits wind or mass.
- **Axis 3, many makers' layouts read offline.** The importer reads 1,051 files of 55 log families, none refused,
  from a command or a library, with no account and nothing published.
- **Where it is behind:** no download from a device, no phone at the field, no 3D replay of its own, no named flight
  faults and no measured comparison with any tool. The fit's drag interval fails one synthetic set's test, and no
  interval has been checked on a real flight.

## How it was taken

Each source was fetched on 2026-12-19 by a web read, `curl`, GitHub's API or Apple's public app lookup. Pocket Rocket
Flight Lab is GPL-3.0, so only its Markdown files were opened, no source. Nothing was run, no account was made, no one
was contacted, and no forum or Reddit post was used. One web search for new tools found Fili Rocketry.

- **Read in part.** FlightLab's app and Altimeter Cloud's list of makes need a sign-in; their public pages were read
  [JL5][AC2]. Apogee's pages no longer describe RockSim Pro's log replay, so it rests on release notes archived on
  2026-10-14 [RS2].
- **Older dates kept.** Manuals not fetched again keep the table's 2026-12-11: Altus Metrum's, Featherweight's,
  Eggtimer's, Missile Works', Entacore's, FlightSketch's and Silicdyne's, and RocketPy's source files [RP2]. Each
  page that lists them was re-read and names the same version, but Silicdyne's, which now points to SDSHub.

## The tools it competes with, and what each does best

What each does best is **Inference** from its documented features. "Read" gives the day its documents were checked,
12-19 being 2026-12-19; a second date marks a document kept from 2026-12-11.

| Tool | What it does best, by its documents | Read | Keys |
|---|---|---|---|
| AltosUI | the fullest free desktop review of one maker's logs; CSV and KML out | 12-19; manual 12-11 | [AM1][AM3] |
| MicroPeak program | a one-sensor log, its manual naming the fixed model it uses | 12-19; manual 12-11 | [AM2][AM4] |
| Featherweight UI | the richest automatic summary, on a phone, after landing | 12-19; guide 12-11 | [FW3][FW6] |
| Featherweight FIP | why a deployment fired: conditions and outputs on one axis | 12-19; manual 12-11 | [FW4][FW5] |
| Eggtimer's pages | a summary at the field with nothing installed | 12-19; manual 12-11 | [EG1] |
| DataCap | a stable download and text export of PerfectFlite logs | 12-19; manual 12-11 | [PF1][PF2] |
| mDACS 1.61 | the launch-day height correction, from two temperatures and humidity | 12-19; manual 12-11 | [MW1][MW4] |
| mDACS 2.0.1 | Mac and Windows; an anomaly analyzer, claimed and not described | 12-19 | [MW1][MW2] |
| mDACS Web | both sensors' apogee side by side, in a browser by Bluetooth | 12-19; manual 12-11 | [MW2][MW5] |
| Entacore AIM | the widest sensor set in one viewer | 12-19; manual 12-11 | [EN1][EN3] |
| FlightSketch | a phone app and a web flight log; the Mini is out of stock | 12-19; guide 12-11 | [FS1][FS2] |
| AltimeterThree app | events marked automatically; many flights exported as one table | 12-19 | [JL1][JL3] |
| FlightLab | most makers' logs in one place; up to 200 flights compared | 12-19 | [JL4][JL6] |
| Altimeter Cloud | 15 named checks; drag and thrust from a log alone; adjusted apogee | 12-19 | [AC1][AC2][AC5] |
| SDSHub | Silicdyne's blackbox review, in Chrome or on Windows | 12-19 | [SD4] |
| Fili Rocketry | a log book across at least 12 altimeter types and two simulators' files | 12-19 | [FI1] |
| OpenRocket | nothing with a log; the drag override a hand fit goes into | 12-19 | [OR1][OR3][OR4] |
| RASAero II | nothing with a log; a page of 36 measured apogees | 12-19 | [RA2][RA3] |
| RockSim 12 | nothing with a log | 12-19 | [RS1][RS2] |
| RockSim Pro | the flown path in 3D beside the predicted one | 12-19; notes archived | [RS2][RS4][RS7] |
| RocketPy | the fullest whole-trace error statistics, for a flyer who writes Python | 12-19 | [RP1][RP5] |
| Pocket Rocket Flight Lab | the fullest log workflow in a simulator: re-fly, compare, calibrate | 12-19 | [PR1][PR4] |
| Astraea | a fitted drag handled with care; failed blind tests kept on its page | 12-19 | [AS1][AS2][AS3] |

### What moved since 2026-12-11

- **FlightLab** reached 1.2.454 on 2026-12-18; builds of 2026-12-14 and 15 added or fixed imports from Altus Metrum,
  Eggtimer, FlightSketch, ZetaPost, MicroPeak and Featherweight [JL6]. It needs a connection and a sign-in [JL5].
- **Altimeter Cloud** takes nine file types by file, USB or Bluetooth, recomputes another make's flight from its raw
  pressure and acceleration, and publishes each upload [AC2]. Flight 1691 shows the same 15 checks [AC1].
- **Astraea**'s changelog heads a 2.0.0 of 2026-12-15; its newest tag is 1.0.0 [AS3][AS6]. Its 90% apogee interval
  from 61 flights, left out one airframe at a time, held 85.4% of airframes and 70.5% of flights [AS2]; the 2.0.0
  entry says 88.8% [AS3]. Its first blind set put 2 of 9 flights inside, against a target of 80% [AS2].
- **Pocket Rocket Flight Lab** has no commit on `main` since 2026-12-08 nor release since build 354 (2026-12-06).
- **SDSHub** replaces Fluctus Control Center, by Silicdyne's page, and names blackbox review and no calculator [SD4].
  **OpenRocket**'s 26.11 beta adds Monte Carlo and no log import [OR3]; its import request is open since 2023-09-27
  [OR4]. **RocketPy** is still 1.14.0 [RP5].
- **Fili Rocketry** is new: a free iPhone, iPad and Mac app, out 2026-10-12, 1.2.1 on 2026-12-10. Its listing names
  nine brands and files from "the two most popular simulators", and no comparison, fit or range [FI1].

## Where it aims to win

Each axis is where the analyzer aims to lead, tied to the report that would show it. None is a measured win: no
committed report runs another tool on the same logs.

### 1. A reading from a log with its error stated

Each reading states a bound and, for twelve readings, a 90% interval, or is withheld with a reason. In
[`synthetic-flights.json`](../../validation/reports/synthetic-flights.json) at `intervals.sets[].checks[]`, all 24
rows hold: twelve readings on each of sets A and B, of 1,000 flights each. The apogee height on set A had 820
compared: 55 truths below the interval, 720 inside, 45 above. Set B had 845: 40, 758 and 47. The report's withheld
table names ten reasons, such as `transonic` and `sampled_too_slowly`. With the day's temperature given,
`intervals.sets[].known_air` holds on all 6 rows, with at most 4.53% of truths above, the side that flatters.

No other tool of the 23 documents a range on a reading from a log. Altimeter Cloud's one ± is on the rail angle [AC1].
Ranges elsewhere are on predictions: Pocket Rocket Flight Lab's apogee ±, Astraea's 90% interval, Monte Carlo in
RocketPy and OpenRocket's beta [PR2][AS2][RP2][OR3]. **Inference:** a waiver or a record needs a logged apogee's
error, so this is the axis flyers would feel first.

### 2. A log explained by its simulation, with fitted values and their intervals

`hpr compare` sets a log beside its simulation, read as the log's altimeter would read it.
[`flight-residuals.json`](../../validation/reports/flight-residuals.json) at `flights` holds 7 public flights, each
with height and speed residuals by phase and each reading beside its simulated value. On one, the logged apogee is
458.96 m (90% interval 431.48 to 486.13 m) against 464.01 m simulated. `hpr fit` fits drag, impulse, wind and mass.
In [`fit-intervals.json`](../../validation/reports/fit-intervals.json) at `sets[].checks`, the least-squares
intervals pass on all five on set A and on four of five on set B. In
[`from-boost.json`](../../validation/reports/from-boost.json) at `summary`, apogee predicted from a log cut after
burnout missed by 2.37% on average, against 5.75% for the forward simulation, on the 2 flights it covers.

Four other tools set a log beside a simulation: RocketPy with MAE, RMSE and four events, Pocket Rocket Flight Lab
event by event, Astraea by a tolerance band, RockSim Pro in 3D [RP1][PR4][AS4][RS2]. Four fit drag from a log and
stop there: Altimeter Cloud, Pocket Rocket Flight Lab, Astraea and RockSim Pro [AC5][PR1][AS1][RS7]. None documents a
fit of wind or mass, or an interval on a fitted value. Altimeter Cloud's impulse article lists error sources and gives
no interval [AC5].

### 3. Many makers' layouts, read offline, from a command or a library

[`log-import.json`](../../validation/reports/log-import.json) at `families` lists 77 families of file. Its 55 log
layouts with a reader hold 1,051 files, each read, none refused; the rest are 3 damaged files and files that are not
logs. Reading needs no network, account or upload, and the same readers serve `hpr analyze`, Python and Rust
([reading a flight log](../reading-a-flight-log.md)).

Three others read many makers: FlightLab, a web service with a sign-in [JL5]; Altimeter Cloud, whose uploads are
public pages [AC2]; and Pocket Rocket Flight Lab, an offline app reading 25 altimeters of seven makers [PR1][PR4].
Fili Rocketry claims nine brands [FI1]. **Inference:** families and altimeters are counted differently, so these
counts don't rank the tools. The aim is the offline library, not the larger number.

## Where it won't win yet

- **No measured comparison.** [`scoreboard.md`](../../validation/reports/scoreboard.md) has no row for the analyzer,
  so no axis above can say "better" (ADR-209 §2). Each lead is an absence in another tool's documents.
- **No real flight checks an interval.** The readings', the smoother's, the fit's and the day's-air intervals were
  tested on synthetic flights only ([G34, G33, G38, G42](../evidence.md#g34)). The from-boost prediction covers 2 of
  the 7 public flights, as 4 climbed past 227.7 m/s (747 ft/s) and 1 has no top speed; its interval is unbounded.
- **Intervals that fail.** In `fit-intervals.json`, set B's least-squares drag interval fails, with 79 truths below,
  890 inside and 31 above ([ADR-368, the gap recorded][adr-368]). A second rule passed every row and failed a class
  ([ADR-385, M7.3g ended][adr-385]). The Bayesian option's drag fails on both sets and its impulse on set B. The mass
  is not identified on either set: its median interval width is 0.0349 of the weighed mass, against 0.036 stated.
- **No download from the device.** The analyzer reads files. Altimeter Cloud takes a log by USB or Bluetooth [AC2].
  Featherweight UI and the AltimeterThree app download by Bluetooth [FW6][JL3], as mDACS Web does by its manual [MW5].
- **No phone at the field.** The analyzer is a command line, Python and Rust; phones wait for [M9.4, the mobile
  apps][m9-4]. Featherweight UI, the AltimeterThree app, Eggtimer's pages and Pocket Rocket Flight Lab give a summary
  there [FW6][JL3][EG1][PR1].
- **No 3D replay of its own.** `hpr analyze --ghost` writes a path for an outside viewer
  ([ghost files](../format/ghost-files.md)); the replay is [M9.2, 3D replay][m9-2]. RockSim Pro replays three
  Featherweight files in 3D [RS2], and Altimeter Cloud animates a flight [AC1].
- **No named flight faults.** Altimeter Cloud runs 15 named checks, from a pressure dip at ignition to a slow
  parachute, and gives the best delay and a possible ejection with its shock [AC1]. The analyzer withholds a reading
  with a reason and warns of known issues; it names no fault in the flight. Nor does it give a thrust curve or an
  impulse against the motor's rating, as Altimeter Cloud does [AC5].
- **One flight at a time.** FlightLab compares up to 200 flights [JL6]. The analyzer puts two logs of one flight on
  one clock ([`two-logs.json`](../../validation/reports/two-logs.json) at `sections`).
- **Formats others read.** FlightLab reads MicroPeak and FlightSketch logs [JL6], Pocket Rocket Flight Lab Jolly
  Logic's [PR1]. The analyzer has no sample of a MicroPeak's memory or an AltimeterThree export ([formats that need
  samples](../format/flight-logs.md#formats-that-need-samples)), and no FlightSketch, ZetaPost or `.aclz` reader.
- **No day's air without the flyer.** Altimeter Cloud can take a weather model's sea-level pressure [AC1]. The
  analyzer corrects only from a temperature the flyer gives, and otherwise notes a day past 15 K.

## Open questions

- Does Fili Rocketry compare a log with a simulation, or fit anything? Its listing says neither way.
- Which of Astraea's three interval figures is current? Its README, changelog and accuracy page disagree.
- Would RocketPy's `FlightComparator` on the 7 public flights give the scoreboard its first analyzer row?
  **Inference:** it is the one comparison tool that is MIT and scriptable, so it is the cheapest to add.

## Sources

All read 2026-12-19. Keys not listed here are in [the table's sources](log-analyzer-tools-table.md#sources), with
their terms; a document there is cited only, unless its terms allow reuse. Cached privately under
`refs/research/analyzer-survey/`, never committed: Pocket Rocket Flight Lab's (GPL-3.0) and Astraea's (Apache-2.0)
Markdown files, Apogee's version history, current and archived, and *Peak of Flight* 666.

- [AC1] <https://www.altimetercloud.com/flights/1691/>. [AC2] <https://www.altimetercloud.com/upload/>. [AC5]
  <https://www.altimetercloud.com/rocketry-news/calculating-a-flights-motor-impulse-from-the-flight-data/>.
- [AM3] <https://altusmetrum.org/AltOS/> (1.9.22, 2025-08-25; GPL v2). [AM4] <https://altusmetrum.org/MicroPeak/>.
- [AS1] to [AS4], [AS6]: README.md, docs/accuracy.md, CHANGELOG.md, docs/flight-validation/README.md and tags of
  <https://github.com/akhan157/astraea>, `main` at `901db64c` (2026-12-19).
- [EG1] <https://eggtimerrocketry.com/home/support/> and its Quantum page, linking manual 1.09G. [EN1]
  <https://entacore.com/downloads> (AIM XTRA 4.4.0). [PF1] <http://www.perfectflite.com/Download.html>.
- [FI1] Fili Rocketry: Fly It, Log It, <https://apps.apple.com/app/id6779057745>, its listing by Apple's lookup.
- [FS1] <https://flightsketch.com/store/catalog/flightsketch-mini_1/>. [FW5]
  <https://www.featherweightaltimeters.com/interface-program.html>. [FW6]
  <https://apps.apple.com/us/app/featherweight-ui/id1641310058> (1.1.11, 2026-12-16, by Apple's lookup).
- [JL1] Apple's lookup for the AltimeterThree app (5.4.00, 2026-11-21). [JL3]
  <https://jollylogic.com/support/altimeterthree-user-guide/>. [JL4] <https://jollylogic.com/introducing-flightlab/>.
  [JL5] <https://flightlab.jollylogic.com/faq.html>. [JL6] <https://flightlab.jollylogic.com/changelog.html>. [JL7]
  <https://flightlab.jollylogic.com/modes/rockets.html>.
- [MW1] <https://www.missileworks.com/downloads>. [MW2] <https://www.missileworks.com/news>. [OR1] <https://openrocket.info/features.html>.
  [OR3] <https://github.com/openrocket/openrocket/releases> (24.12; 26.11 beta, 2026-11-18). [OR4] <https://github.com/openrocket/openrocket/issues/2356>.
- [PR1], [PR2], [PR4]: README.md, VALIDATION.md and CHANGELOG.md of
  <https://github.com/dustintlee-blahblah/PocketRocketFlightLab>, `main` at `4f0c3803` (2026-12-08).
- [RA2] <https://www.rasaero.com/dl_software_ii.htm> (1.0.2.0). [RA3] <https://www.rasaero.com/comparisons-alt.htm>.
- [RS1] <https://www.apogeerockets.com/Rocket_Software/RockSim> (12). [RS2] its version history (12.0.0, 2026-11-10),
  <https://www.apogeerockets.com/RockSim/Version_History>; RockSim Pro 4.2.3f2's notes (2025-02-26) as archived at
  <https://web.archive.org/web/20261014015020/https://www.apogeerockets.com/RockSim/Version_History>. [RS4]
  <https://www.apogeerockets.com/Rocket_Software/RockSim_Pro>. [RS7] *Peak of Flight* 666, 2025-12-02, p. 7.
- [RP1] <https://docs.rocketpy.org/en/latest/user/flight_comparator.html>. [RP5] <https://pypi.org/project/rocketpy/>.
  [SD4] <https://silicdyne.net/sdsh-welcome/>.

[adr-368]: ../decisions/0368-the-fits-drag-interval-fails-set-bs-test-on-the-default-flight-recorded.md
[adr-385]: ../decisions/0385-m7-3g2-a-second-rule-passes-every-row-and-fails-a-class.md
[m10-2b4]: ../decisions-and-roadmap.md#m10-2b4
[m9-2]: ../decisions-and-roadmap.md#m9-2
[m9-4]: ../decisions-and-roadmap.md#m9-4
