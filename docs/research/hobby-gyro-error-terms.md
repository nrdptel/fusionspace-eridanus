# The rate gyros in hobby flight computers: noise, bias, scale and mounting

This note sizes the errors of the rate gyros in the hobby flight computers whose logs carry three-axis body rates,
and how far the board sits off the rocket's axes, for the synthetic logs that will check the pitch-wavelength
reading, whose levels each need a source (increment M2.19a of
[ADR-398](../decisions/0398-the-2026-12-01-review-the-pitch-wavelength-held-to-the-gyro-logs-predictions-first.md)).
Datasheet terms are the makers' stated values, mostly typical; the lab tests cover one to 22 units of a part, none
in a motor's vibration; the field numbers come from the project's private log collection, measured 2026-12-13,
aggregates only ([ADR-151](../decisions/0151-hpr-sim-fixtures-joins-the-reference-library-as.md)).

**In short.**

- **Six boards log three-axis rates, at ±2,000 °/s where stated.** Blue Raven at 500 Hz; Altus TeleMega, EasyMega and
  EasyTimer v2 at 100 a second in ascent; CATS Vega at 100 Hz; Entacore AIM XTRA every 10 ms. Altus names MPU-6000,
  MPU-9250, BMX160 and BMI088 by revision, CATS the LSM6DSO32; Blue Raven's logs clip at an ST part's code limit.
- **The turn-on bias, ±0.5 to ±20 °/s by datasheet, is zeroed on the pad, and little grows back by apogee.** On 28
  quiet Blue Raven pads the logged offset is 0.007 °/s at the median. The logged board temperature moves 0.1 K or
  less at the median by apogee (3.4 K at most in 80 logs): under 0.011 °/s at 0.005 to 0.11 °/s per kelvin.
- **The boost is the larger bias.** The sheets that state a g-sensitivity give 0.1 °/s per g: 1 to 2 °/s in a 10 to
  20 g boost, 1° to 6° of tilt over a 1 to 3 s burn (**Inference**). One tested MPU-6050 showed under half that.
- **Scale and cross-axis act on the roll.** Scale runs ±0.3% to ±4.3% and cross-axis ±1% to ±2% where stated (two
  BMI160 axes read 6.0% high, 8.6% low): at 300 °/s of roll, 1 to 13 °/s of roll error, 3 to 6 °/s in pitch and yaw.
- **The board sits about 1.5° off the spin axis.** Over whole roll turns in the coast, the roll gyro sits 0.27° to
  3.47° off the spin axis on 23 of 24 logs (median 1.46°; one at 17.1°). At 300 °/s, 1.5° puts 7.9 °/s into the
  transverse axes, a line at the roll frequency once turned back through the roll. §5 sets a level for each term.

## 1. The boards that log body rates

| Board | Gyro part | Range | Logged at | Pad zero | Sources |
|---|---|---|---|---|---|
| Blue Raven | not named; ST by its clip (**Inference**) | ±2,000 °/s | 500 Hz | offsets updated before launch | [M1] |
| Blue Raven 2 | not named | 4,000 °/s | 500 Hz | not stated | [M2] |
| TeleMega v1, 2, 5; v3; v4; v6, 7 | MPU-6000; MPU-9250; BMX160; BMI088 | not stated | 100/s | at power-on | [M3] |
| EasyMega v1; v2; v3 | MPU-6000; MPU-9250; BMI088 | not stated | 100/s | at power-on | [M3] |
| EasyTimer v2 | BMI088 | not stated | 100/s (**Inference**) | at power-on | [M3] |
| CATS Vega | LSM6DSO32 | not stated | 100 Hz | once, after 10 s still | [M5] |
| Entacore AIM XTRA | not named | 2,000 °/s | every 10 ms | axis set after 5 s still | [M6] |

- **The Blue Raven's clip names its scale (Inference).** Its high-rate gyro channels saturate at 2,292 to 2,294 in 21
  of 35 files ([the log formats note](debrief-log-formats.md)). 32,767 counts of 70 m°/s is 2,293.7 °/s, ST's
  ±2,000 °/s setting [D5]; the BMI088 clips at 1,999.9 and the 16.4-counts-per-°/s parts at 1,998.0. With the
  board's ±32 g range the LSM6DSO32 fits; the Blue Raven 2's 4,000 °/s and 320 g fit ST's LSM6DSV320X [D6].
