# ADR-490: Supersonic drag of pointed noses, thin steps and airfoil fins (2026-12-22)

- **Status:** accepted; replaces eq. B.4 for cones and eq. B.8's use of it for ogives past Mach 1.2 (ADR-028's nose method), and the rounded-edge rule for airfoil fins past Mach 1; adds a boundary-layer law for steps in radius; closes #222, #706 and #864; scores #616's noses, narrows #67
- **Summary:** four of the drag buildup's rules read high faster than sound, and each now has a published replacement held to measurements. A sharp cone takes exact cone theory, an ogive the USAF DATCOM's chart, an airfoil fin the DATCOM's round-edge rule, and a step in radius a law weighed in a tunnel. On the five measured noses from Mach 1.4 to 1.5 the error halves, 17% to 8%, and against NASA's tunnel the Arcas Robin's fins-on drag reads 13% to 31% high from Mach 1.5 where it read 39% to 154%. The Basic Finner's missing lift is worked out beside the model and left out of it.

[verification]: ../physics/aero.md#a-noses-drag-against-measured-ones
[steps]: ../physics/aero.md#steps-in-radius
[airfoil]: ../physics/aero.md#airfoil-fins-faster-than-sound
[finner]: ../physics/aero.md#where-the-miss-comes-from
[ogive]: ../research/ogive-wave-drag.md
[slender]: ../research/ogive-wave-drag-slender.md
[spread]: ../research/ogive-drag-reference-spread.md
[excrescence]: ../research/excrescence-drag.md
[sharing]: ../research/fin-body-interference.md
[noses]: ../../validation/fixtures/aero/measured-noses.json
[adr-491]: 0491-the-flat-base-held-to-its-measurements.md
[i67]: https://github.com/nrdptel/fusionspace-eridanus/issues/67
[i70]: https://github.com/nrdptel/fusionspace-eridanus/issues/70
[i222]: https://github.com/nrdptel/fusionspace-eridanus/issues/222
[i616]: https://github.com/nrdptel/fusionspace-eridanus/issues/616
[i619]: https://github.com/nrdptel/fusionspace-eridanus/issues/619
[i633]: https://github.com/nrdptel/fusionspace-eridanus/issues/633
[i706]: https://github.com/nrdptel/fusionspace-eridanus/issues/706
[i864]: https://github.com/nrdptel/fusionspace-eridanus/issues/864
[i1502]: https://github.com/nrdptel/fusionspace-eridanus/issues/1502
[i1513]: https://github.com/nrdptel/fusionspace-eridanus/issues/1513

