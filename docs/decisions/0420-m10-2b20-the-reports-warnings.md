# ADR-420: M10.2b20, the reports' warnings (2026-12-11)

- **Status:** accepted; meets [M10.2b20][m10-2b20] ([ADR-418][adr-418] decision 1); changes no sort, tolerance, reference, reading, bound, interval or report's data
- **Summary:** Six issues bear on numbers that only the validation reports print: the real flights' apogee errors and climb RMS, and the apogee predicted from the boost cut. Each report that prints one of those numbers now lists the issues in a *Known issues* section, naming the flights or cells each covers. The accuracy page, the fit page and three pages that quote a real flight's figure name the same issues beside it.

[m10-2b20]: ../decisions-and-roadmap.md#m10-2b20
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-418]: 0418-m10-2b12-in-three-and-the-accelerometers-warnings.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[vented]: ../research/vented-bay-log-sign-test.md
[i674]: https://github.com/nrdptel/fusionspace-eridanus/issues/674
[i676]: https://github.com/nrdptel/fusionspace-eridanus/issues/676
[i1070]: https://github.com/nrdptel/fusionspace-eridanus/issues/1070
[i1344]: https://github.com/nrdptel/fusionspace-eridanus/issues/1344
[i1403]: https://github.com/nrdptel/fusionspace-eridanus/issues/1403
[i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
[i1774]: https://github.com/nrdptel/fusionspace-eridanus/issues/1774
[i1973]: https://github.com/nrdptel/fusionspace-eridanus/issues/1973

**Context.** [ADR-418][adr-418] gave M10.2b20 six issues. Their numbers print in the validation
reports, which `cargo xtask` writes, and the accuracy page quotes the real flights' figures from
them. [#674][i674] and [#1403][i1403] are evidence rows G21 and G39: the altimeters of four
flights compared first and of three predicted first are taken as barometric without evidence.
[#676][i676] is row G24: no real flight is held out from every choice of model and every fit
with its prediction written before its log is read. [#1344][i1344] asks for a port's or vent's
error beside each climb RMS. [#1767][i1767] and [#1774][i1774] are logs whose bad readings near
ignition move the boost cut, so the apogee predicted from it. No report printed a warning before
this record, and the record counted none.

[ADR-414][adr-414] decision 1 gives each issue three outcomes: a warning naming it wherever HPR
Sim prints the number it bears on, with tests on both sides of its condition; a merged fix that
meets its own *done when*; or a measured or cited safe sign. The three evidence rows (G21, G24
and G39) can't close until a real sample arrives (ADR-278).

**Decision.**

1. **A report's warnings.** `hpr_validate::known_issues` holds the six warnings, each starting
   `issue #<n>:` and saying what the issue may do to the number. A report that prints a number
   one bears on writes a *Known issues* section from its committed data and the flights'
   declarations: one line an issue, linking it and naming the flights or cells it covers. A
   report with no such number writes none. No report's JSON changes, and no number moves.

2. **The conditions.** Each is read from what the report holds.

   | issue | on | reports |
   |---|---|---|
   | #674 | a flight compared first whose altimeter is `barometric, assumed`: its apogee error, climb RMS, height residuals, and every mean or cell that includes it | real-flights, from-boost, tip-off-flights, flight-residuals, census, scoreboard; collection-boost on the correction's public rows |
   | #1403 | the same, for a flight predicted first (today Astra, Andromeda and Erebus 11) | real-flights, tip-off-flights, census, scoreboard; collection-boost on the correction's public rows |
   | #676 | every real flight's apogee error or apogee residual, and every mean of them; HPR Sim's only, not OpenRocket's | real-flights, from-boost, tip-off-flights, collection-boost, fixture-flights, flight-residuals, census, scoreboard |
   | #1344 | the climb RMS or ascent residuals of a barometer's log, known or assumed, and not of a height's | real-flights, flight-residuals, census |
   | #1767, #1774 | every apogee predicted from the boost cut, and each mean, interval, fit and correction of them | from-boost, collection-boost, scoreboard |

   The census, the tip-off report and the scoreboard keep no altimeter. They read it from the
   flights' declarations (`real_flight::altimeter_of` by flight id, and `assumed_altimeters`). The
   scoreboard warns only while HPR Sim's cell is measured. #676 covers every flight today. The five predicted first had their predictions
   written before their logs were read, but the model has changed since. The collection's
   held-out half is held out from later choices only. No flight meets row G24's want. The ranges'
   coverage counts (apogee-ranges.md, the scoreboard's `uncertainty.range-50` and `range-90`) are
   outside #676. They count how often a stated spread holds the logged apogee, not an apogee
   error. The spreads were stated from published figures before any count, and 23 of the 60
   flights are held out (ADR-386).

   Neither boost issue's condition can be told from a log. Each says that its logs are cut where
   a clean one isn't, and the cut has no rule that tells them apart. So every prediction warns,
   the cautious reading, as [ADR-418][adr-418] read [#1070][i1070]. Tests pin each report on both
   sides: a flight that meets a condition and one that doesn't, an altimeter made known or a
   height, no prediction, an unmeasured cell, and a report with no flight.

3. **The pages.** The accuracy page explains the real flights, the census and the private
   collection, and the fit page the apogee from the boost. Those passages name the same issues
   beside the numbers they quote. So do the start page's passage on the apogee from the boost,
   the comparing page's Bella Lui residuals and the trusting page's misses. A test
   (`xtask/src/flattering_sort.rs`) pins each passage's links.

4. **The record follows.** [The record][record] marks the six `warned`, each naming
   `known_issues.rs`, its constant and the reports and pages. Its check holds each warning's
   text to that file. [The note][note] counts 63 of 147 warned by name and 84 not.

**Alternatives considered.**

- **Fix #1344 with its own *done when*:** a band of ±0.10·V²/(2g) beside each climb RMS, V the
  flight's top speed. Not now. The real-flights data keeps no top speed, so the band needs a run
  from the pinned files. Its 0.10 is the largest pressure coefficient that [the vented-bay
  note][vented] measures on a log reading high. On logs reading low, the flattering side here,
  it measures up to +0.064 and lists sources up to +0.15. So the band's width needs a physics
  review first. The band stays one of the issue's ways to close.
- **Fix the boost cut.** Three merged changes to its walk each left cases, and neither issue
  measures what a moved cut does to a predicted apogee. A fourth change is work of its own.
- **A warning on each row.** Rejected: the same words down a column. The section names the
  flights each covers.
- **The warnings in each report's JSON.** Rejected: the JSON is the measurement, written by a
  run from the pinned files. The section is written from it, and CI holds each page to its data.
- **#1344 on the fit's RMS in from-boost.** Not taken: that RMS is the fit's misfit to the log,
  not the simulation's climb scored against it.

**Consequences.** M10.2b20 is met. Eight report pages gain a section and no number. The pages
named in decision 3 name the issues where they quote these numbers. Pages that quote a headline
figure in passing (the README's, the start, tour and comparison pages' summaries, VALIDATION.md)
are left as they are; [#1973][i1973] lists them. M10.2b3 has M10.2b13 to M10.2b18 left.
