# ADR-497: M1.14f in four, and a rocket built a little off is flown (2026-12-23)

- **Status:** accepted; splits M1.14f; adds inputs, each zero unless given, so no flight changes that doesn't ask
- **Summary:** M1.14f, the physics the audit found missing, is four increments. The first is this one: a thrust line that leans or sits to one side, a center of gravity off the axis, and fins at slightly wrong angles. Each is now a flight's input and a Monte Carlo scatter. What each moves on RocketPy's thirteen example rockets is held to RocketPy's, by bars set before HPR Sim flew any: 58 of 65 flights are inside, and the 7 that aren't, all with a turned fin, are traced to two known differences.

[page]: ../physics/asymmetries.md
[report]: ../../validation/reports/asymmetries.md
[adr-143]: 0143-the-operating-envelope-and-a-stop-rule-for.md
[adr-491]: 0491-the-flat-base-held-to-its-measurements.md
[adr-494]: 0494-fins-at-large-angles.md
[thrust]: ../research/hobby-thrust-misalignment.md
[center]: ../research/lateral-cg-offset.md
[roll]: ../research/roll-rate-as-flown.md

**Context.** [ADR-143][adr-143] §6f lists the physics gaps the audit found, asymmetries first. A rocket
flown as drawn, straight up in still air, comes down beside its pad, and a built one doesn't. Three
research notes size the errors, the first from tolerances and a few reported motor tests, the
second from tolerances, the fins' from logged roll:

- **The thrust line.** A motor plausibly sits 0.1° to 1.5° off the axis. Each 0.1° turns the path by
  2.0° to 2.9° by burnout ([the note][thrust]).
- **The center of gravity.** A typical build's sits 0.5 mm to 0.75 mm (0.02 in to 0.03 in) off, and
  each millimeter turns the path 2.0° to 4.4° ([the note][center]).
- **The fins.** The roll of 42 logged rockets fits a cant of 0.38° (root mean square) averaged over the
  fins ([the note][roll]).

Leaving them out flatters: the spread of landings reads too small, and the angle of attack just off the
rail too low. Straight up in still air the landing also reads too near the pad and the apogee a little
high, the safe side for a waiver. Off a tilted rail one error can move either one either way.

**Decision.**

1. **M1.14f is four increments,** each with its own *done when* in the roadmap: asymmetries (this
   one), recovery, gusts, and the small terms. This plans every remaining increment of M1.14f.
   Asymmetries go first, as leaving them out flatters a landing area. Recovery's opening loads start
   from Knacke's factors, about 1.7 to 1.8. The small terms include the exit a motor file doesn't
   give. The base under power, on the audit's list too, is already [ADR-491][adr-491]'s.
2. **The errors are a flight's inputs, not the design's.** A design is what the maker drew, and its file
   formats hold no such error. `Simulation::with_asymmetries` takes a tilt and an offset for each
   motor, and an angle for each fin beyond its set's cant. A center of gravity off the axis is the
   exception. It is already the design's `cg_xy_m`, so nothing new holds it.
3. **The thrust line is exact.** The thrust acts along the tilted line through the moved point, and
   the sum over the motors gives the force and the moment. The gas's own terms keep the nozzle's drawn
   place, which changes them by about 0.2% for each millimeter.
4. **A fin at an angle lifts as it would at that angle of attack** (Barrowman 1967, §3.13), with the
   same body interference. NACA Report 1307 gives less lift for a fin that turns alone, by 3.7% at
   most in slender-body theory. So the push reads high, the cautious side. The extra drag and the
   stall are left out: a fin's own angle doesn't move it along [ADR-494][adr-494]'s curve. A fin set can be given its own force slope instead, as a normal-force table is
   given for a whole rocket. That is what traces a miss below.
5. **Each is a scatter in a Monte Carlo run,** as `--thrust-tilt-sd`, `--thrust-offset-sd`,
   `--cg-lateral-sd` and `--fin-angle-sd`, and in Python. Each cross axis takes its own normal draw,
   which points the error evenly all round. Each motor of a cluster takes its own thrust line, as each
   sits in its own tube. A run that scatters none draws none: its flights are as they were, and its
   export has no column for them.
6. **None has a default.** No measured spread of a hobby rocket's thrust line or center of gravity was found to
   set one by, and logged roll gives only the fins' average. The guide gives starting values, and says
   they are estimates.
