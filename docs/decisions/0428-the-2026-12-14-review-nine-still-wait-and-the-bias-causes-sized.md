# ADR-428: The 2026-12-14 review: nine measurements still wait, no bar to tighten, and the bias's causes sized so far (2026-12-14)

- **Status:** accepted; promotes no milestone and tightens no target, by [ADR-413][adr-413]'s rule (decisions 1 and 2); records what the research since 2026-12-08 says of the collection's apogee bias (decision 3); moves [#479][i-479], the bias split by a weighed mass, to P-high (decision 4); places three new ideas in the backlog (decision 5). The queue and every *done when* stay as they are.
- **Summary:** Nine promoted measurements against the logs wait unstarted, so by ADR-413 this review promotes none; no tolerance against logged flights is met, so it tightens none. What changed is what is known of the collection's +8.01% apogee bias. Notes since ADR-413 size four candidate causes: the coast's angle of attack, the rail's lean and the turn off the rail are each a point and a half or less, while built rockets' extra mass could be 27% to 77% of it if no file is weighed. 46 of the 83 files override a whole stage's mass, as OpenRocket's guides advise for a weighed rocket. Splitting the flights by that override, the cheapest test of the largest candidate, moves to P-high.

[queue]: ../ROADMAP.md#queue
[ideas]: ../research/ideas-accuracy-3.md#from-the-2026-12-14-planning-review-adr-428
[m1-14]: ../decisions-and-roadmap.md#m1-14
[m2-12]: ../decisions-and-roadmap.md#m2-12
[m2-13]: ../decisions-and-roadmap.md#m2-13
[m2-14]: ../decisions-and-roadmap.md#m2-14
[m2-16]: ../decisions-and-roadmap.md#m2-16
[m2-18]: ../decisions-and-roadmap.md#m2-18
[m2-20]: ../decisions-and-roadmap.md#m2-20
[m10-2]: ../decisions-and-roadmap.md#m10-2
[score]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[real]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md
[ranges]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/apogee-ranges.md
[fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md
[boost]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/collection-boost.md
[i-479]: https://github.com/nrdptel/fusionspace-eridanus/issues/479
[adr-240]: 0240-the-scoreboard.md
[adr-413]: 0413-the-2026-12-08-review-no-promotion-while-nine-measurements-wait.md
[coast]: ../research/coast-steady-angle-of-attack.md
[tilt]: ../research/rail-tilt-as-flown.md
[turn]: ../research/weathercock-turn-as-flown.md
[mass]: ../research/as-built-mass-growth.md
[bias]: ../research/apogee-bias.md
[glossary-bias]: ../glossary.md#bias
[adr-095]: 0095-the-single-pre-1-9-override-flag-read-as.md

**Context.** [ADR-413][adr-413] set when a review may raise the bar on accuracy against real
flights. It promotes a measurement against the logs only while fewer than three of those that
reviews promoted from 2026-11-11 on wait unstarted. It tightens a tolerance against logged
flights only once the tolerance is met three times inside. Otherwise it records that it can do
neither and gives the count.

No number on the [scoreboard][score] has changed since 2026-11-28; since ADR-413 the page has
only gained a list of the open issues that bear on its numbers. The work since 2026-12-08 was
mostly release 0.2's warnings ([M10.2][m10-2]). On the private collection's 60 logged flights,
HPR Sim's apogees still average +8.01% above the logs (the [bias][glossary-bias], the error's
mean with its sign), and OpenRocket 24.12's +6.72% ([the collection's report][fixture]). The
collection is a set of other people's designs, each paired with a log of its flight, of which
only aggregates are published. The forward simulation is the one flown from the design file
before any log is read. On the 12 flights of the calibration half, the flights not held out,
that [the boost report][boost] can predict from the boost, it reads +8.92% high on average;
cutting each log just after burnout and predicting from there removes +8.93 points of that (on
the 9 held-out flights, +14.32 of +15.73). So nearly all of the miss is made in the climb up to
just after burnout.

**Decision.**

1. **No milestone is promoted: nine wait.** [M2.12][m2-12] to [M2.20][m2-20], the nine measurements
   against the logs that the reviews from 2026-11-11 to 2026-12-04 promoted, are at places 5 to 13
   of [the queue][queue], and none has started: none of their parts is checked off and no increment
   of them has merged, though notes since then size inputs for some. ADR-413 allows a promotion
   only while fewer than three wait.
