# How far off its axis a hobby motor's thrust points, and what that does to the flight

This note sizes thrust misalignment for hobby and high-power motors, nozzle to airframe, and what an angle or offset
does on the rail and just after it. HPR Sim's [flight](../physics/flight.md) keeps thrust on the body axis unless given [a misalignment](../physics/asymmetries.md); this
feeds that [known risk](known-risks.md), the spread [dispersion sigmas](dispersion-sigmas.md) §7 could not source,
and [M1.14f, the audit's physics gaps](../ROADMAP.md). Trust: no hobby size is published with its method; the hobby
figures are one mailing-list report and one team's video. The effects are arithmetic on two invented rockets, by
scripts kept with the cache, checked against a classic closed form. **Inference** marks it. Read 2026-12-10.

**In short.** The makers, standards and certifiers searched publish no hobby motor thrust-alignment tolerance or test.
The nearest sizes are a UK limit for missile motors, usually about 5 mrad (0.29°) [1]; a side force under 1% of thrust
(0.5°) from real throat asymmetry [2]; tactical motors at 0.15° to 0.25°, very small ones double [5]; and a report of
tests on small AeroTech motors, 0.22° to 1.44° in slug tests and 0° to 4° over the burn of three F22s [7]. A case
rocking in its tube adds up to 0.4° and 0.4 mm. A hobby motor in its mount plausibly sits from 0.1° to 1.5°
(**Inference**), above the 0.03° to 0.07° sounding-rocket studies assume: a range, not a measured spread. It matters
little on the rail (at thrust-to-weight 5 a 1° tilt pushes sideways like a 5° rail tilt) and a lot off it, where the
fins hold little at 11 to 25 m/s: in two invented rockets the path at burnout turns 20 to 29 times the angle, in any
direction. Leaving it out reads mean apogee high and flatters the landing spread and the angle of attack.

## 1. The motor: its thrust line against its case

- **A permitted limit (toleranced).** A 1971 UK Rocket Propulsion Establishment report (DTIC AD0742473): the maximum
  permitted deviation from the motor's axis varies by motor but "is usually in the region of 5 milliradian", side
  forces about 0.005 of thrust [1] p. 3. Its stand resolves 0.7 mrad over 50 ms, 0.5 mrad over a burn [1] p. 9.
- **Throat asymmetry (cold flow, analysis).** JPL's test nozzle had its throat biased 0.072 in (1.8 mm); a 2-D analysis
  gave side forces from 2.25% of thrust at that asymmetry down to 0.75% at the least, and the report expects under 1%
  (0.5°) for the asymmetry of actual nozzles [2] pp. 4, 19, 21.
- **Gas against geometry (WWII rockets, measured).** The jet's own deviation, from uneven burning or flow, is often as
  large as the nozzle's misalignment or larger and can reverse in a burn; its random part turned one rocket (the CWG)
  two to three times as much as a 0.010 in (0.25 mm) offset [3] PDF pp. 35, 44, 64.
- **Wear (measured).** A 50 kN six-component stand found misalignment grows as the throat wears unevenly; its traces
  put the side force near 1.1% of thrust, about 0.6° (**Inference**, an upper value) [4] pp. 502, 504, Fig. 10b.
- **Tactical motors (cited).** Typically 0.15° to 0.25°, very small motors double [5] p. 3, citing an unread paper.
- **Small AeroTech motors (reported).** A member of The Aerospace Corporation's test group told a club mailing list
  in 2015 that its 2012 stand tests found 0° to 4° over the burn of three F22s, most in start-up and tail-off, and
  later slug tests 0.22° to 1.44° for E28Ts and E23Ts [7]. No method, count per type or spread: a lead, not data.
- **An E28T grain in orbit (measured outcome).** A picosatellite's thrust, from an AeroTech E28T grain, missed its
  center of mass by "several millimeters" (motor and balance together) and spun the craft to 360°/s [6] p. 11.
- **A TARC team's video (estimated).** About half the flights of a low-margin first design turned, calm days included,
  between about 20 and 40 ft (6 and 12 m) up; frames showed the thrust nearly 2° off axis on each, at random. Throats
  grew from 3.5 mm to 4.7 to 5.0 mm, some out of round (uneven erosion, the team suspects) [8] slides 8–9, 11–12.
- **A design rule.** A 1977 Army patent holds most free rockets under about 1 mrad (0.06°) [9].
- **Makers and certifiers.** No maker's alignment tolerance or nozzle drawing was found (AeroTech [10], Cesaroni,
  Loki, AMW, Estes, Quest, Klima). NFPA 1125's 2019 revision of §8.2.7 tests impulse, delay, average thrust, the case,
  heat sensitivity and packaging, not direction [11] p. 7; Tripoli's testing page names thrust, burn rate and overall
  performance [12].

