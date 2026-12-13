# ADR-424: The boost cut checks a pad top against the window after it (2026-12-13)

- **Status:** accepted; closes [#1979][i1979] (part of [#1774][i1774]); amends [ADR-421][adr-421]'s decision 2 and the bound decision 3 put on the dip test's refusals; drops the reports' #1979 warning; changes no reference or tolerance
- **Summary:** A top speed read from a window that reaches back to the pad is now checked against the window after it, the first whose readings all come at or after that window's last, instead of against its own later half. It refuses the log as `NoCut::TopFromPad` where that window reads more than 14.9 m/s (48.9 ft/s) slower: 10 m/s (32.8 ft/s) beyond the 4.9 m/s (16.1 ft/s) gravity takes between the two windows. On #1979's 2,808 synthetic logs, sampled every 0.1 to 0.02 s, each is now cut at its clean log's sample or refused; 19 were cut early.

[adr-327]: 0327-m7-3d5-the-fall-must-hold-and-still-fall.md
[adr-421]: 0421-the-boost-cut-s-pad-and-a-bad-top.md
[i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
[i1774]: https://github.com/nrdptel/fusionspace-eridanus/issues/1774
[i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
[boost]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-forensics/src/boost.rs
[page]: ../physics/flight-fit.md#apogee-from-the-boost

**Context.** The boost cut fits a line to each half second of a barometer's heights and cuts the
log once the climb speed has fallen far enough for long enough after its top. Bad readings just
before a burn shorter than that half second can stay the top speed, and the cut then comes early.
[ADR-421][adr-421] refused such a log where the top's window reached back to the pad and its last
quarter second read more than 10 m/s slower than the whole. A quarter second holds the five
readings a fit needs only at 16 samples a second or more. [#1979][i1979] swept bad readings, one
to four in a row, 30, 60 or 100 m off, before three short burns, sampled every 0.1, 0.07, 0.05 and
0.02 s. 19 of its 2,808 logs were still cut 1.0 to 1.4 s early, 12 at 0.1 s, 6 at 0.07 s and 1 at
0.05 s, all before the 0.125 s burn. At 0.1 s a bad top can come one sample after ignition, so no
window that ends at the top holds readings enough to tell.

**Decision.**

1. **A top read across the pad is checked against the window after it.** The window after it is
   the first whose readings all come at or after the top's window's last, so none of the readings
   that read the top are in it. The cut comes at least 0.75 s after its top, past that window's
   end, so the check reads nothing after the cut. Where that window reads more than
   `TOP_FROM_PAD_FALL_M_S` slower than the top, the log gets `NoCut::TopFromPad` (the top, its
   time and the window after's speed) instead of a cut. The later half's check goes; its field
   `later_half_m_s` becomes `next_window_m_s`.
2. **The limit is `DROP_FLOOR_M_S` and half a second of gravity:** 10 + 9.80665 × 0.5 = 14.9 m/s.
   A true top read across the pad comes from a burn that ends inside the window, and the window
   after it is slower by what the coast takes off. Gravity takes 4.9 m/s between the two
   windows' middles, half a second apart.
3. **Bounds the rule moves.** The dip test's bound on `TopFromPad` refusals goes from 81 to 90,
   with its floors unchanged (1,240 cut at the dipless flight's sample, 1,600 on cuts and those
   refusals together). The sweep across rates and runs keeps its floor of no log with every bad
   reading on the pad cut elsewhere, gains a floor of 5,257 cut at the clean sample, and its
   bounds become 40 cut elsewhere (from 182) and 163 refusals (from 21).

**Why this window.** On the sweeps' drag-free climbs, the window after a top that cut a log at
its clean log's sample read the top out within the margin, and every top that cut a log early read
far slower there. With both checks on, the pinned counts matched this check's alone, so the later
half's check is dropped. The figures were measured once and are not committed; they are in
[a comment on #1979](https://github.com/nrdptel/fusionspace-eridanus/issues/1979#issuecomment-7668335076). The tests pin the outcome: no log cut early on any sweep, at every rate.

**What it gives.**

- #1979's sweep: 2,492 logs cut at the clean log's sample, 26 refused as `TopFromPad`, 290 as
  transonic, none cut elsewhere, at every rate
  (`bad_readings_before_the_shortest_burns_are_cut_clean_or_refused_at_any_rate`).
- #1774's sweep of 6,144 logs, `bad_samples_near_ignition_at_any_rate_keep_the_clean_cut`: 5,257
  cut at the clean sample as before, and of those with bad readings reaching ignition 163 refused
  and 40 cut elsewhere (13 early, 27 late), against 21 and 182 (155 early, 27 late). Part of
  [#1774][i1774]; its warning stays.
- #1767's sweep of 1,440 logs and the 432 smooth dips on the pad: unchanged.
- The public flights' cuts and the private collection's (25 cut, 1 refused this way) don't move.
  The reports drop their #1979 warning; the collection's report renames the refusal.

**What it costs, and what is left.**

- The dip test refuses 90 of 1,801 dipped synthetic logs as `TopFromPad`, 9 more than before, and
  cuts 1,561, 9 fewer. Each of the 90, walked without the refusal, is cut 0.76 to 1.73 s before
  the flight without its dip (the test asserts it for each), so each of the 9 was one of those
  early cuts, now no prediction ([ADR-421][adr-421]'s amendment of [ADR-327][adr-327]'s dip test
  already counts such refusals).
- Drag adds to the coast's fall. The limit leaves 8.8 m/s past the largest clean fall measured,
  about 18 m/s² over half a second: a rocket that drag slows harder just after a burn shorter
  than half a second, as a light model rocket may, is refused. The sweeps have no drag, and no
  such flight has been flown through the rule.
- 40 of #1774's logs are still cut elsewhere, and what an early cut does to the predicted apogee
  is still not measured ([#1774][i1774]).

Code: [`boost.rs`][boost]. The page: [apogee from the boost][page].
