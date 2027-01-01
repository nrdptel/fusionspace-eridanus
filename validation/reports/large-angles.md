# Large angles of attack

Written by `cargo xtask large-angles`; don't edit it by hand. A rocket leaving the rail in a crosswind meets the air at a steep angle for a moment. This page says what HPR Sim's normal force at such angles costs a flight, how near it is to finned rockets measured in wind tunnels, and how long the angle lasts. The model: [the fins at large angles](../../docs/physics/aero.md#fins-at-large-angles). No real flight checks it: the flights compare HPR Sim with itself.

## What it costs in a 20 mph crosswind

The 13 example designs of [the tip-off report](tip-off.md) fly in a steady 8.94 m/s crosswind, the 20 mph at which the safety codes stop launching, on HPR Sim's own normal force with its tip-off phase. A move is given in percent of the apogee; 1% is the bar past which this model was called for.

- **The fins' curve through their stall,** in place of their small-angle slope times sin α: the most the apogee moves is -1.16% (prometheus-2022-generic-motor), past 1% on 1 of 13 and higher on 3; the most the landing point moves is +8.2% (prometheus-2022-generic-motor) of the apogee, past 1% on 10.
- **The body's lift at the least measured** (K of 0.25 in place of Jorgensen's): the most the apogee moves is -1.59% (bella-lui), past 1% on 1 of 13 and higher on 0; the most the landing point moves is +9.1% (valetudo) of the apogee, past 1% on 10.
- **The body's lift at the most measured** (K of 1.15 in place of Jorgensen's): the most the apogee moves is +0.68% (bella-lui), past 1% on 0 of 13 and higher on 13; the most the landing point moves is +3.1% (valetudo) of the apogee, past 1% on 4.

The body's rows are not a correction. Bodies alone in wind tunnels need anything between them, and which a hobby rocket's needs is not known, so they are how far that could move a flight.

| Rocket | Apogee | Apogee moved by the fins' curve | Landing point moved | of which farther from the pad | Apogee moved, least body lift | most | Landing point moved, least body lift | most |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| calisto-getting-started-motor-at-minus-1.255 | 2579 m | -0.01% | 0.0% | 0.0% | -0.25% | +0.09% | 2.2% | 0.9% |
| calisto-tests-motor-at-minus-1.373 | 2577 m | -0.14% | 1.2% | -1.1% | -0.14% | +0.05% | 1.2% | 0.4% |
| bella-lui | 498 m | +0.13% | 0.8% | -0.7% | -1.59% | +0.68% | 6.4% | 3.0% |
| ndrt-2020-nose-to-tail | 1206 m | +0.12% | 1.5% | +1.5% | -0.06% | +0.02% | 0.7% | 0.3% |
| valetudo | 767 m | +0.39% | 6.0% | +4.7% | -0.72% | +0.17% | 9.1% | 3.1% |
| juno-iii | 2506 m | -0.82% | 4.4% | -1.0% | -0.81% | +0.29% | 4.0% | 1.5% |
| cavour | 3117 m | -0.24% | 2.9% | +1.5% | -0.15% | +0.05% | 1.8% | 0.6% |
| genesis | 3220 m | -0.28% | 2.5% | -2.0% | -0.21% | +0.07% | 1.7% | 0.6% |
| lince | 3754 m | -0.23% | 2.1% | -2.1% | -0.09% | +0.03% | 0.7% | 0.3% |
| astra | 3390 m | -0.19% | 2.3% | +1.4% | -0.10% | +0.04% | 1.1% | 0.4% |
| andromeda | 2985 m | -0.10% | 0.6% | -0.5% | -0.02% | +0.01% | 0.1% | 0.0% |
| erebus-11 | 2766 m | -0.31% | 3.6% | +1.9% | -0.25% | +0.09% | 2.7% | 1.0% |
| prometheus-2022-generic-motor | 3705 m | -1.16% | 8.2% | -4.5% | -0.70% | +0.32% | 4.0% | 2.0% |

In still air the fins' curve moves no apogee and no landing point by more than 0.13% of the apogee.

## How near it is to rockets in wind tunnels

