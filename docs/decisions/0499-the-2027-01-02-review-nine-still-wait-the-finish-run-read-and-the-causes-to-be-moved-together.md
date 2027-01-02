# ADR-499: The 2027-01-02 review: nine measurements still wait, the one-finish run read, and the bias's causes to be moved together (2027-01-02)

- **Status:** accepted; promotes no milestone and tightens no target, by [ADR-413][adr-413]'s rule (decisions 1 and 2); reads the one-finish run that [ADR-444][adr-444] moved up against what that review wrote before it (decision 3); files [#2310][i-2310], every sized cause of the bias moved in one run, with its expected result written first, and [#2309][i-2309], out-of-date motor data, both P-high (decision 4); places four new ideas in the backlog (decision 5). The queue and every *done when* stay as they are.
- **Summary:** Nine promoted measurements against the logs still wait unstarted, so this review promotes none; no tolerance against logged flights is met three times inside, so it tightens none. HPR Sim's mean absolute apogee error on the private collection fell from 12.10% to 10.90%, below OpenRocket 24.12's 11.26% for the first time since the scoreboard began. The run with every outside part at one smooth finish gave both results the last review expected: the finish explains about half the gap between two groups of designs, and regular paint in the files hides part of the bias. So the drag HPR Sim leaves out is larger than the mean error alone suggests. The next test moves the three sized causes together, with a mean between +6% and +8% expected.

[queue]: ../ROADMAP.md#queue
[ideas]: ../research/ideas.md#the-2027-01-02-planning-review
[m1-14]: ../decisions-and-roadmap.md#m1-14
[m2-12]: ../decisions-and-roadmap.md#m2-12
[m2-15]: ../decisions-and-roadmap.md#m2-15
[m2-18]: ../decisions-and-roadmap.md#m2-18
[m2-20]: ../decisions-and-roadmap.md#m2-20
[m10-3]: ../decisions-and-roadmap.md#m10-3
[score]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[real]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md
[ranges]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/apogee-ranges.md
[bench]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/benchmark.md
[finish-run]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md#one-smooth-finish-on-every-part-issue-585
[sens]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md#what-the-bias-is-sensitive-to-issue-479
[i-585]: https://github.com/nrdptel/fusionspace-eridanus/issues/585
[i-2309]: https://github.com/nrdptel/fusionspace-eridanus/issues/2309
[i-2310]: https://github.com/nrdptel/fusionspace-eridanus/issues/2310
[adr-413]: 0413-the-2026-12-08-review-no-promotion-while-nine-measurements-wait.md
[adr-444]: 0444-the-2026-12-18-review-nine-still-wait-the-override-split-read-and-the-finish-test-moved-up.md
[adr-470]: 0470-work-that-is-ready-goes-first-in-the-queue.md
[adr-490]: 0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md
[adr-491]: 0491-the-flat-base-held-to-its-measurements.md
[adr-494]: 0494-fins-at-large-angles.md
[mass]: ../research/as-built-mass-growth.md
[glossary-bias]: ../glossary.md#bias

**Context.** [ADR-413][adr-413] set when a review may raise the bar on accuracy against real
flights. It promotes a measurement against the logs only while fewer than three of those that
reviews promoted from 2026-11-11 on wait unstarted. It tightens a tolerance against logged
flights only once the tolerance is met three times inside. Otherwise it records that it can do
neither and gives the count.

Since [ADR-444][adr-444] the [scoreboard][score] moved for the first time since 2026-11-28. Nearly
all of it came with one merge of [M1.14][m1-14]'s: the drag of pointed noses and airfoil fins
faster than sound ([ADR-490][adr-490]), the flat base held to its measurements
([ADR-491][adr-491]) and fins at large angles ([ADR-494][adr-494]). The private collection is a set
of other people's designs, each paired with a log of its flight, of which only aggregates are
published:

| over the logged flights | 2026-12-18 | 2027-01-02 | OpenRocket 24.12 |
|---|---:|---:|---:|
| collection, 60 flights: mean absolute error | 12.10% | 10.90% | 11.26% |
| collection: [bias][glossary-bias], the mean with its sign | +8.01% | +6.22% | +6.72% |
| its 23 held-out flights: mean absolute error | 16.33% | 14.50% | 14.98% |
| its 23 held-out flights: bias | +13.54% | +11.28% | +11.68% |
| public, 12 flights: mean absolute error | 8.83% | 9.37% | 9.26% |
| public: bias | −4.61% | −5.41% | −6.02% |

The two sets pull opposite ways: HPR Sim reads the public flights low and the collection high. More
drag helped one and hurt the other, so no single change of drag can bring both to zero.

**Decision.**

1. **No milestone is promoted: nine wait.** [M2.12][m2-12] to [M2.20][m2-20], the nine measurements
   against the logs that the reviews from 2026-11-11 to 2026-12-04 promoted, are at places 12 to 20
   of [the queue][queue], where [ADR-470][adr-470] put them. None has started.
