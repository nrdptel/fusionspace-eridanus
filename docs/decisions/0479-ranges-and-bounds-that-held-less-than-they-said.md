# ADR-479: Ranges and bounds that held less than they said (2026-12-23)

- **Status:** accepted; changes ADR-387's and ADR-391's count of the scattered flights a range can rank, ADR-172's flag for a split that drops burning motors, and ADR-457's rule for a gap where the readings are corrected for the day's air
- **Summary:** the ranges, bounds and shares HPR prints with a level were checked for whether they hold that often: against the committed reports' counts, by their own arithmetic, or on invented flights whose truth is known. Most do. Those that held less, or were counted over flights that can't be ranked, now hold what they say, count those flights against themselves, or say how much less they hold.

[mc]: ../monte-carlo.md#landing-ellipses
[ranges]: ../cli.md#the-apogees-ranges
[fit]: ../physics/flight-fit.md#its-warnings
[readings]: ../physics/log-readings.md#the-90-intervals
[edges]: ../../validation/reports/apogee-ranges.md#the-ranges-edges
[adr-172]: 0172-a-stage-s-first-burnout.md
[adr-386]: 0386-m2-8-in-two-the-ranges-coverage-measured-first.md
[adr-387]: 0387-the-apogees-ranges-on-the-readout-and-the-plot.md
[adr-391]: 0391-the-ranges-scattered-flights-stop-at-their-apogee.md
[adr-457]: 0457-a-gap-in-a-flight-log-goes-in-the-bound.md
[adr-473]: 0473-a-logs-start-read-without-its-first-samples.md

**Context.** HPR prints a level beside many numbers: a 50% or 90% range, a 95% bound, a share "at
least". Each is a claim about how often it holds. A range too narrow, or a flight left out of a
count, makes a rocket look better known than it is.

**Decision.**

1. **A landing ellipse's lower bound judges each landing by the ellipse of the others.** The bound
   beside the share of landings inside an ellipse is a Clopper–Pearson bound, which needs a region
   fixed before the count. The ellipse was drawn from the landings it counts. For the 95% ellipse it
   held in 55% of runs of 3 landings, 86% of 10 and 93% of 100, where it said about 95%. Each
   landing now counts as inside only if the ellipse drawn from the others, at the same scale, holds
   it. No ellipse is drawn again: a landing's distance from the others' mean, in their covariance,
   follows from its distance in all of them ([the page][mc]). The share itself is unchanged.
2. **A scattered flight whose apogee is no prediction has none to rank.** `hpr sim` marks an apogee
   "not a prediction" where the rocket is unstable under power, and gives it no ranges
   ([ADR-387][adr-387]). A scattered flight that is unstable was ranked all the same. It is now
   counted beyond both ends of each range, as one that reached no apogee is. So is one that lit a
   motor after its apogee, which is its first peak and not its top. Past about 1 in 20 no range is
   given, and the line says why ([the ranges][ranges]). A flight stopped at its apogee
   ([ADR-391][adr-391]) goes on past it while a motor set to light later hasn't. One that stops with an error before that
   motor lights counts as failed, since the motor could still have taken it higher.
3. **A flight that never left the rail is said.** `hpr mc` counted it as flown, with "0 failed", and
   no line named it.
4. **Failures are grouped by cause.** Each error states the value its flight drew, so one cause made
   as many reasons as flights, each with a small bound of its own.
5. **A loose fit's intervals say they hold less.** Where the fitted flight misses the log's heights
   by 1 m RMS or more, the 90% intervals held the true drag scale and wind on 82% to 84% of the
   synthetic flights. The fit now warns so ([its warnings][fit]). The intervals aren't widened: two
   tries failed on set B (ADR-384, ADR-385).
6. **A gap or a clock's jump counts whole in the readings corrected for the day's air.**
   [ADR-457][adr-457] put how far a gap could have moved a reading in its bound. With the day's
   temperature given, the correction takes a share of the bound for its interval, a tenth of it on
   a warm day's high side, and so took a tenth of the gap. [ADR-473][adr-473] settled the rule: what a
   reading's own interval holds whole, the corrected one does too. That covers the apogee and a
   clock that jumped in the descent. This record adds what it left out. The corrected descent rate's
   high end holds whole the height a gap, a stuck sensor or a slowing log could hide at the top,
   fallen in the least time those leave. And a cold day's factor no longer shrinks what is held
   above, since a coast through a gap is in true meters.
