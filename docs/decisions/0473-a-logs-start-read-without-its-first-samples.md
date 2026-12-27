# ADR-473: A log's start, read with its first samples and without them (2026-12-22)

- **Status:** accepted; amends [ADR-281][adr-281] §2 and §3 (the pad); closes [#773][i773] and [#1103][i1103], whose warnings [ADR-417][adr-417] had printed; the library loses one field and two variants, and gains `pad_bound_m` and `unfitted_s`
- **Summary:** a flight log's pad is placed with its first three samples and without them, so one or two bad ones no longer put a reading outside its bound on the invented flights swept; the pad's error counts the noise at both ends of a short stay, and enters every bound it moves

[adr-281]: 0281-readings-on-every-logger.md
[adr-417]: 0417-m10-2b11-the-height-tracks-readings-warnings.md
[adr-457]: 0457-a-gap-in-a-flight-log-goes-in-the-bound.md
[adr-461]: 0461-a-stopped-sensor-and-a-slowing-log.md
[adr-463]: 0463-an-rrc3s-pad-lies-below-its-files-first-row.md
[page]: ../physics/log-readings.md#a-logs-first-samples
[pad]: ../physics/log-readings.md#the-pad-and-the-climb
[i773]: https://github.com/nrdptel/fusionspace-eridanus/issues/773
[i1103]: https://github.com/nrdptel/fusionspace-eridanus/issues/1103
[i1073]: https://github.com/nrdptel/fusionspace-eridanus/issues/1073
[resid]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md
[i2221]: https://github.com/nrdptel/fusionspace-eridanus/issues/2221

**Context.** Every height read off a log is measured from its pad, and the pad is the log's first
stretch at one level. Two things could move it with nothing but a warning to say so.

- **Bad first samples ([#1103][i1103]).** A logger's first sample or two can be bad. The readings took
  out those far above the samples after them, but not one the climb itself reaches, nor one far
  below. An apogee measured from such a pair reads low, the flattering side for a waiver.
- **The pad's own noise ([#773][i773]).** [ADR-281][adr-281] sizes the climb off the pad to leave
  room for the 2 m (6.6 ft) allowance and a step at each end of the pad. The inequality that says
  how far up the rocket may already be left room for half of that. A pad that drifts within the
  allowance could put liftoff outside its bound. On a word's zero, the first sample's own noise
  wasn't counted at all.

How often, measured on release 0.2.1's readings: five invented flights to between 86 and 1,214 m (282
and 3,983 ft), logged at six rates from 20 samples a second to 0.5, with one or two of the first
three samples set to each of 601 heights from −1,000 to 800 m (−3,281 to 2,625 ft). That is 108,180
logs for each start of the log, on the logger's own zero:

| The log starts | apogee outside its bound | top speed | landing | liftoff |
|---|---|---|---|---|
| at liftoff | 1,150 low, 5,596 high, by up to 11.8 bounds | 698 high, up to 2.7 | 1,068 early, up to 9.4 | 24 late, up to 1.3 |
| 5 s before | 2 low, 4,646 high, up to 11.8 | none | none | 3,355 early, up to 3.2 |

The same flights with no bad sample all held.

**Decision.**

1. **At most two of a log's first three samples are bad.** That is HPR Sim's choice, and it was the
   sweep's before this. The start is placed twice: with those three, less any that stand far above
   the samples after them, as before; and without all three, which holds no bad one.
   - *The pad stands without them.* Where both place it alike, within half the rise, the log is read
     whole, on the larger of the two errors. Where they differ, the log is read without the three. The first
     start stands where it is a level of the track's own: where all three stand off the later level
     within the rise of each other, as one at least is good, or where the track rests at that level again
     and it is below the later one, or reached faster than a rocket at 100 g could climb there.
     It stands too where a climb takes all three off the later level by no more than its error.
     Where all three are off it and none of that holds, one at least is good and the pad has moved: the farthest of
     those a zero bears out, within 19.9 m (65 ft), goes in the pad's error, or with no zero the farthest of the three. Where a zero
     bears out none, every reading is withheld (`short_pad`). A pad further than that from the logger's own zero, with one of the
     three on that zero, has the gap to that one in its error too, as either may be right.
   - *A sensor that stuck in the climb* makes a level as well, after three good samples that look like bad ones: an invented 588 m
     (1,929 ft) flight would read 298 m (978 ft). So the three are left out only where the level can be a pad. On the logger's own
     zero, it or one of the three must stand within 19.9 m (65 ft) of the zero. With no zero, it isn't where the three
     climb to it and the track then reaches its top no later than a rocket climbing there could. Every reading is then withheld
     (`short_pad`). Nearer a zero, the same two signs put the gap to the zero in the pad's error, and the rest at the level still counts as a stuck sensor's. So does
     a level further than that above the logger's own zero with one of the three by the zero, as no zero drifts so far. A track that jumps off a level
     further than 19.9 m (65 ft) from the logger's own zero, as [ADR-461][adr-461] tells a held height, is withheld too. So is a log whose
     three samples stand on the level but, read with them, holds no pad.
   - *The pad rests on them.* What is left places the pad roughly: at the logger's own zero; at a
     word's zero, give or take its error; or, with no zero, as decision 5 has it. The pad's error
     takes in the farthest of those. The logger's own zero within half the rise bears the samples
     out, and nothing widens. Further from it than 19.9 m (65 ft), the most a zero may stand from
     its pad, every reading is withheld (`short_pad`). A pad read from that zero has in its error any of the three that stands
     below it, by up to 19.9 m (65 ft), as no climb takes a rocket down; where the track never comes back so low it may be in the climb already, and
     the whole of that goes in. One that has climbed to the zero by then shows no gap. The checks for a climb the log doesn't hold, which ask for half the
     apogee's bound, take no more of what the first samples add to it than half the rise, or a word's zero's 19.9 m (65 ft), or a wide error would hide a stuck sensor. Where the pad they give stands more than the rise above the zero, or above what the rest of the log
     allows, with one of them below it, and the track climbs to it and stays there, every reading is withheld too: the sensor may have stuck there.
   - *The track rests again at the level of one of the three, off the pad read,* as after a dip that the bad samples hide the
     start of. Either level may be the pad, so the gap between them goes in the pad's error, and liftoff's bound reaches the last
     rest at either. But a bad sample can also stand at the very height a sensor sticks at in the climb. So a long stay there is
     still a stuck sensor's ([ADR-461][adr-461]), and hides the top, unless the level stands within half the rise of the log's zero and the
     track jumps there faster than a rocket at 100 g could climb. Whether the sensor stuck is asked without the first samples too, and
     a stay that either answer finds counts.
     Taken for a level of the pad on one bad sample, it had an invented 588 m (1,929 ft) flight read 119 m (389 ft). Two bad ones
     there had the pad read from it, and a flight as high read 488 m (1,601 ft). On a pad too short to stand without the three, they hid the stay
     too, and it read 283 m (928 ft). Two cases still read low: a
     sensor that fails on the pad at the height of two bad samples and reads on after the top, and one that sticks just at the zero over
     a pad that lies more than half the rise below it.
   - *The climb, or the top's median window, rests on them,* or the top without them isn't the same one: next to a
     long gap the filter's line reaches past the median's window. Every reading is withheld (`no_climb`, `too_short`).
     How high the rocket may have gone in a gap beside the top, or while its sensor stayed at one height ([ADR-461][adr-461]),
     is asked without them too, and the higher answer is taken.
   - *Liftoff rests on them,* as only they are within the pad's allowance. Liftoff is withheld (`short_pad`, or `track_gap` beside a long gap). Where it
     reads elsewhere without them, its bound and its interval hold both. In the median's first windows, which are cut short and
     lean to the climb, a sample counts as on the pad where it and each before it stand no higher than the allowance as logged.
     The smoother still starts from those samples, as it did before. It already assumes a pad on such a log and sets
     its bad first samples aside. Without that, 3 of the 200 flights in the synthetic tuning set, written from launch, weren't smoothed.
2. **The top speed is read again without them** where its fits can hold them. Its bound takes in the
   second reading's, and it is withheld where the two lie further apart than that.
3. **The pad's noise is budgeted at both ends, and the filter's cut windows are counted.** The stay
   hides a climb of up to $\tfrac32 r$, not $r$, with $r$ the rise: $r/2$ for the band it stays in and
   $r/2$ for the noise at each of its two ends. It is seen through the running median, whose first windows the
   log's start cuts short, so it shows less of the climb than its samples span. The rocket climbs
   through what is shown, $t'$, at $\tfrac32 r/t'$ at most, on the mean. Where the first window holds
   an even count, its median is the mean of two heights $d$ apart in time, which hides $A d^2/8$ more
   of a climb at $A$, so that is added. So is what the line read next to a long gap ([ADR-457][adr-457]) hides, where
   the stay ends at one.
4. **The pad's error is how high the stay's median may stand,** not how far up the first sample may
   be. The pad is the median of the stay, which the climb inside a short stay lifts. The error is
   the climb's height at the stay's middle sample, and $r/2$ of noise more. For a stay of 1.56 s or longer,
   at the least rise, it is 0, as half the samples or more are then the pad's. On a zero the logger set on
   the pad it is no more than the samples stand from that zero, as a short pad is read from the zero with no error.
5. **With no zero, a rough pad is still a pad.** A pressure or an altitude above sea level has only
   its samples to place the pad by. [ADR-281][adr-281] withheld every reading where the rocket could
   be 2 m (6.6 ft) up. With decisions 1 and 3 that would have withheld 37 of the 589 apogees the
   sample logs gave then, 33 of them from the 57 Raven `.FIPa` records, whose pads hold 0.3 to 0.5 s. So
   the pad's error goes in the bounds instead. The readings are withheld only where it is more than
   the rest of the apogee's bound, the test [ADR-457][adr-457] puts to a gap. The gap between two
   levels the track rests at before the climb isn't counted there: it stays in the bound, as before.
6. **A coast is no pad.** A log that starts near the top of the flight holds a level stretch too, and
   on a logger's own zero the readings took it for the pad: from 1.1 s before a 500 m (1,640 ft) top they read
   an apogee of 3 m (10 ft). On every track, the top must now stand higher above the stay than a coast through it
   could climb. A stay longer than a coast spends about its top can't hold that top, so a pad of 2.4 s or more, in steps of a foot, is kept
   before a hop of 6 m (20 ft). Where the top stands no higher, the heights are read from the logger's zero, and with none
   they are withheld. The top
   speed of a log that holds no pad must rise to its peak by more than the noise of three fits, over fits that
   reach no median the log's start cuts short.
7. **Liftoff's bound holds the pad's noise at both ends, and a pad that drifted.** It allowed for the
   climb out of the allowance above the pad and below. The pad's own level may stand as high again by its
   noise, so it now allows for that too: 0.14 s more at the least rise. Liftoff is the last sample within 2 m (6.6 ft) of the
   pad's level. A long pad can leave that reach while the rocket still sits on it: at the 0.015 m/s
   (0.05 ft/s) the readings allow for, one of 210 s read liftoff 10 s early against a bound of 0.84 s. So the
   bound reaches the last sample within the rise and that drift, wherever that is past the bound of a pad that holds still.
   A fast rocket climbs out of a long pad's drift in a second, so a climb too quick for 2 g is no sign that it left earlier.
   Where a logger held the pad's height into the climb, the bound and the interval still reach back by the longest climb there, as [ADR-461][adr-461] set.
8. **What the pad's error reaches.** `Readings::pad_bound_m` holds it. The 90% intervals were fitted
   on flights without one. So each takes its shares of the rest of the bound and holds the pad's part whole, each
   way: the readings' own, those corrected for the day's air and the offset between two logs. The
   flight time states none where liftoff doesn't. The 0.14 s of decision 7 stays out of the intervals, as no
   synthetic logger's noise calls for it (`Liftoff::unfitted_s`), so their shares don't change. What the median may lose at the top of a log that slows ([ADR-461][adr-461]) is
   held whole above the height corrected for the day's air the same way. The smoother's height takes the error as an even spread. The fit
   doesn't carry it, so it takes no pad the samples place further off than 19.9 m. An RRC3's pad, placed by its maker's
   rule, it still takes, as [ADR-463][adr-463] decided ([#2221][i2221]). The limit refuses a log whose two rest levels stand
   further apart, as after a carry down to the pad, which it used to take. A pad the readings refuse is given to
   nothing else: `pad_altitude_m` is `None` with them, and so are the day's air over it and its height above sea level.
9. **A word's zero takes in the first sample's noise.** Its error is
   $\max(|s|, c - s) + 3$ m, and no more than 19.9 m, for a first sample $s$ above the zero after a
   climb of up to $c$.
10. **A dip in the pad.** Between two rests at one level the track may dip for longer than it rests. The pad is then
   the rests' level, not the median of the whole stretch, which read a 104.2 m (342 ft) apogee for a true 85.6 m (281 ft), past its 10.7 m
   (35 ft) bound in the second model below. The climb is searched from as far above the pad as a dip is deep, so the top speed must be seen to rise to its
   peak there, as on a log with no pad. The rise is from the slowest fit there, and from the first where the log holds no pad. Landing's
   mark is raised by such a dip no further than the rise: a dip of hundreds of meters had it read before the main opened, 36 s early on a 13 s bound.
11. **Both warnings go.** `ReadingsIssue::PadNoise`, `ReadingsIssue::FirstSamples` and
   `Readings::pad_noise_half_budgeted` are removed, since nothing is left for them to say. A comparison
   or a fit saved with either still loads, without them.

**Checked.**

- **The invented flights above** (`crates/hpr-flightdata/tests/log_start.rs`): the same rockets, rates and bad samples, with the
  bad ones every 17 to 29 m (56 to 95 ft) and noise of its own for each case, from a zero of the logger's, a word's and none.
  Every reading must hold its bound or be withheld with a reason. A coarser sweep does the same at 50 to 500 samples a second. The
  same rockets on logs that start anywhere from liftoff to the top, and three rockets on pads of 10 s to five minutes that drift, one of them
  on pads of half an hour and an hour.
- **The stay's error** against the climb it can hide, sample by sample and through the filter, at six rates and three rises.
  The inequality before this one fails the same test.
- **A second model of the readings,** a port to Python that follows these rules by hand, searched for logs that break a
  bound. Each kind it found is now a rule above or a limit on the page. One was a rule of this record's first
  draft, that all three samples off the later level are the track's own. With no zero, two bad ones and a good one in the climb passed for a
  level, and an apogee read 1,588 m (5,210 ft) for a true 588 m (1,929 ft).
- **The sample logs,** counted before and after, below.

**Rejected.**

- **The $\tfrac32 r$ alone, as [#773][i773] suggests.** On invented climbs with noise of ±2 m that
  drifts within the stay, liftoff still missed its bound by up to 1.27 times at 100 samples a
  second. The bound took the first sample's height for the median's, and left out the noise a short
  stay can't average.
- **Reading every log without its first three samples.** On a log from launch at 2.5 samples a
  second they are the first 0.8 s of the climb and the logger's own zero, so a good log would lose
  its pad to answer for a rare bad one.
- **Taking bad samples out by how they look.** That is the rule this one stands behind. A pair at a
  height the climb is about to pass looks just like a pad there.
- **A warning alone.** It printed on every apogee, good or bad, and moved no bound.
- **Withholding every short pad with no zero,** as decision 5 says.
- **Counting the samples' whole span as the stay.** At 10 samples a second with 1.7 m (5.6 ft) of noise, a
  log with no zero from 2.3 s after liftoff read a 362 m (1,188 ft) apogee 57.5 m (189 ft) low, against a
  50.0 m (164 ft) bound.
- **More than two bad samples, or a bad one after the third.** Nothing in the sample logs shows
  either. The page lists it as a limit.

**Consequences.**

- **On the sample logs' 1,058 records,** 582 give an apogee where 574 did
  ([the survey](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/log-import.md#readings)).
  Logs with no zero and a rough pad give more: 11 of the 14 AltOS EEPROM files where 5 did, all 3 console captures and
  all 3 OpenDocument sheets where none did. Raven `.FIPa` records give 32 of 57 where 36 did.
- **Liftoff is given from 507 where 520 did,** and with it the flight time from 372, not 383. The loss is mostly loggers
  that write from launch, whose first samples alone stand at the pad's level: PerfectFlite's `.pf2` 151, not 163, and `.pfa` 3,
  not 9.
- **The top speed is given from 321, not 346.** A `.pfa` record that starts in the climb no longer passes for one that
  shows its fastest: 3 give one, not 19. Raven `.FIPa` records give 17, not 26: `transonic` now withholds 15 of them, not 10.
- **The smoother takes 595 records, not 560.** A log written from launch gives it a liftoff to start from more often, off its first
  samples as logged: 23 of the Eggtimer CSV's 44, where 10 did. Its apogee lies past the reading's bound on 31 records, where it did on
  26 ([#1073][i1073]).
- **`hpr compare` refuses a log whose liftoff is withheld,** as it has nothing to line the clocks up by. One public flight is
  lost to it: Cavour's telemetry starts at launch, 0, 1, 3 and 6 m up on its first four rows. The [residuals report][resid] now names it
  with the reason and gives the other six. Its apogee is still in the real-flights report and the benchmark, as neither reads its liftoff
  this way.
- **The smoothed track of two public logs moves.** Genesis's smoothed apogee was 3,360 m (11,024 ft), 445 m (1,460 ft) off its reading, and is
  now 2,910 m (9,549 ft), within the bound. Lince's was wrong before and still is: 10,205 m (33,480 ft), now 5,776 m (18,950 ft), for a reading
  of 3,587 m (11,767 ft) ([#1073][i1073]). The residuals report now says not to go by its speeds.
- **The private collection's halves keep their flights.** 66 of its logs give an apogee on a barometer's track where 64 did, and 25 are cut
  as before. The apogee from the boost still errs by 3.22% on the calibration half and 3.53% on the held-out one.
- **Slow logs with no zero lose the most.** Of the tuning set's 171 flights written as a pressure alone, 32 to 38 are now withheld whole
  at one sample a second, and 111 to 116 at one every 2 s, as `short_pad`, where none was. Three of their samples are 3 to 6 s of the pad.
  With a zero they keep their apogee.
- **Liftoff's bound grows by 0.14 s or a little more on most logs,** and the flight time's with it. The 90% intervals don't move.
- **A short pad costs more.** The guide's invented workbook, at 5 samples a second, reads liftoff 1.2 s after its start. Its
  pad's error is 5.4 m (18 ft) once its first three samples are set aside, where it had none, so its 547.8 m (1,797 ft)
  apogee is held within 48.5 m (159 ft), not 43.1 m (142 ft).
