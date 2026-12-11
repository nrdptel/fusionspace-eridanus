# ERA5's wind miss in the afternoon mixed layer, 0–3 km over US land

**In short: against 223 afternoon soundings that show no sign of having reached ERA5, at 17 lowland places from
Texas to New Hampshire, ERA5 misses one sonde's wind by 1.7–2.1 m/s per component at every height to 3 km (1.84 m/s
over 0–3 km, 90% interval 1.74–1.91), and where ERA5 had no sounding to draw on, the afternoon is not measurably
above the hour of the 00 UTC sounding.** Over 0–3 km the afternoon-to-evening ratio is 0.96 (0.88–1.05) at
independent soundings on the same two days, and 1.00 (0.92–1.10) for three profilers' hourly means against 17 h
local. At one Oklahoma station whose soundings ERA5 took it is 1.05 (0.90–1.20) at 12:30 and 1.17 (1.03–1.27) at
15:30, the one clear excess, and that sits at 2–3 km. So the afternoon miss is ERA5-sized. It lies inside the
1.8–2.4 m/s that [era5-wind-direction-us](era5-wind-direction-us.md) gives for the day, and the reason
[boundary-layer-gusts-dispersion](boundary-layer-gusts-dispersion.md) gives for leaving gusts out of a flight
(issue #39, the known risk that flight omits turbulence) holds over lowland. The gust is in the data all the same:
by day a sonde differs more from one flown minutes away than at night, in the evening as much as in the afternoon
(§4). Four mountain places read 2.0–2.7 m/s above 1 km. **How far to trust it:** every σ is this note's
computation. The size rests on 123 dates, 69 of them in August and September; June and July hold 17 of the 223
soundings. The independent contrast rests on two days, in October and April, at 14 places, and one screened sounding
moves it from 0.96 to 1.00. "No sign" is absence from the station archive, not proof. Read 2026-12-11.

## 1. Three footings, one statistic

σ is the per-component miss, sqrt(mean((Δu² + Δv²)/2)), where Δ is ERA5 minus the instrument and each sounding or
hour weighs the same. ERA5 is the hourly u and v on 16 pressure levels, 500–1,000 hPa, from NCAR's copy [2], taken
bilinear in space and linear in time. Intervals are the 5th to 95th percentile of 2,000 bootstrap draws. "Afternoon"
is about 17–22 UTC, 10.5–15.5 h by the sun at 97.5° W; "evening" is the hour of the 00 UTC sounding, 23–02 UTC.

- **Independent sondes.** 61 soundings by student teams of the eclipse balloon project, flown hourly on the
  afternoons before the 2023 and 2024 eclipses (14 lowland places) [4], and 162 midday ozonesonde flights at St.
  Louis and Huntsville in 2013 [5] and at Idabel, Oklahoma, in 2010–2016 [6]. Samples are every 100 m from 100 to
  3,000 m above the release. Jumpy raw GPS winds get a centered 40 s mean: 73 of the 223, and without them the
  pool reads 1.88 m/s. Screens that never use ERA5 keep 950 of 1,147 files.
- **One station at four hours.** Lamont, Oklahoma, from the global radiosonde archive (IGRA) [1]: 353 soundings on
  113 days, April–October 2015–2023, released near 06:30, 12:30, 15:30 and 18:30 CDT. ERA5 is compared at each
  reported wind level, a median 12 below 3 km, speeds in whole knots. Two 2024 windows were left out (§6).
- **Profilers.** Hourly consensus winds from NOAA's 915 MHz boundary-layer profilers at Ainsworth, Nebraska,
  Mobridge, South Dakota, and St. James, Minnesota [9]: 80 site-days and 2,010 hours, April–October 2011–2012,
  gates from 121–138 m up. Each hour is a 54-minute mean, so it holds no gust. One rule, set from the airport
  anemometer beside the profiler [11], drops four Mobridge days of ground clutter; nothing is screened on ERA5.

## 2. The afternoon miss by height

σ per component, m/s, with 90% intervals. Lamont's first row is the station's surface report and its 0–3 km row
covers 0.25–3 km. Soundings: 222–223, 109–112 and 41–43; the profiler cells hold 232–389 hours.

| Height above ground | Independent sondes | Lamont 12:30 | Lamont 15:30 | Profilers, 12–16 h CST |
|---|---:|---:|---:|---:|
| 0–0.25 km | 1.74 (1.61–1.84) | 1.77 | 2.17 | 2.31 (2.09–2.54) |
| 0.25–0.5 km | 1.69 (1.56–1.78) | 1.67 | 1.83 | 2.34 (2.08–2.60) |
| 0.5–1 km | 1.70 (1.59–1.79) | 1.84 | 1.89 | 2.38 (2.12–2.65) |
| 1–1.5 km | 1.96 (1.80–2.11) | 1.92 | 2.02 | 2.56 (2.34–2.78) |
| 1.5–2 km | 2.07 (1.88–2.20) | 2.00 | 1.88 | 2.77 (2.50–3.04) |
| 2–3 km | 1.79 (1.70–1.87) | 2.16 | 2.04 | 2.86 (2.60–3.11) |
| 0–3 km, all samples | 1.84 (1.74–1.91) | 1.96 | 1.96 | 2.46 (2.26–2.65) |
| Layer-mean wind, 0–1 km | 1.25 (1.14–1.34) | 1.21 | 1.38 | 2.08 (1.81–2.36) |
| Layer-mean wind, 0–3 km | 0.79 (0.68–0.87) | 0.91 | 1.08 | 1.61 (1.44–1.79) |

- **By place, 0–3 km.** St. Louis 1.55 m/s (30 soundings), Huntsville 1.62 (31), Idabel 1.95 (101), the eclipse
  places 1.90 (61). Not in the 223: coastal Houston, 1.47 (25), and Tallahassee, a weather-service site, 1.94 (29).
- **Little bias, weak dependence on speed.** At the independent sondes the mean Δu and Δv stay within ±0.26 m/s.
  By ERA5's speed (under 5, 5–10, over 10 m/s) σ is 1.75, 1.95 and 2.08 m/s; for the profilers 2.47, 2.58, 2.61.
- **The profiler column includes the profiler.** Its two pulse modes differ by 0.84–1.12 m/s per component in the
  afternoon: about 0.60–0.80 m/s each, if they err alike and independently. An hourly 915 MHz profiler and a tower
  level differed in speed by 1.04 m/s [15, Table 1]. **Inference:** taking 0.6–1.0 m/s out of 2.34 m/s in
  quadrature leaves 2.1–2.3 m/s for ERA5's own miss of the hourly mean at 0–1 km. The sites are also windier.

## 3. Afternoon against the hour of the 00 UTC sounding

Ratio of σ, afternoon over evening, with 90% intervals. The independent column is the eclipse project's 61
afternoon and 54 evening soundings; Lamont's are 105–110 and 41–43 shared days; the profilers' evening is 17–19 h.

| Height | Independent, 2 days | Lamont 12:30 / 18:30 | Lamont 15:30 / 18:30 | Profilers |
|---|---|---|---|---|
| 0–0.25 km | 0.86 (0.75–1.05) | 0.88 (0.75–1.04) | 0.98 (0.84–1.16) | 0.87 (0.79–0.97) |
| 0.25–0.5 km | 0.90 (0.79–1.05) | 0.89 (0.70–1.14) | 1.07 (0.85–1.41) | 0.89 (0.79–1.00) |
| 0.5–1 km | 0.93 (0.76–1.15) | 1.09 (0.91–1.34) | 1.22 (0.97–1.46) | 0.93 (0.84–1.04) |
| 1–1.5 km | 1.03 (0.83–1.24) | 0.96 (0.84–1.09) | 1.02 (0.85–1.20) | 0.94 (0.85–1.05) |
| 1.5–2 km | 1.05 (0.92–1.18) | 1.04 (0.87–1.22) | 1.10 (0.97–1.25) | 0.95 (0.85–1.07) |
| 2–3 km | 0.91 (0.79–1.08) | 1.18 (0.97–1.39) | 1.33 (1.15–1.50) | 0.90 (0.80–1.03) |
| 0–3 km | 0.96 (0.88–1.05) | 1.05 (0.90–1.20) | 1.17 (1.03–1.27) | 0.89 (0.82–0.97) |
| Layer mean, 0–1 km | 0.89 (0.70–1.09) | 0.84 (0.64–1.17) | 1.06 (0.84–1.36) | 0.92 (0.81–1.04) |
| Layer mean, 0–3 km | 1.15 (0.83–1.46) | 0.99 (0.72–1.52) | 1.43 (1.04–1.79) | 0.87 (0.73–1.03) |

- **A test of the gust's size (Inference).** The gust note puts the within-hour gust at 1.1–1.2 m/s per component.
  If the evening sounding held none of it and the afternoon one all, the ratio would be sqrt(σ_evening² + (1.1–1.2
  m/s)²)/σ_evening: 1.14–1.19 for the evening figures here, 1.86–1.99 m/s. The independent soundings give 0.96, at
  most 1.05: an excess of −0.59 m/s in quadrature, at most +0.57.
- **One sounding matters.** The hour-to-hour screen drops one afternoon sounding that differs from its team's
  soundings before and after by 5.1 m/s per component. With it kept, the ratio is 1.00 (0.91–1.10), still under
  1.14, and the excess +0.19 m/s, at most +0.82.
- **Lamont agrees at midday and exceeds at 15:30.** The 12:30 ratio holds the test's range inside its interval and
  moves with the days chosen: 0.86 to 1.25 over six subsets. At 15:30 the excess is +1.01 m/s (0.44–1.28), on 42
  days in only 9 runs of consecutive days; without its largest day the ratio is 1.10. It is clear only at 2–3 km,
  above the median mixed-layer top of 1,418 m: not where a convective gust would put it (**Inference**).
- **The evening sounding is still a daytime one.** At 18:30 CDT 95 of Lamont's 111 soundings hold a mixed layer at
  least 300 m deep. The profilers show the miss growing after that hour, not before: at 0–1 km σ is 2.33 m/s at 17
  h CST (77 hours) and 2.67 at 18–19 h. Afternoon over 17 h alone is 1.01 (0.89–1.12), and 1.00 (0.92–1.10) at
  0–3 km. At Idabel midday is not the worse hour either: 1.95 m/s on 101 afternoons, 2.10 on 22 mornings.

## 4. Where the gust went

- **By day one sonde carries more of its own.** Four lowland eclipse places had two or more teams within 18 km.
  For two teams' sondes 5–34 minutes apart, half the squared difference is what one sonde carries alone. Over 0–3
  km that is 1.37 m/s per component by day (1.17–1.57; 19 pairs) and 0.99 at night (0.93–1.06; 43): 0.95 m/s more
  in quadrature, near the gust note's 1.1–1.2 m/s. Afternoon and evening do not differ: 1.33 (11 pairs), 1.41 (8).
- **ERA5's miss of what two sondes share is smaller by day (Inference).** From the mean of a pair's two
  differences from ERA5, less the scatter left in that mean, the shared miss over 0–3 km is 1.26 m/s by day
  (1.05–1.43) and 1.64 at night (1.52–1.76). The two parts trade places and their sum in quadrature stays near 1.9
  m/s, so a score against one sonde is flat across the day. The profilers' gust-free hourly means agree gate by
  gate: the afternoon is their smallest miss (§5).
- **A mountain place changes the picture.** With one New Mexico place added (12 of 23 afternoon pairs, 13 of 21
  evening ones), one sonde alone carries 1.56 m/s by afternoon against 1.22 by evening.
- **Inside the mixed layer the miss is no larger than above it.** With the layer's top z_i from a parcel test,
  the independent lowland afternoons (210 soundings, median z_i 1,275 m) read 1.75 m/s below 0.9 z_i and 1.83
  above 1.1 z_i, ratio 0.95 (0.88–1.03). At Lamont it is 0.88 (0.80–0.96) at 12:30 and 0.87 (0.78–0.96) at 15:30.

## 5. Other hours, mountains and published scores

- **Night, northern Plains.** Against the profilers σ at 0–1 km is 3.33 m/s at 22–04 h CST (3.04–3.60), so the
  afternoon's 2.34 is 30% below it; by the hour it is 2.2–2.5 m/s from 09 to 17 h and 3.2–3.5 from 21 to 02 h
  (250–1,000 m). The eclipse places do not show it: 1.90 m/s on 177 night soundings, the afternoon's figure.
- **Dawn at Lamont** is the worst hour below 1 km: 2.44 m/s at 0.25–0.5 km and 2.26 at 0.5–1 km, 1.54 (1.30–1.82)
  and 1.45 (1.22–1.70) times the evening's on 83–84 shared days.
- **Mountains: a lead, not a figure.** Three eclipse places in New Mexico, Colorado and Utah, released at
  1,650–2,030 m, read 1.80, 1.86, 1.77, 2.11, 2.68 and 2.70 m/s up the six height bins (23 afternoon soundings,
  one place's dates taken from its file headers). Socorro's ozonesondes read 2.18 m/s over 0–3 km (26 soundings).
- **Season.** The profilers' afternoon miss at 0–1 km is 2.67 m/s in June–July, 2.12–2.20 in the other months.
- **No published score by hour was found** for ERA5 against independent profiles over US land. The nearest is an
  older model: at 40 VORTEX2 soundings it did not use (17:38–23:36 UTC, May–June, Plains) the RUC analysis misses
  by an RMS vector of about 3.1–3.2 m/s at 875–850 hPa (read off [16, Fig. 4a]), 2.2 m/s a component (**Inference**).

## 6. Did ERA5 receive them?

- **Independent sondes: no sign of it.** None of the 17 places is a station in IGRA's list (2,931 parsed) [1], and
  none has an active one within 35 km except one eclipse place (14 km from Midland's) and Huntsville (14 km from
  Redstone Arsenal, whose 9 soundings in September 2013 all left near 11:35 UTC). The eclipse record never
  mentions the weather services' network [4]. GRAINEX and M2HATS sent theirs out in real time: left out [7, 8].
- **Lamont: most likely yes, so its figures are lower bounds.** WMO's monitor lists what each center received by
  six-hour period [3]. Of 52 periods with a Lamont release in 2019–2025, ECMWF shows 39 received and 13 not; all 13
  fall in two 2024 windows (06-12 to 06-24, 09-20 to 10-02). An analysis drawn to a sounding can hide part of an
  afternoon excess, by an amount not sized here. In those windows 47 of 64 soundings miss ERA5 by over 4 m/s, and
  for June the file's own heights point to misdated soundings; they were left out after that was seen.
- **Profilers: very probably not.** ERA5's list of inputs has a row for American wind profilers but names no
  stations [12, Table 15]. ECMWF's 1999 list held 32 stations of the US profiler network, none used below 700 hPa
  [13, Table 2]. Other agencies' profilers are shared through NOAA's MADIS, whose list today names none of these
  three [14]; by NCEP's log they left the global circuit on 2006-04-28, decoded again from MADIS in 2008 [10].

## What the project can use

- **Data and terms.** The eclipse soundings are CC0 1.0 [4]: cache or cite. The ozonesonde sets ask for
  acknowledgment or contact with their leads [5, 6], and IGRA states no license [1]: cache only, aggregates. The
  profiler files are US government data, free with credit [9]. NCAR's ERA5 copy is CC BY 4.0 [2].
- **A next station.** Amarillo has 157 days with a midday and an evening release in May–October 2025, with 37–39
  wind levels below 3 km at 0.1 m/s. Twelve weather-service sites began routine midday releases in 2025.

## What this suggests

1. **Issue #39 and the known risk can keep their sized reason over lowland.** The afternoon miss is 1.7–2.1 m/s
   per component, inside the day's 1.8–2.4 m/s. At soundings with no sign of reaching ERA5 its excess over the
   evening is at most +0.57 m/s in quadrature, +0.82 with one screened sounding kept. The daytime wind prior that
   `hpr mc` would take needs no afternoon widening.
2. **Don't add a gust term on top of a sonde-scored prior (Inference).** By day a sonde's own 1.4 m/s is already
   inside the 1.9 m/s (§4); adding 1.1–1.2 m/s to 1.8–2.4 m/s would count the mixed layer's motion twice.
3. **A prior tied fully across height overstates drift (an idea).** The layer-mean miss is 1.25 m/s over 0–1 km and
   0.79 m/s over 0–3 km, against 1.7 and 1.84 m/s at a point in those layers. One σ applied to the whole column
   overstates a descent's drift spread by about 1.4 times from 1 km and 2.3 times from 3 km (**Inference**).
4. **Night and dawn deserve the larger figure:** 3.3 m/s at night against Plains profilers and 2.3–2.4 m/s below 1
   km at dawn at Lamont, beside the parent's "above 3.2 m/s on the worst nights". Mountains may need their own.
5. **Run Amarillo's 2025 pairs** for a second station with detailed winds; expected to settle the midday ratio,
   which Lamont leaves between 0.86 and 1.25.

## Open questions

- The independent afternoon-to-evening contrast has two days, neither in summer, and no storm days; §4's day pairs
  are 19, at four places. The soundings of CHEESEHEAD19, SWEX, PECAN, IHOP_2002, TORUS, MPEX and PERiLS were not
  fetched, and their readmes are silent on real-time sending.
- What raises Lamont's 15:30 miss at 2–3 km, and why its 2024 windows mismatch in September–October.
- No source says whether an eclipse sounding reached the weather services, and no station list of what ERA5 used
  was found. A rocket crosses 3 km in seconds, a sonde in about 10 minutes.

## Sources (all read 2026-12-11; data cached under refs/ only, never committed)

1. NOAA NCEI, IGRA 2.2: station files, station list, `igra2-data-format.txt`, `igra2-readme.txt`.
   <https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/>
2. NSF NCAR GDEX d633000, ERA5 Reanalysis, DOI 10.5065/BH6N-5N20, CC BY 4.0. <https://gdex.ucar.edu/datasets/d633000/>
3. WMO WDQMS, six-hourly upper-air availability by center (55 downloads through its API). <https://wdqms.wmo.int/>
4. Nationwide Eclipse Ballooning Project radiosondes, Dryad, version 8. <https://doi.org/10.5061/dryad.v15dv426j>
5. SEACIONS ozonesondes, 2013, NASA Langley. <https://www-air.larc.nasa.gov/cgi-bin/ArcView/seac4rs?SONDES=1>
6. NOAA GML, Idabel ozonesondes. <https://gml.noaa.gov/aftp/data/ozwv/Ozonesonde/5_Collaborative_Sites/>
7. GRAINEX 2018 radiosonde readme, dataset 561.001, PDF pp. 4–5, 8. <https://data.eol.ucar.edu/dataset/561.001>
8. M2HATS 2023 radiosonde data report, dataset 636.003, PDF p. 7. <https://data.eol.ucar.edu/dataset/636.003>
9. NOAA PSL, 915 MHz profiler hourly winds, `ftp://ftp1.psl.noaa.gov/psd2/data/realtime/Radar915/WwWind/`; terms:
   <https://psl.noaa.gov/data/obs/download/DownloadUsage.html>; file format: <https://doi.org/10.26023/VVZR-81T0-AJ10>
10. NCEP log: <https://emc.ncep.noaa.gov/emc/pages/infrastructure/obs-data/Non-satellite_Historical_Documentation.php>
11. NOAA NCEI Integrated Surface Database, three airport stations. <https://noaa-global-hourly-pds.s3.amazonaws.com/>
12. ECMWF, ERA5 data documentation, Table 15. <https://confluence.ecmwf.int/display/CKB/ERA5%3A+data+documentation>
13. F. Bouttier (2001), The use of profiler data at ECMWF, ECMWF Technical Memorandum 331, pp. 2, 4, 10.
    <https://www.ecmwf.int/sites/default/files/elibrary/2001/8342-use-profiler-data-ecmwf.pdf>
14. NOAA MADIS, Cooperative Agency Profilers. <https://madis-data.ncep.noaa.gov/cap/>
15. W. M. Angevine et al. (1998), J. Atmos. Oceanic Technol. 15:818, pp. 820–821.
    <https://journals.ametsoc.org/view/journals/atot/15/3/1520-0426_1998_015_0818_wparmc_2_0_co_2.pdf>
16. M. C. Coniglio (2012), Wea. Forecasting 27:667, pp. 670–674. <https://doi.org/10.1175/WAF-D-11-00096.1>
