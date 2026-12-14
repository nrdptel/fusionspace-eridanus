# How far hobby rockets turn into the wind in their first seconds off the rail

**In short: real rockets turn about as far as the wind's angle at rail exit, near twice what HPR Sim turns, but the
turn HPR Sim misses is worth about a point of apogee, not the +8.01% bias.** Public logs of 55 flights lean a median
2.4° from vertical at rail exit and 10.5° one second later; the turn is nearly done in that second. On the 20
three-axis flights with a wind, the axis swings a median 1.13 times atan(w/V), the angle of attack a vertical rail
leaves (w: ERA5's 10 m wind, V: the speed off the rail; Spearman's ρ = +0.48, p = 0.035). HPR Sim leans 0.47 of it
two seconds out over six public setups, as a rigid-body model does. On 8 flights of the private collection flown as
its report flies them, the logged turn two seconds out exceeds HPR Sim's on 7, by a median 3.5°. Yet the collection's
apogee error doesn't grow with the wind (ρ = −0.19, p = 0.27, 37 flights), and 3.5° more turn in 3 to 5 m/s of wind
lowers a brisk demo design's apogee by 0.7% to 1.4%, about an eighth of the 60 flights' +8.01%. **How far to trust
it:** ERA5's wind misses soundings by 1.7 to 2.1 m/s a component and holds no gusts, 50 of 55 public rail lengths are
assumed, no three-axis log gives a heading, 8 of 11 public flights in under 2 m/s of wind still turn over 2.5°, and
the collection's comparison rests on 8 flights. Measured 2026-12-14; it follows [the rail tilts](rail-tilt-as-flown.md).

## 1. The turn in public logs

The pad logs of [the rail tilts](rail-tilt-as-flown.md) §3, read through the boost: NC State's AirbrakesV2 (a
3DM-CX5-15 inertial unit, 10 flights) [1] and FIRM board (4) [2], 16 Blue Raven files [3] and 25 Altus Metrum exports,
whose `tilt` column AltosUI integrates from the pad's angle [4]; the other gyros, less their pad mean, are integrated
here from the pad attitude, agreeing with the 3DM-CX5-15's own filter to a median 0.04° and the Blue Raven's own tilt
to 0.55°. Rail exit is where travel reaches the rail's length: stated on 5 flights, else 2.44 m, or 3.66 m at Student
Launch week and IREC [5]. The wind is ERA5's 10 m wind (Open-Meteo) at the log's site and minute, on 43 flights [6].

| Tilt from vertical | Rail exit | Exit + 1 s | Exit + 2 s | Exit + 3 s |
|---|---:|---:|---:|---:|
| Median | 2.44° | 10.54° | 9.85° | 11.03° |
| Interquartile range | 1.44° to 3.68° | 5.71° to 14.65° | 6.66° to 14.47° | 7.14° to 15.15° |

- **The turn comes in the first second:** the tilt grows a median 6.55° by + 1 s (quartiles 3.10°, 11.21°) and
  7.79° by + 3 s. At + 3 s, 28 of 54 flights lean over 10°, 14 over 15° and 6 over 20° (largest 37.7°, off a 20° rail).
- **It grows with atan(w/V).** The three-axis swing by + 1 s (the angle between the axis at exit and then) is a median
  1.13 times atan(w/V) (interquartile range 0.95 to 1.50, n = 20; ρ = +0.48, p = 0.035); on NC State's 14 flights,
  the best sensor, ρ = +0.75 (p = 0.003). Over all 43 with a wind, the change in tilt by + 1 s gives ρ = +0.34
  (p = 0.027), a median ratio of 0.85 (quartiles 0.37, 1.33). Permutation tests, 100,000 shuffles, seed 20261214.
- **Not the rail's lean, nor (measurably) the margin:** ρ = +0.10 with the rail angle (p = 0.48), −0.39 with the exit
  speed (p = 0.003); margins are known on 7 flights only. 15 of 22 Altus GPS tracks head to the wind's side (p = 0.13).
