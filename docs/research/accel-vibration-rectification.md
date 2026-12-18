# How far vibration shifts a hobby logger's accelerometer zero in boost and coast

This note sizes the zero shift vibration puts on hobby flight computers' accelerometers in boost and coast, and asks
whether it makes the gap by which a Blue Raven read less deceleration than a TeleMega in one supersonic coast,
0.23 g early and 0.1 g late ([accel-scale-at-boost-logs](accel-scale-at-boost-logs.md) §4). It builds on
[accel-bias-after-pad-zero](accel-bias-after-pad-zero.md) (offsets), [accel-scale-at-boost](accel-scale-at-boost.md)
(scale) and [gyro-g-sensitivity-in-boost](gyro-g-sensitivity-in-boost.md) §3 (boost vibration). Sources: makers'
sheets, papers, handbooks, flight reports, 500 Hz logs. **Inference** marks this note's arithmetic. Read 2026-12-17.

**In short.** Vibration rectification is very unlikely to make the 0.1 g: on the one flight with a reference aboard,
the gap holds where the vibration has died away. Left open: vibration above 250 Hz from a source that doesn't follow
q, and the Blue Raven part's own K2 and resonance, which no sheet bounds.
- **Makers (§2, §3).** No sheet of 11 hobby parts states a rectification figure, a shift after shock or a sensitivity
  that differs by sign. Their typical nonlinearity bounds a static K2, away from resonance, at 25 µg/g² to 6.7 mg/g²
  by part; the LSM6DSO32 and LSM6DSV320X state none. Other parts' makers state 0.17–1.3 mg/g² (ADXL357: < 1.8).
- **Vibration (§4, §5).** 47 logs at 500 Hz, per axis, 15–250 Hz: boost 0.29 g rms axial, 0.32 lateral (medians);
  coast 0.015 and 0.042 subsonic, 0.018–0.061 and 0.039–0.124 supersonic (5 public logs), about as q^0.85 in a coast.
- **Shift (§6, Inference).** At the largest stated K2, 1.3 mg/g²: about 1 mg at most in any coast logged, 18 mg in
  the most violent boost, 0.21 g at NASA's level-two test level and 0.23 g under max-q buffeting, with the part's sign.
  Clipping pulls toward zero, the gap's sign, but a ±32 g part needs 13.5–15.5 g rms for 0.1 g in coast.
- **The gap (§6).** On P8 it grows at 0.08–0.12 g in the late coast, below 10 kPa of q and 0.008 g² of in-band power.
  Anywhere in the coast, rectification would need about 67 times the largest stated K2 even with 80% of the rms out of
  band; a coast gain gives 0.01 g late. An offset between the boards fits; its cause is open.

## 1. How vibration moves a zero

- **Quadratic term.** An output K0 + K1·a + K2·a² averages vibration to K2·a_rms², fitted on a shaker by IEEE 1293's
  method [N1] p. 2, [N5], with K2's sign (part and axis). Cross-axis terms "can be very large" in pendulous designs
  [N4]; no hobby sheet bounds them.
- **Clipping.** A steady input uses up range on one side: ADI's simulated ±2 g sensor in a +1 g field shifts nothing at
  0.3 g rms and about −100 mg at 1 g rms [N1] p. 1, Fig. 1. A saturating output's mean moves at slope 1 − P(clip), so
  the shift points toward zero, roughly a gain short by the clipped share: a coast at −2.5 to −5 g reads *less*
  deceleration, a late coast near 0 g almost none (**Inference**).
- **Resonance** multiplies nearby vibration by Q, and K2 rises near it [N1] Fig. 3, [N2] §4.2. **Aliasing** acts as a
  bias over a 20–30 s coast only within about 0.05 Hz of a sample-rate multiple, with a random sign (**Inference**).
- **A 500 Hz log** sees vibration below 250 Hz and its own full-scale samples. It can't see vibration above 250 Hz, a
  resonance, or clipping ahead of a part's digital filter, which leaves a smooth trace with its mean moved.

## 2. What the makers state

