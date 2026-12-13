# The lapse that would make a pad-temperature height correction exact

**In short: the constant lapse from the field's temperature and pressure that puts a sounding's pressure at its true
height runs about 9 K/km over the lowest 3 km of a warm afternoon, near the standard's 6.5 K/km within 10 K of the
standard, and about 2 K/km on one more than 10 K colder.** It is the companion to
[known-air-height-error](known-air-height-error.md), whose method, soundings and screening it shares (77,451
afternoon, 2,302 late-morning IGRA 2.2 soundings at nine western and plains stations, 1995–2026). A calibration
that draws a lapse instead of a height error can take these percentiles. **How far to trust it:** this note's
computation from public soundings; two hours of the day, nine dry-climate stations, and only 14 late-morning
soundings more than 10 K colder than the standard.

## 1. What the lapse is

- **Definition.** For the pressure p a sounding has at height z above the field, the lapse Γ_eq solves
  (T_f / Γ)(1 − (p / p_f)^(ΓR/g)) = z, by bisection between −60 and +60 K/km. T_f and p_f are the field's surface
  record. With Γ_eq in place of 6.5 K/km, construction A of [hot-day-lapse-rate](hot-day-lapse-rate.md) is exact.
- **It carries humidity.** The true heights are integrated with virtual temperature, so moist air shows as a
  slightly gentler lapse. The plain end-to-end lapse, (T_f − T(z)) / z, is in `out/summary.txt` as `le`.
- **Bands** are of ΔT = T_f − T_std(H_p), H_p the field pressure's standard pressure altitude.
- **Its tie to the height error (Inference).** The error is about (Γ_eq − 6.5 K/km)·z / (2 T̄), T̄ the column's mean
  temperature: 1 K/km is about 0.5 point at 3 km.

## 2. Afternoons (00 UTC)

