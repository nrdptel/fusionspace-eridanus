# How the wind changes with height over a dry lakebed and over open desert, 9 to 16 h

**In short: a dry lakebed (playa) roughly halves the 2 m step, desert shrub doesn't, and over a desert valley the
wind 100–1,000 m up is 1.25–1.60 times the 10 m wind in every hour from 9 to 16 h.** On bare Lucerne Dry Lake a
ten-level cup mast gives U(2)/U(10) = 0.90–0.92 by day (53 blocks over two windy March days), against 0.78–0.84 over
grass; theory over measured playa roughness gives 0.86–0.94 with daytime heating. Five flat desert-shrub mesonet
sites in West Texas and New Mexico give 0.774 (54,521 blocks), the same as the network's grass sites (0.779). A radar
profiler of Dugway Proving Ground in a Utah desert valley, over an airfield's 10 m wind 3.9 km away (724 hours,
April–September 2019–2025), puts a dual-deploy drift at 1.43 times a 10 m reading's at 9 h and 1.26–1.52 later:
inside the grass sites' 1.28–1.58 from 12 h, below their 1.65–1.89 at 9 h. So a 2 m reading flown at every height
lands about 48% short at 9 h and 39–48% from 10 to 16 h on desert shrub, about as on grass, and 15–49% on a clay
playa. **How far to trust it:** shrub and valley are large samples; the playa's step is two windy days at one site,
and its figures aloft are theory, sign untested. It sizes the one-height wind warning of
[#1251](https://github.com/nrdptel/fusionspace-eridanus/issues/1251).

Builds on [launch-hour-wind-profiles-by-hour](launch-hour-wind-profiles-by-hour.md) (the parent: airports and
observatories) and [launch-field-2m-step-second-tower](launch-field-2m-step-second-tower.md) (the grass note), and
repeats their methods. Ratios are U(z)/U(10), the mean wind z above the ground over the 10 m wind, per block or hour:
medians, 10th–90th percentiles in parentheses; hours are local daylight time, named by their start. R is a canopy's
drift on the parent's dual-deploy descent over a 10 m reading's flown at every height, so a reading r = U(2)/U(10)
lands 1 − r/R short. A *playa* is a dry lakebed; z0, the roughness length, is where a neutral log profile reaches
zero. Every figure with no citation is **Inference**.

## 1. The 2 m step over a playa: Lucerne Dry Lake

- **The mast** [1]: a 1987 NASA roughness study put ten calibrated three-cup anemometers on a 15 m mast over the bare
  playa of Lucerne Dry Lake in the Mojave, at 0.24, 0.65, 1.0, 1.45, 2.17, 3.18, 4.72, 6.94, 10.25 and 15.15 m (p. 25;
  each cup's wind-tunnel line, Fig. 3a–j, pp. 6–10). Counts were logged by hand, mostly every 15 minutes.
- **Data used**: the bare-playa blocks of March 13 and 14 (Table 2, pp. 26–27). The report names no time zone; this
  note reads Pacific standard time (daylight time began April 5, 1987) and adds 1 h, so solar noon falls near 12:57.
  Read unshifted, the medians move by 0.001 and each hour's value by one hour. Of 79 intervals, 70 pass a check that
  no cup reads over 8% above the one above it; 53 fall in 9–16 h. U(10) was 8.3–10.7 m/s: no light-wind day. Its two
  near-neutral May 8 evening blocks fit z0 = 1.5 and 2.5×10⁻⁴ m, against the report's 1.40–1.43×10⁻⁴ m (Table 6, p. 50).

| Lucerne, 9–16 h, 53 blocks | Median (10th–90th) |
|---|---|
| U(2)/U(10) from a log fit through 0.65–15.15 m in each block | 0.898 (0.888–0.911) |
| U(2)/U(10) from the cups, interpolated in ln z | 0.924 (0.905–0.937) |
| The cups by hour, 9 to 16 h | 0.91, 0.92, 0.93, 0.93, 0.93, 0.93, 0.92, 0.91 |

- **Which figure.** Against each block's log fit the 2.17 m cup reads 1.9% high and the 10.25 m cup 1.3% low, so the
  cups' ratio sits about 0.03 above the profile's: the fit (0.90) averages that out, the cups (0.92) bound it.
- **Against grass** (0.81 at Falkenberg, 0.78 on West Texas grass, 0.84 at NREL's M2): a 2 m reading on this playa is
  8–10% low, against 16–22% over grass, so the playa roughly halves the step.

## 2. Roughness, and what theory adds

| Surface | z0 (m) | Source |
|---|---|---|
| Lucerne Dry Lake, bare playa, one near-neutral profile | 1.4×10⁻⁴ | [1, Table 6, p. 50] |
| Dugway playa (MATERHORN's playa tower), 2012–2013 | 6×10⁻⁴ | [4, site table] |
| Confidence Mill Playa, Death Valley, by wind sector | 1.8–6.3×10⁻⁴ | [2, Table 2, p. 195] |
| Ten Southwest playa patches: smooth; rough, polygonal crusts | 2×10⁻⁶ to 2.6×10⁻⁴; 0.0046–0.023 | [3, Table 1] |
| WMO's class for mud flats with no vegetation | 0.005 | [5, p. 221] |
| Sonoran creosote–bursage shrub; Dugway sagebrush | 0.15; 0.24 | [6, p. 1]; [4] |

- The three measured playas are 50–200 times smoother than grass (0.03 m); a rough, polygonal crust is as rough as
  mud flats or rougher. Each of [3]'s patches is at least 30 m across, so its z0 is local [3, p. 393].
- **Monin–Obukhov theory** (the grass note's stability functions, κ = 0.4, no displacement) gives U(2)/U(10):

| z0 (m) | Neutral | L = −50 m | L = −10 m | L = −2 m |
|---|---|---|---|---|
| 1.5×10⁻⁴ (Lucerne) | 0.855 | 0.879 | 0.904 | 0.927 |
| 6×10⁻⁴ (Dugway playa) | 0.834 | 0.861 | 0.889 | 0.914 |
| 0.03 (grass) | 0.723 | 0.760 | 0.797 | 0.827 |

- **Sign and size.** Smoothness alone adds 0.11–0.13 over grass; daytime heating adds 0.02–0.09 over a playa (0.01–0.09
  over grass), since a smooth surface's small friction velocity shortens the Obukhov length L for the same heat. At 3–8
  m/s and 50–300 W/m², L is −0.4 to −63 m over playa (−5 to −278 m over grass) and U(2)/U(10) 0.86 (8 m/s, 50 W/m²,
  Dugway's z0) to 0.94 (3 m/s, 300 W/m², Lucerne's). Lucerne's 0.90 needs L ≈ −15 m; hot, light-wind days read higher.

## 3. The 2 m step over desert shrub: five West Texas Mesonet sites

- **Sites** [7–9]: of 17 West Texas Mesonet (WTM) stations probed in far West Texas and southeast New Mexico, the five
  kept (Coyanosa, Van Horn, Orla, Marfa and Jal, New Mexico) are shrub/scrub at 22–24 of 25 points within 1 km in NLCD
  2021, with 12–27 m of relief within 1 km (three of the grass note's sites: 17–22 m). Of the rest, ten are cropland
  (2), developed (2) or hilly (6); Carlsbad Caverns and Comstock (a fifth of its points open water) were also left out.
- **Data** [9]: April–September 2022–2024 (2024–2025 at Orla, Marfa, Jal), 15-minute blocks, the grass note's reader
  and filters (9:00–17:00, U(10) 2 m/s or more; Jal on mountain time). Likely a cup at 2 m and a propeller at 10 m on
  both columns read the ratio 0 to 0.05 high, a bias that cancels between them, not against Lucerne or Dugway.

| | Desert shrub, 5 sites | WTM grass, 7 sites (the grass note's run; it prints 9, 13, 16 h) |
|---|---|---|
| All daytime blocks | 0.774 (0.683–0.874), 54,521 | 0.779 (0.667–0.881), 111,200 |
| 9 / 10 / 11 / 12 h | 0.745 / 0.763 / 0.777 / 0.785 | 0.753 / 0.766 / 0.775 / 0.783 |
| 13 / 14 / 15 / 16 h | 0.787 / 0.785 / 0.779 / 0.770 | 0.788 / 0.789 / 0.788 / 0.785 |
| Strong sun (EPA class A) / overcast | 0.833 / 0.741 | 0.815 / 0.761 |
| By site; z0 from near-neutral blocks | 0.768–0.784; 0.017 m | 0.76–0.82; 0.013 m |

- Shrub reads like grass. Its near-neutral step implies z0 = 0.017 m, far below the published 0.15–0.24 m for denser
  shrub; why is unbounded (low, sparse shrub; a mowed station plot; 2 m over 1 m shrubs is below where Monin–Obukhov
  theory holds). The six hilly sites read 0.745–0.883: terrain moves the ratio by up to 0.1, more than the surface.

## 4. The wind aloft over a desert valley: Dugway's profilers

- **Source** [10–14]: five radar wind profilers of the U.S. Army's Dugway Proving Ground, Utah, beside the Great Salt
  Lake Desert, are in NOAA's MADIS archive ("available without restriction" [11]). Its other desert profilers were not
  paired here; Libby Army Airfield, 4.4 km from one in Arizona's San Pedro valley, is a candidate.
- **Method:** the parent's, April–September 2019–2025, U(10) 3 m/s or more, from Michael Army Airfield's reports
  (usually two an hour) [14]. Four site-years whose low gates read a near-calm 300 m in 38–67% of hours (0–1% at the
  table's site) are dropped. The table is the valley-floor profiler 3.9 km from the airfield, the one whose position
  is sure: 41–124 hours a cell (32–108 for R). 9:30 there is about 8:00 by the sun.

| Hour | U(100)/U(10) | U(300)/U(10) | U(1,000)/U(10) | R |
|---|---|---|---|---|
| 9 h | 1.35 (0.82–1.97) | 1.54 (1.10–2.36) | 1.40 (0.79–2.93) | 1.43 (1.05–2.53) |
| 10 h | 1.28 (0.86–1.67) | 1.36 (0.90–1.85) | 1.30 (0.62–2.13) | 1.26 (0.90–1.70) |
| 11 h | 1.33 (0.83–1.78) | 1.40 (0.91–1.91) | 1.25 (0.69–2.22) | 1.34 (0.90–1.85) |
| 12 h | 1.36 (1.07–1.81) | 1.45 (1.07–1.94) | 1.43 (0.75–2.32) | 1.42 (0.97–1.93) |
| 13 h | 1.48 (1.13–1.92) | 1.56 (1.20–2.22) | 1.46 (0.88–2.27) | 1.49 (1.12–1.98) |
| 14 h | 1.46 (1.04–1.95) | 1.60 (1.13–2.12) | 1.58 (0.89–2.22) | 1.52 (1.05–2.06) |
| 15 h | 1.46 (1.06–1.89) | 1.54 (1.13–2.12) | 1.59 (0.86–2.34) | 1.49 (1.06–2.05) |
| 16 h | 1.43 (0.87–1.94) | 1.53 (1.04–2.14) | 1.49 (0.75–2.33) | 1.41 (0.95–2.07) |

- **Against the grass sites:** from 12 h the valley lies inside the parent's band (300–1,000 m at 1.25–1.75, R
  1.28–1.58). At 9 h it lies below at 1,000 m (1.40 against 1.87–2.36) and in R (1.43 against 1.65–1.89), though at
  300 m (1.54) it is inside the parent's 1.53–1.71: the morning excess aloft is weaker, as a fast-growing mixed layer.
- **Flat above 200 m:** U(1,000)/U(200) is 0.97–1.05 at this profiler in three hour groups, against 1.09–1.23 on the
  parent's Plains and 1.47–2.14 in Mississippi, as mixed-layer similarity says [16, pp. 700–704].
- **Between sites:** all four screened profilers (3,692 hours) give R 1.46 at 9 h and 1.37–1.49 later. A second
  valley id reads 1.27–1.55, but MADIS gives it the playa-margin profiler's coordinates in every year, and NOAA lists
  it at its valley site only from April 2021, after most of its kept hours. The playa margin 20 km west reads highest
  (1.53–1.63), a bench 143 m up lowest (1.18–1.39 from 10 h): a spread larger than any one site's hour signal.
- **Light wind and sky:** a 2 m/s cut in place of 3 m/s raises R by 0.05–0.26 (the parent's 300–1,000 m medians moved
  0.06 or less in three of four groups). Clear hours give R 1.44 against 1.43 for all; overcast hours are too few.

## 5. The wind aloft over a playa: theory only

- **No open pairing yet.** MATERHORN's playa tower, sondes and lidars (2012–2013 [15]) need a user agreement [17];
  Dugway's tower network, wind at 2 and 10 m, is open for October–November 2017 [18], but only through an order.
- **Theory bracket:** a Monin–Obukhov profile up to a blending height of 100–400 m, uniform above [16], with the same
  L over both surfaces, puts every ratio 100–1,000 m up over a playa (z0 = 6×10⁻⁴ to 10⁻³ m) at 0.84–0.94 of grass's.
  On the parent's figures, 300–1,000 m becomes 1.29–2.22 at 9 h and 1.05–1.65 from 12 to 16 h; R becomes 1.39–1.78 at
  9 h, 1.26–1.66 at 10–11 h and 1.08–1.49 from 12 to 16 h (only 1.9 s of the 119 s descent is below 10 m).
- **Sign untested.** A shorter L over the smooth surface (§2) flattens its profile and lowers the factor further; a
  cooler, brighter playa with less heat flux raises it. The one check fails: theory puts shrub 12–22% above grass
  aloft, yet Dugway's profilers read 0.94–1.06 of the Plains' U(300)/U(10) by hour and 0.73–1.00 of their U(1,000).
- **A puzzle:** the one profiler on the open playa, 44 km west beyond Granite Mountain, reads 0.66 (0.26–1.27) of the
  table's profiler at 100 m, 0.73 at 300 m and 0.89 at 1,000 m in the same hour (306–341 pairs). Less drag predicts
  the opposite; thermal flows off a cooler playa would fit. No hourly 10 m wind lies within 44 km of it.

## 6. What a 2 m reading does, by surface and hour

| Field | r | R at 9 h | Short at 9 h | R, 12–16 h | Short, 12–16 h |
|---|---|---|---|---|---|
| Grass (the parent's four site groups) | 0.77–0.84 | 1.65–1.89 | 49–59% | 1.28–1.58 | 34–51% |
| Desert shrub (WTM r, Dugway valley R) | 0.75–0.79 | 1.43 | 48% | 1.41–1.52 | 45–48% |
| Clay playa (Lucerne r, theory R) | 0.90–0.92 | 1.39–1.78 | 34–49% | 1.08–1.49 | 15–40% |

- **Desert shrub** lands about as short as grass: by hour 48, 39, 42, 45, 47, 48, 48 and 45% from 9 to 16 h, each
  hour's shrub r over the valley's R (networks 1,300 km apart). **Clay playa** is less short, about equally through
  its smaller 2 m step and the theory's lower R: 15–40% at midday. A rough, polygonal crust sits with grass.
- **Single hours spread widely:** at r = 0.86 one hour's shortfall at the valley profiler runs 4–66% (10th–90th by
  hour); fewer than a tenth of the hours in each hour overstate the drift.

## What this suggests

- **#1251's warning holds on desert fields:** the parent's about 35–50% short covers desert shrub (39–48%); a clay
  playa's midday 15–40% is lower, and quoting it for a shrub field is the flattering error.
- **M2.13's landing band from a flier's own reading:** on a clay playa a 2 m reading scales to 10 m by about 1.10
  (1/0.91), not grass's 1.25, which there reads the 10 m wind about 14% high. On shrub the grass factor holds.
- **Two bounded measurements would settle the playa:** Dugway's 2017 tower network [18] (2 m and 10 m for eight weeks,
  its area reaching the playa) and MATERHORN's playa tower and sondes [17] (2 m, 10 m and aloft on one playa).

## Open questions

- **The playa's own R.** No open record pairs a playa's 10 m wind with the wind aloft; MATERHORN's tower data and
  its playa sondes (doi:10.5065/D6C53J9V) need a signed user agreement and an order [17].
- **Why Dugway's playa profiler reads weaker aloft** (0.66–0.89 of the valley), where the second valley id stood in
  2019–2020, and how the airfield's anemometer is exposed. **Why desert shrub reads like grass** (§3).
- **A light-wind summer playa day:** theory puts its U(2)/U(10) at 0.90–0.94; no mast has measured one.
- Not reached: the Jornada range's wind-profile archive (its host did not resolve on 2026-12-13); NEON's and
  AmeriFlux's desert towers need a login; Desert Rock's SURFRAD station has one wind monitor, on its 10 m tower [19].

## Sources (all read 2026-12-13; copies kept in refs/ only, never committed)

1. R. Sullivan and R. Greeley (1992), NASA CR-4422 (public use permitted), pp. 6–10, 25–27, 50,
   https://ntrs.nasa.gov/api/citations/19920010112/downloads/19920010112.pdf.
2. R. Greeley et al. (1991), *Reports of Planetary Geology and Geophysics Program 1990*, pp. 195–197,
   https://ntrs.nasa.gov/api/citations/19920001583/downloads/19920001583.pdf.
3. J. D. Pelletier and J. P. Field (2016), Earth Surf. Dynam. 4:391–405, doi:10.5194/esurf-4-391-2016 (CC BY 3.0).
4. S. W. Hoch et al. (2014), MATERHORN surface energy balance, AMS poster, site table,
   https://www.inscc.utah.edu/~hoch/MURI/AMS_MTNMET_2014/EnergyBalance_poster_MTNMET2014.pdf.
5. WMO (2023), *Guide to Instruments and Methods of Observation*, WMO-No. 8, Vol. I, ch. 5 annex, p. 221.
6. Claassen and Riggs (1993), USGS WRI 92-4065, pp. 1, 13–14, https://pubs.usgs.gov/wri/1992/4065/report.pdf.
7. MRLC, NLCD 2021 land cover (public domain), https://www.mrlc.gov/geoserver/mrlc_display/wms.
8. OpenTopoData, SRTM 30 m elevations, https://api.opentopodata.org/v1/srtm30m.
9. Texas Water Development Board, TexMesonet historical data (no license stated; aggregates only),
   https://midgewater.twdb.texas.gov/texMesonet_web/texmesonet_historical.html; station metadata as in the grass note.
10. NOAA MADIS public archive, LDAD profiler netCDF files, https://madis-data.ncep.noaa.gov/madisPublic1/data/archive/.
11. MADIS dataset restrictions, https://madis.ncep.noaa.gov/madis_restrictions.shtml (Multi-Agency Profiler).
12. NOAA PSL site pages, https://psl.noaa.gov/data/obs/sites/view_site_details.php?siteID=dgw (and cfd, fpd, hgd).
13. MADIS CAP profiler list, https://madis-data.ncep.noaa.gov/cap/profiler.jsp (site names).
14. NOAA NCEI Integrated Surface Database, station 74003024103 (KDPG), https://noaa-global-hourly-pds.s3.amazonaws.com/.
15. H. J. S. Fernando et al. (2015), Bull. Amer. Meteor. Soc. 96:1945–1968, doi:10.1175/BAMS-D-13-00131.1.
16. R. Stull (2017), *Practical Meteorology*, ch. 18 (CC BY-NC-SA 4.0, cited only), pp. 700, 703–704,
    https://www.eoas.ubc.ca/books/Practical_Meteorology/prmet102/Ch18-abl-v102.pdf.
17. J. Pace, E. Pardyjak and H. Fernando (2017), MATERHORN-X Tower Data, NCAR EOL, doi:10.5065/D67W69X5 (agreement).
18. Dugway Proving Ground (2018), SAMS Data (IDEAL), NCAR EOL, doi:10.26023/WP7Y-JQBX-3V0J; readme (UCAR terms).
19. NOAA GML, SURFRAD Desert Rock station page, https://gml.noaa.gov/grad/surfrad/desrock.html.
