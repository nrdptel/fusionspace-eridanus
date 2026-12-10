# High-power rockets flown twice on one motor, with their loading recorded

How far apart do a high-power rocket's logged apogees land when it flies again on one motor designation, with each
flight's lift-off mass or ballast on record? [Repeat-flight apogee spread](repeat-flight-apogee-spread.md) §2 had five
such rockets; its [input budget](repeat-flight-apogee-spread-budget.md) sums to 1.6% for one day, 3.5% across days, 2.9%
with wind and temperature corrected. This note adds 20 rockets from Student Launch (SL) reports no note had mined for
repeats, the International Rocket Engineering Competition (IREC) and two other sources, for [M10.3](../ROADMAP.md)'s 50%
ranges and [M2.16b](../ROADMAP.md)'s `accuracy.second-flight`. A **group** is one vehicle flown twice or more on one
designation (delays merged, class H and up); its **spread** is the sample SD of its logged apogees over their mean,
pooled as √(Σ(nᵢ − 1)sᵢ² / Σ(nᵢ − 1)) with Σ(nᵢ − 1) degrees of freedom (df). **Inference** marks this note's
arithmetic. Trust: high on figures (each re-read in a separate pass), medium on pools; §4 rests on a point-mass model.

**In short.**
- **20 more rockets, 44 flights, 24 df:** 15 SL vehicles from 9 teams, 3 IREC test-then-competition pairs and two
  others; 8 give two flights' lift-off masses, 5 as stated. 83 flights read were left out (§1).
- **One day: 0.92% on two pairs** (95% interval 0.48–5.76%), at or under the budget's 1.6%; both pairs moved ballast.
- **Different days: 7.76% pooled** over 17 groups (5.93–11.20%), 9.05% for SL's 12 (6.63–14.27%), most with their
  loading changed, 8 ending at the Huntsville launch week. **IREC's three pairs: 0.97%** (0.55–3.61%).
- **Stated mass and temperature explain most of it:** on the 5 groups giving both for two flights, a point-mass model's
  sensitivities cut the pooled 7.73% to 2.99% (1.86–7.32%), the median group's 6.47% to 0.93% (§4).
- **Launch week stays wide:** corrected the same way, with airport temperatures where none is stated, 4 of 8 launch
  weeks still differ from the flight before by 9.3% to 16.9%, 3 of them low; reports name wind and the rail (§5).
- **So:** one day sits near 1.6%; across days the corrected 2.99% sits at the budget's 2.9%, launch weeks wider. Copying
  the last flight, corrected, erred a mean 3.15% (5 pairs), under the parent's 3.3–4.0% floor; raw, 7.64% (§6).

## 1. Where the groups come from

- **SL reports cached for other notes** (350 PDFs): 10 groups from UAH, Penn State, Cornell, Oregon State, Purdue, USF
  and Georgia Tech [S1]. **SL teams no note had read:** James Madison University (JMU) and Piedmont Virginia Community
  College (PVCC), 5 groups [S2]; none in Georgia Tech 2013, WPI 2020, UCF 2015, PVCC 2018 and 2020, FAMU-FSU 2025–26,
  Colorado State 2025, UH Windward 2013 or USF 2025.
- **Outside SL:** IREC and the Spaceport America Cup, 2024–2026 (412 reports, 303 COTS score rows), gave 3 pairs testing
  on the competition motor [I1, I2]; Harvey Mudd's course data one [H1]; the Wisconsin Space Conference's 44 papers one
  [W1]. RASAero II's repeats are rockets of one kit; FlightSketch (to flight 4,823) and Altimeter Cloud none.
