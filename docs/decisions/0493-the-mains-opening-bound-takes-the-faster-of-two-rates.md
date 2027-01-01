# ADR-493: The main's opening bound takes the faster of two rates (2026-12-22)

- **Status:** accepted; changes the slowing time in the opening's bound of [ADR-283][adr-283] §6 and [ADR-374][adr-374] §1, and where the opening's interval starts under [ADR-478][adr-478] §3; changes no reading, mark, window or rate
- **Summary:** The bound on the main's opening holds the time the main takes to slow the fall, from the main's rate near the ground. That rate is read over the last 2 s, and a log at 5 samples a second can read it slow, so the time came out short. It now takes the faster of that rate and the rate of the main's whole leg, which averages the scatter out. A trial of another fin force moved the synthetic flights onto one whose opening lay past its bound. The main opening's 90% interval takes shares of that bound, so they were fitted again, and none is given where no slowing time is bounded.

[adr-257]: 0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
[adr-283]: 0283-the-rest-of-the-readings.md
[adr-366]: 0366-the-mains-opening-at-the-likeliest-split.md
[adr-374]: 0374-the-mains-opening-bound-holds-the-split-and-the-walk.md
[adr-457]: 0457-a-gap-in-a-flight-log-goes-in-the-bound.md
[adr-478]: 0478-each-descent-rate-counts-for-its-time.md
[adr-490]: 0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md
[adr-491]: 0491-the-flat-base-held-to-its-measurements.md
[page]: ../physics/log-readings.md#the-canopies
[report]: ../../validation/reports/synthetic-flights.md

**Context.** A log's descent shows the main's opening where its rate falls to a mark: 1.6 times the
main's rate near the ground, or 3 m/s above it if that is more. The opening comes before that, by
the time the main takes to slow the fall to the mark. [ADR-283][adr-283] §6 bounds that time by
$\tau = (v_m/2g)\ln\frac{v_1 + v_m}{v_1 - v_m}$, with $v_1$ the mark and $v_m$ the main's rate
grown to the opening's height. Both came from one number, the rate near the ground, taken as exact.

`cargo xtask synthetic` holds every reading to its bound on the 171 tuning flights with a
barometer, each logged 43 ways, and writes nothing if one fails. On the flights as `main` flies them none
does. A trial of a new fin force moved them a little, and there one did: a Prometheus 2022 flight logged at
5 samples a second in 10 Pa steps. The opening read 1.35 s late, against a bound of 1.31 s. The main falls at 7.02 m/s near the ground and at 7.7 m/s 1 s after it opens.
The last 2 s of the log read 5.14 m/s, over a quarter slow, so the mark was 8.23 m/s, and the bound took the
main to reach it from above in 0.41 s. With the leg's rate, 6.88 m/s, it takes 0.89 s, and the bound is
1.79 s.

This is the second time a change of physics has moved the tuning flights onto a hole in this
reading; [ADR-366][adr-366] was the first. The hole is the reader's, not the force's. On the
old force the same log's last 2 s read 6.43 m/s, and its opening fell inside. But the scatter is as large on
either force. A probe run once, on 2026-12-22, and not kept, before the drag of [ADR-490][adr-490] and [ADR-491][adr-491], drew 1,400 flights from four sets and read the opening on the 554 with two canopies
and a barometer, each logged ten of those ways, at 1 to 100 samples a second. Of its 5,428 readings on the old force, 26 have a rate near the
ground more than a fifth slow, the slowest by 31%. On the new force 30 of 5,427 do, the slowest by 33%. All
are at 5 samples a second.

**Options.**

1. **Widen the bound by a share, or a third sample interval.** It would pass, with a number chosen
   to pass. Not done.
2. **Read the rate near the ground over a longer stretch.** It moves the mark, so every opening
   and both legs' rates, on every log.
3. **Keep the mark and take $v_m$ from the leg as well.** The main's leg is the longest look at
   its rate the log has. The reading already states it.

**Decision.** Option 3.

1. **The rate.** $v_m$ is the faster of two readings of the main's rate at the opening's height:
   the rate near the ground grown by $\exp(h/2H)$, as before, and the leg's own. A canopy's rate
   goes as the air's density to the −½, so a leg that loses $h$ in $T$ falls at
   $v_m = (2H/T)(\exp(h/2H) - 1)$ at its top. $H$ is the least scale height of the troposphere,
   7,000 m, which gives the fastest top.
