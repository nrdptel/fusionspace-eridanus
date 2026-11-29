# ADR-388: The 2026-11-28 review: the top speed held to the logs, predictions first (2026-11-28)

- **Status:** accepted; promotes [M2.18][m2-18] to the [queue][queue], twelfth, after [M2.17][m2-17] (time to apogee against the logs), in two increments: [M2.18a][m2-18a], the rule and the predictions merged first, then [M2.18b][m2-18b], the errors, for HPR Sim and OpenRocket 24.12; makes the [release estimates][estimates] again, which moves four of the five a month later (decision 6).
- **Summary:** A fin's flutter margin rests on how fast the simulator says the rocket flies, and that speed says whether an apogee that came out high was already high at the end of the boost. No scoreboard row scores it against a log for either program. This record promotes the other half of an idea held since 2026-10-24: each program's top speed, read from its own flight as the analyzer reads a barometer's log, is fingerprinted before any error is computed, then scored on scoreboard rows `accuracy.top-speed` and `bias.top-speed`. The analyzer withholds a barometer's reading at 227.7 m/s (747 ft/s) and above, so the rows cover about 26 of the collection's 64 chosen logs and nothing faster, where flutter matters most.

[m2-18]: ../decisions-and-roadmap.md#m2-18
[m2-18a]: ../decisions-and-roadmap.md#m2-18a
[m2-18b]: ../decisions-and-roadmap.md#m2-18b
[m2-17]: ../decisions-and-roadmap.md#m2-17
[m2-16]: ../decisions-and-roadmap.md#m2-16
[m2-15]: ../decisions-and-roadmap.md#m2-15
[m2-15a]: ../decisions-and-roadmap.md#m2-15a
[m2-14]: ../decisions-and-roadmap.md#m2-14
[m2-13]: ../decisions-and-roadmap.md#m2-13
[m2-12]: ../decisions-and-roadmap.md#m2-12
[m2-3d4]: ../decisions-and-roadmap.md#m2-3d4
[m7-2]: ../decisions-and-roadmap.md#m7-2
[m7-3a]: ../decisions-and-roadmap.md#m7-3a
[queue]: ../ROADMAP.md#queue
[ideas]: ../research/ideas.md
[idea]: ../research/ideas-flight-data.md
[estimates]: ../research/release-estimates.md
[plan]: ../plan.md#when-each-release-may-come
[reading]: ../physics/log-readings.md#each-reading
[checked]: ../physics/log-readings.md#checked-against
[synthetic]: ../physics/synthetic-flights.md
[flutter]: ../physics/flutter.md
[compare]: ../comparing-a-flight.md
[trust]: ../trusting-a-simulation.md
[accuracy]: ../accuracy.md
[identifiability]: ../research/drag-impulse-identifiability.md
[score]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[boost]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/collection-boost.md
[resid]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md
[i1061]: https://github.com/nrdptel/fusionspace-eridanus/issues/1061
[adr-279]: 0279-the-2026-10-17-review-fin-flutter-held-to-measurement.md
[adr-289]: 0289-the-2026-10-24-review-the-rocketpy-speed-and-apogee-gates-tightened.md
[adr-322]: 0322-the-2026-11-05-progress-review-accuracy-before-reader-facing-work.md
[adr-332]: 0332-m2-7-in-two-the-halves-and-the-fits-guard-then-predictions-first.md
[adr-333]: 0333-m2-7b-new-flights-predicted-first.md
[adr-352]: 0352-the-2026-11-16-review-speed-off-the-rail-held-to-accelerometer-logs-predictions-first.md
[adr-360]: 0360-the-2026-11-19-review-drag-in-the-coast-held-to-accelerometer-logs-predictions-first.md
[adr-380]: 0380-the-2026-11-26-review-time-to-apogee-held-to-the-logs-predictions-first.md

**Context.** Each review raises one bar on accuracy against real flights while the project has
no outside users ([ADR-322][adr-322]). The rows on the [scoreboard][score] and the six milestones
promoted since 2026-11-11 score how high a rocket goes, how fast it comes down
([M2.12][m2-12]), where it lands ([M2.13][m2-13]), how fast it leaves the rail ([M2.14][m2-14]),
its drag in the coast ([M2.15][m2-15]), its next flight's height ([M2.16][m2-16]) and when it
reaches the top ([M2.17][m2-17]). None scores how fast it goes at its fastest.

