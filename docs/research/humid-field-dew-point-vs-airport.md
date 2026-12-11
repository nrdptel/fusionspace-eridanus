# How far a launch field's dew point strays from its nearest airport's

**In short: on June–August afternoons a rural site's dew point differs from an airport's 15–90 km away by a 1σ of
1.6–1.8 K, and by under 3.4 K in 95% of hours. As vapor share at sea level that is 0.09–0.10 points and 0.17–0.21:
the 1σ is under half the dry draw's 0.21 points, and the 95th percentile is at it.** Two sets agree on the size:
14 sites of NOAA's Climate Reference Network in 35 pairings with airports (77,328 hours, 2016–2020), and 40 sites
of Florida's farm network against their nearest airports (87,347 hours). They disagree on the sign. The reference
sites read a median 0.38 K drier than their airports and Florida's farm sites 0.90 K moister, so the two sets show
no single direction, and this note can't separate an offset under 1 K from the networks' probes and siting. A
field's standing offset (its pair's median) has a 1σ of 0.5–0.6 K across pairs, 0.03–0.04 points; the largest seen
is 2.6 K, 0.16 points. Two airports differ as much as a rural site and an airport do. In print, irrigated cropland
reads 0.5–2.2 K moister than dry land near it (0.03–0.12 points). In Florida a farm site sits 0.6–0.9 K lower
against a coastal airport than against an inland one. Nothing measured was found for sod. So an airport's dew
point serves the correction of [#1790](https://github.com/nrdptel/fusionspace-eridanus/issues/1790) at 1σ, and
its humid percentiles widen by about a tenth for a field away from its airport.

**How far to trust it.** The spreads are this note's computation from public hourly files over five summers, with
one hour of each set worked by hand and each set's clock alignment tested. Every difference holds both sensors'
errors, an hourly mean set against one reading and up to 85 m of height, as well as distance and land: none is a
pure distance effect. The papers were read in full text and their sizes turned into points here; those, and every
size worked from a source's figures, are **Inference**. "Points" are percent of speed, as in the
[parent note](humid-field-vapor-share.md), whose formulas and windows this one uses.

## 1. The spread: two networks against airports

Δ is the rural site's dew point less the airport's, in K, over June–August hours 13–17 local standard time,
2016–2020. Δshare is the same difference as vapor share at 1,013.25 hPa: the share is −37.8 e / 1,013.25 percent,
with e Bolton's vapor pressure at the dew point ([13], §1). A moister field has a positive Δ and a negative
Δshare. "1σ" is the standard deviation; percentiles are by nearest rank.

| Set | pairs | hours | median Δ, K | 1σ, K | 95th of size, K | median Δshare | 1σ | 95th of size |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Reference network [1] | 35 | 77,328 | −0.38 | 1.83 | 3.05 | +0.020 | 0.089 | 0.169 |
| the same, one faulty airport left out | 34 | 75,143 | −0.38 | 1.49 | 3.00 | +0.020 | 0.080 | 0.166 |
| the same, airport dew point ≥ 18 °C | 35 | 58,274 | −0.45 | 1.42 | 2.90 | +0.027 | 0.083 | 0.174 |
| Florida's farm network [3] | 40 | 87,347 | +0.90 | 1.58 | 3.39 | −0.058 | 0.096 | 0.213 |
| Airport against airport | 22 | 49,184 | no sign | 2.44 | 3.50 | no sign | 0.113 | 0.207 |
| the same, the faulty airport left out | 20 | 44,771 | no sign | 1.64 | 3.30 | no sign | 0.092 | 0.190 |

- **Against the bar** (the dry draw's 1σ of 0.21 points, about 3.4 K of dew point; [13], §5). Both sets' 1σ are
  under half of it. The difference is past 0.21 points in 2.30% of the reference set's hours and 5.33% of
  Florida's, and past 3.4 K in 3.43% and 4.94%.
- **Which way it errs.** Where the field is the moister end, the airport's dew point leaves a corrected speed low
  by the difference, the flattering side for a fin's margin: 0.06 points at Florida's median. Where the field is
  the drier end, as at the reference sites' median, it over-corrects, by 0.02 points.
- **Two airports are no closer.** Every two of the reference set's 36 airports that stand 15–90 km apart differ
  by a 1σ of 2.44 K, or 1.64 K without the faulty one: at or above the rural rows. Two limits: 5% of the airport
  pairs' hours are at 15–30 km against 23% of the rural ones', and two single readings carry two timing errors.
- **One airport of 36 was faulty.** Cape Canaveral's skid strip (KXMR) reports a dew point under 10 °C in 106 of
  its 2,209 window hours, such as 9.1 °C in 33.0 °C air, and its pair's 1σ is 6.30 K where the other 34 run from
  0.86 to 1.87 K. That it is the sensor is an inference; no station log was read. It stays in the first row.

## 2. A field's standing offset, and the scatter around it

A pair's median is what a season at one field would not average away; the scatter around it is one day's draw.

| Quantity | Reference network, 35 pairs | Florida's farm network, 40 pairs |
|---|---|---|
| Pair medians: mean | −0.34 K | +0.92 K |
| Pair medians: 1σ across pairs | 0.54 K, 0.031 points | 0.61 K, 0.039 points |
| Pair medians: lowest to highest | −1.35 to +1.12 K | −0.50 to +2.62 K |
| The same as Δshare | −0.070 to +0.087 points | −0.161 to +0.033 points |
| Pairs whose rural end is the moister | 9 (25 drier, one at 0.00) | 37 |
| Hours less their pair's median: 1σ | 1.75 K (1.38 K without KXMR) | 1.45 K |

- **The two networks' signs differ, inside one state too.** The reference network's two Florida sites make four
  sound pairs with medians of −0.35 to +1.12 K and a pooled median of +0.02 K; the farm network's 40 pairs average
  +0.92 K. **Inference:** most of that 0.9 K belongs to the network (its probe, its mast over grass, an hourly
  mean) and not to Florida's land. Neither set can split the two.
- **Distance is a weak lever inside 15–90 km.** The median size of Δ is 0.89, 0.84 and 1.02 K at 15–30, 30–60 and
  60–90 km in the reference set. In Florida, with every airport in range taken (340 pairings, not screened for
  faulty sensors), it is 1.11, 1.18, 1.27 and 1.30 K at 15–30, 30–50, 50–70 and 70–90 km, and the 95th percentile
  runs from 3.63 to 4.12 K: past 3.4 K at every distance.

## 3. Irrigation, a coast and sod: which way

- **Irrigated cropland reads moister.** In Nebraska, 9 of 11 irrigated stations ran 0.48–1.56 °C above the dew
  point expected from six unirrigated ones over the growing season (daily means, 1982–2003), and single months
  up to 2.17 °C, in July ([5], pp. 1557–1559). In July 2018, six irrigated sites there averaged 1.54 g/kg moister
  and 0.69 °C cooler than six unirrigated ones about 80 km off, at the hour of the day's highest temperature
  ([6], p. E1763; the distance is from its station table); a second passage gives about 2 g/kg (pp.
  E1766–E1767). As share at a 20 °C dew point: 0.03–0.08 points for the season and 0.09–0.12 for July.
- **A desert edge is the largest case.** Along 50 km from sagebrush desert into irrigated Idaho, the vapor
  pressure rose about 8 mb through an August day at the irrigated sites and about 4 mb at the desert one, and
  most of the change along the line came in the first 2 km ([7], results for 1973). If the two began level, the
  excess is 4 mb by 18:00: 0.15 points. A 7 mb figure the paper quotes from a truck traverse by Fritschen and
  Nixon (1967), not read here, would be 0.26 points, the one size in this note over the bar.
- **Florida's farm sites show no land-use signal.** By the host its station list names, research farms sit at
  +1.00 K (15 sites) and preserves or forests at +1.14 K (7). Citrus centers and growers have 2 sites each, too
  few to tell, and no site is a sod farm. The classes name a host, not a measured land cover.
- **Against a coastal airport a field reads less moist.** The farm sites' offset is +0.61 K against airports
  within 10 km of the coast (11 pairs) and +1.24 K against airports over 40 km inland (19 pairs); for inland
  sites alone, +0.40 K (5 pairs) against +1.25 K (17). The groups hold different sites, so it is an **Inference**
  that a coastal airport's air is 0.6–0.9 K moister, 0.04–0.06 points. The reference site on Kennedy Space Center
  shows the same: +1.12 K against Orlando's Executive airport, 51 km from the coast, and −0.35 K against
  Melbourne's, 3 km from it. A coastal field against an inland airport is untested: one farm site is coastal.
- **A lake breeze need not add vapor.** At two Lake Michigan shore sites in 2017 the relative humidity rose when
  the breeze arrived because the air was cooler: the mixing ratio barely changed at one site and fell in four of
  six events at the other ([8], pp. 1010–1011). A Chesapeake Bay poster lists a dew-point rise as one of three
  tests for a bay breeze and gives no size [9]. The jump's size and its reach inland are unbounded here.
- **Sod or turf: nothing measured was found.** **Inference:** the field is the moister end. In humid country its
  surroundings are green too, so the Nebraska contrast (0.09–0.12 points) is a likely upper size, and the Idaho
  edge (0.15 points) the size for parched surroundings. Neither is a measurement over sod.

## 4. What is inside a difference

- **Station spacing in print.** Over all hours of 2004–2006, the 30-minute humidity at Oklahoma stations differed
  from a central station's by an RMS that two fits put at 6.68% + 0.0343%/km and 6.11% + 0.0363%/km (50 pairs
  each; [4], Table 4, p. 13): 6.7–9.8% at 15–90 km, or 0.11–0.16 points at 30 °C. The parent note's 6.45% is the
  pair 16.34 km apart ([4], p. 4). The 6–7% at zero distance holds the sensors and their siting, and the report
  gives no dew point, season or hour. This note's summer-afternoon 1σ, 0.09–0.10 points, sits just below it.
- **Sensors.** ASOS's dew-point sensor averaged within ±0.5 °C of the older chilled-mirror one from May to
  October 2003 at Lincoln, Nebraska ([10], pp. 1–3): 0.03 points. The reference network names its humidity probe
  and states no accuracy [2]; its hourly files give humidity in whole percent, a step of 0.18 K at 24 °C and 90%.
  Florida's network names its probes and states no accuracy [3]. Of its 40 pairs' airports, 11 report whole
  degrees and one mostly so; held to airports reporting tenths, the pair medians' median is +0.89 K, 1σ 0.62 K.
- **Timing.** A network's hourly mean is set against the airport's one report a few minutes before the hour.
  Moving the network's hours by −1, 0 and +1 h gives a temperature difference of 2.19, 1.81 and 1.95 K RMS in
  the reference set and a within-pair 1σ of 2.01, 1.58 and 1.67 K in Florida's: the hours are matched. The dew
  point can't pick the hour: its RMS difference moves under 0.1 K across the shifts, lowest at −2 h in Florida.

## How it was computed

- **Reference set.** Of 57 commissioned sites east of 100.5° W, 14 were picked by hand across the parent note's
  eight regions, each with the nearest airport in the 15–30, 30–60 and 60–90 km bins that has one: 36 pairs and
  36 airports. One pair matched 7 hours and is not pooled. Files: 70 site-years [1] and 160 airport-years of
  ISD-Lite [11], with four more airports from the parent note's cache. The dew point comes from the hourly mean
  temperature and humidity by Bolton's formula; an hour with either missing or a humidity flag set is dropped.
- **Florida set.** The network's hourly archive for 2016–2020 [3]: 42 stations with summer rows, 40 of them with
  an airport 15–90 km away that holds at least 60% of the 2,300 possible hours, 31 airports in all. Of 205,572
  rows read, 1,532 were dropped by range or count checks. The network's own dew point is used; Bolton's formula
  on its hourly means differs from it by an RMS of 0.098 K. Coast distances are to Natural Earth's 1:10 m
  coastline [12], which leaves out Lake Okeechobee and the small lagoons.
- **By hand.** Holly Springs, Mississippi, against Memphis on 2019-07-15 at 19:00 UTC: 23.7 °C and 90% give a dew
  point of 21.96 °C against the airport's 22.8 °C, so Δ = −0.84 K and Δshare = +0.051 points, as the script
  prints. Lake Alfred against Bartow on 2019-07-01 at 15:00: 22.802 °C against 21.0 °C, Δ = +1.802 K.
- **Not independent.** Sites with several airports repeat and neighboring hours correlate, so no interval is given.

## What this suggests

- **For #1790, a nearby airport's dew point is enough at 1σ.** It leaves a 1σ of 0.09–0.10 points and a 95th
  percentile of 0.17–0.21, at the bar, against a center 0.63 points off and a 1σ of 0.21 with no humidity at all
  ([13], §5). A reading taken at the field, with its own temperature, also removes the airport's standing offset.
- **Check the airport's reading before using it.** One airport in 36 fed a dew point under 10 °C in 5% of its
  summer afternoon hours. A second airport would catch it: two sound ones differ by over 3.3 K in 5% of hours.
- **The warning's humid percentiles, for a field away from its airport.** In quadrature with the humid
  afternoons' own 1σ of 0.21 points ([13], §4), 0.096 makes 0.23: about a tenth wider, and less if part of the
  difference is the sensors'. The standing offset moves a field's percentiles together: a 1σ of 0.03–0.04 points
  across pairs, with −0.16 and +0.09 points at the ends. **Inference.**
- **Direction, for the warning's text.** Amid irrigation the field is the moister end (0.03–0.12 points in
  Nebraska), the flattering side. Against a coastal airport it reads 0.04–0.06 points less moist than against an
  inland one (Florida; **Inference**).
