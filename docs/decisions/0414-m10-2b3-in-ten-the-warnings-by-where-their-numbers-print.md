# ADR-414: M10.2b3 in ten: the warnings, by where their numbers print (2026-12-08)

- **Status:** accepted; splits [M10.2b3][m10-2b3] ([ADR-412][adr-412] decision 1) into M10.2b9 to M10.2b18, each with its own *done when*, M10.2b3's *done when* whole in M10.2b18; meets M10.2b9; changes no sort, tolerance or reference
- **Summary:** M10.2b2's record lists 129 issues as flattering, mixed or of unknown sign with no warning naming them. Each needs a warning where HPR Sim prints the number it bears on, a merged fix, or evidence that its sign is safe. That is more than a session holds. A survey on December 8, 2026 sorted the 129 by where their numbers print, into ten increments, each issue in one. The analyzer's come first, since release 0.2 is the analyzer's. The first ships with this record: `hpr analyze --temperature` warns of the four known issues of the readings corrected for the day's air.

[m10-2b3]: ../decisions-and-roadmap.md#m10-2b3
[adr-163]: 0163-the-second-pass-products-and-priorities.md
[adr-188]: 0188-release-notes-and-the-flattering-side-survey.md
[adr-409]: 0409-the-intervals-on-a-given-days-air.md
[adr-416]: 0416-the-cold-bands-flattering-end-at-wilkss-95-95-rank.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md