| Part [ref] | Range | Zero-g stated | Filter before output | Resonance | NL → K2 bound |
|---|---|---|---|---|---|
| ADXL375 [D1] | ±200 g (±180 min) | ±0.4 typ, ±6 g max | ODR/2; analog AAF n.s. | n.s. | ±0.25%: ≤25–50 µg/g² |
| ADXL377 [D2] | ±200 g | 1.4–1.6 V (±15 g) | 1.0–1.3 kHz, user RC | 16.5 kHz | ±0.5%: ≤62–123 µg/g² |
| H3LIS331DL [D3] | ±100–400 g | ±1 g typ | 780 Hz at ODR 1 kHz | n.s. | 2% (±100 g), ±70 g: ≤0.8–1.6 mg/g² |
| KX134 [D4] | ±8–64 g | ±75 typ, ±175 mg | ODR/9 or /2; ODR ≤25.6 kHz | −3 dB 5.6–8.5 kHz | 0.6%: ≤0.19–3.0 mg/g² |
| BMI088 [D5] | ±3–24 g | 20 mg | digital, 280 Hz at 1.6 kHz | n.s. | 0.5% at ±3 g: ≤3.3–6.7 mg/g² |
| ICM-42688-P [D6] | ±2–16 g | ±20 mg | 32 kHz, AAF 42–3,979 Hz | n.s. | 0.1% at ±2 g: ≤1–2 mg/g² |
| LSM6DSO32 [D7, D8] | ±4–32 g | ±20 mg | analog AAF n.s.; ODR/2 | n.s. | n.s.: unbounded |
| LSM6DSV320X [D9] | ±16, ±320 g | ±12 mg, ±1.5 g | high-g ADC "with antialiasing" | n.s. | n.s.: unbounded |

n.s.: not stated (searched: rectification, vibration, resonance, symmetry). K2 bound (**Inference**): K2 ≤
2·NL·FS/F² over the stated span ±F, FS as the ± range and as the span, if the even part is quadratic; NL is typical and
static, so this bounds a typical part away from resonance (KX134 names no range: 0.19 at ±64 g, 3.0 at ±8 g). ST says
offsets can change after mounting or stress [D3] p. 9, [D7] p. 33, [D9] p. 21; ADI says to calibrate after assembly
[D1] p. 28; neither gives a size. BMX160 (≤1.25–2.5 mg/g²), MPU-6000 and MPU-9250 state no rectification [D10].

## 3. Coefficients where a maker or a test states one

| Source | Device, condition | Shift | K2, mg/g² |
|---|---|---|---|
| ADXL357 [D11] p. 6 | ±10 g, +1 g field, 7.5 g rms, 50 Hz–2 kHz random | < 0.1 g | < 1.8 |
| Safran MS1002T, MS1030T [D12] | ±2 g and ±30 g MEMS, mean over 50 Hz–2 kHz | not stated | 1.3, 0.17 typ |
| Honeywell, prior art [N3] | comb-drive MEMS, 10 g rms on the input axis | up to 0.1 g | ≤1.0 (**Inference**) |
| Bosch research part, [N2] Table 4 | stability control; 10, 20, 30 g, waveform unstated | 2, 8, 15 mg | 0.017–0.04 |

One paper puts hobby parts on a motor rig: the MPU-6050's shift follows ADI's curve in shape, with no coefficient,
and the ADXL345's made no sense [N6] §3.3, Fig. 14. ArduPilot calls over 60 m/s² of vibration trouble and fails safe
because clipping can send a copter climbing [W1], [W2]; that is the clipping sign on a −1 g mean (**Inference**).

## 4. The vibration on the bay: handbooks and flight reports

- **With q.** Boundary-layer pressure is p_rms = Cq·q/(1 + 0.14 M²), Cq ≈ 0.02 attached, 0.03–0.1 separated [E1]
  pp. 49–50; a panel responds as pressure over its weight per area [E1] p. 107. The Mach term leaves 0.88, 0.78 and
  0.64 of a q's level at Mach 1.0, 1.4, 2.0 (**Inference**). Sandia takes rms as linear in q [E4] slides 5, 7; Stanfield
  uses Reynolds number, most sounding rockets under 1 × 10⁻⁷ g rms per unit Re, 2 × 10⁻⁷ for design [E3] pp. 11–12.
- **Measured.** Astrobee 1500: under 1 g rms transonic and at max-q, to 2.1 kHz axial, 0.66–1.2 kHz lateral [E5] pp. iv,
  5, 11; Aerobee 150A "built up slightly" at max-q [E6] Summary; a skin buffeting at max-q, 13.3 g rms [E7] p. 47.
