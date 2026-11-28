# ADR-387: The apogee's ranges on the readout and the plot (2026-11-28)

- **Status:** accepted; meets [M2.8b][m2-8b] and with it [M2.8][m2-8]; carries out [ADR-386][adr-386] decision 1 for issue #401; replaces [ADR-211][adr-211] §5's "draws no spread band"; changes no tolerance, model or reference
- **Summary:** `hpr sim` flies its flight 1,000 times more with six inputs scattered, the run [ADR-386][adr-386] counted against 60 logged flights, and prints the apogee's 50% and 90% ranges under the apogee, each with the count of those flights a range made this way held (18 and 50 of 60). `--plot` draws the two ranges as a band across the altitude panel and says the same counts in its caption. `--no-spread` leaves the run out and the readout says so. The acceptance tasks below were written before the code.

[m2-8]: ../decisions-and-roadmap.md#m2-8
[m2-8b]: ../decisions-and-roadmap.md#m2-8b
[adr-134]: 0134-monte-carlo-dispersion-independent-normals-one.md
[adr-211]: 0211-how-far-to-trust-a-result.md
[adr-282]: 0282-the-project-tests-each-ui-milestone-itself.md
[adr-386]: 0386-m2-8-in-two-the-ranges-coverage-measured-first.md
[report]: ../../validation/reports/apogee-ranges.md
[guide]: ../monte-carlo.md#a-set-that-has-been-counted-against-real-flights

**Context.** `hpr sim` prints one apogee and draws one line. The product system asks a predicted
figure to carry its spread, beside the number and as a band on a chart (`principles.md` §3,
`data.md`'s *Readouts* and *Charts*). [ADR-211][adr-211] §5 refused to draw one: the only spread
the project had was over 55 different rockets, and a band of it would have read as a confidence
interval for this flight. Issue #401 has waited since then for a spread of one flight that has
been checked.

[ADR-386][adr-386] made that check. Each of 60 logged flights was flown as a run of 1,000 flights
on six spreads, each a published figure. The run's 90% range held the logged apogee on 50 and its
50% range on 18 ([the report][report]). So there is now a range of one flight with a count beside
it, and the count says the 50% range holds too few.

**Decision.**

1. **The run is the one that was counted.** After its own flight, `hpr sim` flies the same flight
   1,000 times more, each with the mass without motors, the drag, each motor's impulse and burn
   time and the rail's two angles drawn about the values given. The six standard deviations are
   [ADR-386][adr-386] decision 3's. They now live in the library, as
   `hpr_analysis::montecarlo::Dispersion::design_file`, with the run's size beside them. A test
   holds the validation's run to the library's, so the range shown can't drift from the range
   counted.
   - **The seed is 0,** `hpr mc`'s default. `hpr mc` with [the guide's six options][guide] and
     `--runs 1000` flies the same 1,000 flights, and its 5% and 95% columns are the 90% range's
     edges. A test holds the two commands to each other.
   - **A range** is the counted one: from the run's 25% point to its 75% point at 50%, from its 5%
     point to its 95% point at 90%, by Hyndman and Fan's definition 7. A failed flight counts
     against a range at both ends, as [ADR-386][adr-386] decision 5 has it: the range printed is
     the narrowest the failed flights could have left. The readout counts the failed flights
     beside the ranges, so a reader sees that a range was cut.
   - **The apogee** is the one the line above it prints, the height above the site.
2. **Under the apogee, each range with its count.** Two lines follow the apogee's:
   `apogee, 50% range` and `apogee, 90% range`. Each gives the range in meters and feet, then
   "such a range held the logged apogee on 18 of 60 flights" (50 of 60 at 90%). No line names a
   level without its count. The counts are constants a test reads back from the committed report.
3. **The band is the apogee's, not the curve's.** On the altitude panel the 90% range is a band
   across the panel's width between its two heights, filled in the predicted color at 10%
   opacity. The 50% range is a second layer inside it. The altitude axis grows to hold the band.
   The caption says what the band is, its heights and the two counts; so does the figure's text
   for a reader who can't see it. Only the apogee was counted against logs. A band around the
   whole curve would claim a share of logged heights at every second, which nothing has measured.
   - **The figure check lets this one blend through.** `cargo xtask cli`'s check refuses any
     opacity, since a blended token is a color no token holds. The band is the system's own
     exception: `data.md`'s *Charts* gives the band's fill at 10% opacity, and its CSS draws
     `.fs-chart .band` so. The check now passes a `fill-opacity` of 0.1 on an element whose own
     `fill` is the predicted token, and nothing else: another value, another token, an inherited
     fill, `opacity` or `stroke-opacity` still fail
     (`xtask/src/figures/drawing/tests.rs::the_systems_band_is_the_one_blend_that_passes`).
