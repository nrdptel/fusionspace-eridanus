# Where a COTS motor's center of mass sits, loaded and spent

This note asks where a commercial motor's center of mass (CG) sits, full and spent, against the mid-length point
where HPR Sim holds it with only catalog data ([the envelope default](../physics/motor.md), "The whole motor"). It
feeds the pad margin [issue #1249](https://github.com/nrdptel/fusionspace-eridanus/issues/1249) asks for
([M10.2b23](../decisions-and-roadmap.md#m10-2b23), the margin's printed figures) and the grain CG shift in
[M1.14f](../decisions-and-roadmap.md#m1-14f), the audit's physics gaps; it builds on [motor data](motor-data.md) and
[how well a CG is known](cg-known-to.md). No source read here measures a motor's CG, so every offset is this note's
parts mass model (**Inference**) on listed masses and drawings. "Aft" is toward the nozzle; L, the catalog length.

**In short.** Mid-length is close, but it errs on the flattering side, by a few hundredths of a caliber.
- **No measured motor CG turned up.** No maker, certifier or article gives one. All 821 bundled `.rse` files set the
  flag that puts the CG at the motor's center, and none writes a CG that moves; `.eng` files carry none. OpenRocket,
  run as an oracle, holds `len`/2 for 1,699 of the 1,706 files (§1).
- **A parts model puts it aft.** On six worked motors the loaded CG sits **4 to 29 mm aft of mid-length (1.1 to
  6.0% of L)** and the spent CG **5 to 31 mm aft (1.0 to 4.8%)**. Every central value is aft; the unpublished masses
  widen the loaded range to 6% of L forward through 12% aft (§2–§4).
- **A Cesaroni reload in a longer case is the large case.** Spacers go forward, so a Pro54-4G in a 5G case carries
  its propellant 42 mm aft of mid (8.6% of L) and its loaded CG 29 mm aft (15 to 43) (§3).
- **On public 54–98 mm kits** each 10 mm of offset costs 0.013 to 0.076 caliber on the pad, 0.006 to 0.049 at
  burnout. The central offsets cost **0.02 to 0.07 caliber on the pad** for full-length motors, **0.10 to 0.15** for
  the spacer case, and 0.005 to 0.08 at burnout. Each makes the printed margin read high (§5).
- **The grain CG shift (M1.14f) is small, not negligible.** Cored grains keep their column's center fixed, but the
  motor CG still travels 5 to 15 mm forward or aft during the burn, against none in the model (§5).

## 1. What the motor files and other simulators carry

- **The format.** RockSim's `.rse` guide gives each data point a `cg` in mm, needed when `auto-calc-cg` is off; with
  it on, the CG sits at the motor's center [9] pp. 1–3. It names no datum end (the [`.rse` page](../format/rse.md)
  lists that as unverified), nor whether `cg` is the whole motor's or the propellant's.
- **The bundled catalog** (ThrustCurve.org, 2026-10-28 [10]), counted by script: all 821 `.rse` files set
  `auto-calc-cg` and `auto-calc-mass` to 1. 798 write `len`/2 at every point (to 0.5 mm; 778 exactly), 21 a constant
  value off `len`/2, 2 a zero, and **none a value that moves**, in any maker or type. Their `m` column is the
  propellant left (first point within 1% of `propWt` in 807, last 0 in all). No `.eng` header (885) carries a CG [10].
- **The 21 off-center values are slips** (**Inference**). 14 sit −1.0 to +6.0 mm off (−0.8 to +2.4% of `len`), most
  at half of another motor's length. 7 are large, from −261 mm (K270, at `len`/20) to L730's 5 × `len`, outside the
  motor; a reader that trusted the column would put such a rocket's CG over a caliber off.
- **OpenRocket 24.12**, run as an external oracle (never read), puts the CG at `len`/2 at launch and burnout for 883
  of 885 `.eng` and 816 of 821 `.rse` files, the slips included, refusing the rest. With both flags off on a probe
  copy it reads the column, from the motor's forward end by its frame's convention [11] (**Inference**).
- **RocketPy 1.13.0** (MIT) never uses the `.rse` `cg`; a `GenericMotor` from a file puts its chamber, dry mass and
  nozzle at 0, the nozzle exit [8] `motor.py:1519-1522, 1801, 1807`: its CG `len`/2 aft of mid (**Inference**).
- **RASAero II** takes the lift-off CG from the user [12] p. 100. No hobby format carries the CG history
  [SP-8039](nasa-sp-8039-motor-definitions.md) §4 asks for, so an offset must come from the hardware.

**What "length" means** [1, 5, 7] (**Inference** from fits). AeroTech RMS lengths include the closures (29.5 to 30 mm
over the bare 54/1706 and 54/2560 cases, 50 to 79 mm on 75 mm); most Pro54 lengths are case plus 9.5 mm rear closure;
an AeroTech single-use (DMS) length is its case's. The liner is shorter than L by 51 mm (38/720) to 130 mm (75 mm),
so the grain column's center need not sit at mid-length.

## 2. AeroTech RMS reloads

**Layout** [2]. The aft closure holds the molded nozzle at the aft end; then come the phenolic liner with cored
BATES grains, a forward seal disk on most 54 mm and larger reloads, and the forward closure, plugged or holding the
delay. **Spacers:** high-power reloads fill their liner, with only O-rings between grains. Of the 54–98 mm drawings,
only I170G and K250W list a spacer tube, with no position or mass; none shows a spacer like Cesaroni's.

**Masses** [3, 4]: RMS-54 cases 17.5 to 19.2 g per inch, RMS-75 cases 33.9 to 43.1; a 54 mm floating forward
closure 89 g, a 75 mm one 252 g and a 75 mm aft closure 72.5 g (stand-ins: AeroTech's standard closures' masses
weren't found); nozzles 45 to 310 g; liners 14.3 g per inch at 75 mm and 22.7 at 98 mm.

- **K550W in RMS-54/1706** (L 410 mm, propellant 889 g, loaded 1,487 g [1]). Listed and stand-in parts sum to
  617 g against 598 g dry (+3%). Over 162 swept cases (closure masses, how far each closure stands outside the case,
  the seal disk's metal) the propellant sits 14 mm aft of mid (3 to 25). **Loaded CG 10.8 mm aft (2.6% of L)**,
  9.6 forward to 25.3 aft; **spent 5.4 mm aft (1.3%)**, 28.6 forward to 25.5 aft.
- **L1520T in RMS-75/3840** (L 531 mm, propellant 1,854 g, loaded 3,651 g [1]). 366 g of dry mass matched no listing
  here and set the range: **loaded 11.8 mm aft (2.2%)**, 31.6 forward to 62.6 aft; **spent 5.5 mm aft (1.0%)**, 56.8
  forward to 83.1 aft. [The hardware's masses](motor-hardware-masses-75-98.md) since narrow the loaded to 2 to 20 aft.
- **98 mm:** that note finds the cases' and closures' masses. Standard AeroTech reloads' loaded CG is 8 to 9 mm aft, the
  enlarged nozzle's 24 mm aft, and full Cesaroni Pro75 and Pro98 cases' 0 to 7 mm forward, the cautious side.

## 3. Cesaroni Pro-series

**Layout** [5, 6]. A Pro38 or Pro54 reload brings its own forward closure and delay, held at the head of the case;
the rear closure threads into the aft end. On Pro75 the forward closure and nozzle holder are reusable hardware.

**Spacers go forward.** A reload made for its case fills it. A shorter one flies in a longer case with up to two
spacers (Pro38, Pro54), loaded first so they fill the space above the reload's forward closure [5]. A Pro54 spacer
weighs 60.7 g and is 84.2 mm (3.313 in) long; a Pro75 spacer 224 g and 5.35 in, forward too
([its note](motor-hardware-masses-75-98.md)). A spacer of length s puts the propellant about s/2 aft (**Inference**).

**Masses** [5, 7]: Pro54 cases 107.2 to 460.7 g (1G to 6XL), rear closure 48.3 g; a reload's own hardware comes to
about 137 g plus 9.3 g per inch of case (±13 g), its nozzle's share unpublished (swept over 40 to 100 g).

- **Pro54-5G in its own case** (L 487.8 mm, propellant 1,138 g, dry 694 g, medians [7]): propellant on mid
  (±10 mm). **Loaded 5.7 mm aft (1.2%)**, 9.4 forward to 20.7 aft; **spent 15.2 mm aft (3.1%)**, 8.2 forward to
  38.5 aft.
- **Pro54-4G in a 5G case with one spacer:** propellant **41.9 mm aft of mid (8.6% of L)**, 31.9 to 51.9.
  **Loaded 29.1 mm aft (6.0%)**, 15.2 to 43.0; spent 14.4 mm aft. The motor that flies is also 84 mm longer and
  about 109 g heavier than the 4G catalog entry (Apogee: 120 g).
- **RocketPy's Pro75 M1670 example** [8], with unsourced inputs, puts the loaded CG about 11 mm aft (**Inference**).

## 4. Single-use and black-powder motors

AeroTech DMS motors [2, 3] bond a molded nozzle into the aft end of a full-length fiberglass case, the grains in
with spacer O-rings, and a bulkhead forward with the delay or smoke charge. The uniform case dominates the dry mass.
- **I280DM** (L 356 mm, propellant 355 g, loaded 616 g [1]): case 187 g, nozzle 10 g; 27 g of adapter, bulkhead,
  delay and thrust ring swept fore to aft. **Loaded 3.8 mm aft (1.1%)**, 9.2 forward to 18.0 aft; spent 9.3 mm aft.
- **M1350W** (L 638 mm, propellant 2,690 g, loaded 4,808 g [1]): case about 1,500 g, nozzle 01770 (taken at the
  01780's 217 g); 346 g swept. **Loaded 15.1 mm aft (2.4%)**, 18.5 forward to 48.8 aft; **spent 30.5 mm aft
  (4.8%)**, 20.5 forward to 81.4 aft. No other maker's single-use motor was worked: no part masses were found.
- **Black-powder motors** (an Estes C6: 18 × 70 mm, 24.1 g, 10.8 g propellant [7]) are end burners, a clay nozzle
  aft, then propellant, delay and ejection charge, burning forward from the nozzle end [13], so the CG moves forward.
  The nozzle likely puts both CGs aft of mid (**Inference**); no internal lengths or masses were found to size it.

## 5. What it moves in the margin

**The statics.** A rocket's CG is its parts' mass-weighted mean [14] ([cg-known-to](cg-known-to.md) §3), and its
static margin the CG-to-CP distance in body diameters [15] pp. 72–73. A motor of mass m with its CG δ aft of mid
lowers the margin by **ΔSM = m·δ/(M·D)** calibers (M the rocket's mass then, D the reference diameter), with m the
loaded motor on the pad and the spent one at burnout. An aft offset flatters the printed margin.

**Sensitivity** (**Inference**; 28 pairs of 10 public 3 to 8 in kits at their listed mass without a motor, two LOC
and eight Madcow [16], with 13 ThrustCurve records [7]). Per 10 mm: 0.013 to 0.076 caliber on the pad, 0.006 to
0.049 at burnout; per 1% of L, 0.006 to 0.047 on the pad (0.071 with two N motors in a 4 in kit its maker rates J to
M). Light airframes on long motors are 2 to 6 times as sensitive as heavy 5.5 to 8 in ones.

**The central offsets, read through those rows** (**Inference**; a worked motor's offset applied to rows of the same
case, else scaled by its share of L; the sweeps in brackets for the first and the single-use rows):

| Worked motor → record in the rows; kit | Pad, caliber | Burnout, caliber |
|---|---|---|
| K550W; LaserLOC 313 (3.1 in, 1.5 kg) | 0.068 (−0.061 to 0.160) | 0.020 (−0.104 to 0.092) |
| K550W; Frenzy XL (3 in) / Black Brant II (4 in) | 0.048 / 0.034 | 0.012 / 0.008 |
| Pro54-5G → Pro54-6G K660; LaserLOC / Frenzy XL / Black Brant II | 0.048 / 0.035 / 0.025 | 0.077 / 0.049 / 0.034 |
| L1520T → L1150R (RMS-75/3840); DX3 XL (4 in) / Pike (5.5 in) | 0.042 / 0.021 | 0.012 / 0.005 |
| M1350W → M1340W (single-use); Blue Iguana (5 in, 98 mm mount) | 0.041 (−0.050 to 0.131) | 0.045 (−0.030 to 0.120) |
| Pro54-4G in a 5G case, spacer; Frenzy XL / Black Brant II | 0.142 / 0.102 | 0.037 / 0.026 |
| The same, on #1249's 98 mm, 3.4 kg rocket | 0.10 to 0.15 | 0.026 |

**What sizes matter.** Barrowman's least safe margin is one caliber [15] p. 76; NASA Student Launch asks for 2.0
"while sitting on the pad" [17] requirement 2.11, the margin #1249 adds. A balanced CG is good to about 0.01 to 0.05
caliber ([cg-known-to](cg-known-to.md) §7). The central full-length errors, 0.02 to 0.07 caliber, reach the low end of
#1249's own gap between the rail-exit and pad margins (0.065 to 0.102 on its hand model); the spacer case exceeds it.

**The grain CG shift (M1.14f).** Cored BATES grains burn on both faces and the core, so the column's center holds
still. The motor CG still moves from its loaded to its spent place: 5.4 to 14.8 mm forward on the K550W, L1520T
and spacer case (propellant aft of the dry CG), 5.5 to 15.3 mm aft on the full Pro54 and both DMS motors (nozzle
and rear closure outweigh the forward end). The model holds it still, so its error moves from the pad column to
the burnout column: at most 0.08 caliber on the central values; a dry CG 5% of L aft changes the pad-to-burnout
gain by 0.002 to 0.054 caliber over the 26 rows within makers' ranges.

## What this suggests

- **#1249's pad margin:** say the motor CG is taken at mid-length, which reads high by about 0.02 to 0.07 caliber on
  typical 54–98 mm rockets (0.15 for a Cesaroni reload in a longer case). No number changes; the line states its bias.
- **A parts layout for catalog motors (M1.14f):** nozzle and aft closure aft, forward closure ahead, propellant over
  the liner's span, per motor family. On the central values the pad margin falls 0.02 to 0.07 caliber, the burnout
  margin 0.005 to 0.08; with partly unpublished masses it is a cited model, not a measurement.
- **A spacer option** for a Cesaroni reload in a longer case (spacer forward, reload aft): pad margin 0.10 to 0.15
  lower, and the motor's length and mass right.
- **A reader check and a test:** warn on a `.rse` `cg` outside [0, `len`] or far off `len`/2 (the 7 large slips).

## Open questions

- **No motor has been weighed and balanced.** Weighing the parts of a few cased reloads (a 54 and a 75 mm RMS, a
  Pro54 full and with a spacer, a DMS) and balancing them loaded and spent would turn §2–§4 into measurements.
- Where the I170G and K250W spacer tubes sit. The 75 and 98 mm hardware's masses and how far its closures stand
  outside the case, open here, are in [their own note](motor-hardware-masses-75-98.md).
- Which end RockSim measures `cg` from; how much liner, insulation and delay burns away; whether kit masses include
  recovery gear and paint (a heavier build lowers each row by its share).

## Sources

Read 2026-12-14. Maker, dealer and kit pages state no license: cited, cached under `refs/research/` only.

1. AeroTech, Master Motor Matrix, 2023-04-02, length, propellant and total mass per motor,
   <https://cdn.shopify.com/s/files/1/0615/7592/1878/files/AeroTech_Master_Motor_Matrix_4-2-23.pdf>.
2. RCS (AeroTech) RMS and single-use assembly drawings, 325 + 51, parts lists: K550W-L, L1520T-P, M2500T-P, I170G,
   K250W, I280DM, M1350W ([motor data](motor-data.md) M1, M2).
3. RCS store, liner, case and nozzle pages, <https://www.rocketmotorparts.com/product/> + `phenolic-motor-liner-75mm`,
   `phenolic-motor-liner-98mm-48%22-long`, `38mm-x-14-03%22-long-fiberglass-casing`.
4. Apogee Components, AeroTech casings and closures, <https://www.apogeerockets.com/Rocket_Motors/> +
   `AeroTech_Casings/54mm_Casings`, `AeroTech_Casings/75mm_Casings`.
5. Apogee Components, Cesaroni casings and spacers, the same site + `Cesaroni_Accessories/Pro54_Spacer`,
   `Cesaroni_Casings/75mm_Casings`.
6. Cesaroni, Pro75 Hardware Instructions, July 2015, parts list and steps 2.1–2.12,
   <https://www.sunwardhobbies.ca/wp-content/uploads/2012/08/Pro75-Hardware-Instructions.pdf>.
7. ThrustCurve.org search API, <https://www.thrustcurve.org/api/v1/search.json>, records by maker, size and name;
   its glossary's "Total Weight" and "Length", <https://www.thrustcurve.org/info/glossary.html>.
8. RocketPy 1.13.0 (MIT), `rocketpy/motors/motor.py` and `docs/user/motors/solidmotor.rst` at commit `9bd6ad3a`,
   <https://github.com/RocketPy-Team/RocketPy>.
9. Apogee Components, "RockSim & EngEdit – Engine File (.rse) Format Guide", 2025-05-08, pp. 1–3,
   <https://www.thrustcurve.org/thirdparty/RockSim%20Engine%20File%20Format.pdf>.
10. ThrustCurve.org catalog snapshot of 2026-10-28, bundled at `crates/hpr-motor/data/thrustcurve/`; RASP header,
    <https://www.thrustcurve.org/info/raspformat.html>.
11. OpenRocket 24.12 release jar, run as an oracle; S. Niskanen, *OpenRocket technical documentation* (2013),
    §3.1.4, p. 20, <https://github.com/openrocket/openrocket/releases>.
12. C. E. Rogers and D. Cooper, *RASAero II Users Manual* (2019), p. 100,
    <https://www.rasaero.com/dloads/RASAero%20II%20Users%20Manual.pdf>.
13. NASA Glenn, "Model Solid Rocket Engine", <https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/> +
    `model-solid-rocket-engine`.
14. NASA Glenn, "Rocket Center of Gravity", the same site + `rocket-center-of-gravity/`.
15. J. Barrowman, *Stability of a Model Rocket in Flight*, Centuri TIR-30 (1970), NARAM-8 compilation, PDF pp. 72,
    76, <https://www.nakka-rocketry.net/articles/Barrowman.NARAM-8.pdf>.
16. Kit pages: Madcow, <https://www.madcowrocketry.com/> + `3-fiberglass-frenzy-xl/`, `4-fiberglass-black-brant-ii/`,
    `4-fiberglass-dx3-xl/`, `5-5-fiberglass-agm-33-pike/`, `5-fiberglass-blue-iguana/` and three more; LOC
    Precision, <https://locprecision.com/products/laserloc-313>, `.../phoenix-75`.
17. NASA, *2027 NASA Student Launch Handbook*, requirement 2.11, PDF p. 16,
    <https://www.nasa.gov/wp-content/uploads/2026/08/g-739882-2027-sli-handbook-508-aug5.pdf>.
