# The pitch-damping notch of finned bodies near Mach 1

The measured pitch damping (C_mq + C_mα̇) of the Basic Finner (BF), a standard finned test body, grows to Mach
0.9–0.95, falls between 0.97 and 1.08 and peaks again by about 1.16; the Air Force Finner's (AFF) peaks at Mach 1.05
and falls 27% to 28% by 1.15 ([earlier note, §5](finner-pitch-damping-subsonic.md)). HPR Sim's damping follows its
fins' normal-force slope, which rises in a straight line to their M_s, where supersonic linear theory starts. This
note asks what causes the notch, how deep it is, and whether a join moved to the slope's measured peak
([#619, where that peak sits](https://github.com/nrdptel/fusionspace-eridanus/issues/619)) would carry it. It feeds
the BF damping row of the [accuracy page](../accuracy.md), +25.4% at Mach 1.077 on the side that flatters, and
[M1.14c, the band near Mach 1](../decisions-and-roadmap.md#m1-14c).

**In short: the damping does not follow the normal-force slope through the notch, and no source measures the notch's
cause on a finned body. Moving HPR Sim's join to the measured slope peak raises its BF damping 2% to 9%, takes the
Mach 1.077 row from +25.4% to +33.7% or +36.5%, further on the side that flatters, and leaves the notch.**

- **Damping per unit of slope moves 18% to 53% through the band** where one range or one code gives both, while the
  slope moves 1% to 21%; DRDC's doubles below Mach 0.93, then holds within 7%. The notch falls where the BF's slope
  still rises 8% to 10%. NSWC's eq. (114), which scales damping by the slope, reads up to 53% high in the notch.
- **The likeliest cause is a lag in the fins' shock-borne lift,** which takes damping away as it adds static
  stability. The one such lag found measured, about 1.3 chords on a thick 2-D airfoil, would take about 35% off the
  BF's fin damping (**Inference**): an order of magnitude, not a bound.
- **Within one campaign the notch is none to 16% deep; between campaigns the BF's fall reaches 22% to 37%.** ISL's
  wire set dips 11%, bottoming at Mach 0.99; Eglin's AFF instead falls 28% past its peak.
- **Below the notch the gap is the slope's level, not the join's place.** HPR Sim's slope reads 20% to 41% low on the
  two bodies. Fed the measured slopes, its damping sum fits the BF's sets within −3% to +8% at Mach 0.90 to 0.97, but
  reads 49% to 76% above DREV's fits at 1.06 to 1.12. On the AFF a moved join takes the mean error over 13 points from
  −40.4% to −29.8% (−25.5% with the peak at Mach 1.05); Eglin's 27% fall stays.

Confidence: high on tables and arithmetic, medium on plot readings (±0.3 per radian in slope, ±4 in damping), low on
the cause's size and on which BF set holds near Mach 1.08 ([split note](basic-finner-damping-split-near-mach-1.md)).
Values: per radian of qd/(2V), about each set's moment point. Errors: HPR Sim over measured, less 1; + is more damping.

## 1. Why damping can fall while the slope rises

A load that reaches the body a time Δt after the motion that causes it acts as ΔC_m(t) = ΔC_mα α(t − Δt), so it
changes static and dynamic stability in opposite directions [1, p. 7-5; 2, p. 3-2; 3, p. 3-31]. Per radian of
qd/(2V) its damping term is ΔC_mα̇ = −ΔC_mα · 2VΔt/d (this note's conversion). Against the fins' own damping,
−2 C_Nα,f ℓ²/d², the loss is a share s·VΔt/ℓ, with s the lagged share of the fins' lift and ℓ their arm from the
center of gravity (**Inference**, worked here). The lag grows near Mach 1: on a 2-D airfoil the shock trails the
motion by a pressure wave's travel time from the trailing edge to the shock, ∫dx/((1 − M_loc)a_loc), unbounded as
the local Mach number nears 1 [4, §10.4, eq. (10.2), pp. 79–80].

- **Its one measured size.** A 16.5%-thick airfoil pitching at Mach 0.7 and k = ωb/V = 0.192 (b, the half chord)
  lags its lift 2° to 7° in slightly supercritical flow and 33° to 35° with a well-developed shock [4, Table 5,
  p. 85]: an extra 29° on average (26° to 33° by row), about 1.3 chords. The BF's fins sit about 3.8 chords behind
  5.5 d, so the rule takes about 35% off their damping, the AFF's (mean chord 1.04 d, ℓ ≈ 4.4 d) 31% (**Inference**,
  s = 1). Once the fins' flow is supersonic the lag collapses and the damping recovers as the slope peaks.
- **Frequency and amplitude.** With VΔt ≈ 1.3 d, ωΔt is about 0.01 in the ranges (k = ωd/(2V) ≈ 0.004) and 0.5 at
  k = 0.2, and a first-order lag shrinks the change by 1/(1 + (ωΔt)²), at most about 20% (**Inference**). The
  airfoil's lift holds its size within 8% and phase within 2° from 0.55° to 0.83° [4, Table 5]. No finned model was
  measured at two k in the notch [7, Figs. 12–13; 15].

## 2. The other candidate causes

- **Shock-induced separation and the base flow: either sign, unbounded.** On a cone-cylinder the shock behind the
  shoulder separates the boundary layer at high subsonic speeds; Ericsson finds a common, linear, "moderately
  undamping" effect and a rare, far larger one, sized only for a booster's elastic modes [3, p. v; §5, p. 5-1]. On the
  MK82 bomb he credits fin shocks that separate the boattail's flow with damping about 30% above inviscid theory near
  Mach 1 [1, p. 7-3; Fig. 9, p. 7-14].
- **Fin–body interference: unbounded.** Flow from the BF's shoulder at 2.8 d reaches the fins 6.7 d later; a change
  of 1 per radian in the fins' moment slope, lagged that far, moves the damping about 13 per radian, 3% (**Inference**).
- **The body itself: not transonic.** A finless ogive-cylinder swings between −320 and +190 per radian at ωd/V of
  0.002 to 0.004, at Mach 0.6 to 1.2 alike, from intermittent separation and reattachment [5, Fig. 4, p. 11; p. 6].
- **Hobby fins:** flat plates with square edges at aspect ratio 1 to 2 add blunt-edge separation and a trailing-edge
  base flow, unmeasured near Mach 1. The BF's sharp wedges end in a 0.08 d base ([data](finner-reference-data.md));
  the AFF's fins, 0.0478 d thick [6, Fig. 7] and swept 53°, show no notch below Mach 1.05. Fins 3 to 6 chords behind
  the center of gravity are as exposed as the BF's (**Inference**).

## 3. How deep the notch measures

Depth is the fall from the last value before the drop. Plot readings are this note's (**Inference**, about ±3% of full
scale); "earlier" is the [earlier note's](finner-pitch-damping-subsonic.md) §3–4.

| Body | How; k | Damping, per rad, at Mach | Depth | Source |
|---|---|---|--:|---|
| BF | wires; about 0.005–0.011 | −370 at 0.90, −364 at 0.96, −329 at 0.99, −384 at 1.05 | 11% | [7, Fig. 11] |
| BF | ISL's computation; 0.2, 0.25° | −382 at 0.90, −341 at 1.025, −365 at 1.08 | 11% | [7, Fig. 11] |
| BF | across sets | −449 at 0.95, −510 at 0.97; −322 to −350 at 1.06–1.08 | 22–37% | earlier |
| AFF | Eglin's range | −431 at 1.05, −312 at 1.15; no notch below 1.05 | 28% | [8, Fig. 18] |
| Finned projectile | tunnel, 0° roll; 0.003–0.012 | −69, −57, −66 at 0.7, 0.9, 1.1 | 16% | [9, Fig. 20(a)] |
| Spun finner | tunnel; ωd/V 0.005–0.015 | −59 to −73, big fins −78 to −88; Mach 0.6–1.2 by 0.2 | none | [5, Figs 5–6] |

- **The wire set's dip is 3 to 4 combined errors deep,** 35 per radian against bars of about ±9 a point, at one
  center of gravity; per unit of slope, which rises 8% to 10% from Mach 0.92 to 1.07
  ([transonic-normal-force.md](transonic-normal-force.md)), it falls about 15% by 0.99 (**Inference**).
- **The projectile's fins** are swept flat plates 0.64 cm thick on 6.1 cm chords [9, Fig. 2(b)]; at 45° roll its
  damping falls steadily instead. A body with a tail alone dips about 6% near Mach 0.9 to 1.0 [10, Fig. 5]; with a
  wing ahead it swings widely, from the wing's own damping and its downwash changes [10, Fig. 6; p. 11]. BRL's round
  at Mach 0.975 flew undamped, ±135% [16, Table III].

## 4. The damping against the slope within one set

Q is HPR Sim's own sum −2 Σ C_Nα,i ℓ_i²/d² fed the set's measured statics: the nose's slope of 2 at its slender-body
center of pressure, the rest where it gives the measured C_mα (**Inference**, `tracking.py`). It is the best a fix to
the static slope can do. ARL's cells give planar pitching, then lunar coning.

| Set (moment point) | Mach | C_mq + C_mα̇ | C_Nα | Damping/C_Nα | Measured/Q |
|---|--:|--:|--:|--:|--:|
| DREV's range, BF, multiple fits (5.5 d) | 1.077, 1.293 | −322.4, −487.4 | 18.47, 18.27 | −17.5, −26.7 | 0.66, 1.04 |
| ARL's computation, BF (5.5 d) | 0.766 | −480; −450 | 15.7 | −30.5; −28.6 | 1.18; 1.10 |
| same | 0.934 | −494; −463 | 17.3 | −28.6; −26.8 | 1.05; 0.99 |
| same | 1.077 | −478; −319 | 19.0 | −25.1; −16.8 | 0.92; 0.61 |
| Eglin's range, AFF (4.8 d) | 0.8, 1.05, 1.15 | −243, −431, −314 | 8.2, 8.7, 9.7 | −30, −50, −33 | 1.34, 2.07, 1.63 |
| ARL's computation, AFF (4.8 d) | 0.9 | −355; −397 | 6.83 | −52.0; −58.2 | 1.67; 1.87 |
| same | 1.1 | −331; −245 | 7.88 | −42.1; −31.1 | 1.34; 0.99 |

DREV [11, Table IX, PDF p. 48]; ARL's damping [8, Tables A-1, A-2, PDF p. 48]; slopes and Eglin's damping read
off [8, Figs. 5, 18] (**Inference**; the same reading of Fig. 16 matches Table A-1 within 4).

- **No set's ratio holds flat across the band.** DREV's grows 53% as its slope moves −1%; ARL's BF ratio falls 18%
  (planar) or 41% (coning) as its slope grows 21%; Eglin's falls 35% from Mach 1.05 to 1.15. DRDC's fits, as ratios
  [12, 13]: on the BF the ratio doubles from Mach 0.766 to 0.934, then holds within 7% to 1.105; on the AFF it grows
  44% from 0.910 to 0.992, then falls 20% to 1.142.
- **The notch shows as measured/Q dipping and recovering:** DREV's fits 0.66 to 0.74 at Mach 1.06 to 1.08, 0.81 at
  1.254, 0.99 to 1.04 at 1.29 to 1.33 [11, Tables VIII–IX]; ARL's coning 0.61 at 1.077, 0.92 at 1.293. On the AFF
  measured/Q runs 1.0 to 2.1 (ARL's coning 0.99 at 1.1, DRDC's 1.00 to 1.12): its body carries much of the lift, so
  Q is near a floor there (**Inference**).
- **ARL's planar pitching has no Mach point between 0.934 and 1.077,** so it can't show the notch [8, Fig. 16]. Coning's
  31% notch there rests on a separately computed Magnus term: without it, coning peaks, about −850 at 1.105 [8, Fig.
  13, p. 23]; it reads −319 at a 0.5° coning angle and about −419 at 1.0° [8, Table A-1; Fig. 13]. From Mach 0.95
  each coning value in Table A-2 sits a row above the Mach Fig. 18 plots it at; this note takes Fig. 18's.
- **NSWC's eq. (114)** scales the fins' damping from Mach 0.8 to 1.2 by C_Nα(M)/C_Nα(M_ref) [14, PDF p. 61]: no
  notch unless the slope dips, and neither body's does. Fed each set's anchors (**Inference**, `eq114.py`), it reads
  +53% at Mach 1.077 against DREV and ARL's coning, within 7% of ARL's planar pitching, 35% to 48% low on Eglin's rise.

## 5. HPR Sim with its join moved

`moved_join.py` re-computes `FinAero::loading_at` and `AeroModel::pitch_damping_of` (`crates/hpr-aero`) as the
earlier note did: slope and center of pressure join linearly from Mach 0.8 to M_s (1.20 BF, 1.656 AFF), giving the
committed −404.3 at Mach 1.077. Scored about each set's point, on the earlier note's §3–4 readings (**Inference**):

- **A:** the same straight rise from Mach 0.8, ending at the measured peak M_p and held at its M_s value after. M_p is
  1.07 or 1.10 on the BF; 1.15 on the AFF (Eglin's highest slope), with 1.05 as a bound. **B:** the fins' slope
  follows the measured slope's shape above Mach 0.8, the nose's held at 2. **Q:** as in §4.

| Body: set (points; Mach) | Now | A, M_p 1.07 / 1.15 | A, M_p 1.10 / 1.05 | B | Q |
|---|---|---|---|---|---|
| BF: ISL wire (7; 0.90–1.16) | −21% to −4% | −18% to +2% | −19% to 0% | −20% to −3% | +1% to +22% |
| BF: ISL range (4; 1.047–1.20) | −17% to −2% | −11% to −2% | −13% to −2% | −16% to −2% | +5% to +9% |
| BF: INCAS (2; 0.95, 1.20) | −18%, +8% | −13%, +8% | −15%, +8% | −16%, +8% | +8%, +21% |
| BF: DRDC 2000 (5; 0.934–1.14) | −41% to −22% | −36% to −19% | −37% to −19% | −41% to −23% | −25% to −1% |
| BF: DREV 1995 (4; 1.056–1.116) | +14% to +44% | +24% to +52% | +21% to +52% | +15% to +37% | +49% to +76% |
| BF: BRL 934 (7; 1.011–1.139) | −43% to +89% | −39% to +102% | −40% to +99% | −42% to +89% | −28% to +131% |
| BF: 29 points, mean; mean absolute | +3.3%; 26.4% | +9.3%; 27.5% | +7.9%; 27.1% | +2.6%; 27.0% | +27%; 32% |
| AFF: Eglin (4; 0.899–1.15) | −56% to −35% | −48% to −18% | −44% to −18% | −54% to −34% | −43% to −21% |
| AFF: tunnel (6; 0.947–1.153) | −48% to −33% | −41% to −14% | −36% to −14% | −45% to −32% | −30% to −18% |
| AFF: DRDC (3; 0.912–1.143) | −42% to −12% | −33% to −4% | −26% to +2% | −38% to −13% | −23% to +9% |
| AFF: 13 points, mean | −40.4% | −29.8% | −25.5% | −38.8% | −24.2% |

- **BF:** A raises every point below Mach 1.2, by 8.8% at 1.077 (−404.3 to −440.0): errors above a set (DREV's, most
  of BRL's) grow 5 to 15 points, those below (ISL's, INCAS's, DRDC's) shrink 0 to 8, and the split stays. B barely
  moves: HPR Sim's join already rises as the fins' measured share does. The gap is the level: HPR Sim's slope is 20%
  to 28% below the tunnel's from Mach 0.8 to 1.15 and 24.9% below DREV's at 1.077.
- **AFF:** every error shrinks; only DRDC's fit at Mach 0.912 crosses, to +2%. HPR Sim's slope is 25% to 31% below
  ARL's and 37% to 41% below Eglin's; A is flat past 1.15, so Eglin's 27% fall and the tunnel's 12% to 14% stay.

## What this suggests

- **If #619 moves the join or raises the slope, re-score the damping rows in the same change.** Expected effect: the
  BF's Mach 1.077 row goes from +25.4% to +33.7% or +36.5% with the join moved, and to +61% with the slope at its
  measured level, the side that flatters; the AFF's band mean from −40% to −26% to −30%, still low.
- **For M1.14c, carry the notch as its own signed band, not as a slope.** Measured/Q runs 0.61 to 1.41 across the
  sets near Mach 1.06 to 1.12. Expected effect: a model that tracks the statics reads 1.5 to 1.8 times DREV's damping
  there, a flattering-side miss to state as a tolerance.
- **A lag term, if one is built,** ΔC_mα̇ = −C_mα,f · s · 2VΔt/d near Mach 1, would take about 35% off the fins'
  damping at the bottom (s·VΔt = 1.3 chords), the side that does not flatter; s and its window need a fin measurement.
- **Score the band against the within-campaign dip** (11%, the wire set), not the 22% to 37% between campaigns.

## Open questions

- **No fin measurement of s or of VΔt,** and no transonic damping of square-edged flat-plate fins at aspect ratio 1
  to 2. Ericsson's "Dynamic Effects of Shock-Induced Flow Separation" (*J. Aircraft*, 1975) is paywalled; the lead's
  "NASA CR-1359" is an unrelated report, and CR-1339 (1969), on blunt capsules, was not read.
- **Eglin's report,** AFATL-TR-81-87: DTIC refuses scripted fetches and archive.org has no copy, so its slope errors,
  yaw and k are unknown; its Mach 0.9 slope, 28% below its 0.8 value, makes that point's ratio unreliable.
- **Why ARL's two methods split near Mach 1.1.** Not reached: AEDC-TR-76-165 past its catalog abstract; BRL MR 2071.

## Sources

Read 2026-12-17. NTRS items are US government works; DRDC's tables are cached under `refs/` and appear only as ratios.

1. L. E. Ericsson, AGARD CP-451, paper 7, 1989; © AGARD, cited only. <https://archive.org/details/DTIC_ADA218094>
2. L. E. Ericsson, J. P. Reding, NASA CR-144332, 1976. <https://ntrs.nasa.gov/citations/19760018240>
3. L. E. Ericsson, NASA CR-61560 (LMSC L-87-67-2), 1967. <https://ntrs.nasa.gov/citations/19680008124>
4. H. Tijdeman, doctoral thesis, TU Delft, 1977; personal use, cited only.
   <https://resolver.tudelft.nl/uuid:b07421b9-136d-494c-a161-b188e5ba1d0d>
5. W. C. Hayes Jr., R. A. Kilgore, NASA TM X-394, 1961. <https://ntrs.nasa.gov/citations/19660024033>
6. S. M. Murman, AIAA 2005-0840; cited only. <https://www.nas.nasa.gov/assets/nas/pdf/staff/Murman_S_AIAA2005_0840.pdf>
7. C. Franzmann, F. Leopold, C. Mundt, *Aerospace* 9(2), 51, 2022; CC BY 4.0. <https://www.mdpi.com/2226-4310/9/2/51>
8. V. Bhagwandin, J. Sahu, ARL-TR-6725, 2013; public release. <https://archive.org/details/DTIC_ADA592550>
9. R. P. Boyden, C. W. Brooks Jr., E. E. Davenport, NASA TM 74058, 1978. <https://ntrs.nasa.gov/citations/19780012129>
10. C. L. Gillis, R. Chapman, NACA RM L52K20, 1953. <https://ntrs.nasa.gov/citations/19930087384>
11. A. D. Dupuis, W. Hathaway, DREV-TM-9703, 1997; public release. <https://archive.org/details/DTIC_ADA636861>
12. A. Dupuis, DRDC Valcartier TM 2002-136, 2002; Crown copyright, no release to third parties without DRDC's consent.
    <https://web.archive.org/web/20220914071220/https://cradpdf.drdc-rddc.gc.ca/PDFS/zbd97/p518050.pdf>
13. A. D. Dupuis, W. Hathaway, DRDC Valcartier TM 2002-008, 2002; terms as [12].
    <https://web.archive.org/web/20220913233622/https://cradpdf.drdc-rddc.gc.ca/PDFS/zbd95/p517505.pdf>
14. L. Mason, L. Devan, F. G. Moore, D. McMillan, NSWC TR 81-156, 1981. <https://archive.org/details/DTIC_ADA109180>
15. I. Bunescu et al., *Aerospace* 11(7), 579, 2024; CC BY 4.0. <https://www.mdpi.com/2226-4310/11/7/579>
16. L. C. MacAllister, BRL Report 934, 1955; public release. <https://archive.org/details/DTIC_AD0068959>