- **Above 250 Hz (Inference).** Below 250 Hz lies 34% of the rms of NASA's level-one test spectrum, 20% of level two
  [E8] p. 94, 42% of GEVS's 14.1 g rms test [E2] p. 2.4-19. Astrobee's transonic energy lay at 40–100 and 700–2,000 Hz
  [E5] p. 10, Aerobee's max-q peaks at 175–200 and 900–1,800 Hz [E6] p. 18; boundary-layer pressure is flat to a
  cutoff, 5 kHz in the handbook's example [E1] p. 22; venting hums don't follow Re, and motors shake most early and
  below 300 Hz [E3] p. 10.

## 5. The collection at 500 Hz

- **Logs.** 37 from the project's private collection (34 Blue Raven, 3 in its layout) and 10 public ones (P8; P8b,
  its unit's second flight; N1; 6 subsonic; 1 with no usable coast); 5 public repeats left out; 38 have a coast.
- **Method.** Each axis minus its centered 50 ms running mean (−3 dB near 15 Hz), to 250 Hz; lateral is the transverse
  axes' quadrature mean; coast in 1 s blocks from burnout + 0.3 s to apogee − 0.5 s. Mach uses the axial specific force
  integrated as if vertical, a median 16% (up to 86%) over the baro's climb rate (tilt, drift): blocks may sit high.

| Phase | Logs | Axial, g rms: median (range) | Lateral, per axis | Peak q, kPa |
|---|---|---|---|---|
| Boost, first burn | 46 | 0.29 (0.06–3.4) | 0.32 (0.11–2.1) | not read |
| Coast, Mach < 0.8 | 38 | 0.015 (0.006–0.071) | 0.042 (0.008–0.18) | 25 (1–43) |
| Coast, Mach 0.8–1.2 | 14 | 0.050 (0.012–0.24) | 0.14 (0.015–0.61) | 52 (20–86) |
| Coast, Mach ≥ 1.2, public logs | 5 (4 flights) | 0.059 (0.018–0.061) | 0.097 (0.039–0.124) | 150–280 |

- **Checks.** Three-axis sums (0.53 g boost, 0.13 g early coast) match the gyro note's 0.56 and 0.13 g; the pad reads
  0.007 g axial, 0.010 lateral (47 logs). One collection log also coasts above Mach 1.2; it stays in pooled figures.
- **The q law.** Within a coast, rms (pad noise removed) goes as q^0.83 axial (IQR 0.60–0.95, 20 logs) and q^0.88
  lateral (0.75–1.02, 25 logs). Pooled, lateral ≈ 0.14 g × (q/100 kPa)^0.58, within a factor of 2.3 (1σ). There is
  no transonic peak: against that fit, blocks read 1.1–1.2 times it below Mach 0.8 and 0.44 above Mach 1.6.
- **No clipping in coast:** no sample reaches 31 g, and no log repeats an extreme value. In boost the axial axis passes
  31.5 g on 14 of 47 logs (6,488 samples) at the handover to the high-range part, with no flat tops.

## 6. The zero shift by phase, and the supersonic gap

K2·a_rms² in mg (**Inference**, `clip_levels.py`). Columns: coast 0.13 g rms; boost median 0.56, largest 3.75 (sums
of three axes: high); sounding rockets off the rail ≤ 1.3; a captive Nike firing 8.2; NASA test levels 10 and 12.7.

| K2, mg/g² | 0.13 g | 0.56 g | 1.3 g | 3.75 g | 8.2 g | 10 g | 12.7 g | rms for 0.1 g |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 0.025 (ADXL375 bound) | 0.0 | 0.0 | 0.0 | 0.4 | 1.7 | 2.5 | 4.0 | 63 g |
| 0.17 (MS1030T) | 0.0 | 0.1 | 0.3 | 2.4 | 11 | 17 | 27 | 24 g |
| 1.0 (Honeywell) | 0.0 | 0.3 | 1.7 | 14 | 67 | 100 | 161 | 10 g |
| 1.3 (MS1002T) | 0.0 | 0.4 | 2.2 | 18 | 87 | 130 | 210 | 8.8 g |

- **Coast (Inference).** In-band power is 0.004–0.035 g² on the supersonic public logs and at most 0.80 g² in any
  coast logged: 0.05 and 1.0 mg at 1.3 mg/g², or 1.1 and 26 mg if only 20% of the rms is in band (§4).
