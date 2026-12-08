# ADR-410: The site checks on any runner: a cheaper menu tap, and a sidebar read once it settles (2026-12-07)

- **Status:** accepted; meets [M10.2a6](../decisions-and-roadmap.md#m10-2a6) ([ADR-405][adr-405]): closes [#695][i695] and [#462][i462] by fixes that meet their *done whens*, and leaves [#504][i504] open by [ADR-395][adr-395] decision 1's way out, for [M10.2b][m10-2b]'s known gaps
- **Summary:** The site's checks gave different verdicts on different machines in two ways. The layout check now and then read the table of contents as put away on a wide window, and the speed check's slowest tap on the longest pages came near its 200 ms bound, closer on a fast CI runner than on a slow one. The tap is made cheaper: the menu button takes no text selection, and a table of contents put away stays laid out, hidden. The layout check lets the table of contents' slide end and waits up to 2 s for one the page shows late; why it was read put away wasn't found, and the check now says what the page held when it is. `hpr.js` also opens the table of contents of a window that grew to 720 px while its page loaded. The speed check still slows a fast runner more than its drawing needs; with no measure of a phone's drawing speed, that stays open. The evidence is CI's readings below, none of them from a phone.

[adr-162]: 0162-the-suite-and-its-releases.md
[adr-232]: 0232-the-pages-vitals-measured.md
[adr-395]: 0395-m10-2-in-two-the-releases-issues-then-the-release.md
[adr-405]: 0405-m10-2a-in-seven-the-releases-issues-one-increment-each.md
[m10-2b]: ../decisions-and-roadmap.md#m10-2b
[speed]: ../writing.md#how-fast-the-pages-load
[i462]: https://github.com/nrdptel/fusionspace-eridanus/issues/462
[i504]: https://github.com/nrdptel/fusionspace-eridanus/issues/504
[i695]: https://github.com/nrdptel/fusionspace-eridanus/issues/695

**Context.** `cargo xtask site` checks every page of the built guide in headless Chrome. On CI
it runs in four site parts, `site (1/4)` to `site (4/4)`, each on its own machine (a runner)
with a quarter of the pages. The table of contents is the list of chapters beside the page
(mdBook calls it the sidebar); "put away" means shut and hidden. Two of the checks gave a
verdict that depended on the machine.

- **The table of contents read as put away (#695).** From 720 px wide the table of contents is
  open on a first visit. Now and then the layout check read it as put away on a wide window:
  #695 records it at widths from 760 to 1,920 px, on long pages and short ones, in local runs
  and on CI (most lately `physics/moving-mass.html` at 1,880 px, in main's run 47941690187 on
  December 7, 2026). Two earlier looks found no part of the check that stores "put away", and
  none found the cause.
- **The menu tap's speed (#462, #504).** The speed check ([ADR-232][adr-232]; [how fast the
  pages load][speed]) slows Chrome's CPU so the machine stands in for a mid-tier phone, by a
  factor taken from the machine's JavaScript benchmark (its BenchmarkIndex), then times the
  reader's first taps. Interaction to Next Paint (INP), how long the page takes to answer the
  slowest of them, must stay at or under 200 ms. On the longest pages the slowest is the tap
  that opens the menu. CI's site parts in 80 runs from December 5 to 7, 2026, on main and on
  pull requests, gave 282 readings of a part's slowest INP
  (`scripts/site-vitals-by-runner.py --from 47546677603 --to 47941690187` prints them). 38
  parts gave none, since the check prints its reading only when every page passes: 34 were
  cancelled first, two failed the layout check, and two failed on the print page's LCP (2.51 and
  2.52 s, over 2.5 s), with no INP over its bound:

  | CPU slowed (times) | parts | median of the slowest INP | most | median INP per unit of slowdown |
  |---|---|---|---|---|
  | under 7 | 94 | 88 ms | 128 ms | 13.0 ms |
  | 7 to 9 | 50 | 104 ms | 152 ms | 12.7 ms |
  | 9 to 11 | 73 | 120 ms | 200 ms | 12.4 ms |
  | 11 to 13 | 39 | 128 ms | 200 ms | 11.5 ms |
  | 13 or more | 26 | 160 ms | 200 ms | 11.5 ms |

  The slowest INP grows with the factor, and the INP per unit of slowdown stays between 11.5 and
  13.0 ms in every band, while the benchmark that sets the factor ran from 1,796 to 4,100. So the
  tap's own cost, before the slowdown, is about the same on every runner, and a fast runner is
  slowed more than its drawing needs: a page near the bound passes on a slow runner and fails on
  a fast one.

