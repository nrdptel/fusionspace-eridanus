# Where low-aspect-ratio fins stop gaining normal force

This note is the fins' half of [finned-normal-force-at-angle](finned-normal-force-at-angle.md), which says what it
suggests. It reads the measured normal force of low-aspect-ratio plates and wings at 10° to 30° and past stall, at
low speed, and sets it beside the slope × angle term both simulators use for a fin. Sources were read 2026-12-09.
**Inference** marks this note's own arithmetic. A is the aspect ratio of two fin panels joined root to root: span
squared over area.

**In short: a fin pair of aspect ratio 1 keeps gaining normal force to 35° to 40°, one of 2 to 18° to 30° (one delta
35°), and one of 3 only to 17° to 24°.** That is 17 wings in four reports and 22 tabulated stall angles in a fifth,
at chord Reynolds numbers of 0.3 to 2.2 million where one is stated. Past the peak the force dips 0% to 17% (A = 2
and 3; that delta 33%) or drops 18% to 38% (A = 1 to 1.5), then recovers to 1.0 to 1.4 broadside. A slope × angle
term with no stall reads **low by 13% to 45% at A = 1**, +14% to −30% at A = 2 up to 20°, and **high by 3% to 16% at
10° and 56% to 100% at 25° at A = 3**. On a body, two fins stalled 4° to 6° sooner. No row with a stated Reynolds
number is below 0.3 million, and no plate is described as square-edged.

## Measured low-aspect-ratio wings and plates

Every value is C_N on the wing's own area. "Ratio" is measured C_N over k·α (α in radians), k being the slope both
simulators use: Diederich's 2πA / (2 + √(4 + (βA / cos Γ)²)), Γ the mid-chord sweep, β = √(1 − M²) at the test's
Mach number. Above 1 the wing beats the linear term (vortex lift); below 1 it has stalled.

| Source | Planform, section | A | Re, 10⁶ | Stops rising | Peak C_N | Then | Ratio at 10/15/20/25° |
|---|---|--:|--:|--:|--:|---|---|
| [1] Fig. 3 | rectangle, flat plate | 2.0 | 0.3 | 18° to 20° | 0.93 | −9% at 30° | 1.30/1.22/1.02/0.76 |
| [1] Fig. 3 | same | 1.5 | 0.35 | 23° | 1.09 | −22% at 27° | 1.42/1.42/1.41/0.99 |
| [1] Fig. 3 | same | 1.25 | 0.4 | 30° | 1.37 to 1.40 | about −25% at 33° | not read (curves overlap) |
| [1] Fig. 3 | same | 1.0 | 0.4 | 39° | 1.71 | −38% | 1.62/1.68/1.79/1.82 |
| [1] Fig. 3 | same | 0.5 | 0.6 | 45° | 1.73 | −6% at 51° | 2.24/2.49/2.72/2.94 |
| [1] Fig. 34 | rectangle, flat plate | 1.0 | not given | 40° | 1.72 | about −36% | 1.44/1.58/1.72/1.76 |
| [1] Fig. 34 | rectangle, flat plate | 2.98 | not given | 20°, then flat | 0.80 | no fall | 0.97/0.84/0.68/0.55 |
| [4] Fig. 17(d) | rectangle, beveled plate | 1.0 | 2.2 | past 30° | 1.34 at 30° | not reached | 1.30/1.44/1.60/1.64 |
| [5] Figs. 3, 4 | taper 0.5, NACA 64A010 | 2.0 | 1.5 to 2.2 | 22.5° | 0.95 | −17% at 30° | 0.88/0.98/0.95/0.81 |
| [5] Figs. 3, 4 | taper 0.5, NACA 64A010 | 3.0 | 1.5 to 2.2 | 18° | 0.86 | −17% at 28° | 0.93/0.90/0.70/0.50 |
| [5] Figs. 3, 4 | delta, NACA 0005 | 2.0 | 1.5 to 2.2 | 35° | 1.57 | −33% at 45° | 1.03/0.96/1.11/1.14 |
| [6] p. 208 | delta, 3.1% wedge-flat | 1.0 | 0.9 | 35° | 1.08 | −18% at 40° | 1.15/1.31/1.39/1.48 |
| [6] p. 216 | delta, 3.3% | 2.0 | 0.9 | 24° to 30° | 1.18 | −17% at 40° | 0.98/1.06/1.09/1.04 |
| [6] p. 224 | delta, 3.6% | 3.0 | 0.9 | 22° to 24° | 0.97 | −7% at 40° | 0.86/0.83/0.78/0.64 |
| [6] p. 232 | clipped delta, 3.1% | 0.67 | 1.05 | 30° | 1.13 | −18% at 40° | 1.50/1.85/2.07/2.18 |
| [6] p. 240 | clipped delta, 3.6% | 1.33 | 1.05 | 24° | 1.20 | −18% at 35° | 1.46/1.58/1.59/1.40 |
| [6] p. 248 | clipped delta, 3.6% | 2.0 | 1.05 | 18° | 1.01 | −3% at 24° | 1.43/1.30/1.07/0.83 |

