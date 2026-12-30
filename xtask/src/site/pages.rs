//! The page check (M0.7a1): every page of the built guide, loaded in a real browser at every
//! window width from 320 to 1,920 px in 40 px steps, must show all of itself. Nothing may be cut
//! off by an edge, at any width a reader might use.
//!
//! At each width it fails a page on:
//!
//! - **Wider than the window.** The page scrolls sideways (`scrollWidth > clientWidth`, the
//!   body's included, which counts overflow even where `overflow-x: hidden` hides it), or any text
//!   or box reaches past the window's right or left edge outside a box that scrolls sideways. A
//!   drawer put away (a fixed box wholly off the left edge, as mdBook's sidebar is on a narrow
//!   window) is skipped with what it holds; nothing else may sit off to the left. mdBook clips
//!   its page body with `overflow-x: clip`, which hides overflow from `scrollWidth`; the walk over
//!   boxes and text catches it there too. The boxes that hold the page's `main` stand for the
//!   window: mdBook's `.content` scrolls (`overflow-y: auto`, so sideways too), and one that
//!   scrolls or clips and is wider inside than out fails, since the page then scrolls sideways
//!   inside it, or is cut. One whose overflow is visible hands what reaches past it, such as a
//!   figure wider than the column, to the box around it, which is measured in turn. Only
//!   boxes within `main`, a code block or a table's wrapper, may scroll sideways here; a table
//!   that does fails the frame check below, and a code block the code rule (ADR-345).
//! - **Text or a box cut off.** Text that a box which doesn't scroll (`overflow: hidden` or `clip`,
//!   `text-overflow: ellipsis`) cuts by more than 1 px, so part of it can never be seen. So with a
//!   box that paints something, a border, a fill or a picture, text or none; and any box at all
//!   that one with paint containment, as each part of a page has, cuts past its clip margin
//!   (#544). Boxes of 2 px or less hide what they hold on purpose, for screen readers only, and
//!   are skipped.
//! - **Text over text.** Two runs of visible text whose rectangles overlap more than 2 px sideways
//!   and more than a quarter of the shorter one's height: a label drawn over another. Two lines of
//!   a tight line height, or two runs that touch, don't count. Inside a formula, where a script
//!   sits close by design, ink is measured instead (#892), off the letter drawn large in the math font: a slanted
//!   letter's may not reach the superscript on it, nor pass the end of an inline formula's box
//!   ([`super::italics`] gives each letter its room).
//! - **A figure shown smaller than drawn** (#382). A figure's text is drawn at its size, so a
//!   figure shown smaller reads smaller: the plot's 12 px text, in its 960 px figure shown in a
//!   750 px column, read at 9.4 px. Where the box holding the page's `main` has room for a
//!   figure, up to the product system's widest content (1,120 px, `foundations.md`, *Width*), it
//!   must be shown at its size; where it hasn't, the reader must be able to open it at its size,
//!   through mdBook's zoom (a checkbox in the figure's label that shows a copy over the page).
//!   The check ticks that box at every width (#1698, ADR-394): the copy must be shown as drawn,
//!   in a box inside the window that scrolls to every edge of it from its top left corner, with
//!   nothing over that corner; the right arrow must move a copy wider than the box and go no
//!   further, since mdBook's script turns the page on it; the zoom must stay so with the sidebar
//!   opened over it, which under 620 px moves the page by a `transform`; and the label must have
//!   an `::after` with content, the words under the figure that say it opens at its size (the
//!   check reads that there are words, not what they say). Every figure's zoom, shrunk or not, is
//!   opened with the figure scrolled to the middle of the window, and must cover the window's
//!   corners and middle (#541): one placed in a box of the page opens wherever that box is.
//!   mdBook's own zoom holds the
//!   copy to the window, so an 820 px drawing's 12 px words read at under 5 px on a phone, open
//!   or not.
//!   The column runs to that width and a figure takes the column, as the prose does
//!   (`theme/fusionspace-mdbook.css`, `theme/hpr.css`). A figure with no size the check can read
//!   (broken, or an SVG without one) fails.
//! - **mdBook's defaults** (#383), by computed style: the root element and every element of the
//!   body, with its `::before` and `::after`, drawn now or hidden until asked for (the help
//!   popup, the copy tooltip), plus a search hit and a search result added as mdBook's search
//!   makes them:
//!   - **a color off the system's roles** in the page's theme (`foundations.md`, *Semantic
//!     roles*: its text, background, drawn borders, outline, underline, and an SVG's fill and
//!     stroke). Transparent passes, and a background may be a role seen through, as a dialog's
//!     dimmed canvas is. A filter, a backdrop filter or an image drawn as `::before` or `::after`
//!     paints colors the check can't read, and fails; a search hit takes the action fill;
//!   - **a rounded corner or a shadow** (`foundations.md`, *Lines and shape*);
//!   - **motion off the system's durations** (0, 100, 160 or 240 ms) or easings, a smooth
//!     scroll, or an animation that never ends (`foundations.md`, *Motion*); and with the
//!     stylesheets' reduced-motion rules applied in place, any motion at all;
//!   - **a selection off the action role**: each element that shows text of its own must draw
//!     selected text on the action role at 22 % opacity (`::selection`, as the system's
//!     `fusionspace.css` sets it; `principles.md`, *One sweep*), not the browser's own.
//!
//!   - **a text mark drawn as an icon**: a text of marks alone (arrows, technical symbols,
//!     shapes, symbols and dingbats, guillemets, an icon font's private characters), in the
//!     page's chrome, outside its `main`, or as a `::before` or `::after` anywhere: mdBook's `❱`
//!     fold toggles, its `✓` beside the chosen theme and its `»` before a heading jumped to. The
//!     first reading reads every element with an id as the one jumped to (each `:target` rule
//!     copied with an attribute in its place). A key's legend (`kbd`) and prose in `main` may
//!     hold one.
//!
//!   Each page is read in the theme it loads in (mdBook's navy for a browser whose system is
//!   dark), then as a reader with scripts off gets it (the root's `js` class taken off, which
//!   applies mdBook's `html:not(.js)` rules), with a light system and with a dark one (the
//!   stylesheets' dark-scheme rules applied in place), then switched as mdBook's theme menu
//!   switches it and read in each of the others, Field (mdBook's rust, ADR-344) and then the
//!   other of light and navy, once the switch's transitions have run. Hover isn't
//!   read, nor what a script sets as it runs; focus and the script's smooth scroll are read
//!   below.
//! - **The page's frame** (#384, ADR-223), read once at each width in the theme the page loads
//!   in:
//!   - **type off the system's scale** (`foundations.md`, *Type*): every element that shows text,
//!     drawn or hidden until asked for, its `::before` and `::after` and every text field
//!     included, must have the size and line height of one of the scale's tokens in that token's
//!     family (Cascadia Mono 12/16, 14/20, 20/24, 28/32, 40/44; Archivo 14/20, 16/24, 20/28;
//!     and the web's level table, ADR-343: Archivo 32/36, 24/28, 20/24, 15/20, 13/18, 13/16),
//!     times the reading scale's factor inside `.content` on a page that declares the scale
//!     (`--fs-text`; ×1 up to 1,024 px wide, ×1.125 from 1,600 px, linear between, read from the
//!     window's width, not the page), capitals only at Cascadia Mono 12/16 and 14/20 and Archivo
//!     13/16, a signal word's (scaled the same), no weight under 400, tabular figures in Archivo, and each family's
//!     metric-matched fallback (the system's `fonts.css`) second in its stack; Cascadia Mono's
//!     fallback must draw at the face's widths, at 400 and 600, in the browser that runs the
//!     check (#468). A superscript or subscript may be off the scale, never under 12 px. The
//!     sidebar's text must be Archivo 15/20, code in it Cascadia Mono 14/20 (ADR-343), and its
//!     current page underlined 2 px
//!     (`web.md`, *Page anatomy*). Boxes of 2 px or less, for screen readers, are skipped. An
//!     opening quote (`‘`) drawn straight after inline code, emphasis, a link, a footnote's mark
//!     or a formula in `main`, outside a code block, and before a letter or digit fails too:
//!     it is an apostrophe that smart punctuation curled the wrong way (#932);
//!   - **prose narrower than its column** (`foundations.md`, *Type*; ADR-250): each paragraph,
//!     list item, quote or caption in `main`, outside tables and code, and each box around one,
//!     as wide as the box that holds it allows. One narrower is drawn again with no max-width and
//!     no width of its own, and fails if it grows: a max-width, a width or margins set to auto
//!     held it. One laid out by its parent (a grid's or a flex box's item, a table's part), a
//!     float and a box out of the flow are sized on purpose and skipped. The system's own check
//!     finds them (`fusionspace-check.js`). Its line counter also reads each page's median and
//!     longest line, which the run's summary prints: a report, not a rule;
//!   - **a column off the system's width** (`foundations.md`, *Width*): `main`'s `max-width` must
//!     be the system's widest content, 1,120 px, at every width;
//!   - **gutters off the system's** (`foundations.md`, *Width*): `main` must sit 16 px from each
//!     side of the pane that holds it (mdBook's `.page-wrapper`, beside the sidebar) in a window
//!     under 720 px and 32 px from 720 px, and once it has reached its widest, centered: as far
//!     from the left as from the right, and at least that;
//!   - **a code block or table held narrower than the column**: one in `main` that scrolls
//!     sideways inside a box with a `max-width`;
//!   - **a table or code block wider than its box, scrolling sideways** (#498, ADR-297): the nearest box around
//!     a table that scrolls sideways, wider inside than out, which on a phone hides its last columns.
//!     `theme/hpr.js` stacks the rows of a table too wide for its column, each cell labeled by a
//!     copy of its column's head, so only a cell wider than the column (a formula or a box) fails.
//!     A code block that scrolls sideways fails too, at every width (ADR-345);
//!   - **an icon off the system's sizes** (`foundations.md`, *Icons*): each icon drawn in the
//!     spans mdBook keeps its chrome's icons in (`.fa-svg`, the menu bar's buttons, the page
//!     arrows, the search spinner, a code block's buttons), drawn now at this width, must be
//!     square at 16, 20 or 24 px. Which icons they are is the file check's (`chrome.rs`);
//!   - **a header off the system's** (`web.md`, *Page anatomy*; ADR-229): each lockup must be
//!     24 px tall, filled in the ink role of the page's theme, drawn whole inside every box that
//!     clips it and the window, and kept a quarter of its height (the brand's clear space) from
//!     the window's sides and every icon and text in its header. Where the page fixes a strip
//!     along the window's top (the body's `::before`, as the system's theme draws its 4 px
//!     gradient), no text and no top rule is drawn under it, and no text is cut by the top edge
//!     of a box the page leaves scrolled as it loads, as mdBook leaves the sidebar's list with
//!     the current chapter in its middle; and wherever the sidebar is drawn, the current page's
//!     entry in it shows whole as the page loads, inside every box that clips it and clear of
//!     its list's faded edges, and inside the window where the sidebar is fixed to it (#894).
//!     A sidebar list that scrolls fades its edges: a mask that runs down its box from
//!     transparent to opaque and back to transparent at its bottom edge. Wherever it fades, it
//!     leaves room after its last entry at least as deep as the bottom fade, so the list ends
//!     whole above the fade, and scroll padding at least as deep as each fade, so an entry the
//!     keyboard focuses scrolls clear of it (ADR-343 decision 14). The menu button is drawn at
//!     every width, and the sidebar from 720 px on a first visit: one put away when the page is
//!     first read is waited for, up to 2 s, as the page's scripts may show it after the load,
//!     and one still put away then is held so, with what the page stored and chose (#695): a
//!     canary shown 600 ms after the load must pass, and one shown 10 s after it fail. Wherever
//!     the sidebar is drawn, a screen reader and the keyboard reach it (not `aria-hidden`, every
//!     link in the tab order), and wherever it is put away neither does. Read again with scripts off (the root
//!     without `js`, mdBook's sidebar box unticked, transitions held): from 720 px the sidebar is
//!     drawn and no menu button is, and under 720 px the menu button is. And last, a window under
//!     720 px is widened to 800 px: once the sidebar's slide has run, it must be drawn and
//!     reached, with its menu button. Once a run, at the width that reads print, on a page with
//!     mdBook's drag handle, the menu button must put the sidebar away (put away, hidden from
//!     screen readers, out of the tab order, the menu button still drawn, the page starting at
//!     the window's left) and, pressed again, bring it back; and a drag of the handle to the
//!     window's side must put it away (`web.md`, *Site patterns*, Docs), with nothing stored for
//!     the pages loaded beside it. A page with the site's header and no sidebar or menu button
//!     fails. At every width, the search field, opened as its button opens it, must stand in the
//!     column, its edges on `main`'s, and end 16 px or more above the first thing drawn in
//!     `main`, so its focus ring never touches the page; a search button with no field to open
//!     fails. That every page has the header, its
//!     lockup, the sidebar and the menu button is the file check's (`frame.rs`);
//!   - **page arrows off the system's** (`web.md`, *Page anatomy*): each link of the arrows
//!     under the page, drawn under the text and inside the column, the previous at `main`'s left
//!     edge and the next at its right, at least 44 px tall, naming its page in text, not an
//!     arrow alone;
//!   - **a footer or a title block off the system's or not last** (ADR-343): a footer must sit
//!     under a 1 px solid rule, the mark 24 px tall beside "FusionSpace HPR" in the ink role,
//!     with one status chip, Archivo 13/16 semibold in sentence case, at least 24 px tall, its
//!     icon 14 px, in its state's colors; the print page's title block must sit inside a 2 px
//!     solid border in the ink role on every side, its fields' names and entries in Cascadia
//!     Mono; either one's left and right edges on `main`'s, so it is centered as the column is,
//!     with no text, picture or field drawn below its top outside it, other than in a box fixed
//!     to the window. That every page ends with one is the file check's (`frame.rs`).
//! - **A page that prints off the system's** (#383; `web.md`, *Print*), read once a run, at its
//!   checked width nearest [`PRINT_PX`], with each media list that names `print` or `screen` set
//!   to how it applies on paper (a headless browser can't print from a page, so the print rules
//!   are read, not a printed page), in the theme the page is in and, on mdBook's pages that
//!   switch, the other two:
//!   - a color off the light theme's roles, or a shape or contrast off the system's, as on
//!     screen; and on a page that switches, an element drawn in other colors from another theme;
//!   - navigation or a control drawn, or anything inside one: a `nav`, a button, a text field,
//!     a menu or a search;
//!   - a link drawn out of the page (not to a place on it), in `main` or outside it as the title
//!     block's are, with no `::before` or `::after` holding its address;
//!   - a table row, a note, a footer line or a title block that can split across sheets
//!     (`break-inside`);
//!   - a footer line or a title block not drawn, or without its version and date of issue drawn;
//!   - anything fixed to the window, element or `::before` or `::after`, which a browser draws
//!     on every sheet over what stands there;
//!   - on the print page, whose chapters load after it (`print.rs`), the chapters not loaded, not all
//!     placed in the page when it is about to print (`beforeprint`), or not all gone once
//!     printing ends (`afterprint`).
//! - What a keyboard, forced colors and a sticky bar need (#383; `web.md`, *Theme* and
//!   *Accessibility*), each read in the theme the page loads in, contrast in every reading:
//!   - **text under the contrast floor**: WCAG 2.2 AA (1.4.3), the floor `foundations.md`
//!     (*Contrast*) sets everywhere: 4.5 : 1 for text, 3 : 1 at 24 px or 18.66 px bold, each
//!     element's own text and a `::before` or `::after`'s against the background it is drawn on,
//!     faded by any opacity between them;
//!   - **a focus ring off the system's**: one element of each kind the keyboard reaches (as its
//!     short path names it), focused as by the keyboard, must draw a 2 px solid outline in the
//!     action role, 2 px off; a control hidden for its picture draws it on the element after it;
//!   - **something forced colors would erase**: with the stylesheets' `forced-colors: active`
//!     rules applied, a block set apart from what is behind it only by its fill (table parts
//!     aside: their cells have rules) must have a border or an outline, an inline icon must be
//!     drawn in its text color, and one painted through a mask drawn from an image must keep
//!     its own colors (a mask of gradients alone, a fade, shapes no icon);
//!   - **a sticky bar that can hide what is focused**: a bar fixed or stuck to the window's top,
//!     at least half its width and under half its height, reaching further down than the root's
//!     `scroll-padding-top` (2.4.11). The menu bar is also read after each of four scroll steps,
//!     down the page and up it, one long enough that mdBook's script parks it mid-window (#1416):
//!     it must be stuck to the window's top or out of the window;
//!   - and, as motion, a smooth scroll a script asks for when the menu bar's title is clicked, as
//!     mdBook's does.
//! - **A link to a heading that lands away from it**, read once a run, at its narrowest width,
//!   on a page where something skips its layout off screen (`content-visibility: auto`, as each
//!   part does in `theme/hpr.css`). Such a box stands in at its `contain-intrinsic-size` until
//!   it is first drawn, so a jump worked out over stand-ins shorter than what they hold stops
//!   short. In a frame of its own, from the top of the page and with each such box standing in
//!   as on a fresh load, a link to each `h2` with an id is clicked, and two frames later the
//!   heading must be within 2 px of where the same link puts it with nothing skipped.
//!
//! **How.** A small web server on `127.0.0.1` serves the built site and, under `/__check/`, the
//! harness ([`HARNESS_JS`]), the plan and the canaries. A few headless Chrome processes (headless
//! Chrome opens one tab each, up to [`MOST_TABS`]) run the harness and take the pages from the
//! server one at a time, the longest first. Each page loads fresh into a frame of each width, with
//! nothing remembered from an earlier load (mdBook shows its sidebar by width unless the reader
//! chose), so each load is what a first-time reader at that width gets. The harness loads every
//! font face the page declares and waits for them and two frames, so the page is measured in its
//! own fonts (a face that fails to load fails the page), measures, and posts the results back to
//! the server. Same origin is why
//! there is a server: a page opened from `file://` can't be measured from another. Scrollbars stay
//! on, each taking its 15 px of the window on every machine, as a reader on Windows or Linux has them.
//!
//! **Canaries.** Every run also loads pages built to fail ([`CANARIES`]), laid out as mdBook lays
//! a page, its `main` in a content box that scrolls: a label moved past the right edge, outside
//! `main`, inside it and inside a box that clips it, a label moved past the left edge inside
//! `main`, a label cut short by its box, two labels drawn over each other, a figure shown at half
//! its size with room for all of it, one wider than any window with no zoom, one whose zoom
//! holds it to the window as mdBook's does, one whose zoom centers it with its left edge out of
//! reach, one whose zoom reaches past the window, one whose zoom's corner a bar covers, one whose
//! zoom lets the arrow keys through to the page, one with no words that say it opens, one whose
//! zoom an open sidebar moves off the window, one whose zoom's corner an open sidebar covers, a
//! figure
//! reaching past a narrow `main` as the theme lays it out, which must pass, a label moved past the
//! window's edge from such a `main`, a label off the system's colors, the same only in navy (read
//! after the switch), the same only with scripts off, and only once a delayed change to it has run,
//! a panel in light's rule color only in field,
//! the root element off them, a label tinted by a filter, one over a backdrop filter, one with an
//! image as its `::before`, a search hit in ink, a rounded box, a box with a shadow, a 0.3 s
//! transition, one at the system's base duration that doesn't snap with reduced motion set and one
//! that does, which must pass, text at 15 px, on mdBook's 23.2 px line, in a serif, without
//! tabular figures, at weight 300, a sentence in capitals, an `::after` at 11 px, a superscript
//! at 11 px, an apostrophe drawn as an opening quote after inline code, after emphasis and after
//! a footnote's mark, apostrophes after code and a link and quotes opened after a space or
//! before a span, which must pass, a chapter link in Archivo, a current page with no underline
//! and one underlined 1 px,
//! prose held to 10 em by a max-width, by a width and in a box centered by its margins, and to a
//! fifth of its column by a max-width in percent, prose filling its column in paragraphs, a
//! list, a definition list and a grid's and a flex box's cells, beside a classic scrollbar and
//! indented by a margin and padding of its own, which must pass, a page declaring the reading scale and growing with it, which must
//! pass, and one declaring a scale off the system's, mdBook's 750 px column, a column let run
//! the pane's width, a 200 px column flush left instead of centered, mdBook's 20 px gutters, a
//! right gutter wider than the left, a code block in a box held to 10 em,
//! four notes drawn as the system draws them, which must pass, a quote block, a caution whose
//! strip says Note, a signal word in body type, a strip with no rule or fill, a warning and a
//! caution without their fills, a warning bordered 1 px, a note with no left or right border and
//! one with a dashed top or bottom, a body before its head, a strip below its message,
//! Archivo with no fallback second, a label in faint ink, a paragraph faded to half and a title
//! faded the same, which must pass, links with no ring and with the browser's own, a hidden
//! checkbox whose picture takes the browser's ring, a box set apart by its fill alone and one with
//! a border in forced colors, which must pass, an icon in a fill of its own, one painted through
//! a mask and one that keeps its colors, which must pass, a bar fixed to the top without scroll
//! padding and one with it, which must pass, a title that scrolls smoothly when clicked, an icon
//! at 13 px, one 24 by 20 px, icons at 16, 20 and 24 px and one at 13 px not drawn, which must
//! pass, an icon at 0 px, selected text with no color of the page's, on the danger role at 22 % and
//! on the action role opaque, a page's frame drawn as the system's, which must pass, a lockup
//! 20 px tall, one in the action role, one cut by its box, one with the product's name inside
//! its clear space, no menu button at any width, a sidebar its menu button and a drag put away
//! and bring back, which must pass, a menu button and a drag that leave it drawn, a search field
//! that opens in the column 16 px above the page, which must pass, one with nothing under it, one
//! 12 px above the page, one that stays hidden when opened and one wider than the column, page
//! arrows
//! lined up with the column and naming their pages, which must pass, arrows at the window's
//! sides and arrows naming no page, a sidebar drawn and hidden from screen
//! readers, one drawn with its link out of the tab order, one put away and still read, one put
//! away from 720 px and hidden while drawn under it, a sidebar and menu button put away with
//! scripts off, a sidebar drawn only when the window was wide at load (and a lockup 20 px tall
//! from 720 px), a title block bordered 1 px, one bordered
//! in a rule's color, one with its entries in Archivo, one 8 px off the column's edges, one with
//! a paragraph below it, a mark as
//! text outside `main`, one as a heading's `::before` and one only before a paragraph jumped to,
//! marks as words in prose and a key's legend, which must pass, a page printed in navy's colors
//! from navy and one printed in light's, which must pass, a link printed in a blue of its own, a
//! screen-only rule that leaves a color off the roles on paper, navigation and a control drawn
//! on paper, a page arrow fixed inside a `nav` with no height, a link printed without its
//! address in `main` and one outside it, links with theirs, which must pass, a row that can
//! split, a rule fixed to the window's top on paper, a print page whose chapters never load,
//! one whose chapters aren't placed as it prints and one whose chapters stay after, with one that places and removes them, which must
//! pass, and a title block hidden on paper, printed without its date and able to split; an
//! intro and parts drawn as the system's, which must pass, a part under a 1 px rule or a rule in
//! a rule's color, a part's name in Cascadia Mono or above its rule, a lead in body type, in the
//! ink, in Cascadia Mono or above its title, a section's name outside a part or not opening one,
//! and a designation tag, a sheet's number or a sheet's rail drawn; a footer line drawn as the
//! system's, which must pass, and one unruled, with a small mark, a muted name, held narrow or
//! with text below it, and a status chip off the system's; a theme switch drawn and working as the system's, which must
//! pass, one offering Navy for Dark, one with Light pressed for a first-time reader, one beside
//! mdBook's theme button drawn, one that sets no theme when pressed, one that keeps a saved Coal,
//! one whose Field button puts the page in Light, one that forgets a saved Field,
//! one placed the other way round, one in its places with buttons 32 px tall, also read in the
//! sidebar opened under 720 px, and, in the header at every width, one with buttons 32 px tall,
//! one in Cascadia Mono 14 px, one
//! with its pressed button unfilled and one drawn with scripts off; parts that skip their layout
//! off screen, which a link to the last one's name stops short of; a box's top rule under a
//! strip fixed along the window's top and one below it, which must pass, and a list the page
//! leaves scrolled with its top line cut by its edge and one scrolled to a line's edge, which
//! must pass; a sidebar whose current entry loads below its list's view, one whose entry its
//! list's bottom edge cuts, one whose entry loads under its list's bottom fade, one under its
//! top fade, one whose list scrolls with no fade, one under a gradient that fades nothing, one
//! whose fade has less room after the last entry than it is deep, one whose fade has no scroll
//! padding, and one whose entry shows whole, which must pass; and an ordinary page
//! (wrapping text, a wide table in a box that scrolls, a long line of code that wraps, an unbreakable word
//! that wraps anywhere, a figure wider than any window with the theme's zoom, a sidebar drawer put
//! away off the left edge) that must pass. If one isn't
//! found as expected at every width, the check itself is broken, and it fails.
//!
//! The browser is Chrome or Chromium: [`CHROME_ENV`] names its program, else the usual places for
//! each system are tried. Without one the check fails, saying how to name it; it never passes
//! without having looked. The rustdoc under `api/` is rustdoc's own layout, and isn't checked.

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::html_files;

/// The narrowest window the pages are checked at, in CSS pixels: a small phone.
const NARROWEST_PX: u32 = 320;
/// The widest, in CSS pixels: a desktop monitor.
const WIDEST_PX: u32 = 1920;
/// The step between widths, in CSS pixels.
const STEP_PX: u32 = 40;
/// The width a page is read on paper at, in CSS pixels: about the printable width of an A4 sheet
/// (718 px) and a Letter one (739 px) inside Chrome's default margins of 0.4 in. Each run reads
/// print at its checked width nearest this ([`print_width`]).
const PRINT_PX: u32 = 720;

/// The window's height, in CSS pixels. The whole page is measured, not only what this shows.
const HEIGHT_PX: u32 = 900;
/// Frames each tab loads at once. Pages of one tab share its main thread, so more frames mostly
/// overlap the waits on the network and fonts.
const FRAMES_PER_TAB: usize = 3;
/// The most tabs, each its own browser process; fewer on a machine with fewer cores. With four,
/// the check took 114 s on an M-series Mac on 2026-10-09, with five readings of each page's style
/// at each width, 160 s once it read each page's frame too, and 191 s with what a keyboard and
/// forced colors need (#432). On 2026-10-12, on a 10-core Mac, the check took 182 s with four, 134 s
/// with six and 118 s with eight, every count and check the same each time; six keeps the browsers'
/// summed memory near 10 GB against 12 GB at eight. CI's 4-core runners still run four.
const MOST_TABS: usize = 6;
/// How long the check waits for any news from the browser before it gives up.
const STALL: Duration = Duration::from_secs(300);
/// How long the whole check may take.
const DEADLINE: Duration = Duration::from_secs(30 * 60);
/// The environment variable that names the browser's program.
const CHROME_ENV: &str = "HPR_CHROME";
/// Where the check's own files are served, beside the site.
pub(super) const CHECK_PREFIX: &str = "__check/";
/// The harness each tab runs: loads, measures and reports.
const HARNESS_JS: &str = include_str!("pages.js");
/// The product system's rules and the code that measures them, which the harness reads: the
/// design repository's `product/web/check/fusionspace-check.js`, copied unchanged at the revision
/// `theme.rs` pins ([`super::theme`] compares it with the pinned file).
const SYSTEM_JS: &str = include_str!("fusionspace-check.js");
/// The page each tab opens, which runs [`SYSTEM_JS`] and then [`HARNESS_JS`]. Its first script
/// reports an error in the harness itself, such as one that stops it from running at all.
const HARNESS_HTML: &str = "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\
<title>Page check</title><style>html, body { margin: 0; }</style>\
<script>addEventListener('error', function (event) { fetch('/__check/error', \
{ method: 'POST', body: String(event.message) }); });</script></head>\
<body><script src=\"/__check/fusionspace-check.js\"></script>\
<script src=\"/__check/pages.js\"></script></body></html>\n";
/// The largest request body the server takes: one page's results.
const MOST_BODY_BYTES: usize = 64 << 20;
/// The largest request head the server takes.
const MOST_HEAD_BYTES: usize = 64 << 10;

/// The prose in one page's `main` at one width, as the system's counter reads it (ADR-250).
#[derive(Debug, Default, Deserialize)]
struct Prose {
    /// The median line, each block's last left out, in characters; none when fewer than 20 lines
    /// count.
    median: Option<f64>,
    /// The longest line of prose, in characters.
    longest: usize,
}

/// The lines of prose one page was set in across the run's widths: its share of [`Measures`],
/// which the cache keeps for a page it doesn't check again ([`super::cache`]).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Lines {
    /// The lowest and highest median judged (20 lines or more) at any width, in characters; none
    /// when no width was judged.
    pub medians: Option<(f64, f64)>,
    /// The longest line of prose at any width, in characters.
    pub longest: usize,
}

impl Lines {
    /// One page's lines, from what the harness measured of it at each width.
    fn of(measured: &[Measured]) -> Lines {
        let mut lines = Lines::default();
        for prose in measured.iter().map(|m| &m.prose) {
            lines.longest = lines.longest.max(prose.longest);
            if let Some(median) = prose.median {
                lines.medians = Some(match lines.medians {
                    Some((low, high)) => (low.min(median), high.max(median)),
                    None => (median, median),
                });
            }
        }
        lines
    }
}

/// The lines of prose across the run's pages and widths, as the system's counter read them: a
/// report, not a rule, since a line is as long as its column (ADR-250).
#[derive(Debug, Default)]
pub(super) struct Measures {
    /// Pages whose median was judged (20 lines or more) at some width.
    pub judged: usize,
    /// The lowest and highest median judged, in characters; none when no page was judged.
    pub medians: Option<(f64, f64)>,
    /// The longest line of prose on any page at any width, in characters.
    pub longest: usize,
}

impl Measures {
    /// The lines of every page in `pages`, in any order: the lowest and highest of their medians
    /// and the longest of their lines don't depend on it.
    pub(super) fn of<'a>(pages: impl IntoIterator<Item = &'a Lines>) -> Measures {
        let mut measures = Measures::default();
        for page in pages {
            measures.longest = measures.longest.max(page.longest);
            if let Some((low, high)) = page.medians {
                measures.judged += 1;
                measures.medians = Some(match measures.medians {
                    Some((least, most)) => (least.min(low), most.max(high)),
                    None => (low, high),
                });
            }
        }
        measures
    }
}

/// What the check found.
pub(super) struct Report {
    /// The pages of the site checked.
    pub pages: usize,
    /// The widths each page was checked at.
    pub widths: usize,
    /// How long the check took, in seconds.
    pub seconds: f64,
    /// One line per page and kind of problem; empty when every page passes.
    pub problems: Vec<String>,
    /// The lines each page's prose was set in, by page.
    pub lines: BTreeMap<String, Lines>,
}

impl Report {
    /// What a run of `part` that checks no page and no canary finds, without starting the
    /// browser: nothing.
    pub(super) fn nothing(part: Part) -> Report {
        Report {
            pages: 0,
            widths: part.widths().len(),
            seconds: 0.0,
            problems: Vec::new(),
            lines: BTreeMap::new(),
        }
    }
}

/// The widths every page is checked at, in CSS pixels: 320 to 1,920 in steps of 40.
fn widths() -> Vec<u32> {
    (NARROWEST_PX..=WIDEST_PX)
        .step_by(STEP_PX as usize)
        .collect()
}