- **Zeroing, units and axes.** Blue Raven updates its gyro pad offsets periodically before launch [M1] p. 17, logs
  integers of °/s × 100 in the sensor's axes, and takes the rocket's axis from the first motion on the rail [M1]
  pp. 23–24. CATS calibrates once after its sensors read constant for 10 s, naming no gyro offset [M5]; Altus at
  power-on, naming no gyro [M3] pp. 7–8. Altus's CSV is in "standard units" [M3] p. 37 (three of its logs here clip
  at exactly 2,000, which fits °/s: **Inference**); its telemetry calls Y the spin axis, its table `gyro_x` roll [M4].
- **Others.** EasyTimer v1 carries a BMX160 but no storage [M3] p. 79. Fluctus has a ±2,000 °/s gyro but logs only
  the roll rate, at 50 Hz [M7]. Eggtimer Proton and MARSA54L carry no gyro [M8].

## 2. What the datasheets state

| Part | Turn-on bias | Bias with temperature | Scale, 25 °C | Scale with temperature | Cross-axis | g-sensitivity |
|---|---|---|---|---|---|---|
| MPU-6000 [D1] | ±20 °/s | ±20 °/s over 125 K | ±3% (limit) | ±2% | ±2% | 0.1 °/s/g |
| MPU-9250 [D2] | ±5 °/s | ±30 °/s over 125 K | ±3% | ±4% over 125 K | ±2% | not stated |
| BMX160 [D3] | ±3 °/s | 0.05 °/s/K | ±4.3% (limit) | ±0.02%/K | 2% (limit) | 0.1 °/s/g (limit) |
| BMI088 [D4] | ±1 °/s | 0.015 °/s/K | ±1% | ±0.03%/K | ±1% | 0.1 °/s/g (limit) |
| LSM6DSO32 [D5] | ±0.5 °/s | 0.01 °/s/K | ±0.5% | ±0.005%/K | not stated | not stated |
| LSM6DSV320X [D6] | ±1 °/s | 0.006 °/s/K | ±0.3% (preliminary, ±250 °/s) | ±0.007%/K | not stated | not stated |
| ICM-42688-P [D7] | ±0.5 °/s | 0.005 °/s/K | ±0.5% (tested) | ±0.005%/K | ±1.25% | not stated |