**Context.** M1.14d's drag half asks for [#222][i222] and M1.8's drag bullet (`C_D` within 10% of
RocketPy's RASAero II exports, Mach 0.1 to 2) met or measured again, and the Basic Finner's rows from
Mach 1.29 to 2.38 ([#619][i619], [#1502][i1502]) measured again. The research notes had already found
where the buildup stands off measurements:

- **Noses.** Past Mach 1.3 a cone took Hoerner's fit, Niskanen's eq. B.4, 15% above the exact flow at
  Mach 1.5, and an ogive took its equivalent cone's drag. It read 28% over a measured
  tangent ogive at Mach 1.44 and 37% over one of fineness 5.75 ([the ogive note][ogive], [the slender one][slender]).
- **Steps.** A step in radius took a flat face's drag or a base's at any height. A band 0.5 mm proud
  sits in air the skin has slowed, and measured steps drag a quarter to a sixth of that. A step several
  layers tall measured 0.41 on its own area below Mach 1, where the flat face's rule gives 0.87 to 1.09
  ([the excrescence note][excrescence], [#864][i864]).
- **Airfoil fins.** The whole thickness was charged as a blunt cylinder, where a NACA section's nose
  circle is a tenth of it.

**Decision.**

1. **Cones: the exact flow.** From Mach 1.2 a cone's pressure drag is its surface pressure in Taylor and
   Maccoll's flow, from a table of the solver the body's normal force already uses. A test works the
   table out again. A cone of fineness under 1.75 starts later, up to Mach 1.5 at fineness 1, where its
   shock detaches below about Mach 1.38.
2. **Tangent ogives: the DATCOM's chart** (AFWAL-TR-83-3048, Figs. 4.2.3.1-61 and -63), drawn from tests
   and theory. A secant ogive lies between the cone and the tangent ogive by its bulge, under eq. B.8's
   own factor.
3. **From Mach 1 to the join, one cubic** through both ends' values and slopes, as the thesis has it.
   Mach 1 and below are unchanged, so [#67][i67] stays open for Mach 0.7 to 1.2.
4. **Steps: Gaudet and Winter's law at every height** (RAE TM Aero 1538, 1973), never more than the old
   rule. They weighed steps up to 5% of the boundary layer and cite fences whose drag keeps rising with the
   same logarithm past its whole thickness, about 50% higher. The checks beyond 5%: laps flown on NACA's rocket models (RM L52F09, 10% to 25% of the
   layer), 26% low at Mach 1.25 and within 6% at 1.55 and 2 facing forward, within 0.04 facing back; and the
   pressures on a step up several layers tall (TR R-100, Fig. 4), 2% under to 24% over. A slope up drags the
   lesser of its own drag and the law for its height, but for the stem below. A slope down keeps the step's relief in part to 45° and
   none past it. Behind a stem thinner than half its radius a step goes back to the flat face up to Mach 1.2,
   whole at 7/32, since a flat face flown bare and behind such a stem (TR R-100, p. 126) kept its drag there. From Mach
   1.6 it takes the law, which gives 0.53 to 0.58 where Hoerner's Fig. 57 has 0.4 at Mach 1.8 (p. 16-40).
5. **Airfoil fins: the DATCOM's round-nosed section** (eqs. 4.1.5.1-n and -o) from Mach 1.2, by a
   straight line from Mach 1. The edge radius is a NACA four-digit section's. Each of 16 strips of the span
   takes its own thickness over chord, as the DATCOM sums the wave drag of a wing without a straight taper
   (eq. 4.1.5.1-m). One thickness over the mean aerodynamic chord read 7% low on a fin of taper 0.5 and
   18% low at 0.3.
6. **A committed reference.** [`measured-noses.json`][noses] holds 24 readings of 11 noses from seven reports with
   their pages and spread. `cargo xtask aero` scores the buildup and the rule replaced against each, and a test
   pins every row ([the comparison][verification]). Past Mach 1.5 the 5.75:1 nose
   gained, 37% high to 4% high. On the other 16 readings both rules are 12% off, root-mean-square: eight nearer, eight
   further. The largest losses are the 7:1 at Mach 2.75, from 2% to 18% low, and the 4:1 at Mach 2, from 17% to 26% low. Over the 22 readings both
   rules cover, the mean went from 1% low to 7% low.
7. **The Basic Finner's lift: explained, not added.** Its wedge section's second-order lift and the
   fins' lift on the body, both from published theory, leave under half of the miss from Mach 1.832 up
   ([the working][finner]). The flight model keeps neither. Both move the center of pressure aft, the
   side that overstates stability. No design has a wedge section. The measured bodies split on the
   body's share: this one and a model with fin balances want it, while it moves the Arcas Robin's slope
   away from its tunnel at 20 of 22 rows ([the note][sharing]).
8. **Warnings follow the model.** Those for [#222][i222], [#706][i706] and [#864][i864] go. [#67][i67]'s
   ends at Mach 1.2.

**Measured.** Each figure is a committed fixture's, but for the NACA 65-009's, which
`drag::tests::an_airfoil_fin_drags_by_its_edge_radius_and_thickness` pins.

| against | Mach | before | now |
|---|---|---|---|
| five measured noses, root-mean-square error | 1.4 to 1.5 | 17% | 8% |
| the Arcas Robin in NASA's tunnels, fins on, forebody drag | 1.5 to 4.63 | +39.4% to +154.0% | +12.6% to +31.2% |
| its fins alone, 0.153 falling to 0.046 measured | 1.5 to 4.63 | 0.273 to 0.300 | 0.144 to 0.071 |
| MIL-HDBK-762's worked rocket, rows within 10% | 0.5 to 3.2 | 6 of 12 | 8 of 12, and 10 of 12 with [ADR-491][adr-491] |
| the Basic Finner's free flights, whole drag | 1.83 to 3.15 | −16.5% to −21.3% | −18.3% to −22.8% |
| one round-nosed fin section, NACA 65-009, given its own edge radius | 1.65 and 2.4 | not scored | −4% and −21% |
| the same, on the rounder edge HPR Sim gives it | 1.65 and 2.4 | not scored | +11% and −2% |
| Calisto's RASAero II export | 1.2 to 2 | −14.9% to −5.1% | the same |

M1.8's drag bullet stays unmet, re-measured: against Calisto's export 15 of 15 rows are within 10% to Mach
0.8, 5 of 7 to 1.2 and 8 of 17 to 2. With [ADR-491][adr-491]'s base it is 6 of 7 to Mach 1.2, −10.1% to +7.4%. None of these rules touches that rocket: its nose is a von Kármán, its
fins are taken square and it has no step up. Its curve is another code's, on fins and a finish nobody recorded.

**Rejected.**

- **Second-order shock-expansion for the ogive.** It agrees with the DATCOM's chart within 2% at Mach 3
  on a 3:1 nose, but stops where the tip's shock detaches or the flow turns subsonic, which on a
  fineness-2 nose is past Mach 1.5. The chart runs from Mach 1.2.
- **Fitting the chart to the AFATL set.** At fineness 3 its nose sits 0.013 to 0.021 above two of NACA's three,
  from a cause nobody has traced ([the spread note][spread]). The model follows the published method
  and shows both.
- **Hoerner's outer law for steps,** `0.30 (h/δ)^⅓`. It reads 0.63 to 1.16 times the wall law on steps of 0.2 to
  1 mm from Mach 0.3 to 0.8. The wall law was weighed from Mach 0.2 to 2.8, and it has a form for each
  facing at each Mach number.
- **Relief for every slope in the layer.** A first draft gave short boattails and shoulders the step's
  relief. Splitting a boattail in two then changed its drag, and no measurement backs it.
- **Handing a step over to the flat face at the layer's thickness,** as [#864][i864]'s *done when* asks. A first
  draft ran the law to a fifth of the layer and drew a line from there to the old rule. Halfway up the layer
  it read twice Hoerner's measured joints (0.26 at 0.59 of the layer, *Fluid-Dynamic Drag* p. 5-6, Fig. 8), and
  past the layer twice the 0.41 of TR R-100. The law carried on reads 0.32 and 0.43 there. So the old rule is a
  ceiling, met where the law reaches it, and the drag stays continuous at every height.
- **One mean chord for an airfoil fin's thickness ratio** (decision 5's figures).

**Consequences.**

- Predicted drag falls from Mach 1 to about Mach 2, so apogees rise on flights past Mach 1 with a pointed nose or
  airfoil fins, and on any flight with a step in radius. Faster, a stubby ogive's drag rises a little: 4% at
  Mach 2.5 and 7% at 3 on a 3:1 nose, 4% at Mach 2 on a 2:1. A higher apogee and a longer drift are the safe side for a waiver and
  a field's size, and the flattering one for a target altitude and a delay, which comes out too long.
- Against OpenRocket 24.12, the design library's one supersonic flight, `C06/1`, reads 30.13% high in apogee, where
  it read 13.60% high. Flown on OpenRocket's base drag under power alone it reads 1.01% low, so nearly all of
  that gap is the base while the motor burns ([#633][i633]), which this change leaves alone. The high supersonic
  drag had hidden part of it. The public examples' largest gap with no named cause falls from 4.34% to 3.41% low.
  One private flight below Mach 0.8, `C04/1`, moves away, from 0.88% to 3.64% high.
- More flights pass Mach 1.2, where each new body shape builds a table of its supersonic pressures, a
  fifth of a second or more. A search that varies the body's length builds one for each design past it. The
  first optimization example's J760 rocket passed it and took minutes in a debug build, so it now flies a
  J295, which keeps nearly every design below Mach 1.2.
- The Basic Finner's whole drag reads further low than it did, since its nose was high and hid part of
  what [#1513][i1513] is missing. That issue stays open and its figures move with this change.
- `KnownIssue::SupersonicPressureDrag`, `KnownIssue::OgiveWaveDrag` and `KnownIssue::StepDrag` are retired: no flight raises
  them now, and the JSON output's schemas no longer name them. They stay in the library (`RETIRED_ISSUES`) so a flight saved by an
  earlier release still reads back. `hpr_sim::issues`'s `boundary_layer_thickness_m`, `STEP_LAYER_VISCOSITY_M2_S` and
  `OGIVE_WAVE_DRAG_LOW_MACH`, which only they used, are gone.
- The ring around a motor tube that sticks out of a flat tail is a step down, however little of the tube shows,
  where behind a short stub it is really part of the base. So its drag now reads low there. On the base's rule at this record, a 98 mm body 1.3 m long, without fins, loses
  0.046 of its drag coefficient to 1 mm of 54 mm tube at Mach 0.8, 12% of it, 3% at Mach 0.5, and nothing at
  Mach 0.3 or from Mach 1.1 (worked out once, not kept). That puts the apogee high, the side that flatters. A rule for how much tube the law needs behind
  a step wants a source, so it is left as its own issue.
- Not modeled still: a sharp or beveled fin's wave drag ([#70][i70]); a blunted tip's own drag; a blunt
  probe's relief of the face behind it; and anything between Mach 0.8 and 1.2 for a cone or ogive.
