# ADR-453: M0.13a, the notice strip as built (2026-12-21)

- **Status:** accepted; carries out [ADR-275][adr-275] §1 to §6 for [M0.13a][m0-13a]; settles what that record left open
- **Summary:** The notice strip sits under the menu bar and scrolls away with it. A script written into each page but the print page, right after the menu bar, draws it before the first paint. Its table lives in `theme/awareness.toml`, which `cargo xtask awareness` checks and copies into the script. A tie between windows of one width goes to the one that ends first, so a day's own notice beats one for a day still to come. A year after its oldest row was read the script shows nothing. Five rows whose dates rest on a secondary page ship marked so. fusionspace.co runs an exact copy of the script.

[adr-275]: 0275-the-2026-10-14-awareness-and-care.md
[adr-282]: 0282-the-project-tests-each-ui-milestone-itself.md
[m0-13a]: ../decisions-and-roadmap.md#m0-13a

**Context.** [ADR-275][adr-275] set the rules: one banner and one footer line, picked by date in
the reader's browser from a dated, sourced table, with a solemn day alone and nothing shown with
scripts off. It left open where the strip sits on a page with a sticky menu bar, how the browser
gets the table, how the two windows of one width are ordered, what a stale table does, and how
fusionspace.co, a separate repository with no build step, gets the same table.

**Decision.**

1. **Under the menu bar, written before the first paint.** The strip sits right under the menu bar,
   whose top border is the brand's gradient strip, and scrolls away with the page. It reaches
   across the page, and its text starts where the column's does. mdBook loads its extra scripts at
   the page's end; `cargo xtask site` takes the notice script's tag away and writes the script
   itself into the page right after the menu bar. The strip is then in place before the page first
   paints, so nothing under it moves. A tag there instead would hold the page up while it fetched
   the file: on the page check's slow phone, the two largest pages' largest paint then went past
   the 2.5 s budget. The print page, a cover for printing the whole guide, carries no
   notice. The frame check fails any other page without the script once, before the page's
   content, or one that also loads the file, and a print page that has it.
2. **One table, checked, copied into the script.** The rows live in `theme/awareness.toml`, one an
   observance: its window, region, group, whether it is solemn, its banner (at most 90
   characters) and footer line (at most 120), its link, the page it was read on and the
   day. `cargo xtask awareness` checks the table (ADR-275 §5) and writes the rows into
   `theme/awareness.js` with each window already parsed, so the browser parses no dates of its
   own. A test fails a script whose rows aren't the table's, and a row whose link names a page of
   the site that doesn't exist.
3. **The order, in full.** A solemn row first, then the narrowest window, then the window that
   ends first, then an international row before a regional one, then the group nearest the
   project (safety, space, access, health, environment, heritage), then the table's order. ADR-275
   ranked only the first three groups; the order of the other three is this record's. The rule
   "ends first" keeps a day's own notice from losing to one two days ahead: without it, on World
   Mental Health Day (October 10) Ada Lovelace Day, two days later and in a nearer group, took the
   banner.
4. **A stale table shows nothing.** The script carries the day a year after its oldest row was
   read. From the day after it shows neither strip nor line, and the table's test fails on every
   change, until the rows are read again. A stale table saying nothing is better than one stating
   dates nobody has checked for a year.
5. **Rows read only on a secondary page ship marked.** Five rows keep the calendar note's `S` mark:
   the two transgender days, the UK's Black History Month (its site is a publisher's), Fire Prevention Week and Wildfire Community Preparedness Day (nfpa.org
   was down for maintenance, so those two rest on archive copies, as the calendar note records).
   ADR-275 §8 asked that the transgender days' pages be read
   before they ship: the Day of Visibility's was, and gives no date; the Day of Remembrance's own
   site is hijacked, so GLAAD's page stands for it.
6. **fusionspace.co runs an exact copy.** Its repository has no build step, so `site/notice.js` is
   `theme/awareness.js` copied over unchanged; its tag points its links to the help page at
   `hpr.fusionspace.co`. Its own check draws the strip on a day in each month at every width in
   every theme, and a test there fails once the copy's stale-after day has passed.
7. **The page check draws each month.** On the landing page, at every width, the page check draws
   the strip on a day in each of the twelve months up to the stale-after day, the one whose banner
   is longest, in the light, dark and field themes. It fails a strip that isn't a labeled region,
   has text cut, runs past the window, or lies over the header or the text. It also fails a page
   whose script doesn't run, hasn't drawn today's notice once the page has loaded, picks no banner
   in a month, or picks another row than the one worked out by hand on four days of 2027. Its
   canaries prove it fails a strip cut, unlabeled or over the header or the text, a script that
   doesn't run, one that draws nothing at load and one that picks nothing; a strip drawn as the
   system's passes.

**Consequences.** The table needs a reading once a year: the test and the blank strip make a missed
one visible. A change to the table is a change to `theme/awareness.toml`, then `cargo xtask
awareness`, then a copy to fusionspace.co. The acceptance pass ([ADR-282][adr-282]) is in
M0.13a's pull request.
