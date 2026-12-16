# How far IREC's scored barometric apogees read low in June's heat

This note asks how far the apogees ESRA scores at IREC (the Intercollegiate Rocket Engineering Competition) fall
short of the true height on the West Texas launch days, and what that does to the ten IREC pairs in [one flight's fit
for the next](refit-drag-next-flight.md), which take each competition apogee from ESRA's scoresheets. The next-flight
test, [M2.16](../ROADMAP.md) under [ADR-370's rule][adr370], is to be read beside those public figures. It builds on
[a warm day's height error](known-air-height-error.md), [the lapse above a hot field](hot-day-lapse-rate.md),
[altimeter formulas](altimeter-height-formulas.md) and [a GPX beside a barometric log](forum-eggfinder-gpx-vs-baro.md).
Read 2026-12-16. **Inference** marks this note's own arithmetic and reasoning.

**In short: at IREC 2025 and 2026 a scored apogee near 10,000 ft read about 7% below the true height, and that
explains about 5.3 of the 7.0 points by which the IREC pairs' error rose from the test flight to the competition.**

- **What was scored:** in both years a COTS barometric altimeter's own apogee, with no temperature correction and
  no GPS check (§1). At 3,048 m (10,000 ft) above the pad, where the air ran a mean 21 K above the standard
  atmosphere, a reading was 0.933 of the true height in 2025 and 0.926 in 2026 (0.910 to 0.950 by hour and model).
- **The tests** flew mostly in warm air too: seven of ten at k 0.948 to 0.992, two cool (1.010, 1.011), one unknown.
- **Two GPS flights agree.** Near 9 km, barometric ÷ GPS apogee was 0.938 at the 2024 event in New Mexico (0.932–0.940
  predicted from the day's air) and 0.965 on a warm Kansas test (0.966–0.967 predicted) (§4).
- **Corrected** by each flight's k, the IREC rows' median plain error falls from +10.3% to +3.5%, the ratio
  correction's from +7.1% to +1.6%, the rise from test to competition from 7.0 points to 1.7 (−3.3 to +3.4 across
  the k ranges), and the 33 pairs' mean absolute errors from 8.2% plain, 7.0% corrected to 7.0% and 6.2% (§5).

**How sure:** high on the scoring rule and on k at this dry site (hourly HRRR within 0.3 point of 17 Midland
soundings); moderate on each row's k, with no flight hour public (±1.7 points) and two test dates inferred or unknown.

## 1. What ESRA scores, and where

- **The rule.** 2025's rules make a COTS barometric altimeter with onboard storage the official apogee log (v1.6
  §2.5, PDF p. 16), counting its telemetry only if the rocket isn't recovered (§2.8.1.4) [R25]; the design, test and
  evaluation guide (DTEG) excludes SRAD GPS (§4.4.4, p. 12) [D25]. 2026's rules add that the first COTS altimeter read
  out is the official one (§2.5, pp. 13–14) [R26], and its DTEG uses no GPS at all (§4.3.4, p. 13) [D26].
- **None names** a formula, a zero point, a temperature correction or a GPS check. Makers name the standard
  atmosphere and zero at the pad ([altimeter formulas](altimeter-height-formulas.md)), so a score is the reading
  R = H(p_apogee) − H(p_pad), H the 1976 standard's pressure altitude (**Inference**).
- **The site is not at Midland.** Both years launched near Saragosa, Reeves County (31.036 N, 103.540 W; ESRA's
  degrees-minutes-seconds form lies 1.7 km north-northwest), on ground at 901 m (2,957 ft), about 175 km southwest
  of Midland and 163 km from its radiosonde [I25, I26, A26, U]. The 2024 event flew at Spaceport America, New Mexico.
- **The days** (CDT). 2025: June 11 12:00–16:30, June 12–13 07:00–16:30, June 14 to noon [I25]; two teams report a
  storm the day before their launch that disrupted the schedule [MSU, WVU]. 2026: June 17–19 07:00–16:30, June 20 to
  noon [I26, A26]. No flight hour is public; MSU (208, 2025) flew its day's second-to-last launch [MSU].

## 2. How far a reading falls short on those days

A barometric altimeter measures pressure and turns it into height as if the air had the standard atmosphere's
temperatures. Warm air is thinner, so pressure falls more slowly with height: a climb spans a smaller pressure drop
than the standard expects, and the altimeter reads short. The ratio k = R / Z of the reading to the true height Z is
close to the standard's mean temperature over the climb divided by the air's mean virtual temperature.

- **Method.** Z by the hypsometric equation over the hour's profile, with virtual temperature and local gravity.
  Profiles from Open-Meteo's Historical Forecast API at the site: NOAA's HRRR hourly, ECMWF's IFS (0.25°) as a check
  [OM]. Leaving out humidity reads k 0.24–0.55 point high.
- **Check.** At Midland on or next to the launch days, HRRR's k at 3,048 m sits above 17 radiosonde releases' own by
  a mean 0.11 point (at most 0.29), ECMWF's by 0.11 (at most 0.45) [IG]: the corrections may be 0.1 point small.
- **The windows.** 2025's 31 hours: pad +21.0 K above standard (+10.4 to +30.1), k 0.933 at 3,048 m (0.917–0.950),
  0.944 at 9,144 m. 2026's 36 hours: +21.3 K (+11.9 to +32.7), k 0.926 (0.912–0.940) and 0.935. Day means at 3,048 m
  run from 0.946 (June 11) to 0.926 (June 13) in 2025 and from 0.918 (June 17) to 0.936 (June 19) in 2026. Within a
  day k at 3,048 m moves by 0.1 to 1.3 points, at 9 km less: a flight's day alone gives its k to about ±0.7 point.
- **A worked example.** On 2025-06-13 at 15:00 CDT the pad was 30 K above standard and k at 3,048 m was 0.919: a
  true 10,000 ft apogee read 9,190 ft. ODU (team 141) scored 9,654 ft in 2025; at the year's k of 0.933 its true
  apogee was about 10,347 ft, so its 10,800 ft prediction was 4.4% high, not 11.9% (**Inference**).
- **Scaling by the pad's temperature** (R × T_pad / T_std) reads +1.17 ± 0.46% high at 3 km on afternoons (the earlier
  note's warm band: +1.37 ± 0.75%) and 1.3–1.6% low in the morning, a cool pad under a warm column (**Inference**).
- **VCU's 800 ft.** VCU's 2026 report says IREC 2025's barometric data showed "a disparity of ~800 ft" against GPS,
  "corroborated by others", naming no flight [T49 p. 63]. At VCU's own 2025 score of 8,871 ft, the Midland soundings
  of the 2025 days give 444–746 ft: 56–93% of the claim (**Inference**).

## 3. The test flights

No report prints a GPS apogee for its test flight; each test apogee is barometric. Hours are 10:00–16:00 local where
none is printed; HRRR matched 13 same-day soundings within 0.11% of k [UW]. A cold day reads high (k above 1).

| Pair | Test site, date | Device | ΔT (K) | k (range) |
|---|---|---|--:|---|
| 25-157 UTRGV | Seymour TX, 2025-03-22/23 | not named | +9.5 | 0.968 (0.953–0.977) |
| 25-123 IIT | Pence IN, 2025-04-12 | not named | −1.9 | 1.010 (1.003–1.015) |
| 25-141 ODU | Bayboro NC, 2025-03-15, about 12–13 EDT | EasyMini | +3.0 | 0.980 (0.976–0.982) |
| 25-208 MSU | Seymour TX, 2025-03-22 | not named | +10.8 | 0.976 (0.973–0.978) |
| 25-306 Kent State | South Charleston OH, 2025-03-09 | not named | −2.9 | 1.011 (1.004–1.017) |
| 26-030 Lehigh | MDRA field, Maryland, 2026-03-08 | not named | +4.9 | 0.979 (0.976–0.982) |
| 26-049 VCU | Bayboro NC, 2026-03-14, "3 PM EST" | RRC3+, BlueJay2+ | +7.8 | 0.981 (0.980–0.982) |
| 26-093 SDSU | Concord NE, date not found | TeleMega | not known | 1.000 taken (1.000–1.058) |
| 26-098 Tulsa | Seymour TX, 2026-04-25/26 (inferred) | TeleMetrum | +17.1 | 0.948 (0.944–0.960) |
| 26-317 GWU (subscale) | site not printed, 2026-04-11 | not named | +3.9 | 0.992 (0.984–1.001) |

- **Rows** [T25, T26]: UTRGV's site from a news release on the Lone Star Cup [UT]; Tulsa's from its thanks to the
  Tripoli North Texas launch, its date from that club's schedule after April 15–18 ground tests, the May launch in the
  range [TNT]. SDSU names "the cold temperature" among its miss's causes (p. 24); its k stays 1, ranging to 15 K cold.
- **What the predictions assumed.** UTRGV's test prediction used 90 °F at 2,700 ft, "representative of Midland" (p.
  17); MSU's, 85 °F at 2,942 ft (p. 35); GWU's competition one, standard air at Midland (p. 16). Any of these is a true
  height, so each is set against the corrected apogee (**Inference**). VCU's 11,260 ft (p. 27) precedes its 800 ft
  subtraction (p. 63), so it is one too.

