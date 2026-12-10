# Humid fields at midday and in the evening: how much of the speed's error above the pad is the hour

**In short: the lower error a humid field's 00 UTC soundings show above the pad is the evening hour, not the humid
climate, so a humid draw for flights at 10–16 h local time should take the midday soundings' rows.** On the same days
at Lake Charles, Corpus Christi, Brownsville and Topeka, a corrected speed's error reads 0.12, 0.17 and 0.24 points
lower at 100, 250 and 500 m on the evening sounding than on the midday one (1,369 warm pairs; 0.07, 0.10 and 0.17 on
the routine days of 2025–2026), nearly all of it the temperature profile. Of the −0.32 points the
[parent note](humid-field-vapor-share-soundings.md) traced to the profile at 00 UTC, the hour accounts for −0.24 to
−0.32: the humid stations' 00 UTC sounding flies 1.19 h later by the sun than the dry ones', and at the same solar hour
a humid profile reads no lower. A forecast model (HRRR) holds the error at 250 m within 0.05 points of its 17 UTC value
through 21 UTC (16 h CDT). Midday rows instead of a half-and-half mix with 00 UTC raise the warm band's 5th percentile
by 0.11–0.24 points; against the dry draw, [#1790](https://github.com/nrdptel/fusionspace-eridanus/issues/1790)'s
warning would quote a 5th percentile 0.41–0.49 points lower at 100–500 m and a mean about 0.5 lower.

**How far to trust it.** The same-day differences are measurements from public soundings, made with the parent note's
rows and scripts; a sounding's first level is about 67 m up. Putting the −0.32 on the hour compares stations whose
evening sounding flies at different solar hours, so a west-to-east trend in climate could share the slope; the
same-hour comparison (§3) makes that less likely, not impossible. The hourly curve is short-range forecasts, right at
midday (+0.04 points at 250 m) but 0.17 low in the evening, where it falls about three times as far as the soundings.
"Points" are percent of speed; outputs are in the gitignored `refs/research/humid-midday-vs-evening-profile/`.

## 1. Data and method

- **Soundings:** the parent's per-sounding rows from IGRA 2.2 period-of-record files dated November 17, 2026 [1]: 12
  humid stations, Cape Canaveral, and the dry note's nine western and plains stations [3], screened as there.
- **A pair** is a kept midday sounding on date D and the kept 00 UTC sounding of D+1 (or 23 UTC on D), released about
  23 UTC that evening. Midday is nominal 17–18 UTC at the four stations and the dry nine, 15–21 UTC at the other eight.
  No station, date and hour appears twice. **Warm** is the parent's band at both hours (the field more than 10 K above
  the standard atmosphere); warm at midday whatever the evening, or at either hour, moves 250 m means 0.03 or less.
  2,029 pairs: Lake Charles 799 (451 from 2025 on), Corpus Christi 688 (474), Brownsville 283, Topeka 259.
- **Differences** are evening minus midday in the error T_A(p(z)) / T_v(z) − 1 [3], T_A being the temperature the
  correction takes the air to have. The temperature profile's part is the same with T for T_v; moisture's is the rest.
- **Model:** HRRR (3 km, a run every hour, version 4 throughout [7]) and GFS as a check, from Open-Meteo's Historical
  Forecast API [4]: 2 m temperature and dew point, surface pressure, and temperature, dew point and height at 1000–900
  hPa, hourly, April 30 to October 1, 2021–2026: short-range forecasts stitched from successive runs, not a reanalysis.
  Native levels (lowest about 8 m [6] p. 1377) aren't served; the first level's station medians are 78–127 m up.
- **Clock:** solar time is NOAA's [5]. At the four stations in May–September 2021–2026, 725 of 745 nominal 18 UTC
  soundings left in the 17 UTC hour and 3,461 of 3,484 nominal 00 UTC ones in the 23 UTC hour (`release-hours.txt`):
  midday is 12 h CDT, the evening 18 h CDT (16.5–16.9 h solar). The 12 stations' warm 00 UTC class flies at 17.14 h.

