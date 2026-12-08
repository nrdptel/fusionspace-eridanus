# ADR-410: The site checks on any runner: a cheaper menu tap, and a sidebar read once it settles (2026-12-07)

- **Status:** accepted; meets [M10.2a6](../decisions-and-roadmap.md#m10-2a6) ([ADR-405][adr-405]): closes [#695][i695] and [#462][i462] by fixes that meet their *done whens*, and leaves [#504][i504] open by [ADR-395][adr-395] decision 1's way out, for [M10.2b][m10-2b]'s known gaps
- **Summary:** The site's checks gave different verdicts on different machines in two ways. The layout check sometimes read the table of contents as put away on a wide window, and the speed check's slowest tap on the longest pages crossed its 200 ms bound on CI's fastest machines only. The tap is made cheaper: the menu button takes no text selection, and a table of contents put away stays laid out, hidden. The layout check finishes the table of contents' slide and waits up to 2 s for one the page shows late. The speed check still slows a fast machine more than its drawing needs; with no measure of a phone's drawing speed, that stays open.

[adr-232]: 0232-the-pages-vitals-measured.md
[adr-395]: 0395-m10-2-in-two-the-releases-issues-then-the-release.md
[adr-405]: 0405-m10-2a-in-seven-the-releases-issues-one-increment-each.md
[m10-2b]: ../decisions-and-roadmap.md#m10-2b
[i462]: https://github.com/nrdptel/fusionspace-eridanus/issues/462
[i504]: https://github.com/nrdptel/fusionspace-eridanus/issues/504
[i695]: https://github.com/nrdptel/fusionspace-eridanus/issues/695

**Context.** `cargo xtask site` checks every page of the built guide in headless Chrome. Two of
its checks gave a verdict that depended on the machine.

- **The table of contents read as put away (#695).** From 720 px wide the table of contents is
  open on a first visit. Now and then the layout check read it as put away on a wide window
  (1,360 to 1,880 px) on a long page: in about one full local run in four, and on CI on December
  7, 2026 (`physics/moving-mass.html` at 1,880 px, main's run 47941690187). The same commit then
  passed. Two earlier looks found no part of the check that stores "put away".
- **The menu tap's speed (#462, #504).** The speed check ([ADR-232][adr-232]) slows Chrome's
  CPU so the machine stands in for a mid-tier phone, by a factor taken from the machine's
  JavaScript benchmark, then times the reader's first taps. INP, the slowest of them, must stay
  at or under 200 ms. On the longest pages the slowest is the tap that opens the menu. CI's
  site parts from 80 runs (December 5 to 7, 2026) gave 253 readings of each part's slowest INP:

  | CPU slowed | parts | median of the slowest INP | most |
  |---|---|---|---|
  | under 7 times | 83 | 88 ms | 128 ms |
  | 7 to 9 | 48 | 104 ms | 152 ms |
  | 9 to 11 | 66 | 120 ms | 200 ms |
  | 11 to 13 | 36 | 128 ms | 192 ms |
  | 13 or more | 20 | 168 ms | 200 ms |

  The slowest INP grows with the factor: in every band, the median of a part's slowest INP over
  its factor is 11 to 13 ms. So the tap's own cost, before the slowdown, is about the same on
  every runner, while the benchmark that sets the factor ran from 1,796 to 4,100. A fast runner is slowed more than
  its drawing needs, and a page near the bound passes on a slow runner and fails on a fast one.

A trace of the menu tap on a Mac, the CPU slowed 16 times, split its work on the main thread.
On the decisions page: 26 ms moving the page's text selection on the button's press; 17 ms of
layout that mdBook's click handler forces when the table of contents comes back from
`display: none`; 15 ms of the paint step's tree walk; 14 ms in one frame's intersection pass,
which Chrome's link prediction runs over the page's 2,809 links (none with that feature off).

**Decision.**

1. **The menu tap made cheaper.** The menu button takes no text selection
   (`user-select: none`). A table of contents put away stays laid out on screen, and is hidden
   by `visibility` once its slide out has run: like mdBook's `display: none`, that keeps it out
   of the tab order, out of find-in-page and away from screen readers, but opening it doesn't lay
   out the whole list again. On the Mac, the CPU slowed 16 times, the median of five loads' INP
   went from 64 to 48 ms on the voice report, 56 to 48 ms on the aerodynamics page and 72 to
   64 ms on the decisions page. The link prediction's share stays: it is the browser's own work,
   not the page's.
2. **The table of contents read once it settles (#695).** From 720 px, before it first reads a
   page and after it widens a narrow one, the layout check runs the table of contents' slides
   to their end, then reads it again until it is shown, for at most 2 s. One still put away
   fails as before, and the note now says whether its box is ticked, what mdBook stored, what
   mdBook's first script chose and what the width query answers. A new canary shows its table
   of contents 600 ms after the load at 720 px and wider: it passes with the wait, and fails
   with the wait set to 0.
3. **A window that grew while the page loaded.** `hpr.js` runs its width rule once when it
   starts, as well as on each change: a window 720 px wide or more whose table of contents
   mdBook's first script put away, with nothing stored, opens it. The first full gate on this
   change read the table of contents mid-slide on its first reading of `format/ork.html` at
   960 px. Only a table of contents put away when mdBook's first script ran, and opened by this
   rule, slides there, so in the check's frames the width query can still read under 720 px
   when that script runs: #695's open reading.
4. **#462's bar.** On CI, this change's site parts gave each part's slowest INP as 56 to 88 ms
   at slowdowns of 8.0 to 11.9 times (runs 47958570520 and 47960863335), where the readings
   above gave medians of 104 to 128 ms at those factors. #462 asks for a part slowed 12 times or
   more to show the longest pages under 160 ms. The vitals check splits the pages into four parts
   by name; the longest (the print page, aerodynamics, the decisions page, the `.ork` and
   flight-log formats) fall in parts 1 and 3. Part 4, slowed 13.6 times, gave 64 ms; parts 1
   and 3 have run at 8.6 to 10.8 times so far, at 56 to 88 ms.
5. **#504 stays open.** The speed check's verdict on a page near the bound still depends on the
   runner. Setting the factor by drawing speed as well needs a phone's drawing speed, or a
   benchmark tied to one, and none is measured; lowering the factor on fast runners without it
   would flatter the site. As ADR-395 decision 1 allows, #504 stays open and M10.2b lists it
   among the known gaps. It is no physics or safety output, so ADR-162 §2's warning doesn't
   apply. With the tap cheaper, today's longest pages pass well inside the bound on slow and fast
   runners alike; a page near the bound would still pass on one and fail on the other.

**Consequences.** A table of contents put away costs its layout while it is hidden, once per
page. Widening a window now slides the table of contents in over 240 ms, where it used to
appear at once. A page whose script shows the table of contents more than 2 s after its load
still fails. M10.2a7, Intel Macs, is next.