/// The width of `checked` nearest [`PRINT_PX`], the narrower of two as near; 0 for none.
fn print_width(checked: &[u32]) -> u32 {
    checked
        .iter()
        .copied()
        .min_by_key(|width| (width.abs_diff(PRINT_PX), *width))
        .unwrap_or(0)
}

/// The narrowest width of `checked`, where links to each page's headings are followed; 0 for
/// none.
fn landing_width(checked: &[u32]) -> u32 {
    checked.iter().copied().min().unwrap_or(0)
}

/// Which of [`widths`] one run checks: part `index` of `count`, so CI can spread the check over
/// several machines. The parts interleave (part 1 of 3 takes the 1st, 4th, 7th width and so on),
/// so each runs from the narrowest widths to the widest and the parts take about as long; every
/// width is in exactly one part. Each part's canaries are checked at its own widths, and a canary
/// must show its problem at every width, so each part proves on its own that it can fail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Part {
    /// Which part, from 1.
    pub index: usize,
    /// How many parts.
    pub count: usize,
}

impl Part {
    /// Every width, in one run.
    pub const WHOLE: Part = Part { index: 1, count: 1 };

    /// Reads `K/N`: part K of N, with 1 ≤ K ≤ N and each part holding at least one width.
    pub fn parse(text: &str) -> Result<Part, String> {
        let most = widths().len();
        let bad =
            || format!("`{text}` isn't a part K/N of the page check, with 1 ≤ K ≤ N ≤ {most}");
        let (index, count) = text.split_once('/').ok_or_else(bad)?;
        let index: usize = index.parse().map_err(|_| bad())?;
        let count: usize = count.parse().map_err(|_| bad())?;
        if index == 0 || index > count || count > most {
            return Err(bad());
        }
        Ok(Part { index, count })
    }

    /// The step between this part's widths, in CSS pixels.
    pub fn step_px(self) -> u32 {
        // At most 41 parts (`parse`), so the cast keeps the value.
        STEP_PX * self.count as u32
    }

    /// The widths this part checks, in order.
    pub fn widths(self) -> Vec<u32> {
        widths()
            .into_iter()
            .enumerate()
            .filter(|(at, _)| at % self.count == self.index - 1)
            .map(|(_, width)| width)
            .collect()
    }
}

/// The kinds of problem a page can have at a width.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    /// It scrolls sideways, or something reaches past the window's edge.
    Wide,
    /// Text cut off by a box that doesn't scroll, a box that paints something cut by one, or any box
    /// cut at the edge of one with paint containment (#544).
    Cut,
    /// Text drawn over other text, or a slanted letter's ink over its superscript or past the end
    /// of its formula (#892).
    Overlap,
    /// A figure shown smaller than drawn, with room to show it at its size or no zoom that
    /// shows it so, reaches every edge of it and is named under it; or any figure's zoom that,
    /// opened with the figure in the middle of the window, doesn't cover the window (#541).
    Shrunk,
    /// A color that is not one of the product system's roles in the page's theme (#383).
    Color,
    /// A rounded corner or a shadow (#383).
    Shape,
    /// Motion off the system's durations and easings, any with reduced motion set, or a smooth
    /// scroll a script asks for (#383).
    Motion,
    /// Text off the system's type scale, Archivo without tabular figures, a family without its
    /// metric-matched fallback second, Cascadia Mono's fallback at other widths than the face's
    /// (#468), navigation not in Archivo 15/20 (its code in Cascadia Mono 14/20) with the
    /// current page underlined 2 px (#384, ADR-343), or an apostrophe drawn as an opening quote after inline code, emphasis or a link
    /// (#932).
    Type,
    /// Prose held narrower than the box that holds it, by a max-width, a width or margins set to
    /// auto (#384, ADR-250).
    Narrow,
    /// A formula wider than the box that holds it (`foundations.md`, *Type*, the system's
    /// `equations`): MathML doesn't break a line, so it runs past its column or hides in a box
    /// that scrolls.
    Math,
    /// A column (`main`) allowed wider or narrower than the system's widest content, 1,120 px
    /// (ADR-250).
    Column,
    /// Gutters other than the system's: 16 px on a phone, 32 px from 720 px, and the same on both
    /// sides once the column has reached its widest (#384, ADR-250).
    Gutter,
    /// A code block or table that scrolls sideways inside a box held narrower than the column.
    Squeezed,
    /// A table that scrolls sideways inside its box, hiding its last columns (#498, ADR-297), or
    /// a code block that does, hiding its lines' ends (ADR-345).
    Scrolls,
    /// A quote block in a page's `main`, or a note not drawn as the system's: its kind's name
    /// in Archivo 13/16 across its top (a caution's or a warning's signal word in capitals, in
    /// the wide cut), set apart by a rule or a fill, inside its border (#384, ADR-343).
    Note,
    /// Text under WCAG 2.2 AA's contrast against what it is drawn on (#383).
    Contrast,
    /// An element the keyboard reaches without the system's 2 px action-colored focus ring, 2 px
    /// off (#383).
    Focus,
    /// Something forced colors would erase: a box set apart only by its fill, an icon not in its
    /// text color, or one painted through a mask with its colors forced (#383).
    Forced,
    /// A bar stuck to the top of the window taller than the page's `scroll-padding-top` (#383), the
    /// menu bar left inside the window by one scroll step, over the text (#1416),
    /// or something fixed to the window inside a box whose transform or `will-change` carries it
    /// with the page instead, as the page's own layer on a phone would (ADR-232).
    Sticky,
    /// An icon of the page's chrome drawn at a size other than the system's 16, 20 or 24 px,
    /// square (#383).
    Icon,
    /// Selected text drawn on something other than the action role at 22 % (#383).
    Selection,
    /// A header off the system's: a lockup not 24 px tall in the ink role, cut, or without its
    /// clear space; no menu button; a sidebar put away from 720 px on a first visit, one the menu
    /// button or a drag to the window's side doesn't put away, or one a screen reader or the
    /// keyboard reaches while put away, or can't while drawn (#384); a search field that opens
    /// off the column or less than 16 px above the page; text or a top rule under the strip
    /// fixed along the window's top, or text cut by the top edge of a box the page leaves
    /// scrolled as it loads; the current page's entry in a drawn sidebar not whole as the page
    /// loads (#894).
    Header,
    /// A footer or a title block off the system's (#384, ADR-343): a footer not under a 1 px
    /// rule, without the mark at 24 px beside its name in ink, or its status chip off the
    /// system's (not Archivo 13/16 semibold in sentence case, under 24 px tall, its icon not
    /// 14 px or its colors not its state's); a title block not inside a 2 px ink border or its
    /// entries not in Cascadia Mono; either one's edges off the column's, or something drawn
    /// below it.
    TitleBlock,
    /// Page arrows off the system's: under the text and inside the column, the previous at its
    /// left edge and the next at its right, at least 44 px tall, each naming its page
    /// (`web.md`, *Page anatomy*).
    Arrows,
    /// A text of marks alone drawn as an icon: in the page's chrome, outside its `main`, or as a
    /// `::before` or `::after` anywhere (#383).
    Mark,
    /// A page that prints off the system's: a color other than the light theme's, navigation or
    /// a control drawn, a link without its address, a row, note or title block that can split,
    /// or a footer line or a title block without its version and date (#383, ADR-343).
    Print,
    /// An intro or a part off the system's (#384, ADR-343): anything over a title; a lead not
    /// in `lead` type, not in the muted ink or not right under its title; a section's name not
    /// opening a part or not in Archivo; a part without its 2 px ink rule on top, its name not
    /// under it; or a record's frame drawn (a designation tag, a sheet's rail or number).
    Part,
    /// A theme switch off the system's: not in the header from 960 px or in the sidebar under
    /// it; its buttons not Auto, Light, Dark and Field, under 44 px tall or not in Archivo 15/20
    /// in sentence case; a first-time reader's pressed button not Auto alone, or a fill not the
    /// ink exactly where pressed; mdBook's theme button drawn; drawn with scripts off; the page
    /// in a theme the switch doesn't offer; pressing Dark, then Field, then Auto, not setting the
    /// theme; a theme saved that it doesn't offer, Coal, not forgotten for Auto; or Field saved
    /// not kept, with Field pressed (#384, #429, ADR-344).
    Switch,
    /// A link to a heading that leaves it away from where the same link puts it with nothing
    /// skipping its layout: a jump worked out over boxes standing in, off screen, at a height
    /// short of what they hold (`content-visibility: auto`).
    Landing,
    /// The notice strip (ADR-275), drawn on a day in each month in each theme on the landing
    /// page: not a labeled region, its text cut, past the window, over the header or the text, or
    /// not there.
    Notice,
}

impl Kind {
    const ALL: [Kind; 30] = [
        Kind::Wide,
        Kind::Cut,
        Kind::Overlap,
        Kind::Shrunk,
        Kind::Color,
        Kind::Shape,
        Kind::Motion,
        Kind::Type,
        Kind::Narrow,
        Kind::Math,
        Kind::Column,
        Kind::Gutter,
        Kind::Squeezed,
        Kind::Scrolls,
        Kind::Note,
        Kind::Contrast,
        Kind::Focus,
        Kind::Forced,
        Kind::Sticky,
        Kind::Icon,
        Kind::Selection,
        Kind::Header,
        Kind::TitleBlock,
        Kind::Arrows,
        Kind::Mark,
        Kind::Print,
        Kind::Part,
        Kind::Switch,
        Kind::Landing,
        Kind::Notice,
    ];

    fn describe(self) -> &'static str {
        match self {
            Kind::Wide => "wider than the window",
            Kind::Cut => "text or a box cut off by the box around it",
            Kind::Overlap => {
                "text over text, or a formula's letter over its superscript or past its end"
            }
            Kind::Shrunk => "a figure shown smaller than drawn, or its zoom not over the window",
            Kind::Color => "a color off the system's roles",
            Kind::Shape => "a rounded corner or a shadow",
            Kind::Motion => "motion off the system's durations",
            Kind::Type => "type off the system's scale",
            Kind::Narrow => "prose narrower than its column",
            Kind::Math => "a formula wider than its box",
            Kind::Column => "a column off the system's width",
            Kind::Gutter => "gutters off the system's",
            Kind::Squeezed => "a code block or table held narrower than the column",
            Kind::Scrolls => "a table or code block wider than its box, scrolling sideways",
            Kind::Note => "a quote block, or a note not the system's",
            Kind::Contrast => "text under the contrast floor",
            Kind::Focus => "a focus ring off the system's",
            Kind::Forced => "something forced colors would erase",
            Kind::Sticky => "a sticky bar that can hide what is focused, or one the page carries",
            Kind::Icon => "an icon off the system's sizes",
            Kind::Selection => "a selection off the action role",
            Kind::Header => "a header off the system's",
            Kind::TitleBlock => "a footer or a title block off the system's or not last",
            Kind::Arrows => "page arrows off the system's",
            Kind::Mark => "a text mark drawn as an icon",
            Kind::Print => "a page that prints off the system's",
            Kind::Part => "an intro or a part off the system's",
            Kind::Switch => "a theme switch off the system's",
            Kind::Landing => "a link to a heading that lands away from it",
            Kind::Notice => {
                "a notice strip cut, overlapping, unlabeled or missing on a day of some month"
            }
        }
    }
}

/// A page built to test the check, served at `/__check/<file>`.
/// Running prose long enough to set several lines in any window, for the canaries of prose held
/// narrower than its column.
macro_rules! prose {
    () => {
        "A rocket's drag is the force the air puts on it against its motion. It grows with the \
         square of the speed and with the air's density, which falls as the rocket climbs, so \
         most of it comes in the first seconds after the motor burns out, while the rocket is \
         fast and low. A simulator works it out from the shape: the nose, the body tube, the \
         fins and the joints between them, each with a coefficient that changes with the speed \
         of sound. Near Mach 1 the coefficient rises steeply and then falls again, which is \
         why a flight past the speed of sound needs a model that knows the shape of that rise. \
         The base behind the rocket adds its own share, larger while the motor is not burning, \
         and the paint, the rail buttons and the launch lug add a little more. A measured \
         flight is the only way to know how close the sum comes to the real rocket, and even \
         then the wind, the motor's own spread and the altimeter's errors blur the answer, so \
         a careful flier compares several flights before trusting any one number on its own."
    };
}

/// A stand-in for the site's notice script (`theme/awareness.js`, ADR-275) that draws a strip
/// styled `$style`, as an `$tag` (an `aside` unless given), at the top of the page on every
/// day, its line long enough that no window holds it on one line: for the notice canaries.
macro_rules! notice {
    ($style:literal) => {
        notice!($style, "aside", $style)
    };
    ($style:literal, $tag:literal) => {
        notice!($style, $tag, $style)
    };
    // The strip's style, its tag and its line's style.
    ($style:literal, $tag:literal, $line:literal) => {
        concat!(
            "<script>window.FSNotice = (function () { const line = 'A notice that runs on for a \
             while, '.repeat(30); const pick = function () { return { banner: { id: 'a', row: \
             { banner: line } }, footer: null }; }; const show = function (date) { const old = \
             document.getElementById('fs-notice'); if (old) old.remove(); const strip = \
             document.createElement('",
            $tag,
            "'); strip.id = 'fs-notice'; if (strip.tagName === 'ASIDE') \
             strip.setAttribute('aria-label', 'Notice'); strip.style.cssText = 'display: block; \
             margin: 0; padding: 6px 16px; background: #FFFFFF; font: 14px/20px Archivo, \
             sans-serif; ",
            $style,
            "'; const p = document.createElement('p'); p.style.cssText = 'margin: 0; \
             overflow-wrap: anywhere; ",
            $line,
            "'; p.textContent = line; strip.appendChild(p); document.body.insertBefore(strip, \
             document.body.firstChild); return pick(date); }; return { pick: pick, show: show }; \
             })();</script>"
        )
    };
}

struct Canary {
    file: &'static str,
    /// What it is, for the message when it isn't found as expected.
    what: &'static str,
    /// The problems it must show at every width; it must show no other.
    expect: &'static [Kind],
    /// What it adds to the ordinary page: inside its `<main>`, which clips sideways as mdBook's
    /// page body does, and after it.
    inside: &'static str,
    after: &'static str,
}

/// The system's note styles (`fusionspace.css`, `.fs-note`) at the tool level (ADR-343), for the
/// note canaries, which load the ordinary canary page's styles, not the site's.
macro_rules! note_style {
    () => {
        "<style>.fs-note { border: 1px solid #566079; background: #FFFFFF; margin: 16px 0; } \
.fs-note-head { display: flex; gap: 8px; padding: 4px 12px; font: 600 13px/16px \
'Archivo', 'Archivo Fallback', sans-serif; font-variant-numeric: tabular-nums; \
border-bottom: 1px solid #566079; color: #0B0F1C; } .fs-note:is([data-kind=\"caution\"], \
[data-kind=\"warning\"]) > .fs-note-head { font-weight: 640; font-stretch: 118%; \
text-transform: uppercase; letter-spacing: 0.04em; } .fs-note-head svg { width: 14px; \
height: 14px; } .fs-note-body { padding: 12px; } .fs-note-body > * { margin: 0; } \
.fs-note[data-kind=\"caution\"] { border-color: #F5AF20; } .fs-note[data-kind=\"caution\"] > \
.fs-note-head { background: #F5AF20; border-color: #F5AF20; } .fs-note[data-kind=\"warning\"] \
{ border: 2px solid #AC001E; } .fs-note[data-kind=\"warning\"] > .fs-note-head { background: \
#AC001E; color: #FFFFFF; border-color: #AC001E; } @media print { .fs-note { break-inside: \
avoid; } }</style>"
    };
}

/// A note of `kind` with the signal word `word` and a short message, as `xtask site` draws one
/// (`notes.rs`), without its icon.
macro_rules! note {
    ($kind:literal, $word:literal) => {
        concat!(
            "<aside class=\"fs-note\" data-kind=\"",
            $kind,
            "\"><div class=\"fs-note-head\">",
            $word,
            "</div><div class=\"fs-note-body\"><p>A message.</p></div></aside>"
        )
    };
}

/// An icon on the system's grid, drawn `$width` by `$height`, for the icon canaries.
macro_rules! icon {
    ($width:literal, $height:literal) => {
        concat!(
            "<svg viewBox=\"0 0 24 24\" style=\"width: ",
            $width,
            "; height: ",
            $height,
            "\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" \
             aria-hidden=\"true\"><path d=\"M9 5 L16 12 L9 19\"/></svg>"
        )
    };
}

/// The note canaries' pages.
const NOTES_OK: &str = concat!(
    note_style!(),
    note!("trust", "How far to trust it"),
    note!("note", "Note"),
    note!("caution", "Caution"),
    note!("warning", "Warning")
);
const NOTES_WRONG_WORD: &str = concat!(note_style!(), note!("caution", "Note"));
// Each failing note canary breaks one property, so each of the check's rules has a canary of
// its own.
const NOTES_TYPE: &str = concat!(
    note_style!(),
    "<style>.fs-note-head { font: 16px/24px 'Archivo', 'Archivo Fallback', sans-serif !important; \
     font-variant-numeric: tabular-nums !important; text-transform: none !important; }</style>",
    note!("trust", "How far to trust it")
);
const NOTES_SIGNAL_CASE: &str = concat!(
    note_style!(),
    "<style>.fs-note-head { text-transform: none !important; }</style>",
    note!("caution", "Caution")
);
const NOTES_SIGNAL_NARROW: &str = concat!(
    note_style!(),
    "<style>.fs-note-head { font-weight: 600 !important; font-stretch: 100% !important; }</style>",
    note!("warning", "Warning")
);
const NOTES_TRUST_CAPS: &str = concat!(
    note_style!(),
    "<style>.fs-note-head { text-transform: uppercase !important; }</style>",
    note!("trust", "How far to trust it")
);
const NOTES_NO_RULE: &str = concat!(
    note_style!(),
    "<style>.fs-note-head { border-bottom: 0 !important; }</style>",
    note!("trust", "How far to trust it")
);
const NOTES_WARNING_UNFILLED: &str = concat!(
    note_style!(),
    "<style>.fs-note[data-kind=\"warning\"] > .fs-note-head { background: none !important; color: \
     #0B0F1C !important; }</style>",
    note!("warning", "Warning")
);
const NOTES_CAUTION_UNFILLED: &str = concat!(
    note_style!(),
    "<style>.fs-note[data-kind=\"caution\"] > .fs-note-head { background: none !important; \
     }</style>",
    note!("caution", "Caution")
);
const NOTES_WARNING_THIN: &str = concat!(
    note_style!(),
    "<style>.fs-note[data-kind=\"warning\"] { border-width: 1px !important; }</style>",
    note!("warning", "Warning")
);
// One side of a note's border each: no width on the left or right, dashed on the top or bottom.
const NOTES_NO_LEFT: &str = concat!(
    note_style!(),
    "<style>.fs-note { border-left-width: 0 !important; }</style>",
    note!("trust", "How far to trust it")
);
const NOTES_NO_RIGHT: &str = concat!(
    note_style!(),
    "<style>.fs-note { border-right-width: 0 !important; }</style>",
    note!("trust", "How far to trust it")
);
const NOTES_DASHED_TOP: &str = concat!(
    note_style!(),
    "<style>.fs-note { border-top-style: dashed !important; }</style>",
    note!("trust", "How far to trust it")
);
const NOTES_DASHED_BOTTOM: &str = concat!(
    note_style!(),
    "<style>.fs-note { border-bottom-style: dashed !important; }</style>",
    note!("trust", "How far to trust it")
);
const NOTES_BODY_FIRST: &str = concat!(
    note_style!(),
    "<aside class=\"fs-note\" data-kind=\"trust\"><div class=\"fs-note-body\"><p>A \
     message.</p></div><div class=\"fs-note-head\">How far to trust it</div></aside>"
);
const NOTES_BELOW: &str = concat!(
    note_style!(),
    "<style>.fs-note { display: flex; flex-direction: column-reverse; }</style>",
    note!("trust", "How far to trust it")
);

/// The system's frame (`web.md`, *Page anatomy*), for the frame canaries, which load the
/// ordinary canary page's styles, not the site's: a header holding a menu button under 720 px
/// and the lockup with the product's name, a sidebar drawn from 720 px and reached only there,
/// then the title block, last.
macro_rules! frame_style {
    () => {
        "<style>.frame-header { display: flex; align-items: center; gap: 16px; padding: 13px \
16px; } .fs-logo { display: flex; align-items: center; gap: 12px; color: inherit; \
text-decoration: none; } .fs-lockup { height: 24px; width: auto; flex: none; } .fs-product { \
font: 600 20px/24px 'Cascadia Mono', 'Cascadia Mono Fallback', monospace; } \
#mdbook-sidebar-toggle { display: inline-flex; } #mdbook-sidebar-toggle svg { width: 20px; \
height: 20px; } #mdbook-sidebar { display: none; padding: 0 16px; font: 14px/20px 'Cascadia \
Mono', 'Cascadia Mono Fallback', monospace; } @media (min-width: 720px) { \
html:not(.js) #mdbook-sidebar-toggle { display: none; } #mdbook-sidebar { display: block; } } \
.fs-titleblock \
{ display: grid; grid-template-columns: repeat(auto-fit, minmax(132px, 1fr)); border: 2px solid \
#0B0F1C; background: #FFFFFF; box-sizing: border-box; max-width: 1120px; width: calc(100% - \
32px); margin: 48px auto 0; } @media (min-width: 720px) { .fs-titleblock { width: calc(100% - \
64px); } } .fs-titleblock > div { padding: 6px 10px \
8px; display: grid; gap: 2px; min-width: 0; } .fs-titleblock .k { font: 12px/16px 'Cascadia \
Mono', 'Cascadia Mono Fallback', monospace; text-transform: uppercase; color: #566079; } \
.fs-titleblock .v { font: 14px/20px 'Cascadia Mono', 'Cascadia Mono Fallback', monospace; \
overflow-wrap: anywhere; } @media print { html #mdbook-sidebar, html #mdbook-sidebar-toggle { \
display: none !important; } .fs-titleblock { break-inside: avoid; } }</style>"
    };
}

/// A lockup as `frame.rs` draws one, a single path in the lockup's view box.
macro_rules! lockup {
    () => {
        "<svg class=\"fs-lockup\" viewBox=\"0 0 680.485 115\" fill=\"currentColor\" \
         aria-hidden=\"true\"><path \
         fill=\"currentColor\" d=\"M0 0H680V115H0Z\"/></svg>"
    };
}

/// The sidebar as the site's script leaves it: hidden from screen readers and the keyboard, and
/// reached from 720 px, where it is drawn, as the window's width changes too.
macro_rules! sidebar {
    () => {
        "<nav id=\"mdbook-sidebar\" aria-hidden=\"true\"><a href=\"#\" tabindex=\"-1\">A \
         chapter</a></nav><script>(function () { const m = matchMedia('(min-width: 720px)'); \
         const s = document.getElementById('mdbook-sidebar'); const set = function () { \
         s.setAttribute('aria-hidden', String(!m.matches)); s.querySelector('a').tabIndex = \
         m.matches ? 0 : -1; }; set(); m.addEventListener('change', set); })();</script>"
    };
}

/// mdBook's sidebar with its list in a box 100 px tall that scrolls, eight entries 24 px tall,
/// the seventh the current page's (`a.active`, from 144 to 168 px down the list), scrolled
/// `$scroll` px as the page loads, for the current-entry canaries (#894). `$fade` styles the
/// box's edges: `fade!()` gives it `hpr.css`'s fade, over its first 10 px and its last 24, with
/// 32 px of room after the last entry and scroll padding as deep as each fade, so its view is
/// clear from 10 to 76 px down the box. It is drawn, read and reached at every width, so each
/// canary shows its problem at every width, as `canary-sidebar-unread.html`'s is drawn. The frame draws it in the page's flow, not fixed to
/// the window as mdBook's, so it keeps 96 px below it, where the list's entries scrolled out of
/// its view are laid out, clear of the title block.
macro_rules! sidebar_list {
    ($scroll:expr, $fade:expr) => {
        concat!(
            "<nav id=\"mdbook-sidebar\" aria-hidden=\"false\" style=\"display: block !important; \
             margin-bottom: 96px\"><div class=\"sidebar-scrollbox\" style=\"height: 100px; \
             overflow-y: auto; box-sizing: border-box; padding-inline: 4px\"><style>",
            $fade,
            "#mdbook-sidebar a { display: block; height: 24px; \
             }</style><a href=\"#\">Launch-day weather</a><a href=\"#\">Soundings</a><a \
             href=\"#\">Forecasts</a><a href=\"#\">Motors</a><a href=\"#\">Recovery</a><a \
             href=\"#\">Staging</a><a href=\"#\" class=\"active\">Moving mass</a><a \
             href=\"#\">Released mass</a></div></nav><script>\
             document.currentScript.previousElementSibling.firstChild.scrollTop = ",
            $scroll,
            ";</script>"
        )
    };
}

/// `hpr.css`'s fade on the sidebar's list, dropped under forced colors, for `sidebar_list!`.
macro_rules! fade {
    () => {
        "#mdbook-sidebar .sidebar-scrollbox { padding-bottom: 32px; scroll-padding-block: 10px \
         24px; mask-image: \
         linear-gradient(to bottom, transparent, #000 10px, #000 calc(100% - 24px), transparent); } \
         @media (forced-colors: active) { #mdbook-sidebar .sidebar-scrollbox { mask-image: none; } \
         } "
    };
}

/// mdBook's sidebar as its script and stylesheet work it, in brief, for the canaries that put it
/// away: with scripts on, its box draws it (unticked, it goes), the menu button ticks and unticks the box when
/// `$button` is true, and dragging the drag handle (`#mdbook-sidebar-resize-handle`) within
/// 20 px of the window's side unticks it when `$drag` is true. The sidebar is read and reached
/// only where it is drawn: from 720 px, with its box ticked.
macro_rules! put_away {
    ($button:expr, $drag:expr) => {
        concat!(
            "<nav id=\"mdbook-sidebar\" aria-hidden=\"true\"><a href=\"#\" tabindex=\"-1\">A \
             chapter</a></nav><div id=\"mdbook-sidebar-resize-handle\"></div><style>html.js \
             #mdbook-sidebar-toggle-anchor:not(:checked) ~ #mdbook-sidebar { display: none \
             !important; }</style><script>(function () { const box = \
             document.getElementById('mdbook-sidebar-toggle-anchor'); const s = \
             document.getElementById('mdbook-sidebar'); const a = s.querySelector('a'); const m \
             = matchMedia('(min-width: 720px)'); const set = function () { const on = m.matches \
             && box.checked; s.setAttribute('aria-hidden', String(!on)); a.tabIndex = on ? 0 : \
             -1; }; const flip = function (on) { box.checked = on; \
             box.dispatchEvent(new Event('change')); }; box.addEventListener('change', set); \
             m.addEventListener('change', set); set(); if (",
            $button,
            ") document.getElementById('mdbook-sidebar-toggle').addEventListener('click', \
             function () { flip(!box.checked); }); if (",
            $drag,
            ") document.getElementById('mdbook-sidebar-resize-handle').addEventListener(\
             'mousedown', function () { const move = function (e) { if (e.clientX < 20) \
             flip(false); }; window.addEventListener('mousemove', move); \
             window.addEventListener('mouseup', function () { \
             window.removeEventListener('mousemove', move); }, { once: true }); }); \
             })();</script>"
        )
    };
}

/// The page arrows under the text as the system's mdBook theme and `frame.rs` draw them, lined
/// up with the column (`$style` added): the previous at its left edge and the next at its right,
/// each a bordered button 44 px tall or more naming its page in `$name` and `$next_name`.
macro_rules! arrows {
    ($style:expr, $name:expr, $next_name:expr) => {
        concat!(
            "<style>.nav-wrapper { display: flex; justify-content: space-between; gap: 16px; \
             box-sizing: border-box; max-width: 1120px; width: calc(100% - 32px); margin: 48px \
             auto 0; } @media (min-width: 720px) { .nav-wrapper { width: calc(100% - 64px); } } \
             .nav-wrapper a { box-sizing: border-box; display: flex; align-items: center; gap: \
             8px; min-height: 44px; padding: 8px 12px; color: #3350D6; text-decoration: none; \
             border: 1px solid #566079; } .nav-wrapper a.next { flex-direction: row-reverse; } \
             .nav-wrapper .fa-svg svg { width: 24px; height: 24px; display: block; } \
             .fs-nav-dir { font: 400 12px/16px 'Cascadia Mono', 'Cascadia Mono Fallback', \
             monospace; text-transform: uppercase; letter-spacing: 0.06em; color: #566079; \
             display: block; } @media print { .nav-wrapper { display: none; } }</style>",
            $style,
            "<nav class=\"nav-wrapper\" aria-label=\"Page navigation\"><a rel=\"prev\" \
             href=\"#\" class=\"mobile-nav-chapters previous\"><span class=\"fa-svg\"><svg \
             viewBox=\"0 0 24 24\" width=\"24\" height=\"24\" fill=\"none\" \
             stroke=\"currentColor\" aria-hidden=\"true\"><path d=\"M15 5 L8 12 L15 \
             19\"/></svg></span>",
            $name,
            "</a><a rel=\"next\" href=\"#\" class=\"mobile-nav-chapters next\"><span \
             class=\"fa-svg\"><svg viewBox=\"0 0 24 24\" width=\"24\" height=\"24\" \
             fill=\"none\" stroke=\"currentColor\" aria-hidden=\"true\"><path d=\"M9 5 L16 12 \
             L9 19\"/></svg></span>",
            $next_name,
            "</a></nav>"
        )
    };
}

/// A closed search field as mdBook's, with `$style` added, moved by its script to stand before
/// `$before`, for the search canaries: the page check opens it as its button does. The page's
/// first line starts at `main`'s top, as a page's intro does, after a first child
/// that isn't drawn, which the check must pass over.
macro_rules! search {
    ($style:expr, $before:expr) => {
        concat!(
            "<style>.hidden { display: none; } main h1 { margin-top: 0; } \
             #mdbook-search-wrapper { max-width: 1120px; \
             margin-inline: auto; padding-bottom: 16px; } #mdbook-searchbar { display: block; \
             box-sizing: border-box; width: 100%; margin: 5px 0 0; padding: 10px 16px; font: \
             inherit; border: 1px solid #566079; }</style>",
            $style,
            "<div id=\"mdbook-search-wrapper\" class=\"hidden\"><input id=\"mdbook-searchbar\" \
             type=\"search\" aria-label=\"Search\"></div><script>document.querySelector('",
            $before,
            "').before(document.getElementById('mdbook-search-wrapper')); \
             document.querySelector('main').prepend(document.createElement('style'));</script>"
        )
    };
}

