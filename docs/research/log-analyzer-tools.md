# What each flight-log tool does today, by its own documentation

Re-checked 2026-12-11: 32 claims corrected.

This note asks what a flyer's other tools do with a flight log: the altimeter makers' programs and apps, the log
services, and the simulators that read or score against a log. It serves the analyzer's survey ([M10.2b4][m10-2b4]) and
its guide's comparison table ([M10.2b5][m10-2b5]), and leaves the choice of where `hpr analyze`, `hpr fit` and
`hpr compare` should win to them. Every statement comes from a tool's own documents, read 2026-12-08; no program was
run. [The table](log-analyzer-tools-table.md) holds the cells, each cited, and what each tool does best; keys such as
[MW4] point into its sources. It builds on [the height-formulas note](altimeter-height-formulas.md) and leaves file
formats to [the format note](debrief-log-formats.md). **Inference** marks this note's reasoning.

**In short.**

- **A maker's program reads its own files and stops at a summary.** Of 15 makers' programs and log services, 13 read
  only their maker's logs, and none prints a range beside an apogee, a top speed or a descent rate.
- **Reading other makers' logs is no longer rare.** FlightLab (nine named families of file, announced 2026-11-19),
  Altimeter Cloud ("any altimeter") and Pocket Rocket Flight Lab (25 altimeters of seven makers) document it; RockSim
  Pro reads three Featherweight files. The first two are web services that need a network and a sign-in.
- **Four tools set a log beside a simulation, and only drag is fitted.** RockSim Pro, RocketPy, Pocket Rocket Flight Lab
  and Astraea compare; five derive a drag figure from a log. None fits mass or wind or gives a fit a range.
- **Two tools correct a logged height for the day's air**, each from a few numbers: mDACS 1.61 from two temperatures
  and the launch humidity, Altimeter Cloud from one temperature and one sea-level pressure, typed or a weather
  model's. None uses a temperature profile; three manuals say their height is uncorrected.
- **One service names many faults; the rest name few.** Altimeter Cloud's flight page runs 15 named checks over the log,
  a slow-opening parachute among them. Elsewhere it is a charge before apogee, a sensor at its limit or why a channel
  did not fire. No tool marks a Mach dip or names weathercocking or the wind.
- **The newer simulators' own scores moved in four weeks.** Pocket Rocket Flight Lab's mean absolute apogee error went
  from 9.9% on 23 flights to 6.4% on 30, partly because it now scores a barometric apogee as the altimeter would read it
  (8.6% as true heights). Astraea records two December blind sets as failed, then three more it does not.

## How it was read