- **Floor and errors:** of 11 flights in under 2 m/s, 8 turn over 2.5° by + 1 s (median 3.3°, up to 25°). Boards flown
  together differ by a median 0.87° at + 1 s (largest 2.62°), so a turn under 3° isn't told from zero; g-sensitivity
  adds a median 0.33° by + 3 s (1.6° at datasheet limits) [13]. w is a mean; ERA5's 10 m gusts here ran 2.4 to 15.4 m/s.

NC State states each flight's rail, wind and margin [1, 7], the best public cases (exit speed from the log):

| NC State flight | Rail, length | Wind stated, ERA5 | Margin | Exit speed | atan(w/V) | Tilt at exit, + 1 s, + 3 s |
|---|---|---|---:|---:|---:|---|
| 2025-03-08, club | 5°, 8 ft | 13 mph, 7.5 m/s | 2.63 cal | 20.4 m/s | 20.2° | 2.5°, 21.3°, 29.0° |
| 2025-05-04, Huntsville | 5°, 12 ft planned | 7 mph, 3.4 m/s | 2.09 cal | 25.3 m/s | 7.7° | 5.6°, 12.6°, 14.0° |
| 2026-02-21, club | 20°, 8 ft | 11.5 mph, 3.3 m/s | 3.45 cal | 17.0 m/s | 11.0° | 22.1°, 31.2°, 37.7° |
| 2026-04-04, club | 1°, 15 ft | 12.3 mph, 4.1 m/s | 3.30 cal | 24.7 m/s | 9.4° | 3.6°, 6.8°, 11.1° |
| 2026-04-24, Huntsville | 3°, 12 ft | 14.69 mph, 3.7 m/s | 3.22 cal | 20.8 m/s | 10.0° | 3.5°, 13.3°, 16.1° |

The logs read the rails 0.5° to 2.6° off the teams' settings; the teams' exit speeds differ from the integration by
−23% to +49%. The first report blames "significant weather cocking off of the rail", about 25° of onboard pitch [7c]
(the log: 25.9° at + 2 s); the third flew "functionally identical" to 35.5° [7e] (the log: 31.2° to 37.7°).

## 2. What reports and photos say

Of 3,777 cached report texts screened, 263 name a turn and 23 were read at the pages cited: 22 flights report a turn
off the rail, its absence, or a check of a code's attitude against the flight [7–10]. A sample:

| Team, flight | Rail | Wind stated | Exit, margin | Turn, how seen | Apogee against prediction |
|---|---|---|---|---|---|
| NC State, 2019-03-23 | 10 ft, 3° downwind | 10–14 mph | 69 ft/s, 2.25 cal | 33° upwind in about 2 s, photo | −22.8% |
| JMU, 2026-04-24 | 105 in, 2.1° | 11, gusts 17 mph | 71 ft/s planned, 2.46 cal | 19.7° photos, 11.6° GPS | −11.8% |
| JMU, 2026-03-31 | 105 in, 5° downwind | 11, then under 5 mph | 2.05 cal or more | 12° downwind | −17.5% |
| Notre Dame, 2023 | 7.9° | 17 mph | 92 ft/s, 3.16 cal | 40° at 80% of apogee, onboard | −0.6% |

- **Stated turns run 10° to 33° within about 1 to 2 s,** into the wind wherever a side is given, save a JMU rocket
  that ended 12° downwind as the wind fell under 5 mph [8]. The five flights without a stronger confound fell 11.8% to
  22.8% short of their teams' predictions; NC State's wind tables expected 3.9% to 8.2% from 0 to 20 mph [7a, 7c].
  Teams matched big turns in OpenRocket only by tilting the launch (JMU 17°, NC State 35.5°).
- **Three onboard checks found the codes close:** River City 2017's OpenRocket attitude stayed within 2.49° of its
  inertial unit's [9], Notre Dame 2023's zenith angle crossed 40° late as predicted [10], and a 6-DOF code matched a
  flight's lateral swing [11]. §1's last NC State flight turned 12.6° by + 3 s unreported (**Inference:** a chosen
  sample).

## 3. What theory expects

- **At rail exit** the air meets a rocket off a vertical rail at α₀ = atan(w/V₀) [12]: in 4.5 m/s, 16.7° at 15 m/s,
  12.7° at 20 m/s, 8.5° at 30 m/s. **The stiff limit** (an upper bound) snaps the axis to the air-relative velocity,
  then gravity bends it, dθ/dt = g sin θ / V_air. NASA's Shotput rocket took 55% of its wind effect in 1,000 ft [14].
