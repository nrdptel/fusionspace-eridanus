# How much slower the wind is at 2 m than at 10 m over grass by day

**In short: by day over short grass the 2 m wind is about 0.8 of the 10 m wind, 0.78–0.81 on two new sites against
0.84 at NREL's NWTC M2, and cup overspeeding explains only 0.01–0.02 of M2's excess.** At DWD's Falkenberg field site in
Germany, identical cups give U(2)/U(10) = 0.81 (10th–90th percentile 0.76–0.86) over 4,695 daytime ten-minute blocks
of May–August 2021, 0.81–0.82 at every hour. On seven flat West Texas Mesonet (WTM) sites (111,200 fifteen-minute
blocks, April–September 2022–2024) it is 0.78 (0.67–0.88), rising from 0.75 at 9 h to 0.79 by 13 h. Both sit inside
Monin–Obukhov theory's 0.72–0.81 over 0.03 m roughness. Against a sonic beside Falkenberg's mast its 2 m cups read
within ±4%, about 0 at the central estimate; at M2, overspeeding (+0.01 to +0.02) and a cup's averaging of speed rather
than of the wind vector (+0.01, up to +0.04 in strong sun) take 0.84 to about 0.81, and the rest is the site. So by day
a 2 m reading flown at every height puts a 1–3.3 km flight's landing 37–40% short, the upper part of the earlier note's
35–41%. **How far to trust it:** both medians were recomputed from the raw files; Falkenberg is one summer at 52° N with
almost no clear-sky class A; WTM's sensors are likely a cup at 2 m and a propeller at 10 m, reading its ratio 0 to 0.05
high; no grass heights were found. It sizes [#1251](https://github.com/nrdptel/fusionspace-eridanus/issues/1251)'s
one-height wind warning and the [wind page](../physics/wind.md)'s ground reading.

Builds on §1 of [launch-field-wind-shear](launch-field-wind-shear.md), which measured M2. Ratios are per-block
U(2)/U(10), the mean wind 2 m up over the 10 m wind: medians, 10th–90th percentiles in parentheses. Daytime is
9:00–17:00 local daylight time, hours named by their start, 10 m wind 2 m/s or more. Classes are EPA's, A (strong sun,
light wind) to D (overcast or windy) [6, Table 6-7, p. 6-15]; overcast is global under 0.30 of 1,361 W/m² × cos(zenith).

## 1. A second tower: Falkenberg, Germany

- **Site** [1, 3]: DWD's boundary-layer field site at Falkenberg near Lindenberg, 52.17° N, 14.12° E, 73 m above sea
  level. Its files call the land "short grass"; within 10 km it is 60% grassland or cropland and 30% pine forest. Grass
  height and mowing dates were not found.
- **Sensors** [1, 3]: a 10 m lattice mast with Climatronics F460 cups at 0.5, 1, 2, 4, 6, 8 and 10 m on 1.5 m booms
  pointing southwest, logged as ten-minute means of 1 Hz samples with a quality flag. A Metek USA-1 sonic at 2.3 m
  stands on its own mast (30-minute friction velocity u* and heat flux), and a pyranometer stands nearby.
- **Data** [1]: FESSTVaL, May 1–August 31, 2021; of 5,904 daytime slots, 5,178 have every level flagged good and 4,695
  of those a 10 m wind of 2 m/s or more. Solar noon is near 13:04 CEST and M2's 13:01 MDT; at WTM it is near 13:50 CDT,
  so WTM's hours sit 45 minutes earlier by the sun.

| Group | Falkenberg, May–Aug 2021 | WTM, 7 sites, Apr–Sep 2022–24 | NWTC M2, Apr–Sep 2022–24 |
|---|---|---|---|
| All daytime | 0.812 (0.758–0.860), 4,695 | 0.779 (0.667–0.881), 111,200 | 0.840 (0.710–0.950), 21,555 |
| 9 h | 0.809 | 0.753 | 0.830 |
| 13 h | 0.813 | 0.788 | 0.845 |
| 16 h | 0.807 | 0.785 | 0.827 |
| Class A | 15 blocks, too few | 0.815 | 0.901 |
| Class B | 0.826 | 0.808 | 0.856 |
| Class C | 0.823 | 0.785 | 0.837 |
| Class D | 0.801 | 0.761 | 0.817 |
| Overcast | 0.804 | 0.761 | 0.812 |
| 10 m wind 2–4 m/s | 0.829 | 0.802 | 0.854 |
| 4–6 m/s | 0.808 | 0.787 | 0.811 |
| 6 m/s or more | 0.797 | 0.765 | 0.835 |

