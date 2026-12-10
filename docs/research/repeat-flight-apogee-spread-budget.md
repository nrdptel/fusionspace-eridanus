# The between-flight apogee budget, input by input

This note sizes, input by input, how far one unchanged rocket's logged apogee should move between two flights on
the same motor designation, for low (A–D), mid (E–G) and high (H and up) power. It is the budget behind [one
rocket's repeat flights](repeat-flight-apogee-spread.md), which compares it with measured spreads and turns it into
a floor for [M2.16](../ROADMAP.md)'s second-flight error. Each input's between-flight 1σ is multiplied by apogee's
sensitivity to it, and the products are summed as a root-sum-square. Read 2026-12-10. **Inference** marks this
note's arithmetic, including every sensitivity, which comes from its own point-mass model. Trust: the motor and air
rows rest on certifier sheets and weather records; the mass, drag, tilt and one-altimeter rows are assumed.

**In short.** The inputs predict a between-flight 1σ of 3.95% (low), 3.37% (mid) and 1.61% (high) of apogee on one
day; 5.94%, 4.55% and 3.52% on different days; and 5.62%, 3.91% and 2.89% once each day's wind and temperature are
known (central values; ranges in §3). The motor's impulse is 62–94% of the variance: its firing scatter within a
lot and, across days, a lot change. Second is the air as a barometric altimeter reads it: a warm day lowers the
reading by more than it raises the true apogee. Wind is third, and only ever lowers apogee.

## 1. The model rockets (Inference)

A two-dimensional point mass, integrated by fourth-order Runge–Kutta in 1–2 ms steps: the 1976 standard
troposphere with a temperature offset at fixed pad pressure; drag on the air-relative speed, C_D rising 60% from
Mach 0.8 to 1.05; a spike-and-sustain thrust curve; mass falling with the impulse delivered; a rail. The barometric
reading is the standard-atmosphere height of the apogee's pressure. Sensitivities are one-sided +1% differences.
Checks: a drag-free constant-thrust climb reaches 409.89 m against the closed form's 409.86 m (burnout height plus
v²/2g), and a constant-density quadratic-drag coast from 100 m/s reaches 397.629 m against (m/2k)·ln(1 + kv₀²/mg),
397.629 m. The eight rockets are invented, one or two per class:

| Rocket | Dry mass, diameter, C_D; motor | Apogee | ∂ln h/∂ln I | ∂ln h/∂ln m | ∂ln h/∂ln C_D | +10 K: true / read |
|---|---|--:|--:|--:|--:|---|
| L1 | 35 g, 25 mm, 0.60; C, 8.8 N·s, 1.85 s | 361 m | 0.87 | −0.19 | −0.53 | +1.81% / −1.60% |
| L2 | 110 g, 42 mm, 0.65; D, 16.8 N·s, 1.65 s | 246 m | 1.05 | −0.43 | −0.47 | +1.59% / −1.82% |
| M1 | 300 g, 41 mm, 0.55; F, 62 N·s, 2.5 s | 561 m | 1.33 | −0.70 | −0.37 | +1.23% / −2.17% |
| M2 | 450 g, 41 mm, 0.50; G, 120 N·s, 1.5 s | 1,051 m | 1.08 | −0.50 | −0.47 | +1.56% / −1.84% |
| H1 | 1.6 kg, 54 mm, 0.50; I, 330 N·s, 1.6 s | 993 m | 1.52 | −1.05 | −0.28 | +0.91% / −2.48% |
| H2 | 5.5 kg, 98 mm, 0.50; K, 1,800 N·s, 2.5 s | 1,814 m | 1.28 | −0.70 | −0.40 | +1.27% / −2.12% |
| H3 | 5.0 kg, 75 mm, 0.45; M, 6,000 N·s, 3.5 s | 7,011 m | 1.11 | −0.22 | −0.63 | +1.49% / −1.91% |
| X | 2.3 kg, 67 mm, 0.45; K, 1,500 N·s, 2.8 s | 3,210 m | 0.73 | −0.10 | −0.53 | +2.10% / −1.33% |

