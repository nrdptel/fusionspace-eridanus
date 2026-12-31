# ADR-427: M10.2b22, the warnings past the base, faster than sound and on an imported table (2026-12-14)

- **Status:** accepted; meets [M10.2b22][m10-2b22] ([ADR-425][adr-425] decision 1); changes no sort, tolerance, reference or aerodynamic model; adds a normal-force table to `hpr`'s flight builder
- **Summary:** Four more stability warnings by name. #1020: a flat fin set whose carryover could act ahead of a flown vehicle's center of pressure, or whose root runs past its body's end, so the margin may read high (0.015 to 0.054 calibers on OpenRocket's *Base drag hack*, this project's own arithmetic). #680 for a conical flare the supersonic method flies and #681 for a boattail it flies or a blunt nose tip, once a vehicle passes the speed where that method starts to take over; #672 on every flight on a normal-force table, which `hpr`'s flight builder now takes. Those three say the margin may read high or low.

[m10-2b22]: ../decisions-and-roadmap.md#m10-2b22
[adr-181]: 0181-the-stability-issue-warnings.md
[adr-201]: 0201-the-unknown-signs.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-425]: 0425-m10-2b15-in-four-and-the-transonic-margin-and-fins-in-line.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[interference]: ../research/fin-body-interference.md#5-what-adding-it-would-move
[flare]: ../physics/aero.md#what-a-marched-flare-is-worth
[blunt]: ../physics/aero.md#blunt-tips
[table]: ../physics/aero.md#the-normal-force-from-rasaero-ii
[validation]: ../VALIDATION.md#the-stability-warnings

**Context.** [ADR-425][adr-425] gives M10.2b22 four issues: #672, #680, #681 and #1020. [The
record][record] sorts #1020 mixed and the other three of unknown sign, and none was named by a
warning. Each needs one of [ADR-412][adr-412]'s three outcomes, by [ADR-414][adr-414] decision 1's
rule: a warning that names it wherever HPR Sim prints the number it bears on, a merged fix, or a
cited source that shows its sign is safe. All four bear on the margin.

- **#1020, the fins' carryover.** HPR Sim takes a fin set's lift with none carried over onto the
  body. [The fin-body interference note][interference] adds it to 42 configurations of
  OpenRocket's examples: the margin rises on 39, the safe side of leaving it out, and falls by
  0.015 to 0.054 calibers on the *Base drag hack*'s 3, by where the carryover acts. That is the
  note's own arithmetic, one example. Its fins stand past the body's end, and its tail widens
  behind them; the margin falls because that tail puts the rocket's center of pressure aft of where
  the fins' carryover acts. Lift added ahead of the center of pressure moves it forward.
- **#680, a flare faster than sound.** Evidence row G28. A conical flare flies the shock-expansion
  method, checked against one measured flare, NASA TN D-4865's: the normal-force slope reads 1.9%
  low to 13.4% high through Mach 2.96 and 51.5% and 50.4% high at 3.95 and 4.63. A flare whose
  corner's shock detaches, or one nearly flat, takes a rule nothing measures ([the aero
  page][flare]).
- **#681, a boattail or a blunt tip faster than sound.** Evidence row G29. A boattail takes
  Washington and Pettis's measured increment, within about 15% for conical boattails of 4° to 9.5°.
  A blunt or vertical tip takes a Newtonian cap checked on one sphere-cone ([blunt tips][blunt]).
- **#672, an imported normal-force table.** Evidence row G19. One real RASAero II export has been
  flown, to Mach 0.75; past its last angle, and at 0° faster than Mach 1.3, HPR Sim assumes the
  values ([the table][table]). A flight on a table printed no stability warning, and `hpr`'s
  flight builder, where the warnings print, couldn't fly one.

**Decision.**

1. **#1020 where the carryover could act ahead of the center of pressure, or past the body.**
   `KnownIssue::FinBodyCarryover`, of kind stability, quoting the top speed. A flat fin set meets
   it on a vehicle it flies on, the rocket or a sustainer flying alone, when at some Mach number
   from 0 to that vehicle's top speed, every 0.05 and the top itself, the vehicle's center of
   pressure lies aft of the set's own center of pressure or of a point a tenth of its root chord
   behind its root's leading edge, whichever is further forward. A tenth is the forward end of
   the 0.1 to 0.5 root chord NACA Report 1307's Chart 16 gives for the carryover ([the
   note](../research/fin-body-interference.md) §4). A flat fin set whose root runs more than a
   micrometer past the aft end of the body part it sits on, where no body part at least as wide
   carries on flush behind it, meets it too, the trait the issue and the note name. Each flown
   vehicle is judged on its own layout and speed, so a sustainer's fins over the booster's front
   count once the booster drops. A NaN station, a center of pressure the model can't give, or a
   fin set with no parent counts. Tube fins are #679's. The *Base drag hack* meets it on all
   three of its configurations by the center of pressure alone; so do OpenRocket's *Two stage
   high power rocket* and *Three stage low power rocket*, whose upper stages' fin sets sit ahead
   of the stack's center of pressure, and both pods examples. The message gives the safe side,
   the note's 39 of 42, and the flattering one: the margin may read high.
