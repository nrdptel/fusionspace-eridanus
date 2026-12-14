# G10/FR-4's shear modulus, cold and warm, for the flutter check

This note finds the in-plane shear modulus $G_{12}$ tests give laminate of G10/FR-4's grade, how much of it and of a
carbon/epoxy fin's is left when the fin heats in flight, and how warm a 2–5 mm fin gets in a boost. It serves
[#1807](https://github.com/nrdptel/fusionspace-eridanus/issues/1807) (heating sets the flutter speed high), a built-in
G10/FR-4 modulus for the [flutter check](../physics/flutter.md) and M2.11's readings ([roadmap](../ROADMAP.md)). It
builds on the flutter page's *Moduli in a warm fin* and on [fin-flutter-tests](fin-flutter-tests.md) and
[flutter-measured-onsets](flutter-measured-onsets.md), which took G10 at 7.69 or 4.1 GPa without a source.
**Inference** marks this note's own reading. No source measures G10 or FR-4 sheet's own $G_{12}$, or a hobby fin's
temperature in flight. Trust room moduli to ±15%, warm fractions below $T_g$ to ±10 points, and above it only the sign.

**In short.**
- **No primary source gives G10's 7.69 GPa (1.116 Msi).** Two NCAMP qualifications of woven 7781 E-glass/epoxy, G10's
  grade, give 4.73 and 3.72 GPa (CV 5.7%, 10.3%; none of 35 specimens over 5.21). **Inference:** 7.69 GPa is
  $E/(2(1+\nu))$ with $E$ = 2.5 Msi, $\nu$ = 0.12, which the flutter page rules out for woven laminates; it reads
  the flutter speed 28–44% high, the flattering side.
- **Tested FR-4s' glass transition $T_g$ sits at 125–166 °C** (IPC-4101 allows 110), G-10CR's at 97–103 °C.
- **A whole fin at one temperature (Inference):** dry FR-4 keeps about 80–95% of $G_{12}$ at 345 K (72 °C), carbon/
  epoxy with $T_g$ ≥ 135 °C 65–85% (dry prepreg 85%), hobby resins ($T_g$ 52–91 °C) a few percent to 75%. At 460 K
  every FR-4 tested and hobby resin is past its $T_g$. At 250 K $G_{12}$ is 11–14% above room: the safe side.
- **At peak speed a fin is far below the recovery temperature.** **Inference** from a 1-D model that runs warm
  against the one tunnel test: the stiffness-weighted temperature at burnout is about 297–311 K at Mach 1.05,
  314–350 K at Mach 1.5, 339–420 K at Mach 2. A FR-4 or carbon fin's ($T_g$ ≥ 135 °C) flutter speed is then 96–99%
  of the room one at Mach 1.05 and 81–98% at Mach 1.5 (dry FR-4 89–98%); at Mach 2 only the sign is known.

## 1. Room temperature: no G10 test, but its fabric's

**Kasen's G-10CR data hold no shear modulus:** warp $E$ 28.03 GPa at 295 K, Poisson's ratio 0.1495 and strengths
[1, Table 1, p. 408]; Young's moduli by resonance [3, Table 1, p. 446]. Woven 7781 E-glass/epoxy is the nearest:

| NCAMP system | Method | $G_{12}$, GPa (Msi) | Range, GPa | CV, specimens | Laminate |
|---|---|---|---|---|---|
| Park E-765/7781 [4, p. 22] | ASTM D3518, [45/−45]3S | 4.73 (0.6857) | 4.24–5.21 | 5.7%, 18 | $V_f$ 46%, 1.77 g/cc |
| Cytec MTM45-1/7781 [5, T4-10] | not stated | 3.72 (0.54) | 3.38–5.10 | 10.3%, 17 | not stated |

- **Inference:** the means differ by 27% on one fabric, so a sheet of unknown resin and glass content spans at least
  3.7–4.7 GPa. 7.69 GPa, traced to no primary source, is 1.6–2.1 times the means; $V_f \propto
  \sqrt{G}$, so it reads Martin's speed 28% (against 4.73) to 44% (against 3.72) high. 4.1 GPa lies between them.
- **FR-4 itself:** Hutapea and Grenestedt measured FR-4's $G_{12}$, $G_{13}$ and $G_{23}$ by plate vibration [6];
  the tables are paywalled, and the abstract gives no room value. The flutter check needs $G_{12}$ (warp–fill).

## 2. Where the glass transition sits

| Material | $T_g$, °C | Method | Source |
|---|---|---|---|
| IPC-4101/21 FR-4; /24, /26 | ≥ 110; ≥ 150, ≥ 170 | TMA, DMA or DSC (IPC-TM-650) | [7] PDF pp. 12, 21–23, 27 |
| IPC-4101/20, G-10 | none required | none | [7] PDF p. 20 |
| G-10CR laminate; its neat resin | 97–103 (±5); 85–93 | not stated in the passage | [3] pp. 417–418 |
| Five FR-4 cores; 7628 core | 130–166; 138 (onset 125 by TMA) | DMA $E''$ peak, 1 Hz; TMA | [8] Table 4, p. 9 |
| Neat FR-4 resin | 129, 139 postcured | DMA flexure, $E''$ peak | [9] p. 6 |
| E-765/7781 dry; wet | 166 onset, 189 tan δ peak; 130, 146 | DMA (SACMA 18R-94) | [4] p. 74 |

**Inference:** the method moves $T_g$ 23 °C on E-765 (onset against peak), so compare a fin with the onset. 345 K is
25–31 °C below G-10CR's $T_g$ and 53 °C below the 7628 core's TMA onset.

## 3. G10/FR-4 warm and cold

Stiffness kept against room temperature; FR-4 curves read from figures by pixel (±2% of full scale):

| Data | At 72 °C | Hotter | Source |
|---|---|---|---|
| Neat FR-4 resin $E'$, postcured (2.41 GPa) | 92% | 81% at 120 °C; 37% at 140; under 4% by 155 | [9] Fig. 5 |
| 7628 FR-4 fill $E'$ (19.9 GPa) | 94% | 45% at 140 °C; 20% at 175 | [9] Fig. 6, p. 33 |
| 7628 FR-4 warp $E'$ (24.4 GPa) | 98% | 56% at 150 °C; about 50% at 160 | [8] Fig. 8, p. 8 |
| E-765/7781 $G_{12}$ (D3518), dry; wet | not tested | 79%; 47% at 82 °C | [4] pp. 14, 22 |
| MTM45-1/7781 $G_{12}$, wet | not tested | 63% at 93 °C; 61% at 121 °C | [5] T4-10 |

- **345 K (Inference):** $G_{12}$ follows the resin (92%), not the warp; the quasi-static D3518 test softens more
  (79% at 82 °C). A dry FR-4 fin keeps about 80–95%, so its warm flutter speed is 89–97% of the room one. A wet fin,
  or one of G-10CR-type resin, may keep only NCAMP's wet 47–63%.
- **460 K (Inference):** past every FR-4 scan found (to 170–180 °C). The resin is under 4% by 155 °C, the fill $E'$
  20% at 175 °C, so $G_{12}$ may keep 2–20%. [6]'s abstract gives "decreased by 33–37%" above $T_g$, at a
  temperature not stated; it conflicts unless measured near $T_g$. Only the sign is sure.
- **Cold:** at −65 °F (219 K), dry, $G_{12}$ is 24% above room for E-765 [4, p. 22] and 19% for MTM45-1 [5].
  **Inference:** linear to 250 K, +11% to +14%; a room modulus then reads the flutter speed 5–6% low.

## 4. Carbon/epoxy warm

NCAMP's carbon tests ran in-plane shear cold, at room temperature and hot after moisture saturation [11, §1.5.3,
p. 18]; no carbon report read has a hot, dry row. Those come from AGATE (dry) and MIL-HDBK-17-2F (ambient) [13, 14].