- **Terms.** ISD's terms are in the parent note. No terms page was found for the reference network or for
  Florida's, so both stay cached under `refs/` and cited.

## Open questions

- **Sod, turf and a field's wet edge.** No measurement was found, and no open copy of the two classic edge
  studies (Rider, Philip and Bradley 1963; de Vries 1959).
- **A bay breeze's jump and reach.** The Chesapeake climatology (Stauffer and Thompson 2015) answered a plain
  fetch with a browser check, <https://pmc.ncbi.nlm.nih.gov/articles/PMC4665832>; Lake Michigan's (Laird and
  others 2001) and Florida's sea-breeze studies were not reached.
- **Are the networks' offsets (−0.4 K and +0.9 K) instrumental?** A network site standing at an airport would
  tell. Neither network's humidity accuracy was found.
- **The percentiles' widening, counted.** Each rural site's own 5th and 1st percentile of the share against its
  airport's would replace the quadrature above; the cached hours hold it.
- **Not run:** late mornings, other seasons, sites west of 100.5° W, and the other open networks (Iowa's farm
  stations amid corn, Delaware's, Georgia's, North Carolina's, West Texas's). **Not read:** Hubbard (1994) and
  Camargo and Hubbard (1999) on humidity against spacing; De Pondeca and others (2011); Fritschen and Nixon (1967).

