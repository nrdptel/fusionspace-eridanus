# How far a u-blox height is from an independent truth while moving

This note asks how far a u-blox receiver's own height strays from an independent truth while moving, over the 1 to
3 minutes between a pad mean and apogee. It serves the truth's error bar for intervals awaiting a truth apart from
the barometer ([#981], [#1052]) and the pairs check of [evidence row G42](../evidence.md#g42) ([#1782]). It builds
on [gnss-apogee-height-error] (at rest: 5 m at one standard deviation, 27 m at worst) and explains part of its
balloon figure, 17 to 19 m. Read 2026-12-10. **Inference** marks this note's own reasoning, scripts and plot readings.

**In short.** No test found logs a u-blox M8, M9 or M10's own height while moving in open sky beside RTK, PPK,
radar or optics. On two drone flights in open sky [M1], computed here, a ZED-F9P's own fix (a dual-frequency F9, not
an M8 to M10) changes against fixed RTK, from a window-start mean, by an RMS of 0.8 to 2.9 m after 60 s and 2.7 to
8.1 m after 180 s, worst 10.7 m; once it rose 9 m in 75 s while the true height held. The one M8 found in motion,
a power-saving ZOE-M8B on one balloon beside an RS41 sonde [R1], differs by an SD of about 19 m; in one 3-minute
stretch it sat 12.9 m below its first minute's mean a minute later, 17.9 m after two. The balloon MAX-7Q's 17 to
19 m [B1] compares absolute heights from 19 climbs, pooled in a way the paper doesn't state: a datum mix-up doesn't
explain it, a newer chip isn't shown to help, sub-second skew adds under 2 m, launch alignment is unbounded, and
each flight's offset (the reference's own GPS error included) cancels above a pad mean. With a pad mean within a
minute of apogee the drone's F9P matches the 5 m budget; by 3 minutes the bar is about 9 m (**Inference**, §6).

## 1. What exists

- **Searched**: drone PPK papers, the PX4 public log index [X1] (a keyword scan of 501,320 logs for RTK beside a
  second receiver found one, a ground rover), u-blox sondes, rockets (parent note §4). None fits; the nearest:

| Set | Receiver | Truth | Sky | Basis |
|---|---|---|---|---|
| MARS-LVIG drone, 2 flights [M1] | ZED-F9P own fix, 10 Hz | DJI M300 fixed RTK | open | computed here |
| COMPLETE balloon, 1 flight [R1] | ZOE-M8B, Super-E | Vaisala RS41-SG | open | paper; inset by pixel |
| Storm Tracker balloons, 19 [B1] | MAX-7Q (u-blox 7), 1 Hz | Vaisala RS41-SGP | open | paper |
| smartLoc car, 4 drives [C1] | EVK-M8T own fix, 5 Hz | NovAtel SPAN RTK/INS | city | computed here |

## 2. A drone in open sky: a ZED-F9P's own fix against RTK (computed here)

- **Rig** [M1] pp. 3, 5, 6, Table 3 p. 8: a DJI M300 RTK quadrotor, a u-blox ZED-F9P on top logging raw data and its
  own fix (10 Hz) beside the M300's RTK, "position only ground truth" (5 Hz). The RTK flag reads 50, "integer
  narrow-lane", on all 1,988 and 2,053 samples [D1]. Dynamic model and SBAS are unstated. CC BY-NC-SA 4.0 [M2].
