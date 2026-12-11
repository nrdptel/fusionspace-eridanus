# How the wind aloft compares with the 10 m wind hour by hour, 9 to 16 h, clear against overcast

**In short: at seven open-land sites in four groups the wind 300–1,000 m up is 1.5–2.4 times the 10 m wind at 9 h and
1.25–1.75 times it from 12 to 16 h, and for the same 10 m wind a canopy drifts 1.2–1.35 times as far under overcast as
under clear sky.** Hourly profiles from five NOAA 915 MHz profilers beside small airports (three on the northern Plains,
two in Mississippi; 7,857 profiles) and from Doppler lidars at Cabauw in the Netherlands and Lindenberg in Germany
(2,346 and 2,271 hours), all April–September with 3 m/s or more at 10 m, agree on the shape: the ratio is highest at
9 h, falls to about 12 h and is level to 16 h. On the earlier note's dual-deploy descent the drift is 1.65–1.89 times
a 10 m reading's at 9 h and 1.28–1.58 times from 12 to 16 h. So a wind read at 2 m and flown at every height puts the
landing 49–59% short at 9 h and 34–51% short from 12 to 16 h: 41–48% on the Plains and at Cabauw, where the earlier
note's soundings gave 35–41%. By hour group it is 51–64% short under overcast, against 38–49% under clear sky from 11 h.
**How far to trust it:** the hour shape and the cloud step's sign repeat in every group, and a second script recounted
the Plains' and Cabauw's medians from the raw files to within 0.01. The level is weaker: it moves with each site's
roughness and its 10 m sensor's exposure, Mississippi's lowest gates look low, US overcast rows are thin, and at midday
the Plains profilers sit 7–22% above the earlier note's Lamont soundings for a reason not found. It sizes the one-height
wind warning of [#1251](https://github.com/nrdptel/fusionspace-eridanus/issues/1251) by hour and sky.

Builds on [launch-field-wind-shear](launch-field-wind-shear.md) (the parent: soundings and the descent method) and
[launch-field-2m-step-second-tower](launch-field-2m-step-second-tower.md) (the sibling: the 2 m step). Ratios are
per-profile U(z)/U(10), the hourly mean wind z above the ground over the 10 m wind: medians, with 10th–90th percentiles
in parentheses. Hours are local daylight time, named by their start; 9:30 is about 8:00 by the sun on the Plains and
at Cabauw and about 8:30 in Mississippi and at Lindenberg. R is a canopy's drift over the drift a 10 m reading flown
at every height gives. Every figure with no citation is **Inference**, computed here.

## 1. Sites and method

- **Profilers** [1–3]: NOAA PSL 915 MHz radars beside small airports, an hourly consensus wind over about 54 minutes
  [3, p. 2]. Northern Plains: Ainsworth NE, Mobridge SD and St. James MN, 2011–2012, 3,998 kept profiles, the airport
  0.3–2.0 km off. Mississippi: Greenwood and Starkville, 2022–2025, 3,859 kept, 0–0.4 km off. The first gate is at 138 m
  (121 or 132 m at St. James). Only gates flagged valid are used, and other heights are interpolated between valid gates
  within 125 m on each side; the Plains' U(100) is a log-height interpolation from 10 m to the first gate.
- **10 m wind and sky in the US** [4, 5]: the mean of the airport's reports from 10 minutes before the consensus to 7
  after it (2–4 an hour; an ASOS report is a 2-minute mean, parent §1). Clear: every report gives CLR or FEW.
  Overcast: every one gives OVC or an obscured sky. The sites' pyranometers agree with that split (§3).
- **Cabauw** [6–8]: KNMI's mast on open pasture (roughness 0.03 m locally, 0.15 m at the mesoscale [6, pp. 5–6]), cups
  at 10–200 m and, above them, the vector mean of a Windcube 200S lidar's scans; 14 months of 2021–2025, 2,346 kept
  hours. Over 2,215 hours the lidar at 200 m reads 1.00 (0.92–1.09) of the 200 m cup.
- **Lindenberg** [9, 10]: DWD's observatory lidar over the station's 10.4 m sonic, 2024–2026, 2,271 kept hours. In
  2021 that sensor read 0.85 (0.63–1.04; 690 hours) of the 10 m cup on the open Falkenberg field about 5 km away [11],
  and it was changed in June 2022: read Lindenberg for the hour shape and the cloud step, not the level.
- **Sky in Europe:** the hour's global radiation over a clear-sky value, 1,098 cos Z exp(−0.057/cos Z) W/m²
  [12, eq. 18]: clear at 0.9 or more (a third of kept hours), overcast under 0.4 (a fifth).
- **Drift:** the parent's §4 method. A dual deploy from 1,600 m (drogue 16 m/s to 150 m, main 5.3 m/s at sea level, both
  scaled with air density), levels bridged linearly, U(5)/U(10) = 0.93, the wind held above the top level. A profiler's
  profile needs valid winds at its first gate, 300, 500, 1,000 and 1,500 m; a lidar's, at 300, 500 and 1,000 m. "Short"
  is 1 − 0.84/R to 1 − 0.77/R, the two ends of the 2 m step; the sibling's 0.78–0.81 lies between them.

