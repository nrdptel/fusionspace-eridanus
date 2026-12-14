# G10/FR-4's shear modulus past its glass transition, and what hobby G10 is

This note finds how much of G10/FR-4's in-plane shear modulus $G_{12}$ is left at 120–190 °C, past the resin's glass
transition $T_g$, and which $T_g$ hobby fin sellers' G10 sheet carries. It serves
[#1807](https://github.com/nrdptel/fusionspace-eridanus/issues/1807) (heating sets the flutter speed high), whose
Mach 2 case [laminate-shear-modulus-warm](laminate-shear-modulus-warm.md) gave only as a sign, and
[#2015](https://github.com/nrdptel/fusionspace-eridanus/issues/2015)'s G10 basis. It builds on that note's §2–§3.
**Inference** marks this note's own reading. No readable source tests G10 or FR-4 sheet's $G_{12}$ past $T_g$; no
hobby seller states a $T_g$. Trust the 2–10% floor as a model on two measured resins backed by two analogue tests,
and the $T_g$ band as a reading of data sheets.

**In short.**
- **The two FR-4 sources that keep 60–70% hot are abstracts with no test temperature.** Hutapea and Grenestedt give
  $G_{12}$ "decreased by 33–37%" above $T_g$ [1]; Fu and Ume, shear moduli at 60–70% of room to 150 °C with $T_g$
  125 °C, from strain gauges they call overestimated [2, 3]. Neither shows a test far past $T_g$.
- **Laminates tested well past $T_g$ keep single digits.** Unidirectional basalt/epoxy keeps 52% of $G_{12}$ 8 °C
  past its $T_g$, 9% (7–11%) 108 °C past and 3% 158 °C past [6]. A pultruded roving-and-mat laminate, with fibers
  along the shear diagonals, keeps 23–37% 40–80 °C past its onset [5]. **Inference:** a micromechanics model on a
  measured circuit-board resin [8] gives 1.8–2.2% rubbery; a 0/90 fabric well past its transition keeps **2–10%**,
  and 60–70% needs a resin still glassy. Nearer the transition it keeps more, so the parent's 2–20% stands.
- **Hobby "G10" is FR-4 wherever a page says.** All 10 typical values on one seller's G10 page equal an imported FR-4
  sheet's [10a, 11a]; three others call theirs G10/FR-4 [10c–10e]. No seller gives a $T_g$. NEMA's G-10 and FR-4
  grades set none [16a, 16b]; only an IPC-4101/21 sheet guarantees 110 °C, and the imported grade claims no IPC sheet.
- **Inference:** a hobby G10 fin's DMA-onset $T_g$ is most likely 115–135 °C, central 125 °C, spread 105–145 °C; a
  true G-10 resin sits 10–15 °C lower, not at G-10CR's 97–103 °C. Read at Mach 2's recovery temperature (187–204 °C),
  a sheet with its onset at or below 125 °C keeps 2–10% of $G_{12}$, one at the band's top perhaps 20%: Martin's
  flutter speed 14–45% of the room one, a safe-side bound where #1807 had a sign.

## 1. The two FR-4 abstracts, and why they read high

- **Hutapea and Grenestedt [1]:** boards of 1080, 2116 and 7628 fabric in FR-4 resin, elastic constants fitted to
  plate vibration at reduced pressure and constant humidity. Above $T_g$, $G_{12}$ fell 33–37% and $G_{13}$, $G_{23}$
  48%; warp and fill $E$ were "much less affected". No test temperature, $T_g$ value or $T_g$ method is given; the
  text is paywalled, and Semantic Scholar and OpenAlex list no open copy.
- **Fu, Brown and Ume [3]; Fu and Ume [2]:** thin woven FR-4, 23 to 150 °C, $T_g$ 125 °C (method not stated), strain
  gauges. $E$ fell to 20–30% of room, shear moduli to 60–70%; the later abstract calls these "overestimated" [2].
- **Inference:** [2] keeps more of $G$ than of $E$, the reverse of every other test here, [1] included. A bonded gauge
  stiffens a thin laminate most when it is soft, so the error inflates the hot ratio (size unbounded). [3] stops 25 °C
  above its $T_g$, inside a typical FR-4 transition: the parent's 7628 core has a 125 °C TMA onset, a 138 °C $E''$ peak.

## 2. Glass fabric/epoxy hot, in the military handbook

- **E-7781/EA 9396,** cured at 93 °C, ±45° tension (D3518): $G_{12}$ 5.23 GPa (0.758 Msi) at room, 60% kept at 93 °C
  dry and 32% wet; 17–22 specimens a condition, CV 11–33%, interim data [4, Table 6.2.4(g), p. 6-44]. $T_g$ is
  withheld (p. 6-35); 93 °C is likely below it, so the row bounds the glassy side only.
- **F-161/7781 (1971 data),** cured at 177 °C, postcured to 204 °C, picture-frame shear [4, Fig. A1.6.3, p. A1-41]:
  initial slopes, read by pixel (±20% hot), keep 85–100% at 71 °C, 20–29% at 204 °C and 10–20% at 232 °C over two
  resin contents, from one to three tests hot (one at 232 °C, 31% resin); $T_g$ not given.
- **Inference:** the frame's room slope reads 14–19 GPa, 2.8–4.1 times two 7781 epoxies' D3518 values: the frame
  loads the fibers, which stay stiff hot, so 20–29% overstates the matrix-only $G_{12}$. The 204 °C curve ends near
  5 ksi against a 15.9 ksi room strength: 204 °C is in or past this resin's transition.

## 3. Laminates tested through and past $T_g$

| Laminate [source] | $T_g$, °C (method) | Test | $G_{12}$ kept |
|---|---|---|---|
| Pultruded roving and mat; polyester [5] | 100 onset, 152 tan δ | D5379 | 68, 39, 23, 37% at 60, 100, 140, 180 °C |
| UD basalt/epoxy, $V_f$ 56% [6] | about 92 (DMA) | 0°, 90°, 45° tension | 52, 9, 3% at 100, 200, 250 °C |
| ±45° S-2 glass/epoxy [7] | 125 (not stated) | D3518 | 61, 2.5% at 70, 110 °C |

- **Rosa [5]:** $G$ = 3.55 GPa at 16 °C (SD 0.36); 2.43, 1.40, 0.80 and 1.30 GPa at 60, 100, 140 and 180 °C, SD 0.56
  at 180, so the rise is inside the scatter (Table A.4, p. 91). **Hu et al. [6]:** in vacuum, image correlation, two
  specimens a point; $G_{12}$ 2.3, 1.2, 0.2 and 0.07 GPa at 20, 100, 200 and 250 °C (Tables 1–2), 0.2 to one figure
  (7–11%). **Chow et al. [7]:** 20 plies at ±45°, the 110 °C point at the gauges' limit.
- **Inference:** a mat puts some fibers along the shear diagonals, which carry shear when the resin softens: [5]'s
  23–37%. In a UD or 0/90 ply none lie along them, and [6] falls to single digits; G10/FR-4 is 0/90 fabric, so [6] is
  its analogue. [7] fell to 2.5% 15 °C below its stated $T_g$, which suggests that $T_g$ is a peak, not an onset. No
  source gives a torsion DMA (ASTM D5279) of a glass/epoxy laminate through $T_g$ in numbers.

## 4. A floor from micromechanics (Inference)

- **The resin [8]:** a filled circuit-board epoxy, tan δ $T_g$ 180.7 °C (DMA tension, 1 Hz; Table 6-3, p. 58). In
  quasi-static tension, four specimens a temperature (Table A-1, pp. 78–79): $E$ 4,883 MPa and $\nu$ 0.323 at 23 °C;
  367 MPa at 160 °C; 100 MPa and $\nu$ 0.49 at 200 °C; 88 MPa at 240 °C. $G_m = E/(2(1+\nu))$ falls from 1,846 to
  34 MPa: 1.8% kept at 200 °C. The thesis tested laminates at 45° only at room temperature (pp. 27, 38).
- **The model:** a 0/90 ply pair has its unidirectional ply's $G_{12}$. The composite-cylinder form (Halpin–Tsai,
  $\xi$ = 1) is $G_{12} = G_m[G_f(1+V_f)+G_m(1-V_f)]/[G_f(1-V_f)+G_m(1+V_f)]$, with E-glass $G_f$ 27–30 GPa ($E$
  10 Msi [4, §6.2.3], $\nu$ 0.15–0.27 assumed) and $V_f$ 0.35–0.55. It gives 3.5–5.3 GPa at room, bracketing the
  parent's 3.72 and 4.73 GPa; 62–115 MPa at 200–240 °C, **1.8–2.2% kept**; 7.4–8.1% at 160 °C, in the transition.
- **Why it is near a floor:** as $G_f/G_m$ grows the form tends to $G_m(1+V_f)/(1-V_f)$, so the kept fraction is the
  resin's times 1.1–1.2. The parent's neat FR-4 resin keeps under 4% of $E'$ by 155 °C [9, Fig. 5]: under 5%. Weave
  crimp and off-axis yarn can only add, by an amount not bounded here. Keeping 60–70% needs a resin keeping about as
  much of its own $G_m$: a glassy resin, below $T_g$.

## 5. What hobby G10 sheet is

Of 13 hobby sellers checked by hand on 2026-12-14, four had a readable G10 page and one had none; five script-built
sites (Performance Hobbies, Binder Design, ASP, Balsa Machining, Sirius) and three that did not answer went unread.

| Seller | Product named | Material stated | $T_g$ or limit | Source |
|---|---|---|---|---|
| Wildman Rocketry | "G10 fiberglass sheet" | 10 typical strength values | none | [10a] |
| Apogee Components | "G10 Fiberglass Sheet", 7 sizes | maker "Generic" | none | [10b] |
| Madcow Rocketry (and Rocketry Warehouse) | "G10/FR4" plate | generic FR-4 text, UL 94 V-0 | none | [10c] |
| LOC Precision | "G-10 sheet stock" | "G10/FR-4" | none | [10d] |
| Rock West Composites (retailer) | "G-10/FR-4" plate | UL 94 V-0 | 140 °C continuous | [10e] |

- **Wildman's sheet matches Norplex-Micarta's imported FR-4, GSFR4.** All 10 of its values (Izod, flexural and bond
  strength) equal GSFR4's [11a, p. 1]; 9 of the 10 differ from Norplex's non-flame-retardant GSG10 [11f, p. 1]. GSFR4
  typically contains bromine, is certified to NEMA FR-4 and MIL-I-24768/27 on its overseas maker's paperwork, and lists
  no $T_g$ [11a]. Norplex calls it an imported economy grade it cannot supply test reports for [11g, note 1].
- **"G10/FR4" sheet is FR-4:** McMaster-Carr's default "G-10/FR4" and Acculam's Epoxyglas G10/FR4 are flame-retardant
  and certified to MIL-I-24768/27 (GEE-F) [12a, 13]; McMaster's true G-10 is a separate halogen-free line [12b].

## 6. Where its $T_g$ sits

| Sheet | Resin | $T_g$, method | Service rating | Water, 24 h | Source |
|---|---|---|---|---|---|
| Norplex NP510A, NP130 (IPC-4101/21) | FR-4 | 130, 135 °C "by DMA" | 130 °C elec., 140 mech. | 0.10% | [11b, 11c] |
| Norplex NP500A (NEMA G-10) | non-FR | 120 °C "by DMA" | 130 / 140 °C | 0.22% | [11d] |
| Norplex NP500CR (cryogenic) | non-FR | 115 °C, not stated | to 135 °C | 0.10% | [11e] |
| Acculam Epoxyglas G10/FR4 | FR-4 | none | RTI 140 °C | under 0.10% | [13] |
| McMaster halogen-free G-10 | non-FR | none | 129 °C | 0.15% | [12b] |
| Kingboard KB-6160A; Shengyi S1141 (circuit board) | FR-4 | 135; 140 °C, DSC | not given | 0.19; 0.15% | [14, 15] |

- **The standards:** NEMA's required columns for FR-4 and G-10 are room-temperature minimums; no $T_g$, no hot test
  [16a, 16b]. Only G-11 and FR-5 carry one: flexural strength at 150 °C of at least 30 ksi (207 MPa) [16c, p. 2].
  MIL-I-24768 maps GEE to G-10, GEE-F to FR-4, and tests at each slash sheet's temperatures [17, pp. 25, 32]; /2 and
  /27 were not reached. IPC-4101/21's 110 °C binds only sheets certified to it; NP510A and NP130 are certifiable.
- **Norplex's "by DMA" names no criterion** (onset, $E''$ or tan δ peak); its G-10 sits 10–15 °C below its FR-4s.
  Service ratings are aging indices, not stiffness limits: MIL-I-24768's ends at half the flexural strength [17].
- **A data-sheet $T_g$ to a DMA onset:** on six FR-4 laminates TMA read 12.3–15.4 °C below DSC [18, Tables 1–2], and
  the paper calls DMA 5–15 °C above DSC typical [18, p. 6]; Isola 185HR gives DSC 180 °C, DMA 185 °C [19, p. 2].
  IPC-TM-650 2.4.24.4 takes DMA $T_g$ as the storage-modulus onset, a loss or tan δ peak allowed instead [20]; the
  parent's E-765 puts its tan δ peak 23 °C above its onset. **Inference:** onset ≈ DSC − 15 to + 5 °C (to + 15 if
  [18]'s DMA is an onset; the lower reading errs safe), ≈ TMA ± 5 °C, ≈ tan δ peak − 15 to − 25 °C.
- **Inference, a hobby fin:** DSC 135–140 °C [14, 15] and Norplex's 130–135 °C by DMA [11b, 11c], converted, put the
  onset most likely at 115–135 °C, central 125 °C, spread 105–145 °C; no standard bounds the imported grade's low
  tail. A true G-10 sits about 100–125 °C, Norplex's step down; G-10CR's 97–103 °C and NP500CR's 115 °C are
  cryogenic resins, not commercial G-10 sheet.

## 7. What it does to the flutter speed (Inference)

- **The knee:** a 125 °C onset, band 105–145 °C (§6); assuming a higher onset errs on the flattering side. The
  parent's neat FR-4 resin keeps 81% of $E'$ at 120 °C, 37% at 140 °C and under 4% by 155 °C [9], a fall over about
  35 °C; [6]'s laminate falls more slowly (52% 8 °C past $T_g$). Below, $V_f \propto \sqrt{G_E}$.
- **Mach 2, a 2 mm fin at burnout** (the parent's §5): stiffness-weighted $T_J$ 97–115 °C, surface 115–141 °C. At
  the central onset $T_J$ stays below it and the surface passes it by up to 16 °C: the outer plies sit inside the
  transition, not past it. Only a sheet at the band's foot puts $T_J$ into it. Between 81% and the floor: the sign.
- **The safe bound:** the recovery temperature, 460–477 K (187–204 °C), is 42–99 °C past any onset in the band. A sheet
  with its onset at or below 125 °C keeps 2–10% of $G_{12}$ there, one at the band's top perhaps up to 20% (§3's 23–52%
  nearer the transition): the flutter speed falls to 14–45% of the room one. The abstracts' 60–70% as a hot value
  would set it 1.7–5.9 times higher: the flattering side.
- **A fin cut at 45° to the weave** puts fibers along the shear diagonals and keeps more hot, as [5]'s mat does.

## What this suggests

- **For #1807:** a warm G10 modulus that knees at a 125 °C DMA onset (band 105–145 °C), falls with the resin over
  35 °C or more and floors at 2–10% of room, with a warning when a fin's outer plies pass 105 °C. Expected effect:
  the Mach 2 recovery-temperature bound becomes a number (14–45% of the room flutter speed), not a sign.
- **No hot G10 value from [1] or [2]** until their temperatures are known. **State the weave direction** a built-in
  G10 modulus assumes (0/90 to the root chord). **For #2015:** hobby G10 is FR-4 on glass fabric: the right kind.
- **A measurement would settle it:** torsion DMA (ASTM D5279) of offcuts from two sellers' G10, 1 and 10 Hz, 23 to
  200 °C, with a DSC $T_g$ on each: the knee, the floor and the hobby sheet's $T_g$ in one test.

## Open questions

- Hutapea and Grenestedt's tables [1] (the parent's request to buy them stands) and Fu and Ume's paper [2], both
  paywalled: they would say whether "above $T_g$" means 5 °C past it or 50 °C.
