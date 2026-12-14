# Gyro bias against board tilt, and the bias a power-up zero leaves

How much of the 1.46° that [hobby-gyro-error-terms](hobby-gyro-error-terms.md) §4 reads as a hobby flight computer's
tilt off the spin axis is leftover gyro bias, and how far does the bias move over the pad wait on a board that zeroes
its gyro once at power-up? Both set levels for the synthetic gyro logs of increment M2.19a
([ADR-398](../decisions/0398-the-2026-12-01-review-the-pitch-wavelength-held-to-the-gyro-logs-predictions-first.md),
the pitch wavelength read from gyro logs; [#1710](https://github.com/nrdptel/fusionspace-eridanus/issues/1710) asks
whether each term is zero in the mean). Sources: the private log collection, measured 2026-12-14, aggregates only
([ADR-151](../decisions/0151-hpr-sim-fixtures-joins-the-reference-library-as.md)); public TeleMega telemetry
captured on the pad; makers' manuals; datasheets. **Inference** marks this note's own reasoning and arithmetic.

**In short.**

- **A fit across roll rates does not separate bias from tilt on these logs.** A tilt's transverse rate grows with
  roll and a bias's does not, so a line through a coast's turns should cross at the bias. On 10 Blue Raven logs that
  intercept is 0.95 to 6.0 °/s (median 2.3) and moves 1.4 to 16 °/s with the slope's model: the tilt-like ratio
  drifts 0.10° to 0.40° in each coast, and a 0.1° drift fakes 0.3 to 1.6 °/s. On 7 Altus logs it is noise.
- **Two boards on one flight bound their relative bias instead** (the rocket's motion, and any bias both share,
  cancel): 0.021 to 0.29 °/s over the coast (7 pairs, 4 flights), 0.008 to 0.081 °/s on the pad (8 pairs, 5 flights).
- **So the 1.46° is tilt-like, not bias:** a 0.3 °/s bias moves the median to 1.36° to 1.57°. Besides the mounting
  it holds a coning part that moves by tenths of a degree in a coast and about 0.3° between flights of one airframe.
- **A power-up zero leaves about 0.04 °/s at liftoff.** On six public TeleMega pad records (four boards, raw gyro at
  1 Hz) the bias moved a median 0.036 °/s an axis (18 axes, 0.20 at most) from the first still minute to liftoff, as
  the board warmed 0.6 to 3.4 K; the pads lasted 5 to over 20 minutes. That is five times the 0.007 °/s a Blue
  Raven's re-zeroed pad leaves at the median, inside the 0.31 °/s it leaves at most.
- **When Altus and CATS take the gyro's zero is not documented.** Altus calibrates at power-on and records an offset
  its ground software subtracts, on one flight not the pad's mean; CATS calibrates once, naming only the accelerometer.

## 1. The fit across roll rates

**Method.** The coast's whole roll turns are found by the parent's rules, unchanged; its per-log angles reproduce
(pooled median 1.467°). Each turn's mean transverse rate m is fitted against its mean roll rate p as m = a·p + b. The
slope a is the tilt-like term: mounting, cross-axis, and the coning of a body turning about its flight path at a fixed
trim, which also scales with the roll (**Inference**). The intercept b, steady in the body, is a bias. Sigma is the
larger of the residual-based error and a bootstrap over turns. Rules set before the first fit: at least 5 turns, the
fastest at least 1.5 times the slowest, and b's sigma at most 0.25 °/s.

| Coast turns, 0.1 g end | Blue Raven, 500 Hz | Altus Metrum, 50 to 100 Hz |
|---|---|---|
| Logs with coast turns; fitted | 16; 10 | 8; 7 |
| Roll-rate spread, fastest over slowest | 1.88 to 10.4 (median 5.5) | 1.71 to 3.40 (median 2.2) |
| Slope, as an angle | 0.42° to 2.56° (median 0.94°); sigma, median 0.08° | sigma 0.17° to 4.2° (median 1.06°) |
| Intercept, both axes | 0.95 to 6.0 °/s (median 2.3) | 0.7 to 70 °/s (median 20) |
| Intercept's sigma | 0.20 to 1.55 °/s | 0.74 to 22 °/s |
| Intercept's move across six models | 1.4 to 16 °/s (median 6.2) | 4 to 414 °/s |
| Ratio m/p, first third of turns to last | moves 0.10° to 0.40° (median 0.17°) | moves 0.08° to 6.5° (median 1.5°) |

- **Only one log meets the third rule;** the other nine Blue Raven sigmas are 0.29 to 1.55 °/s. The Altus intercepts
  sit at their zero-truth level at the median (with no bias, a two-axis |b| reads 1.18 sigma).
- **The intercept depends on the slope's model, so it is not a bias.** Five models add the deceleration, a slope
  drifting in time, tied to the drag or linear in |p|, or cut turns under 200 °/s; a bias would not move between them.
- **Checked against truth.** A tilt (0.5°, 1.5°, 3°) or bias (0.05, 0.2, 0.5 °/s) added to the 17 logs comes back
  exactly (a check of code and signs). A slope drifting 0.1° in time fakes 0.30 to 1.55 °/s of intercept on Blue Raven,
  0.10 to 1.51 on Altus; resolving 0.05 °/s would need the drift under about 0.005° (**Inference**).
- **The other confounds are small.** As a third term the deceleration takes 0.28 to 4.6 °/s/g, 2.8 to 46 times the
  sheets' 0.1 °/s/g limit and over the ≤0.02 boards flown together allow
  ([g-sensitivity note](gyro-g-sensitivity-in-boost.md)): it soaks up the drift. Injected at 0.02 °/s/g, the g term
  moves b by 0.043 °/s at most; a 2 °/s rate fixed in space (the pitch-over) by 0.013 to 0.26 °/s.
- **One airframe's five Blue Raven flights.** The slope runs 0.55° to 1.28°, each axis varying 0.36° and 0.29° (sd)
  between flights, far more than its sigma. On one axis four of five intercepts are negative (weighted mean
  −2.7 ± 0.5 °/s), which a pad zero leaving 0.01 °/s (the parent's §3) cannot carry from flight to flight; the
  airframe's own flight can (**Inference**: five flights, perhaps not one board).
- **What drifts (Inference):** a trim or coning angle that changes as the rocket slows. Pairs show no such offset
  (§2), but they flew slower-rolling flights with no single-board fit, so the cancelling is not shown directly.

## 2. Two boards on one flight

Five flights carried 2, 4, 3, 2 and 2 boards (matched by burn time within 0.06 s, median boost acceleration within
5% and roll rates correlated above 0.95). With time and axes aligned, the difference of two boards' transverse rates
is fitted over the coast in the same form and averaged over the quiet pad, leaving relative tilt and relative bias.

| Pairs | Flights | Coast roll, median | Pad offset | Coast offset | Relative tilt |
|---|---:|---|---|---|---|
| Blue Raven against Blue Raven | 2 | 5 and 47 °/s | 0.008, 0.069 °/s | 0.034, 0.16 °/s | 2.44°, 1.56° |
| Altus against Blue Raven or its format | 3 | 5 to 293 °/s | 0.044 to 0.081 °/s | 0.021 to 0.29 °/s | 0.59° to 3.08° |
| Altus against Altus | 1 | 986 °/s | 0.062 °/s | not usable (20 Hz) | – |

- **The offsets are small.** Over the coast 3 of 7 pairs are within 1 sigma of zero on both axes; the other four sit
  1.2 to 2.7 sigma off, one (0.15 °/s) past 2 sigma on both. On the pad, Altus minus Blue Raven (0.044 to 0.081 °/s,
  5 pairs, 3 Altus units) is about the noise of a 0.1 to 0.2 s mean (**Inference**): these Altus boards start within
  about 0.1 °/s of a board zeroed on the pad.
- **Alone, a short pad window misleads.** Over the 0.09 to 0.23 s an Altus log holds before motion, Altus logs read
  0.145 °/s at the median against a Blue Raven's 0.059. On one flight the Blue Raven reads 0.31 °/s and two Altus
  boards 0.30 and 0.27, but their differences only 0.08 and 0.07: pad sway, seen by all three.
- **§1's single-board intercepts are an order larger,** as a rocket-motion term predicts (**Inference**; the pair
  flights roll slower). A bias the same on both boards cancels, likelier for two boards of one make.
- **The parent's 1.46° restated (Inference).** A bias bound B moves a log's angle by at most B over its slowest turn.
  At 0.1 °/s (the pad pairs) each moves 0.047° at most and the median lies within 1.43° to 1.50°; at 0.3 °/s (the
  largest coast pair) 0.142° and 1.36° to 1.57°; at 1.0 °/s, a stress case, 0.47° and 1.16° to 1.81°.

## 3. When each board zeroes its gyro

- **Altus (TeleMega, EasyMega, EasyTimer v2).** Startup mode is "Calibrating sensors, detecting orientation" [A1] p. 7;
  the gyro is not named. Since v1.6 the logs record "all 32 bits of gyro calibration data", which "fixes computation of
  the gyro rates in AltosUI" [A1] p. 121; AltOS stopped re-zeroing the accelerometer on the pad in 1.3.1 [A1] p. 130.
  The ground telemetry packet carries the raw gyro and a temperature once a second [A2] §2.3, Table 5.
- **CATS Vega** calibrates "only once, as soon as no motion is detected after startup", when the gyro and
  accelerometer read constant for 10 s [C1], [C2] §2.4; its manual's sensor calibration names linear acceleration
  only [C1].
- **Entacore AIM XTRA** sets its axis after 5 s still in launch position and asks for at least 5 minutes before launch,
  for the GPS [E1] pp. 33, 35–36; **Fluctus** takes its tilt from gravity on the ground, then integrates the gyro [F1]
  pp. 19, 24. Neither documents a gyro offset. **Blue Raven:** "accelerometer and gyro pad offsets are periodically
  updated" before launch [B1] p. 17.
- **One flight's offset (Inference).** The pad packets read −1.1 to +1.8 °/s on the axes, steady to a count for 20
  minutes: raw. On one public flight with both telemetry and its log's AltosUI export, the two match sample for
  sample at 16.384 counts per °/s; the export subtracts 0.72, 0.10 and 0.01 °/s. On the roll axis the whole pad
  averages 0.29 °/s, 10 sigma from the 0.72, so the offset comes from a shorter window: one at power-up and one in
  the last 30 s fit equally. Altus states its tilt errs by under 0.2° a second [A1] p. 43.

## 4. How far the bias moves over a pad wait

**Measured on TeleMega telemetry.** The public `.telem` captures hold the raw gyro and the packet's temperature at
1 Hz, decoded from the published tables [A2] (no AltOS code opened). Each still 60 s block (orientation steady to 1°)
gives an axis value; the change is the last block's minus the first's.

| Record | Gyro | Power-up to liftoff | Warming | Still span; its warming | Largest axis change |
|---|---|---|---|---|---|
| A1 [R2] | InvenSense | 12.9 min | +5.3 K | 11 min; +2.3 K | 0.20 °/s (sway ±0.27); others 0.04 or less |
| A2, A3 [R2] (A1's) | InvenSense | ≥18.9, ≥21.9 min | ≥+2.3, ≥+2.9 K | 15, 20 min; +2.2, +2.6 K | 0.08, 0.07 °/s |
| C1 [R4] | InvenSense | pad only, 11.9 min | +2.3 K | 9 min; +1.5 K | 0.09 °/s |
| D1 [R5] | BMI088 | 15.3 min | +4.0 K | 14 min; +3.4 K | 0.06 °/s |
| E1 [R5] | BMI088 | 6.9 min | +1.1 K | 5 min; +0.6 K | 0.12 °/s |

- **Small changes.** Over these 18 axes the change is 0.036 °/s at the median and 0.20 at most; 17 of 18 are
  0.12 °/s or less, none more than 2.4 standard errors from zero. Of three more records, one (B1 [R3], 5.1 minutes,
  +1.2 K) has no still block and stays within ±0.2 °/s; one ends in motion before launch; one reads stuck values.
- **Against temperature,** every axis resolved to 0.015 °/s/K has a slope within ±0.022 °/s/K (none past 1.7 SE),
  near a chamber-tested MPU-6050's median 0.015 [T6] and the BMI088 sheet's 0.015 typical [D4].
- **Between power-ups it moves more.** One board's three pads start up to 0.3 °/s apart on an axis, each steady
  within its pad: a zero is needed every power-up, and over one pad wait it moves little (**Inference**).
- **The pad warms.** Seven of eight records were still warming at liftoff (0.06 to 0.24 K a minute); the first
  minute after power-up added 0.5 to 2.5 K on three of four records. Team-built boards' long pads warmed 2.2 to 13.1 K
  ([altimeter-bay-temperature](altimeter-bay-temperature.md) §4). No commercial log here holds 2 s of pad.

**From the datasheets (Inference):** the pad's warming times each part's tempco, the "over 125 K" limits read as a
slope (an upper estimate). No lab test of a BMI088, BMX160 or LSM6DSO32 tempco or warm-up was found.

| Part (boards) | Tempco, °/s/K | Over 1.1 to 5.3 K | Over 13.1 K |
|---|---|---|---|
| LSM6DSO32 (CATS Vega) | 0.01 typical [D5] | 0.011 to 0.053 °/s | 0.13 °/s |
| BMI088 (TeleMega v6, v7; EasyMega v3; EasyTimer v2) | 0.015 typical [D4] | 0.017 to 0.080 °/s | 0.20 °/s |
| BMX160 (TeleMega v4) | 0.05 typical [D3] | 0.055 to 0.27 °/s | 0.66 °/s |
| MPU-6000 (TeleMega v1, v2, v5; EasyMega v1) | ±20 °/s over 125 K, about 0.16 [D1] | 0.18 to 0.85 °/s | 2.1 °/s |
| MPU-9250 (TeleMega v3; EasyMega v2) | ±30 °/s over 125 K, about 0.24 [D2] | 0.26 to 1.27 °/s | 3.1 °/s |
| Measured TeleMegas (above) | under 0.022 | under 0.12 °/s | under 0.29 °/s |

**What it does to attitude (Inference).** Unrolled, a transverse bias b tilts the attitude by b·t: 0.036 °/s is 0.36°
to 1.4° over 10 to 40 s, 0.2 °/s 2° to 8°. Rolling at ω holds it to a circle 2b/ω across (0.011° at one turn a
second, [gyro-g-sensitivity-in-boost](gyro-g-sensitivity-in-boost.md)); on the roll axis it all goes into the roll.

## 5. Levels for a synthetic gyro (Inference)

These replace two rows of [hobby-gyro-error-terms](hobby-gyro-error-terms.md) §5. Each bias is zero in the mean
over flights but not within one, where each axis holds its own signed value (#1710).

| Term | Level | Basis |
|---|---|---|
| Bias at liftoff, zeroed on the pad | 0.007 °/s at the median, 0.31 at most | parent §3 |
| Bias at liftoff, zeroed at power-up | 0.04 °/s at the median, 0.2 at most; by sheet 0.01 to 1.3 °/s | §4 |
| Mounting and coning | 1.5° (0.27° to 3.5°), under 0.15° of it bias; drifts 0.1° to 0.4° in a coast | §1, §2 |

## What this suggests

1. **M2.19a can take §5's levels:** about 0.04 °/s an axis at liftoff on a once-zeroed board, and no bias to take
   out of the mounting angle.
2. **The reading's body-frame mean should be taken over short windows** (**Inference**). The parent's suggestion 2
   removes a steady body-frame rate before turning the axes back through the roll; that rate drifts by tenths of a
   degree through a coast, which at 300 °/s leaves 0.5 to 2 °/s at the roll frequency.
3. **Don't fit a bias from one board's turns.** A re-zeroed board's pad window, or a second board on the same
   flight, bounds it; the single-board intercept measures the rocket.

## Open questions

- When AltOS takes the gyro offset, power-up or refreshed on the pad: each public TeleMega flight with both a pad
  capture and its log's export would pin it, as one nearly did in §3. Whether CATS zeroes its gyro at all.
- What makes the tilt-like ratio drift within a coast. A coning model against speed, fitted with b, might resolve a
  bias near 0.3 °/s on the best Blue Raven logs; a flight whose roll reverses would settle it directly.
- A lab tempco or warm-up curve for the BMI088, BMX160 or LSM6DSO32; the gap from board to die temperature; which
  InvenSense part the telemetry boards carry (16.384 counts per °/s was checked only on a BMI088 board).

## Sources

Read 2026-12-14; manuals and datasheets are cited and cached privately, not copied. Printed page numbers.

- [A1] Altus Metrum, *The Altus Metrum System* v1.9.22.2 (2025), CC BY-SA 3.0, pp. 7, 43, 121, 130.
  <https://altusmetrum.org/AltOS/doc/altusmetrum.pdf>; [A2] *AltOS Telemetry* (2025), CC BY-SA 3.0, §2.3,
  Tables 1, 4–6 <https://altusmetrum.org/AltOS/doc/telemetry.pdf>
- [B1] Featherweight, *Blue Raven User's Guide* (2026-05-12), pp. 17, 24.
  <https://www.featherweightaltimeters.com/uploads/1/0/9/5/109510427/blue_raven_users_manual_2026may12.pdf>
- [C1] CATS, *User Manual* (2026-09-18), "Configurable Actions & Finite State Machine", "Mounting", "Calibration
  of Sensors" <https://catsystems.io/manual>; [C2] Binz, Stojoski, Jost, arXiv 2511.04725, CC BY 4.0, §2.4.
- [E1] Entacore, *AIM XTRA & BASE Manual 4.x.x* (2025-02-02), pp. 33, 35–36 <https://downloads.entacore.com/aimxtra/>;
  [F1] Silicdyne, *Fluctus Full Documentation* v1.7b (2025), pp. 19, 24
  <https://silicdyne.net/resources/docs/fluctus_fulldoc_v1_7b_EN.pdf>
- [D1]–[D5] the MPU-6000, MPU-9250, BMX160, BMI088 and LSM6DSO32 datasheets, and [T6] Maton et al., Cranfield
  University (2024), three MPU-6050s in a chamber: as cited in [hobby-gyro-error-terms](hobby-gyro-error-terms.md).
- [R2] AIAANortheastern/KarmanSims @`0d4e22e783be`; [R3] Maeswoon/UNHSEDS @`3374f721ba07`; [R4]
  lunng/HART_CS_2020 @`ad0843c8c9c9` (MIT); [R5] Mines-Rocketry-Club/JEFF-modular-rocket-system @`9459442b63a1`,
  with its flight 5's AltosUI export. R2, R3 and R5 carry no license: statistics only. Paths as in
  [pad-noise-long-records](pad-noise-long-records.md). The collection's logs: measured 2026-12-14, scripts private.
