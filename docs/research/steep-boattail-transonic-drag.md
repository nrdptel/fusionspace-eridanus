# Measured drag of steep conical boattails, 12° to 25°, from Mach 0.6 to 1.3

**In short: four reports beyond the drag fixture's six measure the pressure drag of conical boattails of 15° to 25°
from Mach 0.6 to 1.3, jet off or with a stand-in for the jet; none measures 12° to 14°. At 15° and 16° the drag at
Mach 0.9 is 1.31 to 1.72 times its Mach 0.8 value, jet off or on a sting, in four reports from three tunnels; at 20°
it is 1.15 times, after an earlier rise; a 25° boattail, separated above Mach 0.8, rises 1.03 times. No report sees
the flow leave a 15° or 16° cone, and no open, published correlation covers 12° to 25° through Mach 0.8 to 1.0.**
Below Mach 1 the test moves the level more than a degree of angle does: in a boundary layer about 0.1 of the diameter
thick, Compton and Runckel [1] measure 21% to 39% more drag at Mach 0.8 and 0.9 than Cubbage [5] in one of 0.20; a
sting takes 30% to 34% off, and a solid stand-in for the jet a further 25% to 41%. At Mach 1.2 one 15° boattail reads
the same at δ/d 0.1 and 0.19, so HPR Sim's +37% to +51% on Cubbage's 16° rows at Mach 1.2 and 1.28 is an
attached-flow error the thick layer doesn't explain (**Inference**, §6). The one chart correlation [6] is a fit of
Cubbage's data that stops at 16°; ESDU says no data exist from 16° to 30° [9]. **How far to trust it:** values are
read off scanned plots to about ±0.005 in C_D; the 15° and 16° rise holds in four reports, the 20° and 25° findings
rest on one boattail each. It feeds #1827's warning and M1.14c's transonic gaps (four closures and a second angle).

## 1. What HPR Sim does, and the gap

