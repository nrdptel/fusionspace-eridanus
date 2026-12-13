# The coast's angle of attack in papers and flight reports

This is the companion of [the coast's angle of attack from logs](coast-angle-of-attack.md). That note measures the
swing on 33 logged flights. This one holds what papers, team reports and makers' documents say, and what an angle
costs in drag.

**In short: one flight was found with a measured angle of attack through a coast. A 1965 Nike Apache held about 1°
(0.1° to 2.0°) from Mach 2.9 to 1.4, read 4° at its booster's burnout, and grew a 20° cone only after its roll
locked to its pitch frequency; its apogee was 8% low. Rogers's Project R "coning angle" of 3.5° is a horizon's tilt
in a video and does not size an angle of attack (Inference). No hobby or student report measures one: 9 flights in
8 team documents carry attitude data (6 tilt traces, 2 stated angles, 1 video estimate), with a coast swing between
none visible and about ±4°. Drag along the path rises by 0.8 to 1.34 times C_Nα·α².** How far to trust it: the Nike
Apache is one flight, at speeds and heights above a hobby rocket's. Plot readings are to ±0.1° there and about ±1°
in the team reports. The reports' 9 flights were picked by their authors, 5 because the flight went wrong.

## 1. The one measured history: Nike Apache 14.111 GT

- **The coast.** The flight carried a pitch and yaw probe on an ogive tip [1]. After the booster's burnout, where
  the nose read 4° (p. 7), its total angle of attack ran 0.5° to 2.0° from 4 s to 15 s and 0.1° to 1.8° to the
  second stage's ignition at 22 s (Fig. 20, p. 22; read to ±0.1°), as Mach fell from 2.9 to 1.4.
- **A fast crossing cost under 1°.** In that coast the roll rate rose through the computed pitch frequency near
  11 s (Fig. 22, p. 24). The angle peaked at 1.7° to 2.0° from 12 s to 14 s.
- **Locked in.** During the second stage's burn the roll fell from 7 to 2 cycles/s, met the pitch frequency shortly
  after 26 s and followed it down. A "large coning angle, 20° half angle" grew near 41 s (pp. 6, 7). Apogee was
  83.3 against 90.7 statute miles (8.2% low; "approximately 9% below predicted, possibly caused by" the coning, pp.
  2, 3).
  The cone grew above 64,000 ft (19.5 km), in air far thinner than a hobby coast's.

## 2. Roll resonance: the rule and its size

- **The rule.** Roll at 5 cycles/s or more at burnout, or as near zero as possible; 1 to 4 cycles/s is to be
  avoided ([1] p. 70). A Nike Apache that crossed fast and early held its predicted apogee within 0.6% ([3] pp.
  iii, 8).
- **The size.** At steady resonance a rolling rocket's trim is about 1/(2ζ) times its non-rolling trim: 6.33 and
  5.82 at a damping ratio ζ near 0.085 ([2] pp. 2, 4), "usually of the order of 15 or greater" ([3] p. 18).
- **The trims assumed.** An Aerobee 150A study's examples use a non-rolling trim of 0.14° ([4] p. 14); its case I,
  set by an asymmetric moment rather than a trim angle, reaches 4.5° in a 3 s lock-in (p. 19). A Tomahawk study
  assumes 0.2° of thrust and of fin misalignment and computes about 4° at resonance ([5] PDF p. 14). No source read
  gives a hobby rocket's trim.
- **A hobby rocket (Inference).** With roll p below the pitch frequency ω the factor is 1/√((1 − r²)² + (2ζr)²),
  r = p/ω: 1.01 at r = 0.1 and 1.32 at 0.5 (ζ = 0.085). The pitch frequency falls toward apogee, so r can pass 1
  late in a rolling coast; no source sizes how often (the logs see it on 16 of 33 flights: [the log
  note](coast-angle-of-attack.md), section 3). An assumed trim of 0.14° to 0.5° would then peak near 1° to 3°.
- **Box, Bishop and Hunt** measure no angle of attack; their method assumes it stays under 10° ([6] pp. 2, 7).

## 3. Project R, read again

Rogers's 1997 postflight [7] is the source of the "3.5° coning" that [the apogee-bias note](apogee-bias.md) cites.

- **One flight, two drag models, an estimated apogee.** The +27.8% and +15.2% are the same flight under DATCOM's
  drag and under a "Direct Entry" model of curve fits by speed (Table 3, p. 41). Both are against 94,000 ft
  (28.7 km), "backed out from the actual time to apogee" (p. 41) and not tracked. The coning model took the first
  to +11.8% (p. 45).
- **What was measured.** The largest angle of the horizon in each roll turn, seen in a side-looking video, was
  assumed equal to the coning angle (Table 6, note 1, p. 43): about 3.5° at 8.1 s, 11.07 s and 14.21 s, 5.5° at
  29.5 s, 7.0° at 36 s, 10.5° at 48 s and 17.0° at 65.14 s. Apogee came at 80 s. The article calls the readings
  "subject to interpretation" (p. 43).
- **Inference.** A side camera's horizon tilts by the axis's angle from vertical, which is the path's tilt plus any
  angle of attack. In thin air the climb rate is about g times the time left: 311 m/s at 48 s and 144 m/s at
  65.14 s. A horizontal speed of 40 to 50 m/s, from a 3.5° tilt at the Mach 2.7 burnout (835 m/s assumed) or the
  range over an assumed 160 to 190 s, tilts the path 7.3° to 9.1° at 48 s and 15.5° to 19.2° at 65.14 s, against
  the table's 10.5° and 17.0°. So the flight sizes its path's tilt and does not bound an angle of attack.

## 4. Team reports with attitude data

Of 19 team documents opened, 8 carry attitude data for 9 flights: six tilt traces, two stated angles and one
estimate from video. No probe or vane was found. Over 400 more cached report texts were searched by keyword only.
Tilt is the axis's angle from vertical. Figures are read off the plots by eye.

| Flight | Apogee | Swing: off the rail → in the coast | Tilt: burnout → 2 s before top | Wind | Source |
|---|---|---|---|---|---|
| Northeastern Carby, 2021 | 2,550 m | 0° to 8° at the roll's period | 0° to 8° → 3° to 12° | not stated | [8] |
| Northeastern TRD, 2022 | not stated | 4° to 10°, 2 s period | 5° to 10° → 22° peak | not stated | [8] |
| NC State, 2025 | 1,088 m | ±4.5° → none visible | 28° → 72° | to 20 mph | [9] |
| NC State, 2019, first flight | 1,085 m | not logged | about 15° after the rail | 8 to 12 mph, gusts 18 | [10] |
| NC State, 2019, second flight | 973 m | not logged | about 33° within 2 s | 10 to 14 mph | [10] |
| Toronto Metropolitan, 2026 | 3,133 m | ±3.4° → ±1.5° | 14° → not plotted | not stated | [11] |
| Florida, 2024 | 3,209 m | about ±4° → none visible (10 Hz) | 10° → 72° | 3 mph | [12] |
| Missouri, 2026 | 1,889 m | ±2° to 3° for about 8 s | "more than 22°" off the rod | "large gust" | [13] |
| Ege Ural, IREC 2025 | 2,880 m | 10° coning → "near zero" | not stated | not stated | [14] |

- **Pages.** [8] Figs. 11 and 32, pp. 17, 38; [9] Fig. 6.11, p. 84, wind p. 77; [10] the readiness review pp. 62,
  63 (wind pp. 61, 62) and its addendum p. 14; [11] Fig. 27, p. 46; [12] Fig. 137, p. 111; [13] Figs. 6, 7, p. 6;
  [14] pp. 4, 5.
- **The first swing damps fast.** NC State's half-swings off the rail run 9°, 5°, 2° at a 0.7 s period: it halves
  each half cycle. Toronto Metropolitan's run 6.7°, 5.7°, 5.0°, 3.7°, 2.1° at 0.85 s: about 1.5 cycles. Both are
  under thrust.
- **Carby's 0° to 8° may not be a cone (Inference).** The trace keeps the roll's period and starts from the pad's
  2° to 4°, and the paper turns the pad's tilt vector by the gyros' rotation (p. 16). A vector off the roll axis
  draws the same trace. Its roll is 5.6 rad/s at burnout, falling to 0.5 rad/s at 20 s.
- **The ground wind understates the turn (Inference, 3 flights).** atan(w/V) at the stated wind and rail speed gives
  22.6° where NC State's 2025 trace reads 27° to 31°, 12° to 17° where the 2019 second flight turned about 33°, and
  3° where Florida's reads 21°. Wind growing with height, gusts and thrust misalignment all push that way.
- **Ege's video estimate** is for the boost: about 10° after the rail, damping toward peak dynamic pressure.

## 5. Makers' definitions and tilt limits

- **Altus Metrum** [15]: tilt is absolute to gravity, set from the accelerometer on the pad and integrated from the
  gyros; drift is under 0.2°/s (p. 43), which is 4° over a 20 s coast. For lighting a sustainer it suggests
  "perhaps 20 degrees" (p. 65).
- **Featherweight Blue Raven** [16]: tilt is the axis's angle from vertical, the axis taken from the first motion
  on the rail (p. 23). Its sustainer preset fires below 18° once the predicted angle passes 12°, or below 15°
  (p. 26). **Eggtimer** advises no more than 20° ([17] p. 59). **Entacore** says 5° to 10° is usual ([18] p. 19).
- **Silicdyne Fluctus** measures tilt from the launch axis in the ascent ([19] p. 24). A log's tilt is not one
  quantity across makers.
- **Rules.** IREC requires a sustainer within 20° of vertical for an air start ([20] §5.13.1.3). Tripoli's code has
  no tilt rule [21].

## 6. What an angle costs in drag

Along the path, C_D = C_A cos α + C_N sin α. Two things change with the angle: the normal force leans back
(C_Nα·α²), and the axial force C_A itself changes. An accelerometer on the axis reads only the second.

| Source | Drag along the path | Axial force alone |
|---|---|---|
| Basic Finner, range, Mach 1.08 to 2.72 [22], at 2° | +3.3% to +4.1% | +0.8% to +1.1% |
| the same, at 3.5° and 5° | +10% to +12%, +20% to +25% | +2.5% to +3.3%, +5.1% to +6.8% |
| A model rocket, tunnel, Mach 0.03 [23], at 2.4°, 3.4°, 5.4° | +1.6%, +8.2%, +18% | −2%, not read, −5% |
| Arcas, tunnel, Mach 0.6 to 0.9 [24], at 4° | not read | +6% to +12% |
| One team's CFD, Mach 0.2 to 0.8 [14], at 5° | +25% to +31% | not given |

- **Basic Finner.** The range fits give C_X = C_X0 + C_X2 sin²α with C_X2 from 6.5 to 2.9, C_X0 from 0.863 to 0.435
  and C_Nα from 18.47 to 9.01 over that Mach range ([22] Table IX, PDF p. 48). **Inference:** the path's drag rises
  1.29 to 1.34 times C_Nα·α².
- **A model rocket.** From the project's reading of Hagerty's tunnel report [23], on a measured C_Nα of 13 to 16
  per radian: 0.8 to 1.2 times C_Nα·α² from 3.4° up (**Inference**). The 2.4° point reads low.
- **Arcas.** C_A with fins is about 0.31, 0.34 and 0.44 at 0° and 0.33, 0.38 and 0.48 at 4° ([24] Fig. 9(a), p. 39).
  The team's CFD ([14] Table 2, p. 5) is unvalidated and was run on its next rocket.
- **A hobby rocket (Inference).** With C_Nα of 8 to 15 per radian, C_D of 0.45 to 0.6 and the measured factor of 0.8
  to 1.34, drag rises 0.3% to 1.4% at 1°, 1.3% to 5.4% at 2°, 4% to 17% at 3.5° and 8% to 34% at 5°.
- **Averaging a swing (Inference).** Each source is quadratic below about 5°, so the cost follows the mean of α²:
  A²/2 for a swing of amplitude A in one plane, A² for a cone. The axial force alone scales as 1 + k·α² with k
  from about −13 to +25 per rad² over these sets.

## 7. Sounding rockets' path angles

- **Launchers** sit 5° to 13° from vertical: NASA quotes performance at 85° of elevation ([25] p. 32); this Nike
  Apache's was set at 77°, 80° effective ([1] p. 68); SHOT PUT's at 78° ([2] p. 2).
- **Wind.** A 40 ft/s (12.2 m/s) tail wind, growing with height, pitched SHOT PUT's path 18.5° by 25 s from a
  zero-length launcher ([2] pp. 4, 6). **Inference:** 1.5° for each m/s.
- **The swing in thinning air.** Allen's solution, for a rocket entering the atmosphere, has the envelope go as air
  density to the −1/4 power, times a damping term ([26] eq. 30, p. 17); read for a climb, it grows (Inference).

## Open questions

- Not read: Price's 1967 paper on the sources of roll resonance (paywalled); Nicolaides's BRL Report 858; Mandell,
  Caporaso and Bengen's book. NASA CR-95054's resonance contours and TN D-645's wind charts were only skimmed.
- Is Carby's swing a cone or the reconstruction? What turned Florida's flight 21° in a 3 mph wind?
- nar.org and tripoli.org refused plain fetches: Tripoli's code is from a copy cached 2026-10-17. Teams beyond the
  project's cache were not searched. PSAS Launch-12's raw IMU logs were found and not analyzed.
- Subsonic drag at an angle rests on one tunnel test at Mach 0.03 and one set at Mach 0.6 to 0.9.

## Sources

All read 2026-12-12. NTRS marks 1 to 5, 24 and 26 public use permitted. Team reports, the articles and makers'
manuals state no license unless noted: cited only, with copies in the project's uncommitted cache.

1. Sterhardt, NASA TM X-55494, 1965 (Nike Apache 14.111 GT). <https://ntrs.nasa.gov/citations/19660018741>
2. Crabill, "Ascent Problems of Sounding Rockets", AGARD Report 391, 1961. <https://ntrs.nasa.gov/citations/19620007204>
3. Galloway, NASA TM X-55463, 1966 (Nike Apache 14.28 GT). <https://ntrs.nasa.gov/citations/19660015111>
4. Brunk, *Aerobee 150A Roll Lock-In Study*, NASA CR-76800, 1965. <https://ntrs.nasa.gov/citations/19660023265>
5. Mayo, Nolan, NASA TM X-55739, 1967 (a Tomahawk second stage). <https://ntrs.nasa.gov/citations/19670012748>
6. Box, Bishop, Hunt, "Estimating the dynamic and aerodynamic parameters of passively controlled high power rockets
   for flight simulation", 2009. <https://cambridgerocket.sourceforge.net/AerodynamicCoefficients.pdf> (archived copy)
7. Rogers, "Postflight Analysis of the OuR Project R Rocket Flight", *High Power Rocketry*, July 1997, a scan.
   <https://www.rasaero.com/dloads/OuR%20Project%20R%20Rocket.pdf>
8. Kierulf, "Critical Review of Sounding Rocket Flight Data and CFD Efforts", ICAS 2022-0414.
   <https://www.icas.org/icas_archive/ICAS2022/data/papers/ICAS2022_0414_paper.pdf>
9. NC State Tacho Lycos, 2025 flight readiness review. <https://ncsurocketry.org/report-archive/>
10. NC State Tacho Lycos, 2019 flight readiness review and its addendum, in the archive of [9].
11. Toronto Metropolitan (Team 604), IREC 2026 technical report, in ESRA's folder of 2026 reports linked from
    <https://www.esrarocket.org/past-irec-events>.
12. Florida (Team 116), 2024 Spaceport America Cup report, linked from <https://www.soundingrocket.org/2024-sa-cup.html>
13. Missouri (Team 203), IREC 2026 technical report, in the folder of [11].
14. Ege (Team 29), IREC 2026 technical report, in the folder of [11].
15. Altus Metrum, *The Altus Metrum System* 1.9.22.2, Creative Commons ShareAlike 3.0.
    <https://altusmetrum.org/AltOS/doc/altusmetrum.pdf>
16. Featherweight, Blue Raven user's manual, 2026-05-12, `blue_raven_users_manual_2026may12.pdf` under
    <https://www.featherweightaltimeters.com/uploads/1/0/9/5/109510427/>.
17. Eggtimer, Proton guide 2.01C. <https://eggtimerrocketry.com/home/support/>
18. Entacore, AIM XTRA and BASE manual 4.x.x v7. <https://downloads.entacore.com/aimxtra/>
19. Silicdyne, Fluctus documentation v1.7b. <https://silicdyne.net/resources/docs/fluctus_fulldoc_v1_7b_EN.pdf>
20. ESRA, IREC DTEG 2026 v1.1 (Creative Commons 4.0). <https://www.esrarocket.org/s/2026-IREC-DTEG-V11.pdf>
21. Tripoli Rocketry Association, Unified Safety Code v2, effective January 2026. <https://www.tripoli.org/safety>
22. Dupuis, Hathaway, DREV-TM-9703, 1997 (public release, unlimited; Crown copyright, cited only).
    <https://archive.org/details/DTIC_ADA636861>
23. Hagerty's 1975 tunnel report, through [the project's note on it](hagerty-tunnel-lift.md).
24. Ferris, NASA TN D-4013, 1967 (Arcas). <https://ntrs.nasa.gov/citations/19670020050>
25. *NASA Sounding Rockets User Handbook*, 810-HB-SRP, 2015. <https://sites.wff.nasa.gov/code810/files/SRHB.pdf>
26. Allen, NACA TN 4048, 1957. <https://ntrs.nasa.gov/citations/19930084822>
