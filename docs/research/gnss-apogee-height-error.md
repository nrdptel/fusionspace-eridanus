# How far a hobby GNSS receiver's apogee height is from the truth, and how late

This note sizes the error of an apogee read from a hobby tracker's u-blox-class GNSS fixes as a height above the pad,
and how late the highest fix comes. It serves intervals awaiting a truth apart from the barometer ([#981], [#1052]),
[evidence row G42](../evidence.md#g42) ([#1782]), the 2026-12-08 [idea][ideas-12-08] asking for the receiver's height
error and lag at apogee, and a check of [#1786]'s direction. It builds on [gnss-in-boost](gnss-in-boost.md) and the
notes it links. Read 2026-12-10. **Inference** marks this note's own reasoning, scripts and plot readings.

**In short.** Built from parts, a settled u-blox fix's apogee (u-blox 7, M8 or M10), as a height above a pad mean,
carries about **5 m at one standard deviation and 27 m at worst** (**Inference**, §8): 3 m (worst 11.6 m) of drift
over a flight's 1 to 3 minutes in six public pad logs, 4 m (12.9 m) that one flight can't exclude for the filter at
the top, 0.37 m (1.23 m) from sampling at 1 Hz, and at most 0.4 m of geoid slope. Unconfirmed in motion: a MAX-7Q on
19 balloon launches differed from a Vaisala RS41 sonde by −4.5 ± 16.7 and −3.4 ± 19.3 m [B1], and one flyer's 43
tracker and temperature-corrected barometric apogees differ by an SD of 3.2% (30 m), worst −12.3% (−99 m) [H1]. An
epoch-stamped log's highest fix is late only by sampling (±T/2); Altus Metrum logs run 0.2 to 1.1 s late. A radio gap
over the top (10 s reads up to 123 m low) and a filter not settled after boost need screens, not error bars. The
geoid's offset cancels above the pad; mixing ellipsoid and sea-level heights costs 17 to 37 m.

## 1. What the makers state and the FAA measures, at rest

- **Makers.** u-blox's NEO-7, M8, M9 and M10 data sheets state horizontal accuracy only: 2.5, 2.0 or 1.5 m CEP, mostly
  "24 hours static, -130 dBm" [U2]. Only the NEO-6 gives 3-D figures [U1] Table 2 p. 6: "SEP: <3.5m", implying a
  vertical σ of at most 1.2 times the horizontal, about 2.5 m (**Inference**), and "< 2 m (3D, R50)" with SBAS and
  PPP.
- **FAA** [F1] Table 5-2, Q4 2024 to Q4 2025, 1 s GPS fixes without SBAS at 14 lower-48 WAAS reference stations (fixed
  sites, not hobby modules): 95% vertical error 3.09 to 8.86 m (quarterly medians 3.3 to 7.0 m), 1.0 to 3.6 times the
  95% horizontal radius, 99.99% up to 21.30 m; 7.98 to 12.39 m at 95% on the 2025-11-12 storm day (#132 Table 6-1).
- **Tests.** A ZED-F9P's single-point fixes, after forced restarts (Table 1) and in a zero-baseline run (Table 3)
  [P1]: vertical RMS 3.56 to 5.22 m, 95% 5.99 to 10.13 m, horizontal 95% 2.04 to 2.75 m. Seven u-blox M8, M9, F9 on
  one antenna: 12 h mean heights spread 2.18 m, horizontal 0.60 m [P2] pp. 37 to 39.

## 2. How much a fix's height moves over a flight's minutes

Six public u-blox tracker logs at rest on the pad over 900 s (Featherweight M10 P02, P04, P19; TeleMega P43, P44 and
TeleMetrum P56, a MAX-7Q or MAX-8Q by board version [T2]; labels of [ublox-fix-time-correlation] §3), every 1 s pair
(**Inference**): height's RMS change is 0.95 to 3.43 m over 60 s (median 2.07 m) and 1.58 to 5.06 m over 180 s (median
2.95 m); from a 60 s pad mean to a fix 60 to 180 s later the medians are 2.27 to 2.93 m, the worst log 5.47 m. The
largest change within 180 s is 13.1 m fix to fix, 11.6 m from a pad mean. At 180 s the change over each log's σ is
0.97 to 1.72 against 1.41 for white noise: mostly decorrelated, as height's 1/e of 54 to 222 s (same note) predicts.

## 3. A satellite height on a rising platform: radiosondes

- **A u-blox chip against a truth** [B1]: two MAX-7Q sondes (1 Hz) taped to a Vaisala RS41-SGP, 19 launches compared
  from 0.2 to 6 km: −4.5 ± 16.7 m and −3.4 ± 19.3 m (Table 5, p. 5403). Twin RS41s differ with an SD under 6 gpm [V1]
  p. 9, each under 4.3 m, so the spread is nearly all the u-blox's, time matching included (**Inference**); heights
  are absolute, not above a pad.
- **WMO intercomparisons.** Mauritius 2005 [W2], 62 flights: GPS heights agreed within ±20 m on average (p. 29),
  random error 4 to 15 m (pp. 30 to 31); one system's 2-minute smoothing put the balloon's top over 1 km low (pp. 28
  to 29). Yangjiang 2010 [W3], read by eye from Figs 9.3.1 and 9.3.2: from 0 to 3 km the systems' offsets span about
  −14 to +12 gpm, most within ±5, random error about 3 to 10 gpm (**Inference**); a wrong antenna height made one
  system's heights all 5 m low (p. 154). No chip is named.
- **Guides.** The CIMO Guide [W1] puts GPS heights at 10 to 20 m (§12.3.6.1); a 1 hPa mismatch between antenna and
  surface barometer biases a whole flight 10 m (§12.3.7.1). The RS41 is stated at 10 gpm (k = 2) [V1] Table 1 p. 4.

## 4. Rockets and hobby pairs

- **No paper found** sets a hobby or sounding-rocket receiver's apogee beside radar, optics or a differential fix. On
  Prometheus (Mach 0.9, 3.9 km) two u-blox-based Altus Metrum boards agree within ±4 m from 16 s through apogee
  ([smoother-truth-flights](smoother-truth-flights.md) §4): that bounds only the error they don't share.
- **One flyer's 43 flights** [H1]: a Big Red Bee BRB900 tracker beside a Raven altimeter, apogees 416 to 1,397 m above
  ground, ground temperature −25 to +30 °C. Its part is unstated: a 2018 post calls one BRB900 a "ublox 7" in "air
  mode" [H2], an older one had a NEO-6 ([tracker-fix-noise-and-gaps] §1), today's a SAM10 (gnss-in-boost §2). GPS
  minus temperature-corrected (linear lapse) barometric apogee: mean −0.7% (−6 m), SD 3.2% (30 m), range −12.3% to
  +4.7% (−99 to +45 m); without two outliers, mean −0.2%, SD 2.3% (24 m); uncorrected, mean −3.5% (SD 5.5%).
- **What is left for the receiver** (**Inference**). The soundings put the pad-temperature correction's spread at 1 km
  at 0.65% pooled, 0.99% on days over 10 K colder than standard ([known-air-height-error](known-air-height-error.md)
  §3); removing it leaves 3.0 to 3.1% (2.1 to 2.2% without the outliers) on the receiver, its lag and the altimeter.
  The flyer blames the low GPS apogees on a lag seen through ascent and past apogee; logging mode unstated.

## 5. The top of the coast: the receiver's filter

- **Dynamic models** (limits: gnss-in-boost §1): none states an acceleration limit or a filter constant [U5] pp. 21 to
  22, [U6] pp. 15 to 16; no tracker maker names its model (gnss-in-boost §2); at the top's near-zero speed no speed
  check fails (**Inference**).
- **Theory** (**Inference**). A constant-velocity filter on positions, under steady acceleration a, peaks on time but
  reads a/ωn² high (ωn its natural frequency); a pure output delay moves the peak late with no height error. Simulated
  on a coast from 200 m/s with 3 m fixes, position-only filters read +3.7 to +122 m high, Doppler-aided ones +0.1 to
  +0.9 m at 5 to 10 Hz and +9.4 to +12.6 m at 1 Hz: bounds for a class of filter, not a receiver.
- **Measured at the top** (**Inference**, [D1]). At equal barometric heights the day's air cancels, so up − down = L −
  τ(v_up + |v_down|) gives the height offset L left at the apex. On Prometheus's two boards (1 Hz, whole meters), in
  the top 300 and 700 m (overlapping windows): L = +4.5 ± 4.2 and +3.4 ± 3.7 m (TeleMetrum), −1.6 ± 4.6 and −3.7 ± 3.5
  m (TeleMega), τ = 0.24 to 0.51 s. None lies over 1.1 standard errors (3.5 to 4.6 m, median 4 m) from zero; two span
  −10.8 to +12.9 m. Deeper windows (coast at 150 to 230 m/s) give −9 to −31 m: barometer error at speed or filter lag,
  inseparable.
- **Featherweight at 10 Hz** [D3], [D4]: in three clean logs the last 4 s fit a parabola of −9.8 to −11.2 m/s²
  (residual SD 0.03 to 0.34 m), the highest fix within 0.05 m of its apex, its vertical speed zero 0.0 to 0.1 s later.
  On one IREC flight, after fixes lost in boost, the highest fix came with the vertical speed still +16.5 m/s (zero
  2.2 s later), a filter still converging; on another the ejection lifted it 2.2 m above the parabola (**Inference**).

## 6. Sampling, radio gaps and how late

- **Rates** [T1], [T2], ([tracker-fix-noise-and-gaps] §4): Featherweight logs 10 Hz in ascent and radios 1 Hz; Altus
  Metrum logs 1 Hz in whole meters (±0.5 m more); Eggfinder and BRB900L run at 1 Hz; BeeLine radios every 5 s.
- **Sampling** (**Inference**). Near the top h = H − g t²/2; with the nearest fix δ from the apex (|δ| ≤ T/2, phase
  random) the highest fix reads g·δ²/2 low: worst g·T²/8, mean g·T²/24, SD g·T²/√720, drag changing these under 3%. At
  1, 2, 5 and 10 Hz the worst is 1.23, 0.31, 0.049 and 0.012 m, the mean 0.41, 0.10, 0.016 and 0.004 m, the SD 0.37,
  0.09, 0.015 and 0.004 m; the fix's time is off by an SD of T/√12: 0.29, 0.14, 0.058 and 0.029 s.
- **A gap of G s over the top** reads up to g·G²/8 low, g·G²/24 on average: 19.6 m (mean 6.5 m) for 4 s, 122.6 m (mean
  40.9 m) for 10 s. Radio logs lose a median 28% of 1 s bins in descent ([tracker-fix-noise-and-gaps] §5).
- **How late.** u-blox ties each solution to its navigation epoch (iTOW) [U5] §9.3, [U6] pp. 48 to 49, so an
  epoch-stamped log (Featherweight, UBX) is late only by sampling. Altus Metrum's logs seem stamped on arrival
  (**Inference**; no document says): on three logs of two flights [D1], [D2] the GNSS apex came 0.47 to 0.74 s after
  the barometer's in ±4 s fits, 0.50 to 1.10 s in wider ones; the equal-height fit gives 0.24 to 0.51 s. Radio logs
  add an unmeasured delay (u-blox's one stated latency, 15 ms, is a dead-reckoning part's [U7]). At the top a delay τ
  costs g·τ²/2 of height if clocks are matched by stamp: 2.7 m at 0.74 s, 5.9 m at 1.1 s (**Inference**).

## 7. Datum: ellipsoid, sea level and the pad

- **Reported.** GGA gives height above sea level beside the geoid separation; NAV-PVT gives both [U3] pp. 24, 99
  (logs: [gnss-log-fields](gnss-log-fields.md) §7). The ZED-F9P stores EGM96 "with limited resolution" [U4] p. 115; no
  M8, M9 or M10 document read names a model, and forum customers infer a 10° grid of whole meters [U8] (a lead only).
- **The offset cancels, the slope nearly.** The receiver's geoid offset is constant over a field. The real geoid's
  slope (GEOID18 [N1], EGM2008 [N2], 264 points; **Inference**) changes 0.01 to 0.09 m within 3 km of drift at six US
  launch sites and 0.24 to 0.34 m beside mountains; a coarse receiver grid adds at most 0.06 m. Allow 0.15 m at flat
  fields, 0.4 m beside mountains. Mixed datums don't cancel: the whole separation, about 17 to 37 m at US pads (22.3
  to 37.4 m at the six sites in GEOID18; 17 to 34 m in gnss-log-fields §7).

## 8. Numbers to add to an interval (Inference)

| Term (sign) | One SD | Worst | Basis |
|---|---|---|---|
| Height change, pad mean to apogee fix (either) | 3 m (worst log 5.5 m) | 11.6 m | six pad logs, §2 |
| Filter at the top, settled (either) | 4 m | 12.9 m | one flight's median SE; two SE, §5 |
| Sampling at 1 Hz (low); 2 Hz or faster | 0.37 m; under 0.1 m | 1.23 m; 0.31 m | §6 |
| Geoid slope (either) | none | 0.15 m flat; 0.4 m mountains | §7 |
| **Settled u-blox fix, one datum** | **5 m** (7 m worst log) | **27 m** | root-sum-square; worst summed |
| u-blox 7 on balloons, against an RS41 sonde | 17 to 19 m | not given | §3, [B1] |
| BRB900 against a corrected barometer, 43 flights | 30 m (3.2%) | 99 m (12.3%) | §4, [H1], an upper bound |
| Radio gap of G s over the top (low) | none | g·G²/8 | §6; screen it |
| Filter not settled at the top | none | hundreds of meters | §5, gnss-in-boost; screen it |

Worst: 11.6 + 12.9 + 1.23 + 0.4 = 26.1 m, rounded up to 27; SD: √(3² + 4² + 0.37²) = 5.0 m, √(5.5² + 4² + 0.37²) = 6.8
m. Two-sided: both moving-platform means sit a few meters low, and nothing bounds a one-sided bias.

## What this suggests

- **#981 and #1052's truth error bar.** For a settled log that passes the screens below, in one datum: 5 m at one SD
  and 27 m at worst, with [B1]'s moving 19 m beside it. A truth bar too wide flatters a coverage check, so count
  coverage on the smaller bar and report the wider beside it, never passing a flight on the wider one.
- **Screens before a GNSS apogee is a truth**: no gap over the top longer than 2T (else add g·G²/8 low); the
  receiver's own vertical speed at the highest fix within g·T/2 of zero, plus its noise, and agreeing with differenced
  heights (the IREC flight fails at +16.5 m/s); pad and apogee in one datum; the pad mean taken after the fix settles.
- **The idea's pairs test the receiver more than the correction.** At 1 km the correction's 90% half-width is about
  1.645 × (0.65 to 0.99%) = 1.1 to 1.6%, 11 to 16 m; [B1]'s 19 m SD is larger. Added in quadrature, the half-width
  becomes √(11² + (1.645 × 19)²) = 33 m to √(16² + (1.645 × 19)²) = 35 m at 1 km (**Inference**).
- **#1786's direction on real pairs.** The cold band's corrected height reads 0.51% low at 1 km on average
  (known-air-height-error §3), about 5 m; [B1]'s receivers read −3.4 and −4.5 m: a low receiver of the same size hides
  it. Seeing a 5 m mean at two standard errors takes about (2σ/5 m)² pairs: 58 at σ = 19 m, 144 at 30 m.
- **A flight to confirm the 5 m**: 10 Hz epoch-stamped M10 fixes and a barometer on one clock, beside an RTK track.

## Open questions

- No u-blox apogee sits beside an independent truth. Why the balloon MAX-7Q's 17 to 19 m is three to four times the
  budget is unsized; Altus boards in the budget may carry the same chip, so time matching or absolute against
  pad-relative heights are likelier causes than the chip (**Inference**).
- Unread or unknown: the 2022 Lindenberg report [W4] (behind a verification slider), each tracker's dynamic model.

## Sources

Read 2026-12-10. Cite only: u-blox, Vaisala, [P2]; [F1] US Government; [P1], [B1] CC BY; [W1] to [W3] WMO, extracts
allowed; [H1], [H2], [U8] unlicensed, aggregates only. UB is `https://content.u-blox.com/sites/default/files/`.

- [U1] NEO-6 data sheet GPS.G6-HW-09005. [U2] Data sheets NEO-7 UBX-13003830, NEO-M8 UBX-15031086, MAX-M8
  UBX-15031506, SAM-M8Q UBX-16012619, NEO-M9N UBX-19014285, MAX-M10S UBX-20035208, SAM-M10Q UBX-22013293.
- [U3] M10 SPG 5.10 Interface Description UBX-21035062 R03. [U4] ZED-F9P Integration Manual UBX-18010802 R16. [U5] M8
  Receiver Description UBX-13003221 R28. [U6] MAX-M10S Integration Manual UBX-20053088 R05. [U7] NEO-M9L-20A data
  sheet UBX-21028129 R06. All u-blox, at UB. [U8] u-blox portal, customer posts 2017 to 2023:
  <https://portal.u-blox.com/s/question/0D52p00008HKDSkCAP/what-geoid-model-is-used-and-where-is-this-calculated>.
- [F1] FAA W. J. Hughes Technical Center, GPS SPS Performance Analysis Reports #128 to #132:
  <https://www.nstb.tc.faa.gov/reports/FAA_SPS_PAN_Report_132_v1.0.pdf> (likewise 128 to 131).
- [P1] Robustelli, Cutugno, Pugliano, Sensors 23, 6074 (2023), <https://www.mdpi.com/1424-8220/23/13/6074>. [P2] J.
  Ackermann, u-blox receiver evaluation, TAPR DCC 2020:
  <https://hamsci.org/sites/default/files/publications/2020_TAPR_DCC/N8UR_GPS_Evaluation_August2020.pdf>.
- [W1] WMO-No. 8, Part I Ch. 12, preliminary 2018 edition:
  <https://old.wmo.int/extranet/pages/prog/www/IMOP/publications/CIMO-Guide/Prelim_2018_ed/8_I_12_en_MR_tc.pdf>. [W2]
  Nash et al., WMO Intercomparison of High Quality Radiosonde Systems, Mauritius, 2005:
  <https://old.wmo.int/extranet/pages/prog/www/IMOP/intercomparisons/RSO-2005/RSO-IC-2005_Final_Report.pdf>. [W3]
  Nash, Oakley, Vömel, Li, WMO IOM Report No. 107, Yangjiang, 2011:
  <https://old.wmo.int/extranet/pages/prog/www/IMOP/publications/IOM-107_Yangjiang/IOM-107_Yangjiang.zip>. [W4] WMO
  IOM Report No. 143, UAII 2022, <https://library.wmo.int/records/item/68808> (not reached).
- [V1] Vaisala, GPS-Based Measurement of Height and Pressure with Vaisala Radiosonde RS41, B211316EN-A, 2013. [B1]
  Hwang, Lin, Yu, Atmos. Meas. Tech. 13, 5395 to 5406 (2020), doi:10.5194/amt-13-5395-2020.
- [H1] R. Nakka, altimeter temperature correction, <https://www.nakka-rocketry.net/apogee.html> (43-flight table).
  [H2] Rocketry Forum thread 147748 (2018), post 13, <https://www.rocketryforum.com/threads/147748/>.
- [T1] Featherweight GPS Tracker manual, 2025-02-20, PDF pp. 4, 14, 16:
  <https://www.featherweightaltimeters.com/uploads/1/0/9/5/109510427/gps_tracker_manual_2025feb20b.pdf>. [T2] Altus
  Metrum manual v1.9.22.2, PDF p. 16, <https://altusmetrum.org/AltOS/doc/altusmetrum.pdf>.
- Public MIT logs: [D1] <https://github.com/RocketPy-Team/RocketPy> @`a50d07d5` (`data/rockets/prometheus/`); [D2]
  <https://github.com/werocketry/Hyperion-II> @`efda132f`; [D4] <https://github.com/Lmx154/RL-RocketPy-Notebook>
  @`80c9cd6a`; [D3] <https://github.com/RIT-Launch-Initiative/flight-data> @`ffa9f44f`.
- [N1] NGS GEOID18 API, <https://geodesy.noaa.gov/api/geoid/ght>. [N2] GeographicLib GeoidEval,
  <https://geographiclib.sourceforge.io/cgi-bin/GeoidEval>.

[tracker-fix-noise-and-gaps]: tracker-fix-noise-and-gaps.md
[ublox-fix-time-correlation]: ublox-fix-time-correlation.md
[#1052]: https://github.com/nrdptel/fusionspace-eridanus/issues/1052
[#1782]: https://github.com/nrdptel/fusionspace-eridanus/issues/1782
[#1786]: https://github.com/nrdptel/fusionspace-eridanus/issues/1786
[#981]: https://github.com/nrdptel/fusionspace-eridanus/issues/981
[ideas-12-08]: ideas-accuracy-3.md#from-the-2026-12-08-planning-review-adr-413