## 4. GPS beside barometric apogees

A scan of 294 IREC 2025 and 2026 report texts for both apogees of one flight found three; Melbourne's separate
report holds a fourth. k is predicted from the day's air at each flight's height.

| Team, flight | Site, date | Barometric | GPS | Baro ÷ GPS | k predicted |
|---|---|---|---|--:|---|
| Melbourne, competition | Spaceport America, 2024-06-19 | Blue Raven 9,077.6 m | 9,677.4 m | 0.938 | 0.932–0.940 |
| West Virginia, test | Argonia KS, 2025-03-29 | TeleMega 8,741.9 m | 9,055.0 m | 0.965 | 0.966–0.967 |
| UTEP, test | not printed, 2026-04-18 | TeleMega 2,389.4 m | 2,437.0 m | 0.981 | 0.960–0.973 |
| Maryland, test | MDRA field (inferred), 2024-12-08 | Blue Raven 5,802 ft | 5,803 ft | 1.000 | 0.996–1.002 |

- **Pages:** Melbourne's 2025 report p. 13 [T216] (ESRA scored that Blue Raven's 29,782 ft [E24]); West Virginia's pp.
  73–78, 20:46 UTC at Mach 1.6 [T410]; UTEP's pp. 55–56 [T202]; Maryland's p. 99 [T405]. k from GFS, ECMWF, soundings.