/// A page's frame with `$style` added, `$lockup` in its header and `$sidebar` after it, then the
/// title block and `$after`; its root marked `js`, as the site's script marks it, and mdBook's
/// sidebar box, for the reading with scripts off.
macro_rules! frame {
    ($style:expr, $lockup:expr, $sidebar:expr, $after:expr) => {
        concat!(
            frame_style!(),
            $style,
            "<input type=\"checkbox\" id=\"mdbook-sidebar-toggle-anchor\" checked \
             style=\"display: none\"><script>document.documentElement.classList.add('js');\
             </script><header class=\"frame-header\"><label id=\"mdbook-sidebar-toggle\" \
             aria-label=\"Menu\" tabindex=\"0\" role=\"button\"><svg viewBox=\"0 0 24 24\" \
             fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" \
             aria-hidden=\"true\"><path d=\"M4 7H20M4 \
             12H20M4 17H20\"/></svg></label><a class=\"fs-logo\" href=\"#\" \
             aria-label=\"FusionSpace HPR\">",
            $lockup,
            "<span class=\"fs-product\">HPR</span></a></header><script>(function () { const t \
             = document.getElementById('mdbook-sidebar-toggle'); t.addEventListener('keydown', \
             function (e) { if (e.key !== 'Enter' && e.key !== ' ') return; e.preventDefault(); \
             e.stopPropagation(); t.click(); }); })();</script>",
            $sidebar,
            "<footer class=\"fs-titleblock\" aria-label=\"Title block\"><div><span \
             class=\"k\">Owner</span><span class=\"v\">FusionSpace</span></div><div><span \
             class=\"k\">Title</span><span class=\"v\">A canary</span></div><div><span \
             class=\"k\">Version</span><span class=\"v\">0.1.0</span></div><div><span \
             class=\"k\">Date of issue</span><span class=\"v\">2026-10-10</span></div></footer>",
            $after
        )
    };
}

/// What a canary needs to be read in mdBook's navy and rust (Field) themes too: the root marked
/// `js` and in the light theme, mdBook's code stylesheet for navy (empty), and, on screen only,
/// the navy theme's dark color scheme, its links, its search hit and its selection, and the
/// field theme's white canvas.
macro_rules! switches {
    () => {
        "<link rel=\"stylesheet\" id=\"mdbook-tomorrow-night-css\" href=\"data:text/css,\">\
         <style>@media screen { .navy { color-scheme: dark; } .navy a { color: #768DF5; } \
         .navy mark { color: #0B0F1C; background: #768DF5; } .navy ::selection { \
         background-color: rgb(118 141 245 / 0.22); } .rust, .rust body { background: #FFFFFF; } \
         }</style><script>document.documentElement.classList.add('js', 'light');</script>"
    };
}

/// The system's intro and parts at the tool level (ADR-343; `fusionspace.css`, `.fs-intro`,
/// `.fs-lead` and `.fs-part`) as `theme/hpr.css` draws them, for the part canaries: a chapter's
/// intro, its title with its lead under it, then two parts, each opening with its name, after
/// `$style`, with `$over` over the title.
macro_rules! parts {
    ($style:expr) => {
        parts!($style, "")
    };
    ($style:expr, $over:expr) => {
        concat!(
            "<style>.fs-intro > h1 { margin: 0; } .fs-lead { font: 400 20px/28px 'Archivo', \
             'Archivo Fallback', sans-serif; font-variant-numeric: tabular-nums; color: #566079; } \
             .fs-part { border-top: 2px solid #0B0F1C; margin-top: 32px; padding-top: 16px; } \
             .fs-part > h2 { margin: 0 0 16px; font: 600 24px/28px 'Archivo', 'Archivo Fallback', \
             sans-serif; font-stretch: 118%; font-variant-numeric: tabular-nums; }</style>",
            $style,
            "<div class=\"fs-intro\">",
            $over,
            "<h1>A chapter</h1><p class=\"fs-lead\">What the chapter covers, in one \
             sentence.</p><p>Its opening.</p></div><section class=\"fs-part\"><h2>The first \
             part</h2><div class=\"fs-part-body\"><p>Its text.</p></div></section><section \
             class=\"fs-part\"><h2>The second part</h2><div class=\"fs-part-body\"><p>Its \
             text.</p></div></section>"
        )
    };
}

/// Five parts, each taller than the 1,200 px `theme/hpr.css` lets one stand in at while it is
/// off screen and skips its layout, the last named under an id a link can reach, for the landing
/// canaries. The browser draws a part or two below the window as the page loads, so the last's
/// link crosses parts still standing in. A heading jumped to stands 96 px down the window, as
/// the site's do under 520 px (`fusionspace-mdbook.css`, `:target`), so the window's top falls in
/// the part before it: the browser keeps that part's top where it is as it is drawn, and the
/// heading moves down.
macro_rules! skipping_parts {
    () => {
        concat!(
            parts!(
                "<style>.fs-part { content-visibility: auto; contain-intrinsic-size: auto \
                 1200px; } .fs-part-body { min-height: 6000px; } :target { scroll-margin-top: \
                 96px; }</style>"
            ),
            "<section class=\"fs-part\"><h2>The third part</h2><div class=\"fs-part-body\"><p>Its \
             text.</p></div></section><section class=\"fs-part\"><h2>The fourth part</h2><div \
             class=\"fs-part-body\"><p>Its text.</p></div></section><section \
             class=\"fs-part\"><h2 id=\"the-last-part\">The last part</h2><div \
             class=\"fs-part-body\"><p>Its text.</p></div></section>"
        )
    };
}

/// The one-line footer at the tool level (ADR-343; `fusionspace.css`, `.fs-foot` and `.fs-status`)
/// as `theme/hpr.css` draws it, for the footer canaries: under a 1 px rule, the mark at 24 px
/// beside "FusionSpace HPR" in ink, the version, the date of issue, a status chip of state
/// `$state` (In preparation's `info` unless given) and the link to Start here, its edges the
/// column's, after `$style`.
macro_rules! foot {
    ($style:expr) => {
        foot!(
            $style,
            "info",
            "<path d=\"M3 3 L21 3 L21 21 L3 21 Z\"/><path d=\"M12 10.5 L12 17\"/><circle \
             cx=\"12\" cy=\"7\" r=\"1.25\" fill=\"currentColor\" stroke=\"none\"/>",
            "In preparation"
        )
    };
    ($style:expr, $state:expr, $icon:expr, $word:expr) => {
        concat!(
            "<style>.fs-foot { box-sizing: border-box; max-width: 1120px; width: calc(100% - \
             32px); margin: 48px auto 0; padding: 18px 0 8px; display: flex; flex-wrap: wrap; \
             gap: 8px 28px; align-items: center; border-top: 1px solid #D6DAE4; font: 400 \
             14px/20px 'Archivo', 'Archivo Fallback', sans-serif; color: #566079; \
             font-variant-numeric: tabular-nums; } @media \
             (min-width: 720px) { .fs-foot { width: calc(100% - 64px); } } .fs-foot-name { \
             display: flex; gap: 8px; align-items: center; color: #0B0F1C; font-weight: 600; } \
             .fs-foot .fs-mark { height: 24px; width: auto; flex: none; } .fs-push { \
             margin-inline-start: auto; } .fs-foot .fs-status { box-sizing: border-box; display: \
             inline-flex; align-items: center; gap: 6px; min-height: 24px; margin: 0; padding: \
             3px 8px; font: 600 13px/16px 'Archivo', 'Archivo Fallback', sans-serif; \
             font-variant-numeric: tabular-nums; border: \
             1px solid transparent; white-space: nowrap; } .fs-foot .fs-status svg { width: \
             14px; height: 14px; flex: none; } .fs-foot .fs-status[data-state=\"ok\"] { \
             background: #0A6355; color: #FFFFFF; } .fs-foot .fs-status[data-state=\"info\"] { \
             color: #3350D6; border-color: currentColor; } @media print { .fs-foot { \
             break-inside: avoid; } .fs-foot .fs-status { print-color-adjust: exact; } }</style>",
            $style,
            "<footer class=\"fs-foot\"><span class=\"fs-foot-name\"><svg class=\"fs-mark\" \
             viewBox=\"0 0 200 200\" fill=\"currentColor\" aria-hidden=\"true\"><path \
             fill=\"currentColor\" d=\"M0 0H200V200H0Z\"/></svg>FusionSpace HPR</span><span>Version \
             0.1.0</span><span>Issued 2026-10-10</span><span class=\"fs-status\" data-state=\"",
            $state,
            "\"><svg viewBox=\"0 0 24 24\" width=\"24\" height=\"24\" fill=\"none\" \
             stroke=\"currentColor\" stroke-width=\"1.5\" aria-hidden=\"true\">",
            $icon,
            "</svg>",
            $word,
            "</span><span class=\"fs-push\"><a href=\"#\">About HPR Sim</a></span></footer>"
        )
    };
}

/// A 4 px strip fixed along the window's top, as the system's mdBook theme draws its gradient,
/// in the ink, and a box with a top rule fixed near it (`.rule`), on screen, for the strip
/// canaries.
macro_rules! strip {
    () => {
        "<style>@media screen { body::before { content: \"\"; position: fixed; top: 0; left: 0; \
         right: 0; height: 4px; background: #0B0F1C; z-index: 1000; } .rule { position: fixed; \
         right: 16px; width: 40px; height: 16px; border-top: 1px solid #0B0F1C; } }</style>"
    };
}

/// A box of eight lines that scrolls up and down, and the start of the script that scrolls it
/// as the page loads, to the number of pixels that follows, for the list canaries.
macro_rules! scrolled_list {
    () => {
        "<div style=\"height: 96px; overflow-y: auto\"><p style=\"margin: 0\">Launch-day \
         weather<br>Weather-balloon soundings<br>Forecasts<br>Motors<br>Recovery<br>Staging<br>\
         Moving mass<br>Released mass</p></div><script>\
         document.currentScript.previousElementSibling.scrollTop = "
    };
}

/// The theme switch's buttons as `switch.rs` writes them, Auto pressed, as `theme/hpr.js` marks
/// it for a first-time reader.
macro_rules! switch_buttons {
    () => {
        "<li role=\"none\"><button type=\"button\" class=\"theme\" \
         aria-pressed=\"true\">Auto</button></li><li role=\"none\"><button type=\"button\" \
         class=\"theme\" aria-pressed=\"false\">Light</button></li><li role=\"none\"><button \
         type=\"button\" class=\"theme\" aria-pressed=\"false\">Dark</button></li><li \
         role=\"none\"><button type=\"button\" class=\"theme\" \
         aria-pressed=\"false\">Field</button></li>"
    };
}

/// Where a switch canary's script puts the switch: as `theme/hpr.js` does, in the header from
/// 960 px and at the top of the sidebar under it; in the header at every width; or the other
/// way round.
macro_rules! switch_placed {
    () => {
        "<script>(function () { const g = document.getElementById('mdbook-theme-list'); const m = \
         matchMedia('(min-width: 960px)'); const place = function () { if (m.matches) \
         document.querySelector('header').appendChild(g); else \
         document.getElementById('mdbook-sidebar').prepend(g); }; place(); \
         m.addEventListener('change', place); })();</script>"
    };
}
macro_rules! switch_in_header {
    () => {
        "<script>document.querySelector('header').appendChild(\
         document.getElementById('mdbook-theme-list'));</script>"
    };
}
macro_rules! switch_placed_inverted {
    () => {
        "<script>(function () { const g = document.getElementById('mdbook-theme-list'); const m = \
         matchMedia('(min-width: 960px)'); const place = function () { if (m.matches) \
         document.getElementById('mdbook-sidebar').prepend(g); else \
         document.querySelector('header').appendChild(g); }; place(); \
         m.addEventListener('change', place); })();</script>"
    };
}

/// A switch canary's script that loads it as mdBook's does with `theme/hpr.js`: Field saved
/// (mdBook's rust) puts the root in it with Field pressed; another theme saved that the switch
/// doesn't offer is forgotten, the root in the one the system asks for. Nothing presses.
macro_rules! switch_load {
    () => {
        "<script>(function () { let s = null; try { s = \
         localStorage.getItem('mdbook-theme'); } catch (e) { } const r = \
         document.documentElement; if (s === 'rust') { r.classList.remove('light', 'navy'); \
         r.classList.add('rust'); document.querySelectorAll('#mdbook-theme-list \
         button').forEach(function (x) { x.setAttribute('aria-pressed', \
         String(x.textContent.trim() === 'Field')); }); return; } if (s === null || s === \
         'light' || s === 'navy') return; localStorage.removeItem('mdbook-theme'); \
         r.classList.remove('light', 'navy'); \
         r.classList.add(matchMedia('(prefers-color-scheme: dark)').matches ? 'navy' : \
         'light'); })();</script>"
    };
}

/// A switch canary's script that works it as mdBook's does with `theme/hpr.js`: `switch_load!`,
/// then `switch_clicks!`.
macro_rules! switch_works {
    () => {
        concat!(switch_load!(), switch_clicks!())
    };
}

/// A switch canary's script that works it as `theme/hpr.js` did before Field: every saved theme
/// but light and navy forgotten, Field's too; then `switch_clicks!`.
macro_rules! switch_forgets_field {
    () => {
        concat!(
            "<script>(function () { let s = null; try { s = \
             localStorage.getItem('mdbook-theme'); } catch (e) { } if (s === null || s === \
             'light' || s === 'navy') return; localStorage.removeItem('mdbook-theme'); const r \
             = document.documentElement; r.classList.remove('light', 'navy', 'rust'); \
             r.classList.add(matchMedia('(prefers-color-scheme: dark)').matches ? 'navy' : \
             'light'); })();</script>",
            switch_clicks!()
        )
    };
}

/// A switch canary's script that puts the root in a saved theme, as mdBook's does before its
/// own script runs, and doesn't forget one the switch doesn't offer (Field saved is kept and
/// pressed, as `switch_load!` keeps it); then `switch_clicks!`.
macro_rules! switch_keeps {
    () => {
        concat!(
            "<script>try { const s = localStorage.getItem('mdbook-theme'); const r = \
             document.documentElement; if (s === 'rust') { r.classList.remove('light', 'navy'); \
             document.querySelectorAll('#mdbook-theme-list button').forEach(function (x) { \
             x.setAttribute('aria-pressed', String(x.textContent.trim() === 'Field')); }); } if \
             (s) r.classList.add(s); } catch (e) { }</script>",
            switch_clicks!()
        )
    };
}

/// A switch canary's script that presses as mdBook's does: a button pressed puts the root in its
/// theme (Field in rust, Auto in the one the system asks for) and is the one pressed.
macro_rules! switch_clicks {
    () => {
        switch_clicks_as!("'rust'")
    };
}

/// [`switch_clicks!`] with Field putting the root in `$field`, a theme name as a script's string.
macro_rules! switch_clicks_as {
    ($field:expr) => {
        concat!(
            "<script>document.getElementById('mdbook-theme-list').addEventListener('click', \
             function (e) { const b = e.target.closest('button'); if (!b) return; const r = \
             document.documentElement; const n = b.textContent.trim(); const t = n === 'Dark' ? \
             'navy' : n === 'Light' ? 'light' : n === 'Field' ? ",
            $field,
            " : matchMedia('(prefers-color-scheme: dark)').matches ? 'navy' : 'light'; \
             r.classList.remove('light', 'navy', 'rust'); r.classList.add(t); \
             this.querySelectorAll('button').forEach(function (x) { \
             x.setAttribute('aria-pressed', String(x === b)); }); });</script>"
        )
    };
}

/// A page's frame (as [`frame!`] draws it) with the theme switch (`fusionspace.css`, `.fs-seg`,
/// as `theme/hpr.css` draws it) after its sidebar: `$style` added, `$buttons` in the switch,
/// then `$place` placing it and `$work` working it. The header wraps, as the site's does on a
/// phone, so a switch in it at every width fits, and the sidebar opens under 720 px as mdBook's
/// does, the root marked `sidebar-visible`.
macro_rules! switch_frame {
    ($style:expr, $buttons:expr, $place:expr, $work:expr) => {
        frame!(
            concat!(
                "<style>.frame-header { flex-wrap: wrap; } html.sidebar-visible \
                 #mdbook-sidebar { display: block; } #mdbook-theme-list { display: \
                 inline-flex; margin: 0; padding: 0; list-style: none; border: 1px solid \
                 #566079; } #mdbook-theme-list li { display: flex; } #mdbook-theme-list button { \
                 min-height: 44px; padding: 0 12px; font: 400 15px/20px 'Archivo', \
                 'Archivo Fallback', sans-serif; font-variant-numeric: tabular-nums; color: #566079; background: transparent; \
                 border: 0; border-left: 1px solid #566079; } #mdbook-theme-list \
                 li:first-child button { border-left: 0; } #mdbook-theme-list \
                 [aria-pressed=\"true\"] { color: #F3F4F7; background: #0B0F1C; } \
                 html:not(.js) #mdbook-theme-list { display: none; } @media (forced-colors: \
                 active) { #mdbook-theme-list [aria-pressed=\"true\"] { outline: 2px solid \
                 CanvasText; outline-offset: -4px; } } @media print { #mdbook-theme-list { \
                 display: none; } }</style>",
                $style
            ),
            lockup!(),
            concat!(
                sidebar!(),
                "<ul id=\"mdbook-theme-list\" class=\"theme-popup fs-seg\" role=\"group\" \
                 aria-label=\"Theme\">",
                $buttons,
                "</ul>",
                $place,
                $work
            ),
            ""
        )
    };
}

/// Cascadia Mono's two faces from the built site's files, and its fallback family's faces at 400
/// and 600 from the sources given, for the fallback canaries (#468): the page check holds the
/// fallback to the face's widths only on a page that declares the face.
macro_rules! mono_faces {
    ($regular:literal, $bold:literal) => {
        concat!(
            "<style>@font-face { font-family: 'Cascadia Mono'; font-weight: 400; src: \
             url('../fonts/CascadiaMono-Regular.woff2') format('woff2'); } @font-face { \
             font-family: 'Cascadia Mono'; font-weight: 600; src: \
             url('../fonts/CascadiaMono-SemiBold.woff2') format('woff2'); } @font-face { \
             font-family: 'Cascadia Mono Fallback'; font-weight: 400; src: ",
            $regular,
            "; } @font-face { font-family: 'Cascadia Mono Fallback'; font-weight: 600; src: ",
            $bold,
            "; }</style>"
        )
    };
}

/// Text with the site's math face declared, from the built site's file (#892).
macro_rules! math_face {
    ($text:literal) => {
        concat!(
            "<style>@font-face { font-family: 'NewCM Math Subset'; src: \
             url('../fonts/NewCMMathSubset-Book.woff2') format('woff2'); }</style>",
            $text
        )
    };
}

/// A menu bar at the top of a tall page, held there while it isn't stuck, and a script that parks
/// it on a step up the page with `$priority` (#1416).
macro_rules! parked_bar {
    ($priority:literal) => {
        concat!(
            "<style>@media print { #mdbook-menu-bar { display: none; } } \
             #mdbook-menu-bar:not(.sticky) { top: 0 !important; }</style><div \
             style=\"height: 4000px\"></div><div id=\"mdbook-menu-bar\" style=\"position: absolute; \
             left: 0; top: 0; width: 100%; height: 40px; background: #F3F4F7\"></div><script>\
             (function () { var bar = document.getElementById('mdbook-menu-bar'), was = 0; \
             document.addEventListener('scroll', function () { var now = \
             document.scrollingElement.scrollTop; if (now < was) bar.style.setProperty('top', \
             (was - 90) + 'px', ",
            $priority,
            "); was = now; }); })();</script>"
        )
    };
}