HPR Sim's boattail drag ([aero.md, boattails faster than sound](../physics/aero.md#boattails-faster-than-sound)) is
Niskanen's subsonic rule to Mach 0.8, a straight line to Mach 1, then MIL-HDBK-762's chart of second-order theory for
attached flow, held at its Mach 1.2 value from Mach 1 to 1.2. From 16° to 30° it blends in half-angle to separated
flow, the base drag on the annulus. The fixture (`validation/fixtures/aero/drag-vs-mach.json`, section `boattails`)
holds each boattail's surface pressure drag, C_D on its fore (largest) cross-section, the basis of every value here.
Closure is the base's diameter d_b over the body's d. The steep rows are Cubbage's 16° pair [5] (a third, closure
0.85, has Mach 1.2 only): HPR Sim reads them −30.2% to +60.4% from Mach 0.6 to 0.9 and +26.4% to +54.2% from 1.0 to
1.28. ([ADR-491](../decisions/0491-the-flat-base-held-to-its-measurements.md)'s base has since made the first range −41.4% to +54.7%.) Issue #72 (steep boattails read high) says no cited correction exists; #1827 (P-high) moves its warning to 0.8.

## 2. The four reports

| report | support | δ/d | boattails (closure) | Mach |
|---|---|---|---|---|
| [1] TM X-1960, 1970 | floor strut, no sting | about 0.1 | 15° (0.48, 0.59, 0.67, 0.70); 20° (0.59) | 0.3–1.3 |
| [2] TM X-1517, 1968 | sting, 0.6 d_b | 0.12, 0.17 | 15° (0.67), sting alone or with a solid stand-in | 0.56–1.0 |
| [3] TM X-1785, 1969 | ceiling strut | 0.19 | 15° (0.68), its ejector's exit open, no flow | 0.6–1.47 |
| [4] AFFDL-TR-78-57, 1978 | sting, 0.465 d_b | not stated | 25° (0.72), drag with the base | 0.8–0.95 |

C_D by Mach number; values in brackets are points near Mach 1 that [1] leaves out of its fairing, because shocks off
its strut may strike the model (p. 10). Cubbage's rows are the fixture's, for comparison; his last column is Mach 1.28.

| boattail | report, δ/d | 0.6 | 0.8 | 0.9 | 0.95 | 1.0 | 1.2 | 1.3 | 0.9 over 0.8 |
|---|---|---|---|---|---|---|---|---|---|
| 15°, 0.48 | [1], 0.1 | 0.069 | 0.106 | 0.182 | 0.212 | [0.264] | 0.244 | 0.226 | 1.72 |
| 15°, 0.59 | [1], 0.1 | 0.067 | 0.110 | 0.178 | 0.204 | [0.249] | 0.223 | 0.199 | 1.62 |
| 15°, 0.67 | [1], 0.1 | 0.071 | 0.105 | 0.167 | 0.187 | [0.220] | 0.200 | 0.180 | 1.59 |
| 15°, 0.70 | [1], 0.1 | 0.071 | 0.114 | 0.155 | 0.186 | [0.212] | 0.208 | 0.180 | 1.36 |
| 20°, 0.59 | [1], 0.1 | 0.084 | 0.142 | 0.163 | 0.187 | none | 0.246 | 0.217 | 1.15 |
| 15°, 0.67, sting | [2], 0.12 | none | 0.073 | 0.110 | none | 0.207 | none | none | 1.51 |
| 15°, 0.67, stand-in | [2], 0.12 | none | 0.043 | 0.082 | none | 0.189 | none | none | 1.91 |
| 15°, 0.68 | [3], 0.19 | 0.054 | 0.080 | 0.129 | 0.161 | 0.208 | 0.201 | 0.171 | 1.61 |
| 16°, 0.70 | [5], 0.20 | 0.065 | 0.094 | 0.123 | none | 0.178 | 0.195 | 0.176 | 1.31 |
| 16°, 0.55 | [5], 0.20 | 0.052 | 0.079 | 0.128 | none | 0.22 | 0.212 | 0.203 | 1.62 |
| 25°, 0.72, with base | [4], not stated | none | 0.102 | 0.105 | 0.114 | none | none | none | 1.03 |

- **[1] Compton and Runckel** (Langley 16 ft transonic tunnel), the best new set: nothing passes through the base;
  grit near the nose fixes transition (p. 5); pressure drag is from one row of taps, friction and the nozzle's thin
  rim left out (p. 8), and a balance agrees within 0.005 (p. 11). Values: Fig. 7(a) to (d), pp. 35–38. Drag peaks
  near Mach 1.05 on points it leaves out ([3]: 1.04). Its 3°, 5° and 10° boattails are in the fixture via TN D-6789.
- **[2] Shrewsbury** (Lewis 8 by 6 ft): Fig. 9, p. 15, the short model by its match to Fig. 15; the stand-in is a
  solid cylinder of the base's diameter, a jet at an exit-pressure ratio of 1 (pp. 4–5). It rises from Mach 0.56 (p. 7).
- **[3] Harrington** (Lewis 8 by 6 ft), Fig. 13(a), p. 64: a faired curve without symbols, read to ±0.006. Its δ/d is
  from a stated momentum thickness of 0.0184 d (Fig. 5, p. 21) with a one-seventh-power profile (**Inference**).
- **[4] Calarese and Walterick** (AFFDL's trisonic facility, porous walls): boattail pressure drag plus the base
  outside the sting, unsplit, on the largest section, at 12.4 to 13.4 million on length (Figs. 90, 91, pp. 114–115).
- **Against Cubbage at about the same closure:** [1]'s 15° rows sit 21% (0.70) and 39% (0.59 against 0.55) above his
  16° at Mach 0.8, 26% and 39% at 0.9, and 7% and 5% at 1.2. [3] sits −15% at Mach 0.8, +5% at 0.9, +17% at 1.0 and
  +3% at 1.2 against his 0.70 row. The rise's shape agrees; the level below Mach 1 does not.
- **Set aside:** NASA TN D-2761 (Mach 6 only); RM L55A24a (curved afterbodies); RM L58G25 (Cubbage's 16° with nozzle
  flow, no jet-off rows); RM E54I13 (11° at most); TN D-4821 (10° at most); TN D-7163, D-7795 and D-8335 (circular
  arcs); AEDC-TR-80-27 (jet on); Falanga's free-flight bodies, RM L55F09a and others (7.5°).

## 3. What moves the level

- **A thicker boundary layer, less drag below Mach 1.** [2] measures about 12% less at Mach 0.9 for δ/d 0.17 than
  0.12 (p. 6). The same 15° boattail at closure 0.67 to 0.68 reads 24% and 23% lower at Mach 0.8 and 0.9 in [3] (δ/d
  0.19) than in [1] (about 0.1), the same at Mach 1.2, and 5% lower at 1.3 (**Inference**, two tunnels). In AGARD's
  AG-208, thinning the layer from 0.10 to 0.03 of the diameter raised drag by about 0.01 above the drag-rise Mach
  number on 10°, 15° and 25° models, with little change below it ([7] Part II §A).
- **A sting, less drag.** [2]'s sting (0.6 of the base's diameter) reads 30% to 34% below [1] at Mach 0.8 and 0.9,
  at a similar δ/d; Compton and Runckel blame the sting ([1] p. 10, Fig. 7(d)). Cubbage's model had none: it was held
  from upstream on a support tube, as in his 1956 tests ([5] p. 4), so his lower level is not a sting's.
- **A solid stand-in for the jet, less again:** 25% to 41% below the sting alone at Mach 0.8 and 0.9 ([2]).
- **Tunnels.** The same afterbody models in seven tunnels gave pressure drag that varied from 0.010 to 0.026 at Mach
  0.8 and from 0.017 to 0.065 at 0.9 ([8] §1.4.5); a rule held to one tunnel near Mach 0.9 inherits that spread.
- **Which level a hobby rocket sees.** A flat-plate turbulent layer gives δ/d near 0.22 at the base of a body 15
  diameters long ([cylinder-base-drag](cylinder-base-drag.md) §3, **Inference**), Cubbage's thickness, not [1]'s.

## 4. Where the flow leaves the boattail

- **15° and 16°: attached.** No report sees separation at 15° (δ/d 0.1 to 0.19, Mach 0.56 to 1.3). At Mach 1.3, [1]'s
  steep rows show a strong expansion at the shoulder and a sharp recompression, which reads as attached flow with a
  shock (**Inference**; Fig. 6(c), p. 34). Cubbage finds the flow separating completely between 16° and 30° ([5] p. 8).
- **20°: perhaps partly separated (Inference).** At Mach 0.9, [1]'s 20° pressure row (by Fig. 6(b)'s legend, p. 33)
  peaks at only Cp −0.4 and recovers to −0.13 at the base, against −0.95 and −0.04 for its 15° row. Partial
  separation from about Mach 0.7 to 0.9 would fit the early rise (1.69 times from 0.6 to 0.8) and the flat 1.15 from
  0.8 to 0.9. The report doesn't say.
