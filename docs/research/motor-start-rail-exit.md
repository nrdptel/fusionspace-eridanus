# How far a COTS motor's start departs from its thrust file over the rail

This note asks how well a certified thrust file holds a solid motor's first 0.3 s, the time a rocket spends on its rail,
and how far real starts depart from it, for [M2.14](../ROADMAP.md): [ADR-352][adr-352] decision 1 scores the predicted
rail-exit speed against accelerometer logs, with `bias.rail-exit` its signed error and a speed from the motor's average
thrust as a cross-check. It follows [rail-friction-exit-speed](rail-friction-exit-speed.md). Trust: 1,710 ThrustCurve
files; 70 student-lab firings of 13 small AeroTech motors and two Cesaroni reloads from a paper's figures; 12 public
flights (14 logs) from five teams, none weighed: not a bound. **Inference** marks this note's arithmetic, by scripts
kept with the cache. Read 2026-12-10.

**In short.** A thrust file draws the start thinly: H to O files keep a median 5 points in the first 0.3 s, where a
stand logs 144 to 300; a RASP file's rise is a straight line to a first point a median 0.020 s in; no file holds an
igniter delay. Over 12 public flights, the file's speed after the rail's travel, at the stated mass, differs from the
log's by −16.9% to +13.0%, mean −2.0%, standard deviation 9.7 points, 5 fast and 7 slow (AeroTech −6.0%, Cesaroni
+3.5%); on 7 flights the early thrust departs from the file's shape, by −13% to +32%, on 2 the stated mass explains the
miss. On a stand, AeroTech White Lightning files run 2% to 17% fast in exit speed against 10 kHz firings, Redline files
6% to 15% slow, Blue Thunder and Warp-9 within ±6%, mostly from the thrust level. The average-thrust speed reads slow: a
median 7.7% against the files, a mean 10.2% against the flights, with a fast tail on slow starters. Mass errors
included, expect `bias.rail-exit` near zero in sign and about ±10 points in spread, makers apart (**Inference**).

## 1. What certifiers and formats fix about the start

- **Rates.** NAR asks at least 500 samples a second, 1,000 for burns under 1 s, with stand resonances "removed … by
  digital averaging" [S1, §8.5.2, §8.5.4, p. 18]. CAR and TMT state none [S2, S3]; of 179 distinct cached TMT letter
  texts, 127 print one, 480 a second on 103, and none of the 48 dated 2016 to 2026 does [S5] (**Inference**, counted).
- **The curve.** Each certifier publishes one firing near the average or typical one, or a built or composite curve [S1,
  §9.2.3, p. 20; S2, §12.2.3–4, p. 20; S3, §8.2, §12.1.4]. CAR starts the burn at 5% of peak (§12.1.1), and NFPA 1125's
  A2025 revision counts impulse from where thrust "rises to 5 percent" of peak [S4, FR-3, p. 3].
- **Formats.** RASP (.eng) leaves (0, 0) implicit and read at most 32 points [S6]; NAR's own files are as close to the
  certification curve as wRASP's 32 allowed [S9, p. 2]; RockSim (.rse) files start at an explicit (0, 0) [S8].
  ThrustCurveTool, which NAR names, has an optional Auto-Optimize keeping the fewest points that hold the impulse within
  0.1%, not the start's shape, and smoothing that removes "noise and spikes" [S7, pp. 2–3, 9]. RocketPy's `.eng` reader
  always puts (0, 0) first [R1]; HPR Sim only when the first sample is after t = 0 (`curve.rs`), and its rail holds the
  rocket until the force along it exceeds the weight's share plus friction (`rail.rs`).

## 2. The start in 1,710 files

From the 2026-09-17 API captures [S10]: each file's samples, (0, 0) prepended when the first is after t = 0, joined by
straight lines; average thrust is impulse over the 5%-to-5% burn time. Medians, and counts of files:

| files | n | points | in first 0.3 s | first sample | to 80% of average | spike over 1.25 |
|---|---|---|---|---|---|---|
| H to O | 1,252 | 22 | 5 | 0.000 s | 0.027 s | 630 of 1,237 |
| H to O, RASP | 629 | 23 | 5 | 0.020 s | 0.028 s | 322 of 621 |

