# The open benchmark: scores

Written by `cargo xtask benchmark` from the [cases](../benchmark/cases.json) and the [predictions files](../benchmark/predictions/). What the flights are, how to enter a simulator and what a score means: [The open benchmark](https://hpr.fusionspace.co/benchmark.html).

- **The rule:** A simulator gives one number a flight: the greatest height its rocket's center of mass reaches above where it started on the pad, in meters, as a true height. The scorer turns it into what the flight's altimeter would read there: the pressure of the case's own air at that height, as an altitude in the 1976 US Standard Atmosphere, in its geopotential meters, less the same at the pad. The error is that reading less the logged apogee, over the logged apogee.
- **The cases:** version 1, 12 real flights of 11 rockets. Scores on different versions don't compare.
- **The order:** most flights flown first, then the smallest mean absolute error.

## Scores

| simulator | its drag | flights flown | mean absolute error (%) | mean error (%) | within 5% | mean absolute error, in the day's own air (%) | mean absolute error, every log a true height (%) | both (%) |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| OpenRocket 24.12 | its own, from the design | 12 of 12 | 9.26 | −6.02 | 4 | 5.89 over 9 | 8.05 | 5.00 over 9 |
| HPR Sim 0.2.3 | its own, from the design | 12 of 12 | 9.37 | −5.41 | 2 | 6.06 over 9 | 8.30 | 5.36 over 9 |

- **OpenRocket, as its file says:** `validation/oracles/openrocket/benchmark.py`: each flight on the case's design, motor, launch and wind, in OpenRocket's standard atmosphere set through the pad's temperature and pressure. Its settings are its defaults on the WGS 84 ellipsoid, or, for Macie XL, the ones stored in the rocket's own file. This project flew it, and used no log to set it up. What OpenRocket's developers used isn't known here. Logs its file names as used to set, choose or turn down anything: none.
- **HPR Sim, as its file says:** `cargo xtask real-flights`: each flight on the case's design, motor, launch and weather, with HPR Sim's default settings. A correction fitted to other flights, a 0.94 scale on every motor's impulse, was turned down because it made these flights worse (decision record ADR-348). So every log here is named as used. Logs its file names as used to set, choose or turn down anything: all 12.

## Two simulators at a time

Each pair on the flights both flew.

- **OpenRocket and HPR Sim**, 12 flights of 11 rockets: mean absolute error 9.26% and 9.37%. The first less the second is −0.11 points. Its 95% interval, a paired bootstrap that draws whole rockets (10,000 resamples, seed 26), runs from −0.71 to +0.63 points, which holds zero: these flights don't settle which is closer. OpenRocket was closer on 8, HPR Sim on 4.

## Flight by flight

What each altimeter logged, and what it would read at each simulator's apogee.

| flight | altimeter | logged apogee (m) | OpenRocket (m) | OpenRocket's error (%) | HPR Sim (m) | HPR Sim's error (%) |
|---|---|---:|---:|---:|---:|---:|
| Bella Lui, EPFL Rocket Team, 2020 (K828FJ) | barometric, assumed | 459.0 | 461.9 | +0.63 | 460.7 | +0.39 |
| NDRT 2020, Notre Dame Rocketry Team (L1395) | barometric | 1320.4 | 1425.8 | +7.98 | 1443.9 | +9.36 |
| Prometheus, Western Engineering, Spaceport America Cup 2022 (M1520) (in another day's air) | barometric | 3895.8 | 3413.4 | −12.38 | 3457.5 | −11.25 |
| Juno III, Projeto Jupiter, Spaceport America Cup 2023 (the team's motor) | barometric | 3151.5 | 2833.1 | −10.10 | 2927.9 | −7.09 |
| Cavour, Politecnico di Torino, EuRoC 2023 (L995) | barometric, assumed | 2785.0 | 2911.7 | +4.55 | 2933.0 | +5.31 |
| Genesis, EuRoC 2023 (L995) | barometric, assumed | 2916.7 | 2700.6 | −7.41 | 2688.5 | −7.82 |
| Lince, EuRoC 2023 (M1101) | barometric, assumed | 3587.7 | 3674.5 | +2.42 | 3713.7 | +3.51 |
| Astra, Faraday Rocketry UPV, EuRoC 2022 (L1350) | barometric, assumed | 3249.5 | 3028.8 | −6.79 | 3018.4 | −7.11 |
| Andromeda, Aristotle Space and Aeronautics Team, EuRoC 2022 (the team's curve) | barometric, assumed | 3438.5 | 3570.6 | +3.84 | 3616.3 | +5.17 |
| Erebus 11, BME Suborbitals, EuRoC 2022 (a Cesaroni Pro54 K) | barometric, assumed | 3001.8 | 2723.3 | −9.28 | 2738.0 | −8.79 |
| Macie XL, flight 1 (AeroTech I284W) (in the standard atmosphere) | barometric | 842.8 | 704.3 | −16.43 | 700.2 | −16.91 |
| Macie XL, flight 2 (Cesaroni 601I350-16A) (in the standard atmosphere) | barometric | 977.8 | 691.6 | −29.27 | 687.6 | −29.68 |

## Known issues

Open issues that bear on numbers in this report, each with what it covers. None of them changes a number here. Each says which way it may err, or that the way is not measured.

- [issue #667](https://github.com/nrdptel/fusionspace-eridanus/issues/667): while a motor burns, HPR Sim keeps the whole base's coasting drag. Tests with a jet put that off either way, and none is a hobby motor's, so HPR Sim's apogees may read low or high for it. **Covers:** HPR Sim's error on every flight, and its means.
- [issue #674](https://github.com/nrdptel/fusionspace-eridanus/issues/674): the altimeter is taken as barometric without evidence of how it made its height, none is calibrated, and the design's fin edges are guesses (evidence row [G21](../../docs/evidence.md#g21)). If the log gives a height climbed, HPR Sim's heights must be read as heights too. On a day warmer than the standard atmosphere, HPR Sim's heights then rise: a high apogee error grows and a low one shrinks. A colder day does the reverse, and a climb's RMS may move either way. **Covers:** bella-lui, cavour, genesis and lince: every simulator's error on each, and every mean that includes it (what is said of HPR Sim's heights holds for any simulator's).
- [issue #676](https://github.com/nrdptel/fusionspace-eridanus/issues/676): no flight here is held out from every choice of model and every fit with its prediction written before its log is read (evidence row [G24](../../docs/evidence.md#g24)). A flight predicted first had its prediction written first, but the model has changed since. So these errors don't yet measure a flight the model has never seen, and which way that moves them is not measured. **Covers:** every score: the logged apogees are public.
- [issue #1403](https://github.com/nrdptel/fusionspace-eridanus/issues/1403): the altimeter is taken as barometric without evidence of its make or sensor, and the prediction is read the same way (evidence row [G39](../../docs/evidence.md#g39)). If the log gives a height climbed, HPR Sim's heights must be read as heights too. On a day warmer than the standard atmosphere, HPR Sim's heights then rise: a high apogee error grows and a low one shrinks. A colder day does the reverse. **Covers:** astra, andromeda and erebus-11: every simulator's error on each, and every mean that includes it (what is said of HPR Sim's heights holds for any simulator's).

## Sources

The ERA5 weather here is read from the files RocketPy's examples read: generated using Copernicus Climate Change Service information 2026, and contains modified Copernicus Climate Change Service information 2026. Neither the European Commission nor ECMWF is responsible for any use that may be made of the Copernicus information or data it contains. ERA5: Hersbach, H. et al. (2023), *ERA5 hourly data on pressure levels from 1940 to present*, Copernicus Climate Change Service (C3S) Climate Data Store (CDS), <https://doi.org/10.24381/cds.bd0915c6>, licensed CC BY 4.0 (<https://creativecommons.org/licenses/by/4.0/>).
