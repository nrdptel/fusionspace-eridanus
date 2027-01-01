# ADR-489: A shape the march can't turn costs its own share, not the whole body's (2026-12-22)

- **Status:** accepted; amends [ADR-034][adr-034] (a body the method covers in part), [ADR-039][adr-039] and [ADR-041][adr-041] (a lip out of its wake), [ADR-049][adr-049] (a step in radius) and [ADR-181][adr-181] (what its warnings for these shapes say)
- **Summary:** Faster than sound, a step, a long lip, a steep tip or a curved flare used to take the whole body off the shock-expansion method, and with full-size fins the fallback overstated stability. Now each costs only its own share, and the rest of the body keeps the method. A pointed tip is read no steeper than 2° short of its sonic angle, a step down reads as a 16° boattail, and a part the march can't reach at some speed holds the share it last had. Every body the method flies joins it at Mach 1.2. Four measured cone-cylinders at two speeds check the steep tip; nothing measures a step or a lip out of its wake, and the warnings say so.

[adr-030]: 0030-the-afterbody-faster-than-sound-a-boattails-wave.md
[adr-034]: 0034-the-bodys-supersonic-normal-force-in-flight.md
[adr-039]: 0039-a-lip-in-a-boattails-wake-carries-nothing-faster.md
[adr-040]: 0040-a-steep-boattail-reads-its-measured-correlation.md
[adr-041]: 0041-a-lips-shelter-is-weighed-as-the-drag-buildup.md
[adr-047]: 0047-a-flare-flies-the-method-where-its-corners-shock.md
[adr-049]: 0049-what-a-step-in-radius-costs-and-why-the-obvious.md
[adr-181]: 0181-the-stability-issue-warnings.md
[steep-tip]: ../research/steep-tip-body-measured.md
[near-sonic]: ../research/steep-cone-near-sonic.md
[cone]: ../research/steep-cone-normal-force.md

**Milestone:** M1.14d, split here into four: M1.14d1 (this one, the switches), M1.14d2 (the body alone), M1.14d3 (drag) and M1.14d4 (the Basic Finner). **Issues:** #87, #120, #121, #2127, #2169.

**Context.** Faster than Mach 1.2 the body's normal force comes from the second-order
shock-expansion method (NACA TN 3527), which marches the flow from the nose aft. [ADR-034][adr-034]
gave a body the method whole or not at all, because its one measured mixture was worse than either
model: the method's nose and tube with slender-body theory's boattail. So one part the march had no
rule for took the whole body back to slender-body theory. At Mach 3 and 4° on the tests' rocket:

