# A barometric speed corrected by the pad's temperature: its error at the height it is flown

Re-checked 2026-12-10: 4 claims corrected, 3 caveats added. A separate extraction matched every count, and every
table cell to the printed digit but one rounding tie.

**In short: a vertical speed taken from heights corrected by T_pad / T_std(H_p) is wrong by the air's error at the
height the rocket is passing, not by the corrected apogee's error.** Low in the climb that is small and of either
sign. Over 77,451 late-afternoon soundings at nine western and plains stations (1995–2026), the speed's error
250 m above the field is +0.03 ± 0.55% when the field is more than 10 K colder than the standard, +0.12 ± 0.50%
within 10 K and +0.28 ± 0.45% when more than 10 K warmer (mean ± 1σ). At the pad it is the air's moisture alone,
−0.13%, −0.23% and −0.37%, and reads low, the flattering side for a fin's margin, on every sounding but two (one
afternoon, one late morning), which give no dew point there. A warm afternoon's corrected height at 3 km reads
+1.37% high, so a top speed flown at 250 m and given that error would read 1.1 points higher than its own error
there (+0.28%). Against geometric truth every error here is 0.08–0.17 point lower at 0–250 m, 0.04–0.12 once
`hpr analyze` turns heights to geometric (§4). This feeds the top speed's draw of
[#1785](https://github.com/nrdptel/fusionspace-eridanus/issues/1785). It is the companion to
[known-air-height-error](known-air-height-error.md), whose soundings, screening, bands and correction it shares.

**How far to trust it.** This note's computation from public soundings; its script reproduces the height note's
columns byte for byte. Two hours of the day, nine dry-climate stations at 697–1,619 m, none humid or coastal, and
only 14 late-morning soundings in the cold band. Below the first level above the surface (about 68 m up at the
median, under 100 m in 65.8% of soundings and under 250 m in 98.2%; `out/first-level.txt`) the temperature is a
straight line from the shelter's reading, so a shallow layer of hot air against the ground is spread over that gap.

## 1. What the speed's error is

- **A speed is a slope.** A logger's vertical speed is its height's change over time, so a corrected speed over
  the true one is the slope of the corrected height h_A against the true height z where the rocket is.
- **The slope.** The correction (construction A of the height note) makes h_A fall with pressure as
  dh_A/dp = −R T_A / (g p), with T_A(p) = T_f (p / p_f)^(ΓR/g) the temperature it takes the air to have at that
  pressure, Γ = 6.5 K/km, and T_f, p_f the field's surface record. The true height falls as
  dz/dp = −R T_v / (g p), with T_v the air's virtual temperature (hydrostatic balance and the ideal gas law). So

  dh_A/dz − 1 = T_A(p(z)) / T_v(z) − 1.

- **One height, not a layer.** A height's error is the mean of this over the layer below it, so the two agree
  only where the error is the same all the way up. On a warm afternoon it grows with height.
- **At the pad** p = p_f and T_A = T_f, so the error is T_f / T_v − 1. A thermometer reads the air's temperature,
  and moist air is as light as drier air that is warmer (T_v > T_f), so the error is below zero wherever the air
  holds water. A sounding with no dew point at the surface is taken as dry there: one afternoon, one late morning.
  Both report a relative humidity of 0.0–0.2% under moister air just above, so their pad error of 0 is unlikely
  real (**Inference**).
- **Moisture.** Vapor pressure from the dew point by Bolton's (1980) formula over water [3], 6.112 exp(17.67 T_d /
  (T_d + 243.5)) hPa; T_v = T (1 + 0.6078 q) with q from ε = 0.622. Relative humidity is not used.
- **Computed** at 0, 100, 250 and 500 m and 1, 2, 3, 4.5 and 6 km above the field, with T and T_v linear in
  height between levels, on the soundings the height note kept (77,451 afternoon, 2,302 late-morning).

## 2. Afternoons (00 UTC)