2. **No target is tightened.** None of the bars against logged flights is met three times inside:

   | bar | where it stands on 2027-01-02 |
   |---|---|
   | the [scoreboard][score]'s check | no tolerance; it holds the collection's error, bias and two ranges by the calibration half's values, which are now the better ones of 2027-01-02 |
   | the public flights' mean absolute apogee error, 5% | 9.37% over 12 flights ([the report][real]) |
   | a public flight's climb within 3% of its apogee | the largest of 7 is 7.30% ([the report][real]) |
   | release 0.3's targets on the 23 held-out flights ([M10.3][m10-3]) | the mean absolute error below OpenRocket 24.12's is met, 14.50% against 14.98%; the bias within 3% isn't, at +11.28% ([the scoreboard][score]) |
   | the apogee ranges, each level inside its 95% bounds | both now met, on all 60 (38.33% and 85.00%) and on the 23 held out (30.43% and 82.61%); each is a test at a stated confidence, not a tolerance ([the report][ranges]) |

   Two of these are newly met, and neither is safe yet. The held-out lead is 0.48 points and no
   interval has been taken on it; on the public flights the interval on the two programs'
   difference holds zero ([the benchmark][bench]). And a right 50% range leaves a quarter of its
   logs below it, where 41.67% of all 60 fall: the ranges still sit too high.
3. **The one-finish run, read against what ADR-444 wrote before it.** [#585][i-585] flew every
   flight again with every outside part at 5 µm, a good sprayed paint. Each figure is [the
   report's][finish-run] today:

   | the design's widest mass override | flights | mean error, as filed | mean error, every part at 5 µm |
   |---|---:|---:|---:|
   | a stage's, covering its parts | 34 | +10.56% | +13.83% |
   | no stage's override covering its parts | 26 | +0.54% | +8.64% |
   | all | 60 | +6.22% | +11.58% |

   - **The gap between the two groups narrowed by 2.3 points or more, as expected.** It goes from
     10.02 points to 5.19. So the finish the files state accounts for about half of it. The other
     half isn't the finish: it is the override, or the two sources most of the first group comes
     from, and this split can't tell which.
   - **The bias rose, as expected,** by 5.36 points. The files at regular paint, 60 µm, have been
     hiding part of it. This is a sensitivity run: no flight's own finish is known to be 5 µm, and
     no default of HPR Sim changes.
   - **What it means.** ADR-444 named this outcome: the drag HPR Sim leaves out is larger than the
     mean error suggests, which the drag in the coast ([M2.15][m2-15]) and the top speed
     ([M2.18][m2-18]) will read.
4. **Two issues are filed as P-high.**
   - **[#2310][i-2310]: every sized cause in one run.** The report moves one input at a time. This
     run moves three, each by the size a source gives it: the finish at 5 µm, the mass without
     motors up by 6.8%, the median growth of built rockets ([the note][mass]), and each motor held to
     its certified total impulse. **Expected, written before it is flown: a mean between +6% and
     +8%. Inference:** from +11.58%, the mass takes about 3.8 points (at [the report's][sens] 2.78
     for 5%), and the motors about 0.7 (the collection's fly a mean 0.62% over their certified
     totals, and 1% is worth about 1.1 points), which leaves +7.1%. So the truer finish should give
     back what mass and motors take away. It adds the three moves as if none changed another, which
     the run tests. If it lands there, the missing drag comes ahead of more work on mass. Under +6%,
     the moves don't simply add. Over +8%, one of the three sizes is wrong for these rockets.
   - **[#2309][i-2309]: motor data out of date.** The National Association of Rocketry's newer
     totals for small Estes motors are on ThrustCurve.org, and some of the curves HPR Sim bundles
     are still the old ones: a C6 flies 27% over its certified total. Sixteen larger motors fly the
     weight left after burnout as their propellant mass. Both read the apogee high for most
     rockets, the side that flatters a waiver's ceiling.
5. **Four new ideas are placed in the backlog** ([the 2027-01-02 section][ideas]), each with its
   user, its workflow, what it moves and a *done when*:
   - every sized cause of the bias moved at once, which is #2310;
   - the mass a motor keeps after burnout, held to the weight its certifier measured;
   - one team's whole season, each flight predicted before its apogee is read;
   - another tool's reading of the same flights beside ours.

**What doesn't change.** No *done when* is loosened or added to, no check is added, and no
tolerance against another simulator is changed. The queue keeps its order.

**Consequences.** The issue work takes #2309 and #2310 before the P-low issues. #2309 comes first:
it changes the motors that #2310's run holds to their certified totals. Neither #2310's run nor the
one it follows changes a default. The review after it reads the result against decision 4. The next
promotion waits until fewer than three of the nine are unstarted.