K/km; a negative lapse is a net inversion over the layer (this note's computation, `out/summary.txt`):

| ΔT band | z | n | mean | 1σ | p1 | p5 | p50 | p95 | p99 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| below −10 K | 0.5 km | 1,351 | 6.67 | 6.17 | −18.66 | −4.63 | 8.10 | 13.04 | 15.10 |
| | 1 km | 1,351 | 3.69 | 5.43 | −13.31 | −7.54 | 5.08 | 9.90 | 11.11 |
| | 2 km | 1,351 | 1.93 | 4.10 | −8.54 | −5.67 | 2.29 | 7.83 | 9.09 |
| | 3 km | 1,351 | 2.13 | 3.15 | −5.10 | −3.41 | 2.20 | 7.20 | 8.15 |
| | 4.5 km | 1,349 | 2.84 | 2.27 | −2.17 | −0.95 | 2.81 | 6.68 | 7.65 |
| | 6 km | 1,348 | 3.50 | 1.75 | −0.38 | 0.65 | 3.50 | 6.39 | 7.35 |
| −10 to +10 K | 0.5 km | 27,760 | 9.00 | 5.84 | −10.06 | −1.20 | 9.72 | 16.68 | 20.76 |
| | 1 km | 27,760 | 7.67 | 3.97 | −5.62 | 0.04 | 8.49 | 12.46 | 13.96 |
| | 2 km | 27,760 | 6.93 | 2.91 | −2.01 | 1.31 | 7.45 | 10.64 | 11.47 |
| | 3 km | 27,760 | 6.63 | 2.29 | −0.04 | 2.31 | 6.94 | 9.77 | 10.49 |
| | 4.5 km | 27,735 | 6.46 | 1.71 | 1.74 | 3.34 | 6.63 | 8.96 | 9.61 |
| | 6 km | 27,705 | 6.48 | 1.36 | 2.84 | 4.03 | 6.58 | 8.51 | 9.06 |
| above +10 K | 0.5 km | 48,340 | 11.67 | 5.55 | −5.39 | 2.74 | 11.94 | 19.89 | 24.74 |
| | 1 km | 48,340 | 10.41 | 3.08 | 0.26 | 5.16 | 10.70 | 14.71 | 16.39 |
| | 2 km | 48,340 | 9.54 | 1.84 | 3.53 | 6.12 | 9.83 | 11.94 | 12.76 |
| | 3 km | 48,340 | 9.14 | 1.45 | 4.65 | 6.35 | 9.42 | 10.95 | 11.43 |
| | 4.5 km | 48,309 | 8.69 | 1.17 | 5.35 | 6.50 | 8.89 | 10.22 | 10.56 |
| | 6 km | 48,239 | 8.36 | 0.99 | 5.64 | 6.53 | 8.49 | 9.72 | 10.03 |
| pooled | 0.5 km | 77,451 | 10.63 | 5.84 | −7.85 | 0.84 | 11.03 | 18.90 | 23.70 |
| | 1 km | 77,451 | 9.31 | 3.79 | −3.66 | 2.28 | 9.87 | 14.21 | 15.99 |
| | 2 km | 77,451 | 8.48 | 2.78 | −1.02 | 3.01 | 9.13 | 11.69 | 12.53 |
| | 3 km | 77,451 | 8.12 | 2.33 | 0.41 | 3.58 | 8.68 | 10.79 | 11.30 |
| | 4.5 km | 77,393 | 7.79 | 1.88 | 1.84 | 4.23 | 8.16 | 10.08 | 10.47 |
| | 6 km | 77,292 | 7.60 | 1.56 | 2.85 | 4.70 | 7.86 | 9.59 | 9.96 |

- **Warm afternoons** keep the superadiabatic surface layer of [hot-day-lapse-rate](hot-day-lapse-rate.md) §3:
  the 0–0.5 km median is 11.9 K/km, and the 5th percentile reaches 6.5 K/km from 4.5 km up.
- **Cold afternoons** sit under inversions: below −10 K the 0–1 km lapse is negative in 21% of soundings, and the
  0–3 km median is 2.2 K/km. Their 1σ is 1.8–2.2 times the warm band's at 1–3 km.
- **The middle band's** 0–3 km median, 6.94 K/km, is close to the standard; its 5th–95th percentiles span
  2.3–9.8 K/km, so a single day is rarely near it.

## 3. Late morning (17–18 UTC)

| ΔT band | z | n | mean | 1σ | p1 | p5 | p50 | p95 | p99 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| −10 to +10 K | 0.5 km | 600 | 5.97 | 7.75 | −16.63 | −8.48 | 7.22 | 16.03 | 20.01 |
| | 1 km | 600 | 5.07 | 5.19 | −8.06 | −4.38 | 5.87 | 12.24 | 13.36 |
| | 2 km | 600 | 4.78 | 3.30 | −3.41 | −0.96 | 5.03 | 9.80 | 10.96 |
| | 3 km | 600 | 4.91 | 2.44 | −1.25 | 1.05 | 5.00 | 8.77 | 9.91 |
| | 4.5 km | 600 | 5.20 | 1.73 | 0.98 | 2.45 | 5.17 | 8.07 | 9.07 |
| | 6 km | 599 | 5.50 | 1.34 | 2.17 | 3.40 | 5.40 | 7.84 | 8.51 |
| above +10 K | 0.5 km | 1,688 | 8.63 | 4.30 | −2.30 | 1.76 | 8.77 | 15.02 | 18.29 |
| | 1 km | 1,688 | 8.34 | 2.69 | 1.30 | 3.68 | 8.46 | 12.45 | 14.00 |
| | 2 km | 1,688 | 7.85 | 1.81 | 3.08 | 4.67 | 8.00 | 10.62 | 11.50 |
| | 3 km | 1,688 | 7.70 | 1.39 | 4.12 | 5.22 | 7.84 | 9.80 | 10.56 |
| | 4.5 km | 1,687 | 7.59 | 1.06 | 4.96 | 5.69 | 7.71 | 9.15 | 9.71 |
| | 6 km | 1,685 | 7.47 | 0.88 | 5.37 | 5.95 | 7.55 | 8.78 | 9.26 |
| pooled | 0.5 km | 2,302 | 7.92 | 5.56 | −9.67 | −1.78 | 8.48 | 15.23 | 18.58 |
| | 1 km | 2,302 | 7.44 | 3.84 | −5.77 | 0.12 | 8.04 | 12.36 | 13.92 |
| | 2 km | 2,302 | 7.00 | 2.74 | −1.67 | 1.50 | 7.53 | 10.47 | 11.46 |
| | 3 km | 2,302 | 6.92 | 2.20 | −0.07 | 2.57 | 7.42 | 9.70 | 10.39 |
| | 4.5 km | 2,301 | 6.93 | 1.71 | 1.92 | 3.55 | 7.32 | 9.07 | 9.62 |
| | 6 km | 2,298 | 6.92 | 1.39 | 2.79 | 4.25 | 7.21 | 8.68 | 9.20 |

- **The cold band** (14 soundings): 0–1, 0–3 and 0–6 km means 1.70, −0.04 and 2.24 K/km.
- **Gentler than the afternoon** by 1.4–1.7 K/km over 0–3 km in the middle and warm bands. At about 09:25–10:25
  local solar time the mixed layer is only 1.1–1.4 km deep ([hot-day-lapse-rate](hot-day-lapse-rate.md) §1, §3), so
  the night's stable air still sits above it (**Inference**).

## What the project can use

- **A lapse draw by band and height** for a calibration that models the column rather than the height error. Its
  expected effect matches the error draw of [known-air-height-error](known-air-height-error.md) §5.
- **IGRA 2.2** names no license; NCEI's metadata record (gov.noaa.ncdc:C00975, read 2026-12-09) asks that it be cited
  as Durre et al. (2016), DOI 10.7289/V5X63K0Q, and disclaims liability. It stays cached under `refs/`, and derived
  numbers are publishable as US government data (**Inference**).

## Open questions

- Midday, between the two sampled hours, and humid, coastal or high fields; see the companion note.

## Sources

Read 2026-12-07. Scripts and outputs are in the gitignored `refs/research/known-air-height-error/`.

1. NOAA NCEI, IGRA 2.2, the nine stations' `access/data-por/` files (dated 2026-11-04) and
   `doc/igra2-data-format.txt` (v2.2, 2023-01-19).
   <https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/>
2. The project's notes [known-air-height-error](known-air-height-error.md) (method, §1) and
   [hot-day-lapse-rate](hot-day-lapse-rate.md) (construction A, §1 and §3).
