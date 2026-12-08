# ADR-413: The 2026-12-08 review: no promotion while nine measurements wait, and no real-flight bar loose enough to tighten (2026-12-08)

- **Status:** accepted; promotes no milestone and tightens no target; sets when a review may promote (decision 1); records which accuracy bars against real flights are met and how each is held (decision 2); places three new ideas in the [backlog][ideas] (decision 4). The [queue][queue] and every *done when* stay as they are.
- **Summary:** Each review raises one bar on accuracy against real flights. This one finds none to raise. Nine measurements against the logs that earlier reviews promoted wait unstarted in the queue, so a tenth would only lengthen the wait. No accuracy target against real flights is met with room to tighten: the scoreboard already holds each measured number at its own value, and the targets above those numbers are missed. The record says what reopens each way of raising the bar.

[queue]: ../ROADMAP.md#queue
[ideas]: ../research/ideas.md#the-2026-12-08-planning-review
[m2-12]: ../decisions-and-roadmap.md#m2-12
[m2-20]: ../decisions-and-roadmap.md#m2-20
[m10-2]: ../decisions-and-roadmap.md#m10-2
[m0-13]: ../decisions-and-roadmap.md#m0-13
[m1-14]: ../decisions-and-roadmap.md#m1-14
[m2-3c2]: ../decisions-and-roadmap.md#m2-3c2
[score]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[real]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md
[validation]: ../VALIDATION.md
[aero]: ../physics/aero.md
[g42]: ../evidence.md#g42
[i-633]: https://github.com/nrdptel/fusionspace-eridanus/issues/633
[adr-209]: 0209-the-2026-10-08-best-on-the-market-measured.md
[adr-303]: 0303-the-2026-10-28-review-the-rocketpy-peaks-tightened.md
[adr-322]: 0322-the-2026-11-05-progress-review-accuracy-before-reader-facing-work.md
[adr-338]: 0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md
[adr-401]: 0401-the-2026-12-04-review-the-fast-flights-top-speed-held-to-the-accelerometer-logs.md

**Context.** Each review raises one bar on accuracy against real flights while the project has
no outside users ([ADR-322][adr-322]). A review has had two ways to do it: tighten a target the
project already meets, or promote one idea from the backlog to the queue.

The reviews from 2026-11-11 to 2026-12-04 each promoted a measurement against the logs:
[M2.12][m2-12], descent rates ([ADR-338][adr-338]), through [M2.20][m2-20], the fast flights' top speed ([ADR-401][adr-401]). All nine are in the
[queue][queue], at places 5 to 13, and none has started. Ahead of them are release 0.2
([M10.2][m10-2]), the sites' awareness work ([M0.13][m0-13]), the accuracy work inside the
envelope ([M1.14][m1-14]) and the logged traces ([M2.3c2][m2-3c2]).

The [scoreboard][score] has not moved since the review of 2026-12-01. HPR Sim's mean absolute
apogee error on the private collection's 60 logged flights is 12.10%, against OpenRocket 24.12's
11.26%. On the 12 public flights it is 8.83%.

**Decision.**

1. **No milestone is promoted, and a review promotes only while fewer than three wait.** Nine
   promoted measurements wait unstarted. A tenth would add a *done when* nobody will work for
   months, written from what is known today. From now on a review promotes an idea only while
   fewer than three milestones promoted by reviews wait unstarted in the queue. With three or
   more waiting, it tightens a met target, or records that none can be tightened and gives the
   count, as this record does.
2. **No target is tightened: none against real flights is met with room.** The review read
   every bar that compares HPR Sim, or its reading of a log, with a real flight or a
   measurement. An earlier review tightened a bar only where the worst measured value sat at
   least three times inside it ([ADR-303][adr-303]). By that rule:

   | bar | where it stands | why it can't be tightened |
   |---|---|---|
   | each measured cell of the [scoreboard][score] | held at its printed value; a change that makes one worse fails ([ADR-209][adr-209]) | already as tight as its own number |
   | mean absolute apogee error on the public flights, 5% ([how correctness is proven][validation]) | 8.83% over 12 flights; 9 of the 12 are outside 5% ([the report][real]) | missed |
   | the collection's ranges: half the logs inside the 50% range, nine in ten inside the 90% | 30.00% and 83.33% over 60 flights | neither is at its level, and each is held at its value |
   | the normal-force slope within 15% of NASA's Arcas wind-tunnel models, from Mach 1.5 ([the aerodynamics page][aero]) | worst +9.4% | 1.6 times inside, not three; the same 15% also holds other cases |

   The bars on the other outputs against flights (descent rates, landing points, speeds, drag
   in the coast, the pitch wavelength) don't exist yet: they are what the nine waiting
   milestones measure.
3. **What reopens each way.** A review may promote again once fewer than three of the nine wait
   unstarted. A review may tighten once a target against real flights is first met with three
   times its room. The nearest is the public flights' 5%: three of the 12 are inside it today.
4. **Three new ideas are placed in the backlog,** each with its user, its workflow, the number
   it moves and a *done when* ([the 2026-12-08 section][ideas]):
   - the corrected apogee held to published barometer-and-satellite pairs, which would give
     [evidence row G42][g42] its first real flights;
   - the rail's tilt read from the accelerometer on the pad, and the collection flown at it;
   - the collection's apogee error split by the wind at launch.
5. **One find goes to an open issue.** On 2026-12-07 ThrustCurve's records gained a nozzle exit
   diameter. That is the input a base-drag rule under power needs, and [#633][i-633] holds the
   choice of that rule; the issue now says so.

**What doesn't change.** No *done when* is loosened or added to. No check is added, and no
tolerance against another simulator is changed. The queue keeps its order.

**Consequences.** The next gain on the scoreboard has to come from the work already queued,
[M1.14][m1-14] first, not from a longer list of measurements. Reviews keep adding ideas, so the
backlog grows while the queue's promoted part drains. If the nine still wait unstarted when
release 0.2 is out, the next planning review should ask whether some of them belong ahead of
[M1.14][m1-14]'s later parts, since a measurement says where the error is before a model is
changed. The first public record of the rule in decision 1 is this one, so a later review that
promotes with three or more waiting needs its own record saying why.
