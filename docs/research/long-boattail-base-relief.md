# Base pressure behind boattails longer than 1.5 calibers, below Mach 0.9

**In short: the three boattails longer than 1.5 calibers found measured with no rear sting at Mach 0.6 to 0.8
relieve their bases about as the law K = 1 − 0.098 β (l/d)^0.38 says, with β the steepest slope; a faired
correlation through the one large series of long, shallow arcs reads far less relief.** The three sit 0.01 to 0.12
above the law in K. Refitted with them, the length exponent is 0.34 and 0.3 to 0.4 fits; no length term misses them
by 0.25 rms. No one shape was measured at two lengths past 1.5 calibers. Payne's 1980 arc correlation, partly from
NACA RM L56K22's solid-base arcs, reads K 0.32 to 0.49 above the law for arcs 2.2 to 3.1 calibers long at 3° to 8°,
and 0.22 to 0.27 above Kurn's measured arcs. On the Hermes A-3A the law still reads 0.004 to 0.012 high on the
largest cross-section ([boattail-base-relief-law](boattail-base-relief-law.md) §4); only an exponent of 0.5 or more
closes it (**Inference**). No 3° to 6° cone 2 to 3 calibers long was found below Mach 0.9. Read 2026-12-17.

**How far to trust it:** every value is read by pixel off a scanned plot, with its reading error. Only three
boattails past 1.5 calibers were found measured at Mach 0.6 to 0.8, in two tunnels: a smooth curved one and two
circular arcs, one at 14.6°, past the law's 3° to 10°; none is a 3° to 6° cone. RM L56K22 was not reached: its
cones are seen only in a later replot at Mach 0.9, its arcs only in faired, partly extrapolated curves. This note
is for the base-behind-a-boattail row of [accuracy](../accuracy.md), with the Hermes A-3A in the core band.

## 1. The question

K is a boattailed base's pressure coefficient C_pb, (p_b − p∞)/q∞ on the base area, over a flat base's from the
same rig at the same Mach number. K = 1 is no relief, K = 0 no base drag, K below 0 a base pushed forward. The law
was fitted to Compton's strut-held cones (NASA TN D-4821; 3° to 10°, l/d 1.0 and 1.5, Mach 0.3 to 0.6). The
Hermes A-3A's 4.5° frustum is 2.25 calibers long, 3.0 with the arc ahead of it, so its length term is extrapolated.

## 2. The new readings

Three reports hold a boattailed base without a rear sting, with the same rig's flat base, past 1.5 calibers. Reading
errors are half the symbol or line width plus the axis calibration. Salmi's from the earlier note are restated.

**Lee and Summers, NACA RM A57I09 [1].** A fineness-10 body in the Ames 2- by 2-ft transonic tunnel, perforated
walls; subsonic wall interference was "small enough to require no corrections" (p. 4). The boattail runs from 80%
to 100% of the length: 2.0 calibers, d_B/d 0.575, zero slope at the base (p. 3). From Fig. 1's closed form (printed
p. 9) the slope peaks at 7.9° two-thirds of the way back and the chord angle is 6.1° (**Inference**). The cylinder
shares the nose and length; Re is 8 million on the length, transition fixed at 20%, probable error in C_DB ±0.004
(p. 4). C_DB is on the frontal area (p. 2), so C_pb = −C_DB/0.331 on this base. At zero sting diameter the model
is held by its side support alone (p. 4; Figs. 16 and 19). The ±0.004 is ±0.012 in C_pb on this base, ±0.10 in K.

| body, side support alone | Fig., printed p. | Mach 0.6 | 0.8 | 0.9 | ± reading, C_DB |
|--|--|--:|--:|--:|--:|
| cylinder, C_DB on its base | 19, p. 28 | 0.119 | 0.130 | 0.133 | 0.003 |
| boattail, C_DB on frontal area | 16, p. 25 | +0.001 | 0.000 | −0.002 | 0.002 |
| boattail C_pb on its base | | −0.003 | 0.000 | +0.006 | 0.006 |
| K | | +0.03 | 0.00 | −0.05 | 0.10 |

**Kurn, ARC CP-984 (RAE TR 66298) [2].** A tangent ogive afterbody 3.33 calibers long, cut short at three stations,
on a 1.5 in tube that enters from upstream; the model has the tube's diameter (p. 4; Fig. 2). It ran in the RAE 2
ft by 1.5 ft transonic tunnel at 2.69 million per ft, Mach 0.8 to 1.3 (p. 4); no wall correction is mentioned. The
boundary layer on the tube is thick: δ/D 0.435 at Mach 0.9 (p. 6). Each base has an open hole 0.6 in deep, a little
wider than 0.8 of the base, left unblanked without a sting (p. 5). Base slope and length come from Fig. 2 (PDF p.
20); the slope steepens toward the base, so it is the steepest one. Fig. 6 (PDF p. 29), Mach 0.80, no sting:

