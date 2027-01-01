# Base drag while the motor burns
Re-checked 2026-12-17: 26 claims corrected.

**In short: below Mach 1 the measured base drag with a jet stays near its power-off value on the whole base, and HPR
Sim's rule, which takes the motor case's area off the base, reads it low by about the whole base drag on a
minimum-diameter rocket.** In every cold-jet tunnel test of a flat-based cylinder read here, a jet near ambient exit
pressure *lowers* the pressure on the ring of base around it (the annulus), roughly making up for the area it takes. At
Mach 0.8 to 0.9, for sonic jets at exit-to-base diameter ratios of 0.25 to 0.75, the power-off value on the whole base
is within −0.06 to +0.01 (coefficient on the base area); Niskanen's rule, the power-off value on the annulus only, reads
low by 0.02 to 0.08. Overexpanded Mach 2 jets sit at the bands' edges through a 5° nozzle, 0.06 and 0.13 low through a
25° one. Near Mach 1.1 both mostly read low, by up to 0.11 and 0.19; from Mach 1.6 up the data move toward the annulus
rule, and a hot rocket jet raises annulus pressure by about 0.08 at Mach 1.9. Tools keep the whole base (OpenRocket
24.12, and any tool with the exit left at 0), the base less the exit (OpenRocket 26.11.beta.01 and Missile DATCOM;
RASAero II by an unpublished rule) or, HPR Sim alone, the base less the case. No test read here matches HPR boost (hot,
exit Mach near 3, near ambient, subsonic); [hot jets below Mach 1](hot-jet-subsonic-base.md) later found one, at Mach
0.9. Plot readings carry their read-off error; "Inference" marks this note's arithmetic. Sources read 2026-10-17. **Since this note,** [ADR-491](../decisions/0491-the-flat-base-held-to-its-measurements.md) has HPR Sim keep the whole base's coasting drag while a motor burns, on a coefficient held to measured bases. "HPR Sim's rule" below is the one before.

It serves M1.14f's "power-on base drag validated" item, Cavour's open power-on miss ([aero](../physics/aero.md),
"Power-on") and #222, building on [cylinder base drag](cylinder-base-drag.md) and [nozzle exits](nozzle-exits.md).

## 1. What an HPR jet looks like (Inference)

- **Diameter ratio.** AeroTech's drawn exits are 0.21 to 0.71 of the case diameter ([nozzle exits](nozzle-exits.md)
  §3). In an airframe a few mm over the case (minimum diameter) that is about 0.19 to 0.68 of the base diameter, an
  annulus of 54% to 96% of the base. In 4 in and 6 in airframes it is about 0.07 to 0.47 (annulus 78% or more).
- **Exit pressure at sea level,** from each reload's average thrust, exit and area ratio (γ 1.2 to 1.25, thrust
  efficiency 0.92 to 1.0): exit Mach 2.2 to 3.2; exit-to-ambient 0.54 to 1.53 at area ratios 4 to 7.5 (seven reloads,
  H to M, the J350W at its rated 350 N), 2.4 to 3.9 at 2.3 to 3.1 (two); it grows as the air thins with height. Thrust
  over q∞ times base area, for the seven at minimum diameter: 7 to 62 at Mach 0.3, 0.8 to 6.9 at 0.9, 0.3 to 2.5 at 1.5.

## 2. What was measured

C_pb = (p_b − p∞)/q∞ throughout; negative is suction. Base drag on an area is −C_pb times that area over the reference.

### 2.1 Tunnel tests on cylinders, cold air

- **Cubbage 1956, Mach 0.6 to 1.25:** held from upstream (no sting), turbulent layer about 0.20 base diameters,
  jets near 70 °F, one rim orifice [1] pp. 2–7; Mach 1.0 values may read too low (no wall correction) [1] pp. 6–7.
- **The jet lowers base pressure,** "in general, detrimental" below a total pressure ratio near 5 [1] p. 1; at d_j/d_b
  0.65 it beat no-jet from 6 to 7 at Mach 1.0–1.25, not by 6 at 0.6, 0.9 (Fig. 7(a)), smaller exits higher (p. 13).
- **By diameter ratio** [1] Fig. 13, pp. 43–44, ±0.01, total pressure ratio 2 (sonic exit about matched), d_j/d_b 0.25,
  0.45, 0.65, 0.75: −0.16, −0.20, −0.28, −0.30 at Mach 0.9 (no jet −0.14); −0.245, −0.41, −0.54, −0.56 at 1.1 (−0.22).
