# ADR-393: M0.9g4: the digits check, and its pages in seventeen (2026-11-30)

- **Status:** accepted; builds [M0.9g4][m0-9g4]'s check; splits M0.9g4, M0.9g5 and M0.9g6 of [ADR-389][adr-389] decision 1 into thirteen increments (M0.9g4 to M0.9g6 and M0.9g8 to M0.9g17), each with its own *done when*, the three *done whens* whole across the increments that take their pages, and plans every remaining increment of M0.9g; M0.9g7 keeps its *done when* and goes last; adds chosen values to what ADR-389 decision 5 leaves alone (decision 3); changes what two other checks accept (decision 6), amending [ADR-219](0219-figures-at-their-size-and-us-units-on-the-guides.md) decision 3's rule on the US figure
- **Summary:** The digits check is built: it places every figure on a page by kind, fails one quoted past its kind's uncertainty and one whose kind it can't tell, and prints what it counted. It holds both READMEs and the first seven guides. Reading every other page with it showed the rest is far bigger than three increments, so the rest is planned here in thirteen, sized by what the check can't place today. A figure rounded to its kind's digits still traces to its report, and its US conversion may be rounded to the same place.

[m0-9g]: ../decisions-and-roadmap.md#m0-9g
[m0-9g4]: ../decisions-and-roadmap.md#m0-9g4
[adr-389]: 0389-m0-9g-in-seven-the-command-lines-words-then-the-digits.md
[digits]: ../research/figure-digits-by-kind.md
[cg]: ../research/cg-known-to.md
[writing]: ../writing.md#digits
[i966]: https://github.com/nrdptel/fusionspace-eridanus/issues/966
[i1694]: https://github.com/nrdptel/fusionspace-eridanus/issues/1694