- **Spike**: the peak in the first 0.3 s over the mean from 0.3 s on (burns over 0.6 s); over 1.50 on 328 of 1,237,
  about as often on files with 3 or fewer early samples. 1,516 of all 1,710 files have 32 points or fewer.
- **First point.** 615 of 629 RASP files start after t = 0, 110 after 0.05 s: the rise is where the author drew it.
  Thrust reaches 5% of peak a median 0.0024 s in (p90 0.016 s, latest 0.163 s).
- **Files of one motor disagree.** Over 132 motors with two or more distinct curves, the exit speeds they give
  (thrust-to-weight 5, 1.5 m) are a median 1.4% apart, p75 4.9%, p90 11.9%; a user's file against the certifier's, a
  median 0.0% (p10 −8.0%, p90 +6.9%; 83 motors). Users trace certifiers' graphs [S11]: this bounds the drawing.

## 3. The average-thrust speed against the file

A vertical rail, constant mass set by thrust-to-weight n on the file's average thrust, no drag or friction, held until
thrust exceeds weight; error = (average-thrust speed − file speed)/file speed, negative slow.

- **H to O files:** a median −7.7% at n 5 on 1.5 m (p10 −23.3%, p90 +3.8%; slow on 1,020 of 1,252), −8.3% at 5 on 3.66
  m, −6.4% and −6.9% at 10; A to G files −17.5%. The thrust over the rail is a median 1.14 times the average, whose burn
  time includes the tail-off (**Inference**).
- **By maker, all classes:** AeroTech −11.8%, Cesaroni −7.5%, Loki −11.7%, AMW −0.4% (p10 −12.6%, p90 +16.3%). **By
  propellant, H to O:** Cesaroni Classic −18.1%, AeroTech White Lightning −15.0%; Cesaroni Skidmark, Smoky Sam and
  AeroTech Dark Matter within 2%; AMW Green Gorilla **+11.3%** (23 files, p10 +3.7%, p90 +20.0%), a slow starter on
  which the check reads fast, the flattering side.

## 4. From impulse to speed

v² = 2∫(F/m − g cos θ) ds, so a thrust change spread evenly over the rail moves the exit speed by ½·n/(n − 1) times its
share: 0.63 at n 5, 0.56 at n 10; an early one counts for less. On a step start at n 5 on 1.5 m (**Inference**): a 100
ms rise costs 0.35%; 200 ms at zero thrust, held, nothing; twice the thrust for 50 ms (17% more impulse to 0.3 s) adds
4.5%; 10% more throughout, 6.1%; 300 ms at 30% of thrust, creeping up the rail, costs 6.7%.

## 5. Static firings against their files, and what moves a start

**Harvey Mudd College's set** [C1]: 89 class-measured 10 kHz curves of AeroTech F to I reloads, 2008–2009, with no stand
orientation, igniter or grain temperature given; 70 firings of 13 motors pass a screen. Each curve, smoothed over 5 ms
and scaled to the catalog impulse ("total") or average thrust ("same average"), drives a point mass at thrust-to-weight
5 or 10 up 1 or 2 m of vertical rail, against the motor's ThrustCurve files [C10]:

| propellant | motors (firings) | t90, firings / files | exit speed, total | same average |
|---|---|---|---|---|
| White Lightning | 4 (15) | 97–209 / 33–185 ms | +2.1% to +17.1% | −3.7% to +10.1% |
| Redline | 2 (18) | 124–135 / 86–158 ms | −15.1% to −6.1% | −3.7% to −0.9% |
| Blue Thunder | 2 (27) | 25–72 / 5–27 ms | −4.7% to +5.7% | −0.4% to +2.3% |
| Warp-9 | 2 (7) | 12–35 / 7–31 ms | −0.5% to +1.6% | −2.8% to 0.0% |

