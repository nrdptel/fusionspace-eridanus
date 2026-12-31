# ADR-484: A side of the fit's slice that turns on rounding gives both (2026-12-30)

- **Status:** accepted; amends [ADR-369][adr-369], decision 2: on another platform a truth may fall on another side of its interval, on a line shown to turn on rounding and on no other; [#1597][issue] stays open
- **Summary:** Two flights of the fit's slice fall on another side of an interval on Windows than on the Mac that writes it. Moving their heights by 1e-12 of themselves does the same on the Mac. Such a line now gives both sides, "inside or above". Another platform may make either. The Mac that writes the slice shows the turn again each time it checks it. At most two flights may be marked so.

[adr-149]: 0149-m0-5e-g-reviews-while-ci-runs-a-faster-gate-and.md
[adr-369]: 0369-the-fits-slice-on-another-platform-one-fit-may-stop-otherwise.md
[adr-483]: 0483-synthetic-loggers-written-like-their-families-files.md
[issue]: https://github.com/nrdptel/fusionspace-eridanus/issues/1597
[measured]: https://github.com/nrdptel/fusionspace-eridanus/issues/1597#issuecomment-8238765138
[slice]: ../../validation/reports/fit-intervals.slice.json
[validation]: ../VALIDATION.md#in-ci-and-regenerating-the-references

**Context.** Each pull request fits a slice of the flight fit's synthetic flights on five platforms and holds it
to [the committed slice][slice] in words ([how CI checks it][validation]). One of a line's words is the side of an interval
its truth falls on: below, inside or above. [ADR-369][adr-369] lets one fit in a comparison stop otherwise than on the Mac,
and holds every side.

The sets were fitted again on new logs ([ADR-483][adr-483]), and two flights' sides then differed on Windows:

| Flight | Line | On the Mac | On Windows |
|---|---|---|---|
| Set A, 2690 | wind toward the east | inside | above, on x86-64 and ARM |
| Set B, 5198 | drag scale | inside | below, on x86-64 alone |

They turn for two reasons. Flight 2690's truth stood 0.032 of a standard error inside its interval's end, and the fit moves
by 0.042. Flight 5198's *truth* moves. On set B a truth is itself a fit, to the flight without its noise. That fit ends at its
limit of 60 steps, with its misfit still falling, so its last steps' rounding decides where.

**Measured,** by temporary probes that aren't in the repository. Their results are in the comments of [#1597][issue].

- **Rounding alone does it.** Multiplying every height in a log's altitude column by 1 + 1e-12, a millionth of a millimeter on a kilometer, turns both sides
  on the Mac too. Of the 1,022 parameters the slice counts on sets A and B, by least squares or by the Bayesian option, three
  change side: the two above, and flight 5198's wind toward the east by the Bayesian option.
- **Few truths stop short.** Of the 2,544 flights of set B fitted, four truths end at the 60-step limit. Allowed 1,000 steps all four converge. Their drag scales move by 0.57 to 6.00 of
  the fit's standard errors, and by least squares no side the report counts changes ([the count][measured]).

**Decision.**

1. **A line whose side turns on rounding gives both,** its own first: "inside or above". When the slice is written, each of its flights of
   sets A and B is fitted twice more, the heights in its altitude column moved by 1e-12 of themselves up and then down. A side that differs from the
   line's own is added to it.
2. **Another platform may make either side, on that line alone.** Every other side holds as before, and the check names each side that
   turned.
3. **The mark is checked, not trusted.** Wherever the slice is held byte for byte, the marked flights are fitted again with their heights moved, and a mark that no
   longer shows fails. Whether an unmarked flight has begun to turn is asked only when the whole report is written, or checked on the
   platform that writes it.
4. **Two flights at most.** Two is what was measured. A slice with a third fails its check, on every platform, until someone
   looks into why.
5. **The fits don't change.** How a fit should stop is [#1597][issue]'s, for flight 2690's fit to its log as for flight 5198's truth.

**Rejected.**

- **Any side near an interval's end may turn.** It would stop holding every side near an end, not only those that turn.
- **A better stop now.** It would change the fits' numbers, so the report, its shares and its slice would all be fitted again. It is one question for the
  log's fits and the truths alike, so it stays whole in [#1597][issue].
- **A count of sides that may differ, as ADR-369 has for a fit's stop.** It would let any side turn, a wrong one among them.

**What this leaves out.** Moving the heights by 1e-12 stands in for another platform's math library, and only in part: the simulated
flights stay as they were. It reproduced every side that turned on CI's five platforms, but a platform could still turn one it doesn't. That would fail the check, as it
should. The slice's fits of pure noise aren't moved: none has turned. The count of truths that stop short is set B's, by least squares: the Bayesian
option's sides and the calibration set weren't asked. The report's totals already have their room on another platform, 5 flights a count.

**Consequences.**

- `cargo xtask fit` takes two more passes of the slice's 262 fits on sets A and B each time it writes the whole report, or checks it on
  the platform that writes it.
  `fit --slice` fits the marked flights twice more.
- `a_side_that_turns_on_rounding_is_marked_and_no_other_side_may_turn` holds the rule. Either side passes, a third side fails, another
  line or flight fails, and so does a slice with three such flights.