| D_B/D | β at base | l/d | C_pb | ± | K |
|--:|--:|--:|--:|--:|--:|
| 1.000 | 0 | 0 | −0.107 | 0.003 | 1 |
| 0.939 | 4.4° | 0.83 | −0.075 | 0.003 | 0.70 |
| 0.703 | 9.6° | 1.83 | +0.015 | 0.003 | −0.14 |
| 0.283 | 14.6° | 2.83 | +0.108 | 0.003 | −1.01 |

The Mach 0.80 curve is told by its label's arrow; Payne's replot of its cylinder reads −0.108 ([3] Fig. 13).

**Silhan and Cubbage, NACA RM L56K22, through Payne, Hartley and Taylor [3].** The report itself was not reached
(§6). Payne's Vol. 1 says its cones had "a solid flat base and no nozzle provisions" (p. 7). He left its cones' base
pressures out of his conical fit for not following the others' pattern (p. 8), but used its solid-base circular
arcs in his arc correlation (pp. 9–10; §3). It plots a few cone points, at Mach 0.9 only, in Fig. 6 (printed p.
31), and its cylinder in Fig. 13 (p. 49):

| L56K22 model | d_B/d | l/d | Mach | C_pb | ± | K |
|--|--:|--:|--:|--:|--:|--:|
| cylinder | 1.00 | 0 | 0.6 / 0.8 / 0.9 | −0.131 / −0.135 / −0.129 | 0.004 | 1 |
| 3° cone | 0.70 | 2.86 | 0.9 | −0.112 | 0.003 | 0.87 ± 0.04 |
| 3° cone, under a circle | 0.85 | 1.43 | 0.9 | −0.112 | 0.005 | 0.87 ± 0.05 |

- The scan is 300 ppi, 1-bit; the 1.43-caliber point lies under Cubbage's 16° circle, so it is likely, not certain.
- Payne's replot, checked: his Compton 3° points at Mach 0.9 read −0.097 (l/d 1.0) and −0.087 (l/d 1.5), 0.010 and
  0.014 above the same cones read from Compton directly (−0.107, −0.101). Payne says he took Compton's open bases,
  which read about 0.01 less base drag (pp. 7–8), so the replot looks faithful to about 0.005 (**Inference**).
- Rig not stated; Cubbage calls the studies concurrent ([4] p. 2), so likely his tube, δ/d 0.20 (**Inference**).

**Salmi, NACA RM E54I13 [5], restated.** 5.63° cones on a tube from upstream, Mach 0.9 only, δ/d 0.17, 3.7 to 4.6
million per ft (pp. 4–5), with no wall correction on the pressures (p. 6). Against his flat base, −0.141, K is
about 0.00 at 1.27 calibers, −0.16 at 1.90, −0.12 at 2.41 and −0.32 at 2.95 (Fig. 8, pp. 19–20, read in the
earlier note). The open 0.75 in nozzle fills 25%, 36%, 51% and 80% of these bases (**Inference**, sizes on p. 4).

## 3. Does K keep falling past 1.5 calibers?

**At Mach 0.6 to 0.8 the measured readings fit the law with its length term; a faired correlation does not.** With β
the steepest slope, the original law reads the five no-sting readings past 0.8 calibers within 0.01 to 0.12 in K,
every one at or above it (less relief):

| reading | β | l/d | Mach | K measured | K law | measured − law |
|--|--:|--:|--:|--:|--:|--:|
| Lee and Summers | 7.9° | 2.00 | 0.6 / 0.8 | +0.03 / 0.00 | −0.01 | +0.03 / +0.01 |
| Kurn 0.939 | 4.4° | 0.83 | 0.8 | 0.70 | 0.60 | +0.10 |
| Kurn 0.703 | 9.6° | 1.83 | 0.8 | −0.14 | −0.18 | +0.04 |
| Kurn 0.283 | 14.6° | 2.83 | 0.8 | −1.01 | −1.12 | +0.12 |

(**Inference**, here and in the next three tables: hand fits in a script kept under `refs/`.)

- **The angle that fits these is the steepest slope.** Lee and Summers' base slope is zero, so a base-slope law says
  no relief, K = 1; the base reads K = 0. The 6.1° chord angle gives 0.22, the 7.9° steepest slope −0.01. Kurn's
  arcs and the parabolic flight bodies steepen to the base, so for them the base slope is the steepest one.
- **The length exponent.** With a refitted for each n on Compton's 18 readings (six cones, Mach 0.3, 0.4 and 0.6):