2. **No target is tightened: the bars stand where ADR-413 found them.** Read again on
   2026-12-14, each bar in ADR-413's decision 2 gives the same figures:

   | bar | where it stands on 2026-12-14 |
   |---|---|
   | the [scoreboard][score]'s check ([ADR-240][adr-240]) | no tolerance; it holds the collection's error, bias and two ranges by the calibration half's values, as before |
   | the public flights' mean absolute apogee error, 5% | 8.83% over 12 flights, 9 of them outside 5% ([the report][real]) |
   | a public flight's climb within 3% of its apogee | the largest of 7 is 6.80% ([the report][real]) |
   | release 0.3's held-out targets | 16.33% against OpenRocket 24.12's 14.98%, and +13.54%, over 23 flights |
   | the apogee ranges, each level inside its 95% bounds | 50%: missed on all 60 (30.00%) and on the 23 held out (21.74%); 90%: met on both (83.33%, 78.26%), a test at a stated confidence, not a tolerance ([the report][ranges]) |

   The decision records merged since ADR-413 add warnings by issue number and bounds judged on
   synthetic flights, and no bar against logged flights. ADR-413's decision 3 still says what
   reopens each way; for the public flights' 5% a tightening needs a mean of 1.66% or less.
3. **The collection's bias, by cause, as the research since 2026-12-08 has sized it.** Each
   figure is the note's, read on 2026-12-14 and rounded outward:

   | candidate cause | what the note found | share of the +8.01% |
   |---|---|---|
   | a steady angle of attack in the coast ([note][coast]) | the whole bias would need 3.2° or more; the accelerometers read 0.56° at the median and 2.6° at worst on 23 of the collection's flights, read at the note's K = 20 | little, if any |
   | the rail's lean from vertical ([note][tilt]) | a median of 1.4° on the collection's 10 flights whose altimeter measured it, 5° in flight reports | 2% to 8%, up to 11% (0.15 to 0.86 points) |
   | the turn into the wind off the rail ([note][turn]) | real rockets turn about as far as the wind's angle at rail exit, near twice what HPR Sim turns | about an eighth (0.7 to 1.4 points on a demo design) |
   | built rockets heavier than their files ([note][mass]) | a median of +6.8% of the mass without motors over 23 pairs; through [the published elasticities][bias] (0.32% to 0.90% of apogee lost per 1% of dry mass), the files read 2.1 to 6.2 points high | 27% to 77% if no file is weighed, less in proportion to the files that are |

   The last row's condition can be read from the files alone. On 2026-12-14 this review read the
   design files of the collection's 83 tier-A flights whose design is an OpenRocket file (the 60
   compared are among them), without reading any apogee or error;
   `scripts/collection-mass-overrides.py` prints the counts. Whether an override covers the parts
   inside is read as OpenRocket 24.12 reads it, older files' single flag included
   ([ADR-095][adr-095]):

   | the widest mass override in the file | files | of the 72 flights the manifest doesn't exclude |
   |---|---:|---:|
   | a stage's, covering its parts | 46 | 40 |
   | an assembly's, covering its parts | 8 | 7 |
   | parts only | 28 | 24 |
   | none | 1 | 1 |

   OpenRocket's guides tell users to match a weighed rocket with a stage-level override ([the
   note][mass]), so a stage override is the likeliest mark of a weighing, though a file can carry
   one from a catalog's figure too. A split by it has two groups of workable size.
4. **[#479][i-479] moves from P-low to P-high.** Open since 2026-10-11, it asks for the bias split
   by whether the design overrides the whole rocket's mass, beside its sensitivity runs. By
   decision 3 that split is the cheapest test of the largest candidate sized so far, and it joins
   the P-high issues, worked before the P-low ones. Its *done when* doesn't change. How a stage
   override in an older file is read is settled by its flag (decision 3); one choice must still be
   fixed before its errors are read, and is on the issue: whether an override of parts that covers
   most of the airframe counts as weighed. If the bias survives in the weighed group, mass is not
   its main cause, and the ideas that rest on it fall back.
5. **Three new ideas are placed in the backlog** ([the 2026-12-14 section][ideas]), each with its
   user, its workflow, the number it moves and a *done when*:
   - the apogee ranges' mass, centered on how much heavier built rockets fly than their files;
   - a wind read at the pad, grown with height by the measured daytime profile, for the landing
     points ([M2.13][m2-13]);
   - part of the last flight's miss carried to the next, where the whole ratio overcorrects
     ([M2.16][m2-16]).

**What doesn't change.** No *done when* is loosened or added to, no check is added, and no
tolerance against another simulator is changed. The queue keeps its order. #479's text stays as
it is; only its priority label moves.

**Consequences.** If #479's split shows the unweighed group reading high by about the 2.1 to 6.2
points decision 3 expects, the next gain on the scoreboard can come from the mass HPR Sim flies
an unweighed file at, which no queued milestone changes; a later review would then place that
ahead of the work on the flight off the rail ([M1.14][m1-14]). If it shows no difference, the
forward error made before the cut points at the motor's delivered impulse or the drag in the
climb, which the measurements of the speed off the rail ([M2.14][m2-14]) and the top speed
([M2.18][m2-18]) read; the review after release 0.2 that ADR-413 asks to weigh the nine's place
would start there.
