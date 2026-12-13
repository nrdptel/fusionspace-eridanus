# The attached boattail rule from Mach 1.0 to 1.5: the chart's source, and steep cones against it

**In short: HPR Sim's attached boattail drag is MIL-HDBK-762's chart for conical boattails (Fig. 5-122). Neither
that handbook nor the 1968 one it replaced names a source for it. It agrees with Jack's second-order theory (NACA TN
2972), which was computed only from Mach 1.5 to 4.5 and at 3° to 11°. Against 13 measured jet-off conical boattails
from three facilities, 30 readings from Mach 1.2 to 1.47, the rule reads +3.3% to +13.9% high at 8° to 10°, +14.9%
to +33.8% at 15° and +27.0% to +51.8% at 16°. The excess follows the half-angle, not the chart's x, the Mach number,
the boundary layer or the cap, and it hasn't faded by Mach 1.47.** Measured drag is 0.55 to 0.80 of the 2-D limit
(the pressure after a two-dimensional Prandtl–Meyer turn, over the annulus) at every angle; the rule's value climbs
to 0.74 to 1.00 of it at 15° and 16°. At 15° an exact inviscid solution (the method of characteristics) reads 3% to
11% above the measured drag, and the rule 10% to 16% above that solution: most of the excess is the chart carried
past the theory under it, the rest viscous (**Inference**). No cited correction found applies without a computed
pressure distribution; Morris's 1961 design curves claim the transonic range but are unread. **How far to trust
it:** values are read off scans to ±0.002 to ±0.018 in C_D; the 15° excess rests on five boattails in two
facilities, the 16° on Cubbage's alone, and the inviscid and viscous split on six points from one report, read by
pixel. It bears on #72 (steep boattails read high) and M1.14c's transonic gaps.

## 1. What HPR Sim does