| n | a | rms on Compton | rms on the five | mean of the five, measured − law | Hermes K, l/d 3.0 to 2.25 |
|--:|--:|--:|--:|--:|--:|
| 0 (no length term) | 0.106 | 0.072 | 0.25 | −0.15 | 0.52 |
| 0.3 | 0.099 | 0.048 | 0.055 | +0.01 | 0.38 to 0.43 |
| 0.38 (the law) | 0.098 | 0.047 | 0.069 | +0.06 | 0.33 to 0.40 |
| 0.5 | 0.095 | 0.049 | 0.16 | +0.13 | 0.26 to 0.36 |

- Fitted on all 23: a 0.098, n 0.34, rms 0.048; without Kurn's 14.6° arc, n 0.38. Weighted by each reading's
  error, n of 0.3 to 0.4 fits (0.25 to 0.4 without that arc). From 1.5 to 3.0 calibers at 4.5° that is 0.12 to 0.16
  more relief in K. Kurn's angle and length grow together, so this rests on the fit across angles.

**Payne's arc correlation reads far less relief on long, shallow arcs.** His Fig. 10 (printed pp. 40–41) fairs base
pressure behind circular-arc boattails against base angle β and (d_B/d)², Mach 0.6 to 1.3, through four reports:
RM L56K22's solid flat-base arcs (β 0° to 45°, d_B/d 0 to 0.85, p. 9), Kurn's, and two with open bases; some points
are extrapolated (pp. 10–11). If each arc is tangent to the body, β and d_B/d fix its length, so the shallow ones
are long. Read by pixel off the 300 ppi scan, ±0.005, and about ±0.01 at 5.6°, where the curves bunch:

| arc β, d_B/d, l/d | Mach | C_pb flat | C_pb arc | K | K law | correlation − law |
|--|--:|--:|--:|--:|--:|--:|
| 3°, 0.85, 2.86 | 0.6 / 0.8 | −0.126 / −0.139 | −0.115 / −0.129 | 0.91 / 0.93 | 0.56 | +0.35 / +0.37 |
| 5.6°, 0.70, 3.07 | 0.6 / 0.8 | −0.126 / −0.139 | −0.082 / −0.089 | 0.65 / 0.64 | 0.16 | +0.49 / +0.48 |
| 8°, 0.70, 2.15 | 0.6 / 0.8 | −0.126 / −0.139 | −0.045 / −0.038 | 0.36 / 0.27 | −0.05 | +0.40 / +0.32 |

- These are faired curves, not readings; which arcs fed each curve is not stated. Where they can be checked they
  sit above the measured arcs: K 0.97 against Kurn's 0.70 at 4.4°, 0.08 against −0.14 at 9.6°.
- With β the chord angle (1.5°, 2.8°, 4.0° here) the law gives 0.78, 0.58 and 0.48, within about 0.2 of the curves,
  but misses Kurn's 9.6° and 14.6° arcs by 0.57 and 0.96. Which slope sets the relief is open (**Inference**).

**At Mach 0.9 the two tube-held rigs split about the law.** Silhan and Cubbage's 3° cones read K 0.87 at both 1.43
and 2.86 calibers, 0.21 to 0.31 above the law; Salmi's 5.63° cones fall from 0.00 to −0.32 from 1.27 to 2.95
calibers, 0.35 to 0.49 below it, with a growing nozzle cavity and no wall correction, so neither isolates length.
The free-flight parabolic bodies 3.6 to 7.5 calibers long sit 0.09 to 0.28 above the law at Mach 0.8 to 0.9: past
3 calibers the term over-relieves (**Inference**).

## 4. On the Hermes A-3A

The Hermes's 4.5° is both its base slope and its steepest one, so the readings above change only the exponent. Its
measured power-off base is 0.0127 to 0.0086 on the largest section from Mach 0.65 to 0.79, ±0.006 (the stated
±0.005 and the reading; `hermes-a3a-base-drag.json`): K 0.25 to 0.17 on a flat level of 0.140 and d_B/d 0.6.

| law, flat level 0.140, l/d 2.25 to 3.0 | K | base drag on the largest section | less measured |
|--|--:|--:|--:|
| n 0.38, the law as fitted | 0.33 to 0.40 | 0.0167 to 0.0202 | +0.004 to +0.012 |
| n 0.34, refitted with the five | 0.36 to 0.42 | 0.0182 to 0.0212 | +0.006 to +0.013 |

