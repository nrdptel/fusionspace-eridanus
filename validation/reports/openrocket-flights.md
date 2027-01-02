# hpr against OpenRocket 24.12's flights of the public designs

Written by `cargo xtask ork-flights` ([M2.2d2][m2-2d2], hpr's flights against OpenRocket's; decision [ADR-069][adr-069]) from OpenRocket 24.12's calm-air flights in `validation/fixtures/ork/openrocket-flights.json` ([M2.2d1][m2-2d1]). OR is OpenRocket. hpr flies each with its tip-off phase off, held straight on the rail: OpenRocket has no such phase. Each metric is taken by the definition hpr holds for OpenRocket 24.12: the apogee is the highest point above the launch position; the largest speed is the peak speed (hpr's up to its apogee, since the flight compared for the climb flies no parachute: its descent is compared apart, under *Descents*); the margin, in calibers, is OpenRocket's stability column at its rod-clearance step, which hpr takes at that step's time and Mach number with the air along the axis. Differences (Δ) are hpr less OpenRocket. Motors are OpenRocket's configuration names, one bracketed group per stage. The explanation is on the [documentation site][site].

[m2-2d2]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2d2
[m2-2d1]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2d1
[m2-2e1]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2e1
[adr-069]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-069-hprs-flights-of-the-public-designs-against-openrockets-2026-09-25
[adr-070]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-070-m22e-split-mass-and-centre-of-mass-first-then-the-corpus-2026-09-25
[site]: https://hpr.fusionspace.co/format/ork.html#the-simulators-flights-against-openrockets

- configurations flown: 54 (3 the record holds are not flown by hpr); apogee more than 5% from OpenRocket's: 7
- fastest: Dual parachute deployment [J570W-P], OpenRocket's largest Mach number 1.147
- apogee, no named cause: 38 scored, median -2.51%, mean absolute 3.96%, from -5.39% to +53.82%
- apogee, reference parachute open before apogee: 15 scored, median -2.63%, mean absolute 4.94%, from -4.23% to +10.73%
- largest speed, no named cause: 53 scored, median -0.80%, mean absolute 1.08%, from -7.45% to +2.87%
- margin at rod clearance, no named cause: 53 scored, median -0.0003 cal, mean absolute 0.0370 cal, from -1.0768 cal to +0.0764 cal
- apogee against OpenRocket's own flights with the named causes removed, over the flights with a named cause, each counting its largest difference from them: 15 scored, median -3.13%, mean absolute 3.06%, from -4.82% to +2.65%
- apogees more than 5% off: 7, 5 with their named causes sized; within 5% of every flight of OpenRocket's without the causes: 5 of 7

hpr's mass and center of mass less OpenRocket's ([M2.2e1][m2-2e1], decision [ADR-070][adr-070]), over the flights not aborted: the masses in per cent of OpenRocket's, the center of mass in OpenRocket's calibers, positive when hpr's is further aft, which shortens the margin by as much.

- mass at launch: 53 compared, median +0.008%, mean absolute 0.024%, from -0.016% to +0.209%
- mass at rod clearance: 53 compared, median +0.012%, mean absolute 0.186%, from -0.030% to +3.257%
- center of mass at rod clearance: 53 compared, median +0.0007 cal, mean absolute 0.0059 cal, from -0.0028 cal to +0.0624 cal