## 2. The same day at midday and in the evening

The four stations, warm at both hours, evening minus midday, 1,369 pairs (`a/out/pairs.txt`); "routine" is the 784
pairs of 2025–2026, most at Lake Charles and Corpus Christi, which flew the midday sounding most days then:

| z | mean | 1σ | p5 | p50 | p95 | temperature profile | moisture | routine | May–Sep. (1,049) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pad | +0.01 | 0.10 | −0.14 | 0.00 | +0.16 | 0 | +0.01 | | +0.01 |
| 100 m | −0.12 | 0.32 | −0.64 | −0.11 | +0.39 | −0.10 | −0.02 | −0.07 | −0.11 |
| 250 m | −0.17 | 0.41 | −0.87 | −0.15 | +0.41 | −0.15 | −0.02 | −0.10 | −0.15 |
| 500 m | −0.24 | 0.50 | −1.07 | −0.21 | +0.45 | −0.24 | 0.00 | −0.17 | −0.19 |

By month, all years, the mean (the last row the 5th percentile):

| | Mar | Apr | May | Jun | Jul | Aug | Sep | Oct | Nov |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| n | 49 | 73 | 109 | 210 | 221 | 246 | 263 | 149 | 35 |
| 100 m | −0.03 | −0.10 | −0.14 | −0.09 | −0.07 | −0.07 | −0.16 | −0.26 | −0.19 |
| 250 m | −0.11 | −0.14 | −0.16 | −0.12 | −0.11 | −0.12 | −0.22 | −0.35 | −0.25 |
| 500 m | −0.35 | −0.27 | −0.22 | −0.15 | −0.15 | −0.19 | −0.25 | −0.43 | −0.40 |
| 250 m, p5 | −0.98 | −0.56 | −0.73 | −0.77 | −0.73 | −0.94 | −0.99 | −0.97 | −0.71 |

- **The drop grows with height;** at 250 m it is −0.11 to −0.16 from March to August and largest in October
  (**Inference:** earlier sunsets, the release fixed at 23 UTC). Moisture is under 0.03 points of it at every height.
- **It grows with the evening's solar hour** (`pairs.txt`, `hours.txt` (a)): the four stations' evening flies at
  16.73 h solar. Where it flies at 17.10–17.97 h, at the other eight humid stations, the drop is −0.28, −0.43 and −0.52
  (1,160 pairs); at the dry nine (16.00 h) +0.01, +0.01 and +0.08 (1,456; profile −0.06, moisture +0.07). At 250 m:
  −0.02 at Corpus Christi (16.55 h), −0.22 Brownsville (16.57 h), −0.30 Topeka (16.75 h), −0.27 Lake Charles (16.89 h),
  −0.33 (Lincoln, IL) to −0.50 (Slidell, Wallops Island) at the eight others.
- **The days.** Midday soundings of 1995–2024 are occasional: on those 585 pairs the drop at 250 m is −0.27, and on
  all bands (918) the evening reads 0.15 below its station-month mean, 0.13 at the other eight (**Inference:** stormier
  days). Routine 2025–2026 evenings (1,111, all bands) read 0.16 above it, as the archive drifts: the four stations'
  May–September evening error at 250 m is 0.22 higher in 2017–2026 than in 1995–2005, the field 1.1 K warmer.

## 3. The −0.32 points: the hour, not the climate

The parent split the warm band's 00 UTC gap to the dry draw at 250 m into −0.51 points from moisture and −0.32 from the
temperature profile, +0.296% on 49,092 humid soundings against +0.617% on 48,340 dry ones (`hours.txt` (b)). At midday
the profile's gap is −0.10 (the 12 stations' 15–21 UTC against the dry 17–18 UTC), −0.04 for the four stations'.

1. **One line through every station** (`hours.txt` (d)). Each station's warm 00 UTC mean, against its median solar
   time of release, falls on one line over the 21 stations: −0.272 ± 0.022 points per hour (humid alone −0.26 ± 0.05,
   dry −0.36 ± 0.07). The classes' medians are 17.14 h and 15.95 h, so the hour predicts −0.323 ± 0.027 against the
   −0.321 observed; the humid stations sit 0.012 ± 0.036 above the line.
