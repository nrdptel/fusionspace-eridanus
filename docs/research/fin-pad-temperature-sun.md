# How hot a fin sits on a sunny pad, and how much of it lasts to burnout

This note sizes a fin's temperature on a sunlit desert pad by color, and how much of that warmth is still in the
fin at burnout. It serves [#1807](https://github.com/nrdptel/fusionspace-eridanus/issues/1807) (the flutter page's
heating size) and builds on [laminate-shear-modulus-warm](laminate-shear-modulus-warm.md), whose 1-D model starts
every fin at 288 K. **Inference** marks this note's own arithmetic. No source measures a hobby fin on a pad. The
aircraft analyses and a photovoltaic panel fit below are the nearest evidence. Trust the pad excess over the air
to about ±10 K, the warm start's share at burnout to ±0.15, and the air term to a few kelvin.

**In short.**
- **The hot air counts in full.** On a 35 °C desert afternoon the whole fin and its recovery temperature start
  20 K above the parent's 288 K, and that 20 K reaches burnout in full (**Inference**, a linear model).
- **Sun adds 5–15 K to a white fin, 10–20 K to natural G10, 15–35 K to black paint or bare carbon** in light wind
  (**Inference**). In still air a balance that runs warm gives black 32–46 K, and 59 K over a bright playa. A dark
  aircraft skin at 38 °C air reads 82–89 °C on Europe's light-aircraft rule curve, a white one 54 °C, both after
  3 minutes' taxi and takeoff. A black fin at 35 °C air sits near 50–70 °C before ignition, at or past a room-cured
  hobby resin's glass transition (52–54 °C onset for West 105).
