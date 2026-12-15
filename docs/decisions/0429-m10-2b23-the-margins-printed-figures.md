# ADR-429: M10.2b23, the margin's printed figures (2026-12-15)

- **Status:** accepted; meets [M10.2b23][m10-2b23] ([ADR-425][adr-425] decision 1); changes no sort, tolerance, reference or aerodynamic model; adds the pad's margin to the flight summary and two fields to `hpr sim`'s JSON design block
- **Summary:** Three fixes and one warning. #1223: the text rounds each margin, the rail exit speed and the top speed down and each descent and landing speed up, so none of them prints on its flattering side. #1249: `hpr sim` gives the margin on the pad, motors loaded, before the rail exit's and the least, names a caliber that isn't the widest body's, and `hpr mc` spreads all three. #1354: the margin line names its center of gravity's source. #1777: a shoulder drawn out of place warns by name, at any speed.

[m10-2b23]: ../decisions-and-roadmap.md#m10-2b23
[adr-201]: 0201-the-unknown-signs.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-425]: 0425-m10-2b15-in-four-and-the-transonic-margin-and-fins-in-line.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[cg]: ../research/cg-known-to.md#4-the-design-file-against-the-balance-point-13-pairs
[guide]: ../stability-for-certification.md#read-the-margin
[validation]: ../VALIDATION.md#the-stability-warnings

**Context.** [ADR-425][adr-425] gives M10.2b23 four issues on the printed margin and its
neighbours: #1223, #1249, #1354 and #1777. [The record][record] sorts #1249 and #1777 flattering
and #1223 and #1354 mixed; no warning named any of them. Each needs one of [ADR-412][adr-412]'s
three outcomes by [ADR-414][adr-414] decision 1's rule: a warning naming it wherever HPR Sim prints
the number it bears on, a merged fix meeting the issue's own *done when*, or a cited source showing
its sign safe.

- **#1223, rounding.** The text rounded to the nearest digit, so 49.51 ft/s printed as 50 and a
  margin of 0.996 as 1.00: up to half a digit on the flattering side of a rule's round number.
- **#1249, the pad's margin and the caliber.** Only the rail exit's and later margins printed. A
  certification check balances the rocket on the ground with its motor in, where the margin is a
  few hundredths lower. A caliber taken from the nose base, or from a diameter the file gives,
  printed with no word that it isn't the widest body's, and `hpr mc` printed no margin.
- **#1354, the center of gravity's source.** The margin is only as good as its center of gravity.
  Across [13 public pairs][cg] a design file's center of gravity sits a median 0.23 caliber from
  the built rocket's balance point, 5 of them aft by up to 0.96 caliber, and the text didn't say
  whether the file stated it or HPR Sim summed it from the parts.
- **#1777, a shoulder out of place.** A shoulder that runs past its tube's end, or through a ring,
  bulkhead or tube inside it, can't be built as drawn. Its mass flies where it is drawn, and the
  design checks flagged only the first case, without naming the issue.

**Decision.**

1. **#1223: each safety figure rounds to its cautious side, in the text only.** In `hpr sim` the
   margins, the rail exit speed and its row in the events table round down; the descent speeds,
   the landing and body-landing speeds and the ground-hit row round up. In `hpr analyze` the top
   speed rounds down and the descent rates up. In `hpr mc` the new margin table's figures round
   down and its standard deviation up; `hpr mc` prints no rail exit speed or descent rate. Each
   unit rounds on its own, so 15.29 ft/s prints as `4.7 m/s (16 ft/s)`. A part in 10⁹ is let
   go, the noise of a stored value, as the bounds already do. JSON and exports keep full
   precision. A test pins each direction with the issue's values, 49.51 ft/s and 0.996 calibers.
2. **#1249: the pad's margin first, the caliber named, and `hpr mc`'s margins.**
   `FlightSummary::pad_stability` is the static margin at the flight's first instant, every motor
   loaded and none lit, from the same masses and model as the rest; `hpr sim`'s JSON carries it
   as `pad_stability`. The text's first line reads *static margin X calibers on the pad, Y off
   the rail; least in flight Z*. Where the reference diameter isn't the widest body's by more than
   0.05 mm, the line adds which one it is, with both diameters. `hpr mc` prints a second table,
   the pad's, the rail exit's and the least margin, with the nominal, the 5%, median and 95% and
   the failed runs counted as its other figures are. [The certification guide][guide] says the
   pad's margin is the one its quoted rules mean and gives the gap on its rocket: 1.63 against
   1.69 calibers, its center of gravity 4.4 mm further aft.
3. **#1354: the source beside the margin.** The center-of-gravity line names it: *the CG from the
   parts as the file draws them*, with the count of parts that state a center of gravity of their
   own, or *the CG the file states for the rocket, the motor's added*, or which stages are which.
   `hpr sim`'s JSON gives the same as `center_of_gravity`, and the reference as `reference`. The
   guide's accuracy section and the Monte Carlo page's `cg_sd_m` row give the file's measured
   spread from [the 13 pairs][cg], and the guides say to balance with the motor in to check the
   pad's margin and with it out for an override.
4. **#1777: a warning where a shoulder is out of place.** `KnownIssue::ShoulderOutOfPlace`, of
   kind stability, at any speed. A shoulder meets it when it runs more than a nanometer past the
   end of the body part it fits into, the tube the design checks find for it, or overlaps along the
   axis a rigid part inside that tube (not packed, not external) that reaches farther from the axis
   than the shoulder's bore, by more than the checks' fit tolerance (ISO 2768 coarse), or when its
   cap crosses one. A NaN station or length counts. Its message says the margin may read high or
   low: high where the mass truly sits farther aft, as when a shoulder reaching forward is drawn too
   long ([ADR-201][adr-201]). It prints wherever the stability warnings do
   ([the stability warnings][validation]). #1777's other follow-ups stay open, so the issue does.

**Alternatives considered.**

- **#1223 by a warning, rounding to nearest.** Rejected: the fix costs a rounding mode, and a
  warning can't say which way half a digit went.
- **The pad's margin at liftoff.** Rejected: by then the motor has burnt, and a balance check is
  made before ignition. The first instant is what the scale sees.
- **A warning on every flight whose center of gravity is drawn.** Rejected: it would fire on
  nearly every flight and say less than the source and the measured spread do.
- **#1777 by the design checks alone.** Rejected: the checks print on `hpr check`, not where the
  margin prints, and don't name the issue.
- **#1777 sorted mixed.** Not taken here: the record sorts by the issue's own evidence, which
  names only the high side. The warning gives both, the more cautious reading.

**Consequences.** Every margin `hpr sim` and `hpr mc` print is never above the model's, and every
descent speed never below it. The synthetic two-stage rocket now warns of #1777: its interstage's
fore shoulder crosses the sustainer's aft centering ring. Over this project's local design files,
70 of 153 flew offline; #1777 warned on 2, both copies of one design, 8 state their own center of
gravity, and all 70 take the widest body's diameter. The record closes #1223, #1249 and #1354 as
fixed and marks #1777 warned, and [its note][note]'s counts follow: 97 of the 142 are warned by
name.
