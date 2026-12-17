# Base plus boattail drag of 3° to 16° cones below Mach 0.9, held without a rear sting

**In short: on the one rig that measures both parts on solid bases, a relieved base pays back 24% to 45% of its saved
drag on the boattail's surface at Mach 0.6 to 0.8, so the total falls to 25% to 69% of the flat base's; it does not stay
near it.** Compton's strut-held cones (NASA TN D-4821 [1]; 3° to 10°, l/d 1.0 and 1.5) carry 0.014 to 0.069 of surface
pressure drag on the largest cross-section at Mach 0.6 to 0.8 (0.111 at 0.9), where Niskanen's share gives 0 to 0.010.
HPR Sim's totals still land within −0.009 to +0.022 at Mach 0.6 (rms 0.011), as its base reads high by 0.024 to 0.051
and its surface low by 0.014 to 0.047. The angle-and-length relief law alone, with Niskanen's share, reads all of
Compton's totals low by 0.016 to 0.054 (rms 0.031 to 0.035). The same law with Payne's published surface chart [3] reads
them within −0.005 to −0.014 (rms 0.010); on Cubbage's open-nozzle bases [2] it reads high, by +0.005 to +0.027. Two
free-flight totals lean the same way, but their error is too large to decide (§2). Read 2026-12-17.