Reading mdBook's script and a trace of the tap in Chrome's DevTools put most of the tap's work
in four places: the page's text selection, moved by the press on the button; the layout of the
whole list that mdBook's click handler forces when the table of contents comes back from
`display: none`; the paint step's walk of the page; and, on a page with many links, a pass that
Chrome's link prediction makes over every link.

**Decision.**

1. **The menu tap made cheaper.** The menu button takes no text selection
   (`user-select: none`). A table of contents put away stays laid out, off the window's side, and
   is hidden by `visibility` once its slide out has run: like mdBook's `display: none`, that
   keeps it out of the tab order, out of find-in-page and away from screen readers, but opening
   it doesn't lay out the whole list again. The link prediction's pass stays: it is the
   browser's own work, not the page's.
2. **The table of contents read once it settles (#695).** From 720 px, before it first reads a
   page and after it widens a narrow one, the layout check lets the table of contents' slides
   end, then reads it again until it is shown, for at most 2 s. One still put away fails as
   before, and the note says whether its box is ticked, what mdBook stored, what mdBook's first
   script chose and what the width query answers then, so the next such reading can name its
   cause. Two canaries pin the wait: one that shows its table of contents 600 ms after the load
   (from 720 px) must pass, and failed with the wait set to 0; one that shows it 10 s after the
   load must fail. The 2 s is a bound, not a measurement: well past the 240 ms slide, and short
   enough that a table of contents that late still fails.
3. **A window that grew while the page loaded.** `hpr.js` now runs its width rule once when it
   starts, as well as on each change of width: on a window 720 px wide or more, a table of
   contents that mdBook's first script left shut opens, unless the reader put it away before
   (mdBook stored `hidden`). Before, it stayed shut until the width changed again. It opens with
   its slide, which is why decision 2 lets the slides end: the first full gate on this change
   read one mid-slide, on `format/ork.html` at 960 px.
4. **#462's bar.** #462 asks for a site part slowed 12 times or more to show the longest pages
   under 160 ms. The vitals check splits the pages into its four parts by name, every fourth
   page, and the longest (the print page, aerodynamics, the decisions page, the `.ork` and
   flight-log formats) fall in parts 1 and 3. A part prints only its slowest INP, so a part's
   reading bounds every page in it. On CI, at this change's tap (December 8, 2026, the site
   parts of runs on this change's commit `9ea966d3`, run again until a runner was fast):

   | site part | run | CPU slowed (times) | its slowest INP |
   |---|---|---|---|
   | 1 | 47981306769 | 14.7 | 88 ms (the decisions page) |
   | 3 | 47974740339 | 13.3 | 96 ms (`voice-report.html`) |
   | 3 | 47974815039 | 13.8 | 88 ms (`physics/magnetic.html`) |

   Each is under 160 ms, where the readings before the change gave a median of 160 ms at 13
   times or more. Slower runners gave parts 1 and 3 between 48 and 104 ms, at 6.1 to 11.3
   times. #462 closes.
5. **#504 stays open.** The speed check's verdict on a page near the bound still depends on the
   runner. Setting the factor by drawing speed as well needs a phone's drawing speed, or a
   benchmark tied to one, and none is measured; lowering the factor on fast runners without it
   would flatter the site. #504 also suggests the median of more loads: the steady INP per unit
   of slowdown above says the spread follows the runner's speed, which more loads on the same
   runner wouldn't remove. As ADR-395 decision 1 allows, #504 stays open and M10.2b lists it
   among the known gaps. It is no physics or safety output, so [ADR-162][adr-162] §2's warning, for a
   gap that errs on the flattering side, doesn't apply.

**Consequences.** A table of contents put away is laid out while it is hidden, once per page.
Widening a window now slides the table of contents in over 240 ms, where it used to appear at
once. A page whose script shows the table of contents more than 2 s after its load still fails.
M10.2a7, Intel Macs, is next.
