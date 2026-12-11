# Whether a drag fitted on one flight predicts the next

Does a drag coefficient (Cd), drag scale or apogee factor fitted to one flight of a rocket make the next flight's
predicted apogee better, on another motor or another day? This serves [M2.16](../ROADMAP.md), which will score HPR
Sim's carried drag scale against the plain prediction and a ratio correction ([ADR-370: its rule, fixed before any
fit][adr370]). It builds on [Student Launch apogees](student-launch-apogees.md), [repeat-flight apogee
spread](repeat-flight-apogee-spread.md) and [flight-derived drag](flight-derived-cd.md). Read 2026-12-10.

**In short: in public pairs, a correction carried from one flight beat no correction about as often as a coin
toss, and left a mean absolute error of 7–12% on the next flight, against the 3.3–4.0% floor.** Ten later flights
state a plain prediction, one fitted to an earlier flight of the same rocket, and a measured apogee: the fit was better
in 6, worse in 3, unclear in 1 (sign test p = 0.51), mean absolute error 15.1% plain and 11.7% fitted. A ratio
correction (the later flight's plain apogee times the earlier one's measured ÷ plain) was better in 17 of 33 pairs,
worse in 13 (p = 0.58), 8.2% plain and 7.0% corrected. The later flight's plain error follows the earlier one's with
a slope of 0.69 (95% interval 0.31 to 0.89): carrying the whole miss overcorrects (**Inference**). Two of the three
largest fitted misses carried a subscale's drag to its full scale. A motor change's effect can't be told (12 of 19
same-motor ratio pairs improved, 5 of 11 others); the two pairs whose later flight reached about Mach 1 both improved.
**How sure:** high on each number (re-read in a separate pass, but five rows from an earlier note); low on any rate.

## How the pairs were read

- **Error** = predicted ÷ measured − 1 (positive = high). **Measured:** the primary altimeter, raw as reported;
  IREC's from ESRA's scoresheets [E25, E26], which score a barometric log [E25r]. Pages are PDF page indices.
