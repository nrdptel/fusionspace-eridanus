# Where the boundary layer turns turbulent on an ogive nose and tube below Mach 1

Does a smooth nose's laminar run end at the nose-to-tube joint, or carry on down the tube? The [laminar run
note](laminar-run-hobby-rockets.md) left that open. This one gathers the tests that looked, computes the gap they
leave, and resizes the apogee. **In short:**

- **On a short, blunt nose the pressure rise at the shoulder ends the run.** It does on hemispheres and noses up to
  about 1.1 diameters long. On one smooth 1.8-diameter nose the run ends within about 0.2 diameters of the shoulder.
- **On a slender ogive it probably doesn't, by itself.** At 11 to 33 m/s, three ogive noses stayed laminar for about 1
  to 13 diameters past the shoulder. Computed here, ogives of 4 to 6 diameters keep the layer attached there to Mach
  0.8. The rise shortens the run.
- **At high speed the run ends on the nose first.** A 3-diameter nose gave a Reynolds number of 3.7 to 4.3 million. No
  test was found behind the shoulder of a nose that long from about 25 to 250 m/s on a 98 mm tube.
- **The step at the joint matters.** The usual limit for a step facing aft is about 130 m/s at 0.1 mm and 44 m/s at 0.3
  mm. Spin doesn't matter. Wobble of 2° to 3° takes 0% to 25% off the run.
- **Apogee:** +0.6% to +4.4% if the joint always ends the run, and +0.7% to +7.6% if nothing trips it. That is at the
  wave growth that fits the towed hulls below; a wider band gives +0.4% to +13.4% with no trip. The sign is up, so a
  laminar run widens `bias.collection`'s +8.01% ([accuracy](../accuracy.md)), not explains it.

"Inference" marks this note's own computing or judgment. D is the body's diameter, and a nose's length is in D. R_t is
the Reynolds number on distance from the tip where the laminar run ends, and R_D the one on diameter. Speeds are at sea
level, 15 °C. At 98 mm, R_D is 1 million at 149 m/s.

## 1. What tests saw at zero incidence

| Nose, then a cylinder | R_D, million | R_t, million | End of the run, D from the shoulder | Did the rise end it? |
|---|--:|--:|---|---|
| Hemisphere, water tunnel [5] | to 0.91 | – | at it, by separation | yes |
| Tangent ogive, 1.12 D, water tunnel [4] | 0.47–1.2 | 0.7–1.5 | +0.02 to +0.16 | yes |
| Smooth 1.82 D, towing tank and wind tunnel [1][3] | 0.6–2.4 | 1.3–3.9 | −0.2 to +0.2 | yes, with no separation |
| Smooth 3.0 D, towing tank [1][2] | 1.9–3.1 | 3.7–4.3 | −1.7 to −0.8 | no, it ended first |
| Tangent ogive, 2 calibers, smoke tunnel [6] | 0.04–0.11 | 0.7–0.9 | +5 to +13 | no |
| Ogive, length not given, wind tunnel [8] | 0.13 | 1.8 | about +11, for a 2.5 D nose | no |
| Secant ogive, 3 D, smoke tunnel [7] | 0.17 | 0.7–0.8 | +0.9 to +1.75 | no |

**The "end" isn't one thing.** It is the first turbulent bursts in [1] and [3], the first waves in [4] and [6], the
waves' breakdown in [7], and a change in the layer's profile in [8]. Full turbulence in [6] came at 0.8 to 1.2 million,
8 to 16 D behind the shoulder. Most stations were read by eye, to about 0.03 D. [4]'s own photograph at its lowest
speed puts the waves nearer the shoulder than its plot does.

- **The best set is Power's nine hulls** [1], towed through still water with hot films on the skin. Most of their noses
  blend into the tube more smoothly than an ogive. On the 1.82 D nose in the table the end moved only 0.57 D while speed
  rose elevenfold ([1] Table 4, p. 10; its slow end has no gauge). A wind tunnel agreed to about 0.1 D ([3] fig. 1). A
  blunter 1.82 D nose turned 0.8 to 1.25 D ahead of the shoulder.
- **On the 3.0 D nose the layer behaved as on a plate.** R_t stayed near 4 million and the end moved forward with speed.
  Below R_D of 1.7 million it passed the last gauge plotted, 0.76 D ahead of the shoulder ([1] fig. 10, p. 28).