All three columns are **Inference**, computed here from [1], [11] and [5]. M2's rerun reproduces the earlier note's
21,555 blocks; over May–August alone it gives 0.834 (0.710–0.943), a spread 2.3 times Falkenberg's.

- **Against theory** (**Inference**). By the sonic's 10/L (median −0.23), the ratio runs from 0.85 below −1 to 0.78
  near neutral. Monin–Obukhov theory, as the earlier note computed it, matches every unstable bin within 0.011 with a
  roughness length z0 of 0.006 m, which the near-neutral blocks imply. With 0.021 m, what the sonic's u* implies near
  neutral, it runs 0.03–0.05 low; with WMO's 0.03 m for open grass, 0.04–0.07 low. So the cup profile is smoother than
  the flux says, as at M2: the measured shear, (U(10) − U(2))·κ/u*, is 0.85 (0.69–1.02) of theory's.
- **Checks** (**Inference**): the 10 m cup reads 1.005 (0.93–1.10) of a second 10 m cup on the site's 99 m tower;
  without the mast's wake sector (0–90°) the median is 0.812; by month it runs from 0.79 in May to 0.84 in August.

## 2. A network: eight West Texas Mesonet sites

- **Why this network.** The Oklahoma Mesonet, sited over grass with wind at 2 m and 10 m, calls its data copyrighted,
  allows no redistribution and charges users outside Oklahoma [7], so none was fetched. The Kansas Mesonet needs
  written consent for automated downloads, and none of Montana's 253 station setups has wind at both heights [8]. The
  Texas Water Development Board (TWDB) posts WTM files from 2016 on in a public archive [11], under redistribution
  rights it bought from Texas Tech [12], with no license text: cached, and only aggregates published.
- **Sites** [11, 13]: Stratford, Umbarger, Friona, Tulia, Abernathy, Reese Center, Seminole and Andrews, flat sites
  on the Llano Estacado at 966–1,221 m. Each is a 10 m tower on a fenced plot whose grass is mowed on visits every two
  months. Andrews' near-neutral step implies z0 = 0.15 m, not short grass, so the headline uses the other seven.
- **Sensors.** No source names WTM's models, but its overview calls its instrument choice nearly identical to Oklahoma's
  [13], which pairs a cup at 2 m with a propeller-vane at 10 m [7], as TWDB's own stations do [10]; so WTM's likely do
  too (**Inference**). A propeller-vane reads up to 4% below a cup in gusty wind [19, pp. 3–5]; with §3's cup error the
  pair reads the ratio 0 to 0.05 high. Oklahoma's loggers also add 0.2 m/s to each 2 m reading [7]; in WTM's that
  would lift the ratio 0.10 at a 2 m/s wind and 0.03 at 6 m/s.
- **Results** (**Inference**; 144 monthly files of 15-minute values, means or samples unstated; local time UTC − 5 h):
  by site 0.76–0.82; by year 0.77, 0.77 and 0.76 (eight sites); at 6 m/s or more near neutral 0.76, a z0 of 0.013 m
  (by site 0.0035–0.020 m); from the south, the prevailing and strongest wind, 0.74, and from other quarters 0.78–0.81.
- **Two oddities.** The archive's 9 m minus 1.5 m temperature is +1.0 to +1.4 K at noon and negative at night, the
  reverse of the physics, so its labels look swapped; the radiation classes, not temperatures, set stability here. The
  20 ft (6.1 m) wind reads 0.97 of the 10 m wind, where a log profile gives about 0.93, so it is not used.