- **A Mach 2 jet,** d_j/d_b 0.75, 5° half-angle (Fig. 10(b) labels it 10°, as if the included angle; p. 5, p. 13) [1]
  Fig. 10(b), p. 35, ±0.01: exit at ambient (from Mach 1.0) −0.52, −0.43, −0.40 at Mach 1.0, 1.1, 1.2; exit 0.4 to 0.6
  of ambient, −0.32 at 0.6, −0.29 to −0.34 at 0.9. No jet −0.12, −0.14, −0.17, −0.22, −0.21 at Mach 0.6, 0.9, 1.0, 1.1,
  1.2 [1] Fig. 11(c), p. 38, where a 25° nozzle, exit 0.77 of ambient, reads −0.42 at 0.63.
- **Bromm and O'Donnell,** d_j/d_b 0.75, exit Mach 2.5 to 3.5, tripped layer [3] Fig. 4, pp. 15–17, read ±0.02. At
  exit-to-ambient 1.0 with 10° nozzles: −0.31 at Mach 1.62, −0.23 at 1.94 and −0.14 at 2.41, against about −0.15,
  −0.15 and −0.13 jet off (Fig. 3). A 20° nozzle reads 0.06 to 0.08 higher at Mach 1.94, about 0.04 at 2.41.
- **Reid and Hastings at Mach 2,** exit Mach 2, d_j/d_b 0.2 to 0.8, redrawn in MIL-HDBK-762 Fig. 5-146 [4] p. 5-214,
  ±0.01 in p_b/p∞: jet off about 0.60 (C_pb −0.14); the minimum, 0.18 to 0.20 (−0.29), at every ratio; at
  exit-to-ambient 1.0, C_pb −0.23, −0.26, −0.28, −0.20 for d_j/d_b 0.8, 0.6, 0.4, 0.2; none back to jet-off by 2.2.

### 2.2 Jet Mach number and temperature

- **Jet Mach number drops out at a fixed static pressure ratio.** Exit Mach 1.0 to 3.2 plotted against exit-to-ambient
  static pressure spread by at most 0.030, at Mach 1.91 [2] p. 19, Figs. 32–33.
- **Hot rocket jets raise base pressure, supersonic.** A propane-oxygen rocket, core near 4,200 °R [2] p. 5, gave
  curves parallel to cold air's, about 0.08 higher [2] p. 21; Fig. 40(a), Mach 1.91, d_j/d_b 0.5 to 0.71, 5.63°
  boattail: +0.065 to +0.10. The ratio of specific heats alone does not explain it [2] Fig. 41.
- **Henry and Cahn's cylinders, Mach 0.8,** sonic jets at total pressure ratio about 2 [5] Fig. 4(c), (g), pp. 16, 20,
  read ±0.01: cold −0.19 at d_j/d_b 0.248 and −0.22 at 0.351, against −0.13 and −0.135 with no jet: deeper than
  Cubbage's at the same size. Jets at 800 and 1,200 °F read +0.01 to +0.02 higher at d_j/d_b 0.248, +0.03 to +0.045
  at 0.351. None is supersonic or as hot as a solid motor's jet. Salmi's subsonic cylinder agrees on the sign [9] p. 1.

### 2.3 Flights with rocket motors burning

- **Hermes A-3A model, cordite sustainer,** d_j/d_b 0.63 (Inference), jet vanes in the jet [7] pp. 4–7. An
  overexpanded jet (exit 0.8 of ambient) raised subsonic base drag by about 100%, 15% of total drag [7] pp. 1, 14.
  Fig. 22, p. 42 (±0.005): annulus C_pb −0.13 on, −0.04 off at Mach 0.7. Underexpanded: +50% at Mach 1.1 [7] p. 15.
- **Purser, Thibodaux and Jackson** [6], boattailed finned bodies, sustainer burning. Model C at Mach 1.23 and 1.36:
  −0.26 and −0.31 on against −0.09 and −0.10 off (Fig. 6, p. 23; Inference from psia curves, ±0.02). Model D near
  Mach 0.8, exit about 2.0 times ambient: +0.12 on against +0.02 off (Fig. 7, p. 24; ±0.03).
- **Gillespie's rocket models:** annulus ratios 0.61 and 0.70 gave negative jet increments, 0.24 and 0.37 positive,
  and 30° nozzles sat above 9° ones [8] p. 3.