- **The laminar run showed in the drag.** That hull had 14% to 17% less drag at R_D 0.86 million than with a trip wire,
  and 3% to 4% less at 3.1 million ([1] fig. 14, by eye). The gap includes the wire's own drag. A bare hull has no fins
  or blunt base, so a rocket's share is smaller.
- **The short ogive sits at the edge of separating.** A misalignment of 0.067° may have decided which side separated
  ([4] p. 234). Its name, "1.5 cal", is the ogive's radius: the nose is 1.12 D long.
- **A rise that lasts is worse than a brief one.** In [8], a mild rise kept up along the whole tube cut R_t from 1.8
  million to 0.6 to 0.9 million. A straight tube has no such rise.
- **The last three rows are slow.** They match 7 to 25 m/s on a 98 mm tube: leaving the rail, and near apogee. The
  tunnels' own unsteadiness may have set their R_t.

## 2. The gap, computed

**Inference, all of it.** Source rings give the pressure on a nose and tube. A finite-difference laminar layer runs
under it. A short form of the e^N method then says where waves have grown by e to the power N.

**Does the layer separate?** This depends on shape and Mach number, not on size:

| Nose | Still attached at the shoulder to |
|---|---|
| Ogive of 4, 5 or 6 D | Mach 0.8, the highest tried |
| Von Karman (Haack) of 6 D; ellipsoid of 3 D | Mach 0.8 |
| Ogive of 3 D; von Karman of 5 D | Mach 0.7 |
| Ellipsoid of 2 D | Mach 0.6 |
| Ogive of 2 D | under Mach 0.3, barely |
| Hemisphere; cone with a sharp corner | separates at any speed |

The code matches the least pressure on seven of Power's hulls within 0.016 in pressure coefficient, and the separation
point on the four that separate within 4%. Its Mach correction was checked only on a body without a joint.

**Why a slender ogive gets away with it.** Its lowest pressure sits 0.5 to 0.9 D ahead of the shoulder. The rise back to
the tube is small: 0.10 in pressure coefficient at 3 D and 0.04 at 6 D, against 0.77 on a hemisphere.

**Which N?** Use 7 here, not the textbook 9. McCarthy, Power and Huang ran a full stability calculation on the 1.82 and
3.0 D noses, and their e^11 curve fits the first bursts ([2] p. 208; figs. 6–7, p. 224). This note's short form reads
about 5 to 8 along that curve, by eye. The ogive of [6] gives 6.0 to 8.2, if its nose is 2 D long. Bodies with no
cylinder want more: 8.6 to 11.5 in [9], and 12 to 17 on the earlier note's F-15 cone in flight. No value is known for a
hobby rocket.

**Where the run ends on a clean, smooth body,** in cm behind the joint (minus is on the nose), at N of 7, then 9:

| Nose | Speed, m/s | 54 mm tube | 75 mm | 98 mm | 150 mm |
|---|--:|--:|--:|--:|--:|
| Ogive, 3 D | 73 | +21, +36 | +19, +33 | +16, +30 | +12, +24 |
| | 146 | +7, +13 | +6, +11 | +4, +9 | +2, +5 |
| Ogive, 5 D | 73 | +21, +38 | +13, +28 | +5, +17 | −16, −2 |
| | 146 | +2, +7 | −7, 0 | −20, −11 | −48, −40 |
| | 292 | −8, −4 | −21, −16 | −34, −29 | −61, −57 |
| Von Karman, 5 D | 73 | +14, +29 | +5, +15 | −2, +6 | −29, −13 |
| | 146 | −3, +2 | −14, −6 | −25, −18 | −50, −43 |

- **A clean run passes the joint only below some speed.** At N of 7 and Mach 0.2 that is R_D of 1.7 million for a 3 D
  ogive, 0.90 for 4 D, 0.57 for 5 D and 0.41 for 6 D. For 5 D it is about 155 to 170 m/s on 54 mm and 55 m/s on 150 mm.
- **At low speed these stations may sit too far back.** Power's range for the 3.0 D nose ends 0.39 D behind the shoulder
  ([1] Table 4), which must be his slowest run, at R_D of 0.31 million. No usable gauge sat there. This method puts it
  3 D behind at N of 7. If he is right, the rise does end the run there, and the top of the apogee range falls from
  +7.6% to about +4.9%.

## 3. Incidence and spin

