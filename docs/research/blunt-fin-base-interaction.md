# How blunt-based fins at a body's base change its base pressure faster than sound

**What this covers.** Sharp-edged fins ending at a body's base raise its base drag faster than sound, about +0.02
in C_X at t/d 0.08 from Mach 2 to 3 ([basic-finner-drag-breakdown](basic-finner-drag-breakdown.md) §4). This note
asks the same, Mach 1.5 to 3.2, for blunt trailing edges (the Basic Finner's wedge, the square edge of most hobby
fins): the change in the body's base pressure, and the fins' own base pressure beside it. It serves
[#1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513) (the Basic Finner's drag gap),
[#1514](https://github.com/nrdptel/fusionspace-eridanus/issues/1514) (square edges' base drag) and
[M1.14d](../decisions-and-roadmap.md#m1-14d). **How far to trust it:** the fins' own base rests on flight data from
one vehicle; the body's base on no supersonic measurement. **Inference** marks this note's reasoning; figures are
read by pixel unless marked. C_X is on π d²/4; C_pb is a base pressure coefficient; on the body's base ΔC_X = −ΔC_pb.

**In short: the fins' own bases are measured and read two-dimensional values; the body's base term is unmeasured.**

- **A fin base beside a body's base reads its two-dimensional value.** The X-15's wedge fins, blunt bases joining
  the fuselage's, matched two-dimensional data in flight (−0.224 against −0.224 at Mach 2.0, −0.124 against −0.120 at
  3.1) and stayed 0.014–0.042 below the fuselage's base (§2). HPR Sim's 0.25/M is about 40% below that at Mach 2.4.
- **The body's base: no fins-on, fins-off test above Mach 1.3.** The one with blunt fin bases is transonic:
  Hart's four square-edged plate fins, t/d 0.018, ending 0.05 d ahead of the base, lowered the body's base drag by
  0.018–0.026 at Mach 1.05–1.10 and 0.038 at 0.8, near the test's error (§1).
- **The arguments point both ways, and none is sized.** Spahr and Dickey's superposition, re-derived, gives the
  Basic Finner −0.05 in C_X, 6–10 times the earlier note's scaling, but the wrong sign for Wilcox's sharp fins above
  Mach 2 (§4). Sedney's leakage argument gives +0.016 at Mach 2.375 if bases share one pressure; the X-15's didn't (§5).
- **No handbook term or published computation separates blunt fins from sharp.** MIL-HDBK-762 and the NSWC
  aeroprediction codes take thickness only; Missile DATCOM lists none; no CFD prints a blunt fin's base (§3).

## 1. The one fins-on, fins-off test: Hart, transonic free flight [H]

- **Model.** An ogive-cylinder 5.00 in across, fineness ratio 11 [H] Fig. 1(b), p. 11. Four fins 0.091 in thick,
  rectangular section with rounded leading edges, so the base is the full thickness; 45° leading-edge sweep, root
  chord 8.38 in, exposed aspect ratio 1.43 [H] p. 3. The trailing edges sit at station 54.82 against the base's
  55.06 [H] Fig. 1(c): t/d 0.018, root chord 1.68 d, edges 0.048 d ahead of the base (**Inference**). Rocket-boosted,
  coasting, no sting; Reynolds number 15–45 × 10⁶ on length [H] p. 2.
- **Result.** "Throughout the present test range the stabilizing fins had the effect of decreasing the base drag"
  [H] p. 5. Fig. 8 [H] p. 16, C_DB on the base area, finless against finned: 0.155 against 0.117 at Mach 0.8
  (−0.038), 0.240 against 0.214 at 1.05 (−0.026), 0.226 against 0.208 at 1.10 (−0.018), ±0.01; the finned curve
  ends near Mach 1.11.
- **Accuracy and reason.** C_pb to ±0.030 at Mach 0.8, ±0.013 at 1.25 [H] p. 5; the finned data are an earlier
  flight of another model [H] p. 3, so the differences sit near the error (**Inference**). Hart puts the low pressures
  just behind each blunt edge, with slow junction air relieving the base's suction [H] p. 5.
- **Not a size for the Basic Finner.** Scaled by fin-base area (0.130 of the body's base here, 0.407 there) it would
  be −0.06 to −0.08 (**Inference**), but no source supports that scaling, and these fins have no compressive faces.

## 2. The fins' own base beside a body's base: the X-15 [X], [G]

- **Geometry.** 10° single-wedge vertical fins [X] Table I; the upper one's mean chord 8.46 ft over mean base 1.55 ft
  gives c/h 5.5 [X] pp. 1, 5 (the Basic Finner's 12.5). Fin, fairing and fuselage bases form one cruciform base [X]
  Fig. 5, p. 19. Full-scale flight, no sting; 6.8–22 × 10⁶ on fin chord; coefficients to ±0.02 [X] p. 6.
- **Two-dimensional values.** Saltzman finds the fin's base in general agreement with two-dimensional data and
  theory, departing above Mach 2.5 [X] pp. 1, 9. Goecke's later fin (eight flights, Mach 1.5–5.0, [G] pp. 5–6),
  brakes closed, against Chapman's two-dimensional c/h = 10 data [G] Fig. 8(b), p. 30, read ±0.005 (Goecke's
  limit error ±0.052 at Mach 1.5, ±0.019 at 3.0 [G] p. 5):

| Mach | 1.5 | 2.0 | 2.5 | 3.0 | 3.1 | 3.5 |
|---|---:|---:|---:|---:|---:|---:|
| X-15 fin, flight | −0.351 | −0.224 | −0.170 | −0.130 | −0.124 | −0.101 |
| two-dimensional, c/h = 10 | −0.319 | −0.224 | | | −0.120 | |

  Pressure across the fin's base was uniform within its error [G] p. 7. Interpolated to Mach 2.375 the fin reads
  about −0.18 (**Inference**), within the 0.16–0.18 that [basic-finner-wedge-drag](basic-finner-wedge-drag.md) §4
  took from two-dimensional tests for the Basic Finner's fin bases, against the rule's 0.105.
- **The fin's base and the fuselage's beside it** (power off, [X] Fig. 6(a), (c), p. 20, ±0.01):

| Mach | 1.80 | 1.99 | 2.17 | 2.32 | 2.47 | 2.58 | 2.69 | 2.82 | 2.97 | 3.15 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| upper fin | −0.251 | −0.246 | −0.205 | −0.191 | −0.178 | −0.181 | −0.178 | −0.153 | −0.151 | −0.139 |
| fuselage | −0.209 | −0.209 | −0.186 | −0.177 | −0.160 | −0.149 | −0.136 | −0.124 | −0.115 | −0.109 |
| difference | −0.042 | −0.037 | −0.019 | −0.014 | −0.018 | −0.032 | −0.042 | −0.029 | −0.036 | −0.030 |

  The two bases do not equalize: the fin's holds 1.08–1.31 times the fuselage's suction (**Inference**).
- **Neighboring bases still talk.** Opening the speed brakes beside the fin lowered its base pressure [X] p. 7,
  "communication" between nearby bases [G] p. 8: −0.032 at Mach 1.5 and 2.0, −0.021 at 2.5, −0.012 at 3.0, 0 at 3.5
  [G] Fig. 8(b). The fuselage's base barely moved [X] p. 7.
- **The fuselage's base (confounded).** Against Love's finless body of revolution (−0.155, −0.124, −0.108, −0.091 at
  Mach 1.832, 2.375, 2.718, 3.147; TN 3819 Fig. 18, p. 47 [14]), the fuselage reads 0.054, 0.047, 0.025 and 0.018
  more suction despite a 6° boattail (**Inference**, interpolated). That fits fin bases pulling the body's base down,
  but the non-round base, eight rocket chambers and wing wakes are not separated, and no fins-off data exist.
- **Others.** A 0.067-scale tunnel model's fin base read 8–15% less drag than flight, put down to its sting [G] p. 8.
  On Hart's body a 6% thick square-based wing, 2.7 d ahead of the base, read −0.34 at Mach 1.5 [MK] Fig. 6, p. 15,
  near two-dimensional values (**Inference**); too far forward to show the interaction.

## 3. Handbook methods and computations

ΔC_X on the Basic Finner (t/c = t/d = 0.08, four fins flush with the base) at Mach 1.832 / 2.375 / 2.718 / 3.147,
from each method (**Inference**; the 1993 row is Wilcox's data scaled to t/d 0.08, which its Eq. 6 fits):

| Method | Fin inputs | Section or edge shape? | ΔC_X |
|---|---|---|---|
| MIL-HDBK-762 Eq. 5-52 [MH] | t/c, fin count, Mach | no | +0.070 / +0.040 / +0.030 / +0.022 |
| NSWC 1981 code, Eq. 46 [A81] | root t/c, edge-to-base distance, α, Mach | no | +0.045 / +0.015 / +0.003 / 0 |
| NSWC 1993 model, Eq. 6 [W] | t/d, x/c, angle, Mach | no | +0.02–0.04 / +0.021 / +0.020 / +0.015 |
| Missile DATCOM, 1998 manual [DC] | none | none | no fin-on-base term |

- **MIL-HDBK-762** [MH] p. 5-56: a base-drag increment (t/c)(0.825 − 0.05 M) n/M² for edges flush with the base,
  from a 1959 compilation, high below about Mach 1.5; it runs 1.7–3.6 times Wilcox's t/c 0.10 data (**Inference**).
- **The 1981 code** [A81] pp. 23–24 uses edge thickness only for the fin's own base (Eq. 45). **The 1993 model** [W],
  fitted to sharp double wedges, leaves planform and section out (p. 16). **Missile DATCOM** [DC] lists no
  fin-on-base term in its fin-body synthesis (Tables 27–34, pp. 97–102).
- **Each method that models the fins' own base gives it a two-dimensional value** (−C_pb 0.177 at Mach 2.375 on
  the 1981 code's Fig. 79; DATCOM's rule not read), 0.02–0.10 below the finless body's; none couples the two.
- **Computations.** ARL's Navier–Stokes solution of the Basic Finner models the 0.08-caliber trailing edges and
  the base's slow flow [A1] p. 8, Fig. 6, but prints only C_X0. On Moran's missile, fins of zero thickness ending
  0.82 d ahead of the base (p. 117) moved base drag by 0.006 or less from Mach 2 to 6 [A2] Table 5 p. 63, Fig. 30
  p. 69. Murawski and Gaitonde's Mach 2 values [A3] are paywalled.

## 4. Spahr and Dickey's superposition, re-derived

**Method** [SD] pp. 6–7: the change in base pressure is the fin's two-dimensional pressure field, carried along Mach
lines from the root section and averaged over a dead-air cylinder one base diameter long. Rebuilt here with
second-order (Busemann) pressures and straight Mach lines (**Inference**). **Check:** for their 10% cruciform it
gives −0.145 at Mach 1.5 and −0.114 at 2.0; their Fig. 6 reads about −0.16 and −0.11 by eye [SD] pp. 23–24.

**Against Wilcox's sharp double wedges** (t/c 0.10, root chord 0.8 d, ridge at mid-chord [W] Fig. 4d, Table 2):

| Mach | 2.0 | 2.5 | 3.0 | 3.5 |
|---|---:|---:|---:|---:|
| superposition, ΔC_pb | −0.016 | +0.004 | +0.021 | +0.018 |
| measured, ΔC_pb | −0.020 | −0.021 | −0.018 | −0.009 |

From Mach 2.5 the compressive front half's field reaches the dead-air region and the method predicts a rise; the
tunnel saw a fall. **Inference:** above Mach 2 the measured effect is not this mechanism, so the method sets no sign.

**The Basic Finner** (2.29° faces, c = 1 d, h = 0.08 d), ΔC_X (**Inference**):

| Mach | faces only | + fin base band h | 2h | 3h | sharp double wedge, same size |
|---|---:|---:|---:|---:|---:|
| 1.832 | −0.053 | −0.013 | +0.027 | +0.067 | +0.052 |
| 2.375 | −0.052 | −0.032 | −0.015 | 0.000 | +0.013 |
| 2.718 | −0.044 | −0.032 | −0.021 | −0.011 | −0.002 |
| 3.147 | −0.035 | −0.027 | −0.019 | −0.013 | −0.016 |

The band, this note's addition, puts the fin's two-dimensional base pressure on Mach lines from a strip h, 2h or 3h
behind its edge, for the corner expansion. The earlier −0.005 to −0.009 scaled a ratio of face pressures; the
integral counts the whole compressive chord, which reaches the dead-air region once β d/2 nears the chord (1.08 d at
Mach 2.375). A square-edged flat fin has only the band: +0.020 to +0.052 at Mach 2.375, t/d 0.08. Spahr and Dickey
called the method's agreement in size generally poor [SD] p. 12; no later source tests it.

## 5. One dead-air region? Sedney's argument against the X-15

Sedney's review [S] p. 16, citing Love, argues that two-dimensional bases sit lower than round ones, so fins near the
base raise base drag as flow leaks from the body's base to the fins'. It offers no data; it needs blunt fin bases
(**Inference**). Fin bases of 0.32 d² at −C_pb 0.252, 0.177, 0.142, 0.114 (the 1981 code's Fig. 79) and a body base
of 0.785 d² at 0.158, 0.121, 0.104, 0.090 (mid-band) sharing one area-weighted pressure would add +0.027, +0.016,
+0.011 and +0.007 to the body's base and take as much off the fins'; anywhere between the two separate values, the
net runs −0.023 to +0.057 at Mach 2.375 (**Inference**). The X-15 (§2) is the only test of sharing: its bases stayed
0.014–0.042 apart and a bigger neighbor moved the fin's by at most 0.03. Partial sharing is unsized.

## 6. What it means (**Inference**)

- **The fins' own bases:** two-dimensional values hold beside a body's base, within the X-15's ±0.02 at Mach 2.0
  and 3.1 and 0.03 more suction at 1.5. For the Basic Finner that supports the 0.065–0.073 in C_X at Mach 2.375 that
  [basic-finner-wedge-drag](basic-finner-wedge-drag.md) §4 put on the fins' bases, against the rule's 0.043.
- **The body's base, blunt fins, Mach 1.5–3.2: sign and size unbounded.** Sharp fins' +0.020 (Wilcox, t/d 0.08) is
  not a bound. The superposition's −0.05 fails Wilcox's check; leakage's up to +0.057 assumes full sharing, which
  flight did not show. This replaces the −0.4 scaling and the band's lower ends in basic-finner-drag-breakdown §4.
- **Square-edged hobby fins:** less base drag measured transonically (Hart, −0.02); more argued above, unmeasured.

## What this suggests

1. **#1514's evidence is in.** It asked for a measured base pressure behind a finite fin's blunt trailing edge on a
   body, faster than sound; the X-15's fins give one, two-dimensional within 0.035 from Mach 1.5 to 3.1. A square
   edge's base term could follow two-dimensional data, not 0.25/M: about +0.01 in C_D0 at Mach 2 on a rocket whose
   edges are 10% of its reference area (#1514's own sizing), and lower apogee predictions faster than sound.
2. **#1513:** carry the blunt-fin body-base term as unbounded, not as −0.001 at the low end; keep any fin-on-base
   term from Wilcox's data for sharp trailing edges only.
3. **A computation would settle the body's share:** a Reynolds-averaged solution of the Basic Finner, like ARL's, with
   the body's base and the fins' bases integrated apart, and once more with the fins ending sharp.

## Open questions

- Whether blunt fins at the base raise or lower a round body's base pressure from Mach 1.5 to 3.2; no test found.
- Whether the X-15's c/h 5.5 result carries to thinner fins and to fins on a body without a boattail.
- Not reached: Heyser, Maurer and Oberdorffer, AGARD-CP-10, 1966 [W] ref. 14; Kurzweg, NOL Memo 10113 (1950);
  Saltzman's X-15 base pressures to Mach 6 (NASA TN D-2420, 1964); Murawski and Gaitonde's values; ISL's Mach 2
  finned afterbodies (paywalled). Read, not usable: sources 15–16 (sharp fins), ARL-RP-35, NSWCDD/TR-99/116.

## Sources (read 2026-12-10; printed pages; NACA, NASA and US DoD reports are public domain)

1. **[H]** R. G. Hart, *Effects of Stabilizing Fins and a Rear-Support Sting on the Base Pressures of a Body of
   Revolution in Free Flight …*, NACA RM L52E06, 1952. <https://ntrs.nasa.gov/citations/19930087048>
2. **[X]** E. J. Saltzman, *Preliminary Base Pressures Obtained from the X-15 Airplane at Mach Numbers from 1.1 to
   3.2*, NASA TN D-1056, 1961. <https://ntrs.nasa.gov/citations/19980227195>
3. **[G]** S. A. Goecke, *Comparison of Wind-Tunnel and Flight-Measured Base Pressures from the Sharp-Leading-Edge
   Upper Vertical Fin of the X-15 Airplane …*, NASA TN D-6348, 1971. <https://ntrs.nasa.gov/citations/19710014446>
4. **[MK]** J. D. Morrow, E. Katz, NACA TN 3548, 1955. <https://ntrs.nasa.gov/citations/19930084307>
5. **[S]** R. Sedney, *Review of Base Drag*, BRL Report 1337, 1966. <https://archive.org/details/DTIC_AD0808767>
6. **[SD]** J. R. Spahr, R. R. Dickey, NACA TN 2360, 1951. <https://ntrs.nasa.gov/citations/19930083086>
7. **[W]** F. G. Moore, T. Hymer, F. J. Wilcox Jr., NSWCDD/TR-92/509, 1992. <https://archive.org/details/DTIC_ADA258753>
8. **[A81]** L. A. Mason et al., NSWC TR 81-156, 1981. <https://archive.org/details/DTIC_ADA109180>
9. **[MH]** MIL-HDBK-762(MI), 1990, pp. 5-55, 5-56.
   <https://archive.org/details/MILHDBK762DesignOfAerodynamicallyStabilizedFreeRockets>
10. **[DC]** W. B. Blake, *Missile DATCOM User's Manual, 1997 Fortran 90 Revision*, AFRL-VA-WP-TR-1998-3009, 1998.
    <https://archive.org/details/DTIC_ADA344707>
11. **[A1]** V. A. Bhagwandin, J. Sahu, ARL-TR-6725, 2013. <https://archive.org/details/DTIC_ADA592550>
12. **[A2]** K. J. Moran, AFIT/DS/AA/94-3, 1994. <https://archive.org/details/DTIC_ADA280631>
13. **[A3]** S. A. Murawski, D. V. Gaitonde, AIAA 2025-1259 (abstract), <https://doi.org/10.2514/6.2025-1259>.
14. E. S. Love, NACA TN 3819, 1957. <https://ntrs.nasa.gov/citations/19930084517>
15. E. S. Love, R. M. O'Donnell, NACA RM L52J21a, 1952. <https://ntrs.nasa.gov/citations/19930087533>
16. E. Katz, W. E. Stoney Jr., NACA RM L51F29, 1951. <https://ntrs.nasa.gov/citations/19930086750>
