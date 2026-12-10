# Water vapor's share of a corrected top speed on humid launch fields

**In short: on a humid US field in summer, a top speed corrected by the pad's thermometer reads about 0.9% low at
the pad from the air's moisture alone, where the analyzer's dry draw has −0.37 ± 0.21% on warm afternoons.** The
share is exactly −0.378 e / p, with e the vapor pressure and p the pressure, so the dew point sets it: −1% at
22.2 °C (72.0 °F) at sea level, −1.5% at 29.1 °C and −2% at 34.1 °C. Over 14 humid and coastal airports (1991–2020)
the June–August afternoon median is −0.88%, the 5th percentile −1.12% and the 1st −1.21%. The dry draw's warm
afternoons have −0.31%, −0.79% and −0.94%, so a humid summer median sits near the dry draw's 1st percentile, on the
flattering side for a fin's margin. The tail is short: −1.5% is passed in 0.003% of those hours, −2% in none.
Soundings show the gap doesn't close in the first 500 m ([companion note](humid-field-vapor-share-soundings.md)). A
dew point good to 3 K leaves less than the dry draw's 1σ. This sizes the warning of
[#1790](https://github.com/nrdptel/fusionspace-eridanus/issues/1790) and gives the rows a fix would add.

**How far to trust it.** A closed form, and this note's computation from public hourly records with the dry draw's
own formulas; a month's medians worked by hand and the 1991–2020 normals agree with it. The airports are 16–88 km
from the fields they stand for, and a dew-point sensor's error over 30 years is not separated. "Points" are percent
of speed. Sizes worked here from a source's figures are **Inference**.

## 1. The share in closed form

- **Exact.** The AMS Glossary defines virtual temperature as T_v = T (1 + r/ε) / (1 + r), with r the mixing ratio
  and ε ≈ 0.622 the ratio of the gas constants of dry air and water vapor [1]. With r = ε e / (p − e) [3],

  T / T_v − 1 = −(1 − ε) e / p = −0.378 e / p,

  nothing dropped and always below zero: the speed reads low (`a/out/share.txt` holds this section's sizes). The
  Glossary's shortcut T_v ≈ T (1 + 0.61 r) is 0.03 points too far at a 25 °C dew point at sea level.
- **Vapor pressure** is Bolton's e_s = 6.112 exp(17.67 t / (t + 243.5)) hPa at the dew point t in °C, fitted to
  0.1% over −30 to 35 °C ([2], eq. 10, p. 1047). WMO's formula ([3], eq. 4.B.1) is 0.09–0.28% below it from 10 to
  30 °C: 0.003 points at a share of −1%. The enhancement factor of moist air, 1.0047 at 1,013.25 hPa ([3],
  eq. 4.B.5), is left out, as in the dry draw: 0.005 points.
- **One footing with the dry draw.** Its script takes the same Bolton formula, ε = 0.622 and T_v = T (1 + 0.6078 q)
  with q the specific humidity [14]: 0.0002 points from the closed form at a 25 °C dew point.

Dew point in °C (°F) at which the share reaches each size; 845.6 hPa is the 1976 standard atmosphere at 1,500 m:

| pressure | −0.5% | −1% | −1.5% | −2% |
|---|---:|---:|---:|---:|
| 1,013.25 hPa, sea level | 11.3 (52.4) | 22.2 (72.0) | 29.1 (84.3) | 34.1 (93.4) |
| 845.6 hPa, 1,500 m | 8.6 (47.5) | 19.3 (66.7) | 26.0 (78.7) | 30.9 (87.6) |

- **The other way,** at sea level: dew points of 10, 15, 20, 24, 28 °C give −0.46%, −0.64%, −0.87%, −1.11%, −1.41%.
- **The highest dew points.** Minnesota's climatology office holds 88 °F (31.1 °C) at Moorhead on July 19, 2011
  as the state's record [9]: −1.69% at sea level, short of −2%. No national record was read (Open questions).

## 2. Fourteen humid airports, 1991–2020

Hourly temperature, dew point and sea-level pressure come from NOAA's ISD-Lite [10]: 493 station-year files for
16 stations, and 1,215,191 hours in the two windows at the 14 pooled ones:

- **Gulf coast:** College Station TX, Houston Hobby TX, Dothan AL. **Florida:** Melbourne. **Southeast:**
  Columbia SC, New Bern NC. **Mid-Atlantic:** Baltimore-Washington MD. **Valleys:** Nashville TN, Memphis TN.
- **Southern plains:** Wichita KS. **Corn belt and Lakes:** Moline IL, Milwaukee WI. **Northeast:** Rochester NY,
  Hartford Bradley CT. **For contrast,** not pooled: Seattle-Tacoma WA (marine) and Dodge City KS, a dry-draw station.

The 14 pooled stations stand 16–88 km from a club's field and 3–402 m above sea level: College Station is 40 km from
Tripoli Houston's Hearne site, Wichita 52 km from Kloudbusters' Argonia, Melbourne 20 km from Spaceport Rocketry's
Palm Bay [12]. Fields near Dothan, Columbia, Nashville and Moline are unconfirmed.

- **Windows** are local standard time, an hour behind a summer clock: late morning 10–12, afternoon 13–17.
- **Station pressure** comes from sea-level pressure and the station's height: 0.05–0.09% above the reported one
  in three stations' 2015 hourly airport (FM-15) reports [10]. Hours with no sea-level pressure (23% of Dothan's,
  18% of Melbourne's, under 2% elsewhere) take the month's median, a 1σ of about 0.005 points (`b/out/`).
- **By hand.** Houston Hobby's July afternoon medians (4,605 hours) are 32.8 °C, a dew point of 22.8 °C and
  1,014.1 hPa. They give e = 27.75 hPa and a share of −1.034%; the script's median share is −1.033%.
- **Against the normals.** At four stations the dew point's mean, 10th and 90th percentiles match the 1991–2020
  hourly normals within 0.03, 0.08 and 0.02 K [11]: a check of the reading, since they share the record.

## 3. The share by month and region

Afternoon median, percent of speed; the percentile rows pool the 14 stations, by nearest rank as the dry draw's:

| Region | Jan | Feb | Mar | Apr | May | Jun | Jul | Aug | Sep | Oct | Nov | Dec |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Gulf coast | −0.33 | −0.38 | −0.49 | −0.62 | −0.82 | −0.94 | −0.98 | −0.97 | −0.88 | −0.67 | −0.48 | −0.36 |
| Florida | −0.57 | −0.61 | −0.63 | −0.72 | −0.84 | −1.03 | −1.06 | −1.10 | −1.05 | −0.92 | −0.72 | −0.67 |
| Southeast | −0.24 | −0.26 | −0.33 | −0.46 | −0.65 | −0.85 | −0.97 | −0.94 | −0.80 | −0.57 | −0.37 | −0.28 |
| Mid-Atlantic | −0.16 | −0.17 | −0.21 | −0.32 | −0.52 | −0.71 | −0.82 | −0.79 | −0.64 | −0.41 | −0.25 | −0.19 |
| Valleys | −0.21 | −0.23 | −0.30 | −0.44 | −0.67 | −0.85 | −0.95 | −0.88 | −0.71 | −0.48 | −0.30 | −0.24 |
| Southern plains | −0.17 | −0.19 | −0.26 | −0.38 | −0.62 | −0.79 | −0.88 | −0.82 | −0.64 | −0.40 | −0.26 | −0.19 |
| Corn belt, Lakes | −0.14 | −0.15 | −0.20 | −0.27 | −0.42 | −0.64 | −0.77 | −0.75 | −0.56 | −0.34 | −0.22 | −0.17 |
| Northeast | −0.13 | −0.14 | −0.17 | −0.23 | −0.40 | −0.59 | −0.71 | −0.68 | −0.55 | −0.35 | −0.23 | −0.17 |
| All 14 | −0.20 | −0.22 | −0.28 | −0.40 | −0.62 | −0.82 | −0.92 | −0.88 | −0.73 | −0.49 | −0.31 | −0.23 |
| 5th percentile | −0.71 | −0.73 | −0.77 | −0.87 | −1.00 | −1.10 | −1.14 | −1.14 | −1.10 | −0.99 | −0.82 | −0.76 |
| 1st percentile | −0.84 | −0.87 | −0.90 | −1.00 | −1.08 | −1.18 | −1.22 | −1.23 | −1.18 | −1.11 | −0.99 | −0.92 |

- **Late morning is the afternoon** to within 0.04 points at the pooled median and 0.03 at the 1st percentile.
  Seattle's afternoon median stays between −0.28% and −0.52% all year; Dodge City's reaches −0.75% in July.
- **Hours below −1.00%,** the dry draw's largest 1st percentile: 30.2% of pooled July afternoons, 82.3% of
  Florida's in August, 6.2% of the Northeast's in July, and under 1% of the pooled set from November to April.
- **The tail is short.** Florida's 1st percentile runs from −0.96% in January to −1.27% in August, and no
  station's June–August 1-in-1,000 hour is below −1.35%. The lowest hour of all, −1.68%, carries a 31 °C dew
  point no screen caught. The record's halves agree: a summer median of −0.88% in 1991–2005 and −0.87% after.

## 4. Beside the dry draw

The dry draw bands its soundings by ΔT, the field's temperature less the standard atmosphere's there. The same
bands over the 14 stations and all months (`b/out/bands.txt`); the last column is humid minus the dry row [14]:

| Window | ΔT band | n | mean | 1σ | p1 | p5 | p50 | p95 | p99 | less dry: p50, p5, p1 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| afternoon | below −10 K | 82,849 | −0.14 | 0.06 | −0.28 | −0.25 | −0.13 | −0.05 | −0.04 | −0.01, −0.04, −0.05 |
| afternoon | −10 to +10 K | 372,232 | −0.41 | 0.22 | −1.00 | −0.83 | −0.36 | −0.14 | −0.10 | −0.15, −0.39, −0.36 |
| afternoon | above +10 K | 304,422 | −0.80 | 0.21 | −1.19 | −1.11 | −0.82 | −0.43 | −0.30 | −0.51, −0.33, −0.25 |
| late morning | below −10 K | 61,409 | −0.14 | 0.06 | −0.29 | −0.25 | −0.14 | −0.05 | −0.04 | +0.02, 0.00, −0.02 |
| late morning | −10 to +10 K | 236,449 | −0.44 | 0.21 | −0.98 | −0.84 | −0.40 | −0.16 | −0.12 | −0.14, −0.16, −0.19 |
| late morning | above +10 K | 157,830 | −0.87 | 0.19 | −1.20 | −1.13 | −0.90 | −0.52 | −0.39 | −0.33, −0.22, −0.20 |

- **The dry late-morning cold band** has 14 soundings; its row is the afternoon's moved by the classes' mean gap.
- **Where it lies outside.** Call a region and month inside the draw when at most 2% of its hours lie under the
  dry row's 1st percentile and at most 10% under its 5th, each hour against its own band. Of 96 region-months, 1
  is inside on afternoons (the southern plains' January) and 31 on late mornings, all from October to May and
  none on the Gulf coast or in Florida (`b/out/vs-dry.txt`).
- **By how much.** Hours under the dry 1st percentile of their band, 1% if the draw fit, are 9.0% (March) to
  50.0% (July) of pooled afternoons and 95.6% of Florida's in August. Among station-months with 1,000 hours or
  more in a band, the largest gaps are −0.79 points at the median (Melbourne's August afternoons, warm band)
  and −0.61 and −0.48 points at the 5th and 1st percentiles (New Bern's September afternoons, middle band).
- **Dodge City alone is wetter than the nine dry stations pooled:** −0.58% against −0.37% on warm-band
  afternoons. Its airport hours and 7,851 of the dry draw's soundings there differ by +0.009 points (1σ 0.040).
- **Above the pad** ([companion note](humid-field-vapor-share-soundings.md): 252,034 soundings, 12 stations) the
  warm band's moisture barely thins: −0.91%, −0.86%, −0.84% and −0.81% at the pad, 100, 250 and 500 m on evenings.
  The gap doesn't close: near midday at 250 m a corrected speed's mean is −0.28%, the dry draw's +0.18%.

## 5. How well a field reading must do

- **Sensitivities** at sea level: 1 K of dew point moves the share by 0.041, 0.054 and 0.071 points at dew points
  of 15, 20 and 25 °C; 1% of relative humidity in 30 °C air by 0.016; 10 hPa of pressure by 0.006–0.012. For
  scale, 1 K of pad temperature is 0.33 points of the speed itself.
- **The bar.** With no humidity given a flyer has the dry draw: on warm afternoons a 1σ of 0.21 points and, on a
  humid field at −1%, a center 0.63 points off. The first is 3.4 K of dew point or 13% of relative humidity at
  30 °C; the second is the step from a dew point of 6.9 °C to 22.2 °C, or 40% of humidity.

Stated accuracies, as points at a share of −1% at sea level and 30 °C (a humidity and its temperature in quadrature):

| reading | stated accuracy | points |
|---|---|---:|
| ASOS dew point of 32–86 °F, RMSE (maximum) [4] | 1.1–4.7 °F (2.0–7.9 °F) | 0.04–0.16 (0.07–0.27) |
| A METAR's whole-degree dew point [5] | ±0.5 K step | 0.03 |
| SHT30 and SHT31, typical (SHT30 maximum, from its figure) [6] | ±2% RH (±4.5%), ±0.2 °C | 0.03 (0.07) |
| Kestrel 5 series: RH with temperature; dew point [7] | ±2% RH, ±0.5 °C; ±1.9 °C | 0.04; 0.12 |

- **Every listed reading helps:** each is under 0.63 points by 2.3 times or more, and all but ASOS's maximum
  error, at its widest dew point depression, are under 0.21.
- **What doesn't: humidity paired with another thermometer.** A humidity sensor in a box 3, 5 or 10 K warmer
  than the thermometer whose reading is used understates the vapor by 0.16, 0.25 and 0.43 points, leaving the
  speed that much low. The humidity sensor's own temperature keeps the dew point true.
- **Another station's reading costs more.** One pair of Oklahoma stations 16 km apart differed by 6.45% RH, the
  RMS of 30-minute means: 0.10 points ([13], p. 4).

## What the project can use

- **The warning's size for #1790.** From June to September a thermometer-only corrected speed reads 0.7–0.9% low at
  the pad (pooled monthly medians; 0.5–1.1% by region), 1.2% at the 1st percentile, against dry warm rows centered on
  −0.37% (afternoons) and −0.56% (late mornings) [14]. A known dew point gives §1's −0.378 e_s / p.
- **The rows a fix would add** are §4's table or the companion note's, which runs to 500 m; both use the dry
  draw's formulas and bands. Their warm pad rows, −0.80% and −0.91%, differ by station (five of its twelve are on
  the Gulf) and by hour, so a fix takes one of them.
- **A dew point input** would raise a corrected speed by the pad's share at every height to 500 m: on a warm
  humid day 0.9–1.0 points in the mean and 1.3 at the 1st percentile (companion note). Within 3 K of dew point,
  or 13% of humidity read with its own temperature, what is left is under the dry draw's 1σ.
- **Terms.** NOAA's open-data registry says ISD data "can be used as desired", asks for attribution and bars
  implying its endorsement [10]; the normals' pages state no license [11]. Both stay cached under `refs/`.

## Open questions

- **The field against its airport.** The dew point 16–88 km away, on irrigated sod or by a bay, is not bounded.
  The two Texas stations' June–August afternoon medians are −0.94% and −1.00%.
- **Pages a plain fetch could not read.** NAR's section listings, for the four unconfirmed fields; the Glossary's
  live page and the journal's own PDF link, read instead in the Internet Archive's copies [1], [2].
- **Not read:** a national dew point record (NOAA's extremes committee's list [8] loads by script), other states'
  certified records, ASOS's newer probes, the Kestrel 3000 series' figures.

## Sources

Read 2026-12-10. Scripts, outputs and downloads: `a/`, `b/` in the gitignored `refs/research/humid-field-vapor-share/`.

1. AMS, *Glossary of Meteorology*, "Virtual temperature" (the Internet Archive's copy of September 12, 2023).
   <https://web.archive.org/web/20230912193750/https://glossary.ametsoc.org/wiki/Virtual_temperature>
2. Bolton, "The computation of equivalent potential temperature", Mon. Wea. Rev. 108 (1980), 1046–1053, p. 1047,
   read in the Internet Archive's copy (October 28, 2023) of the journal's PDF:
   <https://journals.ametsoc.org/downloadpdf/journals/mwre/108/7/1520-0493_1980_108_1046_tcoept_2_0_co_2.pdf>
3. WMO-No. 8 (2018 preliminary edition), Vol. I, ch. 4, Annexes 4.A and 4.B, pp. 37 and 41.
   <https://old.wmo.int/extranet/pages/prog/www/IMOP/publications/CIMO-Guide/Prelim_2018_ed/8_I_4_en_MR_clean.pdf>
4. NOAA and others, *ASOS User's Guide* (1998), Table 1, p. 12. <https://www.weather.gov/media/asos/aum-toc.pdf>
5. OFCM, *FMH-1* (2019), §10.5.1, §12.6.10. <https://www.icams-portal.gov/resources/ofcm/fmh/FMH1/fmh1_2019.pdf>
6. Sensirion, *SHT3x-DIS* datasheet, version 7 (December 2022), pp. 2–3.
   <https://sensirion.com/media/documents/213E6A3B/63A5A569/Datasheet_SHT3x_DIS.pdf>
7. Kestrel Instruments, Kestrel 5500 page, specifications. <https://kestrelinstruments.com/kestrel-5500-weather-meter>
8. NOAA NCEI, National Climate Extremes Committee, records. <https://www.ncei.noaa.gov/access/monitoring/ncec/records>
9. Minnesota State Climatology Office, "Record State Dew Point Temperatures".
   <https://www.dnr.state.mn.us/climate/journal/110719_record_dew_point.html>
10. NOAA NCEI, ISD-Lite files and format <https://noaa-isd-pds.s3.amazonaws.com/isd-lite/>; Global Hourly 2015
    files <https://noaa-global-hourly-pds.s3.amazonaws.com/>; ISD's terms <https://registry.opendata.aws/noaa-isd/>.
11. NOAA NCEI, U.S. Hourly Climate Normals 1991–2020, station files and documentation (pp. 1, 3).
    <https://www.ncei.noaa.gov/data/normals-hourly/1991-2020/>
12. The clubs' pages: <https://www.tripolihouston.com/>, <https://www.kloudbusters.org/>,
    <https://spaceportrocketry.org/>, <https://midsouthrockets.com/launch-site/>; every field and distance is
    listed in `b/out/fields.txt`, the saved pages in `b/dl/fields/`.
13. Monroe and others, DOE/SC-ARM/TR-084 (2008). <https://www.arm.gov/publications/tech_reports/doe-sc-arm-tr-084.pdf>
14. The project's note [known-air-speed-error](known-air-speed-error.md): the dry draw, its pad rows and scripts.