| design | motors | apogee OR (m) | hpr (m) | Δ | max speed OR (m/s) | hpr (m/s) | Δ | max Mach OR | margin OR (cal) | hpr (cal) | Δ (cal) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3D printable nose cone and fins | [A8-3] | 39.0 | 38.7 | -0.77% | 24.85 | 24.82 | -0.13% | 0.073 | 1.139 | 1.139 | -0.0006 |
| 3D printable nose cone and fins | [B6-4] | 112.9 | 110.8 | -1.84% (chute 0.10 s early) | 48.64 | 48.48 | -0.34% | 0.143 | 1.071 | 1.071 | -0.0006 |
| 3D printable nose cone and fins | [C6-3] | 244.5 | 266.8 | +9.12% (chute 2.59 s early) | 83.29 | 82.44 | -1.02% | 0.245 | 0.903 | 0.903 | -0.0003 |
| 3D printable nose cone and fins | [C6-5] | 274.0 | 266.8 | -2.63% (chute 0.59 s early) | 83.29 | 82.44 | -1.02% | 0.245 | 0.903 | 0.903 | -0.0003 |
| 3D printable nose cone and fins | [C6-7] | 274.7 | 266.8 | -2.89% | 83.29 | 82.44 | -1.02% | 0.245 | 0.903 | 0.903 | -0.0003 |
| A simple model rocket | [A8-3] | 51.1 | 50.4 | -1.28% | 29.34 | 29.28 | -0.22% | 0.086 | 2.982 | 2.981 | -0.0008 |
| A simple model rocket | [B4-4] | 136.4 | 132.8 | -2.68% (chute 0.37 s early) | 53.35 | 52.99 | -0.68% | 0.157 | 2.798 | 2.797 | -0.0008 |
| A simple model rocket | [C6-3] | 280.2 | 308.2 | +10.00% (chute 2.99 s early) | 95.43 | 93.89 | -1.61% | 0.281 | 2.492 | 2.492 | -0.0007 |
| A simple model rocket | [C6-5] | 319.1 | 308.2 | -3.42% (chute 0.99 s early) | 95.43 | 93.89 | -1.61% | 0.281 | 2.492 | 2.492 | -0.0007 |
| A simple model rocket | [C6-7] | 322.4 | 308.2 | -4.38% | 95.43 | 93.89 | -1.61% | 0.281 | 2.492 | 2.492 | -0.0007 |
| ARC payload rocket | [None; F50T-9] | 452.2 | 444.0 | -1.81% | 150.32 | 149.73 | -0.39% | 0.442 | 2.672 | 2.673 | +0.0007 |
| Airstart timing | [3× I211W-P, K550W-P] | 1317.5 | 1301.2 | -1.24% | 186.35 | 186.05 | -0.16% | 0.549 | 1.516 | 1.515 | -0.0010 |
| Airstart timing | Airstart @2s | 1296.0 | 1277.7 | -1.42% | 177.64 | 177.09 | -0.31% | 0.524 | 1.496 | 1.495 | -0.0011 |
| Airstart timing | Airstart @1s | 1292.5 | 1276.3 | -1.26% | 190.14 | 189.86 | -0.15% | 0.560 | 1.496 | 1.495 | -0.0011 |
| Airstart timing | airstart @4s | 1303.7 | 1281.4 | -1.71% | 155.76 | 154.73 | -0.66% | 0.460 | 1.496 | 1.495 | -0.0011 |
| Airstart timing | airstart @6s | 1274.2 | 1250.3 | -1.87% | 136.55 | 135.35 | -0.88% | 0.404 | 1.496 | 1.495 | -0.0011 |
| Base drag hack (short-wide) | [C11-5] | 98.8 | 96.8 | -2.04% | 47.25 | 47.01 | -0.51% | 0.139 | 1.044 | 1.048 | +0.0037 |
| Base drag hack (short-wide) | [D12-3] | 199.2 | 212.5 | +6.66% (chute 1.80 s early) | 73.82 | 74.06 | +0.32% | 0.217 | 1.012 | 1.016 | +0.0036 |
| Base drag hack (short-wide) | [E12-4] | 316.3 | 330.3 | +4.41% (chute 1.24 s early) | 91.55 | 94.17 | +2.87% | 0.269 | 0.996 | 1.000 | +0.0037 |
| Chute release | [G40W-7] | 310.0 | 301.7 | -2.68% | 72.18 | 71.60 | -0.80% | 0.212 | 5.521 | 5.520 | -0.0014 |
| Chute release | [G80T-10] | 490.3 | 472.1 | -3.72% | 106.40 | 105.61 | -0.74% | 0.313 | 5.480 | 5.481 | +0.0014 |
| Clustered motors | [4× A8-3] | 58.2 | 57.2 | -1.69% | 32.47 | 32.37 | -0.31% | 0.095 | 1.587 | 1.590 | +0.0032 |
| Clustered motors | [4× B4-4] | 143.0 | 138.5 | -3.12% (chute 0.37 s early) | 57.76 | 57.26 | -0.86% | 0.170 | 1.418 | 1.421 | +0.0031 |
| Clustered motors | [4× C6-3] | 280.0 | 295.5 | +5.56% (chute 2.59 s early) | 98.59 | 96.81 | -1.81% | 0.290 | 1.134 | 1.138 | +0.0033 |
| Clustered motors | [4× C6-5] | 308.0 | 295.5 | -4.07% (chute 0.59 s early) | 98.59 | 96.81 | -1.81% | 0.290 | 1.134 | 1.138 | +0.0033 |
| Clustered motors | [4× C6-7] | 308.6 | 295.5 | -4.23% | 98.59 | 96.81 | -1.81% | 0.290 | 1.134 | 1.138 | +0.0033 |
| Deployable payload | [None; A8-3] | 32.2 | 32.0 | -0.47% | 21.93 | 21.92 | -0.04% | 0.064 | 4.798 | 4.802 | +0.0041 |
| Deployable payload | [None; B4-4] | 96.7 | 95.2 | -1.53% | 41.10 | 40.96 | -0.35% | 0.121 | 4.572 | 4.576 | +0.0038 |
| Deployable payload | [None; C6-3] | 233.2 | 258.2 | +10.73% (chute 2.12 s early) | 77.42 | 76.66 | -0.99% | 0.228 | 4.186 | 4.191 | +0.0045 |
| Deployable payload | [None; C6-5] | 265.3 | 258.2 | -2.66% (chute 0.69 s early) | 77.42 | 76.66 | -0.99% | 0.228 | 4.186 | 4.191 | +0.0045 |
| Deployable payload | [None; C6-7] | 266.6 | 258.2 | -3.13% | 77.42 | 76.66 | -0.99% | 0.228 | 4.186 | 4.191 | +0.0045 |
| Dual parachute deployment | [H669N-P] | 593.1 | 574.3 | -3.17% | 135.42 | 135.27 | -0.11% | 0.398 | 4.460 | 4.446 | -0.0134 |
| Dual parachute deployment | [H242T-P] | 698.4 | 675.2 | -3.32% | 140.98 | 140.40 | -0.41% | 0.415 | 4.317 | 4.306 | -0.0114 |
| Dual parachute deployment | [J570W-P] | 2224.7 | 2116.4 | -4.87% | 388.59 | 381.88 | -1.73% | 1.147 | 3.276 | 3.266 | -0.0097 |
| Dual parachute deployment | [H999N-P] | 897.8 | 864.6 | -3.70% | 190.83 | 190.60 | -0.12% | 0.561 | 4.206 | 4.193 | -0.0133 |
| Dual parachute deployment | [I1299N-P] | 1159.0 | 1115.7 | -3.73% | 242.76 | 242.45 | -0.13% | 0.714 | 3.934 | 3.921 | -0.0130 |
| Dual parachute deployment | [G64W-P] | 227.4 | 224.0 | -1.49% | 58.54 | 58.31 | -0.40% | 0.172 | 4.877 | 4.862 | -0.0151 |
| Parallel booster staging | [I115W-10; 2× E12-0] | 1123.6 | 1088.6 | -3.12% | 210.91 | 208.53 | -1.13% | 0.622 | 2.462 | 2.461 | -0.0013 |
| Parallel booster staging | [I115W-10; None] | 851.8 | 830.9 | -2.45% | 188.89 | 186.97 | -1.02% | 0.557 | 2.910 | 2.907 | -0.0025 |
| Pods--airframes and winglets | [A8-3] | 32.3 | 31.9 | -1.08% | 24.92 | 24.86 | -0.25% | 0.073 | 2.876 | 2.952 | +0.0764 |
| Pods--airframes and winglets | [B6-4] | 90.5 | 88.8 | -1.90% | 45.76 | 45.54 | -0.48% | 0.134 | 2.563 | 2.639 | +0.0757 |
| Pods--airframes and winglets | [C6-5] | 199.7 | 194.6 | -2.57% | 72.08 | 71.17 | -1.27% | 0.212 | 2.281 | 2.357 | +0.0758 |
| Pods--airframes and winglets | [C12-6] | 207.5 | 201.7 | -2.82% | 102.77 | 102.15 | -0.60% | 0.302 | 2.267 | 2.342 | +0.0752 |
| Pods--airframes and winglets | [D16-6] | 245.7 | 238.8 | -2.83% | 127.04 | 126.32 | -0.57% | 0.373 | 2.180 | 2.251 | +0.0706 |
| Pods--powered with recovery deployment | [C6-7; 2× A3-4, B6-0] | n/a | 246.9 | withheld | n/a | 83.66 | withheld | 0.228 | n/a | 2.930 | n/a |
| Pods--powered with recovery deployment | [C6-7; B6-0] | 152.7 | 234.9 | +53.82% (no curve to fly on OpenRocket's drag) | 84.71 | 78.39 | -7.45% (no curve to fly on OpenRocket's drag) | 0.249 | 3.672 | 3.742 | +0.0702 |
| Pods--powered with recovery deployment | [C6-5; None] | 131.0 | 128.4 | -1.97% | 50.57 | 50.10 | -0.93% | 0.149 | 4.777 | 4.846 | +0.0695 |
| Pods--powered with recovery deployment | [None; 2× A10-3, B6-4] | 115.6 | 111.5 | -3.57% | 52.67 | 52.23 | -0.83% | 0.155 | 3.857 | 3.927 | +0.0697 |
| Three stage low power rocket | [A8-5; B6-0; B6-0] | 276.7 | 265.0 | -4.23% (chute 0.45 s early) | 78.37 | 76.92 | -1.85% | 0.230 | 2.873 | 2.815 | -0.0580 |
| Three stage low power rocket | [C6-5; B6-0; B6-0] | 495.7 | 481.1 | -2.96% (chute 1.57 s early) | 119.69 | 116.87 | -2.36% | 0.353 | 2.860 | 2.804 | -0.0561 |
| Three stage low power rocket | [C6-7; C6-0; C6-0] | 689.5 | 652.4 | -5.39% (no curve to fly on OpenRocket's drag) | 129.85 | 125.94 | -3.01% (no curve to fly on OpenRocket's drag) | 0.383 | 2.339 | 2.301 | -0.0387 |
| Tube fin rocket | [D12-7] | 282.8 | 293.5 | +3.78% | 119.42 | 122.49 | +2.57% | 0.351 | 1.871 | 0.795 | -1.0768 |
| Two stage high power rocket | [H148R-0; H148R-0] | 678.5 | 652.2 | -3.87% | 158.96 | 156.20 | -1.73% | 0.468 | 2.173 | 2.171 | -0.0028 |
| Two stage high power rocket | [I59WN-P; I357T-14] | 1384.2 | 1343.8 | -2.92% | 175.88 | 173.60 | -1.30% | 0.519 | 2.166 | 2.167 | +0.0004 |

