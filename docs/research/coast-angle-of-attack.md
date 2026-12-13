# How large a hobby rocket's angle of attack runs in the coast

**In short: the swing a gyro can see is small. On 33 logged flights (10 public, 23 private), the long axis swings
about its slow turn by 0.42° rms over the coast at the median, 1.03° at the 90th percentile and 1.6° at worst; the
peaks are 1.4°, 2.8° and 4.1°. The first 2 s after burnout are widest at the median and 90th percentile (0.45°,
1.39°); the worst 2 s, 2.05°, end a fast roller's coast. A steady angle leaves no mark on a gyro; these logs resolve
none under about 5°. The one flight found with a measured angle of attack, a 1965 Nike Apache, held about 1° through
its supersonic coast, coning to 20° only after its roll locked to its pitch frequency. The axis's tilt from vertical
runs 2° to 20° at burnout in 22 logs (28° in one report's 20 mph wind) and 17° to 94° at apogee in 19.**

- **What it costs (Inference).** Drag along the path rises by 0.8 to 1.34 times C_Nα·α², which is 0.3% to 1.4% of a
  hobby rocket's drag at 1°. The measured swing is then worth 0.1% to 0.5% of drag over the 33 flights, and 0.8% to
  3.4% on the worst. The collection's +8.01% apogee bias ([report](../../validation/reports/fixture-flights.md))
  would need 3° to 9° held through the whole coast, and its +3.71% without early deployments 2° to 6°.
- **Project R does not size an angle of attack.** Its "3.5° coning angle" is a horizon's tilt in a video. That
  reading, the papers and the team reports are in [the companion note](coast-angle-of-attack-literature.md).
- **How far to trust it.** The reading returns 0.99 of a known synthetic swing at 100 Hz (0.94 at 20 Hz); two
  sensors on one flight agree within 0.1°. The last 2 s read about half at slow roll and 0.47 to 2.0 times at 400°/s.
  The 33 flights, from about a dozen flyers and teams, are a sample, not a bound. Plot readings are to about ±1°.
- **What it moves.** It gives the synthetic check of M2.15a (drag in the coast read from accelerometer logs,
  [ADR-360][adr360]) sourced levels for both angles (section 6). It bounds the swing's share of the apogee bias that
  [the apogee-bias note](apogee-bias.md) left open. The steady share stays unbounded under about 5°.

## 1. What a gyro sees: the swing

**The reading.** The transverse rates are turned back by the integrated roll into a frame that doesn't roll,
integrated to an angle, and a local quadratic trend (3 s, tricube weights) is taken out. What is left is the swing:
its rms and peak over both axes together. Burnout is the first 0.2 s of axial specific force below zero; the coast
ends at the barometer's top, or 0.3 s before the first shock. A flight is read at 18 Hz or more with a coast of 4 s
or more (both fixed before any private log was read); the other rules were chosen while looking at the data.
**Inference:** the path turns a tenth as far, a quarter cycle behind, so this is the swing in angle of attack to 1%.

**Units, each from the file or a maker's document.** AltOS's `gyro_*` columns are °/s: tilt is integrated from the
gyros [5], and so read they give the public file's own `tilt` back to 1.94° rms over 25 s (as rad/s, 44.5° off at
best; 5 private files close to 1.2° to 3.2°). The Blue Raven's summary states deg/sec. The RIT controls module's
header says dps, but its least step, 0.002443, is 0.14°/s in radians, and read as rad/s its swing matches the Blue
Raven's on the same flight (0.45° against 0.48°). Two boards' headers say rad/s; one states none (rad/s by spin).

**Checks.** A synthetic log (a swing falling from 3.0 to 0.35 Hz, a second kick, roll to 400°/s, a sensor 1.5° off
axis, noise) reads back 0.99 of the true whole-coast rms in the 36 cases rolling 0 or 60°/s at 100 Hz (0.99 to 1.06
in 18 at 400°/s; 0.94 at 20 Hz). The last 2 s read 0.55: the trend cuts swings under 0.75 Hz, so a slow roller's
late value is a lower bound; at 400°/s it reads 0.47 to 2.0 times, no bound. Second sensors differ by 0.09° at most.

