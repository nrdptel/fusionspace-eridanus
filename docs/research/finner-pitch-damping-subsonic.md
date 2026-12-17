# Measured pitch damping of finned bodies from Mach 0.3 to 1.3

HPR Sim adds no pitch-damping coefficient: each part's force in its own rotated flow gives C_mq = −2 Σ C_Nα,i ℓ_i²/d²
and no C_mα̇ ([aero](../physics/aero.md#the-basic-finners-drag-and-pitch-damping-against-drevs-range)). Against DREV's
range fits of the Basic Finner, a standard finned test body, it reads 25.4% high at Mach 1.077 (more damping than
measured, the side that flatters) and 16.8% to 39.6% low from Mach 1.29 to 3.15. This note gathers what has been
measured below Mach 1.3, scores HPR Sim against each point, and asks what share published methods give to C_mα̇. It
feeds the accuracy page's Basic Finner damping row, [M1.14c, the band near Mach 1](../decisions-and-roadmap.md#m1-14c)
and [M2.19, the pitch wavelength against gyro logs](../decisions-and-roadmap.md#m2-19).

**In short: near Mach 1 the measured sets disagree by up to two times, and the flattering point at Mach 1.077 rests on
the lowest of them. Below Mach 0.97 HPR Sim reads low against nearly every set, the side that does not flatter.**

- **Nine sets on two bodies.** Six on the Basic Finner: ranges (DRDC 2000, DREV 1995, BRL 1955), ISL's range, ISL's
  wire suspension, INCAS's free oscillation. Eglin's range, a tunnel and DRDC's range on the Air Force Finner.
- **Near Mach 1.08 the sets disagree beyond their errors.** About 5.5 calibers (d) from the nose, DREV's fits give −322
  to −350 per radian and DRDC's −541 to −688; DREV's Mach 1.077 fit (−322 ± 24) and DRDC's at 1.106 (−601 ± 62) sit
  4.2 standard deviations apart. From Mach 1.01 to 1.14 HPR Sim reads 12% to 89% above DREV's three fits and six of
  BRL's seven rounds, and 10% to 41% below every point of DRDC 2000, ISL's range and the wire set.
- **Below Mach 0.97 HPR Sim reads low against every set but DRDC's:** 4% to 30% on the Basic Finner (wire,
  free-oscillation and ISL range sets) and 3% to 54% on the Air Force Finner (Eglin's range, the tunnel), each at the
  set's own moment point. HPR Sim reads above DRDC's two subsonic fits on the Basic Finner (40% and 46%), which every
  other set contradicts, and above its three Air Force Finner points near Mach 0.7 to 0.8, two of them undamped.
- **The Basic Finner's measured curve has a notch that HPR Sim lacks.** It grows from Mach 0.6 to 0.9–0.95, falls
  sharply between Mach 0.97 and 1.08, and peaks again from 1.05 to 1.16; HPR Sim's grows smoothly to the fins' M_s.
- **The engineering methods found give fins behind a body no C_mα̇ below Mach 0.8.** Slender-body theory gives it
  about 19% of its sum on both bodies; one computation on the Basic Finner at Mach 1.96 gives about −11% to +5%.

Confidence: high on the readings and on HPR Sim's values; medium on ISL's moment point; low on any single true value
near Mach 1, where no cause for the spread is bounded.

## 1. HPR Sim's damping, and how each point is scored

HPR Sim's values come from its own model, re-computed for these two bodies by a short script that follows
`hpr_aero::AeroModel::pitch_damping`: the fins' Barrowman slope with Prandtl–Glauert's factor up to Mach 0.8 at the
quarter mean chord, a straight-line join to supersonic linear theory at the fins' M_s, the interference factor
1 + r/(s + r), and the nose's slender-body slope of 2 at its center of pressure. On the Basic Finner it matches the
committed report's fin term at all six of DREV's Mach numbers to 1 part in 10¹⁵, and its body term at Mach 1.077.
Above Mach 1.2, where the nose's supersonic model starts, it keeps the slender-body value: −16.5% against the report's
−16.8% at Mach 1.293 (**Inference**). About 5.5 d it gives −303.9 at Mach 0.3, −315.1 at 0.6, −329.0 at 0.8, −382.7 at
1.0 and −440.0 at 1.2, where the Basic Finner's fins reach M_s; the Air Force Finner's swept fins reach it at 1.66.

- **Convention.** C_mq + C_mα̇ per radian of qd/(2V), on area πd²/4 and length d; negative values damp. The error is
  HPR Sim's value over the measured one, less 1. A positive error is more damping than measured: a swing dies away
  faster than it does, which flatters the rocket's steadiness.
- **Each set at its own moment point.** HPR Sim is recomputed about the point each set used (6.0 d for ISL, 6.10 d or
  6.70 d for BRL's rounds). Moving a measured value needs the force's own damping term, C_Nq + C_Nα̇, which no one
  has measured in this band; ARL's computation moves one from 6.0 d to 5.5 d by −94 to −123 [3, 5].
- **The ranges' convention is HPR Sim's.** DREV's damping equation carries C_mq on qd/(2V) [2, eq. [1], PDF p. 28].
  Rebuilding the damping rates of DRDC's eight 2000 shots from its own coefficients gives ratios of 1.00 to 1.05 on
  qd/(2V), against 1.26 to 7.6 on qd/V (**Inference**). BRL normalizes on the fin chord, 1 d [4, PDF p. 8].

## 2. What has been measured on the Basic Finner

The Basic Finner is a 10° cone on a cylinder, 10 d long, with four 1 d by 1 d wedge fins flush with its base
([finner-reference-data.md](finner-reference-data.md)). The reduced frequency k = ωd/(2V) below Mach 1.3 is this
note's estimate from each source's rates or frequencies (**Inference**; the tunnels' are lower bounds).

| Set | How | Mach | Moment point | Stated error | k | Terms |
|---|---|---|---|---|---|---|
| DRDC 2000 [1, 3] | range, fins canted 2° | 0.64 to 1.14 | 5.5 d | 1 σ, ±61 to ±178 | 0.0034 to 0.0039 | ARL's replot |
| DREV 1995 [2] | range, fins 0° to 4° | 1.056 to 1.293 | 5.5 d | probable, 5% to 14% | 0.0038 to 0.0040 | public |
| BRL 934 [4] | range, yaw inducer | 0.975 to 1.264 | 6.10, 6.70 d | 3% to 135%, kind? | 0.004 to 0.005 | public |
| ISL wire [5] | 20 mm model on wires | 0.6 to 2.0 | 6.0 d | standard, ±6 to ±35 | 0.006 to 0.012 | CC BY 4.0 |
| ISL range [5] | free flight, [5] Fig. 11 | 0.725 to 1.27 | 6.0 d plotted | bars, ±32 to ±87 | not stated | CC BY 4.0 |
| INCAS [6] | 60 mm model, flexure | 0.4 to 3.5 | 5.5 d | four releases, ±43 to ±110 | 0.03 to 0.08 | CC BY 4.0 |

- **DRDC 2000's tables are Crown copyright,** so their readings stay out of this repository (issue #619's decision).
  Every DRDC value here is read off ARL-TR-6725's public replot, within 1 of the tables at Fig. 7's 14 clear points
  [3, Figs. 7, 13, 16]. Four of DRDC's eight single fits, Mach 0.73 to 0.93, were held fixed; ARL plots them as data.
- **DREV's Mach 1.077 fit pools three fin cants,** 0°, 2° and 4°, from Mach 1.056 to 1.116 [2, Tables IV and IX].
  DRDC suggested a Magnus instability from Mach 0.9 to 1.3, strongest on the 4° models [3, p. 27].
- **BRL's round at Mach 0.975 is undamped** as printed (+91 ± 135%) [4, Table III, PDF p. 41], but its Graph VIII
  draws the undamped point at Mach 1.04 (its text: about 1.05), where Table III lists round 62 at −170.
- **ISL's range values come from a thesis not reached** (Albisser 2015). INCAS labels Albisser's points 6.0 D and 6.5 D
  [6, Fig. 7]; at 6.5 d HPR Sim's errors there are 13 to 17 points lower.
- **INCAS states its reference area as 11,309.73 mm²,** πD² for its 60 mm model, not πD²/4 [6, p. 5]. Its values sit
  at the other sets' level, so this note reads that as a misprint (**Inference**). Five more reports hold nothing in
  this band [16].

## 3. How far HPR Sim misses each point on the Basic Finner

| Mach | Set | Measured (per rad) | HPR Sim (per rad) | Error |
|--:|---|--:|--:|--:|
| 0.40 | INCAS | −320 | −306.7 | −4% |
| 0.60 | ISL wire, five cases on three models | −322 to −358 | −265.1 | −18% to −26% |
| 0.64, 0.77 | DRDC 2000 single fit, multiple fit | −226, −224 | −317.4, −326.2 | +40%, +46% |
| 0.72 to 0.82 | ISL range, five points | −305 to −312 | −270.9 to −279.3 | −10% to −11% |
| 0.80 | INCAS; ISL wire | −404; −356 to −392 | −329.0; −275.5 | −19%; −23% to −30% |
| 0.90 to 0.99 | ISL wire | −329 to −379 | −296.0 to −315.2 | −4% to −22% |
| 0.95, 0.97 | INCAS; DRDC 2000 single fit | −449; −510 | −369.0; −374.4 | −18%; −27% |
| 0.975 | BRL round 61 | +91 (undamped) | −244.5 | sign |
| 1.011 to 1.139 | BRL, seven rounds | −138 to −541 | −250.6 to −321.9 | +12% to +89%; −43% at 1.011 |
| 1.047 to 1.15 | ISL range; ISL wire | −397, −378, −378; −384 | −327.6 to −350.5; −328.3 | −18% to −7%; −15% |
| 1.056 to 1.077 | DREV single fits; multiple | −332.0, −349.6; −322.4 | −398.4, −398.9; −404.3 | +20%, +14%; +25.4% |
| 1.08 to 1.14 | DRDC 2000 single, multiple, single | −688, −601, −541 | −405.7, −412.6, −421.5 | −41%, −31%, −22% |
| 1.16 | ISL wire | −373, −395 | −353.0 | −5%, −11% |
| 1.20 | INCAS; ISL range | −406; −371 | −440.0; −362.3 | +8%; −2% |

Above Mach 1.2 the sets close up: +9% against DREV's single fit at 1.254, −5% against BRL at 1.264, −1% to +3% against
the wire set at 1.28, −8% to −19% against ISL's range, −16.8% against DREV's fit at 1.293. ARL's computation is 102%
above DRDC's fit at Mach 0.766 and matches it at 0.934 [3, pp. 22, 26]: it sides with the tunnels (**Inference**).

## 4. The Air Force Finner, and one other body

The Air Force Finner has a tangent-ogive nose 2.5 d long, a 10 d body and four clipped-delta fins at the base: root
chord 1.33 d, tip chord 0.67 d, span 0.50 d, leading edge swept 53° [3, Fig. 3; 7, Fig. 7], as Murman's "Modified
Basic Finner" does [7]. Values are about 4.80 d (Murman, 4.82 d). Eglin's range is read off ARL's public replot [3,
Fig. 18] and Murman's figure [7, Fig. 8], which agree within 7%; Murman adds a tunnel set from the same symposium paper
and labels both sets AEDC's. Neither gives an error or a k; DRDC's rates give k ≈ 0.0023 to 0.0032 [14] (**Inference**).

| Mach | Eglin range | Tunnel [7] | DRDC range [3] | HPR Sim | Error (range; tunnel; DRDC) |
|--:|--:|--:|--:|--:|---|
| 0.31 | none | −260 | none | −162.0 | −38% (tunnel) |
| 0.60 to 0.65 | −182 [3], −170 [7] | −282, −231 | −354 | −164.1 to −165.1 | −3% to −10%; −29% to −42%; −53% |
| 0.72 to 0.82 | −243, −244 | −275, −262 | +362, +120, −50 | −166 to −168 | −31%, −32%; −36%, −40%; sign, sign, +234% |
| 0.88 to 0.91 | −334, −343 | −269 | −202 | −174.7 to −178.2 | −47% to −49%; −35%; −12% |
| 0.95 to 0.98 | −392 | −330, −348, −311 | none | −181.2 to −184.7 | −54%; −41% to −48% |
| 1.05 to 1.07 | −432, −440 | −348, −341 | none | −192.3 to −193.6 | −55% to −56%; −43% to −45% |
| 1.14 to 1.17 | −313, −322 | −300 | −274 | −202.0 to −203.6 | −35% to −37%; −33%; −26% |

HPR Sim reads low at every point but DRDC's three near Mach 0.7 to 0.8, which ARL and DRDC put down to possible fin
damage [3, p. 29]. A stubby finned projectile in a Langley tunnel dips 15% at Mach 0.9 at 0° roll [15, Fig. 20(a)], too
far from a rocket to score; no hobby, high-power or sounding rocket was found measured below Mach 1.2.

## 5. The shape through Mach 1

- **Within each set,** with no moving: the wire set goes −322 to −358 at Mach 0.6, −370 at 0.9, −329 at 0.99, −384 at
  1.05 [5]; INCAS −320 at 0.4, −449 at 0.95, −406 at 1.2 [6]; DRDC about −225 below Mach 0.8, −688 at 1.08 [3]; DREV
  −322 to −350 from Mach 1.056 to 1.077, then −386 and −487 near 1.26 to 1.29 [2]. Eglin's range on the Air Force
  Finner grows 2.4 to 2.6 times from Mach 0.6 to its peak at 1.05, then falls 27% to 28% by 1.15 [3, 7].
- **The second peak sits with the measured normal-force peak** near Mach 1.07 to 1.10
  ([transonic-normal-force.md](transonic-normal-force.md#the-basic-finner)), and the NSWC code scales transonic damping
  by the ratio of normal-force slopes [8, eq. (114)]. HPR Sim's fin slope rises linearly to M_s, so its damping has
  neither the notch nor the early peak (**Inference**). The notch's cause is not bounded: a survey of flight tests
  finds wings' transonic damping erratic [9, p. 1], and Ericsson's work on shock-induced separation was not read.

## 6. The share of C_mα̇ for fins behind a body

- **The classical tail formula gives none:** its C_mα̇ comes only from a wing's downwash lag, through dε/dα [9, eqs.
  (5)–(6)], zero with no wing ahead. The NSWC aeroprediction manual sets the fins' C_mα̇ to zero below Mach 0.8, as
  not worth its cost, and computes it from unsteady potential flow only above Mach 1.2 [8, pp. 46–48].
- **Slender-body theory** (**Inference**, worked here): with A(x) the apparent-mass area, π(s² − r² + r⁴/s²) at the
  fins, the sum is −4 A_base (L − x_m)²/(S d²) and C_mα̇ = −4 ∫ A (x − x_m) dx/(S d²): 19.4% of the sum on the Basic
  Finner (−127 of −657, 5.5 d) and 18.7% on the Air Force Finner (−66 of −352), sums about twice HPR Sim's.
- **Computations:** on a finless spinner rocket at supersonic speed, C_mα̇ is 20% to 29% of the sum [10, p. 24]; forced
  plunging of the Basic Finner at Mach 1.96 gives about −11 against a computed sum near −230, and two cited
  computations about +26: −11% to +5% of that sum [11, Figs. 5–6]. None splits the two on a finned body below Mach 1.2.
- **Hobby references have none.** Barrowman's thesis takes the tail's damping from the local angle at the tail [12,
  §3.41]; Niskanen's thesis, behind OpenRocket's technical documentation, uses a damping that grows with the square of
  the pitch rate [13, §3.2.3].

## What this suggests

- **Commit the wire and INCAS sets** (CC BY) beside DREV's, each at its own moment point, and give the Mach 1.077
  row's error against the spread. Expected effect: 24 test cases from Mach 0.4 to 1.28 where none lie below 1.077 today,
  reading 4% to 30% low below Mach 0.97; the 1.077 row's sign would then depend on the set.
- **Add the Air Force Finner as a second body,** Eglin's points from ARL's public replot (Murman's as cited facts).
  Expected effect: HPR Sim reads 3% to 56% low there, worst at the range's peak near Mach 1.05.
- **For M1.14c:** moving the fins' join peak to the measured normal-force peak near Mach 1.07 (#619's question) moves
  the damping's peak with it. The notch between Mach 0.97 and 1.08 has no model and no bounded cause.
- **Add no C_mα̇ for fins below Mach 0.8;** no engineering method found does. Slender-body theory's 18.7% would raise
  the Air Force Finner's estimate 23%, toward the tunnel, but 11% to 19% above Eglin's Mach 0.6 points (**Inference**).
- **For M2.19:** damping enters a damped frequency only through √(1 − ζ²). At a damping ratio ζ of 0.1, a 30% error in
  the damping moves the frequency by about 0.35%; at ζ = 0.3, by about 3.5% (**Inference**).

## Open questions

- **Not reached:** Albisser's 2015 ISL thesis (the range's moment point and errors); AFATL-TR-81-87 and West and
  Whyte's symposium paper, Eglin's errors and k (DTIC refuses scripted fetches); Kovacs and others (VKI, AIAA 2020);
  Kurade and others (NAL 2015, behind a login); Franzmann's 2022 *Ballistics* paper; Samardžić's 2013 and 2024 papers.
  No VTI Belgrade pitch-damping value for the Basic Finner was found.
- **Why the sets split near Mach 1.08.** Not by method: two ranges (DREV, BRL) read low and two (DRDC 2000, ISL) high;
  nor by k alone, since ISL's range agrees with its wire set (**Inference**). Fin cant, the small yaw of some range
  rounds there and sting or wire interference are candidates, none bounded.
- **No measured C_Nq + C_Nα̇** exists in this band; BRL's kind of error and its Graph VIII against its Table III.

## Sources

All read 2026-12-17. DRDC's Crown-copyright tables are cached under `refs/`, never committed.

1. A. Dupuis, DRDC Valcartier TM 2002-136, 2002. Crown copyright; no release to third parties without DRDC's consent.
   <https://web.archive.org/web/20220914071220/https://cradpdf.drdc-rddc.gc.ca/PDFS/zbd97/p518050.pdf>
2. A. D. Dupuis, W. Hathaway, DREV-TM-9703, 1997; public release. <https://archive.org/details/DTIC_ADA636861>
3. V. Bhagwandin, J. Sahu, ARL-TR-6725, 2013; public release. <https://archive.org/details/DTIC_ADA592550>
4. L. C. MacAllister, BRL Report 934, 1955; public release. <https://archive.org/details/DTIC_AD0068959>
5. C. Franzmann, F. Leopold, C. Mundt, *Aerospace* 9(2), 51, 2022; CC BY 4.0. <https://www.mdpi.com/2226-4310/9/2/51>
6. I. Bunescu et al., *Aerospace* 11(7), 579, 2024; CC BY 4.0. <https://www.mdpi.com/2226-4310/11/7/579>
7. S. M. Murman, AIAA 2005-0840. <https://www.nas.nasa.gov/assets/nas/pdf/staff/Murman_S_AIAA2005_0840.pdf>
8. L. Mason, L. Devan, F. G. Moore, D. McMillan, NSWC TR 81-156, 1981. <https://archive.org/details/DTIC_ADA109180>
9. C. L. Gillis, R. Chapman, NACA RM L52K20, 1953. <https://ntrs.nasa.gov/citations/19930087384>
10. P. Weinacht, ARL-TR-3169, 2004. <https://web.archive.org/web/2024/https://apps.dtic.mil/sti/pdfs/ADA422328.pdf>
11. Y. Ma, M. Lv, C. Su, EUCASS 2019-78. <https://www.eucass.eu/doi/EUCASS2019-0078.pdf>
12. J. S. Barrowman, MS thesis, 1967 (NASA/TM-2001-209983). <https://ntrs.nasa.gov/citations/20010047838>
13. S. Niskanen, MS thesis, 2009 (read as a document). <https://openrocket.sourceforge.net/thesis.pdf>
14. A. D. Dupuis, W. Hathaway, DRDC Valcartier TM 2002-008, 2002. Crown copyright, the same terms as [1].
    <https://web.archive.org/web/20220913233622/https://cradpdf.drdc-rddc.gc.ca/PDFS/zbd95/p517505.pdf>
15. R. P. Boyden, C. W. Brooks, E. E. Davenport, NASA TM 74058, 1978. <https://ntrs.nasa.gov/citations/19780012129>
16. AEDC-TR-76-58 (roll only), NAVORD 4516 (Mach 1.58 to 3.24), AEDC-TR-75-43 (Mach 1.96), NAVORD 6025 (free spin),
    ARL-TR-846 (roll): archive.org DTIC_ADA027027, DTIC_AD0245560, DTIC_ADA009865, DTIC_AD0307473, DTIC_ADA298617.
