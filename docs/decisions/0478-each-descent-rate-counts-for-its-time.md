# ADR-478: Each descent rate counts for the time it stands for, and a slow log's clock is held to the flight (2026-12-25)

- **Status:** accepted; changes the drogue's rule of [ADR-366][adr-366], the clock's of [ADR-457][adr-457] and the stuck sensor's of [ADR-461][adr-461]; its decision 5 is changed by [ADR-485][adr-485]
- **Summary:** A drogue and a main could read as one canopy where the logger slowed after the top or the main opened slowly, a clock's jump could pass for flight in a slow log, and a sensor that stuck and let go just before the top read the apogee low. The canopies' rates now count by time, not by sample. A main seen to open slowly is followed back to where the drogue let go. In a slow log a gap is crossed at the mean of the speeds beside it, not the slower. A sensor seen still catching up at the top counts as stuck to there.

[adr-366]: 0366-the-mains-opening-at-the-likeliest-split.md
[adr-374]: 0374-the-mains-opening-bound-holds-the-split-and-the-walk.md
[adr-457]: 0457-a-gap-in-a-flight-log-goes-in-the-bound.md
[adr-461]: 0461-a-stopped-sensor-and-a-slowing-log.md
[adr-485]: 0485-a-sensor-that-falls-behind-in-the-climb.md
[page]: ../physics/log-readings.md

**Context.** Three faults in shipped readings, each on a flight log that looks whole:

- **#2196.** HPR Sim tells a drogue from a main by medians of the descent's rate. They counted samples. Many altimeters
  log fast on the way up and slowly on the way down, so the slow first second of a fall can hold more samples than all of
  the drogue's leg. On an invented flight a main read 14.0 m/s within 1.2 (45.9 ft/s within 3.9) for a true 7.5 (24.6 ft/s), as
  one canopy. A main that opens slowly does the same: its rate hangs near the mark, 1.6 times the main's rate, and the
  two seconds before the opening found aren't fast.
- **#2197.** A clock that jumps with no samples lost leaves an interval longer than the rest. HPR Sim asks how long the
  height between its ends takes to cover, at the slower of the speeds either side. Near the top the slower is next to
  nothing, so that height explained any time at all.
