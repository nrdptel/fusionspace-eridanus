# hpr's residuals against the logs of real flights

Written by `cargo xtask real-flights` ([M7.3a][m7-3a], decision [ADR-314][adr-314]). [How to read them][site].

- **What is flown:** the 7 flights the [real-flights report][real] compared first, each flown to the ground in its ERA5 air and wind, on hpr's own drag, under the parachutes its example's notebook gives it. A flight whose log gives no liftoff is named after the rest, with the reason, and has no residuals.
- **A residual** is the logged value less the simulated one. Positive: the log read higher, or faster upward, than the simulation. A descent's rate is a size, so there a positive residual in the readings means the log fell faster.
- **Heights** are the log's own samples, above its pad, unsmoothed. The simulation's are read as the log's altimeter would read them. **Speeds** are the smoother's, taken from the log with any GNSS set aside, against the rate at which the same altimeter's reading would change.
- **The clocks** are lined up by what one reader calls liftoff on each. Their bound is rounded up.
- **Tests:** a noise-free 20 Hz log of a flight against itself, its ignition on a sample, leaves an RMS under 1 m (3.3 ft). With ignition midway between a 0.2 s log's samples, on the test's flight of 180 m/s (591 ft/s) at burnout, the clocks alone leave an ascent RMS of about 10 m (33 ft). Each flight's simulated apogee, read by the log's reader, stays within 0.5 m (1.6 ft) of the flight's own event.
- A residual is one flight against one simulation. It doesn't say which is wrong.

[m7-3a]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-3a
[adr-314]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0314-m7-3-in-five-residuals-first.md
[site]: https://hpr.fusionspace.co/comparing-a-flight.html
[real]: real-flights.md

## Known issues

Open issues that bear on numbers in this report, each with what it covers. None of them changes a number here. Each says which way it may err, or that the way is not measured.

