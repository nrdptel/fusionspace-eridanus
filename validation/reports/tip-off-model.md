# HPR Sim's tip-off phase against RocketPy's

Written by `cargo xtask tip-off-model`; don't edit it by hand. What it measures and how far to trust it: [rigid-body flight](../../docs/physics/flight.md#tip-off). It is one code against another, on 26 flights of thirteen designs; RocketPy's phase is in its development branch, in no release, and no real flight checks either. RocketPy's side is [its own report](tip-off.md) (rocketpy develop at 65b9838f23f62ce6155ac712798ccab01c45ea47 (pull request #1217's merge); as the pinned commit has them: it carries pull request #1196's correction to the sign of the center-of-mass vector, which the reference's script (validation/oracles/rocketpy/tip_off.py) checks on the commit's source before it flies, and #1188's to the nozzle's jet-damping lever).

How to read it:

- **Guided** is HPR Sim with its tip-off phase off: held straight until its last guide leaves the rail. **Tip-off** adds the phase: once the guide ahead of the last one is off the rail, the rocket slides on, free to pitch and yaw about its last guide with roll held. **Moved** is the flight with the phase less the guided one, in each code against its own guided flight.
- **On RocketPy's normal force,** HPR Sim flies the normal force RocketPy flew, which the reference records for each rocket: a slope against Mach number times the angle of attack, at a center of pressure against Mach number. Both codes already fly one declared drag coefficient. So the phase meets one drag and one normal force in both codes; damping in pitch and yaw stays each code's own. All of these are held to the bars.
- **On its own normal force,** HPR Sim flies its own aerodynamics. In the crosswind the rocket meets the air at 9.7° to 25.6° as it leaves the rail, where HPR Sim's normal force and RocketPy's are far apart, and the turn about the last guide follows the force. The still-air flights are held to the bars. The crosswind flights are past them and are not held: they are open work ([the decision record](../../docs/decisions/0358-m1-14b9-in-two-the-tip-off-phase-on-rocketpys-normal-force-first.md)). Every figure past a bar is in bold.
- **Where the last guide leaves:** the rate at which the nose's direction moves and the angle of the rocket's axis off the rail's, each as two parts: nose down, below the rail's line in the rail's vertical plane, and nose right, to the right of the rail's heading, which is downwind in the crosswind. **Apart** is the length of the difference of the two codes' pairs, beside its bar.
- **A landing point's move** is east and north. **Farther from the pad** is how much farther from the pad the rocket lands with the phase, negative when nearer.
- **The bars:** the turning rate within 10% of RocketPy's or 0.1 deg/s, whichever is larger; the angle within 10% or 0.005°; the apogee moves within 0.2% of RocketPy's guided apogee; the landing-point moves, as vectors, within 1% of it.

## The reading

- **On RocketPy's normal force:** 26 of 26 flights inside every bar (13 of 13 in still air, 13 of 13 in the crosswind). The turning rate: 0 past its bar; the largest difference is 0.003 deg/s against a bar of 0.238 deg/s (juno-iii, crosswind). The angle off the rail: 0 past its bar; the largest difference is 0.0001° against a bar of 0.0083° (juno-iii, crosswind). The apogee move: 0 past its bar; the largest difference is 0.002% of the apogee against a bar of 0.200% of the apogee (prometheus-2022-generic-motor, crosswind). The landing-point move: 0 past its bar; the largest difference is 0.030% of the apogee against a bar of 1.000% of the apogee (prometheus-2022-generic-motor, crosswind).
- **On HPR Sim's own normal force:** 15 of 26 flights inside every bar (13 of 13 in still air, 2 of 13 in the crosswind). The turning rate: 11 past its bar; the largest difference is 4.733 deg/s against a bar of 0.100 deg/s (bella-lui, crosswind). The angle off the rail: 10 past its bar; the largest difference is 0.0796° against a bar of 0.0050° (bella-lui, crosswind). The apogee move: 3 past its bar; the largest difference is 0.504% of the apogee against a bar of 0.200% of the apogee (bella-lui, crosswind). The landing-point move: 3 past its bar; the largest difference is 5.000% of the apogee against a bar of 1.000% of the apogee (valetudo, crosswind).
- **Which way leaving the phase out errs,** counting a move of under 0.1 m toward or away from the pad as none: with the phase HPR Sim lands farther from the pad on 22, nearer on 3 and the same distance on 1 on RocketPy's normal force, and farther from the pad on 21, nearer on 4 and the same distance on 1 on its own; RocketPy lands farther from the pad on 22, nearer on 3 and the same distance on 1.
- **Held:** every figure on RocketPy's normal force is inside its bar; every still-air figure on HPR Sim's own normal force is inside its bar. **Not held:** the crosswind flights on HPR Sim's own normal force, 2 of 13 inside every bar.