| Public flight (logger, Hz) | Coast (s) | Roll (°/s) | Swing rms, early/mid/late/whole (°) | Peak (°) | Tilt (°) |
|---|---|---|---|---|---|
| Macie XL 2 (EasyTimer, 100) [1] | 11.7 | 1 → −1 | 0.26/0.23/0.10/0.25 | 0.54 | 14.6/20.0/37.6/77.5 |
| RIT Testbed 1 (Blue Raven, 500), brakes [2] | 12.7 | 88 → 19 | 0.30/0.67/0.34/0.48 | 1.47 | 14.8/23.9/51.4/89.7 |
| RIT Testbed 2 (controls, 100), brakes [2] | 13.3 | 87 → 19 | 0.60/0.42/0.60/0.56 | 1.20 | 14.7/29.8/63.4/94.1 |
| RIT RISK, IREC 2026 (controls, 100) [2] | 22.7 | 188 → 23 | 0.24/0.28/0.10/0.28 | 0.68 | 17.0/30.7/70.0/89.6 N |
| RIT L1 a (controls, 100) [2] | 9.5 | −668 → −94 | 0.71/1.12/2.03/1.58 | 3.55 | 4.3/12.8 N |
| RIT L1 b (controls, 100) [2] | 9.3 | −1,643 → −112 | 0.35/0.65/1.42/1.05 | 2.94 | 18.7/21.2 N |
| RIT L1 c (controls, 100) [2] | 9.1 | −2,023 → −193 | 0.47/0.42/0.89/0.60 | 1.42 | 13.3/21.7 N |
| RIT OMEN 2024 (payload board, 250) [2] | 24.8 | 32 → 19 | 1.63/0.20/0.05/0.63 | 4.09 | none |
| RIT L1 Grim 2024 (payload board, 500) [2] | 8.4 | −3 → −5 | 0.41/0.31/0.58/0.42 | 1.22 | none |
| UTRGV Itzamna (MARV, 92) [3] | 20.3 | 549 → 67 | 0.30/0.15/0.15/0.23 | 0.78 | 19.5/32.3/69.6/84.8 N |

Windows: the first 2 s after burnout, 2 s at mid-coast, the last 2 s, the whole coast. Roll: at burnout → at the
coast's end. Tilt from vertical at burnout / mid-coast / 2 s before the end / apogee: a logger's column (Testbed 2's
from its Blue Raven) or (N) integrated from the pad's gravity (L1 rows drift after mid-coast). The Testbeds and RISK
flew active air brakes. L1 a, b, c are `2026/AirbrakesL1Tests/`'s flown folders in alphabetical order, testing the
brakes' sensors and filter; the README doesn't say whether brakes were fitted [2]. Hyperion II [4] has no usable
gyro; its logged tilt is 8.8/22.8/63.5/90.8°.

| Window, all 33 flights | n | Swing rms: median, 90th percentile, worst (°) | Peak: the same three (°) |
|---|---|---|---|
| First 2 s after burnout | 33 | 0.45, 1.39, 1.65 | 0.89, 2.28, 4.1 |
| Mid-coast, 2 s | 33 | 0.31, 0.70, 1.2 | 0.49, 1.46, 1.8 |
| Last 2 s (slow rollers: lower bounds) | 26 | 0.16, 1.20, 2.05 | 0.30, 2.12, 3.45 |
| Whole coast | 33 | 0.42, 1.03, 1.6 | 1.36, 2.78, 4.1 |
| Whole coast, the 23 private flights | 23 | 0.36, 0.95, 1.3 | 1.36, 2.31, 2.9 |