*Chute s early*: OpenRocket's parachute opened that long before the apogee of the same flight with nothing deployed, which the record also holds; the flight compared for the climb flies no parachute.

The named causes, sized ([M2.2e4][m2-2e4], decision [ADR-073][adr-073]). OpenRocket flew each flight with a named cause again without it. *Nothing deployed*: the same flight with no parachute opening. *Drag settings cleared too*: also with every stated drag coefficient cleared, so each part has the drag of its shape, for a design whose rocket states its own coefficient, which hpr does not apply; a part's and a stage's fly ([ADR-167][adr-167-sized]). Each Δ is hpr's apogee less that flight's, in per cent of it. *Within 5% after*, for an apogee more than 5% off: whether OpenRocket's flight with all its causes taken out is within 5% of hpr's. *hpr on OR's drag, nothing deployed*: where an early parachute, held, still leaves more than 5%, hpr's apogee flown on OpenRocket's drag coefficient along OpenRocket's own flight, nothing deployed in either, and its Δ from OpenRocket's flight with nothing deployed; within 5%, what the parachute leaves is in the drag coefficient, not which drag is right ([ADR-097][adr-097-sized]).

| design | motors | Δ apogee | chute early (s) | OR, nothing deployed (m) | Δ | OR, drag settings cleared too (m) | Δ | within 5% after | hpr on OR's drag, nothing deployed (m) | Δ |
|---|---|---:|---:|---:|---:|---:|---:|---|---:|---:|
| 3D printable nose cone and fins | [B6-4] | -1.84% | 0.10 | 112.9 | -1.84% | n/a | n/a | n/a | n/a | n/a |
| 3D printable nose cone and fins | [C6-3] | +9.12% | 2.59 | 274.7 | -2.89% | n/a | n/a | yes | n/a | n/a |
| 3D printable nose cone and fins | [C6-5] | -2.63% | 0.59 | 274.7 | -2.89% | n/a | n/a | n/a | n/a | n/a |
| A simple model rocket | [B4-4] | -2.68% | 0.37 | 136.6 | -2.82% | n/a | n/a | n/a | n/a | n/a |
| A simple model rocket | [C6-3] | +10.00% | 2.99 | 322.4 | -4.38% | n/a | n/a | yes | n/a | n/a |
| A simple model rocket | [C6-5] | -3.42% | 0.99 | 322.4 | -4.38% | n/a | n/a | n/a | n/a | n/a |
| Base drag hack (short-wide) | [D12-3] | +6.66% | 1.80 | 212.6 | -0.06% | n/a | n/a | yes | n/a | n/a |
| Base drag hack (short-wide) | [E12-4] | +4.41% | 1.24 | 321.8 | +2.65% | n/a | n/a | n/a | n/a | n/a |
| Clustered motors | [4× B4-4] | -3.12% | 0.37 | 143.1 | -3.19% | n/a | n/a | n/a | n/a | n/a |
| Clustered motors | [4× C6-3] | +5.56% | 2.59 | 308.6 | -4.23% | n/a | n/a | yes | n/a | n/a |
| Clustered motors | [4× C6-5] | -4.07% | 0.59 | 308.6 | -4.23% | n/a | n/a | n/a | n/a | n/a |
| Deployable payload | [None; C6-3] | +10.73% | 2.12 | 258.5 | -0.10% | n/a | n/a | yes | n/a | n/a |
| Deployable payload | [None; C6-5] | -2.66% | 0.69 | 266.6 | -3.13% | n/a | n/a | n/a | n/a | n/a |
| Three stage low power rocket | [A8-5; B6-0; B6-0] | -4.23% | 0.45 | 277.1 | -4.36% | n/a | n/a | n/a | n/a | n/a |
| Three stage low power rocket | [C6-5; B6-0; B6-0] | -2.96% | 1.57 | 505.4 | -4.82% | n/a | n/a | n/a | n/a | n/a |

[m2-2e4]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2e4
[adr-073]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-073-each-named-cause-sized-by-openrockets-own-flight-without-it-2026-09-25
[adr-097-sized]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-097-a-cause-in-the-drag-sized-by-hpr-flying-openrockets-drag-2026-09-28
[adr-167-sized]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0167-a-part-s-drag-override-as-openrocket-flies-it.md

At the rod-clearance step, the parts of the margin (m from the nose tip, and kg):