Typical values unless marked limit; "over 125 K" is the sheet's −40 to 85 °C. Noise densities are 0.005 °/s/√Hz
(MPU-6000, at ±250 °/s), 0.01 (MPU-9250), 0.007 (BMX160), 0.014 (BMI088), 0.0038 (both ST parts) and 0.0028
(ICM-42688-P): an angle random walk of 0.17 to 0.84 °/√h, the density times 60. One count at ±2,000 °/s is
0.061 °/s (16.4 counts per °/s) or 0.070 °/s on the ST parts. No ST or TDK temperature term is production-tested
(ST's come from a few samples) [D5]–[D7]; BMI088's bias is with offset cancellation off; BMX160's sheet is preliminary.

## 3. What tests and the logs measured

| Term | Part | Measured | Units | Datasheet | Source |
|---|---|---|---|---|---|
| Noise density | MPU-6050; BMI160 | 0.0091 to 0.010; 0.0046 to 0.0048 °/s/√Hz | 1; 2 | 0.005; 0.0069 | [T1]; [T3, T4] |
| Noise density | LSM6DSR | 0.0021 to 0.0035 °/s/√Hz | 8 | 0.005 | [T7] |
| Bias instability | MPU-6050, LSM6DSR, LSM6DSOX | 1.4 to 8.8 °/h | 1 to 8 | BMX160 3 °/h | [T1], [T7] |
| Bias at 21 to 26 °C | MPU-6050, 9 axes | −4.6 to 9.7 °/s; 0.06 to 2.2 °/s between runs | 3 | ±20 °/s | [T6] |
| Turn-on bias | MPU-9250; BMI160 | −2.3 to 0.6 °/s; 0.4 to 1.6 °/s | 1; 1 | ±5; ±3 °/s | [T5]; [T3] |
| Bias, run to run | BMI088 | 0.0012 to 0.015 °/s | 6 | not stated | [T2] |
| Bias with temperature | MPU-6050, 9 axes | 0.0009 to 0.111 °/s/K, median 0.015 | 3 | ±20 °/s over 125 K | [T6] |
| Scale error | MPU-9250 | read 0.65% low, 0.45% high, 0.50% high | 1 | ±3% | [T5] |
| Scale error | BMI160 | read 6.0% high, 8.6% low, 1.6% low | 1 | ±4.3% to ±4.6% (BMX160) | [T3] |
| g-sensitivity | MPU-6050 | 0.04 °/s/g at most (unit unstated) | 1 | 0.1 °/s/g | [T1] |
| Vibration | LSM6DSR | within ±0.025 °/s at 4 g, 100 Hz | 22 | not stated | [T7] |

- **Inside the limits, but two BMI160 axes.** Biases sit in their sheets' loose tolerances; two BMI160 scales don't.
  The MPU-6050 rows are this note's fits to chamber data on three chips from −18 to 72 °C [T6] (heating and cooling
  differ by up to 1.0 °/s; the record doesn't say whether runs were separate power-ups). The BMI088s were repackaged
  on a heated glass platform [T2]; the ST rows are the maker's lab [T7]; the MPU-6050's g-sensitivity is a static
  four-position test. No test showed clipping; ST says its I3G4250D holds full scale (LSM6 too: **Inference**).
- **Logged on the pad (Blue Raven).** All 34 high-rate logs start 2.0 s before liftoff. Over the 1.7 s ending 0.3 s
  before it, 28 are quiet (rms under 2 °/s an axis; 0.03 to 1.7, median 0.23, sway included); their 84 axes read a
  mean of 0.007 °/s at the median and 0.31 °/s at most, so the logged rates are zeroed (**Inference**).
- **Logged in flight: the board's temperature.** From liftoff to apogee (8 to 41 s) it moves 0.06 K at the median in
  43 Blue Raven logs and 0.1 K in 37 Altus logs, each one count of the logged reading (0.1 °F, 0.1 °C); three in
  four move 0.3 K or less, 2 of 80 over 3 K (3.4 K at most). It is a board sensor's reading, not the gyro die's.

## 4. How far the board sits off the airframe's axes

**Published.** A production car's IMU sat at roll −0.31°, pitch 1.18° and yaw 0.10° (one unit, against an INS); its
authors expect 2° to 3° in mass production, without data [V1]. The CAPER sounding rocket (1999) held its sun sensor
to about 1° and its magnetometer to ±1°, and its flight fit needed 2.1° on one boresight [V2]. No hobby or student
rocket measurement was found. Blue Raven accepts any mounting [M1] p. 6; AltOS takes the board's axis for the
rocket's, its one setting antenna fore or aft [M3] §12.6.16.

**Measured on the collection (the spin method).** Over each whole roll turn in the coast (roll steady to 25% at
100 °/s or more, no channel past 1,950 °/s, transverse swing under half the roll), the angle is the arctangent of
the mean transverse rate over the mean roll rate, a log's value its turns' median; whole turns cancel a rate fixed
in space. The coast ends when deceleration falls under 0.1 g, set after looking (turns near apogee read up to 13°).

| Spin method | Logs | Groups | Median (°) | Range (°) |
|---|---:|---:|---:|---:|
| Blue Raven, 500 Hz | 16 | 8 airframes | 1.46 | 0.27 to 17.1 |
| Altus Metrum, 50 to 100 Hz | 8 | 5 units | 1.81 | 0.61 to 3.47 |
| Both | 24 | 13 | 1.46 | 0.27 to 17.1 |

- **Spread.** Of the 24, 7 are 1° or less, 16 are 2° or less, and 23 lie between 0.27° and 3.47°; the 17.1° board's
  boost accelerometer agrees within 2.1°. Five flights of one airframe give 1.70°, each axis within 0.25° (sd) and
  the directions within 21°; five of another give 0.91°, within 0.42°.
- **What it includes.** The gyro's cross-axis term (1% to 2% is 0.6° to 1.1°), the coning of a rolling rocket at a
  body-fixed trim (median 0.56° in the coast, [the coast angle note](coast-steady-angle-of-attack.md)) and a residual
  bias (0.5 °/s is 0.2° at 140 °/s) read as tilt; a synthetic gyro needs that sum. Ending the coast at 0.3 g moves the
  Blue Raven median to 1.23° (12 logs). 18 of 34 Blue Raven logs and 12 of 20 Altus flights had no qualifying turn.
- **The boost accelerometer reads more:** 1.92° on 21 Blue Raven logs and 1.21° on 12 Altus logs, with directions
  spread over 154° on four of the five flights above. Thrust misaligned by δ = 0.1° to 1.5°
  ([that note](hobby-thrust-misalignment.md)) and trimmed by the fins tilts the boost's force by δ(l/s − 1): 0.3° to
  4.8° at the note's l/s ≈ 4.2, lever arm over static margin (**Inference**).

## 5. Levels for a synthetic gyro (Inference)

| Term | Level | On a flight | Basis |
|---|---|---|---|
| Sample rate | 500 Hz; 100 Hz; 15 to 30 Hz; under 15 Hz | ADR-398's levels | §1 |
| White noise | 0.0028 to 0.014 °/s/√Hz by part; up to twice the sheet | 0.03 to 0.14 °/s rms in 100 Hz | §2, §3 |
| Bias at liftoff | zero within 0.01 °/s at the median, 0.31 °/s at most | none | §3 |
| Bias drift | 0.005 to 0.11 °/s/K over 0.1 K (median) to 3.4 K; wander 1.4 to 8.8 °/h | under 0.4 °/s | §2, §3 |
| Bias in boost | 0.004 to 0.1 °/s per g of thrust | up to 2 °/s; up to 6° of tilt in 3 s | §2, §3 |
| Scale | each axis within its part's tolerance; a tail to 9% | 1 to 13 °/s at 300 °/s | §2, §3 |
| Mounting, cross-axis | 1.5°; 0.27° to 3.5° on 23 of 24; rarely 17°; fixed per board | 7.9 °/s at 300 °/s | §4 |
| Range | clips without wrapping at 2,293.7 °/s (ST) or 1,998 to 2,000 °/s | the fast rollers | §1, §3 |

## What this suggests

1. **M2.19a's synthetic gyro can take §5's levels;** the weakest are the g-sensitivity and the ST parts' scale.
2. **The reading should take out the body-frame mean of the transverse rates over whole roll turns before turning
   them back through the roll** (**Inference**). Mounting, cross-axis and residual bias are steady in the body; turned
   back, they become a line at the roll frequency, 7.9 °/s at 1.5° and 300 °/s, above the swing of 1 to 3 rms (°/s if
   that is the file's unit) in [the one coast looked at](pitch-wavelength-from-gyro-logs.md). ADR-398 refuses a roll
   near the swing's frequency, not a roll line far from it that outgrows the swing.
3. **The boost's tilt error belongs in the reading's interval.** 3° of tilt moves the distance by 2% at a 20° climb and
   4.5% at 40° (**Inference**), as large as the few percent the reading aims for.
4. **A bench test of a Blue Raven and a TeleMega** (six positions, a turntable) would size their scale and cross-axis.

## Open questions

- Which part the Blue Raven carries; whether Altus and CATS zero the gyro (the Altus logs here have no quiet pad);
  the pad wait's temperature change, which a board zeroed once at power-up carries.
- g-sensitivity and vibration rectification at 10 to 20 g. Not read: Bancroft and Lachapelle's IEEE paper; a West
  Virginia University thesis on saturated gyros (HTTP 403); TDK's forum on the ICM-42688-P (HTTP 503).
- What tilted the 17.1° board, and how chip, board and sled share the 1.5°: no measured tilt of any was found. By
  geometry, a 150 mm sled with its ends 0.5 mm off center in opposite directions tilts 0.38°.

## Sources

All read 2026-12-13; manuals and datasheets are cited and cached privately, not copied. Printed page numbers.

- [M1] Featherweight, *Blue Raven User's Guide* (2026-05-12), pp. 6, 17, 18, 22–24.
  <https://www.featherweightaltimeters.com/uploads/1/0/9/5/109510427/blue_raven_users_manual_2026may12.pdf>
- [M2] Featherweight, Blue Raven page. <https://www.featherweightaltimeters.com/blue-raven-altimeter.html>
- [M3] Altus Metrum, *The Altus Metrum System* v1.9.22.2 (2025), CC BY-SA 3.0, pp. 7–8, 37, 43, 77–79, §12.6.16
  <https://altusmetrum.org/AltOS/doc/altusmetrum.pdf>; [M4] *AltOS Telemetry*, §2.3, Tables 4–5
  <https://altusmetrum.org/AltOS/doc/telemetry.html>
- [M5] CATS, arXiv 2511.04725, CC BY 4.0, §2.1–2.4, and its user manual (2026-09-18) <https://catsystems.io/manual>
- [M6] Entacore, *AIM XTRA & BASE Manual 4.x.x* (2025-02-02), pp. 2, 20, 35–36 <https://downloads.entacore.com/aimxtra/>
- [M7] Silicdyne, *Fluctus Full Documentation* v1.7b (2025), pp. 18, 26–27
  <https://silicdyne.net/resources/docs/fluctus_fulldoc_v1_7b_EN.pdf>
- [M8] Eggtimer Rocketry, *Proton User's Guide* 2.01C, pp. 2–4 <https://eggtimerrocketry.com/>; MARSA54L manual v1.4.
- [D1] InvenSense, MPU-6000/6050 PS Rev 3.2, §6.1 p. 12
  <https://alliance.seas.upenn.edu/~medesign/wiki/uploads/Guides/MPU6050_datasheet.pdf>
- [D2] InvenSense, MPU-9250 PS Rev 1.0, Table 1 p. 8; [D3] Bosch Sensortec, BMX160 rev 1.1, Table 3 pp. 9–10.
  <https://cdn.sparkfun.com/assets/learn_tutorials/5/5/0/MPU9250REV1.0.pdf>,
  <https://cdn.sparkfun.com/assets/2/2/8/7/d/BMX160_datasheet.pdf>
- [D4] Bosch Sensortec, BMI088 rev 1.9, Table 5 pp. 10–11
  <https://www.bosch-sensortec.com/media/boschsensortec/downloads/datasheets/bst-bmi088-ds001.pdf>
- [D5] ST, LSM6DSO32 DocID032891 Rev 1, Table 3 pp. 25–26 <https://www.st.com/resource/en/datasheet/lsm6dso32.pdf>;
  [D6] LSM6DSV320X DS14623 Rev 3, Table 3 pp. 12–13 <https://www.st.com/resource/en/datasheet/lsm6dsv320x.pdf>
- [D7] TDK InvenSense, ICM-42688-P DS-000347 Rev 1.6, Table 1 p. 11, from a third-party mirror.
  <https://pcbsync.com/wp-content/uploads/2026/07/ICM-42688-P-Datasheet-TDK.pdf>
- [T1] Rudyk et al., *Sensors* 20(17):4841 (2020), CC BY 4.0, pp. 7, 9, 11 <https://www.mdpi.com/1424-8220/20/17/4841>;
  [T2] Din et al., *Sensors* 23(1):256 (2023), CC BY, Table 2 p. 10 <https://www.mdpi.com/1424-8220/23/1/256>
- [T3] Schubert et al., "The TUM VI Benchmark", arXiv 1804.06120, pp. 4, 6, and the dataset's calibration page
  <https://cvg.cit.tum.de/data/datasets/visual-inertial-dataset>; [T4] Klenk et al., "TUM-VIE", arXiv 2108.07329,
  p. 5; [T5] Wang et al., "An Efficient Calibration Method for Triaxial Gyroscope", arXiv 2103.11096, Table III p. 7.
- [T6] Maton, Economou, Galvão Wall, Khan, Cooper, *Low-cost IMU Sensor Temperature Humidity Zero Bias Data*,
  Cranfield University (2024), three MPU-6050s, CC BY 4.0. <https://doi.org/10.17862/cranfield.rd.24291112>
- [T7] ST Community answers by ST staff: LSM6DSR bias stability (2020-09-22, 2021-01-07), LSM6DSOX (2020-04-22),
  I3G4250D past full scale (2021-12-02). <https://community.st.com/mems-sensors-48>
- [V1] Rodrigo Marco et al., *Sensors* 21(1):7 (2020), CC BY 4.0, §1, Tables 1, 3, 5, doi:10.3390/s21010007;
  [V2] Psiaki, Klatt, Kintner, Powell, "Attitude Estimation for a Flexible Spacecraft in an Unstable Spin", pp. 11,
  13, 16 <https://gps.mae.cornell.edu/sound_rock_att.pdf>
- The collection's logs, counted and measured 2026-12-13 (§3, §4) with scripts kept in the project's private cache.