- **A real restoring moment lags.** With Mandell's corrective moment ½ρV²A C_Nα (X_cp − X_cg) and its damping [15],
  the natural frequency grows with V, so a rocket aligns over a fixed distance, the wavelength
  λ = 2π √(I / (½ρA C_Nα (X_cp − X_cg))), not a fixed time; by then it has sped up and the wind's angle has shrunk.

A planar rigid-body model (18 kg, 0.157 m diameter, C_Nα 12 per radian, 4,200 N·s, thrust 7.9 times weight, 2 cal; λ
80 to 139 m from 3 to 1 cal) off a vertical rail in a steady 4.5 m/s wind leans into it 8.1° and 7.0° at + 1 and + 2 s
after a 15 m/s exit, 7.7° and 6.5° after 20 m/s, 6.4° and 5.7° after 30 m/s, losing 0.8% to 1.1% of apogee; the stiff
limit gives 21.1° and 22.9°, 15.6° and 16.9°, 10.1° and 10.9°, losing 2.9% to 12.9%. At thrust 4.0 times weight the
rigid 20 m/s turn is 9.5° and 8.8°; 1 to 4 cal moves the 2-s turn 5.5° to 8.2°; damping moves it under 1°, wind shear
adds 1.5° to 2.0° at + 2 s. **Inference:** the rigid model turns about half of atan(w/V); the logs' 0.85 to 1.13 needs
more wind at ignition than ERA5's mean, a quicker turn, or both.

## 4. How far HPR Sim turns

HPR Sim 0.1.0, a release build of 2026-12-14 with main's flight code at f3a5a08, flew six public setups (the
demo designs in `validation/fixtures/ork/loft-demo/`, RocketPy's Calisto and Bella Lui and a synthetic 54 mm
rocket from `validation/designs/`) at 0 to 9 m/s, on vertical and 5° rails, tip-off on and off: 480 flights. The axis
is the exported attitude's body +z ([frames](../physics/frames.md)). Vertical rail, 6 m/s of wind, tip-off on:

| Design, motor | Rail | Exit speed | Margin | atan(w/V) | Tilt + 1 s, + 2 s, + 3 s | Stiff limit + 2 s | Apogee |
|---|---:|---:|---:|---:|---|---:|---:|
| demo single, H128W | 3.0 m | 35.5 m/s | 4.4 cal | 9.6° | 6.7°, 7.0°, 7.5° | 11.1° | −1.0% |
| demo single, H45W | 1.0 m | 10.7 m/s | 3.8 cal | 29.2° | 11.4°, 14.2°, 15.1° | 42.1° | −5.4% |
| demo dual, K550W | 3.0 m | 34.7 m/s | 3.4 cal | 9.8° | 4.8°, 4.8°, 4.9° | 11.0° | −0.5% |
| Bella Lui, K1075 | 1.5 m | 9.3 m/s | 2.8 cal | 32.8° | 15.0°, 17.2°, 19.1° | 49.3° | −5.6% |

- **By + 1 s the axis follows the air** (angle of attack a median 0.15°): the turn ends near the wind's angle at the
  speed then reached. Over every wind the tilt at + 2 s is a median 0.47 of atan(w/V) (−0.03 to 0.96), 0.37 of the
  stiff limit; only slow rockets (5 to 7 g) in 6 to 9 m/s reach the reports' 15° to 35°.
- **The climb leads, not the exit speed or margin:** a longer rail moves the H128W's turn from 8.4° to 7.0° as its
  exit speed goes from 13.8 to 35.5 m/s; the 1.4 cal rocket turns least, the 2.8 cal one most. Calm air keeps a
  vertical rail within 0.23°. Tip-off lowers the into-wind tilt at + 2 s by 0.04° to 4.35° on designs with two guides.

## 5. The collection's flights against HPR Sim

