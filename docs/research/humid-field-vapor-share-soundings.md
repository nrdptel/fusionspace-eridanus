# Humid and coastal soundings: a corrected speed's error from the pad to 500 m

**In short: on humid fields the pad's moisture share is −0.9 to −1.0% of speed on warm days, against the dry
draw's −0.4 to −0.6%, and it barely thins in the first 500 m.** Over 252,034 soundings at 12 humid and coastal
stations (1995–2026) the share T_pad / T_v − 1 is −0.91 ± 0.22% on warm evenings (00 UTC, the field more than
10 K above the standard atmosphere) and −0.97 ± 0.18% near midday (15–21 UTC). The dry stations give −0.37 ± 0.21%
and −0.56 ± 0.22%. Its 1st percentile is −1.29% in both, and half of those soundings (52.6%, 50.3%) lie below the
dry draw's 1st percentile. At 250 m a corrected speed's mean is −0.55% and −0.28% against the dry +0.28% and
+0.18%: low, the flattering side for a fin's margin. The share never reaches −2%. This is the companion to
[humid-field-vapor-share](humid-field-vapor-share.md), and it measures what
[#1790](https://github.com/nrdptel/fusionspace-eridanus/issues/1790) asks beside
[the dry draw](known-air-speed-error.md).

**How far to trust it.** This note's computation from public soundings with the dry note's scripts, which
reproduce that note's rows as text. The East's routine soundings fly in the early evening and at sunrise, not
when people fly; the midday class is 5,185 soundings, most of them occasional, on days a little moister than
usual. The first level above the surface is about 67 m up at the median. Outputs named below are in the gitignored
`refs/research/humid-field-vapor-share/c/out/`; "points" are percent of speed.

## 1. Stations, screening and scripts

- **Stations,** from IGRA's list [1], 3–277 m above sea level. Gulf (the Gulf coast and Florida): Brownsville,
  Corpus Christi, Lake Charles, Slidell, Tampa Bay. Southeast (with the mid-Atlantic): Charleston, Peachtree City,
  Greensboro, Wallops Island. Inland: Nashville, Lincoln IL, Topeka. Reported apart: Cape Canaveral.
- **Screening** is the dry note's [3], on period-of-record files dated November 17, 2026, from 1995 on. Of
  278,604 soundings at the kept hours, 15,343 have no usable surface record, 10,980 no surface height, 234 stop
  short of 3 km and 13 fail the lapse check; 252,034 are kept (`screening.txt`).
- **Classes** go by nominal hour, as the dry scripts select: 00 UTC (00 or 23; 120,570 soundings), 12 UTC (11 or
  12; 126,279) and 15–21 UTC (5,185).
- **Scripts.** The extractor is the dry note's, patched to keep hours 11, 12 and 15–21 UTC beside 0, 17, 18 and
  23, and to add columns after the dry ones: p, T, T_v, mixing ratio and vapor share at 0 to 1,000 m. The
  summaries reuse the dry note's percentile, 1σ, bands and lapse check.
- **Control.** Run on the nine dry stations' cached files, the patched extractor gives 79,760 rows at the dry
  hours, identical as text in all 59 shared columns to the dry note's (`control.txt`).
- **No dew point** at the surface in 8 kept soundings, and at a level used to 500 m in 383. The speed tables take
  those as dry, the dry note's rule; the vapor-share figures drop them. No mean, p1, p5 or p50 moves by over 0.06.

## 2. The speed's error on the 12 humid stations

The error is T_A(p(z)) / T_v(z) − 1, with T_A the temperature the correction takes the air to have [3]. Percent
of true speed; "low" is the share of soundings reading low. The middle band holds 63,564 soundings at 00 UTC and
1,676 at 15–21 UTC, the warm band 49,092 and 3,323 (`summary-humid.txt`):

| ΔT band | z | 00 UTC: mean | 1σ | p1 | p5 | p50 | low | 15–21 UTC: mean | 1σ | p1 | p5 | p50 | low |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| −10 to +10 K | pad | −0.50 | 0.25 | −1.05 | −0.94 | −0.46 | 100.0% | −0.63 | 0.25 | −1.09 | −1.00 | −0.66 | 100.0% |
| | 100 m | −0.55 | 0.44 | −1.93 | −1.33 | −0.49 | 93.8% | −0.38 | 0.45 | −1.47 | −1.06 | −0.39 | 78.9% |
| | 250 m | −0.53 | 0.59 | −2.36 | −1.63 | −0.44 | 83.5% | −0.29 | 0.62 | −2.02 | −1.30 | −0.26 | 67.0% |
| | 500 m | −0.52 | 0.79 | −2.90 | −2.00 | −0.39 | 71.4% | −0.36 | 0.93 | −3.22 | −2.01 | −0.21 | 59.4% |
| above +10 K | pad | −0.91 | 0.22 | −1.29 | −1.20 | −0.95 | 100.0% | −0.97 | 0.18 | −1.29 | −1.20 | −1.00 | 100.0% |
| | 100 m | −0.69 | 0.32 | −1.54 | −1.18 | −0.69 | 98.3% | −0.51 | 0.33 | −1.30 | −1.01 | −0.52 | 94.3% |
| | 250 m | −0.55 | 0.41 | −1.84 | −1.24 | −0.52 | 93.3% | −0.28 | 0.40 | −1.39 | −0.92 | −0.27 | 78.0% |
| | 500 m | −0.37 | 0.50 | −1.96 | −1.30 | −0.30 | 78.9% | −0.04 | 0.47 | −1.45 | −0.89 | 0.00 | 49.9% |

The cold band (7,914 at 00 UTC) has a pad mean of −0.15% and a 1st percentile of −0.30%. 12 UTC reads lower:
over its 126,279 soundings the mean is −0.63%, −1.34%, −1.75% and −2.01% at the pad, 100, 250 and 500 m.

## 3. Beside the dry draw

Humid minus dry, in points, with 00 UTC beside the dry 00 UTC and 15–21 UTC beside the dry 17–18 UTC. "<p1" and
"<p5" are the shares of humid soundings below the dry draw's p1 and p5 there, 1% and 5% if it fit
(`beside-dry.txt`):

| ΔT band | z | 00 UTC: mean | p50 | p5 | p1 | <p1 | <p5 | 15–21 UTC: mean | p50 | p5 | p1 | <p1 | <p5 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| −10 to +10 K | pad | −0.27 | −0.26 | −0.49 | −0.42 | 30.4% | 51.2% | −0.33 | −0.40 | −0.32 | −0.30 | 29.7% | 47.7% |
| | 100 m | −0.53 | −0.49 | −0.77 | −0.84 | 9.9% | 43.8% | −0.37 | −0.45 | −0.33 | −0.22 | 2.0% | 20.3% |
| | 250 m | −0.65 | −0.63 | −0.90 | −0.72 | 4.9% | 30.6% | −0.26 | −0.38 | +0.15 | +0.16 | 0.8% | 3.3% |
| | 500 m | −0.74 | −0.79 | −0.79 | −0.36 | 1.9% | 17.0% | −0.14 | −0.14 | +0.09 | −0.24 | 1.3% | 4.1% |
| above +10 K | pad | −0.54 | −0.64 | −0.41 | −0.35 | 52.6% | 74.1% | −0.41 | −0.43 | −0.30 | −0.29 | 50.3% | 71.1% |
| | 100 m | −0.71 | −0.72 | −0.59 | −0.57 | 16.8% | 63.3% | −0.42 | −0.43 | −0.41 | −0.47 | 14.7% | 40.7% |
| | 250 m | −0.83 | −0.83 | −0.79 | −0.70 | 6.8% | 58.7% | −0.46 | −0.45 | −0.52 | −0.61 | 8.5% | 35.5% |
| | 500 m | −0.93 | −0.91 | −1.00 | −0.74 | 6.0% | 50.5% | −0.42 | −0.42 | −0.39 | −0.38 | 3.3% | 12.3% |

- **The gap does not shrink with height.** In the warm band its mean goes from −0.54 points at the pad to −0.93
  at 500 m at 00 UTC and stays at −0.41 to −0.46 near midday. The cold band's gap in the mean is within 0.20.
- **Moisture's pull at 250 m,** the error with T in place of T_v less the error, is 0.14, 0.45 and 0.85 points in
  the three bands at 00 UTC against the dry 0.11, 0.20 and 0.34. Near midday it is 0.15, 0.57 and 0.88 against
  0.14, 0.26 and 0.52.
- **So the warm band's gap at 250 m splits** into −0.51 points from moisture and −0.32 from the temperature
  profile at 00 UTC, and −0.36 and −0.10 near midday. **Inference:** likely the evening hour in part (§6), but
  not bounded (Open questions).
- **The largest low-side gap** among groups of 100 or more by band, region and month, in the 00 and 15–21 UTC
  classes, is the Gulf's 00 UTC middle band in August (232 soundings): −0.82 points in the mean at the pad, every one
  below the dry p1, and −1.84 at 250 m.

## 4. The moisture's share alone, mixed and inverted

Over all months the warm band's mean share T(z) / T_v(z) − 1 is −0.91%, −0.86%, −0.84% and −0.81% at the pad,
100, 250 and 500 m at 00 UTC (49,059 soundings) and −0.97%, −0.89%, −0.87% and −0.85% near midday (3,319). The
share at 500 m less the pad's is +0.10 points (5th to 95th percentile −0.01 to +0.26) and +0.12 (0.00 to +0.25).

A sounding is an **inversion** if T at 100 m or 250 m is above the surface's; else **mixed** if the virtual
potential temperature at 500 m is within 1 K of the surface's. May–September medians, with w the mixing ratio in
g/kg and the error the speed's (`vapor-share.txt`):

| class | regime | n | share: pad | 100 m | 250 m | 500 m | w: pad | 500 m | error: 100 m | 250 m | 500 m | p5, 250 m |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 00 UTC | mixed | 37,774 (77.0%) | −0.93 | −0.88 | −0.86 | −0.82 | 15.7 | 13.8 | −0.63 | −0.44 | −0.21 | −0.88 |
| 12 UTC | inversion | 40,111 (75.6%) | −0.91 | −0.93 | −0.89 | −0.82 | 15.3 | 13.8 | −1.65 | −2.07 | −2.19 | −3.46 |
| 15–21 UTC | mixed | 2,584 (87.7%) | −1.01 | −0.92 | −0.91 | −0.89 | 17.0 | 15.0 | −0.53 | −0.27 | +0.01 | −0.76 |

The moisture's share is the same in both regimes to 0.1 points; the total error is not. Under the 12 UTC
inversion the pad sits cold: the warmer of T at 100 and 250 m less the surface's has a median of 2.1 K (5th to
95th percentile 0.2–6.9 K), and that, not the moisture, takes the error to −2.07% at 250 m.

