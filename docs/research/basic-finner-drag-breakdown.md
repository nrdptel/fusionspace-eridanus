# How published sources split the Basic Finner's supersonic drag

**What this covers.** On the Basic Finner, HPR Sim's zero-lift drag reads 16.5% to 21.3% below DREV's range fits
from Mach 1.832 to 3.147, below every shot ([#1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513)).
This note sizes each term of that body's axial force (nose, friction, base, fins) from published computations,
aeroprediction codes and base-pressure tests, against HPR Sim's buildup, for #1513, the accuracy page's *Known gaps*
row and [M1.14d](../decisions-and-roadmap.md#m1-14d). **How far to trust it:** no source splits this body's drag by
term; the split is assembled from neighboring sources and this note's arithmetic (**Inference**); plot readings are
by pixel or by eye, as marked. It builds on [basic-finner-wedge-drag](basic-finner-wedge-drag.md),
[cylinder-base-drag](cylinder-base-drag.md) and [fin-wave-drag](fin-wave-drag.md). Coefficients are C_X on π d²/4.

**In short: the missing drag is real and no single term carries it; the fins' leading-edge radius is the largest.**

- **A full computation finds it.** ARL's Navier–Stokes solution of the shape (ARL-TR-6725, 2013) lands within about
  1% of DREV's C_X0 at Mach 2.375 to 3.147 and 4% high at 1.832: 0.075 to 0.122 above HPR Sim (§2). BRL's 1955
  range, a second free-flight set, agrees with DREV within about 6%.
- **Fin leading edges: +0.044 to +0.048, about half the gap.** DREV gives each edge a 0.004-caliber radius; four
  such 1 d edges present 0.0407 of the reference area to the flow, at two-thirds of the stagnation pressure.
  HPR Sim's comparison carries no term for it (§3). Sure in sign; its size is linear in a radius never measured.
- **Friction: +0.019 to +0.027 if turbulent throughout.** Gun-fired models fly with walls near air temperature,
  where turbulent friction runs 14–32% above the adiabatic-wall value HPR Sim's rule approximates, and the fins'
  friction belongs at their own chord's Reynolds number (§3). A laminar run on the nose would take most of it back.
- **The body's base: 0.01 to 0.03 above 0.25/M without fins** (Love, Moore, Wilcox). Sharp-trailing-edge fins of
  this thickness flush with the base add 0.011 to 0.043 more in tunnel and flight tests; for the Basic Finner's
  blunt-based wedge no test exists, and the sign could go either way (§4).
- **Adding up:** edges, friction and finless base, less small nose and face corrections, close 0.071–0.078 of the
  0.072–0.100 gaps: HPR Sim would read 3.4% to 4.9% low from Mach 1.832 to 2.718 and 1.6% high at 3.147 (§5). A
  sharp-fin base effect would close the rest below Mach 2.8 and overshoot at 3.147.
- **One source pulls the other way.** ARL's computation describes sharp leading edges and adiabatic walls, yet
  matches DREV. Either its grid kept a radius, or its base region carries more drag than any measured analogue (§6).

## 1. What HPR Sim's comparison adds up

`cargo xtask aero` writes the buildup into `validation/fixtures/aero/basic-finner-drag-damping.json`: the committed
design's friction, body base and nose, with the drawn square fin edges replaced by the wedge's face wave drag and
the middle of its trailing edges' two-dimensional base band ([basic-finner-wedge-drag](basic-finner-wedge-drag.md)).

| Mach | friction | body base (0.25/M) | nose and rest | wedge faces | trailing edges | total | DREV C_X0 | gap |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1.832 | 0.106 | 0.136 | 0.120 | 0.022 | 0.104 | 0.488 | 0.585 | 0.097 |
| 2.375 | 0.090 | 0.105 | 0.103 | 0.016 | 0.069 | 0.384 | 0.484 | 0.100 |
| 2.718 | 0.082 | 0.092 | 0.097 | 0.014 | 0.057 | 0.342 | 0.435 | 0.093 |
| 3.147 | 0.073 | 0.079 | 0.092 | 0.012 | 0.045 | 0.301 | 0.373 | 0.072 |

"Nose and rest" is the total less the other columns (**Inference**). No leading-edge, interference or fin-on-base
term. Friction takes one Reynolds number on the rocket's length for every surface, with the compressibility factor
(1 + 0.15 M²)^−0.58 (`crates/hpr-aero/src/drag.rs`, after Niskanen §3.4.1).

## 2. Published totals

- **ARL-TR-6725 (Bhagwandin and Sahu, 2013) [S1].** Steady Reynolds-averaged Navier–Stokes, realizable k–ε, solved
  to the wall on a free-flight grid (base flow shown, no sting: **Inference**); "four 1 × 1 caliber fins with sharp
  leading edges", walls "viscous adiabatic" (p. 8, PDF p. 18; p. 10, PDF p. 20). Three grids agree at Mach 2.5
  (p. 16); no term-by-term split. Fig. 5's fine-grid curve (p. 15, PDF p. 25), read by pixel at 400 dpi (±0.007;
  **Inference**): 0.610, 0.488, 0.432, 0.376, +4%, +1%, −1%, +1% against DREV. The text calls the free-flight
  agreement excellent and finds no significant effect of a 2° cant.
- **NSWC's Aeroprediction Code (TR 81-156, Mason, Devan, Moore and McMillan, 1981) [S2].** A superposition code
  whose only fin–body term in axial force is a fin increment on the body's base. Its Basic Finner curve, Fig. 26
  (p. 70, PDF p. 83), read by pixel (±0.01): 0.552, 0.437, 0.382, 0.324, 6% to 13% below DREV. Its charts at Mach
  2.375: body base about 0.126 (Fig. 51, p. 100), fins-on-base +0.015 (Eq. 46, Fig. 80), trailing edges within
  0.003 of HPR Sim's.
- **BRL Report 934 (MacAllister, 1955) [S3].** A 10-caliber finned cone-cylinder in BRL's range: the five rounds
  with yaw² ≤ 0.7 deg² at Mach 1.78–1.83 average 0.620, 6% above DREV; 0.478 and 0.449 at Mach 2.42 and 2.47 against
  DREV's 0.477 and 0.471 (Table III, p. 39, PDF p. 41; **Inference**). These are per-round values, before BRL's
  laminar-to-turbulent correction, and the Mach 2.4 rounds come from the group that held the laminar ones (pp. 8–9).
- **Sting-mounted tunnels read low.** DRDC's tunnel (TM 2002-136 [S4]) sits about 15% below free flight at Mach
  2.0–2.5 and agrees from 3.0 (p. 17, PDF p. 32); AEDC-TR-76-58 [S5] reads 14–29% low at Mach 2.49 (Fig. 20a, by
  eye). Neither measured base pressure, so neither splits base from forebody.

## 3. The terms other than the base

**Fin leading edges** [S6 p. 3, PDF p. 16]: "very sharp with a radius 0.004 cal". An arc tangent to the 2.29° faces
is 0.0080 d tall; four 1 d edges give 0.032 d², 0.0407 of π d²/4. Modified Newtonian theory gives a half-cylinder
(2/3) C_p,stag on its frontal area (Hoerner [S7] p. 18-14); a cylinder across a Mach 2.9 stream measures C_D 1.34
with its separated rear about 10% of that (NACA TN 2960 [S8] pp. 1, 7), so its front carries about 0.69 C_p,stag.
With C_p,stag 1.625, 1.708, 1.738 and 1.763 (Rayleigh pitot), the edges carry **0.044, 0.046, 0.047, 0.048**
(**Inference**; band about −11% to +4%). HPR Sim's own rounded-edge rule gives 0.046 at Mach 2.375 on the same area.
The size is linear in the radius: 0.002 d or 0.006 d would give 0.023 or 0.070 at 2.375. Edges this small are not
negligible in free flight: NACA TN 3391 corrected its hollow cylinders for leading edges 0.0003–0.0010 in thick,
worth 8% to 16% of their friction drag, measured under a microscope [S9] p. 8 (PDF p. 10).

**Friction.** Wetted area 44.4 times π d²/4 (cone 4.53 d², cylinder 22.49 d², fins 8.01 d² less root footprints;
**Inference**). Free-flight models are cold: in Ames's gun-fired flights the wall warmed only 15–45 °R against
recovery temperatures of 1,300–3,200 °R, and turbulent friction measured about 35% above zero-heat-transfer tunnel
data at Mach 2.8 and 3.8 (Sommer and Short, TN 3391 [S9], Summary and p. 6). Van Driest II with a wall at air
temperature gives 1.14, 1.22, 1.27 and 1.32 times the adiabatic value at the four Mach numbers; HPR Sim's factor is
0.70 at 2.375 against adiabatic van Driest's 0.72 (**Inference**). Taking the fins at their 1 d chord raises their
friction about 1.5 times, +0.010 at 2.375. Turbulent, cold-walled, each surface at its own length: **0.125, 0.114,
0.108, 0.100** against HPR Sim's 0.106, 0.090, 0.082, 0.073 (**Inference**). BRL saw laminar runs over the cone and
part of the cylinder on several rounds of its finner [S3, PDF p. 11]; laminar to 5 d would give 0.100, 0.091, 0.086,
0.080. DREV says nothing of trips or transition.

**Nose.** Taylor–Maccoll for the 10° cone (γ = 1.4) gives C_p on its base **0.109, 0.096, 0.091, 0.086**, checked
against NACA Report 1135's Chart 6 at 32° within 0.004 [S10] p. 662 (**Inference**): 0.006–0.011 *below* HPR Sim's
remainder, so the nose widens the gap. The 0.004 d meplat adds under 0.0002.

**Faces, interference and cant (Inference).** The wedge faces stand, less 0.001–0.002 for the chord the rounded edge
removes. Fin shocks press on the cylinder normally; the fins' roots sit in the body's boundary layer: −0.003 to 0,
and no fins-on minus fins-off drag was found in this band ([junction-drag](junction-drag.md) §5). Strip theory for
the rolling canted fins adds +0.001 to +0.003 to DREV's mixed-cant fits; ARL finds no significant cant effect.

## 4. The body's base, with and without fins beside it

**Finless, turbulent, Mach 1.832 to 3.147:** Love's basic curve with Chapman's compilation (TN 3819 Fig. 18 [S11]
p. 47), Moore's aeroprediction curve and Wilcox's strut-held Langley data (NSWCDD/TR-92/509 [S12] Fig. 1 p. 2,
Table 2 p. 12) give **0.153–0.163, 0.114–0.127, 0.099–0.109, 0.087–0.092**, against 0.25/M's 0.136, 0.105, 0.092,
0.079. Wilcox's body reads 0.138, 0.106, 0.090 and 0.080 at Mach 2.0, 2.5, 3.0 and 3.5, the lowest of the three.
From others' tests, Love reports natural transition lowering base pressure 5–10% below tripped values [S11 p. 15]:
on a polished, untripped model, 0.010–0.021 more drag at Mach 2 (**Inference**), outside these bands.

**Fins flush with the base, all with sharp trailing edges.** Three sets agree: cruciform fins ending at the base
lower the body's base pressure, about in proportion to thickness, less at higher Mach.

- Spahr and Dickey (NACA TN 2360 [S13]): four 10% circular-arc fins, t/d 0.15, at Mach 1.5 and 2.0 raised base
  drag about 70% and 35% (p. 9); a chord ahead of or behind the base the effect fell to "nearly zero" (p. 1).
- Love [S11] Fig. 33 (p. 63): +0.043 at Mach 2.41 for t/c 0.10; a free-flight finned model, Fig. 35 (p. 64), lies
  0.02–0.055 above his body curve from Mach 1.8 to 2.6 (by eye, ±0.01).
- Wilcox [S12] Table 2: four double-wedge fins at the base. Configuration 5, t/c 0.10 on a 4.00 in chord and a 5.0 in
  body, so t/d 0.08 (Table 1 p. 11, Fig. 4d p. 7): 0.158, 0.127, 0.108 and 0.089 at Mach 2.0, 2.5, 3.0 and
  3.5, **+0.020, +0.021, +0.018, +0.009** over the bare body.
- Scaled to t/d 0.08 (**Inference**): +0.020 to +0.043 at Mach 1.832, about +0.021 at 2.375, +0.020 at 2.718 and
  +0.015 at 3.147. The 1981 code's Fig. 80 factor fades to zero near Mach 2.8 [S2 p. 128]; Wilcox's 1992 data,
  taken to improve that model, keep it to Mach 3.5.

**The Basic Finner's fins differ.** Every tested fin expands toward a sharp trailing edge, and the tests trace the
added base drag to those low pressures acting on the dead-air region [S13 pp. 6–9]; this wedge compresses all the
way to a blunt base. No test bounds its sign: Spahr and Dickey's superposition, re-derived in full, gives about
−0.05 but fails Wilcox's sharp fins above Mach 2 ([blunt-fin-base-interaction](blunt-fin-base-interaction.md) §4).
The X-15's blunt-based wedge fins, beside its fuselage's base, read two-dimensional values in flight [S14] pp. 6, 9.
**Band, body plus fins over 0.25/M:** −0.001 to +0.070, −0.001 to +0.045, −0.001 to +0.037 and −0.002 to +0.028;
the lower ends rest on an earlier −0.4 scaling of that superposition and are not bounds.

## 5. Adding it up

Central values, from §3 and §4: cold turbulent friction, nominal edge radius, finless base at its sources' middle,
no fin-on-base term, no interference or cant (**Inference**).

| Mach | gap | leading edges | friction | nose | faces | body base | sum | left | HPR Sim with these |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1.832 | 0.097 | +0.044 | +0.019 | −0.011 | −0.002 | +0.021 | 0.071 | +0.026 | −4.4% |
| 2.375 | 0.100 | +0.046 | +0.024 | −0.007 | −0.002 | +0.015 | 0.076 | +0.024 | −4.9% |
| 2.718 | 0.093 | +0.047 | +0.026 | −0.006 | −0.001 | +0.012 | 0.078 | +0.015 | −3.4% |
| 3.147 | 0.072 | +0.048 | +0.027 | −0.006 | −0.001 | +0.010 | 0.078 | −0.006 | +1.6% |

The leading edges alone leave HPR Sim 9.0%, 11.1%, 10.5% and 6.4% low. Adding Wilcox's sharp-fin increment would
leave −1.0%, −0.5%, +1.2% and +5.6%. **At Mach 2.375 the 0.10 splits roughly as half leading edges, a quarter
friction and a quarter base**, with each share's size open by a factor near two. Only the edge radius sits outside
every band HPR Sim models today.

## 6. What does not fit

- **ARL's computation agrees with DREV without either large term.** It describes sharp leading edges and adiabatic
  walls [S1 pp. 8, 10], so its forebody should sit near this note's adiabatic, sharp-edged values and its base
  region carry about 0.10 more than HPR Sim's at Mach 2.375: above the +0.08 that the sharp-fin tests' upper end
  and trailing edges at vacuum allow (**Inference**). Either its grid kept an edge radius or its base reads high.
- **Mach 3.147 leaves no room.** The central sum overshoots by 0.006 there; a fin-on-base increment would need less
  friction or a smaller edge at that Mach.
- **DREV's single fits may hold a cant effect.** Fitting Table VIII's 13 single-fit C_X (Mach 1.80–3.34) with cant
  offsets reads the 4° shots 6.7 ± 2.0% above the 0° ones (**Inference**); theory gives under 1%, and DREV saw "no
  specific trends" [S6 p. 12]. If real, an uncanted model sits 0.010–0.021 below Table IX.

## What this suggests

1. **Give the comparison the fins' leading-edge radius.** The wedge buildup could add DREV's 0.004 d edge with HPR
   Sim's own rounded-edge rule: +0.044 to +0.048, the comparison's errors from −16.5%…−21.3% to about −6%…−11%.
   That is an input the reference states, not a new model.
2. **Friction faster than sound:** a cold-wall factor and per-surface Reynolds numbers would add 0.019–0.027 here;
   both apply to real rockets, whose walls also start near air temperature. Sizing on hobby flights is not done.
3. **Base drag above Mach 1.5:** Love's or Moore's finless curve runs 0.01–0.03 above 0.25/M from Mach 1.8 to 3.2,
   joining [cylinder-base-drag](cylinder-base-drag.md)'s suggested join near Mach 1.3–1.5.
4. **A fin-on-base term for sharp trailing edges** from Wilcox's t/d data; not for blunt ones until measured.
5. **The exact cone** is 0.006–0.011 below HPR Sim's nose term here; correcting it widens this gap slightly.

## Open questions

- The models' real edge radius and whether ARL's grid had one; a computation with and without it would split them.
- The sign of a blunt-based compressive wedge's effect on the body's base; no test found.
- Whether DREV's shots were turbulent from the nose (Potter's AEDC-TR-74-115 not reached: DTIC was down), and
  whether the 4°-cant offset in its single fits is real.

## Sources (read 2026-12-10; printed pages unless "PDF"; NACA, NASA and US DoD reports are public domain)

1. **S1.** V. A. Bhagwandin, J. Sahu, *Numerical Prediction of Pitch Damping Stability Derivatives for Finned
   Projectiles*, ARL-TR-6725, 2013; public release. <https://archive.org/details/DTIC_ADA592550>
2. **S2.** L. A. Mason, L. Devan, F. G. Moore, D. McMillan, *Aerodynamic Design Manual for Tactical Weapons*, NSWC
   TR 81-156, 1981; public release. <https://archive.org/details/DTIC_ADA109180>
3. **S3.** L. C. MacAllister, BRL Report 934, 1955; public release. <https://archive.org/details/DTIC_AD0068959>
4. **S4.** A. Dupuis, DRDC Valcartier TM 2002-136, 2002; Crown copyright, cite only. **S5.** Jenke, AEDC-TR-76-58,
   1976; public release. <https://archive.org/details/DTIC_ADA027027>
6. **S6.** A. D. Dupuis, W. Hathaway, DREV-TM-9703, 1997, pp. 3, 11, 12; Tables VIII, IX; Crown copyright, cite only.
7. **S7.** S. F. Hoerner, *Fluid-Dynamic Drag*, 1965, pp. 18-14, 18-15; cite only. **S8.** F. E. Gowen, E. W.
   Perkins, *Drag of Circular Cylinders for a Wide Range of Reynolds Numbers and Mach Numbers*, NACA TN 2960, 1953.
9. **S9.** S. C. Sommer, B. J. Short, NACA TN 3391, 1955. <https://www.pdas.com/refs/tn3391.pdf>
10. **S10.** Ames Research Staff, NACA Report 1135, 1953. <https://ntrs.nasa.gov/citations/19930091059>
    **S11.** E. S. Love, NACA TN 3819, 1957. <https://ntrs.nasa.gov/citations/19930084517>
12. **S12.** F. G. Moore, T. Hymer, F. J. Wilcox Jr., *Improved Empirical Model for Base Drag Prediction on Missile
    Configurations Based on New Wind Tunnel Data*, NSWCDD/TR-92/509, 1992.
    <https://archive.org/details/DTIC_ADA258753>
13. **S13.** J. R. Spahr, R. R. Dickey, NACA TN 2360, 1951. <https://ntrs.nasa.gov/citations/19930083086>
    **S14.** E. J. Saltzman, NASA TN D-1056, 1961. <https://ntrs.nasa.gov/citations/19980227195>