7. **Two logs' clock offset states a 90% interval only where both liftoffs do.**
8. **A warm day's lean is said with the readings.** On synthetic flights in air more than 10 K
   warmer than the standard atmosphere, 31% of the apogees lay above their 90% intervals, where 5%
   should. The warning on those intervals (#1052) now says so, and to give `--temperature`
   ([the counts][readings]). It says too that the bounds allow for 15 K and a hotter day can pass
   them. The intervals aren't widened: they hold 90% over the days they were sized on, and the
   temperature, where it is known, takes the lean out.
9. **A fit says when it wasn't told the day, or flew faster than the fastest synthetic flight reported.** Its
   intervals were tested on fits told the day's air, and the fastest synthetic flight reported reached Mach 1.18.
   A line under its table says that the mass scale mostly repeats what the fit was told, as a climb can't weigh a rocket.
10. **A split at a stage's first burnout may drop the stage's other motors in every scattered
    flight.** [ADR-172][adr-172] marked such a split by the curves alone. Two mounts of one motor
    burn out together by their curves, so the split wasn't marked. A Monte Carlo draw then
    stretched each mount's burn by its own factor, and half the scattered flights were refused: `hpr sim` gave no
    ranges, and `hpr mc` counted half its flights as failed. The mark now asks whether another mount of the stage lights a
    motor, at the first burnout and at an ignition above that waits on it. The split stays at the
    burnout of the mount that is first by the curves. On one invented rocket, with an F15 in each of two mounts, half of 1,000
    flights then drop one still burning, with 8% of its impulse left on average. The median apogee is
    1,463 m (4,800 ft). It is 1,435 m (4,708 ft) with a split at each flight's first burnout, OpenRocket's
    rule, and 1,488 m (4,882 ft) with a split at each flight's last. So on that rocket it reads
    up to 1.7% low, the side that flatters a waiver. A note beside the ranges, and in `hpr mc`, says so.
11. **The 90% range's two edges are bounded apart.** Over 60 logged flights that range held 50, not
    significantly few. But 9 logs lay below it and 1 above, where 3 each were due. Flights of one design miss
    alike, so that is less sure than 60 separate flights would make it (#1814). The report now
    gives each edge its own bound ([the edges][edges]), and the pages say the range sits too high.

**Rejected.**

- **Widening the fit's and the readings' intervals** for a loose fit or a warm day. Two ways to split
  the fit's flights failed the held-out set (ADR-384, ADR-385), and one factor for all days would
  make most intervals too wide.
- **Drawing one factor for a rocket's whole mass and one for all its motors**, which the measured
  spreads would back for stages better than a draw each. It changes every range of a staged rocket and
  deserves its own measurement, so for now a note says that the draws are apart.
- **Giving unstable scattered flights a rank anyway**, at the apogee they flew. Their direction after
  they turn over is noise.
- **An exact bound for the ellipse** by simulation at each count. It would need the landings to be
  normal, and they often aren't.

**Consequences.** `hpr sim --json` gains two counts under `apogee_spread`, `hpr mc --json` a count of
flights that never left the rail. What a gap at the top could hide of the descent isn't in a saved record of
readings: one read back and then corrected for the day's air holds a clock's jump whole, but the height hidden at the top
only by the correction's share. `hpr` corrects each log as it reads it. The landing ellipse's bound
is never higher than it was, and falls most with few landings: 0% for 3 unless they lie on a line, 60.6% for 9 of 10. A
`.hpr` file saved from a `.ork` before this keeps its split's old mark, so half of its scattered flights are
still refused until it is converted again. Left open: an unpowered split with motors in two mounts
still loses half of its scattered flights, as do two parallel boosters dropped together, and a landing ellipse from a vertical rail is far too thin
for a heading that isn't known.