- **S** is the flight fitted to, **L** the flight predicted. **FF:** one vehicle and motor; **FM:** another motor;
  **SF:** a Cd or factor carried across vehicles (a subscale to its full scale, or earlier seasons' rockets).
- **A full pair** gives, for one L, a plain prediction (the tool's own drag), a fitted one and the measured apogee.
  **A ratio pair** gives S's plain and measured apogees and L's plain one, so P_plain(L) × measured(S) ÷ P_plain(S)
  follows (**Inference**). **A half pair** has a fitted prediction, no plain one. Better or worse compares absolute
  errors; a straddling range, or an S miss without its sign, is unclear (its midpoint in medians). Sign tests are exact.
- **Searched:** Student Launch reports beyond the earlier note's ten teams (seven gave rows); the IREC 2025 and 2026
  reports (289 of 295 with text, two more linked from letters) by keyword scans, each hit read [I25, I26]; two papers
  [G26, G23]; 8 *Peak of Flight* issues [P]; 112,664 Rocketry Forum posts, via Common Crawl [F]; 4 TARC documents [T].

## 1. Ten later flights with both predictions

| Id | Later flight L, motor | Kind | What S gave the fit | Plain | Fitted | Flags |
|---|---|---|---|--:|--:|---|
| A1 | UAH 2017 launch week, L2200 | FF | Cd 0.438, two flights | +4.9% | +3.0% | two tools |
| A2 | UAH 2018 VDF, L1420 | SF | subscale, coast | −0.4% | −21.2% | plain run after; two tools |
| A3 | UAH 2018 launch week, L1520 | FM | Cd 0.30 from the VDF | +1.0% | +0.7% | two tools; fins cut |
| A4 | JMU 2026 launch week, L2200G | FF | VDF coast Cd 0.44 | +21.4% | +14.8% | plain at CDR mass |
| A5 | JMU 2026 re-flight, L1940X | FM | the same Cd 0.44 | +46.3% | +21.2% | as A4; fit after |
| A6 | NC State 2022 subscale | SF | ×0.85, earlier seasons | +17.8% | +0.1% | printed after |
| A7 | Notre Dame 2020 VDF | SF | CFD and subscale Cd | −2.0% | −11.1 to −1.6% | unclear |
| A8 | Toledo 2026 VDF | SF | subscale Cd 0.81 | −20.9% | −31.7% | cardboard to fiberglass |
| B1 | UTRGV, IREC 2025, M6000ST | FF? | ×0.82, the test's miss | +33.6% | +9.2% | masses differ |
| C1 | A flyer's rocket, H165R | FM | ×0.90 by hand, G80T | +2.4% | −8.8% | posted after |

Pages: A1 [U17f pp. 53, 71; U17p p. 4]; A2 [U18c pp. 31, 40; U18f pp. 51–52]; A3 [U18f pp. 11, 54–56; U18p p. 3];
A4, A5 [J26c p. 17; J26f pp. 50, 52, 79; J26a pp. 3, 10, 13; J26p pp. 4, 6, 10]; A6 [N22C pp. 33–34, 48–49]; A7
[D20c pp. 89–90; D20f p. 95]; A8 [T26c pp. 51, 59–60; T26f pp. 99, 106–107]; B1 [I25-157 pp. 16–18; E25]; C1
[F-chute post 209].

- **Like for like** (one tool and mass, or the team saying only the drag differs: A1, A6, A8, B1, C1): 3 better, 2
  worse; median absolute 17.8% plain, 8.8% fitted. A2, A3 and A7 set one tool's own drag beside another's fit; A4 and
  A5's plain runs use the lighter CDR mass, which flatters the fit. By kind: FF 3 better of 3, FM 2 of 3, SF 1 better,
  2 worse, 1 unclear. Plain misses over 10%: 4 of 5 better; under 10%: 2 better, 2 worse, 1 unclear.
- **Where the fit carried, the cause of S's miss stayed.** UTRGV put its test flight's 18% shortfall down to rough
  surfaces and fillets and scaled its competition prediction by it [I25-157 p. 18]. NC State's ×0.85 came from
  RockSim over-predicting earlier seasons' rockets by 14–19% [N22C pp. 48–49].
- **Where it failed, S differed from L.** Toledo carried a cardboard subscale's Cd 0.81 (OpenRocket's own: 0.615) to
  a fiberglass full scale whose own flight fitted 0.29 [T26c p. 51; T26f pp. 106–107]. UAH set OpenRocket's Cd to
  0.48 from a subscale whose coast gave 0.56; RASAero II's own 0.34 came within 0.4% [U18c p. 31; U18f p. 52].
- **The earlier note's refits:** A6–A8 now have a plain value; its −1.6% for Notre Dame is the top of a range. NC
  State 2015's OpenRocket table by wind may hold the test flight's data, so it stays a half pair [N15f pp. 28, 37].

## 2. Thirty-three ratio corrections

| Source | Pairs | Plain: median (median abs.) | Ratio: median (median abs.) | Better / worse / unclear |
|---|--:|---|---|---|
| Student Launch, one airframe [S] | 12 | +3.4% (5.2%) | +0.6% (5.2%) | 8 / 4 / 0 |
| IREC 2025–26, test to competition | 10 | +10.3% (10.3%) | +7.1% (7.1%) | 5 / 2 / 3 |
| Bluewren, six tools [G26] | 6 | −1.0% (3.1%) | +0.6% (2.1%) | 3 / 3 / 0 |
| Rocketry Forum flyers [F] | 5 | −0.4% (2.4%) | −3.8% (4.3%) | 1 / 4 / 0 |
| All | 33 | +2.4% (4.5%) | +0.8% (5.0%) | 17 / 13 / 3 |

- **On average a small gain, not shown:** mean absolute error 8.2% plain, 7.0% corrected, a difference of −1.2
  points (95% interval −4.1 to +0.7; **Inference**: 5,000 bootstrap resamples of 28 clusters, Bluewren's as one).
- **Most of L's miss is new at L.** The plain error moved from S to L by a median 5.4 points either way, against a
  median 2.4% absolute error at S (**Inference**). At IREC it rose a median 7.0 points from the test flight to the
  competition: every test flew elsewhere, every competition flight at the event in June [I25, I26].
- **About two-thirds of a miss repeats.** S's and L's plain errors correlate at 0.60 (95% interval 0.16 to 0.81;
  rank correlation 0.54), and L's follows S's with a slope of 0.69 (0.31 to 0.89) (**Inference**, same bootstrap).
  A full carry also carries S's own scatter: it helps when the miss is large and repeats, and hurts when it is small.
- **Bluewren** (University of Sydney) flew a test on an O3400 at 575 m/s (1,886 ft/s), then the 2022 competition on
  an N3301 at 549 m/s (1,801 ft/s); six tools' runs of both are tabled [G26 Tables 1–2, p. 6]. Each tool's error moved
  by −1.4, +0.8, +0.3, −3.0, +7.6 and +15.2 points; RASAero II's ratio +18.3%, its plain −1.8% (**Inference**).
  The drag set that matched the test better did worse at the competition [G26 pp. 7–8], in the 2023 paper too with
  the other set winning the test (0.34% against 1.64%, then 0.85% against 0.26%) [G23 Table 4, p. 11].
- **Rows:** Student Launch [S] (four from the earlier note's rows, not re-read); IREC teams 123, 141, 157, 208, 306
  (2025) and 30, 49, 93, 98, 317 (2026) [I25, I26; E25, E26]; flyers' threads [F-alt, F-sim, F-phoenix, F-chute].

## 3. When the motor, the vehicle or the speed changes

- **The pairs can't separate it.** Full pairs: FF 3 of 3 better, FM 2 of 3, SF 1 of 4. Ratio pairs: same motor 12
  better, 7 worse, 2 unclear; another motor or vehicle 5 better, 6 worse, 1 unclear (six of these 12 are Bluewren's
  tools), the plain error moving a median 6.4 points between flights against 5.4 on one motor (**Inference**).
- **Two pairs reach about Mach 1 on the later flight only; the ratio helped both.** Kent State 2025's test flew 1,090
  ft/s, its competition flight was predicted at Mach 1.04: +5.7% to +1.6% [I25-306 pp. 10, 51]. A flyer's K520 then
  K570 simulated about Mach 0.91 then 1.0 (**Inference**): −4.5% to −3.8% [F-alt]. Bluewren and MSU were supersonic
  both times; Student Launch stays subsonic.
- **Mechanisms.** OpenRocket's guide warns that a whole-rocket Cd tuned on a small motor can mislead on a larger one
  (friction dominates at low speed, pressure and base drag grow with speed) and advises adding a constant to the
  stage's Cd, which it says makes later simulations on other motors more accurate; it shows no measurement [O1]. A
  back-tracked Cd absorbs the motor too (*Peak of Flight* 303 works one giving 75 N·s against its file's 80 [P303 p.
  2]): a weak motor makes the Cd read high and the next flight predict low (**Inference**). On RASAero II's two
  comparison rockets flight-derived over predicted drag ran 0.84–0.88 below Mach 1, 0.90–0.95 above (one rocket's
  0.85–0.97 overlapping) ([flight-derived drag](flight-derived-cd.md) §4): a subsonic scale near 0.86 sets supersonic
  drag 4% to 10% low (11% low to 1% high at the extremes), so the prediction likely reads high (**Inference**).
- **One rocket's drag, flight to flight.** A TARC team back-tracked a Cd for each of eight flights; carried to the
  next flight it was off by a median 3.7% on one motor (RMS 5.9%, five pairs), and by 22.7% and 4.7% across the
  change to and from an F42T [F-tarc] (**Inference**). Tulsa's test accelerometer gave Cd 1.37, which the team
  dropped: it peaked at 4.59 g against about 13 g expected [I26-98 p. 37].

## 4. Fitted predictions with no plain twin, and what tools claim

- **20 fitted-only predictions** (15 Student Launch, 5 hobby) missed by a median absolute 4.2% (−17.7% to +23.3%),
  mostly one airframe flown again; reports print both values mostly when a fit moved the prediction a lot
  (**Inference**). A drag curve fitted to I65, J180 and J145 flights predicted a K185 flight 9.6% low [P656 pp. 9–15].
  IREC 2025's submitted predictions (method unstated) beat the report's plain value in all five pairs [E25].
- **No tool states how well a fit carries to the next flight.** Apogee's newsletters work a Cd out of one logged
  flight's coast, prefer that to back-tracking and expect better later predictions [P651 p. 5; P-N54 pp. 16–17];
  RockSim-Pro (a Cd against Mach from accelerometer data) and OpenRocket take a Cd override [P666 pp. 7–8; O2];
  RocketPy's `FlightComparator` fits nothing [R1]; a planner's tuning [L1] and a site's 5–15% claim [A1] show none.

## 5. Reading M2.16b's rows against these

- **The reference.** `accuracy.second-flight` is a mean absolute error over rockets. Beside the 3.3–4.0% floor left
  to a predictor that knew the first flight exactly ([repeat-flight apogee spread](repeat-flight-apogee-spread.md)
  §5), public carried corrections left 11.7% (10 fits; 15.1% plain on the same flights) and 7.0% (33 ratios; 8.2%
  plain), medians 9.0% and 5.0%, and beat no correction in 6 of 9 and 17 of 30 decided pairs.
- **What would count as better:** beating the plain prediction on most of M2.16's 15 rockets. These pairs fit the
  apogee alone, often across scale, with hand-set masses; HPR Sim's fit reads the log to apogee, solves the impulse
  and the mass apart and pulls each toward a stated value, shrinking the scale ([the fit](../physics/flight-fit.md)).

## What this suggests

- **Cite the public figures beside the floor** on `accuracy.second-flight` when M2.16b lands, as other tools' fits.
- **A partial carry is worth a synthetic test.** The slope of 0.69 says to carry about two-thirds of a miss: a ratio
  raised to a fixed power, or a tighter prior on the fit, could be tried on M2.16a's synthetic pairs, the fraction
  fixed before any record of the collection is read (ADR-370's predictions-first rule).
- **Mark a change of finish or material.** ADR-370 counts pairs apart when outer shapes differ; cardboard against
  fiberglass, or a repaint [J26p p. 17], changes drag, not shapes: the files' surface finish could join that test.
- **Print the change in the plain error from S to L** beside the rows: it bounds what any carry can remove (public
  median 5.4 points). **Mach crossings rest on M2.16a's synthetic pairs** past Mach 0.8: only two public pairs reach
  Mach 1, barely. The RASAero rockets give the likely sign: a subsonic scale carried supersonic predicts high.

## Open questions

- **Unreached:** a Rocketry Forum thread on tuning a simulation to one flight and checking it on another motor (HTTP
  403, no Common Crawl capture); JMU's 2024–25 FRR and PLAR (a Google sign-in); Vanderbilt's reports after 2016;
  three image-only IREC 2026 reports; IREC 2019–2024 reports on team sites; NAR's member-only NARAM-60 report.
- **No published case fits drag on each of two motors of one vehicle,** or at two top speeds, so how far a fitted
  scale moves with the motor is unmeasured beyond the TARC rocket.
- **IREC's barometric apogees:** VCU says IREC 2025's read about 800 ft below GPS [I26-49 p. 63]. If so, the IREC
  plain errors here read about 8 points high; one team's claim, unbounded. MSU's and Lehigh's test misses are printed
  without a sign, and VCU gives its test apogee as 11,002 ft in its text, 11,202 ft in a table [I26-49 pp. 30, 62].

## Sources

Read 2026-12-10. Team reports and forum posts state no license: cited only, cached under the ignored `refs/`.

- **U** UAH, `https://chargerrocketworks.files.wordpress.com/`: U17f `2018/03/sl_uah_2016-2017_frr.pdf`, U17p
  `2017/11/sl_uah_2016-2017_plar.pdf`, U18c, U18f, U18p `2017/11/uah-2018-{cdr-document,frr-report1,plar-report}.pdf`.
- **J** JMU 2025–26, Drive files at <https://sites.google.com/view/jmu-rocketry/documents>: J26c (CDR)
  `1ikH2f6b5Sz9R6h3yPgf001cUOKk1KNlV`, J26f (FRR) `1eeNLVkzq46EpDHZDjyb8nbZq8Wn5zamz`, J26a (addendum)
  `1IJH5v46bvvn0koD_c00Xs5iOTUi_NHO1`, J26p (PLAR) `1xFcCdjA4H2hCGZVvHzmRHWSQV8s-v0wZ`.
- **N, D, T26** NC State, `https://ncsurocketry.org/wp-content/uploads/`: N15f, N15p `2019/09/2015_tacho_lycos_{frr,
  plar}.pdf`, N22C `2022/01/north-carolina-state-university-2022-cdr-report.pdf`. Notre Dame 2019–20 CDR (D20c), FRR
  (D20f), <https://seniordesign.ee.nd.edu/2020/Design%20Teams/rocket/docs/>. Toledo 2025–26, Drive files from
  <https://www.utrocketry.club/projects/nasa-usli-2026>: T26c `1AXwQjvlWpaoPAtEbah3mWO7fZOqbjb0Z` (CDR), T26f
  `1ezggOFl7_czPKkV9FN4CmcrxDhjLwqZP` (FRR).
- **S** The other pairs' reports: Oregon State and Purdue 2018–19 as in [strict rows](sl-strict-rows.md) (its sources
  1, 3); River City, `https://www.rivercityrocketry.com/documents/<season>/reports/`; JMU 2022–23, Drive
  `1sfAaVa_ir2uv7LN21dgORl-vvJkOd226`, `125GUyaAJTMu_P8opfxFk_Yzscx57bHeB`; PVCC, `http://www.piedmontlaunch.org/
  documents/<year>.php`; UAH 2019, NC State 2017, 2021 and 2024 on the sites above; Vanderbilt and Cornell 2016 via
  the Internet Archive; USF, FSU Panama City, Toledo 2024 as in [Student Launch apogees](student-launch-apogees.md).
- **I25, I26** ESRA's 2025 "Technical Documents" and 2026 "Technical Reports" folders, linked from
  <https://www.esrarocket.org/past-irec-events>, cited by team and page; facts only, some pages marked proprietary.
  **E25** the 2025 final scoresheet, <https://www.esrarocket.org/s/irec2025_final_scoresheet_8-2-25.xlsx>; **E26**
  the 2026 final scores, <https://www.esrarocket.org/s/final_scores_ext_7-13.pdf>; **E25r** IREC Rules v1.6, §2.5,
  p. 16, <https://www.soundingrocket.org/uploads/9/0/6/4/9064598/irec_rules_and_requirements_document_v_1.6_.pdf>.
- **G26** M. Galletly, W. Giang, S. Mouhaiche, D. Verstraete, *Aerospace Sci. Technol.* 173, 111758 (2026), CC BY 4.0,
  <https://doi.org/10.1016/j.ast.2026.111758>; **G23** EUCASS 2023-011, <https://www.eucass.eu/doi/EUCASS2023-011.pdf>.
- **O1** <https://openrocket.readthedocs.io/en/latest/user_guide/overrides_and_surface_finish.html>; **O2**
  <https://openrocket.readthedocs.io/en/latest/introduction/features.html>.
- **P** Apogee's *Peak of Flight*, `https://www.apogeerockets.com/education/downloads/Newsletter<n>.pdf`: issues 130,
  249, 303 (P303, 2012-01-03), 522, 651 (P651, 2025-05-06), 655, 656 (P656, 2025-07-15) and 666 (P666, 2025-12-02),
  read singly, not cached; P-N54, <https://www.apogeerockets.com/downloads/Cd_determination_using_Coast_Data.pdf>.
- **F** The Rocketry Forum, `https://www.rocketryforum.com/threads/<thread>/`, read from Common Crawl captures:
  F-alt `altitude-and-velocity-are-over-simulation-values.143058`, F-sim `simulation-differences.80472`, F-phoenix
  `phoenix-bird-series-my-journey-to-l1.141174`, F-chute `who-used-chute-release-for-l1-l2-or-l3.134769/page-7`,
  F-tarc `tarc-rocket-simulation-difficulty.178242`.
- **T** TARC, through the Internet Archive: `nar.org/wp-content/uploads/2018/03/TARC-Presentation-for-NARCON-2018.pdf`;
  `rocketcontest.org/wp-content/uploads/Handbook-for-ARC-2023-V23.2_compressed.pdf`; Northville HS, 2021 and 2022.
- **R1** <https://docs.rocketpy.org/en/latest/user/flight_comparator.html>; **A1**
  <https://www.altimetercloud.com/tools/altitude_prediction/>; **L1** <https://github.com/Hayd-Wong/hpr-launch-planner>.

[adr370]: ../decisions/0370-the-2026-11-22-review-the-next-flight-predicted-from-the-last-ones-log.md
