# ADR-495: The fit's wind toward the east fails set A's test: recorded (2027-01-01)

- **Status:** accepted; amends [ADR-368][adr-368]: its list of known gaps holds a second interval, and on another platform a listed interval may pass by as few flights as that platform's counts may stand off; changes no band, test or flight
- **Summary:** With the drag past Mach 1 and the fins' stall of [ADR-490][adr-490] to [ADR-494][adr-494] in the model, the least-squares fit's 90% interval on the wind toward the east leaves 106 of set A's 1,500 truths below it, where at most 104 pass. It was 101. The cause isn't known, and the interval isn't widened to pass. The gap is recorded, printed with the interval, and held by the check; [#2297](https://github.com/nrdptel/fusionspace-eridanus/issues/2297) holds the fix. Set B's drag scale still fails, with 75 below, where at most 74 pass.

[adr-257]: 0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
[adr-316]: 0316-m7-3b-the-least-squares-fit.md
[adr-368]: 0368-the-fits-drag-interval-fails-set-bs-test-on-the-default-flight-recorded.md
[adr-490]: 0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md
[adr-494]: 0494-fins-at-large-angles.md
[issue]: https://github.com/nrdptel/fusionspace-eridanus/issues/2297
[report]: ../../validation/reports/fit-intervals.md

**Context.** The least-squares fit states a 90% interval on each parameter.
[ADR-257][adr-257] §1 tests each on two sets of synthetic flights, by the truths that fall below,
inside and above it. [ADR-368][adr-368] recorded the one that failed, set B's drag scale, and had
the check hold it there.

The synthetic flights and the fits both fly the simulator's model, so a change to the drag or the
fins moves every count. The shares, the two factors that size an interval, were fitted again on
the calibration set. The regenerated [report][report] reads:

| wind toward the east, least squares | below | inside | above | test |
|---|---:|---:|---:|---|
| set A, before | 101 | 1,319 | 80 | passes |
| set A, now | 106 | 1,324 | 70 | fails |
| set B, now | 80 | 1,347 | 73 | passes |

At 1,500 flights a tail passes with 49 to 104 truths, and 75 are meant. Most of the change is one
design's. Valetudo went from 4 below, 129 inside and 2 above to 18, 107 and 10. The other nine
designs together went from 97 below to 88. What moved Valetudo's count is not measured. Set A flies
the fit's own model, so a difference between two models isn't the cause.

**Decision.**

1. **Recorded, not fitted away.** The reasons are ADR-368's: shares chosen by set A's counts would
   be fitted on the set that judges them, and a model held back for an interval would leave every
   flight's drag less right.
2. **The list holds two gaps.** `KNOWN_GAPS` gains the wind toward the east on set A, at 106 of
   1,500. Its entry for set B's drag scale moves from 76 to 75. Each must fail on its lower tail
   alone, and may not grow.
3. **Another platform's counts may pass.** Counts may stand 5 flights off on a platform that didn't
   write the report ([ADR-316][adr-316]). Set B's drag scale fails by one flight and set A's wind
   by two, so a platform inside its room can count either as passing. There, a listed interval that
   passes with its count below within 5 of the recorded one no longer stops the check. Where the
   report is written, it still does.
4. **Each interval says so where it prints.** A fit of a log with a track marks the wind toward the
   east and prints a caveat under its table, as the drag scale's does. The [fit's
   page](../physics/flight-fit.md#how-well-it-holds), the guide, the accuracy page and the evidence
   register say it too.

**The page's worked example.** Its test held the count of simulated flights exactly. The
same fit flies 258 on a Mac, 256 on Linux, and 257 or 259 on Windows by the processor. Every fitted
number on the page agrees on all of them.
The page now says "about 260", and the test holds the count to the nearest ten. It holds the other
numbers as before.

**Which way it errs.** The truth lies below the interval too often, so the interval's lower end
reads too high. The real wind can be further toward the west than the interval says.

**Left open.** [#2297][issue] asks for the cause of Valetudo's count by a measurement, and for the
interval to pass with shares from the calibration set alone.
