# ADR-412: M10.2b in eight: the release, one part of its checklist each (2026-12-08)

- **Status:** accepted; splits [M10.2b][m10-2b] ([ADR-395][adr-395] decision 1) into M10.2b1 to M10.2b8, each with its own *done when*, [M10.2][m10-2]'s *done when* whole in M10.2b8; meets M10.2b1; changes no checklist item, warning, tolerance or reference
- **Summary:** M10.2b is release 0.2 itself. A survey on December 8, 2026 found eight pieces of work left, more than one session holds. `hpr compare` printed none of the warnings `hpr sim` prints for the same flight, and no smoke test read a log. 282 of the 316 open core-envelope issues weren't in release 0.1's survey of which side each errs on. The analyzer has no survey and no guide, the version is still 0.1.0, and no emulated flyers' pass has run. The eight increments follow that order. The first ships with this record: a comparison carries its flight's warnings, and the smoke test of every archive, wheel and source package reads a log with no design file.

[m10-2]: ../decisions-and-roadmap.md#m10-2
[m10-2b]: ../decisions-and-roadmap.md#m10-2b
[m0-8a]: ../decisions-and-roadmap.md#m0-8a
[m7-3f]: ../decisions-and-roadmap.md#m7-3f
[adr-162]: 0162-the-suite-and-its-releases.md
[adr-163]: 0163-the-second-pass-products-and-priorities.md
[adr-188]: 0188-release-notes-and-the-flattering-side-survey.md
[adr-195]: 0195-the-2026-10-07-guides-rocketry-explained.md
[adr-196]: 0196-the-2026-10-07-product-guides.md
[adr-209]: 0209-the-2026-10-08-best-on-the-market-measured.md
[adr-282]: 0282-the-project-tests-each-ui-milestone-itself.md
[adr-377]: 0377-no-release-waits-on-users-and-release-0-2-comes-next.md
[adr-385]: 0385-m7-3g2-a-second-rule-passes-every-row-and-fails-a-class.md
[adr-395]: 0395-m10-2-in-two-the-releases-issues-then-the-release.md
[adr-405]: 0405-m10-2a-in-seven-the-releases-issues-one-increment-each.md
[adr-410]: 0410-the-site-checks-on-any-runner.md
[i462]: https://github.com/nrdptel/fusionspace-eridanus/issues/462
[i504]: https://github.com/nrdptel/fusionspace-eridanus/issues/504
[i1198]: https://github.com/nrdptel/fusionspace-eridanus/issues/1198
[i1290]: https://github.com/nrdptel/fusionspace-eridanus/issues/1290
[i1444]: https://github.com/nrdptel/fusionspace-eridanus/issues/1444

**Context.** [ADR-395][adr-395] left the release as one increment, M10.2b, and said it can split
again if a survey finds it bigger than a session. M10.2a, the release's issues, ended on
December 8, 2026 ([ADR-405][adr-405]). The survey that day read M10.2's *done when* and each
record that adds to release 0.2's checklist, then checked each item on `main`.

What release 0.2 must show comes from five records:

- **[ADR-162][adr-162] §2's checklist:** every file built and smoke-tested from a dispatch,
  publishing held behind the `release` environment, the crates' dry run, the license files, the
  changelog's entry, the install pages, no `P-critical` issue open with the gate green and the
  validation report matching, and the flattering-side rule. That rule asks that every open
  `P-critical` or `env-core` issue whose error lies on a flattering side be listed by number in
  the release's pull request and in the changelog's known gaps, and that a flight reaching its
  regime print a warning naming it.
- **M10.2's own two clauses:** each archive's smoke test reads a log with no design file
  ([ADR-377][adr-377]'s list of the release's work), and a fit or residual of a flight that meets
  a condition on ADR-163 §4's list carries its warning ([ADR-163][adr-163] §3 and §4).
- **The product guide** ([ADR-196][adr-196] §4, [ADR-209][adr-209] §8 and §11): the analyzer's
  survey, and its guide in the simulator's guide's form ([M0.8a][m0-8a]) with a *Compared with*
  section.
- **A cold read in place of the maintainer's** ([ADR-282][adr-282] §3).
- **An emulated flyers' pass** ([ADR-377][adr-377] §3): three flyers, three personas, two or
  three planted defects.

What the survey found on `main` at `beaa9aa9`:

| item | state on December 8, 2026 |
|---|---|
| warnings on fits | met: `hpr fit` and Python's fit carry them ([M7.3f][m7-3f]) |
| warnings on residuals | not met: on the Level 1 guide rocket's example, `hpr sim` prints six known-issue warnings and `hpr compare` printed none |
| a smoke test that reads a log | not met: `scripts/release/smoke-cli.sh` ran `hpr --version`, `hpr motors show` and `hpr sim` only |
| the flattering-side issues | not met: 316 `env-core` issues are open, none `P-critical`; [ADR-188][adr-188]'s survey sorted 38, one of them added later, of which 34 are still open with that label; the other 282 weren't in it; the warnings name 22 issues, two of them closed ([#1198][i1198], [#1290][i1290]) |
| the analyzer's survey and guide | not met: no survey note, no landing page, no tour; the site's *Product guides* part holds the simulator's only |
| the version, the changelog, the install pages | not met: the workspace is at 0.1.0 and the changelog's only entry is 0.1.0's; the README's top is [#1444][i1444], open |
| the emulated flyers' pass | not met: no personas, tasks or pass are recorded |
| the dispatch | waits on the rest |
| the crates | no new crate since 0.1: the same 14 publish |

Each unmet row is its own kind of work with its own reviewers: code and tests, a sort of the
open core-envelope issues, warnings in the flight code, two page sets, release notes, and a study run by reviewers
who built none of it. No session holds them all.

**Decision.**

1. **Eight increments, in this order.** M10.2b is met when all eight are. Each *done when* fails
   on the tree as it stood on December 8, 2026, for the reason its row above gives.

   - **M10.2b1, the residuals' warnings and a smoke test that reads a log.** *Done when:*
     `hpr compare`'s text and JSON, and the library's comparison, carry the warning of each known
     issue the simulated flight meets, as `hpr sim` gives them for the same flight. Each of
     [ADR-163][adr-163] §4's nine issues is on a comparison whose flight meets its condition, and
     a flight that reaches none of the other eight's conditions carries none of those eight, a test on each side. A mutation that drops one warning fails. The smoke test every archive goes through
     runs `hpr analyze` on a committed log with no design file and holds its apogee to the figure
     the command line's page prints. The wheels' and the source package's smoke test reads the
     same log. A test pins both scripts to the page. The release workflow's smoke tests pass on
     the pull request, on all six platforms.
   - **M10.2b2, the flattering-side sort.** *Done when:* a committed record sorts every issue
     of a fixed population into [ADR-188][adr-188]'s five sorts (flattering, mixed, unknown sign,
     safe side, not an accuracy error), each by the issue's own evidence. The population is the
     316 `env-core` issues open on December 8, 2026, listed below, and every issue opened,
     reopened or labeled `P-critical` or `env-core` from then to the record's day. An issue of
     the population closed or unlabeled since is listed with the pull request that closed it or
     the reason its label went, and is sorted all the same unless a merged fix closed it. The
     record gives the count of each sort and of the population. It marks each flattering, mixed
     or unknown-sign issue as warned, naming what warns, or not. It says whether each warning
     that names a closed issue still holds. A validation audit then sorts 30 of the issues again
     without seeing the record's sort: the 30 of the population whose SHA-256 is lowest, a rule fixed here, before any issue is
     sorted. The digest is of the text `ADR-412:` and the issue's number in decimal with nothing
     between them (`ADR-412:67`), written in hexadecimal and ordered as text. Where the audit and the record
     disagree on whether an issue needs a warning (flattering, mixed or unknown sign on one
     side; safe side or not an accuracy error on the other), the issue takes the sort that needs
     one, unless evidence in the issue itself, quoted in the record, settles it. With more than
     3 such disagreements among the 30, the whole sort is done again.
   - **M10.2b3, the warnings the sort asks for.** *Done when:* each issue M10.2b2's record lists
     as flattering, mixed or of unknown sign with no warning has one of three outcomes. It prints
     a warning naming it wherever HPR Sim prints the number it bears on: on a flight that meets
     its condition, and on a fit or residual of such a flight; or, for an issue in a log's
     reading, on that reading. Tests pin it on both sides of the condition. Or a merged fix that
     meets the issue's own *done when* closes it. Or the record gains a measurement or a cited
     source that shows its sign is the safe one, checked by a physics review. Taking a label off
     an issue meets none of these. If the record lists more than a session holds, one ADR splits
     them, each issue named in one increment.
   - **M10.2b4, the analyzer's survey, landing page and tour.** *Done when:* a note under
     `docs/research/` is the analyzer's survey as [ADR-209][adr-209] §11 asks: the tools it
     competes with, what each does best, the two or three axes it will win on, and where it
     won't yet, each statement about another tool checked against that tool's current docs, with
     the date. The analyzer's landing page and tour are on the site under *Product guides*, in
     the form of the simulator's guide ([M0.8a][m0-8a]). Both meet M0.7a's bullets but the
     maintainer's read, and [ADR-195][adr-195] §7. The tour ends on a public real flight's log,
     named by case id, its logged numbers read from a committed report by a test and shown
     beside the spread over every flight in that report. No measured trace is drawn without a
     license entry, and a drawing from ERA5 weather carries Copernicus's credit
     ([ADR-196][adr-196] §1). Its terminal figures come from `xtask cli`'s runs, `--check`
     failing a stale one (a test). A docs review reads both cold ([ADR-282][adr-282] §3).
   - **M10.2b5, Python in the tour and *Compared with*.** *Done when:* the tour reads the same
     log and fits it from Python, its output regenerated by the docs test and failing when stale
     (a test). The guide's *Compared with* section meets [ADR-209][adr-209] §8: it names the
     comparable tools, tabulates what each does, gives the measured comparisons and the gaps,
     and names at least one capability none of them has, each absence checked against that
     tool's current docs, with the date.
   - **M10.2b6, the version, the changelog, the install pages and the README's top.** *Done
     when:* the workspace's version is 0.2.0, in every crate, the Python package and the pages'
     file names. `CHANGELOG.md` holds 0.2.0's entry: what it
     holds, what works, how far to trust it and the known gaps. The gaps list by number every
     issue M10.2b2's record sorts as flattering, mixed or of unknown sign, warned or not;
     [#462][i462] and [#504][i504], which [ADR-410][adr-410] left open by ADR-395's way out; and
     the fit's drag interval ([ADR-385][adr-385]). `cargo test -p xtask` checks its links, its
     labels and its version's entry. The README, *Getting started*, *Python* and *The API
     reference* say how to install 0.2.0 on each of the six platforms. [#1444][i1444] is closed
     by a README top that meets its *done when*. `cargo publish --workspace --dry-run` passes.
   - **M10.2b7, the emulated flyers' pass.** *Done when:* [ADR-377][adr-377] §2 and §3's pass is
     recorded. Three personas, each from a cited public source, and their tasks with what counts
     as success, are committed before the pass, written from M10.2's *done when* and the
     analyzer's guide. Three flyers, played by at least two reviewers that built none of it,
     start from a `Release` dispatch's files and the guide alone. A reviewer who plays no flyer
     plants two or three defects in a copy, and the flyers catch at least one: a pass that
     catches none is void and runs again. Each task's success, time, steps and problems are
     recorded, and each problem is fixed in the pull request or filed. The record says what the
     pass doesn't show, and so do the changelog's 0.2.0 entry and the analyzer's guide where
     they say how far to trust them (ADR-377 §5).
   - **M10.2b8, the checklist.** *Done when:* M10.2's *done when*, whole. [ADR-162][adr-162]
     §2's checklist, with the guide ([ADR-196][adr-196] §4, [ADR-282][adr-282] §3) and the
     flyers' pass ([ADR-377][adr-377] §3), holds at a commit on `main`, shown by a `Release`
     dispatch from that commit whose every job passes but the publishing ones, which run only
     when a dispatch publishes. Each issue opened, reopened or labeled
     `P-critical` or `env-core` since M10.2b2's record is sorted the same way, and `CHANGELOG.md`'s known gaps
     list no flattering-side issue as unwarned. Each archive's smoke test reads a log with no
     design file. A fit or residual of a flight that meets a condition on ADR-163 §4's list
     carries its warning.

2. **The order.** The two clauses that are M10.2's own come first, since they are code a later
   increment's pages and flyers will meet. The sort comes before the warnings it asks for, and
   both before the changelog that lists them. The guide comes before the README and the
   changelog that link it. The flyers start from files built at the release's version, so their
   pass follows the version. The checklist is last, and it reads again whatever was opened in
   between.

3. **M10.2b1 is met with this record.** `hpr::compare` flies a launch, sets a log beside the
   flight and keeps that flight's warnings, and `hpr compare` prints them and holds them in its
   JSON as `issues`. Two things about it are choices:

   - **The warnings are those of the flight the residuals are against.** With `--plot` under
     the launch day's conditions the figure also draws the flight as designed. That flight's
     warnings can differ, where its top Mach number or its wind falls on the other side of a
     warning's condition, and the command doesn't print them. `hpr mc` makes the same choice
     for its nominal flight. The comparison's page says so and points at `hpr sim`.
   - **A logged apogee is held to the tenth the page prints,** where the simulated flight's
     gets a meter. The simulated apogee comes out of an integration that can differ in its last
     digits from one platform to the next. A reading is arithmetic on the file's own whole feet.

   Python has no comparison of a log with a simulation, so nothing there changes; its fit
   already carries the warnings.

4. **M10.2b2's population.** The 316 issues open with the `env-core` label on December 8, 2026,
   by number (`gh issue list --state open --label env-core --limit 500`):

   8, 18, 64, 67, 68, 69, 70, 72, 73, 87, 104, 106, 120, 121, 172, 179, 213, 219, 222, 228, 234,
   312, 325, 326, 337, 354, 358, 359, 360, 361, 362, 363, 364, 367, 369, 417, 479, 484, 492, 507,
   538, 544, 559, 560, 563, 585, 591, 595, 603, 604, 611, 614, 616, 618, 619, 622, 629, 633, 635,
   638, 647, 651, 665, 666, 667, 668, 670, 672, 673, 674, 675, 676, 678, 679, 680, 681, 692, 701,
   703, 705, 706, 708, 709, 710, 715, 717, 724, 725, 730, 731, 733, 741, 746, 752, 755, 756, 759,
   761, 762, 767, 771, 773, 774, 779, 780, 781, 782, 787, 788, 789, 797, 804, 805, 810, 822, 828,
   829, 841, 853, 855, 858, 859, 860, 862, 863, 864, 866, 867, 868, 869, 870, 871, 872, 874, 875,
   876, 877, 879, 890, 910, 912, 913, 914, 915, 916, 936, 949, 950, 951, 954, 958, 961, 968, 981,
   994, 995, 999, 1008, 1011, 1019, 1020, 1033, 1037, 1038, 1041, 1051, 1052, 1056, 1062, 1067,
   1070, 1071, 1073, 1074, 1090, 1091, 1103, 1108, 1116, 1121, 1122, 1127, 1150, 1155, 1162, 1165,
   1180, 1188, 1195, 1196, 1201, 1202, 1219, 1220, 1221, 1223, 1226, 1231, 1236, 1239, 1240, 1247,
   1248, 1249, 1251, 1253, 1255, 1262, 1263, 1264, 1270, 1272, 1274, 1281, 1288, 1297, 1299, 1301,
   1308, 1311, 1314, 1324, 1327, 1332, 1339, 1340, 1344, 1345, 1346, 1347, 1348, 1349, 1350, 1352,
   1353, 1354, 1355, 1356, 1366, 1376, 1381, 1403, 1406, 1409, 1410, 1412, 1424, 1429, 1430, 1431,
   1432, 1436, 1437, 1474, 1479, 1486, 1494, 1496, 1499, 1502, 1513, 1514, 1521, 1535, 1538, 1540,
   1542, 1545, 1549, 1551, 1552, 1554, 1557, 1565, 1572, 1582, 1597, 1608, 1626, 1627, 1639, 1651,
   1652, 1653, 1654, 1672, 1694, 1707, 1710, 1721, 1723, 1726, 1727, 1743, 1746, 1747, 1748, 1752,
   1754, 1755, 1760, 1763, 1765, 1767, 1769, 1770, 1774, 1777, 1779, 1781, 1782, 1786, 1788, 1790,
   1791, 1794

**Alternatives considered.**

- **One increment for the sort and its warnings.** Rejected: how many warnings the sort asks for
  isn't known until the issues are read. Release 0.1's sort found fifteen with no warning, eight
  flattering or mixed and seven of unknown sign, and they took four increments.
- **The sort inside this record.** Rejected: a sort of 316 issues needs its own audit, and this
  record would wait on it while two clauses that are plain code stayed unmet.
- **Warnings on the comparison from both flights a figure draws.** Rejected for now: each
  warning's sentence gives its own flight's Mach number, so two flights' warnings in one list
  would need telling apart in the text and in the JSON. The page states the limit instead.
- **The version first.** Rejected: the changelog's known gaps come from the sort, and a
  workspace at 0.2.0 with 0.1.0's notes would fail the changelog's own check.

**Consequences.** The queue keeps one line for M10.2. The roadmap names each increment and
points here for its *done when*, as it does for M10.2a's. M10.2b3 may split once more, by its
own clause. How long the release takes now turns on what the sort finds. Publishing and the tag
stay the maintainer's.