| design | motors | CG OR | CG hpr | CP OR | CP hpr | reference OR | reference hpr | mass OR | mass hpr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 3D printable nose cone and fins | [A8-3] | 0.2323 | 0.2323 | 0.2605 | 0.2605 | 0.0248 | 0.0248 | 0.0721 | 0.0721 |
| 3D printable nose cone and fins | [B6-4] | 0.2340 | 0.2340 | 0.2605 | 0.2605 | 0.0248 | 0.0248 | 0.0739 | 0.0739 |
| 3D printable nose cone and fins | [C6-3] | 0.2381 | 0.2381 | 0.2605 | 0.2605 | 0.0248 | 0.0248 | 0.0787 | 0.0788 |
| 3D printable nose cone and fins | [C6-5] | 0.2381 | 0.2381 | 0.2605 | 0.2605 | 0.0248 | 0.0248 | 0.0787 | 0.0788 |
| 3D printable nose cone and fins | [C6-7] | 0.2381 | 0.2381 | 0.2605 | 0.2605 | 0.0248 | 0.0248 | 0.0787 | 0.0788 |
| A simple model rocket | [A8-3] | 0.2448 | 0.2448 | 0.3193 | 0.3193 | 0.0250 | 0.0250 | 0.0629 | 0.0629 |
| A simple model rocket | [B4-4] | 0.2494 | 0.2494 | 0.3193 | 0.3193 | 0.0250 | 0.0250 | 0.0653 | 0.0653 |
| A simple model rocket | [C6-3] | 0.2570 | 0.2571 | 0.3193 | 0.3193 | 0.0250 | 0.0250 | 0.0696 | 0.0696 |
| A simple model rocket | [C6-5] | 0.2570 | 0.2571 | 0.3193 | 0.3193 | 0.0250 | 0.0250 | 0.0696 | 0.0696 |
| A simple model rocket | [C6-7] | 0.2570 | 0.2571 | 0.3193 | 0.3193 | 0.0250 | 0.0250 | 0.0696 | 0.0696 |
| ARC payload rocket | [None; F50T-9] | 0.6334 | 0.6334 | 0.7839 | 0.7839 | 0.0563 | 0.0563 | 0.3537 | 0.3537 |
| Airstart timing | [3× I211W-P, K550W-P] | 1.2437 | 1.2441 | 1.5390 | 1.5393 | 0.1949 | 0.1949 | 12.6233 | 12.6236 |
| Airstart timing | Airstart @2s | 1.2475 | 1.2479 | 1.5390 | 1.5392 | 0.1949 | 0.1949 | 12.6610 | 12.6614 |
| Airstart timing | Airstart @1s | 1.2475 | 1.2479 | 1.5390 | 1.5392 | 0.1949 | 0.1949 | 12.6610 | 12.6614 |
| Airstart timing | airstart @4s | 1.2475 | 1.2479 | 1.5390 | 1.5392 | 0.1949 | 0.1949 | 12.6610 | 12.6614 |
| Airstart timing | airstart @6s | 1.2475 | 1.2479 | 1.5390 | 1.5392 | 0.1949 | 0.1949 | 12.6610 | 12.6614 |
| Base drag hack (short-wide) | [C11-5] | 0.0841 | 0.0839 | 0.1663 | 0.1663 | 0.0787 | 0.0787 | 0.1521 | 0.1525 |
| Base drag hack (short-wide) | [D12-3] | 0.0866 | 0.0864 | 0.1663 | 0.1663 | 0.0787 | 0.0787 | 0.1592 | 0.1595 |
| Base drag hack (short-wide) | [E12-4] | 0.0878 | 0.0876 | 0.1663 | 0.1663 | 0.0787 | 0.0787 | 0.1751 | 0.1754 |
| Chute release | [G40W-7] | 0.4821 | 0.4822 | 0.8327 | 0.8327 | 0.0635 | 0.0635 | 1.0215 | 1.0217 |
| Chute release | [G80T-10] | 0.4848 | 0.4847 | 0.8328 | 0.8328 | 0.0635 | 0.0635 | 1.0266 | 1.0269 |
| Clustered motors | [4× A8-3] | 0.4338 | 0.4337 | 0.5211 | 0.5212 | 0.0550 | 0.0550 | 0.2292 | 0.2293 |
| Clustered motors | [4× B4-4] | 0.4431 | 0.4430 | 0.5211 | 0.5212 | 0.0550 | 0.0550 | 0.2385 | 0.2386 |
| Clustered motors | [4× C6-3] | 0.4587 | 0.4586 | 0.5211 | 0.5212 | 0.0550 | 0.0550 | 0.2559 | 0.2559 |
| Clustered motors | [4× C6-5] | 0.4587 | 0.4586 | 0.5211 | 0.5212 | 0.0550 | 0.0550 | 0.2559 | 0.2559 |
| Clustered motors | [4× C6-7] | 0.4587 | 0.4586 | 0.5211 | 0.5212 | 0.0550 | 0.0550 | 0.2559 | 0.2559 |
| Deployable payload | [None; A8-3] | 0.2753 | 0.2752 | 0.3952 | 0.3953 | 0.0250 | 0.0250 | 0.0799 | 0.0799 |
| Deployable payload | [None; B4-4] | 0.2809 | 0.2809 | 0.3952 | 0.3953 | 0.0250 | 0.0250 | 0.0823 | 0.0823 |
| Deployable payload | [None; C6-3] | 0.2906 | 0.2905 | 0.3952 | 0.3953 | 0.0250 | 0.0250 | 0.0866 | 0.0866 |
| Deployable payload | [None; C6-5] | 0.2906 | 0.2905 | 0.3952 | 0.3953 | 0.0250 | 0.0250 | 0.0866 | 0.0866 |
| Deployable payload | [None; C6-7] | 0.2906 | 0.2905 | 0.3952 | 0.3953 | 0.0250 | 0.0250 | 0.0866 | 0.0866 |
| Dual parachute deployment | [H669N-P] | 0.9513 | 0.9521 | 1.2039 | 1.2039 | 0.0566 | 0.0566 | 1.5751 | 1.5750 |
| Dual parachute deployment | [H242T-P] | 0.9592 | 0.9599 | 1.2037 | 1.2037 | 0.0566 | 0.0566 | 1.6019 | 1.6019 |
| Dual parachute deployment | [J570W-P] | 1.0184 | 1.0190 | 1.2039 | 1.2040 | 0.0566 | 0.0566 | 2.1821 | 2.1818 |
| Dual parachute deployment | [H999N-P] | 0.9658 | 0.9666 | 1.2040 | 1.2041 | 0.0566 | 0.0566 | 1.6422 | 1.6421 |
| Dual parachute deployment | [I1299N-P] | 0.9813 | 0.9821 | 1.2041 | 1.2042 | 0.0566 | 0.0566 | 1.7253 | 1.7253 |
| Dual parachute deployment | [G64W-P] | 0.9274 | 0.9283 | 1.2037 | 1.2037 | 0.0566 | 0.0566 | 1.4940 | 1.4940 |
| Parallel booster staging | [I115W-10; 2× E12-0] | 0.8363 | 0.8364 | 0.9776 | 0.9776 | 0.0574 | 0.0574 | 1.2902 | 1.2907 |
| Parallel booster staging | [I115W-10; None] | 0.8106 | 0.8107 | 0.9776 | 0.9776 | 0.0574 | 0.0574 | 1.1774 | 1.1781 |
| Pods--airframes and winglets | [A8-3] | 0.2453 | 0.2453 | 0.3421 | 0.3446 | 0.0337 | 0.0337 | 0.0703 | 0.0703 |
| Pods--airframes and winglets | [B6-4] | 0.2558 | 0.2558 | 0.3421 | 0.3446 | 0.0337 | 0.0337 | 0.0750 | 0.0750 |
| Pods--airframes and winglets | [C6-5] | 0.2653 | 0.2653 | 0.3421 | 0.3446 | 0.0337 | 0.0337 | 0.0799 | 0.0799 |
| Pods--airframes and winglets | [C12-6] | 0.2658 | 0.2658 | 0.3421 | 0.3446 | 0.0337 | 0.0337 | 0.0808 | 0.0808 |
| Pods--airframes and winglets | [D16-6] | 0.2687 | 0.2689 | 0.3421 | 0.3446 | 0.0337 | 0.0337 | 0.0826 | 0.0826 |
| Pods--powered with recovery deployment | [C6-7; 2× A3-4, B6-0] | 0.5689 | 0.5690 | 0.6663 | 0.6687 | 0.0340 | 0.0340 | 0.1464 | 0.1464 |
| Pods--powered with recovery deployment | [C6-7; B6-0] | 0.5413 | 0.5413 | 0.6663 | 0.6687 | 0.0340 | 0.0340 | 0.1298 | 0.1298 |
| Pods--powered with recovery deployment | [C6-5; None] | 0.5037 | 0.5037 | 0.6663 | 0.6687 | 0.0340 | 0.0340 | 0.1117 | 0.1117 |
| Pods--powered with recovery deployment | [None; 2× A10-3, B6-4] | 0.5350 | 0.5350 | 0.6663 | 0.6687 | 0.0340 | 0.0340 | 0.1169 | 0.1169 |
| Three stage low power rocket | [A8-5; B6-0; B6-0] | 0.3596 | 0.3612 | 0.4314 | 0.4316 | 0.0250 | 0.0250 | 0.1230 | 0.1253 |
| Three stage low power rocket | [C6-5; B6-0; B6-0] | 0.3599 | 0.3614 | 0.4314 | 0.4316 | 0.0250 | 0.0250 | 0.1296 | 0.1320 |
| Three stage low power rocket | [C6-7; C6-0; C6-0] | 0.3730 | 0.3740 | 0.4314 | 0.4316 | 0.0250 | 0.0250 | 0.1423 | 0.1470 |
| Tube fin rocket | [D12-7] | 0.4503 | 0.4503 | 0.4966 | 0.4700 | 0.0248 | 0.0248 | 0.0744 | 0.0744 |
| Two stage high power rocket | [H148R-0; H148R-0] | 1.3194 | 1.3198 | 1.5403 | 1.5403 | 0.1016 | 0.1016 | 2.4920 | 2.5332 |
| Two stage high power rocket | [I59WN-P; I357T-14] | 1.3203 | 1.3203 | 1.5403 | 1.5404 | 0.1016 | 0.1016 | 2.7492 | 2.7492 |

What hpr's design checks object to, in flights flown anyway as OpenRocket flies them:

| design | motors | findings |
|---|---|---|
| Deployable payload | [None; A8-3] | `[{"aft":true,"component":"f742413d-bf05-4ac6-ab04-0c410feebc08","kind":"shoulder_wider_than_tube","reach_m":0.0115,"room_m":0.0105,"tube":"1465e824-94f8-41f8-8d4d-6708a5e22c78"}]` |
| Deployable payload | [None; B4-4] | `[{"aft":true,"component":"f742413d-bf05-4ac6-ab04-0c410feebc08","kind":"shoulder_wider_than_tube","reach_m":0.0115,"room_m":0.0105,"tube":"1465e824-94f8-41f8-8d4d-6708a5e22c78"}]` |
| Deployable payload | [None; C6-3] | `[{"aft":true,"component":"f742413d-bf05-4ac6-ab04-0c410feebc08","kind":"shoulder_wider_than_tube","reach_m":0.0115,"room_m":0.0105,"tube":"1465e824-94f8-41f8-8d4d-6708a5e22c78"}]` |
| Deployable payload | [None; C6-5] | `[{"aft":true,"component":"f742413d-bf05-4ac6-ab04-0c410feebc08","kind":"shoulder_wider_than_tube","reach_m":0.0115,"room_m":0.0105,"tube":"1465e824-94f8-41f8-8d4d-6708a5e22c78"}]` |
| Deployable payload | [None; C6-7] | `[{"aft":true,"component":"f742413d-bf05-4ac6-ab04-0c410feebc08","kind":"shoulder_wider_than_tube","reach_m":0.0115,"room_m":0.0105,"tube":"1465e824-94f8-41f8-8d4d-6708a5e22c78"}]` |

## Known issues