- **Clipping (Inference, `clip.py`).** For 0.1 g in coast a ±32 g part needs 13.5–15.5 g rms at −5 to −2.5 g (2.5–4.2%
  clipped), ±16 g 6.3–7.7, ±24 g 9.9–11.6. In boost at +10 g a ±16 g part reads 87 mg low at 3.75 g rms, 1.1 g at 8.2;
  a ±32 g part, 9 mg at 8.2. A resonance is unbounded: at Q = 10 and 1.3 mg/g², 0.88 g rms there makes 0.1 g.

**The supersonic gap.** Four public logs carry it at apogee and N1 doesn't
([the bias note](accel-bias-after-pad-zero.md) §4). Their coast vibration at Mach ≥ 1:

| Case | Gap at apogee | Peak Mach | Peak q, kPa | Lateral, g rms | Axial, g rms | Against the pooled fit |
|---|---|---|---|---|---|---|
| P8 | yes | 1.9 | 188 | 0.11 | 0.053 | 0.75 |
| P8b (P8's unit, 2nd flight) | yes | 2.6 | 186 | 0.041 | 0.017 | 0.48 |
| P9, two units | yes | 1.7 | 150 | 0.090, 0.098 | 0.050, 0.054 | 0.67, 0.68 |
| N1 | no | 2.9 | 280 | 0.035 | 0.031 | 0.25 |

- **Gap flights shake more than N1**, 1.2 to 3.3 times its lateral rms, though N1 had the highest q and 11.5 g of
  drag: four cases on three flights, suggestive only.
- **P8 over time** (TeleMega − Blue Raven speed, 2 s slopes, 29 blocks). The gap rate is 0.25 g at Mach 1.8 under
  4.2 g of drag and dips to 0.05 g near Mach 1.0. It then holds at 0.08–0.12 g below 10 kPa, where drag is
  0.01–0.27 g and lateral rms 0.005–0.056 g. It fits 0.079 g + 0.036 × drag (R² 0.70); in-band power fits R² 0.18.
- **Size needed (Inference).** Gap rate over in-band power: 2.2 g/g² near Mach 1, 14 or more late; with 20% of the
  rms in band, at least 0.09 g/g². From early to late coast q fell 20- to 200-fold, so vibration that follows q (§4, §5)
  fell 13- to 90-fold in rms and its rectification by the square, while the gap rate fell 2- to 3-fold.
- **Checks (this note, `c-scripts/`).** The TeleMega's column moves in whole counts of 0.50 m/s² (the sensor, not a
  filter); the Blue Raven along its long axis, not the pad's vertical (2.4° apart), moves 0.012 g at most. So the
  late coast says offset (**Inference**): a 3.6% gain gives 0.01 g there. When it starts, one flight can't say.

## What the project can use

Datasheets, Safran's sheet and ADI's article: cite, cache under `refs/` only; [N2], [N6] CC BY 4.0; ArduPilot's wiki
CC BY-SA 3.0; NASA's documents US Government works; Stanfield, Sandia, Irvine, Harvey Mudd: cite only. Logs: the
collection's aggregates only, public cases by the bias note's ids. Scripts: under `refs/research/` for this topic.

## What this suggests

1. **Vibration in the synthetic logs of [M2.14a](../ROADMAP.md) (speed off the rail) and [M2.15a](../ROADMAP.md)
   (drag in the coast), Inference:** a zero shift of either sign, K2·a_rms² at the largest stated K2 (1.3 mg/g²
   [D12]): about ±1 mg in coast and ±18 mg in boost at the worst logged; at worst ±0.23 g in boost (max-q buffeting
   [E7]) and ±26 mg in coast (80% of the rms above 250 Hz). Add clipping toward zero for a ±16 g part in a high-g
   boost (−87 mg at +10 g, 3.75 g rms); off the rail, even 87 mg over 0.3 s is 0.26 m/s.
2. **Model the supersonic Blue Raven case as an offset:** about 0.1 g through the coast, 0.25 g supersonic under 4 g
   of drag (P8), not [accel-scale-at-boost](accel-scale-at-boost.md)'s −3% coast gain; a log to flag, not pin on drag.

## Open questions

- What makes P8's offset, and when does it start? A Blue Raven at rest, shaken at 1–10 g rms and heat-soaked at
  ±1 g, or a second flight pairing it with an Altus unit, would tell.