- **Oklahoma's own profile:** at its Cheyenne site in August 2009, the 2 m and 10 m winds with stability corrections
  gave a median z0 of about 0.01 m [9, p. 101], a neutral ratio of 0.77 (**Inference**).

## 3. Does cup overspeeding explain M2's smooth step?

- **Overspeeding.** A cup speeds up faster than it slows down, so in gusty wind its mean reads high [4, §5.4, p. 211].
  Busch and Kristensen give the error as about a·I²·J + c·Iw², with I and Iw the horizontal and vertical turbulence
  intensities and J set by the cup's distance constant over the eddies' size [14, pp. 8, 18–19]. M2's Met One SS-201
  cups have a distance constant of up to 4.6 m [15, p. 2]. With theory's turbulence the 2 m cup reads 1.4–2.3% higher
  than the 10 m cup over 0.03 m roughness; from M2's own turbulence intensity (0.29 at 2 m, 0.26 at 10 m), an upper
  bound is 2.2% (1.1–5.1%) in sectors clear of the tower (**Inference**). That lifts U(2)/U(10) by 0.01–0.02.
- **Measured at Falkenberg** (**Inference**). The cups, interpolated to the sonic's 2.3 m, read 1.039 (0.992–1.111) of
  its mean speed over 1,342 half-hours. The sonic gives the mean wind vector; corrected to the mean speed a cup
  averages, the cups read 1.00, or 0.96–1.04 as the gusts' split between along- and cross-wind varies. So the 2 m cups
  read within ±4% of the sonic, about 0 in the middle: overspeeding there is at most about 4%.
- **Averaging speed, not the vector.** A cup's mean speed exceeds the mean wind vector by about σv²/2U², σv being the
  cross-wind gustiness [14, eq. 20; 4, eq. 5.2, p. 213]; it is larger at 2 m, and theory gives the vector. From M2's
  1-minute directions and their spreads, vector over scalar is 0.93 at 2 m and 0.94 at 10 m, which lifts the ratio
  1.3% (−0.7 to +5.1%) by day, 1.1% in clear sectors and 3–4% in class A (**Inference**). It is about 40% of M2's rise
  with sun, 0.82 in class D to 0.90 in A, and about 60% of the clear sectors' rise, 0.83 to 0.88.
- **Tower wake** (**Inference**). From the east (60–120°, 4,067 blocks) M2's ratio is 0.94–0.96, with 10 m turbulence as
  high as at 2 m; from the southeast (120–180°, 5,231 blocks) it is 0.73–0.74, with the 2 m turbulence raised; other 30°
  sectors give 0.82–0.87. That fits the tower's wake on the 10 m cup in one sector and on the 2 m cup in the other; the
  two cancel in the median (0.840 in all sectors, 0.842 in clear ones). M2's boom directions are not published.
- **Corrected** (**Inference**). After both corrections M2's clear-sector median is 0.81 (0.75–0.86), and 0.80–0.81 in
  every class and at every hour. That matches theory in strongly unstable air (0.81 at L = −5 m over 0.03 m) and
  Falkenberg's cups. Near neutral it still needs a z0 of 0.001–0.003 m, smoother than bare mud (0.005 m [4, annex]).
- **The rest is the site** (**Inference**, unbounded). By WMO's gustiness method [4, eqs. 5.A.1–5.A.2, pp. 220–221],
  M2's speed and direction swings in strong wind imply an upstream roughness of 0.04–0.16 m and 0.13–0.46 m, its shear
  0.001–0.003 m. NREL finds turbulence made by the terrain upwind [16, p. 17]; mixed down, it would flatten the shear.
  The logger's 0.014 m is a neutral 2–80 m fit that drops values below 0.001 m [17, pp. G-8–G-9].

| Cause, at M2 | Sign on the measured ratio | Size in U(2)/U(10) | How sure |
|---|---|---|---|
| Cup overspeeding | raises | +0.01 to +0.02 (Falkenberg: at most +0.03) | moderate: theory, maker's constant |
| Cup response to vertical gusts | either | −0.009 to +0.005 | low: the SS-201's tilt response is unknown |
| Speed averaged, not the vector | raises | +0.01 in clear sectors, +0.03 to +0.04 in class A | sign firm; 2 s samples |
| Tower wake | either, by sector | ±0.10 from 60–180°, about 0 on the median | firm in the data |
| Calibration, height; grass's displacement | either; lowers | about ±0.01; −0.005 | low; firm, small |
| Turbulence from upwind terrain | raises | the rest: about 0 (very unstable) to 0.10 (neutral) | unbounded |