- **25°: separating at Mach 0.8, separated above.** [4] states incipient separation behind the shoulder at Mach
  0.8, then full separation with no recompression above it (pp. 13–14): behind a short dip the pressures stay nearly
  flat to the base. Mach number then moves the drag little (p. 14): separation flattens the transonic rise.
- **30° and 45°:** Cubbage's are separated at Mach 1.2, where HPR Sim's separated end reads them −2.8% to +6.6% (the
  fixture). ESDU 78041 [9] calls flow fully separated from 30°, has data only below 16°, and none between.
- **No source gives onset against δ/d** for cones. AG-208's 15° nozzle afterbody, measured by its chord angle with a
  smooth fairing, separated already at Mach 0.5 ([7] Part I §D): a curved shape, not a cone.

## 5. Correlations: none reaches 12° to 25° through Mach 0.8 to 1.0

- **Payne, Hartley and Taylor [6]:** charts of conical jet-off boattail drag on the largest section against
  (d_b/d)², 2° to 16°, Mach 0.6 to 1.3 (Fig. 3, pp. 17–22), fitted only to Cubbage [5] and Silhan and Cubbage's
  RM L56K22, with 3°, 5.6°, 8° and 16° used; sources that ran higher were left out as scatter (pp. 6–7). So 10° to
  14° is drawn across a gap, nothing past 16° is given, and there is no δ/d term: the authors found the Reynolds
  number's effect impossible to fix from four reports that conflict (pp. 12–13). Read by pixel against the fixture's
  16° rows it agrees within −7% to +6%, except the 0.55 row at Mach 1.2 (0.235 to 0.246 in two readings, against
  0.212). A fit of the same data, it is no independent check.
- **ESDU** (subscription; public abstracts only [9], [10]): 78041 covers conical boattails jet off from Mach 0.9 to
  1.3 with the gap above; 77020 covers boattail pressure drag from Mach 0.6 to 0.8 at angles to 45°, within 0.015 for
  90% of its data; 96012 covers circular arcs to Mach 1.3. Their data sources aren't public. Cite only.
- **McDrag [11]** fits projectile boattails at Mach 0.9 to 1.1 to Sykes's data, which stop near 10° (**Inference**
  from the fit's range). Carried 2.5 to 3 times past its data, to Cubbage's 16° pair, it reads 89% to 115% high at
  Mach 0.9 and 1.0 (**Inference**; its slopes read by pixel, ±5%).
