# ADR-424: The boost cut checks a pad top against the window after it (2026-12-13)

- **Status:** accepted; closes [#1979][i1979] (part of [#1774][i1774]); amends [ADR-421][adr-421]'s decision 2 with a second check and the bound decision 3 put on the dip test's refusals; drops the reports' #1979 warning; changes no reference, and moves the test bounds decision 3 lists; the 12 early cuts it left are fixed by [ADR-433](0433-the-boost-cut-moves-a-low-run-on-the-pad-back-to-it.md)
- **Summary:** A top speed read from a window that reaches back to the pad is now checked against the window after it as well as against its own later half. The window after is the first whose readings all come at or after the top window's last. The log is refused as `NoCut::TopFromPad` where that window reads more than 14.9 m/s (48.9 ft/s) slower: 10 m/s (32.8 ft/s) beyond the 4.9 m/s (16.1 ft/s) gravity takes between the two windows. On #1979's 2,808 synthetic logs, sampled every 0.1 to 0.02 s, each is now cut at its clean log's sample or refused; 19 were cut early.

[adr-327]: 0327-m7-3d5-the-fall-must-hold-and-still-fall.md
[adr-421]: 0421-the-boost-cut-s-pad-and-a-bad-top.md
[i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
[i1774]: https://github.com/nrdptel/fusionspace-eridanus/issues/1774
[i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
[m1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979#issuecomment-7668335076
[boost]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-forensics/src/boost.rs
[page]: ../physics/flight-fit.md#apogee-from-the-boost

**Context.** The boost cut fits a line to each half second of a barometer's heights and cuts the
log once the climb speed has fallen far enough for long enough after its top. Bad readings just
before a burn shorter than that half second can stay the top speed, and the cut then comes early.
[ADR-421][adr-421] refused such a log where the top's window reached back to the pad and its last
quarter second read more than 10 m/s slower than the whole. That fit needs five readings, which a
quarter second holds only at about 16 samples a second or more. [#1979][i1979] swept bad readings,
one to four in a row, 30, 60 or 100 m off, before three short burns, sampled every 0.1, 0.07, 0.05
and 0.02 s. 19 of its 2,808 logs were still cut early, all before the 0.125 s burn: 12 at 0.1 s
and 6 at 0.07 s, whose quarter seconds hold too few readings, and 1 at 0.05 s.

**Decision.**

1. **A top read across the pad is also checked against the window after it.** That window is the
   first whose readings all come at or after the top's window's last, so it holds none of the
   readings before that one. The cut comes at least 0.75 s after its top, past that window's end,
   so the check reads nothing after the cut. Where that window reads more than
   `TOP_FROM_PAD_FALL_M_S` slower than the top, or the top's window's later half reads more than
   `DROP_FLOOR_M_S` slower as before, the log gets `NoCut::TopFromPad` instead of a cut. The
   refusal carries the top, its time, the later half's speed (`None` where the half holds too few
   readings to fit) and the window after's speed (the new field `next_window_m_s`).
2. **The limit is `DROP_FLOOR_M_S` and half a second of gravity:** 10 + 9.80665 × 0.5 = 14.9 m/s.
   A true top read across the pad comes from a burn that ends inside the window, and the window
   after it is slower by what the coast takes off. Gravity takes 4.9 m/s between the two
   windows' middles, half a second apart or a little less where the samples are sparse, so the
   limit leaves at least 10 m/s for drag and noise.
3. **Bounds the rule moves.** The dip test's bound on `TopFromPad` refusals goes from 81 to 90,
   with its floors unchanged (1,240 cut at the dipless flight's sample, 1,600 on cuts and those
   refusals together). The sweep across rates and runs keeps its floor of no log with every bad
   reading on the pad cut elsewhere, gains a floor of 5,257 cut at the clean sample, and its
   bounds become 40 cut elsewhere (from 182) and 163 refusals (from 21). A new sweep of smaller
   bad readings pins its early cuts as bounds (below).

**Why both checks.** Each refuses logs the other lets through. The window after reads a log too
slow for the later half to fit, as 18 of #1979's 19 logs were (every 0.1 or 0.07 s). The later half refuses some
logs with small bad readings whose window after falls less than 14.9 m/s: with the window after
alone, the new sweep cut 3 more logs early every 0.05 s, and its bound fails. The falls the window
after read on the sweeps were measured once and are not committed; they are in
[a comment on #1979][m1979].

**What it gives.**

- #1979's sweep: 2,492 logs cut at the clean log's sample, 26 refused as `TopFromPad`, 290 as
  transonic, none cut elsewhere, at every rate
  (`bad_readings_before_the_shortest_burns_are_cut_clean_or_refused_at_any_rate`).
- #1774's sweep of 6,144 logs, `bad_samples_near_ignition_at_any_rate_keep_the_clean_cut`: 5,257
  cut at the clean sample as before, and of those with bad readings reaching ignition 163 refused
  and 40 cut elsewhere (13 early, 27 late), against 21 and 182 (155 early, 27 late). Part of
  [#1774][i1774]; its warning stays.
- #1767's sweep of 1,440 logs and the 432 smooth dips on the pad print the same counts as before.
- The public flights' cuts and the private collection's (25 cut, 1 refused this way) don't move.
  The reports drop their #1979 warning; the collection's report renames the refusal "a top read across
  the pad that its window's later half or the next window doesn't bear out".

**What it costs, and what is left.**

- The dip test refuses 90 of 1,801 dipped synthetic logs as `TopFromPad`, 9 more than before, and
  cuts 1,561, 9 fewer. The test asserts that each of the 90, walked without the refusal, is cut
  before the flight without its dip, and prints the range, 0.76 to 1.73 s. So each of the 9 was
  one of those early cuts and now gets no prediction ([ADR-421][adr-421]'s amendment of
  [ADR-327][adr-327]'s dip test already counts such refusals).
- Bad readings of 4 to 25 m before the three shortest burns, flown the same way, still cut 12 of
  5,616 logs early, by 0.10 to 1.05 s: 2 every 0.1 s, 3 every 0.07 s, 5 every 0.05 s and 2 every
  0.02 s (`small_bad_readings_before_the_shortest_burns_cut_early_at_most_as_pinned`, each count
  a bound). They are part of [#1774][i1774], whose warning covers bad readings of any size.
- Drag adds to the coast's fall. A rocket that drag slows hard just after a burn shorter than half
  a second, as a light model rocket may, can be refused. The sweeps have no drag, and no such
  flight has been flown through the rule.
- 40 of #1774's logs are still cut elsewhere, and what an early cut does to the predicted apogee
  is still not measured ([#1774][i1774]).

Code: [`boost.rs`][boost]. The page: [apogee from the boost][page].