- **One rule for every source:** one vehicle on one designation; no stated rebuild, outside repair or new section
  between kept flights; any drag device or active control stated inactive for that flight, not only planned so. It rules
  out JMU 2023's first flight (rebuilt after a tree landing), Oregon State's launch week (air brake to be restrained;
  the report after is silent), PVCC 2017 (a reaction wheel rolled it after burnout at launch week, off on the test) and
  SDSU at IREC 2026 (its test's air brake, state unstated, then removed).
- **Left out, 83 flights:** 27 drag device or active control, 14 unstated or other motor, 11 partner left out, 11
  rebuilt, repaired or reshaped, 7 motor anomaly, 7 rockets of one kit, 5 changed on purpose, 1 no number. Flagged: A5,
  A7, B5, C2 and C3, motor inferred for a flight (its only stated one); A8, L1500 once, L1115 in its tables.

## 2. The groups

Logged apogees in flight order; SD per group (**Inference**); AT AeroTech, CTI Cesaroni; masses as stated, ( ) marking
this note's derivation; °F as stated, one entry per flight that states it.

| id | Rocket | Motor | Apogees, ft | SD | Mass or ballast, lb | °F | Changed, as stated |
|---|---|---|---|--:|---|---|---|
| A1 | UAH 2018 | AT L1520T | 4,736; 5,080 | 4.96% | 40.0; 40.1 | 80; 35 | nothing named |
| A2 | UAH 2019 | AT L1420R | 5,017; 4,578; 4,600 | 5.23% | 50.1; (53.4); 52.4 | 44; 60 | payload, paint, ballast |
| A3 | Penn State 2018 | AT L1390 | 5,472; 5,008 | 6.26% | ballasted to final; 36.3 | 47 | nothing named |
| A4 | Penn State 2019 | CTI L1355 | 5,361; 5,061 | 4.07% | ballast 0.13; 39.6 | 30 | nothing named |
| A5 | Cornell 2016 | CTI K740 | 5,079; 5,277 | 2.70% | (19.3); 18.5 | 45; 63 | ballast −0.84 lb |
| A6 | Oregon State 2019 | CTI L2375WT | 5,079; 4,415 | 9.89% | ballast 0; 3.58 | 25 | payload, ballast, altimeters |
| A7 | Purdue 2019 | AT L1520T | 4,325; 4,568 | 3.86% | 43.5; 42.5 | 17–31 | −1.0 lb |
| A8 | Purdue 2020 | CTI L1115 | 4,688; 4,601 | 1.32% | ballast 2.5; 3.75 | 36; 47 | ballast; an altimeter |
| A9 | USF 2023 | CTI K780 | 4,007; 4,076 | 1.21% | ballast 0.88; 0 | one day | ballast, main parachute |
| A10 | Georgia Tech 2017, sub | CTI J380 | 3,145; 3,166 | 0.47% | ballast 0.55; 0 | one day | ballast |
| B2 | JMU 2022 | AT L1420R | 5,663; 4,780; 4,009 | 17.18% | (46.8); (51.0); not stated | 63; 56 | ballast, parachutes |
| B3 | JMU 2023 | CTI L1720WT | 4,331; 3,564 | 13.74% | 41.5; 41.59 | 68 | nothing named |
| B4 | JMU 2026 | AT L2200G | 4,502; 3,959 | 9.08% | 59.2; 59.7 | 27; 76 | drogue, avionics added |
| B5 | JMU 2026, sub | AT J800T | 2,244; 2,433; 2,585 | 7.06% | last 18.57 | 26 | altimeters |
| B7 | PVCC 2019 | AT L1420R | 4,895; 5,279 | 5.34% | ballast 4; 48.1 | 58 | UAV left out at launch week |
| C1 | VCU, IREC 2026 | AT M2400T | 11,002; 11,020 | 0.12% | 47.6 design | none | ballast reset planned |
| C2 | ODU, IREC 2025 | AT M1845NT | 9,880; 9,654 | 1.64% | 54 design; ballast 6.6 | 65 | nothing named |
| C3 | UCSC, IREC 2025 | AT M2500T | 10,130; 10,081 | 0.34% | 63.5 design; ballast 3 | none | carbon layups |
| C5 | Harvey Mudd course | CTI J530 | 8,975; 9,860; 9,354 | 4.73% | 4.50 without motor | 71 | none recorded |
| C8 | UW–Washington County | AT I600R | 3,411; 3,267 | 3.05% | none | none | nothing named |

- **Masses:** A2's first is the FRR's weighed 50.095 lbm, its second launch week's 52.4 lb plus the 1 lb of ballast then
  carried (53.1 by the addendum's +3 lb); A3's first assumed (ballasted to final); A5's first adds the 0.84 lb of
  ballast removed to 18.5 lb; B2 adds an L1420R's 10.06 lb [T1] to 36.77 lb weighed without motor, then 4.18 lb of
  ballast; B4's from section tables (FRR total 59.3 lb). Penn State 2019 weighed its motor at 9.8 lb for the test, 10.9
  lb at launch week, and blamed its scale.
- **Readings:** A2's second by StratoLogger (text: 4,570 ft); A8 by the RRC3+ and A9 by the backup RRC3, both times;
  B2's second 4,780 ft (a table: 4,724 measured, 4,780 predicted); B4's first by the secondary; B5's first two from
  plots (±15 ft); B7's re-flight 58 °F (a table: 68); VCU's test 11,002 ft (a table: 11,202); C5 from pressure (header:
  8,931 ft) [H1]; IREC's second flights from scoresheets. Winds 0–15 mph at SL sites, gusts 17; ODU's test 20 mph.

## 3. Pooled spreads

χ² assumes normal scatter with one σ; the bootstrap resamples whole groups, run on five or more (**Inference**).

| Set | Groups | Flights | df | Pooled SD | 95%, χ² | 95%, bootstrap | Median group |
|---|--:|--:|--:|--:|---|---|--:|
| All | 20 | 44 | 24 | 7.37% | 5.76–10.26% | 4.48–10.08% | 4.40% |
| One day (A9, A10) | 2 | 4 | 2 | 0.92% | 0.48–5.76% | not run | 0.84% |
| Different days | 17 | 37 | 20 | 7.76% | 5.93–11.20% | 4.45–10.71% | 4.73% |
| Different days, SL | 12 | 26 | 14 | 9.05% | 6.63–14.27% | 5.20–12.33% | 5.28% |
| IREC, test then competition | 3 | 6 | 3 | 0.97% | 0.55–3.61% | not run | 0.34% |
| Course and college rockets (C5, C8) | 2 | 5 | 3 | 4.24% | 2.40–15.81% | not run | 3.89% |

B5 (two dates unstated) counts only in "All". Without inferred motors, different days give 8.58% (df 16); IREC gives
1.17% with VCU's test at 11,202 ft, 1.01% with SDSU's pair; SL 6.81% without B2 (df 12), 5.52% on the four pairs not
ending at launch week (A5–A8). The six flights §1 rules out would give 7.14% for all, 7.44% across days.

## 4. What the stated mass and temperature explain

A heavier rocket flies lower, and a barometric altimeter reads low on a warm day (it assumes a standard atmosphere
colder than the day's). A constant-thrust point-mass model (ThrustCurve's thrust, burn time and masses [T1], C_D 0.50,
the atmosphere shifted in temperature) sizes both (**Inference**): for SL vehicles of 19 to 52 lb on K and L motors,
apogee falls 1.17–1.45% per 1% more lift-off mass and the reading 2.35–2.57% per 10 K warmer air; for a 54 lb IREC
rocket (C_D 0.45), 0.94% and 2.16%; for the budget's H1–H3, 0.22–1.05% and 1.91–2.48% (its X, 0.10% and 1.33%).
Corrected with −1.2% per 1% of mass and −2.4% per +10 K, on the flights giving both:

| Group | Mass change | Temperature change | Raw SD | Corrected SD |
|---|--:|--:|--:|--:|
| A1 | +0.2% | −25.0 K | 4.96% | 0.93% |
| A2, flights 1–2 | +6.6% | +8.9 K | 6.47% | 0.45% |
| A5 | −4.3% | +10.0 K | 2.70% | 0.63% |
| B4 | +0.8% | +27.2 K | 9.08% | 3.75% |
| B2, flights 1–2 | +8.9% | −3.9 K | 11.96% | 5.39% |
| Pooled, df 5 | | | 7.73% | 2.99% (1.86–7.32%) |

- **How firm:** only A1 and B4 state both masses; A2, A5 and B2 lean on §2's derivations. Over −0.9 to −1.45 per unit
  mass and −2.2% to −2.6% per 10 K the pool runs 2.41–3.85%. Mass alone moves 8 groups from 7.85% to 6.26%, temperature
  alone 6 from 7.08% to 6.10%. Kept, PVCC 2017 would make it 4.23%, JMU 2023's first flight 2.73%.
- **Ground for column:** UAH's "approximately 35 degrees" at its 2018 launch week [S1] matches the Huntsville airport
  only at 7:53 a.m.; from 9:53 a.m. to 1:53 p.m. it read 42–52 °F [M1]. At its mean, 48.4 °F, A1 corrects to 2.19%, the
  pool to 3.12%. Filling unstated launch-week temperatures from that window, 7 groups (15 flights) go from 8.21% to
  5.71% (3.86–10.94%), A3's and B3's launch weeks unexplained (§5). Penn State and PVCC give no date: A4 and B7 take 6
  April 2019, as UAH and Oregon State state; A3 7 April 2018, whose 11–12 kt fits its 15 mph, not UAH's calmer 8th.

## 5. Launch week

SL's scored flight is at Huntsville in April, often warmer than a team's winter tests. Change is from the flight before;
"predicted" is §4's terms, airport temperatures filling those not stated (**Inference**).

| Group | Before → launch week, ft | Change | Predicted | Left over | Cause the report names |
|---|---|--:|--:|--:|---|
| A1 | 4,736 → 5,080 | +7.3% | +5.7% | +1.5% | none |
| A2 | 4,578 → 4,600 | +0.5% | +0.7% | −0.2% | none |
| A3 | 5,472 → 5,008 | −8.5% | +0.9% | −9.3% | 15 mph wind |
| A4 | 5,361 → 5,061 | −5.6% | −5.6%, temperature | 0.0% | motor weighed light at the test |
| B2 | 4,780 → 4,009 | −16.1% | −3.0%, temperature | −13.5% | weathercocked off a shorter, fixed rail |
| B3 | 4,331 → 3,564 | −17.7% | −1.0% | −16.9% | unknown; altimeter 95 min on the pad |
| B4 | 4,502 → 3,959 | −12.1% | −7.5% | −5.0% | 17° pitch into the wind at burnout |
| B7 | 4,895 → 5,279 | +7.8% | −1.9%, temperature | +9.9% | not discussed (UAV left out) |

Only wind is sized: Penn State's simulation at the day's 15 mph gave 4,942 ft, 8.8% under its 5,419 ft for the 7 mph
test day, most of A3's leftover [S1]. Had A4's motor weighed 1.1 lb more at launch week, its leftover would be +3.4%;
A1's is +3.2% at the airport's 48.4 °F, B2's −12.5% at its table's 4,724 ft, B4's −5.2% at 59.3 lb, B7's +8.4% at 68 °F.
Ruled out in §1: Oregon State's launch week (−3.2%, mass only), PVCC 2017's (−10.6%).

## 6. Against the budget and the floors

- **One day:** 0.92% (0.48–5.76%) on two pairs sits under the budget's 1.61% (0.49–3.19%), a loose check at df 2.
- **Different days:** raw 7.76% sits above the budget's 3.52% (1.14–7.01%), IREC's 0.97% below; corrected, 2.99%
  (1.86–7.32%, 5 groups) sits at its 2.89% (0.47–5.58%); with airport temperatures, 5.71%.
- **The second-flight floor:** copying the last flight after §4's corrections erred a mean 3.15% (median 1.31%, 5
  pairs), just under the parent's 3.3–4.0%; uncorrected, 7.64% across days (20), 0.99% at IREC (**Inference**).
- **The 50% range:** ±0.674√2σ is ±2.9% at the corrected 2.99% (±1.8% to ±7.0% over its interval), against the parent's
  ±2.8%; ±0.9% at IREC; ±5.5% with airport temperatures; ±8.6% at SL's raw 9.05% (**Inference**).

## What this suggests

- **M2.16b:** give each second-flight prediction the flown lift-off mass and the day's temperature, which took these
  pairs' median from 6.47% to 0.93%; report its error beside 3.15% (corrected copying) and 7.64% (raw).
- **M10.3's ranges:** ±2.8% fits a repeat flown with known mass and temperature (±2.9% here); others need ±5.5–8.6%.
- **The budget's mass row:** where reports name a loading change, lift-off mass moved a median 3.3% (6 pairs, 0.8% to
  8.9%); the three naming none (A1, A3, B3) moved 0–0.25%, A3's 0 assumed.
