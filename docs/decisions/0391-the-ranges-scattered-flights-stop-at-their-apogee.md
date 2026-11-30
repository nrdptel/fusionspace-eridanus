# ADR-391: The ranges' scattered flights stop at their apogee (2026-11-30)

- **Status:** accepted; closes [#1678][i1678]; replaces the cost line of [ADR-387][adr-387] decision 7 and narrows what ADR-387 counts as a scattered flight with no apogee
- **Summary:** `hpr sim` flies 1,000 scattered flights for the apogee's ranges and uses each flight's apogee alone. Each now stops at the first integration step after its apogee, which gives the same apogee bit for bit in less time. One case differs from flying to the ground: a scattered flight that reaches its apogee and would then stop with an error on its way down. It now counts with the apogee it reached, where it counted as a flight with no apogee.

[i1678]: https://github.com/nrdptel/fusionspace-eridanus/issues/1678
[adr-387]: 0387-the-apogees-ranges-on-the-readout-and-the-plot.md
[perf]: ../perf.md
[cli]: ../cli.md

**Context.** Since [ADR-387][adr-387], `hpr sim` flies its flight 1,000 times more with six
inputs scattered and prints the apogee's 50% and 90% ranges over those flights. Each scattered
flight was flown to the ground. [#1678][i1678] measured what that cost: the command went from
about 0.01 s to 0.39 s on the guide's Level 1 example. The ranges read each flight's apogee and
nothing after it, so the descent was flown for nothing.

Stopping a flight at its apogee gives the same apogee. The simulator records the apogee as an
event of the stack, the rocket while it flies as one vehicle, and a flight's summary reads its
apogee from that event whenever the stack has one. Nothing later in the flight changes it.

It can't give the same failures. ADR-387 counts a scattered flight with no apogee beyond both
ends of each range, so that a range never looks tighter because flights went missing. In the
code, a flight had no apogee in three cases: its draw was refused, it flew and reached none, or
it was refused or stopped with an error anywhere in the flight, the descent included. A flight
that stops at its apogee never meets an error on its way down. No way was found to tell, short
of flying the descent, that a flight would have met one.

**Options.**

1. **Keep flying each scattered flight to the ground.** Nothing changes, and the time stays.
2. **Stop at the apogee, and count a flight that would have failed on its way down with the
   apogee it reached.** Chosen.
3. **Stop at the apogee, and fly on to the ground only the flights that would fail there.**
   Not possible: which those are is known only by flying them.

**Decision.**

1. **Each scattered flight of `hpr sim` stops at the first integration step after its stack's
   apogee event,** and that event's height is its apogee (`FlightInputs::apogee_height_m` and
   `MonteCarlo::sample_apogee_m` in `hpr-analysis`). A flight whose stack has no step after an
   apogee of its own is flown to its end, as before, and its summary's apogee is used. That is
   a stack that comes apart on its way up or at its apogee, or never climbs.
2. **A scattered flight that reaches its apogee counts with it, whatever its descent would have
   done.** The range is the apogee's. Such a flight flew a valid climb to a real apogee, and the
   readout's line "N of the 1000 scattered flights reached no apogee" is now true of every
   flight it counts. Before, a flight that failed on its way down was counted in that line
   though it had reached one. The same holds for a flight the summary itself refuses after the
   landing (a landing with no geodetic coordinates).
3. **Which way this errs.** In that one case a range is narrower than it was, by the widening
   those flights gave it. The apogees it now ranks are real ones. ADR-387's rule stands for the
   flights it was written for: a draw that is refused, a flight refused or stopped before its
   apogee is decided, and a flight that reaches no apogee each still count beyond both ends.
4. **The flight the user asked for is still flown to the ground.** `hpr sim` flies its own
   flight whole before any scattered one, and refuses with the reason if it fails anywhere. So
   a descent that fails as designed is still said. Only a descent that fails in a scattered
   flight and not in the flight itself goes unsaid, and it was said before only as a count of
   flights with "no apogee".
5. **`hpr mc` is unchanged.** It flies every flight to the ground, as its landing figures need,
   and counts a flight that fails anywhere as failed. So `hpr mc --runs 1000` with the six
   spreads gives the edges of `hpr sim`'s 90% range ([the command page][cli]) whenever no
   scattered flight fails on its way down. Where one does, `hpr mc`'s "at worst" edges are the
   wider.
6. **ADR-387 decision 7's cost.** The run costs 1,000 flights more, each as far as its apogee.
   [The performance notes][perf] have the times.

**Consequences.**

- `hpr sim` with the ranges on takes 0.26 to 0.28 s where it took 0.38 to 0.39 s on the guide's
  Level 1 example, and 0.12 s where it took about 0.3 s on Valetudo, the first rocket in the
  Monte Carlo guide's table of times ([the performance notes][perf], with the machine and the
  commands).
- No printed digit moves on any of the 20 `.ork` files under `validation/fixtures/ork/`, or on
  Valetudo: the builds before and after print the same JSON document on each.
- A library user gets the same stop: `MonteCarlo::sample_apogee_m` gives one sample's apogee
  and no reason for a missing one. `MonteCarlo::sample` still gives the whole flight and the
  reason.

**How it was checked.**

- `the_ranges_are_those_of_the_flights_flown_to_the_ground` (`crates/hpr-cli/src/spread.rs`)
  flies the 1,000 scattered flights both ways on five flights: the Level 1 example, Valetudo, a
  Level 2 rocket with a drogue and a main, a rocket too heavy for its motor in some of its
  flights, and a two-stage rocket some of whose scattered flights the simulator refuses. Each
  flight's apogee is the same bit for bit, and so are the ranges as printed.
- `a_flight_stopped_at_its_apogee_gives_the_apogee_of_the_flight_flown_to_the_ground`
  (`crates/hpr-analysis/src/montecarlo.rs`) compares each sample both ways over runs with
  flights refused before and at their start, a rocket that doesn't always leave its pad, and a
  stack that parts on its way up.
- `a_flight_that_fails_on_its_way_down_keeps_the_apogee_it_reached` pins decision 2 and its
  direction: a booster that reaches the ground with nothing open fails the flight flown to the
  ground, and the flight stopped at its apogee gives the apogee. Parted on its way up instead,
  the same rocket fails both ways.
- `a_stack_parted_at_its_apogee_gives_the_same_apogee_both_ways` and
  `the_apogee_watcher_stops_a_flight_at_the_first_step_after_its_apogee` hold decision 1.
- The release builds of main (80b7d359) and of the change print the same JSON document for
  `hpr sim --offline --accept-design-errors --json` on each of the 20 `.ork` files under
  `validation/fixtures/ork/`: 18 hold both ranges, and 2 are refused before any flight.