The rule ([aero.md](../physics/aero.md#boattails-faster-than-sound), `hpr_aero::afterbody`) reads y = 4 C_D (l/d₁)²
off Fig. 5-122 at x = √(M² − 1)/(2 l/d₁) for area ratios a = (d₂/d₁)² of 0.25 to 0.80; caps it at the 2-D limit
−C_p,PM(M, θ)(1 − a); past the chart's end at x = 1.4 closes on that limit as 1/x; holds its Mach 1.2 value from
Mach 1 to 1.2; and from 16° to 30° blends to separated flow. C_D is the boattail's surface pressure drag on its fore
cross-section throughout; closure is d₂/d₁, l the length, θ the half-angle. The parent note
([steep-boattail-transonic-drag](steep-boattail-transonic-drag.md) §6) called the 16° excess an attached-flow error.

## 2. Where Fig. 5-122 comes from

- **No source is named.** MIL-HDBK-762's caption (printed p. 5-187) carries no reference, unlike its neighbors, and
  the method text (p. 5-47) cites none [1]. The chapter's boattail references are measured jet and base-pressure
  reports, among them Rubin, Brazzel and Henderson (1970, Mach 2.0 to 3.5) [1].
- **The 1968 predecessor has the same chart, also uncited.** AMCP 706-280's Fig. 8-30 (printed p. 8-47) has the same
  axes, curves (a = 0.25 to 0.80) and inset, and its text (p. 8-46) has no reference [2]. So no work from 1970 on is
  the source, Rubin, Brazzel and Henderson included. The Navy handbook MIL-HDBK-762 cites for other charts, NAVWEPS
  1488 Vol. 3 §8 (1961), has no such chart, only conical boattail pressures (§4.4) and drag at Mach 1.91 (§7) [3].
- **The same axes appear in Krasnov (1964).** RAND's translation, Fig. 119 (p. 365), plots 4λ²C_D against
  (1/2λ)√(M² − 1), λ the length in diameters, a = 0.25 to 0.85, second-order theory solid, linear dashed and above
  it [4]. Its editor, D. N. Morris, writes that only his 1961 paper and Jack's TN 2972 give general inviscid drag of
  conical boattails, and that it is not apparent Fig. 119 comes from either (p. 333) [4].
- **Morris (1961)** [5] gives inviscid "summary design curves" for conical and ogive boattails over the transonic
  to hypersonic range, from exact or nearly exact supersonic solutions and "a limited amount of test data and theory
  in the transonic region" (abstract). Unread: a paid journal article, whose site stopped the browser at a bot check.
  Huth's RAND RM-905 (1952) covers boattails from Mach 1.5 up per its abstract [6]; its file returned 403 and 404.
  **Inference:** the chart is inviscid theory in linear theory's similarity variables, likely Jack's or Morris's.

## 3. Jack's points, and where steep cones sit

- **Method and points.** Van Dyke's second-order theory by TN 2744's procedure, free-stream flow at the shoulder
  (p. 2) [7]: Mach 1.5 to 4.5, a = 0.200 to 0.800, 3° to 11° (p. 1), in panels at Mach 1.5, 2.5, 3.5 and 4.5 with
  curves at 3°, 5°, 7°, 9° and 11° (pp. 8–11) [7]. **No computed point lies below Mach 1.5.** Each
  solution stops where the Mach cone from the shoulder reaches ten times the local radius (p. 2), so his points
  cover only x ≥ 1/(10√a − 1) (**Inference** from Fig. 3(a)'s end points): x ≥ 0.25 at a = 0.25, 0.13 at a = 0.80.
  He compares with no experiment and names no failure at low Mach or steep angles [7].
- **The chart against Jack.** Over the project's fixture of Jack's values (`validation/fixtures/aero/`
  `measured-boattails.json`, 95 of its 151 rows inside the chart), the chart is 0.90 to 1.08 of Jack for a ≤ 0.6
  (83 rows) and 0.99 to 1.39 for a = 0.7 and 0.8 (12 rows), with no trend in Mach or angle.
- **What the chart drops.** At fixed a, x = β tan θ/(1 − √a), β = √(M² − 1): the chart takes Mach and angle only
  through x, which Jack's points test only for β/tan θ of 5.75 (Mach 1.5, 11°) or more. Behind a corner, Van Dyke's
  second-order result turns transonic once β is of order (tan θ)^(1/3) (TN 2744, pp. 9–10, eq. 12c) [8]; that ratio
  is 1.93 at Jack's harshest point and 1.0 to 1.3 for 15° at Mach 1.2 to 1.3 (**Inference**: in the transonic band).

| boattail | l/d₁ | a | x at Mach 1.1 / 1.2 / 1.3 / 1.5 | β/tan θ, Mach 1.2 / 1.3 | rule over the 2-D limit, 1.2 |
|---|---|---|---|---|---|
| Cubbage 16°, closure 0.70 | 0.52 | 0.49 | 0.44 / 0.64 / 0.80 / 1.08 | 2.30 / 2.88 | 0.98 |
| Cubbage 16°, 0.55 | 0.78 | 0.30 | 0.29 / 0.43 / 0.53 / 0.72 | 2.30 / 2.88 | 0.84 |
| Compton and Runckel 15°, 0.48 | 0.97 | 0.23 | 0.24 / 0.34 / 0.43 / 0.58 | 2.48 / 3.10 | 0.73 |
| Compton and Runckel 15°, 0.67 | 0.62 | 0.45 | 0.37 / 0.54 / 0.67 / 0.91 | 2.48 / 3.10 | 0.90 |
| Harrington 15°, 0.68 | 0.60 | 0.46 | 0.38 / 0.56 / 0.70 / 0.94 | 2.46 / 3.08 | 0.91 |

So the steep cones sit inside Jack's x and a at Mach 1.2 to 1.5 (Jack's Mach 1.5, 9° point is at x = 0.59 for
a = 0.49) but at β/tan θ of 2.3 to 3.1, and 3.9 to 4.2 even at Mach 1.5. At Mach 1.2 and 1.3 the chart sets every
value in the table, below the cap; only Cubbage's 0.70 boattail meets the cap, at Mach 1.1. Inside the chart's x,
Jack's drags reach at most 0.90 of the 2-D limit (Mach 1.5, 11°); the rule puts that 16° boattail at 0.98 of it.

## 4. Measured boattails, Mach 1.2 to 1.47

Thirteen jet-off conical boattails: Cubbage's 8° and 16° [13] (Langley, held from upstream on a tube, δ/d about
0.20), Compton's 10° [14] and Compton and Runckel's 15° [9] (Langley 16 ft tunnel, floor strut, δ/d about 0.11),
Harrington's 15° [15] (Lewis 8 by 6 ft, ceiling strut, δ/d about 0.19 from its momentum thickness). "Rule" is the
attached value before the separation blend, from a Python copy of `afterbody.rs` matching all 39 of the drag
fixture's Mach 1.2 to 1.3 values within 0.00005. Error = rule over measured, less 1.

| boattail (closure, l/d₁) | Mach | x | measured C_D | rule | error | measured over 2-D limit |
|---|---|---|---|---|---|---|
| 8°, Cubbage (0.70, 1.07) | 1.2, 1.28 | 0.31, 0.37 | 0.093, 0.087 | 0.099, 0.090 | +6.8%, +3.3% | 0.56, 0.60 |
| 8°, Cubbage (0.85, 0.53) | 1.2, 1.28 | 0.62, 0.75 | 0.069, 0.061 | 0.079, 0.068 | +13.9%, +10.9% | 0.76, 0.78 |
| 10°, Compton | 1.2 to 1.3 | 0.34 to 0.70 | 0.098 to 0.144 | 0.101 to 0.150 | +3.4% to +9.2% | 0.64 to 0.80 |
| 15°, Compton and Runckel | 1.2, 1.3 | 0.34 to 0.72 | 0.180 to 0.244 | 0.207 to 0.296 | +14.9% to +30% | 0.61 to 0.80 |
| 15°, Harrington (0.68, 0.60) | 1.2, 1.27 | 0.55, 0.65 | 0.199, 0.177 | 0.261, 0.232 | +30.9%, +31.0% | 0.70, 0.70 |
| 15°, Harrington | 1.37, 1.47 | 0.78, 0.90 | 0.1545, 0.135 | 0.202, 0.181 | +31.0%, +33.8% | 0.70, 0.69 |
| 16°, Cubbage (0.70, 0.52) | 1.2, 1.28 | 0.64, 0.77 | 0.195, 0.176 | 0.275, 0.242 | +41.2%, +37.4% | 0.70, 0.71 |
| 16°, Cubbage (0.55, 0.78) | 1.2, 1.28 | 0.43, 0.51 | 0.212, 0.203 | 0.322, 0.285 | +51.8%, +40.5% | 0.55, 0.60 |
| 16°, Cubbage (0.85, 0.26) | 1.2 | 1.28 | 0.120 | 0.152 (capped) | +27.0% | 0.79 |

Compton's 10° closures are 0.65, 0.72 and 0.79 (l/d₁ 0.59 to 0.99); Compton and Runckel's 15° ones 0.48, 0.59,
0.67 and 0.70, the last 14.6° (l/d₁ 0.58 to 0.97).

- **New readings.** Cubbage's 8°, closure 0.85 boattail: 0.069 ± 0.005 at Mach 1.2 and 0.061 ± 0.008 at 1.28,
  by pixel from Figs. 9(a), 7(d) and 8(d) (pp. 51, 32, 43) [13]. Harrington's 15° jet-off fairing, traced at 300
  dpi from Fig. 13(a) (p. 64): 0.211, 0.199, 0.177, 0.1545 and 0.135 at Mach 1.1, 1.2, 1.27, 1.37 and 1.47, ±0.006
  [15]; the report names 1.20, 1.27 and 1.47 as test points (p. 8), so 1.37 is read off the fairing.
- **At Mach 1.1**, where the rule holds its Mach 1.2 value and [9] leaves its points out of the fairing (strut
  shocks may strike the model): 8° −5.4%, 10° +0.7% to +5.3%, 15° +11.4% to +23.5%, 16° +26.9% and +34.1%. The
  chart itself there would read +13.8% to +66.1%: drag peaks near Mach 1.05 ([9], [15]), so the hold lowers the
  error rather than causing it.
- **The parent note's figures hold:** 15° and 16° of like closure agree within 6.7% at Mach 1.2 to 1.3; the fixture's
  16° rows at closures 0.70 and 0.55 read +36.9% to +51.3% at 1.2 and 1.28; accuracy.md's +26.4% to +54.2% holds.

## 5. What carries the excess (Inference)

- **The half-angle, not x or Mach.** Least-squares lines of the error over the 30 readings: θ gives R² 0.72 (rms
  residual 7.5%), tan θ/β 0.60, δ/d 0.28, l/d₁ 0.16, x 0.10. Near x 0.55 to 0.64, 8° reads +14%, 10° +6% to +9%,
  15° +16% to +31%, 16° +41%. All 30 readings, 8° included, lie below Jack's β/tan θ of 5.75, and near 3.8 to 4.0 a
  10° boattail (Mach 1.2) reads +9% where Harrington's 15° (Mach 1.47) reads +34%.
- **Not the boundary layer.** Compton and Runckel's 15°, 0.67 (δ/d 0.11) and Harrington's 15°, 0.68 (δ/d 0.19)
  read 0.200 and 0.199 at Mach 1.2, both +23% to +31% high at 1.2 and 1.3. The 16° rows sit about 15 points higher
  because Cubbage's 16° drags are 2% to 6% under the others' 15° ones where the rule expects 6% to 14% more: his
  facility or a start of separation at 16° could do it, and nothing here bounds either.
- **Not the cap.** Only one reading is capped. At 15° and 16° the rule, cap included, is 0.74 to 1.00 of the 2-D
  limit, so no cap at that limit can bring it to the measured 0.55 to 0.80.
- **Why the angle.** The measured drag tracks the expansion's pressure: over the 2-D limit it shows no trend with
  angle (mean 0.695, R² 0.00). The chart grows with slope as linear theory does, the 2-D pressure in proportion to
  tan θ/β, while the exact expansion grows less: at Mach 1.2 its C_p at 16° is 1.68 times that at 8°, against 2.04
  for the slope (this note's Prandtl–Meyer computation, γ = 1.4).
- **The split at 15°.** Compton and Runckel compared their jet-off boattails with the axisymmetric method of
  characteristics at Mach 1.22 and 1.32 (Fig. 10, p. 44): it matched except at 15°, where it missed the higher
  pressure near the base (p. 11) [9]. Read by pixel (±0.002), characteristics are 3% to 11% above the measured 15°
  drag at l/d 0.6 to 1.0 and the rule 10% to 16% above characteristics, so 55% to 85% of the rule's excess (in log
  ratio) is the chart past exact inviscid theory and the rest viscous. Characteristics give 0.66 to 0.80 of the
  2-D limit there, rising with x from 0.35 to 0.72.

## 6. Corrections: what the sources offer

- **Exact inviscid theory** (characteristics, [9]) removes most of the 15° excess, but needs a solution per shape
  and Mach number, a computed pressure distribution HPR Sim doesn't make.
- **A boundary layer alone does not.** At Mach 1.91, characteristics overstate the side pressure drag of 5.63° to
  9.33° boattails by about 18% to 20% at δ/d near 0.06, linear theory more (pp. 1, 17), and a smaller effective
  angle alone would not reconcile the measured pressures (p. 7) [10]. At Mach 3.12, second-order theory fits a parabolic
  boattail at Reynolds numbers of 8 to 14 million (Fig. 5, p. 5) and a 7.13° cone at 14 million (Fig. 3) [11].
- **Empirical.** Stoney fits Jack's values with a 1/M form (TR R-100, eq. 1, p. 14), calls their match to free
  flight at Mach 1.2 "somewhat fortuitous" (Fig. 13(a), p. 17) and expects theory to overestimate drag at slopes of
  about 15° or more (p. 14) [12]. His eq. 1 as printed gives about a third of Jack's values (0.35 to
  0.37 on average by Mach number): its basis is unclear, so it is no correction as it stands (**Inference**).