- **Measurements that would move a number:** one rocket weighed before each of several flights at one site, temperature
  logged; IREC competition-day temperatures and ballast; launch-week rail angles and weathercock.

## Open questions

- **IREC:** whether ballast changed between test and competition (VCU planned a reset), the competition day's
  temperature, VCU's test (11,002 or 11,202 ft); SDSU's pair returns if its test's air brake stayed shut.
- **Launch week:** the rail angle, length and weathercock behind the 9.3–16.9% leftovers; Penn State's and PVCC's dates.
  The corrections take the ground temperature for the column's; a morning inversion, as A1's may be, breaks that.
- **Not reached:** JMU 2025's FRR and PLAR (Google sign-in); NCSSM's files (404); UAH 2022–26; Notre Dame 2024–26;
  Illinois and Auburn (slides only); USF's 2019 FRR, Penn State's 2017 PLAR, Cornell's 2016 PLAR; Midwest competition
  teams' sites; Battle of the Rockets and UK, Australian and Canadian contests; the Rocketry Forum (HTTP 403, no browser
  here); RocketReviews.com logs (robots.txt); Explorer Post 1010's two 2022 subscale files, a possible pair.

## Sources

Read 2026-12-10. Team, IREC and course documents state no license: cited only, cached under the gitignored `refs/`.
Wayback raw form: `web.archive.org/web/<stamp>id_/<url>`. Pages are PDF page indices.