- **Incidence of 2° to 3° shortens the run by 0% to 25%**, averaged around the body (Inference). A 6:1 spheroid kept
  1.00 of its R_t at 2.5°, 0.96 at 5° and 0.69 at 10° ([10] fig. 45; [11] figs. 67–68, by eye). A slender cone of
  5° half-angle kept about 0.8 at 2° ([12] fig. 37, by eye), and the earlier note has 0.75 to 0.85 at 2° to 3°. The
  sides lose most. No slender cone or ogive was read at 5°. On one tripped body's side, 5° changed R_t by −4% to +11%
  ([13] fig. 25).
- **On the 3 D ogive-cylinder [7] the nose and tube stayed laminar to 6°** (pp. 34, 44, 58–59), but only at about 8 m/s.
- **Spin is negligible.** The [median roll at burnout](roll-rate-as-flown.md), 237 °/s, moves the skin at 0.04% to 0.2%
  of the airspeed. About 5%, the least spin tested in [13], changed R_t by 2% to 3% (fig. 26; both ratios Inference).

## 4. A step or a seam at the joint

**A step spends some of the N the layer has left.** With h the step's height and δ* the layer's displacement thickness,
a step facing aft costs about 4.4 h/δ* and one facing forward 1.6 h/δ* ([14] eqs. 6–7). The usual limits are a Reynolds
number on step height of 900 facing aft and 1,800 facing forward ([14] pp. 1–2).

| Step at the joint (**Inference** from the sources) | Usual limit, m/s | Nothing of the run left, m/s |
|---|--:|--:|
| Facing aft, 0.1 mm | 130 | not below Mach 1 |
| Facing aft, 0.3 mm | 44 | 150 |
| Facing forward, 0.1 mm | 260 | not below Mach 1 |
| Facing forward, 0.3 mm | 88 | 195 |

- **The limit is not a cliff.** At the aft limit, [15] still finds about 77% of the run left. The last column is from
  fits to wing-like models, [15] for aft (stretched past its data) and [16] for forward. Trust it to a factor of two. No
  test was found of a known step at an ogive's shoulder, where little N is left to spend.
- **Hobby joints sit in this range.** Same-maker tubes step by about 0.1 mm and mixed ones by up to 0.3 mm ([airframe
  tolerances](hobby-airframe-tolerances.md)).
- **A spiral groove is milder than a step of the same size (Inference).** Scaled from a 1945 airfoil test ([17] Table
  II, p. 21), a 0.1 mm deep groove holds to about 155 m/s, and a 0.25 mm one to 62 m/s and could trip from 135 m/s.
  The grooves that held ran straight across the flow; the oblique ones, also the deepest, tripped. No source gives a
  hobby groove's depth: 0.1 mm is [this project's guess](discrete-steps-drag.md).
- **Joints in practice go both ways.** The layer of [7] stayed laminar past a polished threaded joint at the shoulder at
  25 m/s. A laminar engine nacelle in flight turned turbulent right at its joint ([18] p. 64).

## 5. What it is worth in apogee

**Inference.** The earlier note's script was rerun on its six designs, with the computed station in place of a fixed
R_t. It first gave back that note's +1.4% to +10.3%. Apogee change in %, smooth finish, zero incidence:

| Case | 38T | 54D | 98L | 54L | 54M | 41P |
|---|--:|--:|--:|--:|--:|--:|
| Joint always ends it, N 7 | 2.1–3.2 | 0.6–1.0 | 1.3–2.1 | 1.7–2.7 | 0.9–1.5 | 3.0–4.4 |
| Passes the joint below 44 m/s, N 7 | 2.3–3.4 | 0.7–1.1 | 1.4–2.1 | 1.8–2.8 | 0.9–1.6 | 3.3–4.8 |
| Passes the joint below 130 m/s, N 7 | 3.1–4.3 | 0.7–1.2 | 1.6–2.3 | 2.2–3.3 | 1.0–1.7 | 5.3–7.0 |
| No trip at all, N 5 | 1.9–2.8 | 0.4–0.7 | 1.1–1.7 | 1.4–2.3 | 0.6–1.1 | 4.0–5.5 |
| No trip at all, N 7 | 3.1–4.3 | 0.7–1.2 | 1.6–2.3 | 2.2–3.3 | 1.0–1.7 | 5.8–7.6 |
| No trip at all, N 9 | 4.6–6.0 | 1.2–1.7 | 2.0–2.9 | 3.0–4.3 | 1.6–2.5 | 8.4–10.3 |
| No trip at all, N 11 | 6.4–7.9 | 1.7–2.4 | 2.6–3.5 | 4.0–5.5 | 2.3–3.4 | 11.5–13.4 |

