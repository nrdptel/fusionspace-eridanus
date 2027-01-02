# ADR-496: The ring around a motor stub counts as base until the flow comes back to the tube (2027-01-01)

- **Status:** accepted; amends [ADR-490][adr-490]'s law for a step down in radius near the tail; takes over from [ADR-494][adr-494] the figure its breakdown of the powered pods writes; closes [#2298][i2298]
- **Summary:** A motor tube that sticks out of a flat tail makes the ring around it a step down in radius. ADR-490 gave that ring the drag of a step with a long wall behind it, however short the tube. So 1 mm (0.039 in) of tube took 7% off one finless rocket's drag at Mach 0.8, and the apogee read high. Now a share of the ring is base, set by how far behind a step the flow was measured to come back to the wall. Behind a flat tail the share errs toward more drag from Mach 0.4 to 0.9, and may read low near Mach 1. Behind a boattail it can err toward less drag.

[adr-490]: 0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md
[adr-491]: 0491-the-flat-base-held-to-its-measurements.md
[adr-494]: 0494-fins-at-large-angles.md
[i2298]: https://github.com/nrdptel/fusionspace-eridanus/issues/2298
[i1572]: https://github.com/nrdptel/fusionspace-eridanus/issues/1572
[steps]: ../physics/aero.md#steps-in-radius
[wake]: ../research/brake-wake-finite-width-decay.md

**Context.** [ADR-490][adr-490] gave every step in radius Gaudet and Winter's law. They weighed steps with a long
wall behind them, where the flow comes back to the skin. Behind a motor tube that shows by a centimeter it has no
skin to come back to. The ring is then part of the rocket's base, and below Mach 1.1 a base drags more than the law gives.
On a 98 mm (3.9 in) body 1.3 m (4.3 ft) long, without fins, 1 mm (0.039 in) of 54 mm (2.1 in) motor tube took 6.6% off the drag at Mach 0.8 and 3.4%
at Mach 0.3. Drag that reads low puts the apogee high, the side that flatters.

**Decision.**

1. **A share of the ring is base.** It is $1 - l/(2\,l_r)$, and 0 past $2\,l_r$. The straight line and the 2 are choices. $l$ is the length of rocket behind the step. $l_r$ is
   the distance at which the flow comes back to the wall, measured by Nash, Quincey and Callinan behind a two-dimensional
   step from Mach 0.4 to 1.1 (ARC R&M 3427, 1963, Fig. 33, p. 52): 6 to 11.4 step heights below Mach 1, and 4.2 at Mach 1.1. The
   ends are held outside that range. The rest of the ring keeps ADR-490's law.
2. **The base share drags as the base would if the rocket ended at the step,** a boattail's relief ahead of it included. So the
   drag meets that of a rocket with no tube as the tube goes to nothing, but for the small step under *What was checked*. Behind a boattail the small base at the
   tube's end keeps part of that relief too, or its own drag would jump there. Its share is $1 - h/8.4$, with $h$ step heights of tube
   behind the step. The 8.4 is twice the shortest $l_r$, at every speed, so this part of the rule needs no Mach number.
   Where a part behind the step comes back out over some of the drop, this share shrinks by how much of it is covered. The cover is of the whole drop, from its edge to the
   narrowest radius ahead of that part, however it is drawn. So nothing jumps as the part comes level with the step.
3. **Only the part of a ring that looks out at the wake counts.** What stands in front of a wider part behind it, such as a motor
   retainer or a tail ring, keeps the law.
4. **The wall counts by its depth below the corner.** Each length of it adds its length over how far it lies below the corner's radius, so
   behind one drop that is $l$ over the step's height. A ring inside the wake of a drop ahead counts from whichever edge leaves it the fewest heights. So a drop drawn as two is as open
   as in one, and a hairline lip ahead of a drop leaves it alone. The small base takes the largest of the drops' parts, not one on top of the other. The law still takes each drop at its own height.
5. **The factor of 2 is a choice, toward more drag behind a flat tail.** One reattachment length is the other natural choice. The same report put plates
   of 1, 2, 4 and 6 step heights behind a blunt base (Fig. 36, p. 53), and at Mach 0.4, 0.6 and 0.9 a share that ends at one length
   falls below what those plates left of the base's suction. At two it is above them at every point from
   Mach 0.4 to 0.9. The plates left 16% to 79% and the rule keeps 50% to 95%, so it can read well high. From just below Mach 1 to 1.1 it turns:
   at Mach 1 three of the four plates left more than the rule keeps, and two left more suction than the bare base, which the rule never goes
   past. There the drag may read low and the apogee high. A test pins both sides.
