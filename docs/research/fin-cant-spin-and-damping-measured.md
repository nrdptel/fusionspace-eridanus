# Roll damping and steady spin of thin canted fins, measured against HPR Sim

A rocket with canted fins spins up until the fins' push against the spin, the damping, balances the push of the cant,
the forcing. HPR Sim's [roll model](../physics/aero.md#roll-forcing-and-damping) was known to miss both [on one
body](basic-finner-roll-damping-below-mach-1-5.md), the Basic Finner, whose fins are thick wedges. This note scores it
on thin fins from Mach 0.1 to 1.6, and settles which spread of fin cant [M1.14f](../decisions-and-roadmap.md#m1-14f),
the roadmap's physics gaps, should take from [logged flights](roll-rate-as-flown.md).

**In short.** The Basic Finner's misses are not a quirk of its thick fins. Thin fins show the same ones.
- **Steady spin reads low.** On flat, tapered, swept fins in a wind tunnel it is **23.5% and 24.4% low** (Mach 0.10). On
  three flown NACA models it is 12% to 24% low at Mach 0.7 to 0.8, and 14% to 24% low at Mach 1.5.
- **Damping reads high, by about two times.** Across 24 stiff models with three or four fins the median error is +121%
  at Mach 0.6 to 0.9, +84% at 0.95 to 1.2 and +66% at 1.3 to 1.6.
- **Why.** The two body factors cause most of the low spin on the tunnel missile, but 10 of 24 points on the NACA
  rectangles. The strip method causes about half of the high damping below Mach 1, and partly cancels in the spin.
  Bending of the models' fins explains neither.
- **Fin cant's spread is 0.29° rms;** the 0.38° carries the model's own low spin, right only as today's model's input.
- **How sure.** High in both signs and in "about two times" below Mach 0.9. Medium in the spin's size on a hobby fin,
  20% to 27% low. Low on any one shape between Mach 0.9 and 1.2.

## 1. How the comparison was made

- **Spin** is $pb/2V$: the roll rate $p$ times half the tip-to-tip span $b$, over the speed $V$. That is the angle, in
  radians, of the path a fin tip cuts through the air. It is given here per degree of cant on every fin.
- **Damping** is the rolling-moment slope $C_{lp}$, per unit of $pb/2V$ unless said otherwise.
- **Errors** are (HPR Sim − measured)/measured. A positive damping error means HPR Sim damps too hard.
- **HPR Sim's values** come from the aero page's equations, run by a script (not flown) that returns all 12 fixture
  rows tried within 0.2%. Below Mach 0.8 the spin depends on the fin's shape and the body's radius alone.
- **The body factors** are Barrowman's $k_T$, which lowers the forcing by about 6%, and $k_R$, which raises the damping,
  by 4% to 18% on the NACA models and 17% on the Basic Finner. "Without them" below means both set to 1.
- **Body share** is the body's diameter over $b$. On the 42 logged airframes the median is 0.33 (middle half 0.28 to
  0.34). The NACA models have 0.14 to 0.25, so they test the body factors only weakly.

## 2. Steady spin

| Fins | Mach | Body share | Measured, per degree | HPR Sim | Error | Without body factors |
|---|--:|--:|--:|--:|--:|--:|
| Flat tail fins, taper 0.5, 4 at 5° [1] | 0.10 | 0.42 | 0.0233 | 0.0178 | −23.5% | +5% |
| Flat canards, near-delta, 2 of 4 at 10° [1] | 0.10 | 0.40 | 0.0125 | 0.0095 | −24.4% | +8% |
| Rectangular, 9% thick, 3 fins [2] | 0.7, 0.8 | 0.19 | 0.0297, 0.0294 | 0.0226 | −24%, −23% | −14% |
| The same [2] | 1.2, 1.5 | 0.19 | 0.0250, 0.0282 | 0.0241, 0.0242 | −4%, −14% | +8%, −3% |
| Swept 45°, 9% thick, 3 fins [2] | 0.7, 0.8 | 0.19 | 0.0273, 0.0274 | 0.0226 | −17% | −7% |
| The same [2] | 1.2, 1.5 | 0.19 | 0.0279, 0.0312 | 0.0234, 0.0237 | −16%, −24% | −6%, −15% |
| Delta, 45°, 6% thick, 3 fins [2] | 0.8 | 0.17 | 0.0323 | 0.0283 | −12% | +2% |
| The same [2] | 1.2, 1.5 | 0.17 | 0.0324, 0.0330 | 0.0283 | −13%, −14% | +1%, −1% |
| Basic Finner, 8% wedge, 4 fins [3] | 0.23 to 0.66 | 0.33 | 0.0251 to 0.0278 | 0.0194 | −23% to −30% | −13% to −4% |
| The same, at 2°, 4° and 6° [3] | 0.86 | 0.33 | 0.0232 to 0.0245 | 0.0194 | −16% to −21% | −1% to +4% |
| Basic Finner, 16% wedge, 2 of 4 [4] | 1.59 to 1.75 | 0.33 | 0.0243 to 0.0248 | 0.0205 | −16% to −18% | +3% to +5% |