## 5. By month and by region

The 12 stations, all bands. The pad columns are the vapor share; 100 m and 250 m are the speed's error's median,
and the last column of each class its 5th percentile at 250 m (`by-month.txt`):

| | 00 UTC n | pad p50 | p5 | p1 | 100 m | 250 m | p5 | 15–21 n | pad p50 | p5 | p1 | 100 m | 250 m | p5 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| May | 9,885 | −0.76 | −1.11 | −1.21 | −0.51 | −0.35 | −1.17 | 372 | −0.87 | −1.12 | −1.17 | −0.44 | −0.24 | −0.85 |
| Jun | 9,567 | −0.94 | −1.19 | −1.29 | −0.67 | −0.50 | −1.50 | 455 | −1.03 | −1.23 | −1.34 | −0.58 | −0.34 | −1.25 |
| Jul | 9,783 | −1.03 | −1.22 | −1.30 | −0.77 | −0.60 | −1.71 | 494 | −1.07 | −1.23 | −1.30 | −0.66 | −0.39 | −1.11 |
| Aug | 9,981 | −1.01 | −1.22 | −1.31 | −0.78 | −0.62 | −1.65 | 738 | −1.03 | −1.21 | −1.31 | −0.58 | −0.33 | −1.13 |
| Sep | 9,920 | −0.90 | −1.18 | −1.28 | −0.76 | −0.63 | −1.44 | 891 | −0.96 | −1.18 | −1.27 | −0.53 | −0.30 | −1.13 |

