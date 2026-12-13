# A hobby rocket's steady angle of attack in the coast

**In short: the 3.2° or more of steady angle the collection's +8.01% apogee bias would need is held by few flights,
if any. In the coast only air forces act, so the accelerometers' transverse reading over their axial one is K·α (K the
normal-force slope over the axial-force coefficient). Read so on 33 flights at K = 20, the whole coast's angle is
0.17° to 1.76° on 10 public flights, 0.56° at the median and 2.6° at worst on 23 private ones, and none shows 3.2°.
At K = 8, the end that favors a large angle, 3.2° is excluded on 20 of 33 and shown on 3. The part fixed in space (a
lag behind the path, a wind trim) is under 0.25° at K = 20 before the last 2 s; the rest turns with the body. GPS less
the wind reads 0.1° to 3.0° early on five public airframes, each uncertain by 0.8° to 3.6°. No hobby or student
flight publishes a measured angle; three sounding and test flights read about 1° to 9°. Nothing resolves the last 2 s.**

- **What it costs (Inference).** Drag rises by 0.8 to 1.34 times r²/K, r the transverse-to-axial ratio: 0.18% to
  0.74% at the private median r of 0.21 (K from 20 to 8), 2.9% to 12% at the worst. The +8.01% needs 14% to 26%.
- **How far to trust it.** 210 synthetic coasts read a known angle back to 0.12° (median) early, 0.17° mid-coast.
  K is not known per flight: 8 to 50 is a factor of 6. The 33 flights are a sample, not a bound.
- **What it moves.** The steady-coning share of `bias.collection`'s +8.01% ([accuracy page](../accuracy.md)): small
  at the median flight, a few percent of apogee at most on the worst. It gives sourced steady levels to the synthetic
  check of M2.15a (drag in the coast read from accelerometer logs, [ADR-360][adr360] decision 1).

## 1. The angle from the normal force (33 flights)

