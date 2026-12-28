# ADR-474: Room after a slanted letter, and a page check that jumps, opens every zoom and reads cut boxes (2026-12-24)

- **Status:** accepted; amends [ADR-264][adr-264] decision 2 (the build now adds space to math-core's MathML) and decision 4 (the page check reads a letter's ink inside a formula), [ADR-345][adr-345] (the menu bar's place after a jump is decided here) and [ADR-394][adr-394] decision 6 (every figure's zoom is opened, not only a shrunk one's); closes [#892][i892], [#1416][i1416], [#541][i541] and [#544][i544]
- **Summary:** In the site's equations a superscript sat on the arm of the letter before it, and an inline *V* ran into the next word: Chrome leaves out the room the math font asks for after a slanted letter. The build now adds it, except in Firefox, which adds the room itself. The page check reads four faults it missed, at every width: a letter drawn over its superscript or past an inline formula's end, a menu bar left mid-window by one long scroll, a zoom that doesn't cover the window, and a box with no text cut by the box around it. After a jump up the page the menu bar is at the window's top or out of sight.

[adr-264]: 0264-typeset-equations.md
[adr-345]: 0345-the-restyle-s-acceptance-pass-and-its-fixes.md
[adr-394]: 0394-a-figures-zoom-shows-it-as-drawn.md
[i541]: https://github.com/nrdptel/fusionspace-eridanus/issues/541
[i544]: https://github.com/nrdptel/fusionspace-eridanus/issues/544
[i892]: https://github.com/nrdptel/fusionspace-eridanus/issues/892
[i1416]: https://github.com/nrdptel/fusionspace-eridanus/issues/1416
[ot-math]: https://learn.microsoft.com/en-us/typography/opentype/spec/math
[mathml-core]: https://www.w3.org/TR/mathml-core/

**Context.** Four issues about how a page looks were open, each asking the page check to catch the fault.

- **Letters in equations (#892).** An italic letter's ink can lean past the width the font gives it.
  The site's math font lists how much room each needs, its *italics correction*: 0.214 em for
  *V*, 0.148 for *T*, 0.106 for *N*. The issue suspected that cutting the font down to the site's
  characters had dropped the table. It hadn't: the file served has the table, with 406 corrections.
  Chrome doesn't apply it to a letter. There the 2 of `$V^2$` started inside the *V*'s ink, and an
  inline `$V$` ran into the space before the next word.
- **The menu bar (#1416).** On a scroll up, mdBook's script parks a hidden bar 50 px plus its own
  height above where the page just was, so that slow scrolling meets it. One long step up put that
  place inside the window, over the text. [ADR-345][adr-345]'s rule, which holds a bar that isn't
  stuck at the page's top, already ends that. But no check made the jump, and nobody had decided
  whether a jump should show the bar.
- **A figure's zoom (#541).** [ADR-394][adr-394] made the zoom open over the window. The page check
  opened only figures shown smaller than drawn, wherever they stood on the page, and passed a zoom that
  lay inside the window without covering it.
- **A box cut off (#544).** Each part of a page clips what reaches more than 8 px past it. The check
  looked for cut text only, so a figure or a table's rule cut there would have passed.

**Decision.**

1. **The build adds the room.** `xtask/src/site/italics.rs` puts an `<mspace>` as wide as the font's
   correction before a letter's superscript, and after a letter that something upright follows:
   an operator, a bracket, a name, or the formula's end. A subscript stays where it was, under the
   letter, and a slanted letter after another gets nothing, as both lean the same way. That is the
   OpenType specification's rule ([the `MATH` table][ot-math]). [MathML Core][mathml-core] asks a browser
   for the same room (sections 3.3.1.2 and 3.4.1.3), so one that follows it would add the room twice.
   Firefox follows it, so there the stylesheet takes the build's spaces out by their class. The room before a
   superscript goes in a row with the superscript, never with its letter: with the letter in a row
   of its own, Firefox moved the subscript out from under it.
2. **The corrections come from the font file itself,** compiled into the build, so a new font can't
   leave an old table behind. `brotli-decompressor` unpacks the WOFF2 file, and the build reads the three
   tables it needs itself. Corrections of 0.028 em or less are left out. This font sets
   each serif italic letter's correction 0.028 em past its ink, so those keep their ink inside their own
   width. Some of its script capitals reach further than their corrections; the guide uses none, and the page
   check would fail one that touched its superscript.
3. **The page check measures the drawn ink:** it draws a letter 400 px large in the site's font and finds
   the edges of its pixels. It fails a superscript that starts inside the ink of its letter, and an inline formula whose
   last letters pass the end of its box. It holds the ink to the formula's box, not to the next word,
   so the whole space between them is kept. A superscript whose own ink starts left of its box, a slanted
   *p*, say, is read from the box. The browser's own text measurement won't do: on Linux, asked at 1,000 px,
   it put a *d*'s ink over 0.01 em past the letter's width, though the font ends that ink 0.004 em inside.
4. **After a jump up, the menu bar is stuck to the window's top or out of the window, never
   between.** mdBook's script picks which: a jump past the place where the bar was last parked or hidden shows it,
   and a shorter one leaves it out until the next scroll up. Both are kept, because the page's scroll padding
   lands a heading below where a stuck bar ends. On each page long enough, the page check scrolls down in one
   step, then up by the length that would park the bar in the middle of the window, up again and down a little.
   It fails a bar found inside the window anywhere but at its top.
5. **Every figure's zoom is opened with its figure in the middle of the window,** as a reader who taps
   it has it. The zoom must cover the window's four corners and its middle, alone or with its bar.
   The check now runs Chrome with scrollbars that take 15 px of the window on every machine, as on Linux and
   Windows. A Mac draws them over the page, so there the check missed a page laid out for the wider window.
6. **Boxes are read for cuts too, not only text.** A box is read against every part of the page that
   clips what passes its edge. One that paints something (a border, a fill or a picture) is read
   against any box around it that hides what reaches past, unless that box scrolls. The issue asked
   for the first; the second passed on every page as it stood, so nothing was in the way.

**What was considered and not done.**

- **A fixed gap from the stylesheet,** the same before every superscript. It would push apart the
  letters that don't lean, *x* and most Greek, or be too small for *V*.
- **A table of corrections in the source,** written by a script. It could fall behind the font.
- **A crate that reads fonts,** `ttf-parser`. Its author no longer maintains it, and the dependency check
  refuses such a crate ([RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192)).
- **The room in a row with the letter,** for every browser. It doubled the room in Firefox.
- **Always showing the bar after a jump, or always hiding it.** Either would need a script of the
  site's own in place of mdBook's, for a difference that covers no heading.

**How far to trust it.** The page check runs in Chrome only. A test page in the site's font was looked at by
hand in two more browsers on December 27, 2026: *V*, *V*², *V* with both scripts, and *V* = 1.
WebKit 27.2, Safari's engine, leaves out the room as Chrome does, and draws the build's spaces as Chrome does.
Firefox 157 adds the room itself: with the build's spaces the room came out twice, and with them taken out Firefox
draws those four as it did before the build added any. A letter alone in a script or in half a fraction still gets a row of its own there,
and can move a little for it. Nothing in the build repeats that look. If Chrome or Safari starts to add the
room itself, the spaces have to be taken out there too. For Chrome the page check would say so, as it holds two
formulas without the spaces that must be found at fault; for Safari no check would. A formula grows by the room it's given, and one
that then doesn't fit its column fails the page check as before.

**Consequences.** In Chrome and Safari a formula is up to 0.26 em wider for each leaning letter. A new
font for the equations changes the spacing by itself. A page that jumps, zooms or clips wrongly
fails the build at the width where it does.