A flyer uses that speed. `hpr sim` prints the top speed over the ground and the top Mach
number, and its [flutter check][flutter] sets a fin's flutter speed against the flight's
airspeed at its highest dynamic pressure, which is never above its top airspeed. A simulation
that flies too slow makes that margin look better than it is.

The speed also says where an apogee's error was made. Both simulators' apogees run high on the
collection's 60 compared flights, by +8.01% and +6.72% on average (`bias.collection`). The motor,
the mass and the boost's own drag mostly set the top speed; the coast's drag sets what the
rocket makes of it. [M2.15][m2-15] will read the coast's drag from the accelerometer logs. Nothing queued
scores the boost's half for both programs. The backlog has held the idea since 2026-10-24
([a second observable for each logged flight][idea], [ADR-289][adr-289]'s review), which asked
for a time to apogee and a burnout speed. [ADR-380][adr-380] promoted the time. This record
promotes the speed. The idea named the logs with an accelerometer. This record takes the
barometer's top speed, a reading the analyzer already has with a checked interval, and leaves
the accelerometer's to the backlog (decision 4).

Three things exist today.

- **The reading.** The analyzer reads a top speed from a barometer's heights: the steepest
  least-squares slope of the filtered track over 0.5 s between liftoff and apogee, with a 90%
  interval ([each reading][reading]; [M7.2][m7-2]). It is a vertical speed. It is withheld at
  227.7 m/s (747 ft/s) and above, Mach 0.8 in the coldest air its bounds allow, where a
  barometer's port may read the flow over the nose. On its two synthetic test sets the interval
  held the true speed on 260 of 286 readings and on 263 of 288 ([checked against][checked]).
- **A simulation read as the log is.** The [residuals report][resid] sets each of 7 public
  flights' logs against HPR Sim's flight, with the simulation's heights turned into what the
  log's altimeter would read ([comparing a flight][compare]; [M7.3a][m7-3a]). Its top vertical
  speed has a figure on 2 of the 7 and is withheld on 5. On the 2, HPR Sim's is 85.72 m/s
  against the log's 91.54 m/s (281.2 against 300.3 ft/s), 6.36% low, and 180.06 m/s against
  168.48 m/s (590.7 against 552.8 ft/s), 6.87% high. The logs' intervals are 85.39 to 96.58 m/s
  and 152.09 to 181.90 m/s, so both predictions are inside their readings' intervals, the
  first by 0.33 m/s. The table is unscored.
- **The fits from the boost.** The [collection-boost report][boost] fits the climb of each log
  it can cut after burnout. Over the calibration half's 12 fitted flights the motor's impulse
  comes out at 0.957 of its rated figure on average, over the held-out half's 9 at 0.934, and
  with the fit's pull toward 1 loosened at 0.936 on the calibration half's 12, below 1 on all
  12. The same report gives the share of HPR Sim's forward error made up to the cut: +8.93
  points of the calibration half's +8.92% mean error on those flights, and +14.32 of the
  held-out half's +15.73%. It says the split is of two simulations' errors, "not a measurement
  of the motor or the drag alone", and a barometer's boost can't tell less impulse from more
  mass ([why][identifiability]).

So HPR Sim's top speeds are expected to read high on these flights. By how much, no report
says. Nothing at all sets OpenRocket's top speed against a log: the fits are HPR Sim's, and
the oracle's run of the collection stores OpenRocket's top Mach number and no height track.

The collection holds few flights slow enough. The collection-boost report counts 83 flights in
the manifest, 11 left out by it, and 64 with a log chosen: a barometer's track that reads on
its own and gives an apogee. That report's finder of the boost's end cuts 26 of the 64, 14 in
the calibration half and 12 in the held-out half. It refuses 36 whose fitted climb speed
reaches 227.7 m/s and 2 as too sparse. So about 26 flights can be compared. The finder's fit is
not the analyzer's reading, so the analyzer may withhold a few more or a few fewer, and
[M2.18a][m2-18a] states its own count. Some of those it reads will be at the edge (decision 1)
and out of the scoreboard's cells.

Seven hazards shape the rule.

- **The reading is vertical and smoothed.** A rocket on a climb tilted 20° moves 6% faster along
  its path than it rises ([checked against][checked]), and a 0.5 s fit rounds a short peak. A
  simulator's printed top speed is neither vertical nor smoothed. So each prediction is read
  from its own height track by the reading's rule, and the printed figure is only shown.
- **A barometer reads the day's air.** A height worked out from pressure is off by about the
  day's offset from the standard atmosphere over its temperature, and the speed taken from it
  likewise. On synthetic days more than 10 K warmer than standard the true speed lay above the
  reading's interval on 15 of 57 and 17 of 69 readings ([the top speed on a hot day][i1061]). A
  prediction turned into what the same altimeter would read in the same air shares that offset,
  so it should cancel in the difference. The check below must show that it does, on the warm
  days and on the cold days apart, since the two cancel in a mean over both. Both programs'
  heights go through the same air, the day's ERA5 profile: the altimeter flew in the real air,
  whichever air a program flew.
- **The log has a port and the prediction has none.** A barometer reads through a hole in the
  airframe, and while the rocket accelerates the pressure at that hole is not the still air's.
  The reading's bound carries a term for it, 2% of the speed for each g of acceleration ([each
  reading][reading]). A simulation's heights read as a log's have no port, and neither they nor
  the [synthetic logs][synthetic] carry the lag of a vented bay. So part of a difference between
  a prediction and a log may be the instrument's. The check below measures the share of the
  synthetic logs' port error. Nothing measures a real logger's (decision 4).