| System [source] | Cure; $T_g$ dry/wet, °C | Room $G_{12}$, GPa | Hot $G_{12}$, GPa | Kept |
|---|---|---|---|---|
| 8552 AS4 tape [10, T4-11] | not read; 205/161 | 4.83 | 2.34 at 121 °C wet | 0.49 |
| 8552S AS4 plain weave [12a, T4-9] | not read; 203/167 | 4.96 | 2.21 at 121 °C wet | 0.44 |
| MTM45-1 plain weave [12b, T4-11] | not read; 182/160 | 3.84 | 2.76 at 93 °C wet; 2.34 at 121 | 0.72; 0.61 |
| Cycom 5215 T650 weave [12c, T4-10] | not read; 166/121 | 3.90 | 2.68 at 82 °C wet | 0.69 |
| BT250E-6 weave; tape [12d, T4-10] | not read; 135/121; 138/117 | 3.99; 4.34 | 2.61; 2.64 at 82 °C wet | 0.66; 0.61 |
| T700SC/2510 weave, V-notch [13] | 132 °C; 146/131 | 4.21 | **3.57 at 82 °C dry**; 3.17 wet | **0.85**; 0.75 |
| T300/EA 9396 8HS, wet layup [14, 4.2.27(g)] | 93 °C; 176/107 | 4.37 | **2.85 at 93 °C**; 1.72 wet | **0.65**; 0.39 |
| AS4/PR 500 5HS, RTM [14, 4.2.26(g)–(h)] | 182 °C; 192 | 4.41 | 3.54 at 82 °C; **1.74 at 177 °C** | 0.80; **0.39** |
| T300/976 tape [14, 4.2.17(g)] | 177 °C; 270 | 6.27 | 5.31 at 177 °C | 0.85 |