## 4. What it does to a 2 m reading's warning

The earlier note's §4 found a canopy's drift R times what a 10 m reading flown at every height gives: 1.31 at midday,
1.28 in late afternoon. A 2 m reading is r of the 10 m wind, so its drift falls short by 1 − r/R (**Inference**):

| U(2)/U(10) | Where | Landing short by, midday and late afternoon |
|---|---|---|
| 0.84 | M2, as its cups read | 34–36% |
| 0.81 | Falkenberg; M2 corrected | 37–38% |
| 0.78 | WTM, seven sites | 39–40% |
| 0.72 | theory, neutral, 0.03 m | 44–45% |

- Falkenberg's 10th–90th (0.76–0.86) moves its 37–38% to 33–42%. One day's wind aloft moves it far more: 1–60% in the
  earlier note. At 9–10 h (R = 1.60) a ratio of 0.75–0.81 puts the landing 49–53% short.
- A handheld reading averages speed much as a cup does (**Inference**), so the as-read ratios are the closer match; the
  corrections in §3 move it 0.01–0.03. A 10 m airport report stays 24–31% short.

## What this suggests

1. **#1251's warning** can say that by day a wind read at 2 m and flown at every height lands the rocket about 40%
   short (37–40% on the two new sites at midday and in late afternoon; 35–41% stays the range), about half at 9–10 h.
2. **The wind page** can say that over mown grass by day the 2 m wind is about 0.8 of the 10 m wind (0.78–0.81 on two
   sites, 0.84 at M2): 0.76–0.80 in strong wind or overcast, 0.80–0.83 in strong sun or light wind. Its mown- and
   low-grass roughness (0.001–0.01 m, 0.01–0.04 m) covers these profiles' 0.006–0.013 m; 0.03 m reads 0.04–0.07 low.
