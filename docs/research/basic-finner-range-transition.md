# Where the boundary layer turned turbulent on the Basic Finner's range shots

**What this covers.** HPR Sim's zero-lift drag on the Basic Finner reads 0.072 to 0.100 below DREV's free-flight
range fits from Mach 1.832 to 3.147 ([#1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513)).
[basic-finner-drag-breakdown](basic-finner-drag-breakdown.md) put friction at +0.019 to +0.027 of that if the
models were turbulent from the tip, and could not say whether they were. This note asks what aeroballistic ranges
measured for transition, where that puts it on DREV's models, and what it leaves to the fins' leading edges, for
#1513, the accuracy page's Basic Finner drag row and [M1.14d's drag rows](../decisions-and-roadmap.md#m1-14d).
**How far to trust it:** the transition data come from a range at DREV's unit Reynolds numbers and wall temperature,
but on bare cones; DREV says nothing of transition, so its place on these models is **Inference**, as is all
friction arithmetic. C_X is on π d²/4; R_t is the Reynolds number on surface distance from the tip.

**In short: the nose was probably laminar, so friction adds less than the parent note's figure, but the share left
for the fins' edges stays near the parent's.**

- **Range cones at DREV's conditions stay laminar past a 10° nose.** AEDC's range fired sharp 10° cones at Mach
  2.2, walls at air temperature, 23 to 123 million per meter on the cone, bracketing DREV's 43 to 86 million.
  Potter's fit puts transition 3.4 to 4.4 calibers from the tip (2.3 to 5.9 with its scatter); the nose ends at
  2.84 (§1, §3). Sabot marks did not trip his cones. BRL's finned rounds of 1955, yawed on purpose by a magnet,
  were mostly turbulent over the whole body; several held laminar flow over the cone and part of the cylinder (§2).
- **With the nose laminar, friction adds +0.002 to +0.020 over HPR Sim's**, not the +0.025 to +0.035 of flow
  turbulent from the tip. Laminar fins would put it 0.003 to 0.026 below. A thinner layer at the base takes back
  up to 0.010 to 0.018 (§4, §5).
- **Left for the fins' leading edges and any fin-on-base term:** 0.069–0.087, 0.068–0.082, 0.060–0.072 and
  0.039–0.049 at Mach 1.832, 2.375, 2.718 and 3.147, around the parent's 0.070, 0.070, 0.062 and 0.042. DREV's
  nominal 0.004 d edges carry 0.044 to 0.048 of it (§5).
- **DREV's own shots fit transition varying from shot to shot, or a cant effect:** its uncanted models read 0.027
  to 0.052 below their canted neighbors at Mach 1.85 and 2.74, but not at 2.36 (§2).

## 1. What ranges measured on cones

Quiet free flight is the right reference: tunnel disturbances almost always make a tunnel's R_t inapplicable
elsewhere [1 p. 5]. AEDC's Range K was orders of ten quieter than tunnels, and a siren that raised its noise 200
times had no measurable effect [1 pp. 15, 41–43]. Each set below read transition from spark shadowgraphs.

| Set | Model, Mach on the cone | Unit Re, million per m | Wall | R_t, million |
|---|---|---:|---|---:|
| Potter 1974 [1] | 10° cones, 0.13 mm nose radius, 2.05 | 23–123, cone | T_w/T_aw 0.50 | 2.6–13.8 (23–25 points) |
| Potter 1975 [2] | 10° cones, 0.88–1.28 | 27–55, cone | T_w/T_aw 0.73–0.84 | 3.6–5.7 (8 shots) |
| Lyons and Sheetz [3] | 5° cones, 3.1 free stream | 39, free stream | T_w/T_r 0.22–0.27 | 1.4–8.4 (end), most 2.5–5.5 |
| Jedlicka and others [4] | finned body, 3.5 free stream | 79 and 157 | air temperature | laminar to 11 |

- **Potter's fit.** Two least-squares curves fit his Mach 2.1 and 4.3 range data equally well: R_t = 1,580
  (U/ν)^0.63 and 3.3 million + 5.3 (U/ν), with U/ν per cm on the cone [2 fig. 14, p. 25]. Read by pixel, his
  Mach 2.05 points scatter 0.69 to 1.34 times the first (**Inference**). His transition point lies closer to onset
  than to the end, and single sparks swing about ±22% [2 pp. 19–20].
- **Unit Reynolds number matters in quiet air too.** R_t grows as U/ν to the 0.65 at Mach 2 and 5, with 0.6 to 0.7
  defensible [1 p. 40]; Reda's Mach 4.5 range gave 0.71 [5 p. 19]. Mach 2.05 and 4.34 data coincide at equal unit
  Reynolds number, though T_w/T_aw is 0.50 and 0.18 [1 pp. 17, 37–38]; whether wall temperature offset a Mach effect
  there, Potter leaves open (p. 43).
- **Launch did not trip smooth models.** Sabot-contact marks of about 15 µin rms, and Mylar-wrapped against bare
  noses, changed nothing on Potter's cones [1 pp. 28–30]. Grooves 1.5 in from the tip moved transition forward only
  from about 600 to 900 µin rms, by eye, against 6.3 million on four smooth cones [1 fig. 14, p. 27]. Ames's polished
  hollow cylinders, fired at 130,000 to 250,000 g, stayed laminar at Mach 3.9 even with 0.001 in threads [6 pp. 5–6].
- **Fins and cold walls.** Ames's sabot-launched finned body was laminar over its whole length near zero incidence
  [4 pp. 4, 9]. NOL's very cold cones, read at full turbulence, sit mostly below Potter's 5.5 million (**Inference**).

## 2. What the finned models' own reports say

**DREV-TM-9703** [7] gives the shots but not the boundary layer. Its 30 mm models, a heavy-alloy nose on a steel
body and fins, left a 110 mm smooth-bore gun in a two-piece aluminum petal sabot with four centering screws at 340
to 1,511 m/s (pp. 3–5). The text never says laminar, transition or trip; the boundary layer is "clearly seen" in
Figs. 5–6 (p. 6), whose thresholded scans are too coarse to show it. Nor is the finish or launch acceleration given.
Table V's density and sound speed (PDF p. 41) put the 13 fitted shots' air at 293.5 to 294.3 K, 97.6 to 101.4 kPa.

- **The uncanted shots read low at two of three Mach numbers (Inference).** Each fitted shot's last two digits match
  a model in Table IV whose Mach agrees within 0.01, which gives its cant (PDF p. 39). In Table VIII's single fits
  (PDF pp. 44–47) the uncanted model reads 0.567 at Mach 1.850 against 0.594 (2°) and 0.598 (4°), and 0.400 at
  2.741 against 0.452 (2°) and 0.446 (4°); at 2.36 its 0.478 lies between 0.473 and 0.500. Mach differences in a
  group are worth under 0.013, yaw (mean squared 0 to 3.7 deg²) under 0.004 by DREV's yaw-drag term, cant under 1%.
  A laminar run one model kept and another lost (§4) is that size; so is the parent's fitted cant offset, 6.7 ±
  2.0% (its §6). The data can't tell them apart.

**BRL Report 934** [8] fired a 10-caliber finner with a 10° cone and four 8%-thick wedge fins of one-caliber chord at
the base, from a smooth-bore gun with a sabot; an electromagnet yawed its second group of 18 rounds (pp. 6–8).
Several of those "had stable laminar boundary layers over the cone and part of the cylindrical body" (p. 9). Most
were turbulent over the whole body, so the laminar rounds were corrected to full turbulence, by a method not stated.

- **The correction's size (Inference; by pixel, ±0.01).** Graph I (p. 22) shows three corrected points, near Mach
  0.98, 1.26 and 2.04, moved up by 0.045, 0.02 and 0.03. The last is round 3249 (Mach 2.050 in Table III, p. 39),
  flown at 5.0 deg² of mean squared yaw. By §4's method, 0.02 to 0.04 means transition 3.9 to 6.2 calibers from the
  tip, R_t 3.7 to 5.9 million, on a 0.75 in diameter judged from Fig. 3's scale and sea-level air at 15 to 25 °C;
  BRL states neither. Potter's fit gives 4.2 to 8.4 million there, so the round sits in its lower half.

## 3. Where transition would sit on DREV's models (Inference)

This applies Potter's power fit in DREV's air, with the cone's Taylor–Maccoll edge flow and his Mach 2.05 scatter.
Past the shoulder the Reynolds number grows at the free stream's lower unit value. The nose's surface is 86.4 mm.

| Mach | Mach on the cone | U/ν free stream, cone, million per m | R_t, million | Run, mm | x_t from the tip, calibers |
|---:|---:|---:|---:|---:|---:|
| 1.832 | 1.68 | 41, 43 | 5.6 (3.9–7.5) | 130 (89–174) | 4.4 (2.9–5.9) |
| 2.375 | 2.17 | 53, 59 | 6.8 (4.7–9.2) | 116 (80–155) | 3.9 (2.6–5.4) |
| 2.718 | 2.47 | 60, 69 | 7.6 (5.2–10.1) | 109 (75–146) | 3.7 (2.5–5.2) |
| 3.147 | 2.83 | 70, 86 | 8.6 (6.0–11.6) | 101 (70–135) | 3.4 (2.3–4.8) |

- **Why the range data apply.** DREV's unit Reynolds numbers lie inside Potter's span, his 0.13 mm nose radius
  matches DREV's 0.12 mm meplat, and walls at air temperature are 0.34 to 0.60 of total temperature here, against
  his 0.50 at Mach 2 and 0.18 at 4.3, whose data coincide (§1).
- **What would end it sooner.** Yaw, up to 1.9° rms here (0.19 of the cone angle): at 2.5° on a 10° cone, the
  lee-side correction Potter took from tunnel data is 0.48 [1 pp. 21–23], and Ames's finned body went turbulent on
  its sheltered side above about 1° [4 p. 9]. Also the nose-to-body joint, a centering-screw mark, or a finish
  rougher than about 15 µm near the tip; DREV gives neither the joint's place nor the finish.
- **How sure.** Medium that most or all of the nose was laminar on a smooth model at small yaw. Low on where
  transition landed on the body: no free-flight data past a cone-cylinder shoulder in this band were found, and
  BRL's rounds did not always behave like Potter's cones. His point is onset-like, so full turbulence lies aft.

## 4. Friction by transition position (Inference)

The method: Taylor–Maccoll edge flow on the cone, free-stream flow on the cylinder carrying the cone's momentum
deficit across the shoulder; laminar friction by Rubesin and Johnson's reference temperature [6 eq. 1, p. 17] with
the axisymmetric momentum integral (Mangler's √3); turbulent by van Driest II from a virtual origin at equal
momentum thickness [9 pp. 8–10]. Walls are at 294 K, as gun-fired walls stay cold [6 p. 6]; fins take their 1 d
chord. A turbulent layer restarted at x_t adds 0.002 to 0.004; one grown from the tip removes 0.004 to 0.007.

| x_t, calibers | 0 | 1.5 | 2.84 | 4 | 5 | 6 | 8 | fins turbulent | fins laminar |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Mach 1.832 | 0.091 | 0.089 | 0.081 | 0.071 | 0.063 | 0.054 | 0.035 | 0.040 | 0.012 |
| Mach 2.375 | 0.085 | 0.082 | 0.074 | 0.065 | 0.057 | 0.049 | 0.031 | 0.036 | 0.011 |
| Mach 2.718 | 0.081 | 0.079 | 0.070 | 0.062 | 0.054 | 0.046 | 0.030 | 0.034 | 0.010 |
| Mach 3.147 | 0.076 | 0.074 | 0.065 | 0.057 | 0.050 | 0.043 | 0.028 | 0.032 | 0.009 |

- **Turbulent from the tip: 0.131, 0.121, 0.116 and 0.108,** 0.025 to 0.035 above HPR Sim's 0.106, 0.090, 0.082
  and 0.073, and 0.006 to 0.008 above the parent's 0.125, 0.114, 0.108 and 0.100. The cold-wall factor matches the
  parent's 1.14 to 1.32; the rest is the cone's compressed edge flow and its thinner layer carried onto the
  cylinder, which a flat-plate sum leaves out (the parent's exact sum was not traced).
- **At §3's transition, with turbulent fins: 0.108, 0.102, 0.098 and 0.093,** +0.002, +0.012, +0.016 and +0.020
  over HPR Sim's; across §3's band, +0.014 to −0.011 at Mach 1.832 and +0.028 to +0.010 at 3.147. Laminar fins
  would take 0.023 to 0.028 more off.

## 5. The base, and what is left for the fins' edges (Inference)

**A laminar run raises base drag.** With fins at the base the layer there is turbulent either way, but a laminar run
leaves it thinner: at Mach 2.375 its momentum thickness at the base is 0.87, 0.77 and 0.68 of the value for flow
turbulent from the tip, for x_t of 2.84, 4 and 5 calibers. On finless ogive-cylinders at Mach 2.73 to 4.48, a trip
near the vertex left the base pressure coefficient 7% to 11% less negative than natural transition, traced to the
thicker layer [10 p. 8]; Love gives 5% to 10% [11 p. 15]. On the parent's finless base bands a run to mid-body
adds +0.007 to +0.018, +0.005 to +0.014, +0.005 to +0.012 and +0.004 to +0.010, and §3's shorter runs less. With
fins at the base it is a guess.

Left for the fins' leading edges and any fin-on-base term: the gap less friction over HPR Sim's, less the parent's
finless base, nose and face terms (net +0.008, +0.006, +0.005, +0.003), less that base effect (zero to mid-body).

| Mach | Gap | Turbulent from the tip | §3, fins turbulent | §3, fins laminar | DREV's nominal edges |
|---:|---:|---:|---:|---:|---:|
| 1.832 | 0.097 | 0.064 | 0.069–0.087 | 0.097–0.115 | 0.044 |
| 2.375 | 0.100 | 0.063 | 0.068–0.082 | 0.094–0.108 | 0.046 |
| 2.718 | 0.093 | 0.054 | 0.060–0.072 | 0.084–0.096 | 0.047 |
| 3.147 | 0.072 | 0.034 | 0.039–0.049 | 0.062–0.072 | 0.048 |

- **The parent's split stands.** Its leftover, 0.070, 0.070, 0.062 and 0.042, sits inside the "fins turbulent"
  column: the laminar nose saves friction, and its thinner base layer gives part of it back.
- **After the nominal edges, 0.013 to 0.043 stays open below Mach 2.8, and none at 3.147.** The remainder falls with
  Mach, as the parent's sharp-fin base increments do (its §4), while the edge term rises slightly. A radius alone
  would need 0.005 to 0.008 d, a different one at each Mach (each 0.001 d is about 0.012 at Mach 2.375,
  [basic-finner-edge-radius](basic-finner-edge-radius.md)).
- **Laminar fins would widen it by 0.023 to 0.028.** From Mach 2.375 to 3.147 their chord Reynolds numbers, 1.6 to
  2.1 million, lie below those at which ground plates with like edge radii went turbulent in a tunnel, about 2.5
  million at Mach 2.5 and 3.0 to 3.5 at 3.0 [12 fig. 3]; Mach 1.832 is outside those data. But the body's turbulent
  layer enters each root, and a sabot petal could nick an edge.

## What this suggests

1. **Carry friction in #1513's comparison as a band:** about −0.04 (laminar nose and fins) to +0.035 (turbulent
   from the tip), and +0.002 to +0.020 by Potter's criterion with turbulent fins. The parent's cold-wall friction,
   turbulent from the tip (+0.019 to +0.027), sits 0.007 to 0.017 above the laminar-nose value at Potter's central
   point; with the laminar run and its base effect, about the parent's split remains.
2. **Check the uncanted shots' low drag** at Mach 1.85 and 2.74 against each shot's spin and yaw history (DREV's
   Appendix B); thirteen shots cannot separate cant from transition in a fit.
3. **A quiet-air criterion above Mach 1.5:** 9 to 17 cm of laminar run on a smooth 10° nose at Mach 1.83 in
   sea-level air, the low end of [laminar-run-hobby-rockets](laminar-run-hobby-rockets.md)'s 12 to 46 cm at 600 m/s.

## Open questions

- Which of DREV's shots ran laminar, and whether the uncanted shots' lower drag is cant or transition: the finish,
  the nose joint's place, the launch loads and full-resolution shadowgraphs would tell; none was found in public.
- Whether the fins ran laminar behind a 0.004 d edge with turbulent flow at their roots, and what that does to their
  blunt bases' pressure; and how a thinner layer moves base pressure with fins at the base. No data found.
- Not read: the journal versions of Potter's (AIAA J. 13(3), 1975) and Reda's (AIAA J. 17(8), 1979) range work,
  whose reports were read; Sheetz's NOL range papers (no public copy found); Schneider's 1999 review of flight
  transition data (no open copy with clear terms). BRL 934 does not state its correction method or model diameter.

## Sources (read 2026-12-16; printed pages unless "PDF")

US NACA, NASA and DoD reports are public. The AEDC, NSWC and BRL copies are marked approved for public release;
NOLTR 61-83's release block is illegible in its scan. DREV-TM-9703 is Crown copyright.

1. J. L. Potter, *Studies of Boundary-Layer Transition on Aeroballistic Range Models*, AEDC-TR-73-194, 1974.
   <https://archive.org/details/DTIC_AD0778841>
2. J. L. Potter, AEDC-TR-74-115 (transition on cones near Mach 1), 1975. <https://archive.org/details/DTIC_ADA003493>
3. M. C. Lyons Jr., N. W. Sheetz Jr., NOLTR 61-83, 1961. <https://archive.org/details/DTIC_AD0271681>
4. J. R. Jedlicka, M. E. Wilkins, A. Seiff, NACA RM A53L18, 1954. <https://ntrs.nasa.gov/citations/19930088013>
5. D. C. Reda, NSWC/WOL TR 77-59, 1977. <https://archive.org/details/DTIC_ADA054591>
6. S. C. Sommer, B. J. Short, NACA TN 3391, 1955. <https://www.pdas.com/refs/tn3391.pdf>
7. A. D. Dupuis, W. Hathaway, DREV-TM-9703, 1997; cited only. <https://archive.org/details/DTIC_ADA636861>
8. L. C. MacAllister, BRL Report 934, 1955. <https://archive.org/details/DTIC_AD0068959>
9. E. J. Hopkins, M. W. Rubesin and others, NASA TN D-5089, 1969. <https://ntrs.nasa.gov/citations/19690019766>
10. J. O. Reller Jr., F. M. Hamaker, NACA TN 3393, 1955. <https://ntrs.nasa.gov/citations/19930084104>
11. E. S. Love, NACA TN 3819, 1957. <https://ntrs.nasa.gov/citations/19930084517>
12. W. Jillie, E. J. Hopkins, NASA TN D-1071, 1961. <https://ntrs.nasa.gov/citations/19980227973>