- t90 runs from 5% of peak to 90% of average thrust (firings: each motor's median). A chamber fills in about a
  millisecond [C5, p. 4], so rises of 30 to 300 ms are ignition and flame spread (**Inference**).
- **The level dominates.** At equal impulse the files' average thrust sits 11% to 18% above the firings for White
  Lightning and 11% to 22% below for Redline: the burn times differ. Grain temperature moves both, and is unknown.
- **Firing to firing,** one motor's exit speed scatters by 1.5% to 9.7% (one standard deviation), as large as the file's
  bias on Blue Thunder and Warp-9; two more Blue Thunder motors, fired once each, read −14.5% to −2.4%.
- **Cesaroni at 1,500 Hz** [C3, Table 3; Figs. 6b, 7b read by pixel]: a Pro38's file gives an exit speed +1.7% to +2.0%
  against one digitized firing, a Pro75's −2.4% to −3.6%. The Pro38's peaks averaged 1.56 times the file's, in a spike
  about 9 ms wide, which the authors lay to their higher sample rate [C3, §3.1].
- **The igniter.** In a research motor, ignition delay fell as igniter mass flow to the −1.5 power [C6, pdf p. 88]: half
  the flow lights about 2.8 times later (**Inference**). AeroTech warns that a badly installed igniter may give a
  low-pressure ignition [C7]. No hobby igniter-to-first-thrust time was found; SP-8051 sets out the phases [C4, p. 66].
- **The cold.** Hobby F motors lose 2.4% of mean thrust per 10 K colder ([hobby
  firings](hobby-motor-temperature-firings.md) §2): 2.7% to 3.0% of exit speed 20 K below 20 °C (**Inference**).

## 6. Public flights against their files

Each log's axial specific force is zeroed on its pad mean; first motion is the last sample within 0.10 g (or 5 pad
standard deviations) of it before 2 g. The file [L6] burns propellant off with impulse, starting where its thrust
reaches the weight along the rail. Miss: (file − log)/log at the travel, positive fast. R: the log's whole-burn Δv, with
a fitted drag share, over the file's at the stated mass; E/R: the log-over-file specific force over the travel over R,
which cancels a mass, impulse or sensor-scale error. Logs at 100 to 1,000 Hz; two boards give two figures.

| # | flight | motor | travel | miss | average thrust | R | E/R |
|---|---|---|---|---|---|---|---|
| 1 | Prometheus 2022 [L1] | CTI M1520, Blue Streak | 4.49 m | −5.4, −4.0% | −9.8, −8.4% | 0.99–1.01 | 1.09 |
| 2 | Notre Dame 2020 [L1] | CTI L1395, Blue Streak | 1.46 m | +3.8% | −3.7% | 0.90 | 1.05 |
| 3 | NC State 2025-02-22 [L2] | AT L1520T, Blue Thunder | 3.66 m | −8.3% | −8.6% | 0.96 | 1.21 |
| 4 | NC State 2025-03-08 [L2] | AT L1520T | 3.66 m | −9.3% | −9.6% | 0.96 | 1.24 |
| 5 | NC State 2025-05-04 [L2] | AT L1520T | 3.66 m | −5.7% | −6.0% | 0.91 | 1.22 |
| 6 | NC State 2024-11-16 [L2] | AT J500G, Mojave Green | 3.05 m | −15.2% | −29.1% | 1.06 | 1.27 |
| 7 | NC State 2024-11-16, second [L2] | AT J500G (inferred) | 3.05 m | −16.9% | −30.6% | 1.06 | 1.32 |
| 8 | NC State 2025-11-01 [L2] | AT J520W, White Lightning | 3.05 m | +1.5% | −24.2% | 0.95–1.04 | 0.93–1.03 |
| 9 | NC State 2026-02-07 [L2] | AT J825R, Redline | 3.05 m | +12.1% | +1.3% | 0.92 | 0.87 |
| 10 | Hyperion-II [L3, L4] | CTI M2505, White Thunder | 3 m | +12.6, +13.4% | +12.3, +13.2% | 0.81–0.90 | 0.90–0.98 |
| 11 | Genesis, EuRoC 2023 [L1] | CTI L995, Red Lightning | 11.02 m | +5.5% | −6.4% | 1.02 | 0.89 |
| 12 | Lince, EuRoC 2023 [L1] | CTI M1101, White | 10.46 m | −0.3% | −8.9% | 0.97–1.11 | 0.90–1.03 |

