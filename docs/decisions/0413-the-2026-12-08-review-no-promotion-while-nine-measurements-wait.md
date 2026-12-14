# ADR-413: The 2026-12-08 review: no promotion while nine measurements wait, and no real-flight bar loose enough to tighten (2026-12-08)

- **Status:** accepted; promotes no milestone and tightens no target; sets when a review may promote a measurement against the logs (decision 1); records how each accuracy bar against logged flights stands (decision 2); places three new ideas in the backlog (decision 4). The queue and every *done when* stay as they are.
- **Summary:** Since 2026-11-08 each review has raised one bar on accuracy against real flights. This one finds none to raise. Nine measurements against the logs that the reviews since 2026-11-11 promoted wait unstarted in the queue, so a tenth would only lengthen the wait. Of the bars that compare HPR Sim with logged flights, every tolerance is missed, and the scoreboard's check has no tolerance to tighten. The record says what reopens each way of raising the bar.

[queue]: ../ROADMAP.md#queue
[ideas]: ../research/ideas-accuracy-3.md#from-the-2026-12-08-planning-review-adr-413
[m2-11]: ../decisions-and-roadmap.md#m2-11
[m2-12]: ../decisions-and-roadmap.md#m2-12
[m2-19]: ../decisions-and-roadmap.md#m2-19
[m2-20]: ../decisions-and-roadmap.md#m2-20
[m2-3c7]: ../decisions-and-roadmap.md#m2-3c7
[m10-2]: ../decisions-and-roadmap.md#m10-2
[m0-13]: ../decisions-and-roadmap.md#m0-13
[m1-14]: ../decisions-and-roadmap.md#m1-14
[m2-3c2]: ../decisions-and-roadmap.md#m2-3c2
[score]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[real]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md
[ranges]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/apogee-ranges.md
[fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md
[validation]: ../VALIDATION.md
[aero]: ../physics/aero.md
[g42]: ../evidence.md#g42
[i-633]: https://github.com/nrdptel/fusionspace-eridanus/issues/633
[tc-commit]: https://github.com/JohnCoker/thrustcurve3/commit/f5d942943
[adr-024]: 0024-the-time-series-rms-aligned-at-ignition-held-to.md
[adr-209]: 0209-the-2026-10-08-best-on-the-market-measured.md
[adr-240]: 0240-the-scoreboard.md
[adr-303]: 0303-the-2026-10-28-review-the-rocketpy-peaks-tightened.md
[adr-322]: 0322-the-2026-11-05-progress-review-accuracy-before-reader-facing-work.md
[adr-328]: 0328-the-2026-11-08-review-twelve-public-flights-predictions-first.md
[adr-338]: 0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md
[adr-401]: 0401-the-2026-12-04-review-the-fast-flights-top-speed-held-to-the-accelerometer-logs.md

**Context.** Accuracy against real flights comes before reader-facing work while the project
has no outside users ([ADR-322][adr-322]), and since [ADR-328][adr-328] each review has raised
one bar on it. A review has had two ways: tighten a target the project already meets, or
promote one idea from the backlog to the queue.

The reviews from 2026-11-11 to 2026-12-04 each promoted a measurement against the logs:
[M2.12][m2-12], descent rates ([ADR-338][adr-338]), through [M2.20][m2-20], the fast flights'
top speed ([ADR-401][adr-401]). All nine are in the [queue][queue], at places 5 to 13, and none
has started. Ahead of them are release 0.2 ([M10.2][m10-2]), the sites' awareness work
([M0.13][m0-13]), the accuracy work inside the envelope ([M1.14][m1-14]) and the logged traces
([M2.3c2][m2-3c2]).

The [scoreboard][score] last changed on 2026-11-28. The private collection is a set of other
people's designs, each paired with a log of its flight, from which only aggregates are published
([its report][fixture]). On its 60 logged flights HPR Sim's mean absolute apogee error is
12.10%, against OpenRocket 24.12's 11.26%. On the 12 public flights HPR Sim's is 8.83%.

**Decision.**

1. **No milestone is promoted, and a review promotes a measurement only while fewer than three
   wait.** The count is of the measurements against the logs that reviews have promoted since
   2026-11-11, M2.12 onward. Nine of them wait unstarted. A tenth would add a *done when*, written
   from what is known today, behind nine that already wait. From now on a review promotes an
   idea only while fewer than three of those milestones wait unstarted. With three or more
   waiting, it tightens a met target, or records that none can be tightened and gives the count,
   as this record does. Milestones that earlier reviews promoted, such as [M2.11][m2-11] (fin
   flutter held to measurement) and [M2.3c7][m2-3c7] (published flights past Mach 1), wait in
   the queue too; the rule doesn't count them.
2. **No target is tightened: no tolerance against logged flights is met.** The review read the
   bars that compare HPR Sim with logged flights:

   | bar | where it stands | what that leaves to tighten |
   |---|---|---|
   | the [scoreboard][score]'s check ([ADR-240][adr-240]) | it fails a change that makes one of HPR Sim's numbers worse than the page. It holds the collection's error, bias and two ranges by the calibration half's values (9.46%, +4.58%, 35.14% and 86.49% over 37 flights). The held-out half's rows are shown, not held | nothing: it has no tolerance. A held number moves only when a change improves it |
   | mean absolute apogee error on the public flights, 5% ([how correctness is proven][validation]) | 8.83% over 12 flights; 9 of the 12 are outside 5% ([the report][real]) | missed |
   | a public flight's climb, its height against time, within 3% of its apogee ([ADR-024][adr-024]) | the largest of the 7 flights that have one is 6.80% ([the report][real]) | missed |
   | release 0.3's targets on the held-out flights ([ADR-209][adr-209], decision 7): a mean absolute apogee error below OpenRocket's, and a mean error within 3% of zero | 16.33% against OpenRocket 24.12's 14.98%, and +13.54%, over 23 flights | missed |
   | the apogee ranges, also decision 7: each level inside the 95% bounds of the share of logs its range held | on the 23 held-out flights, 50%: 5 logs, 21.74%, bounds 7.46% to 43.71%, so missed. 90%: 18 logs, 78.26%, bounds 56.29% to 92.54%, so met. Over all 60 flights the shares are 30.00% and 83.33%, with the same two verdicts ([the report][ranges]) | each level's bar is a test at a stated confidence, not a tolerance. Narrowing the confidence would fail a right range more often; it would not hold the simulator closer to the flights |

   Two kinds of bar were left out. The flight-log readers' checks against a second logger on the
   same flight are bands sized to tell one unit from another, not to measure accuracy. The bars
   against wind-tunnel and drop-test measurements are not against flights. Of those the review
   read, the nearest to being tightened is the normal-force slope against NASA's Arcas
   wind-tunnel models from Mach 1.5: worst +9.4% against a bar of 15% ([the aerodynamics
   page][aero]), 1.6 times inside. Earlier reviews tightened a bar only where the worst value
   stayed three times inside the new one ([ADR-303][adr-303] kept three of its 3% bounds for that reason).

   The bars on the other outputs against flights (descent rates, landing points, speeds, drag in
   the coast, and the pitch wavelength, how far a rocket flies in one swing, [M2.19][m2-19])
   don't exist yet: they are what the nine waiting milestones measure.
3. **What reopens each way.** A review may promote a measurement again once fewer than three of
   those from M2.12 onward wait unstarted. A review may tighten once a tolerance against logged
   flights is met three times inside. For the public flights' 5% that is a mean of 1.66% or
   less, against 8.83% today.
4. **Three new ideas are placed in the backlog,** each with its user, its workflow, the number
   it moves and a *done when* ([the 2026-12-08 section][ideas]):
   - the corrected apogee held to published barometer-and-satellite pairs, which would give
     [evidence row G42][g42] its first real flights;
   - the rail's tilt read from the accelerometer on the pad, and the collection flown at it;
   - the collection's apogee error split by the wind at launch.
5. **One find goes to an open issue.** On 2026-12-07 (UTC) the source of ThrustCurve's site gained
   fields for a motor's nozzle type and exit diameter ([its commit][tc-commit], "added nozzle
   type and exit diameter"). How many motors carry a value isn't known yet. An exit
   diameter is the input a base-drag rule under power needs, and [#633][i-633] holds the choice
   of that rule; the issue now says so.

**What doesn't change.** No *done when* is loosened or added to. No check is added, and no
tolerance against another simulator is changed. The queue keeps its order.

**Consequences.** The next gain on the scoreboard has to come from the work already queued, not
from a longer list of measurements. Of that work, [M1.14][m1-14] is the first that changes a
model. Reviews keep adding ideas, so the backlog grows while the queue's promoted part waits.
If the nine still wait unstarted when release 0.2 is out, the next planning review should ask
whether some of them belong ahead of [M1.14][m1-14]'s later parts, since a measurement says
where the error is before a model is changed. The rule in decision 1 starts with this record,
so a later review that promotes with three or more waiting needs its own record saying why.
