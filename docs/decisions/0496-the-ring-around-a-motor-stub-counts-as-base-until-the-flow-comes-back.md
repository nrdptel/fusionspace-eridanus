# ADR-496: The ring around a motor stub counts as base until the flow comes back to the tube (2027-01-01)

- **Status:** accepted; amends [ADR-490][adr-490]'s law for a step down in radius near the tail; takes over from [ADR-494][adr-494] the figure its breakdown of the powered pods writes; closes [#2298][i2298]
- **Summary:** A motor tube that sticks out of a flat tail makes the ring around it a step down in radius. ADR-490 gave that ring the drag of a step with a long wall behind it, however short the tube. So 1 mm (0.039 in) of tube took 7% off one rocket's drag at Mach 0.8, and the apogee read high. Now a share of the ring is base, set by how far behind a step the flow was measured to come back to the wall. The drag falls from the flat tail's without a jump as the tube lengthens. Where the rule is uncertain it errs toward more drag.

[adr-490]: 0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md
[adr-491]: 0491-the-flat-base-held-to-its-measurements.md
[adr-494]: 0494-fins-at-large-angles.md
[i2298]: https://github.com/nrdptel/fusionspace-eridanus/issues/2298
[steps]: ../physics/aero.md#steps-in-radius
[wake]: ../research/brake-wake-finite-width-decay.md

**Context.** [ADR-490][adr-490] gave every step in radius Gaudet and Winter's law. They weighed steps with a long
wall behind them, where the flow comes back to the skin. Behind a motor tube that shows by a centimeter it has no
skin to come back to. The ring is then part of the rocket's base, and below Mach 1.1 a base drags more than the law gives.
On a 98 mm (3.9 in) body 1.3 m (4.3 ft) long, without fins, 1 mm (0.039 in) of 54 mm (2.1 in) motor tube took 7% off the drag at Mach 0.8 and 3%
at Mach 0.3. Drag that reads low puts the apogee high, the side that flatters.

**Decision.**

1. **A share of the ring is base.** It is $1 - l/(2\,l_r)$, and 0 past $2\,l_r$. $l$ is the length of rocket behind the step. $l_r$ is
   the distance at which the flow comes back to the wall, measured by Nash, Quincey and Callinan behind a two-dimensional
   step from Mach 0.4 to 1.1 (ARC R&M 3427, 1963, Fig. 33, p. 52): 6 to 11.4 step heights below Mach 1, and 4.2 at Mach 1.1. The
   ends are held outside that range. The rest of the ring keeps ADR-490's law.
2. **The base share drags as the base would if the rocket ended at the step,** a boattail's relief ahead of it included. So the
   drag meets that of a rocket with no tube as the tube goes to nothing. Behind a boattail the small base at the
   tube's end keeps the same share of that relief, or its own drag would jump there.
3. **Only the part of a ring that looks out at the wake counts.** What stands in front of a wider part behind it, such as a motor
   retainer or a tail ring, keeps the law.
4. **The factor of 2 is a choice, toward more drag.** One reattachment length is the other natural choice. The same report put plates
   of 1, 2, 4 and 6 step heights behind a blunt base (Fig. 36, p. 53), and at Mach 0.4, 0.6 and 0.9 a share that ends at one length
   falls below what those plates left of the base's suction. At two it is above them at every point from
   Mach 0.4 to 0.9. The plates left 16% to 79% and the rule keeps 50% to 95%, so it can read well high. A test pins
   the side.

**What was checked.** The rule is continuous in the length, falls as the tube lengthens, never goes below the law, and
meets it at two lengths, from Mach 0.1 to 2. Two stubs in a row, a steep slope in place of a step and a stub behind a boattail all meet
their simpler shapes as a length goes to nothing. Setting the factor to 1 fails the test that pins the side.

**What is open.** Both figures are of flat shapes, which shed a stronger wake than a round body. Around a cylinder the flow came back
sooner, 3.5 to 4.0 heights from Mach 0.48 to 0.79 ([research note][wake], §5), which also puts the rule on
the side of more drag. Past Mach 1.1 nothing here measured the length. A tall ring meets the base drag's cap there,
so the share changes little. No tunnel or flight here has weighed a motor stub on a hobby rocket.

**Consequences.**

- With 25 mm (0.98 in) of that motor tube showing, the drag is 0.3% below the flat tail's at Mach 0.3 and 0.5% at Mach 0.8, the
  tube's own friction left out. A long motor mount still takes the law's whole 3.4% and 6.6% ([the table][steps]).
- Against OpenRocket 24.12 on its examples, three flights of *Pods--powered with recovery deployment* move. With only the sustainer's
  motor the apogee reads 1.97% low, from 1.61%; with only the booster's, 3.57% low, from 3.20%.
- Of 35 private flights against OpenRocket, two move. `C04/1` comes nearer, 1.91% high to 1.01%, and `C08/1` goes a little
  further off, 1.13% low to 1.22%.
- Over the 60 private flights with a log the mean apogee error goes from 6.23% to 6.22% high, and the mean miss from 10.92%
  to 10.90%. The 12 public flights and the synthetic flights don't move, so neither do the readings' intervals.
- **Scoreboard:** `accuracy.from-boost.hpr` worse in release 0.3: the apogee predicted from the boost misses by 3.09% on average where it was
  3.06%, since a few coasts now drag a little more. The full simulation of the same flights goes from 7.67% to 7.58%.
- **`Pods--powered with recovery deployment [C6-7; B6-0]`'s breakdown** is [ADR-494][adr-494]'s: its unstable sustainer turns over in OpenRocket and
  climbs in HPR Sim. Its apogee now reads +53.82% where it read +53.83%.
- `hpr_aero::step_drag` gains `reattachment_heights` and `open_share`, and the drag terms gain `TailStep` and `TailBase`.