**How far to trust it:** every value is read by pixel off a scanned plot, with its reading error (§2). Compton is the
only rig here with a solid base and both parts measured; Cubbage's bases are annuli around an open nozzle, so his totals
are put on a solid base by an assumption (**Inference**, §2). The relief law was fitted to Compton's own bases
([boattail-base-relief-law](boattail-base-relief-law.md)) and Payne's surface chart to Cubbage's, so on each rig only
the other half is tested independently. This note is for [#73](https://github.com/nrdptel/fusionspace-eridanus/issues/73)
(Niskanen's subsonic boattail rule) and the boattail row of [accuracy](../accuracy.md).

## 1. The question, and what HPR Sim does now

Coefficients are on the largest cross-section unless named otherwise; C_pb is the base pressure coefficient on the base
area, a = (d_B/d)², and K a boattailed base's C_pb over a flat base's from the same rig. HPR Sim's flat base is C_b =
0.12 + 0.13 M² (`drag.rs:238`). Up to Mach 0.8 a boattail's base keeps K = d_B/d₁ of it (`afterbody.rs:396`;
[ADR-362](../decisions/0362-base-drag-behind-a-boattail-below-mach-0-8-held-to-the-hermes-a-3a.md), the relief held to
the Hermes A-3A), and its surface carries Niskanen's share f C_b (1 − a), with f = (3 − γ)/2 for γ = l/(d₁ − d₂) from 1
to 3 and 0 from 3 (`drag.rs:274`, `afterbody.rs:522`). From 0.8 to 1 both ramp toward the supersonic values, so Mach 0.9
is not compared here. The parent's relief law is K = 1 − 0.098 β (l/d)^0.38, β in degrees
([boattail-base-relief-law](boattail-base-relief-law.md) §3).

## 2. The tests that give both parts

Four no-sting reports were read for totals. Reading error is half the symbol or line plus the axis calibration.

| report | held by | bases | δ/d | Mach | parts given |
|--|--|--|--:|--|--|
| Compton TN D-4821 [1] | swept strut, floor | flat, solid | 0.10 | 0.3 to 1.3 | base (Fig. 15); sum (Fig. 17) |
| Cubbage RM L57B21 [2] | tube, upstream | annulus, open nozzle | 0.20 | 0.6 to 1.28 | surface, base, sum (Figs. 7, 9) |
| Salmi RM E54I13 [5] | tube, upstream | annulus, open nozzle | 0.17 | 0.8, 0.9 | sum, wall-corrected (Fig. 6) |
| Stoney RM L53I01 [4] | free flight, fins | flat, solid | none given | 0.8 to 1.3 | whole-model drag (Figs. 3, 4) |

**Compton [1].** Fig. 17 (printed pp. 41 to 43) integrates the top row of orifices on boattail and base, friction left
out (p. 6); the surface is Fig. 17 less the parent note's Fig. 15 base. The flat-base line was read between its two
circles (up and down in Mach number), ±0.004. As a check, the cylinder's Fig. 17 reads 0.141, 0.144 and 0.152 against
Fig. 15's 0.142, 0.144 and 0.156, as it should: a cylinder's wall carries no axial pressure. Mach 0.6 / 0.8 / 0.9:

| cone | d_B/d | l/d | base | surface (±0.006) | total (±0.004) | surface over base saved |
|--|--:|--:|--|--|--|--|
| 3° | 0.895 | 1.0 | 0.084 / 0.082 / 0.086 | 0.014 / 0.015 / 0.016 | 0.098 / 0.097 / 0.102 | 0.24 / 0.24 / 0.23 |
| 3° | 0.837 | 1.5 | 0.072 / 0.069 / 0.071 | 0.017 / 0.019 / 0.021 | 0.089 / 0.088 / 0.092 | 0.24 / 0.25 / 0.25 |
| 5° | 0.825 | 1.0 | 0.055 / 0.054 / 0.053 | 0.029 / 0.029 / 0.034 | 0.084 / 0.083 / 0.087 | 0.33 / 0.32 / 0.33 |
| 5° | 0.739 | 1.5 | 0.034 / 0.033 / 0.031 | 0.030 / 0.031 / 0.038 | 0.064 / 0.064 / 0.069 | 0.28 / 0.28 / 0.30 |
| 10° | 0.652 | 1.0 | −0.005 / −0.009 / −0.016 | 0.053 / 0.069 / 0.111 | 0.048 / 0.060 / 0.095 | 0.36 / 0.45 / 0.65 |
| 10° | 0.479 | 1.5 | −0.006 / −0.010 / −0.013 | 0.041 / 0.057 / 0.106 | 0.035 / 0.047 / 0.093 | 0.28 / 0.37 / 0.63 |

(**Inference**: surface is total less base; the last column is surface over flat base less boattailed base.) Compton
finds recessing the base leaves the boattail's pressures alone (p. 12). Fig. 19's balance totals add friction and the
pressures round the body, and read higher with the same trends (p. 10); they were not read.

**Cubbage [2].** Jet-off ("no jet flow") symbols of Fig. 9 (printed pp. 51 to 53), Mach 0.6 and 0.9, read here
±0.006; the surface rows of 5.6° to 16° at d_B/d 0.70 and 0.55 are the fixture's Fig. 7 and 8 readings
(`measured-boattails.json`). Base drag counts "the area of the base annulus only" (p. 5); the nozzle d_j/d_B = 0.65
leaves 0.578 of the base as annulus. Mach 0.6:

| cone | d_B/d | l/d | surface | annulus sum | C_pb | solid-base total |
|--|--:|--:|--:|--:|--:|--:|
| 3° | 0.85 | 1.43 | 0.017 | 0.042 | −0.060 | 0.060 |
| 5.6° | 0.85 | 0.76 | 0.028 | 0.036 | −0.019 | 0.042 |
| 8° | 0.85 | 0.53 | 0.035 | 0.040 | −0.012 | 0.044 |
| 16° | 0.85 | 0.26 | 0.060 | 0.049 | +0.026 | 0.041 |
| 5.6° | 0.70 | 1.53 | 0.024 | 0.035 | −0.039 | 0.043 |
| 8° | 0.70 | 1.07 | 0.031 | 0.031 | 0.000 | 0.031 |
| 16° | 0.70 | 0.52 | 0.065 | 0.049 | +0.057 | 0.037 |
| 16° | 0.55 | 0.78 | 0.052 | 0.031 | +0.120 | 0.016 |

(**Inference**: C_pb and the solid-base total assume the open nozzle holds the annulus's pressure; the total is
surface plus annulus base over 0.578.) At Mach 0.9 the 3° to 8° sums read 0.030 to 0.046 (at 8° and d_B/d 0.85 the
jet-off symbol is ambiguous, 0.028 or 0.062); the 16° sums read 0.120 to 0.144, 0.089 to 0.095 above Mach 0.6.
Cubbage says the 5.6° boattail's extra surface drag and its lower base "very little" change the sum at d_B/d 0.85
(p. 7). The rig's flat level is taken as RM L56K22's cylinder, 0.131 at Mach 0.6, through Payne's Fig. 13
(**Inference**: Cubbage calls the two studies concurrent, p. 2).

**Salmi [5].** Fig. 6 (printed p. 17) gives afterbody pressure drag with the base pressure "assumed to apply over the
entire base" and a wall correction for the full pressure rise (p. 6), which he warns "might be expected to be too
large" at a blunt base. Read ±0.003 at Mach 0.8: behind 5.63° cones 0.064, 0.042, 0.046 and 0.033 at d_B/d 0.75,
0.625, 0.525 and 0.418; at d_B/d 0.525, 0.002 behind 9.55° and 0.006 behind 11°; the flat base 0.171.

**Stoney, free flight [4].** Finned models with a fineness-7.13 nose and an afterbody 1.78 calibers long, Re 6 to 8.5
million on length (p. 5); C_D ±0.008 plus ±0.005 from temperature per model (p. 4). At Mach 0.85, read ±0.003, whole
models drag 0.250 with a cylinder (Fig. 3, printed p. 16), 0.170 with a 4.8° cone of d_B/d 0.70 and 0.137 with a 9.0°
cone of 0.438 (Fig. 4, p. 18). With a flat base of 0.130 in flight (Peck [8], Fig. 12, p. 18, about 0.12 to 0.14 there)
and the cones' smaller wetted area worth 0.003 and 0.006 of friction at C_f 0.003, their base plus surface is 0.053 and
0.023 (**Inference**), ±0.02 or more: cylinder and cones flew in different firing groups (p. 4), so their errors add,
and Peck's identical models differ by up to 0.06 below Mach 1 ([8] p. 3). The fins end on the afterbody (87% station, p.
3); Stoney's appendix (pp. 11 to 12) finds linear theory predicts "a rather startlingly large negative interference" on
these afterbodies, a test left it open, and the 9.0° cone's drag "may be more suspect and more a function of the fins".