**The reading.** With A the axial deceleration and f the transverse specific force (complex, in the parent's
non-rolling triad), the coast is fitted to f = b + c·A + s·A·e^(−iφ) + g·A·z + κ·p²: b the bias, c a ratio fixed in
the body (K times a trim, plus the sensor's tilt), s one fixed in space, φ the integrated roll, g·A·z the swing (z
the parent's gyro track), κ·p² a sensor off the roll axis. Each window refits c and s with b held. K = C_Nα/C_A, with
C_Nα of 8 to 15 per radian and C_A of 0.3 to 1.0 (the parent's 0.45 to 0.6 widened for the transonic rise and brakes;
**Inference**). A sensor tilted by δ adds only δ/K: 2° is 0.1° at K = 20. Windows and events are the parent's
([coast-angle-of-attack](coast-angle-of-attack.md)). All rules were fixed before a private log was read but four,
chosen on synthetic and public logs: the lever arm bounded, p² dropped when it tracks A, the turns needed to split s
from c, and no reading where mean A isn't positive.

**Checks.** On 210 synthetic coasts (54 mm and 98 mm; 0° to 3°, fixed in space or the body; roll to 600°/s; 1° tilt;
10 to 80 mg bias; noise; 20 and 100 Hz), errors run 0.12°, 0.41° and 0.94° (median, 90th percentile, worst) early,
0.17°, 0.52° and 1.28° mid-coast; the stated resolution holds 98% to 100% of them, but 89% in the last 2 s (73% at
600°/s). Roll falls with speed, so a sensor 1 cm off the axis reads as a trim (0.04 of A at 528°/s, 2 g).

| Public flight (logger) | Turns | First 2 s (res) | Mid-coast (res) | Whole (res) | Fixed in space | Bound, K = 8 |
|---|---|---|---|---|---|---|
| Macie XL 2 (EasyTimer) [3] | 0.0 | 0.22 (0.18) | 0.25 (0.37) | 0.22 (0.29) | – | 1.3 |
| RIT Testbed 1 (Blue Raven), brakes [1] | 1.6 | 0.42 (0.20) | 0.31 (0.51) | 0.35 (0.26) | 0.02 | 1.5 |
| RIT Testbed 2 (controls), brakes [1] | 1.7 | 0.31 (0.46) | 0.56 (1.41) | 0.33 (0.62) | 0.04 | 2.4 |
| RIT RISK (controls), brakes [1] | 5.8 | 0.78 (0.29) | 0.47 (0.76) | 0.68 (0.37) | 0.01 | 2.6 |
| RIT L1 a (controls) [1] | 6.5 | 1.70 (0.33) | 1.75 (1.06) | 1.71 (0.39) | 0.06 | 5.2 |
| RIT L1 b (controls) [1] | 17.1 | 0.71 (0.88) | 0.45 (1.27) | 0.68 (0.90) | 0.04 | 4.0 |
| RIT L1 c (controls) [1] | 19.9 | 1.77 (1.00) | 1.55 (1.48) | 1.76 (1.04) | 0.03 | 7.0 |
| RIT OMEN (payload board) [1] | 3.0 | 0.92 (0.20) | 0.93 (0.42) | 0.97 (0.19) | 0.05 | 2.9 |
| RIT L1 Grim (payload board) [1] | 0.1 | 0.15 (0.16) | 0.18 (0.34) | 0.17 (0.25) | – | 1.0 |
| UTRGV Itzamna (MARV) [2] | 10.0 | 0.35 (0.20) | 0.48 (0.66) | 0.37 (0.25) | 0.01 | 1.5 |

Degrees at K = 20 (2.5 times at K = 8), resolution in brackets; turns of roll in the coast. "Fixed in space" is over
the whole coast; "Bound" is reading plus resolution at K = 8, whole coast.

| Private, 23 flights (aggregates) | At K = 20: median, 90th, worst (°) | Resolution at K = 20 (°) | 3.2° out at K = 8 |
|---|---|---|---|
| First 2 s (23) | 0.61, 1.9, 2.6 | 0.31, 0.82, 1.1 | 14 |
| Mid-coast (23) | 0.53, 0.98, 3.9 | 0.90, 1.8, 3.2 | 7 |
| Last 2 s (20 read) | 3.0, 16, 95 | 11, 56, 2,151: no bound | 0 |
| Whole coast (23) | 0.56, 1.9, 2.6 | 0.38, 0.92, 1.7 | 13 |

- **No window sees 3.2°** at K = 20 (reading less resolution); at K = 8 the whole coast shows it on 3 (L1 a and two
  private flights). It is excluded on all 23 private flights at K = 20 and on 20 of 33 at K = 8; the other 13 need K
  of 9.0 to 19 (median 11.5) to exclude it.
- **The part fixed in space is small:** at most 0.07° (public) and 0.21° (private) at K = 20 in any window but the
  last, where roll splits it off; with resolution at K = 8, under 0.9° early and mid-coast.
- **The rest turns with the body.** A constant fit holds a body-fixed ratio of 0.21, 0.46 and 0.85 (median, 90th,
  worst; private), against 0.01, 0.04 and 0.06 fixed in space. On L1 a it is aerodynamic: 0.53 to 0.68 in one body
  direction while roll falls from 588°/s to 78°/s (a sensor would need to sit 18 cm off the axis), and the parent's
  gyro cone of 3.64° matches it at K = 9.4. On L1 b and c a sensor 0.9 to 2.3 cm off the axis fits as well.
- **Bias** fits at 23, 55 and 192 mg (private), past the 80 mg low-g parts ship with
  ([sensor noise](altimeter-sensor-noise.md), section 4); it leads the resolution from mid-coast on.
- **The force confirms the gyro's swing, within K:** on 13 flights (3 public, 10 private) it follows the swing with
  coherence 0.53 to 0.96 and phase within 18°; its coefficient, 10.2 to 31.9, lies inside K's range.

## 2. The angle against the air path (GPS less wind, 5 airframes)

**The reading.** The parent's strapdown axis is turned to east-north-up by one rotation fitted so its integrated
velocity matches the GPS (both ground speeds: no wind enters), and the GPS clock is slid onto the IMU's. The air path
is GPS velocity less the wind from the flight's own descent drift, in 150 m bins. Attitude fit, long axis, clock
(±0.1 s) and wind source (HRRR, GFS, ECMWF [7]) combine as a spread, not a bound. On 42 synthetic flights it reads
back to 0.28°, 0.25° and 1.25° (median; early, mid, late); the parent's pad-tilt alignment reads 1.00°, 1.60° and
4.85°, and ignoring the wind 2.51°, 6.05° and 8.35°.

| Public flight (IMU), 10 Hz tracker | Air speed, three windows (m/s) | First 2 s | Mid-coast | Last 2 s |
|---|---|---|---|---|
| RIT Testbed 2 (controls) [1] | 145, 74, 34 | 0.27 (2.7) | 2.45 (4.8) | 12.0 (9.1) |
| RIT L1 a (controls) [1] | 126, 51, 13 | 0.11 (2.9) | 2.24 (8.4) | 18.3 (20.5) |
| RIT L1 b (controls) [1] | 128, 51, 15 | 1.25 (2.3) | 9.22 (3.8) | 33.5 (8.4) |
| RIT L1 c (controls) [1] | 128, 52, 18 | 2.95 (3.6) | 7.99 (6.6) | 48.6 (19.2) |
| UTRGV Itzamna (MARV, first IMU) [2] | 298, 126, 57 | 2.45 (1.9) | 2.49 (5.5) | 11.6 (13.0) |
| UTRGV Itzamna (MARV, second IMU) [2] | 298, 126, 57 | 2.04 (0.8) | 4.77 (4.1) | 3.2 (4.0) |

Steady angle in degrees, spread in brackets. The trackers logged 78 to 198 fixes at 10 Hz in each coast.

- **Real sensors err more (Inference):** the first IMUs' early spreads, 1.9° to 3.6°, are 6 to 11 times the nominal
  synthetic cases' median error (0.32°, 24 cases), and Itzamna's two IMUs read 3.7° apart early.
- **The parent's early angle is largely wind (Inference).** The descent wind is 2.8° to 3.5° of air speed early on
  all five airframes; taking it off lowers all six readings by 0.7° to 3.0°. HRRR misses the descent's wind by 0.5 to
  8.6 m/s (the three models 0.5 to 10.3 m/s) and differs from the other two by 0.5 to 3.6 m/s.
- **Section 1 rules out the widest mid-coast readings.** L1 b's 9.22° and L1 c's 7.99° stand against 0.03° to 0.06°
  fixed in space by the normal force; a body-fixed trim averages out of a roller's GPS mean (**Inference**).
- **Private logs (aggregates):** 16 of 23 carry GPS, 5 usable (one tracker, four logs of 1 Hz positions). Their
  velocity misses by 0.9 to 6.8 m/s rms; they read 3.8°, 7.0°, 18.9° (median), spreads 3.8°, 8.7°, 35°.
- **PSAS Launch-12 (2015)** [5] gave no usable coast GPS: its Venus8 froze for 26 s, its TeleMetrum after 3.84 s.

## 3. Flights that measured an angle: papers and reports

| Flight (class) | Method | First 2 s | Mid-coast | Last 2 s | Floor |
|---|---|---|---|---|---|
| Nike Apache, 1965 (sounding) [6] | pitch-yaw probe | 4° at burnout | 0.5° to 2.0° | 0.1° to 1.8° | plot ±0.1° |
| WASP, 1966 (sounding) [8] | cone vane | about 3.5° | 3.0° to 4.0° | 3.0° to 4.0° | ±1° mounting |
| Orion Pad Abort 1, 2010 (test) [9] | flush ports | 8° → 2.5° | 3° to 4° | 6° to 9° | within 2° |
| HyShot-1, -2, 2001–02 (sounding) [10] | lateral force | 1.5 g; 1 g | 0.3 to 1 g; 0.1 g | 0.4 g; < 0.1 g | no angle |

- **WASP** [8]: a cone vane on a sting, read in 0.1° steps, gave 3.0° to 4.0° between stages (first-stage burnout
  at 33 s, second-stage ignition at 38.5 s, p. 2), pitch and yaw each to one side (Fig. 24, p. 25); the report calls
  the data qualitative (p. 24) and its angles good to about ±1° for the cone's misalignment (p. 26).
- **Orion Pad Abort 1** [9] was subsonic and steered by attitude motors: not a fin-stable coast. Its flush ports
  stayed within 2° of the reconstructed trajectory (p. 9; Fig. 14, p. 18).
- **HyShot** [10]: with roll locked to pitch, lateral accelerations held 0.3 to 1.5 g fixed in the body through a
  5.5 s coast (HyShot-1; Fig. 6, p. 9-7), unconverted to an angle: section 1's method.
- **Hobby and student air data are built, not published in flight.** No cached team report shows a flight angle.
  Minnesota's five-port cone probe, flown since 2023, scored 0.97° rms in a subsonic tunnel calibration ([11] pp. 6,
  37). A Brazilian nose-pressure payload was tunnel-tested only and saturates at 5° [12]. Kierulf's filter estimates
  no angle of attack: its α is the tilt from vertical ([13] p. 11).