2. **The same solar hour, two climates** (`hours.txt` (b)). In half-hour bins of warm 00 UTC releases, humid minus dry
   is +0.05 at 16.0–16.5 h (3,525 humid soundings, 18,452 dry), +0.12 at 16.5–17.0 h (16,591, 2,442) and +0.08 at
   17.0–17.5 h (14,894, 311); May–September +0.03, +0.08 and +0.10.
3. **Each station's own day** (`hours.txt` (a)). The same-day drop of §2, which cancels each station's climate, against
   the evening's solar hour over 19 stations: −0.199 ± 0.031 points per hour (the 12 humid alone −0.220 ± 0.062), so
   −0.24 ± 0.04 for 1.19 h. Part of its pairs are occasional (§2), on days that read lower.

**Measurement:** the hour is −0.32 ± 0.03 by route 1 and −0.24 ± 0.04 by route 3; the climate's share is +0.01 ±
0.04 by route 1 (the humid stations' offset from the line), and route 2, like route 1 on scheduled 00 UTC soundings
only, finds none at a given hour. **Inference:** the −0.32 is the later release, toward sunset; the −0.51 from moisture
is the climate, as moisture's part changes by under 0.03 points from midday to evening (§2). Routes 1 and 3 compare
stations by their evening's solar hour, that is by longitude, so a west-to-east trend in the evening's cooling would
share their slopes; route 2, two climates at one hour, makes that less likely, not impossible. Unscaled, the models
agree: 15.9 h to 17.3 h solar is −0.24 to −0.28 points at 250 m along HRRR's curves and −0.21 to −0.35 along GFS's
(`sun-scaling-*.txt`). Scaled by their threefold evening fall (§4) it would be −0.06 to −0.10, but that assumes they
overstate every evening hour alike; the soundings' slopes are three to six times steeper.

## 4. The hour of the day: soundings and a model

**Soundings,** May–September, warm band, the 12 humid stations and Cape Canaveral, binned by the release's solar hour
(`hours.txt` (c)): the mean at 250 m is −0.29 to −0.35 in each hour from 9 to 15 h (54–3,753 soundings an hour), then
−0.45, −0.48, −0.61 and −0.75 from 15 to 19 h; p5 is −0.90 to −1.08 to 17 h, then −1.36 and −1.58. Before 16 h most
are occasional (10–11 h: 46%); the 9–10 h bin is mostly Cape Canaveral's 15 UTC, 9.5% of them with a release time.

**The model against the soundings** (the four stations, May–September 2021–2026, all days; `check-*-by-hour.txt`): at
250 m HRRR's bias is +0.02 points at 11 UTC (2,742 soundings), +0.04 at 17 UTC (681) and −0.17 at 23 UTC (3,387), GFS's
+0.26, +0.04 and −0.22; at 100 and 500 m HRRR's is within 0.05 at 11 and 17 UTC and −0.15 at 23 UTC. Its 1σ is
0.26–0.36; its pad vapor share is within 0.06 of the soundings' over the four stations, 0.09 at each (`check-hrrr.txt`).
- **The evening fall is about three times too large.** On 672 warm same-evening pairs the soundings fall −0.078 ±
  0.013, −0.110 ± 0.017 and −0.159 ± 0.020 (standard error) at 100, 250 and 500 m; HRRR −0.194, −0.322 and −0.372;
  GFS −0.289, −0.408 and −0.475 (`sun-scaling-*.txt`). HRRR's −0.17 at 23 UTC is −0.08 from a 2 m temperature 0.23 K
  too cold and −0.09 from a virtual temperature at 250 m 0.28 K too warm (`bias-split-hrrr.txt`). Corpus Christi's
  soundings show no evening fall (+0.03 on 260 warm pairs); HRRR shows one at every station.

**The hourly curve,** HRRR, warm days, the four stations, May–September 2021–2026, 3,026–3,485 hours a row; GFS's
250 m mean last (`hourly-hrrr.txt`, `hourly-gfs.txt`):

| UTC | CDT | solar h | 100 m | 250 m | 250 m, p5 | 500 m | GFS, 250 m |
|---|---:|---:|---:|---:|---:|---:|---:|
| 15 | 10 | 8.56 | −0.72 | −0.50 | −0.89 | −0.35 | −0.40 |
| 17 | 12 | 10.56 | −0.51 | −0.23 | −0.73 | +0.04 | −0.18 |
| 21 | 16 | 14.56 | −0.49 | −0.25 | −0.85 | +0.01 | −0.30 |
| 22 | 17 | 15.56 | −0.58 | −0.37 | −0.95 | −0.12 | −0.41 |
| 23 | 18 | 16.56 | −0.73 | −0.55 | −1.11 | −0.32 | −0.57 |

- **21 UTC looks like 17 UTC, not 23 UTC:** at 250 m it has gone 0.08 of the way from 17 toward 23 UTC in HRRR and
  0.30 in GFS; halfway comes near 22 UTC, an hour after the window. 16, 18, 19 and 20 UTC sit at −0.33, −0.18, −0.18
  and −0.21; no month moves 21 UTC over 0.04 from 17 UTC. The vapor share at 250 m holds at −0.93 to −0.96%.
- **15 UTC (10 h CDT) is still the morning,** −0.50 in HRRR and −0.40 in GFS at 250 m; 12 soundings flew in that
  hour in 2021–2026, too few to check it.

## 5. Which hour's rows for flights at 10–16 h local time

At the four stations 10–16 h CDT is 8.39–9.06 h to 14.39–15.06 h solar, and 10–16 h CST 9.26–10.06 h to 15.26–16.06 h
(`window.txt` (1)): the midday soundings fly inside, the 00 UTC ones 2 h after the end under CDT. Warm band, all months;
the mix weights midday and 00 UTC half each, as the shipped dry draw takes its two hours [8] (`window.txt`):

| rows | n | 100 m: mean | p1 | p5 | 250 m: mean | p1 | p5 | 500 m: mean | p1 | p5 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| midday, 12 stations (15–21 UTC) | 3,323 | −0.51 | −1.30 | −1.01 | −0.28 | −1.39 | −0.92 | −0.04 | −1.45 | −0.89 |
| midday, four stations (17–18 UTC) | 1,556 | −0.50 | −1.29 | −1.00 | −0.26 | −1.32 | −0.91 | −0.01 | −1.38 | −0.86 |
| the same, 2025–2026 only | 827 | −0.46 | −1.25 | −0.90 | −0.20 | −1.34 | −0.75 | +0.07 | −1.37 | −0.67 |
| 00 UTC, 12 stations | 49,092 | −0.69 | −1.54 | −1.18 | −0.55 | −1.84 | −1.24 | −0.37 | −1.96 | −1.30 |
| humid mix (12 stations) | | −0.60 | −1.44 | −1.12 | −0.41 | −1.66 | −1.11 | −0.20 | −1.78 | −1.13 |
| the dry draw | | −0.03 | −0.92 | −0.60 | +0.23 | −0.96 | −0.42 | +0.47 | −1.13 | −0.42 |

- **Midday rows instead of the mix** raise p5 by 0.11, 0.19 and 0.24 points at 100, 250 and 500 m and p1 by 0.13,
  0.27 and 0.33; May–September, p5 by 0.09, 0.18 and 0.20.
- **The warning's size,** humid less the dry draw: with midday rows the mean is 0.48–0.51 lower, p5 0.41, 0.49 and
  0.47 lower and p1 0.39, 0.43 and 0.32 lower; with the mix p5 is 0.52, 0.68 and 0.71 lower.
- **Against the whole window,** HRRR's 15–21 UTC hours pooled give −0.26 (p5 −0.80) at 250 m against −0.23 (p5 −0.73)
  at 17 UTC (`window-hrrr.txt`; GFS 0.06 and 0.09 apart): midday rows read 0.03–0.06 points high in the mean (in
  HRRR all from the 10 h hour) and 0.07–0.09 at p5, the side that flatters a fin's margin. The occasional days and the
  archive's drift err the other way: the 2025–2026 rows read 0.06 higher in the mean and 0.16 at p5 at 250 m than
  the four stations' full class.

**Inference:** for flights at 10–16 h local time a humid draw should take the midday rows above the pad, not a mix with
00 UTC, which would set the low tail about 0.2 points lower at 250 m with half its rows from the early evening.

## What the project can use

- **For #1790:** humid rows above the pad from the midday class (15–21 UTC at the 12 stations and 17–18 UTC at the
  four agree to 0.03 points at p5); for its warning, a 5th percentile 0.4–0.5 points below the dry draw's at 100–500 m
  and a mean 0.5 below (§5). At the pad the hour barely matters: midday to evening, the share moves +0.01 ± 0.10 (§2).
