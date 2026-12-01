# ADR-397: M0.9g8: the accuracy page under the digits check (2026-12-01)

- **Status:** accepted; builds [M0.9g8][m0-9g8], the increment [ADR-393][adr-393] decision 1 planned; amends ADR-393 decision 3 on how the check places a figure in a table, and on a bracket's conversion; extends the trace's rounding that ADR-393 and [ADR-396][adr-396] gave
- **Summary:** The digits check now holds the accuracy page, its largest. A cell of a table also reads the passage before the table, which often says what every cell is. A US conversion may keep the place of the figure it converts, as the units check already asks. The report trace accepts a whole figure rounded to its tens, a bound in powers of ten rounded outward, and a results cell rounded to its kind's place. The page then had 661 figures to place or round; every one is now placed, rounded or listed.

[m0-9g8]: ../decisions-and-roadmap.md#m0-9g8
[adr-393]: 0393-m0-9g4-the-digits-check-and-the-pages-in-seventeen.md
[adr-396]: 0396-m0-9g5-a-code-to-code-bound-to-one-digit.md
[writing]: ../writing.md#digits

**Context.** M0.9g8's *done when* (ADR-393 decision 1): the check holds the accuracy page; a
results cell may be the report's figure rounded to its kind's place (0.1 point for an error,
one digit outward for a code-to-code bound), and a figure rounded that way still traces to its
report; the page passes.

Taken off the list of pages held later, with no other change, the page failed the check on 661
figures: 468 the check couldn't place and 193 past their kind's digits. ADR-393 sized it at
about 600. Many of the figures it couldn't place were cells of tables whose column heads name
a quantity (`apogee, %`) but not what it is compared with. The paragraph before such a table
often says that: "Every result of the report, as HPR Sim's difference from RocketPy".

**Decision.**

1. **A table's cell reads the passage before the table, last.** After its own text, its
   column's head, its row's label and the rest of its row, a cell reads the passage just before
   its table, from that passage's end. A table right after another shares it. Since it is read
   last, it places only a cell that nothing nearer places. A paragraph between two tables opens
   the second in its place. On the 11 files held before, it moved no figure.
2. **A conversion may keep the place of the figure it converts.** The units check holds a
   bracket's US figure to the place of the SI figure before it (ADR-393 decision 6). The digits
   check held the US figure to its kind in its own unit. At a power of ten the two disagree: a
   simulated `3,890 m` is written to its tens, the units check then refuses `12,800 ft`, and the
   digits check refused `12,760 ft`. Now a conversion of a kind held to its uncertainty may keep
   the largest power of ten within the SI figure's place, converted: tens of meters are 33 ft,
   so tens of feet. A bound's conversion still keeps one digit, rounded outward.
3. **The trace accepts the roundings the kinds ask for.** A whole figure may be the report's
   rounded to its tens or more, with at least three digits written ahead of the places dropped:
   `3,540` for `3,536.6`, never `3,500` or `4,000` for it, nor `90` for `89.8`. A bound in powers of ten may be the report's rounded outward to one digit,
   `up to 8e-4` for `7.18e-4`. A cell of a results table may round the report's figure to
   its kind's place, and the report's sign tells the kind: a signed percentage is a difference,
   rounded to one decimal, an apogee error's place; a figure the report gives with no sign is a
   bound, rounded outward to one digit. A signed figure never becomes a bound by dropping its
   sign, and a bound is never rounded toward agreement. Before, a cell kept three significant digits, so `+8.8%` failed for
   `+8.83%`.
4. **Words the page brought.** MAPLEAF is a code a figure is compared with. A `bound` after a
   figure, and `flights within` or `flights where` before one, make it a setting: the gate of a
   comparison, or the line a count of flights is taken at. An RMS in any unit is a difference. A
   swap's `part` is a difference taken against the other code. A `peak` places a time. `Table`
   before a number makes it a name. On the 11 files held before, these moved two figures, both
   a table's number, from a count to a name.
5. **Where a bound outward would break the sentence, the page states the difference.** Rounded
   outward, a bound can pass the figure it is set against. Case 1's `at most 0.1364 mm` would
   read `0.2 mm` beside a codes' spread of `0.1424 mm` that it is inside. Its inches would also
   disagree with the units check's conversion. There the page now says what the figure is, the
   largest difference left, and keeps its digits, as ADR-396 did with "by as much as". A bound
   nothing is compared against is rounded outward: `within 3e-9`, `within 0.02 m (0.07 ft)`.
   The check-cases test still pins the rigid-body rows' rates to the report's digits, so those
   are written as largest differences, not bounds.

**Consequences.**

- `cargo xtask site --digits` passes on 12 files. It holds 680 figures to their kinds there,
  256 before, and 200 bounds to one digit, 78 before. The page's 29 figures that no word places
  as they mean are listed one by one, each with its reason: inputs, a theory's constant, a
  gate, two codes' apogees set side by side, spreads.
- The page reads rounder. A mean error is given to 0.1 point (`8.8%`, `+8.0%`), a simulated
  apogee of a few kilometers to its tens (`3,540`), a mass from a file to the gram. Three
  places keep a mean error's two decimals. The two tables of drag swaps compare their rows to
  0.01 point (`11.27%` against `11.26%`), so they and the sentences on them keep the report's
  digits as differences between runs, placed so by the passage before each table. Two of the
  private collection's means, `+8.15%` and `8.95%`, end in a 5 in the report, which prints two
  decimals and keeps no third, so a rounding to 0.1 point would round twice; they keep the
  report's digits. A comparison the rounding would
  hide keeps its digits by being named as one: the two codes' `3,723.8 m` and `3,723.6`.
- The writing page's *Digits* section gives the passage before a table, the conversion's place
  and the trace's roundings.
- **Unsure:** the passage before a table is read from its end, so a paragraph that names the
  comparison only early may not place the cells, and one that names a different comparison last
  can misplace them. A review holds it, as for every word the check reads.
- **Unsure:** the check doesn't yet tell a mean over flights from one flight's error in every
  sentence. On this page it places some means as one flight's error, as a difference from a
  published figure, or as a difference between runs. Each mean was rounded to 0.1 point by
  reading the page, not because the check asked; a review found the ones it had missed.
- **Unsure:** `part` as a difference against another code is this page's word for a swap. Read
  on a later page, a part of a gap to a log would be placed as a difference between codes,
  which isn't held. Each later increment reads its own pages' placements.