After the dip every curve followed far enough climbs again: [1] A = 2 to 1.04 at 53°; [5] to 1.00 and 1.02 at 50°;
[6] to 1.00, 1.10, 1.11, 1.00, 1.25 and 1.37 at 90° (fins in table order). How each source was read:

- **Winter, NACA TM 798 [1].** 24 flat plates (counted in Table I, p. 21; 9 rectangular), 3.5 mm brass with one edge
  beveled on the suction side, at 28 m/s; Re 0.3 to 1.7 million on the longest chord, and the report finds flat
  plates nearly independent of it (p. 3). **Only plate sizes are tabulated; every force is plotted.** Fig. 3 plots
  c_n (a normal-force coefficient) for the rectangles; Fig. 34 replots other laboratories' plates to 90°. Values
  are the centers of the plotted markers, found by script on the 300 dpi scan and placed on the detected grid
  lines: read from Figs. 3 and 34, ±0.02 in c_n and ±0.3°. Curves were told apart by eye from marker type, a risk
  the figure does not bound; the A = 1.5 row's fall and its 25° ratio rest on two such markers. Per-plate Re is
  **Inference** from 500 cm², A and 28 m/s. The bevel acts as camber: c_n is not zero at 0° (the merged curves span
  0.03 to 0.12 there). An offset of 0.05 would make the 10° ratios read 0.11 (A = 2) to 0.37 (A = 0.5) high
  (**Inference**).
- **Zimmerman, NACA TR 431 [2].** Clark Y wings (11.7% thick, cambered), Re 0.86 million (p. 4). Table IX (p. 12)
  **tabulates** 22 wings' maxima (counted); forces against angle at 0° yaw are only plotted. Rectangular tips,
  A = 3, 2, 1.5, 1.25, 1.0, 0.75, 0.5: largest resultant-force coefficient 1.21, 1.18, 1.16, 1.18, 1.56, 1.72, 1.58
  at 17°, 20°, 23°, 25°, 40°, 44°, 43° from the chord line, within 5° of the flat plates at each A both tested. No
  ratio is given: the camber puts zero lift near −5° (Table III), and the table gives lift and resultant only.
- **Lamar, NASA TR R-428 [4].** A thin plate, edges beveled both sides, transition grit, Mach 0.2 (p. 16).
  Fig. 17(d) (p. 56) plots α against C_L: 25 points by ring-template match on the deskewed scan, read from the
  figure, ±0.005 and ±0.15°. C_N = C_L / cos α is **Inference** from the report's finding that drag follows zero
  leading-edge suction (p. 18). Against the plate's own slope (1.54 per radian, fit to 12.5°): 1.25/1.39/1.54/1.59.
- **Koenig, NASA Memo 2-27-59A [5].** Semispan wings on a wall, 0° to 180°, plots only (Fig. 3 drag, Fig. 4 lift,
  pp. 10 to 15): read from the figures, ±0.006 and ±0.3°. C_N = C_L cos α + C_D sin α with C_D interpolated onto
  the lift angles, about ±0.05 across stall, where circles overlap; a second reading found four the first missed.
  Against each wing's first-point C_L/α (2.17 per radian at 5.4°, 3.09 at 8.1°) the tapered wings read
  1.05/1.17/1.14/0.97 and 1.01/0.98/0.76/0.54.