- **Transonic similarity.** No open boattail correlation in such a variable was found. Scaling the chart by exact
  over linear shoulder pressure has no support: over Jack's points it runs 0.66 to 0.94, the chart over Jack flat.
- **Subscription only.** ESDU 78041 (conical boattails, transonic) and 00026 (supersonic boattail pressure drag)
  are titled for this; their pages returned 403 and the items are paid [16]. Unread.

## What this suggests

- **The excess is the attached rule's, in thin layers too, to Mach 1.47.** aero.md's steeper boattails "in a thick
  boundary layer" names Cubbage's tests, not the cause: 15° ones at δ/d 0.11 read +15% to +30% high (§4).
- **Rows for the fixture (M1.14c).** Beyond the parent note's [9] rows: Harrington's 15° at Mach 1.2, 1.27, 1.37
  and 1.47 (a fairing, ±0.006) and Cubbage's 8°, closure 0.85, at Mach 1.2 and 1.28. Expected: steep attached
  boattails gain a second and third facility and reach Mach 1.47 (+31% to +34%), and an 8° boattail sits at a 16°
  one's x (+11% to +14%).
- **A correction to test keys on angle or on the 2-D limit's share, not on x or Mach.** Measured over the rule is
  0.94 (0.88 to 0.97) at 8° to 10°, 0.80 (0.75 to 0.87) at 15° and 0.72 (0.66 to 0.79) at 16°. One candidate,
  below Jack's β/tan θ of 5.75: the drag as a share of the 2-D limit fitted to characteristics (0.66 to 0.80 at
  15°); for Cubbage's 16°, 0.70 boattail a share of 0.78 to 0.80 gives 0.22 at Mach 1.2 and 0.19 to 0.20 at 1.28,
  against the rule's 0.275 and 0.242 and the measured 0.195 and 0.176. A fit of these readings,
  C_D ≈ (0.883 − 0.264 l/d₁) times the 2-D limit, has 6.6% rms against the rule's 23.5%, but reads 5% to 57% low on
  the fixture's Mach 1.59 and 1.91 boattails: a local fit, not a model. Both are ideas, not cited methods.