- **Hoerner** reads full-scale rockets near Mach 2 as about 0.1 power-off, −0.2 on the annulus power-on [10] p. 16-10.

## 3. The rules in use

- **HPR Sim** applies Niskanen's eq. 3.94 (0.12 + 0.13M² below Mach 1, 0.25/M above) to the aft base less the burning
  motors' area, floored at 0, keeping d_B/d of it behind a boattail below Mach 0.8 (ADR-362's relief;
  `base_drag_coefficient`, `DragConditions::thrusting` in `crates/hpr-aero/src/drag.rs`). The area is the case's,
  π(d/2)² with d the motor's `diameter_m`, the case outer diameter (`MotorTerms`, `crates/hpr-sim/src/dynamics.rs`); the
  nozzle exit radius there serves only the jet's damping.
- **Niskanen's thesis** subtracts "the area of the thrusting motors", so a base the motor's size has no base drag
  [12] pp. 50–51. It cites Fleeman's *Tactical Missile Design* and doesn't say case or exit.
- **OpenRocket 24.12 keeps the whole base.** The project's probe found the power-on base drag equal to the whole
  base's on all 42 flights of one data branch ([aero](../physics/aero.md), "OpenRocket's rule, for comparisons").
- **OpenRocket #3244** (merged 2026-08-25; first released in 26.11.beta.01, a pre-release of 2026-11-18 [19])
  subtracts the nozzle exit area while a motor fires, only when an exit diameter is entered; the default, 0, gives no
  correction (comment of 2026-08-25; the description still says the case) [13]. On 2026-08-14 a commenter cited an
  M1350 (75 mm case, 47 mm exit); the author wrote that Fleeman uses the exit area, the case about 2.54 times too much.
- **RASAero II** takes the exit diameter for its power-on drag [15] pp. 87, 93; its predecessor's manual, "for
  calculating the change in base drag", power-on equal to power-off at the default 0, the exhaust "helps to pressurize
  the base area" [14] p. 14. Neither gives an equation; a small exit gives "little difference" subsonic [15] p. 121.
- **Missile DATCOM** [16]: `DEXIT` 0 gives the full base drag, the exit diameter "base drag of annulus", no `DEXIT`
  none (Table 5, p. 29; p. 11). Its optional base-jet model runs above Mach 1.2 (p. 11) on inputs of Mach 2 to 5 and
  exit-to-base 0.80 to 0.95, extrapolated outside (Fig. 2, p. 32), where HPR exits and speeds lie (Inference).

## 4. The rules against the measurements (Inference)

Whole-base drag on the base area is −C_pb,on × (1 − (d_j/d_b)²). The "annulus rule" keeps the same test's power-off
C_pb on the annulus (Niskanen with the exit); "whole base" keeps it on the full base (OpenRocket 24.12). Using each
test's own power-off value isolates the jet's effect from eq. 3.94's own error. Signed error is rule minus measured.

| Source | Mach | d_j/d_b | Measured | Annulus rule | Whole base |
|:--|--:|--:|--:|--:|--:|
| [1] sonic, ratio 2 | 0.9 | 0.25–0.75 | 0.131–0.162 | −0.081 to −0.019 | −0.022 to +0.009 |
| [1] sonic, ratio 2 | 1.1 | 0.25–0.75 | 0.230–0.327 | −0.185 to −0.023 | −0.107 to −0.010 |
| [1] Mach 2 jet, 5°, exit 0.4–0.6 × ambient | 0.6–0.9 | 0.75 | 0.127–0.149 | −0.088 to −0.066 | −0.020 to +0.013 |
| [1] Mach 2 jet, 5°, exit at ambient | 1.0–1.2 | 0.75 | 0.175–0.228 | −0.153 to −0.083 | −0.058 to +0.035 |
| [5] sonic, ratio 2 | 0.8 | 0.25–0.35 | 0.178–0.193 | −0.075 to −0.056 | −0.058 to −0.048 |
| [3] exit Mach 2.5–3.5 | 1.62–2.41 | 0.75 | 0.061–0.136 | −0.070 to −0.004 | +0.014 to +0.069 |
| [4] Reid and Hastings | 2.0 | 0.2–0.8 | 0.082–0.237 | −0.117 to −0.031 | −0.094 to +0.061 |
| [2] hot sonic jet, exit 2.5 × ambient, 5.63° boattail | 1.91 | 0.5 | 0.098 (cold 0.150) | −0.004 | +0.027 |

