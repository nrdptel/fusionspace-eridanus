# ADR-444: The 2026-12-18 review: nine measurements still wait, the split by mass override read, and the finish test moved up (2026-12-18)

- **Status:** accepted; promotes no milestone and tightens no target, by [ADR-413][adr-413]'s rule (decisions 1 and 2); reads the split [ADR-428][adr-428] asked for against the two outcomes it named (decision 3); moves [#585][i-585], the collection flown at one smooth finish, to P-high, with what the review expects of it written before it runs (decision 4); places three new ideas in the backlog (decision 5). The queue and every *done when* stay as they are.
- **Summary:** Nine promoted measurements against the logs wait unstarted, so this review promotes none; no tolerance against logged flights is met, so it tightens none. The split ADR-428 moved up has run. The flights whose design files override a whole stage's mass read +12.50% high on average, the others +2.15%: the gap runs the opposite way to the one a heavier built rocket predicts. The two groups also differ in the surface finish their files state. Flying every flight at one finish is the cheapest test of that, and it moves to P-high with its expected result recorded first.

[queue]: ../ROADMAP.md#queue
[ideas]: ../research/ideas.md#the-2026-12-18-planning-review
[ideas-12-14]: ../research/ideas-accuracy-3.md#from-the-2026-12-14-planning-review-adr-428
[m1-14]: ../decisions-and-roadmap.md#m1-14
[m2-12]: ../decisions-and-roadmap.md#m2-12
[m2-15]: ../decisions-and-roadmap.md#m2-15
[m2-18]: ../decisions-and-roadmap.md#m2-18
[m2-20]: ../decisions-and-roadmap.md#m2-20
[m10-2]: ../decisions-and-roadmap.md#m10-2
[score]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[real]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md
[ranges]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/apogee-ranges.md
[fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md
[sens]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md#what-the-bias-is-sensitive-to-issue-479
[i-479]: https://github.com/nrdptel/fusionspace-eridanus/issues/479
[i-585]: https://github.com/nrdptel/fusionspace-eridanus/issues/585
[i-1878]: https://github.com/nrdptel/fusionspace-eridanus/issues/1878
[i-2035]: https://github.com/nrdptel/fusionspace-eridanus/issues/2035
[adr-413]: 0413-the-2026-12-08-review-no-promotion-while-nine-measurements-wait.md
[adr-428]: 0428-the-2026-12-14-review-nine-still-wait-and-the-bias-causes-sized.md
[mass]: ../research/as-built-mass-growth.md
[finish]: ../research/hobby-finish-roughness.md
[early]: ../research/early-deployment-bias.md
[glossary-bias]: ../glossary.md#bias

**Context.** [ADR-413][adr-413] set when a review may raise the bar on accuracy against real
flights. It promotes a measurement against the logs only while fewer than three of those that
reviews promoted from 2026-11-11 on wait unstarted. It tightens a tolerance against logged
flights only once the tolerance is met three times inside. Otherwise it records that it can do
neither and gives the count.

No number on the [scoreboard][score] has changed since 2026-11-28. The work since
[ADR-428][adr-428] was again mostly release 0.2's warnings ([M10.2][m10-2]). On the private
collection's 60 logged flights, HPR Sim's apogees still average +8.01% above the logs (the
[bias][glossary-bias], the error's mean with its sign), and OpenRocket 24.12's +6.72% ([the
collection's report][fixture]). The collection is a set of other people's designs, each paired
with a log of its flight, of which only aggregates are published.

ADR-428 sized four candidate causes of that bias. The largest was built rockets flying heavier
than their design files, and its cheapest test was [#479][i-479]: split the flights by whether
the file overrides a whole stage's mass, as OpenRocket's guides advise for a weighed rocket.
ADR-428 moved #479 to P-high and named two outcomes. If the files with no such override read
high by about 2.1 to 6.2 points, mass is the lever. If the bias holds where a stage's mass is
overridden, under-counted mass is not its main cause. #479's change merged on 2026-12-15 (UTC),
and [its section of the report][sens] gives the result.

**Decision.**

1. **No milestone is promoted: nine wait.** [M2.12][m2-12] to [M2.20][m2-20], the nine measurements
   against the logs that the reviews from 2026-11-11 to 2026-12-04 promoted, are at places 5 to 13
   of [the queue][queue]. None has started: none of their parts is checked off and no increment
   of them has merged. ADR-413 allows a promotion only while fewer than three wait.
2. **No target is tightened: the bars stand where ADR-428 found them.** Read again on
   2026-12-18, each bar gives the same figures:

   | bar | where it stands on 2026-12-18 |
   |---|---|
   | the [scoreboard][score]'s check | no tolerance; it holds the collection's error, bias and two ranges by the calibration half's values, as before |
   | the public flights' mean absolute apogee error, 5% | 8.83% over 12 flights ([the report][real]) |
   | a public flight's climb within 3% of its apogee | the largest of 7 is 6.80% ([the report][real]) |
   | release 0.3's held-out targets | 16.33% against OpenRocket 24.12's 14.98%, and +13.54%, over 23 flights |
   | the apogee ranges, each level inside its 95% bounds | 50%: missed on all 60 (30.00%) and on the 23 held out (21.74%); 90%: met on both (83.33%, 78.26%), a test at a stated confidence, not a tolerance ([the report][ranges]) |

   For the public flights' 5%, a tightening still needs a mean of 1.66% or less.
3. **The split by mass override, read against ADR-428's two outcomes.** Every figure is [the
   report's][sens]:

   | the design's widest mass override | flights | mean error | mean absolute error |
   |---|---:|---:|---:|
   | a stage's, covering its parts | 34 | +12.50% | 15.35% |
   | no stage's override covering its parts | 26 | +2.15% | 7.84% |

   - **The first outcome did not happen.** The files with no stage's override don't read 2.1 to
     6.2 points higher than the others. They read 10.35 points lower. So this review does not
     place work on the mass an unweighed file is flown at ahead of the flight off the rail
     ([M1.14][m1-14]), as ADR-428 said a later review would if the first outcome held.
   - **The second outcome is not settled either.** None of the 34 files says its override was
     weighed, so the split can't show that the bias holds on weighed rockets. And 23 of the 34
     flights come from two sources, teams or fliers, whose high errors [the note on early
     deployments][early] traces to their rockets. The split can't tell the override from the
     source.
   - **Mass alone can't carry the bias.** The report flies each flight again with one input
     moved. On these rockets the apogee falls 0.524% for each 1% more mass without motors, and
     the whole +8.01% would take +14.0%. Built rockets fly a median of +6.8% heavier than
     their files over 23 pairs ([the note][mass]; its pairs feed [#1878][i-1878]). **Inference:**
     at the collection's own rate that growth is worth about 3.6 points (6.8 × 0.524), and
     only if no file were weighed.
   - **The two groups differ in finish too.** The report pools the two sources and counts the
     outside parts (nose, body tubes, transitions, fins, lugs and rail buttons) of their distinct
     designs. Of the two sources' 52 outside parts, 2 fly regular paint (4%): 60 µm, the finish
     a part takes when its file states none. Of the other flights' 236, 176 do (75%). HPR Sim
     flies a part at the finish its file states, and a rougher finish means more friction and
     a lower apogee. A file doesn't say whether its finish was chosen or left.
4. **[#585][i-585] moves from P-low to P-high.** Open since 2026-10-16, it asks the collection's
   report for two more runs, each once: every outside part at 5 µm, and every outside part at
   0.5 µm. At one finish for every flight, the two groups no longer differ in it. The first item
   of [#2035][i-2035], the follow-ups to #479, asks for the same run. #585's *done when* doesn't
   change. What the review expects of the 5 µm run, written before it is flown:
   - **The gap between the two override groups narrows by 3.5 to 5.0 points of its 10.35.**
     **Inference:** on six probe designs, stating 60 µm in place of 20 µm, the next finish
     smoother, lowered HPR Sim's apogee by about 5 to 7 points ([the note on hobby
     finishes][finish], its section 5). The two groups of sources differ by 71 points in the
     share of their outside parts at regular paint (75% less 4%). 71% of 5 to 7 points is 3.5 to
     5.0. This is a rough size: it takes the override groups to differ as the source groups do,
     a polished part as a smooth one, and the probes' move as these rockets'.
   - **The collection's bias rises above +8.01%.** Every part at 5 µm is smoother than most files
     state, so most flights fly higher. The note expects a painted rocket to fly roughly 3% to
     8% higher than the 20 µm model puts it, and so further above the 60 µm one.
   - **What each result would mean.** If the gap narrows by 3.5 points or more, the finish a file
     states separates the groups, and the rougher files have been hiding part of the bias. The
     drag HPR Sim leaves out is then larger than +8.01% suggests on every source, which the
     measurements of the drag in the coast ([M2.15][m2-15]) and the top speed ([M2.18][m2-18])
     read. If it narrows by less, the two sources' rockets differ from their files in some
     other way, and a mean with each source counted once says more than the flight-weighted one.
5. **Three new ideas are placed in the backlog** ([the 2026-12-18 section][ideas]), each with its
   user, its workflow, the number it moves and a *done when*:
   - the motor a log shows, held to the motor the design file names, before a flight is compared;
   - the descent rate with the drogue's drag left out, beside the plain sum, for a rocket that
     lands under both canopies ([M2.12][m2-12]);
   - the apogee ranges' shares with each design counted once.

   [The 2026-12-14 idea][ideas-12-14] of centering the ranges' mass on how much heavier built
   rockets fly rested on the unweighed files reading high. They don't, so it stays in the
   backlog behind #585's run.

**What doesn't change.** No *done when* is loosened or added to, no check is added, and no
tolerance against another simulator is changed. The queue keeps its order. #585's text stays as
it is; only its priority label moves.

**Consequences.** The issue work takes #585 before the P-low issues. Its two runs change no
default of HPR Sim and no number on the scoreboard: they are sensitivity runs, as #479's were.
The review after them reads the 5 µm run against decision 4. Until then no single cause sized
so far reaches the +8.01%: the turn off the rail is worth about a point, the rail's lean under
a point, and as-built mass about 3.6 points at the collection's own rate, on files that weigh
nothing. If the nine still wait unstarted
when release 0.2 is out, the planning review after it asks, as ADR-413 said, whether some of
them belong ahead of [M1.14][m1-14]'s later parts.