| the part | normal force | center of pressure |
|---|--:|--:|
| a step in radius (#87) | −8.65% | 1.03 calibers aft |
| a pointed tip past the cone tables' 30° (#121) | −7.70% | 0.81 calibers aft |
| a vertical tip steeper than 24° at its base | −6.99% | 0.64 calibers aft |
| a flare a hair off a cone (#2127) | −3.45% to +12.34% | up to 0.74 calibers aft |
| a lip longer than its wake (#120), no fins | −32.95% | 1.77 calibers forward |

With the tests' full-size fins every one of these reads the rocket **more** stable than its neighbor,
the side that flatters. With small fins or none, some turn the other way. [ADR-049][adr-049] measured the step, tried stopping the march there, and kept the
fallback.

**Decision.** Faster than sound, nothing behind a point changes the flow ahead of it. So a part the
march has no rule for says nothing about the nose and the tubes ahead. It costs its own share.

1. **The march crosses a step with the flow unchanged.** A joint drawn to no length at one radius
   turns the flow away and back, and in this march, whose turns are all isentropic, the pressure,
   its gradient and the loading all return (`a_step_is_the_limit_of_a_drawn_out_joint`). That is a
   reading of ours. TN 3527's Appendix B (p. 26) wants a shock at a sharp concave corner.
   That shock's loss is left out.
2. **A step down adds a boattail's share.** A chamfer that steepens to 90° is a step, and
   [ADR-040][adr-040] already reads a boattail past 16° at 16°. So a step takes Washington and
   Pettis's increment at 16° for its own radii. They measured 4° to 9.5°, so 16° is an extrapolation.
   A step **up** adds potential flow's $2\,\Delta A/A_{\mathrm{ref}}$ at the joint, as below Mach 1.2,
   less what a boattail's wake shelters there, whatever length of tube follows.
3. **A boattail steeper than 16° turns the march's flow 16° and no more,** the angle the same rule
   says it separates at. The flow closes in at that angle until it meets the wall, and a corner
   turns it at the radius it has come in to, so nothing switches at 16°. Before, a boattail past
   about 50° asked for more turning than the flow had, and the body lost the method. Every steep
   boattail is now tabled from Mach 1.2, so what the 16° rule's own bound can move, over the shapes
   its test sweeps, goes from 0.060 to 0.150 per radian.
4. **A widening part with no rule is marched as a tube** of its fore radius, and adds slender-body
   theory's own share, times what is out of a boattail's wake ([ADR-030][adr-030]'s fraction). That
   covers a lip out of its wake, a flare that isn't conical, and a conical one with a part that
   lifts behind it.
5. **A pointed tip is read no steeper than 2° short of its sonic angle,** the one where the flow on
   the cone's surface falls to Mach 1. The nose ahead of where its wall falls to that angle carries
   that cone's slope on its own area, and the march starts there. The cone table now runs to 47.5°,
   solved from Stone's first-order theory, the one its other columns print. The 2° comes from
   cone-alone tests ([the near-sonic note][near-sonic]). From 1.6° to 5° short they sit within 5% of
   the theory. Closer in they scatter, from 9% above it to 26% below, and every point within 0.7°
   reads low. No body was used to choose it. The note also suggests staying 5° short of the angle
   where the shock detaches. That would bind only from Mach 3 and move the limit by 0.3° at most, so
   one margin does.
6. **A tip steeper than its handover to its base hands over in the corner there,** vertical or
   pointed, so the cap covers the whole nose and no more. The march turns the flow from there onto
   whatever follows, steeper or shallower. Where it can't turn that far, rule 7 applies.
7. **A part the march can't reach at some Mach number holds the share it had at the last one it
   could,** and no other part loses its own. So every body the method flies now joins at Mach 1.2. Before, one part
   that started late moved the whole body's join. One held share is measured: TN D-4865's flared model 2 at Mach
   1.50, below the 1.5289 where its flare is first reached, reads 10.8% high in the slope, and its
   center of pressure 0.18 calibers aft, the side that flatters. A tube behind a boattail that the march reaches at **no** Mach
   number, as on some rockets with a boattail well forward, takes nothing, slender-body theory's
   share of a tube.
8. **A tube behind a boattail relaxes no slower than a tube in the boattail's place would.** The
   boattail's two corners can cancel most of the pressure's gradient. TN 3527's eq. 9 then carries
   the loading along the whole tube, and at the edge of what the march reaches it carries it all. With the floor, eight test rockets' tubes read −0.09 to 0.87, and 1 m at most
   0.07 more than 0.3 m. Where the march can't follow a tube in the
   boattail's place, as behind a 45° cone past Mach 4.5, it stops at the tail tube too, and rule 7
   holds the share, which the floor has brought near nothing by then.

   No tunnel run found measures such a tube. The check is first-order supersonic theory, solved in
   the test with doublets on the axis (`a_tail_tube_against_first_order_theory`; the procedure is
   NACA TN 2744's, pp. 11-12, for sources). On the five of those rockets with a cone for a nose, from
   Mach 1.5 to 3.5, it gives the tube −0.85 to 0.64 per radian, and 1 m within 0.2 of 0.3 m. Against
   that share the center of pressure sits from 0.20 calibers forward to 0.25 aft with 0.3 m of tail,
   and from 1.33 forward to 0.77 aft with 1 m. Aft flatters, and grows with speed: through Mach 2.5
   it is 0.12 with 0.3 m, and none with 1 m. The boattail's own warning (#681) gives these sizes. The
   floor bounds the share's size, not its sign: the theory's is mostly below nothing. Every body found to hold a share already warns of its boattail, its flare (#680) or
   its steep tip (#121).

9. **No share is read off one of the method's own poles.** Rule 7 holds what the march read at the
   last speed it could, and two of TN 3527's rates have a pole just there. Eq. 5's loading grows
   without bound as the flow behind a corner slows to Mach 1. So the lift counts a corner's loading
   no larger than one that leaves the flow 2° of turn short of Mach 1, the margin a tip keeps. And
   eq. 9 has no rate on a tube or a boattail whose pressure is already its tangent cone's but still
   changing, so the march stops there. Without the two, a flare close behind a step could hold tens
   of thousands per radian, and a short ogive's tube 11.9 (`a_held_share_is_never_a_poles`).

**What still takes slender-body theory whole** (#2169): a body whose first part is a transition or a
tube, and one with a part that lifts behind a gap. So would be one whose nose, a tube ahead of any
boattail or a marched flare the march never reached; none is known.

**What the measurements say.** Two tunnels ran ten cone-cylinders with tips of 10° to 40° at Mach 1.42
to 2.00, twenty runs in all ([the steep-tip note][steep-tip];
`validation/fixtures/aero/cone-cylinders.json`). Four bodies, eight of the runs, have tips past 30°.

- **Two bases.** The tunnel's slopes are fitted over a few degrees, so the fair reading is HPR Sim's
  fitted the same way, body lift included: *like for like* here. At no angle of attack the method is
  judged alone.
- **On those eight runs,** slender-body theory read the slope 11% to 34% low at no angle. The new
  rule reads it 25% low to 12% high there, and 20% low to 25% high like for like. The center of
  pressure sits 0.41 calibers forward to 0.56 aft of the tunnel's, like for like.
- **What matters to a margin** is the body's moment about the rocket's center of gravity, which the
  fins outweigh. About a point 8 calibers behind the shoulder, slender-body theory read it 9% to 27%
  low on the eight at no angle. The new rule reads it 22% low to 7% high there, and 18% low to 16%
  high like for like. It is closer than slender-body theory on all twenty at no angle, and on
  sixteen like for like: eight of the twelve with 5 calibers of tube, all eight with 2.5.
- **The miss that is left** is low, the side that flatters, on five of the eight and eight of the
  twenty like for like (six and twelve at no angle). With 5 calibers of tube the center of pressure
  sits 0.23 to 0.67 calibers aft on all twelve runs, which flatters too. A 33° tip on 2.5
  calibers of tube at Mach 1.96 is read at its own angle and still misses by 17%, so that miss is the march's own behind a cone
  (#2139), not this rule's.

Nothing measures a bare step's normal force faster than sound, nor a lip's out of its wake. So the
readings carry their bounds instead. If a step's real share were nothing, or potential flow's, the
center of pressure would sit at most 0.09 calibers too far aft for each millimeter of radius, with
the step at the base of a 54 mm rocket at Mach 3. If the share of a lip up to 300 mm long were
nothing, it would sit up to 0.11 too far aft for each millimeter of rise. Fins half the size make those
0.35 and 0.32. Nor does anything measure
a blunt nose steeper than 24° to its base: up to 60°, from Mach 1.5 to 3.5, it moves that rocket's center of pressure
up to 0.8 calibers either way from slender-body theory's, and up to 2 aft with the smaller fins.
Each such part still raises its warning, which now says what is assumed, which way it can err and by
how much.

**Why this answers [ADR-034][adr-034] and [ADR-049][adr-049].** The mixture ADR-034 rejected put
slender-body theory's **boattail** behind the method's tube. A boattail has had a measured share
since [M1.8e4](../decisions-and-roadmap.md#m1-8e4), and keeps it here. ADR-049's three failures were
a prototype's, which stopped the march at the step. This one crosses it, so a boattail behind a step
still flies the method. And it asks no two radii to be equal, so nothing switches when a joint is a
rounding off (`no_shape_switches_the_method_off`).

**Rejected.**

- **Leaving the switches and only warning.** They flatter by up to a caliber, and a real rocket
  trips them with a coupler's lip or a nose cone's shoulder.
- **Giving a step down potential flow's whole share.** That would leave a jump: a boattail just
  short of 90° reads less than a quarter of it at Mach 3. The nearest measurement is a notch at
  Mach 3.10, a 45° step down with a 5.57° flare behind it (NASA TN D-916 pp. 6, 10, 11). It doesn't
  separate the two, so it doesn't settle the step's share.
- **Keeping the whole body off the method where a tail tube is never reached.** On the two of those
  rockets that would apply to, it puts the center of pressure 0.05 to 2.57 calibers aft of where
  first-order theory's share for the tube does.
- **TN 3527's generalized method where the march can't read a tail tube.** It carries the loading
  just behind the corner along the whole tube. In first-order theory the share barely grows with
  the length.
- **Fitting the tip's margin to the cone-cylinders.** They mix the tip's
  error with the march's own on the tube behind it (#2139).
- **A cone table run to the sonic angle.** The measured slope there is up to 26% below the theory,
  and the march's loading on the tube behind it goes to nothing.

**What it costs.** A table is built from Mach 1.2 for every body, one march per 0.05 Mach, and a part
that isn't reached everywhere adds a bisection of about 50.

**What it moves.** The Arcas Robin's committed designs move most, for two reasons. Their sheltered lip
now carries a tube's share rather than none, which takes less than 0.4% off the body's fitted slope from
Mach 1.8. And the short one, tested at Mach 1.5, used to be part way through its join there. Its body alone
now reads 39.6% above the tunnel, not 37.7%. The model is the same method, no longer averaged with
slender-body theory, which happened to sit nearer. With fins on, neither rocket's slope moves by more
than 0.3%, and the center of pressure moves forward by up to 0.016 calibers, the safe side.

**Left open.** The last conical flare is marched, while one with a lifting part behind it carries
slender-body theory's share. So adding a small tail part still moves the reading, as drawing the
flare a hair off a cone does: the center of pressure from 0.06 calibers forward to 0.05 aft on the
flared test rocket. A small change of a short, boattailed body can also take its tail tube from
reached at one speed to reached at none, and the share it held to nothing. On the test rockets that
is worth from 0.12 calibers forward to 0.21 aft with 0.3 m of tail, and from 1.06 forward to 0.15 aft
with 1 m. The march's own error behind a cone (#2139), the couple of the axial pressure
(#2084) and the drag of the same shapes are later increments of M1.14d.
