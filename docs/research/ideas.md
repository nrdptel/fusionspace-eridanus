# Ideas backlog

Every idea from Neer's 2026-10-03 review of the project, where he accepted all of each research pass, plus his own, custom
ejection charge sizing. Ideas live here, not in the roadmap ([ADR-144, that review's decisions][adr-144]). This page holds
the rules and the scope questions; the ideas themselves are in the theme notes below, one line each.

## Tiers

- **NEXT**: feeds a queued milestone: [M4.5, flying a `.ork` as saved][m4-5] or [M1.14, accuracy inside the envelope][m1-14].
  Only these are in the roadmap already.
- **SOON**: the phase after the queue; most attach to an existing milestone, such as [M6.3, competition rules][m6-3], [M6.4,
  airbrakes][m6-4] or the flight-log milestones [M7.1][m7-1] to [M7.4][m7-4].
- **LATER**: the UI phase, community features and moonshots.
- **MAINTAINER'S CALL**: money, outreach, accounts or a change of scope. Listed below, for the maintainer to decide.
- **PROMOTED**: moved into the roadmap, with the milestone named, such as [M8.3, CAD interop][m8-3] from Neer's own idea of
  the same day.

## Promotion rule

An idea moves into the roadmap only with a named user, the workflow it serves and a *done when*. At most 3 user-facing
surfaces are in progress at once. Safety-relevant outputs follow the guardrails in [ADR-144][adr-144]: estimates with ranges,
never a go/no-go; the range safety officer (RSO) and the safety code decide; charge sizing always says "ground test first";
each safety number has a test pinning which way it errs.

## Theme notes

[Pad, range and recovery hardware](ideas-pad-and-recovery.md); [avionics](ideas-avionics.md); [design, build, physics and
trust](ideas-design-and-physics.md); [flight data](ideas-flight-data.md); [competitions, certification and club
operations](ideas-competitions-and-clubs.md); [developer ecosystem, UI and moonshots](ideas-ecosystem-and-ui.md); [accuracy
against real flights](ideas-accuracy.md) and [its continuation](ideas-accuracy-2.md) and [third part](ideas-accuracy-3.md).

## The suite's new lines and the second pass (2026-10-04)

PROMOTED to the roadmap's Phase 9, after release 1.0 ([ADR-162, the suite and its releases][adr-162]): a motor designer, a
recovery designer for custom parachutes, and avionics. Their research: [propulsion](suite-propulsion.md),
[parachutes](suite-parachutes.md), [avionics](suite-avionics.md). PROMOTED by [ADR-163, the second pass][adr-163]: Student
Launch and IREC submission packs, a declared apogee with its bound and a ballast solver (M6.6); ejection-charge sizing (M6.7);
Monte Carlo from the CLI and Python (M4.6); pad day on a phone (M9.4).

## Neer's 2026-10-06 ideas and 2026-10-07 field tools, guides and parts catalog

Placed by [ADR-191, the 2026-10-06 ideas][adr-191], [ADR-194, the field tools][adr-194], [ADR-195, the guides][adr-195] and
[ADR-196, the product guides][adr-196]; the ideas are in [avionics](ideas-avionics.md#neers-2026-10-06-ideas), [competitions
and clubs](ideas-competitions-and-clubs.md#neers-2026-10-07-field-tools) and [the ecosystem
note](ideas-ecosystem-and-ui.md#neers-2026-10-07-guides-and-product-guides). The parts catalog's ideas were placed by
[ADR-197, the parts catalog][adr-197]; research in [parts catalog](parts-catalog.md).

- PROMOTED: a catalog of hpr's own beside OpenRocket's, every value sourced and dated; search, a parts list to buy from,
  parachutes with their Cd's area, motor hardware, more makers (M5.6a to M5.6d); a part picker in the editor (M9.1).
- LATER: masses flyers measure, sent in with their scale's resolution.
- LATER: a "vendor confirmed" flag for data a maker sends.
- LATER: live prices through `hpr-net`, cached and dated.
- LATER: regional vendors (Klima, Wizard Rockets); parts that fit `.orc` offered upstream.

## Earlier planning reviews (2026-10-08 to 2026-12-14)

PROMOTED: OpenRocket's newest release as the bar ([M2.3c3][m2-3c3]), the gap to it by cause ([ADR-226][adr-226]) with
OpenRocket's supersonic ogive drag as its own cause ([M2.3c6][m2-3c6], [ADR-273][adr-273]), apogees past Mach 1
([M2.3c7][m2-3c7], [ADR-236][adr-236]), Student Launch's limits by requirement number ([M6.3][m6-3], [ADR-246][adr-246]), the
post-flight comparison ([M7.2][m7-2], [M7.3][m7-3], [ADR-257][adr-257]), fin flutter held to measurement ([M2.11][m2-11],
[ADR-279][adr-279]). The rest moved to the [theme notes](#theme-notes). To flight data and the ecosystem: the four each of
2026-10-20 ([ADR-286][adr-286]), 10-24 ([ADR-289][adr-289]) and 10-28 ([ADR-303][adr-303]), and the five of 10-31
([ADR-310][adr-310], [ADR-311][adr-311]), which promoted every flight OpenRocket flies, [M2.3c9][m2-3c9]. To flight data, clubs
and the ecosystem: the four of 10-26 ([ADR-294][adr-294]). To flight data, avionics, clubs, and pad and recovery: the four of
11-02 ([ADR-318][adr-318]). To avionics and clubs: the four of 11-04 ([ADR-319][adr-319]). The reviews from 2026-11-08 on each
added three or four ideas to the accuracy notes and promoted one milestone. To [accuracy against real
flights](ideas-accuracy.md): 2026-11-08 ([ADR-328][adr-328]; twelve public flights, [M2.3d][m2-3d]), 11-11 ([ADR-338][adr-338];
descent rates, [M2.12][m2-12]), 11-14 ([ADR-347][adr-347]; landing points, [M2.13][m2-13]) and 11-16 ([ADR-352][adr-352]; the
speed off the rail, [M2.14][m2-14]). To [its continuation](ideas-accuracy-2.md): 11-19 ([ADR-360][adr-360]; drag in the coast,
[M2.15][m2-15]), 11-22 ([ADR-370][adr-370]; the next flight from the last one's log, [M2.16][m2-16]), 11-26
([ADR-380][adr-380]; time to apogee, [M2.17][m2-17]) and 11-28 ([ADR-388][adr-388]; the top speed, [M2.18][m2-18]). To [the
third part](ideas-accuracy-3.md): 12-01 ([ADR-398][adr-398]; the pitch wavelength against the gyro logs, [M2.19][m2-19]) and
12-04 ([ADR-401][adr-401]; the fast flights' top speed against the accelerometer logs, [M2.20][m2-20]), and the three each of
12-08 ([ADR-413][adr-413]) and 12-14 ([ADR-428][adr-428]), which promoted none.

## The 2026-12-18 planning review

Placed with [ADR-444][adr-444], which promotes none while nine measurements against the logs wait. Three new ideas, each SOON (a name after *Moves* is a row of [the scoreboard](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md), or, for `accuracy.descent`, the row M2.12 adds):

- SOON: the motor a log shows, held to the motor the design file names. User: a flyer setting a log beside its simulation with
  `hpr compare`. A design file can hold several motor choices, and the one flown is not always the one compared: another
  simulator's accuracy page sets a blind flight aside with "Flown motor does not match the .ork motor" ([Astraea][astraea],
  read 2026-12-18). Of the three inputs the collection's report moves, the motor's total impulse moves the apogee most, 1.045%
  for each 1% ([its sensitivity runs][sens]). Workflow: the log's burn, from liftoff to the end of the boost as the boost cut
  reads it, is set against the named motor's burn time from its curve; a flight whose two differ by more than a tolerance fixed
  beforehand is marked as not confirmed. Moves: `accuracy.collection` and `bias.collection`, as shown figures beside the held
  ones, never a correction. *Done when:* the tolerance is fixed from the certified motors' burn-time scatter and the cut's own
  timing error on synthetic logs, and merged before any flight's error is read by it; the report counts the flights confirmed,
  not confirmed and not readable, with each group's mean and mean absolute error, a group under five flights held back; `hpr
  compare` prints both burn times where they disagree; and a test pins that a log whose burn is half the named motor's is never
  marked confirmed, with a mutation probe that widens the tolerance. Leaving flights out can flatter, so the report counts every group.
- SOON: the descent rate with the drogue's drag left out. User: a flyer sizing a main for a dual-deploy rocket, whose drogue
  stays out beside the open main. HPR Sim adds the two canopies' drag areas. No test was found of a small canopy hanging
  several main widths below a large one, and every measured loss between close canopies makes the real fall faster ([the drogue
  beside a main](drogue-beside-main-drag.md)). If the drogue adds nothing, the landing is √(1+r) times as fast as simulated,
  where r is the drogue's drag area over the main's: 2.5% faster at r = 0.05 and 9.5% at 0.2. Over 117 dual-deploy designs the
  median r is 0.117, worth 5.7%; the note's central estimate is 1.1%. Workflow: where both canopies are open, `hpr sim`'s
  landing line gives the speed with the drogue's drag left out beside the plain sum, and [M2.12][m2-12]'s report gains the same
  column. Moves: `accuracy.descent`, the row M2.12 adds to the scoreboard (a side column till then). *Done when:* the column's
  rule is merged before any log's descent is read ([ADR-338][adr-338]'s rule); the report gives both rates' signed mean and
  mean absolute error on the flights that land under both canopies, on each half, a group under five flights held back; and a
  test pins that the rate with the drogue left out is never slower than the plain sum, since a landing speed too low flatters,
  with a mutation probe that counts the drogue twice.
- SOON: the apogee ranges' shares with each design counted once. User: a reader of the scoreboard asking how far `hpr sim`'s
  50% and 90% ranges can be trusted on a rocket outside the collection. The collection's 60 flights are of 42 distinct designs,
  and 24 of them of 10 ([the collection's report][fixture]), so flights of one rocket share its file's errors. The ranges' 95%
  bounds count each flight as independent: 18.84% to 43.21% around the 50% range's 30.00%, and 71.47% to 91.71% around the 90%
  range's 83.33% ([the ranges' report][ranges]). Another simulator gives its 90% interval's coverage both ways over 61 flights
  of 26 airframes: 85.4% with each airframe weighted once, 70.5% by flight ([Astraea][astraea], read 2026-12-18). Workflow:
  beside each level's share of flights, the report gives the share with each design weighted once, a design's share being the
  part of its flights inside, with a 95% interval from a bootstrap that resamples designs. Moves: `uncertainty.range-50` and
  `uncertainty.range-90`, as shown figures beside the held ones. *Done when:* the weighting and the interval's rule are merged
  before either is computed on the logs; the report gives both countings on every flight compared and on each half; a test on a
  made-up set, one design flown many times beside designs flown once, pins the design-counted share against a hand count and
  that its interval is no narrower than the flight-counted one; and each level's verdict keeps its rule, since a design-counted share can read higher, which flatters.

## MAINTAINER'S CALL (money, outreach)

- Bids to be the official simulator of US competitions.
- A paid team workspace (Excalidraw+ style).
- University validation partners.
- Disclosed buy links to motor.fusionspace.co, never affecting rankings.
- Verified kit badges, with kit makers.
- ThrustCurve: a data-quality give-back, and asking its maintainer about bundling common motors.
- A fiscal host or sponsor tiers (each funder's eligibility rules to be checked first).
- DROPPED by Neer (2026-10-05, the logs can't be had): asking SparkyVT for logs. Its flight computer's
  README claims 250+ flights to Mach 2.3, but no logs are published. Supersonic evidence comes from
  `hpr-sim-fixtures` instead (ADR-151).
- DROPPED by Neer (2026-10-28, [ADR-305][adr-305]): a migration layer for users of orhelper (a
  GPL-licensed Python bridge to OpenRocket). The `.ork` importer already serves those users.
- PROMOTED to [M10.1, release 0.1][adr-162]: prebuilt binaries through a release. The project prepares
  the workflow; publishing a release is Neer's.
- A "vendor confirmed" flag ([ADR-197][adr-197]). Asking parts vendors for their data was dropped by
  Neer (2026-10-28, [ADR-305][adr-305]): their published dimensions and masses are used as facts.
- crates.io and PyPI names, and `hpr-io`'s license field: deferred by Neer for now.

[adr-197]: ../decisions/0197-the-2026-10-07-parts-catalog.md
[adr-191]: ../decisions/0191-the-2026-10-06-ideas-web-tools-watches-repo-layout-hardware.md
[adr-163]: ../decisions/0163-the-second-pass-products-and-priorities.md
[adr-162]: ../decisions/0162-the-suite-and-its-releases.md
[adr-144]: ../decisions/0144-the-2026-10-03-planning-review-leaner-bookkeeping.md
[m1-14]: ../decisions-and-roadmap.md#m1-14
[m4-5]: ../decisions-and-roadmap.md#m4-5
[m6-3]: ../decisions-and-roadmap.md#m6-3
[m6-4]: ../decisions-and-roadmap.md#m6-4
[m7-1]: ../decisions-and-roadmap.md#m7-1
[m7-4]: ../decisions-and-roadmap.md#m7-4
[m8-3]: ../decisions-and-roadmap.md#m8-3
[adr-194]: ../decisions/0194-the-2026-10-07-field-tools-checklists-equipment-ground-tests.md
[adr-195]: ../decisions/0195-the-2026-10-07-guides-rocketry-explained.md
[adr-196]: ../decisions/0196-the-2026-10-07-product-guides.md
[m2-3c3]: ../decisions-and-roadmap.md#m2-3c3
[adr-226]: ../decisions/0226-the-2026-10-10-review-the-gap-to-openrocket-by-cause.md
[m2-3c7]: ../decisions-and-roadmap.md#m2-3c7
[adr-236]: ../decisions/0236-the-2026-10-11-review-supersonic-flights-from-published-comparisons.md
[adr-246]: ../decisions/0246-the-2026-10-12-review-student-launch-by-requirement-and-oracle-defects.md
[adr-257]: ../decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
[m7-2]: ../decisions-and-roadmap.md#m7-2
[m7-3]: ../decisions-and-roadmap.md#m7-3
[m2-3c6]: ../decisions-and-roadmap.md#m2-3c6
[adr-273]: ../decisions/0273-the-2026-10-15-review-openrockets-supersonic-ogive-drag-as-a-cause.md
[m2-11]: ../decisions-and-roadmap.md#m2-11
[adr-279]: ../decisions/0279-the-2026-10-17-review-fin-flutter-held-to-measurement.md
[adr-286]: ../decisions/0286-the-2026-10-20-review-the-export-bar-tightened.md
[adr-289]: ../decisions/0289-the-2026-10-24-review-the-rocketpy-speed-and-apogee-gates-tightened.md
[adr-294]: ../decisions/0294-the-2026-10-26-review-the-rocketpy-times-burnout-heights-and-traces-tightened.md
[adr-303]: ../decisions/0303-the-2026-10-28-review-the-rocketpy-peaks-tightened.md
[adr-310]: ../decisions/0310-the-2026-10-31-review-the-rocketpy-rail-exit-and-landing-speeds-tightened.md
[adr-311]: ../decisions/0311-the-2026-10-31-review-every-flight-openrocket-flies.md
[adr-305]: ../decisions/0305-the-2026-10-28-licensing-calls.md
[adr-318]: ../decisions/0318-the-2026-11-02-review-the-cause-free-apogees-tightened.md
[m2-3c9]: ../decisions-and-roadmap.md#m2-3c9
[adr-319]: ../decisions/0319-the-2026-11-04-review-the-rocketpy-descents-tightened.md
[adr-328]: ../decisions/0328-the-2026-11-08-review-twelve-public-flights-predictions-first.md
[m2-3d]: ../decisions-and-roadmap.md#m2-3d
[adr-338]: ../decisions/0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md
[m2-12]: ../decisions-and-roadmap.md#m2-12
[adr-347]: ../decisions/0347-the-2026-11-14-review-landing-points-held-to-tracked-landings-predictions-first.md
[m2-13]: ../decisions-and-roadmap.md#m2-13
[adr-352]: ../decisions/0352-the-2026-11-16-review-speed-off-the-rail-held-to-accelerometer-logs-predictions-first.md
[m2-14]: ../decisions-and-roadmap.md#m2-14
[adr-360]: ../decisions/0360-the-2026-11-19-review-drag-in-the-coast-held-to-accelerometer-logs-predictions-first.md
[m2-15]: ../decisions-and-roadmap.md#m2-15
[adr-370]: ../decisions/0370-the-2026-11-22-review-the-next-flight-predicted-from-the-last-ones-log.md
[m2-16]: ../decisions-and-roadmap.md#m2-16
[adr-380]: ../decisions/0380-the-2026-11-26-review-time-to-apogee-held-to-the-logs-predictions-first.md
[m2-17]: ../decisions-and-roadmap.md#m2-17
[adr-388]: ../decisions/0388-the-2026-11-28-review-the-top-speed-held-to-the-logs-predictions-first.md
[m2-18]: ../decisions-and-roadmap.md#m2-18
[adr-398]: ../decisions/0398-the-2026-12-01-review-the-pitch-wavelength-held-to-the-gyro-logs-predictions-first.md
[m2-19]: ../decisions-and-roadmap.md#m2-19
[adr-401]: ../decisions/0401-the-2026-12-04-review-the-fast-flights-top-speed-held-to-the-accelerometer-logs.md
[m2-20]: ../decisions-and-roadmap.md#m2-20
[fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md
[adr-413]: ../decisions/0413-the-2026-12-08-review-no-promotion-while-nine-measurements-wait.md
[ranges]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/apogee-ranges.md
[adr-428]: ../decisions/0428-the-2026-12-14-review-nine-still-wait-and-the-bias-causes-sized.md
[adr-444]: ../decisions/0444-the-2026-12-18-review-nine-still-wait-the-override-split-read-and-the-finish-test-moved-up.md
[astraea]: https://github.com/akhan157/astraea/blob/main/docs/accuracy.md
[sens]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md#what-the-bias-is-sensitive-to-issue-479