## 4. How small an angle each method resolves

| Method | First 2 s | Mid-coast | Last 2 s | Limited by |
|---|---|---|---|---|
| Normal force, fixed in space (rolling flights) | 0.02° to 0.23° | 0.04° to 0.29° | none | bias, off-axis sensor |
| Normal force, total (medians; worst) | 0.25° to 0.31°; 1.1° | 0.71° to 0.90°; 3.2° | 5.5° to 11°: none | bias, K |
| 10 Hz GPS less the descent wind | 1.9° to 3.6° | 3.8° to 8.4° | 8.4° to 21° | attitude; then wind |
| 1 Hz GPS positions | about 4° | about 9° | none | velocity, 1 to 7 m/s |
| Axis against the inertial path (the parent) | about 5° | none | none | wind, about 3° |
| Vane or pressure probe | about 1° | about 1° | about 1° | mounting, calibration |

**Inference.** Normal-force rows are stated resolutions at K = 20; the GPS and parent rows are spreads judged from
section 2; the probe row is from [8], [9] and [11]. For GPS less wind the error is about δw/V. GPS velocity is small
beside it (0.05 m/s on a u-blox M8 [14]; the trackers log whole ft/s, 0.1° at 160 m/s). ERA5's 1.8 to 2.4 m/s a
component by day ([era5-wind-direction-us](era5-wind-direction-us.md)) is 0.6° to 0.9° at 160 m/s and 5° to 7°
at 20 m/s; a descent-measured 0.5 to 2.0 m/s ([wind-from-descent](wind-from-descent.md)) 0.2° to 0.7° and 1.4° to
5.7°. A pressure probe's signal falls with q: about 210 Pa a degree at 100 m/s, 8 Pa at 20 m/s (air at 1.15 kg/m³;
0.036 in ΔCp a degree, [12]'s 0.18 at 5°). The last 2 s need a flow probe with a fine sensor or a bias near 2 mg.