## 2. By the hour, all skies

Medians of U(300)/U(10) and U(1,000)/U(10), with 10th–90th percentiles for the Plains and Cabauw:

| Hour | Plains 300 m | Plains 1,000 m | Cabauw 300 m | Cabauw 1,000 m | Miss. 300 m | 1,000 m | Lind. 300 m | 1,000 m |
|---|---|---|---|---|---|---|---|---|
| 9 h | 1.71 (1.25–2.55) | 1.87 (0.84–2.88) | 1.70 (1.28–2.38) | 1.96 (1.28–2.82) | 1.53 | 2.24 | 1.65 | 2.36 |
| 10 h | 1.51 (1.14–2.06) | 1.80 (0.78–2.84) | 1.48 (1.23–2.03) | 1.80 (1.27–2.68) | 1.27 | 2.15 | 1.52 | 2.08 |
| 11 h | 1.45 (1.10–1.87) | 1.68 (0.89–2.64) | 1.41 (1.19–1.84) | 1.65 (1.22–2.55) | 1.24 | 1.93 | 1.48 | 1.84 |
| 12 h | 1.44 (1.06–1.81) | 1.59 (0.99–2.31) | 1.40 (1.19–1.73) | 1.60 (1.17–2.20) | 1.25 | 1.64 | 1.46 | 1.70 |
| 13 h | 1.43 (1.02–1.87) | 1.52 (1.01–2.18) | 1.37 (1.19–1.74) | 1.53 (1.13–2.14) | 1.25 | 1.50 | 1.48 | 1.67 |
| 14 h | 1.43 (1.01–1.84) | 1.51 (0.98–2.10) | 1.38 (1.22–1.73) | 1.48 (1.03–2.06) | 1.26 | 1.50 | 1.53 | 1.73 |
| 15 h | 1.44 (1.06–1.88) | 1.53 (1.01–2.14) | 1.39 (1.19–1.74) | 1.47 (1.02–2.11) | 1.26 | 1.48 | 1.52 | 1.72 |
| 16 h | 1.50 (1.08–1.97) | 1.54 (0.96–2.14) | 1.42 (1.20–1.70) | 1.48 (0.94–2.20) | 1.34 | 1.54 | 1.55 | 1.73 |

- **100 m,** 9 to 16 h in order: 1.33, 1.26, 1.27, 1.23, 1.27, 1.25, 1.27, 1.29 on the Plains (interpolated) and 1.37,
  1.30, 1.27, 1.28, 1.28, 1.30, 1.30, 1.33 at Cabauw (between mast cups); the other two have no usable level there.
- **Counts and spread.** A 300 m cell holds 233–521 profiles or hours, and 1,000 m is reached in 72–97% of them. At
  300 m Mississippi's 10th–90th range is 1.06–2.40 at 9 h and 0.87–2.03 after it; Lindenberg's, 1.26–2.69 and 1.21–2.29.
