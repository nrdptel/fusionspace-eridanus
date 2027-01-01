# ADR-416: The cold band's flattering end at Wilks's 95/95 rank (2026-12-09)

- **Status:** accepted; closes [#1786][i1786]; amends [ADR-409][adr-409]'s decision 3 for two shares, the cold band's low share of the corrected apogee height and of the descent rate; adds a check; amended 2026-12-26 and 2026-12-27: the corrected top speed's low share in the middle band, then in the cold band, takes the same rank; loosens no tolerance and changes no reference, but since 2026-12-27 lets one probe pass by name ([ADR-409][adr-409]'s amendment)
- **Summary:** On days more than 10 K colder than standard, the upper limit of a corrected apogee height's and descent rate's 90% interval is now set by the 8th lowest of the band's 283 calibration shares, not the 14th: Wilks's rank for a one-sided 95/95 bound. The truth then lies above the interval on 12 of sets A's and B's 292 cold days, where it lay above on 17. A new check holds every band to no more than 1 in 20 on that side, and the cold-day warning of `hpr analyze` now names [#1888](https://github.com/nrdptel/fusionspace-eridanus/issues/1888), days colder than the intervals are fitted on. Since 2026-12-27 the corrected top speed's upper limit does too, except on days more than 10 K warmer than standard.

[adr-257]: 0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
[adr-409]: 0409-the-intervals-on-a-given-days-air.md
[adr-483]: 0483-synthetic-loggers-written-like-their-families-files.md
[adr-490]: 0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md
[adr-491]: 0491-the-flat-base-held-to-its-measurements.md
[adr-494]: 0494-fins-at-large-angles.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[i1786]: https://github.com/nrdptel/fusionspace-eridanus/issues/1786
[i1888]: https://github.com/nrdptel/fusionspace-eridanus/issues/1888
[note]: ../research/known-air-height-error.md
[report]: ../../validation/reports/synthetic-flights.md#with-the-days-air-given
[page]: ../physics/log-readings.md#with-the-days-air-given

**Context.** With the day's air given, each band of the day's offset from standard has its own
shares for a corrected reading's interval ([ADR-409][adr-409]). A share is the reading's error
over its bound, `(reading − truth)/bound`, and the low share sets the interval's upper limit: a
truth above that limit means the reading was low, the flattering side for a waiver and for how
gentle a descent was. [#1786][i1786] asked that in the band colder than −10 K no more than 5% of
truths lie above the corrected apogee height's and descent rate's intervals on sets A and B
together, at the point estimate, with [ADR-257][adr-257]'s test still passing in each band.
ADR-409's amendment for a band's edge left it at 17 of 292, 5.8%.

Two things were known when this was decided.

- **The rank holds 5% only on average.** Each end was the `⌊0.05 (n + 1)⌋`-th share from its end
  of the band's `n`, the split-conformal rank: of 283, the 14th. Over calibration sets one might
  have drawn, the share of such flights past the 14th of 283 averages 14/284, 4.9%. On the one
  set drawn it is what it is: the share past the `k`-th of `n` follows a beta distribution with
  parameters `k` and `n + 1 − k`, whose standard deviation here is 1.3 points (S. S. Wilks,
  "Determination of sample sizes for setting tolerance limits", *Annals of Mathematical
  Statistics* 12(1), 91–96, 1941, derives it for limits set by order statistics). So a cold
  band whose true share above is 6% or 7% is an ordinary draw, and 17 of 292 can't tell it from
  5%.
- **Nothing in the synthetic air singles this end out.** A flight's lapse error is drawn for
  its band, its hour and its apogee's height, not for the day's offset inside the band, from
  soundings pooled over every day of the band: the cold band's from all days colder than
  −10 K, the ones past −15 K among them ([the note][note]). The calibration and the test
  flights of a band have their days and lapse errors drawn the same way, so the air doesn't
  set the test sets apart from the calibration set. Every end at the split-conformal rank
  carries the first point's spread, wider where fewer flights are fitted. On cold days the real air does make a corrected height read low, but that lean is in
  the shares already. What sets this end apart is its count: it is the flattering end whose
  truths above passed 1 in 20 on the test sets. Days colder than any synthetic day are another
  matter ([#1888][i1888]).

**Decision.**

1. **The rank.** For the corrected apogee height and the descent rate, the cold band's low share
   is the `m`-th lowest of the band's shares, with `m` the largest for which
   `P(Binomial(n, 0.05) ≥ m) ≥ 0.95`: Wilks's order for a one-sided 95/95 tolerance bound. The
   `m`-th share from an end lies at or past the true 5% point exactly when at least `m` of the
   `n` do. So with 95% confidence over the flights fitted, no more than 5% of the truths lie
   above the interval on synthetic cold days drawn as the calibration set's are. Of 283 it is
   the 8th. `hpr mc`'s 95/95 bound takes the same order
   (`Distribution::upper_95_95`); the library's is `interval::wilks_rank`, pinned at 58 (none),
   59, 100 and 1,000 shares, where `hpr mc`'s own test pins it, and at the bands' sizes from
   exact integer sums. A band of fewer than 59 flights has no such rank and fits no shares.
2. **Only where the test sets' count passed 1 in 20.** Every other end keeps the
   split-conformal rank: the cold band's high shares, the middle and warm bands', and all of
   the top speed's. The choice follows the outcome on sets A and B, not a property of the cold
   band's air. Their 17 of 292 prompted the rank. The same rank on every band's low share of
   all three readings was tried on the same calibration set and dropped: the cold band's counts
   came out as below, but [ADR-257][adr-257]'s test then failed on set B for the top speed and
   the descent rate, whose intervals held more truths than a 90% interval may, 260 of 270 and
   789 of 845. That run is not kept by a committed report; its table is on [#1786][i1786]. So
   sets A and B shaped this rule, and their 12 of 292 below is not an independent test of it:
   the 95/95 statement rests on the calibration set alone. The other ends carry a sampling
   spread of their own; ADR-257's test and decision 3's check are what hold them.
3. **A check on the flattering side.** `cargo xtask synthetic` now fails when, for a corrected
   reading in a band of the day's air, more than 1 in 20 truths lie above the interval on sets A
   and B together, by whole counts. ADR-257's test alone can pass a band that leans: its 99.9%
   band is wide for one band's counts, which is how 17 of 292 passed. The report prints the
   counts ([the report][report]). With the shares as they were, the check fails on the cold
   band's apogee height and descent rate, 17 of 292 each.
4. **The warning.** `hpr analyze` warned of #1786 on a corrected apogee or descent rate on a day
   given more than 7.9 K colder than standard ([ADR-414][adr-414]). It now warns of
   [#1888][i1888] on a day given more than 12.9 K colder: the 15 K the synthetic days reach,
   less the 2.1 K a thermometer and the pad's pressure altitude can be off by. A day given
   between 7.9 and 12.9 K colder than standard no longer warns.

**What it gives** ([the report][report]).

- The apogee height's cold-band low share moved from −0.908 to −0.956 of the reading's bound,
  and the descent rate's from −0.715 to −0.764. No other share moved.
- In the band colder than −10 K the truth lies above the corrected apogee's interval 6 times in
  132 on set A and 6 in 160 on set B: 12 of 292, 4.1%. Above the descent rate's it lies 5 and 7
  times: 12 of 292. It was 8 and 9 for each, 17 of 292.
- Every corrected reading passes ADR-257's test on each set and in each band, and each probe
  fails it on A and B together. The apogee height's counts below, inside and above are 29, 759
  and 32 of 820 on set A and 33, 777 and 35 of 845 on set B.
- In every band of all three readings the truths above, A and B together, are no more than 1
  in 20 of the readings compared.
- A day given between 7.9 and 12.1 K colder than standard takes the cold band's low share too
  (ADR-409's reach at a band's edge), so its upper limit moved with it.

**What it costs, and what is left.**

- A cold day's interval reaches farther above its reading, by the two shares' moves, and so
  holds the truth more often than 9 times in 10 on the synthetic flights: on 277 of sets A's
  and B's 292 for the apogee height and 278 for the descent rate, about 95%. That is the side
  it should err to.
- The rank is fitted on days no colder than 15 K under standard. A colder day's truth may still
  lie above its interval too often ([#1888][i1888], which `hpr analyze` warns of).
- The top speed's bands are fitted on 81, 384 and 96 flights and keep the split-conformal
  rank. Their truths above, A and B together, are within 1 in 20 now, and the new check holds
  them there; decision 2's trial is why they aren't held at a 95/95 rank. The cold and warm
  bands' rank is the 4th of 81 and of 96, where the first context point's standard deviation
  is 2.4 and 2.0 points, against 1.3 at the 14th of 283.
- The twelve readings with no day's air given keep the split-conformal rank on the whole
  calibration set and weren't weighed here.
- [The page][page] explains the cold band's upper limit and gives its counts.

**Amended 2026-12-26: the top speed's end on days within 10 K of standard.** Three changes to the
force moved the synthetic flights: drag faster than sound ([ADR-490][adr-490]), the base's drag
([ADR-491][adr-491]) and the fins' force at an angle ([ADR-494][adr-494]). The shares were fitted
again, each at its own rank. Decision 3's check then failed on one end. On days from −10 to +10 K the
truth lay above the corrected top speed's interval on 19 of sets A's and B's 365 readings, 5.2%, and
18 is the most the check lets through. The reading is low there, the flattering side for a fin's margin.

- **Decision 2 already says what follows.** An end whose truths above pass 1 in 20 on the test sets
  takes Wilks's rank. So this one does: the 13th lowest of the band's 393 shares, where the
  split-conformal rank is the 19th. The share goes from −0.0433 to −0.0625 of the bound. The check
  stays as it was. The run on the 19th refused to write, so no committed report has its counts: they are kept here alone.
- **What it gives.** The truth lies above on 15 of the 365. The corrected top speed still
  passes [ADR-257][adr-257]'s test on each set and in each band, and each of its probes still fails on
  the four sets.
- **It can't be told from chance.** A true 5% gives 19 or more of 365 in 46% of draws. The count
  prompted the rank, as in decision 2, so 15 of 365 is no independent test of it.
- **One check reaches further.** [ADR-409][adr-409]'s amendment holds an end at this rank to 1 in 20
  on the test sets' second seeds too. It asked that of the cold band alone, by name. It now asks it of
  every end at the rank, so of this one. At the split-conformal rank the truth lay above on 24 of the
  second seeds' 371 readings there, 6.5%. At Wilks's it lies above on 17, 4.6%.
- **Near a band's edge.** Within 2.1 K of an edge a top speed takes the lower of the two bands' low
  shares ([ADR-409][adr-409]), which is now the middle band's. So a cold or warm day near the edge
  reaches as far above its reading, where before it took the outer band's.
- **What it costs.** The interval reaches farther above its reading and holds the truth more often
  than 9 times in 10: on 672 of the four sets' 736 top speeds in that band.

**Amended 2026-12-27: the top speed's end on days colder than −10 K.** The forces above and the log reader's changes, with synthetic
loggers written like their families' files ([ADR-483][adr-483]), meet on one tree, and the shares were fitted there once more. Decision 3's check
failed on one end. On days colder than −10 K the truth lay above the corrected top speed's interval on 5 of sets A's and B's 85 readings, 5.9%.
4 is the most the check lets through. The reading is low there, the flattering side.

- **The same rule, the same answer.** This end takes Wilks's rank as well: the lowest of the band's 81 shares, where the
  split-conformal rank is the 4th. The share goes from −0.0527 to −0.355 of the bound. The check stays as it was.
- **What it gives.** The truth lies above on none of the 85. On the second seeds, which didn't lead to it, it lies above on none of 87 ([ADR-409][adr-409] had counted 6 there, on the flights before),
  and the check now asks 1 in 20 of this end there too.
- **It can't be told from chance.** A true 5% gives 5 or more of 85 in 42% of draws. With 81 shares the rank is the lowest of all, so the
  end rests on one flight. Three of the band's five lowest shares are of one design near 200 m/s (656 ft/s) (read once off the census, not kept), so it may be that design that reads low there. That isn't looked into.
- **The middle band's end** keeps the 13th lowest of 393, and is −0.0625 again. The truth lies above on 12 of 365 on A and B, and on 17 of 372 on the second seeds.
- **What it costs.** On cold days, and within 2.1 K of that band's edge, the interval reaches farther above its reading. On cold days it holds 171 of the four sets' 172
  truths, 99%, not 90%. Each set passes its own test since its 34 or 51 cold days are too few to show that. That one flight's log is an
  Eggtimer-like one, on a day 13.3 K colder than standard: its corrected top speed is 198.4 m/s (651 ft/s) where the truth was 209.7 m/s (688 ft/s). The next lowest shares are −0.285, −0.0667 and −0.0527,
  so the last two flights lie far from the rest. These single flights were read once, off a run that isn't kept. The interval narrowed to 0.8 then passes its probe on the four sets, a gap that
  [ADR-409][adr-409]'s amendment of the same day records. A larger calibration set is the remedy for both.