The collection's report [16] splits its flights by [ADR-322][adr-322]; only its calibration half was read, as
held-out flights never feed a choice of model (34 held out, nothing computed). Of 49 flights, 24 log rates or a tilt;
10 were read, 8 below (3 Altus, 5 Blue Raven), each flown as the report flies it (design, rail, launch time, the day's
ERA5 profile). Aggregates only, as the collection's terms allow: median rail wind 4.7 m/s (0.9 to 7.2), exit speed
29.3 m/s, margin 3.2 cal. Turn: tilt less tilt at exit.

| Exit + | Logged turn | HPR Sim's turn | Logged less HPR Sim | Log turns more |
|---|---|---|---|---:|
| 1 s | 4.0° (−0.5° to 15.5°) | 2.8° (−0.6° to 9.3°) | +2.1° (−0.2° to +6.2°) | 6 of 8 |
| 2 s | 6.1° (0.9° to 15.9°) | 3.4° (0.2° to 10.9°) | +3.5° (−0.7° to +6.3°) | 7 of 8 |
| 3 s | 5.6° (0.5° to 15.6°) | 3.4° (0.2° to 12.2°) | +2.6° (−0.2° to +6.8°) | 7 of 8 |

- The logged turn at + 2 s is a median 0.8 (0.3 to 2.3) of atan(w/V). Both flights in under 2 m/s also turn more in
  the log than in HPR Sim, so part of the excess isn't the wind; it doesn't track the wind (ρ = +0.40, p = 0.32) or
  the margin (+0.02). Two more flights, whose logged angle has an unclear reference, read about 8° more each.
- **The apogee error doesn't grow with the wind.** On the 37 calibration flights the report compares (mean +4.63%
  here, +4.58% in the report), the signed error against the rail's wind gives ρ = −0.19 (p = 0.27); −0.16 and −0.14
  against ERA5's 10 m and 100 m winds; −0.01 on the 22 with a known launch hour. By rail wind: +8.96% under 3 m/s
  (14), +1.13% at 3 to 6 m/s (17), +4.44% above (6); a turn missed in wind would make ρ positive. Seed 20261214.
- **The rail sees more wind than ERA5's 10 m value:** built from pressure levels alone, a median 1.11 (0.92 to 1.47)
  times it, on 16 of 37 pads the 1,000 hPa wind held down from 24 to 228 m. A log law gives 0.72 of it at 2 m
  ([wind](../physics/wind.md)), so HPR Sim's rail wind runs high, turning it more, not less (**Inference**).

## 6. What the turn could cost the apogee

The demo designs off a 1.5 m rail, leaned 3.5° further into the wind (the median excess at + 2 s; a lean raises the
into-wind tilt at + 2 s by 0.1° to 2.2° more than itself), against the same flight unleaned: the three brisk ones
(24 to 43 m/s off the rail) lose 0.32% to 0.37% of apogee in calm air, 0.66% to 1.01% in 3 m/s
and 0.87% to 1.41% in 5 m/s, 8% to 18% of +8.01%; the slow H45W (13 m/s) loses 0.63%, 2.50% and 3.48%. A 6.3° lean in
7 m/s costs 2.37% to 3.66%, and 8.23% on the H45W. At the calibration half's median rail wind, 3.6 m/s, a missed 3.5°
costs about 1% on the brisk designs: an eighth of the 60 flights' +8.01%, a fifth of the half's +4.58%. A turn not set
by the wind costs 0.3% to 0.6% at any wind. With no growth of the error with wind, these bound the share rather than
measure it (**Inference**).

## What this suggests

- **The early turn is a small lever on `bias.collection`:** about 1 to 1.4 points of +8.01% on brisk rockets in winds
  to 5 m/s (1.1 to 1.8 in 7 m/s), more on slow ones, none seen as growth with wind. With the rail's lean (0.15 to 0.86
  points), the pad's geometry and wind leave most of the gap to M1.14's 3% elsewhere.
- **For #1538:** §1's five NC State flights give rail, wind, margin and onboard turn together, a public reference.
  Flying NC State's designs, if published, in both codes at those conditions would show which turns nearer; a 2 m/s
  error in the wind at ignition can hide the difference, so the logs alone don't settle the normal force.