- **The edge at the mark selects low readings.** A flight whose true top speed is just past
  227.7 m/s is read only when its reading came out low. On the synthetic sets, the two designs
  that mostly fly past the mark gave 17 top speeds, and 8 of them left the truth above the
  interval ([checked against][checked]). Against such a reading a right prediction looks high.
- **The climbs have been read.** The fits above have read up to 21 of these flights' boosts.
  The flights are held to sealed predictions; they are not blind, and decision 3 writes down
  what the fits lead one to expect.
- **Low is the flattering side.** A prediction below the flight's speed flatters a fin's margin.
- **The reading is coarse.** On the two public flights the interval runs about 5.5% to 9.7% of
  the reading either side of it, about the size of the error expected. One flight says little.
  The mean over the flights says more, so the errors come with the mean's own interval.

**Decision.**

1. **M2.18, the top speed against the logs, in two increments.** M2.18 is met when both are.
   - **M2.18a, the rule and the predictions.** *Done when:* a pull request of its own merges
     them, and computes no error.
     - **The reading.** The analyzer's top speed and its 90% interval, as they stand at this
       increment's merge, from the log the [collection-boost report][boost]'s rule chooses for
       the flight. No rule of the reading is changed for this comparison.
     - **What it refuses.** A flight with no log chosen, and a log whose top speed the analyzer
       withholds, under the cause the analyzer gives. No refusal is decided from a prediction
       or an error.
     - **The edge.** A flight is at the edge when its reading's interval reaches 227.7 m/s. It
       is compared, counted apart, and left out of the scoreboard's cells. The rule reads the
       log alone. An interval reaches several percent of its reading either side, so a reading
       some way under the mark is at the edge too. A test on a hand-built log whose interval
       reaches the mark shows its record marked at the edge.
     - **The predictions.** Each program's prediction is the top speed read from its own
       flight: the flight flown as the fixture report flies it, with nothing deployed, its
       heights turned into what the log's altimeter would read in the day's air, the flight's
       ERA5 profile for both programs, and those heights read by the analyzer's top-speed
       rule, as the [residuals report][resid] reads HPR Sim's today. HPR Sim's is the one at
       this increment's merge; OpenRocket 24.12's is from the oracle's run, and the change
       that stores its heights against time merges here. The 227.7 m/s mark is not applied to
       a prediction's reading: a simulation has no port. The rule fixes, beforehand, what a
       prediction's reading may take from the log: its altimeter's kind, its sample times and
       the size of its noise on the pad, at most. Noise drawn for a prediction comes from a
       seed its record holds. A test shows the prediction's reading unchanged when the log's
       heights from its liftoff on are replaced, the liftoff's time kept. Each program's
       printed top speed is recorded beside, shown and not scored. A prediction reads only the
       flight's plan, the fields [ADR-333][adr-333] lets a prediction read, the design file,
       the motor file and the day's ERA5 file.
     - **The error.** The prediction's reading less the log's, over the log's, and the same
       difference in m/s. A prediction is low when it is below the log's reading, and low is
       the flattering side.
     - **The synthetic check.** Before any record is written, the comparison is run on
       [synthetic logs][synthetic] with the flight that made each log as its prediction, so
       the true error is zero. The set has at least 300 logs that give a top speed and at
       least 50 at each of these levels: each logger family that gives a top speed; days more
       than 10 K warmer than the standard atmosphere, and days more than 10 K colder; climbs
       tilted 10° or more where the speed peaks; and flights at the edge. Each interval of a
       mean below is made by resampling logs. Four lines:
       - *Coverage.* Over the logs clear of the edge, as the generator makes them, the share
         whose reading's interval holds the prediction's reading isn't below 90% by a one-sided
         exact binomial test at the 5% level, and each level but the edge alone passes the same
         test, the warm days among them.
       - *Zero.* Over the logs clear of the edge, the mean error's 95% interval holds zero and
         reaches no further than 1 m/s (3.3 ft/s) either side of the mean; the set grows until
         it is that narrow. On each level but the edge alone the mean error's interval holds
         zero too, the warm days and the cold days among them, at 95% over those levels together
         (each at 1 − 0.05/k for k levels). The line is run on logs made without the generator's
         port error, where it must pass, and on logs made with it, where the mean error and its
         interval are reported as that port's lean. The flights at the edge get their mean error
         and its interval apart, as the size of the edge's lean.
       - *Sign.* A test pins which sign means low, on cases that include a prediction equal to
         its reading.
       - *Impulse from drag.* Against the same logs, predictions flown with 10% more impulse
         have a mean error whose 95% interval is above zero and above the interval of
         predictions flown with 10% less drag, the two not overlapping. A top speed sees
         little of the drag, so this line shows that the comparison answers to the motor. It
         tells no wrong comparison from a right one but a flipped sign.

       Three wrong comparisons each fail a line named for them. One that scores the
       simulator's printed top speed fails Zero on at least one level. One that reads the
       prediction in the standard atmosphere and not the day's air fails Zero on the warm days
       and on the cold days. One that flips the error's sign fails Sign and Impulse from drag.
       A comparison that pools the flights at the edge with the rest is run as well, its mean
       error shown beside the clear flights'. If the two intervals overlap, the record says
       this set doesn't show the edge rule needed, and the rule stays.
     - **The record.** For each flight in the manifest one record holds: its id; its plan; the
       SHA-256 fingerprint (a hash that changes if one byte does) of its design file, of its
       motor's file and of its ERA5 file; the commit that flew it; the log chosen; the reading
       with its interval, or the cause it is withheld; whether it is at the edge; each
       program's prediction and printed top speed, or the cause it has none; and its cause if
       it is left out. A flight that is refused or left out keeps its record. A record is
       never written over an older one. No plan field is changed for this comparison.
     - **The seal.** As [M2.15a][m2-15a]'s ([ADR-360][adr-360]): each record's SHA-256 merged
       in a list of its own, and a digest of the sorted ids beside it, both read at the merge
       base.
     - **The public flights.** Each of the 12 gets a record sealed the same way. The 7 flights
       the [residuals report][resid] compares are marked as not predicted first. So is any
       other flight a committed report lists a simulated speed or Mach number for beside its
       log's top speed, and the record names that report.
   - **M2.18b, the errors.** *Done when:*
     - The fixture report computes each error from the records [M2.18a][m2-18a] merged. The
       run stops, comparing nothing, when a sealed flight's record is missing, isn't on the
       list read at the merge base as [ADR-333][adr-333]'s is, doesn't match its hash, or is
       of another plan, design file, motor file or ERA5 file than the flight compared, as
       [M2.14][m2-14]'s run stops. A figure from the model as it then stands may be shown
       beside, marked as not the prediction.
     - The report gives, as aggregates, for each program over the flights that both fly and
       whose reading is clear of the edge:
       - the flights compared;
       - the mean absolute and the mean signed error, in percent of the reading and in m/s,
         each mean with a 95% interval made by resampling flights and by resampling designs
         ([ADR-279][adr-279]);
       - how many predictions are low and how many high, and the largest low error;
       - the median half-width of the readings' intervals;
       - how many readings have the prediction inside their interval, out of how many.
     - It gives, for each program, how many flights' sealed apogee error and top-speed error
       have the same sign, out of the flights compared, and the rank correlation of the two
       errors with a 95% interval.
     - It gives the same aggregates on the flights at the edge, apart, and on each half of the
       collection ([ADR-332][adr-332]), each beside the whole.
     - Every flight in the collection's manifest that isn't compared is counted by cause, so
       the compared and the not compared add up to the manifest.
     - The public flights get the same aggregates, those not predicted first marked.
     - The scoreboard gains `accuracy.top-speed`, the mean absolute error in percent of the
       reading, lower better, and `bias.top-speed`, the mean signed error, nearer zero better,
       each for HPR Sim and OpenRocket 24.12. Both rows give the count of flights, the median
       half-width of the readings' intervals and the speed the rows stop at. The bias row says
       that a low prediction flatters a fin's margin and that the speed scored is vertical. A
       test shows a flight marked at the edge left out of both rows' cells.
     - The report prints, beside the rows' figures, the port's lean [M2.18a][m2-18a] measured
       on synthetic logs, and says that no real logger's is known.
     - The scoreboard's check holds HPR Sim's two cells by the calibration half's figures, as
       it holds `accuracy.collection` ([ADR-332][adr-332]); OpenRocket's are shown, not held.
     - The report sets decision 3's predictions beside what was measured, each marked held or
       not.
     - [The guide to trusting a simulation][trust], [the accuracy page][accuracy] and the
       [flutter page][flutter] state the measured errors, the largest low one, how many
       flights they rest on, how wide the readings' intervals are and what the figures leave
       out.