- **Through Mach 0.9 the whole base fits better.** For sonic jets it is within −0.06 to +0.01 across d_j/d_b 0.25 to
  0.75 (lowest on Henry and Cahn's); the annulus rule reads 0.02 to 0.08 low. Overexpanded 5° jets sit at the bands'
  edges (−0.02 to +0.01; 0.07 to 0.09 low), the 25° one outside (0.06 and 0.13 low). The overexpanded Hermes flight
  agrees (0.04 and 0.05 low); Purser's D (2.0 times ambient, d_j/d_b 0.64 to 0.67 [6] Fig. 8): both 0.05 to 0.06 high.
- **Mach 1.0 to 1.2: both mostly read low,** the annulus rule by up to 0.185, the whole base by up to 0.107; the Mach
  2 jet at ambient exit has the whole base 0.03 high at Mach 1.1 and 1.2. Mach 1.0 may read low [1] pp. 6–7.
- **Mach 1.6 to 2.4: the annulus rule closes in** for d_j/d_b 0.75 (−0.004 at Mach 2.41). With the hot-jet shift of
  about +0.08 it fits within about 0.03 at Mach 1.9 to 2.0 for d_j/d_b 0.5 to 0.8.
- **HPR Sim's case rule** reads lower than the annulus rule in every row: with a case 0.95 of the base it reads 0.11 to
  0.21 low at Mach 0.6 to 1.0, nearly the whole measured base drag (0.13 to 0.23).

## 5. A worked example (Inference)

A flat-based cylinder; C_D on the base area; the power-off value from eq. 3.94; annulus rules are C_b(1 − r²), r the
exit or case diameter over the base's. Script: `refs/research/power-on-base-drag/b-scripts/compare.py`.

| Rule (diameter ratio) | Mach 0.5 | Mach 0.9 | Mach 1.5 | Mach 2.0 |
|---|---:|---:|---:|---:|
| Whole base (OpenRocket 24.12; any tool at exit 0) | 0.153 | 0.225 | 0.167 | 0.125 |
| Exit annulus, exit 0.6 | 0.098 | 0.144 | 0.107 | 0.080 |
| HPR Sim, case 0.95 (minimum diameter) | 0.015 | 0.022 | 0.016 | 0.012 |

At minimum diameter the base is nearly the reference area, so these move C_D almost one for one. At Mach 0.9 the case
rule takes 0.203 off; a 75 mm reload's 0.61 exit (AeroTech's) would keep 63% of the base drag, the case rule 10%.

Brazzel and Henderson (1966), as a US patent transcribes them [17] eqs. 101–105, set the base pressure itself from the
jet momentum flux and temperature ratios, on data from Mach 1.5 up. At an exit 0.4 of the base, exit area ratios 3.1 to
7.5, an assumed exit pressure 1.0 to 1.5 times ambient and jet γ 1.2, it gives 0.295 to 0.338 at Mach 1.5: 1.8 to 2.0
times the whole base. Five of its six cases (one at 0.51) exceed the momentum flux ratio of 0.5 the patent holds it to.
Its p_b/p∞ of 0.37 to 0.45 sits below the 0.74 that eq. 3.94 implies power-off, so part of that gap is eq. 3.94's.

## 6. What it means for the project's numbers

- **Cavour's power-on miss.** Its RASAero power-on table is within 0.001 of power-off from Mach 0.16 up; HPR Sim's
  miss is −8.3% with no relief, −18.3% at the 67 mm diameter used, −20.8% at 75 mm ([aero](../physics/aero.md),
  "Power-on"). The relief is 10 of the 18.3 points; §4's subsonic data side with no relief (Inference).
- **The supersonic private flight `C06/1`** moves about 24 points between OpenRocket's whole-base rule and HPR Sim's
  (#222). §4 says neither end is right at low supersonic speed: near Mach 1.1 both read low, the case rule most.
- **Sign.** Too little base drag under power raises the simulated apogee: safe against a waiver ceiling, flattering
  for an altitude goal or a motor choice. RocketPy computes no base term; it flies given curves [18].
- **On HPR Sim's coefficient** (eq. 3.94 with ADR-362's relief), 3 to 5 times high coasting there, the Hermes A-3A
  fixture ([accuracy](../accuracy.md)) has the exit annulus within 0.007 under power and the whole base 0.011 to 0.023
  high (largest cross-section).

