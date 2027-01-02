# Aerodynamics

See how HPR Sim computes drag, normal force, center of pressure and roll from canted fins, subsonic
and, less certainly, supersonic.

## In short

- **What it models:** the air's forces on a rocket. The [normal force](../glossary.md#normal-force)
  is the sideways push at an angle to the airflow, and the [center of
  pressure](../glossary.md#center-of-pressure-cp) is where it acts. Both run from
  [Mach](../glossary.md#mach-number) 0 to 5, as do drag, the rolling moment from canted fins and
  the roll rate. A flight can use another program's drag, or its normal force and center of
  pressure, instead of HPR Sim's
  ([The normal force from RASAero II](#the-normal-force-from-rasaero-ii)).
- **Sources:** Barrowman's 1966 report, 1967 thesis and Centuri TIR-33 (1970), the basis of
  [Barrowman's method](../glossary.md#barrowmans-method). Supersonic linear theory for fins past
  Mach 1. For drag, mainly Niskanen's 2009 OpenRocket thesis. Stoney's 1961 NASA measurements of
  noses through Mach 1 and MIL-HDBK-762 (1990) for boattails faster than sound add to it. From Mach 1.2, noses and airfoil fins follow
  exact cone theory (Taylor and Maccoll, 1933) and the USAF's design handbook, the DATCOM. A step in radius
  follows Gaudet and Winter's 1973 tunnel measurements. For tube
  fins, Weissinger's ring-wing formula and Fletcher's 1957 NACA measurements.
- **How well it is validated:**
  - *Faster than sound, drag is only partly validated, and it misses both ways.* It reads high
    against a wind tunnel, most of it a steep boattail's. The body alone reads a little low
    against a handbook's worked example. A rocket with a short, steep boattail reads 5% to 15% low
    against RASAero II. Treat a supersonic flight's drag, and its apogee, as rough.
  - *A pointed nose's drag is held to measurements from Mach 1.2 to 3.06.* On 24 readings of 11 cones and
    tangent ogives from Mach 1.2 to 3.06 HPR Sim reads within 15% of every one up to Mach 1.5. Past that it
    reads from 13% under to 6% over NACA's at fineness 3, 18% under at fineness 7, and up to 26% under one other set, the Air Force's.
    From Mach 0.8 to 1.1 a cone still reads 22% to 105% over a measured one, so there the apogee reads low
    ([A nose's drag against measured ones](#a-noses-drag-against-measured-ones)). Above Mach 1.2 HPR Sim's whole drag is the lower on all 7 private logged flights
    whose drag reaches that band ([by band](../accuracy.md#the-drag-part-by-mach-band)). OpenRocket 24.12 gives a tangent
    ogive under 1% of the pressure drag its own documented method gives from Mach 1.3, a confirmed defect
    ([a tangent ogive past Mach 1](#a-tangent-ogive-past-mach-1-beside-openrocket-2412)).
  - *Below Mach 1.05 the base's drag is held to measured bases, none of them a hobby rocket's.* Faster it is a
    textbook rule, 17% low at Mach 2, so the apogee there reads high. Hart's finless body puts it 11% low by Mach 1.28. Coasting, it is
    fitted to a full-scale flat base to Mach 0.82, and reads up to 0.054 high on three others from
    Mach 0.6 to 0.95. That is more drag than measured, so the apogee reads too low
    ([which error flatters](../drag-through-mach-1.md#which-error-flatters)). While a motor burns the whole
    base keeps the same drag. Tests with a jet near the outside air's pressure put that up to 0.08 off either way from Mach 0.6 to 0.9, and
    from 0.13 low to 0.12 high from Mach 0.98 to 1.2. A jet at a higher pressure can leave far less drag: two NACA RM-10 models measured a push from Mach 0.8 to 1.8 ([Drag limits](#drag-limits)). Slower
    than Mach 0.6, where every burn starts, no flat base with a jet has been checked ([The flat base](#the-flat-base)). A small motor's jet has not been measured on a hobby rocket's base
    ([evidence row G14](../evidence.md#g14)).
  - *A boattail's own drag faster than sound* against 58 readings of 20 measured boattails of 3° to 10°, Mach 1.2 to 3.12: −21.9% to +28.3%. It is within 0.0123 in drag coefficient. Through Mach 1 it reads low, and under Niskanen's subsonic rule long boattails get almost nothing. Steeper ones in a thick [boundary layer](../glossary.md#boundary-layer) read high: +26.4% to +54.1% for 16°. The drag of the base behind a boattail is within 0.0102 of 12 measured bases. Behind a small base, that difference can be 40% of the base's own drag ([Boattails faster than sound](#boattails-faster-than-sound)).
  - *Drag reads high against a wind tunnel.* NASA's wind-tunnel tests of the Arcas Robin sounding rocket, Mach 0.6 to 4.63, measured the [forebody](../glossary.md#forebody) only (the models' bases sat on a [sting](../glossary.md#sting)). Against them every reading is high, and 3 of 44 are within 10%: both models at Mach 1.0 with the fins on, and one at Mach 0.8 with them off. With the fins on, from Mach 1.5 up, HPR Sim reads +12.6% to +31.2% high. It read +39.4% to +154.0% while the fins, thin double wedges, took a blunt edge's formula. With the fins off it reads +13.5% to +24.1% from Mach 1.5 and +6.7% to +51.8% below. Most of that fins-off excess is the models' 15° boattail. HPR Sim over-predicts that boattail's drag in a [boundary layer](../glossary.md#boundary-layer) thicker than the boattail is deep. HPR Sim's base drag behind a plain cylinder is checked against other measured bases, to Mach 1.25 ([The flat base](#the-flat-base)) ([Drag against the Arcas Robin wind tunnel](#drag-against-the-arcas-robin-wind-tunnel)).
  - *Drag reads low against [RASAero II](../glossary.md#rasaero-ii) past Mach 1.6*, missing [M1.8](../decisions-and-roadmap.md#m1-8)'s 10% there. The curves labeled RASAero in [RocketPy](../glossary.md#rocketpy)'s [example rockets](../glossary.md#example-rockets) don't record their fins or surface finish, so HPR Sim uses stated guesses. Against Calisto's, the one real RASAero II export, HPR Sim is within 10% at every Mach number up to 0.8. It is within 10% at 6 of the 7 between and at 8 of 17 from 1.2 to 2.0. There it reads −14.9% to −5.1%, lowest at Mach 2 ([evidence row G26](../evidence.md#g26)). Other plausible fins, square or rounded, bring 14 to 17 of the 17 within 10%, though none puts every row of every band within it. Before HPR Sim modeled the boattail's wave drag, it read −29.8% to −24.4% there ([Drag against RASAero II through Mach 2](#drag-against-rasaero-ii-through-mach-2)).
  - *Drag at Mach 0.3* against the same curves: five of seven cases within 10%. The other two are Valetudo's, [motor burning and not](../glossary.md#power-on-and-power-off-drag), and its table is 1.44 times its own [OpenRocket](../glossary.md#openrocket) export.
  - *Against [MIL-HDBK-762](../glossary.md#mil-hdbk-762)'s worked example*, a rocket whose drag the U.S. Army's handbook calculates term by term with every input known. With the fins left out, HPR Sim is within 10% at 10 of 12 Mach numbers. It reads +21.3% and +23.8% at Mach 0.95 and 1.0 (the nose and the base). From Mach 1.2 it reads −4.8% to −9.9% (friction, and from Mach 1.6 the base) ([Drag against MIL-HDBK-762's sample calculation](#drag-against-mil-hdbk-762s-sample-calculation)).
  - *The normal force and center of pressure* at Mach 0 against Barrowman's worked examples (rockets
    he calculated by hand). Every center of pressure agrees within 1%, and so does every
    [normal-force slope](../glossary.md#normal-force-slope) but his six-fin Recruiter's. It is
    +2.87% high for the rocket and +3.42% for its fins, mostly from a different six-fin rule.
    Against the same wind tunnel, Mach 0.6 to 4.63, from Mach 1.5: slope within +9.2% to −3.4% and
    center of pressure within 0.54 [calibers](../glossary.md#caliber). The long model misses the
    half-caliber target at Mach 1.8 and 2.3, where its body reads high. From Mach 0.8 to 1.2 the short model misses a target at four of five rows. The long one misses at all three from 0.9 ([Normal force through Mach 1](#normal-force-through-mach-1)).
  - *On a second measured body, the Basic Finner,* free flights in a Canadian range from Mach
    1.08 to 3.15 show HPR Sim's slope 9.3% to 24.9% low and its center of pressure 0.03 to 0.34
    calibers forward, the side that understates stability. From Mach 1.83 up, two effects the model
    leaves out account for more than half of it, worked beside the model
    ([Where the miss comes from](#where-the-miss-comes-from); [The Basic Finner's normal force against DREV's range](#the-basic-finners-normal-force-against-drevs-range)).
    Against the same flights, with its wedge fins' drag modeled from published figures, HPR Sim's
    zero-lift drag reads 18.3% to 22.8% low from Mach 1.83 to 3.15, cause not found. Its pitch
    damping reads 24.7% to 39.6% low there, and 25.4% high at Mach 1.077
    ([The Basic Finner's drag and pitch damping](#the-basic-finners-drag-and-pitch-damping-against-drevs-range)).
  - *The body faster than sound*, by the method a flight blends in over a band of 0.3 in Mach from Mach 1.2 at
    the earliest. On the bodies it covers, against its report's wind-tunnel measurements of 120
    cone- and ogive-cylinders from Mach 3 to 6.28. There, 117 slopes are within ±0.2 per radian and
    109 centers of pressure within 0.2 calibers. The method is checked against the Arcas Robin
    wind tunnel's body alone (its two lengths, the short model and the long). The nose is a pointed
    one fitted to its shape, and the lip behind its boattail is left off ([Checking the shock-expansion method](#checking-the-shock-expansion-method)):
    - *Like for like*, fitted at the tunnel's angles with the [body lift](../glossary.md#body-lift)
      a flight adds, the body with its boattail reads +3.4% to +41.0%. It is within the 15% target from Mach
      3.96. Before [M1.8e6](../decisions-and-roadmap.md#m1-8e6) sized body lift and the boattail's
      share, it read 14.9% to 73.2% high. At its 62 angles from 5.5° to 21.7°, 48 are within the 15% target.
    - *The method alone at $\alpha \to 0$* against the tunnel's line, which includes crossflow. The
      nose and cylinder of the short model: within 5% from Mach 1.8 to 2.96, and −15.0% and −18.7%
      past Mach 3. The long model: −13.7% to −26.4% throughout.

    HPR Sim's committed Arcas Robin designs fly that method to their base since
    [M1.8e8](../decisions-and-roadmap.md#m1-8e8). Like for like, the short model's body reads 3.02
    to 3.95 per radian from Mach 1.5. From Mach 1.5 the tunnel reads 2.19 to 4.15 ([Normal force through Mach 1](#normal-force-through-mach-1)).
  - *In whole flights* in wind, body lift, which RocketPy leaves out, is the largest reason a slow
    rocket's drift differs from RocketPy's ([ADR-026][adr-026]). Nothing against a real flight.
  - *Roll*: the spin that [canted](../glossary.md#cant) fins give, against NASA's measured roll
    effectiveness (the rolling moment per degree of cant). Within 5.3% at all 8 readings from Mach
    2.3 to 4.63, and 14.3% to 47.8% high at Mach 1.5 and 1.8. The roll damping reads 11.7% to 27.5%
    high from Mach 1.53 to 2.76 against the US Naval Ordnance Laboratory's (NOL's) wind tunnel, and
    8.8% high on average in the core band and 5.0% in the extended band against Canada's DREV
    free-flight range, both on the Basic Finner, a standard finned test body ([Roll against the Arcas Robin and the Basic Finner](#roll-against-the-arcas-robin-and-the-basic-finner)).
  - *Another program's normal force*, read from RASAero II's export: every row of Calisto's
    export comes back from HPR Sim's table. A flight on a table swings in pitch as the equations
    predict. No real export has flown faster than Mach 0.75
    ([The normal force from RASAero II](#the-normal-force-from-rasaero-ii)).
  - *[Pods](../glossary.md#pod)* take each pod's parts on Barrowman's rules, once per pod. They
    are checked against hand-worked numbers, and against OpenRocket on six probe designs, within
    2% of its apogee below Mach 0.81. No measured flight checks them. Both codes leave out the
    pods' and the body's effect on each other's flow, and HPR Sim a single pod's off-axis moments
    ([Pods](#pods)).
  - *[Tube fins](../glossary.md#tube-fin)*, each tube a ring wing below Mach 0.8: the slope is
    within 3% of five rings measured in a wind tunnel. No tube fin rocket's margin has been checked
    against a flight. The one weak measurement of the tubes' center, a blower-jet test of four small
    models, can't tell HPR Sim and OpenRocket apart. On OpenRocket's example, HPR Sim's apogee is 3.78% higher, a net gap in the drag.
    OpenRocket's tube-fin drag was refined against real flights, so HPR Sim's probably reads
    low. The center of pressure rests on a judgment that moves that example's margin from 0.29 to
    0.79 calibers, against OpenRocket's 1.87. The gap to OpenRocket is measured on 14 probe
    designs and pinned by a test; nothing measured says which code is nearer
    ([Tube fins](#tube-fins), [#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228)).
- **What it leaves out:** the fins' [stall](../glossary.md#stall) past Mach 1.2, and how it moves their center of pressure at any speed ([Fins at large angles](#fins-at-large-angles)). Faster than sound ([transonic and supersonic](../glossary.md#transonic-and-supersonic)):
  - A steep boattail's drag in a thick boundary layer reads high, and nothing corrects for it.
  - A square or rounded fin's drag takes a blunt edge's formula, which reads far high for thin, sharp fins. An airfoil fin's doesn't, past Mach 1. On one measured airfoil it reads 11% high at Mach 1.65 and 2% low at Mach 2.4, or 4% and 21% low given that section's own, sharper edge. On thin double wedges it reads up to 70% high ([Airfoil fins faster than sound](#airfoil-fins-faster-than-sound)).
  - An airfoil fin's lift sits further forward than a flat plate's. The shift is a share of about 4% of its chord at Mach 2, on a section with a thickness ratio of 5%. HPR Sim leaves that out, so the stability margin reads high, the side that flatters.
  - Nothing models a sharp or beveled fin's own wave drag or the drag where fins meet the body.
  - A flight takes a pointed nose and its cylinder from the shock-expansion method, which marches along the body and adds the cylinder's lift.
  - A boattail behind them comes from a measured correlation of boattails of 4° to 9.5°, an extrapolation for steeper ones. HPR Sim stops reading it past the angle where the flow separates ([The body faster than sound in a flight](#the-body-faster-than-sound-in-a-flight)).

  A nose with a vertical tip (power-series, Haack, elliptical) takes a Newtonian cap ahead of the method, checked on a sphere-cone only ([Blunt tips](#blunt-tips)). A lip inside a boattail's wake adds no lift of its own ([A lip in a boattail's wake](#a-lip-in-a-boattails-wake)). A **conical** [flare](../glossary.md#flare) flush with the tube ahead of it flies the method too, last in its run, while its corner's shock stays attached. Checked against **one** measured flare, it reads −1.9% and +7.0% at Mach 1.9 and 2.3 and +13.4% at 2.96. It reads +51.5% and +50.4% at 3.95 and 4.63 ([What a marched flare is worth](#what-a-marched-flare-is-worth)). A flare shallow enough to turn the flow almost not at all is read by an older, rougher method instead. Nothing measures it ([A near-flat flare](#a-near-flat-flare)). Any other widening shape carries slender-body theory's share, and [a step](#a-step-in-radius) a share no tunnel run checks. The rest of the body keeps the method. A body led by a transition or a tube, or with a part that lifts behind a gap, flies slender-body theory whole ([issue #2169](https://github.com/nrdptel/fusionspace-eridanus/issues/2169)). Body lift leaves out the fall in crossflow drag past the critical crossflow Reynolds number ([Body lift](#body-lift)). It reads too large at the few degrees a slope is fitted over. The body alone misses the 15% target the milestone set on six of eleven wind-tunnel rows, by +39.6% at worst. It is within 5% at Mach 3.96 and 4.63 ([The body alone, against the 15% target](#the-body-alone-against-the-15-target)). There are no damping coefficients for pitch and yaw: a flight takes that damping from each part's own local flow. The roll forcing near Mach 1.5 reads high, the roll damping reads high faster than sound, and no committed comparison checks roll below Mach 1.5 ([Roll: forcing and damping](#roll-forcing-and-damping)).

## Code and conventions

Where the code and its sources are, the symbols the page uses, and how the parts' forces add up to
your rocket's center of pressure.

### Code and sources

Code:

- [`hpr_aero::body`](../api/hpr_aero/body/index.html) (bodies of revolution)
- [`hpr_aero::crossflow`](../api/hpr_aero/crossflow/index.html) (body lift)
- [`hpr_aero::fins`](../api/hpr_aero/fins/index.html) (fin sets)
- [`hpr_aero::fin_angle`](../api/hpr_aero/fin_angle/index.html) (fin sets at large angles)
- [`hpr_aero::nose_drag`](../api/hpr_aero/nose_drag/index.html) (noses' drag through Mach 1)
- [`hpr_aero::afterbody`](../api/hpr_aero/afterbody/index.html) (boattails faster than sound)
- [`hpr_aero::shock_expansion`](../api/hpr_aero/shock_expansion/index.html) (the body faster than
  sound)
- [`hpr_aero::blunt_tip`](../api/hpr_aero/blunt_tip/index.html) (a blunt tip's cap and its handover)
- [`hpr_aero::table`](../api/hpr_aero/table/index.html) (tables from other programs)
- [`hpr_aero::tube_fins`](../api/hpr_aero/tube_fins/index.html) (tube fins)
- [`hpr_aero::model`](../api/hpr_aero/model/index.html) (a whole rocket's terms, built from its
  [`Layout`](../api/hpr_design/tree/struct.Layout.html))

Decisions: [ADR-008][adr-008] (normal force and center of pressure) and [ADR-009][adr-009] (drag).
The milestones:

- [M1.5a](../decisions-and-roadmap.md#m1-5a): the subsonic normal force and center of pressure
- [M1.5b](../decisions-and-roadmap.md#m1-5b): the subsonic drag and override tables
- [M1.8a](../decisions-and-roadmap.md#m1-8a): the normal force through Mach 1 ([ADR-027][adr-027])
- [M1.8b1](../decisions-and-roadmap.md#m1-8b1): the drag through Mach 1 ([ADR-028][adr-028])
- [M1.8b3](../decisions-and-roadmap.md#m1-8b3): boattails faster than sound ([ADR-030][adr-030])
- [M1.8c](../decisions-and-roadmap.md#m1-8c): roll ([ADR-031][adr-031])
- [M1.8d](../decisions-and-roadmap.md#m1-8d): the normal force from RASAero II ([ADR-032][adr-032])
- [M1.8e1](../decisions-and-roadmap.md#m1-8e1): the body faster than sound
  ([`hpr_aero::shock_expansion`](../api/hpr_aero/shock_expansion/index.html), [ADR-033][adr-033]),
  flown from [M1.8e2](../decisions-and-roadmap.md#m1-8e2)
- [M1.8e4](../decisions-and-roadmap.md#m1-8e4): the boattail's share of the body faster than sound
- [M1.8e6](../decisions-and-roadmap.md#m1-8e6): body lift's size at every speed and the boattail's
  measured share
  ([`hpr_aero::supersonic_boattail`](../api/hpr_aero/supersonic_boattail/index.html),
  [ADR-037][adr-037])

The rest of transonic and supersonic flow arrives with the rest of
[M1.8](../decisions-and-roadmap.md#m1-8), the supersonic aerodynamics milestone.

A [Loft lesson](../glossary.md#loft-lesson) is something learned from Loft, the project that came
before FusionSpace HPR: usually a mistake it made, sometimes a check worth keeping. This page names
the ones on aerodynamics and the test that covers each.

Sources:

- **[B66]** J. S. and J. A. Barrowman. *The Theoretical Prediction of the Center of Pressure*,
  NARAM-8, 1966 (`barrowman-1966-naram8-nakka`; the Apogee copy lacks pp. 39–50).
- **[B67]** J. S. Barrowman. *The Practical Calculation of the Aerodynamic Characteristics of
  Slender Finned Vehicles*, MS thesis, 1967 (NASA/TM-2001-209983).
- **[TIR]** J. S. Barrowman. *Calculating the Center of Pressure of a Model Rocket*, Centuri TIR-33,
  1970.
- **[N09]** S. Niskanen. *Development of an Open Source model rocket simulation software*, MSc
  thesis, 2009, chapter 3.
- **[TD]** *OpenRocket technical documentation*, version 13.05 (the thesis revised; a document, not code).
- **[G]** R. Galejs. *Wind Instability: What Barrowman Left Out*, Sentinel 39.
- **[762]** MIL-HDBK-762(MI). *Design of Aerodynamically Stabilized Free Rockets*, 1990.
- **[TN2114]** S. M. Harmon and I. Jeffreys. *Theoretical Lift and Damping in Roll of Thin Wings
  with Arbitrary Sweep and Taper at Supersonic Speeds: Supersonic Leading and Trailing Edges*. NACA
  TN 2114, 1950.
- **[D4013]** J. C. Ferris. *Static Stability Investigation of a Single-Stage Sounding Rocket at
  Mach Numbers from 0.60 to 1.20*, NASA TN D-4013, 1967.
- **[D4014]** C. D. Babb and D. E. Fuller. *Static Stability Investigation of a Sounding-Rocket
  Vehicle at Mach Numbers from 1.50 to 4.63*, NASA TN D-4014, 1967.
- **[N6652]** F. J. Regan. *Roll Damping Moment Measurements for the Basic Finner at Subsonic and
  Supersonic Speeds*, NAVORD Report 6652, US Naval Ordnance Laboratory, 1964 (DTIC AD0600975).
- **[DREV]** A. D. Dupuis and W. Hathaway. *Aeroballistic Range Tests of the Basic Finner Reference
  Projectile at Supersonic Velocities*, DREV-TM-9703, DREV (Valcartier, Canada), 1997
  (DTIC ADA636861).
- **[P86]** S. G. Powers, J. K. Huffman and C. H. Fox Jr. *Flight and Wind-Tunnel Measurements
  Showing Base Drag Reduction Provided by a Trailing Disk for High Reynolds Number Turbulent Flow
  for Subsonic and Transonic Mach Numbers*, NASA TP-2638, 1986, Table 4(a), p. 45.
- **[H52]** R. G. Hart. *Effects of Stabilizing Fins and a Rear-Support Sting on the Base Pressures
  of a Body of Revolution in Free Flight at Mach Numbers from 0.7 to 1.3*, NACA RM L52E06, 1952,
  Fig. 8, p. 16.
- **[C56]** J. M. Cubbage Jr. *Jet Effects on Base and Afterbody Pressures of a Cylindrical
  Afterbody at Transonic Speeds*, NACA RM L56C21, 1956, Figs. 7 and 13(a).
- **[S61]** W. E. Stoney. *Collection of Zero-Lift Drag Data on Bodies of Revolution from
  Free-Flight Investigations*, NASA TR R-100, 1961 (`nasa-tr-r-100-stoney-1961`); p. 11, the
  base drag of a conical afterbody.
- **[J53]** J. R. Jack. *Theoretical Pressure Distributions and Wave Drags for Conical Boattails*,
  NACA TN 2972, 1953.
- **[CS51]** E. M. Cortright Jr. and A. H. Schroeder. *Investigation at Mach Number 1.91 of Side
  and Base Pressure Distributions over Conical Boattails without and with Jet Flow Issuing from
  Base*. NACA RM E51F26, 1951.
- **[DN54]** C. A. de Moraes and A. M. Nowitzky. *Experimental Effects of Propulsive Jets and
  Afterbody Configurations on the Zero-Lift Drag of Bodies of Revolution at a Mach Number of 1.59*.
  NACA RM L54C16, 1954.
- **[MJ54]** B. Moskowitz and J. R. Jack. *Aerodynamics of Slender Bodies at Mach Number of 3.12
  … V: Aerodynamic Load Distributions for a Series of Four Boattailed Bodies*, NACA RM E54B11, 1954.
- **[C57]** J. M. Cubbage Jr., *Jet Effects on the Drag of Conical Afterbodies for Mach Numbers of
  0.6 to 1.28*, NACA RM L57B21, 1957.
- **[Love57]** E. S. Love. *Base Pressure at Supersonic Speeds on Two-Dimensional Airfoils and on
  Bodies of Revolution with and without Fins Having Turbulent Boundary Layers*, NACA TN 3819, 1957.
- **[C72]** W. B. Compton III. *Jet Effects on the Drag of Conical Afterbodies at Supersonic
  Speeds*, NASA TN D-6789, 1972.
- **[R1135]** Ames Research Staff. *Equations, Tables, and Charts for Compressible Flow*, NACA
  Report 1135, 1953.
- **[SD56]** C. A. Syvertson and D. H. Dennis. *A Second-Order Shock-Expansion Method Applicable
  to Bodies of Revolution Near Zero Lift*, NACA TN 3527, 1956 (also NACA Report 1328;
  `naca-tn-3527-syvertson-dennis-1956`).
- **[S64]** J. L. Sims. *Tables for Supersonic Flow Around Right Circular Cones at Small Angle of
  Attack*, NASA SP-3007, 1964 (`nasa-sp-3007-sims-1964-cones-small-alpha`).
- **[J77]** L. H. Jorgensen. *Prediction of Static Aerodynamic Characteristics for Slender Bodies
  Alone and With Lifting Surfaces to Very High Angles of Attack*, NASA TR R-474, 1977
  (`nasa-tr-r-474-jorgensen-1977`).
- **[WP68]** W. D. Washington and W. Pettis Jr., *Boattail Effects on Static Stability at Small
  Angles of Attack*. U.S. Army Missile Command report RD-TM-68-5, 1968
  (`washington-pettis-1968-rd-tm-68-5`).
- **[J68]** C. M. Jackson Jr., W. C. Sawyer and R. S. Smith. *A Method for Determining Surface
  Pressures on Blunt Bodies of Revolution at Small Angles of Attack in Supersonic Flow*, NASA TN
  D-4865, 1968 (`nasa-tn-d-4865-jackson-1968`).
- **[H66]** R. L. Hamner and A. D. Leff. *Linear Aerodynamic Loads on Cone-Cylinders at Mach Numbers
  from 0.7 to 2.0*, NASA CR-413, 1966 (`nasa-cr-413-hamner-leff-1966`).
- **[Hu59]** E. Huntley. *Wind Tunnel Measurements of Normal Force and Pitching Moment on Four
  Cone-Cylinder Combinations at Transonic and Supersonic Speeds*, ARC CP 507, 1959
  (`arc-cp-507-huntley-1959`).
- **[J61]** B. M. Jaquet. *Aerodynamic Characteristics at a Mach Number of 3.10 of Several
  Fourth-Stage Shapes of the Scout Research Vehicle*, NASA TN D-916, 1961
  (`nasa-tn-d-916-jaquet-1961`).
- **[S62]** A. Seiff. *Secondary Flow Fields Embedded in Hypersonic Shock Layers*, NASA TN D-1304,
  1962 (`nasa-tn-d-1304-seiff-1962`).
- **[R22]** C. E. Rogers. *RASAero II Comparisons with ARCAS Center of Pressure (CP) and Drag
  Coefficient (CD) Wind Tunnel Data*, Rogers Aeroscience, 2022 (slides).
- **[RAS]** C. E. Rogers and D. Cooper. *Rogers Aeroscience RASAero II Aerodynamic Analysis and
  Flight Simulation Program Users Manual*, version 1.0.2.0, 2019.
- **[F57]** H. S. Fletcher. *Experimental Investigation of Lift, Drag, and Pitching Moment of Five
  Annular Airfoils*, NACA TN 4117, 1957 (`naca-tn-4117-fletcher-1957-annular-airfoils`).
- **[H65]** S. F. Hoerner. *Fluid-Dynamic Drag*, 1965, p. 7-13, *Ring Foil*; p. 3-12,
  Fig. 20, the forebody pressure drag of blunt heads; and p. 3-20, eq. 35, the subsonic base
  drag of a body of revolution (`hoerner-1965-fluid-dynamic-drag`).
- **[HB85]** S. F. Hoerner and H. V. Borst. *Fluid-Dynamic Lift*, 1985, p. 19-16, *Ducted Body*
  (`hoerner-borst-1985-fluid-dynamic-lift`).
- **[W21]** N. Wagner. *Theoretical and Experimental Investigation into the Flight of an X-Zylo*,
  arXiv:2102.02647, 2021, eq. 15, quoting J. Weissinger, *Zur Aerodynamik des Ringflügels*, 1955
  (`arxiv-2102.02647-x-zylo-ring-wing`).
- **[DATCOM]** R. D. Finck. *USAF Stability and Control DATCOM*, AFWAL-TR-83-3048, revised 1978
  (DTIC ADB072483), sections 2.2.1, 4.1.3.3 and 4.1.3.4.
- **[HN83]** M. J. Hemsch and J. N. Nielsen. *Equivalent Angle-of-Attack Method for Estimating
  Nonlinear Aerodynamics of Missile Fins*, Journal of Spacecraft and Rockets 20(4), 1983.
- **[A01]** J. M. Allen. *Parametric Fin-Body and Fin-Plate Database for a Series of 12 Missile
  Fins*, NASA TM-2001-210652, 2001.
- **[PNK57]** W. C. Pitts, J. N. Nielsen and G. E. Kaattari. *Lift and Center of Pressure of
  Wing-Body-Tail Combinations at Subsonic, Transonic, and Supersonic Speeds*, NACA Report 1307,
  1957 (`naca-report-1307-pitts-nielsen-kaattari-1957-wing-body-tail-lift`).
- **[TM33]** G. I. Taylor and J. W. Maccoll. *The Air Pressure on a Cone Moving at High Speeds*,
  Proceedings of the Royal Society A 139, 1933, pp. 278–311: the exact flow around a cone.
- **[DATCOM]** R. D. Finck. *USAF Stability and Control DATCOM*, AFWAL-TR-83-3048, 1978 revision:
  §4.2.3.1, the wave drag of ogive noses, and §4.1.5.1, a wing's
  (`usaf-datcom-1978-afwal-tr-83-3048`).
- **[GW73]** L. Gaudet and K. G. Winter. *Measurements of the Drag of Some Characteristic Aircraft
  Excrescences Immersed in Turbulent Boundary Layers*, Royal Aircraft Establishment, RAE-TM-AERO-1538, 1973.
- **[NQC63]** J. F. Nash, V. G. Quincey and J. Callinan. *Experiments on Two-Dimensional Base Flow at
  Subsonic and Transonic Speeds*, Aeronautical Research Council, Reports and Memoranda, Report 3427, 1963.
- **[H52]** R. N. Hopko. *Preliminary Free-Flight Investigation of the Effects of Rivets and Lap
  Joints on the Drag of Bodies at Zero Lift at Supersonic Mach Numbers to 2.1*, NACA RM L52F09, 1952.
- **[ARP33]** E. N. Jacobs, K. E. Ward and R. M. Pinkerton. *The Characteristics of 78 Related Airfoil
  Sections from Tests in the Variable-Density Wind Tunnel*, NACA Report 460, 1933: the four-digit
  sections and their edge radius.
- **[AD45]** I. H. Abbott, A. E. von Doenhoff and L. S. Stivers. *Summary of Airfoil Data*, NACA Report
  824, 1945: the NACA 65-009's edge radius.

### Conventions

An aerodynamic coefficient is a force divided by the [dynamic
pressure](../glossary.md#dynamic-pressure) $q$ and by the reference area. $q$ is the pressure
of the oncoming air, $\tfrac12 \rho V^2$, with $\rho$ the air's density and $V$ the airspeed. A
coefficient has no units, so one number describes a small rocket and a large one of the same shape. These are the
page's symbols; each section also defines its own.

| symbol | meaning | unit |
|---|---|---|
| $d_{\mathrm{ref}}$, $A_{\mathrm{ref}}$ | the reference diameter, and the [reference area](../glossary.md#reference-area) $A_{\mathrm{ref}} = \pi d_{\mathrm{ref}}^2/4$ that every coefficient here is divided by | m, m² |
| station, $X$ | a [station](../glossary.md#station): a position along the rocket, in meters aft of the nose tip ([Frames](frames.md), [Design tree](design.md)) | m |
| $x_B$, $y_B$, $z_B$ | the axes of the [body frame](../glossary.md#body-frame), fixed to the rocket: $z_B$ along its axis toward the nose, $x_B$ the direction around the body that fins are placed from, and $y_B$ square to both | none |
| $M$ | the [Mach number](../glossary.md#mach-number): airspeed divided by the speed of sound | none |
| $\alpha$ | the total [angle of attack](../glossary.md#angle-of-attack): the angle between the nose direction $+z_B$ and the rocket's velocity relative to the air, from 0 to $\pi$ ([Frames](frames.md#aerodynamic-angles)). The oncoming air flows the opposite way, so at $\alpha = 0$ it meets the nose head-on | rad |
| $\varphi$ | the flow roll: which way around the body the air crosses it, measured from $x_B$ toward $y_B$ ([Frames](frames.md#aerodynamic-angles)) | rad |
| $C_N$ | the coefficient of the [normal force](../glossary.md#normal-force): the sideways push, square to the axis, in the plane that holds the axis and the airflow | none |
| $C_{N\alpha}$ | the [normal-force slope](../glossary.md#normal-force-slope): how fast $C_N$ grows with $\alpha$. It is $C_N/\alpha$ for $\alpha > 0$, and the derivative $\partial C_N/\partial\alpha$ at $\alpha = 0$ ([N09] eq. 3.8) | per rad |
| $C_Y$ | the side-force coefficient: a sideways push across that plane, along $z_B$ × the direction the air crosses in. Only sets of one or two fins produce it | none |
| CP | the [center of pressure](../glossary.md#center-of-pressure-cp): the station where the normal force acts | m |

The rocket's CP is the average of its components' CPs $X_i$, each weighted by that component's
slope ([B66] p. 38; [N09] eq. 3.29):

$$
X = \frac{\sum_i C_{N\alpha,i}\, X_i}{\sum_i C_{N\alpha,i}}
$$

The components $i$ are the
nose cones, transitions, body tubes and fin sets; below Mach 1.2 a body tube's own slope is 0 (*Bodies of
revolution*, below). A rocket whose slopes add up to zero has no CP.

In code, the page uses these names:

| name | what it is |
|---|---|
| [`Layout`](../api/hpr_design/tree/struct.Layout.html) | a design resolved into placed parts, from [`Rocket::layout`](../api/hpr_design/tree/struct.Rocket.html#method.layout); it holds the reference diameter ([`reference_diameter_m`](../api/hpr_design/tree/struct.Layout.html#structfield.reference_diameter_m)) |
| [`AeroModel`](../api/hpr_aero/model/struct.AeroModel.html) | a rocket's aerodynamic terms, built from its `Layout` |
| [`Flow`](../api/hpr_aero/model/struct.Flow.html) | the conditions a model is evaluated at: $M$, $\alpha$ and $\varphi$ |
| [`NormalForce`](../api/hpr_aero/model/struct.NormalForce.html) | the result, for the whole rocket or one component: $C_N$ (`coefficient`), $C_{N\alpha}$ (`slope_per_rad`), the CP (`cp_station_m`, `None` when there is none) and $C_Y$ (`side_coefficient`) |
| [`NormalForce::moment_m`](../api/hpr_aero/model/struct.NormalForce.html#structfield.moment_m) | the normal force's turning effect about the nose tip, divided by $q$ and $A_{\mathrm{ref}}$: $\sum C_{N,i} X_i$, in meters. At an angle of attack the CP is `moment_m` / $C_N$; unlike the CP, `moment_m` is defined even when the forces cancel |

<a id="your-rockets-centre-of-pressure"></a>

### Your rocket's center of pressure

HPR Sim works out the CP from the rocket's shape alone, the way
[Barrowman's method](../glossary.md#barrowmans-method) does by hand. Each nose, transition and fin
set gets its own slope and CP (the next two sections).  [Your own rocket](../your-own-rocket.md) prints the CP, the center of gravity
and the stability margin of an example rocket.

To get it in code:

1. Take the rocket's `AeroModel` from a simulation with
   [`Simulation::aero`](../api/hpr_sim/flight/struct.Simulation.html#method.aero), or build one
   from a design with `Rocket::layout` and [`AeroModel::new`](../api/hpr_aero/model/struct.AeroModel.html#method.new).
2. Call [`AeroModel::normal_force`](../api/hpr_aero/model/struct.AeroModel.html#method.normal_force)
   with [`Flow::axial`](../api/hpr_aero/model/struct.Flow.html#method.axial)`(mach)`: the air
   straight along the axis, at a Mach number below 5. The result's
   [`cp_station_m`](../api/hpr_aero/model/struct.NormalForce.html#structfield.cp_station_m) is the
   CP, in meters aft of the nose tip, and its `slope_per_rad` is the rocket's $C_{N\alpha}$.
3. [`AeroModel::components`](../api/hpr_aero/model/struct.AeroModel.html#method.components), at
   the same flow, lists each component's share, which shows what moves the CP.

What changes it:

- **Speed.** Below Mach 1.2 only the fins' terms change with Mach number; past it the bodies' can
  too ([The body faster than sound in a flight](#the-body-faster-than-sound-in-a-flight)). Up to
  Mach 0.8 the fins' slope grows through the Prandtl-Glauert factor, the classic correction for the
  air's compressibility. Its effect grows as the speed nears that of sound (*Prandtl-Glauert*, under
  Fins). How much a fin set gains depends on its span, area and sweep. So as the rocket speeds
  up, the CP moves toward its fins:
  - With fins only at the tail, it moves aft.
  - With canards (a second fin set near the nose) as well, both sets gain. The CP can move either
    way, depending on each set's shape and place.
  - Up to Mach 0.8 HPR Sim keeps each fin set's own CP a quarter of the way along its
    [mean aerodynamic chord](#fins) (MAC). The MAC is a weighted average of its chords. From there the CP moves
    aft. The fins' slope grows up to where supersonic theory starts, Mach 1.2 or later, and falls
    past it ([Fins through Mach 1](#fins-through-mach-1)). So a fast rocket's CP moves forward
    again.

  `Flow::axial(0.0)` gives the low-speed CP that Barrowman's method gives by hand.
- **Angle.** `Flow::axial` gives the small-angle CP. At an angle of attack, body lift adds a force
  at each body's side-view centroid (the center of its outline seen from the side), and the fins'
  force follows a curve through their stall. The CP moves with both (*Bodies of revolution* and
  [Fins at large angles](#fins-at-large-angles), below).
- **Stability.** A rocket is statically stable when its CP is aft of its
  [center of gravity](../glossary.md#center-of-gravity-cg) (CG).
  - [`Assembly::mass_properties`](../api/hpr_design/config/struct.Assembly.html#method.mass_properties)
    gives the rocket's mass, CG and inertia $t$ seconds after ignition. A simulation's assembly
    comes from [`Simulation::assembly`](../api/hpr_sim/flight/struct.Simulation.html#method.assembly).
  - Its [`cg_m`](../api/hpr_design/mass/struct.MassProperties.html#structfield.cg_m) is the CG in
    body axes, so the CG's station is `−cg_m.z`.
  - The CP's station less the CG's, divided by $d_{\mathrm{ref}}$, is the
    [stability margin](../glossary.md#stability-margin) in [calibers](../glossary.md#caliber).
  - [Flight metrics](metrics.md) gives the margin from the rail exit to apogee or the first
    [deployment](../glossary.md#deployment), with the air along the axis. It gives the margin at
    Mach 0 (the static margin) and at the flight's Mach number (the flight margin). It gives none
    where the slopes all but cancel.

## Bodies of revolution

Nose cones, transitions and body tubes, from the outer profile. A shoulder (the sleeve of a nose or
transition that slides into the next tube) is inside the body and adds nothing. For one component:

| symbol | meaning | unit |
|---|---|---|
| $l$ | its length | m |
| $A(x)$ | its cross-section area $x$ aft of its fore end; $A(0)$ at the fore end, $A(l)$ at the aft end | m² |
| $V$ | its volume | m³ |
| $X_B$ | its CP, aft of its own fore end (not the body axis $x_B$) | m |
| $A_{\mathrm{plan}}$ | its planform area: the area of its outline seen from the side. Body lift acts at its centroid, the center of that area | m² |

Body lift is the extra push of the air crossing the body at larger angles of attack. It grows with
$\sin^2\alpha$, so it adds nothing to the slope at $\alpha = 0$. Its size is in
[Body lift](#body-lift), below.

The slope ([B66] eq. 10, [B67] eq. 3-65, [N09] eq. 3.19):

$$
(C_{N\alpha})_B = \frac{2}{A_{\mathrm{ref}}}\,[A(l) - A(0)]\,\frac{\sin\alpha}{\alpha}
$$

The CP, aft of the fore end ([B66] eq. 28, [B67] eq. 3-89, [N09] eq. 3.28):

$$
X_B = \frac{l A(l) - V}{A(l) - A(0)}
$$

The moment slope ([N09] eq. 3.25):

$$
\frac{2}{A_{\mathrm{ref}}}\,[l A(l) - V]\,\frac{\sin\alpha}{\alpha}
$$

Body lift, at the planform centroid ([Body lift](#body-lift); [J77] eq. 2.12):

$$
C_N = \eta C_{dn}\, \frac{A_{\mathrm{plan}}}{A_{\mathrm{ref}}} \sin^2\alpha
$$

- A nose with a sharp tip has slope 2. A cylinder has 0 and no CP. A boattail has a negative slope.
  The CP formula for a frustum (a cone with its tip cut off), [B66] eq. 44, still holds for a
  boattail ([B66] p. 21).
- **Radius steps (an extrapolation).** A step where one body component meets the next adds
  $(2/A_{\mathrm{ref}})\,\Delta A$ at the joint. This is the limit of a transition whose length goes
  to zero. So the body's total slope is [B66] eq. 10 over the whole body. [B67] p. 18 assumes no
  discontinuities, so this goes beyond the source. Leaving the step out would silently drop its slope (a 27 mm (1.1 in) nose base on
  a 29 mm (1.1 in) tube loses 13%). It is reported with the aft component (`BodyAero::step_area_m2`). A
  blunt front face gets no term, as eq. 10 gives. The design checks warn about steps
  (`radius_step`). The real flow separates there, and the drag buildup counts it as a zero-length
  shoulder or boattail (*Steps in radius*, under Drag).
- $V$ and the planform come from integrating the real profile (`hpr_design::revolve`), so ogive,
  power, parabolic and Haack transitions ([Shapes](shapes.md#profiles)) get their own CP. Loft used
  the conical transition's CP formula for every shape ([Loft lesson
  L9](../decisions-and-roadmap.md#l9)).
  [B66] puts a tangent ogive nose's CP at $0.466\,L$ instead, with $L$ the nose's length: 0.2–0.9%
  different at [fineness](../glossary.md#fineness-ratio) 2.8–5.
- Slender-body theory's slope has no Mach term. [B67] p. 18 leaves body compressibility out,
  calling that conservative "from a static stability point of view", since the slope rises near
  Mach 1. For the margin, leaving it out errs the other way. On most rockets the body's slope is
  the nose's, and the nose lifts ahead of the CP. Leaving its rise out puts the CP aft, so the
  margin reads high, the side that flatters. A [flare](../glossary.md#flare) lifts aft of the CP,
  so its own rise works the other way. Past Mach 0.8
  [the transonic margin warning (#1198)](https://github.com/nrdptel/fusionspace-eridanus/issues/1198)
  says the margin reads high. Its issue names the fixed body slope as one cause, beside the fins'
  straight-line join. [N09] p. 22 takes the body's normal force as the same at all speeds.
  Faster than Mach 1.2 a flight can use another method
  ([The body faster than sound in a flight](#the-body-faster-than-sound-in-a-flight)).
- Body lift is zero at $\alpha = 0$, so Barrowman's worked examples don't test it.

### Body lift

*Changed in [M1.8e6](../decisions-and-roadmap.md#m1-8e6)* ([ADR-037][adr-037]): until then HPR Sim
used Galejs's constant, $C_N = K (A_{\mathrm{plan}}/A_{\mathrm{ref}}) \sin^2\alpha$ with $K = 1.1$ at every speed.



> **How far to trust it.** It is Jorgensen's method ([J77]) with HPR Sim's own way of combining
> two of his figures. Against NASA's Arcas Robin body alone, the tunnel plotted 62 angles, 5.5° to
> 21.7°, at Mach 1.5 to 4.63. HPR Sim's normal force with body lift is within 15% at 48; where the
> air crosses the body faster than sound it reads 1% to 16% high. Below Mach 1 the only check is
> that body's slope; at Mach 0.6 it reads 25% high, against readings the tunnel determines poorly.
> No real flight checks it: the [real flights](../accuracy.md#real-flights) compare heights, not
> drift, so far. Whether it beats Galejs's constant for a slow rocket leaving the rail in wind is
> open.

That slope was fitted from −4° to +4°, and below Mach 1 body lift adds a little to it. The air
crosses the body faster than sound from crossflow Mach 0.95. With Galejs's constant, 34 of the 62
angles are within the 15% target, and the body reads 41% high at Mach 0.6, against the same poorly determined
readings.

At an angle of attack $\alpha$ the air meets the body partly from the side, at $V \sin\alpha$. Behind a
long cylinder in a cross-wind the air separates, and the drag of that separated flow pushes the
body sideways. Jorgensen sizes body lift from that drag through two factors. $C_{dn}$ is the drag
coefficient of an infinitely long circular cylinder in the crossflow. $\eta$ is the ratio of a
finite cylinder's to an infinite one's. Both depend on the *crossflow Mach number*
$M_n = M \sin\alpha$, the Mach number of the air crossing the body. $\eta$ also depends on the
body's [fineness](../glossary.md#fineness-ratio) $f$,
its length over its largest diameter.

| term | formula or value | source |
|---|---|---|
| body lift | $C_N = \eta C_{dn} (A_{\mathrm{plan}}/A_{\mathrm{ref}}) \sin^2\alpha$, at each part's planform centroid | [J77] eq. 2.12, p. 10 |
| crossflow Mach number | $M_n = M \sin\alpha$ | [J77] eq. 2.3, p. 8 |
| $C_{dn}$ | 1.20 up to $M_n$ 0.2, rising to 1.334 at 0.5 and 1.985 at 1.0, then falling to 1.266 at 4.8 | [J77] Fig. 1, p. 75 |
| $\eta$ at low $M_n$, $\eta_4(f)$ | 0.577 at $f$ = 2, 0.685 at 10, 0.753 at 20, 0.815 at 40 | [J77] Fig. 4, p. 77 |
| $\eta$ with $M_n$, $\eta_6$ | 0.69 at 0; 0.717, 0.804, 0.815, 0.845, 0.994, 0.979, 0.769, 0.910 and 0.937 at 0.4 to 1.2 in steps of 0.1; 0.985 at 1.4; 0.984 at 1.6 | [J77] Fig. 6, p. 78 |
| $\eta$ for fineness $f$ | the equation below, $r$ the most $s = (\eta_6 - 0.69)/0.31$ has reached up to that $M_n$ | HPR Sim's, a judgment |

$$
\eta = \eta_6\,\frac{\eta_4(f) + (1 - \eta_4(f))\, r}{0.69 + 0.31\, r}
$$

- **$C_{dn}$** is Jorgensen's value below the critical crossflow Reynolds number, where the air
  separates from a smooth cylinder early: "$C_{dn} = 1.2$" at low speed (p. 15). From $M_n$ 0.6 to 1.2
  HPR Sim takes the points Jorgensen marks as extrapolated from NASA Ames wind-tunnel data. From 1.4
  it takes his curve through the supersonic experiments.
- **$\eta$.** (Jorgensen's; the shock-expansion method below uses $\eta$ for something else.) Fig. 4
  gives $\eta$ against length for cylinders measured only at low speed. Fig. 6 gives
  how $\eta$ grows toward 1 as the crossflow speeds up, but only for the two bodies it was computed
  from. Jorgensen divided the $\eta C_{dn}$ those bodies' (fineness 10 and 12) measured normal force
  gives (his Fig. 5) by Fig. 1's $C_{dn}$. For any other fineness HPR Sim scales Fig. 6's $\eta$ by how
  much Fig. 4 changes it for the body's length. It lets that scaling fade by the share $s$ Fig. 6
  has risen toward 1. The share it uses, $r$, never falls back. Fig. 6 dips at $M_n = 1$ only
  because Jorgensen divided by Fig. 1's peak there, not because length counts again. Below $M_n$
  0.8, where Fig. 6 only rises, this is $\eta = \eta_4 + (1 - \eta_4)\, s$; past 0.8 every fineness takes
  Fig. 5's $\eta C_{dn}$ to within 0.3%. That rule is HPR Sim's; it gives Fig. 6 back for a body of
  fineness about 10.6 and stays below 1.
- **Sampled, not smoothed.** Near $M_n = 1$ Fig. 1's $C_{dn}$ peaks and Fig. 6's $\eta$ dips, each
  steeply. HPR Sim reads both at the eleven crossflow Mach numbers Jorgensen computed Fig. 6 at and
  interpolates between them. So their product is his own $\eta C_{dn}$ there: within 3% of his Fig.
  5 at all ten points from 0.5 to 1.6 (test `the_product_follows_figure_5`).

**A worked example.** NASA's short Arcas Robin model without fins, fineness 18.18, has a planform
of 20.79 times its cross-section. At Mach 2.3 and $\alpha = 12.56^\circ$, $M_n = 2.3 \times \sin 12.56^\circ = 0.50$.
Fig. 4 gives $\eta_4 = 0.742$; Fig. 6 gives $\eta_6 = 0.804$, so

$$
\begin{aligned}
s &= (0.804 - 0.69)/0.31 = 0.368, \\
\eta &= 0.742 + 0.258 \times 0.368 \\
&= 0.837.
\end{aligned}
$$

With $C_{dn} = 1.334$, $\eta C_{dn} = 1.117$, and body lift is

$$
1.117 \times 20.79 \times \sin^2 12.56^\circ = 1.10.
$$

Adding the attached-flow part (the method's slope at small
angles, without crossflow), HPR Sim's body gives $C_N$ 1.632 there; the tunnel measured 1.63. This point happens to agree closely; across the 62 points the spread is −22.3% to +31.7% (table below).

**What changes in a flight.** At the low crossflow speeds of most flights $\eta C_{dn}$ is $1.2\,\eta_4(f)$:
0.82 at fineness 10, 0.90 at 20, 0.95 at 30, against Galejs's 1.1. A slow rocket leaving the rail
in wind feels it most ([Validity and open questions](#validity-and-open-questions)). The tunnel
points where HPR Sim reads high, the air crossing the body faster than sound, are at 12° to 21° from
Mach 2.96 up. A flight meets such angles that fast only if it is unstable or hit by a strong gust.

**How it was checked.** The Arcas Robin wind tunnel measured the body alone from −5° to 21° at six
Mach numbers ([TN D-4014](#code-and-sources)). The points above +4° were read for this milestone
into
[`arcas-robin-high-alpha.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-high-alpha.json)).
[`arcas-robin-crossflow.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-crossflow.json)
compares HPR Sim's body at each point, with the pointed nose fitted to the tunnel's and the lip left
off ([Checking the shock-expansion method](#checking-the-shock-expansion-method)):

| crossflow Mach number $M_n$ | points | HPR Sim's $C_N$ against the tunnel's | with Galejs's $K = 1.1$ |
|---|--:|--:|--:|
| under 0.45 | 21 | −6.9% to +31.7% | +1.9% to +61.4% |
| 0.45 to 0.95 | 25 | −22.3% to +13.0% | −21.1% to +17.0% |
| 0.95 and over | 16 | +0.8% to +16.5% | −21.7% to −7.1% |

At the lowest crossflow speeds the readings can't split what is left between body lift and the slope
at $\alpha \to 0$ ([Checking the shock-expansion method](#checking-the-shock-expansion-method)).
Where the air crosses faster than sound, HPR Sim's $\eta C_{dn}$ (1.45 to 1.61) is above what the
tunnel's points need (1.26 to 1.54). Jorgensen's $\eta C_{dn}$ was worked out from measured normal force
less his own attached-flow term, $\sin 2\alpha \cos(\alpha/2)$. HPR Sim pairs it with its own,
$\sin\alpha$ times its slope. That term is 8% larger at 20°. Faster than sound it carries
the method's slope for the nose and cylinder, 2.55 to 3.40 against slender-body theory's 2. Two cautions from Jorgensen: his $\eta$ comes from cylinders measured "only at
very low subsonic Mach numbers" (p. 17). The other: the tunnel tripped its boundary layer. That can
move the flow past the critical crossflow Reynolds number, where $C_{dn}$ falls to "between about
0.15 and 0.30" (p. 15).

**Bodies alone up to Mach 0.6.** Published tunnel tests of bodies without fins need a smaller
$\eta C_{dn}$ than HPR Sim's on eleven runs
([the research note that gathers them](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/body-lift-below-critical-crossflow.md)).
A test needs the $\eta C_{dn}$ that makes HPR Sim's formula give its measured normal force. The
eleven are at Mach 0.25 to 0.6, on bodies of fineness 10 to 16.5. From 12° to 26° of angle of
attack they need $\eta C_{dn} = 0.25$ to $0.66$, one zero-shifted reading aside, where HPR Sim's
is $0.83$ to $0.88$. So HPR Sim's body alone reads 23% to 75% above the body's whole measured
normal force there.

One run at Mach 0.6 needs more: from 20° to 26° of angle its measured force needs $1.00$ to
$1.04$, 16% to 20% above HPR Sim's. A second body in the same tunnel, at the same Reynolds
number, needs $1.09$ at 26.8° of angle, 28% above. The two longest bodies, of fineness about 18
and 24 at Mach 0.6, were tripped and boattailed. If their boattails lose lift as HPR Sim computes,
they need $0.70$ to $0.90$ from 8° to 21° of angle; if they lose none, $0.41$ to $0.59$ from 8° to 17°.

A crossflow Reynolds number of $2 \times 10^5$ doesn't mark where the needed coefficient changes
in these tests. On nine of the eleven runs that need less, the crossflow Reynolds number,
$Re_d \sin\alpha$ with $Re_d$ the Reynolds number on the body's diameter, never reaches it. In two
tunnels that swept $Re_d$ at Mach 0.59 and 0.6, the needed coefficient drops between
$Re_d = 1.3 \times 10^5$ and $2.3 \times 10^5$ in one and $2.2 \times 10^5$ and $4.3 \times 10^5$
in the other. In the first, the crossflow Reynolds number is below $0.8 \times 10^5$ where it
drops. Below each drop, at $Re_d = 1.0 \times 10^5$ to $2.2 \times 10^5$, three runs need a
coefficient that grows with angle and reaches HPR Sim's between 15° and 19.5°.

No test covers a hobby rocket leaving the rail. None is below Mach 0.3 at fineness 10 to 25 with
the boundary layer shown to separate while laminar. That is the flow Jorgensen's $C_{dn} = 1.2$
is for ([J77] p. 15). None is below $Re_d = 1.0 \times 10^5$, where rockets on 38 mm (1.5 in)
tubes sit from 15° of angle up in a 20 mph (8.9 m/s) crosswind, and on 54 mm (2.1 in) tubes from
20°.

One test at Mach 0.12, a body of fineness 8.4 at $Re_d = 1.6 \times 10^5$ in a Cranfield tunnel,
needs a level $\eta C_{dn} = 0.23 \pm 0.025$ from 5° to 17° of angle, where HPR Sim's is $0.81$.
By its $Re_d$ it belongs with the runs whose need grows, and by its level need with the low ones.
So the growing need isn't shown at a hobby rocket's Mach number.

Whether a hobby rocket's body needs the lower values or the higher is unknown, and the answer
moves its center of pressure. On the note's two generic finned rockets, the lower values put it
aft of HPR Sim's, so HPR Sim's margin reads smaller than theirs, the cautious side. Where a body
needs more, as one run does from 20° of angle up, HPR Sim's margin reads larger, the flattering
side. None of the published methods the note read says when the low values apply. A switch that
picked them wrongly would flatter, so HPR Sim keeps Jorgensen's coefficient.

**What it leaves out.** HPR Sim omits that fall past the critical crossflow Reynolds number (about
$2 \times 10^5$, [J77] Fig. 2), which Jorgensen computes only for illustration. It omits roughness
and fins' effect on the body's crossflow. It also omits Jorgensen's own attached-flow term,
$\sin 2\alpha \cos(\alpha/2)$, in place of HPR Sim's $\sin\alpha$.
Galejs's constant stays available for comparison
([`BodyLift::Galejs`](../api/hpr_aero/crossflow/enum.BodyLift.html), with
[`AeroModel::with_body_model`](../api/hpr_aero/model/struct.AeroModel.html#method.with_body_model)):
[G] cites Hoerner's 1.1 to 1.5 and fitted 1.0 to his own data.

### Bodies faster than sound

*Flown faster than sound for a pointed nose and its cylinder* ([The body faster than sound in a flight](#the-body-faster-than-sound-in-a-flight), below). This is
[M1.8e1](../decisions-and-roadmap.md#m1-8e1)'s method, the second-order shock-expansion method as a
tested library model. Against its report's wind-tunnel data, 117 of
120 slopes are within 0.2 per radian. On the Arcas Robin's body it reads from 16% high at Mach 1.5
to 26% low past Mach 3 at $\alpha \to 0$. That comparison leaves out the [body
lift](../glossary.md#body-lift) a flight adds. Compared the way the tunnel measures, the
body reads high
([Checking the shock-expansion method](#checking-the-shock-expansion-method), under
Verification). It needs a pointed tip; a blunt or vertical one (power-series, elliptical and
Haack noses) takes a Newtonian cap ahead of it ([Blunt tips](#blunt-tips), below).

Slender-body theory, above, gives a pointed nose a slope of 2 and a cylinder none, at any speed.
Faster than sound that is too little. The air speeds up around the shoulder where the nose meets
the cylinder, and its pressure then recovers along the cylinder toward the free stream's. At an
angle of attack it recovers unevenly around the body, so the cylinder carries lift too, more the
longer it is. NASA measured the Arcas Robin's body alone at 3.9 per radian at Mach 3.96, where
slender-body theory gives 2 for its nose.

HPR Sim computes that lift by Syvertson and Dennis's *second-order shock-expansion method* ([SD56]).
It does so for a body with a pointed tip and supersonic flow everywhere on it, as the slope at small
angles of attack ($\alpha \to 0$). The older *generalized* shock-expansion method holds the pressure
constant along each straight piece of the profile. The second-order method also carries the pressure's
rate of change across each corner, so the pressure can recover along a piece:

1. **The tangent body.** The profile becomes straight elements, each tangent to it. The first is at
   the tip. The rest are at equal steps along a curved nose (ten per curved piece, the report's own
   choice), one per cone or cylinder. Where two elements meet is a corner.
2. **The tip** is a cone, so its flow is exactly a cone's. The Taylor-Maccoll equation, the exact
   equation of supersonic flow over a cone, is integrated from the shock to the surface ([R1135] eq.
   177). The shock must be *attached*, touching the tip, which holds up
   to a half-angle that grows with the Mach number. For cones under 0.03°, where that equation
   can't be integrated, HPR Sim takes slender-cone linear theory, blended in up to 0.06°.
3. **Around each corner** the flow turns by a
   [Prandtl-Meyer expansion](../glossary.md#prandtl-meyer-expansion).
4. **Along each element** the pressure relaxes from its value behind the corner toward the pressure
   on the element's *tangent cone*. It is the cone, pointed into the oncoming flow, whose
   surface has the body's local slope there. The lift per unit length relaxes the same way,
   toward that cone's.
5. **The slope and CP** follow by adding the lift over the body.

The pressure along an element ([SD56] eqs. 8, 9):

$$
\begin{aligned}
p &= p_c - (p_c - p_2)\, e^{-\eta}, \\
\eta &= \frac{(\partial p/\partial s)_2\,(x - x_2)}{(p_c - p_2)\cos\delta_2}
\end{aligned}
$$

The gradient behind a corner ([SD56] eqs. 4, 6):

$$
\begin{aligned}
\left(\frac{\partial p}{\partial s}\right)_2
&= \frac{B_2}{r}\left(\frac{\Omega_1}{\Omega_2}\sin\delta_1 - \sin\delta_2\right) \\
&\quad + \frac{B_2\Omega_1}{B_1\Omega_2}\left(\frac{\partial p}{\partial s}\right)_1, \\
B &= \frac{\gamma p M^2}{2(M^2 - 1)}
\end{aligned}
$$

The gradient at an element's end ([SD56] eq. 10):

$$
\left(\frac{\partial p}{\partial s}\right)_3
= \frac{p_c - p_3}{p_c - p_2}\left(\frac{\partial p}{\partial s}\right)_2
$$

The lift per unit length ([SD56] eqs. 5, 19):

$$
\begin{aligned}
\Lambda &= (1 - e^{-\eta})\tan\delta\left(\frac{\mathrm{d}C_N}{\mathrm{d}\alpha}\right)_{\mathrm{tc}} \\
&\quad + \frac{\lambda_2}{\lambda_1}\, e^{-\eta}\,\Lambda_1, \\
\lambda &= \frac{2\gamma p}{\sin 2\mu}
\end{aligned}
$$

The slope and CP ([SD56] eqs. 14, 21):

$$
\begin{aligned}
C_{N\alpha} &= \frac{2\pi}{A_{\mathrm{ref}}}\int \Lambda r\,\mathrm{d}x, \\
x_{\mathrm{cp}} &= \frac{\int \Lambda r x\,\mathrm{d}x}{\int \Lambda r\,\mathrm{d}x}
\end{aligned}
$$

$\delta$ is an element's angle to the axis, and $p$ the pressure over the free stream's (the
undisturbed air ahead of the rocket). $M$ is the Mach number at the surface, and $r$ the radius at
the corner. $\Omega$ is how much a thin tube of flowing air widens as its Mach number rises. It
is the tube's area over its area at Mach 1 ([SD56] eq. 7). $\mu$ is the Mach angle $\arcsin(1/M)$.
$(\mathrm{d}C_N/\mathrm{d}\alpha)_{\mathrm{tc}}$ is the slope of the tangent cone, digitized by hand
from the report's Fig. 2 into a table. It is continued past that chart's 24° to 30° by Sims's own
tables of the same theory, and to 47.5° by the theory solved here ([ADR-042][adr-042],
[`cone_normal_force_slope`](../api/hpr_aero/shock_expansion/fn.cone_normal_force_slope.html)).
For a worked example with numbers, see
[Checking the shock-expansion method](#checking-the-shock-expansion-method).

- **A cylinder's tangent cone** is the free stream, so its lift decays to nothing along it.
- **A boattail has no tangent cone.** The report's footnote 8 takes the free stream's pressure
  and a slope of 2, "reasonable results for bodies having moderate amounts of boattail". The
  method does the same, but a measurement says it takes too little lift off. Since [M1.8e6](../decisions-and-roadmap.md#m1-8e6) a flight gives a boattail a measured share instead
  ([The body faster than sound in a flight](#the-body-faster-than-sound-in-a-flight)).
- **Where the method stops.** The relaxation holds only where the gradient behind a corner points
  toward the tangent cone's pressure ($\eta \ge 0$, [SD56] p. 13). The report states that as a
  condition and doesn't say how it went on where it fails, near a sharp tip at high Mach number.
  HPR Sim's own reading is to reduce such an element to the older *generalized* method, which the
  report says the equations become at $\eta = 0$. There the pressure stays as it is along
  the element and no gradient passes to the next corner. On the report's fineness-3 ogive at Mach 5.05 that
  departs from its values ([issue #81: the method's limit near a sharp
  tip](https://github.com/nrdptel/fusionspace-eridanus/issues/81)). HPR Sim reads an element that
  way wherever it has a tangent cone of its own, behind the nose or on it
  ([A near-flat flare](#a-near-flat-flare)). A cylinder's tangent cone is the free stream and a
  boattail's is footnote 8's. So neither is a solution of that element's own flow. The march stops at
  one of those that would need reducing. That part and those behind it then hold the shares they had
  at the nearest speed the march reached them ([issue #123: a cylinder's or a boattail's reduced
  element](https://github.com/nrdptel/fusionspace-eridanus/issues/123)).
- **Mach number over nose fineness.** The report states the method for 0.4 to 2, and HPR Sim
  doesn't enforce it. A nose of [fineness](../glossary.md#fineness-ratio) $f_n$ is below the
  range up to Mach $0.4 f_n$: a 5:1 nose up to Mach 2.0, a 6:1 nose up to Mach 2.4. A flight
  starts using the method between Mach 1.2 and 1.5, so such a nose spends most of the way to
  Mach 2.5 below the range. One measured row sits there, the short Arcas Robin at Mach 1.5, at
  0.36. Its body alone reads 6% above the tunnel at $\alpha \to 0$, inside the measurement's
  ±0.32 per radian. On the slope fitted at the plotted angles it reads 39.6% above
  ([The body alone, against the 15% target](#the-body-alone-against-the-15-target)). On that row
  the whole rocket's center of pressure, fins on, reads 0.24 calibers aft of the tunnel's, the
  side that makes the margin look larger
  ([Normal force through Mach 1](#normal-force-through-mach-1)). The report's own Mach 6.28 rows
  sit above the range, at 2.09.
- **Its range.** The report states the method for Mach number over nose fineness from 0.4 to 2,
  within ±0.2 per radian and ±0.2 calibers of its measurements. Fig. 2 covers Mach 3 to 10; below
  Mach 3 HPR Sim holds the Mach 3 curve, an assumption. The tip's shock must be attached, and the
  profile continuous; HPR Sim reads [a steep tip](#a-steep-pointed-tip) and
  [a step](#a-step-in-radius) by rules of its own. Tangent cones run to 24° from Fig. 2, and from
  there to 30° from NASA SP-3007's tables of the same theory. The two agree to 0.003 per radian
  where both cover the same angle ([ADR-042][adr-042]). From 30° to 47.5° the same theory is solved
  for HPR Sim's own table, for a pointed tip only.
- **What it leaves out:** the crossflow lift that grows with $\sin^2\alpha$
  ([Body lift](#body-lift), above), and anything viscous. It is the slope at small angles only.

### The body faster than sound in a flight



> **How far to trust it.** As far as the method's own checks above, for a pointed nose and cylinder. A boattail behind them takes Washington and Pettis's measured increment ([WP68]), within about 15% for conical boattails of 4° to 9.5°. A steeper, shorter, longer or narrower boattail, like the Arcas Robin's 15°, is an extrapolation, and so is a transition that isn't conical. Past 16° nothing measures what a boattail carries: holding the 16° reading is worth 0.67 to 1.35 calibers of center of pressure at 30°, most at the lowest speeds. The join between the method and slender-body theory is a judgment, not a measurement, and no flight checks it yet.

A flight past Mach 1.2, where the method starts to take over, warns if it has a boattail.
That is [#681](https://github.com/nrdptel/fusionspace-eridanus/issues/681), that the
margin may read high or low ([the stability warnings](../VALIDATION.md#the-stability-warnings)).

The fastest public flight compared is OpenRocket's *Dual parachute deployment* example, at Mach 1.147 in OpenRocket ([its report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md)). The fastest compared with RocketPy is Prometheus: see its `max_mach` rows in the [validation report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/latest.md). The private flights that go faster are compared by whole-flight figures such as apogee, so none checks the join between the method and slender-body theory.

**What is extrapolated.** A transition that isn't conical takes the same correlation from its length and radii. Past 16° the flow separates, and HPR Sim holds the correlation at its 16° reading ([the 16° rule](#the-body-faster-than-sound-in-a-flight), [issue #90: how steep a boattail the correlation should cover](https://github.com/nrdptel/fusionspace-eridanus/issues/90)). A tube behind the boattail takes the method's decay of its expansion, no slower than along the tube ahead ([a tube behind a boattail](#a-tube-behind-a-boattail)). No measurement here checks it. A blunt or vertical nose tip takes a Newtonian cap ahead of the method ([Blunt tips](#blunt-tips)), an extrapolation from spherical caps. A conical flare flush with the part ahead of it flies the method while its corner's shock is attached. **One** measured flare has been put beside it ([What a marched flare is worth](#what-a-marched-flare-is-worth)). Where the shock is not attached, the flare is read drawn out, and that half still has none. Any other widening shape carries slender-body theory's share, and so does a step up. A step down carries a 16° boattail's. Nothing measured checks those three ([issue #87](https://github.com/nrdptel/fusionspace-eridanus/issues/87), [issue #2127](https://github.com/nrdptel/fusionspace-eridanus/issues/2127)).

**Which model your rocket gets.** Every body takes [body lift](#body-lift) at every speed. Past Mach 1.2, a rocket whose first part is a nose flies the method below for its whole body, with the few exceptions under the table. Where the method has no rule for a part, only that part reads something else:

| the part | what HPR Sim reads for it past Mach 1.2 | is that measured? |
|---|---|---|
| a [step](#a-step-in-radius) down in radius | the increment of a 16° boattail between the same radii | no |
| a step up in radius | slender-body theory's share of the added area | no |
| a [lip behind a boattail](#a-lip-in-a-boattails-wake) | slender-body theory's share, for as much of the lip as is out of the boattail's wake | in the wake, bounded by one body; out of it, no |
| a flare that isn't conical, or that has a part behind it that lifts | slender-body theory's share | no |
| a [pointed tip](#a-steep-pointed-tip) steeper than the march can start from | the steepest cone it can start from | on four bodies |
| a blunt tip steeper than 24° all the way to its base | its [Newtonian cap](#blunt-tips), out to the base | no |
| a part the march doesn't reach at some speed | its share at the nearest speed the march does reach it | [one flare](#what-a-marched-flare-is-worth), at one speed |
| a [tube behind a boattail](#a-tube-behind-a-boattail) that the march reaches at no speed, as on some rockets with a boattail well forward | nothing, which is slender-body theory's share of a tube | no |

A flight past Mach 1.2 with one of the first six raises [a warning](../VALIDATION.md#the-stability-warnings), with a size where one is known. A step, a lip or a flare raises it once its slender-body share reaches 0.02 per radian. That is 0.14 mm (0.005 in) of radius for a step on a 54 mm (2.1 in) rocket. Where a rocket has two of these parts, add their sizes: nothing says the errors cancel. The last two raise no warning of their own. Every body found with one already warns of its boattail, its flare or its steep tip. Two kinds of body still take slender-body theory whole, at every speed. Their first part is a transition or a tube, or a part that lifts sits behind a gap ([issue #2169](https://github.com/nrdptel/fusionspace-eridanus/issues/2169)).

<a id="a-tube-behind-a-boattail"></a>**A tube behind a boattail.** With only a caliber or two of tube ahead of the boattail, the march often can't read the tube behind it. Where it can, the two corners may leave the pressure almost no slope. The method then carries the lift just behind the corner along the whole tube. So HPR Sim lets the lift fade no slower than it would along a tube in the boattail's place. The tube's share then stays between −0.09 and 0.87 per radian on eight test rockets, and 1 m (3.3 ft) of tail carries at most 0.07 more than 0.3 m (1 ft) (test `a_tail_tube_behind_a_boattail_carries_no_more_the_longer_it_is`).

No tunnel run found says what such a tube carries. The check is first-order supersonic theory, a simpler model than the march, solved in the test `a_tail_tube_against_first_order_theory`. The test finds the flow at a small angle from doublets along the body's axis, by the procedure [NACA TN 2744](https://ntrs.nasa.gov/citations/19930083480) (pp. 11–12) gives for a body at no angle. This theory gives the tube a small share, mostly downward: −0.85 to 0.64 per radian on five test rockets at Mach 1.5, 2, 2.5, 3 and 3.5. There too the share barely grows with length: 1 m (3.3 ft) of tail is within 0.2 of 0.3 m (1 ft).

Put the theory's share in place of HPR Sim's, and the center of pressure moves. The table says where HPR Sim's sits beside the theory's. Aft is the side that flatters. The largest numbers are for fins of half size:

| tail | Mach 1.5 to 2.5 | Mach 1.5 to 3.5 |
|--:|---|---|
| 0.3 m (1 ft) | 0.20 calibers forward to 0.12 aft | 0.20 forward to 0.25 aft |
| 1 m (3.3 ft) | 1.33 forward to 0.02 forward | 1.33 forward to 0.77 aft |

So the flattering side grows with speed. The theory itself is weakest at the fast end, where these boattails turn the air nearly as steeply as its waves travel. Slender-body theory for the whole body, the old rule, put the center of pressure 0.05 to 2.57 calibers aft on the two of those rockets it applied to.

**Why only that part.** Faster than sound, nothing behind a point changes the air ahead of it. A nose and tube ahead of a step carry what they would carry without the step. So a part with no rule says nothing about the parts ahead of it. The decision record is [ADR-489][adr-489].

**What the old rule cost.** Until [M1.14d](../decisions-and-roadmap.md#m1-14d), any one of these parts took the **whole body** back to slender-body theory. That was a jump between two models at a threshold no builder could see. These were its sizes at Mach 3 and 4°, on the tests' rockets:

| drawing this | moved the normal force | moved the center of pressure |
|---|--:|---|
| a step in radius of a billionth of the radius | −8.65% | 1.03 calibers aft |
| a pointed tip past 30° | −7.70% | 0.81 calibers aft |
| a vertical tip past 24° at its base | −6.99% | 0.64 calibers aft |
| a flare a hair off a cone (2° and 18.5° flares) | −3.45% and +12.34% | 0.74 and 0.05 calibers aft |
| a lip longer than its boattail's drop in diameter, no fins on the body | −32.95% | 1.77 calibers forward |

With the tests' full-size fins, each moved the center of pressure **aft**. So the rocket read more stable than one drawn a hair differently, the side that flatters. With small fins or none, a lip could move it forward, and so could a step or a steep tip at 0°. The sizes are kept as a record of how far apart the two theories sit. The tests that pinned them went with the rule.

**What a small change of shape does now.** Two tests draw each of those shapes but the flare across its old edge. `no_shape_switches_the_method_off` takes every edge from both sides and finds the same reading. `the_shapes_move_the_reading_smoothly` draws each shape on in small steps, from Mach 1.3 to 3.5 at 0°, 4° and 15°. The largest move in one step:

| the shape, drawn on in steps | normal force, the most in a step | center of pressure |
|---|--:|--:|
| the last tube, from 3 mm (0.12 in) proud to 3 mm (0.12 in) shy, by 0.5 mm (0.020 in) | 0.96% | 0.04 calibers |
| a lip rising 1 mm (0.039 in), from 5 mm (0.20 in) to 105 mm (4.1 in) long, by 5 mm (0.20 in) | 0.37% | 0.03 calibers |
| a lip 10 mm (0.39 in) long, rising up to 5 mm (0.20 in), by 0.25 mm (0.010 in) | 0.91% | 0.06 calibers |
| a pointed tip from 20° to 60°, by 2° | 2.1% | 0.26 calibers |
| a blunt nose, its base from 14° to 44°, by 2° | 0.86% | 0.11 calibers |
| a boattail from 10° to 90°, by 4° | 0.60% | 0.01 calibers |

**The jumps that are left** are on flares and on tail tubes. A conical flare flies the method only when nothing behind it lifts. Drawing it a hair off a cone, or a small boattail or step behind it, hands it to slender-body theory's share. On the flared test rocket from Mach 1.5 to 4, that puts the center of pressure 0.06 calibers forward to 0.05 aft of where it was (test `a_flare_not_quite_conical_costs_its_own_share`). A nearly flat flare has [a smaller step of its own](#a-near-flat-flare). On a rocket with its boattail well forward, a small change can take the tail tube from read at one speed to read at none. Then the share it held goes to nothing. On the test rockets that share was worth from 0.12 calibers forward to 0.21 aft with 0.3 m (1 ft) of tail, and from 1.06 forward to 0.15 aft with 1 m (3.3 ft).

**What a flight takes.** The method covers the nose, when it is the first body (a blunt or vertical tip behind its [Newtonian cap](#blunt-tips)). Body tubes straight behind it at the same radius are covered. So are [boattails](../glossary.md#boattail) (transitions that narrow toward the tail) and tubes behind those ([M1.8e4](../decisions-and-roadmap.md#m1-8e4)). A conical flare is covered too, and ends the run ([M1.8e17](../decisions-and-roadmap.md#m1-8e17)). A part with no rule is marched as a tube of its fore radius, so the parts behind it still fly the method. Mixing the method's nose and cylinder with slender-body theory's
boattail would put the center of pressure further off than slender-body theory alone. So the boattail takes a supersonic share too, measured (below). Each covered part gets its own share,
so the flight's pitch damping still comes from each part's own local flow. That flow is taken at
one [station](../glossary.md#station) per part; the part's force and its moment about the nose tip
are the method's either way. A nose or cylinder takes that station at its share's own center of
pressure. A boattail's share is usually negative, and so is a tube's behind it. The method carries the boattail's expansion down the tube, where it fades out over several calibers. So a long tube can lose as much as the short boattail. On the tests' finned rocket (hand-measured, not pinned), a 5.7° boattail 0.05 m (0.16 ft) long takes 0.284 per radian off at Mach 2. Footnote 8 took 0.117 there. The 0.3 m (0.98 ft) tube behind the boattail takes 0.210 per radian off at Mach 2. Such a share could cross zero as the Mach number changes, sending its center of pressure off to infinity. So these parts take their local flow where slender-body
theory does, on the part. A boattail takes it at its slender-body center of pressure, a tube at its body-lift station. Only the damping feels this. On the test rocket at Mach 2 the tube's share acts at 1.040 m (3.41 ft). Its flow is taken at about 1.15 m (3.8 ft). With the center of mass near 0.7 m (2.3 ft), that part's (negative) damping reads about 30% large. Body lift, the $\sin^2\alpha$ term, is unchanged.

**The boattail, measured.** Washington and Pettis ([WP68]) mounted the aft section of a
wind-tunnel model on its own balance. They measured it with a conical boattail and as a plain cylinder of the same length, Mach 1.75 to 4.5. They also measured a whole model with and without a boattail from Mach 0.8 to 1.5. The boattail's increment in slope, per degree on the cylinder's area, collapses onto
one curve:

$$
\frac{\Delta C_{N\alpha}}{1 - (D_B/D)^2} = F\left(\frac{\sqrt{M^2 - 1}}{L_B/D}\right),
$$

with $D$ the diameter ahead of the boattail, $D_B$ its base diameter and $L_B$ its length. The slope is read by hand from [WP68] Fig. 5, p. 8, into
[`WP_SLOPE_PER_DEG`](../api/hpr_aero/supersonic_boattail/constant.WP_SLOPE_PER_DEG.html) to about ±0.02 per radian. The increment acts about halfway along the boattail, from 43% of its length at
Mach 2 to 64% at 4.5 ([WP68] Fig. 6, p. 9). A flight gives a boattail the share the method gives
a cylinder of the boattail's length and fore diameter in its place. The increment is added at its own center of pressure (test `the_boattail_takes_washington_and_pettis_increment`). Slender-body theory
gives the same boattail $2[(D_B/D)^2 - 1]$ at every speed, which is Fig. 5's own subsonic line. Faster than sound the measured increment is less than half of that line at the Arcas Robin's speeds (0.24 to 0.47), footnote 8's less again. The curve is not always below that line. Across Fig. 5 it runs from 0.23 to 1.58 times the line, passing it at an argument of 0.635, near Mach 1.

**A steep boattail reads the correlation no steeper than 16°.** Washington and Pettis measured
boattails of 4° to 9.5°, where the flow follows the surface. Past about 16° it doesn't: the drag
buildup already treats a boattail as separating from there
([Boattails faster than sound](#boattails-faster-than-sound), Cubbage's steepest attached
boattail). Nothing measures what a separated boattail's normal force then does. So HPR Sim reads the correlation at the steepest angle where the flow is still attached. A boattail past 16° takes the increment of one of the **same radii** drawn out to 16°. Its center of pressure stays on the real boattail ([ADR-040][adr-040],
[issue #90: how steep a boattail the correlation should cover](https://github.com/nrdptel/fusionspace-eridanus/issues/90)).
The Arcas Robin's 15° boattail is untouched; Calisto's 18.4° reads its correlation as a 16° one.
The increment is continuous in the angle, so a rocket doesn't jump as its boattail is drawn
steeper (test `a_separating_boattail_reads_the_correlation_at_its_steepest_measured_angle`). Drawn
all the way to 90° it becomes [a step](#a-step-in-radius), which reads the same increment. The
march agrees: past 16° its flow leaves the wall, turning 16° and no more. It closes in at that angle until it meets the wall again, or a corner turns it back (`a_steep_boattail_turns_the_flow_sixteen_degrees`).

**Why hold it rather than let it fade.** The two honest limits for a separated boattail are the correlation held at 16° and nothing at all. Nothing at all means the body behaves as though the boattail were a cylinder, since a separated surface no longer turns the flow. HPR Sim takes the first. The increment
is negative, so it takes lift off the tail. Holding it keeps the center of pressure forward. Letting it fade to zero would move the center of pressure **aft** and make a steep boattail look
more stable than anything measured. The tests' rocket has an ogive nose, a tube and a 30° boattail. Its body's center of pressure sits this much further aft if the increment fades away than if it is held:

| Mach | between the two rules, calibers |
|--:|--:|
| 1.5 | 1.35 |
| 2 | 0.91 |
| 3 | 0.75 |
| 4.63 | 0.67 |

That is the size of the doubt, and it is largest where a hobby rocket spends its supersonic flight. A boattail steeper than the 16° limit is worth two thirds of a caliber at Mach 4.63. At Mach 1.5 it is worth a third of a caliber more than one. HPR Sim takes the forward end of that range (test
`a_separating_boattail_reads_the_correlation_at_its_steepest_measured_angle` pins both ends).

One more bound is on the holding, not the measurement. Reading a longer boattail
walks the correlation's argument $\sqrt{M^2 - 1}/(L_B/D)$ toward zero. There Fig. 5's curve comes from the report's lowest supersonic runs and rises past Munk's slender-body line. The report plots that line there for comparison *at subsonic speeds* (p. 3). HPR Sim does not invent a length and then
read that branch, so the extra the holding takes off stops at potential flow's
$2(A_{\mathrm{aft}} - A_{\mathrm{fore}})/A_{\mathrm{fore}}$ (`holding_the_correlation_stops_at_potential_flow`).

A boattail's read **at its own length** is never
clipped, wherever it sits. That is the correlation as published. A genuinely long boattail reads the same near-Mach-1 branch with no bound at all. A 4° boattail to 0.6 of the radius reads
1.29 times Munk's line at Mach 1.5, and HPR Sim flies it. Only the extra length that the hold at the 16° limit invents is
capped. The bound bites when the aft radius is under about $1 - \sqrt{M^2 - 1}/1.11$ of the fore radius. That is two fifths at Mach 1.2, a quarter at 1.3, a twentieth at 1.45, and nothing much above Mach 1.49. It bites only where the method's table has started, which on such shapes it barely has.

How much that is worth is measured. A sweep takes boattails over a range of 16° to 89.9°, narrowing to between a thousandth and three tenths of the fore radius. It reads their shares back out of the table (`what_the_potential_flow_bound_reaches`).

- **At the table's rows a boattail never takes off more lift than potential flow**, except in the sliver described below. In that sliver a boattail's own read already passes potential flow, and the bound never clips that.
- **The bound moves a printed coefficient by about 0.15 per radian at most**, at Mach 1.35, on a 30° boattail that narrows to a thousandth of its fore radius. That is the printed number, after the join's weight. The holdback on the boattail's own cross-section is up to about six times larger near the join, where the join is barely open.

No committed design comes near. The steepest is Calisto's 18.4°. Its aft radius is 0.685 of its
fore radius, where the bound would need under 0.40 even at Mach 1.2.

Two caveats, both small but real. The bound applies where the shares are computed, at the table's rows. Between rows the table interpolates, so a printed value beside a row of the next kind can sit past potential flow. It can do so by up to about 0.003 per radian on the shapes swept. And there is a sliver just above the hold's own angle (the sweep finds it at 16° to 18°). In it, a boattail is deep enough that **its own** read already passes potential flow. The bound never clips a boattail's own length, so the hold does nothing there, and the rocket flies an extrapolation nothing measured checks. That window runs a few hundredths of a Mach from where the table starts, so the join is barely open across it. The window closes as the angle or speed rises, not at a fixed angle.

> **How far to trust it.** The 16° is Cubbage's, measured at Mach 0.6 to 1.28 and on *drag*. It is used here on the normal force from Mach 1.2 up. A shoulder turns the flow through a Prandtl-Meyer expansion faster than sound, where separation is less likely than transonically, so 16° is if anything early. No measurement of a steep boattail's supersonic normal force exists to check it.

The two models draw opposite consequences from the same angle. Separation *lowers* a boattail's pressure drag toward the base value. Here it *holds* the lift the boattail takes off instead of letting it shrink. The argument for that is the stability one above, not a flow one. The angle is also read on each narrowing part's own chord angle. The drag merges adjacent narrowing parts into one cone before grading. So a boattail drawn in several parts can be graded differently by the two.

*A worked example.* The Arcas Robin's boattail narrows from 2.25&nbsp;in to 1.308&nbsp;in over 1.757 in, so
$L_B/D = 0.781$ and $1 - (D_B/D)^2 = 0.662$. At Mach 2.3, $\sqrt{M^2 - 1} = 2.071$ and Fig. 5's
argument is 2.071/0.781 = 2.652. There the curve reads −0.01263 per degree, −0.7237 per radian. Times 0.662, that is −0.479 per radian on the body's cross-section. Slender-body theory gives
−1.324, footnote 8 −0.103. Across the tunnel's Mach numbers:

| Mach | Washington and Pettis, per rad | footnote 8, per rad | slender-body theory, per rad |
|--:|--:|--:|--:|
| 1.5 | −0.622 | −0.177 | −1.324 |
| 1.8 | −0.554 | −0.144 | −1.324 |
| 2.3 | −0.479 | −0.103 | −1.324 |
| 2.96 | −0.409 | −0.068 | −1.324 |
| 3.96 | −0.340 | −0.038 | −1.324 |
| 4.63 | −0.314 | −0.026 | −1.324 |

Their models were conical boattails of 4° to 9.5°, 0.82 to 1.18 diameters long, narrowing to 0.72
to 0.86 of the diameter. The Arcas Robin's is steeper (15°), shorter (0.78) and narrower (0.58),
so its row is an extrapolation. Their points scatter about the curve by up to about 15%. Past the
curve's end (an argument of 6.1: a short boattail at a high Mach number) HPR Sim holds its last
value. [`BodyModel`](../api/hpr_aero/model/struct.BodyModel.html) keeps footnote 8 for comparison.

**A table.** One run of the method takes a few milliseconds, too slow for every step of a
flight. So the first time a flow faster than Mach 1.2 needs it, HPR Sim runs the method every 0.05 in Mach from Mach 1.2 to 5 and keeps the results. Between
those Mach numbers it interpolates in a straight line. That took about 0.3 s once per rocket in a
debug build on the development Mac. The time was measured by hand, for a body the method reaches everywhere. Each part it doesn't adds about 50 runs for the bisection below. A rocket that never
passes Mach 1.2 never pays it.

**Where the march stops.** At some speeds a corner turns the flow further than it can go and stay faster than sound. The march stops there. The parts ahead of that corner keep their shares. Each part behind it holds the share it had at the last Mach number the march reached it. HPR Sim narrows that Mach number down between two rows of the table by halving the gap, until no smaller step exists in the computer's numbers. So the share held moves smoothly with the shape (test `a_part_the_march_does_not_reach_holds_its_share_and_costs_no_other_its_own`).

**Behind a corner.** Two of the method's terms ([SD56] eqs. 5 and 9) grow without bound just where a part is lost. HPR Sim limits the first and stops the march at the second. No measurement checks either rule.

- The lift per unit length grows as the flow behind a corner slows to Mach 1, because its factor λ (eq. 5) does. HPR Sim takes eq. 5's Mach number no closer to 1 than 2° of turn short of it, and keeps the corner's own pressure. [A steep pointed tip](#a-steep-pointed-tip) keeps a 2° margin too, in its cone's angle.
- The fade toward the tangent cone's pressure (eq. 9) has no rate where a tube's or a boattail's pressure already equals its tangent cone's but is still changing. The march stops there.

Without them a flare close behind a step could hold a slope of tens of thousands per radian. The test `a_held_share_is_never_a_poles` bounds such shares.

**The join.** Write SB for slender-body theory and SE for the shock-expansion method. From Mach 1.2 to Mach 1.5, each part's slope, moment and station move linearly from SB's to SE's, with the weight $w$ held to 0 to 1:

$$
\begin{aligned}
C_{N\alpha} &= C_{N\alpha,\mathrm{SB}} \\
&\quad + w\,(C_{N\alpha,\mathrm{SE}} - C_{N\alpha,\mathrm{SB}}), \\
w &= \frac{M - 1.2}{0.3}
\end{aligned}
$$

Every piece is a straight line in Mach, so nothing jumps. The test
`the_supersonic_join_has_no_jump` looks at ±1e-9 in Mach on each side of the join's ends, of table rows, between rows and at Mach 4.999. `a_boattailed_body_flies_the_method_without_a_jump` does the same
probe for the finned rocket with its boattail and tail tube. Every body joins at the same speeds, whatever its nose (`every_nose_joins_at_mach_1_2`). Until [M1.14d](../decisions-and-roadmap.md#m1-14d) the join started where the method first held on the *whole* body, so one part could move every part's join.

Mach 1.2 to 1.5 is a judgment. Below Mach 1.2 the flow over the nose is transonic, which the method doesn't cover. Mach 1.5 is the lowest Mach of NASA's supersonic tests of the Arcas Robin, in TN D-4014
([ADR-034](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0034-the-bodys-supersonic-normal-force-in-flight.md),
the decision behind it).

**A worked example: the Arcas Robin's body.** NASA measured the Arcas Robin's body
without fins in a wind tunnel ([TN D-4014](#code-and-sources)). The secant-ogive nose (a [tangent ogive](../glossary.md#tangent-ogive)'s cousin, its arc larger) is fitted to the report's coordinates, and the boattail is left off. Flown through a flight's own code, the nose and cylinder give the method's own values. They are equal on the table's rows (Mach 1.5, 1.8, 2.3), and within 1e-4 between them.

With the boattail on and the lip behind it off, the boattail takes its measured share. That is 0.31 to 0.62 per radian off, most at Mach 1.5 (footnote 8 took 0.03 to 0.18).
At $\alpha \to 0$ the short model reads 12.0% to 26.2% below the measured line and the long model
29.7% to 33.3% below it. That line is fitted over the plotted angles, so it carries crossflow lift. These columns leave body lift out; fitted the same way with the body lift a flight adds, the
same body reads 3.4% to 41.0% *high*
([Checking the shock-expansion method](#checking-the-shock-expansion-method)).

HPR Sim's committed Arcas Robin design flies the method to its base since
[Blunt tips](#blunt-tips) and [A lip in a boattail's wake](#a-lip-in-a-boattails-wake). The last two columns are the method's own values for its power-series nose, cylinder and boattail, with the
lip carrying a straight tube's share. Slopes are on the body's cross-section, at $\alpha \to 0$. The measured slope is fitted over the plotted angles with the boattail and lip on. So it also carries some
crossflow lift and their share, which is why every column reads below it here.

| model | Mach | measured, per rad | method, per rad | flight, nose and cylinder, per rad | flight vs measured | flight, with boattail, per rad | with boattail vs measured | design as committed, per rad | committed vs measured |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| short | 1.5 | 2.192 | 2.552 | 2.552 | +16.4% | 1.930 | −12.0% | 1.894 | −13.6% |
| short | 1.8 | 2.613 | 2.724 | 2.724 | +4.3% | 2.171 | −16.9% | 2.131 | −18.4% |
| short | 2.3 | 3.078 | 2.931 | 2.931 | −4.8% | 2.452 | −20.3% | 2.384 | −22.5% |
| short | 2.96 | 3.284 | 3.124 | 3.124 | −4.9% | 2.716 | −17.3% | 2.604 | −20.7% |
| short | 3.96 | 3.884 | 3.300 | 3.300 | −15.0% | 2.963 | −23.7% | 2.728 | −29.8% |
| short | 4.63 | 4.149 | 3.371 | 3.371 | −18.7% | 3.063 | −26.2% | 2.712 | −34.6% |
| long | 1.8 | 3.159 | 2.724 | 2.724 | −13.7% | 2.171 | −31.3% | 2.131 | −32.5% |
| long | 2.3 | 3.525 | 2.932 | 2.932 | −16.8% | 2.453 | −30.4% | 2.384 | −32.4% |
| long | 2.96 | 3.868 | 3.127 | 3.127 | −19.2% | 2.718 | −29.7% | 2.605 | −32.6% |
| long | 3.96 | 4.455 | 3.313 | 3.313 | −25.6% | 2.974 | −33.3% | 2.733 | −38.7% |
| long | 4.63 | 4.615 | 3.395 | 3.395 | −26.4% | 3.082 | −33.2% | 2.718 | −41.1% |

The rows are in
[`validation/fixtures/aero/shock-expansion.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/shock-expansion.json)
(`arcas_robin`: `nose_and_cylinder`, `in_flight`, `in_flight_with_boattail` and `as_designed`), written by `cargo xtask aero`. No test re-reads the flight columns, so they are regenerated by hand.

**What it leaves out.** A measured rule for steps and for widening shapes that are not cones, as above. A conical flare has its own section ([A flare through the method](#a-flare-through-the-method)). A blunt or vertical tip takes the cap of [Blunt tips](#blunt-tips), below. The method itself has no crossflow lift; a flight adds
[body lift](#body-lift) on top.

#### A lip in a boattail's wake

What this covers: a short flare at the very base, behind a boattail, like the reflex lip of NASA's
Arcas Robin models.

> **How far to trust it.** HPR Sim gives a lip in the wake no lift of its own faster than sound, which is what the measured pitching moment supports. The moment, though, bounds the lip rather than measuring it. Nothing measures a lip out of the wake.

**The rule.** The method marches a lip as a tube of its fore radius. Slender-body theory's
$2\,\Delta A/A_{\mathrm{ref}}$ is then added for as much of the lip as is **out of** the boattail's wake. So a lip wholly in the wake carries what a plain tube there would: on the Arcas Robin −0.015 per radian at Mach 1.5, shrinking to −0.006 at Mach 4.63. Below the join it keeps slender-body theory's share, and the join blends the two, so nothing jumps. HPR Sim takes the shelter's share from
its drag model ([ADR-030][adr-030], which takes the same lip's drag away). The lip is wholly in the wake up to a rise of a quarter of the boattail's drop in diameter. From a rise of half that drop it is not in the wake at all. The wake fades over any tube between them. On top of that fraction the normal force asks one thing the drag model doesn't. The lip must be no longer than the boattail's drop in diameter, the wake's own scale. Otherwise it grows out of the wake however little it rises. [ADR-039][adr-039], the lip's decision record, sets out the readings behind the share itself.

**A lip part way out of the wake.** The drag model grades how much of a lip the wake covers, and since [M1.8e10](../decisions-and-roadmap.md#m1-8e10) the normal force reads the same number ([ADR-041][adr-041]). It is the whole wake fraction, not the rise alone. The shelter fades with
the lip's rise, with any tube between it and the boattail, and with anything else in the way.

Until [M1.14d](../decisions-and-roadmap.md#m1-14d) that number weighed the **whole body** between the two models. So a lip out of the wake cost the body −32.95% of its normal force. Now it weighs the lip's own share alone, and no other part's reading moves ([ADR-489][adr-489]). On the tests' rocket at Mach 3 and no angle of attack, with a lip 10 mm (0.39 in) long:

| drawn from | to | normal force | center of pressure |
|---|---|--:|--:|
| a lip rising a quarter of the boattail's drop | rising a half (2.5 mm (0.098 in) of radius) | +3.0% | 0.17 calibers aft |
| the same quarter-rise lip, flush behind the boattail | set back by the boattail's drop in diameter (10 mm (0.39 in)) | +1.2% | 0.07 calibers aft |

Nothing measured says what a part-sheltered lip carries. A lip sits at the tail, so any lift it is
given moves the center of pressure aft. If its real share is smaller, the margin reads high, the side
that flatters. If the real share were nothing, the tests' rocket at Mach 3 would read up to 0.11 calibers
high for each millimeter (0.039 in) the lip rises, and up to 0.32 with fins half the
size (`a_lip_out_of_its_wake_reads_too_far_aft_if_it_carries_nothing`: lips 20 mm (0.79 in) to 300 mm
(12 in) long, rising 1 mm (0.039 in) to 5 mm (0.20 in); a longer lip is worse). A flight with such a lip warns of it past Mach 1.2
([issue #120](https://github.com/nrdptel/fusionspace-eridanus/issues/120)).

**Why it adds nothing.** Three readings point the same way.

- The tunnel itself. TN D-4014 ([D4014] p. 6) traces an odd chamber axial force at Mach 1.50 and 1.80, fins off, to the reflex lip. The report says the effect is "masked" once separation runs over the boattail at higher Mach numbers or the fins thicken the boundary layer. It says the longer model shows none of it, "probably because of the thicker boundary layer at the model base". So the lip does something at those two speeds, and those are the very rows whose moment implies a *negative* share below. What it does there isn't a normal force this model can carry.
- Seiff's own limits. His embedded Newtonian flare method holds for "thin shock layers when the flow is not extensively separated" ([S62] p. 13). He notes that "a 90° ramp will invariably separate the flow" (p. 4). The Arcas lip's face stands about 57° to the axis, behind a 15° expansion.
- The size, at most. Taken anyway as an upper bound (eq. 9, p. 12), Seiff's method gives 0.044 per radian at Mach 1.5, falling to 0.014 at 4.63. Slender-body theory gives 0.178 at every speed. For a conical flare at one dynamic pressure, eq. 9 is $2(q_1/q_\infty)\cos^2\theta\,\Delta A/A_{\mathrm{ref}}$. Here $q_1$ is the flow that has expanded through the boattail's turn. Seiff measures $\theta$ from the local stream. Here it is taken to the axis, 56.8°, the looser of the two.

**What the moment says, and what it can't.** For each fins-off row, a test solves for the lip's whole share, in place of the tube's share HPR Sim flies there, that would put HPR Sim's center of pressure on the measured one. It runs from −0.291 ± 0.068 per radian (short model, Mach 1.5) to +0.229 ± 0.084 (long, Mach 3.96). It changes sign with Mach number and with the model's length. Fitting one share:

| rows | share, per radian | $\chi^2$ per degree of freedom | from zero | from slender-body theory's 0.178 |
|---|--:|--:|--:|--:|
| all eleven | +0.019 ± 0.019 | 4.9 | 1.0 σ | 8.5 σ |
| the short model's six | −0.019 ± 0.022 | 7.1 | 0.9 σ | 8.8 σ |
| the long model's five | +0.108 ± 0.034 | 0.9 | 3.2 σ | 2.1 σ |

A $\chi^2$ per degree of freedom of 1 means rows agreeing within their own error bars. The short model's
7.1 means its rows disagree among themselves. The long model's 0.9 means its five agree, on a share of +0.108. That is at least twice Seiff's bound at any of these speeds and three standard errors above zero, yet
still two below slender-body theory's.

So the moment does not settle the lip, and the model doesn't rest on it. Each row's share blames the lip for *every* miss in the center of pressure. HPR Sim's body alone reads 15% to 19% high against the tunnel on the long model at Mach 1.8 and 2.3. That shifts its center of
pressure by far more than any lip. The short model's own fit comes out negative, which no flare can
produce. What the moment does say is that slender-body theory's 0.178 at the base is too much. It is nearly nine standard errors out on the short model, two on the long.

**How it was checked.** The committed designs, fins off, through a flight's path, fitted at the
tunnel's plotted angles as [Checking the shock-expansion method](#checking-the-shock-expansion-method)
fits them. Slopes are on the body's cross-section; centers of pressure are aft
of the nose tip. The last column is where HPR Sim's whole-body center of pressure would sit if the
lip's whole share were slender-body theory's. HPR Sim's slopes here are fitted over
the tunnel's angles, so they carry body lift. The same bodies' slopes at $\alpha \to 0$, in
[Checking the shock-expansion method](#checking-the-shock-expansion-method)'s table, are lower.

| model | Mach | measured, per rad | HPR Sim, as committed, per rad | vs measured | measured CP, calibers | HPR Sim's CP, calibers | HPR Sim's CP with the lip at slender-body theory's share, calibers |
|---|--:|--:|--:|--:|--:|--:|--:|
| short | 1.5 | 2.192 | 3.059 | +39.6% | 1.00 | 2.55 | 3.48 |
| short | 1.8 | 2.613 | 3.278 | +25.5% | 2.36 | 3.01 | 3.84 |
| short | 2.3 | 3.078 | 3.588 | +16.6% | 3.56 | 3.65 | 4.37 |
| short | 2.96 | 3.284 | 3.830 | +16.6% | 3.21 | 3.71 | 4.43 |
| short | 3.96 | 3.884 | 3.939 | +1.4% | 4.88 | 4.54 | 5.16 |
| short | 4.63 | 4.149 | 3.943 | −5.0% | 5.05 | 4.70 | 5.30 |
| long | 1.8 | 3.159 | 3.758 | +19.0% | 4.61 | 4.25 | 5.19 |
| long | 2.3 | 3.525 | 4.061 | +15.2% | 5.04 | 4.85 | 5.68 |
| long | 2.96 | 3.868 | 4.391 | +13.5% | 5.33 | 4.60 | 5.47 |
| long | 3.96 | 4.455 | 4.420 | −0.8% | 6.19 | 5.17 | 5.98 |
| long | 4.63 | 4.615 | 4.419 | −4.2% | 6.40 | 5.94 | 6.65 |

The rows are in
[`validation/fixtures/aero/arcas-robin-lip.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-lip.json),
written by `cargo xtask aero`, and a test holds this table to it cell by cell. With the lip left off entirely the same bodies read 0.1 to 0.4 percentage points higher at ten of the eleven rows, and 0.6 at the other, Mach 1.5 on the short model. Their centers of pressure sit 0.02 to 0.07 calibers farther aft.

**What it means for a rocket.** Most rockets have no lip, and nothing changes for them. For one
that does, the rule sets the lip's own share and no other part's.

**What it leaves out.** The lip still has drag, and its own wake rule there ([ADR-030][adr-030]).
Nothing here measures a lip's lift directly: the tunnel gives forces for the whole body, and the
moment bounds the share rather than measuring it. A narrowing part behind the lip is marched as a boattail behind a tube, and takes its measured increment. A
widening part behind a boattail that is *too long* for the wake stays a lip as well. The flow reaching its corner is the wake's, which the march
does not compute, so [A flare through the method](#a-flare-through-the-method) does not apply to
it. It carries slender-body theory's share.


#### Where a flare's march stops

**In short:** a [flare](../glossary.md#flare) is a transition that widens toward the tail. The
method will march one, but only up to a limit, and that limit is *not* where the flare's shock
detaches. The limit is where the corner's turn would take the flow to Mach 1. That is a property of
HPR Sim's method rather than of the air, and it depends on the whole body ahead of the flare. On the
body measured below it falls short of a wedge's detachment angle at Mach 1.5 and runs past it at
Mach 2. Taking the tube away moves it past the wedge at both. From Mach 2.13 to Mach 5, the
highest checked, the limit is neither: it is the 30° where the cone tables end. The flare's own
detachment angle is not known here: the wedge's is a conservative stand-in for it. This section is
the measurement. It is why the attachment test a flight uses had to be **chosen** rather than read
off the march's refusal ([ADR-045][adr-045]). The next section, [A flare through the
method](#a-flare-through-the-method), covers what a flight does with a flare. The one after it,
[What a marched flare is worth](#what-a-marched-flare-is-worth), covers how close that comes to a
measured flare. Neither this section's edge nor the drawn-out reading past it is compared
with a measurement.

Second-order shock-expansion turns every corner
isentropically (no entropy rise, so no shock) with the
[Prandtl-Meyer](../glossary.md#prandtl-meyer-expansion) angle $\nu$ ([SD56]) eq. 3. A flare
is a compression corner, so the turn spends $\nu$. Whether a shock stands attached to that corner is a separate question. It decides
whether the march is modeling the real flow at all.

The table below sweeps the flare's angle on a fixed body (a pointed 2.75° cone, five calibers of
tube, and a conical flare). The sweep bisects the steepest flare the march accepts, until the two angles are adjacent double-precision numbers. The two angles are NASA TN D-4865 model 2's; **the layout is not**. That model is blunt-nosed and has no tube at all. The edge depends on what is
ahead of the flare, because that is what sets the flow reaching it. Angles are quoted to seven
decimals so the differences add up. The detachment column is taken at the *free-stream* Mach
number. The flow reaching the flare is a little faster, which would move the wedge's angle by about
0.02°. Both tests are in
[`shock_expansion.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-aero/src/shock_expansion.rs):
`a_flare_marches_to_the_isentropic_turn_not_to_detachment` and
`past_mach_2_13_the_flare_stops_where_the_cone_tables_do`.

| free stream | the march accepts a flare to | a wedge's shock detaches at | so the march is |
|---|---|--:|---|
| Mach 1.5 | 11.9312175° | 12.1126689° | 0.1814514° short of it |
| Mach 1.547787962528 | 13.346819° | 13.346819° | exactly on it |
| Mach 2 | 26.4714031° | 22.9735318° | 3.4978713° past it |
| Mach 2.5 | 30° (the tables) | 29.7974° | 0.20° past it |
| Mach 3 | 30° (the tables) | 34.0734° | 4.07° short of it |

**How much of that is the tube.** A great deal, and it is the point rather than a caveat. What the
march has left to spend is $\nu$ of the flow arriving at the corner, and the body ahead sets that flow.
Keeping the same cone and flare and changing only the tube's length moves the steepest flare
angle the march accepts:

| tube | the march accepts a flare to, Mach 1.5 | at Mach 2 |
|---|--:|--:|
| none (the report's own layout) | 14.194333° | 28.509856° |
| 1 caliber | 12.821811° | 27.500078° |
| 2.5 calibers | 12.144405° | 26.815015° |
| 5 calibers (the table above) | 11.9312175° | 26.4714031° |

So the first row of the first table is a property of that five-caliber body, not of the method.
The march stops there *short* of a wedge's detachment. On the report's own tube-less layout the
Mach 1.5 edge is 14.19°, two degrees *past* the wedge's limit. What does not depend on the body is
the conclusion. The march's edge is set by the corner's isentropic turn. It lands on both sides
of a wedge's detachment angle depending on nothing more than how long the tube is.

The detachment angles are a *wedge's* largest deflection ([R1135], through
[`wedge_detachment_angle_rad`](../api/hpr_aero/blunt_tip/fn.wedge_detachment_angle_rad.html), which
lives with the blunt-tip cap because that cap uses the same relation). A cone's shock holds to
steeper angles than a wedge's, and a conical flare on a cylinder sits between the two.  Only the rows where the
march stops *below* the wedge's angle prove anything about attachment. Where the march runs past
it, the flare's own limit may still be higher. Which boundary a flight uses is
[the next section](#a-flare-through-the-method)'s subject. The table shows that the march's edge
lands on both sides of any such boundary. From HPR Sim returning an answer, you cannot tell that
the flow it modeled is the flow that would be there.

The last two rows of the first table are a different limit altogether. Each element's tangent cone
is looked up in NASA SP-3007 Table 2, whose slopes stop at 30°. The milestone that took them there
from 24° is [M1.8e11](../decisions-and-roadmap.md#m1-8e11) ([ADR-042][adr-042]). So from Mach
2.129702032593 to Mach 5, the highest checked, every Mach number gives the same edge. The reference
data runs out before the flow does, and the last column then says nothing about attachment.

**An 18.5° flare, the report's angle, on the 2.75°-cone body above** (not
[the next section](#a-flare-through-the-method)'s flared rocket, whose numbers are close but not these). The march
accepts it from Mach 1.721760;
a wedge's shock reaches 18.5° only at Mach 1.767575. Between the two, HPR Sim returns a
number for a flare whose shock is, on that reckoning, detached. That is a bow shock standing ahead of the
juncture with a pocket of subsonic flow behind it. An isentropic corner turn does not
describe it. TN D-4865's lowest run, Mach 1.50, is below both, and there the march refuses outright,
as the report itself says it should. On a shorter body those two Mach numbers move, as the table
above shows.

**What it leaves out.** These digits pin what this program does, not what air does. Every one of
them comes from bisecting HPR Sim's own refusal, and the 30° rows come from where a lookup table
ends. A band of very shallow flares is not marched by the second-order law at all. The pressure
behind such a corner moves away from its tangent cone's rather than toward it. So its one element is
*reduced* to the older generalized method. Since
[M1.8e19](../decisions-and-roadmap.md#m1-8e19) that method is read rather than refused
([A near-flat flare](#a-near-flat-flare)). **Where that band sits is a property of the body ahead
of the corner.** At Mach 3 on the flared rocket of
[A near-flat flare](#a-near-flat-flare) it spans flare angles of 0.0066° to 0.0081°. The whole edge is inviscid, too. From Mach 2.96 up TN D-4865
records the boundary layer separating
ahead of the flare and reattaching on it. That moves the pressure rise downstream of where a
tangent body puts it, and nothing here models that. And below Mach 1.5 nothing here was measured,
although a flight uses the method from Mach 1.2.

#### A flare through the method

**In short:** since [M1.8e17](../decisions-and-roadmap.md#m1-8e17) a rocket with a
[flare](../glossary.md#flare) flies the [shock-expansion method](#bodies-faster-than-sound) rather
than dropping to [slender-body theory](../glossary.md#slender-body-theory) the moment one is drawn.
The method marches through the flare's corner while the shock there stays attached. A steeper flare
is read as one of the same radii **drawn out** to the steepest attached angle. That keeps
the answer from jumping as a shape or a speed crosses that boundary.

> **How far to trust it.** The
> attachment test is a standard relation, applied at a corner it was not derived for. The reading
> either side of the boundary it draws agrees to four parts in 1e11, though its *slope* kinks there.
> [The section after this one](#what-a-marched-flare-is-worth) gives the normal-force slope's error
> against the one measured flare in the sources. It is −1.9% and +7.0% at Mach 1.9 and 2.3, +13.4%
> at 2.96, and +51.5% and +50.4% at 3.95 and 4.63. Read the numbers below as
> what this program does, and that section as how close it lands.

What qualifies is narrow. The flare must be *conical*, flush with the part ahead of
it and not in a boattail's wake. There must be nothing behind it that carries lift of its own. A boattail then
a flare is a [lip in a wake](#a-lip-in-a-boattails-wake) and keeps that rule. Any other widening
shape carries slender-body theory's share while the march passes it as a tube. The decision record is [ADR-047][adr-047].

**Why a test had to be picked.** The march will return a number for a flare whose shock has long
since detached ([the section above](#where-a-flares-march-stops) measures exactly that). So "the
method answered" is not evidence the flow it modeled is the flow that would be there. Something
independent has to say where the corner's shock detaches.

**The test.** A flare's shock springs from a **circular corner**, not from a point apex. Where the
shock forms, the flow is two-dimensional. The body's radius is the scale over which the
axisymmetric relief acts, and at the corner itself none of it has happened yet. So HPR Sim uses
NACA Report 1135's ([R1135]) largest deflection behind an attached plane oblique shock (eq. 168 into
eq. 138). TN D-4865 ([J68]) p. 5 uses the same relation to hand a [blunt tip's cap](#blunt-tips) over to this method. HPR Sim's blunt-tip cap and this flare test call one function, [`wedge_detachment_angle_rad`](../api/hpr_aero/blunt_tip/fn.wedge_detachment_angle_rad.html). 

Two details matter.

- **It is read at the flow reaching the corner**, not at the free stream. The body ahead has
  already changed the air, and which way depends on what that body is. The ogive nose and tube of
  the tests' flared rocket leave it a little *slower* than the free stream. The 2.75° cone
  and tube of [the section above](#where-a-flares-march-stops) leave it a little *faster*. The
  march knows by how much
  ([`aft_flow`](../api/hpr_aero/shock_expansion/struct.ShockExpansionBody.html#method.aft_flow)).
  On the tests' flared rocket a Mach 2.0 free stream reaches the corner at Mach 1.9998. The
  limit is then 22.9698° and not the free stream's 22.9735°. The march is downstream-only, so the flare
  cannot change the flow arriving at its own corner. That lets the limit be worked out
  before the flare is drawn.
- **The cone tables cap it at 30°**, because past that the march has no tangent cone to relax
  toward ([tangent cone](../glossary.md#tangent-cone), [ADR-042][adr-042]). That bounds the
  flare's **surface angle**, while the shock
  bounds the **turn** at its corner, so each caps its own quantity. On a flare behind a cylinder,
  where the surface ahead is at 0°, the two are the same number. There the cap binds from Mach
  2.5192034260 **of the flow reaching the corner** up; a faster flow buys nothing above that.

The shock's bound is on the turn and not on the flare's angle. So a flare put straight onto
an ogive nose (no tube between them) is read differently from the same flare behind a tube. The
corner there turns the flow by the flare's angle *less* the nose's base slope, so the limit bites
at a steeper flare. The tests' flared rocket has an ogive nose 0.25 m (0.82 ft) long on a 27 mm (1.1 in)
radius. A 0.7 m (2.3 ft) tube of that radius follows. On this rocket
the surface ahead is at 0° and the turn and the angle are one number:

| free stream | the flow reaching the corner | the corner is read to |
|---|---|---|
| Mach 1.5 | Mach 1.4999688 | 12.1118502° |
| Mach 2.0 | Mach 1.9997809 | 22.9697612° |
| Mach 2.5 | Mach 2.4989548 | 29.7863106° |
| Mach 3.0 | Mach 2.9965267 | 30° (the tables) |
| Mach 4.95 | Mach 4.8922987 | 30° (the tables) |

A cone's shock holds to steeper angles than a wedge's. So **if** a conical flare on a cylinder
does sit between the two, this errs one way only. It stops reading some flares whose shock is in
fact still attached, and reads none whose shock is not. Nothing here measures where a flare's own
boundary is. So that "if" is an argument, not a result, and erring low is not the same
as erring safely. A flare just past the limit is not left unread; it is read as a *different*
flare, and how different nothing here measures either.

**Past the limit, the flare is drawn out.** A flare steeper than the limit is read as a flare of
**the same radii** stretched to the limiting angle, longer and shallower. It turns the same air
through a corner the shock can hold. Its center of pressure is put back on the real flare, at
the same fraction along it. Because the radii are kept and the angle is not, **every flare steeper
than the limit reads the same force**, held at the limit. There is no bound on how
far that goes, and it under-reads badly at the extreme. At Mach 2 a 75° flare reads 1.638 per radian against slender-body theory's
2.010. The flare is an annular face a
detached bow shock would stand in front of. The truth is above both. The method reads a steep flare as *less* stabilizing than it is.
That is the safe direction for a stability margin and the wrong one for a load. This is the boattail rule turned around.
A boattail past 16° reads the
correlation of one of the same radii drawn out to 16° ([ADR-040][adr-040],
[A boattail faster than sound](#the-body-faster-than-sound-in-a-flight)).
The radii are what set how much air the flare turns, and they are never changed.

That makes the answer continuous, **by construction rather than by tuning**. At the
limit the drawn-out flare *is* the real flare, so the two readings are the same body. The test
`nothing_jumps_where_the_flares_shock_detaches` probes either side of the boundary. At Mach 2.0
(a row of the table, so the reading is that row's and not an interpolation) the boundary is a flare
angle of 22.969761173077°:

| probe, in the flare's angle | change in the normal-force slope (fraction) |
|--:|--:|
| ±1e-9° | 4.527e-11 |
| ±1e-7° | 4.527e-9 |
| ±1e-5° | 4.527e-7 |

A hundredfold smaller probe moves the answer a hundredfold less. So what the probe finds is a
slope and not a step: the reading is continuous across the boundary. **Its slope is not**, and
nothing here claims otherwise. A cap makes a kink, because below the boundary the flare's angle
moves the body the march sees and above it only the radii do. Measured at the same place,
$\mathrm{d}C_{N\alpha}/\mathrm{d}\delta$ changes by −31.4% across the boundary on the whole rocket. On the flare's
own share it changes by −141.6%, changing sign. The marched branch is not smooth in the angle either: the same
probe at 20°, away from any boundary, finds +3.5% and +41.1%
(`the_cap_makes_a_kink_in_the_slope_even_though_the_reading_holds`). Probing the
Mach number instead gives 3.622e-10, 3.622e-8 and 3.622e-6 for the same
three probes. This is at the 18.5° of TN D-4865's model 2, whose shock holds on **the tests'
flared rocket** from Mach 1.767666917849. That half is taken on the table's own rows rather than on a reading between them.
The crossing falls inside the Mach 1.75 to 1.80 interval. There the reading is a straight line
between rows and would look continuous whatever the two branches did.

**What it is worth.** The tests' flared rocket has a **10° conical flare** 0.3 m (0.98 ft) long behind that tube,
opening to a 79.9 mm (3.1 in) radius. A 0.2 m (0.66 ft) tail tube follows the flare, and the rocket has four fins. Its reference is the largest diameter, 0.1598 m (0.524 ft), and the numbers are at a
small angle of attack. The method reads *less* normal force than slender-body theory and puts the
center of pressure forward of it. So this rocket now reads **less** stable rather than more:

| | the method | slender-body theory | the method's center of pressure |
|---|---|---|---|
| Mach 2.0 | 3.5371 per rad, at 7.37 calibers | 3.7153 per rad | 0.089 calibers forward |
| Mach 3.0 | 2.8899 per rad, at 7.01 calibers | 3.0815 per rad | 0.169 calibers forward |
| Mach 4.95 | 2.4880 per rad, at 6.68 calibers | 2.6431 per rad | 0.238 calibers forward |

So for a flare of this size the stability margin drops by a tenth to a quarter of a caliber,
growing with Mach number. `a_flared_body_flies_the_method` pins every figure in the table.

The old behavior is still selectable, for comparing:
`BodyModel::with_supersonic_flare(SupersonicFlare::SlenderBody)` in Rust, or
`{"supersonic_flare": "slender_body"}` in the body model's JSON, reproduces every number from
before this milestone. **Which to fly is not settled here.** Neither column has been compared with
a measured flare. The method is the default because the rest of the body
already uses it faster than sound, not because it is known to be closer.

**What it leaves out.**

- **The one measured flare is not this flare.** [What a marched flare is
  worth](#what-a-marched-flare-is-worth) compares an 18.5° flare on a 2.75° cone, at six speeds,
  three of them with its boundary layer separated. The 10° flare in the table above is not that
  body. So the size of the difference it shows is still a change of model rather than a measured
  correction.
- **The flare's own detachment angle is still the wedge's.** A conical flare on a cylinder sits
  between a wedge and a cone, and nothing here measures where it is.
- **Below about Mach 1.5552 the method has no reading of its own for an 18.5° flare on the tests'
  rocket.** The corner's isentropic turn runs out before its shock detaches ([the section
  above](#where-a-flares-march-stops)). So from Mach 1.2 up to there the flare holds the share it
  has at Mach 1.5552, while the nose and the tube ahead of it fly their own
  ([where the march stops](#the-body-faster-than-sound-in-a-flight)). Nothing measures what the
  flare carries there.
- **A near-flat flare is read by the older, rougher method.** For flare angles between about **0.0004° and 0.059°**
  on the tests' rocket, depending on the Mach number, a flare's single element is *reduced*. The
  pressure behind its corner sits just past its tangent cone's while the gradient the tube
  delivers still pushes it away. So HPR Sim reads that element by the generalized shock-expansion
  method instead. The same reading applies on a nose ([issue #81: the method's limit near a sharp
  tip](https://github.com/nrdptel/fusionspace-eridanus/issues/81)). Until
  [M1.8e19: the near-flat flare](../decisions-and-roadmap.md#m1-8e19) the march refused such an
  element behind the nose. The whole body then fell back to slender-body theory at every Mach
  number, a switch worth −8.3% and 1.16 calibers.
  [A near-flat flare](#a-near-flat-flare) below solves for where the region is at each Mach
  number and says what the change was worth. It also gives the one step that is left: +0.129% and 0.0051
  calibers on this rocket. On the two bodies with a short shoulder it is as much as +4.34% and 0.251 calibers, each the larger of the two.
- **The march ends at the flare, and nothing behind it may carry lift.** Anything behind the flare
  takes slender-body theory's share, which for a tube is nothing. But a part that carries a share
  of its own, such as a small tail cone or a second flare, hands the flare to slender-body theory's
  share at every Mach number. The parts ahead of the flare keep the method. A flare followed by a
  plain tube and fins is the layout whose flare flies it. Where it does, the relaxation the method would give the
  tube behind the flare is left out. That reads a little less stable, not more.
- **Everything here is inviscid.** From Mach 2.96 up TN D-4865 records the boundary layer
  separating ahead of the juncture and reattaching on the flare. This moves the pressure rise
  downstream of where a tangent body puts it. Nothing here models that.


#### What a marched flare is worth

**In short:** [A flare through the method](#a-flare-through-the-method) says what HPR Sim
*does* with a flare. It marches the [shock-expansion method](#bodies-faster-than-sound) through
the flare's corner while the shock there stays attached. This section says how close that comes to
a measured flare, which nothing had before [M1.8e18](../decisions-and-roadmap.md#m1-8e18), the
milestone that did this work.

One flared body in the sources has its normal force and pitching moment printed. It is NASA TN
D-4865's model 2 ([J68]), a blunt 2.75° cone with an 18.5° flare. It was tested in the Langley Unitary Plan tunnel from Mach 1.50 to 4.63. Against it HPR Sim reads the normal-force slope **−1.9% at Mach 1.90, +7.0% at 2.30 and +13.4% at 2.96**. At 3.95 and 4.63 it reads **+51.5% and +50.4%**. The center of
pressure is within 0.05 [calibers](../glossary.md#caliber) through Mach 2.96 and within 0.088 at
3.95. The report's own shadowgraphs show that flare's boundary layer separated ahead of the
juncture from Mach 2.96 up. The cost only shows in the two fastest rows, and why is not settled
here. Below **Mach 1.5289** the march has no reading of this flare, and a flight's flare would hold
the share it has there.

One body, one flare angle, six speeds, three of them separated: that is the whole of the evidence.
It is not enough to call the model right, only enough to say where it is not obviously wrong.

A flight past Mach 1.2, where the method starts to take over, with a flare it
flies warns of [#680](https://github.com/nrdptel/fusionspace-eridanus/issues/680), that the margin
may read high or low ([the stability warnings](../VALIDATION.md#the-stability-warnings)).
The decision record is [ADR-048][adr-048].

**The body.** Two things about it bear on the comparison. Its nose is blunter and more compound than model 1's. So HPR Sim had to learn to hand a blunt tip's cap over on a later piece of a nose.
The report's own drawing also does not quite close, so which printed numbers to keep had to
be chosen. Neither is worth much (the closure is worth 0.76 points at most, measured three ways),
but both are choices.

Fig. 3(b) (printed p. 91) draws model 2 in base diameters, $d$ = 0.583 ft (0.178 m). Its nose is
not a sphere-cone. It is a 0.257 sphere from the tip, then a **second arc of 0.429** whose
center sits 0.135 *below* the axis. Then come the 2.75° cone and the 18.5° flare. Those three printed
radii fix everything else. The two arcs are internally tangent, so their centers are 0.429 − 0.257
= 0.172 apart. With the 0.135 offset, that puts the second center 0.3635786 aft of the tip. Its
tangent to the 2.75° cone then falls at **0.3429960** aft of the tip, matching the drawing's
printed 0.343 to four figures. That tangent is at diameter **0.5870**, which misses its printed
0.586 by 0.001 of a diameter. A fourth printed dimension checks the same derivation from the other
end. The 0.722 runs from the arc's center to the flare juncture, and 0.3635786 + 0.722 = 1.08558
against 0.343 + 0.743 = 1.08600, a residual of 0.0004. HPR Sim draws that blend arc as a circular
arc (the [tangent ogive](../glossary.md#tangent-ogive)'s shape with its radius ratio solved for a
0.429 arc). The profile it builds misses the drawn circle by at most 9e−17 of a diameter.

The printed dimensions do not quite close, and the gap is the **flare's**. Nose, cone and flare
come to 0.3429960 + 0.743 + 0.523 = 1.6090, the printed length exactly. The cone closes on its own
numbers too:

$$
\begin{aligned}
&0.586 + 2 \times 0.743 \tan 2.75^\circ \\
&\quad = 0.65737,
\end{aligned}
$$

against the printed 0.657. The flare does not:

$$
\begin{aligned}
&0.657 + 2 \times 0.523 \tan 18.5^\circ \\
&\quad = \mathbf{1.0074},
\end{aligned}
$$

against a base that is 1.000 by definition, and
**1.0084** with the nose taken from its three radii rather than from its printed 0.586. So either
the flare is shorter than 0.523, or it is shallower than 18.5°.

HPR Sim keeps both half-angles, because they are the report's **text** and not only its drawing. Its text reads *"a blunted cone with a 2.75° half-angle and a flare afterbody having an 18.500° half-angle"*
(printed p. 8). It states them to three decimals, along with the nose, the length 1.609 and the
base 1.000. These are the numbers the measured coefficients are divided by. What gives is the
split of the length between the cone and the flare: a **0.7576199** cone and a **0.5083841**
flare. That puts the juncture 0.0146 diameters aft of the printed one, at diameter 0.6598 against
0.657.

Two other closures are computed and published beside it, so the choice can be checked. Keeping the printed lengths and scaling the whole body to a 1.000 base moves the error by
−0.12 to −0.17 points. Points here and below are percentage points of error. Keeping the printed
lengths **and** the base, and giving up the flare's stated angle instead (18.5° becomes 18.0864°),
moves it by +0.06 to +0.64 points. Over all three the results differ by as much as **0.76 points**
in the slope and **0.0043 calibers** in the center of pressure. Mach 1.50 is refused in every one
of them, so nothing below turns on which closure is flown.

**What it is compared with.** Fig. 8(b) (printed p. 102) plots normal force $C_N$, pitching moment
$C_m$ and axial force $C_A$ against $\alpha$. The angles are 0°, 4°, 8° and 12°, for each of six Mach numbers.
All three are coefficients, $C_m$ about the nose tip on the body's own length. The circles
are the report's experiment: the surface pressures of its tables VII to XII integrated over the
**forebody** (printed p. 12). No base pressure is in them. Every circle was read off the page's
300-ppi scan by pixel analysis, the method written for [model 1](#blunt-tips) in
[M1.8e7](../decisions-and-roadmap.md#m1-8e7). The $\alpha = 0$ circles should read 0. They come out
from 0.0039 below it to 0.0043 above, which is what the plotting itself is worth. $C_A$ is not read,
because HPR Sim's supersonic drag is a separate model this comparison does not touch. HPR Sim's
slope and center of pressure are fitted the way that section fits model 1. A straight line is fitted
through HPR Sim's own $C_N$ at those same four angles, [body lift](#body-lift) included. So the two
sides are the same quantity.

| Mach | measured $C_{N\alpha}$, per radian | HPR Sim, per radian | HPR Sim's error | measured CP, calibers aft of the tip | HPR Sim CP, calibers | HPR Sim − measured, calibers |
|--:|--:|--:|--:|--:|--:|--:|
| 1.5 | 1.650 | none | none | 0.810 | none | none |
| 1.9 | 1.800 | 1.766 | −1.9% | 0.888 | 0.93 | 0.046 |
| 2.3 | 1.667 | 1.784 | +7.0% | 0.921 | 0.93 | 0.005 |
| 2.96 | 1.594 | 1.807 | +13.4% | 0.948 | 0.93 | −0.013 |
| 3.95 | 1.270 | 1.923 | +51.5% | 1.046 | 0.96 | −0.088 |
| 4.63 | 1.303 | 1.960 | +50.4% | 0.998 | 0.98 | −0.023 |

HPR Sim's center of pressure is rounded to two decimals, the most a computed center of pressure
may carry, and the last column is taken from its unrounded figure. A positive number in the last column means HPR Sim puts the center of pressure **further aft** than the tunnel did. That reads as more stable than the rocket is. A negative one reads as less stable. The half-caliber the rest of this page uses as a target is the scale to hold them
against.

**The flare is most of what is being compared.** Its own share of the body's slope is 52.1% at Mach
1.90 and 60.8% at 4.63, and never below 51.5% (at Mach 2.30) in between. That share's center of
pressure is 1.38 to 1.39 calibers aft of the tip. That is on the flare itself, which runs from
1.101 to 1.609. So this is a
test of the flare and not of a body that happens to have one.

**How much of the miss is the flare's.** The same report, the same tunnel, the same figure and the
same reading and fit also give **model 1**, a sphere-cone with *no* flare. [Blunt
tips](#blunt-tips) already checks that body. Putting the two side by side separates what the flare
costs from what the rest of the body costs:

| Mach | HPR Sim's error, model 1 (no flare) | HPR Sim's error, model 2 (flared) | the flare adds | the report's own method, model 1 | the report's own method, model 2 |
|--:|--:|--:|---|--:|--:|
| 1.5 | −1.2% | none | none | −3.3% | +28.6% |
| 1.9 | +0.0% | −1.9% | −1.9 points | +2.0% | +24.8% |
| 2.3 | +7.5% | +7.0% | −0.5 points | +8.5% | +31.6% |
| 2.96 | +12.5% | +13.4% | +0.9 points | +5.2% | +12.1% |
| 3.95 | +29.7% | +51.5% | +21.7 points | +11.3% | +28.8% |
| 4.63 | +32.1% | +50.4% | +18.3 points | +13.6% | +20.3% |

They are not one body with and without a flare. Model 1 is an 11.5° cone on a 0.175-diameter nose
radius, 1.755 diameters long. Model 2 is a 2.75° cone on a 0.257-diameter one, 1.609 long. So
**the flare adds** column bounds what the flare costs rather than measuring it. Read it as a
signed difference and nothing more: it is *not* a verdict on which body HPR Sim reads better. At
Mach 1.90 the unflared model 1 is almost exact (+0.011%), while the flared one is 1.9% low. So in
size of error the flare is the worse row, not the better one.

Taken that way, the column still says something clear. **Through Mach 2.96 the flare moves the
error by −1.9 to +0.9 points**. That is less than the rest of the body already misses by. At Mach
3.95 and 4.63 the flare moves it by 21.7 and 18.3 points, an order of magnitude more. There the
measured $C_{N\alpha}$ itself falls away (from 1.594 at Mach 2.96 to 1.270 at 3.95). By contrast, both
attached-flow methods on the figure, the report's own and HPR Sim's, stay between 1.57 and 1.96.

The obvious explanation is the flow. From Mach 2.96 the report's shadowgraphs show the laminar
boundary layer separating *ahead* of the juncture and reattaching behind it (printed p. 10). Nothing in an attached-flow method describes that. The report blames the separated flow for its **own method's** disagreement with the measured
*pressures* at the high Mach numbers (printed p. 10). It blames the same flow for its over-prediction of *axial* force
(printed p. 12). It says nothing about what separation does to the normal force or the
pitching moment. Nor does its method carry a separation signature on this body. It reads +24.8% at
Mach 1.90 and +31.6% at 2.30, both attached rows, against +12.1%, +28.8% and +20.3% at the three separated ones.
The report's method is uniformly high on model 2 and near the tunnel on model 1. This is a large offset this milestone has not explained. So read the separation as **consistent with** the two fast
rows rather than measured by them. Nothing here settles why separation costs 0.9 points at Mach 2.96, where the report says it has already begun, or twenty times that at 3.95.

**Where the method has no reading.** At Mach 1.50 the march refuses model 2 outright. The refusal is
worth following, because it is not the rule the section above describes. Two limits decide what the
march does with a flare's corner. One is the steepest **surface angle** whose shock stays attached
there, which is the rule that section sets. The other is the steepest the march itself can turn the
flow through. Both are in the table below as surface angles of the flare, so they can be read
against its 18.5° and against each other:

| Mach | the flow reaching the corner | the steepest angle its shock holds | the steepest the march takes | the flare is read |
|--:|---|--:|---|---|
| 1.5 | Mach 1.5241 | 15.4885° | 15.3647° | drawn out, then refused |
| 1.9 | Mach 1.9354 | 24.5773° | 27.3345° | as drawn |
| 2.3 | Mach 2.3072 | 30.0000° | ≥ 30° (the tables) | as drawn |
| 2.96 | Mach 2.8966 | 30.0000° | ≥ 30° (the tables) | as drawn |
| 3.95 | Mach 3.6913 | 30.0000° | ≥ 30° (the tables) | as drawn |
| 4.63 | Mach 4.1636 | 30.0000° | ≥ 30° (the tables) | as drawn |

The turn the corner makes is each of those angles less the 2.75° of the cone ahead. From
Mach 2.3 up the third column is clipped at the cone tables' 30° (past that an element has no
[tangent cone](../glossary.md#tangent-cone) to relax toward). The search behind the fourth column
stops at the same place. Neither is a measured edge there, and the fourth says so rather than
printing the cap as though it were one. At Mach 1.50 the flare is steeper than the 15.4885° its
corner's shock holds, so [ADR-047][adr-047]'s rule draws it out to 15.4885°. The march then refuses
that body too, because the steepest flare it can march there is 15.3647°, a tenth of a degree
shallower. The two limits are different things. One is where the corner's shock detaches, the other
where the corner's **isentropic** turn runs out ([Where a flare's march
stops](#where-a-flares-march-stops), [ADR-045][adr-045]). Which is the tighter one changes with
speed. Below where they cross, drawing a flare out to the shock's limit lands past what the march
can do. Swept every 0.005 Mach from 1.05 to 4.63, the reading turns on exactly once. Bisecting that
one crossing to `f64` resolution puts HPR Sim's first reading of model 2 at **Mach 1.5288696**.
Just below it the two limits agree to five parts in 1e14, both 16.2844275°, so the reading begins
exactly where they cross. (The fixture keeps the whole `f64`. Seven figures are printed because those
are what the three operating systems CI runs agree on. Each regenerates the bisection to within a
part in 1e12 of the others.) That is a different number from the Mach 1.5552
[the section above](#a-flare-through-the-method) quotes for the same 18.5° flare, and it should
differ. The body ahead of the corner is different, so the flow it delivers there is different, and
the crossing moves with that flow. The report says the same about its own method: *"at $M_\infty = 1.50$, the shock wave produced by the flare is not theoretically attached"*
(printed p. 10). Its method reads +28.6% there against −3.3% on model 1.

**What a flight reads below that.** The flare holds the share it has at the crossing, and the parts
ahead of it keep their own ([where the march stops](#the-body-faster-than-sound-in-a-flight)). The
report's slowest run is the one measurement of a held share. Read so at Mach 1.50, model 2 is **+10.8%** in the slope and **0.18 calibers** in the center of pressure against the tunnel. The center of pressure is aft, the side that flatters.

The rows above are in
[`validation/fixtures/aero/marched-flare.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/marched-flare.json),
written by `cargo xtask aero`; the readings in
[`tn-d-4865-flared-cone.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/tn-d-4865-flared-cone.json),
with how each circle was read. A test holds every table here to the fixture, cell by cell. The
reading is HPR Sim's own rule and not a second copy of it. `hpr-design` has no spherical-cap nose,
so model 2 cannot be flown through a `Rocket`. The test `the_flare_is_read_as_the_model_reads_it`
pins the fixture's reading against the model's own shares, share by share, to a part in 1e12. It runs on another flared body, one the design route *can* express, at angles the corner's shock holds and at angles it does not. That pins the arithmetic, not the physics: an error in the
rule itself would be in both and pass.

**What it leaves out.**

- **Three of the six rows are a separated flare.** From Mach 2.96 the report's shadowgraphs show
  the boundary layer separating ahead of the juncture. Nothing in HPR Sim models that. The +51.5%
  and +50.4% at Mach 3.95 and 4.63 are what those rows cost on this body. The report's own words
  make that *consistent with* separation rather than caused by it, since it never says what
  separation does to the normal force. No source here says how a separated flare scales with the
  flare's angle, its length or the boundary layer's thickness. So those two numbers do not transfer to another flare.
- **One body and one flare angle.** 18.5°, on a 2.75° cone, at six speeds. Nothing here measures a
  shallow flare, a steep one, a flare behind a cylinder rather than a cone, or a flare on a
  pointed nose. A reader with a different flare has no measured error to apply. What this section
  supports is that HPR Sim's flare is *not obviously wrong* where the flow stays attached. It does
  not support calling it good to 7% on some other body.
- **The drawn-out reading past the limit is measured against nothing at all.** The one row where
  [it](#a-flare-through-the-method) would have applied is the row the march then refused. So the
  rule above the corner's limit is still a construction chosen for continuity.
- **The measurement is the forebody only.** Its $C_N$ and $C_m$ are integrated surface pressures
  with no base term, which is what HPR Sim's body model computes too. It also means the tunnel's
  own balance never weighed this body. A reading error of about 0.004 in $C_N$ sits under every
  circle.
- **$C_A$ is not compared.** The same figure plots axial force, and the report notes its own
  method reads it high where the flare separates. HPR Sim's supersonic drag is a different model
  with its own [checks](#drag-verification); this milestone did not touch it.
- **The drawing is 1% inconsistent and one closure had to be chosen.** The spread over the three
  closures is small: as much as 0.76 points and 0.0043 calibers. The flare's own angle is
  inside that spread. The spread is
  the drawing's disagreement with itself, not an error bar on the measurement.
- **No target was set, and none is met or missed here.**
  [M1.8e18](../decisions-and-roadmap.md#m1-8e18) asked what a marched flare is worth, not that it
  reach a number. The tables above are the answer.


#### A near-flat flare

**In short:** a very shallow flare turns the flow so little that the [second-order
shock-expansion method](#bodies-faster-than-sound)'s own pressure curve has nothing left to
describe. The march then falls back on the older *generalized* method for that one element. Until
[M1.8e19: the near-flat flare](../decisions-and-roadmap.md#m1-8e19) HPR Sim refused to read such an
element at all behind the nose. That took a rocket with a flare of about a third of a
millimeter's rise off the method entirely. It now reads it. This section says which flares those
are, what the change was worth, and the one small step that is left. The two angles that bound
them are solved from two equations about the corner's own flow, not found by bisecting the model's refusal.

> **How far to trust it.** No wind tunnel has measured a flare this shallow, and the report does not
> say what it would have done here. So what follows is HPR Sim's own reading of the report's own
> limit. It was chosen because it is continuous in the flare's angle and smooth through the region. It is not known to be nearer the air. What changed is which model runs, not how well either
> matches a measurement. And **where the region sits depends entirely on the body ahead of the
> corner**. It is a few thousandths of a degree on the rocket measured here. On the body of
> [Where a flare's march stops](#where-a-flares-march-stops) it is nearly a degree.

That body is a pointed 2.75° cone and five calibers of tube, whose radius is nearly four times as large.

**What a flare that small does to the method.** *The march* is the walk along the
[tangent body](#bodies-faster-than-sound)'s straight elements, from the nose tip aft, that the
method makes. It fixes the pressure just behind each
corner from the [Prandtl-Meyer](../glossary.md#prandtl-meyer-expansion) turn there. It then lets the
pressure relax along the element toward the pressure on that element's [tangent
cone](#bodies-faster-than-sound), as

$$
\begin{aligned}
p &= p_c - (p_c - p_2)\, e^{-\eta}, \\
\eta &= \frac{(\partial p/\partial s)_2\,(x - x_2)}{(p_c - p_2)\cos\delta_2}
\end{aligned}
$$

(NACA TN 3527 eqs. 8 and 9), where $x - x_2$ is the distance back from the corner. The same
exponent written as a rate per meter is the $k$ of [What a crossing is, and what it
costs](#what-a-crossing-is-and-what-it-costs). The symbols are the method's own, listed under
[Bodies faster than sound](#bodies-faster-than-sound). $\delta$ is an element's angle to the axis,
$p$ the pressure over the free stream's and $s$ distance along the surface. $r$ is the radius at
the corner, $\Omega$ a stream tube's widening and $B = \gamma p M^2/(2(M^2 - 1))$. Below, $\theta$
is the flare's own turn through its corner. Subscript 1 is the state the body ahead delivers, and 2
the state just behind the corner.

That is a curve that starts at $p_2$ and walks one way, toward $p_c$. It can only do that if the
gradient just behind the corner points at $p_c$. The report keeps the form only for $\eta \ge 0$ (p. 13). At $\eta = 0$, it says, "all equations reduce to those given by the generalized shock-expansion
method", whose pressure is constant along the element.

On a near-flat flare the two disagree. The flow arrives at the flare
along a long tube. There the pressure is still climbing back toward the free stream's after the
nose let it down. It is *below* the free stream and *rising*. The flare's corner compresses it a
little. Turn far enough and the pressure lands well above the tiny cone's, and the gradient behind
the corner turns downward with it. So everything agrees and the method runs. Turn less and the
pressure stays below the cone's, still rising toward it, so again everything agrees. In between
there is a band where the compression has already carried the pressure just past its cone's
value. There the tube's own climb still pushes it further away. It has to rise, overshoot and
come back, and one exponential cannot rise and fall. So $\eta$ is negative there. The element is
*reduced* to the generalized method ([issue #81: the method's limit near a sharp
tip](https://github.com/nrdptel/fusionspace-eridanus/issues/81) is the same reading on a nose).

**The region's two edges are solved from the corner, not searched for.** Each of the two
quantities whose signs must agree is a smooth function of the flare's turn. On every corner state
checked here each has a single zero. So the signs disagree on the open interval between those two
zeros and nowhere else:

| the turn | what is zero there | what it means |
|---|---|---|
| the **crossing** | $p_c - p_2$ | the compression lands the pressure exactly on its tangent cone's, and $\eta$ has a pole |
| the **balance** | $(\partial p/\partial s)_2$ | the corner's own compression exactly cancels the climb the tube delivers, and $\eta$ is zero |

*Single zero* is not a promise, and a corner that breaks it exists. On a 25° cone with 20 mm (0.79
in) of tube behind it at Mach 7, the pressure meets its tangent cone's three times. The crossings
are at about 0.91°, 7.3° and 24°. A flare there is reduced from 0.91° to 3.88° **and again** from
7.3° to 24°. `flare_reduction_turns_rad` sweeps the widening turns at a hundred stations before it
brackets. So it reports that corner rather than handing back whichever of the three roots it
walked to (`a_corner_whose_gap_has_three_zeros_is_refused_rather_than_guessed_at`). A pair of roots
inside one station would still slip through and be reported as one band when they are two.

Which of the two is the shallower is not fixed either. On this rocket the crossing is below the
balance from Mach 1.5 up, and below that the order swaps.

Both are properties of the flow the body hands to the corner. Those are its Mach number, its
pressure, the gradient it carries, the radius there, the angle ahead and the free stream it was
read in. `flare_reduction_turns_rad` takes exactly that and nothing else. The balance is TN 3527's
eq. 4 set to zero and rearranged,

$$
\begin{aligned}
\sin(\delta_1 + \theta) &= \frac{\Omega_1}{\Omega_2(\theta)} \\
&\quad \times \biggl(\sin\delta_1 \\
&\qquad + \frac{r\,(\partial p/\partial s)_1}{B_1}\biggr),
\end{aligned}
$$

which iterates on itself. The crossing is $p_2(\theta) = p_c(\delta_1 + \theta)$: an isentropic
turn on one side, a cone solution on the other. It is bracketed over the turns a widening corner
can make at all. The range runs from a surface lying along the axis up to the isentropic turn
running out or the cone tables' 30°, whichever comes first. The root is then found by false
position from the turn that would bring the pressure back to the free stream's.

On the tests' flared rocket they are these:

| Mach | the turn at the crossing | the turn at the balance | a flare between them rises, over 0.3 m (0.98 ft), by |
|--:|--:|--:|---|
| 2.00 | 0.000403337° | 0.000454464° | 2.1 to 2.4 µm |
| 2.20 | 0.000901825° | 0.001041403° | 4.7 to 5.5 µm |
| 3.00 | 0.006619249° | 0.008121929° | 35 to 43 µm |
| 4.00 | 0.023088893° | 0.029499725° | 0.12 to 0.15 mm (0.0047 to 0.0059 in) |
| 4.70 | 0.038161270° | 0.049811274° | 0.20 to 0.26 mm (0.0079 to 0.010 in) |
| 5.00 | 0.044649637° | 0.058820517° | 0.23 to 0.31 mm (0.0091 to 0.012 in) |

The test `the_turns_a_reduced_element_lies_between_come_from_the_corners_own_state`, in
[`shock_expansion.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-aero/src/shock_expansion.rs),
runs at eight Mach numbers. It checks that an angle a millionth either side of each edge falls on
the right side of the march's own reduction. It also checks that the midpoint between the edges is
reduced. That is a spot check at each edge, not an exhaustive sweep of the angles in between.

These are the numbers that [issue #117: the near-flat band the march used to
refuse](https://github.com/nrdptel/fusionspace-eridanus/issues/117) reported after bisecting the
model's own refusal. The band it quoted, 0.03816127° to 0.05882052°, is the crossing at Mach 4.70
and the balance at Mach 5. The 0.00090182° it quoted is the crossing at Mach 2.20. 
What the table shows and that band hides is that the region is **not one interval in the angle**.
It moves with the Mach number, so a 0.04° flare is reduced at Mach 4.70 and marched at Mach 2.

> **How far to trust it.** The table's digits carry the tangent cone's accuracy, no longer the search's. Up
> to a half-thousandth of a radian (0.029°) HPR Sim's [cone flow](#bodies-faster-than-sound) is
> slender-cone theory's closed form. There the crossing closes to the last bits of an `f64`. The residual it leaves in the pressure is under 2e-14 at Mach 2.00, 2.20 and 3.00. Above that
> angle the cone flow is a Taylor-Maccoll integration, blended with the closed form up to 0.0573°.
> So the two edges past Mach 4 are read off the blend. The residual there is that integration's
> own, about 1e-10 of the free stream's pressure.

Divided by how fast the gap closes with the turn, that is about 2e-10°. That is close to the 2.6e-10°
the band's lower edge was seen to spread over on the three operating systems CI runs. So that spread
was the cone's and not the bisection's.

**Neither residual is promised to be zero**, and on a body whose cone flow is harder it is
larger. A residual of 4e-9 of the free stream's pressure has been seen on a fatter body at Mach
2.6. So `flare_reduction_turns_rad` returns both of them beside the turns, and a caller who needs
the digits should read them.

**What HPR Sim does now, and what changed.** A reduced element is read by the generalized method
wherever it has a tangent cone of its own. That means constant pressure and loading along it, which is what the report says the equations become. Before
[M1.8e19](../decisions-and-roadmap.md#m1-8e19) that reading was allowed only on the nose, and
anywhere behind it the march refused. HPR Sim then built a body's table of the method's shares
downward from Mach 5 and needed the whole 0.3 Mach of the [join](#bodies-faster-than-sound) inside
it. So one refused row near the top took the table away and dropped the **whole body** to
[slender-body theory](../glossary.md#slender-body-theory) at every speed. Two switches came of
that, and both are gone:

| drawing this | made the reading differ by | makes it differ by |
|---|---|---|
| a flare of 0.05882052°, the band's steep edge, at Mach 3 and 4° | −8.31% of the normal force and 1.16 [calibers](../glossary.md#caliber) | nothing |
| a flare of 0.00090182°, which lifted the table's start from Mach 1.2 to Mach 2.2, at Mach 2 and 4° | −4.62% of the normal force and 0.75 calibers | nothing |

The middle column's sizes are still measured, because they are the size of the fallback the
model used to drop to. `a_near_flat_flare_marches_every_row_and_the_fallback_is_still_measured`,
in [`model.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-aero/src/model.rs), reads
the same rocket on `SupersonicFlare::SlenderBody` and finds them again. The table's start is now
Mach 1.2 at fifteen flare angles from 0° to 1°. These include 0.00024°, 0.00025° and 0.0003°,
three angles a hair apart that used to give three different answers.

**What is left is the crossing, and here is how big it is.** At the crossing itself $\eta$ has a
pole. That leaves a step, not in the pressure, which rides through because the gap it multiplies is
zero there, but in the *loading*. On the side the method still owns, $\eta$ runs to $+\infty$ as
the turn approaches the crossing. So the element sheds its corner's loading onto its tangent
cone's within its own length. On the reduced side it holds the corner's. The two differ, so the
reading steps. The step is measured on the whole rocket at 4°, either side of that Mach number's
own crossing, with a ±1e-9° probe. `a_near_flat_flare_reads_through_and_leaves_only_the_corners_crossing`,
in [`model.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-aero/src/model.rs),
does the measuring (Mach 4.95 rather than 5 because the body's normal force stops at Mach 5):

| Mach | at a flare of | normal force differs by | center of pressure differs by |
|--:|--:|--:|--:|
| 2.00 | 0.000403337° | +0.00032% | −0.0000016 calibers |
| 3.00 | 0.006619249° | +0.011% | +0.00018 calibers |
| 4.00 | 0.023088893° | +0.055% | +0.0017 calibers |
| 4.95 | 0.043584193° | +0.129% | +0.0051 calibers |

**A step, not a slope, except on the first row.** Widening the probe a hundredfold, to ±1e-7°,
leaves the figure where it is at Mach 3, 4 and 4.95. That is what says it is a step rather than
the reading's ordinary movement. At Mach 2 it does not. +0.00032% is already about what the
reading itself moves over a ±1e-7° probe there. So that row is an upper bound on the step, not a
measurement of one.

**Those four numbers are one rocket, and they are not a bound.** The step is the loading's gap at
the pole, so it grows with the length of the element that holds it. Where the region sits
depends on the body ahead. Read on the **body alone** at Mach 5, either side of that body's own
crossing (`what_the_crossing_costs_is_the_loading_gap_times_the_element_that_holds_it`, in
[`shock_expansion.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-aero/src/shock_expansion.rs)):

| the body | the turn at its crossing | $C_{N\alpha}$ steps by | its center of pressure differs by |
|---|--:|--:|--:|
| the tests' rocket's body: ogive nose, 0.7 m (2.3 ft) tube, 0.3 m (0.98 ft) flare | 0.044650° | +0.40% | 0.064 calibers |
| the same, with a **2 m (6.6 ft)** flare | 0.044650° | +2.61% | 0.761 calibers |
| the same, with the tube cut to **0.1 m (0.33 ft)** | 1.387993° | +4.34% | 0.186 calibers |
| a 10° cone and a 0.3 m (0.98 ft) tube, 0.3 m (0.98 ft) flare | 0.695840° | +3.82% | 0.251 calibers |

Read the third and fourth rows twice. With a short shoulder the region is not near-flat at all: the
turn at its crossing is **1.4° and 0.7°**, which is where real flares live.

**But there is a bound, and it is exact: you can work out your own.** At the crossing the two
sides take the two constants the method relaxes *between*. The side it still owns sheds the
corner's loading onto its tangent cone's at once, $\Lambda_c = \tan\delta_2\,(\mathrm{d}C_N/\mathrm{d}\alpha)_{\mathrm{tc}}$.
The reduced side holds the corner's, $\Lambda_2 = (\lambda_2/\lambda_1)\,\Lambda_1$. Along a conical flare both are constant, so eq. 19's
$C_{N\alpha} = (2\pi/A_{\mathrm{ref}}) \int \Lambda r\,\mathrm{d}x$ integrates a constant and the whole step is

$$
\begin{aligned}
\Delta C_{N\alpha} &= \frac{2\pi}{A_{\mathrm{ref}}}\,(\Lambda_2 - \Lambda_c) \\
&\quad \cdot \tfrac12 (r_{\mathrm{fore}} + r_{\mathrm{aft}}) \cdot L
\end{aligned}
$$

for a flare of length $L$ between those radii. `flare_reduction_turns_rad` returns $\Lambda_2 - \Lambda_c$ beside
the turns, as `crossing_loading_gap_per_rad`. On the tests' rocket's body at Mach 5 that gap is
6.116195e-4 per radian. The formula reproduces the measured step to a part in 1e5 at every
flare length tried, 0.3, 1, 2 and 5 m (16 ft). So the four rows above are an illustration of that formula,
not the claim. The claim is the formula, and it holds for any conical flare.

The worst of the whole-rocket rows is a 64th of the switch it replaced in the force, and a 227th in
the center of pressure. The step in that row is at Mach 4.95, and the switch was measured at Mach 3. So that
compares sizes, not the same flight condition. The body-alone numbers above are not that small.

**And the same pole is crossed in the Mach number.** At a fixed flare angle the corner's crossing
sweeps past it as the speed changes. The [table](#bodies-faster-than-sound)'s rows are 0.05 Mach
apart, so a flight reads it as a step between two neighboring rows. On the short-shouldered body
above with a 1° flare, the rows from Mach 2.90 to 2.95 step **−2.77%** in the normal force and **0.14 calibers** in the
center of pressure. The
neighboring rows move by a fifth of that or less. Before
[M1.8e19: the near-flat flare](../decisions-and-roadmap.md#m1-8e19) those lower rows were refused,
so the table began above them and the [join](#bodies-faster-than-sound) covered the pole. The pole
is now inside the table. That is the milestone's trade.
Two switches in shape were removed, and one pole was exposed in both shape and speed. On a body
whose reduced rows sit at the bottom of its table, what is given up is a continuous join. What is
bought is that an arbitrarily small change of shape no longer moves the whole body between two
models.

It is not a new question, though. It is the loading through a tangent-cone crossing, which is
[what a crossing costs](#what-a-crossing-is-and-what-it-costs) inside a segment. It is open as [issue #108: the loading through a
crossing](https://github.com/nrdptel/fusionspace-eridanus/issues/108). This part of it, at Mach
2.90 to 2.95, is inside the [operating envelope](../VALIDATION.md#operating-envelope)'s extended
band. So it is part of [M1.14h: the extended band](../decisions-and-roadmap.md#m1-14h).
Only #108's part above Mach 4 is deferred ([ADR-143][adr-143]).
The region's other edge, the balance, has no step at all. There $\eta$ is zero, so the exponential
form and the generalized method are the same reading, and the two branches meet.

**What it leaves out.**

- **A cylinder's and a boattail's reduced elements are still refused.** That part and those behind
  it then hold the shares they had at the nearest speed the march reached them. Not because a flare relaxes toward something and they do not. **A reduced
  element does not relax at all**, on a flare exactly as on a cylinder. It holds the pressure and
  the loading behind its corner for its whole length. What differs is what it is read against. A
  widening element's $p_c$ and $\Lambda_c$ are a real cone's at the flow's own Mach number. So the
  two readings either side of the region are two readings of one picture, and they meet at the
  balance. A cylinder's $\Lambda_c$ is identically zero and its $p_c$ is the free stream's, so
  there is no cone there to meet. A boattail's is footnote 8's constant (a stand-in, not a
  solution of that element's own flow). Nothing here
  measures what that would be worth, so the refusal stands: [issue #123: a cylinder's or a
  boattail's reduced element](https://github.com/nrdptel/fusionspace-eridanus/issues/123). How near is it? An
  ogive nose on a tube marches every row from Mach 1.2 to Mach 5 with nothing reduced. The nose is
  0.25 m (0.82 ft) on a 27 mm (1.1 in) radius. The tubes are 0.7 m (2.3 ft), 3 m (9.8 ft) and 6 m
  (20 ft). So it is not something a plain rocket walks into.
  What does hit it is TN D-4865's own Newtonian start on the Arcas Robin's nose from
  Mach 3.96. That is a reason HPR Sim does not use that start
  ([The two starts](#the-two-starts)).
- **The generalized method is the older, rougher one.** Reading an element with it is a real
  choice, not a formality, and TN 3527 does not say it is what it would have done. What is checked
  is that the choice joins the second-order reading continuously at the balance and makes the
  reading smooth in the flare's angle. Whether it is closer to a measured flare is not checked. No
  measured flare in this band exists.
- **Below about a millionth of a radian the flare is not drawn at all.** Corners turning by less
  than that are merged into the element ahead of them, because two tangents that nearly coincide
  meet at an ill-conditioned point. That covers every flare shallower than about 0.00006°, which
  at the bottom of the table's range swallows both turns. At Mach 1.2 the crossing is 0.00000023°
  and the balance 0.00000018°. So there is no corner there to reduce and nothing the reading could
  switch on.
- **Only the flare's own element was measured.** The two turns are solved for a corner behind a
  body. Where a body has several corners that could be reduced at once, nothing here says how their
  readings combine. Nor does anything here say whether the generalized reading or the slender-body
  fallback it replaced was the nearer of the two to the air. What is claimed is that one of them
  moves smoothly with the shape and the other jumps.
- **There is no rule of thumb for "is my flare one of these?".** The region belongs to the corner,
  so the only way to ask is to run the model. Call
  [`ShockExpansionBody::aft_flow`](https://hpr.fusionspace.co/api/hpr_aero/shock_expansion/struct.ShockExpansionBody.html#method.aft_flow)
  on the body ahead of the flare, at the Mach number you care about, then
  [`flare_reduction_turns_rad`](https://hpr.fusionspace.co/api/hpr_aero/shock_expansion/fn.flare_reduction_turns_rad.html)
  on what it returns.


#### A step in radius

**In short:** a **step** is a joint where one part's radius does not match the next one's, so the rocket's outline jumps rather than bending. Examples are a 54 mm (2.1 in) tube butted straight onto a 75 mm (3.0 in) one, and a coupler standing proud of the airframe. The [shock-expansion method](#bodies-faster-than-sound) marches past the joint as if it were flush, and the step adds a share of its own there. **Nothing measures a bare step's normal force faster than sound,** so that share is a judgment, and a flight with a step warns of it ([issue #87](https://github.com/nrdptel/fusionspace-eridanus/issues/87)).

**The march.** The joint is drawn out into a short cone, away from the axis and back. As that cone shrinks to no length, the march turns the flow away and then back by the same angle, at the same radius. The pressure, its gradient and the loading all return to what they were (test `a_step_is_the_limit_of_a_drawn_out_joint`). So the tube behind a step carries the same loading as before, on its own radius. That is HPR Sim's reading, not the report's. Every turn of this march is without loss, while TN 3527 (Appendix B, p. 26) wants a shock where a body has a sharp concave corner. That shock's loss is left out.

**A step down** is a [boattail](#the-body-faster-than-sound-in-a-flight) of no length. HPR Sim already reads a boattail steeper than 16° at that angle, since the flow leaves its wall. A step down takes the same reading: Washington and Pettis's increment for a 16° boattail between the same two radii, at the joint. So a chamfer drawn steeper and steeper closes on the step's reading (test `a_steepening_boattail_becomes_a_step`). Their boattails ran from 4° to 9.5°, so 16° already stretches the correlation. A small step stretches it further: at Mach 3, one of less than 27% of the radius reads the held end of their curve.

**A step up** adds slender-body theory's $(2/A_{\mathrm{ref}})\,\Delta A$ at the joint, as every step does below Mach 1.2. A step up in a boattail's wake adds only what rises out of the wake, as [a lip does](#a-lip-in-a-boattails-wake), however long the tube behind it.

*A worked example.* The tests' straight rocket is 54 mm (2.1 in) across. Its last tube steps down by 1 mm (0.039 in) of radius, from 27 mm (1.1 in) to 26 mm (1.0 in). The area it loses is $1 - (26/27)^2 = 0.0727$ of the body's. Slender-body theory would take off $2 \times 0.0727 = 0.145$ per radian. At Mach 3 the 16° reading takes off 0.034 per radian.

**How far off it may be.** The real share should lie between nothing, as if the separated flow filled the step, and slender-body theory's. The table sizes both at Mach 3 and no angle of attack, on that rocket. Each row steps by 1 mm (0.039 in) of radius. *Aft* means HPR Sim's center of pressure is behind the real one, so the margin reads high.

| the step | center of pressure's error, calibers, if its real share is nothing | center of pressure's error, calibers, if it is slender-body theory's |
|---|--:|--:|
| down, at the nose's joint | 0.041 aft | 0.135 forward |
| down, at the last joint, behind the center of pressure | 0.003 forward | 0.009 aft |
| up, at the nose's joint | 0.175 forward | 0 |
| up, at the last joint | 0.011 aft | 0 |

The error grows with the step, and with its distance from the center of pressure. The worst place on that rocket is its base: there, each millimeter of a step up whose real share is nothing reads the center of pressure 0.09 calibers too far aft. Smaller fins hold it less: with fins half the size the same millimeter is worth 0.35. `a_step_reads_between_nothing_and_potential_flow` pins the table and both bounds.

**The nearest measurement** is a notch, not a step. NASA TN D-916 ([J61] pp. 6, 10, 11) cut one into a blunt-nosed cylinder at Mach 3.10. It steps down at 45° to 0.47 of the area, then flares back out at 5.57°. The test doesn't separate the step from the flare, so it doesn't check either.

**What this replaced.** Until [M1.14d](../decisions-and-roadmap.md#m1-14d) a step took the whole body off the method, whatever its size past a few hundredths of a nanometer. [M1.8e15](../decisions-and-roadmap.md#m1-8e15) measured that at −8.65% of the normal force and 1.03 calibers of center of pressure, and [ADR-049][adr-049] kept it. [ADR-489][adr-489] sets out what changed.

**What it leaves out.** A forward-facing step at supersonic speed stands a detached shock, with a pocket of separated flow ahead of it. Nothing here models either. If you can draw the joint as a short transition rather than a butt joint, do: HPR Sim then reads the shape you built. Its own `radius_step` warning ([the design model's checks](design.md#checks)) tells you a design has one.

#### A steep pointed tip

**In short:** the march starts from the flow on the tip's cone, and that flow must be faster than sound. The cone where it falls to Mach 1 is the *sonic angle*. It grows with speed: 25.3° at Mach 1.5, 36.6° at Mach 2 and 46.4° at Mach 3. HPR Sim reads a tip at its own angle up to 2° short of that. It reads a steeper tip as a cone 2° short of it.

> **How far to trust it.** Four wind-tunnel bodies with tips of 33° and 40° check it, each at Mach 1.46 and 1.96. Fitted over the tunnel's angles, body lift included, the slope reads 20% low to 25% high and the center of pressure 0.41 calibers forward to 0.56 aft of the tunnel's. Fitted that way, the body's push toward unstable reads low on five of the eight runs, the side that flatters. Nothing checks a steep tip past Mach 2.

**The rule.** The nose ahead of where its wall falls to the limiting angle carries that cone's slope on its own area. The march starts there, with that cone's flow. It is what a flare past its corner's limit already does ([A flare through the method](#a-flare-through-the-method)). The reading is continuous in the tip's angle and in the speed.

**Why 2°.** Cones alone set it, not bodies. From 1.6° to 5° short of the sonic angle, measured slopes sit within 5% of the theory the tables hold. Closer in they scatter, from 9% above it to 26% below, and all four within 0.7° read low ([the near-sonic note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/steep-cone-near-sonic.md)). The march also needs the room: at the sonic angle itself its loading on the tube behind goes to nothing.

**What the tip alone is worth.** Twenty-six wind-tunnel readings are of cones with no body behind them, near the sonic angle or past it ([the near-sonic note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/steep-cone-near-sonic.md) names the reports). Within 2.5° of that angle the rule reads the slope 5% low to 46% high. Past it, a cone loses up to half its slope, and the rule reads 2% to 113% high (test `a_steep_tip_reads_high_against_measured_cones`). High at the nose is the side that doesn't flatter. But a tube behind the cone makes up much of that loss, and the nose and tube together mostly read low, as the bodies below show. A flight within 2.5° of its tip's sonic angle, or past it, warns of it ([issue #2140](https://github.com/nrdptel/fusionspace-eridanus/issues/2140)).

**How it was checked.** Two reports measured cones on cylinders: NASA CR-413 ([H66]) eight bodies, and ARC CP 507 ([Hu59]) two. That is twenty runs with tips of 10° to 40°; the table holds the eight past 30°. The tube's length is in calibers. The slope is per radian on the tube's area, where the angle of attack vanishes. The center of pressure is in calibers behind the shoulder, where the cone meets the tube. *Read at* is the cone HPR Sim read the tip as, its half-angle. The last two columns are the error in the body's moment about a point 8 calibers behind the shoulder, a typical center of gravity. That moment is what the fins have to outweigh, so **minus flatters**:

| Tip | Tube (calibers) | Mach | Read at | Slope, tunnel (per rad) | Slope, HPR Sim (per rad) | CP, tunnel (calibers) | CP, HPR Sim (calibers) | Moment, HPR Sim | Moment, slender-body theory |
| --: | --: | --: | --: | --: | --: | --: | --: | --: | --: |
| 33° | 2.5 | 1.46 | 22.1° | 2.78 | 2.36 | 0.48 | 0.09 | −10.6% | −21.0% |
| 33° | 5 | 1.46 | 22.1° | 2.40 | 2.52 | 0.08 | 0.30 | +2.0% | −13.2% |
| 33° | 2.5 | 1.96 | 33.0° | 3.02 | 2.27 | 0.54 | 0.25 | −21.7% | −26.6% |
| 33° | 5 | 1.96 | 33.0° | 2.88 | 2.56 | 0.40 | 0.62 | −13.5% | −24.5% |
| 40° | 2.5 | 1.46 | 22.1° | 2.75 | 2.36 | 0.58 | 0.13 | −8.9% | −19.7% |
| 40° | 5 | 1.46 | 22.1° | 2.25 | 2.52 | −0.01 | 0.34 | +6.9% | −9.2% |
| 40° | 2.5 | 1.96 | 33.9° | 2.62 | 2.13 | 0.72 | 0.26 | −13.7% | −14.2% |
| 40° | 5 | 1.96 | 33.9° | 2.46 | 2.39 | 0.57 | 0.62 | −3.4% | −10.3% |

The table's readings are at no angle of attack. There HPR Sim's moment is closer to the tunnel's than slender-body theory's on all twenty runs. That theory reads low on every one, by 9% to 34%, and HPR Sim reads 22% low to 10% high.

**Like for like** is a fairer test. Twelve runs have a tube of five calibers or a little more, the long ones below. Eight have one half as long. The measured slopes are straight lines over a few degrees, so they hold some crossflow lift. Fit HPR Sim over the same angles, with the [body lift](#body-lift) a flight adds, and its moment rises by 3 to 11 points:

| tube | runs | runs the moment reads low on | moment, HPR Sim | center of pressure, HPR Sim | runs closer than slender-body theory with the same body lift |
|---|--:|--:|--:|---|--:|
| the long ones | 12 | 2 | −5.9% to +15.9% | 0.23 to 0.67 calibers aft | 8 |
| the short one | 8 | 6 | −17.2% to +4.7% | 0.41 calibers forward to 0.12 aft | 8 |

So behind the long tubes the center of pressure sits aft of the tunnel's on all twelve runs. Aft is the side that flatters, and a flight past Mach 1.4 warns of it. Behind the short tube the largest miss is a 33° tip's at Mach 1.96, 17% low. HPR Sim reads that tip at its own angle there. So the miss is the march's own behind a cone, not the steep tip's rule. Finding what it misses is the next piece of work ([issue #2139](https://github.com/nrdptel/fusionspace-eridanus/issues/2139)).

At Mach 1.46 the shock stands off a 33° or a 40° tip, which no method here computes, and 13% of the reading there is still slender-body theory's.

The rows, on both bases, are in
[`validation/fixtures/aero/cone-cylinders.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/cone-cylinders.json), written by `cargo xtask aero`.

### Blunt tips

What this covers: the body faster than sound when the nose's tip is blunt or vertical. Examples are power-series noses with $n$ below 1, Haack series (the von Kármán and L-V Haack) and elliptical noses. Their profile leaves the tip at 90°.

> **How far to trust it.** The cap comes from a NASA method
> checked only on spherical caps. On that report's own sphere-cone, compared as its tunnel measured
> it (at the plotted angles, body lift included), HPR Sim reads −1.2% to +32.1%. It is close through Mach 2.3 and high from Mach 2.96. On the Arcas Robin's
> power-series nose the cap is an extrapolation. There, like for like, the body reads +40.2% at Mach 1.5, +13.7% to +25.9% from Mach 1.8 to 2.96, and within 5% past Mach 3. A nose that is
> nearly a cone but for a vanishing tip carries a bias nothing here measures
> ([issue #101](https://github.com/nrdptel/fusionspace-eridanus/issues/101), below). No measured flight
> checks this where it applies.

A flight past Mach 1.2, where the method starts to take over, with such a tip
warns of [#681](https://github.com/nrdptel/fusionspace-eridanus/issues/681), that the margin may read high
or low ([the stability warnings](../VALIDATION.md#the-stability-warnings)).

Against the smooth secant ogive fitted to the same nose the body reads lower at every Mach number. It is closer to the tunnel at nine of the eleven rows, by 0.7 to 5.8 points. Past Mach 4 it crosses into under-prediction and lands 0.6 to 1.5 points further out.

**Why a cap.** The [shock-expansion method](#bodies-faster-than-sound) replaces the nose by
straight *elements*, short cones and frustums each tangent to the profile. It starts at a pointed tip, where the air flows as it does over a cone. A vertical tip has no such cone: the
shock stands off the nose, and the air just behind it is slower than sound. Jackson, Sawyer and
Smith ([J68]) handled blunt noses by giving the tip's *cap* [Newtonian](../glossary.md#newtonian-theory) pressures. They handed over to the method where the flow behind the cap is fast again, the
*handover*. HPR Sim does the same.

**The cap.** Newtonian theory takes the pressure from the angle $\delta$ between the surface and the
wind: $C_p = C_{p,\mathrm{max}} \sin^2\delta$ ([J68] eq. 1, p. 5). $C_{p,\mathrm{max}}$ is the pressure coefficient at the
*stagnation point*, the tip, where the air comes to rest behind a normal shock. It follows from the *pitot pressure* a probe would read there, the Rayleigh pitot formula ([R1135] eq. 100). At a small angle of
attack the windward side meets the wind a little more steeply. So the cap carries $C_{p,\mathrm{max}} \sin\delta\cos\delta$ of loading in the method's terms. A hemisphere then carries its Newtonian drag turned into the body's axes, $C_{p,\mathrm{max}}/2$, as it must (test `a_hemisphere_carries_its_drag_turned`).

**The handover.** The method takes over where the surface's slope falls to the largest angle a
wedge can turn the flow through with its shock attached. That angle is 12.1° at Mach 1.5 and 22.97° at Mach 2 ([R1135] eqs. 138 and 168). The report chose this point "simply because it gave the best
agreement with the available data in the low supersonic-speed range" ([J68] p. 5). HPR Sim caps the
handover at 24°, which the wedge's angle passes at Mach 2.06. The cap is there because the method needs the normal-force slope of a cone tangent to the body. TN 3527's chart of that slope stopped at 24°
([SD56] Fig. 2). Those slopes now reach 47.5° ([ADR-042][adr-042], [ADR-489][adr-489]) and the cap has not followed,
because the method's march does not carry it that far.
[What the cap is worth](#what-the-cap-is-worth) measures what moving it would buy and what it
would cost.

**How much of the nose the cap covers** depends strongly on speed. Where it ends, as a share of
the nose's length and of its base radius:

| nose | Mach 1.25 | Mach 1.5 | Mach 2 | Mach 3 |
|---|--:|--:|--:|--:|
| arcas robin, the committed nose | 59.1% / 0.72 | 5.8% / 0.16 | 0.9% / 0.05 | 0.8% / 0.05 |
| von Karman, five calibers | 47.8% / 0.69 | 4.1% / 0.12 | 0.3% / 0.02 | 0.2% / 0.01 |
| power series n = 0.5, five calibers | 29.2% / 0.54 | 5.4% / 0.23 | 1.4% / 0.12 | 1.3% / 0.11 |
| elliptical, two calibers | 65.3% / 0.94 | 34.9% / 0.76 | 13.9% / 0.51 | 12.8% / 0.49 |
| TN D-4865's sphere-cone (model 1) | 7.9% / 0.34 | 7.8% / 0.34 | 6.0% / 0.32 | 5.9% / 0.32 |

Near the join's start a slender nose leans on Newtonian pressures over far more of itself than anything the report checked. By Mach 2 the cap is a percent or so of the nose, less than the
report's own. The join's weight rises from 0 at its start to 1 over the next 0.3 Mach,
which damps that. But read a vertical tip's numbers between the join's ends as the blend they are.

A power-series nose meets its base at a slope of $n/(2f)$, with $f$ its length over its diameter. Where that slope is steeper than the handover's angle, the wall never falls to it, and the cap covers the whole nose. The handover is then in the corner at the nose's base, onto whatever is behind it. For $n = 0.5$ that is below Mach 1.23 at 3 diameters long and below 1.49 at 1.2 diameters; the Arcas Robin's nose, below 1.22. A nose shorter than $n/0.89$
diameters (0.56 for $n = 0.5$) is steeper than the handover's 24° ceiling at its base, so its cap covers it at every speed. Nothing measures such a nose, and a flight with one warns of it past Mach 1.2 ([issue #121](https://github.com/nrdptel/fusionspace-eridanus/issues/121)). Set against slender-body theory, noses of $n = 0.5$ from 25° to 60° steep at the base move the tests' rocket's center of pressure by up to 0.8 calibers either way from Mach 1.5 to 3.5. With fins half the size that is up to 1 forward and 2 aft, and the steeper the nose the farther aft (`a_steep_blunt_nose_against_slender_body_theory`). Haack and elliptical noses end level, so the cap always ends on them.

**A blunt nose can be more than one shape, and the cap may end on any of them.** Since
[M1.8e18](../decisions-and-roadmap.md#m1-8e18), a nose that *starts with a sphere* carries on through the curved, widening shapes behind that sphere. HPR Sim looks for the handover along all
of them rather than in the sphere alone. TN D-4865's own model 2 needs it. Its nose is a sphere blended into a 2.75° cone by a second arc. The sphere is still at 38.3° where the arc takes over, steeper than the handover's 24° limit at any speed. So the handover always falls on the arc
([What a marched flare is worth](#what-a-marched-flare-is-worth)).

Everything else reads exactly as it did before, on purpose. A *pointed* nose is one shape however
many curved shapes follow it, so a curved transition behind one is still the afterbody. And the search stops at the first shape that is straight or narrows. A nose steeper than the handover all the way to a cylinder or a boattail is the case in the paragraph above: the cap ends at the joint, and the flow turns the corner there. A part behind the nose may be steeper than the handover. Then the flow turns up onto it from the nose's base, starting at the handover's angle rather than the nose's own steeper wall. Where it can't turn that far, the part behind [holds its share](#the-body-faster-than-sound-in-a-flight). The report's own sphere-cone is one below Mach 1.48: its cone is as steep as the end of its sphere, and the march reaches it from about Mach 1.31.

**Behind the handover.** HPR Sim starts the method there as it starts at a pointed tip. The flow is on the *tangent cone*, the cone that touches the body at the handover. The report starts it
from the Newtonian pressure instead. What that choice is worth is set out in
[The two starts](#the-two-starts), after the checks below.

*A worked example.* The report's sphere-cone at Mach 1.5: a nose radius of 0.175 base diameters
on an 11.5° cone. The pitot pressure is 3.413 times the free stream's, so

$$
\begin{aligned}
C_{p,\mathrm{max}} &= \frac{2.413}{\gamma M^2/2} = \frac{2.413}{0.7 \times 1.5^2} \\
&= 1.532.
\end{aligned}
$$

The wedge's largest angle is 12.11°, reached on the sphere
$0.175\,(1 - \sin 12.11^\circ) = 0.138$ diameters behind the tip. On a sphere, with $\theta$ the angle from the
tip, the loading $C_{p,\mathrm{max}} \sin\delta\cos\delta$ integrates over the cap to $C_{p,\mathrm{max}} \sin^4\theta/2$ on the sphere's own cross-section. To $\theta = 90^\circ - 12.11^\circ$ that is 0.700, and 0.086 on the base (times
$0.35^2$). The cone behind it, marched from the flow on a 12.11° cone, carries the other 1.595 of
HPR Sim's 1.681.

**How it was checked.** HPR Sim is checked against the report's own model 1, measured at Mach 1.50 to 4.63. Its points are read from [J68] Fig. 8(a), p. 101, by pixel analysis of the scan, to about ±0.003. The plotting itself is good to about ±0.01. The comparison is made as [ADR-036][adr-036] compares the Arcas Robin. HPR Sim's $C_N$ is taken at the plotted 0° to 12°, with the method's slope including [body lift](#body-lift). The body lift is Jorgensen's, for a body of fineness 1.75, shorter than his Fig. 4 covers. The fit is a straight line, as for the measured $C_N$ and $C_m$ and for the report's own method. Slopes are per radian on the base; the center of pressure is in base diameters from the tip:

| Mach | $C_{N\alpha}$ measured, per rad | the report's method, per rad | vs measured | HPR Sim, per rad | vs measured | CP measured, diameters | HPR Sim CP, diameters |
|--:|--:|--:|--:|--:|--:|--:|--:|
| 1.5 | 1.908 | 1.844 | −3.3% | 1.885 | −1.2% | 1.00 | 1.03 |
| 1.9 | 1.926 | 1.964 | +2.0% | 1.926 | +0.0% | 1.03 | 1.02 |
| 2.3 | 1.833 | 1.989 | +8.5% | 1.971 | +7.5% | 1.03 | 1.02 |
| 2.96 | 1.786 | 1.878 | +5.2% | 2.009 | +12.5% | 1.06 | 1.02 |
| 3.95 | 1.618 | 1.800 | +11.3% | 2.099 | +29.7% | 1.05 | 1.03 |
| 4.63 | 1.550 | 1.762 | +13.6% | 2.048 | +32.1% | 1.09 | 1.03 |

Past Mach 2.3 HPR Sim reads high twice over. At Mach 3.95 and 4.63 its slope at $\alpha \to 0$ is 13% to 21% above the measured one. There its body lift lifts its fitted slope 25% to 27% above that, where
the measured curve rises only 9% to 16% above its own. The slopes at $\alpha \to 0$ follow, beside it and not judged. The measured one is fitted with a curve two ways, as the decision record on comparing
with a wind tunnel, [ADR-036][adr-036], asks:

| Mach | measured, $\alpha\lvert\alpha\rvert$ fit, per rad | measured, $\alpha^3$ fit, per rad | HPR Sim, per rad | HPR Sim from the report's start, per rad |
|--:|--:|--:|--:|--:|
| 1.5 | 1.741 | 1.810 | 1.681 | 3.392 |
| 1.9 | 1.979 | 1.952 | 1.711 | 1.960 |
| 2.3 | 1.657 | 1.717 | 1.713 | 1.792 |
| 2.96 | 1.646 | 1.684 | 1.702 | 1.700 |
| 3.95 | 1.433 | 1.484 | 1.678 | 1.625 |
| 4.63 | 1.339 | 1.419 | 1.613 | 1.484 |

The Arcas Robin's committed design follows: its power-series nose, cylinder and boattail with the lip left off, to show the cap's own effect. The lip itself carries next to nothing ([A lip in a boattail's wake](#a-lip-in-a-boattails-wake)). The readings run through a flight's path and are fitted at the tunnel's plotted angles as [Checking the shock-expansion method](#checking-the-shock-expansion-method) fits them. They sit beside the secant ogive fitted to the same nose:

| model | Mach | measured, per rad | committed nose, per rad | vs measured | fitted ogive, per rad | vs measured | cap to radius ratio $r/R$ |
|---|--:|--:|--:|--:|--:|--:|--:|
| short | 1.5 | 2.192 | 3.073 | +40.2% | 3.090 | +41.0% | 0.163 |
| short | 1.8 | 2.613 | 3.289 | +25.9% | 3.312 | +26.8% | 0.070 |
| short | 2.3 | 3.078 | 3.597 | +16.9% | 3.651 | +18.6% | 0.045 |
| short | 2.96 | 3.284 | 3.837 | +16.8% | 3.936 | +19.8% | 0.045 |
| short | 3.96 | 3.884 | 3.944 | +1.5% | 4.168 | +7.3% | 0.045 |
| short | 4.63 | 4.149 | 3.948 | −4.8% | 4.288 | +3.4% | 0.045 |
| long | 1.8 | 3.159 | 3.769 | +19.3% | 3.792 | +20.0% | 0.070 |
| long | 2.3 | 3.525 | 4.070 | +15.4% | 4.124 | +17.0% | 0.045 |
| long | 2.96 | 3.868 | 4.398 | +13.7% | 4.497 | +16.3% | 0.045 |
| long | 3.96 | 4.455 | 4.426 | −0.7% | 4.655 | +4.5% | 0.045 |
| long | 4.63 | 4.615 | 4.424 | −4.1% | 4.777 | +3.5% | 0.045 |

The rows are in
[`validation/fixtures/aero/blunt-tips.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/blunt-tips.json),
written by `cargo xtask aero`; the readings in
[`tn-d-4865-sphere-cone.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/tn-d-4865-sphere-cone.json).
A test holds these tables to the fixture, cell by cell. The committed nose reads within 3.8
points of the fitted ogive up to Mach 2.96 and 5.1 to 8.2 points below it past Mach 3. Below it is not always closer: past Mach 4 its error changes sign. So at Mach 4.63 it reads −4.8% where the
ogive reads +3.4%, 1.5 points further from the tunnel. Below Mach 3 both read high, most at Mach 1.5, for
the reasons in [Checking the shock-expansion method](#checking-the-shock-expansion-method).

#### What the cap is worth

A nose with a blunt or vertical tip flies Newtonian pressures over the tip. It hands the rest of the body to the shock-expansion method where the surface's slope falls far enough, the *handover*
([Blunt tips](#blunt-tips) above). That handover is never steeper than a *cap*, 24°. Nothing here changes what a
rocket flies: the cap is where it was, and no committed number moved.

The cap could move because the cone slopes the method reads now reach 30° ([ADR-042][adr-042]),
and 47.5° for a pointed tip alone, where they once stopped at 24°. Moving it would follow the report's own rule further. The wedge's largest deflection passes 24° at Mach 2.06 and 30° at Mach 2.52. So a 30° cap keeps TN D-4865's
([J68]'s) rule over that whole band, where 24° cuts it short from Mach 2.06 up. Where a cap binds at
all, going all the way to 30° reads nearer the report's own sphere-cone at every row. Not every step along the way reads nearer, though. And on the Arcas Robin's committed nose it breaks *the march* above Mach 4. The march steps the method element by element down the body from the handover. HPR Sim keeps 24° until that is settled ([ADR-043][adr-043]). The cap is a parameter of the method rather than a
constant to argue over
([`with_handover_cap_rad`](../api/hpr_aero/shock_expansion/struct.ShockExpansionBody.html#method.with_handover_cap_rad)).

Each cap starts to bind at its own speed (Mach 2.06, 2.19, 2.34 and 2.52), and below that it costs nothing. The fit is the one in [How it was checked](#blunt-tips). It uses HPR Sim's $C_N$ at the tunnel's plotted angles of attack, 0° to 12°, body lift included, fitted with a straight line. HPR Sim's error against TN D-4865's sphere-cone under four caps:

| Mach | error with a 24° cap, as flown | with 26° | with 28° | with 30° |
|--:|--:|--:|--:|--:|
| 1.5 | −1.2% | −1.2% | −1.2% | −1.2% |
| 1.9 | +0.0% | +0.0% | +0.0% | +0.0% |
| 2.3 | +7.5% | +7.3% | +7.1% | +7.1% |
| 2.96 | +12.5% | +12.2% | +11.9% | +11.5% |
| 3.95 | +29.7% | +28.9% | +28.3% | +28.0% |
| 4.63 | +32.1% | +31.2% | +30.9% | +31.3% |

Below Mach 2.06 no cap binds, which is why the first two rows are one reading four times. At Mach 2.3 only 24° and 26° bind, so the last two columns agree. Read the first two binding rows with care for another reason. The cone slopes are tabulated from Mach 3 up and held at that row below it ([Bodies faster than sound](#bodies-faster-than-sound)). So at Mach 2.3 and 2.96 a steeper
cap's gain is read off a slope that is not itself a function of Mach there. Where a cap does bind, the
whole step from 24° to 30° reads nearer the tunnel by 0.4 to 1.7 points, most at Mach 3.95. The
one place a steeper cap reads further out is the last step at Mach 4.63, where 28° reads +30.9%
and 30° +31.3%.

Now the cost, told by two counts. A *reduced* element is one where the method's
exponential law would run the wrong way. The pressure behind the corner then heads away from the tangent cone's instead of toward it, $\eta < 0$ in [the method's own terms](#bodies-faster-than-sound)
([SD56] p. 13). So HPR Sim holds the pressure along it instead,
[issue #81](https://github.com/nrdptel/fusionspace-eridanus/issues/81)'s open question. A *crossing* is the rarer and worse thing. It is the marched surface pressure passing through its own tangent cone's, either
way, within one part of the body. Where a nose meets a cylinder, a boattail or a flare the cone's own pressure steps. That is not the same thing and is not counted. Both counts are per march, not
per element.
[What a crossing is, and what it costs](#what-a-crossing-is-and-what-it-costs) says how they
differ and how far either one can be trusted
([`tangent_cone_crossings`](../api/hpr_aero/shock_expansion/struct.ShockExpansionBody.html#method.tangent_cone_crossings)).
Here are two of the four caps on the Arcas Robin's committed power-series nose and the short
model's cylinder, nothing aft. The values are $C_{N\alpha}$ per radian on its cross-section at $\alpha \to 0$, read with the flown 10 elements per curve and with 160:

| Mach | 24° cap, 10 elements, per rad | 24°, 160, per rad | 30°, 10 elements, per rad | 30°, 160, per rad |
|--:|--:|---|---|---|
| 1.5 | 2.531 | 2.532 | 2.531 | 2.532 |
| 1.8 | 2.697 | 2.702 | 2.697 | 2.702 |
| 2.3 | 2.873 | 2.881 | 2.851 | 2.862 |
| 2.96 | 3.021 | 3.029 | 2.943 | 2.955 |
| 3.5 | 3.071 | 3.079 | 2.953 | 2.964 |
| 3.96 | 3.073 | 3.080 (1 of 160 reduced) | 2.919 | 2.927 (1 of 160 reduced) |
| 4.63 | 3.030 | 3.034 (2 of 160 reduced) | 3.047 (5 of 10 reduced, 2 crossings) | 3.260 (109 of 160 reduced, 2 crossings) |
| 5 | 2.980 | 2.984 (2 of 160 reduced) | 3.400 (9 of 10 reduced, 1 crossing) | 3.454 (145 of 160 reduced, 1 crossing) |

Through Mach 3.96, cutting the nose into sixteen times as many elements moves the answer by under 0.01 per radian under the flown cap. Under the 30° cap it moves by under 0.02. Both bounds are taken from the fixture's six-decimal figures and rounded up. So the answer is the model's, not the mesh's. Above Mach 3.96 the 30° cap's march crosses its tangent cone, twice at Mach 4.63 and once at Mach 5. It reduces most of the nose too: 5 of 10 elements at Mach 4.63 and 9 of 10 at Mach 5. The 10-element counts are what HPR Sim would fly; at 160 they are 109 and 145. The answer follows the element count instead, and not even in order. It is 3.05 at 10 elements, 2.93 at the 40 the fixture also holds, and 3.26 at 160. That is a spread of 0.33 per radian, 11%, where the flown cap moves by 0.1%. The crossing is the cause and the
reductions travel with it, which the next section takes apart.

##### What a crossing is, and what it costs

Here $p_2$ is the surface pressure just behind a corner and $p_c$ its tangent cone's. $\Lambda$ is the lift per unit length (the *loading*) and $\Lambda_c$ the tangent cone's. All are as
[the method's equations](#bodies-faster-than-sound) define them.

The steeper cap starts the march from a steeper cone at a higher pressure. From there the tangent cone's own pressure falls away faster than the marched pressure does as the nose flattens.
So the surface pressure catches its tangent cone's and passes through it. At Mach 4.63 under the 30° cap, that is about a tenth of the way back. The surface pressure stays above the cone's until the nose flattens enough for the
cone to catch up again. That is two crossings: one out, one back.  

Why that hurts has nothing to do with $\eta < 0$. Write the exponent in $e^{-\eta}$ as $\eta = k\,(x - x_2)$,
so that

$$
k = \frac{(\partial p/\partial s)_2}{(p_c - p_2)\cos\delta_2}
$$

is a relaxation rate per meter: the gradient just
behind the corner divided by how far the pressure has to go. A crossing closes that gap while the
gradient carries on, so $k$ has a **pole**: it runs to infinity. The pressure itself doesn't mind,
because $k\,(p_c - p)\cos\delta_2$ is only the gradient again, and that stays finite. The *loading* does
mind, because it relaxes toward $\Lambda_c$ at the same $k$ ([SD56] eq. 19). Its own gap is set by something else entirely.

Follow that gap through the Mach 4.63 march under the 30° cap. Between the two crossings nearly
every element is reduced, so its loading is held where it was and never relaxes. By the second crossing $\Lambda$ stands about a quarter *above* $\Lambda_c$. The element at that second crossing is back inside the method. How much of that quarter it sheds in its own length is whatever
$1 - e^{-\eta}$ happens to be for the step the mesh gave it. On the 40-element march it sheds 98% of
the gap in one step; on the 160-element march, 12%. That is the answer moving with the mesh, in one
number (test `a_crossing_is_a_pole_in_the_rate_the_march_relaxes_at`).

The counts say the same thing over the whole sweep. Of its thirty-two readings (four caps at eight
Mach numbers on this one nose), twenty-seven never cross and five do:

| | readings | most the answer moves over 10 → 160 elements |
|---|--:|---|
| no crossing | 27 | 0.012 per radian |
| a crossing | 5 | at least 0.035, up to 0.69 |

No overlap, and nearly three times (2.9×) between the two groups. The five are the 30° and 28° caps at Mach
4.63 and 5, and the 26° cap at Mach 5 (fixture
[`blunt-tips.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/blunt-tips.json),
test `over_the_sweeps_meshes_a_crossing_separates_the_readings_that_move`).

**A crossing is a flag, not a verdict, and it has to be read carefully.** Three limits, all
measured:

- *A crossing does not prove an answer never settles.* 28° at Mach 5 crosses at every mesh, and
  its 0.69 spread is all in the coarse end. From 60 elements to 640 it holds to 0.005 per radian,
  tighter than the worst reading in the sweep that never crosses. Compare 30° at Mach 4.63, which
  moves by more than 0.2 per radian over that same range. The sweep shows that across its three meshes the crossings and only the crossings mark the readings that move (test `a_crossing_says_the_answer_moved_not_that_it_never_settles`). 
- *A count of zero does not prove one settled.* Whether a crossing is seen depends on the mesh. Neither the 26° cap at Mach 5 nor the 28° cap at Mach 4.63 shows one at the flown ten elements per curve. They show two at forty and a hundred and sixty, and both move. Read zero as "not proven".
- *HPR Sim does not count crossings while it flies,* and everything here is one nose. The count is a tool for studying a body, not a guard. Another blunt nose above Mach 4 could cross under the
  flown 24° cap without saying so.

Reduced elements, on their own, do not move an answer. TN 3527's own fineness-3 ogive reduces 27 of
160 elements at Mach 5.05 and 50 of 160 at Mach 6.28. Its answer settles to 0.002 per radian
from 10 elements to 160. There $\eta < 0$ comes from the *gradient* changing sign, with the surface
pressure below its tangent cone's the whole way down. The gap never closes, so there is no pole.
That ogive never crosses at either Mach number where it can be checked against the report. This is why the report could state its condition ([SD56] p. 13) and stop: it never had to say what a crossing
does (test `a_reduced_element_settles_where_tn3527s_own_bodies_never_cross`).

The two questions are tangled, though. The quarter-wide loading gap
the second crossing sheds was opened by the reduced stretch behind it. That reduction is HPR Sim's $\eta = 0$ reading, not the report's rule. So a different reading of $\eta < 0$ would change the size of the step
as well, and neither question can be judged without the other. What has changed is that the step
itself is taken by an element the method still owns. So a rule for $\eta < 0$ alone is not obviously
enough.

The disorder under the steeper cap is not rounding. Nudge the Mach number by eight units in its last place (about a part in $10^{15}$) and the same elements reduce. The answer follows to a part in a billion (test `a_steeper_handover_moves_the_march_out_of_its_range`).

The break is not at 30°, and it is not orderly. It sits between the flown cap and the next step,
and 28° is the worst of the four. At Mach 5 its answer moves 0.69 per radian over the element
count, twelve times the 30° cap's 0.055. No cap above the flown one holds its answer to Mach 5:

| cap setting | Mach 4.63, 10 elements, per rad | 160 elements, per rad | Mach 5, 10 elements, per rad | 160 elements, per rad |
|---|---|---|---|---|
| 24°, as flown | 3.030 | 3.034 (2 of 160 reduced) | 2.980 | 2.984 (2 of 160 reduced) |
| 26° | 2.961 | 2.965 (2 of 160 reduced) | 2.900 | 2.946 (40 of 160 reduced, 2 crossings) |
| 28° | 2.892 | 2.926 (33 of 160 reduced, 2 crossings) | 2.923 (4 of 10 reduced, 2 crossings) | 3.612 (140 of 160 reduced, 1 crossing) |
| 30° | 3.047 (5 of 10 reduced, 2 crossings) | 3.260 (109 of 160 reduced, 2 crossings) | 3.400 (9 of 10 reduced, 1 crossing) | 3.454 (145 of 160 reduced, 1 crossing) |

Below Mach 4 each of the four moves by under 0.02 per radian over the element count. Nothing here says a cap between the two ends
is a middle ground.

Settled is not the same as right. Under the flown cap HPR Sim still reads +29.7% and +32.1% against
the sphere-cone at Mach 3.95 and 4.63, as the first table says. The cap chooses between an answer
that is high and one that is high *and* moves with the mesh.

So the cap HPR Sim flies is set by the march's range rather than by a chart's edge. It moves when
the method has a *rule* for what the loading does where the surface pressure crosses its tangent cone's. Such a rule is one whose answer stops changing as the nose is cut finer. It is judged together with the reading of $\eta < 0$ that sets the gap it sheds. TN 3527 does not state either, because its own bodies never cross. So this is a modeling decision rather than a measurement to look up ([issue #108: a steeper handover crosses the tangent cone above Mach
4](https://github.com/nrdptel/fusionspace-eridanus/issues/108)). The milestone that would then move the
cap, [M1.8e16, the blunt tip's handover past 24°](../decisions-and-roadmap.md#m1-8e16), waits on that ([ADR-044][adr-044] records the measurement behind this section). Both are deferred
as beyond the [operating envelope](../VALIDATION.md#operating-envelope), since the crossing bites above Mach 4.
All three tables are held to
[`blunt-tips.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/blunt-tips.json)
by a test, cell by cell. The second shows the two ends of the sweep, and the fixture holds 26° and
28° and a 40-element reading too. Its numbers are stored to six decimals, three more than the tables quote. Where most of the nose is reduced the march is not reproducible past about 1e-11 from one machine's maths library to another's. So pinning more would only break the build
([ADR-043][adr-043]).

#### The two starts

HPR Sim starts the march from the tangent cone at the handover, the report from the Newtonian
pressure there. Read at a small angle, the report's start fails on
the Arcas Robin's nose from Mach 3.96. There the march *reduces* the element at the nose's end on the **cylinder** behind it (holding its pressure). The cylinder's tangent cone is the free stream rather than a cone of its own. HPR Sim therefore refuses a reduced element there ([issue #123: a cylinder's or a boattail's reduced element](https://github.com/nrdptel/fusionspace-eridanus/issues/123)). From Mach 2.96 the answer from the report's start drifts as the nose is cut into more elements. The reason is the same ([issue #81](https://github.com/nrdptel/fusionspace-eridanus/issues/81), the method's open question there). A flight's table is built from Mach 5
down, so that failure would leave such a rocket no method at all. The tangent cone's start holds to Mach 5 and settles. The Arcas nose moves under 0.01 per radian from 10 elements to 40. A five-caliber elliptical or von Kármán nose moves under 0.02 from 10 to 160. On the report's sphere-cone, against the
measured slope at $\alpha \to 0$, the report's start reads closer than HPR Sim's at Mach 1.9, 3.95 and
4.63. It reads about the same at 2.96 and further at 2.3, and 95% high at Mach 1.5. That last is HPR Sim's
reading of the report's start at $\alpha \to 0$, not the report's method, which reads 1.844 there at its own angles. The two differ because the handover sits 0.6° above the cone, so its linear range is that small. HPR Sim
takes the start that holds and settles everywhere over one that fits one body better where it
holds. Both are kept:
[`HandoverStart`](../api/hpr_aero/shock_expansion/enum.HandoverStart.html) selects the report's
for comparison ([ADR-038][adr-038]). Slopes per radian on the body's cross-section, at $\alpha \to 0$, for
the committed nose and the short model's cylinder, nothing aft:

| Mach | the tangent cone's start, 10 elements, per rad | 40 elements | the report's start, 10 elements | 40 elements |
|--:|--:|---|---|---|
| 1.5 | 2.531 | 2.532 | 2.866 | 2.770 |
| 1.8 | 2.697 | 2.701 | 2.676 | 2.635 |
| 2.3 | 2.873 | 2.880 | 2.641 | 2.635 |
| 2.96 | 3.021 | 3.028 | 2.544 | 2.583 (6 of 40 reduced) |
| 3.5 | 3.071 | 3.078 | 3.361 (9 of 10 reduced) | 3.418 (39 of 40 reduced) |
| 3.96 | 3.073 | 3.080 | fails | fails |
| 4.63 | 3.030 | 3.031 (1 of 40 reduced) | fails | fails |
| 5 | 2.980 | 2.982 (1 of 40 reduced) | fails | fails |

**What it means for a rocket.** Mostly more force. Calisto's von Kármán nose now takes the method past Mach 1.2. On Calisto that raises the whole rocket's normal-force slope between Mach 1.5 and 2 ([Normal force through Mach 1](#normal-force-through-mach-1) compares it with RASAero II's before and after).

**What it leaves out.**

- **No measurement checks a tip that isn't spherical.** The report tested spherical caps only.
  Newtonian theory on the cap and the tangent cone's start are both approximations, and the
  method's reduced elements ([issue #81](https://github.com/nrdptel/fusionspace-eridanus/issues/81)) still
  apply behind them.
- **A cap that shrinks to nothing doesn't reach the cone it sits on**
  ([issue #101](https://github.com/nrdptel/fusionspace-eridanus/issues/101)). The march carries its start
  cone's total pressure the whole way, as the method does from any vertex. Nothing makes that fade as the cap shrinks. A power-series nose of $n = 0.99$ is a cone of 7.1° half-angle but for a tip 1e-55
  calibers across. Yet at Mach 4 its cylinder carries 1.21 per radian where the cone's carries 1.37, 12% less. This is because the march runs on the total pressure of a cone at the 24° cap rather than of the nose's own
  cone. The shapes a rocket uses have caps that are small but not vanishing. At Mach 1.5 the table above puts their ends at 0.12 to 0.76 of the base radius, where that nose's is 1e-55. How much of this bias they carry is unknown.
- **At $\alpha \to 0$ the handover is held where it sits on the body**, as TN 3527 holds every other
  point. The report's equivalent bodies turn the body about the sphere's center, which slides the
  handover along the surface instead; HPR Sim leaves that term out. How much it is worth is not
  measured here. The two starts in the tables above differ by more than it alone, since their
  pressure and total pressure differ too. HPR Sim's slopes are 2.53 against 2.87 per radian on the Arcas nose at
  Mach 1.5, and 1.70 against 1.70 on the sphere-cone at Mach 2.96.
- **Two tips the start can't use.** A vertical tip steeper than the handover all the way to its base
  carries its cap to the base. A pointed tip too steep to start the march from is read as
  [the steepest cone that can](#a-steep-pointed-tip). Both used to take the whole body off the
  method. The handover's cap stands at 24° for the reason [above](#what-the-cap-is-worth). Moving it waits on
  [issue #108: a steeper handover puts the march into $\eta < 0$ above Mach 4](https://github.com/nrdptel/fusionspace-eridanus/issues/108), which is deferred.

## Fins, pods and overrides

The normal force of fin sets, pods and tube fins, and how a flight can take RASAero II's normal force instead of HPR Sim's own.

### Fins

A fin set is $N$ identical fins spaced evenly around a body tube. For one fin of the set:

| symbol | meaning | unit |
|---|---|---|
| $s$ | span: the fin's height from the body surface to its tip | m |
| $y$ | height above the root, from 0 to $s$ | m |
| $c$, $c_r$, $c_t$ | chord: the fin's length along the airflow at height $y$; at the root and at the tip | m |
| $x_{\mathrm{LE}}$, $x_t$ | how far the leading edge sits aft of the root's leading edge, at height $y$; at the tip (the sweep length) | m |
| $A_{\mathrm{fin}}$ | one fin's area, one side (written $A$ inside the integrals) | m² |
| $\Gamma_c$ | the mid-chord sweep: the angle by which the line joining the chords' midpoints leans aft from square to the body | rad |
| $\beta$ | the Prandtl-Glauert factor $\sqrt{1 - M^2}$, the classic correction for the air's compressibility below Mach 1: 1 at rest, falling to 0 at Mach 1 | none |
| $\bar{c}$, $y_{\mathrm{MAC}}$, $x_{\mathrm{MAC,LE}}$ | the mean aerodynamic chord (MAC), an average chord that weights long chords more; its height; and its leading edge, aft of the root's | m |
| $X_f$ | the fin set's CP, aft of the root leading edge | m |
| $\Lambda_k$ | the angle between fin $k$ and the direction the air crosses in (set by the flow roll $\varphi$) | rad |
| $f_N$ | the fin-count factor, for five to eight fins | none |
| $r_t$ | the body tube's radius at the fins | m |
| $K_T(B)$ | the interference factor: how much the body raises the fins' normal force | none |

One fin ([B67] eq. 3-4–3-6, [N09] eq. 3.38–3.40):

$$
\begin{aligned}
&(C_{N\alpha})_1 \\
&\quad = \frac{2\pi\, s^2/A_{\mathrm{ref}}}{1 + \sqrt{1 + \left(\dfrac{\beta s^2}{A_{\mathrm{fin}}\cos\Gamma_c}\right)^2}}, \\
&\beta = \sqrt{1 - M^2}
\end{aligned}
$$

The mean aerodynamic chord (MAC; [N09] eq. 3.30–3.32):

$$
\begin{aligned}
\bar{c} &= \frac{1}{A}\int c^2\,\mathrm{d}y, \\
y_{\mathrm{MAC}} &= \frac{1}{A}\int y\,c\,\mathrm{d}y, \\
x_{\mathrm{MAC,LE}} &= \frac{1}{A}\int x_{\mathrm{LE}}\,c\,\mathrm{d}y
\end{aligned}
$$

The CP, aft of the root leading edge ([B66] eq. 76a, [N09] eq. 3.34):

$$
X_f = x_{\mathrm{MAC,LE}} + \bar{c}/4
$$

$N$ fins ([N09] eq. 3.51–3.53, [TD] eq. 3.54):

$$
(C_{N\alpha})_1 \sum \sin^2\Lambda_k \cdot f_N
$$

The interference ([B66] eq. 77, [N09] eq. 3.56):

$$
K_T(B) = 1 + \frac{r_t}{s + r_t}
$$

- **Trapezoids.** $\tan\Gamma_c = (x_t + c_t/2 - c_r/2)/s$, and the closed forms give [B66] eq. 57 and
  76a exactly.
- **Ellipses** on the root chord. $\Gamma_c = 0$, $\bar{c} = 8c_r/(3\pi)$, $y_{\mathrm{MAC}} = 4s/(3\pi)$ and

  $$
  \begin{aligned}
  X_f &= \left(\frac12 - \frac{2}{3\pi}\right) c_r \\
  &= 0.28779\, c_r
  \end{aligned}
  $$

  Loft replaced the ellipse with an equal-area trapezoid, whose sweep made the slope 1.3% low ([Loft lesson L10](../decisions-and-roadmap.md#l10)).
- **Freeform outlines.** $c(y)$ runs from the leading edge to the trailing edge. So a jagged edge's gap counts toward the CP but not toward $A_{\mathrm{fin}}$ ([N09] pp. 27–28). $\Gamma_c$ is the span average of
  the mid-chord angle ([N09] p. 29), which gives the natural angle for trapezoids and ellipses. The integrals are exact. Between vertex heights the edges are straight, and a three-point Gauss rule per band ([quadrature](quadrature.md), a weighted sum of samples) is exact. Bands thinner than
  1e-12 of the span (vertex heights a few rounding steps apart, as when a tip is converted from
  inches) are skipped.
- **A root along a nose cone or a transition** ([ADR-166][adr-166], fins on a nose cone). There the
  root (where the fin meets the body) follows the curved surface. Its points are part of the fin's outline. So $A_{\mathrm{fin}}$, $\bar{c}$ and the CP are those of the region between the outline and the
  surface. Heights $y$ run from the surface at the root's leading edge. The body radius $r_t$ in
  the interference factor $K_T(B)$ above is the radius there. No measured fin on a nose cone
  checks the model; against OpenRocket, the one example is the cockpit of *Pods-\-airframes and
  winglets*:
  - Across the airflow at Mach 0.3, its normal-force slope is 0.2784 per radian in HPR Sim and
    0.2117 in OpenRocket, 31.5% more. The CPs there are 0.13 mm (0.0051 in) apart. Closed straight along its chord,
    HPR Sim's would be 0.2802 per radian, so the curved root isn't the cause
    ([#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326)).
  - OpenRocket takes its margin with the air crossing at 0° roll. There the single fin lies in the airflow's plane, and neither code counts it. HPR Sim's margin is the
    weakest direction's since [#329](https://github.com/nrdptel/fusionspace-eridanus/issues/329)
    ([Stability margin](metrics.md#stability-margins)).
  - Above Mach 1, the [tip-cone correction](#fins-through-mach-1) still mirrors the flow at a level
    line through the root's leading edge, an approximation on a rising root.
- **Prandtl-Glauert** enters through $\beta$ in the fin slope only, up to Mach 0.8. The CP stays at
  the quarter chord, a quarter of the way along the MAC, through that range ([B67] p. 6). Past
  Mach 0.8 the fins follow [Fins through Mach 1](#fins-through-mach-1), below.
- **Fin count.** A fin at angle $\Lambda_k$ to the lateral airflow adds $(C_{N\alpha})_1 \sin^2\Lambda_k$ in the plane of
  the flow. The sum is $N/2$ for three or more evenly spaced fins, at any roll. For one or two fins
  it changes with the direction the air crosses. So the margin differs with direction. HPR Sim reports the weakest ([Stability margin](metrics.md#stability-margins)). $f_N$ is 1 up to four
  fins, then 0.948, 0.913, 0.854 and 0.810 for five to eight ([TD] eq. 3.54). Those factors make
  six and eight fins 1.37 and 1.62 times four ([762] p. 5-24), and interpolate five and seven
  ([Loft lesson L8](../decisions-and-roadmap.md#l8)). More than eight fins are refused: [TD]'s 0.750 has no data behind
  it. [N09]'s roll-dependent 15% and 6% reductions for three and four fins were dropped in [TD].
- **Side force of one- and two-fin sets.** Each fin sees $\alpha \sin\Lambda_k$ ([N09] eq. 3.50) and pushes
  along its own normal. Eq. 3.51 keeps the in-plane share $\sin^2\Lambda_k$. The share across the plane is
  $\sin\Lambda_k \cos\Lambda_k$, which cancels for three or more fins but not for one or two. [N09] pp. 31–32
  drops it, arguing that it cancels for two or more fins; for two fins the pushes add. HPR Sim
  reports it as $C_Y$ at the fins' CP (derived here from eq. 3.50, not taken from a source).
- **Interference** $K_T(B)$ is Barrowman's straight-line fit to NACA TR-1307, justified for
  $r_t/(s + r_t) < 0.4$ ([B66] p. 36).
- **Not modeled.**
  - The body lift the fins induce, $K_B(T)$ ([B66] p. 36 neglects it; [B67] eq. 3-98 has it).
    On 39 of 42 configurations of OpenRocket's examples, leaving it out reads the margin low, the
    safe side. Lift behind the fins, or fins large against the body, can put the rocket's center
    of pressure aft of where a fin set's carryover acts. Leaving it out can then read the margin
    high. A flight warns of [#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020) there, and where a fin set's root runs past the
    body's aft end ([what adding it would
    move](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/fin-body-interference.md#5-what-adding-it-would-move)).
  - The roll moment of a single fin's normal force at an angle of attack: its force acts at
    $r_t + y_{\mathrm{MAC}}$ along the fin's normal. Two or more even fins cancel it; one fin doesn't. Roll
    from cant and against the roll rate is modeled
    ([Roll: forcing and damping](#roll-forcing-and-damping)).
  - Interference between fin sets at the same station.
  - A fin set in another's downwash, one behind the other, as a two-stage stack's booster fins
    behind its sustainer's. Each set's normal force is taken as if it flew alone, so the summed
    slope and the margin read high. The margin is then given from a low end
    ([A fin set behind another](#a-fin-set-behind-another)), and the design warns of
    [#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730).
  - Damping coefficients for pitch and yaw. They would replace the local-flow damping below, not
    add to it, or it would be counted twice; HPR Sim keeps the local flow:
    - In a flight, pitch and yaw damping come only from evaluating each component in its own
      local flow. That flow includes the speed the rocket's rotation adds there
      ([Rigid-body flight](flight.md#aerodynamics-in-flight)).
    - Only components with a slope give it: nose cones, transitions, fin sets, tube fins and the
      parts of pods. A boattail's slope is negative, so it takes some away.
    - Below Mach 1.2 body tubes give none at small angles. Their own slope is 0, and their body lift
      grows with $\sin^2\alpha$, so it adds nothing there. Past it, a tube on
      [the method that covers the body](#the-body-faster-than-sound-in-a-flight) has a share of the
      slope and damps with it, less than nothing behind a boattail.
  - Tube fins, which have their own section ([Tube fins](#tube-fins)). Any part kind the model
    doesn't know is refused. [Pods](../glossary.md#pod) have their own section ([Pods](#pods)).
  - Launch lugs and rail buttons add drag only.

#### Fins through Mach 1

Faster than sound, air can't flow around a fin's edges ahead of it. The fin's lift comes from the
pressure behind the shock and expansion waves at its surfaces, and a different theory applies.
HPR Sim uses Barrowman's subsonic method to Mach 0.8, supersonic
[linear theory](../glossary.md#supersonic-linear-theory) from where that theory holds, and a
straight-line join between them. Below Mach 1.2 the body terms don't change with Mach:
[slender-body theory](../glossary.md#slender-body-theory)'s slope and CP hold at any speed
([B67] p. 18). Past it, a body that takes the shock-expansion method gains lift with Mach
([The body faster than sound in a flight](#the-body-faster-than-sound-in-a-flight)). How well this agrees with a wind tunnel and with RASAero II is under
[Verification](#normal-force-through-mach-1).

**Supersonic linear theory.** Past Mach 1, $\beta$ is redefined as $\sqrt{M^2 - 1}$, which grows from 0 as
the speed passes that of sound. At a small angle $\alpha$ to a supersonic flow, a thin flat plate has the pressure coefficient $+2\alpha/\beta$ on the side facing the flow. The other side has $-2\alpha/\beta$. Both are the first term of Barrowman's pressure series ([B67] appendix A, p. 82). So every part of the fin
carries the same load, $4\alpha/\beta$ per unit area. Each strip (a narrow slice of the fin along the airflow) carries it at its middle. MIL-HDBK-762 finds linearized theory accurate for the
supersonic stability of thin fins ([762] p. 5-15). Two things change the load near the tip:

- **The tip's [Mach cone](../glossary.md#mach-cone).** The tip disturbs the flow only inside the
  cone that spreads inboard from its leading edge at the Mach angle, $\arctan(1/\beta)$. Barrowman halves the load inside it
  ([B67] appendix A, p. 84). For a rectangular tip that is exactly linear theory's loss.
- **The body as a mirror.** At the root the body stands in for the fin's mirror image. A cone
  that reaches the root continues into the mirror image. The part of it there counts too, as
  the mirror fin's cone crossing onto this one.

One fin ([B67] appendix A):

$$
\begin{aligned}
(C_{N\alpha})_1 &= \frac{4}{\beta}\,\frac{A_{\mathrm{fin}} - A_{\mathrm{cone}}/2}{A_{\mathrm{ref}}}, \\
\beta &= \sqrt{M^2 - 1}
\end{aligned}
$$

The CP, aft of the root leading edge, is the centroid of that load: the fin's area centroid, less
half the cone's ([B67] appendix A). A rectangle, $\mathrm{AR} = 2s/c$, in exact linear theory
([TN2114], [N09] eq. 3.35):

$$
\begin{aligned}
&\frac{4}{\beta}\left(1 - \frac{1}{2\beta\,\mathrm{AR}}\right) \text{ and} \\
&\frac{X_f}{c} = \frac{\beta\,\mathrm{AR} - 2/3}{2\beta\,\mathrm{AR} - 1}
\end{aligned}
$$

$A_{\mathrm{cone}}$ is the part of the fin (and of its mirror image) inside the tip's Mach cone. The
fin-count factor, the sum over fins and $K_T(B)$ apply as above.

**Where it starts.** Linear theory's strips need four things, so it starts at

$$
\begin{aligned}
M_s = \max\bigl(&1.2,\ 1/\cos\Gamma_L, \\
&1/\cos\Gamma_T, \\
&\sqrt{1 + 1/\mathrm{AR}^2}, \\
&\sqrt{1 + (c_t/2s)^2}\bigr),
\end{aligned}
$$

where $\Gamma_L$ and $\Gamma_T$ are the leading- and trailing-edge sweeps and $c_t$ is the tip chord. $\mathrm{AR} = 2s^2/A_{\mathrm{fin}}$ is the aspect ratio of the fin and its mirror image:

- Mach 1.2, the bottom of the supersonic region ([N09] Table 3.1, p. 19);
- supersonic edges, each with its Mach number square to the edge, $M\cos\Gamma$, past 1, the case
  [TN2114] covers;
- $\beta\,\mathrm{AR} \ge 1$, where linear theory's tip loss holds; a rectangle's slope peaks there, at $2\,\mathrm{AR}$;
- $\beta \ge c_t/(2s)$, so the mirror fin's tip cone stays off this fin's tip, which matters for a tip
  chord longer than the fin's average.

$M_s$ is Mach 1.2806 for Calisto's fins, set by their leading edge, and Mach 1.2, the bottom of the supersonic region, for the Arcas Robin's.

**The transonic join.** From Mach 0.8 to $M_s$, the slope and the CP are each a straight line in
$M$ between their values at the two ends. No source gives this region in closed form. MIL-HDBK-762
reads it from charts of transonic similarity (the way thickness and Mach number combine near
Mach 1, [762] pp. 5-104–5-105). The join keeps both continuous. For most fins the slope peaks at
$M_s$ (a leading edge swept forward can make it fall across the join instead). For most fins the CP also moves aft from the quarter chord toward the middle of the chord.

**Worked example.** Calisto's 2018 fins: root chord 0.12 m (0.39 ft), tip chord 0.04 m (0.13 ft), span 0.10 m (0.33 ft). The sweep length is 0.08 m (0.26 ft). The example uses $A_{\mathrm{ref}} = 0.012668\,\mathrm{m^2}$ ($d_{\mathrm{ref}} = 0.127\,\mathrm{m}$). The leading edge is swept
38.66°, so $M_s = 1/\cos 38.66^\circ = 1.2806$. At Mach 2, $\beta = 1.732$. The tip cone is a triangle
0.04 m (0.13 ft) along the tip and $0.04/\beta = 0.0231\,\mathrm{m}$ down the unswept trailing edge. Its area is 0.000462 m², 5.8% of
the fin's 0.008 m². So, per rad,

$$
\begin{aligned}
(C_{N\alpha})_1 &= \frac{4}{1.732}\cdot\frac{0.008 - 0.000231}{0.012668} \\
&= 1.416.
\end{aligned}
$$

HPR Sim gives, per fin:

| Mach | slope $(C_{N\alpha})_1$, per rad | CP aft of the root leading edge, m |
|--:|--:|--:|
| 0 | 1.853 | 0.0550 |
| 0.8 | 2.170 | 0.0550 |
| 1.0 | 2.499 | 0.0632 |
| 1.2806 | 2.960 | 0.0747 |
| 1.5 | 2.158 | 0.0753 |
| 2.0 | 1.416 | 0.0758 |
| 3.0 | 0.877 | 0.0761 |

**What it leaves out.**

- Thickness. Linear theory is for thin plates; a thick fin or a blunt leading edge detaches the
  bow shock near Mach 1.
- Exact linear theory for a tapered fin. The strip method's constant load outside the tip cone
  runs above it. Against [TN2114] eq. A7 (printed p. 18), a fin with a taper ratio of 0.5, an
  unswept trailing edge and $\beta A = 3$ gets 4.5% more slope.
- Subsonic leading and trailing edges, which the join covers without a method of its own. A
  curved edge counts by its span-averaged sweep. So an elliptical fin, whose edge turns to run with the flow at the tip, keeps a subsonic stretch past $M_s$. So does a freeform fin with a raked outboard edge.
- Leading edges swept forward. The tip then sits ahead of the root, and its Mach cone covers much of the fin. There the half-load overstates the loss, so the slope rises past $M_s$ instead of falling. The rise is up to +7.7% for fins swept 40° to 50° forward, peaking up to 0.37 Mach later
  ([issue #64](https://github.com/nrdptel/fusionspace-eridanus/issues/64)). Such fins are rare on rockets. A property test covers every trapezoid whose leading edge is straight or swept aft (to 65°), tapered either way. Each is held to a slope that falls with Mach from $M_s$.
- The fins' lift carried onto the body behind them, $K_B(T)$, as below Mach 1.

**Other choices, and why not.**

- *Niskanen's supersonic slope* ([N09] eq. 3.48–3.49) multiplies the fin's area by one strip's
  pressure coefficient, $K_1\alpha + \cdots$ with $K_1 = 2/\beta$: the pressure on one face. A plate is pushed by
  the difference between its faces, twice that. His thesis finds its simulated $C_{N\alpha}$ for the
  Arcas Robin "notably lower than the experimental values" (p. 91). The cause is unknown, and the comparison runs to Mach 4. HPR Sim counts both faces.
- *RocketPy 1.13.0* flies Diederich's subsonic slope at every Mach number, with $\beta$ held at 0.6
  from Mach 0.8 to 1.1. Past Mach 1 that tends to $2\pi\cos\Gamma_c/\beta$, about $\pi/2$ times linear theory's
  $4/\beta$. Its fin CP doesn't move with Mach.
- *Tuning the join to the wind tunnel* below would shrink its misses by fitting the model to its
  own check. The join's ends come from the sources' speed regions, set before measuring.

#### Fins at large angles

*New in [M1.14e](../decisions-and-roadmap.md#m1-14e)* ([ADR-494][adr-494]): until then a fin's force
was its small-angle slope times $\sin\alpha$ at every angle, with no
[stall](../glossary.md#stall).

> **How far to trust it.** The curve is a published method's, with nothing fitted to a rocket. On
> six rocket models in wind tunnels, from Mach 0.12 to 0.8, it puts the center of pressure nearer
> the measured one than the old rule did ([how it compares](#how-the-curve-compares)). It read
> high for the low, long fins of one test, those whose span is half their mean chord or less. No real
> flight checks it.

A rocket's fins are short wings. As the angle of attack grows, air spills around a fin's edges and
rolls into vortices, which pull on the fin and add to its force. Past some angle the fin stalls:
its force stops growing, then falls. Barrowman's slope has neither.

HPR Sim multiplies a fin set's $C_{N\alpha} \sin\alpha$ by a factor $g(\alpha, M)$. It is 1 at zero
angle, so the slope, center of pressure and static margin there don't change. It rises above 1,
then falls past the stall.

**Two fins alone.** Join a fin to its mirror image at the root and the pair is a wing. Its aspect
ratio is $A = 2s^2/A_{\mathrm{fin}}$. The U.S. Air Force's handbook of methods ([DATCOM], section
4.1.3.3) writes such a wing's normal force, on its own area, as

$$
C_N' = \tfrac12 C_{N\alpha}' \sin 2\alpha + C_{N\alpha\alpha} \sin^2\alpha,
$$

with $C_{N\alpha}'$ the slope at zero angle, which is HPR Sim's own for the fin. The coefficient
$C_{N\alpha\alpha}$ changes with the angle. It comes from the handbook's charts:

- The angle of the most lift, and how much lift that is, are in section 4.1.3.4 (its method 3). They
  depend on the pair's aspect ratio, taper and sweep, and on how blunt the leading edge is.
- Below that angle, $C_{N\alpha\alpha}$ is the value that gives that lift there, plus a correction
  from Fig. 4.1.3.3-55a.
- Past it, the force follows a second curve to 1.2 at 90°, a flat plate square to the air.

That method is for short pairs, up to an aspect ratio of about 3 to 5 by their taper and sweep:
$(C_1 + 1) A \cos\Lambda_{LE} = 4$, with $C_1$ from the handbook's chart against taper. The handbook
calls 3 to 4 on that scale borderline. A longer fin stalls as its section does, which takes data a
design file doesn't hold. HPR Sim gives it the curve of the longest pair the method covers, with the
same taper and sweep. Very swept fins stop sooner, where a chart ends.

A design's fin cross-section sets the bluntness $\Delta y$: how much higher the surface is at 6% of the
chord than at 0.15%, in percent of the chord. A square edge has none, so it counts as sharp. A rounded
edge is taken as a half circle. An airfoil's is 26.3 times its thickness ratio.

**On a body.** The body speeds up the air crossing a fin, which the slope counts as $K_T(B)$. At
an angle, the fin meets the air at a steeper angle than the rocket does:

$$
\tan\alpha_{\mathrm{eq}} = K_T(B)\, \tan\alpha\, \lvert\sin\Lambda\rvert,
$$

where $\Lambda$ is the angle between the fin and the crossing air. So a fin on a rocket stalls sooner
than the same fin alone. This is the idea of the equivalent-angle method for missiles' fins
([HN83]), whose abstract is all that was read here; the form above follows from the geometry. A set of three or more fins takes the mean over every roll angle; one or
two fins take the factor of a fin square to the crossing air.

**Near Mach 1.** The curve is for Mach numbers to 0.6. HPR Sim holds it to Mach 0.8, then lets the
factor fade in a straight line to 1 at Mach 1.2. Both are HPR Sim's own choices. At Mach 1.2 measured
fins fit $\sin\alpha$ better than a curve kept to that speed
([below](#how-the-curve-compares)).

**Worked example.** Cranfield's rocket model has a 2.35 in (59.7 mm) body and square-edged plate
fins: root 3.25 in (82.6 mm), tip 1.55 in (39.4 mm), span 1.7 in (43.2 mm), the leading edge swept
45°. It was tested at Mach 0.118. The pair's aspect ratio is 1.42 and its slope 1.96 per radian. The
charts give a maximum lift coefficient of 1.17, at 31.1°.

At $\alpha = 10^\circ$, $K_T(B) = 1.41$, so a fin square to the crossing air meets it at 13.9°. The
mean over roll gives $g = 1.33$: the four fins push 33% harder than the slope says. At 45° the
factor is 0.64. A test holds these numbers.

##### How the curve compares

`cargo xtask large-angles` scores both rules on seven models in wind tunnels, 4° to 28° at Mach
0.12 to 0.8, and writes [the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/large-angles.md).
The points are read off the reports' plots and tables, and nothing is fitted to them. The curve was
chosen on the first six, all rockets; the seventh, a winged body, was scored afterwards.

- **The center of pressure** is nearer the measured one on all six rockets, taken over all their
  angles. Past 15° the two Arcas models gain nothing. By band of angle it reads from
  1.14 calibers ahead of the measured to 0.37 aft; with the old rule it was
  1.62 ahead to 0.84 aft. Aft is the side that reads a rocket more stable than it is.
- **It reads aft at single points on three models.** On Trailblazer the center of
  pressure does from 4° to 20°, by up to 0.45 calibers. The old rule's read up to 0.97 calibers aft
  there. On the two Arcas models the center of pressure does at 4° and Mach 0.8, by up to 0.28
  calibers. The old rule was about right there. So a few degrees off its path, near Mach 0.8, a flight
  is held steadier than before ([the table through Mach 1](#normal-force-through-mach-1)). The margins
  HPR Sim prints are at zero angle and don't change.
- **The normal force** reads −12% to +32%. Trailblazer's fins, the longest of the six, stall inside
  the test: past 15° the old rule reads 47% high and the curve 4%. On Cranfield's three models it now
  reads high, by up to 32%, where the old rule read low, and on two of them it misses by more than
  before. Their bodies alone need three tenths to a half
  of HPR Sim's [body lift](#body-lift).
- **The winged body** gets worse in two figures, root mean square: its center of pressure misses by
  0.21 calibers against 0.17, and its restoring moment by 19.1% against 16.9%. Its force misses by 10%
  against 29%.
- **How much body lift** is the open question. With the least that bodies alone have shown in tunnels,
  about three tenths of Jorgensen's, the center of pressure would sit nearer on five of the seven. But it
  would sit aft of the measured one, the side that flatters, in 14 of the 21 bands, and the Arcas
  models' force would read 13% to 31% low. HPR Sim keeps Jorgensen's ([the decision][adr-494]).

**Fins measured on a body.** NASA weighed six fins, one pair at a time, on a body 3 in (76 mm)
across ([A01]). The ratio of each load to its own measured small-angle slope times $\sin\alpha$ is
what $g$ stands for. A test holds these mean differences, from about 5° to 25°
([`fins-on-body-at-angle.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/fins-on-body-at-angle.json)):

| pair's aspect ratio | Mach | with the factor | with $\sin\alpha$ alone | the factor, never faded |
|---|--:|--:|--:|--:|
| 1.33 to 3 | 0.6 | +1% | −3% | +1% |
| 1.33 to 3 | 0.9 | −2% | +1% | −4% |
| 1.33 to 3 | 1.2 | −8% | −8% | −9% |
| 0.67 and 1 | 0.6 | +42% | −28% | +42% |
| 0.67 and 1 | 0.9 | +27% | −27% | +45% |
| 0.67 and 1 | 1.2 | −15% | −15% | +71% |

For the wider pairs the means hide the gain: the old rule reads low before the stall and high
after it. Their root-mean-square difference falls from 21% to 11% at Mach 0.6, and from 19% to
12% at Mach 0.9. A flight has HPR Sim's slope rather than the measured one. With that, at Mach 0.6,
it falls from 30% to 15%, and the mean goes from +8% to +11%. For the two low fins it goes from 34%
to 35%, and the mean from −31% to +34%.

For the two narrow pairs the factor reads high at Mach 0.6 and 0.9, by as much as $\sin\alpha$ alone
reads low or more.
Published wings of aspect ratio 1 disagree with each other as much
([the note on fins alone](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/finned-normal-force-at-angle-fins.md)).
Cranfield's fins, whose pairs run from 0.59 to 1.42, side with the charts, so HPR Sim keeps them.
Too much fin force puts the center of pressure too far aft, the side that flatters.

**What it leaves out.** Each of these can leave real fins with less force than the model's, so its
center of pressure can sit too far aft: the side that flatters.

- **A small rocket's air.** The charts are for a [Reynolds number](../glossary.md#reynolds-number) of
  1 to 10 million on the chord. A hobby fin leaving the rail is at a tenth to a half of a million,
  where wings stall sooner.
- **A square edge.** It counts as sharp, which has the most lift of all. If a real one acts like a
  well-rounded edge instead, the model reads up to 11% high at 20° for aspect ratios of 1.4 to 3, and
  up to 18% high for 1, on fins swept 45° or less whose tip is 0.3 to 0.6 of the root. On other shapes
  it is more: 26% for an aspect ratio of 0.6 with no taper. These were worked out once from the charts, and no test keeps them.
- **The nose's vortices.** At a steep angle the nose sheds vortices, which take some of the lift of
  the fins they pass.
- **A long fin.** Past the method's limit a real fin stalls sooner than the pair HPR Sim reads.

Three more:

- **The fins' own center of pressure** stays at the quarter chord. It moves aft as a fin stalls, so
  leaving that out reads a rocket less stable there, the cautious side.
- **The roll angle.** Below 8° four fins at one roll angle are within a tenth of the mean over roll, and
  below 15° within about a quarter. Past the stall they can be half below it with two fins square to
  the crossing air, or 60% above it with all four at 45°. That is for a tip at least 0.3 of the root.
  Pointed fins can be two thirds below it, or 85% above. Unswept fins of aspect ratio 3 to 4 differ
  most. Those shares were worked out once from the charts, and no test keeps them. Where they fall below it, the model's center of pressure is too far aft, the side that
  flatters. The roll forcing and roll damping keep their small-angle slopes.
- **How deep the stall is.** For unswept fins that taper to a third of the root or less, at aspect
  ratios of 3 to 4, the curve's force falls by about two
  thirds to nine tenths past the stall at low speed. That was worked out once, and no test keeps it. No unswept fin was measured here. The wings of
  aspect ratio 2 and 3 in
  [the note on fins alone](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/finned-normal-force-at-angle-fins.md)
  lose no more than a third. Too little fin force reads a rocket less stable, the cautious side.
- **[Tube fins](#tube-fins)** keep $\sin\alpha$.

#### Roll: forcing and damping

Fins set at a small angle to the rocket's axis, [cant](../glossary.md#cant), each push sideways as
a wing at that angle would. Each push acts off the axis, so together they twist the rocket and spin
it up: the [roll forcing](../glossary.md#roll-damping-and-roll-forcing). Once the rocket rolls,
each fin also moves sideways through the air and meets it at an angle of its own. The fin pushes back against the spin: the roll damping. The two balance at a steady roll rate. HPR Sim takes both from Barrowman's thesis ([B67] §3.13 and §3.14, appendix A), by strip theory. Each narrow strip of a fin, running with the flow, lifts in proportion to the angle it meets
the air at.

> **How far to trust it.** An estimate from strip theory, checked in
> [Roll against the Arcas Robin and the Basic Finner](#roll-against-the-arcas-robin-and-the-basic-finner):
>
> - The forcing is within 5.3% of NASA's measured roll effectiveness from Mach 2.3 to 4.63, and
>   reads 14% to 48% high at Mach 1.5 and 1.8.
> - The damping reads 12% to 28% high against NOL's wind tunnel (Mach 1.53 to 2.76), up to 12.4%
>   against DREV's range (Mach 1.83 to 3.15).
> - Below Mach 1.5, where most hobby flights stay, no committed measurement checks either (below).
> - The spin rate is forcing over damping, measured on two bodies: near Mach 1.5 the forcing's
>   larger excess puts it about 16% high; from Mach 2.3 it reads low or about right.

Below Mach 1.5 only two committed checks apply: the flight's agreement with the closed-form balance and Barrowman's own computed damping at Mach 0.07. Measured sets there, not yet committed, put the damping 24.5% to 200% high, most near Mach 1.1 ([research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/basic-finner-roll-damping-below-mach-1-5.md), §3). Strips that each lift at the fin's average slope ignore how the flow at one strip changes the next. For short fins that likely overstates the damping, so a subsonic spin may read low.

Other symbols follow [Fins](#fins): $r_t$ the body's radius at the fins, $s$ the span, $c_r$
and $c_t$ the root and tip chords. $A_{\mathrm{fin}}$ is one fin's area and $y_{\mathrm{MAC}}$ the mean aerodynamic chord's
distance from the root.

| Symbol | Meaning | Unit |
|---|---|---|
| $\delta$ | cant: the angle each fin is turned about its own span, positive turning fin 0's (the fin along $+x_B$) leading edge toward $-y_B$ ([Mass properties](mass.md)) | rad |
| $p$ | roll rate about $+z_B$ ([Frames](frames.md)) | rad/s |
| $\xi$ | a strip's distance from the rocket's axis, $r_t + y$ | m |
| $C_l$ | rolling moment about $+z_B$ over $q A_{\mathrm{ref}} d$, with $d$ the reference diameter | none |
| $C_{l\delta}$ | one fin's rolling moment per radian of cant, in the sense its lift turns the rocket | per rad |
| $C_{lp}$ | one fin's rolling moment per unit of $p d/(2V)$: the damping, negative | none |
| $C_{l0}$ | the whole rocket's rolling moment from cant at no roll rate | none |
| $k_T(B)$, $k_R(B)$ | the body's effect on the forcing and on the damping | none |

**The moment.** A fin set of $N$ fins adds

$$
\begin{aligned}
C_l &= -N C_{l\delta}\, k_T(B)\, \delta \\
&\quad + N C_{lp}\, k_R(B)\, (p d/(2V))
\end{aligned}
$$

The minus sign is the cant's direction. A positive cant turns fin 0's leading edge toward $-y_B$, so its lift pushes toward $-y_B$. That turns the rocket about $-z_B$ (a negative $C_l$), clockwise
seen from ahead of the nose, looking aft. Its first term, summed over the sets, is $C_{l0}$. In flight the cant's forcing is scaled by $\cos\alpha$. The cant meets the air as it runs along the axis. So there is none broadside, and it reverses tail first ([Rigid-body flight](flight.md#aerodynamics-in-flight)).
The fins' normal force goes as $\sin\alpha$ times [a curve for large angles](#fins-at-large-angles). The cant's
forcing has no such curve.
Bodies of revolution add nothing, and fin-fin interference is left out, as in [N09] eq. 3.66.

**Below Mach 0.8.** The cant is an angle of attack for each fin, so its lift is the fin's own normal force. It acts at its mean aerodynamic chord: $C_{l\delta} = (C_{N\alpha})_1 (r_t + y_{\mathrm{MAC}})/d$ ([B67] eq.
3-35, [N09] eq. 3.66). For the damping, a strip at $\xi$ meets the air at $-p\xi/V$. The strip lifts by the fin's slope per unit of its area, $a = (C_{N\alpha})_1 A_{\mathrm{ref}}/A_{\mathrm{fin}}$: $C_{lp} = -2a \int \xi^2\,\mathrm{d}A/(A_{\mathrm{ref}} d^2)$ ([B67]
eq. 3-40–3-49, [N09] eq. 3.67–3.70). For a trapezoid

$$
\begin{aligned}
\int \xi^2\,\mathrm{d}A &= (c_r + c_t)\, r_t^2 s/2 \\
&\quad + (c_r + 2c_t)\, r_t s^2/3 \\
&\quad + (c_r + 3c_t)\, s^3/12;
\end{aligned}
$$

for any outline HPR Sim takes it from the polygon.

**From $M_s$,** where [supersonic linear theory](../glossary.md#supersonic-linear-theory) starts
([Fins through Mach 1](#fins-through-mach-1)), each strip carries the load $4\alpha/\beta$, halved inside
the tip's [Mach cone](../glossary.md#mach-cone):

$$
\begin{aligned}
C_{l\delta} &= \frac{4}{\beta}\,\frac{\int \xi\,\mathrm{d}A - \tfrac12 \int_{\mathrm{cone}} \xi\,\mathrm{d}A}{A_{\mathrm{ref}}\, d}, \\
C_{lp} &= -\frac{8}{\beta}\,\frac{\int \xi^2\,\mathrm{d}A - \tfrac12 \int_{\mathrm{cone}} \xi^2\,\mathrm{d}A}{A_{\mathrm{ref}}\, d^2},
\end{aligned}
$$

with $\beta = \sqrt{M^2 - 1}$ ([B67] appendix A, first
order). Between Mach 0.8 and $M_s$ each is a straight line in $M$, as the fin's slope is.

**The body.** The body reshapes the flow the fins meet. Barrowman's factors from slender-body
theory ([B67] eq. 3-95 with 3-105, and 3-123 with 3-122) use $\tau = (s + r_t)/r_t$. They scale the forcing by $k_T(B)$, 0.940 at $\tau = 2$, and the damping by $k_R(B)$, 1.33 at $\tau = 2$ for a rectangular fin. Both are 1 without a body. [N09] leaves both out. $k_R(B)$ is for a chord that
falls linearly from root to tip. Another outline takes it at its tip-to-root chord ratio. So an elliptical fin is taken as a triangle, about 5.5% too much damping.

**The steady roll rate** is where the two cancel: $p = -(C_{l0}/C_{lp})(2V/d)$. Below Mach 0.8 the
fin's slope cancels between them, and for one fin set

$$
p = -\frac{\delta V A_{\mathrm{fin}}\,(r_t + y_{\mathrm{MAC}})\, k_T(B)}{k_R(B) \int \xi^2\,\mathrm{d}A}
$$

It grows with the airspeed and the cant,
and not with the air's density or the number of fins.

**A worked example: Valetudo with its fins canted 1°.** Valetudo, one of RocketPy's example
rockets, has three fins on a body of radius 40.45 mm (1.6 in). Each has root chord 58 mm (2.3 in), tip chord 18 mm (0.71 in) and span 77 mm (3.0 in). One fin has $A_{\mathrm{fin}} = 2926\,\mathrm{mm^2}$, $y_{\mathrm{MAC}} = 31.75\,\mathrm{mm}$, $\int \xi^2\,\mathrm{d}A = 1.656 \times 10^{-5}\,\mathrm{m^4}$,
and $\tau = 2.904$, so $k_T(B) = 0.935$ and $k_R(B) = 1.228$. At 100 m/s (328 ft/s),

$$
\begin{aligned}
p &= -\frac{0.01745 \times 100 \times 0.002926}{1.228 \times 1.656 \times 10^{-5}} \\
&\quad \times 0.0722 \times 0.935 \\
&= -16.95\,\mathrm{rad/s},
\end{aligned}
$$

2.7 turns a second. With no drag and no gravity, HPR Sim's flight settles on it within 1e-6 (1e-11 measured). It spins up with a time constant of 0.48 s (`canted_fins_spin_to_the_analytic_balance`). That test also checks this example's rate and time constant.

Why these choices:

- *The fin's own slope in the damping.* Barrowman's text writes the airfoil's slope $C_{N\alpha 0}$ there
  (eq. 3-40, $2\pi/\beta$), as does [N09] eq. 3.69. His own computed curve for the Basic Finner reads
  −34.21 at Mach 0.07 (Fig. 5-7). That is the fin's slope spread over its strips, −33.53 (`the_basic_finner_damps_as_barrowman_computed`). The airfoil's gives about −81, 2.4 times as
  hard. His curve's rise toward Mach 1, about 20% read from the figure, follows the fin's slope
  too, where the airfoil's would grow without bound. Stubby fins lift far less than an airfoil.
- *The body factors.* Barrowman has them and [N09] doesn't. For the Arcas Robin's fins they lower
  the forcing 6.5% and raise the damping 20%. His $k_R(B)$ is a ratio of forces (eq. 3-116,
  3-120) applied to a moment (eq. 3-123). Weighted by the moment it would be 3.4% to 4.2% smaller
  for the fins here. HPR Sim keeps his, which his computed curve seems to use too. $k_T(B)$ is
  reference 23's factor for fins turned together; for cant, whose load turns the other way on the
  opposite fin, it isn't derived.
- *Moments about the body's axis.* Faster than sound Barrowman's appendix A takes each strip's
  moment about the fin's root. HPR Sim takes it about the axis, $\xi = r_t + y$, as his subsonic eq.
  3-27 and 3-35 do. About the root the Arcas Robin's forcing would be about half. Its load sits
  25 mm (0.98 in) from the root and 53 mm (2.1 in) from the axis.
- *Limits on the input.* HPR Sim refuses a cant past its limit of 15°, where a fin stalls and the linear model
  means nothing. It also refuses a cant on a single fin, whose sideways push it doesn't carry.
- *Pitch and yaw keep the local-flow damping.* A flight's pitch and yaw damping come from each
  part's own local flow ([ADR-011][adr-011]); coefficients would count it twice.
- *No target was set for the comparisons.* The roadmap asked for the forcing to be compared with
  the measured roll effectiveness, and set no bar. The numbers are reported as they are ([ADR-031][adr-031]).

What it leaves out:

- The roll forcing near Mach 1.5 reads high: linear theory's load rises as $1/\beta$ toward Mach 1,
  and the Arcas Robin's measured forcing doesn't. Barrowman found the same for the Tomahawk
  sounding rocket ("the theoretical value at $M = 1.5$ is no good", [B67] p. 66).
- The damping reads high faster than sound, most near Mach 1.5 (+27.5% against NOL's wind tunnel). Near Mach 1.5 the likely cause (an inference, not shown) is that linear theory's load rises as $1/\beta$ toward Mach 1 faster than the fins' does, as the forcing does. The fins' thickness, 8% of the diameter, is unlikely to be the cause: what evidence there is says a thickness term would raise the damping.
- No committed measurement checks roll below Mach 1.5. Measured sets there put the damping 24.5% to 200% high ([research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/basic-finner-roll-damping-below-mach-1-5.md), §3); [#1033](https://github.com/nrdptel/fusionspace-eridanus/issues/1033) adds one at Mach 0.22.
  A flight with canted fins warns of it, and past Mach 1.5 of
  [#1348](https://github.com/nrdptel/fusionspace-eridanus/issues/1348) too
  ([the roll warnings](../VALIDATION.md#the-roll-and-earth-rate-warnings)). The spin the fins
  drive reads low below Mach 1.5; near it, which way isn't settled.
- A fast spin at low airspeed meets the fins at angles past stall, where the linear damping no longer holds. Valetudo spinning at 17 rad/s at 5 m/s (16 ft/s) meets the air 23° off at its fin tips.
- The angle of attack: the measured roll effectiveness changes by up to 13% between 0° and ±4°
  (TN D-4014 Fig. 14). HPR Sim's is the same at every angle. A single fin's roll from its normal
  force, the body's own roll, and fins' airfoil sections are not modeled.

### A fin set behind another

On a rocket with one fin set behind another, HPR Sim's margin reads high. On the one model tested at low speed it
read about 1.3 to 2.0 calibers high near 0°. So HPR Sim gives such a margin from a **low end**, which comes first, such
as `0.41 to 1.92 calibers`. No published method is ready to size the loss below Mach 1. The low end rests on two
wind-tunnel tests and a theory for slender fins. It isn't a bound: a rocket unlike the tested ones may have less.

A lifting fin turns the air behind it downward ([downwash](../glossary.md#downwash)). A booster's fins fly in the
air the sustainer's have turned, so they meet it at a smaller angle and lift less than they would
alone. Barrowman's method adds the sets up as if each flew alone. The set at the tail then counts for
too much, which puts the [center of pressure](../glossary.md#center-of-pressure-cp) too far aft and the
[margin](../glossary.md#stability-margin) too high: the side that flatters.

**The share a rear set keeps.** The share $\eta$ is what the rear set adds to the lift behind the front
one, over what it adds to the bare body:

$$
\eta = \frac{C_{L\alpha}^{\,\mathrm{both}} - C_{L\alpha}^{\,\mathrm{front}}}
{C_{L\alpha}^{\,\mathrm{rear}} - C_{L\alpha}^{\,\mathrm{body}}}
$$

At 1 it lifts as if alone, as the sum takes it. Two reports give it. C. E. Grigsby (NACA RM L51J15, 1952) measured each of
those four slopes on 28 models at Mach 1.62. Hagerty's 1975 student paper
([our reading](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hagerty-tunnel-lift.md)) tested a two-stage
model rocket at low speed. He ran no model with the rear set alone, so his shares are over the 20.6 per radian Barrowman's
method gives it. Near 0° they come to:

| Kind of pair | Least share | Greatest share | Used share | Tested by |
|---|--:|--:|--:|---|
| In line, and any pair not named below | 0.039 | 0.59 | 0.03 | Hagerty, Mach 0.03 to 0.09; Grigsby, Mach 1.62 |
| Turned 45°, four fins and four | 0.61 | 0.87 | 0.30 | Grigsby, Mach 1.62 |

*In line,* the share used is the least of all, rounded down. It is Hagerty's, a fit to a graph read by eye: 0.04 ± 0.08, one
standard error. So the booster's fins may have added nothing, which would take 0.14 calibers more off that model's margin.
Grigsby's pointed fins kept 0.41 or more in line. They were tested at Mach 1.62 alone, so they take 0.03 too.

**What theory adds.** For slender fins Jones's rule (NACA Report 835) lets the front set's wake trail straight back as a flat
sheet. The sheet cancels everything inside the front set's own span, so a rear set keeps only the lift of what reaches past it.
Call that reach $e$: the semispan $s$ from the axis, less a term for the body's radius $r$ there, $e = s - r^2/s$. The rule
then leaves the rear set

$$
\eta_J = 1 - \left(\frac{e_{\mathrm{front}}}{e_{\mathrm{rear}}}\right)^2
$$

On Hagerty's model that is 0.289, and the least share is 0.039. The share measured there is 0.25 under the rule's, the
most any fell under it. The low end takes that off, rounded up to 0.26, wherever it uses the rule:

- **A rear set that spans wider** keeps $\eta_J - 0.26$ where that is more than 0.03. For fins in line that starts where the
  rear set's $e$ is 1.19 times the front one's. With $e$ twice the front set's, the rule's share is 0.75 and the
  set keeps 0.49. It takes flat fins in both sets and no fewer behind than ahead. With more sets ahead, all their fins count
  together, those at one angle once. Behind more fins than its own, a set can keep less than the rule says.
- **Four fins turned 45° behind four** keep 0.30. By this project's own working from the same rule, a set of the same span keeps
  0.56, and 0.56 less 0.26 is 0.30. That is half the least share Grigsby measured, on purpose. His tests were at Mach 1.62, and at
  7° to 9° two of the models fell to about 0.52, by our reading of his second report (NACA RM L52H05, Figs. 5 and 12). The turn
  must be within 1° of 45°, and the rear set at least as wide as the front one, within 1%.

Any other pair takes the share in line, 0.03: tube fins, three fins behind four, or three behind three turned 60°.

**The low end of the margin.** Each rear set's normal force is multiplied by its share, and the margin worked
out again. With two or more rear sets, the set at the tail is cut first, then the next one forward as
well, and so on. The least margin of these is the low end. A set far enough forward holds the
margin down, so cutting it would raise the margin, and it is left whole. The
[least plane](metrics.md#stability-margins) is found again for the low end.

*Worked example.* Hagerty's two-stage model, its lengths taken from the kit:

| Part | Normal-force slope (per rad) | Center of pressure from the nose (in) |
|---|--:|--:|
| Nose and its shoulder | 1.72 | 1.2 |
| Upper fins | 14.27 | 20.87 |
| Booster fins, as if alone | 20.59 | 25.49 |
| Summed | 36.59 | 22.54 |
| Booster fins at a share of 0.03 | 0.62 | 25.49 |
| Summed at the low end | 16.61 | 18.99 |

The body is 1.75 in across. Between the two summed centers of pressure lie 2.03 calibers, so a margin the sum puts at 2 calibers
is none at the low end.

**How well it does.** All 56 of Grigsby's measured margins lie between the two: above the low end and below the sum. So do six fits of
Hagerty's one lift test. Those six are weaker evidence. His report measured no moment, so each center of pressure is worked out
from the lift, on the kit's stations. From [the committed comparison](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/fins-in-line.json),
near 0°, with each range rounded outward:

| Model | Readings or fits | Rear set's share | Low end reads low by (calibers) | Sum reads high by (calibers) |
|---|--:|--:|--:|--:|
| Hagerty, two-stage, in line, Mach 0.03 | 6 | 0.03 to 0.19 | 0.06 to 0.72 | 1.31 to 1.97 |
| Grigsby, rectangular fins in line, Mach 1.62 | 12 | 0.05 to 0.33 | 0.20 to 1.23 | 1.28 to 2.59 |
| Grigsby, pointed fins in line, Mach 1.62 | 12 | 0.41 to 0.59 | 1.14 to 1.89 | 0.60 to 1.41 |
| Grigsby, rectangular fins turned 45°, Mach 1.62 | 20 | 0.61 to 0.84 | 0.82 to 1.37 | 0.32 to 0.79 |
| Grigsby, pointed fins turned 45°, Mach 1.62 | 12 | 0.74 to 0.87 | 1.03 to 1.60 | 0.13 to 0.55 |

The shares were set from these same models, so the table shows only that the rule holds on them. Hagerty's lowest fit clears the
low end by less than its own error: one standard error lower, the measured margin would be 0.35 calibers under. His model's drawing is lost, and
the report's sketch puts the two sets 4 in apart, where the kit's stations put them 5. A closer pair makes the sum read less high.

**What it leaves out.**

- **Three fins.** Every tested model had four fins in each set. Nothing was measured on three behind three, the usual hobby stack. In line its
  share is 0.03, or more if its rear set spans wider, as four fins' is.
- **The speeds between.** From Mach 0.09 to 1.62 no test of two like fin sets was found that gives a share near zero angle of attack. Tests of two other
  layouts, at Mach 0.6 to 1.2, are in [the survey](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/tandem-fin-downwash.md).
  A pair keeps one share at every Mach number.
- **Wider rear sets.** No share was measured in line with the rear set over 1.17 times as wide as the front one. The rule for them
  is theory with one model's error taken off.
- **A body that narrows between the sets.** The rule takes each set's reach at its own body radius. Over a narrowing body the front
  set's wake spreads, so a wider rear set keeps a little less than the rule says.
- **Angle.** The shares are for small angles. In line, a rear set keeps more at larger ones: a third at 23° on
  Hagerty's model, and about 0.85 at 12° on one of Grigsby's. Turned 45° it keeps less at 7° to 9°, as above.
- **Ring tails.** Eight more of Grigsby's models have a ring for a tail. HPR Sim has no ring fin, so they are left out. Their shares, 0.37 or more
  in line and 0.48 or more turned, are above the ones used.
- **The flight.** It flies the sum, not the low end. Flown on its low end, a rocket that stands can turn over under power ([the
  decision][adr-498] flies one). A
  flight on [an imported normal-force table](#the-normal-force-from-rasaero-ii) has no low end, as the table
  speaks for the whole rocket.
- **Sets side by side.** Two flat fin sets at one station on one stage aren't one behind the other
  ([#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325)).

### Pods

A [pod](../glossary.md#pod) is a body beside the airframe: a side pod, or an outboard motor pod
([the design page's *Pods*](design.md#pods)). HPR Sim gives each pod the forces its parts would have
on the airframe, once per pod, and adds them to the airframe's. **No measured flight checks it.**
The formulas are checked against hand-worked numbers. They are also checked against OpenRocket
24.12 on six *probe designs*, small designs written only to test pods ([pod designs against OpenRocket](../decisions-and-roadmap.md#m1-13c2)). Five carry pods of bodies, fins, a tail cone, winglets or motors, and one is the same airframe without pods. Below Mach
0.81, HPR Sim's apogee is within 2% of OpenRocket's, and its
[stability margin](../glossary.md#stability-margin) within 0.002
[calibers](../glossary.md#caliber). What the pods change agrees to 0.6 percentage points
of apogee (table below). That shows the two codes compute the same thing, not that either is right. Both leave out how the pods and the body disturb each other's flow, whose size is given
below. Faster than sound a pod keeps slender-body theory's slope, which nothing checks.

**The rule.** A pod's nose cones, transitions and tubes are
[Barrowman's](../glossary.md#barrowmans-method) bodies, as on the airframe ([B67] eq. 3-65, [N09]
eq. 3.19). A part whose cross-section grows from $A_{\mathrm{fore}}$ to $A_{\mathrm{aft}}$ has the slope
$C_{N\alpha} = 2(A_{\mathrm{aft}} - A_{\mathrm{fore}})/A_{\mathrm{ref}}$, on the rocket's reference area $A_{\mathrm{ref}}$. [Bodies of revolution](#bodies-of-revolution) gives its center of pressure. Each pod adds that once:

- **Normal force.** $N$ pods add $N$ times one pod's slope and moment, at the part's station along
  the rocket. The pod's first part steps up from nothing, as the airframe's nose does. So a pod that starts with a tube gets no slope from its flat front. Faster than sound, a pod keeps
  [slender-body theory](../glossary.md#slender-body-theory)'s slope, since the shock-expansion
  method ([Bodies faster than sound](#bodies-faster-than-sound)) covers the airframe alone.
- **Body lift.** Each pod's [body lift](#body-lift), Jorgensen's crossflow term, uses the pod's own planform and [fineness](../glossary.md#fineness-ratio) (its length over its largest diameter), not the airframe's.
- **Fins on a pod.** A pod's fin set is turned with its pod: pod $k$ at roll angle $\varphi_k$ holds fin
  $j$ at $\theta_j + \varphi_k$. Each fin takes its share of the flow as an airframe fin does
  ([Fins](#fins)). The fin-fin factor (how a set's fins shade each other) counts one pod's fins.
  The body's interference with the fins, $K_T(B)$, is the pod tube's: 1 for the tube of no radius
  a pod of winglets hangs from.
- **Drag.** Each pod adds its own drag buildup ([Drag](#drag)): friction on its surface, with the body form factor at its own fineness. It has its nose's or shoulder's pressure drag, its steps, its boattails and its own base, the last part's aft area. A pod's fins, lugs and buttons drag once
  per pod too. The [Reynolds number](../glossary.md#reynolds-number) stays the rocket's, as for
  every part ([N09] §3.4).
- **Motors in pods.** Any number of pod sets may hold motor mounts. A burning motor changes no
  base's drag, its own pod's or the airframe's ([The flat base](#the-flat-base)).
- **Roll.** In HPR Sim a pod adds no rolling moment of its own (but see *A single pod's moments*
  below); it damps a roll. Rolling at $p$, a part at distance $\rho$ from the axis crosses the air
  at $p\rho$, so it meets it at the angle $p\rho/V$. Its normal force acts about the axis with the
  arm $\rho$. That gives, for each pod's body part, a roll damping
  ([Roll: forcing and damping](#roll-forcing-and-damping)) of $C_{lp} = -2 C_{N\alpha} \rho^2/d^2$, on the
  reference diameter $d$. A pod's fins damp as the airframe's fins do, with each strip's distance
  taken from the rocket's axis. A fin whose root is $\rho_0$ out along its span has its strips at
  $\rho_0 + y$.

**Where the forces act.** The flight engine applies each pod part's force on the rocket's axis at
its station. For two pods or more, spaced evenly, the pods' offsets add to zero. So the forces on the axis turn the rocket in pitch and yaw as they would at the pods. What an offset adds, to first
order, is roll damping, which HPR Sim adds as above, and a pitch damping from the pods' drag. Pitching at $q$, a pod $\rho$ off the pitch plane meets the air $q\rho$ faster or slower on either side. So its drag changes by as much and pitches back. That is $C_{mq} \approx -2 C_{D,\mathrm{pod}} \sum \rho^2/d^2$ (the pitch
moment per unit pitch rate, $C_{D,\mathrm{pod}}$ one pod's drag coefficient, the sum over the pods). $C_{mq}$ is about −0.15 on the worked example below. HPR Sim leaves it out. The airframe's own pitch damping from its fins is $-2 C_{N\alpha,\mathrm{fins}}\,\ell^2/d^2$, with $\ell$ the fins' distance from the center of gravity. It is of order $-10^3$ on such a rocket.

**Worked example.** The tests' rocket is the `finned_rocket` of `hpr-aero`'s tests. It has a 0.25 m (0.82 ft) ogive nose and 0.7 m (2.3 ft) of tube 27 mm (1.1 in) in radius. A 0.05 m (0.16 ft) boattail leads to a 22 mm (0.87 in) tail tube 0.3 m (0.98 ft) long. Its four fins have 0.12 m (0.39 ft) root chord, 0.05 m (0.16 ft) tip chord and 0.06 m (0.20 ft) span. The sweep is 0.07 m (0.23 ft). It carries three pods 40 mm (1.6 in) from its axis, starting 0.35 m (1.1 ft) aft of the nose tip. Each is a cone 0.05 m (0.16 ft) long on a tube
0.2 m (0.66 ft) long, both 10 mm (0.39 in) in radius. So each pod's fineness is $0.25/0.02 = 12.5$. At Mach 0.3,
Reynolds number $5 \times 10^6$ per meter:

| rocket | one cone's slope, per rad | its CP, m | rocket's normal-force slope, per rad | rocket's CP, m aft of the tip | zero-lift drag coefficient | pods' share of drag coefficient | roll damping coefficient $C_{lp}$ |
|---|--:|--:|--:|--:|--:|--:|--:|
| without pods | | | 12.374 | 1.0662 | 0.518 | | −35.215 |
| with three pods | 0.2743 | 0.3833 m (1.258 ft) | 13.197 ($+3 \times 0.2743$) | 1.0237 | 0.66 | 0.0074, 0.0127, 0.0592, 0.0625 | −36.118 (−0.903) |

One cone's slope is $2(10/27)^2$ per radian and its center of pressure $0.35 + \tfrac23 \cdot 0.05\,\mathrm{m}$. The pods' share of drag is the cones' friction and pressure, then the tubes' friction and base. Their share of roll damping is $-2 \cdot 0.2743 \cdot 3 \cdot 0.04^2/0.054^2$.

The pods move the center of pressure about 43 mm (1.7 in), 0.79 [calibers](../glossary.md#caliber),
forward, and add 27% to the drag, by the unrounded coefficients. The test `the_aero_page_s_pod_example` holds this table to the
digits printed, and its zero-lift drag coefficients to four decimals. The tests `a_pod_adds_its_bodies_slopes_once_per_pod`,
`a_pod_s_body_lift_takes_its_own_fineness`, `a_pod_drags_once_per_pod`,
`a_pod_s_base_keeps_its_drag_under_power`, `a_pod_s_bodies_damp_the_roll`,
`a_pod_s_fins_turn_with_their_pod` and `a_pod_s_fins_are_the_pod_s_turned_with_it` hold the rules to hand-worked values. They hold the fins' damping to Barrowman's strips summed by hand over two pods with a
fin pointing each way. In the flight engine's tests,
`pods_damp_the_spin_of_canted_fins_by_their_cones` flies [Valetudo](../glossary.md#example-rockets)
with three pods and canted fins: it spins to the balance the pods' damping predicts, to 1e-6.

**Against OpenRocket.** The six probe designs are written by
[`pod_probes.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/pod_probes.py).
Each is an airframe with a 0.2 m (0.66 ft) conical nose on 0.6 m (2.0 ft) of tube 60 mm (2.4 in) across. It has three fins, an AeroTech H128W and one set of pods. The pods are about 0.3 m (0.98 ft) long and 20 mm (0.79 in) to 32 mm (1.3 in) across. They stand 5 mm (0.20 in) to 10 mm (0.39 in) off the airframe. The winglets hang from pods of no length at its surface. Every
outside part is set to OpenRocket's *regular paint* finish, 60 µm roughness. OpenRocket 24.12 flies
them straight up in calm air, and HPR Sim flies the same files
([HPR Sim's flights against OpenRocket's](../format/ork.md#the-simulators-flights-against-openrockets)). In
such a flight the apogee and the largest speed test the drag and the mass. The normal force enters
only through the margin, which both codes take as the rocket leaves the rod. *Pods'
change* is the difference from `pods-none`, the same airframe with no pods, so it shows the pods'
own share in each code. Each percentage is worked from the flight report's unrounded apogees, not the
rounded ones in the table:

| probe | its pods | apogee, OpenRocket | HPR Sim's apogee, % from OpenRocket | pods' change of apogee in OpenRocket, % | pods' change of apogee in HPR Sim, % | margin, OpenRocket | margin, HPR Sim |
|---|---|---:|---:|---:|---:|---:|---:|
| `pods-none` | none | 780 m (2,560 ft) | −0.70% |  |  | 2.76 cal | 2.76 cal |
| `pods-bodies-3` | three: a cone and a tube | 663 m (2,175 ft) | −1.32% | −14.53% | −15.07% | 2.36 cal | 2.36 cal |
| `pods-fins-2` | two: a cone, a tube, three fins | 614 m (2,014 ft) | −1.15% | −20.93% | −21.29% | 2.65 cal | 2.65 cal |
| `pods-fins-tail-4` | four: a cone, a tube, four fins, a tail cone | 533 m (1,749 ft) | −0.49% | −31.28% | −31.14% | 2.47 cal | 2.47 cal |
| `pods-winglets-2` | two of no length, two fins each | 700 m (2,300 ft) | −0.78% | −9.84% | −9.92% | 2.62 cal | 2.62 cal |
| `pods-motors-2` | two: a cone, a tube, three fins and an H128W each | 880 m (2,890 ft) | −0.86% | +12.98% | +12.79% | 2.99 cal | 2.99 cal |

`pods-motors-2` flies an H128W in each of its two pods and none in the airframe, twice the impulse. It has 0.35 kg of nose ballast instead of 0.15 kg, so its change is not its pods' alone. HPR Sim's
largest speed is 0.03% to 0.34% above OpenRocket's, its margin 0.0011 to 0.0014 calibers above OpenRocket's, which the table's two decimals don't show. The pods' change of margin agrees to 0.0004 calibers. The launch masses agree within 0.0001%.
The test `pod_designs_are_within_5_percent_of_openrocket` holds every probe within 5% of
OpenRocket's apogee and largest speed, the bar every flight against OpenRocket is held to
([ADR-076][adr-076]). It also holds each margin within 0.005 calibers, and the pods' change within
1 percentage point of apogee and 0.005 calibers. Those bounds were set after these numbers were
measured, tight enough to catch a broken pod rule. A pod fin's body interference taken on the
airframe's radius would move a margin by some 0.04 calibers. The whole table is in the
[committed report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md#pod-probes).

The first probes stated no surface finish. HPR Sim flew them 6.0% to 7.3% high because the two programs' defaults differ. OpenRocket reads a part with no finish as regular paint, 60 µm. HPR Sim's reader gave it HPR Sim's own default,
20 µm, and now reads it as OpenRocket does ([issue #216](https://github.com/nrdptel/fusionspace-eridanus/issues/216), which gives the
run). The probes now state their finish.

One private design flies with pods too: `C02`, an anonymized design of the library
([HPR Sim's flights of the private designs](../format/ork.md#the-simulators-flights-of-the-private-designs)).
Its pods hold only a launch lug each, on a tube of no length, so they add the lugs' drag and
nothing else. Over its 5 configurations HPR Sim's apogee is −2.64% to +0.87% from OpenRocket's. 3 of them are compared with an OpenRocket flight whose parachute opened before apogee, including the +0.87%. Of OpenRocket's own pod examples, *Pods-\-airframes and winglets* flies, its cockpit fin
read on the nose cone
([fins on a nose cone](../format/ork.md#fins-on-a-nose-cone-or-a-transition)). Every apogee is 1.08% to 2.83% below OpenRocket's, with the margin 0.071 to 0.076 calibers above it, the flattering side
([#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325),
[#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326)). *Pods-\-powered with recovery deployment*
flies since [M4.5i](../decisions-and-roadmap.md#m4-5i), as saved since [M4.5k](../decisions-and-roadmap.md#m4-5k). As saved, the design weighs its rail buttons' screw heads and takes each of its two pod sets' motors off that set's own pods ([ADR-168][adr-168]). With
only the sustainer's motor it reads 1.97% below OpenRocket's apogee, and with only the booster's
motors 3.57% below. Its staged flight reads 53.82% high. The sustainer is unstable when the air
crosses it edge-on to its two-fin strake set. It turns over before apogee in OpenRocket. In HPR Sim
its fins' force grows faster than the angle ([fins at large angles](#fins-at-large-angles)), so it
settles at an angle to its path and climbs
([HPR Sim's flights against OpenRocket's](../format/ork.md#the-simulators-flights-against-openrockets)).
No logged flight checks either.

**What neither code models.** OpenRocket documents no pod model of its own. On the probes its answer is HPR Sim's. Neither code
turns the flow around the body, then. On `pods-fins-2` the upwash beside the body (below) would add
about a third to the pod fins' force. So the limits below are both codes' limits, and the agreement
above cannot size them. The probes do not test a single pod (each has two or more) or a pod faster than Mach 0.81. Nor do they test a rocket flying at an angle of attack, so not a pod's body lift, which is zero straight into the air. Nor do they test airframe and pod motors burning together, or a roll: none has canted fins,
and neither code's roll is compared.

**Left out, and how large it may be.**

- **The body's flow around the pods, and theirs around it.** The airframe turns the crossflow
  around itself, so a pod beside it meets the air at a different angle. In potential flow past a cylinder of radius $a$, consider a point at distance $r$, at the angle $\theta$ from the crossflow's direction. It meets the crossflow at $\alpha(1 - (a^2/r^2)\cos 2\theta)$ along it and $-\alpha (a^2/r^2)\sin 2\theta$ across it. At $\theta = 90^\circ$ the first is NACA Report 1307's upwash $\alpha(1 + a^2/y^2)$ ([PNK57] p. 4 eq. 15). For
  three pods or more, spaced evenly, both average to zero, and the first-order change cancels.
  For one or two they do not. On the worked example's pods, $a^2/r^2 = 0.46$. So a pair's cones
  lift up to 46% more or less, by roll angle, and push sideways by up to as much. HPR Sim leaves
  this out. Interference drag is left out as well. Barrowman leaves it out for fins ([B67] p. 62, "No interference drag effects are
  considered") and Niskanen for the whole rocket ([N09] §3.4).
- **A single pod's moments.** One pod's drag acts off the axis and pitches the rocket; its normal
  force, and its fins', act off the axis and roll it. HPR Sim applies them on the axis, so it drops
  those moments ([issue #213](https://github.com/nrdptel/fusionspace-eridanus/issues/213)). The worked example with one pod has drag coefficient 0.0472 at 40 mm (1.6 in). With a one-caliber margin, the pitch moment would trim the rocket at about

  $$
  \begin{aligned}
  \frac{0.0472 \cdot 0.04}{12.65 \cdot 0.054} &= 0.0028\,\mathrm{rad} \\
  &= 0.16^\circ.
  \end{aligned}
  $$

  Which way that moves the flight turns with the pod's side against the wind and the rail's tilt. So the apogee or the drift may read low. A flight with one pod off the axis warns of it
  ([the flight-path warnings](../VALIDATION.md#the-flight-path-warnings)). Two or more pods stand
  evenly round the axis, so their moments cancel.
- **The interference on a pod's fins' roll damping.** HPR Sim takes the pod tube's roll-damping
  factor $k_R(B)$ on the whole sum. The part that comes from the pod's offset is the pod moving
  sideways, whose factor is closer to the normal force's $K_T(B)$. For a fin whose span equals
  the tube's radius ($\tau = 2$), $K_T(B)$ is 1.5 and a rectangular fin's $k_R(B)$ 1.33
  ([Fins](#fins), [Roll: forcing and damping](#roll-forcing-and-damping)). So that part may be
  some 10% too small; no test sizes it. On a pod of no radius, winglets' usual pod, both are 1
  and nothing is lost.
- **A pod inside the airframe.** Nothing checks that a pod clears the airframe
  ([#206](https://github.com/nrdptel/fusionspace-eridanus/issues/206)); a pod sunk into it still gets its
  whole slope, friction and base.
- **Canted fins on a pod** are refused: their roll forcing about the rocket's axis is not
  modeled. So is a pod's tube of no length with a radius, a flat disc the drag buildup has no
  term for.

### Tube fins

A [tube fin](../glossary.md#tube-fin) set is a ring of short open tubes around the airframe, in
place of flat fins. HPR Sim flies each tube as an **annular wing** (a ring wing). That is a wing bent round into a tube, which lifts when the air meets it at an angle.

**Only its parts are validated: no tube fin rocket's margin has been checked against a measured
flight.** The one weak measurement of the tubes' center, Avecilla's 1997 blower-jet test of four small
models ([the NAR reports note, §1](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/tube-fin-nar-reports.md#1-avecilla-stability-of-tube-fins-naram-39-1997-a-measured-cp)),
can't tell HPR Sim and OpenRocket apart ([#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228)). The ring wing's slope is within 3% of five rings measured in a wind tunnel,
which were thick and cambered, not paper tubes. What the tubes do to each other and to the body is
not modeled. Nothing measures it, and theory predicts more lift than HPR Sim gives
([#234](https://github.com/nrdptel/fusionspace-eridanus/issues/234)).

The model came with [M2.2e9](../decisions-and-roadmap.md#m2-2e9) ([ADR-099][adr-099], tube fins
flown as ring wings).

On OpenRocket's *Tube fin rocket* HPR Sim's center of pressure is 1.07
[calibers](../glossary.md#caliber) forward of OpenRocket's. That misses the quarter caliber
[Loft lesson L19](../decisions-and-roadmap.md#l19) asks for, and nothing measured says which code
is nearer ([below](#tube-fins-against-openrocket)).

**The normal force.** A ring wing of diameter $d$ and length $L$ lifts about twice as much as a
flat wing of span $d$ and chord $L$. A long, thin ring lifts twice what a solid body of its diameter
would. This is because it turns the air inside it as well as the air around it. Hoerner (1965, p. 7-13) gives $L = q d^2 \pi \alpha$ for a ring of small aspect ratio. HPR Sim takes Weissinger's formula for a thin ring
(1955, as quoted by Wagner 2021, eq. 15). It runs from the short-ring limit to that long-ring
limit. With $\lambda = L/d$, its lift slope reads as below. At small angles that is its
[normal-force slope](../glossary.md#normal-force-slope), here on the area $d L$, not the
reference area, per radian:

$$
C_{L\alpha} = \frac{\pi^2}{1 + \pi\lambda/2 + \lambda\arctan(1.2\,\lambda)}
$$

$d$ is the tube's mean diameter, its outer and inner radii added. For a paper tube it is within a few per cent of the inner diameter the other choice would give. Fletcher's rings run from
$\lambda = 1/3$ to 3. A longer tube rests on the formula alone, which the tests hold to its long-ring
limit. A set of $N$ tubes takes $N$
times one tube's slope, on the rocket's [reference area](../glossary.md#reference-area).
Faster than Mach 0, it takes Göthert's rule, the same idea as the fins' Prandtl-Glauert factor. The slope is the one a ring $1/\beta$ times longer would have, over $\beta = \sqrt{1 - M^2}$. That leaves the
long-ring limit unchanged and scales the short-ring limit by $1/\beta$.

**The center of pressure.** Fletcher measured where the lift of five rings acts (NACA TN 4117,
1957, Fig. 8, at Mach 0.13). HPR Sim reads it against the ring's aspect ratio $A = d/L$,
times $\beta = \sqrt{1 - M^2}$ to allow for the air's compressibility, interpolated in straight lines:

| aspect ratio $A = d/L$ | aerodynamic center, fraction of $L$ aft of the leading edge |
|---|--:|
| 0 | 0 (theory) |
| 1/3 (thick ring) | −0.11 (left out) |
| 2/3 | 0.143 |
| 1 | 0.203 |
| 1.5 | 0.253 |
| 3 | 0.355 |

The table ends at $A = 3$, Fletcher's shortest ring. Below
$A = 2/3$ the line runs to the leading edge at $A = 0$. That end point comes from
[slender-body theory](../glossary.md#slender-body-theory), in which a long, thin ring's lift all
appears at its front edge. Hoerner and Borst assume the same of the air turned inside an open tube. They say it turns "at or near the rim of the inlet" (Hoerner and Borst 1985, p. 19-16). They
write that they "do not have suitable experimental results at hand" on how an axial duct changes a
slender body's lift and moment.

Fletcher's $A = 1/3$ ring is left out, a judgment. Its center sits ahead of its
leading edge. Fletcher puts that down to its low aspect ratio: such a ring behaves more like a
slender body of revolution than the others (p. 4). That this would not carry over to a paper
tube is HPR Sim's inference, untested. His rings had a Clark Y section 11.7% of the chord thick,
all of it outside a straight bore. At a chord of three bores that wall is 0.35 of the bore thick, so about two thirds of the ring's frontal disc is wall. A paper tube's is a few per
cent. His thinner rings may carry some of the same forward shift. On
the worked example below, the margin at rod clearance is:

| center rule | margin (calibers) |
|---|--:|
| Fletcher's $A = 1/3$ point taken | 0.29 |
| the line to the leading edge (HPR Sim's) | 0.79 |
| OpenRocket | 1.87 |

The 0.29 holds Fletcher's −0.11 for every ring below $A = 1/3$. The design file isn't in the
repository, so a test rebuilds the rocket from committed records and prints both margins
(`tube_fin_rocket_margin_with_fletchers_low_ring_center`). It takes the tubes from the OpenRocket
probe record's entry for this rocket, the nose and body as OpenRocket gives them, and the center
of gravity from the OpenRocket comparison's flight. It first checks that the rebuilt center of
pressure, with HPR Sim's line, is within 0.005 calibers of that flight's. Only then does it take
Fletcher's point instead.

**The drag.** Friction takes the inside and the outside of every tube, $2\pi L\,(r_o + r_i)$ per
tube,
at the rocket's skin-friction coefficient ([Drag](#drag)). The wall's front ring,
$\pi(r_o^2 - r_i^2)$ per tube, takes a square fin edge's pressure drag. That is a blunt face at the front and
base drag behind ([Drag](#drag), eqs. 3.90 and 3.92).

**Refused.** HPR Sim refuses these cases rather than guess:

- Mach 0.8 and faster. No source covers tube fins near the speed of sound, where the flow through
  a tube can choke. A flight that reaches it stops with the tube-fin model's error, even on an override table, which still takes the model's tube stations and roll.
- Fewer than three tubes. The body's own flow cancels in the sum only around three or more evenly spaced tubes.
- Solid tubes, with a wall as thick as the radius.
- Tube fins on a pod.
- A ring shorter than a third of its diameter ($A > 3$), past Fletcher's rings.
- Tubes that overlap each other.

A tumbling airframe with tube fins stays refused too ([Recovery](recovery.md)).

**Worked example.** OpenRocket's *Tube fin rocket* has six tubes 76.2 mm (3.0 in) long, of radius
12.395 mm (0.49 in) with a 0.330 mm (0.013 in) wall. They sit on a body of the same radius. Its tubes are just longer than
Fletcher's longest ring, and their center falls on the line below his $A = 2/3$, the judgment
above.

| quantity | value |
|---|---|
| mean diameter $d$ | 24.46 mm (0.96 in) |
| $\lambda = L/d$ | 3.115 |
| Weissinger's $C_{L\alpha}$ on $d L$ | 0.990 per radian, 98.1% of the long-ring limit $\pi/\lambda$ |
| one tube's slope, on the reference area 4.827 cm² | 3.82 per radian |
| the set's, six tubes, at Mach 0 | 22.93 per radian |
| at Mach 0.35, its fastest | 22.96 per radian |
| center, at $A = 1/\lambda = 0.321$ | $0.0689\,L$, 5.2 mm (0.20 in) aft of the leading edge |
| friction area, six tubes inside and out | 145.6 times the reference area |
| wall area | 0.315 times the reference area |
| drag at Mach 0.2, friction and wall | 0.741 and 0.310, of the rocket's 1.680 |
| OpenRocket 24.12's slope for the set, at every Mach number | 37.85 per radian |
| OpenRocket's center, to Mach 0.5 | $0.25\,L$, 19.05 mm (0.75 in) aft of the leading edge |

**Against OpenRocket.** The *Tube fin rocket* is in the
[flight report](../format/ork.md#the-simulators-flights-against-openrockets). Flown on HPR Sim's own drag, its
apogee is 294 m (963 ft) against OpenRocket's 283 m (928 ft), 3.78% above it by the unrounded apogees. On OpenRocket's recorded drag,
HPR Sim's apogee came within 0.03% of OpenRocket's when it was last flown so ([ADR-097][adr-097]). So the net gap is the drag's,
though parts of it could cancel, and the rest of the flight agrees. OpenRocket's per-component
drag, read through its public API but not kept as a record, points to where. These are leads
for [#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228), not measurements the repository
reproduces:

- The nose, the body and the lug take 0.63 in HPR Sim's total and 0.60 in OpenRocket's, as HPR Sim's
  flat base now reads higher ([The flat base](#the-flat-base)).
- The tube fins take 1.18 in OpenRocket's total and 1.05 in HPR Sim's.
- The gap was 6.95% before [ADR-491][adr-491]. Keeping the whole base while the motor burns, as
  OpenRocket does, closed 2.3 points of it. That part is gone.

**HPR Sim's tube-fin drag probably reads low.** OpenRocket refined its tube-fin drag against
measured flights of two tube-fin rockets. A table in a comment on the change that last revised
it ([openrocket#2066](https://github.com/openrocket/openrocket/pull/2066)) has seven flights in five motor cases. OpenRocket's apogee is within −2% to +5.2% of the measured one, and high in
four of the five. HPR Sim has checked itself
against no measured flight, and a code-to-code gap is not a measurement. Still, that is evidence
OpenRocket's drag is the nearer of the two here.
[#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228) holds the search for a measured source.

<a id="tube-fins-against-openrocket"></a>**The center of pressure against OpenRocket.** The
[stability margin](../glossary.md#stability-margin) differs more. At rod clearance, the moment the
rocket leaves the launch rod, HPR Sim's margin is 0.79 calibers and OpenRocket's 1.87. Almost all of
that gap is the center of pressure: HPR Sim's is 1.07 calibers forward of OpenRocket's. The two
centers of mass differ by 0.002 calibers. The tube fins' center of pressure against OpenRocket is recorded in [ADR-102][adr-102].

OpenRocket 24.12's answers for tube fins are kept as a
[fixture](../glossary.md#reference-value-and-fixture),
[`openrocket-tube-fin-aero.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/openrocket-tube-fin-aero.json),
written by
[`tube_fin_aero.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/tube_fin_aero.py).
It holds OpenRocket's slope and center for the tubes and for the whole rocket, at five Mach
numbers. It covers the *Tube fin rocket* and 14 [probe designs](../glossary.md#probe-design), each
changing one thing: the tubes' length, count, radius or wall. The test
[`tube_fin_cp_against_the_oracle_measured_and_pinned`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-validate/src/openrocket.rs)
reads the same probes with HPR Sim and pins all 70 gaps. The record shows:

- The two codes agree on the probes' geometry and on the nose and body. Given OpenRocket's slope
  and center for the tubes, HPR Sim's rocket has OpenRocket's center of pressure within 0.01
  calibers. So the whole gap is the tubes'.
- OpenRocket's tubes lift 1.26 to 1.86 times what HPR Sim's ring wings do, at every Mach number.
- Its lift per tube is the same whatever the number of tubes, so it models no interference that
  changes with the count. Slender-body theory with the body included predicts one, and it falls
  as tubes are added. An estimate is taken 0.005 tube radii from the body and still rises as that
  gap closes. The theory gives at least 1.96 times the lift of the same number of isolated
  rings for three tubes of 6 mm (0.24 in) radius. Six tubes of that radius give at least 1.57
  times the lift of six isolated rings. Six touching each other give at least 1.13
  ([the estimate, #234](https://github.com/nrdptel/fusionspace-eridanus/issues/234))
  ([evidence row G27](../evidence.md#g27)). OpenRocket's lift on the 6 mm (0.24 in) probes is
  1.73 times the long-ring limit of isolated rings: below the estimate for three tubes. For six,
  the same estimate taken closer, and carried on to contact, is about 1.65, a little below
  OpenRocket's.
- An independent solve reproduces that estimate, but nothing has measured it. A source-panel
  solve gives 1.971 for the three 6 mm (0.24 in) tubes against the estimate's 1.96, and is
  within 1% on all six tube sets the estimate gives
  ([the research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/ring-body-interference.md)).
  No measured tube set beside a body was found, so the size isn't bounded. For the three tubes,
  the solve's factor falls from 1.971 at a gap of 0.005 tube radii to 1.40 at 0.25. HPR Sim
  leaves the interference out. If the rise is real, that keeps the stability margin cautious:
  applying it would move the center of pressure aft and raise the margin.
  [Evidence row G27](../evidence.md#g27) waits on a measured tube fin
  ([#679](https://github.com/nrdptel/fusionspace-eridanus/issues/679)).
- OpenRocket puts the tubes' center a quarter of their length aft of the leading edge up to Mach
  0.5. Its maintainers describe that as the subsonic rule its flat fins and tube fins share
  ([openrocket#3262](https://github.com/openrocket/openrocket/pull/3262)).

On the probe built like the *Tube fin rocket*, six tubes 75 mm (3.0 in) long touching the body and each
other:

| Mach | HPR Sim's center of pressure less OpenRocket's, calibers |
|--:|--:|
| 0.05 | −1.04 |
| 0.3 | −1.05 |
| 0.5 | −1.06 |
| 0.6 | −0.36 |
| 0.75 | −0.39 |

The *Tube fin rocket* itself, at rod clearance (Mach 0.056), gives −1.07. Its tubes are 76.2 mm (3.0 in)
long and its nose and body differ a little from the probe's.

From Mach 0.6 the gap shrinks only because OpenRocket 24.12 moves the tubes' center to the
leading edge. Its maintainers call that jump a bug and fixed it after 24.12
([openrocket#3235](https://github.com/openrocket/openrocket/pull/3235)). The jump moves
OpenRocket's own center of pressure on the *Tube fin rocket* 0.73 calibers forward between Mach
0.5 and 0.6. It probably accounts for the five probe results, of 28 from Mach 0.6, that come
within the lesson's quarter caliber.

On that probe at Mach 0.05, giving HPR Sim's tubes
OpenRocket's center but keeping their slope moves HPR Sim's center of pressure 0.50 calibers
aft. Giving them OpenRocket's slope but keeping HPR Sim's center moves it 0.53 calibers aft. Up to
Mach 0.5, every probe's gap is between 0.42 and 3.0 calibers.

HPR Sim keeps its model. Fletcher's measured center moves forward, as a share of the ring's length,
as a ring gets longer.
Nothing measured supports OpenRocket's quarter length or its extra lift. HPR Sim's own center for
this rocket is unmeasured too: its tubes ($A = 0.32$) are longer than every ring Fletcher
measured. With his $A = 1/3$ ring left out, their center comes from HPR Sim's line from $A = 2/3$ to
the leading edge. Placed as his thick $A = 1/3$ ring's instead, it would give a margin of 0.29.
Neither code's margin has been checked against a tube-fin rocket in flight. The one weak
measurement, a blower-jet test of four small models, can't tell them apart, so which margin is
nearer is open ([#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228)). Until then, check a tube-fin design in
both programs and treat the smaller of the two margins as the more cautious estimate. It is not
a bound: the thick-ring reading above gives a smaller one still.

**What it leaves out:**

- How the body and the tubes change each other's flow. Slender-body theory predicts that they
  raise each other's lift, but HPR Sim applies no interference factor
  ([#234](https://github.com/nrdptel/fusionspace-eridanus/issues/234)).
- The gaps between tubes and body, and the drag where they meet.
- How the flow through a tube develops, or [chokes](../glossary.md#choke). The model takes it as unchoked up to Mach 0.8,
  whatever the tube's length. Angle of attack, the gaps between the tubes and the body and
  separation at the lip may choke a tube sooner, by an amount no source bounds
  ([#767](https://github.com/nrdptel/fusionspace-eridanus/issues/767)).
- A thin tube's measured center of pressure.

The rocket's own crossflow, $R^2/s^2$ around a tube $s$ from its axis, turns with twice the roll
angle. It sums to zero over three or more tubes evenly spaced, which is why the model takes three
or more. That is a first-order derivation, not a measurement. It takes the body's flow at each
tube's center and leaves out the rest of their effect on each other.

**The warnings.** A flight with tube fins warns of two issues by number, at any speed
([ADR-426][adr-426], the tube fin warnings): one on HPR Sim's own normal force, one on its own
drag. A drag table or model of the flight's own drops the second. A normal-force table of its own,
from `FlightBuilder::normal_force_table` in Rust, drops the first and warns of #672 in its place
([the stability warnings](../VALIDATION.md#the-stability-warnings),
[the drag warnings](../VALIDATION.md#the-drag-warnings)). The stability warning, [#679](https://github.com/nrdptel/fusionspace-eridanus/issues/679), says
no measurement of a tube fin's normal force was found, and one weak one of its center of pressure,
so the margin may read low, or high by 0.50 calibers on the worked
example (0.79 against the 0.29 of Fletcher's longest ring) or more. It names #228, under which the
one weak measurement of a tube fin's center is discussed, and #234, the body's interference left
out. The drag warning,
[#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228), says the drag may read low: a near
twin of the worked example, flown five times without drag inserts (blades set in some tubes to add
drag), reached apogees that put its drag coefficient near 2.5, on the body's cross-section, against HPR Sim's 1.68 ([the NAR reports](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/tube-fin-nar-reports.md)). Both name #767,
the choking above ([the stability warnings](../VALIDATION.md#the-stability-warnings)).

### The normal force from RASAero II

A flight can use another program's normal force and center of pressure in place of HPR Sim's own.
Today it is [RASAero II](../glossary.md#rasaero-ii), read from the table it exports.
Use it to fly two programs on the same aerodynamics, so a difference between them comes from
something else. Or use it to fly RASAero II's numbers faster than sound, where HPR Sim's own normal
force is less tested ([Fins through Mach 1](#fins-through-mach-1)).

> **How far to trust it.** Another program's computed values, read from its export.
>
> - **The reading matches the file.** On the export for
>   [Calisto](../glossary.md#example-rockets), every one of its 4,999 rows at 2° and 4° comes back
>   from HPR Sim's table to 2e-16.
> - **Only up to Mach 0.75 on real data.** Only one real export has been flown, Calisto's
>   ([evidence row G19](../evidence.md#g19)). Faster than that, unit tests alone check the table.
> - **Past the export's last angle, and at 0° faster than Mach 1.3, HPR Sim assumes.**
>   In the one export tested, whose last angle is 4°, the values past it probably give too much
>   force at Mach 3 and above.

The 0° column, which HPR Sim works out, agrees at 15 Mach numbers
with the reading made for [M1.8a](../decisions-and-roadmap.md#m1-8a). A rocket on a table swings
in pitch and yaw as the small-angle equations of motion predict for the table's slope and center of pressure.
The assumptions past the export's last angle and at 0° fit RASAero II's viscous part through
Mach 1.3. Faster, that part grows much more slowly with the angle.

A flight on a table warns of [#672](https://github.com/nrdptel/fusionspace-eridanus/issues/672), that the margin may read high or low, in place of
HPR Sim's own normal-force warnings ([the stability warnings](../VALIDATION.md#the-stability-warnings)).

Three parts are HPR Sim's choices, not RASAero II's:

- the damping, which stays HPR Sim's own;
- the normal force past the export's largest angle of attack (4° in the one export tested);
- the slope at 0°, where the export's normal force is zero.

In code, two calls take a file to a flight:

1. [`NormalForceTable::from_rasaero_csv`](../api/hpr_aero/table/struct.NormalForceTable.html#method.from_rasaero_csv)
   reads the text.
2. [`FlightBuilder::normal_force_table`](../api/hpr/flight/struct.FlightBuilder.html#method.normal_force_table)
   flies it, with the flight's warnings, [#672](https://github.com/nrdptel/fusionspace-eridanus/issues/672) among them; on a simulation of your own,
   [`Simulation::with_normal_force_table`](../api/hpr_sim/flight/struct.Simulation.html#method.with_normal_force_table)
   does. Each one's documentation has a worked program.

Neither the `hpr` command nor the Python module takes a table. The table is checked on one real export, to
Mach 0.75, so it stays in the Rust library until a second real export is flown
([evidence row G19](../evidence.md#g19)).

The decisions are in the record on normal-force overrides, [ADR-032][adr-032]. The milestone is
[M1.8d](../decisions-and-roadmap.md#m1-8d).

#### What the export holds

RASAero II's Aero Plots screen exports a table to CSV (File, Export, To CSV File; [RAS] p. 76).
There is one row for each Mach number and [angle of attack](../glossary.md#angle-of-attack)
(`Alpha`, in degrees). The Calisto export has rows at 0°, 2° and 4°. HPR Sim reads five of the
columns:

| column | what it is |
|---|---|
| `Mach`, `Alpha` | the Mach number, and the angle of attack in degrees |
| `CN` | the normal-force coefficient at that angle |
| `CN Potential` | the part of `CN` from potential flow (the air treated as smooth and without friction), which grows in step with the angle |
| `CP` | the center of pressure, in inches ([RAS] p. 13) measured from the nose tip (p. 114) |

`CN` also holds a viscous part, `CN Viscous`. It is the extra push, from the air's friction, of
the air flowing sideways across the body. RASAero II takes it from Jorgensen's method ([RAS] p. 55). RASAero II adds it from Mach 0.91 in Calisto's export, and moves the center of pressure forward with
the angle. HPR Sim's own [body lift](#body-lift) does both at every speed, sized from Jorgensen's method
too. From Mach 0.91 through Mach 1.3 the viscous part grows
exactly as $\sin^2\alpha$: at 4° it is $(\sin 4^\circ/\sin 2^\circ)^2 = 3.995$ times its value at 2°. Faster, it grows
more slowly: 3.90 times at Mach 1.5, 3.16 at Mach 2, 1.73 at Mach 3 and 1.05 at Mach 4. The export's `CNalpha (0 to 4 deg)` and `CP (0 to 4 deg)` columns
repeat its 4° values on every row; HPR Sim doesn't read them.

#### How the simulator reads it

HPR Sim builds one column for each angle in the export. Each column holds $C_N/\alpha$ (the normal force
over the angle, per radian) and the center of pressure, both against Mach number.

- **At a positive angle**, $C_N/\alpha$ is `CN` over the angle in radians.
- **At 0°**, `CN` is zero, so it can't be divided. HPR Sim takes `CN Potential` at the smallest
  positive angle, over that angle. The potential part grows in step with the angle: in Calisto's
  export its $C_N/\alpha$ is the same at 2° and 4° to 2e-15. Through Mach 1.3 the viscous part grows as
  $\sin^2\alpha$, so it adds no slope at 0°. Faster, the export doesn't show how it starts from 0°, and
  leaving it out of the slope is an assumption.
- **The center of pressure** is converted from inches to meters at 0.0254 m (0.083 ft) to the inch. It
  stays measured from the nose tip, as HPR Sim's stations are
  ([station](../glossary.md#station)). So the design must start at the same nose tip as the
  RASAero II file. A table is refused if its center of pressure lies outside the rocket, ahead of its nose or behind its tail. The check runs at each of its Mach numbers up to 5 (where a flight stops). Such a center is the sign of a length in the wrong unit.
- **Reference area.** RASAero II's coefficients are on the body's largest cross-section ([RAS]
  p. 72). HPR Sim records that and rescales them to the rocket's own
  [reference area](../glossary.md#reference-area), when that is something else. For a rocket of
  several stages, export the whole stack ("Sustainer plus Booster" or "All Stages"): HPR Sim flies
  the whole stack.

A flight looks up the table at its Mach number and angle of attack:

- Within one column, the values are linear in Mach number. Outside a column's range the end
  values hold, and the lookup says so.
- Between two columns, $C_N/\alpha$ and the center of pressure are linear in the angle. Then
  $C_N = (C_N/\alpha)\cdot\alpha$ comes back exactly at each column's angle. Between them it is a part in step
  with the angle plus one in its square. That is RASAero II's own shape through Mach 1.3 ($\alpha^2$ is within
  0.2% of $\sin^2\alpha$ to 4°), and an assumption faster than that.
- **Past the largest angle** $\alpha_n$, the normal force splits in two. The linear share is the
  slope at 0° times $\alpha_n$, at the 0° center of pressure. The share grows as $\sin\alpha$, as a
  small-angle slope does. So a table's fins never stall, where HPR Sim's own do
  ([Fins at large angles](#fins-at-large-angles)). The rest of the force, with the
  rest of the moment, grows as $\sin^2\alpha$. This is the form of the air crossing the body that HPR Sim's
  [body lift](#bodies-of-revolution) also takes ([G] p. 1; [N09] eq. 3.26). The force and center
  of pressure are continuous at $\alpha_n$, and the force is zero when the air comes from the tail.
  Two limits keep this sensible for any table. The rest's center of pressure is held within the
  rocket. And a table whose $C_N/\alpha$ falls with the angle has no rest: its whole force grows as
  $\sin\alpha$, so the force never turns round. Neither limit makes a jump as the Mach number changes.
  Either way this is an assumption, and the lookup reports it.

**A worked example.** Take an export with invented numbers. At Mach 1, `CN Potential` is 10 per radian times the angle. `CN Viscous` is 0.03 at 2° and 0.12 at 4°. The center of pressure is
50, 49 and 48 inches at 0°, 2° and 4°. These are the numbers in the CSV reader's unit test,
`reads_a_rasaero_export_by_angle_of_attack`.

| angle | normal-force coefficient `CN` | $C_N/\alpha$, per rad | center of pressure |
|---|--:|---|--:|
| 0° | 0 | 10.000 (`CN Potential` at 2° over 2°) | 1.2700 m (4.167 ft) |
| 2° | 0.37907 | 10.8594 | 1.2446 m (4.083 ft) |
| 3° (looked up) | 0.59110 | 11.2892, halfway between 2° and 4° | 1.2319 m (4.042 ft) |
| 4° | 0.81813 | 11.7189 | 1.2192 m (4.000 ft) |
| 10° (past the table) | 2.4815 | 14.2180 | 1.1662 m (3.826 ft) |

At 10°, $\sin 10^\circ/\sin 4^\circ$ is 2.4893. The linear share, 10 × 0.069813 = 0.69813 at 1.2700 m (4.167 ft),
grows to 1.7379. The rest, 0.12 at 0.9237 m (3.031 ft, the station that gives the 4° moment), grows by
$2.4893^2$ to 0.7436. Together they make 2.4815 at 1.1662 m (3.826 ft): the center of pressure moves forward
with the angle, as RASAero II's does. The first draft scaled the whole 0.81813 by 2.4893 at
1.2192 m (4.000 ft) instead. That gave 2.0366, 18% less force, with the center of pressure 5.3 cm (2.1 in) further aft. That
reads the rocket as more stable than the viscous part makes it.

#### In a flight

The flight takes the table's normal force at the center of mass's airflow and applies it at the
table's center of pressure.

The export has no damping, so HPR Sim keeps its own ([Rigid-body flight](flight.md)). The table
gives the force as if the rocket weren't turning. When it turns, each part meets the
air at a slightly different angle, and HPR Sim adds that difference: it is the damping. When the
rocket isn't turning, the difference is exactly zero.

The flight still stops at Mach 5, where HPR Sim's own parts, which give the damping, end. The table
gives no side force: RASAero II's rockets are symmetric.

#### How it was checked

| check | result | where the numbers are |
|---|---|---|
| Calisto's export, every row at 2° and 4° read again apart from the library | 4,999 rows; `CN` within 3e-16 relative, `CP` exact; columns at 0°, 2° and 4° of 2,500, 2,500 and 2,499 Mach numbers, from Mach 0.01 to 25 (to 24.99 in the last column) | [`normal-force-override.json`][override-fixture] |
| The 0° column at 15 Mach numbers against the reading of the export made for [M1.8a](../decisions-and-roadmap.md#m1-8a), the normal force through Mach 1, which [`normal-force-vs-mach.json`][mach-fixture] holds | the same to 1e-12 relative. That reading applies the same 0° rule, so this checks the reading, not the rule | both files |
| [Valetudo](../glossary.md#example-rockets) at 100 m/s (328 ft/s) on a table of 1.5 times HPR Sim's slope with the center of pressure 5 cm (2.0 in) further aft, against the small-angle equations of motion, in pitch and in yaw | period 1.104077 s against 1.104073 s, within the test's 3e-5 (1.44965 s on HPR Sim's own); the decay within 0.03%, the test's bound 1% | `hpr_sim::tests::pitch_oscillation_follows_a_normal_force_table` |
| Tables of HPR Sim's own normal force flown in a crosswind: every 0.5° and every Mach 0.01, and at 0°, 2° and 4° only, where the flight uses the continuation past 4° | apogee within the test's 5 cm (2.0 in) of HPR Sim's own flight for the first. For the second, within 10 cm (3.9 in) of a flight whose fins follow $\sin\alpha$ as the continuation does, and 5 m (16 ft) to 8 m (26 ft) from one with the fins' curve | `hpr_sim::tests::a_table_of_hpr_s_own_normal_force_flies_as_hpr_does` |
| The continuation past the last angle: a table shaped as RASAero II's (a part linear in the angle, one as $\sin^2\alpha$), and random tables | the $\sin^2\alpha$ part continues to 1e-12; the force never turns round, the center of pressure stays within the rocket, and nothing jumps as the table's values change with Mach number | `hpr_aero::table::tests` |
| Calisto from a 5.2 m (17 ft) rail at 85° in a 5 m/s (16 ft/s) crosswind, up to Mach 0.745: on the export, on HPR Sim's own normal force, and on HPR Sim's own as a table at the export's angles | the export: apogee 0.20 m (0.67 ft) above HPR Sim's own, both near 2,810 m (9,220 ft), and 3.5 m (11 ft) less far into the wind. HPR Sim's own as a table moves it 0.12 m (0.38 ft) down and 1.6 m (5.1 ft) further into the wind. That is the table's method, apart from its numbers: past 4° its fins never stall. Each flight spends 2.0 to 2.2 s past 4° before apogee | [`normal-force-override.json`][override-fixture] |

The Calisto flights show how much the change matters. They are not a check of accuracy: nothing
measured flew. `cargo xtask aero` writes the fixture from the export, which isn't committed, and
checks it again wherever the export is present. CI has no copy of the export. There, a test checks
that the fixture's 0° values agree with the ones committed for
[M1.8a](../decisions-and-roadmap.md#m1-8a), and flies the 15-point table again.

[override-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/normal-force-override.json
[mach-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/normal-force-vs-mach.json

What it leaves out:

- **No real export has been flown through Mach 1.** Calisto peaks at Mach 0.75. The reader's unit
  tests cover the transonic columns.
- **Past the export's largest angle**, the split continuation is HPR Sim's assumption. In a 5 m/s (16 ft/s)
  crosswind Calisto flies past 4° for about 0.3 s just after leaving the rail (up to 7.9°). In that crosswind it flies past 4° again for the last 1.9 s before apogee, as it slows below 30 m/s (98 ft/s). Its export has no viscous part below
  Mach 0.91, so Calisto's flights use only the linear share. The flights on tables of HPR Sim's own normal force are the ones that grow a rest as $\sin^2\alpha$. From Mach 3, where RASAero II's viscous part
  grows far less than $\sin^2\alpha$ does between 2° and 4° (1.73 times at Mach 3, 1.05 at Mach 4), the $\sin^2\alpha$ share probably gives too much force.
- **The nose tip** can't be checked from the export beyond the refusal above. A design that
  starts somewhere else gets a shifted center of pressure, with no warning.
- **Only RASAero II's layout is read.** A table from anywhere else can be built in code with
  [`NormalForceTable::new`](../api/hpr_aero/table/struct.NormalForceTable.html#method.new).

## Drag

Code: [`hpr_aero::drag`](../api/hpr_aero/drag/index.html) (the terms),
[`AeroModel::drag`](../api/hpr_aero/model/struct.AeroModel.html#method.drag) and
[`AeroModel::buildup_components`](../api/hpr_aero/model/struct.AeroModel.html#method.buildup_components)
(their sum over a rocket), [`hpr_aero::table`](../api/hpr_aero/table/index.html) (override tables),
[`hpr_design::Finish`](../api/hpr_design/finish/enum.Finish.html) (roughness).
Decisions: [ADR-009][adr-009] (drag buildup, surface finishes and override tables). Extra sources:

- **[B67] ch. 4** (pp. 43–62): the friction, roughness and leading-edge formulas Niskanen adopts,
  and Table 4-1 of roughness heights (p. 46, after Hoerner p. 5-3).
- **[N09] §3.4** (pp. 41–53) and appendix B (pp. 106–110). [TD] reprints the same drag equations
  and tables unchanged.

On this page $C_{D0}$ is the zero-lift [drag coefficient](../glossary.md#drag-coefficient): the drag with the air straight along the axis, divided by $q A_{\mathrm{ref}}$.
[Recovery](recovery.md#drag-area) uses the same symbol for something else: a parachute canopy's
drag coefficient on its [nominal area](../glossary.md#nominal-area).

Drag is built up term by term. Skin friction acts over the whole surface. Pressure drag acts on
noses and shoulders (here, a transition that widens toward the tail) and on boattails (one that
narrows). Base drag acts on the flat aft end and fin pressure drag on the fins' edges. Parasitic drag acts on launch lugs and rail buttons ([N09] eq. 3.75, 3.97). Each pressure, base and parasitic term acts on its own area:

$$
C_{D0} = C_{D,\mathrm{friction}} + \sum_T \frac{A_T}{A_{\mathrm{ref}}}\,(C_{D\bullet})_T
$$

The axial coefficient is $C_A = C_{D0}\, f(\alpha)$.

| symbol | meaning | unit |
|---|---|---|
| $C_{D0}$ | the zero-lift [drag coefficient](../glossary.md#drag-coefficient): the drag with the air straight along the axis, divided by $q A_{\mathrm{ref}}$ | none |
| $C_{D,\mathrm{friction}}$ | its skin-friction part | none |
| $A_T$, $(C_{D\bullet})_T$ | the area one pressure, base or parasitic term $T$ acts on (a nose's base, the fins' front edges), and its coefficient on that area | m², none |
| $C_A$, $f(\alpha)$ | the axial coefficient (the drag along the axis at an angle of attack), and the factor that turns $C_{D0}$ into it | none |
| $R$, $V$, $L$, $\nu$ | the [Reynolds number](../glossary.md#reynolds-number), the airspeed, the rocket's length and the air's kinematic viscosity | none, m/s, m, m²/s |
| $R_s$, $R_{\mathrm{crit}}$ | the surface's roughness height, set by its finish; the Reynolds number above which roughness, not $R$, sets the friction | m, none |
| $C_f$, $C_{fc}$ | the skin-friction coefficient, before and after its correction for Mach number | none |
| $f_B$ | the body's [fineness ratio](../glossary.md#fineness-ratio): its length over its largest diameter | none |
| $A_{\mathrm{body}}$, $A_{\mathrm{fins}}$ | the areas friction acts on (see *Friction on the axial projection*) | m² |
| $t$ | a fin's thickness | m |
| $\varphi$ (nose and shoulder row) | the joint angle between the surface and the axis where a nose or shoulder meets the next component: 0 for a smooth joint, $\pi/2$ for a step. Not the flow roll | rad |
| $\gamma$, $l$, $d_1$, $d_2$ | a boattail's length $l$ over its drop in diameter, from $d_1$ at its fore end to $d_2$ at its aft end | none, m |
| $(C_{D\bullet})_{\mathrm{base}}$ | the base drag coefficient (the *base* row) | none |
| $q_{\mathrm{stag}}/q$ | the pressure rise where the air comes to rest on a blunt face, over $q$; 1 at low speed | none |
| $\Gamma_L$ | a fin's leading-edge sweep | rad |
| $N t s$ | the fins' frontal area: fin count × thickness × span | m² |
| $r_{\mathrm{ext}}$, $r_{\mathrm{int}}$, $l/d$ | a launch lug's outer and inner radii, and its length over its outer diameter | m, none |
| square, rounded, airfoil | a fin's cross-section: constant thickness with square edges; semicircular leading and trailing edges; or a NACA four-digit symmetric airfoil | |

| term | formula | area | source |
|---|---|---|---|
| Reynolds number | $R = V L/\nu$, $L$ nose tip to aft end of the last body component | | [N09] eq. 3.12, pp. 19–20 |
| skin friction | $1.48 \times 10^{-2}$ for $R < 10^4$; $1/(1.50 \ln R - 5.6)^2$ to $R_{\mathrm{crit}}$; $0.032\,(R_s/L)^{0.2}$ from it | | [N09] eq. 3.78–3.81, [B67] eq. 4-4–4-8 |
| roughness limit | $R_{\mathrm{crit}} = 51\,(R_s/L)^{-1.039}$ | | [N09] eq. 3.79, [B67] eq. 4-7 |
| compressibility | $C_f\,(1 - 0.1\,M^2)$ for $M < 1$; $C_f/(1 + 0.15\,M^2)^{0.58}$ turbulent and $C_f/(1 + 0.18\,M^2)$ rough (not below turbulent) above | | [N09] eq. 3.82–3.84 |
| friction drag | below the table | body: $\pi A_{\mathrm{plan}}$; fins: both sides | [N09] eq. 3.85 |
| nose, shoulder | $0.8\sin^2\varphi$ at rest, $\varphi$ the joint angle at the aft end; through Mach 1 as under *Drag through Mach 1*; a step up as under *Steps in radius* | base area; increase in area | [N09] eq. 3.86–3.87, appendix B; [GW73] |
| boattail | to Mach 0.8, $(C_{D\bullet})_{\mathrm{base}}$ × 1 ($\gamma \le 1$), $(3 - \gamma)/2$, 0 ($\gamma \ge 3$); $\gamma = l/(d_1 - d_2)$; faster, as under *Boattails faster than sound*; a step down as under *Steps in radius* | decrease in area | [N09] eq. 3.88; [762] Fig. 5-122; [GW73] |
| base | $0.15\,(1 - M^2)^{-1/8}$ to Mach 0.82, 0.1725 to Mach 0.9, a straight line to 0.238 at Mach 1.05, then $0.25/M$ ([The flat base](#the-flat-base)); behind a boattail, times its base-pressure ratio: $d_B/d_1$ to Mach 0.8, then *Boattails faster than sound* | aft base, motor burning or not | [P86] Table 4(a); [H52] Fig. 8; [N09] eq. 3.94, p. 50; [S61] p. 11; [762] Fig. 5-141 |
| fin leading edge | square: $0.85\,q_{\mathrm{stag}}/q$; rounded, airfoil: $(1 - M^2)^{-0.417} - 1$ (to Mach 0.9), $1 - 1.785(M - 0.9)$ (to Mach 1), $1.214 - 0.502/M^2 + 0.1095/M^4$; times $\cos^2\Gamma_L$ | $N t s$ | [N09] eq. 3.89–3.91, B.2 |
| airfoil fin past Mach 1 | $2.204\,(t/c)$ of the airfoil's leading-edge row, plus $\tfrac{16}{3}(t/c)/\max(\sqrt{M^2 - 1},\ \tan\Gamma_L)$, from Mach 1.2; a straight line from Mach 1 ([below](#airfoil-fins-faster-than-sound)) | $N t s$ | [DATCOM] eqs. 4.1.5.1-n and -o |
| fin trailing edge | square: $0.12 + 0.13\,M^2$ below Mach 1, $0.25/M$ above; rounded: half that; airfoil: 0 | $N t s$ | [N09] eq. 3.92–3.94 |
| stagnation pressure | $q_{\mathrm{stag}}/q = 1 + M^2/4 + M^4/40$ below Mach 1; above, below the table | | [N09] eq. B.1 |
| launch lug | below the table | below the table | [N09] eq. 3.95–3.96 |
| rail button | $0.85\,q_{\mathrm{stag}}/q$ (a rail pin) | side profile | [N09] p. 52 |
| angle of attack | $f = 1 + 0.3(3t^2 - 2t^3)$, $t = \alpha/17^\circ$; $1.3(1 - 3u^2 + 2u^3)$, $u = (\alpha - 17^\circ)/73^\circ$; $-f(180^\circ - \alpha)$ past 90° | | [N09] §3.4.7 (conditions only) |

The friction drag, on the areas in its row:

$$
\begin{aligned}
C_{D,\mathrm{friction}} &= C_{fc}\left(1 + \frac{1}{2 f_B}\right) \frac{A_{\mathrm{body}}}{A_{\mathrm{ref}}} \\
&\quad + C_{fc}\left(1 + \frac{2t}{\bar{c}}\right) \frac{A_{\mathrm{fins}}}{A_{\mathrm{ref}}}
\end{aligned}
$$

The stagnation pressure above Mach 1:

$$
\begin{aligned}
\frac{q_{\mathrm{stag}}}{q} &= 1.84 - \frac{0.76}{M^2} \\
&\quad + \frac{0.166}{M^4} + \frac{0.035}{M^6}
\end{aligned}
$$

A launch lug's coefficient, then the area it acts on:

$$
\begin{aligned}
&\max\{1.3 - 0.3\,l/d,\ 1\} \\
&\quad \cdot 0.85\,q_{\mathrm{stag}}/q, \\
&\pi r_{\mathrm{ext}}^2 - \pi r_{\mathrm{int}}^2 \max\{1 - l/d,\ 0\}
\end{aligned}
$$

- **Roughness.** `hpr_design::Finish` names the fifteen rows of [B67] Table 4-1 (0 to 1,000 µm;
  [N09] Table 3.2 reprints ten) or takes a custom height. The default is "paint in aircraft mass
  production", 20 µm. Each component has its own finish; the Reynolds number and $R_s/L$ use the
  whole rocket's length, as [N09] does ([Loft lesson L12](../decisions-and-roadmap.md#l12)). Loft cited none of its values. Its 60 µm is OpenRocket's "regular paint" ([N09] p. 83), and its 2 µm is [B67]'s sheet-metal row, which [N09] leaves out. Its $1 + 60/f^3 + 0.0025f$ is Raymer's aircraft fuselage form factor, not [N09]'s.
- **Fully turbulent.** The boundary layer (the thin layer of air the skin drags along) is taken as
  turbulent everywhere, never laminar (smooth and layered). [N09] p. 43 found laminar runs changed
  apogee by under 5% and dropped them.
  Eq. 3.81's $R < 10^4$ branch applies first, even on surfaces rough enough that $R_{\mathrm{crit}} < 10^4$.
- **Friction jumps where [N09] does.** Its eq. 3.79 is not where eq. 3.78 and 3.80 cross, so eq. 3.81
  jumps at $R_{\mathrm{crit}}$. The jump is +9% for 60 µm on a 1 m (3.3 ft) rocket (0.00419 to 0.00458). The subsonic and
  supersonic corrections also differ at Mach 1 (0.900 against 0.922 turbulent). HPR Sim keeps the
  published forms, and the tests pin both jumps ([Loft lesson L90](../decisions-and-roadmap.md#l90)).
- **Friction on the axial projection (a departure).** Wall shear (the air's drag on the skin,
  $\tau$ per unit area) acts along the surface. So on an element of area $\mathrm{d}A$ at an angle $\theta$ to the axis, its axial share is $\tau\cos\theta\,\mathrm{d}A$. The body's friction area is $2\pi \int r\,\mathrm{d}x = \pi A_{\mathrm{plan}}$
  rather than the slant surface in [N09] eq. 3.85. On slender noses the difference is small: a tangent ogive
  loses 1.1% of its own friction area at fineness 3 and 2.4% at fineness 2. On a short, steep
  shoulder it removes friction on what is nearly a flat face. So a shoulder's drag tends to a bare
  step's as its length goes to zero ([Loft lesson L15](../decisions-and-roadmap.md#l15)). With the slant surface it would
  stay about $C_{fc}\,\Delta A/A_{\mathrm{ref}}$ above it. No comparison with OpenRocket has sized the
  difference.
- **Steps in radius.** Where one body component meets the next with a different radius, a step up
  is a zero-length shoulder. In open air it would be a flat face ($0.85\,\Delta A$ at rest, rising with Mach as under *Drag
  through Mach 1*). A step down is a zero-length boattail, the base drag of the uncovered area. The wall beside a
  step and the slow air on it leave a part of either, by a measured law ([Steps in radius](#steps-in-radius)). A
  body with no nose cone gets the same flat face on its front. Each is the limit of the
  transition it replaces ([Loft lesson L15](../decisions-and-roadmap.md#l15)), and it is reported with the aft component.
  A step up just behind a step down is sheltered by the step's corner at every speed. An example is a motor retainer behind the step to the motor tube. The shelter depends on how far the step up rises and how much motor tube shows ahead of it. It is gone once the motor tube showing ahead of the step is as long as the step's drop in diameter. This is unmeasured. For a 98 mm (3.9 in) airframe with a 62 mm (2.4 in) retainer, 12 mm (0.47 in) of a 54 mm motor tube shows. There the shelter lowers the $C_{D0}$ of that rocket, drawn without fins, 3% to 5% from Mach 0.3 to 2.5
  ([Boattails faster than sound](#boattails-faster-than-sound)).
- **Boattails.** [N09] eq. 3.88 writes $A_{\mathrm{base}}/A_{\mathrm{boattail}}$ without defining the areas, and p. 48
  says a zero-length boattail drags like "the total base drag". Taking $A_{\mathrm{base}}$ as the aft base
  would count that base twice and leave out the uncovered ring (annulus). So HPR Sim reads both as
  the boattail's decrease in area (Calisto's boattail: 0.052, against 0.046 the other way). The
  joint angle is $\arctan(\mathrm{d}r/\mathrm{d}x)$ at the aft end, $\pm\pi/2$ where a curved transition ends in a blunt tip.
  A lip (a short step up or flare) just behind a boattail or a step down is in its wake at every
  speed. From Mach 0.8 a boattail's drag rises to its supersonic wave drag
  ([Boattails faster than sound](#boattails-faster-than-sound)).
- **Base drag under power** is the whole base's, with nothing taken off for the motor's case or its
  nozzle ([The flat base](#the-flat-base); [Loft lesson L13](../decisions-and-roadmap.md#l13)).
  `DragConditions::thrusting(reynolds_per_m)` says only that a motor burns, which picks a drag
  table's power-on curve where a design has one. The base belongs to the last body component.
  - **The rule before.** Until [ADR-491][adr-491] HPR Sim took the burning motors' cross-section off the
    base, down to zero ([N09] pp. 50–51, after Fleeman's *Tactical Missile Design*). Tests with a jet
    put that 0.11 to 0.30 too low on a base the case nearly fills
    ([#633](https://github.com/nrdptel/fusionspace-eridanus/issues/633)). On one private design's supersonic flight,
    `C06/1`, it alone was worth 31.1 percentage points of apogee. That flight now reads 0.53% below OpenRocket's
    ([a supersonic flight](../format/ork.md#a-supersonic-flight-and-a-cause-in-the-drag)).
  - **OpenRocket 24.12 keeps the whole base too.** A committed probe measures this.
    `validation/oracles/openrocket/base_drag.py` records OpenRocket's base drag on its own
    example designs, the rows while a motor burns against the rows after, in
    `validation/fixtures/ork/openrocket-base-drag.json`. A test in `hpr-validate` holds it
    ([ADR-097][adr-097], the decision on sizing a drag cause). On all 42 of its flights of one
    data branch (nothing separating), the base drag under power is
    exactly the whole base's, to 1e-12. Its coefficient is still eq. 3.94's, with no relief behind a
    boattail, so the two programs' base drags differ by that.
  - **Supersonic pressure drag against OpenRocket.** Faster than sound, the pressure on the nose,
    the fins' edges and any step is mostly [wave drag](../glossary.md#wave-drag). On that flight
    HPR Sim's supersonic pressure drag was about twice OpenRocket's. OpenRocket gave the nose almost
    none well above Mach 1, and the airfoil fins about a quarter of HPR Sim's. The nose's part is
    OpenRocket 24.12's confirmed defect
    ([a tangent ogive past Mach 1](#a-tangent-ogive-past-mach-1-beside-openrocket-2412)). The fins'
    part was HPR Sim's: it charged an airfoil's whole thickness as a blunt edge
    ([Airfoil fins faster than sound](#airfoil-fins-faster-than-sound)). Since the
    [supersonic drag increment](../decisions-and-roadmap.md#m1-14d) the nose is held
    to 24 measurements, and airfoil fins take a published method, 4% and 21% low on the one measured section it was
    checked on, given that section's own edge ([ADR-490][adr-490],
    [#222](https://github.com/nrdptel/fusionspace-eridanus/issues/222)).
- **Fins.** Each fin set is its own term with its own thickness, chord and cross-section, so their
  order doesn't matter ([Loft lesson L11](../decisions-and-roadmap.md#l11)). $\bar{c}$ is the mean aerodynamic chord and $\Gamma_L$
  the leading-edge sweep. The sweep is $\arctan(x_t/s)$ for a trapezoid and the span average for freeform outlines ([N09] p. 50). For an ellipse it is $\pi/2 - \arccos(k)/\sqrt{1 - k^2}$, $k = c_r/(2s)$ (the closed-form
  average, with its $\operatorname{arcosh}$ form for $k > 1$). The drag goes as $\cos^2\Gamma$, whose span average is 6%
  lower than $\cos^2$ of the average angle for an ellipse of $k = 1$. Fin-body interference drag and
  tip vortices are neglected ([N09] p. 41).
- **Launch lugs.** $d$ in eq. 3.95–3.96 is taken as the outer diameter. [N09] p. 52 treats a solid
  rail pin as a lug "with a length equal to its diameter". That fits only the outer diameter ([Loft lesson L14](../decisions-and-roadmap.md#l14)). A row of `count` lugs is `count` lugs. **Rail buttons** follow
  [N09]'s rail-pin rule on their side profile (base and flange at the outer diameter, waist at the
  inner).
- **Angle of attack (derived coefficients).** [N09] §3.4.7 describes, without an equation, a
  two-part polynomial taking 1 at 0°, 1.3 at 17° and 0 at 90°, with zero slope at each. HPR Sim uses
  the unique cubic on each part that meets those four conditions. $C_A$ is positive toward the
  tail. Past 90° the flow meets the tail, and HPR Sim mirrors with the sign reversed,
  $-f(180^\circ - \alpha)$, an assumption that keeps drag opposing the motion. It has not been compared
  with OpenRocket's, whose polynomial may differ.
- **Refusals, not clamps ([Loft lesson L16](../decisions-and-roadmap.md#l16)).** Geometry the terms can't use is an error naming the component. Examples are a lug wall
  thicker than its radius and a button's base and flange taller than the button. Another is a negative roughness,
  which `Rocket::layout` already refuses. A non-finite result is an error too. Large coefficients are
  returned as they are.
- **Override tables** ([`DragTable`](../api/hpr_aero/table/struct.DragTable.html)) replace
  HPR Sim's own $C_{D0}$ with curves of $C_{D0}$ against Mach number from another tool, power-off and power-on. They are read from CSV text in one of two layouts. One is two columns, optionally under a header (RocketPy's curves; `\r\n`, a
  byte-order mark and `01.05` accepted). The other is a header naming the column, with rows at non-zero
  `Alpha` skipped (RASAero II's export: `Mach, Alpha, CD, CD Power-Off, CD Power-On, …`). An
  identical repeated row is skipped; a Mach number repeated with another value, or out of order, is
  refused with its line, not sorted. Tables interpolate linearly and
  hold their end values; `Drag::table` reports any extrapolation. `DragConditions::thrusting`
  selects the power-on curve. A table's `reference_diameter_m`, when set, rescales it to the
  rocket's reference area. The angle-of-attack factor still applies, and an override accepts any
  Mach number. `AeroModel::buildup_components` always reports the buildup, table or not. The
  normal force has a table of its own
  ([The normal force from RASAero II](#the-normal-force-from-rasaero-ii)).

### A part's stated drag coefficient

**A part's or stage's stated drag coefficient flies as OpenRocket 24.12 flies it.** The change it
makes to the rocket's drag is within 0.006 of OpenRocket's on 25 probe designs. The exceptions are lugs and
buttons, up to 0.08, HPR Sim's own lug and button drag being higher. Faster than Mach 0.6, a
nose or a boattail is an exception too. This checks the rule, not the rocket's whole drag, and the stated number
itself is the designer's.

OpenRocket lets a part say its own drag coefficient, in place of the drag its shape gives (the
*Override* tab's drag coefficient, saved as `<overridecd>`). Designers use it for a part whose
drag they measured, and for "hacks". One is OpenRocket's *Base drag hack* example, which hangs a
weightless, dragless cone behind the rocket to make OpenRocket count a second
[base](../glossary.md#base-drag). HPR Sim reads the setting from a `.ork` into
[`DragOverride`](../api/hpr_design/tree/struct.DragOverride.html), a part's or stage's
`drag_override`. OpenRocket's documentation names the checkbox but not what it replaces. So the rule below was measured on 25 probe designs
([`drag_override.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/drag_override.py);
[ADR-167, a part's drag override as OpenRocket flies it][adr-167]).

- The coefficient is on the rocket's [reference area](../glossary.md#reference-area), the same at
  every Mach number. It is counted once per instance: per fin of a fin set, per lug or button.
- It replaces all of the part's own drag: friction, pressure drag, and the base drag of its aft
  face. That covers the rocket's base and a step down to a narrower part behind it. A step up at its fore
  end is its own face too. A step down just ahead of it stays: that is the aft face of the part in
  front.
- With *override for all subcomponents* (the design's `include_children`), the parts attached to
  it have no drag of their own.
- On a part inside the body (an inner tube, a ring, a mass) it does nothing; such a part has no
  drag anyway. On a stage it is added to the rocket's drag, or, covering its children, it is all
  of the stage's drag.
- HPR Sim refuses by name what OpenRocket wasn't measured on. Those are a coefficient on a pod set, on a part
  in a pod, on a tube fin set, or covering a pod set.

**A worked example.** OpenRocket's *Base drag hack (short-wide)* is a nose, a body tube 78.7 mm (3.1 in)
across, and a cone behind it. The 247 mm (9.7 in) cone widens from a point back to the tube's diameter. The
cone is stated at 0. HPR Sim's $C_{D0}$ at Mach 0.3, from the example file:

| term | drag coefficient (without the setting) | drag coefficient (with it) |
|---|---:|---:|
| the cone's friction | 0.030 | 0 |
| the cone's pressure drag, as it widens | 0.020 | 0 |
| the cone's own base, a second base | 0.152 | 0 |
| the tube's base, the step down to the cone's point | 0.152 | 0.152 (the tube's aft face, so it stays) |
| the nose's and tube's friction | 0.062 | 0.062 |
| fins and lug | 0.015 | 0.015 |
| **total** | **0.430** (rounded terms sum to 0.431) | **0.229** |

**Checked against OpenRocket.** On every probe, the change in the rocket's drag from the same
airframe with nothing stated is held to OpenRocket's
([`a_stated_drag_coefficient_moves_the_drag_as_openrocket_s`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-validate/src/openrocket.rs)).
The stated number is the same in both, so what differs is each code's own drag of the parts it
replaces. Four of HPR Sim's rules differ from OpenRocket's on purpose: a cone past Mach 1.2, [a step
in radius](#steps-in-radius), [the flat base's coefficient](#the-flat-base) below Mach 1.05, and the base
behind a boattail. Those differences are worked by hand and taken off first.

| probes | held to | a wrong rule would move it by |
|---|---|---|
| bodies, at every Mach number | 0.0065 (largest 0.0059) | 0.043 or more: a step charged to the wrong part |
| a nose or a boattail stated | 0.0065, up to Mach 0.6 | the same |
| lugs and buttons stated | 0.075 | 0.5: one counted once, not per instance |
| a tube covering its children | 0.0065, less the lugs' and buttons' own gaps | 0.03 or more: a lug or button left uncovered |
| a stage covering its children | $C_{D0}$ exactly 0.5 in both | anything left uncovered |
| fins | 1e-4 | 1.0: three fins counted once |
| a stage alone, an inner part | 1e-9 | none |

Faster than Mach 0.6, the two codes' own drag of a nose and a boattail differs by as much as 0.15 and
0.061. The step up's differs by 0.20 to 0.38 before it is taken off. That is the [drag buildups'](#drag-through-mach-1) difference, not the setting's.

**What it leaves out.** When an aft part is stated, OpenRocket also raises the friction of the
parts left. On the *Base drag hack* example the rise is 6.8% of their friction (about 1% of its $C_{D0}$),
as though the body were shorter. HPR Sim keeps each part's friction as its shape gives it: the parts
are all still there.

**On the example's flights.** With recovery in both, *Base drag hack* reads −2.04% and +0.25% on OpenRocket's apogee on C11-5 and D12-3 motors, and +2.56% on an E12-4 (the report's `descent.apogee_m`, [tabled](../format/ork.md#the-simulators-flights-against-openrockets)). All
three are within 5%. The E12-4 read +7.80% before [ADR-491][adr-491] raised the base's drag. Flown on OpenRocket's
own drag curve then, HPR Sim came within 0.1% of OpenRocket's flight with nothing deployed. So the
gap was in the drag coefficient: by OpenRocket's breakdown, the stubby ellipsoid nose (0.58
[calibers](../glossary.md#caliber) long). OpenRocket gives it 0.064 at Mach 0.3. HPR Sim gives it 0.0008, read off a straight line
between Hoerner's two measured round heads. These are a hemisphere at 0.01 and a longer head at −0.05
([blunt ellipsoids](#blunt-ellipsoids-below-mach-08)). That difference stays. The base's higher
drag now offsets part of it, so a flight within 5% doesn't show that the nose is right. Nothing here measures which program's nose drag is nearer the truth. But the measurement puts a head this long at or below the hemisphere's ([ADR-173][adr-173],
a blunt ellipsoid's measured drag; [#177](https://github.com/nrdptel/fusionspace-eridanus/issues/177)).

### The flat base

The air behind a flat base sits at a lower pressure than the air around the rocket, and that pulls
back on it: the [base drag](../glossary.md#base-drag). Below Mach 1.05 HPR Sim holds its coefficient to measured
bases, coasting and with a motor burning. Faster it is a textbook rule, 17% low at Mach 2, so an apogee there reads
high. The measured bases are wind tunnel and flight models. None is a hobby rocket's. Six of the readings had a solid
motor firing, in a tunnel model 38 mm (1.5 in) across. Code:
[`hpr_aero::drag`](../api/hpr_aero/drag/index.html). Decision: [ADR-491][adr-491].

On the base's own area, at Mach number $M$, the coefficient $(C_{D\bullet})_{\mathrm{base}}$ is:

| Mach number | Coefficient (no unit) |
|---|---|
| to 0.82 | $0.15\,(1 - M^2)^{-1/8}$ |
| 0.82 to 0.9 | 0.1725 |
| 0.9 to 1.05 | a straight line from 0.1725 to 0.238 |
| from 1.05 | $0.25/M$ |

**Worked example.** At Mach 0.6, $1 - M^2 = 0.64$ and $0.64^{-1/8} = 1.057$, so the coefficient is
$0.15 \times 1.057 = 0.159$. On a plain 66 mm (2.6 in) airframe the base is the whole reference
area, so this is what the rocket's $C_D$ gains, with the motor burning or not. Behind a boattail the base keeps a share of
it ([Boattails faster than sound](#boattails-faster-than-sound)).

**Where each piece comes from.**

- **To Mach 0.82:** a full-scale body with a flat base 20.3 cm (8 in) across, held from the side by a strut, so
  nothing stood behind the base ([P86]). It measured 0.1531, 0.1576, 0.1615 and 0.1720 at Mach 0.30, 0.50, 0.71 and
  0.82. The two constants, 0.15 and the power, were chosen on those four points. The rule meets them within 0.003, so they don't test it.
- **To Mach 1.05:** the shape, not the height, of Hart's body in free flight ([H52]). Its base drag is level to Mach 0.9, then
  climbs to a peak of 0.240 at Mach 1.05. So that body doesn't test the rule there.
- **From Mach 1.05:** $0.25/M$, Niskanen's eq. 3.94 after Fleeman, unchanged. It reads 5% under Love's
  correlation of measured bases at Mach 1.5, and 17% at Mach 2 ([Love57]).

**Against the measured bases, coasting.** Each error is HPR Sim's value less the measured. Before is $0.12 + 0.13\,M^2$ to Mach 1,
the rule this one replaced.

| measured base | Mach number | error in the base drag coefficient, before | error in the base drag coefficient, now |
|---|--:|--:|--:|
| the full-scale base, fitted ([P86]) | 0.30 to 0.82 | −0.021 to +0.035 | −0.002 to +0.002 |
| Hart's body with no fins, flown free ([H52]) | 0.7 to 0.95 | +0.028 to +0.071 | +0.007 to +0.027 |
| Hart's body with four fins ([H52]) | 0.7 to 0.95 | +0.067 to +0.102 | +0.046 to +0.054 |
| a cylinder in a small tunnel ([C56]) | 0.6 to 0.9 | +0.049 to +0.086 | +0.033 to +0.043 |
| the last three | 1.0 | +0.032 to +0.080 | −0.002 to +0.046 |
| Hart's two bodies | 1.05 to 1.25 | the same | −0.023 to +0.024 |

So a coasting base with fins just ahead of it may drag up to 0.054 less than HPR Sim says. That is about a third
of HPR Sim's base drag at Mach 0.8. The measurements are loose too. Hart gives his error as up to 0.03 at Mach 0.8, and two flights of
one finned shape differed by up to 0.06. Against MIL-HDBK-762's curve HPR Sim reads 0.016 high at Mach 0.9 and 0.033 at Mach 1.

Those last three bases have a hole in them: a hollow body, a dummy rocket chamber and a nozzle with no flow. A closed one may drag more. Closing
Hart's hole might raise its readings by 0.013 to 0.020, going by his rim. HPR Sim would then read 0.013 low on it at
Mach 0.7 and up to 0.010 high at Mach 0.95
([open bases](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/base-cavity-pressure.md)).

**While a motor burns, the whole base keeps the same drag.** The jet covers part of the base, but it also
pulls the pressure down on the ring around it. Below Mach 1 the tests have the two about cancel, so
long as the jet leaves near the outside air's pressure. Against cold air jets from a cylinder's base ([C56], Fig. 13(a)):

| nozzle exit to base diameter ratio | measured base drag coefficient, at Mach 0.9 | error in HPR Sim's base drag coefficient, at Mach 0.9 | measured base drag coefficient, at Mach 1.1 | error in HPR Sim's base drag coefficient, at Mach 1.1 |
|--:|--:|--:|--:|--:|
| 0.25 | 0.150 | +0.022 | 0.231 | −0.004 |
| 0.45 | 0.155 | +0.017 | 0.327 | −0.100 |
| 0.65 | 0.158 | +0.014 | 0.310 | −0.083 |
| 0.75 | 0.130 | +0.042 | 0.245 | −0.018 |

Until [ADR-491][adr-491] HPR Sim took the motor case's area off the base first. A case filling 0.95 of the base
then left 0.11 to 0.14 too little at Mach 0.9, and 0.21 to 0.30 too little at Mach 1.1.

Those eight are one kind of jet. Across 154 readings of jets, the eight among them, HPR Sim's value is off by more. They leave a flat
base at 0.5 to 1.6 times the outside pressure and at up to Mach 3.5, where seven of nine hobby motors worked out
in the notes sit near sea level.
The last column is the other common rule, the nozzle-exit rule: it takes only the nozzle's exit off the base.

| Mach number | nozzle exit to base diameter ratio | readings | error in HPR Sim's base drag coefficient | root mean square of that error in base drag coefficient | the nozzle-exit rule's root mean square error in base drag coefficient |
|--:|---|--:|--:|--:|--:|
| 0.6 to 0.9 | 0.225 to 0.75 | 39 | −0.071 to +0.067 | 0.035 | 0.061 |
| 0.98 to 1.2 | 0.225 to 0.75 | 49 | −0.130 to +0.114 | 0.060 | 0.128 |
| 2 | 0.2 to 0.6 | 9 | −0.122 to −0.023 | 0.081 | 0.101 |
| 1.6 to 2.4 | 0.75 and 0.8 | 57 | +0.003 to +0.086 | 0.048 | 0.038 |

A hobby motor's exit is 0.19 to 0.68 of a minimum-diameter airframe's base, and less of a wider one's. At those sizes
the whole base is the nearer rule to Mach 1.2, and at Mach 2, where nine readings put HPR Sim 0.02 to 0.13 low. Sonic
jets from an exit half the base across, left out as drawn too small to read well, favor it too from Mach 1.62 to 2.41. Around a wider exit the
rule that takes the exit off is nearer over the last band: from Mach 1.94, not at 1.62.
Six of the 154 are solid motors firing, at Mach 0.9 and 1.2. The rest blow cold gas, nearly all of it air.

**What it leaves out.**

- **A nozzle past Mach 3.5.** On one of Mach 3.8 through a 35° cone, HPR Sim would read from 0.08 low to 0.15 high at
  Mach 0.9. There the nozzle-exit rule is a little nearer ([ADR-491][adr-491]).
- **A slow burn.** The jets' readings start at Mach 0.6. Every burn starts slower than that, and many end there, where no flat base
  with a jet has been checked. One correlation of cold jets puts their suction there above HPR Sim's rule, by up to 5% of
  the thrust ([hot jets](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hot-jet-subsonic-base.md)).
- **The jet's pressure.** Against the outside air's it grows as the rocket climbs, and two of nine hobby motors worked
  out leave at 2.4 and 3.9 times it near sea level. Two hot firings whose jets left at 2.4 and 3.5 times the outside pressure measured 0.114 and
  0.027 at Mach 0.9, well under the rule ([hot jets](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hot-jet-subsonic-base.md)). NACA's RM-10 models measured a base thrust under power
  ([#667](https://github.com/nrdptel/fusionspace-eridanus/issues/667)).
- **How the nozzle is shaped, near Mach 1.** With Mach 2 nozzles of one exit size at Mach 1.1, their jets at the outside pressure, HPR Sim reads
  0.02 high for a 5° cone and 0.11 high for a 25° one. A sonic jet from a hole 0.45 of the base across puts it 0.10 low.
- **A hot jet faster than Mach 1.2.** Every flat-base reading there is cold. On one boattailed base at Mach 1.91, with
  jets at 2.5 times the outside pressure, a hot one left 0.05 less drag than a cold one ([the base under power](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/power-on-base-drag.md)).
- **The fins.** Hart's body with fins read 0.03 to 0.04 lower than the one without from Mach 0.7 to 0.9, though the
  two differ in more than fins. HPR Sim gives a base the same drag with or without them
  ([#68](https://github.com/nrdptel/fusionspace-eridanus/issues/68)).
- **A small motor on a small rocket.** The readings come from other sizes and other jets ([evidence row G14](../evidence.md#g14)).

The readings and their pages are in
[`flat-base-pressure.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/flat-base-pressure.json).
`drag::tests::the_flat_base_reads_near_its_measurements_and_high_before_mach_1` holds the coasting table,
`the_whole_base_reads_nearer_the_jets_than_its_exit_s_ring_or_its_case_s` the 154 readings, and
`the_powered_base_reads_near_cold_jets_measurements_on_a_tight_and_a_wide_airframe` in `fusionspace-hpr-sim` the eight, on two
of its example rockets.
A fin's square trailing edge is not a base of this kind, and keeps the old rule (the table above).

### Drag through Mach 1

Near the speed of sound a nose starts to push shock waves ahead, and the pressure on its
surface climbs: the transonic drag rise. Past Mach 1 this pressure drag, called
[wave drag](../glossary.md#wave-drag), settles
to a value set mostly by the nose's shape and how slender it is. HPR Sim follows Niskanen's method
([N09] §3.4.3 and appendix B, pp. 47–48 and 106–110) for noses, shoulders and steps, except that
from Mach 1.2 a cone takes the exact flow around it and an ogive a measured chart
([ADR-490][adr-490]). The other
terms have faster-than-sound forms in the table above. These are friction's Mach correction,
base drag's rise to $0.25/M$, the fins' leading and trailing edges, and the stagnation pressure on blunt
faces. The code is [`hpr_aero::nose_drag`](../api/hpr_aero/nose_drag/index.html); the decision
record is [ADR-028][adr-028]. How far a nose's drag holds against measured noses is under
[A nose's drag against measured ones](#a-noses-drag-against-measured-ones), and a rocket's against a
wind tunnel under [Verification](#drag-against-the-arcas-robin-wind-tunnel). In the tunnel HPR Sim's drag reads high at every row: least at Mach 1.0 with fins on, most at Mach 0.9.

A nose's or shoulder's pressure-drag coefficient, on the area it adds, has three parts:

- **At rest**, eq. 3.86's $0.8\sin^2\varphi$, with $\varphi$ the joint angle at the aft end (the table above).
  A bare front face has no length, and takes the flat face's $0.85\,q_{\mathrm{stag}}/q$ at every
  Mach number instead (below). A step up takes a measured law, never more than that face
  ([Steps in radius](#steps-in-radius)).
- **From $M_L$**, the Mach number where the transonic formula takes over, a transonic and supersonic value $C_T(M)$.
  $M_L$ is 0.8 or 1 by shape, in the table below. An ellipsoid has its own curve at every Mach number. $C_T$ depends on the shape
  and the [fineness ratio](../glossary.md#fineness-ratio) $f = l/(d_{\mathrm{aft}} - d_{\mathrm{fore}})$. For a nose, $f$ is its
  length over its base diameter. For
  a shoulder, it is its length over its rise in diameter, so a conical shoulder drags like the cone
  with the same surface angle.
- **Between rest and $M_L$**, eq. 3.87: $a M^b + 0.8\sin^2\varphi$, with $a$ and $b$ chosen so the curve
  meets $C_T$ and its slope at $M_L$: $b = C_T'(M_L)\, M_L/\Delta$ and $a = \Delta/M_L^b$. Here $\Delta = C_T(M_L) - 0.8\sin^2\varphi$. Niskanen asks for a curve that doesn't fall and is flat at rest,
  which needs $\Delta > 0$ and $b > 1$; otherwise HPR Sim uses a quadratic (below). With $b$ near 10, as
  for slender cones, the curve stays close to its value at rest until about Mach 0.8.

| shape | $C_T(M)$ | $M_L$ | source |
|---|---|---|---|
| bare front face, and the most a [step up in radius](#steps-in-radius) takes | a flat face: $0.85\,q_{\mathrm{stag}}/q$, at every Mach number | n/a | [N09] eq. B.1–B.2 |
| cone | $\sin\varepsilon$ at Mach 1 with slope $4/(\gamma + 1)(1 - \sin\varepsilon/2)$, $\tan\varepsilon = 1/(2f)$; the exact cone's surface pressure from the join, Mach 1.2 for $f \ge 1.75$; a cubic between, meeting both ends' values and slopes | 1 | [N09] eq. B.3, B.5–B.6; [TM33] |
| tangent ogive | the cone's value and slope at Mach 1; the USAF DATCOM's chart of ogive noses from the same join; a cubic between | 1 | [N09] eq. B.5–B.6; [DATCOM] Fig. 4.2.3.1-61 |
| secant ogive | the cone and the tangent ogive of the same length, averaged with weights $1 - \kappa$ and $\kappa$, times $0.72\,(\kappa - \tfrac12)^2 + 0.82$; $\kappa$ is the tangent ogive's arc radius over this one's (0 for a cone, 1 for a tangent ogive) | 1 | [N09] eq. B.8 |
| power series, parabolic series, Haack series | Stoney's measured curve at fineness 3, $C_3(M)$, scaled to the nose's fineness by $C_0\,(C_3/C_0)^n$, $n = \log_4(f + 1)$, with $C_0$ the flat face's $0.85\,q_{\mathrm{stag}}/q$ | 0.8 | [N09] eq. B.7, B.9; [S61] Fig. 12 |
| elliptical | below Mach 0.8, Hoerner's low-speed forebody drag, interpolated in fineness; from Mach 1.2, Stoney's ellipsoid scaled as above; a straight line between ([blunt ellipsoids](#blunt-ellipsoids-below-mach-08), below) | none: its own curve throughout | [H65] p. 3-12, Fig. 20; [N09] eq. B.9; [S61] Fig. 12; [ADR-173][adr-173] |

Here $\gamma = 1.4$ is the ratio of specific heats of air and $q_{\mathrm{stag}}/q$ the stagnation-pressure ratio of the table above. The fineness scaling is the curve $a/(f + 1)^b$ through a flat face at
fineness 0 and the measured nose at fineness 3 (eq. B.7). Stoney's report suggested that fineness
and Mach number act separately ([N09] p. 108).

**Cones and ogives faster than sound.** The pressure on a sharp cone is the same all over it, and
Taylor and Maccoll's equations give it exactly for air with no friction
([TM33]; HPR Sim already solves them for
[bodies faster than sound](#bodies-faster-than-sound)). The drag on the base area is that pressure
coefficient. HPR Sim reads it from a table of its own solutions. The table differs from them by no
more than 0.5% from fineness 1.75 up, and by as much as 1.3% below it.

A tangent ogive is blunter than its cone at the tip and has no corner at its base. The USAF DATCOM
plots its drag, from tests with slender-body and Newtonian theory beyond them ([DATCOM]
p. 4.2.3.1-11). One curve serves every fineness ratio from 4 up; five more serve fineness 1 to 3.
HPR Sim read the chart at 300 dpi to about ±0.5%:

$$
C_D = \frac{g(\sqrt{M^2 - 1}/f,\ f)}{(f^2 + \tfrac14)\,K_N}
$$

Here $g$ is the chart and $K_N$ a small correction factor for the tip's angle ([DATCOM] Fig. 4.2.3.1-63),
1.016 at 20°. $K_N$ agrees with Newtonian theory's within 0.5%.

The join is at Mach 1.2, the lowest Mach number of the chart and of the measured noses it was
checked against. A nose under fineness 1.75 joins later, up to Mach 1.5 at fineness 1. That leaves a
margin: a cone that steep holds its shock attached from about Mach 1.38.

Before this, HPR Sim gave a cone Niskanen's eq. B.4, $2.1\sin^2\varepsilon + 0.5\sin\varepsilon/\sqrt{M^2 - 1}$,
from Mach 1.3, and a tangent ogive the same. On a slender nose that differs a lot from the exact
cone: it reads 32% above it at fineness 5 and Mach 1.5. Too much drag makes the predicted apogee too low, the
wrong side for an altitude waiver.

**Stoney's curves.** Stoney's 1961 NASA report collected the drag of about 200 bodies flown on
rockets at NASA Langley ([S61]). Its Figure 12 plots the pressure drag of noses of fineness 3
against Mach number. Panel (a) is from flight models, Mach 0.8 to 2.0; panel (b), from a wind tunnel (his ref. 30), to Mach 3.6. No table prints them, so HPR Sim carries them as points read off
a 600-dpi scan of the figure, to about ±0.0015. Each panel's grid is calibrated where the curve runs.
HPR Sim takes panel (a) for the seven shapes it has, and panel (b) for the $x^{1/4}$ and the ellipsoid,
which only it has. Where (a) and (b) overlap, (b)'s von Kármán reads 0.004 to 0.011 higher from
Mach 1.2. Past a curve's last point HPR Sim holds its last value. Panel (b) checks two of those holds. Its von Kármán reads 0.079 to 0.086 from Mach 2.4 to 3.59, against panel (a)'s held 0.079. Its $x^{3/4}$ falls to 0.073 by Mach 3.2, 8% under the held 0.079. Panel (a)'s $x^{1/2}$ is still
rising at its end. The $x^{1/4}$ and the ellipsoid, which panel (b) starts at Mach 1.2, are joined by a
straight line to 0 at Mach 0.8. Every smooth 3:1 nose of panel (a) reads 0 there, so every measured
shape starts at Mach 0.8. An elliptical nose of another fineness draws its own line, after the
scaling, from its low-speed value, held to Mach 0.8
([blunt ellipsoids](#blunt-ellipsoids-below-mach-08)). The points and where each was read
are in the code ([`StoneyNose`](../api/hpr_aero/nose_drag/enum.StoneyNose.html)). A sample of the pressure
drag coefficient, on the nose's base area (panel (a)'s values at Mach 3.0 are its held end values):

| Mach | von Kármán coefficient | L-V Haack coefficient | parabola coefficient | ¾ parabola coefficient | ½ parabola coefficient | $x^{3/4}$ coefficient | $x^{1/2}$ coefficient | $x^{1/4}$ coefficient | ellipsoid coefficient |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 0.9 | 0.000 | 0.000 | 0.000 | 0.000 | 0.015 | 0.013 | 0.000 | n/a | n/a |
| 1.0 | 0.025 | 0.025 | 0.037 | 0.069 | 0.094 | 0.085 | 0.046 | n/a | n/a |
| 1.2 | 0.076 | 0.100 | 0.116 | 0.104 | 0.114 | 0.109 | 0.080 | 0.141 | 0.111 |
| 1.5 | 0.089 | 0.116 | 0.108 | 0.082 | 0.088 | 0.093 | 0.086 | 0.181 | 0.151 |
| 2.0 | 0.079 | 0.112 | 0.107 | 0.081 | 0.086 | 0.079 | 0.090 | 0.216 | 0.158 |
| 3.0 | 0.079 | 0.112 | 0.107 | 0.081 | 0.086 | 0.079 | 0.090 | 0.246 | 0.160 |

Stoney's model numbers: von Kármán 58, L-V Haack 60, parabola 59, ¾ parabola 62, ½ parabola 57,
$x^{3/4}$ 61, $x^{1/2}$ 63.

A shape between two measured ones interpolates between their curves in its parameter, before the fineness scaling ([N09]
p. 108). The parameter is the exponent $n$, $K'$ or $C$ of [Shapes](shapes.md#profiles). A power series $x^n$ runs through a flat face ($n = 0$), $x^{1/4}$, $x^{1/2}$,
$x^{3/4}$ and the 3:1 cone ($n = 1$). A parabolic series runs through the 3:1 cone ($K' = 0$) and the ½, ¾
and full parabolas. A Haack series runs between von Kármán ($C = 0$) and L-V Haack ($C = \tfrac13$).

**Worked example.** A 5:1 von Kármán nose at Mach 1.5. Stoney's 3:1 von Kármán gives 0.0893. The
flat face gives

$$
\begin{aligned}
0.85\,\frac{q_{\mathrm{stag}}}{q} &= 0.85 \times 1.5381 \\
&= 1.3074, \\
\frac{q_{\mathrm{stag}}}{q} &= 1.84 - \frac{0.76}{1.5^2} \\
&\quad + \frac{0.166}{1.5^4} + \frac{0.035}{1.5^6}.
\end{aligned}
$$

The exponent is $\log_4 6 = 1.2925$, so the nose drags

$$
\begin{aligned}
&1.3074 \times (0.0893/1.3074)^{1.2925} \\
&\quad = 0.0407
\end{aligned}
$$

on its base area. The exact 5:1 cone drags 0.0494 there, so the von Kármán's wave drag is 18%
lower. The test `nose_drag::tests::the_guides_worked_example` pins these numbers.

A 3:1 tangent ogive at the same speed: $\sqrt{1.5^2 - 1}/3 = 0.3727$, where the chart reads 1.0152.
The tip's half-angle is 18.92°, so $K_N = 1.0147$, and the nose drags
$1.0152/(9.25 \times 1.0147) = 0.108$ (`nose_drag::tests::a_tangent_ogive_reads_datcoms_chart`).

**Where HPR Sim departs from, or adds to, the source** ([ADR-028][adr-028]):

- **Cones and ogives from Mach 1.2** take the exact cone and the DATCOM's chart in place of eq. B.4
  (above).
- **Short cones and ogives.** Below fineness 1 a cone's bow shock stands off to Mach 1.4 and past it, further the blunter the cone,
  so there is no exact cone to use, and eq. B.6's value at Mach 1 runs toward 1 as the cone flattens. So below
  fineness 1 HPR Sim scales between a flat face at fineness 0 and the whole
  curve of the cone at fineness 1. It does so at every Mach number, as eq. B.9 scales the measured shapes. A shoulder then tends to
  a bare step as it shortens ([Loft lesson L15](../decisions-and-roadmap.md#l15)).
- **Flat faces.** A body with no nose cone is a flat face, and a step up in radius takes at most the same drag
  ([Steps in radius](#steps-in-radius)). It's the blunt
  cylinder's $0.85\,q_{\mathrm{stag}}/q$ at every Mach number. The value is 0.85 at rest, 0.9947 at Mach 0.8, 1.0888 at
  Mach 1 and 1.4118 at Mach 2. Eq. 3.86 "does not take into account the effect of extremely blunt
  nose cones (length less than half of the diameter)" ([N09] p. 47). A step has no length, so eq. 3.86 does not cover it.
  Before [M1.8b1](../decisions-and-roadmap.md#m1-8b1) it was eq. 3.86's 0.8 at every speed.
- **Blunt ellipsoids.** An elliptical nose has its own curve below Mach 1.2, from Hoerner's
  measurement ([blunt ellipsoids](#blunt-ellipsoids-below-mach-08)).
- **Where eq. 3.87 has no solution.** An $x^{1/2}$ nose meets its tube at a small angle, so it has some
  drag at rest. But Stoney's measured $x^{1/2}$ curve is still at 0 at Mach 0.8, so no $a M^b$ can rise
  from the first to the second. Eq. 3.87 needs the transonic value above the value at rest and
  $b > 1$. Where either fails, HPR Sim goes from the value at rest to $C_T(M_L)$ along
  $0.8\sin^2\varphi + \Delta\,(M/M_L)^2$ instead. That curve is continuous, flat at rest, with a kink at $M_L$. Falling, as
  here, it follows Stoney's measurement rather than Niskanen's assumption that the curve doesn't
  fall; the coefficients are below 0.01. Rising, it serves near-flat noses. A power series $x^{0.05}$
  has almost nothing at rest by eq. 3.86, which leaves bluntness out, and rises along it to 0.80
  at Mach 0.8.
- **Refused shapes.** A bulged secant ogive (its arc radius below the tangent ogive's) is outside
  eq. B.8. A Haack series past $C = \tfrac13$ is outside Stoney's data (Niskanen limits it the same way,
  p. 103). The drag buildup refuses both, naming the component, when asked for drag. The model
  still builds, so the normal force, the center of pressure and a drag table work.

#### Blunt ellipsoids below Mach 0.8

This covers an elliptical nose's pressure drag below Mach 1.2 ([ADR-173][adr-173], a blunt
ellipsoid's measured drag). Stoney's ellipsoid curve is 0 at Mach 0.8, and eq. B.9 keeps it 0 at
any fineness. So before, an ellipsoid nearly as blunt as a flat face got no drag below Mach 0.8,
though a flat face gets 0.85. Hoerner measured the forebody pressure drag of round heads on a
cylinder at low speed, from their pressure distributions ([H65] p. 3-12, Fig. 20). HPR Sim now uses it:

- A hemisphere (0.5 [calibers](../glossary.md#caliber) long) reads 0.01, and a round head
  about one caliber long −0.05. The suction on its shoulder outweighs the stagnation pressure at
  its tip.
- Between them, a straight line, falling 0.12 per caliber past the hemisphere. It crosses 0 at
  7/12 caliber, and HPR Sim holds it there, since it never charges a negative pressure drag.
- Blunter than a hemisphere, eq. B.9's form between the flat face ($0.85\,q_{\mathrm{stag}}/q$, 0.85 at
  Mach 0) and the hemisphere's 0.01. This is HPR Sim's interpolation: nothing in Fig. 20 measures an
  ellipsoid between the two.
- From the hemisphere up, the value holds to Mach 0.8, and blunter heads follow the flat face's
  rise with Mach number. That is HPR Sim's assumption. The measurement is at low speed, and the drag
  rise begins near the critical Mach number, about 0.65 to 0.7 for a hemisphere.
- From Mach 0.8, a straight line to Stoney's curve, scaled to the nose's fineness, at Mach 1.2,
  its first point. This is HPR Sim's join, not data. The scaling comes first, then the line;
  scaling the line instead, as before, made the drag rise with an infinite slope at Mach 0.8.

**Worked example.** A ¼-caliber ellipsoid at Mach 0: $0.85 \times (0.01/0.85)^{\ln 1.25/\ln 1.5}$, where
1.25 is 1 + ¼ and 1.5 is 1 + ½ (the hemisphere), is $0.85 \times 0.0867 = 0.074$. *Base drag hack*'s
0.577-caliber nose lies on the line:

$$
\begin{aligned}
&0.01 - 0.12 \times (0.577 - 0.5) \\
&\quad = 0.0008.
\end{aligned}
$$

The test
`nose_drag::tests::a_blunt_ellipsoid_takes_hoerners_measured_forebody_drag` pins both.

> **How far to trust it.** The values come from one figure, which gives no Reynolds number and no
> length for the round head. Drawn 1.4 calibers long instead of one, the head would give this nose 0.005.
> No measurement covers such a head between Mach 0.3 and 1.2.

**Cross-check against a measured cone.** Stoney's Figure 12(a) also has a 3:1 cone. Near Mach 1
HPR Sim reads high. It reads +87% at Mach 0.8 and +105% at 0.85, where eq. 3.87 carries its Mach 1
value down. It reads +49% at Mach 1 and +22% at 1.1. From Mach 1.2 the exact cone takes over: within
1% to Mach 1.5, 3% low at 1.8 and 5% low at Mach 1.94, the curve's end
(`nose_drag::tests::the_cone_against_stoneys_measured_cone`). Ogives inherit the high reading near
Mach 1. So a
stubby cone or ogive gains the most drag at high subsonic speeds. Bella Lui's 1.55:1 tangent ogive
takes its whole rocket's $C_{D0}$ at Mach 0.9 38% above the model before
[M1.8b1](../decisions-and-roadmap.md#m1-8b1). That model held the nose at its value at rest. That change moves $C_{D0}$ under 1% on Calisto and Prometheus, with
von Kármán noses ([ADR-028][adr-028]).

### Steps in radius

**In short: a step in radius drags far less than a flat face or a base in the open, because friction
has slowed the air it stands in. HPR Sim now takes its drag from tunnel measurements.** A band
standing 0.5 mm (0.020 in) proud, 1 m (3.3 ft) behind the tip, drags 0.12 on its own area at Mach 0.3
and 0.16 at Mach 0.8. A flat face drags 0.87 and 0.99.

**Why.** Friction slows the air next to the skin. A meter behind a rocket's tip that slow layer, the
[boundary layer](../glossary.md#boundary-layer), is 12 to 16 mm (0.5 to 0.6 in) thick, and it is
slowest at the wall. A switch band, or one tube a few tenths of a millimeter wider than the next, sits
deep inside it. Even a step taller than the layer makes the flow leave the skin ahead of it, so it
never meets the open air as a flat-nosed rocket's front does.

**The law.** Gaudet and Winter weighed steps on balances in a tunnel's wall from Mach 0.2 to 2.8
([GW73] eq. 1 and its table, pp. 8–9). The steps were 1.27 to 3.81 mm (0.05 to 0.15 in) tall, up to
5% of the layer. The drag on a step's own front area, over the local skin-friction coefficient
$c_f$, follows the logarithm of its height:

$$
\begin{aligned}
\frac{C_D}{c_f} &= C \log_{10} h^+ + D, \\
h^+ &= \frac{h\,u_\tau}{\nu}
\end{aligned}
$$

$h^+$ is the step's height $h$ in *wall units*: $u_\tau$ is the speed that sets the friction,
$V\sqrt{(c_f/2)(T_w/T)}$, and $\nu$ the air's kinematic viscosity at the wall. The wall is at the temperature $T_w$ it takes
with no heat crossing it, $T_w/T = 1 + 0.178\,M^2$ over the air's $T$. $C$ and $D$ are the report's:

| Mach | step up, $C$ and $D$ (coefficient) | step down, $C$ and $D$ (coefficient) |
|--:|--:|--:|
| 0.2 | 60, −80 | 16, −6 |
| 0.8 | 60, −70 | 20, −13 |
| 1.4 | 80, −65 | 48, −18 |
| 2.2 | 80, −65 | 50, −30 |
| 2.8 | 80, −65 | 35, −12 |

HPR Sim reads $C$ and $D$ in a straight line between those Mach numbers and holds the ends. The
friction is a smooth flat plate's from the body's front, at the step's station $x$:
$c_f = 0.036\,\mathrm{Re}_x^{-1/6}/(1 + 0.15\,M^2)^{0.58}$. The first part is [H65] p. 2-5 eq. 28. The second is the
fall the [friction](#drag) above takes past Mach 1, used here at every speed.

**One law at every height.** HPR Sim runs the law for every step, however tall, and never lets it pass
the old rule: a flat face's drag for a step up, the base drag for a step down. The report cites fences
whose front face's drag keeps rising with the same logarithm past the layer's whole thickness, about
50% above its own steps ([GW73] p. 6). Under a height $h^+$ of 2
to 22, by Mach number and facing, the line gives less than nothing, and the step drags nothing beyond the
friction already counted. That zero is HPR Sim's choice: the report expects the line to bend there.

**Behind a thin stem.** A step much taller than the radius ahead of it isn't a step in a wall. Up to
Mach 1.2 a flat face flown behind a thin stem kept its whole drag ([S61] p. 126, below). So as the radius
ahead falls from half the step's outer radius to 7/32 of it, that flight's stem, HPR Sim goes back to the flat face's
drag in a straight line. Faster, the stem's wake shields the face, and the return fades out from Mach
1.2 to 1.6. Both lines are HPR Sim's choice. A 29 mm (1.1 in) tube running into a 98 mm (3.9 in) airframe 0.3 m (0.98 ft)
behind the tip drags 0.77 on the step's area at Mach 0.3, worked out once and not kept in a test.

**Behind a flat tail.** The law was weighed on steps with a long wall behind them, where the flow comes back to
the skin. A body tube that sticks out of a flat tail, such as a motor tube drawn as a body tube, makes the ring around it a
step down too. (A motor mount drawn as an inner tube adds no step and no drag, so none of this applies to it.) Where only a little of the
tube shows, a stub, the flow has no wall to come back to, so the ring is still part of the base. HPR Sim counts a share of it as base. No tunnel
or flight here has weighed a motor stub on a hobby rocket, so the share rests on measurements of flat shapes:

$$
\text{share} = 1 - \frac{l}{2\,l_r}
$$

$l$ is the length of rocket behind the step and $l_r$ the distance at which the flow comes back to the wall, both in
meters. With no tube the whole ring is base. At twice $l_r$ none is, and the law holds alone. The straight line and the 2 are HPR Sim's choices.
Behind a flat tail they lean toward more drag and a lower apogee from Mach 0.4 to 0.9, and may give too little drag, and so too high an apogee, near Mach 1. Behind a
boattail they can lean toward less drag (below). Nash, Quincey and
Callinan measured $l_r$ behind a flat step, in heights of the step ([NQC63] Fig. 33, p. 52). HPR Sim joins these with
straight lines and holds the ends. Nothing here measured $l_r$ below Mach 0.4 or past Mach 1.1:

| Mach | $l_r$ over the step's height (ratio) |
|--:|--:|
| 0.4 | 6.0 |
| 0.6 | 6.5 |
| 0.7 | 7.0 |
| 0.8 | 8.0 |
| 0.9 | 9.7 |
| 0.925 | 10.7 |
| 0.95 | 11.2 |
| 0.975 | 11.4 |
| 1.0 | 8.6 |
| 1.025 | 6.0 |
| 1.05 | 4.8 |
| 1.1 | 4.2 |

For example, take a 54 mm (2.1 in) motor tube behind a 98 mm (3.9 in) body. The step is half the difference, 22 mm (0.87 in) high. At
Mach 0.8, $l_r$ is 8 of those heights, 176 mm (6.9 in). So 100 mm (3.9 in) of tube leaves
$1 - 100/352$ of the ring as base, 72%.

Here is that body, 1.3 m (4.3 ft) long and coasting without fins. The last two columns are how much less it drags than with a flat
tail, leaving out the friction on the tube:

| tube showing | ring that is base, Mach 0.3 | ring that is base, Mach 0.8 | less drag, Mach 0.3 | less drag, Mach 0.8 |
|--:|--:|--:|--:|--:|
| 1 mm (0.039 in) | 99.6% | 99.7% | 0.0% | 0.0% |
| 25 mm (0.98 in) | 90.5% | 92.9% | 0.3% | 0.5% |
| 100 mm (3.9 in) | 62.1% | 71.6% | 1.3% | 1.9% |
| 200 mm (7.9 in) | 24.2% | 43.2% | 2.6% | 3.8% |
| 360 mm (14 in) | 0.0% | 0.0% | 3.4% | 6.6% |

At Mach 1.1 the law already gives this ring the whole base drag, so the share changes nothing. Before
this rule ([ADR-496][adr-496]), 1 mm (0.039 in) of tube took off the last row's whole amount. The test `the_pages_motor_stubs` holds the table.

What counts as base, and how it drags:

- The base share drags as the base would if the rocket ended at the step. Behind a flat tail that is at least what the law gives.
  Behind a boattail it takes the boattail's [relief](#boattails-faster-than-sound), and that can be less than the law gives.
- The small base at the tube's end keeps part of the same relief, $\max(0,\ 1 - n/8.4)$. Here $n$ is the length of tube behind the step
  over the step's height, so past 8.4 heights it keeps none. Without it the
  drag would jump as the tube starts to show. The 8.4 is twice the table's shortest length. HPR Sim uses it at every speed, its choice.
- So behind a boattail that narrows by much, the 2 leans toward less drag and a higher apogee. Take a body that tapers from 98 mm (3.9 in) to 60 mm (2.4 in)
  over 120 mm (4.7 in), with 44 mm (1.7 in) of 38 mm (1.5 in) tube showing. HPR Sim's drag there is 2% to 4% lower, from Mach 0.3 to 2, than if the ring and the small base both closed at one
  reattachment length in place of two. Which is right is unmeasured. The test `behind_a_boattail_the_longer_share_is_the_lower_drag` holds it.
- Only the part of the ring outside every wider part behind it counts. What a motor retainer or a tail ring covers keeps the law. The small
  base's share shrinks too: if something behind the step comes back out over half the area of the drop's ring, that share is halved.
- Two drops close together count as one. The wall behind the second counts from whichever edge leaves it the fewest heights, its own or the one ahead's: each
  length of it is divided by how far it lies below that edge. So a
  drop drawn as two parts has the same share as in one, and a hairline lip ahead of it changes nothing. Each drop
  still takes the law at its own height.
- A slope down counts as a whole step when it is square, falling to nothing at 45°. Halfway between, by length, it starts with one step height of wall
  already behind it. That, too, is HPR Sim's choice.

**Slopes.** A slope up, such as a shoulder or a chamfered band, drags the lesser of its own drag and
that of a step as tall, but for the thin stem's share above. A slope down steeper than 45° keeps
part of the step's relief, less as it flattens. At 45° or gentler it keeps none.

**Worked example.** The 0.5 mm (0.020 in) band at Mach 0.8 near sea level, 1 m (3.3 ft) behind the tip.
$\mathrm{Re}_x$ is 18.6 million, $c_f$ is 0.0021 and $h^+$ is 263, so

$$
\begin{aligned}
C_D &= 0.0021 \times (60 \log_{10} 263 - 70) \\
&= 0.158.
\end{aligned}
$$

On a 98 mm (3.9 in) rocket the band's front is 2.1% of the cross-section, so it adds 0.003 to the drag
coefficient. The flat face's rule added 0.020. A step 10 mm (0.39 in) tall there drags 0.32 on its own
area, where the flat face's rule gave 0.99.

**What it was checked against.** The law comes from a tunnel's wall, and none of these checks is a hobby
rocket. Where it reads low, as on Hopko's laps at Mach 1.25, the apogee comes out too high; where it reads high, too low. Heights are in parts of the layer's thickness, $\delta = 0.154\,x\,\mathrm{Re}_x^{-1/7}$
([H65] p. 2-3 eq. 9):

| check | height over the layer's (ratio) | Mach | measured (coefficient) | HPR Sim (coefficient) |
|---|--:|--:|--:|--:|
| step up, laps on a rocket model ([H52] Figs. 1 and 7) | 0.10 to 0.25 | 1.25 | 0.41 | 0.30 |
| | | 1.55 | 0.31 | 0.31 |
| | | 2.0 | 0.25 | 0.27 |
| step down, the same laps | 0.10 to 0.25 | 1.25 | 0.23 | 0.20 |
| | | 1.55 | 0.17 | 0.16 |
| | | 2.0 | 0.10 | 0.13 |
| step up "several times" the layer ([S61] p. 11, Fig. 4) | taken as 3 | 0.3 | 0.41 | 0.43 |
| | | 1.0 | 0.41 | 0.44 |
| | | 1.5 | 0.39 | 0.48 |
| | | 2.0 | 0.36 | 0.41 |
| | | 3.0 | 0.26 | 0.30 |
| flat face behind a stem 7/32 as wide ([S61] p. 126) | n/a | 0.7 | 0.93 | 0.96 |
| | | 0.9 | 1.38 | 1.04 |
| | | 0.95 | 1.45 | 1.06 |
| | | 1.1 | 1.37 | 1.14 |
| flat face behind a thin stem 3 to 5 diameters long ([H65] p. 16-40, Fig. 57) | n/a | 1.8 | 0.4 | 0.53 to 0.58 |

- *Hopko's laps* are read off a small figure: each measured drag coefficient is good to about 0.03. The law reads 26% low at Mach 1.25,
  in the gap where the tunnel measured nothing (Mach 0.8 to 1.4).
- *The step several layers tall* is the pressure just ahead of one, "essentially two-dimensional", which
  the report collects from other tests as an estimate of the step's. The law reads 2% under to 24% over it across the report's Mach numbers, some of them not in the table.
- *The stem* added its own drag to the bare face's in one pair of flights: the table puts what it added on
  the flat face's rule. Against those flights HPR Sim reads from 5% high, at Mach 0.6, to 27% low, at Mach 0.95. Against
  Hoerner's stems at Mach 1.8 it reads 31% to 44% high. A blunt probe
  instead of a pointed stem brought the face's drag down to 0.3 even at Mach 0.8 ([H65] p. 20-10,
  Fig. 26), so such a step can read far high too. Between a half and 7/32 nothing measured it, and
  drawing one tall step as two shorter ones can take it back to the law: 0.77 becomes 0.46 for the 29 mm (1.1 in)
  tube above with a 60 mm (2.4 in) stage between (worked out once, not kept in a test).
- *Hoerner's own law* for a step up inside the layer, $0.30\,(h/\delta)^{1/3}$ on the free stream's pressure
  ([H65] pp. 5-6 and 5-7), gives 0.099 for the worked band. The law used reads 0.86 to 1.6 times it on
  steps 0.2 to 1 mm (0.0079 to 0.039 in) tall from Mach 0.3 to 0.8. The two are the range; HPR Sim takes the one weighed at
  more speeds.
- *A step down faster than sound* meets the base drag's cap from 2.5% to 7% of the layer past Mach 1.4. The
  cap reads as much as 15% under the law at 5% of the layer and more above, so a step down leans low.
- *A ring near the tail* has no rocket behind it in any of these. The same report put thin plates 1, 2, 4 and 6 step heights long behind a
  blunt base ([NQC63] Fig. 36, p. 53). From Mach 0.4 to 0.9 each took the base's suction down toward a step's with a long wall.
  They left 16% to 79% of the extra suction a bare base has over that step, where HPR Sim's share is 50% to 95%, and more than the plate's at every length
  tested at those speeds (the test `a_short_stub_keeps_more_of_the_base_than_a_measured_plate`). So behind a flat tail the rule's drag reads high there, and the apogee low.
  Near Mach 1 the check turns the other way. From just below Mach 1 to 1.1 most of the plates left more suction than the rule, and the
  shorter ones more than the bare base had, which HPR Sim never goes past. There it may read low, and the apogee high.
  Those tests are of flat shapes. Saile, Kühl and Gülhan (2019) saw the flow come back within 4 heights behind a step on a cylinder, from Mach
  0.48 to 0.79 ([a research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/brake-wake-finite-width-decay.md), §5), sooner than the table's 6 to 8. Past Mach 1.1 the length is held, not measured.
- *A 45° chamfer facing the flow* measured 0.3 to 0.6 of the square step's drag below Mach 1 and 0.8
  to 0.9 past Mach 1.4 ([GW73] Fig. 8). HPR Sim gives it the whole step's, so it leans high below Mach 1.

The code is [`hpr_aero::step_drag`](../api/hpr_aero/step_drag/index.html); the decision records are
[ADR-490][adr-490] and, for a step near the tail, [ADR-496][adr-496]. The normal force is a different question: past Mach 1.2 a step adds
[a share of its own](#a-step-in-radius), which no measurement of a bare step checks
([#87](https://github.com/nrdptel/fusionspace-eridanus/issues/87)).

### Airfoil fins faster than sound

> **How far to trust it.** One measured airfoil checks this rule. Given that section's own edge, it reads 4% low at
> Mach 1.65 and 21% low at Mach 2.4. HPR Sim gives every airfoil fin a rounder edge, and with that one it reads 11% high and
> 2% low. Drag that reads low puts the apogee too high. On the Arcas Robin's thin, sharp double wedges, flown as
> airfoils, it reads from 6% low to 70% high instead, and drag that reads high puts the apogee too low.

A NACA airfoil's leading edge is round but thin: on a fin 5% thick, the edge's circle is only 11% of
the fin's thickness across. Niskanen's rounded-edge rule charges the whole thickness as a blunt
cylinder. Below Mach 1 that costs little. Faster than sound it reads
far too high: on an unswept fin 5% thick, 1.8 times the rule below at Mach 1.2, 2.9 at Mach 1.5, 4.0 at Mach 2
and 5.2 at Mach 3.

From Mach 1.2 HPR Sim takes the USAF DATCOM's rule for a round-nosed airfoil ([DATCOM] eqs. 4.1.5.1-n
and -o, p. 4.1.5.1-16), in two parts. $C$ is the fins' pressure-drag coefficient on their frontal area $N t s$:

$$
\begin{aligned}
C ={}& 2.204\,\frac{t}{c}\,(C_{D\bullet})_{LE}\cos^2\Gamma_L \\
&+ \frac{16}{3}\,\frac{t/c}{\max(\sqrt{M^2 - 1},\ \tan\Gamma_L)}
\end{aligned}
$$

- **The round edge.** $(C_{D\bullet})_{LE}$ is the leading-edge row of [the table above](#drag), a
  blunt cylinder's ([N09] eq. 3.89). It acts on the edge's own diameter, $2r = 2.204\,(t/c)\,t$ for a
  NACA four-digit section ([ARP33]). The DATCOM's own chart of round edges takes the speed across the
  edge: on one swept 45° it reads 47% lower at Mach 1.2 and 14% lower at Mach 2, so HPR Sim leans high
  there. That is about 8% of the whole term on a fin 5% thick at Mach 1.2.
- **The rest of the section,** as a sharp biconvex airfoil's wave drag. $\tan\Gamma_L$ stands in where
  the edge is swept back behind the Mach line.

$t/c$ is the thickness over the fin's own chord, so a tapered fin of one thickness is relatively
thicker toward the tip. HPR Sim takes both parts at 16 stations across the span and averages them. The DATCOM
does so for the wave drag of a wing whose edges aren't straight (eq. 4.1.5.1-m) and takes an average
thickness for one with a straight taper; doing it for both parts is HPR Sim's choice. No strip gives more
than the old rule. From Mach 1
to 1.2 it runs in a straight line, HPR Sim's join.

**Worked example.** An unswept fin 5% thick at Mach 1.5, where $(C_{D\bullet})_{LE}$ is 1.0125 and
$\sqrt{M^2 - 1}$ is 1.118:

$$
\begin{aligned}
C ={}& 2.204 \times 0.05 \times 1.0125 \\
&+ \frac{16}{3} \times \frac{0.05}{1.118} \\
={}& 0.112 + 0.239 \\
={}& 0.350
\end{aligned}
$$

The old rule gave a drag coefficient of 1.01.

**Against a measured airfoil.** On the scale $C\sqrt{M^2 - 1}/(t/c)$, a NACA 65-009's measured drag coefficient is 7.5 at Mach
1.65 and 11 at Mach 2.4 ([H65] p. 17-15). This rule, with that section's own edge radius (0.552% of its chord,
[AD45]), gives 7.2 and 8.7. So it reads 4% low at Mach 1.65 and 21% low at Mach 2.4, on one
section. HPR Sim has no input for the edge's radius. It takes a four-digit section's, 0.893% of the chord at this thickness,
which gives 8.4 and 10.8: 11% high and 2% low. That is further off at Mach 1.65, and closer at Mach 2.4 by two errors that
partly cancel.

**What it leaves out.** Faster than sound a closed section's lift moves forward, about 4% of the chord on a 5% section at
Mach 2. HPR Sim keeps a flat plate's, so an airfoil fin's stability margin reads high. A sharp or beveled fin is still not modeled
([#70](https://github.com/nrdptel/fusionspace-eridanus/issues/70)).

### Boattails faster than sound

A [boattail](../glossary.md#boattail) narrows the body toward the tail, usually to shrink the flat
base behind it. Below Mach 0.8 HPR Sim keeps Niskanen's boattail rule from the table above, a share
of the base drag, and the base behind an attached boattail keeps $d_B/d_1$ of the flat-base drag,
the base's diameter over the boattail's fore diameter: 0.6 for a 4.8 in base behind an 8 in body
(Stoney's rule from tunnel data, held to one measured flight; [ADR-362][adr-362] and
[the base against a measured flight](../accuracy.md#the-base-under-power-against-a-measured-flight)).
Faster than sound two more things happen. The air turns inward around the
boattail's shoulder and expands, as in a [Prandtl-Meyer expansion](../glossary.md#prandtl-meyer-expansion).
It speeds up, its pressure falls below the free stream's, and it pulls back on the boattail. That
is a [wave drag](../glossary.md#wave-drag), and on a short, steep boattail it can be the largest
drag term on the rocket. Behind the boattail, the base's pressure is higher than behind a plain
cylinder, which lowers the base drag. Code: [`hpr_aero::afterbody`](../api/hpr_aero/afterbody/index.html).
Decision: [ADR-030][adr-030].

> **How far to trust it.** Against 58 readings of 20 measured boattails of 3° to 10° from Mach 1.2
> to 3.12, it reads −21.9% to +28.3%. It is within 0.0123 in drag coefficient. The largest
> percentages are the smallest drags. Through Mach 1 the rule reads low, and below Mach 0.8 it gives long, gentle boattails almost nothing. Steeper
> boattails in a thick [boundary layer](../glossary.md#boundary-layer) read 26% to 54% high. The one
> full rocket measured with one, the Arcas Robin, reads high too. So the
> [boattail milestone](../decisions-and-roadmap.md#m1-8b3)'s targets were not met. No whole flight
> in the validation suite uses this model yet: none of its boattailed rockets passes Mach 0.8.

None of the Arcas Robin's 11 fins-off readings from
Mach 1.5 is within 10%. Of Calisto's 17 supersonic rows against RASAero II, 8 are. Theory that leaves out the air's viscosity (inviscid theory) reads such boattails up to about 20% high ([CS51] p. 17). The rules for a boattail drawn in parts, a lip in its wake and the gaps between apply at every speed.
The last three rows of the table are judgments that no measurement checks but the Arcas Robin's lip.

In the table, a boattail runs from diameter $d_1$ to $d_2$ over its length $l$. $a = (d_2/d_1)^2$ is its
area ratio, $\theta = \arctan((d_1 - d_2)/(2l))$ its half-angle (the cone through the same ends; curved
boattails are taken as that cone). Coefficients are on its fore area $\pi d_1^2/4$, the
cross-section where it starts. $C_{p,\mathrm{PM}}$ is the pressure coefficient after the Prandtl-Meyer turn,
and $(C_{D\bullet})_{\mathrm{base}}$ the base drag coefficient of the table above. $a_b$ is the base's area over $\pi d_1^2/4$
and $p_{\mathrm{cyl}}/p_{\mathrm{bt}}$ a cylinder's base pressure over a boattail's. "Jet off" means the measurements
were made with no motor exhaust.

| piece | what HPR Sim does | source |
|---|---|---|
| wave drag, attached flow | MIL-HDBK-762's chart for conical boattails, $4 C_D (l/d_1)^2$ against $x = \sqrt{M^2 - 1}/(2l/d_1)$ for $a$ from 0.25 to 0.80, read into the code (±(0.005 + 2%)) | [762] Fig. 5-122, p. 5-187 |
| its upper limit | never more than the pressure after a two-dimensional Prandtl-Meyer turn through $\theta$ over the whole annulus, $-C_{p,\mathrm{PM}}(M, \theta)(1 - a)$; past the chart's end at $x = 1.4$ the drag approaches that limit, the gap shrinking as $1/x$ | [R1135] eq. 44, 171c |
| separation | between 16° and 30°, a straight-line blend in $\theta$ from the attached value to the base drag on the annulus, $(C_{D\bullet})_{\mathrm{base}}(1 - a)$, where [flow separates](../glossary.md#flow-separation) | [C57] pp. 6, 8 |
| through Mach 1 | the rule to Mach 0.8, where the buildup's other transonic terms start; a straight line to Mach 1, on the drag less what separation gives, which follows the base's own curve ([the flat base](#the-flat-base)); from there the attached drag held at its Mach 1.2 value to Mach 1.2 | [N09] p. 47, [762] p. 5-47 |
| base behind a boattail | from Mach 2.5, $p_{\mathrm{cyl}}/p_{\mathrm{bt}} = 0.442 + 0.558\,a_b$, with the cylinder's pressure from Love's correlation of measured bases, turned into the ratio of the two base-pressure coefficients, $k = (1 - p_{\mathrm{bt}}/p)/(1 - p_{\mathrm{cyl}}/p)$, which multiplies HPR Sim's own base drag; below Mach 2.5, $k$ at Mach 2.5; to Mach 0.8, $k = d_B/d_1 = \sqrt{a_b}$, a conical afterbody's base drag scaling with $(d_B/d_1)^3$ on the largest cross-section where the rule on the base's area scales with its square; a straight line between Mach 0.8 and 1; none for a separated boattail | [762] Figs. 5-139, 5-141, pp. 5-208, 5-210; [S61] p. 11; [H65] p. 3-20, eq. 35 |
| a lip in its wake | a lip behind a boattail or a step down (a boattail of no length), drawn as a shoulder, a step up or both, in one part or several, loses its pressure drag while its top rises up to a quarter of the boattail's drop in diameter above the boattail's end, keeps all of it from half, and a straight-line share between; a lip in parts takes at each part the smallest share any top so far leaves; the base behind it takes the same share of the relief, less the lip's length's fade. A lip's rise is its top diameter less the boattail's aft diameter. | [D4014] p. 6, [R22] slide 2; the quarter and half are a judgment |
| a boattail in parts | a narrowing part after another drags, as its share of the boattail it continues, as the cone from that boattail's start through its aft end less the cone through its fore end (below 0 where extending the boattail lowers its drag); so parts of one straight cone add up to one cone. Its drag is that share for a turn of up to 3° between the parts, its own drag as a boattail from 10° (a corner), and a straight-line blend of the two between (the *turn* is the difference of the two parts' half-angles) | a judgment |
| gaps and steps | whatever lies between a boattail and what follows weakens its effect in a straight line, gone once the gaps add up to one of the boattail's drops in diameter; gaps add: the lengths of tubes, lips and parts, and the drops in diameter of steps down and narrowing parts. | a judgment |

**The last three rows in full.**

- **A lip in its wake.** A motor retainer behind the step down to its motor tube loses much of its step's drag: behind a 98 mm (3.9 in) airframe stepping down to a 54 mm motor tube, a 62 mm (2.4 in) retainer rises 8 mm (0.31 in), 0.18 of the 44 mm (1.7 in) drop, so its rise alone would shelter it wholly, and the 12 mm (0.47 in) of motor tube ahead of it fades that by 12/44: its step keeps 27% of its drag (`a_retainer_behind_a_step_down_is_in_its_wake`), and the rocket's $C_{D0}$ reads 3% to 5% lower from Mach 0.3 to 2.5 than with the retainer's step in full, on that body without fins (unmeasured in any tunnel). With the exposed motor tube as long as the 44 mm (1.7 in) drop, its step keeps none.
- **A boattail in parts.** When either part is shallower than 1°, the merge is scaled by the smaller angle over the larger (the larger taken as at most 1°), so a part narrowing by almost nothing acts as a tube and a straight cone of any angle drawn in parts merges wholly. The merge holds at every speed, so below Mach 0.8 a curved boattail in parts drags as the cones through its ends, not part by part as eq. 3.88 would.
- **Gaps and steps.** With several boattails ahead, the flow is shared among them: a narrowing part takes over the share it merges with, and takes what no boattail holds as its own; a step down counts as a boattail of no length. The base and each lip add the boattails' shares. So a part narrowing by nothing drags as a tube, a part of no length as a step, and a small change in any radius or length changes the drag a little. There is one exception. Behind two boattails in a row the drag can drop in a small jump as a motor tube starts to stick out. It takes a base narrower than about a quarter of one boattail's fore diameter, from Mach 0.8 to about 2.7. There the drag reads low, and the apogee high. No test measures the size of the jump ([ADR-496][adr-496]).

Why each piece is there:

- **The chart is second-order theory.** MIL-HDBK-762 cites no source for it. Jack computed conical
  boattails from Mach 1.5 to 4.5 by Van Dyke's second-order theory ([J53]). That theory is an inviscid method that keeps the next
  term past linear theory's small-disturbance approximation. The chart
  agrees with his 83 points inside its range within −10.4% to +8.0% for $a$ up to 0.6. First-order
  (linear) theory reads far higher at these angles, so the chart is not linear theory.
- **The 2D limit** matters for short, steep boattails. The chart plots its drag against one
  combined variable, $x$, which holds only for small angles. Near Mach 1 the chart can ask for more
  suction than a flat (two-dimensional) turn gives. A round boattail, whose pressure
  recovers aft of the shoulder, cannot exceed that. Past the chart the same limit gives the curve its
  shape: against Jack's 28 points beyond it, −2.7% to +8.0%.
- **Near Mach 1** no method exists for boattails. [762] p. 5-47 says so and advises holding the
  supersonic value to a peak between Mach 1.0 and 1.2. The straight line starts at Mach 0.8, where
  HPR Sim's other transonic terms start, and is half-way up at 0.9. The measured rise is later and
  steeper. It is half-way by about 0.89 for Compton's 10° boattail ([C72]) and 0.92 to 0.96 for
  Cubbage's ([C57]). The rise has a peak at Mach 1.0 to 1.1 that holding the Mach 1.2 value does not
  reach. An earlier draft started the line at Mach 0.9, a choice made after seeing the Arcas
  Robin, one of the targets. The validation audit caught it, and it was put back to 0.8.
- **The base's relief** is the handbook's correlation, measured at Mach 2.5 to 3.5. Used as a
  ratio of pressures below Mach 2.5, it over-predicts the relief of the bases measured at Mach
  1.59 and 1.91 ([DN54], [CS51]). Held as a ratio of coefficients, it matches them on average.
  It depends on the base's area only, where the measured relief also grows with the boattail's
  angle.
  Behind Cortright and Schroeder's small bases ($a_b = 0.256$) HPR Sim keeps 0.352 of the
  cylinder's base pressure coefficient at every angle. Cortright and Schroeder measured 0.60 at 5.6° and 0.26
  at 9.3°, against 0.352.
- **The lip.** NASA's Arcas Robin models end in a lip 1.3 mm (0.051 in) long that flares from the boattail's
  end to the base. NASA found the lip lowering the force on the balance chamber inside the base at
  Mach 1.5 and 1.8 with the fins off. The lip's effect was "masked" when the flow over the boattail
  separates or the boundary layer thickens ([D4014] p. 6). RASAero II's own comparison with the
  tunnel left it out as "buried in the boattail boundary layer" ([R22]). HPR Sim used to take it as
  a stubby cone in undisturbed air, 0.085 of drag. The quarter and half that bound the wake were
  chosen knowing this lip rises 0.17 of its boattail's drop. Every one of the 44 Arcas Robin
  rows depends on that choice. With the lip counted as a shoulder in undisturbed air, as it was then, each would have
  read 0.065 to 0.086 higher. By the law for [steps in radius](#steps-in-radius), it would now be 0.007 to 0.027.

**A worked example: Calisto at Mach 1.5.** Calisto's boattail is 60 mm (2.4 in) long from 127 mm (5.0 in) to 87 mm (3.4 in):
$a = 0.469$, $l/d_1 = 0.472$, $\theta = 18.4^\circ$. The chart's $x$ is $\sqrt{1.25}/(2 \times 0.472) = 1.18$, where it
gives $C_D = 0.219$. A Prandtl-Meyer turn of 18.4° from Mach 1.5 gives $C_p = -0.398$, so the
limit is $0.398 \times 0.531 = 0.211$, and the attached boattail drags 0.211. At 18.4° it is 17% of
the way from 16° to 30°. So the blend takes the drag 17% toward the base drag on the annulus,
$0.167 \times 0.531 = 0.088$: 0.190, where the rule gave 0.066. For the base, $a_b = 0.469$: at Mach
2.5 Love's cylinder gives $-C_p = 0.1195$, so

$$
\begin{aligned}
p_{\mathrm{cyl}}/p &= 1 - 0.1195 \times 0.7 \times 2.5^2 \\
&= 0.477, \\
p_{\mathrm{bt}}/p &= \frac{0.477}{0.442 + 0.558 \times 0.469} \\
&= 0.678,
\end{aligned}
$$

so $k = 0.322/0.523 = 0.616$; after the blend
0.683, so the base's drag falls from 0.078 to 0.053. Calisto's $C_{D0}$ at Mach 1.5 rises from
0.443 to 0.542. The module's documentation test runs this example
([`hpr_aero::afterbody`](../api/hpr_aero/afterbody/index.html)).

**Against measurements** ([`drag-vs-mach.json`][drag-fixture], sections `boattails`,
`base_pressures` and `second_order_theory`, from the readings in
[`measured-boattails.json`][boattail-fixture]; `tests::boattails_against_measurements`). Every
source is a wind tunnel with a turbulent boundary layer and the jet off. Each value was read from
the report's figure, with its reading uncertainty in the file. The last column says whether the
rows helped build the model: those check it on its own data.

| boattails | Mach | rows | HPR Sim against measured | helped build it |
|---|---|--:|---|---|
| attached, 3° to 10°: [CS51], [DN54], [C72], [MJ54], [C57] | 1.2 to 3.12 | 58 | −21.9% to +28.3%, within 0.0123 | no |
| attached, 5.6° and 8° ([C57]) | 1.0 and 1.1 | 4 | −18.2% to −5.4% | partly: Cubbage's peak was weighed in holding the Mach 1.2 value |
| attached, 3° to 10°, points near Mach 1 that Compton calls questionable (strut interference, reflected bow shock; [C72] p. 9) | 0.95 to 1.1 | 27 | −46.2% to +60.0% | no |
| attached, 3° to 10°, in the rise ([C72], [C57]) | 0.85 to 0.95 | 28 | −77.5% to +7.6% | no |
| attached, 3° to 10°, under the rule ([C72], [C57]) | 0.3 to 0.8 | 58 | −100% to −82.7% | no |
| 16°, attached, boundary layer $0.20\,d_1$ thick ([C57]) | 1.0 to 1.28 | 9 | +26.4% to +54.1% | no |
| the same, below Mach 1 | 0.6 to 0.9 | 6 | −41.4% to +54.7% | no |
| 30° and 45°, separated ([C57]) | 1.2 | 3 | −2.8% to +6.6% | yes: the separation angles |
| the base behind 5° to 10° boattails ([CS51], [DN54]) | 1.59, 1.91 | 8 | base drag within 0.0102 of the measured on the cylinder's area; behind small bases up to about 40% of the base's own drag | yes: the ratio held below Mach 2.5 |
| the base behind 2.5° to 15° boattails ([Love57]) | 3.24 | 4 | within 0.003 | no |

The 0.0102 and 0.0123 are pins on these readings, not tolerances. Below Mach 0.8 Niskanen's rule
gives nothing to a boattail longer than three times its drop in diameter. It gives Compton's
and Cubbage's long, gentle boattails 0 to 0.008, where they measure 0.011 to 0.075 (issue
[#73](https://github.com/nrdptel/fusionspace-eridanus/issues/73)).

**What it leaves out.**

- **Steep boattails in a thick boundary layer read high.** HPR Sim reads Cubbage's 16° boattails
  26% to 54% above the measurements, though the
  flow is still attached. The boundary layer is a fifth of the diameter thick. The Arcas Robin's 15° boattail sits in one thicker than its own drop in
  radius. The Arcas Robin's forebody reads +13.5% to +24.1% from Mach 1.5 (below). No source here gives a
  correction, so none is applied (issue [#72](https://github.com/nrdptel/fusionspace-eridanus/issues/72));
  MIL-HDBK-762 advises boattails under 8° to avoid separation ([762] p. 5-12).
- **Through Mach 1 it reads low** for gentle boattails: the straight line from Mach 0.8 misses the
  measured rise's later, steeper climb and its peak.
- Separation's 16° and 30° come from one report at Mach 0.6 to 1.28. Between 10° and 30° no
  attached boattail was measured faster than Mach 1.28. So a boattail of 12° to 20°, like
  Calisto's 18.4°, rests on the least-validated part of the model, and likely reads high.
- For one length and area ratio, Jack found the cone's wave drag the smallest of three shapes
  ([J53] p. 1). So a curved boattail likely drags more than HPR Sim gives. The chart's 0.70 and 0.80
  curves read up to 32% above Jack past $x \approx 1$, 0.0084 at most.
- A tube behind a boattail loses the base's relief over one drop in diameter. The 3°, 10°,
  quarter and half that shape the merge and the wake are judgments, with no measurement behind
  them but the Arcas Robin's lip. Its own 1.3 mm (0.051 in) length is a gap too: the base keeps 0.944 of its
  relief.
- A straight cone drawn in parts drags as one cone. A part's share can be below 0, where the chart
  makes the longer cone drag less than the shorter: extending the boattail lowers its drag. The
  one exception is a cone behind a boattail that it only partly merges with (a turn of 3° to 10°). Its
  parts can drag less than the whole once they are short. A test flies one such turn, 6°, from
  Mach 0.3 to 2 (`a_cone_behind_a_steeper_part_drags_less_in_short_parts`). The rocket is a 0.2 m
  (0.66 ft) ogive nose and 0.8 m (2.6 ft) of 98 mm (3.86 in) tube, then a 14° part 20 mm (0.79 in)
  long and an 8° cone. Its figures are the whole rocket's zero-lift drag coefficient with the cone
  in parts against the one with the cone whole, where they part most. With the cone ending 44 mm
  (1.73 in) across, the drag is the same in 2 to 16 parts. It is 1.2% lower in 32 parts of 4.9 mm
  (0.19 in) and 5.6% lower in 512, at Mach 1.2, the gap growing with the count. With the cone
  ending 80 mm (3.15 in) across, 29 mm (1.1 in) long, it is 0.11% lower in 4 parts and 0.84% in 8,
  both at Mach 1.2, and 2.8% in 512 at Mach 0.5. Less drag flies the rocket higher.
- The 1° limit below which a part merges only in part, and the fade of a step's corner over one drop in
  diameter, are judgments too. Flow behind a backward-facing step reattaches farther downstream, so the fade likely
  understates a lip's shelter.
- Nothing models the jet. Fig. 5-141 is measured with the motor off, as are the base drag it
  scales and Stoney's subsonic rule. Under power HPR Sim applies them unchanged.
- Below Mach 0.8 the relief rests on one measured flight, the Hermes A-3A's long 4.5° cone, and
  on Stoney's tunnel rule, which gives no range of cone angles and does not allow for the
  negative base drags measured at subsonic speeds ([S61] p. 11). Measured bases behind cones
  read lower still ([subsonic boattail base drag](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/subsonic-boattail-base-drag.md)),
  so the rule likely reads high behind a long attached boattail
  ([evidence row G41](../evidence.md#g41)).

### Drag limits

- The buildup covers Mach 0 to 5 and refuses Mach 5 and faster, like the normal force
  (`drag::BUILDUP_MACH_LIMIT`); an override table takes any Mach number.
- **It reads high against the one wind tunnel it has been measured against**, at every reading.
  With the fins off, it reads 6.7% to 51.8% high, most of it the model's steep boattail. With the fins on, flown as
  airfoils, it reads 12% to 32% high from Mach 1.5
  ([Verification](#drag-against-the-arcas-robin-wind-tunnel)).
  A rounded fin's leading edge takes [N09]'s formula for a blunt edge; an airfoil fin takes a thinner
  one past Mach 1 ([Airfoil fins faster than sound](#airfoil-fins-faster-than-sound)). Nothing models
  the wave drag of a thin, sharp fin, which is smaller again.
  The Arcas Robin's four double-wedge fins measure 0.046 at Mach 4.63, against HPR Sim's 0.071 flown as
  airfoils. Flown square or rounded they would drag about 0.3 or more.
- **Against MIL-HDBK-762's worked example**, fins left out, the body reads high from Mach 0.9 to
  1.1 (the nose and the base).
  The body reads 5% to 10% low from Mach 1.2 (friction, and from Mach 1.6 the base)
  ([Drag against MIL-HDBK-762's sample calculation](#drag-against-mil-hdbk-762s-sample-calculation)).
- **It reads low against RASAero II's Calisto from Mach 1.05**, by 5% to 15%, −14.9% at Mach 2
  ([Drag against RASAero II through Mach 2](#drag-against-rasaero-ii-through-mach-2)). Part of
  that is the body's lean above; plausible fin inputs bring most rows within 10%.
- **Through the transonic rise,** from Mach 0.8 to 1.2, the measured shapes follow Stoney's
  curves. Cones and ogives follow Niskanen's closed form to Mach 1 and a cubic to Mach 1.2. Against
  Stoney's measured 3:1 cone they read 49% to 105% high from Mach 0.8 to 1.0, 22% high at Mach 1.1 and
  1% high at Mach 1.2 (the cross-check above).
- **Shoulders and boattails past Mach 1.** A shoulder takes the nose method, except a lip in a boattail's wake, which loses a share of it. [N09] calls the nose method "somewhat dubious at supersonic velocities" (p. 48). A boattail keeps eq. 3.88 to Mach 0.8, a rule "based primarily on subsonic data"
  (p. 49). The rule over-predicts the Arcas Robin's 15° boattail and gives long boattails nothing
  (issue [#73](https://github.com/nrdptel/fusionspace-eridanus/issues/73)). Faster than sound its wave drag
  reads high for steep boattails in a thick boundary layer
  ([Boattails faster than sound](#boattails-faster-than-sound)).
- **Stoney's curves end** at Mach 1.94 to 1.99 (panel (a)) and 3.59 (panel (b)). Past that HPR Sim
  holds their last value, which panel (b) puts within 8% for two shapes (above).
- **Stubby noses.** Below fineness 1 a cone or ogive blends toward the flat face at every Mach
  number, so at rest it reads above eq. 3.86. A cone of fineness 0.5 gives 0.547 against eq.
  3.86's 0.400. Two routes to one shape disagree. A tangent ogive and an ellipse of fineness
  0.5 are both hemispheres. The ogive rises from rest by that blend, which no measurement
  backs. The ellipse takes Hoerner's measured 0.01 to Mach 0.8 and then rises in a straight
  line ([blunt ellipsoids](#blunt-ellipsoids-below-mach-08)). Below Mach 0.8, trust the
  ellipse's.
- Before [M1.8b1](../decisions-and-roadmap.md#m1-8b1) the buildup held nose and shoulder pressure
  drag at its value at rest and refused Mach 1.
- Nothing models laminar flow, fin-tip vortices, interference drag, fin tabs, fillets, canted fins
  or the flow a boattail guides into the base ([N09] p. 51).
- **Drag terms off the measurements, each warned of on a flight it applies to**
  ([M10.2b13](../decisions-and-roadmap.md#m10-2b13), the subsonic drag warnings; each issue's
  evidence and condition are in [the list of drag warnings](../VALIDATION.md#operating-envelope)):
  - A fin's edges ([#858](https://github.com/nrdptel/fusionspace-eridanus/issues/858), sized against real flights by [#614](https://github.com/nrdptel/fusionspace-eridanus/issues/614), a check of these
    terms against logged flights). Below Mach 0.85, a square leading edge takes 0.85 of the
    stagnation pressure where two-dimensional tests measure about 0.4 to 0.75, so it reads high
    ([fin-edge note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/fin-edge-drag.md); [thin-edge note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/thin-edge-mach-dependence.md)). A
    square trailing edge takes 0.132 to 0.203 from Mach 0.3 to 0.8 where tests measure about 0.30
    to 0.35, so it reads low ([blunt trailing-edge note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/blunt-te-boundary-layer.md)). A
    rounded trailing edge's half of the square's has no measurement behind it.
  - The fin-body junction, left out ([#69](https://github.com/nrdptel/fusionspace-eridanus/issues/69)), is small and favorable on thin fins below
    Mach 0.8, but near Mach 1 the drag a tunnel model's fins added measured about twice the fins
    alone. Fin friction is taken on the rocket's length, not the fin's chord ([#484](https://github.com/nrdptel/fusionspace-eridanus/issues/484); both
    in the [junction note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/junction-drag.md)).
  - A square trailing edge's base drag faster than sound, `0.25/M`, reads 21% to 61% below
    two-dimensional bases measured in tunnels ([#1514](https://github.com/nrdptel/fusionspace-eridanus/issues/1514);
    [blunt-fin base note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/blunt-fin-base-interaction.md)).
  - A [rail button](../glossary.md#rail-button-launch-lug-and-guide)'s screw head has its mass and
    no drag ([#870](https://github.com/nrdptel/fusionspace-eridanus/issues/870); [excrescence note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/excrescence-drag.md)).
  - The [base](../glossary.md#base-drag) behind a [boattail](../glossary.md#boattail) below Mach
    0.8 rests on one missile's flight, the Hermes A-3A's ([evidence row G41](../evidence.md#g41);
    [#1572](https://github.com/nrdptel/fusionspace-eridanus/issues/1572); [boattail base note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/subsonic-boattail-base-drag.md)).
  - The default 20 µm finish takes the fully rough friction above about 57 m/s (187 ft/s) on a
    1 m (3.3 ft) rocket, rougher than most hobby finishes ([#585](https://github.com/nrdptel/fusionspace-eridanus/issues/585);
    [finish note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hobby-finish-roughness.md)); a bare print may be rougher than its finish
    ([#782](https://github.com/nrdptel/fusionspace-eridanus/issues/782); [print note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/fdm-and-tube-friction.md)). The fully turbulent friction's
    warning (#18) names both.
- **Fast drag terms off the measurements, each warned of on a flight it applies to**
  ([M10.2b14](../decisions-and-roadmap.md#m10-2b14), the fast drag warnings; the same
  [list of drag warnings](../VALIDATION.md#operating-envelope) has each one's evidence):
  - From Mach 0.6 to 0.95 a coasting flat base reads up to 0.054 high on measured bases held with
    nothing behind them ([The flat base](#the-flat-base); [#68](https://github.com/nrdptel/fusionspace-eridanus/issues/68)).
    While a motor burns the base keeps that drag, which no test of a hobby motor's jet checks.
    NACA's RM-10 models, flown with their motors burning, measured a base thrust from Mach 0.8 to
    1.8, so the rule reads high on them
    ([#667](https://github.com/nrdptel/fusionspace-eridanus/issues/667); [power-on note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/power-on-base-drag.md)).
  - Faster than sound, the Basic Finner's whole drag, with its wedge fins' drag from published
    figures, reads 7.0% high at Mach 1.077 and 7.5% to 22.8% low from Mach 1.293 to 3.147, cause
    not found
    ([#1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513); [The Basic Finner's drag](#the-basic-finners-drag-and-pitch-damping-against-drevs-range)).
    Past Mach 1 HPR Sim reads under RASAero II's Calisto on its 2018 fins, by 10.1% at Mach 1.05 and 5.1% to 14.9%
    from Mach 1.2 to 2.0 ([#678](https://github.com/nrdptel/fusionspace-eridanus/issues/678)). Its rows read low from Mach 1.05, so the warning takes its low side
    from Mach 1, by extension, up to Mach 1.077.
  - From Mach 0.8 to 1.2, on Hart's measured fin-stabilized body, HPR Sim's formulas worked by hand
    read the whole drag 7% to 23% high, peaking at Mach 1.05, as the flight does ([#635](https://github.com/nrdptel/fusionspace-eridanus/issues/635);
    [transonic rise note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/transonic-drag-rise.md)); what that does to a real flight's apogee
    is not yet sized ([#709](https://github.com/nrdptel/fusionspace-eridanus/issues/709)). What the square trailing edge's supersonic base drag above
    does to a whole rocket is not yet sized either ([#622](https://github.com/nrdptel/fusionspace-eridanus/issues/622)). Hart's figures above are worked by
    hand from HPR Sim's formulas, not flown: his body isn't yet built as a design to fly beside his
    measured curve, which [#635](https://github.com/nrdptel/fusionspace-eridanus/issues/635) will do.

## Limits and verification

What the models leave open, and the checks that pin them against worked examples, wind tunnels and
other programs.

### Validity and open questions

- **A flared body's supersonic normal force rests on one measured flare.** Since
  [M1.8e17](../decisions-and-roadmap.md#m1-8e17) a conical flare flies the shock-expansion method
  while its corner's shock is attached. This moves a flared rocket's center of pressure forward
  by a tenth to a quarter of a caliber against its earlier model
  ([evidence row G28](../evidence.md#g28)). The one measurement beside
  it is TN D-4865's model 2, an 18.5° flare on a 2.75° cone. The results are −1.9% and +7.0% at Mach 1.9 and 2.3,
  and +13.4% at 2.96. They are +51.5% and +50.4% at 3.95 and 4.63, where that flare's boundary layer is
  separated ([What a marched flare is worth](#what-a-marched-flare-is-worth)). No other flare
  angle, and no other body, has been checked. Two more things about that model are open. The
  attachment test is a wedge's limit, not a flare's own
  ([A flare through the method](#a-flare-through-the-method)). And a near-flat flare has its one
  element read by the older generalized method, which leaves a step at the corner's crossing.
  The step is +0.129% of the normal force and 0.0051 calibers on the tests' rocket. It is as much as +4.34% and 0.251
  calibers on the two bodies whose shoulder is short. There the region sits at degrees rather than
  thousandths of one ([A near-flat flare](#a-near-flat-flare)).
- **Nothing measures a step in radius faster than sound.** The march crosses a step, and the step adds
  a share by rule: a 16° boattail's stepping down, slender-body theory's stepping up. For each
  millimeter of radius on a 54 mm (2.1 in) rocket, the center of pressure may read up to 0.09 calibers
  too far aft, or 0.35 with fins half the size ([A step in radius](#a-step-in-radius),
  [issue #87](https://github.com/nrdptel/fusionspace-eridanus/issues/87)). A lip out of its
  boattail's wake and a flare that isn't conical carry slender-body theory's share, unmeasured too
  ([#120](https://github.com/nrdptel/fusionspace-eridanus/issues/120),
  [#2127](https://github.com/nrdptel/fusionspace-eridanus/issues/2127)).
- **The body behind a steep pointed tip reads its push toward unstable low on most measured runs,**
  the side that flatters. On four cone-cylinders with tips of 33° and 40° it reads 22% low to 7% high at no
  angle of attack, and 18% low to 16% high with body lift
  ([A steep pointed tip](#a-steep-pointed-tip),
  [issue #2139](https://github.com/nrdptel/fusionspace-eridanus/issues/2139)).
- **The body alone misses the 15% target on six of eleven wind-tunnel rows**, the one
  [M1.8e set for the body faster than sound](../decisions-and-roadmap.md#m1-8e). The misses are +39.6% at
  worst (the short Arcas Robin at Mach 1.5). The body is within 5% at Mach 3.96 and 4.63. The likeliest
  cause is Jorgensen's crossflow term reading too large at the few degrees a slope is fitted over.
  But the measurement cannot split its own slope from its curvature cleanly, and one row points at
  the method instead. Closing it needs a cited rule for how the crossflow term grows from zero
  over the first few degrees. Or it needs measurements at finer angles than the reports plot. Neither is in
  hand, so the gap is left visible
  ([The body alone, against the 15% target](#the-body-alone-against-the-15-target)).
- **A center of pressure means little where the body's normal force is near zero.** A deep,
  steep transition can remove almost all the lift the nose and tube carry. HPR Sim still divides
  the moment by what is left. One test shape reports its body's center of pressure 160 calibers
  ahead of its own nose tip at Mach 1.2. It is tracked in
  [issue #104: a near-zero normal force gives a meaningless center of
  pressure](https://github.com/nrdptel/fusionspace-eridanus/issues/104). That body-alone figure is printed
  nowhere. Every center of pressure HPR Sim prints is the whole rocket's. The flight applies
  each part's moment as computed, so no number reads wrong
  ([ADR-201](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0201-the-unknown-signs.md)).
- **A blunt tip's handover is capped where the method's march still settles, not where its
  theory runs out.** The cap is 24° and the cone slopes reach 47.5°. At 30° the committed Arcas
  Robin nose reads nearer the report's own sphere-cone. But its answer starts to follow the element
  count above Mach 4, so the cap stays. What that is worth is measured on both sides in
  [What the cap is worth](#what-the-cap-is-worth). The way out is
  [issue #108: a steeper handover puts the march into $\eta < 0$ above Mach
  4](https://github.com/nrdptel/fusionspace-eridanus/issues/108).
- **A boattail steeper than 16° is worth 0.67 to 1.35 calibers of doubt**, the most at the lowest
  supersonic speeds. Nothing measures a separated boattail's supersonic normal force. HPR Sim holds
  the measured correlation at 16° rather than fading it, the conservative end
  ([the rule for a steep boattail](#the-body-faster-than-sound-in-a-flight)).
- **Large angles** are checked on wind-tunnel models only, to 28° and Mach 0.8
  ([Fins at large angles](#fins-at-large-angles)). A flight uses the model at every angle from 0° to 180°
  ([Rigid-body flight](flight.md)). So its results are least trustworthy where large angles occur:
  off the rail in a strong crosswind, and near apogee.
- **Body lift in wind** (measured by flying both codes, not against a real flight;
  [ADR-026][adr-026], [ADR-037][adr-037]). A rocket that leaves the rail slowly in
  a crosswind meets the air at a steep angle. Juno III, one of RocketPy's example rockets, leaves
  at 18 m/s (59 ft/s) in an 8.5 m/s (28 ft/s) wind, 26° off the airflow. There body lift is about half of its normal
  force. Much of it acts ahead of the rocket's center of mass, the nose's above all. So body lift moves
  the center of pressure forward and weakens the moment that
  [turns the rocket into the wind](../glossary.md#weathercocking). HPR Sim turns into it less than
  RocketPy, whose normal force has no body term. At apogee, Juno III has
  drifted 331.5 m (1,088 ft) from the pad in HPR Sim and 396.6 m (1,301 ft) in RocketPy.

  RocketPy flown with HPR Sim's rail release, fin slope and fins at large angles drifts 397.1 m
  (1,303 ft) with no body lift, and 328.1 m (1,076 ft) with Jorgensen's. $\eta C_{dn}$ is about
  0.91 at that speed ([Body lift](#body-lift)). A fifth of that change is body lift's sideways push
  alone; the rest is the turn. With a constant $K$ across [G]'s range, the drift runs from 281.2 m
  (923 ft) at $K = 1.5$ to 321.1 m (1,053 ft) at 1.0. It is 313.3 m (1,028 ft) at $K = 1.1$, the
  value HPR Sim used before [M1.8e6](../decisions-and-roadmap.md#m1-8e6). Calisto, off
  the rail at 28 m/s (92 ft/s) and 11°, changes its drift by under 0.5% across that range. Which is nearer a
  real flight is open: the [real flights](../accuracy.md#real-flights) so far compare heights, not
  drift.
- **No airfoils.** Fins use the flat-plate lift slope ($2\pi$ per radian in two dimensions). An airfoil
  lift curve, such as the one Juno III's example gives its fins, is not modeled. RocketPy uses
  it, and its fin slope there is 7.6% steeper ([ADR-026][adr-026]).
- **Broadside and tail first.** At $\alpha = 90^\circ$ hobby fins take about a sixth to three
  fifths of their slope's force, by [DATCOM]'s 1.2 for a flat plate square to the air. Past 90° they mirror: air from
  30° off the tail pushes them as hard as air from 30° off the nose. No measurement here checks that.
  It can hold a falling rocket tail first. The level 1 guide rocket, flown with no parachute, glides down and hits at
  16.4 m/s (54 ft/s), 10.3 m/s (34 ft/s) of it downward. Before this curve it fell nose first and hit at 70.8 m/s (232 ft/s).
  So never read a fall with nothing open as a slow one: the speed can read far too slow, and HPR Sim warns that the
  landing is not a prediction. A main that opens low with no drogue is in that fall too, so the speed
  and load at its opening can read far too low.
- **Speed.** The normal force and the drag buildup cover $0 \le M < 5$; a drag table covers any
  Mach number.
  - The drag buildup's transonic and supersonic terms are [N09]'s semi-empirical ones. [N09]
    expects them "to be reasonably accurate to at least Mach 1.5" (p. 94). Against the one wind tunnel a sharp fin flown by them reads far high from about Mach 1.2 ([Drag limits](#drag-limits)). Noses and
    airfoil fins past Mach 1.2 no longer take his terms
    ([Drag through Mach 1](#drag-through-mach-1)).
  - Between Mach 0.8 and linear theory's start $M_s$, the normal force is the straight-line join
    of [Fins through Mach 1](#fins-through-mach-1). Against the wind tunnel its slope reads up to
    29.7% high (Mach 0.9), and its CP 0.76 to 1.41 calibers aft at Mach 0.9: the flight margin reads high
    ([#1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198) warns). The body alone reads up to 39.6% high, at Mach 1.5, and still 13.5% to 16.6% high at Mach 2.96. It is within
    5% from Mach 3.96 to 4.63 ([Normal force through Mach 1](#normal-force-through-mach-1)).
  - Below the join, from Mach 0.6 (the slowest point of the TN D-4013 tunnel tests) to 0.8, the
    fins are still on Prandtl-Glauert, yet the short Arcas Robin model's CP reads 0.219 calibers aft of the report's curve at Mach 0.6 and 1.005 at 0.8, each beyond the reading's ±0.055. The
    long model reads 0.195 aft at 0.8, beyond its ±0.071, and 0.219 calibers forward at Mach 0.6. The
    short model's misses depend on the angles they are fitted over: fitted on the tunnel's plotted
    points from −3° to 4°, it reads 0.31 calibers forward at Mach 0.6 and 0.25 aft at 0.8
    ([the fit](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/arcas-fin-share-cp-station.md)).
    Below Mach 0.6 the tunnel has no data. A flight from Mach 0.6 may have its margin read high
    ([#1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290) warns, quoting the
    report's-curve figures, 0.19 to 1.01 calibers, the larger side, and the −3° to 4° fit's 0.25). A
    flight past Mach 0.8 prints both #1290 and #1198: they quote different tunnel points, and
    aren't added together.
  - [N09] eq. 3.35–3.36 would start moving a fin set's CP aft at Mach 0.5. By Mach 0.8 the CP would reach about 0.30 of the
    way along its mean aerodynamic chord (MAC, defined under *Fins*) for
    aspect ratio 1.6. Aspect ratio measures how long the span is against the chord. HPR Sim keeps 0.25 to
    Mach 0.8: the Arcas Robin's measured CP moves forward, not aft, from Mach 0.6 to 0.8.

### Verification

- **Barrowman's worked examples** (`hpr_aero::tests::barrowman_worked_examples`). Inputs and printed results, with page numbers, are in the [fixture](../glossary.md#reference-value-and-fixture) [`validation/fixtures/aero/barrowman-worked-examples.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/barrowman-worked-examples.json). Every printed component and total must agree within 1%. Measured:

  | example | slope $C_{N\alpha}$, per rad: HPR Sim / printed | CP: HPR Sim / printed (in) |
  |---|--:|--:|
  | Testbed II [B66] pp. 41–45 | 21.397 / 21.44 (−0.20%) | 16.703 / 16.7 (+0.02%) |
  | Aerobee 350 [B66] pp. 47–50 | 21.449 / 21.5 (−0.24%) | 390.48 / 391 (−0.13%) |
  | Javelin [TIR] pp. 21–22 | 35.927 / 35.9 (+0.07%) | 11.286 / 11.3 (−0.13%) |
  | **Recruiter [TIR] pp. 23–25, HPR Sim's model: outside 1%** | **36.416 / 35.4 (+2.87%)** | 15.665 / 15.6 (+0.42%) |
  | Recruiter with TIR-33's six-fin rule substituted | 35.415 / 35.4 (+0.04%) | 15.627 / 15.6 (+0.17%) |
  | Arcon-Hi, two stages [TIR] pp. 27–29 | 96.163 / 96.2 (−0.04%) | 20.803 / 20.8 (+0.02%) |
  | Arcon-Hi, sustainer alone | 32.257 / 32.2 (+0.18%) | 17.845 / 17.9 (−0.31%) |

  - **With HPR Sim's own model, every CP agrees within 1%, and every slope but the Recruiter's.** Its six-fin slopes are +3.42% (fins) and +2.87% (total). Those are the only 2 of the 38 printed values (19 slopes, 19 CPs) outside 1%, and the test pins that list.
  - With TIR-33's six-fin rule substituted for the Recruiter, the worst is the Testbed II nose CP, −0.77%: [B66]'s $0.466\,L$ fit against the integrated tangent ogive.
  - CPs are compared as stations from the nose tip. Measured from each part's own front, two printed values miss 1%. One is the Testbed II boattail (0.655&nbsp;in against 0.72 in, −9%, Barrowman's diameter ratio slip). The other is the Javelin fins (0.653&nbsp;in against 0.66 in, −1.1%, rounding).
  - **Recruiter's six fins.** TIR-33 scales six fins by $N/2$ with $K = 1 + 0.5\,R/(S + R)$ and no fin-count factor. With HPR Sim's own rule (0.913 and the full $K$), the fins are +3.42% and the total +2.87% from the print. The difference between the two rules accounts for +3.22% and +2.83% of that. The test checks the TIR-33 rule within 1% (slopes and CP weighting) and reports HPR Sim's own values. It checks that the rules differ by more than 2%.
  - The printed mid-chord lengths were measured or rounded. HPR Sim computes them from the geometry (Aerobee: 39.7&nbsp;in printed, 40.50&nbsp;in geometric). The fixture's notes list each slip in the printed arithmetic.
- **[Loft lessons](../glossary.md#loft-lesson)**, each with what it concerns:
  - [L7](../decisions-and-roadmap.md#l7), a fin slope and CP that never changed with Mach:
    `fins::tests::fin_cna_compressibility_reduces_to_barrowman_at_m0`
  - [L8](../decisions-and-roadmap.md#l8), no correction for five to eight fins:
    `fins::tests::six_fin_cna_applies_fin_count_factor`
  - [L9](../decisions-and-roadmap.md#l9), the conical transition's CP formula used for every shape:
    `body::tests::ogive_transition_cp_uses_volume_form`
  - [L10](../decisions-and-roadmap.md#l10), elliptical fins given a trapezoid's sweep:
    `fins::tests::elliptical_fin_cna_uses_zero_midchord_sweep`
  - [L89](../decisions-and-roadmap.md#l89), Barrowman's values worked by hand, a check kept from Loft's tests:
    `tests::barrowman_hand_values`. A cone's slope is 2 with its CP at $2L/3$ ($L$ its length). A conical transition from 20 to 40 mm (0.79 to 1.6 in) radius over 0.1 m (0.33 ft) has a slope of 1.5. Its CP is 0.05556 m (0.1823 ft) aft of its fore end. An elliptical fin's CP is $0.28779\,c_r$ aft of its root leading edge.
- **Limits and invariants** (`body::tests`, `fins::tests`, `model::tests`):
  - Cylinders and thin transitions; body lift at 0 and 90°.
  - Eq. 57 and 76a closed forms against the same trapezoid as a polygon (1e-13).
  - A 2000-gon ellipse, and a jagged fin.
  - Prandtl-Glauert against [B67] eq. 3-6 written with the aspect ratio, and its $M \to 1$ limit.
  - Roll sums against direct sums; a two-fin set along and across the flow.
  - Mach changes only the fins.
  - Supersonic linear theory on a rectangle, whose slope and CP have closed forms, including a tip cone that crosses the root.
  - Outlines of each planform; where linear theory starts.
  - A proptest (a rule checked on many random inputs): scaling every length leaves slopes unchanged and scales the CP; the reference diameter scales slopes only.
  - Refusals: nine fins, Mach 5 for the normal force and for the drag buildup, angles out of range.

#### Normal force through Mach 1

Two references, in the fixture
[`validation/fixtures/aero/normal-force-vs-mach.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/normal-force-vs-mach.json),
which `cargo xtask aero` writes and `tests::normal_force_against_mach` recomputes and pins
([ADR-027][adr-027]). The targets, set before measuring: $C_{N\alpha}$ within 15% and the CP within 0.5
calibers (a caliber is one reference diameter). 13 of the 37 rows miss, each for a measured
reason below.

- **A wind tunnel.** NASA tested half-scale models of the Arcas Robin sounding rocket from Mach 0.6 to 4.63 ([D4013], [D4014]). The short model has a nose 4.2 calibers long, a cylinder, a 15° boattail and four trapezoidal fins swept 30°, 18.2 calibers long in all. A longer version is 23.8 calibers long. The reports print only plots, so their points were read off the pages into [`validation/fixtures/aero/arcas-robin-wind-tunnel.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-wind-tunnel.json). It records every figure and page, and each $C_N$ is read to about ±0.01 to ±0.02. The designs model the reports' nose, a table of coordinates rather than a named shape, as a power-series nose with the same volume. That sets its slender-body CP. They model the planform within 2.4%. The slope is the straight line fitted through the plotted $C_N$ from about −4° to +4°. So HPR Sim's $C_N$ is fitted the same way at the same angles. Its CP is taken over −2° to 2°, the reports' low angles.
- **RASAero II,** another code, for Calisto from Mach 0.1 to 2.0. Its potential-flow slope and CP come from the export RocketPy's first commit shipped. The slope is the attached-flow part, without the crossflow lift its export adds from Mach 0.95. They are compared with HPR Sim's small-angle values.

The short model (the Arcas Robin itself, 18.2 calibers long), rows outside the targets in bold.
The last column is the body alone: the fins-off wind-tunnel reading, and HPR Sim's body terms fitted
the same way. The design's lip sits in the boattail's wake and adds no lift of its own faster than sound
([A lip in a boattail's wake](#a-lip-in-a-boattails-wake)). The design's vertical tip flies behind a
Newtonian cap ([Blunt tips](#blunt-tips)). So the body flies the method to its base from Mach 1.2.
With fins off it reads 3.06 to 3.94 per radian from Mach 1.5, where it read 1.90 to 2.09 on slender-body
theory. Below the join its [body lift](#body-lift) grows as $\sin^2\alpha$ and with the crossflow Mach number. So
the body terms' fitted slope moves a little with Mach and with the angles each plot covers (1.90
to 2.09). From Mach 0.6 to 1.2 the fins-off readings, on a coarse grid (±0.02 per point), scatter
from 1.41 to 2.88 with no trend. So they don't settle whether HPR Sim's 1.91 is high there.

| Mach | $C_{N\alpha}$ measured, per rad | HPR Sim, per rad | difference | CP measured, m | HPR Sim CP, m | difference, calibers | body alone, measured / HPR Sim, per rad |
|--:|--:|--:|--:|--:|--:|--:|--:|
| 0.6 | 11.05 | 11.08 | +0.3% | 0.7770 | 0.7895 | +0.22 | 1.53 / 1.91 |
| **0.8** | 9.92 | 11.37 | +14.7% | 0.7375 | 0.7949 | +1.00 | 1.41 / 1.90 |
| **0.9** | 10.22 | 13.25 | +29.7% | 0.7447 | 0.8249 | +1.40 | 2.44 / 1.91 |
| **0.95** | 11.88 | 14.17 | +19.2% | 0.7952 | 0.8370 | +0.73 | 2.88 / 1.92 |
| 1 | 15.79 | 15.06 | −4.6% | 0.8690 | 0.8475 | −0.38 | 1.58 / 1.92 |
| **1.2** | 15.42 | 18.53 | +20.2% | 0.8862 | 0.8798 | −0.11 | 2.43 / 1.92 |
| 1.5 | 13.43 | 14.64 | +9.0% | 0.8137 | 0.8273 | +0.24 | 2.19 / 3.06 |
| 1.8 | 11.99 | 12.44 | +3.8% | 0.7908 | 0.7880 | −0.05 | 2.61 / 3.28 |
| 2.3 | 9.89 | 10.49 | +6.0% | 0.7505 | 0.7366 | −0.24 | 3.08 / 3.59 |
| 2.96 | 8.77 | 9.08 | +3.6% | 0.6967 | 0.6854 | −0.20 | 3.28 / 3.83 |
| 3.96 | 7.73 | 7.84 | +1.4% | 0.6312 | 0.6326 | +0.03 | 3.88 / 3.94 |
| 4.63 | 7.55 | 7.29 | −3.4% | 0.5876 | 0.6068 | +0.34 | 4.15 / 3.94 |

| reference, Mach | $C_{N\alpha}$ difference | CP difference, calibers | rows within both targets |
|---|--:|--:|---|
| Arcas, long, 0.6 and 0.8 | +6.4%, +14.7% | −0.22, +0.20 | 2 of 2 |
| Arcas, long, 0.9 to 1.2 | −6.2% to +27.1% | +0.67 to +2.41 | 0 of 3 |
| Arcas, long, 1.8 to 2.96 | +8.3% to +9.2% | −0.53 to −0.44 | 1 of 3 |
| Arcas, long, 3.96 and 4.63 | +2.7%, −2.5% | −0.14, +0.20 | 2 of 2 |
| Calisto against RASAero II, 0.1 to 0.7 | +0.1% to +10.1% | −0.08 to +0.43 | 4 of 4 |
| Calisto against RASAero II, 0.8 to 2.0 | −6.3% to +21.9% | −0.44 to +0.95 | 7 of 11 |

What the misses come from:

- **Faster than sound, every slope now passes, and the long model's CP at Mach 1.8 and 2.3 does not.** Until [M1.8e7](../decisions-and-roadmap.md#m1-8e7) and [M1.8e8](../decisions-and-roadmap.md#m1-8e8) the committed designs' vertical tip and lip kept the shock-expansion method off. So their bodies flew slender-body theory past Mach 1. They lifted 2.0 to 2.6 per rad where the tunnel's body alone lifts 2.2 to 4.6. The short model read −16.3% at Mach 2.96 and −28.0% at 4.63. With the cap ([Blunt tips](#blunt-tips)) and the lip adding no lift of its own in the boattail's wake ([A lip in a boattail's wake](#a-lip-in-a-boattails-wake)), the body grows with Mach. It grows as the measurement does, though less steeply.  The whole rocket's rows from Mach
  1.5 read +9.0% to −3.4% (short) and +9.2% to −2.5% (long). What is left is the body reading *high*: 15% to 19% above the tunnel fins off, at Mach 1.8 and 2.3 on the long model. That pulls the whole rocket's CP 0.53 and 0.52 calibers forward of the measured one, just outside the half-caliber target. [M1.8e6](../decisions-and-roadmap.md#m1-8e6) sized that excess and left it ([ADR-037][adr-037]). The body alone is judged against the 15% target in [The body alone, against the 15% target](#the-body-alone-against-the-15-target).  The fins' share is the fins-on reading less the fins-off one. It agrees with HPR Sim's fins within −1.5% to +6.9% at Mach 3.96 and 4.63. That agreement carries about 5% of doubt of its own. Over the boattail the models' fin roots follow its 15° surface below the cylinder. The design leaves that strip out, about 0.32 in² of each fin's 5.8 in² (5.5%).
- **Mach 0.6, within the targets by errors that cancel.** Both models pass there. But HPR Sim's body is 25% and 19% above the fins-off readings, which are poorly determined at these speeds. HPR Sim's fins' share is 3.6% below the measured one on the short model and 3.3% above it on the long one. Until the fins' curve at large angles ([M1.14e](../decisions-and-roadmap.md#m1-14e)) it was 9.3% and 3.9% below.
- **Mach 0.8 to 0.95, worse with the fins' curve.** These slopes are lines fitted to 4°, where the curve adds about 7% to a fin's force at Mach 0.8, and about 5% at 0.9. That took the short model's slope from +9.5% to +14.7% at Mach 0.8 and from +25.0% to +29.7% at 0.9, and moved its CP 0.09 and 0.06 calibers further aft. The slope at zero angle is the same as before, and it is what reads high here.
- **Transonic, Mach 0.8 to 1.2.** The fins' measured share lifts less at Mach 0.8 and 0.9 than at
  0.6, then jumps at Mach 1. HPR Sim's fins lift more, by Prandtl-Glauert and then along the join to linear theory's peak at $M_s$ (1.2 for these fins). The long model's CP jumps forward at Mach 1, 2.41 calibers from HPR Sim's. No closed-form method covers this region, and the join is not fitted to it.
- **RASAero II** keeps its slope and CP constant through subsonic flow, where HPR Sim's rise with Prandtl-Glauert, so they part from Mach 0.8. Past Mach 1.2 Calisto's von Kármán nose flies the shock-expansion method behind a [Newtonian cap](#blunt-tips), so its cylinder carries lift. Mach 1.5 reads +12.9% and Mach 2 +8.3% (−3.1% and −16.8% on slender-body theory, before [M1.8e7](../decisions-and-roadmap.md#m1-8e7)). The wind tunnel sides with neither there. Below that the agreement is partly by construction: the Calisto design has the 2018 fins because they reproduce this export at low speed ([ADR-009][adr-009]). Past Mach 1 the result rests on the choice of RASAero's columns. RASAero's secant slope and CP to 4° include its crossflow lift. Against them, 3 of the 11 rows from Mach 0.8 are within the targets, not 7. The tightest of the three passes at Mach 1 by 0.00002 calibers. Against them Mach 2 is −9.6%. That comparison is a summary in the fixture's `secant_comparison`, not a second set of rows. The export stays in `refs/`, and the fixture commits its values once ([ADR-009][adr-009], [ADR-027][adr-027]). Calisto has no fins-off data, so its body and fins can't be split as the wind tunnel's can.

So, for fins like these, whose linear theory starts at $M_s = 1.2$, trust HPR Sim's slope to about
10% from Mach 1.5 up. From Mach 1.5 up, trust its CP to about half a
caliber. The long model misses that by 0.03 at Mach 1.8 and 0.02 at 2.3. Between Mach 0.8 and
$M_s$, in the join, trust neither. A fin set's own $M_s$ is
[`FinSetAero::fin`](../api/hpr_aero/model/struct.FinSetAero.html#structfield.fin)`.supersonic_mach`,
from [`AeroModel::fin_sets`](../api/hpr_aero/model/struct.AeroModel.html#method.fin_sets). Fins
swept further back start later: a leading edge swept 48° starts at Mach 1.5, and until then it is in
the join. Nothing past Mach 4.63 has been checked, though the model runs to 5.

##### The body alone, against the 15% target

What this covers: how far HPR Sim's body alone is from NASA's measurement of the same body, and
where the remaining gap sits.

> **How far to trust it.** At Mach 3.96 and 4.63 the two agree within
> 5%. Below that HPR Sim reads up to 40% high. On five of the six rows outside the target most of that
> excess is [body lift](#body-lift); on the sixth it is the [method](#bodies-faster-than-sound)
> itself.

The milestone [M1.8e](../decisions-and-roadmap.md#m1-8e) set a target before any of this was
built: the Arcas Robin's body alone within 15% at every Mach number from 1.5. It had a second part: both
configurations' whole-rocket slope within 15% at Mach 3.96 and 4.63. **The second half is met**
(+2.7% to −3.4%). **The first is not**, on six of eleven rows, and this is where they stand
([ADR-040][adr-040]).

- **Rows outside the target are in bold.** Slopes are on the body's cross-section.
- **$M/f_n$** is the Mach number over the nose's [fineness](../glossary.md#fineness-ratio), the argument TN 3527 ([SD56]) states its method for from 0.4 to 2. One row, the short model at Mach 1.5, is below that at 0.36.
- **measured** and **HPR Sim** are the straight-line slopes fitted at the tunnel's plotted angles, as [ADR-036, which fixes how these comparisons are fitted][adr-036] judges them.
- **at $\alpha \to 0$** is the slope at zero angle. HPR Sim's is the method alone, since body lift vanishes there. The measurement's comes from fitting its points with $C_N = a\alpha + b\alpha\lvert\alpha\rvert$, the form the tunnel's own curves follow, and $a$ is quoted with its [standard error](../glossary.md#standard-error).
- **curvature** is the rest: the fitted slope less the slope at $\alpha \to 0$. For HPR Sim it is body lift.

| model | Mach | ratio $M/f_n$ | measured, per rad | HPR Sim, per rad | difference | measured at $\alpha \to 0$, per rad | HPR Sim at $\alpha \to 0$, per rad | slope ratio, HPR Sim ÷ measured at $\alpha \to 0$ | curvature ratio, HPR Sim ÷ measured |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| short | **1.5** | 0.36 | 2.192 | 3.059 | +39.6% | 1.779 ± 0.32 | 1.894 | 1.06 | 2.82 |
| short | **1.8** | 0.43 | 2.613 | 3.278 | +25.5% | 2.519 ± 0.33 | 2.131 | 0.85 | 12.20 |
| short | **2.3** | 0.55 | 3.078 | 3.588 | +16.6% | 2.196 ± 0.32 | 2.384 | 1.09 | 1.37 |
| short | **2.96** | 0.71 | 3.284 | 3.830 | +16.6% | 2.184 ± 0.30 | 2.604 | 1.19 | 1.11 |
| short | 3.96 | 0.95 | 3.884 | 3.939 | +1.4% | 2.694 ± 0.32 | 2.728 | 1.01 | 1.02 |
| short | 4.63 | 1.11 | 4.149 | 3.943 | −5.0% | 2.758 ± 0.32 | 2.712 | 0.98 | 0.89 |
| long | **1.8** | 0.43 | 3.159 | 3.758 | +19.0% | 1.920 ± 0.42 | 2.131 | 1.11 | 1.31 |
| long | **2.3** | 0.55 | 3.525 | 4.061 | +15.2% | 2.245 ± 0.41 | 2.384 | 1.06 | 1.31 |
| long | 2.96 | 0.71 | 3.868 | 4.391 | +13.5% | 2.521 ± 0.36 | 2.605 | 1.03 | 1.33 |
| long | 3.96 | 0.95 | 4.455 | 4.420 | −0.8% | 3.129 ± 0.41 | 2.733 | 0.87 | 1.27 |
| long | 4.63 | 1.11 | 4.615 | 4.419 | −4.2% | 2.877 ± 0.41 | 2.718 | 0.94 | 0.98 |

**What the rows say, and what they can't.** What is solid is the first three number columns. On six
rows HPR Sim's fitted slope is 15% to 40% above the tunnel's. The split into a slope at $\alpha \to 0$ and a curvature is softer. The tunnel plots seven points over about ±4.5°. In a fit of
$C_N = a\alpha + b\alpha\lvert\alpha\rvert$ over so short a span the two terms trade off almost exactly: their
correlation is −0.96. A fit that reads $a$ low must read $b$ high. So the measurement's own split
carries the standard errors in the table (±0.30 to ±0.42 per radian). The widest of them is on a
slope of 1.920. The curvature, being the same slope subtracted from another, carries at least
as much.

**Where the gap most likely is.** At $\alpha \to 0$ HPR Sim is within 1.5 standard errors
of the measurement on every row outside the target (0.3 to 1.4 of one). So the readings cannot
convict the shock-expansion method, the Newtonian cap or the boattail's measured share. On five of
those six rows most of the fitted gap sits in the curvature instead. That is what the rest of the plotted
angles add, which for HPR Sim is body lift. The sixth is the short model at Mach 2.96, where 77% of
the gap is HPR Sim's slope at $\alpha \to 0$, 1.2 times the measured one. There the method itself, not body
lift, carries most of the miss. HPR Sim's curvature is 1.3 to 2.8 times the measured one below Mach
2.96, and 1.1 to 1.3 times at Mach 2.96. It is 0.89 to 1.27 times at Mach 3.96 and 4.63. The ×12.20
on the short model at Mach 1.8 is not a measurement of anything. The tunnel's own curve barely bends
there (0.094 per radian, against an uncertainty three times its size). So the ratio's denominator
is consistent with zero.

The likeliest single cause is Jorgensen's crossflow term, which [ADR-037][adr-037] chose because
the tunnel's high-angle points support its size. At the few degrees these slopes are fitted over, that term
reads too large. Two other explanations are open, and the readings do not close them. First, the short
model at Mach 1.5 (the worst row, +39.6%) sits at $M/f_n$ 0.36, below the 0.4 that TN 3527 states
its method for. Second, the same model at Mach 2.96 points at the method rather than at body lift.

**What would close it.** A cited rule for how the crossflow term grows from zero over the first few
degrees. Or measurements of this body at finer angles than the reports plot. Neither is in hand,
so the gap is left visible here rather than tuned away. The rows are in
[`validation/fixtures/aero/arcas-robin-body-gap.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-body-gap.json),
written by `cargo xtask aero`, and a test pins which rows are outside.

#### Checking the shock-expansion method

A flight uses the second-order shock-expansion method of [Bodies faster than sound](#bodies-faster-than-sound)
from Mach 1.2 on the bodies it covers. It is checked against two references in the fixture
[`validation/fixtures/aero/shock-expansion.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/shock-expansion.json).
`cargo xtask aero` writes it, and `shock_expansion::tests::against_tn3527_and_the_arcas_robin`
recomputes every value and pins every miss ([ADR-033][adr-033]).

To check a share by hand from outside the crate,
[`ShockExpansionBody::element_flows`](../api/hpr_aero/shock_expansion/struct.ShockExpansionBody.html#method.element_flows)
reports each element's flow. That is the state behind its corner, the tangent cone it relaxes toward, how
fast it does so, and the radius eq. 19 needs. The library's own hand integral of a
boattail and the tube behind it uses that flow (`footnote_eights_boattail_share_by_hand`).

**The tip cone's flow** (`cone_flow_agrees_with_naca_1135_charts`), against [R1135]'s cone
charts 5 to 7 at Mach 1.5 to 3 and cones of 10° and 20°. The shock angle is within 0.3°, the
surface pressure coefficient within 0.004 and the surface Mach number within 0.015. These bounds are twice the
charts' reading error, since the charts are drawn for $\gamma = 1.405$ and HPR Sim uses 1.4. At Mach 2 on a 10°
cone HPR Sim gives a shock at 31.21° against the chart's 31.25°.

**The report's own tables** ([SD56] Tables I and II, transcribed from the page images into
[`tn3527-bodies.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/tn3527-bodies.json)).
They cover 144 bodies at Mach 3, 4.24, 5.05 and 6.28. These are cones and tangent ogives of fineness 3, 5 and 7, on cylinders of 0 to 10
calibers. For each they give the method's slope and CP, as its
authors computed them by hand in 1956. For all but the 8-caliber cylinders they also give NASA's
wind-tunnel measurements. The targets were set before measuring: within 0.05 per radian and
0.1 calibers of the report's values. Against the measurements the target is ±0.2 per radian and ±0.2 calibers, within the
range of the maximum errors the report estimates. Each cell counts the rows within the target, then gives the range of HPR
Sim's value less the reference's, written "off by":

| nose | slope within 0.05 per radian of the report's | CP within 0.1 caliber of the report's | slope within 0.2 per radian of the measured | CP within 0.2 caliber of the measured |
|---|---|---|---|---|
| cone, fineness 3 | 24 of 24 (off by −0.006 to +0.024) | 24 of 24 (off by −0.003 to +0.040) | 20 of 20 (off by −0.128 to +0.145) | 19 of 20 (off by −0.194 to +0.250) |
| cone, fineness 5 | 23 of 24 (off by −0.003 to +0.066) | 24 of 24 (off by −0.003 to +0.072) | 20 of 20 (off by −0.075 to +0.176) | 19 of 20 (off by −0.165 to +0.272) |
| cone, fineness 7 | 11 of 24 (off by −0.001 to +0.146) | 16 of 24 (off by −0.003 to +0.257) | 18 of 20 (off by −0.061 to +0.251) | 16 of 20 (off by −0.153 to +0.328) |
| tangent ogive, fineness 3 | 12 of 24 (off by −0.115 to +0.014) | 19 of 24 (off by −0.670 to +0.062) | 19 of 20 (off by −0.278 to +0.008) | 17 of 20 (off by −0.540 to +0.104) |
| tangent ogive, fineness 5 | 15 of 24 (off by −0.134 to +0.009) | 20 of 24 (off by −0.181 to +0.090) | 20 of 20 (off by −0.111 to +0.138) | 19 of 20 (off by −0.143 to +0.217) |
| tangent ogive, fineness 7 | 17 of 24 (off by −0.072 to +0.013) | 22 of 24 (off by −0.107 to +0.128) | 20 of 20 (off by −0.107 to +0.142) | 19 of 20 (off by −0.206 to +0.147) |

The 12 cones with no cylinder only read Fig. 2 back, so against the report's values they check
the hand reading, not the method.

A worked example: a cone of fineness 5 on a cylinder 4 calibers long, at Mach 4.24. Slender-body
theory gives 2 per radian at any length. The tip cone alone gives 1.868 (Fig. 2). With the
cylinder HPR Sim gives 2.922, the report 2.91, and the wind tunnel 2.84.

Against the measurements, 117 of 120 slopes and 109 of 120 centers of pressure are within
the target's ±0.2. Against the report's own values, 102 of 144 slopes and 125 of 144 centers of
pressure are within 0.05 and 0.1. That is 75 of the 528 comparisons outside, so the targets are
not met ([ADR-033][adr-033] records it):

- **Against the report's own values** (61 misses), in two kinds.
  - *Where the march stays inside the method's limit* (49 misses), HPR Sim follows the printed equations and the printed values depart from them. The largest misses are two. One is the fineness-7 cone on long cylinders (HPR Sim high, up to +0.146 at Mach 6.28 over 10 calibers). The other is the ogives (HPR Sim low, most at fineness 5 and Mach 3, down to −0.134). The evidence is a second implementation of the same equations, written from the paper with its own cone solver. For the cone-cylinders it used the report's closed form (its Appendix C), for the ogives its ten-element march. With HPR Sim's hand-read Fig. 2, the second implementation agrees with HPR Sim within 0.0001 per radian on all 72 cone-cylinders. With the same Fig. 2 it agrees within 0.0006 per radian and 0.0003 calibers on the 60 ogive-cylinders that stay inside the limit. It is an uncommitted scratch script by the same author, so it can't be rerun from the repository. It can't catch a misreading both share. Why the printed values differ is not known. The report took its cone pressures from charts (its Fig. 1), and a thin cone's small pressure differences are sensitive to them. That is a guess, not a finding.
  - *Where the march reaches the method's limit* (12 misses), on the fineness-3 ogive at Mach
    5.05 and 6.28, near the tip. There HPR Sim's CP at Mach 5.05 sits 0.19 to 0.67 calibers ahead of the report's. The report's measurements agree with the report, so this is HPR Sim's gap, not the report's. The report doesn't say how it continued past its limit. Carrying the pressure gradient on through the reduced elements comes closer at Mach 5.05 but further at Mach 6.28. The result doesn't settle as elements are added. This is open ([issue #81](https://github.com/nrdptel/fusionspace-eridanus/issues/81)).
- **Against the measurements** (14 misses), in four groups:
  - *The fineness-7 cone on long cylinders* (6). The report is already 0.07 to 0.15 high there, and HPR Sim, following the closed form, adds more.
  - *Rows where the report is itself 0.20 to 0.22 off* (3): the fineness-5 and fineness-3 cones' CP at Mach 6.28 over 10 calibers. The third is the fineness-5 ogive's at Mach 5.05 over 10.
  - *The fineness-3 ogive at Mach 5.05* (4): the limit above; the worst misses, −0.278 per radian and −0.540 calibers.
  - *The fineness-7 ogive's CP at Mach 5.05 over 4 calibers* (1): −0.206, just outside, where the report reads −0.13.

**The Arcas Robin** ([D4014], the wind tunnel of
[Normal force through Mach 1](#normal-force-through-mach-1)). The method needed a pointed tip when
this comparison was made. The committed nose, behind the cap it now takes, is compared in
[Blunt tips](#blunt-tips). So here the nose is the secant ogive (a circular arc meeting the body at an angle) through the tip
and base. It best fits the report's coordinate table and is 4.17 calibers long. So the report's
Mach-over-fineness range of 0.4 to 2 covers Mach 1.67 to 8.3. The arc radius is 1.744 times a
tangent ogive's, the nose misses the table by 0.003&nbsp;in
rms, and its tip half-angle is 10.76°. HPR Sim's committed design keeps its power-series nose, whose
tip is blunt. The measured slope is the fins-off reading fitted over the plotted angles, as
above. It includes the boattail, the lip behind it, and crossflow lift at those angles. The
method has neither the lip nor crossflow at $\alpha \to 0$, and takes the boattail only by the report's
footnote 8. So the target is not applied here. It is applied to the body a flight flies, in
[The body alone, against the 15% target](#the-body-alone-against-the-15-target). This table is the method's own; the body a flight flies since
[M1.8e6](../decisions-and-roadmap.md#m1-8e6), with the boattail's measured share, is compared
below.

| model | Mach | measured, per rad | nose and cylinder, per rad | error | with boattail (footnote 8), per rad | error |
|---|--:|--:|--:|--:|--:|--:|
| short | 1.5 | 2.192 | 2.552 | +16.4% | 2.375 | +8.3% |
| short | 1.8 | 2.613 | 2.724 | +4.3% | 2.580 | −1.2% |
| short | 2.3 | 3.078 | 2.931 | −4.8% | 2.828 | −8.1% |
| short | 2.96 | 3.284 | 3.124 | −4.9% | 3.056 | −6.9% |
| short | 3.96 | 3.884 | 3.300 | −15.0% | 3.262 | −16.0% |
| short | 4.63 | 4.149 | 3.371 | −18.7% | 3.345 | −19.4% |
| long | 1.8 | 3.159 | 2.724 | −13.7% | 2.581 | −18.3% |
| long | 2.3 | 3.525 | 2.932 | −16.8% | 2.829 | −19.8% |
| long | 2.96 | 3.868 | 3.127 | −19.2% | 3.059 | −20.9% |
| long | 3.96 | 4.455 | 3.313 | −25.6% | 3.275 | −26.5% |
| long | 4.63 | 4.615 | 3.395 | −26.4% | 3.369 | −27.0% |

The method's slope grows with Mach number, as the measurement does. On the short model it runs 2.55 to 3.37,
where slender-body theory keeps its nose at 2. By the end of either cylinder the lift has
died away, so the long model gets almost nothing more (3.313 against 3.300 at Mach 3.96). The long model's
measurement is 0.57 higher than the short model's. That difference goes with the longer body's larger side area,
the mark of crossflow lift. The boattail column here is the report's footnote 8, the method's own
rule. A flight used it from [M1.8e4](../decisions-and-roadmap.md#m1-8e4). Since
[M1.8e6](../decisions-and-roadmap.md#m1-8e6) a flight takes Washington and Pettis's measured share
instead (the worked example under
[The body faster than sound in a flight](#the-body-faster-than-sound-in-a-flight)).

The table above is the method alone, at $\alpha \to 0$. A flight also adds body lift, which grows as
$\sin^2\alpha$; the table leaves it out, and the measured line includes it.

**Most of that gap was the comparison, not missing lift.**
[M1.8e5](../decisions-and-roadmap.md#m1-8e5) sized each cause of it on HPR Sim's body model before
[M1.8e6](../decisions-and-roadmap.md#m1-8e6): Galejs's body lift and footnote 8's boattail.
[The research note][gap-note] has the tables. The measurement is a straight line through points
from about −5° to +4°, and crossflow lift, which grows as $\alpha\lvert\alpha\rvert$, steepens it. HPR Sim's body is fitted the same way
at the same angles. With its boattail and the body lift a flight added, it read 14.9%
to 73.2% high at every Mach number. The fixture is [`arcas-robin-gap.json`][gap-fixture], which
`cargo xtask aero` writes and `aero_gap::tests::committed_fixture_is_current` keeps current.

- Crossflow lift steepens that fitted line. In HPR Sim's body lift it adds 1.40 to 2.09 per radian. In the tunnel's own points (fitted with an $\alpha\lvert\alpha\rvert$ term, the curvature) it adds 0.09 to 1.74. From Mach 2.3 the tunnel's curvature matches body lift with a factor $K$ from 0.66 to 1.05, each ±0.18 to ±0.23 (one standard error). HPR Sim used 1.1 ([Bodies of revolution](#bodies-of-revolution)). Jorgensen's crossflow method ([J77] eq. 2.12, Fig. 4 and p. 15) gives about 0.9 for these bodies at small angles.
- The fit's slope at $\alpha \to 0$ and its curvature move together (their errors correlate at −0.95 to −0.96). So the readings can't split HPR Sim's excess between body lift and its slope at $\alpha \to 0$. With body lift at Jorgensen's size alone, HPR Sim still reads 8.2% to 60.7% high.
- The one sized cause that size is the boattail's share: TN 3527's footnote 8, which a flight used, gives −0.177 to −0.026, slender-body theory −1.324. The lip, which the method can't take, adds +0.178 by slender-body theory. A blunt tip like the tunnel's, scaled from a blunter one measured, loses 0.015 to 0.07 past Mach 3. Below Mach 3 the tangent cones' slopes are held at TN 3527's Fig. 2 Mach 3 curve. There, Sims's tables ([S64] Table 2, p. 20) move the nose and cylinder's share by −0.031 to +0.056 at most. HPR Sim's reading of [issue #81](https://github.com/nrdptel/fusionspace-eridanus/issues/81) (how it continues the method where TN 3527's relaxation condition fails) changes nothing on this body.

From then on the Arcas Robin is judged like for like, at the tunnel's angles
([ADR-036][adr-036]).

**Crossflow's size and the boattail's share, together.** Since [M1.8e6](../decisions-and-roadmap.md#m1-8e6) ([ADR-037][adr-037]), body lift takes
Jorgensen's crossflow ([Body lift](#body-lift)). A boattail takes Washington and Pettis's measured
share ([The body faster than sound in a flight](#the-body-faster-than-sound-in-a-flight)). Fitted like for like, as the tunnel's line is, the same body reads +3.4% to
+41.0%. Each change takes about half of the old excess off. From Mach 3.96 both models are within
15%. From Mach 1.5 to 2.96 HPR Sim still reads 16% to 41% high. The columns are HPR Sim's body
model before [M1.8e6](../decisions-and-roadmap.md#m1-8e6), each change alone, and both. The last
column is the current model's slope at $\alpha \to 0$, which leaves body lift out. Slopes per radian on the
body's cross-section; the measured line's standard error takes each reading's accuracy as
independent.

| model | Mach | measured, fitted, per rad | before, per rad | Jorgensen's crossflow alone, per rad | measured boattail alone, per rad | both (current), per rad | current at $\alpha \to 0$, per rad |
|---|--:|--:|--:|--:|--:|--:|--:|
| short | 1.5 | 2.19 ± 0.09 | 3.80 (+73.2%) | 3.53 (+61.2%) | 3.35 (+52.9%) | 3.09 (+41.0%) | 1.93 |
| short | 1.8 | 2.61 ± 0.09 | 3.98 (+52.2%) | 3.72 (+42.4%) | 3.57 (+36.6%) | 3.31 (+26.8%) | 2.17 |
| short | 2.3 | 3.08 ± 0.08 | 4.29 (+39.4%) | 4.03 (+30.8%) | 3.92 (+27.2%) | 3.65 (+18.6%) | 2.45 |
| short | 2.96 | 3.28 ± 0.08 | 4.54 (+38.1%) | 4.28 (+30.2%) | 4.20 (+27.8%) | 3.94 (+19.8%) | 2.72 |
| short | 3.96 | 3.88 ± 0.09 | 4.71 (+21.3%) | 4.47 (+15.0%) | 4.41 (+13.6%) | 4.17 (+7.3%) | 2.96 |
| short | 4.63 | 4.15 ± 0.09 | 4.79 (+15.5%) | 4.57 (+10.2%) | 4.51 (+8.7%) | 4.29 (+3.4%) | 3.06 |
| long | 1.8 | 3.16 ± 0.11 | 4.50 (+42.4%) | 4.20 (+33.0%) | 4.09 (+29.4%) | 3.79 (+20.0%) | 2.17 |
| long | 2.3 | 3.53 ± 0.11 | 4.80 (+36.1%) | 4.50 (+27.6%) | 4.42 (+25.5%) | 4.12 (+17.0%) | 2.45 |
| long | 2.96 | 3.87 ± 0.11 | 5.14 (+32.9%) | 4.84 (+25.1%) | 4.80 (+24.1%) | 4.50 (+16.3%) | 2.72 |
| long | 3.96 | 4.46 ± 0.11 | 5.23 (+17.3%) | 4.96 (+11.2%) | 4.92 (+10.5%) | 4.66 (+4.5%) | 2.97 |
| long | 4.63 | 4.62 ± 0.11 | 5.30 (+14.9%) | 5.06 (+9.7%) | 5.02 (+8.7%) | 4.78 (+3.5%) | 3.08 |

The rows are in
[`arcas-robin-crossflow.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-crossflow.json),
which `cargo xtask aero` writes and `aero_crossflow::tests::committed_fixture_is_current` keeps
current; `aero_crossflow::tests::the_guide_quotes_the_fixture` checks this table against it cell
by cell. What is left at Mach 1.5 to 2.96 can't be split between body lift and the slope at
$\alpha \to 0$ from these readings, as [M1.8e5](../decisions-and-roadmap.md#m1-8e5) found. On the short
model at Mach 1.5 and 1.8 the tunnel's points from −5° to +4° barely curve. The factors on body lift are 0.32 ± 0.24
and 0.07 ± 0.25, where HPR Sim uses about 0.9. HPR Sim's slope at $\alpha \to 0$ (1.93
and 2.17) lies within about one standard error of the tunnel's. The tunnel's values are 1.78 ± 0.32 and 2.52 ± 0.33, and HPR Sim's is 1.1 standard errors below the second. There most of the excess is body lift. At 6° it is about half of HPR Sim's normal force, and the points at 6° need a factor of 0.47 and 0.58 on it. From Mach 2.3 the points do curve. Their curvature gives factors of 0.66 to 1.05, each within about one standard error (±0.18 to ±0.23) of Jorgensen's, five of the eight below it. The fixture also holds each of the 62 points above +4° and
the boattail's share at $\alpha \to 0$ under each rule. One caution on the long model: its points from
−5° to +4° are [M1.8a](../decisions-and-roadmap.md#m1-8a)'s reading. That reading may carry a skew of the
page that puts its slope 3% to 5% high
([issue #97](https://github.com/nrdptel/fusionspace-eridanus/issues/97)). Its rows here depend on how that is
settled.

**Where the body's lift acts.** A body model can match the slope with its lift in the wrong place.
So the body's center of pressure is checked too. It comes from the tunnel's fins-off pitching moment (read into
[`arcas-robin-fins-off-moment.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-fins-off-moment.json),
±0.02 to ±0.025 in $C_m$). Both are taken the way the tunnel's are. They are straight lines through the
pitching moment and the normal force at the plotted angles up to ±4.5°, calibers from the nose
tip. The measured ones carry about ±0.5 calibers from the readings. The measured boattail share,
which takes lift off at the tail, moves HPR Sim's center of pressure forward, toward the tunnel's.
Before [M1.8e6](../decisions-and-roadmap.md#m1-8e6) HPR Sim put it 0.90 to 3.85 calibers aft of the tunnel's on the short model and 0.59 to
1.94 on the long. Now it is −0.19 to +1.59 and −0.88 to −0.18. Five rows still miss by more than the
readings' half a caliber. The largest are the short model at Mach 1.5 (+1.59), where the slope misses most too, and the long one at 3.96 (−0.88). The other three are the short model at Mach 1.8 and 2.96 and the long one at 2.96.

| model | Mach | measured, calibers from the tip | before, calibers | current, calibers |
|---|--:|--:|--:|--:|
| short | 1.5 | 1.00 | 4.85 (+3.85) | 2.59 (+1.59) |
| short | 1.8 | 2.36 | 4.98 (+2.62) | 3.03 (+0.68) |
| short | 2.3 | 3.56 | 5.27 (+1.71) | 3.67 (+0.10) |
| short | 2.96 | 3.21 | 5.20 (+1.99) | 3.77 (+0.56) |
| short | 3.96 | 4.88 | 5.79 (+0.91) | 4.69 (−0.19) |
| short | 4.63 | 5.05 | 5.94 (+0.90) | 4.95 (−0.09) |
| long | 1.8 | 4.61 | 6.55 (+1.94) | 4.27 (−0.33) |
| long | 2.3 | 5.04 | 6.79 (+1.74) | 4.86 (−0.18) |
| long | 2.96 | 5.33 | 6.43 (+1.11) | 4.65 (−0.68) |
| long | 3.96 | 6.19 | 6.78 (+0.59) | 5.31 (−0.88) |
| long | 4.63 | 6.40 | 7.35 (+0.96) | 6.12 (−0.28) |

#### Drag verification

- **RocketPy's drag curves at Mach 0.3** (`tests::rocketpy_drag_curves_at_mach_0_3`, fixture [`validation/fixtures/aero/rocketpy-drag-curves.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/rocketpy-drag-curves.json), written by `cargo xtask aero` from `refs/rocketpy`). Every RocketPy example whose curve is labeled RASAero, at sea level in the 1976 [standard atmosphere](../glossary.md#standard-atmosphere) (USSA76). RASAero II computes its exports' Reynolds numbers there. [Tolerance](../glossary.md#tolerance) 10%. The fixture holds only derived numbers: each curve's value at Mach 0.3, HPR Sim's $C_{D0}$ and the error. The table rounds the coefficients to three decimals; each error is worked from the unrounded one. The test recomputes HPR Sim's $C_{D0}$ and the errors from the committed designs, and `cargo test -p xtask` reruns the comparison when `refs/rocketpy` is present.

  | case | curve | HPR Sim drag coefficient $C_{D0}$ | error |
  |---|---|--:|--:|
  | Calisto, 2018 fins | RASAero II export, power-off | 0.397 | +4.1% |
  | Calisto, getting-started fins (variant) | the same | 0.353 | −7.6% |
  | Juno III | labeled RASAero II, 3-decimal table | 0.348 | −7.2% |
  | Cavour, power-off | labeled RASAero II, 3-decimal table | 0.523 | −4.7% |
  | Cavour, power-on | the same, power-on | 0.523 | −4.6% |
  | **Valetudo, power-off (outside 10%)** | labeled RASAero, 3-decimal table | 0.577 | **−45.1%** |
  | **Valetudo, power-on (outside 10%)** | the same, power-on | 0.577 | **−44.9%** |

  Calisto, the getting-started variant and Juno III are boattailed: since
  [ADR-362, the base held to the Hermes A-3A][adr-362], their base keeps $d_B/d_1$ of the
  flat-base value below Mach 0.8. That took the last two to outside 10%. The [flat base](#the-flat-base) of
  [ADR-491][adr-491], higher at this speed, took them back within it. One code against another sizes the
  difference; it doesn't say which code is right.

  - **Inputs ([ADR-009][adr-009], the drag decision).** The exports record none, so the designs follow one declared rule:
    - RASAero II's default smooth finish.
    - A NACA 00xx airfoil file in the example gives an airfoil section that thick at the mean aerodynamic chord (Calisto's getting-started fins).
    - A published section is used. Juno III's team placed second for a technical award, cited for "análise de aletas com perfil de aerofólio truncado" (an analysis of truncated-airfoil fins). It is taken as rounded at the placeholder thickness, since the citation gives no thickness.
    - Otherwise the placeholder, square 3 mm (0.12 in, Calisto's 2018 fins, Cavour, Valetudo).
    - Rail buttons are as RocketPy defines them.
  - **Sensitivity.** The fins' section (square, rounded or airfoil), their thickness and the finish move Calisto's rows within 10% by band as `tests::calistos_rows_by_fin_and_finish` pins ([below](#drag-against-rasaero-ii-through-mach-2)); the rail buttons move a case too, not re-measured since [ADR-362][adr-362]. The check places HPR Sim near RASAero's subsonic drag under a declared rule; without the inputs it can't show agreement to 10%.
  - **Power-on.** Separate power-on curves are compared (Cavour's and Valetudo's). HPR Sim gives a rocket the same drag with the motor burning or not ([The flat base](#the-flat-base)), and the tables nearly do. Cavour's power-on table is within its 0.001 rounding of power-off from Mach 0.16 up (0.0001 at 0.3). Below Mach 0.16 it is 0.001 to 0.013 lower. Valetudo's is 0.004 lower. So each rocket's two rows now miss by about the same amount. Until [ADR-491][adr-491] HPR Sim took the motor's area off the base, and Cavour's power-on row read −18.3%. Why RASAero II's two curves lie so close isn't known. Its runs may have had little or no nozzle exit diameter, or the tables may be sampled along a flight, which their uneven Mach spacing suggests (unconfirmed).
  - **Valetudo.** Its table (1.05) is 1.44 times the OpenRocket export for the same rocket (0.728). With that file's finish and lugs (60 µm, two 14 mm × 30 mm lugs; its fins are the design's 3 mm (0.12 in) square ones), HPR Sim gives 0.734. The file's rocket is also 0.273 m (10.7 in) longer, with a von Kármán nose where the design has a tangent ogive, and its fins' sweep is 39.3 mm (1.55 in) against the design's 40 mm (1.57 in); with that shape as well HPR Sim gives 0.775, 6.5% over the OpenRocket export and 26% under the table ([`drag_what_if.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-sim/examples/drag_what_if.rs) prints both). The file's 5 mm (0.20 in) fin fillets are left out: HPR Sim's drag doesn't model fillets. As designed for this comparison, its 0.577 is 20.8% under the export.
  - **Not compared.**
    - Calisto's power-on curve, which equals its power-off curve (no nozzle exit diameter in RASAero).
    - Juno III's power-on drag, which RocketPy takes from the same file.
    - The other examples, whose drag is a constant, CFD or of unknown origin.
- **[Loft lessons](../glossary.md#loft-lesson)**, each with what it concerns:
  - [L11](../decisions-and-roadmap.md#l11), drag that changed with the order of the fin sets:
    `drag::tests::drag_invariant_to_fin_set_order`
  - [L12](../decisions-and-roadmap.md#l12), uncited form-factor, friction and roughness constants:
    `drag::tests::form_factor_and_roughness_match_cited_values`
  - [L13](../decisions-and-roadmap.md#l13), which area the base keeps while a motor burns:
    `drag::tests::a_burning_motor_leaves_the_whole_base_its_drag`
  - [L14](../decisions-and-roadmap.md#l14), uncited launch-lug drag:
    `drag::tests::launch_lug_drag_matches_cited_hollow_tube_formula`
  - [L15](../decisions-and-roadmap.md#l15), shoulder drag that jumped as its length went to zero:
    `drag::tests::shoulder_drag_continuous_as_transition_length_tends_to_zero`
  - [L16](../decisions-and-roadmap.md#l16), a silent cap on the drag coefficient that hid bad geometry:
    `drag::tests::malformed_geometry_is_an_error_not_a_clamped_cd`
  - [L90](../decisions-and-roadmap.md#l90), drag invariants, a check kept from Loft's tests (skin friction's published jumps, split fin sets, base drag at Mach 1):
    `drag::tests::skin_friction_follows_eq_3_81_and_drag_invariants_hold`
- **Limits of every term** (`drag::tests`):
  - Friction below $10^4$, at $R_{\mathrm{crit}}$ and to Mach 5.
  - Stagnation pressure against the isentropic series and its limits either side of Mach 1.
  - Base drag at rest, at Mach 1 and far above.
  - The joint term from smooth to a step.
  - The boattail factor's three pieces and their joins.
  - Fin pressure drag by cross-section with the leading edge's joins at Mach 0.9 and 1 and the sweep.
  - The angle-of-attack factor's stated values and zero slopes, monotonicity and its sign-reversed mirror (and $C_A < 0$ at 135°).
  - Joint angles of cones and power-series, Haack and ogive noses.
  - Curved boattails ending in blunt tips.
  - A tail closing to a point.
  - Leading-edge sweeps of trapezoids, kinked outlines and ellipses (against a quadrature to 1e-8).
  - A whole rocket's buildup written out by hand to 1e-12, its component sum, and override tables (rescaled to another reference diameter).
- **Drag through Mach 1** (`nose_drag::tests`, `drag::tests`):
  - `drag::tests::leading_edge_and_cone_pressure_drag_have_supersonic_branches` covers [Loft lesson L17](../decisions-and-roadmap.md#l17): Loft's fin leading-edge drag frozen at its Mach 1 value and nose drag with no Mach term.
  - A 3:1 cone by hand from rest through Mach 1 to the exact cone, with its joins smooth to 1e-5.
  - The cone table worked out again from the solver, and a tangent ogive read off the DATCOM's chart.
  - The ogive factor at its ends and middle.
  - Eq. B.9 through both its anchors.
  - Eq. 3.87 meeting its lower bound and its fallback.
  - A step at the flat face's drag at every Mach number.
  - Short cones tending to the step and meeting the closed form at fineness 1 ([Loft lesson L15](../decisions-and-roadmap.md#l15)).
  - Stoney's curves reproduced at fineness 3, held past their ends and interpolated between shapes.
  - The guide's worked example.
  - The 3:1 cone against Stoney's measured one.
  - Refused shapes.
  - A property test: every shape at any fineness, joint angle and Mach number to 5 gives a finite, non-negative coefficient. The coefficient has no jump at $M_L$.
- **Boattails faster than sound** (`afterbody::tests`):
  - The Prandtl-Meyer function against NACA Report 1135's table and its limit of 130.45°, and its inverse.
  - An expansion's pressure by hand and at the vacuum limit.
  - The chart giving back its readings, falling with $x$ and the area ratio, and reaching 0 at $a = 1$.
  - Calisto's boattail by hand (the guide's worked example) with the joins at Mach 0.8, 1 and 1.2.
  - The drag past the chart continuous at its end and closing on the 2D limit.
  - Separation from 16° to 30°.
  - The base-pressure ratio on Fig. 5-141's line, and $d_B/d_1$ to Mach 0.8.
  - Every boattail from 1° to 89° finite and non-negative to Mach 5.
  - The comparison with measured boattails and Jack's theory is `tests::boattails_against_measurements`.
- **Boattails in parts, wakes and gaps** (`drag::tests`): a boattail split in two drags as one (`a_boattail_split_in_two_drags_as_one`). So does a straight cone of 0.5° to 7° in 2, 4 or 8 parts, where a part's share is below 0 too (`a_straight_cone_in_parts_is_one_cone`). An 8° cone behind a 14° part, merged only in part, drags as the one cone in long parts and less in short ones, and never more (`a_cone_behind_a_steeper_part_drags_less_in_short_parts`; its figures are under [Boattails faster than sound](#boattails-faster-than-sound)'s *What it leaves out*). A corner keeps two parts apart and the merge is continuous in the turn (`a_sharp_corner_keeps_its_boattails_apart`). A pair drags between its two limits (`soft_merges_stay_between_their_limits`). A partial merge shares the flow (`a_partial_merge_shares_the_flow`). A change of $\varepsilon$ in any radius or length behind 2° to 14° boattails moves the drag in proportion to $\varepsilon$ (`a_part_narrowing_by_nothing_is_a_tube_and_one_of_no_length_a_step`). A lip's wake is tested by its rise and its gaps (`a_lip_in_a_boattails_wake_fades_with_its_rise`, `a_lip_drawn_as_a_step_up_is_a_lip`, `a_hairline_step_before_a_lip_changes_nothing`). A retainer behind a step down is in its wake (`a_retainer_behind_a_step_down_is_in_its_wake`). A 40-part zigzag keeps its tails few (`a_zigzag_boattail_keeps_its_tails_few`).
- **Tables** (`table::tests`): the tests parse RocketPy's quirks (`\r\n`, `01.05`, a repeated row), a byte-order mark, quoted fields and trailing commas. They parse RASAero II's header with rows at 2° and 4° skipped. They report malformed text (a bad first row, repeated or unsorted Mach numbers, `nan`) by line.

#### A nose's drag against measured ones

**In short: from Mach 1.2 to 1.5 a sharp ogive's or cone's pressure drag now reads within 15% of every
measured nose, and within 5% of most. Below that it still reads high: 22% on a cone at Mach 1.1, and about twice
the measured drag near Mach 0.85 ([drag limits](#drag-limits)). Near Mach 2 to 3 it sits among NACA's measurements, which differ
by as much as 18%, and reads 10% to 26% under one other set.** Before [this increment](../decisions-and-roadmap.md#m1-14d) it read
as much as 28% high at Mach 1.44 and 37% high on a slender nose.

What is checked: the pressure drag on the base area, at no angle of attack, of noses alone or on a
cylinder. Each value is a surface-pressure integral, or a balance's drag with friction taken off
([the reference][measured-noses], with each one's page, spread and friction; the
[ogive note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/ogive-wave-drag.md)
and the [slender one](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/ogive-wave-drag-slender.md)
show how each was read). `cargo xtask aero` writes the comparison to [the drag report][drag-fixture], and
`hpr_aero::tests::noses_against_measurements` recomputes every row. The last column is the rule
replaced, eq. B.4, which has no value below Mach 1.3.

| nose | measured by | Mach | measured (coefficient; its spread) | HPR Sim (coefficient) | error against the measured | eq. B.4's error against the measured |
|---|---|--:|--:|--:|--:|--:|
| 2.93:1 tangent ogive | NACA Report 1386 | 1.24 | 0.103 (0.099 to 0.107) | 0.116 | +12.2% | n/a |
| 2.93:1 tangent ogive | NACA Report 1386 | 1.44 | 0.110 (0.106 to 0.114) | 0.114 | +3.7% | +27.8% |
| 2.93:1 tangent ogive | NACA Report 1386 | 1.99 | 0.103 (0.099 to 0.107) | 0.106 | +2.8% | +5.2% |
| 2.93:1 tangent ogive | NACA Report 1386 | 2.86 | at most 0.092 (0.090 to 0.094) | 0.097 | +5.4% | −1.3% |
| 2.93:1 tangent ogive | NACA Report 1386 | 3.06 | at most 0.090 (0.088 to 0.092) | 0.095 | +5.5% | −1.7% |
| 3:1 tangent ogive | NACA TN 3716 | 1.98 | 0.107 (0.102 to 0.113) | 0.102 | −5.3% | −2.5% |
| 2:1 tangent ogive | AFATL-TR-77-8 | 1.5 | 0.225 (0.214 to 0.233) | 0.215 | −4.1% | +3.3% |
| 2:1 tangent ogive | AFATL-TR-77-8 | 2.0 | 0.225 (0.223 to 0.227) | 0.201 | −10.9% | −14.0% |
| 2:1 tangent ogive | AFATL-TR-77-8 | 3.0 | 0.199 (0.195 to 0.208) | 0.179 | −10.2% | −16.5% |
| 3:1 tangent ogive | AFATL-TR-77-8 | 1.5 | 0.119 (0.103 to 0.136) | 0.108 | −8.9% | +9.8% |
| 3:1 tangent ogive | AFATL-TR-77-8 | 2.0 | 0.124 (0.119 to 0.133) | 0.102 | −18.3% | −16.1% |
| 3:1 tangent ogive | AFATL-TR-77-8 | 3.0 | 0.105 (0.101 to 0.113) | 0.092 | −12.4% | −18.3% |
| 4:1 tangent ogive | AFATL-TR-77-8 | 1.5 | 0.075 (0.069 to 0.085) | 0.064 | −14.9% | +16.6% |
| 4:1 tangent ogive | AFATL-TR-77-8 | 2.0 | 0.083 (0.081 to 0.084) | 0.061 | −26.3% | −17.4% |
| 4:1 tangent ogive | AFATL-TR-77-8 | 3.0 | 0.069 (0.065 to 0.075) | 0.056 | −19.2% | −21.7% |
| 5.75:1 tangent ogive | NACA RM A53E01 | 1.98 | 0.030 (0.026 to 0.034) | 0.031 | +4.0% | +37.0% |
| 3:1 tangent ogive | NACA RM A52E22 | 2.75 | 0.099 (0.099 to 0.104) | 0.094 | −5.1% | −10.3% |
| 5:1 tangent ogive | NACA RM A52E22 | 2.75 | 0.042 (0.042 to 0.045) | 0.038 | −8.8% | −4.3% |
| 7:1 tangent ogive | NACA RM A52E22 | 2.75 | 0.025 (0.025 to 0.034) | 0.021 | −17.6% | −1.7% |
| 3:1 tangent ogive | NACA Report 1306 | 2.73 | 0.1085 (0.1055 to 0.1115) | 0.094 | −13.2% | −17.9% |
| 3:1 cone | [S61] | 1.2 | 0.138 (0.136 to 0.139) | 0.139 | +0.7% | n/a |
| 3:1 cone | [S61] | 1.5 | 0.114 (0.112 to 0.115) | 0.113 | −0.4% | +14.7% |
| 3:1 cone | [S61] | 1.8 | 0.104 (0.103 to 0.106) | 0.101 | −3.1% | +7.0% |
| 3:1 cone | [S61] | 1.937 | 0.102 (0.101 to 0.104) | 0.097 | −4.9% | +4.0% |

- **From Mach 1.3 to 1.5 the miss halved.** On those five rows the root-mean-square error against
  the measured drag fell from 17% to 8%.
- **Past Mach 1.5 nearly all the gain is on one nose.** There the root-mean-square error against the
  measured drag fell from 15% to 12%, most of it on the 5.75:1 ogive, now 4.0% high where it was 37.0%. On the
  other 16 rows the error against the measured drag is 12% by either rule: eight read nearer than before and
  eight further off. The three largest losses against the measured drag are on slender ogives: the 7:1 at Mach
  2.75 reads 17.6% low, where it read 1.7% low; the 4:1 at Mach 2 reads 26.3% low, where it read 17.4% low; and
  the 5:1 at Mach 2.75 reads 8.8% low, where it read 4.3% low.
- **Most rows now read low.** Over the 22 rows both rules cover, the mean error is 7% low, where it was 1% low.
  Six of the 24 rows lie inside their measurement's own spread.
- **The references disagree with each other near Mach 2 and 3.** NACA's own two ogives near 3:1 and Mach 2.8
  differ by 18% in this table's pressure drag. Report 1386 finds about 10% between their whole foredrags (p. 13) and
  doesn't explain it. HPR Sim reads 5% over one
  and 13% under the other. At fineness 3, the one ratio they share, the AFATL set sits 0.013 to 0.021 above
  Report 1386 and TN 3716, and below Report 1306. A [comparison of the two](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/ogive-drag-reference-spread.md)
  finds the AFATL set biased high there, from an untraced cause.
- **Some spreads are narrower than the reports' stated accuracy.** The "at most" two and NACA RM A52E22's three
  leave out a stated ±0.004 in the drag coefficient. AFATL's are the scatter of four cylinder lengths, where the report states 0.010 to
  0.021 in the axial-force coefficient.
- **Fineness 4 is the weak spot.** Its only measurements are AFATL's, and HPR Sim reads 15% under them
  at Mach 1.5, about the size of their own scatter.
- **Which way it errs.** Where it reads low, the predicted apogee and drift are too large. That's the safe side for a
  waiver or a field's size, and the flattering one for reaching a target altitude or choosing a delay, which comes
  out too long. Where it reads high, the sides swap.
- **What it leaves out.** Blunted tips, which every real nose has a little of; angle of attack; and the
  range from Mach 0.8 to 1.2, where cones and ogives still read high
  ([Drag through Mach 1](#drag-through-mach-1)).

#### Base drag under power against the Hermes A-3A's flight

This checks HPR Sim's base drag below Mach 0.8, coasting and while a motor burns, against a
measured flight rather than another program: 0.022 to 0.028 high coasting, and 0.008 to 0.016 high
under power. NACA flew rocket-propelled models of the Hermes
A-3A with the motor burning and then coasting, and measured the pressure on the base
([Jackson 1955, NACA RM SL55F15](https://ntrs.nasa.gov/citations/20010057623), Fig. 20; an error
believed to be less than ±0.005, and ±0.001 more for reading the figure). The model narrows to
its 4.8 in base along a long 4.5° cone. Its motor, a nominal 5 in case, sits forward, and a
blast tube carries the jet to a 3.0 in nozzle exit at the base, past fixed vanes.

- **Under power, HPR Sim reads high by 0.008 to 0.016**, where the flight measured 0.0204 to 0.0270 on
  the model's largest cross-section. It keeps the whole base's coasting drag. Too much drag gives too
  low an apogee, the optimistic side for a waiver's ceiling
  ([which error flatters](../drag-through-mach-1.md#which-error-flatters)).
- **Before [ADR-491][adr-491] it read low by the whole of it.** It took the motor case's area off the
  base, down to zero, and this case is wider than the base. Taking only the nozzle's exit off would come within 0.006.
  OpenRocket 24.12's rule, the whole base with no relief behind a boattail, reads high by 0.036 to
  0.052 (the fixture's `flat_base_rule` column less the measured).
- **Coasting, HPR Sim reads high**: 2.7 to 4.3 times the measured base drag, high by 0.022 to
  0.028. Behind a boattail below Mach 0.8 HPR Sim keeps $d_B/d_1$ of the flat-base value, here
  0.6 ([S61] p. 11; since [ADR-362, the base held to this flight][adr-362]). With no relief it would
  read high by 0.045 to 0.052. Hoerner's rule, which also takes the
  forebody's friction into account, reads high by 0.012 to 0.016 ([H65] eq. 35).
- **The jet more than doubled the measured base drag**, where HPR Sim's rule keeps it. So the two
  come closer under power for the wrong reason: coasting reads high, and the jet's rise fills the gap.

The rows, a worked example and how far this carries to a hobby rocket are on the accuracy page
([the base under power, against a measured flight](../accuracy.md#the-base-under-power-against-a-measured-flight)).
The rows are written by `cargo xtask aero` to
[`validation/fixtures/aero/base-drag-under-power.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/base-drag-under-power.json),
also in the [fixture report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md),
and which way each rule errs is held by tests
([`xtask/src/aero_base_power/tests.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/aero_base_power/tests.rs)).
The comparison with OpenRocket that points at this term splits the drag below Mach 0.8 by term
([the slowest band, by term](../accuracy.md#the-slowest-band-by-term)).

#### Drag against the Arcas Robin wind tunnel

NASA measured the axial force on its half-scale Arcas Robin models, the same ones as the normal force above ([D4013], [D4014]). The runs covered Mach 0.6 to 4.63, with fins at 0° and fins off. The
models sat on a sting, so their base pressure isn't a free flight's. Both reports take the base apart. [D4013] plots the axial force "corrected for base axial force" ($C_{A,\mathrm{corr}}$, Figs. 11–12). [D4014] plots the axial force and, separately, the force on the balance chamber inside the base
($C_{A,c}$, Figs. 4–6). What compares is the forebody. HPR Sim's $C_{D0}$ less its base drag (friction, pressure and parasitic drag) against the measured axial force with the base at the free stream's pressure. For [D4014] that is $C_A - 1.383\,C_{A,c}$, which takes the chamber's pressure over
the whole base as [D4013]'s correction does. 1.383 is $(1.470/1.250)^2$: the base's diameter in inches
over the 1.250-inch cavity drawn in [D4014] Fig. 1(a), squared. The report states no chamber area. Taking the pressure over the chamber alone moves the measured values by 0.002 to 0.015, which
brings one more row within 10%, the short model's at Mach 1.8 with its fins on. The readings are in
[`arcas-robin-wind-tunnel.json`][wind-tunnel], read off the reports' plots. Each has its figure, page and reading uncertainty (±0.002 in $C_A$ for most, against the reports' own ±0.004).

HPR Sim flies the committed designs ([Normal force through Mach 1](#normal-force-through-mach-1)) at
both tunnels' Reynolds number, 3.0 million per foot. Two inputs are set for drag before measuring: the double-wedge fins take HPR Sim's airfoil section, as Niskanen modeled them ([N09] p. 90). HPR Sim gives the machined steel models a polished finish, 0.5 µm, since the reports state none. The target, set
before measuring, was [M1.8](../decisions-and-roadmap.md#m1-8)'s 10% for drag. `cargo xtask aero` writes
[`drag-vs-mach.json`][drag-fixture], each row with HPR Sim's drag by part. `tests::drag_against_mach` recomputes it from the designs and pins the 3 rows of 44 within target.
The two input choices matter, and moved HPR Sim toward the tunnel. With square edges and the default
20 µm finish no row is within target. With the airfoil section alone none is either, with the polished finish alone one is, and with both 3 are (`tests::drag_against_mach_depends_on_the_fins_and_finish`).
The airfoil section follows the drawings and Niskanen; the finish is a guess. Allowing each
reading its uncertainty and the reports' ±0.004, none of the 3 could fall the other side of
10%. Before
[M1.8b3](../decisions-and-roadmap.md#m1-8b3) modeled the boattail faster than sound and the lip
in its wake, 8 rows were within target. Six were within target because the lip's 0.085 made up for the missing
wave drag. Forebody drag on the reference area, measured and HPR Sim's, and HPR Sim's error, worked from its unrounded coefficient. HPR Sim's are rounded to its 16% uncertainty, so values from about 0.6 up get two decimals and the rest three; the measured readings keep the fixture's digits:

| Mach | fins | short: measured drag coefficient | HPR Sim drag coefficient | error | long: measured drag coefficient | HPR Sim drag coefficient | error |
|--:|---|--:|--:|--:|--:|--:|--:|
| 0.6 | on | 0.2987 | 0.334 | +11.8% | 0.3455 | 0.384 | +11.2% |
| 0.6 | off | 0.2217 | 0.249 | +12.4% | 0.2477 | 0.301 | +21.5% |
| 0.8 | on | 0.3299 | 0.408 | +23.6% | 0.3706 | 0.456 | +23.2% |
| 0.8 | off | 0.2308 | 0.246 | +6.7% | 0.2517 | 0.296 | +17.8% |
| 0.9 | on | 0.4202 | 0.63 | +49.6% | 0.4510 | 0.68 | +50.0% |
| 0.9 | off | 0.2610 | 0.356 | +36.4% | 0.2671 | 0.405 | +51.8% |
| 0.95 | on | 0.5680 | 0.67 | +17.8% | n/a | n/a | n/a |
| 0.95 | off | 0.2916 | 0.418 | +43.5% | n/a | n/a | n/a |
| 1.0 | on | 0.6858 | 0.73 | +7.1% | 0.7247 | 0.78 | +8.0% |
| 1.0 | off | 0.4194 | 0.504 | +20.3% | 0.3674 | 0.554 | +50.8% |
| 1.2 | on | 0.5935 | 0.72 | +21.1% | 0.6245 | 0.77 | +22.6% |
| 1.2 | off | 0.4311 | 0.519 | +20.3% | 0.4220 | 0.567 | +34.3% |
| 1.5 | on | 0.4932 | 0.559 | +13.3% | n/a | n/a | n/a |
| 1.5 | off | 0.3401 | 0.415 | +22.0% | n/a | n/a | n/a |
| 1.8 | on | 0.4260 | 0.480 | +12.6% | 0.4543 | 0.521 | +14.7% |
| 1.8 | off | 0.3142 | 0.357 | +13.6% | 0.3267 | 0.400 | +22.3% |
| 2.3 | on | 0.3328 | 0.398 | +19.6% | 0.3730 | 0.435 | +16.7% |
| 2.3 | off | 0.2474 | 0.294 | +18.8% | 0.2927 | 0.332 | +13.5% |
| 2.96 | on | 0.2639 | 0.332 | +25.8% | 0.3010 | 0.364 | +21.0% |
| 2.96 | off | 0.2030 | 0.242 | +19.4% | 0.2362 | 0.275 | +16.6% |
| 3.96 | on | 0.2056 | 0.270 | +31.2% | 0.2342 | 0.296 | +26.3% |
| 3.96 | off | 0.1554 | 0.193 | +24.1% | 0.1894 | 0.219 | +15.9% |
| 4.63 | on | 0.1850 | 0.242 | +30.6% | 0.2113 | 0.264 | +25.0% |
| 4.63 | off | 0.1390 | 0.170 | +22.6% | 0.1648 | 0.194 | +17.5% |

Why it misses, from the drag by part in the fixture:

- **The fins past Mach 1.2.** HPR Sim's fins add 0.144 at Mach 1.5, falling to 0.071 at 4.63. The measured fins-on less fins-off falls from 0.153 to 0.046. On the short model HPR Sim's increment is 6% under the measured one at Mach 1.5, 10% over at 1.8, 22% over at 2.3 and 48% to 55% over from 2.96. HPR Sim flies these double wedges as an airfoil: a round edge a tenth as thick as the fin, and a thin section behind it ([Airfoil fins faster than sound](#airfoil-fins-faster-than-sound)). Until [this rule](../decisions-and-roadmap.md#m1-14d) the whole thickness took [N09]'s rounded-edge formula, the fins added about 0.30 at every speed from Mach 1.5, and the fins-on errors ran from +39.4% to +154.0%. Niskanen's own comparison with this wind tunnel shows the same, his simulation about 80% high by Mach 3.96 ([N09] Fig. 6.6, p. 90). At Mach 0.6 HPR Sim's fins are +10% and −15% of the measured increment. From 0.8 to 0.9 they rise sooner than the measured fins do.
- **The boattail faster than sound.** HPR Sim's 15° boattail drags 0.285 from Mach 1.0 to 1.2, 0.196 at 1.5 and 0.037 at 4.63 ([Boattails faster than sound](#boattails-faster-than-sound)). If the rest of HPR Sim's forebody were right, the tunnel's boattail would drag about 0.12 at Mach 1.5 and
  0.08 to 0.11 at 1.8. That is 40% to 94% under HPR Sim. From Mach 3.96 it would drag next to nothing. Cubbage's 16° boattails, in a boundary layer a fifth of the diameter thick, read high the same way, 26% to 54%. NASA reports the flow separating over this boattail at the higher Mach numbers ([D4014] p. 6). With the fins off HPR Sim reads +13.5% to +24.1% from Mach 1.5 (issue [#72](https://github.com/nrdptel/fusionspace-eridanus/issues/72)).
- **The lip.** The models end in a lip 1.3 mm (0.051 in) long. It flares from the boattail's 33.2 mm (1.3 in) to the base's 37.3 mm (1.5 in). It sits in the boattail's wake, and HPR Sim gives it no pressure drag. Before [M1.8b3](../decisions-and-roadmap.md#m1-8b3) HPR Sim took it as a shoulder in the free stream, a stubby cone. It was worth 0.065 at Mach 0.6 and 0.084 to 0.086 from Mach 1.2.  The short model keeps the fins' raised root fairings with its fins off. HPR Sim leaves them out, and TN D-4013 blames them for its higher drag from Mach 0.975 to 1.2 (pp. 4–5).
- **The boattail below Mach 1.** [N09]'s boattail rule (eq. 3.88) gives the 15° boattail a pressure drag of 0.060 at Mach 0.6 (its 0.067 less its friction). The tunnel's forebody holds that same pressure on the boattail's surface. On the short model the whole forebody with its fins off measures 0.22 at Mach 0.6, against HPR Sim's friction alone of 0.19. Little is left for the boattail's pressure. The rule over-predicts this boattail, as Niskanen found against the same tunnel ([N09] p. 90). At Mach 0.6 and 0.8 HPR Sim's forebody with its fins off is +6.7% to +21.5% high, most of it the boattail rule.
- **Through Mach 1**, where drag rises steeply, the short model's measured forebody with fins off jumps from 0.29 to 0.42 between Mach 0.95 and 1.0. HPR Sim's boattail rises from 0.064 at Mach 0.8 to 0.285 at 1.0, sooner than the tunnel's. HPR Sim's forebody with its fins off reads +36.4% to +51.8% from Mach 0.9 to 0.95 and +20.3% to +50.8% from Mach 1.0 to 1.2.

HPR Sim's drag reads high for this rocket at every Mach number. The steep boattail is most of it at most speeds. The fins are half or more of it on the short model at Mach 0.8 and 0.9, and up to half from Mach 2.3, where HPR Sim's fall more slowly than the tunnel's. The body alone reads +6.7% to +51.8%. Before HPR Sim modeled the boattail faster than
sound, with the lip in it and no wave drag, it read −9.2% to +71.1%. The tunnel can't measure HPR Sim's base drag. It is compared with a calculation
([Drag against MIL-HDBK-762's sample calculation](#drag-against-mil-hdbk-762s-sample-calculation))
and, behind boattails, with measured bases
([Boattails faster than sound](#boattails-faster-than-sound)).

[Drag through the speed of sound](../drag-through-mach-1.md) draws this comparison for a flier and marks the side that flatters. A drag that reads high reads the apogee low, as the test
`a_higher_drag_reads_a_lower_apogee` pins.

#### Drag against RASAero II through Mach 2

[M1.8](../decisions-and-roadmap.md#m1-8) asks for drag within 10% of the curves labeled
[RASAero](../glossary.md#rasaero-ii) in [RocketPy](../glossary.md#rocketpy)'s example rockets
from Mach 0.1 to 2.0, with the errors by band. HPR Sim doesn't meet that. See [ADR-029][adr-029], the decision on this comparison, and [ADR-030][adr-030].

**How it is compared.** `cargo xtask aero` compares HPR Sim's zero-lift
[drag coefficient](../glossary.md#drag-coefficient), $C_{D0}$, with each curve every 0.05 from
Mach 0.1 to 2.0, wherever the curve reaches. Each point is at sea level in the 1976 standard
atmosphere, at the [Reynolds number](../glossary.md#reynolds-number) for its Mach number, as
RASAero II computes its exports. The designs and their inputs are those of the Mach 0.3 check
above. Bands are Niskanen's (Table 3.1): subsonic to Mach 0.8, transonic below 1.2, supersonic from
1.2. The fixture, [`rocketpy-drag-curves.json`][curves-fixture], holds HPR Sim's value and the error
at every Mach number and each band's summary. It doesn't hold the curves, but the two numbers
give a curve's value back at each Mach number.
`drag::tests::supersonic_cd_against_rasaero_tables` recomputes every row and pins the counts
([Loft lesson L18](../decisions-and-roadmap.md#l18): Loft, the earlier simulator this project
learns from, used an invented transonic drag curve).

The curves don't all reach Mach 2. Calisto's, the one real RASAero II export, does
([evidence row G26](../evidence.md#g26)). Juno III's is
hand-edited past Mach 0.92. It climbs a constant step per row to Mach 1.0 and then drops to 0.001,
so the comparison stops at 0.92. Cavour's stop below Mach 0.93, and Valetudo's at 1.53.

Rows within 10%, and the range of the errors, by band:

| case | to Mach | subsonic, to 0.8: rows, and the errors against RASAero | transonic: rows, and the errors against RASAero | supersonic, from 1.2: rows, and the errors against RASAero |
|---|--:|---|---|---|
| Calisto, 2018 fins | 2 | 15 of 15: −5.4% to +8.7% | 6 of 7: −10.1% to +7.4% | 8 of 17: −14.9% to −5.1% |
| Calisto, getting-started fins (variant) | 2 | 14 of 15: −7.6% to +18.4% | 0 of 7: +13.4% to +56.3% | 0 of 17: +15.8% to +24.1% |
| Juno III | 0.9 | 15 of 15: −8.8% to +1.3% | 1 of 2: +7.8% to +20.6% | n/a |
| Cavour, power-off | 0.85 | 8 of 15: −17.8% to +2.9% | 0 of 1: −19.2% | n/a |
| Cavour, power-on | 0.9 | 8 of 15: −17.9% to +5.2% | 0 of 2: −20.6% to −19.2% | n/a |
| Valetudo, power-off | 1.5 | 0 of 15: −53.1% to −40.8% | 0 of 7: −57.4% to −52.2% | 0 of 7: −58.2% to −56.1% |
| Valetudo, power-on | 1.5 | 0 of 15: −52.9% to −40.7% | 0 of 7: −57.2% to −52.0% | 0 of 7: −58.0% to −55.9% |

The getting-started fins are a variant. RocketPy's getting-started example gives Calisto larger
fins with a thick NACA 0012 airfoil. But the export was made for the 2018 fins, whose normal
force it matches. So the variant's rows show how much the fins move drag, not a second agreement. Its thick fins now read 16% to 24% high faster than sound. Calisto on its 2018 fins is
within 10% up to Mach 1.0 and from 1.1 to 1.55. It reads −10.1% at Mach 1.05. It stays below the curve from there, by more than 10% from Mach 1.6, to −14.9% at 2.0. Valetudo's rows past Mach 1 moved 1 to 5
points further under its curve with [M1.14d](../decisions-and-roadmap.md#m1-14d)'s drag, the most at Mach 1.15 and 1.2. That curve is
1.44 times its own OpenRocket export, as the Mach 0.3 check found. Two misses are unexplained. Cavour's
curves rise faster than HPR Sim's through subsonic flow, from −5% at Mach 0.3 to −19.2% at 0.85, more than the −12.6%
there before [ADR-491][adr-491] lowered the base's drag from Mach 0.53 up. The measured bases support the lower value; no
measurement checks RASAero II's. Juno III's curve stays flat up to Mach 0.91. There HPR Sim's has begun its rise, its nose's and its boattail's, +7.8% at Mach
0.85 and +20.6% at 0.9.

**What the boattail's wave drag changed.** Calisto ends in a short, steep conical
[boattail](../glossary.md#boattail): 0.47 calibers long, narrowing to 69% of the diameter, a
slope of 18.4°. Until [M1.8b3](../decisions-and-roadmap.md#m1-8b3) HPR Sim gave it only a share of
the base drag, 0.083 at Mach 1.2 and 0.050 at 2.0. HPR Sim read −29.8% to −24.4% from Mach 1.2. The boattail's supersonic wave drag ([Boattails faster than sound](#boattails-faster-than-sound)) is 0.283 at
Mach 1.2, 0.190 at 1.5 and 0.120 at 2.0. Calisto's base drag falls by a third. Together they close
the gap from 0.204 to 0.035 at Mach 1.2 and from 0.128 to 0.077 at 2.0. RASAero II lists such drag as its own
term, "other body wave" drag. Calisto's 18.4° boattail is steeper than any attached boattail
measured here. 16° boattails read 26% to 54% high. So this agreement is not support for the
model at that angle. What is left grows with Mach number. Part of it is HPR Sim's body,
which reads 5% to 10% low from Mach 1.2 against a worked example with every input known
([below](#drag-against-mil-hdbk-762s-sample-calculation)).

**The unrecorded inputs now span most of the rest.** Calisto's fins could be square, rounded or an
airfoil, 2 to 6.35 mm (0.079 to 0.25 in) thick, smooth or painted (`tests::calistos_rows_by_fin_and_finish`). The committed inputs are square, 3 mm (0.12 in) and smooth by the rule of the Mach 0.3 check. They have 15, 6 and 8 rows within 10% by band. Rounded fins 4.76 mm (0.19 in) thick, smooth, have 10, 6 and 14, and
6.35 mm (0.25 in) thick, painted, 14, 3 and 17. Airfoil fins 6.35 mm (0.25 in) thick, painted, have 15, 4 and 13. No combination has every row within 10%. Before the
wave drag no combination had rows within 10% both below Mach 0.8 and from Mach 1.2.  HPR Sim keeps the stated rule rather than
picking the inputs that fit.

#### Drag against MIL-HDBK-762's sample calculation

RASAero II's curves can't show which way HPR Sim leans, because their inputs are guessed. A
reference with every input known can. MIL-HDBK-762 is the U.S. Army's handbook for designing unguided rockets. It works one rocket's drag through by its own methods, term by term, from Mach 0.5 to
3.2 ([762] Table 5-4, pp. 5-58 to 5-66). The rocket is 3.84 m (12.6 ft) long and 0.16 m (0.52 ft) across. It has a
3-caliber [tangent ogive](../glossary.md#tangent-ogive) nose and a plain cylinder with no boattail. Its four fins are 0.32 m (1.0 ft) long, 51 mm (2.0 in) tall and 6.4 mm (0.25 in) thick. They are flush with the base (Fig. 5-155).

This is a calculation, not a measurement: it checks HPR Sim's methods against another set of
methods, whose base drag comes from measured bases. The table is transcribed with its pages in
[`mil-hdbk-762-sample-drag.json`][handbook-fixture], and every row sums to its printed total.
The rocket is `validation/designs/mil-hdbk-762-sample-rocket.json`, with a smooth finish, as the
handbook's friction is. HPR Sim flies it at the table's Reynolds numbers.
`tests::drag_against_mil_hdbk_762_sample` recomputes the comparison in
[`drag-vs-mach.json`][drag-fixture] and pins the rows within 10%. The 10% target comes from
[M1.8](../decisions-and-roadmap.md#m1-8). HPR Sim's numbers for this rocket were seen before it was
chosen as a reference, so this is not a blind test.

**The fins are left out.** The handbook draws each fin as a single wedge, sharp at the leading
edge and blunt at the trailing edge. It gives the fins a thin wedge's wave drag and the base drag
of their trailing edges. HPR Sim has no such section. The design gives them square edges. HPR Sim charges their leading edges the pressure of air brought to a stop against them. The charge is 0.100 at Mach 2, against the handbook's 0.016 for the whole fin. So each side's fin pressure drag is shown but
left out of the totals compared; the fins' friction stays in.

Each term, the handbook's first and then HPR Sim's, on the reference area (the error is worked
from the unrounded totals):

| Mach | handbook drag coefficient | HPR Sim drag coefficient | error | nose drag coefficient (handbook, HPR Sim) | base drag coefficient | friction drag coefficient | fins drag coefficient, left out (handbook, HPR Sim) |
|--:|--:|--:|--:|--:|--:|--:|--:|
| 0.5 | 0.423 | 0.382 | −9.6% | 0.000, 0.000 | 0.170, 0.155 | 0.253, 0.227 | 0.023, 0.069 |
| 0.7 | 0.405 | 0.380 | −6.2% | 0.000, 0.006 | 0.163, 0.163 | 0.242, 0.211 | 0.023, 0.075 |
| 0.9 | 0.393 | 0.431 | +9.7% | 0.007, 0.062 | 0.156, 0.172 | 0.230, 0.197 | 0.023, 0.082 |
| 0.95 | 0.404 | 0.490 | +21.3% | 0.011, 0.102 | 0.163, 0.194 | 0.230, 0.194 | 0.026, 0.085 |
| 1.0 | 0.465 | 0.575 | +23.8% | 0.052, 0.164 | 0.183, 0.216 | 0.230, 0.195 | 0.043, 0.087 |
| 1.1 | 0.542 | 0.591 | +9.1% | 0.109, 0.174 | 0.215, 0.227 | 0.218, 0.189 | 0.043, 0.089 |
| 1.2 | 0.528 | 0.502 | −4.8% | 0.117, 0.110 | 0.194, 0.208 | 0.217, 0.184 | 0.036, 0.091 |
| 1.6 | 0.472 | 0.428 | −9.4% | 0.109, 0.107 | 0.168, 0.156 | 0.195, 0.165 | 0.022, 0.097 |
| 2.0 | 0.415 | 0.374 | −9.9% | 0.095, 0.102 | 0.147, 0.125 | 0.173, 0.147 | 0.016, 0.100 |
| 2.4 | 0.363 | 0.334 | −8.1% | 0.089, 0.097 | 0.124, 0.104 | 0.150, 0.132 | 0.013, 0.102 |
| 2.8 | 0.328 | 0.302 | −8.0% | 0.085, 0.094 | 0.106, 0.089 | 0.137, 0.119 | 0.011, 0.103 |
| 3.2 | 0.298 | 0.276 | −7.5% | 0.083, 0.090 | 0.089, 0.078 | 0.126, 0.107 | 0.009, 0.103 |

Ten of twelve rows are within 10%. HPR Sim reads +21.3% and +23.8% above the handbook at Mach 0.95 and 1.0,
+9.1% to +9.7% at 0.9 and 1.1, and −4.8% to −9.9% below it from Mach 1.2. Six were, and the errors from Mach 0.9 to 1.2 were
+12.3% to +31.9%, until the nose took [measured noses' drag](#drag-through-mach-1) and the base
[measured bases'](#the-flat-base):

- **The nose through Mach 1.** Niskanen's ogive gives three times the handbook's at Mach 1.0, 0.164 against 0.052. The cubic from there reads 0.174 against 0.109 at Mach 1.1. Stoney's measured 3:1 cone also sits under Niskanen's closed form through the rise ([Drag through Mach 1](#drag-through-mach-1)). From Mach 1.2 the two agree to about 10%, the DATCOM's chart the lower to Mach 1.6 and the higher from 2.
- **The base.** HPR Sim's [flat base](#the-flat-base) gives 0.216 at Mach 1.0 where the handbook reads 0.183 from measured bases. Faster than sound HPR Sim's is the lower: 0.125 against 0.147 at Mach 2.
- **Friction** reads 10.4% to 15.9% lower in HPR Sim. The handbook takes a smooth flat plate's friction and adds 15% on the body. HPR Sim's body factor ([N09] eq. 3.85) adds 2% for this slender body, which accounts for about 11 points. The rest is unexplained; the two methods correct friction for Mach number differently.

So HPR Sim's body reads high through Mach 1, from the nose and the base. It reads 5% to 10% low from Mach 1.2, from friction, and from Mach 1.6 the base. That is the same sign as Calisto's gap to RASAero II, which is −14.9% to −5.1%
from Mach 1.2 to 2. This rocket has no boattail, so it says nothing about a boattail's own drag.

#### A tangent ogive past Mach 1, beside OpenRocket 24.12

What is checked: the pressure drag HPR Sim gives a [tangent ogive](../glossary.md#tangent-ogive) nose of
[fineness ratio](../glossary.md#fineness-ratio) 3 at Mach 1.3, 1.5 and 2, beside
[OpenRocket](../glossary.md#openrocket) 24.12's and the method OpenRocket documents; and from Mach 1 to
1.3, every 0.01. Pressure drag is the drag from the air's
pressure on the nose, mostly [wave drag](../glossary.md#wave-drag) past Mach 1. The result: OpenRocket
24.12 gives under 1% of its own method at Mach 1.3, 1.5 and 2. HPR Sim gives 28%, 17% and 3% less than
that method there, since it now takes a chart held to measured ogives. This section is one code against
another, not a measurement; [the measured noses](#a-noses-drag-against-measured-ones) are above.

The probe is an invented rocket: a nose 150 mm (5.9 in) long on a tube 50 mm (2.0 in) across, with a
500 mm (19.7 in) tube and three fins behind it.

The method is the one in Niskanen's thesis ([N09], appendix B). It gives an ogive the drag of the cone with
its length and base diameter, times $0.72\,(\kappa - \tfrac12)^2 + 0.82$ (eq. B.8). Here $\kappa$ is the
tangent ogive's arc radius over the nose's own arc radius: 1 for a tangent ogive. The factor is then exactly
1, so the nose drags as that cone, its equivalent cone. The cone's half-angle $\varepsilon$ has
$\sin\varepsilon = 1/\sqrt{1 + 4f^2}$ for fineness ratio $f$. From Mach 1.3 up, at Mach number $M$, eq. B.4
gives it, on its base area,

$$
C_{D,p} = 2.1\sin^2\varepsilon + \frac{0.5\sin\varepsilon}{\sqrt{M^2 - 1}}
$$

At $f = 3$ and $M = 1.5$, where $\sin^2\varepsilon = 1/37$ and $M^2 - 1 = 1.25$:

$$
\begin{aligned}
C_{D,p} &= \frac{2.1}{37} + \frac{0.5}{\sqrt{37}\,\sqrt{1.25}} \\
&= 0.0568 + 0.0735 \\
&= 0.1303
\end{aligned}
$$

HPR Sim followed the same method until its [supersonic drag increment](../decisions-and-roadmap.md#m1-14d).
It now takes [the exact cone and the DATCOM's ogive chart](#drag-through-mach-1). The nose's pressure
drag coefficient on its base area, at zero angle of attack:

| Mach | the method (coefficient) | HPR Sim, tangent ogive (coefficient) | HPR Sim, cone (coefficient) | OpenRocket 24.12, tangent ogive (coefficient) | OpenRocket 24.12, cone (coefficient) |
|--:|--:|--:|--:|--:|--:|
| 1.3 | 0.156 | 0.112 | 0.127 | 0.00098 | 0.156 |
| 1.5 | 0.130 | 0.108 | 0.113 | 0.00073 | 0.130 |
| 2 | 0.104 | 0.102 | 0.096 | 0.00047 | 0.104 |

- **OpenRocket's numbers** are what OpenRocket's own drag calculation reports for the nose, read from
  OpenRocket itself by a script.
- **The control** is the number headed "OpenRocket 24.12, cone": the same rocket with a conical nose of the
  same length and base. OpenRocket 24.12 returns the closed form for it, within $10^{-12}$ at Mach 1.5 and
  2 and $4.8 \times 10^{-6}$ low at Mach 1.3. The cause of that small miss wasn't examined. So the number
  read for a nose is the nose's own pressure drag.
- **The area.** On this probe the tube is as wide as the nose's base, so the rocket's
  [reference area](../glossary.md#reference-area) is the nose's base area and nothing is rescaled. A second
  control shows that OpenRocket's number is on the reference area. With the body widened behind the nose to
  80 mm (3.1 in), the reference area is 2.56 times the nose's base, and OpenRocket's number for the nose
  falls to 1/2.56 of the first control's.
- **OpenRocket 24.12's tangent ogive** is under 1% of the equivalent cone's at each Mach number in this table. That is
  the defect [OpenRocket's issue #3391](https://github.com/openrocket/openrocket/issues/3391) reported
  on this shape. A maintainer confirmed it on November 2, 2026, and a fix was merged to OpenRocket's
  development branch that day ([pull request #3431](https://github.com/openrocket/openrocket/pull/3431)).
  Above Mach 1, OpenRocket 24.12 fed the cone formula the angle at which the nose meets the body tube,
  where the method takes the equivalent cone's half-angle. For a tangent ogive that angle is almost zero,
  and so is the drag. By November 14, 2026 no release carried the fix.

What follows: at Mach 1.3, 1.5 and 2, OpenRocket 24.12 gives this nose almost none of the pressure drag
its own documented method gives. With the fix it gives the method's, which is above HPR Sim's by 39% at
Mach 1.3, 20% at Mach 1.5 and 3% at Mach 2.

**From Mach 1 to 1.3.** A second set of runs asks OpenRocket 24.12 the same two noses, the tangent
ogive and its cone, at each of the 31 Mach numbers from 1 to 1.3, in steps of 0.01
([its record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/openrocket-nose-pressure-drag-transonic.json)). Below Mach 1.3 eq. B.4 doesn't apply. The method gives a
cone $\sin\varepsilon$ at Mach 1, here $1/\sqrt{37} = 0.16440$, and joins it to eq. B.4's value at
Mach 1.3 by the cubic that meets both ends' values and slopes ([N09] eq. B.3 to B.6). HPR Sim keeps the
value and slope at Mach 1 and runs its cubic to Mach 1.2. Its tangent ogive rises from 0.164 at Mach 1 to
0.199 at Mach 1.05, the highest of the 31 rows, and falls to 0.110 at Mach 1.2. At seven of the 31 rows
(the differences and shares below are worked from the unrounded coefficients):

| Mach | HPR Sim, tangent ogive (coefficient) | HPR Sim, cone (coefficient) | OpenRocket 24.12, tangent ogive (coefficient) | OpenRocket 24.12, cone (coefficient) |
|--:|--:|--:|--:|--:|
| 1 | 0.164 | 0.164 | 0.00162 | 0.164 |
| 1.05 | 0.199 | 0.205 | 0.0586 | 0.217 |
| 1.1 | 0.174 | 0.193 | 0.076 | 0.234 |
| 1.15 | 0.132 | 0.161 | 0.064 | 0.224 |
| 1.2 | 0.110 | 0.139 | 0.0382 | 0.200 |
| 1.25 | 0.112 | 0.132 | 0.0129 | 0.174 |
| 1.3 | 0.112 | 0.127 | 0.00098 | 0.156 |

- **Which way they differ.** OpenRocket 24.12's tangent ogive is below HPR Sim's at every row, by
  0.064 to 0.163 in the coefficient. It is 1.0% of HPR Sim's value at Mach 1, rises to 48.4% at
  Mach 1.14 and falls to 0.9% at Mach 1.3. It peaks at 0.076 near Mach 1.1.
  [OpenRocket's issue #3391](https://github.com/openrocket/openrocket/issues/3391) reports that
  peak as a false hump.
- **The control.** OpenRocket 24.12's cone matches the method, worked in the test, within
  $5 \times 10^{-6}$ at every even hundredth (Mach 1.00, 1.02 and so on). So the number read is again
  the nose's own pressure drag. At each odd hundredth, OpenRocket's number for either nose is the mean of the two
  beside it, as if it read its curve every 0.02 and drew straight lines between. That leaves its
  cone within 0.53% of the method, the most at Mach 1.01.
- **The cones differ too.** OpenRocket's stands as much as 46% above HPR Sim's, at Mach 1.18. Stoney's
  measured 3:1 cone sides with HPR Sim's at Mach 1.2, 0.138 against 0.139
  ([above](#a-noses-drag-against-measured-ones)).

What the two codes' noses do to an apogee is sized, code against code, on the designs of 5 logged
flights that pass Mach 1 with a tangent-ogive nose. They reach Mach 1.06 on average and none passes
Mach 1.3, so they sit in the band of the runs from Mach 1 to 1.3. Flown with
OpenRocket's number for the nose above Mach 1 in place of its own, HPR Sim climbs higher by 1.28% of
OpenRocket's apogee on average, on the nose drag it had before
[M1.14d](../decisions-and-roadmap.md#m1-14d)
([the tangent-ogive nose's line](../accuracy.md#the-tangent-ogive-noses-line),
[M2.3c13, which sized it](../decisions-and-roadmap.md#m2-3c13)). The design library's report sizes
a faster flight, on HPR Sim's own thrust and mass rather than OpenRocket's. On its one supersonic
flight, flown on the drag as it is now, the swap moves the apogee from −0.53% to +9.45% of OpenRocket's
([a supersonic flight](../format/ork.md#a-supersonic-flight-and-a-cause-in-the-drag),
[the library's report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-library-flights.md)).

What stays open: a measured tangent ogive between Mach 1 and 1.24, where none has been found
([evidence row G40, the nose's pressure drag past Mach 1](../evidence.md#g40),
[#67, the closed form near Mach 1](https://github.com/nrdptel/fusionspace-eridanus/issues/67)). From Mach
1.24 to 3.06 HPR Sim's nose is [scored against measured ones](#a-noses-drag-against-measured-ones).

The records are
[`openrocket-nose-pressure-drag.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/openrocket-nose-pressure-drag.json),
written by `validation/oracles/openrocket/nose_pressure_drag.py`, and
[`openrocket-nose-pressure-drag-transonic.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/openrocket-nose-pressure-drag-transonic.json),
written by `nose_pressure_drag_transonic.py` beside it; both need the OpenRocket 24.12 jar to run
again. The tests
`openrocket::tests::a_tangent_ogive_s_pressure_drag_past_mach_1_beside_openrocket_24_12_s` and
`a_tangent_ogive_s_pressure_drag_from_mach_1_to_1_3_beside_openrocket_24_12_s` in
`hpr-validate` pin every number in the two tables
([ADR-349, the decision that set this probe up][adr-349]).

#### The Basic Finner's normal force against DREV's range

**In short: on the Basic Finner, HPR Sim's normal-force slope reads 9.3% to 24.9% below the
measured one from Mach 1.08 to 3.15, and its center of pressure lies 0.03 to 0.34 calibers forward
of the measured one.** Forward is the side that understates stability. Most of the miss from Mach
1.83 up is two parts of the fins' lift that HPR Sim leaves out:
[where the miss comes from](#where-the-miss-comes-from).

What is checked: HPR Sim's slope $C_{N\alpha}$ and center of pressure at a small angle of attack,
against fits of free flights in the aeroballistic range of Canada's DREV ([DREV] Table IX, PDF
pp. 48–49). The model is the Basic Finner, a standard test body: a cone of 10° half-angle on a
cylinder, 10 calibers long in all, with four fins at the base, each a square one caliber in chord
and span ([DREV] Fig. 2, PDF p. 53). Each row is one six-degree-of-freedom fit of two to four
flights of 30 mm (1.2 in) models at one Mach number.

DREV's Table IX has eight rows. The six at or below Mach 3.5, the top of the envelope, are typed
into [the reference][finner-drev], and the model is [a committed design][finner-design]. `cargo xtask aero` writes the comparison to
[the report][finner-nf], and `hpr_aero::tests::basic_finner_normal_force_against_drev` recomputes
every figure in it. [The increment that added it](../decisions-and-roadmap.md#m1-14b1) set no
target.

> **How far to trust it.** This is one measured set of one body. The probable errors below are the
> fits' own, 1% to 4% on the slope, and DREV's report does not say what they include. Nor does it
> define *probable error*. In its usual sense it is 0.674 of a standard deviation: an even chance
> that the true value lies within it. The measured center of pressure also rests on a reading of
> the report, which states no reference length for its moment: the body's diameter is taken, as
> the next paragraph says.

**The measured center of pressure** is worked out, not printed. The report gives the slope
$C_{N\alpha}$ and the pitching-moment slope $C_{m\alpha}$, both per radian on the body's
cross-section, the moment about a point 5.50 calibers from the nose tip. It does not state the
moment's reference length. The body's diameter is taken
([the decision that set this comparison up][adr-351], decision 4). A force that acts aft of that
point turns the nose down, a negative moment, so the center of pressure, in calibers from the nose
tip, is

$$
x_{cp} = 5.50 - \frac{C_{m\alpha}}{C_{N\alpha}}
$$

For example, at Mach 1.832 the table gives $C_{N\alpha} = 11.78$ and $C_{m\alpha} = -27.976$, so
the center of pressure is $5.50 + 27.976/11.78 = 7.87$ from the nose tip, in calibers. Its probable
error is the ratio's, with the two slopes' errors taken as independent. The table gives 4% for the
slope and prints 0% for the moment, taken here as 0.5%. Together they are 4.03% of the
2.37-caliber arm, 0.10 calibers.

**The slope.** HPR Sim's is the sum of its body's part and its fins', the fins' with their
interference with the body. The report measured the whole model only. The error is HPR Sim's less
DREV's, as a share of DREV's, worked from the unrounded figures, so a negative one is low.

| Mach | DREV's $C_{N\alpha}$, per rad (probable error) | HPR Sim's body, per rad | HPR Sim's fins, per rad | HPR Sim's $C_{N\alpha}$, per rad | error |
|--:|--:|--:|--:|--:|--:|
| 1.077 | 18.47 (2%) | 2.00 | 11.86 | 13.86 | −24.9% |
| 1.293 | 18.27 (3%) | 2.20 | 11.52 | 13.71 | −24.9% |
| 1.832 | 11.78 (4%) | 3.05 | 7.41 | 10.46 | −11.2% |
| 2.375 | 10.52 (2%) | 3.25 | 5.57 | 8.83 | −16.1% |
| 2.718 | 9.01 (2%) | 3.33 | 4.84 | 8.17 | −9.3% |
| 3.147 | 8.69 (1%) | 3.39 | 4.17 | 7.56 | −13.0% |

**The center of pressure,** in calibers from the nose tip. DREV's is the one worked out above
from its two slopes, with its probable error in parentheses. The error is HPR Sim's less DREV's,
so a negative one is forward.

| Mach | DREV's, calibers (probable error) | HPR Sim's, calibers | error, calibers |
|--:|--:|--:|--:|
| 1.077 | 8.35 (0.06) | 8.28 | −0.07 |
| 1.293 | 8.29 (0.08) | 8.26 | −0.03 |
| 1.832 | 7.87 (0.10) | 7.54 | −0.34 |
| 2.375 | 7.30 (0.04) | 7.12 | −0.18 |
| 2.718 | 7.19 (0.03) | 6.91 | −0.27 |
| 3.147 | 6.93 (0.02) | 6.70 | −0.23 |

**By band.** From Mach 1.5 to 2.5, the band this comparison was added for, the slope reads 11.2%
and 16.1% low and the center of pressure 0.34 and 0.18 calibers forward. Below Mach 1.5 the slope
reads 24.9% low at both Mach numbers, with the center of pressure 0.07 and 0.03 calibers forward.
From Mach 2.5 to 3.5 the slope reads 9.3% and 13.0% low, and the center of pressure 0.27 and 0.23
calibers forward.

**At each fit's root-mean-square yaw.** The table's mean squared yaw is read here as the mean
square of the whole angle of attack. On these six rows the fits hold at zero the terms that grow with the cube of that angle, so each
measured slope is a straight-line fit over the angles the models flew. The table gives each fit's
mean squared yaw, 0.7 to 1.9 square degrees. HPR Sim's [body lift](../glossary.md#body-lift) grows
with the angle, so at an angle its $C_N/\alpha$ is above its small-angle slope. At each fit's
root-mean-square yaw the slope's miss is 1.0 to 2.4 percentage points smaller, and the center of
pressure 0.02 to 0.04 calibers further forward:

| Mach | root-mean-square yaw, degrees | HPR Sim's $C_N/\alpha$ there, per rad | error | center-of-pressure error, calibers |
|--:|--:|--:|--:|--:|
| 1.077 | 0.95 | 14.06 | −23.9% | −0.10 |
| 1.293 | 1.22 | 13.90 | −23.9% | −0.07 |
| 1.832 | 0.84 | 10.59 | −10.1% | −0.36 |
| 2.375 | 1.00 | 8.98 | −14.6% | −0.21 |
| 2.718 | 1.38 | 8.39 | −6.9% | −0.31 |
| 3.147 | 1.14 | 7.74 | −10.9% | −0.26 |

This is nearer like for like, not like for like. A straight line fitted over a spread of angles
leans toward the larger ones: the fit weights them more, and the part of the lift that grows with
the square of the angle is largest there. So the root-mean-square yaw is a low reading of the
angle a fit stands for. At a larger one HPR Sim's miss in the slope would be smaller again and,
by the trend of the table above, its miss in the center of pressure larger.

Under each mean squared yaw, DREV's table prints a second figure, headed ABARM. The report
defines no such symbol. It defines AMAX, the maximum angle of attack, but the table does not give
it. So the comparison stops at the root-mean-square yaw.

**What it means.** HPR Sim's slope is low on every row, by more than the fit's probable error. Its
center of pressure is forward on every row, and by more than the probable error on all but Mach
1.293: narrowly at Mach 1.077, 0.07 against 0.06 calibers, and by more than three times it from
Mach 1.832 up. Both hold at a small angle and at each fit's root-mean-square yaw. On this body,
then, HPR Sim understates the [stability margin](../glossary.md#stability-margin): with the models' center of
gravity at 5.50 calibers, where the report's drawing puts it and the fits take their moments, the
measured margin at Mach 1.832 is 2.37 calibers and HPR Sim's is
2.04. The test pins each row's sign and size, so a change to the model that moved the center of
pressure aft of the measured one would fail it.

The direction is this body's and does not carry to another rocket. On the measured
[cone-cylinders](#a-steep-pointed-tip) HPR Sim's body errs both ways, by the tip's angle and the
tube's length.

The row at
Mach 1.077 goes to [the transonic increment](../decisions-and-roadmap.md#m1-14c), where the long
Arcas Robin model's slope reads both ways against the tunnel's, from 6.2% low to 27.1% high
([Normal force through Mach 1](#normal-force-through-mach-1)). The two rows above Mach 2.5 go to
[the extended band's](../decisions-and-roadmap.md#m1-14h).

##### Where the miss comes from

**In short: a wedge fin lifts more than the thin plate HPR Sim takes it for, and the fins push lift
onto the body beside them, which HPR Sim leaves out. With both added, the slope reads within 6.4% of
the measured one from Mach 1.832 up, and the center of pressure from 0.09 calibers forward of it to
0.07 aft.**

This is worked from published theory beside HPR Sim's numbers. It is not in the flight model
([why](#why-the-flight-model-stays-as-it-is)).

**The wedge.** Each fin is a single wedge: sharp in front, 0.08 calibers thick at the back, so each
face turns the air by 2.29° before any angle of attack. Behind a shock, pressure climbs faster than
the turning angle does. So at the wedge's own angle each face's pressure changes faster with a small tilt than a
thin plate's does, and the lift rises faster. The factor is the slope of the exact shock's pressure at the
wedge's own angle $\delta$, over linear theory's $2/\beta$, with $\beta = \sqrt{M^2 - 1}$ ([R1135]
eqs. 128 and 138):

$$
F = \frac{\beta}{2}\,\frac{\mathrm{d}C_p}{\mathrm{d}\delta}
$$

At Mach 1.832 that is 1.102. Busemann's second-order series, worked by hand, gives 1.097. The factor is a
two-dimensional wedge's. Taking it over a fin with tips is strip theory, as Barrowman's thesis does
([B67] eq. 3-7).

**The body's share.** The fins' lift spreads onto the body as pressure behind their
[Mach lines](../glossary.md#mach-cone). NACA Report 1307 works it on a flat body as wide as the real
one ([PNK57] eq. 23, p. 7), here cut off at the trailing edge, where this body ends (p. 10). For these
square fins from Mach 1.414 up it comes to $16/(\pi^2\beta^2)$ per radian on the reference area, acting two thirds
of the way down the root. At Mach 1.832 that is 0.69 per radian. Below Mach 1.414 the fin tips' own
Mach waves reach the body, and the report turns to slender-body theory (p. 8).

The errors, as in the tables above, with each part added and with both:

| Mach | wedge factor | body's share, per rad | slope error now | with the wedge | with the body's share | with both | center of pressure error now, calibers | center of pressure error with both, calibers |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 1.293 | 1.190 | 4.26 (slender body) | −24.9% | −13.0% | −1.6% | +10.3% | −0.03 | +0.39 |
| 1.832 | 1.102 | 0.69 | −11.2% | −4.8% | −5.4% | +1.0% | −0.34 | −0.09 |
| 2.375 | 1.120 | 0.35 | −16.1% | −9.7% | −12.8% | −6.4% | −0.18 | +0.07 |
| 2.718 | 1.136 | 0.25 | −9.3% | −2.0% | −6.5% | +0.8% | −0.27 | −0.01 |
| 3.147 | 1.158 | 0.18 | −13.0% | −5.4% | −10.9% | −3.3% | −0.23 | +0.05 |

At Mach 1.077 the wedge's bow wave stands off the fin, and there is no exact solution to use.

**What that shows.** From Mach 1.832 up, on all four rows, both parts together leave less than half of
either miss. That is a strong sign they are the cause, not proof: the range measured whole models,
never the fins or the body alone.

- **A second set agrees.** On ten runs of a Canadian wind tunnel from Mach 1.5 to 3.1, worked by hand
  since its readings aren't committed, the mean slope error goes from 10.5% low to 0.6% high at one roll
  angle and from 12.7% to 1.3% low at the other. The mean center of pressure goes from about 0.25
  calibers forward to within 0.01.
- **At Mach 1.293 it fails.** The slender-body form overshoots, 10.3% high and 0.39 calibers aft. That
  form is close to the report's for a body running on behind the fins, which this one doesn't. The supersonic form carried
  below its limit there would read 0.1% high on this row, but about 7% high on the tunnel's runs from Mach 1.2 to 1.5.
- **It leans on HPR Sim's fins.** Barrowman's straight line for the fins beside a body runs 3.8% above the report's own
  factor here. With the report's, both parts read 1.4% to 8.6% low from Mach 1.832 up.

`hpr_aero::tests::the_basic_finners_missing_lift_is_its_wedge_fins_and_the_bodys_share` works both parts a second way,
by summing the report's integral over a grid.

###### Why the flight model stays as it is

Both parts move the center of pressure aft, the side that overstates stability, so each needs to be right on
real fins before a flight carries it.

- **The wedge is this model's.** HPR Sim has no wedge or beveled fin section. A flat plate has no such gain. A plate
  beveled in front and cut square behind gains about 3% at Mach 2 when it is 2.5% thick; leaving that
  out reads the margin low. A closed airfoil gains nothing in slope to this order, but its load moves forward,
  about 4% of the chord on a 5% section at Mach 2. HPR Sim leaves that out too, and there the margin reads high.
- **The body's share has measurements on both sides.** The Basic Finner wants it here and below Mach 0.5,
  and so does a model whose fins sat on their own balances, at Mach 0.59. Two others don't. On NASA's Arcas Robin the
  fins' lift reads right on average without it, and adding it moves the slope away at 20 of 22 rows
  ([the note on it](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/fin-body-interference.md)). The measured
  bodies split, so it stays out and stays listed
  ([#1502](https://github.com/nrdptel/fusionspace-eridanus/issues/1502)).

**What it leaves out.**

- **The fins' section.** The report draws each fin as a single wedge, sharp at the leading edge
  and 0.08 calibers thick at the trailing edge. HPR Sim has no such section, and its fin lift uses
  the planform alone, so the design gives them a square section of that thickness. The lift a
  wedge's thickness adds is worked beside the model, not in it ([above](#where-the-miss-comes-from)).
- **Spin.** The models' fins were canted 0°, 2° or 4°, and the fits pool flights of all three
  where they could, so some models rolled. The design's fins are not canted.
- **Drag and pitch damping.** The same table gives both.
  [The next section](#the-basic-finners-drag-and-pitch-damping-against-drevs-range) compares them.
- **The rows past Mach 3.5.** The table's last two, at Mach 3.734 and 4.300, are outside the
  [envelope](../VALIDATION.md#operating-envelope) and are not typed.

#### The Basic Finner's drag and pitch damping against DREV's range

**In short: on the Basic Finner, with the drag of its wedge fins, which HPR Sim can't draw, added
from published figures, HPR Sim's zero-lift drag reads 18.3% to 22.8% below the measured one from
Mach 1.83 to 3.15, and its pitch damping 24.7% to 39.6% below it.** Below Mach 1.5 the drag reads
7.0% high at Mach 1.077, in a band that reaches below the measured one, and 7.5% low at 1.293;
the damping reads 25.4% high and 16.8% low. Less damping than measured lets a swing in pitch die
away more slowly than it does, so the rocket looks less steady than it is: the side that does
not flatter. More, at Mach 1.077, is the side that does. The cause of the drag's miss is not
found.

What is checked: HPR Sim's drag coefficient at zero angle of attack, $C_{D0}$, against the
axial-force coefficient $C_{X0}$ of the same range fits as
[the normal force above](#the-basic-finners-normal-force-against-drevs-range) ([DREV] Table IX,
PDF pp. 48–49), and its pitch damping, the moment that resists a rate of pitch, against their
$C_{mq}$.
Both are on the body's cross-section, the damping about the same point, 5.50 calibers from the
nose tip. The six rows, each shot's own drag from the single fits (Table VIII, PDF pp. 44–46) and
its Reynolds number (Table V, PDF p. 41) are in [the reference][finner-drev]. HPR Sim's drag on each row is taken at the mean of its shots'
Reynolds numbers, 23.8 to 70.2 million per meter. `cargo xtask aero`
writes [the report][finner-dd], and `hpr_aero::tests::basic_finner_drag_and_damping_against_drev`
recomputes every figure in it. [The increment that added it](../decisions-and-roadmap.md#m1-14b2)
set no target.

> **How far to trust it.** This is one measured set of one body, and HPR Sim can't draw its fins.
> The fits' probable errors are under 0.5% on the drag and 3% to 6% on the damping, but the shots
> of one row scatter more than that in drag: up to 12% of the fit's value, at Mach 2.718. The wedge fins' own drag is
> modeled from published figures, not by HPR Sim, and its band is given with each row. The
> damping's convention is read from the report's equations, which state no denominator.

**The drag.** The models' fins are single wedges, sharp at the leading edge and 0.08 calibers
thick at the trailing edge. HPR Sim has no such section, so [the design][finner-design] draws them
square, 0.08 calibers thick. A square fin's blunt leading edge meets the air at its stagnation
pressure, so as drawn HPR Sim's drag reads 31.4% to 136.4% above DREV's, which says nothing about
the rest of the body. So the report takes out the square edges' two terms, the leading edge's and
HPR Sim's trailing-edge rule, and puts in the wedge's two, from cited sources
([the wedge note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/basic-finner-wedge-drag.md),
[its figures][finner-wedge]):

- **The faces.** Each face turns the flow by $\arctan 0.04 = 2.29°$, half the 0.08-caliber thickness
  over the one-caliber chord. From Mach 1.293 up the shock
  stands attached at the sharp edge, and the face pressure is the oblique shock's (NACA Report
  1135 eqs. 128 and 138). At Mach 1.077 the shock stands off; there the faces take Vincenti and
  Wagoner's transonic value (NACA Report 1095 Fig. 7). That two-dimensional value is "an
  approximate upper bound" for a wing of finite span (p. 11), and nothing bounds it from below,
  so the band's high end adds its reading error and its low end takes the faces at zero.
- **The trailing edges.** Their base drag is a two-dimensional base's with a turbulent boundary
  layer, a band read from Hoerner's measurements and Love's compilation (NACA TN 3819 Fig. 5). It
  lies 1.3 to 3.1 times above HPR Sim's own trailing-edge rule, which is a rocket base's
  ([#1514](https://github.com/nrdptel/fusionspace-eridanus/issues/1514)).

For example, at Mach 2.375 the buildup as drawn is 0.927. Of that, its square leading edge is
0.592 and its trailing-edge rule 0.043, which leaves 0.292 for the body, the nose, the friction
and the body's base. The wedge's faces add 0.016 and its trailing edges 0.065 to 0.073, so HPR
Sim's $C_{D0}$ is 0.377, from 0.373 to 0.381. DREV's $C_{X0}$ is 0.484, so HPR Sim reads 22.1%
below the measured value.

| Mach | DREV's $C_{X0}$ (coefficient) | its shots' $C_{X0}$ (coefficient; band) | HPR Sim's drag coefficient, square edges out (coefficient) | the wedge faces' drag coefficient | the wedge trailing edges' drag coefficient | HPR Sim's $C_{D0}$ (coefficient; band) | error (band) |
|--:|--:|--:|--:|--:|--:|--:|--:|
| 1.077 | 0.863 | 0.854 to 0.868 | 0.579 | 0.110 | 0.175 to 0.293 | 0.923 (0.754 to 0.984) | +7.0% (−12.6% to +14.0%) |
| 1.293 | 0.731 | 0.701 to 0.760 | 0.458 | 0.043 | 0.151 to 0.200 | 0.676 (0.652 to 0.701) | −7.5% (−10.8% to −4.2%) |
| 1.832 | 0.585 | 0.567 to 0.598 | 0.352 | 0.022 | 0.098 to 0.110 | 0.478 (0.472 to 0.484) | −18.3% (−19.3% to −17.3%) |
| 2.375 | 0.484 | 0.473 to 0.500 | 0.292 | 0.016 | 0.065 to 0.073 | 0.377 (0.373 to 0.381) | −22.1% (−22.9% to −21.2%) |
| 2.718 | 0.435 | 0.400 to 0.452 | 0.265 | 0.014 | 0.053 to 0.061 | 0.336 (0.332 to 0.340) | −22.8% (−23.8% to −21.9%) |
| 3.147 | 0.373 | 0.350 to 0.385 | 0.238 | 0.012 | 0.041 to 0.049 | 0.295 (0.291 to 0.299) | −21.0% (−22.1% to −19.9%) |

The table's $C_{X0}$ has a printed probable error only at the first two rows, under 0.5%. At the
other four, each shot was fitted its own $C_{X0}$ (DREV's section 5.2), and every shot's fit prints
under 0.5% too; the shots column gives their spread. The error is HPR Sim's over DREV's, less 1,
from unrounded values, and the band takes both ends of the wedge's figures.

**The pitch damping.** A free flight measures how fast the model's swing in pitch dies away.
HPR Sim's damping is not a coefficient it adds: the flight engine takes each part's force in its
own local flow, which the rotation changes. Pitching at a rate $q$ about the reference point
tilts the flow at a part $\ell$ behind it by $q\ell/V$, with $V$ the airspeed and $d$ the body's
diameter. That part's slope times that angle is a
force, and the force times $\ell$ again is the damping moment. As a coefficient per radian of
$qd/2V$, summed over the parts,

$$
C_{mq} = -2 \sum_i C_{N\alpha,i} \frac{\ell_i^{\,2}}{d^2}
$$

where, strictly, $\ell_i^{\,2}$ is a part's arm to where the engine takes its flow times its arm to
its own center of pressure (`hpr_aero::AeroModel::pitch_damping`; a test in `hpr_sim` holds the engine's moment to it within
0.01%). DREV's equation for the damping rate, eq. [1] (PDF p. 28), implies the same convention:
with no spin it reduces to the rate of a swing damped by $C_{N\alpha}$ and by $C_{mq}$ per
$qd/2V$. A free flight can't part $C_{mq}$ from $C_{m\dot\alpha}$, the moment from the rate of
change of the angle of attack, so DREV's figure is their sum. HPR Sim has no $C_{m\dot\alpha}$, so
its $C_{mq}$ is the whole of its damping.

For example, at Mach 2.375 HPR Sim's fins lift 5.573 per radian at 3.978 calibers behind the
reference point, which gives $-2 \times 5.573 \times 3.978^2 = -176.4$. With the body's −49.85 it
is −226.2, against DREV's −306.5: 26.2% below the measured damping.

| Mach | DREV's $C_{mq}$, per rad (probable error) | HPR Sim's body, per rad | HPR Sim's fins, per rad | HPR Sim's $C_{mq}$, per rad | error against the measured value |
|--:|--:|--:|--:|--:|--:|
| 1.077 | −322.4 (5%) | −52.0 | −352.3 | −404.3 | +25.4% |
| 1.293 | −487.4 (6%) | −50.5 | −355.1 | −405.6 | −16.8% |
| 1.832 | −377.7 (4%) | −51.1 | −233.2 | −284.3 | −24.7% |
| 2.375 | −306.5 (4%) | −49.9 | −176.4 | −226.2 | −26.2% |
| 2.718 | −335.5 (3%) | −49.2 | −153.5 | −202.7 | −39.6% |
| 3.147 | −260.1 (3%) | −48.6 | −132.4 | −181.0 | −30.4% |

A positive error is more damping than measured. DREV's report notes that its damping scatters
more than its other coefficients and that the multiple fit near Mach 2.4 is off the trend.

**By band.** From Mach 1.5 to 2.5, the band this comparison was added for, the drag reads 18.3%
and 22.1% low and the damping 24.7% and 26.2% low. Below Mach 1.5 the drag reads 7.0% high and
7.5% low, and the damping 25.4% high and 16.8% low. From Mach 2.5 to 3.5 the drag reads 22.8% and
21.0% low and the damping 39.6% and 30.4% low.

**What it means.** From Mach 1.832 up HPR Sim's drag is below every shot of its row at both ends
of the wedge's band. It stays below DREV's even with the trailing edges at a vacuum, the most a
base can add: so the miss is not the wedge's base. Its cause is not found
([#1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513)). It was 16.5% to 21.3% until the nose took the exact cone's drag, which is
7% to 9% less there ([Noses past Mach 1](#drag-through-mach-1)). The nose's excess had hidden part of the miss. The candidates are the
body's base, the friction and how the fins' bases share the body's wake, and none is measured
here. On this body a drag that low would, other things equal, put a simulated apogee too high. At Mach 1.293 the
drag is below every shot too, just so at the band's high end. At Mach 1.077 the value with the faces at that upper bound and the
trailing edges at their band's middle reads 7.0% high, above every shot, but its low end reads 12.6% low: the faces' figure is an upper bound with nothing below it,
the trailing edges rest on one steep figure, and the row's three shots flew from Mach 1.056 to
1.116, where that figure moves fast. So the sign there is not settled. A drag that reads high
puts a simulated apogee too low, the side that flatters when it is held against an altitude
waiver's ceiling.

The damping is low in size wherever the shock stands attached, by 2.8 to 13.2 times the fit's
probable error: HPR Sim lets this body's swing in pitch last longer than it did, the side that
does not flatter. Part of that is the lift: from Mach 1.83 up HPR Sim's slope reads 9.3% to 16.1% low
([above](#the-basic-finners-normal-force-against-drevs-range);
[#1502](https://github.com/nrdptel/fusionspace-eridanus/issues/1502)). Part may be the
$C_{m\dot\alpha}$ that HPR Sim leaves out; nothing here parts the two. At Mach 1.077 HPR Sim
overstates the damping by 25.4%, five times the fit's probable error. The test pins each row's
sign and size, for the drag and the damping.

**What it leaves out.**

- **The wedge's base beside the body's.** The fins end flush with the body's base. No source
  read here measures a fin's base pressure there, so the band is a free two-dimensional base's.
- **Spin.** The fits pool models with fins canted 0°, 2° and 4°. The design's fins are not
  canted, and the drag of rolling is not modeled.
- **The drag's growth with angle.** The table's $C_{X2}$ is not compared; HPR Sim's $C_{D0}$ is
  at zero angle.

#### Roll against the Arcas Robin and the Basic Finner

What is checked: HPR Sim's roll forcing against NASA's measured roll effectiveness of the two Arcas Robin models, Mach 1.5 to 4.63 ([D4014] Fig. 14). HPR Sim's roll damping is checked against the Basic Finner's measured in NOL's wind tunnel from Mach 1.53 to 2.76 ([N6652] Table 2; Mach 2.76 from Table 1, where Table 2 prints 2.70), and against DREV's free-flight range fits from Mach 1.83 to 3.15 ([DREV] Table IX). It is also checked against Barrowman's own computed value at Mach 0.07
([B67] Figs. 5-6 and 5-7). The readings are in [the wind-tunnel fixture][wind-tunnel] and
[the Basic Finner's][finner-fixture]; `cargo xtask aero` writes the comparison to
[the roll fixture][roll-fixture], and `hpr_aero::tests::roll_against_mach` recomputes every row.
The roadmap set no target.

**The forcing.** $C_{l\delta}$ per degree of cant, on the body's cross-section and diameter, at an angle
of attack of 0. The reports' symbol is per degree, and the models' fins were canted 2°:

| Mach | model | measured $C_{l\delta}$ (the report's), per degree of cant | HPR Sim's $N C_{l\delta}\, k_T(B)$, per degree of cant | error against the measured value |
|--:|---|--:|--:|--:|
| 1.5 | short | 0.1684 | 0.2489 | +47.8% |
| 1.8 | short | 0.1722 | 0.1968 | +14.3% |
| 1.8 | long | 0.1670 | 0.1968 | +17.8% |
| 2.3 | short | 0.1449 | 0.1495 | +3.2% |
| 2.3 | long | 0.1460 | 0.1495 | +2.4% |
| 2.96 | short | 0.1152 | 0.1151 | −0.1% |
| 2.96 | long | 0.1140 | 0.1151 | +1.0% |
| 3.96 | short | 0.0874 | 0.0861 | −1.4% |
| 3.96 | long | 0.0870 | 0.0861 | −1.0% |
| 4.63 | short | 0.0721 | 0.0739 | +2.5% |
| 4.63 | long | 0.0780 | 0.0739 | −5.3% |

The two models differ only in the body's length ahead of the fins, which HPR Sim's forcing doesn't see. The measured values differ by up to 0.006 per degree (8%, at Mach 4.63). The report calls the effectiveness "about the same for either vehicle" ([D4014] p. 6). The short model's
readings were corrected when roll was added. The first reading had put each of its panels' zeros 0.005 to
0.007 above the grid line it lies on ([ADR-031][adr-031]). From Mach 2.3 all 8 are within 5.3%.
At Mach 1.5 and 1.8 HPR Sim reads high, as Barrowman found for another sounding rocket. HPR Sim reads high because linear theory's load climbs toward Mach 1 faster than
the fins' does. Without the body factor $k_T(B)$ (0.935 here) every value would be 7% higher.

**The damping.** $C_{lp}$ of the Basic Finner, four square fins one diameter in chord and span on a
body one diameter across, per unit of $p d/(2V)$ on $\pi d^2/4$. The scored reference is NOL's wind
tunnel: models spun at 50 to 150 rev/s and left to slow, at an angle of attack of 0 ([N6652] Table 2,
PDF p. 17, its average column). NOL prints its coefficient on one fin panel and the 3 d span. Times
$144/\pi = 45.84$ it is on the body's cross-section and diameter, a factor two other reports confirm
([research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/finner-reference-data.md#1-the-basic-finner)). For example, at Mach 1.53 NOL prints 0.532, so
$C_{lp} = -0.532 \times 45.84 = -24.39$; HPR Sim gives −31.08, 27.5% more damping.

| Mach | reference | reference's damping coefficient $C_{lp}$ | HPR Sim's damping coefficient $N C_{lp}\, k_R(B)$ | error |
|--:|---|--:|--:|--:|
| 0.07 | Barrowman's computed curve (chose the method; not a validation) | −34.21 | −33.53 | −2.0% |
| 1.53 | NOL wind tunnel | −24.39 | −31.08 | +27.5% |
| 2.03 | NOL wind tunnel | −19.34 | −22.53 | +16.5% |
| 2.27 | NOL wind tunnel | −17.01 | −20.12 | +18.3% |
| 2.54 | NOL wind tunnel | −16.13 | −18.02 | +11.7% |
| 2.76 | NOL wind tunnel | −14.44 | −16.63 | +15.2% |

**Against DREV's range,** free flights of 30 mm (1.2 in) models fitted several rounds at a time ([DREV] Table IX,
PDF pp. 48–49), HPR Sim reads high too. In the core band (Mach 1.83 and 2.38) it reads 8.8% high on
average and 12.4% at most; in the extended band (2.72 and 3.15), 5.0% on average and 8.7% at most.
`cargo xtask roll-drev` flies this from the report's readings cached outside the repository and
commits only these statistics ([the DREV statistics][drev-stats]); the gate's `refs` step checks them.

**Barrowman's Fig. 5-7 points are no longer scored.** They read −33.60, −27.45, −23.48, −20.92 and
−18.32 at Mach 1.51, 1.82, 2.27, 2.60 and 3.00, and HPR Sim reads 5.9% to 16.2% below them. They sit a
flat 1.27 times BRL Report 799's free-flight range data as NOL replots it, which fits a slip in
convention rather than a difference in the air ([research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/nicolaides-roll-damping-convention.md#3-fig-5-7-against-brl-799-mach-by-mach)). They stay in
[the Basic Finner's fixture][finner-fixture] as a disputed set.

HPR Sim reads high faster than sound, most near Mach 1.5. The likely cause there, an inference not
shown: linear theory's load rises as $1/\beta$ toward Mach 1 faster than the fins' does, as in the
forcing above. That doesn't explain the 11.7% to 18.3% left from Mach 2.03 to 2.76. Part of it may
be NOL's own: its tunnel values "fell slightly below" the free-flight data it plotted beside them
([N6652] PDF p. 13), and against DREV's free flights HPR Sim reads closer. The fins' 8% thickness is unlikely to be the cause (an inference). BRL Report 711 flew the same
shape (a 3 d span on a 1 d body) with thicker wedges, 16% at the trailing edge. They read 21% above
its linear theory, which has no body factor; taking out HPR Sim's $k_R(B)$ of 1.167 for that shape
leaves about 4%. Its linear lift for such a wedge is about 15% below exact theory's near Mach 1.7. Both
point the same way: a thickness term would raise the damping, not lower it. With the forcing right, a damping 11.7% to 27.5%
high makes the steady spin about 10% to 22% low ($p = -C_{l0}/C_{lp} \cdot 2V/d$). Near Mach 1.5 the
forcing reads high too, on the Arcas Robin: errors from two bodies that partly cancel.
Barrowman's own curve comes from Busemann's third-order expansion ([B67] eq. 3-7), which counts the
fins' thickness. His text gives 5.68% between it and the Fig. 5-7 points without saying how it is
taken ([B67] p. 66); read off the figure, the gap is 2% to 7%. At Mach 0.07 HPR Sim gives his computed value within 2%. That is how HPR Sim's reading
of his damping method, the fin's own slope over the strips, was checked (above).

**The flight** (`hpr_sim::tests::canted_fins_spin_to_the_analytic_balance`): Valetudo with 1° of
cant at 100 m/s (328 ft/s), with no drag or gravity, settles on the steady roll rate. The worked example's closed-form rate is −16.948 rad/s, and the flight is within 1e-6 of it (the test's bound; 1e-11 measured). One time constant in, the roll rate is within 1e-5 of the exponential approach (2e-10 measured). No pitch or yaw appears.

**The pieces** (`hpr_aero::fins::tests`): the polygon's span moments against the trapezoid's and the
ellipse's integrals ([N09] eq. 3.70–3.71). Supersonic forcing and damping within 1e-7 of a 20,000-strip sum of the same load on the Arcas Robin's swept fin, from Mach 1.5 to 4.63. The subsonic ones against Barrowman's closed forms, and both continuous at Mach 0.8 and $M_s$. $k_R(B)$ against its integral (eq. 3-121) by Simpson's rule within 1e-10.

[adr-076]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0076-a-ork-files-ignitions-and-one-powered-separation.md
[adr-008]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0008-subsonic-normal-force-and-centre-of-pressure.md
[adr-026]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0026-the-path-in-wind-rocketpys-corrected-equations.md
[adr-027]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0027-the-normal-force-through-mach-1-supersonic.md
[adr-009]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0009-subsonic-drag-buildup-surface-finishes-and-drag.md
[adr-028]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0028-drag-through-mach-1-niskanens-appendix-b-stoneys.md
[adr-349]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0349-m2-3c6-in-four-the-public-nose-probe-first.md
[adr-351]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0351-m1-14b-in-eight-the-basic-finners-normal-force-first.md
[adr-494]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0494-fins-at-large-angles.md
[adr-362]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0362-base-drag-behind-a-boattail-below-mach-0-8-held-to-the-hermes-a-3a.md
[wind-tunnel]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-wind-tunnel.json
[drag-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/drag-vs-mach.json
[measured-noses]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/measured-noses.json
[adr-490]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md
[curves-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/rocketpy-drag-curves.json
[handbook-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/mil-hdbk-762-sample-drag.json
[adr-029]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0029-drag-against-rasaero-ii-through-mach-2-the-gap.md
[adr-030]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0030-the-afterbody-faster-than-sound-a-boattails-wave.md
[boattail-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/measured-boattails.json
[roll-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/roll-vs-mach.json
[finner-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/basic-finner-roll-damping.json
[finner-drev]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/basic-finner-drev.json
[finner-nf]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/basic-finner-normal-force.json
[finner-design]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/designs/range-basic-finner.json
[finner-dd]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/basic-finner-drag-damping.json
[finner-wedge]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/basic-finner-wedge.json
[drev-stats]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/basic-finner-roll-damping-drev.json
[adr-011]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0011-rigid-body-flight-equations-of-motion.md
[adr-031]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0031-roll-from-canted-fins-and-roll-damping-by.md
[adr-032]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0032-normal-force-overrides-from-rasaero-ii-the.md
[adr-033]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0033-the-body-faster-than-sound-syvertson-and-denniss.md
[gap-note]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/body-supersonic-gap.md
[adr-036]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0036-the-arcas-robins-supersonic-body-gap-judged-as.md
[adr-037]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0037-body-lift-by-jorgensens-crossflow-at-every-speed.md
[adr-038]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0038-blunt-and-vertical-nose-tips-faster-than-sound.md
[adr-039]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0039-a-lip-in-a-boattails-wake-carries-nothing-faster.md
[adr-040]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0040-a-steep-boattail-reads-its-measured-correlation.md
[adr-041]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0041-a-lips-shelter-is-weighed-as-the-drag-buildup.md
[adr-042]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0042-cone-slopes-from-24-to-30-come-from-simss-tables.md
[adr-043]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0043-the-blunt-tips-handover-cap-what-it-is-worth-and.md
[adr-044]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0044-what-the-answer-follows-when-it-follows-the-mesh.md
[adr-143]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0143-the-operating-envelope-and-a-stop-rule-for.md
[adr-045]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0045-where-a-flares-march-stops-is-the-corners.md
[adr-047]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0047-a-flare-flies-the-method-where-its-corners-shock.md
[adr-048]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0048-what-a-marched-flare-is-worth-measured-against.md
[adr-049]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0049-what-a-step-in-radius-costs-and-why-the-obvious.md
[adr-050]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0050-a-reduced-element-is-read-by-the-generalized.md
[adr-034]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0034-the-bodys-supersonic-normal-force-in-flight.md
[gap-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-gap.json
[adr-097]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0097-a-cause-in-the-drag-sized-by-hpr-flying.md
[adr-099]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0099-tube-fins-flown-as-ring-wings.md
[adr-102]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0102-tube-fins-centre-of-pressure-measured-against.md
[adr-489]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0489-a-shape-the-march-cant-turn-costs-its-own-share.md
[adr-496]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0496-the-ring-around-a-motor-stub-counts-as-base-until-the-flow-comes-back.md
[adr-491]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0491-the-flat-base-held-to-its-measurements.md
[adr-498]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0498-a-low-end-for-the-margin-of-fins-in-line.md
[adr-426]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0426-m10-2b21-the-tube-fin-warnings.md
[adr-166]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0166-a-fin-root-that-follows-the-body.md
[adr-167]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0167-a-part-s-drag-override-as-openrocket-flies-it.md
[adr-173]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0173-a-blunt-ellipsoid-s-subsonic-pressure-drag-from-hoerner.md
[adr-168]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0168-pods-powered-flies.md
