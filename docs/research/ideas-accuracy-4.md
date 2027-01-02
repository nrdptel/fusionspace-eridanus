# Ideas: accuracy against real flights, a fourth part

Part of the [ideas backlog](ideas.md); it carries on [the first accuracy note](ideas-accuracy.md), [its
continuation](ideas-accuracy-2.md) and [the third part](ideas-accuracy-3.md), which have no room for another review's
section. Ideas whose measure is one of the [scoreboard][score]'s rows against logged flights. Each has its tier, its
user, its workflow, the row it moves and a *done when*. None is measured yet.

## From the 2026-12-18 planning review ([ADR-444][adr-444])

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

[score]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[adr-338]: ../decisions/0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md
[adr-444]: ../decisions/0444-the-2026-12-18-review-nine-still-wait-the-override-split-read-and-the-finish-test-moved-up.md
[astraea]: https://github.com/akhan157/astraea/blob/main/docs/accuracy.md
[fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md
[m2-12]: ../decisions-and-roadmap.md#m2-12
[ranges]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/apogee-ranges.md
[sens]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md#what-the-bias-is-sensitive-to-issue-479
