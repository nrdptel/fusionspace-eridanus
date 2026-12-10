# What a real rail takes from the speed a rocket leaves it at

This note sizes what friction on the rail buttons or lugs takes from a rocket's rail-exit speed, and how far measured
exit speeds sit from a simulation's, for [M2.14](../ROADMAP.md): its rule ([ADR-352][adr-352] decision 1) counts a
prediction above the accelerometer's reading as fast, the flattering side. The sensor's errors are in
[accel-scale-at-boost](accel-scale-at-boost.md) and [accel-bias-after-pad-zero](accel-bias-after-pad-zero.md).
Trust: the coefficients are makers' measurements at speeds far below a rail's; the losses are arithmetic on assumed
rockets, by two scripts written apart; the flight cases are six, four from one team. **Inference** marks this note's
arithmetic. Read 2026-12-10.

**In short.** Makers measured dry acetal (Delrin) sliding on steel at 0.30 to 0.35, and nylon at 0.17 to 0.43. No
maker's table found gives a polymer on anodized aluminum. On a 4 in rocket on a rail 5° off vertical in a 20 mph
crosswind, a coefficient of 0.35 takes 0.7% to 1.8% of the exit speed at thrust-to-weight 5, 0.4% to 0.8% at 10, and up
to 4.2% with both buttons aft of the center of mass. Leaving friction out makes the predicted speed read high, the
flattering side for every rail-exit minimum. But in six flights with a measured exit speed beside a simulation, the
misses run from −27% to +48%, two fast, three slow, one unsigned, none laid to friction. The motor's start, the mass,
the sensor and the point of travel each move the speed more: friction alone is unlikely to set the sign of
`bias.rail-exit`.

## 1. What HPR Sim's rail does today

