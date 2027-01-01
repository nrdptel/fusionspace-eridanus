# ADR-492: Burnout's bound runs on to where the thrust may have ended (2026-12-25)

- **Status:** accepted; replaces the second least of [ADR-491][adr-491]'s change to the log reader; closes [#1131][i-1131]; loosens no tolerance and edits no reference
- **Summary:** Burnout read off an accelerometer could lie outside its bound on five kinds of trace, up to 0.4 s early or 1 s late. The reading stays where it was. Its bound now runs from the first time the thrust's fall stops to the last time after which the trace shows more drag than a coast could. And a coast at 0 on its own no longer says gravity is in the readings if the trace falls to −1 g before the top, as it does when a motor was still burning.

[adr-283]: 0283-the-rest-of-the-readings.md
[adr-491]: 0491-the-flat-base-held-to-its-measurements.md
[page]: ../physics/log-readings.md#the-accelerometer
[i-787]: https://github.com/nrdptel/fusionspace-eridanus/issues/787
[i-806]: https://github.com/nrdptel/fusionspace-eridanus/issues/806
[i-1131]: https://github.com/nrdptel/fusionspace-eridanus/issues/1131

**Context.** [ADR-283][adr-283] reads burnout where the accelerometer's averaged trace is least after its fall through
zero, and bounds it by the samples near that least. That holds where the thrust falls once and the drag then only eases.
It misses in five ways:

| Trace | Burnout read | Old bound |
|---|---|---|
| a thrust that holds as it tails off, then falls by less than the drag has eased | 0.28 s early | 0.07 s |
| a thrust held just under the drag, whose least is shallow | 0.40 s early | 0.07 s |
| a thrust that holds, its last fall lost in a gap | 0.40 s early | 0.07 s |
| a drag that rises before a noisy trace has climbed | 1.0 s late | 0.41 s |
| a clock that speeds up just after burnout | 0.09 s late | 0.05 s |

[ADR-491][adr-491] widened the bound where the trace falls as low a second time. That took four rounds and left these five. All of them ask one question: at which times could the thrust have ended?

**Decision.**

1. **The reading doesn't move.** It stays by the least, wherever the accelerometer still gives one. Reading it by a later time was tried for ADR-491 and read brakes 1.5 s late.
2. **The late end is the last time after which the trace shows more drag than a coast could.** After burnout the reading over the speed's square stays level. A thrust that ends raises it. A coast is
   allowed to ease its drag no more slowly than the speed to the 1.6 when slower than sound, and the speed itself when faster. The rise has to pass twice the noise and
   what the part's bias could fake as the rocket slows.
   It also has to beat the half second before it, so that a charge's jolt forward doesn't count. There the drag may ease as fast as the speed to the fifth above 236 m/s,
   Mach 0.8 in the coldest air. [The page][page] gives the rule and its sources.
3. **The speed is lifted to reach apogee.** It is summed off the same trace, and a clipped part, one that reads low or a log that starts in the thrust makes it fall short.
4. **A gap that could hide the end goes in the bound,** unless the drag either side of it leaves no room for a thrust of four times the noise. No average that mixes the two
   sides of a gap is compared.
5. **The early end is the first time the fall stops.** The trace falls by less than twice the noise over the next 0.1 s.
6. **The bound is read off the clock** at both ends, so a change of rate is in it.
7. **Samples that stop in a fast coast give no burnout.** The thrust may have ended after them. The top speed's floor stands in, as it does where the wider bound
   reaches apogee.
8. **A lone coast at 0 has to last to apogee.** If the averaged trace falls to −0.75 g between the coast's second and apogee's time, or isn't
   seen there, gravity is withheld as unsettled. A motor that pushes at 1 g on a part that takes gravity out reads 0, and −1 g once it stops.

**What was tried and dropped.**

- **Any later sample a coast from the least can't reach,** with no regard to the half second before. A charge's jolt forward then passed for a hold,
  and three sample logs' bounds grew to between 2.5 and 6.3 s.
- **Holding the rise for half a second after it as well.** It dropped the jolts backward too, but lost 100 more of 2,592 invented holds.
- **Searching to a tenth of the speed instead of half.** It caught 21 more of the motor flights left outside, and took the accelerometer's burnout
  from six sample logs, as charges and canopies fall in that stretch.
- **A first form of this rule,** with the speed as summed and the drag easing by the 1.8 or the speed itself. It widened plain coasts by seconds on a clipped part or a late
  start, and missed holds of 1 to 1.5 m/s² on rockets with much drag, thrusts that ended in a gap on a fast coast, and samples that stopped.
