# What leading-edge radius the Basic Finner's models and grids carried

**In short: every drawing that dimensions the fin edge gives a radius of about 0.1 mm, and none was measured.** The
Basic Finner's drag faster than sound reads 0.072 to 0.100 low in HPR Sim, Mach 1.832 to 3.147
([#1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513)). Its parent note,
[basic-finner-drag-breakdown](basic-finner-drag-breakdown.md), put about half of that in the fins' rounded leading
edges, from DREV's "radius 0.004 cal". This note asks where that radius comes from and how much drag it is worth.
"Inference" marks this note's own arithmetic.

- **The radius is a drawing value, about 0.1 mm at every scale.** DREV and DRDC draw R 0.004 d on 30 mm models
  (0.12 mm); AEDC drew 0.002 d on a 1.8 in model (0.09 mm), 0.001 d on a 4.5 in one (0.11 mm), and the only
  tolerance found, a 0.003–0.005 limit, on a 1.25 in one. No report measured an edge (§1).
- **ARL's "sharp leading edges" sits beside DREV's R 0.004 drawing in the same reports.** Neither ARL report says
  which its grid carried. One published grid (Makeich and Kryukov, 2018) meshed R 0.004 d. No grid of this body was
  run with and without the radius (§2).
- **The drag of a 0.004 d edge holds up: 0.041 to 0.047 at Mach 2.375, close to the parent's 0.046.** Cylinder,
  flat-plate and design-method data agree within a few percent on the edge alone. Corrections for the 2.29° wedge
  leave 0.035–0.043 at Mach 1.832 and 0.045–0.050 at 3.147 (§3). No test varies the radius on an unswept wedge fin.
  The one test that varies the radius on an airfoil (Graham, Mach 1.4) found a third of the estimate, for reasons
  that fade on a thin wedge at higher Mach.
- **So the edge term's size rests on a radius no one measured.** Each 0.001 d of radius is worth about 0.012 in C_X
  at Mach 2.375 (**Inference**). If DREV's shop held the drawing, the edges carry 36% to 52% of the gap from Mach
  1.832 to 2.718 (§4).

## 1. What the models carried

- **DREV-TM-9703 [S1] and DRDC TM 2002-136 [S2], 30 mm models:** "very sharp with a radius 0.004 cal" (S1 p. 3,
  PDF p. 16; S2 p. 3, PDF p. 18), and "R 0.004" on each drawing (S1 Fig. 2, PDF p. 53; S2 Fig. 1, p. 33). That is
  0.12 mm, with no tolerance.
- **AEDC-TR-76-58 [S3], 1.8 in:** Fig. 2, "0.002 d Radius" on the fin's leading edge (p. 21, PDF p. 25): 0.09 mm.
- **AEDC-TSR-78-P5 [S4], 4.5 in:** Fig. 1, "0.001 D Radius" (p. 16, PDF p. 19): 0.11 mm; run at Mach 0.22–1.15 only.
- **AEDC-TR-75-43 [S5], 1.25 in, a pitch-damping test, the only tolerance found:** Fig. 2a gives "R" as limits
  0.005 over 0.003 (p. 14, PDF p. 16). They carry no "d" while every other length there does, though the figure
  says "Dimensions in Calibers": 0.0024–0.0040 d if inches, 0.003–0.005 d if calibers.
- **NAVORD 4516, 6652 and 6025 [S6–S8] and BRL Report 934 [S9]:** wedges drawn pointed, or "8% thick wedge-airfoil
  sections" (S9 PDF p. 8, with a photograph only); no edge dimension.
- **No source measured an edge.** DREV's Table II gives each round's diameter, mass, inertias, length and center of
  gravity (PDF p. 37), not its edges. One DREV round's steel fins ablated near 1,520 m/s, which DREV puts down to
  heating at their "very sharp leading edge" (p. 11, PDF p. 24).
- **The radius stays near 0.1 mm while the caliber changes fourfold.** The four dimensioned models carry 0.08 to
  0.16 mm on bodies of 30 to 114 mm (**Inference**). That reads like a shop's edge-break limit, not a scaled shape,
  so the radius in calibers depends on which model's data a comparison uses.
- **BRL drew a finite edge before the Basic Finner.** BRL Report 711 (1949) [S10], a 16% wedge-finned body, not this
  one, gives a 0.006 in leading-edge flat with face angles held to ±3′ (Fig. 8, p. 28): 0.0076 d on its body.
- **How small edges were measured when it mattered.** NACA TN 3391 [S11] ground its models' edges flat and measured
  them at ×500 under a microscope: 0.0003–0.0010 in, worth 8% to 16% of the friction drag (p. 8, PDF p. 10). DREV's
  drawn edge is 0.0094 in across, 9 to 31 times wider (**Inference**). No Basic Finner report describes such a check.

## 2. What the grids carried

- **ARL-TR-6725, 2013 [S12]:** "four 1 × 1 caliber fins with sharp leading edges" (p. 8, PDF p. 18), yet its Fig. 2
  is DREV's drawing with "R 0.004" (p. 9). It reports a zero-lift drag curve (Fig. 5).
- **ARL-TR-6960, 2014 [S13]:** "has a sharp leading edge" (p. 8, PDF p. 16); Fig. 2 again shows "R 0.004" (p. 9).
- **Bartowitz, AFIT thesis, 2008 [S14]:** "nearly to a sharp edge, with a radius of 0.004 calibers" (p. 42).
- **Makeich and Kryukov, 2018 [S15]:** a "simple blunted wedge profile", with 0.09 mm cells at the "fins blunted
  leading edges" (pp. 2–3). It reports C_X (Fig. 19).
- **de Briey, PhD thesis, 2021 [S16]:** Fig. 8.3 marks "r=0.004 d" (p. 127); whether the mesh had it is not said.
- **Shelton, Martin and Silva, 2018 [S17]:** "A leading edge fillet is added with r/D = 0.005" (p. 6); damping only.
- Only ARL-TR-6725, Makeich and Kryukov, and de Briey report zero-lift drag at Mach 1.5–3.2.

- **ARL's "sharp" may only repeat DREV's "very sharp".** Both ARL reports print DREV's drawing, R 0.004 included, on
  the page after the word. ARL-TR-6725's grid figure (Fig. 4e, p. 11) is too coarse to show the edge, and its
  0.0005 mm first-cell spacing (p. 10) is normal to the wall, silent on cells along an arc. The grid could hold
  either. ARL-TR-6725 also calls its other finner's fins sharp-edged beside a drawing marked R 0.004 (p. 9).
- **The one grid that meshed the radius lands near ARL's.** Makeich and Kryukov's Fig. 19, read by eye (±0.01),
  gives C_X about 0.48 at Mach 2.41 and 0.38 at 2.97 (p. 8, PDF p. 9). The parent note read ARL's curve as 0.488 at
  2.375 and DREV gives 0.484. With a 0.09 mm cell, the 0.12 mm half-circle gets about four cells (**Inference**).
  Their solution uses 2.7 million cells (p. 2) and names no turbulence model (p. 4); it and the ±0.01 reading are
  each as uncertain as the 0.04 between a sharp and a rounded edge. So the near-match leans toward ARL's grid
  also carrying a radius, but cannot show it (**Inference**).

## 3. How much drag a 0.004 d edge makes

The parent note sized the term as a half-cylinder across the stream on four edges' frontal area, 0.0407 of the body's
cross-section: (2/3) C_p,stag at its center, up to 0.69 C_p,stag. Here is what the data say about that, and about
an edge rounded tangent to a thin wedge's faces, which is not a cylinder standing alone.

**The edge alone agrees across three sources, within a few percent.**

- **Circular cylinder, NACA TN 2960 [S18].** C_D "about 1.34 at a Mach number of 2.9", the separated rear "only
  10 percent" of it (pp. 1, 7), so the front carries 0.69 C_p,stag (**Inference**). "No effects of Reynolds number
  were found" in the supersonic tests, Re_D 0.13 × 10⁶ to 1.3 × 10⁶ (pp. 1, 3).
- **Round edges on flat plates, Hoerner [S19].** Fig. 24 (p. 18-15) plots the edge's drag over C_p,stag, measured
  by pixels on a render (±0.01): 0.626 at Mach 1.41 and 0.660 at 1.81, about 0.68 near Mach 3. On a flat plate
  the faces carry no pressure drag, so this is the edge's whole increment.
- **USAF DATCOM §4.1.5.1 [S20].** It adds "the pressure drag of a blunt leading edge to the wave drag of the basic
  wing with an assumed sharp leading edge" (p. 4.1.5.1-16), with C_D,LE = 1.28 M³/(1 + M³) unswept on frontal area
  2r per span (Fig. 4.1.5.1-30), "substantiated over the Mach number range from 0.5 to 8.0" (p. 4.1.5.1-17). That
  is 1.101, 1.191, 1.219 and 1.240 at Mach 1.832, 2.375, 2.718 and 3.147: 0.68 to 0.70 C_p,stag (**Inference**).

**Three corrections for an edge on a 2.29° wedge, each 10% or less (Inference).**

- **The sharp apex it replaces.** The arc removes faces 2r tall that carried the wedge's own pressure, C_p 0.055,
  0.039, 0.034 and 0.029 by oblique-shock theory: −0.0022, −0.0016, −0.0014 and −0.0012 in C_X.
- **Low pressure behind the shoulder.** Hoerner's eq. 45 (p. 18-14), C_p = 0.1 − 0.6/M², a hypersonic fit used
  here beyond its range, sits 0.133 below the wedge face at Mach 1.832, 0.046 at 2.375, 0.015 at 2.718 and above it
  at 3.147. Over 3 to 10 edge thicknesses of face that is −3% to −10% at 1.832 and −1% to −3% at 2.375.
- **The fin root in the body's boundary layer.** A one-fifth-power estimate makes that layer 0.10–0.15 d thick near
  the fins, so 10–15% of each edge sees a lower pitot pressure: of order −5%, with no source to bound it.

| Mach | parent | edge alone (Hoerner, 0.69, DATCOM) | apex | band with all corrections |
|---:|---:|---:|---:|---:|
| 1.832 | 0.044 | 0.0437–0.0457 | −0.0022 | 0.035–0.043 |
| 2.375 | 0.046 | 0.0466–0.0485 | −0.0016 | 0.041–0.047 |
| 2.718 | 0.047 | 0.0478–0.0497 | −0.0014 | 0.043–0.049 |
| 3.147 | 0.048 | 0.0488–0.0505 | −0.0012 | 0.045–0.050 |

Hoerner's 2.375 to 3.147 values are interpolated between his 1.81 point and his curve near Mach 3. The band's low
end takes every correction at its largest; its high end, the apex alone; both rounded outward (**Inference**). The
parent's figures sit inside from Mach 2.375 up and just above the band at 1.832.

**The test that varies the radius on an airfoil found a third, at Mach 1.4.** Graham's ARC R&M 3465 [S21] blunted
an 8.39%-thick biconvex section, radii 0.10 and 0.15 in at the same thickness (Fig. 1, p. 14). At Mach 1.4 the measured
increment per frontal area 2r is about 0.25 and 0.32, against 0.93–0.94 from the additive estimate (Fig. 20, p. 29,
read at ±0.01; **Inference**). Graham gives two causes: the method "fails to account for the drag due to a sharp
leading edge", of "the same order" near Mach 1.4, and the over-expansion behind the shoulder (pp. 5–6). He expected
the method "to improve at high Mach numbers" (p. 6), and found "the radius, by itself, does not determine the drag"
(p. 9). Both causes scale with the face's slope. His section's apex has a 9.6° half-angle, at shock detachment at
Mach 1.4; the Basic Finner's 2.29° wedge carries C_p 0.03 to 0.05 at its apex instead (**Inference**). So his third
does not carry over. NASA TM X-27 [S22] and TN D-3634 [S23] varied edge radius on 45° and 67° swept wings, with
other changes at once; neither isolates an unswept edge.

**Other checks.**

- **A flat edge in free flight at Mach 3.** TN 3391's footnote checks its edge-pressure rule (the mean of pitot and
  post-shock static) on a 0.064 in edge carrying 80% of a model's drag: within 1% of the total (p. 8). That rule
  gives a flat face 0.86–0.93 C_p,stag at Mach 1.8–3.2; a half-cylinder carries 0.75–0.80 of that (**Inference**).
- **NSWC's code [S24]** lets fins have cylindrically blunted edges, with modified-Newtonian pressure on the arc and
  thin-wing or shock-expansion theory on the faces behind it (pp. 17, 21–22): the apex subtraction above.
- **The edge's own Reynolds number is below every test.** On DREV's rounds, Re_L 7.00 × 10⁶ to 30.0 × 10⁶ on the
  10 d length (p. 6, PDF p. 19) puts the edge's Re_D at 0.6 × 10⁴ to 2.4 × 10⁴ (**Inference**: 0.0008 Re_L), 5 to
  23 times below TN 2960's lowest. Hoerner's Fig. 23 caption notes viscosity raised measured cylinder pressures at
  small Reynolds numbers; the sign is likely up, the size unbounded.

## 4. What this means for the Basic Finner's drag gap

- **For DREV's rows, the drawn 0.004 d is the best value there is.** At it, the edges carry 0.035–0.043,
  0.041–0.047, 0.043–0.049 and 0.045–0.050 (§3): 36–44%, 41–47%, 46–52% and 62–69% of the parent's gaps of 0.097,
  0.100, 0.093 and 0.072, from the unrounded ends (**Inference**). At Mach 3.147 the parent's 0.006 overshoot
  becomes 0.0033 to 0.0074.
- **The radius, not the coefficient, sets the uncertainty.** The term is linear in r. If DREV's shop held an edge in
  the 0.08–0.16 mm the other drawings carry, the radius on a 30 mm body is 0.0027–0.0053 d, and the term at Mach 2.375
  is 0.028 to 0.062 (**Inference**). DREV's ablated round says the edges were thin, not how thin.
- **Each data set needs its own radius.** A comparison against AEDC-TR-76-58's Mach 2.49 drag would use 0.002 d,
  about half DREV's term (**Inference**). That tunnel reads low against free flight and measured no base pressure
  (the parent note, §2), so it can't test the edge term by difference. AEDC-TR-75-43 measured no drag.
- **ARL's match no longer argues against the edge term.** Its text says sharp, but it printed a drawing with the
  radius, and the one grid known to carry it lands close to ARL's curve (§2).

## What this suggests

1. **Carry the radius per reference, with its band.** The Basic Finner's drag comparison could take DREV's 0.004 d
   nominal with the 0.0027–0.0053 d band from §4, and HPR Sim's rounded-edge rule, the term in §3's table.
2. **Subtract the sharp apex.** An edge rounded tangent to wedge faces adds 0.001–0.002 less than a free cylinder
   at these Mach numbers. Adding the edge term on top of the sharp wedge's face wave drag counts that strip twice.

## Open questions

- **DREV's actual edge.** No measurement or tolerance found; DREV's shop drawings or a shadowgraph at a scale that
  shows the fin-edge shock's standoff would size it.
- **Whether ARL's grids carried R 0.004.** The grid files or a figure at the edge would settle it. The AIAA papers
  (AIAA 2012-2905, 2012-0691) and Bhagwandin's 2016 journal paper were not reached (paywalled).
- **A test with the radius varied on an unswept wedge fin at Mach 1.5–3.2.** Leads: Holder and Chinneck, Aeronautical
  Quarterly 4 (1954), paywalled; Crosthwait, General Dynamics AIM-50 (DATCOM's source), not found online; RAeS data
  sheet Wings S.02.03.10. A computation of ARL's grid with and without the edge would also do.
- **The edge's Reynolds-number effect at Re_D near 10⁴**, below every supersonic cylinder test found.
- **The units of AEDC-TR-75-43's limit**, and BRL 934's model size and drawing (the scan has a photograph only).

## Sources (read 2026-12-10; printed pages unless "PDF")

US DoD, NACA and NASA reports are public domain or released for public use; Crown copyright and the rest: cite only.

1. **S1.** A. D. Dupuis, W. Hathaway, DREV-TM-9703, 1997. <https://archive.org/details/DTIC_ADA636861>. Crown.
2. **S2.** A. Dupuis, DRDC Valcartier TM 2002-136, 2002. Crown.
   <https://web.archive.org/web/20220914071220/https://cradpdf.drdc-rddc.gc.ca/PDFS/zbd97/p518050.pdf>
3. **S3.** L. M. Jenke, AEDC-TR-76-58, 1976. <https://archive.org/details/DTIC_ADA027027>
4. **S4.** J. A. Collins, AEDC-TSR-78-P5, 1978. <https://archive.org/details/DTIC_ADA068327>
5. **S5.** Uselton and Uselton, AEDC-TR-75-43, 1975. <https://archive.org/details/DTIC_ADA009865>
6. **S6–S8.** NOL, NAVORD Reports 4516, 6652 and 6025. <https://archive.org/details/DTIC_AD0245560>,
   <https://archive.org/details/DTIC_AD0600975>, <https://archive.org/details/DTIC_AD0307473>
7. **S9.** L. C. MacAllister, BRL Report 934, 1955. <https://archive.org/details/DTIC_AD0068959>
8. **S10.** Bolz and Nicolaides, BRL Report 711, 1949. <https://archive.org/details/DTIC_ADB202855>
9. **S11.** S. C. Sommer, B. J. Short, NACA TN 3391, 1955, pp. 5, 8. <https://www.pdas.com/refs/tn3391.pdf>
10. **S12.** V. A. Bhagwandin, J. Sahu, ARL-TR-6725, 2013. <https://archive.org/details/DTIC_ADA592550>
11. **S13.** J. Sahu, F. Fresconi, K. Heavey, ARL-TR-6960, 2014. <https://archive.org/details/DTIC_ADA606268>
12. **S14.** Bartowitz, AFIT/GAE/ENY/08-M02, 2008. <https://archive.org/details/DTIC_ADA588259>
13. **S15.** Makeich, Kryukov, J. Phys.: Conf. Ser. 1009, 012009, 2018; CC BY 3.0.
    <https://doi.org/10.1088/1742-6596/1009/1/012009>
14. **S16.** de Briey, PhD thesis, Université de Liège, 2021. <https://orbi.uliege.be/handle/2268/260317>
15. **S17.** Shelton, Martin, Silva, AIAA SciTech 2018. <https://ntrs.nasa.gov/citations/20180006293>
16. **S18.** F. E. Gowen, E. W. Perkins, NACA TN 2960, 1953. <https://ntrs.nasa.gov/citations/19930084018>
17. **S19.** S. F. Hoerner, *Fluid-Dynamic Drag*, 1965, pp. 18-14, 18-15. Copyright.
18. **S20.** USAF Stability and Control DATCOM, 1978, §4.1.5.1. <https://archive.org/details/DTIC_ADB072483>
19. **S21.** W. J. Graham, ARC R&M 3465, 1967. <https://reports.aerade.cranfield.ac.uk/handle/1826.2/4044>. Crown.
20. **S22.** Holdaway, Lazzeroni, Hatfield, NASA TM X-27, 1959. <https://ntrs.nasa.gov/citations/19980223578>
21. **S23.** R. G. Kyle, M. O. Feryn, NASA TN D-3634, 1966. <https://ntrs.nasa.gov/citations/19660028010>
22. **S24.** Mason, Devan, Moore, McMillan, NSWC TR 81-156, 1981. <https://archive.org/details/DTIC_ADA109180>