The library has Coulomb friction, μ|N|, on the rail's net reaction across the axis, |N₁ + N₂| (`rail.rs`;
[Rigid-body flight](../physics/flight.md#phases), which notes that a moment across two buttons makes the true
friction, μ(|N₁| + |N₂|), larger). The coefficient defaults to zero, since no source gave one, and `hpr sim` can't set
it ([Stability for certification](../stability-for-certification.md#rail-exit-speed)). RocketPy's rail phase has no
friction term [R1, line 1939].

## 2. Sliding friction of guide materials

DuPont's guide gives these on steel, dry, by its thrust-washer test at 23 °C, 2.1 MPa (300 psi) and 3 m/min (10 ft/min).
It calls the coefficient "not a material constant" [F1, Table 7.01, pp. 42–43].

| pair | static | sliding |
|---|---|---|
| Delrin 100, 500, 900 (acetal) on steel | 0.20 | 0.35 |
| Delrin 500 CL (lubricated); Delrin AF (PTFE fiber), on steel | 0.10; 0.08 | 0.20; 0.14 |
| Zytel nylon on steel, least to most | 0.31–0.74 | 0.17–0.43 |
| PC on steel; ABS on steel; PBT on steel (test not stated) | 0.50; 0.50; 0.40 | not given |

- **A second acetal test.** Block-on-ring at 0.5 m/s and 10 N: Delrin 100 slid at 0.30, Delrin 500 at 0.33, the
  lubricated and PTFE grades at 0.18 to 0.27 [F2, pp. 10–11]. Friction rises as the load falls (p. 4).
- **Anodized aluminum.** A corundum ball on freshly anodized 1050 and 6082 aluminum slid at about 0.4 (a mixed
  sulfuric-oxalic anodize) to 0.7 (phosphoric) static at 1 N, against nearly 1.0 bare; lower at 10 N, and speed did not
  change it [F3, pp. 200–204]. **Inference:** a metal guide in an anodized slot may sit near 0.4 to 1.0; for polymer
  buttons the steel rows are the nearest sourced values. A liner maker ranks hard anodize well, with no number [F4].
- **What is missing.** For a plastic lug on a steel rod the PC, ABS and PBT rows are the nearest (**Inference**). Every
  test ran at 0.5 m/s or slower; a guide leaves at 10 to 25 m/s, where no source bounds friction.

## 3. The side loads, and how two guides share them

- **The weight on a tilted rail,** m g sin θ at the center of mass: 8.7% of the weight at 5°.
- **The crosswind.** The air meets the rocket at an angle α whose tangent is the wind across the rail over the rocket's
  speed, 90° at rest. At small α the side force is the normal-force slope times α. At large α crossflow drag adds η C_dn
  (A_p/A_ref) sin²α: C_dn ≈ 1.2 at low speed, A_p the side's planform area, η below 1 for a body's finite length [A1,
  eq. 2.12, pp. 8, 10, 15]. Both act on the relative air's dynamic pressure.
- **Thrust off the axis** by δ: T sin δ at the nozzle. No readable source gave a size for hobby motors.

The rocket can't turn on the rail, so two guides at x₁ and x₂ carry the net side force F and its moment M about the
center of mass. With dᵢ = xᵢ − x_cg, N₁ = (F d₂ − M)/(d₂ − d₁) and N₂ = (M − F d₁)/(d₂ − d₁). RocketPy splits its button
loads by the same statics [R1, lines 4208–4214]. When the force's line of action falls outside the guides' span, the
reactions take opposite signs and |N₁| + |N₂| exceeds |N₁ + N₂|: both buttons aft of the center of mass, or a large
turning moment from the wind.

**A rule of thumb (Inference).** With constant thrust T = n W, v² = 2 a s, so a side load N takes a share Δv/v ≈ μ (N/W)
/ (2 (n − cos θ)) of the exit speed: a harder-pushing motor loses less. The tilt alone, at μ 0.35, 5° and n 5: 0.35 ×
0.087 / (2 × 4.00) = 0.38%. A crosswind on the pad adds about ½ρw² η C_dn A_p: for a 4 in, 2 m, 5 kg rocket in 8.94 m/s,
½ × 1.2 × 8.94² × 0.7 × 1.2 × 0.203 ≈ 8 N, 0.17 of its weight before the fins.

## 4. The loss on a 5° rail in a 20 mph crosswind (Inference)

**The rocket**, in a script kept with the cache: 2.0 m overall of 4 in (0.1016 m) body, 5 kg, constant mass, with a 0.40
m ogive; three fins, root 8 in, tip 4 in, span 4 in, sweep 4 in. Barrowman's method gives 9.12 per radian, center of
pressure 1.510 m from the nose; the center of mass is 1.5 calibers ahead. Buttons 5 cm ahead of the center of mass and
10 cm from the tail. Crossflow η 0.7, C_dn 1.2, at 1.105 m; drag coefficient 0.5; air 1.2 kg/m³; constant thrust; rail
in the wind's plane. Loss in percent of the frictionless exit speed, as net reaction / each guide counted:

| T/W | rail | v, no friction | leans | μ 0.2 | μ 0.35 | μ 0.5 | μ 1.0 |
|---|---|---|---|---|---|---|---|
| 5 | 1.5 m | 10.85 m/s | downwind | 0.82 / 1.01 | 1.43 / 1.78 | 2.05 / 2.55 | 4.13 / 5.17 |
| 5 | 1.5 m | 10.85 m/s | upwind | 0.41 / 0.66 | 0.72 / 1.16 | 1.03 / 1.66 | 2.06 / 3.34 |
| 5 | 3.66 m | 16.94 m/s | downwind | 0.90 / 1.04 | 1.58 / 1.83 | 2.26 / 2.62 | 4.54 / 5.30 |
| 5 | 3.66 m | 16.94 m/s | upwind | 0.50 / 0.69 | 0.87 / 1.20 | 1.24 / 1.73 | 2.47 / 3.47 |
| 10 | 1.5 m | 16.27 m/s | downwind | 0.39 / 0.46 | 0.69 / 0.81 | 0.99 / 1.15 | 1.99 / 2.32 |
| 10 | 1.5 m | 16.27 m/s | upwind | 0.21 / 0.30 | 0.38 / 0.53 | 0.54 / 0.76 | 1.08 / 1.52 |
| 10 | 3.66 m | 25.40 m/s | downwind | 0.45 / 0.48 | 0.79 / 0.84 | 1.12 / 1.20 | 2.26 / 2.42 |
| 10 | 3.66 m | 25.40 m/s | upwind | 0.27 / 0.32 | 0.47 / 0.56 | 0.67 / 0.80 | 1.35 / 1.61 |

- **Each guide counted** adds 6% to 62% here. With the forward button 20 cm aft of the center of mass, the T/W 5, 1.5 m,
  downwind cell at μ 0.35 goes from 1.43% to 4.17%.
- **Other inputs, same cell.** A slope of 5 per radian: 1.33 / 1.75; 25: 1.83 / 1.94; thrust 5 mrad off the axis (an
  illustration): 1.54 / 1.63. The 5° tilt alone, without friction, raises the exit speed by 0.048% at T/W 5.
- **An independent check,** a script written apart, flew a 6 kg 4 in rocket and a 1.5 kg 66 mm one. At μ 0.4, T/W 5, the
  4 in lost 0.71% to 1.74% on the net reaction; with both guides aft of the center of mass and each guide counted, the
  4 in lost 3.0% and the 66 mm 3.9%.

## 5. Measured rail-exit speeds beside a simulation

Only flights with a measured speed and a prediction for the same flight count; most reports give a prediction alone. The
miss is (predicted − measured)/measured, positive fast (**Inference**). Fast: 2 (cases 1, 3); slow: 3 (2, 4, 5);
unsigned: 1. No team laid a measured miss to friction.

| # | flight | motor; rail | method | measured | predicted | miss |
|---|---|---|---|---|---|---|
| 1 | NC State 2017 [M1] | L2200G | video, 240 fps | 48 ft/s | 71 ft/s (see below) | +48% |
| 2 | NC State 2019 [M2] | L1150R; 10 ft | unnamed altimeter | 69.25 ft/s | 64.45 ft/s, RockSim | −6.9% |
| 3 | NC State 2025 [M3] | L1520T; 12 ft | unnamed | 63.78 ft/s | 70.18 ft/s, RocketPy | +10.0% |
| 4 | NC State 2026 [M4] | L1390G; 12 ft, 3° | flight computer | 101.69 ft/s | 74.2 ft/s, OpenRocket | −27.0% |
| 5 | Prometheus 2022 [M5] | M1520; 5.18 m | two AltOS logs | 26.59; 26.23 m/s | 25.256 m/s, RocketPy | −5.0%; −3.7% |
| 6 | Notre Dame 2020 [M6] | L1395; 3.353 m | accelerometer | 12.43–13.66 m/s | 13.044 m/s, RocketPy | −4.5% to +4.9% |

- **Case 1.** The rocket moved 1 ft in five frames; a frame either way spans 40 to 60 ft/s. The team blamed a rail
  button moved on launch day, not saying how it acted [M1, p. 52]. Page 52 calls 71 ft/s OpenRocket's; page 41 gets 70.9
  from a constant-force formula without friction or drag for a 12 ft rail, and 50.4 for 8 ft.
- **Cases 2 to 4.** Case 2 names no sensor, and that year's report names only barometric altimeters, which can't resolve
  this speed (**Inference**). In case 3 a small flame burned about 3 s before full thrust [M3, p. 9]. Case 4's team
  blamed "a slight motor over performance" [M4, p. 8], yet its peak acceleration read below the prediction, 7.8 g
  against 8.27 g, so the reading is suspect (**Inference**).
- **Case 5, from public logs.** RocketPy prints its speed as the forward button leaves, after 5.18 − 0.69 = 4.49 m [M5].
  The two boards' axial acceleration, 100 samples a second, integrates to 26.59 and 26.23 m/s there [M7]; this note
  re-ran it. The thrust file and the example's loaded mass, held constant, give 25.07 m/s (25.20 with the propellant
  burning off), so the rocket climbed with 8% to 12% more acceleration than they allow: a harder start or a lighter
  rocket.
- **Case 6, from a public log.** At 400 samples a second, the 0.12 s before the rise average 0.844 g, not 1 g [M7]. Read
  as an offset, a scale error or logged minus 1 g, the speed after 1.462 m is 12.59, 13.66 or 12.43 m/s: the sensor
  model alone sets the sign.

## 6. What the misses come from

- **The motor's start** sets the sign most often: a harder start than the file, or a lighter rocket, makes the
  simulation slow (case 5); case 3's sign rests on an unstated travel ([motor start](motor-start-rail-exit.md) §7).
- **The point of travel.** At near-constant acceleration Δv/v ≈ Δs/(2s). At the aft button's travel, case 5's logs give
  27.61 and 27.97 m/s, 5% faster; case 6's 14.6 to 15.9 m/s, about 17% faster (**Inference**). HPR Sim prints the speed
  as its aft-most guide leaves, RocketPy as the forward one does, and the Spaceport America Cup's minimum counts the
  travel until "only one rail button is connected" [N2, D&T-5.3.2]. ADR-352 fixes one travel for both.
- **The sensor and the mass.** Two boards on one flight agree within 1.4% (case 5); a 0.844 g pad reading spans ±4.7%
  (case 6). The mass enters like the thrust: the speed goes as the square root of the net acceleration. Friction, by
  contrast, only ever makes the simulation fast: 0.4% to 5.3% at T/W 5, μ 0.2 to 1.0 (section 4).

## 7. Binding and whip

No source found gives a measured loss of exit speed from a binding guide or a whipping rail. A Reaction Research Society
acceleration record shows fly-away guides dragging on a 24 ft tower from about 5.6 ft until clear, after a loose lower
guide, with no speed given [B2]. A thesis flight climbed about 8° from vertical, and the thesis reports speculation that
"one of the rail buttons may have slight stuck" [B1, p. 49]. Van Milligan found guides binding on a heavy rocket at a
contest and in twisted cradles [B3, pp. 13, 19]. *Peak of Flight* 683 names rod whip, with no number [N5, p. 7].

## 8. Which way leaving friction out errs

- **The predicted speed reads high,** since friction only takes energy, and every minimum looks easier to meet. NASA
  Student Launch requires 52 ft/s (15.8 m/s) at rail exit and a thrust-to-weight ratio of at least 5.0 [N1, reqs. 2.12,
  2.14, p. 12]. The Spaceport America Cup requires 25 m/s (82 ft/s) over the effective rail [N2, D&T-5.3.1]; the Space
  Grant Midwest competition, 45 ft/s off an 8 ft rail [N4, pp. 6, 24]. The NAR code asks for "a speed that ensures a
  stable flight", with no number [N1, p. 44].
- **The angle of attack off the rail reads small,** so the stability check just after it is flattered too. Taken as wind
  over speed, tilt ignored, at T/W 5, μ 0.35, leaning downwind, each guide counted: 40.0° against 39.5° frictionless on
  1.5 m, 28.3° against 27.8° on 3.66 m (**Inference**).

## What this suggests

- **A bound beside "no friction".** At makers' sliding coefficients, 0.2 to 0.5, a T/W 5 rocket in a 20 mph crosswind
  may leave 0.4% to 2.6% slower than printed, more with both buttons aft of the center of mass.
- **For M2.14a's predictions.** Expect friction to push `bias.rail-exit` fast by about 0.5% to 2% (**Inference**), less
  than the motor's start and the sensor; a fast tail from slow ignitions; and the average-thrust check to read slow on a
  fast-starting motor: 24.22 m/s at constant mass in case 5, 8% to 9% under the logs (**Inference**).
- **Two public flights.** Cases 5 and 6, public logs with their rails and guides stated, could join M2.14's public set.
- **Each guide's reaction.** `rail.rs` could take μ(|N₁| + |N₂|) (section 3), and `hpr sim` could expose friction.

## Open questions

- No measured friction for polymer buttons on hard anodize, at rail speeds, or for phenolic, paper or brass lugs;
  80/20's and button makers' pages unread. No size for a hobby motor's thrust misalignment (DTIC AD0742473: 403).
- NAR R&D reports titled in search results Hillson, "Rod Whip Analysis Methods" (NARAM-60), and Flanigan, "Simulation
  Testing Rail Launchers" (NARAM-61) need a member login; the index [B4] wasn't reachable to confirm. Forum thread
  160656 returned 403; threads 123404 and 175241 and other teams' post-launch reports weren't read.

## Sources

Read 2026-12-10; cached under `refs/` but B2, B4, M5, M6. N1 US government, N3 CC BY 4.0, R1, M5–M7 MIT; others cited.

- [F1] DuPont, *General Design Principles for DuPont Engineering Polymers* (2000), pp. 42–43,
  <https://www.emcoplastics.com/assets/pdf/acetal/General%20Design%20Principles%20for%20Engineering%20Polymers.pdf>.
- [F2] DuPont, *Delrin low wear / low friction* (L-12259, 2001), pp. 4, 10–11,
  <https://www.emcoplastics.com/assets/pdf/delrin/Delrin%20Low%20Wear%20Low%20Friction%20Brochure%20Dupont.pdf>.
- [F3] T. Matijošius et al., BALTTRIB 2017, pp. 199–206, doi:10.15544/balttrib.2017.36. [F4] igus, *DryLin R*, p. 5.
- [A1] L. H. Jorgensen, NASA TR R-474 (1977), pp. 8, 10, 15, <https://ntrs.nasa.gov/citations/19770026166>.
- [R1] RocketPy, `rocketpy/simulation/flight.py` at d703905 (2026-12-02), lines 1939, 4208–4214.
- [N1] NASA, *2027 Student Launch Handbook*, pp. 12, 44,
  <https://www.nasa.gov/wp-content/uploads/2026/08/g-739882-2027-sli-handbook-508-aug5.pdf>.
- [N2] ESRA, *2027 IREC Design, Test, Evaluation Guide*, Rev P1 (2026-10-15), §5.3, p. 19,
  <https://www.esrarocket.org/s/2027-IREC-DTEG-REV-P1.pdf>. [N3] its 2023 v2.2.8, §10.2, p. 32 (30 m/s then).
- [N4] Space Grant Midwest High-Power Rocketry Competition handbook 2025–2026 v5, pp. 6, 24,
  <https://dept.aem.umn.edu/mnsgc/>. [N5] Apogee Components, *Peak of Flight* 683 (2026-07-23), p. 7.
- [M1] NC State, 2017 FRR, pp. 41, 52. [M2]–[M4] NC State, 2019 FRR addendum p. 14; 2025 post-launch report p. 9; 2026
  post-launch report pp. 7–8. All at <https://ncsurocketry.org/>.
- [M5], [M6] RocketPy's Prometheus 2022 and NDRT 2020 examples, <https://docs.rocketpy.org/>; [M7] their logs.
- [B1] T. Bohrer, San José State thesis (2017), p. 49. [B2] W. R. Claybaugh II, Reaction Research Society, 2026-09-29.
  [B3] T. Van Milligan, NARAM-52 R&D report (2010), pp. 13, 19. [B4] NAR R&D index,
  <https://www.nar.org/content.aspx?page_id=22&club_id=114127&module_id=674799>.

[adr-352]: ../decisions/0352-the-2026-11-16-review-speed-off-the-rail-held-to-accelerometer-logs-predictions-first.md