7. **RocketPy is the reference, and the bars came first.** Its thirteen example rockets fly in still
   air, on a drag coefficient of 0.5 in both codes, as drawn, then with one error at a time: a thrust line 1 mm (0.04 in) or 0.1° off, a center of
   gravity 1 mm off, every fin up to 0.25° off with no net spin, and one fin 0.25° off. What is
   compared is what the error moves. On RocketPy's own normal force, HPR Sim's move of the apogee's
   height, the apogee's place and the landing must each be within 5% of RocketPy's, or 0.1% of the
   apogee if that is larger. On HPR Sim's own normal force the moves are reported and not held, as
   the two codes' stability differs. The bars were written down before HPR Sim's first flight of
   these cases, though both came in with one change, so the history can't show it.
8. **A miss is traced, and stays a miss.** The bars weren't moved. A turned fin differs in two known
   ways: whose slope it pushes with, and how a spin is damped. Both are taken away and the pair is
   flown again. The check fails on a miss that this doesn't bring inside every bar.

**What it found.**

- **The thrust line and the center of gravity agree.** All 39 flights are inside every bar, and the
  landing's move is within 0.9% of RocketPy's. On HPR Sim's own normal force it is within 6%.
- **A turned fin's push differs by the fin's slope.** Two flights with the fins off to one side miss,
  Juno III's and Prometheus's, by up to 1.7 times the bar. RocketPy's normal force is the drawn
  rocket's, so a turned fin still pushed with HPR Sim's own slope.
- **A single turned fin spins the rocket faster in RocketPy.** Five of those flights miss, by up to 2.1
  times the bar. RocketPy's separate fins damp a spin 26% to 32% less than Barrowman's sum along the
  span, which HPR Sim takes: at one point each, and with the body's factor for a cant in place of
  the larger one for a spin. Neither is settled for a hobby rocket: below
  Mach 1.5, measurements put Barrowman's damping high ([the roll model](../physics/aero.md#roll-forcing-and-damping)).
- **Without those two differences every flight is inside its bars.** The 26 flights with a turned fin were
  flown again: HPR Sim on RocketPy's slope for the fin and, with one fin turned, RocketPy with
  Barrowman's damping. The apogee's place and the landing move within 0.9% of what they move in
  RocketPy. The apogee's height closes less well: HPR Sim's rocket loses more of it on all 26, by 0.02 m to
  1.84 m, at most 0.05% of the apogee. Why isn't known.
- **The bar on the apogee's height says little.** 0.1% of the apogee sets it on every flight, and on 13
  of the 65 RocketPy's own change is smaller. The apogee's place and the landing are the test, and
  every one of RocketPy's moves there is more than five times that floor. With one fin off, though,
  the floor sets those bars too.
- **Off a leaning rail, one error can flatter either way.** RocketPy's rails lean on 12 of the 13
  rockets. There a crooked thrust line stood 10 or 11 of the 13 up, so they peaked higher and landed
  nearer. What reads small without a crooked motor is the spread of landings.

**Rejected.**

- **An error in the design file.** Every reader, writer and check of a design would carry a number
  no maker states, and a saved design would hold one flight's draw.
- **One draw of size and a second of direction.** Two normal draws give the same even spread of
  direction, and need no choice of how the size is spread.
- **A default scatter in `hpr mc` or in `hpr sim`'s ranges.** The ranges were counted on real flights
  with the six inputs they scatter ([Monte Carlo dispersion](../monte-carlo.md#a-set-that-has-been-counted-against-real-flights)).
  A seventh would need its own count.
- **One shared cant for a fin set,** as [the roll note][roll] suggests for spin. A shared cant only spins
  the rocket. The errors that turn its path are the ones the fins don't share. A shared cant can be
  set in the design today, and scattering it waits for a use.
- **Report 1307's own factor for a turned fin.** It would change the push by 3.7% at most, and part it
  from RocketPy's, which is the only reference.

**Consequences.** A landing area drawn from a run with these scatters is wider, as it should be.
`cargo xtask asymmetries --check` flies the comparison again in the gate and in CI. On other
platforms one coordinate of a landing's move comes out up to 3.6e-5 m from the Mac's. The check gives each coordinate of a place the 5e-5 m
that [ADR-494][adr-494] gives a place, as it read only places written as one number. `hpr sim` and
Python's `Flight` don't take the errors yet; Rust does. The gap that is left is a measurement: no
hobby flight with a known build error was found
([evidence row G15](../evidence.md#g15)).