- **Inputs.** Masses are stated or table-summed, none a weighing; flight 9's dry mass reads 4.77 kg in its log's
  metadata, 5.15 kg on the team's record [L2, N3]. Flights 3 to 10 travel a nominal rail; the J500G is the team's stated
  motor [N1, PDF p. 166]. Flights 11 and 12 log a filtered column whose filter wasn't found.
- **Sign and spread (Inference):** one figure a flight, two boards averaged: mean −2.0%, median −2.5%, standard
  deviation 9.7 points, 5 fast, 7 slow; at a common 1.5 m, mean −1.6%. AeroTech −6.0% (7), Cesaroni +3.5% (5); one or
  two motors a propellant, so no propellant result. Two boards on one flight give speeds within 1.5%.
- **The average-thrust speed** reads slow on 10 of 12, mean −10.2%; J500G about −30%, J520W −24%.

## 7. Mass or motor, and the parent's case 3

- **The motor, clearly (flights 3 to 7; E/R far from 1).** The L1520T climbs 21% to 24% harder over the travel than its
  33-point file's shape allows, on all three flights (**Inference**). The J500G's 0.2 to 0.5 s plateau reads 11.9 and
  12.6 g against its 16-point file's 9.2 g; R allows a mass 6% heavy, a quarter of the miss's need.
- **The motor, likely (flights 1 and 9).** Both M1520 boards show a spike within 60 ms, 10.1 and 12.1 g, where the
  11-point file has none (8.4 g). The J825R started soft, peaking at 16.9 g at 138 ms against its file's 21.8 g at 17
  ms; the team said it underperformed, bought on site and flown at 6 °C [L2, N3].
- **The mass (flights 2 and 10; E/R near 1):** E/R 1.05 and 0.90 to 0.98, R 0.81 to 0.90. Flights 8, 11, 12 stay
  unresolved. Three RIT flights on H motors were set aside: R 0.68 to 0.72, so mass, motor or sensor is wrong [L5].
- **Starts.** 3 of 12 logs start soft, 2.5 or more times the file's time to 5 g: flights 2 (42 ms against 14), 5 (23
  against 5) and 9 (8 against 3). 4 show a spike their file lacks or understates. None shows a hang-fire in the air.
- **Case 3** of [rail-friction-exit-speed](rail-friction-exit-speed.md) is flight 5: a small flame burned "for about 3
  seconds" before full thrust [N2, p. 9], before the log sees motion; airborne, the file still reads 5.7% slow at 3.66
  m, where the log gives 82.9 ft/s. The team's 63.78 ft/s matches the log after about 2.2 m (**Inference**, at 86 m/s²):
  its +10% fast holds only if the prediction used that travel; at 3.66 m it would be 15% slow.

## What this suggests

- **For M2.14a's predictions (Inference):** `bias.rail-exit` near zero in sign (−2.0% over 12 public flights, mass
  errors included) before friction's 0.5% to 2% fast (the parent note); a per-flight spread of about ±10 points, so a
  mean over n flights carries about 10/√n points of chance; makers may split (AeroTech slow, Cesaroni fast here).
- **The average-thrust row** should read slow by about 7% to 10%, from the front-loaded start, with slow starters (AMW
  Green Gorilla) reading fast. A simulation beating it shows the file's shape, not skill alone.
- **R beside each case,** so a mass error shows. A rule rejecting R outside 0.85 to 1.15 would drop RIT's three and
  flight 10's 500 Hz board (R 0.81), which the statistics above keep.
- **M2.14a's synthetic boosts** can take their shape levels from here: rises to 90% of average from 5 ms to over 200 ms;
  spikes over 1.25 times the later mean on half the files, over 1.5 on a quarter; soft starts 2.7 to 4.6 times their
  files' time to 5 g; files with 2 points in 0.3 s, or a first point after 0.05 s (110 RASP files).

## Open questions

