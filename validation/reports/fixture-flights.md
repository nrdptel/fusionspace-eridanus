# Real flights of the private collection: logged apogees (M2.3c1, rechecked in M2.3c5, halved in M2.7a, ADR-184, ADR-238, ADR-332)

Written by `cargo xtask fixture-flights`; do not edit. The flights are the tier-A flights of a private collection of designs paired with logs of the same flight (ADR-151). Its license allows only aggregate statistics, so no flight is named or numbered here. Tier A is the collection's first grading of its best-documented flights. Each flight's day, logged apogee, early deployment and reason to be left out were rechecked against the collection's catalog, a second reading of each flight's sources (ADR-238, which sets out what the recheck moved). The catalog proposes some flights below tier A: one of the design, motor, log, day or site inferred (B), or the design not shown to be the rocket flown (C).

## Flights

| | flights |
|---|---:|
| tier A | 89 |
| from a `.ork` | 83 |
| flown by hpr | 68 |
| flown by OpenRocket 24.12 | 79 |
| flown by both | 68 |
| left out of the errors (below) | 8 |
| compared with the log | 60 |
| of those, with an early deployment | 19 |
| of those, deployment not known | 0 |
| of those, proposed below tier A by the catalog | 11 |
| of those, in the held-out half (below) | 23 |
| of the 83, launch hour not known (local noon flown) | 26 |
| of the 83, rail not known (6 ft flown) | 2 |

## Not flown

| by | cause | flights | issue |
|---|---|---:|---|
| OpenRocket | OpenRocket loads no motor into that configuration | 1 | #362 |
| hpr | a freeform fin outline read as crossing itself | 3 | #358 |
| hpr | a motor whose digest OpenRocket 24.12's database lacks | 2 | #362 |
| hpr | a part of negative length (rail buttons spaced forward) | 1 | #359 |
| hpr | an airframe not read as written: a part inside an off-axis inner tube | 2 | #181 |
| hpr | an airframe not read as written: an unread surface finish | 3 | #360 |
| hpr | an airframe not read as written: mass and CG overrides that differ on the parts inside | 1 | #361 |
| the collection | the collection has no ERA5 file of the flight's day | 1 | #364 |
| the collection | the design holds no configuration with the flown motor | 2 | #363 |

## Left out of the errors

| reason | flights |
|---|---:|
| a design that is not the flown rocket | 1 |
| active control in the climb | 6 |
| another reason | 1 |

## The logs

60 barometric, 0 fused (barometer and accelerometer, read as barometric) and 0 satellite (GPS) apogees. Each barometric or fused reading is turned into the height climbed in the day's ERA5 air: the height above the pad that reads it, on an altimeter that converts pressure to the 1976 standard atmosphere's altitude. That height over the reading: mean 1.0366, least 0.9601, most 1.0777.

## Known issues

Open issues that bear on numbers in this report, each with what it covers. None of them changes a number here. Each says which way it may err, or that the way is not measured.

