# Did the Basic Finner's fins run laminar in DREV's range?

**What this covers.** [basic-finner-range-transition](basic-finner-range-transition.md) §5 found that laminar fins
would take 0.023 to 0.028 off the Basic Finner's friction, a quarter to a third of its 0.072–0.100 drag gap from Mach
1.832 to 3.147 ([#1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513)), and could not say whether they
were. This note gathers what tunnels and free flight measured on thin unswept fins and plates at Mach 1.5 to 3.9 and
chord Reynolds numbers of 1 to 3.5 million, what the body's turbulent layer does at a fin's root, and what DREV's
slightly blunt edges do. **How far to trust it:** no measurement on DREV's models or any range model's fins was found;
the best match is a tunnel test of thin fins on a body, and the free-flight data are on hollow tubes. All applied to
DREV's fins is **Inference**. C_X is on π d²/4; Re_c is the fin's chord Reynolds number in the free stream.

**In short: probably laminar over most of each fin, so most of the parent's 0.023–0.028 is real.**

- **Thin fins on a body stayed laminar to the trailing edge** in an Ames tunnel at Mach 1.5 to 3.1 and Re_c of 1.7 to
  2.2 million, except strips at the root and tip; trips were needed to make them turbulent (§1). DREV's Re_c is 1.23,
  1.59, 1.80 and 2.10 million; free-flight tubes, most of them threaded, began transition near those values (§1).
- **The root costs about an eighth of each fin.** Turbulence spreads from a turbulent wall at 9.5° at low speed and
  about 5° to 6° at Mach 2 to 3; the photographed root strip at Mach 1.5 was about 0.05 to 0.10 chord wide (§4).
- **The 0.004-chord edge helps or is neutral.** Moeckel's shock-layer effect could raise transition Reynolds numbers
  1.2 times at Mach 1.832 and 2.1 at 3.147. At Mach 2.0 larger round edges reversed it, but not below DREV's Re_c (§3).
- **Best estimate (Inference): 87% of the fins laminar, 33% to 92% across the evidence,** worth 0.024, 0.022, 0.021
  and 0.020 at Mach 1.832, 2.375, 2.718 and 3.147 (0.008 to 0.026). Laminar or not, the fins' base pressure moves by
  0.004 or less in C_X (§6). A nicked edge would undo all of it, at odds no source bounds.

## 1. What tunnels and free flight measured on fins and plates

| Source | Model | Mach | Re_c or R_T, million | Method | Finding |
|---|---|---:|---:|---|---|
| Chapman and others [1] | 5–10% wedge and double-wedge fins on a body | 1.5–3.1 | 1.7–2.2 | china clay | laminar |
| Jillie and Hopkins [2] | ground plates, 0.0005–0.040 in edges | 2.0–4.0 | 1.5–5.4 | sublimation | R_T, below |
| James [3] | hollow tubes, most threaded, edges 0.0003–0.0004 in | 2.7–3.1 | 1.3–9.8 | shadowgraph | free flight |

- **Fins on a body (tunnel) [1].** Ames tested blunt-trailing-edge fins of 3 in chord on a 0.75 in ogive-cylinder body,
  wedges of 5%, 7.5% and 10% thickness, whose boattail angles (−1.43° to −2.87°) bracket DREV's −2.29° (Table I, p.
  23), and double wedges. Smooth, they showed laminar flow "except in regions near the wing tip, and in the region near
  the wing-support juncture", and needed trips to go turbulent (p. 6). The photographs show the 10% wedge at Mach 1.5
  and Re_c 1.7 million, and double wedges at Mach 3.1 and 2.2 million (Fig. 3, pp. 28–29); from them, base pressures
  at Mach 3.1 and 2.0 million, the 10% wedge's among them, were taken as laminar to the trailing edge (p. 10, Fig. 13).
  At Mach 2.0 smooth fins read like tripped ones at 3.5 million, so transition then sat on the fin (pp. 8–9). A 10%
  double wedge was laminar near 1.9 million in the quieter tunnel and turbulent there in the other (App. B; Fig. 31).
- **Plates at DREV's unit Reynolds number (tunnel) [2].** Steel plates ground to 5 to 25 µin, semicircular edges, 15
  million per foot (49 million per m), naphthalene sublimation (pp. 1, 4–5). Read by pixel from Fig. 3 (p. 21): at
  Mach 2.0, 1.7, 2.3, 1.6 and 1.5 million for edge radii of 0.0005, 0.0025, 0.020 and 0.040 in; at 2.5, 1.8 and about
  2.5 for the rest; at 3.0, 2.0, 3.0 and 3.4 to 3.5. The models vibrated considerably at Mach 2.0 (p. 6).
- **Tubes in free flight [3].** Ames fired sharp-edged hollow tubes, 0.75 in by 9 in, fin-stabilized, through still
  air at Mach 2.8 to 4.1, at about 3 million per inch (118 million per m), walls at air temperature (pp. 3–4, 6–7). Most
  carried a screw thread 100 to 2,100 µin deep, varied at random in Fig. 14, and a thread of the right height lengthened
  the run past a smooth tube's (pp. 1, 4, 11). Counted by pixel on Fig. 14 (p. 41), six flights at edge Mach 2.71 to
  3.11 began transition at 1.3 to 3.0 million and ended it at 3.0 to 9.8 million. The straight tube's mid-transition
  point near Mach 3.1, under a 500 µin thread, read 2.9 and 4.0 million (Fig. 15(c), p. 42); every straight tube had a
  leading-edge separation bubble, believed to cut its laminar run (p. 19). R_T grew with unit Reynolds number to the
  power 0.40 on average (p. 14).

**What these say for DREV's fins (Inference).** Scaled to DREV's unit Reynolds numbers by that 0.40 power, the tunnel
plates' R_T for edges like DREV's (0.0025 to 0.020 in) is 1.5–2.1, 2.3–2.6, 2.9–3.3 and 3.4–4.0 million at Mach
1.832, 2.375, 2.718 and 3.147, interpolating in Mach and using the Mach 2.0 and 3.0 data at the ends: 1.2 to 1.9 times
each Re_c. The free-flight onsets scale to 1.0–2.3 and 1.0–2.4 million at Mach 2.718 and 3.147, around Re_c, but on
threaded tubes, the straight ones with an edge bubble. No range or flight data on fins below Mach 2.7 were found.

## 2. How tunnels and walls bias these numbers

- **Tunnel noise lowers R_T.** On the AEDC transition cone, flight's end of transition agreed with the quieter tunnels'
  up to boundary-layer edge Mach 1.2 and ran 25% to 30% above it at 1.6 [4 Summary]; Potter's range work says tunnel
  R_t rarely transfers ([basic-finner-range-transition](basic-finner-range-transition.md) §1). Both tunnel sets above
  are conventional, so free flight should do at least as well. The sign: more laminar fin.
- **But not by much here (Inference).** Scaled to 49 million per m, James's free-flight onsets at Mach 2.7 to 3.1 are
  0.9 to 2.1 million, against 2.0 for Jillie and Hopkins's sharpest plate at Mach 3.0, whose Mach trend they found
  "about the same" as James's (p. 6). This note uses the tunnel values as they are, not raised for quiet air.
- **Cold walls.** DREV's gun-fired walls stay near air temperature, as James's did (T_w/T∞ = 1.0 [3 p. 7]); tunnel
  models sit near recovery temperature. Cooling damps supersonic instability; James credits it with part of R_T's rise
  with Mach, without saying how much (p. 15). It makes fins more laminar (**Inference**), by an amount no data bound.

## 3. What a slightly blunt edge does

DREV's 30 mm models draw edges of R 0.004 d, about 0.12 mm ([basic-finner-edge-radius](basic-finner-edge-radius.md)).
Its Reynolds number on the 0.24 mm thickness is 9,800, 12,700, 14,400 and 16,800 at the four Mach (**Inference**).

- **Mechanism.** A blunt edge's bow shock leaves a layer of slower, hotter air of lower unit Reynolds number, and the
  fin's boundary layer grows inside it; Moeckel took transition's local Reynolds number as unchanged, so the distance
  grows by the unit-Reynolds ratio [2 App. A]. Computed by that appendix's method (normal shock, re-expansion to
  free-stream pressure), the most it can give is 1.18, 1.48, 1.72 and 2.09 times at Mach 1.832, 2.375, 2.718 and
  3.147 (**Inference**). Sign: delays transition. At Mach 1.8 it is small.