Error in percent of the true speed; "low" is the share of soundings where the corrected speed reads low (this
note's computation, `out/summary.txt`):

| ΔT band | z | n | mean | 1σ | p1 | p5 | p50 | p95 | p99 | low |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| below −10 K | pad | 1,351 | −0.13 | 0.05 | −0.23 | −0.21 | −0.12 | −0.06 | −0.04 | 100.0% |
| | 100 m | 1,351 | −0.02 | 0.32 | −1.15 | −0.50 | +0.02 | +0.31 | +0.47 | 45.2% |
| | 250 m | 1,351 | +0.03 | 0.55 | −2.35 | −0.92 | +0.16 | +0.53 | +0.73 | 31.0% |
| | 500 m | 1,351 | −0.26 | 1.15 | −4.83 | −2.69 | +0.12 | +0.79 | +0.97 | 43.6% |
| | 1 km | 1,351 | −1.80 | 2.06 | −7.31 | −5.69 | −1.50 | +0.92 | +1.33 | 77.7% |
| | 2 km | 1,351 | −3.58 | 2.38 | −8.69 | −7.44 | −3.62 | +0.52 | +1.30 | 91.7% |
| | 3 km | 1,351 | −4.12 | 2.35 | −9.17 | −7.73 | −4.25 | +0.09 | +1.34 | 94.5% |
| | 4.5 km | 1,349 | −4.33 | 2.34 | −9.31 | −7.92 | −4.34 | −0.18 | +1.55 | 95.8% |
| | 6 km | 1,348 | −4.20 | 2.25 | −9.47 | −7.89 | −4.27 | −0.44 | +0.75 | 97.1% |
| −10 to +10 K | pad | 27,760 | −0.23 | 0.11 | −0.63 | −0.45 | −0.20 | −0.09 | −0.06 | 100.0% |
| | 100 m | 27,760 | −0.02 | 0.34 | −1.09 | −0.56 | 0.00 | +0.45 | +0.69 | 50.0% |
| | 250 m | 27,760 | +0.12 | 0.50 | −1.64 | −0.73 | +0.19 | +0.74 | +1.01 | 29.9% |
| | 500 m | 27,760 | +0.22 | 0.75 | −2.54 | −1.21 | +0.40 | +1.04 | +1.31 | 26.5% |
| | 1 km | 27,760 | +0.20 | 1.23 | −3.90 | −2.26 | +0.52 | +1.58 | +1.86 | 34.3% |
| | 2 km | 27,760 | 0.00 | 1.71 | −4.63 | −3.12 | +0.16 | +2.44 | +2.87 | 46.1% |
| | 3 km | 27,760 | −0.20 | 1.85 | −4.82 | −3.40 | −0.12 | +2.72 | +3.54 | 52.6% |
| | 4.5 km | 27,735 | −0.16 | 1.95 | −4.90 | −3.46 | −0.14 | +3.01 | +4.07 | 52.9% |
| | 6 km | 27,705 | +0.22 | 2.01 | −4.68 | −3.17 | +0.26 | +3.49 | +4.75 | 45.0% |
| above +10 K | pad | 48,340 | −0.37 | 0.21 | −0.94 | −0.79 | −0.31 | −0.12 | −0.09 | 100.0% |
| | 100 m | 48,340 | +0.02 | 0.37 | −0.97 | −0.59 | +0.03 | +0.56 | +0.89 | 45.6% |
| | 250 m | 48,340 | +0.28 | 0.45 | −1.14 | −0.45 | +0.31 | +0.92 | +1.20 | 21.5% |
| | 500 m | 48,340 | +0.56 | 0.51 | −1.22 | −0.30 | +0.61 | +1.23 | +1.51 | 10.2% |
| | 1 km | 48,340 | +1.02 | 0.63 | −1.22 | −0.19 | +1.12 | +1.78 | +2.07 | 6.7% |
| | 2 km | 48,340 | +1.78 | 0.95 | −1.15 | −0.15 | +2.04 | +2.87 | +3.17 | 6.1% |
| | 3 km | 48,340 | +2.30 | 1.27 | −1.12 | −0.13 | +2.54 | +3.93 | +4.22 | 5.9% |
| | 4.5 km | 48,309 | +2.62 | 1.55 | −1.17 | −0.09 | +2.73 | +4.98 | +5.60 | 5.7% |
| | 6 km | 48,239 | +2.88 | 1.65 | −1.30 | +0.02 | +2.97 | +5.42 | +6.17 | 4.9% |

- **Low in the climb the error is small.** At 100 m its mean is within 0.02% of zero in every band and it reads
  low on 45–50% of afternoons.
- **Against the height's error.** The warm band's corrected height at 1, 2 and 3 km reads +0.71%, +1.14% and
  +1.52% high at the median (height note, §3), against the speed's +0.31% at 250 m and +0.03% at 100 m.
- **Aloft, in the warm and cold bands, the speed's error is the larger.** At 3 km it is +2.30% in the warm band
  and −4.12% in the cold one, against the height's +1.37% and −2.39%: the layer's mean holds the small errors
  near the ground.

## 3. Late mornings (17–18 UTC)

| ΔT band | z | n | mean | 1σ | p1 | p5 | p50 | p95 | p99 | low |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| −10 to +10 K | pad | 600 | −0.30 | 0.17 | −0.79 | −0.68 | −0.26 | −0.12 | −0.09 | 99.8% |
| | 100 m | 600 | −0.01 | 0.46 | −1.25 | −0.73 | +0.06 | +0.53 | +0.82 | 44.0% |
| | 250 m | 600 | −0.03 | 0.72 | −2.18 | −1.45 | +0.12 | +0.82 | +1.07 | 44.3% |
| | 500 m | 600 | −0.22 | 1.05 | −2.98 | −2.10 | −0.07 | +1.12 | +1.34 | 51.7% |
| | 1 km | 600 | −0.65 | 1.41 | −4.03 | −3.00 | −0.50 | +1.46 | +1.81 | 65.8% |
| | 2 km | 600 | −1.19 | 1.68 | −5.23 | −3.88 | −1.18 | +1.52 | +2.59 | 74.5% |
| | 3 km | 600 | −1.41 | 1.74 | −5.31 | −4.19 | −1.49 | +1.56 | +2.95 | 78.5% |
| | 4.5 km | 600 | −1.39 | 1.79 | −5.42 | −4.10 | −1.54 | +1.89 | +2.69 | 77.5% |
| | 6 km | 599 | −1.00 | 1.84 | −5.26 | −3.80 | −1.18 | +2.21 | +3.64 | 74.1% |
| above +10 K | pad | 1,688 | −0.56 | 0.22 | −1.00 | −0.90 | −0.57 | −0.21 | −0.15 | 100.0% |
| | 100 m | 1,688 | −0.09 | 0.33 | −0.83 | −0.60 | −0.09 | +0.43 | +0.65 | 62.2% |
| | 250 m | 1,688 | +0.18 | 0.38 | −0.78 | −0.40 | +0.18 | +0.75 | +1.03 | 30.3% |
| | 500 m | 1,688 | +0.38 | 0.48 | −1.07 | −0.50 | +0.42 | +1.06 | +1.32 | 17.5% |
| | 1 km | 1,688 | +0.49 | 0.74 | −1.53 | −0.85 | +0.59 | +1.57 | +1.88 | 23.6% |
| | 2 km | 1,688 | +0.74 | 0.96 | −1.75 | −0.99 | +0.84 | +2.19 | +2.75 | 21.3% |
| | 3 km | 1,688 | +1.11 | 1.11 | −1.66 | −0.94 | +1.23 | +2.74 | +3.45 | 15.8% |
| | 4.5 km | 1,687 | +1.51 | 1.34 | −1.69 | −0.79 | +1.57 | +3.55 | +4.27 | 13.9% |
| | 6 km | 1,685 | +1.60 | 1.45 | −1.73 | −0.84 | +1.61 | +3.87 | +4.76 | 13.4% |

**The cold band** holds 14 late-morning soundings, too few for its tails. Their means are −0.16%, +0.10%, −0.01%
and −0.42% at the pad, 100, 250 and 500 m, and −2.90%, −5.17%, −5.46%, −5.70% and −5.85% from 1 to 6 km. A draw
takes the afternoon's cold percentiles moved, at each height, by these means less the afternoon cold soundings',
as the height's draw does.

## 4. Smaller findings

- **Humidity.** With the air's temperature in place of its virtual temperature the error at the pad is zero, and
  at 250 m on afternoons it is +0.14%, +0.32% and +0.62% in the three bands: moisture pulls a corrected speed
  down by 0.11, 0.20 and 0.33 points there (from the unrounded means).
- **Geometric speed.** The truth here is geopotential, as in the height note (§1 and §6 there). Against a
  geometric speed the error is lower by 1 − g/g₀, with g₀ = 9.80665 m/s² the standard's gravity and g the WGS 84
  normal gravity where the rocket is (latitudes 31.9–40.8° N; formulas on the project's
  [gravity page](../physics/gravity.md)): 0.08–0.17 point at 0–250 m above these fields, 0.18–0.26 at 3 km. A turn
  to geometric height by the 1976 standard's radius, as `hpr analyze` makes, removes the part from height above sea
  level. The latitude's part, 1 − γ(φ)/g₀ with γ(φ) the normal gravity on the ellipsoid, stays: 0.04–0.12 point
  at these stations, the corrected speed reading low.
- **How the speed's error goes with the height's.** The rank correlation between a sounding's speed error at
  250 m and its height error at 3 km is 0.07, 0.56 and 0.80 in the three bands on afternoons; at 1 km it is
  0.86–0.90. A draw that takes both at one probability overstates the tie on cold days. A test that counts each
  reading's misses apart doesn't see the tie; a joint statement about a flight's height and speed would.

## What the project can use

- **For #1785:** draw a corrected top speed's error from §2's and §3's percentiles at the height the top speed
  is flown at, linear between the heights, afternoon and late morning equally, as the height's draw is made.
- **A low-side note for a speed near the pad.** A top speed reached about 100 m up reads low more often than
  high on late mornings above +10 K (62%). At the pad the moisture's share reaches −1.0% of speed at the 1st
  percentile there, the flattering side for a flutter margin taken from it.
- **The latitude's part** is in neither the draw nor the synthetic air, which keeps the standard's gravity. So
  at these latitudes the top speed's interval sits 0.04–0.12% of the speed too low, the flattering side for a
  fin's margin, though small beside the 0.45–0.55% 1σ at 250 m. Stating or drawing the geometric term was an
  unticked item of the closed [#1788](https://github.com/nrdptel/fusionspace-eridanus/issues/1788).
- **IGRA 2.2** states no license; NCEI's metadata asks that it be cited as Durre et al. (2016), DOI 10.7289/V5X63K0Q,
  and disclaims liability [1]. It stays cached under `refs/`.

## Open questions

- The lowest 100 m on a hot afternoon, where a tower or a tethered sonde would resolve the layer the soundings
  smear; midday between the two sampled hours; humid and coastal fields, where the pad's moisture term is larger.
- A measured speed is taken over a window of heights, not at one: the error's mean over that window.

## Sources

Read 2026-12-07; re-checked 2026-12-10 against the same files, NCEI's metadata record and [3]. Scripts
(`extract_slope.py`, `summarize_slope.py`, `table.py`, `first_level.py`) and outputs are in the gitignored
`refs/research/known-air-speed-error/`, the re-check's separate extraction in
`refs/research/verify-known-air-speed-error/`.

1. NOAA NCEI, IGRA 2.2: the nine stations' `access/data-por/` files (dated 2026-11-04),
   `doc/igra2-data-format.txt`, as [known-air-height-error](known-air-height-error.md) lists them, and the metadata
   record gov.noaa.ncdc:C00975.
   <https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/>
2. The project's note [known-air-height-error](known-air-height-error.md) (§1 the method and screening, §3 and §4
   the height's error) and its cache under `refs/research/`.
3. Bolton, "The computation of equivalent potential temperature", Mon. Wea. Rev. 108 (1980), 1046–1053, eq. 10,
   p. 1047, read in the Internet Archive's copy (October 28, 2023) of the journal's PDF:
   <https://journals.ametsoc.org/downloadpdf/journals/mwre/108/7/1520-0493_1980_108_1046_tcoept_2_0_co_2.pdf>