- **The wind-tunnel missile is the nearest to a hobby rocket** [1]. It is a 3 in (76 mm) body, free to roll on an air
  bearing of "negligible friction" (p. 8). The fins are flat with rounded leading edges swept 45°; the thickness isn't
  stated. The steady rates, 420 and 440 rpm, are remarks in the run log (pp. A-2, A-4), with no error given. A step of
  10 rpm is 2.4%. With no cant it rolls at 16 rpm or less, still slowing, over run 262's last turn (fig. 13, p. 23).
- **The NACA models** [2] flew from Mach 1.6 down with whole fins set at up to 1° (figs. 4 to 6, pp. 14–15). The stated
  error is ±0.0015 below Mach 1, about 5% on these averages. Each swept value, and each rectangular one from Mach 0.7
  up, averages two models; the delta is one.
- **A caution on the swept set.** A third swept model, set at −0.15°, rolled the wrong way by over twice the stated
  error, unexplained. A line through all three would put HPR Sim's error at 0% to +3% from Mach 0.7 to 1.1.
- **The Basic Finner's spin is now measured directly** [3], on ball bearings (figs. 8 and 10, PDF pp. 20, 22). The
  earlier note inferred 22% to 25% low. The spin per degree holds within 3% from 2° to 6° at Mach 0.86.
- **One check can't decide.** On a canted tail behind a fixed delta wing [5] HPR Sim reads −9% to +6%, inside its ±18%.

## 3. Roll damping

| Set | Mach 0.6 to 0.9 | 0.95 to 1.2 | 1.3 to 1.6 |
|---|--:|--:|--:|
| 24 stiff rocket models, 3 or 4 fins, 9% thick or less [6–11] | +121% | +84% | +66% |
| Range of their single readings | +61% to +217% | +41% to +167% | +14% to +176% |
| 12 of them, tapered, 4.5% to 7% thick | +107% | +75% | +66% |
| 5 deltas swept 60° and 70° [11] | +86% | +76% | +66% |
| Finned projectile, 4 tapered fins [12] | +61% to +75% | +47% to +54% | |
| Modified Basic Finner, taper 0.5, 4 fins [13] | +59% to +119% | +101% | +104% to +107% |
| 8 cm aircraft rocket, 4 sheet fins, 1.2% to 1.6% thick [14] | | | +132% |
| Delta tails [15] | | | +25% to +35% |

- **The rocket models** mostly rolled under canted nozzles' torque; a few were small models on a torsion balance at a
  rolling rocket's nose. The two methods agree within 11% on one wing. Stated errors are ±0.03 to ±0.04 with nozzles,
  and ±0.058 at Mach 0.7 to ±0.010 at 1.6 on the balance, on values of about 0.2 to 0.5. The medians are over each
  model's mean in the band. Models with weak or thicker fins, or swept past 52°, are left out of the first row.