The impulse elasticities, 0.73–1.52, sit inside the 0.6–2.3 that [apogee bias](apogee-bias.md) collects. "+10 K"
is a column of air 10 K warmer at the same pad pressure; 10 K colder mirrors it within 0.15 point. A
standard-atmosphere altimeter reads a climb scaled by T_std/T, 3.4% less per 10 K warmer at 15 °C
([height formulas](altimeter-height-formulas.md) §3), while the true apogee gains only 0.91–2.10%: per kelvin, the
reading falls 0.13–0.25%.

## 2. The inputs

1σ is per flight; the apogee columns run from the input's low end at the lowest sensitivity to its high end at the
highest, in % of apogee. Kinds: C certifier sheets, W weather records, A assumed. Sign: which
way a positive deviation moves the logged apogee. "Days" means any weekend day of the year.

| Input | Input 1σ (kind) | Sensitivity | Low | Mid | High | Sign | Given the day's data |
|---|---|---|--:|--:|--:|---|---|
| Firing, one lot | L 2.7–5.7%, M 2.0–3.5%, H 0.5–1.6% (C) | 0.73–1.52 | 2.3–6.0 | 2.1–4.7 | 0.4–2.4 | + | stays |
| Lot change | L 0–4.3%, M 0–3.8%, H 0–3% (C; H a bound) | 0.73–1.52 | 0–4.5 | 0–5.0 | 0–4.6 | + | stays |
| Burn time, fixed I | L 7–11%, M and H 2–4% (C) | −0.05 to +0.08 | 0.2–0.9 | 0–0.2 | 0–0.25 | ± | stays |
| Grain temp. | a day 2–5 K; days 8–14 K (W, A) | 0.015–0.15%/K | 0.03–2.1 | 0.03–2.1 | 0.03–2.1 | warm + | 3–5 K left |
| Air, as read | a day 1.5–2.1 K; days 8–14 K (W) | §1 | 0.16–2.67 | 0.25–3.63 | 0.16–3.63 | warm − | 0.12–0.33% left |
| Wind | U²: a day 9.5–12.7, days 16–22 (m/s)² (W) | §2.3 | 0.25–1.95 | 0.13–2.82 | 0.12–1.19 | − only | half left |
| Mass | L 1–2%, M 0.5–1.5%, H 0.3–1% (A) | −0.10 to −1.05 | 0.2–0.9 | 0.25–1.05 | 0.03–1.05 | − | if weighed |
| Drag | C_D 0.5–2% (A) | −0.28 to −0.63 | 0.24–1.06 | 0.19–0.94 | 0.14–1.26 | − | stays |
| Launch tilt | 1° (A) | §2.4 | 0.07–0.5 | 0.07–0.5 | 0.07–0.5 | − | if measured |
| Altimeter, one unit | 0.1–0.3% (A) | 1 | 0.1–0.3 | 0.1–0.3 | 0.1–0.3 | ± | stays |
| Early ejection | delay 0.50 s a firing (C) | ≤ g t²/2 | 0–2.0 | 0–0.9 | 0–0.3 | − only | stays |

### 2.1 The motor: firing scatter and lot change

- **One lot, one day.** Of 157 cached NAR certification sheets, 138 print an impulse σ (counted 2026-12-10). As a
  share of the mean: A–D, 30 sheets, median 2.17%, RMS 2.69%; E–G, 75, median 1.30%, RMS 1.97%; H and up, 29,
  median 0.70%, RMS 1.56% [N1]. The 85 H-and-up sheets of [burn-time scatter](hpr-burn-time-scatter.md) §2 give a
  median 0.53%, pooled 1.17%. Some sheets divide σ by n, not n − 1.
- **NAR's 2023–26 retests** print each firing and its lot: 18 sheets, 156 firings, 4 failures under 60% of the
  sheet's median dropped. By a one-way analysis by lot, the pooled within-lot σ is 5.72% for ½A–D (53 degrees of
  freedom) and 3.53% for E–F (54); between lots, on the 16 sheets with two or more lots, a median 4.25% for A–D
  (7 sheets) and 0.00% for E–F (9; RMS 3.83%) [N2]. Lots often coincide with delay variants.