- **S1** SL reports cached for [student-launch-apogees](student-launch-apogees.md), [sl-strict-rows](sl-strict-rows.md)
  and [as-built-mass-growth](as-built-mass-growth.md) (file names in their sources). A1: UAH 2018 FRR p. 61, PLAR p. 3;
  A2: UAH 2019 FRR pp. 20, 33, 36, addendum pp. 3, 7, 9, PLAR pp. 3–4. A3, A4: Penn State 2018 FRR pp. 39–40, 106, PLAR
  pp. 6–9; 2019 FRR pp. 57, 59, PLAR pp. 6, 9. A5: Cornell 2016 FRR slides pp. 8–9, 14–20, flysheet p. 2. A6: Oregon
  State 2019 FRR pp. 61–62, 70, addendum pp. 7–9, PLAR pp. 7–13. A7, A8: Purdue 2019 FRR pp. 28–29, LRR pp. 5–7; 2020
  FRR addendum pp. 5–6, 8, 10. A9: USF 2022–23 FRR addendum pp. 3–4. A10: Georgia Tech 2016–17 CDR pp. 9, 47, 50–52.
- **S2** JMU, `sites.google.com/view/jmu-rocketry/documents`: 2022 FRR pp. 10, 45, 59–60, addendum pp. 4, 6, PLAR pp. 3,
  6, 8; 2023 FRR pp. 13, 48–51, addendum pp. 6–8, 11, PLAR pp. 5, 7–9, 11; 2026 FRR pp. 6, 77–79, PLAR pp. 4–6, 12, CDR
  pp. 9, 49–55, 205, 207. PVCC, `piedmontlaunch.org/documents/`: 2017 FRR pp. 10, 46, 63–65, PLAR pp. 4–8; 2019 FRR
  addendum pp. 6, 9–10, PLAR pp. 6–7.
- **I1** IREC 2025, `soundingrocket.org/2025-irec.html`: reports of teams 141 (pp. 3–13) and 170 (pp. 3, 8, 38–39);
  `irec2025_final_scoresheet_8-2-25.xlsx`. **I2** IREC 2026, `esrarocket.org/past-irec-events`: reports of teams 49 (pp.
  1, 7, 26, 30, 62) and 93 (pp. 19–24); `esrarocket.org/s/final_scores_ext_7-13.pdf`, ranks 62 and 30.
- **H1** Harvey Mudd College E178 flight data, `pages.hmc.edu/spjut/AdvRoc/FlightData.md.html`, Adventurer J530.
- **W1** Wisconsin Space Conference, `dione.carthage.edu/ojs/index.php/wsc/article/view/237`, pp. 5, 9; CC BY-NC 4.0.
- **M1** Iowa Environmental Mesonet ASOS, HSV (Huntsville, AL), hourly, `mesonet.agron.iastate.edu`; public domain.
- **T1** ThrustCurve.org motor data as carried in the project's `crates/hpr-motor/data/thrustcurve/catalog.json`.
