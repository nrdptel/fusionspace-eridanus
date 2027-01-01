# What launcher tests and hobby logs measured as the last guide leaves the rail

This note gathers what has been measured of tip-off, the turn a rocket picks up while its last guide alone holds it,
and sizes its causes: gravity's pivot about that guide, the crosswind, the guides' play and the launcher's motion. It
serves [M1.14b12][m1-14b12] and [issue #1538][i1538] (at 9.7° to 25.6° HPR Sim's normal-force coefficient was 1.23 to
2.71 times RocketPy's; every HPR Sim figure here predates [ADR-494](../decisions/0494-fins-at-large-angles.md)), and the
calm-air turns [the weathercock note](weathercock-turn-as-flown.md) left open. Trust: the tests are reports of 1955 to
1997 and one paper, none a finned rocket off a near-vertical rail, their splits resting on each report's own model; 50
of the 55 logs assume the rail's length. **Inference** marks this note's own arithmetic. Read 2026-12-17.

**In short: no launch, sled or flight test found measures a rocket's normal force or its turn at 10° to 26° near
rail-exit speeds, so nothing measured tells #1538's two coefficients apart yet.** Three launcher records measured the
rate as the last guide left: means of 5.4 to 21.6 °/s on a 7-inch missile, 9 to 11 °/s on spin rockets, 30 °/s off a
hanging rail. Gravity's pivot, which both codes fly, matched only a long, stiff tube; elsewhere the launcher set
the rate (a softer mount read 0 °/s against a 21.6 °/s mean), and doubling the play raised the mean 1.55 times and the
spread 2.1 times. Hobby logs leave the rail at a median 5.2 °/s, five times gravity's pivot, but the rail ride shakes at
3.65 °/s and the turn builds after release: calm-air turns are 9% done 0.1 s out. The forms differ most in their moment
about the aft guide (0.35 to 15.20 times), so a release rate measured on a stiff launcher with the wind known would
settle it; a turn in free flight would not, differing on NC State's rockets by 0.60° at most one second out against
2.4° to 3.6° from 2 m/s of error in the wind.

## 1. What launcher tests measured

| Test | Launcher, elevation | Exit speed | Measured as the last guide left |
|---|---|--:|---|
| 7-inch missile, 27 launches [1] | rails at −3°, 8° and 45° | not given | pitch rate means 20, 18.9, 5.4 °/s |
| 4.5-inch spin rocket, 57 rounds [2] | tubes 9 ft and 3.5 ft long | 63–67, 37–38 m/s | 9.1 to 11.3 °/s nose down |
| Slug missile, one firing [3] | canister | 10.7 m/s | angle −0.2° ± 0.25° (model −0.47°) |
| 68.4 kg test rocket [5] | hung below a 1.898 m rail, 15° | 27.6 m/s | 30 °/s nose down |

- **The 7-inch missile** [1]: oscillograph records of the attitude rates, read as the aft shoe left; 27 of 46 launches
  are tabled. Without its first missile, which left a softer rail mount at 0 °/s, the 8° group's mean is 21.6 °/s.
  Winds of 3 to 21 kt left no pattern in the yaw rate. No mass, inertia, shoe spacing or exit speed is given.
- **The spin rockets** [2]: a mirror in the nose, filmed at high speed. The report's gravity correction is
  9.2 °/s off the 9 ft tube and 18 to 22 °/s off the 3.5 ft one, so the measured mean is 0.98 to 1.19 times it off the
  long tube and 0.51 times off the short (**Inference**). Doubling the play from 0.01 to 0.02 in raised the mean
  cross-spin from 13.9 to 21.4 °/s and its standard deviation 2.1 times.
- **The slug** [3]: at its design thrust the model gives −10 or −13.5 °/s with ±0.5° of thrust misalignment, at the
  weaker thrust fired −18 °/s; on a heavier missile, gravity's −9.3 of −8 to −11 °/s. **The hanging rail** [5]: 0.644 m
  between hangers, pitch inertia 38.5 kg·m², center of mass 1.176 m ahead of the aft hanger; gravity gives 8.5 °/s,
  0.28 of it (**Inference**). The paper's model blames the support shaft's twist; in it, rail length gives 12 to 50 °/s.
- **A fast-spinning rocket** [4]: range data read 11 to 17 °/s; its report computes 0.03 °/s from tip-off, 15.3 from
  the body bending, for a 105 mm rocket spun to 987 rad/s in a tube.

## 2. What set the rate in those tests

| Cause | Sign | Size in the tests (measured, or a report's model) | Source |
|---|---|---|---|
| Gravity's pivot | nose down | measured 0.98–1.19 times it (9 ft tube), 0.51 (3.5 ft), 3.5 (hung rail) | [2], [5] |
| The mount | either | a softer mount, 0 against 21.6 °/s; a twisting shaft, 12 to 50 °/s (model) | [1], [5] |
| Guide play | either | doubled: the mean 1.55 times, the spread 2.1 times | [2] |
| Thrust misalignment | either | ±0.5° moves the slug's modeled rate between −10 and −13.5 °/s | [3] |
| Crosswind | either | 3 to 21 kt: no pattern in the yaw rate; unbounded | [1] |

- A Nike-Apache budget assumed 7.5 °/s (3σ) of tip-off in each plane, its largest term [7]; sounding rockets moved to
  launchers that free both guides at once [7], [10]. A 3, 6 or 10 ft launcher made no significant difference to an M33
  rocket's dispersion [8]; Stippes's reports are analyses only [9]. **Inference:** gravity's term goes with the sine of
  the tilt from vertical, so a 0° to 10° hobby rail gives 0 to 0.17 of a level rail's; no test bounds the rest there.

## 3. The two codes' tip-off, and a closed form for it

- **One method.** RocketPy's phase [11] and [HPR Sim's](../physics/flight.md#tip-off) hold the pivot's acceleration
  across the rail and the roll at zero; beyond the normal force only friction differs, and neither carries play or flex.
  On RocketPy's normal force they agree within 0.003 °/s on all 26 flights ([the report][report]).
- **A closed form** (**Inference**). Thrust, drag and the guide's own acceleration act along the axis, through the
  pivot; only gravity's part across the rail turns the rocket, as a physical pendulum [12], while the guide spacing
  s passes: ω = g sin ψ · m ℓ s / ((I_cg + m ℓ²) V̄), with ψ the rail's tilt from vertical, ℓ the center of mass ahead
  of the aft guide and V̄ the mean speed. On RocketPy's 12 tilted-rail designs it gives 0.966 to 1.002 of RocketPy's
  still-air rates (median 0.995): 2.2 °/s against 2.26 where 1.41 m of spacing passes in 71 ms; vertical rails, none.
- **In a crosswind** the air's moment in gravity's place gives 0.91 to 1.00 of RocketPy's 20 mph rates and 0.88 to
  1.03 of HPR Sim's on 12 of 13 (**Inference**). The rate goes with the moment about the aft guide, where the forms
  differ more than in the coefficient: HPR Sim's moment is 0.35 to 15.20 times RocketPy's and its rate 0.24 to 16.25
  times, farther nose-right on all 13 by 0.136 to 4.011 °/s ([the report][report]). The rest is the arm: body lift
  acts well ahead of the guide (on Bella Lui the force sits 0.28 m ahead of it, RocketPy's 0.03 m).

## 4. On a hobby rail: pivot, play and whip (Inference)

- **Gravity's pivot**, the closed form on four public designs on 6 and 8 ft rails: 0.3 to 1.8 °/s on rails at 2.5° to
  10°, none on a vertical rail. HPR Sim flies the public synthetic 54 mm design off at 0.42 to 1.66 °/s, and its tilt
  one second out grows 0.04° to 0.17° more with the phase than without.
- **Guide play**, from makers' drawings: a 1515 slot's 0.320 in [13] against a button tapered to 0.29 in [14] leaves
  0.76 mm; a 1010 slot's 0.256 in [13] against the 6.4 mm waist in public design files, about 0.10 mm. The rocket can
  leave cocked by the play over the spacing: up to 0.15° on 1515 and 0.02° on 1010 at 0.3 m, 0.08° to 0.18° on two
  lugs, 0.7° to 1.0° on one [15]. A rattle as the moment reverses could add √(2αc/s), 2 °/s (Calisto, 1515): unbounded.
- **Whip**, a beam sketch: the rail a cantilever clamped rigidly at its base, the rocket a mass sliding up it under a
  steady side load. Per newton, 6 to 12 ft of 1010 or 1515 [13] hands the rocket 0.007° to 0.06° and 0.05 to 0.45 °/s
  at exit; a 5 kg rocket on a 5° 1010 rail of 8 ft leaves with 0.20° and 0.88 °/s, on 1515 with 0.06° and 0.39 °/s.
  The rail bends away from the load, down range on a tilted rail and downwind in a crosswind. No ground rail's whip
  was found measured; hung rails moved 0.8° as a rocket left [6] and 1° to 3.2° in a 0.4 s ride [16]: soft, unbounded.

## 5. What 55 public logs show at rail exit

The weathercock note's logs (10 MicroStrain at 424 to 1,000 Hz, 4 FIRM at 91 Hz, 16 Blue Raven at 500 Hz, 25 Altus
Metrum at 100 Hz [17–21]) give the pitch-and-yaw rate in 20 ms means at the exit found from travel (**Inference**):

| Lateral rate or swing | Median | Quartiles |
|---|--:|--:|
| On the rail, the floor | 3.65 °/s | 2.21 to 6.30 |
| At rail exit | 5.17 °/s | 2.96 to 11.3 |
| Peak in the first 0.2 s | 19.9 °/s | 9.7 to 29.3 |
| Swing by + 0.1 s; by + 1 s | 0.85°; 10.31° | 0.34 to 1.38; 5.25 to 13.92 |

- **The rail ride is noisy.** The exit rate beats the pad's noise (a median 0.22 °/s) on all 55, the floor's median on
  35 and its 90th percentile on 23, and it tracks the floor (Spearman's ρ = +0.62): motor vibration, play and whip all
  reach the floor, and no log tells them apart. An exit 0.3 m off along the rail moves the rate a median 1.1 to 1.4 °/s.
- **No step, a ramp.** On NC State's 1,000 Hz logs the rate rises smoothly over about 0.12 s; on 36 flights with a clear
  rise it starts a median 0.067 s before the computed exit, as the forward guide leaving or a shorter rail would give.
- **Gravity's part is small.** A generic bound gives a median 1.06 °/s; the exit rate tops it on 51 of 55, with no trend
  in the rail's tilt (ρ = +0.15, p = 0.28) or the wind's angle (ρ = −0.15, p = 0.34). On NC State's own guides and
  measured inertias it gives 0.50 to 1.35 °/s on four flights that logged 0.8 to 5.6 °/s [19], [20].
- **The one clear tip-off is a 20° rail:** NC State's 2026 rocket left an 8 ft rail canted 20° at about 28 °/s, 3.2
  times gravity's 8.7 °/s on its geometry, the rate rising from 0.2 s before exit [20]. The rest is unassigned.

## 6. What turns a rocket in calm air

- **The turn comes after the rail.** Of the 11 flights in under 2 m/s, 5 leave faster than their floor's 90th
  percentile; a median 9% of the swing at + 1 s is done by + 0.1 s (8% on the 8 that turn over 2.5°). Four swing 12° to
  25° as their rate climbs from 1.6 to 12 °/s at exit to 23 to 40 °/s 0.3 to 0.7 s later: a moment acting after release
  (**Inference**). A kick alone (rate over weathercock frequency) swings 1.3° to 4.0° at 5.2 °/s on NC State's figures.
- **Ranked by + 1 s on a 2.5° to 5° rail** (**Inference**): thrust misalignment of 0.1° to 0.5°, 1.4° to 7° in any
  direction (half the burnout turn in [thrust misalignment](hobby-thrust-misalignment.md) §5); a mean wind under
  2 m/s, 1.7° to 1.8°; the path's gravity turn, 0.18° to 0.45°; rigid-clamp whip, 0.03° to 0.5°; gravity's pivot, 0.04°
  to 0.09°; play, up to 0.15°. Only the misalignment reaches the logs' median of 3.3°; a soft mount, a rattle and gusts
  are unbounded.

## 7. Could any of it tell #1538's two coefficients apart?

- **Not a turn in free flight.** NC State's two rockets have public geometry and measured inertias [19], [20]. A planar
  sketch of their five flights with stated rail, wind and margin (60 cases over four winds and three leans) puts the
  angle of attack at exit at 7.0° to 20.2° in the stated and ERA5 winds (**Inference**). There HPR Sim's form gives 1.20
  to 1.57 times the normal force but 0.86 to 0.95 times the restoring moment, its body lift ahead of the center of mass.
  With the pivot about the aft guide added, over all 60 cases release rates differ by 0.02 to 1.2 °/s and turns by at
  most 0.36° at + 0.2 s and 0.60° at + 1 s; 2 m/s of wind error moves the + 1 s turn 2.4° to 3.6°, and the logs swing
  1.7 to 2.3 times the sketch.
- **A release rate could.** The report's 20 mph rates differ 1.5 times or more on all 13 designs, so one measured to
  ±30% with the inertia, spacing, speed and wind known names the nearer moment (**Inference**). The differences, 0.136
  to 4.011 °/s, sit at or under the logs' rail floor: it takes a stiff launcher, a quiet gyro, timed guide release,
  a slow exit in a steady crosswind and the wind at ignition to a few tenths of a m/s.

## What this suggests

- **#1538 stays with the tunnel data** ([M1.14e][m1-14e]'s [measured normal forces](finned-normal-force-at-angle.md)).
  A purpose-built test (a stiff rail, a gyro floor under 1 °/s, timed guide release, a measured crosswind) would settle
  the tip-off's moment on any design whose two forms differ 1.5 times.
- **A closed-form check of the phase:** within 3.4% of both codes' still-air rates and 12% of their crosswind rates on
  12 of 13; a test pinning a thrusting rocket's release rate to it would guard [M1.14b12][m1-14b12] against changes
  that aren't the normal force. It moves no number.
- **A known risk, with sizes:** both codes leave out play and launcher motion, which set the rate in the missile tests
  (0 to 3.5 times gravity's pivot). On rigid hobby clamps the sketch gives up to 0.4° and 1.0 °/s down range with the
  pivot, so leaving them out reads a tilted rail's turn low; a soft mount is unbounded. The pivot itself moves an
  apogee by at most −0.414% on RocketPy's 26 flights ([the reference][reference]).
- **The calm-air turn belongs to [M1.14f][m1-14f]:** it builds after the rail, so look to thrust misalignment and
  gusts. **The logs are a band, not a bar:** exits at 3.0 to 11.3 °/s (quartiles) over a 3.65 °/s floor can't confirm
  or refute a modeled tip-off under the floor.

## Open questions

- Not reached: Stippes's reports at IDEALS (HTTP 403; DTIC's copies read); [4]'s sources RD-72-25 and RT-TR-72-17; NAL
  TM-72 and TM-90 on small rockets in ground wind; an Aerobee flight's aft-shoe load cells (no values in NASA's
  compendium); a 2026 multiple-launcher tip-off paper (doi 10.1007/s42452-026-09220-w, login); Rocketry Forum threads.
  Not opened: Vanderbilt's 2016 CDR, CURE's 2024 IREC report and Georgia Tech's 2018 FRR, with launch-rail analyses.
- The logs lack guide stations, rail lengths on 50 of 55 flights and rail headings; FIRM's raw logs aren't public (its
  91 Hz file blurs under about 33 ms). No maker publishes a 1010 button's waist or the play square to the rail's face.
- HPR Sim gives the synthetic 54 mm design 0.11 to 0.13 °/s at release on a vertical rail in still air, where gravity
  has no moment about the guide. Not traced; its buttons sit 60° round the body, their mass off the axis a candidate.

## Sources

All read 2026-12-17; downloads are cached under `refs/`, never committed. [1], [3], [8] and [10] are US government
works, public domain; RocketPy and NC State's AirbrakesV2 and FIRM are MIT; [6] is CC BY 4.0, [16] CC BY; the rest are
cited only. DTIC numbers are the Internet Archive's items (`https://archive.org/details/DTIC_<number>`).

1. J. H. Knoblach, *T7 and MT7 Missile Launch Transients Data Reduction*, US Army, 1974, pp. 3–15; DTIC ADA003241.
2. W. J. Harrington, R. C. Bullock, *Gun-Boosted Rocket System*, 1962, pp. 100–108, Tables 6.1, 6.3; DTIC AD0294752.
3. D. A. Bittle, *TACAWS/FMTI Launcher Simulation*, US Army, 1997, pp. 12, 15; DTIC ADA324176.
4. J. W. Reece and others, *Launch Tube and Rocket Interaction*, Auburn, 1974, PDF pp. 31, 64, 86; DTIC AD0779494.
5. N. Tomita, Trans. JSME C 61 (583), 922–929, 1995, §5, Figs. 7–14. <https://doi.org/10.1299/kikaic.61.922>
6. T. Shoyama and others, Aerospace 8, 289, 2021, p. 7. <https://doi.org/10.3390/aerospace8100289>
7. G. R. Conrad and others, unguided rocket ballistics conference, 1967, pp. 153–156; DTIC AD0661631.
8. V. Kucher, *Effect of Launcher Length on the Dispersion of the 4.5-Inch Rocket M33*, 1955, pp. 7–8; DTIC AD0803079.
9. M. Stippes, *Analysis of Missile Launchers*, Parts R and Q, University of Illinois, 1962; DTIC AD0285042, AD0285358.
10. V. W. Horton, W. E. Messing, NASA TN D-1279, 1963, PDF p. 4. <https://ntrs.nasa.gov/citations/19630002316>
11. RocketPy pull request #920, tip-off flight phase, 2026. <https://github.com/RocketPy-Team/RocketPy/pull/920>
12. OpenStax, physical pendulum, §15.4. <https://openstax.org/books/university-physics-volume-1/pages/15-4-pendulums>
13. 80/20 Inc., catalog pp. 2-16, 2-34 (slot openings) and 1010, 1515 product pages (second moments; Wayback copies).
14. eRockets, ERX 9076 rail buttons for 15/15 rail. <https://www.erockets.biz/>
15. Apogee Components, lugs 13052, 13057. <https://www.apogeerockets.com/Building_Supplies/Launch_Lugs_Rail_Buttons>
16. T. Shoyama, Wada, Oda, Aerospace 13(8), 709, 2026, pp. 9–12, Table 3. <https://doi.org/10.3390/aerospace13080709>
17. NC State, AirbrakesV2 at 6c04b5f8cff8. <https://github.com/NCSU-High-Powered-Rocketry-Club/AirbrakesV2>
18. NC State, FIRM at 41e303b2, and the 2025–26 logs. <https://ncsurocketry.org/senior-design-2025-2026/>
19. NC State, 2025 FRR, PDF pp. 18, 22, 27, 57–58, 167, 183, under <https://ncsurocketry.org/wp-content/uploads/>.
20. NC State, 2026 FRR, PDF pp. 15–19, 43, 48, 88, 147, and 2026 PLAR, pp. 12–13, under the same.
21. MicroStrain 3DM-CX5-15, TDK ICM-45686 datasheets; other logs as [the rail tilts](rail-tilt-as-flown.md) lists.

[i1538]: https://github.com/nrdptel/fusionspace-eridanus/issues/1538
[m1-14b12]: ../decisions-and-roadmap.md#m1-14b12
[m1-14e]: ../decisions-and-roadmap.md#m1-14e
[m1-14f]: ../decisions-and-roadmap.md#m1-14f
[report]: ../../validation/reports/tip-off-model.md
[reference]: ../../validation/reports/tip-off.md
