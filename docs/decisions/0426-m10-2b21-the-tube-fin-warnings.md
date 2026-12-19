# ADR-426: M10.2b21, the tube fin warnings (2026-12-13)

- **Status:** accepted; meets [M10.2b21][m10-2b21] ([ADR-425][adr-425] decision 1); changes no sort, tolerance, reference or aerodynamic model
- **Summary:** A flight with a tube fin set now warns of two issues by name, at any speed: #228 on HPR Sim's own drag, #679 on its own normal force. #228's says the drag may read low: a near twin of OpenRocket's *Tube fin rocket*, flown five times without drag inserts, reached apogees that put its drag coefficient near 2.5, against HPR Sim's 1.65 on OpenRocket's. #679's says the margin may read high or low: no measurement of a tube fin's normal force was found, and one weak one of its center of pressure. It also names #228 and #234, the interference left out. Both name #767: each tube's flow is taken as unchoked up to Mach 0.8, whatever its length.

[m10-2b21]: ../decisions-and-roadmap.md#m10-2b21
[adr-180]: 0180-the-drag-issue-warnings.md
[adr-181]: 0181-the-stability-issue-warnings.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-422]: 0422-m10-2b13-the-subsonic-drag-warnings.md
[adr-425]: 0425-m10-2b15-in-four-and-the-transonic-margin-and-fins-in-line.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[nar]: ../research/tube-fin-nar-reports.md
[data]: ../research/tube-fin-data.md#5-drag-of-short-open-tubes
[aero]: ../physics/aero.md#tube-fins
[validation]: ../VALIDATION.md#the-stability-warnings

**Context.** [ADR-425][adr-425] gives M10.2b21 four issues: #228, #234, #679 and #767. [The
record][record] sorts all four of unknown sign, and none was named by a warning. Each needs one of
[ADR-412][adr-412]'s three outcomes, by [ADR-414][adr-414] decision 1's rule: a warning that names
it wherever HPR Sim prints the number it bears on, a merged fix, or a cited source that shows its
sign is safe.

The four share one condition, a tube fin set, and bear on two numbers:

- **The drag.** #228 asks for a measured tube fin rocket's drag. [The NAR reports][nar] give one:
  Staab (NARAM-54, 2012) flew a near twin of OpenRocket's *Tube fin rocket* 23 times on C6-5
  motors, five of them without drag inserts. A fit to those five apogees puts its drag coefficient
  near 2.5, or 1.9 to 2.9 with the motor's impulse one standard deviation off, the air's density
  and the rocket's mass at the ends of their ranges, and an altimeter that may assume the standard
  atmosphere's temperature, all at once. HPR Sim gives OpenRocket's rocket
  1.654, and a simple flight model at that drag overshoots his apogees by 15% to 18%.
- **The margin.** #679 (evidence row G27) asks for a measured tube fin's normal force and center of
  pressure. No measurement of a tube fin's normal force was found, and one weak one of its center
  of pressure, below. OpenRocket's tubes lift 1.26 to 1.86 times HPR Sim's, their center a quarter
  of their length aft up to Mach 0.5, and on its example the margin is 0.79 calibers in HPR Sim, 1.87 in
  OpenRocket, and 0.29 with the center of Fletcher's longest ring ([the aero page][aero]). #228's
  second step, a measured center, has one weak source: Avecilla's 1997 blower jet, which both codes
  miss alike. #234 is the body's interference: slender-body theory raises the tubes' lift, rings
  measured around a body lost lift, and no tube beside a body was measured.
- **Both.** #767: the model takes each tube's flow as unchoked up to Mach 0.8, whatever its
  length, and no source covers tube fins near that speed. Angle of attack, the gaps between the
  tubes and the body and separation at the lip may choke a tube sooner, by an amount no source
  bounds ([the tube fin note][data], §5). That note's friction-only onsets (Mach 0.83 for a tube
  three bores long, 0.78 for six) are Mach numbers at a tube's inlet. No source here relates them
  to the flight's, so the warnings quote no onset.

**Decision.**

1. **Two warnings, one for each number.** `KnownIssue::TubeFinDrag` is #228's, of kind drag: every
   tube fin set on HPR Sim's own drag. `KnownIssue::TubeFinNormalForce` is #679's, of kind
   stability: every tube fin set on HPR Sim's own normal force. Each lists the tube fin sets by id.
   A flight on a drag of its own keeps #679 and loses #228; one on a normal-force table of its own
   keeps #228 and loses #679, as every drag and stability warning does ([ADR-180][adr-180],
   [ADR-181][adr-181]).
2. **The others are named, [ADR-422][adr-422]'s way.** #679's warning names #228 for the center of
   pressure, and #234. Both warnings name #767, in one shared passage, so wherever either number
   prints, #767 is beside it.
3. **At any speed.** The model refuses Mach 0.8 and above, so every tube fin flight is slower.
   The evidence for #228, #234 and #679 gives no speed below that limit where they stop holding,
   though OpenRocket 24.12's center for the tubes jumps between Mach 0.5 and 0.6, a jump its
   maintainers call a bug. For #767 this
   is a choice: no source gives the speed where a tube chokes, so any Mach edge could miss a flight
   whose tubes choke sooner.
4. **Signs.** #228's gives the drag's low side, which Staab's flights point to: one rocket on one
   motor, a sample and not a bound. Drag that reads low makes the apogee and top speed read high,
   and a fixed delay's deployment speed low (ADR-422's sentence). The tube walls' edge terms may read
   high at low speed on thin walls, a figure #228's warning gives since #2130; near Mach 0.8 no
   source covers so thin an edge, and #858's warning, which holds on the same sets, gives a flat
   fin's as low. #679's gives both sides: the
   margin may read low, or high by 0.50 calibers on OpenRocket's example (0.79 against Fletcher's
   0.29) or more. Before #767's passage, it gives the advice the aero page gives: check the design in OpenRocket too,
   and take the smaller margin as the more cautious figure, not a bound. #767's says the drag or the margin may read either way where a tube chokes, as no source
   gives its sign.

**Alternatives considered.**

- **One warning for all four.** Rejected: the drag and the margin print in different places and
  are dropped by different overrides. A drag warning would drop the margin's issues on a drag of
  the flight's own; a stability one would keep the drag's on it.
- **#767 on its own warning, past each set's friction-only onset.** Rejected: the onset is a Mach
  number at the tube's inlet, which no source relates to the flight's, and it leaves out what
  chokes a tube sooner, so no source places it.
- **#767 by its own *done when*, a Mach limit that falls with the tubes' length.** Not now: it would
  refuse flights the model flies today on a margin no source gives, and still not reach a tube that
  chokes sooner than the estimate. It stays open, named in both warnings.

**Consequences.** A flight with tube fins prints two more warnings: one fewer on a drag table or
model of its own, or on a normal-force table of its own, none on both ([the stability warnings][validation]); none of the guides' examples has tube fins, so none changes. The record
marks the four rows warned, and [its note][note]'s counts follow: 92 of the 146 are warned by name.
Each warning's text is pinned whole by a test, and both sides of the condition, a tube fin set or
a flat one, by another.