## On RocketPy's normal force

| Rocket | Wind | Turning rate, HPR Sim (down, right) | RocketPy | Apart, deg/s | Angle off the rail, HPR Sim (down, right) | RocketPy | Apart, ° |
|---|---|--:|--:|--:|--:|--:|--:|
| calisto-getting-started-motor-at-minus-1.255 | still | +0.717, -0.003 | +0.717, -0.003 | 0.000 of 0.100 | +0.0084, 0.0000 | +0.0084, 0.0000 | 0.0000 of 0.0050 |
| calisto-getting-started-motor-at-minus-1.255 | crosswind | +0.717, +0.174 | +0.717, +0.174 | 0.001 of 0.100 | +0.0084, +0.0020 | +0.0084, +0.0020 | 0.0000 of 0.0050 |
| calisto-tests-motor-at-minus-1.373 | still | +0.659, -0.003 | +0.659, -0.003 | 0.000 of 0.100 | +0.0078, 0.0000 | +0.0078, 0.0000 | 0.0000 of 0.0050 |
| calisto-tests-motor-at-minus-1.373 | crosswind | +0.659, +0.129 | +0.659, +0.129 | 0.001 of 0.100 | +0.0078, +0.0015 | +0.0078, +0.0015 | 0.0000 of 0.0050 |
| bella-lui | still | +0.543, -0.004 | +0.543, -0.004 | 0.000 of 0.100 | +0.0091, -0.0001 | +0.0091, -0.0001 | 0.0000 of 0.0050 |
| bella-lui | crosswind | +0.542, +0.264 | +0.543, +0.264 | 0.001 of 0.100 | +0.0091, +0.0044 | +0.0091, +0.0044 | 0.0000 of 0.0050 |
| ndrt-2020-nose-to-tail | still | 0.000, 0.000 | 0.000, 0.000 | 0.000 of 0.100 | 0.0000, 0.0000 | 0.0000, 0.0000 | 0.0000 of 0.0050 |
| ndrt-2020-nose-to-tail | crosswind | 0.000, -0.180 | 0.000, -0.180 | 0.000 of 0.100 | 0.0000, -0.0025 | 0.0000, -0.0025 | 0.0000 of 0.0050 |
| valetudo | still | +2.089, -0.004 | +2.090, -0.004 | 0.001 of 0.209 | +0.0561, -0.0001 | +0.0561, -0.0001 | 0.0001 of 0.0056 |
| valetudo | crosswind | +2.089, +0.690 | +2.090, +0.691 | 0.002 of 0.220 | +0.0561, +0.0182 | +0.0561, +0.0183 | 0.0001 of 0.0059 |
| juno-iii | still | +2.254, +0.002 | +2.255, +0.002 | 0.002 of 0.226 | +0.0788, +0.0001 | +0.0789, +0.0001 | 0.0001 of 0.0079 |
| juno-iii | crosswind | +2.253, +0.766 | +2.255, +0.767 | 0.003 of 0.238 | +0.0788, +0.0262 | +0.0789, +0.0263 | 0.0001 of 0.0083 |
| cavour | still | +0.786, +0.003 | +0.786, +0.003 | 0.000 of 0.100 | +0.0084, 0.0000 | +0.0084, 0.0000 | 0.0000 of 0.0050 |
| cavour | crosswind | +0.786, +1.064 | +0.786, +1.065 | 0.001 of 0.132 | +0.0084, +0.0113 | +0.0084, +0.0113 | 0.0000 of 0.0050 |
| genesis | still | +0.603, +0.002 | +0.604, +0.002 | 0.000 of 0.100 | +0.0055, 0.0000 | +0.0055, 0.0000 | 0.0000 of 0.0050 |
| genesis | crosswind | +0.603, +0.746 | +0.604, +0.747 | 0.001 of 0.100 | +0.0055, +0.0068 | +0.0055, +0.0068 | 0.0000 of 0.0050 |
| lince | still | +1.183, +0.005 | +1.182, +0.005 | 0.001 of 0.118 | +0.0163, +0.0001 | +0.0162, +0.0001 | 0.0000 of 0.0050 |
| lince | crosswind | +1.183, +0.916 | +1.182, +0.917 | 0.001 of 0.150 | +0.0163, +0.0125 | +0.0162, +0.0125 | 0.0000 of 0.0050 |
| astra | still | +0.114, 0.000 | +0.114, 0.000 | 0.000 of 0.100 | +0.0005, 0.0000 | +0.0005, 0.0000 | 0.0000 of 0.0050 |
| astra | crosswind | +0.114, -0.325 | +0.114, -0.325 | 0.000 of 0.100 | +0.0005, -0.0013 | +0.0005, -0.0013 | 0.0000 of 0.0050 |
| andromeda | still | +0.488, +0.002 | +0.488, +0.002 | 0.000 of 0.100 | +0.0038, 0.0000 | +0.0038, 0.0000 | 0.0000 of 0.0050 |
| andromeda | crosswind | +0.488, -0.704 | +0.488, -0.704 | 0.000 of 0.100 | +0.0038, -0.0054 | +0.0038, -0.0054 | 0.0000 of 0.0050 |
| erebus-11 | still | +0.624, +0.002 | +0.624, +0.002 | 0.000 of 0.100 | +0.0050, 0.0000 | +0.0050, 0.0000 | 0.0000 of 0.0050 |
| erebus-11 | crosswind | +0.624, +0.337 | +0.624, +0.338 | 0.000 of 0.100 | +0.0050, +0.0027 | +0.0050, +0.0027 | 0.0000 of 0.0050 |
| prometheus-2022-generic-motor | still | +1.489, 0.000 | +1.489, 0.000 | 0.001 of 0.149 | +0.0134, 0.0000 | +0.0134, 0.0000 | 0.0000 of 0.0050 |
| prometheus-2022-generic-motor | crosswind | +1.488, +0.540 | +1.490, +0.541 | 0.001 of 0.158 | +0.0134, +0.0048 | +0.0134, +0.0048 | 0.0000 of 0.0050 |

