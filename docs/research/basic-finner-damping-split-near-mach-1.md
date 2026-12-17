# Why the Basic Finner's measured pitch damping splits near Mach 1.08

Near Mach 1.08 the measured pitch damping (C_mq + C_mα̇) of the Basic Finner, a standard finned test body, falls into
two groups 1.5 to 2.1 times apart, with HPR Sim between them ([earlier note, §3](finner-pitch-damping-subsonic.md)).
This note looks for the sets that note could not reach, and tests shot by shot whether the split follows fin cant,
yaw amplitude, reduced frequency or anything else the reports record. It feeds the Basic Finner damping row of the
[accuracy page](../accuracy.md), +25.4% at Mach 1.077 on the side that flatters, and
[M1.14c, the band near Mach 1](../decisions-and-roadmap.md#m1-14c).

**In short: no new open measurement lands from Mach 0.9 to 1.2, and no recorded property of the shots explains the
split. It sits in the yaw decay itself: DRDC's 2000 range shots damp 1.41 times as fast as DREV's 1995 shots, from the
same range and model. So the flattering +25.4% at Mach 1.077 can be neither confirmed nor set aside.**

- **The one open source reached adds nothing near Mach 1.08.** Albisser's 2015 thesis holds ten ISL free-flight
  values, none from Mach 0.9 to 1.2 (HPR Sim reads 19.4% and 10.2% low at 1.25 and 1.27); ISL's points near 1.08 are
  unpublished. VKI's tunnel set stops at Mach 0.9; NAL's and a Belgrade set (Mach 0.2 to 2.0) were not reached.
- **The split is in the damping rates, before any Magnus term or six-degree-of-freedom fit.** The sum of the two yaw
  arms' damping rates fixes C_mq + C_mα̇ with the lift slope, free of fin cant, spin and Magnus. Taking off the lift
  slope's share widens the 1.41 times to 1.65 to 1.74 times.
- **Not cant, spin, Magnus, reduced frequency, yaw amplitude, Reynolds number or the models.** DREV's 2° shot reads
  with its 0° and 4° shots; k is 0.0038 to 0.0040 in both campaigns; their yaw ranges overlap; mass and inertia agree
  within 1%. Neither range report claims a Magnus instability near Mach 1.08: that reading is a later paraphrase.
- **Sparse stations add scatter, not bias.** DRDC's transonic shots fit about half as many stations per yaw cycle. A
  Monte Carlo of the linear motion finds the fitted rate unbiased within 0.6% and 2.2 to 2.8 times as scattered; at
  the higher yaw of DRDC's Mach 1.13 shot, at most 4 trials in 1,000 read even 1.3 times fast.
- **BRL 934's low rounds lean on their own lift slopes,** which scatter from 9.3 to 31.9 per radian. With one common
  slope, round 62 joins round 52 in the high group, and three of the five scorable rounds stay low.

Confidence: high on the readings, the ratios and the Monte Carlo; low on which group holds, the cause not found.

## 1. The sets the earlier note could not reach

| Source | What it holds | Reached | Side near Mach 1.08 |
|---|---|---|---|
| Albisser, ISL thesis, 2015 [1] | free flight, 2° cant, ten values, Mach 1.25 to 2.61 | yes, HAL | none in the band |
| Franzmann, dissertation, 2023 [2] | ISL's wire set and range points, the figures of [3] | yes | high, as read before |
| Franzmann et al., *Ballistics* 2022 [4] | an abstract on the method of [3] | restricted | not read |
| Kovács et al., VKI, 2020 [5] | free oscillation at Mach 0.7, 0.8 and 0.9 [6, p. 2] | closed | outside the band |
| Kurade et al., NAL, 2015 [7] | a flexure rig; [6] cites its rig, not Basic Finner data | login | unknown |
| Anastasijević, Marinkovski, 2002 [8] | Belgrade T-38 forced oscillation, Mach 0.2 to 2.0 | browser only | unknown |

- **Albisser's values.** Table 4.3 gives C_mq + C_mα̇ on qd/(2V) [1, eq. (2.29b), p. 29], five about each of two
  centers of gravity: −432.31 at Mach 1.25 about 6.006 d (calibers from the nose) and −316.25 at 1.27 about 6.525 d
  [1, Table 4.3, p. 75]; the rest lie from Mach 1.76 to 2.61. HPR Sim gives −348.5 and −284.0, 19.4% and 10.2% low.
  The campaign flew 0° and 2° cant; only 2° results and no C_mq errors are given [1, Table 1.5, p. 19; p. 74]. Its
  Fig. 4.34 plots these beside DREV's and DRDC's fits about 5.5 d without moving them [1, p. 79].
- **ISL's points near Mach 1.08 are unpublished,** used by Franzmann with their author's consent [2, p. 98], so no
  open source gives their cant, yaw or errors. Their moment point is settled: Franzmann moved them to 6.0 d with
  ISL's C_mα and ARL's computed force damping [2, p. 99; eq. 3.22, p. 46]. A check (**Inference**): the thesis's
  −316.25 at 6.525 d plots at about −426 at 6.0 d; ARL's coefficients move 0.5 d by −109. At 6.0 d the points read
  −378 to −397 from Mach 1.047 to 1.15, and HPR Sim 7% to 18% below them.
- **ISL's range k is stated:** 0.0053 at Mach 0.8 [3, Table 3, p. 18], where the earlier note had none. INCAS's
  "6.0 D" and "6.5 D" Albisser points [6, Fig. 7] are the thesis's raw values, from canted, spinning models.
- **The wire set:** its mechanical damping stays under a tenth of the measured sum [2, Tabelle 6.3, p. 105], and its
  values don't change as the natural frequency doubles, at Mach 0.6 or faster than sound [2, p. 103].

## 2. The split is in the measured damping rates

A range model's yaw is two rotating arms, each dying away at its own rate. Spin and the Magnus moment speed one arm's
decay and slow the other's by the same amount, so the two rates' sum depends only on the lift slope and the damping.
That sum is the cleanest test of whether two campaigns measured the same damping. In DREV's linear theory
[9, eqs. [1]–[4], printed pp. 15–16], with λ_N and λ_P the nutation and precession arms' rates per meter of flight:

λ_N + λ_P = (ρA/2m) [−C_Nα + (C_mq + C_mα̇)/(2k_y²)], k_y² = I_y/(m d²), A = πd²/4,

so C_mq + C_mα̇ = 2k_y² [(λ_N + λ_P)/(ρA/2m) + C_Nα]. The first term, the rate part, is the measured decay; the
lift slope's part cancels 34% to 55% of it on these shots. Rebuilt here from DREV's Table VI rates and DRDC's own
[9, 10] (**Inference**; DRDC's values stay unpublished):

| Group means, Mach 1.05 to 1.14 | DREV 1995, three shots | DRDC 2000, two shots |
|---|--:|--:|
| (λ_N + λ_P)/(ρA/2m), per radian | −42.2 | 1.41 times DREV's |
| C_mq + C_mα̇ from linear theory, each set's own C_Nα | −320 | 1.65 times |
| the same at a common C_Nα of 18.47 | −327 | 1.74 times |

- **The lift slope works against the split.** DRDC's higher C_Nα pulls its damping toward DREV's: at a common C_Nα
  the ratio grows from 1.65 to 1.74 (**Inference**).
- **The six-degree-of-freedom fits widen the gap but don't make it.** They sit 4% to 5% above the linear values for
  both DREV shots they solved, and DRDC's sit above its linear values too [9, 10].
- **Magnus cancels in the sum.** DREV's Magnus slope "falls rapidly to zero just over Mach 1", its multiple fit at
  1.05 finding none [9, printed p. 13]; two of DRDC's three fits near Mach 1.1 solve a sizable one [10].

## 3. What does not separate the groups

| DREV shot | Mach | Cant | Mean sq. yaw | Stations, length | Per yaw cycle | k | Fit (1σ) | HPR Sim | Error |
|---|--:|--:|--:|---|--:|--:|--:|--:|--:|
| DA95022010 | 1.056 | 0° | 0.4 deg² | 48, 180 m | 6.6 | 0.0038 | −332.0 (±54) | −398.4 | +20% |
| DA95022219 | 1.058 | 2° | 2.0 deg² | 48, 180 m | 6.5 | 0.0039 | −349.6 (±36) | −398.9 | +14% |
| DA95022230 | 1.116 | 4° | 0.1 deg² | 49, 190 m | 6.1 | 0.0040 | −289.2, linear | −415.5 | +44% |
| multiple fit | 1.077 | all | 0.9 deg² | | | | −322.4 (±24) | −404.3 | +25.4% |

Values about 5.5 d from DREV-TM-9703 Tables V to IX [9, PDF pp. 41–48]; 1σ is the printed probable error over
0.6745; the 1.116 shot's six-degree-of-freedom value was held, so its linear one is scored. Stations per yaw cycle
and k come from Tables V and VI (**Inference**). DRDC 2000's two transonic shots, read off ARL's public replot,
give −688 (±178) near Mach 1.08 and −541 (±63) near 1.14 [11, Fig. 16].

- **Fin cant and spin:** same range, same 2° cant, about the same spin, 60 to 65 degrees a meter [9, printed p. 15;
  10, printed p. 9]: DREV's 2° shot reads −349.6 ± 36, DRDC's −541 to −688. DREV's 0°, 2° and 4° shots show
  no trend. Non-rolling sets sit on both sides: BRL's rounds low, ISL's wire set high.
- **Reduced frequency** k = ωd/(2V): 0.0038 to 0.0040 in every range shot from Mach 1.05 to 1.14.
- **Yaw amplitude:** DREV's shots flew at 0.1 to 2 deg² mean squared yaw, and DRDC's span that range at both ends,
  reading higher at each end. Within DRDC more yaw gave less damping; within DREV slightly more. No fit near Mach
  1.08 solved a yaw-squared damping term [9, Tables VIII–IX; 10], so one stays unbounded. ISL's wire models start
  their swings at about 8°, more than any range shot, and read high [3, p. 4].
- **Reynolds number and the models:** 7.0 to 7.6 million on the length in both; 30 mm by 300 mm, steel fins; mass and
  inertia within 1%, center of gravity within 0.07 d, about 15 per radian (**Inference**). Both reports describe very
  sharp leading edges, of radius 0.004 calibers [9, printed p. 3; 10, printed p. 3].
- **Mach does not sort them.** DREV's 1.116 shot lies between DRDC's two and reads lowest, though it and DRDC's shot
  near 1.08 flew at low yaw, where one shot scatters most. At Mach 1.05 ISL's two sets read above HPR Sim, DREV's below.
- **The Magnus instability:** ARL-TR-6725 says DREV found one from Mach 0.9 to 1.3, strongest on the 4° models, and
  that DRDC flew 0°, 2° and 4° [11, printed p. 27]. DREV flew nothing below Mach 1.05 and names growing shots only at
  1.25 (2°), 1.38 (4°) and, at 4°, 1.8 to 2.7 [9, printed p. 15]; DRDC's 2000 shots all flew 2° [10, printed p. 3].

## 4. Stations and films separate the campaigns, but cannot make the split

DREV fit 48 to 49 stations over 180 to 190 m, 6.1 to 6.6 a yaw cycle, with fits it calls excellent [9, Table V;
printed p. 11]. DRDC's transonic shots fit about half as many stations a cycle, about twice as far apart; its report
blames a spark-source problem for the few stations and calls the films very poor [10, printed pp. 9, 19]. Both
campaigns watched about seven yaw cycles.

A Monte Carlo of the linear motion (**Inference**) samples the two arms, damped at DREV's rate, at 48 stations over
180 m with 0.105° of noise on each angle, or at 20 over 168 m with 0.14°, evenly or with random gaps, and with or
without an unmodeled 0.1° rolling trim. It fits all eight parameters, 2,000 times a case, 24 cases:

| Mean squared yaw | DREV-like scatter (1σ) | DRDC-like scatter | DRDC-like reads ≥ 1.41 times | ≥ 1.3 times |
|--:|--:|--:|--:|--:|
| 0.2 deg² | 12.8% to 12.9% | 27.6% to 33.8% | 7% to 11% | 14% to 18% |
| 0.5 deg² | 8.0% to 8.1% | 17.5% to 22.1% | 1% to 3% | 4% to 8% |
| 2.0 deg² | 3.9% | 8.5% to 10.2% | none | 0% to 0.4% |
| 4.0 deg² | 2.8% | 6.1% to 7.4% | none | 0% to 0.05% |

- **No bias:** the fitted rate sum averages 0.994 to 1.005 of the truth in every case.
- **More scatter:** 2.2 to 2.8 times DREV-like sampling's. That is enough to make DRDC's low-yaw shot near Mach 1.08
  read high by chance about one time in ten, but not its higher-yaw shot near 1.13, which still damps at least 1.3
  times DREV's mean rate (**Inference**). Not modeled: a systematic angle error, or a nonlinear damping.

## 5. BRL 934's rounds and their lift slopes

BRL takes the damping from the total yaw damping once lift and drag are known, so its accuracy hinges on the lift
coefficient's [12, printed p. 10]. Each round's own C_Nα, printed beside it, scatters from 9.3 to 31.9 per radian
[12, Table III, PDF p. 41]. Re-deriving each round at a common C_Nα of 18.47 (**Inference**, 2k_y² of 11.0 to 11.8):

| Round | Mach | C_Nα (printed error) | Printed (moment point) | At C_Nα 18.47 | HPR Sim | Error, printed / common |
|--:|--:|---|---|--:|--:|---|
| 52 | 1.011 | 9.3 (56.5%) | −541 (6.10 d) | −433 | −308.1 | −43% / −29% |
| 62 | 1.044 | 31.9 (27.4%) | −170 (6.70 d) | −318 | −254.6 | +50% / −20% |
| 53 | 1.047 | 15.7 (22.3%) | −283 (6.10 d) | −250 | −315.6 | +12% / +26% |
| 48 | 1.077 | 19.0 (19.5%) | −173 (6.10 d) | −179 | −321.9 | +86% / +80% |
| 58 | 1.139 | 17.9 (4.1%) | −191 (6.70 d) | −185 | −268.8 | +41% / +46% |

Rounds 59 and 60 print no C_Nα, and round 61 at Mach 0.975 is undamped. So BRL itself splits: three rounds low,
two high once the lift is shared out evenly.

## What this suggests

- **Keep the Mach 1.077 row flattering, and show the other side.** DREV's shots are the best sampled in the band, and
  no fault was found in them. Expected effect: the row reads +14% to +25.4% against DREV's fits beside −22% to −41%
  against DRDC's 2000 fits, the cause marked not found.
- **For M1.14c:** a target at Mach 1.08 scored on DREV's fit alone would chase one side of a 1.65-times split;
  scoring the band between the two groups would not.
- **Re-reduce both campaigns' printed yaw histories with one method** (DREV's Appendix B is public; DRDC's, if printed,
  only locally). Expected effect: if the rate sums still differ 1.41 times, the reduction is cleared.
- **Read the Belgrade T-38 paper:** forced oscillation from Mach 0.2 to 2.0, a tunnel set apart from ISL's and INCAS's.
- **If BRL's rounds enter a fixture,** carry each round's lift-slope error into its damping, or re-derive them at a
  common slope, which moves round 62 across the split.

## Open questions

- **Not reached:** ISL's unpublished free flights from Mach 0.72 to 1.235 (cant, yaw, errors); the Belgrade paper
  [8] (its host returns an empty page to a plain fetch; the Wayback Machine holds only the abstract); Kovács
  et al. [5]; Kurade et al. [7]; Ericsson's work on shock-induced separation.
- **No source gives a sign and size** for amplitude- or frequency-dependent transonic damping on a finned body. ARL's
  computation found the damping linear in amplitude (0.25° to 1°) and frequency only at Mach 0.9 and 4.5, at k 13
  to 50 times the ranges' [11, printed pp. 19–20].
- **What is left of the split** after the stations: a systematic angle error, a model difference not recorded,
  or a yaw-squared term, each unbounded.

## Sources

All read 2026-12-17. DRDC's report carries Crown copyright with a third-party release bar: its values are cached
under `refs/`, and only ratios computed from them appear here.

1. M. Albisser, *Identification of aerodynamic coefficients from free flight data*, PhD thesis, Université de
   Lorraine, 2015; HAL deposit, no open license. <https://hal.science/tel-01213843>
2. C. Franzmann, *Experimentelle Bestimmung von Nickdämpfungskoeffizienten im Windkanal*, dissertation, Universität
   der Bundeswehr München, 2023; open access, no license stated. <https://athene-forschung.unibw.de/144617>
3. C. Franzmann, F. Leopold, C. Mundt, *Aerospace* 9(2), 51, 2022; CC BY 4.0. <https://www.mdpi.com/2226-4310/9/2/51>
4. C. Franzmann, F. Leopold, C. Mundt, 32nd International Symposium on Ballistics, 2022; restricted.
   <https://dpi-proceedings.com/index.php/ballistics32/article/view/36122>
5. D. G. Kovács, S. Paris, G. Grossir, C. Schram, AIAA 2020-3105; not open. <https://doi.org/10.2514/6.2020-3105>
6. I. Bunescu et al., *Aerospace* 11(7), 579, 2024; CC BY 4.0. <https://www.mdpi.com/2226-4310/11/7/579>
7. R. Kurade et al., NAL, 2015; behind a login. <https://www.researchgate.net/publication/285815756>
8. Z. Anastasijević, D. Marinkovski, *Scientific Technical Review* 52(3), 91–93, 2002; abstract only.
   <https://scindeks.ceon.rs/article.aspx?artid=1820-02060203091A>
9. A. D. Dupuis, W. Hathaway, DREV-TM-9703, 1997; public release. <https://archive.org/details/DTIC_ADA636861>
10. A. Dupuis, DRDC Valcartier TM 2002-136, 2002; Crown copyright, no release to third parties without DRDC's consent.
    <https://web.archive.org/web/20220914071220/https://cradpdf.drdc-rddc.gc.ca/PDFS/zbd97/p518050.pdf>
11. V. Bhagwandin, J. Sahu, ARL-TR-6725, 2013; public release. <https://archive.org/details/DTIC_ADA592550>
12. L. C. MacAllister, BRL Report 934, 1955; public release. <https://archive.org/details/DTIC_AD0068959>