- **High-power lot change is only bounded.** One test's scatter in Tripoli's repeat pairs is 2.5–3.1%
  ([lot impulse](hpr-lot-impulse.md) §2), the mean of about three motors fired years apart; less about 1% of firing
  scatter, that leaves at most 3% for lot and stand. No maker publishes lot data.
- **Burn time at fixed impulse** scatters a median 2% to 4.1% pooled on one H-and-up test day, 7.0% on the C6
  retest and 10.7% on Estes' B4 sheet; apogee moves −0.05% to +0.08% per 1% (§1).

### 2.2 Grain temperature and the air

- **Grain:** per 10 K warmer, burn time falls 1.2–2.2% and impulse rises 0.1–0.8% (test motors; a hobby F set
  0.2%) ([grain temperature](propellant-temperature.md) §2–3). Apogee: 0.015–0.15% per K, warm higher. The grain is
  taken to spread 2–5 K within a day (storage, shade) and as the air across days; with the air known, 3–5 K is left,
  as a 54 mm motor takes 50 min to 3.5 h to follow it (§5–6 there). No black-powder coefficient was found.
- **Air:** hourly reports from four airfields near launch fields (Daggett CA, New Bern NC, Fargo ND and Wichita KS),
  2015–2024, weekends 10:00–15:59 local, 1,028–1,044 days each [W1]. Temperature σ: 1.45–2.09 K within one day's
  window, 4.13–6.60 K within a calendar month, 8.18–14.20 K across the year; density 0.57–0.82%, 1.46–2.84% and
  3.07–5.43%. The true apogee then moves 0.15–0.51%, 0.39–1.75% and 0.83–3.37% (warm higher); the reading
  0.16–0.50%, 0.60–1.65% and 1.02–3.63% (warm lower). With the day's temperature known, the column's error left is
  about 0.9–1.35 K for a reanalysis ([dispersion sigmas](dispersion-sigmas.md) §6): 0.12–0.33% of the reading.

### 2.3 Wind

On one published three-program comparison (a K rocket leaving the rail at 27 m/s for about 9,800 ft), apogee falls
0.28–0.84% at 10 mph and 0.44–2.28% at 20 mph ([OpenRocket wind](openrocket-wind-apogee.md) §2): a loss of
0.014–0.042% per (m/s)². The model, which turns the rocket into the wind at once, overstates that rocket 6–17× at
4 m/s, so it only scales the loss between rockets: 0.026–0.087 (low), 0.014–0.13 (mid), 0.013–0.053 (high). At
the four fields the median wind is 3.1–5.1 m/s in hours at or under 20 mph, the safety codes' limit [S1]; the σ
of U² per flight is 9.5–12.7 (m/s)² within a day and 16.2–22.4 across days. Given the day's wind, about half is
left: the three programs' losses differ up to 3× at 10 mph, and a 2-minute mean at 10 m is not the gust at ignition.

### 2.4 Mass, drag, tilt, the altimeter and early ejection

- **Mass and drag:** no source weighs one rocket across flights; wadding, charges, batteries, repairs and dirt are
  assumed to move dry mass 1–2% (low), 0.5–1.5% (mid) and 0.3–1% (high), and C_D 0.5–2%.