- **Time matching** (computed here). The u-blox stamp is GPS time, 18.3 s (airport) and 18.0 s (island) ahead of
  the bag's clock, 18 s of it leap seconds; the RTK stamp is the bag's clock ([M1] §3.3 p. 6 syncs the sensors to
  GPS time by the RTK receiver's pulse per second). After the 18 s, the shift that best aligns 1 s height changes is
  0.06 to 0.14 s: under 0.5 m at the flights' peak vertical speed, 3.4 m/s. Results use no shift.
- **Flights.** Airport: 397 s, climb to 80.6 m above the start, hover, descent. Island: 391 s, climb to 90.7 m.
  u-blox height is interpolated to each RTK epoch. A window starts every 10 s; its end-point is the mean over its
  last 1 s less the mean over its first 10 s (30 s in brackets): the apogee-like quantity.

| u-blox minus RTK height | Airport | Island |
|---|---|---|
| Airborne (over 10 m up): mean, SD | −2.0, 4.7 m | −5.6, 1.6 m |
| End-point after 60 s: RMS, worst (34 windows, about 6 independent) | 2.9 (2.5), 7.7 m | 1.0 (0.8), 2.1 m |
| After 120 s: RMS, worst (28, about 3) | 5.7 (5.3), 10.0 m | 1.9 (1.7), 2.7 m |
| After 180 s: RMS, worst (22, about 2) | 8.1 (7.7), 10.7 m | 2.9 (2.7), 4.2 m |

- **The end-point's mean isn't zero** (airport +1.8, +4.5, +7.4 m; island −0.8, −1.7, −2.7 m at 60, 120, 180 s), so
  RMS sizes it. Neither side's datum is stated, so the plain mean isn't read as a bias.
- **What drives it** (15 s means). Airport: within 0.3 m of −8.6 m from before take-off through the climb and about
  50 s of hover, then up to +0.1 m by 180 s and +2.7 m by landing. The RTK height held at 80.0 to 80.1 m through the
  rise and the u-blox fix moved 2 to 3 m north against it, so the step is the u-blox's (**Inference**: a change in
  satellites or filter state; the decoded topics don't say). Island: a steady fall from −2.1 to −7.6 m over 390 s.
- **So** the error drifts and steps rather than scattering, and grows with the time since the reference. At 60 s
  the moving figures sit inside the pad logs' at rest ([gnss-apogee-height-error] §2: RMS change 0.95 to 3.43 m over
  60 s, 1.58 to 5.06 m over 180 s); at 180 s the airport's 8.1 m sits above (**Inference**). Two flights and about
  2 to 6 independent windows each: a sample, not a bound.
- **Limits** (**Inference**). A single-band M8 to M10 can't remove the ionosphere's delay as a dual-frequency F9P can,
  so its error is likely no smaller; a drone at 3.4 m/s says nothing of a filter just after boost.

## 3. A u-blox M8 on a balloon against an RS41 (one flight)

- **Rig** [R1] pp. 5, 14 to 16: the COMPLETE radioprobe's ZOE-M8B in Super-E, u-blox's power-saving mode, a packet
  every 3 to 4 s, on 9 June 2021 at Levaldigi Airport, Cuneo, hung 80 cm from an operational RS41-SG after GNSS
  interference on an earlier flight with the boards together. Fig. 8b: altitude RMSE 22.3 m, mean bias +11.05 m,
  so an SD of about 19.4 m (√(22.3² − 11.05²); **Inference**). Time matching, height type and geoid are unstated;
  the EGM96 geoid there is +49.75 m [N1], so a datum mix-up would show as about 50 m: excluded (**Inference**). The
  reference's latitude and longitude held still for 20 to 40 s at a time (p. 16); its altitude's resolution is unstated.
- **The inset of Fig. 8b, read by pixel** (±0.5 m; **Inference**). 10:26:30 to 10:29:29, near 5 km: the
  difference runs +6.6 to +11.9 m, then falls to −9.2 m within about 60 s; its largest change within 60 s is
  20.5 m. The first minute's mean is +8.8 m and its own SD 1.4 m; from that mean the difference is +3.1 m at 60 s,
  −12.9 m at 120 s and −17.9 m at 178 s. The reading's mean, +1.65 m, matches the dashed line drawn at +1.68 m.
- **Caveats.** One stretch of one flight, in a power mode a tracker wouldn't use: u-blox gives horizontal accuracy
  as 2.5 m CEP continuous, 3.5 m in Super-E's default setting and 4.0 m in its power-save setting, no vertical
  figure [R2] Table 1 p. 7. The paper states its altitude as ±7.0 m ([R1] Table 1 p. 6). A lead, not a bound.
