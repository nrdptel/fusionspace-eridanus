# How much a boattail relieves its base below Mach 0.9, measured without a rear sting

**In short: every boattailed base measured here, held from upstream or flown free, carries less suction than the law
HPR Sim took in ADR-362, and the boattail's angle sets the size more than its base diameter does.** HPR Sim keeps a
share d_B/d of a flat base's suction. Measured, the share runs from 0.73 behind a 3° cone to below zero (a base
above ambient pressure) behind boattails of 5.6° to 17.5° at the base. On Compton's strut-held cones at Mach 0.3 to
0.6, K = 1 − 0.098 β (l/d)^0.38 with β in degrees fits within 0.04 rms (0.09 at Mach 0.8, 0.14 at 0.9, where they
relieve more); d_B/d alone misses the twelve comparable readings by 0.61 rms. On the Hermes A-3A that law, on a
measured flat-base level, reads high by 0.004 to 0.012 on the largest cross-section, where HPR Sim now reads high by
0.025 to 0.035. More relief moves Juno III and Calisto's getting-started fins further below RASAero II's curves
(Juno III from −10.3% to about −24%); matching either would need more base drag than a flat base, which no reading
here shows. Read 2026-12-17.

**How far to trust it:** every value is read off a scanned plot by pixel, with its reading error. The law rests on
six tunnel cells from one rig (3° to 10°, l/d 1.0 to 1.5); the Hermes's boattail is longer, and Calisto's 18.4° is
past every cone here. The flights scatter about the law by −0.52 to +0.28 in K, and most measured bases hold an open
nozzle, which raises base pressure (0.01 to 0.03 on Compton's recessed and open bases, p. 1). This note is for
[#73](https://github.com/nrdptel/fusionspace-eridanus/issues/73) and the base-behind-a-boattail row of
[accuracy](../accuracy.md); it follows [subsonic-boattail-base-drag](subsonic-boattail-base-drag.md) §3.

## 1. The question, and the law HPR Sim has now

C_pb is the base pressure coefficient, (p_b − p∞)/q∞, on the base area; base drag is −C_pb on the base area and
−C_pb (d_B/d)² on the largest cross-section. K is a boattailed base's C_pb over a flat base's, from the same rig at
the same Mach number: K = 1 is no relief, K = 0 no base drag, and K below 0 a base pushed forward.

HPR Sim's flat base was C_b = 0.12 + 0.13 M² (Niskanen 2009, eq. 3.94) when this note was written; [ADR-491](../decisions/0491-the-flat-base-held-to-its-measurements.md) has since given it another rule below Mach 1.05. Below Mach 0.8, since ADR-362,
a boattail's base keeps K = d_B/d₁ of it (`afterbody.rs:396`), blended toward 1 from 16° to 30° (`afterbody.rs:456`,
`:552`); from 0.8 to 1 it ramps toward the supersonic value. This is Stoney's rule from NASA TR R-100 [1], C_D,b =
C_D,cyl (r_b/R)³ on the largest cross-section (printed p. 11). Stoney rests it on "some published wind-tunnel data
on the base drag of conical afterbodies" and names none; he warns that it "does not account for the possibility of
negative base drags" below Mach 1, citing Katz and Stoney [3]. The boattail's own drag, Niskanen's share of the base
(eq. 3.88), uses the unrelieved C_b (`afterbody.rs:532`), so a change of relief law moves the base term only.

## 2. The readings

Seven reports hold a boattailed base with no rear sting and give its pressure below Mach 0.9. Reading errors are
half the symbol or line width plus the axis calibration, in C_pb.

**Compton, NASA TN D-4821 [2]:** a 6.00 in cone-cylinder nacelle on a swept strut from the tunnel floor (p. 4),
turbulent, δ ≈ 0.1 d (pp. 7–8), Re 8 to 16 million on the length. Fig. 15 (printed pp. 38–39) gives base drag on the
largest section; converted here to C_pb on the base area.

| cone | d_B/d | l/d | Mach 0.3 | 0.4 | 0.6 | 0.8 | 0.9 | ± | K, Mach 0.3–0.6 |
|--|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| flat base | 1.000 | 0 | −0.139 | −0.141 | −0.142 | −0.144 | −0.156 | 0.004 | 1 |
| 3° | 0.895 | 1.0 | −0.102 | −0.103 | −0.105 | −0.102 | −0.107 | 0.005 | 0.73–0.74 |
| 3° | 0.837 | 1.5 | −0.095 | −0.098 | −0.102 | −0.099 | −0.101 | 0.006 | 0.68–0.72 |
| 5° | 0.825 | 1.0 | −0.081 | −0.081 | −0.081 | −0.079 | −0.078 | 0.005 | 0.57–0.58 |
| 5° | 0.739 | 1.5 | −0.066 | −0.065 | −0.063 | −0.061 | −0.056 | 0.008 | 0.44–0.47 |
| 10° | 0.652 | 1.0 | −0.006 | +0.001 | +0.012 | +0.020 | +0.037 | 0.008 | +0.04 to −0.08 |
| 10° | 0.479 | 1.5 | +0.022 | +0.022 | +0.026 | +0.042 | +0.057 | 0.017 | −0.16 to −0.18 |

Compton reads only the top row of orifices: base pressure varies around the base, "thought to be caused by the flow
disturbance of the model support strut" (p. 8). Repeat points sit up to about 0.006 above the faired lines.

**Free flight, Mach 0.8 to 0.9.** Fin-stabilized rocket models from Wallops; flat bases in the same programs read
−0.126 to −0.134. For the parabolic bodies β is the slope at the base (**Inference**, from the printed profiles).

| body | d_B/d | β at base | l/d | Mach | C_pb | ± reading | stated error |
|--|--:|--:|--:|--:|--:|--:|--:|
| Katz and Stoney [3], model 4 | 0.437 | 4.3° | 7.50 | 0.80 / 0.90 | −0.045 / −0.053 | 0.003 | ±0.030 |
| model 2 | 0.437 | 6.0° | 5.35 | 0.9 | +0.003 | 0.006 | ±0.030 |
| model 1 | 0.437 | 8.8° | 3.62 | 0.80 / 0.90 | +0.015 / +0.020 | 0.003 | ±0.030 |
| Stoney [4], sting off | 0.437 | 17.5° | 1.78 | 0.60–0.85 / 0.90 | +0.117 to +0.119 / +0.130 | 0.003 | ±0.013 |
| RM-10, Evans [5] | 0.61 | 4.8° | 4.70 | 0.90 | −0.054 | 0.014 | none given |
| Peck [6], D, edge orifice | 0.66 | 7.8° mean | 1.24 | 0.91 | +0.047 (center +0.075) | 0.003 | one model flown |

- Katz and Stoney summarize their bases as "−0.05 to 0.02 at high-subsonic speeds" (p. 1), and the data "will
  correlate equally well with the boattail angle at the base" (p. 6). Their bases are open rocket nozzles.
- Stoney's body [4] flew first behind a dummy sting, then free; "the sting raised the pressures on the base over the
  entire Mach number range" (p. 7), by 0.05 to 0.09 here. A possible systematic error of up to +0.025 would be added
  to every value (pp. 5–6). The effect of the three fins on its boattail "is not known" (p. 11).
- The RM-10's value starts its base-drag curve in Fig. 13 (p. 120); its geometry, the 4.70-caliber afterbody too, is
  **Inference** from a fineness-15 parabolic arc cut at 81.33% (p. 110). Peck's points start at Mach 0.91.

**Held from upstream on a tube.** Salmi, NACA RM E54I13 [7], jet-off bases at Mach 0.9, δ/d 0.17: behind 5.63° cones
C_pb is +0.000 ± 0.008 at d_B/d 0.75, +0.022 at 0.625, +0.016 to +0.019 at 0.525 and +0.045 at 0.418 (Fig. 8, pp.
19–20); at d_B/d 0.525, 9.55° and 11° cones read +0.096 and +0.118 (±0.007), and his flat base −0.139 to −0.143. His
pressures carry no wall correction, which Fig. 4 (p. 15) sizes at up to 0.056 in afterbody drag on the largest
section at Mach 0.9 and "might be expected to be too large" at a blunt base (p. 6). It likely biases his bases
toward relief (**Inference**). Cubbage, NACA RM L57B21 [8], δ/d 0.20, Fig. 5 (pp. 19, 21), Mach 0.8: −0.064 ± 0.015
behind a 3° cone of d_B/d 0.85, −0.030 behind 5.6° at 0.70, and +0.012 ± 0.02 behind 8° at 0.85 (curve ends overlap;
attribution uncertain). His 16° and d_B/d 0.55 curves and Mach 0.6 were not read.

Not reached: Silhan and Cubbage, NACA RM L56K22 (1957): not on NTRS, and the UNT copy refused access in the browser
and by fetch. No boattailed base below Mach 0.9 in: Hart RM L52E06, RM L50I18, Stoney and Royall RM L56D16, Stoney
and Katz RM L50F06, or USAF DATCOM §4.2.3.1 (Hoerner's equation, no data chart). Mair (1969) is paywalled.

## 3. What law fits

Twelve readings carry both a K and the shape: Compton's six (Mach 0.3–0.6) and six in free flight (Mach 0.8–0.9).
Salmi's and Cubbage's are left out of the fits for the wall bias and the overlapping curve ends.

| law for K | rms on Compton's six | free flight, measured less law |
|--|--:|--|
| d_B/d (Stoney; ADR-362) | 0.42 | −0.06 to −1.33; 0.61 rms over all twelve |
| 1 − β/9.45° (β alone) | 0.068 | −0.04 to −0.53, every one below the law |
| 1 − 0.098 β (l/d)^0.38 (β and length) | 0.040 | −0.52 to +0.28 |

(**Inference**: least-squares fits to the K of each reading above.)

- **d_B/d alone fails.** It gives less relief than all twelve readings. At a fixed 5.63°, Salmi's base moves only
  from +0.000 to +0.045 as d_B/d falls from 0.75 to 0.418; at a fixed d_B/d, the angle moves C_pb by 0.10 to 0.18.
- **The angle carries it, and length adds.** At a fixed angle Compton's longer cone relieves more, by 0.02 to 0.05
  in K at 3° and 0.10 to 0.20 at 5° and 10°. The two-term law catches that; it is a fit to one rig's six cells.
- **Free flight relieves more than the angle law** (every flight point below it); about the two-term law it scatters
  both ways. Part of it is Mach number: Compton's own K falls by 0.04 to 0.28 from Mach 0.3–0.6 to 0.9. Open nozzles
  add an unknown part.
- **Mach number.** Behind 3° and 5° cones K holds within 0.05 from Mach 0.3 to 0.8; behind 10°, base pressure rises
  with Mach. Compton's flat base goes from −0.139 to −0.144 between Mach 0.3 and 0.8, where C_b grows from 0.132 to
  0.203. The full-scale flat base of [subsonic-base-drag-low-mach](subsonic-base-drag-low-mach.md) reads 0.153 to
  0.172 over that range, so the flat level itself depends on the rig.

## 4. On the Hermes A-3A

The model is 8.0 in across with a 4.8 in base (d_B/d 0.6): a circular arc over 6.0 in, then a 4.5° frustum of 17.98
in (`hermes-a3a-base-drag.json`). HPR Sim draws it as a straight cone from 8 in, 5.09°. Its measured power-off base,
0.0127 to 0.0086 on the largest section from Mach 0.65 to 0.79 (±0.006), is C_pb −0.035 to −0.024 on the base: K
0.17 to 0.25 against Compton's flat base, 0.12 to 0.20 against C_b. It falls with Mach number; every law here rises
or holds level.

| law, on the largest section | Mach 0.65 to 0.79 | less measured |
|--|--:|--:|
| HPR Sim now: K = d_B/d on C_b | 0.0378 to 0.0434 | +0.025 to +0.035 |
| Hoerner's eq. 35 (forebody friction) | 0.0247 to 0.0249 | +0.012 to +0.016 |
| β alone, on a flat level of 0.140 | 0.023 to 0.026 | +0.011 to +0.018 |
| β and length, K 0.32–0.40, on C_b | 0.020 to 0.029 | +0.008 to +0.020 |
| β and length, on a flat level of 0.140 | 0.016 to 0.020 | +0.004 to +0.012 |

(**Inference**: the ranges span the 4.5° frustum, l/d 2.25 alone or 3.0 with the arc, and the 5.09° drawn cone.)
About half of what is left on C_b is the flat level: C_b's 0.13 M² rise has no counterpart in a measured flat base
here. The Hermes's length is past Compton's 1.5 calibers, so the length term is extrapolated. Its base holds a 3.00
in open nozzle exit; on 3° to 10° boattails a cavity gains 0.01 to 0.03 in base pressure
([base-cavity-pressure](base-cavity-pressure.md)), 0.004 to 0.011 on the largest section, the leftover's size
(**Inference**).

## 5. On the two RASAero cases at Mach 0.3

A change of 1 in C_pb moves the total by −0.667 on Juno III and −0.469 on Calisto's getting-started fins (base area
over reference area); HPR Sim now reads −10.3% and −11.5% against the curves (`rocketpy-drag-curves.json`).

| | Juno III | Calisto, getting-started fins |
|--|--:|--:|
| boattail: half-angle, d_B/d, l/d | 10.0°, 0.82, 0.52 | 18.4°, 0.69, 0.47 |
| K = 1, no relief | −6.0% | −7.3% |
| K as coded since ADR-362 | −10.3% (0.82) | −11.5% (0.74, the 16° blend) |
| Hoerner's eq. 35 | about −21% | about −19% |
| β and length law | about −24% (K 0.24) | past the data |
| no base drag, K = 0 | −29.4% | −23.5% |
| K that matches the curve | 1.26 | 1.45 |

(**Inference**: hand computations from the coded terms; they reproduce ADR-362's before and after figures to 0.1%.)

- **Measured, Juno III's base sits near zero.** The nearest measured shape is Cubbage's 8° cone at d_B/d 0.85, l/d
  0.53: +0.012 ± 0.02 at Mach 0.8, K about −0.08. Compton's 10° cone at l/d 1.0 gives K +0.04 to −0.08.
- **Calisto's 18.4° is past every cone here:** Compton stops at 10°, Salmi at 11°, and Cubbage's 16° was not read.
- **The getting-started gap is the fins.** Its base and boattail are Calisto's, which reads +0.2% on the same curve;
  any base law moves both alike, so no base law closes the 11.7-point gap between them.
- So both cases move further low under any law fitted to these readings. They compare two codes; matching them needs
  K above 1, more base drag than a flat base, and no reading here supports that.

## 6. What the project can use, and what this suggests

Sources 1 to 8 and DATCOM are US-government works (NTRS: public use permitted), free to cite and cache; Hoerner's
book is cited only.

1. **An angle-and-length relief law below Mach 0.8,** K = 1 − 0.098 β (l/d)^0.38 from 3° to 10° and l/d 1.0 to 1.5,
   cited to Compton [2], in place of K = d_B/d₁. With a measured flat level it brings the Hermes from +0.025 to
   +0.035 to +0.004 to +0.012. Test it against the free-flight points as a second, independent set.
2. **The flat level with it.** The law is a ratio to the same rig's flat base. On C_b it keeps up to 0.009 of the
   Hermes's leftover; [cylinder-base-drag](cylinder-base-drag.md) already finds C_b high above Mach 0.7.
3. **Paired with #73.** Part of a base's thrust is paid for on the boattail's surface, and Niskanen's boattail share
   uses the unrelieved C_b. Check a relief law and #73's boattail drag together against a measured total afterbody
   drag (Cubbage's Fig. 7; Compton's base plus surface).
4. **The RASAero cases' direction, written down first.** A measured law takes Juno III to about −24%; Cubbage's 8°
   cone is the measured counterpart to cite where that comparison is explained.

## Open questions

- Below Mach 0.8 the bases rest on Compton's one rig, δ ≈ 0.1 d. Whether the flights' extra relief is Mach number,
  open nozzles or their thinner boundary layers is not split.
- Cones longer than 1.5 calibers (the Hermes) or steeper than 11° (Calisto) are not measured here. The lead is RM
  L56K22; Cubbage's 16°, d_B/d 0.55 and Mach 0.6 curves and Mair (1969) were not read.
- Salmi's wall correction is bounded in sign only; the flown bodies' fins and each nozzle's cavity are unsized.
- Whether RASAero II relieves a boattailed base at all is not known.

## Sources (all read 2026-12-17)

1. Stoney, NASA TR R-100, 1961 (printed pp. 10–11). <https://ntrs.nasa.gov/citations/19630004995>
2. Compton, NASA TN D-4821, 1968. <https://ntrs.nasa.gov/citations/19680027582>
3. Katz and Stoney, NACA RM L51F29, 1951. <https://ntrs.nasa.gov/citations/19930086750>
4. Stoney, NACA RM L51L03, 1952. <https://ntrs.nasa.gov/citations/19930087950>
5. Evans, NACA TR 1160, 1954 (the RM-10). <https://ntrs.nasa.gov/citations/19930092188>
6. Peck, NACA TN 3372, 1955. <https://ntrs.nasa.gov/citations/19930084618>
7. Salmi, NACA RM E54I13, 1954. <https://ntrs.nasa.gov/citations/19930088483>
8. Cubbage, NACA RM L57B21, 1957. <https://ntrs.nasa.gov/citations/19930089627>
9. Hoerner, *Fluid-Dynamic Drag*, 1965, pp. 3-19 to 3-20; USAF DATCOM, 1978, §4.2.3.1.