Issues that bear on hpr's margins in this report, the flights' and the pod probes', each with the flights whose design meets it at the rod-clearance step's Mach number. None of them changes a number here. Each says which way it may err, or that the way is not measured. One more bears on every margin and is not listed: [issue #172](https://github.com/nrdptel/fusionspace-eridanus/issues/172), margins that read high on four private designs, cause unknown (the stability page's [accuracy of the margin][margin-accuracy]).

- [issue #325](https://github.com/nrdptel/fusionspace-eridanus/issues/325): fin sets that share a station, more than 4 fins between them, are each counted alone for fin-fin interference. OpenRocket counts them together (about 0.029 calibers of margin on its pods example), so the margin may read high. **Covers:** Pods--airframes and winglets [A8-3], [B6-4], [C6-5], [C12-6], [D16-6] and Pods--powered with recovery deployment [C6-7; 2× A3-4, B6-0], [C6-7; B6-0], [C6-5; None], [None; 2× A10-3, B6-4].
- [issue #326](https://github.com/nrdptel/fusionspace-eridanus/issues/326): a kinked freeform fin's center of pressure sat 1.6 mm aft of OpenRocket's (about 0.047 calibers of margin on its pods example). Other freeform outlines are unprobed, so the margin may read high. **Covers:** Base drag hack (short-wide) [C11-5], [D12-3], [E12-4], Pods--airframes and winglets [A8-3], [B6-4], [C6-5], [C12-6], [D16-6], Pods--powered with recovery deployment [C6-7; 2× A3-4, B6-0], [C6-7; B6-0], [C6-5; None], [None; 2× A10-3, B6-4] and Three stage low power rocket [A8-5; B6-0; B6-0], [C6-5; B6-0; B6-0], [C6-7; C6-0; C6-0].
- [issue #679](https://github.com/nrdptel/fusionspace-eridanus/issues/679): no measurement of a tube fin's normal force was found, and one weak one of its center of pressure. So HPR Sim's margin may read low or high. Check the design in OpenRocket too, and take the smaller of the two margins as the more cautious figure, not a bound. OpenRocket's tubes lift 1.26 to 1.86 times HPR Sim's. Up to Mach 0.5, OpenRocket puts their center a quarter of their length aft of the leading edge. On long tubes, HPR Sim puts it near the leading edge. On OpenRocket's Tube fin rocket the margin is 0.79 calibers in HPR Sim and 1.87 in OpenRocket, and the center of the longest ring measured, which sits ahead of its leading edge, would give 0.29. A 1997 blower-jet test of four small models measured where tube fins move the center of pressure, and both codes miss it by about as much (#228). Slender-body theory says the body raises the tubes' lift, which HPR Sim leaves out, but rings measured around a body lifted less than alone, and no measurement of tubes beside a body was found (#234). On the Tube fin rocket, HPR Sim's margin may read high by 0.50 calibers or more. Each tube's flow is taken as unchoked up to Mach 0.8, whatever its length, and no source covers tube fins near that speed. Angle of attack, the gaps between the tubes and the body and separation at the lip may choke a tube sooner (#767). Where a tube chokes, the margin may read either way. **Covers:** Tube fin rocket [D12-7].
- [issue #730](https://github.com/nrdptel/fusionspace-eridanus/issues/730): a fin set behind another, as a booster's behind a sustainer's, takes its normal force as if alone, though it flies in the other's downwash. So the margin reads high. Read its low end, given first: there the set behind keeps only 50% of its lift, a low share set from two wind-tunnel tests and theory. They cover few models, so the low end is no bound. On a two-stage tunnel model at low speed, summing as HPR Sim does gave a normal-force slope of 36.6 per radian against 14.8 to 19.2 measured. On the model's fin stations, that puts the center of pressure 1.0 to 2.0 calibers forward of the summed one. The apogee and the rest of the flight still count each set as if alone. **Covers:** Pods--airframes and winglets [A8-3], [B6-4], [C6-5], [C12-6], [D16-6].
- [issue #730](https://github.com/nrdptel/fusionspace-eridanus/issues/730): a fin set behind another, as a booster's behind a sustainer's, takes its normal force as if alone, though it flies in the other's downwash. So the margin reads high. Read its low end, given first: there the set behind keeps only 3% of its lift, a low share set from two wind-tunnel tests and theory. They cover few models, so the low end is no bound. On a two-stage tunnel model at low speed, summing as HPR Sim does gave a normal-force slope of 36.6 per radian against 14.8 to 19.2 measured. On the model's fin stations, that puts the center of pressure 1.0 to 2.0 calibers forward of the summed one. The apogee and the rest of the flight still count each set as if alone. **Covers:** Pods--powered with recovery deployment [C6-7; 2× A3-4, B6-0], [C6-7; B6-0], [C6-5; None], [None; 2× A10-3, B6-4], Three stage low power rocket [A8-5; B6-0; B6-0], [C6-5; B6-0; B6-0], [C6-7; C6-0; C6-0] and Two stage high power rocket [H148R-0; H148R-0], [I59WN-P; I357T-14].
- [issue #1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020): HPR Sim takes a fin set's lift with none carried over onto the body. On 39 of the 42 configurations of OpenRocket's examples checked, that reads the margin low, the safe side. Lift behind the fins, or fins large against the body, can put the rocket's center of pressure aft of where a fin set's carryover acts. Adding the carryover then moves it forward. OpenRocket's Base drag hack example has a tail that widens behind its fins. There, acting at the fins' center of pressure, it lowers the margin 0.015 calibers; acting a quarter of the way back along their root chord, 0.054. That is this project's own arithmetic on one example, a sample and not a bound. A fin set whose root runs past its body's end, as that example's do, warns too. So the margin may read high. **Covers:** Base drag hack (short-wide) [C11-5], [D12-3], [E12-4], Pods--airframes and winglets [A8-3], [B6-4], [C6-5], [C12-6], [D16-6], Pods--powered with recovery deployment [C6-7; 2× A3-4, B6-0], [C6-7; B6-0], [C6-5; None], [None; 2× A10-3, B6-4], Three stage low power rocket [A8-5; B6-0; B6-0], [C6-5; B6-0; B6-0], [C6-7; C6-0; C6-0], Two stage high power rocket [H148R-0; H148R-0], [I59WN-P; I357T-14], the pod probe pods-motors-2 [2× H128W-0] and the pod probe pods-winglets-2 [H128W-0].

[margin-accuracy]: https://hpr.fusionspace.co/stability-for-certification.html#accuracy-of-the-margin

## Descents

Each configuration flown again with the file's parachutes and streamers, as `hpr::ork::recovery` maps them and OpenRocket flies them (decision [ADR-153][adr-153]): the drag of the open devices only, each opening at once. A flight hpr separates is compared by the part that keeps the nose, the branch OpenRocket's record keeps; one OpenRocket separates where hpr does not is not compared. Each deployment is matched to OpenRocket's in time order; the landing is where hpr's center of mass comes back through the height it started at, OpenRocket's zero. The targets, set before measuring: each deployment within 0.1 s of OpenRocket's or 2% of its time, whichever is larger; the landing speed and the flight time within 5%. A deployment timed from the apogee or a height carries the apogee's difference in it, and OpenRocket opens a device set to a height at the end of its step, below that height. One on a motor's ejection charge opens sooner in hpr by the tail of the motor's thrust curve: OpenRocket runs the delay from the curve's last point, and hpr from where the thrust falls to 5% of its peak, as NFPA 1125 does (decision [ADR-488][adr-488]). The *left* column is the difference less those three, computed from the record and hpr's flight. Times are seconds from launch, OpenRocket's then hpr's.

[adr-153]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0153-a-orks-recovery-flown-as-openrocket-flies-it.md
[adr-488]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0488-a-delay-from-the-burns-end-and-a-canopy-filled-over-a-distance.md

- descents compared: 53; not compared: OpenRocket's flight is aborted or does not land: 1
- 53 with no named cause for the apogee but an early parachute: landing speed median +0.01%, mean absolute 0.01%, from +0.00% to +0.12%; flight time median -1.64%, mean absolute 3.30%, from -5.14% to +65.02%; every deployment within its target in 43; meeting every target 41, and 50 once each deployment that misses is held by what is left of it

| design | motors | deployments, OR / hpr (s) | left (s) | landing speed OR (m/s) | hpr | Δ | flight time OR (s) | hpr | Δ | targets |
|---|---|---|---|---:|---:|---:|---:|---:|---:|---|
| 3D printable nose cone and fins | [A8-3] | 3.73 / 3.70 | -0.00 | 4.32 | 4.32 | +0.01% | 12.2 | 12.1 | -0.86% | met |
| 3D printable nose cone and fins | [B6-4] | 4.86 / 4.85 | -0.00 | 4.31 | 4.31 | +0.01% | 31.3 | 30.8 | -1.57% | met |
| 3D printable nose cone and fins | [C6-3] | 4.86 / 4.85 | -0.00 | 4.30 | 4.30 | +0.01% | 62.2 | 61.2 | -1.64% | met |
| 3D printable nose cone and fins | [C6-5] | 6.86 / 6.85 | -0.00 | 4.30 | 4.30 | +0.01% | 70.8 | 69.1 | -2.44% | met |
| 3D printable nose cone and fins | [C6-7] | 8.86 / 8.85 | -0.00 | 4.30 | 4.30 | +0.01% | 69.9 | 67.8 | -2.97% | met |
| A simple model rocket | [A8-3] | 3.73 / 3.70 | -0.00 | 4.16 | 4.16 | +0.01% | 16.0 | 15.8 | -0.95% | met |
| A simple model rocket | [B4-4] | 5.03 / 5.02 | -0.00 | 4.16 | 4.16 | +0.01% | 38.3 | 37.4 | -2.34% | met |
| A simple model rocket | [C6-3] | 4.86 / 4.85 | -0.00 | 4.14 | 4.14 | +0.01% | 73.0 | 71.1 | -2.55% | met |
| A simple model rocket | [C6-5] | 6.86 / 6.85 | -0.00 | 4.14 | 4.14 | +0.01% | 84.1 | 81.2 | -3.54% | met |
| A simple model rocket | [C6-7] | 8.86 / 8.85 | -0.00 | 4.14 | 4.14 | +0.01% | 84.8 | 81.0 | -4.54% | met |
| ARC payload rocket | [None; F50T-9] | 10.43 / 10.26 | – | 4.27 | 4.27 | +0.00% | 110.1 | 107.6 | -2.33% | met |
| Airstart timing | [3× I211W-P, K550W-P] | 15.66 / 15.47; 58.74 / 57.66 | -0.00; +0.09 | 4.95 | 4.95 | +0.01% | 92.5 | 93.6 | +1.19% | met |
| Airstart timing | Airstart @2s | 16.54 / 16.36; 58.60 / 57.72 | -0.00; +0.13 | 4.95 | 4.95 | +0.01% | 93.9 | 93.7 | -0.26% | met |
| Airstart timing | Airstart @1s | 16.01 / 15.83; 58.06 / 57.15 | -0.00; +0.13 | 4.95 | 4.95 | +0.01% | 92.7 | 93.1 | +0.42% | met |
| Airstart timing | airstart @4s | 17.76 / 17.54; 59.89 / 59.03 | -0.00; +0.11 | 4.95 | 4.95 | +0.01% | 96.2 | 95.0 | -1.24% | met |
| Airstart timing | airstart @6s | 18.91 / 18.69; 60.05 / 59.09 | -0.00; +0.11 | 4.95 | 4.95 | +0.01% | 96.1 | 95.0 | -1.11% | met |
| Base drag hack (short-wide) | [C11-5] | 5.81 / 5.80 | -0.00 | 4.22 | 4.22 | +0.11% | 27.5 | 26.7 | -2.73% | met |
| Base drag hack (short-wide) | [D12-3] | 4.65 / 4.64 | -0.00 | 4.19 | 4.20 | +0.12% | 52.7 | 52.8 | +0.17% | met |
| Base drag hack (short-wide) | [E12-4] | 6.44 / 6.43 | -0.00 | 4.23 | 4.23 | +0.11% | 81.4 | 83.3 | +2.26% | met |
| Chute release | [G40W-7] | 9.30 / 9.13; 20.51 / 19.76 (misses) | -0.00; +0.11 | 4.75 | 4.75 | +0.02% | 51.8 | 51.3 | -1.05% | met once sized |
| Chute release | [G80T-10] | 11.81 / 11.71; 34.31 / 32.69 (misses) | -0.00; -0.09 | 4.74 | 4.74 | +0.02% | 66.0 | 64.2 | -2.65% | met once sized |
| Clustered motors | [4× A8-3] | 3.73 / 3.70 | -0.00 | 5.95 | 5.95 | +0.02% | 13.8 | 13.6 | -1.10% | met |
| Clustered motors | [4× B4-4] | 5.03 / 5.02 | -0.00 | 5.94 | 5.94 | +0.02% | 29.7 | 28.9 | -2.62% | met |
| Clustered motors | [4× C6-3] | 4.86 / 4.85 | -0.00 | 5.91 | 5.91 | +0.02% | 53.1 | 51.8 | -2.49% | met |
| Clustered motors | [4× C6-5] | 6.86 / 6.85 | -0.00 | 5.91 | 5.91 | +0.02% | 59.4 | 57.3 | -3.65% | met |
| Clustered motors | [4× C6-7] | 8.86 / 8.85 | -0.00 | 5.91 | 5.91 | +0.02% | 58.9 | 56.1 | -4.74% | met |
| Deployable payload | [None; A8-3] | 3.73 / 3.70 | – | 3.95 | 3.95 | +0.00% | 10.8 | 10.8 | -0.30% | met |
| Deployable payload | [None; B4-4] | 5.03 / 5.02 | – | 3.95 | 3.95 | +0.00% | 29.4 | 29.0 | -1.26% | met |
| Deployable payload | [None; C6-3] | 4.86 / 4.85 | – | 3.95 | 3.95 | +0.00% | 64.4 | 63.3 | -1.64% | met |
| Deployable payload | [None; C6-5] | 6.86 / 6.85 | – | 3.95 | 3.95 | +0.00% | 74.2 | 72.4 | -2.51% | met |
| Deployable payload | [None; C6-7] | 8.86 / 8.85 | – | 3.95 | 3.95 | +0.00% | 73.7 | 71.1 | -3.50% | met |
| Dual parachute deployment | [H669N-P] | 10.35 / 10.11 (misses); 30.82 / 29.57 (misses) | -0.00; +0.15 | 4.18 | 4.18 | +0.00% | 64.8 | 65.2 | +0.72% | met once sized |
| Dual parachute deployment | [H242T-P] | 11.47 / 11.20 (misses); 36.40 / 34.90 (misses) | -0.00; +0.19 | 4.18 | 4.18 | +0.00% | 70.2 | 70.6 | +0.60% | met once sized |
| Dual parachute deployment | [J570W-P] | 17.40 / 16.85 (misses); 98.79 / 93.94 (misses) | -0.00; +0.36 | 4.43 | 4.43 | +0.00% | 130.1 | 127.6 | -1.94% | met once sized |
| Dual parachute deployment | [H999N-P] | 12.20 / 11.91 (misses); 44.86 / 43.10 (misses) | -0.00; +0.16 | 4.23 | 4.23 | +0.00% | 79.3 | 78.4 | -1.12% | met once sized |
| Dual parachute deployment | [I1299N-P] | 13.51 / 13.12 (misses); 56.15 / 53.96 (misses) | -0.00; +0.17 | 4.28 | 4.29 | +0.00% | 89.9 | 88.8 | -1.30% | met once sized |
| Dual parachute deployment | [G64W-P] | 7.34 / 7.27; 12.52 / 11.99 (misses) | -0.00; +0.26 | 4.09 | 4.09 | +0.00% | 47.1 | 48.5 | +2.90% | missed |
| Parallel booster staging | [I115W-10; 2× E12-0] | 13.51 / 13.48 | -0.00 | 5.17 | 5.17 | +0.00% | 224.9 | 218.0 | -3.04% | met |
| Parallel booster staging | [I115W-10; None] | 13.51 / 13.48 | -0.00 | 5.40 | 5.40 | +0.00% | 163.4 | 158.7 | -2.85% | met |
| Pods--airframes and winglets | [A8-3] | 3.53 / 3.53 | -0.00 | 4.34 | 4.34 | +0.01% | 10.3 | 10.1 | -1.59% | met |
| Pods--airframes and winglets | [B6-4] | 4.86 / 4.85 | -0.00 | 4.42 | 4.42 | +0.01% | 25.0 | 24.5 | -1.92% | met |
| Pods--airframes and winglets | [C6-5] | 6.86 / 6.85 | -0.00 | 4.41 | 4.41 | +0.01% | 51.4 | 50.1 | -2.63% | met |
| Pods--airframes and winglets | [C12-6] | 6.89 / 6.84 | -0.00 | 4.44 | 4.44 | +0.01% | 51.9 | 50.5 | -2.79% | met |
| Pods--airframes and winglets | [D16-6] | 6.84 / 6.79 | -0.00 | 4.44 | 4.44 | +0.01% | 61.0 | 59.2 | -2.87% | met |
| Pods--powered with recovery deployment | [C6-7; B6-0] | 9.72 / 9.71 | -0.00 | 4.53 | 4.54 | +0.00% | 33.4 | 55.1 | +65.02% | missed |
| Pods--powered with recovery deployment | [C6-5; None] | 6.86 / 6.85 | -0.00 | 5.28 | 5.28 | +0.00% | 29.8 | 29.6 | -0.51% | met |
| Pods--powered with recovery deployment | [None; 2× A10-3, B6-4] | 5.35 / 5.35; 5.35 / 5.35 | –; – | 4.55 | 4.55 | +0.00% | 30.2 | 29.4 | -2.68% | met |
| Three stage low power rocket | [A8-5; B6-0; B6-0] | 7.45 / 7.42 | -0.00 | 4.16 | 4.16 | +0.01% | 74.1 | 71.3 | -3.85% | met |
| Three stage low power rocket | [C6-5; B6-0; B6-0] | 8.57 / 8.57 | -0.00 | 4.13 | 4.13 | +0.01% | 127.9 | 123.0 | -3.83% | met |
| Three stage low power rocket | [C6-7; C6-0; C6-0] | 12.58 / 12.57 | -0.00 | 4.13 | 4.13 | +0.01% | 176.7 | 167.6 | -5.14% | missed |
| Tube fin rocket | [D12-7] | 8.65 / 8.64 | -0.00 | 3.89 | 3.89 | +0.00% | 75.5 | 77.5 | +2.61% | met |
| Two stage high power rocket | [H148R-0; H148R-0] | 10.98 / 10.81; 40.25 / 38.30 (misses) | -0.00; +0.11 | 5.94 | 5.94 | +0.00% | 63.9 | 63.3 | -1.02% | met once sized |
| Two stage high power rocket | [I59WN-P; I357T-14] | 16.26 / 16.00; 79.95 / 77.38 (misses) | -0.00; +0.17 | 6.06 | 6.06 | +0.00% | 103.2 | 101.9 | -1.30% | met once sized |

## Separations with nothing left to burn

A configuration whose stack comes apart with nothing ahead of the split left to burn, such as a payload dropped at its booster's ejection charge, flies its climb whole in the first table. Flown again with its devices, each part flies on from the split as a point with only its own devices' drag, as OpenRocket flies a descent, and only when the part that keeps the nose has a device of its own open by then (decision [ADR-165][adr-165]). OpenRocket's record holds that part's branch, so its apogee is compared here, from where each tool's flight starts, and its descent in the table above. *Coasting*: the same part flown on from the split with no drag until its own apogee, the flight `hpr sim` refuses, against OpenRocket's flight of the configuration with no device deployed, where the part flies on its own airframe; shown where OpenRocket's split came before its apogee.

[adr-165]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0165-an-unpowered-separation-in-hpr-sim.md

| design | motors | split, OR / hpr (s) | before OR's apogee | apogee OR (m) | hpr | Δ | coasting: OR, nothing deployed (m) | hpr, no drag | Δ |
|---|---|---|---|---:|---:|---:|---:|---:|---:|
| ARC payload rocket | [None; F50T-9] | 10.43 / 10.26 | no | 452.2 | 444.0 | -1.81% | – | – | – |
| Deployable payload | [None; A8-3] | 3.73 / 3.70 | no | 32.2 | 32.0 | -0.47% | – | – | – |
| Deployable payload | [None; B4-4] | 5.03 / 5.02 | no | 96.7 | 95.2 | -1.53% | – | – | – |
| Deployable payload | [None; C6-3] | 4.86 / 4.85 | yes | 233.2 | 228.7 | -1.94% | 258.5 | 261.4 | +1.14% |
| Deployable payload | [None; C6-5] | 6.86 / 6.85 | yes | 265.3 | 257.7 | -2.84% | 266.6 | 258.4 | -3.07% |
| Deployable payload | [None; C6-7] | 8.86 / 8.85 | no | 266.6 | 258.2 | -3.13% | – | – | – |

## Flights OpenRocket aborted

OpenRocket stops a flight it can't carry on, such as a stage that tumbles while its motor still burns, and its record then has no apogee, so the first table withholds the comparison. Up to the abort the record is a flight like any other: hpr's height above its start and its speed are compared at OpenRocket's separation (OpenRocket's row just after it, and hpr's sample at its separation event, the whole stack's center of mass at the split) and at OpenRocket's last row, and are met within 5% of OpenRocket's with the separation at the same time (decision [ADR-172][adr-172]). *Turns over*: when hpr's angle of attack first passes 90°.

[adr-172]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0172-a-stage-s-first-burnout.md

| design | motors | OR's cause | split, OR / hpr (s) | height at split, OR / hpr (m) | Δ | speed at split, OR / hpr (m/s) | Δ | last row (s) | height, OR / hpr (m) | Δ | speed, OR / hpr (m/s) | Δ | hpr turns over (s) | met |
|---|---|---|---|---|---:|---|---:|---:|---|---:|---|---:|---:|---|
| Pods--powered with recovery deployment | [C6-7; 2× A3-4, B6-0] | Stage began to tumble under thrust. | 0.86 / 0.86 | 22.44 / 22.15 | -1.30% | 46.08 / 45.80 | -0.60% | 1.81 | 85.0 / 83.3 | -1.96% | 76.8 / 78.3 | +1.94% | n/a | met |

## Parts dropped still burning

A stage whose motors sit in several mounts separates at its first burnout, as OpenRocket's does, and drops its other motors still burning (decision [ADR-172][adr-172]). The part flies as a point with no thrust, so its flight leaves out what they had left; the sustainer's flight, compared above, is not touched by it.

- Pods--powered with recovery deployment [C6-7; 2× A3-4, B6-0]: part 1 drops at 0.860 s with 0.509 N·s of its motors' impulse left

Configurations OpenRocket flew that hpr does not fly yet:

| design | motors | why |
|---|---|---|
| demo-payload-separation | [None; F50T-8] | a curve found by name, which OpenRocket may not fly |
| Simulation extensions | [2800CC172L-L540-P] | a motor with no curve |
| Simulation scripting | [2800CC172L-L540-P] | a motor with no curve |

## Pod probes

Small designs written to test pods ([M1.13c2][m1-13c2]), not counted among the designs above: one airframe on an AeroTech H128W, carrying pods of bodies, fins, a tail cone, winglets or motors, and once with none (`pods-none`, first). *Pods' change* is the apogee's and the margin's change from `pods-none` in each code. `pods-motors-2` flies an H128W in each of its two pods and none in the airframe, with 0.35 kg of nose ballast, not 0.15, so its change is not its pods' alone.

[m1-13c2]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m1-13c2

| probe | apogee OR (m) | hpr (m) | Δ | pods' change OR | hpr | max speed OR (m/s) | hpr (m/s) | Δ | max Mach OR | margin OR (cal) | hpr (cal) | pods' change OR (cal) | hpr (cal) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pods-none | 776.1 | 770.7 | -0.70% | +0.00% | +0.00% | 254.00 | 254.81 | +0.32% | 0.747 | 2.757 | 2.759 | +0.0000 | +0.0000 |
| pods-bodies-3 | 663.3 | 654.6 | -1.32% | -14.53% | -15.07% | 226.17 | 226.35 | +0.08% | 0.665 | 2.360 | 2.362 | -0.3970 | -0.3971 |
| pods-fins-2 | 613.7 | 606.6 | -1.15% | -20.93% | -21.29% | 220.78 | 220.84 | +0.03% | 0.650 | 2.653 | 2.654 | -0.1040 | -0.1042 |
| pods-fins-tail-4 | 533.3 | 530.7 | -0.49% | -31.28% | -31.14% | 202.24 | 202.42 | +0.09% | 0.595 | 2.470 | 2.471 | -0.2872 | -0.2875 |
| pods-motors-2 | 876.9 | 869.3 | -0.86% | +12.98% | +12.79% | 274.13 | 275.05 | +0.34% | 0.807 | 2.990 | 2.991 | +0.2326 | +0.2322 |
| pods-winglets-2 | 699.8 | 694.3 | -0.78% | -9.84% | -9.92% | 242.07 | 242.53 | +0.19% | 0.712 | 2.622 | 2.623 | -0.1357 | -0.1359 |

## Tilted-rod probes

The pod probes' airframe with no pods, launched from a 1 m rod tilted from the vertical toward a compass bearing ([M2.2e5][m2-2e5]), in calm air, and not counted among the designs above:

- `pods-none`, first, is the same airframe from OpenRocket's default vertical rod: the control. Its bearing means nothing: from a vertical rod both codes' rockets drift about 0.4 m west, from Earth's rotation.
- *Rod's change* is the apogee's change from `pods-none` in each code.
- *At apogee* is where the rocket is then, meters east and north of where it started, and *bearing* the direction of that place from the pad, clockwise from north: a rod read the wrong way round would send hpr's rocket another way than OpenRocket's.
- *α OR* is the angle of attack OpenRocket's rocket has at its rod-clearance row, which grows with the tilt, where hpr's margin is taken at none; *at OR's α* is hpr's margin at OpenRocket's angle, which says how much of the margins' difference that accounts for.

[m2-2e5]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2e5

| probe | rod | apogee OR (m) | hpr (m) | Δ | rod's change OR | hpr | max speed OR (m/s) | hpr (m/s) | Δ | α OR (°) | margin OR (cal) | hpr (cal) | at OR's α (cal) | at apogee OR (E, N m) | hpr (E, N m) | bearing OR | hpr |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| pods-none | vertical | 776.1 | 770.7 | -0.70% | +0.00% | +0.00% | 254.00 | 254.81 | +0.32% | 0.000 | 2.757 | 2.759 | 2.759 | -0.4, 0.0 | -0.4, 0.0 | 270.6° | 270.0° |
| rod-10-east | 10° toward 90° (east) | 755.9 | 751.4 | -0.60% | -2.60% | -2.51% | 254.09 | 254.91 | +0.32% | 0.116 | 2.749 | 2.759 | 2.756 | 195.0, 0.0 | 190.7, 0.0 | 90.0° | 90.0° |
| rod-10-southwest | 10° toward 225° (south-west) | 755.9 | 751.2 | -0.62% | -2.60% | -2.53% | 254.10 | 254.91 | +0.32% | 0.116 | 2.749 | 2.759 | 2.756 | -138.5, -138.1 | -135.6, -135.1 | 225.1° | 225.1° |
| rod-20-east | 20° toward 90° (east) | 697.8 | 695.4 | -0.35% | -10.09% | -9.77% | 254.38 | 255.21 | +0.33% | 0.228 | 2.742 | 2.759 | 2.753 | 370.6, 0.1 | 363.0, -0.1 | 90.0° | 90.0° |
| rod-5-north | 5° toward 0° (north) | 771.1 | 765.9 | -0.68% | -0.65% | -0.62% | 254.02 | 254.84 | +0.32% | 0.058 | 2.753 | 2.759 | 2.757 | -0.4, 99.2 | -0.4, 96.7 | 359.8° | 359.8° |