- **Measured.** On a hollow cylinder at Mach 3.1, transition moved aft as edge thickness grew from 0.0002 to about
  0.008 in, then held at about 2.1 times the sharp edge's distance up to 0.024 in, close to Moeckel's value [5 p. 10].
  Jillie and Hopkins's blunter edges doubled R_T from Mach 2.5 to 4.0, as predicted (p. 1); between their sharpest and
  0.020 in edges the gain was about 1.4 times at Mach 2.5 and 1.7 at 3.0 (Fig. 3, by pixel).
- **Reversal.** At Mach 3.1, flat (square) edges turned adverse above an edge Reynolds number of 20,000 to 50,000;
  round ones never did, up to 0.25 in [5 pp. 1, 11]. At Mach 2.0 the 0.020 and 0.040 in round edges (25,000 and 50,000
  on radius) read 1.6 and 1.5 million, below even the sharpest plate [2 Fig. 3], as Monta and others reported at Mach
  2.01 (quoted in [2 p. 6]; not read). DREV's edge, at 4,900 to 8,400 on radius, lies between 0.0025 and 0.020 in;
  scaled to its air at Mach 1.832, even 1.5 million is 1.4, above its Re_c of 1.23 (all three **Inference**).
- **For DREV (Inference).** Near neutral at Mach 1.832 (1.18 at most), favorable above. DREV's edge Reynolds numbers
  on thickness pass the 830 to 5,300 at which the cylinder's plateau began at Mach 3.1, so the full effect is plausible
  there; at lower Mach no test says. A sabot-dented edge would act as a trip; nothing bounds how often.