- **A gust test:** the logs' turn at + 2 s is 1.8 times HPR Sim's, which grows a little slower than the wind (2.6
  times from 3 to 9 m/s), so matching it takes about twice the rail wind (**Inference**): fly the 8 at ERA5's gusts.
- **The calm-air turn** (8 of 11 over 2.5°, three over 9°) isn't the mean wind: gusts, thrust misalignment, rail whip
  or the guides ([thrust misalignment](hobby-thrust-misalignment.md)) are candidates. **The report's rail wind:**
  entering ERA5's 10 m wind as the lowest level, as [the wind page](../physics/wind.md) advises, would lower HPR Sim's
  rail wind and its turn; measure what it does to the error.

## Open questions

- Each turn's compass direction, the wind at ignition, the 14 unread calibration logs, Notre Dame's `apogee2` logs
  (20 to 30 Hz with gaps), RMIT's two Blue Raven files (7.0° and 8.7° off their own tilt). Not opened: Mandell et al.
  (1973), NAR research reports, RockSim's manual; report figures weren't digitized; photo angles carry a view error.

## Sources

All read 2026-12-14, cached under `refs/`, never committed. NASA works are public domain; AirbrakesV2 is MIT;
Open-Meteo's data are CC BY 4.0, from Copernicus Climate Change Service ERA5 data; the rest are cited only.

1. NC State, AirbrakesV2 at 6c04b5f8cff8. <https://github.com/NCSU-High-Powered-Rocketry-Club/AirbrakesV2>
2. NC State, 2025–26 flight record and FIRM logs. <https://ncsurocketry.org/senior-design-2025-2026/>
3. Featherweight, Blue Raven User's Guide, 2026 May 12, pp. 23–24; files as [the rail tilts](rail-tilt-as-flown.md).
4. Altus Metrum, The Altus Metrum System v1.9.22.2, PDF pp. 49, 127; exports as [the rail tilts](rail-tilt-as-flown.md).
5. ESRA, 2026 IREC design, test and evaluation guide v1.1, §5.3. <https://www.esrarocket.org/s/2026-IREC-DTEG-V11.pdf>
6. Open-Meteo Historical Weather API, `models=era5`. <https://open-meteo.com/en/docs/historical-weather-api>
7. NC State, under <https://ncsurocketry.org/wp-content/uploads/>: (a) 2019 FRR pp. 57–64; (b) 2019 FRR addendum pp.
   5, 13–15; (c) 2025 FRR pp. 18, 53, 94–95, 100; (d) 2025 PLAR pp. 7, 15; (e) 2026 FRR pp. 43, 47, 88–89; (f) 2026
   FRR addendum p. 7; (g) 2026 PLAR pp. 12–13.
8. JMU, 2026 FRR addendum pp. 4, 10; 2026 PLAR pp. 5, 16–17, 31. <https://sites.google.com/view/jmu-rocketry/documents>
9. River City Rocketry, 2016–17 FRR pp. 73–75, 83–84, 89–91.
10. Notre Dame, 2022–23 FRR pp. 94, 96, 109–111. <https://seniordesign.ee.nd.edu/2023/DesignTeams/rocket/>
11. S. Box, C. M. Bishop, H. Hunt, J. Aerosp. Eng. 24(1):31–45 (2011), pp. 12–13 of the copy read.
12. NASA Glenn, "Effects of Weathercocking".
    <https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/effects-of-weathercocking>
13. [Gyro error terms](hobby-gyro-error-terms.md), [gyro bias in the boost](gyro-g-sensitivity-in-boost.md),
    [ERA5's afternoon wind miss](era5-afternoon-wind-miss.md) (ERA5's 1.7 to 2.1 m/s a component).
14. R. L. James Jr., R. J. Harris, NASA TN D-645 (1961), pp. 17, 19, 21.
    <https://ntrs.nasa.gov/api/citations/20040008097/downloads/20040008097.pdf>
15. T. Van Milligan, Peak of Flight #193, #195–#197 (2007).
    <https://www.apogeerockets.com/education/downloads/Newsletter193.pdf>
16. The collection's report, [fixture-flights.md](../../validation/reports/fixture-flights.md).

[adr-322]: ../decisions/0322-the-2026-11-05-progress-review-accuracy-before-reader-facing-work.md
