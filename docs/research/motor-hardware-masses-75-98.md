# What 75 and 98 mm reload hardware weighs, and where it puts a motor's center of mass

This note finds masses and end positions for AeroTech's and Cesaroni's 75 and 98 mm reloadable hardware, the parts
[where a motor's center of mass sits](motor-cg-loaded-and-spent.md) could not place. It sizes what holding the center
of mass (CG) at mid-length costs a printed margin at these diameters, for the pad margin of
[issue #1249](https://github.com/nrdptel/fusionspace-eridanus/issues/1249) and the grain CG shift in
[M1.14f](../decisions-and-roadmap.md#m1-14f). Every CG is still a parts model, not a balance (**Inference**). "Aft" is
toward the nozzle; L is the motor's length; offsets are from L/2, aft positive.

**In short.** The bias holds at 98 mm for AeroTech's standard reloads, and the hardware is now known well enough to
bound it. It does not hold for every motor: one nozzle and every spacer make it larger, and Cesaroni's reverse it.
- **AeroTech states its hardware's weight.** Its instruction sheets give 730 to 1,910 g for the 75 mm hardware and
  1,140 to 3,204 g for the 98 mm. With them three worked motors' parts come within 10 to 74 g of their dry mass (§1).
- **AeroTech, standard nozzle:** loaded CG **7 to 12 mm aft** of mid-length on both diameters, spent 6 mm forward to
  7 mm aft. The margin on the pad reads **0.01 to 0.06 caliber high** on four 98 mm kits (§3, §4).
- **AeroTech, enlarged 98 mm nozzle** (on the M2500T's drawing since 2024): loaded 24 mm aft, spent 29 mm aft, so
  0.03 to 0.14 caliber high.
- **Cesaroni Pro75 and Pro98, full case:** loaded CG **0 to 7 mm forward**, so the margin reads 0 to 0.04 caliber low,
  the cautious side.
- **A Cesaroni reload flown with a spacer** is again the large case: loaded 26 to 50 mm aft, 0.03 to 0.30 caliber high.
- **How sure.** End positions are good to about 1 mm, AeroTech's masses to 5 to 10%; two sources for Cesaroni's cases
  differ by 12 to 29%. No published weighing of this hardware turned up, nor any measured motor CG.

## 1. AeroTech RMS-75 and RMS-98

**The maker's total** [1]. Each instruction sheet lists a "Hardware Weight" for its case size, the same on every
sheet read (2 to 8 a size). None says whether it was weighed, or counts a forward seal disk. The 75 mm figures step
by exactly 226 g from 1280 to 5120, so they look computed (**Inference**). **The case** is listed by Rouse-Tech, which
called itself an authorized maker [2], and repeated by Apogee [3]. The last column is the maker's total less the
closures: 398 g at 75 mm by the steps' own fit (448 g at 6400 and 7680), Rouse-Tech's 600 g at 98 mm (**Inference**).

| Case | Case length, in | Hardware set, g [1] | Case listed, g [2] | Case from the set, g |
|---|---:|---:|---:|---:|
| 75/1280 | 7.80 | 730 | 332 [3] | 332 |
| 75/2560 | 13.10 | 956 | 565 | 558 |
| 75/3840 | 18.42 | 1,182 | **625** | **784** |
| 75/5120 | 23.72 | 1,408 | 1,018 | 1,010 |
| 75/6400 | 29.04 | 1,684 | 1,260 | 1,236 |
| 75/7680 | 34.35 | 1,910 | **1,365** | **1,462** |
| 98/2560 | 9.25 | 1,140 | 552 | 540 |
| 98/5120 | 15.32 | 1,530 | 965 | 930 |
| 98/7680 | 21.37 | 1,926 | 1,362 | 1,326 |
| 98/10240 | 27.50 | 2,367 | 1,720 | 1,767 |
| 98/15360 | 39.58 | 3,204 | 2,435 | 2,604 |

- **The 625 g case is a wrong entry, not a lighter tube** (**Inference**, strong). The other listed 75 mm cases up to
  6400 run 42.6 to 43.4 g/in; 625 g is 33.9. The maker's total gives 784 g. The 75/7680's 1,365 g is low the same way.
- **These look like bare tubes** (**Inference**). Apogee's text says both "tube only" and tube with disk, but one rate
  per inch at every length leaves no room for a fixed 70 g.
- **Closures** [2]: 75 mm aft 72 g, plugged forward 336 g; 98 mm aft 222 g, plugged forward 378 g. Apogee's archived
  98 mm pages give 167 and 490 g [3], so the pair is known to about 10%.
- **Seal disks,** from the drawings' volumes [4]: 75 mm, 70 g in aluminum or 207 g in stainless; 98 mm, 140 or 414 g
  (**Inference**). A dealer's weights agree: 68 and 204 g, 136 and 408 g [8].
- **Nozzles:** 01780 217 g and 01800-3M 286 g in the maker's parts store [5]; from drawn volumes at those two's
  density, the 01770 about 265 g and the enlarged 98 mm 01880 about 544 g (**Inference**).
- **The L1520T's 366 g** the first note could not place: 159 g is the case, about 80 g the plugged forward closure,
  48 g the nozzle, and about 125 g casting tubes, smoke charge and small parts, 40 to 50 g over (**Inference**). The
  M2500T's 2.5 kg was mostly its 2,367 g of hardware.
- **Sums against the sheets' dry mass** (**Inference**): the L1520T, M2500T and N2000W fall 10, 18 and 74 g short. The
  M1297W's parts run 118 g over a dry mass that is about 200 g under four other reloads in its case.

**Where the ends are** [2, 4]. The aft closure stands 12.7 mm (0.50 in) outside the case at both diameters. The forward
closure stands 50 mm out at 75 mm; at 98 mm, 41 mm on most drawings and 55 mm on three from 2023 and 2024. L runs from
the aft closure's face to the forward boss's tip: 18.42 + 0.49 + 1.98 = 20.89 in for a 75/3840, the sheet's length.
**The nozzle is not in it:** the exit lies 31 mm aft of that face on the 01770, 12.5 mm on the 01800s and 49 mm on
the 01880, and 10 mm inside it on the 01750 (read off the drawings, **Inference**).

## 2. Cesaroni Pro75 and Pro98

No part mass was found from Cesaroni, only dimension sheets and to-scale sections [6, 7]. "Drawn" masses are volumes
taken from those sections at 2.70 g/cm³ (6061 aluminum, **Inference**); "dealer" is one store's weight field, in
0.05 lb steps [8]. The two agree within 8% on ends and spacers, bar one ring that outweighs its set, not on the cases.

| Part | Pro75 dealer, g | Pro75 drawn, g | Pro98 dealer, g | Pro98 drawn, g |
|---|---:|---:|---:|---:|
| Case 2G | 794 | 615 | 1,202 | 1,018 |
| Case 4G | 1,338 | 1,094 | 2,041 | 1,816 |
| Case 6G | 1,905 | 1,572 | 3,016 | 2,615 |
| Case 6GXL | 2,155 | 1,811 | 4,536, coarse | 3,208 |
| Forward closure | 181 | 172 | 295 | 285 |
| Nozzle holder | 45 | 43 | 204 | 213 |
| Forward retaining ring | 45 | 46 | 340, doubtful | 105 |
| Rear ring, newer with flange | none | 126 | 249 | 251 |
| Spacer, one grain | 227 | 233 | 522 | 527 |
| Spacer, XL | none exists | none exists | 726 | 781 |

- **Use the drawn cases** (**Inference**). The same store's Pro54 cases run 74 to 148 g over Apogee's part weights,
  probably a shipping tube. Its Pro75-2G case would leave 245 g for a liner and nozzle that need about 310 g. A
  case's own CG is within 5 mm of L/2, so its mass hardly moves §3's loaded values.
- **The reload's own inert parts** (83 maker pages [9], dry mass less drawn hardware): about 210 g + 14.3 g per inch
  of case on Pro75 (residuals −160 to +203 g), and 102 g + 38.7 g/in on Pro98 (−324 to +261 g) (**Inference**).
- **Burnout weight is below dry mass** (loaded less propellant) by 73 to 163 g on Pro75 and 126 to 279 g on Pro98,
  each case's median difference [9]: smoke grain and liner that burn off.
- **Two generations.** The older case carries the 12.7 mm thrust flange; on the newer one it is on the rear ring,
  which puts 79 g (Pro75) or 146 g (Pro98) more at the aft end (drawn).
- **Where the ends are** [6]. L runs from the case's head face to the older flange's aft face. It leaves out the forward
  closure's stub, 44.5 mm on Pro75 and about 57 mm on Pro98, and the nozzle's last 4 to 43 mm.
- **Spacers go forward,** between the forward closure and its retaining ring, by the maker's text for both sizes [7].
  Pro75 takes up to two. The forward closure rides aft with the reload; only the ring and spacer stay at the head.

## 3. Where the CGs sit

Each model sums the parts above at their drawn stations and spreads what is left of the dry mass along the case or
liner (**Inference**). The sweeps in brackets vary the case and nozzle masses and move 100 g (200 g for AeroTech at
98 mm) to either end; AeroTech's also swap in a stainless disk. They are not confidence limits.

| Motor | L, mm | Loaded, mm aft | Spent, mm aft |
|---|---:|---|---|
| AeroTech L1520T, 75/3840 | 531 | 11.4 (2.4 to 20.2) | 5.9 (−11.8 to 23.1) |
| AeroTech M1850W, 75/7680 | 935 | 8.0 (−6.6 to 16.8) | −4.3 (−37.4 to 16.5) |
| AeroTech L1300R, 98/5120 | 443 | 8.5 (−7.2 to 17.7) | 4.3 (−25.9 to 23.2) |
| AeroTech M1939W, 98/10240 | 752 | 8.7 (−8.2 to 18.0) | 2.0 (−38.2 to 25.4) |
| AeroTech M2500T, 98/10240, enlarged nozzle | 766 | 24.3 (5.9 to 36.1) | 29.4 (−10.4 to 55.5) |
| AeroTech N2000W, 98/15360 | 1,059 | 8.1 (−9.8 to 17.8) | 0.8 (−44.1 to 26.1) |
| Pro75-4G, older case | 621 | −7.2 (−16.1 to 1.9) | −2.7 (−23.3 to 18.2) |
| Pro98-6GXL, older case | 1,239 | −6.1 (−12.1 to 0.1) | 3.4 (−11.8 to 19.4) |
| Pro75-4G in a 5G case, one spacer | 757 | 25.5 (16.1 to 33.5) | −8.0 (−26.9 to 8.4) |
| Pro75-3G in a 5G case, two spacers | 757 | 49.6 (39.8 to 56.5) | −2.5 (−18.0 to 9.1) |
| Pro98-3G in a 4G case, one spacer | 702 | 28.0 (21.7 to 32.9) | −5.5 (−17.1 to 4.0) |
| Pro98-6G in a 6GXL case, XL spacer | 1,239 | 42.7 (34.9 to 48.2) | −22.0 (−37.5 to −10.5) |

- **The L1520T's range shrank:** loaded from 94 mm wide in the first note to 18 mm, spent from 140 to 35 mm.
- **Why the makers differ.** AeroTech's forward closure adds 41 to 55 mm to L, so its grain column sits 12 to 17 mm aft
  of L/2. Cesaroni's L leaves the stub out, and its nozzle takes more room than its head end: 11 to 12 mm forward.
- **The newer Pro75 and Pro98 rear ring** brings the loaded CG to 0 to 3 mm forward and the spent CG to 5 to 17 mm aft.
- **A spacer can hide in the catalog.** Pro98 has no 5G case; the N2200's record lists a "Pro98-5G" at the 6G case's
  1,010 mm, with 396 g more dry mass than the median 6G. If that is a spacer, its loaded CG is 29.5 mm aft
  (22.9 to 34.9) (**Inference**).

**The catalog's length adds its own error.** HPR Sim takes L from the motor's record. Of the 60 bundled RMS-75 and
RMS-98 records in §1's cases, 33 are within 2 mm of the drawn length, 15 are 13 to 19 mm short and 12 are 6 to 57 mm
long [10]. Half the error goes into the modeled CG. On the M1939W and N2000W (19 and 13 mm short) it cancels most of
the bias: against their records the loaded CG is 1.3 mm forward and 1.6 mm aft.

## 4. What it moves in the margin

By the first note's statics, ΔSM = m·δ/(M·D): a motor of mass m, its CG δ aft of where the model has it, lowers the
margin by ΔSM calibers on a rocket of mass M and diameter D. The kits are that note's, at their listed mass without a
motor. Positive means the printed margin reads high, the flattering side; L is the drawn length (**Inference**).

| Motor | Kit | Pad, caliber | Burnout, caliber |
|---|---|---:|---:|
| L1520T | 4 in, 6.4 kg / 5.5 in, 10.9 kg | 0.041 / 0.020 | 0.013 / 0.006 |
| L1300R | 4 in, 5.4 kg / 8 in, 25.4 kg | 0.040 / 0.007 | 0.013 / 0.002 |
| M1939W | the same two | 0.053 / 0.011 | 0.008 / 0.001 |
| N2000W | the same two | 0.056 / 0.013 | 0.004 / 0.001 |
| M2500T, enlarged nozzle | the same two | 0.144 / 0.029 | 0.117 / 0.018 |
| Pro98-6GXL, older case | the same two | −0.044 / −0.011 | 0.017 / 0.003 |
| Pro98-6GXL, newer case | the same two | −0.005 / −0.001 | 0.086 / 0.016 |
| Pro98-3G in a 4G case | the same two | 0.160 / 0.032 | −0.023 / −0.004 |
| Pro98-6G in a 6GXL case | the same two | 0.296 / 0.071 | −0.116 / −0.021 |

- **Does 0.02 to 0.07 caliber hold at 98 mm?** For AeroTech's standard nozzle, yes or smaller: 0.007 to 0.056 over
  four kits (4, 5, 7.5 and 8 in). The M1939W's sweep on the 4 in kit is −0.05 to +0.11.
- **The grain CG shift (M1.14f).** Standard AeroTech reloads move their CG 3 to 13 mm forward in the burn, and full
  Cesaroni ones 3 to 18 mm aft; the model holds it still. On AeroTech's standard nozzle that leaves at most 0.013
  caliber at burnout, which is small. On the 4 in, 5.4 kg kit it is 0.06 to 0.09 with a newer Pro98 case and 0.12 with
  the enlarged nozzle, the flattering side; a spacer's shift is 33 to 65 mm forward.
- **The overhang matters as much.** HPR Sim measures `overhang_m` to the nozzle exit and puts the catalog length's aft
  end there. These lengths start at the thrust flange instead, which rests on the mount's end and adds 12.7 mm. An
  01770 measured to its exit puts the motor 31 mm too far aft, the cautious side; no overhang entered puts it 12.7 mm
  too far forward, worth 0.01 to 0.09 caliber on the pad, flattering (**Inference**).

## What this suggests

- **State the bias by family** on the solid-motor page: at 98 mm, 0.01 to 0.06 caliber high on AeroTech's standard
  reloads, 0.03 to 0.14 with the enlarged nozzle, 0.03 to 0.30 with a spacer; 0 to 0.04 low on full Cesaroni cases.
- **A parts layout for M1.14f** now has cited masses and stations for both makers; §4's table is its expected effect.
- **Say where a motor's overhang is measured from:** the face its catalog length starts at, not the nozzle exit.
- **Check catalog lengths** against the case's own, and say when a record is over 2 mm off (27 of 60 here).

## Open questions

- **A scale and a knife edge.** Weighing one bare Pro75 or Pro98 case would settle the dealer against the drawings,
  12 to 29% apart. Balancing one loaded and one spent motor would test every CG here.
- Whether AeroTech's hardware weight counts a seal disk, and the N2200's record its spacer; the dry mass of an M2500T
  with the enlarged nozzle (taken as 208 g more); listed masses for the 01770 and 01880 nozzles.

## Sources

Read 2026-12-15. None of the pages read grants a license to reuse its text or drawings: cited here, cached only.

1. AeroTech/RCS instruction sheets, "Hardware Data" tables, under the store's file host,
   <https://d3l66gvjdr7rqw.cloudfront.net/Templates/170652/myimages/>: `75_3840t_l1520_1642720160018.pdf`,
   `98_10240t_m2500_1642720514636.pdf`, `98_15360sw_n2000_1642720558692.pdf` (all 2010) and others.
2. Rouse-Tech, "Technical Information", archived 2015-04-14,
   <https://web.archive.org/web/20150414210634/http://www.rouse-tech.com/images/technical1.png>.
3. Apogee, <https://www.apogeerockets.com/Rocket_Motors/AeroTech_Casings/75mm_Casings>; 98 mm, archived 2024-05-13.
4. RCS assembly drawings, same host: `75-3840_l1520t-p_assy_1648848775633.pdf`,
   `hp 98-10240 (m2500t-p) 'i'_1709829774090.pdf` (2024), `98-15360_n2000w-p_assy_1648897879631.pdf` and others.
5. RCS store, <https://www.rocketmotorparts.com/product/75mm-nozzle-0-485%22-throat>, `98mm-nozzle-0-734%22-throat`.
6. Cesaroni, Pro75 and Pro98 dimension sheets, <http://pro38.com/wp-content/uploads/2024/11/Pro75_dimensions.pdf> and
   `Pro98_dimensions.pdf`.
7. Cesaroni, Pro75 Instructions v5.00, p. 15, and Pro98 Instructions v6.00, p. 12,
   <http://pro38.com/wp-content/uploads/2026/08/CTI-AERO-MAN-109-v5.00-Pro75-Instructions_EN.pdf> and
   `CTI-AERO-MAN-111-v6.00-Pro98-Instructions_EN.pdf`; Pro98 Product Notes v1.6, pp. 1–2. Personal use only.
8. Chris' Rocket Supplies, Pro75, Pro98 and AeroTech hardware pages, archived 2023-02 to 2026-04,
   <https://www.csrocketry.com/rocket-motors/cesaroni/hardware/pro-75.html> and `pro-98.html`.
9. Cesaroni motor pages (48 Pro75, 35 Pro98), for example <https://pro38.com/products/p75-4g/4895l1395-p/>.
10. ThrustCurve.org records of 2026-10-28, bundled at `crates/hpr-motor/data/thrustcurve/`.