- **Other u-blox sondes.** The KITsonde EL-18 dropsonde, with "the same circuitry" as Graw's DFM-17, has a MAX-M8C
  ([K1] p. 3165), so the DFM-17 likely does; height uncertainty is stated under 8 m (k = 2) for the EL-18 ([K1]
  Table 1 p. 3167) and under 8 m for the DFM-17 ([K2] p. 2): claims. The Storm Tracker's 1,029 co-launches to 2022
  compared no heights ([B3] pp. 5 to 7); its revised text names a MAX-7Q ([B3] author replies).

## 4. City streets: a u-blox M8T against RTK/INS (computed here)

- **Rig** [C1]: four drives in Berlin and Frankfurt, 1.6 to 5.0 km each, 32 to 49% of signals not in line of sight;
  the EVK-M8T's own fix and a NovAtel SPAN RTK/IMU solution (height σ median 0.006 to 0.036 m) share rows keyed on
  GPS time of week. CC BY-NC-SA 4.0, academic use.
- **Measured.** u-blox minus reference: mean +8.2 to +16.7 m, SD 7.0 to 18.9 m; change from a 30 s start mean,
  end-point SD 7.1 to 9.8 m after 60 s, 6.0 to 19.3 m after 180 s, worst up to 53 m (10 s start mean). The
  receiver's own vertical accuracy estimate (vAcc, Frankfurt) had a median of 1.4 to 1.7 m, 6 to 14 times under
  the measured SD (**Inference**). A rocket's sky is open, so these aren't the budget's numbers.

## 5. What the balloon MAX-7Q's 17 to 19 m measures

- **Method** [B1], [B2]. July 2018, Wu-Chi, Taiwan: 19 co-launches of an RS41-SGP with two MAX-7Q Storm Trackers
  taped on (p. 5399), each at a record a second (p. 5400), put on "the same time coordinate", a common time axis
  ([B2] author reply 1 p. 1); no clock alignment is described. The T and RH profiles span 200 to 6,000 m in 20 m
  bins (p. 5401); Table 5's height row states no range. Fig. 11 by eye: 7,300 m in 2,000 s, 3.7 m/s, so 200 to
  6,000 m would take 26 minutes (**Inference**). Unstated: pooling, whether the RS41's "altitude" is GPS or
  geopotential, the geoid, launch alignment. No per-flight means or height-difference figure; data on request.
- **The truth is a u-blox too.** In GRUAN's description of the standard ground system, the RS41-SGP's height comes from
  its u-blox 6 GPS with the ground station's differential corrections ([G1] pp. 21 to 22); [B1] doesn't say. GRUAN
  measured its random part on a mast as about 1.0 m, noting a slow systematic pattern in the raw heights (pp. 81 to 83),
  and budgets a part common to a whole profile as VDOP × 5 m, from u-blox's stated vertical accuracy (p. 84): a budget,
  not a measurement. Twin RS41s share satellites and corrections, so their agreement under 6 gpm [V1] can't see that
  part. The parent note's reading that the 17 to 19 m is "nearly all the u-blox's" overreaches (**Inference**).

| Candidate cause | Sign and size (**Inference** unless cited) | Verdict |
|---|---|---|
| Ellipsoid against sea level | Geoid at Wu-Chi +18.06 m [N1]: a mean near ±18 m | Excluded: means −4.5, −3.4 m |
| Geometric against geopotential | Tracker geometric ([B2] reply 2 p. 3): mean +7.5 m, SD 4.7 m | Wrong sign |
| Sub-second time skew | At most ±0.5 s × 3.7 m/s = ±1.9 m | Small |
| Launch-time offset | 3.7 m a second, near-constant in a flight | Unbounded; cancels above a start mean |
| Receiver generation | The M8 sonde's SD is about 19.4 m (§3) | Not shown to matter |
| The reference's own GPS | Common to a profile, budget VDOP × 5 m [G1] | Cancels above a start mean |
| Drift through a flight | 3 to 18 m within 3 minutes (§2, §3) | Likely large over 26 minutes |

