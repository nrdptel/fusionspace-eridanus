# The smallest nozzle exit a catalog motor can have

This note asks how narrow a catalog motor's nozzle exit can be, by maker and case, so the design check
`exhaust_blocked` could call a narrower tail opening an error. Catalog, `.eng` and `.rse` motors carry no nozzle, so
today it errs only where a body part leaves no opening on the motor's axis
([ADR-408](../decisions/0408-design-checks-hold-an-unknown-nozzle-to-its-axis-and-a-mis-drawn-example-to-its-errors.md),
the exhaust check's rules; [issue #1777](https://github.com/nrdptel/fusionspace-eridanus/issues/1777)). It builds on
[nozzle exits](nozzle-exits.md). Published exits are makers' figures; the physics bound is this note's derivation
(**Inference**), and its pressure cap is an assumption no maker's figure covers. Read 2026-12-14 unless marked.

**In short.** No list covers the catalog, but a per-motor bound from thrust does, and it is safe and loose.
- **Two makers publish an exit:** RCS (AeroTech's parent, whose drawings also name Quest's Q-Jet and Apogee)
  per nozzle part, and Loki per nozzle number: **272 of the 1,004 catalog motors** (AeroTech 230 of 300, Loki 42 of
  60). Cesaroni, AMW, Gorilla, Kosdon, Ellis Mountain, Estes, Klima and the black-powder makers publish none (§1).
- **The smallest published exits** are 3.96 mm at 18 mm (a Q-Jet insert), 4.83 mm at 24 and 29 mm, 6.35 mm at 32
  and 38 mm, 11.1 mm at 54 mm, 19.1 mm at 75 mm (a Medusa's center port) and 22.9 mm at 98 mm (§1, §2).
- **A bound from thrust holds for every maker.** No ideal gas carries more than 1.299 times its stagnation pressure
  in momentum flux per unit area, so the exit's area is at least the average thrust over 1.299 times the highest
  chamber pressure. With a 50 MPa (7,250 psi) cap it is at most 5.0 mm across at 38 mm, 6.9 at 54, 8.5 at 75 and
  14.2 at 98 mm: a median 6–7% of the case diameter (§3, §6).
- **It fails no motor it can be checked against.** Every published exit is 1.3–6.2 times as wide as the largest bound
  of any catalog motor its size (§6). **The cap is the weak link:** only Cesaroni states a case pressure;
  aluminum-case burst estimates run 21–42 MPa, and AeroTech reloads imply at most 17.7 MPa at peak (**Inference**, §4).
- **A throat route** (thrust over the largest thrust coefficient times the cap) also holds, but gives 1.5–1.6
  times less area, and needs average thrust: on peak thrust it fails real nozzles below a 15 MPa cap (§3, §5).

## 1. Who publishes an exit

"Sourced" counts catalog motors whose own maker's document names a nozzle with a stated exit; "inferred" ties a
motor to a part by a drawing note or a store listing (**Inference**). Inch values are the makers'.

| Maker, case (mm) | Motors | Sourced (inferred) | Smallest exit, in (mm) | Throat, in | Part: motors | Src |
|---|---:|---:|---|---|---|---|
| AeroTech 18 | 6 | 4 (1) | 0.188 (4.78) | 0.064 molded | 01000: C3.4T, D13W | R1, R3 |
| AeroTech 24 | 30 | 15 | 0.190 (4.83) | 0.086 molded | 01250: D9W, E11J | R1, R3 |
| AeroTech 29 | 72 | 41 | 0.190 (4.83) | 0.086 molded | 01250: E16W | R1, R3 |
| AeroTech 32 | 4 | 4 | 0.250 (6.35) | 0.104 molded | 01400: F13-RCT, G12-RCT | R2, R5 |
| AeroTech 38 | 62 | 55 | 0.250 (6.35) | 0.136 drilled | 01400-3: G67R | R2, R5 |
| AeroTech 54 | 56 | 52 | 0.438 (11.13) | 0.180 molded | 01500: J99N, I215R-SN | R2, R5 |
| AeroTech 75 | 36 | 31 | 0.750 (19.05) center | 0.344 center | 01750 Medusa: K560W, K1000T | R4, R5 |
| AeroTech 98 | 33 | 28 | 0.900 (22.86) | 0.344 molded | 01800: K458W, L952W | R2, R5 |
| Quest 18, 24 | 15 | 0 (4) | 0.156 (3.96) | 0.090 | Q-Jet insert Q-18PNI090 | R6, T1 |
| Apogee 18, 24 | 5 | 0 (5) | 0.188 (4.78) | 0.070 drilled | 01000, 01100 | R3 |
| Loki 38 | 29 | 29 | 0.470 (11.94) | 0.156 (#10) | 38/120 G motors | L1, L3 |
| Loki 54 | 16 | 13 | 1.000 (25.40) | 0.375 (#24) | 54/1200 | L1, L2 |
| Loki 75, 76 | 13 | 0 (13) | 1.500 (38.10) | 0.625 (#40) | 76/3600 | L1, L3 |
| Loki 98 | 2 | 0 | none | 1.000 (#64) | N3800 | L2 |
| Kosdon by AeroTech 29–75 | 28 | 0 | none | 0.221–0.928 | throat only | K1 |

- **One part, one exit.** RCS's dash numbers drill only the throat, so a part's motors share its exit, but for the
  01600 (38 mm single-use) and the 01800's -xM numbers, molded to 1.750 in [R3]. The 54 mm floor is a 29/38 mm
  01500 nozzle in a small-nozzle closure (the J99N, three "-SN" reloads) [R5]. Where the 01050 drawing gives
  0.272 in, the store's 0.250 in is used [R1, R3].
- **Loki gives exit by nozzle number** (the throat in 64ths of an inch): 0.470 in for 38 mm #10–15, 0.850 in for 54 mm
  #19–23, 1.255 in for 76 mm #28–39 [L1]; it sells no 38 mm nozzle below #10 [L3]. The single-use nozzles of the
  L1040 (54/2800), L2050 and M1378 (54/4000) are unstated [L2].
- **Not covered:** 732 motors have no published exit (709 not even an inferred one): every Cesaroni (296), AMW
  (89), Gorilla (56), Kosdon (70), Ellis Mountain (23), Estes (23) and Klima (7) motor; 18 Loki; 80 from Quest,
  Apogee and eight smaller makers; and 70 AeroTech, mostly 24 and 29 mm single-use (the 29 mm G motors' molded
  integral nozzle has a 0.155–0.234 in throat), the J615ST's aerospike and the O6000W [R5]. AMW's and Gorilla's
  sheets name nozzle parts with no size [A2, G1]; no Estes source found gives one [E1]. So a floor by case is no
  bound (**Inference**): AeroTech's 70 share cases with known ones, and the black-powder 18 and 24 mm motors could
  sit under the RCS floors; nothing found says either way.

## 2. Medusa nozzles: which figure

RCS's three Medusa parts have six outer ports on a pitch circle and one center port; drilling picks which open [R4].

| Part (case, mm) | Center exit, in | Outer exit, in | Pitch circle, in | Ports span, in | Center open |
|---|---|---|---|---|---|
| 01700 (54) | 0.500 | 0.375 | 1.000 | 1.375 | every dash number |
| 01750 (75) | 0.750 | 0.563 | 1.500 | 2.063 | every dash number |
| 01850 (98) | 1.000 | 0.750 | 2.000 | 2.750 | only -4; the M750W's -1 opens outer ports only |

**Inference.** An opening on the axis must pass every open port: at least the center exit, or the span where the
center is closed (the M750W, 2.750 in; four ports by its assembly drawing, two by the part's), never under its
case's single-throat floor; the smallest port is not the figure. A circle holding every open port has at least
their summed area, so §3's area bound holds for a Medusa.

## 3. A bound from thrust

**The momentum route (Inference).** A static stand measures $F = \int (p + \rho u^2 - p_a)\,dA$ over the exit plane.
For a perfect gas the stream thrust per unit area over the stagnation pressure, $(p/p_0)(1 + \gamma M^2)$, peaks at
$M = 1$ at $K(\gamma) = (1+\gamma)\,(2/(\gamma+1))^{\gamma/(\gamma-1)}$, from NASA Glenn's isentropic relations [N1]:
1.213 as $\gamma \to 1$, 1.242 at 1.2, 1.268 at 1.4 and 1.299 at 5/3, the most an ideal gas can have. Losses only
lower each streamline's stagnation pressure below the chamber's $p_c$. So $F \le (K p_c - p_a) A_e$, and
$A_e \ge F/(1.299\,p_{max})$, with $p_a$ dropped to stay low and the stand's altitude moot. It assumes one perfect
gas, $1 \le \gamma \le 5/3$. Condensed products (aluminized, black powder) in equilibrium act as a lower $\gamma$,
but with particle lag this note has no proof that $K$ bounds the exit's stream thrust.

**A throat route:** $F = C_F p_c A_t$ and the exit is no smaller than the throat. The ideal coefficient, largest at
optimum expansion ($p_e = p_a$) and as $\gamma \to 1$, is $C_{F,max} = e^{-1/2}\sqrt{2\ln(p_c/p_a)}$ (**Inference**:
the limit of the standard ideal $C_F$ [N1]): at sea level 1.694 at 5 MPa, 1.838 at 10, 1.972 at 20 and 2.136 at
50 MPa (1.553–1.803 at $\gamma$ = 1.2), 2–3% more on a 2,000 m stand. At 20–50 MPa it exceeds $K$ by 1.52–1.64
times, so the momentum route gives the larger area and is the one to use. **Real nozzles only widen the margin:**
SP-8115's conical divergence factor $(1+\cos\alpha)/2$ is a 1.7–5.8% loss for half-angles of 15° to 28°, with
friction and two-phase losses on top [S1, printed p. 36]. Each loss means a wider exit for the same thrust.

## 4. The pressure cap

- **Only Cesaroni states a case pressure:** Pro24 to Pro38 cases hold "well over 3000 psi", Pro54 "nearly 2500 psi"
  ([case pressure ceiling](cots-case-pressure-ceiling.md) §2, found later). NFPA 1125 asks a rupture test of one
  metal reloadable case against its clause 7.4.6 [F1, 8.1.7(2), 8.2.7(2)]: twice the design maximum operating
  pressure (same note, §1). CAR's manual sets only fragment and casing-temperature limits [C1, §5].
- **A burst ceiling for aluminum cases (Inference).** A thin tube bursts near $\sigma_u t / r$. With the wall at most
  half the gap between case and liner on the RMS drawings [R5], and 6061-T6 (AeroTech names no alloy) at a
  typical 310 MPa (45 ksi, not sourced here; the specified minimum for extruded tube is 262 MPa [A1]), AeroTech's
  cases burst at 21 MPa (54 mm) to 42 MPa (29 mm) at most. Loki's published walls give 26–39 MPa [L1].
- **What reloads imply (Inference).** With each drawn throat and $C_F$ at 0.95 of ideal ($\gamma$ = 1.2), 158 AeroTech
  pairings of single-throat nozzle and reload run 1.2–10.8 MPa on average thrust (median 4.0) and 2.0–17.7 MPa at
  peak (median 5.3). The highest are the 38 mm H669N and H999N; the H123W runs 4.4 MPa (634 psi) on average thrust.
- **A 50 MPa (7,250 psi) cap** is 2.8 times the highest implied peak and over these burst estimates, even at 345 MPa
  (50 ksi); thicker Kosdon and AMW cases may burst above it ([case pressure ceiling](cots-case-pressure-ceiling.md)
  §3, §6). The diameter goes as $p_{max}^{-1/2}$, so doubling the cap shrinks it only 29%. The bound is wrong for a
  motor only if its chamber pressure stays above 50 MPa through every instant its thrust is at or above its average.

## 5. Which thrust

- **Average, not peak.** A curve's peak can be an ignition spike or a glitch: 4 of 862 motors with both figures have
  a curve peak over 1.5 times the record's, up to 2.42 times. On peak thrust the throat route puts 10 of 333
  pairings of drawn AeroTech nozzle and motor under it at a 10 MPa cap, and one (H669N) at 14 MPa.
- **Average is safe.** The bound needs the thrust to reach $F$ at some instant, and each of the 1,701 bundled curves
  (924 motors) peaks above the smaller average (this note's count). NFPA 1125's A2021 draft lets a labeled average
  sit within 20% of the measured one, or 10 N if greater [F1, 8.2.7(1)(c)], and the curve's and record's averages
  differ by over 1.2 times on 20 of the 1,004 motors, so the bound takes the smaller.
- **Erosion and deposits don't matter.** The bound is on the jet at the instant of that thrust, which is what an
  opening must pass, whatever the nozzle was like as built.

## 6. The bound over the catalog

$d_{min} = \sqrt{4F/(\pi K p_{max})}$ with $K$ = 1.299, $p_{max}$ = 50 MPa and $F$ the smaller average (area in mm²
about $F/65$ in newtons). Over the 939 catalog motors with an average and a peak thrust (924 fly a curve), by case:

| Case ±1.5, mm | Motors | $d_{min}$, mm | Share of case: min / median / max | Smallest published exit, mm |
|---|---:|---|---|---|
| 18 | 39 | 0.2–0.6 | 1.1% / 1.6% / 3.6% | 3.96 |
| 24 | 70 | 0.3–2.2 | 1.3% / 3.2% / 9.0% | 4.83 |
| 29 | 152 | 0.4–3.3 | 1.2% / 4.3% / 11.3% | 4.83 |
| 38 | 198 | 0.9–5.0 | 2.3% / 6.2% / 13.2% | 6.35 |
| 54 | 218 | 1.1–6.9 | 2.1% / 6.0% / 12.8% | 11.13 |
| 75 | 147 | 2.1–8.5 | 2.9% / 6.7% / 11.4% | 19.05 |
| 98 | 84 | 2.5–14.2 | 2.5% / 6.4% / 14.4% | 22.86 |

The largest are AeroTech's I1299N, the Kosdon by AeroTech L2300, and Cesaroni's M3700 and N10000. The 20 motors
off these sizes give under 1 mm, the 10 of 150–161 mm 6.5–12.5 mm (4.3–8.4%), the 132 mm one 21.5 mm.

**Checked against known nozzles** (a consistency check: the bound is on the jet, not the exit as built). There are
333 pairings of a drawn AeroTech nozzle line and a catalog motor (322 lines, 199 motors). On the 278 with a drawn
exit (175 motors), drawn exits sit 3.5–14.5 times above the bound across (median 6.9); the closest, the I1299N's,
has 12.1 times its area. Drawn throats have at least 6.8 times the throat route's area at 50 MPa, and Loki's
commercial throat per case, given to its 56 catalog motors (**Inference** that each case ships it), 9.6 times. No
motor falls under. Every published exit is wider than the largest bound at its size, by 1.3 (38 mm) to 6.2 times
(18 mm). The 732 motors with no published nozzle can't be checked this way.

## What this suggests

- **`exhaust_blocked` as an error below $d_{min}$,** per motor from its curve, for every catalog, `.eng` and `.rse`
  motor: it meets issue #1777's first item in form, but bites only on an opening under 0.06–21.5 mm (0.2–14.2 mm at
  18–98 mm), a nearly closed tail. An opening between $d_{min}$ and the case's bore stays a warning, as ADR-408
  has it. The assumed cap would need its own decision record.
- **Tighter for 272 motors:** a per-part table (RCS's parts here and in [nozzle exits](nozzle-exits.md) §1, Loki's
  ranges) gives the motor's own exit; for a Medusa, the center exit, or the ports' span where the center is closed.
  The same table would feed thrust at altitude. No per-case floor should reach a motor with no stated nozzle.

## Open questions

- A measured COTS chamber pressure (the rules and ratings: [case pressure ceiling](cots-case-pressure-ceiling.md)),
  and whether $K$ bounds two-phase exhaust with particle lag (aluminized and black-powder propellants).
- Exits for Cesaroni, AMW, Gorilla, Kosdon and the black-powder makers (a spent nozzle and calipers would do). An
  Estes C6-0 exit of 4 mm shows in a search snippet of a paper whose page refused the fetch; it isn't used.

## Sources

`rmp:` is `https://www.rocketmotorparts.com/`; `cf:` is `https://d3l66gvjdr7rqw.cloudfront.net/Templates/170652/
myimages/`. Cached under `refs/`, never committed. NASA's works permit public use; the rest are cited only.

1. **N1** NASA Glenn, "Rocket Thrust Summary" (updated 2021-05-13),
   <https://www.grc.nasa.gov/www/k-12/airplane/rktthsum.html>. **S1** NASA SP-8115, *Solid Rocket Motor Nozzles*
   (1975), <https://ntrs.nasa.gov/citations/19760013126>, printed pp. 36–37.
2. **F1** NFPA 1125 (A2021 cycle), First Draft Report, First Revisions 7 and 8, pp. 5 and 7 of 9,
   <https://docinfofiles.nfpa.org/files/AboutTheCodes/1125/1125_A2021_PYR_AAA_FD_FRStatements.pdf>.
3. **C1** CAR/ACF, Motor Testing Manual rev. 3.2 (2018), §5,
   <https://car-acf.wildapricot.org/resources/Documents/car_motor_testing_manual%20r20181121.pdf>.
4. **A1** The Aluminum Association, Table 12.1, extruded tube, 6061-T6,
   <https://www.aluminum.org/sites/default/files/2022-12/Table_12.1.pdf>.
5. **R1, R2** RCS nozzle pages, "Dimensions" line: category pages (read 2026-10-15) and product pages, e.g.
   `rmp:18mm_Nozzle_0120__Throat/p1577809_7458631.aspx` (01050); the 29/38–98 mm parts as in nozzle exits §1.
6. **R3, R4** RCS part drawings, e.g. `cf:rcs_01050_nozzle_dwg.pdf`, `cf:rcs_01250_nozzle_dwg.pdf`; the Medusas
   `cf:rcs_01700_nozzle_1731432658184.pdf`, `cf:rcs_01750_nozzle_dwg_1731432463005.pdf`,
   `cf:rcs_01850_nozzle_dwg_1731432284182.pdf` (read 2026-10-15).
7. **R5** RCS RMS and single-use assembly drawings, 325 + 51, bills of material ([motor data](motor-data.md) M1, M2).
   **R6** RCS Q-Jet insert pages, e.g. `rmp:product/18mm-nozzle-0-064%22-throat` (Q-18PNI090), and their drawings.
8. **L1–L3** Loki Research, Tech Info, <https://www.lokiresearch.com/page/Tech_Info>; instruction sheets under
    `https://www.lokiresearch.com/images/Documents/` (30) and store pages (both read 2026-10-11).
9. **K1, A2, G1** Kosdon by AeroTech sheets k08001 to k08151n on `cf:`; AMW archived sheets ([motor
   data](motor-data.md) A2, A3); Gorilla, <https://gorillarocketmotors.com/hardware/> (all read 2026-10-11).
10. **T1, E1** Tripoli letters naming the Q-Jets "by Aerotech" (on ThrustCurve); Estes, product pages and 2026
    catalog, <https://estesrockets.com/products/c6-5-engines>.
11. The bundled ThrustCurve.org snapshot, `crates/hpr-motor/data/thrustcurve/catalog.json`: 1,004 motors, 924 with
    a flyable curve; average and peak thrust per motor, from the curve and from ThrustCurve's record.