Seven models from four tests, at Mach 0.12 to 0.8 ([the points and their sources](../fixtures/aero/finned-rockets-at-angle.json)). Each figure is HPR Sim less the measurement, the mean over the points in a band of angles, with the small-angle slope and then with the curve. The center of pressure is in calibers, positive aft, the side that reads a rocket more stable than it is. The restoring moment, which turns the rocket into the wind, is about a center of mass 1.5 calibers ahead of HPR Sim's small-angle center of pressure, in percent of what the small-angle slope gives there. The curve's charts are DATCOM's, with nothing fitted to these models. The first six were used to choose it among the published methods; the last, a winged body, was scored after.

| Model | Angles | Points | Normal force, slope | curve | Center of pressure, slope | curve | Restoring moment, slope | curve |
|---|---|--:|--:|--:|--:|--:|--:|--:|
| cranfield-0.83 | 4° to 10° | 8 | -20% | 0% | -1.02 | -0.32 | -134% | -32% |
| cranfield-0.83 | 10° to 15° | 8 | -10% | +24% | -1.17 | -0.18 | -142% | +46% |
| cranfield-0.83 | 15° to 30° | 2 | -7% | +32% | -1.24 | -0.17 | -161% | +77% |
| cranfield-1.2 | 4° to 10° | 8 | -20% | -2% | -0.70 | -0.20 | -94% | -22% |
| cranfield-1.2 | 10° to 15° | 8 | -14% | +16% | -0.91 | -0.15 | -113% | +18% |
| cranfield-1.2 | 15° to 30° | 2 | -11% | +25% | -1.07 | -0.21 | -131% | +33% |
| cranfield-1.7 | 4° to 10° | 8 | -10% | +5% | -0.41 | -0.12 | -45% | -4% |
| cranfield-1.7 | 10° to 15° | 6 | -7% | +13% | -0.58 | -0.19 | -59% | +1% |
| cranfield-1.7 | 15° to 30° | 2 | -3% | +18% | -0.64 | -0.25 | -61% | +1% |
| trailblazer | 4° to 10° | 3 | -1% | 0% | +0.43 | +0.36 | +30% | +26% |
| trailblazer | 10° to 15° | 3 | 0% | -3% | +0.24 | +0.06 | +18% | +3% |
| trailblazer | 15° to 30° | 7 | +47% | +4% | +0.83 | -0.18 | +58% | -9% |
| arcas-robin-short | 4° to 10° | 16 | -10% | -3% | -0.65 | -0.38 | -69% | -40% |
| arcas-robin-short | 10° to 15° | 5 | -11% | -3% | -1.26 | -0.90 | -138% | -98% |
| arcas-robin-short | 15° to 30° | 10 | +3% | +3% | -0.89 | -0.90 | -95% | -96% |
| arcas-robin-long | 4° to 10° | 12 | -8% | -1% | -0.90 | -0.51 | -91% | -54% |
| arcas-robin-long | 10° to 15° | 6 | -5% | +2% | -1.62 | -1.13 | -178% | -129% |
| arcas-robin-long | 15° to 30° | 12 | +5% | +6% | -1.07 | -1.08 | -136% | -136% |
| jorgensen-winged-body | 4° to 10° | 1 | -14% | -11% | -0.08 | -0.08 | -22% | -20% |
| jorgensen-winged-body | 10° to 15° | 1 | -5% | -3% | -0.07 | -0.07 | -10% | -8% |
| jorgensen-winged-body | 15° to 30° | 4 | +30% | -10% | -0.20 | -0.24 | +13% | -20% |

A mean can hide which side its points are on. Point by point, where the center of pressure is aft of the measured, the side that reads a rocket more stable than it is, and how far at the most:

| Model | Points | Aft of the measured, slope | curve | Farthest aft, slope | curve |
|---|--:|--:|--:|--:|--:|
| cranfield-0.83 | 18 | 0 | 0 | never | never |
| cranfield-1.2 | 18 | 0 | 0 | never | never |
| cranfield-1.7 | 16 | 0 | 0 | never | never |
| trailblazer | 13 | 13 | 8 | +0.96 | +0.44 |
| arcas-robin-short | 31 | 2 | 3 | +0.06 | +0.25 |
| arcas-robin-long | 30 | 1 | 2 | 0.00 | +0.28 |
| jorgensen-winged-body | 6 | 0 | 0 | never | never |

