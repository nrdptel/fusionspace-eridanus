# The flattering-side sort for release 0.2

Which open core-envelope issues make a number HPR Sim prints look safer than it is, and which of those print a
warning naming them? Release 0.2's checklist ([ADR-162](../decisions/0162-the-suite-and-its-releases.md) §2) lists
every such issue in the release's pull request and in the changelog's known gaps, and asks that a flight reaching
its regime print a warning naming it. This note is the sort that list comes from:
[M10.2b2](../decisions-and-roadmap.md#m10-2b2), as
[ADR-412, the release in eight](../decisions/0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md)
decision 1 sets it out. Each issue sits in
[`flattering-side-sort.toml`](flattering-side-sort.toml) with its sort, the number it bears on, which way it errs,
its evidence in a sentence, and whether something warns. Read 2026-12-08, every issue's text and comments.

How far to trust it: each sort rests on what the issue and its comments show, not on a new measurement. One reader
sorted each issue; a validation audit sorted 30 of them again blind and agreed on 29 about whether a warning is
needed (§5). A sort moves when an issue's evidence does; [M10.2b8](../decisions-and-roadmap.md#m10-2b8) sorts each
issue opened since in the same way.

**In short.**
- **317 issues:** the 316 open with `env-core` on 2026-12-08 (ADR-412 decision 4) and #1800, opened that day with
  the label. None was closed or unlabeled by the record's day, and none is `P-critical`.
- **142 need a warning:** 48 flattering, 35 mixed and 59 of unknown sign. The other 175 are 21 on the safe side
  and 154 that are no accuracy error.
- **22 of the 142 are warned by name, 120 are not.** Those 120 are [M10.2b3](../decisions-and-roadmap.md#m10-2b3)'s
  work: a warning, a merged fix, or evidence that the sign is safe.
- **The two warnings that name a closed issue still hold** (#1198 and #1290, §4).
- **The blind audit:** one disagreement of 30 on whether a warning is needed, under ADR-412's limit of 3 (§5).

## 1. The population

ADR-412 decision 4 lists the 316 issues open with the `env-core` label on 2026-12-08, from
`gh issue list --state open --label env-core --limit 500`. To them the rule adds every issue opened, reopened or
labeled `P-critical` or `env-core` from that day to the record's. On the record's day, 2026-12-08, the same query
gives 317: the 316 and #1800 (a follow-up of M10.2b1, opened with `env-core`). No issue of the 316 has closed or
lost its label. No issue is open with `P-critical`; the last one, #1776 (a failed nightly run), was opened and
closed before the population's day.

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
| descent rate, a deployment's speed, an opening load | low |
| speed off the rail | high |
| an ejection charge | too small |
| an interval, range, ellipse or spread | too narrow, or holding less than it claims |
| a fit, residual, comparison or log reading | closer to the flight than it is, or a safety number above on its flattering side |

- **flattering:** the issue's evidence puts the error on that side and nowhere on the other.
- **mixed:** on the flattering side in some regime or for some flight, on the safe side in another.
- **unknown sign:** an error in a number HPR Sim prints whose sign the evidence doesn't give. Where safe and unknown
  were both arguable, unknown was taken (the cautious reading, ADR-188 §2).
- **safe side:** the evidence shows the error on the conservative side only.
- **not an accuracy error:** no printed number is wrong. A crash, a refusal with a clear message, wording,
  infrastructure, a test gap, report bookkeeping, or a feature not yet built (an airbrake's margin, a `.CDX1`
  importer, a charge size), since nothing prints from it yet. A missing feature that makes a printed number wrong
  ("can't take the day's temperature, so a hot day's apogee reads low") is an accuracy error.

**Warned** means HPR Sim prints a warning naming the issue on a flight, log, fit or comparison that meets its
condition. Three places print such warnings today: `crates/hpr-sim/src/issues.rs` (22 issues, on `hpr sim`,
`hpr compare`, `hpr fit` and Python), a design check naming #367, and the fit's interval caveat naming #1108. A
warning that covers part of an issue's condition without naming it is recorded in the row's `warned_by` and leaves
the issue unwarned.

**One rule across the readers.** Eight readers sorted the population in batches. The issues titled *Evidence G<n>*
(rows of the [evidence register](../evidence.md), each a printed number resting on a model no reference has
checked) came out unknown in all but three batches' rows; those three (#665, #981, #1052) take unknown too, as each
row's `note` says.

## 3. What the sort found

| sort | issues | warned by name | not warned |
|---|---|---|---|
| flattering | 48 | 10 | 38 |
| mixed | 35 | 7 | 28 |
| unknown sign | 59 | 5 | 54 |
| safe side | 21 | not needed | not needed |
| not an accuracy error | 154 | not needed | not needed |
| all | 317 | 22 | 120 |

Warned by name:
- **flattering (10):** #18, #67, #70, #72, #172, #179, #325, #326, #354, #367.
- **mixed (7):** #68, #73, #87, #120, #121, #222, #1108.
- **unknown sign (5):** #8, #64, #106, #213, #219.

Not warned, M10.2b3's list:
- **flattering (38):** #585, #595, #635, #706, #709, #730, #756, #773, #774, #779, #787, #864, #872, #876, #1019,
  #1041, #1056, #1062, #1201, #1220, #1221, #1236, #1249, #1251, #1253, #1262, #1272, #1344, #1352, #1353, #1474,
  #1494, #1651, #1752, #1760, #1777, #1786, #1790.
- **mixed (28):** #69, #614, #616, #675, #725, #741, #755, #789, #805, #858, #913, #994, #1038, #1070, #1103,
  #1150, #1155, #1165, #1223, #1255, #1263, #1264, #1274, #1314, #1354, #1513, #1552, #1788.
- **unknown sign (54):** #228, #618, #619, #665, #666, #667, #668, #670, #672, #673, #674, #676, #679, #680, #681,
  #701, #710, #717, #761, #767, #871, #875, #879, #890, #916, #958, #981, #1033, #1052, #1067, #1073, #1180,
  #1239, #1240, #1281, #1299, #1346, #1348, #1403, #1412, #1424, #1432, #1479, #1521, #1538, #1572, #1597, #1654,
  #1726, #1727, #1767, #1769, #1774, #1782.

On the safe side (21): #234, #484, #622, #633, #678, #782, #804, #822, #828, #829, #870, #936, #1020, #1074, #1219,
#1301, #1345, #1347, #1486, #1502, #1514.

Some of the unwarned already meet a warning that covers part of their condition under another issue's number
(#913's base drag reads high from Mach 0.71, and #68's warning starts at Mach 0.8); the row's `warned_by` names
it, and M10.2b3 decides whether that warning can name them too.

## 4. The warnings that name a closed issue

Two of the 22 warnings name an issue that is closed. Each was closed by the pull request that added its warning,
not by a fix, and the error it warns of is unchanged:

- **#1198** (the margin reads high past Mach 0.8), closed by #1289. The warning quotes 0.67 to 1.35 calibers aft
  of the tunnel's center of pressure at Mach 0.9 on NASA TN D-4013's two Arcas Robin models.
- **#1290** (the margin reads high from Mach 0.6), closed by #1458. It quotes 0.11 to 0.92 calibers on the short
  model, and about 0.08 fitted over −3° to 4°.

Both still hold. The tests `the_transonic_center_of_pressure_sits_aft_of_the_tunnel` and
`the_subsonic_center_of_pressure_sits_aft_of_the_short_tunnel_model` recompute the quoted figures from the
committed tunnel fixture and the designs, and pass on `main` at 935ea345. The center of pressure through the
transonic join is still open under #618, #619, #710 and #1346.

## 5. The blind audit

ADR-412 fixed the sample before any issue was sorted: the 30 issues of the population whose SHA-256 of
`ADR-412:<n>` is lowest, as hexadecimal text. They are #70, #73, #312, #337, #362, #364, #614, #616, #756, #761,
#828, #871, #879, #913, #914, #915, #916, #1041, #1247, #1253, #1281, #1348, #1354, #1355, #1406, #1409, #1431,
#1437, #1499 and #1542. A validation audit sorted them from the issues alone, without this file or a draft of it.
Each row of the 30 carries the audit's sort as `audit`.

- **27 agree exactly.**
- **Two differ within the sorts that need a warning:** #756 (the record flattering, the audit mixed: its drift
  reads short and its drogue descent fast) and #761 (unknown, the audit mixed). Both stay on M10.2b3's list
  either way, and the record keeps its sort.
- **One differs on whether a warning is needed:** #1281, the record not an accuracy error, the audit unknown. Its
  text gives the logs' top speed read from the barometer as high by a port's error and low by a lag's, and leaves
  which applies to the low climb readers unread. That doesn't settle it, so by ADR-412's rule it takes the sort
  that needs a warning: unknown.

One such disagreement is under ADR-412's limit of 3, so the sort stands without being done again.

## 6. Against release 0.1's sort

ADR-188 sorted 38 issues on 2026-10-06; 34 of them are in this population. Ten are sorted differently now, each on
evidence added since:

- **#87, #120, #121**, flattering then, are mixed: the aerodynamics guide's sweep moves the center of pressure aft
  with full-size fins and forward with small fins or none. All three are warned.
- **#64**, flattering then, is unknown: the issue also says the half-load overstates the loss, and nothing
  compares it with exact loading. It is warned.
- **#222**, unknown then, is mixed: a fineness-3 ogive reads high at Mach 1.5 against measurement (2026-10-17).
  It is warned.
- **#69 and #228**, safe then, are mixed and unknown: #69's 2026-10-11 comment finds drag reading high below
  Mach 0.8, and #228's center of pressure misses measured data with no sign (2026-11-04).
- **#104, #360, #361**, unknown then, are no accuracy error: their 2026-10-08 comments, from M10.1d2, find no
  silent number (a refusal, or a design not read as written that doesn't fly).

## 7. What this leaves out

- **No issue was measured again.** A sort is as good as the issue's own evidence; an issue whose author called
  the sign wrong is sorted wrong until a comment says so. The audit checks the reading, not the physics.
- **Issues outside the population** (`env-deferred`, `env-extended`, or unlabeled) aren't sorted, as ADR-162 §2's
  rule asks for `env-core` and `P-critical` only.
- **Evidence quoted from private designs** stays out of the record: a row names an anonymized case id at most.