- **The side it errs on.** High drag makes apogee read low for a steep boattail flown past Mach 1: the side that
  flatters a waiver's ceiling.

## Open questions

- Morris (1961) [5]: do his transonic boattail curves go below Mach 1.5 for 15° and 16°, and is Fig. 5-122 his?
- A published characteristics or Euler solution for 16° conical boattails at Mach 1.1 to 1.3, to test the share.
- Cubbage's low 16° level: his tunnel, or the start of separation? A Mach 1.2 pressure row on a 16° cone would tell.
- No jet-off conical boattail of 11° to 14° was found, nor any 15° to 16° above Mach 1.47. Silhan and Cubbage's
  RM L56K22 is still known only by its catalog record. TN D-4821 [17] has 10° boattails to Mach 1.3 as boattail
  plus base drag only; its boattail share needs the base curves subtracted.
- Not read: Cubbage's 8°, 0.85 boattail at Mach 1.1 and his 16°, 0.85 at 1.1 and 1.28.

## Sources

All read 2026-12-13; cached copies stay under `refs/`, never committed. [1]–[3] and [6]–[17] are U.S. Government
works; [4] and [5] are RAND and AIAA copyright, cited only; [16] is abstracts of subscription items.

1. MIL-HDBK-762(MI), 1990. <https://archive.org/details/MILHDBK762DesignOfAerodynamicallyStabilizedFreeRockets>
2. AMCP 706-280, *Design of Aerodynamically Stabilized Free Rockets*, 1968. <https://archive.org/details/DTIC_AD0840582>
3. NAVWEPS Report 1488 Vol. 3 §8, 1961. <https://archive.org/details/DTIC_ADA279187>
4. N. F. Krasnov, ed. D. N. Morris, *Aerodynamics of Bodies of Revolution*, RAND R-455-PR, 1970.
   <https://www.rand.org/pubs/reports/R0455.html>