With the curve and the body's lift at the least measured, K of 0.25:

| Model | Angles | Normal force | Center of pressure | Restoring moment |
|---|---|--:|--:|--:|
| cranfield-0.83 | 4° to 10° | -11% | -0.25 | -49% |
| cranfield-0.83 | 10° to 15° | +5% | -0.01 | +12% |
| cranfield-0.83 | 15° to 30° | +7% | +0.07 | +30% |
| cranfield-1.2 | 4° to 10° | -10% | -0.08 | -26% |
| cranfield-1.2 | 10° to 15° | +2% | +0.06 | +10% |
| cranfield-1.2 | 15° to 30° | +6% | +0.06 | +21% |
| cranfield-1.7 | 4° to 10° | -3% | +0.03 | -2% |
| cranfield-1.7 | 10° to 15° | 0% | +0.04 | +4% |
| cranfield-1.7 | 15° to 30° | +1% | +0.04 | +6% |
| trailblazer | 4° to 10° | -4% | +0.59 | +38% |
| trailblazer | 10° to 15° | -11% | +0.49 | +27% |
| trailblazer | 15° to 30° | -17% | +0.61 | +34% |
| arcas-robin-short | 4° to 10° | -14% | +0.10 | -14% |
| arcas-robin-short | 10° to 15° | -22% | -0.09 | -44% |
| arcas-robin-short | 15° to 30° | -26% | +0.10 | -13% |
| arcas-robin-long | 4° to 10° | -16% | +0.35 | +7% |
| arcas-robin-long | 10° to 15° | -23% | +0.25 | -5% |
| arcas-robin-long | 15° to 30° | -31% | +0.53 | +50% |
| jorgensen-winged-body | 4° to 10° | -12% | -0.08 | -21% |
| jorgensen-winged-body | 10° to 15° | -5% | -0.07 | -11% |
| jorgensen-winged-body | 15° to 30° | -14% | -0.27 | -25% |

## How long the angle lasts

The angle of attack from where the last guide leaves the rail to 5 s after it. HPR Sim's [high-angle flag](../../docs/VALIDATION.md#operating-envelope) skips the first 1 s and counts angles past 15° after it. The largest angle is 25.6° (bella-lui).

| Above | Flights | Last above it, longest | longest on any of the four normal forces |
|--:|--:|--:|--:|
| 5° | 13 of 13 | 0.94 s (valetudo) | 0.98 s (valetudo) |
| 10° | 11 of 13 | 0.59 s (valetudo) | 0.62 s (valetudo) |
| 15° | 7 of 13 | 0.25 s (valetudo) | 0.25 s (valetudo) |

| Rocket | Largest angle | Last above 5° | 10° | 15° |
|---|--:|--:|--:|--:|
| calisto-getting-started-motor-at-minus-1.255 | 16.1° | 0.41 s | 0.18 s | 0.02 s |
| calisto-tests-motor-at-minus-1.373 | 16.2° | 0.41 s | 0.18 s | 0.03 s |
| bella-lui | 25.6° | 0.28 s | 0.22 s | 0.16 s |
| ndrt-2020-nose-to-tail | 24.8° | 0.46 s | 0.25 s | 0.13 s |
| valetudo | 21.6° | 0.94 s | 0.59 s | 0.25 s |
| juno-iii | 22.5° | 0.65 s | 0.43 s | 0.22 s |
| cavour | 9.8° | 0.17 s | never | never |
| genesis | 10.2° | 0.22 s | 0.01 s | never |
| lince | 9.7° | 0.20 s | never | never |
| astra | 10.3° | 0.20 s | 0.01 s | never |
| andromeda | 11.0° | 0.18 s | 0.04 s | never |
| erebus-11 | 11.3° | 0.24 s | 0.05 s | never |
| prometheus-2022-generic-motor | 18.1° | 0.45 s | 0.24 s | 0.07 s |