6. **Behind a boattail that narrows by much the same factor leans the other way.** There the relieved base drags less than the law gives, so a ring open for longer
   drags less, the small base keeps more relief, and the apogee reads higher. A body tapering from 98 mm (3.9 in) to 60 mm (2.4 in) over 120 mm (4.7 in), with 44 mm (1.7 in) of 38 mm (1.5 in) tube showing, reads
   2% to 4% lower in drag at two lengths than at one, from Mach 0.3 to 2. Two is kept there as well: nothing measured says which is right, and
   the drag must meet the bare boattail's as the tube goes to nothing. A test pins that side.

**What was checked.** Behind a flat tail the drag is continuous in the tube's length, falls as it lengthens, never goes below the law, and
meets it at two lengths, from Mach 0.1 to 2. Behind a boattail the ring starts at the relieved base's drag, which can be less than the law's.
Two stubs in a row, a drop drawn as two, a steep slope in place of a step and a stub behind a boattail all have the share of
their simpler shapes as a length goes to nothing. On 600 random tails, narrowing any one radius or lengthening any one part by a tenth of a nanometer moves the whole drag by less than 0.01%.
Adding a tube a nanometer long behind any one of their parts moves it by less than 0.01% too, with the tube level with that part, or 1 nm or 0.1 µm narrower.
One small step can be left as a tube starts to show: behind two boattails in a row, with the base under about a quarter of one's fore diameter, from Mach 0.8 to about 2.7. The drag reads low there, and the apogee high. No test sizes it. Setting the factor of 2 to 1 fails the test that pins which way that factor errs behind a flat tail.

**What is open.** Both figures are of flat shapes. Around a cylinder the flow came back
sooner, 3.5 to 4.0 heights from Mach 0.48 to 0.79 ([research note][wake], §5), which would leave less of the ring as base than the rule
does. Behind a boattail that narrows by much, that would put the drag higher. Past Mach 1.1 nothing here measured the length. Behind a flat tail a tall ring meets the base drag's cap there,
so the share changes little. Behind a boattail it keeps its effect. No tunnel or flight here has weighed a motor stub on a hobby rocket. An inner tube that sticks out of the tail, such as a
motor mount, adds no step and no drag at all, so none of this reaches it.

**Consequences.**

- With 25 mm (0.98 in) of that motor tube showing, the drag is 0.3% below the flat tail's at Mach 0.3 and 0.5% at Mach 0.8, the
  tube's own friction left out. A long motor tube drawn as a body tube still takes the law's whole 3.4% and 6.6% ([the table][steps]).
- Against OpenRocket 24.12 on its examples, the apogees of three flights of *Pods--powered with recovery deployment* move. With only the sustainer's
  motor the apogee reads 1.97% low, from 1.61%; with only the booster's, 3.57% low, from 3.20%.
- Of 35 private flights against OpenRocket, two move. `C04/1` comes nearer, 1.91% high to 1.08%, and `C08/1` goes a little
  further off, 1.13% low to 1.21%.
- Over the 60 private flights with a log the mean apogee error goes from 6.23% to 6.22% high, and the mean miss from 10.92%
  to 10.90%. The 12 public flights and the synthetic flights don't move, so neither do the readings' intervals.
- **Scoreboard:** `accuracy.from-boost.hpr` worse in release 0.3: the apogee predicted from the boost misses by 3.09% on average where it was
  3.06%, since the rule adds a little drag to the coast. The full simulation of the same flights goes from 7.67% to 7.58%.
- **`Pods--powered with recovery deployment [C6-7; B6-0]`'s breakdown** is [ADR-494][adr-494]'s: its unstable sustainer turns over in OpenRocket and
  climbs in HPR Sim. Its apogee now reads +53.82% where it read +53.83%.
- `hpr_aero::step_drag` gains `reattachment_heights` and `open_share`, and the drag terms gain `TailStep`, `BaseRelief` and `BaseBehindStep`.
- The warning for [#1572][i1572], a base relieved by a boattail below Mach 0.8, now also names a motor tube whose ring takes that relief.
