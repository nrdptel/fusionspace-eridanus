# The app's survey: the tools it meets, where it aims to win, and where it won't yet

Survey taken 2026-12-21.

This note is the app's survey, as [ADR-209 §11, the measured standard,][adr-209] asks before a product line's first
milestone ([M9.0][m9-0]). It covers the programs a high-power flyer designs, flies and replays a rocket in: on the
desktop, in a browser and on a phone. [The analyzer's survey](analyzer-survey.md) covers the tools that read a log.
"Better" stands only beside a committed comparison (ADR-209 §2), so the axes below are aims. **Inference** marks
reasoning.

**In short.**

- **A 3D replay of a real flight beside its simulation exists already**, in two tools: RockSim-Pro, at $30 a month
  [RP2], and ZenRockets, a web service whose free plan compares two flights [Z2]. No page read here shows one
  that works offline, lines up the two clocks by itself, or takes every high-power flight free: ZenRockets' free
  simulations stop at one stage and 3 kg.
- **Landing spreads and apogee ranges are no longer rare.** OpenRocket's 26.11 beta has both [OR2][OR9]. Astraea and
  bowshock also publish how often their ranges held real flights [A7][B6].
- **Reading and writing `.ork`, the web and offline use are crowded.** None wins anything by existing.
- **The app's three axes:** the replay against the log, free, offline and honest about which part was measured; the log
  explained by its simulation in the same window; and an error beside every number.
- **Where it won't win yet:** the design editor, phones, terrain and cameras, apogee accuracy (OpenRocket 24.12 is
  still ahead), and being out at all.

## How it was taken