| Rocket | Wind | Apogee moved, HPR Sim | RocketPy | Apart, % of the apogee | Landing point moved, HPR Sim (east, north) | RocketPy | Apart, % of the apogee | Farther from the pad, HPR Sim | RocketPy |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| calisto-getting-started-motor-at-minus-1.255 | still | -1.57 m | -1.58 m | 0.000 of 0.200 | 0.0, +16.3 m | 0.0, +16.3 m | 0.000 of 1.000 | +16.3 m | +16.3 m |
| calisto-getting-started-motor-at-minus-1.255 | crosswind | -1.06 m | -1.07 m | 0.000 of 0.200 | +3.7, +15.9 m | +3.5, +16.1 m | 0.008 of 1.000 | +8.3 m | +8.3 m |
| calisto-tests-motor-at-minus-1.373 | still | -1.61 m | -1.62 m | 0.000 of 0.200 | 0.0, +16.8 m | 0.0, +16.9 m | 0.005 of 1.000 | +16.8 m | +16.9 m |
| calisto-tests-motor-at-minus-1.373 | crosswind | -1.21 m | -1.22 m | 0.000 of 0.200 | +3.0, +16.4 m | +3.0, +16.4 m | 0.003 of 1.000 | +7.6 m | +7.7 m |
| bella-lui | still | -0.02 m | -0.02 m | 0.000 of 0.200 | +0.9, +0.9 m | +0.9, +0.9 m | 0.004 of 1.000 | +1.3 m | +1.3 m |
| bella-lui | crosswind | +0.10 m | +0.10 m | 0.000 of 0.200 | +1.1, +0.4 m | +1.1, +0.4 m | 0.005 of 1.000 | -0.2 m | -0.3 m |
| ndrt-2020-nose-to-tail | still | 0.00 m | +0.01 m | 0.001 of 0.200 | 0.0, 0.0 m | 0.0, 0.0 m | 0.000 of 1.000 | 0.0 m | 0.0 m |
| ndrt-2020-nose-to-tail | crosswind | -0.27 m | -0.27 m | 0.001 of 0.200 | +3.0, -0.1 m | +2.9, -0.1 m | 0.012 of 1.000 | -3.0 m | -2.9 m |
| valetudo | still | -2.68 m | -2.68 m | 0.001 of 0.200 | +22.3, +16.9 m | +22.5, +17.0 m | 0.019 of 1.000 | +28.0 m | +28.2 m |
| valetudo | crosswind | -1.48 m | -1.48 m | 0.000 of 0.200 | +26.8, +9.4 m | +26.9, +9.5 m | 0.018 of 1.000 | +26.6 m | +26.7 m |
| juno-iii | still | -10.88 m | -10.86 m | 0.001 of 0.200 | +88.3, -23.8 m | +88.2, -23.8 m | 0.005 of 1.000 | +91.5 m | +91.3 m |
| juno-iii | crosswind | -3.94 m | -3.90 m | 0.001 of 0.200 | +76.1, -50.6 m | +76.5, -51.1 m | 0.025 of 1.000 | +83.7 m | +83.8 m |
| cavour | still | -1.03 m | -1.03 m | 0.000 of 0.200 | +10.0, -9.4 m | +10.0, -9.4 m | 0.000 of 1.000 | +13.7 m | +13.7 m |
| cavour | crosswind | +0.42 m | +0.46 m | 0.001 of 0.200 | -2.1, -22.1 m | -2.2, -22.5 m | 0.012 of 1.000 | +1.3 m | +1.0 m |
| genesis | still | -1.20 m | -1.20 m | 0.000 of 0.200 | +7.6, -7.1 m | +7.5, -7.1 m | 0.002 of 1.000 | +10.4 m | +10.3 m |
| genesis | crosswind | +0.30 m | +0.32 m | 0.001 of 0.200 | -1.0, -16.5 m | -1.1, -16.7 m | 0.007 of 1.000 | +16.5 m | +16.7 m |
| lince | still | -2.57 m | -2.58 m | 0.000 of 0.200 | +14.1, -13.3 m | +14.0, -13.2 m | 0.002 of 1.000 | +19.4 m | +19.3 m |
| lince | crosswind | -0.73 m | -0.70 m | 0.001 of 0.200 | +4.5, -23.6 m | +4.3, -23.8 m | 0.008 of 1.000 | +17.3 m | +17.6 m |
| astra | still | -0.20 m | -0.20 m | 0.000 of 0.200 | +2.2, -2.0 m | +2.2, -2.0 m | 0.000 of 1.000 | +3.0 m | +3.0 m |
| astra | crosswind | -0.82 m | -0.83 m | 0.000 of 0.200 | +7.2, +4.0 m | +7.2, +4.0 m | 0.002 of 1.000 | +6.8 m | +6.8 m |
| andromeda | still | -0.58 m | -0.58 m | 0.000 of 0.200 | +3.4, -3.2 m | +3.4, -3.2 m | 0.001 of 1.000 | +4.6 m | +4.7 m |
| andromeda | crosswind | -1.57 m | -1.58 m | 0.000 of 0.200 | +7.6, +2.1 m | +7.6, +2.1 m | 0.002 of 1.000 | -3.6 m | -3.6 m |
| erebus-11 | still | -0.98 m | -0.98 m | 0.000 of 0.200 | +9.5, -9.0 m | +9.5, -9.0 m | 0.001 of 1.000 | +13.1 m | +13.1 m |
| erebus-11 | crosswind | -0.37 m | -0.36 m | 0.000 of 0.200 | +4.5, -13.4 m | +4.5, -13.5 m | 0.006 of 1.000 | +5.9 m | +5.9 m |
| prometheus-2022-generic-motor | still | -13.09 m | -13.12 m | 0.001 of 0.200 | +52.1, +13.9 m | +52.1, +13.9 m | 0.002 of 1.000 | +53.9 m | +54.0 m |
| prometheus-2022-generic-motor | crosswind | -9.19 m | -9.25 m | 0.002 of 0.200 | +56.8, -5.4 m | +57.9, -5.7 m | 0.030 of 1.000 | +56.8 m | +57.9 m |

