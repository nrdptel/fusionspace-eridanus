# Flutter onsets read for the scored set

**In short: five more published tests, read on 2026-12-24 when the validation report's scored fins were put together
([ADR-497](../decisions/0497-the-flutter-speed-held-to-measured-onsets.md)).** HPR Sim's speed reads 0.66 to 0.94 times
the onset on the RAE's sharply tapered deltas and 1.26 times on a glass/polyester wing. The rest of the sources are in
[measured flutter onsets](flutter-measured-onsets.md), whose
[method](flutter-measured-onsets.md#6-how-the-ratios-were-computed) the ratios here follow: above 1 is the flattering
side. Ratios and moduli are our own computation (**Inference**).

## 1. What each test gives

| Test | Onsets | Stiffness | Ratio | In the report |
|---|---|---|---|---|
| R&M 3231, six rocket-flown deltas, taper 1 to 7, 40° to 60° (S1) | Table 2 p. 11, 840 to 1,270 ft/s | twist at 0.7 of the span, Table 2 | 0.66 to 0.94 | scored |
| R&M 3231, model 1179, solid spruce, 40° | Mach 1.63, "could not be established positively" (p. 3) | the same | 1.27 | Martin's line only: 0.23 |
| R&M 3231, a tunnel delta from R&M 2826 | 131.5 ft/s | 62 lb ft per radian | 0.87 | scored |
| R&M 3231, models 1194 and 1197, solid spruce | none to 2,000 and 1,900 ft/s | the same | 0.96, 1.00 | left out |
| Baghdad's glass/polyester wing, NACA 0006 (S2) | 55.15 m/s, Table 5 p. 934 | GJ 4.202 N·m², calculated for the beam inside it, Table 4 p. 933 | 1.26 | scored |
| TP 3116's three wings, a 0.188 in plate under balsa (S3) | Table II p. 29 | no one modulus | 0.55 to 0.64 on the bare plate | left out |
| TM 101659's two 72° deltas, a plate under balsa (S4) | tabulated | no one modulus | 0.19, 0.25 on the bare plate | left out |
| A steel plate carrying a store (S5) | plotted, Figs. 13 to 17 p. 68 | steel | about 0.3 | left out |

A delta's modulus here is $G_E = 6m\int dy/(c\,t^3)$ from the root to 0.7 of the span, $m$ the torque over the twist it
gives there, with $t/c$ constant and the chord linear (TN 4197 eqs. 11 and 12).

## 2. A bench load against a calculated stiffness

Langley's steel-inlaid delta, D2 of [fin flutter tests](fin-flutter-tests.md), passes Martin's line on the stiffness its
report calculates: a ratio of 0.17 to 0.18. Bench loads on a wing of its design tell another story (**Inference**). A
couple of 186.75 lb in twisted it 0.0108 rad over the inner 10 in (S6, Table II, p. 8), which is a $G_E$ of 0.50 × 10⁶
psi and a ratio of 0.71, the flutter side. D1's bench loads (S7, Table IV, p. 10) give 0.235 and 1.52. So the inlays
raised the measured stiffness about 2 times, in line with frequencies 1.35 to 1.52 times higher (S6, Fig. 3). Point
loads also bend the chord, so both read low.

## 3. Whether Martin's chart holds any of them

Martin names none of the wings on his figure 3, so this rests on dates and on where the scored wings would fall.

- **The chart is of November 1951.** TN 4197 (S8) replaces RM L51J30 (S9), and its figure 3 is the same one. Both pages
  were rendered at 300 dpi and searched for solid marks, touching ones counted as one. The search finds 32 in TN 4197
  and 31 in RM L51J30. After one linear map, 31 pairs lie within 1.7 pixels of each other (**Inference**). The 32nd, a
  square near 0.1 × 10⁶ psi and 0.17, is on the 1951 print too, too speckled for the search.
- **By date.** RM L52K14 is of January 1953 and the other scored Langley reports are later, but for TN 3902's wing,
  first reported in RM L51C08 on May 8, 1951 (S10). R&M 2944 joins RAE reports received on December 6, 1950 and February
  2, 1952 (S11). R&M 2949 was received in March 1954. R&M 3231's tunnel delta is from R&M 2826, September 1950.
- **By citation.** RM L51J30's 11 references name two RAE reports, Structures 37 and 41, and neither is R&M 2944's or
  R&M 2826's. Nor do they name RM L51C08.
- **By place** (**Inference**). TN 3902's wing would be a solid circle at 4.0 × 10⁶ psi and 1.82 or higher. Between 3.4
  and 4.5 × 10⁶ psi the chart has one solid mark, at 1.33, 27% lower. R&M 2944's wings share one outline, so they would
  form a row at 0.079, and the chart has one mark near it, at 0.126 × 10⁶ psi. R&M 3231's tunnel delta is at 0.0003 × 10⁶
  psi, off the chart's left edge at 0.05.

## 4. RocketPy's constant

RocketPy 1.13.0, which the repository runs, divides by 1.337 in its flutter Mach number, half of eq. 18's 39.3/14.7.
The source in its documentation for release 1.14.0, read on January 2, 2027, still does (S12).

## 5. Sources

- **S1.** Molyneux and Ruddlesden, ARC R&M 3231 (1955, published 1961), Tables 1 and 2 pp. 9–11.
  <https://aerade.cranfield.ac.uk/handle/1826.2/3804>
- **S2.** Ali and Hamed, Journal of Engineering (Baghdad) 18(8) (2012), 924–934. <https://doi.org/10.31026/j.eng.2012.08.06>
- **S3.** Keller, Sandford and Pinkerton, NASA TP 3116 (1991), Tables I and II p. 29.
  <https://ntrs.nasa.gov/citations/19920003836>
- **S4.** Doggett, Soistmann, Spain, Parker and Silva, NASA TM 101659 (1989). <https://ntrs.nasa.gov/citations/19900004889>
- **S5.** Golparvar and Irani, Modares Mechanical Engineering 15(7) (2015), 61–72, on a cropped delta with a
  store; in Persian, with captions and an abstract in English.
- **S6.** S5 of [fin flutter tests](fin-flutter-tests.md), the steel-inlaid delta's report.
- **S7.** S4 of [fin flutter tests](fin-flutter-tests.md), the plain delta's.
- **S8.** Martin, NACA TN 4197 (1958), p. 1 footnote and Fig. 3 p. 19. <https://ntrs.nasa.gov/citations/19930085030>
- **S9.** Martin, NACA RM L51J30 (November 1951), Fig. 3 p. 14 and its references.
  <https://ntrs.nasa.gov/citations/19930086797>
- **S10.** Lauten and Nelson, NACA RM L51C08 (May 8, 1951), replaced by TN 3902 (1957).
  <https://ntrs.nasa.gov/citations/19930086625>
- **S11.** The RAE's R&M 2944 (first page) and R&M 2949 (p. 1 footnote), S1's tunnel wing and its references.
- **S12.** RocketPy 1.14.0, `_flutter_mach_number`.
  <https://docs.rocketpy.org/en/latest/_modules/rocketpy/utilities.html>
