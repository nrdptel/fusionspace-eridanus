# A finned body's measured normal force and center of pressure at 10° to 30°, at low speed

This note asks which public wind-tunnel tests give a finned slender body's normal-force coefficient (C_N) and center of
pressure (CP) at 10° to 30° below Mach 0.3, and works three by hand beside the two forms the simulators use. It serves
[issue #1538][i1538], the crosswind tip-off at 9.7° to 25.6°: there HPR Sim's C_N was 1.23 to 2.71 times RocketPy's. Its
form here predates [ADR-494](../decisions/0494-fins-at-large-angles.md): no stall. [The fins
note](finned-normal-force-at-angle-fins.md) has the fins alone: a pair of aspect ratio 1 gains force to 35° to 40°, one
of 3 to 17° to 24°. [hagerty-tunnel-lift](hagerty-tunnel-lift.md) and [dtic-subsonic-finner-data](dtic-subsonic-finner-data.md)
read [4] to [6] in October; the rest was read 2026-12-09. **Inference** marks this note's arithmetic.

**In short: on the one tabulated test that fits (Mach 0.118, to 17°), both forms read low: RocketPy's by 20% to 27%,
HPR Sim's by 1% to 11%.** HPR Sim's is that close because two errors cancel. Its body alone reads 36% to 66% high
there, on a body-lift coefficient 2.9 to 4.7 times what the measurement needs, and its fin term reads 22% to 30% low.
So it puts the force 0.5 to 0.7 caliber ahead of the measured CP, and RocketPy's form 0.2 to 0.3 ahead. About the
model's pivot, HPR Sim's restoring moment is 37% to 43% low and RocketPy's form 32% to 37% low. On the two worked
bodies with large fins, the fins stall between 14° and 19°. There RocketPy's form goes from 9% to 12% low at 10° to
25% to 42% high at 20° to 25°, and HPR Sim's from 3% to 7% low to 28% to 57% high. On one of them the CP moves 1.2
calibers forward from 12° to 25° and both forms end aft of it, the flattering side for a stability margin. Seven
public tests were found, five below Mach 0.3 with a moment. Past 17° below Mach 0.3, none gives a rocket with one fin
set a force and moment that read cleanly. Each worked case is one model at one speed, and two are read from plots.

## The tests found

Lengths and spans are in calibers (body diameters); a span is one fin's. Re is on the diameter. Sets have four fins.

| Ref | Model | Mach | Re | Angles | Data |
|---|---|---|---|---|---|
| [1] | 8.4 long, ogive; plate fins span 0.35, 0.51, 0.72 or none | 0.118 | 1.6 × 10⁵ | −13° to 17° | table |
| [2] | 20.0 long, 3 diameters; fins span 1.65, 4 more ahead in line | 0.16–0.21 | 1.5–1.9 × 10⁶ | −4° to 28° | plots |
| [3] | about 15 long, square payload; 2 strap-on motors | 0.22 | 4.0 × 10⁵ | −2° to 95° | coarse plots |
| [4] | Basic Finner: 10 long, cone nose, fins 1 × 1, spinning | 0.22 | 1.05 × 10⁵ | −5° to 83° | plots; C_N hidden |
| [5] | Basic Finner, in water | about 0 | 1.7–5.1 × 10⁵ | to 14° | plots |
| [6] | Estes rocket, 16 long; fins span 1.4, 4 more in line | 0.03–0.09 | crossflow ≤ 10⁴ | to 23° | plots; no moment |
| [7] | Arcas: 18.2 or 23.8 long, ogive, boattail; fins span 0.93 | 0.60–1.20 | 5.6 × 10⁵ | −3° to 21° | plots only |

- [1]: C_L, C_D and C_m at 132 ft/s: Mach 0.118, Re 1.6 × 10⁵ at sea level (Inference). Fins at + and ×. C_L ±0.03,
  C_D ±0.02, C_m ±0.002, angle ±0.2°; no wall corrections (printed pp. 5–6).
- [2]: C_N, C_m and CP at Mach 0.156 to 0.205 (Figs. 6–10); a grit trip; wall corrections; fins at +; C_N ±0.1, C_m
  ±0.2, angle ±0.1° (printed p. 4). No tables.
- [3] and [4] each have one fin set. [3] calls its data past 15° trends only (printed p. 7); [4]'s C_N at Mach 0.22
  is hidden under other symbols below about 35° (Fig. 18a). [5] and [6] are as the two notes above read them, [5]'s Re
  an inference there; on [6] that note's hand slope plus Jorgensen's body lift was within −1% to +3% of the measured
  force from 5° to 23°. [7] reports a pitch-up from about 8° to 16° at each Mach number (printed pp. 1, 4, 6).
- **Searched:** 23 logged NTRS queries, and web searches; 7 reports screened out [13]. **Not found:** any tunnel C_N
  or CP of a high-power rocket; past 17° below Mach 0.3, a rocket with one fin set whose force and moment read cleanly.

## The two forms

- **Form R, RocketPy 1.14.0 [8].** A surface's lift coefficient is its slope times the angle in radians
  (`fins/fins.py` lines 181–186, "Cl = clalpha * alpha"; `nose_cone.py` lines 469–477). The force acts across the body
  axis, at a fixed CP (`aero_surface.py` lines 148–159). No surface models a body tube.
- **Form H, HPR Sim in a flight.** The same Barrowman slopes times sin α
  ([flight](../physics/flight.md#aerodynamics-in-flight)), plus body lift η·C_dn·(A_plan/A_ref)·sin²α at the centroid
  of the body's side view, with η·C_dn = 1.2·η₄(f) at low crossflow speed ([aero](../physics/aero.md#body-lift)). No
  fin stall, no fin crossflow term. An error below is the form's value less the measured one, over the measured.

## Case 1: Cranfield's 2.35 in rocket, 0.72-caliber fins, Mach 0.118

**The model [1, Figs. 1, 2].** Diameter 2.35 in, length 19.81 in, pivot 8.5 in ahead of the base. Four plate fins: root
3.25 in, its last 1.17 in behind the base; 45° leading edge; span 1.7 in. One fin's aspect ratio is 0.71, so two
joined make 1.42 (Inference). Coefficients are on the largest cross-section, 4.337 in², and C_m on the body length
(printed p. 3). The nose is drawn, not dimensioned: a script traced the outline for a side-view area of 9.61 A_ref
(±3%), its centroid at 10.46 in, and a slender-body CP at 3.46 in. **Inputs (Inference).** Fin set: one fin 1.843, × 2,
× 1.409 = 5.19 per rad at 19.10 in. Total 7.19 per rad at 14.75 in, 6.28 calibers; fineness 8.43, η₄ 0.672, η·C_dn
0.806. The report measured 8.37 per rad and 6.37 calibers at 0° (printed p. 7), so form R starts 14% low.

**Measured [1, table, printed p. 11].** C_N = C_L cos α + C_D sin α; CP = 11.31 in − C_m × 19.81 in / C_N. Each run is
folded about its zero-lift angle (−0.37° and −0.32°) and interpolated linearly; unfolded, 10° reads 5% to 7% higher.
One C_m, printed "−I.463", is read as −0.463. No run passed 17°. At + and 15°: R = 7.19 × 0.2618 = 1.883;
H = 7.19 × 0.2588 + 0.806 × 9.61 × 0.0670 = 2.380.

| Roll | α | C_N | CP, calibers | R: C_N (error) | R: CP − measured | H: C_N (error) | H: CP − measured |
|---|---:|---:|---:|---:|---:|---:|---:|
| + | 10° | 1.670 | 6.51 | 1.255 (−24.9%) | −0.23 | 1.482 (−11.3%) | −0.52 |
| + | 15° | 2.559 | 6.51 | 1.883 (−26.4%) | −0.23 | 2.380 (−7.0%) | −0.63 |
| + | 17.4° | 2.966 | 6.52 | 2.180 (−26.5%) | −0.24 | 2.837 (−4.3%) | −0.68 |
| × | 10° | 1.577 | 6.58 | 1.255 (−20.4%) | −0.30 | 1.482 (−6.0%) | −0.59 |
| × | 15° | 2.428 | 6.49 | 1.883 (−22.5%) | −0.22 | 2.380 (−2.0%) | −0.61 |
| × | 17.3° | 2.862 | 6.44 | 2.174 (−24.1%) | −0.17 | 2.827 (−1.2%) | −0.61 |

- **Why H is close: two errors cancel (Inference).** The body alone measured C_N 0.427, 0.642 and 0.791 at 10°, 15° and
  17.6°; form H gives 0.581, 1.036 and 1.313, 36% to 66% high. What the body adds over 2 sin α needs η·C_dn of 0.17 to
  0.28 from 10° to 17.6°, not 0.806 (0.25 to 0.38 with its trip wire). The fins' share, fins on less body alone, is
  7.1 to 7.4 per rad of sin α at + and 6.6 to 7.0 at ×, against Barrowman's 5.19: 22% to 30% low.
- **The fins do not stall by 17°.** Their share is 1.27 to 1.43 times Barrowman's value, but 1.04 to 1.17 times the
  report's own fin slope at 0° (8.37 less the body's 2.01, printed p. 7): Barrowman's is 18% low before any angle.
  Fins alone of this aspect ratio gain 1.4 to 1.6 times theirs ([the fins note](finned-normal-force-at-angle-fins.md)).
- **CP.** Measured 6.35 to 6.60 calibers from 5° to 17°, both rolls: no forward move. Form H's moves 0.45 caliber
  forward by 17°, because it puts the extra force at the side-view centroid (4.45 calibers), not on the fins.
- **Moment (Inference).** About the pivot, 4.81 calibers from the tip, the restoring moment −C_m is 32% to 37% below
  the measured one on form R and 37% to 43% below on form H. Nearer in force, form H is no nearer in moment.
- **Shorter fins (span 0.51 and 0.35), 10° to 17°.** R reads 32% to 44% low with its CP 0.6 to 1.4 calibers ahead;
  H reads 5% to 19% low with its CP 0.8 to 1.3 ahead.

## Case 2: NASA's Trailblazer II model, 1.65-caliber fins, Mach 0.156

**The model [2, Figs. 3–5, printed pp. 11–13].** Diameter 2.501 in, 49.164 in to the base, three body diameters with a
flare, two strap-on motors, and four forward fins in line ahead of the aft set. Aft fins: root 4.107 in, tip 1.369 in,
span 4.116 in. The report's aspect ratio of 1.5 is one fin's, so two joined make 3.0 (Inference). Coefficients are on
0.03416 ft² and the diameter, moments about station 34.555 in (printed p. 3). **Inputs (Inference).** Body slopes sum to
2.000; forward fins 5.48 per rad at 27.80 in; aft fins 19.15 at 46.82 in. Total 26.63 per rad at 40.89 in, 16.35
calibers. Side-view area 18.46 A_ref, centroid 27.47 in; fineness 19.66, η·C_dn 0.901. Both forms leave out the
strap-on motors. Two stations come off drawing leaders; the other reading moves both CPs 0.13 caliber forward.

**Measured.** Read by script from Fig. 7(b) (printed p. 17), 34 symbols, ±0.04 in C_N and ±0.07 in C_m. CP = 34.555 in −
2.501 in × C_m/C_N. Rows are linear between the symbols either side; the 15° row spans the stall break. At 20°:
R = 26.63 × 0.3491 = 9.295; H = 26.63 × 0.3420 + 0.901 × 18.46 × 0.1170 = 11.054.

| α | C_N | CP, calibers | R: C_N (error) | R: CP − measured | H: C_N (error) | H: CP − measured |
|---:|---:|---:|---:|---:|---:|---:|
| 10° | 5.283 | 15.56 | 4.648 (−12.0%) | +0.79 | 5.126 (−3.0%) | +0.26 |
| 15° | 7.300 | 15.28 | 6.971 (−4.5%) | +1.07 | 8.007 (+9.7%) | +0.32 |
| 20° | 7.417 | 14.46 | 9.295 (+25.3%) | +1.88 | 11.054 (+49.0%) | +0.94 |
| 25° | 9.090 | 14.35 | 11.619 (+27.8%) | +2.00 | 14.226 (+56.5%) | +0.88 |

- **The fins stall.** C_N reads 7.19, 7.47, 7.19 and 7.45 at 14.2°, 16.2°, 18.2° and 20.2°, then rises 0.38 per degree
  to 28.4°. The report puts the break near 14°, and near 16° for its fins of aspect ratio 0.985 (printed p. 5). At 20°
  to 25° the fin sets carry 51% to 80% of their linear value (Inference, a bound: no fins-off run).
- **CP.** 15.5 to 15.6 calibers to 12°, then 14.35 at 25°. Form R is already 0.7 to 0.8 caliber aft at 4° to 12°, which
  fins in line behind fins would explain; that offset is not an angle effect and is not sized here.

## Case 3: Jorgensen's winged body at Mach 0.6

**The model [10, Table 1; 9, Fig. 29(b)].** A 10-caliber body with a 3-caliber ogive and two flat wing panels at
mid-body: exposed span 2.964 d each, root 3.295 d, tip 0.924 d, aspect ratio 2.81 for the pair. It is the slowest
finned case Jorgensen compares his method to, and no hobby shape. Re is 4.3 × 10⁵ on d. **Inputs (Inference).** Nose 2
per rad at 1.398 d; the two panels 62.58 per rad at 5.251 d, with the Prandtl-Glauert factor and interference factor
1.144. Total 64.58 per rad at 5.13 d. Body lift: 1.2 × 0.685 × 11.473 × sin²α at 5.468 d. **Measured:** read by script
from [10] Fig. 13(a), ±0.15 in C_N and ±0.05 d in CP. The 25° row interpolates to a point at 27.5° read from [9]
Fig. 31(a), across a change of support rig: ±0.5. Jorgensen's curve is read to ±0.6.

| α | C_N | Form R (error) | Form H (error) | Jorgensen's method [9, Fig. 31(a)] | CP | R, H: CP − measured |
|---:|---:|---:|---:|---:|---:|---:|
| 10° | 12.40 | 11.27 (−9.1%) | 11.50 (−7.3%) | 13.2 (+6%) | 5.21 d | −0.08, −0.07 |
| 15° | 16.38 | 16.91 (+3.2%) | 17.35 (+5.9%) | 19.9 (+22%) | 5.28 d | −0.14, −0.13 |
| 20° | 18.09 | 22.54 (+24.6%) | 23.19 (+28.2%) | 26.9 (+49%) | 5.36 d | −0.23, −0.21 |
| 25° | 19.85 | 28.18 (+42.0%) | 28.98 (+46.0%) | 33.6 (+69%) | 5.38 d | −0.25, −0.23 |

The measured curve breaks between 15° and 19°: C_N rises 2.80 from 11.3° to 15.2°, then 1.31 from 15.2° to 18.8°. The
CP moves aft 0.17 d, because the wing sits at mid-body. Jorgensen says his method "greatly overpredicts" here and
blames flow separating over the wing, complete above about 20° [9, pp. 39–40, 57]. His method adds a crossflow term
for the fins, and DATCOM gives a wing a curve with stall built in:
[the fins note](finned-normal-force-at-angle-fins.md#what-the-published-methods-do-with-fins-at-an-angle) has both.
On assumed hobby proportions HPR Sim's form reads 3% to 4% below Jorgensen's and RocketPy's 22% to 37% below
(Inference). Case 1 disagrees with how his form splits the force between body and fins.

## The crossflow Reynolds number

- Jorgensen's C_dn of 1.2 holds below a crossflow Reynolds number of about 2 × 10⁵; above it C_dn drops to between
  about 0.15 and 0.30 [9, pp. 15, 26, 27, Figs. 1–3]. DATCOM flags Mach under 0.4 with R_d·sin α over 10⁵
  [11, p. 4.2.1.2-6].
- **A hobby rocket is below it (Inference).** Its crossflow moves at the crosswind's speed: at 8.94 m/s (20 mph) and
  sea level's 1.46 × 10⁻⁵ m²/s, 2.3 × 10⁴ on a 38 mm tube, 3.3 × 10⁴ on 54 mm, 6.0 × 10⁴ on 98 mm, 9.3 × 10⁴ on 152 mm.
- Case 1 (2.9 to 4.8 × 10⁴) and [6] are in that regime. Case 2 is at or above critical (3.3 to 7.9 × 10⁵, tripped), so
  its body crossflow is weaker than a hobby rocket's by that rule. Case 3 runs 0.75 to 1.8 × 10⁵.

## What this suggests

1. **A reference to 17° for [the crosswind tip-off on HPR Sim's own force][m1-14b12]: Cranfield's table,** 8 runs of
   11 angles, no chart reading. HPR Sim's form should read 1% to 19% low in C_N on it, its CP 0.5 to 1.3 calibers ahead.
2. **[The cost of large angles][m1-14e] has two parts of opposite sign.** Case 1 asks for less body lift (η·C_dn 0.17 to
   0.28) and more fin force (1.27 to 1.43 times Barrowman's). Flying the crosswind flights with each would bound it.
3. **A fin term at angle has a sourced form:** DATCOM's wing curve, with stall, and the vortex-lift form in the fins
   note. NASA's tabulated fin loads (source 6 there) could pin it, alone and on a body.
4. **Where both forms flatter:** fins whose joined aspect ratio is near 3, past their stall. On case 2 at 20° to 25°,
   C_N reads 25% to 57% high and the CP 0.9 to 2.0 calibers aft. A flight-path warning could name such fins.
5. **The flight page** says no reference tells which force is nearer. Case 1 could be cited there for 10° to 17°.

## Open questions

- Does a one-fin-set rocket's CP move forward past 17° below critical Reynolds number? [1] stops; [3], [4] are coarse.
- Case 1's body lift is a fifth to a third of form H's at fineness 8.4, in the regime where Jorgensen's rule gives
  the full value. Is that the short, stepped body, or true at fineness 16 to 25? [6] agrees with form H only in total.
- Case 2 cannot split fin stall from the body's weaker crossflow, and its in-line fins and strap-on motors are unsized.
- The download from body vortices on tail fins, and a × fin set's lee panels in that wake, are in neither form.
- Not digitized: [7]'s fins-on plots past ±4°; [9] Figs. 34–36. Not read: TM X-1658, TM X-3129, NACA Rep. 1307.
- The size of any of this in a flight (the turn at tip-off, the apogee) is unbounded here.

## Sources

NASA's reports [2, 3, 7, 9, 10, 12] may be cached under `refs/` and cited, their readings committed; others as marked.

1. K. D. Harris, G. G. Appleby, College of Aeronautics Note 29, 1955.
   <https://dspace.lib.cranfield.ac.uk/handle/1826/11132>. No license shown: cite; commit only own readings.
2. C. A. Brown Jr., L. E. Putnam, NASA TN D-1786, 1963. <https://ntrs.nasa.gov/citations/19630005431>
3. J. T. Suttles, NASA TN D-2163, 1964. <https://ntrs.nasa.gov/citations/19650000798>
4. L. M. Jenke, AEDC-TR-76-58, 1976. <https://archive.org/details/DTIC_ADA027027>. Approved for public release.
5. R. F. Kermeen, Caltech report E-73.2, 1957. <https://archive.org/details/DTIC_AD0146516>. Public release.
6. Hagerty's 1975 tunnel report, as [hagerty-tunnel-lift](hagerty-tunnel-lift.md) cites it. No license: cite only.
7. J. C. Ferris, NASA TN D-4013, 1967. <https://ntrs.nasa.gov/citations/19670020050>
8. RocketPy 1.14.0, MIT. <https://github.com/RocketPy-Team/RocketPy/tree/v1.14.0/rocketpy/rocket/aero_surface>
9. L. H. Jorgensen, NASA TR R-474, 1977. <https://ntrs.nasa.gov/citations/19770026166>. Printed page = PDF page − 10.
10. L. H. Jorgensen, M. H. Howell, NASA TM X-3309, 1976. <https://ntrs.nasa.gov/citations/19760007992>
11. USAF Stability and Control DATCOM, 1978. <https://archive.org/details/DTIC_ADB072483>. Approved for public release.
12. Also read, on <https://ntrs.nasa.gov>: Jorgensen's NASA TN D-6996, TN D-7228, TM X-3310, TM X-3128 and TM X-3130.
13. Screened out: NTRS 19680013484, 19680027037, 19930088259, 19830009240, 19720014239; DTIC AD0885643, AD0501433.

[i1538]: https://github.com/nrdptel/fusionspace-eridanus/issues/1538
[m1-14b12]: ../decisions-and-roadmap.md#m1-14b12
[m1-14e]: ../decisions-and-roadmap.md#m1-14e