**Context.** [ADR-389][adr-389] split [M0.9g][m0-9g] in seven and gave the digits
([#966][i966]) the last four: the check with the READMEs and the guides (M0.9g4), the pages that
quote the report (M0.9g5), the model pages (M0.9g6), and the format pages with the records page
(M0.9g7). It sized them from the [digits note][digits]'s count of long figures, 2,045 on 67
pages, because no tool could yet say what kind a figure was.

The check now exists, and `cargo xtask site --digits` reads every page of the contents with it.
While this record was written it printed, for the 73 pages it doesn't hold yet, about 38,000
figures outside code and math. By the rules as they stand, about 4,300 of them have no kind and
about 900 are past their kind's digits. Those two counts are the work: each figure needs a
rule, a reworded sentence or a rounding. Bringing in the nine files M0.9g4 holds took about
2,750 figures read, about 900 of them outside code and math, with the check itself to build. The aerodynamics
page alone holds about 7,600 figures outside code and math, some 2,000 of them not placed or
past their digits. Three more increments can't hold that.

**Decision.**

1. **Thirteen increments, in this order.** M0.9g is met when all seventeen of its increments
   are. Each *done when* below fails on the tree as it stands before its increment, since the
   check holds none of its pages. "Holds" means the check fails a figure on the page that is
   quoted past its kind or has no kind, by [ADR-389][adr-389] decision 5's rule, and the page is
   off the check's list of pages held later. The sizes are what the check printed for each
   increment's pages while this record was written: figures with no kind plus figures past
   their kind's digits.

   - **M0.9g4, the digits check, on the READMEs and the first guides.** *Done when:* the site
     check fails a figure, with a unit or without, that is quoted to more digits than its kind
     is known to, and a figure whose kind it can't tell, by ADR-389 decision 5's rule, in both
     READMEs and on the first seven pages of the site's contents (Start here, Getting started,
     Fly your .ork, Pick a motor, Check stability for a certification flight, Recording a
     trajectory, Exporting a flight); those nine files pass it; the check prints how many
     figures it read, how many it left alone and why, how many are of a kind with no sourced
     uncertainty, and how many figures each later increment's pages hold; the writing page
     gives the rule and its table.
   - **M0.9g5, code-to-code bounds, the validation plan and the evidence page** (about 120).
     *Done when:* the check fails a code-to-code bound (how far two codes agree, such as "within
     1e-9") quoted to more than one significant digit, on every page it holds; it holds the
     validation plan and the evidence page; every page it holds passes it.
   - **M0.9g8, the accuracy page** (about 600). *Done when:* the check holds the accuracy page;
     a results cell may be the report's figure rounded to its kind's place (0.1 point for an
     error, one digit outward for a code-to-code bound), and a figure rounded that way still
     traces to its report; the page passes. With M0.9g5, this is ADR-389's M0.9g5 whole.
   - **M0.9g9, the library and command-line guides** (about 200). *Done when:* the check holds
     `the-builder.md`, `python.md`, `custom-models.md`, `monte-carlo.md`, `sensitivity.md`,
     `optimization.md` and `cli.md`, and they pass it.
   - **M0.9g10, the weather and data guides** (about 230). *Done when:* the check holds
     `online-data.md`, `weather.md`, `soundings.md`, `nomads.md`, `elevation.md` and
     `motor-stock.md`, and they pass it.
   - **M0.9g11, the log, simulator and reference pages** (about 210). *Done when:* the check
     holds `reading-a-flight-log.md`, `your-own-logger.md`, `comparing-a-flight.md`,
     `fitting-a-flight.md`, `your-own-rocket.md`, `how-a-flight-is-simulated.md`,
     `the-simulator.md`, `simulator-tour.md`, `simulator-compared.md`,
     `trusting-a-simulation.md`, `stability-in-flight.md`, `when-fins-flutter.md`,
     `drag-through-mach-1.md`, `checking-a-claim.md`, `api.md`, `releasing.md`, `glossary.md`,
     `writing.md`, `voice-report.md` and `plan.md`, and they pass it; the check then holds every
     page the site's contents list outside `physics/` and `format/` but the records page. With
     M0.9g4, M0.9g9 and M0.9g10, this is ADR-389's M0.9g4 whole.
   - **M0.9g6, the air, Earth and rocket models** (about 450). *Done when:* the check holds,
     under `physics/`, `frames.md`, `geodesy.md`, `gravity.md`, `magnetic.md`, `atmosphere.md`,
     `wind.md`, `turbulence.md`, `design.md`, `shapes.md`, `mass.md`, `motor.md`,
     `moving-mass.md` and `released-mass.md`, and they pass it.
   - **M0.9g12, the flight models** (about 490). *Done when:* the check holds, under `physics/`,
     `flight.md`, `integration.md`, `recovery.md`, `staging.md`, `metrics.md`, `flutter.md`,
     `interpolation.md` and `quadrature.md`, and they pass it.
   - **M0.9g13, the log models** (about 260). *Done when:* the check holds, under `physics/`,
     `log-readings.md`, `synthetic-flights.md`, `smoother.md` and `flight-fit.md`, and they pass
     it.
   - **M0.9g14, aerodynamics, bodies.** *Done when:* the check can hold a page from its top
     down to a named section; it holds `physics/aero.md` through its section *Bodies of
     revolution*, and that part passes it.
   - **M0.9g15, aerodynamics, fins and drag.** *Done when:* the check holds `physics/aero.md`
     through its sections *Fins, pods and overrides* and *Drag*, and that part passes it.
   - **M0.9g16, aerodynamics, the rest.** *Done when:* the check holds all of `physics/aero.md`
     and so every page under `physics/`, and they pass it. With M0.9g6 and M0.9g12 to M0.9g15,
     this is ADR-389's M0.9g6 whole. The page's three increments share about 2,000.
   - **M0.9g17, the `.ork` and log formats** (about 520). *Done when:* the check holds
     `format/ork.md` and `format/flight-logs.md`, and they pass it.
   - **M0.9g7, the format pages and the records page** (about 200 on the eight other format
     pages and the records page). Its *done when* is ADR-389's, unchanged: #966 is closed; the
     check holds every page the site's contents list and both READMEs, with no page left out
     and no figure's kind untold, and they pass it; the audit's rows that name #966 name the
     check.

2. **Why this order.** M0.9g5 goes next, as ADR-389 had it. Its one-digit rule changes how a
   code-to-code bound is written on every page the check holds, so it is cheapest while the
   check holds few pages, and each later page is then brought in once. The accuracy page
   follows, since M0.9g5's *done when* named it. The guides come before the model pages, as in
   ADR-389: they are what M0.9g4 was to hold, and what a flier reads first. M0.9g7 goes last
   because its *done when* closes #966 with no page left out. The check's list of pages held
   later names each page's increment, and a test fails a line whose increment has no open entry
   on the roadmap.

3. **How the check places a figure.** By words, in this order: the figure's own sentence, then
   in a table the column's head, the row's label and the rest of the row, then the passage. The
   nearest word that names a quantity decides, and a word after the figure counts as half as
   far again as one before it. A limit's word counts only in the figure's own sentence and its
   table's head and row, and "Mach" only before the figure.
   - **Logged or simulated.** A height, a speed, a time, a distance, a mass or a center of
     gravity with no word for either is read as simulated. For a height and a mass that is the
     stricter kind, so a logged apogee has to say that it was logged.
   - **A difference** goes by what it is taken against: a flight's log (an apogee error, a
     mean's or one flight's), another code or run (a code-to-code agreement), or a published
     figure.
   - **A bracket's conversion** goes where its figure went and is held in its own unit.
   - **One by one.** ADR-389 allowed a line of the list of figures left alone to name them "by a
     pattern a reader can check". The list takes no pattern: a line names one figure as
     written, on one page, with its reason, and the check fails a line that places two
     figures or none. The classes a pattern would have covered (versions, dates, counts,
     records' numbers) are rules in the code, each counted on every run. So is one class
     ADR-389 didn't name: a value someone chose (a setting, an input, a limit, a target). The
     list holds one figure today, a worked angle.

4. **The table's numbers.** Each kind's uncertainty is the [digits note][digits]'s, and the
   balanced center of gravity's and the margin's are the [CG note][cg]'s. Where a note gives a
   range for one quantity, the table takes the smallest value, so the check fails no figure
   that keeps to the GUM's usual ceiling on any value of the range. The simulated apogee takes
   the 60 flights' spread, as the note's own worked case does, not the 7 public flights'
   smaller one: those are two samples, not a range, and the larger sample is the estimate. It
   is 13.3% by the committed report's mean of +8.01% and RMS of 15.42%, and the note, which
   had the report of its day's 13.4%, is brought up to it. A code-to-code agreement is counted and not yet held: its rule
   is M0.9g5's. Nine kinds have no sourced uncertainty; the check prints each one the pages
   have a figure of, with its count, and [#1694][i1694] asks for their sources.

5. **What the check can't see.** It reads words, not meaning.
   - A sentence that names two quantities places its figure by the nearer word, which can be
     the wrong one. Between two kinds with no sourced uncertainty that changes a count and
     nothing else; into a held kind it can fail a figure wrongly, or pass one.
   - A figure its sentence's words make a setting, a limit or a target is left alone, so a
     result written as if it were chosen is not held.
   - It doesn't read a number spelled in words, a figure in a picture, in a block of raw HTML
     or in a link's title, or the API reference. The nine files hold no result in any of those.
   - A hyphen between two figures reads as part of a name (`64-bit`, a date), so a range has
     to use "to" or an en dash to be read as two figures.
   - A whole number with no unit is a count. A whole result with no unit beside it (a Mach
     number of 2 named a sentence earlier) is not held.

   Reviews hold these. The test that adds one digit to every held figure on the committed
   pages, and fails if the check then passes, shows which figures the check does hold.

6. **Two other checks accept a rounded figure, within stated bounds.**
   - **The trace.** A figure on a page is traced to a committed report. It may now be the
     report's figure rounded once, half away from zero, to fewer decimals, with at least one
     decimal kept, or three significant digits where none is: `8.8%` for the report's `8.83%`,
     `0.73` for `0.728`. `2.8` is not `2.865`, and `9%` is not `8.83%`. The digits note
     foresaw this (its §6, on `rounds_to`): without it a figure rounded to its kind's digits
     fails its trace. The cost is that a short figure matches more of a report's figures than
     its exact digits did.
   - **The US conversion.** The units check held a bracket's conversion to the SI figure as
     written, so a simulated `770 m` needed `(2,526 ft)`, which is past its kind's digits. A
     whole US figure that ends in zeros may now be the conversion rounded to its last digit
     that isn't zero, if it is no rougher than the SI figure by two measures: it keeps at
     least as many significant digits, and the place it is rounded to is no larger than the
     SI figure's own, converted. `1,400 m (4,600 ft)` now passes, where it failed before.
     `1,400 m (5,000 ft)` (fewer digits than the meters), `1,400 m (4,700 ft)` (not the
     conversion rounded) and `500 m (2,000 ft)` (thousands of feet, where hundreds of meters
     are 328 ft) still fail. The cost: a figure that ends in zeros may take a conversion
     rounded to its own place, so `30 m/s (70 mph)` now passes, where the conversion is 67.1 mph.
   - **The bracket converts the SI figure as written**, as the writing page's rule on US units
     has it, and not the report's unrounded figure. The digits note asks for one rounding from
     the full figure (ISO 80000-1 B.4). The page rounds twice here on purpose, so that a
     reader, and the units check, can set one figure against the other. With both figures at
     their kind's digits, each rounding moves the US figure by at most a twentieth of the
     kind's uncertainty, so the two together by at most a tenth.

7. **The census prints its mean to a tenth.** The table `cargo xtask census` writes into the
   README and the accuracy page gave the public flights' mean absolute apogee error as 8.83%.
   A mean's kind allows one decimal, so the census now writes 8.8%, and the badge with it. The
   report it reads is unchanged.

**Consequences.** The READMEs and the first guides quote a simulated apogee to tens of meters
or to the meter, as its height allows (`780 m (2,560 ft)`, `713 m (2,340 ft)`), a mean apogee
error to a tenth of a point, and a held drag coefficient to three decimals under 0.625 and two
from there (`0.557`, `0.73`). No number the simulator computes changes. `cargo xtask site` prints the
check's counts on every run, and `cargo xtask site --digits` lists every figure it read outside
code and math with where it put each. A page added to the contents is held from the day it is
written, unless a line of the check's list names it. Release 0.2 still follows M0.9g, which is
now thirteen increments from done, not three. The roadmap's queue keeps one line for it.
