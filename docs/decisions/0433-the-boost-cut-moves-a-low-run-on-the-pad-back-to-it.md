# ADR-433: The boost cut moves a low run on the pad back to it, and what a moved cut does is measured (2026-12-16)

- **Status:** accepted; closes [#2004][i2004] (part of [#1774][i1774]); adds a third rule for bad readings near ignition to [ADR-421][adr-421]'s and [ADR-424][adr-424]'s two; raises four of their tests' floors on clean cuts and loosens none of their bounds; gives the reports' #1774 warning its size
- **Summary:** Before liftoff, a run of readings more than 10 m (33 ft) under the pad that jumps back to it is moved to the pad's height before the boost cut fits a line across the jump. ADR-424's 12 early cuts are now made at their clean logs' samples, and so are all 97,272 logs of a new sweep with a run 11 m (36 ft) low or more. On synthetic logs, a cut moved by 1.1 s early to 1.4 s late shifts the predicted apogee by 3% at most. Bad readings that run past ignition, which the fit still reads, shift it by 12% low to 14% high.

[adr-327]: 0327-m7-3d5-the-fall-must-hold-and-still-fall.md
[adr-421]: 0421-the-boost-cut-s-pad-and-a-bad-top.md
[adr-424]: 0424-the-boost-cut-checks-a-pad-top-against-the-window-after-it.md
[i1774]: https://github.com/nrdptel/fusionspace-eridanus/issues/1774
[i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
[i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
[i2059]: https://github.com/nrdptel/fusionspace-eridanus/issues/2059
[boost]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-forensics/src/boost.rs
[page]: ../physics/flight-fit.md#apogee-from-the-boost

**Context.** The boost cut fits a line to each half second of a barometer's heights and cuts the
log once the climb speed has fallen far enough for long enough after its top. [ADR-424][adr-424]
left 12 of 5,616 synthetic logs cut 0.10 to 1.05 s early. Each had readings 12 to 20 m low just
before a 0.125 s burn. The jump back up to the pad read as climb, and the top speed it gave
stood above the flight's own by too little for the two checks on a top read across the pad. [#2004][i2004]
took the low readings out by hand, and each log was then cut at its clean log's sample. So the log
held the clean cut. What a moved cut does to the predicted apogee had not been measured.

**Decision.**

1. **A low run that jumps back to the pad is moved to the pad's height.** A rocket on its pad can't
   stand under it and be back on it one reading later, so the readings between are the barometer's
   error. A run starts at a reading more than `LIFTOFF_RISE_M` (10 m) under the pad, before liftoff.
   It is moved where the next reading that isn't that low stands within `BACK_ON_PAD_M` (2 m) of the
   pad and more than 10 m above the run's last reading, and that last reading stands at most 2 m
   above the run's lowest. The last two conditions tell it from a step down that stays, whose climb
   rises through the pad's height.
2. **Moved, not dropped.** Dropping the run would leave the window fewer readings to fit than the
   clean log's. Moved, each keeps its time.
3. **The limits.** 10 m is the module's own measure of a reading that isn't the pad's noise. 2 m is
   over six times the sweeps' 0.3 m of noise. It also bounds what the rule can get wrong. After
   ignition a rocket only climbs, so it stood no higher during the run than at the reading after it,
   which is within 2 m of the pad. A climb from a step down that stays, sampled every 0.1 s, needs a
   steady push of over 800 m/s² (80 g) to rise by 2 m at most up to one reading and by 10 m more at the
   next.
4. **The warning gives its size.** The reports' #1774 warning said the effect on a predicted apogee
   was not measured. It now quotes the new test's ranges, rounded outward.

**What it gives.**

- [#1979][i1979]'s sweep of smaller bad readings: all 5,616 logs cut at their clean samples. The
  test asserts each, and that 12 are cut early with the rule off.
- #1979's sweep of larger ones: 2,670 of 2,808 cut at the clean sample (2,492 before), 138 refused
  as transonic (290) and none for a top read across the pad (26). Each log with low readings is cut
  at its clean sample.
- [#1774][i1774]'s sweep: 5,474 of 6,144 cut at the clean sample (5,257 before) and 467 refused as
  transonic (684). The 163 refused for a top read across the pad and the 40 cut elsewhere, all with
  bad readings that reach ignition, are unchanged.
- A new sweep of low runs alone, on depths, lengths and 21 noise draws the 12 logs don't hold:
  97,272 logs with a run 11 to 60 m low, all cut at their clean samples. With the rule off, 639 are
  cut early and 1,256 refused.
- A second new sweep, of steps down of 11 to 30 m that stay before climbs at 400 to 640 m/s²: the
  rule moves none of its 9,600 cuts.
- [ADR-327][adr-327]'s dip test, all its counts and bounds: unchanged.
- No public flight's cut or prediction moves, and none of the private collection's.

**What a moved cut does.** The test
`a_moved_cut_moves_the_predicted_apogee_little_and_the_bad_readings_more` predicts each log with a
simple model of its own climb, told its drag right, 20% too high and 20% too low. It sets each against
its clean log's prediction. The climbs reach 79 to 194 m/s with a small or a large rocket's drag. The
logs [#2004][i2004] names are flown with no drag: #1774's 160 m/s² climb, and stalls in the coast, those
with a small rocket's drag as well. Their 20% is of the small rocket's drag.

- The moved cut alone, read on the clean log: −2.1% to +2.6%, for cuts moved by −1.10 to +1.40 s.
- Runs past ignition 8 to 60 m off, as logged: low ones −3.0% to +13.1%, high ones −12.0% to +2.3%.
  1,467 of the 10,161 predictions fail.
- Stalls in the coast, as logged: −27.5% to +6.5%, most of it the barometer's lag and not the cut's.
- The 40 logs of #1774's sweep that are cut elsewhere: none is predicted. The fit refuses each.

**What is left.**

- A run 6 to 10 m low isn't moved. 145 of 48,636 such logs are still cut early, by 0.50 s at most,
  all before the 0.125 s burn. They, and runs that reach past ignition, stay under [#1774][i1774].
- The fit reads bad readings near ignition as they are logged: [#2059][i2059].
- The rule was tested on synthetic logs only. It moves no real log's cut, and none is known to hold
  such a run.

Code: [`boost.rs`][boost]. The page: [apogee from the boost][page].