- No weighed liftoff mass for any of the 12; flight 2's pad reads 0.86 g; Hyperion-II's two boards differ by about 11%
  over the whole burn. NFPA 1125's text; TMT's current rate; how far ThrustCurveTool's smoothing blunts a spike.
- Harvey Mudd's conditions; no high-rate Loki, AMW or Kosdon firing. HTTP 403: forum threads 181917 and 83353, a UAH
  capstone (four G138 firings), AD0425651. Not read: unlicensed or motorless NC State logs, RIT testbeds, Zenodo
  23645282, AerospaceNU's GPL-3.0 logs.

## Sources

Read 2026-12-10, cached under `refs/`, derived figures only. Licenses: L1 to L3, L5 MIT; L4 CC BY 4.0; ThrustCurve files
PD 554, free 33, unstated 1,123 (aggregates); C1, C3, N1 to N3 none found, cited only; C5 CC BY-NC-SA.

- [S1] NAR S&T, *Motor Testing Manual* v1.5 (2011),
  <https://www.nar.org/wp-content/uploads/2014/08/ST-MotorTestingManual.pdf>. [S2] CAR/ACF, *Motor Testing Manual* Rev.
  3.2 (2018), <https://car-acf.org/resources/Documents/car_motor_testing_manual%20r20181121.pdf>.
- [S3] Tripoli TMT, *Policies and Procedures* (2020-01-06), Internet Archive 20201128164829. [S4] NFPA 1125 A2025 First
  Revision report (2023-11-20), <https://docinfofiles.nfpa.org/files/AboutTheCodes/1125/>.
- [S5] TMT letters as cached, e.g. AeroTech I65W (2014), <https://www.thrustcurve.org/motors/cert/>. [S6] ThrustCurve,
  *RASP File Format*, <https://www.thrustcurve.org/info/raspformat.html>. [S7] ThrustGear, *Thrust Curve Tool*,
  <https://www.thrustgear.com/ThrustCurveTool.pdf>. [S8] *RockSim & EngEdit Engine File (.rse) Format Guide*,
  <https://www.thrustcurve.org/thirdparty/RockSim%20Engine%20File%20Format.pdf>. [S9] NAR data sheet, Estes C6, p. 2,
  Internet Archive 20241121030808. [S10] ThrustCurve API captures ([ThrustCurve data](thrustcurve-data.md)). [S11]
  <https://www.thrustcurve.org/info/contribute.html>. [R1] RocketPy, `motor.py` at d703905, line 1133.
- [C1] Harvey Mudd College E80, *Static Test Data Files*, <https://pages.hmc.edu/spjut/NewE80/StaticTestData.html>. [C3]
  Y. Lecomte et al., EUCASS 2025, doi:10.13009/EUCASS2025-024. [C4] NASA SP-8051 (1971),
  <https://ntrs.nasa.gov/citations/19710020870>. [C5] M. Martinez-Sanchez, MIT 16.50 (2012), lecture 9,
  <https://ocw.mit.edu/courses/16-50-introduction-to-propulsion-systems-spring-2012/>. [C6] A. Peretz et al., Princeton
  AMS Report 1100 (1973), <https://ntrs.nasa.gov/citations/19740005393>. [C7] AeroTech, FAQ,
  <https://aerotech-rocketry.com/pages/faq>. [C10], [L6] ThrustCurve API, the certifier's or maker's file first.
- [L1] RocketPy-Team/RocketPy at 9bd6ad3, `data/rockets/`. [L2] NCSU-High-Powered-Rocketry-Club/AirbrakesV2 at afdcecb,
  `launch_data/`. [L3] werocketry/Hyperion-II at efda132. [L4] werocketry/post-flight-analysis at 7ba6ee2. [L5]
  RIT-Launch-Initiative/flight-data at ffa9f44. All on <https://github.com/>.
- [N1] NC State 2025 flight readiness report and [N2] post-launch report (PDF p. 15, printed 9), under
  <https://ncsurocketry.org/wp-content/uploads/2025/>. [N3] <https://ncsurocketry.org/senior-design-2025-2026/>.

[adr-352]: ../decisions/0352-the-2026-11-16-review-speed-off-the-rail-held-to-accelerometer-logs-predictions-first.md
