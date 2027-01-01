# hpr against OpenRocket 24.12's flights of the private design library

This report compares hpr's flights of 11 of the library's 12 private designs with OpenRocket 24.12's, and publishes only the differences. It is a code-to-code comparison with no target: agreeing with OpenRocket is not agreeing with a real flight. hpr's stability margin is larger than OpenRocket's by up to 0.1108 calibers, so it can call a rocket more stable than OpenRocket does (open leads: [#172](https://github.com/nrdptel/fusionspace-eridanus/issues/172) and [#186](https://github.com/nrdptel/fusionspace-eridanus/issues/186)). With the [public report](openrocket-flights.md) it covers 26 designs of the 20 that [M2.2][m2-2] (the OpenRocket comparison) asks for: met. Nobody without the private library can fly these again; CI checks only that this report adds up and names nothing of a design.

- Written by `cargo xtask ork-flights --library` ([M2.2e3][m2-2e3], hpr's flights of the library; decision [ADR-072][adr-072]) from OpenRocket's flights of it ([M2.2e2][m2-2e2]), flown and compared as in the public report, by the same definitions: hpr's tip-off phase is off, as OpenRocket has no such phase. The explanation is on the [documentation site][site].
- A design is an id, `C01` onwards, in the order of its file's SHA-256 hash, and a flight is the design's id and the configuration's place in the file: `C09/2` is the second configuration of `C09`. The ids hold while the library's files do; `ids_sha256` in the report's JSON changes when they would move.
- Differences (Δ) are hpr less OpenRocket: apogee, largest speed and mass in per cent of OpenRocket's; the stability margin, the center of mass (CG) and the center of pressure (CP) at rod clearance in OpenRocket's calibers (its reference diameter), the CG and CP positive when hpr's is further aft. A positive margin Δ means hpr calls the rocket more stable; margin Δ = CP Δ − CG Δ when the reference diameters agree. *At OR's α* is the margin Δ with hpr's CP taken at the angle of attack OpenRocket's rocket had at rod clearance, not at none: a tilted rod gives it one ([M2.2e5][m2-2e5]). The *five spreads* are apogee, largest speed, margin, mass and CG.
- A flight is *scored* in a spread when both programs have the number; a *named cause* is a known difference in how the two flights were set up that can move a number, and flights with one get their own summary line, for that spread only. The *reference parachute* is OpenRocket's.
- *Mach* is the class of OpenRocket's largest Mach number: subsonic below 0.8, transonic to 1.2, supersonic above. *Site* is whether the launch site is at sea level.
- No value of a design is written: with its difference it would give back OpenRocket's. The JSON holds differences to 6 decimals (masses to 3), so no rounding residue gives a value back, and the tables here show fewer; the one time given is how early OpenRocket's parachute opened, to 2 decimals of a second.

[m2-2]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2
[m2-2e3]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2e3
[m2-2e2]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2e2
[m2-2e5]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2e5
[adr-072]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-072-hprs-flights-of-the-private-library-under-anonymised-ids-2026-09-25
[site]: https://hpr.fusionspace.co/format/ork.html#the-simulators-flights-of-the-private-designs

- designs: 27 files in the library; 0 OpenRocket did not open, 15 public designs (the same file, or an edited copy of the same rocket) left to the public report, 0 found twice; 12 private designs, 11 with a flight compared in all five spreads
- with the public report's 15, 26 designs in all, against [M2.2][m2-2]'s bar of 20 (met)
- configurations flown: 35 (2 OpenRocket flew are not flown by hpr); apogee more than 5% from OpenRocket's: 5; the same reference diameter as OpenRocket's: 35
- apogee, hpr's own drag coefficient: 3 scored, median -7.12%, mean absolute 7.01%, from -7.43% to -6.49%
- apogee, no named cause: 26 scored, median -1.30%, mean absolute 1.88%, from -4.89% to +1.01%
- apogee, reference parachute open before apogee: 6 scored, median -2.61%, mean absolute 3.61%, from -7.31% to +0.87%
- largest speed, hpr's own drag coefficient: 3 scored, median -3.54%, mean absolute 3.28%, from -4.03% to -2.27%
- largest speed, no named cause: 32 scored, median -0.34%, mean absolute 0.58%, from -3.94% to +0.86%
- margin at rod clearance, no named cause: 35 scored, median +0.0308 cal, mean absolute 0.0291 cal, from -0.0166 cal to +0.1108 cal
- mass at launch: 35 compared, median +0.000%, mean absolute 0.027%, from -0.770% to +0.070%
- mass at rod clearance: 35 compared, median +0.001%, mean absolute 0.034%, from -0.781% to +0.072%
- center of mass at rod clearance: 35 compared, median -0.0004 cal, mean absolute 0.0121 cal, from -0.1102 cal to +0.0198 cal
- descents compared: 34; not compared: neither tool deploys a device: 1
- 31 with no named cause for the apogee but an early parachute: landing speed median +0.01%, mean absolute 0.07%, from -1.58% to +0.04%; flight time median -0.87%, mean absolute 1.94%, from -7.12% to +3.13%; every deployment within its target in 21; meeting every target 19, and 29 once each deployment that misses is held by what is left of it
- 3 with a named cause for the apogee: landing speed median +0.02%, mean absolute 0.02%, from +0.02% to +0.02%; flight time median -7.30%, mean absolute 7.28%, from -7.80% to -6.74%; every deployment within its target in 3; meeting every target 0, and 0 once each deployment that misses is held by what is left of it
- the nose's column swapped in, on hpr's own thrust and mass: 2 flights in the line, 2 swapped

| flight | Mach | site | apogee Δ | max speed Δ | margin Δ (cal) | at OR's α (cal) | CG Δ (cal) | CP Δ (cal) | launch mass Δ | rod-clearance mass Δ | named cause |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| C01/1 | subsonic | sea level | -1.78% | -0.36% | -0.0166 | -0.0166 | +0.0198 | +0.0031 | +0.070% | +0.072% |  |
| C01/2 | subsonic | sea level | -1.58% | -0.37% | +0.0025 | +0.0025 | +0.0006 | +0.0031 | +0.065% | +0.065% |  |
| C02/1 | subsonic | sea level | -1.23% | -0.11% | +0.0041 | +0.0041 | -0.0000 | +0.0041 | +0.001% | +0.001% |  |
| C02/2 | subsonic | sea level | +0.87% | -0.34% | +0.0044 | +0.0044 | -0.0003 | +0.0041 | +0.001% | -0.006% | chute 1.45 s early |
| C02/3 | subsonic | sea level | -2.19% | -0.34% | +0.0044 | +0.0044 | -0.0003 | +0.0041 | +0.001% | -0.006% |  |
| C02/4 | subsonic | sea level | -2.64% | -1.57% | +0.0041 | +0.0041 | -0.0000 | +0.0041 | +0.001% | +0.001% | chute 0.55 s early |
| C02/5 | subsonic | sea level | -2.59% | -1.02% | +0.0048 | +0.0048 | -0.0007 | +0.0041 | +0.001% | -0.021% | chute 0.04 s early |
| C03/1 | subsonic | above sea level | -7.43% | -3.54% | +0.0582 | +0.0582 | +0.0025 | +0.0607 | +0.003% | +0.057% | hpr's own drag coefficient (on OR's drag +0.02% and +0.12%) |
| C03/2 | transonic | above sea level | -6.49% | -2.27% | +0.0564 | +0.0564 | +0.0042 | +0.0605 | +0.002% | +0.065% | hpr's own drag coefficient (on OR's drag +0.01% and +0.05%) |
| C03/3 | subsonic | above sea level | -7.31% | -3.94% | +0.0604 | +0.0604 | +0.0002 | +0.0607 | +0.004% | +0.004% | chute 0.08 s early; nothing deployed (on OR's drag +0.03% and +0.04%) |
| C03/4 | subsonic | above sea level | -6.09% | -1.66% | +0.0605 | +0.0605 | +0.0002 | +0.0607 | +0.004% | +0.003% | chute 0.40 s early; nothing deployed (on OR's drag +0.03% and +0.02%) |
| C03/5 | transonic | above sea level | -7.12% | -4.03% | +0.0730 | +0.0730 | -0.0124 | +0.0606 | +0.002% | +0.009% | hpr's own drag coefficient (on OR's drag +0.01% and +0.04%) |
| C04/1 | subsonic | sea level | +1.01% | +0.86% | +0.0223 | +0.0223 | -0.0170 | +0.0053 | -0.001% | +0.000% |  |
| C05/1 | subsonic | sea level | -1.49% | -0.27% | +0.0003 | +0.0003 | +0.0000 | +0.0003 | +0.000% | +0.000% |  |
| C05/2 | subsonic | sea level | -1.03% | -0.09% | +0.0113 | +0.0113 | -0.0111 | +0.0003 | +0.000% | +0.005% |  |
| C05/3 | subsonic | sea level | -1.25% | -0.12% | +0.0003 | +0.0003 | +0.0000 | +0.0003 | +0.000% | +0.000% |  |
| C05/4 | transonic | sea level | -0.43% | +0.10% | +0.0007 | +0.0007 | -0.0004 | +0.0003 | +0.000% | -0.008% |  |
| C05/5 | subsonic | sea level | -1.09% | -0.21% | +0.0002 | +0.0002 | +0.0001 | +0.0003 | +0.000% | +0.001% |  |
| C06/1 | supersonic | above sea level | -0.53% | +0.45% | +0.0604 | +0.0585 | -0.0447 | +0.0156 | -0.770% | -0.781% |  |
| C07/1 | subsonic | sea level | -2.13% | -0.77% | +0.0032 | +0.0032 | -0.0005 | +0.0027 | +0.000% | -0.007% | chute 0.55 s early |
| C08/1 | subsonic | sea level | -1.22% | -0.49% | +0.1108 | +0.1108 | -0.1102 | +0.0006 | +0.004% | +0.001% |  |
| C09/1 | subsonic | above sea level | -1.01% | -0.20% | +0.0455 | +0.0455 | -0.0249 | +0.0205 | +0.000% | +0.000% |  |
| C09/2 | subsonic | above sea level | -0.56% | -0.20% | +0.0446 | +0.0446 | -0.0240 | +0.0206 | +0.000% | +0.000% |  |
| C09/3 | subsonic | above sea level | -0.91% | -0.50% | +0.0441 | +0.0441 | -0.0236 | +0.0206 | +0.000% | -0.004% |  |
| C09/4 | subsonic | above sea level | -3.11% | -0.47% | +0.0444 | +0.0444 | -0.0239 | +0.0205 | +0.000% | +0.001% |  |
| C09/5 | subsonic | above sea level | -3.62% | -0.41% | +0.0350 | +0.0350 | -0.0145 | +0.0205 | +0.000% | +0.001% |  |
| C09/6 | subsonic | above sea level | -4.82% | -0.89% | +0.0478 | +0.0478 | -0.0273 | +0.0205 | +0.000% | +0.007% |  |
| C09/7 | subsonic | above sea level | -4.78% | -0.84% | +0.0402 | +0.0402 | -0.0197 | +0.0205 | +0.000% | +0.011% |  |
| C09/8 | subsonic | above sea level | -4.89% | -0.37% | +0.0397 | +0.0397 | -0.0193 | +0.0204 | +0.000% | +0.007% |  |
| C09/9 | transonic | above sea level | -4.40% | -0.32% | +0.0385 | +0.0385 | -0.0183 | +0.0202 | +0.000% | +0.003% |  |
| C11/2 | transonic | sea level | +0.53% | +0.04% | +0.0002 | +0.0002 | +0.0004 | +0.0007 | +0.000% | +0.008% |  |
| C11/3 | transonic | sea level | +1.01% | +0.28% | -0.0008 | -0.0009 | +0.0015 | +0.0007 | +0.000% | +0.027% |  |
| C12/1 | subsonic | sea level | -1.59% | -0.30% | +0.0308 | +0.0100 | -0.0007 | +0.0301 | +0.000% | +0.000% |  |
| C12/2 | subsonic | sea level | -1.59% | -0.47% | +0.0366 | +0.0111 | +0.0000 | +0.0366 | +0.000% | +0.001% |  |
| C12/3 | subsonic | sea level | -1.35% | -0.18% | +0.0125 | +0.0045 | -0.0001 | +0.0123 | +0.000% | +0.004% |  |

*Chute s early*: OpenRocket's parachute opened that long before the apogee of the same flight with nothing deployed; the flight compared for the climb flies no parachute. An early parachute lowers OpenRocket's apogee, so it can explain an apogee Δ above zero, not one below. *hpr's own drag coefficient*: hpr flew the flight again on OpenRocket's drag coefficient along OpenRocket's own flight (power on while a motor burns, power off after); the brackets give its apogee and largest speed differences. It names the cause of each metric within 5% on it; that says the gap is in the drag, not which drag is right, so each such flight also has a written breakdown ([ADR-097](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-097-a-cause-in-the-drag-sized-by-hpr-flying-openrockets-drag-2026-09-28)). hpr flies it for an apogee more than 5% off with no other named cause, and for one whose early parachute, held, still leaves more than 5%: it flies nothing deployed, so that row's apogee in brackets is against OpenRocket's flight with nothing deployed, and it names no cause (*nothing deployed*); within 5%, what the parachute leaves is in the drag coefficient.

What hpr's [design checks](https://hpr.fusionspace.co/physics/design.html#checks) object to, by kind, in flights flown anyway as OpenRocket flies them:

| flight | findings |
|---|---|
| C02/1 | `shoulder_wider_than_tube` |
| C02/2 | `shoulder_wider_than_tube` |
| C02/3 | `shoulder_wider_than_tube` |
| C02/4 | `shoulder_wider_than_tube` |
| C02/5 | `shoulder_wider_than_tube` |
| C03/1 | `shoulder_wider_than_tube` |
| C03/2 | `shoulder_wider_than_tube` |
| C03/3 | `shoulder_wider_than_tube` |
| C03/4 | `shoulder_wider_than_tube` |
| C03/5 | `shoulder_wider_than_tube` |
| C06/1 | `motor_wider_than_mount` |
| C07/1 | `internal_part_wider_than_parent` |
| C08/1 | `attachment_off_body`, `exhaust_blocked` |
| C11/2 | `internal_part_wider_than_parent`, `shoulder_wider_than_tube` |
| C11/3 | `internal_part_wider_than_parent`, `shoulder_wider_than_tube` |
| C12/1 | `internal_part_wider_than_parent` |
| C12/2 | `internal_part_wider_than_parent` |
| C12/3 | `internal_part_wider_than_parent` |

Configurations OpenRocket flew that hpr does not fly here, by reason:

| why | how many | flights |
|---|---:|---|
| a curve found by name, which OpenRocket may not fly | 1 | C11/4 |
| stages hpr can't separate as written | 1 | C10/1 |

## The nose's column swapped in

Above Mach 1, OpenRocket 24.12 gives a tangent-ogive nose far less pressure drag than hpr, which gives it the USAF DATCOM chart's ([OpenRocket's issue #3391](https://github.com/openrocket/openrocket/issues/3391)). Each flight whose own hpr flight passes Mach 1 before its apogee, with a tangent-ogive nose at the front of its airframe, is flown again with hpr's pressure drag of that nose replaced, above Mach 1, by the pressure drag OpenRocket 24.12 reports for it against Mach number (its *column*). A flight that can't be is counted under its reason ([#1497](https://github.com/nrdptel/fusionspace-eridanus/issues/1497)). The flights are on hpr's own thrust and mass, since the library holds no record of OpenRocket's against time: this is not the nose's line of the [fixture report](fixture-flights.md), which is taken on OpenRocket's.

In the line: 2 flights, 2 swapped.

Each is the apogee Δ in per cent of OpenRocket's; *on OR's drag* is the probe of the table above; it is flown only for an apogee more than 5% off with no other named cause, or with an early parachute that, held, still leaves more than 5%, and is *not flown* otherwise.

| flight | Mach | apogee Δ | on OR's drag | with OR's nose column |
|---|---|---:|---:|---:|
| C03/5 | transonic | -7.12% | +0.01% | -6.40% |
| C06/1 | supersonic | -0.53% | not flown | +9.45% |