4. **The trust note says what the ranges are.** *How far to trust it* gains one sentence when the
   ranges are shown: what was scattered, that the counts are from the same 60 flights, and that
   the 50% range held too few. Its one link stays the accuracy page's, whose section on the
   ranges links the guide's.
5. **What the counted run flew differently.** It flew each rocket with nothing deployed, in its
   day's air, and took the apogee as the height climbed. `hpr sim` scatters the flight it was
   given: its recovery, its air and its wind as typed. A charge that fires before apogee, or the
   standard atmosphere on a warm day, is in the user's ranges and wasn't in the count. The guide
   says so. The note's sentence on standard air stays.
6. **When no range is given, the readout says why.** One line reads "not given" with the reason:
   `--no-spread` was typed; the apogee itself is "not a prediction" (unstable under power); the
   flight reached no apogee; the motor's curve can't be scaled; the scattered flights couldn't
   be set up or ranked, with the library's reason; or so many scattered flights failed that an
   edge has no value. In the first three nothing more is flown. Both ranges are given or
   neither: a 50% range alone would read as the whole answer.
7. **`--no-spread`.** The run costs 1,000 flights more: under a second for a Level 2 rocket on a
   ten-core laptop in a release build, by [the guide's timings](../monte-carlo.md#how-long-a-run-takes),
   and a few seconds on one core. A script that calls `hpr sim` in a loop can leave it out. The
   run draws `hpr mc`'s progress line on a terminal once it has gone on for the same wait.
8. **JSON.** `SimFlight` gains `apogee_spread`: the runs, the seed, the failed count, the six
   standard deviations, the median, and each range with its level, its edges and the count that
   held. With no ranges, `apogee_spread_not_given` holds the reason. New fields only; nothing is
   renamed.
9. **`hpr mc` is unchanged.** It prints the spread of the inputs the user typed, which no count
   covers unless they are the six. The guide's section says which command prints what.

**The acceptance tasks** ([ADR-282][adr-282]), each done with the release build of `hpr`, from
`hpr sim --help` and the site's pages alone, by a reviewer that didn't build this.

1. Fly RocketPy's Valetudo, a real rocket (`validation/designs/rocketpy-valetudo.json`). Say
   between which heights its 90% apogee range runs, in meters and in feet, and on how many logged
   flights such a range held the log. *Pass:* both are read from one line under the apogee.
2. From the same output and the guide, say whether to trust the 50% range, and which way most
   misses went. *Pass:* the answer is that it held 18 of 60, too few, and that most logs ended
   below their range.
3. Fly `validation/fixtures/ork/loft-demo/demo-dual-deploy.ork --motor H54 --plot` into a file.
   Open the figure. Say what the band on the altitude panel is and what its darker part is.
   *Pass:* the caption answers both with the two counts; the band lies inside the panel, under
   the axis's top; nothing in the figure is clipped or overlaps at its real size.
4. With `--json`, read the 90% range's edges and its count from the document. *Pass:* the
   document validates against `schema/cli/sim.schema.json` and holds the same numbers as the
   text.
5. Fly the same design with `hpr mc`, the guide's six options and `--runs 1000`. *Pass:* its 5%
   and 95% apogees are the edges `hpr sim` printed.
6. Fly it with `--no-spread`. *Pass:* the readout says the ranges weren't flown and why, in place
   of the two lines, and the figure draws no band and says so.
7. **A hostile file.** An invented design so heavy for its motor that some scattered flights
   never leave the pad. *Pass:* the readout counts the failed flights beside the ranges, or says
   why no range is given; it never prints a range as if all 1,000 flew. And a design file cut
   off halfway is refused as before, with no ranges.
8. **A cold read** of the command's section on the ranges, the guide's section and the accuracy
   page's, by a reader who knows none of the code. *Pass:* the reader can say what was scattered,
   what "held on 50 of 60" means, and what the count's run flew differently, with no place it
   gets stuck.

Captures: the figure from task 3 and from task 6 at their real size, and each changed page at 320
and 1280 px in every theme.

**Unsure.**

- Whether a band across the whole panel reads as a limit line. The system draws limits as chain
  lines, and the caption says what the band is; no reader outside the project has seen it.
- Whether these six spreads are what a flier would choose. A rocket that was weighed needs a
  smaller mass spread, and no count covers a run on tighter spreads.
- The 90% range's count can't tell it from a right one (bounds 71.47% to 91.71%). The readout
  gives the count and not a verdict.

**Consequences.** `hpr sim` takes about as long as a 1,000-flight `hpr mc`. Tests that fly
`hpr sim` for another reason pass `--no-spread`, as do the tools that fly it for a guide's
figures. Issue #401 closes. The design audit's rows that waited on it are read again, and stay
not met: only the apogee carries a spread. Top speed, the descent rates and the drift carry
none, and the band isn't one around the curve (issue #1672). A regenerated ranges report that
moves a count fails a test until the readout's constants move with it.