- **Shape.** In every group 9 h is highest. U(300)/U(10) falls by 0.2–0.3 to 11 or 12 h and then holds within 0.1; the
  1,000 m ratio keeps falling to 13–15 h. That fits a mixed layer 0.4–0.5 km deep at 9:30 and 1.0–1.2 km at 12:30
  (Lamont; parent §3): 1,000 m joins it later than 300 m does. The 100 m ratio barely moves, so the morning's excess
  is above it; on the Plains at 9–10 h the median profile peaks at 1.91 near 700 m.
- **1,500 m and the cut.** At 1,500 m the ratio falls from 1.72 at 9 h to 1.53 at 16 h on the Plains, 2.11 to 1.58 at
  Cabauw, 2.40 to 1.59 in Mississippi and 2.42 to 1.95 at Lindenberg. A 2 m/s cut in place of 3 m/s moves the
  100–1,000 m medians by 0.06 or less in three groups and by up to 0.12 in Mississippi.
- **Against the parent's soundings.** Lamont's 12:30 row has 1.24 at 300 m and 1.38 at 1,000 m; here at 12 h
  Mississippi has 1.25 and 1.64, the Plains 1.44 and 1.59, Cabauw 1.40 and 1.60. By site at 12–14 h the Plains' 300 m
  ratios are 1.33, 1.47 and 1.51, 7–22% above Lamont's. Its 9:30 row (1.44 and 1.84) is a little under this note's.