2. **Twelfth in the queue,** after [M2.17][m2-17] and before [M2.3d4][m2-3d4], a stage's
   override that adds to its parts. It needs no reading the milestones ahead of it add. It
   follows them because reviews add their promotions in the order made.
3. **The prediction, written before any error.** By the calibration half's fits above, a log's
   boost shows 0.936 to 0.957 of the motor's rated impulse at the mass in the files, and a
   forward flight flies the rated impulse. So, on the calibration half's flights compared:
   - each program's mean signed error is above zero;
   - HPR Sim's is between +3% and +10%;
   - each program has more predictions high than low;
   - for each program, of the flights whose apogee error is above zero, more than half have a
     top-speed error above zero.

   The range is this record's judgment on a short sum, not a fit: 1 over 0.957 is 1.045 and 1
   over 0.936 is 1.068, and the motor's share of a top speed is somewhat more than the whole,
   since gravity and drag take from it. The lower end sits under both for the log's port,
   which can make a log read fast. OpenRocket's lines are a guess from its apogees, which run
   high as HPR Sim's do: no fit of its flights exists.
4. **What the rows can't say.** They are a vertical speed's, on flights read below 227.7 m/s.
   They say nothing of the flights the reading withholds, 36 of the 64 chosen logs by the boost
   finder's count, where a fin's flutter matters most; a reading of those needs the
   accelerometer logs, and is in [the backlog][ideas]. They don't score the airspeed along a
   tilted path, or the simulator's printed figure. The log's reading carries its port's error
   and its bay's lag and the prediction's carries neither, so part of `bias.top-speed` may be
   the instrument's and not the simulator's; the synthetic check sizes that for the generator's
   port, and nothing sizes it for a real logger. A top speed's error has more than one cause:
   the motor's impulse, the mass, the boost's drag, the rail's angle and the day's air each move
   it, and this record claims no diagnosis from it beyond the counts above. A prediction inside
   its reading's interval is not shown right: the interval reaches several percent either side
   of the reading.
