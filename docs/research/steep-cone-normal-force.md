# A sharp cone's normal force past a 30° half-angle

This note asks which tables give a sharp cone's normal-force slope and center of pressure at small angles of attack
past a 30° half-angle, where the shock detaches, whether tunnel tests check them, and what reading a steeper tip as a
30° one would cost. HPR Sim's cone tables stopped at 30° then
([ADR-042, slopes to 30° from Sims's tables](../decisions/0042-cone-slopes-from-24-to-30-come-from-simss-tables.md)),
and past that the whole body fell back to slender-body theory until [ADR-489](../decisions/0489-a-shape-the-march-cant-turn-costs-its-own-share.md): −7.7% of the normal force and a center of pressure
0.81 calibers aft on the tests' rocket at Mach 3 and 4°
([#121](https://github.com/nrdptel/fusionspace-eridanus/issues/121)), among the switches [M1.14d](../ROADMAP.md)
names first. It builds on [the body gap's smaller sources](body-supersonic-gap-sources.md). Read 2026-12-16;
**Inference** marks this note's own arithmetic; slopes are per radian on the base area, in body axes.

**In short: published theory reaches 50°, a script that reproduces Sims's tables meets it within 0.13%, and a steeper
tip read as a 30° one would overstate its own normal force by 5% at 32.5° to 48% at 45°, on the conservative side.**

- **Tables past 30°.** Kopal's MIT Technical Report 3 (1947) tabulates Stone's first-order theory, the theory of Sims's
  tables, from 5° to 50° [3]; Babenko and co-authors (NASA TT F-380, 1966) give Euler solutions to 45° [4]; Sims's
  SP-3007 and SP-3004 stop at 30° [1, 2]. This note's script of Stone's theory meets SP-3007 within 1.5 × 10⁻⁵, Kopal
  within 0.08% and Babenko past 30° within 0.13% (§1, §2).
- **Where any table must stop.** The surface flow turns sonic at 36.6° at Mach 2 up to 48.7° at 3.5, and the shock
  detaches 2.7° to 4.1° later (§3). HPR Sim refuses subsonic surface flow, so the 30° edge bites from Mach 1.67.
- **Center of pressure.** A sharp cone's sits (2/3)·l·sec²θ from the apex at any Mach number, and tunnel cones follow
  that within 0.021 diameters (§4). HPR Sim's march, after TN 3527, puts it at 2/3·l: tan θ/3 calibers forward.
- **Tunnel tests.** Past 30° only 40° cones were found with the flow attached. They and 20° to 30° cones agree with
  theory within the ±2% the figures read to, except at 40° and Mach 2.30, 0.7° short of the sonic angle: 8% low (§5).
- **The 30° rule's price.** A steeper tip read as 30° has its slope overstated by 5.1% to 5.3% at 32.5°, 10.9% to
  11.5% at 35°, 25.0% to 27.2% at 40° and 46.6% to 48.2% at 45°. A cone-cylinder's slope reads high by as much; a tip
  of half the body's radius passes on 14% to 31% of it (§6). Both move a finned rocket's center of pressure forward,
  the conservative side, where the switch of the time moved it aft.

**How sure:** high on the slopes, limits and the cone's center of pressure (two tables, an independent script,
SP-3007's Table 1). Moderate on bodies: a re-implemented TN 3527 march, no measured steep-tipped body.

## 1. Which tables reach past 30°

| Source | Theory, γ | Half-angles | Mach numbers | Past 30° |
|---|---|---|---|---|
| Sims, SP-3007, 1964 [1] | Stone's first order, 1.4 | 12, 2.5° to 30° | 16, 1.5 to 20 | no |
| Sims, SP-3004, 1964 [2] | Taylor–Maccoll at α = 0, 1.4 | the same 12 | the same 16 | no |
| Kopal, MIT TR 3, 1947 [3] | Stone's first order, 1.405 | 12, 5° to 50° | irregular, to infinity | 36 rows |
| Babenko et al., TT F-380, 1966 [4] | Euler at α 2.5° to 20°, 1.4 | coefficients 5° to 45° | 2, 3, 5, 7 | 14 entries |
| NACA Report 1135, Chart 8, 1953 [5] | Kopal's, drawn | 0° to 50° | 1 to infinity | chart only |
| Jones, NRC report [6] | numerical conical flow | 25° at most | 1.8 to 7 | no |

- SP-3007 and SP-3004 cut each angle where its surface flow turns sonic, Mach 1.6710795 at 30° (SP-3007 Table 1,
  p. 19), so neither runs to detachment ([1] p. 1; [2] p. 1).
- Kopal's slope on the base area is 8·K_N/π (**Inference**, from his eq. 32, p. xii), matching SP-3007's body-axis
  values. His survey (pp. 307 to 312) has 36 rows past 30°, 4 at infinite Mach; a few last digits are unclear.
- Babenko's 69 nonzero normal-force entries (Appendix 2, p. 516) include 14 past 30°, at Mach 3, 5 and 7 only.

## 2. The slopes past 30°

The slope falls by about 0.03 per radian a degree past 30°: from 1.4497 at 30° to 0.9887 at 45° at Mach 3. The table
is this note's script [S] (**Inference**, checked below); "s" marks subsonic surface flow, where HPR Sim refuses the
tip, and "det." a detached shock.

| Mach | 30° | 32.5° | 35° | 37.5° | 40° | 42.5° | 45° | 47.5° | 50° |
|---|---|---|---|---|---|---|---|---|---|
| 2.0 | 1.3989 | 1.3306 | 1.2619 | 1.1982 s | 1.1696 s | det. | det. | det. | det. |
| 2.5 | 1.4286 | 1.3578 | 1.2838 | 1.2080 | 1.1328 | 1.0632 | 1.0228 s | det. | det. |
| 3.0 | 1.4497 | 1.3774 | 1.3013 | 1.2228 | 1.1428 | 1.0635 | 0.9887 | 0.9324 s | det. |
| 3.5 | 1.4647 | 1.3913 | 1.3139 | 1.2337 | 1.1517 | 1.0693 | 0.9886 | 0.9142 | 0.8655 s |
| 4 | 1.4757 | 1.4012 | 1.3229 | 1.2416 | 1.1584 | 1.0744 | 0.9912 | 0.9116 | 0.8432 |
| 10 | 1.5124 | 1.4337 | 1.3516 | 1.2668 | 1.1801 | 1.0924 | 1.0045 | 0.9176 | 0.8334 |

- **Against SP-3007** (Table 2, p. 20): all 19 cells at 25°, 27.5° and 30°, Mach 1.5 to 4, sit +0.9 to +1.5 × 10⁻⁵
  above it; at Mach 3 and 30°, 1.4497214 against 1.4497109.
- **Against Kopal**, run at his γ and Mach numbers: 24 rows from 25° to 50° within 0.078%. Re-read for this note: 40° at
  Mach 2.8389, K_N 0.4476 (p. 312), a slope of 1.1398, against 1.1395 here at γ 1.4.
- **Against Babenko**, his c_N/α taken to α = 0 through his two smallest angles: 1.3021 at 35° and Mach 3 (+0.06%);
  his only entries, at α 2.5°, give 1.1436 at 40° and Mach 3 (+0.07%) and 0.9947 at 45° and Mach 5 (−0.13%). Past 30°
  none is off by more than 0.13%; at 25° and 30° the worst is +0.22%, at Mach 2.
- Near detachment the slope rises again [5]; the shortcut (dC_p/dθ)/(2 tan θ) misses SP-3007 by +9% to +31%.
- **Mach 3's row held below Mach 3**, as HPR Sim does, overstates a steep cone: at 30°, +1.5% at Mach 2.5, +3.6% at 2
  and +5.0% at 1.75; at 25°, +6.4% at Mach 1.5 (SP-3007 Table 2).

## 3. Where the shock detaches and the surface goes sonic

The largest half-angle with an attached shock, and with supersonic surface flow (γ 1.4; this note's script [S]):

| Mach | 1.2 | 1.3 | 1.4 | 1.5 | 1.6 | 1.7 | 1.8 | 2.0 | 2.25 | 2.5 | 2.75 | 3.0 | 3.25 | 3.5 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| detaches, ° | 19.5 | 23.9 | 27.5 | 30.6 | 33.2 | 35.5 | 37.4 | 40.7 | 43.8 | 46.1 | 47.9 | 49.3 | 50.5 | 51.4 |
| sonic, ° | 14.2 | 18.4 | 22.1 | 25.3 | 28.2 | 30.7 | 32.9 | 36.6 | 40.1 | 42.8 | 44.8 | 46.4 | 47.7 | 48.7 |

- A 30° cone's shock attaches at Mach 1.4805 and its surface flow turns supersonic at 1.6711; 35°, 1.6787 and 1.9071;
  40°, 1.9533 and 2.2408; 45°, 2.3720 and 2.7785. At Mach 2.5, the core band's top, a table could serve tips to 42.8°.
- **Checks.** At SP-3007's Table 1 Mach numbers the sonic angle lands within 0.0003° of each angle from 12.5° to 30°
  (0.0035° at 2.5°); a second solver agrees to 0.01° at Mach 1.97, 2, 2.3 and 3, NACA 1135's Figure 4 within 0.5°.

## 4. The cone's center of pressure

- On a cone in conical flow each point's pressure acts along the surface normal, which meets the axis behind it. With
  the moment about the apex, the normal force acts (2/3)·l·sec²θ behind it, l being the cone's length (Sims [1] eq. 36,
  p. 7, "identical to those found by Kopal"; Kopal [3] eq. 31, p. xii), at any Mach number.
- That is 0.889·l at 30°, 0.994·l at 35°, 1.136·l at 40° and 1.333·l at 45°, behind the base past 35.3° (**Inference**).
  Babenko's c_m/c_N is 2/3 in every entry checked, so his moment leaves the axial pressure's couple out (**Inference**).
- **Tunnel cones follow sec².** Convair's sharp 20° and 30° cones at Mach 1.97 and 2.75, and 40° at 2.75, sit within
  0.021 diameters of it and 0.13 to 0.27 from the 2/3 point (Owens [9], Figs. 28 and 29; **Inference**). Owens finds
  sec² good for all his pointed cones but 50° at Mach 4 (p. 5); TN D-4719's 40° cone gives about 1.13·l [8].
- **TN 3527 leaves the couple out** as "small for slender bodies" (footnote 7, p. 12) [7], and so does HPR Sim's march,
  `x_cp = ∫Λrx dx / ∫Λr dx`, pinned by `a_cone_alone_carries_its_fig_2_slope_at_two_thirds_its_length`. On a cone that
  puts the center of pressure forward by (2/3)·l·tan²θ, or tan θ/3 calibers: 0.056 on a 3:1 cone, 0.192 at 30°.
- On a body the cylinder's lift dilutes it: about 0.02 to 0.05 calibers behind 3:1 to 5:1 tangent ogives, 0.09 to
  0.24 on cone-cylinders of 30° to 45° (**Inference**, the re-implemented march of §6). Forward is conservative.

## 5. Tunnel tests

- **NASA TN D-4719** [8]: sharp 40° to 80° cones, 4.80 in across, Mach 2.30 to 4.63, Reynolds number 0.8 × 10⁶ on the
  diameter. Its own 40° data in this band are at Mach 2.30 (and 4.63 above it): 0.0181 per degree (1.04 per radian,
  read ±0.02), 8% below the exact 1.131, 0.7° short of the 40.70° sonic angle. It calls 40° "generally predicted by
  exact theory" (p. 7).
- **Convair, report ZA-7-017** (Geudtner, 1955): sharp 20°, 30° and 40° cones at Mach 1.33, 1.97, 2.79 and 4.06 in
  JPL's 20-in tunnel, known only through replots [8, 9, 10]. In Owens's figures the 30° cone reads 1.405 at Mach 1.97
  and 1.445 to 1.455 at 2.75 (two readings), 0.3% to 1.0% above theory; JPL's halftone replot reads 0.7% to 2.5% low.
  The 40° cone reads 1.144 at Mach 2.75 and 1.146 at 2.96 (TN D-4719's replot), +0.6% and +0.3% (**Inference**).
- At Mach 1.97 that 40° cone is 0.25° short of detachment and 3.9° past its sonic angle, and measures 0.73, about half
  the 30° cone's slope. Owens's sharp 25° cone [9] reads 1.504 at Mach 1.97 and 1.56 to 1.57 at 2.75, within 1.5%.
  None was found between 30° and 40° or at 45°; the 50° cones tested are detached or subsonic below Mach 3.9 (§3).

## 6. What reading a steeper tip as 30° would cost

The rule always overstates a steeper tip's slope, which falls with the angle at every Mach number (§2). Its error
ε = slope(30°) ÷ slope(θ) − 1, inside the sonic angle from Mach 2 to 3.5 (**Inference**), is +5.1% to +5.3% at 32.5°,
+10.9% to +11.5% at 35°, +17.9% to +18.7% at 37.5°, +25.0% to +27.2% at 40°, +34.4% to +37.0% at 42.5° and +46.6% to
+48.2% at 45°. The measured 40° slopes give +25.9% at Mach 2.75 and +37% at 2.30, near the sonic angle.

- **A cone-cylinder.** TN 3527's Appendix C makes the cylinder's lift proportional to the cone's slope (eqs. C1 to C3,
  pp. 30 and 31), so the body's slope reads high by ε and its center of pressure stays put (**Inference**).
- **A short tip ahead of an ogive or a frustum.** Each element's loading is linear in the tip's slope, its factors set
  by the zero-α flow (eq. 19, p. 12), so the body's error is ε times the tip's share of the slope: 14% to 31% at a tip
  radius half the body's, 3.2% to 11% at a quarter, against slender-body theory's 25% and 6.25%. These come from a
  re-implementation of the march that meets TN 3527's Table I within 1.3%, run on 3:1 and 5:1 ogives or a frustum with
  2- or 10-caliber cylinders at each Mach number, every run rescaled to the exact slopes of §2 (**Inference**):

| Tip | Mach | Tip radius 1/2: slope, CP forward | Tip radius 1/4: slope, CP forward |
|---|---|---|---|
| 32.5° | 2 to 3.5 | +1.1% to +1.6%, 0.013 to 0.024 cal | +0.3% to +0.6%, 0.005 to 0.012 cal |
| 35° | 2 to 3.5 | +2.3% to +3.3%, 0.026 to 0.050 cal | +0.5% to +1.1%, 0.010 to 0.021 cal |
| 40° | 2.5 to 3.5 | +4.4% to +6.9%, 0.056 to 0.10 cal | +1.0% to +2.1%, 0.023 to 0.041 cal |
| 45° | 3 to 3.5 | +6.7% to +10.1%, 0.084 to 0.15 cal | +1.6% to +2.7%, 0.032 to 0.054 cal |

- **Which way it errs.** On a finned rocket the extra nose lift moves the center of pressure forward, so the margin
  reads low, the conservative side; normal-force loads read high. HPR Sim's old switch erred the other way.
- **The method's own reach.** TN 3527 fails where √(M² − 1)·tan δ_v is "appreciably greater than 2.5" (p. 18): 2.81
  at 40° and Mach 3.5, 2.83 at 45° and Mach 3; at Mach 3.5, 8 of the 32 runs at 40° and 45° had elements reduced to
  its generalized method. Inside the sonic angle at Mach 2.5 and below it stays within the 2.12 tested (**Inference**).

## What this suggests

- **Compute the slope past 30° from Stone's first-order theory**, the theory of every cone table HPR Sim uses, up to the
  sonic angle, checked against SP-3007's 7-digit Table 2 and against Kopal and Babenko past 30°. That closes the 30°
  switch inside the sonic angle; SP-3007's rows from Mach 1.5 would end the Mach 3 hold (+3.6% at Mach 2 and 30°).
- **If a rule comes first, keep the plain 30° value.** Scaling it by cos²θ ÷ cos²30° lands within −2.6% to −0.2% of
  the exact slope from 32.5° to 45° (**Inference**), but low, the flattering side; the plain value errs high.
- **Add the axial pressure's couple** to the march's moment (an element's arm x + r·tan δ), or name its absence on the
  aero page; §4 sizes it, and a measured steep-tipped body would confirm the body-level shift.
- **A cone fixture from the replots:** about 14 points (Convair's 20°, 30° and 40°, Owens's 25°, TN D-4719's 40°), each
  with its reading error, would be the first measured check of the cone table and of a tip's center of pressure.
- **The near-sonic fall.** One point 0.7° short of the sonic angle reads 8% below theory, so a table run to the sonic
  angle overstates the slope there (conservative); a margin short of it needs a second point.

## Open questions

- Not reached: Jones's AGARDograph 137 (1969; not on NTRS, DTIC, STO or the Internet Archive), Moretti's GASL TR 577,
  Kopal's TR 5, Convair's ZA-7-017 itself, Holt and Blackie (1956), Ferri's cone tests, AEDC's cone stability reports
  and Walchner (NACA TM 1122). Jorgensen's compilations (NASA TN D-6996, TR R-474) were not searched for cones.
- No measured body with a tip of 20° or steeper ahead of a cylinder or an ogive was found, so TN 3527's carry-over
  behind a steep cone (§6) and the body-level sec² shift (§4) are untested.
- How the α → 0 slope holds at a flight's angle of attack near the sonic angle: Babenko's c_N/α falls 0.3% to 0.5% by
  5° and 4% to 5% by 15° at 30° and 35° [4].
- Kopal's report carries MIT's 1947 copyright (p. iv), renewal unchecked, so it is cited, not copied.

## Sources

Read 2026-12-16. NTRS marks [1], [2], [7], [8], [9] and [10] public use permitted ([10] also carries JPL's 1964
copyright); they and [5] are cached under the ignored `refs/`. Kopal's, Babenko's and Jones's reports are cited only.

1. Sims, *Tables for Supersonic Flow Around Right Circular Cones at Small Angle of Attack*, NASA SP-3007, 1964:
   pp. iii, 1, 7 (eq. 36), Table 1 p. 19, Table 2 p. 20. <https://ntrs.nasa.gov/citations/19640015103>
2. Sims, *Tables for Supersonic Flow Around Right Circular Cones at Zero Angle of Attack*, NASA SP-3004, 1964:
   pp. iii, 1. <https://ntrs.nasa.gov/citations/19640009035>
3. Kopal and staff, *Tables of Supersonic Flow Around Yawing Cones*, MIT Center of Analysis Technical Report 3, 1947
   (DTIC AD0684051): pp. iv, v, xii (eqs. 31, 32), 307 to 312. <https://archive.org/details/DTIC_AD0684051>
4. Babenko, Voskresenskiy, Lyubimov and Rusanov, *Three-Dimensional Flow of Ideal Gas Past Smooth Bodies*, NASA TT
   F-380, 1966: pp. 100 to 104, Appendix 2 p. 516. <https://archive.org/details/nasa_techdoc_19660015733>
5. Ames Research Staff, *Equations, Tables, and Charts for Compressible Flow*, NACA Report 1135, 1953: Figure 4 p. 625,
   Chart 8. <https://www.nasa.gov/wp-content/uploads/2023/03/equations-tables-charts-compressibleflow-report-1135.pdf>
6. Jones, *Numerical Solutions of the Flow Field for Conical Bodies in a Supersonic Stream*, NRC Canada, about 1968
   (DTIC AD0686646). <http://web.archive.org/web/20170222210729/http://www.dtic.mil/dtic/tr/fulltext/u2/686646.pdf>
7. Syvertson and Dennis, *A Second-Order Shock-Expansion Method Applicable to Bodies of Revolution Near Zero Lift*,
   NACA TN 3527, 1956: pp. 12, 18, 30, 31, 35 to 37. <https://ntrs.nasa.gov/citations/19930084226>
8. Campbell and Howell, *Supersonic Aerodynamics of Large-Angle Cones*, NASA TN D-4719, 1968: pp. 1, 3, 4, 7, Figs.
   7(a), 9. <https://ntrs.nasa.gov/citations/19680022079>
9. Owens, *Aerodynamic Characteristics of Spherically Blunted Cones at Mach Numbers from 0.5 to 5.0*, NASA TN D-3088,
   1965: pp. 4, 5, Figs. 21, 22, 28, 29. <https://ntrs.nasa.gov/citations/19660002849>
10. Nichols and Nierengarten, *Aerodynamic Characteristics of Blunt Bodies*, JPL TR 32-677 (NASA CR-59914), 1964:
    Table 1 p. 2, Fig. 4(a) p. 5, p. 15. <https://ntrs.nasa.gov/citations/19650003700>

[S] This note's scripts of the Taylor–Maccoll equation and Stone's first-order theory, in plain Python, run 2026-12-16.