## 4. Turbulence from the body at the fin's root

The body's layer is turbulent at the fins, since the parent puts transition 3.4 to 4.4 calibers from the tip and the
fins' leading edges sit 9 calibers back. A reference-temperature estimate puts it 2.4 to 4.0 mm thick there, 0.08 to
0.13 d (**Inference**). Where the fin meets it, two things turn the fin's own layer turbulent: the fin's root lies
inside that layer, and turbulence spreads sideways from it as the flow moves aft.

| Source | Setting | Mach | Spreading half-angle |
|---|---|---:|---:|
| Charters [6] | turbulent tunnel walls into a laminar plate | low speed | 9½° (p. 10) |
| Fischer, via [11] | compiled wedges, bursts, contamination | about 3 | about 5° |
| Buttsworth's fit to Fischer [9] | same | 1.832–3.147 | 6.3°, 5.6°, 5.1°, 4.7° |
| James [10] | single bursts in free flight, shadowgraphs | 3.5–3.9 | 3.0° to 12.7° |
| Chapman and others [1] | root strip on a fin, china clay, by eye | 1.5 | about 3° to 4° |

- **Charters** found the turbulent region a V whose mouth sat at the plate's leading edge where it met the walls,
  spreading at a constant rate whatever started it (pp. 1, 4, 10). Fischer's compilation finds the lateral angle
  falling sharply with Mach up to about 6, from 9 to 11° in incompressible flow to 2 to 4° at hypersonic Mach [7; 8
  PDF p. 6], and about 5° near edge Mach 3, though the Shuttle team used 7.5° to match its flights [11 p. 5].
  Fischer's paper itself was not read; the fit [9 §6.1] is a third party's.
- **Free-flight bursts at Mach 3.9 spread faster:** 11° to 12.5° on one burst on a straight tube with walls at air
  temperature, against 5° from a continuous source at Mach 5.8 that James quotes [10 pp. 11, 13]; on a pencil model
  3.0° to 6.1° (p. 14). A burst is not a root, so these widen the range only.