2. **#680 and #681 where the method flies the part.** Each vehicle, the rocket and then each
   sustainer, is judged once its own top speed passes the start of its body's handover to the
   method (Mach 1.2 or later), as #106 is. The parts are those the
   method marches (`AeroModel::supersonic_marched`): a widening part behind the nose is the flare
   (#680); a narrowing one is a boattail (#681); and a nose whose tip leaves the axis at 90°
   (`AeroModel::has_blunt_tip`: a power-series nose with an exponent below 1, a Haack series, an
   elliptical nose) adds the nose to #681, named first. A lip in a boattail's wake carries nothing
   faster than sound and isn't marched, so it meets neither. One warning holds #681's two parts, as
   its evidence row does.
3. **#672 on every flight on a table, and the path for it.** `FlightBuilder::normal_force_table`
   flies a table through the facade, and `FlightInputs` carries it into a Monte Carlo run.
   `KnownIssue::ImportedNormalForceTable` warns on every such flight with a top Mach number, at any
   speed: the flight doesn't keep whether it passed the table's last angle, and nothing shows a
   speed safe. Its message quotes the top speed beside the Mach numbers its evidence ends at.
   HPR Sim's own normal-force warnings stay off on a table ([ADR-181][adr-181]), #1020, #680 and
   #681 included.
4. **Signs.** #1020's says the margin may read high. #680's, #681's and #672's say it may read
   high or low ([ADR-201][adr-201]): none has a measured sign, and each gives the comparisons that
   back its part.

**Alternatives considered.**

- **#1020 closed as the safe side.** Rejected: on the *Base drag hack* the carryover moves the
  margin forward, so leaving it out reads high there.
- **#1020 only where fins stand past the body.** Rejected: the margin falls where the center of
  pressure lies aft of the carryover, whatever the overhang; the *Base drag hack* with its fins
  flush would read high with no warning.
- **#1020 on the sum over the fin sets.** Rejected for now: the sum needs a carryover model, which
  #1020's own conditions hold back, so the rule is per set and warns on stacks whose booster's
  carryover may outweigh the sustainer's ([#2023](https://github.com/nrdptel/fusionspace-eridanus/issues/2023)).
- **#680 and #681 past Mach 1.2 on any flared or boattailed shape.** Rejected: below its handover's
  start the method carries no weight, and it doesn't fly a widening part that isn't conical or that
  sits behind a boattail. Those keep slender-body theory, a gap [#2023](https://github.com/nrdptel/fusionspace-eridanus/issues/2023) holds.
- **#672 through `hpr_sim` alone.** Rejected: the library's flights print no warnings, so #672
  would be named nowhere a table flight's margin prints.

**Consequences.** A flight past its handover with a blunt nose, a boattail or a conical flare
prints #681 or #680; a von Kármán or elliptical nose alone is enough for #681.
The test rocket with a steep boattail past Mach 1.2 prints #681, and the synthetic two-stage rocket
prints #680 for its conical interstage and #1020 for its sustainer's fins. The test rocket with a
short conical tip prints #1020: near Mach 1.2 its center of pressure reaches its fins' root chord. A flight on a normal-force table prints #672 and none of
HPR Sim's own stability warnings ([the stability warnings][validation]). The record marks the four
rows warned, and [its note][note]'s counts follow: 96 of the 146 are warned by name. #1020's message is pinned whole by a test, the other three's by
a quoted figure and their ending, and each condition is tested on both sides.

**Amended 2026-12-21: the carryover's forward end is the root's leading edge.** Decision 1 took a
tenth of the root chord from Chart 16. The chart's own curves run from 0 to about 0.5 of it: with no taper,
or with a leading edge that isn't swept, they start at the root's leading edge, for long, low
strakes at any speed and for any such fin near Mach 1
([the note](../research/fin-body-interference.md) §4). So `CARRYOVER_FORE_CHORD_FRACTION` is 0, and a vehicle whose center of pressure lies aft of a
set's leading edge by less than a tenth of its root chord now meets #1020 as well. An ordinary
design can: the 54 mm test rocket with an ogive nose does past about Mach 1.15. No warning is dropped
by it.