- **The closest to a hobby fin** is 4.5% thick, aspect ratio 2.9, exposed taper 0.47, swept 23° (RM L51G06's wing 3
  [8]). HPR Sim reads +110% at Mach 0.85, +101% at 1.2 (on the report's table) and +71% at 1.3.
- **The thick wedges aren't the cause.** The Basic Finner's +66% to +138% below Mach 1 sits inside the thin fins' range.
- **What lowers the miss** is taper: at Mach 0.9 on unswept wings it falls from +116% with no taper to +61% for a
  pointed tip. Sweep matters little below Mach 1.
- **Plain wings miss too.** On three 6% thick wings with no body [16, 17], HPR Sim reads +54% to +82% high from Mach
  0.13 to 0.9. There are no body factors there, so that part is the strips.

## 4. Where the misses come from

HPR Sim lets every strip of a fin lift at the whole fin's average slope. A real fin sheds load near its tip, which is
where a rolling fin makes most of its moment. It also leaves out how each fin disturbs the next.

A small vortex-lattice calculation splits the miss below Mach 0.9 (**Inference**). It matches DeYoung's theory [18]
within 4%, [1]'s two tunnel spins within +4% and +9%, and three finned bodies' damping within −17% to +7%. It covers
288 shapes: 3 or 4 fins, spans 1.5 to 4 body radii, taper 0.02 to 1, mid-chord sweep 0° to 50°.

| Factor, HPR Sim over the lattice, Mach 0.3 | Damping | Forcing |
|---|--:|--:|
| Strips at one average slope | 1.31 | 1.27 |
| Body factor | 1.17 | 0.94 |
| Fins disturbing each other, left out | 1.13 | 1.16 |
| All together, median | 1.78 | 1.40 |

- **In the spin, two of the three nearly cancel.** Strips and neighboring fins raise forcing and damping alike. The body
  factors pull apart: one lowers the forcing and the other raises the damping. The spin then reads 22% low at the median
  (5% to 95% of shapes: −30% to −7%), and 3% low without them.
- **The body factors have little backing.** $k_R$ stands for air speeding up around a body at an angle of attack; a
  spinning body does no such thing, and the aero page says $k_T$ isn't derived for cant. Slender-body theory [19] finds
  damping and forcing "practically independent" of the body up to 0.3 of the span (p. 1). Flights with and without a
  body (share 0.19) found the damping "essentially unchanged" ([6], p. 8). Unswept below Mach 0.9 their 0.94 to 1.00
  sits nearer HPR Sim's 0.91 to 0.95 with $k_R$ than 0.85 to 0.90 without; swept or above Mach 1, they favor $k_R = 1$.
- **Fins shield each other** [6]: against two, each of three untapered fins damps 0% to 25% less, of four 10% to 35%.
- **The Basic Finner's factor of 2.10** at Mach 0.22 is 1.51 (strips) × 1.17 ($k_R$) × 1.19 (neighbors), an inference.

**Above Mach 1 the tip rule is the main suspect on rectangular fins.** HPR Sim halves the load inside the cone of air
each fin tip disturbs. That is exact for a rectangle's lift, but not for its roll damping. Linear theory's own formula
([20], Table II, p. 114) gives less, and measured rectangles agree with it at Mach 1.62 [21]. A separate integration
done for this note returns that formula within 0.1%. On 45° deltas above Mach 1.1, HPR Sim's strips already match linear
theory (0.94 to 1.01 [22]), so there only $k_R$ and real flow are left.

| $\beta A$: $\sqrt{M^2-1}$ times the fin pair's aspect ratio | 2.0 | 2.5 | 3.0 | 4.0 | 6.0 |
|---|--:|--:|--:|--:|--:|
| HPR Sim's damping over linear theory's, wing alone | +60% | +34% | +22% | +12% | +5% |

On the Basic Finner the rule is worth +17% at Mach 1.53 and +7% at 2.03 of the +27.5% and +16.5% [the
page](../physics/aero.md#roll-against-the-arcas-robin-and-the-basic-finner) reports. What is left is a flat +8% to +13%
from Mach 1.53 to 2.76, and $k_R$ alone is 17% (**Inference**).

## 5. Bending of the models' fins

- **It can't explain the low spin.** On unswept fins bending moves forcing and damping together, so the spin doesn't
  move. On the 45° swept fins it raises the measured spin by 0.8% to 1.5% at Mach 0.7 and 4% to 8% at Mach 1.5, from
  the stiffness published for the same build ([23], Table I; **Inference**). A rigid swept fin's miss there would be
  nearer −20%. The delta's stiffness isn't published, so its share is unbounded.
- **It can't explain the high damping.** It moves the readings by 0% to +3% on unswept wings and by −1% to −21% on stiff
  swept ones (**Inference**). The nearly rigid steel wing swept 45° still reads +106% to +180% high.

## 6. What it means for logged rockets

The lattice was run on the fin shapes of the [roll-rate note](roll-rate-as-flown.md)'s 42 airframes (20 public, 22
private). HPR Sim's spin reads 24% low at the median, and 20% to 27% low on four in five (**Inference**).

| Fin cant implied by the logs, through | Rms (95% interval) | Median size |
|---|--:|--:|
| HPR Sim as it is | 0.38° (0.28° to 0.48°) | 0.16° |
| HPR Sim without the body factors | 0.29° (0.21° to 0.37°) | 0.13° |
| The lattice's spin for each rocket | 0.29° (0.21° to 0.36°) | 0.13° |

- **So the best estimate of the cant itself is 0.29°,** as the earlier note's flat correction gave. The intervals count
  the rockets' scatter alone. A spin error from −34% to −12% would move it from 0.25° to 0.34° (**Inference**).
- **The settling distance needs no inertia error.** The logs settle over 1.83 times HPR Sim's distance (1.45 to 2.30).
  Over-damping alone gives 1.75 at the median of these shapes (**Inference**).

## What this suggests

- **For M1.14f,** pair the spread with the model. Today's model takes 0.38°; a corrected one takes 0.29°. Correcting the
  damping alone would leave the forcing about 1.4 times too high, and cant would then spin rockets too fast.
- **The cheapest correction** is to drop $k_T$ and $k_R$. Expected against the lattice at Mach 0.3 (median shapes): the
  spin's error from about −22% to −3%, the damping's from +78% to +50% (at Mach 0.8, about +90% to +59%). The fuller
  one is a lifting-surface roll load for the whole fin set: spin within about 10% on [1], damping 17% low to 7% high on
  three finned bodies.
- **Above Mach 1,** linear theory's rolling tip load would take the Basic Finner's +11.7% to +27.5% to +8% to +13%.
- **For [issue #1033](https://github.com/nrdptel/fusionspace-eridanus/issues/1033),** these reports add thin-fin rows
  below Mach 1.5: the spins of [1] and [2], RM L51G06's wing 3 and the projectile of [12]. [3] and [4] add wedge-fin
  spins at Mach 0.23 to 0.86 and 1.59 to 1.75. [1], [3], [4] and [13] are marked for public release with unlimited
  distribution, and the NACA and NASA ones are public on NASA's server, so readings can be committed.

## Open questions

- No thin-finned body with forcing and damping both measured below Mach 1.6 was found, nor any three-fin tunnel set.
- Nothing measures damping on thin fins at a body share from 0.25 to 0.4 with three fins, the usual hobby shape.
- The split between causes from Mach 0.9 to 1.2, where the lattice stops.
- Two reports weren't reached. NACA RM L51D16 has both quantities with fin bending. National Bureau of Standards Report
  5156 spun the Basic Finner's fins without a body, which would measure the body factors directly.

## Sources (read 2026-12-16)

1. S. R. Hardy, NSWC/DL TR-3615, 1977. <https://archive.org/details/DTIC_ADA044957>
2. H. K. Strass, E. T. Marley, NACA RM L51H03, 1951. <https://ntrs.nasa.gov/citations/19930086780>
3. NAVORD Report 6025, 1958. <https://archive.org/details/DTIC_AD0307473>
4. R. E. Bolz, J. D. Nicolaides, BRL Report 711, 1949, Tables V–VI. <https://archive.org/details/DTIC_ADB202855>
5. R. D. English, NACA RM L54K30, 1955. <https://ntrs.nasa.gov/citations/19930088612>
6. W. M. Bland, A. E. Dietz, NACA RM L51D25, 1951. <https://ntrs.nasa.gov/citations/19930086686>
7. J. L. Edmondson, NACA RM L50E26, 1950. <https://ntrs.nasa.gov/citations/19930090407>
8. E. C. Sanders, J. L. Edmondson, NACA RM L51G06, 1951. <https://ntrs.nasa.gov/citations/19930086787>
9. E. C. Sanders, NACA RM L51H14, 1951. <https://ntrs.nasa.gov/citations/19930086866>
10. A. E. Dietz, J. L. Edmondson, NACA RM L50B10, 1950. <https://ntrs.nasa.gov/citations/19930086285>
11. E. C. Sanders, NACA RM L52D22a, 1952. <https://ntrs.nasa.gov/citations/19930087208>
12. R. P. Boyden and others, NASA TM 74058, 1978, fig. 20(c). <https://ntrs.nasa.gov/citations/19780012129>
13. L. M. Jenke, AEDC-TR-76-58, 1976, fig. 12. <https://archive.org/details/DTIC_ADA027027>
14. R. S. Chubb, NACA RM A52C04, 1952, fig. 14. <https://ntrs.nasa.gov/citations/19930087011>
15. A. G. Boissevain, NACA RM A54B15a, 1954, fig. 10. <https://ntrs.nasa.gov/citations/19930088092>
16. W. Letko, W. D. Wolhart, NACA RM L9F14, 1949, fig. 16. <https://ntrs.nasa.gov/citations/19930085889>
17. R. E. Kuhn, B. C. Myers, NACA RM L9E10, 1949, figs. 12–14. <https://ntrs.nasa.gov/citations/19930085975>
18. J. DeYoung, NACA Report 1056, 1951, figs. 5–6. <https://ntrs.nasa.gov/citations/19930092101>
19. G. J. Adams, D. W. Dugan, NACA Report 1088, 1952. <https://ntrs.nasa.gov/citations/19930091085>
20. S. M. Harmon, NACA Report 925, 1949. <https://ntrs.nasa.gov/citations/19930091990>
21. C. E. Brown, H. S. Heinke, NACA TN 3740, 1956, fig. 5. <https://ntrs.nasa.gov/citations/19930084532>
22. W. M. Bland, C. A. Sandahl, NACA TN 3314, 1955, fig. 11. <https://ntrs.nasa.gov/citations/19930084067>
23. H. K. Strass, E. M. Fields, P. E. Purser, NACA RM L50G14b, 1950. <https://ntrs.nasa.gov/citations/19930086290>
