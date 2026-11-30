# ADR-392: M0.9g3: the heads of the tables `hpr` prints and draws (2026-11-30)

- **Status:** accepted; builds [M0.9g3][m0-9g3] by [ADR-389][adr-389] decision 1; the design audit's *Tables* row names the tests and stays "not met" for the plots' type ([#1443][i1443])
- **Summary:** A column of numbers in a table `hpr` prints or a plot draws is now held to the site's rule for its head, a label and a unit in the head or beside each value, by the function the site's tables go through. A terminal table's head is found by the bold Heading role, a plot's by the 2 px rule under it. `hpr mc`'s table of spreads is turned, so each column holds one quantity. The motor tables gain a line of units under their names, and `hpr fit`'s table a line that says its columns are factors.

[m0-9g3]: ../decisions-and-roadmap.md#m0-9g3
[adr-295]: 0295-the-rest-of-the-words-in-four.md
[adr-389]: 0389-m0-9g-in-seven-the-command-lines-words-then-the-digits.md
[writing]: ../writing.md
[audit]: ../research/design-conformance.md
[cli]: ../cli.md
[i973]: https://github.com/nrdptel/fusionspace-eridanus/issues/973
[i1443]: https://github.com/nrdptel/fusionspace-eridanus/issues/1443
[i1690]: https://github.com/nrdptel/fusionspace-eridanus/issues/1690
[i1693]: https://github.com/nrdptel/fusionspace-eridanus/issues/1693

**Context.** [ADR-389][adr-389] left [#973][i973] one check short: the heads of the tables `hpr`
prints. The site's rule ([ADR-295][adr-295]) reads Markdown, which marks a table's head and its
columns' alignment. A terminal's text marks neither, and a plot's table is text set at
coordinates. A survey made on November 30, 2026 found seven kinds of table in what the 47
examples print, and two in the four plots `cargo xtask cli` draws:

- **Printed:** `hpr sim`'s events, `hpr mc`'s spreads and its landing ellipses, `hpr motors
  list`, `hpr motors search`, `hpr weather`'s levels and `hpr fit`'s parameters.
- **Drawn:** the events under `hpr sim --plot`'s figure and the readings under `hpr compare
  --plot`'s.

The tables as they stood broke the rule in three ways. A test now holds each head named in the
first two to a failure, and a table with a plain head, the third:

- **No unit over a column of numbers:** `nominal`, `mean`, `std dev` and `median` over `hpr
  mc`'s spreads, `avg N`, `burn s`, `each $` and `pack` over the motor tables, and `NO.` over
  the plot's events.
- **No label:** `5%` and `95%` over `hpr mc`'s spreads.
- **Rows under no head a terminal marks:** `hpr fit`'s table, whose head was plain text, and
  the rows `hpr mc` added when a flight gave no value.

**Decision.**

1. **One rule, one function.** The rule is the site's, and only its list of unit words grows,
   by one (decision 10): a column of numbers has a head with a label and then a unit ([the
   writing page][writing] gives it in full). The site's
   check and the new one call the same function for it, so the two can't drift apart. A
   terminal's and a plot's table differ from a page's only in how a head, a row and a cell are
   found, which decisions 2 to 5 set.

2. **A terminal table's head is the line in the Heading role.** The product system asks for "a
   header row in bold", and `hpr` writes one through a single function. So `cargo xtask cli`
   now runs each example with `--color always` and takes each line that is bold from end to
   end as a head, but the first such line, which is the result's first line. The page gets the
   same text with the styles taken out. Running the examples this way changed no committed
   output. A label such as `note:` is bold too, but its line isn't bold to its end.

3. **A head of two lines is a name over its unit.** Head lines one under the next are one head.
   The second is read as where a unit goes, as if it followed the name after a comma: `height`
   over `m MSL (ft)` reads `height, m MSL (ft)`. `hpr weather` already wrote its head this way.

4. **Rows and cells, by where they stand.** The rows are the lines under the head, up to a blank
   line or a line with no gap of two or more spaces, which is prose.
   - **A cell** is a run of text two or more spaces apart. It belongs to the column whose head
     it stands under.
   - **A cell under no head** belongs to the next column on its right. A number is set against
     the right of its column and can start left of its head: under `height`, `hpr sim` prints
     `0.4 m` and then `(1 ft)`.
   - **The rows' labels.** Left of the first head, a column whose cells hold a word in any row
     is the rows' labels and no part of the first column. `hpr mc`'s spreads and `hpr fit`'s
     parameters have one.
   - **A row on two lines.** A row with nothing in the first column continues the row above:
     `0.0 m/s` over `(0 ft/s)`. A second line of one cell has no gap in it. It is still read as
     a row when it starts two or more spaces right of where the rows start, since prose under a
     table starts where its rows do.

5. **A column of numbers is one whose every cell that holds something is a number.** A page says
   which columns are numbers by right-aligning them, and its check fails a column of numbers that
   isn't. A terminal has no such mark, so the reader takes the columns the page's check would force
   to the right: every cell that holds something is a number, as the site reads one. A column with
   a word in any cell is text, and its head isn't read, as on a page. So `hpr sim`'s `speed` column
   is read on a flight with no parachute and not on one whose deployment row adds its airspeed in
   words.

6. **A row under no head fails.** A table whose head isn't in the Heading role can't be found
   by decision 2. So a line of three or more cells that is neither a head nor a row under one
   fails, and names the fix. `hpr`'s readouts are a label and a value, two cells, and don't
   count. This is what found `hpr fit`'s table.

7. **A plot's table is found by its rule.** The product system draws a table with "a 2 px ink
   rule under the head, 1 px rules between rows". The reader takes each group with a level 2 px
   line: the text just above it is the head, and the text between one rule and the next is a
   row. A cell belongs to the head set at its x.

8. **What changed in `hpr`.**
   - **`hpr mc`'s spreads are turned.** The old table had a row for each figure in each unit and a
     column for each statistic, so a column held meters, feet and meters per second squared under
     one head. The site's rule calls that a table on its side and says to turn it. Now a column is
     a figure, headed by its name over its units, and a row is a statistic. Each cell gives the SI
     value and, in brackets, the US one or the gravities, as `hpr weather`'s cells give two units.
     The numbers of one quantity stand over each other. When a flight gives no value, two rows `5%,
     at worst` and `95%, at worst` join the table, where a second block of rows stood under a
     sentence.
   - **The motor tables** gain a line of units under their names: `diameter`, `length`,
     `impulse`, `average`, `burn` and `delays` over `mm (in)`, `N·s`, `N` and `s`. `hpr motors
     search` heads its price `each` over `USD` and its pack `pack` over `motors`.
   - **`hpr fit`'s table** gains `factor` under each column's name, and its head is in the
     Heading role. Its rows are as they were.
   - **The plot's events** are headed `NUMBER`, not `NO.`, and that column is 20 px wider.

9. **A cell that states its own unit.** A head's unit is for the cells that state none. `hpr
   fit`'s scales are factors, as the head says, and its winds give `m/s` beside each value. `hpr
   motors search` prices in US dollars, and a price in another currency names it. The site's
   rule already reads either place.

10. **One unit word added.** `USD` joins the unit words the site's check knows. It is the unit
    of a price, and nothing on the site used one as a column's unit before.

**What the check can't see.**

- **A table on a path no example runs.** `hpr`'s code writes a table's head in seven places
  today, and an example prints each. A new table is read only once an example prints it. A test
  pins the list of heads read, so it fails when a table appears in the examples or goes.
- **A table of two columns with no head in the Heading role.** Decision 6 needs three cells to
  tell a row from a readout.
- **A plot's table drawn without the 2 px rule.** Nothing finds it. The pinned list holds the
  two the check draws, so one of them losing its rule fails.
- **A plot no command here draws.** `hpr compare --plot` given the launch day's weather adds a
  `LAUNCH DAY` column to its readings. The check draws that plot without it ([#1693][i1693]).
- **A column a word turns to text.** A cell that reads `unbounded` makes its column text in
  that table, by decision 5, and its head isn't read there. No example prints one today, and
  the spreads' heads are read in all four that print them. `hpr compare --plot`'s readings
  have no column of numbers alone: each column has a word in some cell, a reading's name, an
  interval in words, where the reading came from, or `withheld`. The check finds that table
  and holds none of its heads to the rule.
- **Cells the reading can misplace** ([#1693][i1693]). None of these happens in a table
  `hpr` prints today:
  - A line of prose right under a table's rows, with a gap of two spaces in it, is read as a
    row. Its words can turn a column of numbers to text.
  - A row of one cell ends a table of two columns, and the rows after it aren't read.
  - A number set right of a head that is set to the left, before the next head, goes to the
    next column.
  - A result whose first line isn't bold from end to end gives its first table's head up as
    that line.
- **Meaning.** As on the site, the check reads words: a unit word it can't tell from another
  can pass. `diameter, mm (in)` and a column in furlongs under it would pass.
- **The library's examples.** A program under a crate's `examples/` prints tables of its own,
  quoted on the pages. They aren't `hpr`'s, and no check reads a quoted block.
  `crates/hpr/examples/monte_carlo.rs` prints its statistics as columns, which is on its side
  by this rule ([#1690][i1690]).

**Consequences.** A script that read `hpr mc`'s table by its rows' names, or a motor table by
its head, needs the new layout. `--json` is unchanged for every command, and is the form to
parse; in its schema one description now says row where it said column. The audit's
*Tables* row names the five tests new with this record. It stays "not met" because the plots' heads
are still Cascadia Mono capitals where the system now asks for Archivo ([#1443][i1443]).