/// The canaries ([`Canary`]), loaded on every run before the site's pages.
static CANARIES: [Canary; 260] = [
    Canary {
        file: "canary-ordinary.html",
        what: "an ordinary page, which must pass",
        expect: &[],
        inside: "",
        after: "",
    },
    Canary {
        file: "canary-past.html",
        what: "a label moved past the right edge",
        expect: &[Kind::Wide],
        inside: "",
        after: "<p>A label <span style=\"position: relative; left: 2000px\">moved out</span></p>",
    },
    Canary {
        file: "canary-past-content.html",
        what: "a label moved past the right edge inside the page's content, which scrolls",
        expect: &[Kind::Wide],
        inside: "<p>A label <span style=\"position: relative; left: 2000px\">moved out</span></p>",
        after: "",
    },
    Canary {
        file: "canary-past-clipped.html",
        what: "a label moved past the right edge inside a box that clips it",
        expect: &[Kind::Wide, Kind::Cut],
        inside: "<div style=\"overflow-x: clip\"><p>A label \
                 <span style=\"position: relative; left: 2000px\">moved out</span></p></div>",
        after: "",
    },
    Canary {
        file: "canary-past-left.html",
        what: "a label moved past the left edge inside the page's content",
        expect: &[Kind::Wide],
        inside: "<p>A label <span style=\"position: relative; left: -3000px\">moved out</span></p>",
        after: "",
    },
    Canary {
        file: "canary-cut.html",
        what: "a label cut short by its box",
        expect: &[Kind::Cut],
        inside: "<div style=\"width: 6em; white-space: nowrap; overflow: hidden; \
                 text-overflow: ellipsis\">A label much longer than its box</div>",
        after: "",
    },
    Canary {
        file: "canary-cut-box.html",
        what: "a box with no text, cut at the clip margin of the box with paint containment \
               around it",
        expect: &[Kind::Cut],
        inside: "<div style=\"contain: paint; overflow-clip-margin: 16px; width: 100px\">\
                 <div style=\"width: 176px; height: 20px; border: 2px solid\"></div></div>",
        after: "",
    },
    Canary {
        file: "canary-cut-unpainted.html",
        what: "the same box with nothing drawn in it, which that edge cuts all the same",
        expect: &[Kind::Cut],
        inside: "<div style=\"contain: paint; overflow-clip-margin: 16px; width: 100px\">\
                 <div style=\"width: 176px; height: 20px\"></div></div>",
        after: "",
    },
    Canary {
        file: "canary-cut-picture.html",
        what: "a picture cut by a box around it that hides what reaches past it",
        expect: &[Kind::Cut],
        inside: "<div style=\"overflow: hidden; width: 60px\"><img style=\"max-width: none\" \
                 src=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='90' \
                 height='20'%3E%3C/svg%3E\" alt=\"A picture\"></div>",
        after: "",
    },
    Canary {
        file: "canary-cut-box-within.html",
        what: "a box with no text that reaches into the clip margin of the box around it and no \
               further, which must pass",
        expect: &[],
        inside: "<div style=\"contain: paint; overflow-clip-margin: 16px; width: 100px\">\
                 <div style=\"width: 108px; height: 20px; border: 2px solid\"></div></div>",
        after: "",
    },
    Canary {
        file: "canary-overlap.html",
        what: "two labels drawn over each other",
        expect: &[Kind::Overlap],
        inside: "<div style=\"position: relative; height: 3em\">\
                 <span style=\"position: absolute; left: 0; top: 0\">Apogee 1,234 m</span>\
                 <span style=\"position: absolute; left: 1em; top: 0.2em\">Top speed 210 m/s</span>\
                 </div>",
        after: "",
    },
    // The site's math face, with the spaces `italics.rs` puts after a letter and without them.
    Canary {
        file: "canary-math-script.html",
        what: "a superscript over the arm of the slanted letter it stands on",
        expect: &[Kind::Overlap],
        inside: math_face!(
            "<p>The speed <math><msup><mi>V</mi><mn>2</mn></msup></math> grows.</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-math-accent.html",
        what: "a superscript over the arm of a slanted letter that has a dot over it",
        expect: &[Kind::Overlap],
        inside: math_face!(
            "<p>The rate <math><msup><mover accent=\"true\"><mi>V</mi><mo>˙</mo></mover>\
             <mn>2</mn></msup></math> grows.</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-math-end.html",
        what: "an inline formula whose last letter runs into the space before the next word",
        expect: &[Kind::Overlap],
        inside: math_face!("<p>The speed <math><mi>V</mi></math> the log holds.</p>"),
        after: "",
    },
    Canary {
        file: "canary-math-spaced.html",
        what: "the same two formulas with room after their letters, which must pass",
        expect: &[],
        inside: math_face!(
            "<p>The speeds <math><msup><mi>V</mi><mrow><mspace width=\"0.306em\"/><mn>2</mn></mrow>\
             </msup></math> and <math><mi>V</mi><mspace width=\"0.214em\"/></math> the log holds.</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-past-column.html",
        what: "a figure reaching past a `main` held to 300 px on both sides, inside the page, \
               as the theme lays one out: only the column is off",
        expect: &[Kind::Column],
        inside: "<style>main { overflow-x: visible; max-width: 300px; } \
                 .content { container-type: inline-size; } \
                 .checkbox-label { display: flex; width: 100cqi; \
                 margin-inline: calc((100% - 100cqi) / 2); }</style>",
        after: "",
    },
    Canary {
        file: "canary-past-visible.html",
        what: "a label moved past the right edge of a `main` whose overflow is visible, as \
               mdBook's is",
        expect: &[Kind::Wide, Kind::Column],
        inside: "<style>main { overflow-x: visible; max-width: 300px; } \
                 .content { container-type: inline-size; } \
                 .checkbox-label { display: flex; width: 100cqi; \
                 margin-inline: calc((100% - 100cqi) / 2); }</style>\
                 <p>A label <span style=\"position: relative; left: 2000px\">moved out</span></p>",
        after: "",
    },
    Canary {
        file: "canary-figure-room.html",
        what: "a figure shown at half its size where the page has room for all of it",
        expect: &[Kind::Shrunk],
        inside: concat!(
            "<p><label class=\"checkbox-label\"><input class=\"checkbox-img\" type=\"checkbox\">",
            "<img src=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='200' ",
            "height='40'%3E%3C/svg%3E\" style=\"width: 100px\" alt=\"A figure\">",
            "<span class=\"img-wrapper\"><img src=\"data:image/svg+xml,%3Csvg ",
            "xmlns='http://www.w3.org/2000/svg' width='200' height='40'%3E%3C/svg%3E\" ",
            "alt=\"A figure\"></span></label></p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-figure-no-zoom.html",
        what: "a figure wider than any window, with no zoom to see it at its size",
        expect: &[Kind::Shrunk],
        inside: concat!(
            "<p><img src=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' ",
            "width='4000' height='2000'%3E%3C/svg%3E\" alt=\"A wide figure\"></p>"
        ),
        after: "",
    },
    // The ordinary page's figure, wider than any window, with one thing about its zoom undone.
    Canary {
        file: "canary-figure-zoom-held.html",
        what: "a figure wider than any window whose zoom holds it to the window, as mdBook's \
               own does",
        expect: &[Kind::Shrunk],
        inside: "<style>.checkbox-img:checked ~ .img-wrapper > img { \
                 max-width: calc(100% - 10px); max-height: calc(100% - 10px); }</style>",
        after: "",
    },
    Canary {
        file: "canary-figure-zoom-centered.html",
        what: "a figure wider than any window whose zoom centers it, its left edge out of reach",
        expect: &[Kind::Shrunk],
        inside: "<style>.checkbox-img:checked ~ .img-wrapper { justify-content: center; } \
                 .checkbox-img:checked ~ .img-wrapper > img { margin: 0; }</style>",
        after: "",
    },
    Canary {
        file: "canary-figure-zoom-past.html",
        what: "a figure wider than any window whose zoom reaches past the window's right edge",
        expect: &[Kind::Shrunk],
        inside: "<style>.checkbox-img:checked ~ .img-wrapper { left: 40px; }</style>",
        after: "",
    },
    Canary {
        file: "canary-figure-zoom-covered.html",
        what: "a figure wider than any window whose zoom has a bar over its top left corner",
        expect: &[Kind::Shrunk],
        inside: "<style>.checkbox-label:has(> .checkbox-img:checked)::before { \
                 content: \"Close\"; position: fixed; z-index: 1002; top: 0; left: 0; right: 0; \
                 background: #FFFFFF; }</style>",
        after: "",
    },
    Canary {
        file: "canary-figure-zoom-keys.html",
        what: "a figure wider than any window whose zoom lets the arrow keys through to the \
               page, where mdBook's script turns the page",
        expect: &[Kind::Shrunk],
        inside: "<script>window.hprKeysOff = true;</script>",
        after: "",
    },
    Canary {
        file: "canary-figure-zoom-unsaid.html",
        what: "a figure wider than any window with nothing under it that says it opens at its \
               size",
        expect: &[Kind::Shrunk],
        inside: "<style>.checkbox-label::after { content: none; }</style>",
        after: "",
    },
    Canary {
        file: "canary-figure-zoom-sidebar.html",
        what: "a figure wider than any window whose zoom an open sidebar moves off the window, \
               as mdBook's `transform` on the page does under 620 px",
        expect: &[Kind::Shrunk],
        inside: "<input type=\"checkbox\" id=\"mdbook-sidebar-toggle-anchor\" hidden>\
                 <style>main:has(#mdbook-sidebar-toggle-anchor:checked) { \
                 transform: translateX(300px); }</style>",
        after: "",
    },
    Canary {
        file: "canary-figure-zoom-sidebar-covers.html",
        what: "a figure wider than any window whose zoom's top left corner an open sidebar covers",
        expect: &[Kind::Shrunk],
        inside: "<input type=\"checkbox\" id=\"mdbook-sidebar-toggle-anchor\" hidden>\
                 <div class=\"canary-cover\"></div><style>.canary-cover { display: none; } \
                 #mdbook-sidebar-toggle-anchor:checked ~ .canary-cover { display: block; \
                 position: fixed; top: 0; left: 0; width: 300px; height: 100%; z-index: 1003; \
                 background: #FFFFFF; }</style>",
        after: "",
    },
    Canary {
        file: "canary-figure-zoom-layer.html",
        what: "a figure wider than any window whose zoom opens over its paragraph, not the \
               window, as in a box drawn on a layer of its own",
        expect: &[Kind::Shrunk],
        inside: "<style>p:has(> .checkbox-label) { will-change: transform; }</style>",
        after: "",
    },
    Canary {
        file: "canary-figure-zoom-contained.html",
        what: "a figure wider than any window whose zoom a box with layout containment holds, far \
               down the page: from the page's top, where the box starts, it looks right",
        expect: &[Kind::Shrunk],
        inside: "<style>.content { contain: layout; } .checkbox-img:checked ~ .img-wrapper { \
                 width: 100vw; height: 100vh; } main > h1 { margin-bottom: 3000px; }</style>",
        after: "",
    },
    Canary {
        file: "canary-figure-drawn-zoom.html",
        what: "a figure shown as drawn whose zoom opens over its paragraph, not the window",
        expect: &[Kind::Shrunk],
        inside: concat!(
            "<p style=\"contain: layout\"><label class=\"checkbox-label\"><input class=\"checkbox-img\" ",
            "type=\"checkbox\"><img src=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' ",
            "width='200' height='40'%3E%3C/svg%3E\" alt=\"A figure\"><span class=\"img-wrapper\"><img ",
            "src=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='200' ",
            "height='40'%3E%3C/svg%3E\" alt=\"A figure\"></span></label></p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-color.html",
        what: "a label in a highlighter's green, off the system's roles",
        expect: &[Kind::Color, Kind::Print],
        inside: "<p style=\"color: #008200\">A label in green</p>",
        after: "",
    },
    Canary {
        file: "canary-radius.html",
        what: "a box with rounded corners on screen, square on paper",
        expect: &[Kind::Shape],
        inside: "<style>@media screen { .rounded { border-radius: 8px; } }</style><p \
                 class=\"rounded\" style=\"border: 1px solid #566079\">A rounded box</p>",
        after: "",
    },
    Canary {
        file: "canary-shadow.html",
        what: "a box with a soft shadow",
        expect: &[Kind::Shape, Kind::Print],
        inside: "<p style=\"box-shadow: 0 4px 24px #0B0F1C\">A box with a shadow</p>",
        after: "",
    },
    Canary {
        file: "canary-motion.html",
        what: "a color change over 0.3 s, off the system's durations",
        expect: &[Kind::Motion],
        inside: "<p style=\"transition: color 0.3s ease\">A slow label</p>",
        after: "",
    },
    Canary {
        file: "canary-reduced-motion.html",
        what: "a color change at the system's base duration that doesn't snap with reduced \
               motion set",
        expect: &[Kind::Motion],
        inside: "<p style=\"transition: color 160ms cubic-bezier(0.2, 0, 0, 1)\">A label that \
                 never snaps</p>",
        after: "",
    },
    Canary {
        file: "canary-root.html",
        what: "the page's root element in a highlighter's green, which only a read of `html` sees",
        expect: &[Kind::Color, Kind::Print],
        inside: "<style>html { background: #008200; }</style>",
        after: "",
    },
    Canary {
        file: "canary-filter.html",
        what: "a label tinted by a filter, as mdBook tints its copy icon, whose colors the check \
               can't read",
        expect: &[Kind::Color, Kind::Print],
        inside: "<p style=\"filter: invert(45%)\">A tinted label</p>",
        after: "",
    },
    Canary {
        file: "canary-backdrop.html",
        what: "a label over a blurred backdrop, a filter whose colors the check can't read",
        expect: &[Kind::Color, Kind::Print],
        inside: "<p style=\"backdrop-filter: blur(2px)\">A label over a blur</p>",
        after: "",
    },
    Canary {
        file: "canary-content-image.html",
        what: "an image drawn as a label's `::before`, whose colors the check can't read",
        expect: &[Kind::Color, Kind::Print],
        inside: "<style>.icon::before { content: url(\"data:image/svg+xml,%3Csvg \
                 xmlns='http://www.w3.org/2000/svg' width='16' height='16'%3E%3C/svg%3E\"); }\
                 </style><p class=\"icon\">A label with an icon</p>",
        after: "",
    },
    Canary {
        file: "canary-mark.html",
        what: "a search hit filled in ink, a role, but not the action fill a selection takes",
        expect: &[Kind::Color, Kind::Print],
        inside: "<p>A <mark style=\"color: #F3F4F7; background: #0B0F1C\">search hit</mark> in \
                 ink</p>",
        after: "",
    },
    Canary {
        file: "canary-no-script.html",
        what: "a label in a highlighter's green only for a reader with scripts off, read with \
               the page's `js` class taken off",
        expect: &[Kind::Color],
        inside: "<script>document.documentElement.classList.add('js');</script>\
                 <style>html:not(.js) .bare { color: #008200; }</style>\
                 <p class=\"bare\">Green only without scripts</p>",
        after: "",
    },
    Canary {
        file: "canary-no-script-slow.html",
        what: "a label that turns a highlighter's green 240 ms after scripts are off, keeping its \
               role color until then, and only with a light system: only the light reading with scripts \
               off, made after that transition, sees it",
        expect: &[Kind::Color],
        inside: "<script>document.documentElement.classList.add('js');</script>\
                 <style>.late { transition: color 0s 240ms; } \
                 html:not(.js) .late { color: #008200; } \
                 @media (prefers-color-scheme: dark) { html:not(.js) .late { color: #566079; } }\
                 </style>\
                 <p class=\"late\">Green after a delay</p>",
        after: "",
    },
    Canary {
        file: "canary-navy.html",
        what: "a label in a highlighter's green in the navy theme only, read after the switch \
               mdBook's theme menu makes",
        expect: &[Kind::Color, Kind::Print],
        inside: "<script>document.documentElement.classList.add('js', 'light');</script>\
                 <link rel=\"stylesheet\" id=\"mdbook-tomorrow-night-css\" href=\"data:text/css,\">\
                 <style>.navy { color-scheme: dark; } .navy mark { color: #0B0F1C; background: #768DF5; } \
                 .navy ::selection { background-color: rgb(118 141 245 / 0.22); } \
                 .navy .green { color: #008200; } @media screen { .rust, .rust body { background: \
                 #FFFFFF; } }</style>\
                 <p class=\"green\">Green only in navy</p>",
        after: "",
    },
    Canary {
        file: "canary-field.html",
        what: "a panel in the light theme's rule color in the field theme only, read after the \
               switch mdBook's theme menu makes",
        expect: &[Kind::Color],
        inside: "<script>document.documentElement.classList.add('js', 'light');</script>\
                 <link rel=\"stylesheet\" id=\"mdbook-tomorrow-night-css\" href=\"data:text/css,\">\
                 <style>@media screen { .navy { color-scheme: dark; } .navy mark { color: #0B0F1C; \
                 background: #768DF5; } .navy ::selection { background-color: rgb(118 141 245 / \
                 0.22); } .rust, .rust body { background: #FFFFFF; } .rust .panel { background: \
                 #D6DAE4; } }</style>\
                 <p class=\"panel\">Light's rule color only in field</p>",
        after: "",
    },
    Canary {
        file: "canary-motion-snaps.html",
        what: "a color change at the system's base duration that snaps with reduced motion set, \
               which must pass",
        expect: &[],
        inside: "<style>.snaps { transition: color 160ms cubic-bezier(0.2, 0, 0, 1); } \
                 @media (prefers-reduced-motion: reduce) { .snaps { transition-duration: 0s; } }\
                 </style><p class=\"snaps\">A label that snaps</p>",
        after: "",
    },
    Canary {
        file: "canary-type-code-heading.html",
        what: "code in a heading and in a column head at their size, as the system's theme \
               sets it, which must pass",
        expect: &[],
        inside: "<h3 style=\"font: 600 16px/24px 'Archivo', 'Archivo Fallback', sans-serif; \
                 font-variant-numeric: tabular-nums\">A heading with <code style=\"font-size: \
                 inherit; line-height: inherit\">code</code></h3><table><thead><tr><th \
                 style=\"font: 600 13px/18px 'Archivo', 'Archivo Fallback', sans-serif; \
                 font-variant-numeric: tabular-nums\">A head with <code style=\"font-size: \
                 inherit; line-height: inherit\">code</code></th></tr></thead><tbody><tr><td>A \
                 cell</td></tr></tbody></table>",
        after: "",
    },
    Canary {
        file: "canary-type-code-heading-size.html",
        what: "code in a heading at a level of its own, 15 px on 20 px lines in a 16 px heading",
        expect: &[Kind::Type],
        inside: "<h3 style=\"font: 600 16px/24px 'Archivo', 'Archivo Fallback', sans-serif; \
                 font-variant-numeric: tabular-nums\">A heading with <code style=\"font-size: \
                 15px; line-height: 20px\">code</code></h3>",
        after: "",
    },
    Canary {
        file: "canary-type-code-body.html",
        what: "code in a paragraph at a heading's 16 px on 24 px lines",
        expect: &[Kind::Type],
        inside: "<p>Text with <code style=\"font-size: 16px; line-height: 24px\">code</code>\
                 </p>",
        after: "",
    },
    Canary {
        file: "canary-type-size.html",
        what: "a label at 17 px, between the system's sizes",
        expect: &[Kind::Type],
        inside: "<p style=\"font-size: 17px\">A label at 17 px</p>",
        after: "",
    },
    Canary {
        file: "canary-type-line.html",
        what: "a paragraph at 16 px on mdBook's 1.45 em line, 23.2 px, not the system's 24",
        expect: &[Kind::Type],
        inside: "<p style=\"line-height: 1.45em\">A paragraph on mdBook's line height</p>",
        after: "",
    },
    Canary {
        file: "canary-type-quote.html",
        what: "an apostrophe drawn as an opening quote straight after inline code, as smart \
               punctuation curled \"`hpr`'s\" (#932)",
        expect: &[Kind::Type],
        inside: "<p>The <code>hpr</code>‘s help</p>",
        after: "",
    },
    Canary {
        file: "canary-type-quote-emphasis.html",
        what: "an apostrophe drawn as an opening quote after emphasis, a comment between (#932)",
        expect: &[Kind::Type],
        inside: "<p>The <em>Tube fin rocket</em><!-- a note -->‘s margin</p>",
        after: "",
    },
    Canary {
        file: "canary-type-quote-footnote.html",
        what: "an apostrophe drawn as an opening quote after a footnote's mark (#932)",
        expect: &[Kind::Type],
        inside: "<p>A note<sup class=\"footnote-reference\"><a href=\"#\">1</a></sup>‘s end</p>",
        after: "",
    },
    Canary {
        file: "canary-type-quote-closed.html",
        what: "apostrophes after inline code and a link, and quotes opened after a space or \
               before a span, which must pass",
        expect: &[],
        inside: "<p>The <code>hpr</code>’s help and <em>emphasis</em> ‘quoted’, then \
                 <a href=\"#\">a link</a>’s end, ‘quoted <code>x</code>’ and \
                 <code>a</code> “b”</p>",
        after: "",
    },
    Canary {
        file: "canary-type-family.html",
        what: "a label in a serif, neither of the system's families",
        expect: &[Kind::Type],
        inside: "<p style=\"font-family: Georgia, serif\">A label in a serif</p>",
        after: "",
    },
    Canary {
        file: "canary-type-fallback.html",
        what: "a label in Archivo with no metric-matched fallback second in its stack",
        expect: &[Kind::Type],
        inside: "<p style=\"font-family: 'Archivo', sans-serif\">A label without its fallback</p>",
        after: "",
    },
    Canary {
        file: "canary-type-fallback-matched.html",
        what: "Cascadia Mono with fallback faces at its own widths, at 400 and 600, which must pass",
        expect: &[],
        inside: concat!(
            mono_faces!(
                "url('../fonts/CascadiaMono-Regular.woff2')",
                "url('../fonts/CascadiaMono-SemiBold.woff2')"
            ),
            "<p>A page whose fallback is matched</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-type-fallback-width.html",
        what: "Cascadia Mono's fallback face at weight 400 drawn at a system font's own widths, \
               unscaled, 2.4% to 2.75% wider than the face, so a nearly full line can rewrap \
               when the face arrives (#468)",
        expect: &[Kind::Type],
        inside: concat!(
            mono_faces!(
                "local('Menlo Regular'), local('DejaVu Sans Mono'), local('Liberation Mono'), \
                 local('Courier New')",
                "url('../fonts/CascadiaMono-SemiBold.woff2')"
            ),
            "<p>A page whose fallback is unscaled</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-type-fallback-bold.html",
        what: "Cascadia Mono's fallback face at weight 600, the titles' and the status chip's, \
               drawn at a system font's own widths, unscaled (#468)",
        expect: &[Kind::Type],
        inside: concat!(
            mono_faces!(
                "url('../fonts/CascadiaMono-Regular.woff2')",
                "local('Menlo Bold'), local('DejaVu Sans Mono Bold'), local('Liberation Mono \
                 Bold'), local('Courier New Bold')"
            ),
            "<p>A page whose bold fallback is unscaled</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-type-figures.html",
        what: "a number in Archivo without tabular figures",
        expect: &[Kind::Type],
        inside: "<p style=\"font-variant-numeric: normal\">Apogee 1,234 m</p>",
        after: "",
    },
    Canary {
        file: "canary-type-capitals.html",
        what: "a sentence of body text in capitals",
        expect: &[Kind::Type],
        inside: "<p style=\"text-transform: uppercase\">A sentence in capitals</p>",
        after: "",
    },
    Canary {
        file: "canary-type-weight.html",
        what: "a label at weight 300, lighter than the system's lightest",
        expect: &[Kind::Type],
        inside: "<p style=\"font-weight: 300\">A light label</p>",
        after: "",
    },
    Canary {
        file: "canary-type-pseudo.html",
        what: "text drawn as a label's `::after` at 11 px, below the system's smallest",
        expect: &[Kind::Type],
        inside: "<style>.tagged::after { content: \" new\"; font-size: 11px; }</style>\
                 <p class=\"tagged\">A label</p>",
        after: "",
    },
    Canary {
        file: "canary-nav-font.html",
        what: "a chapter link in Cascadia Mono 14, not the navigation's Archivo 15",
        expect: &[Kind::Type],
        inside: "<ol class=\"chapter\"><li><a href=\"#\" style=\"font: 14px/20px 'Cascadia \
                 Mono', 'Cascadia Mono Fallback', monospace\">A chapter in Cascadia \
                 Mono</a></li></ol>",
        after: "",
    },
    Canary {
        file: "canary-nav-current.html",
        what: "the current page's link with no underline",
        expect: &[Kind::Type],
        inside: "<ol class=\"chapter\"><li><a class=\"active\" href=\"#\" style=\"font: 15px/20px \
                 'Archivo', 'Archivo Fallback', sans-serif; font-variant-numeric: tabular-nums; \
                 text-decoration: none\">The current page</a></li></ol>",
        after: "",
    },
    Canary {
        file: "canary-nav-thin.html",
        what: "the current page's link underlined 1 px, not 2",
        expect: &[Kind::Type],
        inside: "<ol class=\"chapter\"><li><a class=\"active\" href=\"#\" style=\"font: 15px/20px \
                 'Archivo', 'Archivo Fallback', sans-serif; font-variant-numeric: tabular-nums; \
                 text-decoration: underline 1px\">The current \
                 page</a></li></ol>",
        after: "",
    },
    Canary {
        file: "canary-type-sup.html",
        what: "a superscript at 11 px, below the system's smallest",
        expect: &[Kind::Type],
        inside: "<p>An area in m<sup style=\"font-size: 11px\">2</sup></p>",
        after: "",
    },
    Canary {
        file: "canary-math-wide.html",
        what: "a formula wider than any column, in a box that scrolls sideways, which hides its \
               end from the window's check",
        expect: &[Kind::Math],
        inside: "<div style=\"overflow-x: auto\"><p>The sum <math><mi>a</mi><mo>+</mo>\
                 <mspace width=\"1400px\"></mspace><mi>b</mi></math> grows.</p></div>",
        after: "",
    },
    Canary {
        file: "canary-narrow.html",
        what: "prose held to 10 em by a max-width of its own, narrower than its column",
        expect: &[Kind::Narrow],
        inside: concat!(
            "<style>main p.held { max-width: 10em; }</style><p class=\"held\">",
            prose!(),
            "</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-narrow-width.html",
        what: "prose held to 10 em by a width of its own, with no max-width",
        expect: &[Kind::Narrow],
        inside: concat!(
            "<style>main p.held { max-width: none; width: 10em; }</style><p class=\"held\">",
            prose!(),
            "</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-narrow-box.html",
        what: "prose in a box held to 10 em and centered in the column by its margins",
        expect: &[Kind::Narrow],
        inside: concat!(
            "<div style=\"max-width: 10em; margin-inline: auto\"><p>",
            prose!(),
            "</p></div>"
        ),
        after: "",
    },
    Canary {
        file: "canary-narrow-percent.html",
        what: "prose held to a fifth of its column by a max-width in percent",
        expect: &[Kind::Narrow],
        inside: concat!(
            "<style>main p.held { max-width: 20%; }</style><p class=\"held\">",
            prose!(),
            "</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-fill-scrollbar.html",
        what: "prose filling its column beside a classic scrollbar on `.content` that takes 15 px \
               of the right gutter, which must pass",
        expect: &[],
        inside: concat!(
            "<style>.content { overflow-y: scroll; padding-right: 1px; } \
             @media (min-width: 720px) { .content { padding-right: 17px; } } \
             .content::-webkit-scrollbar { width: 15px; } \
             .content::-webkit-scrollbar-thumb { background: #5A6275; }</style><p>",
            prose!(),
            "</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-fill-indent.html",
        what: "prose indented by a margin and padding of its own, which takes the rest of its \
               column and must pass",
        expect: &[],
        inside: concat!(
            "<style>main p.held { margin-left: 2em; padding-left: 1em; }</style>\
             <p class=\"held\">",
            prose!(),
            "</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-fill.html",
        what: "prose filling its column: paragraphs, a list, a definition list's margin, and \
               paragraphs in a grid's cells and a flex box's items, sized by their parents, \
               which must pass",
        expect: &[],
        inside: concat!(
            "<p>",
            prose!(),
            "</p><ul><li>",
            prose!(),
            "</li></ul><dl><dt>Drag</dt><dd>",
            prose!(),
            "</dd></dl><div style=\"display: grid; grid-template-columns: 6em minmax(0, 1fr); \
             gap: 1em\"><p>Apogee</p><p>",
            prose!(),
            "</p></div><div style=\"display: flex; gap: 1em\"><p>Burnout</p><p>Coast</p></div>"
        ),
        after: "",
    },
    Canary {
        file: "canary-column.html",
        what: "mdBook's own 750 px column, narrower than the system's 1,120 px",
        expect: &[Kind::Column],
        inside: "<style>main { max-width: 750px; } \
                 main > p:has(> .checkbox-label) { display: none; }</style>",
        after: "",
    },
    Canary {
        file: "canary-column-wide.html",
        what: "a column let run the pane's width, past the system's 1,120 px",
        expect: &[Kind::Column],
        inside: "<style>main { max-width: none; }</style>",
        after: "",
    },
    Canary {
        file: "canary-flush-left.html",
        what: "a 200 px column flush left beside the sidebar instead of centered",
        expect: &[Kind::Column, Kind::Gutter],
        inside: "<style>main { max-width: 200px; margin-inline: 0; } \
                 main > p:has(> .checkbox-label) { display: none; }</style>",
        after: "",
    },
    Canary {
        file: "canary-reading.html",
        what: "a page that declares the reading scale and grows its type with the window as the \
               scale does, which must pass",
        expect: &[],
        inside: concat!(
            "<style>.content { --fs-text: clamp(1rem, 0.777778rem + 0.347222vw, 1.125rem); ",
            "font-size: var(--fs-text); line-height: calc(var(--fs-text) * 1.5); } ",
            ".content h1 { font-size: calc(var(--fs-text) * 1.75); ",
            "line-height: calc(var(--fs-text) * 2); } .content code, .content pre { ",
            "font-size: calc(var(--fs-text) * 0.875); line-height: calc(var(--fs-text) * 1.25); ",
            "}</style>"
        ),
        after: "",
    },
    Canary {
        file: "canary-reading-off.html",
        what: "a page that declares a reading scale off the system's: its text at 20/30 at every \
               width",
        expect: &[Kind::Type],
        inside: "<style>.content { --fs-text: 20px; font-size: var(--fs-text); \
                 line-height: calc(var(--fs-text) * 1.5); }</style>",
        after: "",
    },
    Canary {
        file: "canary-notes.html",
        what: "a trust note, a note, a caution and a warning drawn as the system draws them, \
               which must pass",
        expect: &[],
        inside: NOTES_OK,
        after: "",
    },
    Canary {
        file: "canary-note-quote.html",
        what: "a quote block in `main`, not a note",
        expect: &[Kind::Note],
        inside: "<blockquote><p>A plain quote block.</p></blockquote>",
        after: "",
    },
    Canary {
        file: "canary-note-word.html",
        what: "a caution whose strip says Note",
        expect: &[Kind::Note],
        inside: NOTES_WRONG_WORD,
        after: "",
    },
    Canary {
        file: "canary-note-type.html",
        what: "a note whose signal word is set in body type, not a note's heading",
        expect: &[Kind::Note],
        inside: NOTES_TYPE,
        after: "",
    },
    Canary {
        file: "canary-note-signal-case.html",
        what: "a caution whose signal word is set in sentence case, not the safety label's capitals",
        expect: &[Kind::Note],
        inside: NOTES_SIGNAL_CASE,
        after: "",
    },
    Canary {
        file: "canary-note-signal-narrow.html",
        what: "a warning whose signal word is set at 600 and 100% wide, not in the wide cut",
        expect: &[Kind::Note],
        inside: NOTES_SIGNAL_NARROW,
        after: "",
    },
    Canary {
        file: "canary-note-trust-caps.html",
        what: "a trust note whose heading is set in capitals, not sentence case",
        expect: &[Kind::Note],
        inside: NOTES_TRUST_CAPS,
        after: "",
    },
    Canary {
        file: "canary-note-no-rule.html",
        what: "a trust note whose strip has no rule under it, and no fill",
        expect: &[Kind::Note],
        inside: NOTES_NO_RULE,
        after: "",
    },
    Canary {
        file: "canary-note-warning-unfilled.html",
        what: "a warning whose strip has a rule but not the danger fill",
        expect: &[Kind::Note],
        inside: NOTES_WARNING_UNFILLED,
        after: "",
    },
    Canary {
        file: "canary-note-caution-unfilled.html",
        what: "a caution whose strip has a rule but not the caution fill",
        expect: &[Kind::Note],
        inside: NOTES_CAUTION_UNFILLED,
        after: "",
    },
    Canary {
        file: "canary-note-warning-thin.html",
        what: "a warning bordered 1 px, not 2 px",
        expect: &[Kind::Note],
        inside: NOTES_WARNING_THIN,
        after: "",
    },
    Canary {
        file: "canary-note-no-left.html",
        what: "a note with no border on its left",
        expect: &[Kind::Note],
        inside: NOTES_NO_LEFT,
        after: "",
    },
    Canary {
        file: "canary-note-no-right.html",
        what: "a note with no border on its right",
        expect: &[Kind::Note],
        inside: NOTES_NO_RIGHT,
        after: "",
    },
    Canary {
        file: "canary-note-dashed-top.html",
        what: "a note whose top border is dashed",
        expect: &[Kind::Note],
        inside: NOTES_DASHED_TOP,
        after: "",
    },
    Canary {
        file: "canary-note-dashed-bottom.html",
        what: "a note whose bottom border is dashed",
        expect: &[Kind::Note],
        inside: NOTES_DASHED_BOTTOM,
        after: "",
    },
    Canary {
        file: "canary-note-body-first.html",
        what: "a note whose body comes before its head",
        expect: &[Kind::Note],
        inside: NOTES_BODY_FIRST,
        after: "",
    },
    Canary {
        file: "canary-note-below.html",
        what: "a note whose strip sits below its message",
        expect: &[Kind::Note],
        inside: NOTES_BELOW,
        after: "",
    },
    Canary {
        file: "canary-squeezed.html",
        what: "a code block in a box held to 10 em, scrolling sideways, its line kept whole",
        expect: &[Kind::Squeezed],
        inside: "<div style=\"max-width: 10em\"><pre><code style=\"white-space: pre\">let \
                 speed_m_per_s = drag_coefficient * reference_area_m2;</code></pre></div>",
        after: "",
    },
    Canary {
        file: "canary-code-scrolls.html",
        what: "a code block that keeps its long line whole, where code wraps, and scrolls \
               sideways",
        expect: &[Kind::Scrolls],
        inside: "<pre><code style=\"white-space: pre\">let thrust_to_weight_at_rail_exit = \
                 average_thrust_n / (liftoff_mass_kg * standard_gravity_m_per_s2); // a line \
                 longer than the column at every width, from 320 to 1,920 px, kept whole by its \
                 style</code></pre>",
        after: "",
    },
    Canary {
        file: "canary-focus-cut.html",
        what: "a link at the side of a box that hides what passes it, its ring cut there",
        expect: &[Kind::Focus],
        inside: "<div style=\"overflow: hidden\"><a href=\"#\" style=\"display: \
                 inline-block\">A link at a box's side</a></div>",
        after: "",
    },
    Canary {
        file: "canary-focus-top.html",
        what: "a link at the window's top, its ring cut there, as the header's buttons were",
        expect: &[Kind::Focus],
        inside: "<a href=\"#\" aria-label=\"A link at the window's top\" style=\"position: \
                 absolute; top: 0; left: 40px; display: block; width: 24px; height: \
                 4px\"></a>",
        after: "",
    },
    Canary {
        file: "canary-focus-bottom.html",
        what: "a page with no scroll padding at its bottom, so a link the keyboard scrolls in \
               there has its ring cut",
        expect: &[Kind::Focus],
        inside: "<style>html { scroll-padding-bottom: 0 !important; }</style>",
        after: "",
    },
    Canary {
        file: "canary-focus-scrollbox.html",
        what: "a link at the side of a box that scrolls sideways with 1 px of padding, at the \
               end of its scroll, its ring cut there, as the content's box cut every ring at \
               320 px",
        expect: &[Kind::Focus],
        inside: "<div style=\"overflow-x: auto; padding-left: 1px\"><a href=\"#\" \
                 style=\"display: inline-block\">A link at a scrolling box's side</a></div>",
        after: "",
    },
    Canary {
        file: "canary-table-scrolls.html",
        what: "a table whose cell holds a box 2,000 px wide, so even stacked it scrolls sideways",
        expect: &[Kind::Scrolls],
        inside: "<div class=\"table-wrapper scroll\"><table><thead><tr><th>part</th><th>note</th></tr>\
                 </thead><tbody><tr><td>fin</td><td><span style=\"display: inline-block; \
                 width: 2000px\">wide</span></td></tr></tbody></table></div>",
        after: "",
    },
    Canary {
        file: "canary-gutter-right.html",
        what: "a right gutter of 56 px, wider than the left, which is the system's",
        expect: &[Kind::Gutter],
        inside: "<style>.content { padding-right: 56px !important; }</style>",
        after: "",
    },
    Canary {
        file: "canary-gutter.html",
        what: "mdBook's 20 px gutters, wider than a phone's 16 px and narrower than 32 px from \
               720 px, on a column let run the pane's width, where they show at every width",
        expect: &[Kind::Column, Kind::Gutter],
        inside: "<style>.content { padding: 0 20px !important; } main { max-width: none; }</style>",
        after: "",
    },
    Canary {
        file: "canary-contrast.html",
        what: "a label in the system's faint ink on the canvas, at 2.35 : 1, on screen only",
        expect: &[Kind::Contrast],
        inside: "<style>@media screen { .faint { color: #98A1B8; } }</style><p \
                 class=\"faint\">A faint label</p>",
        after: "",
    },
    Canary {
        file: "canary-contrast-faded.html",
        what: "a paragraph of ink faded to half by its opacity, at 3.51 : 1",
        expect: &[Kind::Contrast, Kind::Print],
        inside: "<p style=\"opacity: 0.5\">A faded paragraph</p>",
        after: "",
    },
    Canary {
        file: "canary-contrast-large.html",
        what: "a 28 px title of ink faded to half, at 3.51 : 1, over large text's 3 : 1, which \
               must pass",
        expect: &[],
        inside: "<p style=\"font: 600 28px/32px 'Cascadia Mono', 'Cascadia Mono Fallback', monospace; opacity: 0.5\">A \
                 faded title</p>",
        after: "",
    },
    Canary {
        file: "canary-focus.html",
        what: "a link whose keyboard focus draws no ring",
        expect: &[Kind::Focus],
        inside: "<style>.bare:focus-visible { outline: none; }</style>\
                 <p><a class=\"bare\" href=\"#\">A link without a ring</a></p>",
        after: "",
    },
    Canary {
        file: "canary-focus-auto.html",
        what: "a link whose keyboard focus draws the browser's own ring, as mdBook leaves it",
        expect: &[Kind::Focus],
        inside: "<style>.own:focus-visible { outline: auto; }</style>\
                 <p><a class=\"own\" href=\"#\">A link with the browser's ring</a></p>",
        after: "",
    },
    Canary {
        file: "canary-focus-hidden.html",
        what: "a hidden checkbox whose ring, drawn on the picture after it, is the browser's own, \
               as mdBook's zoom draws it",
        expect: &[Kind::Focus],
        inside: "<style>.zoom:focus-visible + img { outline: auto; }</style>\
                 <p><label><input class=\"checkbox-img zoom\" type=\"checkbox\"><img \
                 src=\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='40' \
                 height='20'%3E%3C/svg%3E\" alt=\"A small figure\"></label></p>",
        after: "",
    },
    Canary {
        file: "canary-forced-fill.html",
        what: "a box set apart from the canvas by its fill alone, which forced colors erase",
        expect: &[Kind::Forced],
        inside: "<div style=\"background: #FFFFFF; padding: 8px 0\"><p>A layer drawn by its \
                 fill</p></div>",
        after: "",
    },
    Canary {
        file: "canary-forced-border.html",
        what: "a box set apart by its fill, with a border in forced colors, which must pass",
        expect: &[],
        inside: "<style>@media (forced-colors: active) { .layer { border: 1px solid CanvasText; } }\
                 </style><div class=\"layer\" style=\"background: #FFFFFF; padding: 8px 0\"><p>A \
                 layer with a border</p></div>",
        after: "",
    },
    Canary {
        file: "canary-forced-icon.html",
        what: "an inline icon drawn in a fill of its own, not its text color",
        expect: &[Kind::Forced],
        inside: "<p>An icon <svg fill=\"currentColor\" width=\"16\" height=\"16\" viewBox=\"0 0 16 \
                 16\"><rect width=\"16\" height=\"16\" fill=\"#3350D6\"/></svg> in a fill of its \
                 own</p>",
        after: "",
    },
    Canary {
        file: "canary-forced-mask.html",
        what: "an icon painted through a mask in its text color, which forced colors repaint in \
               the canvas color",
        expect: &[Kind::Forced],
        inside: "<style>.masked::before { content: \"\"; display: inline-block; width: 16px; \
                 height: 16px; background-color: currentColor; \
                 -webkit-mask: url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'/%3E\"); \
                 mask: url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'/%3E\"); }\
                 </style><p class=\"masked\">A label with a masked icon</p>",
        after: "",
    },
    Canary {
        file: "canary-forced-mask-kept.html",
        what: "an icon painted through a mask that keeps its own colors in forced colors, which \
               must pass",
        expect: &[],
        inside: "<style>.masked::before { content: \"\"; display: inline-block; width: 16px; \
                 height: 16px; background-color: currentColor; \
                 -webkit-mask: url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'/%3E\"); \
                 mask: url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'/%3E\"); } \
                 @media (forced-colors: active) { .masked::before { forced-color-adjust: none; \
                 background-color: ButtonText; } }</style><p class=\"masked\">A label with a \
                 masked icon</p>",
        after: "",
    },
    Canary {
        file: "canary-sticky.html",
        what: "a 60 px bar fixed to the window's top with no `scroll-padding-top`",
        expect: &[Kind::Sticky],
        // Put away on paper, as the site's own bar is, so that only the sticky reading finds it.
        inside: "<style>@media print { .bar { display: none; } }</style>",
        after: "<div class=\"bar\" style=\"position: fixed; top: 0; left: 0; right: 0; \
                height: 60px; background: #F3F4F7\"></div>",
    },
    Canary {
        file: "canary-sticky-carried.html",
        what: "a box fixed to the window's corner inside a box with `will-change: transform`, \
               which carries it with the page",
        expect: &[Kind::Sticky],
        inside: "<style>@media print { .pin { display: none; } }</style><div style=\"will-change: \
                 transform\"><div class=\"pin\" style=\"position: fixed; bottom: 16px; right: \
                 16px; width: 40px; height: 40px; background: #F3F4F7\"></div></div>",
        after: "",
    },
    Canary {
        file: "canary-sticky-padded.html",
        what: "a 60 px bar fixed to the window's top over a 60 px `scroll-padding-top`, which \
               must pass",
        expect: &[],
        inside: "<style>html { scroll-padding-top: 60px; } @media print { .bar { display: none; \
                 } }</style>",
        after: "<div class=\"bar\" style=\"position: fixed; top: 0; left: 0; right: 0; \
                height: 60px; background: #F3F4F7\"></div>",
    },
    Canary {
        file: "canary-smooth.html",
        what: "a title whose click asks for a smooth scroll to the top, as mdBook's script does",
        expect: &[Kind::Motion],
        inside: "<p class=\"menu-title\">A title</p><script>document.querySelector('.menu-title')\
                 .addEventListener('click', function () { document.scrollingElement.scrollTo({ \
                 top: 0, behavior: 'smooth' }); });</script>",
        after: "",
    },
    Canary {
        file: "canary-icon-small.html",
        what: "an icon drawn at 13 px, as mdBook draws its menu bar's glyphs",
        expect: &[Kind::Icon],
        inside: concat!(
            "<p><span class=fa-svg>",
            icon!("13px", "13px"),
            "</span></p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-icon-oblong.html",
        what: "an icon 24 px wide and 20 px high",
        expect: &[Kind::Icon],
        inside: concat!(
            "<p><span class=fa-svg>",
            icon!("24px", "20px"),
            "</span></p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-icon-sized.html",
        what: "icons drawn at 16, 20 and 24 px, and one at 13 px not drawn, which must pass",
        expect: &[],
        inside: concat!(
            "<p><span class=fa-svg>",
            icon!("16px", "16px"),
            "</span><span class=fa-svg>",
            icon!("20px", "20px"),
            "</span><span class=fa-svg>",
            icon!("24px", "24px"),
            "</span><span class=fa-svg style=\"display: none\">",
            icon!("13px", "13px"),
            "</span></p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-selection-default.html",
        what: "selected text with no color of the page's, as the browser reports a page without \
               the rule: transparent",
        expect: &[Kind::Selection],
        inside: "<style>::selection { background-color: initial !important; }</style>",
        after: "",
    },
    Canary {
        file: "canary-icon-zero.html",
        what: "an icon drawn at 0 px, as one whose size rule is lost inside a box of no font size",
        expect: &[Kind::Icon],
        inside: concat!("<p><span class=fa-svg>", icon!("0px", "0px"), "</span></p>"),
        after: "",
    },
    Canary {
        file: "canary-selection-color.html",
        what: "selected text on the danger role at 22 %, the right opacity in the wrong color",
        expect: &[Kind::Selection],
        inside: "<style>::selection { background-color: rgb(172 0 30 / 0.22) !important; }</style>",
        after: "",
    },
    Canary {
        file: "canary-selection-opaque.html",
        what: "selected text on the action role, opaque",
        expect: &[Kind::Selection],
        inside: "<style>::selection { background-color: #3350D6 !important; }</style>",
        after: "",
    },
    Canary {
        file: "canary-frame.html",
        what: "a page's frame drawn as the system's, which must pass",
        expect: &[],
        inside: "",
        after: frame!("", lockup!(), sidebar!(), ""),
    },
    Canary {
        file: "canary-lockup-small.html",
        what: "a lockup 20 px tall",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>.fs-lockup { height: 20px !important; }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-lockup-action.html",
        what: "a lockup in the action role, not the ink",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>.fs-logo { color: #3350D6 !important; }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-lockup-cut.html",
        what: "a lockup cut by a box 60 px wide",
        expect: &[Kind::Header, Kind::Cut],
        inside: "",
        after: frame!(
            "",
            concat!(
                "<span style=\"display: inline-block; width: 60px; overflow: hidden\">",
                lockup!(),
                "</span>"
            ),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-lockup-crowded.html",
        what: "a lockup with the product's name 2 px from it, inside its clear space",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>.fs-logo { gap: 2px !important; }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-menu-none.html",
        what: "no menu button at any width, so nothing puts the sidebar away from 720 px",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>#mdbook-sidebar-toggle { display: none !important; }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-away.html",
        what: "a sidebar its menu button puts away and brings back, and a drag to the window's \
               side puts away, as mdBook's, which must pass",
        expect: &[],
        inside: "",
        after: frame!("", lockup!(), put_away!("true", "true"), ""),
    },
    Canary {
        file: "canary-sidebar-stuck.html",
        what: "a menu button that leaves the sidebar drawn, pressed at the width that reads print",
        expect: &[Kind::Header],
        inside: "",
        after: frame!("", lockup!(), put_away!("false", "true"), ""),
    },
    Canary {
        file: "canary-menu-unreached.html",
        what: "a menu button out of the tab order, as mdBook's label is, read once a run at the \
               width that follows links to headings",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "",
            lockup!(),
            put_away!("true", "true"),
            "<script>document.getElementById('mdbook-sidebar-toggle').tabIndex = -1;</script>"
        ),
    },
    Canary {
        file: "canary-menu-key-dead.html",
        what: "a menu button in the tab order that Enter and Space don't press, read once a run \
               at the width that follows links to headings",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "",
            lockup!(),
            put_away!("true", "true"),
            "<script>document.getElementById('mdbook-sidebar-toggle').addEventListener(\
             'keydown', function (e) { e.stopImmediatePropagation(); }, true);</script>"
        ),
    },
    Canary {
        file: "canary-menu-lifted.html",
        what: "a menu bar that takes the `top` mdBook's script gives it when not stuck, so it \
               stays over the page where the reader turned to scroll down",
        expect: &[Kind::Sticky],
        inside: "<style>@media print { #mdbook-menu-bar { display: none; } }</style><div \
                 id=\"mdbook-menu-bar\" style=\"position: relative; height: 40px; background: \
                 #F3F4F7\"></div>",
        after: "",
    },
    Canary {
        file: "canary-menu-held.html",
        what: "a menu bar held at the page's top when not stuck, as `hpr.css` holds the site's, \
               which must pass",
        expect: &[],
        inside: "<style>@media print { #mdbook-menu-bar { display: none; } } \
                 #mdbook-menu-bar:not(.sticky) { top: 0 !important; }</style><div \
                 id=\"mdbook-menu-bar\" style=\"position: relative; height: 40px; background: \
                 #F3F4F7\"></div>",
        after: "",
    },
    // A page tall enough to jump up, under a script that parks the bar as mdBook's does: its height
    // and 50 px above where the page was. Where the parked place is `!important` it outranks the
    // stylesheet's hold, which a reading of the stylesheet alone wouldn't see.
    Canary {
        file: "canary-menu-parked.html",
        what: "a menu bar left in the middle of the window by one long step up the page",
        expect: &[Kind::Sticky],
        inside: parked_bar!("'important'"),
        after: "",
    },
    Canary {
        file: "canary-menu-parked-held.html",
        what: "a menu bar the same script parks, held at the page's top while it isn't stuck, \
               which must pass",
        expect: &[],
        inside: parked_bar!("''"),
        after: "",
    },
    Canary {
        file: "canary-sidebar-undragged.html",
        what: "a drag to the window's side that leaves the sidebar drawn, at the width that reads \
               print",
        expect: &[Kind::Header],
        inside: "",
        after: frame!("", lockup!(), put_away!("true", "false"), ""),
    },
    Canary {
        file: "canary-search.html",
        what: "a search field that opens in the column, 16 px above the page, which must pass",
        expect: &[],
        inside: "",
        after: search!("", "main"),
    },
    Canary {
        file: "canary-search-touching.html",
        what: "a search field that opens with nothing between it and the page, as mdBook's",
        expect: &[Kind::Header],
        inside: "",
        after: search!(
            "<style>#mdbook-search-wrapper { padding-bottom: 0; }</style>",
            "main"
        ),
    },
    Canary {
        file: "canary-search-close.html",
        what: "a search field that opens 12 px above the page",
        expect: &[Kind::Header],
        inside: "",
        after: search!(
            "<style>#mdbook-search-wrapper { padding-bottom: 12px; }</style>",
            "main"
        ),
    },
    Canary {
        file: "canary-search-undrawn.html",
        what: "a search field that stays hidden when its button opens it",
        expect: &[Kind::Header],
        inside: "",
        after: search!(
            "<style>#mdbook-search-wrapper:not(.hidden) { display: none; }</style>",
            "main"
        ),
    },
    Canary {
        file: "canary-search-wide.html",
        what: "a search field that opens across the page's padding, wider than the column",
        expect: &[Kind::Header],
        inside: "",
        after: search!(
            "<style>#mdbook-search-wrapper { max-width: none; }</style>",
            ".content"
        ),
    },
    Canary {
        file: "canary-arrows.html",
        what: "page arrows under the text, lined up with the column, each naming its page, \
               which must pass",
        expect: &[],
        inside: "",
        after: frame!(
            "",
            lockup!(),
            concat!(
                sidebar!(),
                arrows!(
                    "",
                    "<span><span class=\"fs-nav-dir\">Previous</span> A page</span>",
                    "<span><span class=\"fs-nav-dir\">Next</span> Another page</span>"
                )
            ),
            ""
        ),
    },
    Canary {
        file: "canary-arrows-sides.html",
        what: "page arrows at the window's sides, as mdBook draws them, past the column",
        expect: &[Kind::Arrows],
        inside: "",
        after: frame!(
            "",
            lockup!(),
            concat!(
                sidebar!(),
                arrows!(
                    "<style>.nav-wrapper { width: 100% !important; max-width: none; \
                     padding-inline: 6px; }</style>",
                    "<span><span class=\"fs-nav-dir\">Previous</span> A page</span>",
                    "<span><span class=\"fs-nav-dir\">Next</span> Another page</span>"
                )
            ),
            ""
        ),
    },
    Canary {
        file: "canary-arrows-bare.html",
        what: "page arrows that hold only an arrow, naming no page",
        expect: &[Kind::Arrows],
        inside: "",
        after: frame!("", lockup!(), concat!(sidebar!(), arrows!("", "", "")), ""),
    },
    Canary {
        file: "canary-sidebar-unread.html",
        what: "a sidebar drawn at every width and hidden from screen readers",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>#mdbook-sidebar { display: block !important; }</style>",
            lockup!(),
            "<nav id=\"mdbook-sidebar\" aria-hidden=\"true\"><a href=\"#\">A chapter</a></nav>",
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-untabbed.html",
        what: "a sidebar drawn at every width with its link out of the tab order",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>#mdbook-sidebar { display: block !important; }</style>",
            lockup!(),
            "<nav id=\"mdbook-sidebar\" aria-hidden=\"false\"><a href=\"#\" tabindex=\"-1\">A \
             chapter</a></nav>",
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-read.html",
        what: "a sidebar put away at every width and still read and reached",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>#mdbook-sidebar { display: none !important; }</style>",
            lockup!(),
            "<nav id=\"mdbook-sidebar\" aria-hidden=\"false\"><a href=\"#\">A chapter</a></nav>",
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-narrow.html",
        what: "a sidebar put away from 720 px and drawn under it, hidden from screen readers",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>#mdbook-sidebar { display: block !important; } @media (min-width: 720px) { \
             #mdbook-sidebar { display: none !important; } }</style>",
            lockup!(),
            "<nav id=\"mdbook-sidebar\" aria-hidden=\"true\"><a href=\"#\" tabindex=\"-1\">A \
             chapter</a></nav>",
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-late.html",
        what: "a sidebar put away as a page 720 px wide or more loads, which its script shows \
               a moment after the load (#695): the check must wait for it and pass",
        expect: &[],
        inside: "",
        after: frame!(
            "<style>#mdbook-sidebar.late { display: none !important; }</style>",
            lockup!(),
            concat!(
                sidebar!(),
                "<script>(function () { const s = document.getElementById('mdbook-sidebar'); \
                 if (!matchMedia('(min-width: 720px)').matches) return; \
                 s.classList.add('late'); addEventListener('load', function () { \
                 setTimeout(function () { s.classList.remove('late'); }, 600); }); \
                 })();</script>"
            ),
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-too-late.html",
        what: "a sidebar its script shows only 10 s after the load, past the check's 2 s wait \
               (#695), so it is put away when a page 720 px wide or more loads and when a \
               narrower one is widened",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>#mdbook-sidebar.late { display: none !important; }</style>",
            lockup!(),
            concat!(
                sidebar!(),
                "<script>(function () { const s = document.getElementById('mdbook-sidebar'); \
                 s.classList.add('late'); addEventListener('load', function () { \
                 setTimeout(function () { s.classList.remove('late'); }, 10000); }); \
                 })();</script>"
            ),
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-scroller.html",
        what: "a sidebar drawn off the window's side under 720 px, its links out of the tab \
               order and its list's box scrolling, which the keyboard then focuses",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "",
            lockup!(),
            "<nav id=\"mdbook-sidebar\" aria-hidden=\"true\"><div \
             class=\"sidebar-scrollbox\"><a href=\"#\" tabindex=\"-1\">A chapter</a><br><a \
             href=\"#\" tabindex=\"-1\">A second chapter</a><br><a href=\"#\" \
             tabindex=\"-1\">A third chapter</a><br><a href=\"#\" tabindex=\"-1\">A fourth \
             chapter</a></div></nav><div id=\"mdbook-sidebar-resize-handle\"></div><style>\
             #mdbook-sidebar { display: block !important; } html.js \
             #mdbook-sidebar-toggle-anchor:not(:checked) ~ #mdbook-sidebar { position: fixed; \
             left: 0; top: 0; bottom: 0; width: 300px; transform: translateX(-100%); } html.js \
             #mdbook-sidebar-toggle-anchor:not(:checked) ~ #mdbook-sidebar .sidebar-scrollbox { \
             overflow-y: auto; height: 40px; } @media (max-width: 719px) { #mdbook-sidebar { \
             position: fixed; left: 0; top: 0; bottom: 0; width: 300px; transform: \
             translateX(-100%); } #mdbook-sidebar .sidebar-scrollbox { overflow-y: auto; height: \
             40px; } }</style><script>(function () { const box = \
             document.getElementById('mdbook-sidebar-toggle-anchor'); const s = \
             document.getElementById('mdbook-sidebar'); const m = matchMedia('(min-width: \
             720px)'); const set = function () { const on = m.matches && box.checked; \
             s.setAttribute('aria-hidden', String(!on)); s.querySelectorAll('a').forEach(\
             function (a) { a.tabIndex = on ? 0 : -1; }); }; const flip = function (on) { \
             box.checked = on; box.dispatchEvent(new Event('change')); }; \
             box.addEventListener('change', set); m.addEventListener('change', set); set(); \
             document.getElementById('mdbook-sidebar-toggle').addEventListener('click', \
             function () { flip(!box.checked); }); \
             document.getElementById('mdbook-sidebar-resize-handle').addEventListener(\
             'mousedown', function () { const move = function (e) { if (e.clientX < 20) \
             flip(false); }; window.addEventListener('mousemove', move); \
             window.addEventListener('mouseup', function () { \
             window.removeEventListener('mousemove', move); }, { once: true }); }); \
             })();</script>",
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-noscript.html",
        what: "a sidebar and a menu button put away with scripts off",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>html:not(.js) #mdbook-sidebar, html:not(.js) #mdbook-sidebar-toggle { \
             display: none !important; }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-widened.html",
        what: "a sidebar drawn only when the window was wide at load, and from 720 px a lockup \
               20 px tall",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "<style>html:not(.wide-at-load) #mdbook-sidebar { display: none !important; } \
             @media (min-width: 720px) { .fs-lockup { height: 20px !important; } }</style>\
             <script>if (matchMedia('(min-width: 720px)').matches) \
             document.documentElement.classList.add('wide-at-load');</script>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-block-thin.html",
        what: "a title block bordered 1 px",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: frame!(
            "<style>.fs-titleblock { border-width: 1px !important; }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-block-rule.html",
        what: "a title block bordered in a rule's color, not the ink",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: frame!(
            "<style>.fs-titleblock { border-color: #566079 !important; }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-block-archivo.html",
        what: "a title block with its entries in Archivo",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: frame!(
            "<style>.fs-titleblock .v { font-family: 'Archivo', 'Archivo Fallback', sans-serif \
             !important; font-variant-numeric: tabular-nums !important; }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-parts.html",
        what: "an intro and parts drawn as the system's, which must pass",
        expect: &[],
        inside: parts!(""),
        after: "",
    },
    Canary {
        file: "canary-notice.html",
        what: "a notice strip drawn as the system's, which must pass",
        expect: &[],
        inside: "",
        after: notice!(""),
    },
    Canary {
        file: "canary-notice-cut.html",
        what: "a notice strip that cuts its line short with an ellipsis",
        expect: &[Kind::Notice],
        inside: "",
        after: notice!("white-space: nowrap; overflow: hidden; text-overflow: ellipsis;"),
    },
    Canary {
        file: "canary-notice-over.html",
        what: "a notice strip drawn over the page's text",
        expect: &[Kind::Notice],
        inside: "",
        after: notice!(
            "position: absolute; top: 0; left: 0; right: 0;",
            "aside",
            ""
        ),
    },
    Canary {
        file: "canary-notice-header.html",
        what: "a notice strip drawn over the page's header",
        expect: &[Kind::Notice],
        inside: "",
        after: concat!(
            "<header style=\"position: absolute; top: 0; left: 0; width: 4px; height: 4px\">\
             </header>",
            notice!("")
        ),
    },
    Canary {
        file: "canary-notice-dead.html",
        what: "a page whose notice script stops before it draws",
        expect: &[Kind::Notice],
        inside: "",
        after: "<script data-notice>void 0;</script>",
    },
    Canary {
        file: "canary-notice-late.html",
        what: "a page whose notice script draws a notice when asked, but not as the page loads",
        expect: &[Kind::Notice],
        inside: "",
        after: concat!(notice!(""), "<script data-notice>void 0;</script>"),
    },
    Canary {
        file: "canary-notice-none.html",
        what: "a page whose notice script picks no banner in any month",
        expect: &[Kind::Notice],
        inside: "",
        after: "<script data-notice>window.FSNotice = { pick: function () { return { banner: null, \
                footer: null }; }, show: function () { return { banner: null, footer: null }; } }; \
                </script>",
    },
    Canary {
        file: "canary-notice-unlabeled.html",
        what: "a notice strip with no label for a screen reader",
        expect: &[Kind::Notice],
        inside: "",
        after: notice!("", "div"),
    },
    Canary {
        file: "canary-landing-short.html",
        what: "parts that skip their layout off screen, which a link to the last one's name \
               stops short of",
        expect: &[Kind::Landing],
        inside: skipping_parts!(),
        after: "",
    },
    Canary {
        file: "canary-strip-rule.html",
        what: "a box's top rule under a 4 px strip fixed along the window's top",
        expect: &[Kind::Header],
        inside: "",
        after: concat!(strip!(), "<div class=\"rule\" style=\"top: 2px\"></div>"),
    },
    Canary {
        file: "canary-strip-clear.html",
        what: "the same box with its rule below the strip, which must pass",
        expect: &[],
        inside: "",
        after: concat!(strip!(), "<div class=\"rule\" style=\"top: 6px\"></div>"),
    },
    Canary {
        file: "canary-list-cut.html",
        what: "a list the page leaves scrolled as it loads, its top line cut by its edge",
        expect: &[Kind::Header],
        inside: "",
        after: concat!(scrolled_list!(), "10;</script>"),
    },
    Canary {
        file: "canary-list-whole.html",
        what: "the same list scrolled to a line's edge, which must pass",
        expect: &[],
        inside: "",
        after: concat!(scrolled_list!(), "24;</script>"),
    },
    Canary {
        file: "canary-sidebar-entry-below.html",
        what: "a sidebar whose current entry loads below its list's view",
        expect: &[Kind::Header],
        inside: "",
        after: frame!("", lockup!(), sidebar_list!("0", fade!()), ""),
    },
    Canary {
        file: "canary-sidebar-entry-cut.html",
        what: "a sidebar whose current entry loads cut by its list's bottom edge",
        expect: &[Kind::Header],
        inside: "",
        after: frame!("", lockup!(), sidebar_list!("48", fade!()), ""),
    },
    Canary {
        file: "canary-sidebar-entry-whole.html",
        what: "a sidebar whose current entry loads whole in its list's view, clear of its fade, \
               which must pass",
        expect: &[],
        inside: "",
        after: frame!("", lockup!(), sidebar_list!("96", fade!()), ""),
    },
    Canary {
        file: "canary-sidebar-entry-faded.html",
        what: "a sidebar whose current entry loads whole in its list's box but under its fade",
        expect: &[Kind::Header],
        inside: "",
        after: frame!("", lockup!(), sidebar_list!("72", fade!()), ""),
    },
    Canary {
        file: "canary-sidebar-entry-top-faded.html",
        what: "a sidebar whose current entry loads whole in its list's box but under its top fade",
        expect: &[Kind::Header],
        inside: "",
        // 64 px of room lets the list scroll 144 px (to 156), so the entry sits at the box's
        // top, 0 to 24 px, under the 10 px fade there, and the entry above ends at the edge.
        after: frame!(
            "",
            lockup!(),
            sidebar_list!(
                "144",
                concat!(
                    fade!(),
                    "#mdbook-sidebar .sidebar-scrollbox { padding-bottom: 64px; } "
                )
            ),
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-fade-flat.html",
        what: "a sidebar whose list scrolls under a gradient mask that fades nothing",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "",
            lockup!(),
            sidebar_list!(
                "96",
                "#mdbook-sidebar .sidebar-scrollbox { padding-bottom: 32px; scroll-padding-block: \
                 10px 24px; mask-image: linear-gradient(#000, #000); } "
            ),
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-fade-unpadded.html",
        what: "a sidebar whose list fades its edges with no scroll padding, so a focused entry \
               can stay under the fade",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "",
            lockup!(),
            sidebar_list!(
                "96",
                concat!(
                    fade!(),
                    "#mdbook-sidebar .sidebar-scrollbox { scroll-padding-block: 0; } "
                )
            ),
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-unfaded.html",
        what: "a sidebar whose list scrolls in a box with no fade at its edge",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "",
            lockup!(),
            sidebar_list!(
                "96",
                "#mdbook-sidebar .sidebar-scrollbox { padding-bottom: 32px; } "
            ),
            ""
        ),
    },
    Canary {
        file: "canary-sidebar-fade-cramped.html",
        what: "a sidebar whose list fades its edges with less room after its last entry than \
               its bottom fade",
        expect: &[Kind::Header],
        inside: "",
        after: frame!(
            "",
            lockup!(),
            sidebar_list!(
                "96",
                concat!(
                    fade!(),
                    "#mdbook-sidebar .sidebar-scrollbox { padding-bottom: 20px; } "
                )
            ),
            ""
        ),
    },
    Canary {
        file: "canary-foot.html",
        what: "a one-line footer drawn as the system's, its chip In preparation, which must pass",
        expect: &[],
        inside: "",
        after: foot!(""),
    },
    Canary {
        file: "canary-print-foot-hidden.html",
        what: "a footer line not drawn on paper",
        expect: &[Kind::Print],
        inside: "",
        after: foot!("<style>@media print { .fs-foot { display: none !important; } }</style>"),
    },
    Canary {
        file: "canary-print-foot-undated.html",
        what: "a footer line printed without its date of issue",
        expect: &[Kind::Print],
        inside: "",
        after: foot!(
            "<style>@media print { .fs-foot > span:nth-child(3) { display: none !important; } \
             }</style>"
        ),
    },
    Canary {
        file: "canary-print-foot-unversioned.html",
        what: "a footer line printed without its version",
        expect: &[Kind::Print],
        inside: "",
        after: foot!(
            "<style>@media print { .fs-foot > span:nth-child(2) { display: none !important; } \
             }</style>"
        ),
    },
    Canary {
        file: "canary-print-foot-split.html",
        what: "a footer line that can split across sheets",
        expect: &[Kind::Print],
        inside: "",
        after: foot!("<style>@media print { .fs-foot { break-inside: auto !important; } }</style>"),
    },
    Canary {
        file: "canary-chip-released.html",
        what: "a Released chip in the footer drawn as the system's, which must pass",
        expect: &[],
        inside: "",
        after: foot!(
            "",
            "ok",
            "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M7.5 12 L10.5 15 L16.5 9\"/>",
            "Released"
        ),
    },
    Canary {
        file: "canary-chip-released-action.html",
        what: "a Released chip filled in the action color, not the ok fill",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!(
            "<style>.fs-foot .fs-status[data-state=\"ok\"] { background: #3350D6 !important; }</style>",
            "ok",
            "<circle cx=\"12\" cy=\"12\" r=\"9\"/><path d=\"M7.5 12 L10.5 15 L16.5 9\"/>",
            "Released"
        ),
    },
    Canary {
        file: "canary-chip-filled.html",
        what: "an In preparation chip filled in the action color, not outlined",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!(
            "<style>.fs-foot .fs-status { background: #3350D6 !important; color: #FFFFFF !important; border-color: #3350D6 !important; }</style>"
        ),
    },
    Canary {
        file: "canary-chip-large.html",
        what: "a status chip in Archivo 15/20, not 13/16",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!(
            "<style>.fs-foot .fs-status { font-size: 15px !important; line-height: 20px !important; }</style>"
        ),
    },
    Canary {
        file: "canary-chip-mono.html",
        what: "a status chip in Cascadia Mono 12 px capitals, a record's",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!(
            "<style>.fs-foot .fs-status { font: 600 12px/16px 'Cascadia Mono', 'Cascadia Mono Fallback', monospace !important; text-transform: uppercase !important; }</style>"
        ),
    },
    Canary {
        file: "canary-chip-light.html",
        what: "a status chip at weight 400, not 600",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!("<style>.fs-foot .fs-status { font-weight: 400 !important; }</style>"),
    },
    Canary {
        file: "canary-chip-capitals.html",
        what: "a status chip in capitals, not sentence case",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!(
            "<style>.fs-foot .fs-status { text-transform: uppercase !important; }</style>"
        ),
    },
    Canary {
        file: "canary-chip-short.html",
        what: "a status chip 18 px tall, under the system's 24",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!(
            "<style>.fs-foot .fs-status { min-height: 0 !important; padding: 0 8px !important; }</style>"
        ),
    },
    Canary {
        file: "canary-chip-icon.html",
        what: "a status chip's icon at 20 px, not 14",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!(
            "<style>.fs-foot .fs-status svg { width: 20px !important; height: 20px !important; }</style>"
        ),
    },
    Canary {
        file: "canary-chip-unoutlined.html",
        what: "an In preparation chip without its outline",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!(
            "<style>.fs-foot .fs-status { border-color: transparent !important; }</style>"
        ),
    },
    Canary {
        file: "canary-chip-state.html",
        what: "a status chip of a state the site doesn't draw",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!(
            "",
            "caution",
            "<path d=\"M3 3 L21 3 L21 21 L3 21 Z\"/>",
            "In preparation"
        ),
    },
    Canary {
        file: "canary-foot-unruled.html",
        what: "a footer with no rule along its top",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!("<style>.fs-foot { border-top: 0 !important; }</style>"),
    },
    Canary {
        file: "canary-foot-mark-small.html",
        what: "a footer whose mark is 20 px tall, under the brand's least 24",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!("<style>.fs-foot .fs-mark { height: 20px !important; }</style>"),
    },
    Canary {
        file: "canary-foot-name-muted.html",
        what: "a footer whose name is drawn in the muted ink, not the ink",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!("<style>.fs-foot-name { color: #566079 !important; }</style>"),
    },
    Canary {
        file: "canary-foot-narrow.html",
        what: "a footer held narrower than the column",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: foot!("<style>.fs-foot { max-width: 240px !important; }</style>"),
    },
    Canary {
        file: "canary-foot-below.html",
        what: "text drawn below the footer's top, outside it",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: concat!(foot!(""), "<p>A line after the footer.</p>"),
    },
    Canary {
        file: "canary-lead-small.html",
        what: "a lead in body type, 16/24",
        expect: &[Kind::Part],
        inside: parts!(
            "<style>.fs-lead { font-size: 16px !important; line-height: 24px !important; }</style>"
        ),
        after: "",
    },
    Canary {
        file: "canary-lead-ink.html",
        what: "a lead in the ink, not the muted ink",
        expect: &[Kind::Part],
        inside: parts!("<style>.fs-lead { color: #0B0F1C !important; }</style>"),
        after: "",
    },
    Canary {
        file: "canary-lead-mono.html",
        what: "a lead in Cascadia Mono 20/24",
        expect: &[Kind::Part],
        inside: parts!(
            "<style>.fs-lead { font: 400 20px/24px 'Cascadia Mono', 'Cascadia Mono Fallback', monospace !important; }</style>"
        ),
        after: "",
    },
    Canary {
        file: "canary-lead-above.html",
        what: "a lead above its title",
        expect: &[Kind::Part],
        inside: parts!(
            "<style>.fs-intro { display: flex; flex-direction: column; } .fs-lead { order: -1; }</style>"
        ),
        after: "",
    },
    Canary {
        file: "canary-part-thin.html",
        what: "a part under a 1 px rule",
        expect: &[Kind::Part],
        inside: parts!("<style>.fs-part { border-top-width: 1px !important; }</style>"),
        after: "",
    },
    Canary {
        file: "canary-part-rule.html",
        what: "a part under a rule in a rule's color, not the ink",
        expect: &[Kind::Part],
        inside: parts!("<style>.fs-part { border-top-color: #D6DAE4 !important; }</style>"),
        after: "",
    },
    Canary {
        file: "canary-part-name-mono.html",
        what: "a part's name in Cascadia Mono 20/24, a record's sheet name",
        expect: &[Kind::Part],
        inside: parts!(
            "<style>.fs-part > h2 { font: 600 20px/24px 'Cascadia Mono', 'Cascadia Mono Fallback', monospace !important; font-stretch: 100% !important; }</style>"
        ),
        after: "",
    },
    Canary {
        file: "canary-part-name-above.html",
        what: "a part's name drawn above its rule",
        expect: &[Kind::Part],
        inside: parts!("<style>.fs-part > h2 { margin-top: -48px !important; }</style>"),
        after: "",
    },
    Canary {
        file: "canary-part-tag.html",
        what: "a designation tag drawn over the title, a record's",
        expect: &[Kind::Part],
        inside: parts!(
            "<style>.fs-tag { font: 400 12px/16px 'Cascadia Mono', 'Cascadia Mono Fallback', monospace; margin: 0 0 16px; }</style>",
            "<p class=\"fs-tag\">FS-ACHERNAR · SW · TOOL 001</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-intro-over.html",
        what: "a paragraph over the title",
        expect: &[Kind::Part],
        inside: parts!("", "<p>Over the title.</p>"),
        after: "",
    },
    Canary {
        file: "canary-part-outside.html",
        what: "a section's name outside a part",
        expect: &[Kind::Part],
        inside: concat!(
            parts!(""),
            "<h2 style=\"font: 600 24px/28px 'Archivo', 'Archivo Fallback', sans-serif; \
             font-stretch: 118%; font-variant-numeric: tabular-nums\">A loose section</h2><p>Its \
             text.</p>"
        ),
        after: "",
    },
    Canary {
        file: "canary-part-second.html",
        what: "a section's name that doesn't open its part",
        expect: &[Kind::Part],
        inside: concat!(
            parts!(""),
            "<section class=\"fs-part\" style=\"border-top: 2px solid #0B0F1C\"><p>Its \
             text.</p><h2 style=\"font: 600 24px/28px 'Archivo', 'Archivo Fallback', \
             sans-serif; font-variant-numeric: tabular-nums\">A late name</h2></section>"
        ),
        after: "",
    },
    Canary {
        file: "canary-part-sheet-number.html",
        what: "a sheet's number drawn in a part, a record's",
        expect: &[Kind::Part],
        inside: concat!(
            parts!(""),
            "<section class=\"fs-part\" style=\"border-top: 2px solid #0B0F1C\"><h2 \
             style=\"font: 600 24px/28px 'Archivo', 'Archivo Fallback', sans-serif; \
             font-variant-numeric: tabular-nums\">A third \
             part</h2><span class=\"fs-sheet-no\" style=\"font: 400 12px/16px 'Cascadia Mono', \
             'Cascadia Mono Fallback', monospace\">SHEET 3 / 3</span></section>"
        ),
        after: "",
    },
    Canary {
        file: "canary-part-sheet-rail.html",
        what: "a sheet's rail drawn beside a part, a record's",
        expect: &[Kind::Part],
        inside: concat!(
            parts!(""),
            "<section class=\"fs-part\" style=\"border-top: 2px solid #0B0F1C\"><h2 \
             style=\"font: 600 24px/28px 'Archivo', 'Archivo Fallback', sans-serif; \
             font-variant-numeric: tabular-nums\">A third part</h2><div class=\"fs-sheet-rail\" \
             style=\"width: 2px; height: 40px; background: #0B0F1C\"></div></section>"
        ),
        after: "",
    },
    Canary {
        file: "canary-switch.html",
        what: "a theme switch drawn and working as the system's, in the header from 960 px and the sidebar under it, which must pass",
        expect: &[],
        inside: "",
        after: switch_frame!("", switch_buttons!(), switch_placed!(), switch_works!()),
    },
    Canary {
        file: "canary-switch-names.html",
        what: "a theme switch offering Navy, not Dark",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!(
            "",
            "<li role=\"none\"><button type=\"button\" class=\"theme\" aria-pressed=\"true\">Auto</button></li><li role=\"none\"><button type=\"button\" class=\"theme\" aria-pressed=\"false\">Light</button></li><li role=\"none\"><button type=\"button\" class=\"theme\" aria-pressed=\"false\">Navy</button></li><li role=\"none\"><button type=\"button\" class=\"theme\" aria-pressed=\"false\">Field</button></li>",
            switch_placed!(),
            switch_works!()
        ),
    },
    Canary {
        file: "canary-switch-pressed.html",
        what: "a theme switch with Light pressed for a first-time reader",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!(
            "",
            "<li role=\"none\"><button type=\"button\" class=\"theme\" aria-pressed=\"false\">Auto</button></li><li role=\"none\"><button type=\"button\" class=\"theme\" aria-pressed=\"true\">Light</button></li><li role=\"none\"><button type=\"button\" class=\"theme\" aria-pressed=\"false\">Dark</button></li><li role=\"none\"><button type=\"button\" class=\"theme\" aria-pressed=\"false\">Field</button></li>",
            switch_placed!(),
            switch_works!()
        ),
    },
    Canary {
        file: "canary-switch-toggle.html",
        what: "a theme switch beside mdBook's theme menu button, drawn",
        expect: &[Kind::Switch],
        inside: "<style>#mdbook-theme-toggle { font: inherit; color: inherit; background: transparent; border: 1px solid #566079; } @media print { #mdbook-theme-toggle { display: none; } }</style><p><button id=\"mdbook-theme-toggle\" type=\"button\">Themes</button></p>",
        after: switch_frame!("", switch_buttons!(), switch_placed!(), switch_works!()),
    },
    Canary {
        file: "canary-switch-dead.html",
        what: "a theme switch that sets no theme when pressed, once a run, at the width that reads print",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!("", switch_buttons!(), switch_placed!(), switch_load!()),
    },
    Canary {
        file: "canary-switch-retired.html",
        what: "a theme switch that keeps a saved theme it doesn't offer, Coal, read once a run, at the width that reads print",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!("", switch_buttons!(), switch_placed!(), switch_keeps!()),
    },
    Canary {
        file: "canary-switch-field-dead.html",
        what: "a theme switch whose Field button puts the page in Light, read once a run, at the \
               width that reads print",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!(
            "",
            switch_buttons!(),
            switch_placed!(),
            concat!(switch_load!(), switch_clicks_as!("'light'"))
        ),
    },
    Canary {
        file: "canary-switch-field-forgotten.html",
        what: "a theme switch that forgets a saved Field, read once a run, at the width that \
               reads print",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!(
            "",
            switch_buttons!(),
            switch_placed!(),
            switch_forgets_field!()
        ),
    },
    Canary {
        file: "canary-switch-narrow.html",
        what: "a theme switch in its places, its buttons 32 px tall, read in the sidebar opened under 720 px too",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!(
            "<style>#mdbook-theme-list button { min-height: 32px !important; }</style>",
            switch_buttons!(),
            switch_placed!(),
            switch_works!()
        ),
    },
    Canary {
        file: "canary-switch-inverted.html",
        what: "a theme switch in the sidebar from 960 px and in the header under it",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!(
            "",
            switch_buttons!(),
            switch_placed_inverted!(),
            switch_works!()
        ),
    },
    Canary {
        file: "canary-switch-short.html",
        what: "a theme switch in the header at every width, its buttons 32 px tall",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!(
            "<style>#mdbook-theme-list button { min-height: 32px !important; }</style>",
            switch_buttons!(),
            switch_in_header!(),
            switch_works!()
        ),
    },
    Canary {
        file: "canary-switch-mono.html",
        what: "a theme switch in the header at every width, its buttons in Cascadia Mono 14 px",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!(
            "<style>#mdbook-theme-list button { font: 400 14px/20px 'Cascadia Mono', 'Cascadia Mono Fallback', monospace !important; }</style>",
            switch_buttons!(),
            switch_in_header!(),
            switch_works!()
        ),
    },
    Canary {
        file: "canary-switch-unfilled.html",
        what: "a theme switch in the header at every width, its pressed button not filled",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!(
            "<style>#mdbook-theme-list [aria-pressed=\"true\"] { color: #0B0F1C !important; background: transparent !important; }</style>",
            switch_buttons!(),
            switch_in_header!(),
            switch_works!()
        ),
    },
    Canary {
        file: "canary-switch-noscript.html",
        what: "a theme switch in the header at every width, drawn with scripts off",
        expect: &[Kind::Switch],
        inside: "",
        after: switch_frame!(
            "<style>html:not(.js) #mdbook-theme-list { display: inline-flex !important; }</style>",
            switch_buttons!(),
            switch_in_header!(),
            switch_works!()
        ),
    },
    Canary {
        file: "canary-mark-chrome.html",
        what: "a mark drawn as text outside the page's main",
        expect: &[Kind::Mark],
        inside: "",
        after: "<p style=\"padding-inline: 16px\"><a href=\"#\">❱</a></p>",
    },
    Canary {
        file: "canary-mark-before.html",
        what: "a mark drawn as a heading's ::before",
        expect: &[Kind::Mark],
        inside: "<style>main h1::before { content: \"»\"; }</style>",
        after: "",
    },
    Canary {
        file: "canary-mark-target.html",
        what: "a mark drawn before a paragraph only when it is jumped to",
        expect: &[Kind::Mark],
        inside: "<style>p:target::before { content: \"» \"; }</style>\
                 <p id=\"jump\">A paragraph a link can jump to.</p>",
        after: "",
    },
    Canary {
        file: "canary-mark-words.html",
        what: "marks used as words in prose and a key's legend outside main, which must pass",
        expect: &[],
        inside: "<p>Drag falls as Mach → 0; press <kbd style=\"font: 14px/20px 'Cascadia \
                 Mono', 'Cascadia Mono Fallback', monospace\">←</kbd> to go back.</p><p>✓</p>",
        after: "<p>Press <kbd style=\"font: 14px/20px 'Cascadia Mono', 'Cascadia Mono \
                Fallback', monospace\">→</kbd> for the next chapter.</p>",
    },
    Canary {
        file: "canary-print-navy.html",
        what: "a page that prints in the navy theme's colors when read in navy",
        expect: &[Kind::Print],
        inside: "",
        after: concat!(
            switches!(),
            "<style>.navy, .navy body { color: #F3F4F7; background: #0B0F1C; }</style>"
        ),
    },
    Canary {
        file: "canary-print-navy-light.html",
        what: "a page that prints in the light theme's colors when read in navy, which must pass",
        expect: &[],
        inside: "",
        after: concat!(
            switches!(),
            "<style>.navy, .navy body { color: #F3F4F7; background: #0B0F1C; } @media print { \
             .navy, .navy body { color: #0B0F1C; background: #F3F4F7; } }</style>"
        ),
    },
    Canary {
        file: "canary-print-color.html",
        what: "a link printed in a blue of its own",
        expect: &[Kind::Print],
        inside: "<style>@media print { a { color: #4183C4; } }</style>",
        after: "",
    },
    Canary {
        file: "canary-print-screen.html",
        what: "a screen-only rule that keeps its color on paper",
        expect: &[Kind::Print],
        inside: "<style>main p { color: #4183C4; } @media screen { main p { color: #0B0F1C; } \
                 }</style>",
        after: "",
    },
    Canary {
        file: "canary-print-nav.html",
        what: "navigation drawn on paper",
        expect: &[Kind::Print],
        inside: "<nav><a href=\"#\">The next chapter</a></nav>",
        after: "",
    },
    Canary {
        file: "canary-print-arrows.html",
        what: "a page arrow drawn on paper, fixed to the window's side inside a nav with no height",
        expect: &[Kind::Print],
        inside: "",
        after: "<nav><a href=\"#\" aria-label=\"The next chapter\" style=\"position: fixed; \
                top: 8px; bottom: 8px; right: 8px; width: 24px\"></a></nav>",
    },
    Canary {
        file: "canary-print-control.html",
        what: "a control drawn on paper",
        expect: &[Kind::Print],
        inside: "<p><span role=\"button\" tabindex=\"0\">Change the theme</span></p>",
        after: "",
    },
    Canary {
        file: "canary-print-link.html",
        what: "a link to another page printed without its address",
        expect: &[Kind::Print],
        inside: "<p>See <a href=\"other.html\">another page</a>.</p>",
        after: "",
    },
    Canary {
        file: "canary-print-link-outside.html",
        what: "a link outside main, as a title block's, printed without its address",
        expect: &[Kind::Print],
        inside: "<style>@media print { main a[href]:not([href^='#'])::after { content: ' (' \
                 attr(href) ')'; } }</style>",
        after: "<p>See <a href=\"other.html\">another page</a>.</p>",
    },
    Canary {
        file: "canary-print-address.html",
        what: "links to another page, in main and outside it, printed with their addresses, which \
               must pass",
        expect: &[],
        inside: "<style>@media print { a[href]:not([href^='#'])::after { content: ' (' \
                 attr(href) ')'; } }</style><p>See <a href=\"other.html\">another page</a>.</p>",
        after: "<p>See <a href=\"https://example.com/\">another site</a>.</p>",
    },
    Canary {
        file: "canary-print-fixed.html",
        what: "a rule fixed to the window's top on paper, drawn over the top of every sheet",
        expect: &[Kind::Print],
        inside: "<style>@media print { main::before { content: ''; position: fixed; top: 0; \
                 left: 0; right: 0; height: 4px; } }</style>",
        after: "",
    },
    Canary {
        file: "canary-print-unplaced.html",
        what: "a print page whose chapters aren't placed in the page as it prints",
        expect: &[Kind::Print],
        inside: "<div id=\"hpr-print-cover\"><p>The cover.</p></div><script>window.hprBook = '<h1 id=\"chapter\">A chapter</h1><p>Its text.</p>';</script>",
        after: "",
    },
    Canary {
        file: "canary-print-unloaded.html",
        what: "a print page whose chapters never load",
        expect: &[Kind::Print],
        inside: "<div id=\"hpr-print-cover\"><p>The cover.</p></div>",
        after: "",
    },
    Canary {
        file: "canary-print-kept.html",
        what: "a print page whose chapters stay in the page once printing ends",
        expect: &[Kind::Print],
        inside: "<div id=\"hpr-print-cover\"><p>The cover.</p></div><script>window.hprBook = '<h1 id=\"chapter\">A chapter</h1><p>Its text.</p>';</script><script>(function () { const b = document.getElementById('hpr-print-cover'); let p = []; \
                 addEventListener('beforeprint', function () { const t = document.createElement('template'); \
                 t.innerHTML = window.hprBook; p = Array.from(t.content.childNodes); b.after(t.content); }); })();</script>",
        after: "",
    },
    Canary {
        file: "canary-print-placed.html",
        what: "a print page whose chapters are placed as it prints and gone after, which must pass",
        expect: &[],
        inside: "<div id=\"hpr-print-cover\"><p>The cover.</p></div><script>window.hprBook = '<h1 id=\"chapter\">A chapter</h1><p>Its text.</p>';</script><script>(function () { const b = document.getElementById('hpr-print-cover'); let p = []; \
                 addEventListener('beforeprint', function () { const t = document.createElement('template'); \
                 t.innerHTML = window.hprBook; p = Array.from(t.content.childNodes); b.after(t.content); }); \
                 addEventListener('afterprint', function () { p.forEach(function (n) { \
                 n.remove(); }); p = []; }); })();</script>",
        after: "",
    },
    Canary {
        file: "canary-print-row.html",
        what: "a table row that can split across sheets",
        expect: &[Kind::Print],
        inside: "<style>@media print { tr { break-inside: auto !important; } }</style>",
        after: "",
    },
    Canary {
        file: "canary-print-block-hidden.html",
        what: "a title block not drawn on paper",
        expect: &[Kind::Print],
        inside: "",
        after: frame!(
            "<style>@media print { .fs-titleblock { display: none !important; } }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-print-block-undated.html",
        what: "a title block printed without its date of issue",
        expect: &[Kind::Print],
        inside: "",
        after: frame!(
            "<style>@media print { .fs-titleblock > div:nth-child(4) { display: none \
             !important; } }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-print-block-split.html",
        what: "a title block that can split across sheets",
        expect: &[Kind::Print],
        inside: "",
        after: frame!(
            "<style>@media print { .fs-titleblock { break-inside: auto !important; } }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-block-off.html",
        what: "a title block 8 px right of the column, off its edges",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: frame!(
            "<style>.fs-titleblock { position: relative; left: 8px; }</style>",
            lockup!(),
            sidebar!(),
            ""
        ),
    },
    Canary {
        file: "canary-block-followed.html",
        what: "a title block with a paragraph below it",
        expect: &[Kind::TitleBlock],
        inside: "",
        after: frame!(
            "",
            lockup!(),
            sidebar!(),
            "<p>A line after the title block.</p>"
        ),
    },
];

/// A canary's page: an ordinary page, as mdBook lays one out, plus what the canary adds.
fn canary_html(canary: &Canary) -> String {
    let cells: String = (0..2)
        .map(|i| format!("<td>Mach {}.{}</td>", i / 4, (i % 4) * 25))
        .collect();
    let rows: String = (0..4).map(|_| format!("<tr>{cells}</tr>")).collect();
    let word = "Unbreakable".repeat(16);
    // A figure wider than any window, which the theme's zoom shows at its size.
    let wide = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='4000' \
                height='2000'%3E%3C/svg%3E";
    let code = "let speed_m_per_s = drag_coefficient * reference_area_m2 * dynamic_pressure_pa \
                / mass_kg; // a line far longer than a narrow window";
    format!(
        "<!doctype html>
<html lang=\"en\"><head><meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>{what}</title>
<style>
body {{ margin: 0; font: 16px/24px 'Archivo', 'Archivo Fallback', sans-serif; font-variant-numeric: tabular-nums; overflow-x: hidden; color: #0B0F1C; background: #F3F4F7; }}
html {{ color: #0B0F1C; background: #F3F4F7; }}
a {{ color: #3350D6; }}
:focus-visible, .checkbox-img:focus-visible + img {{ outline: 2px solid #3350D6; outline-offset: 2px; }}
mark {{ color: #FFFFFF; background: #3350D6; }}
@media (prefers-color-scheme: dark) {{ mark {{ color: #0B0F1C; background: #768DF5; }} }}
::selection {{ background-color: rgb(51 80 214 / 0.22); }}
@media (prefers-color-scheme: dark) {{ ::selection {{ background-color: rgb(118 141 245 / 0.22); }} }}
input {{ color: inherit; }}
.content {{ overflow-y: auto; }}
main {{ overflow-x: clip; max-width: 1120px; margin-inline: auto; }}
html {{ scroll-padding-bottom: 8px; }}
.content {{ padding: 0 16px; }}
@media (min-width: 720px) {{ .content {{ padding: 0 32px; }} }}
code, pre {{ font: 14px/20px 'Cascadia Mono', 'Cascadia Mono Fallback', monospace; }}
.sidebar {{ font: 15px/20px 'Archivo', 'Archivo Fallback', sans-serif; font-variant-numeric: tabular-nums; }}
.sidebar a.active {{ text-decoration: underline 2px; }}
img {{ max-width: 100%; }}
.checkbox-img {{ position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0, 0, 0, 0); }}
.checkbox-img:not(:checked) ~ .img-wrapper {{ display: none; }}
.checkbox-img:checked ~ .img-wrapper {{ position: fixed; top: 0; left: 0; width: 100%; height: 100%; display: flex; align-items: flex-start; justify-content: flex-start; overflow: auto; z-index: 1001; }}
.checkbox-img:checked ~ .img-wrapper > img {{ flex: none; max-width: none; max-height: none; margin: auto; }}
.checkbox-label {{ display: flex; flex-wrap: wrap; }}
.checkbox-label::after {{ content: \"Shown smaller than drawn. Open it at its size.\"; flex: 0 0 100%; }}
h1 {{ font: 600 28px/32px 'Cascadia Mono', 'Cascadia Mono Fallback', monospace; }}
.scroll, pre {{ overflow-x: auto; }}
pre > code {{ white-space: pre-wrap; overflow-wrap: anywhere; }}
td {{ white-space: nowrap; padding: 0 12px; }}
.word {{ overflow-wrap: anywhere; }}
math {{ font-family: 'NewCM Math Subset', math; font-size: 1.1em; }}
.sidebar {{ position: fixed; left: 0; top: 0; bottom: 0; width: 300px; transform: translateX(-100%); }}
@media print {{ .sidebar {{ display: none; }} tr {{ break-inside: avoid; }} }}
</style></head><body>
<nav class=\"sidebar\"><ol><li><a class=\"active\" href=\"#\">A chapter in a sidebar drawer put away</a></li></ol></nav>
<div class=\"content\"><main>
<h1>An ordinary page, with a title long enough to wrap in a narrow window</h1>
<p>Paragraphs wrap to the window. This one holds <code>inline code</code>, an area in
m<sup>2</sup>, a drag coefficient C<sub>D</sub>, a formula <math><msub><mi>F</mi><mi>D</mi></msub>\
<mo>=</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><mi>ρ</mi><msup><mi>v</mi><mn>2</mn></msup></math> and a \
<a href=\"#\">link</a>, and runs on for a few lines so that it wraps at every width the check tries.</p>
<div class=\"scroll\"><table>{rows}</table></div>
<pre><code>{code}</code></pre>
<p class=\"word\">{word}</p>
<script>document.addEventListener('keydown', function (event) {{ var box = event.target; if (window.hprKeysOff || !box.matches || !box.matches('.checkbox-img:checked')) return; var step = {{ ArrowLeft: [-40, 0], ArrowRight: [40, 0], ArrowUp: [0, -40], ArrowDown: [0, 40] }}[event.key]; if (!step) return; box.parentElement.querySelector('.img-wrapper').scrollBy(step[0], step[1]); event.preventDefault(); event.stopPropagation(); }}, true);</script>
<p><label class=\"checkbox-label\"><input class=\"checkbox-img\" type=\"checkbox\"><img src=\"{wide}\" alt=\"A wide figure\"><span class=\"img-wrapper\"><img src=\"{wide}\" alt=\"A wide figure\"></span></label></p>
{inside}
</main></div>
{after}
</body></html>
",
        what = canary.what,
        inside = canary.inside,
        after = canary.after,
    )
}

/// The canaries whose problem shows only where the menu button's keys are pressed, which the
/// harness does once a run, at the width that follows links to headings ([`landing_width`]).
const KEYED: [&str; 2] = ["canary-menu-unreached.html", "canary-menu-key-dead.html"];

/// The problems a canary shows at every width besides the one it stands for, which its `expect`
/// names alone: a code block squeezed by a cap scrolls sideways too, and a code block may not
/// scroll (ADR-345).
const ALSO: [(&str, Kind); 1] = [("canary-squeezed.html", Kind::Scrolls)];

/// The width from which the site shows the table of contents at load (`theme/hpr.js`), as the
/// page check's `SIDEBAR_OPEN_FROM_PX`.
const SIDEBAR_OPEN_FROM_PX: u32 = 720;

/// The canaries whose problem shows only under [`SIDEBAR_OPEN_FROM_PX`], where the table of
/// contents is put away at load, and at the width that reads print, where the harness puts it
/// away ([`print_width`]): one put away keeps a box the keyboard focuses (ADR-345).
const NARROW: [&str; 1] = ["canary-sidebar-scroller.html"];

/// The canaries whose problem shows only where the theme switch is pressed, the page loaded with
/// a theme saved, or the sidebar put away, which the harness does once a run, at the width that
/// reads print
/// ([`print_width`]).
const PRESSED: [&str; 6] = [
    "canary-switch-dead.html",
    "canary-switch-retired.html",
    "canary-switch-field-dead.html",
    "canary-switch-field-forgotten.html",
    "canary-sidebar-stuck.html",
    "canary-sidebar-undragged.html",
];

/// The pages of the site built in `output` that the page check reads: every HTML file but the
/// API reference's.
pub(super) fn pages(output: &Path) -> Result<Vec<String>, String> {
    let mut pages = Vec::new();
    html_files(output, "", &mut pages)?;
    pages.retain(|page| !page.starts_with(&format!("{}/", super::API)));
    Ok(pages)
}

/// Runs the page check on `pages` of the site built in `output` ([`pages`] for all of them),
/// after the canaries when `canaries` is set.
pub(super) fn check(
    output: &Path,
    part: Part,
    pages: &[String],
    canaries: bool,
) -> Result<Report, String> {
    let started = Instant::now();
    let checked = part.widths();
    // The longest pages first, so the tabs finish together.
    let mut sized: Vec<(u64, String)> = pages
        .iter()
        .map(|page| {
            let bytes = fs::metadata(output.join(page)).map_or(0, |meta| meta.len());
            (bytes, page.clone())
        })
        .collect();
    sized.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let canaries: &[Canary] = if canaries { &CANARIES } else { &[] };
    let mut queue: Vec<String> = canaries
        .iter()
        .map(|canary| format!("{CHECK_PREFIX}{}", canary.file))
        .collect();
    queue.extend(sized.into_iter().map(|(_, page)| page));

    let chrome = find_chrome()?;
    let tabs = thread::available_parallelism()
        .map_or(1, std::num::NonZeroUsize::get)
        .clamp(1, MOST_TABS);
    let plan = serde_json::json!({
        "widths": checked,
        "print_width": print_width(&checked),
        "landing_width": landing_width(&checked),
        "height": HEIGHT_PX,
        "parallel": FRAMES_PER_TAB,
    })
    .to_string();
    let (sender, receiver) = mpsc::channel();
    let named = queue.clone();
    let server = Server::start(output.to_path_buf(), plan, queue, sender)?;
    let scratch = Scratch::new()?;
    let urls: Vec<String> = (0..tabs)
        .map(|tab| {
            format!(
                "http://{}/{CHECK_PREFIX}harness.html?tab={tab}",
                server.address
            )
        })
        .collect();
    let mut browser = Browser::launch(&chrome, &scratch, &urls)?;
    let collected = collect(&receiver, &mut browser, &named, tabs, &checked);
    browser.stop();
    drop(server);
    let results = collected.map_err(|err| {
        let mut logs = String::new();
        for tab in 0..tabs {
            let log = fs::read_to_string(scratch.log(tab)).unwrap_or_default();
            let tail: Vec<&str> = log.lines().rev().take(10).collect();
            let tail: Vec<&str> = tail.into_iter().rev().collect();
            logs.push_str(&format!(
                "\n  browser {tab}'s log ends:\n    {}",
                tail.join("\n    ")
            ));
        }
        format!("the page check, in {}: {err}{logs}", chrome.display())
    })?;
    drop(scratch);

    // Every canary not found as it should be, so one run names them all.
    let mut broken = Vec::new();
    for canary in canaries {
        let page = format!("{CHECK_PREFIX}{}", canary.file);
        let measured = results
            .get(&page)
            .ok_or_else(|| format!("the page check is broken: no results for {page}"))?;
        if let Err(err) = canary_verdict(canary, measured) {
            broken.push(err);
        }
    }
    if !broken.is_empty() {
        return Err(broken.join("\n"));
    }
    let mut problems = Vec::new();
    let mut lines = BTreeMap::new();
    for page in pages {
        let measured = results
            .get(page)
            .ok_or_else(|| format!("the page check has no results for {page}"))?;
        problems.extend(page_problems(page, measured, part.step_px()));
        lines.insert(page.clone(), Lines::of(measured));
    }
    Ok(Report {
        pages: pages.len(),
        widths: checked.len(),
        seconds: started.elapsed().as_secs_f64(),
        problems,
        lines,
    })
}

/// What the harness measured on one page at one width.
#[derive(Debug, Deserialize)]
struct Measured {
    width: u32,
    /// Why the page couldn't be measured, if it couldn't.
    error: Option<String>,
    #[serde(default)]
    client_width: f64,
    #[serde(default)]
    scroll_width: f64,
    /// Text and boxes past the window's edge, the first few.
    #[serde(default)]
    past: Vec<Example>,
    #[serde(default)]
    past_count: usize,
    /// Text cut off by a box, the first few.
    #[serde(default)]
    cut: Vec<Example>,
    #[serde(default)]
    cut_count: usize,
    /// Text over text, the first few.
    #[serde(default)]
    overlaps: Vec<Overlap>,
    #[serde(default)]
    overlap_count: usize,
    /// Figures shown smaller than drawn, the first few.
    #[serde(default)]
    shrunk: Vec<Figure>,
    #[serde(default)]
    shrunk_count: usize,
    /// mdBook's defaults by computed style (#383), the first few of each kind.
    #[serde(default)]
    color: Vec<Style>,
    #[serde(default)]
    color_count: usize,
    #[serde(default)]
    shape: Vec<Style>,
    #[serde(default)]
    shape_count: usize,
    #[serde(default)]
    motion: Vec<Style>,
    #[serde(default)]
    motion_count: usize,
    /// The page's frame (#384): its type, prose, column and gutters, the first few of each kind.
    #[serde(default)]
    r#type: Vec<Style>,
    #[serde(default)]
    type_count: usize,
    #[serde(default)]
    narrow: Vec<Style>,
    #[serde(default)]
    narrow_count: usize,
    #[serde(default)]
    math: Vec<Style>,
    #[serde(default)]
    math_count: usize,
    #[serde(default)]
    column: Vec<Style>,
    #[serde(default)]
    column_count: usize,
    /// What the system's counter read of the prose in `main`, for the run's summary.
    #[serde(default)]
    prose: Prose,
    #[serde(default)]
    gutter: Vec<Style>,
    #[serde(default)]
    gutter_count: usize,
    #[serde(default)]
    squeezed: Vec<Style>,
    #[serde(default)]
    squeezed_count: usize,
    #[serde(default)]
    scrolls: Vec<Style>,
    #[serde(default)]
    scrolls_count: usize,
    #[serde(default)]
    note: Vec<Style>,
    #[serde(default)]
    note_count: usize,
    /// What a keyboard, forced colors or a sticky bar needs (#383), the first few of each kind.
    #[serde(default)]
    contrast: Vec<Style>,
    #[serde(default)]
    contrast_count: usize,
    #[serde(default)]
    focus: Vec<Style>,
    #[serde(default)]
    focus_count: usize,
    #[serde(default)]
    forced: Vec<Style>,
    #[serde(default)]
    forced_count: usize,
    #[serde(default)]
    sticky: Vec<Style>,
    #[serde(default)]
    sticky_count: usize,
    /// The chrome's icons off the system's sizes, and selections off the action role (#383).
    #[serde(default)]
    icon: Vec<Style>,
    #[serde(default)]
    icon_count: usize,
    #[serde(default)]
    selection: Vec<Style>,
    #[serde(default)]
    selection_count: usize,
    /// The page's header and title block off the system's (#384).
    #[serde(default)]
    header: Vec<Style>,
    #[serde(default)]
    header_count: usize,
    #[serde(default)]
    title_block: Vec<Style>,
    #[serde(default)]
    title_block_count: usize,
    /// The page arrows off the system's (`web.md`, *Page anatomy*).
    #[serde(default)]
    arrows: Vec<Style>,
    #[serde(default)]
    arrows_count: usize,
    /// Text marks drawn as icons, and what prints off the system's (#383).
    #[serde(default)]
    mark: Vec<Style>,
    #[serde(default)]
    mark_count: usize,
    #[serde(default)]
    print: Vec<Style>,
    #[serde(default)]
    print_count: usize,
    /// The intro and parts, and the theme switch, off the system's (#384, ADR-343).
    #[serde(default)]
    part: Vec<Style>,
    #[serde(default)]
    part_count: usize,
    #[serde(default)]
    theme_switch: Vec<Style>,
    #[serde(default)]
    theme_switch_count: usize,
    /// The headings a link leaves away from where it lands with nothing skipped.
    #[serde(default)]
    landing: Vec<Style>,
    #[serde(default)]
    landing_count: usize,
    /// The notice strip (ADR-275) off the system's on a day in some month, on the landing page.
    #[serde(default)]
    notice: Vec<Style>,
    #[serde(default)]
    notice_count: usize,
    /// Whether the page was read on paper at this width, as at one width of each run.
    #[serde(default)]
    printed: bool,
    /// Whether links to the page's headings were followed at this width, as at one width of
    /// each run.
    #[serde(default)]
    landed: bool,
}

impl Measured {
    fn has(&self, kind: Kind) -> bool {
        match kind {
            Kind::Wide => self.scroll_width > self.client_width || self.past_count > 0,
            Kind::Cut => self.cut_count > 0,
            Kind::Overlap => self.overlap_count > 0,
            Kind::Shrunk => self.shrunk_count > 0,
            Kind::Color => self.color_count > 0,
            Kind::Shape => self.shape_count > 0,
            Kind::Motion => self.motion_count > 0,
            Kind::Type => self.type_count > 0,
            Kind::Narrow => self.narrow_count > 0,
            Kind::Math => self.math_count > 0,
            Kind::Column => self.column_count > 0,
            Kind::Gutter => self.gutter_count > 0,
            Kind::Squeezed => self.squeezed_count > 0,
            Kind::Scrolls => self.scrolls_count > 0,
            Kind::Note => self.note_count > 0,
            Kind::Contrast => self.contrast_count > 0,
            Kind::Focus => self.focus_count > 0,
            Kind::Forced => self.forced_count > 0,
            Kind::Sticky => self.sticky_count > 0,
            Kind::Icon => self.icon_count > 0,
            Kind::Selection => self.selection_count > 0,
            Kind::Header => self.header_count > 0,
            Kind::TitleBlock => self.title_block_count > 0,
            Kind::Arrows => self.arrows_count > 0,
            Kind::Mark => self.mark_count > 0,
            Kind::Print => self.print_count > 0,
            Kind::Part => self.part_count > 0,
            Kind::Switch => self.theme_switch_count > 0,
            Kind::Landing => self.landing_count > 0,
            Kind::Notice => self.notice_count > 0,
        }
    }

    /// The first example of `kind` at this width, in words.
    fn example(&self, kind: Kind) -> String {
        match kind {
            Kind::Wide => {
                let mut parts = Vec::new();
                if self.scroll_width > self.client_width {
                    parts.push(format!(
                        "the page is {} px wide in a {} px window",
                        self.scroll_width, self.client_width
                    ));
                }
                parts.extend(self.past.iter().map(|example| {
                    format!(
                        "`{}` (\"{}\") reaches {} px",
                        example.selector,
                        example.text,
                        example.right.unwrap_or_default()
                    )
                }));
                parts.join("; ")
            }
            Kind::Cut => self
                .cut
                .iter()
                .map(|example| {
                    format!(
                        "`{}` (\"{}\") loses {} px",
                        example.selector,
                        example.text,
                        example.lost.unwrap_or_default()
                    )
                })
                .collect::<Vec<_>>()
                .join("; "),
            Kind::Overlap => self
                .overlaps
                .iter()
                .map(|overlap| {
                    format!(
                        "\"{}\" and \"{}\" overlap {} by {} px",
                        overlap.a, overlap.b, overlap.width, overlap.height
                    )
                })
                .collect::<Vec<_>>()
                .join("; "),
            Kind::Shrunk => self
                .shrunk
                .iter()
                .map(|figure| {
                    format!(
                        "`{}` (\"{}\") drawn {} px wide, shown {} px, with {}",
                        figure.selector, figure.text, figure.natural, figure.shown, figure.why
                    )
                })
                .collect::<Vec<_>>()
                .join("; "),
            Kind::Color => Style::list(&self.color),
            Kind::Shape => Style::list(&self.shape),
            Kind::Motion => Style::list(&self.motion),
            Kind::Type => Style::list(&self.r#type),
            Kind::Narrow => Style::list(&self.narrow),
            Kind::Math => Style::list(&self.math),
            Kind::Column => Style::list(&self.column),
            Kind::Gutter => Style::list(&self.gutter),
            Kind::Squeezed => Style::list(&self.squeezed),
            Kind::Scrolls => Style::list(&self.scrolls),
            Kind::Note => Style::list(&self.note),
            Kind::Contrast => Style::list(&self.contrast),
            Kind::Focus => Style::list(&self.focus),
            Kind::Forced => Style::list(&self.forced),
            Kind::Sticky => Style::list(&self.sticky),
            Kind::Icon => Style::list(&self.icon),
            Kind::Selection => Style::list(&self.selection),
            Kind::Header => Style::list(&self.header),
            Kind::TitleBlock => Style::list(&self.title_block),
            Kind::Arrows => Style::list(&self.arrows),
            Kind::Mark => Style::list(&self.mark),
            Kind::Print => Style::list(&self.print),
            Kind::Part => Style::list(&self.part),
            Kind::Switch => Style::list(&self.theme_switch),
            Kind::Landing => Style::list(&self.landing),
            Kind::Notice => Style::list(&self.notice),
        }
    }
}

/// An element whose computed style keeps one of mdBook's defaults, or breaks the page's frame.
#[derive(Debug, Deserialize)]
struct Style {
    /// A short path to its element, `tag#id.class>...`, and `::before` or `::after` for those.
    selector: String,
    /// The property, as CSS names it.
    property: String,
    /// Its computed value.
    value: String,
    /// The theme it was read in, and whether with reduced motion; for the frame, the window's
    /// width.
    theme: String,
}

impl Style {
    fn list(styles: &[Style]) -> String {
        styles
            .iter()
            .map(|style| {
                format!(
                    "`{}` has {} `{}` ({})",
                    style.selector, style.property, style.value, style.theme
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    }
}

/// A figure shown smaller than drawn.
#[derive(Debug, Deserialize)]
struct Figure {
    /// A short path to its `img`, `tag#id.class>...`.
    selector: String,
    /// The start of its `src`.
    text: String,
    /// Its width as drawn and as shown, in CSS pixels.
    natural: f64,
    shown: f64,
    /// Why that fails: the room the page has for it, no zoom, or what its zoom lacks.
    why: String,
}

/// A piece of text or a box that has a problem.
#[derive(Debug, Deserialize)]
struct Example {
    /// A short path to its element, `tag#id.class>...`.
    selector: String,
    /// The start of its text.
    text: String,
    /// How far it reaches, in CSS pixels, when it is past an edge: its right side past the
    /// window's right edge, or its left side, negative, past the left edge.
    right: Option<f64>,
    /// How much of it a box cuts off, in CSS pixels, when it is cut.
    lost: Option<f64>,
}

/// Two runs of text drawn over each other.
#[derive(Debug, Deserialize)]
struct Overlap {
    a: String,
    b: String,
    /// How far they overlap sideways and up and down, in CSS pixels.
    width: f64,
    height: f64,
}

/// One page's results, as the harness posts them.
#[derive(Debug, Deserialize)]
struct PageResults {
    page: String,
    widths: Vec<Measured>,
}

/// Reads one page's results, and checks they hold every width in `checked` once, in order.
fn parse_results(body: &str, checked: &[u32]) -> Result<(String, Vec<Measured>), String> {
    let results: PageResults =
        serde_json::from_str(body).map_err(|err| format!("unreadable results: {err}"))?;
    let got: Vec<u32> = results
        .widths
        .iter()
        .map(|measured| measured.width)
        .collect();
    if got != checked {
        return Err(format!(
            "the results for {} are at widths {got:?}, not the widths checked, {checked:?} px",
            results.page
        ));
    }
    Ok((results.page, results.widths))
}

/// The widths in `list`, which is in order, as ranges of consecutive steps: `320 to 400, 480`.
fn ranges(list: &[u32], step_px: u32) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut start = None;
    let mut last = 0;
    for &width in list {
        match start {
            Some(_) if width == last + step_px => {}
            Some(first) => {
                parts.push(span(first, last));
                start = Some(width);
            }
            None => start = Some(width),
        }
        last = width;
    }
    if let Some(first) = start {
        parts.push(span(first, last));
    }
    parts.join(", ")
}

fn span(first: u32, last: u32) -> String {
    if first == last {
        first.to_string()
    } else {
        format!("{first} to {last}")
    }
}

/// One line per kind of problem `page` has, and one for the widths it didn't load at.
fn page_problems(page: &str, measured: &[Measured], step_px: u32) -> Vec<String> {
    let mut problems = Vec::new();
    let failed: Vec<&Measured> = measured.iter().filter(|m| m.error.is_some()).collect();
    if let Some(first) = failed.first() {
        let at: Vec<u32> = failed.iter().map(|m| m.width).collect();
        problems.push(format!(
            "{page}: could not be measured at {} px: {}",
            ranges(&at, step_px),
            first.error.as_deref().unwrap_or_default()
        ));
    }
    if failed.is_empty() && measured.iter().filter(|m| m.printed).count() != 1 {
        problems.push(format!(
            "{page}: was not read on paper at exactly one width of the run"
        ));
    }
    if failed.is_empty() && measured.iter().filter(|m| m.landed).count() != 1 {
        problems.push(format!(
            "{page}: its links to its headings were not followed at exactly one width of the run"
        ));
    }
    for kind in Kind::ALL {
        let hit: Vec<&Measured> = measured
            .iter()
            .filter(|m| m.error.is_none() && m.has(kind))
            .collect();
        if let Some(first) = hit.first() {
            let at: Vec<u32> = hit.iter().map(|m| m.width).collect();
            problems.push(format!(
                "{page}: {} at {} px; at {} px, {}",
                kind.describe(),
                ranges(&at, step_px),
                first.width,
                first.example(kind)
            ));
        }
    }
    problems
}

/// Whether a canary was found as it should be: each problem it expects at every width, no other.
/// What prints is read at one width of the run, and links to headings are followed at one, so a
/// print problem or a heading a link misses is expected there only, and a run that never read the
/// canary on paper or never followed its links is broken.
fn canary_verdict(canary: &Canary, measured: &[Measured]) -> Result<(), String> {
    let broken = |what: String| {
        format!(
            "the page check is broken: {CHECK_PREFIX}{} ({}) {what}",
            canary.file, canary.what
        )
    };
    for m in measured {
        if let Some(err) = &m.error {
            return Err(broken(format!(
                "could not be measured at {} px: {err}",
                m.width
            )));
        }
        for kind in Kind::ALL {
            let expected = if ALSO.contains(&(canary.file, kind)) {
                true
            } else {
                canary.expect.contains(&kind)
                    && (kind != Kind::Print || m.printed)
                    && (kind != Kind::Landing || m.landed)
                    && (!PRESSED.contains(&canary.file) || m.printed)
                    && (!KEYED.contains(&canary.file) || m.landed)
                    && (!NARROW.contains(&canary.file)
                        || m.width < SIDEBAR_OPEN_FROM_PX
                        || m.printed)
            };
            if m.has(kind) != expected {
                let verb = if expected {
                    "was not found"
                } else {
                    "was found"
                };
                let example = if expected {
                    String::new()
                } else {
                    format!(": {}", m.example(kind))
                };
                return Err(broken(format!(
                    "at {} px: `{}` {verb}{example}",
                    m.width,
                    kind.describe()
                )));
            }
        }
    }
    if measured.iter().filter(|m| m.printed).count() != 1 {
        return Err(broken(
            "was not read on paper at exactly one width of the run".to_string(),
        ));
    }
    if measured.iter().filter(|m| m.landed).count() != 1 {
        return Err(broken(
            "did not have its links to its headings followed at exactly one width of the run"
                .to_string(),
        ));
    }
    Ok(())
}

/// What the server hands the check's main thread.
#[derive(Debug)]
enum News {
    /// One page's results, as posted.
    Results(String),
    /// A tab has no pages left.
    Done,
    /// The harness failed.
    Failed(String),
}

/// How far a check that stopped had got: how many of `pages` are done, and the first few that
/// aren't, as one of them is where it stopped.
fn progress(done: &BTreeMap<String, Vec<Measured>>, pages: &[String]) -> String {
    let left: Vec<&str> = pages
        .iter()
        .filter(|page| !done.contains_key(*page))
        .map(String::as_str)
        .collect();
    let missing = match left.len() {
        0 => String::new(),
        1..=5 => format!(", not {}", left.join(", ")),
        _ => format!(", not {} and more", left[..5].join(", ")),
    };
    format!("{} of {} pages done{missing}", done.len(), pages.len())
}

/// Waits for every tab to finish, gathering each page's results.
fn collect(
    receiver: &Receiver<News>,
    browser: &mut Browser,
    pages: &[String],
    tabs: usize,
    checked: &[u32],
) -> Result<BTreeMap<String, Vec<Measured>>, String> {
    let started = Instant::now();
    let mut last_news = Instant::now();
    let mut results = BTreeMap::new();
    let mut done = 0;
    while done < tabs {
        if started.elapsed() > DEADLINE {
            return Err(format!(
                "not finished in {} minutes ({})",
                DEADLINE.as_secs() / 60,
                progress(&results, pages)
            ));
        }
        match receiver.recv_timeout(Duration::from_secs(1)) {
            Ok(News::Results(body)) => {
                let (page, measured) = parse_results(&body, checked)?;
                results.insert(page, measured);
                last_news = Instant::now();
            }
            Ok(News::Done) => {
                done += 1;
                last_news = Instant::now();
            }
            Ok(News::Failed(message)) => return Err(format!("the harness failed: {message}")),
            Err(RecvTimeoutError::Disconnected) => return Err("the server stopped".to_owned()),
            Err(RecvTimeoutError::Timeout) => {
                if let Some(status) = browser.exited() {
                    return Err(format!(
                        "the browser exited ({status}) with {}",
                        progress(&results, pages)
                    ));
                }
                if last_news.elapsed() > STALL {
                    return Err(format!(
                        "no news from the browser for {} s ({})",
                        STALL.as_secs(),
                        progress(&results, pages)
                    ));
                }
            }
        }
    }
    if results.len() != pages.len() {
        return Err(format!(
            "the tabs finished with {}",
            progress(&results, pages)
        ));
    }
    Ok(results)
}

/// The browser's program: [`CHROME_ENV`], else the first of the usual places that exists.
pub(super) fn find_chrome() -> Result<PathBuf, String> {
    if let Some(named) = std::env::var_os(CHROME_ENV).filter(|value| !value.is_empty()) {
        let path = PathBuf::from(&named);
        if path.is_file() {
            return Ok(path);
        }
        if let Some(found) = on_path(&named.to_string_lossy()) {
            return Ok(found);
        }
        return Err(format!(
            "{CHROME_ENV} is `{}`, which is not a program; set it to the path of Chrome's or \
             Chromium's program",
            path.display()
        ));
    }
    let mut tried = Vec::new();
    for candidate in usual_places() {
        if candidate.is_file() {
            return Ok(candidate);
        }
        tried.push(candidate.display().to_string());
    }
    for name in [
        "google-chrome",
        "google-chrome-stable",
        "chromium",
        "chromium-browser",
        "chrome",
    ] {
        if let Some(found) = on_path(name) {
            return Ok(found);
        }
        tried.push(format!("{name} on PATH"));
    }
    Err(format!(
        "the page check needs Chrome or Chromium, and found neither (tried {}); install one, or \
         set {CHROME_ENV} to the path of its program, such as `{CHROME_ENV}=/usr/bin/chromium`",
        tried.join(", ")
    ))
}

/// Where Chrome and Chromium install on this system, outside `PATH`.
fn usual_places() -> Vec<PathBuf> {
    let mut places = Vec::new();
    if cfg!(target_os = "macos") {
        for app in [
            "Google Chrome.app/Contents/MacOS/Google Chrome",
            "Chromium.app/Contents/MacOS/Chromium",
        ] {
            places.push(Path::new("/Applications").join(app));
            if let Some(home) = std::env::var_os("HOME") {
                places.push(Path::new(&home).join("Applications").join(app));
            }
        }
    } else if cfg!(windows) {
        for base in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Some(dir) = std::env::var_os(base) {
                places.push(Path::new(&dir).join("Google/Chrome/Application/chrome.exe"));
                places.push(Path::new(&dir).join("Chromium/Application/chrome.exe"));
            }
        }
    }
    places
}

/// `name` in a directory on `PATH`, if it is there.
fn on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let exe = if cfg!(windows) && !name.ends_with(".exe") {
        format!("{name}.exe")
    } else {
        name.to_owned()
    };
    std::env::split_paths(&path)
        .map(|dir| dir.join(&exe))
        .find(|candidate| candidate.is_file())
}

/// A fresh folder for the browser's profile and log, removed when dropped.
pub(super) struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    pub(super) fn new() -> Result<Scratch, String> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        let dir =
            std::env::temp_dir().join(format!("hpr-page-check-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir)
            .map_err(|err| format!("could not create {}: {err}", dir.display()))?;
        Ok(Scratch { dir })
    }

    pub(super) fn profile(&self, tab: usize) -> PathBuf {
        self.dir.join(format!("profile-{tab}"))
    }

    fn log(&self, tab: usize) -> PathBuf {
        self.dir.join(format!("browser-{tab}.log"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // The browser's helpers can take a moment to let go of the profile after it exits.
        for _ in 0..20 {
            if fs::remove_dir_all(&self.dir).is_ok() || !self.dir.exists() {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
        eprintln!("note: could not remove {}", self.dir.display());
    }
}

/// The headless browsers, one per tab (headless Chrome opens one page), stopped when dropped.
struct Browser {
    children: Vec<Child>,
}

impl Browser {
    fn launch(chrome: &Path, scratch: &Scratch, urls: &[String]) -> Result<Browser, String> {
        let mut browser = Browser {
            children: Vec::new(),
        };
        for (tab, url) in urls.iter().enumerate() {
            browser
                .children
                .push(launch_one(chrome, scratch, tab, url)?);
        }
        Ok(browser)
    }

    /// How a browser exited, if one has.
    fn exited(&mut self) -> Option<String> {
        self.children
            .iter_mut()
            .find_map(|child| match child.try_wait() {
                Ok(Some(status)) => Some(status.to_string()),
                Ok(None) => None,
                Err(err) => Some(err.to_string()),
            })
    }

    fn stop(&mut self) {
        for mut child in self.children.drain(..) {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Starts one headless browser that the vitals check drives through DevTools
/// ([`super::vitals`]): its own fresh profile, a blank page, and DevTools on a port the browser
/// picks and writes into the profile.
pub(super) fn launch_debuggable(
    chrome: &Path,
    scratch: &Scratch,
    tab: usize,
) -> Result<Child, String> {
    launch_with(
        chrome,
        scratch,
        tab,
        "about:blank",
        &["--remote-debugging-port=0"],
    )
}

/// Starts one headless browser, with its own fresh profile, on `url`.
fn launch_one(chrome: &Path, scratch: &Scratch, tab: usize, url: &str) -> Result<Child, String> {
    launch_with(chrome, scratch, tab, url, &[])
}

/// Starts one headless browser, with its own fresh profile and the arguments `extra`, on `url`.
fn launch_with(
    chrome: &Path,
    scratch: &Scratch,
    tab: usize,
    url: &str,
    extra: &[&str],
) -> Result<Child, String> {
    let log_path = scratch.log(tab);
    let log = fs::File::create(&log_path)
        .map_err(|err| format!("could not create {}: {err}", log_path.display()))?;
    let profile = scratch.profile(tab);
    fs::create_dir_all(&profile)
        .map_err(|err| format!("could not create {}: {err}", profile.display()))?;
    let mut command = Command::new(chrome);
    command
        .arg("--headless=new")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("--disable-gpu")
        .arg("--disable-extensions")
        .arg("--disable-background-networking")
        .arg("--window-size=1920,1080")
        // A light system, on every machine: mdBook picks a page's first theme by it, and a page
        // read without scripts is read in that one only, so the check would differ by host.
        .arg("--blink-settings=preferredColorScheme=1")
        // Scrollbars that take their 15 px of the window, on every machine, as on Windows and Linux:
        // on a Mac they're drawn over the page, which hides a page laid out for the wider window.
        .arg("--disable-features=OverlayScrollbar,FluentOverlayScrollbar")
        .arg(format!("--user-data-dir={}", profile.display()));
    if cfg!(target_os = "macos") {
        // No prompt for the keychain from a fresh profile.
        command.arg("--use-mock-keychain");
    }
    if cfg!(target_os = "linux") {
        // The pages are the site just built, served from this machine, so the sandbox guards
        // nothing here; and Ubuntu's AppArmor (24.04 on) keeps it from starting on CI.
        command.arg("--no-sandbox").arg("--password-store=basic");
    }
    let err_log = log
        .try_clone()
        .map_err(|err| format!("could not open the browser's log: {err}"))?;
    command
        .args(extra)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(err_log)
        .spawn()
        .map_err(|err| format!("could not start {}: {err}", chrome.display()))
}

impl Drop for Browser {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The static file server the browser loads the site and the harness from.
pub(super) struct Server {
    pub(super) address: SocketAddr,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// What every connection's thread shares.
struct Shared {
    /// The built site.
    site: PathBuf,
    /// The plan, as `/__check/pages.json` serves it, or the search check's index in its place.
    plan: String,
    /// The pages no tab has taken yet.
    queue: Mutex<VecDeque<String>>,
    sender: Mutex<Sender<News>>,
    /// Whether text is sent compressed with gzip to a browser that accepts it, as GitHub Pages
    /// sends it (the vitals check); the page check reads the site uncompressed.
    compress: bool,
}

impl Server {
    /// The server the vitals check loads the site from: the site and the check's own files, text
    /// compressed as GitHub Pages compresses it.
    pub(super) fn start_compressed(site: PathBuf) -> Result<Server, String> {
        let (sender, _) = mpsc::channel();
        Server::open(site, String::new(), Vec::new(), sender, true)
    }

    /// The server the search check loads the site from, with `document` where the page check has
    /// its plan, at `/__check/pages.json`.
    pub(super) fn start_beside(site: PathBuf, document: String) -> Result<Server, String> {
        let (sender, _) = mpsc::channel();
        Server::open(site, document, Vec::new(), sender, false)
    }

    fn start(
        site: PathBuf,
        plan: String,
        queue: Vec<String>,
        sender: Sender<News>,
    ) -> Result<Server, String> {
        Server::open(site, plan, queue, sender, false)
    }

    fn open(
        site: PathBuf,
        plan: String,
        queue: Vec<String>,
        sender: Sender<News>,
        compress: bool,
    ) -> Result<Server, String> {
        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|err| format!("could not start the page check's server: {err}"))?;
        let address = listener
            .local_addr()
            .map_err(|err| format!("could not read the server's address: {err}"))?;
        let stop = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(Shared {
            site,
            plan,
            queue: Mutex::new(queue.into()),
            sender: Mutex::new(sender),
            compress,
        });
        let stopping = Arc::clone(&stop);
        let thread = thread::spawn(move || {
            for stream in listener.incoming() {
                if stopping.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(stream) = stream else { continue };
                let shared = Arc::clone(&shared);
                thread::spawn(move || {
                    // A connection that fails is the browser's to report, as a load that failed.
                    let _ = serve(stream, &shared);
                });
            }
        });
        Ok(Server {
            address,
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Wakes the listener, which then sees `stop`.
        let _ = TcpStream::connect(self.address);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// A response: status, content type and body.
type Response = (u16, &'static str, Vec<u8>);

/// Answers one request on `stream`.
fn serve(stream: TcpStream, shared: &Shared) -> Result<(), String> {
    stream
        .set_read_timeout(Some(Duration::from_secs(30)))
        .map_err(|err| err.to_string())?;
    let mut writer = stream.try_clone().map_err(|err| err.to_string())?;
    let mut reader = BufReader::new(stream);
    let mut head_bytes = 0;
    let mut request_line = String::new();
    head_bytes += reader
        .read_line(&mut request_line)
        .map_err(|err| err.to_string())?;
    let mut length = 0usize;
    let mut gzip = false;
    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line).map_err(|err| err.to_string())?;
        head_bytes += read;
        if read == 0 || line == "\r\n" || line == "\n" || head_bytes > MOST_HEAD_BYTES {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(usize::MAX);
            } else if name.trim().eq_ignore_ascii_case("accept-encoding") {
                gzip = value
                    .split(',')
                    .any(|coding| coding.split(';').next().unwrap_or("").trim() == "gzip");
            }
        }
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();
    let (status, kind, body) = if head_bytes > MOST_HEAD_BYTES {
        (431, "text/plain", b"request head too large".to_vec())
    } else if length > MOST_BODY_BYTES {
        (413, "text/plain", b"request body too large".to_vec())
    } else {
        let mut body = vec![0; length];
        reader
            .read_exact(&mut body)
            .map_err(|err| err.to_string())?;
        respond(method, target, body, shared)
    };
    let (body, encoding) = if shared.compress && gzip && compressible(kind) {
        (
            gzipped(&body)?,
            "Content-Encoding: gzip\r\nVary: Accept-Encoding\r\n",
        )
    } else {
        (body, "")
    };
    let head = format!(
        "HTTP/1.1 {status} {}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n{encoding}\
         Cache-Control: max-age=600\r\nConnection: close\r\n\r\n",
        reason(status),
        body.len()
    );
    writer
        .write_all(head.as_bytes())
        .map_err(|err| err.to_string())?;
    if method != "HEAD" {
        writer.write_all(&body).map_err(|err| err.to_string())?;
    }
    writer.flush().map_err(|err| err.to_string())
}

/// Whether GitHub Pages compresses a response of type `kind`: text, scripts, JSON and SVG, not
/// fonts or images, which are compressed already.
fn compressible(kind: &str) -> bool {
    kind.starts_with("text/") || kind.starts_with("application/json") || kind == "image/svg+xml"
}

/// `body` compressed with gzip at the default level.
fn gzipped(body: &[u8]) -> Result<Vec<u8>, String> {
    use flate2::Compression;
    use flate2::write::GzEncoder;
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(body)
        .and_then(|()| encoder.finish())
        .map_err(|err| format!("could not compress a response: {err}"))
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Content Too Large",
        431 => "Request Header Fields Too Large",
        _ => "Internal Server Error",
    }
}

/// The response to one request: the check's own paths, else a file of the site.
fn respond(method: &str, target: &str, body: Vec<u8>, shared: &Shared) -> Response {
    let Some(path) = site_path(target) else {
        return (400, "text/plain", b"bad path".to_vec());
    };
    if let Some(name) = path.strip_prefix(CHECK_PREFIX) {
        return respond_check(method, name, body, shared);
    }
    if method != "GET" && method != "HEAD" {
        return (405, "text/plain", b"GET only".to_vec());
    }
    let mut file = shared.site.join(&path);
    if file.is_dir() {
        file = file.join("index.html");
    }
    match fs::read(&file) {
        Ok(bytes) => (200, content_type(&path), bytes),
        Err(_) => (404, "text/plain", b"not found".to_vec()),
    }
}

/// The check's own paths under `/__check/`.
fn respond_check(method: &str, name: &str, body: Vec<u8>, shared: &Shared) -> Response {
    let send = |news: News| {
        if let Ok(sender) = shared.sender.lock() {
            // The main thread has stopped listening only once it has failed already.
            let _ = sender.send(news);
        }
    };
    let text = || String::from_utf8_lossy(&body).into_owned();
    if method == "GET"
        && let Some((kind, body, delay)) = super::vitals::served(name)
    {
        // The vitals check's late stylesheet is held back here, on its own connection.
        thread::sleep(delay);
        return (200, kind, body);
    }
    match (method, name) {
        ("GET", "harness.html") => (200, "text/html; charset=utf-8", HARNESS_HTML.into()),
        ("GET", "pages.js") => (200, "text/javascript; charset=utf-8", HARNESS_JS.into()),
        ("GET", "fusionspace-check.js") => {
            (200, "text/javascript; charset=utf-8", SYSTEM_JS.into())
        }
        ("GET", "pages.json") => (200, "application/json", shared.plan.clone().into_bytes()),
        ("POST", "next") => {
            let next = shared
                .queue
                .lock()
                .ok()
                .and_then(|mut queue| queue.pop_front());
            let answer = serde_json::json!({ "page": next }).to_string();
            (200, "application/json", answer.into_bytes())
        }
        ("POST", "result") => {
            send(News::Results(text()));
            (200, "application/json", b"{}".to_vec())
        }
        ("POST", "done") => {
            send(News::Done);
            (200, "application/json", b"{}".to_vec())
        }
        ("POST", "error") => {
            send(News::Failed(text()));
            (200, "application/json", b"{}".to_vec())
        }
        ("GET", _) => match CANARIES.iter().find(|canary| canary.file == name) {
            Some(canary) => (200, "text/html; charset=utf-8", canary_html(canary).into()),
            None => (404, "text/plain", b"not found".to_vec()),
        },
        _ => (405, "text/plain", b"not allowed".to_vec()),
    }
}

/// The file a request's target names, relative to the site: query and fragment dropped, escapes
/// decoded, `index.html` for a folder. `None` for a target that would leave the site (`..`), or
/// names a drive or a backslash path, or isn't an absolute path.
fn site_path(target: &str) -> Option<String> {
    let path = target.split(['?', '#']).next()?;
    let path = path.strip_prefix('/')?;
    let decoded = percent_decode(path)?;
    let mut parts = Vec::new();
    for part in decoded.split('/') {
        if part.is_empty() {
            continue;
        }
        if part == "." || part == ".." || part.contains(['\\', ':', '\0']) {
            return None;
        }
        parts.push(part);
    }
    let mut out = parts.join("/");
    if out.is_empty() {
        out.push_str("index.html");
    } else if decoded.ends_with('/') {
        out.push_str("/index.html");
    }
    Some(out)
}

/// `%XX` escapes decoded; `None` for a broken escape or bytes that aren't UTF-8.
fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The content type a file of the site is served with, by its extension.
fn content_type(path: &str) -> &'static str {
    let extension = path.rsplit_once('.').map_or("", |(_, ext)| ext);
    match extension.to_ascii_lowercase().as_str() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_run_from_320_to_1920_in_steps_of_40() {
        let list = widths();
        assert_eq!(list.len(), 41);
        assert_eq!(list.first(), Some(&320));
        assert_eq!(list.last(), Some(&1920));
        assert!(list.windows(2).all(|pair| pair[1] - pair[0] == 40));
    }

    #[test]
    fn ranges_join_consecutive_widths() {
        assert_eq!(ranges(&[], STEP_PX), "");
        assert_eq!(ranges(&[320], STEP_PX), "320");
        assert_eq!(ranges(&[320, 360, 400], STEP_PX), "320 to 400");
        assert_eq!(ranges(&[320, 360, 400, 480], STEP_PX), "320 to 400, 480");
        assert_eq!(
            ranges(&[320, 400, 440, 1920], STEP_PX),
            "320, 400 to 440, 1920"
        );
        // A part's widths are a part's step apart: 120 px for part 1 of 3.
        let step = Part { index: 1, count: 3 }.step_px();
        assert_eq!(ranges(&[320, 440, 560, 800], step), "320 to 560, 800");
    }

    #[test]
    fn a_check_that_stopped_names_the_pages_it_was_waiting_for() {
        let pages: Vec<String> = (1..=7).map(|n| format!("{n}.html")).collect();
        let done = |n: usize| pages[..n].iter().map(|p| (p.clone(), Vec::new())).collect();
        assert_eq!(progress(&done(7), &pages), "7 of 7 pages done");
        assert_eq!(progress(&done(6), &pages), "6 of 7 pages done, not 7.html");
        assert_eq!(
            progress(&done(1), &pages),
            "1 of 7 pages done, not 2.html, 3.html, 4.html, 5.html, 6.html and more"
        );
    }

    #[test]
    fn paths_stay_inside_the_site() {
        assert_eq!(site_path("/"), Some("index.html".to_owned()));
        assert_eq!(site_path("/a.html?x=1#y"), Some("a.html".to_owned()));
        assert_eq!(
            site_path("/physics/"),
            Some("physics/index.html".to_owned())
        );
        assert_eq!(site_path("/a%20b.html"), Some("a b.html".to_owned()));
        assert_eq!(site_path("//a.html"), Some("a.html".to_owned()));
        assert_eq!(site_path("/../secret"), None);
        assert_eq!(site_path("/a/../../secret"), None);
        assert_eq!(site_path("/%2e%2e/secret"), None);
        assert_eq!(site_path("/a/%2E%2E/b"), None);
        assert_eq!(site_path("/..%5csecret"), None);
        assert_eq!(site_path("/C:/Windows"), None);
        assert_eq!(site_path("/a%00b"), None);
        assert_eq!(site_path("/a%zz"), None);
        assert_eq!(site_path("/a%2"), None);
        assert_eq!(site_path("/%ff"), None);
        assert_eq!(site_path("a.html"), None);
        assert_eq!(site_path("http://example.com/a"), None);
    }

    /// One width's results as the harness posts them.
    fn width_json(width: u32, scroll: u32, past: usize, cut: usize, overlap: usize) -> String {
        let examples = |n: usize, field: &str| {
            let list: Vec<String> = (0..n.min(3))
                .map(|_| format!(r#"{{"selector":"main>p","text":"Apogee","{field}":2400}}"#))
                .collect();
            list.join(",")
        };
        let overlaps: Vec<String> = (0..overlap.min(3))
            .map(|_| r#"{"a":"Apogee","b":"Top speed","width":40,"height":12}"#.to_owned())
            .collect();
        format!(
            r#"{{"width":{width},"error":null,"printed":{printed},"landed":{landed},"client_width":{cw},"scroll_width":{scroll},
            "past":[{past_list}],"past_count":{past},"cut":[{cut_list}],"cut_count":{cut},
            "overlaps":[{overlap_list}],"overlap_count":{overlap}}}"#,
            cw = width - 15,
            printed = width == PRINT_PX,
            landed = width == NARROWEST_PX,
            past_list = examples(past, "right"),
            cut_list = examples(cut, "lost"),
            overlap_list = overlaps.join(","),
        )
    }

    fn page_json(page: &str, each: impl Fn(u32) -> String) -> String {
        page_json_at(page, &widths(), each)
    }

    fn page_json_at(page: &str, at: &[u32], each: impl Fn(u32) -> String) -> String {
        let list: Vec<String> = at.iter().copied().map(each).collect();
        format!(r#"{{"page":"{page}","widths":[{}]}}"#, list.join(","))
    }

    #[test]
    fn the_parts_split_the_widths_evenly_and_cover_each_once() {
        assert_eq!(Part::WHOLE.widths(), widths());
        for count in [2, 3, 4, 41] {
            let mut all: Vec<u32> = Vec::new();
            for index in 1..=count {
                let part = Part::parse(&format!("{index}/{count}")).unwrap();
                let list = part.widths();
                // Interleaved: every part starts among the narrowest and ends among the widest.
                assert!(
                    list[0] < NARROWEST_PX + STEP_PX * count as u32,
                    "{part:?} {list:?}"
                );
                assert!(
                    *list.last().unwrap() + STEP_PX * count as u32 > WIDEST_PX,
                    "{part:?} {list:?}"
                );
                assert!(list.len().abs_diff(widths().len() / count) <= 1, "{part:?}");
                all.extend(list);
            }
            all.sort_unstable();
            assert_eq!(all, widths(), "{count} parts");
        }
        assert_eq!(Part::parse("2/3").unwrap().widths()[..3], [360, 480, 600]);
    }

    #[test]
    fn a_part_is_read_as_k_of_n() {
        assert_eq!(Part::parse("1/1"), Ok(Part::WHOLE));
        assert_eq!(Part::parse("3/3"), Ok(Part { index: 3, count: 3 }));
        for bad in [
            "0/3", "4/3", "1/42", "3", "a/3", "1/", "/3", "-1/3", "1/3/3",
        ] {
            let err = Part::parse(bad).unwrap_err();
            assert!(err.contains(&format!("`{bad}`")), "{bad}: {err}");
        }
    }

    #[test]
    fn results_parse_and_name_each_problem() {
        let body = page_json("guide.html", |w| {
            let fits = w - 15;
            match w {
                320..=400 => width_json(w, fits + 90, 1, 0, 0),
                480 => width_json(w, fits, 2, 0, 0),
                1920 => width_json(w, fits, 0, 1, 4),
                _ => width_json(w, fits, 0, 0, 0),
            }
        });
        let (page, measured) = parse_results(&body, &widths()).unwrap();
        assert_eq!(page, "guide.html");
        let problems = page_problems(&page, &measured, STEP_PX);
        assert_eq!(problems.len(), 3, "{problems:#?}");
        assert!(problems[0].starts_with("guide.html: wider than the window at 320 to 400, 480 px; at 320 px, the page is 395 px wide in a 305 px window; `main>p` (\"Apogee\") reaches 2400 px"), "{}", problems[0]);
        assert!(
            problems[1]
                .starts_with("guide.html: text or a box cut off by the box around it at 1920 px"),
            "{}",
            problems[1]
        );
        assert!(problems[2].contains("text over text, or a formula's letter over its superscript or past its end at 1920 px; at 1920 px, \"Apogee\" and \"Top speed\" overlap 40 by 12 px"), "{}", problems[2]);
    }

    #[test]
    fn mdbook_defaults_are_named_by_kind() {
        let body = page_json("guide.html", |w| {
            let plain = width_json(w, w - 15, 0, 0, 0);
            plain.replacen(
                "\"overlap_count\":0}",
                r#""overlap_count":0,"color":[{"selector":"main>pre>code>span.hljs-string","property":"color","value":"rgb(0, 130, 0)","theme":"light"}],"color_count":1,"shape":[],"shape_count":0,"motion":[{"selector":"nav.sidebar","property":"transition","value":"0.3s ease","theme":"navy"}],"motion_count":2}"#,
                1,
            )
        });
        let (page, measured) = parse_results(&body, &widths()).unwrap();
        let problems = page_problems(&page, &measured, STEP_PX);
        assert_eq!(problems.len(), 2, "{problems:#?}");
        assert_eq!(
            problems[0],
            "guide.html: a color off the system's roles at 320 to 1920 px; at 320 px, \
             `main>pre>code>span.hljs-string` has color `rgb(0, 130, 0)` (light)"
        );
        assert_eq!(
            problems[1],
            "guide.html: motion off the system's durations at 320 to 1920 px; at 320 px, \
             `nav.sidebar` has transition `0.3s ease` (navy)"
        );
        // Each kind has a canary that must show it, and the ordinary page and one that snaps
        // with reduced motion must show none.
        for kind in [Kind::Color, Kind::Shape, Kind::Motion] {
            assert!(
                CANARIES.iter().any(|canary| canary.expect == [kind]),
                "{kind:?}"
            );
        }
        let passing: Vec<&str> = CANARIES
            .iter()
            .filter(|canary| canary.expect.is_empty())
            .map(|canary| canary.file)
            .collect();
        assert!(passing.contains(&"canary-motion-snaps.html"), "{passing:?}");
    }

    #[test]
    fn what_a_keyboard_and_forced_colors_need_is_named_by_kind() {
        let body = page_json("guide.html", |w| {
            let plain = width_json(w, w - 15, 0, 0, 0);
            let sticky = usize::from(w >= 1080);
            plain.replacen(
                "\"overlap_count\":0}",
                &format!(
                    r#""overlap_count":0,"contrast":[{{"selector":"main>p","property":"color","value":"rgb(152, 161, 184) at 2.35 : 1, under 4.5 : 1","theme":"light"}}],"contrast_count":1,"focus":[{{"selector":"button#mdbook-theme-toggle","property":"outline","value":"1px auto rgb(0, 95, 204), offset 0px","theme":"light"}}],"focus_count":1,"forced":[{{"selector":"main>pre>code","property":"background-color","value":"rgb(255, 255, 255) with no border","theme":"light"}}],"forced_count":3,"sticky":[],"sticky_count":{sticky}}}"#
                ),
                1,
            )
        });
        let (page, measured) = parse_results(&body, &widths()).unwrap();
        let problems = page_problems(&page, &measured, STEP_PX);
        assert_eq!(problems.len(), 4, "{problems:#?}");
        assert_eq!(
            problems[0],
            "guide.html: text under the contrast floor at 320 to 1920 px; at 320 px, `main>p` has \
             color `rgb(152, 161, 184) at 2.35 : 1, under 4.5 : 1` (light)"
        );
        assert_eq!(
            problems[1],
            "guide.html: a focus ring off the system's at 320 to 1920 px; at 320 px, \
             `button#mdbook-theme-toggle` has outline `1px auto rgb(0, 95, 204), offset 0px` \
             (light)"
        );
        assert!(
            problems[2].starts_with(
                "guide.html: something forced colors would erase at 320 to 1920 px; at 320 px, \
                 `main>pre>code` has background-color"
            ),
            "{}",
            problems[2]
        );
        assert!(
            problems[3].starts_with(
                "guide.html: a sticky bar that can hide what is focused, or one the page carries \
                 at 1080 to 1920 px"
            ),
            "{}",
            problems[3]
        );
        // Each kind has a canary that must show it alone, and one beside it that must pass.
        for kind in [
            Kind::Contrast,
            Kind::Focus,
            Kind::Forced,
            Kind::Sticky,
            Kind::Icon,
            Kind::Selection,
        ] {
            assert!(
                CANARIES.iter().any(|canary| canary.expect == [kind]),
                "{kind:?}"
            );
        }
        let passing: Vec<&str> = CANARIES
            .iter()
            .filter(|canary| canary.expect.is_empty())
            .map(|canary| canary.file)
            .collect();
        for file in [
            "canary-contrast-large.html",
            "canary-forced-border.html",
            "canary-forced-mask-kept.html",
            "canary-sticky-padded.html",
            "canary-icon-sized.html",
        ] {
            assert!(passing.contains(&file), "{file}: {passing:?}");
        }
        assert!(
            CANARIES.iter().any(
                |canary| canary.file == "canary-smooth.html" && canary.expect == [Kind::Motion]
            )
        );
    }

    #[test]
    fn the_header_and_the_title_block_have_canaries_both_ways() {
        // Each kind has canaries that must show it alone, and the frame drawn as the system's
        // must pass.
        for (kind, least) in [
            (Kind::Header, 21),
            (Kind::TitleBlock, 20),
            (Kind::Print, 19),
        ] {
            let failing = CANARIES
                .iter()
                .filter(|canary| canary.expect == [kind])
                .count();
            assert!(failing >= least, "{kind:?}: {failing}");
        }
        assert!(CANARIES.iter().any(|canary| {
            canary.file == "canary-frame.html"
                && canary.expect.is_empty()
                && canary.after.contains("class=\"fs-lockup\"")
                && canary.after.contains("<footer class=\"fs-titleblock\"")
        }));
        assert!(CANARIES.iter().any(|canary| {
            canary.file == "canary-foot.html"
                && canary.expect.is_empty()
                && canary.after.contains("<footer class=\"fs-foot\"")
        }));
        assert!(CANARIES.iter().any(|canary| {
            canary.file == "canary-search.html"
                && canary.expect.is_empty()
                && canary.after.contains("id=\"mdbook-searchbar\"")
        }));
        assert_eq!(Kind::Header.describe(), "a header off the system's");
        assert_eq!(
            Kind::TitleBlock.describe(),
            "a footer or a title block off the system's or not last"
        );
    }

    #[test]
    fn the_notice_strip_has_canaries_both_ways() {
        // ADR-275: the page check draws the notice strip on a day in each month, in each theme,
        // on the landing page, and fails one cut, drawn over the text or the header, or with no
        // label, and a script that doesn't run, draws nothing at load or picks nothing; a strip drawn as the system's
        // passes.
        for file in [
            "canary-notice-cut.html",
            "canary-notice-over.html",
            "canary-notice-header.html",
            "canary-notice-dead.html",
            "canary-notice-late.html",
            "canary-notice-none.html",
            "canary-notice-unlabeled.html",
        ] {
            assert!(
                CANARIES
                    .iter()
                    .any(|canary| canary.file == file && canary.expect == [Kind::Notice]),
                "{file}"
            );
        }
        assert!(CANARIES.iter().any(|canary| {
            canary.file == "canary-notice.html"
                && canary.expect.is_empty()
                && canary.after.contains("window.FSNotice")
        }));
        let script = include_str!("pages.js");
        for part in [
            "page === 'start-here.html' || page.indexOf('__check/') === 0",
            "const NOTICE_THEMES = ['light', 'navy', 'rust'];",
            "for (let month = 0; month < 12; month++) {",
        ] {
            assert!(script.contains(part), "pages.js lacks `{part}`");
        }
    }

    #[test]
    fn field_is_offered_and_read_with_its_canaries() {
        // ADR-344: the switch offers Field, mdBook's rust theme, and the page check reads every
        // page that switches in it, with the field theme's roles, failing a color off them, a
        // Field button that doesn't put the page in rust and a saved Field forgotten.
        assert!(super::super::switch::CHOICES.contains(&("rust", "Field")));
        for needed in [
            "rust: ['#FFFFFF', '#98A1B8', '#0B0F1C', '#2A3248', '#566079', '#3350D6', '#AC001E', \
             '#B34F0C',\n      '#0A6355', '#A22488', '#F5AF20'],",
            "rust: '#3350D6'",
            "return ['rust', first === 'navy' ? 'light' : 'navy'].filter(",
            "const SWITCH_CHOICES = ['Auto', 'Light', 'Dark', 'Field'];",
        ] {
            assert!(HARNESS_JS.contains(needed), "{needed}");
        }
        for (file, kind) in [
            ("canary-field.html", Kind::Color),
            ("canary-switch-field-dead.html", Kind::Switch),
            ("canary-switch-field-forgotten.html", Kind::Switch),
        ] {
            let found: Vec<_> = CANARIES.iter().filter(|c| c.file == file).collect();
            assert_eq!(found.len(), 1, "{file}");
            assert_eq!(found[0].expect, [kind], "{file}");
        }
        for file in [
            "canary-switch-field-dead.html",
            "canary-switch-field-forgotten.html",
        ] {
            assert!(PRESSED.contains(&file), "{file}");
        }
    }

    #[test]
    fn rings_code_and_the_menu_key_have_their_canaries() {
        // ADR-345: a ring cut by a box, a code block scrolling sideways, and a menu button
        // the keyboard can't reach or press, each with a canary that shows it alone.
        for (file, kinds) in [
            ("canary-focus-cut.html", &[Kind::Focus][..]),
            ("canary-focus-scrollbox.html", &[Kind::Focus][..]),
            ("canary-focus-top.html", &[Kind::Focus][..]),
            ("canary-focus-bottom.html", &[Kind::Focus][..]),
            ("canary-code-scrolls.html", &[Kind::Scrolls][..]),
            ("canary-squeezed.html", &[Kind::Squeezed][..]),
            ("canary-menu-unreached.html", &[Kind::Header][..]),
            ("canary-menu-key-dead.html", &[Kind::Header][..]),
            ("canary-menu-lifted.html", &[Kind::Sticky][..]),
            ("canary-menu-held.html", &[][..]),
            ("canary-sidebar-scroller.html", &[Kind::Header][..]),
        ] {
            let found: Vec<_> = CANARIES.iter().filter(|c| c.file == file).collect();
            assert_eq!(found.len(), 1, "{file}");
            assert_eq!(found[0].expect, kinds, "{file}");
        }
        for file in KEYED {
            assert!(CANARIES.iter().any(|c| c.file == file), "{file}");
        }
        for file in NARROW {
            assert!(CANARIES.iter().any(|c| c.file == file), "{file}");
        }
        for (file, _) in ALSO {
            assert!(CANARIES.iter().any(|c| c.file == file), "{file}");
        }
        for needed in [
            "' px, a code block'",
            "const RING_OUT_PX = 4;",
            "function probeMenuKey(win, doc)",
            "its ring cut by the side of ",
            "the strip along the window\\'s top",
            "scrollPaddingBottom",
            "px when not stuck, a band over the page",
            "a box the keyboard focuses in a sidebar ",
            "KEYED_BOX + ', by the menu button with no slide'",
        ] {
            assert!(HARNESS_JS.contains(needed), "{needed}");
        }
    }

    #[test]
    fn the_parts_and_the_switch_have_canaries_both_ways() {
        // Each kind has canaries that must show it alone, and one drawn as the system's that
        // must pass.
        for (kind, least, passing) in [
            (Kind::Part, 14, "canary-parts.html"),
            (Kind::TitleBlock, 20, "canary-chip-released.html"),
            (Kind::Switch, 13, "canary-switch.html"),
        ] {
            let failing = CANARIES
                .iter()
                .filter(|canary| canary.expect == [kind])
                .count();
            assert!(failing >= least, "{kind:?}: {failing}");
            assert!(
                CANARIES
                    .iter()
                    .any(|canary| canary.file == passing && canary.expect.is_empty()),
                "{passing}"
            );
        }
        assert_eq!(Kind::Part.describe(), "an intro or a part off the system's");
        assert_eq!(Kind::Switch.describe(), "a theme switch off the system's");
    }

    #[test]
    fn the_frame_is_named_by_kind() {
        let body = page_json("guide.html", |w| {
            let plain = width_json(w, w - 15, 0, 0, 0);
            let gutter = if w >= 720 { 1 } else { 0 };
            plain.replacen(
                "\"overlap_count\":0}",
                &format!(
                    r#""overlap_count":0,"type":[{{"selector":"main>h1","property":"font","value":"32px/41.6px Cascadia Mono","theme":"{w} px"}}],"type_count":1,"narrow":[{{"selector":"main>p","property":"prose held to 160 px","value":"in a box of 288 px","theme":"{w} px"}}],"narrow_count":4,"gutter":[],"gutter_count":{gutter}}}"#
                ),
                1,
            )
        });
        let (page, measured) = parse_results(&body, &widths()).unwrap();
        let problems = page_problems(&page, &measured, STEP_PX);
        assert_eq!(problems.len(), 3, "{problems:#?}");
        assert_eq!(
            problems[0],
            "guide.html: type off the system's scale at 320 to 1920 px; at 320 px, `main>h1` has \
             font `32px/41.6px Cascadia Mono` (320 px)"
        );
        assert_eq!(
            problems[1],
            "guide.html: prose narrower than its column at 320 to 1920 px; at 320 px, \
             `main>p` has prose held to 160 px `in a box of 288 px` (320 px)"
        );
        assert!(
            problems[2].starts_with("guide.html: gutters off the system's at 720 to 1920 px"),
            "{}",
            problems[2]
        );
        // Each kind has a canary that must show it, and the ordinary page, prose filling its
        // column and a page on the reading scale must show none.
        for kind in [
            Kind::Type,
            Kind::Narrow,
            Kind::Math,
            Kind::Column,
            Kind::Gutter,
            Kind::Squeezed,
            Kind::Scrolls,
            Kind::Note,
        ] {
            assert!(
                CANARIES.iter().any(|canary| canary.expect == [kind]),
                "{kind:?}"
            );
        }
        let passing: Vec<&str> = CANARIES
            .iter()
            .filter(|canary| canary.expect.is_empty())
            .map(|canary| canary.file)
            .collect();
        for file in ["canary-fill.html", "canary-reading.html"] {
            assert!(passing.contains(&file), "{file}: {passing:?}");
        }
    }

    #[test]
    fn a_figure_shown_smaller_than_drawn_is_named() {
        let body = page_json("cli.html", |w| {
            let plain = width_json(w, w - 15, 0, 0, 0);
            if w < 1320 {
                return plain;
            }
            plain.replacen(
                "\"overlap_count\":0}",
                r#""overlap_count":0,"shrunk":[{"selector":"main>p>label>img","text":"images/sim-plot.svg","natural":960,"shown":750,"why":"room for 960 px"}],"shrunk_count":1}"#,
                1,
            )
        });
        let (page, measured) = parse_results(&body, &widths()).unwrap();
        let problems = page_problems(&page, &measured, STEP_PX);
        assert_eq!(problems.len(), 1, "{problems:#?}");
        assert!(
            problems[0].starts_with(
                "cli.html: a figure shown smaller than drawn, or its zoom not over the window at 1320 to 1920 px; at 1320 px, \
                 `main>p>label>img` (\"images/sim-plot.svg\") drawn 960 px wide, shown 750 px, \
                 with room for 960 px"
            ),
            "{}",
            problems[0]
        );
        // The canaries hold each way the rule fails, and the ordinary page a zoomable figure.
        let shrunk: Vec<&str> = CANARIES
            .iter()
            .filter(|canary| canary.expect == [Kind::Shrunk])
            .map(|canary| canary.file)
            .collect();
        assert_eq!(
            shrunk,
            [
                "canary-figure-room.html",
                "canary-figure-no-zoom.html",
                "canary-figure-zoom-held.html",
                "canary-figure-zoom-centered.html",
                "canary-figure-zoom-past.html",
                "canary-figure-zoom-covered.html",
                "canary-figure-zoom-keys.html",
                "canary-figure-zoom-unsaid.html",
                "canary-figure-zoom-sidebar.html",
                "canary-figure-zoom-sidebar-covers.html",
                "canary-figure-zoom-layer.html",
                "canary-figure-zoom-contained.html",
                "canary-figure-drawn-zoom.html",
            ]
        );
        assert!(canary_html(&CANARIES[0]).contains("class=\"checkbox-img\""));
    }

    #[test]
    fn a_page_without_problems_has_none() {
        let body = page_json("index.html", |w| width_json(w, w - 15, 0, 0, 0));
        let (page, measured) = parse_results(&body, &widths()).unwrap();
        assert!(page_problems(&page, &measured, STEP_PX).is_empty());
    }

    #[test]
    fn print_is_read_at_the_width_nearest_a_sheet_of_paper() {
        assert_eq!(print_width(&widths()), 720);
        assert_eq!(print_width(&[320, 680, 760, 1920]), 680);
        assert_eq!(print_width(&[1040, 400]), 400);
        assert_eq!(print_width(&[]), 0);
        for count in [1, 2, 3, 4] {
            for index in 1..=count {
                let list = Part { index, count }.widths();
                let at = print_width(&list);
                assert!(list.contains(&at), "{index}/{count}");
                assert!(
                    at.abs_diff(PRINT_PX) < STEP_PX * count as u32,
                    "{index}/{count}"
                );
            }
        }
    }

    #[test]
    fn what_prints_is_read_once_and_named() {
        let printing = r#""overlap_count":0,"print":[{"selector":"main>p>a::after","property":"content","value":"no address (cli.html)","theme":"print, from light"}],"print_count":1}"#;
        let body = page_json("guide.html", |w| {
            let plain = width_json(w, w - 15, 0, 0, 0);
            if w == PRINT_PX {
                plain.replacen("\"overlap_count\":0}", printing, 1)
            } else {
                plain
            }
        });
        let (page, measured) = parse_results(&body, &widths()).unwrap();
        assert_eq!(
            page_problems(&page, &measured, STEP_PX),
            [
                "guide.html: a page that prints off the system's at 720 px; at 720 px, \
              `main>p>a::after` has content `no address (cli.html)` (print, from light)"
            ]
        );
        // A canary that prints wrong shows it at the one width read on paper, and passes.
        let link = canary("canary-print-link.html");
        assert_eq!(link.expect, &[Kind::Print]);
        assert!(canary_verdict(link, &measured).is_ok());
        // Not read on paper at all, or at two widths: the check is broken, and a page fails.
        for printed in [&[][..], &[680, 720][..]] {
            let body = page_json("guide.html", |w| {
                width_json(w, w - 15, 0, 0, 0).replacen(
                    &format!("\"printed\":{}", w == PRINT_PX),
                    &format!("\"printed\":{}", printed.contains(&w)),
                    1,
                )
            });
            let (page, measured) = parse_results(&body, &widths()).unwrap();
            assert_eq!(
                page_problems(&page, &measured, STEP_PX),
                ["guide.html: was not read on paper at exactly one width of the run"]
            );
            let err = canary_verdict(canary("canary-mark-words.html"), &measured).unwrap_err();
            assert!(err.contains("was not read on paper"), "{err}");
        }
    }

    #[test]
    fn links_to_headings_are_followed_once_at_the_narrowest_width() {
        assert_eq!(landing_width(&widths()), NARROWEST_PX);
        assert_eq!(landing_width(&[1040, 400, 680]), 400);
        assert_eq!(landing_width(&[]), 0);
        let missed = r#""overlap_count":0,"landing":[{"selector":"h2#accuracy-so-far","property":"top after a link to it","value":"10982 px down the window, where it lands at 190 px with nothing skipped","theme":"320 px"}],"landing_count":1}"#;
        let body = page_json("start-here.html", |w| {
            let plain = width_json(w, w - 15, 0, 0, 0);
            if w == NARROWEST_PX {
                plain.replacen("\"overlap_count\":0}", missed, 1)
            } else {
                plain
            }
        });
        let (page, measured) = parse_results(&body, &widths()).unwrap();
        assert_eq!(
            page_problems(&page, &measured, STEP_PX),
            [
                "start-here.html: a link to a heading that lands away from it at 320 px; at \
                 320 px, `h2#accuracy-so-far` has top after a link to it `10982 px down the \
                 window, where it lands at 190 px with nothing skipped` (320 px)"
            ]
        );
        // The canary that misses shows it at the one width its links are followed, and passes;
        // one that expects nothing fails.
        let short = canary("canary-landing-short.html");
        assert_eq!(short.expect, &[Kind::Landing]);
        assert!(canary_verdict(short, &measured).is_ok());
        let err = canary_verdict(canary("canary-ordinary.html"), &measured).unwrap_err();
        assert!(
            err.contains("at 320 px: `a link to a heading that lands away from it` was found"),
            "{err}"
        );
        // Not followed at all, or at two widths: the check is broken, and a page fails.
        for landed in [&[][..], &[320, 360][..]] {
            let body = page_json("start-here.html", |w| {
                width_json(w, w - 15, 0, 0, 0).replacen(
                    &format!("\"landed\":{}", w == NARROWEST_PX),
                    &format!("\"landed\":{}", landed.contains(&w)),
                    1,
                )
            });
            let (page, measured) = parse_results(&body, &widths()).unwrap();
            assert_eq!(
                page_problems(&page, &measured, STEP_PX),
                [
                    "start-here.html: its links to its headings were not followed at exactly \
                     one width of the run"
                ]
            );
            let err = canary_verdict(canary("canary-ordinary.html"), &measured).unwrap_err();
            assert!(err.contains("links to its headings"), "{err}");
        }
    }

    #[test]
    fn a_failed_load_is_a_problem() {
        let body = page_json("index.html", |w| {
            if w == 360 {
                r#"{"width":360,"error":"did not load in 60 s"}"#.to_owned()
            } else {
                width_json(w, w - 15, 0, 0, 0)
            }
        });
        let (page, measured) = parse_results(&body, &widths()).unwrap();
        let problems = page_problems(&page, &measured, STEP_PX);
        assert_eq!(
            problems,
            ["index.html: could not be measured at 360 px: did not load in 60 s"]
        );
    }

    #[test]
    fn results_must_hold_every_width() {
        let body = r#"{"page":"a.html","widths":[{"width":320,"error":null}]}"#;
        assert!(
            parse_results(body, &widths())
                .unwrap_err()
                .contains("not the widths checked")
        );
        assert!(
            parse_results("{", &widths())
                .unwrap_err()
                .contains("unreadable")
        );
        // A part's results hold its own widths, not every width.
        let part = Part { index: 2, count: 3 };
        let ok = page_json_at("a.html", &part.widths(), |w| width_json(w, w - 15, 0, 0, 0));
        assert_eq!(parse_results(&ok, &part.widths()).unwrap().1.len(), 14);
        assert!(parse_results(&ok, &widths()).is_err());
    }

    /// The canary served as `file`.
    fn canary(file: &str) -> &'static Canary {
        CANARIES
            .iter()
            .find(|c| c.file == file)
            .unwrap_or_else(|| panic!("no canary {file}"))
    }

    #[test]
    fn canaries_must_show_what_they_expect_and_nothing_else() {
        let overlap = canary("canary-overlap.html");
        assert_eq!(overlap.expect, &[Kind::Overlap]);
        let found = page_json("x", |w| width_json(w, w - 15, 0, 0, 1));
        let (_, measured) = parse_results(&found, &widths()).unwrap();
        assert!(canary_verdict(overlap, &measured).is_ok());
        // Missed at one width: the check is broken.
        let missed = page_json("x", |w| width_json(w, w - 15, 0, 0, usize::from(w != 760)));
        let (_, measured) = parse_results(&missed, &widths()).unwrap();
        let err = canary_verdict(overlap, &measured).unwrap_err();
        assert!(
            err.contains("at 760 px: `text over text, or a formula's letter over its superscript or past its end` was not found"),
            "{err}"
        );
        // Found with another problem: broken too.
        let extra = page_json("x", |w| width_json(w, w - 15, 0, 1, 1));
        let (_, measured) = parse_results(&extra, &widths()).unwrap();
        let err = canary_verdict(overlap, &measured).unwrap_err();
        assert!(
            err.contains("`text or a box cut off by the box around it` was found"),
            "{err}"
        );
        // The ordinary page passes only with nothing found.
        let ordinary = canary("canary-ordinary.html");
        let clean = page_json("x", |w| width_json(w, w - 15, 0, 0, 0));
        let (_, measured) = parse_results(&clean, &widths()).unwrap();
        assert!(canary_verdict(ordinary, &measured).is_ok());
        let wide = page_json("x", |w| width_json(w, w + 10, 0, 0, 0));
        let (_, measured) = parse_results(&wide, &widths()).unwrap();
        assert!(canary_verdict(ordinary, &measured).is_err());
    }

    /// The left edge has its canary, and the ordinary page a drawer put away that must pass.
    #[test]
    fn the_left_edge_has_canaries_both_ways() {
        let left = canary("canary-past-left.html");
        assert_eq!(left.expect, &[Kind::Wide]);
        assert!(left.inside.contains("left: -3000px"));
        let ordinary = canary_html(canary("canary-ordinary.html"));
        assert!(ordinary.contains("<nav class=\"sidebar\">"));
        assert!(ordinary.contains("transform: translateX(-100%)"));
    }

    #[test]
    fn every_canary_is_served_and_named_once() {
        let mut files: Vec<&str> = CANARIES.iter().map(|canary| canary.file).collect();
        files.sort_unstable();
        files.dedup();
        assert_eq!(files.len(), CANARIES.len());
        for canary in &CANARIES {
            let html = canary_html(canary);
            assert!(html.contains(canary.inside) && html.contains(canary.after));
            assert!(html.starts_with("<!doctype html>"));
        }
    }

    /// Sends one raw request to `address` and returns the status line and body.
    fn request(address: SocketAddr, raw: &str) -> (String, String) {
        let mut stream = TcpStream::connect(address).unwrap();
        stream.write_all(raw.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        (head.lines().next().unwrap().to_owned(), body.to_owned())
    }

    #[test]
    fn the_server_serves_the_site_and_refuses_to_leave_it() {
        let dir = tempfile::tempdir().unwrap();
        let site = dir.path().join("site");
        fs::create_dir_all(site.join("physics")).unwrap();
        fs::write(site.join("index.html"), "landing").unwrap();
        fs::write(site.join("physics/index.html"), "physics").unwrap();
        fs::write(dir.path().join("secret.txt"), "secret").unwrap();
        let (sender, receiver) = mpsc::channel();
        let server = Server::start(
            site,
            "{\"plan\":1}".to_owned(),
            vec!["index.html".to_owned()],
            sender,
        )
        .unwrap();
        let get = |path: &str| request(server.address, &format!("GET {path} HTTP/1.1\r\n\r\n"));
        assert_eq!(
            get("/"),
            ("HTTP/1.1 200 OK".to_owned(), "landing".to_owned())
        );
        assert_eq!(get("/physics/").1, "physics");
        assert_eq!(get("/physics").1, "physics");
        assert!(get("/../secret.txt").0.contains("400"));
        assert!(get("/%2e%2e/secret.txt").0.contains("400"));
        assert!(get("/missing.html").0.contains("404"));
        assert_eq!(get("/__check/pages.json").1, "{\"plan\":1}");
        assert!(get("/__check/pages.js").1.contains("/__check/result"));
        assert!(
            get("/__check/canary-overlap.html")
                .1
                .contains("Top speed 210 m/s")
        );
        let post = |path: &str, body: &str| {
            request(
                server.address,
                &format!(
                    "POST {path} HTTP/1.1\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                ),
            )
        };
        assert_eq!(post("/__check/next", "{}").1, "{\"page\":\"index.html\"}");
        assert_eq!(post("/__check/next", "{}").1, "{\"page\":null}");
        post("/__check/result", "{\"page\":\"index.html\"}");
        post("/__check/done", "{}");
        assert!(matches!(
            receiver.recv().unwrap(),
            News::Results(body) if body == "{\"page\":\"index.html\"}"
        ));
        assert!(matches!(receiver.recv().unwrap(), News::Done));
        let big = format!(
            "POST /__check/result HTTP/1.1\r\nContent-Length: {}\r\n\r\n",
            MOST_BODY_BYTES + 1
        );
        assert!(request(server.address, &big).0.contains("413"));
        assert!(post("/index.html", "x").0.contains("405"));
    }
}