5. **Nothing else moves.** No tolerance changes, this record adds no check today (M2.18b's rows
   are held only once it lands), no queued milestone's *done when* is changed and the
   analyzer's reading is not changed.
6. **The release estimates, made again.** By [the estimates' method][estimates], on this day's
   queue and at 12.3 merged increments a week (51 in the 29 days from October 30 to November
   27), the padded dates are December 11, 2026 for release 0.2, June 7, 2027 for 0.3, September
   13, 2027 for 0.4, December 3, 2027 for 0.5 and May 14, 2028 for 1.0. [The plan][plan] posts
   each as the end of its month, so 0.2 stands at the end of December 2026 and the other four
   each move a month later: 0.3 to the end of June 2027, 0.4 to the end of September 2027, 0.5
   to the end of December 2027 and 1.0 to the end of May 2028. Two things moved them later. The pace
   fell from 13.5 a week to 12.3. And M2.18, sized at 2 to 5 increments as each of the six
   measurements before it is, ahead of 0.3 in a stretch whose time is tripled, adds about 0.85
   week to every release from 0.3 on. Without M2.18 the same arithmetic gives June 1, 2027,
   September 7, 2027, November 27, 2027 and May 8, 2028: three of the four move on the pace
   alone, and 0.5 moves with M2.18. At the earlier pace of 13.5 a week, with M2.18 in, it gives
   May 21, 2027, August 18, 2027, October 31, 2027 and March 27, 2028, none later than the month
   posted before.

**Consequences.**

- How fast each program says a rocket flies gets a real-flight row, with a cell for each program
  and the flattering side stated.
- When it lands, the sign count says, for each program, whether a high apogee was already a high
  top speed. If OpenRocket's top speeds run high as HPR Sim's are expected to, part of the bias
  the two share is already there by burnout, where both fly the same design file and the same
  motor, each from its own copy of the thrust curve. The rows don't say whether the motor, the
  mass or the boost's drag makes it, nor that the coast adds none.
- The rows rest on about 26 flights or fewer, all read below 227.7 m/s, with readings' intervals
  several percent either side. They are honest only with the count, the readings' width and the
  speed they stop at beside them, so [M2.18b][m2-18b]'s *done when* asks for all three.
- The queue grows by one entry ahead of release 0.3, the seventh such measurement not yet
  started. Four release estimates move a month later (decision 6).
- The review's new ideas are in [the backlog][ideas], under its date.

**How it was checked.** The two mean errors are [the scoreboard][score]'s `bias.collection`
cells. That `hpr sim` prints a top speed and a top Mach number is the readout's line in
`hpr-cli`'s `sim_text.rs`; that the top speed is over the ground and max q on the airspeed is
the metrics page's table of peaks; that the flutter margin is the flutter speed over the
flight's speed at its highest dynamic pressure is the [flutter page][flutter]'s. The reading's
rule, its mark, its port term (0.02 v a₁/g) and its two test sets' counts are [the readings
page][reading]'s rows for the top speed; the 8 of 17, the 6% on a 20° climb and the warm days'
15 of 57 and 17 of 69 are the same page's. That the synthetic logs leave out a bay's vent lag is
[their page][synthetic]'s. The stop rule's words are [ADR-352's][adr-352] for M2.14b. The public
flights' figures are the "top vertical speed (m/s)" rows of the [residuals report][resid]: 91.54
logged with 85.39 to 96.58 against 85.72 simulated, and 168.48 with 152.09 to 181.90 against
180.06; the other five rows read withheld. 5.82 over 91.54 is 6.36% and 11.58 over 168.48 is
6.87%; the interval's ends are 6.15 and 5.04 m/s from 91.54 (6.7% and
5.5%) and 16.39 and 13.42 m/s from 168.48 (9.7% and 8.0%). The fits' impulse scales, the share
made up to the cut, the quoted words and the counts 83, 11, 64, 36, 2 and 26 (14 and 12) are
the [collection-boost report][boost]'s; 21 is its 12 and 9 flights predicted. The oracle's
`fixture_flights.py` stores `max_mach`, the largest altitude and its time, and no track. The
fixture report's JSON holds no top speed beside a log's, and the scoreboard no
`accuracy.top-speed` row, so both
*done when*s fail today. Decision 6's 0.85 week is 3.5 increments at 12.3 a week, tripled. The
estimates' arithmetic is in [the estimates' note][estimates], with the command that counts the
51 merges. `cargo test -p xtask` checks that the queue's ids are open in the roadmap.