- **The pad excess fades only partly by burnout.** A 2–5 mm fin keeps 47–72% of it at Mach 1.05 and 26–61% at
  Mach 1.5 (**Inference**, the parent's model, $N_{St}$ = 1.5 × 10⁻³). The fin reaches its pad temperature within
  3–20 min (three time constants).
- **What it moves:** on a 35 °C sunny day the stiffness-weighted temperature at burnout is 338–340 K at Mach 1.05
  and 352–366 K at Mach 1.5 for a black fin, against the parent's 297–305 and 314–337 K. The parent's 288 K start
  sits on the flattering side: a fin warmer than assumed is softer, and its flutter speed lower.

## 1. The pad: air, ground, sky and sun

- **Air.** Hot western afternoons above 30 °C average 32.4–37.0 °C at nine sonde stations
  ([hot-day-lapse-rate](hot-day-lapse-rate.md) §2). MIL-HDBK-310's hottest-1% day holds 44–49 °C from noon to 5 pm,
  with 1,120 W/m² of sun at noon and 1 pm and a 4 m/s wind at 3 m [3, Table I, p. 72].
- **Ground.** In strong sun and light wind the ground runs 15–30 K above shelter air [3, §5.1.1, p. 6];
  MIL-STD-810H gives 17–33 K by the ground's type and color [4, Part One, Annex C, p. C-2].
- **Sky.** A clear sky radiates as a black body 5–30 K below the air, colder when the air is dry [7, §10.6, p. 596].
- **Playa.** An albedometer over the Black Rock Desert read 0.30–0.60 from 400 to 750 nm (0.35–0.60 off the roads)
  [13, §4.1, Figs. 10–12]. It saw the visible band only; the broadband albedo is not given.

## 2. What aircraft rules and analyses say

None of them is a fin on a pad, but they set the size. The aircraft cases are one sunlit skin over a closed box.
- **FAA AC 20-107B gives no number.** It asks for environmental design criteria [1, §6.d, p. 6] and repaint rules
  that restrict colors raising structural temperature [1, §10.b, p. 20].
- **82 °C (180 °F)** is the industry's usual maximum operating temperature for commercial structure, and it already
  counts cooling during taxi and takeoff; a lower limit may mean lighter paint [2, pp. E-74–E-75]. Boeing's 727
  graphite elevator was analyzed at a uniform 82 °C and −59 °C [12, §3.1.3.1, p. 8].
- **Lockheed's L-1011 composite fin [11, pp. 261–262].** Las Vegas air reaches 319 K (46 °C) about once in
  10,000 hours. In still air, with the sun 45° to the fin surface, a dark blue skin reaches 365 K and a white one
  23 K less. The cover peaks at 363 K after 30–40 min (Fig. 5, by eye), is 355 K as takeoff begins and falls
  about 25 K in the minute after (Fig. 6, by eye). Fig. 4's steady state, read by pixel (±1 K), is 12–14 K
  above the air at absorptance 0.2, 39–44 K at 0.8 and 45–50 K at 0.95 (air 294–322 K): 6–11 K under the text.
- **Europe's light-aircraft rules.** CS-22 treats up to 54 °C as normal operation [9, AMC 22.613(c), p. 2-D-1].
  CS-VLA accepts 54 °C for a white surface in vertical sun and gives a curve for other colors, citing [11] and [12]
  [10, AMC VLA 613(c), p. 2-5]. Its conditions: 38 °C air, still, sun overhead, emittance 0.9, and the skin cooled
  by 3 minutes' taxi and takeoff, so a parked skin runs warmer. It reads (by pixel, ±1 K) 54 °C at absorptance 0.2,
  82 °C at 0.8 and 89 °C at 0.95. EASA's proposed memo for composite light aircraft keeps 54 °C for white, asks other
  colors to show it, and accepts a $T_g$ 27.8 K or more above the maximum operating temperature [8, §3.2.5, p. 12].
- **MIL-STD-810H.** Materiel fully exposed to the sun can pass 60 °C in 35–40 °C air, and gloss white cuts that
  considerably [4, Method 505.7, Annex A, §7.2, p. 505.7A-4]. Its 71–85 °C "aggravated solar" range is for
  enclosed compartments behind glazing, such as cockpits [4, Method 501.7, §2.3.2b(1), p. 501.7-7], not an open plate.

## 3. How much sun each finish takes in

| Finish | Solar absorptance α | Emittance ε | Source |
|---|---:|---:|---|
| Black paints and lacquer (11 listed) | 0.91–0.98 | 0.75–0.94 | [5, black coatings, p. 7] |
| Carbon black in acrylic | 0.94 | 0.83 | [7, Table 10.5, p. 598] |
| Bare carbon composites (M46J, M55J, M40) | 0.91–0.94 | 0.73–0.80 (normal) | [6, §4.8, p. 47] |
| White paints (24 listed, fresh) | 0.09–0.39 | 0.82–0.92 | [5, white coatings, p. 8] |
| Commercial and house white paints (3 of them) | 0.28–0.39 | 0.82–0.90 | [5, p. 8] |
| White after UV (A-276, Z-202) | 0.40–0.44 | 0.87–0.88 | [5, p. 8] |
| Light yellow and green paints (proxies for natural G10) | 0.38–0.57 | 0.87–0.91 | [5, p. 9] |

No source found measures G10 or FR-4 laminate itself. Natural G10 is pale and translucent, so this note takes
0.4–0.6 by its color (**Inference**). Black-dyed G10 should sit with the black paints. White paint ages darker.

## 4. A fin on the pad (Inference)

**Method.** A thin vertical fin takes sun on both faces and loses heat from both. Each face sees half sky and
half ground. The sunlit face gets 1,000 W/m² beam times the cosine of the sun's elevation (taken face-on in
azimuth), 50 W/m² sky diffuse and half the ground's reflection; the shaded face the last two. The ground's albedo is
0.35; emittance 0.85 for black, 0.90 for the rest (§3). Convection is the larger of laminar forced flow on a 0.15 m
chord [7, eq. 6.68, p. 309] and free convection on a vertical plate [7, eq. 8.13a, p. 419]. Air is 35 °C at 87 kPa,
the sky 20 K below it and the ground 20 K above. The fin's excess over the air, K, for still air / 1 m/s / 3 m/s:

| Sun's elevation (sunlit, shaded face) | Black, α 0.94 | Natural G10, α 0.55 | White, α 0.25 | Aged white, α 0.40 |
|---|---:|---:|---:|---:|
| 30° (1,021, 155 W/m²) | 46 / 35 / 25 | 29 / 21 / 15 | 15 / 10 / 7 | 23 / 16 / 11 |
| 60° (719, 219 W/m²) | 39 / 29 / 20 | 24 / 17 / 12 | 13 / 8 / 6 | 19 / 13 / 9 |
| 75°, a summer noon (495, 237 W/m²) | 32 / 23 / 16 | 20 / 14 / 10 | 10 / 7 / 5 | 15 / 10 / 7 |

- **Corners.** Black (α 0.96, ε 0.80) at 30° over a 0.5-albedo playa, still, 0.25 m chord, sky −5 K, ground +30 K:
  59 K. Black (α and ε 0.91) at 75° over 0.2 albedo, 3 m/s, 0.08 m chord, sky −30 K, ground +15 K: 8 K.
- **It runs warm.** Run as one sunlit skin over an insulated back at Lockheed's Fig. 4 conditions, it gives 58 K
  at α 0.8 where Lockheed gives 41 K. A 1.6 m panel at α 0.77–0.90, calm, gives 45–51 K. Sandia's fit to thousands
  of readings on open-rack modules gives 28 K at 1,000 W/m² on the module in calm air and 18 K at 6 m/s (10 m wind)
  [14, eq. 11, p. 18; Table 1, p. 20]. An insulated back raises it to 60 K. Laminar correlations miss gusty outdoor
  air: the balance reads 1.4–1.8 times high on large plates. A 0.1–0.2 m fin is less affected; how much less is
  unbounded. An operating module also exports some sunlight as power, so a passive dark panel runs warmer.
- **Best reading.** In 1–3 m/s wind: black or bare carbon 15–35 K, natural G10 10–20 K, white 5–15 K (aged at the top)
  above the air. Still air and low sun can add 10–25 K to black. Every choice makes the balance read warm: a
  1,000 W/m² beam at low sun, face-on azimuth, a playa's albedo against scrub, laminar convection, and leaving out the
  airframe's shadow on some fins and the root's conduction into a cooler airframe (these two by unbounded amounts).
- **Time to get there.** The time constant is $\rho c_p t / (2(h + h_r))$ for thickness $t$, with
  $h$ = 4–16 and $h_r$ ≈ 7 W/(m²·K) from the balance. With the parent's $\rho c_p$, G10 takes 1.4–6.6 min (2 mm
  in 3 m/s to 5 mm in still air), carbon a quarter less. Three time constants (95%) are 3–20 min. Lockheed's
  thick fin box took 30–40 min [11, Fig. 5]. Sandia saw about 30 min of heat-up on a double-glass panel [14, p. 18].
- **On the pad (Inference).** At 35 °C air: black 50–70 °C, natural G10 45–55 °C, white 40–50 °C. At MIL-HDBK-310's
  extreme 49 °C, still air and low sun, the balance puts a black fin past 90 °C. A maker's 10–40 °F for a closed
  bay over the air by color ([altimeter-bay-temperature](altimeter-bay-temperature.md) §4) is the same size.

## 5. Once it moves: what is left at burnout (Inference)

The parent's slab model is linear in temperature. So $T_J$ at burnout splits into three parts.
- **The parent's 288 K result.**
- **The air term.** Raising the air by $\delta$ raises both the start and the recovery temperature by $\delta$
  (same speed), so $T_J$ rises by the full $\delta$.
- **The pad excess** $\Delta T_{pad}$, times a factor $f$: the share of a uniform start excess the $z^2$-weighted
  mean keeps at burnout, with no heating at all.

This note re-ran the model ([laminate-shear-modulus-warm](laminate-shear-modulus-warm.md) §5's inputs, 60 cells,
explicit steps). It reproduces the parent's 288 K table 0.5–3 K low. Doubling the cells moves $f$ by under 0.001.

