# ADR-405: M10.2a in seven: the release's issues, one increment each (2026-12-05)

- **Status:** accepted; splits [M10.2a][m10-2a] ([ADR-395][adr-395] decision 1) into M10.2a1 to M10.2a7, each with its own *done when*, M10.2a's *done when* whole across the seven; keeps ADR-395's way out for the first nine issues and [ADR-399][adr-399]'s for #438
- **Summary:** M10.2a fixes ten open issues before release 0.2. On December 5, 2026, when its work began, all ten were open, and each asks for its own fix and its own tests: no session can close them all. They are split into seven increments, one issue or one kind of issue each, in the order a user would meet the harm: files that crash or stall `hpr` first, then the readings that err on the flattering side, then the site's checks, and Intel Macs last, as ADR-399 has it.

[m10-2a]: ../decisions-and-roadmap.md#m10-2a
[adr-395]: 0395-m10-2-in-two-the-releases-issues-then-the-release.md
[adr-399]: 0399-intel-macs-may-wait-for-a-later-release.md
[adr-257]: 0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
[m10-2b]: ../decisions-and-roadmap.md#m10-2b
[i438]: https://github.com/nrdptel/fusionspace-eridanus/issues/438
[i462]: https://github.com/nrdptel/fusionspace-eridanus/issues/462
[i504]: https://github.com/nrdptel/fusionspace-eridanus/issues/504
[i695]: https://github.com/nrdptel/fusionspace-eridanus/issues/695
[i1055]: https://github.com/nrdptel/fusionspace-eridanus/issues/1055
[i1061]: https://github.com/nrdptel/fusionspace-eridanus/issues/1061
[i1199]: https://github.com/nrdptel/fusionspace-eridanus/issues/1199
[i1234]: https://github.com/nrdptel/fusionspace-eridanus/issues/1234
[i1237]: https://github.com/nrdptel/fusionspace-eridanus/issues/1237
[i1441]: https://github.com/nrdptel/fusionspace-eridanus/issues/1441

**Context.** [ADR-395][adr-395] made M10.2a the ten issues release 0.2 must fix first. Its
*done when* is that each is closed by a merged fix that meets the issue's own *done when*. When
M10.2a's work began on December 5, 2026, all ten were open. Their *done whens* ask for different
work in different parts of the code:

| issue | what it asks for | where |
|---|---|---|
| [#1234][i1234] | four bounds on hostile inputs, each refused and tested, with mutation tests | the workbook reader, the delay reader, fins, clusters |
| [#1237][i1237] | a motor's ignition chain resolved in linear time, a component limit, one pass for automatic radii, with mutation tests | the design's configurations and layout, the `.ork` reader |
| [#1441][i1441] | the boost cut's test rewritten to the clean log's sample, its sweep run longer and harder | the flight analyzer |
| [#1199][i1199] | `hpr sim` and `hpr mc` taking the field's temperature | the command line, the atmosphere |
| [#1055][i1055], [#1061][i1061] | the apogee, top speed and descent rate intervals passing [ADR-257][adr-257]'s calibration test in each air band | the intervals and their report |
| [#695][i695], [#462][i462], [#504][i504] | the site's layout and responsiveness checks giving one verdict on any runner | the site checks |
| [#438][i438] | Intel Macs in CI and the release | CI and the release |

Each is a session's work or more, so M10.2a is split. ADR-395's way out stays: when one of the
first nine can't be fixed before the release, an ADR gives the measurement and the reason, the
issue stays open, and [M10.2b][m10-2b], the release itself, lists it among the CHANGELOG's known gaps. For #438,
[ADR-399][adr-399] gives one session once it is the last open, and then 0.2 ships five platforms.

**Decision.**

1. **Seven increments, in this order.** M10.2a is met when all seven are. Each *done when*
   fails on the tree as it stands before its increment, since each issue it names is open.

   - **M10.2a1, four hostile inputs.** *Done when:* [#1234][i1234] is closed by a merged fix
     that meets its *done when*: the workbook's nesting counted before a part is parsed, the delay
     reader's warnings bounded, a freeform fin's points limited in the design and in the `.ork`
     reader, a cluster's tubes and a part's copies limited, each refused and tested, and a
     mutation that removes each bound failing its test.
   - **M10.2a2, two hostile designs.** *Done when:* [#1237][i1237] is closed by a merged fix
     that meets its *done when*, the limits, the refusals and the mutation tests it lists.
   - **M10.2a3, the top speed from bad samples.** *Done when:* [#1441][i1441] is closed by a
     merged fix that meets its *done when*.
   - **M10.2a4, the field temperature.** *Done when:* [#1199][i1199] is closed by a merged fix
     that meets its *done when*.
   - **M10.2a5, the intervals on warm days.** *Done when:* [#1055][i1055] and [#1061][i1061] are
     each closed by a merged fix that meets its *done when*.
   - **M10.2a6, the site checks on any runner.** *Done when:* [#695][i695], [#462][i462] and
     [#504][i504] are each closed by a merged fix that meets its *done when*.
   - **M10.2a7, Intel Macs.** *Done when:* [#438][i438] is closed by a merged fix that meets its
     *done when*, or ADR-399's session ends without it and an ADR records what failed.

   For M10.2a1 to M10.2a6, an issue that can't be fixed before the release meets its increment
   by ADR-395 decision 1's way out: an ADR with the measurement and the reason, and the issue
   left open for M10.2b's known gaps.

2. **The order.** The files that crash or stall `hpr` come first, since 0.2 is the release that
   reads other people's files. The readings that err on the flattering side come next, then the
   site's checks, which hold the release's gate. #438 is last, as ADR-399 requires.

**Consequences.** The queue keeps one line for M10.2. Work that closes one of these issues first,
in an issue cycle say, counts toward its increment, as ADR-395 has it. An increment that proves
bigger than a session can split again. M10.2b is unchanged.