Three passes read 22 programs' documents: manuals as `pdftotext -layout` text, pages as plain text. Each tool's text was
searched for [the terms the table lists](log-analyzer-tools-table.md#search-terms), without regard to case, and every
hit was read in context. Two more passes that day re-read each cell against its source. On 2026-12-11 every source was
fetched again: Apogee's pages and Astraea had moved, FlightLab ran three builds past its changelog, and the other 18
tools' documents read the same.

- **"Not documented" is a statement about the documents**; a program may do more. Four are known from thin documents:
  mDACS 2.0.1 from a news post [MW1][MW2]; Fluctus Control Center from the manual of a program Silicdyne says SDSHub
  replaces [SD4]; FlightLab, whose app needs a sign-in; and Altimeter Cloud, whose list of makes does too [AC2].
- **Pocket Rocket Flight Lab is GPL-3.0-or-later**, so only its documentation files were read [PR1].

## What the makers' programs report

**The summary is the product**; the table's second column lists each. AltosUI's tab, known from a 2013 screenshot, has
15 rows with the climb split into boost, fast and coast [AM1]; Featherweight's app adds each channel's deployment
acceleration, tilt figures and the time the gyros overloaded [FW1][FW3].

**No range, but hints of one.** mDACS Web prints the barometer's and the accelerometer's apogee and top speed
side by side, and its manual says the two usually differ by 5% to 10% [MW5]. An Eggtimer Quasar marks two figures
"(Est.)" [EG3]. Altimeter Cloud prints a ± on the rail angle, and none on apogee, speed or a fit [AC1].

**Two services read across makers.** FlightLab's announcement names nine families (PerfectFlite, Altus Metrum,
MicroPeak, Eggtimer, Featherweight, Missile Works, FlightSketch, Altimeter Cloud's Nano, ZetaPost); its changelog first
names an import on 2026-06-01, 1.2.433 added a time and altitude CSV, and a comparison holds 200 flights [JL4][JL6].
Altimeter Cloud takes CSV, TXT, DAT, PF2, XLSX, ZTA and HTML files and says it recomputes another make's flight from its
pressure and acceleration [AC2]; its public list shows flights from four other makers' altimeters [AC8]. FlightLab needs
a connection [JL5]; an Altimeter Cloud upload is a public page [AC2].

## A log beside a simulation

- **RocketPy** has the only whole-trace error statistics. `FlightComparator` puts the simulation and the data on one
  time grid and prints the mean absolute error, the RMS error, the largest deviation and the relative error, then four
  events: apogee height and time, top speed and impact speed [RP1]. Its reader takes a CSV with a time column, mapped
  by hand when the headings differ [RP3][RP4].
- **RockSim Pro** replays a Featherweight Blue Raven, Blue Jay Plus or GPS Tracker CSV in 3D beside the simulated path
  (4.2.3f2, 2025-02-26) and documents no statistic [RS2][RS8]. RockSim 12's notes list no log import [RS2][RS3].
- **Pocket Rocket Flight Lab** flies the design with that flight's motor, delay, weight and weather, sets the logged
  curve against it, and compares burnout, charge and apogee [PR1][PR4].
- **Astraea** aligns a log with its prediction and counts matches and mismatches against a tolerance band over the whole
  trace. The reader looks for a time and an altitude heading, naming no maker's format [AS4]; GPX by 0.13.0 [AS3].
- **By hand elsewhere.** OpenRocket plans altimeter import, a request open since 2023-09-27 [OR1][OR4]. Its guide has
  the flyer override mass, then change the finish or a drag override until the simulation matches [OR2]. RASAero II's
  manual suggests typing altimeter readings into the design's comments [RA1]. FlightLab's rockets page claims
  comparison with OpenRocket or RockSim predictions and documents no import of their files [JL7].

## Fits: drag, and nothing else

- **Altimeter Cloud** fits a "ballistic coefficient" to the coast: a straight line through the origin of deceleration
  against density times speed squared, by Mach band when transonic. Adding the drag back through the burn gives thrust
  and total impulse [AC1][AC5]. Impulse needs the loaded and propellant masses, Cd the loaded mass and diameter; it
  sets the impulse beside the motor's rating and says if it is inside the certification tolerance [AC5].
- **Pocket Rocket Flight Lab** calibrates drag from the apogee, or from the coast when the log has an accelerometer. It
  uses the coast only if the boost agrees with the entered weight and motor within 12% and the accelerometer's climb
  agrees with the barometer's within 8%, and says why not otherwise [PR4]. After a calibration it narrows the predicted
  apogee's range to 3%, "by judgment" [PR2].
- **Astraea** fits a drag scale to the coast. The flyer applies it; results carry a "calibrated" label, and the fit
  goes inactive when the design, motor or conditions change [AS3].
- **RockSim Pro**'s calculator (4.3.0f1, 2025-10-21) builds a table of Cd from altimeter data, and a button applies it;
  the same release lists a thrust-curve plot, its source unstated [RS2][RS7]. Apogee's by-hand recipe assumes a
  vertical flight and one air density, and its article says weathercocking makes a back-tracked Cd too high [RS6].
- **Fluctus Control Center** has two calculators. One takes masses, a Cd and an area and gives total impulse; the other
  gives a Cd from the deceleration at burnout. The manual says the first reads impulse about 15% to 20% low [SD1].
- **Left to the flyer.** Entacore's manuals point to a spreadsheet for impulse and Cd [EN3][EN4]. Altus Metrum lists a
  thrust curve from the accelerometer under future plans [AM3]. RASAero II's manual takes a parachute Cd worked from a
  descent rate, and a case study tunes the launch angle until the downrange distance matches the flight's [RA1].

## The day's air

- **mDACS 1.61** has a setting that swaps the standard model for the geopotential method of weather balloons, given the
  launch and apogee temperatures and the launch humidity: the temperature is interpolated between the two and the
  humidity held constant [MW3][MW4]. The manuals give no size, and the 2.0.1 post does not say it carried over [MW2].
- **Altimeter Cloud** shows an "Apogee, adjusted for conditions" from one temperature and one sea-level pressure, "as a
  comparison only", with the recorded flight unchanged; the pressure may be a weather model's own [AC1]. Its help page
  sizes the effect: about 1% of height for every 3 °C from 15 °C, and about 0.2% for every 10 hPa [AC3].
- **Pocket Rocket Flight Lab** works on the other side: it states what a barometer would read at the predicted apogee
  when the day's air puts that 2% or more from the true height [PR3][PR4]. Not stated for an imported log.
- **RocketPy** documents the parts: a pressure-to-height function of the loaded atmosphere, a sounding or a forecast
  among them, and an importer that reads a logged pressure. No page joins the two [RP2][RP6].
- **Three manuals say the height is uncorrected.** The MicroPeak's is a fixed standard model, and its manual tells the
  flyer to apply a better one to the saved pressure [AM2]. The Blue Jay guide says "no temperature correction" [FW3].
  The Raven manual says warm air makes it read low "by 10% or more" and that a correction "may" come [FW4].
  PerfectFlite's and Entacore's name a standard atmosphere and no temperature correction, Entacore's set each day to
  the pad's known or GPS height [PF3][EN3]. AltosUI's and Eggtimer's name no model [AM1][EG1].

## Faults a tool names

- **Altimeter Cloud**'s flight page runs 15 checks over the whole log: a pressure dip at ignition, a stutter in the
  thrust, a second push, a fast roll, a wobble, the ejection charge felt by the pressure sensor, a slow-opening
  parachute, air rising or sinking in the descent, saturated sensors and gaps in the log among them. It prints the delay
  the flight wanted beside the one flown, and marks a "Possible ejection" with its shock [AC1]. The Nano's page adds
  notices of a power loss, a shifted altimeter and brownouts [AC4]; its filter declines on a sustained tumble [AC6].
- **Pocket Rocket Flight Lab** warns of a charge fired before apogee and of an accelerometer at its limit [PR1].
- **Eggtimer** shows the last flight phase reached, and a Proton says for each channel whether it fired or why not
  [EG1][EG2]. A Quantum or Quasar reports the height at which a failsafe fired the main [EG1][EG3]. **FlightLab** shows
  an ejection before apogee as a negative time [JL6].
- **Two detectors are claimed and not described**: mDACS 2.0.1's "Flight anomaly analyzer" [MW2] and Fluctus Control
  Center's "hot spots" [SD1]. The RRC4's log counts rejected barometer glitches, names which detectors called apogee,
  and says when no main event fired, as log lines [MW5].

## How the simulators score themselves

- **Pocket Rocket Flight Lab**: 30 measured apogees, 29 from RASAero II's example files. As the altimeter would read
  them, its mean absolute error is 6.4% and signed error +3.2%, beside RASAero II's 5.6% and −2.1% on the same flights;
  as true heights, 8.6% (+7.4%) and 6.0% (+1.9%) [PR2]. Build 354's own page, of 2026-12-06, scores 24 flights at 5.6%
  (+2.0%). On 2026-11-11 it gave 23 at 9.9% and +9.2%, as true heights (revision `82caa1bd`).
- **Astraea**: 5.6% mean error on the 20 rockets its model was chosen on, with site temperature and nozzle exit set
  (5.9% blank). Two December blind sets are recorded as failing: 1 of 6 vehicles within ±10%, then 5 of 8. Three more by
  2026-12-11 cover 13 rockets: 9 called clean, from −6.5% to +7.6%, and 4 set apart, two at +27.7% and −17.3% [AS2].
- **RocketPy** plots 16 simulated and measured apogee pairs with no summary [RP4]. **Inference:** their mean absolute
  difference is 4.6% and their signed mean −0.8%; the page does not say which were tuned after flight.
- **RASAero II**'s site states a 3.47% average apogee error [RA3]. **Inference:** from its 36 rows that is the mean
  with signs kept; the mean absolute error is 6.2%.
- **Ranges exist on predictions only**: Monte Carlo runs in RocketPy and OpenRocket's 26.11 beta, a landing spread in
  RockSim Pro, an apogee ± by speed band in Pocket Rocket Flight Lab, and a 90% interval from 61 flights in Astraea
  [RP2][OR3][RS4][PR2][AS2].

## What no tool documents

Each line holds across the 22 tools' documents as searched on 2026-12-08 and re-read on 2026-12-11.

1. **A range on a reading from a log**: an apogee, a top speed, a descent rate or an event time with an interval.
2. **A fit of mass or of wind to a log**, and **a range on any fitted value**, drag included.
3. **A logged height corrected from a temperature profile or a sounding**, or a corrected height with its own error.
   RocketPy has the parts and no recipe [RP6]; RASAero II's site marks two flights' heights as adjusted from a
   balloon's pressure data, without saying how [RA3].
4. **A Mach dip marked in a log**, or a failed main read from the trace. Firmware locks the dip out [PF3]; none marks
   it. Eggtimer says why a channel did not fire; Altimeter Cloud checks for a slow-opening parachute [EG2][AC1].
5. **Weathercocking or the wind named from a log.** RockSim Pro's replay shows an arc [RS8]; Featherweight, Entacore,
   Fluctus and Altimeter Cloud report tilt, and the last checks for rising or sinking air [FW1][EN3][SD3][AC1].
6. **How a tool lines a log up with its own simulation**: no in-app comparison states its launch detection, time shift
   or height datum. RocketPy's grid starts at the simulation's zero [RP3]. Astraea's validation protocols state a
   liftoff rule and a pad-pressure datum for its own scoring [AS5].
7. **A landing-point or ground-track error** against a GPS log, as a distance.
8. **Several makers' formats read by a library or a command**: two web services and an app do it (**Inference**).

## What this suggests

1. **Take the comparison table's rows from the table note, and date each cell.** FlightLab's changelog shows 13 release
   dates in 27 weeks; Pocket Rocket Flight Lab published six releases from 2026-11-28 to 12-06 and Astraea five from
   12-10 to 12-12; Apogee's pages moved to RockSim 12 [JL6][PR5][AS6][RS2]. Re-read all four on the guide's day.
2. **Word each claim as narrowly as the list above allows.** Reading many makers' logs, a coast drag fit, an adjusted
   apogee, a log beside a simulation, a measured impulse against the motor's rating and a named early ejection are each
   documented by another tool.
3. **Re-read [Compared with other simulators](../simulator-compared.md) at the release.** It read RocketPy 1.13.0
   (1.14.0 came 2026-12-02 [RP5]), and its OpenRocket "no" on Monte Carlo holds for the stable 24.12 only [OR3].
4. **Three formats on other tools' lists are named nowhere in this repository**: FlightSketch's CSV, ZetaPost's file
   and Altimeter Cloud's `.aclz` [JL4][AC2]. Each public FlightSketch flight page offers its CSV [FS3], as users'
   uploads with no stated license: a sample source to cite, not to commit.
5. **Add the MicroPeak to the height-formulas note** when it is next checked: its manual names a fixed standard model
   [AM2], where that note reads Altus Metrum's four flight computers as silent.

## Open questions

- What do mDACS 2.0.1's analyzer and Fluctus's "hot spots" name? Neither has a document that says.
- Does Pocket Rocket Flight Lab convert an imported barometric log as it does its prediction, and which 25 altimeters
  does it read? Its documentation files give neither.
- Which makes does Altimeter Cloud read beyond its public list's four, and what does FlightLab's app do with simulator
  files? Both need a sign-in. Does "RS-PRO 5", named with no notes [RS5], keep the replay and the Cd calculator?
- RockSim's in-program help was not read; its "not documented" cells rest on Apogee's web pages.

## Sources

81 keyed sources, each with its version or date and terms: [the table note](log-analyzer-tools-table.md#sources).

[m10-2b4]: ../decisions-and-roadmap.md#m10-2b4
[m10-2b5]: ../decisions-and-roadmap.md#m10-2b5
