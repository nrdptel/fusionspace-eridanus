# ADR-401: The 2026-12-04 review: the fast flights' top speed held to the accelerometer logs, predictions first (2026-12-04)

- **Status:** accepted; promotes [M2.20][m2-20] to the [queue][queue], fourteenth, after [M2.19][m2-19] (the pitch wavelength against the gyro logs), in two increments: [M2.20a][m2-20a], the reading, its check and the predictions merged first, then [M2.20b][m2-20b], the errors, for HPR Sim and OpenRocket 24.12; makes the [release estimates][estimates] again, which moves none of the five posted months (decision 5).
- **Summary:** A fin's flutter margin is its flutter speed over the flight's speed at its highest dynamic pressure, so a simulator whose boost comes out slow flatters the margin. The queued top-speed measurement reads the barometer, which isn't trusted past 227.7 m/s (747 ft/s), and 36 of the 64 logs the boost report chooses from the private collection pass that speed before its cut. This record promotes the backlog's next entry: on those flights the top speed is read from the accelerometer, summed along the rocket's axis, and each program's, read the same way from its own flight, is sealed before any error. The fast flights are counted apart.

[m2-20]: ../decisions-and-roadmap.md#m2-20
[m2-20a]: ../decisions-and-roadmap.md#m2-20a
[m2-20b]: ../decisions-and-roadmap.md#m2-20b
[m2-19]: ../decisions-and-roadmap.md#m2-19
[m2-18]: ../decisions-and-roadmap.md#m2-18
[m2-14]: ../decisions-and-roadmap.md#m2-14
[m2-11]: ../decisions-and-roadmap.md#m2-11
[m2-3d4]: ../decisions-and-roadmap.md#m2-3d4
[queue]: ../ROADMAP.md#queue
[ideas]: ../research/ideas.md
[idea]: ../research/ideas-accuracy-2.md
[estimates]: ../research/release-estimates.md
[plan]: ../plan.md#when-each-release-may-come
[synthetic]: ../physics/synthetic-flights.md
[flutter]: ../physics/flutter.md
[sf]: ../glossary.md#specific-force
[cp]: ../glossary.md#clopper-pearson-bound
[q]: ../glossary.md#dynamic-pressure
[m0-9g]: ../decisions-and-roadmap.md#m0-9g
[score]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[boost]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/collection-boost.md
[adr-322]: 0322-the-2026-11-05-progress-review-accuracy-before-reader-facing-work.md
[adr-352]: 0352-the-2026-11-16-review-speed-off-the-rail-held-to-accelerometer-logs-predictions-first.md
[adr-388]: 0388-the-2026-11-28-review-the-top-speed-held-to-the-logs-predictions-first.md

**Context.** Each review raises one bar on accuracy against real flights while the project has
no outside users ([ADR-322][adr-322]). The [scoreboard][score]'s mean absolute apogee error on the
private collection's 60 flights has not improved since the review of 2026-11-05: HPR Sim's is
12.10% (12.07% then) and OpenRocket 24.12's 11.26%.

The [collection-boost report][boost] cuts each chosen log after burnout and predicts the apogee
from the part before the cut. Two of its counts frame this record:

- Of the 64 logs its rule chooses, it refuses 36 at "the transonic limit before a cut": a
  barometer's reading is not trusted past 227.7 m/s, so those flights get no cut and no prediction
  from the boost, and most get no top speed from [M2.18][m2-18]'s reading
  ([ADR-388][adr-388], decision 4, names them as what M2.18's rows can't say, and expects
  about 26 flights M2.18 can compare).
- On the 21 flights it does predict, the forward simulation's apogee error is made before the
  cut: all of it on the calibration half (+8.93 points of its +8.92% mean) and 91% on the
  held-out half (+14.32 of +15.73%). Whether the fast flights' error is made by burnout too,
  nothing measures.

