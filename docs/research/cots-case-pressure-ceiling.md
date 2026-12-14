# The highest chamber pressure a COTS motor case can hold

This note asks what ceiling the sources put on a commercial motor's chamber pressure, by maker and case. The design
check `exhaust_blocked` would use that ceiling to call a nearly closed tail an error
([issue #1777](https://github.com/nrdptel/fusionspace-eridanus/issues/1777), its first item). The
[nozzle-exit bound](nozzle-exit-lower-bound.md) §4 sizes an exit from average thrust and an assumed 50 MPa
(7,250 psi) cap; its width goes as the cap's −1/2 power. Rules and makers' statements are quoted; every burst
pressure is this note's arithmetic on partly inferred walls; no catalog motor's chamber pressure was found measured.
**Inference** marks this note's own conclusions. Read 2026-12-14.

**In short.** No source gives a cap below 50 MPa for all catalog motors; a sourced rule backs 50 MPa (**Inference**).
- **The rule is a multiple, not a number.** NFPA 1125 requires reloadable metal cases of 6061-T6 or an aluminum alloy
  with equivalent properties (§7.4.5), able to hold at least twice the motor's design maximum operating pressure
  (§7.4.6). The text is the same in the 2017, 2022 and 2026 editions as drafted [F1, F3, F4]. NAR's manual reads it as
  twice the peak "normally expected" [S1]. Single-use and paper motors get only fragment distances (§1).
- **One maker states a figure.** Cesaroni's Pro24 to Pro38 cases hold "well over 3000 psi" (20.7 MPa), its Pro54
  "nearly 2500 psi" (17.2 MPa); burst, proof or design, unstated [X1]. No other maker or certifier gives one (§1, §2).
- **Case burst, from walls and 6061-T6's strength (Inference).** Cesaroni Pro29 to Pro54, AeroTech RMS 18 to 98 mm and
  Loki burst at about 19 to 37 MPa at 6061-T6's typical 310 MPa, and at most 47 MPa on a generous upper bound. The
  thick-walled snap-ring 38 mm case of Kosdon and AMW, if its bore is what its reloads' O-rings imply, reaches 53 MPa
  at the drawn-tube minimum and up to 73 MPa (§3). Fiberglass single-use cases are unbounded (§4).
- **Pressures run far lower.** Black powder: 1.9 MPa (280 psia) at peak in an Estes C6, computed from thrust [N1].
  Composites: 3.1 to 3.4 MPa typical and up to 5.5 MPa for AeroTech reloads, in a 1994 tutorial [R1]. The parent
  note's drawn AeroTech throats imply at most 17.7 MPa at peak [H1]. No transducer reading on a catalog motor (§5).
- **What that gives (Inference).** By the 2× rule, no case estimated here may carry a design maximum above 36.3 MPa
  (5,265 psi). 50 MPa sits above that and 2.8 times the highest implied peak. A 25 MPa cap would be 41% wider, but
  nothing covers Kosdon, AMW, Gorilla or any single-use motor at 25 MPa (§6).

## 1. The rules

- **NFPA 1125** (the US code NAR and Tripoli certify to). §7.4.5: "Reloadable metal motor casings shall be made of
  6061-T6 aluminum alloy or other aluminum alloy with equivalent mechanical properties." §7.4.6: they "shall be
  designed to contain at least twice the design maximum operating pressure of the motor before allowing failure to
  occur." The 2017 [F3, p. 19 of 30], 2022 [F4] and 2026 [F1, p. 26 of 41] texts as drafted read the same; the
  printed editions were not read (NFPA's reader needs a sign-in).
- **The test.** §8.1.7(2) and §8.2.7(2) ask "rupture testing of one sample" of a metal-casing reload against §7.4.6
  and the failure-mode clauses [F1, pp. 33, 34 of 41]. In 2017 they named "burst pressure" but cited only §7.4.3 and
  §7.4.4 [F3, pp. 24, 25 of 30]; a first revision of the 2021 cycle added §7.4.6 [F2]. No clause says how the test is
  run, and "design maximum operating pressure" is defined nowhere in the code.
- **Single-use and paper motors have no multiple,** only fragment distances: 3 or 6 m (10 or 20 ft) for model
  motors, 15 m (50 ft) for G to 228.5 m (750 ft) for O [F1, pp. 25, 26 of 41]. NFPA 1122 defers to 1125 [F5, p. 8].
- **NAR's Motor Testing Manual** (v1.5, 2011) §4.1.2: the maker's documents must show the "casing rupture pressure
  is at least twice the peak pressure normally expected" [S1, p. 9]: peak, where NFPA says design maximum. Its test
  chapter (§8) has no rupture test. **Tripoli's TMT procedures** (2020) measure thrust, impulse, delay and case
  temperature, and fail a case that splits or bulges [T1, pp. 3, 4, 10]. **CAR/ACF's manual** (rev. 3.2, 2018) sets
  fragment distances and a 200 °C case limit [C1, p. 10]. None has a pressure test.
- **The record.** None of 190 ThrustCurve certification letters (159 PDF, 31 DOC; three scans read by OCR) holds
  "pressure", "burst", "rupture", "hydro" or "7.4.6" [T2]: NFPA's rupture test leaves no public trace. **Not read:**
  the EU standard EN 16263 (paywalled) and UKRA's motor rules (not found).

## 2. What the makers state

- **Cesaroni** names thin-wall 6061-T6 tube for Pro24 to Pro54 and CNC-machined 6061-T6 for Pro75 and Pro98. Its
  Pro24, Pro29 and Pro38 cases are "capable of holding well over 3000 psi of internal pressure", its Pro54 "nearly
  2500 psi" [X1, X2]: its archived hardware pages (2024) and its dealer's. Today's pages carry no such text.
- **Loki** names 6061-T6 seamless drawn tube and publishes walls [L1, L2]. **AeroTech** says "aluminum motor case"
  [AT1]. AMW, Gorilla, Kosdon by AeroTech, Ellis Mountain and the small single-use makers state no alloy, wall
  or pressure [A2, G1, K1].

## 3. Case burst by maker (Inference)

**Formulas** [S2, p. 3]: thin-wall (Barlow) $p = 2t\sigma_u/D$; thick-wall Tresca (Turner) $p = \sigma_u\ln(D_o/D_i)$;
von Mises (Nadai) $(2/\sqrt3)$ times Tresca. On that paper's steel-pipe bursts, von Mises lies above every test
and Tresca near their average [S2, p. 6]; reading the same order for 6061-T6 is **Inference**. **Strength:** 6061-T6's
specified minimum ultimate is 262 MPa (38 ksi) for extruded tube [A1, p. 12-4] and 290 MPa (42 ksi) for drawn tube
[M1, p. 3-267]; its typical curve, for sheet, peaks near 310 MPa (45 ksi) [M1, p. 3-285]. No maximum is specified;
345 MPa (50 ksi) is this note's unsourced high end.

| Cases | OD, in | Bore or wall, in | Tresca, 262 to 310 | von Mises, 345 |
|---|---|---|---|---|
| Cesaroni Pro29, Pro38, Pro54 | 1.125, 1.500, 2.125 | wall 0.060, 0.064, 0.065 | 29–35, 23–28, 16–20 | 45, 36, 26 |
| AeroTech 18, 24 | 0.703, 0.938 | liner 0.629, 0.862 | 29–35, 22–27 | 45, 34 |
| AeroTech 29, 38 | 1.125, 1.500 | bore 1.000, 1.375 | 30–37, 22–27 | 47, 35 |
| AeroTech 54, 75, 98 | 2.125, 2.965, 3.875 | bore 2.000, 2.750, 3.625 | 15–19, 19–24, 17–21 | 25, 30, 27 |
| Loki 38, 54, 76 | 1.500, 2.127, 2.985 | wall 0.083, 0.094, 0.116 | 30–37, 24–29, 21–26 | 47, 37, 33 |
| Loki 98 (out of production) | 3.900 | wall 0.188 | 26–32 | 41 |
| Kosdon, AMW 29, 54, 75 | 1.125, 2.125, 2.985 | bore 1.000, 1.875, 2.625 | 30–37, 32–39, 33–40 | 47, 50, 52 |
| **Kosdon, AMW 38** | 1.500 | **bore 1.250** | **47–57** | **73** |

Pressures in MPa, rounded outward; arithmetic in `scripts/` of this topic's private cache. ODs are stated by Cesaroni
[X3], Loki [L1], the Kosdon by AeroTech sheets [K1] and one RCS drawing (54 mm) [RC1]; the rest are assumed.
- **Walls (Inference).** Cesaroni's sheets give ODs only; the walls are pixel measurements of its case-spacer drawings
  [X4], about ±10%. AeroTech's bores read each closure O-ring's nominal OD as the bore [RC1]; at 18 and 24 mm only
  the liner's OD is drawn, so the wall is overstated and the row is an upper bound. Kosdon by AeroTech reloads fit
  "your specific Kosdon or Animal motor", and their O-rings are 1, 1-1/4, 1-7/8 and 2-5/8 in OD (29 to 75 mm) [K1].
  That implies walls up to twice RMS walls; the 38 mm one (0.125 in) is the thickest for its diameter found.
- **A check that agrees:** Cesaroni's Pro54 estimate, 16.5 to 19.5 MPa, brackets its "nearly 2500 psi" (17.2 MPa),
  and Pro29's and Pro38's 23.5 to 34.8 MPa sit above "well over 3000 psi" (20.7 MPa) [X1].
- **A check that doesn't:** the parent's top implied peak, 17.7 MPa, is a 38 mm motor [H1]. On NAR's reading, its case
  must burst at 35.4 MPa or more, above even the 34.6 MPa von Mises figure at 345 MPa for an AeroTech 38 mm case. So
  the wall is thicker than its O-ring implies, the implied peak is high (a curve spike), or the margin is under 2×.
  At the typical strength (27 MPa, Tresca) the table may read low by about 30% (**Inference**).
- **Grooves and threads** [X1, RC1, A2] thin the wall where it carries the closure's end load and can only lower a
  case's limit: the table bounds the plain tube's hoop burst from above (**Inference**; not sized).

## 4. Single-use and paper cases

- **AeroTech's DMS cases** are filament-wound fiberglass, 1.125 to 3.875 in OD with walls of 0.031 to 0.25 in [RC2].
  No strength is stated. They reach 50 MPa at a hoop strength of 296 to 882 MPa, depending on the wall and the
  formula; no primary glass-epoxy hoop strength was found, so these cases are unbounded here (**Inference**).
- **Molded glass-phenolic casings** (24 and 29 mm, walls 0.065 and 0.078 in) match AeroTech's small single-use motors
  (**Inference**); no strength stated [RC3]. **Paper-phenolic tube** (RCS XX grade) is rated at 130 MPa in bending
  [RC4]; as a hoop strength that gives 15 to 19 MPa, likely high (**Inference**). Rogers puts the failure of "many"
  phenolic and fiberglass cases or bulkheads near 800 psi (5.5 MPa) [R1, p. 6].
- **Black-powder paper cases** (Estes, Quest, Apogee, Klima): no wall or burst figure from a maker or paper. Steele
  blames their ruptures on grain-to-case gaps after temperature cycling, which add burning area [N3, p. 1].
- **Not found:** the case material of Cesaroni's one single-use motor and of the other single-use makers.

## 5. Chamber pressures, measured or stated

| Source | Motor or rig | Basis | Peak, MPa | Sustained or typical, MPa |
|---|---|---|---|---|
| Barber 1971 [N1, p. 2] | Estes C6-0 | computed | 1.93 (280 psia) | 0.94 (136 psia) |
| Barber 1973 [N2, pp. 2, 6] | black powder in a metal vessel | transducer, 24 firings | 0.16 to 2.76 | none |
| Rogers 1994 [R1, p. 6] | high-power motors | a tutorial's ranges | AeroTech reloads 4.8 to 5.5 | most 3.1 to 3.4 |
| ISP RDS-700 [P1] | industrial HTPB motor, not in the catalog | maker's sheet | none | 3.86 mean |
| Parent note [H1] | 158 AeroTech pairings | thrust over $C_F A_t$ | 2.0 to 17.7 | 1.2 to 10.8 |

- **Barber 1971 computes, not measures** [N1, p. 3]: the peak from thrust, the sustained level from a temperature
  relation [N1, pp. 12, 13]. Barber 1973 tests the powder's burn rate in a vessel, not a motor case [N2, pp. 4 to
  6]. Rogers gives ranges, gauge or absolute unstated, not measurements [R1].
- **Searched, nothing found:** the bundled curves, 214 AeroTech instruction sheets, Cesaroni's Pro75 sheet, Loki's
  Tech Info, web searches for a transducer on a COTS reload. Nothing at all for Kosdon, Loki, Gorilla or AMW.

## 6. Which cap the sources support (Inference)

The bound fails a motor only if its chamber pressure stays above the cap at every instant its thrust is at or above
its average ([nozzle-exit bound](nozzle-exit-lower-bound.md) §4). A cap below a real motor's pressure would call a
working tail blocked, so the cap must err high. The threshold widens by $\sqrt{50/p}$ for a cap $p$ in MPa.

| Cap | Wider by | What covers it | What doesn't |
|---|---:|---|---|
| 50 MPa (7,250 psi) | 0% | above §7.4.6's 36.3 MPa on any case found; 2.8× the top implied peak | no measurement |
| 36.3 MPa (5,265 psi) | 17% | §7.4.6 on the top burst found (Kosdon, AMW 38; von Mises, 345 MPa) | inferred bore |
| 25 MPa (3,626 psi) | 41% | §7.4.6 on Cesaroni, AeroTech, Loki (23.5 MPa); 1.4× the top implied peak | Kosdon, AMW |

- **None is a sourced number.** §7.4.6 is a sourced rule, but the burst it halves is inferred (345 MPa unsourced),
  it binds design, not each firing, and covers no single-use or paper motor; those rest on stated and implied
  pressures, all under 18 MPa. Gorilla's walls weren't found at all.
- **50 MPa holds on every count found.** Some thick cases may burst above it; that doesn't matter, since the bound
  needs the operating pressure, not the burst.

## What this suggests

- **Keep 50 MPa as the cap** and cite NFPA 1125 §7.4.5 and §7.4.6, NAR's §4.1.2 and this note in the decision
  record the parent note asks for: the 2× rule on inferred walls, and stated and implied pressures.
- **A 36.3 MPa cap** (17% wider) needs a measured bore of a Kosdon or AMW 38 mm case (calipers) and a sourced
  upper strength for 6061-T6 lots (statistical data such as MMPDS). **A 25 MPa cap** (41% wider) needs a
  measured chamber pressure on a thick-walled snap-ring reload and a single-use rule, so isn't in reach.
- **One transducer firing of a high-thrust COTS reload** (a 38 mm H669N or H999N on a club or university stand) would
  replace the 17.7 MPa inference with a measurement and settle §3's AeroTech 38 mm mismatch.

## Open questions

- Walls not found: AMW's and Kosdon's (bores inferred), Gorilla's, Cesaroni Pro24's and Pro75 to Pro150's, the 152
  mm cases'. Ellis Mountain's 38 mm wall is said to be 0.095 in (48 to 54 MPa von Mises) in an unread review.
- A sourced upper strength for 6061-T6; hoop strengths of filament-wound fiberglass, molded glass-phenolic and paper.
- Any measured chamber pressure of a catalog motor; how NFPA's rupture test is run and its results; the printed 2026
  NFPA 1125; EN 16263-2 and -4; UKRA's rules; Tripoli's current TMT manual (member login).
- A 29 mm AeroTech closure said to fail just over 3,000 psi (20.7 MPa) in a hand hydraulic test: forum snippets only.

## Sources

Cited only, cached privately under `refs/`. `D/` is `https://docinfofiles.nfpa.org/files/AboutTheCodes/`.

1. **F1** NFPA 1125, Second Draft Report, A2025 cycle (2026 ed.), `D/1125/1125_SDR_A2025.pdf`, pp. 25, 26, 33, 34.
   **F2** A2021 First Revisions 7 and 8, `D/1125/1125_A2021_PYR_AAA_FD_FRStatements.pdf`, pp. 5, 7 of 9. **F3**
   Second Draft Report, A2016 cycle (2017 ed.), `D/1125/1125_SDR-A2016.pdf`, pp. 19, 24, 25 of 30. **F4** First Draft
   Report, A2025 cycle, `D/1125/1125_FDR_A2025.pdf` (the 2022 text as its base). **F5** NFPA 1122, Second Draft
   Report, A2025 cycle, `D/1122/1122_SDR_A2025.pdf`, p. 8 of 14.
2. **S1** NAR Standards and Testing, Motor Testing Manual v1.5, pp. 9, 15 to 19, Wayback snapshot 20240514015316 of
   <https://nar.org/SandT/docs/ST-MotorTestingManual.pdf>. **T1** Tripoli, TMT Policies and Procedures, rev.
   2020-01-06, pp. 3, 4, 10, Wayback snapshot 20201128164829 of tripoli.org's copy. **T2** ThrustCurve.org
   certification letters (`motors/cert/`, 190). **C1** CAR/ACF, Motor Testing Manual rev. 3.2 (2018), p. 10,
   <https://car-acf.wildapricot.org/resources/Documents/car_motor_testing_manual%20r20181121.pdf>.
3. **X1** Cesaroni hardware pages, Pro24 to Pro150, Wayback captures of May to August 2024, e.g.
   <https://web.archive.org/web/20240813081925/http://pro38.com/products/pro54/hardware_pro54.php>. **X2** Sunward
   Rockets' casing pages, e.g. <https://www.sunward1.com/product/cti-pro54-hardware-casing/>. **X3** Cesaroni's
   dimension drawings (Pro38 to Pro150 on sunward1.com; Pro24, Pro29 on pro38.com via Wayback). **X4** Its
   case-spacer drawings for Pro29, Pro38 and Pro54 on sunward1.com.
4. **RC1** RCS (AeroTech) RMS and DMS assembly drawings and bills of material, as in [motor data](motor-data.md).
   **RC2** RCS store, fiberglass casings, <https://www.rocketmotorparts.com/browse/cat1577810_2775711.aspx> and its
   sibling pages. **RC3** RCS store, molded and phenolic casings. **RC4** RCS, "RCS XX Tubes" data sheet, Rev. A
   (2023). **AT1** AeroTech store, RMS-54/2560 hardware set.
5. **L1** Loki Research, Products, <https://www.lokiresearch.com/page/PRODUCTS>. **L2** Tech Info,
   <https://www.lokiresearch.com/page/Tech_Info>. **K1** Kosdon by AeroTech instructions k08001 to k08151n on RCS's
   site. **A2** AMW instruction sheets ([motor data](motor-data.md) A2). **G1** Gorilla Rocket Motors, Hardware,
   <https://gorillarocketmotors.com/hardware/>.
6. **A1** The Aluminum Association, Table 12.1, p. 12-4,
   <https://www.aluminum.org/sites/default/files/2022-12/Table_12.1.pdf>. **M1** MIL-HDBK-5J (2003), pp. 3-267,
   3-285, <https://everyspec.com/MIL-HDBK/MIL-HDBK-0001-0099/MIL_HDBK_5J_139/>. **S2** Zhu et al., "Burst Pressure
   Solutions of Thin and Thick-Walled Cylindrical Vessels", SRNL-STI-2022-00544, pp. 3, 6, on sti.srs.gov.
7. **N1** T. Barber, "The Internal Ballistic Parameters of the Estes C6-Series Model Rocket Engine", NARAM-13 (1971),
   id 1357822. **N2** Barber team, "The Pressure and Temperature Dependent Properties of Black Powder Propellants",
   NARAM-15 (1973), id 1357825. **N3** M. Steele, "A Theoretical Analysis of Why Black Powder Model Rocket Motors
   Fail", NARAM-32 (1990), id 1357882. Each is `https://www.nar.org/docs.ashx?id=<id>` (member login).
8. **R1** C. E. Rogers, "Propellant Characterization", Rogers Aeroscience (1994), p. 6 of 8,
   <https://cdn.hackaday.io/files/8963383472992/ROGERS%20-%20PROPELLANT%20CHARACTERIZATION.pdf>. **P1** ISP's
   RDS-700 sheet, as read in [hobby motor temperature firings](hobby-motor-temperature-firings.md) §5. **H1** [The
   nozzle-exit bound](nozzle-exit-lower-bound.md) §4.
