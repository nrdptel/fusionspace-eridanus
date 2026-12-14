# How far a hobby gyro's bias grows in the boost

This note sizes the rate-gyro bias that follows a motor's thrust and vibration in hobby flight computers. It sets
the boost-bias level of the synthetic gyro that will check the pitch-wavelength reading (increment M2.19a of
[ADR-398](../decisions/0398-the-2026-12-01-review-the-pitch-wavelength-held-to-the-gyro-logs-predictions-first.md),
and the ranges [#1710](https://github.com/nrdptel/fusionspace-eridanus/issues/1710) asks for), building on
[the gyro error terms note](hobby-gyro-error-terms.md) (noise, scale, temperature, mounting). **Trust:** no test of
these parts at a boost's sustained g was found. The main number compares boards flown together in the project's
private log collection (measured 2026-12-13, aggregates only,
[ADR-151](../decisions/0151-hpr-sim-fixtures-joins-the-reference-library-as.md)): an **Inference** with §4's limits.

**In short.**

- **Makers state 0.1 °/s per g, or nothing.** Five sheets give a gyro g-sensitivity, all 0.1 °/s/g: typical on the
  MPU-6000/6050, a limit on the BMI088, BMI160, BMI270 and BMX160. The MPU-9250, the ICM-42688-P, five other TDK or
  Bosch parts and every ST part checked state none; no sheet states a vibration rectification. No centrifuge,
  rate-table or flight test of a named part under sustained g was found.
- **Boards flown together differ by a few hundredths of a °/s per g at most.** Four flights carried 2 to 4 boards
  each (11 logs, at most 9 boards, two makers); the rocket's motion cancels in the difference of two boards' rates.
  Over 7 pairs the transverse bias per g of axial acceleration differs by 0.004 to 0.036 °/s/g (median 0.025), each
  axis within 3 sigma of zero; with these errors a zero difference would read 0.013 at the median. A board carries
  about 0.02 °/s/g or less (**Inference**), a fifth of the sheets' limit; fitting scale too, pairs reach 0.092.
- **The boost's vibration is small beside its push.** Blue Raven boards read 0.56 g rms (three axes, about 10 to
  250 Hz) at the median of 36 boosts, 0.18 to 3.75 g; Altus boards 0.28 g below 50 Hz. Flights in print read 0.1 to
  1.7 g rms below 2 kHz off the rail; a large motor fired on the ground, 5 to 8 g rms in its first second, 2.5 to
  4.0 after. The collection's boosts push 3 to 81 g (median 14). A close relative's shaker bound gives under
  0.05 °/s of rectification at 3.75 g rms (**Inference**). Resonances at 8 to 31 kHz, perhaps 1 to 3 kHz, are unbounded.
- **The tilt follows the speed, and roll caps it (Inference).** Zeroed on the pad, the term tilts the integrated
  attitude of a near-vertical climb by k·v/g₀ at the axial speed v: 0.6° at 300 m/s for 0.02 °/s/g, 2.0° for 0.065,
  falling back as the rocket slows. A body rolling at ω holds a transverse bias b to a circle 2b/ω across: 0.32° per
  °/s of bias at one turn a second. At a 20° climb, 0.6° moves the distance flown by 0.4%.

## 1. What the makers state

| Part [ref] | Gyro g-sensitivity | Drive or resonance | Vibration statement |
|---|---|---|---|
| MPU-6000/6050 [D1] | 0.1 °/s/g typical, static | 24 to 36 kHz by axis | none |
| MPU-9150; MPU-9250, ICM-20948 [D2] | none | 24 to 36 kHz; 25 to 29 kHz | none |
| ICM-42688-P [D3] | none | 25 to 29 kHz | a notch trimmed at or near its "sense peak" |
| BMI088 [D4] | 0.1 °/s/g max, any axis, below 20 kHz | not stated | "vibration robustness", no figure [D6] |
| BMI160, BMI270 [D5]; BMX160 (parent note) | 0.1 °/s/g max (BMI270: static) | not stated | none |
| ST LSM6 parts, ASM330LHH, ISM330DHCX [D7] | none | 20 kHz (ISM330DHCX) | none |

- **Counted:** 21 datasheets searched 2026-12-13 (17 beyond the parent note's); the IIM-42652, ICM-45686 and BMI323
  state none either. ST's "linear acceleration sensitivity" rows are the accelerometer's scale. The ICM-42688-P's
  notch can be set from 1 to 3 kHz [D3] p. 27, so its sense peak likely lies there (**Inference**).
- **Why a gyro reads acceleration.** Its proof masses and their machining are not perfectly symmetric; what is left
  is a fixed coefficient per unit and axis, linear in steady g, which can change with frequency (one industrial
  gyro's varied 12 to 1 from dc to 100 Hz) [A1] pp. 1–2. Vibration that averages to zero still leaves a steady bias,
  quadratic in its amplitude [A1] pp. 3, 5; sound couples into the output most near the drive frequency [A2] p. 22.
  Analog Devices (ADI) calls 0.1 °/s/g usual for good gyros and over 0.3 possible on cheap ones [A1] pp. 2–4.

## 2. Bench and flight tests

| Test | Part, units | Condition | Result | Source |
|---|---|---|---|---|
| Static; shaker | MPU-6050, 1; LSM6DSR, 22 | 1 g; 4 g, 100 Hz | ≤0.04 °/s/g (0.004 if per g); ±0.025 °/s | [T1], [T7] |
| Acoustic sweeps | 15 chip types; 25 devices | 0.1 to 31.5 kHz | resonances 7.9 to 30.6 kHz | [S1], [S2] |
| Maker's acoustic | 4 ST gyros (2011) | 94 dB | ≤0.17 °/s spread in noise; 0.31 mean, 0.72 most, at drive | [A2] |
| Shaker, navigation grade | HGM-02A, 1 | 8.1 g rms | 3 °/h: 0.5 °/h per g rms | [F2] |
| Flight with a reference | STIM300 (tactical), 1 | boost to 30 g | sheet 0.0019 °/s/g; boost not separated | [F1] |

- **Resonances:** MPU-6000 26.2–27.4 kHz, MPU-6050 25.8–27.7, BMI160 23.1–23.3, LSM6DS3 20.2–20.4; older ST parts
  near 20 kHz, one lot 7.9–8.3 [S1] Table 1 (about 90 dB), [S2] Tables 1–2. There the output's spread rose 1.0× to
  31× [S1]: an oscillation, not a steady bias, but one near a multiple of the sample rate aliases into drift [S2] §4.

## 3. The boost's environment

| Source | Flights | Steady push | Vibration | Band |
|---|---|---|---|---|
| NASA test levels [E1] | tests | none | 10.0 g rms thrust axis, 7.6 lateral; 12.7 (level two) | 20–2,000 Hz |
| Astrobee 1500 [E2] | 1 | 14 to 37 g | under 1 g rms | to 2.1 kHz |
| Aerobee 150A [E3] | 2 | not given | 7 to 8 g rms on the rail, 0.7 s; low after | to 4 kHz |
| Nike, captive ground firing [E4] | 1 | not given | 5 to 8.2 g rms in 0.1 to 0.9 s; 2.5 to 4.0 later | flat to 10 kHz |
| Corvid sounding rocket [E5] | 1 | not given | 0.1 to 1.3 g rms in the burns; one spike to 1.7 | 5–2,000 Hz |
| PSAS Launch-11 [E6] | 1 | 9 g | about 0.2 g rms lateral, read off a plot | to 410 Hz |
| This collection, Blue Raven | 36 | 3 to 81 g, median 14 | 0.56 g rms median, 3 axes; 0.18 to 3.75 | 10–250 Hz |

- **Flight levels sit under test levels.** Off the rail the flights read stay at 1.3 g rms or less below 2 kHz but
  for the Corvid's spike [E2][E5]; the Nike report calls its levels "considerably lower" than usual specifications
  [E4] p. 1. No source caught a high-power motor above 410 Hz in flight; nearest the drive band is the Nike's 10 kHz
  tone [E4] p. 14. The collection's band starts softly: its high-pass is a 50 ms running mean taken away.
- **In the collection** the coast reads 0.13 g rms and the pad 0.02 g; the gyro's transverse rms is 3.7, 2.3 and
  0.13 °/s (medians), mostly flight motion (**Inference**). These are three-axis sums; published levels are per
  axis. 5 of 37 Blue Raven-format logs clip a gyro channel in the boost; no Altus log does.

## 4. What the collection's boosts show

A boost's true turning is larger than the term sought; five ways were tried on the 500 Hz and 100 Hz logs:

| Method | Logs | Result, °/s/g | Verdict |
|---|---|---|---|
| The rail: rates against the jump in axial g, to 1 m of travel | 54 | \|k\| 0.20 to 0.25 at the median | real motion |
| Burnout: a step in rate that follows the thrust's drop | 24 | \|k\| 0.9 to 1.3; noise 1.0 to 1.6 | too noisy |
| A rolling boost, over whole roll turns | 4 | 1.6 to 8 | the spin axis's tilt shifts |
| A boost that barely rolls (the topic's own test) | 11 | bound 0.17 to 0.84, median 0.20 | real turning fills it |
| Boards flown together, differenced | 11 | 0.004 to 0.036, median 0.025 | holds |

- **The rail moves too.** Boards on one flight read the same rail rates turned into one frame (four within
  0.15 °/s/g): the rocket swinging on the launcher, 1.2 °/s at the median, up to 12 °/s (**Inference**).
- **The pairs.** Each board's transverse axes are turned (mirrored where that fits better) onto a reference board's;
  their difference over the pad, the boost and 4 s of coast is fitted as w·p + kd·(a − 1) + b: mounting times roll
  rate, g-sensitivity times axial specific force less the pad's 1 g, and a bias. A variant adds the reference's rates.
- **Per flight** (transverse difference, °/s/g; variant): F1, two Blue Ravens at about 19 g: 0.028; 0.092. F2, two
  Blue Ravens and two Altus at about 6 g: 0.022, 0.036, 0.025; 0.013, 0.032, 0.027. F3, one Blue Raven and two Altus
  at about 6 g: 0.014, 0.032; 0.049, 0.076. F4, a Blue Raven-format board and an Altus at about 21 g: 0.004; 0.024.
- **Near the noise.** Each difference's error is ±0.006 to ±0.03 °/s/g an axis; a zero difference would read 0.008
  to 0.028 by pair (this note's simulation), so the pairs bound more than they measure. On F2 three boards differ
  from the reference by about −0.02 on one axis: one reading of the reference's term, since all three share its data.
- **Repeats.** Two Altus units flew together at the same turns on F2 and F3; their difference moved 0.020 and
  0.021 °/s/g, 0.70 and 0.75 of its error (this note's check; that error counts the shared reference twice). Other
  fit windows move a difference by up to 0.06. The roll axes differ by −0.05 to +0.08 (+0.105 in one F1 window).
- **Set after looking.** A fifth flight's two Altus boards, spinning to 1,200 °/s, gave 0.24 and 0.42 °/s/g and were
  set aside: at that spin they read about 120 °/s across the axis from the spin axis's tilt, and small scale and
  timing mismatches swamp the fit (**Inference**). The band-passed rotation and the variant were set after looking.
- **What the pairs can't see.** A g-sensitivity the same on every board in the rocket's frame cancels in each pair;
  with boards at turns of about 0°, 90° and 180°, some mirrored, and two makers' parts, that would be a coincidence.
  The pairs hold a steady term and rectification together. A pair over √2 is a typical board only if both boards'
  terms are alike and independent; one board can carry a pair's whole 0.092. F1's variant (4.7 sigma, 0.028 in the
  base fit) is unresolved: a scale mismatch at the boost's swings, or a real term.

## 5. How the bias becomes tilt (Inference)

- **It follows the speed.** Zeroed on the pad, the term is k(a − 1), with a the axial specific force in g. On a
  vertical climb a − 1 is the axial speed's rate of change over g₀, so the tilt error is k·v/g₀: 0.6° at 300 m/s for
  0.02 °/s/g, 2.0° for 0.065, 3.1° for 0.1. It peaks at burnout, whatever the burn's length, and falls back in the
  coast (a 20° tilt held 20 s leaves 0.024° at 0.02). A zero taken in another attitude adds about k times 1 g, steady.
- **Roll caps it.** A transverse bias b fixed in a body rolling at ω traces a circle 2b/ω across: 0.32° per °/s of
  bias at one turn a second, 0.41° at 0.065 °/s/g and 20 g above 1 g. The tilt grows as k·v/g₀ only on flights that
  barely roll in the burn. A roll-axis term misstates the roll angle instead: 0.05 °/s/g over 300 m/s is 1.5°.
- **On the reading.** A tilt error δ on a climb tilted θ moves the distance flown by tan θ·δ: at 300 m/s, 0.4% at
  20° and 0.9% at 40° for 0.02 °/s/g; 1.3% and 2.9% for 0.065. The coast's windows, flown slower, carry less.

## 6. Levels for a synthetic gyro (Inference)

| Term | Level | Basis |
|---|---|---|
| Transverse g-sensitivity | fixed per board, random in direction: 0 to 0.065 °/s/g (median 0.02); 0.1 to stress | §4 |
| Roll-axis g-sensitivity | within about ±0.06 °/s/g | §4 |
| Zero | at 1 g along the axis; a zero in another attitude adds k times 1 g, steady | §5 |
| Vibration rectification | no level of its own: inside the pairs' term | §3, §4 |
| Resonance, 8 to 31 kHz (perhaps 1 to 3 kHz) | none; unbounded | §1, §2 |

## What this suggests

1. **M2.19a's synthetic gyro can take §6's levels** in place of the parent note's 0.004 to 0.1 °/s/g. By §5, at
   300 m/s and a 20° climb, the median board moves the distance 0.4% and the stress level 1.9%; slower windows less.
2. **More boards flown together would firm §4.** The 10 Mercury Rocketry exports (one flight with 4 boards) need a
   reader for their zero-filled pre-launch rows; two 100 Hz logs named for the Entacore AIM XTRA were not read.
3. **A bench run would bound what pairs can't see.** A board on a turntable arm, about 10 g at 0.25 m and 189 rpm,
   reads its own g-sensitivity, any share common to every board included, once runs with the board flipped cancel
   the 1,135 °/s spin's cross-axis share (1% of it is 11 °/s).

## Open questions

- A g-sensitivity common to every board in the rocket's frame (§4), and how a steady term splits from rectification.
- Whether a high-power motor puts vibration at 1 to 3 kHz or near 20 to 30 kHz: no kHz record of one in flight.
- Not reached (a browser or access needed): Bancroft and Lachapelle's filter for foot-mounted units at 5 to 10 g
  [B1] (closed; no coefficients in the abstract); the WVU thesis [B2] (HTTP 403; its abstract is about clipping); an
  ADI article on vibration in drone IMUs; TDK's MPU-6500, ICM-20602, ICM-20689, ICM-42605 and ICM-42686 sheets (HTTP
  503); a 2022 Auburn dissertation (embargoed); a REXUS vibration paper (bot wall).

## Sources

All read 2026-12-13; printed page numbers. NASA's reports are US government works, cached. Datasheets, articles and
papers are cited and cached privately, not copied; the PSAS notebook (no license) and Corvid paper are cited only.

- [D1] InvenSense MPU-6000/6050 PS Rev 3.2, p. 12; [D2] MPU-9250 PS Rev 1.0, p. 8; [D3] ICM-42688-P DS-000347
  Rev 1.6, pp. 11, 26–27; [D4] Bosch BMI088 rev 1.9, p. 10: the files the parent note cites. [D2] adds MPU-9150 PS
  Rev 4.3 and ICM-20948 Rev 1.3, p. 11 each: <https://cdn.sparkfun.com/datasheets/Sensors/IMU/MPU-9150-Datasheet.pdf>,
  <https://cdn.sparkfun.com/assets/7/f/e/c/d/DS-000189-ICM-20948-v1.3.pdf>
- [D5] Bosch Sensortec BMI160 (DS000-09) p. 10, BMI270 rev 1.6 p. 15, [D6] BMI088 flyer, under the folder
  <https://www.bosch-sensortec.com/media/boschsensortec/downloads/>: `datasheets/bst-bmi160-ds000.pdf`,
  `datasheets/bst-bmi270-ds000.pdf`, `product_flyer/bst-bmi088-fl000.pdf`
- [D7] ST datasheets, each at `https://www.st.com/resource/en/datasheet/<part>.pdf` (lsm6dsl, lsm6dsm, lsm6dso,
  lsm6dsox, lsm6dsr, lsm6dsv, lsm6dsv16x, asm330lhh; ism330dhcx DS13012 Rev 7, p. 11); LSM6DS3 from SparkFun's mirror.
- [A1] H. Weinberg, "Gyro Mechanical Performance: The Most Important Parameter", ADI MS-2158 (2011), pp. 1–5:
  <https://web.archive.org/web/2024/https://www.analog.com/media/en/technical-documentation/tech-articles/MS-2158.pdf>
- [A2] ST, TA0343, "Everything about STMicroelectronics' 3-axis digital MEMS gyroscopes", Rev 1 (2011), pp. 7,
  22–24, Figs. 23–24, third-party mirror. <https://www.elecrow.com/download/TA0343.pdf>
- [S1] Son et al., USENIX Security 2015, pp. 886–888; [S2] Tu et al., USENIX Security 2018, Tables 1–2, §4 (cited).
  <https://files.usenix.org/s3fs-public/cdn/sec15-paper-son-updated.pdf>, <https://arxiv.org/abs/1806.07558>
- [B1] Bancroft, Lachapelle, UPINLBS 2012, abstract, doi:10.1109/UPINLBS.2012.6409753; [B2] L. S. Hubbard, MS
  thesis, West Virginia University (2020), abstract <https://researchrepository.wvu.edu/etd/7814>
- [E1] NASA, *Sounding Rockets User Handbook* 810-HB-SRP (2015), Table 6.3.4-1, p. 94.
  <https://www.nasa.gov/wp-content/uploads/2023/09/sounding-rocket-program-handbook.pdf>
- [E2] A. N. Munson, Astrobee 1500 flight vibration, X-321-67-634 (1967), pp. iv, 2, 5, 11 (NTRS 19680009741); [E3]
  J. A. Nagy, G. L. Coble, Aerobee 150A flight vibration (1964), Summary, pp. 8, 13 (19640013111); [E4] J. A.
  Schoenster, NASA TN D-6517 (1971), pp. 1, 12–14 (19710028063): `ntrs.nasa.gov/api/citations/<id>/downloads/<id>.pdf`
- [E5] R. W. Stanfield, "Sounding Rocket Flight Vibration versus Reynold's and Strouhal Numbers", SAVE 2024, p. 3,
  Fig. 4: `SAVE-Conf-2024-L-002-Stanfield-Sounding-Rocket-Cross-Flow-Vibration-Manuscript-Rev-B.pdf` under
  <https://wwwcp.umes.edu/engineering/wp-content/uploads/sites/116/2025/10/>
- [E6] Portland State Aerospace Society, Launch-11 (2014), `vibration-environment.ipynb`.
  <https://github.com/psas/Launch-11/blob/gh-pages/data/analysis/vibration-environment.ipynb>
- [F1] B. Braun, J. Barf, M. Markgraf, EUCASS 2019-241, pp. 2, 4, 5, 11 <https://www.eucass.eu/doi/EUCASS2019-0241.pdf>;
  [F2] E. Shimane et al., *Trans. JSASS Aerospace Tech. Japan* 17(4), 421–426 (2019), pp. 423, 425
  <https://www.jstage.jst.go.jp/article/tastj/17/4/17_17.421/_pdf>
- [T1], [T7] as cited in the parent note; the collection's logs, measured 2026-12-13 with scripts kept privately.