- **One reading in the denominator.** A sounding's ratio has a single surface reading under it. Doing the same to the
  Plains profiles (the one report nearest the hour's middle) lowers their medians by 0.03–0.05 at 12–14 h and by
  0.10–0.11 at 9 h. That is about 0.04 of the 0.20 between the Plains and Lamont at 300 m; the rest is unexplained.

## 3. Clear against overcast

Medians, clear / overcast. Each row has 69–112 clear and 48–61 overcast hours at Cabauw, and 277–312 clear and 38–65
overcast profiles on the Plains (12–27 overcast ones for R):

| Hour | Cabauw U(300) | Cabauw U(1,000) | Cabauw R | Plains U(300) | Plains U(1,000) | Plains R |
|---|---|---|---|---|---|---|
| 9 h | 1.50 / 1.94 | 1.85 / 2.34 | 1.70 / 2.07 | 1.74 / 1.68 | 1.84 / 1.84 | 1.65 / 1.76 |
| 10 h | 1.40 / 1.77 | 1.72 / 2.25 | 1.54 / 1.95 | 1.50 / 1.62 | 1.79 / 1.97 | 1.56 / 1.74 |
| 11 h | 1.30 / 1.66 | 1.53 / 2.11 | 1.43 / 1.83 | 1.43 / 1.56 | 1.70 / 1.81 | 1.49 / 1.72 |
| 12 h | 1.31 / 1.60 | 1.45 / 1.94 | 1.39 / 1.66 | 1.41 / 1.55 | 1.55 / 1.75 | 1.41 / 1.68 |
| 13 h | 1.32 / 1.64 | 1.42 / 1.87 | 1.35 / 1.70 | 1.39 / 1.48 | 1.47 / 1.78 | 1.36 / 1.65 |
| 14 h | 1.33 / 1.65 | 1.40 / 1.92 | 1.37 / 1.73 | 1.42 / 1.51 | 1.48 / 1.74 | 1.38 / 1.69 |
| 15 h | 1.34 / 1.65 | 1.38 / 1.89 | 1.35 / 1.69 | 1.42 / 1.57 | 1.50 / 1.90 | 1.40 / 1.74 |
| 16 h | 1.35 / 1.65 | 1.35 / 2.00 | 1.33 / 1.75 | 1.48 / 1.53 | 1.47 / 1.87 | 1.40 / 1.80 |

- **Sign.** Overcast is higher in every Cabauw and Lindenberg cell, at 100 m too (Cabauw 1.36–1.46 against
  1.21–1.32), and in 30 of the US groups' 32 cells at 300 and 1,000 m (not the Plains at 9 h): under thick cloud the
  ground heats little and less of the wind aloft is mixed down. Koning's nine years at Cabauw order the day's shear
  alike: least under shallow cumulus, then clear sky, most under non-convective cloud, where "mixing is almost
  absent" [13, §2.5, pp. 27–28].
- **Size.** Overcast R is 1.21–1.28 times clear R at both lidar sites in each hour group (9–10, 11–13, 14–16 h): 1.98,
  1.71 and 1.73 against 1.64, 1.39 and 1.35 at Cabauw; 2.15, 1.89 and 1.87 against 1.78, 1.51 and 1.47 at Lindenberg.
  Over 9–16 h it is 1.72 against 1.42 on the Plains and 1.83 against 1.36 in Mississippi (179 and 92 overcast profiles).
- **A 2 m reading,** by those groups, is 58–64% short at 9–10 h and 51–59% from 11 h under overcast at the lidar
  sites (51–58% over 9–16 h in the US); under clear sky, 49–57% and 38–49% (38–46% over 9–16 h in the US).
- **Lidar reach.** R needs a 1,000 m level, which 57–78% of Cabauw's overcast hours have by hour. Within the overcast
  class those hours and the rest have the same U(300)/U(10), 1.68 over 9–16 h, so that selection shows no sign. Across
  all skies the hours without it run higher at 10–16 h (1.51–1.62 against 1.35–1.47), so the all-sky R leans low.
- **A second split in the US.** The sites' pyranometers put the median clear-sky index at 0.92–1.01 in the airports'
  clear hours and 0.15–0.31 in their overcast ones (0.42 at Oakdale). Split by that index instead (0.8 or more against
  0.3 or less), U(300)/U(10) is 1.38–1.47 against 1.63–1.70 on the Plains in 2012 and 1.22–1.41 against 1.70–1.95 at the
  three southern sites, Oakdale (§4) included, in 2023.

## 4. What it does to a 2 m reading, hour by hour

R, its 10th–90th percentiles, and how far short a 2 m reading's drift falls at the median R (113–330 profiles a cell):

| Hour | Plains | Mississippi | Cabauw | Lindenberg |
|---|---|---|---|---|
| 9 h | 1.65 (1.04–2.19), 49–53% | 1.82 (1.26–2.53), 54–58% | 1.77 (1.34–2.37), 52–56% | 1.89 (1.47–2.74), 56–59% |
| 10 h | 1.62 (1.00–2.33), 48–52% | 1.60 (1.15–2.50), 48–52% | 1.62 (1.25–2.16), 48–52% | 1.77 (1.39–2.51), 53–57% |
| 11 h | 1.50 (1.05–2.08), 44–49% | 1.51 (1.06–2.34), 44–49% | 1.52 (1.19–1.99), 45–50% | 1.60 (1.31–2.23), 48–52% |
| 12 h | 1.45 (1.08–1.90), 42–47% | 1.39 (1.04–2.07), 40–45% | 1.48 (1.19–1.88), 43–48% | 1.56 (1.28–2.14), 46–51% |
| 13 h | 1.42 (1.06–1.90), 41–46% | 1.31 (0.96–1.92), 36–41% | 1.43 (1.17–1.81), 41–46% | 1.52 (1.27–2.18), 45–49% |
| 14 h | 1.42 (1.04–1.81), 41–46% | 1.30 (0.95–1.90), 36–41% | 1.42 (1.18–1.79), 41–46% | 1.55 (1.27–2.27), 46–50% |
| 15 h | 1.44 (1.03–1.84), 42–47% | 1.28 (0.94–1.96), 34–40% | 1.41 (1.15–1.83), 41–45% | 1.58 (1.29–2.17), 47–51% |
| 16 h | 1.44 (1.03–1.84), 42–47% | 1.33 (0.91–2.06), 37–42% | 1.43 (1.09–1.83), 41–46% | 1.58 (1.29–2.22), 47–51% |
| 9–16 h | 1.46 (1.05–1.96), 43–47% | 1.38 (0.98–2.13), 39–44% | 1.49 (1.18–1.98), 43–48% | 1.61 (1.30–2.31), 48–52% |

- **The morning row holds.** The parent's 34 Lamont soundings at 9:30 gave R 1.60, 48–52% short; here 9 h gives
  1.65–1.89, 49–59% short. From 12 to 16 h each group's R stays in a band 0.11 wide or less.
- **Midday is higher than the soundings said, least so in Mississippi.** The parent's 12:30 row had 1.31, 36–41%
  short. At 12 h Mississippi's 1.39 is 6% above it, and the Plains' 1.45 and Cabauw's 1.48 are 11% and 13% above. From
  13 h Mississippi's 1.28–1.33 matches the parent's 1.28–1.31 (its 12:30 and 16–18 h rows).
- **Why the level differs.** Cabauw is rougher than the parent's tower site (its exponent from 10 to 80 m is 0.11–0.14
  by hour against 0.08–0.11, parent §2), which holds its 10 m wind down; Lindenberg's sonic reads low (§1). The Plains'
  excess over Lamont could be airport exposure, the 2011–2012 seasons, a profiler bias or Lamont's surface wind; only
  the single-reading part is bounded (§2).
