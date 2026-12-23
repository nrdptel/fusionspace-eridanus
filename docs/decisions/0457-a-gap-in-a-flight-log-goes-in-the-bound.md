# ADR-457: A gap in a flight log goes in the bound, or withholds the reading (2026-12-22)

- **Status:** accepted; adds two reasons a reading is withheld for; changes no reading of a log with no gap, but in four cases: a landing on ground well above the pad, a canopy's rate that took in time at rest on such ground, a log whose sample rate changes, and a charge's jolt by the top
- **Summary:** `hpr analyze` read a log with lost samples as if it held them all. With 20 s lost across the top, an apogee read 146 m (480 ft) low within a bound of 98 m (323 ft), and nothing said so. What a gap could have moved a reading by now goes in its bound, and withholds it where that is more than the bound. A landing on ground well above the pad, which read late, is withheld too.

[gap]: ../physics/log-readings.md#a-gap-in-the-heights
[method]: ../physics/log-readings.md#the-method
[adr-280]: 0280-m7-2-in-seven-the-synthetic-flights-first.md

**Context.** Each reading of a flight log states a bound its error stays within. The bounds were
checked on invented flights that hold every sample ([ADR-280][adr-280]). The reader did ask how far
apart a log's samples are, and refuses more than 2 s. But it asked for the median, which one hole in
a fast log doesn't move. A radio loses packets, a card stalls, power drops as a charge fires. A clock
that jumps on looks the same. On one invented flight, logged 20 times a second:

| What happened | Read | True |
|---|---|---|
| samples lost from 23 to 43 s, across the top | apogee 1,319 m (4,326 ft) within 98 m (323 ft) | 1,465 m (4,806 ft) |
| samples lost from 11 to 16 s, in the boost | top speed 119.5 m/s (392 ft/s) within 14.5 m/s (48 ft/s) | 160 m/s (525 ft/s) |
| the clock jumps 30 s on under the drogue | descent 13.7 m/s (45 ft/s) within 1.1 m/s (3.6 ft/s) | 20 m/s (66 ft/s) |

Each error flatters: a lower apogee, a slower descent.

**Decision.**

1. **A gap goes in the bound of what it could have moved, or withholds it.** Each reading is worked
   out for every place the gap could have hidden it. Within the bound it already had, the difference
   is added. Past it, the reading is withheld as `track_gap`
   ([the rules][gap]). A row with a blank height counts as a row that
   is gone. Where a log samples its flight faster than its pad, the interval between the two is asked too, as a boost
   can hide in it. The accelerometer's own samples are asked the same. A gap in the thrust makes
   the top acceleration a floor, or withholds it. One the thrust ends in leaves burnout to the top speed. One the
   main may have opened in makes the opening's height a floor.
2. **How high a flight could have been in a gap comes from physics, not from a guess at the
   rocket.** The climb out of the gap's start slows by at least gravity, and the fall to its end
   gathers no more than gravity. The highest point both allow holds for any drag and any canopy.
3. **A motor that burned in a gap is told by an end higher than a coast could reach.** One that
   leaves no such trace isn't told, and the page says so.
4. **A landing on ground above the pad isn't timed by the pad's level.** Such a track is back at
   the pad's level only when noise or the day's drift takes it there, so the landing read late and the
   descent slow. The landing is withheld as `down_above_the_pad` ([the rule][method]).
5. **An ejection charge's jolt by the top is neither burnout nor a burn.** On a slow rocket the jolt
   back can pass the drag at burnout, so the accelerometer's burnout read seconds late, at the
   jolt. One whose bound reaches past apogee's earliest time now leaves burnout to the top speed. A
   jolt forward in the last second before the top's latest time isn't taken for a burn a gap cut short, and
   an earlier brief one beside a gap never sets the top acceleration. Nor does one past a gap of half a second in the
   burn. A motor
   that reads past 2 g for half a second gains at least 4.9 m/s (16 ft/s) and coasts on for about as
   long, so it starts at least a second before the top.

**Rejected.**

- **Refusing any log with a gap.** Many logs lose samples where nothing is read: on the pad, or under
  a canopy whose rate they don't move. Those still read.
- **Filling the gap** with a line, a parabola or the smoother's motion model. The number would then
  be the model's, and look measured.
- **Taking the start of the rest as the landing** on high ground. It would move readings that are
  right today, on rests no test has measured.

**Consequences.** `hpr analyze` and its JSON gain the two reasons, and so do the library's `Reason`
and the smoothed apogee's. Both enumerations are open to additions. Readings some logs gave before
are now withheld. A clock that jumps in a gap that also lost samples can hide in the
speeds either side of it. A second
motor's burn lost whole in a gap in the accelerometer's coast isn't told: the top acceleration and burnout are then the first motor's.
Nor is a motor lit in a gap in the heights that also hides the top and part of the fall.