- **Allen, NASA TM-2001-210652 [6].** 12 fins (counted, Table 1, p. 10): swept leading and unswept trailing edges
  (Fig. 11, p. 267), wedge edges with a flat between, no transition strips (p. 3), each on a flat plate as a fin
  alone to 95°. **Tabulated** normal force on fin area; the rows are the Mach 0.60 blocks (its slowest), read by OCR
  of 300 dpi page images, every row parsing to its 7 numbers. Re is **Inference** from 2.7 million per foot (p. 5)
  and Table 2's mean chords. Two blocks are headed Mach 0.59; with it five cells move by 0.01. Near 0° five of the
  six lift less than k: the ±2° secants are 0.94, 1.76, 2.05, 0.71, 1.90 and 2.96 per radian against k of 1.34,
  2.50, 3.42, 1.01, 1.94 and 2.72 (cause not found; see open questions).
- **Polhamus, NASA TN D-3767 [3]** gives the cause and a form for sharp-edged deltas: lift is K_p sin α cos²α +
  K_v cos α sin²α, K_p the small-angle slope and K_v 3.14 to 3.45 for A = 0 to 4 (p. 10); tests follow it to about
  25° for A = 0.5 to 1.5 and fall below it past about 18° at A = 2 (p. 11). Lamar adds the side edges: a rectangle
  of A = 1 totals K_v 2.91 (p. 13). With K_p = k that gives C_N = k sin α cos α + 2.91 sin²α and ratios of
  1.32/1.46/1.58/1.68 (**Inference**), within 0.04 of his measured plate.
- **Mueller, RTO-EN-9 [7]**, the only source below Re 0.3 million: 1.93%-thick plates of A = 1 to 6 at Re 60,000 to
  200,000 (Table 1, p. 8-9). Plots only, symbols overlapping, not read here. Its text reports no abrupt stall at
  low aspect ratio: lift reached a plateau, then held or rose (p. 8-18).