**Every month lies outside the dry draw at the pad:** 17.7% (January) to 74.1% (July) of 00 UTC soundings are
below the dry p1 of their band. April's and October's pad medians are −0.53% and −0.65%. The warm band by region:

| region | 00 UTC n | pad mean | p1 | <dry p1 | 250 m mean | p5 | 15–21 n | pad mean | p1 | <dry p1 | 250 m mean | p5 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Gulf | 26,567 | −0.98 | −1.32 | 67.1% | −0.54 | −1.23 | 2,008 | −1.02 | −1.30 | 62.2% | −0.30 | −0.95 |
| Southeast | 11,773 | −0.86 | −1.24 | 42.3% | −0.61 | −1.39 | 676 | −0.91 | −1.23 | 35.7% | −0.26 | −0.88 |
| inland | 10,752 | −0.79 | −1.25 | 28.4% | −0.48 | −1.13 | 639 | −0.87 | −1.27 | 28.3% | −0.23 | −0.79 |
| Cape Canaveral | 3,219 | −1.05 | −1.33 | 78.7% | −0.73 | −1.43 | 4,533 | −1.05 | −1.34 | 66.9% | −0.27 | −0.92 |

No class passes −1.5% at the pad on more than 0.1% of its soundings; the lowest value of all is −1.81%.

