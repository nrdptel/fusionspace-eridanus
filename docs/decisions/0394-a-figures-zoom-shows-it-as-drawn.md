# ADR-394: A figure's zoom shows it as drawn, and the page says it opens (2026-11-30)

- **Status:** accepted; amends [ADR-219][adr-219] decisions 1 and 2 (a figure wider than its column still shrinks to fit, and its zoom now shows it as drawn in a box that scrolls, where mdBook's own showed it "up to the window's"; the page check opens every such figure); closes [#1698][i1698]; lands in [M0.9g4][m0-9g4]'s pull request, whose look at the pages found it
- **Summary:** On a phone a figure wider than the window was shrunk to the column, and mdBook's zoom showed it barely larger: words drawn at 12 px read at about 4 to 5 px, opened or not. Under 620 px the zoom also opened at the top of the page, not over the window. A figure's zoom now shows it as drawn, in a box over the window that scrolls to every edge of it. A shrunk figure says so under it, and an open one has a bar that says how to close it and, when the figure doesn't fit under it, that it scrolls. The page check opens each shrunk figure at every width, with the sidebar shut and open, and fails a zoom that falls short in a way decision 6 lists.

[adr-219]: 0219-figures-at-their-size-and-us-units-on-the-guides.md
[adr-282]: 0282-the-project-tests-each-ui-milestone-itself.md
[m0-9g4]: ../decisions-and-roadmap.md#m0-9g4
[i1698]: https://github.com/nrdptel/fusionspace-eridanus/issues/1698
[i1697]: https://github.com/nrdptel/fusionspace-eridanus/issues/1697

**Context.** [ADR-219][adr-219] decision 1 shows a figure at its size wherever the window holds
it. In a narrower window the figure shrinks to its column, and mdBook's zoom, a checkbox in the
figure's label, was to show it "over the page at its size, up to the window's". That was written
for a window a little narrower than a figure. The guides have eight figures wider than a phone's
column, on seven pages, as the page check listed them when it first ran with decision 6's rule.
They are drawn 720 to 960 px wide, with their smallest words at 11 or 12 px. In a 320 px window
the column is 288 px wide, so those words read at 3.6 to 4.8 px. mdBook's zoom holds its copy to
the window less 10 px, so opened, the copy was 310 px wide and its words barely larger.

[M0.9g4][m0-9g4]'s look at its changed pages ([ADR-282][adr-282]) failed one capture for this: the
flight drawing on How a flight is simulated at 320 px, whose seven numbered events can't be read
([#1698][i1698]). Building the fix found a second fault. Under 620 px the product system's theme
draws the page on a layer of its own (`will-change: transform` on mdBook's `.page-wrapper`), so
that moving the page aside for the sidebar costs no redraw. A box with that property is what a
fixed box inside it is placed in. So on a phone mdBook's zoom opened at the top of the page, one
window tall, wherever its figure was. With mdBook's rules put back on the plot of the command line
page, which is far down that page, the zoom's box lay 53,942 px above a 320 px window's top: a tap
on the plot showed nothing. That figure was read once in a browser while this was built, and no
test keeps it. What keeps the fault out from now on is decision 2's rule. Decision 6's check
fails a zoom that reaches past the window, and no canary puts the layer back to see it fail
([#1697][i1697] asks for one). The flight drawing is near the top of its page and the look's window
was 1,400 px tall, which is why the look saw its zoom at all.

**Decision.**

1. **The zoom shows a figure as drawn.** The theme (`theme/hpr.css`) takes mdBook's limits off the
   zoom's copy, so the copy has the size it was drawn at, and makes the zoom's box scroll both
   ways. The copy starts at the box's top left corner, so every edge can be reached, and is
   centered when the box holds all of it. The box fills the window by percentages, which leave out
   the window's own scrollbar. An 820 px drawing on a 320 px phone opens with its words at 12 px,
   and the reader scrolls to the rest. A figure that fits under decision 4's bar opens whole.
2. **The zoom opens over the window at every width.** While a figure is open, the page gives up
   the layer the theme draws it on under 620 px, and the `transform` by which mdBook moves it
   aside for an open sidebar there, at once and with no slide; the sidebar stays under the zoom.
3. **A shrunk figure says so.** A figure shown smaller than drawn has a line under it: "Shrunk
   to fit. Tap or click the figure to open it at full size." The theme's script
   (`theme/hpr.js`) marks such a figure, since only a script can compare the width an image was
   drawn at with the width it is shown at, and the stylesheet draws the words. They are part of
   the figure's label, so a tap on them opens it too. Paper doesn't print them.
4. **An open figure has a bar.** A window's edges cut an open figure larger than the window, and
   that mustn't read as a page cut off. A bar across the window's top says "Scroll to see it
   all. Tap or click it to close." For a figure that fits under the bar it says "Tap or click
   the figure to close it." The zoom's box starts under the bar, so the bar covers none of the
   figure. The bar is two lines tall, and paper doesn't print it.
5. **The keyboard moves an open figure.** The zoom's checkbox takes the keyboard's focus, as in
   mdBook, and a tap or click that opens a figure gives it the focus too. While its figure is
   open the arrow keys move the figure 40 px, Page Up and Page Down move it most of a window,
   and Escape closes it. A key the open figure takes goes no further, even when the figure has
   nowhere left to move: mdBook's own script turns the page on the left and right arrows. Space
   opens and closes it, as before.
6. **The page check opens every shrunk figure**, at every width from 320 to 1,920 px. It fails a
   figure whose zoom shows it narrower than drawn, reaches past the window, starts its copy past
   the box's top left corner or doesn't scroll to the rest, has something over that corner, lets
   the right arrow through to the page or isn't moved by it, or has no `::after` with content on
   its label, the words under the figure that say it opens (it reads that there are words, not
   what they say, nor the bar's). It then opens the sidebar over the open figure and fails a
   zoom that then reaches past the window or has its corner covered. Seven canaries, pages built
   to fail, each the check's ordinary figure with one of those undone, must fail at every width,
   and the ordinary figure must pass. No canary
   of its own holds a copy that starts at the corner but doesn't scroll, or a copy wider than
   its box that the right arrow doesn't move, and a canary is told from the others by the kind
   of its failure, not the reason ([#1697][i1697]). The
   check draws a part of a page that is off screen with the containment the browser keeps for it
   on screen; it now follows a page that gives that up while a figure inside is open, as the
   theme's parts do.

**What was considered and not done.** A second drawing of each figure for a narrow column: eight
figures to draw and keep twice, and the command line page's plot comes from `hpr sim --plot` at
one size. Showing a figure at its size in the
page, in a box that scrolls sideways: the reader would meet a figure cut at the column's edge
before knowing it scrolls, and would lose the whole drawing at a glance. The product system's
`web.md` (*Accessibility*) keeps a page free of sideways scrolling at 320 px "except data tables
and charts in their own scrolling region"; the zoom is that region, opened on purpose.

**The acceptance tasks** ([ADR-282][adr-282]), for this change: on a 320 px phone, in each theme,
a reader meets the flight drawing, sees that it opens, opens it, reads its seven events by
scrolling, and closes it; at 720 px the same; at 1,280 px the drawing is shown as drawn, with no
line under it, and opens whole. The command line page's plot, 960 px wide and 2,004 px tall,
opens at 320 px and scrolls both ways.

**Consequences.** Eight figures can be read on a phone, one tap away. The line under a shrunk
figure needs scripts; without them the figure still opens and scrolls, and a pointer's cursor over
it is the only sign. The words under a figure and in the bar are drawn by the stylesheet, so the site's
search doesn't find them, and they are English wherever the page is read. A screen reader gets a
figure's content from its alternative text, as before. A browser's own pinch zoom still works on
the page and on an open figure.