- **Geopotential row**: H = (g(φ)/g₀)·R·z/(R + z), g(φ) = 9.789 m/s² at 24.25° N, R = 6,371 km, a steady climb;
  a geometric height z reads high by 0.4 m at 200 m and 16.4 m at 6,000 m, over 200 to 6,000 m.
- **Verdict** (**Inference**). Of the topic's three causes: generation isn't shown to matter (the M8 did no better on a
  balloon); time matching adds under 2 m if both records carry GPS time, which the rig allows but the paper doesn't
  state; absolute against start-relative is the likeliest. The 17 to 19 m holds each flight's offset (the reference's
  GPS term included) and drift over a climb of up to 26 minutes, many times an apogee's span. The paper can't split the
  two, so it doesn't set an apogee's bar.

## 6. Numbers for the truth's error bar (Inference)

The budget's terms ([gnss-apogee-height-error] §8), the drone's worse flight for the drift, by time to apogee:

| Term, one SD | 60 s | 120 s | 180 s | Basis |
|---|---|---|---|---|
| Height change from the pad mean | 2.9 m | 5.7 m | 8.1 m | drone, airport, end-point RMS (§2) |
| Filter at the top, settled | 4 m | 4 m | 4 m | one flight's median SE |
| Sampling at 1 Hz | 0.37 m | 0.37 m | 0.37 m | at 2 Hz or faster under 0.1 m |
| **Root-sum-square** | **5.0 m** | **7.0 m** | **9.0 m** | |
| Worst: drift's worst + 12.9 + 1.23 + 0.4 m | 22.2 m | 24.5 m | 25.2 m | the budget's 27 m covers them |

- √(2.9² + 4² + 0.37²) = 4.95, √(5.7² + 4² + 0.37²) = 6.97, √(8.1² + 4² + 0.37²) = 9.04 m; worst drifts 7.7, 10.0
  and 10.7 m (§2). The M8 sonde's 17.9 m after 178 s would make it 32.4 m, about 33 m. Two-sided: the drone's
  end-points ran high on one flight and low on the other.

## What this suggests

- **#981 and #1052's truth bar.** Count coverage on 5 m when apogee comes within about a minute of the pad mean's
  end, 7 m at 2 minutes, 9 m at 3: a choice resting on one receiver class in open sky, the smaller bar as the parent
  note's rule asks. Report the balloon's 19 m beside it and never pass a flight on it: it holds what a pad mean
  removes. The worst stays 27 m in open sky, 33 m if the M8 sonde's stretch is typical.
- **Take the pad mean late.** The drift grows with time from the reference, so a pad mean ending just before liftoff,
  once the fix has settled, beats an earlier one; 30 s means did slightly better than 10 s ones (§2).
- **G42's pairs check** ([#1782]). With the receiver at 5 m, the 90% half-width at 1 km becomes √(11² + (1.645 ×
  5)²) = 13.7 m to √(16² + (1.645 × 5)²) = 18.0 m, against 33 to 35 m with 19 m. A flyer's 43 tracker and
  corrected barometer apogees differ by an SD of 30 m [H1], more than these sets show for the receiver: lag, radio
  gaps or a filter still settling (the parent note's screens) are likelier causes than the height's noise.
- **A flight to confirm**: a 10 Hz epoch-stamped M10 and an RTK or PPK receiver on one airframe, as the parent note
  asks; the remaining 9 MARS-LVIG GNSS sequences would add windows with the same scripts.

## Open questions

- No M8, M9 or M10's own fix, moving in open sky, beside RTK or PPK: an M10's 60 s figure is inferred from an F9P.
- Why the airport fix stepped: the bag's `receiver_pvt` topic, not decoded, may name a satellite change.
- The 2022 WMO intercomparison report, IOM-143 [W4], is behind a verification page with no archived copy; its German
  maker's sonde (likely Graw's DFM-17) heights are the nearest unread set. Its data [Z1] are CC BY-NC-SA, and a study
  within 5 years of the report needs each exploited maker's agreement, so none is computed here.