## On HPR Sim's own normal force

| Rocket | Wind | Turning rate, HPR Sim (down, right) | RocketPy | Apart, deg/s | Angle off the rail, HPR Sim (down, right) | RocketPy | Apart, ° |
|---|---|--:|--:|--:|--:|--:|--:|
| calisto-getting-started-motor-at-minus-1.255 | still | +0.717, -0.003 | +0.717, -0.003 | 0.000 of 0.100 | +0.0084, 0.0000 | +0.0084, 0.0000 | 0.0000 of 0.0050 |
| calisto-getting-started-motor-at-minus-1.255 | crosswind | +0.717, +0.960 | +0.717, +0.174 | **0.785** of 0.100 | +0.0084, +0.0112 | +0.0084, +0.0020 | **0.0092** of 0.0050 |
| calisto-tests-motor-at-minus-1.373 | still | +0.659, -0.003 | +0.659, -0.003 | 0.000 of 0.100 | +0.0078, 0.0000 | +0.0078, 0.0000 | 0.0000 of 0.0050 |
| calisto-tests-motor-at-minus-1.373 | crosswind | +0.659, +0.711 | +0.659, +0.129 | **0.582** of 0.100 | +0.0078, +0.0085 | +0.0078, +0.0015 | **0.0069** of 0.0050 |
| bella-lui | still | +0.543, -0.004 | +0.543, -0.004 | 0.000 of 0.100 | +0.0091, -0.0001 | +0.0091, -0.0001 | 0.0000 of 0.0050 |
| bella-lui | crosswind | +0.541, +4.997 | +0.543, +0.264 | **4.733** of 0.100 | +0.0091, +0.0840 | +0.0091, +0.0044 | **0.0796** of 0.0050 |
| ndrt-2020-nose-to-tail | still | 0.000, 0.000 | 0.000, 0.000 | 0.000 of 0.100 | 0.0000, 0.0000 | 0.0000, 0.0000 | 0.0000 of 0.0050 |
| ndrt-2020-nose-to-tail | crosswind | 0.000, +0.129 | 0.000, -0.180 | **0.309** of 0.100 | 0.0000, +0.0018 | 0.0000, -0.0025 | 0.0043 of 0.0050 |
| valetudo | still | +2.089, -0.004 | +2.090, -0.004 | 0.001 of 0.209 | +0.0561, -0.0001 | +0.0561, -0.0001 | 0.0001 of 0.0056 |
| valetudo | crosswind | +2.087, +2.618 | +2.090, +0.691 | **1.928** of 0.220 | +0.0560, +0.0700 | +0.0561, +0.0183 | **0.0518** of 0.0059 |
| juno-iii | still | +2.254, +0.002 | +2.255, +0.002 | 0.002 of 0.226 | +0.0788, +0.0001 | +0.0789, +0.0001 | 0.0001 of 0.0079 |
| juno-iii | crosswind | +2.251, +1.995 | +2.255, +0.767 | **1.228** of 0.238 | +0.0787, +0.0691 | +0.0789, +0.0263 | **0.0428** of 0.0083 |
| cavour | still | +0.786, +0.003 | +0.786, +0.003 | 0.000 of 0.100 | +0.0084, 0.0000 | +0.0084, 0.0000 | 0.0000 of 0.0050 |
| cavour | crosswind | +0.785, +2.265 | +0.786, +1.065 | **1.200** of 0.132 | +0.0084, +0.0242 | +0.0084, +0.0113 | **0.0129** of 0.0050 |
| genesis | still | +0.603, +0.002 | +0.604, +0.002 | 0.000 of 0.100 | +0.0055, 0.0000 | +0.0055, 0.0000 | 0.0000 of 0.0050 |
| genesis | crosswind | +0.603, +1.565 | +0.604, +0.747 | **0.818** of 0.100 | +0.0055, +0.0142 | +0.0055, +0.0068 | **0.0075** of 0.0050 |
| lince | still | +1.183, +0.005 | +1.182, +0.005 | 0.001 of 0.118 | +0.0163, +0.0001 | +0.0162, +0.0001 | 0.0000 of 0.0050 |
| lince | crosswind | +1.182, +1.778 | +1.182, +0.917 | **0.861** of 0.150 | +0.0163, +0.0243 | +0.0162, +0.0125 | **0.0119** of 0.0050 |
| astra | still | +0.114, 0.000 | +0.114, 0.000 | 0.000 of 0.100 | +0.0005, 0.0000 | +0.0005, 0.0000 | 0.0000 of 0.0050 |
| astra | crosswind | +0.114, -0.306 | +0.114, -0.325 | 0.019 of 0.100 | +0.0005, -0.0013 | +0.0005, -0.0013 | 0.0001 of 0.0050 |
| andromeda | still | +0.488, +0.002 | +0.488, +0.002 | 0.000 of 0.100 | +0.0038, 0.0000 | +0.0038, 0.0000 | 0.0000 of 0.0050 |
| andromeda | crosswind | +0.488, -0.610 | +0.488, -0.704 | 0.094 of 0.100 | +0.0038, -0.0047 | +0.0038, -0.0054 | 0.0007 of 0.0050 |
| erebus-11 | still | +0.624, +0.002 | +0.624, +0.002 | 0.000 of 0.100 | +0.0050, 0.0000 | +0.0050, 0.0000 | 0.0000 of 0.0050 |
| erebus-11 | crosswind | +0.624, +1.185 | +0.624, +0.338 | **0.848** of 0.100 | +0.0050, +0.0095 | +0.0050, +0.0027 | **0.0068** of 0.0050 |
| prometheus-2022-generic-motor | still | +1.489, 0.000 | +1.489, 0.000 | 0.001 of 0.149 | +0.0134, 0.0000 | +0.0134, 0.0000 | 0.0000 of 0.0050 |
| prometheus-2022-generic-motor | crosswind | +1.488, +1.181 | +1.490, +0.541 | **0.640** of 0.158 | +0.0134, +0.0106 | +0.0134, +0.0048 | **0.0058** of 0.0050 |