2. **The leg starts at the walk.** Where the split is earlier than the walk's start
   ([ADR-374][adr-374]), the stretch between them may be the drogue's. So the leg runs from the
   walk's start to landing, where the rates' running median stays within the mark, and its rate is grown from there to
   the split's height. Taken from the split it can read a drogue: 5 s at 30 m/s in a leg of 310 m put
   it past the mark, bounded no slowing time, and ended the 90% interval 5 s before the opening. A leg
   no longer than the last 2 s, or the fit's window, averages no more scatter out, and isn't asked.
   Where lost samples hide the opening ([ADR-457][adr-457]), the walk can start before them, so the leg runs
   from the first sample known to be under the main, as that leg's rate does.
3. **Which way it errs.** A faster rate lengthens $\tau$. The one case that can shorten it is where the
   rate now passes the mark: $\tau$ is then the time since apogee, as it was before for a grown rate
   past the mark, and an opening can't come sooner than that. On the
   probe's 5,427 readings no bound got narrower and none newly passed the mark. The most a bound
   grew is 0.49 s, and the mean is 0.03 s. One reading broke its bound before, and none does now: the
   nearest takes 0.76 of it.
4. **No interval where no slowing time is bounded.** The interval is shares of the bound, fitted on slowing
   times, and shares of the time since apogee say nothing of where the opening is. With the near-ground
   rate alone that took an opening 6.6 km up. A leg's rate can pass a slow mark lower: from about 900 m up where
   the last 2 s read a third slow. An invented flight at 3,000 m would have had an interval that ended 8 s
   before its opening. So none is given there, and the bound stands alone.
5. **The 90% interval** is elsewhere still the shares of the bound. A longer bound makes a miss a smaller
   share of it, so the opening's two shares, 0.133 and 0.545 of the bound before, are fitted again on the
   calibration set ([ADR-257][adr-257]). `MAIN_OPENING_SHARES` holds them, and a census that finds other
   shares on that set writes no report.
6. **A main that opened slowly** ([ADR-478][adr-478] §3) may have begun to open well before the opening found, where the
   descent let go of the drogue's rate. It was higher there, and falls faster. So $h$ is the higher of the two places' heights.
   That place is read late as the opening is, so the 90% interval's shares are taken about it too. It ran only
   to the place itself, and on the slow openings the test below flies the true opening came before that. Neither the bound
   nor the interval counts samples lost just before that place, as the split's do: an opening at such a gap's start can come before both.
7. **Tests.** `a_last_stretch_read_slow_keeps_the_opening_in_its_bound` flies a main at 8 m/s whose
   last 3 s read 5.2 m/s. The opening reads 1.3 s late. The old bound was 1.0 s, and the test
   checks that it would have failed. `a_legs_top_falls_faster_than_its_mean` holds the leg's
   formula to a hand calculation. `a_fast_stretch_of_the_drogue_is_not_in_the_mains_leg` flies
   decision 2's shape, and the bound and the interval hold the opening.
   `a_main_past_its_mark_where_it_opened_gets_no_interval` flies decision 4's.
   `gaps_in_a_row_about_the_mains_opening_read_it_no_faster` now asks every opening it reads for its interval.
   `a_main_that_opens_slowly_shows_two_canopies` holds each opening it follows back to its bound, and to its interval where one is
   given. A main that hangs under the mark isn't followed back, and can still open before both ([#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779)).

**Consequences.**

- **The census** ([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md))
  still holds each reading on the tuning set within its bound. It says how near the opening's nearest comes,
  and how often its 90% interval holds the truth on the two sets the shares were not fitted on.
- **The real flight of [#903](https://github.com/nrdptel/fusionspace-eridanus/issues/903)** swings under
  its main. Its last 2 s read 2.81 m/s, and its leg from the walk's start 4.09 m/s at the split's height. So the
  bound [ADR-374][adr-374] gives as 19.21 s is now 19.41 s, and the interval it gives as 89.58 s to 108.34 s
  is about 89.5 s to 108.3 s. The reading is still 90.00 s. A test holds the 19.41 s; the rates were read once.
- **Still outside it:** the scatter of the rate as it nears the mark, past the one sample the margin
  holds; and a canopy's filling time
  ([#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779)), as before.