## 5. What a steady angle costs

The drag rise is 0.8 to 1.34 times C_Nα·α² (the [companion](coast-angle-of-attack-literature.md), section 6). With
α = r/K and C_A for C_D, the share of drag is (0.8 to 1.34)·r²/K (**Inference**). At the apogee-bias note's 0.31%
to 0.57% of apogee for 1% of drag ([apogee bias](apogee-bias.md)):

| Private body-fixed ratio r | Drag, K = 20 | Drag, K = 8 | Apogee, either K |
|---|---|---|---|
| Median, 0.21 | 0.18% to 0.30% | 0.44% to 0.74% | 0.05% to 0.42% |
| 90th percentile, 0.46 | 0.85% to 1.4% | 2.1% to 3.5% | 0.26% to 2.0% |
| Worst, 0.85 | 2.9% to 4.8% | 7.2% to 12% | 0.9% to 6.9% |

These take all of r as angle (part may be a sensor off the roll axis) and drag over the whole flight (the coast
alone moves less). **Inference:** steady coning is a small share of +8.01% at the median, larger on the worst few.

## What this suggests

- **M2.15a's steady levels:** fixed in space 0° to 0.25° early and mid-coast (0.9° with resolution at K = 8); fixed in
  the body 0.60°, 2.0° and 2.6° (median, 90th, worst of 20 private flights) at K = 20; the last 2 s unmeasured. A
  body-fixed trim turns with the body, so a rolling log's swing reading misses it; its drag counts.
