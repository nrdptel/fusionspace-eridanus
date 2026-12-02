# ADR-395: M10.2 in two: the release's issues, then the release (2026-11-30)

- **Status:** accepted; splits [M10.2][m10-2] into M10.2a and M10.2b, M10.2's own *done when* whole in M10.2b; M10.2a fixes ten open issues before the release, Intel Macs among them; decisions 1 and 3 amended by [ADR-399, Intel Macs may wait for a later release](0399-intel-macs-may-wait-for-a-later-release.md)
- **Summary:** A review of the open issues on November 30, 2026 asked whether to work the backlog down before release 0.2. Most of the 535 open issues don't touch what 0.2 adds, so the release doesn't wait on them. Nine do, or touch its checklist: files that crash or stall `hpr`, readings that err low on warm days, a top speed read from bad samples, and site checks that pass or fail by the runner. Neer also wants an Intel Mac download in 0.2. M10.2a fixes those ten first, and M10.2b is the release as M10.2 had it.

[m10-2]: ../decisions-and-roadmap.md#m10-2
[m10-3]: ../decisions-and-roadmap.md#m10-3
[m7-1]: ../decisions-and-roadmap.md#m7-1
[m7-2]: ../decisions-and-roadmap.md#m7-2
[m7-3]: ../decisions-and-roadmap.md#m7-3
[adr-144]: 0144-the-2026-10-03-planning-review-leaner-bookkeeping.md
[adr-162]: 0162-the-suite-and-its-releases.md
[adr-222]: 0222-six-platforms-tested-on-every-pull-request.md
[adr-393]: 0393-m0-9g4-the-digits-check-and-the-pages-in-seventeen.md
[v0-1]: https://github.com/nrdptel/fusionspace-eridanus/releases/tag/v0.1.0
[i438]: https://github.com/nrdptel/fusionspace-eridanus/issues/438
[i462]: https://github.com/nrdptel/fusionspace-eridanus/issues/462
[i504]: https://github.com/nrdptel/fusionspace-eridanus/issues/504
[i695]: https://github.com/nrdptel/fusionspace-eridanus/issues/695
[i981]: https://github.com/nrdptel/fusionspace-eridanus/issues/981
[i1052]: https://github.com/nrdptel/fusionspace-eridanus/issues/1052
[i1055]: https://github.com/nrdptel/fusionspace-eridanus/issues/1055
[i1061]: https://github.com/nrdptel/fusionspace-eridanus/issues/1061
[i1073]: https://github.com/nrdptel/fusionspace-eridanus/issues/1073
[i1199]: https://github.com/nrdptel/fusionspace-eridanus/issues/1199
[i1234]: https://github.com/nrdptel/fusionspace-eridanus/issues/1234
[i1237]: https://github.com/nrdptel/fusionspace-eridanus/issues/1237
[i1441]: https://github.com/nrdptel/fusionspace-eridanus/issues/1441
[i1651]: https://github.com/nrdptel/fusionspace-eridanus/issues/1651
[i1664]: https://github.com/nrdptel/fusionspace-eridanus/issues/1664

**Context.** On November 30, 2026, 535 issues were open: none `P-critical`, 99 `P-high` and 435
`P-low`. From November 1 to 30, 292 issues were opened and 141 closed. The ones closed were a
median of 3 days old, most of them follow-ups to recent work, and 67 of the 99 `P-high` issues
are 30 days old or more. At that pace more issues come in than go out, so working the list down
first would hold the release for months.

Most of the list isn't what 0.2 adds. 0.2 is the flight analyzer: a log read on its own
([M7.1][m7-1]), its readings and reconstruction ([M7.2][m7-2]), and the comparison and the fit
([M7.3][m7-3]). Of the `P-high` issues, 23 are labeled `A-aero`, the simulator's models, whose
accuracy is what [0.3][m10-3] is for. Another 19 are labeled `A-docs` and 16 `A-infra`. Across
every priority, 40 issues wait on samples (`needs-sample`).

Nine touch the release or its checklist:

- **Files that crash or stall `hpr`.** In [#1234][i1234], a spreadsheet log's nested parts
  overflow the stack in the log reader, and three more inputs crash or stall `hpr`. In
  [#1237][i1237], two design inputs stall it for minutes to hours. Each can come in a file
  someone is handed, and 0.2 is the release that reads other people's logs.
- **Readings that err low on warm days.** The 90% intervals of the apogee height
  ([#1055][i1055]), the top speed and the descent rate ([#1061][i1061]) pass over all the days
  they draw, but their misses gather on the coldest and warmest days. On a warm day the truth lies
  above the interval, the flattering side as [ADR-144][adr-144] §6 defines it. In
  [#1199][i1199], `hpr sim` can't take the day's field temperature, so a hot day's apogee reads
  low too.
- **A top speed read from bad samples.** In [#1441][i1441], bad readings just before ignition can
  still be read as the top speed, and the boost is cut early.
- **Site checks that pass or fail by the runner.** In [#695][i695], the layout check reads the
  sidebar as put away on a long page, as it did on `main` on November 30. In [#462][i462] and
  [#504][i504], the time the longest pages take to answer a tap passes or fails by the runner's
  speed. [ADR-162][adr-162] §2's checklist needs the gate green at the release's commit.

A tenth is a platform. [0.1][v0-1] shipped archives and wheels for three platforms, and the
release now builds five of [ADR-222][adr-222]'s six: Linux and Windows, each on x86-64 and on
64-bit ARM, and Macs with Apple silicon. Intel Macs are the sixth. Their first run failed one
optimizer test by one seed of 20 and couldn't install `cargo about` ([#438][i438]). Neer wants an
Intel Mac download in 0.2.

**Decision.**

1. **M10.2 in two.** M10.2 is met when both are.

   - **M10.2a, the release's issues.** *Done when:* each of [#1234][i1234], [#1237][i1237],
     [#1055][i1055], [#1061][i1061], [#1199][i1199], [#1441][i1441], [#695][i695],
     [#462][i462], [#504][i504] and [#438][i438] is closed by a merged fix that meets the
     issue's own *done when*. For #1234 and #1237, that is the limits, the refusals and the
     mutation tests their last sections list. If one of the first nine can't be fixed before the
     release, an ADR gives the measurement and the reason, the issue stays open, and M10.2b lists
     it in the CHANGELOG's known gaps, with ADR-162 §2's warning if it errs on the flattering
     side. #438 has no such way out (decision 3). *Amended by ADR-399:* #438 has one session once
     it is the last open, and then drops to a later release.
   - **M10.2b, the release.** *Done when:* M10.2's *done when*, whole.

2. **The rest waits.** The other open issues aren't 0.2's. These stay open, and ADR-162 §2 decides
   which of them the release lists among its known gaps: [#1073][i1073], the smoothed apogee
   outside the reading's bound, which the log's health card already marks; [#1651][i1651], a
   fitted wind a little slow; [#1664][i1664], the smoother's speed at apogee, which misses above
   its interval more often than below; and the evidence that needs real flights with an
   independent truth, [#981][i981] and [#1052][i1052].

3. **0.2 adds Intel Macs.** 0.2 ships archives and wheels for all six of ADR-222's platforms.
   [#438][i438]'s *done when* is the measure: `macos-15-intel` back in CI's and the release's
   matrices with every check green, and the docs listing the Intel Mac archive and wheel. This is
   Neer's choice for the release, so an ADR can't trade it for a known gap: if #438 can't be done,
   M10.2a is blocked until Neer decides. *Amended by ADR-399:* Neer has decided ahead of time; if
   one session doesn't close #438 once it is the last open, 0.2 ships five platforms.

**Consequences.** The queue keeps one line for M10.2, so M10.2a follows M0.9g, the last of whose
increments is M0.9g17 ([ADR-393][adr-393]). An issue it names that other work closes first counts
toward it. M10.2b can split again if a survey finds it bigger than a session, as other milestones
have. The roadmap's budget rises from 55,500 to 56,000 bytes: it had one byte to spare, and the two
increments need about 150.