## 3. The rules against the totals

Four ways to price a boattailed afterbody, each scaled by the rig's own flat base except the first:

- **HPR Sim as coded:** K = d_B/d₁ and Niskanen's share, both on C_b; a second row puts them on the rig's flat base.
- **Relief alone:** the parent's law for K, Niskanen's share left as it is.
- **Relief and Payne:** the same law, and the surface from Payne, Hartley and Taylor's Fig. 3 [3] (printed pp. 17 to
  18), a chart of C_Dβ in β (2° to 16°) and a at Mach 0.6, 0.8 and 0.9, read by pixel, ±0.002, and interpolated in β.
  Payne built it from Cubbage's jet-off data and RM L56K22's, whose bases he calls both "open" and "a solid flat base
  and no nozzle provisions" (pp. 6 to 7).
- **Payne whole:** his Fig. 5 base chart (printed pp. 24 to 25), with Fig. 3. It rests on Cubbage and on Compton's open
  bases, which carry about 0.01 less base drag than flat ones (pp. 7 to 8), part of why it reads Compton low.

Model less measured, on the largest cross-section (**Inference**: `compare.py` and `salmi.py` in §6's folder):

| rule | Compton 0.6 | rms | Compton 0.8 | rms | Cubbage 0.6 | rms |
|--|--|--:|--|--:|--|--:|
| HPR Sim as coded | −0.009 to +0.022 | 0.011 | −0.015 to +0.049 | 0.029 | +0.014 to +0.091 | 0.062 |
| HPR Sim, rig's flat level | −0.013 to +0.004 | 0.007 | −0.024 to +0.006 | 0.012 | +0.002 to +0.064 | 0.042 |
| relief alone | −0.042 to −0.018 | 0.031 | −0.054 to −0.016 | 0.035 | −0.020 to +0.025 | 0.015 |
| relief and Payne | −0.014 to −0.005 | 0.010 | −0.013 to −0.005 | 0.010 | +0.005 to +0.027 | 0.018 |
| Payne whole | −0.030 to −0.014 | 0.020 | −0.029 to −0.014 | 0.022 | −0.007 to +0.013 | 0.008 |

Six cones on Compton's rig, eight on Cubbage's. In flight at Mach 0.85 (the 4.8° and 9.0° cones), HPR Sim's Mach 0.8
values read +0.017 and −0.006, relief alone −0.027 and −0.025, relief and Payne −0.006 and +0.011 (**Inference**):
within ±0.02 or more, and with the fins' share unsized, the flights lean toward the pair but don't decide. On
Salmi's six at Mach 0.8, HPR Sim as coded reads −0.018 to +0.055 (−0.021 to +0.045 on his flat level, 0.171), and
relief and Payne, on his flat level, −0.012 to +0.037 (**Inference**).

- **HPR Sim's totals are right for the wrong reasons on Compton at Mach 0.6.** By part, its base reads high by
  +0.024 to +0.051 and its surface low by −0.014 to −0.047; the two cancel to within 0.022. At Mach 0.8 C_b's 0.203
  against Compton's measured 0.144 matters most: on his flat level the mean moves from +0.020 to −0.007. On
  Cubbage it reads high at every row.
- **Relief alone makes Compton's totals worse:** low at every row, rms 0.031 to 0.035, about three times HPR Sim's at
  Mach 0.6. It fits Cubbage (rms 0.015) only because his open-nozzle bases relieve more than Compton's law: K 0.46
  against 0.66 behind his 3° cone, 0.15 against 0.51 behind 5.6° at d_B/d 0.85 (**Inference**).
- **Relief and Payne gets each part about right on Compton.** Payne's surface alone reads Compton's low by 0.005 to
  0.012 at Mach 0.6 and 0.005 to 0.021 at 0.8; Payne notes other sources read higher than his two (p. 7), and
  [steep-boattail-transonic-drag](steep-boattail-transonic-drag.md) finds 21% to 39% more in Compton and Runckel's
  thinner boundary layer. At Mach 0.9 the pair reads −0.006 to −0.025 (rms 0.013); the 10° cones' surface drag
  grows 1.6 to 1.9 times from 0.8 to 0.9 and the chart follows about two thirds of the rise (**Inference**).
- **Salmi's 9.55° and 11° cones defeat every rule:** totals of 0.002 and 0.006, where HPR Sim and the pair read 0.029
  to 0.055 more. His wall correction does not depend on the cone (Fig. 4, p. 15), but he warns it may be too large
  where the flow separates at a blunt base (p. 6), likeliest behind these cones (**Inference**): a sign, not a number.

## 4. Do base and surface trade off?

Partly. Moving from a flat base to a boattail saves base drag, and the surface takes back about a quarter to a third of
it below Mach 0.8 (**Inference**, from §2: 0.24 to 0.36 at Mach 0.6, 0.24 to 0.45 at 0.8), rising to two thirds behind
10° at Mach 0.9. So the total falls with angle and length: at Mach 0.6 from 0.141 on the cylinder to 0.098 behind 3° and
0.035 behind 10° at 1.5 calibers. On Cubbage's rig the totals are 0.016 to 0.060 against a flat 0.131 (12% to 46%); in
flight, 0.023 and 0.053 (±0.02 or more) against 0.130. Payne reports McDonald and Hughes' finding of a nearly linear tie
between base pressure and boattail drag ([3] p. 3); the near-constant ratio at 3° to 5° fits it. The surface depends
mostly on angle: at Mach 0.6, 0.014 to 0.017 at 3°, 0.029 to 0.030 at 5°, 0.041 to 0.053 at 10° on Compton's rig, and
0.017, 0.024 to 0.028, 0.031 to 0.035 and 0.052 to 0.065 at 3°, 5.6°, 8° and 16° on Cubbage's. Niskanen's share instead
ties it to γ and gives every cone of γ ≥ 3 none (**Inference**: all of Compton's 3° and 5° cones, γ 5.7 to 9.5).

## 5. What this suggests for #73

1. **Change the surface rule with the relief, never the relief alone.** Relief alone reads Compton's totals low by 0.016
   to 0.054 and both flights low (§3): drag low, apogee high. On Juno III at Mach 0.3 (10°, d_B/d 0.82) it moves the
   RASAero comparison from −10.3% to about −24% (parent §5); with Payne's surface, to about −14% (**Inference**: of the
   0.052 the base loses, on the boattail's fore area, the surface adds back 0.037).
2. **A cited surface rule below Mach 0.8:** Payne's Fig. 3, read into a table at Mach 0.6 and 0.8, 2° to 16°, over the
   a its curves cover (at 0.6 the 4° curve starts near a = 0.3, the 2° near 0.5), held below 0.6 (Compton's 10° surfaces
   at Mach 0.4, 0.049 and 0.037, are within 0.004 of their 0.6 values; **Inference**). It reads Compton's surfaces low
   by about 0.007 at Mach 0.6 and 0.011 at 0.8, in a 0.1 d boundary layer; say so on the page rather than scale it.
3. **Pin it to totals, not parts.** Compton's six cones at Mach 0.6 and 0.8 (base, surface and sum, §2) are a no-sting
   validation row with a solid base; the fixture's boattail rows hold surfaces only. A test should pin that the pair
   stays within ±0.02 of each total (its worst is −0.014, or −0.015 on a second reading) and that relief alone fails it.
4. **The flat level still matters.** On C_b instead of the rig's flat base the pair reads 0.03 higher behind Compton's
   3° cone at Mach 0.8 (**Inference**: K a (0.203 − 0.144)); [cylinder-base-drag](cylinder-base-drag.md) is the place.
5. **Outside the chart:** past 16° (Calisto's 18.4°) or Mach 0.8 keep the present path; Payne's 0.9 chart could feed the
   ramp (§3).

## 6. What the project can use

NACA and NASA reports [1, 2, 4, 5, 8] are US government works: cache under `refs/` and cite. Payne [3] is approved for
public release, distribution unlimited: restate values read off its charts with their error, and reproduce no chart.
Niskanen's thesis [6] is cited for two equations only. The readings and scripts sit in gitignored `refs/`.

## Open questions

- RM L56K22 [7], the cones behind Payne's chart: on 2026-12-17 UNT's record showed a browser a robot check and refused a
  fetch; NTRS and the Internet Archive have no copy. Payne's Vol. 4 (data), Compton's Fig. 19 balance totals and
  McDonald and Hughes (J. Aircraft, 1965) were not read.
- Why Compton's surfaces sit above Payne's: boundary layer (0.10 against 0.20), nozzle cavity or strut. Cubbage cites
  work where δ/d from 0.05 to 0.184 did not matter much ([2] p. 6); the steep-boattail note sees 21% to 39%. Unbounded.
- Cubbage's solid-base totals rest on the cavity holding the annulus's pressure; Compton finds recessing a base raises
  its pressure 0.01 to 0.03 ([1] p. 1), so his solid totals may read low by about that times a.
- Salmi's 9.55° and 11° near-zero totals: wall correction or real. No rig here gives 12° to 16° with a solid base.

## Sources (all read 2026-12-17)

1. Compton, NASA TN D-4821, 1968. <https://ntrs.nasa.gov/citations/19680027582>
2. Cubbage, NACA RM L57B21, 1957. <https://ntrs.nasa.gov/citations/19930089627>
3. Payne, Hartley and Taylor, *Afterbody Drag*, Vol. 1, DTNSRDC/ASED-80/10, 1980.
   <https://archive.org/details/DTIC_ADA087514>
4. Stoney, NACA RM L53I01, 1953. <https://ntrs.nasa.gov/citations/19930087913>
5. Salmi, NACA RM E54I13, 1954. <https://ntrs.nasa.gov/citations/19930088483>
6. Niskanen, OpenRocket MSc thesis, 2009, eq. 3.88 and 3.94. <https://openrocket.sourceforge.net/thesis.pdf>
7. Silhan and Cubbage, NACA RM L56K22, 1957: catalog record only. <https://mocat.library.unt.edu/catalog/797-9517>
8. Peck, NACA TN 3372, 1955. <https://ntrs.nasa.gov/citations/19930084618>