- **On Ames's fins** [1 Fig. 3(a)] the root strip measures by eye about 0.05 chord at the leading edge and 0.10 at the
  trailing edge, perspective corrected by the fin's own proportions (±50%). Its nose sat 5.5 diameters ahead of the fin
  at a third to a half of DREV's unit Reynolds number, so its layer was likely thinner (**Inference**).
- **The fin's own shock (Inference).** The shortest way to the next fin runs around the body, π d/4 = 0.79 d; the
  shock off a 2.29° face spreads at most 0.70 d in a chord (35.1° at Mach 1.832), so it misses within the chord. Ames
  saw a disturbed region where the body's bow wave met a fin at Mach 3.1 [1 p. 6]; DREV's nose shock passes the fins at
  3 d or more from the axis, twice their tip's radius.

**Root share (Inference).** A strip of 0.05 to 0.13 d plus a wedge of 0.5 tan α of a square fin's face (3.0° to 9.5°:
0.03 to 0.08) gives 0.08 to 0.21 of each fin; the central case is 0.08 plus Fischer's 4.7° to 6.3°, about 0.13.

## 5. Laminar share and the friction it is worth (Inference)

The central case keeps each fin laminar to its trailing edge outside the root share, as Ames's fins were (§1). The low
case starts transition at the lowest free-flight onset scaled to DREV's air, 0.83, 0.92, 0.97 and 1.03 million, takes
all flow past it as turbulent and uses the largest root share. Its partly laminar fin saves 0.61, 0.51, 0.47 and 0.42
of a fully laminar one, by a flat-plate momentum-thickness sum with a turbulent virtual origin. The high case is the
smallest root share. Friction is the parent's fins-turbulent less fins-laminar (§4 there) times the share.

| Mach | Re_c, million | Tunnel R_T, like edges, million | Edge gain at most | Laminar share | Saved, of C_X |
|---:|---:|---:|---:|---:|---:|
| 1.832 | 1.23 | 1.5–2.1 | 1.18 | 0.87 (0.48–0.92) | 0.024 (0.014–0.026) |
| 2.375 | 1.59 | 2.3–2.6 | 1.48 | 0.87 (0.40–0.92) | 0.022 (0.010–0.023) |
| 2.718 | 1.80 | 2.9–3.3 | 1.72 | 0.87 (0.37–0.92) | 0.021 (0.009–0.022) |
| 3.147 | 2.10 | 3.4–4.0 | 2.09 | 0.87 (0.33–0.92) | 0.020 (0.008–0.021) |

- **What it moves.** In the parent's §5 the share left for the fins' edges and any fin-on-base term becomes 0.093–0.111,
  0.090–0.104, 0.081–0.093 and 0.059–0.069, near its "fins laminar" column. After DREV's nominal edges (0.044, 0.046,
  0.047, 0.048), 0.049–0.067, 0.044–0.058, 0.034–0.046 and 0.011–0.021 stay open; across the range, −0.001 to 0.069.
- **What would end it sooner,** each unbounded: yaw up to 1.9° rms and 2° or 4° of cant put the fins at small
  incidence; a sabot nick or grit trips a wedge from that point, as particles did on Ames's fins [1 p. 6]; DREV gives
  no finish. The low case assumes the worst free-flight onset at every Mach, so it is not a bound.

## 6. The fins' blunt bases (Inference)

Ames's summary curves give base pressure for laminar flow against c/[h Re^½] and for turbulent flow against
c/[h Re^⅕] [1 Fig. 28, p. 50]. DREV's fins, h/c = 0.08, sit at 0.0113 to 0.0086 and 0.76 to 0.68. Read by pixel, the
laminar p_b/p∞ is about 0.40, 0.32, 0.29 and 0.25 at Mach 1.832, 2.375, 2.718 and 3.147, interpolating Mach 1.5, 2.0
and 3.1; turbulent about 0.42, 0.32, 0.26 and 0.20. On four bases of 0.41 of the reference area, laminar fins change
C_X by +0.004, 0.000, −0.002 and −0.003, inside the reading error of ±0.03 in p_b/p∞; a second reading gave about
−0.001 at each. At Mach 2.375 and 2.718 DREV's 0.0099 and 0.0093 lie at or below where the Mach 2.0 curve begins,
0.0100, so those two are extrapolated. DREV's fin bases join the body's base; Ames's isolated trailing edges did not.