5. D. N. Morris, "A Summary of the Supersonic Pressure Drag of Bodies of Revolution", *J. Aerospace Sci.*, July
   1961, abstract page. <https://www.rand.org/pubs/external_publications/EP19610701.html>
6. J. H. Huth, RAND RM-905, 1952, abstract page. <https://www.rand.org/pubs/research_memoranda/RM905.html>
7. J. R. Jack, NACA TN 2972, 1953. <https://ntrs.nasa.gov/citations/19930083638>
8. M. D. Van Dyke, NACA TN 2744, 1952. <https://ntrs.nasa.gov/citations/19930083480>
9. W. B. Compton III, J. F. Runckel, NASA TM X-1960, 1970. <https://ntrs.nasa.gov/citations/19700013329>
10. E. M. Cortright Jr., A. H. Schroeder, NACA RM E51F26, 1951. <https://ntrs.nasa.gov/citations/19930086724>
11. B. Moskowitz, J. R. Jack, NACA RM E54B11, 1954.
12. W. E. Stoney, NASA TR R-100, 1961.
13. J. M. Cubbage Jr., NACA RM L57B21, 1957. <https://ntrs.nasa.gov/citations/19930089627>
14. W. B. Compton III, NASA TN D-6789, 1972. <https://ntrs.nasa.gov/citations/19720019347>
15. D. E. Harrington, NASA TM X-1785, 1969. <https://ntrs.nasa.gov/citations/19690017598>
16. ESDU 78041 and 00026, catalog pages (403). <https://www.esdu.com/cgi-bin/ps.pl?t=doc&p=esdu_78041f>
17. W. B. Compton III, NASA TN D-4821, 1968. <https://ntrs.nasa.gov/citations/19680027582>