- **AGARD [7], [8]:** the correlations are for aircraft afterbodies with jets on, or by chord angle with no base;
  none fits a rocket's open base.
- **Handbooks.** MIL-HDBK-762 says no method or data exist for boattail drag below supersonic speeds; it suggests
  carrying supersonic data back to a transonic peak, falling sharply below it ([12] p. 5-47). USAF DATCOM's transonic
  body drag has no boattail term ([13] §4.2.3.1), Missile DATCOM uses a transonic area rule ([14] p. 97), and Hoerner
  gives projectile optima of 5° to 10° and separation past them, but no correlation by angle ([15] p. 16-22).
- **Viscous methods** (Presz, King and Buteau [16]; Wilmoth [17]) need a computed pressure distribution, which HPR
  Sim doesn't make; of eight separation criteria none placed it well on circular arcs behind solid jet simulators [18].

## 6. What the 16° gap is made of (Inference)

- **Faster than sound it is an attached-flow error.** HPR Sim weights Cubbage's 16.09° boattails 0.006 toward
  separation, so its +26% to +54% there is the attached value. Measured drag at Mach 1.0 to 1.2 is 1.26 to 1.87 times
  HPR Sim's separated end (its base rule on the annulus, 0.128 to 0.174 at Mach 1.0), the end that matches Cubbage's
  separated 30° and 45° boattails. A straight blend in angle ending at 30° would match the six readings only with
  onset at 8° for one, 2° to 3.5° for two and no angle at all for three; yet Cubbage's 8° boattail at closure
  0.70 reads −11% to +7% from Mach 1.0 to 1.28 under the attached rule. Moving the onset cannot close the gap.
- **The boundary layer explains part of it below Mach 1, little above.** At Mach 0.8 and 0.9 the thin-layer data of
  [1] run 21% to 39% above Cubbage's, which would shrink HPR Sim's excess there. At Mach 1.2 the same 15° shape reads
  the same at δ/d 0.1 and 0.19 (§3), so the 37% to 51% at Mach 1.2 and 1.28 is the attached rule reading high on so
  steep and short a boattail; the method of characteristics read 9.3° boattails 18% to 20% high (Cortright, Schroeder).

## What this suggests

- **Four closures and a second angle for the fixture (M1.14c).** Add [1]'s 15° rows at closures 0.48, 0.59, 0.67 and
  0.70 and its 20° row, at Mach 0.6, 0.8, 0.9, 0.95, 1.2 and 1.3, with 1.0 to 1.1 marked questionable as the fixture
  already marks TN D-6789's points from the same tunnel; and [3]'s curve from Mach 0.6 to 1.3. Same basis. Expected:
  the transonic statistics gain a second facility for steep boattails, and the 15° rows test §6's split: if it holds,
  HPR Sim reads [1]'s rows high at Mach 1.2 and 1.3 by about as much as Cubbage's.
- **For #1827's warning.** The measured rise to Mach 0.9 is 1.31 to 1.72 times the Mach 0.8 value at 15° and 16°,
  jet off or on a sting (eight boattails in four reports from three tunnels, closures 0.48 to 0.70; 1.91 behind a
  solid stand-in for the jet); 1.15 at 20°; 1.03 at 25°, separated. The rise starts below Mach 0.8: from 0.6 to 0.8
  the drag grows 1.45 to 1.69 times at 15° to 20° ([1], [3], [5]).
- **A boundary-layer term is an idea, not a fix.** Its sign is measured: about 12% less drag at Mach 0.9 for δ/d
  0.12 to 0.17 ([2]), 23% to 24% less at Mach 0.8 and 0.9 for 0.1 to 0.19 ([1] against [3]), none at 1.2. A hobby
  rocket's tail sits near Cubbage's thickness (§3), so his levels are likely the nearer ones for hobby rockets, and
  the gap below Mach 1 is not a test artifact (**Inference**).
- **One fixture row, re-read.** Cubbage's 16° boattail at closure 0.55, Mach 1.2, holds at 0.212 ± 0.018. His two
  models read 0.194 (Fig. 7(h)) and 0.230 (Fig. 8(h)), and should not differ (p. 8); Payne's chart reads 0.235 to
  0.246. The first model's pressures (Fig. 5(f)) give 0.203 to 0.212, so its force may be low (**Inference**).
- **Separation's angles.** The blend's 16° start fits every cone tested (15° and 16° attached) and ESDU's split at
  16°; design advice is warier: under 8° ([12] p. 5-12), 5° to 10° for projectiles ([15]). Its 30° end is later than
  [4]'s 25°, separated above Mach 0.8 at an unstated δ/d; that row can join the fixture once its base share is split.