3. **Later M2 composites** should drop 10 m winds from 60–180° (the tower's wake) and correct cups to the vector mean
   before comparing with theory; in clear sectors most of M2's rise toward class A is the cups' averaging.
4. **Next measurements:** TWDB's own 82 stations, with a documented cup at 2 m, propeller at 10 m and siting class per
   site [10], would test WTM's 0.78 with known sensors. A sonic beside a field's 2 m cup for a season, or NEON's
   grassland towers with sonics at several heights (once the project has a NEON login [18]), would test the cup effects.

## Open questions

- Not reached: NEON's data API (HTTP 403; logins required since 2026-06-30 [18]); CASES-99's main tower (EOL's order
  system); the Kansas 1968 and Prairie Grass tables (DTIC, HTTP 403); Texas Tech's 200 m tower (no public data); AMS
  papers on the Oklahoma and West Texas Mesonets, Kristensen (1998) and MacCready (1966) on cups (HTTP 403); Wieringa
  (1980, 1993) past an abstract; IEC 61400-12-1's cup classes (paid).
- WTM's sensor models, whether its 15-minute values are means, and whether its temperature columns are swapped;
  Falkenberg's grass height, mowing dates, a published z0 and another year (its months run 0.79–0.84).
- M2's boom directions, its 2 m cup's mount and true height, and the SS-201's response to tilted flow; how much
  turbulence from upwind terrain flattens a field's 2–10 m step (unbounded; a flat-site twin would size it).
- Terms: the Falkenberg record and FESSTVaL's policy say CC BY 4.0 [1, 2]; three of four file types' headers say "data
  for registered users and non-commercial application" [1]. The files are cached only; this note publishes aggregates.

## Sources (all read 2026-12-10; cited under their publishers' terms; copies kept in refs/ only, never committed)

1. C. Becker, N. Samtleben, F. Beyrich and U. Rummel (2024), *Standard Meteorology at surface and different heights,
   Turbulent fluxes, Radiation fluxes, Soil temperature (2021) from FESSTVaL in Falkenberg, Germany*, ICDC, Universität
   Hamburg, doi:10.25592/uhhfdm.14239 (CC BY 4.0); file headers (mett01, mett00, rad02, turb00) on
   https://icdc.cen.uni-hamburg.de/thredds/catalog/ftpthredds/fesstval/.
2. S. Wiesner (2022), *Data Policy for FESSTVaL campaign data*, v1.0, doi:10.25592/uhhfdm.10181, §1–2 (CC BY 4.0).
3. ICDC, *CEOP dataset Falkenberg* documentation, pp. 1–2,
   https://www.cen.uni-hamburg.de/en/icdc/data/atmosphere/docs-atmo/ceop-dataset-falkenberg-doku.pdf; and [1]'s headers.
4. WMO (2023), *Guide to Instruments and Methods of Observation*, WMO-No. 8, Vol. I, ch. 5 and its annex, pinned as
   `wmo-no8-vol1-2023` in `validation/refs.lock.toml`; printed pages.
5. NREL (now NLR) MIDC, NWTC M2 data and instrument pages, https://midcdmz.nlr.gov/apps/sitehome.pl?site=NWTC; cited
   as Jager and Andreas (1996), doi:10.5439/1052222; the project's cache from the earlier note.
6. US EPA (2000), EPA-454/R-99-005, https://www.epa.gov/sites/production/files/2020-10/documents/mmgrma_0.pdf.
7. Oklahoma Mesonet, "Wind measurements", https://www.mesonet.org/about/instruments/wind-measurements, and "Data
   access and pricing", https://mesonet.org/about/data-access-and-pricing.
8. Kansas Mesonet, "Permitted use", https://mesonet.k-state.edu/about/usage/; Montana Mesonet API v2,
   https://mesonet.climate.umt.edu/api/v2/ (CC BY 4.0, https://climate.umt.edu/about/agreement/).
9. J. F. Newman and P. M. Klein (2014), Resources 3:81–105, https://www.mdpi.com/2079-9276/3/1/81 (CC BY 3.0).
10. B. M. Wyatt et al. (2023), J. Atmos. Oceanic Technol. 40:1449–1459, doi:10.1175/JTECH-D-23-0036.1 (Wayback copy).
11. TWDB, TexMesonet historical data, https://midgewater.twdb.texas.gov/texMesonet_web/texmesonet_historical.html;
    no license stated; cached, aggregates only.
12. TWDB Board memo, 16 December 2025, https://www.twdb.texas.gov/board/2025/12/Board/Brd09.pdf, p. 1.
13. K. B. Haynie, J. L. Schroeder, I. Sonmez and W. Burgett (about 2005), *An overview of the West Texas Mesonet*, AMS
    conference paper JP2.25, https://ams.confex.com/ams/pdfpapers/92057.pdf (Wayback copy), pp. 1–2.
14. N. E. Busch and L. Kristensen (1976), *Cup Anemometer Overspeeding*, Risø Report 339,
    https://backend.orbit.dtu.dk/ws/files/152070170/ris_339.pdf.
15. Met One Instruments, WS-201 wind sensor data sheet (rev. 12/31/93), p. 2,
    https://web.archive.org/web/20060319060655/http://www.metone.com/documents/ws201Wind.pdf.
16. A. Clifton et al. (2012), NREL/CP-5000-53525, https://www.osti.gov/servlets/purl/1033446.
17. C. Johnson and N. Kelley (2000), NREL/TP-500-27104, App. G, https://docs.nlr.gov/docs/fy00osti/27104.pdf.
18. NEON (2026-06-30), *Logins required and data licensing updated*,
    https://www.neonscience.org/impact/observatory-blog/logins-required-and-data-licensing-updated.
19. V. R. Morris, L. L. Wendell, J. C. Barnard and S. D. Tomich (1992), *Comparison of Anemometers for Turbulence
    Characterization*, PNL-SA-21321, https://www.osti.gov/servlets/purl/7092648.