## 6. The hours, and how coarse the soundings are

- **00 UTC is early evening.** By release time, given on 98% of soundings, its median is 23:03 UTC, 17.3 h local
  solar time [5]. The sun is up on 99.8% of June, 97.3% of August, 58.5% of October and 25.0% of December
  soundings. The dry stations' 00 UTC, worked the same way, is at 15.9 h (`sun.txt`).
- **12 UTC is sunrise** (5.3 h solar time; sun up on 72.4% of June soundings). **15–21 UTC is midday:** a median
  of 11.3 h (5th to 95th percentile 10.3–13.6 h), where the dry stations' 17–18 UTC class is at 10.05 h.
- **The daytime days are a little moister than usual.** 3,936 of the 5,185 are occasional soundings from
  1995–2024; on their days the routine 00 UTC pad share is 0.08 points lower than the same station-months' mean
  (0.07 over every day with a midday sounding). Of the 1,249 from 2025–2026, 1,132 are at four stations: Lake
  Charles and Corpus Christi fly 18 UTC almost daily from mid-2025, Brownsville and Topeka for a few months of
  2026 (`special-days.txt`).
- **Cape Canaveral** holds 5,518 nominal 15–21 UTC soundings since 1995, 4,365 of them at 15 UTC (9.7 h solar time by
  the nominal hour; 7.5% give a release time), but 19,246 of its soundings give no surface height. With the height
  taken from the station list, which heights above the field never use, 5,445 pass, 784–913 in each month from May to
  September (`hours.txt`).
- **The first level above the surface** is about 67 m up at the median, under 100 m in about 70% and under 250 m
  in 98% of soundings (`first-level.txt`); one to five levels, three at the median, lie below 500 m, joined by
  straight lines.
- **What the straight line does.** Near midday in May–September, the 1,000 soundings with a first level under
  50 m have a share at 100 m 0.09 points smaller than the pad's; the 771 with it at 100–150 m, 0.05.
  **Inference:** a coarse sounding keeps about 0.04 points too much moisture at 100 m.