## 2. The mount: the case against the airframe (Inference)

LOC/Precision's motor tubes are 1.525 and 2.14 in inside, the Public Missiles phenolic it sells 1.145 and 2.152 in
[13]; a student measured a 29 mm kit's tube at 1.15 in, with tight rings [14]. Cases are taken at a nominal 29, 38 and
54 mm, as no maker gives a tolerance; LOC's 1.14 in tube for 29 mm motors [13] is under that, so the third digit
decides. A case touching opposite walls L apart tilts by the diametral clearance c over L, off center by up to c/2:

| Mount (inside diameter) | c | offset at most | tilt, L = 100 mm | L = 200 mm | L = 400 mm |
|---|---|---|---|---|---|
| 29 mm in 1.15 in, measured [14] | 0.21 mm | 0.10 mm | 0.12° | 0.06° | 0.03° |
| 29 mm in 1.145 in phenolic [13] | 0.08 mm | 0.04 mm | 0.05° | 0.02° | 0.01° |
| 38 mm in 1.525 in [13] | 0.73 mm | 0.37 mm | 0.42° | 0.21° | 0.11° |
| 54 mm in 2.14 in [13] | 0.36 mm | 0.18 mm | 0.20° | 0.10° | 0.05° |
| 54 mm in 2.152 in phenolic [13] | 0.66 mm | 0.33 mm | 0.38° | 0.19° | 0.09° |

Undersize cases, tape wraps and clamping retainers change these; none is sourced. One ring glued 0.5 mm off center,
150 mm from the other, tilts the tube 3.3 mrad (0.19°); ring accuracy and minimum-diameter seats are unbounded. A
center of mass off the axis gives more error than an angular misalignment [15] p. 7-3; no hobby size was found.

## 3. On the rail (Inference)

Tilt δ and offset e add a side force T sin δ at the nozzle and a moment T(l sin δ + e) about the center of mass, l the
distance to the nozzle, shared by the guides as in [rail friction](rail-friction-exit-speed.md) §3; the nozzle lies
outside their span, so counting each guide adds a third (4 in) to 70% (54 mm). For §5's rockets (`rail_loads.py`),
T sin δ at 1° is 4.28 N at T/W 5 and 8.56 N at T/W 10 on the 4 in, 5 kg rocket, beside 4.27 N of its weight across a
5° rail, and 3.85 N on the 54 mm, 1.5 kg one, beside 1.28 N; a 1 mm offset puts 0.83 to 1.66 N on the guides, a 5 to
10 mph crosswind at exit 0.65 to 5.04 N. At μ 0.35 on a 5° rail in still air, each guide counted, friction's share of
the exit speed (0.38%, 0.17% and 0.11% with none) rises 0.06 to 0.10 point at 0.25° and 0.35 to 0.52 point at 1°,
against 1.4% to 1.8% in the rail note's 20 mph crosswind case.

## 4. Just after the rail: the classic theory