- **Single hours.** Over 9–16 h one profile's short-by spans 20–57% on the Plains and 14–61% in Mississippi (10th–90th,
  at 0.84). A 2 m reading overstates the drift in 0–5% of US profiles by hour, 1.1% of Cabauw's, 0.1% of Lindenberg's.
- **Mississippi's lowest gates look low.** There U(138)/U(10) is 0.93–1.00 and U(200)/U(10) about 1.0–1.1, against
  1.26–1.37 at the first gate on the Plains; ground clutter or receiver recovery would do it (unconfirmed). Bridging
  10 m straight to 300 m raises Mississippi's R by 0.03–0.04 and lowers the Plains' by 0.02, which bounds it.
- **Kept apart.** A sixth profiler, at Oakdale in Louisiana, whose airport wind reaches 3 m/s in 16% of hours (35–77%
  elsewhere): R 1.75–3.07 by hour, as a sheltered anemometer would give (unchecked). A 2021 campaign lidar at Lindenberg
  over Falkenberg's 10 m cup [11] (153 profiles): R 1.67 at 9 h, 1.59 at 10 h, 1.43–1.49 later, Cabauw's level.

## What this suggests

1. **#1251's warning can be sized by the hour.** A wind read at 2 m and flown at every height puts the landing 49–59%
   short at 9 h, 48–57% at 10 h, 44–52% at 11 h and 34–51% from 12 to 16 h; a 10 m reading, 39–47% at 9 h and 22–37%
   from 12 to 16 h (1 − 1/R). The parent's 35–41% by day is the low end at midday; about 35–50% covers these sites.
2. **The sky moves it as much as the hour does.** Under overcast a 2 m reading is 51–64% short in every hour group
   (§3). A warning that knows the cloud cover, from a forecast or from the flier, could say "over half".