- **By hand** (`hand-check.txt`). Lake Charles at 18 UTC on July 20, 2021: surface p 1,013.76 hPa, T 26.3 °C and
  a dew point depression of 2.2 K as archived, so a dew point of 24.1 °C. Bolton's formula [4] gives e = 6.112
  exp(17.67 × 24.1 / (24.1 + 243.5)) = 30.01 hPa. Then q = 0.622 e / (p − 0.378 e) = 0.01862, T_v = 299.45 ×
  (1 + 0.6078 q) = 302.84 K and T / T_v − 1 = −1.119%; the script has −1.1192%.

## What the project can use

- **For #1790's warning:** on a humid warm day the pad's share is −0.9 to −1.0% in the mean and −1.3% at the 1st
  percentile. That is 0.4–0.5 points below the dry draw's mean (0.3–0.6 by region) and 0.3 below its 1st
  percentile; at 250 m the mean gap is 0.5–0.8 points.
- **For a fix to the draw:** `table-humid-ev.txt` prints the humid p1, p5, p50, p95 and p99 as the dry note's
  table script does, for three classes, three bands and nine heights. At the pad in the warm band the p50 would
  go from −0.31% to −0.95% at 00 UTC, and the p1 from −0.94% to −1.29%.
- **A pad dew point would raise** the corrected speed by the pad's share at every height: in the warm band 0.91
  and 0.97 points in the mean, 1.29 at the 1st percentile (§2). The share thins by only 0.1 points to 500 m (§4),
  so one reading at the pad serves the whole low climb (**Inference**).
- **Terms.** IGRA 2.2's readme (updated September 4, 2025) states no license. Its NCEI page states use
  constraints (the user bears responsibility; no warranty) and a cite-as line with DOI 10.7289/V5X63K0Q [1], [2].
  The files stay cached under `refs/` and are cited, not copied.

## Open questions

- A humid field's late morning (9–11 h solar time) away from the coast: only Cape Canaveral samples that hour.
- The 00 UTC gap's −0.32 points from the temperature profile, between the evening hour and the climate: not
  bounded. The dry stations' 00 UTC is 1.3 h earlier by the sun.
- Why four stations fly 18 UTC so often in 2025–2026: the NWS notice read [6] names no sites.
- The radiosonde's own dew point error is not sized. Wallops Island's range-support hours hold 130 kept 15–21 UTC
  soundings, too few to report apart.

## Sources

Read 2026-12-10. Scripts, outputs and downloads are in the gitignored `refs/research/humid-field-vapor-share/c/`.

1. NOAA NCEI, IGRA 2.2: `doc/igra2-station-list.txt`, `doc/igra2-data-format.txt`, `doc/igra2-readme.txt` and 13
   `access/data-por/` files. <https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/>
2. NOAA NCEI, IGRA version 2 landing page.
   <https://www.ncei.noaa.gov/access/metadata/landing-page/bin/iso?id=gov.noaa.ncdc:C00975>
3. The project's notes [known-air-speed-error](known-air-speed-error.md) and
   [known-air-height-error](known-air-height-error.md) (§1), with their caches under `refs/research/`.
4. Bolton, "The computation of equivalent potential temperature", Mon. Wea. Rev. 108 (1980), 1046–1053, eq. 10,
   p. 1047, read in the Internet Archive's copy (October 28, 2023) of the journal's PDF:
   <https://journals.ametsoc.org/downloadpdf/journals/mwre/108/7/1520-0493_1980_108_1046_tcoept_2_0_co_2.pdf>
   <https://doi.org/10.1175/1520-0493(1980)108%3C1046:TCOEPT%3E2.0.CO;2>
5. NOAA GML, "General Solar Position Calculations". <https://gml.noaa.gov/grad/solcalc/solareqns.PDF>
6. NWS, Service Change Notice 25-36 (April 17, 2025).
   <https://www.weather.gov/media/notification/pdf_2025/scn25-36_suspension_of_raob_launches.pdf>