- **Tilt:** dispersion priors use 1° (assumed in 5 of 7 sources, [dispersion sigmas](dispersion-sigmas.md)); Student
  Launch rails are canted 5–10° for the day's wind [S1, PDF p. 10]. One degree of setting error costs 0.07–0.10% of
  apogee near vertical and 0.37–0.53% at a 5° cant (§1's model).
- **One altimeter:** two units on one flight differ by a median 0.37% ([two altimeters](dual-altimeter-spread.md));
  a unit's fixed gain cancels between its own flights, so a same-unit repeat is taken as 0.1–0.3%.
- **Early ejection:** model-motor delays scatter 0.50 s a firing about their type's mean
  ([delays](motor-delay-spread.md)); a charge t seconds before apogee costs at most g t²/2. A delay aimed at apogee
  costs a σ of about 1.4 m, 0.4–0.6% of a 250–360 m flight; aimed 1 s early, about g × 1 s × 0.5 s = 4.9 m, 1.4–2.0%
  (low) and 0.5–0.9% of the mid rockets' 561–1,051 m. Electronic deployment cuts it: 18 of 19 high-power charges
  cost under 0.3% of apogee ([early deployment](early-deployment-bias.md)).

## 3. The sums

| Class | Same day: range (central) | Different days | Different days, wind and temperature corrected |
|---|---|---|---|
| Low, A–D | 2.35–6.71% (3.95%) | 2.58–8.87% (5.94%) | 2.35–8.06% (5.62%) |
| Mid, E–G | 2.15–5.35% (3.37%) | 2.60–8.71% (4.55%) | 2.13–7.27% (3.91%) |
| High, H+ | 0.49–3.19% (1.61%) | 1.14–7.01% (3.52%) | 0.47–5.58% (2.89%) |

The central values come from these picks (apogee 1σ, %; the weather rows by case: a day / days / corrected):

| Pick | Low | Mid | High |
|---|---|---|---|
| Firing; lot change (days only) | 3.7; 4.0 | 3.2; 2.0 | 1.4; 2.4 |
| Burn time; mass; drag | 0.5; 0.5; 0.5 | 0.1; 0.6; 0.4 | 0.1; 0.4; 0.4 |
| Tilt; altimeter; early ejection | 0.2; 0.2; 0.8 | 0.2; 0.2; 0.4 | 0.2; 0.2; 0.1 |
| Air as read | 0.25 / 1.7 / 0.3 | 0.35 / 2.2 / 0.3 | 0.3 / 1.9 / 0.3 |
| Wind | 0.6 / 1.0 / 0.5 | 0.45 / 0.8 / 0.4 | 0.33 / 0.6 / 0.3 |
| Grain temperature | 0.15 / 0.5 / 0.2 | 0.15 / 0.5 / 0.2 | 0.15 / 0.5 / 0.2 |

- **The motor** is 75–90% of the variance on one day, 62–84% across days and 92–94% once wind and temperature are
  known.
- **One lot bought for both days**, corrected: 3.95% (low), 3.36% (mid), 1.61% (high).
- **Not normal:** wind and early ejection only lower apogee, and lot changes are heavy-tailed (lot components to 9%
  in the retests).

## Open questions

- An unchanged rocket's flight-to-flight mass and drag change: no weighing or drag series found; both assumed.
- High-power lot-to-lot impulse: no lot-labeled series above G; the Tripoli bound mixes lot, stand and site.
- Grain temperature at ignition on hobby launch days, and black powder's temperature coefficient.
- One altimeter's repeat across flights: no maker states one; 0.1–0.3% is bounded from above only.
- Weathercock loss below K motors: no published program comparison; scaled here by a model that overstates the one
  checked rocket 6–17×.

## Sources

Read 2026-12-10.

- **N1** NAR S&T motor certification data sheets, 157 PDFs cached from ThrustCurve's links via the Internet Archive,
  static-test blocks (for example Estes B4,
  <http://web.archive.org/web/20241121023719/http://nar.org/SandT/pdf/Estes/B4.pdf>). Cite only.
- **N2** NAR S&T retest sheets, 2023–26, 18 motors, firing tables (for example Estes C6, tested 2024-09-16,
  <https://www.nar.org/docs.ashx?id=1513416>, p. 2). Cite only.
- **W1** Iowa Environmental Mesonet ASOS service, <https://mesonet.agron.iastate.edu/request/download.phtml>,
  stations DAG, EWN, FAR and ICT, 2015-01-01 to 2025-01-01 (temperature, wind, altimeter setting). Public domain,
  credit asked (<https://mesonet.agron.iastate.edu/disclaimer.php>).
- **S1** NASA, *Student Launch 2027 Handbook*, 2026-08-05,
  <https://www.nasa.gov/wp-content/uploads/2026/08/g-739882-2027-sli-handbook-508-aug5.pdf>: PDF p. 10 (rails canted
  5–10°), PDF p. 48 (the high-power safety code's 20 mph limit).