## Open questions

- Silhan and Cubbage, NACA RM L56K22 (1957), conical and circular-arc boattails from Mach 0.6 to 1.3: not on NTRS
  (searched 2026-12-12); the UNT catalog lists it (<https://mocat.library.unt.edu/catalog/797-9517>), and UNT's
  library refuses scripted fetches, so it needs a browser. Its cones are like [5]'s, tested alongside ([5] p. 2), and
  Payne used its 3° to 16° ones with a solid base ([6] pp. 6–7): it likely adds a closed base, not the missing angles.
- [1]'s 20° pressures at Mach 0.9 need a clearer scan or tabulated values; [4]'s boundary layer is unstated, and
  its boattail's share could come from integrating its plotted pressures.
- Not read: Shrewsbury's TM X-1662 (15° boattails with a simulated wing); Payne's Volumes 3 and 4.
- Not reached: Sykes, RARDE Memorandum 39/70 (projectile boattails); Bergman's correlations (AGARD CP-91-71);
  #72's leads Rubin, Brazzel and Henderson (MICOM RD-TR-70-5) and Maxwell and Shutts (Convair CM-645), with no
  copy or record found; Mair, *Aeronautical Quarterly* 20, 1969 (paywalled); Viswanath's separated afterbodies.
- ESDU's data sources, and whether its 16° and 30° bounds rest on Cubbage, as HPR Sim's do.

## Sources

All read 2026-12-12 and cached under `refs/`, never committed. Cleared for public release: [1]–[6], [11], [12], [14],
[16]–[18]. AGARD's copyright: [7] (with a DTIC release stamp), [8]; cited, not reproduced. [13] is cited from its
cached copy. Cite only: [9], [10] (abstracts of subscription items) and [15], a copyrighted book.

1. W. B. Compton III, J. F. Runckel, NASA TM X-1960, 1970. <https://ntrs.nasa.gov/citations/19700013329>
2. G. D. Shrewsbury, NASA TM X-1517, 1968. <https://ntrs.nasa.gov/citations/19680009768>
3. D. E. Harrington, NASA TM X-1785, 1969. <https://ntrs.nasa.gov/citations/19690017598>
4. W. Calarese, R. E. Walterick, AFFDL-TR-78-57, 1978. <https://archive.org/details/DTIC_ADA061378>
5. J. M. Cubbage Jr., NACA RM L57B21, 1957. <https://ntrs.nasa.gov/citations/19930089627>
6. Payne, Hartley, Taylor, *Afterbody Drag*, Vol. 1, DTNSRDC, 1980. <https://archive.org/details/DTIC_ADA087514>
7. A. Ferri (ed.), AGARD AG-208, 1975 (DTIC ADA018184). <https://archive.org/details/DTIC_ADA018184>
8. AGARD-AR-226, 1986. <http://web.archive.org/web/20240703082013/https://apps.dtic.mil/sti/pdfs/ADA172341.pdf>
9. ESDU 78041, abstract. <https://www.esdu.com/cgi-bin/ps.pl?t=doc&p=esdu_78041f>
10. ESDU 77020 and 96012, abstracts: the address above with `p=esdu_77020b` and `p=esdu_96012b`.
11. R. L. McCoy, "MC DRAG", ARBRL-TR-02293, 1981 (DTIC ADA098110). <https://archive.org/details/DTIC_ADA098110>
12. MIL-HDBK-762(MI), 1990. <https://archive.org/details/MILHDBK762DesignOfAerodynamicallyStabilizedFreeRockets>
13. USAF Stability and Control DATCOM, 1978. <https://archive.org/details/DTIC_ADB072483>
14. W. B. Blake, *Missile DATCOM User's Manual, 1997 Fortran 90 Revision*, AFRL-VA-WP-TR-1998-3009, 1998.
15. S. F. Hoerner, *Fluid-Dynamic Drag*, 1965. <https://archive.org/details/FluidDynamicDragHoerner1965>
16. W. M. Presz, R. W. King, J. D. Buteau, NASA CR-3028, 1978. <https://ntrs.nasa.gov/citations/19780020112>
17. R. G. Wilmoth, NASA TP-1070, 1977. <https://ntrs.nasa.gov/citations/19780005074>
18. W. K. Abeyounis, NASA TP-1226, 1978. <https://ntrs.nasa.gov/citations/19780022109>