- **A sensor that lets go** ([#2251](https://github.com/nrdptel/fusionspace-eridanus/issues/2251)). Where a barometer sticks in the climb, HPR Sim works out how
  high the rocket may have gone meanwhile from the first height after it. A sensor that lets go still has to catch up. If it
  meets the rocket on its way down, the track's top is that meeting. An invented 1,213.7 m (3,982 ft) flight read 1,105.5 m within 83.7
  (3,627 ft within 275).

**Decision.**

1. **Each rate counts for the time it stands for,** half the interval either side of it, in the log's usual intervals: in
   the running median, the split, the drogue's median, the two seconds before the opening and the main's rate. A gap counts
   as one interval, as nothing in it was seen. In a log at one rate every weight is 1, and nothing changes.
2. **Where a second holds fewer than five samples, a rate is fitted over the two samples either side,** up to 10 s, the
   longest a rate is fitted over in any log. Before, a stretch at 2 samples a second had no rates at all. A main's own rate near the
   ground still needs the usual fit, so a log that is slow throughout stays withheld (`sampled_too_slowly`).
3. **A main that opens slowly is followed back.** If the descent isn't fast up to the opening found, a drogue is looked for
   further back: the last place where the rate falls below the mark, was above it for most of the two seconds before, or of the fit where that is longer,
   and was above it on median since the top. The fall up to there must also be more than 1.4 times as fast as the main's leg: on a real log one
   canopy landed slower than it fell, and passed the rest. From there, or from the opening, the drogue's leg then ends where the rate last stood nearer the
   drogue's than the mark, if that is longer before than a fit and a median can blur. The main's leg still starts at the
   opening found. The opening's bound reaches back over the time between, and its height is a floor. A log can't tell this
   from a drogue that comes out late after a faster fall, so the drogue's bound holds its rate to the opening found too.
4. **In a slow log the height in a gap is crossed at the mean of the speeds beside it,** or at the faster where the fall slows, as
   the canopy may have opened anywhere in it. Slow is an interval over 0.45 s, under about 2.2 samples a second. There a jump's gap
   holds an interval's flight too, and near the top the speed changes by much of itself in one. The heights as logged are asked
   as well as the filtered ones, as the line drawn beside a gap spans seconds there. The mean on its own is pinned by one worked gap. A faster log keeps the slower speed. Drag
   slows a coast sooner than gravity does later, so the mean is faster than the rocket was, and with samples lost in a fast log
   it would cost a sound time to the top.
5. **A sensor still catching up at the top counts as stuck to there.** After a stay the track is asked whether it climbs into its top
   as a coast can. Over its last second, or its last 2.5 intervals in a slow log, a coast takes no less than 0.6 of the time one without drag does, as ADR-461 has it.
   And at any time `t` before its top, since the track last sped up as a motor makes it, a coast is `g t²/2` or more under it, of which 0.9 is asked, as
   a chord can't show just when a motor stopped. A stay is now looked for wherever the track climbs on by a step and 1 m, not
   only where one sample does, as a fast log's seldom do. Twice the noise and a step, and half an interval, are
   left as room in both. One stop is found again from each height the track climbs past, so every stay that shares samples with the last is taken to the top.
   The climb is asked twice: whole, and again from each fall of more than twice the noise and a step, which ends a stay as a climb does. Asked only whole, the climb missed a sensor stuck below a height where the pad had stood. When it was asked only from each fall, a dip split one stop in two, and the later part had no climb left to say how high the rocket went.
   The top speed is read with the stays the first check finds. It stands only as far as a stricter reading bears it out: one that leaves out the second check's stays too, and takes the climb from where the track leaves the pad's level as followed in 6.
   Joining both checks' stays for one reading was tried. A short stay inside a longer one then hid part of it, and a sensor's own jump was read as the top speed. Overlapping stays now count as one.
   A fall beside a stay counts against the top speed too, as a sensor that only stops reads no fall. These rules can withhold a sound top speed where a sensor stuck.
6. **The pad's level is followed as it drifts.** A stay is looked for from where the track last stood at the pad's level, within
   its noise. A barometer on the pad for hours drifts past that, and its rest there then counted as a sensor stuck in the climb. Looking for
   stays wherever the track climbs on, as in 5, made that likelier: one sound sample log lost its apogee. The median of each 10 s is now followed from the
   log's start, by one rule: the level falls with the track at once, and rises by no more than a step and 1 m (3.3 ft) from one to the next. After a larger rise the level stays, and the track is followed on from there apart, by the same rule. It counts as the pad's once that has lasted over 20 minutes, longer than HPR Sim takes any
   flight to last. Only time with samples in it counts towards the 20 minutes. Otherwise a clock's jump could make a stuck sensor's short stay look that long, and it would pass for the pad's level. Following every jump was tried, and so was telling the climb's own jump from the pad's by its time and direction. Each hid a stuck sensor. The sound sample log reads as it did, and two others give an apogee they were denied before.

**What it gives.** On invented flights kept apart from those the rules were set on, 60,636 in all
([the counts][page]), no flight went from two canopies to one. Of 6,836 whose logger slows after the top, 582 read as
one canopy before and none does now. Of 6,839 whose logger slows for a stretch, 713 did and 117 do. A clock's one jump put a time to the top, a
flight time or a mean descent past its bound 44 times in 8,920 logs before, and never now. The 7,127 flights at one rate throughout, whose
mains open at once, read as they did. Where the main hangs near the mark, the drogue's rate is still past its bound on 235 of 6,160, and the opening's time on
3,756. No flight kept apart has a drifting pad or a stuck sensor: those two rules are checked on the flights they were set on.

**What it leaves out.**

- **A pad that jumps up soon before the flight, or falls and comes back.** Where it moves up by more than a step and 1 m (3.3 ft) in 10 s and then rests for less than 20 minutes, the level isn't followed there. Its rest can then
  withhold a sound apogee, and the top speed with it. After a fall, that includes some that were given before. Liftoff still reads early on a long drift ([#2248](https://github.com/nrdptel/fusionspace-eridanus/issues/2248)).
- **A main that opens just before landing, in a log slowed to a sample every second or two.** The log holds too little of it, and
  the descent can still read as one canopy, its main's rate too fast. It did before too.
- **A main that hangs above the mark for most of a short drogue's leg.** It counts with the drogue. The drogue's rate reads low
  and the opening late, both past their bounds.
- **A weak second motor.** The climb all but stops, then goes on too slowly for a coast, and a sound apogee is withheld.
- **A sensor stuck near the pad.** Within about 6 m (20 ft) and two steps of the pad it can't be told from the pad and its noise. Nor can one that sticks higher, then reads back down to within that distance of the pad before it lets go. The apogee can then read low past its bound, with no
  note, and the top speed can be far off. Where the pad's level is followed, that is asked from where it drifted to. If it falls in the last few seconds before liftoff, the level followed can still be the old one.
- **A sensor that catches up slowly** ([#2265](https://github.com/nrdptel/fusionspace-eridanus/issues/2265)). After a stay that is told, a steady catch-up can pass for a coast at up to about 20 m/s
  (66 ft/s) at 20 samples a second or more, and at faster speeds in slower logs. At one sample a second that is 80 m/s (262 ft/s). After a stay of about a second or less none is asked, and
  any that meets the rocket on its way down can. One that slows as it nears comes into the top as smoothly as a coast. The apogee then
  reads low, past its bound, with no note ([the measured limits][page]). [ADR-485][adr-485]
  since tells most of the steady ones.
- **A canopy's filling time** ([#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779)). The opening's bound still holds
  only the time an open canopy takes to slow the fall, but where the rate hangs near the mark.

**Alternatives considered.**

- **Keep the running median to rates within 1.5 s (tried in #2193).** Where a logger slows for a stretch, samples there have no
  rate, and two flights that read right came out as one canopy. Both are tests now.
- **Resample the track to an even rate first.** It makes up heights between samples, which the fits then trust as much as real
  ones. The bounds' shares were fitted on logs as sampled.
- **Withhold every descent whose logger changes its rate.** Many do. It would lose good readings to be rid of a few
  bad ones.