- Hwang et al.'s RS41 height type and launch alignment; a continuous-mode M8 or M10 sonde beside an RS41 at 1 Hz.
- The dynamic model's effect: u-blox says only that the airborne models "can result in a higher standard deviation
  in the reported position" ([U1] §8.1 p. 22; [U2] §2.2.1 p. 16). No source sizes it.
- Not reached: DTIC report AD1055241 (HTTP 403); the published version of [R1] (Measurement, 2023).

## Sources

Read 2026-12-10. [M1], [C1] data CC BY-NC-SA 4.0, academic use: aggregates only, data cached under `refs/`. [B1] to
[B3], [K1] CC BY 4.0. [R1] arXiv license, [G1], [W4], u-blox, Vaisala, Graw: cite only.

- [M1] Li et al., MARS-LVIG dataset, Int. J. Robotics Research (2024), doi:10.1177/02783649241227968,
  <https://lawrence-cn.github.io/files/IJRR-LVIG.pdf>. [M2] <https://mars.hku.hk/dataset.html> (sequences
  HKairport_GNSS03, HKisland_GNSS03). [D1] DJI OSDK reference, Telemetry::RTK, posHealthFlag:
  <https://developer.dji.com/onboard-api-reference/structDJI_1_1OSDK_1_1Telemetry_1_1RTK.html>.
- [C1] smartLoc GNSS dataset, TU Chemnitz, <https://www.tu-chemnitz.de/projekt/smartLoc/gnss_dataset.html.en>.
- [R1] Abdunabiev et al., COMPLETE radioprobe, arXiv:2301.09928v3 (2023), <https://arxiv.org/abs/2301.09928>.
  [R2] u-blox ZOE-M8B data sheet UBX-17035164 R07.
- [B1] Hwang, Lin, Yu, Atmos. Meas. Tech. 13, 5395 to 5406 (2020), doi:10.5194/amt-13-5395-2020. [B2] Its
  discussion amt-2020-47, <https://amt.copernicus.org/articles/13/5395/2020/amt-13-5395-2020-discussion.html>.
  [B3] Kuo et al., egusphere-2024-661, <https://egusphere.copernicus.org/preprints/2024/egusphere-2024-661/>;
  J. Meteor. Soc. Japan 103 (2025), doi:10.2151/jmsj.2025-029.
- [G1] Sommer et al., GRUAN-TD-8 v1.0.0 (2023), RS41 data product, <https://www.gruan.org/gruan/editor/documents/
  gruan/GRUAN-TD-8_RS41_v1.0.0_20230628_final.pdf>. [V1] Vaisala B211316EN-A (2013), as in the parent note.
- [K1] Kottmeier et al., Atmos. Meas. Tech. 18, 3161 to 3178 (2025), doi:10.5194/amt-18-3161-2025. [K2] Graw
  DB-DFM-17-EN V01.06, <https://www.weather.gov/media/upperair/Documents/DB-DFM-17-EN_V01.06.pdf>.
- [W4] WMO IOM Report No. 143, <https://library.wmo.int/records/item/68808> (not reached); campaign page
  <https://www.gruan.org/community/campaigns/uaii2022>. [Z1] <https://zenodo.org/records/10160684>.
- [U1] u-blox 8 / M8 Receiver Description UBX-13003221 R28. [U2] MAX-M10S Integration Manual UBX-20053088 R05.
- [N1] GeographicLib GeoidEval, EGM96, <https://geographiclib.sourceforge.io/cgi-bin/GeoidEval>. [X1] PX4 Flight
  Review index, <https://review.px4.io/dbinfo>. [H1] R. Nakka, <https://www.nakka-rocketry.net/apogee.html>.

[gnss-apogee-height-error]: gnss-apogee-height-error.md
[#1052]: https://github.com/nrdptel/fusionspace-eridanus/issues/1052
[#1782]: https://github.com/nrdptel/fusionspace-eridanus/issues/1782
[#981]: https://github.com/nrdptel/fusionspace-eridanus/issues/981
