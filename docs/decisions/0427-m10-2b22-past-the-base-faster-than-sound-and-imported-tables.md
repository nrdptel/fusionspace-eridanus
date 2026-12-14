# ADR-427: M10.2b22, the warnings past the base, faster than sound and on an imported table (2026-12-14)

- **Status:** accepted; meets [M10.2b22][m10-2b22] ([ADR-425][adr-425] decision 1); changes no sort, tolerance, reference or aerodynamic model; adds a normal-force table to `hpr`'s flight builder
- **Summary:** Four more stability warnings by name. #1020, at any speed: a flat fin set whose root runs past the end of the body it sits on, on the vehicle it flies on, so the margin may read high (0.015 calibers on OpenRocket's *Base drag hack* example, this project's own arithmetic). #680 for a conical flare the supersonic method flies and #681 for a boattail it flies or a blunt or vertical nose tip, each once the rocket or a sustainer passes the start of its own handover: the margin may read high or low. #672 on every flight on a normal-force table of its own, which `hpr`'s flight builder now takes: the margin may read high or low.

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
  OpenRocket's examples: the margin rises on 39, the safe side of leaving it out, and falls by up
  to 0.015 calibers on the *Base drag hack*'s 3, whose fins stand past the body's end. That is the
  note's own arithmetic, one example.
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

1. **#1020 where the fins stand past the body, on the vehicle they fly on.**
   `KnownIssue::FinsPastBodyEnd`, of kind stability, at any speed: a flat fin set whose root runs
   more than a micrometer past the aft end of its body tube, where no body part at least as wide
   carries on flush behind the tube as far as the root runs. The *Base drag hack*'s fins stand
   27.7 mm past their tube, with a transition behind it that starts at almost no radius: it warns
   on all three of its configurations. *Pods--powered with recovery deployment*'s strakes run a
   quarter millimeter onto the booster's tube of the same width, and that flight's stages never
   part: it doesn't. Each flown vehicle is judged on its own layout, so a sustainer's fins over the
   booster's front count once the booster drops. A set with no parent, a NaN station or a NaN
   radius counts. Tube fins are #679's. Its message gives the safe side, the note's 39 of 42, and
   the flattering one: the margin may read high.
2. **#680 and #681 where the method flies the part.** Each vehicle, the rocket and then each
   sustainer, is judged once its own top speed passes the start of its body's handover to the
   method (Mach 1.2 or later; 1.80 on the flared test rocket), as #106 is. The parts are those the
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
- **#1020 past the stage's last body part.** Rejected: it misses its own example, whose stage runs
  on in the transition behind the fins.
- **#1020 past the fins' own tube, whatever is behind.** Rejected: it warns where a tube as wide
  carries on behind the fins, as on *Pods--powered*, where the body is there.
- **#680 and #681 past Mach 1.2 on any flared or boattailed shape.** Rejected: below its handover's
  start the method carries no weight, and it doesn't fly a widening part that isn't conical or that
  sits behind a boattail. Those keep slender-body theory; their gap is not these issues'.
- **#672 through `hpr_sim` alone.** Rejected: the library's flights print no warnings, so #672
  would be named nowhere a table flight's margin prints.

**Consequences.** A flight past its handover with a blunt nose, a boattail or a conical flare
prints #681 or #680; a von Kármán or elliptical nose alone is enough for #681.
The test rocket with a steep boattail past Mach 1.2 prints #681, and the synthetic two-stage rocket
prints #680 for its conical interstage. A flight on a normal-force table prints #672 and none of
HPR Sim's own stability warnings ([the stability warnings][validation]). The record marks the four
rows warned, and [its note][note]'s counts follow: 96 of the 146 are warned by name. Each message is
pinned by a test, and each condition on both sides.
