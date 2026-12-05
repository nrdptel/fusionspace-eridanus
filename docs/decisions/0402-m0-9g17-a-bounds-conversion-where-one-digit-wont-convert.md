# ADR-402: M0.9g17: a bound's conversion where one digit won't convert, and a g read as gravity (2026-12-05)

- **Status:** accepted; builds [M0.9g17][m0-9g17], the increment [ADR-393][adr-393] decision 1 planned; amends [ADR-397][adr-397] decision 2 on a bound's conversion, and ADR-393 decision 3 on how the check reads a `g`
- **Summary:** The digits check now holds the `.ork` and flight-log format pages. Two rules changed on the way. A bound's US conversion kept one digit, rounded outward, which the US-units check refuses where that digit is far from the bound: `3 mm` is 0.118 in, and `0.2 in` is too far off. Such a conversion now keeps the place of the figure it converts, still rounded outward (`3 mm (0.12 in)`), and a bound's conversion written below the bound fails. A `g` in a sentence that names an accelerometer or gravity, or that gives the figure in m/s² or with a sign, is now read as standard gravity, not a gram.

[m0-9g17]: ../decisions-and-roadmap.md#m0-9g17
[adr-393]: 0393-m0-9g4-the-digits-check-and-the-pages-in-seventeen.md
[adr-396]: 0396-m0-9g5-a-code-to-code-bound-to-one-digit.md
[adr-397]: 0397-m0-9g8-the-accuracy-page-under-the-digits-check.md
[writing]: ../writing.md#digits
[i1748]: https://github.com/nrdptel/fusionspace-eridanus/issues/1748

**Context.** M0.9g17's *done when* (ADR-393 decision 1): the check holds `format/ork.md` and
`format/flight-logs.md`, and they pass it. Taken off the list of pages held later, the two
pages failed 415 figures: 181 on the `.ork` page, 100 of them past their kind's digits, and 234
on the log page, 209 of them with no kind.

Two of the failures were the check's, not the pages'.

- **A bound's conversion.** ADR-397 decision 2 let a conversion keep the place of the figure it
  converts, as the US-units check asks, but kept a bound's conversion to one digit, rounded
  outward. The units check accepts a conversion within half its own place and half the SI
  figure's place, converted. For `up to 3 mm`, 0.118 in, the one digit outward is `0.2 in`,
  0.082 in off where 0.070 in is allowed, so the units check refuses it. The only one-digit
  form both checks passed was `0.1 in`, inside the bound: a closer agreement than the source
  shows, which [ADR-396][adr-396] decision 4 forbids for the bound itself. The `.ork` page held two such
  bounds, `3 mm` and `0.3 mm`.
- **A `g`.** The check read `g` as a gram unless its sentence named an acceleration, said "at
  rest" or "zeroed", or wrote "g-force". "The 10 accelerometer checks read 0.9600 to 1.0531 g"
  and "others take gravity's 1 g out on the pad" were read as masses from a design file, and
  held to a design file's mass. On the pages already held, the old rule read 17 figures on the
  log-readings page and the glossary as masses or settings.

**Decision.**

1. **A bound's conversion keeps one digit where it converts, and the bound's place where it
   doesn't.** A bound's bracketed conversion keeps one significant digit, rounded outward, as
   before, where that digit is within what the units check accepts: half its own place and half
   the converted figure's place, both in the conversion's unit, of the figure converted.
   Otherwise it keeps the place of the figure it converts, the largest power of ten within it
   in its own unit, as another kind's conversion does, and is rounded outward there. `within
   0.02 m (0.07 ft)` keeps one digit; `3 mm (0.12 in)` keeps hundredths; `0.4 m (1.4 ft)` keeps
   tenths, since `2 ft` is 0.688 ft from 1.312 ft where 0.664 ft is allowed.
2. **A bound's conversion is never below the bound.** The check fails a bound's bracketed
   conversion smaller than the figure it converts, converted, and gives the figure to write:
   the bound converted and rounded up at the place allowed. A difference's conversion isn't a
   bound and isn't held to this. On the pages held before this increment, no bound's conversion
   failed it.
3. **A `g` read as gravity.** A `g` is standard gravity when its sentence names an accelerometer
   or gravity (a center of gravity doesn't count, being a place, often beside a mass in grams),
   or gives a figure in m/s², or when the figure carries a sign (`±50 g`, `−1 g`, `+1 g`): a mass
   is never negative. The words before stay: an acceleration, "at rest", "zeroed", "g-force". A
   logged or simulated acceleration has no sourced uncertainty yet (#1694), so a `g` read this
   way is counted, not held to digits. On the pages held before, the change moved 24 figures,
   those 17 and 7 read before as differences, and failed none.
4. **The two pages come in.** Both leave the list of pages held later, which now names the
   other format pages one by one rather than by their folder. On the `.ork` page, code-to-code
   bounds were rounded outward to one digit and simulated apogees to whole meters from the
   report's unrounded values; versions and margins' gaps were reworded so their words place
   them ("OpenRocket 24.12", "above OpenRocket's"); 70 figures are listed. On the log page,
   bounds were rounded outward, a few sentences reworded or their float arithmetic set as math,
   and 195 figures are listed: mostly readers' thresholds (chosen), worked arithmetic, sample
   files' readings and exact definitions. Two counts rest on a rounded bound, as ADR-396 decision 5
   asks to check: 50 of 53 example flights land within 0.03% of OpenRocket's landing speed, as
   within 0.021%, and 41 of 53 margins agree within 0.02 calibers, as within 0.016, recomputed
   from `validation/reports/openrocket-flights.json`.

**Consequences.**

- The two checks agree on every bound's conversion, and neither lets one flatter the bound.
- [`docs/writing.md` *Digits*][writing] gives the rule with the `3 mm` example.
- Left for later: a table column headed only by a code's name ("HPR Sim's (m)") isn't placed by
  the quantity its neighbor's head names; a figure with digits grouped by spaces
  (`9.806 65`) is read as two; a sentence about a coast slowing or liftoff alone doesn't make
  its `g` gravity. Each costs listings, not wrong placements: [#1748][i1748], with the cockpit-off
  apogee on the `.ork` page, which no committed run prints.
- M0.9g7 is the last increment of M0.9g: the other eight format pages and the records page.
