# Measured supersonic bodies with a steep sharp tip

This note asks which wind-tunnel reports measure the normal-force slope and center of pressure of a body with a sharp
tip of 20° to 45° ahead of a cylinder at Mach 1.5 to 3.5, and whether they bear out TN 3527's carry-over behind a
steep cone and the sec² center-of-pressure shift. The fixes for
[#121](https://github.com/nrdptel/fusionspace-eridanus/issues/121) (the march behind a tip past 30°) and
[#2084](https://github.com/nrdptel/fusionspace-eridanus/issues/2084) (the axial pressure's couple) rest on that march,
among [M1.14d](../ROADMAP.md)'s first items. It follows [the steep cone note](steep-cone-normal-force.md), which
settled the cone alone and found no such body. Read 2026-12-17; **Inference** marks this note's own arithmetic and
chart readings. Slopes are per radian on the cylinder's cross-section; centers of pressure (c.p.) are in calibers, +
behind the shoulder unless a row says otherwise. "The march" is TN 3527's method with Stone's exact slope at the tip,
in two adaptations of the earlier note's script (four-digit agreement on one body); HPR Sim itself was not run.

**In short: four test sets were found, all at Mach 1.4 to 2.9, none with a 35° to 45° tip inside its sonic angle.
They show the march's carry-over wrong in shape below Mach 3, behind slender tips too, by more than the sec² shift,
so no data can test #2084 on a body yet.**

- **Short cylinders read low, more so as the tip steepens (§2):** on 2.5 calibers at Mach 1.96 the slope beats the
  march by 4.5%, 12.7% and 37% at 10°, 20° and 33°; on 1 caliber at 2.18, by 3.8%, 8.0% and 17% at 15° to 30°.
- **Long cylinders read high, the c.p. aft (§3).** On 4 to 5.1 calibers the slope runs from 16% above to 15% below
  the march's, and the measured c.p. sits 0.16 to 0.56 calibers ahead of the march's. Lengthening the cylinder lowers
  the measured slope (by 0.08 to 0.50) and raises the march's (by 0.19 to 0.37).
- **The cone's share holds (§4):** 43% to 63% of the body's slope, measured or inferred, against the march's 50% to
  62% on like bodies. The cylinder's lift sits nearer the shoulder than the march puts it.
- **The sec² shift is not resolvable (§5):** 0.03 to 0.13 calibers aft on these bodies, against the march's own miss
  of −0.56 to +0.28 and Huntley's stated c.p. error, ±0.15 at 2° to 3° of incidence.
- **Past the sonic angle (§6),** CR-413's 33° and 40° bodies read 2.26 to 2.78 per radian, 13% to 39% above
  slender-body theory's 2.

**How sure:** moderate that these are the open archives' steep-tip bodies with force data (CR-737 and Muraca's
sources were not read); moderate on the slopes (CR-413's are chart readings, no stated test error); low on shares.

## 1. The bodies found

| Source | Mach | Tips; cylinder | Method; stated error |
|---|---|---|---|
| NASA CR-413 [1] | 1.46, 1.96 | sharp 10°, 20°, 33°, 40°; 2.5 and 5.0 cal | balance, ±4° fits; none |
| ARC CP 507 [2] | 1.42, 2.00 | 10°, 20°, tip radius 0.2 or 0.5 R; 5.1 cal | balance; C_N ±0.004 |
| Redstone 6R3P [3] | 2.18 | sharp 15°, 22.5°, 30°; 1, 2 or 4 cal, a flare | balance, cubic fits; none |
| TN D-3755 [4], D-3408 [5] | 1.60 to 2.86 | sharp 15.3°, 22.5°, 30°; 4.85 cal, a flare | C_N ±0.020; pressures |

- **CR-413** (Hamner and Leff; MSFC 14-in tunnel) is a correlation report whose force points (Figs. 7, 8, pp. 62
  to 72) come from Lockheed memos not on NTRS; 5.3 to 6.8 × 10⁶ per foot, no trip (p. 8). Its c.p. is L₁ −
  C_Mα/C_Nα, L₁ = 0.5/tan δ, read to about ±0.03 per radian (**Inference**; a re-reading reset Mach 1.5's zero).
- **Huntley** (RAE Bedford 3-ft tunnel) tabulates runs and zero-incidence values (Tables 3, 4; p. 6): 0.43 × 10⁶
  on the diameter, transition fixed (p. 4); c.p. ±0.15 calibers at 2° to 3°, better at 0° (p. 5); tip radius
  immaterial (p. 7). **Redstone** (JPL 12-in tunnel) used 1.20- and 0.70-in models (p. 9), so its length pairs
  change scale too; a 5° flare 1.5 calibers long carries 17% to 35% of the slope (**Inference**). **TN D-3755**'s
  flare dominates the body; TN D-3408's orifices give the cone and 4.37 calibers of upper stage apart (pp. 3, 4).
- **Searched, nothing in range:** Jorgensen's TN D-6996 and TR R-474 (only 9.46° cones), NACA RM A52E22, TN 3527,
  RM E53L29b, TM X-653, RM L53H21, ARC CP 1016 (7° and 14° cones) and NAVWEPS 1488's compiled cone-cylinders.

## 2. Short cylinders: the march reads low

Measured minus march (**Inference**; CR-413 Figs. 7(h), 7(i), 8(h), 8(i); Redstone Tables 2 and 7, pp. 22, 27):

| Body | Mach | Measured slope | March | Slope gap | Measured c.p. | C.p. gap |
|---|---|---|---|---|---|---|
| CR-413, 10°, 2.5 cal | 1.96 | 2.984 | 2.856 | +4.5% | −0.24 | +0.03 |
| CR-413, 20°, 2.5 cal | 1.96 | 3.304 | 2.932 | +12.7% | +0.28 | +0.12 |
| CR-413, 33°, 2.5 cal | 1.96 | 3.016 | 2.197 | +37.3% | +0.54 | +0.28 |
| CR-413, 20°, 2.5 cal | 1.46 | 2.896 | 2.519 | +15.0% | +0.12 | +0.07 |
| Redstone 1111, 15°, 1 cal, flare | 2.18 | 3.718 | 3.581 | +3.8% | +0.42 | +0.07 |
| Redstone 2111, 22.5°, 1 cal, flare | 2.18 | 3.782 | 3.503 | +8.0% | +0.64 | +0.13 |
| Redstone 3111, 30°, 1 cal, flare | 2.18 | 3.701 | 3.160 | +17.1% | +0.71 | +0.13 |

- The gap grows with the tip's angle in both sets and the measured c.p. sits behind the march's: the cylinder just
  behind a steep cone carries more than the march gives. Redstone's flares take a compression turn TN 3527 does not
  cover, so its rows carry that doubt too (**Inference**).
- Muraca's compiled cylinder loadings (NASA TN D-3283 [6], pp. 8, 9) agree: above Mach 1.5 the loading at the shoulder
  "increases as cone semivertex angle increases", and so does the cylinder's share. The march's shoulder loading falls
  past 27°: 0.881 at 27° and 0.683 at 35° per radian per caliber at Mach 2.3 (**Inference**).
- At 33° and Mach 1.96, 2.9° inside the sonic angle, the cone alone (CR-413's flag, 1.288) is within 2.2% of Stone's
  1.317, so the 37% is on the cylinder: 1.73 per radian against the march's 0.88 (**Inference**).

## 3. Long cylinders: the march reads high, its c.p. aft

| Body | Mach | Measured slope | March | Slope gap | Measured c.p. | C.p. gap |
|---|---|---|---|---|---|---|
| Huntley C, 20°, 5.1 cal | 1.42 | 2.527 | 2.564 | −1.4% | −0.22 | −0.46 |
| Huntley C, 20°, 5.1 cal | 2.00 | 2.968 | 3.248 | −8.6% | +0.07 | −0.42 |
| Huntley A, 10°, 5.1 cal | 2.00 | 2.624 | 3.086 | −15.0% | −0.55 | −0.56 |
| CR-413, 10°, 5.0 cal | 1.96 | 2.902 | 3.069 | −5.4% | −0.35 | −0.34 |
| CR-413, 20°, 5.0 cal | 1.96 | 3.177 | 3.229 | −1.6% | +0.12 | −0.35 |
| CR-413, 33°, 5.0 cal | 1.96 | 2.877 | 2.474 | +16.3% | +0.40 | −0.22 |
| CR-413, 20°, 5.0 cal | 1.46 | 2.726 | 2.708 | +0.7% | −0.02 | −0.31 |
| Redstone 3311, 30°, 4 cal, flare | 2.18 | 3.403 | 3.525 | −3.4% | +0.96 | −0.44 |

(**Inference**, from Huntley's p. 6 table, CR-413's charts and Redstone's tables.) Huntley's nose D (tip 0.5 R)
reads within 0.01 calibers and 0.8% of C; re-fit over ±2.2° the c.p. moves up to 0.01 calibers, over ±4.3° up to
0.09. Redstone's 15° and 22.5° 4-caliber bodies read −15.1% and −7.7%, c.p. gaps −0.16 and −0.40.

- **Two tests, one c.p.** Huntley's and CR-413's 20° bodies near Mach 2 put it 0.07 and 0.12 calibers behind the
  shoulder, the march 0.47 to 0.48. Their slopes differ by 7% (2.968, 3.177) and the 10° bodies' by 11%, which
  bounds how well two tunnels agree here.
- **The length trend.** From 2.5 to 5.0 calibers CR-413's slope falls by 0.08 to 0.16 at Mach 1.96 and 0.11 to 0.50
  at 1.46; the march's rises by 0.21 to 0.30 and 0.19. Redstone's 1- to 4-caliber pairs fall by 0.25 to 0.44 where the
  march rises by 0.29 to 0.37 (**Inference**). CR-413 reports downstream cylinder loads turning negative as Mach rises
  from subsonic speeds (p. 10) and its largest force-against-pressure differences on 5.0 calibers (p. 12).
- **Not a steep-tip effect.** Huntley's slender 10° body misses most: −15% and 0.56 calibers. TN 3527 was tested at
  Mach 3.00 to 6.28 only (pp. 13, 19); at Mach 3 its 9.46° cone on 4 and 10 calibers measured 2.69 and 2.86 against
  2.70 and 2.86 predicted (Table I, p. 35). Below Mach 3 these are the first cone-cylinder checks found.
- **Which way it errs:** aft of the measured c.p., the flattering side for a margin, scaled down on a finned rocket
  by the body's share of the slope (not sized here).

## 4. The cone's share of the slope

| Body | Mach | Measured share | March | Basis |
|---|---|---|---|---|
| TN D-3408, 30° on 4.37 cal | 2.00, 2.86 | 49%, 48% | 50.1%, 51.5% | pressures, α 6° minus 3° |
| Huntley, 20° on 5.1 cal | 1.42, 2.00 | 63%, 55% | 62%, 50% | Stone's cone over the body's slope |
| CR-413, 20° on 2.5 and 5.0 cal | 1.96 | 49%, 51% | 56%, 51% | its cone flag over the body's |
| CR-413, 33° on 2.5 and 5.0 cal | 1.96 | 43%, 45% | 60%, 53% | the same |

(**Inference**.) TN D-3408's cone reads 15% and 5% above Stone, a bias of four orifice rows and of differencing two
small loads (about ±15% a piece); its cylinder piece is 1.2 times the march's. CR-413's flags may be its
correlation's theory (their source, Lockheed TM 54/01-42, is confidential) but sit within 2.2% of Stone.

- **Where the cylinder's lift sits.** From Huntley's totals and Stone's cone, it acts within 0.2 calibers of the
  shoulder at Mach 1.42 and 0.57 to 0.72 behind it at 2.00 (the cone's force at its sec² or two-thirds point); the
  march puts it 1.39 and 1.44 behind (**Inference**). Muraca's compiled 6-caliber afterbody has its c.p. 1.2 to 1.6
  calibers back at Mach 1.5 (p. 9). The earlier note's split survives; the carry-over's run along the cylinder fails:
  larger at the shoulder, dying or turning negative sooner.

## 5. The sec² shift against the data

| Body set | Couple's shift, aft | C.p. gap, station moment | With the couple | Stated c.p. error |
|---|---|---|---|---|
| CR-413, 20° and 33°, 2.5 cal | 0.07 to 0.13 | +0.07 to +0.28 | −0.01 to +0.16 | none |
| CR-413, 20° and 33°, 5.0 cal | 0.06 to 0.12 | −0.22 to −0.35 | −0.34 to −0.42 | none |
| Huntley, 20°, 5.1 cal | 0.06 to 0.08 | −0.42 to −0.46 | −0.48 to −0.53 | ±0.15 at 2° to 3°, less at 0° |
| Redstone, 22.5° and 30°, 1 cal | 0.08 to 0.11 | +0.13 | +0.02 to +0.05 | none |
| Redstone, 22.5° and 30°, 4 cal | 0.07 to 0.09 | −0.40 to −0.44 | −0.47 to −0.53 | none |
| TN D-3755, whole body (diameters) | 0.03 to 0.04 | 0.46 to 0.79 ahead, Mach 2.00 and 2.86 | not run | C_m ±0.04 |

(**Inference**.) The couple moves the c.p. aft: a cone's sits (2/3)·l·sec²θ from the apex, behind the station
moment's 2/3·l. It helps every short body and hurts every long one, following §3's length trend, not the couple. The
earlier note's 0.09 to 0.24 calibers on 30° to 45° cone-cylinders would stand out only on short bodies. Cones alone
do test sec² (Owens's, the earlier note's §4; CR-413's flags sit at 1.070, 0.734 and 0.681 calibers at 20°, 33° and
40°, against sec²'s 1.037, 0.730 and 0.677). On a 4- to 5-caliber body at Mach 1.4 to 2.2, #2084's change would put
the march's c.p. a further 0.06 to 0.12 calibers from these tests, on the flattering side (**Inference**).

## 6. Where the march stops, and past the sonic angle

- **TN 3527's own limit** (√(M²−1)·tan δ_v "appreciably greater than 2.5", p. 18) never binds: these tests reach
  1.55 (**Inference**). The tip's flow stops it: subsonic past the sonic angle (CR-413's 40° at Mach 1.96, TN
  D-3755's 30° at 1.60, where nose angle had "no measurable effect" on the slope, p. 5) or a detached shock
  (CR-413's 33° and 40° at 1.46).
- **What those bodies measure** (CR-413, **Inference**): 40° at Mach 1.96 reads 2.624 and 2.461 on 2.5 and 5.0
  calibers (c.p. 1.32 and 1.17 from the apex); at 1.46, 33° reads 2.781 and 2.403 and 40° 2.751 and 2.255 (1.25,
  0.85, 1.18, 0.59). Slender-body theory gives 2 per radian at two-thirds of the cone, 0.51 and 0.40 calibers from
  the apex at 33° and 40°: the tests read 13% to 39% above it, their c.p. 0.19 to 0.92 calibers behind.

## What this suggests

- **Fly Huntley's two bodies through HPR Sim.** ARC CP 507's 20° and 10° cone-cylinders at Mach 1.42 and 2.00 are
  tabulated with stated error, the first measured cone-cylinders below Mach 3 for the validation set. They test
  whether HPR Sim's march has the re-implementations' c.p. 0.42 to 0.56 calibers aft; pin which way it errs.
- **Hold #2084's body-level change to the carry-over's fix,** or land it with a cone-alone check and say on the aero
  page that it moves long bodies' c.p. 0.06 to 0.12 calibers further from these tests.
- **A two-sided check for #121's march behind a steep tip:** CR-413's 2.5-caliber 20° and 33° bodies (march 13% and
  37% low) and 5.0-caliber ones (1.6% low, 16% high). A carry-over change should move both toward the data.
- **Read the carry-over's shape** from Muraca's Fig. 5 (cylinders behind 3.5° to 35° cones, cached); past the sonic
  angle, CR-413's six 33° and 40° bodies bound what a fallback must give: 2.26 to 2.78 per radian.

## Open questions

- **Not reached** (DTIC down, 2026-12-17): Redstone's Mach 1.50, 2.81 and 4.04 reports, AEDC-TR-61-3 (stacked
  sections, which measure carry-over directly), AEDC-TR-60-13, NAVORD 2882, Convair ZA-7-010 and ZA-7-008. Not found
  online: Morrison's WRE HSA 82 (cone-cylinders, Mach 1.6 to 2.8) and Holt and Blackie (1956), on cones only.
- CR-413's test error is unstated and its raw data (Lockheed HREC TM-54/20-4 and -5) are not on NTRS: is the
  5.0-caliber drop real? CR-737's forward-cylinder charts and RM A55H09's Fig. 5 were cached, not read.
- No body with a 35° to 45° tip inside its sonic angle, and none above Mach 2.2 with a plain cylinder behind a 20° or
  steeper tip, was found, so the earlier note's price of the 30° rule on bodies stays untested.
- BRL Reports 729 and 730 (zero-α solutions behind 5° to 50° cones) could check the march's cylinder; not run.

## Sources

Read 2026-12-17. [1], [4] to [7]: NASA, public use permitted on NTRS; [2]: Crown copyright 1960; [3]: US Army,
Confidential when issued, its ASTIA cover stamped Unclassified (DTIC's statement unread: DTIC was down). All are
cached under the ignored `refs/` and cited, not copied.

1. Hamner and Leff, *Linear Aerodynamic Loads on Cone-Cylinders at Mach Numbers from 0.7 to 2.0*, NASA CR-413, 1966:
   pp. 4, 8, 10 to 12, Figs. 1, 7(h), 7(i), 8(h), 8(i). <https://ntrs.nasa.gov/citations/19660010161>
2. Huntley, *Wind Tunnel Measurements of Normal Force and Pitching Moment on Four Cone-Cylinder Combinations at
   Transonic and Supersonic Speeds*, ARC CP 507 (RAE TN Aero 2621), 1959: pp. 4 to 7, Tables 3, 4.
   <http://web.archive.org/web/20151001191136id_/http://naca.central.cranfield.ac.uk/reports/arc/cp/0507.pdf>
3. Lavender, Henderson and Deep, *Normal Force, Pitching Moment, and Center of Pressure of Eighty
   Cone-Cylinder-Frustum Bodies of Revolution at Mach Number 2.18*, Redstone Arsenal Report 6R3P, 1956 (DTIC
   AD0085739): pp. 9, 14, Tables 2, 7.
   <http://web.archive.org/web/20250202093156id_/https://apps.dtic.mil/sti/trecms/pdf/AD0085739.pdf>
4. Samuels and Blackwell, *Effects of Configuration Geometry on the Supersonic Aerodynamic Characteristics of a
   Simulated Launch Vehicle*, NASA TN D-3755, 1967: p. 5, Fig. 8(a). <https://ntrs.nasa.gov/citations/19670006628>
5. Blackwell, *Supersonic Investigation of Effects of Configuration Geometry on Pressure-Coefficient and Section
   Normal-Force-Coefficient Distributions for a Two-Stage Launch Vehicle*, NASA TN D-3408, 1966: pp. 3, 4, Fig. 8.
   <https://ntrs.nasa.gov/citations/19660024161>
6. Muraca, *An Empirical Method for Determining Static Distributed Aerodynamic Loads on Axisymmetric Multistage
   Launch Vehicles*, NASA TN D-3283, 1966: pp. 8, 9, Fig. 5. <https://ntrs.nasa.gov/citations/19660010176>
7. Syvertson and Dennis, *A Second-Order Shock-Expansion Method Applicable to Bodies of Revolution Near Zero Lift*,
   NACA TN 3527, 1956: pp. 13, 18, 19, Table I p. 35. <https://ntrs.nasa.gov/citations/19930084226>
