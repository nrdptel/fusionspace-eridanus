# The open benchmark: scores

Written by `cargo xtask benchmark` from the [cases](../benchmark/cases.json) and the [predictions files](../benchmark/predictions/). What the flights are, how to enter a simulator and what a score means: [The open benchmark](https://hpr.fusionspace.co/benchmark.html).

- **The rule:** A simulator gives one number a flight: the greatest height its rocket's center of mass reaches above where it started on the pad, in meters, as a true height. The scorer turns it into what the flight's altimeter would read there: the pressure of the case's own air at that height, as an altitude in the 1976 US Standard Atmosphere, in its geopotential meters, less the same at the pad. The error is that reading less the logged apogee, over the logged apogee.
- **The cases:** version 1, 12 real flights of 11 rockets. Scores on different versions don't compare.
- **The order:** most flights flown first, then the smallest mean absolute error.

## Scores

| simulator | its drag | flights flown | mean absolute error (%) | mean error (%) | within 5% | mean absolute error, in the day's own air (%) | mean absolute error, every log a true height (%) | both (%) |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| HPR Sim 0.2.3 | its own, from the design | 12 of 12 | 8.83 | −4.61 | 3 | 5.70 over 9 | 8.00 | 5.34 over 9 |
| OpenRocket 24.12 | its own, from the design | 12 of 12 | 9.26 | −6.02 | 4 | 5.89 over 9 | 8.05 | 5.00 over 9 |

- **HPR Sim, as its file says:** `cargo xtask real-flights`: each flight on the case's design, motor, launch and weather, with HPR Sim's default settings. A correction fitted to other flights, a 0.94 scale on every motor's impulse, was turned down because it made these flights worse (decision record ADR-348). So every log here is named as used. Logs its file names as used to set, choose or turn down anything: all 12.
- **OpenRocket, as its file says:** `validation/oracles/openrocket/benchmark.py`: each flight on the case's design, motor, launch and wind, in OpenRocket's standard atmosphere set through the pad's temperature and pressure. Its settings are its defaults on the WGS 84 ellipsoid, or, for Macie XL, the ones stored in the rocket's own file. This project flew it, and used no log to set it up. What OpenRocket's developers used isn't known here. Logs its file names as used to set, choose or turn down anything: none.

## Two simulators at a time

Each pair on the flights both flew.

- **HPR Sim and OpenRocket**, 12 flights of 11 rockets: mean absolute error 8.83% and 9.26%. The first less the second is −0.43 points. Its 95% interval, a paired bootstrap that draws whole rockets (10,000 resamples, seed 26), runs from −1.56 to +0.60 points, which holds zero: these flights don't settle which is closer. HPR Sim was closer on 7, OpenRocket on 5.

## HPR Sim with the whole base under power

While a motor burns, HPR Sim takes the motor case's area off its base drag, and OpenRocket 24.12 keeps the whole base. Measurements don't support HPR Sim's rule ([issue #633](https://github.com/nrdptel/fusionspace-eridanus/issues/633)). Flown again with the whole base kept ([the flights](../benchmark/checks/hpr-sim-whole-base.json)), HPR Sim's mean absolute error is 9.25% and its mean error −6.06%, on 12 flights. Against OpenRocket's 9.26% that is a difference of less than 0.01 points, HPR Sim's less OpenRocket's. It is then closer on 4 and OpenRocket on 8.

## Flight by flight

What each altimeter logged, and what it would read at each simulator's apogee.

| flight | altimeter | logged apogee (m) | HPR Sim (m) | HPR Sim's error (%) | OpenRocket (m) | OpenRocket's error (%) |
|---|---|---:|---:|---:|---:|---:|
| Bella Lui, EPFL Rocket Team, 2020 (K828FJ) | barometric, assumed | 459.0 | 464.1 | +1.11 | 461.9 | +0.63 |
| NDRT 2020, Notre Dame Rocketry Team (L1395) | barometric | 1320.4 | 1457.5 | +10.39 | 1425.8 | +7.98 |
| Prometheus, Western Engineering, Spaceport America Cup 2022 (M1520) (in another day's air) | barometric | 3895.8 | 3536.6 | −9.22 | 3413.4 | −12.38 |
| Juno III, Projeto Jupiter, Spaceport America Cup 2023 (the team's motor) | barometric | 3151.5 | 2976.7 | −5.55 | 2833.1 | −10.10 |
| Cavour, Politecnico di Torino, EuRoC 2023 (L995) | barometric, assumed | 2785.0 | 2945.5 | +5.76 | 2911.7 | +4.55 |
| Genesis, EuRoC 2023 (L995) | barometric, assumed | 2916.7 | 2745.2 | −5.88 | 2700.6 | −7.41 |
| Lince, EuRoC 2023 (M1101) | barometric, assumed | 3587.7 | 3728.0 | +3.91 | 3674.5 | +2.42 |
| Astra, Faraday Rocketry UPV, EuRoC 2022 (L1350) | barometric, assumed | 3249.5 | 3037.1 | −6.54 | 3028.8 | −6.79 |
| Andromeda, Aristotle Space and Aeronautics Team, EuRoC 2022 (the team's curve) | barometric, assumed | 3438.5 | 3580.6 | +4.13 | 3570.6 | +3.84 |
| Erebus 11, BME Suborbitals, EuRoC 2022 (a Cesaroni Pro54 K) | barometric, assumed | 3001.8 | 2759.6 | −8.07 | 2723.3 | −9.28 |
| Macie XL, flight 1 (AeroTech I284W) (in the standard atmosphere) | barometric | 842.8 | 706.0 | −16.23 | 704.3 | −16.43 |
| Macie XL, flight 2 (Cesaroni 601I350-16A) (in the standard atmosphere) | barometric | 977.8 | 692.6 | −29.16 | 691.6 | −29.27 |

## Known issues

Open issues that bear on numbers in this report, each with what it covers. None of them changes a number here. Each says which way it may err, or that the way is not measured.

- [issue #633](https://github.com/nrdptel/fusionspace-eridanus/issues/633): while a motor burns, HPR Sim takes the motor case's whole cross-section off its base drag. The wind-tunnel tests the issue cites don't support that, and too little drag raises HPR Sim's apogees. **Covers:** HPR Sim's error on every flight, its means, and its lead over any simulator that keeps the whole base (sized above).
- [issue #674](https://github.com/nrdptel/fusionspace-eridanus/issues/674): the altimeter is taken as barometric without evidence of how it made its height, none is calibrated, and the design's fin edges are guesses (evidence row [G21](../../docs/evidence.md#g21)). If the log gives a height climbed, HPR Sim's heights must be read as heights too. On a day warmer than the standard atmosphere, HPR Sim's heights then rise: a high apogee error grows and a low one shrinks. A colder day does the reverse, and a climb's RMS may move either way. **Covers:** bella-lui, cavour, genesis and lince: every simulator's error on each, and every mean that includes it (what is said of HPR Sim's heights holds for any simulator's).
- [issue #676](https://github.com/nrdptel/fusionspace-eridanus/issues/676): no flight here is held out from every choice of model and every fit with its prediction written before its log is read (evidence row [G24](../../docs/evidence.md#g24)). A flight predicted first had its prediction written first, but the model has changed since. So these errors don't yet measure a flight the model has never seen, and which way that moves them is not measured. **Covers:** every score: the logged apogees are public.
- [issue #1403](https://github.com/nrdptel/fusionspace-eridanus/issues/1403): the altimeter is taken as barometric without evidence of its make or sensor, and the prediction is read the same way (evidence row [G39](../../docs/evidence.md#g39)). If the log gives a height climbed, HPR Sim's heights must be read as heights too. On a day warmer than the standard atmosphere, HPR Sim's heights then rise: a high apogee error grows and a low one shrinks. A colder day does the reverse. **Covers:** astra, andromeda and erebus-11: every simulator's error on each, and every mean that includes it (what is said of HPR Sim's heights holds for any simulator's).

## Sources

The ERA5 weather here is read from the files RocketPy's examples read: generated using Copernicus Climate Change Service information 2026, and contains modified Copernicus Climate Change Service information 2026. Neither the European Commission nor ECMWF is responsible for any use that may be made of the Copernicus information or data it contains. ERA5: Hersbach, H. et al. (2023), *ERA5 hourly data on pressure levels from 1940 to present*, Copernicus Climate Change Service (C3S) Climate Data Store (CDS), <https://doi.org/10.24381/cds.bd0915c6>, licensed CC BY 4.0 (<https://creativecommons.org/licenses/by/4.0/>).