- **The early edge:** a 10 h CDT flight here flies before the midday plateau in both models, 0.2–0.3 points lower at
  250 m than at 17 UTC; few soundings sample it (Open questions), and the midday rows read high there (§4, §5).

## Open questions

- **ERA5 was not used.** The Copernicus Data Store's terms of use changed on October 28, 2026, and using it after that
  counts as accepting them [9], a step left to the maintainer. A reanalysis would check the models' hourly curve.
- **Why the soundings fall less in the evening than both models** (none at Corpus Christi): not separated.
- **The window's edges:** 15–16 h solar holds 48 soundings, 44 at Cape Canaveral; before 9 h solar (10 h CDT here)
  the four stations hold 14 warm May–September soundings, all occasional ones at 15 UTC (`verify/early.txt`).
- **The archive's drift,** +0.22 points at 250 m in the evening from 1995–2005 to 2017–2026 with the field 1.1 K
  warmer (§2): the radiosonde, the surface reading or the climate.
- **HRRR's native levels** would resolve the lowest 100 m; one CONUS-wide GRIB message per level and hour, not fetched.

## Sources

Read 2026-12-10. IGRA 2.2 states no license; NCEI's landing page gives use constraints and a cite-as line [2]. The
model values are Open-Meteo's output under CC BY 4.0, "Weather data by Open-Meteo.com" [4]. Cached, cited, not copied.