The 2510 row pools the raw tables (pp. 196–198, 12 a condition; the SI summary's "0.004 GPa" on p. 32 is a slip).
EA 9396 lost 35% 83 °C below its $T_g$, tested at its cure temperature with 4.6–5.6% voids, interim data [14, 4-206].
The 82–93 °C rows ran at 355–366 K: at equal moisture, bounds on 345 K.

**What a hobby flyer buys**, from each maker's sheet (none gives $G_{12}$ hot): Rock West's infused twill plate, $T_g$
90 °C, method not stated, its Rhino 1411/4111 resin 90 °C by DSC after a cure topping at 85 °C [15]; DragonPlate's
prepreg plate 121 °C [15]; Aeropoxy PR2032/PH3660 91 °C by TMA [16]; Hexion MGS L 285 80–95 °C dry, 65–88 °C after
humid conditioning [17]; West System 105/205 and 105/206 heat-deflection 48–51 °C, DSC onset 52–54 °C, cure not stated
[18]. Hexion's DMA of L 285/H286 (1 Hz; by pixel, ±15% near 72 °C) keeps 64% of $E'$ at 72 °C, 25% at 80 °C, under 2%
at 187 °C after a 50 °C cure; 75% at 72 °C after a 160 °C postcure [17, p. 5]. **Inference:** a carbon fin keeps
65–85% at 345 K with $T_g$ ≥ 135 °C, roughly 50–75% near 90 °C, perhaps a few percent to 25% in room-cured West 105.
No source measures a resin and its laminate hot.

## 5. How warm a fin gets in a boost

- **A booster fin in flight [19].** NACA's magnesium fin (4.8 mm skin) on a Nike booster reached Mach 3.64 at about
  3.2 s; its flat skin was near 333–356 K then and peaked at 456–478 K 5 s later (Figs. 5–6, 8, by eye). Stanton
  numbers $h/(\rho c_p V)$ scatter 0.9–2.3 × 10⁻³ about Van Driest's turbulent 1.5 × 10⁻³ (Fig. 11). **Inference:**
  $h$ ≈ 620 W/(m²·K) at Mach 1.05 and 0.6 km, 1,070 at Mach 2 and 1.5 km; a hobby fin's shorter chord, 40–60% more.
- **A glass-laminate skin at Mach 2 [20].** In a Mach 1.99 jet near sea level a 1.14 mm glass/phenolic skin heated on
  one side rose 14–32 K by 3 s, 42–69 K by 5 s, 76–106 K by 8 s (Table II), of about 180 K; "not too reliable".
- **Through the thickness:** G-10CR conducts 0.55 W/(m·K), commercial laminates 0.25–0.35 [2, Fig. 9, p. 322],
  $c_p$ 999 J/(kg·K) at 300 K [21]; carbon/epoxy 0.98 W/(m·K) [22, Table VII]. **Inference:** $L^2/\alpha$ over the
  half-thickness is 3–6 s for 2 mm G10, 21–39 s for 5 mm; 1.4–2.3 and 9–15 s for carbon. The core lags the surface.
- **Where stiffness sits:** twist goes as $D_{66} = \int G_{12}(z)\,z^2\,dz$ [23, eq. 56]: each face's outer quarter
  holds 87.5%. $T_J$, the $z^2$-weighted mean temperature, stands for $G_E$ while $G_{12}$ falls about linearly. A
  bevel on the front 10% of chord holds about 3% of the torsion constant (**Inference**): the hot edge matters little.

**Transient (Inference).** A 1-D slab heated on both faces from 288 K: $N_{St}$ = 1.5 × 10⁻³, recovery factor 0.89,
uniform acceleration to peak Mach at burnout; G10 $k$ 0.30–0.55 W/(m·K), $\rho c_p$ 1.85 MJ/(m³·K); carbon 0.6–1.0
and 1.4, assumed. At burnout:

| Peak (burn, recovery temperature) | Surface, K | G10 $T_J$ 2 / 3 / 5 mm | Carbon $T_J$ 2 / 3 / 5 mm | Mid-plane, K |
|---|---|---|---|---|
| Mach 1.05, 0.6 km (3.4 s, 340 K) | 306–312 | 302–303 / 300 / 297 | 305 / 301–302 / 298–299 | 288–299 |
| Mach 1.5, 1.2 km (4.8 s, 393 K) | 337–350 | 330 / 322–323 / 314–315 | 337 / 327–328 / 318–319 | 288–326 |
| Mach 2, 1.5 km (4.5 s, 477 K) | 388–411 | 370–372 / 356–357 / 339–341 | 384–386 / 367 / 349 | 289–362 |
| Mach 2, 3 km (9.1 s, 460 K) | 390–414 | 384–388 / 368–370 / 350–352 | 401–403 / 381–384 / 361–362 | 292–390 |

$N_{St}$ = 2.5 × 10⁻³ widens $T_J$ to 300–311, 320–350 and 349–420 K. Against the jet test the model gives 1.2–2.7
times the measured rise from 5 s on: it runs warm, the safe side. After burnout a 3 mm G10 fin's $T_J$ climbs 21 K more
in 2 s as the speed falls. $G$ read at the recovery temperature overstates the warming 1.3–6 times: a safe bound.

## 6. What it does to the flutter speed (Inference)

$V_f \propto \sqrt{G_E}$ and Martin's figure 3 ratio $\propto 1/G_E$; §3–§4's fractions at §5's $T_J$ give:
- **Mach 1.05** ($T_J$ ≤ 311 K, 38 °C): FR-4 and carbon with $T_g$ ≥ 135 °C lose 2–8%, speed 96–99% of the room one.
- **Mach 1.5** ($T_J$ 314–350 K): dry FR-4 keeps 80–97% (speed 89–98%); carbon 65–96% (81–98%). A resin with $T_g$
  near 90 °C keeps perhaps 50–75% at the top of the range (speed 71–87%); West 105, far less.
- **Mach 2** ($T_J$ 339–420 K): a 5 mm fin stays near 66–79 °C (G10) or 76–89 °C (carbon); a 2 mm fin's outer layers
  reach FR-4's 125 °C onset, where the $T_J$ shortcut fails. Only the sign is sure.

## What this suggests

- **A built-in G10/FR-4 modulus:** 3.72 GPa (0.54 Msi), the lower NCAMP 7781 mean, cited as glass-fabric/epoxy of
  G10's grade. It lowers G10 flutter speeds 30% from the 7.69 GPa basis.
- **The LV2c reading on the flutter page** ("0.49 to 0.82 if its fins were G10") takes its top from 7.69 GPa. On
  3.72–4.73 GPa it would be about 0.46–0.64 (**Inference**): Martin further on the safe side.
- **#1807's sizes:** §6's figures and the safe bound; ask for the resin's $T_g$ beside $G_E$, warn when $T_J$ nears it.
- **A measurement would settle it:** D3518 tests of hobby G10 sheet at 23, 70 and 120 °C, dry and as stored; and
  thermocouples at a fin's surface and mid-plane on a Mach 1.5–2 flight.

## Open questions

- Hutapea and Grenestedt's FR-4 $G_{12}$ by temperature [6], paywalled; no torsion DMA of FR-4 or G10 to 200 °C;
  MIL-HDBK-17-2F's 7781 tables unread (DTIC was down). Hobby "G10" sheet's resin, $T_g$ and moisture are unknown.
- A sunlit fin's pad temperature, carbon/epoxy's $\rho c_p$, $c_p$ above 300 K and laminar run, all unsourced. No
  hobby fin's measured temperature was found; one builder's Mach 2.2 fin carried thermistors, data never shown [24].
- Flutter loads at tens of hertz, the DMA at 1 Hz; a fast rate stiffens a resin near $T_g$ (safe side), unbounded.

## Sources

Read 2026-12-13, cached in `refs/` (gitignored); all but the US government works, cite only. NTRS by id; NBS at
https://nvlpubs.nist.gov/nistpubs/Legacy/IR/; NCAMP at https://www.wichita.edu/industry_and_defense/NIAR/.

1. M. B. Kasen et al., NBSIR 79-1609 (1979), Table 1, p. 408. NBS, `nbsir79-1609.pdf`.
2. M. B. Kasen, in NBSIR 80-1627 (1980), Fig. 9, p. 322. NBS, `nbsir80-1627.pdf`.
3. NBSIR 82-1667 (1982): H. Ledbetter, Table 1, p. 446; J. Hust, pp. 417–418. NBS, `nbsir82-1667.pdf`.
4. NCAMP CAM-RP-2023-010, Park 7781 E-765 (2025), pp. 14, 22, 74. NCAMP,
   `Documents/Park-Aerospace-Corp-7781-E765-Glass-CAM-RP-2023-010-Rev-NC-MPDR-2-25-25.pdf`.
5. NCAMP NCP-RP-2009-009 Rev A, MTM45-1/7781 (2018), Table 4-10, p. 47. NCAMP,
   `Research/cytec-mtm45-1/QualificationNCP-RP-2009-009RevAMTM45-17781GlassFabric9-24-18.pdf`.
6. S. Hutapea, J. Grenestedt, *J. Electron. Mater.* 32:221–227 (2003), abstract only. doi:10.1007/s11664-003-0213-0
7. Technolam, a training deck summarizing IPC-4101E (not the standard). https://www.fed.de/fileadmin/Redaktion/PDF/
   Regionalgruppen/Stuttgart/Basismaterial_UL486E___IPC-4101E_rev.1_.pdf
8. M. Brown, N. Sottos, UIUC TAM Report 878 (1998), Fig. 8, Table 4. https://www.ideals.illinois.edu/items/464
9. P. Shrotriya, N. Sottos, UIUC TAM Report 870 (1997), p. 6, Figs. 5–6. https://www.ideals.illinois.edu/items/120456
10. NCAMP NCP-RP-2010-008 Rev D, 8552 AS4 tape (2011), Table 4-11. NCAMP, `Research/hexcel-8552/AS4-Unitape-3.pdf`.
11. NIAR CAM-RP-2010-002 Rev A, 8552 AS4 tape tests (2011), §1.5.3. Same folder, `AS4-Unitape-2.pdf`.
12. NCAMP: (a) NCP-RP-2010-011 Rev B, 8552S AS4 PW; (b) NCP-RP-2008-005 Rev A, MTM45-1 PW, `Research/cytec-mtm45-1/`;
    (c) NCP-RP-2010-056, Cycom 5215, `Research/cytec-5215/`; (d) NCP-RP-2015-020, -019, `Research/tencate-bt250e-6/`.
13. J. Tomblin et al., AGATE-WP3.3-033051-134, T700SC/2510 (2002), pp. 10, 32, 196–198.
    https://thyme.ornl.gov/CFCrush/materials/cmh17/wp3.3-033051-134.pdf
14. MIL-HDBK-17-2F, Vol. 2 (2002), pp. 4-153, 4-161, 4-183, 4-191–4-192, 4-206, 4-214.
    https://everyspec.com/MIL-HDBK/MIL-HDBK-0001-0099/MIL_HDBK_17_2F_250/
15. Rock West, https://www.rockwestcomposites.com/402-44.html and its Rhino 1411/4111 sheet; DragonPlate,
    https://dragonplate.com/carbon-fiber-artisan-sheets
16. PTM&W, AEROPOXY PR2032 bulletin, p. 2. https://aircraftspruce.com/catalog/pdf/AEROPOXYPR2032TDS.pdf
17. Hexion, MGS L 285 (2005), pp. 2, 5. https://aircraftspruce.com/catalog/pdf/mgs285tech.pdf
18. Gougeon, WEST SYSTEM 105/205–207 (2014), https://www.westsystem.com/app/uploads/2022/09/105_205-207-Combined.pdf;
    105/206 Rev 2, https://eu.westsystem.com/app/uploads/2023/07/
19. A. Swanson, C. Rumsey, NACA RM L56F11a (1956), pp. 4–11, Figs. 5–6, 11. NTRS 19930089374.
20. L. Vosteen, R. Rosecrans, NASA TM X-121 (1959), pp. 2–7, Tables I–II. NTRS 19980227822.
21. NIST, *G-10 CR (Fiberglass Epoxy)*. https://trc.nist.gov/cryogenics/materials/G-10%20CR%20Fiberglass%20Epoxy/
22. NASA/TM-20230017100 (2024), Table VII, p. 10. NTRS 20230017100.
23. A. Nettles, NASA RP-1351 (1994), eq. 56. NTRS 19950009349.
24. A builder's *YikStik3* page, a lead only. https://gag.com/rockets/airframes/YikStik3
