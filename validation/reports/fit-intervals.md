# The fit's 90% intervals: least squares and Bayesian

On sets A and B of the synthetic flights, each parameter's 90% interval is held to three counts, each with a two-sided 99.9% Clopper–Pearson band: the two tails' bands must hold 5% and the inside's 90%. The least-squares fit's intervals take shares fitted on the calibration set; the Bayesian option's are its posterior's 5% and 95% points as they come, on the same flights.

Written by `cargo xtask fit`. How to read it: [the fit's page](../../docs/physics/flight-fit.md).

## Set A: 1000 flights counted

Of its first 1216, 216 had nothing to fit and aren't counted, 216 of them logs whose only height is a GNSS receiver's, from which the reader takes no apogee. A wind is counted on the 1500 of 1500 flights of the logger with a track, some past these, fitted with a track read. Of the flights counted here or for the wind, 6 reached the fit's step limit. The largest residual of any of them is 0.0192 of the spread of the heights read; past 0.1 a fit says nothing.

### Least squares

| Parameter | Below | Inside | Above | Test | Narrowed, widened, shifted | Mean error | Median width / stated | Identified |
|---|---:|---:|---:|---|---|---:|---:|---|
| drag scale | 48 | 881 | 71 | passes | fails, fails, fails | -0.00171 | 0.114 / 0.36 | yes |
| impulse scale | 43 | 909 | 48 | passes | fails, fails, fails | 0.000454 | 0.0436 / 0.108 | yes |
| wind toward the east, m/s | 106 | 1324 | 70 | fails | fails, fails, fails | 0.0101 | 0.467 / 12.7 | yes |
| wind toward the north, m/s | 89 | 1337 | 74 | passes | fails, fails, fails | -0.000596 | 0.49 / 12.7 | yes |
| mass on the weighed mass | 42 | 910 | 48 | passes | fails, fails, fails | -0.00041 | 0.0349 / 0.036 | no |

The interval on the wind toward the east fails the test on this set, and is recorded as failing: more of its truths lie below it than the 5% a 90% interval allows. Its other two counts hold. Why it stands, and what tracks it: [ADR-495](../../docs/decisions/0495-the-fits-wind-toward-the-east-fails-set-as-test-recorded.md).

By design (below / inside / above):

| Design | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 8 / 64 / 20 | 1 / 89 / 2 | 10 / 161 / 4 | 6 / 166 / 3 | 5 / 83 / 4 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 11 / 81 / 4 | 4 / 84 / 8 | 12 / 128 / 6 | 11 / 133 / 2 | 4 / 86 / 6 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 5 / 91 / 6 | 5 / 92 / 5 | 11 / 123 / 8 | 4 / 130 / 8 | 3 / 95 / 4 |
| rocketpy-cavour | 7 / 90 / 3 | 4 / 92 / 4 | 10 / 147 / 8 | 7 / 148 / 10 | 10 / 84 / 6 |
| rocketpy-genesis | 3 / 101 / 3 | 4 / 93 / 10 | 8 / 135 / 6 | 11 / 128 / 10 | 4 / 95 / 8 |
| rocketpy-juno-iii | 2 / 85 / 6 | 3 / 89 / 1 | 5 / 139 / 6 | 5 / 141 / 4 | 3 / 86 / 4 |
| rocketpy-lince | 2 / 83 / 7 | 3 / 81 / 8 | 7 / 128 / 6 | 10 / 127 / 4 | 5 / 81 / 6 |
| rocketpy-ndrt-2020-nose-to-tail | 4 / 115 / 4 | 11 / 109 / 3 | 3 / 116 / 5 | 6 / 115 / 3 | 3 / 117 / 3 |
| rocketpy-prometheus-2022-generic-motor | 1 / 91 / 4 | 2 / 90 / 4 | 22 / 140 / 11 | 14 / 145 / 14 | 2 / 88 / 6 |
| rocketpy-valetudo | 5 / 80 / 14 | 6 / 90 / 3 | 18 / 107 / 10 | 15 / 104 / 16 | 3 / 95 / 1 |

By how well the flight's heights fit (below / inside / above):

| Residual | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| heights fit within 1 m | 23 / 660 / 38 | 25 / 668 / 28 | 68 / 1028 / 45 | 60 / 1030 / 51 | 30 / 660 / 31 |
| heights fit to 1 m or worse | 25 / 221 / 33 | 18 / 241 / 20 | 38 / 296 / 25 | 29 / 307 / 23 | 12 / 250 / 17 |

### Bayesian

The posterior's 5% and 95% points, as they come. Of the 2447 flights counted here or for the wind with a posterior drawn, 673 fell short of 100 effective draws; their effective draws run from 1, with a 10% point of 41.2 and a median of 147. Of the 1223500 draws made, the pilots' included, 1067 failed; 0 flights with something to fit have no posterior.

| Parameter | Below | Inside | Above | Test | Narrowed, widened, shifted | Mean error | Median width / stated | Identified |
|---|---:|---:|---:|---|---|---:|---:|---|
| drag scale | 34 | 878 | 88 | fails | fails, fails, fails | -0.0111 | 0.0955 / 0.36 | yes |
| impulse scale | 74 | 880 | 46 | passes | fails, fails, fails | 0.00179 | 0.0421 / 0.108 | yes |
| wind toward the east, m/s | 79 | 1343 | 78 | passes | fails, fails, fails | 0.00563 | 0.344 / 12.7 | yes |
| wind toward the north, m/s | 68 | 1365 | 67 | passes | fails, fails, fails | -0.00853 | 0.358 / 12.7 | yes |
| mass on the weighed mass | 53 | 881 | 66 | passes | fails, fails, fails | -0.00022 | 0.0339 / 0.036 | no |

By design (below / inside / above):

| Design | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 5 / 81 / 6 | 8 / 80 / 4 | 9 / 155 / 11 | 12 / 156 / 7 | 5 / 80 / 7 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 8 / 78 / 10 | 5 / 85 / 6 | 7 / 135 / 4 | 6 / 137 / 3 | 4 / 85 / 7 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 2 / 92 / 8 | 5 / 93 / 4 | 5 / 131 / 6 | 8 / 128 / 6 | 3 / 93 / 6 |
| rocketpy-cavour | 5 / 85 / 10 | 11 / 85 / 4 | 11 / 147 / 7 | 6 / 151 / 8 | 13 / 80 / 7 |
| rocketpy-genesis | 2 / 96 / 9 | 6 / 91 / 10 | 2 / 143 / 4 | 5 / 138 / 6 | 4 / 92 / 11 |
| rocketpy-juno-iii | 4 / 81 / 8 | 10 / 81 / 2 | 4 / 141 / 5 | 4 / 139 / 7 | 8 / 78 / 7 |
| rocketpy-lince | 2 / 79 / 11 | 4 / 79 / 9 | 11 / 120 / 10 | 3 / 133 / 5 | 6 / 79 / 7 |
| rocketpy-ndrt-2020-nose-to-tail | 1 / 112 / 10 | 12 / 110 / 1 | 4 / 117 / 3 | 3 / 118 / 3 | 5 / 114 / 4 |
| rocketpy-prometheus-2022-generic-motor | 4 / 80 / 12 | 7 / 84 / 5 | 17 / 143 / 13 | 5 / 159 / 9 | 3 / 84 / 9 |
| rocketpy-valetudo | 1 / 94 / 4 | 6 / 92 / 1 | 9 / 111 / 15 | 16 / 106 / 13 | 2 / 96 / 1 |

## Set B: 1000 flights counted

Of its first 1193, 193 had nothing to fit and aren't counted, 193 of them logs whose only height is a GNSS receiver's, from which the reader takes no apogee. A wind is counted on the 1500 of 1500 flights of the logger with a track, some past these, fitted with a track read. Of the flights counted here or for the wind, 9 reached the fit's step limit. The largest residual of any of them is 0.0292 of the spread of the heights read; past 0.1 a fit says nothing.

### Least squares

| Parameter | Below | Inside | Above | Test | Narrowed, widened, shifted | Mean error | Median width / stated | Identified |
|---|---:|---:|---:|---|---|---:|---:|---|
| drag scale | 75 | 882 | 43 | fails | fails, fails, fails | 0.00577 | 0.12 / 0.36 | yes |
| impulse scale | 46 | 909 | 45 | passes | fails, fails, fails | 0.00113 | 0.0446 / 0.108 | yes |
| wind toward the east, m/s | 80 | 1347 | 73 | passes | fails, fails, fails | -0.000528 | 0.601 / 12.7 | yes |
| wind toward the north, m/s | 72 | 1364 | 64 | passes | fails, fails, fails | -0.00751 | 0.6 / 12.7 | yes |
| mass on the weighed mass | 45 | 895 | 60 | passes | fails, fails, fails | -0.000317 | 0.0349 / 0.036 | no |

The interval on the drag scale fails the test on this set, and is recorded as failing: more of its truths lie below it than the 5% a 90% interval allows. Its other two counts hold. Why it stands, and what tracks it: [ADR-368](../../docs/decisions/0368-the-fits-drag-interval-fails-set-bs-test-on-the-default-flight-recorded.md).

By design (below / inside / above):

| Design | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 0 / 97 / 0 | 0 / 97 / 0 | 7 / 152 / 2 | 3 / 156 / 2 | 5 / 89 / 3 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 3 / 95 / 3 | 5 / 87 / 9 | 5 / 123 / 3 | 2 / 123 / 6 | 8 / 86 / 7 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 9 / 101 / 7 | 2 / 108 / 7 | 2 / 137 / 5 | 5 / 139 / 0 | 4 / 100 / 13 |
| rocketpy-cavour | 12 / 77 / 4 | 4 / 86 / 3 | 6 / 125 / 5 | 1 / 126 / 9 | 4 / 82 / 7 |
| rocketpy-genesis | 10 / 92 / 5 | 7 / 95 / 5 | 4 / 121 / 4 | 6 / 119 / 4 | 1 / 102 / 4 |
| rocketpy-juno-iii | 7 / 92 / 4 | 3 / 96 / 4 | 12 / 147 / 11 | 11 / 153 / 6 | 4 / 93 / 6 |
| rocketpy-lince | 10 / 78 / 7 | 13 / 78 / 4 | 9 / 129 / 10 | 12 / 126 / 10 | 6 / 81 / 8 |
| rocketpy-ndrt-2020-nose-to-tail | 6 / 77 / 0 | 1 / 81 / 1 | 8 / 142 / 9 | 7 / 150 / 2 | 4 / 76 / 3 |
| rocketpy-prometheus-2022-generic-motor | 16 / 70 / 10 | 8 / 82 / 6 | 20 / 120 / 19 | 19 / 122 / 18 | 6 / 88 / 2 |
| rocketpy-valetudo | 2 / 103 / 3 | 3 / 99 / 6 | 7 / 151 / 5 | 6 / 150 / 7 | 3 / 98 / 7 |

By how well the flight's heights fit (below / inside / above):

| Residual | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| heights fit within 1 m | 30 / 589 / 11 | 19 / 586 / 25 | 42 / 875 / 36 | 35 / 891 / 27 | 26 / 566 / 38 |
| heights fit to 1 m or worse | 45 / 293 / 32 | 27 / 323 / 20 | 38 / 472 / 37 | 37 / 473 / 37 | 19 / 329 / 22 |

### Bayesian

The posterior's 5% and 95% points, as they come. Of the 2451 flights counted here or for the wind with a posterior drawn, 893 fell short of 100 effective draws; their effective draws run from 1, with a 10% point of 18.6 and a median of 128. Of the 1225500 draws made, the pilots' included, 1288 failed; 1 flights with something to fit have no posterior.

| Parameter | Below | Inside | Above | Test | Narrowed, widened, shifted | Mean error | Median width / stated | Identified |
|---|---:|---:|---:|---|---|---:|---:|---|
| drag scale | 61 | 884 | 55 | passes | fails, fails, fails | -0.0026 | 0.102 / 0.36 | yes |
| impulse scale | 63 | 897 | 40 | passes | fails, fails, fails | 0.00226 | 0.0425 / 0.108 | yes |
| wind toward the east, m/s | 110 | 1291 | 100 | fails | fails, passes, fails | -0.00118 | 0.43 / 12.7 | yes |
| wind toward the north, m/s | 99 | 1304 | 98 | fails | fails, passes, fails | -0.0154 | 0.432 / 12.7 | yes |
| mass on the weighed mass | 57 | 876 | 67 | passes | fails, fails, fails | -0.00019 | 0.0341 / 0.036 | no |

By design (below / inside / above):

| Design | drag scale | impulse scale | wind toward the east, m/s | wind toward the north, m/s | mass on the weighed mass |
|---|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 0 / 97 / 0 | 7 / 90 / 0 | 8 / 148 / 5 | 2 / 155 / 4 | 6 / 87 / 4 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 4 / 89 / 8 | 6 / 89 / 6 | 11 / 112 / 7 | 8 / 119 / 3 | 11 / 83 / 7 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 6 / 101 / 10 | 3 / 108 / 6 | 8 / 133 / 3 | 4 / 132 / 8 | 8 / 96 / 13 |
| rocketpy-cavour | 9 / 80 / 4 | 5 / 85 / 3 | 18 / 102 / 16 | 9 / 111 / 16 | 4 / 82 / 7 |
| rocketpy-genesis | 10 / 92 / 5 | 5 / 100 / 2 | 4 / 116 / 9 | 9 / 111 / 9 | 5 / 99 / 3 |
| rocketpy-juno-iii | 9 / 88 / 6 | 7 / 87 / 9 | 11 / 150 / 9 | 14 / 149 / 7 | 6 / 87 / 10 |
| rocketpy-lince | 10 / 77 / 8 | 14 / 77 / 4 | 10 / 122 / 16 | 16 / 117 / 15 | 5 / 83 / 7 |
| rocketpy-ndrt-2020-nose-to-tail | 0 / 81 / 2 | 2 / 80 / 1 | 8 / 143 / 8 | 7 / 147 / 5 | 5 / 72 / 6 |
| rocketpy-prometheus-2022-generic-motor | 13 / 71 / 12 | 11 / 79 / 6 | 17 / 121 / 21 | 21 / 117 / 21 | 3 / 91 / 2 |
| rocketpy-valetudo | 0 / 108 / 0 | 3 / 102 / 3 | 14 / 144 / 5 | 8 / 146 / 9 | 4 / 96 / 8 |

## Pure noise in place of the log

The smallest residual is that of the fits that came to one, a share of the spread of the heights read; past 0.1 a log says nothing.

| Height noise | Track noise | Reaches | Flights | With nothing to fit | Smallest residual | Parameter | Median width / stated, least squares | Identified | Median width / stated, Bayesian | Identified |
|---:|---:|---|---:|---:|---:|---|---:|---|---:|---|
| ±5 m | none | the reader | 200 | 200 | none | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±5 m | none | the reader | 200 | 200 | none | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±5 m | none | the reader | 200 | 200 | none | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | none | the reader | 200 | 200 | none | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | none | the reader | 200 | 200 | none | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±1000 m | none | the reader | 200 | 200 | 0.999 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±1000 m | none | the reader | 200 | 200 | 0.999 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±1000 m | none | the reader | 200 | 200 | 0.999 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | none | the reader | 200 | 200 | 0.999 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | none | the reader | 200 | 200 | 0.999 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±5 m | none | the fit | 200 | 200 | 0.995 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±5 m | none | the fit | 200 | 200 | 0.995 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±5 m | none | the fit | 200 | 200 | 0.995 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | none | the fit | 200 | 200 | 0.995 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | none | the fit | 200 | 200 | 0.995 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±50 m | none | the fit | 200 | 200 | 0.977 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±50 m | none | the fit | 200 | 200 | 0.977 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±50 m | none | the fit | 200 | 200 | 0.977 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±50 m | none | the fit | 200 | 200 | 0.977 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±50 m | none | the fit | 200 | 200 | 0.977 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±1000 m | none | the fit | 200 | 200 | 0.963 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±1000 m | none | the fit | 200 | 200 | 0.963 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±1000 m | none | the fit | 200 | 200 | 0.963 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | none | the fit | 200 | 200 | 0.963 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | none | the fit | 200 | 200 | 0.963 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±5 m | ±5 m | the fit | 200 | 200 | 0.952 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±5 m | ±5 m | the fit | 200 | 200 | 0.952 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±5 m | ±5 m | the fit | 200 | 200 | 0.952 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | ±5 m | the fit | 200 | 200 | 0.952 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±5 m | ±5 m | the fit | 200 | 200 | 0.952 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
| ±1000 m | ±5 m | the fit | 200 | 200 | 0.978 | drag scale | 0.36 / 0.36 | no | 0.36 / 0.36 | no |
| ±1000 m | ±5 m | the fit | 200 | 200 | 0.978 | impulse scale | 0.108 / 0.108 | no | 0.108 / 0.108 | no |
| ±1000 m | ±5 m | the fit | 200 | 200 | 0.978 | wind toward the east, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | ±5 m | the fit | 200 | 200 | 0.978 | wind toward the north, m/s | 12.7 / 12.7 | no | 12.7 / 12.7 | no |
| ±1000 m | ±5 m | the fit | 200 | 200 | 0.978 | mass on the weighed mass | 0.036 / 0.036 | no | 0.036 / 0.036 | no |
