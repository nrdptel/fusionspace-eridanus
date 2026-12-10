# How far one rocket's apogees differ from flight to flight on the same motor

How far apart do one unchanged rocket's logged apogees land when it flies again on the same motor designation,
how much do the project's sourced input spreads explain, and what error is left to a predictor that knew the first
flight exactly? This serves [M2.16](../ROADMAP.md), the next flight from the last one's log
([ADR-370](../decisions/0370-the-2026-11-22-review-the-next-flight-predicted-from-the-last-ones-log.md)), and M2.8's
[apogee ranges](../accuracy.md#how-often-the-apogee-ranges-hold-the-logs), after [lot impulse](hpr-lot-impulse.md)
and [two altimeters](dual-altimeter-spread.md). Read 2026-12-10. A **repeat group** is one rocket flown twice or more
on one designation (delays merged); its **spread** is the sample SD over its mean, pooled as √(Σ(nᵢ − 1)sᵢ² /
Σ(nᵢ − 1)); a pair's SD is its gap over √2. Classes: low A–D, mid E–G, high H and up. **Inference** marks this
note's arithmetic. Trust: good for mid power on one day; thin for high power; low power's groups record no changes.

**In short.**
- **Mid power, one day: about 3.7% (1σ).** At the Team America Rocketry Challenge (TARC) finals, 62 rockets flew
  twice on one designation to one target: gaps a median 2.95% of the pair's mean, pooled SD 3.71% (3.10% on the 14
  whose weight held within 5 g). Copying flight 1 errs by 5.25% RMS (§1).
- **High power: 1.4% to 4.1%, on five rockets.** One Student Launch pair with no change recorded, 1.71%; two
  FlightSketch groups, 1.36% pooled; the private collection's two same-motor pairs, 4.05% (§2, §3).
- **Low power: wider, changes unrecorded.** 221 FlightSketch groups have a median SD of 5.77%; one streamer model on
  Estes B6-4s scattered 2.3% and 5.1% on two days (§3).
- **The sourced inputs predict as much:** 1.6% (high), 3.4% (mid), 3.9% (low) on one day; 3.5%, 4.6%, 5.9% on
  different days. The motor's impulse is 62–94% of that variance; two altimeters' 0.37% under 3% at central values (§4).
- **The floor.** A predictor that knew flight 1 exactly still misses flight 2 by √2σ RMS (2σ/√π ≈ 1.13σ mean
  absolute): about 3.3–4.0% mean absolute for high power on different days. M2.16's synthetic pairs draw none of it;
  after one flight, a 50% apogee range can't honestly be narrower than about ±2.8% at central values (§5).

## 1. Mid power: TARC national finals

Nine finals print each flight's altitude, eight also its motor and weight (2009, 2010, 2014–2019, 2021) [T1, T2]:
905 entries, 1,218 flights with an altitude, 331 rockets flown twice in a day, on E to G motors, mostly F. Scoring
altimeters are approved barometric units; every rules year read allows onboard active control [T3]. In 2009, 2010
and 2014 both flights had one target (750, 825, 825 ft), and only the top 20 or 24 after flight 1 flew again, in
the day's last round [T3]. Of 65 pairs, two with a flight over 20% off are set aside; 62 of 63 kept one designation.

| Same target, same motor | Pairs | Median gap | Quartiles | Pooled SD | Mean h₂ − h₁ |
|---|--:|--:|---|--:|--:|
| All | 62 | 2.95% | 1.23–5.53% | 3.71% | −2.28% |
| No disqualification, weight within 5 g (2010, 2014) | 14 | 1.66% | 0.70–3.40% | 3.10% | −0.12% |