- [issue #676](https://github.com/nrdptel/fusionspace-eridanus/issues/676): no flight here is held out from every choice of model and every fit with its prediction written before its log is read (evidence row [G24](../../docs/evidence.md#g24)). A flight predicted first had its prediction written first, but the model has changed since. So these errors don't yet measure a flight the model has never seen, and which way that moves them is not measured. **Covers:** hpr's apogee errors over the 60 flights compared, in every set and both halves, the held-out half's too, and every mean, count and bin of them; not OpenRocket's.

## Apogee errors

Each simulator's apogee less the logged one, over the logged one, per cent. hpr flies the whole ERA5 profile; OpenRocket the standard atmosphere through the pad's temperature and pressure, in the same wind every 50 m; "hpr in OpenRocket's air" is hpr there too; "hpr against OpenRocket" is hpr's apogee less OpenRocket's, over OpenRocket's. Nothing deploys in either. "hpr" flies as HPR Sim does by default: a design with two rail guides at different stations leaves the rail by the tip-off phase. OpenRocket has no such phase, so the rows that compare with it fly hpr held straight on the rail, the phase off: "hpr held straight on the rail", "hpr in OpenRocket's air" and "hpr against OpenRocket", and the gap's split, the nose's line and the drag by Mach band and by term below. The mean absolute error averages the errors without their signs; "within 5%" and "within 10%" count the errors strictly smaller either way. The histogram's bins are bounded at -30, -25, -20, -15, -10, -5, +0, +5, +10, +15, +20, +25, +30%, each closed below.

### every flight compared (60 flights)

| | mean | median | mean absolute | RMS | within 5% | within 10% | histogram |
|---|---:|---:|---:|---:|---:|---:|---|
| hpr | +6.22% | +6.11% | 10.90% | 13.86% | 14 | 31 | 0 0 0 1 6 7 2 12 10 10 4 6 0 2 |
| hpr held straight on the rail | +6.21% | +6.10% | 10.90% | 13.87% | 14 | 31 | 0 0 0 1 6 7 2 12 10 10 4 6 0 2 |
| OpenRocket | +6.72% | +6.08% | 11.26% | 14.25% | 13 | 31 | 0 0 0 1 6 6 3 10 12 8 5 6 1 2 |
| hpr in OpenRocket's air | +6.35% | +6.29% | 10.99% | 13.95% | 13 | 31 | 0 0 0 1 6 7 2 11 11 10 4 6 0 2 |
| hpr against OpenRocket | -0.46% | -0.60% | 1.34% | 1.68% | 60 | 60 | 0 0 0 0 0 0 36 24 0 0 0 0 0 0 |

### without the early deployments (41 flights)

| | mean | median | mean absolute | RMS | within 5% | within 10% | histogram |
|---|---:|---:|---:|---:|---:|---:|---|
| hpr | +2.01% | +3.88% | 8.59% | 9.97% | 9 | 24 | 0 0 0 1 6 6 2 7 9 7 2 1 0 0 |
| hpr held straight on the rail | +2.00% | +3.88% | 8.58% | 9.98% | 9 | 24 | 0 0 0 1 6 6 2 7 9 7 2 1 0 0 |
| OpenRocket | +2.41% | +4.26% | 8.81% | 10.22% | 9 | 25 | 0 0 0 1 6 5 3 6 11 6 1 2 0 0 |
| hpr in OpenRocket's air | +2.15% | +3.37% | 8.67% | 10.04% | 8 | 24 | 0 0 0 1 6 6 2 6 10 7 2 1 0 0 |
| hpr against OpenRocket | -0.37% | -0.35% | 1.39% | 1.74% | 41 | 41 | 0 0 0 0 0 0 23 18 0 0 0 0 0 0 |

### without the flights the catalog proposes below tier A (49 flights)

| | mean | median | mean absolute | RMS | within 5% | within 10% | histogram |
|---|---:|---:|---:|---:|---:|---:|---|
| hpr | +5.53% | +5.70% | 10.53% | 12.67% | 10 | 26 | 0 0 0 0 6 7 1 9 9 7 4 5 0 1 |
| hpr held straight on the rail | +5.53% | +5.70% | 10.53% | 12.67% | 10 | 26 | 0 0 0 0 6 7 1 9 9 7 4 5 0 1 |
| OpenRocket | +6.09% | +5.84% | 10.84% | 13.08% | 10 | 26 | 0 0 0 0 6 6 2 8 10 5 5 5 1 1 |
| hpr in OpenRocket's air | +5.65% | +6.17% | 10.62% | 12.76% | 9 | 26 | 0 0 0 0 6 7 1 8 10 7 4 5 0 1 |
| hpr against OpenRocket | -0.50% | -0.68% | 1.47% | 1.80% | 49 | 49 | 0 0 0 0 0 0 28 21 0 0 0 0 0 0 |

## The halves

The two halves of the flights compared (M2.7a, ADR-322, ADR-332). A flight is held out when SHA-256 of its id followed by the seven characters `ADR-209` starts with eight bytes that, read as a big-endian integer, are below 2⁶⁴ / 3; the rest are the calibration half. The held-out ids' digest, [`held-out.sha256`](held-out.sha256), was committed before any half's number. Only the calibration half may feed a fit across flights. Such a fit must take its flights through a guard that stops `cargo xtask fixture-flights` when one is held out; the guard checks only the fits that take it, and review holds a new fit to it. Today the calibration half's fit aggregates in `collection-boost.json` take it, and so do its logs' widened fits there. So does the calibration half's table below, which the scoreboard holds its collection rows by. The held-out half is held out, not blind: the first set above, over every flight compared, was published before the held-out half was sealed.

### the calibration half (37 flights)

| | mean | median | mean absolute | RMS | within 5% | within 10% | histogram |
|---|---:|---:|---:|---:|---:|---:|---|
| hpr | +3.07% | +2.64% | 8.66% | 10.76% | 13 | 22 | 0 0 0 1 4 5 2 11 4 6 1 3 0 0 |
| hpr held straight on the rail | +3.04% | +2.64% | 8.65% | 10.75% | 13 | 22 | 0 0 0 1 4 5 2 11 4 6 1 3 0 0 |
| OpenRocket | +3.64% | +3.41% | 8.95% | 11.02% | 11 | 23 | 0 0 0 1 4 4 3 8 8 4 2 2 1 0 |
| hpr in OpenRocket's air | +3.18% | +2.79% | 8.76% | 10.88% | 12 | 22 | 0 0 0 1 4 5 2 10 5 6 1 3 0 0 |
| hpr against OpenRocket | -0.55% | -0.44% | 1.58% | 1.96% | 37 | 37 | 0 0 0 0 0 0 21 16 0 0 0 0 0 0 |

### the held-out half (23 flights)

| | mean | median | mean absolute | RMS | within 5% | within 10% | histogram |
|---|---:|---:|---:|---:|---:|---:|---|
| hpr | +11.28% | +10.75% | 14.50% | 17.76% | 1 | 9 | 0 0 0 0 2 2 0 1 6 4 3 3 0 2 |
| hpr held straight on the rail | +11.29% | +10.75% | 14.51% | 17.77% | 1 | 9 | 0 0 0 0 2 2 0 1 6 4 3 3 0 2 |
| OpenRocket | +11.68% | +11.69% | 14.98% | 18.28% | 2 | 8 | 0 0 0 0 2 2 0 2 4 4 3 4 0 2 |
| hpr in OpenRocket's air | +11.45% | +11.09% | 14.59% | 17.82% | 1 | 9 | 0 0 0 0 2 2 0 1 6 4 3 3 0 2 |
| hpr against OpenRocket | -0.30% | -0.71% | 0.97% | 1.08% | 23 | 23 | 0 0 0 0 0 0 15 8 0 0 0 0 0 0 |

## OpenRocket's inputs along its flights

For [M2.3c11](https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-3c11) ([ADR-349](../../docs/decisions/0349-m2-3c6-in-four-the-public-nose-probe-first.md)), `validation/oracles/openrocket/histories.py` flies each flight again as OpenRocket's flights above are flown and records, at OpenRocket's own time steps from launch to apogee, its thrust, mass, center of mass and drag coefficient. The record stays on this machine. M2.3c12 flies HPR Sim on those inputs to split the gap between the two simulators by cause. Of the 80 flights OpenRocket was given, 79 hold every input. Each of the rest is counted under the first reason, from the oracle's own list, that applies to it. OpenRocket isn't bit-identical from one run to the next: run again, the flights' apogees moved from those its record above holds by up to 1.2e-6 of themselves, so a flight is taken as the recorded one within 1e-5.

| why a flight lacks an input | flights |
|---|---:|
| OpenRocket didn't fly it to an apogee | 1 |
| the flight flown isn't the one OpenRocket's record above holds: its apogee moved by more than 1e-5 of itself | 0 |
| OpenRocket gave a thrust as not a number | 0 |
| OpenRocket gave a mass as not a number | 0 |
| OpenRocket gave a center of mass as not a number | 0 |
| OpenRocket gave a drag coefficient as not a number above Mach 0 | 0 |

## The gap to OpenRocket, by cause

For [M2.3c12](https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-3c12) ([ADR-349](../../docs/decisions/0349-m2-3c6-in-four-the-public-nose-probe-first.md)), HPR Sim flies each flight again with OpenRocket's inputs from the section above swapped in for its own, one after another, each added to the ones before: OpenRocket's thrust against time, then its mass and center of mass against time, then its drag coefficient against Mach number, then its air (the standard atmosphere through the pad's temperature and pressure, in place of the day's profile). A part is the apogee before its swap less the apogee after it. Other is what thrust, mass and drag leave: the air's line, and the apogee of the flight on all four swaps less OpenRocket's own. So the parts sum to the whole, HPR Sim's apogee less OpenRocket's, and the run stops if they don't on a flight. Every number is a share of OpenRocket's apogee. This is code against code: it sizes where the two simulators differ and says nothing about which is nearer a flight.

Of the 68 flights both simulators fly, 68 are split. These include the flights left out of the errors above, whose logs are no fair test: the split needs no log. A part dominates a flight when its absolute value is the largest of thrust, mass, drag and other, the earlier in that order if two tie. The last column counts the flights where a part's absolute value is over 1%. A cell reading n/a is not counted: the rows below the four parts dominate no flight, and only the rest's flights over 1% are counted among them.

| part | mean | median | mean absolute | flights it dominates | flights where it is over 1% |
|---|---:|---:|---:|---:|---:|
| thrust | +0.00% | +0.00% | 0.00% | 0 | 0 |
| mass | +0.10% | +0.00% | 0.11% | 1 | 1 |
| drag | -0.60% | -0.64% | 1.37% | 62 | 36 |
| other | -0.10% | -0.04% | 0.31% | 5 | 5 |
| other: the air | -0.15% | -0.17% | 0.25% | n/a | n/a |
| other: the rest | +0.05% | +0.12% | 0.31% | n/a | 3 |
| the whole, on the flights split | -0.60% | -0.70% | 1.42% | n/a | n/a |
| the whole, on every flight both fly | -0.60% | -0.70% | 1.42% | n/a | n/a |
| drag, swapped first | -0.61% | -0.64% | 1.37% | n/a | n/a |

The parts depend on the order. The last row is the drag part with the drag swapped first, on HPR Sim's own thrust and mass, beside the drag row's, which comes after thrust and mass. The drag swap is a table in Mach number, power on and power off, read from OpenRocket's own flight, so it leaves out how OpenRocket's drag depends on the Reynolds number and the angle of attack away from that flight's path. The mass swap leaves HPR Sim's inertia and its center of pressure in place, and no swap replaces its normal force, its center of pressure or its damping of pitching and yawing motion: those are in the rest. So where the two simulators put the center of mass apart, HPR Sim flies OpenRocket's center of mass against its own center of pressure from the mass swap on, which moves its stability margin. What that does to the apogee is in the mass row, and no later swap undoes it: the flight on all four swaps keeps it, and the rest is measured from that flight to OpenRocket's own. So the rest can take back what the mass row holds. Of the 1 flight where the mass part is over 1%, 1 has a rest over 1% of the opposite sign, which fits that reading and doesn't prove it. The count goes by sign and the 1% floor alone, not by how much of the mass part the rest takes back. The air's line is taken with the drag table already in place, so it holds the air's density and speed of sound and not what the air does to friction. Each flight split also passed [M2.3c11](https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-3c11)'s test: flown on its own thrust and mass sampled at OpenRocket's times, it came back to its own apogee within 0.05%; the largest miss was 0.018%.

A flight both fly that is not split is counted under the first reason that applies:

| why a flight is not split | flights |
|---|---:|
| OpenRocket's record lacks an input for the flight | 0 |
| HPR Sim refuses a history or fails the swapped flight | 0 |
| the flight on its own thrust and mass, sampled at OpenRocket's times, fails or misses its own apogee by more than 0.05% | 0 |

### The tangent-ogive nose's line

For [M2.3c13](https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-3c13) ([ADR-349](../../docs/decisions/0349-m2-3c6-in-four-the-public-nose-probe-first.md), [ADR-350](../../docs/decisions/0350-m2-3c13-the-nose-s-line-and-why-222-s-flight-is-not-in-it.md)), the drag part is split once more. From Mach 1.3 up, OpenRocket 24.12 gives a tangent-ogive nose almost no pressure drag, where HPR Sim gives it the USAF DATCOM chart's; between Mach 1 and 1.3 each joins that to its own value at Mach 1 (OpenRocket's issue #3391, fixed on its development line; no release carried the fix by 2026-11-14). On OpenRocket's thrust and mass, HPR Sim flies once more with its own pressure drag of the nose replaced, above Mach 1, by the pressure drag OpenRocket's public interface reports for the nose; everything else in the drag stays HPR Sim's. The nose's line is the apogee before that swap less the apogee after it. The rest of the drag is the apogee after it less the apogee on OpenRocket's whole drag, so the two sum to the drag part, and the run stops if they don't on a flight.

The line's flights are those whose own HPR Sim flight passes Mach 1 with a tangent-ogive nose at the front of the airframe: 3 of the flights both simulators fly. Of those, 3 are swapped.

| over the 3 flights swapped | mean | median | mean absolute |
|---|---:|---:|---:|
| the nose's pressure drag above Mach 1 | -1.32% | -0.91% | 1.32% |
| the rest of the drag | -2.30% | -2.10% | 2.86% |
| the drag part | -3.62% | -4.49% | 3.74% |

Each is per cent of OpenRocket's apogee. The top Mach numbers of these flights, by HPR Sim's own flights, average 1.08, and 0 of the 3 pass Mach 1.3, from which the public probe shows OpenRocket giving the nose almost no pressure drag. The line is measured that far past Mach 1, and says nothing of a faster flight.

A positive line means HPR Sim climbs higher on its own nose drag than on OpenRocket's, a negative one lower. A flight of the line that is not swapped is counted under the first reason that applies:

| why a flight is skipped | flights |
|---|---:|
| the design holds more than one nose cone, and no probe shows how OpenRocket's column counts a repeated nose | 0 |
| the flight is not split, as counted above | 0 |
| OpenRocket's record holds no column for the nose | 0 |
| the design states the nose's drag, so HPR Sim has no pressure drag of its own to swap | 0 |
| HPR Sim fails the flight with the column swapped in, or the flight leaves the Mach numbers the column covers | 0 |

### The drag part by Mach band

For M1.14i1 (ADR-359), the drag part is split by the Mach number the drag acts at. On OpenRocket's thrust and mass, HPR Sim flies with OpenRocket's drag coefficient in place of its own below Mach 0.8 only, then below Mach 1.2 too, then at every Mach number. Outside the bands swapped the drag is HPR Sim's own, so at a band's edge the coefficient steps from one program's to the other's. A band's part is the apogee before its swap less the apogee after it. The three sum to the drag part: the last of these flights is the split's flight on OpenRocket's whole drag, and the run stops on a flight where it isn't. A swap that changes no drag the flight reads leaves the flight the same to the last digit, so a flight has a part in a band when its part there is not zero: the swap changed the flight. Those are the flights that reach the band, or come close enough that a step of the integrator reads the drag inside it. Like the split, the parts are code against code.

Of the 68 flights split, 68 are split by band; on 0 HPR Sim failed a flight with a band swapped.

| band | flights with a part in it | mean | median | mean absolute | mean absolute over those flights | flights it dominates | flights where it is over 1% |
|---|---:|---:|---:|---:|---:|---:|---:|
| below Mach 0.8 | 68 | -0.61% | -0.63% | 1.07% | 1.07% | 50 | 30 |
| Mach 0.8 to 1.2 | 28 | -0.01% | +0.00% | 0.33% | 0.81% | 17 | 6 |
| above Mach 1.2 | 7 | +0.02% | +0.00% | 0.02% | 0.19% | 1 | 0 |
| the drag part | 68 | -0.60% | -0.64% | 1.37% |  |  |  |

Each percentage is a share of OpenRocket's apogee, over the 68 flights split by band, but for the column over the flights with a part in the band. A band dominates a flight when its part's absolute value is the largest of the three, the slower band if two tie. The last column counts the flights where that absolute value is over 1%.

A band's part depends on the speed the slower bands' swaps leave the flight with. So each band is also swapped alone, first: on HPR Sim's own thrust and mass, with its own drag in the other two bands.

| band, swapped alone | flights it changes | mean | median | mean absolute |
|---|---:|---:|---:|---:|
| below Mach 0.8 | 68 | -0.61% | -0.63% | 1.07% |
| Mach 0.8 to 1.2 | 28 | -0.01% | +0.00% | 0.33% |
| above Mach 1.2 | 7 | +0.02% | +0.00% | 0.02% |
| every band: the drag part, swapped first |  | -0.61% | -0.64% | 1.37% |

The flights with a band swapped alone are also set beside the logs. Of the flights compared with a log above, 60 are split by band. Each row is the apogee less the logged one, over the logged one, on those flights: HPR Sim's own flight; HPR Sim on OpenRocket's drag in one band alone; HPR Sim on OpenRocket's whole drag; and OpenRocket's own flight. A row moves a flight when its apogee is not that of HPR Sim's own flight, and the last two columns count the moved flights that come nearer their log than HPR Sim's own flight, and the ones that go farther.

| HPR Sim's drag | flights moved | mean | median | mean absolute | flights nearer their log | flights farther from it |
|---|---:|---:|---:|---:|---:|---:|
| its own |  | +6.21% | +6.10% | 10.90% |  |  |
| OpenRocket's below Mach 0.8, its own above | 60 | +6.81% | +6.67% | 11.27% | 26 | 34 |
| OpenRocket's from Mach 0.8 to 1.2, its own elsewhere | 25 | +6.15% | +6.38% | 10.84% | 14 | 11 |
| OpenRocket's above Mach 1.2, its own below | 7 | +6.19% | +6.10% | 10.91% | 5 | 2 |
| OpenRocket's at every Mach number | 60 | +6.73% | +6.31% | 11.22% | 24 | 36 |
| OpenRocket's own flight, for comparison | 60 | +6.72% | +6.08% | 11.26% | 26 | 34 |

A row nearer the logs doesn't show that OpenRocket's drag is the truer one in that band. Both simulators climb above the logs on average, so more drag from any cause moves the mean toward them, and a wrong mass or thrust would read the same way. The rows aren't a model HPR Sim could fly either: the coefficient is read along OpenRocket's own flight of the same design. They say which band's difference the comparison with the logs feels.

### The part below Mach 0.8 by term

For M1.14i2 (ADR-359), the band's part below Mach 0.8 is split by the term of the drag it comes from. OpenRocket's flight data splits its drag coefficient into friction, pressure and base; the rest is the coefficient less the three. OpenRocket books a launch lug and rail buttons under pressure and a stated drag coefficient in the rest, so HPR Sim's pressure takes its launch lugs and rail buttons with it, and its rest is its stated coefficients. On OpenRocket's thrust and mass, HPR Sim flies with OpenRocket's friction in place of its own below Mach 0.8, then its pressure too, then its base, then its rest. A term's part is the apogee before its swap less the apogee after it. The four sum to the band's part: the last of these flights flies OpenRocket's whole drag below Mach 0.8, as the band's does, and the run stops on a flight where they don't agree. Like the bands, the parts are code against code.

Of the 68 flights split, 68 are split by term.

| term | flights with a part in it | mean | median | mean absolute | flights it dominates | flights where it is over 1% |
|---|---:|---:|---:|---:|---:|---:|
| friction | 68 | -0.17% | -0.16% | 0.17% | 4 | 0 |
| pressure, launch lugs and rail buttons among it | 68 | -0.62% | -0.10% | 0.65% | 22 | 12 |
| base | 68 | +0.18% | +0.21% | 0.69% | 42 | 18 |
| the rest: stated drag coefficients | 0 | +0.00% | +0.00% | 0.00% | 0 | 0 |
| the part below Mach 0.8 | 68 | -0.61% | -0.63% | 1.07% |  |  |

Each percentage is a share of OpenRocket's apogee, over the 68 flights split by term. A term dominates a flight when its part's absolute value is the largest of the four, the earlier term if two tie. A positive part means HPR Sim climbs higher on its own term than on OpenRocket's: its term is the lower of the two.

Of friction, pressure and base, base has the largest mean absolute part: M1.14i2's measured reference is of that term.

Each term is also swapped alone, first: on HPR Sim's own thrust and mass, with its own drag in the other terms and above Mach 0.8. The base is swapped alone a second time only while a motor burns, HPR Sim's own base drag after burnout. Both codes keep the whole base's drag under thrust (OpenRocket as 24.12 has it).

| term, swapped alone | flights it changes | mean | median | mean absolute |
|---|---:|---:|---:|---:|
| friction | 68 | -0.17% | -0.16% | 0.17% |
| pressure, launch lugs and rail buttons among it | 68 | -0.62% | -0.10% | 0.65% |
| base | 68 | +0.16% | +0.20% | 0.67% |
| the rest: stated drag coefficients | 0 | +0.00% | +0.00% | 0.00% |
| base, only while a motor burns | 68 | +0.08% | +0.06% | 0.19% |
| every term: the band below Mach 0.8, swapped alone |  | -0.61% | -0.63% | 1.07% |

The flights with a term swapped alone are also set beside the logs: of the flights compared with a log, 60 are split by term. Each row is the apogee less the logged one, over the logged one, and counts the flights it moves nearer their log than HPR Sim's own flight and farther from it, as the bands' rows do.

| HPR Sim's drag | flights moved | mean | median | mean absolute | flights nearer their log | flights farther from it |
|---|---:|---:|---:|---:|---:|---:|
| its own |  | +6.21% | +6.10% | 10.90% |  |  |
| OpenRocket's friction below Mach 0.8 | 60 | +6.38% | +6.22% | 10.97% | 15 | 45 |
| OpenRocket's pressure below Mach 0.8 | 60 | +6.81% | +6.40% | 11.00% | 27 | 33 |
| OpenRocket's base below Mach 0.8 | 60 | +6.04% | +5.59% | 11.08% | 23 | 37 |
| OpenRocket's rest below Mach 0.8 | 0 | +6.21% | +6.10% | 10.90% | 0 | 0 |
| OpenRocket's below Mach 0.8, its own above | 60 | +6.81% | +6.67% | 11.27% | 26 | 34 |

As with the bands, a row nearer the logs doesn't show that OpenRocket's term is the truer one: both simulators climb above the logs on average, so more drag from any cause moves the mean toward them. The terms say where to look for a measurement; a measured reference says which code is nearer it.

The measured reference of the base term below Mach 0.8 is the base drag of the Hermes A-3A drag model A(1) in free flight, power on and power off (NACA RM SL55F15, Fig. 20, its faired curves' error believed to be less than ±0.005), read off the figure to ±0.001 more (validation/fixtures/aero/base-drag-under-power.json). Each coefficient is on the model's largest cross-section. HPR Sim keeps the whole base's coasting drag while a motor burns. Beside it, the same value on the base less the nozzle exit, the annulus the report measured on.

| Mach | measured power off | HPR Sim power off | difference | measured under power | HPR Sim under power | difference | on the exit annulus | difference |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0.65 | 0.0127 | 0.0347 | +0.0220 | 0.0270 | 0.0347 | +0.0077 | 0.0211 | -0.0059 |
| 0.70 | 0.0105 | 0.0352 | +0.0247 | 0.0244 | 0.0352 | +0.0108 | 0.0215 | -0.0029 |
| 0.75 | 0.0096 | 0.0359 | +0.0263 | 0.0221 | 0.0359 | +0.0138 | 0.0219 | -0.0002 |
| 0.79 | 0.0086 | 0.0366 | +0.0280 | 0.0204 | 0.0366 | +0.0162 | 0.0223 | +0.0019 |

Power off, HPR Sim's value is 2.7 to 4.3 times the measured. The jet raises the measured base drag to 2.1 to 2.4 times its power-off value, where HPR Sim's keeps it: with the power-off value as measured, that rule would read low by 0.0118 to 0.0143.

## The tip-off phase (M1.14b14)

Each flight compared is flown with the tip-off phase, HPR Sim's default, and again guided. With the phase, once the guide ahead of the aft-most one leaves the rail, the rocket pivots about its last guide until that one leaves too. Guided is the flight with the phase off, held straight to its last guide: the row "hpr held straight on the rail" above. A design with fewer than two guides at different stations has no such stretch and flies as it did. The move is the apogee with the phase less the apogee guided, over the apogee guided; still air is the day's air with its wind taken out, so that what the phase moves there is gravity's turn about the last guide alone. The public flights' table and what it means are in [the tip-off flights' report](tip-off-flights.md).

| | compared | with two or more guides at different stations |
|---|---:|---:|
| flights | 60 | 23 |
| designs | 42 | 20 |

Of the flights with two guides, 11 fly from a vertical rail, where gravity has no moment about the last guide: the collection flies one wherever a flight's tilt is not known.

The phase's apogee moves in the day's wind, for the flights with two guides, in bins of 0.1% of the apogee guided, each from its lower edge up to its upper one, a bin holding fewer than five merged with its smaller neighbor:

| move | flights |
|---|---:|
| -0.3% to 0.0% | 5 |
| 0.0% to +0.5% | 18 |

The phase's apogee moves in still air, for the flights with two guides, in bins of 0.1% of the apogee guided, each from its lower edge up to its upper one, a bin holding fewer than five merged with its smaller neighbor:

| move | flights |
|---|---:|
| -0.4% to 0.0% | 17 |
| 0.0% to +0.1% | 6 |

Of the 23 flights with two guides: in the wind, how many it raised, left within 1 cm and lowered is held back; in still air, the phase raised 0, left 14 within 1 cm and lowered 9. A group of counts is held back where any count in it would be one to four. It moved 13 away from the log and 10 toward it. The change in the mean absolute error is the flights moved away's part (+0.0149 points) plus the flights moved toward's (-0.0105 points), each rounded on its own.

Over every flight compared, guided, the mean absolute apogee error is 10.898% and the mean +6.206%; with the phase, 10.902% and +6.216%: a change of +0.0043 points in the mean absolute error.

## What the bias is sensitive to (issue #479)

HPR Sim's apogees run high on these flights. Two causes that could be that large are drag the component buildup leaves out and an as-built mass above the design file's ([the research note on the bias](../../docs/research/apogee-bias.md)). To size each on these rockets, every flight compared is flown again with one input moved, each run once, the rest as above: every stage's mass without its motors 5% higher, the zero-lift drag coefficient 10% higher, and every motor's total impulse 3% lower (its thrust and its propellant's mass both scaled, its burn time kept). These are sensitivity runs, not a correction: no default of HPR Sim changes. The move is each flight's apogee less its apogee as the report flies it, over that apogee; its rate is the mean move per 1% more of the input. The last column is the change in the input that would take the mean error of the report's own run to zero, on the straight line through that run's mean error and this one's: a reach, not a fit. It is drawn in the errors, which are per cent of the logged apogee, so it is not the mean error over the rate, which is per cent of HPR Sim's.

| run | mean | mean absolute | the apogee's mean move | per 1% more of the input | to take the mean to zero |
|---|---:|---:|---:|---:|---:|
| as the report flies it | +6.22% | 10.90% |  |  |  |
| dry mass +5% | +3.44% | 9.67% | -2.59% | -0.519% | +11.2% |
| drag coefficient ×1.1 | +1.74% | 9.28% | -4.22% | -0.422% | +13.9% |
| total impulse −3% | +2.85% | 9.45% | -3.15% | +1.051% | -5.5% |

### One smooth finish on every part (issue #585)

Of the 288 outside parts of the distinct designs these flights fly, 178 carry OpenRocket's regular paint, 60 µm, which the `.ork` reader also gives a part that states no finish, and 51 its polished finish, which the reader flies at 2 µm. Automotive-type paint, gel coat and sanded fiberglass measured in published work convert to about 0.1 to 14 µm of sand-grain roughness at 2 to 6 times their Ra; coarse marine coatings and sanded wood read higher ([the research note on hobby finishes](../../docs/research/hobby-finish-roughness.md)). To size what a truer finish would do, every flight compared is flown twice more with every part at one finish, each run once, the rest as above: Hoerner's optimum paint-sprayed surface, 5 µm, and a polished one, 0.5 µm (Barrowman 1967 Table 4-1). The 5 µm run makes the parts at 2 µm rougher. A finish changes the skin friction alone. These are sensitivity runs, not a correction: no default of HPR Sim changes, and no flight's own finish is known to be 5 or 0.5 µm.

| run | mean | mean absolute | the apogee's mean move |
|---|---:|---:|---:|
| as the report flies it | +6.22% | 10.90% |  |
| every part at 5 µm, an optimum paint-sprayed surface | +11.58% | 12.86% | +5.39% |
| every part at 0.5 µm, a polished surface | +11.63% | 12.90% | +5.43% |

Each run's errors split by the design's widest mass override, as the next subsection splits the report's own:

| the design's widest mass override | flights | as the report flies it, mean | every part at 5 µm, an optimum paint-sprayed surface, mean | every part at 0.5 µm, a polished surface, mean |
|---|---:|---:|---:|---:|
| a stage's override, covering its parts | 34 | +10.56% | +13.83% | +13.88% |
| no stage's override covering its parts | 26 | +0.54% | +8.64% | +8.68% |

### The bias by the design's mass override

Each flight's design file is sorted by its widest mass override, as `scripts/collection-mass-overrides.py` reads it: a stage's that covers its parts (OpenRocket's guides advise one to match a weighed rocket), another part's that covers the parts inside it, or parts' own only. Of the 34 flights with a stage's override, 34 override every stage of their design that way, the whole rocket's mass but its motors. A file doesn't record whether such a mass was weighed or copied from a catalog or a drawing: of the 34, 0 say so in a comment on that stage or on the rocket (a word such as "weighed"), and the other 34 can't be classed either way. If an as-built mass above the file's were the main cause of the bias, and these overrides weighed masses, the flights with no such override would read higher than the others by about the gap [the as-built mass note](../../docs/research/as-built-mass-growth.md) expects; if the bias held on the flights with one, under-counted mass would not be its main cause.

| the design's widest mass override | flights | mean | mean absolute |
|---|---:|---:|---:|
| a stage's override, covering its parts | 34 | +10.56% | 13.82% |
| no stage's override covering its parts | 26 | +0.54% | 7.09% |

The flights with a stage's override read +10.56% on average and those without +0.54%. Were the overrides weighed masses, the bias holding where a stage's mass is overridden, and no smaller there, would rule out under-counted mass as its main cause. But 0 of the 34 files say so, so the split can't settle it alone. And 23 of the 34 flights with a stage's override come from the two sources pooled below, whose high errors [the research note on early deployments](../../docs/research/early-deployment-bias.md) traces to their rockets rather than their charges, so the split can't tell the override from the source either.

The flights with no stage's override covering its parts, by their widest:

| the design's widest mass override | flights | mean | mean absolute |
|---|---:|---:|---:|
| an assembly's override, covering its parts | 6 | -1.06% | 6.48% |
| parts' overrides only (or a stage's not covering its parts), or none | 20 | +1.02% | 7.27% |

### The bias by the input it is most sensitive to

Each flight is put with the input whose 1% moves its apogee furthest either way: its run's move over the run's step, so that the steps' sizes don't decide.

| the input it is most sensitive to | flights | mean | mean absolute |
|---|---:|---:|---:|
| dry mass | 0 |  |  |
| drag coefficient | 2 | held back | held back |
| total impulse | 58 | held back | held back |

This split's errors are held back, its counts given: a group of fewer than 5 flights, in it or in the split it divides, would give those flights' errors nearly alone, or let them follow from the other groups' by subtraction.

### The two sources with the most early deployments

Most of the flights flagged as deploying before apogee come from two sources, teams or fliers ([the research note on early deployments](../../docs/research/early-deployment-bias.md)). Their flights are counted here pooled, never by source, beside the other flights compared: by their design's widest mass override, and by how many outside parts (nose, body tubes, transitions, fins, lugs and rail buttons) of their distinct designs state no surface finish or fly regular paint, the finish OpenRocket and HPR Sim give a part that states none.

| | the 2 sources pooled | the other flights |
|---|---:|---:|
| flights | 24 | 36 |
| of those, flagged early | 15 | 4 |
| distinct designs | 10 | 32 |
| flights whose widest override is a stage's, covering its parts | 23 | 11 |
| an assembly's, covering its parts | 0 | 6 |
| parts' only (or a stage's not covering its parts) | 0 | 19 |
| none | 1 | 0 |
| outside parts of the distinct designs | 52 | 236 |
| of those, stating no finish | 0 | 0 |
| of those, flying regular paint (no finish, `normal`, or a word HPR Sim's reader doesn't know) | 2 (4%) | 176 (75%) |

OpenRocket flies regular paint, 60 µm, on a part that states no finish or a word it doesn't know, as HPR Sim's reader does (`validation/oracles/openrocket/finish.py`). A file doesn't say whether a part's `normal` was chosen.

## Sources

Flight data published by university rocketry teams, rocketry courses and hobbyists on GitHub, team websites and The Rocketry Forum.

Generated using Copernicus Climate Change Service information 2026. Contains modified Copernicus Climate Change Service information 2026 (the Earth Data Hub subsets). Neither the European Commission nor ECMWF is responsible for any use that may be made of the Copernicus information or data it contains. ERA5: Hersbach, H. et al. (2020), *The ERA5 global reanalysis*, Q. J. R. Meteorol. Soc. 146, 1999–2049, <https://doi.org/10.1002/qj.3803>; ERA5 hourly data on single levels (<https://doi.org/10.24381/cds.adbb2d47>) and on pressure levels (<https://doi.org/10.24381/cds.bd0915c6>), Copernicus Climate Data Store.