Rosser, Newton and Gross [16] take a thrust at angle δ_T to the axis whose line misses the center of mass by L (about
r_t δ_T, r_t the distance to the throat; pp. 40–41). Their basic solution keeps a constant thrust acceleration G and
small angles, setting gravity along the path, drag, lift and damping aside as minor (corrections reached 20%, p. 81).
The path turns Δθ = δ_T G₁(S, P) + (σL / 2πk²) G₂(S, P) (eq. III.1.6, p. 83): σ the wavelength of yaw, k the pitch
radius of gyration, S = 2πs/σ and P = 2πp/σ, where v² = 2Gs and p, the "effective launcher length", gives the launch
speed (p. 82). G₂ levels off within half a wavelength (p. 88), near 0.76 from a zero-length launcher, 0.45 at P = 0.1,
0.11 at P = 1.5 (Fig. III.1.2, p. 84): the turn is set early, and a longer rail shrinks it. The L term dominates: the
δ_T term is under a tenth of it for the M8 (p. 89), a ninth for §5's rocket A. Measured L explained about two-thirds
of non-spinning rounds' dispersion (pp. 177–178). AMCP 706-280 [15] gives σ = 2π √(2I / (ρ S l_s d C_Nα)) (eq. 7-1,
p. 7-3), puts most dispersion in the first yaw cycle (p. 7-3), and shows spin averaging it out (Figs. 7-8, 7-16).

**What the theory leaves out (Inference).** Trimmed, the fins' normal force balances the misalignment's moment, so it
pushes sideways with T(l δ + e)/s_m, s_m the static margin: a fixed share of thrust that turns the path all burn. For
the 4 in rocket q S C_Nα at burnout is 1.1 to 2.5 times its thrust, so this lift is not minor here; nor is gravity
bending a slow, tilted path.

## 5. A worked example (Inference)

**Rockets** (`rockets.py`; constant thrust and mass, margin 1.5 calibers, C_d 0.5, air 1.2 kg/m³, k² = ℒ²/12): A, the
rail note's 4 in, 2.0 m, 5 kg rocket (C_Nα 9.12 per radian, l 0.643 m, σ 98.7 m), T/W 5 and 10 for 2.0 s, rails 1.5 m
and 3.66 m; B, a 54 mm minimum-diameter rocket, 1.2 m, 1.5 kg (C_Nα 10.36, l 0.337 m, σ 78.5 m), T/W 15 for 1.5 s,
rail 1.5 m. **Flight** (`flight2d.py`): pitch plane, RK4 at 0.2 ms, linear normal force, fin damping; no friction,
tip-off or roll. **Checks:** on Rosser's assumptions G₂ is 0.72, 0.45, 0.22, 0.12 at P = 0.001, 0.1, 0.6, 1.5 (S = 14),
his plot about 0.76 at P = 0 (falling fast), 0.45, 0.21, 0.11; halving the step moves results under 0.003°.

**Off the rail** (`effects.py`). At exit the fins restore only 0.008 to 0.076 N·m per degree of angle of attack: a
0.1° tilt's moment equals theirs at 7° to 20°, a 1 mm offset's at 6° to 27°. In the first second the angle of attack
peaks at 1.5° to 2.0° per 0.1° (1.3° to 3.4° per mm), the pitch rate at 4.2 to 9.7°/s per 0.1°; a 5 mph crosswind
gives 5° to 12°. At 1° the angle passes 15°, past a linear normal force: the 1° figures are an order of size only.

**The path's turn at burnout**, degrees, vertical rail, still air; "Rosser" is the same rocket on his assumptions:

| Case | 0.05° | 0.1° | 0.25° | 0.5° | 1° | 0.5 mm | 1 mm | Rosser, 1° / 1 mm | 5 / 10 mph wind |
|---|---|---|---|---|---|---|---|---|---|
| A, T/W 5, 1.5 m | 1.40 | 2.80 | 7.01 | 14.1 | 28.8 | 1.33 | 2.66 | 12.0 / 1.18 | 3.33 / 6.70 |
| A, T/W 5, 3.66 m | 1.07 | 2.15 | 5.37 | 10.8 | 21.9 | 1.03 | 2.06 | 8.8 / 0.89 | 2.91 / 5.83 |
| A, T/W 10, 1.5 m | 1.23 | 2.46 | 6.16 | 12.4 | 25.2 | 1.19 | 2.38 | 12.4 / 1.24 | 2.31 / 4.62 |
| A, T/W 10, 3.66 m | 0.98 | 1.95 | 4.89 | 9.8 | 19.9 | 0.95 | 1.91 | 9.0 / 0.94 | 2.06 / 4.13 |
| B, T/W 15, 1.5 m | 1.21 | 2.41 | 6.04 | 12.2 | 25.0 | 2.22 | 4.44 | 13.7 / 2.57 | 1.99 / 3.98 |