The flights past 227.7 m/s are the chosen logs' fastest, where a fin's flutter matters most
([the flutter page][flutter]): the margin is the flutter speed over the flight's speed at its
highest [dynamic pressure][q], so a predicted speed below the flown one is the flattering side, the
worst class of error ([ADR-144][adr-144]'s guardrails). The collection's catalog lists 48 of
its 83 flights with an acceleration column, 43 sampled at 100 Hz or faster
([ADR-352][adr-352], counted from the catalog's columns, no log opened); not every such column
is a sensor's. The fast flights are fixed by a rule on the log alone, before any prediction:
the chosen logs whose barometric top speed M2.18 refuses or keeps out of its cells at the
transonic limit. Of the boost report's 36, fewer will be read once the sensor's checks have
run, and [M2.20a][m2-20a] states its own count.

The idea has been in [the backlog][idea] since the 2026-11-28 review, with its user, workflow
and *done when*. It needs [M2.14][m2-14]'s rule for which accelerometer channels the analyzer
admits (a channel along the rocket's axis, no sensor limit reached, a column that is a sensor's
reading, and the accelerometer held to the same log's barometer before its reading counts)
and M2.18's records, so it queues after both.

[adr-144]: 0144-the-2026-10-03-planning-review-leaner-bookkeeping.md

**Decision.**

1. **M2.20, the fast flights' top speed against the accelerometer logs, in two increments.**
   M2.20 is met when both are. Every rule M2.18 fixes (the halves, the sealed records, what a
   prediction may read, the error's sign) holds here unchanged; what differs is the reading.
   - **M2.20a, the reading, its check and the predictions.** *Done when:* a pull request of its
     own merges them, and computes no error.
     - **The reading.** The boost's top speed: the largest of the speeds summed from liftoff,
       on the channels M2.14's rule admits. Each step is the logged [specific force][sf] along
       the rocket's axis, less its mean on the pad as M2.14's reading takes it (which removes
       gravity's share at the rail's tilt), less the change in gravity's share along the axis
       from the rail's tilt to the tilt the rule assumes; gravity is taken out once. The rail's
       tilt off vertical is the rail's angle from vertical in the flight's plan (its
       `rail_from_vertical_deg`; the simulation takes the angle above the horizon, 90° less
       it), since the pad mean can't give it. Before a reading counts, the log's accelerometer is held to its barometer over the boost below 227.7 m/s
       by M2.14's check, at a tolerance the rule states with its source; a flight that fails is
       left out under that cause, and the report gives each logger family's ratio of the two
       speeds there. The rule names its liftoff, the rail's tilt it takes, its assumed tilt and
       the fast flights' rule (above) before any record is written, and gives a 90% interval
       with each reading, which allows for the largest of a noisy sum reading high. A
       flight M2.18 reads is read here too and counted apart.
     - **The predictions.** Each program's flight, flown as M2.18 flies it, turned into the
       trace the log's sensor would record (the specific force along the axis at the log's
       sample times) and read by the same rule. HPR Sim's is the one at this increment's merge;
       OpenRocket 24.12's is from an oracle run that records its acceleration along the axis.
       Each record's hash is committed before any error is computed.
     - **The synthetic check.** On [synthetic logs][synthetic] with the flight that made each
       log as its prediction, so the true error is zero: at least 300 logs that give a reading,
       at least 50 for each logger family the collection's admitted logs come from, with a
       scale error and a tilt at burnout drawn from stated ranges, and at least 50 tilted 10°
       or more; the generator gains a profile, with its error ranges' sources, for any family
       it lacks. *Coverage:* over each family, and over the logs tilted 10° or more as a level
       of their own, the share whose interval holds the true top speed isn't below 90% by a
       one-sided [Clopper–Pearson bound][cp] at 95%. *Zero:* over all the logs, the mean of
       each prediction's reading less its log's, with its 95% interval, holds zero, within a
       half-width the rule fixes beforehand. Each line is shown able to fail: a probe that
       doubles the scale error's range fails coverage on the family with the widest range, a
       reading that leaves out the change in gravity's share from the rail's tilt to the
       assumed tilt fails coverage on the logs tilted most, in a range the rule names
       beforehand, and a prediction
       trace whose boost leaves out gravity's share, its pad samples keeping it, fails the zero
       line.
   - **M2.20b, the errors.** *Done when:* the fixture report gives, for each program, on the
     fast flights apart from M2.18's: the count read, the fast flights not read counted by
     cause, and for each half the mean absolute and the mean signed error of the top speed,
     each with its 95% interval, how many predictions are low, and the largest low error; it
     says whether decision 3's prediction held. The scoreboard's `accuracy.top-speed` and
     `bias.top-speed` rows give the fast flights' cells beside M2.18's, each labeled a speed
     along the axis where M2.18's is vertical; and the flutter page states the largest low
     error beside its margin, with the count it rests on.
2. **Fourteenth in the queue,** after [M2.19][m2-19] and before [M2.3d4][m2-3d4], a stage's
   override that adds to its parts. It needs M2.14's and M2.18's work, both ahead of it.
3. **The prediction, written before any error.** The calibration half's fits show a log's boost
   delivering 0.936 to 0.957 of the motor's rated impulse at the mass in the files
   ([ADR-388][adr-388], decision 3), and the slow flights' forward error is mostly made by the
   cut (above). So, on the fast flights read: each program's mean signed error of the top speed
   is above zero, and each has more predictions high than low. This is a judgment from the
   slow flights, not a fit of the fast ones, and the cited fits are HPR Sim's; for OpenRocket
   24.12 it rests only on its apogees coming out high on the collection (+6.72% signed, the
   scoreboard's `bias.collection`), and is weaker; a mean below zero would mean the fast flights'
   boost is flown slow, the flattering side, and would be the record's most important finding.
4. **What the rows can't say.** A speed summed along the axis carries the sensor's scale error
   and the tilt the rule assumes; the synthetic check sizes both for the generator's loggers;
   on a real log, the barometer check sizes the scale error only below 227.7 m/s, and nothing
   sizes the tilt. The rows say how fast each program flies the boost,
   not why: the motor, the mass, the boost's drag and the rail each move it. They are not a
   flutter check: [M2.11][m2-11] holds the flutter speed to measured fins.
5. **The release estimates, made again.** By [the estimates' method][estimates], on this day's
   queue and at 12.8 merged increments a week (53 in the 29 days from November 5 to December 3,
   UTC), the padded dates are December 19, 2026 for release 0.2, June 20, 2027 for 0.3,
   September 22, 2027 for 0.4, December 9, 2027 for 0.5 and May 13, 2028 for 1.0. M2.20, sized
   at 2 to 5 increments, adds about 0.8 week to every release from 0.3 on. Each date is earlier
   than the one posted. [The plan][plan] keeps its posted months (December 2026, July 2027,
   October 2027, January 2028 and July 2028): most of the rise in pace is [M0.9g][m0-9g]'s
   mostly small increments, nine merged in the window's last three days, which the work after
   0.2 won't share, so a month moves earlier only when two rechecks in a row find it earlier.
6. **Nothing else moves.** No tolerance changes, no queued milestone's *done when* changes, no
   check is added today (M2.20b's cells are held only once it lands), and the analyzer's
   readings don't change.

**Consequences.**

- The fast flights with an admitted accelerometer channel get a measured top speed for each
  program, with the flattering side counted.
- With M2.18, the top-speed rows cover the chosen logs with a reading on both sides of 227.7 m/s,
  each side counted apart.
- The queue grows by one entry ahead of release 0.3, the ninth such measurement not yet
  started; the posted months stay (decision 5).
- The review's new ideas are in [the backlog][ideas], under its date.

**How it was checked.** The 36 of 64, the 21 flights predicted, the +8.93 and +14.32 points and
the halves' +8.92% and +15.73% are [the collection-boost report][boost]'s table rows, and the 227.7 m/s
(747 ft/s) is its transonic limit; the 91% is 14.32 over 15.73. The 48 of 83 and 43 are
[ADR-352][adr-352]'s count. The 0.936 to 0.957 is [ADR-388][adr-388]'s decision 3, and its about 26
flights its context's count. The 12.10% and 11.26% are [the scoreboard][score]'s
`accuracy.collection` cells and the +6.72% its `bias.collection` cell; the 12.07% is
[ADR-322][adr-322]'s. The pace is
`TZ=UTC git log 1540cd42 --since=2026-11-05T00:00 --until=2026-12-04T00:00 --format=%s | grep -cE '^M[0-9]+\.[0-9]+'`,
which prints 53, and the same command over `--since=2026-12-01T00:00` with
`grep -c '^M0\.9g'` prints the nine.