- **What it shows.** Divided by k, the two deep flights land within 0.6% of GPS, from gaps of 6.2% and 3.5%. UTEP
  lands 0.8–2.2% above GPS, its site and hour unknown; GPS noise of 5 m, 27 m at worst ([GNSS apogee
  height](gnss-apogee-height-error.md)), is up to 1.1% at 2.4 km. Maryland's 1 ft match is tighter than GPS noise.
  West Virginia's 550 m/s is past the 500 m/s u-blox states for its M8 class, so its fix was likely regained in the
  coast (**Inference**). Four reports give a GPS apogee alone [T25, T26].

## 5. The refit note's IREC rows, corrected

All **Inference**. Each competition apogee is divided by its k (§2: the window mean at its own height; MSU's late-day
hours), each test apogee by its own (§3), so a ratio error moves by k_comp / k_test; spans enter at their midpoint.
The earlier note's scripts, which reproduce its figures exactly, give the rest. Errors in %, before → after:

| Pair | k test | k comp | Test error | Plain | Ratio | Rise |
|---|---|---|---|---|---|---|
| 25-157 UTRGV | 0.968 | 0.932 | +39.0 → +34.6 | +33.6 → +24.5 | −3.9 → −7.4 | −5.4 → −10.0 |
| 25-123 IIT | 1.010 | 0.932 | +0.7 → +1.7 | +23.4 → +15.0 | +22.5 → +13.0 | +22.6 → +13.3 |
| 25-141 ODU | 0.980 | 0.933 | +1.6 → −0.5 | +11.9 → +4.4 | +10.1 → +4.9 | +10.3 → +4.9 |
| 25-208 MSU | 0.976 | 0.943 | 0.0 → −2.4 | +8.7 → +2.6 | +8.7 → +5.1 | +8.7 → +4.9 |
| 25-306 Kent State | 1.011 | 0.934 | +4.1 → +5.3 | +5.7 → −1.2 | +1.6 → −6.2 | +1.6 → −6.5 |
| 26-030 Lehigh | 0.979 | 0.926 | 0.0 → −2.1 | +17.4 → +8.8 | +17.4 → +11.1 | +17.4 → +10.9 |
| 26-049 VCU | 0.981 | 0.928 | −0.2 → −2.1 | +2.2 → −5.2 | +2.4 → −3.1 | +2.4 → −3.1 |
| 26-093 SDSU | 1.000 | 0.927 | +4.0 → +4.0 | +17.5 → +8.9 | +13.0 → +4.7 | +13.5 → +4.9 |
| 26-098 Tulsa | 0.948 | 0.927 | 0.0 → −5.2 | +0.5 → −6.9 | +0.5 → −1.8 | +0.5 → −1.7 |
| 26-317 GWU | 0.992 | 0.927 | −3.7 → −4.4 | +1.6 → −5.8 | +5.5 → −1.5 | +5.3 → −1.4 |