- **Confounds:** 27 of 45 pairs with two weights changed by over 5 g. Only good first flights flew again (1.4% SD
  from target, against 6.3% for all), uncorrelated with the second (r = 0.05): from the gaps' 4.73% SD, a rocket's
  per-flight 1σ is 3.3% (no selection) to 4.7% (flight 1's scatter wholly selected away) (**Inference**).
- **The second round read 2.28% low**, though not on the 14 weight-held pairs. On the 2014 day a nearby airport read
  70 to 76 °F with no trend, and gusts to 21–23 kt [T5]: wind is a candidate, warming isn't shown; neither is sized.
- **Other years:** where flight 2's target moved 25 or 50 ft (2015–2019, 2021), 258 pairs pool to 4.91%, retune
  included; in 2021, when all 100 teams flew twice, 93 pairs pool to 5.50% [T2].
- **Tuned rockets still miss:** over 769 clean first flights, a median 3.23% of the target (90th percentile 10.5%).
  The organizers say finalists typically fly at least 15 test flights and put composite impulse scatter near 1% [T4].

**A course's logs** [H1]: from Harvey Mudd College's E178 raw files (one rocket, one day a group): Estes E12-6, 6
flights, 3.99%; AeroTech F67-9W, 7, 3.52%; AeroTech G69N-P, 6 at 18.2% and 5 on another day at 6.81%. Two
altimeters on 17 flights differ by a median 0.57%, so the scatter is the flights'.

## 2. High power: Student Launch, the private collection, FlightSketch

**Student Launch** [S1]: in reports the [Student Launch apogees](student-launch-apogees.md) and
[weighed-mass](sl-weighed-mass-flights.md) notes cite, 11 vehicles flew one designation two or three times (24
flights), less anomaly, motor-failure and drag-system flights (NC State's 2025 subscale pair flew air brakes [S1]).

| id | Vehicle, motor | Apogees (ft) | SD | Changed between flights, as the report states |
|---|---|---|--:|---|
| U1 | USF 2018 full scale, L1420R | 5,407; 5,278 | 1.71% | ballast not stated |
| C1 | FAMU-FSU 2024, L2200G | 4,251; 4,493; 4,311 | 2.90% | airframe cut 1.5 in, fin repaired |
| C2 | FSU Panama City 2026, L1395 | 4,564; 4,753 | 2.87% | 4.86 lb ballast swapped for bulkheads of equal weight |
| C3 | Same team, subscale, J540R | 4,474.5; 3,863 | 10.4% | bulkheads and structure redone |
| C4 | Toledo 2024, K1000 | 3,840; 3,920 | 1.46% | mass simulator replaced by payload |
| C5 | NC State 2024, L1940X | 4,204; 3,812 | 6.92% | ballast 2.6 to 4.55 lb; two altimeters failed |
| C6 | NC State 2019, L1150R | 3,560; 3,192; 4,102 | 12.7% | fin ballast added; 15° and 33° weathercock |
| C7 | NC State 2015, K805G | 3,345; 3,396 | 1.07% | paint; rail at 85° |
| C8 | NC State 2017, L2200G | 5,091; 5,698 | 7.96% | paint, 0.5 lb lighter, smaller chute |
| C9 | NC State 2021, L1520T | 2,995; 3,087 | 2.14% | main bay lengthened |
| C10 | Explorer Post 1010 2022, J357 | 3,369; 3,513 | 2.96% | 500 g mass replaced by a parafoil payload |

Pages: U1 F18f 67–68, F18w; C1 M24F §5.1–5.2, M24Ad; C2 P26Ad 6–8; C3 P26C 44–45, P26F 96; C4 T24F 73, T24Ad 4;
C5 N24F 151, N24Ad 6, 8; C6 N19f 62, N19a 6, 13, N19p 4; C7 N15f 21, N15p 4 (which recalls 3,250 ft); C8 N17f 51,
N17p 5–6; C9 N21F 100, N21Ad 7; C10 X22F 19, X22PL 2. Pooled (**Inference**): changed **6.96%**, or 3.62% without
C3, C5 and C6, which carry a named cause beyond loading. U1 alone has no change recorded: 1.71%.

- **The private collection** (aggregates only): 67 of its 72 flights not excluded are high power; of 15 rockets
  flown more than once, 4 repeated a designation. Without early deployments, 2 groups (4 flights, one altimeter model
  and lift-off mass each) gap 5.34% and 6.08%, pooled SD 4.05%; with them, 4 groups and 10 flights pool to 9.22%.
- **AerospaceNU's** one same-motor pair (an L805 at two sites, two loggers) gaps 25.5%, SD 18.0% [A1]; kept apart.

## 3. Low power, and FlightSketch's public flights

FlightSketch's public list [F1], all 406 pages: 4,055 flights (ids 1 to 4,823), then 1,094 flight pages. Groups are
uploader + title + a motor parsed from the text, less flights naming a fault (91), pages without an apogee (11), logs
ending at their apogee time (36) and repeat uploads (25): 252 groups, 893 flights, 23 uploaders; gap (max − min)/mean.

| Class (**Inference**) | Groups | Flights | Median SD | Median gap, quartiles | Pooled SD, gaps under 50% |
|---|--:|--:|--:|---|--:|
| Low | 221 | 810 | 5.77% | 10.65% (5.06–23.37%) | 8.74% (202 groups) |
| Mid | 29 | 79 | 5.68% | 8.03% (3.44–16.08%) | 9.46% (28) |
| High | 2 | 4 | 1.34% | 1.62% and 2.18% | 1.36% (2) |

20 groups spread over 50% (likely unflagged faults, or two rockets under one name); one uploader holds 154 groups.
The pages' weather is the upload's, not the launch's, and masses are rarely given: no group counts as unchanged.
A NAR report flew one streamer model on Estes B6-4s five times a day on two days: SD 2.3% and 5.1% of 515.6 and
489.2 ft ([temperature firings](hobby-motor-temperature-firings.md) §6). The course's C6s [H1]: 3 "QC6-5" flights,
0.47%; 6 on C6-5 and C6-7, 7.59%, the C6-5s 755 ft and the C6-7s 675 ft on average; NAR's retests often find a new
lot with a new delay ([budget](repeat-flight-apogee-spread-budget.md) §2.1), so that may be a lot's gap.

## 4. What the sourced inputs predict

The [budget](repeat-flight-apogee-spread-budget.md) multiplies each input's between-flight 1σ by apogee's
sensitivity from a point-mass model and sums the products as a root-sum-square (**Inference**). The motor's impulse
is 62–94% of the variance: firing scatter in a lot (NAR certification sheets: median 2.17% at A–D, 1.30% at E–G,
0.70% at H and up; NAR's 2023–26 retests 5.72% at A–D, 3.53% at E–F) and, across days, a lot change. Next is the
air as a barometer reads it: 10 K warmer raises the true apogee 0.9–2.1% but lowers the reading 1.3–2.5%.

| Class | Same day: range (central) | Different days | Different days, wind and temperature corrected |
|---|---|---|---|
| Low, A–D | 2.35–6.71% (3.95%) | 2.58–8.87% (5.94%) | 2.35–8.06% (5.62%) |
| Mid, E–G | 2.15–5.35% (3.37%) | 2.60–8.71% (4.55%) | 2.13–7.27% (3.91%) |
| High, H+ | 0.49–3.19% (1.61%) | 1.14–7.01% (3.52%) | 0.47–5.58% (2.89%) |

- **Against the measurements:** mid power's 3.71% (3.10% weight held) sits inside one day's 2.15–5.35% but above
  the 1.8–2.9% given by the certification sheets' E–G firing scatter (1.3–2.0%) in place of the retests'
  (**Inference**): ballast, control or wider firing scatter carries the rest. High power's U1 (1.71%) and FlightSketch
  pairs (1.36%) sit inside one day's range, the private pairs' 4.05% inside different days', FlightSketch's low-power
  median SD, 5.77%, near 5.94%. Outside: the course's 0.47%, 6.81% and 18.2%, one NAR day's 2.3% (just under) and
  FlightSketch's mid-power pooled 9.46%.
- **The two named inputs:** 3.56% between two certification tests is 2.5% for one, 1.8–3.8% of apogee at elasticities
  0.73–1.52; two altimeters' 0.37% is 0.26% each, under 3% of high power's one-day variance (**Inference**).

## 5. The floor under a second-flight prediction

Write flight i's logged apogee as μ(1 + c + εᵢ): c persists (a file's mass and drag errors, the altimeter's gain, a
shared lot), εᵢ is independent with SD σ. A predictor given h₁ and the day's conditions errs by ε₂ − ε₁, as c
cancels: RMS √2σ, mean absolute 2σ/√π for normal errors; n earlier flights turn √2 into √(1 + 1/n) (**Inference**).

| Floor, RMS / mean absolute | Low | Mid | High |
|---|---|---|---|
| Same day | 5.6% / 4.5% | 4.8% / 3.8% | 2.3% / 1.8% |
| Different days | 8.4% / 6.7% | 6.4% / 5.1% | 5.0% / 4.0% |
| Different days, wind and temperature corrected | 7.9% / 6.3% | 5.5% / 4.4% | 4.1% / 3.3% |

- **Measured:** copying flight 1 at the TARC finals erred 5.25% RMS (4.38% for the 14), close to the one-day
  mid-power floor (4.8%) with the −2.28% shift added; a median gap of 2.95% against a normal's 3.54% means heavy
  tails. Teams tuned on about 15 flights missed by a median 3.23%; with n = 15 the corrected mid-power floor's
  median is 0.674 × 3.91% × √(16/15) ≈ 2.7% (**Inference**).
- **For `accuracy.second-flight`:** its later flights are high power on other days, with ERA5 weather, so a carried
  fit can't be expected to beat about 3.3–4.0% mean absolute at central values (0.5–7.9% across the range). That is a
  lower bound there: 12 of its 15 rockets flew more than one motor (ADR-370), adding a new motor file's error.
- **For M2.8's ranges:** a flown rocket's 50% range spans at least ±0.674·√2σ: on corrected different days ±2.8%
  (high), ±3.7% (mid) and ±5.4% (low), widths of 5.5%, 7.5% and 10.7% against a median 13.42% for today's runs
  from a file alone ([accuracy](../accuracy.md#how-often-the-apogee-ranges-hold-the-logs)).

## What this suggests

- **M2.16a's synthetic pairs** predict each second flight "with its true impulse and wind" (ADR-370), so they draw
  none of §4's noise. Predicting with the rated impulse and the measured wind, while the truth draws a firing
  scatter (high power 0.5–1.6%) and across days a lot term (to 3%), would put the floor into the check.
- **Print the floor beside `accuracy.second-flight`:** about 3.3–4.0% mean absolute for high power on other days.
- **Compare like with like:** on another day a barometric reading moves 1.3–2.5% per 10 K against the true
  apogee; a second-flight prediction that ignores the day's temperature keeps up to 3.6% of avoidable error.
- **Measurements that would move a number:** weigh one rocket before each of several flights (the mass row is
  assumed); fire two high-power lots (the lot row is a bound); find TARC's flight data for its score-only years.

## Open questions

- **Few high-power repeats with their loading recorded:** U1 and the collection's two. The Rocketry Forum answers
  plain fetches with HTTP 403; its threads need a browser (for example [F3]).
- **Unread:** NAR R&D reports 1358147, 1358185, 1358297, 1358384 and 1358352 on precision altitude (member sign-in)
  [N3]; Apogee's *Peak of Flight* (its robots.txt disallows automated fetches); FAI's sporting code (HTTP 403), so
  FAI S1B results can't be shown to repeat one model on one motor; NARAM 41's results (the cached copy is cut short).
- **TARC:** who flew active control; why round 2 read low; 2011–2013 and 2022–2026 print scores, not altitudes.
- **The budget's assumed rows:** mass and drag change, grain temperature, one altimeter's repeat, wind below K.

## Sources

Read 2026-12-10. Internet Archive copies (`web.archive.org/web/<stamp>id_/<url>`; stamps in brackets).

- **T1** TARC finals results under `rocketcontest.org/wp-content/uploads/`: `2015/08/final_results09.pdf`
  [20190923045929] pp. 1–3, `2015/08/2010results.pdf` [20190923044240] pp. 3–6, `2015/08/TARC_2014_Finals_Results.pdf`
  [20190923044500] pp. 5–7, `2015/07/TARC_2015_Finals_Results.pdf` [20191016224952] pp. 4–7, `2016/05/Finals-2016-
  Results-Web.pdf` [20191016224133] pp. 3–6, `2017/05/TARC-2017-Results-and-Flight-Data.pdf` [20190923045103] pp.
  3–5, `2018/05/TARC-Results-2018-Flight-Data.pdf` [20190923051929] pp. 1–2; and `nar.org/wp-content/uploads/2019/
  05/TARC-2019-Finals-Results.pdf` [20190916001400] pp. 6–7. Cite only.
- **T2** `nar.org/wp-content/uploads/2021/06/TARC-2021-National-Finals-Scores-and-Places-FINAL.pdf`
  [20211021233034] pp. 1–2.
- **T3** Rules: `rocketcontest.org/pdf/2009_rules.pdf` [20080916042533], `2010_rules.pdf` [20090718073027] pp. 2–3,
  `TARC_2014_Rules.pdf` [20130904024814] pp. 4–5; the 2015, 2016, 2018 and 2021 rules on nar.org, PDF p. 5 each.
- **T4** T. Barber, "How to Win the Team America Rocketry Challenge",
  `nar.org/wp-content/uploads/2019/10/TARC-Flight-Testing.pdf` [20200919220838], slides 12, 17.
- **T5** Iowa Environmental Mesonet ASOS service, <https://mesonet.agron.iastate.edu/request/download.phtml>,
  station HWY (Warrenton, VA), 2014-05-10; public domain, credit asked.
- **H1** Harvey Mudd College E178 flight data, <https://pages.hmc.edu/spjut/AdvRoc/FlightData.md.html>, and its
  linked files (no license stated; cite only).
- **S1** Student Launch reports, URLs and file names as in the two notes §2 names: NC State (N15f, N15p, N17f, N17p,
  N19f, N19a, N19p, N21F, N21Ad, N24F, N24Ad; <https://ncsurocketry.org/report-archive/>; its AirbrakesV2 repository's
  issue 91); USF (F18f; F18w, `usfsoar.com/completed-projects/nsl-2017-2018/` [20181014131848]); FAMU-FSU (M24F,
  M24Ad); FSU Panama City (P26C, P26F, P26Ad); Toledo (T24F, T24Ad); Post 1010 (X22F, X22PL). PDF pages unless "§".
- **A1** <https://github.com/AerospaceNU/rocket-flight-data> at `e951b1f`, `flight-data/*/attributes.csv` (GPL-3.0
  data; statistics only).
- **F1** <https://flightsketch.com/flights/?page=1> to `?page=406` and `/flights/<id>/` (no terms; `NOARCHIVE`;
  aggregates only). **F3** <https://www.rocketryforum.com/threads/same-rocket-motor-chute-very-different-decent-
  rates-45-seconds-different.179439/> (HTTP 403).
- **N3** NAR's R&D index, <https://www.nar.org/content.aspx?page_id=22&club_id=114127&module_id=674799>, as cached
  2026-10-17 for [NAR R&D reports](nar-rd-reports.md); reports at `nar.org/docs.ashx?id=<id>` need a member sign-in.