- **Twice Rosser's.** The path turns 20 to 29 times δ, his theory 9 to 14 times. For A at T/W 5 and 0.25° (`split.py`)
  his assumptions give 2.93°; damping takes 0.08°, lift on the path adds 1.35°, drag 0.09°, gravity 2.7°.
- **Early, and fixed in the body.** Half is in place 1 s after the rail (3.6° of 7.0°, A at T/W 5); a 3.66 m rail cuts
  a fifth, doubling T/W a tenth. 0.1° turns the path 0.7 to 1.2 times as far as a 5 mph wind, 0.25° 0.9 to 1.5 times
  as far as 10 mph, but in any direction, not upwind. The sounding-rocket 0.03° to 0.07° gives 0.6° to 2°.
- **Offsets and small rockets.** B turns 1.7 to 2.3 times as far per mm as A (4.4°): smaller k and l. Errors add (0.5°
  with 1 mm, 16.8°, against 14.1° and 2.7°). While the aft guide alone holds A, its pivot takes most of the moment:
  about 0.1°/s at 0.25° (`tipoff_check.py`), beside 12°/s just after.

**Apogee**, flown on with drag (nominal 340 m, 1,065 m, 1,278 m): from a vertical rail the loss is second order, 0.7%
to 1.4% at 0.25° and 11% to 22% at 1°; from a 5° rail it is first order, 2.0% to 3.3% lost along the tilt at 0.25°,
0.5% to 0.6% gained against it. The apogee point moves 48 m to 213 m at 0.25°, 1.0 to 1.8 times a 10 mph wind's shift.

## 6. Which way leaving it out errs (Inference)

| Output | omitting it reads | flattering? | size here |
|---|---|---|---|
| Rail-exit speed | high, each guide counted | yes, for every exit minimum | about 0.1 point at 0.25°, 0.5 at 1° |
| Angle of attack after the rail | low | yes, for stability checks | 1.5° to 2° per 0.1° in the first second |
| Path at burnout | too near nominal | yes, for range and safety areas | 20 to 29 times δ; 1.9° to 4.4° per mm |
| Mean apogee | high | no: the safe side for a waiver | 0.7% to 1.4% at 0.25° |
| One flight's apogee | high or low | a low reading flatters a waiver | up to 0.6% low at 0.25° against a tilt |
| Apogee point, landing spread | too small | yes | the apogee point moves 48 m to 213 m at 0.25° |

## 7. How other codes model it

- **RocketPy** (MIT) [17]: an offset only, `add_thrust_eccentricity(x, y)`, default 0, as a moment in 6-DOF flight
  (`rocket.py` 2058–2086, `flight.py` 1959–1960, 2644–2649); no angle, no side force, nothing on the rail.
- **MAPLEAF** (MIT) [18]: none; thrust along the body axis, with "zero moment" (`Propulsion.py` line 23).
- **OpenRocket** [19], from its docs only: the Monte Carlo page lists thrust-vector misalignment as future work.

## What this suggests

- **A flight input.** A body-fixed tilt and offset, as T sin δ and T(l sin δ + e), off by default, would close the
  known risk's model gap; RocketPy checks e code to code, Rosser's G₂ checks δ (§5 did both).
- **An assumed spread, labeled as one.** For dispersion sigmas' missing row, 0.1° to 0.5° in a random direction covers
  the tactical and nozzle proxies, not the hobby report's 1.44°; at 0.25° the apogee point moves 48 m to 213 m here.
- **A bound from logs.** A calm-day tilt at burnout from a gyro or attitude log, over §5's 20 to 29, bounds δ.
- **A measurement.** Firing common reloads on a stand like [1]'s (0.5 mrad) would replace every proxy here.

## Open questions

- No hobby motor's misalignment is published with a method and spread; the 2012 report behind [7], Knauber (AIAA
  95-2874, cited by [5]) and Darwell and Trubridge (1967, cited by [2]) were not reached.
