# ADR-410: The site checks on any runner: a cheaper menu tap, and a sidebar read once it settles (2026-12-07)

- **Status:** accepted; meets [M10.2a6](../decisions-and-roadmap.md#m10-2a6) ([ADR-405][adr-405]): closes [#695][i695] by a fix that meets its *done when*, and leaves [#462][i462] and [#504][i504] open by [ADR-395][adr-395] decision 1's way out, for [M10.2b][m10-2b]'s known gaps
- **Summary:** The site's checks gave verdicts that changed from run to run. The layout check sometimes read the table of contents as put away on a wide window, and the speed check's slowest tap came nearer its 200 ms bound on fast CI runners. The menu tap is made cheaper, though one fast runner still read 176 ms. The layout check waits up to 2 s for the table of contents to settle, then says what the page held; the cause wasn't found. The speed check still slows a fast runner more than its drawing needs: that stays open. The readings are CI's, not a phone's.

[adr-162]: 0162-the-suite-and-its-releases.md
[adr-232]: 0232-the-pages-vitals-measured.md
[adr-395]: 0395-m10-2-in-two-the-releases-issues-then-the-release.md
[adr-405]: 0405-m10-2a-in-seven-the-releases-issues-one-increment-each.md
[m10-2b]: ../decisions-and-roadmap.md#m10-2b
[speed]: ../writing.md#how-fast-the-pages-load
[css-ui]: https://www.w3.org/TR/css-ui-4/#content-selection
[i462]: https://github.com/nrdptel/fusionspace-eridanus/issues/462
[i504]: https://github.com/nrdptel/fusionspace-eridanus/issues/504
[i695]: https://github.com/nrdptel/fusionspace-eridanus/issues/695

**Context.** `cargo xtask site` checks every page of the built guide in headless Chrome. On CI
it runs in four site parts, `site (1/4)` to `site (4/4)`, each on its own machine (a runner):
the layout check reads every page at a quarter of its widths, the speed check a quarter of the
pages. The table of contents is the list of chapters beside the page
(mdBook calls it the sidebar); "put away" means shut and hidden. Two of the checks gave verdicts
that changed from one run to the next.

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

Two parts of the tap's work are the page's own: a press on the button could start a text
selection, which `user-select: none` stops ([CSS UI 4][css-ui]), and mdBook's click handler
forces a layout of the whole list when the table of contents comes back from `display: none` (its `book.js`).

**Decision.**

1. **The menu tap made cheaper.** The menu button takes no text selection
   (`user-select: none`). A table of contents put away stays laid out, off the window's side, and
   is hidden by `visibility` once its slide out has run: like mdBook's `display: none`, that
   keeps it out of the tab order, out of find-in-page and away from screen readers, but opening
   it doesn't lay out the whole list again.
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
   its slide, which is why decision 2 lets the slides end. This change's first CI run
   (47953281955), before the widen probe waited, failed every site part on a table of contents
   read as put away after a narrow window was widened.
4. **#462 stays open.** #462 asks for a site part slowed 12 times or more to show the longest
   pages under 160 ms. The vitals check splits the pages into its four parts by name, every
   fourth page, and the longest (the print page, aerodynamics, the decisions page, the `.ork`
   and flight-log formats) fall in parts 1 and 3. A part prints only its slowest INP, so a
   part's reading bounds every page in it. With this change's tap, every reading of parts 1 and
   3 slowed 12 times or more, in this pull request's runs to 47997187286 and in runs on its
   commit `9ea966d3` run again until a runner was fast:

   | site part | run | commit | CPU slowed (times) | its slowest INP |
   |---|---|---|---|---|
   | 1 | 47981306769 | `9ea966d3` | 14.7 | 88 ms (the decisions page) |
   | 1 | 47993656537 | `e9dd04da` | 12.6 | 96 ms (the decisions page) |
   | 3 | 47974740339 | `9ea966d3` | 13.3 | 96 ms (`voice-report.html`) |
   | 3 | 47974815039 | `9ea966d3` | 13.8 | 88 ms (`physics/magnetic.html`) |
   | 3 | 47988390044 | `d5ec081d` | 12.6 | 176 ms (`physics/aero.html`) |

   Four of the five are under 160 ms. Before the change, 4 of the 24 such readings were, and
   their median was 188 ms. The fifth is 176 ms: under the 200 ms bound, but not under 160.
   Part 3 read 96 ms at 13.3 times and 176 ms at 12.6 times, a spread the factor doesn't account
   for. Slower runners gave parts 1 and 3 between 48 and 104 ms, at 6.1 to 10.5 times. So the
   tap is cheaper, but a margin on every fast runner isn't shown. As ADR-395 decision 1 allows, #462
   stays open, and M10.2b lists it among the known gaps. Its other idea, keeping the menu bar's
   `position` the same through the tap, isn't in this change; #462 probed it only together
   with the first, on a Mac.
5. **#504 stays open.** The speed check's verdict on a page near the bound still depends on the
   runner. Setting the factor by drawing speed as well needs a phone's drawing speed, or a
   benchmark tied to one, and none is measured; lowering the factor on fast runners without it
   would flatter the site. #504 also suggests the median of more loads. The steady INP per unit
   of slowdown above says a runner's reading follows its factor, which more loads on one
   runner wouldn't change; they might steady a single reading like decision 4's 176 ms, and that stays
   open with #504. As ADR-395 decision 1 allows, #504 stays open and M10.2b lists it among the
   known gaps. Neither #462 nor #504 is a physics or safety output, so [ADR-162][adr-162] §2's
   warning, for a gap that errs on the flattering side, doesn't apply.

**Consequences.** A table of contents put away is laid out while it is hidden, once per page.
Widening a window now slides the table of contents in over 240 ms, where it used to appear at
once. A page whose script shows the table of contents more than 2 s after its load still fails.
M10.2a7, Intel Macs, is next.

**Amended 2026-12-30: the inputs have a slowdown of their own.** [ADR-482](0482-the-taps-are-slowed-by-how-fast-a-machine-draws.md)
takes up [#504][i504] without a phone's drawing speed: each machine times the taps nearer to 15 times, the most
a CI runner had been slowed, by as much as CI's runners' drawing was measured to need. Decision 5's two reasons still
hold: the factor isn't lowered anywhere, and more loads aren't the fix.
