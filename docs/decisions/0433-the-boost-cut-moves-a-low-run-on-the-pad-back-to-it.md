# ADR-433: The boost cut moves a low run on the pad back to it, and what a moved cut does is measured (2026-12-16)

- **Status:** accepted; closes [#2004][i2004] (part of [#1774][i1774]); adds a third rule for bad readings near ignition to [ADR-421][adr-421]'s and [ADR-424][adr-424]'s two; raises four of their tests' floors, lowers their bounds on refusals, and lowers none of the checks; gives the reports' #1774 warning its size
- **Summary:** Before liftoff, a run of readings more than 10 m (33 ft) under the pad that jumps back to it is moved to the pad's height before the boost cut fits a line across the jump. ADR-424's 12 early cuts are now made at their clean logs' samples, and so are all 97,272 logs of a new sweep with a run 11 m (36 ft) low or more. On synthetic logs with no drag, a cut moved by up to 1.6 s shifts the predicted apogee by 3% at most. Bad readings that run past ignition, which the fit still reads, shift it by 11% low to 18% high.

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
left 12 of 5,616 synthetic logs cut 0.10 to 1.05 s early. Each had one to four readings 12 to 20 m
low just before a 0.125 s burn. The jump back up to the pad read as climb, and the top speed it gave
stood above the flight's own by too little for the two checks on a top read across the pad. With the
low readings taken out by hand, each log was cut at its clean log's sample, so the log held the
clean cut. What a moved cut does to the predicted apogee had not been measured.

**Decision.**

1. **A low run that jumps back to the pad is moved to the pad's height.** A rocket on its pad can't
   stand under it and be back on it one reading later, so the readings between are the barometer's
   error. A run starts at a reading more than `LIFTOFF_RISE_M` (10 m) under the pad, before liftoff.
   It is moved where the next reading that isn't that low stands within `BACK_ON_PAD_M` (2 m) of the
   pad, more than 10 m above the run's last reading, and the run's own readings lie within 10 m of
   each other. The last two conditions tell it from a step down that stays, whose climb rises
   through the pad's height.
2. **Moved, not dropped.** Dropping the run leaves the window short of readings. On a sweep of the
   same logs with runs of up to eight readings, dropping left 8 of the runs 30 to 100 m low cut
   0.06 s early, and moving left none (measured once, not committed).
3. **The limits.** 10 m is the module's own measure of a reading that isn't the pad's noise. 2 m is
   over six times the sweeps' 0.3 m of noise, and a rocket pushed at 640 m/s² passes it 0.08 s after
   ignition, so few runs that reach into a climb are taken for one on the pad. On a sweep of
   16,384 logs with runs 30 to 100 m low, 122 of those reaching past ignition are cut early with
   2 m, 226 with 10 m and 138 without the rule (measured once, not committed).
4. **The dip test still counts the same logs.** [ADR-327][adr-327]'s test counts the dipped logs
   whose speed falls in the burn. The new rule leaves 3 of its 1,801 logs no fall, so the test reads
   the falls with the rule off. Its floors and bounds stand as they were.
5. **The warning gives its size.** The reports' #1774 warning said the effect on a predicted apogee
   was not measured. It now quotes the new test's ranges, rounded outward.

**What it gives.**

- [#1979][i1979]'s sweep of smaller bad readings: all 5,616 logs cut at their clean samples. The
  test asserts each, and that 12 are cut early with the rule off.
- #1979's sweep of larger ones: 2,670 of 2,808 cut at the clean sample (2,492 before), 138 refused
  as transonic (290) and none for a top read across the pad (26).
- [#1774][i1774]'s sweep: 5,478 of 6,144 cut at the clean sample (5,257 before) and 463 refused as
  transonic (684). The 163 refused for a top read across the pad and the 40 cut elsewhere, all with
  bad readings that reach ignition, are unchanged.
- A new sweep of low runs alone, on depths, lengths and 21 noise draws the 12 logs don't hold:
  97,272 logs with a run 11 to 60 m low, all cut at their clean samples. With the rule off, 639 are
  cut early and 1,256 refused.
- No public flight's cut or prediction moves, and none of the private collection's.

**What a moved cut does.** The test
`a_moved_cut_moves_the_predicted_apogee_little_and_the_bad_readings_more` predicts each log with a
drag-free model of its own climb, told a drag right, 20% of a small rocket's too high and 20% too low. It
sets each against its clean log's prediction.

- The moved cut alone, read on the clean log: −2.9% to +2.3%, for cuts moved by −1.50 to +1.60 s.
- Runs past ignition 8 to 60 m off, as logged: −10.6% to +17.3%, and 990 of 2,487 not predicted.
- The 40 logs of #1774's sweep: none is predicted. The fit refuses each as a misfit.

**What is left.**

- A run 6 to 10 m low isn't moved. 145 of 48,636 such logs are still cut early, by 0.50 s at most,
  all before the 0.125 s burn. They, and runs that reach past ignition, stay under [#1774][i1774].
- The fit reads bad readings near ignition as they are logged: [#2059][i2059].
- The rule was tested on synthetic logs only. It moves no real log's cut, so no real log
  has tested it.

Code: [`boost.rs`][boost]. The page: [apogee from the boost][page].