## What the project can use

- **Cite, and cache under refs/:** [1] to [6] and [10] are US government works; NTRS marks [11], an AIAA paper with
  industry co-authors, public use permitted; [8] is a DOE public-access copy and [9] is CC BY 4.0. All are cached under
  `refs/research/`, in this note's or the earlier notes' folders. Fischer [7] is AIAA's, not read.
- **For #1513 (a suggestion):** carry fin friction as laminar in the central case, about −0.020 to −0.024 from the
  parent's turbulent-fin value, with the band 0.008 to 0.026. Expected effect: the remainder #1513 must explain after
  nominal edges grows by about 0.02 below Mach 2.8, which strengthens the parent's open fin-on-base or edge question.
- **For the accuracy page's Basic Finner drag row:** state that the comparison assumes laminar fins outside a root
  strip, on tunnel and free-flight evidence, with no measurement on these models.
- **The measurement that would settle it:** range shots of the same model with and without a trip strip on the fins,
  at Mach 1.8 and 3.1; the difference should read near 0.02 in C_X, so each group needs several shots. Next best:
  sublimation or infrared on a Basic Finner in a tunnel at DREV's unit Reynolds numbers with the body tripped, which
  would also measure the root strip directly.

## Open questions

- Whether DREV's sabot touched the fins' edges, and their finish; DREV-TM-9703 gives neither (parent §2).
- No supersonic measurement of turbulence spreading from a body into an unswept fin was found; Fischer's 1972 data
  were reached only through [7] (abstract), [8], [9] and [11]. Whether the fin's shock, crossing the body's layer at
  the root, widens the root strip was not studied. Monta and others' NASA TN D-717 (bluntness on a cone and a hollow
  cylinder at Mach 1.41 and 2.01) has an NTRS record, 20040008089, with no download (checked 2026-12-17).
- How much faster a fin's transition comes at 2° of incidence, in quiet air. No data found.
- How a laminar fin's base interacts with the body's turbulent base flow at a shared base plane.

## Sources (read 2026-12-17; printed pages unless "PDF")

1. D. R. Chapman, W. R. Wimbrow, R. H. Kester, NACA TN 2611, 1952. <https://ntrs.nasa.gov/citations/19930083368>
2. D. W. Jillie, E. J. Hopkins, NASA TN D-1071, 1961. <https://ntrs.nasa.gov/citations/19980227973>
3. C. S. James, NASA Memo 1-20-59A, 1959. <https://ntrs.nasa.gov/citations/19980228370>
4. D. F. Fisher, N. S. Dougherty Jr., NASA TM-84902, 1982. <https://ntrs.nasa.gov/citations/19830006162>
5. P. F. Brinich, N. Sands, NACA TN 3979, 1957. <https://ntrs.nasa.gov/citations/19930084728>
6. A. C. Charters Jr., NACA TN 891, 1943. <https://ntrs.nasa.gov/citations/19930090610>
7. M. C. Fischer, AIAA J. 10(7), 957–959, 1972; record and abstract only. <https://ntrs.nasa.gov/citations/19720051583>
8. K. M. Casper, S. J. Beresh, S. P. Schneider, SAND2013-7947J, a J. Fluid Mech. manuscript.
   <https://www.osti.gov/pages/biblio/1111311>
9. D. Buttsworth, T. Buttsworth, arXiv:2412.01362, 2024. <https://arxiv.org/abs/2412.01362>
10. C. S. James, NACA TN 4235, 1958. <https://ntrs.nasa.gov/citations/19930085190>
11. C. B. McGinley, S. A. Berry and others, AIAA Paper 2006-2921. <https://ntrs.nasa.gov/citations/20060020708>