| Figure | As scored | Corrected | Across the k ranges |
|---|---|---|---|
| IREC plain: median (mean absolute) | +10.3% (12.3%) | +3.5% (8.3%) | +2.4% to +4.8% (7.9–8.9%) |
| IREC ratio: median (mean absolute) | +7.1% (8.6%) | +1.6% (5.9%) | −3.3% to +3.5% (5.9–6.0%) |
| IREC rise, test to competition: median | +7.0 points | +1.7 points | −3.3 to +3.4 points |
| 33 pairs: mean absolute, plain and ratio | 8.2%, 7.0% | 7.0%, 6.2% | 6.9–7.2%, 6.2–6.3% |
| Ratio less plain (95% interval) | −1.2 (−4.1 to +0.7) | −0.8 (−3.0 to +0.8) | −0.7 to −1.0 |
| Slope of the later error on the earlier (95%) | 0.69 (0.31 to 0.89) | 0.64 (0.39 to 0.93) | 0.61 to 0.67 |
| 10 full pairs: mean absolute, plain and fitted | 15.1%, 11.7% | 14.2%, 11.0% | 13.9–14.4%, 10.8–11.2% |

- **The competition side does it.** Correcting only the competition apogees takes the median rise to +0.2 points;
  the tests' own warm air gives back 1.5. The ranges put both flights' k at the ends that move the errors most.
- **The IREC rows now look like the others.** Four of ten plain errors are negative (none before), and the medians
  sit near Student Launch's +3.4% plain and +0.6% ratio. The tally stays 5 better, 2 worse, 3 unclear, but ODU and
  Kent State turn worse, GWU and Tulsa better. UTRGV's fit, which carried its test's miss, misses by +1.7%, not +9.2%.
- **The open rows barely move it.** SDSU's test 5 K cold puts the median rise at +0.8, 15 K cold at −1.3. Tulsa's May
  date, GPS sources for IIT's and Lehigh's tests, or Lehigh's 8,561 ft from its news (scored 8,522) change no median.

## What this suggests

- **Quote the corrected figures** where the refit note's are carried: its §2 and §5, and the SOON idea on carrying
  part of a miss, which cites 7.0% against 8.2% and the slope of 0.69 (now 6.2%, 7.0% and 0.64).
