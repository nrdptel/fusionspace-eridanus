# How far off its axis a built rocket's center of gravity sits, and what that does

This note sizes a lateral center-of-gravity (CG) offset: the limits programs set, what balance reports measured, what a
hobby tolerance stack gives, and what the offset does in boost and coast. It feeds [M1.14f](../ROADMAP.md) (the audit's
asymmetries), [#219](https://github.com/nrdptel/fusionspace-eridanus/issues/219) (public designs drifting in a calm
vertical flight in HPR Sim alone) and evidence row [G15](https://github.com/nrdptel/fusionspace-eridanus/issues/668),
reusing [thrust misalignment](hobby-thrust-misalignment.md)'s two rockets and scripts. Trust: limits and budgets are
read from primary texts; no hobby offset is published, so the stack and every flight effect are arithmetic on invented
rockets by scripts kept with the cache (**Inference**). Read 2026-12-17.

**In short.** Programs balance payloads tightly, mostly for spinning flight: NASA's 300 oz·in limit puts a 500 lb to
2,900 lb payload's CG 0.95 mm to 0.16 mm off the axis [1]; eight balanced Vanguard units sat about 0.02 mm to 0.17 mm
off [4]. No dispersion budget read gives the offset a row: thrust misalignment includes it [10, 8]. No maker publishes a
hobby wall, ring or fin-mass tolerance; a stack of industrial tolerances and listed masses puts a typical build's CG
0.5 mm (54 mm) to 0.75 mm (98 mm) off the axis, 1.8 mm to 3.1 mm with every term at its limit (**Inference**). In
boost it acts as a thrust offset: 2.0° to 4.4° of path turn per mm by burnout, so a typical build turns the path 0.7 to
0.9 times as far as a 0.1° thrust tilt and drifts apogee 0.6 to 1.3 times as far as a 5 mph wind: not negligible. In
coast drag pushes back, under 0.04° of trim per mm. #219's examples sit 0.10 mm to 0.19 mm off from their lug alone,
near a typical build's share: HPR Sim's drift has a real cause, as RocketPy flies it [19]; OpenRocket doesn't [20].

## 1. Limits programs set (requirements)

- **NASA.** A payload in launch configuration must hold tip runout under 0.25 in (0.40 in past 250 in), static
  imbalance under 300 oz·in and dynamic under 20,000 oz·in², unless its engineers relax them [1] PDF p. 104 (2015: the
  same, no 0.40 in case [2] p. 91). On Black Brant IX payloads of 500 lb to 2,900 lb [1] PDF p. 144, 300 oz·in is a CG
  0.95 mm to 0.16 mm off the axis (**Inference**, `conversions.py`). It binds the payload, not the motor.
- **REXUS.** Each module's CG "shall be as close as possible" to the axis, and Esrange balances the whole payload
  at about 3 Hz [3] pp. 47, 103. No limit is printed; teams measure their CG to ±20 mm [3] p. 48.
- **Vanguard.** 2 oz·in, 0.0058 in (0.15 mm) at 21.5 lb [4] PDF pp. 7, 24. IREC's guide has no balance item [18].
- **Why they balance.** On the Nike-Tomahawk's 9 in stage a CG offset over 0.165 in (4.2 mm) can hold roll lock-in at
  16 arc-minutes of fin cant; at 0.11 in (2.8 mm) it breaks out at 20 s [5] PDF p. 14. Lockheed names a lateral CG
  offset lock-in's main source [6] PDF p. 4; balancing is "easy and effective" [7] p. 5. The rules serve spin.

## 2. What balance reports measured

- **Vanguard (measured).** After balancing, 0.1 to 0.2 oz·in on 3 test spheres and 0.3 to 2.3 oz·in on 8
  instrumented units (one, at 2.3, over the limit), dynamic 0.9 to 5.5 oz·in², with 0.04 lb to 0.36 lb of
  counterweight each [4] PDF p. 20. At 21.5 lb that is about 0.02 mm to 0.17 mm (**Inference**; masses not tabulated).
- **A motor's own offset grows as it burns.** The Star 31's 1.27 mm bore concentricity tolerance gives under
  0.12 kg·m of static unbalance loaded, about ten times that as the bore burns out, and the CM offset grows faster
  still [8] p. 797. No hobby grain's bore tolerance is published, so this term stays unbounded.
- - **Amateur (not lateral).** A Reaction Research Society article balances a 5.2 kg payload in planes 90° apart,
  adding two 17.3 g weights for a 0.057 in (1.45 mm) gap [9]; supports along a level axis read axial balance only
  (**Inference**).
- **Hobby (none found).** 13 of 111,911 cached Rocketry Forum posts (9 threads; counted only) mention it, no size.

## 3. A hobby tolerance stack (Inference)

**Inputs.** No hobby maker read states wall evenness: a vendor holds 1/16 in carbon tube walls to ±0.005 in, 8% [22],
and a wound-tube sheet gives only inside and outside diameters [23]. A wall t₀ + Δ cos θ puts the tube's own CG
R·Δ/(2t₀) off the axis (the exact annulus is 3% more at 98 mm); calipers across a diameter cancel the cos θ part, so
no diameter tolerance bounds it. G-10 sheet is held to ±0.010 in at 0.125 in [24], laser-cut plywood to ±0.005 in
[25]; a 54 mm case sits 0.18 mm to 0.33 mm off center at most ([misalignment note](hobby-thrust-misalignment.md) §2);
no ring tolerance was found. Listed masses: rail buttons 1.9 g (1010) and 6.7 g (1515) [26]; a 9 V battery 45 g [27];
a 2S LiPo 31.7 g [28]; an altimeter about 12 g [29]; a 60 in chute 6.8 oz [30]; 5/8 in nylon cord 3.69 oz for 15 ft
and 6.15 oz for 25 ft [31]; paint 115 to 174 g/m² ([mass growth](hpr-flyer-mass-growth.md)).

**Rockets** (the misalignment note's, `b_stack.py`). A: 98 mm fiberglass dual-deploy, 2.0 m, 5.0 kg (4.5 kg burnt),
a 54 mm motor in two plywood rings. B: 54 mm minimum diameter, 1.2 m, 1.5 kg (1.3 kg). Assumed: glass 1,850 kg/m³;
8% on every shell; noses 0.35 and 0.12 kg; motors 1.0 and 0.45 kg (0.5 and 0.2 kg propellant); fins 120 g and 25 g,
cut from separate sheets, their CG 0.4 span out; fillets 25 g and 8 g a fin, ±20%; rings ±0.005 in twice (bore to
rim, and play); cords bundled up to 25 mm and 10 mm off the axis; paint ±30%; button hardware 3 g and 1.5 g;
batteries 10.4 mm and 6.1 mm off a sled, altimeters opposite. "Random" terms point any way (rms: limit/√3 for one
part, the vector sum for three fins); "design" terms are fixed by the layout; typical = √(design² + rms²).

| Term, mm at liftoff | A limit | A rms | B limit | B rms |
|---|---|---|---|---|
| Tube and nose walls, 8%; paint ±30% | 0.66; 0.14 | 0.25; 0.08 | 0.42; 0.09 | 0.21; 0.05 |
| Fins ±8%; fillets ±20%; motor seat | 0.35; 0.11; 0.12 | 0.18; 0.06; 0.04 | 0.14; 0.07; 0.10 | 0.07; 0.03; 0.06 |
| Shock cords bundled; chute in its bag | 1.37; 0.04 | 0.58; 0.02 | 0.70; 0.07 | 0.40; 0.04 |
| Design: rail buttons; sled | 0.21; 0.14 | | 0.14; 0.07 | |
| **Design; random rms; typical; limit** | 0.35; 0.66; **0.75**; 3.14 | | 0.21; 0.47; **0.51**; 1.79 | |

Burnt: typical 0.83 mm and 0.59 mm, limits 3.42 mm and 2.01 mm. The cord term is geometry alone (folded across the
bore, about none); a seat offset also moves the thrust line (net 0.7 to 0.9 of it). Typical: 0.8% to 0.9% of diameter.

## 4. #219's examples (Inference)

From the example files in OpenRocket 24.12 [32], read as data (`b_ork_lug.py`): the *3D printable nose cone and fins*
design's PETG launch lug (3.5 mm outer radius, 1 mm wall, 35 mm long) weighs 0.83 g; resting on the 24.8 mm tube its
axis sits 15.9 mm out, moving the CG 0.16 mm to 0.19 mm on the stored 70 g to 81 g. *A simple model rocket*'s
cardboard lug, 0.45 g at 16.0 mm, gives 0.10 mm to 0.12 mm on 60 g to 71 g; nothing else in it is off the axis. That
is 0.4% to 0.75% of the diameter, half to most of a typical build's 0.8% to 0.9% (§3); with the lug's mass on the axis
the drift fell from 10.5 m to 0.15 m (#219's thread).

## 5. What the offset does in flight (Inference)

**The model** (`b_flight2d_cg.py`, the misalignment note's pitch-plane flight plus ε): thrust passes ε from the CG
(moment Tε, as a thrust offset ε), drag on the axis pushes back (−D cos α · ε), gravity adds none. In boost 1 mm equals
a tilt ε/l, l the nozzle behind the CG: 0.09° for A (l = 0.643 m), 0.17° for B (0.337 m). Vertical rail, calm, no roll:

| Case | per mm: turn, drift | typical ε | limit ε | 0.1° tilt | 0.25° tilt | 5 mph wind |
|---|---|---|---|---|---|---|
| A, T/W 5, 1.5 m rail | 2.63°, 24 m | 1.98°, 18 m | 8.28°, 74 m | 2.80°, 26 m | 7.01°, 63 m | −3.33°, −28 m |
| A, T/W 5, 3.66 m | 2.03°, 18 m | 1.52°, 14 m | 6.37°, 56 m | 2.15°, 19 m | 5.37°, 48 m | −2.91°, −24 m |
| A, T/W 10, 1.5 m | 2.33°, 65 m | 1.75°, 49 m | 7.32°, 203 m | 2.46°, 71 m | 6.16°, 177 m | −2.31°, −58 m |
| B, T/W 15, 1.5 m | 4.35°, 147 m | 2.23°, 76 m | 7.80°, 262 m | 2.41°, 85 m | 6.04°, 212 m | −1.99°, −60 m |

Each cell: the path's turn at burnout, then the drift at apogee (`b_cg_effects.out`); a wind's are upwind.

- **Drag's share.** Drag's moment trims 2% to 6% off an equal thrust offset's drift (−0.03° to −0.09° of turn per
  mm). Apogee falls 0.07% to 0.13% at the typical offset, 1.2% to 1.8% at the limit.
- **Coast trim.** The fins hold drag's moment at α = C_D ε/(C_Nα s_m), s_m the static margin: 0.021° per mm for A,
  0.034° for B; the drag-only run holds 0.020° and 0.034° a second after burnout. AMCP's static unbalance [11] p. 7-27.
- - **Direction.** The nose turns toward the heavy side: the design terms toward the buttons and batteries (one side
  here, by assumption), the random ones anywhere, fixed in the body. A displaced CG gives "larger angular error" than
  a tilted thrust [11] p. 7-3.
- - **Roll.** Spin leaves about 0.24 to 0.32 of a body-fixed error at 1.2 revolutions in the first wavelength of yaw,
  0.10 to 0.16 at 2, 0.05 to 0.07 at 3 ([11] Fig. 7-16, p. 7-18, read from the plot). At a median 237°/s at burnout
  (middle half 87 to 587; [roll rate as flown](roll-rate-as-flown.md)), in step with speed, A rolls 0.84 (0.31 to 2.1)
  times in that distance at T/W 5 and 0.39 (0.14 to 0.96) at T/W 10, B 0.26 (0.10 to 0.65) (`b_roll.py`). Mostly below
  the plotted range: roll's averaging here is partial and unbounded.

## 6. How budgets and simulators carry it

| Budget | Terms | CG offset row? | Thrust misalignment |
|---|---|---|---|
| MIL-HDBK-762 Table 2-1, artillery rocket [10] p. 2-16 | 8 | no | 0.5 mrad, 1σ |
| MIL-HDBK-762 Table 4-6 [10] PDF p. 175 | 10 | no; dynamic imbalance 0.5 mrad | 0.5 mrad, 1σ |
| AMCP 706-280 Table 7-1 [11] PDF p. 154 | 10 | no; dynamic unbalance 1.0 mil | 1.0 mil, 1σ |
| Black Brant VC, 1973 [12] PDF p. 7 | 7 | no | 0.2°, 3σ: 21.6 of 38 mi |
| AUSROC II [13] pp. 28–29; FAA [14]; 14 CFR 417 [15]; GSFC-STD-8009 [16] p. 87 | 3; 13; 14; 12 | no | listed |

- **Folded into thrust misalignment.** MIL-HDBK-762's includes "the displacement of the center of mass" [10] p. 2-15;
  Knauber adds 57.3 (ΔZ_cm − Z_T)/(X_T − X_cm) degrees for it [8] pp. 794–795; AMCP lists static unbalance [11] p. 7-27
  but gives it no row. Mayo and Nolan take a 0.01 ft (3.0 mm) thrust offset as "consistent with" dispersion studies [5]
  PDF p. 10; GSFC-STD-8009 asks a CG offset only for engine-out tumble [16] p. 86; a 1967 paper names "mass imbalance"
  with no value [17] PDF p. 370.
- - **RocketPy** (MIT) [19]: `add_cm_eccentricity` moves the thrust and aerodynamic lines together (`rocket.py`
  1992–2027): moments e·T and e·R3, R3 = −D (`flight.py` 1959–1960, 2051, 2069–2070, 2643–2651), net e(T − D) as in
  §5, and a roll moment from side forces (2120); lever arms hold e only if set after it (`rocket.py` 701–702,
  **Inference**).
- **OpenRocket** (docs only): Monte Carlo has "an axial CG offset"; radial CG offsets and thrust-vector misalignment
  are future work [20]; the technical documentation assumes an axisymmetric body, its CG override axial [21] pp. 21, 66.
- **HPR Sim** sums every force's moment about the nose tip and moves it to the CG (`dynamics.rs`, `free_motion`), so
  thrust and drag both act about an off-axis CG, as in RocketPy (**Inference**, from the code); it warns when the CG
  sits off the axis ([ADR-201](../decisions/0201-the-unknown-signs.md), the unknown signs).

## 7. Which way leaving it out errs (Inference)

| Output | omitting it reads | flattering? | size here, typical build |
|---|---|---|---|
| Path at burnout, apogee drift | too near nominal | yes, for range and safety areas | 1.5° to 2.2°; 14 m to 76 m |
| Angle of attack after the rail | low | yes, for stability | 1.3° to 3.4° per mm, first second (misalignment §5) |
| Mean apogee | high | no: the safe side for a waiver | 0.07% to 0.13% |

## What this suggests

- **#219's sign.** HPR Sim's drift on the public examples has a real cause, a lug's mass off the axis, which RocketPy
  flies the same way and OpenRocket's docs leave out; the design terms here turn the path 0.7° to 0.9°.
- **M1.14f's lateral-CG item: cited, not negligible.** Two tests could pin it: boost's moment Tε against a thrust offset
  of the same size, and coast's trim against its closed form, with RocketPy's `add_cm_eccentricity` the oracle.
- **A random CG term for Monte Carlo,** labeled assumed: 0.47 mm to 0.66 mm rms in any direction (1.3° to 2.0° and
  12 m to 69 m per σ here), beside a design file's own off-axis masses, with drag's opposite moment kept.
- **To measure:** a tube's wall at four points; a finished rocket's spin-balance; a calm flight with a known offset.

## Open questions

- No hobby lateral CG offset is published or measured; NSROC's procedures, MORABA's limits, Esrange's reports aren't.
- Assumed: hobby tubes' wall evenness (the 8% is a carbon tube's), ring tolerances (a listing gave HTTP 403), where
  cords sit, fillets, paint; a hobby grain's bore concentricity is unbounded [8].
- Roll's averaging below one revolution per wavelength of yaw; the stack's dynamic unbalance; a lug's own off-axis
  drag in #219's examples. Darwell and Trubridge (1967), cited by the misalignment note's [2], was not found online.

## Sources

Read 2026-12-17. NTRS *n* is <https://ntrs.nasa.gov/citations/n>. US government works: 1, 2, 4, 5, 10–12, 14–16 (16's
cached copy bears a reseller's stamp); MIT: 19; the rest, contractor reports 6 and 17 too, cited only, cached under
`refs/`. 7 and 8 are copies at <http://www.rsandt.com/media/>.

1. NASA/TP-20230006855, *Sounding Rockets User Handbook*, 2023, NTRS 20230006855. 2. Its 2015 edition, 810-HB-SRP,
   <https://www.nasa.gov/wp-content/uploads/2023/09/sounding-rocket-program-handbook.pdf>.
3. *REXUS User Manual* v7.17, 2021, <https://rexusbexus.net/?p=90>. 4. TN D-498 (Vanguard), 1961, NTRS 19980227279.
5. Mayo, Nolan, X-721-67-145, 1967, NTRS 19670012748. 6. Lockheed LMSC 684879, 1968, NTRS 19680016252.
7. Hoult, Tran, roll lock-in fin design, 2015. 8. Knauber, thrust misalignments of fixed-nozzle solid rocket motors,
   J. Spacecraft and Rockets 33(6), 1996 (AIAA 95-2874). 9. Claybaugh, RRS, 2023, <https://rrs.org/?p=8732>.
10. MIL-HDBK-762(MI), 1990, <http://mae-nas.eng.usu.edu/MAE_5900_Web/5900/USLI_2010/PDF_files/rocket_handbook.pdf>.
11. AMCP 706-280, 1968, <https://everyspec.com/ARMY/ARMY-General/AMCP_706-280_JUL1968_50859/>.
12. TM X-70474 (Black Brant VC), 1973, NTRS 19730024047.
13. Jepps, AUSROC II, 1991, <http://www.sworld.com.au/steven/space/>.
14. FAA, draft unguided suborbital guidance, 1998, `Attachment_1-Trajectory_Analysis.docx` under
    <https://www.faa.gov/sites/faa.gov/files/space/legislation_regulation_guidance/>.
15. 14 CFR 417 App. C, <https://www.law.cornell.edu/cfr/text/14/appendix-C_to_part_417>. 16. GSFC-STD-8009, 2019,
    <https://www.nasa.gov/wp-content/uploads/2023/09/gsfc-std-8009-range-safety-manual.pdf>.
17. DTIC AD0661631, 1967, <https://archive.org/details/DTIC_AD0661631>. 18. IREC DTEG v1.1.3,
    <https://www.soundingrocket.org/uploads/9/0/6/4/9064598/2025_irec_dteg_v1.1.3_10-22-24.pdf>.
19. RocketPy, commit 9bd6ad3, <https://github.com/RocketPy-Team/RocketPy>. 20. OpenRocket 23.09 docs (Monte Carlo
    and basic design pages), <https://openrocket.readthedocs.io/en/latest/>. 21. Niskanen, OpenRocket technical
    documentation 13.05, 2013.
22. McMaster-Carr, <https://www.mcmaster.com/products/carbon-fiber-tubing/> (not cached). 23. Rock West, RW-PS-071 Rev
    F, cached with [airframe tolerances](hobby-airframe-tolerances.md).
24. Trident Plastics, <https://plastics.tridentplastics.com/compare/phenolic-laminate/nema-fr4-g-10-glass-epoxy-sheet>.
25. <https://sendcutsend.com/baltic-birch-plywood/>. 26. Apogee Components 13060, 13063,
    <https://apogeerockets.com/building_supplies/rail_buttons/1in_1010_rail_button_standard>.
27. <https://data.energizer.com/pdfs/522.pdf>. 28. <https://overlander.co.uk/450mah-7-4v-2s-40c-lipo-battery.html>.
29. <https://eggtimerrocketry.com/eggtimer-quantum/>.
30. <https://shop.fruitychutes.com/products/iris-ultra-60-compact-parachute-19lbs-20fps-12lbs-15fps>.
31. <https://the-rocketman.com/tubular-nylon-shock-cords>. 32. OpenRocket 24.12, `datafiles/examples/` in its jar
    (GPL-3.0; read as data, nothing copied).