**Context.** [ADR-412][adr-412] gives M10.2b3 three outcomes for each issue that
[M10.2b2's record][record] lists as flattering, mixed or of unknown sign with no warning. HPR Sim
prints a warning naming it wherever it prints the number the issue bears on, with tests on both
sides of its condition. Or a merged fix that meets the issue's own *done when* closes it. Or the
record gains a measurement or a cited source, checked by a physics review, that shows its sign is
the safe one. ADR-412 lets M10.2b3 split once more if the list is more than a session holds.

The list was 129 issues before this split ([the note][note] §3). A survey on December 8, 2026 read each row's
`bears_on` and `warned_by`. It found three kinds of work:

- **Readings of a log** (45 issues): `hpr analyze`'s readings, its smoother, the readings
  corrected for the day's air, the fit and the comparison. None of these 45 issues is named by a
  warning yet, so the first of these builds the way the readings print one.
- **The simulated flight** (64 issues): drag, stability, recovery and flutter, and the design
  files. `crates/hpr-sim/src/issues.rs` already prints a warning by issue
  number on a flight that meets its condition, and the fit and the comparison carry them
  ([ADR-163][adr-163] §4, M10.2b1). Some of these already meet a warning under another number
  (#913's base drag beside #68's).
- **The weather, the wind and the launch** (20 issues): the weather and wind a flight is flown
  in, the launch line, the rail, the Monte Carlo ellipse, Python's checks and a guide.

Release 0.1's fifteen unwarned issues took four increments ([ADR-188][adr-188]). Here issues
that print in one place share their code and their tests, so each increment groups those.

**Decision.**

1. **Ten increments.** Each *done when* below is the same rule over its own issues. Each issue
   it names meets one of [ADR-412][adr-412]'s three outcomes for M10.2b3. A warning names the
   issue wherever HPR Sim prints the number it bears on: on a flight that meets its condition,
   and on a fit or residual of such a flight; or, for an issue in a log's reading, on that
   reading. Tests pin it on both sides
   of the condition. Or a merged fix that meets the issue's own *done when* closes it. Or the
   record gains a measurement or a cited source that shows its sign is the safe one, checked by
   a physics review. Taking a label off an issue meets none of these. The record marks each
   warned issue `warned`, naming what warns, and [its note][note]'s counts and lists follow
   (`cargo test -p xtask`). Each fails on the tree as it stood on December 8, 2026: no issue
   below was warned of by name.

   - **M10.2b9, the day's air given:** #1782, #1786, #1788, #1790.
   - **M10.2b10, the smoother, the fit and the comparison:** #981, #1041, #1073, #1221, #1262,
     #1597, #1651, #1654, #1726, #1752, #1760.
   - **M10.2b11, the height track's readings:** #701, #761, #773, #774, #779, #805, #871, #872,
     #1056, #1062, #1103, #1281, #1301.
   - **M10.2b12, the accelerometer, the synthetic logs and the readings' evidence:** #674,
     #676, #717, #725, #787, #789, #875, #876, #958, #1052, #1070, #1180, #1299, #1344, #1403,
     #1767, #1774.
   - **M10.2b13, subsonic drag:** #69, #484, #585, #614, #782, #858, #864, #870, #1514, #1572.
   - **M10.2b14, transonic and supersonic drag:** #616, #622, #633, #635, #667, #678, #706,
     #709, #913, #1019, #1513.
   - **M10.2b15, stability:** #228, #234, #618, #619, #672, #679, #680, #681, #710, #730, #767,
     #1020, #1223, #1249, #1346, #1354, #1777.
   - **M10.2b16, recovery and flutter:** #666, #673, #675, #741, #755, #756, #1038, #1150,
     #1155, #1165, #1255, #1264, #1274, #1769.
   - **M10.2b17, design files, motors and masses:** #879, #916, #994, #1067, #1240, #1314,
     #1353, #1412, #1424, #1432, #1479, #1552.
   - **M10.2b18, the weather, the wind and the launch:** #595, #665, #668, #670, #890, #1033,
     #1201, #1220, #1236, #1239, #1251, #1253, #1263, #1272, #1348, #1474, #1494, #1521, #1538,
     #1727. Also M10.2b3's own *done when*, whole: every issue the record lists as flattering,
     mixed or of unknown sign has one of the three outcomes.

2. **The order.** The analyzer's issues come first (b9 to b12), since release 0.2 is the
   analyzer's. The simulator's follow, drag before stability, since a drag warning's condition is a speed and a
   shape that `issues.rs` already reads.

3. **M10.2b9 is met with this record.** `hpr_flightdata::readings::KnownAir::issues` gives the
   four, `hpr analyze` prints each as a `warning:` line after the readings, then a `help:` line
   with the issues' address, and its JSON holds them in `known_air.issues`. Four things about it
   are choices:

   - **A condition a log can't show warns wherever it may hold.** Nothing in a log says the
     field was humid (#1790) or that the temperature came from a station far off (#1788), so
     #1790 warns on every corrected top speed, and #1788 on every corrected reading. #1782, that
     no real flight has checked the intervals, holds on every corrected reading too.
   - **The cold day's line is 7.9 K under standard, not 10 K** (#1786). The issue counts its
     misses by the day's true offset. A day given within 2.1 K of the cold band's edge, the
     thermometer's 2 K and 0.1 K more, may truly lie past it. That is the reach the intervals
     near an edge already take ([ADR-409][adr-409]). The line itself warns of nothing, as the
     envelope's edges don't, and an offset that isn't a number warns.
   - **No warning quotes a measured count that can go stale.** #1786's says the truth lay above the
     intervals more often than 1 time in 20, which the report's counts show (17 of 292 on sets A
     and B together for the height, and 17 of 292 for the descent rate). The counts themselves
     stay in the issue and on the physics page, which the report backs.
   - **Amended 2026-12-09 ([ADR-416][adr-416]).** #1786 is fixed. The cold-day warning now names
     #1888, days colder than the 15 K the intervals are fitted on, and its line is 12.9 K under
     standard: 15 K less the same 2.1 K.
   - **The warnings go to standard error,** as `hpr sim`'s do, so the readings on standard
     output read the same with or without them.

**Alternatives considered.**

- **One increment an issue, as M10.2a had.** Rejected: 129 lines would not fit the roadmap's
  budget, and issues that share a printing place share their code and tests.
- **Increments by sort (flattering first).** Rejected: a flattering issue and a mixed one in the
  same reading need the same code; split by sort, each place would be opened three times.
- **Fewer, larger increments.** Rejected: b18 already holds twenty issues, and b12 and b15
  seventeen each.
- **A single warning for the whole correction, naming four issues.** Rejected: each issue has its
  own condition, and a warning that names an issue that doesn't apply says less than none.

**Consequences.** The roadmap names the increments under M10.2b3 and points here for each
*done when*; M10.2b9's line is archived with this record.
They take the ids after M10.2b8, as M1.14b16 to M1.14b18 did under M1.14b7: a roadmap id holds
one letter and a number, so an increment of M10.2b3 can't be `M10.2b3a`.
The lines of M10.2b3 to M10.2b8 point to ADR-412's *done when* without repeating their own ids,
which leaves the roadmap more room under its budget; ADR-412 is unchanged. Issues opened since M10.2b2's record are M10.2b8's
to sort ([ADR-412][adr-412]). An increment that finds an issue's sort was wrong changes the
record's row only with the issue's own evidence, as M10.2b2's rules ask, and the note says so.
