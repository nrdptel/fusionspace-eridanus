# How far the boundary layer stays laminar on a hobby rocket, and what it is worth

HPR Sim takes the boundary layer as turbulent from the nose tip ([aero](../physics/aero.md), [#18][i18]). How much of a
real rocket is laminar, and what does that do to apogee? **In short:**

- **A smooth, clean nose is laminar for a long way.** Flight data on a polished cone hold laminar flow to a Reynolds
  number of about 3.4 million below Mach 0.8, seven times the 500,000 Niskanen assumed. At sea level that is about 50
  cm at 100 m/s and 25 cm at 200 m/s. Car paint and sanded laminate are smooth enough. The first joint often ends the
  run at speed, less surely in the slow coast.
- **Ending the run at the nose-to-tube joint raises apogee by about 0.5% to 4%** on six public or invented designs with
  a smooth finish. If a tip joint, a nib or a rough print trips the layer in the first 3 cm, it is worth 0.2% at most.
- **Square and rounded fins give nothing below about Mach 0.9.** A laminar run on airfoiled fins is nearly canceled by
  another term. HPR Sim takes fin friction on the rocket's length, and on the fin's own chord it would be higher
  ([#484][i484], not yet tested). The two together come to −2.1% to +2.3%.
- **The sign is firm, the size is not.** A laminar run lowers drag, so it would widen `bias.collection`'s +8.01%
  ([accuracy](../accuracy.md)), not explain it. The sizes are arithmetic; no measurement on a hobby rocket was found.

"Inference" marks this note's own computing or judgment. R_t is the Reynolds number on distance from the tip (or a
fin's front edge) where fully laminar flow ends. Distances are at sea level, 15 °C.

## 1. Smooth slender bodies

**The best flight set is a cone carried on an F-15** [1][2]. It is 113 cm long with a 5° half-angle, finished to 0.25
µm or better, and gave 82 points on 27 flights. The authors corrected them to zero incidence and an unheated wall.
Transition took about 16% more length to finish than to start ([1] p. 11). Read by eye from [2] fig. 17, p. 5-18:

| Mach at the cone's surface | R_t low, million | R_t middle, million | R_t high, million |
|---|--:|--:|--:|
| 0.5–0.8 | 2.7 | 3.4 | 4.2 |
| 0.8–1.2 | 3.2 | 3.9 | 5.0 (one point at 6.9) |
| 1.2–1.9 | 5.1 | 7.1 | 8.5 |

- **A low-speed tunnel agrees.** Two bodies of revolution in the Ames 12-foot tunnel, Mach 0.1 to 0.3, held to about
  3.0 to 4.3 million ([3] fig. 6, read by eye). One was fiberglass with sprayed lacquer rubbed down with 600-grit paper
  ([3] p. 3), a finish a hobbyist can match, though on a shape built for long laminar runs.
- **Rocket models disagree by 2 to 4 times in length.** A polished 15° cone stayed laminar for 64 cm at Mach 1.41 to
  2.36 with its booster burning ([4] pp. 12–13, 35). The polished RM-10 rocket, coasting from Mach 2.5 to 1.0, was
  already in transition 23 cm from its tip ([5] pp. 7–8).
- **A painted body can do it too.** A painted, sanded and waxed RM-10 with sealed, faired joints was laminar over its
  whole 1.27 m at Mach 1.6, up to 11 million. At higher tunnel pressure R_t fell to half that or less ([6] pp. 4, 8–9).
- **A gap:** the F-15 set covers about 4.5 to 14.5 million per meter, and a rocket at 300 m/s near the ground sees 20
  million. From Mach 0.65 to 1.4 at 15 to 30 million per meter, only RM-10 speaks, and it read short.

**Inference:** the laminar run on a smooth, sharp nose at zero incidence, from the table above and [3]:

| Speed, m/s | Mach | Run low, cm | Run middle, cm | Run high, cm |
|--:|--:|--:|--:|--:|
| 50 | 0.15 | 79 | 99 | 126 |
| 100 | 0.29 | 39 | 50 | 63 |
| 200 | 0.59 | 20 | 25 | 31 |
| 300 | 0.88 | 15 | 19 | 24 |
| 600 | 1.76 | 12 | 17 | 46 |

At 300 m/s the low uses 3.0 million, from RM-10, already in transition there, so it isn't a floor. At 600 m/s the low
is from [6] and the high from [4]. A 20 cm nose could be wholly laminar up to about 250 m/s, and a 60 cm one to 80 m/s.

**What a launch day changes (Inference unless cited):**
- **Wobble of 2° to 3°** cuts the run averaged around the body to about 0.75 to 0.85 of its length, from tunnel cones
  at incidence ([1] figs. 35, 37).
- **Skin temperature** is strong: the F-15 fit goes as the wall's temperature ratio to the power −7 ([2] fig. 16). Skin
  still at air temperature gives about 1.1 times the run at Mach 0.3 and 1.5 times at Mach 0.6, just past the fit's
  range; [4] p. 12 saw no such trend. Skin 20 °C hotter from the sun gives about 0.7 times at Mach 0.3.
- **Rough air** matters mostly below about 50 m/s, where strong convection could cut the run to 0.5 to 0.8. On a glider
  it acts like 0.2% of tunnel turbulence at most ([22] p. 6); a plate's R_t halves at 0.34% ([7] fig. 7, by eye).
- **Motor vibration** didn't trip [4]'s cone. No source bounds motor noise at a subsonic nose.

## 2. What trips the layer

**A round grain trips the layer near a roughness Reynolds number of 250 to 600.** That is the speed at the grain's top
times its height, over the viscosity there. It holds to Mach 2 ([8] p. 6; also [9] pp. 12–13, [10] pp. 7–8). The low
end is for a nominal grain size, the high end for the tallest grain [9]. Wide, flat flecks trip near 120 to 260 ([11]
fig. 7, by eye).

**Inference**, from a computed laminar layer on a cone, 2 to 10 cm from the tip: the height that trips is 61 to 141 µm
at 100 m/s, 38 to 87 µm at 200, 30 to 69 µm at 300 and 25 to 58 µm at 600. Against peak heights from [hobby finish
roughness](hobby-finish-roughness.md) (the print's is its Ra times 4.4, and the nib's is assumed):

| Finish or feature | Height | Trips a nose's layer above |
|---|---|---|
| Automotive paint, sanded laminate | 3–14 µm | never below 700 m/s |
| Unsanded sprayed coat | 39–50 µm | 130–420 m/s |
| Bare print, 0.2 mm layers | 40–106 µm | 50–400 m/s |
| Dust nib or run | 50–100 µm | 50–260 m/s |
| Joint step facing aft (the air drops off it) | 0.1 mm; 0.3 mm | 130 m/s; 44 m/s |
| Joint step facing forward | 0.1 mm; 0.3 mm | 260 m/s; 88 m/s |
| Screw heads, pins, rail buttons | 1–10 mm | any flight speed, in a widening wedge |

- **Steps** use the X-21 program's limits, speed times height over viscosity: 900 facing aft and 1,800 facing forward
  ([12] fig. 9). On an F-15B wing at Mach 1.7 a 0.114 mm forward step barely mattered and a 0.343 mm one tripped ([13]
  pp. 25–27). Others scatter both ways. Niskanen quotes 0.05 mm at 60 m/s for a ridge around the body, about 200 on the
  same scale ([20] p. 42), and a 0.05 mm aft-facing lap tripped an airplane's tail ([21] p. 17). A 0.9 mm forward step
  on an airplane's nose did not trip ([21] p. 15).
- **The joint likely ends the run at speed (Inference).** Same-maker tubes step by about 0.1 mm and mixed ones by up to
  0.3 mm ([airframe tolerances](hobby-airframe-tolerances.md)). A 0.1 mm step may trip anywhere from 30 to 260 m/s by
  these limits, so a slow coast may carry laminar flow past it. The X-15's 4.4 mm nose-joint step kept its fuselage
  turbulent ([14] pp. 2–3, 7–8), but that is 15 to 44 times a hobby step. A separate tip puts a joint near the point.
  Not bounded: waves in tubes and noses, and how many nibs and insects a flown rocket carries.

## 3. Fins: below about Mach 0.9 the edge decides

- **Square edge:** the flow separates at the corner, turns turbulent and reattaches 4 to 5.5 thicknesses back ([15],
  quoting others' tests). Laminar share: none.
- **Rounded (half-circle) edge:** it separates where the curve meets the flat, reattaches within a thickness and is
  turbulent after ([16] table 1, p. 319; p. 324). Laminar share: about none. The bubble is gone by Mach 0.95 on a
  round-nosed plate ([round-nose plates](round-nose-tain-cumpsty.md)). Of the private collection's 279 fin sets, 210
  (75%) are drawn square or rounded ([fin edge drag](fin-edge-drag.md)).
- **Airfoiled edge:** the best plate datum is 4.29 million at Mach 0.27, reached only by tilting the plate: even an
  elliptical nose grew a bubble at zero incidence ([17] p. 7, fig. 5(a)). At Mach 2.0 sharp and slightly blunt plates
  gave 1.5 to 2.35 million unswept and about half to three quarters of that at 45° of sweep ([17] fig. 5(b)). Where
  sweep left the edge subsonic, which 45° does to Mach 1.41, the flow separated and was always turbulent behind ([17]
  pp. 7, 9).
- **At the root** the body's turbulence spreads into the fin at about 9.5° ([18]). **Inference:** it takes 20% to 30%
  of a 100 mm fin's laminar area. Root fillets lie inside that strip.

**Inference:** below Mach 0.9, a 156 mm airfoiled fin is then laminar over 70%, 53% and 37% of its chord at 100, 200
and 300 m/s, with R_t of 1.5 million on the fin's own chord and the root loss taken off. An assumed disturbed case of
0.5 million gives 35%, 19% and 13%. At 600 m/s and 45° of sweep the range is about 7% to 16%. A nick in the edge made a
large turbulent wedge on the F-15B wing ([13] p. 25), and hobby fins get landed on, so the low case is as likely as the
middle one. Hampton's 2013 NAR report computes a fin's layer and says it had no way to test it [19].

## 4. What it is worth in apogee

**Niskanen's "under 5%" is a computed comparison, not a measurement.** He compared Barrowman's turbulent and partly
laminar methods, naming no design and giving no sign ([20] p. 43). He put transition at 500,000, about 7 cm at 100 m/s,
and warned that a nose joint may trip it earlier (p. 42). Barrowman's method takes 1,700/R off the whole surface's
friction ([23] pp. 43–47). Run here on six smooth designs it gives +0.7% to +2.6%, which agrees.

**Inference, this note's sizing.** Six designs flew in HPR Sim, straight up in calm air. A small integrator reflew its
drag less the friction saved; with none saved it matches within 0.03%. 38T and 54D are public demo files. The rest are
invented: 98 mm and 54 mm sport rockets, a 57 mm Mach 2 rocket and a 42 mm mid-power one. Each range runs from matching
the laminar layer's thickness at transition (low) to Prandtl's older form (high). Apogee change in %, smooth finish:

| Case | 38T | 54D | 98L | 54L | 54M | 41P |
|---|--:|--:|--:|--:|--:|--:|
| body, tripped at 3 cm | 0.0–0.1 | 0.0 | 0.0 | 0.0–0.1 | 0.0–0.1 | 0.0–0.1 |
| body, R_t 2.0 million, to the joint | 1.7–2.6 | 0.4–0.8 | 0.5–0.9 | 0.9–1.6 | 0.6–1.1 | 2.3–3.6 |
| body, R_t 3.4 million, to the joint | 2.6–3.8 | 0.9–1.5 | 1.1–1.8 | 1.7–2.7 | 1.2–2.0 | 3.0–4.4 |
| body, to the joint at every speed | 2.7–4.0 | 2.3–3.4 | 1.6–2.4 | 2.0–3.0 | 3.6–5.4 | 3.0–4.4 |
| fins turbulent, on own chord | −1.8 | −2.8 | −2.2 | −2.3 | −3.0 | −3.7 |
| airfoiled, R_t 0.5 million | −0.3 to 0.1 | −1.7 to −1.2 | −1.3 to −0.8 | −1.0 to −0.6 | −2.1 to −1.7 | −0.3 to 0.5 |
| airfoiled, R_t 1.5 million | 0.4 to 0.7 | 0.1 to 0.8 | 0.5 to 1.1 | 0.7 to 1.2 | −0.5 to 0.2 | 1.5 to 2.3 |

- **Body rows:** 2.0 million is the F-15's low value cut for wobble, and 3.4 million its middle value. "Every speed" is
  the ceiling if the joint always ends the run.
- **If the joint didn't trip it,** 3.4 million would give +1.4% to +10.3%. RM-10's sealed, faired joints let the flow
  by ([6] p. 4), but no source measured a hobby joint behind an ogive's shoulder, where the pressure rises.
- **Fin rows** are changes from what HPR Sim prints now, all on the fin's own chord with the root loss taken off. There
  a fin's turbulent friction is 1.5 to 1.7 times what HPR Sim takes. Laminar fins without that fix would read +0.9% to
  +6.0%. On 54D and 54M the last row is high, since a swept edge separates from Mach 1 to 1.4.
- **On the 20 µm default** the body rows are 1.1 to 1.4 times larger, because the rough law they replace is higher:
  +1.1% to +5.7% at 3.4 million. The smooth rows add to the 3% to 8% a truer finish may be worth
  ([finish](hobby-finish-roughness.md) §5).
- **Left out:** the nose's pressure gradient, the length transition takes, and base drag. A thinner layer likely raises
  base drag ([cylinder base drag](cylinder-base-drag.md)), which would give back part of the body rows.

## What this suggests

- **For M1.14f: cited and sized, not negligible.** Keep fully turbulent as the default. It is right for square and
  rounded fins, for a tube behind a joint that trips and for a nose with a tip joint or a nib. Say that a clean, smooth
  rocket may fly about 0.5% to 4% higher, the unsafe side for a waiver.
- **Reword the friction warning.** It puts a 3.6% saving on Calisto "near the nose", which is a flat plate's 1,700/R.
  **Inference:** on the real shape at Mach 0.3, R_t of 500,000 saves 0.2% to 0.5% of friction on the body. On the fins
  it saves under 1%, once they are on their own chord and if their edges allow a run at all.
- **If it becomes an option,** make R_t an input, stop the body's run at the first joint, give only airfoiled fins a
  run, and settle the fin length first ([#484][i484]).
- **A flight test:** one clean rocket with and without a grit band near the tip. The expected gap, 0.5% to 4%, is near
  the scatter between [repeat flights](repeat-flight-apogee-spread.md) (1.4% to 4.1%), so it needs several pairs.

## Open questions

- Where transition sits on an ogive and tube below Mach 1. [A later note](ogive-cylinder-transition-subsonic.md) finds
  §4's range with no joint trip high: +0.7% to +7.6% at its best estimate.
- Whether motor noise trips a subsonic nose; whether a square fin edge leaves any laminar flow above Mach 1.
- Not reached: Dougherty and Fisher's AIAA 80-0154 ([2] is their later account) and the report behind [12]'s limits.

## Sources

All read 2026-12-15. NASA archive pages are `https://ntrs.nasa.gov/citations/` and the number given; they are marked
for public use and may be cached. [15] is open access; [16], [19], [20] and [22] are cited only.

**[1]** Fisher and Dougherty, NASA TP-1971, 1982: 19820018351. **[2]** Fisher and Dougherty, NASA TM-84902, 1982:
19830006162. **[3]** Boltz, Kenyon and Allen, NACA RM A56G17, 1956: 19930089442. **[4]** Rumsey and Lee, NASA TN D-888,
1961: 19980235513. **[5]** Chauvin and deMoraes, NACA TN 3623, 1956: 19930084365. **[6]** Czarnecki and Marte, NACA RM
L52C24, 1952: 19930087182. **[7]** Schubauer and Skramstad, NACA TR 909, 1948: 19930091976. **[8]** Braslow and Knox,
NACA TN 4363, 1958: 19930085292. **[9]** von Doenhoff and Horton, NACA TR 1349, 1958: 19930092337. **[10]** Braslow,
NACA RM L58A17, 1958: 19930089872. **[11]** Braslow, NASA TN D-3384, 1966: 19660023650. **[12]** Holmes, Obara, Martin
and Domack, "Manufacturing requirements", 1986: 19880014361. **[13]** Frederick and others, NASA/TM-2015-218940, 2015:
20160000701. **[14]** Braslow, NASA TN D-3487, 1966: 19660020887. **[15]** Tenaud, Fraigneau and Daru, *Journal of
Physics: Conference Series* 318, 042059, 2011: <https://doi.org/10.1088/1742-6596/318/4/042059>. **[16]** Samson,
Sarkar and Anand, HEFAT 2012: <https://repository.up.ac.za/bitstream/2263/43001/1/sarkar_experimental_2014.pdf>.
**[17]** Jillie and Hopkins, NASA TN D-1071, 1961: 19980227973. **[18]** Charters, NACA TN 891, 1943: 19930090610.
**[19]** Hampton, NARAM-55 research report, 2013 (NAR members' library). **[20]** Niskanen, master's thesis, 2009:
<https://openrocket.sourceforge.net/thesis.pdf>. **[21]** Holmes, Obara and Yip, NASA TP-2256, 1984: 19840018592.
**[22]** Romblad, dissertation, University of Stuttgart, 2023: <https://elib.uni-stuttgart.de/handle/11682/13775>.
**[23]** Barrowman, master's thesis, 1967: 20010047838.

[i18]: https://github.com/nrdptel/fusionspace-eridanus/issues/18
[i484]: https://github.com/nrdptel/fusionspace-eridanus/issues/484