- No laminate $G_{12}$ between onset and peak was found; the knee's shape there is the resin's, not measured.
- MIL-I-24768/2 and /27 (ASSIST, not tried); the criterion behind Norplex's "by DMA" (worth 15–25 °C); GSFR4's maker
  and $T_g$; the five script-built hobby sites; builders' forum posts, not read under that forum's terms.
- Rate: flutter loads at tens of hertz, these tests at 1 Hz or slower; a faster rate moves the transition up (the safe
  side), by an amount not found. Moisture moves it down (the parent's E-765: onset 166 °C dry, 130 °C wet); FR-4 sheets
  list 0.10–0.30% water in 24 h (GSFR4 0.20% at 1/16 in), G-10 0.13–0.40% [11, 12, 14, 16]; a fin's, unknown.

## Sources

Read 2026-12-14; cite only unless marked. Cached copies are in `refs/` (gitignored), never committed.

1. P. Hutapea, J. Grenestedt, *J. Electron. Mater.* 32:221–227 (2003), abstract only. doi:10.1007/s11664-003-0213-0
2. C.-Y. Fu, C. Ume, *JOM* 47(6):31–35 (1995), abstract only. https://link.springer.com/article/10.1007/BF03221201
3. C. Fu, R. Brown, C. Ume, ECTC 1993, pp. 560–562, doi:10.1109/ECTC.1993.346789, abstract via OpenAlex.
4. MIL-HDBK-17-2F, Vol. 2 (2002), pp. 6-35, 6-44, A1-41; §6.2.3. US government, public release.
   https://everyspec.com/MIL-HDBK/MIL-HDBK-0001-0099/MIL_HDBK_17_2F_250/
5. I. Rosa, MSc dissertation, Instituto Superior Técnico (2016), pp. 33, 91.
   https://fenix.tecnico.ulisboa.pt/downloadFile/1689244997256357/Dissertacao%20-%20Ines%20Rosa.pdf
6. Y.-J. Hu et al., *Sensors* 18:3361 (2018), Tables 1–2, CC BY 4.0. https://pmc.ncbi.nlm.nih.gov/articles/PMC6210673/
7. Z. P. Chow et al., *IJAME* 16(3):7108–7120 (2019). https://journal.ump.edu.my/ijame/article/download/1305/525/9903
8. M. Frewein, Leoben MSc (2018), CC BY. https://pure.unileoben.ac.at/ws/portalfiles/portal/24574735/AC17024330.pdf
9. P. Shrotriya, N. Sottos, UIUC TAM Report 870 (1997), Fig. 5. https://www.ideals.illinois.edu/items/120456
10. Hobby sellers: (a) Wildman, https://wildmanrocketry.com/products/g10-3-16; (b) Apogee #14152,
    https://www.apogeerockets.com/Building_Supplies/Fin_and_Sheet_Stock/G10_Fiberglass_Sheet_1_8inx1sqft;
    (c) Madcow, https://www.madcowrocketry.com/1-16-g10-fr4-plate/; (d) LOC Precision,
    https://locprecision.com/products/g-10-sheet-stock; (e) https://www.rockwestcomposites.com/g10-125-1224.html
11. Norplex-Micarta sheets, at https://www.norplex-micarta.com/wp-content/uploads/: (a) GSFR4 (2024),
    `2020/08/TDB_GSFR4.pdf`; (b) NP510A, (c) NP130, (d) NP500A (2022), (e) NP500CR (2026), `2017/07/TDB_<grade>.pdf`;
    (f) GSG10, `2020/12/TDB_GSG10.pdf`; (g) cross-reference (2025), `2017/08/Industry_Standards_X-Ref_Sheets.pdf`.
12. McMaster-Carr: (a) 8667K33, https://www.mcmaster.com/8667K33/; (b) 9910T45, https://www.mcmaster.com/9910T45/
13. Acculam Epoxyglas G10/FR4 (2016), as McMaster 8667K43. https://indico.cern.ch/event/568427/contributions/
    2336556/attachments/1366767/2070787/8667K43_Properties_4.pdf
14. Kingboard KB-6160A (copy). https://www.intectiv.si/wp-content/uploads/2023/08/Technical-data-sheet-KB-6160A-min.pdf
15. Shengyi S1141 (copy). https://www.ipcb.com/public/upload/file/20200928/f9e114d6592941eb23cd1b00875ad64b.pdf
16. The Gund Company, https://thegundcompany.com/: (a) NEMA FR4 and (b) NEMA G-10 glass epoxy laminate sheets (2024),
    `wp-content/uploads/2024/03/`; (c) high-temperature glass epoxy white paper (2023), p. 2, `app/uploads/2023/03/`.
17. MIL-I-24768 (1992), public release. https://everyspec.com/MIL-SPECS/MIL-SPECS-MIL-I/MIL-I-24768_5661/
18. E. Bergum, "Thermal analysis of base materials through assembly," PCD&M (2003).
    https://www.isola-group.com/wp-content/uploads/Thermal-Analysis-of-Base-materials-Through-Assembly.pdf
19. Isola 185HR (rev. C, 2021). https://www.isola-group.com/wp-content/uploads/data-sheets/185hr.pdf
20. IPC-TM-650 2.4.24.4, pp. 2–3. https://www.electronics.org/sites/default/files/test_methods_docs/2.4.24.4.pdf