- **Read a scored apogee as its altimeter read the air.** HPR Sim compares a log with its altimeter's reading ([log
  readings](../physics/log-readings.md)); a scoresheet pair needs the site's hourly profile too (HRRR here). Most IREC
  hours lie past the 15 K that the log bound covers ([a day past 15 K](../physics/log-readings.md#a-day-past-15-k)).
- **Two flights near 9 km logged both heights** in warm air and match the reading model within 0.6%: their logs, if
  they can be had, would test [pressure altitude](../physics/atmosphere.md) against flight data.
- **Record the day and hour** of any later pair flown in heat: the day alone narrows k from ±1.7 to ±0.7 points.

## Open questions

- **Flight days and hours** for the ten teams (an ESRA flight log, or the livestream's timestamps); the storm's date.
- **Tests:** SDSU's date; Tulsa's exact date; GWU's subscale site and which of two flights gave 6,761 ft; which
  device gave six of the test apogees; MDRA's field coordinates (its site refused plain fetches).
- **GPS cases:** Melbourne's GPS device and hour; UTEP's site and hour; the Featherweight tracker's altitude source;
  VCU's "others"; Houston's 2026 flight-test figures, in an archive too big to re-fetch.
- **The other 23 pairs** (Student Launch, Bluewren, forum flyers) carry their own day's air, not corrected here.

## Sources

Read 2026-12-16. Team reports state no license: cited by team and PDF page only, cached under the ignored `refs/`.

- **R25** IREC Rules and Requirements v1.6, CC BY 4.0,
  <https://www.soundingrocket.org/uploads/9/0/6/4/9064598/irec_rules_and_requirements_document_v_1.6_.pdf>;
  **R26** 2026 v1.0, <https://www.esrarocket.org/s/IREC-Rules-and-Requirements-Document-2026-v10.pdf>.
- **D25** IREC DTEG v1.1.6, <https://www.soundingrocket.org/uploads/9/0/6/4/9064598/2025-irec_dteg_v1.1.6_02-14-25.pdf>;
  **D26** 2026 DTEG, CC BY 4.0, Internet Archive copy of <https://www.esrarocket.org/s/2026-IREC-DTEG-V10-10-15-25.pdf>.
- **I25** IREC IMS rev. 2025-D (archived),
  <https://www.soundingrocket.org/uploads/9/0/6/4/9064598/irec_ims-20250322.pdf>; **I26** 2026 IMS V1.1 (archived),
  <https://www.esrarocket.org/s/2026-IREC-IMS-2026-V11-1.pdf>; **A26** the 2026 agenda,
  <https://www.esrarocket.org/s/IREC-2026-Agenda-at-a-Glance-without-TSC.pdf>.
- **E24** ESRA's 2024 master scores, <https://www.soundingrocket.org/2024-sa-cup.html>; 2025 and 2026 as in [the refit
  note](refit-drag-next-flight.md#sources). **T25, T26** the reports linked from
  <https://www.esrarocket.org/past-irec-events>: the pair teams' as in the refit note; **T410** West Virginia, **T405**
  Maryland (2025); **T202** UTEP, **T49** VCU (2026); **T216** Melbourne's 2025 report, Google Drive file
  `18GaLbGtIHv3Wl2qTPgC4HkdHBf9NtaMu`, as in [IREC 2025 COTS reports](irec-2025-cots-reports.md).
- **MSU** *The Reflector* (Mississippi State), 2025-07-21, "MSU Space Cowboys soar at the International Rocket
  Engineering Competition despite weather setbacks", story 34922 at <https://reflector-online.com/>. **TNT** Tripoli
  North Texas, <https://tnt2.clubexpress.com/>, and its data sheet.
  **WVU** <https://experimentalrocketry.orgs.wvu.edu/launch-reports/2025/06/29/irec-2025>. **UT** UTEP News, April
  2025, <https://www.utep.edu/newsfeed/2025/april/utep-earns-top-prize-at-premier-texas-rocketry-competition.html>.
- **OM** Open-Meteo Historical Forecast API, <https://historical-forecast-api.open-meteo.com/v1/forecast>, CC BY 4.0:
  NOAA HRRR and GFS, ECMWF IFS 0.25°. **IG** NOAA NCEI IGRA 2.2, Midland (72265) and Dodge City (72451). **UW**
  University of Wyoming upper-air archive, <https://weather.uwyo.edu/wsgi/sounding>. Surface checks: the Iowa
  Environmental Mesonet's ASOS service and NOAA ISD. **U** USGS Elevation Point Query Service, 1 m 3DEP.

[adr370]: ../decisions/0370-the-2026-11-22-review-the-next-flight-predicted-from-the-last-ones-log.md