- How misalignment changes through a burn (the F22s' 0° to 4°), and how much slow roll averages it out, are
  unbounded; the example holds δ fixed and the rocket unrolled, and leaves out normal force past 15° (the 1° rows).
- Case tolerances, ring accuracy and minimum-diameter seats are unsourced. The current NFPA 1125 and 1127 texts
  (login), NAR's and CAR's test pages and Rocketry Forum threads on case diameters (HTTP 403) went unread.

## Sources (read 2026-12-10; 2, 9, 15 public works, 4 CC BY-SA 4.0, 17, 18 MIT, the rest cited only)

1. Dean, Lyons, Norman, *The Design of a Stand to Measure Thrust Alignment in Solid Propellent Rocket Motors*, RPE TR
   71/4, 1971; <https://apps.dtic.mil/sti/citations/AD0742473>, full text read in a 2020-09-15 Wayback copy.
2. Strand, Dowdy, *Cold-Flow Experimental Investigation and Analysis of Two Sources of Nozzle Thrust Misalignment*,
   JPL TR 32-1403, 1969; <https://ntrs.nasa.gov/citations/19690028231>.
3. Blitzer, *Factors Influencing the Accuracy of Rockets*, Caltech thesis, 1943; <https://thesis.caltech.edu/17067/>.
4. Ünal et al., a TVC test system, Politeknik Dergisi 21(2) 497–505, 2018;
   <https://dergipark.org.tr/en/download/article-file/438514>.
5. Zondervan et al., SSC14-X-1, 2014; <https://digitalcommons.usu.edu/smallsat/2014/Propulsion/1/> (a Wayback copy).
6. Janson et al., SSC12-II-1, 2012 (a Wayback copy);
   <https://digitalcommons.usu.edu/cgi/viewcontent.cgi?article=1023&context=smallsat>.
7. Message of 2015-06-16 to the roc-chat mailing list, as quoted in a reply of 2015-06-17;
   <https://www.freelists.org/post/roc-chat/Launch-Pads-and-Interest-Posting-for-Construction-of-Large-Launch-Pad,56>.
8. Northville High School, TARC 2022 finals presentation (the Wayback Machine's 2024-06-15 copy);
   <https://rocketcontest.org/wp-content/uploads/Northville-HS-2nd-Place-2022-Presentation-2.pdf_compressed.pdf>.
9. US Patent 4,026,147 (US Army), 1977; <https://patents.google.com/patent/US4026147A/en>.
10. AeroTech, *DMS Data Sheet*; <https://cdn.shopify.com/s/files/1/0615/7592/1878/files/genericdms_1648304178571.pdf>.
11. NFPA 1125, A2021 First Revision Report, FR No. 8, 2019;
    <https://docinfofiles.nfpa.org/files/AboutTheCodes/1125/1125_A2021_PYR_AAA_FD_FRStatements.pdf>.
12. Tripoli Rocketry Association, *Tripoli Motor Testing*; <https://www.tripoli.org/TMT> (Wayback copy of 2026-02-15).
13. LOC/Precision, Wayback copies of 2026-10-28, 2025-09-17; <https://locprecision.com/products/cardboard-airframes/>,
    <https://locprecision.com/products/phenolic-airframe-tubing-1>.
14. Spjut, *Set of Student Measurements of Parts in a Mini-DX3*, Harvey Mudd College, 2021;
    <https://pages.hmc.edu/spjut/AdvRoc/PDF/StudentDX3Measurements.pdf>.
15. US Army, AMCP 706-280, *Design of Aerodynamically Stabilized Free Rockets*, 1968, ch. 7;
    <https://everyspec.com/ARMY/ARMY-General/AMCP_706-280_JUL1968_50859/>.
16. Rosser, Newton, Gross, *Mathematical Theory of Rocket Flight*, McGraw-Hill, 1947;
    <https://archive.org/details/mathematicaltheo033400mbp>.
17. RocketPy at 9bd6ad3 (MIT); <https://github.com/RocketPy-Team/RocketPy>.
18. MAPLEAF 0.8.16 (MIT), `MAPLEAF/Rocket/Propulsion.py`; <https://github.com/henrystoldt/MAPLEAF>.
19. OpenRocket docs; <https://openrocket.readthedocs.io/en/latest/dev_guide/landing_dispersion_analysis.html>.