| Burnout case | $f$, G10 2 / 3 / 5 mm | $f$, carbon 2 / 3 / 5 mm |
|---|---:|---:|
| Mach 1.05, 0.6 km, 3.4 s | 0.55 / 0.63–0.64 / 0.72 | 0.47–0.48 / 0.59 / 0.68–0.69 |
| Mach 1.5, 1.2 km, 4.8 s | 0.37–0.39 / 0.49–0.50 / 0.60–0.61 | 0.26–0.28 / 0.40–0.42 / 0.55 |

$N_{St}$ = 2.5 × 10⁻³ lowers $f$ by 0.07–0.16. The model heats faster than the one tunnel test, so it also sheds a
warm start too fast: $f$ reads low here, and $f$ = 1 is the safe bound. The rail lasts a fraction of a second. In
flight the sun adds $\alpha G/h$ ≈ 0.94 × 1,000 / 620 ≈ 1.5 K at most (Mach 1.05's $h$), against the parent's
recovery temperatures 56–113 K above the local air. Then $T_J$ at burnout, K, for 35 °C air, 2–5 mm G10 and carbon:
the parent's value, plus 20 K, plus $f$ times the pad excess (rounded outward).

| Burnout case | Parent, 288 K | Fin at air | +15 K (G10, aged white) | +30 K (black, wind) | +45 K (black, still) |
|---|---:|---:|---:|---:|---:|
| Mach 1.05 | 297–305 | 317–325 | 327–333 | 338–340 | 346–350 |
| Mach 1.5 | 314–337 | 334–357 | 343–362 | 352–366 | 361–370 |

- **Second-order terms.** At the same Mach, 35 °C air means 3.4% more speed, so a 7% larger recovery rise:
  4 K on the recovery temperature at Mach 1.05, 8 K at Mach 1.5, of which $T_J$ takes part (the table reads cool).
  Hot afternoons cool by 11 K/km near the ground, not 6.5 ([hot-day-lapse-rate](hot-day-lapse-rate.md) §2), so the
  air at burnout is 3–5 K cooler than the shifted standard (the table reads warm, late in the burn only). Hot air
  is 7% thinner, so $h$ falls and $f$ rises a little (the table reads cool). Net, a few kelvin cool (**Inference**).
- **What it means.** At Mach 1.5 a black fin on a 35 °C sunny day reaches 79–93 °C at burnout. That reaches or
  passes the 52–91 °C $T_g$ of the hobby resins in the parent's §4. Even at Mach 1.05, 65–77 °C passes a
  room-cured West 105's onset. The parent's §6 speed fractions at 288 K are not safe bounds on a hot, sunny field.

## What the project can use

- **#1807's sizes (a suggestion).** Write the burnout temperature as the parent's 288 K value, plus the air's
  excess over 288 K, plus $f$ times the pad excess. Use $f$ = 1 as the safe bound and §5's values as the
  model's reading. Pad excess by finish: black or bare carbon 15–35 K (to about 60 K in still air), natural G10
  10–20 K, white 5–15 K. Expected effect: on a 35 °C sunny day a natural 3 mm G10 fin at Mach 1.5 rises from
  322–323 K to 347–353 K by §5's $f$, 352–363 K at $f$ = 1. This is the flattering side: leaving the pad out puts
  the stiffness, and the flutter speed, high.
- **A pad temperature input** (air plus a finish excess), beside the resin's $T_g$, would let the flutter check
  warn when the pad alone nears $T_g$. EASA's proposed margin, $T_g$ at least 27.8 K above the operating
  temperature [8], is one published yardstick; it is a certification practice for aircraft, not a launch rule.
- **Data.** The sources below are cached under `refs/research/fin-pad-temperature-sun/` for reading only. US
  government works [1–6] are public domain; NASA marks the contractor reports [11, 12] for public use; [14] is a
  Sandia report on OSTI. EASA's memo [8] states all rights reserved and the copies of [9, 10] carry unchecked terms:
  cite only. Lienhard's textbook [7] allows personal and non-profit teaching use: cite only. [13] was read online,
  not cached, its license not recorded. No table or figure is copied; the readings by pixel are this note's own.

## Open questions

- No measured temperature of a hobby fin on a pad. A thermocouple taped to a black and a white fin, with air
  temperature and wind logged, at one summer launch would settle §4.
- G10's and FR-4's own solar absorptance, and how deep sunlight reaches in a translucent laminate.
- Outdoor convection on a 0.1–0.2 m plate in gusty wind; the root's conduction into the airframe; the body's
  shadow on fins away from the sun. All unbounded here.
- Not read: ASTM D4803 and E1980 (heat buildup and roof temperature), CMH-17 Vol. 3, both paywalled; the ASTM G173
  direct-beam reference, whose host would not resolve. Moisture lowers $T_g$ [1, §11.b(6), p. 25], by an
  unknown amount in hobby laminate.

## Sources

Read 2026-12-14, cached in `refs/research/fin-pad-temperature-sun/` unless marked.

1. FAA, AC 20-107B, *Composite Aircraft Structure* (2009), §6.d p. 6, §10.b p. 20, §11.b(6) p. 25.
   https://www.faa.gov/documentLibrary/media/Advisory_Circular/AC20-107B.pdf
2. C. Seaton, L. Ilcewicz, C. Ashforth, DOT/FAA/TC-21/35 (2022), pp. E-74–E-75.
   https://rosap.ntl.bts.gov/view/dot/62771/dot_62771_DS1.pdf
3. MIL-HDBK-310 (1997), §5.1.1 p. 6; Table I p. 72.
   https://everyspec.com/MIL-HDBK/MIL-HDBK-0300-0499/MIL_HDBK_310_1851/
4. MIL-STD-810H (2019), Part One Annex C p. C-2; 501.7 §2.3.2b(1) p. 501.7-7; 505.7 Annex A p. 505.7A-4.
   https://everyspec.com/MIL-STD/MIL-STD-0800-0899/MIL-STD-810H_55998/
5. J. Henninger, NASA RP-1121 (1984), pp. 7–9. https://ntrs.nasa.gov/citations/19840015630
6. L. Kauder, NASA/TP-2005-212792 (2005), §4.8 p. 47. https://ntrs.nasa.gov/citations/20070014757
7. J. Lienhard IV and V, *A Heat Transfer Textbook*, 6th ed. (2024), pp. 309, 419, 596–598. https://ahtt.mit.edu/
8. EASA, Proposed CM-S-006 Issue 01, *Composite Light Aircraft* (2015), §3.2.5 p. 12. https://www.easa.europa.eu/
   sites/default/files/dfu/%27proposed%27%20CM-S-006%20Issue_01_Composite%20Light%20Aircraft_PUBL.PDF
9. EASA, CS-22 Amendment 1 (2008), CS 22.613 and AMC 22.613(c), p. 2-D-1. Copy at
   https://ulc.gov.pl/_download/ltt/standatdy/CS-22_1_en.pdf
10. EASA, CS-VLA (ED Decision 2003/18/RM), AMC VLA 613(c), p. 2-5. Copy at
    https://ulc.gov.pl/_download/ltt/standatdy/CS-VLA_1_en.pdf
11. W. Stauffer, A. James, in NASA CP-2036 Part 1 (1978), pp. 261–262, 270–271, Figs. 3–6. NTRS 19780019103.
12. NASA CR-3290, *Advanced composite elevator for Boeing 727 aircraft*, Vol. 1 (1981), §3.1.3.1 p. 8.
    NTRS 19840019654.
13. J. Boehmler et al., *Sensors* 18:3504 (2018), §4.1, Figs. 10–12. https://doi.org/10.3390/s18103504 (not cached)
14. D. King, W. Boyson, J. Kratochvil, SAND2004-3535 (2004), eq. 11 p. 18, Table 1 p. 20.
    https://www.osti.gov/servlets/purl/919131
