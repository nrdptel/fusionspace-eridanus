# Published methods for a body's crossflow force at 10° to 25°, beside the low-speed tests

This note reads the published ways of predicting the viscous part of a body's normal force at 10° to 25°, and sets
each beside the body-alone tests in [the tests note](body-lift-below-critical-crossflow.md). It asks whether a method
that lets the crossflow develop along the body explains why short bodies need less than HPR Sim's coefficient. The
terms are that note's: K is the coefficient on (A_plan/A_ref) sin²α, 1.2·η in HPR Sim
([aero](../physics/aero.md#body-lift)), and "the need" is the K a measured force asks for. Sources were read
2026-12-09. **Inference** marks this note's own arithmetic, which is every computed K below.

**In short: the steady form HPR Sim uses was checked by its authors at low speed on one short body, where it read
high, and none of the alternatives read here fits all the tests.** Allen and Perkins checked it at Mach 1.98 on
bodies of fineness 13 and 21, and from Mach 0.4 on one body of fineness 9.9. USAF DATCOM rates it within ±10% only
for fineness of about 20 or more. A cylinder's measured drag after a start from rest, laid along the body, gives a
band. The three Mach 0.6 test runs at Re_d 1.0 to 2.2 × 10⁵ need a coefficient inside that band or up to 0.16 below it
on a fineness-10 body from 9° to 19.5°, and 0.03 to 0.36 below it on a fineness-12 body. The band is two to four
times what Cranfield's body needs from 12.5° to 17.5°. Kelly's turbulent level, 0.35 in place of 1.2, gives 0.27 to
0.55 inside his stated range. That is within the 0.25 to 0.66 that eleven test runs at Re_d 2.3 to 6.5 × 10⁵ need, but
it rises with angle faster than they do. Hopkins's start station leaves about 0.09, a tenth of HPR Sim's coefficient.
On a fineness-20 body the methods span 0.09 (Hopkins's form, fitted to fineness 4.0 to 12.5) to 1.67 (Kelly's laminar
level at 10°, the last angle inside his range).

## The steady form, and what its authors say of it

- **The form.** Each station carries a steady cylinder's crossflow drag: K = η·C_dn at every angle, acting at the side
  view's centroid. C_dn is 1.2 below the critical crossflow Reynolds number, and η is a finite cylinder's drag over an
  infinite one's, measured at one Reynolds number, 88,000 [1, printed p. 12].
- **Its checks.** Two ogive bodies of fineness 21.1 and 13.1 at Mach 1.98, and the same two bodies at 90° at Mach 0.3
  to 0.7, whose measured crossflow drag the comparison uses [2, printed p. 9, Figs. 7 to 10]. The fit is called good
  for the longer body and poorer for the shorter. The first report [1] compares one blunt-based body of fineness 9.9
  from Mach 0.4 up. Read off its Fig. 8(a) (±0.03 in C_L), the viscous part is 0.49 to 0.55 at 12° to 18° where the
  method uses 0.82 (Inference). That takes the report's own potential term, 0.019 per degree for a base 0.54 of the
  largest section; with 2 sin α, as the tests note defines the need, the same readings give 0.12 to 0.22.
- **Its stated limit.** The reports draw the analogy themselves: the flow along the body develops as a cylinder's
  does in time after a start from rest, and near the nose it "will not have had sufficient time" to separate fully
  [3, printed p. 9]. Crossflow Reynolds numbers of 2 to 5 × 10⁵ might give erratic forces, the first report says
  [1, printed p. 11].
- **DATCOM's rating [4].** "Accurate to within ± 10 percent" for fineness of about 20 or more, worse as fineness
  falls (p. 4.2.1.2-1). For low angles it recommends its Methods 1 and 2 over Jorgensen's (p. 4.2.1.2-6).
- **Jorgensen [5]** names the analogy, takes the steady value, and says of the laminar case that "this difference is
  not studied in this report" (printed p. 8). He fits η·C_dn to forces measured at about 45° to 60° on bodies of
  fineness 10 and 12, at crossflow Mach 0.4 to 1.6 (printed p. 17). **Missile DATCOM** uses his term, with no
  build-up [6, printed pp. 45, 49].
- **Kelly [7]** opens by saying the steady form "grossly overestimates the effects of viscous cross flow at low
  subsonic speeds" (p. 549).

## A cylinder started from rest

Drag coefficient against the distance moved, in diameters. On a body at angle α this note takes that distance at
station x as (x/2r) tan α, with r the local radius, so at the base it is fineness × tan α. With the full diameter in
place of 2r, the K values in the later tables change by up to 0.02 on a 3-caliber nose and 0.12 on a 5-caliber one.
Every history is below the critical Reynolds number; each value in this table is this note's reading of a plot.

| Distance, diameters | 0.5 | 1.0 | 1.5 | 2.0 | 2.5 | 3.0 | 4.0 | 5.0 | 8.0 | 12.0 |
|---|---|---|---|---|---|---|---|---|---|---|
| Schwabe, Re about 580 [8] | 0.20 | 0.82 | 1.47 | 1.76 | 1.86 | 1.90 | none | none | none | none |
| Sarpkaya 1966, as redrawn in [5] | 0.41 | 0.75 | 1.02 | 1.23 | 1.37 | 1.45 | 1.53 | 1.54 | 1.34 | 1.18 |
| Sarpkaya 1978, Re about 16,000 [9] | none | none | 0.98 | 1.45 | 1.42 | 1.13 | 1.10 | 1.17 | 1.08 | 1.02 |
| Sarpkaya 1978, Re about 33,000 [9] | none | none | 0.93 | 1.37 | 1.55 | 1.47 | 1.26 | 1.30 | 1.18 | 1.10 |
| Computed, Re 9,500 [10] | 0.24 | 0.68 | 1.36 | 1.87 | 1.12 | 1.47 | none | none | none | none |
| Computed, Re 3,000 [10] | 0.38 | 0.97 | 1.18 | 1.38 | 1.19 | 1.03 | none | none | none | none |

- The six agree on the shape. The coefficient is under 0.5 until 0.6 to 1.2 diameters, passes 1.2 at 1.3 to 1.9, and
  rises above the steady value. They disagree on how far: 2.07 and still rising at Re 580 (the last value given, at
  4.5 diameters; the plot ends at 3.0), a peak of 1.96 computed at 9,500, and peaks of 1.42 to 1.55 for the rest.
  Sarpkaya's 1978 report finds the drag steady past about 3.5 diameters [9, printed p. 34].
- Reading error is ±0.03 to ±0.05. The 1978 plots hold nothing before about 1.1 diameters. The band below takes that
  start two ways: zero up to the first point, or a straight line to it from the origin. It uses no end factor.

## What each method gives (Inference)

K on a 3-caliber tangent ogive and cylinder. A star marks a Kelly value past his stated range; there his growth
function is held at its value at the range's end, 2.10. Hopkins's and Method 2's limits are in the notes below.

| Method | Fineness | 10° | 15° | 20° | 25° |
|---|---|---|---|---|---|
| HPR Sim's rule, 1.2·η | 8.4, 10, 20 | 0.81, 0.82, 0.90 | the same | the same | the same |
| Sarpkaya's 1978 histories | 8.4 | 0.18–0.44 | 0.63–0.77 | 0.86–1.02 | 0.96–1.13 |
| | 10 | 0.35–0.54 | 0.78–0.91 | 0.90–1.08 | 0.98–1.15 |
| | 20 | 0.85–1.01 | 0.96–1.13 | 1.02–1.19 | 1.05–1.20 |
| Sarpkaya 1966, redrawn | 8.4, 10, 20 | 0.63, 0.71, 1.06 | 0.87, 0.96, 1.25 | 1.05, 1.13, 1.32 | 1.19, 1.25, 1.34 |
| Kelly, laminar 1.2 | 8.4, 10, 20 | 0.94, 1.07, 1.67 | 1.34, 1.49, 1.99* | 1.66, 1.79, 2.17* | 1.89, 2.00*, 2.27* |
| Kelly, turbulent 0.35 | 8.4, 10, 20 | 0.27, 0.31, 0.49 | 0.39, 0.43, 0.58* | 0.48, 0.52, 0.63* | 0.55, 0.58*, 0.66* |
| Hopkins's start station | 8.4, 10, 20 | 0.09 | 0.09 | 0.09 | 0.09 |
| DATCOM Method 2 | 8.4, 10 | 0.00, 0.01 | 0.35, 0.45 | 0.84, 0.94 | 1.24, 1.34 |

- **Kelly [7]** multiplies a steady level by a growth function fitted to Schwabe's history, 0.49z − 0.0056z³ +
  0.00003z⁵ with z the distance in radii (eq. 32, p. 555), and takes no end factor. The level is 1.2 for a laminar
  boundary layer along the body and 0.35 for a turbulent one (pp. 550, 552). It holds to z = 9 at the base, which is
  fineness × tan α of 4.5. Past that the formula as printed keeps rising: with 1.2 it gives 2.03, 3.18 and 8.55 on
  fineness 20 at 15°, 20° and 25°, where the starred cells, with the growth function held at 2.10, have 1.99, 2.17
  and 2.27. His one subsonic check is a cone-cylinder at Mach 0.26. Read off his Fig. 5 (±0.03 in C_N), that body
  needs 0.32, 0.38, 0.44 and 0.47 at 10°, 15°, 20° and 25°, and his method with 0.35 is within 0.02 in C_N of it to
  20° and 0.09 above at 25°. Its fineness, about 7.0, is scaled from his drawing. The 0.35 was not traced to a
  measurement.
- **Hopkins [11], DATCOM's Method 1 [4].** Potential flow to a station x₀ = 0.378 L + 0.527 x₁, the steady term
  behind it. For a flat base x₁ is the length, so x₀ is at 0.905 L. It was fitted to 15 bodies of fineness 4.0 to
  12.5, mostly closed hulls, at 0° to 20°. DATCOM rates it to about 12° and says it reads low beyond, so the table's
  cells past 12° and at fineness 20 are outside what it was fitted or rated for.
- **DATCOM Method 2 [4]** adds a vortex term past an onset angle, 9.5° at fineness 10 and 20° at 4.5 (its
  Fig. 4.2.1.2-37, read to ±0.3°). The curve stops at fineness 10. DATCOM calls the method satisfactory to about
  20°, so the 25° cells are past it.
- **Where the force acts.** The histories put it 0.5 to 2.9 calibers aft of the centroid on fineness 8.4 and 0.4 to
  3.3 on fineness 20, moving forward as the angle grows. Hopkins's form puts it at 95% of the length.

## Beside the tests (Inference)

The need is from [the tests note](body-lift-below-critical-crossflow.md); the band is Sarpkaya's 1978 histories, laid
along each test's own body (a 2-caliber secant ogive, a 5-caliber tangent ogive, and Cranfield's traced outline).

| Test run | Angle | Need | Band | 1966 curve | Rule |
|---|---|---|---|---|---|
| Fineness 10, Mach 0.59, Re_d 1.0 and 1.33 × 10⁵ | 9.4° | 0.19, 0.47 | 0.28–0.49 | 0.66 | 0.83 |
| | 11.4° | 0.50, 0.48 | 0.49–0.64 | 0.77 | 0.83 |
| | 15.4° | 0.75, 0.62 | 0.78–0.91 | 0.96 | 0.84 |
| | 19.5° | 0.84, 0.85 | 0.88–1.05 | 1.10 | 0.84 |
| Fineness 12, Mach 0.6, Re_d 2.2 × 10⁵ | 12.1° | 0.50 | 0.78–0.91 | 0.97 | 0.85 |
| | 14.1° | 0.52–0.60 | 0.88–1.04 | 1.07 | 0.85 |
| | 16.1° | 0.88 | 0.94–1.11 | 1.15 | 0.85 |
| | 20.1° | 1.03 | 1.06–1.20 | 1.28 | 0.86 |
| | 26.2° | 1.04 | 1.19–1.30 | 1.39 | 0.87 |
| Cranfield, Mach 0.12, Re_d 1.6 × 10⁵, no wire | 10° | 0.25 | 0.22–0.44 | 0.62 | 0.81 |
| | 17° (methods at 17.5°) | 0.25 | 0.80–0.91 | 0.94 | 0.81 |

- **The three Mach 0.6 runs at Re_d 1.0 to 2.2 × 10⁵.** The band holds the fineness-10 need or sits up to 0.16 above
  it, and sits 0.03 to 0.36 above the fineness-12 need (0.03 to 0.16 from 16° up). No need lies above the band. It has
  the sign of both the shortfall near 10° and the overshoot past the rule at 20° to 27°, not the size: on the
  fineness-12 run from 20° up the need passes the rule by 0.14 to 0.17 and the band by 0.20 to 0.43. On the
  fineness-10 body from 15° up the test barely tells the band from the rule: their mean misses are 0.06 and 0.07,
  against a stated uncertainty of ±0.08 to ±0.19 in K. Scaled by the end factor (0.69 to 0.70) the band would sit
  below the need from 11° up on the first body and from 16° up on the second. The 1966 curve, laid the same way, is
  0.18 to 0.55 above the same needs.
- **Cranfield's body is not followed.** Its need is level at 0.23 to 0.25 where every history rises. Kelly's 0.35
  gives 0.27, 0.38 and 0.43 at 10°, 15° and 17.6°, Method 2 gives 0, 0.36 and 0.61, and Hopkins's form 0.09: the need
  is bracketed and none follows it. Its trip wire raised the need to 0.35. Kelly's rule is about the body's own
  boundary layer; if the wire made that layer turbulent, the rule would suggest a fall.
- **The eleven runs at Re_d 2.3 to 6.5 × 10⁵** need 0.25 to 0.66, level or slowly rising with angle. No method read
  here says when a low, level value applies. The steady form with Kelly's 0.35 is level: 0.35 without the end factor
  and 0.24 with it at fineness 10. Kelly's own method with 0.35 passes through the range, 0.31 to 0.52 at fineness 10
  from 10° to 20°.

## On two rockets (Inference)

The tests note's rockets A (fineness 15) and B (fineness 20). C_N over HPR Sim's, then the CP's move in calibers
(+ aft), each as a range over 10° to 25°:

| Body term | A: C_N ratio | A: CP move | B: C_N ratio | B: CP move |
|---|---|---|---|---|
| Sarpkaya's 1978 histories | 0.97 to 1.14 | +0.63 to −0.04 | 0.99 to 1.13 | +0.56 to −0.34 |
| Kelly, turbulent 0.35 | 0.90 | +0.47 to +0.53 | 0.91 to 0.92 | +0.56 to +0.66 |
| Hopkins's start station | 0.83 to 0.68 | +0.75 to +1.46 | 0.83 to 0.68 | +1.13 to +2.19 |

On bodies this long the laminar histories change little: the overshoot offsets the build-up by 10°, and the force
comes out 3% below to 14% above HPR Sim's. Only a lower level cuts it, by 8% to 10% for Kelly's 0.35 and 17% to 32%
for Hopkins's form, which is within 0.15 caliber of having no body term at all. Kelly's row is past his stated range
from 16.7° on A and 12.7° on B, and holds his growth function at its last value there. Hopkins's form was fitted to
fineness 4.0 to 12.5, so both rockets are outside it.

## Open questions

- Not reached: Sarpkaya's 1966 paper (AIAA Journal 4(3), paywalled), used through [5]'s redrawing; Thomson's WRE
  Report 782; Hauer and Kelly, NAVORD Report 3529; Hill's reports, which Kelly credits for the lower force under a
  turbulent boundary layer.
- Kelly's model is of unstated fineness, and its Reynolds number's reference length is not given.
- A flat base's x₁ is taken from Hopkins's plot of one body; DATCOM states no rule for it.
- The 1978 histories past 5 to 7 diameters, and both computed ones, were read by eye.

## Sources

NASA and NACA reports are US government works and may be cached under `refs/` and cited; others as marked.

1. H. J. Allen, NACA RM A9I26, 1949. <https://ntrs.nasa.gov/citations/19930086014>. Printed page = PDF page − 1.
2. H. J. Allen, E. W. Perkins, NACA Report 1048, 1951. <https://ntrs.nasa.gov/citations/19930090962>.
3. H. J. Allen, NACA TN 2044, 1950. <https://ntrs.nasa.gov/citations/19930083205>. Printed page = PDF page − 1.
4. USAF Stability and Control DATCOM, 1978, sections 4.2.1.1 and 4.2.1.2.
   <https://archive.org/details/DTIC_ADB072483>. Approved for public release.
5. L. H. Jorgensen, NASA TR R-474, 1977. <https://ntrs.nasa.gov/citations/19770026166>. Printed page = PDF page − 10.
6. S. R. Vukelich and others, Missile DATCOM, AFWAL-TR-86-3091, 1988. <https://archive.org/details/DTIC_ADA211086>.
   Approved for public release. Printed page = PDF page − 12.
7. H. R. Kelly, Journal of the Aeronautical Sciences 21(8), 1954, pp. 549–555.
   <https://archive.org/details/sim_journal-of-the-aerospace-sciences_1954-08_21_8>. No license shown: cite only.
8. M. Schwabe, NACA TM 1039, 1943. <https://ntrs.nasa.gov/citations/20050029402>. Fig. 9.
9. T. Sarpkaya, Naval Postgraduate School NPS-69SL-78-008, 1978. <https://archive.org/details/DTIC_ADA051781>.
   Approved for public release. Figs. 4, 6. Printed page = PDF page − 2.
10. P. Koumoutsakos, A. Leonard, Journal of Fluid Mechanics 296, 1995, pp. 1–38. Author's copy:
    <https://authors.library.caltech.edu/records/n2r6m-ndt85>. Journal copyright: cite only. Figs. 22, 27.
11. E. J. Hopkins, NACA RM A51C14, 1951. <https://ntrs.nasa.gov/citations/19930086500>. Printed page = PDF page − 1.
