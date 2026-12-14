# The rail angles high-power flyers set, and what they make of the apogee bias

**In short: flyers lean the rail a few degrees, and the lean explains a tenth or less of the private collection's
+8.01% apogee bias.** Flight reports that state the angle flown give a median of 5° from vertical (interquartile
range 2° to 5°, 50 flights, 43 of them Student Launch), public logs that read the tilt on the pad 2.45° (1.34° to
4.60°, 65 flights), and the collection's 10 flights whose altimeter measured it 1.4° (0.67° to 2.88°). The codes cap
the lean at 20°; rules that set a number say 5° to 10° (Student Launch) or 6° ± 2° (the Spaceport America Cup). The
angle doesn't grow measurably with the wind (Spearman's ρ = +0.12, p = 0.42, 44 report rows). With drag a lean costs
0.91 to 0.97 of sin² of the tilt in calm air, and as much on average over its sides in wind. Flown at these tilts,
the collection's 43 vertical-rail flights would cut its mean error by 0.15 to 0.67 points (2% to 8%), or up to
0.86 (11%) if leans favor the upwind side as the reports' do; all of it would take about 21° on each. **How far to
trust it:** a few teams dominate, 16% of reports state an angle, and logged tilts carry 0.1° to 3.4° of sensor
offset. It sizes the [pad-tilt idea](ideas-accuracy-3.md#from-the-2026-12-08-planning-review-adr-413) for `bias.collection` against M1.14's 3% target.

## 1. What the rules set

- **Codes cap the lean.** NAR's high-power code points the launcher "within 20 degrees of vertical", not saying
  which way [1]; Tripoli's V2 code (January 2026) allows 20° (rule 13-6), away from all people (7-2, 7-3), and its web
  text of 13-6, not its PDF, says a lean should only limit wind drift [2]. 14 CFR 101 Subpart C sets no angle [3].
- **Student Launch** (2024, 2026, 2027 handbooks): rails are "canted 5 – 10 degrees away from the crowd on Launch
  Day", the cant set by the day's wind (requirement 1.12, then 1.9; PDF p. 10) [4]. Predictions name no rail angle.
- **The Spaceport America Cup (IREC):** officials set single-stage rails "typically" at 84° ± 2° (6° from vertical),
  staged ones at 87° ± 2°; range safety officers (RSOs) may go lower or higher, with no tie to the wind [5].
- **Clubs:** of 10 range pages (waiver-window hosts among them), 4 lean away from people (AeroPAC, ROC, Tripoli
  Mid-Ohio, WOOSH), 6 say nothing on direction and none names the wind's side; AeroPAC asks 3° or more of
  high-performance rockets, more if wind and field call for it [6]. NAR's 2005 study proposed 5° to 10° away from the
  crowd [7]; its 2021 briefing says to limit upwind angles, which add to weathercocking [8].
- **Defaults:** RocketPy's `Flight` leans 10° east [9]; `hpr sim` flies vertical; OpenRocket's documents give none [10].

## 2. What flight reports state

Of 289 report texts opened, about 190 report flights (critical design reviews, flight readiness reviews (FRRs), their
addenda and post-launch assessment reviews (PLARs)); 31 (16%) state the angle flown. With NC State's record and log
metadata [11, 12], a news release [16], a launch report [17] and a manual's example [25]: 50 flights, 13 teams.

| Kind of launch | Flights | Median | Interquartile range | Range |
|---|---:|---:|---:|---:|
| Student Launch week, Huntsville | 5 | 5° | 3° to 5° | 2.1° to 10° |
| Student Launch milestone flights at club fields | 38 | 5° | 2° to 5.75° | 0° to 20° |
| Club test flights (one team) | 4 | 4° | 2.75° to 5° | 2° to 5° |
| Waiver or research site | 2 | 1.5° | none | 0° to 3° |
| Spaceport America Cup | 1 | 6° | none | 6° |
| All | 50 | 5° | 2° to 5° | 0° to 20° |

- 16 of the 50 sit at exactly 5°, 14 at 2° or less, 5 at 10° or more. NC State gives 17 rows, the University of
  Alabama in Huntsville (UAH) 11 and James Madison University (JMU) 7; without NC State the median is still 5°.
- **Reasons are mostly not the wind:** NC State leaned 20° to stay under a 4,000 ft cloud ceiling [11], UAH 5°
  downwind on the RSO's word [13], JMU 1° away from spectators and 0° in 12 and 9 mph winds [14], Toledo about 10°
  for the day's flight line [15]. Of 16 rows giving the side, 7 lean into the wind, 3 downwind, 6 neither or unclear.
- **The path soon leaves the rail's line:** NC State's 3° rail gave a path 33° into the wind within 2 s, its 20° rail
  flew like a 35.5° one; JMU's 2.1° rail, 19.7° in photos [11, 14]: the wind turning a stable rocket (**Inference**).

## 3. What the pad logs read

77 public logs of 65 flights hold a usable pad sample (122 checked): NC State's AirbrakesV2 (10 flights) and 2025–26
record (4) [12, 11], Notre Dame's `apogee2` (5) [18], Blue Raven files (23) [19] and Altus Metrum exports (35) [20].
The tilt is the angle between the board's axis and the mean gravity over 1.45 to 2.0 s ending 0.25 s before first
motion, else the logger's own: the AltOS `tilt` column's first row [21] or the Blue Raven's "Launch rod angle".

| Kind of launch | Flights | Median | Interquartile range | Range |
|---|---:|---:|---:|---:|
| Club | 50 | 2.41° | 1.39° to 4.00° | 0.34° to 19.35° |
| Waiver or high altitude | 4 | 0.69° | 0.41° to 1.27° | 0.24° to 2.37° |
| Student Launch week | 4 | 5.56° | 4.38° to 6.24° | 1.82° to 7.31° |
| Spaceport America Cup and IREC | 6 | 4.00° | 2.43° to 5.53° | 0.73° to 6.25° |
| All, with 1 Launch Canada flight at 4.60° | 65 | 2.45° | 1.34° to 4.60° | 0.24° to 19.35° |

- 16 of 65 exceed 5°, 2 exceed 10° (NC State's settings of 13° and 20° read 13.95° and 19.35°). **Stated against
  measured** (NC State, 14 flights): the log reads a median 1.15° below the team's figure (−3.21° to +2.26°).
- **The Blue Raven's rod angle** compares first motion on the rail with gravity at rest, so mounting drops out; its
  pad zero corrects offsets along gravity only, and no accuracy is stated [22] pp. 23, 30, 32.
- **Uncertainty:** a lateral offset of b g reads as about b radians: 0.1° (3DM-CX5-15), 1.1° typical (BMI088), 3.4°
  (MPU-9250) [23]; AltOS boards carry one of the last two, an MPU6000 or a BMX160 [21] pp. 78–79. Small tilts read
  high (**Inference**). Axis tilt and first motion agree to a median 0.54°; two loggers in one bay differ by 0.13° to
  1.34° on 7 flights, 3.28° on one; two bays of a rocket, 1.0° and 4.9°. Without Notre Dame (IMUs disagree): 2.34°.

## 4. The collection's own angles

Counted from the collection's manifest (aggregates only, as its terms allow). Of 72 flights not excluded, 10 fly the
rod angle a Blue Raven measured on the pad, 2 a stated angle, 17 a nonzero angle from the flyer's OpenRocket
simulation, 41 its 0° and 2 none: 43 fly vertical, though none of the 41 says so (the curation marks 18 as untouched
OpenRocket conditions or a rail not stated). Measured: median 1.4°, range 0.4° to 6.8°; planned: 3.0°, 0.1° to 7.5°.
Loggers: 10 Blue Ravens, all flown at their rod angle; 6 TeleMegas, whose export has a tilt column (3 flown at 0°); 17
Ravens, axial and one lateral axis, the tilt in one plane only (**Inference**); 39 barometric, single-axis or unstated.
Up to 8 of the 72 share a launch day with a flight in §3's public logs, so the two samples overlap a little.

## 5. Does the angle grow with the wind?

Spearman's ρ of angle with wind (two-sided permutation test, 100,000 shuffles, seed 20261213): +0.12 (p = 0.42) over
the 44 report rows with a stated wind, +0.06 (p = 0.78) without NC State's; +0.48 (p = 0.08) on NC State's 14 logs,
+0.34 (p = 0.28) without its flights set at 13° and 20°; +0.16 (p = 0.65) on the collection's 10 measured tilts
against ERA5's wind 10 m above the pad (interpolated between pressure levels). The collection's 16 planned angles
with a wind give −0.39 (p = 0.14). None is significant at 0.05: a weak link isn't ruled out, a strong one is
(**Inference**). The reports' median is 5° both below 8 mph (19 rows) and at 8 mph or more (25).

## 6. What a lean does to the apogee, with drag

Drag-free, a lean of θ lowers the apogee by sin²θ (vertical speed goes as cos θ, height as its square). HPR Sim
0.1.0 (release build, December 13, 2026, `--accept-design-errors`) flew `demo-single-deploy.ork` (H128W) and
`demo-dual-deploy.ork` (K550W, and I435T by `--motor`) from `validation/fixtures/ork/loft-demo/`, to 1,011, 3,299 and
1,605 m in calm air. Change in apogee, %, against a vertical rail in the same air:

| Lean from vertical | 2° | 5° | 10° | 15° | 20° |
|---|---:|---:|---:|---:|---:|
| Calm air | −0.11 to −0.12 | −0.69 to −0.73 | −2.80 to −2.94 | −6.22 to −6.51 | −10.82 to −11.30 |
| Drag-free, sin²θ | −0.12 | −0.76 | −3.02 | −6.70 | −11.70 |
| Into 4.5 m/s (10 mph) | −0.46 to −0.65 | −1.58 to −2.06 | −4.49 to −5.46 | −8.60 to −10.01 | −13.73 to −15.56 |
| Away from 4.5 m/s | +0.24 to +0.42 | +0.18 to +0.60 | −0.28 to −1.06 | −2.69 to −3.71 | −6.53 to −7.69 |

- Drag trims the drop to 0.91 to 0.97 of sin²θ (5° to 20°). A rocket off a vertical rail turns into the wind; a lean
  into it adds to the turn, one away undoes part of it (+1.8% at 5° in 8.9 m/s). Over four sides the H128W flight in
  4.5 m/s loses 0.73% at 5° and 2.90% at 10°, within 0.04 points of calm air: a random side costs that (**Inference**).

## 7. The share of the +8.01%

Flying one of the 43 vertical flights at θ lowers its simulated apogee by d(θ); the mean signed error falls by about
(43/72) × d × 1.08, the error being on the logged apogee (8% under the simulated). With d = sin²θ, calm air's bound:

| Tilts as in | Typical | Mean sin²θ | Fall in the mean error | Share of +8.01% |
|---|---:|---:|---:|---:|
| The collection's 10 measured | 1.4° | 0.24% | 0.15 points | 1.9% |
| The public pad logs, 65 flights | 2.45° | 0.68% | 0.44 points | 5.5% |
| The flight reports, 50 flights | 5° | 1.04% | 0.67 points | 8.4% |
| Every vertical flight at the codes' 20° | 20° | 11.70% | 7.5 points | 94% |

- **sin²θ bounds the cost only if the side is random to the wind.** Weighted as the reports lean (7 into, 3 away, 6
  neither), 5° in 2.7 m/s (the zero-angle flights' median ERA5 wind) costs 1.2 to 1.3 times calm air's on the demo
  flights, raising the reports row to 0.80 to 0.86 points (10% to 11%; **Inference**); its stated angles may run high.
- The 72 flights include 12 the report doesn't compare [24], so the falls scale by 0.87 to 1.20 as those are vertical
  or not. All of +8.01% needs about 21° on every vertical flight; the +3.71% left without the 19 early deployments
  [24] loses 0.13 to 0.56 points, 3% to 15% (27 of 52 such flights fly vertical). The 17 planned angles, if 1.15° too
  large as NC State's are, read up to 0.5% low each (median 0.17%), 0.06 points on the mean (**Inference**).

## What this suggests

- **The pad-tilt idea's expected size** ([the idea](ideas-accuracy-3.md#from-the-2026-12-08-planning-review-adr-413)): 0.15 to 0.86 points off `bias.collection`, at most a
  sixth of the 5.01 points between +8.01% and M1.14's 3%. Logs add at most 6 tilts, the TeleMegas', from the AltOS
  `tilt` column's first row or a 2 s pad mean checked against first motion (boards can sit 45° about or 4° off axis).
- **A default lean isn't the fix:** a typical 2° to 5° on unknown flights would shave 0.1 to 0.5 points off the scored
  cell without measuring anything, and a tilt read too large flatters the bias, as the idea warns.
- **The wind's turn is the bigger lever:** reports see paths 15° to 35° off vertical seconds after rails of 0° to
  20°. If HPR Sim's weathercock turn falls short, its apogee reads high in wind whatever the rail; the idea of the
  collection's error against the wind at launch tests it.

## Open questions

- OpenRocket's default rod angle: an oracle run of its released program would tell which of the 41 zeros are defaults.
- Waiver-window and Spaceport America Cup flights: 3 report rows and 10 logs, none with a stated wind.
- Each collection flight's side of lean against the wind; whether a Raven's one-plane pad sample bounds its tilt.
- Not read: NFPA 1127 (login needed); Rocketry Forum reports and Blue Raven files (its terms bar reuse); JMU's 2025
  reports (sign-in); the 2025 Student Launch handbook (no link found); a December 2023 NAR notice (a search snippet).

## Sources

All read 2026-12-13, cached under `refs/`, never committed. NASA and 14 CFR: U.S. Government works; IREC guides:
Creative Commons 4.0; RocketPy, AirbrakesV2, `apogee2`: MIT; Tripoli: all rights reserved; the rest cited only.

1. NAR High Power Rocket Safety Code. <https://www.nar.org/content.aspx?page_id=22&club_id=114127&module_id=669238>
2. Tripoli, Unified Safety Code V2. <https://www.tripoli.org/safetycode>, <https://www.tripoli.org/docs.ashx?id=985882>
3. 14 CFR 101 Subpart C. <https://www.ecfr.gov/current/title-14/chapter-I/subchapter-F/part-101>
4. NASA Student Launch handbooks: <https://www.nasa.gov/wp-content/uploads/2023/08/2024-sli-handbook-final-copy1.pdf>,
   <https://www.nasa.gov/wp-content/uploads/2025/08/g-677852-2026-sli-handbook-508-aug-7-optimized.pdf>,
   <https://www.nasa.gov/wp-content/uploads/2026/08/g-739882-2027-sli-handbook-508-aug5.pdf>
5. ESRA, IREC design guide 2026 V1.1, §10.1, p. 30. <https://www.esrarocket.org/s/2026-IREC-DTEG-V11.pdf>
6. AeroPAC rules 6.5, 6.6, <https://www.aeropac.org/launch-site-1/safety>; ROC (2016),
   <https://rocstock.org/wp-content/uploads/2013/11/roc-flyer-responsibilities.pdf>; Tripoli Mid-Ohio (2015), p. 12,
   <http://www.tripolimidohio31.com/docs/Range_Safety_Guidelines.pdf>; WOOSH,
   <https://www.wooshrocketry.org/bong-range-operation-information.html>; and, silent on direction, the range pages
   of Tripoli Central California, Tripoli Indiana, MDRA, URRG, KLOUDBusters and Tripoli Gerlach on their club sites.
7. NAR, Launching Safely in the 21st Century (2005), pp. 21–24. <https://www.nar.org/docs.ashx?id=1344193>
8. NAR, Safety in High Power Rocketry (2021), slides 21 and 28. <https://www.nar.org/docs.ashx?id=1344498>
9. RocketPy `Flight` v1.14.0. <https://docs.rocketpy.org/en/latest/reference/classes/Flight.html>
10. OpenRocket 23.09 documentation, Preferences. <https://openrocket.readthedocs.io/en/latest/setup/preferences.html>
11. NC State, <https://ncsurocketry.org/senior-design-2025-2026/>; under <https://ncsurocketry.org/wp-content/uploads/>:
    `2019/10/north-carolina-state-university-2019-frr-addendum.pdf` pp. 13–14,
    `2026/03/north-carolina-state-university-2026-frr-report.pdf` pp. 88–89 and
    `2026/05/North-Carolina-State-University-2026-PLAR-Report.pdf` pp. 12–13.
12. NC State, AirbrakesV2 at 6c04b5f8cff8. <https://github.com/NCSU-High-Powered-Rocketry-Club/AirbrakesV2>
13. UAH, 2020 FRR, p. 92, <https://chargerrocketworks.files.wordpress.com/2021/05/> +
    `university-of-alabama-in-huntsville-2020-frr-document.pdf`
14. JMU, 2022 FRR p. 59, 2023 FRR p. 48, 2026 FRR p. 77, 2026 PLAR pp. 5, 16–17,
    <https://sites.google.com/view/jmu-rocketry/documents>
15. University of Toledo, 2026 CDR p. 49, FRR pp. 98, 105, <https://www.utrocketry.club/projects/nasa-usli-2026>
16. Mississippi State University, July 3, 2025, <https://www.msstate.edu/newsroom/article/2025/07/> +
    `msu-space-cowboys-rocketry-team-wins-challenge-2025-international-rocket`
17. P. Garud et al., Material Girl launch report. <https://arxiv.org/abs/2411.00807>
18. Notre Dame, `apogee2` at 4bbc068b5b. <https://github.com/EamonTracey/apogee2>
19. Blue Raven files found by GitHub code search for "Direction of 1st motion": icl-rocketry/art-data,
    RMIT-Hive-Rocketry/GCS, VoicefulEmu/DataAnalysisSnowbirdTest, RIT-Launch-Initiative/flight-data,
    prs2026/Procyon, WVU-Experimental-Rocketry-Club/Active_Drag_2024_2026, Lmx154/RL-RocketPy-Notebook.
20. Altus Metrum CSV exports on GitHub: NUSTARS/launch-vehicle, ISSUIUC/flight-data, UND-ARC/RocketModels-2023,
    saividyud/NASA_25-26_Rocket_Simulations, rlhatcher/rocketry-files, RMIT-Hive-Rocketry/GCS and the WVU repository.
21. Altus Metrum, The Altus Metrum System, v1.9.22.2, pp. 43, 78–79. <https://altusmetrum.org/AltOS/doc/altusmetrum.pdf>
22. Featherweight, Blue Raven User's Guide, 2026 May 12.
    <https://www.featherweightaltimeters.com/uploads/1/0/9/5/109510427/blue_raven_users_manual_2026may12.pdf>
23. Bosch BMI088 datasheet rev 1.9, p. 9; InvenSense MPU-9250 rev 1.0, p. 9; MicroStrain 3DM-CX5-15 Rev F, p. 2.
24. The collection's report, [fixture-flights.md](../../validation/reports/fixture-flights.md).
25. C. E. Rogers and D. Cooper, RASAero manual (2011), p. 48, the Caliber ISP flight.
    <http://servidor.demec.ufpr.br/CFD/bibliografia/aerodinamica/Rogers_Cooper_2011.pdf>
