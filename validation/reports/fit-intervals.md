# The fit's 90% intervals: least squares and Bayesian

On sets A and B of the synthetic flights, each parameter's 90% interval is held to three counts, each with a two-sided 99.9% Clopper–Pearson band: the two tails' bands must hold 5% and the inside's 90%. The least-squares fit's intervals take shares fitted on the calibration set; the Bayesian option's are its posterior's 5% and 95% points as they come, on the same flights.

Written by `cargo xtask fit`. How to read it: [the fit's page](../../docs/physics/flight-fit.md).

## Set A: 1000 flights counted

Of its first 1216, 216 had nothing to fit and aren't counted, 216 of them logs whose only height is a GNSS receiver's, from which the reader takes no apogee. A wind is counted on the 1500 of 1500 flights of the logger with a track, some past these, fitted with a track read. Of the flights counted here or for the wind, 3 reached the fit's step limit. The largest residual of any of them is 0.0117 of the spread of the heights read; past 0.1 a fit says nothing.

### Least squares

| Parameter | Below | Inside | Above | Test | Narrowed, widened, shifted | Mean error | Median width / stated | Identified |
|---|---:|---:|---:|---|---|---:|---:|---|
| drag scale | 41 | 890 | 69 | passes | fails, fails, fails | -0.00132 | 0.116 / 0.36 | yes |
| impulse scale | 31 | 924 | 45 | passes | fails, fails, fails | 0.000358 | 0.0423 / 0.108 | yes |
| wind toward the east, m/s | 101 | 1319 | 80 | passes | fails, fails, fails | 0.0126 | 0.481 / 12.7 | yes |
| wind toward the north, m/s | 78 | 1349 | 73 | passes | fails, fails, fails | 0.00298 | 0.51 / 12.7 | yes |
| mass on the weighed mass | 41 | 910 | 49 | passes | fails, fails, fails | -0.000378 | 0.035 / 0.036 | no |

By design (below / inside / above):

| Design | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 6 / 66 / 20 | 0 / 90 / 2 | 10 / 158 / 7 | 6 / 165 / 4 | 5 / 83 / 4 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 11 / 83 / 2 | 4 / 83 / 9 | 15 / 125 / 6 | 11 / 133 / 2 | 3 / 87 / 6 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 3 / 93 / 6 | 5 / 92 / 5 | 12 / 120 / 10 | 4 / 130 / 8 | 3 / 95 / 4 |
| rocketpy-cavour | 6 / 90 / 4 | 3 / 94 / 3 | 11 / 144 / 10 | 7 / 145 / 13 | 10 / 84 / 6 |
| rocketpy-genesis | 2 / 101 / 4 | 4 / 94 / 9 | 10 / 134 / 5 | 10 / 128 / 11 | 4 / 94 / 9 |
| rocketpy-juno-iii | 2 / 86 / 5 | 2 / 90 / 1 | 6 / 136 / 8 | 6 / 140 / 4 | 3 / 86 / 4 |
| rocketpy-lince | 2 / 85 / 5 | 3 / 83 / 6 | 10 / 123 / 8 | 10 / 125 / 6 | 5 / 81 / 6 |
| rocketpy-ndrt-2020-nose-to-tail | 3 / 116 / 4 | 4 / 116 / 3 | 2 / 114 / 8 | 6 / 115 / 3 | 3 / 117 / 3 |
| rocketpy-prometheus-2022-generic-motor | 4 / 86 / 6 | 5 / 87 / 4 | 21 / 136 / 16 | 11 / 146 / 16 | 2 / 88 / 6 |
| rocketpy-valetudo | 2 / 84 / 13 | 1 / 95 / 3 | 4 / 129 / 2 | 7 / 122 / 6 | 3 / 95 / 1 |

By how well the flight's heights fit (below / inside / above):

| Residual | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| heights fit within 1 m | 20 / 647 / 37 | 17 / 660 / 27 | 60 / 1016 / 51 | 50 / 1031 / 46 | 29 / 645 / 30 |
| heights fit to 1 m or worse | 21 / 243 / 32 | 14 / 264 / 18 | 41 / 303 / 29 | 28 / 318 / 27 | 12 / 265 / 19 |

### Bayesian

The posterior's 5% and 95% points, as they come. Of the 2447 flights counted here or for the wind with a posterior drawn, 598 fell short of 100 effective draws; their effective draws run from 1, with a 10% point of 49.8 and a median of 153. Of the 1223500 draws made, the pilots' included, 233 failed; 0 flights with something to fit have no posterior.

| Parameter | Below | Inside | Above | Test | Narrowed, widened, shifted | Mean error | Median width / stated | Identified |
|---|---:|---:|---:|---|---|---:|---:|---|
| drag scale | 30 | 882 | 88 | fails | fails, fails, fails | -0.0113 | 0.0971 / 0.36 | yes |
| impulse scale | 75 | 873 | 52 | fails | fails, fails, fails | 0.00174 | 0.0403 / 0.108 | yes |
| wind toward the east, m/s | 75 | 1352 | 73 | passes | fails, fails, fails | 0.00579 | 0.363 / 12.7 | yes |
| wind toward the north, m/s | 68 | 1372 | 60 | passes | fails, fails, fails | -0.0117 | 0.389 / 12.7 | yes |
| mass on the weighed mass | 51 | 886 | 63 | passes | fails, fails, fails | -0.000166 | 0.0339 / 0.036 | no |

By design (below / inside / above):

| Design | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 5 / 79 / 8 | 8 / 80 / 4 | 10 / 154 / 11 | 11 / 157 / 7 | 4 / 81 / 7 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 8 / 78 / 10 | 5 / 84 / 7 | 9 / 131 / 6 | 5 / 138 / 3 | 4 / 85 / 7 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 2 / 92 / 8 | 3 / 94 / 5 | 4 / 130 / 8 | 8 / 128 / 6 | 3 / 93 / 6 |
| rocketpy-cavour | 4 / 89 / 7 | 9 / 87 / 4 | 10 / 148 / 7 | 6 / 149 / 10 | 13 / 80 / 7 |
| rocketpy-genesis | 2 / 96 / 9 | 6 / 90 / 11 | 3 / 142 / 4 | 7 / 135 / 7 | 4 / 94 / 9 |
| rocketpy-juno-iii | 3 / 82 / 8 | 13 / 78 / 2 | 4 / 141 / 5 | 5 / 138 / 7 | 7 / 79 / 7 |
| rocketpy-lince | 1 / 80 / 11 | 4 / 80 / 8 | 10 / 121 / 10 | 6 / 129 / 6 | 6 / 79 / 7 |
| rocketpy-ndrt-2020-nose-to-tail | 1 / 111 / 11 | 12 / 110 / 1 | 4 / 116 / 4 | 3 / 118 / 3 | 4 / 115 / 4 |
| rocketpy-prometheus-2022-generic-motor | 2 / 83 / 11 | 7 / 81 / 8 | 18 / 142 / 13 | 10 / 156 / 7 | 4 / 84 / 8 |
| rocketpy-valetudo | 2 / 92 / 5 | 8 / 89 / 2 | 3 / 127 / 5 | 7 / 124 / 4 | 2 / 96 / 1 |

## Set B: 1000 flights counted

Of its first 1193, 193 had nothing to fit and aren't counted, 193 of them logs whose only height is a GNSS receiver's, from which the reader takes no apogee. A wind is counted on the 1500 of 1500 flights of the logger with a track, some past these, fitted with a track read. Of the flights counted here or for the wind, 7 reached the fit's step limit. The largest residual of any of them is 0.0193 of the spread of the heights read; past 0.1 a fit says nothing.

### Least squares

| Parameter | Below | Inside | Above | Test | Narrowed, widened, shifted | Mean error | Median width / stated | Identified |
|---|---:|---:|---:|---|---|---:|---:|---|
| drag scale | 76 | 890 | 34 | fails | fails, fails, fails | 0.00774 | 0.124 / 0.36 | yes |
| impulse scale | 39 | 924 | 37 | passes | fails, fails, fails | 0.000948 | 0.0434 / 0.108 | yes |
| wind toward the east, m/s | 75 | 1347 | 78 | passes | fails, fails, fails | -0.0095 | 0.632 / 12.7 | yes |
| wind toward the north, m/s | 62 | 1376 | 62 | passes | fails, fails, fails | 0.00794 | 0.629 / 12.7 | yes |
| mass on the weighed mass | 46 | 896 | 58 | passes | fails, fails, fails | -0.000169 | 0.035 / 0.036 | no |

The drag scale's interval fails the test on this set, and is recorded as failing: more of its truths lie below it than the 5% a 90% interval allows. Its other two counts hold. Why it stands, and what tracks it: [ADR-368](../../docs/decisions/0368-the-fits-drag-interval-fails-set-bs-test-on-the-default-flight-recorded.md).

By design (below / inside / above):

| Design | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 0 / 97 / 0 | 0 / 97 / 0 | 7 / 150 / 4 | 3 / 157 / 1 | 5 / 89 / 3 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 3 / 97 / 1 | 2 / 93 / 6 | 6 / 122 / 3 | 1 / 125 / 5 | 8 / 86 / 7 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 9 / 101 / 7 | 2 / 108 / 7 | 4 / 135 / 5 | 5 / 138 / 1 | 4 / 100 / 13 |
| rocketpy-cavour | 12 / 77 / 4 | 3 / 88 / 2 | 6 / 120 / 10 | 2 / 124 / 10 | 2 / 85 / 6 |
| rocketpy-genesis | 13 / 90 / 4 | 3 / 99 / 5 | 6 / 119 / 4 | 6 / 118 / 5 | 1 / 102 / 4 |
| rocketpy-juno-iii | 7 / 94 / 2 | 0 / 99 / 4 | 12 / 147 / 11 | 8 / 155 / 7 | 4 / 93 / 6 |
| rocketpy-lince | 11 / 79 / 5 | 14 / 79 / 2 | 9 / 126 / 13 | 11 / 124 / 13 | 7 / 81 / 7 |
| rocketpy-ndrt-2020-nose-to-tail | 2 / 81 / 0 | 1 / 81 / 1 | 10 / 139 / 10 | 7 / 147 / 5 | 4 / 76 / 3 |
| rocketpy-prometheus-2022-generic-motor | 17 / 70 / 9 | 14 / 77 / 5 | 11 / 134 / 14 | 14 / 133 / 12 | 7 / 87 / 2 |
| rocketpy-valetudo | 2 / 104 / 2 | 0 / 103 / 5 | 4 / 155 / 4 | 5 / 155 / 3 | 4 / 97 / 7 |

By how well the flight's heights fit (below / inside / above):

| Residual | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| heights fit within 1 m | 34 / 591 / 10 | 12 / 602 / 21 | 47 / 876 / 39 | 34 / 899 / 29 | 26 / 572 / 37 |
| heights fit to 1 m or worse | 42 / 299 / 24 | 27 / 322 / 16 | 28 / 471 / 39 | 28 / 477 / 33 | 20 / 324 / 21 |

### Bayesian

The posterior's 5% and 95% points, as they come. Of the 2452 flights counted here or for the wind with a posterior drawn, 820 fell short of 100 effective draws; their effective draws run from 1, with a 10% point of 20.3 and a median of 135. Of the 1226000 draws made, the pilots' included, 684 failed; 0 flights with something to fit have no posterior.

| Parameter | Below | Inside | Above | Test | Narrowed, widened, shifted | Mean error | Median width / stated | Identified |
|---|---:|---:|---:|---|---|---:|---:|---|
| drag scale | 75 | 873 | 52 | fails | fails, passes, fails | -0.00192 | 0.102 / 0.36 | yes |
| impulse scale | 70 | 888 | 42 | passes | fails, fails, fails | 0.00212 | 0.041 / 0.108 | yes |
| wind toward the east, m/s | 107 | 1293 | 100 | fails | fails, passes, fails | -0.0077 | 0.479 / 12.7 | yes |
| wind toward the north, m/s | 92 | 1301 | 107 | fails | fails, passes, fails | -0.00756 | 0.476 / 12.7 | yes |
| mass on the weighed mass | 59 | 870 | 71 | passes | fails, fails, fails | -0.000147 | 0.034 / 0.036 | no |

By design (below / inside / above):

| Design | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 0 / 97 / 0 | 8 / 89 / 0 | 8 / 148 / 5 | 2 / 154 / 5 | 6 / 87 / 4 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 3 / 93 / 5 | 7 / 90 / 4 | 4 / 122 / 5 | 1 / 127 / 3 | 12 / 79 / 10 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 7 / 100 / 10 | 4 / 107 / 6 | 7 / 134 / 3 | 2 / 131 / 11 | 6 / 98 / 13 |
| rocketpy-cavour | 11 / 79 / 3 | 4 / 85 / 4 | 19 / 102 / 15 | 5 / 112 / 19 | 3 / 83 / 7 |
| rocketpy-genesis | 12 / 90 / 5 | 5 / 98 / 4 | 9 / 114 / 6 | 9 / 110 / 10 | 4 / 100 / 3 |
| rocketpy-juno-iii | 9 / 88 / 6 | 6 / 87 / 10 | 9 / 151 / 10 | 12 / 150 / 8 | 6 / 87 / 10 |
| rocketpy-lince | 10 / 76 / 9 | 15 / 78 / 2 | 10 / 122 / 16 | 17 / 114 / 17 | 7 / 80 / 8 |
| rocketpy-ndrt-2020-nose-to-tail | 0 / 82 / 1 | 1 / 81 / 1 | 8 / 143 / 8 | 8 / 146 / 5 | 3 / 74 / 6 |
| rocketpy-prometheus-2022-generic-motor | 22 / 61 / 13 | 15 / 75 / 6 | 27 / 101 / 31 | 33 / 101 / 25 | 7 / 86 / 3 |
| rocketpy-valetudo | 1 / 107 / 0 | 5 / 98 / 5 | 6 / 156 / 1 | 3 / 156 / 4 | 5 / 96 / 7 |

## Pure noise in place of the log

The smallest residual is that of the fits that came to one, a share of the spread of the heights read; past 0.1 a log says nothing.

| Height noise | Track noise | Reaches | Flights | With nothing to fit | Smallest residual | Parameter | Median width / stated, least squares | Identified | Median width / stated, Bayesian | Identified |
|---:|---:|---|---:|---:|---:|---|---:|---|---:|---|
| ±5 m | none | the reader | 200 | 200 | none | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±5 m | none | the reader | 200 | 200 | none | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±5 m | none | the reader | 200 | 200 | none | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | none | the reader | 200 | 200 | none | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | none | the reader | 200 | 200 | none | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±1000 m | none | the reader | 200 | 200 | 1 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±1000 m | none | the reader | 200 | 200 | 1 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±1000 m | none | the reader | 200 | 200 | 1 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | none | the reader | 200 | 200 | 1 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | none | the reader | 200 | 200 | 1 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±5 m | none | the fit | 200 | 200 | 1.01 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±5 m | none | the fit | 200 | 200 | 1.01 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±5 m | none | the fit | 200 | 200 | 1.01 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | none | the fit | 200 | 200 | 1.01 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | none | the fit | 200 | 200 | 1.01 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±50 m | none | the fit | 200 | 200 | 0.967 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±50 m | none | the fit | 200 | 200 | 0.967 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±50 m | none | the fit | 200 | 200 | 0.967 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±50 m | none | the fit | 200 | 200 | 0.967 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±50 m | none | the fit | 200 | 200 | 0.967 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±1000 m | none | the fit | 200 | 200 | 0.974 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±1000 m | none | the fit | 200 | 200 | 0.974 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±1000 m | none | the fit | 200 | 200 | 0.974 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | none | the fit | 200 | 200 | 0.974 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | none | the fit | 200 | 200 | 0.974 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±5 m | ±5 m | the fit | 200 | 200 | 0.985 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±5 m | ±5 m | the fit | 200 | 200 | 0.985 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±5 m | ±5 m | the fit | 200 | 200 | 0.985 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | ±5 m | the fit | 200 | 200 | 0.985 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | ±5 m | the fit | 200 | 200 | 0.985 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±1000 m | ±5 m | the fit | 200 | 200 | 0.974 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±1000 m | ±5 m | the fit | 200 | 200 | 0.974 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±1000 m | ±5 m | the fit | 200 | 200 | 0.974 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | ±5 m | the fit | 200 | 200 | 0.974 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | ±5 m | the fit | 200 | 200 | 0.974 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
