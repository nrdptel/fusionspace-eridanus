# What a rocket built a little off flies

Written by `cargo xtask asymmetries`; do not edit. What it measures and how far to trust it: [a rocket built a little off](../../docs/physics/asymmetries.md).

On RocketPy's normal force, 58 of 65 flights are inside every bar. On HPR Sim's own normal force, which is reported and not held, 55 of 65 are.

The bar on each move is 5% of RocketPy's move, or 0.1% of the apogee where that is larger. It was set before HPR Sim flew any of these flights.

**Past a bar: 13 moves, 13 of them traced.** A turned fin differs between the two codes in two known ways:

- **Its push.** RocketPy's normal force is the drawn rocket's. A turned fin still pushes with HPR Sim's own slope, which is not RocketPy's on a fin with an airfoil or near the speed of sound ([one fin's force](#one-fins-force)).
- **Its spin.** RocketPy flies a rocket's fins one by one to turn one of them. Such a fin damps a spin at one point, not along its span, and takes the body's factor for a cant's push, not the larger one Barrowman gives a spin. So the rocket spins faster than Barrowman's damping lets it, and the push is spread round sooner.

Each is flown again with both differences taken away: HPR Sim on RocketPy's slope for the fin, against RocketPy with Barrowman's damping where one fin is turned. Fins turned all to one side don't spin the rocket, so there RocketPy's flight is the same one. A miss is traced when that pair is inside every bar. Of all 26 such pairs, a miss's or not, 26 are inside every bar, and the largest difference is 0.48 of its bar. What is left isn't nothing. HPR Sim's change in the apogee's height less RocketPy's is -1.84 to -0.02 m, always lower in HPR Sim, and why isn't known.

| rocket | error | move past its bar | traced |
|---|---|---|---|
| juno-iii | fins turned up to 0.25°, all to one side | apogee point | yes |
| juno-iii | fins turned up to 0.25°, all to one side | landing point | yes |
| prometheus-2022-generic-motor | fins turned up to 0.25°, all to one side | apogee height | yes |
| prometheus-2022-generic-motor | fins turned up to 0.25°, all to one side | apogee point | yes |
| prometheus-2022-generic-motor | fins turned up to 0.25°, all to one side | landing point | yes |
| calisto-getting-started-motor-at-minus-1.255 | one fin turned 0.25° | landing point | yes |
| bella-lui | one fin turned 0.25° | apogee point | yes |
| bella-lui | one fin turned 0.25° | landing point | yes |
| cavour | one fin turned 0.25° | landing point | yes |
| erebus-11 | one fin turned 0.25° | apogee point | yes |
| erebus-11 | one fin turned 0.25° | landing point | yes |
| prometheus-2022-generic-motor | one fin turned 0.25° | apogee point | yes |
| prometheus-2022-generic-motor | one fin turned 0.25° | landing point | yes |

## What each error moves

In HPR Sim, on its own normal force, over the thirteen rockets: the middle one, and the least to the most.

| error | turn of the path at burnout | landing point's move, share of the apogee | landing point's move | apogee's change |
|---|---|---|---|---|
| thrust line 1 mm (0.04 in) off the axis | 1.09° (0.36 to 2.99°) | 5.0% (1.3 to 8.2%) | 110 m (15 to 312 m) | 0.20% (-0.11 to 1.47%) |
| thrust tilted 0.1° off the axis | 1.50° (0.77 to 3.59°) | 6.8% (2.7 to 12.1%) | 135 m (41 to 376 m) | 0.20% (-0.36 to 1.70%) |
| center of gravity 1 mm (0.04 in) off the axis | 1.04° (0.35 to 2.90°) | 4.6% (1.2 to 7.5%) | 102 m (14 to 283 m) | -0.23% (-1.80 to 0.00%) |
| fins turned up to 0.25°, all to one side | 1.22° (0.41 to 2.36°) | 6.0% (2.5 to 13.0%) | 165 m (21 to 366 m) | -0.67% (-1.58 to -0.04%) |
| one fin turned 0.25° | 0.30° (0.20 to 0.62°) | 1.3% (0.6 to 2.1%) | 30 m (8 to 56 m) | -0.13% (-0.39 to -0.01%) |

## Against RocketPy

The largest difference from RocketPy's move, as a share of its bar, over the thirteen rockets. The last column is the landing's, as a share of the move and not of the bar.

| error | normal force | flights inside every bar | apogee height, share of its bar | apogee point, share of its bar | landing point, share of its bar | landing point, share of the move |
|---|---|---:|---:|---:|---:|---:|
| thrust line 1 mm (0.04 in) off the axis | RocketPy's | 13 of 13 | 0.10 | 0.06 | 0.11 | 0.6% |
| thrust line 1 mm (0.04 in) off the axis | HPR Sim's own | 12 of 13 | 0.33 | **1.17** | **1.17** | 5.9% |
| thrust tilted 0.1° off the axis | RocketPy's | 13 of 13 | 0.27 | 0.12 | 0.17 | 0.9% |
| thrust tilted 0.1° off the axis | HPR Sim's own | 12 of 13 | 0.48 | **1.14** | **1.14** | 5.7% |
| center of gravity 1 mm (0.04 in) off the axis | RocketPy's | 13 of 13 | 0.11 | 0.09 | 0.13 | 0.7% |
| center of gravity 1 mm (0.04 in) off the axis | HPR Sim's own | 12 of 13 | 0.39 | **1.05** | **1.02** | 5.1% |
| fins turned up to 0.25°, all to one side | RocketPy's | 11 of 13 | **1.69** | **1.20** | **1.22** | 6.1% |
| fins turned up to 0.25°, all to one side | HPR Sim's own | 13 of 13 | 0.56 | 0.70 | 0.93 | 4.7% |
| one fin turned 0.25° | RocketPy's | 8 of 13 | 0.44 | **1.55** | **2.14** | 15.5% |
| one fin turned 0.25° | HPR Sim's own | 6 of 13 | 0.35 | **1.55** | **2.81** | 20.7% |

## What the bars can tell

Where 0.1% of the apogee sets the bar, it is looser than 5% of the move. Where RocketPy's move is smaller than that share, leaving the error out would pass. Each count is of the thirteen rockets.

| error | apogee height: bars the apogee's share sets | apogee height: moves smaller than it | apogee point: bars the apogee's share sets | apogee point: moves smaller than it | landing point: bars the apogee's share sets | landing point: moves smaller than it |
|---|---:|---:|---:|---:|---:|---:|
| thrust line 1 mm (0.04 in) off the axis | 13 | 2 | 3 | 0 | 2 | 0 |
| thrust tilted 0.1° off the axis | 13 | 2 | 0 | 0 | 0 | 0 |
| center of gravity 1 mm (0.04 in) off the axis | 13 | 2 | 4 | 0 | 2 | 0 |
| fins turned up to 0.25°, all to one side | 13 | 2 | 1 | 0 | 0 | 0 |
| one fin turned 0.25° | 13 | 5 | 13 | 0 | 13 | 0 |

## Every flight

Each move is RocketPy's, then HPR Sim's on RocketPy's normal force, then HPR Sim's on its own. A point's move is east, north. A move past its bar is in bold; only the middle figure is held to it.

### Thrust line 1 mm (0.04 in) off the axis

| rocket | apogee height, m | apogee point, m | landing point, m | turn at burnout, ° | roll rate at burnout, rad/s |
|---|---|---|---|---|---|
| calisto-getting-started-motor-at-minus-1.255 | +7.2; +7.1; +7.2 | -86.6, -85.6; -86.5, -85.5; -87.1, -86.1 | -98.8, -96.9; -98.5, -96.7; -99.0, -98.1 | 1.72; 1.72; 1.73 | 0.00; 0.00; 0.00 |
| calisto-tests-motor-at-minus-1.373 | -2.7; -2.8; -2.8 | -132.1, -0.3; -131.9, -0.4; -130.5, -0.3 | -150.4, -0.7; -150.0, -0.6; -148.4, -0.6 | 1.86; 1.86; 1.84 | 0.00; 0.00; 0.00 |
| bella-lui | 0.0; 0.0; 0.0 | -22.8, 0.0; -22.7, 0.0; -22.6, 0.0 | -29.6, 0.0; -29.4, 0.0; -29.2, 0.0 | 1.47; 1.46; 1.45 | 0.00; 0.00; 0.00 |
| ndrt-2020-nose-to-tail | 0.0; 0.0; 0.0 | +8.4, -8.7; +8.4, -8.7; +8.4, -8.7 | +10.6, -11.0; +10.6, -11.0; +10.6, -11.0 | 0.36; 0.36; 0.36 | 0.00; 0.00; 0.00 |
| valetudo | +1.9; +1.8; +1.8 | -43.4, +18.7; -43.4, +18.6; -44.3, +19.0 | -53.6, +23.2; -53.4, +23.2; -54.5, +23.2 | 2.17; 2.17; 2.22 | 0.00; 0.00; 0.00 |
| juno-iii | +10.8; +10.8; +11.4 | -62.6, +111.6; -62.7, +111.7; **-66.4, +118.1** | -68.9, +127.0; -69.1, +127.0; **-73.2, +134.3** | 1.77; 1.77; 1.87 | 0.00; 0.00; 0.00 |
| cavour | +4.3; +4.2; +4.2 | -1.2, +47.9; -1.2, +47.9; -1.2, +47.8 | -2.9, +84.8; -2.9, +84.7; -3.1, +84.7 | 0.59; 0.59; 0.59 | 0.00; 0.00; 0.00 |
| genesis | +5.9; +5.8; +5.9 | -1.7, +69.0; -1.8, +69.0; -1.7, +69.0 | -1.3, +78.2; -1.4, +78.2; -1.4, +78.2 | 0.79; 0.79; 0.79 | 0.00; 0.00; 0.00 |
| lince | +9.3; +9.3; +9.2 | -2.7, +110.0; -2.7, +110.1; -2.7, +108.4 | -2.1, +111.9; -2.2, +111.7; -2.2, +110.1 | 1.10; 1.10; 1.08 | 0.00; 0.00; 0.00 |
| astra | +7.0; +7.0; +7.0 | -2.1, +84.6; -2.1, +84.6; -2.1, +84.2 | -7.7, +155.9; -7.9, +155.9; -8.6, +155.7 | 0.89; 0.89; 0.88 | 0.00; 0.00; 0.00 |
| andromeda | +3.9; +3.9; +3.9 | -1.0, +42.7; -1.0, +42.7; -1.0, +42.6 | -0.5, +46.6; -0.4, +46.5; -0.4, +46.3 | 0.53; 0.53; 0.53 | 0.00; 0.00; 0.00 |
| erebus-11 | +6.8; +6.7; +6.7 | -2.0, +79.2; -2.0, +79.2; -2.0, +79.2 | -6.1, +140.3; -6.3, +140.2; -7.8, +141.0 | 1.09; 1.09; 1.09 | 0.00; 0.00; 0.00 |
| prometheus-2022-generic-motor | +56.8; +56.5; +55.6 | -282.3, +84.8; -281.7, +84.5; -276.1, +83.0 | -303.7, +97.2; -302.7, +96.8; -296.7, +95.0 | 3.06; 3.05; 2.99 | 0.00; 0.00; 0.00 |

### Thrust tilted 0.1° off the axis

| rocket | apogee height, m | apogee point, m | landing point, m | turn at burnout, ° | roll rate at burnout, rad/s |
|---|---|---|---|---|---|
| calisto-getting-started-motor-at-minus-1.255 | +9.7; +9.4; +9.4 | -147.7, -146.4; -147.3, -146.1; -149.4, -148.3 | -168.6, -166.1; -167.9, -165.5; -169.6, -169.2 | 2.93; 2.93; 2.97 | 0.00; 0.00; 0.00 |
| calisto-tests-motor-at-minus-1.373 | -9.5; -9.8; -9.4 | -248.1, -1.4; -247.1, -1.5; -242.2, -1.3 | -282.2, -2.3; -280.8, -2.3; -275.1, -2.1 | 3.50; 3.49; 3.41 | 0.00; 0.00; 0.00 |
| bella-lui | -0.4; -0.4; -0.4 | -40.5, 0.0; -40.3, 0.0; -39.8, 0.0 | -52.5, 0.0; -52.0, 0.0; -51.4, 0.0 | 2.60; 2.59; 2.56 | 0.00; 0.00; 0.00 |
| ndrt-2020-nose-to-tail | -0.4; -0.4; -0.4 | +22.5, -23.3; +22.5, -23.3; +22.5, -23.3 | +28.4, -29.5; +28.4, -29.4; +28.4, -29.4 | 0.95; 0.95; 0.96 | 0.00; 0.00; 0.00 |
| valetudo | +1.9; +1.7; +1.6 | -67.7, +28.9; -67.7, +28.8; -70.3, +29.9 | -83.6, +36.0; -83.4, +35.8; -86.4, +36.5 | 3.39; 3.38; 3.51 | 0.00; 0.00; 0.00 |
| juno-iii | +16.3; +16.2; +16.8 | -112.3, +199.1; -112.4, +199.1; **-119.0, +210.3** | -124.4, +227.2; -124.6, +227.0; **-132.0, +239.8** | 3.15; 3.15; 3.33 | 0.00; 0.00; 0.00 |
| cavour | +6.0; +6.0; +6.0 | -1.8, +70.1; -1.8, +70.1; -1.7, +69.8 | -4.3, +124.0; -4.4, +123.8; -4.7, +123.5 | 0.86; 0.86; 0.86 | 0.00; 0.00; 0.00 |
| genesis | +6.6; +6.6; +6.6 | -2.0, +79.4; -2.0, +79.4; -2.0, +79.4 | -1.6, +90.1; -1.7, +90.0; -1.7, +90.1 | 0.91; 0.91; 0.91 | 0.00; 0.00; 0.00 |
| lince | +12.3; +12.2; +12.0 | -3.9, +155.0; -4.0, +154.9; -3.9, +150.8 | -3.1, +157.8; -3.2, +157.3; -3.2, +153.2 | 1.55; 1.55; 1.50 | 0.00; 0.00; 0.00 |
| astra | +6.1; +6.1; +6.1 | -1.8, +73.5; -1.8, +73.5; -1.8, +73.1 | -6.6, +135.4; -6.8, +135.4; -7.4, +135.0 | 0.77; 0.77; 0.77 | 0.00; 0.00; 0.00 |
| andromeda | +6.7; +6.6; +6.6 | -1.9, +77.7; -1.9, +77.6; -1.8, +77.1 | -0.9, +84.7; -0.9, +84.6; -0.9, +84.0 | 0.97; 0.97; 0.96 | 0.00; 0.00; 0.00 |
| erebus-11 | +8.6; +8.6; +8.6 | -2.8, +106.9; -2.8, +106.7; -2.7, +106.8 | -8.5, +189.0; -8.8, +188.7; -11.0, +190.0 | 1.47; 1.47; 1.47 | 0.00; 0.00; 0.00 |
| prometheus-2022-generic-motor | +66.3; +65.8; +64.5 | -342.4, +102.4; -341.3, +101.9; -332.6, +99.5 | -368.8, +117.6; -367.3, +116.9; -357.9, +114.1 | 3.70; 3.68; 3.59 | 0.00; 0.00; 0.00 |

### Center of gravity 1 mm (0.04 in) off the axis

| rocket | apogee height, m | apogee point, m | landing point, m | turn at burnout, ° | roll rate at burnout, rad/s |
|---|---|---|---|---|---|
| calisto-getting-started-motor-at-minus-1.255 | -11.1; -11.1; -11.2 | +83.6, +81.9; +83.5, +81.8; +84.1, +82.3 | +95.0, +92.0; +94.7, +91.8; +95.4, +92.4 | 1.69; 1.68; 1.69 | 0.00; 0.00; 0.00 |
| calisto-tests-motor-at-minus-1.373 | -2.2; -2.3; -2.3 | +128.4, -0.4; +128.1, -0.5; +126.7, -0.4 | +146.0, -0.7; +145.6, -0.7; +144.0, -0.6 | 1.83; 1.82; 1.80 | 0.00; 0.00; 0.00 |
| bella-lui | -0.6; -0.6; -0.6 | +22.5, 0.0; +22.4, 0.0; +22.3, 0.0 | +28.9, -0.1; +28.7, -0.1; +28.5, -0.1 | 1.45; 1.45; 1.44 | 0.00; 0.00; 0.00 |
| ndrt-2020-nose-to-tail | 0.0; -0.1; -0.1 | -8.0, +8.3; -8.0, +8.3; -8.0, +8.3 | -10.0, +10.4; -10.0, +10.4; -10.0, +10.4 | 0.35; 0.35; 0.35 | 0.00; 0.00; 0.00 |
| valetudo | -4.1; -4.2; -4.3 | +42.3, -18.7; +42.2, -18.7; +43.3, -19.1 | +51.7, -23.4; +51.6, -23.3; +53.3, -23.3 | 2.15; 2.15; 2.20 | 0.00; 0.00; 0.00 |
| juno-iii | -14.7; -14.7; -15.6 | +60.2, -108.8; +60.1, -108.8; **+63.1, -114.6** | +65.5, -122.7; +65.3, -122.6; **+68.6, -129.1** | 1.75; 1.75; 1.84 | 0.00; 0.00; 0.00 |
| cavour | -4.3; -4.3; -4.3 | +1.0, -43.6; +1.0, -43.5; +1.0, -43.4 | +3.4, -76.2; +3.4, -76.2; +3.5, -76.2 | 0.56; 0.56; 0.56 | 0.00; 0.00; 0.00 |
| genesis | -6.4; -6.4; -6.4 | +1.5, -63.7; +1.5, -63.6; +1.5, -63.7 | +1.0, -71.7; +1.1, -71.7; +1.1, -71.8 | 0.76; 0.76; 0.76 | 0.00; 0.00; 0.00 |
| lince | -11.1; -11.1; -10.9 | +2.1, -102.7; +2.1, -102.7; +2.0, -100.9 | +1.6, -104.3; +1.6, -104.0; +1.5, -102.2 | 1.06; 1.06; 1.04 | 0.00; 0.00; 0.00 |
| astra | -7.9; -7.9; -7.9 | +1.8, -78.5; +1.8, -78.5; +1.8, -78.3 | +7.3, -143.7; +7.5, -143.8; +7.9, -143.7 | 0.86; 0.86; 0.86 | 0.00; 0.00; 0.00 |
| andromeda | -4.0; -4.0; -4.0 | +0.9, -39.7; +0.9, -39.7; +0.9, -39.6 | +0.3, -43.0; +0.4, -43.0; +0.4, -42.9 | 0.51; 0.51; 0.51 | 0.00; 0.00; 0.00 |
| erebus-11 | -7.7; -7.7; -7.8 | +1.7, -72.6; +1.7, -72.5; +1.6, -72.5 | +5.9, -127.9; +6.0, -127.8; +6.7, -128.5 | 1.05; 1.04; 1.04 | 0.00; 0.00; 0.00 |
| prometheus-2022-generic-motor | -69.7; -69.4; -68.2 | +257.9, -80.4; +256.7, -80.1; +252.8, -78.8 | +273.5, -90.6; +272.4, -90.1; +268.3, -88.7 | 2.96; 2.95; 2.90 | 0.00; 0.00; 0.00 |

### Fins turned up to 0.25°, all to one side

| rocket | apogee height, m | apogee point, m | landing point, m | turn at burnout, ° | roll rate at burnout, rad/s |
|---|---|---|---|---|---|
| calisto-getting-started-motor-at-minus-1.255 | -16.0; -16.9; -17.4 | -99.8, +97.1; -99.8, +96.9; -102.2, +99.1 | -116.3, +111.6; -116.1, +111.3; -118.9, +114.0 | 1.43; 1.43; 1.45 | 0.00; 0.00; 0.00 |
| calisto-tests-motor-at-minus-1.373 | -20.6; -21.5; -21.9 | +0.2, +135.5; +0.2, +135.2; +0.2, +136.9 | +0.2, +155.7; +0.2, +155.3; +0.2, +157.4 | 1.43; 1.43; 1.44 | 0.00; 0.00; 0.00 |
| bella-lui | -0.5; -0.5; -0.5 | 0.0, +15.8; 0.0, +15.8; 0.0, +15.9 | -0.1, +21.0; -0.1, +20.9; -0.1, +20.9 | 0.81; 0.81; 0.81 | 0.00; 0.00; 0.00 |
| ndrt-2020-nose-to-tail | -0.2; -0.4; -0.4 | -16.6, -16.1; -16.7, -16.1; -16.9, -16.3 | -22.0, -21.2; -22.0, -21.2; -22.3, -21.5 | 0.41; 0.41; 0.41 | 0.00; 0.00; 0.00 |
| valetudo | -2.4; -2.4; -2.5 | +6.4, +15.8; +6.4, +15.8; +6.6, +16.2 | +7.9, +19.8; +7.9, +19.8; +8.5, +20.6 | 0.67; 0.67; 0.68 | 0.00; 0.00; 0.00 |
| juno-iii | -13.7; -13.1; -14.5 | +89.6, +54.3; **+84.2, +51.1**; +91.8, +55.9 | +101.1, +63.6; **+94.9, +59.8**; +103.5, +65.4 | 1.17; 1.10; 1.19 | 0.00; 0.00; 0.00 |
| cavour | -20.6; -21.7; -21.7 | +161.1, +8.5; +163.4, +8.7; +163.1, +8.8 | +302.1, +47.5; +306.2, +47.7; +306.4, +48.6 | 1.29; 1.31; 1.29 | 0.00; 0.00; 0.00 |
| genesis | -23.0; -24.6; -24.2 | +177.2, +9.4; +182.2, +9.8; +179.1, +9.8 | +205.3, +13.3; +210.9, +13.7; +207.6, +13.6 | 1.22; 1.27; 1.22 | 0.00; 0.00; 0.00 |
| lince | -24.9; -26.1; -26.0 | +192.4, +10.2; +193.6, +10.5; +192.8, +10.5 | +195.7, +11.7; +196.5, +11.8; +195.6, +11.8 | 1.29; 1.30; 1.28 | 0.00; 0.00; 0.00 |
| astra | -20.0; -21.8; -20.7 | +160.5, +8.5; +168.0, +9.0; +160.5, +8.6 | +316.4, +44.3; +330.6, +44.7; +317.4, +44.5 | 0.95; 0.99; 0.94 | 0.00; 0.00; 0.00 |
| andromeda | -13.5; -14.2; -14.0 | +110.9, +5.8; +112.2, +5.9; +111.4, +5.9 | +121.9, +8.5; +123.2, +8.6; +122.4, +8.6 | 1.00; 1.02; 1.00 | 0.00; 0.00; 0.00 |
| erebus-11 | -26.8; -28.2; -28.4 | +191.5, +10.5; +193.3, +10.8; +193.9, +11.0 | +356.3, +54.9; +359.8, +54.8; +362.3, +55.4 | 1.70; 1.73; 1.71 | 0.00; 0.00; 0.00 |
| prometheus-2022-generic-motor | -61.0; **-67.5**; -59.9 | +66.4, +327.3; **+69.3, +346.5**; +63.5, +315.9 | +65.7, +365.2; **+68.6, +386.2**; +63.0, +352.7 | 2.46; 2.62; 2.36 | 0.00; 0.00; 0.00 |

### One fin turned 0.25°

| rocket | apogee height, m | apogee point, m | landing point, m | turn at burnout, ° | roll rate at burnout, rad/s |
|---|---|---|---|---|---|
| calisto-getting-started-motor-at-minus-1.255 | -3.2; -3.6; -3.6 | -6.9, +25.9; -7.0, +28.3; -6.9, +28.3 | -7.8, +29.1; **-7.8, +31.8**; **-7.8, +31.9** | 0.35; 0.40; 0.40 | -2.32; -1.63; -1.63 |
| calisto-tests-motor-at-minus-1.373 | -3.1; -3.4; -3.4 | +13.4, +24.9; +14.9, +26.3; +14.9, +26.2 | +15.4, +28.0; +16.9, +29.6; +17.0, +29.5 | 0.38; 0.41; 0.41 | -2.48; -1.70; -1.70 |
| bella-lui | -0.2; -0.3; -0.3 | +2.7, +7.4; **+3.0, +8.2**; **+3.0, +8.2** | +3.6, +9.4; **+4.0, +10.5**; **+4.1, +10.4** | 0.53; 0.53; 0.53 | -0.85; -0.62; -0.62 |
| ndrt-2020-nose-to-tail | 0.0; -0.1; -0.1 | -5.7, -2.5; -5.8, -1.9; -5.8, -1.9 | -7.3, -3.2; -7.2, -2.4; -7.2, -2.4 | 0.20; 0.20; 0.20 | -1.19; -0.90; -0.90 |
| valetudo | -1.1; -1.2; -1.2 | +5.7, +5.4; +5.7, +5.6; +5.8, +5.6 | +7.0, +6.6; +7.0, +6.8; +7.1, +6.9 | 0.40; 0.42; 0.42 | -1.94; -1.47; -1.47 |
| juno-iii | -3.3; -3.6; -4.0 | +21.7, -1.7; +23.5, -2.0; **+25.7, -2.2** | +24.2, -1.9; +26.1, -2.2; **+28.4, -2.4** | 0.28; 0.34; 0.37 | -1.97; -1.42; -1.42 |
| cavour | -2.8; -3.3; -3.4 | +15.0, -12.2; +16.6, -14.3; +16.8, -14.7 | +26.1, -22.1; **+29.8, -25.8**; **+30.3, -26.7** | 0.27; 0.23; 0.23 | -3.67; -2.60; -2.60 |
| genesis | -3.4; -3.7; -3.9 | +19.8, -13.4; +20.4, -14.5; +21.7, -15.5 | +22.2, -15.1; +22.9, -16.3; +24.3, -17.4 | 0.26; 0.24; 0.27 | -3.47; -2.55; -2.55 |
| lince | -3.8; -4.2; -4.2 | +23.3, -12.6; +23.1, -14.8; +23.1, -15.0 | +23.7, -12.7; +23.4, -14.9; +23.3, -15.1 | 0.29; 0.27; 0.27 | -4.36; -2.99; -2.99 |
| astra | -2.9; -3.3; -3.5 | +16.2, -12.4; +17.3, -13.8; **+18.9, -15.1** | +30.4, -24.0; +32.5, -26.4; **+35.8, -29.1** | 0.19; 0.24; 0.26 | -3.39; -2.54; -2.54 |
| andromeda | -3.3; -4.0; -4.1 | +19.4, -13.2; +21.2, -15.2; **+21.8, -15.6** | +20.8, -14.0; +22.7, -16.2; **+23.4, -16.7** | 0.28; 0.29; 0.30 | -2.62; -1.92; -1.92 |
| erebus-11 | -3.1; -3.7; -3.7 | +17.1, -12.3; **+17.1, -15.2**; **+16.7, -16.4** | +30.9, -22.3; **+31.4, -27.5**; **+31.0, -30.2** | 0.33; 0.26; 0.27 | -4.09; -2.89; -2.89 |
| prometheus-2022-generic-motor | -13.4; -15.1; -14.8 | +39.4, +32.7; **+40.7, +36.5**; +42.2, +32.1 | +41.5, +35.3; **+42.8, +39.8**; +44.5, +34.8 | 0.52; 0.68; 0.62 | -3.76; -2.68; -2.68 |

## One fin's force

HPR Sim's force from a fin's own angle over RocketPy's, at the same Mach number: the least and the most over each range.

| rocket | up to Mach 0.8 (ratio) | Mach 0.8 to 1.2 (ratio) | Mach 1.2 to 3 (ratio) |
|---|---|---|---|
| calisto-getting-started-motor-at-minus-1.255 | 1.000 to 1.000 | 1.000 to 1.563 | 0.841 to 1.563 |
| calisto-tests-motor-at-minus-1.373 | 1.000 to 1.000 | 1.000 to 1.334 | 0.873 to 1.441 |
| bella-lui | 1.000 to 1.000 | 1.000 to 1.534 | 0.915 to 1.599 |
| ndrt-2020-nose-to-tail | 1.000 to 1.000 | 1.000 to 1.303 | 0.787 to 1.303 |
| valetudo | 1.000 to 1.000 | 1.000 to 1.231 | 0.771 to 1.231 |
| juno-iii | 0.928 to 0.968 | 0.968 to 1.805 | 0.748 to 1.805 |
| cavour | 1.000 to 1.000 | 1.000 to 1.163 | 1.086 to 1.513 |
| genesis | 1.000 to 1.000 | 1.000 to 1.632 | 1.028 to 1.838 |
| lince | 1.000 to 1.000 | 1.000 to 1.057 | 1.057 to 1.419 |
| astra | 1.000 to 1.000 | 1.000 to 1.878 | 0.977 to 1.878 |
| andromeda | 1.000 to 1.000 | 1.000 to 1.701 | 0.876 to 1.701 |
| erebus-11 | 1.000 to 1.000 | 1.000 to 1.404 | 0.942 to 1.572 |
| prometheus-2022-generic-motor | 1.000 to 1.000 | 1.000 to 1.582 | 0.994 to 1.658 |
