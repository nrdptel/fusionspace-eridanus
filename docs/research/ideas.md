# Ideas backlog

Every idea from Neer's 2026-10-03 review of the project, where he accepted all of each research
pass, plus his own, custom ejection charge sizing. Ideas live here, not in the roadmap
([ADR-144, that review's decisions][adr-144]). This page holds the rules and the scope
questions; the ideas themselves are in the theme notes below, one line each.

## Tiers

- **NEXT**: feeds a queued milestone: [M4.5, flying a `.ork` as saved][m4-5] or
  [M1.14, accuracy inside the envelope][m1-14]. Only these are in the roadmap already.
- **SOON**: the phase after the queue; most attach to an existing milestone, such as
  [M6.3, competition rules][m6-3], [M6.4, airbrakes][m6-4] or the flight-log milestones
  [M7.1][m7-1] to [M7.4][m7-4].
- **LATER**: the UI phase, community features and moonshots.
- **MAINTAINER'S CALL**: money, outreach, accounts or a change of scope. Listed below, for the
  maintainer to decide.
- **PROMOTED**: moved into the roadmap, with the milestone named, such as
  [M8.3, CAD interop][m8-3] from Neer's own idea of the same day.

## Promotion rule

An idea moves into the roadmap only with a named user, the workflow it serves and a *done when*.
At most 3 user-facing surfaces are in progress at once. Safety-relevant outputs follow the
guardrails in [ADR-144][adr-144]: estimates with ranges, never a go/no-go; the range safety
officer (RSO) and the safety code decide; charge sizing always says "ground test first"; each
safety number has a test pinning which way it errs.

## Theme notes

[Pad, range and recovery hardware](ideas-pad-and-recovery.md); [avionics](ideas-avionics.md); [design, build, physics and
trust](ideas-design-and-physics.md); [flight data](ideas-flight-data.md); [competitions, certification and club
operations](ideas-competitions-and-clubs.md); [developer ecosystem, UI and moonshots](ideas-ecosystem-and-ui.md); [accuracy
against real flights](ideas-accuracy.md) and [its continuation](ideas-accuracy-2.md) and [third part](ideas-accuracy-3.md).

## The suite's new lines and the second pass (2026-10-04)

PROMOTED to the roadmap's Phase 9, after release 1.0 ([ADR-162, the suite and its releases][adr-162]): a
motor designer, a recovery designer for custom parachutes, and avionics. Their research:
[propulsion](suite-propulsion.md), [parachutes](suite-parachutes.md), [avionics](suite-avionics.md).
PROMOTED by [ADR-163, the second pass][adr-163]: Student Launch and IREC submission packs, a declared
apogee with its bound and a ballast solver (M6.6); ejection-charge sizing (M6.7); Monte Carlo from the
CLI and Python (M4.6); pad day on a phone (M9.4).

## Neer's 2026-10-06 ideas and 2026-10-07 field tools, guides and parts catalog

Placed by [ADR-191, the 2026-10-06 ideas][adr-191], [ADR-194, the field tools][adr-194], [ADR-195, the
guides][adr-195] and [ADR-196, the product guides][adr-196]; the ideas are in
[avionics](ideas-avionics.md#neers-2026-10-06-ideas), [competitions and
clubs](ideas-competitions-and-clubs.md#neers-2026-10-07-field-tools) and [the ecosystem
note](ideas-ecosystem-and-ui.md#neers-2026-10-07-guides-and-product-guides).
The parts catalog's ideas were placed by [ADR-197, the parts catalog][adr-197]; research in [parts catalog](parts-catalog.md).

- PROMOTED: a catalog of hpr's own beside OpenRocket's, every value sourced and dated; search, a
  parts list to buy from, parachutes with their Cd's area, motor hardware, more makers (M5.6a to
  M5.6d); a part picker in the editor (M9.1).
- LATER: masses flyers measure, sent in with their scale's resolution.
- LATER: a "vendor confirmed" flag for data a maker sends.
- LATER: live prices through `hpr-net`, cached and dated.
- LATER: regional vendors (Klima, Wizard Rockets); parts that fit `.orc` offered upstream.

## Earlier planning reviews (2026-10-08 to 2026-12-04)

PROMOTED: OpenRocket's newest release as the bar ([M2.3c3][m2-3c3], ADR-212), the gap to it by cause (M2.3c6, [ADR-226][adr-226])
with OpenRocket's supersonic ogive drag as its own cause ([M2.3c6][m2-3c6], [ADR-273][adr-273]), apogees past Mach 1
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
[M2.15][m2-15]), 11-22 ([ADR-370][adr-370]; the next flight from the last one's log, [M2.16][m2-16]), 11-26 ([ADR-380][adr-380];
time to apogee, [M2.17][m2-17]) and 11-28 ([ADR-388][adr-388]; the top speed, [M2.18][m2-18]). To [the third
part](ideas-accuracy-3.md): 12-01 ([ADR-398][adr-398]; the pitch wavelength against the gyro logs, [M2.19][m2-19]) and 12-04
([ADR-401][adr-401]; the fast flights' top speed against the accelerometer logs, [M2.20][m2-20]).

## The 2026-12-08 planning review

Placed with [ADR-413](../decisions/0413-the-2026-12-08-review-no-promotion-while-nine-measurements-wait.md), which promotes none:
nine measurements against the logs already wait in [the queue](../ROADMAP.md#queue). The three below are new, and SOON.

- SOON: the corrected apogee held to published barometer-and-satellite pairs. User: a flyer who logs on a cold or hot day and
  reads `hpr analyze --temperature`'s corrected apogee beside a record or a waiver's ceiling. Its intervals were fitted on
  synthetic flights; no real flight has checked one ([evidence row G42](../evidence.md#g42)), and on days colder than any
  fitted, more than 15 K below standard, the corrected apogee may read low past its interval, the flattering side
  ([#1888](https://github.com/nrdptel/fusionspace-eridanus/issues/1888)). A flyer's public page gives over forty flights'
  barometric and satellite apogees with the day's ground temperature, from about −25 °C to +30 °C (−13 °F to 86 °F) ([its
  page](https://www.nakka-rocketry.net/apogee.html), read December 8, 2026; it states no license, so it is cited only and only
  aggregates of its pairs are published). Workflow: each pair's barometric apogee is corrected by the analyzer's own rule from
  the page's temperature and set beside its satellite apogee, by [the soundings' three bands](known-air-height-error.md). Moves:
  row G42's kind from calibration toward real, and a new row, the share of satellite apogees inside the corrected reading's 90%
  interval. *Done when:* each band's expected mean error, from the soundings, and the rule that admits a pair are merged before a
  pair is read, the pairs colder than the soundings' coldest day set apart; the pairs are read twice and the readings agree; the
  receiver's own height error and its lag at apogee are sized from a source and added to the interval; and the report gives, for
  each band, the mean error, the share inside with its Clopper–Pearson bounds, and the counts above and below it.
- SOON: the rail's tilt, read from the accelerometer on the pad. User: a flyer comparing a flight with its simulation, whose rail
  angle nobody wrote down. [The collection's report][fixture] flies a vertical rail wherever a flight's tilt isn't known, and HPR
  Sim's apogees on the collection average +8.01% high (`bias.collection`, read December 8, 2026). A three-axis accelerometer at
  rest reads gravity alone, so before liftoff it gives the angle between the rocket's axis and vertical. A rail 5° off vertical
  lowers a drag-free apogee by 0.8%, one 10° off by 3.0% and one 15° off by 6.7% (1 − cos² of the tilt). Workflow: the analyzer
  reads the tilt, with its interval from the sensor's offset and mounting, and the report flies each such flight at its read
  tilt, toward and away from the day's wind. Moves: `bias.collection`, as a shown diagnosis, never the scored cell. *Done when:*
  the count of logs with three axes of acceleration at rest, and the expected size of the move, are in the idea's decision record
  before any is flown (for scale, [ADR-398][adr-398] counts 32 of 72 flights with a three-axis rate gyro, a different channel);
  on synthetic logs at known tilts the reading's 90% interval holds the tilt at least 90% of the time, and a test pins which side
  it errs on, since a tilt read too large lowers the simulated apogee and flatters the bias; and the report gives the tilts'
  median and largest, and the mean error both ways, on each half.
- SOON: the collection's apogee error against the wind at launch. User: a flyer on a windy day asking how far to trust the
  apogee. A rocket turns into the wind off the rail, and a flyer may tilt the rail further on a windy day; if HPR Sim's turn is
  too small, or the tilts are missing, its error grows with the wind. Each flight is already flown in its day's wind ([the
  report][fixture]), and no row splits the error by it. Workflow: the report gives the mean signed error in three bands of the
  wind at the pad, fixed before the split is made, for HPR Sim and OpenRocket 24.12. Moves: `bias.collection`, as a shown
  diagnosis; it tells whether [M1.14][m1-14]'s work on the flight off the rail can move the scored cell. *Done when:* the bands
  and the expected sign are merged before the split; the report gives each band's count and mean signed error on each half, with
  a permutation test of the trend (Spearman's rank correlation, 100,000 shuffles on a stated seed); and a band of fewer than five
  flights is merged with its neighbor.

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
