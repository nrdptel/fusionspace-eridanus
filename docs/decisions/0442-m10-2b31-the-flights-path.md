# ADR-442: M10.2b31: the flight's path, a late ignition, an unstable sustainer and the first second off the rail (2026-12-18)

- **Status:** accepted; meets [M10.2b31][m10-2b31] ([ADR-440][adr-440] decision 1); closes [#1236][i1236] by a fix that meets its own *done when*, and warns of [#668][i668], [#670][i670] and [#1538][i1538] by name; changes no sort, tolerance or reference
- **Summary:** [ADR-440][adr-440] gave M10.2b31 four issues on the flight's path. A motor lit after the apogee now warns, and the flight's highest height counts the climb it drives, which closes #1236. A sustainer whose static margin falls below zero after the split warns of #670. An angle of attack past 5° in the first second off the rail, the second the high angle's flag leaves out, warns of #1538. #219's warning, on a center of gravity off the axis, now names #668.

[m10-2b31]: ../decisions-and-roadmap.md#m10-2b31
[adr-440]: 0440-m10-2b18-in-six-and-the-rail-exit-warnings.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-179]: 0179-the-envelope-flags.md
[i668]: https://github.com/nrdptel/fusionspace-eridanus/issues/668
[i670]: https://github.com/nrdptel/fusionspace-eridanus/issues/670
[i1236]: https://github.com/nrdptel/fusionspace-eridanus/issues/1236
[i1538]: https://github.com/nrdptel/fusionspace-eridanus/issues/1538
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[warnings]: ../VALIDATION.md#the-late-split-and-off-rail-warnings
[staging]: ../physics/staging.md#a-motor-lit-after-the-apogee
[body]: ../research/body-lift-below-critical-crossflow.md
[tip-off]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/tip-off-model.md

**Context.** [ADR-414][adr-414] decision 1's rule holds for each issue: a warning naming it
wherever HPR Sim prints the number it bears on, a merged fix meeting its own *done when*, or a
cited source showing its sign safe. On December 17, 2026 none of the four was warned of by name:

- **#1236**, flattering: the apogee is recorded once, the first time the vertical speed falls
  through zero. A motor lit after it, by a delay, a time or a late stage, raised nothing, and a
  second climb was in neither the apogee nor the highest height the warnings read.
- **#668**, of unknown sign: evidence row G15, a calm, vertical flight of a rocket whose center
  of gravity sits off its axis. #219's warning held the same condition without naming it.
- **#670**, of unknown sign: evidence row G17. The apogee printed for an unstable sustainer
  rests on no logged flight, and HPR Sim's flights of one sustainer turn over off a 0.15 m rod
  and not off a 1.5 m rail, for reasons not traced (`docs/format/ork.md`).
- **#1538**, of unknown sign: just off the rail in a crosswind, HPR Sim's normal force is 1.23 to
  2.71 times RocketPy's at 9.7° to 25.6° ([the tip-off report][tip-off]). The high angle of
  attack's flag starts only 1 s after the rail exit ([ADR-179][adr-179]), so nothing warned there.

**Decision.**

1. **#1236 closes with a fix.** The flight's watcher lists each motor lit after the apogee
   event, with its ignition time and the time since the apogee (`late_ignitions`). From the first
   such ignition on it keeps the highest height of the center of mass, searched inside steps as
   a peak is (`max_height_after_late_ignition_m`). `highest_height_m` takes it, so the wind's
   and the weather profile's warnings read a second climb; so does `hpr mc`'s count of
   scattered flights past the profile's top (`summary_top_m`). `hpr sim`'s scattered flights
   stop at their apogee, so they can't, and its page says so. The warning's top also takes a body
   split from the flight after the ignition, where a climb coasts on in separated bodies. `KnownIssue::MotorLitAfterApogee`
   names each motor by its designation, with both times and the height from there. Above the
   apogee, it says the apogee reads low. The apogee itself stays the first peak: recovery set for
   apogee fires there, and the issue's *done when* asks for the highest height, not a moved
   apogee. [The staging page][staging] says what happens, with a flown example: the synthetic
   two-stage design's I175, lit 0.5 s past a 2,140 m apogee, climbs to 3,300 m.
2. **#668 is named in #219's message**, on its condition, as #913's names #667, evidence row G14. It says no
   logged calm, vertical flight of such a rocket was found.
3. **#670 warns on a sustainer's margin below zero.** The watcher keeps the least static margin
   from the first separation to apogee or the first deployment, the sustainer's own, found as
   the flight's least is (`min_sustainer_static_margin_cal`), a NaN in any step kept as under
   power, and where that margin is undefined the largest pitch-moment slope
   (`max_sustainer_moment_slope_per_rad`). `KnownIssue::UnstableSustainer` warns on a margin
   below zero or a slope above zero, a NaN counting, and quotes the margin rounded down, its time and the rod
   against the rail. A powered sustainer and a coasting one both count: the register's row is
   about the sustainer, not its motor.
4. **#1538 warns past 5° in the first second off the rail.** The watcher keeps the largest angle
   of attack from the rail exit to 1 s after it, before apogee, at every instant
   (`max_angle_of_attack_off_rail_rad`). `KnownIssue::OffRailAngleOfAttack` warns past 5°. That
   is the lowest angle of the lowest-speed public test found of a body alone,
   Cranfield's at Mach 0.12 from 5° to 17°, which needs a quarter to a half of HPR Sim's body
   lift ([the body-lift note][body]). Below it the body's lift falls off as the angle's square.
   A flight on a normal-force table of its own doesn't meet it, as it meets none of the stability
   issues.
5. **All three are of kind `flight`, with no Mach condition.** `hpr sim`, `hpr mc`'s nominal
   flight, `hpr fit`, `hpr compare` and Python carry them, as the rail's do. The command line's
   JSON summary gains the five fields.

**Alternatives considered.**

- **Move the apogee to the second peak.** Rejected: recovery set for apogee fires at the first,
  and every report that compares an apogee would read a different event. The warning says which
  is higher.
- **Warn of #1538 from 9.7°, the report's least angle, or 15°, the flag's.** Rejected: 9.7° is
  only where the thirteen designs happen to sit, and 15° leaves out most of the measured test's range, 5° to 17°.
  The 5° edge comes from the measured test's own range.
- **Warn of #1538 only where the normal force counts against the weight, as the flag does.**
  Rejected: the floor is there for the turn-over near apogee, and the first second off the rail
  is no turn-over.
- **Warn of #670 on any multi-stage flight.** Rejected: a stable sustainer is what HPR Sim's
  checks against OpenRocket cover; the row's gap is the unstable one.

**Consequences.** [The record][record] lists #1236 as closed by a fix and marks #668, #670 and
#1538 warned, and [its note][note]'s counts follow: 111 of 120 warned by name, 9 left for M10.2b32
to M10.2b34. [The validation page][warnings] gives the three warnings. Fits of a log of height
alone hold the wind to at least the one their intervals were fitted in, so their fitted flights
now warn of #1538 where the same launch flown calm doesn't. The guides' windy
examples gain the #1538 line. M10.2b32, the weather, is next.