## Sources

Read 2026-12-10. Scripts, outputs, downloads: `a/`, `b/`, `c/` in `refs/research/humid-field-dew-point-vs-airport/`.

1. NOAA NCEI, Climate Reference Network: station list <https://www.ncei.noaa.gov/pub/data/uscrn/products/stations.tsv>
   and hourly files, readme fields 10, 27, 28: <https://www.ncei.noaa.gov/pub/data/uscrn/products/hourly02/readme.txt>
2. NOAA NCEI, US Climate Reference Network, measurements. <https://www.ncei.noaa.gov/access/crn/measurements.html>
3. Florida Automated Weather Network (University of Florida IFAS): hourly archive, station list, technical page.
   <https://fawn.ifas.ufl.edu/data/fawnpub/hourly_summaries/BY_YEAR/>,
   <https://fawn.ifas.ufl.edu/controller.php/stationsJson/>, <https://fawn.ifas.ufl.edu/tour/fawn_info/>
4. Monroe and others, DOE/SC-ARM/TR-084 (2008). <https://www.arm.gov/publications/tech_reports/doe-sc-arm-tr-084.pdf>
5. Mahmood, Hubbard, Leeper and Foster, "Increase in near-surface atmospheric moisture content due to land use
   changes", Mon. Wea. Rev. 136 (2008), 1554–1561, read in the Internet Archive's copy of the PDF at
   <https://digitalcommons.unl.edu/natrespapers/1055>.
