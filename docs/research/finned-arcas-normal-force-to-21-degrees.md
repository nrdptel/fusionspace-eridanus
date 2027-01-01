# The finned Arcas's normal force and center of pressure from 4° to 21°, at Mach 0.60 and 0.80

This note reads NASA TN D-4013's fins-on and fins-off plots for its two Arcas models past ±4°, where
[finned-normal-force-at-angle](finned-normal-force-at-angle.md) left them, beside the simulators' two forms. It serves
[issue #1538][i1538] and [M1.14e][m1-14e], which need a finned body's measured normal-force coefficient (C_N) and center
of pressure (CP) past 17°. The models are 18.2 and 23.8 calibers long, with four fins of 0.93 caliber's span [2], tested
tripped at Mach 0.60 and up, not at a tip-off's Mach under 0.2. **Inference** marks this note's own arithmetic. Read
2026-12-09. HPR Sim's form here is the one before [ADR-494](../decisions/0494-fins-at-large-angles.md), with no stall.

**In short: the pitch-up the report names comes in two stages; at roll 0° the second is the fins' share.** On all 11
fins-on curves read past 4°, the CP is farthest aft at about 8°, then moves 0.8 to 2.3 calibers forward by the last
angle (18.8° to 21.4°). From 8° to 12.5° the fins carry 1.16 to 1.45 times Barrowman's term; at Mach 0.60 the CP moves
only as the body's lift grows. Between 12° and 16.5° at roll 0° the fins' added force stops growing, falling to 0.85 to
0.97 times that term; split one way, that fall is 60% to 87% of the CP's move from 12° on. Stall or forebody vortices on
the fins, the plots can't tell. RocketPy's form (slope × α) reads 26% to 49% low in C_N at every plotted angle from 8°
up, and past 16° its fixed CP sits 0.2 to 2.4 calibers aft of the measured one, flattering the margin. HPR Sim's form
reads up to 22% low to 12.5° and, at roll 0°, 8% to 17% high past 16°; its CP is 0.5 to 2.1 calibers ahead of the
measured from 8° up, never on the flattering side. The crossflow Reynolds number, 1.0 to 2.0 × 10⁵ from 10° to 21°, is
under Jorgensen's critical value to 20°; the grit trip leaves the regime open.

## The test and the reading

- **The test [1, pp. 1–4, Fig. 1].** Half-scale models on a sting: ogive nose, cylinder, 15° boattail and lip,
  d = 2.25 in; four trapezoidal double-wedge fins at cant 0°, also run fins off. Langley's 8-foot transonic tunnel,
  Re 3.0 × 10⁶ per ft (5.6 × 10⁵ on d), grit strips; about −3° to 21°, fins rolled 0°, 22.5° and 45°. Moment center
  at 70% of length (12.74 and 16.64 calibers). C_N ±0.03, C_m ±0.05, α ±0.1°; no wall correction is mentioned.
  On TN D-4014's drawing [2] the fins joined have aspect ratio 1.52, taper 0.64, a 30° leading edge (**Inference**).
- **The plots.** Figs. 7(b), 7(c), 9(b) and 9(c), C_N and C_m at cant 0° (printed pp. 22–23, 41–42), Mach 0.60 and
  0.80 panels: grids fitted line by line (residuals under 1.5 pixels, 0.03° and 0.013 in a coefficient), symbols found
  by shape. 131 run points, each a C_N and a C_m; 102 of the 262 readings sit in clusters (88 below 8°), read to the
  cluster's center and less sure by an amount not measured here. Plotted angles: short 4°, 6°, 8°, 12.2°, 16.4°,
  20.5°; long 4°, 8°, 12.3°, 16.6°, 21.0° (21.4° at Mach 0.80), so 15° interpolates across the break. The short
  model rolled 22.5° stops at 4° at Mach 0.60, the long one at 18.8° at Mach 0.60.
- **Checks.** Values are read from the thin printed grid. From each panel's heavy zero line C_N reads 0.001 to 0.030
  higher (inside the report's ±0.03), moving each form's error below by at most 1.4 points and each CP by 0.03 caliber.
  On the committed fixture's 32 points to ±4°, C_N differs by −0.018 on average (0.030 rms) on the thin grid, +0.001
  (0.023 rms) on the heavy line. C_m differs from the [arcas-fin-share-cp-station][afs] reading by 0.021 and 0.008
  rms (20 and 12 points). Root-sum-squared, the report's accuracy puts ±0.07 caliber on a CP at 4°, ±0.01 at 15° to 20°.
- **The report gives no cause for the pitch-up** it finds on both models from about 8° to about 16° (pp. 1, 6, 8);
  rolled fins "generally delayed" it to Mach 0.95. TN D-4014 [2, p. 6] blames forebody vortices at Mach 1.50 and up.

## Where the pitch-up starts and how far the CP moves

CP in calibers from the nose tip. "Turns" is the test interval where the slope of C_m (about the moment center)
against α first goes from negative to positive (**Inference**, from [1] Figs. 7 and 9 as read).

| Model, Mach, roll | CP at 4° | Farthest aft | Turns | CP most forward | Forward of farthest aft |
|---|--:|--:|--:|--:|--:|
| Short, 0.60, 0° | 14.03 | 14.34 at 8.1° | 12.2° to 16.4° | 13.05 at 20.5° | 1.29 |
| Short, 0.60, 45° | 13.77 | 14.14 at 8.1° | 16.4° to 20.5° | 13.32 at 20.5° | 0.82 |
| Short, 0.80, 0° | 13.66 | 14.19 at 8.1° | 12.2° to 16.4° | 13.01 at 16.4° | 1.18 |
| Short, 0.80, 45° | 13.50 | 14.08 at 8.1° | 12.2° to 16.4° | 13.19 at 20.7° | 0.89 |
| Long, 0.60, 0° | 18.23 | 18.56 at 8.2° | 12.3° to 16.6° | 16.26 at 21.0° | 2.30 |
| Long, 0.60, 45° | 17.77 | 18.10 at 8.2° | 16.6° to 21.0° | 16.87 at 21.0° | 1.23 |
| Long, 0.80, 0° | 17.87 | 18.35 at 8.2° | 8.2° to 12.5° | 16.11 at 21.3° | 2.24 |
| Long, 0.80, 45° | 17.56 | 18.01 at 8.2° | 12.5° to 16.8° | 16.69 at 21.4° | 1.32 |

The long model's points at 8.2° and roll 45° sit between other symbols. First read at C_N 2.190 and 2.158, they were read
again on 2026-12-25, by two readers apart, at 2.01 and 2.03, as the tables have them. The pooled errors below predate that.

- At roll 22.5° the CP is farthest aft at 8.1° to 8.2°, then moves 1.15 to 1.98 calibers forward. Rolling 45° delays
  the turn one test angle at Mach 0.60 and halves the long model's move (at roll 0°, nearly twice the short one's).
- About this aft center, the measured C_m goes nose-up only on the long model: past 16.6° at Mach 0.60, roll 0°
  (−0.62 at 16.6°, +2.29 at 21.0°), and at Mach 0.80 past 12.5° (roll 0°) and 16.9° (22.5°). TN D-4014 calls its own,
  more forward centers aft of the flight centers of gravity [2, p. 2]: no flight's instability (**Inference**).

## Fins or body

The fins' share, C_N fins on less fins off (fins off linear between its symbols), as a multiple of Barrowman's
fin-set slope × sin α, HPR Sim's fin term: 8.64 per rad at Mach 0.60, 8.95 at 0.80, interference 1.35 (**Inference**).

| Model, Mach, roll | 4° | 8° | 12.2° to 12.5° | 16.4° to 16.9° | 20.5° to 21.4° |
|---|--:|--:|--:|--:|--:|
| Short, 0.60, 0° | 1.25 | 1.43 | 1.43 | 0.97 | 0.95 |
| Short, 0.60, 45° | 1.09 | 1.19 | 1.25 | 1.25 | 1.14 |
| Short, 0.80, 0° | 1.08 | 1.32 | 1.18 | 0.89 | 0.94 |
| Short, 0.80, 45° | 0.97 | 1.17 | 1.29 | 1.15 | 1.12 |
| Long, 0.60, 0° | 1.11 | 1.36 | 1.45 | 0.97 | 0.86 |
| Long, 0.60, 45° | 1.05 | 1.34 | 1.26 | 1.25 | 1.07 |
| Long, 0.80, 0° | 1.08 | 1.27 | 1.16 | 0.85 | 0.64 |
| Long, 0.80, 45° | 1.03 | 1.26 | 1.20 | 1.08 | 0.85 |

- **At roll 0° and Mach 0.60, the fins' added force falls** between the 12° and 16.5° points, from 2.61 to 2.35
  (short) and 2.67 to 2.38 (long), while the fins-off C_N rises from 0.92 to 1.50 and 1.07 to 1.94: a stall-like
  break. At Mach 0.80 it only stops growing (2.24 to 2.24; 2.25 to 2.19). Alone, a pair of this aspect ratio stops
  gaining at 22° to 24°; on a body, [the fins note][fins] found aspect ratio 2 peaking at 13.5° and 1.33 not by 20°.
  On a looser measure (fins on less off here, the fin's own load there), the Arcas fin sits near the 1.33 fin to 12°
  (1.36 to 1.45 times the term, its 1.39 at 10°), then drops toward the aspect-ratio-2 fin's 0.81 at 15°.
- **Before the break it is the body.** At Mach 0.60 the share holds from 8° to 12° while the fins-off C_N over sin α
  rises from 3.17 to 4.34 per rad (short), and the CP creeps 0.07 to 0.31 caliber forward. At Mach 0.80 the share
  already slips by 12.5° at rolls 0° and 22.5°, and the CP moves up to 0.65 caliber.
- **The split (Inference).** Holding the share at its 12° multiple and letting the body's lift grow as measured (so any
  interaction lands in the share), the share's fall gives 71% to 74% of the CP's move from 12° to the last angle at
  Mach 0.60, roll 0°, and 60% to 87% at 0.80. At roll 45°, Mach 0.60, the body gives 56% to 73% of a smaller move.
- **Roll 45° fits a break set by each panel's own angle (Inference).** Rolled 45°, a panel meets the crossflow at
  about atan(tan α · cos 45°), 14.8° at α = 20.5°: a break at 12° to 16.5° on the panel comes at 17° to 23° of α,
  where the share falls at Mach 0.60 (1.25 to 1.07–1.14). Vortex paths move with roll too: TN D-4014's cause stands.

## The two forms beside the measurement

Form R is RocketPy 1.14.0's: each surface's slope × α at a fixed CP, the fins Barrowman's with Prandtl-Glauert's β, no
body lift [3]. Form H is HPR Sim's in a flight: the same slopes × sin α, plus Jorgensen's body lift at the side view's
centroid, η·C_dn·(A_plan/A_ref)·sin²α with η·C_dn 0.89 to 0.95 here ([aero][aero-bl], [flight][fl]). Neither knows
roll. Fitted as the committed report fits, form H's hand model gives its four Arcas slopes and CPs to the digit.

**At 10°, 15° and 20°, Mach 0.60** (C_N, then CP in calibers; measured values linear between the plotted angles):

| Model, α | Fins off | Roll 0° | Roll 45° | Form R | Form H |
|---|--:|--:|--:|--:|--:|
| Short, 10° | 0.66, 5.71 | 2.81, 14.29 | 2.50, 14.10 | 1.66, 13.95 | 2.21, 12.89 |
| Short, 15° | 1.31, 6.88 | 3.75, 13.56 | 4.09, 13.87 | 2.48, 13.95 | 3.72, 12.54 |
| Short, 20° | 2.18, 7.82 | 5.00, 13.07 | 5.57, 13.37 | 3.31, 13.95 | 5.46, 12.26 |
| Long, 10° | 0.78, 7.43 | 2.89, 18.41 | 2.62, 17.97 | 1.66, 18.36 | 2.43, 16.49 |
| Long, 15° | 1.60, 8.99 | 4.09, 17.29 | 4.41, 17.60 | 2.48, 18.36 | 4.21, 15.95 |
| Long, 20° | 3.17, 11.16 | 5.76, 16.35 | 6.44, 16.98 | 3.31, 18.36 | 6.31, 15.55 |

**Each form's error at the plotted angles,** both lengths and both Mach numbers pooled, on the thin grid
(**Inference**). A CP aft of the measured one (a positive difference) flatters the margin.

| Angles, roll | Points | Form R: C_N | Form R: CP − measured | Form H: C_N | Form H: CP − measured |
|---|--:|--:|--:|--:|--:|
| 8° to 12.5°, 0° | 8 | −45% to −33% | −0.4 to +0.8 | −22% to −0.6% | −2.1 to −1.0 |
| 8° to 12.5°, 22.5° | 6 | −43% to −32% | −0.1 to +0.9 | −14% to −0.5% | −1.8 to −1.1 |
| 8° to 12.5°, 45° | 8 | −40% to −28% | −0.2 to +0.7 | −15% to −3% | −1.7 to −0.9 |
| 16.4° to 21.4°, 0° | 8 | −44% to −26% | +0.7 to +2.4 | +8% to +17% | −1.0 to −0.5 |
| 16.4° to 21.4°, 22.5° | 6 | −44% to −35% | +0.6 to +2.3 | −1% to +8% | −1.4 to −0.7 |
| 16.4° to 21.4°, 45° | 8 | −49% to −37% | +0.2 to +1.8 | −8% to +2% | −1.7 to −0.9 |

- **Why form H swings from low to high.** Its fin term is 14% to 31% under the measured share from 8° to 12.5°, and
  past the break at roll 0° up to 56% over it (the 0.64 at 21.3°). Its body alone reads 4% to 29% high from 8° to
  21° (one point 11% low), its CP 0.5 to 3.4 calibers ahead of the measured fins-off CP. [An earlier note][bl] read
  these bodies as needing η·C_dn 0.70 to 0.80 from 8° to 17° and 0.90 at 21° (long), with HPR Sim's boattail lift.
- **At the last angle, roll 0° (20.5° to 21.4°),** form R reads 33% to 44% low, its CP 0.9 to 2.4 calibers aft; form
  H 9% to 11% high, its CP 0.6 to 0.8 caliber ahead. About the moment center the measured C_m is −1.55 to +3.33, form
  R's −4.1 to −6.8 and form H's +2.5 to +7.9; H's crosses zero at 12.0° (short) and 8.9° (long) at Mach 0.60, early.

## The crossflow Reynolds number

- **Below critical by the number.** Re on the diameter is 5.6 × 10⁵ at both Mach numbers, so Re_d·sin α is 0.98,
  1.46, 1.92 and 2.02 × 10⁵ at 10°, 15°, 20° and 21° (**Inference**). Jorgensen's C_dn stays at 1.2 below "the critical
  value of about 2 × 10⁵", then falls to 0.15 to 0.30 at crossflow Mach under 0.5 (here 0.10 to 0.29) [4, p. 15].
- **The trip leaves it open.** The grit was put there "to obtain turbulent flow over the model" [1, p. 4], and the
  supercritical fall is the boundary layer turning turbulent before it separates [4, p. 15]; the rule has no term for
  a trip. Supercritical, it gives η·C_dn of 0.11 to 0.23 (**Inference**), far under the 0.70 to 0.80 these bodies need.
- **Against a hobby rocket (Inference).** At a tip-off's 10° to 25° in a 20 mph (8.94 m/s) crosswind, a 38 to 152 mm
  tube flies at Mach 0.06 to 0.15 with Re_d 0.55 to 5.4 × 10⁵ and a crossflow Reynolds number of 2.3 to 9.3 × 10⁴
  (airspeed w/sin α, sea-level ν 1.46 × 10⁻⁵ m²/s) and no grit strip; the test is a tripped body atop that range.

## What this suggests

1. **A reference to 21° for [#1538][i1538] and [M1.14e][m1-14e], at Mach 0.60 and 0.80.** The 131 run points, with
   the report's ±0.03 and ±0.05 and the clustered readings flagged, could be committed as a fixture (NASA's work,
   readings allowed). They miss the issue's Mach-under-0.2 clause and its 21° to 25.6°; with Cranfield's table to 17°
   at Mach 0.118 ([the first note's case 1][case-1]), where form H also reads 1% to 11% low, they bracket the speed.
2. **M1.14e's cost has a measured shape to fly:** form H's fin term at 1.16 to 1.45 times Barrowman's to 12.5°,
   0.64 to 0.97 past 16.5° at roll 0°, and body lift at the measured need (η·C_dn 0.70 to 0.80 to 17°). Flying
   #1538's 13 crosswind flights with each, against form H as shipped, would bound the cost both ways.
3. **The flight page's limit, "They overstate the forces at large α"** ([flight][fl]), holds on this body only past
   the fins' break, and by roll: 8% to 17% at 0°, −1% to +8% at 22.5°, −8% to +2% at 45°. Below it, it reads low.
4. **RocketPy's form is the flattering one here:** past 16° its CP is 0.2 to 2.4 calibers aft of the measured and its
   C_N 26% to 49% low. A check holding HPR Sim to it at large angles holds it to the side this test says flatters.
5. **The 2026-12-04 idea's check-cases row** ([ideas-accuracy-3](ideas-accuracy-3.md)) has HPR Sim's half here;
   OpenRocket's needs its jar run as an oracle. [The known risk](known-risks.md) "small-angle aero at every α" can
   carry this size: form H's C_N −22% to +17% of the measured, its CP 0.5 to 2.1 calibers ahead, 8° to 21°.

## Open questions

- Is the break between 12° and 16.5° the fins' stall or the forebody's vortices on them? Oil flow, a fins-alone test
  of this planform at Mach 0.6, or the side-force plots past 12° (not read) might split them.
- Wall and sting effects from 12° to 21° are stated nowhere and bounded nowhere here.
- Does the break move below Mach 0.6? The fins note has nothing at 0.8; here 0.80 breaks no later than 0.60.
- TN D-4013's caliber drawing and TN D-4014's inches differ by up to 3% in the fin's sizes, 3.2% to 3.5% in its slope.
- Not read: the Mach 0.90 to 1.20 panels, the 2° cant runs (Figs. 8 and 10), side force and yawing moment. The
  size of any of this in a flight is unbounded here.

## Sources

NASA's reports are US government works (NTRS: public use permitted). PDF page = printed + 2 in [1] and [2], + 10 in [4].

1. J. C. Ferris, *Static Stability Investigation of a Single-Stage Sounding Rocket at Mach Numbers From 0.60 to
   1.20*, NASA TN D-4013, 1967. <https://ntrs.nasa.gov/citations/19670020050>. Printed pp. 1–8, Figs. 1, 7, 9.
2. C. D. Babb, D. E. Fuller, *Static Stability Investigation of a Sounding-Rocket Vehicle at Mach Numbers From 1.50
   to 4.63*, NASA TN D-4014, 1967. <https://ntrs.nasa.gov/citations/19670020031>. Printed pp. 1–8 (Fig. 1).
3. RocketPy 1.14.0, MIT, `rocketpy/rocket/aero_surface`, as [the first note][forms] reads it.
4. L. H. Jorgensen, *Prediction of Static Aerodynamic Characteristics for Slender Bodies Alone and With Lifting
   Surfaces to Very High Angles of Attack*, NASA TR R-474, 1977. <https://ntrs.nasa.gov/citations/19770026166>.
   Printed pp. 15–17, Figs. 1–4.
5. The project's files at f5db897a: `validation/designs/wind-tunnel-arcas-robin-{short,long}.json`,
   `validation/fixtures/aero/normal-force-vs-mach.json`, `crates/hpr-aero/src/crossflow.rs`; the notes linked above
   ([the fins note][fins]: Allen, NASA TM-2001-210652). Readings and scripts: `refs/research/`, under this note's name.

[i1538]: https://github.com/nrdptel/fusionspace-eridanus/issues/1538
[fins]: finned-normal-force-at-angle-fins.md
[afs]: arcas-fin-share-cp-station.md
[bl]: body-lift-below-critical-crossflow.md
[forms]: finned-normal-force-at-angle.md#the-two-forms
[m1-14e]: ../decisions-and-roadmap.md#m1-14e
[aero-bl]: ../physics/aero.md#body-lift
[fl]: ../physics/flight.md#aerodynamics-in-flight
[case-1]: finned-normal-force-at-angle.md#case-1-cranfields-235-in-rocket-072-caliber-fins-mach-0118