1. NOAA NCEI, IGRA 2.2 files and station list. <https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/>
2. NOAA NCEI, IGRA version 2 landing page.
   <https://www.ncei.noaa.gov/access/metadata/landing-page/bin/iso?id=gov.noaa.ncdc:C00975>
3. The project's notes [humid-field-vapor-share-soundings](humid-field-vapor-share-soundings.md) (§2, §3, §6) and
   [known-air-speed-error](known-air-speed-error.md) (§1–§3), with their caches under `refs/research/`.
4. Open-Meteo, Historical Forecast API documentation, terms and license. <https://open-meteo.com/en/terms>,
   <https://open-meteo.com/en/docs/historical-forecast-api>, <https://open-meteo.com/en/licence>
5. NOAA GML, "General Solar Position Calculations". <https://gml.noaa.gov/grad/solcalc/solareqns.PDF>
6. Dowell et al., "The High-Resolution Rapid Refresh (HRRR): an hourly updating convection-allowing forecast model.
   Part I", Weather and Forecasting 37 (2022), 1371–1395, p. 1377. <https://doi.org/10.1175/WAF-D-21-0151.1>
7. NOAA Global Systems Laboratory, HRRR page (version 4 from December 2, 2020). <https://rapidrefresh.noaa.gov/hrrr/>
8. `lapse_speed_error_share` in `crates/hpr-forensics/src/synthetic/intervals.rs`: half the draws from each hour.
9. ECMWF forum, "Upcoming CDS Terms of Use change". <https://forum.ecmwf.int/t/upcoming-cds-terms-of-use-change/15374>