6. Rappin and others, "The Great Plains Irrigation Experiment (GRAINEX)", Bull. Amer. Meteor. Soc. 102 (2021),
   E1756–E1785, the Archive's copy of <https://repository.library.noaa.gov/view/noaa/69248/noaa_69248_DS1.pdf>.
7. Burman, Wright and Jensen, "Changes in climate and estimated evaporation across a large irrigated area in
   Idaho", Trans. ASAE 18 (1975), 1089–1093, a scan. <https://eprints.nwisrl.ars.usda.gov/id/eprint/295/1/338.pdf>
8. Wagner and others, "Observations of the development and vertical structure of the lake-breeze circulation
   during the 2017 Lake Michigan Ozone Study", J. Atmos. Sci. 79 (2022), from p. 1005, the Archive's copy of
   <https://repository.library.noaa.gov/view/noaa/60138/noaa_60138_DS1.pdf>.
9. Stauffer, Thompson and others, "Bay breeze impact on surface ozone at Edgewood, Maryland", a poster.
   <https://science.larc.nasa.gov/wp-content/uploads/sites/147/2022/09/stauffer_poster_hampton.pdf>
10. Lin and Hubbard, "Comparison of ASOS dew point temperatures: HO-1088 and DTS1", AMS 84th Annual Meeting,
    preprint 4.2. <https://ams.confex.com/ams/pdfpapers/70047.pdf>
11. NOAA NCEI, ISD-Lite and the station history. <https://noaa-isd-pds.s3.amazonaws.com/isd-lite/data/>,
    <https://www.ncei.noaa.gov/pub/data/noaa/isd-history.csv>; terms: <https://registry.opendata.aws/noaa-isd/>.
12. Natural Earth, 1:10 m coastline, public domain.
    <https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_10m_coastline.geojson>
13. The project's note [humid-field-vapor-share](humid-field-vapor-share.md), §1, §2, §4 and §5.
