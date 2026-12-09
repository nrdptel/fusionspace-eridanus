# A barometric height corrected by the pad's temperature: its error on every kind of day

Re-checked 2026-12-09: 3 claims corrected. A separate extraction matched all counts, errors to 0.02, shares to 0.3.

**In short: scaling a logger's standard-atmosphere height by T_pad / T_std(H_p) is right on average when the field
sits within 10 K of the standard, reads high on warm days and reads low on cold ones.** Over 77,451 late-afternoon
soundings at nine western and plains stations (1995–2026), the corrected height's error at 3 km above the field is
−2.39 ± 1.69% when the field is more than 10 K colder than the standard, +0.08 ± 1.24% within 10 K, and
+1.37 ± 0.75% when more than 10 K warmer (mean ± 1σ). It reads low, the flattering side for a waiver, in 91%, 42%
and 6% of those soundings. The mean grows by about 0.08 points per kelvin of offset at 3 km and 0.12 at 6 km.
Late-morning soundings read 0.2–0.9 points lower than afternoon ones at the same offset, the 14 cold-band ones
1.1–1.4 points lower at 3–6 km. A pad thermometer adds δT / T_pad: about 0.33% of height per kelvin (0.37% at
−5 °C). An airport sensor holds that to about 0.2% (1σ); a sunlit, unshielded one reads warm by several kelvin, so
heights high. This feeds the height draw of [#1055](https://github.com/nrdptel/fusionspace-eridanus/issues/1055) and
[#1061](https://github.com/nrdptel/fusionspace-eridanus/issues/1061). Two companion notes give the equivalent
[lapse](known-air-height-error-lapse.md) and the [pad thermometer's error](known-air-height-error-pad-temperature.md).

**How far to trust it.** The error tables are this note's computation from public soundings, and they reproduce the
earlier hot-afternoon figures exactly. Two hours of the day are sampled, nine dry-climate stations at 697–1,619 m,
none humid or coastal. Only 14 late-morning soundings fall in the cold band. The pad-thermometer figures are
published specifications and two field studies, and their translation into height is **Inference**.

## 1. The soundings and the method

- **Data.** IGRA 2.2's full-record files for the nine stations of [hot-day-lapse-rate](hot-day-lapse-rate.md) [1],
  [2], read from its cache with no new download. Nominal 00 or 23 UTC releases (99% at 23:xx UTC, about 15:05–16:25
  local solar time), and separately the 17 and 18 UTC releases (2,180 of 2,302 at 17:xx UTC).
- **Screening, as in [2].** From 1995 on; a surface record with pressure, temperature and its own height; the
  surface level first; the sounding reaching 3 km above it. Unlike [2], no surface-temperature filter. Left out:
  15,290 with no usable surface record, 2,931 with no surface height, 19 short of 3 km or with no temperatures
  aloft; 79,760 passed.
- **One added check.** Seven soundings (none hot) cool by more than g/R = 34.2 K/km over the lowest 500 m. Air
  cooling that fast would grow denser with height (**Inference**, from the ideal gas law and hydrostatic balance),
  so they were dropped as bad surface records, leaving 77,451 afternoon and 2,302 late-morning soundings.
- **Truth.** Heights integrated up from the surface with virtual temperature, as in [2]: geopotential, within about
  ±1 m of IGRA's reported heights. Pressure is log-linear in height between levels.
- **The correction (construction A).** For the pressure p the sounding has at height z above the field,
  h_A = (T_f / Γ)(1 − (p / p_f)^(ΓR/g)) with Γ = 6.5 K/km, T_f and p_f the field's surface record. That equals the
  1976 standard's height difference [3] times T_f / T_std(H_p) exactly, below 11 km. The error is (h_A − z) / z.
- **The offset.** ΔT = T_f − T_std(H_p), with H_p the field pressure's standard pressure altitude.
- **The equivalent lapse,** the constant one making h_A = z, is in the [companion](known-air-height-error-lapse.md).
- **The check.** Afternoons above 30 °C give n = 19,351 and +0.79 ± 0.42%, +1.24 ± 0.46%, +1.67 ± 0.50% at 1, 2
  and 3 km, the earlier note's §5 to 0.01 point; at 6 km +2.53%, as in [its sequel](hot-day-lapse-above-3km.md).

## 2. How far a day sits from the standard

**These fields run warm in the afternoon.** ΔT has a mean of +13.5 K (1σ 10.8 K); its 1st, 5th, 50th, 95th and 99th
percentiles are −12.3, −5.2, +14.3, +28.8 and +31.5 K. The three bands hold 1,351 (1.7%), 27,760 (35.8%) and 48,340
(62.4%) afternoons, their fields averaging −5.2, 10.1 and 28.0 °C. Late morning: mean +14.6 K; 14, 600 and 1,688.

## 3. The correction's height error, afternoons (00 UTC)

Error in percent of the true height above the field; "low" is the share of soundings that read low (this note's
computation, `out/summary.txt`):

| ΔT band | z | n | mean | 1σ | p1 | p5 | p50 | p95 | p99 | low |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| below −10 K | 0.5 km | 1,351 | +0.02 | 0.57 | −2.28 | −1.03 | +0.15 | +0.62 | +0.81 | 34.2% |
| | 1 km | 1,351 | −0.51 | 0.99 | −3.60 | −2.55 | −0.27 | +0.65 | +0.87 | 63.1% |
| | 2 km | 1,351 | −1.67 | 1.48 | −5.25 | −4.37 | −1.56 | +0.51 | +0.98 | 85.3% |
| | 3 km | 1,351 | −2.39 | 1.69 | −6.14 | −5.29 | −2.39 | +0.41 | +0.95 | 90.7% |
| | 4.5 km | 1,349 | −3.02 | 1.84 | −6.95 | −6.01 | −3.07 | +0.16 | +1.02 | 93.9% |
| | 6 km | 1,348 | −3.33 | 1.90 | −7.34 | −6.34 | −3.38 | −0.13 | +1.02 | 95.5% |
| −10 to +10 K | 0.5 km | 27,760 | +0.22 | 0.52 | −1.44 | −0.68 | +0.29 | +0.91 | +1.28 | 25.7% |
| | 1 km | 27,760 | +0.21 | 0.70 | −2.14 | −1.15 | +0.35 | +1.07 | +1.34 | 29.4% |
| | 2 km | 27,760 | +0.16 | 1.04 | −3.01 | −1.84 | +0.34 | +1.50 | +1.82 | 37.2% |
| | 3 km | 27,760 | +0.08 | 1.24 | −3.45 | −2.23 | +0.24 | +1.80 | +2.21 | 42.4% |
| | 4.5 km | 27,735 | −0.01 | 1.40 | −3.80 | −2.55 | +0.10 | +2.07 | +2.64 | 47.2% |
| | 6 km | 27,705 | 0.00 | 1.50 | −3.95 | −2.69 | +0.09 | +2.29 | +2.96 | 47.5% |
| above +10 K | 0.5 km | 48,340 | +0.44 | 0.47 | −0.99 | −0.31 | +0.46 | +1.13 | +1.55 | 13.7% |
| | 1 km | 48,340 | +0.66 | 0.52 | −1.05 | −0.22 | +0.71 | +1.39 | +1.67 | 8.8% |
| | 2 km | 48,340 | +1.04 | 0.63 | −1.01 | −0.13 | +1.14 | +1.86 | +2.14 | 6.4% |
| | 3 km | 48,340 | +1.37 | 0.75 | −0.96 | −0.08 | +1.52 | +2.31 | +2.58 | 5.7% |
| | 4.5 km | 48,309 | +1.73 | 0.92 | −0.90 | 0.00 | +1.90 | +2.94 | +3.24 | 5.0% |
| | 6 km | 48,239 | +1.99 | 1.06 | −0.90 | +0.03 | +2.14 | +3.46 | +3.81 | 4.7% |
| pooled | 0.5 km | 77,451 | +0.35 | 0.50 | −1.23 | −0.49 | +0.39 | +1.06 | +1.48 | 18.3% |
| | 1 km | 77,451 | +0.48 | 0.65 | −1.77 | −0.74 | +0.58 | +1.31 | +1.60 | 17.2% |
| | 2 km | 77,451 | +0.68 | 0.97 | −2.68 | −1.24 | +0.92 | +1.79 | +2.07 | 18.8% |
| | 3 km | 77,451 | +0.84 | 1.23 | −3.29 | −1.56 | +1.15 | +2.24 | +2.51 | 20.3% |
| | 4.5 km | 77,393 | +1.03 | 1.51 | −3.77 | −1.84 | +1.34 | +2.84 | +3.16 | 21.7% |
| | 6 km | 77,292 | +1.18 | 1.69 | −4.00 | −1.97 | +1.48 | +3.33 | +3.72 | 21.6% |

- **Why the sign follows the offset (Inference).** A warm afternoon field sits on a superadiabatic surface layer [2],
  so the real column is colder than 6.5 K/km from the field: the correction's column is too warm and too thick. A
  cold field usually sits under an inversion, so the real column is warmer: the correction reads low.
- **In meters at 3 km:** the cold band's p5 is −159 m, the middle band's −67 m, the warm band's p95 +69 m.
- **What it replaces.** The uncorrected standard height errs −6.14% at 1 km in the warm band, −0.70% in the middle
  band and +4.68% in the cold band, the other way round and larger.
- **By station,** the middle band's 3 km mean runs from −0.65% (Dodge City, the most humid of the nine [2]) to +0.65%
  (Tucson). **By season,** winter (December–February) reads low in 44% of afternoons at 3 km, spring in 8%.

## 4. Late morning (17–18 UTC)

**About six hours before the afternoon soundings, the error is 0.24–0.90 points lower at the same offset** (5 K bins
of ΔT, weighted by the morning count, at 0.5–6 km); the band means differ by 0.26–1.07 in the two warmer bands. The
set is small and recent: 1,544 of its 2,302 soundings are from 2025–2026. Same columns as §3:

| ΔT band | z | n | mean | 1σ | p1 | p5 | p50 | p95 | p99 | low |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| −10 to +10 K | 0.5 km | 600 | −0.04 | 0.68 | −1.97 | −1.33 | +0.06 | +0.84 | +1.20 | 46.5% |
| | 1 km | 600 | −0.24 | 0.91 | −2.50 | −1.86 | −0.12 | +1.03 | +1.26 | 55.3% |
| | 2 km | 600 | −0.59 | 1.16 | −3.40 | −2.57 | −0.52 | +1.21 | +1.61 | 66.3% |
| | 3 km | 600 | −0.83 | 1.29 | −4.08 | −2.92 | −0.78 | +1.25 | +1.88 | 72.5% |
| | 4.5 km | 600 | −1.03 | 1.39 | −4.31 | −3.23 | −1.07 | +1.32 | +2.16 | 77.0% |
| | 6 km | 599 | −1.07 | 1.45 | −4.54 | −3.35 | −1.20 | +1.53 | +2.27 | 77.5% |
| above +10 K | 0.5 km | 1,688 | +0.18 | 0.36 | −0.74 | −0.40 | +0.19 | +0.72 | +1.01 | 28.7% |
| | 1 km | 1,688 | +0.31 | 0.46 | −0.88 | −0.47 | +0.33 | +1.01 | +1.31 | 21.7% |
| | 2 km | 1,688 | +0.46 | 0.62 | −1.15 | −0.62 | +0.51 | +1.41 | +1.75 | 21.1% |
| | 3 km | 1,688 | +0.62 | 0.72 | −1.22 | −0.66 | +0.68 | +1.72 | +2.14 | 19.4% |
| | 4.5 km | 1,687 | +0.86 | 0.84 | −1.20 | −0.63 | +0.94 | +2.13 | +2.62 | 15.8% |
| | 6 km | 1,685 | +1.03 | 0.94 | −1.21 | −0.59 | +1.12 | +2.46 | +3.05 | 14.5% |
| pooled | 0.5 km | 2,302 | +0.12 | 0.48 | −1.40 | −0.72 | +0.17 | +0.76 | +1.07 | 33.4% |
| | 1 km | 2,302 | +0.16 | 0.66 | −2.12 | −1.13 | +0.26 | +1.01 | +1.28 | 30.8% |
| | 2 km | 2,302 | +0.17 | 0.95 | −2.81 | −1.74 | +0.35 | +1.38 | +1.75 | 33.4% |
| | 3 km | 2,302 | +0.22 | 1.15 | −3.43 | −2.05 | +0.47 | +1.68 | +2.09 | 33.7% |
| | 4.5 km | 2,301 | +0.33 | 1.36 | −3.69 | −2.35 | +0.65 | +2.05 | +2.52 | 32.3% |
| | 6 km | 2,298 | +0.45 | 1.49 | −3.85 | −2.44 | +0.76 | +2.34 | +2.91 | 31.5% |

- **The cold band** has 14 soundings: −0.87%, −3.52% and −4.63% at 1, 3 and 6 km, low in 11, 14 and 14 of them;
  1.13–1.31 points below the afternoon cold band at 3–6 km.
- **Winter mornings** (268 soundings) read low in 79% at 3 km, mean −1.22%.

## 5. The error as a function of the offset

**For a calibration, the mean error rises close to linearly with ΔT, but ΔT explains only 8–58% of its variance.**
Least-squares fits, error in % = a + b·ΔT, and the residual 1σ (`out/bins.txt`):

| z | 00 UTC a | b, %/K | resid. 1σ | R² | 17–18 UTC a | b, %/K | resid. 1σ |
|---|---:|---:|---:|---:|---:|---:|---:|
| 0.5 km | +0.18 | 0.013 | 0.48 | 0.08 | −0.05 | 0.011 | 0.47 |
| 1 km | +0.11 | 0.027 | 0.58 | 0.20 | −0.30 | 0.032 | 0.60 |
| 2 km | −0.05 | 0.054 | 0.78 | 0.36 | −0.77 | 0.064 | 0.78 |
| 3 km | −0.20 | 0.078 | 0.90 | 0.46 | −1.09 | 0.089 | 0.86 |
| 4.5 km | −0.38 | 0.104 | 1.01 | 0.55 | −1.38 | 0.117 | 0.92 |
| 6 km | −0.42 | 0.119 | 1.09 | 0.58 | −1.48 | 0.132 | 0.97 |

By 5 K bin of ΔT, afternoons (32 soundings in bins under 20 left out): mean error, 5th–95th percentiles, share low:

| ΔT | n | 1 km | 1 km low | 3 km | 3 km p5 to p95 | 3 km low | 6 km | 6 km low |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| −25 to −20 K | 85 | −0.34% | 60.0% | −3.41% | −6.20 to −0.98% | 98.8% | −5.00% | 100% |
| −20 to −15 K | 291 | −0.53% | 61.9% | −2.93% | −5.67 to −0.01% | 95.2% | −4.06% | 98.6% |
| −15 to −10 K | 957 | −0.52% | 63.7% | −2.11% | −4.81 to +0.53% | 88.4% | −2.90% | 94.1% |
| −10 to −5 K | 2,658 | −0.26% | 50.9% | −1.06% | −3.73 to +1.20% | 71.1% | −1.48% | 77.6% |
| −5 to 0 K | 5,420 | +0.03% | 39.9% | −0.36% | −2.72 to +1.60% | 57.4% | −0.58% | 62.9% |
| 0 to +5 K | 8,923 | +0.24% | 29.0% | +0.13% | −1.78 to +1.77% | 42.9% | +0.04% | 49.4% |
| +5 to +10 K | 10,759 | +0.40% | 19.1% | +0.55% | −1.07 to +1.94% | 27.3% | +0.62% | 30.7% |
| +10 to +15 K | 11,207 | +0.50% | 14.6% | +0.90% | −0.69 to +2.10% | 15.2% | +1.17% | 14.2% |
| +15 to +20 K | 11,430 | +0.58% | 13.2% | +1.19% | −0.25 to +2.24% | 7.8% | +1.68% | 5.9% |
| +20 to +25 K | 12,815 | +0.68% | 7.4% | +1.49% | +0.47 to +2.32% | 1.2% | +2.18% | 0.1% |
| +25 to +30 K | 10,765 | +0.82% | 1.6% | +1.77% | +1.11 to +2.39% | 0.0% | +2.71% | 0.0% |
| +30 to +35 K | 2,109 | +0.97% | 0.0% | +2.02% | +1.56 to +2.49% | 0.0% | +3.23% | 0.0% |

- **The crossing.** The fitted mean changes sign near ΔT = −4.2 K at 1 km, +2.6 K at 3 km and +3.5 K at 6 km
  (afternoons); late morning, near +12 K at 3 km (**Inference**, from the fits).
- **A rule of thumb (Inference).** The error is about (Γ_eq − 6.5 K/km)·z / (2 T̄), Γ_eq the equivalent lapse,
  T̄ the column's mean temperature; 1 K/km is about 0.5 point at 3 km. Warm band, 9.14 K/km: +1.38% (+1.37% measured).

## 6. Smaller terms in the comparison

- **Humidity pulls heights low.** Against dry heights the error is higher by 0.11, 0.19 and 0.33 points at 1 km in
  the three bands, 0.07–0.19 at 6 km: real moist air is a thicker column than its temperature says.
- **Geometric height** exceeds geopotential by 0.10–0.26% at 1–6 km above these fields: WGS 84 normal gravity at
  31.9–40.8° N, from the formulas on the project's [gravity page](../physics/gravity.md) (`out/geometric.txt`).
  Against geometric truth, subtract that from every error above: slightly more readings fall low.
- **Unbounded:** the sondes' own daytime radiation error, and how far a sonde site stands for a launch field.

## What the project can use

- **IGRA 2.2** states no license; NCEI's metadata asks that it be cited as Durre et al. (2016), DOI 10.7289/V5X63K0Q,
  and disclaims liability [1]. Cached under `refs/`; derived numbers publishable as US government data (**Inference**).
- **For #1055 and #1061:** draw the conversion error as a + b·ΔT plus a normal residual from §5's fits, by height
  and hour. Expected effect: the fit carries the cold-day low bias (mean −2.4% at 3 km, −3.3% at 6 km below −10 K)
  and the warm-day high bias (+1.4%, +2.0% above +10 K) instead of treating the corrected height as exact.
- **For a waiver-side bound:** 63–96% read low at 1–6 km below −10 K, and 72–78% at 3–6 km on late mornings
  within 10 K. A safety output could add §3's 5th-percentile size: 2.2% at 3 km within 10 K, 5.3% below.
- **For #1786 (fixed) and [#1888](https://github.com/nrdptel/fusionspace-eridanus/issues/1888) (Inference).** No
  correction of 2026-12-09 moves the afternoon cold band's draw (3 km p5 −5.29%, 90.7% low); late morning's cold rows
  already take the 14's own shift. Below the band's 3 km p5 lie 2.7% of −15 to −10 K afternoons, 9.6% of −20 to −15 K
  and 13.6% of colder ones (6 km: 1.3%, 10.0%, 25.2%). The synthetic sets draw by band, and only within ±15 K; on a
  real day colder than −15 K the truth lies above its interval too often, on a −15 to −10 K one too rarely.

## Open questions

- Midday, 12:00–14:00 local, between the two sampled hours; humid, coastal and high (above 1.7 km) fields.
- Winter: 23 UTC is near sunset (**Inference**), so an evening inversion may deepen the cold band's error past midday's.
- Hold-out checks by station and by years, as the earlier notes made for the hot-afternoon subset.

## Sources

Read 2026-12-07. Scripts (`extract_all.py`, `summarize.py`, `bins.py`, `geometric.py`) and outputs are in the
gitignored `refs/research/known-air-height-error/`, the re-check's in `refs/research/verify-known-air-height-error/`.

1. NOAA NCEI, IGRA 2.2: `access/data-por/` files for USM00072364, 72365, 72265, 72489, 72469, 72274, 72388, 72451
   and 72572 (dated 2026-11-04), `doc/igra2-data-format.txt` (v2.2, 2023-01-19); the metadata record
   gov.noaa.ncdc:C00975 (read 2026-12-09). <https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/>
2. The project's notes [hot-day-lapse-rate](hot-day-lapse-rate.md) (§1, §3, §5) and
   [hot-day-lapse-above-3km](hot-day-lapse-above-3km.md) (§5), and their cache under `refs/research/`.
3. NOAA, NASA, USAF, *U.S. Standard Atmosphere, 1976*, NOAA-S/T 76-1562, Table 4, as the project's
   [atmosphere page](../physics/atmosphere.md) transcribes it. <https://ntrs.nasa.gov/citations/19770009539>
