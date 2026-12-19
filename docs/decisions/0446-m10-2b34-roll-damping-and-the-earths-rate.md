# ADR-446: M10.2b34: roll damping and the Earth's rate, and M10.2b3 met (2026-12-19)

- **Status:** accepted; meets [M10.2b34][m10-2b34] ([ADR-440][adr-440] decision 1), and with it [M10.2b3][m10-2b3]'s own *done when*, whole; warns of [#1033][i1033], [#1348][i1348] and [#1521][i1521] by name; changes no tolerance or reference
- **Summary:** [ADR-440][adr-440] gave M10.2b34 the last three issues of M10.2b3. A flight of a design with canted fins now warns of #1033: below Mach 1.5 no committed comparison checks the roll damping, and two public tunnel reports put it 66% to 99% high on the Basic Finner. Past Mach 1.5 it warns of #1348 too: the damping reads 11.7% to 27.5% high against the tunnel there. Below Mach 1.5 the spin reads low; near Mach 1.5 the forcing reads higher still, so the spin reads high there. Every flight where the Earth turns, the default, warns of #1521: the rotational equations leave the Earth's rate out. With these, all 117 issues the record sorts as flattering, mixed or of unknown sign are warned of by name, so M10.2b3 is met.

[m10-2b34]: ../decisions-and-roadmap.md#m10-2b34
[m10-2b3]: ../decisions-and-roadmap.md#m10-2b3
[adr-011]: 0011-rigid-body-flight-equations-of-motion.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-440]: 0440-m10-2b18-in-six-and-the-rail-exit-warnings.md
[i1019]: https://github.com/nrdptel/fusionspace-eridanus/issues/1019
[i1033]: https://github.com/nrdptel/fusionspace-eridanus/issues/1033
[i1348]: https://github.com/nrdptel/fusionspace-eridanus/issues/1348
[i1521]: https://github.com/nrdptel/fusionspace-eridanus/issues/1521
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[warnings]: ../VALIDATION.md#the-roll-and-earth-rate-warnings
[cases]: ../physics/flight.md#a-free-body-against-nasas-check-cases

**Context.** [ADR-414][adr-414] decision 1's rule holds for each issue: a warning naming it
wherever HPR Sim prints the number it bears on, a merged fix meeting its own *done when*, or a
cited source showing its sign safe. On December 17, 2026 none of the three was warned of by name,
and [the record][record] sorts each of unknown sign:

- **#1033:** below Mach 1.5 the roll fixture holds no measured point, only Barrowman's computed
  value at Mach 0.07. On the Basic Finner, NAVORD 6652 and AEDC-TR-76-58 put HPR Sim's damping
  66% to 99% high at Mach 0.22 ([research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/basic-finner-roll-damping-below-mach-1-5.md), §3).
- **#1348:** past Mach 1.5 the row is scored on NOL's tunnel points, 11.7% to 27.5% high, and on
  DREV's range. NAVORD 6652's replot of the BRL 799 range curve isn't scored.
- **#1521:** the rotational equations take the launch frame as inertial ([ADR-011][adr-011]).
  On NASA's tumbling brick the body rates differ by up to 0.01633°/s in 30 s, 3.9 times the
  Earth's rate ([check case 2][cases]).

No summary figure HPR Sim prints reads any of the three. The spin, the body rates and the attitude
show in the trace a flight exports.

**Decision.**

1. **#1033 and #1348 warn on canted fins.** `roll_issue_warnings` gives
   `KnownIssue::SubsonicRollDamping` (#1033) on a flight of a design whose fin set has a cant, at
   any speed, since every flight is subsonic for a time. It gives
   `KnownIssue::SupersonicRollDamping` (#1348) on the same flight past
   `SUPERSONIC_ROLL_DAMPING_MACH`, Mach 1.5, an exclusive edge, where the fixture's lowest tunnel
   point is Mach 1.53. Each names the canted fin sets. A cant that isn't a number counts. A design
   with no canted fins meets neither: a cant is the one aerodynamic roll forcing here, so its spin stays near
   zero whatever the damping. Both say the damping reads high. #1033 says the spin the fins drive
   reads low, as far as their roll forcing is right; #1348 that near Mach 1.5 the forcing reads
   higher still, so the spin reads high there, and low or about right from Mach 2.3.

2. **#1521 warns on every flight where the Earth turns.** `earth_rate_issue_warnings` gives
   `KnownIssue::EarthRateLeftOut` when the flight's Earth has `EarthRotation::Coriolis`, the
   default. With `EarthRotation::Ignore` the launch frame is inertial for the translation as well,
   so the rotational equations leave out nothing the rest keeps, and it doesn't warn. The
   message gives the Earth's rate, 0.0042°/s, as the drift of the attitude where the air barely
   turns the rocket, and the brick's 0.016°/s in 30 s as what a tumbling body's rates can reach.
   It says no apogee, landing point or stability figure is known to move, and that the sign isn't
   known. No measured speed, height or time marks where it starts to matter, so no cutoff narrows
   it. [#1019][i1019]'s warning holds on every flight in the same way.

3. **All three are of kind `flight`.** They hold whatever the drag. `hpr sim`, `hpr mc`'s
   nominal flight, `hpr fit`, `hpr compare` and Python's `Flight.issue_warnings` carry them, as
   the library's flight gives them. Tests pin each on both sides of its condition, and a test of
   `hpr sim` pins #1033 and #1521 in its JSON and text.

4. **Each fix stays its issue's.** For #1033 that means the measured subsonic points in the roll
   fixture, and for #1348 the range curve scored. For #1521 it is the Earth's rate carried in the
   rotational equations, or a record that measures its cost on a flight and keeps it out.

5. **M10.2b3 is met.** [The record][record] marks the three warned, and [its note][note]'s counts
   follow: 117 of 117 warned by name, none left. That is [ADR-412][adr-412]'s *done when* for
   M10.2b3, so both lines leave the roadmap with this record. M10.2b4 is next.

**Alternatives considered.**

- **Carry the Earth's rate in the rotational equations (#1521's fix).** Rejected for this
  increment. The equations of motion couple the rotation with the translation about a point off
  the center of gravity, with changing mass and the rail's constraint. The rate enters each of
  those terms.
- **Measure #1521's cost and keep it out.** Rejected here. A measurement needs the rate carried
  first, as a second set of equations to fly against. That is most of the fix's work.
- **Warn of #1521 only on a long, high coast.** Rejected: no measurement says which height,
  speed or time makes the drift matter, as ADR-440 found for a part's reach past the aft end.
- **Score #1033's and #1348's references (their fixes).** Rejected for this increment: each
  needs readings from scanned figures, with their bands, and a reviewed fixture. The warnings
  meet ADR-414's rule now, and the issues stay open for the scores.
- **Warn of the roll damping on every flight.** Rejected: a rocket with no cant spins only as
  its fins' small asymmetries drive it, which HPR Sim doesn't model, so its spin stays near zero.

**Consequences.** [The validation page][warnings] gives the three warnings. Every flight where the
Earth turns prints #1521's warning, so every guide page that runs `hpr sim`, `hpr mc`, `hpr fit` or
`hpr compare` gains that line. A flight of a design with canted fins prints #1033's, and past
Mach 1.5 #1348's. M10.2b3 is done, and M10.2b4, the analyzer's survey, landing page and tour, is
next.