- [issue #674](https://github.com/nrdptel/fusionspace-eridanus/issues/674): the altimeter is taken as barometric without evidence of how it made its height, none is calibrated, and the design's fin edges are guesses (evidence row [G21](../../docs/evidence.md#g21)). If the log gives a height climbed, HPR Sim's heights must be read as heights too. On a day warmer than the standard atmosphere, HPR Sim's heights then rise: a high apogee error grows and a low one shrinks. A colder day does the reverse, and a climb's RMS may move either way. **Covers:** bella-lui, genesis and lince: each one's height and speed residuals, and its readings' differences.
- [issue #676](https://github.com/nrdptel/fusionspace-eridanus/issues/676): no flight here is held out from every choice of model and every fit with its prediction written before its log is read (evidence row [G24](../../docs/evidence.md#g24)). A flight predicted first had its prediction written first, but the model has changed since. So these errors don't yet measure a flight the model has never seen, and which way that moves them is not measured. **Covers:** all 6 flights' apogee residuals.
- [issue #1344](https://github.com/nrdptel/fusionspace-eridanus/issues/1344): a barometer's port or vent can make its trace read tens to hundreds of meters off during the climb, on documented flights the issue cites. A trace read low makes a simulation that climbs too slowly look closer, so a climb's RMS and residuals may flatter it. They carry no band for it. **Covers:** bella-lui, ndrt-2020, prometheus-2022, juno-iii, genesis and lince: each one's ascent height and speed residuals and their RMS, and its top vertical speed's difference.

## Bella Lui, EPFL Rocket Team, 2020 (K828FJ)

Altimeter: barometric, assumed, read as a barometer. 768 log samples; clocks lined up within 3.14 s; the log reads a landing.

Height:

| phase | from (s) | to (s) | samples | mean (m) | RMS (m) | largest (m) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascent | 0.00 | 10.39 | 176 | +0.7 | 2.8 | +9.4 | 1.86 |
| descent | 10.39 | 34.32 | 393 | -5.9 | 7.8 | -15.9 | 28.62 |

Speed:

| phase | from (s) | to (s) | samples | mean (m/s) | RMS (m/s) | largest (m/s) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascent | 0.00 | 10.39 | 176 | -0.2 | 1.6 | +7.3 | 1.50 |
| descent | 10.39 | 34.32 | 393 | -0.4 | 1.9 | -5.1 | 26.40 |

Readings, the simulation read as the log is:

| reading | logged | its 90% interval | provenance | simulated | logged less simulated |
|---|---:|---:|---|---:|---:|
| apogee (m) | 458.96 | 416.65 to 501.56 | measured | 460.69 | -1.73 |
| time to apogee (s) | 10.39 | none stated | measured | 10.35 | +0.04 |
| top vertical speed (m/s) | 91.54 | 85.25 to 96.60 | derived | 85.49 | +6.05 |
| top acceleration (m/s²) | withheld |  |  | withheld |  |
| burnout (s) | at least 1.86 | none stated | derived | at least 2.04 |  |
| flight time (s) | 34.32 | 31.87 to 37.36 | measured | 34.98 | -0.66 |
| descent under the drogue (m/s) | withheld |  |  | withheld |  |
| main's opening (m) | withheld |  |  | withheld |  |
| descent under the main (m/s) | 19.16 | 18.21 to 20.12 | derived | 18.64 | +0.52 |

## NDRT 2020, Notre Dame Rocketry Team (L1395)

Altimeter: barometric, read as a barometer. 1819 log samples; clocks lined up within 1.83 s; the log reads a landing.

Height:

| phase | from (s) | to (s) | samples | mean (m) | RMS (m) | largest (m) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascent | 0.00 | 16.80 | 336 | -82.0 | 89.1 | -121.7 | 16.75 |
| descent | 16.80 | 84.55 | 1356 | -55.3 | 71.1 | -139.3 | 18.65 |

Speed:

| phase | from (s) | to (s) | samples | mean (m/s) | RMS (m/s) | largest (m/s) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascent | 0.00 | 16.80 | 336 | -7.3 | 11.3 | -41.0 | 4.30 |
| descent | 16.80 | 84.55 | 1356 | +1.2 | 5.3 | -18.1 | 64.85 |

Readings, the simulation read as the log is:

| reading | logged | its 90% interval | provenance | simulated | logged less simulated |
|---|---:|---:|---|---:|---:|
| apogee (m) | 1320.36 | 1259.12 to 1382.39 | measured | 1443.88 | -123.52 |
| time to apogee (s) | 16.80 | none stated | measured | 17.38 | -0.58 |
| top vertical speed (m/s) | 168.48 | 151.70 to 181.97 | derived | 179.61 | -11.13 |
| top acceleration (m/s²) | 105.91 | 71.00 to 138.81 | measured | 77.41 | +28.50 |
| burnout (s) | at least 4.65 | none stated | derived | 3.19 |  |
| flight time (s) | 84.55 | 84.85 to 86.35 | measured | 93.80 | -9.25 |
| descent under the drogue (m/s) | 24.09 | 21.30 to 25.25 | derived | 27.54 | -3.45 |
| main's opening (m) | at least 40.55 | none stated | derived | 137.81 |  |
| descent under the main (m/s) | 3.61 | 3.10 to 4.14 | derived | 4.69 | -1.07 |

## Prometheus, Western Engineering, Spaceport America Cup 2022 (M1520)

Altimeter: barometric, read as a barometer. 5712 log samples; clocks lined up within 1.63 s; the log reads a landing; 312 samples after the simulated flight had ended.

Height:

| phase | from (s) | to (s) | samples | mean (m) | RMS (m) | largest (m) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| boost | 0.00 | 4.67 | 467 | -124.1 | 161.0 | -297.6 | 4.54 |
| coast | 4.67 | 28.69 | 2402 | +162.7 | 259.7 | +448.2 | 28.64 |
| descent | 28.69 | 223.01 | 2280 | +365.3 | 390.5 | +504.3 | 37.87 |

Speed:

| phase | from (s) | to (s) | samples | mean (m/s) | RMS (m/s) | largest (m/s) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| boost | 0.00 | 4.67 | 467 | -76.1 | 84.4 | -111.9 | 3.96 |
| coast | 4.67 | 28.69 | 2402 | +33.4 | 44.7 | +104.1 | 8.33 |
| descent | 28.69 | 223.01 | 2280 | -1.1 | 6.8 | -21.5 | 157.51 |

Readings, the simulation read as the log is:

| reading | logged | its 90% interval | provenance | simulated | logged less simulated |
|---|---:|---:|---|---:|---:|
| apogee (m) | 3892.09 | 3714.53 to 4071.94 | measured | 3457.43 | +434.66 |
| time to apogee (s) | 28.69 | none stated | measured | 26.96 | +1.73 |
| top vertical speed (m/s) | withheld |  |  | withheld |  |
| top acceleration (m/s²) | 99.40 | 90.33 to 107.94 | measured | 92.21 | +7.19 |
| burnout (s) | 4.67 | none stated | measured | 4.63 | +0.04 |
| flight time (s) | 223.01 | 223.04 to 224.31 | measured | 199.38 | +23.63 |
| descent under the drogue (m/s) | 26.50 | 25.31 to 27.75 | derived | 26.63 | -0.13 |
| main's opening (m) | 411.51 | none stated | derived | 418.88 | -7.37 |
| descent under the main (m/s) | 6.50 | 6.17 to 6.84 | derived | 7.15 | -0.64 |

## Juno III, Projeto Jupiter, Spaceport America Cup 2023 (the team's motor)

Altimeter: barometric, read as a barometer. 611 log samples; clocks lined up within 2.32 s; the log ends before a landing, so the residuals stop at its end.

Height:

| phase | from (s) | to (s) | samples | mean (m) | RMS (m) | largest (m) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| flight | 0.00 | 29.95 | 600 | +279.6 | 481.2 | +7809.1 | 29.90 |

Speed:

| phase | from (s) | to (s) | samples | mean (m/s) | RMS (m/s) | largest (m/s) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| flight | 0.00 | 29.95 | 600 | +1.6 | 25.1 | -122.0 | 3.10 |

Readings, the simulation read as the log is:

| reading | logged | its 90% interval | provenance | simulated | logged less simulated |
|---|---:|---:|---|---:|---:|
| apogee (m) | withheld |  |  | 2927.89 |  |
| time to apogee (s) | withheld |  |  | 26.53 |  |
| top vertical speed (m/s) | withheld |  |  | 225.62 |  |
| top acceleration (m/s²) | withheld |  |  | withheld |  |
| burnout (s) | withheld |  |  | at least 4.50 |  |
| flight time (s) | withheld |  |  | 155.70 |  |
| descent under the drogue (m/s) | withheld |  |  | withheld |  |
| main's opening (m) | withheld |  |  | withheld |  |
| descent under the main (m/s) | withheld |  |  | 22.66 |  |

## Genesis, EuRoC 2023 (L995)

Altimeter: barometric, assumed, read as a barometer. 17933 log samples; clocks lined up within 1.90 s; the log reads a landing; 402 samples after the simulated flight had ended.

Height:

| phase | from (s) | to (s) | samples | mean (m) | RMS (m) | largest (m) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascent | 0.00 | 23.69 | 2369 | +86.0 | 129.4 | +230.0 | 23.68 |
| descent | 23.69 | 175.53 | 14783 | +112.1 | 134.7 | +271.4 | 28.94 |

Speed:

| phase | from (s) | to (s) | samples | mean (m/s) | RMS (m/s) | largest (m/s) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascent | 0.00 | 23.69 | 2369 | +9.5 | 28.5 | -116.6 | 3.24 |
| descent | 23.69 | 175.53 | 14783 | -1.2 | 4.4 | -27.2 | 104.43 |

Readings, the simulation read as the log is:

| reading | logged | its 90% interval | provenance | simulated | logged less simulated |
|---|---:|---:|---|---:|---:|
| apogee (m) | 2915.34 | 2779.59 to 3052.80 | measured | 2688.46 | +226.88 |
| time to apogee (s) | 23.69 | none stated | measured | 22.82 | +0.88 |
| top vertical speed (m/s) | withheld |  |  | withheld |  |
| top acceleration (m/s²) | withheld |  |  | withheld |  |
| burnout (s) | withheld |  |  | withheld |  |
| flight time (s) | 175.53 | 175.00 to 176.78 | measured | 171.28 | +4.25 |
| descent under the drogue (m/s) | 25.68 | 24.52 to 26.89 | derived | 23.68 | +2.00 |
| main's opening (m) | withheld |  |  | 797.36 |  |
| descent under the main (m/s) | withheld |  |  | 11.60 |  |

## Lince, EuRoC 2023 (M1101)

Altimeter: barometric, assumed, read as a barometer. 44454 log samples; clocks lined up within 1.85 s; the log reads a landing.

Height:

| phase | from (s) | to (s) | samples | mean (m) | RMS (m) | largest (m) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascent | 0.00 | 25.91 | 2591 | +7.3 | 67.1 | +136.9 | 8.17 |
| descent | 25.91 | 430.91 | 40501 | -511.6 | 537.8 | -888.5 | 27.63 |

Speed:

| phase | from (s) | to (s) | samples | mean (m/s) | RMS (m/s) | largest (m/s) | at (s) |
|---|---:|---:|---:|---:|---:|---:|---:|
| ascent | 0.00 | 25.91 | 2591 | +158.9 | 785.9 | +5777.2 | 11.32 |
| descent | 25.91 | 430.91 | 40501 | +4.8 | 118.2 | +2388.5 | 28.91 |

Don't go by these speeds: the smoother goes wrong on this log ([issue #1073](https://github.com/nrdptel/fusionspace-eridanus/issues/1073)). It puts the apogee at 5776 m, past the bound of the reading below.

Readings, the simulation read as the log is:

| reading | logged | its 90% interval | provenance | simulated | logged less simulated |
|---|---:|---:|---|---:|---:|
| apogee (m) | 3586.66 | 3420.51 to 3754.93 | measured | 3713.69 | -127.03 |
| time to apogee (s) | 25.91 | none stated | measured | 27.11 | -1.20 |
| top vertical speed (m/s) | withheld |  |  | withheld |  |
| top acceleration (m/s²) | withheld |  |  | withheld |  |
| burnout (s) | withheld |  |  | withheld |  |
| flight time (s) | 430.91 | 430.20 to 432.93 | measured | 550.00 | -119.09 |
| descent under the drogue (m/s) | withheld |  |  | withheld |  |
| main's opening (m) | 3403.33 | none stated | derived | withheld |  |
| descent under the main (m/s) | 8.59 | 8.21 to 8.97 | derived | 7.10 | +1.49 |

## Cavour, Politecnico di Torino, EuRoC 2023 (L995)

Not compared, as nothing lines its log's clock up with the simulation's. The log's liftoff is withheld: only the log's first 3 samples are within the pad's 3.0 m allowance, and one or two of them may be bad, so the rocket may have left the pad before the log starts. Its apogee is still set against the simulation's in the [real-flights report](real-flights.md).

## Sources

The ERA5 weather here is read from the files RocketPy's examples read: generated using Copernicus Climate Change Service information 2026, and contains modified Copernicus Climate Change Service information 2026. Neither the European Commission nor ECMWF is responsible for any use that may be made of the Copernicus information or data it contains. ERA5: Hersbach, H. et al. (2023), *ERA5 hourly data on pressure levels from 1940 to present*, Copernicus Climate Change Service (C3S) Climate Data Store (CDS), <https://doi.org/10.24381/cds.bd0915c6>, licensed CC BY 4.0 (<https://creativecommons.org/licenses/by/4.0/>).