- **A second form,** whose half second before allowed only the speed squared. Near Mach 1 the drag coefficient falls as the rocket slows, and 87 of 1,152 holds there ended after the
  bound, some of them strong. Its gap rule allowed the fourth power, short of a coefficient that doubles by Mach 1.1.
- **Withholding burnout where the trace climbs back over zero for half a second,** for a thrust that sustains. It caught 4 of 30 such misses.
- **A level drag above the speed of sound.** It left 187 of 5,214 flights over 869 of the motor catalog's curves outside, against 154 with the speed itself and 462 with release 0.2.2's bound. The speed to the 1.6 there left
  130, but widened 34 to 37 of 48 plain supersonic coasts by up to 5 s, at every drag coefficient tried.
- **Withholding the reading** wherever the bound grows. The wider bound says more, and nothing else in the log says burnout better.

**Consequences.** The counts in this record were measured once, by probes that aren't kept. [The page][page]
has what the tests and the report hold: over the motor catalog's 910 curves of 0.1 to 12 s, 145 of 5,342 burnouts outside. On invented flights, with the bound of release 0.2.2, of this record's parent and of this one:

| Sweep | Flights | Read off the accelerometer now | Outside, 0.2.2 | Outside, ADR-491 | Outside now |
|---|---|---|---|---|---|
| plain burns | 324 | 293 | 0 | 0 | 0 |
| holds | 2,592 | 2,293 | 1,190 | 517 | 42 |
| holds with a gap | 1,944 | 809 | 612 | 150 | 0 |
| brakes | 972 | 888 | 112 | 108 | 0 |
| clocks that change rate | 1,728 | 1,617 | 41 | 41 | 0 |
| plain burns, a drag that peaks past Mach 1 | 108 | 97 | 0 | 0 | 0 |
| holds near Mach 1, on two drag rises | 1,152 | 1,152 | | | 4 |

- The 42 are holds too weak to see. 38 are under four times the noise. The other four hold 0.14 m/s² or less, under the part's bias of 0.05 g.
- No bound is narrower than release 0.2.2's. On the plain burns one grows, by 0.002 s.
- The first six sweeps were written down before any ran. The last was added after a review found the second form's miss. Its falls last 0.03 and 0.15 s. The four it misses are covered
  by a drag that eases faster than the least the rule allows. With falls of up to 0.3 s, 19 of 400 random holds near Mach 1 were missed.
- **A charge's jolt forward while the rocket is faster than 236 m/s** now widens the bound to the jolt, by seconds. Slower, it doesn't.
- **A gap on a quiet trace now costs seconds.** Almost any lost stretch in the coast could hide a weak thrust's end, so the bound runs to its end.
- **On the sample logs** no burnout and no top acceleration is lost. Of the 154 records with an accelerometer, 122 read burnout off it. The bound grows over release 0.2.2's on 12 of them.
  On two it is narrower than ADR-491's rule gave, by up to 0.11 s, as that rule ran on to a second least that this one puts down to the coast. Eight records rest on a lone coast to say whether gravity is in
  their readings, and all eight keep their top acceleration.
- **The 90% interval's shares are fitted again** on the calibration set, by the rule that fits every reading's: −0.292 and −0.0226 of the bound, where the new drag ([ADR-491][adr-491]) without this bound had fitted −0.307 and −0.0239. Some of its
  bounds are wider now, so the same errors are smaller shares of them. An interval on a bound that didn't grow is 5% shorter for it, which is the flattering side, and most didn't: 62 of
  the 66 in the report's sample. The shares are fitted on the bound as given and applied to the bound about the least alone. Fitting on the second too would undo this, and is left. It is still
  twice as wide a share as release 0.2.2's, 0.27 of the bound against 0.13. Sets A and B, which the fit never sees, hold it:
  of 308 and 323 burnouts read off an accelerometer, 11 and 22 come before the interval and 9 and 17 after.
- **On the synthetic tuning set the mean bound grows.** Before the log reader's changes were joined to it, this rule alone took it from 0.608 to 0.844 s over 295 burnouts read off an accelerometer (measured once, not kept).
  No reading moved or was lost, and the largest share of its bound an error took fell from 0.869 (the same run) to 0.357. With them it is 0.877 s over 373 burnouts, and the largest share is still 0.357.
- **What is left:** two kinds of thrust. One, which may be strong, dies away about as slowly as the drag eases: its trace is the same as a drag coefficient that rises while the
  rocket slows, so the accelerometer alone can't tell them apart. The other goes on until the rocket has lost half its speed. [The page][page] gives the count over the motor catalog, and the smaller limits.
- Noise that runs from sample to sample still makes the bound too narrow ([#787][i-787]).
