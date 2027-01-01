# Apogee predicted from the boost, on the logs of real flights

This report asks whether apogee predicted from a log cut after burnout comes closer to the logged apogee than the forward simulation, the simulator's flight of the design with nothing fitted. It covers the 7 public logged flights. 2 get a prediction, 2 of them in the case the method is meant for, so it can't yet say at 95% which comes closer. An error is an apogee less the log's, as a share of the log's: + is too high.

Written by `cargo xtask real-flights` ([M7.3d2][m7-3d], decisions [ADR-257][adr-257] §3 and [ADR-325][adr-325]). How the prediction works is on the [fit's page][site].

- **What is flown:** the 7 flights the [real-flights report][real] compared first, each in its ERA5 air, from its example's thrust file, rail and site.
- **The prediction:** the library finds the cut from the samples up to it (the first sample where the climb speed's fall has held 0.75 s and the speed is the lowest of those 0.75 s), cuts the log there, fits it, and flies the fit on to apogee (`hpr_forensics::boost`). A barometer's log whose fitted climb speed reaches 227.7 m/s (747 ft/s) before the cut gets none. Its apogee is read as the forward simulation's is: the standard atmosphere's altitude of the ERA5 pressure at the center of mass, less the pad's.
- **The fit:** least squares, told the design, rail, site and ERA5 air. Its wind is constant with height; what's stated of it is ERA5's, averaged evenly in height from the pad to the forward simulation's apogee. Each parameter is held to what's stated of it (below): the synthetic flights' spreads, not a measure of a real flight's model error.
- **The case the method is meant for:** a cut after the thrust file's burn, on a log whose climb, read whole, stays under 227.7 m/s. A cut less than the burn after liftoff counts as inside it; as liftoff lags ignition, that also takes in a cut up to that lag after the burn's end. The burn is the file's, not scaled by any fit.
- **The interval:** on the difference, flight by flight, between the prediction's absolute error and the forward simulation's. It is the exact sign-flip interval (Hartigan, 1969), whose coverage is at least 95% for independent differences, each drawn symmetric about their center. With 5 flights or fewer, no pattern of signs is rare enough at that level, and it is unbounded.
- **Files:** the logs, thrust files and weather files are read from the pinned RocketPy checkout and never committed; each one's SHA-256 is in the JSON.

[m7-3d]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-3d
[adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
[adr-325]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0325-m7-3d2-the-public-flights-prediction-from-the-boost.md
[site]: https://hpr.fusionspace.co/physics/flight-fit.html#apogee-from-the-boost
[real]: real-flights.md

## Summary

- Every flight with a prediction, as the library gives it, the method's case and the rest together, 2 (bella-lui, ndrt-2020): the prediction's mean absolute apogee error is 2.17% (-1.27% with its sign); the forward simulation's on the same flights 4.87% (+4.87% with its sign); the fit's model at what was stated, nothing fitted, 3.82% (+3.82% with its sign). The prediction's absolute error less the forward simulation's is -2.71 percentage points on average; its exact sign-flip interval: unbounded, as on 2 flights no pattern of signs is rare enough at 95% (it takes 6 flights).
- In the case the method is meant for, 2 (bella-lui, ndrt-2020): the prediction's mean absolute apogee error is 2.17% (-1.27% with its sign); the forward simulation's on the same flights 4.87% (+4.87% with its sign); the fit's model at what was stated, nothing fitted, 3.82% (+3.82% with its sign). The prediction's absolute error less the forward simulation's is -2.71 percentage points on average; its exact sign-flip interval: unbounded, as on 2 flights no pattern of signs is rare enough at 95% (it takes 6 flights).
- Set beside the forward simulation's, the stated model's error shows what the fit's constant wind alone moves; beside the prediction's, what the fit to the boost moves.
- Cut less than the thrust file's burn after liftoff, 0 of the 2 cut: none. The cut waits for the climb speed's fall to hold 0.75 s, so that a dip in a barometer's reading during the boost isn't read as burnout ([#1307](https://github.com/nrdptel/fusionspace-eridanus/issues/1307)).
- Climbing at or past 227.7 m/s, the log read whole: prometheus-2022, cavour, genesis, lince. Top speed withheld for another reason, such as a spike at the top, so the log can't be set against that speed: juno-iii.
- The forward simulation on all 7 flights: mean absolute apogee error 6.39% (-1.09% with its sign).

## Known issues

Open issues that bear on numbers in this report, each with what it covers. None of them changes a number here. Each says which way it may err, or that the way is not measured.

- [issue #674](https://github.com/nrdptel/fusionspace-eridanus/issues/674): the altimeter is taken as barometric without evidence of how it made its height, none is calibrated, and the design's fin edges are guesses (evidence row [G21](../../docs/evidence.md#g21)). If the log gives a height climbed, HPR Sim's heights must be read as heights too. On a day warmer than the standard atmosphere, HPR Sim's heights then rise: a high apogee error grows and a low one shrinks. A colder day does the reverse, and a climb's RMS may move either way. **Covers:** bella-lui, cavour, genesis and lince: each one's apogee errors, and every mean that includes them.
- [issue #676](https://github.com/nrdptel/fusionspace-eridanus/issues/676): no flight here is held out from every choice of model and every fit with its prediction written before its log is read (evidence row [G24](../../docs/evidence.md#g24)). A flight predicted first had its prediction written first, but the model has changed since. So these errors don't yet measure a flight the model has never seen, and which way that moves them is not measured. **Covers:** all 7 flights' forward, stated and predicted apogee errors, and every mean of them.
- [issue #1774](https://github.com/nrdptel/fusionspace-eridanus/issues/1774): bad readings that run past ignition, and a barometer that stalls in the coast, still move the boost cut on synthetic logs, by 1.1 s early to 1.4 s late, each cut after burnout. The moved cut alone shifts those logs' predicted apogees by 3% at most. The fit reads the bad readings too (issue #2059, which the cut's rules don't stop): the runs shift it from 12% low to 14% high, the stalls from 28% low to 7% high, and some logs get no prediction. **Covers:** bella-lui and ndrt-2020: each one's predicted apogee and its error, and every mean and interval of them.

## The prediction

The stated apogee is the fit's model, nothing fitted, in its constant wind.

| flight | outcome | log apogee (m) | predicted (m) | error | forward (m) | forward error | stated (m) | stated error |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Bella Lui, EPFL Rocket Team, 2020 (K828FJ) | predicted | 459.0 | 463.1 | +0.90% | 460.7 | +0.39% | 460.7 | +0.38% |
| NDRT 2020, Notre Dame Rocketry Team (L1395) | predicted | 1320.4 | 1275.0 | -3.43% | 1443.9 | +9.36% | 1416.3 | +7.26% |
| Prometheus, Western Engineering, Spaceport America Cup 2022 (M1520) | no cut: climbing at 229.9 m/s at 4.73 s, too fast | 3895.8 | none | none | 3457.5 | -11.25% | 3570.4 | -8.35% |
| Juno III, Projeto Jupiter, Spaceport America Cup 2023 (the team's motor) | no cut: climbing at 233.7 m/s at 2.80 s, too fast | 3151.5 | none | none | 2927.9 | -7.09% | 2917.3 | -7.43% |
| Cavour, Politecnico di Torino, EuRoC 2023 (L995) | no cut: climbing at 307.0 m/s at 3.20 s, too fast | 2785.0 | none | none | 2933.0 | +5.31% | 2907.5 | +4.40% |
| Genesis, EuRoC 2023 (L995) | no cut: climbing at 229.0 m/s at 3.12 s, too fast | 2916.7 | none | none | 2688.5 | -7.82% | 2687.0 | -7.88% |
| Lince, EuRoC 2023 (M1101) | no cut: climbing at 227.9 m/s at 3.17 s, too fast | 3587.7 | none | none | 3713.7 | +3.51% | 3720.1 | +3.69% |

## The cut

Times are on the log's clock; the burn is the thrust file's, as flown.

| flight | liftoff (s) | cut (s) | top speed before the cut (m/s) | burn (s) | cut in the burn | climbs past 227.7 m/s | forward's largest Mach |
|---|---:|---:|---:|---:|---|---|---:|
| Bella Lui, EPFL Rocket Team, 2020 (K828FJ) | 0.21 | 3.96 | 91.5 | 2.43 | no | no | 0.254 |
| NDRT 2020, Notre Dame Rocketry Team (L1395) | 0.45 | 7.39 | 168.5 | 3.43 | no | no | 0.534 |
| Prometheus, Western Engineering, Spaceport America Cup 2022 (M1520) | 0.23 | none | none | 4.88 | none | yes | 0.931 |
| Juno III, Projeto Jupiter, Spaceport America Cup 2023 (the team's motor) | 0.55 | none | none | 5.69 | none | not read | 0.727 |
| Cavour, Politecnico di Torino, EuRoC 2023 (L995) | none | none | none | 3.60 | none | yes | 0.922 |
| Genesis, EuRoC 2023 (L995) | 0.25 | none | none | 3.60 | none | yes | 0.837 |
| Lince, EuRoC 2023 (M1101) | 0.18 | none | none | 4.67 | none | yes | 0.981 |

## What is stated before a log

Each parameter is held to a normal distribution about its middle, as on the synthetic flights. The wind's middle is each flight's own (below).

| parameter | middle | standard deviation |
|---|---:|---:|
| drag scale | 1.000 | 0.1094 |
| impulse scale | 1.000 | 0.0328 |
| burn time scale | 1.000 | 0.0547 |
| wind toward the east (m/s) | the flight's | 3.8752 |
| wind toward the north (m/s) | the flight's | 3.8752 |
| structure mass scale | 1.000 | 0.0109 |

## The fits

Each log is fitted whole where the analyzer reads its apogee, from a second before liftoff to that apogee, and up to its cut where it has a prediction. A whole-log fit's 90% interval is the standard error times the shares fitted on the synthetic calibration set's whole-log fits. The burn time's scale, which the fit isn't asked for, has none. Nor has the wind on a log with no track, whose shares were fitted with the synthetic flights' own stated wind, nor any fit up to the cut, which no shares were fitted on. A scale is the factor that best fits one flight, not the rocket's drag or motor at every speed; on a real flight the model's own errors go into it.

### Bella Lui, EPFL Rocket Team, 2020 (K828FJ)

Stated wind: 0.67 m/s toward the east, 1.09 m/s toward the north. The fit's model in ERA5's own wind lands +0.000 m from the forward simulation's apogee.

Fitted whole log: residual RMS 2.06 m, misfit share 0.0132, 51 simulations flown.

| parameter | value | standard error | 90% interval |
|---|---:|---:|---:|
| drag scale | 1.013 | 0.103 | 0.875 to 1.129 |
| impulse scale | 0.998 | 0.022 | 0.966 to 1.032 |
| burn time scale | 0.987 | 0.046 | none |
| wind toward the east (m/s) | 0.780 | 3.840 | none |
| wind toward the north (m/s) | 1.247 | 3.797 | none |
| structure mass scale | 1.000 | 0.011 | 0.982 to 1.018 |

Fitted up to the cut: residual RMS 3.04 m, misfit share 0.0380, 37 simulations flown.

| parameter | value | standard error | 90% interval |
|---|---:|---:|---:|
| drag scale | 0.999 | 0.109 | none |
| impulse scale | 1.002 | 0.022 | none |
| burn time scale | 0.993 | 0.048 | none |
| wind toward the east (m/s) | 0.627 | 3.854 | none |
| wind toward the north (m/s) | 1.031 | 3.827 | none |
| structure mass scale | 1.000 | 0.011 | none |

### NDRT 2020, Notre Dame Rocketry Team (L1395)

Stated wind: 10.41 m/s toward the east, 6.27 m/s toward the north. The fit's model in ERA5's own wind lands +0.000 m from the forward simulation's apogee.

Fitted whole log: residual RMS 3.21 m, misfit share 0.0070, 78 simulations flown.

| parameter | value | standard error | 90% interval |
|---|---:|---:|---:|
| drag scale | 0.738 | 0.073 | 0.639 to 0.821 |
| impulse scale | 0.930 | 0.018 | 0.904 to 0.958 |
| burn time scale | 1.066 | 0.034 | none |
| wind toward the east (m/s) | 12.779 | 3.831 | none |
| wind toward the north (m/s) | 7.724 | 3.858 | none |
| structure mass scale | 1.008 | 0.011 | 0.991 to 1.026 |

Fitted up to the cut: residual RMS 3.18 m, misfit share 0.0124, 51 simulations flown.

| parameter | value | standard error | 90% interval |
|---|---:|---:|---:|
| drag scale | 0.954 | 0.100 | none |
| impulse scale | 0.938 | 0.022 | none |
| burn time scale | 1.064 | 0.034 | none |
| wind toward the east (m/s) | 11.653 | 3.805 | none |
| wind toward the north (m/s) | 7.050 | 3.848 | none |
| structure mass scale | 1.006 | 0.011 | none |

### Prometheus, Western Engineering, Spaceport America Cup 2022 (M1520)

Stated wind: 9.70 m/s toward the east, 2.06 m/s toward the north. The fit's model in ERA5's own wind lands +0.000 m from the forward simulation's apogee.

Fitted whole log: residual RMS 12.60 m, misfit share 0.0095, 441 simulations flown.

| parameter | value | standard error | 90% interval |
|---|---:|---:|---:|
| drag scale | 0.904 | 0.061 | 0.781 to 0.977 |
| impulse scale | 1.025 | 0.024 | 0.982 to 1.062 |
| burn time scale | 1.019 | 0.053 | none |
| wind toward the east (m/s) | 14.488 | 3.820 | 7.421 to 21.936 |
| wind toward the north (m/s) | 0.913 | 2.209 | -2.975 to 5.353 |
| structure mass scale | 0.975 | 0.011 | 0.958 to 0.993 |

### Juno III, Projeto Jupiter, Spaceport America Cup 2023 (the team's motor)

Stated wind: 13.04 m/s toward the east, 7.06 m/s toward the north. The fit's model in ERA5's own wind lands +0.000 m from the forward simulation's apogee.

The whole log has nothing to fit: its apogee is withheld: the track climbs 42.1 m into its top at 26.20 s in 1.00 s. That is more than the 17.5 m a coast slowing at twice gravity climbs. The track falls 17.1 m from it by 26.50 s, more than the 16.8 m a body at rest there can fall. Each is past twice its noise and step. Its top is a spike, such as a charge's, so which is the apogee can't be told.

Fitted whole log: not fitted.

### Cavour, Politecnico di Torino, EuRoC 2023 (L995)

Stated wind: 8.86 m/s toward the east, 6.65 m/s toward the north. The fit's model in ERA5's own wind lands +0.000 m from the forward simulation's apogee.

Fitted whole log: residual RMS 10.23 m, misfit share 0.0119, 105 simulations flown.

| parameter | value | standard error | 90% interval |
|---|---:|---:|---:|
| drag scale | 1.002 | 0.079 | 0.895 to 1.091 |
| impulse scale | 0.996 | 0.017 | 0.970 to 1.023 |
| burn time scale | 1.298 | 0.045 | none |
| wind toward the east (m/s) | 10.059 | 3.858 | none |
| wind toward the north (m/s) | 12.049 | 3.633 | none |
| structure mass scale | 1.000 | 0.010 | 0.983 to 1.018 |

### Genesis, EuRoC 2023 (L995)

Stated wind: 1.23 m/s toward the east, 3.66 m/s toward the north. The fit's model in ERA5's own wind lands +0.000 m from the forward simulation's apogee.

Fitted whole log: residual RMS 4.26 m, misfit share 0.0043, 162 simulations flown.

| parameter | value | standard error | 90% interval |
|---|---:|---:|---:|
| drag scale | 1.011 | 0.062 | 0.927 to 1.082 |
| impulse scale | 1.069 | 0.018 | 1.043 to 1.097 |
| burn time scale | 1.231 | 0.038 | none |
| wind toward the east (m/s) | 2.221 | 3.871 | none |
| wind toward the north (m/s) | 1.026 | 3.848 | none |
| structure mass scale | 0.991 | 0.010 | 0.974 to 1.009 |

### Lince, EuRoC 2023 (M1101)

Stated wind: 1.71 m/s toward the east, 2.87 m/s toward the north. The fit's model in ERA5's own wind lands +0.000 m from the forward simulation's apogee.

Fitted whole log: residual RMS 11.98 m, misfit share 0.0104, 100 simulations flown.

| parameter | value | standard error | 90% interval |
|---|---:|---:|---:|
| drag scale | 1.334 | 0.062 | 1.250 to 1.404 |
| impulse scale | 1.122 | 0.019 | 1.094 to 1.152 |
| burn time scale | 0.917 | 0.040 | none |
| wind toward the east (m/s) | 1.872 | 3.858 | none |
| wind toward the north (m/s) | 2.424 | 3.770 | none |
| structure mass scale | 0.980 | 0.010 | 0.963 to 0.997 |