The table by aspect ratio (range over its rows; the linear term's error is 1/ratio − 1, plus means too high):

| Pair's A | Rows | Ratio at 10° | 15° | 20° | 25° | Linear term's error |
|--:|--:|--:|--:|--:|--:|---|
| 1 | 4 | 1.15 to 1.62 | 1.31 to 1.68 | 1.39 to 1.79 | 1.48 to 1.82 | −13% to −38% at 10°, −32% to −45% at 25° |
| 2 | 5 | 0.88 to 1.43 | 0.96 to 1.30 | 0.95 to 1.11 | 0.76 to 1.14 | +14% to −30% at 10°, +32% to −12% at 25° |
| 3 | 3 | 0.86 to 0.97 | 0.83 to 0.90 | 0.68 to 0.78 | 0.50 to 0.64 | +3% to +16% at 10°, +56% to +100% at 25° |

At A = 2 the split at 25° is by planform: the two deltas hold 1.04 and 1.14, the rectangle and the two taper-0.5
wings fall to 0.76 to 0.83. At 10° the wedge-edged taper-0.5 fin reads 1.43 and the round-nosed one 0.88.

## What the two simulators assume

- **RocketPy 1.14.0 [8]:** the fin set's Barrowman slope times the angle in radians, with no stall, vortex term or
  limit on the angle (`fins/fins.py` lines 181 to 186).
- **HPR Sim (commit 5fd20286):** one panel's slope is 2π s²/A_ref over 1 + √(1 + (β s²/(A_fin cos Γ))²), the same k
  (`FinGeometry::slope_at`, `crates/hpr-aero/src/fins.rs`). The set multiplies it by the fin count's sum and by K_T(B)
  = 1 + r/(s + r), and the flight engine scales the result by sin α / α (`fin_scale`,
  `crates/hpr-sim/src/dynamics.rs`; [flight](../physics/flight.md#aerodynamics-in-flight)). No stall, no vortex lift.
- **The two differ by far less than either differs from the data.** sin α / α is 0.995, 0.989, 0.980 and 0.969 at
  10°, 15°, 20° and 25°, so HPR Sim's fin term is 0.5% to 3.1% below RocketPy's. Both read low for pairs of A near 1
  and high for A near 3 past 15°.

## The fin on a body

Fin-alone curves transfer only through the fin's local angle, which on a body is larger than the body's angle until
the fin stalls. Allen [6] also weighed each fin on a 3-inch body, one pair in the horizontal plane at roll 0, to
about 22° at Mach 0.60 (Table 4, pp. 84 to 144; r/(s + r) of 0.50, 0.33, 0.25). The fin's load on the body over its
load alone at the same angle is 1.57, 1.38, 1.21, 1.65 and 1.27 at 10° for A = 1, 2, 3, 0.67 and 1.33, against
K_T(B) of 1.50, 1.33, 1.25, 1.50 and 1.33; at 20° it is 1.41, 1.22, 0.98, 1.40 and 1.07. So the upwash gain is K_T(B)
within 10% at 10° and fades by 10% to 19% by 20°. Stall comes sooner on the body: the A = 3 delta peaks at 18° there
against 22° to 24° alone, the taper-0.5 A = 2 fin at 13.5° against 18° (and it alone carries less on the body than
off it, 0.88 at 10°). Measured fin load over K_T(B)·k·α, the simulators' whole fin term, at 10/15/20°: 1.20/1.30/1.31
for A = 1, 1.65/1.84/1.93 for A = 0.67, 1.39/1.37/1.28 for A = 1.33, 1.02/1.03/1.00 for the A = 2 delta,
1.01/0.81/0.61 for the A = 2 taper-0.5 fin and 0.83/0.80/0.61 for A = 3. That is the load on the fin, not the lift it
induces on the body. Missile DATCOM lists the same pieces: a fin-alone curve with a potential and a viscous part,
body upwash and the body vortices ([9] Table 29, p. 99; Table 33, p. 102). How it combines them was not read.
**Not covered by anything read here:** a rolled (×) fin set, whose lee panels sit in the body's vortex wake, and
any fin-on-body load below Mach 0.6.

## What the published methods do with fins at an angle

- **Jorgensen's finned-body form [10, eq. 5.3, p. 37].** C_N = slope·sin α·cos α plus a crossflow term. In it a round
  body with flat fins across the flow counts (3/2)(s/r − 1/3) times the bare body [10, eq. 2.27, p. 20], s the
  half-span and r the radius. So exposed fin area counts 1.5 times body side-view area (**Inference**), a fin
  coefficient of 1.8 against the cylinder's 1.2. He uses 1.2 at every crossflow Mach number for winged sections (p. 38).
- **On hobby proportions (Inference, an assumed example):** a 15-caliber body, 3-caliber ogive, four fins of root 1.5,
  tip 0.75 and span 1 caliber (A = 1.78). The fins add 24% to the body's crossflow term. Against his form, HPR Sim's
  flight form reads 3% to 4% low at 10° to 25° and RocketPy's 22% to 37% low.
- **His own verdict at Mach 0.6 [10, pp. 39 to 41]:** on a wing of A = 2.81 the scaled linear term alone matches the
  measured C_N only to about 10° or 15°, and adding the crossflow term "greatly overpredicts".
- **DATCOM [11].** Section 4.3.1.3 sums the nose's force, the exposed wing's nonlinear force (section 4.1.3.3) times
  the interference factors, and a download from the body's vortices. The wing's curve is C_Nα·sin 2α/2 +
  C_Nαα·sin α·|sin α|, with C_Nαα set from the wing's maximum lift, so stall is built in (eq. 4.1.3.3-a). Its table of
  9 wings of aspect ratio 0.25 to 6 near Mach 0.1 to 0.2 prints an average error of 3.7% (Table 4.1.3.3-A). The
  wing-body method has no accuracy table and no CP method at angle (section 4.3.2.3 is listed as a future
  addition). In its one sample, at Mach 0.2, the vortex term takes 3.7%, 8.4% and 11.6% off the lift at 8°, 12° and
  16°. Neither simulator has that term.
- **Side force.** Jorgensen reports a side force between about 20° and 60° at subsonic and transonic speed, up to
  about 40% of the normal force at Mach 0.6 behind a fineness-5 nose and almost none behind a fineness-3 nose
  [10, ch. 7, pp. 52 to 55].

## Open questions

- Below Re 0.3 million only [7]'s text applies. **Not reached:** Torres and Mueller, AIAA J. 42(5), 2004, and
  Pelletier and Mueller, J. Aircraft 37(5), 2000 (publisher's paywall). Not read: Bartlett and Vidal (1955);
  Hoerner, Fluid-Dynamic Lift.
- Not digitized: [2]'s 0°-yaw curves, [4] Fig. 14 (A = 2, four edge shapes, to 20°), [7] Figs. 34 and 37.
- Allen's deltas lift 30% to 40% less than k within ±2° alone, yet on the body at 4° all six fins sit within −21% to
  +23% of K_T(B)·k·α. Wedge section, plate boundary layer or balance zero? The report does not say.
- Edge shape: no source tests a square-edged plate 2% to 6% thick, the usual hobby fin.
- Mach: [6] is at 0.6 with β = 0.8 in k; [1] (Mach 0.08, **Inference** from 28 m/s) and [4] (Mach 0.2) agree with it
  in sign at each A, which bounds the Mach effect on the ratio to the spread shown and no better.
- Size of the effect on a flight is **unbounded here**: more fin force at angle (A near 1) moves the center of
  pressure aft and turns the rocket into the wind faster; less (A near 3 past 15°) does the reverse.

## Sources

Sources 2 to 6 and 10 are US government works: cache under `refs/`, cite, commit readings.

1. Winter, NACA TM 798 (1936). <https://ntrs.nasa.gov/api/citations/19930094619/downloads/19930094619.pdf>.
   A NACA translation of a German paper: cite and measure its figures, cache under `refs/`, do not commit the scan.
2. Zimmerman, NACA TR 431 (1932). <https://ntrs.nasa.gov/api/citations/19930091504/downloads/19930091504.pdf>
3. Polhamus, NASA TN D-3767 (1966). <https://ntrs.nasa.gov/api/citations/19670003842/downloads/19670003842.pdf>
4. Lamar, NASA TR R-428 (1974). <https://ntrs.nasa.gov/api/citations/19740026346/downloads/19740026346.pdf>
5. Koenig, NASA Memo 2-27-59A (1959). <https://ntrs.nasa.gov/api/citations/19980228368/downloads/19980228368.pdf>
6. Allen, NASA TM-2001-210652 (2001). <https://ntrs.nasa.gov/api/citations/20010020654/downloads/20010020654.pdf>.
   Its tabulated values could be a cited fixture.
7. Mueller, RTO-EN-9 paper 8 (1999), DTIC ADP010760, marked approved for public release. Read at
   <http://web.archive.org/web/20230328144702id_/https://apps.dtic.mil/sti/pdfs/ADP010760.pdf>. Cite only.
8. RocketPy 1.14.0, MIT. <https://github.com/RocketPy-Team/RocketPy/tree/v1.14.0/rocketpy/rocket/aero_surface>
9. Blake, Missile DATCOM User's Manual, AFRL-VA-WP-TR-1998-3009 (1998), approved for public release.
   <https://archive.org/details/DTIC_ADA344707>. The methods it cites were not read.
10. Jorgensen, NASA TR R-474 (1977). <https://ntrs.nasa.gov/citations/19770026166>. Printed page = PDF page − 10.
11. USAF Stability and Control DATCOM, 1978 (R. D. Finck, McDonnell Douglas), a contractor's report that DTIC marks
    approved for public release: cite, cache under `refs/`. <https://archive.org/details/DTIC_ADB072483>