| Rocket | Wind | Apogee moved, HPR Sim | RocketPy | Apart, % of the apogee | Landing point moved, HPR Sim (east, north) | RocketPy | Apart, % of the apogee | Farther from the pad, HPR Sim | RocketPy |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| calisto-getting-started-motor-at-minus-1.255 | still | -1.57 m | -1.58 m | 0.000 of 0.200 | 0.0, +16.4 m | 0.0, +16.3 m | 0.004 of 1.000 | +16.4 m | +16.3 m |
| calisto-getting-started-motor-at-minus-1.255 | crosswind | +0.95 m | -1.07 m | 0.078 of 0.200 | +23.7, +16.9 m | +3.5, +16.1 m | 0.786 of 1.000 | +27.6 m | +8.3 m |
| calisto-tests-motor-at-minus-1.373 | still | -1.61 m | -1.62 m | 0.000 of 0.200 | 0.0, +16.8 m | 0.0, +16.9 m | 0.005 of 1.000 | +16.8 m | +16.9 m |
| calisto-tests-motor-at-minus-1.373 | crosswind | +0.42 m | -1.22 m | 0.064 of 0.200 | +17.7, +16.5 m | +3.0, +16.4 m | 0.572 of 1.000 | +21.8 m | +7.7 m |
| bella-lui | still | -0.02 m | -0.02 m | 0.000 of 0.200 | +0.9, +0.9 m | +0.9, +0.9 m | 0.009 of 1.000 | +1.2 m | +1.3 m |
| bella-lui | crosswind | +2.55 m | +0.10 m | **0.504** of 0.200 | +9.0, -7.2 m | +1.1, +0.4 m | **2.248** of 1.000 | -10.4 m | -0.3 m |
| ndrt-2020-nose-to-tail | still | 0.00 m | +0.01 m | 0.001 of 0.200 | 0.0, 0.0 m | 0.0, 0.0 m | 0.000 of 1.000 | 0.0 m | 0.0 m |
| ndrt-2020-nose-to-tail | crosswind | +0.18 m | -0.27 m | 0.037 of 0.200 | -2.3, 0.0 m | +2.9, -0.1 m | 0.431 of 1.000 | +2.3 m | -2.9 m |
| valetudo | still | -2.65 m | -2.68 m | 0.004 of 0.200 | +22.8, +17.3 m | +22.5, +17.0 m | 0.057 of 1.000 | +28.6 m | +28.2 m |
| valetudo | crosswind | +0.12 m | -1.48 m | **0.211** of 0.200 | +52.7, -18.2 m | +26.9, +9.5 m | **5.000** of 1.000 | +55.6 m | +26.7 m |
| juno-iii | still | -11.29 m | -10.86 m | 0.016 of 0.200 | +91.6, -24.7 m | +88.2, -23.8 m | 0.136 of 1.000 | +94.9 m | +91.3 m |
| juno-iii | crosswind | +5.24 m | -3.90 m | **0.367** of 0.200 | +68.1, -99.4 m | +76.5, -51.1 m | **1.966** of 1.000 | +91.6 m | +83.8 m |
| cavour | still | -1.03 m | -1.03 m | 0.000 of 0.200 | +10.0, -9.5 m | +10.0, -9.4 m | 0.001 of 1.000 | +13.8 m | +13.7 m |
| cavour | crosswind | +1.99 m | +0.46 m | 0.049 of 0.200 | -14.4, -35.9 m | -2.2, -22.5 m | 0.582 of 1.000 | -9.2 m | +1.0 m |
| genesis | still | -1.21 m | -1.20 m | 0.000 of 0.200 | +7.6, -7.1 m | +7.5, -7.1 m | 0.002 of 1.000 | +10.4 m | +10.3 m |
| genesis | crosswind | +1.92 m | +0.32 m | 0.049 of 0.200 | -10.3, -27.3 m | -1.1, -16.7 m | 0.437 of 1.000 | +28.2 m | +16.7 m |
| lince | still | -2.57 m | -2.58 m | 0.000 of 0.200 | +14.0, -13.2 m | +14.0, -13.2 m | 0.001 of 1.000 | +19.3 m | +19.3 m |
| lince | crosswind | +0.94 m | -0.70 m | 0.044 of 0.200 | -4.7, -32.4 m | +4.3, -23.8 m | 0.333 of 1.000 | +29.8 m | +17.6 m |
| astra | still | -0.20 m | -0.20 m | 0.000 of 0.200 | +2.2, -2.1 m | +2.2, -2.0 m | 0.001 of 1.000 | +3.0 m | +3.0 m |
| astra | crosswind | -0.78 m | -0.83 m | 0.002 of 0.200 | +6.7, +3.5 m | +7.2, +4.0 m | 0.021 of 1.000 | +6.4 m | +6.8 m |
| andromeda | still | -0.58 m | -0.58 m | 0.000 of 0.200 | +3.4, -3.2 m | +3.4, -3.2 m | 0.002 of 1.000 | +4.6 m | +4.7 m |
| andromeda | crosswind | -1.40 m | -1.58 m | 0.006 of 0.200 | +6.8, +1.3 m | +7.6, +2.1 m | 0.039 of 1.000 | -2.6 m | -3.6 m |
| erebus-11 | still | -0.98 m | -0.98 m | 0.000 of 0.200 | +9.6, -9.1 m | +9.5, -9.0 m | 0.007 of 1.000 | +13.2 m | +13.1 m |
| erebus-11 | crosswind | +1.09 m | -0.36 m | 0.052 of 0.200 | -6.4, -25.9 m | +4.5, -13.5 m | 0.595 of 1.000 | -3.3 m | +5.9 m |
| prometheus-2022-generic-motor | still | -13.02 m | -13.12 m | 0.002 of 0.200 | +51.8, +13.8 m | +52.1, +13.9 m | 0.010 of 1.000 | +53.6 m | +54.0 m |
| prometheus-2022-generic-motor | crosswind | -5.16 m | -9.25 m | 0.110 of 0.200 | +63.1, -27.3 m | +57.9, -5.7 m | 0.599 of 1.000 | +67.0 m | +57.9 m |

