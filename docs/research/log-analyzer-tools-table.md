# The flight-log tools, cell by cell

The table behind [what each flight-log tool does today](log-analyzer-tools.md): 22 programs, ten columns each, every
cell cited. It is one table, cut into three by column so a row fits the page. Every source was read on 2026-12-08 and
again on 2026-12-11, from documents only: manuals, makers' pages, release notes and store listings. No program was run.

**How to read a cell.** A key such as [AM1] points into [Sources](#sources), which gives each document's version and
date. **n.d.** means not documented: that tool's documents were searched for the capability and every hit was read in
context ([the search terms](#search-terms)). It says what the documents hold, not what the program does. "Unstated"
means the documents name no license. Rows 1 to 15 are altimeter makers' programs and log services; rows 16 to 22 are
simulators. AltosDroid and the TeleGPS program are left out: the first is a live receiver with no log view, the second
a cut-down AltosUI [AM1].

## What it reads, and what it reports from a log

| Tool | Reads | Reports from the log | Range on a reading |
|---|---|---|---|
| 1 AltosUI | own `.eeprom`, `.telem` [AM1] | 15-row summary; drogue, main rates apart [AM1] | n.d. [AM1] |
| 2 MicroPeak program | its device; own saved files [AM2] | 9-row summary; one descent rate [AM2] | n.d. [AM2] |
| 3 Featherweight UI | own devices, by Bluetooth [FW1] | summary; drogue and main rates apart [FW3] | n.d. [FW1][FW3] |
| 4 Featherweight FIP | Raven; Blue Raven, Blue Jay files [FW5] | traces only, no statistics [FW4] | n.d. [FW4] |
| 5 Eggtimer's pages | no reader; the device serves them [EG1] | summary; no descent rate [EG1][EG2] | n.d. [EG1][EG3] |
| 6 DataCap | PerfectFlite, by cable [PF2] | graphs and a sample list; no summary [PF2] | n.d. [PF2] |
| 7 mDACS 1.61 | own `.rff`, `.rtx`; the RRC3 [MW3] | summary; drogue and main rates apart [MW3] | n.d. [MW3] |
| 8 mDACS 2.0.1 | RRC3, RTx; 1.61's files [MW2] | traces; a summary, fields unlisted [MW2] | n.d. [MW2] |
| 9 mDACS Web | the RRC4, by Bluetooth [MW5] | summary; rates apart; two apogees [MW5] | n.d. [MW5] |
| 10 Entacore AIM | own `.xtra`; the device [EN3] | maxima and times; no descent rate [EN3] | n.d. [EN3] |
| 11 FlightSketch | its device, by Bluetooth [FS2] | apogee, speed, one descent rate [FS3] | n.d. [FS2] |
| 12 AltimeterThree app | its device, by Bluetooth [JL3] | events marked; burn, speed, rates [JL2][JL3] | n.d. [JL3] |
| 13 FlightLab | nine named families; plain CSV [JL4][JL6] | events marked; sets of 200 flights [JL6] | n.d. [JL6] |
| 14 Altimeter Cloud | own; "any altimeter" [AC2] | summary, phase tables, events [AC1] | rail angle only [AC1] |
| 15 Fluctus Control Center | own `.fbb` [SD1] | summary, timeline; touchdown speed [SD1][SD3] | n.d. [SD1] |
| 16 OpenRocket | none; listed as planned [OR1] | nothing [OR2] | none: reads no log |
| 17 RASAero II | none [RA1] | nothing; a comments field [RA1] | none: reads no log |
| 18 RockSim 12 | n.d. [RS2][RS3] | nothing [RS3] | n.d. [RS3] |
| 19 RockSim Pro | three Featherweight CSVs [RS2] | Cd and CP table from the log [RS2][RS7] | n.d. [RS4] |
| 20 RocketPy | plain CSV, columns mapped [RP3] | four events, in the comparison [RP1] | n.d. [RP2] |
| 21 Pocket Rocket Flight Lab | 25 altimeters, seven makers [PR1][PR4] | events marked; coast drag [PR4] | n.d. [PR2] |
| 22 Astraea | time and altitude table; GPX [AS3][AS4] | the comparison only [AS1] | n.d. [AS1] |

## What it does beyond the readings

| Tool | Beside a simulation | Fits | Day's air | Names a fault |
|---|---|---|---|---|
| 1 AltosUI | n.d. [AM1] | n.d.; thrust curve planned [AM3] | n.d.; model unstated [AM1] | n.d. [AM1] |
| 2 MicroPeak program | n.d. [AM2] | n.d. [AM2] | fixed standard model [AM2] | n.d. [AM2] |
| 3 Featherweight UI | n.d. [FW1] | n.d. [FW1] | standard, uncorrected [FW3] | n.d. [FW3] |
| 4 Featherweight FIP | n.d. [FW4] | n.d. [FW4] | standard, uncorrected [FW4] | n.d. [FW4] |
| 5 Eggtimer's pages | n.d. [EG1] | n.d. [EG1] | n.d.; model unstated [EG1] | status, unfired, failsafe [EG1][EG2] |
| 6 DataCap | n.d. [PF2] | n.d. [PF2] | US Standard; none named [PF3] | n.d. [PF2] |
| 7 mDACS 1.61 | n.d. [MW3] | n.d. [MW3] | two temperatures, humidity [MW4] | n.d. [MW3] |
| 8 mDACS 2.0.1 | n.d. [MW2] | n.d. [MW2] | n.d. [MW2] | claimed, unlisted [MW2] |
| 9 mDACS Web | n.d. [MW5] | n.d. [MW5] | standard; nothing entered [MW5] | the RRC4's CLI log only [MW5] |
| 10 Entacore AIM | n.d. [EN3] | left to a spreadsheet [EN3][EN4] | standard; pad height set [EN3] | n.d. [EN3] |
| 11 FlightSketch | n.d. [FS2] | n.d. [FS2] | n.d.; weather stored [FS2][FS3] | n.d. [FS2] |
| 12 AltimeterThree app | n.d. [JL3] | n.d. [JL3] | n.d. [JL3] | n.d. [JL3] |
| 13 FlightLab | claimed; no import [JL7] | n.d. [JL6] | n.d. [JL6] | early ejection, signed [JL6] |
| 14 Altimeter Cloud | n.d. [AC7] | coast drag, thrust [AC1][AC5] | adjusted apogee [AC1] | 15 checks [AC1][AC4] |
| 15 Fluctus Control Center | n.d. [SD1] | thrust, Cd calculators [SD1] | n.d. [SD1] | claimed, unlisted [SD1] |
| 16 OpenRocket | by hand [OR2] | by hand: Cd override [OR2] | n.d. [OR2] | n.d. [OR2] |
| 17 RASAero II | by hand [RA1] | by hand: chute Cd, launch angle [RA1] | n.d. [RA1] | n.d. [RA1] |
| 18 RockSim 12 | by hand [RS8] | by hand: Cd override [RS6] | n.d. [RS3] | n.d. [RS3] |
| 19 RockSim Pro | 3D replay; no statistic [RS2][RS8] | Cd from the log [RS2][RS7] | n.d. [RS4] | n.d. [RS8] |
| 20 RocketPy | RMSE, MAE, four events [RP1] | n.d. [RP2] | parts, no recipe [RP6] | n.d. [RP2] |
| 21 Pocket Rocket Flight Lab | event by event [PR4] | drag, gated [PR4] | on the prediction [PR3] | two named [PR1] |
| 22 Astraea | tolerance band [AS4] | drag scale, coast [AS3] | n.d. [AS1][AS2] | mismatch regions [AS4] |

## Running it

| Tool | Systems; network | License; price | Newest release |
|---|---|---|---|
| 1 AltosUI | Linux, macOS, Windows; offline [AM1] | GPL v2; free [AM3] | 1.9.22, 2025-08-25 [AM3] |
| 2 MicroPeak program | Linux, macOS, Windows; offline [AM2] | GPL v2; free [AM4] | 1.9.22, 2025-08-25 [AM4] |
| 3 Featherweight UI | iOS, Android; offline at the range [FW7][FW8] | unstated; free [FW6] | 1.1.10, 2026-10-16 [FW6] |
| 4 Featherweight FIP | Windows; offline [FW5] | unstated; free [FW5] | 2.0, undated [FW5] |
| 5 Eggtimer's pages | any browser on the device's WiFi [EG1] | no program | manuals 2024; firmware 2026-12 [EG1][EG3] |
| 6 DataCap | Windows, Mac; offline [PF1][PF2] | unstated; free [PF1] | undated; manual of 2014 [PF1][PF2] |
| 7 mDACS 1.61 | Windows; offline [MW3] | unstated; free [MW1] | 1.61, undated [MW1] |
| 8 mDACS 2.0.1 | Windows, macOS [MW1][MW2] | unstated; free [MW1] | 2.0.1; post of 2026-10-02 [MW1][MW2] |
| 9 mDACS Web | Bluetooth browsers; cached page [MW5] | unstated; free [MW5] | undated; post of 2026-11-30 [MW2] |
| 10 Entacore AIM | Windows; map online [EN3] | unstated; free [EN5] | XTRA 4.4.0, undated [EN1] |
| 11 FlightSketch | iOS, Android; web log online [FS2] | unstated; free [FS1] | 3.0.7, 2020; listings gone [FS1][FS4] |
| 12 AltimeterThree app | iOS, Android; offline [JL1][JL3] | unstated; free [JL1] | 5.4.00, 2026-11-21 [JL1] |
| 13 FlightLab | web; network and sign-in [JL5] | unstated; free [JL6] | notes to 1.2.433, 2026-12-01 [JL6] |
| 14 Altimeter Cloud | web; network and account [AC2] | unstated; free [AC2] | upload tool v1.1, undated [AC2] |
| 15 Fluctus Control Center | Windows; offline [SD1] | unstated; free [SD2] | 1.8b, 2025-12-01 [SD3] |
| 16 OpenRocket | Windows, macOS, Linux; offline [OR2] | GPL; free [OR1] | 24.12, 2025-07-27; beta, 2026-11-18 [OR3] |
| 17 RASAero II | Windows; no network named [RA1][RA2] | unstated; free [RA2] | 1.0.2.0, 2019-05-22 [RA2] |
| 18 RockSim 12 | Windows, macOS; key [RS1][RS5] | proprietary; $55.00 [RS1] | 12.0.0, 2026-11-10 [RS2] |
| 19 RockSim Pro | Windows, macOS; maps online [RS4] | proprietary; $30.00 a month [RS4] | "RS-PRO 5", undated [RS5] |
| 20 RocketPy | Python 3.10 or later; offline [RP2][RP5] | MIT; free [RP5] | 1.14.0, 2026-12-02 [RP5] |
| 21 Pocket Rocket Flight Lab | phone or browser; offline [PR1] | GPL v3+; free [PR1] | build 354, 2026-12-06 [PR5] |
| 22 Astraea | browser; three systems [AS1] | Apache-2.0; free [AS1] | 1.0.0, 2026-12-11 [AS3][AS6] |

## What each does best

All **Inference**, from the documented features.

- **AltosUI**: the fullest free desktop review of one maker's logs, with clean CSV and KML exports.
- **Featherweight UI**: the richest automatic summary, on a phone, minutes after landing. **FIP**: why a deployment
  happened, with each logic condition and output voltage on one time axis.
- **Eggtimer**: a summary at the field with nothing installed. **DataCap**: a stable download and text export.
- **mDACS 1.61**: the launch-day height correction. **mDACS Web**: both sensors' apogee and top speed side by side; the
  RRC4's own log records why the firmware called apogee.
- **Entacore AIM**: the widest sensor set in one viewer, and a replay of a real flight into the device.
- **FlightLab**: most makers' logs in one place, and many flights compared at once, free.
- **Altimeter Cloud**: a drag figure and a thrust curve from a log with no simulator, an adjusted apogee, and the
  longest list of named checks on a flight.
- **Fluctus Control Center**: thrust and drag calculators whose manual states the first one's bias.
- **OpenRocket** and **RASAero II**: nothing with the log. The first holds the drag override a hand-tuned correction
  goes into; the second publishes 36 measured apogees [RA3]; [PR2] takes 29 designs from its example files.
- **RockSim Pro**: the flown path in 3D against the predicted one at the launch site.
- **RocketPy**: the fullest error statistics between a simulation and data, for a flyer who writes Python.
- **Pocket Rocket Flight Lab**: the fullest log workflow in a simulator: read, re-fly, compare, warn, calibrate.
- **Astraea**: the most careful handling of a fitted drag, and failed blind tests kept on its accuracy page.

## Search terms

Each tool's text was searched without regard to case, and every hit was read in context. The terms were `simulat`,
`overlay`, `import`, `compar`, `drag`, `Cd`, `coefficient`, `fit`, `impulse`, `thrust`, `mass`, `wind`, `temperature`,
`standard atmos`, `density alt`, `sea level`, `correct`, `uncertain`, `error`, `accura`, `±`, `fault`, `anomal`,
`diagnos`, `warning`, `brownout`, `tumbl` and the simulators' names. The largest sets were Eggtimer's 17 documents,
RASAero II's 154-page manual and RocketPy's 214 documentation source files and rendered API reference.

## Sources

All read 2026-12-08 and again 2026-12-11. Only Altus Metrum's manuals (Creative Commons ShareAlike 3.0), OpenRocket's
website (CC BY-SA 4.0), RocketPy (MIT) and Astraea (Apache-2.0) state terms that allow reuse; the rest are cited only,
with private copies under `refs/`. Pocket Rocket Flight Lab is GPL-3.0-or-later and OpenRocket and AltOS are GPL:
documentation only, no source opened.

- [AM1] Altus Metrum, *The Altus Metrum System*, v1.9.22.2, 2025-10-13,
  <https://altusmetrum.org/AltOS/doc/altusmetrum.pdf>: §12.3 to §12.5 and Figures 19, 20 (pp. 34 to 37), ch. 13. [AM2]
  *MicroPeak Owner's Manual*, same version, <https://altusmetrum.org/AltOS/doc/micropeak.pdf>: pp. 5 to 9, 15 to 17.
  [AM3] <https://altusmetrum.org/AltOS/> (releases, Future Plans, License). [AM4] <https://altusmetrum.org/MicroPeak/>.
- [FW1] Featherweight, *Blue Raven User's Guide*, 2026-05-12. [FW3] *Blue Jay User's Guide*, v1.2, May 2026, PDF pp. 13
  to 16. [FW4] *Raven User's Manual*, 2020-08-15, PDF pp. 11, 12. [FW5]
  <https://www.featherweightaltimeters.com/interface-program.html>. [FW6] App Store, "Featherweight UI",
  <https://apps.apple.com/us/app/featherweight-ui/id1641310058>. [FW7] its Google Play listing, updated 2026-10-21.
  [FW8] <https://www.featherweightaltimeters.com/original-gps-tracker.html>. Each manual is on its product's page.
- [EG1] Eggtimer Rocketry, Quantum manual, firmware 1.09G, PDF pp. 33 to 39. [EG2] Proton manual, 2.01C, PDF pp. 41 to
  46, 60. [EG3] Quasar manual, 1.02s, PDF pp. 37, 38, and its support page's firmware list. All from
  <https://eggtimerrocketry.com/home/support/>; 17 documents searched.
- [PF1] PerfectFlite, <http://www.perfectflite.com/Download.html>. [PF2] DT4U manual, 9 pp., PDF dated 2014-09-27.
  [PF3] StratoLoggerCF manual, PDF p. 4.
- [MW1] Missile Works, <https://www.missileworks.com/downloads>. [MW2] <https://www.missileworks.com/news> ("mDACS
  2.0", 10/2/2026; the RRC4 post, 11/30/2026). [MW3] mDACS manual, rev. 1.71, pp. 2 to 16. [MW4] RRC3 manual, rev.
  1.71, pp. 23, 24. [MW5] RRC4 manual v1.7, PDF pp. 3 to 38.
- [EN1] Entacore, <https://entacore.com/downloads>. [EN3] AIM XTRA and BASE manual "4.x.x v7", PDF pp. 26 to 34, 42 to
  48. [EN4] AIM USB 4 manual, 2021-04-01, p. 9. [EN5] <https://entacore.com/products/aim-xtra>.
- [FS1] FlightSketch, <https://flightsketch.com/store/catalog/flightsketch-mini_1/>. [FS2] Mini guide, revised
  07/27/2020, <https://flightsketch.com/media/FSMiniGuide3.pdf>. [FS3] flight page 4822, for its layout. [FS4] Apple's
  public lookup for the app's id: no result.
- [JL1] Jolly Logic, Apple's listing data for the AltimeterThree app. [JL2] its Google Play listing. [JL3]
  <https://jollylogic.com/support/altimeterthree-user-guide/>. [JL4] <https://jollylogic.com/introducing-flightlab/>,
  2026-11-19. [JL5] <https://flightlab.jollylogic.com/faq.html>. [JL6]
  <https://flightlab.jollylogic.com/changelog.html>; the site's home page showed 1.2.437 on 2026-12-11. [JL7]
  <https://flightlab.jollylogic.com/modes/rockets.html>.
- [AC1] Altimeter Cloud, flight page 1691, <https://www.altimetercloud.com/flights/1691/>. [AC2]
  <https://www.altimetercloud.com/upload/>. [AC3] <https://www.altimetercloud.com/support/nano-v1/accuracy/>. [AC4]
  <https://www.altimetercloud.com/support/nano-v1/flight-info-page/>. [AC5] its article of 2026-10-18,
  <https://www.altimetercloud.com/rocketry-news/calculating-a-flights-motor-impulse-from-the-flight-data/>. [AC6]
  <https://www.altimetercloud.com/support/software-and-technical/truefuse/>. [AC7]
  <https://www.altimetercloud.com/tools/altitude_prediction/>. [AC8] its flight list and filter by maker,
  <https://www.altimetercloud.com/flights/>.
- [SD1] Silicdyne, Fluctus documentation, v1.7b, 2025-02-02, PDF pp. 53 to 59,
  <https://silicdyne.net/resources/docs/fluctus_fulldoc_v1_7b_EN.pdf>. [SD2] <https://silicdyne.net/docs/home/>. [SD3]
  <https://silicdyne.net/changelog-fluctus/>. [SD4] <https://silicdyne.net/sdsh-welcome/>.
- [OR1] OpenRocket, <https://openrocket.info/features.html>; the site is CC BY-SA 4.0. [OR2]
  <https://openrocket.readthedocs.io/en/latest/>, 17 pages. [OR3] <https://github.com/openrocket/openrocket/releases>,
  45 releases' notes. [OR4] <https://github.com/openrocket/openrocket/issues/2356>.
- [RA1] Rogers Aeroscience, *RASAero II Users Manual*, 1.0.2.0, pp. 57, 82, 125, 148, 150,
  <https://www.rasaero.com/dloads/RASAero%20II%20Users%20Manual.pdf>. [RA2]
  <https://www.rasaero.com/dl_software_ii.htm>. [RA3] <https://www.rasaero.com/comparisons-alt.htm>.
- [RS1] Apogee Components, <https://www.apogeerockets.com/Rocket_Software/RockSim>, RockSim 12's page by 2026-12-11.
  [RS2] <https://www.apogeerockets.com/RockSim/Version_History>; its RockSim Pro notes, gone by 2026-12-11, as archived
  at <https://web.archive.org/web/20261014015020/https://www.apogeerockets.com/RockSim/Version_History>. [RS3]
  <https://www.apogeerockets.com/RockSim/RockSim9_Features> and its Information, FAQ and Help pages. [RS4]
  <https://www.apogeerockets.com/Rocket_Software/RockSim_Pro>. [RS5]
  <https://www.apogeerockets.com/RockSim/System_Requirements>. [RS6] *Peak of Flight* 651, 2025-05-06, pp. 5 to 12, 15,
  <https://www.apogeerockets.com/education/downloads/Newsletter651.pdf>. [RS7] *Peak of Flight* 666, 2025-12-02, pp. 7
  to 9, <https://www.apogeerockets.com/education/downloads/Newsletter666.pdf>. [RS8]
  <https://www.apogeerockets.com/Advanced_Construction_videos/Rocketry_Video_473>.
- [RP1] RocketPy 1.14.0, <https://docs.rocketpy.org/en/latest/user/flight_comparator.html>. [RP2] its 214 documentation
  source files at `master`, <https://github.com/RocketPy-Team/RocketPy/tree/master/docs>. [RP3] the docstrings of
  `flight_data_importer.py` and `flight_comparator.py`. [RP4] <https://docs.rocketpy.org/en/latest/examples/>. [RP5]
  its changelog, releases and PyPI record, <https://pypi.org/project/rocketpy/>. [RP6] the rendered `Environment`
  reference, <https://docs.rocketpy.org/en/latest/reference/classes/Environment.html>.
- [PR1] Pocket Rocket Flight Lab, README,
  <https://github.com/dustintlee-blahblah/PocketRocketFlightLab/blob/main/README.md>. [PR2] VALIDATION.md at
  `4f0c3803`. [PR3] AERODYNAMICS.md. [PR4] CHANGELOG.md, builds 288 to 354. [PR5] its releases page. [PR2] to [PR5] are
  in <https://github.com/dustintlee-blahblah/PocketRocketFlightLab>.
- [AS1] Astraea, README, <https://github.com/akhan157/astraea/blob/main/README.md>. [AS2] docs/accuracy.md at
  `078a65d8`. [AS3] CHANGELOG.md: 0.9.0, headed unreleased; 0.13.0; 1.0.0. [AS4] docs/flight-validation/README.md,
  2026-09-28, corrected to 2026-10-21. [AS5] docs/flight-validation/mini-dx3-protocol.md. [AS6] its releases page.
  [AS2] to [AS6] are in <https://github.com/akhan157/astraea>.
