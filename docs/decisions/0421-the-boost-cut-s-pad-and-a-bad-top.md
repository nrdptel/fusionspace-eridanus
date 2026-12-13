# ADR-421: The boost cut's pad follows the line down, and a bad top refuses the log (2026-12-12)

- **Status:** accepted; closes [#1767][i1767] (part of [#1774][i1774]); amends [ADR-327][adr-327]'s decision 3, the dip test, to accept a new named refusal; its floor on cuts becomes a floor on cuts and those refusals, with two new pins; adds checks and changes no reference; its decision 2 gains a second check, the window after the top, by [ADR-424](0424-the-boost-cut-checks-a-pad-top-against-the-window-after-it.md)
- **Summary:** Before liftoff the boost cut's pad follows the fitted line down, and a top speed read from a window that reaches back to the pad, whose later half reads more than 10 m/s (33 ft/s) slower than the whole, refuses the log as `NoCut::TopFromPad` instead of cutting it early. On #1767's sweep of 1,440 synthetic logs each is cut at its clean log's sample or refused; the dip test now also refuses 81 of 1,801 dipped logs, each of which, walked without the refusal, is cut 0.76 to 1.73 s early.

[adr-257]: 0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
[adr-321]: 0321-m7-3c4-in-three-the-track-as-a-receiver-reads-it.md
[adr-327]: 0327-m7-3d5-the-fall-must-hold-and-still-fall.md
[i1767]: https://github.com/nrdptel/fusionspace-eridanus/issues/1767
[i1774]: https://github.com/nrdptel/fusionspace-eridanus/issues/1774
[i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
[boost]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-forensics/src/boost.rs
[page]: ../physics/flight-fit.md#apogee-from-the-boost

**Context.** The boost cut ([ADR-257][adr-257] §3, [ADR-321][adr-321]) fits a line to each half
second of a barometer's heights and cuts the log once the climb speed has fallen far enough for
long enough after its top. [#1767][i1767] found two kinds of synthetic log it got wrong, both with
bad readings just before ignition. A step down that stays left the pad above the step, so liftoff,
and so the top speed, waited for the climb to make the step up, and the cut came late. Bad readings
before a burn shorter than the half-second window stayed the top speed, so the speed's fall from
them came at once and the cut came early. With both rules below off, the test
`a_step_down_or_a_short_burn_just_after_bad_readings_is_cut_clean_or_refused` prints 40 logs cut
0.05 to 1.50 s late and 15 cut 1.00 to 1.35 s early, their tops 102.0 to 197.4 m/s against their
clean logs' 77.9 to 78.0.

**Decision.**

1. **The pad follows the line down before liftoff.** The rocket can't stand below its pad, so a
   fitted line under it is the barometer's. Whether a window reads across the pad, for the rule
   for a fall that climbs back and for decision 2, is judged against the pad as the line last
   stood still, before it followed the line down: a smooth dip that recovers just before ignition
   otherwise lifts a window in its recovery past the lowered pad and turns both off.
2. **A top that its window's later half doesn't bear out refuses the log.** When the cut would be
   taken, if the top speed was read from a window that reaches back to the pad and the speed fitted
   over that window's last quarter second is more than `DROP_FLOOR_M_S`, 10 m/s, below the top,
   the log gets `NoCut::TopFromPad` (the top, its time, the later half's speed) instead of a cut.
   A later half of fewer than five samples gives no speed and refuses nothing.
3. **ADR-327's decision 3 is amended.** Its dip test asked every dipped log whose speed falls by
   the cut's amount before burnout to be cut after burnout, within 2.83 s, before apogee, or
   refused as transonic. It now also accepts `NoCut::TopFromPad`, where the log, walked without
   that refusal, is cut before the flight without its dip is; the test asserts that for each one.
   Its floor of 1,600 on cuts becomes one on cuts and those refusals together, with two new pins:
   at least 1,240 cut at the dipless flight's sample, and at most 81 such refusals.

**Why the amendment.** ADR-327's test asked that a cut come after burnout (within 2.83 s of it,
and before apogee), not at the dipless flight's sample, so it accepted an early cut from a top the dip's catch-up read. Those cuts are #1767's error: a top faster than the
flight's makes the cut come early. A refusal gives no number at all, which is the safer side for a
prediction. The test prints the measurement: 1,801 dipped logs, 1,570 cut, 150 refused as
transonic and 81 as `TopFromPad`; walked without the refusal, each of the 81 is cut 0.76 to 1.73 s
before the flight without its dip, its top 1.43 to 2.14 times that flight's. The cuts at the
dipless sample went from 1,232 to 1,240.

**What it gives.** On #1767's sweep every log is cut at its clean log's sample or refused (1,382
with the clean log's top, 3 with a top 0.2 m/s faster, 40 refused as transonic, 15 as
`TopFromPad`). On the sweep across rates and runs, `bad_samples_near_ignition_at_any_rate_keep_the_clean_cut`,
every log with all its bad readings on the pad is cut at its clean sample or refused as transonic
(24 were cut elsewhere), and 182 logs with bad readings reaching ignition are still cut elsewhere
(262 before). A smooth dip on the pad ending just before ignition is cut at its clean sample in 431
of 432 logs and refused in 1. The public flights' cuts don't move; one flight of the
private collection is refused as `TopFromPad`, and it had no prediction before either.

**What it costs, and what is left.**

- 81 of the 1,801 dipped synthetic logs, 4.5%, now get no prediction instead of an early one.
- Logs sampled slower than 16 Hz hold fewer than five samples in a quarter second, so the refusal
  can't reach them: before a 0.125 s burn, logs sampled every 0.07 or 0.1 s are still cut early,
  and so is one at 20 Hz ([#1979][i1979], then pinned by
  `bad_readings_before_the_shortest_burns_on_slower_logs_are_open`, since renamed
  `bad_readings_before_the_shortest_burns_are_cut_clean_or_refused_at_any_rate` by ADR-424, which
  refuses them). The reports warned of it until then.
- Both rules were checked on synthetic flights only: the sweeps' drag-free climbs with 0.3 m of
  noise, and set A's flights in the dip test. Whether a noisier log, or a coast slowed hard by drag,
  reads a later half slow enough to refuse a clean log is not measured.
- What an early cut does to the predicted apogee is still not measured ([#1774][i1774]).

Code: [`boost.rs`][boost]. The page: [apogee from the boost][page].
