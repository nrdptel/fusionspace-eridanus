# ADR-427: The boost cut where the log holds no clean cut (2026-12-13)

- **Status:** accepted; closes [#1774][i1774]; moves the 12 early cuts that [ADR-424][adr-424] counted under #1774, and the reports' warning, to [#2004][i2004]; adds checks and changes no rule, reference or report figure
- **Summary:** Bad readings that cover a short burn, and a barometer that stalls in the coast, still move the boost cut on synthetic logs. Those cuts come from 0.40 s early to 0.40 s late, every one after burnout. Taking the bad or stalled readings out by hand doesn't put any of them at the clean log's sample. So these logs no longer hold the clean cut, and no rule can find it there. Their cuts stand, each pinned by a test. A 40-draw sweep of bad readings before ignition at 10 Hz cuts every log at its clean sample.

[adr-424]: 0424-the-boost-cut-checks-a-pad-top-against-the-window-after-it.md
[i1774]: https://github.com/nrdptel/fusionspace-eridanus/issues/1774
[i1979]: https://github.com/nrdptel/fusionspace-eridanus/issues/1979
[i2004]: https://github.com/nrdptel/fusionspace-eridanus/issues/2004
[boost]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-forensics/src/boost.rs
[page]: ../physics/flight-fit.md#apogee-from-the-boost

**Context.** The boost cut fits a line to each half second of a barometer's heights. It cuts the
log once the climb speed has fallen far enough, for long enough, after its top. A prediction then
fits the log up to the cut and flies it on to apogee. [#1774][i1774] listed the synthetic logs on
which bad readings still move the cut. Its done-when asks for each box to be fixed by a test that
asserts the clean log's cut, or for a decision record to give the measurement and say why no rule
can tell those logs from a clean one. Two of its five boxes were met by #1980. Readings bad only
on the pad now always get the clean cut, or are refused for their speed. The dip test's counts are
now bounds as well as printed. Three boxes were left:

- **Runs reaching ignition.** In `bad_samples_near_ignition_at_any_rate_keep_the_clean_cut`, 40 of
  6,144 logs are cut elsewhere: 13 early and 27 late.
- **Short burns, stalling coast.** A barometer that stalls in the coast after a short burn moves
  the cut. A physics review measured that once and committed no test for it.
- **A seed sweep.** The rate sweep uses one noise draw.

**Decision.**

1. **Seed sweep: a test asserting the clean cut.**
   `bad_samples_before_ignition_keep_the_clean_cut_on_any_noise_draw` flies a 10 Hz log on each
   of 40 noise draws other than the sweep's own. Each log has three readings low by the flight's
   bad meters, starting from 2.60 to 2.80 s, with ignition at 3.0 s. The four flights are those
   the sweep cuts. Each of the 800 logs is cut at its own draw's clean sample.
2. **Runs reaching ignition: the cut stands.** Every one of the 40 is on the climb at 160 m/s² for
   0.5 s. Each has a run of readings 60 m high, on half the burn's samples or more. Each
   is cut after burnout, from 0.07 s early to 0.40 s late. Read with its bad readings taken out,
   as a rule that found each one and left it out would read it, not one is cut at the clean
   sample. Those cuts fall from 0.14 s early to 0.40 s late. The burn's own readings place the
   clean cut, and here they are the bad ones. The test asserts each of these facts, and
   the counts, 13 early and 27 late, are bounds.
3. **Short burns, stalling coast: the cut stands.**
   `a_barometer_stalling_after_any_burn_is_cut_in_the_coast` flies the stalling barometer after six
   burns: 0.3, 0.5 and 1 s at 150 m/s², and 1.5, 2 and 2.8 s at 60 m/s². The lag is either kept
   or caught up, which makes twelve logs. Each is cut after burnout, from 0.40 s before the clean
   log's cut to 0.30 s after it; two are cut at it. None runs on into the coast. Each reading more
   than 1 m off the true height was then taken out. The six logs that keep their lag are refused,
   because too little of the coast is left. The six that catch up are cut 0.05 to 0.15 s late.
   None is cut at the clean sample. The stalls are in the coast's readings, and those readings
   place the cut. The test asserts the window of the cuts, which cleaned logs are refused, and that
   none of the others is cut at the clean sample.
4. **The 12 early cuts move to [#2004][i2004].** [ADR-424][adr-424] counted 12 of 5,616 logs cut
   early under #1774's warning. Each has small bad readings, low, just before the 0.125 s
   burn. They are not one of #1774's boxes, and they are a different case. Read with
   their bad readings taken out, each is cut at its clean log's sample. So the log still holds the
   clean cut, and a rule could find it. The test now asserts all three: each early cut is on
   that burn with low readings, comes after burnout, and without its bad readings is cut at the
   clean sample.
5. **The reports' warning moves to #2004.** It now reads: bad readings near ignition, and a
   barometer that stalls in the coast, still move the boost cut on synthetic logs. The cut can
   move up to 1.05 s early or 0.40 s late, each cut after burnout. What a moved cut does to the
   predicted apogee is not measured. The figures are what the three tests print. It is named
   `BOOST_CUT_MOVED`, and it warns on the same numbers as before: every apogee predicted from the
   boost cut in `from-boost.md`, `collection-boost.md` and `scoreboard.md`, and each mean and
   interval of them.

**Alternatives.** *A rule for jumps no flight could make.* A reading 60 m above the last one, a
tenth of a second later, implies a climb near 600 m/s, past the transonic limit at which the
cut refuses a log. A rule could drop such readings until the jump back. It would find the 40
runs' edges. It still couldn't place their clean cut, because decision 2's hand-cleaned reading
is the best such a rule could do. It would also have to tell those edges from a step that stays,
which jumps the same way once.
*Keep #1774 open until the predicted apogee's shift is measured.* That isn't one of its boxes,
and it applies to the 12 that a rule could fix as well. It goes with them in #2004.

**Consequences.**

- `boost.rs`'s tests gain two sweeps and the hand-cleaned readings of two more. The rate sweep's
  bounds are 13 early and 27 late. Its other counts print as before: 5,257 cut at the clean
  sample, 684 refused as transonic, and 163 refused for a top read across the pad.
- No rule, reference or report figure changes. The three reports' *Known issues* line now names
  #2004 in place of #1774. The fit page and the start page do too.
- What a cut moved within the coast does to the predicted apogee is still not measured
  ([#2004][i2004]). These hand-built logs have no rocket to fly a fit on.

Code: [`boost.rs`][boost]. The page: [apogee from the boost][page].
