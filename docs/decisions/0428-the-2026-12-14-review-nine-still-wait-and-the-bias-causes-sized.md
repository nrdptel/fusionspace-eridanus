# ADR-428: The 2026-12-14 review: nine measurements still wait, no bar to tighten, and the bias's causes sized so far (2026-12-14)

- **Status:** accepted; promotes no milestone and tightens no target, by [ADR-413][adr-413]'s rule (decisions 1 and 2); records what the research since 2026-12-08 says of the collection's apogee bias (decision 3); moves [#479][i-479], the bias split by a weighed mass, ahead of the other issues (decision 4); places three new ideas in the backlog (decision 5). The queue and every *done when* stay as they are.
- **Summary:** Nine promoted measurements against the logs wait unstarted, so by ADR-413 this review promotes none; no tolerance against logged flights is met, so it tightens none. What changed is what is known of the collection's +8.01% apogee bias. Notes merged since ADR-413 size four candidate causes: the coast's angle of attack, the rail's lean and the turn off the rail are each a point or less, while built rockets' extra mass could be 27% to 77% of it if files weigh nothing. About half the files override a whole stage's mass, the usual mark of a weighing. Splitting the flights by that override, open since October, is the cheapest test of the largest cause left and now leads the issues.

[queue]: ../ROADMAP.md#queue
[ideas]: ../research/ideas.md#the-2026-12-14-planning-review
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

**Context.** [ADR-413][adr-413] set when a review may raise the bar on accuracy against real
flights. It promotes a measurement against the logs only while fewer than three of those that
reviews promoted from 2026-11-11 on wait unstarted. It tightens a tolerance against logged
flights only once the tolerance is met three times inside. Otherwise it records that it can do
neither and gives the count.

No number on the [scoreboard][score] has changed since 2026-11-28; since ADR-413 the page has
only gained a list of the open issues that bear on its numbers. The work since 2026-12-08 was
release 0.2's warnings ([M10.2][m10-2]). On the private collection's 60 logged flights, HPR
Sim's apogees still average +8.01% above the logs, and OpenRocket 24.12's +6.72% ([the
collection's report][fixture]). The collection is a set of other people's designs, each paired
with a log of its flight, of which only aggregates are published. On the calibration half's
12 flights that the method can predict from the boost, [the boost report][boost] puts +8.93 of
the forward simulation's +8.92 points of mean error before the cut. The forward simulation is
the one flown from the design file before any log is read. The cut comes just after the motor
burns out, so nearly all of the error is made in the climb under power.

**Decision.**

1. **No milestone is promoted: nine wait.** [M2.12][m2-12] to [M2.20][m2-20], the nine
   measurements against the logs that the reviews from 2026-11-11 to 2026-12-04 promoted, are at
   places 5 to 13 of [the queue][queue], and none has started: none of their parts is checked off
   and no merge names one. ADR-413 allows a promotion only while fewer than three wait.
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
   figure is the note's, read on 2026-12-14:

   | candidate cause | what the note found | share of the +8.01% |
   |---|---|---|
   | a steady angle of attack in the coast ([note][coast]) | the whole bias would need 3.2° or more; the accelerometers read 0.56° at the median and 2.6° at worst on 23 of the collection's flights | little, if any |
   | the rail's lean from vertical ([note][tilt]) | a median of 1.4° on the collection's 10 flights whose altimeter measured it, 5° in flight reports | a tenth or less |
   | the turn into the wind off the rail ([note][turn]) | real rockets turn about as far as the wind's angle at rail exit, near twice what HPR Sim turns | about a point |
   | built rockets heavier than their files ([note][mass]) | a median of +6.8% of the mass without motors over 23 pairs; through [the published elasticities][bias], the files read 2.2% to 6.1% high | 27% to 77%, if the files weigh nothing |

   The last row's condition can be read from the files alone. On 2026-12-14 this review read the
   design files of the collection's 83 tier-A flights, all OpenRocket files (the 60 compared are
   among them), without reading any apogee or error (`scripts/collection-mass-overrides.py` prints
   the counts). Of the 83, 23 override a stage's mass with its parts included, and 23 more override
   a stage's mass in a file format older than that option (1.2 to 1.7). Four override an assembly's
   mass with its parts, 32 override parts only and 1 overrides nothing. About half override a whole
   stage's mass, the usual mark of a weighing, so a split of the bias by it has two groups of
   workable size.
4. **[#479][i-479] moves from P-low to P-high.** Open since 2026-10-11, it asks for the bias
   split by whether the design overrides the whole rocket's mass, beside two sensitivity runs. By decision 3
   that split is the cheapest test of the largest cause left, and the issue cycles take P-high
   issues first. Its *done when* doesn't change. The two choices that must be fixed before its
   errors are read are on the issue: how a stage override in an older file is read, and whether
   an override of parts that covers most of the airframe counts as weighed. If the bias survives
   in the weighed group, mass is not its main cause, and the ideas that rest on it fall back.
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

**Consequences.** If #479's split shows the unweighed group reading high by about the size
decision 3 expects, the next gain on the scoreboard can come from the mass HPR Sim flies an
unweighed file at, which no queued milestone changes; a later review would then place that ahead
of the work on the flight off the rail ([M1.14][m1-14]). If it shows no difference, the forward
error made before the cut points at the motor's delivered impulse or the drag in the climb, which
the measurements of the speed off the rail ([M2.14][m2-14]) and the top speed ([M2.18][m2-18])
read; the review after release 0.2 that ADR-413 asks to weigh the nine's place would start there.