Public pages only: product pages, manuals, change logs, release notes, issue trackers and store listings, all read on
2026-12-21. Nothing was installed, run or signed up for, and no forum or Reddit post was used. Of tools under the GPL or
AGPL only documents were opened. An independent check on the same day read the sources again, and its corrections are
in. Some long pages were read in part. So "not found" means not found in the pages named in
[Sources](#sources), never "no". StratoForge, a closed web simulator, is left out of the tables, since its license bars
automated reading; its own accuracy page says "No flight comparisons are published yet" [S2].

## The tools, and what each does best

"Best" is **Inference** from documented features. Prices and versions are the makers' on 2026-12-21.

| Tool | Version; price; license | Runs on | What it does best, by its documents |
|---|---|---|---|
| OpenRocket | 24.12, beta 26.11; free; GPL | Java on Windows, Mac, Linux [OR1] | the hobby's common file, and the deepest free editor |
| RockSim 12 | 12.0.0; $55 [RS2]; closed | Windows, Mac [RS3] | a long-lived editor; now opens `.ork` [RS1] |
| RockSim-Pro | 5; $30 a month [RP2]; closed | Windows, Mac | a log replayed over a world map beside its simulation (documented for 4.2.3) [RP1] |
| RASAero II | 1.0.2.0; free | Windows [RA1] | supersonic drag; Tripoli's Class 3 review asks for a RASAero file [TR1] |
| SpaceCAD | 7; $49 [SC2]; closed | Windows [SC1] | printed templates and a one-click flight |
| Astraea | 2.3.0; free; Apache-2.0 | web, Mac, Windows, Linux [A1] | the closest rival: design, 3D playback, logs, ranges |
| ZenRockets | 0.4.0; free or $3.99 a month [Z2]; closed | web | real and simulated flights in one 3D scene: two free, five paid [Z2] |
| bowshock | 0.1.2; free; AGPL-3.0 | Mac, Windows, Linux [B1] | terrain replay [B3], and ranges with their coverage stated |
| Pocket Rocket Flight Lab | build 354; free; GPL-3.0 | web, Android [P1] | the whole job on a phone, offline |
| AstraRocket | no releases; free; GPL-3.0 | web, installable [T1] | OpenRocket's own core in a browser, with 3D playback |
| MMRocket Sim | 0.254; free; GPL-3.0 | web [M1] | a small download: 1.6 MB at version 0.141 [M2] |
| Trajectory | 0.1.4; free; GPL-3.0 | web [J1] | an instant answer, and landing ellipses |
| Fili Rocketry | 1.2.1; $5.99 a month [F1]; closed | Mac, iPhone, iPad | a log book across 12 or more altimeter types |

## How each does the five jobs

**Open a design and see its apogee.** OpenRocket: open the file, the Flight Simulations tab, select, Run; 7 clicks in
all by [the project's count](../simulator-compared.md) [OR5][OR8]. RockSim: open a `.rkt` or, new in 12, a `.ork`; load
a motor; Launch [RS1][RS4]. RASAero II takes mass and CG typed in, not built up from parts [RA2]. ZenRockets imports a
`.ork` and asks for a motor match [Z5]. Astraea and Trajectory show a result from a starter design [A5][J1].

**Change a part.** OpenRocket, RockSim and RASAero II work the same way: a list or tree of parts, a double click, a
form of numbers [OR6][RS5][RA2]. Dragging parts on the drawing was not found in OpenRocket's or RASAero's guides.
SpaceCAD and bowshock do let you drag [SC1][B2].

**Set the day's conditions.** OpenRocket's guide sets wind, site and air in its preferences, for new simulations only
[OR10]; its users ask for saved, named sites [I2]. RockSim-Pro 5 picks a site on a map and loads a 16-day forecast,
by its video chapters [RS6].

**See how far off it could be.** OpenRocket's stable 24.12 has no Monte Carlo in its release notes [OR1]. The 26.11
beta gives the fifth and 95th percentile of apogee and landing radii, with no terrain overlay and no conversion to
latitude and longitude [OR9]. RockSim-Pro varies 18 inputs and plots where each flight lands [RP2]. Astraea's 90%
apogee range held 85.4% of flights weighted by airframe, or 70.5% counted by flight; its 90% landing contour held 4 of
8 GPS landings [A7]. bowshock's 90% range held 92% of its flights, 87% of those held out [B6]. HPR Sim's own held 50
of 60 logged apogees, 83.33%, and 18 of the 23 held out, 78.26%; its 50% range held 18 of the 60, 30.00% ([the ranges'
report](../../validation/reports/apogee-ranges.md)). These come from different flights, so they can't be ranked, but
none reaches its 90% on held-out flights.

**Compare it with the real flight.** OpenRocket: not in its releases, asked for since 2023 [I4]. RockSim-Pro
replays a Featherweight CSV in 3D beside the predicted path [RP1]. ZenRockets plays logs and simulations together; the
flyer lines up their clocks by hand, and a log with no horizontal data gets a modeled drift [Z6][Z7]. Astraea, Pocket
Rocket and Trajectory compare in charts or on a map [A1][P1][J1], and Fili shows predicted beside measured [F2].

## The two tables

"nf" is not found; "no" is stated or follows from the platforms listed; "part" is explained under the table. SpaceCAD is
left out: its pages show none of these but a 3D view [SC1].
"Desktop" is a desktop program whose pages don't say whether it needs a network.

| Tool | Mac | Web | Phone | Offline | 3D playback | Log against a simulation | Free |
|---|---|---|---|---|---|---|---|
| OpenRocket 26.11 beta | yes, Java | nf | nf | desktop | no | no | yes |
| RockSim 12 | yes | nf | no | desktop | nf | nf | no |
| RockSim-Pro 5 | yes | nf | no | part, maps need a network | yes | 3D | no |
| RASAero II | no | nf | no | desktop | nf | nf | yes |
| Astraea | yes | yes | part | yes | yes | charts, map | yes |
| ZenRockets | nf | yes | nf | nf | yes | 3D | part |
| bowshock | yes | nf | nf | yes | yes | nf | yes |
| Pocket Rocket | nf | yes | yes | yes | yes | charts | yes |
| AstraRocket | nf | yes | yes | yes | yes | no | yes |
| MMRocket Sim | nf | yes | yes | part | nf | nf | yes |
| Trajectory | nf | yes | nf | part | yes | charts | yes |
| Fili Rocketry | yes | nf | yes | nf | nf | yes, view not stated | no |

Part: ZenRockets' free plan limits the rocket and the flights compared. Astraea opens a summary on a phone and asks
for a larger screen to edit [A5]. MMRocket works offline but for an icon added to an iPad's home screen [M2].
Trajectory's maps and weather need a network [J1].

| Tool | Landing spread | Apogee range | Its range checked on real flights | Reads `.ork` | Writes `.ork` |
|---|---|---|---|---|---|
| OpenRocket 26.11 beta | yes | yes | nf | native | native |
| RockSim 12, Pro 5 | Pro | nf | nf | yes | nf |
| RASAero II | nf | nf | nf | nf | nf |
| Astraea | yes | yes | yes | yes | yes |
| ZenRockets | yes | nf | nf | yes | nf |
| bowshock | yes | yes | yes | yes | yes |
| Pocket Rocket | yes | yes | nf | yes | yes, "keeping everything the app doesn't edit" [P1] |
| AstraRocket | yes | nf | nf | yes | yes |
| MMRocket Sim | nf | nf | nf | yes | yes |
| Trajectory | yes | nf | nf | yes | yes, 122 flown in OpenRocket 24.12 [J2] |
| Fili Rocketry | nf | nf | nf | yes | yes, a fitted drag [F2] |

## What users ask for or find hard

From OpenRocket's public tracker, 288 open issues on the day; reactions are few, so the order is weak. They ask for a
drag calculator from flight data [I1], saved launch sites [I2], a 3D flight view and compared designs [I3], and
altimeter logs beside a simulation [I4]. They report windows that don't fit small screens [I5] and plot settings
that change every simulation at once [I7]. RASAero's manual warns that an imported RockSim file loses its motors and
CG, and that a motor file isn't saved with the rocket [RA2, pp. 59, 96].

## The app's axes

Aims, each with the number that will show it. [ADR-456][adr-456] sets them.

1. **The replay against the log: free, offline and honest.** Both paths play in one scene, for a high-power flight,
   with no account and no network. The app lines up the clocks itself and says by how much. A part of the logged path
   that was modeled, not measured, is drawn as such. Measured by: how many of the importer's 55 log families it
   replays, and the error of the automatic line-up on flights with a known offset.
2. **The log explained, in the same window.** Phases compared, then drag, impulse, wind and mass fitted, with
   intervals. No tool in [the analyzer's survey](analyzer-survey.md) fits wind or mass. Measured by: that survey's
   rows, and steps from a log to an explanation.
3. **An error beside every number.** Each predicted number shows its range and how many real flights such a range
   held. Two rivals publish coverage, so this is an axis to win on results, not on being alone. Today the 50% range
   holds far too few real flights. Measured by: coverage against its stated level.

**Required, not winning:** `.ork` files that come back with nothing lost (ADR-209 §12), the Mac, and no network. Ten
of the tools here read `.ork`, OpenRocket included, and eight write it. OpenRocket's 26.11 beta writes a newer schema,
1.11 [OR13], so the round trip needs a test set from it.

## Where it won't win yet

- **The editor.** OpenRocket's is the deepest free one, with a parts library. The first app starts a simple design and
  edits what a `.ork` holds; it won't match OpenRocket's range of parts.
- **The web and phones.** Six of the tools in the tables run in a browser today. [M9.3][m9-3] and [M9.4][m9-4] come
  after release 1.0.
- **Terrain and cameras.** RockSim-Pro, bowshock, Astraea, AstraRocket and Pocket Rocket have terrain;
  [M9.2b][m9-2] is after 1.0.
- **Accuracy.** HPR Sim's mean apogee error on 60 logged flights is 12.10% against OpenRocket 24.12's 11.26%
  ([the scoreboard](../../validation/reports/scoreboard.md)). The app shows that gap; it can't hide it.

## Sources

`o/` is <https://openrocket.readthedocs.io/en/latest/>, `gh/` <https://github.com/>, `a/`
<https://www.apogeerockets.com/>. OR1, OR2 `gh/openrocket/openrocket/releases`, tags release-24.12 and
release-26.11.beta.01. OR5 `o/setup/getting_started.html`. OR6 `o/user_guide/basic_rocket_design.html`. OR8
`o/user_guide/basic_flight_simulation.html`. OR9 `o/dev_guide/landing_dispersion_analysis.html`. OR10
`o/setup/preferences.html`. OR13 `o/dev_guide/file_specification.html`. I1 to I5 and I7:
`gh/openrocket/openrocket/issues/` 2080, 2177, 3502, 2356, 2789, 3127. RS1 `a/RockSim/Version_History`. RS2
`a/Rocket-Software/RockSim/RockSim-v12-Single-User`. RS3 `a/Rocksim/System_Requirements`. RS4
`a/downloads/PDFs/Insights-RockSim.pdf`. RS5 `a/downloads/PDFs/Rocksim.pdf` (RockSim 8). RS6
`a/RS-Live-Training?pg=education` (video chapter titles; no video was watched). RP1
`a/education/downloads/Newsletter648.pdf`, pp. 9–12. RP2 `a/Rocket_Software/RockSim_Pro`. RA1
<https://www.rasaero.com/dl_software_ii.htm>. RA2 its *Users Manual*, 1.0.2.0. TR1
<https://www.tripoli.org/content.aspx?page_id=22&club_id=795696&module_id=468951>. SC1, SC2
<https://www.spacecad.com/> and its `/pricing`. A1, A5, A7 `gh/akhan157/astraea`: README and `CHANGELOG.md`,
`docs/workstation-guide.md`, `docs/accuracy.md`. Z2, Z5, Z6, Z7 <https://zenrockets.com/>: `pricing`, `docs/import`,
`docs/comparing-flights`, `docs/flight-data-import`. B1, B2, B3, B6 `gh/Sandvoxel/bowshock`: README,
`guide/src/building.md`, `guide/src/simulating.md`, `docs/accuracy.md`. P1
`gh/dustintlee-blahblah/PocketRocketFlightLab`. T1 `gh/AstraRocket/simulator`. M1, M2 `gh/mtnmanak/mmrocket-sim`:
README, `packages/app/user-guide.md`. J1, J2 `gh/alexdmanoj/trajectory`: README, `docs/VALIDATION.md`. F1
<https://apps.apple.com/us/app/id6779057745>. F2 <https://flyitlogit.netlify.app/>. S2
<https://strato-forge-nv.com/simulator-accuracy/>.

[adr-209]: ../decisions/0209-the-2026-10-08-best-on-the-market-measured.md
[adr-456]: ../decisions/0456-the-app-is-a-web-ui-on-the-engine-in-a-tauri-shell.md
[m9-0]: ../decisions-and-roadmap.md#m9-0
[m9-2]: ../decisions-and-roadmap.md#m9-2
[m9-3]: ../decisions-and-roadmap.md#m9-3
[m9-4]: ../decisions-and-roadmap.md#m9-4
