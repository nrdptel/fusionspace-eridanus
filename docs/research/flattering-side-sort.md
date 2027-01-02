# The flattering-side sort for release 0.2

Which open core-envelope issues make a number HPR Sim prints look safer than it is, and which of those print a warning
naming them? Release 0.2's checklist ([ADR-162](../decisions/0162-the-suite-and-its-releases.md) §2) lists every such
issue in the release's pull request and in the changelog's known gaps, and asks that a flight reaching its regime
print a warning naming it. This note is the sort that list comes from: [M10.2b2](../decisions-and-roadmap.md#m10-2b2),
as [ADR-412, the release in eight](../decisions/0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md)
decision 1 sets it out. Each issue sits in [`flattering-side-sort.toml`](flattering-side-sort.toml) with its sort, the
number it bears on, which way it errs, its evidence in a sentence, and whether something warns. The sorts are as of
the record's day, 2026-12-08; the warnings are as of the latest of M10.2b3's increments (ADR-414), which mark each
issue they warn of.

How far to trust it: each sort rests on what the issue and its comments show, not on a new measurement. A validation
audit sorted 30 of them again from the issues alone and agreed on 29 about whether a warning is needed (§5); a physics
review and a validation audit of the record moved 11 more (§2). A sort moves when an issue's evidence does;
[M10.2b8](../decisions-and-roadmap.md#m10-2b8) sorts the 149 opened since in [its own note](flattering-side-sort-since.md). Across both notes, 140 issues now need a warning; release 0.2.0 listed 153.

**In short.**
- **268 issues:** the 316 open with `env-core` on 2026-12-08 (ADR-412 decision 4) and #1800, opened that day with the
  label, less the 49 a fix has closed since: #1726, #1786, #871, #1180, #1767, #1327, #1743, #1220, #1223, #1249, #1354, #1150, #1155, #1255, #1769, #755, #1274, #994, #1314, #1412, #879, #916, #1067, #1353, #1552, #1479, #1240, #1251, #1201, #1253, #1474, #1727, #1236, #1272, #1239, #1494, #773, #1103, #1091, #761, #876, #1299, #1301, #222, #616, #706, #864, #913 and #633 (§3). None was closed or unlabeled by the
  record's day, and none is `P-critical`.
- **104 need a warning:** 32 flattering, 28 mixed and 44 of unknown sign. The other 164 are 10 on the safe side and 154 that are no accuracy error.
- **104 of the 104 are warned by name, 0 are not.** Those 0 are what is left of [M10.2b3](../decisions-and-roadmap.md#m10-2b3)'s
  work: a warning, a merged fix, or evidence that the sign is safe. The sort found 22, 21 of them with their error still there (#222 is fixed); M10.2b9 to M10.2b16, M10.2b18, M10.2b19
  to M10.2b25, M10.2b27, M10.2b31, M10.2b32 and M10.2b34 warned of 97 more (§2), 83 of them with their error still there. Fixes have closed #1726, #1786, #1767, #1494, #773, #1103, #1091, #761, #876, #1299, #1301, #616, #706, #864, #913 and #633 (fourteen of those), #222, #871, #1180, #1220, #1223, #1249, #1354, #1150, #1155, #1255, #1769, #755, #1274, #994, #1314, #1412, #879, #916, #1067, #1353, #1552, #1479, #1240, #1251, #1201, #1253, #1474, #1727, #1236, #1272 and #1239 (§3).
- **The warnings that name a closed issue still hold** (#1198, #1290, #1788, #1790, #585, #1264, #1812, #1826, #1827, #1828, #2127, #2169, #741 and #730, §4).
- **The blind audit:** 1 disagreement of 30 on whether a warning is needed, under ADR-412's limit of 3 (§5).

## 1. The population

ADR-412 decision 4 lists the 316 issues open with the `env-core` label on 2026-12-08, from
`gh issue list --state open --label env-core --limit 500`. To them the rule adds every issue opened, reopened or labeled
`P-critical` or `env-core` from that day to the record's. On the record's day the same query gives 317: the 316 and
#1800 (a follow-up of M10.2b1, opened with `env-core`). No issue of the 316 had closed or lost its label by then; fixes
have since closed the ones §3 names as closed, and the record lists each as closed with no row. No issue is open with `P-critical`; the last one, #1776 (a failed nightly run), was opened and closed before the population's day.

## 2. The five sorts and the flattering side

The sorts are [ADR-188](../decisions/0188-release-notes-and-the-flattering-side-survey.md)'s, read by its §2: an
issue is flattering when its own evidence puts the error on
[ADR-144](../decisions/0144-the-2026-10-03-planning-review-leaner-bookkeeping.md) §6's side for some flight. Each
number's flattering side, as this sort read it:

| number | flattering when it reads |
|---|---|
| stability margin, center of pressure | high: the center of pressure too far aft, or the center of gravity too far forward |
| flutter speed or margin | high |
| top speed, top Mach number, dynamic pressure, loads | low |
| apogee (against a waiver's ceiling) | low; drag that reads high flatters apogee, top speed and drift |
| drift, landing distance | short |
| descent rate, an opening load | low |
| a deployment's speed under a fixed delay | low; drag that reads low lowers it where the charge fires soon after apogee, drag that reads high where it fires before |
| speed off the rail | high |
| an ejection charge | too small |
| an interval, range, ellipse or spread | too narrow, or holding less than it claims |
| a fit, residual, comparison or log reading | closer to the flight than it is, or a safety number above on its flattering side |

- **flattering:** the issue's evidence puts the error on that side and nowhere on the other. A drag error leans
  both ways on a delayed charge's speed, so drag that reads high is sorted by its apogee, top speed and drift
  (flattering), and drag that reads low is mixed, never safe.
- **mixed:** on the flattering side in some regime or for some flight, on the safe side in another.
- **unknown sign:** an error in a number HPR Sim prints whose sign the evidence doesn't give. Where safe and unknown
  were both arguable, unknown was taken (the cautious reading, ADR-188 §2).
- **safe side:** the evidence shows the error on the conservative side only.
- **not an accuracy error:** no printed number is wrong. A crash, a refusal with a clear message, wording,
  infrastructure, a test gap, report bookkeeping, or a feature not yet built (an airbrake's margin, a `.CDX1`
  importer, a charge size), since nothing prints from it yet. A missing feature that makes a printed number wrong
  ("can't take the day's temperature, so a hot day's apogee reads low") is an accuracy error.

**Warned** means HPR Sim prints a warning naming the issue on a flight, log, fit or comparison that meets its
condition. Nine places print a warning naming an issue of this population: `crates/hpr-sim/src/issues.rs` (on `hpr
sim`, `hpr compare`, `hpr fit` and Python), a design check naming #367, the fit's interval caveat naming #1108, and
`hpr analyze`'s day's-air warnings from `crates/hpr-flightdata/src/readings/known_air.rs` (#1782, #1788, #1790 and,
until ADR-416 fixed it, #1786; the cold-day warning now names #1888, which is not of this population). M10.2b10 added
three: the smoother's, from `crates/hpr-flightdata/src/smoother/issues.rs` (#981, #1041, #1073, #1752 and #1760, on
`hpr analyze`, `hpr compare` and Python); the fit's own, from `crates/hpr/src/fit.rs` (#1221, #1597, #1651, #1654 and
#1752, on `hpr fit` and Python); and the comparison's, from `crates/hpr-forensics/src/residuals.rs` (#1262, on `hpr
compare`). M10.2b11 added the eighth: the readings' own, from `crates/hpr-flightdata/src/readings/issues.rs` (#701,
#761, #773, #774, #779, #805, #872, #1056, #1062, #1103, #1281 and #1301, on `hpr analyze` and Python, and on `hpr
compare` and `hpr fit` for the readings each prints; #773 and #1103 until ADR-473 fixed them, and #761 and #1301 until ADR-483 closed them), and M10.2b12 #787, #789 and #1070 on the accelerometer's.
M10.2b19 added #717, #725, #875, #876, #958, #1052 and #1299 across the readings', the smoother's and the fit's (#876 and #1299 until ADR-483). M10.2b13 added ten drag issues to `issues.rs`, and M10.2b14 ten more and the top Mach number's (#1019). M10.2b15 added fin sets in line (#730), M10.2b21 tube fins' drag (#228) and normal force (#679), and M10.2b22 the fins' carryover (#1020), a flare (#680) and a boattail or blunt tip (#681) faster than sound, and a normal-force table of the flight's own (#672). M10.2b23 added a shoulder drawn out of place (#1777), and M10.2b16 a flutter reading's own warnings, in `flutter.rs`: no hobby fin's measured flutter (#675). M10.2b25 added a dropped part's unchecked flight (#666), a push's assumed direction (#673) and the opening shock (#1038), and M10.2b27 the inertia beside a stage's override, on the axis (#1424) and parallel (#1432). M10.2b18 added a part past the aft end the rail's travel is measured from (#1494, which [ADR-466](../decisions/0466-every-part-past-the-tube-is-the-rails-aft-end.md) fixed, so its warning went), and M10.2b31 a sustainer unstable after the split (#670) and a steep angle in the first second off the rail (#1538), and named #668 in #219's message.
M10.2b20 added the ninth, the reports' own (`crates/hpr-validate/src/known_issues.rs`: #674, #676, #1344, #1403, #1767,
#1774), in each report that prints a number they bear on and beside the pages' passages that quote it. A warning
covering part of an issue's condition without naming it goes in `warned_by` and leaves the issue unwarned.

**One rule for the evidence register.** The issues titled *Evidence G<n>* (rows of the [evidence
register](../evidence.md), each a printed number resting on a model no reference has checked) are unknown unless the
issue gives a measured sign, as #675's flutter onsets do (mixed). #981 and #1052 take unknown by this rule, as
each row's `note` says. #665 is outside it: no printed number rests on its model (below).

**Moved on review.** A physics review and a validation audit of the record moved 11 rows, each with a `note`:
#484, #622, #633, #870 and #1514 (drag reading low, from safe to mixed, by the deployment-speed row above); #782
(a bare paper tube's friction reads high, from safe to mixed); #1020 (leaving out the fin-body carryover reads the
margin high where fins stand past the body, from safe to mixed); #234, #678 and #1301 (signs their evidence leaves
open, from safe to unknown); and #1352 (a margin for airbrakes, which aren't built, from flattering to no accuracy
error, as #866 and #867). #1774 moved from unknown to mixed on 2026-12-16, when #2004's test sized it both ways ([ADR-433](../decisions/0433-the-boost-cut-moves-a-low-run-on-the-pad-back-to-it.md)). #665 moved from unknown to no accuracy error on 2026-12-18 ([ADR-443](../decisions/0443-m10-2b32-the-weather.md)): no flight flies its turbulence. #1486 moved from safe to no accuracy error on 2026-12-24 ([ADR-466](../decisions/0466-every-part-past-the-tube-is-the-rails-aft-end.md)): its center of mass differs from OpenRocket's by OpenRocket's rule, not by an error.

## 3. What the sort found

| sort | issues | warned by name | not warned |
|---|---|---|---|
| flattering | 32 | 32 | 0 |
| mixed | 28 | 28 | 0 |
| unknown sign | 44 | 44 | 0 |
| safe side | 10 | not needed | not needed |
| not an accuracy error | 154 | not needed | not needed |
| all | 268 | 104 | 0 |

The sort found 22 warned by name: 10 flattering, 7 mixed and 5 of unknown sign; one of the mixed, #222, is fixed since. The table and lists also count the warnings §2 names since: three of
M10.2b9's four (#1782, #1788, #1790), M10.2b10's ten, M10.2b11's eight still open (#773, #1103, #761 and #1301 are fixed), M10.2b12's three, M10.2b13's nine still open (#864 is fixed), M10.2b14's seven still open (#616, #633, #706 and #913 are fixed), M10.2b15's five, M10.2b19's five still open (#876 and #1299 are fixed), M10.2b20's five still open (its sixth, #1767, is fixed), M10.2b21's four, M10.2b22's four, M10.2b23's one, M10.2b16's one (#675) and M10.2b24's four (#741, #756, #1165, #1264), M10.2b25's three (#666, #673, #1038), M10.2b27's two (#1424, #1432), M10.2b31's three (#668, #670, #1538), M10.2b32's three (#595, #890, #1263) and M10.2b34's three (#1033, #1348, #1521). 48 left the table,
each fixed: #1726 (unknown; M10.2b10: the setup's warnings in the fit and comparison), #1786 (flattering, warned by M10.2b9; ADR-416), #871 (unknown;
M10.2b11: a note when an altimeter's temperature moved), #1180 (unknown; M10.2b12: a note on Blue Raven events), #1767 (unknown, warned by
M10.2b20; #1980: the boost cut), #1327 (no accuracy error; #2011: the RocketPy mass comparison's comments), #1743 (no accuracy error; #1961: the digits check), #1220 (flattering; #2037: hpr mc's warnings of a scatter that changes no flight), #1223 (mixed; M10.2b23: margins and speeds rounded to their cautious side), #1249 (flattering; M10.2b23: the pad's margin, the caliber's diameter named and hpr mc's margins) #1354 (mixed; M10.2b23: the CG's source named), and four of M10.2b16's, on the flutter page: #1150 (mixed; coupled and wash-in laminates), #1155 (mixed; a glued root), #1255 (mixed; the taper factor near a rectangle and off-axis grain) and #1769 (unknown; the figure 3 reading above Mach 2, its warning beside), and #755 (mixed; M10.2b24: the tumble fit's length range and the drag crisis's start, on the recovery page) and #1274 (mixed; M10.2b25: a note on a motor charge nothing fires with, the main set above a part's own apogee noted, and the main's true height on the recovery page), and M10.2b17's three: #994 (mixed; a fetched file's loaded and burnout masses held to the record's), #1314 (mixed; which way each part of a wrong motor mass moves the apogee) and #1412 (unknown; the curve and masses a design file's motor names), and M10.2b26's five: #879 (unknown; a design flown on aerodynamic tables refused), #916 (unknown; a mass override saved into the part's mass, probed and pinned), #1067 (unknown; a fin tab placed by its last `<tabposition>`), #1353 (flattering; a `.ork` motor's nozzle exit flown) and #1552 (mixed; a fabric over 1 kg/m² warned of), and M10.2b27's #1479 (unknown; a kept stage center gives way to an edited one), and M10.2b28's and M10.2b29's #1240 (unknown; an edited design's motors warned of, and what a `.ork` kept of a part found by its id), and #1251 (flattering; #2046: the launch line says `--wind` is the same at every height, with notes on `--weather` and on a `.ork`'s stored launch not flown) and M10.2b18's #1201 (flattering; a warning that a design with no guides leaves the rail at its aft end), and M10.2b30's three: #1253 (flattering; a note of how much of the next flight a few landings' plain ellipses hold), #1474 (flattering; the delay's spread in flight on the Monte Carlo page) and #1727 (unknown; `hpr sim`'s scattered flights checked against a profile's top), and M10.2b31's #1236 (flattering; a warning on a motor lit after the apogee, its second climb counted in the flight's highest height), and #1272 (flattering; #2121: the optimizer guide's flutter limit, its limits held on one flight and Morris's one-corner case), M10.2b33's #1239 (unknown; Python's longitude range, design checks and note on a parachute set above the apogee, each as `hpr sim` has it, with the differences ADR-445 lists), #1494 (flattering, warned by M10.2b18; [ADR-466](../decisions/0466-every-part-past-the-tube-is-the-rails-aft-end.md): the rail's travel runs from the aft-most point of every part), and #773 (flattering, warned by M10.2b11) and #1103 (mixed, warned by M10.2b11), both by [ADR-473](../decisions/0473-a-logs-start-read-without-its-first-samples.md): the pad's error holds its noise at both ends of the stay, and no reading rests on a log's first three samples alone; and #761 (unknown, warned by M10.2b11), #876 (flattering, warned by M10.2b19), #1299 (unknown, warned by M10.2b19) and #1301 (unknown, warned by M10.2b11), all four closed by [ADR-483](../decisions/0483-synthetic-loggers-written-like-their-families-files.md): a charge's dip drawn, each family's file starting where its real files do and written at its maker's rates, and the 0.25% gain kept as a stated margin between the datasheet's two rows; and [M1.14d](../decisions-and-roadmap.md#m1-14d)'s four, on drag: #706 (flattering; a tangent ogive's pressure drag from DATCOM's chart), #222 (mixed; the ogive and the airfoil fin, with the base under power left to #667), #616 (mixed; the nose scored against measured ogives) and #864 (flattering; a step in radius on a law measured in a tunnel), and [ADR-491](../decisions/0491-the-flat-base-held-to-its-measurements.md)'s two, both mixed: #913 (the flat base held to measured ones) and #633 (the whole base kept while a motor burns). M10.2b13 names #484, #585, #614 and #782 in the warning of another issue on the same condition, and M10.2b14
names #622, #635, #678 and #709; #667 has its own warning since ADR-491. M10.2b15 names #618, #619, #710 and #1346 in #1198's. M10.2b21 names #234 in #679's, and #767 in #228's and #679's.

Warned by name:
- **flattering (32):** #18, #67, #70, #72, #172, #179, #325, #326, #354, #367, #585, #595, #635, #709, #730, #756,
  #774, #779, #787, #872, #1019, #1041, #1056, #1062, #1221, #1262, #1344, #1651, #1752, #1760,
  #1777, #1790.
- **mixed (28):** #68, #69, #73, #87, #120, #121, #484, #614, #622, #675, #725, #741, #782, #789,
  #805, #858, #870, #1020, #1038, #1070, #1108, #1165, #1263, #1264, #1513, #1514, #1774, #1788.
- **unknown sign (44):** #8, #64, #106, #213, #219, #228, #234, #618, #619, #666, #667, #668, #670, #672, #673, #674, #676,
  #678, #679, #680, #681, #701, #710, #717, #767, #875, #890, #958, #981, #1033, #1052, #1073, #1281, #1346,
  #1348, #1403, #1424, #1432, #1521, #1538, #1572, #1597, #1654, #1782.

Not warned, M10.2b3's list:
- **flattering (0):** none.
- **mixed (0):** none.
- **unknown sign (0):** none.

On the safe side (10): #804, #822, #828, #829, #936, #1074, #1219, #1345, #1347, #1502.

Some of the unwarned already meet a warning that covers part of their condition under another issue's number
(#710's center of pressure moves aft past Mach 0.8, and #1198's warning covers part of that); the row's `warned_by`
names it, and M10.2b3 decides whether that warning can name them too.

## 4. The warnings that name a closed issue

These issues are closed, and a warning still names each: #1788 and #1790 in `known_air.rs`, the others in `issues.rs`. Each was closed by a pull request that added, sized or counted its warning, not by a fix, and the error it warns of is unchanged, except #2127's, which [ADR-489](../decisions/0489-a-shape-the-march-cant-turn-costs-its-own-share.md) made smaller:

- **#1198** (the margin reads high past Mach 0.8), closed by #1289. The warning quotes 0.76 to 1.41 calibers aft of the tunnel's center of pressure at Mach 0.9 on NASA TN D-4013's two Arcas Robin models.
- **#1290** (the margin reads high from Mach 0.6), closed by #1458. It quotes 0.19 to 1.01 calibers at three of four points on the two models, and about 0.25 on the short one at Mach 0.8, fitted over −3° to 4°.
- **#1788** (the thermometer's 2 K and a logger that takes its pad as sea level), closed by #1804. It quotes no measured size.
- **#1790** (a corrected top speed reads low on a humid field), closed by #1976. It quotes 0.4 to 0.5% of the speed.
- **#585** (the default finish's apogee bias), closed by #2148, which flew the real-flight collection at two smooth finishes and sized the bias. #18's warning names it, and the default finish is unchanged.
- **#1264** (a streamer past its fit, and a motor's curve flown as measured), closed by [ADR-466](../decisions/0466-every-part-past-the-tube-is-the-rails-aft-end.md)'s pull request, which counts each known issue over `hpr mc`'s scattered flights, the last thing it asked for. The streamer still flies past its fit and the curve as measured, and the warning says which way each can err.
- **#2127** (a flare the supersonic method has no rule for), closed by [ADR-487](../decisions/0487-the-warnings-figures-held-to-their-sources.md)'s pull request, which names the flare. Since ADR-489 the flare costs only its own share, and the warning quotes 0.06 calibers forward to 0.05 aft of a true cone's.
- **#1812, #1826, #1827 and #1828** (the base's, a beveled fin's, a steep boattail's and the closed-form nose's drag reading high), closed by the same pull request, which holds the sizes these issues asked for to their sources. The drag rules are unchanged.
- **#2169** (a shape the supersonic method has no rule for), sorted by neither note. #2171 closed it by adding its warning.
- **#741** (one drag coefficient at every descent speed), closed by [ADR-488](../decisions/0488-a-delay-from-the-burns-end-and-a-canopy-filled-over-a-distance.md)'s pull request, which put its two signs on the recovery page and on each descent output, with a test. The warning gives both signs and no size; the page gives a descent 3.5% to 12% longer than printed on long lines, and a landing energy 3.5% to 14% low on short ones.
- **#730** (the margin reads high with one fin set behind another), closed by [ADR-498](../decisions/0498-a-low-end-for-the-margin-of-fins-in-line.md)'s pull request, which gives the margin a low end beside the high figure. The warning quotes 1.0 to 2.0 calibers on Hagerty's two-stage tunnel model. The high figure and the flight still count each set as if alone.

The warnings still hold. The tests `the_transonic_center_of_pressure_sits_aft_of_the_tunnel` and `the_subsonic_center_of_pressure_sits_aft_of_the_tunnel_at_three_points` hold the quoted ranges to the committed tunnel fixture, `validation/fixtures/aero/normal-force-vs-mach.json`, whose figures hpr-aero's `normal_force_against_mach` recomputes from the committed designs and the tunnel's points. All three pass, on `main` at 935ea345 and on M10.2b2's branch (#1802), which changed no crate under `crates/`. The center of pressure through the transonic join is still open under #618, #619, #710 and #1346. `the_humid_fields_warning_gives_the_notes_measured_size` holds #1790's figures to the research note, and `each_corrected_readings_issue_warns_on_its_side_of_its_condition` holds that #1788's prints on any reading corrected. `each_unmeasured_reading_warns_just_past_mach_1_2_naming_its_parts` holds #2127's size to `hpr-aero`'s own pin.

## 5. The blind audit

ADR-412 fixed the sample before any issue was sorted: the 30 issues of the population whose SHA-256 of
`ADR-412:<n>` is lowest, as hexadecimal text. They are #70, #73, #312, #337, #362, #364, #614, #616, #756, #761,
#828, #871, #879, #913, #914, #915, #916, #1041, #1247, #1253, #1281, #1348, #1354, #1355, #1406, #1409, #1431,
#1437, #1499 and #1542. A validation audit sorted them from the issues alone, as the record's `[audit]` table
states. Each row of the 30 carries the audit's sort as `audit`. #871, #1354, #879, #916, #1253, #761, #616 and #913, fixed since by M10.2b11,
M10.2b23, M10.2b26, M10.2b30, ADR-483, M1.14d and ADR-491, have no row; the closed list keeps their two sorts (unknown by both
for #871, #879 and #916, mixed by both for #1354, #616 and #913, flattering by both for #1253, unknown by the record and mixed by the audit for
#761), so the counts below are still the audit's.

- **27 agree with the record's first sort.**
- **Two differ within the sorts that need a warning:** #756 (the record flattering, the audit mixed: its drift reads
  short and its drogue descent fast) and #761 (unknown, the audit mixed), since fixed. Both needed a warning either
  way, and the record keeps its sort.
- **One differs on whether a warning is needed:** #1281, the record not an accuracy error, the audit unknown. Its
  text gives the logs' top speed read from the barometer as high by a port's error and low by a lag's, and leaves
  which applies to the low climb readers unread. That doesn't settle it, so by ADR-412's rule it takes the sort
  that needs a warning: unknown.

One such disagreement is under ADR-412's limit of 3, so the sort stands without being done again.

## 6. Against release 0.1's sort

ADR-188 sorted 37 issues on 2026-10-06 and added #1198 on 2026-11-06; 34 of the 38 are in this population. Eleven
are sorted differently now, ten on evidence added since and #64 on a second reading of its text:

- **#87, #120, #121**, flattering then, are mixed: until [ADR-489](../decisions/0489-a-shape-the-march-cant-turn-costs-its-own-share.md) each moved the center of pressure aft with full-size fins, and could move it forward with small fins or none. Each now
  costs its own share, and only #121's has been measured, on pointed tips to Mach 2. All three are warned.
- **#64**, flattering then, is unknown: its text also says the half-load overstates the loss, and nothing compares
  it with exact loading. It is warned.
- **#222**, unknown then, is mixed: a fineness-3 ogive read high at Mach 1.5 against references (2026-10-17). M1.14d fixed it.
- **#69, #228 and #234**, safe then, are mixed, unknown and unknown: #69's 2026-10-11 comment finds drag reading
  high below Mach 0.8, #228's center of pressure misses measured data with no sign (2026-11-04), and #234's
  2026-10-18 comment finds no measurement of tubes beside a body to confirm or refute its theory.
- **#104, #360, #361**, unknown then, are no accuracy error: their 2026-10-08 comments, from M10.1d6
  ([ADR-201](../decisions/0201-the-unknown-signs.md)), find no silent number (a refusal, or a design not read as
  written that doesn't fly).

## 7. What this leaves out

- **No issue was measured again.** A sort is as good as the issue's own evidence; an issue whose author called
  the sign wrong is sorted wrong until a comment says so. The audit checks the reading, not the physics.
- **Issues outside the population** (`env-deferred`, `env-extended`, or unlabeled) aren't sorted, as ADR-162 §2's
  rule asks for `env-core` and `P-critical` only.
- **Evidence quoted from private designs** stays out of the record: a row names an anonymized case id at most.