## What this suggests

1. Take the nozzle exit, not the case, off the base under power when the exit is known (motor files, [nozzle
   exits](nozzle-exits.md)); with no exit, keep the whole base, as every other tool does.
2. Or, below Mach 1, keep the power-off value on the whole base under power (§4: within −0.06 to +0.01 for sonic
   jets), if the power-off value is right; use the exit annulus from about Mach 1.6, where the data support it.
3. Record the jet effect near Mach 1.0 to 1.2 as a known gap: both rules read low there, by up to 0.11 to 0.19.
4. Re-run Cavour's power-on comparison and `C06/1` under the chosen rule; pin it at a minimum-diameter and a wide base.

## Open questions

- [Hot jets below Mach 1](hot-jet-subsonic-base.md) later read one hot, near-matched jet at Mach 0.9 (AEDC FA 22) and
  found MIL-HDBK-762 Fig. 5-150 to be a cold-air correlation; Craven's [11] was read in abstract only.
- Why Henry and Cahn read 0.02 to 0.05 deeper at Mach 0.9 is not known ([transonic jets](transonic-jet-base.md) §3).
- Unread: Brazzel's reports and DATCOM's plume report (DTIC, down 2026-10-17), Fleeman (his exit rule rests on #3244's
  author). Fins at the base, motor-tube cavities and afterburning were not separated from the jet effect.

## Sources

NACA reports: US government works; MIL-HDBK-762: Distribution A; DATCOM manual: public release; the rest cited only.

1. J. M. Cubbage, Jr., NACA RM L56C21, 1956. <https://ntrs.nasa.gov/citations/19930089150>
2. L. E. Baughman, F. D. Kochendorfer, NACA RM E57E06, 1957. <https://ntrs.nasa.gov/citations/19930089763>
3. A. F. Bromm, Jr., R. M. O'Donnell, NACA RM L54I16, 1954. <https://ntrs.nasa.gov/citations/19930088494>
4. MIL-HDBK-762(MI), 1990. <https://archive.org/details/MILHDBK762DesignOfAerodynamicallyStabilizedFreeRockets>
5. B. Z. Henry, Jr., M. S. Cahn, NACA RM L56G12, 1956. <https://ntrs.nasa.gov/citations/19930089293>
6. P. E. Purser, J. G. Thibodaux, H. H. Jackson, NACA RM L50I18, 1950. <https://ntrs.nasa.gov/citations/19930086428>
7. H. H. Jackson, NACA RM SL55F15, 1955. <https://ntrs.nasa.gov/citations/20010057623>
8. W. Gillespie, Jr., NACA RM L51J29, 1951. <https://ntrs.nasa.gov/citations/19930086791>
9. R. J. Salmi, NACA RM E54I13, 1954. <https://ntrs.nasa.gov/citations/19930088483>
10. S. F. Hoerner, *Fluid-Dynamic Drag*, 1965, p. 16-10. <https://archive.org/details/FluidDynamicDragHoerner1965>
11. A. H. Craven, College of Aeronautics Rep. 129, 1960. <https://reports.aerade.cranfield.ac.uk/handle/1826.2/4803>
12. S. Niskanen, OpenRocket thesis, 2009, pp. 50–51. <https://openrocket.sourceforge.net/thesis.pdf>
13. OpenRocket pull request #3244, description and comments. <https://github.com/openrocket/openrocket/pull/3244>
14. Rogers, Cooper, *RASAero Users Manual*, 2011, p. 14. <http://rasaero.com/dloads/RASAero%20Users%20Manual.pdf>
15. Rogers, Cooper, *RASAero II Users Manual*, 2019. <https://rasaero.com/dloads/RASAero%20II%20Users%20Manual.pdf>
16. W. B. Blake, *Missile DATCOM User's Manual, 1997 Fortran 90 Revision*, AFRL-VA-WP-TR-1998-3009, pp. 11, 29, 32.
17. F. G. Moore, T. C. Hymer, US 6,721,682 B1, 2004, eqs. 101–105. <https://patents.google.com/patent/US6721682B1/en>
18. RocketPy `Rocket` reference (MIT). <https://docs.rocketpy.org/en/latest/reference/classes/Rocket.html>
19. OpenRocket 26.11.beta.01 release notes, 2026-11-18. <https://github.com/openrocket/openrocket/releases>