- **The private 23** (aggregates only [6]; worst values rounded up to 0.05°): 15 logged at 100 Hz or more, 8 at 19
  to 20 Hz, from 9 flyers or teams and about 17 airframes, none public. Nine were refused: 5 under 18 Hz, 2 of no
  known unit, 1 gyro column no sensor's reading, 1 with a 0.5 s hole. The last 2 s count 26 flights whose coast ends
  within 0.5 s of a barometer's top.
- **Cone or plane.** Of 85 two-second windows over 0.10° rms (public last 2 s kept wherever they end), 47 are near
  a circle (axis ratio over 0.67) and 13 near a plane (under 0.33); early ones mostly cone (19 of 23), late 1 of 10.

## 2. What a gyro can't see: a steady angle (four bounds tried)

1. **The lag behind a turning path (Inference).** A stable rocket trails a curving path by about 2ζΩ/ω + Ω̇/ω² (Ω the
   axis's mean turn rate, ω the swing's, ζ = 0.1 assumed). Private: median 0.04° early and 0.10° at mid-coast (worst
   of 23: 0.9°); in the last 2 s, median 1.0°, worst of 17: 2.7°. Public: up to 0.22°, then 1.92° in the last 2 s.
2. **A trim under roll.** Over five or more roll turns, a transverse rate that follows the roll rate caps a
   body-fixed trim plus the sensor's own tilt: median 2.2° (12 private flights), 1.46° to 3.64° on 5 public ones.
   A second gyro on one reads 0.82° against 1.58°, so much of it is mounting. Without roll there is no bound.
3. **The axis against the inertial path.** Integrated from the pad, their angle's median over the coast's first 2 s
   is 1.0° to 5.5° on 8 public flights and 3.0° at the median of 15 private ones (worst of 15: 11°). Two sensors on
   one flight differ by 0.5° to 6°, and a 5 m/s wind alone is 1.8° at 160 m/s. Nothing under about 5° is resolved.
4. **Wind shear and gusts** show only as the swing they start. Their quasi-steady part is unbounded here.

## 3. What papers and reports add

- **One measured history.** A 1965 Nike Apache's total angle of attack ran 0.1° to 2.0°, about 1°, through 18 s of
  coast from Mach 2.9 to 1.4, after 4° at the booster's burnout. A 20° half-angle cone grew only after the roll
  locked to the pitch frequency, in thin air; the apogee was 8% under prediction (the report says about 9%).
- **Roll resonance** multiplies a trim by about 1/(2ζ), 6 at a damping ratio ζ of 0.085. The pitch frequency falls
  toward apogee, and the roll crosses the swing's line on 16 of the 33 logged flights. **Inference:** an assumed
  trim of 0.14° to 0.5° would peak near 1° to 3°.
- **Team reports:** 9 flights in 8 documents carry attitude data (6 tilt traces, 2 stated angles, 1 video
  estimate); none measures an angle of attack. In the coast the swing is not visible on two, ±1.5° on one, ±2° to
  3° on a gusty one, and 0° to 8° at the roll's period on one, perhaps from how its tilt was reconstructed.
- **Makers and rules** put the edge of a normal ascent near 20° of tilt; Altus Metrum gives its tilt's drift as
  under 0.2°/s ([5] p. 43), 4° over a 20 s coast. The companion note sources these four, with pages.

## 4. The path's angle from vertical