3. **A daytime profile grown from one reading** (the parent's idea) needs the hour and the sky: in §3's table
   U(300)/U(10) runs from 1.31–1.42 at 12–14 h under clear sky to 1.62–1.94 at 9–10 h under overcast.
4. **M2.13 with a flier's own reading.** Expect tracked landings beyond a constant-wind prediction by 1.3–1.6 times for
   a 10 m reading from 12 h and 1.65–1.9 times at 9 h; divide by 0.77–0.84 for a 2 m reading. One hour's R spans about
   1.0–2.3 (10th–90th, §4), so the landing band has to carry that spread, or take the hour and the sky.

## Open questions

- Why the Plains profilers sit 7–22% above Lamont's midday soundings at 300 m. ARM's own 915 MHz profiler and Doppler
  lidars at Lamont (login), over its 10 m tower, would separate the instrument from the site. Whether Mississippi's
  138 and 200 m gates read low, and by how much, PSL's pages don't say.
- Every site is an airport or an observatory at 33–52° N, none a desert or Great Basin playa, where the mixed layer
  is 2.2–3.7 km deep by late afternoon (parent §3). Land cover and the 20-minute stations' sensor heights are unchecked.
- The 2 m step itself moves with the hour (0.75 at 9 h to 0.79 by 13 h on the sibling's West Texas sites); this note
  holds it at 0.77–0.84 for every hour.
- Not read: Baas et al. (2009) on Cabauw's low-level jets (the publisher refused the download), He, Monahan and
  McFarlane (2013), Gryning et al. (2007), Wharton and Lundquist (2012). Koning's profiles [13] were not read by eye.

## Sources (all read 2026-12-10; copies kept in refs/ only, never committed)

1. NOAA PSL, hourly 915 MHz profiler winds and surface meteorology with their file headers (public domain, credit
   asked), ftp://ftp1.psl.noaa.gov/psd2/data/realtime/; sites: https://psl.noaa.gov/data/obs/sites/site.php.
2. J. M. Wilczak et al. (2015), The Wind Forecast Improvement Project (WFIP), Bull. Amer. Meteor. Soc. 96:1699–1718,
   https://repository.library.noaa.gov/view/noaa/14630, pp. 1701, 1703 (the Plains profilers, 2011–2012).
3. J. Wilczak, D. Gottas and A. White (2023), *PERiLS_2023: NOAA PSL Radar Wind Profiler, RASS, and Surface Meteorology
   Data*, v1.0, https://doi.org/10.26023/VVZR-81T0-AJ10: README pp. 1–2; PSL's wind-file format page (line 11).
4. NOAA NCEI, Integrated Surface Database, global-hourly CSV, https://noaa-global-hourly-pds.s3.amazonaws.com/ (open,
   credit NOAA); station distances from https://www.ncei.noaa.gov/pub/data/noaa/isd-history.csv.
5. NOAA NCEI, ISD format document, https://www.ncei.noaa.gov/pub/data/noaa/isd-format-document.pdf, pp. 8–9, 59, 63.
6. F. C. Bosveld (2020), *The Cabauw In-situ Observational Program 2000–Present*, KNMI TR-384,
   https://cdn.knmi.nl/knmi/pdf/bibliotheek/knmipubTR/TR384.pdf, PDF pp. 5–6 (site, roughness) and 21–22 (masts).
7. KNMI's Windcube 200S lidar at Cabauw, ACTRIS Cloudnet's `doppler-lidar-wind` product (CC BY 4.0),
   https://cloudnet.fmi.fi/api/files?site=cabauw&product=doppler-lidar-wind.
8. KNMI CESAR, `cesar_tower_meteo_lc1_t10` and `cesar_surface_radiation_lc1_t10`, v1.0 (validated, gap-filled;
   deprecated in 2025; CC BY 4.0), https://dataplatform.knmi.nl/dataset/cesar-tower-meteo-lc1-t10-v1-0.
9. ACTRIS Cloudnet, the same product for Lindenberg (CC BY 4.0), https://cloudnet.fmi.fi/api/files?site=lindenberg.
10. DWD Climate Data Center, 10-minute wind and solar radiation, station 03015, with its metadata (CC BY 4.0),
    https://opendata.dwd.de/climate_environment/CDC/observations_germany/climate/10_minutes/.
11. FESSTVaL 2021 (file headers: non-commercial use, so only medians here): C. Becker et al., Falkenberg standard
    meteorology, doi:10.25592/uhhfdm.14239; R. Leinweber et al., Doppler lidar VAD winds, doi:10.25592/uhhfdm.11394.
12. M. J. Reno, C. W. Hansen and J. S. Stein (2012), *Global Horizontal Irradiance Clear Sky Models*, SAND2012-2389,
    https://digital.library.unt.edu/ark:/67531/metadc831646/m2/1/high_res_d/1039404.pdf, eq. 18, p. 15.
13. A. M. Koning (2023), *An observational perspective of convective momentum transport*, PhD thesis, TU Delft, ch. 2
    (Koning et al. 2021, JGR Atmospheres 126, e2021JD035087), doi:10.4233/uuid:f881c04f-e8d1-4d54-86d6-99c173b650ec.