- Across n 0.3 to 0.4, the range that fits, it reads +0.003 to +0.013. **The Hermes would need n of 0.5 or more**
  (0.5 to 0.65 with the arc in its length, 0.8 to 1.0 without), where the five miss by 0.16 rms or more. Its extra
  relief is likely what the tunnels lack (**Inference**): free flight, its 3.00 in open nozzle exit (a cavity gains
  0.01 to 0.03 in base pressure, [base-cavity-pressure](base-cavity-pressure.md); 0.004 to 0.011 on the largest
  section by the earlier note), or a thinner boundary layer.
- **Its flat level matters as much as the exponent.** The three new rigs' flat bases read −0.107 to −0.135 at
  Mach 0.8, where Compton's reads −0.144 and HPR Sim's C_b 0.203. On −0.120 instead of 0.140, the law gives
  0.0143 to 0.0173, high by +0.002 to +0.009 (**Inference**).

## 5. What the project can use

- **Terms.** The NACA reports [1, 4, 5, 7] are US government works; Payne [3] is approved for public release,
  distribution unlimited (quote values, not figures); Kurn [2] is 1968 Crown copyright, likely lapsed. Cite all,
  cache under `refs/` only. No figure or table is reproduced here.
- **Keep the length term; β as the steepest slope is the better-supported reading, not a settled one.** Below
  Mach 0.8, with K = 1 − 0.098 β (l/d)^0.38, take β as the steepest slope, not the base slope: no change on cones or
  tangent arcs, and a boattail that flattens toward its base, like Lee and Summers', reads K 0.0, not 1.0. Payne's
  correlation (§3) says long, shallow arcs relieve less; a page that ships this should name that gap.
- **Cap l/d at 3.** Past that the flights say the term over-relieves; the Hermes is unchanged (**Inference**).
- **A validation row.** Lee and Summers' boattail and cylinder, Mach 0.6 to 0.9 (Figs. 16 and 19), are a second
  no-sting rig with its own flat base, independent of Compton, and a test of the steepest-slope rule.
- **The Hermes leftover stays open.** No law fitted to tunnel data closes it, and a change aimed at it should name
  the cause (free flight, nozzle cavity, boundary layer) before it moves the row.

## 6. Open questions

- **A 3° to 6° cone, 2 to 3 calibers long, at Mach 0.3 to 0.8, with its own flat base, is still not found.** RM
  L56K22 holds at least a 3° cone at d_B/d 0.70, 2.86 calibers (Payne Fig. 6), and solid-base arcs at 3° to 8° that
  would run 2 to 3 calibers (Payne p. 9), Mach 0.6 to 1.3; NTRS has no record. UNT's search page asks for a robot
  check, not answered, and its catalog record returned "Access Denied" twice in a browser. Payne's Vol. 4, *Data and
  Analysis*, may tabulate it; only Vols. 1 to 3 were found on the Internet Archive.
- Mair (1969, *Aeronautical Quarterly*) is paywalled; ESDU 76033 says conical boattails' base drag depends on β and
  d_B/d only below Mach 0.8, within 0.025 on the largest cross-section [6]; its data sources are not public.
- Why the Silhan and Cubbage 3° cones relieve so little at Mach 0.9 (K 0.87, against Compton's 0.65 to 0.69), and
  whether it holds at Mach 0.6 to 0.8, as Payne's arc curves suggest for arcs.
- How much Kurn's unblanked base hole and thick boundary layer move his K. The three new rigs' flat levels sit 0.01
  to 0.04 above Compton's at Mach 0.8.

## Sources (all read 2026-12-17)

1. Lee and Summers, NACA RM A57I09, 1957. <https://ntrs.nasa.gov/citations/19930089881>
2. Kurn, ARC CP-984 (RAE TR 66298), 1968, Wayback copy of 2007-07-13 (the Cranfield record gave a server error):
   <https://web.archive.org/web/20070713072558/http://naca.central.cranfield.ac.uk/reports/arc/cp/0984.pdf>
3. Payne, Hartley and Taylor, *Afterbody Drag*, Vol. 1, DTNSRDC/ASED-80/10, 1980.
   <https://archive.org/details/DTIC_ADA087514>; Vol. 3 (literature survey) <https://archive.org/details/DTIC_ADA088938>
4. Cubbage, NACA RM L57B21, 1957. <https://ntrs.nasa.gov/citations/19930089627>
5. Salmi, NACA RM E54I13, 1954. <https://ntrs.nasa.gov/citations/19930088483>
6. ESDU 76033, *Subsonic base drag of cylindrical bodies with conical boat-tails*, abstract only.
   <https://www.esdu.com/cgi-bin/ps.pl?t=doc&p=esdu_76033c>
7. Silhan and Cubbage, NACA RM L56K22, 1957: catalog record only. <https://mocat.library.unt.edu/catalog/797-9517>