| Where | Logs (the axis's tilt) | Reports (tilt, read off plots) |
|---|---|---|
| Burnout | 13 private: median 7.6°, 2° to 19°; 9 public: 4.3° to 19.5° | 0° to 8° [10]; 10° [8]; 14° [9]; 28° [7] |
| Mid-coast | 9 public: 12.8° to 32.3° | under 8° [10]; 29° [8]; 43° [7] |
| 2 s before the top | 6 public: 37.6° to 70.0° | 72° [7][8]; 3° to 12° [10] |
| Apogee | 13 private: median 72°, 17° to 93°; 6 public: 77.5° to 94.1° | 90° [7][8] |

- The private tilts' 90th percentile at burnout is 15.5°; [7]'s 28° came in ground wind to 20 mph. The path's own
  angle at burnout, integrated from gyros and accelerometers: median 6.2°, 90th percentile 12.9°, worst of 15: 16°
  (private); 5.0° to 20.4° on 8 public flights. Once the swing dies the tilt stands in for the path's angle
  (**Inference**). The largest in any report is about 33°, by eye ([11] p. 14).
- **Before any wind,** rails sit 0° to 10° off vertical: the codes allow 20° ([12] §13-6), Student Launch cants 5° to
  10° ([13] rule 1.9) and IREC sets 84° ± 2° of elevation ([rules for 2027](rules-2027.md)). **Inference:** with
  little drag the tilt is atan(v_h/(g·t)), v_h the horizontal speed and t the time left: 45° at 2 s for 20 m/s.

## 5. What drives it

- **A soft pitch response.** Over the 23 private readings (Spearman rank correlations, permutation p; 30 tried, 4
  under 0.05), early rms against the early swing frequency gives ρ = −0.64 (p 0.003): flights that swing slowly
  swing wide. Mid-coast rms falls with the coast's length (−0.59, p 0.003) and with peak Mach (−0.44, p 0.04). The
  stability margin was not tested: the collection states none, and none was computed.
- **Roll.** Whole-coast rms against roll at burnout: +0.27 (p 0.22). The three public L1 flights, rolling 668°/s to
  2,023°/s at burnout, grow from 0.35° to 0.71° early to 0.89° to 2.03° late, but only 1 of 6 private flights
  rolling 300°/s or more grows so, and a fast roller's late value is no bound (section 1).
- **Wind is not established in the logs:** stated wind +0.44 (n=8, p 0.28); ERA5's 10 m wind −0.14 (n=23, p 0.52).
  At the rail the angle is atan(w/V): 20° to 29° at the codes' 20 mph limit and the events' least rail speeds
  (**Inference**). Three reports' tilts turn 1.2 to 7 times that angle for their stated ground wind.
- **A gust (Inference)** of 1.2 m/s, one standard deviation on a summer afternoon
  ([gusts](boundary-layer-gusts-dispersion.md)), is 0.3° at 250 m/s, 0.7° at 100 m/s and 3.4° at 20 m/s.
- **Thrust misalignment** acts in the burn only ([its note](hobby-thrust-misalignment.md)); the swing it leaves
  halves in about 1.3 cycles at ζ = 0.085 (**Inference**).
- **Thinning air.** Entering the atmosphere, a swing's envelope goes as density to the −1/4 ([14] eq. 30, p. 17).
  **Inference:** with stiffness changing slowly it goes as dynamic pressure to the −1/4, so slowing from 250 m/s to
  22 m/s (130 times less) could grow an undamped swing 3.4 times. Damping and drag change this: not a bound.

## 6. What an angle costs, and levels for the synthetic check

Drag along the path rises by 0.8 to 1.34 times C_Nα·α² in a range test and a tunnel test; the axial force that an
accelerometer reads moves less, either way (the companion, section 6). **Inference:** with C_Nα of 8 to 15
per radian and C_D of 0.45 to 0.6, drag rises 0.3% to 1.4% at 1°, 1.3% to 5.4% at 2° and 4% to 17% at 3.5°. The cost
follows the mean of α², so the swing's rms is the angle to use: 0.1% to 0.5% of drag at the 33 flights' pooled 0.62°.
By the apogee-bias note's 0.31% to 0.57% of apogee for 1% of drag, +8.01% needs 14% to 26% more drag: 3.2° to 8.9°;
+3.71% needs 2.2° to 6.1°. Those sensitivities are for drag over the whole flight: the coast alone would need more.

| Level for the check | Value | From |
|---|---|---|
| Swing, whole-coast rms | 0.15°, 0.42°, 1.03°, 1.6° (least, median, 90th, worst of 33); peak 4.1° | section 1 |
| Swing, first 2 s | 0.45°, 1.4°, 1.65° rms | section 1 |
| Total angle of attack | 1° (0.1° to 2.0°) in a quiet coast; 4° at burnout | one sounding rocket, section 3 |
| Last 2 s | 1° to 2.7° of lag; 3° to 7° for a gust at 20 to 10 m/s | **Inference**, sections 2, 5 |
| Roll locked to pitch | 20° half angle | one flight in thin air, section 3 |
| Path from vertical at burnout | 2°, 8°, 15°, 20°; 28° in a 20 mph wind | section 4 |
| Path from vertical, last 2 s | 38° to 70°; 3° to 12° on the straightest | section 4 |
| Axial force at an angle | 1 + k·α², k from −13 to +25 per rad² (**Inference**) | the companion, section 6 |

## What this suggests

- **M2.15a's levels can come from section 6's table.** With k of 25, an axial accelerometer's reading moves 0.13%
  at the median swing and 2.0% at the worst, so the angle should matter to it mostly in the coast's last seconds.
- **The apogee-bias note's coning paragraph can point here:** the swing is worth 0.1% to 0.5% of drag, Project R's
  figure is a tilt, and a steady angle under 5° is still open.
- **Gyro readers:** AltOS's `gyro_*` can be taken as °/s, with the tilt closure as the test; a header can be wrong (a
  reader taking `dps` as written would read the RIT module 57.3 times low).