- **The apogee-bias note's coning paragraph and the parent's open question can point here** (section 1's verdict).
- **A per-flight K** (C_Nα from the design, C_A from the deceleration) would settle the 13 open flights.
- **A coast-ratio check in a log reader** (transverse over axial force) would flag a trim or an off-axis sensor.

## Open questions

- Is the body-fixed force a trim, a side force or the sensor's offset? A spin-table check of each logger, or a second
  accelerometer across the airframe, would tell. Why do two IMUs in one airframe differ by 3.7° against GPS?
- Minnesota's probe flights are unpublished; WASP's one-sided 3° to 4° may be mounting. Not reached: DARE's Stratos
  III report (dead link), Stratos II+ (IAC-18, restricted). Wind above the descent's top bin is unbounded.

## Sources

All read 2026-12-13. [1]–[3] are MIT log repositories, cached and cited. [5] states no license and [11] to [14] no
reuse terms: cited only, copies kept under `refs/`. [8]–[10] are NASA and NATO papers.

1. <https://github.com/RIT-Launch-Initiative/flight-data> at ffa9f44f: `2026/Testbed/`, `2026/IREC/`,
   `2026/AirbrakesL1Tests/{Emmas,Johns,Zoeys}/` (L1 a, b, c), `2024/OMEN/`, `2024/L1 Grim Test/`.
2. <https://github.com/Lmx154/RL-RocketPy-Notebook> at 80c9cd6a: `data/Lonestar_2026_Itzamina/` (MARV and GPS logs).
3. <https://github.com/rlhatcher/rocketry-files> at 2ddcaf88: `macie/flights/MRC Summer 26/`.
4. The project's private flight collection, read through its manifest. Aggregates only.
5. PSAS, <https://github.com/psas/Launch-12> at abca0954: `data/` and `debrief/`.
6. [The parent note](coast-angle-of-attack.md) and [its companion](coast-angle-of-attack-literature.md).
7. Open-Meteo historical forecast API, CC BY 4.0. <https://historical-forecast-api.open-meteo.com/v1/forecast>
8. Yuska, DePauw, Steffens, NASA TM X-1518 (WASP), 1968. <https://ntrs.nasa.gov/citations/19680007625>
9. Ali, Borrer, flush air data on Pad Abort 1, 2013. <https://ntrs.nasa.gov/citations/20140008317>
10. Cain, "Reconstructing the Hyshot Flights", NATO RTO-EN-AVT-130 paper 9, 2006.
    <https://publications.sto.nato.int/publications/STO%20Educational%20Notes/RTO-EN-AVT-130/EN-AVT-130-09.pdf>
11. University of Minnesota (Team 124), 2024 SA Cup report. <https://www.soundingrocket.org/2024-sa-cup.html>
12. Fernandes et al., *Engenharia Térmica* 21(4), pp. 27–35, 2022. <https://revistas.ufpr.br/reterm/article/view/89676>
13. Kierulf, ICAS 2022-0414. <https://www.icas.org/icas_archive/ICAS2022/data/papers/ICAS2022_0414_paper.pdf>
14. u-blox, NEO-M8 (FW3) data sheet, p. 6.
    <https://content.u-blox.com/sites/default/files/NEO-M8-FW3_DataSheet_UBX-15031086.pdf>

[adr360]: ../decisions/0360-the-2026-11-19-review-drag-in-the-coast-held-to-accelerometer-logs-predictions-first.md