## The normal force where the last guide leaves, in the crosswind

The air's angle to the rocket's axis as the last guide leaves, the normal-force coefficient each model gives there, and that force's moment about the last guide for each unit of dynamic pressure and reference area (the coefficient times its arm ahead of the guide, negative when the force acts behind it). The moment is what turns the nose: downwind where the force acts ahead of the guide, upwind where it acts behind. The nose-right turning rate follows it.

| Rocket | Speed | Angle of attack | Normal force, HPR Sim's own | RocketPy's | Moment about the guide, HPR Sim's own | RocketPy's | Nose-right rate, on its own | on RocketPy's | RocketPy |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| calisto-getting-started-motor-at-minus-1.255 | 31.1 m/s | 16.1° | 3.34 | 2.02 | +1.24 m | +0.24 m | +0.960 deg/s | +0.174 deg/s | +0.174 deg/s |
| calisto-tests-motor-at-minus-1.373 | 30.7 m/s | 16.2° | 3.24 | 1.73 | +0.95 m | +0.18 m | +0.711 deg/s | +0.129 deg/s | +0.129 deg/s |
| bella-lui | 18.6 m/s | 25.6° | 7.61 | 5.27 | +2.86 m | +0.16 m | +4.997 deg/s | +0.264 deg/s | +0.264 deg/s |
| ndrt-2020-nose-to-tail | 19.3 m/s | 24.8° | 4.24 | 2.70 | +0.75 m | -1.18 m | +0.129 deg/s | -0.180 deg/s | -0.180 deg/s |
| valetudo | 22.5 m/s | 21.6° | 5.80 | 2.42 | +5.34 m | +1.46 m | +2.618 deg/s | +0.690 deg/s | +0.691 deg/s |
| juno-iii | 21.5 m/s | 22.5° | 7.54 | 4.38 | +6.35 m | +2.52 m | +1.995 deg/s | +0.766 deg/s | +0.767 deg/s |
| cavour | 51.9 m/s | 9.8° | 3.09 | 1.79 | +2.11 m | +1.00 m | +2.265 deg/s | +1.064 deg/s | +1.065 deg/s |
| genesis | 49.4 m/s | 10.2° | 4.02 | 2.45 | +1.92 m | +0.92 m | +1.565 deg/s | +0.746 deg/s | +0.747 deg/s |
| lince | 52.4 m/s | 9.7° | 2.23 | 1.28 | +1.11 m | +0.58 m | +1.778 deg/s | +0.916 deg/s | +0.917 deg/s |
| astra | 49.2 m/s | 10.3° | 4.17 | 2.89 | -0.46 m | -0.49 m | -0.306 deg/s | -0.325 deg/s | -0.325 deg/s |
| andromeda | 45.9 m/s | 11.0° | 3.01 | 2.17 | -0.52 m | -0.59 m | -0.610 deg/s | -0.704 deg/s | -0.704 deg/s |
| erebus-11 | 44.6 m/s | 11.3° | 2.85 | 1.60 | +0.65 m | +0.19 m | +1.185 deg/s | +0.337 deg/s | +0.338 deg/s |
| prometheus-2022-generic-motor | 27.4 m/s | 18.1° | 4.83 | 2.65 | +2.16 m | +1.00 m | +1.181 deg/s | +0.540 deg/s | +0.541 deg/s |

The turn follows the moment, not the force's size alone. On these 13 flights HPR Sim's own normal-force coefficient is 1.38 to 2.40 times RocketPy's, and its moment about the last guide -0.64 to 17.84 times. Flown by HPR Sim on each, the nose-right turning rate on its own normal force is -0.71 to 18.95 times that on RocketPy's. On 10 the force acts ahead of the guide on both, and on 10 the nose turns downwind, farther on HPR Sim's own. On 2 it acts behind the guide on both, and on 2 the nose turns upwind, less far on HPR Sim's own, whose force acts nearer the guide on 2. In signed terms the rate is farther nose-right on HPR Sim's own in 13 of the 13, by 0.019 to 4.733 deg/s. Which of the two forces is nearer a real rocket's at these angles, no reference here says.