- **A pitch reading from gyro logs** needs a trend longer than 3 s late in the coast, and a second sensor.

## Open questions

- A steady angle under about 5° needs the air's direction: GPS velocity with a wind profile, or a flow probe.
- Is the fast rollers' late growth resonance or the sensor's cone? How does the swing run with stability margin?
- No source read gives a hobby rocket's trim, damping ratio or late-coast swing under 0.75 Hz, nor the AltOS gyro
  columns' unit; one board's unit rests on its descent spin alone.

## Sources

All read 2026-12-12. The four log repositories are MIT: cached and cited. Team reports state no license: cited only.

1. <https://github.com/rlhatcher/rocketry-files> at 2ddcaf88: `macie/flights/MRC Summer 26/maciexl-2-et.csv`.
2. <https://github.com/RIT-Launch-Initiative/flight-data> at ffa9f44f: the `2026/` and `2024/` flights named above.
3. <https://github.com/Lmx154/RL-RocketPy-Notebook> at 80c9cd6a: `data/Lonestar_2026_Itzamina/`.
4. <https://github.com/werocketry/Hyperion-II> at efda132f: `flight-data/2025-08-21_primary_blueraven_lr.csv`.
5. Altus Metrum's manual 1.9.22.2, Creative Commons ShareAlike 3.0. <https://altusmetrum.org/AltOS/doc/altusmetrum.pdf>
6. The project's private flight collection, read through its manifest. Aggregates only.
7. NC State Tacho Lycos, 2025 flight readiness review, Fig. 6.11, p. 84. <https://ncsurocketry.org/report-archive/>
8. Florida (Team 116), 2024 Spaceport America Cup report, Fig. 137. <https://www.soundingrocket.org/2024-sa-cup.html>
9. Toronto Metropolitan (Team 604), IREC 2026 report, Fig. 27, p. 46. <https://www.esrarocket.org/past-irec-events>
10. Kierulf, ICAS 2022-0414, Fig. 11. <https://www.icas.org/icas_archive/ICAS2022/data/papers/ICAS2022_0414_paper.pdf>
11. NC State Tacho Lycos, 2019 flight readiness review addendum, in the archive of [7].
12. Tripoli Rocketry Association, Unified Safety Code v2, effective January 2026. <https://www.tripoli.org/safety>
13. NASA, Student Launch 2027 Handbook, a US government work.
    <https://www.nasa.gov/wp-content/uploads/2026/08/g-739882-2027-sli-handbook-508-aug5.pdf>
14. Allen, NACA TN 4048, 1957 (NTRS: public use permitted). <https://ntrs.nasa.gov/citations/19930084822>

[adr360]: ../decisions/0360-the-2026-11-19-review-drag-in-the-coast-held-to-accelerometer-logs-predictions-first.md
