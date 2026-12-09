# A body alone's normal force at 10° to 25° at low speed, and the body-lift coefficient it needs

This note asks which public wind-tunnel tests give a pointed body's normal force without fins at 10° to 25° below
Mach 0.6, and what body-lift coefficient each needs from HPR Sim's form. It follows
[the finned-body note](finned-normal-force-at-angle.md), where one body alone needed a fifth to a third of HPR Sim's
coefficient. It serves [issue #1538][i1538], the crosswind tip-off, and [issue #1347][i1347], the body lift's size and
placement. [The methods note](body-lift-below-critical-crossflow-methods.md) sets the published methods beside these
tests. Sources were read 2026-12-09. **Inference** marks this note's own arithmetic; every backed-out K is one.

**In short: no body tested is shown to need HPR Sim's full body-lift coefficient at 10° to 14°. Past that, in two
Mach 0.6 tunnels, the need follows the Reynolds number on the diameter (Re_d), not the crossflow Reynolds number.**
Of eight tests found, none is below Mach 0.3 at fineness 10 to 25 with its separation shown laminar. Three runs at
Re_d 1.0 to 2.2 × 10⁵ (Mach 0.6, fineness 10 and 12) need a coefficient that grows with angle, reaching the rule's
0.83 to 0.85 between 15° and 19.5°. The one run that goes further needs 1.00 to 1.04 from 20° to 26°, 16% to 20%
above the rule. Eleven runs at Re_d 2.3 to 6.5 × 10⁵ need 0.25 to 0.66 from 12° to 26° (one zero-shifted reading
aside), level or slowly rising with angle; on nine of them the crossflow Reynolds number never reaches 2 × 10⁵.
There HPR Sim's form reads the body alone 23% to 75% above the measured force. Three runs above 10⁶ need 0.49 to
0.58. Cranfield's body (Mach 0.12, Re_d 1.6 × 10⁵) needs 0.23 ± 0.025 from 5° to 17°, and 0.35 with its trip wire: by
Re_d it belongs with the first group, by behavior with the second, so the growing branch is not shown at a hobby
rocket's Mach number. A rocket turned 10° to 25° by an 8.94 m/s (20 mph) crosswind flies at Re_d 0.6 to 5.4 × 10⁵ on
38 to 152 mm tubes: across both groups, below any test, its own group unmeasured. With the second group's
coefficient a generic finned rocket's C_N is 6% to 26% below HPR Sim's, its center of pressure (CP) 0.2 to 1.3
calibers aft. With 1.15, just above the first group's highest 1.09, it is 5% to 12% above, the CP 0.2 to 0.3 forward.

## How the coefficient is backed out

- **HPR Sim's form.** For a body whose base is its reference area, C_N = 2 sin α + K (A_plan/A_ref) sin²α, acting at
  the centroid of the side view (A_plan). K is Jorgensen's 1.2·η: 0.81 at fineness 8.4, 0.82 at 10, 0.87 at 15, 0.90
  at 20 ([aero](../physics/aero.md#body-lift)). At Mach 0.6 its tables add up to 0.03.
- **The need.** K = (C_N − 2 sin α) / ((A_plan/A_ref) sin²α), from the measured C_N. With Jorgensen's own first term,
  sin 2α cos(α/2), it comes out 0.01 to 0.05 higher. "High" below means the form's C_N over the measured, less one.
- **Three scales.** Re_d is on the diameter and the free stream. The crossflow Reynolds number is Re_d sin α. The
  development parameter is fineness × tan α: how far, in diameters, the crossflow has moved when it reaches the base.
- **Bands.** A C_N error becomes a K error through 1/((A_plan/A_ref) sin²α), so K is rarely resolved below 10°.

## The tests found

| Ref | Body: fineness, nose | Mach | Re_d | Angles read | Data |
|---|---|---|---|---|---|
| [1] | 8.4; drawn nose, 9% waist; trip wire on and off | 0.12 | 1.6 × 10⁵ | 5° to 17° | table |
| [2] | 10.7; 3-caliber tangent ogive | 0.30 | 4.4 × 10⁵ and 3.0 × 10⁶ | 5° to 24° | plots, from pressures |
| [3] | 10.0; 2-caliber secant ogive | 0.59 | 1.0 × 10⁵ to 1.6 × 10⁶ | 9° to 20° | tables |
| [4] | 10 and 12; 3- and 5-caliber tangent ogives | 0.6 | 2.2, 4.3 and 6.5 × 10⁵ | 6° to 27° | plots |
| [5] | 13.5; 2.5-caliber tangent ogive | 0.6 | 4.3 × 10⁵ | 10° to 25° | plot |
| [6] | 14.5, 15.5, 16.5; 1.5- to 3.5-caliber ogives | 0.25 | 3.2 × 10⁵ | 12° to 25° | plots |
| [7] | first 6 calibers of 15; 2-caliber ogive | 0.3 or less | 0.2 to 4.0 × 10⁶ | 20°, 30° | pressures |
| [8] | 18.2 and 23.8; ogive, boattail; grit strip | 0.6 | 5.6 × 10⁵ | 6° to 21° | plots |

- [1]: Re_d is an inference from 132 ft/s at sea level. C_L ±0.03, C_D ±0.02, α ±0.2° (printed p. 6). The wire,
  0.028 in thick, sat 3.2 in from the tip (printed p. 5). A trace of Fig. 1 gives A_plan/A_ref 9.51 ± 2%.
- [2]: read in a public page viewer, ±0.01 in C_N. Its plotted C_N covers the first 10 calibers (Inference: its own
  local loading, integrated that far, returns the plotted values within 0.02).
- [3]: body alone B3W0F0, seven of ten Reynolds steps read from a poor scan, each C_N checked as C_m over the
  tabulated center. Stated C_N uncertainty: ±0.16 and ±0.11 at the two lowest steps (Vol. I Table 6).
- [4], [5], [8]: symbols read by script from scans, ±0.03 to ±0.10 in C_N. [4]'s reader returned 0.52 and 1.39 where
  DATCOM's table, from a sister report's test of a like body, prints 0.5 and 1.4 [9]. [6]: machine plots, ±0.1; one
  run reads +0.2 to +0.3 at zero. [7] gives the force on the first 6 calibers only. [8] is tripped and boattailed.
- **Searched:** 39 logged NTRS queries, 25 on the Internet Archive, and web searches. **Not found:** a test below Mach
  0.3 at fineness 10 to 25 with laminar separation shown; any tow-tank, water-tunnel, hobby or university test of a
  body alone at angle. Hagerty's rocket test has no fins-off run, and its total fixes K to no better than a factor
  of two at 10° to 15° ([hagerty-tunnel-lift](hagerty-tunnel-lift.md); Inference).

## What each test needs

K by angle. Two values in a cell are two test angles; a range is two readings of a plot, or several runs or bodies;
an asterisk marks a value interpolated between test angles; "none" marks no reading.

| Run | Re_d | 9°–10.5° | 11°–13.5° | 14°–16.5° | 17°–18.5° | 19°–21° | 24°–27° | HPR Sim's K |
|---|---|---|---|---|---|---|---|---|
| [3], fineness 10 | 1.0 × 10⁵ | 0.19 | 0.50, 0.67 | 0.75 | 0.85 | 0.84 | none | 0.83–0.84 |
| [3] | 1.33 × 10⁵ | 0.47 | 0.48, 0.58 | 0.62 | 0.75 | 0.85 | none | 0.83–0.84 |
| [4], fineness 12 | 2.2 × 10⁵ | 0.74 | 0.50 | 0.52–0.60, 0.88 | none | 1.03 | 1.00, 1.04 | 0.85–0.87 |
| [1], no wire (wire) | 1.6 × 10⁵ | 0.25* (0.34*) | 0.25 (0.35) | 0.24 (0.34) | 0.25 (0.35) | none | none | 0.81 |
| [3] | 2.3 × 10⁵ | 0.44 | 0.43, 0.35 | 0.34 | 0.45 | 0.57 | none | 0.83–0.84 |
| [6], three bodies | 3.2 × 10⁵ | none | 0.30–0.83 | 0.32–0.59 | 0.40–0.56 | 0.41–0.54 | 0.48–0.66 | 0.86–0.88 |
| [3] | 3.7 × 10⁵ | 0.46 | 0.50, 0.50 | 0.41 | 0.36 | 0.38 | none | 0.83–0.84 |
| [3] | 4.3 × 10⁵ | 0.46 | 0.43, 0.47 | 0.47 | 0.48 | 0.43 | none | 0.83–0.84 |
| [4], fineness 12 | 4.3 × 10⁵ | none | 0.43–0.53 | 0.45, 0.43 | none | 0.44 | 0.48, 0.56 | 0.85–0.87 |
| [5], fineness 13.5 | 4.3 × 10⁵ | 0.30–0.37 | none | 0.41–0.46 | none | none | 0.57 | 0.86–0.88 |
| [2], fineness 10.7 | 4.4 × 10⁵ | 0.25 | 0.26* | 0.25 | 0.26* | 0.26 | 0.30 | 0.83 |
| [4], fineness 12 | 6.5 × 10⁵ | none | 0.52 | 0.52, 0.50 | none | 0.57 | 0.58, 0.58 | 0.85–0.87 |
| [4], fineness 10 | 6.5 × 10⁵ | none | 0.50 | 0.50 | none | 0.52 | 0.53, 0.53 | 0.83–0.85 |
| [3], two runs | 1.2, 1.6 × 10⁶ | 0.50–0.52 | 0.49–0.54 | 0.54 | 0.54–0.55 | 0.54–0.57 | none | 0.83–0.84 |
| [2] | 3.0 × 10⁶ | 0.57 | 0.56* | 0.53 | 0.53* | 0.52 | 0.58 | 0.83 |

- **Lowest Re_d: the need grows with angle (Inference).** It passes the rule's value where fineness × tan α is 2.8 to
  3.5. Only [4]'s run goes past 20°; one more point of [4], its fineness-10 body at 2.2 × 10⁵ and 26.8°, needs 1.09.
  Near 10° nothing is resolved: [3]'s stated uncertainty is ±0.35 to ±0.52 in K there (±0.08 to ±0.12 at 19.5°), and
  [4]'s 0.74 is ±0.25. All three runs are at Mach 0.6, and both tunnels changed Re_d through pressure alone.
- **Re_d 2.3 to 6.5 × 10⁵: low, and level or slowly rising.** The 0.83 is [6]'s zero-shifted run, read raw; corrected
  it is 0.48 to 0.61. In [3], C_N near 19.5° is 1.75 at Re_d 1.0 × 10⁵, 1.17 at 3.7 × 10⁵ and about 1.4 above 10⁶.
- **The crossflow Reynolds number does not sort them (Inference).** [3]'s drop falls between Re_d 1.3 and 2.3 × 10⁵,
  where the crossflow Reynolds number is below 0.8 × 10⁵; [4]'s falls between 2.2 and 4.3 × 10⁵. In [2] it is 0.76 to
  1.8 × 10⁵ from 10° to 24° and the need is 0.25 to 0.30. [7] sorts separation by Re_d: laminar at 0.2 × 10⁶,
  transitional from 0.4 × 10⁶, turbulent above about 0.6 × 10⁶ at 20° to 35°. It says a critical value on crossflow
  speed "does not fit the available experimental evidence" (p. 1498), and that roughness and stream turbulence would
  probably lower its boundaries. Its laminar run needs 0.88 to 1.00 at 30°, the others 0.18 to 0.50.
- **Cranfield [1].** One K fits each run from 5° to 17°, both signs: 0.23 ± 0.025 with no wire, 0.35 ± 0.025 with it.
  The no-wire row at −13° alone sits apart, at 0.11 ± 0.06. At 17° the band from the stated errors is ±0.04, at 10°
  ±0.11. Its fineness × tan α reaches only 2.6, where the laminar runs need 0.50 to 0.75. A transitional boundary
  layer would explain both the level and the wire's rise toward the turbulent 0.5; so might its low Mach number, its
  waist, its strut and tail wire, or the open jet. These data do not say which.
- **Where the force acts (Inference).** Where K is low, the part above 2 sin α acts aft of the side view's centroid: by
  0.3 to 1.7 calibers in [1], 1.6 to 2.8 in [2] at the low Re_d, 0.7 to 1.5 in [3] above 10⁶. In [4]'s laminar run it is
  within 0.5 caliber of the centroid from 12° up.
- **The tripped Arcas bodies [8]** need 0.70 to 0.80 from 8° to 17°, and the longer one 0.90 at 21°, if the boattail's
  negative lift is as HPR Sim computes it; they need 0.41 to 0.59 from 8° to 17° if the boattail loses nothing. Force
  alone cannot say which; measured CP fits the latter better ([body-excess-moment-term](body-excess-moment-term.md)).
- **DATCOM's own check [9]** (Table 4.2.1.2-B, 36 rows, 12 of them a body of revolution, none below Mach 0.6): at Mach
  0.6 and Re_d 6.5 × 10⁵ the calculated C_N is 19% to 21% above test at 10°, 20° and 30°, on one-decimal values. Its
  text (p. 4.2.1.2-6) warns of, and omits, a fall in crossflow drag once R sin α passes 10⁵ at crossflow Mach ≤ 0.4.
- **Along one body (Inference).** [2] measured the load along the body (Fig. 7, printed pp. 21–23). At Re_d 4.4 × 10⁵
  the local crossflow drag coefficient is 0.10 to 0.24 half a caliber behind the nose and 0.38 to 0.69 at 8 to 10
  calibers, at 10° to 20°. At 3.0 × 10⁶ it is 0.57 to 0.85 from 3.5 calibers back. The nose carries 2 sin α within 10%
  at both. The report estimates, without measuring it, that separation starts where x/d × tan α is 1.0 to 1.7
  (Fig. 9(a), printed p. 25). On this one body, then, the force builds up along the length.
- **Beside [the published methods](body-lift-below-critical-crossflow-methods.md) (Inference).** The steady form HPR
  Sim uses was checked by its authors mostly at Mach 2 on long bodies. A started cylinder's measured drag history,
  laid along the body, gives a band that holds the need of [3]'s two runs or sits up to 0.16 above it, and sits 0.03
  to 0.36 above [4]'s. It is two to four times Cranfield's need. No method read says when the low 0.25 to 0.66 applies.

## What it means for a hobby rocket

- **Which group (Inference).** At an angle α set by a crosswind w, Re_d = w d / (ν sin α). At 8.94 m/s and sea level:

| Diameter | Crossflow Reynolds number | Re_d at 10° | 15° | 20° | 25° |
|---|---|---|---|---|---|
| 38 mm | 2.3 × 10⁴ | 1.3 × 10⁵ | 0.9 × 10⁵ | 0.7 × 10⁵ | 0.6 × 10⁵ |
| 54 mm | 3.3 × 10⁴ | 1.9 × 10⁵ | 1.3 × 10⁵ | 1.0 × 10⁵ | 0.8 × 10⁵ |
| 98 mm | 6.0 × 10⁴ | 3.5 × 10⁵ | 2.3 × 10⁵ | 1.8 × 10⁵ | 1.4 × 10⁵ |
| 152 mm | 9.3 × 10⁴ | 5.4 × 10⁵ | 3.6 × 10⁵ | 2.7 × 10⁵ | 2.2 × 10⁵ |

  The tunnels put the change between 1.3 and 4.3 × 10⁵. A 38 mm rocket sits at or below that band, a 54 mm one below
  it from 15° up, and 98 and 152 mm ones inside it or above. No test is below Re_d 1.0 × 10⁵, where the two small
  ones are from 15° or 20° up. A real rocket has rail buttons and joints, and flies in free air: its group is unknown.
- **Size and sign (Inference).** Two invented rockets: A, fineness 15, a 3-caliber ogive, fins of 9.62 per radian at
  13.74 calibers, margin 1.75; B, fineness 20, a 4-caliber ogive, fins of 14.37 per radian at 18.39, margin 2.00.
  Each cell is C_N over HPR Sim's, then the CP's move in calibers (+ aft), with K at the centroid:

| Rocket, body term | 10° | 15° | 20° | 25° |
|---|---|---|---|---|
| A, K = 0.25 | 0.87, +0.46 | 0.82, +0.61 | 0.78, +0.72 | 0.74, +0.80 |
| A, K = 0.60 | 0.94, +0.18 | 0.92, +0.23 | 0.90, +0.27 | 0.89, +0.29 |
| A, K = 1.15 | 1.06, −0.17 | 1.08, −0.21 | 1.10, −0.23 | 1.12, −0.24 |
| B, K = 0.25 | 0.87, +0.72 | 0.82, +0.96 | 0.78, +1.14 | 0.74, +1.28 |
| B, K = 0.60 | 0.94, +0.31 | 0.92, +0.40 | 0.90, +0.46 | 0.88, +0.50 |
| B, K = 1.15 | 1.05, −0.22 | 1.07, −0.28 | 1.08, −0.31 | 1.10, −0.33 |

  A smaller body term lowers the turning force and moves the CP aft, so the margin reads larger: if the smaller term
  were wrong, that is the flattering side. Rocket B's margin at 20° is 0.22 caliber on HPR Sim's form, 0.68 to 1.37
  with K of 0.60 to 0.25, and −0.08 with 1.15. Placing the force as far aft as measured adds 0.1 to 0.4 caliber.
- **The gap to RocketPy.** On rocket A, HPR Sim's C_N is 1.23 to 1.51 times RocketPy's form (slopes times α, no body
  term) from 10° to 25°. With K of 0.25 to 0.60 that would be 1.06 to 1.35 (Inference).

## What this suggests

1. **[The aero page's body-lift note](../physics/aero.md#body-lift)** says the crossflow drag falls past a crossflow
   Reynolds number of about 2 × 10⁵. Nine runs here need 0.25 to 0.66 below that number; Re_d of 1.3 to 4.3 × 10⁵ marks
   the fall better (Inference). The page could say so, and that at Mach 0.25 to 0.6 its body then reads 23% to 75% high.
2. **[The cost of large angles][m1-14e] can be bounded from both sides** by flying the crosswind flights with K of 0.25
   and of 1.15. The bodies tested need 0.2 to 1.1 from 9° to 27°; a rocket's probably lies between (Inference).
3. **A tabulated body-alone reference:** [3]'s Reynolds sweep (public release; readings may be committed). HPR Sim's
   form should read 2% low to 52% high on it from 9° to 20°.
4. **A rule is not yet warranted.** One with two branches on Re_d would fit the Mach 0.6 tests. But its switch point
   is bracketed only at 1.3 to 2.3 × 10⁵ in one tunnel and 2.2 to 4.3 × 10⁵ in the other, Cranfield's body sits low at
   1.6 × 10⁵, and a rocket's side of it is unknown. A switch that picks the low value wrongly errs on the flattering
   side. A measured body alone at Mach 0.1 and fineness 15 to 20, smooth and tripped, would settle it.

## Open questions

- Do the laminar runs' growth and overshoot hold below Mach 0.3, at fineness 15 to 25, and past fineness × tan α of
  5.9, a long rocket's at 20°? Is Cranfield's low, level need transitional flow, or its waist and rig?
- Jorgensen calls the Mach 0.6 C_N that [4] measured on a third body "believed to be erroneous" [5, p. 25]. Whether
  that reaches the two bodies read here is unknown. The symbols of [5]'s Fig. 22(a) have no tabulated check.
- Not reached: Lamont and Hunt (J. Fluid Mech. 76, 1976; laminar, low speed, paywalled); Hauer and Kelly, NAVORD 3529
  (7-caliber bodies at Mach 0.26). Not read: three Reynolds steps of [3]; DTIC ADA048370; NACA RM L57F25; NASA
  TN D-650. NACA TN 2911's fuselage was screened out: its strut tares were left in.

## Sources

NASA reports are US government works and may be cached under `refs/`; others as marked. Only readings are committed.

1. K. D. Harris, G. G. Appleby, College of Aeronautics Note 29, 1955.
   <https://dspace.lib.cranfield.ac.uk/handle/1826/11132>. No license shown: cite; own readings only.
2. B. E. Tinling, C. Q. Allen, NASA TN D-1297, 1962. <https://hdl.handle.net/2027/uiug.30112106637561>. Read in the
   public viewer; not on NTRS; nothing cached. Printed page = viewer sequence − 2.
3. G. R. Gomillion, AEDC-TR-75-125, Vols. I and II, 1976. <https://archive.org/details/DTIC_ADB010053>,
   <https://archive.org/details/DTIC_ADB010054>. Approved for public release. Vol. II printed page = PDF page − 1.
4. L. H. Jorgensen, E. R. Nelson, NASA TM X-3128, 1974. <https://ntrs.nasa.gov/citations/19750004825>. Figs. 23, 25.
5. L. H. Jorgensen, NASA TR R-474, 1977. <https://ntrs.nasa.gov/citations/19770026166>. Printed page = PDF page − 10.
6. R. L. Kruse, E. R. Keener, G. T. Chapman, G. Claser, NASA TM-78533, 1979.
   <https://ntrs.nasa.gov/citations/19790021975>. Figs. 19, 21, 23. Printed page = PDF page − 4.
7. P. J. Lamont, AIAA Journal 20(11), 1982, pp. 1492–1499; NASA's copy <https://ntrs.nasa.gov/citations/19990027291>.
8. J. C. Ferris, NASA TN D-4013, 1967. <https://ntrs.nasa.gov/citations/19670020050>. Figs. 7, 9.
9. USAF Stability and Control DATCOM, 1978, section 4.2.1.2. <https://archive.org/details/DTIC_ADB072483>. Approved
   for public release. Table 4.2.1.2-B is PDF p. 870; its test values are from NASA TM X-3129.

[i1538]: https://github.com/nrdptel/fusionspace-eridanus/issues/1538
[i1347]: https://github.com/nrdptel/fusionspace-eridanus/issues/1347
[m1-14e]: ../decisions-and-roadmap.md#m1-14e
