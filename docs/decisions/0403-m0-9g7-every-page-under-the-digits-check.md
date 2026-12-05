# ADR-403: M0.9g7: every page under the digits check, and the command line's digits left to an issue (2026-12-05)

- **Status:** accepted; builds [M0.9g7][m0-9g7], the last increment [ADR-389][adr-389] decision 1 and [ADR-393][adr-393] decision 1 planned, and with it [M0.9g][m0-9g]; moves one row of the design audit from "not met" to "met"
- **Summary:** The digits check now holds every page of the site's contents and both READMEs, the eight other format pages and the records page included, and they pass it; the list of pages held later is empty and a test keeps it so. The records page rounds the figures its rows copy from the decision records, which keep them as written. The design audit's rows that named #966 name the check; the documentation sites row is met, and the five others now name #1755, since nothing yet holds what `hpr` prints or the plot draws to its kind's digits.

[m0-9g]: ../decisions-and-roadmap.md#m0-9g
[m0-9g7]: ../decisions-and-roadmap.md#m0-9g7
[adr-389]: 0389-m0-9g-in-seven-the-command-lines-words-then-the-digits.md
[adr-393]: 0393-m0-9g4-the-digits-check-and-the-pages-in-seventeen.md
[adr-396]: 0396-m0-9g5-a-code-to-code-bound-to-one-digit.md
[adr-402]: 0402-m0-9g17-a-bounds-conversion-where-one-digit-wont-convert.md
[audit]: ../research/design-conformance.md
[writing]: ../writing.md#digits
[i966]: https://github.com/nrdptel/fusionspace-eridanus/issues/966
[i1755]: https://github.com/nrdptel/fusionspace-eridanus/issues/1755

**Context.** M0.9g7's *done when* (ADR-389 decision 1, kept by ADR-393): [#966][i966] is
closed; the check holds every page the site's contents list and both READMEs, with no page left
out and no figure's kind untold, and they pass it; the audit's rows that name #966 name the
check.

On main at `fd040589` the check held all but nine pages: `format/hpr.md`, `orc.md`, `eng.md`,
`rse.md`, `era5.md`, `pf2.md`, `ghost-files.md`, `damaged-files.md` and
`decisions-and-roadmap.md`. `cargo xtask site --digits` printed, for them, 5,279 figures outside
code and math, 104 with no kind and 102 past their kind's digits. Taken off the list (main at
`fd040589` with `HELD_LATER` emptied, the same command), they failed it 206 times: 68 on six format pages (`eng.md` and `damaged-files.md` passed as written) and 138
on the records page, 128 of those in its table of decision records.

**Decision.**

1. **Every page is held.** `HELD_LATER` is empty, as `HELD_FROM` has been since M0.9g16. A test
   (`the_check_holds_every_page_of_the_contents`) fails a page of the contents the check doesn't
   hold whole, and either list holding a line. The lists stay for a page brought in later the
   same way: a line added to either fails that test until the increment that adds it changes
   the test, whose loops then check that each line names an open increment.
2. **The records page rounds what it copies.** Each row of its table of decision records says
   in a line what a record decides, from the record's summary. A summary written before the
   check held the page quotes figures as its record's measurement gave them: mean apogee errors
   to two decimals, code-to-code bounds to two to four digits. The row now quotes them to
   their kind's digits, a bound rounded outward to one digit ([ADR-396][adr-396]) with its US
   conversion as [ADR-402][adr-402] has it. The record itself keeps the figure as written, as
   records are never rewritten, so each rounded figure traces to its record by rounding once.
   `cargo xtask records` writes a new record's row from its summary and leaves an existing row
   alone, so a later summary meets the check when its row is written. Six rows gave a gate as a
   number of times the largest difference measured ("3.1 times the largest difference"). Beside
   a bound rounded outward, the gate divided by the printed bound no longer gives that ratio, so
   those rows leave it to their records. Three rows quoted a mean error on a half (`9.35%` in two,
   `11.65%` in the third) with no committed figure to round it by; they leave it to their
   records too. Not every agreement is a bound between codes: two GPS receivers' RMS difference on one
   flight is a measurement, so its row says the receivers "differ by" `0.51 m/s` rather than
   rounding it outward as a bound.
3. **How the other figures were placed.** Of the 206, most were rounded or reworded. A
   version or release reads "version 0.2" or "release 0.2", an exact definition says "by
   definition", and a logged height says it was logged. Forty were listed one by one in
   `digits-listed.toml`, 13 for the records page and 27 for the format pages, each with its
   reason: exact constants and conversions, a reader's thresholds as chosen values, values
   quoted from the files OpenRocket ships, names (`XML 1.0`, ERA5's `10 m` wind), and a runaway
   track's value a record keeps to show the runaway. One median, how closely the `.rse` files'
   mass column follows their impulse (`1.3e-6`), now reads "under 2e-6", a bound rounded outward, since a median written `2e-6` would be
   false.
4. **The rows of the audit.** Six rows named #966: `README.md`'s *Status*, `principles.md`'s
   *3. Say how far to trust it*, `writing.md`'s *Mechanics*, `review.md`'s *Before release*,
   `data.md`'s *Numbers* and `web.md`'s *Documentation sites*. Each now names the check's tests.
   *Documentation sites* governs the site alone, and #966 was its only gap, so it is met. The
   five others govern the command line or the plot too. `hpr sim` prints a simulated apogee as
   `1065.1 m`, where the kind is known to 13.3% of the height, about 140 m: nothing holds what
   `hpr` prints or draws to a kind's digits. [#1755][i1755] asks for that check, under M0.9, and
   those five rows name it in #966's place. The audit's count moves from 36 met and 22 not to 37
   and 21.
5. **M0.9g is done.** Its *done when* is met across its seventeen increments: #973 closed with
   M0.9g3 ([ADR-392](0392-m0-9g3-the-heads-of-the-tables-hpr-prints-and-draws.md)), and #966 closes with
   this one.

**Consequences.** A new page of the site is held from the day it is written, and a figure on it
past its kind's digits, or one the check can't place, fails the build. The records page's rows
are rounded copies of their summaries, so a reader who wants a record's exact figure follows the
row's link. The command line's and the plot's digits stay open in #1755: an over-precise figure
there still fails no check. Release 0.2 (M10.2) is next in the queue.