- **What happens behind the joint matters only on small rockets.** At N of 7 it is worth about 3 points on the 42 mm
  design, 1 on the 38 mm one and 0.6 or less on the rest.
- **The joint matters most between about 45 and 130 m/s.** Passing the layer below 44 m/s returns 11% to 43% of that
  worth, and below 130 m/s 81% or more, before counting the N the step itself costs.
- **The earlier note's fixed 3.4 million looks high with no trip.** It reads up to 2.7 points above N of 7.
- **On the 20 µm default** the N 7 rows become +0.7% to +5.7% to the joint and +0.8% to +9.6% with no trip, if the
  roughness doesn't trip the layer itself.
- **Left out:** incidence, seams, rail buttons and insects, which shorten the run, and base drag, which a thinner layer
  likely raises. So read the rows as upper values for their N.

## What this suggests

- **For M1.14f: laminar friction is not negligible.** Keep fully turbulent as the default. A clean, smooth rocket with
  a 0.1 mm joint may fly about 0.6% to 7% higher, the unsafe side for a waiver. Only small ones pass about 4%.
- **If it becomes an option,** end the run at the joint by default, as the earlier note says.
- **The missing measurement is small.** A 4 to 6 D ogive on a 98 mm tube, at 25 to 100 m/s in a quiet tunnel, with a
  surface indicator behind the joint, would settle the low-speed gap.

## Open questions

- Where the run ends behind the shoulder of a 3 to 6 D nose at R_D of 0.17 to 1.7 million, and of any above Mach 0.3.
- The N of a free-flying rocket, the depth of a hobby tube's groove, and motor noise, for which no subsonic test was
  found.
- Not reached: Knapp and Roache (*AIAA Journal* 6(1), 1968), Hansen and Hoyt (1984, abstract only), and Huang and
  Hannan (1975, read through [3]). The step coefficients' first paper (Crouch and others, 2006) was read through [14].

## Sources

All read 2026-12-15. `ntrs` numbers open at `https://ntrs.nasa.gov/citations/`, and `DTIC_` names at
`https://archive.org/details/`. US reports marked for public release may be cached; the rest are cited only.

**[1]** Power, DTNSRDC 77-0065, 1977: DTIC_ADA048274. **[2]** McCarthy, Power and Huang, 11th Symposium on Naval
Hydrodynamics, 1976: DTIC_ADA055859 (cite only). **[3]** Huang and Santelli, DTNSRDC, 1977: DTIC_ADA050138. **[4]**
Arakeri and Acosta, 17th American Towing Tank Conference, 1974:
<https://resolver.caltech.edu/CaltechAUTHORS:20150410-103711329> (cite only). **[5]** Arakeri and Acosta, *Journal of
Fluids Engineering* 95, 1973: <https://authors.library.caltech.edu/records/djgj3-7xn33> (cite only). **[6]** Brown,
University of Notre Dame, 1963: DTIC_AD0405913 (cite only). **[7]** Mueller, Nelson, Kegelman and Zehentner, UNDAS
TN-127, 1981: DTIC_ADA110664. **[8]** Arnal, Juillen and Michel, NASA TM-75763, 1979: ntrs 19810003848. **[9]** Boltz,
Kenyon and Allen, NACA RM A56G17, 1956: ntrs 19930089442. **[10]** arXiv 2611.36113, 2026:
<https://arxiv.org/abs/2611.36113> (CC BY 4.0). **[11]** Krimmelbein, dissertation, TU Braunschweig:
<https://elib.dlr.de/205660/> (cite only). **[12]** Fisher and Dougherty, NASA TP-1971, 1982: ntrs 19820018351.
**[13]** Fehrman, thesis, Caltech, 1955: <https://thesis.library.caltech.edu/4891/> (cite only). **[14]** Heintz and
Scholz, *Experiments in Fluids* 64:76, 2023: <https://doi.org/10.1007/s00348-023-03614-x> (CC BY 4.0). **[15]** Risius
and Costantini, *Experiments in Fluids* 66:88, 2025: <https://doi.org/10.1007/s00348-025-03994-2> (CC BY 4.0). **[16]**
Costantini, Risius and Klein, *Flow* 2, E33, 2022: <https://doi.org/10.1017/flo.2022.21> (CC BY 4.0). **[17]** Loftin,
NACA ACR L5J29a, 1945: ntrs 19930092760. **[18]** Joslin, NASA/TP-1998-208705, 1998: ntrs 19980232017.