- Each part's resonance, Q and K2 sign; the LSM6DSO32's analog filter and ADC rate (ST's forum gave neither). A
  shift after shock: each log's rest reading before liftoff against after landing would bound it.
- Coast vibration above 250 Hz: no hobby record at 1 kHz or more read (PSAS Launch-11, 819.2 Hz, no license; Harvey
  Mudd's E80 [E9], no rate). Not reached: an ADI forum thread, IEEE 1293 (paywalled), Stanfield's 2017–2019 papers.

## Sources

Read 2026-12-17; files under `refs/research/accel-vibration-rectification/` (`a/`, `b/`) unless cited only; D2–D7,
D9 and D10 are cached by altimeter-sensor-noise, hobby-gyro-error-terms and accel-scale-at-boost.

- [N1] L. Pham, A. DeSimone, "Vibration Rectification in MEMS Accelerometers", ADI TA15226-0-2/18(B), pp. 1–3,
  Figs. 1–4: analog.com's `vibration-rectification-in-mems-accelerometers.pdf`, read through the Wayback Machine.
- [N2] S. Zhang et al., *Micromachines* 15(1):65 (2023), Eq. 3, §4.2–4.3, Table 4, doi:10.3390/mi15010065.
- [N3] US 7,949,508 B2 (Honeywell, 2011), Background; [N4] US 8,117,917 B2 (Honeywell, 2012), on cross-coupling
  (Google Patents); [N5] IEEE Std 1293-2018, <https://standards.ieee.org/standard/1293-2018.html> (scope only).
- [N6] Rodrigues et al., *Res. Soc. Dev.* 10(15):e286101523082 (2021), §3.3, Fig. 14, doi:10.33448/rsd-v10i15.23082.
- [D1] ADXL375 Rev. B, pp. 3, 26, 28; [D2] ADXL377 Rev. 0, p. 3; [D3] H3LIS331DL DS9012 Rev 5, pp. 4, 9, 19;
  [D4] KX134-1211 Rev. 4.0, pp. 5–6; [D5] BMI088 BST-BMI088-DS000-19, pp. 2, 9, 16; [D6] ICM-42688-P DS-000347
  Rev 1.6, pp. 12, 26, 28; [D7] LSM6DSO32 DocID032891 Rev 1, pp. 25, 33, 46–47; [D8] ST AN5473 Rev 2, p. 16; [D9]
  LSM6DSV320X DS14623 Rev 3, pp. 12, 21, 33, 37; [D10] BMX160 DS000-11 p. 9, MPU-6000 3.2 p. 13, MPU-9250 1.0 p. 9.
- [D11] ADXL356/357 Rev. A, pp. 6–7 (Wayback, 2026). [D12] Safran 30S.MS1000T, Tables 1–2, pp. 2–3,
  <https://safran-navigation-timing.com/wp-content/uploads/2022/12/30S.MS1000T.C.08.23.pdf>.
- [W1] <https://ardupilot.org/copter/docs/common-measuring-vibration.html>; [W2] same path, `vibration-failsafe.html`.
- [E1] NASA-HDBK-7005 (2001), pp. 22, 49–50, 107, mirror <https://www.vibrationdata.com/tutorials2/NASA7005.pdf>.
- [E2] GSFC-STD-7000B, *General Environmental Verification Standard* (2021), p. 2.4-19, from standards.nasa.gov.
- [E3] R. W. Stanfield, SAVE 2024, pp. 10–12 (the gyro note's [E5], with its URL); [E4] J. S. Cap et al.,
  SAND2013-9441C (2013), slides 5, 7, <https://www.osti.gov/servlets/purl/1117117>.
- [E5] A. N. Munson, Astrobee 1500 flight vibration (1967), pp. iv, 5, 10–11; [E6] J. A. Nagy, G. L. Coble,
  Aerobee 150A flight vibration (1964), Summary, p. 18; [E8] NASA 810-HB-SRP (2015), p. 94: the gyro note's [E2],
  [E3] and [E1], with their URLs. [E7] T. Irvine, *Shock and Vibration Signal Analysis*, p. 47, vibrationdata.com.
- [E9] Harvey Mudd College E80, `FlightData.htm` and `Results0to2.htm`, <https://pages.hmc.edu/spjut/NewE80/>.
- [L1] The project's private log collection (aggregates only) and the public logs as the bias note pins them.
