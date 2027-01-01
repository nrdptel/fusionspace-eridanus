# Synthetic flights

The census of the synthetic flights (M7.2a, ADR-280): each set's flights by design and by logger, the ranges they span, and each draw that didn't fly. Written by `cargo xtask synthetic`; `cargo xtask synthetic --check` holds it on every platform. Values are to three significant figures, but for the two that the logs written from launch hold to two. What the flights are and how far to trust them: `docs/physics/synthetic-flights.md`.

## The sets

|  | Tuning | A | B |
|---|---:|---:|---:|
| Seed | 2026101700 | 2026101701 | 2026101702 |
| Drawn | 200 | 1000 | 1000 |
| Flown | 200 | 1000 | 1000 |
| Of set B's model | 100 | 0 | 1000 |
| Not flown | 0 | 0 | 0 |

## Flights flown, by design

| Design | Tuning | A | B |
|---|---:|---:|---:|
| rocketpy-bella-lui | 20 | 96 | 98 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 23 | 104 | 107 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 22 | 97 | 121 |
| rocketpy-cavour | 20 | 92 | 97 |
| rocketpy-genesis | 15 | 109 | 99 |
| rocketpy-juno-iii | 19 | 95 | 97 |
| rocketpy-lince | 28 | 87 | 103 |
| rocketpy-ndrt-2020-nose-to-tail | 20 | 113 | 84 |
| rocketpy-prometheus-2022-generic-motor | 15 | 101 | 98 |
| rocketpy-valetudo | 18 | 106 | 96 |

## Flights flown, by logger

| Logger | Tuning | A | B |
|---|---:|---:|---:|
| perfectflite | 31 | 144 | 132 |
| rrc3 | 30 | 139 | 176 |
| eggtimer | 39 | 181 | 169 |
| altos | 33 | 185 | 186 |
| imu-500hz | 38 | 171 | 182 |
| gnss-tracker | 29 | 180 | 155 |

## What the flights span

Least / median / greatest.

| Quantity | Tuning | A | B |
|---|---:|---:|---:|
| Apogee above the pad, m | 467 / 2830 / 4310 | 404 / 2760 / 4600 | 433 / 2770 / 4620 |
| Top Mach number | 0.28 / 0.749 / 1.11 | 0.269 / 0.735 / 1.14 | 0.269 / 0.745 / 1.14 |
| Top vertical speed, m/s | 89.9 / 245 / 362 | 82.3 / 244 / 370 | 84 / 245 / 371 |
| Liftoff to landing, s | 35.9 / 167 / 607 | 31.7 / 160 / 616 | 32.9 / 168 / 604 |
| Wind, m/s | 0.00513 / 4.61 / 8.89 | 0.0288 / 4.51 / 8.94 | 0.00837 / 4.64 / 8.91 |
| Rail from vertical, ° | 0.142 / 5.2 / 9.94 | 0.0011 / 4.84 / 10 | 0.0131 / 5.19 / 9.99 |
| Site elevation, m | 10.9 / 802 / 1500 | 0.169 / 752 / 1500 | 4.19 / 749 / 1500 |
| Air's offset from standard, K | -14.6 / -0.585 / 14.9 | -15 / -0.012 / 15 | -15 / 0.0703 / 15 |

## Draws not flown

Every draw flew.

## Readings within their bounds

Each tuning flight logged by its own logger, then again at every rate and step of the grid, from 500 to half a sample a second and from no step to 100 Pa, with its own logger's accelerometer at 500, 100 and 20 Hz and, where its part can be, set to ±8 g, so that some tops clip at the part's range and the rest don't, and cropped as loggers start their logs, and read by `hpr_flightdata::readings` (M7.2b, M7.2c). Each cell gives how many of the flights' readings were given, then the largest share of its bound an error took: 1 is the bound, and `cargo xtask synthetic` fails above it. The JSON names each worst flight, its error and its bound. What is method and what is measured: `docs/physics/log-readings.md`.

### The height track's readings

| Log | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate |
|---|---:|---:|---:|---:|---:|---:|---:|
| imu-500hz | 38, 0.386 | 38, 0.675 | 38, 0.389 | 14, 0.279 | 38, 0.387 | 38, 0.353 | 38, 0.554 |
| 500 Hz, altitude, no step | 171, 0.493 | 171, 0.706 | 171, 0.487 | 56, 0.295 | 170, 0.396 | 170, 0.416 | 170, 0.575 |
| 500 Hz, altitude in 0.3048 m steps | 171, 0.476 | 171, 0.704 | 171, 0.458 | 56, 0.297 | 171, 0.409 | 171, 0.416 | 171, 0.568 |
| 500 Hz, altitude in 10 m steps | 171, 0.526 | 171, 0.654 | 171, 0.223 | 54, 0.352 | 171, 0.435 | 171, 0.444 | 171, 0.466 |
| 500 Hz, pressure alone in 1 Pa steps | 171, 0.487 | 171, 0.705 | 171, 0.467 | 56, 0.295 | 170, 0.397 | 170, 0.429 | 170, 0.572 |
| 500 Hz, pressure alone in 10 Pa steps | 171, 0.469 | 171, 0.7 | 171, 0.534 | 56, 0.294 | 171, 0.422 | 171, 0.435 | 171, 0.582 |
| 500 Hz, pressure alone in 100 Pa steps | 171, 0.442 | 171, 0.642 | 171, 0.6 | 54, 0.347 | 171, 0.525 | 171, 0.463 | 171, 0.457 |
| 100 Hz, altitude, no step | 171, 0.492 | 171, 0.705 | 171, 0.544 | 55, 0.33 | 171, 0.404 | 171, 0.396 | 171, 0.585 |
| 100 Hz, altitude in 0.3048 m steps | 171, 0.473 | 171, 0.703 | 171, 0.518 | 55, 0.336 | 171, 0.393 | 171, 0.406 | 171, 0.578 |
| 100 Hz, altitude in 10 m steps | 171, 0.519 | 171, 0.654 | 171, 0.314 | 53, 0.358 | 171, 0.428 | 171, 0.444 | 171, 0.47 |
| 100 Hz, pressure alone in 1 Pa steps | 171, 0.484 | 171, 0.705 | 171, 0.533 | 55, 0.33 | 171, 0.392 | 171, 0.403 | 171, 0.583 |
| 100 Hz, pressure alone in 10 Pa steps | 171, 0.487 | 171, 0.7 | 171, 0.463 | 55, 0.306 | 171, 0.428 | 171, 0.419 | 171, 0.572 |
| 100 Hz, pressure alone in 100 Pa steps | 171, 0.427 | 171, 0.642 | 171, 0.397 | 54, 0.294 | 171, 0.532 | 171, 0.484 | 171, 0.457 |
| 20 Hz, altitude, no step | 171, 0.463 | 171, 0.711 | 171, 0.63 | 55, 0.352 | 170, 0.356 | 170, 0.367 | 170, 0.607 |
| 20 Hz, altitude in 0.3048 m steps | 171, 0.435 | 171, 0.709 | 171, 0.602 | 56, 0.356 | 170, 0.333 | 170, 0.377 | 170, 0.6 |
| 20 Hz, altitude in 10 m steps | 171, 0.494 | 171, 0.653 | 171, 0.245 | 54, 0.408 | 171, 0.419 | 171, 0.421 | 171, 0.466 |
| 20 Hz, pressure alone in 1 Pa steps | 171, 0.454 | 171, 0.71 | 171, 0.617 | 55, 0.351 | 170, 0.361 | 170, 0.36 | 170, 0.605 |
| 20 Hz, pressure alone in 10 Pa steps | 171, 0.411 | 171, 0.701 | 171, 0.584 | 55, 0.342 | 171, 0.395 | 171, 0.356 | 171, 0.575 |
| 20 Hz, pressure alone in 100 Pa steps | 171, 0.42 | 171, 0.642 | 171, 0.3 | 54, 0.485 | 171, 0.484 | 171, 0.434 | 171, 0.455 |
| 5 Hz, altitude, no step | 171, 0.327 | 171, 0.707 | 171, 0.576 | 0 | 170, 0.442 | 170, 0.267 | 170, 0.586 |
| 5 Hz, altitude in 0.3048 m steps | 171, 0.312 | 171, 0.704 | 171, 0.554 | 0 | 170, 0.439 | 170, 0.287 | 170, 0.579 |
| 5 Hz, altitude in 10 m steps | 171, 0.439 | 171, 0.652 | 171, 0.368 | 0 | 171, 0.412 | 171, 0.37 | 171, 0.462 |
| 5 Hz, pressure alone in 1 Pa steps | 171, 0.322 | 171, 0.706 | 171, 0.567 | 0 | 170, 0.441 | 170, 0.27 | 170, 0.584 |
| 5 Hz, pressure alone in 10 Pa steps | 171, 0.322 | 171, 0.701 | 171, 0.498 | 0 | 171, 0.426 | 171, 0.278 | 171, 0.567 |
| 5 Hz, pressure alone in 100 Pa steps | 171, 0.371 | 171, 0.641 | 171, 0.227 | 0 | 171, 0.489 | 171, 0.42 | 171, 0.466 |
| 1 Hz, altitude, no step | 158, 0.298 | 171, 0.691 | 171, 0.378 | 0 | 170, 0.402 | 157, 0.295 | 170, 0.505 |
| 1 Hz, altitude in 0.3048 m steps | 159, 0.284 | 171, 0.69 | 171, 0.37 | 0 | 171, 0.4 | 159, 0.289 | 171, 0.511 |
| 1 Hz, altitude in 10 m steps | 168, 0.195 | 171, 0.613 | 171, 0.248 | 0 | 171, 0.379 | 168, 0.263 | 171, 0.433 |
| 1 Hz, pressure alone in 1 Pa steps | 133, 0.288 | 133, 0.69 | 133, 0.374 | 0 | 133, 0.402 | 133, 0.293 | 133, 0.514 |
| 1 Hz, pressure alone in 10 Pa steps | 135, 0.274 | 135, 0.676 | 135, 0.345 | 0 | 135, 0.395 | 135, 0.235 | 135, 0.505 |
| 1 Hz, pressure alone in 100 Pa steps | 139, 0.198 | 139, 0.614 | 139, 0.233 | 0 | 139, 0.39 | 139, 0.298 | 139, 0.415 |
| 0.5 Hz, altitude, no step | 88, 0.356 | 171, 0.605 | 171, 0.438 | 0 | 155, 0.356 | 81, 0.213 | 155, 0.395 |
| 0.5 Hz, altitude in 0.3048 m steps | 88, 0.316 | 171, 0.603 | 171, 0.427 | 0 | 156, 0.355 | 81, 0.211 | 156, 0.391 |
| 0.5 Hz, altitude in 10 m steps | 95, 0.249 | 171, 0.561 | 171, 0.308 | 0 | 167, 0.341 | 93, 0.2 | 167, 0.342 |
| 0.5 Hz, pressure alone in 1 Pa steps | 55, 0.307 | 55, 0.604 | 55, 0.412 | 0 | 53, 0.356 | 53, 0.213 | 53, 0.394 |
| 0.5 Hz, pressure alone in 10 Pa steps | 56, 0.308 | 56, 0.597 | 56, 0.393 | 0 | 54, 0.353 | 54, 0.207 | 54, 0.386 |
| 0.5 Hz, pressure alone in 100 Pa steps | 59, 0.201 | 59, 0.523 | 59, 0.223 | 0 | 58, 0.331 | 58, 0.17 | 58, 0.25 |
| its accelerometer at 500 Hz | 62, 0.467 | 71, 0.684 | 71, 0.673 | 24, 0.33 | 71, 0.503 | 62, 0.353 | 71, 0.583 |
| its accelerometer at 100 Hz | 62, 0.467 | 71, 0.684 | 71, 0.673 | 24, 0.33 | 71, 0.503 | 62, 0.353 | 71, 0.583 |
| its accelerometer at 20 Hz | 62, 0.467 | 71, 0.684 | 71, 0.673 | 24, 0.33 | 71, 0.503 | 62, 0.353 | 71, 0.583 |
| its accelerometer set to ±8 g | 38, 0.386 | 38, 0.675 | 38, 0.389 | 14, 0.279 | 38, 0.387 | 38, 0.353 | 38, 0.554 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | 171, 0.309 | 171, 0.681 | 171, 0.602 | 56, 0.356 | 170, 0.233 | 170, 0.251 | 170, 0.551 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | 49, 0.183 | 171, 0.648 | 171, 0.602 | 56, 0.356 | 170, 0.187 | 49, 0.141 | 170, 0.485 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | 0 | 171, 0.648 | 171, 0.602 | 56, 0.356 | 170, 0.187 | 0 | 170, 0.485 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | 171, 0.274 | 171, 0.668 | 171, 0.584 | 55, 0.342 | 171, 0.216 | 171, 0.232 | 171, 0.513 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | 18, 0.143 | 18, 0.526 | 18, 0.27 | 5, 0.308 | 18, 0.0971 | 18, 0.12 | 18, 0.302 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | 1, 0.142 | 1, 0.462 | 1, 0.148 | 0 | 1, 0.062 | 1, 0.0961 | 1, 0.235 |
| altos | 24, 0.467 | 33, 0.684 | 33, 0.673 | 10, 0.33 | 33, 0.503 | 24, 0.289 | 33, 0.583 |
| its own, with an 18.5 kPa dip for 0.1 s | 90, 0.467 | 153, 0.711 | 153, 0.673 | 54, 0.33 | 153, 0.387 | 90, 0.369 | 153, 0.595 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | 90, 0.467 | 69, 0.68 | 69, 0.673 | 25, 0.33 | 69, 0.331 | 36, 0.346 | 69, 0.573 |
| its own, with 821 m up in 1.1 s and back | 90, 0.467 | 0 | 0 | 0 | 0 | 0 | 0 |
| gnss-tracker | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| eggtimer | 15, 0.442 | 39, 0.668 | 39, 0.583 | 14, 0.285 | 39, 0.398 | 15, 0.246 | 39, 0.49 |
| perfectflite | 26, 0.465 | 31, 0.709 | 31, 0.246 | 10, 0.301 | 31, 0.331 | 26, 0.369 | 31, 0.595 |
| rrc3 | 0 | 30, 0.587 | 30, 0.451 | 6, 0.147 | 30, 0.26 | 0 | 30, 0.47 |

### The accelerometer's readings and the canopies'

| Log | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|
| imu-500hz | 38, 0.282 | 38, 0.357 | 16, 0.647 | 16, 0.549 | 38, 0.619 |
| 500 Hz, altitude, no step | 0 | 56, 0.0424 | 87, 0.678 | 87, 0.585 | 170, 0.686 |
| 500 Hz, altitude in 0.3048 m steps | 0 | 56, 0.0424 | 87, 0.677 | 87, 0.584 | 171, 0.684 |
| 500 Hz, altitude in 10 m steps | 0 | 54, 0.0581 | 87, 0.642 | 87, 0.547 | 171, 0.666 |
| 500 Hz, pressure alone in 1 Pa steps | 0 | 56, 0.0471 | 87, 0.678 | 87, 0.584 | 170, 0.685 |
| 500 Hz, pressure alone in 10 Pa steps | 0 | 56, 0 | 87, 0.67 | 87, 0.579 | 171, 0.683 |
| 500 Hz, pressure alone in 100 Pa steps | 0 | 54, 0.0872 | 87, 0.609 | 87, 0.553 | 171, 0.629 |
| 100 Hz, altitude, no step | 0 | 55, 0.0115 | 87, 0.675 | 87, 0.559 | 171, 0.68 |
| 100 Hz, altitude in 0.3048 m steps | 0 | 55, 0.0115 | 87, 0.672 | 87, 0.568 | 171, 0.677 |
| 100 Hz, altitude in 10 m steps | 0 | 53, 0.132 | 87, 0.612 | 87, 0.565 | 171, 0.669 |
| 100 Hz, pressure alone in 1 Pa steps | 0 | 55, 0.0115 | 87, 0.674 | 87, 0.569 | 171, 0.679 |
| 100 Hz, pressure alone in 10 Pa steps | 0 | 55, 0.0115 | 87, 0.663 | 87, 0.578 | 171, 0.675 |
| 100 Hz, pressure alone in 100 Pa steps | 0 | 54, 0.125 | 87, 0.607 | 87, 0.563 | 171, 0.629 |
| 20 Hz, altitude, no step | 0 | 55, 0.0677 | 87, 0.682 | 87, 0.587 | 170, 0.686 |
| 20 Hz, altitude in 0.3048 m steps | 0 | 56, 0.0677 | 87, 0.68 | 87, 0.597 | 170, 0.684 |
| 20 Hz, altitude in 10 m steps | 0 | 54, 0.425 | 87, 0.638 | 87, 0.563 | 171, 0.63 |
| 20 Hz, pressure alone in 1 Pa steps | 0 | 55, 0.0677 | 87, 0.682 | 87, 0.592 | 170, 0.686 |
| 20 Hz, pressure alone in 10 Pa steps | 0 | 55, 0.0298 | 87, 0.676 | 87, 0.597 | 171, 0.676 |
| 20 Hz, pressure alone in 100 Pa steps | 0 | 54, 0.713 | 87, 0.608 | 87, 0.574 | 171, 0.629 |
| 5 Hz, altitude, no step | 0 | 0 | 87, 0.677 | 87, 0.541 | 170, 0.681 |
| 5 Hz, altitude in 0.3048 m steps | 0 | 0 | 87, 0.674 | 87, 0.537 | 170, 0.679 |
| 5 Hz, altitude in 10 m steps | 0 | 0 | 87, 0.645 | 87, 0.546 | 171, 0.629 |
| 5 Hz, pressure alone in 1 Pa steps | 0 | 0 | 87, 0.676 | 87, 0.541 | 170, 0.68 |
| 5 Hz, pressure alone in 10 Pa steps | 0 | 0 | 87, 0.674 | 87, 0.566 | 171, 0.676 |
| 5 Hz, pressure alone in 100 Pa steps | 0 | 0 | 87, 0.615 | 87, 0.556 | 171, 0.628 |
| 1 Hz, altitude, no step | 0 | 0 | 0 | 0 | 0 |
| 1 Hz, altitude in 0.3048 m steps | 0 | 0 | 0 | 0 | 0 |
| 1 Hz, altitude in 10 m steps | 0 | 0 | 76, 0.579 | 76, 0.643 | 96, 0.561 |
| 1 Hz, pressure alone in 1 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 1 Hz, pressure alone in 10 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 1 Hz, pressure alone in 100 Pa steps | 0 | 0 | 65, 0.558 | 65, 0.571 | 83, 0.54 |
| 0.5 Hz, altitude, no step | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, altitude in 0.3048 m steps | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, altitude in 10 m steps | 0 | 0 | 45, 0.488 | 45, 0.561 | 45, 0.519 |
| 0.5 Hz, pressure alone in 1 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, pressure alone in 10 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, pressure alone in 100 Pa steps | 0 | 0 | 0 | 0 | 0 |
| its accelerometer at 500 Hz | 71, 0.514 | 70, 0.357 | 36, 0.647 | 36, 0.549 | 71, 0.669 |
| its accelerometer at 100 Hz | 71, 0.69 | 69, 0.308 | 36, 0.647 | 36, 0.549 | 71, 0.669 |
| its accelerometer at 20 Hz | 71, 0.558 | 70, 0.235 | 36, 0.647 | 36, 0.549 | 71, 0.669 |
| its accelerometer set to ±8 g | 38, 0.283 | 38, 0.271 | 16, 0.647 | 16, 0.549 | 38, 0.619 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | 0 | 56, 0.0677 | 87, 0.68 | 87, 0.597 | 170, 0.682 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | 0 | 56, 0.0677 | 87, 0.68 | 87, 0.597 | 170, 0.684 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | 0 | 56, 0.0677 | 87, 0.68 | 87, 0.597 | 170, 0.684 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | 0 | 55, 0.0298 | 87, 0.676 | 87, 0.597 | 171, 0.676 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | 0 | 5, 0 | 4, 0.511 | 4, 0.501 | 18, 0.679 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | 0 | 0 | 0 | 0 | 1, 0.68 |
| altos | 33, 0.69 | 31, 0.23 | 20, 0.632 | 20, 0.523 | 33, 0.669 |
| its own, with an 18.5 kPa dip for 0.1 s | 63, 0.69 | 91, 0.357 | 64, 0.681 | 64, 0.549 | 118, 0.682 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | 29, 0.69 | 42, 0.23 | 21, 0.631 | 21, 0.523 | 34, 0.666 |
| its own, with 821 m up in 1.1 s and back | 0 | 0 | 0 | 0 | 0 |
| gnss-tracker | 0 | 0 | 0 | 0 | 0 |
| eggtimer | 0 | 14, 0 | 0 | 0 | 0 |
| perfectflite | 0 | 10, 0 | 11, 0.68 | 11, 0.531 | 31, 0.682 |
| rrc3 | 0 | 6, 0 | 17, 0.584 | 17, 0.534 | 30, 0.612 |

### Readings withheld

Each reading withheld, by reason; beside them, a drogue or a main's opening that the truth has none of, on a flight that came down under one canopy or none, as none to read.

| Log | Reading | Reason | Flights |
|---|---|---|---:|
| imu-500hz | top speed | `transonic` | 24 |
| imu-500hz | drogue rate | none to read | 22 |
| imu-500hz | main opening | none to read | 22 |
| 500 Hz, altitude, no step | top speed | `transonic` | 115 |
| 500 Hz, altitude, no step | landing | `ends_before_landing` | 1 |
| 500 Hz, altitude, no step | flight time | `ends_before_landing` | 1 |
| 500 Hz, altitude, no step | descent rate | `ends_before_landing` | 1 |
| 500 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, altitude, no step | burnout | `transonic` | 115 |
| 500 Hz, altitude, no step | drogue rate | `ends_before_landing` | 1 |
| 500 Hz, altitude, no step | drogue rate | none to read | 83 |
| 500 Hz, altitude, no step | main opening | `ends_before_landing` | 1 |
| 500 Hz, altitude, no step | main opening | none to read | 83 |
| 500 Hz, altitude, no step | main rate | `ends_before_landing` | 1 |
| 500 Hz, altitude in 0.3048 m steps | top speed | `transonic` | 115 |
| 500 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, altitude in 0.3048 m steps | burnout | `transonic` | 115 |
| 500 Hz, altitude in 0.3048 m steps | drogue rate | none to read | 84 |
| 500 Hz, altitude in 0.3048 m steps | main opening | none to read | 84 |
| 500 Hz, altitude in 10 m steps | top speed | `transonic` | 117 |
| 500 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, altitude in 10 m steps | burnout | `transonic` | 117 |
| 500 Hz, altitude in 10 m steps | drogue rate | none to read | 84 |
| 500 Hz, altitude in 10 m steps | main opening | none to read | 84 |
| 500 Hz, pressure alone in 1 Pa steps | top speed | `transonic` | 115 |
| 500 Hz, pressure alone in 1 Pa steps | landing | `ends_before_landing` | 1 |
| 500 Hz, pressure alone in 1 Pa steps | flight time | `ends_before_landing` | 1 |
| 500 Hz, pressure alone in 1 Pa steps | descent rate | `ends_before_landing` | 1 |
| 500 Hz, pressure alone in 1 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, pressure alone in 1 Pa steps | burnout | `transonic` | 115 |
| 500 Hz, pressure alone in 1 Pa steps | drogue rate | `ends_before_landing` | 1 |
| 500 Hz, pressure alone in 1 Pa steps | drogue rate | none to read | 83 |
| 500 Hz, pressure alone in 1 Pa steps | main opening | `ends_before_landing` | 1 |
| 500 Hz, pressure alone in 1 Pa steps | main opening | none to read | 83 |
| 500 Hz, pressure alone in 1 Pa steps | main rate | `ends_before_landing` | 1 |
| 500 Hz, pressure alone in 10 Pa steps | top speed | `transonic` | 115 |
| 500 Hz, pressure alone in 10 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, pressure alone in 10 Pa steps | burnout | `transonic` | 115 |
| 500 Hz, pressure alone in 10 Pa steps | drogue rate | none to read | 84 |
| 500 Hz, pressure alone in 10 Pa steps | main opening | none to read | 84 |
| 500 Hz, pressure alone in 100 Pa steps | top speed | `transonic` | 117 |
| 500 Hz, pressure alone in 100 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, pressure alone in 100 Pa steps | burnout | `transonic` | 117 |
| 500 Hz, pressure alone in 100 Pa steps | drogue rate | none to read | 84 |
| 500 Hz, pressure alone in 100 Pa steps | main opening | none to read | 84 |
| 100 Hz, altitude, no step | top speed | `transonic` | 116 |
| 100 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, altitude, no step | burnout | `transonic` | 116 |
| 100 Hz, altitude, no step | drogue rate | none to read | 84 |
| 100 Hz, altitude, no step | main opening | none to read | 84 |
| 100 Hz, altitude in 0.3048 m steps | top speed | `transonic` | 116 |
| 100 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, altitude in 0.3048 m steps | burnout | `transonic` | 116 |
| 100 Hz, altitude in 0.3048 m steps | drogue rate | none to read | 84 |
| 100 Hz, altitude in 0.3048 m steps | main opening | none to read | 84 |
| 100 Hz, altitude in 10 m steps | top speed | `transonic` | 118 |
| 100 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, altitude in 10 m steps | burnout | `transonic` | 118 |
| 100 Hz, altitude in 10 m steps | drogue rate | none to read | 84 |
| 100 Hz, altitude in 10 m steps | main opening | none to read | 84 |
| 100 Hz, pressure alone in 1 Pa steps | top speed | `transonic` | 116 |
| 100 Hz, pressure alone in 1 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, pressure alone in 1 Pa steps | burnout | `transonic` | 116 |
| 100 Hz, pressure alone in 1 Pa steps | drogue rate | none to read | 84 |
| 100 Hz, pressure alone in 1 Pa steps | main opening | none to read | 84 |
| 100 Hz, pressure alone in 10 Pa steps | top speed | `transonic` | 116 |
| 100 Hz, pressure alone in 10 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, pressure alone in 10 Pa steps | burnout | `transonic` | 116 |
| 100 Hz, pressure alone in 10 Pa steps | drogue rate | none to read | 84 |
| 100 Hz, pressure alone in 10 Pa steps | main opening | none to read | 84 |
| 100 Hz, pressure alone in 100 Pa steps | top speed | `transonic` | 117 |
| 100 Hz, pressure alone in 100 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, pressure alone in 100 Pa steps | burnout | `transonic` | 117 |
| 100 Hz, pressure alone in 100 Pa steps | drogue rate | none to read | 84 |
| 100 Hz, pressure alone in 100 Pa steps | main opening | none to read | 84 |
| 20 Hz, altitude, no step | top speed | `transonic` | 116 |
| 20 Hz, altitude, no step | landing | `ends_before_landing` | 1 |
| 20 Hz, altitude, no step | flight time | `ends_before_landing` | 1 |
| 20 Hz, altitude, no step | descent rate | `ends_before_landing` | 1 |
| 20 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude, no step | burnout | `transonic` | 116 |
| 20 Hz, altitude, no step | drogue rate | `ends_before_landing` | 1 |
| 20 Hz, altitude, no step | drogue rate | none to read | 83 |
| 20 Hz, altitude, no step | main opening | `ends_before_landing` | 1 |
| 20 Hz, altitude, no step | main opening | none to read | 83 |
| 20 Hz, altitude, no step | main rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | top speed | `transonic` | 115 |
| 20 Hz, altitude in 0.3048 m steps | landing | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | flight time | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | descent rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps | burnout | `transonic` | 115 |
| 20 Hz, altitude in 0.3048 m steps | drogue rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | drogue rate | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps | main opening | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | main opening | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps | main rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 10 m steps | top speed | `transonic` | 117 |
| 20 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 10 m steps | burnout | `transonic` | 117 |
| 20 Hz, altitude in 10 m steps | drogue rate | none to read | 84 |
| 20 Hz, altitude in 10 m steps | main opening | none to read | 84 |
| 20 Hz, pressure alone in 1 Pa steps | top speed | `transonic` | 116 |
| 20 Hz, pressure alone in 1 Pa steps | landing | `ends_before_landing` | 1 |
| 20 Hz, pressure alone in 1 Pa steps | flight time | `ends_before_landing` | 1 |
| 20 Hz, pressure alone in 1 Pa steps | descent rate | `ends_before_landing` | 1 |
| 20 Hz, pressure alone in 1 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, pressure alone in 1 Pa steps | burnout | `transonic` | 116 |
| 20 Hz, pressure alone in 1 Pa steps | drogue rate | `ends_before_landing` | 1 |
| 20 Hz, pressure alone in 1 Pa steps | drogue rate | none to read | 83 |
| 20 Hz, pressure alone in 1 Pa steps | main opening | `ends_before_landing` | 1 |
| 20 Hz, pressure alone in 1 Pa steps | main opening | none to read | 83 |
| 20 Hz, pressure alone in 1 Pa steps | main rate | `ends_before_landing` | 1 |
| 20 Hz, pressure alone in 10 Pa steps | top speed | `transonic` | 116 |
| 20 Hz, pressure alone in 10 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, pressure alone in 10 Pa steps | burnout | `transonic` | 116 |
| 20 Hz, pressure alone in 10 Pa steps | drogue rate | none to read | 84 |
| 20 Hz, pressure alone in 10 Pa steps | main opening | none to read | 84 |
| 20 Hz, pressure alone in 100 Pa steps | top speed | `transonic` | 117 |
| 20 Hz, pressure alone in 100 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, pressure alone in 100 Pa steps | burnout | `transonic` | 117 |
| 20 Hz, pressure alone in 100 Pa steps | drogue rate | none to read | 84 |
| 20 Hz, pressure alone in 100 Pa steps | main opening | none to read | 84 |
| 5 Hz, altitude, no step | top speed | `sampled_too_slowly` | 171 |
| 5 Hz, altitude, no step | landing | `ends_before_landing` | 1 |
| 5 Hz, altitude, no step | flight time | `ends_before_landing` | 1 |
| 5 Hz, altitude, no step | descent rate | `ends_before_landing` | 1 |
| 5 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 5 Hz, altitude, no step | burnout | `sampled_too_slowly` | 171 |
| 5 Hz, altitude, no step | drogue rate | `ends_before_landing` | 1 |
| 5 Hz, altitude, no step | drogue rate | none to read | 83 |
| 5 Hz, altitude, no step | main opening | `ends_before_landing` | 1 |
| 5 Hz, altitude, no step | main opening | none to read | 83 |
| 5 Hz, altitude, no step | main rate | `ends_before_landing` | 1 |
| 5 Hz, altitude in 0.3048 m steps | top speed | `sampled_too_slowly` | 171 |
| 5 Hz, altitude in 0.3048 m steps | landing | `ends_before_landing` | 1 |
| 5 Hz, altitude in 0.3048 m steps | flight time | `ends_before_landing` | 1 |
| 5 Hz, altitude in 0.3048 m steps | descent rate | `ends_before_landing` | 1 |
| 5 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 5 Hz, altitude in 0.3048 m steps | burnout | `sampled_too_slowly` | 171 |
| 5 Hz, altitude in 0.3048 m steps | drogue rate | `ends_before_landing` | 1 |
| 5 Hz, altitude in 0.3048 m steps | drogue rate | none to read | 83 |
| 5 Hz, altitude in 0.3048 m steps | main opening | `ends_before_landing` | 1 |
| 5 Hz, altitude in 0.3048 m steps | main opening | none to read | 83 |
| 5 Hz, altitude in 0.3048 m steps | main rate | `ends_before_landing` | 1 |
| 5 Hz, altitude in 10 m steps | top speed | `sampled_too_slowly` | 171 |
| 5 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 5 Hz, altitude in 10 m steps | burnout | `sampled_too_slowly` | 171 |
| 5 Hz, altitude in 10 m steps | drogue rate | none to read | 84 |
| 5 Hz, altitude in 10 m steps | main opening | none to read | 84 |
| 5 Hz, pressure alone in 1 Pa steps | top speed | `sampled_too_slowly` | 171 |
| 5 Hz, pressure alone in 1 Pa steps | landing | `ends_before_landing` | 1 |
| 5 Hz, pressure alone in 1 Pa steps | flight time | `ends_before_landing` | 1 |
| 5 Hz, pressure alone in 1 Pa steps | descent rate | `ends_before_landing` | 1 |
| 5 Hz, pressure alone in 1 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 5 Hz, pressure alone in 1 Pa steps | burnout | `sampled_too_slowly` | 171 |
| 5 Hz, pressure alone in 1 Pa steps | drogue rate | `ends_before_landing` | 1 |
| 5 Hz, pressure alone in 1 Pa steps | drogue rate | none to read | 83 |
| 5 Hz, pressure alone in 1 Pa steps | main opening | `ends_before_landing` | 1 |
| 5 Hz, pressure alone in 1 Pa steps | main opening | none to read | 83 |
| 5 Hz, pressure alone in 1 Pa steps | main rate | `ends_before_landing` | 1 |
| 5 Hz, pressure alone in 10 Pa steps | top speed | `sampled_too_slowly` | 171 |
| 5 Hz, pressure alone in 10 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 5 Hz, pressure alone in 10 Pa steps | burnout | `sampled_too_slowly` | 171 |
| 5 Hz, pressure alone in 10 Pa steps | drogue rate | none to read | 84 |
| 5 Hz, pressure alone in 10 Pa steps | main opening | none to read | 84 |
| 5 Hz, pressure alone in 100 Pa steps | top speed | `sampled_too_slowly` | 171 |
| 5 Hz, pressure alone in 100 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 5 Hz, pressure alone in 100 Pa steps | burnout | `sampled_too_slowly` | 171 |
| 5 Hz, pressure alone in 100 Pa steps | drogue rate | none to read | 84 |
| 5 Hz, pressure alone in 100 Pa steps | main opening | none to read | 84 |
| 1 Hz, altitude, no step | liftoff | `short_pad` | 13 |
| 1 Hz, altitude, no step | top speed | `sampled_too_slowly` | 171 |
| 1 Hz, altitude, no step | landing | `ends_before_landing` | 1 |
| 1 Hz, altitude, no step | flight time | `ends_before_landing` | 1 |
| 1 Hz, altitude, no step | flight time | `short_pad` | 13 |
| 1 Hz, altitude, no step | descent rate | `ends_before_landing` | 1 |
| 1 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 1 Hz, altitude, no step | burnout | `sampled_too_slowly` | 171 |
| 1 Hz, altitude, no step | drogue rate | `ends_before_landing` | 1 |
| 1 Hz, altitude, no step | drogue rate | `sampled_too_slowly` | 170 |
| 1 Hz, altitude, no step | main opening | `ends_before_landing` | 1 |
| 1 Hz, altitude, no step | main opening | `sampled_too_slowly` | 170 |
| 1 Hz, altitude, no step | main rate | `ends_before_landing` | 1 |
| 1 Hz, altitude, no step | main rate | `sampled_too_slowly` | 170 |
| 1 Hz, altitude in 0.3048 m steps | liftoff | `short_pad` | 12 |
| 1 Hz, altitude in 0.3048 m steps | top speed | `sampled_too_slowly` | 171 |
| 1 Hz, altitude in 0.3048 m steps | flight time | `short_pad` | 12 |
| 1 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 1 Hz, altitude in 0.3048 m steps | burnout | `sampled_too_slowly` | 171 |
| 1 Hz, altitude in 0.3048 m steps | drogue rate | `sampled_too_slowly` | 171 |
| 1 Hz, altitude in 0.3048 m steps | main opening | `sampled_too_slowly` | 171 |
| 1 Hz, altitude in 0.3048 m steps | main rate | `sampled_too_slowly` | 171 |
| 1 Hz, altitude in 10 m steps | liftoff | `short_pad` | 3 |
| 1 Hz, altitude in 10 m steps | top speed | `sampled_too_slowly` | 171 |
| 1 Hz, altitude in 10 m steps | flight time | `short_pad` | 3 |
| 1 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 1 Hz, altitude in 10 m steps | burnout | `sampled_too_slowly` | 171 |
| 1 Hz, altitude in 10 m steps | drogue rate | `sampled_too_slowly` | 75 |
| 1 Hz, altitude in 10 m steps | drogue rate | none to read | 20 |
| 1 Hz, altitude in 10 m steps | main opening | `sampled_too_slowly` | 75 |
| 1 Hz, altitude in 10 m steps | main opening | none to read | 20 |
| 1 Hz, altitude in 10 m steps | main rate | `sampled_too_slowly` | 75 |
| 1 Hz, pressure alone in 1 Pa steps | liftoff | `short_pad` | 38 |
| 1 Hz, pressure alone in 1 Pa steps | apogee height | `short_pad` | 38 |
| 1 Hz, pressure alone in 1 Pa steps | apogee time | `short_pad` | 38 |
| 1 Hz, pressure alone in 1 Pa steps | top speed | `sampled_too_slowly` | 133 |
| 1 Hz, pressure alone in 1 Pa steps | top speed | `short_pad` | 38 |
| 1 Hz, pressure alone in 1 Pa steps | landing | `short_pad` | 38 |
| 1 Hz, pressure alone in 1 Pa steps | flight time | `short_pad` | 38 |
| 1 Hz, pressure alone in 1 Pa steps | descent rate | `short_pad` | 38 |
| 1 Hz, pressure alone in 1 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 1 Hz, pressure alone in 1 Pa steps | burnout | `sampled_too_slowly` | 133 |
| 1 Hz, pressure alone in 1 Pa steps | burnout | `short_pad` | 38 |
| 1 Hz, pressure alone in 1 Pa steps | drogue rate | `sampled_too_slowly` | 133 |
| 1 Hz, pressure alone in 1 Pa steps | drogue rate | `short_pad` | 38 |
| 1 Hz, pressure alone in 1 Pa steps | main opening | `sampled_too_slowly` | 133 |
| 1 Hz, pressure alone in 1 Pa steps | main opening | `short_pad` | 38 |
| 1 Hz, pressure alone in 1 Pa steps | main rate | `sampled_too_slowly` | 133 |
| 1 Hz, pressure alone in 1 Pa steps | main rate | `short_pad` | 38 |
| 1 Hz, pressure alone in 10 Pa steps | liftoff | `short_pad` | 36 |
| 1 Hz, pressure alone in 10 Pa steps | apogee height | `short_pad` | 36 |
| 1 Hz, pressure alone in 10 Pa steps | apogee time | `short_pad` | 36 |
| 1 Hz, pressure alone in 10 Pa steps | top speed | `sampled_too_slowly` | 135 |
| 1 Hz, pressure alone in 10 Pa steps | top speed | `short_pad` | 36 |
| 1 Hz, pressure alone in 10 Pa steps | landing | `short_pad` | 36 |
| 1 Hz, pressure alone in 10 Pa steps | flight time | `short_pad` | 36 |
| 1 Hz, pressure alone in 10 Pa steps | descent rate | `short_pad` | 36 |
| 1 Hz, pressure alone in 10 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 1 Hz, pressure alone in 10 Pa steps | burnout | `sampled_too_slowly` | 135 |
| 1 Hz, pressure alone in 10 Pa steps | burnout | `short_pad` | 36 |
| 1 Hz, pressure alone in 10 Pa steps | drogue rate | `sampled_too_slowly` | 135 |
| 1 Hz, pressure alone in 10 Pa steps | drogue rate | `short_pad` | 36 |
| 1 Hz, pressure alone in 10 Pa steps | main opening | `sampled_too_slowly` | 135 |
| 1 Hz, pressure alone in 10 Pa steps | main opening | `short_pad` | 36 |
| 1 Hz, pressure alone in 10 Pa steps | main rate | `sampled_too_slowly` | 135 |
| 1 Hz, pressure alone in 10 Pa steps | main rate | `short_pad` | 36 |
| 1 Hz, pressure alone in 100 Pa steps | liftoff | `short_pad` | 32 |
| 1 Hz, pressure alone in 100 Pa steps | apogee height | `short_pad` | 32 |
| 1 Hz, pressure alone in 100 Pa steps | apogee time | `short_pad` | 32 |
| 1 Hz, pressure alone in 100 Pa steps | top speed | `sampled_too_slowly` | 139 |
| 1 Hz, pressure alone in 100 Pa steps | top speed | `short_pad` | 32 |
| 1 Hz, pressure alone in 100 Pa steps | landing | `short_pad` | 32 |
| 1 Hz, pressure alone in 100 Pa steps | flight time | `short_pad` | 32 |
| 1 Hz, pressure alone in 100 Pa steps | descent rate | `short_pad` | 32 |
| 1 Hz, pressure alone in 100 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 1 Hz, pressure alone in 100 Pa steps | burnout | `sampled_too_slowly` | 139 |
| 1 Hz, pressure alone in 100 Pa steps | burnout | `short_pad` | 32 |
| 1 Hz, pressure alone in 100 Pa steps | drogue rate | `sampled_too_slowly` | 56 |
| 1 Hz, pressure alone in 100 Pa steps | drogue rate | `short_pad` | 32 |
| 1 Hz, pressure alone in 100 Pa steps | drogue rate | none to read | 18 |
| 1 Hz, pressure alone in 100 Pa steps | main opening | `sampled_too_slowly` | 56 |
| 1 Hz, pressure alone in 100 Pa steps | main opening | `short_pad` | 32 |
| 1 Hz, pressure alone in 100 Pa steps | main opening | none to read | 18 |
| 1 Hz, pressure alone in 100 Pa steps | main rate | `sampled_too_slowly` | 56 |
| 1 Hz, pressure alone in 100 Pa steps | main rate | `short_pad` | 32 |
| 0.5 Hz, altitude, no step | liftoff | `short_pad` | 83 |
| 0.5 Hz, altitude, no step | top speed | `sampled_too_slowly` | 171 |
| 0.5 Hz, altitude, no step | landing | `ends_before_landing` | 16 |
| 0.5 Hz, altitude, no step | flight time | `ends_before_landing` | 7 |
| 0.5 Hz, altitude, no step | flight time | `short_pad` | 83 |
| 0.5 Hz, altitude, no step | descent rate | `ends_before_landing` | 16 |
| 0.5 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, altitude, no step | burnout | `sampled_too_slowly` | 171 |
| 0.5 Hz, altitude, no step | drogue rate | `ends_before_landing` | 16 |
| 0.5 Hz, altitude, no step | drogue rate | `sampled_too_slowly` | 155 |
| 0.5 Hz, altitude, no step | main opening | `ends_before_landing` | 16 |
| 0.5 Hz, altitude, no step | main opening | `sampled_too_slowly` | 155 |
| 0.5 Hz, altitude, no step | main rate | `ends_before_landing` | 16 |
| 0.5 Hz, altitude, no step | main rate | `sampled_too_slowly` | 155 |
| 0.5 Hz, altitude in 0.3048 m steps | liftoff | `short_pad` | 83 |
| 0.5 Hz, altitude in 0.3048 m steps | top speed | `sampled_too_slowly` | 171 |
| 0.5 Hz, altitude in 0.3048 m steps | landing | `ends_before_landing` | 15 |
| 0.5 Hz, altitude in 0.3048 m steps | flight time | `ends_before_landing` | 7 |
| 0.5 Hz, altitude in 0.3048 m steps | flight time | `short_pad` | 83 |
| 0.5 Hz, altitude in 0.3048 m steps | descent rate | `ends_before_landing` | 15 |
| 0.5 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, altitude in 0.3048 m steps | burnout | `sampled_too_slowly` | 171 |
| 0.5 Hz, altitude in 0.3048 m steps | drogue rate | `ends_before_landing` | 15 |
| 0.5 Hz, altitude in 0.3048 m steps | drogue rate | `sampled_too_slowly` | 156 |
| 0.5 Hz, altitude in 0.3048 m steps | main opening | `ends_before_landing` | 15 |
| 0.5 Hz, altitude in 0.3048 m steps | main opening | `sampled_too_slowly` | 156 |
| 0.5 Hz, altitude in 0.3048 m steps | main rate | `ends_before_landing` | 15 |
| 0.5 Hz, altitude in 0.3048 m steps | main rate | `sampled_too_slowly` | 156 |
| 0.5 Hz, altitude in 10 m steps | liftoff | `short_pad` | 76 |
| 0.5 Hz, altitude in 10 m steps | top speed | `sampled_too_slowly` | 171 |
| 0.5 Hz, altitude in 10 m steps | landing | `ends_before_landing` | 4 |
| 0.5 Hz, altitude in 10 m steps | flight time | `ends_before_landing` | 2 |
| 0.5 Hz, altitude in 10 m steps | flight time | `short_pad` | 76 |
| 0.5 Hz, altitude in 10 m steps | descent rate | `ends_before_landing` | 4 |
| 0.5 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, altitude in 10 m steps | burnout | `sampled_too_slowly` | 171 |
| 0.5 Hz, altitude in 10 m steps | drogue rate | `ends_before_landing` | 4 |
| 0.5 Hz, altitude in 10 m steps | drogue rate | `sampled_too_slowly` | 122 |
| 0.5 Hz, altitude in 10 m steps | main opening | `ends_before_landing` | 4 |
| 0.5 Hz, altitude in 10 m steps | main opening | `sampled_too_slowly` | 122 |
| 0.5 Hz, altitude in 10 m steps | main rate | `ends_before_landing` | 4 |
| 0.5 Hz, altitude in 10 m steps | main rate | `sampled_too_slowly` | 122 |
| 0.5 Hz, pressure alone in 1 Pa steps | liftoff | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | apogee height | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | apogee time | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | top speed | `sampled_too_slowly` | 55 |
| 0.5 Hz, pressure alone in 1 Pa steps | top speed | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | landing | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 1 Pa steps | landing | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | flight time | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 1 Pa steps | flight time | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | descent rate | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 1 Pa steps | descent rate | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, pressure alone in 1 Pa steps | burnout | `sampled_too_slowly` | 55 |
| 0.5 Hz, pressure alone in 1 Pa steps | burnout | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | drogue rate | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 1 Pa steps | drogue rate | `sampled_too_slowly` | 53 |
| 0.5 Hz, pressure alone in 1 Pa steps | drogue rate | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | main opening | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 1 Pa steps | main opening | `sampled_too_slowly` | 53 |
| 0.5 Hz, pressure alone in 1 Pa steps | main opening | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | main rate | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 1 Pa steps | main rate | `sampled_too_slowly` | 53 |
| 0.5 Hz, pressure alone in 1 Pa steps | main rate | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 10 Pa steps | liftoff | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | apogee height | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | apogee time | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | top speed | `sampled_too_slowly` | 56 |
| 0.5 Hz, pressure alone in 10 Pa steps | top speed | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | landing | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 10 Pa steps | landing | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | flight time | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 10 Pa steps | flight time | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | descent rate | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 10 Pa steps | descent rate | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, pressure alone in 10 Pa steps | burnout | `sampled_too_slowly` | 56 |
| 0.5 Hz, pressure alone in 10 Pa steps | burnout | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | drogue rate | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 10 Pa steps | drogue rate | `sampled_too_slowly` | 54 |
| 0.5 Hz, pressure alone in 10 Pa steps | drogue rate | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | main opening | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 10 Pa steps | main opening | `sampled_too_slowly` | 54 |
| 0.5 Hz, pressure alone in 10 Pa steps | main opening | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | main rate | `ends_before_landing` | 2 |
| 0.5 Hz, pressure alone in 10 Pa steps | main rate | `sampled_too_slowly` | 54 |
| 0.5 Hz, pressure alone in 10 Pa steps | main rate | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 100 Pa steps | liftoff | `short_pad` | 112 |
| 0.5 Hz, pressure alone in 100 Pa steps | apogee height | `short_pad` | 112 |
| 0.5 Hz, pressure alone in 100 Pa steps | apogee time | `short_pad` | 112 |
| 0.5 Hz, pressure alone in 100 Pa steps | top speed | `sampled_too_slowly` | 59 |
| 0.5 Hz, pressure alone in 100 Pa steps | top speed | `short_pad` | 112 |
| 0.5 Hz, pressure alone in 100 Pa steps | landing | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | landing | `short_pad` | 112 |
| 0.5 Hz, pressure alone in 100 Pa steps | flight time | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | flight time | `short_pad` | 112 |
| 0.5 Hz, pressure alone in 100 Pa steps | descent rate | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | descent rate | `short_pad` | 112 |
| 0.5 Hz, pressure alone in 100 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, pressure alone in 100 Pa steps | burnout | `sampled_too_slowly` | 59 |
| 0.5 Hz, pressure alone in 100 Pa steps | burnout | `short_pad` | 112 |
| 0.5 Hz, pressure alone in 100 Pa steps | drogue rate | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | drogue rate | `sampled_too_slowly` | 58 |
| 0.5 Hz, pressure alone in 100 Pa steps | drogue rate | `short_pad` | 112 |
| 0.5 Hz, pressure alone in 100 Pa steps | main opening | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | main opening | `sampled_too_slowly` | 58 |
| 0.5 Hz, pressure alone in 100 Pa steps | main opening | `short_pad` | 112 |
| 0.5 Hz, pressure alone in 100 Pa steps | main rate | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | main rate | `sampled_too_slowly` | 58 |
| 0.5 Hz, pressure alone in 100 Pa steps | main rate | `short_pad` | 112 |
| its accelerometer at 500 Hz | liftoff | `short_pad` | 9 |
| its accelerometer at 500 Hz | top speed | `transonic` | 47 |
| its accelerometer at 500 Hz | flight time | `short_pad` | 9 |
| its accelerometer at 500 Hz | burnout | `transonic` | 1 |
| its accelerometer at 500 Hz | drogue rate | none to read | 35 |
| its accelerometer at 500 Hz | main opening | none to read | 35 |
| its accelerometer at 100 Hz | liftoff | `short_pad` | 9 |
| its accelerometer at 100 Hz | top speed | `transonic` | 47 |
| its accelerometer at 100 Hz | flight time | `short_pad` | 9 |
| its accelerometer at 100 Hz | burnout | `transonic` | 2 |
| its accelerometer at 100 Hz | drogue rate | none to read | 35 |
| its accelerometer at 100 Hz | main opening | none to read | 35 |
| its accelerometer at 20 Hz | liftoff | `short_pad` | 9 |
| its accelerometer at 20 Hz | top speed | `transonic` | 47 |
| its accelerometer at 20 Hz | flight time | `short_pad` | 9 |
| its accelerometer at 20 Hz | burnout | `transonic` | 1 |
| its accelerometer at 20 Hz | drogue rate | none to read | 35 |
| its accelerometer at 20 Hz | main opening | none to read | 35 |
| its accelerometer set to ±8 g | top speed | `transonic` | 24 |
| its accelerometer set to ±8 g | drogue rate | none to read | 22 |
| its accelerometer set to ±8 g | main opening | none to read | 22 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | top speed | `transonic` | 115 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | landing | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | flight time | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | descent rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | burnout | `transonic` | 115 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | drogue rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | drogue rate | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | main opening | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | main opening | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | main rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | liftoff | `short_pad` | 122 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | top speed | `transonic` | 115 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | landing | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | flight time | `short_pad` | 122 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | descent rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | burnout | `transonic` | 115 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | drogue rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | drogue rate | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | main opening | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | main opening | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | main rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | liftoff | `short_pad` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | top speed | `transonic` | 115 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | landing | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | flight time | `short_pad` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | descent rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | burnout | `transonic` | 115 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | drogue rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | drogue rate | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | main opening | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | main opening | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | main rate | `ends_before_landing` | 1 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | top speed | `transonic` | 116 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | burnout | `transonic` | 116 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | drogue rate | none to read | 84 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | main opening | none to read | 84 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | liftoff | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | apogee height | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | apogee time | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | top speed | `transonic` | 13 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | top speed | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | landing | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | flight time | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | descent rate | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | burnout | `transonic` | 13 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | burnout | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | drogue rate | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | drogue rate | none to read | 14 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | main opening | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | main opening | none to read | 14 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | main rate | `short_pad` | 153 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | liftoff | `short_pad` | 170 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | apogee height | `short_pad` | 170 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | apogee time | `short_pad` | 170 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | top speed | `transonic` | 1 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | top speed | `short_pad` | 170 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | landing | `short_pad` | 170 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | flight time | `short_pad` | 170 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | descent rate | `short_pad` | 170 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | burnout | `transonic` | 1 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | burnout | `short_pad` | 170 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | drogue rate | `short_pad` | 170 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | drogue rate | none to read | 1 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | main opening | `short_pad` | 170 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | main opening | none to read | 1 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | main rate | `short_pad` | 170 |
| altos | liftoff | `short_pad` | 9 |
| altos | top speed | `transonic` | 23 |
| altos | flight time | `short_pad` | 9 |
| altos | burnout | `transonic` | 2 |
| altos | drogue rate | none to read | 13 |
| altos | main opening | none to read | 13 |
| its own, with an 18.5 kPa dip for 0.1 s | liftoff | `short_pad` | 63 |
| its own, with an 18.5 kPa dip for 0.1 s | top speed | `transonic` | 98 |
| its own, with an 18.5 kPa dip for 0.1 s | top speed | `short_pad` | 1 |
| its own, with an 18.5 kPa dip for 0.1 s | flight time | `short_pad` | 63 |
| its own, with an 18.5 kPa dip for 0.1 s | top acceleration | `no_accelerometer` | 90 |
| its own, with an 18.5 kPa dip for 0.1 s | burnout | `transonic` | 61 |
| its own, with an 18.5 kPa dip for 0.1 s | burnout | `short_pad` | 1 |
| its own, with an 18.5 kPa dip for 0.1 s | drogue rate | `sampled_too_slowly` | 35 |
| its own, with an 18.5 kPa dip for 0.1 s | drogue rate | none to read | 54 |
| its own, with an 18.5 kPa dip for 0.1 s | main opening | `sampled_too_slowly` | 35 |
| its own, with an 18.5 kPa dip for 0.1 s | main opening | none to read | 54 |
| its own, with an 18.5 kPa dip for 0.1 s | main rate | `sampled_too_slowly` | 35 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | liftoff | `short_pad` | 63 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | apogee height | `disturbed_top` | 84 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | apogee time | `disturbed_top` | 84 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | top speed | `transonic` | 44 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | top speed | `disturbed_top` | 84 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | landing | `disturbed_top` | 84 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | flight time | `short_pad` | 63 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | flight time | `disturbed_top` | 54 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | descent rate | `disturbed_top` | 84 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | top acceleration | `no_accelerometer` | 90 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | top acceleration | `disturbed_top` | 34 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | burnout | `transonic` | 27 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | burnout | `disturbed_top` | 84 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | drogue rate | `sampled_too_slowly` | 35 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | drogue rate | `disturbed_top` | 84 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | drogue rate | none to read | 13 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | main opening | `sampled_too_slowly` | 35 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | main opening | `disturbed_top` | 84 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | main opening | none to read | 13 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | main rate | `sampled_too_slowly` | 35 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | main rate | `disturbed_top` | 84 |
| its own, with 821 m up in 1.1 s and back | liftoff | `short_pad` | 63 |
| its own, with 821 m up in 1.1 s and back | apogee height | `disturbed_top` | 153 |
| its own, with 821 m up in 1.1 s and back | apogee time | `disturbed_top` | 153 |
| its own, with 821 m up in 1.1 s and back | top speed | `disturbed_top` | 153 |
| its own, with 821 m up in 1.1 s and back | landing | `disturbed_top` | 153 |
| its own, with 821 m up in 1.1 s and back | flight time | `short_pad` | 63 |
| its own, with 821 m up in 1.1 s and back | flight time | `disturbed_top` | 90 |
| its own, with 821 m up in 1.1 s and back | descent rate | `disturbed_top` | 153 |
| its own, with 821 m up in 1.1 s and back | top acceleration | `no_accelerometer` | 90 |
| its own, with 821 m up in 1.1 s and back | top acceleration | `disturbed_top` | 63 |
| its own, with 821 m up in 1.1 s and back | burnout | `disturbed_top` | 153 |
| its own, with 821 m up in 1.1 s and back | drogue rate | `disturbed_top` | 153 |
| its own, with 821 m up in 1.1 s and back | main opening | `disturbed_top` | 153 |
| its own, with 821 m up in 1.1 s and back | main rate | `disturbed_top` | 153 |
| gnss-tracker | liftoff | `receiver_dropout` | 29 |
| gnss-tracker | apogee height | `receiver_lag` | 29 |
| gnss-tracker | apogee time | `receiver_lag` | 29 |
| gnss-tracker | top speed | `receiver_lag` | 29 |
| gnss-tracker | landing | `needs` | 29 |
| gnss-tracker | flight time | `receiver_dropout` | 29 |
| gnss-tracker | descent rate | `needs` | 29 |
| gnss-tracker | top acceleration | `no_accelerometer` | 29 |
| gnss-tracker | burnout | `receiver_lag` | 29 |
| gnss-tracker | drogue rate | `needs` | 29 |
| gnss-tracker | main opening | `needs` | 29 |
| gnss-tracker | main rate | `needs` | 29 |
| eggtimer | liftoff | `short_pad` | 24 |
| eggtimer | top speed | `transonic` | 25 |
| eggtimer | flight time | `short_pad` | 24 |
| eggtimer | top acceleration | `no_accelerometer` | 39 |
| eggtimer | burnout | `transonic` | 25 |
| eggtimer | drogue rate | `sampled_too_slowly` | 39 |
| eggtimer | main opening | `sampled_too_slowly` | 39 |
| eggtimer | main rate | `sampled_too_slowly` | 39 |
| perfectflite | liftoff | `short_pad` | 5 |
| perfectflite | top speed | `transonic` | 21 |
| perfectflite | flight time | `short_pad` | 5 |
| perfectflite | top acceleration | `no_accelerometer` | 31 |
| perfectflite | burnout | `transonic` | 21 |
| perfectflite | drogue rate | none to read | 20 |
| perfectflite | main opening | none to read | 20 |
| rrc3 | liftoff | `short_pad` | 30 |
| rrc3 | top speed | `transonic` | 23 |
| rrc3 | top speed | `short_pad` | 1 |
| rrc3 | flight time | `short_pad` | 30 |
| rrc3 | top acceleration | `no_accelerometer` | 30 |
| rrc3 | burnout | `transonic` | 23 |
| rrc3 | burnout | `short_pad` | 1 |
| rrc3 | drogue rate | none to read | 13 |
| rrc3 | main opening | none to read | 13 |

## Errors on the tuning set

Each reading's errors, the reading less the truth, over every tuning flight and every log above together, beside the mean bound the readings stated. Each error is held to its own reading's bound, which differs from flight to flight and log to log, so the least or the most may pass the mean bound; the mean is for scale, and is given at the decimal place of the larger of the least and the most to three figures, the digits every platform shares. A canopy's rates are compared with the truth over the span the reader chose, its leg's ends, so an opening read early or late shows in the opening's error, not in the rates'. A floor, a burnout from the speed's peak or a clipped top acceleration, is apart: it holds while it is no more than its bound above the truth, and may lie any amount below it.

| Reading | Given | Mean error | Least | Most | Mean bound |
|---|---:|---:|---:|---:|---:|
| liftoff | 6444 | 0.21 s | -1.79 s | 1.21 s | 2.08 s |
| apogee height | 7054 | 1 m | -174 m | 197 m | 204 m |
| apogee time | 7054 | 0.01 s | -1.07 s | 1.22 s | 1.44 s |
| top speed | 1435 | 2.1 m/s | -9.21 m/s | 28.7 m/s | 38.6 m/s |
| landing | 7002 | -0.64 s | -4.36 s | 1.84 s | 4.3 s |
| flight time | 6269 | -0.9 s | -5.03 s | 3.55 s | 6.2 s |
| descent rate | 7002 | 0 m/s | -12.4 m/s | 5.71 m/s | 4 m/s |
| top acceleration | 214 | 0.4 m/s² | -11.1 m/s² | 12.4 m/s² | 14.5 m/s² |
| top acceleration, a floor | 200 | -7.6 m/s² | -75.8 m/s² | 11.6 m/s² | 16.5 m/s² |
| burnout | 373 | -0.04 s | -0.33 s | 0.0433 s | 0.877 s |
| burnout, a floor | 1322 | -0.27 s | -1.64 s | 0.941 s | 1.3 s |
| drogue rate | 2899 | 0.03 m/s | -1.62 m/s | 1.29 m/s | 1.82 m/s |
| main opening | 2899 | 0.71 s | -0.512 s | 4.72 s | 2.12 s |
| main rate | 5555 | 0.03 m/s | -5.71 m/s | 4.84 m/s | 1.69 m/s |

No tuning flight's true top acceleration reaches the range its own part clips at: the nearest, flight 57's on its imu-500hz logger, comes to 0.492 of it. With its accelerometer set to ±8 g, 28 of the 38 flights logged so have a true top that reaches that range, and 10 don't. Tops read as floors: 200; clipped at the part's range, 28; held flat at the top, 5; where the accelerometer holds the thrust only in part, with no start or no end to it, 120; sampled too seldom to be sure of the motor's peak, 47.

Clipped at the part's range: its accelerometer set to ±8 g, imu-500hz flights 0, 3, 4, 5, 7, 8, 26, 31, 34, 49, 57, 70, 73, 107, 111, 118, 123, 132, 133, 138, 141, 160, 163, 167, 175, 190, 196, 198.

Held flat at the top: its accelerometer at 20 Hz, altos flights 19, 85, 100, 144, 158.

The thrust held in part: altos, altos flights 11, 19, 45, 65, 78, 85, 100, 103, 105, 114, 122, 129, 137, 144, 145, 153, 158, 161, 162, 171, 172; its accelerometer at 500 Hz, altos flights 11, 19, 45, 65, 78, 85, 100, 103, 105, 114, 122, 129, 137, 144, 145, 153, 158, 161, 162, 171, 172; its accelerometer at 100 Hz, altos flights 11, 19, 45, 65, 78, 85, 100, 103, 105, 114, 122, 129, 137, 144, 145, 153, 158, 161, 162, 171, 172; its accelerometer at 20 Hz, altos flights 11, 25, 45, 59, 65, 78, 103, 105, 114, 122, 129, 137, 145, 153, 161, 162, 169, 171, 172; its own, with an 18.5 kPa dip for 0.1 s, altos flights 11, 19, 45, 78, 85, 100, 105, 114, 122, 129, 137, 144, 145, 153, 158, 161, 162, 171, 172; its own, with 70 m peak to peak at 2 Hz for 1 s, altos flights 11, 19, 45, 78, 85, 100, 105, 114, 122, 129, 137, 144, 145, 153, 158, 161, 162, 171, 172.

## The smoother against the truth

Each flight's own log smoothed (`hpr_flightdata::smoother`, M7.2d, ADR-300) and its height above the pad and vertical speed compared with the truth's at burnout, the top vertical speed, apogee and one moment drawn per flight, of those its log holds. Each cell gives the share of flights whose truth lies inside the smoother's 90% interval, then how many lay below and above it. A cell **fails** when the lower edge of the 99.9% Clopper–Pearson band on either side's miss share is above 5%. Logs without a barometer are withheld, and so are the few whose file starts too late in the climb to start a track from.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| Flights smoothed | | 142 | 683 | 751 |
| burnout | height | 97.2% (4 / 0) | 97.7% (16 / 0) | 96.1% (29 / 0) |
| burnout | speed | 97.9% (0 / 3) | 98.7% (5 / 4) | 97.9% (6 / 10) |
| top speed | height | 97.2% (4 / 0) | 97.8% (15 / 0) | 96.7% (25 / 0) |
| top speed | speed | 97.9% (3 / 0) | 98% (13 / 1) | 95.7% (29 / 3) |
| apogee | height | 100% (0 / 0) | 98.8% (8 / 0) | 98.3% (11 / 2) |
| apogee | speed | 100% (0 / 0) | 99.3% (2 / 3) | 99.6% (0 / 3) |
| a drawn moment | height | 100% (0 / 0) | 98.1% (12 / 1) | 98.7% (9 / 1) |
| a drawn moment | speed | 98.6% (1 / 1) | 98.1% (4 / 9) | 97.5% (9 / 10) |

### The standard errors

The median and the largest, of height in m and of speed in m/s.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| burnout | height | 58.3 / 344 | 59.1 / 398 | 58.4 / 383 |
| burnout | speed | 11.8 / 182 | 12.8 / 175 | 13.4 / 240 |
| top speed | height | 61.4 / 289 | 61.9 / 318 | 61.7 / 329 |
| top speed | speed | 14.1 / 177 | 13.9 / 197 | 13.5 / 185 |
| apogee | height | 88.4 / 142 | 85.6 / 153 | 86 / 151 |
| apogee | speed | 1.46 / 2.46 | 1.42 / 2.65 | 1.45 / 2.74 |
| a drawn moment | height | 29 / 169 | 20.8 / 220 | 21.1 / 242 |
| a drawn moment | speed | 1.07 / 76.7 | 1.08 / 112 | 1.1 / 127 |

### By logger

The share inside the interval, each set's flights by logger.

#### Tuning

| Moment | State | altos | eggtimer | imu-500hz | perfectflite | rrc3 |
|---|---|---:|---:|---:|---:|---:|
| burnout | height | 91.7% (2 / 0) | 100% (0 / 0) | 100% (0 / 0) | 96.8% (1 / 0) | 96.7% (1 / 0) |
| burnout | speed | 95.8% (0 / 1) | 100% (0 / 0) | 100% (0 / 0) | 96.8% (0 / 1) | 96.7% (0 / 1) |
| top speed | height | 91.7% (2 / 0) | 100% (0 / 0) | 100% (0 / 0) | 96.8% (1 / 0) | 96.7% (1 / 0) |
| top speed | speed | 100% (0 / 0) | 100% (0 / 0) | 94.7% (2 / 0) | 96.8% (1 / 0) | 100% (0 / 0) |
| apogee | height | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| apogee | speed | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | height | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | speed | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 96.8% (0 / 1) | 96.7% (1 / 0) |

#### A

| Moment | State | altos | eggtimer | imu-500hz | perfectflite | rrc3 |
|---|---|---:|---:|---:|---:|---:|
| burnout | height | 97.2% (4 / 0) | 96.7% (3 / 0) | 100% (0 / 0) | 97.2% (4 / 0) | 96.4% (5 / 0) |
| burnout | speed | 100% (0 / 0) | 97.8% (0 / 2) | 97.7% (4 / 0) | 99.3% (0 / 1) | 98.6% (1 / 1) |
| top speed | height | 97.9% (3 / 0) | 96.7% (3 / 0) | 100% (0 / 0) | 97.2% (4 / 0) | 96.4% (5 / 0) |
| top speed | speed | 98.6% (2 / 0) | 98.9% (1 / 0) | 95.3% (8 / 0) | 98.6% (1 / 1) | 99.3% (1 / 0) |
| apogee | height | 94.3% (8 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| apogee | speed | 98.6% (2 / 0) | 100% (0 / 0) | 98.2% (0 / 3) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | height | 94.3% (8 / 0) | 97.8% (2 / 0) | 98.8% (1 / 1) | 100% (0 / 0) | 99.3% (1 / 0) |
| a drawn moment | speed | 96.5% (1 / 4) | 100% (0 / 0) | 97.7% (2 / 2) | 98.6% (1 / 1) | 98.6% (0 / 2) |

#### B

| Moment | State | altos | eggtimer | imu-500hz | perfectflite | rrc3 |
|---|---|---:|---:|---:|---:|---:|
| burnout | height | 94% (9 / 0) | 94.5% (6 / 0) | 99.5% (1 / 0) | 97% (4 / 0) | 94.9% (9 / 0) |
| burnout | speed | 99.3% (0 / 1) | 96.4% (0 / 4) | 96.7% (6 / 0) | 97.7% (0 / 3) | 98.9% (0 / 2) |
| top speed | height | 95.4% (7 / 0) | 94.5% (6 / 0) | 99.5% (1 / 0) | 97% (4 / 0) | 96% (7 / 0) |
| top speed | speed | 98% (3 / 0) | 98.2% (2 / 0) | 91.8% (15 / 0) | 94.7% (5 / 2) | 97.2% (4 / 1) |
| apogee | height | 92.1% (11 / 1) | 100% (0 / 0) | 100% (0 / 0) | 99.2% (0 / 1) | 100% (0 / 0) |
| apogee | speed | 100% (0 / 0) | 100% (0 / 0) | 98.4% (0 / 3) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | height | 94% (9 / 0) | 100% (0 / 0) | 99.5% (0 / 1) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | speed | 97.4% (0 / 4) | 99.1% (0 / 1) | 97.3% (5 / 0) | 95.5% (3 / 3) | 98.3% (1 / 2) |

### Trusting the GNSS receiver from liftoff

The same flights, each log with a GNSS track smoothed again with its receiver trusted from liftoff rather than once its speed agrees with the smoother's. A receiver lags a climb, so this must fail. On some flights the receiver and the barometer then disagree past their gates, both are taken back, and the estimate runs away: a track whose speed passes 11,186 m/s, Earth's escape speed, is withheld as diverged and leaves the cells, which then count fewer flights than the check's.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| Flights smoothed again | | 24 | 141 | 151 |
| Of them, withheld as diverged | | 1 | 6 | 2 |
| burnout | height | 96.5% (3 / 2) | 94.5% (21 / 16) | 94% (27 / 18) |
| burnout | speed | 92.9% (7 / 3) | 94.2% (35 / 4) | 93.1% (42 / 10) |
| top speed | height | 95% (3 / 4) | 94.2% (19 / 20) | 94.5% (24 / 17) |
| top speed | speed | 92.9% (10 / 0) | 91.1% (49 / 11) | 90% (63 / 12) **fails** |
| apogee | height | 89.4% (15 / 0) | 87% (88 / 0) **fails** | 89.1% (80 / 2) **fails** |
| apogee | speed | 100% (0 / 0) | 98.1% (10 / 3) | 99.1% (3 / 4) |
| a drawn moment | height | 90.1% (14 / 0) | 88% (79 / 2) **fails** | 91.3% (60 / 5) **fails** |
| a drawn moment | speed | 95.7% (2 / 4) | 94.8% (9 / 26) | 95.6% (13 / 20) |

### Logs written from launch

The same flights, each log cut at the truth's liftoff, every sensor, as a logger that writes only from launch would have written it on the same zero. Each is smoothed on an assumed pad, and held as the check above is: it fails on a cell that fails, overall or for a logger, or a log withheld with a barometer. Its standard errors and sums of samples are held to two figures, the whole logs' to three, since CI's Linux runners read them in another third figure's bin, for a cause not yet traced (ADR-308): a drift shows here only past a second figure's edge.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| Flights smoothed | | 142 | 683 | 751 |
| Accelerometers set aside | | 62 | 312 | 331 |
| Apogees past the reading's bound | | 0 | 0 | 0 |
| burnout | height | 95.1% (7 / 0) | 97.1% (20 / 0) | 95.6% (33 / 0) |
| burnout | speed | 97.9% (0 / 3) | 99% (1 / 6) | 98.5% (0 / 11) |
| top speed | height | 95.1% (7 / 0) | 97.2% (19 / 0) | 96.1% (29 / 0) |
| top speed | speed | 98.6% (2 / 0) | 98.7% (7 / 2) | 97.6% (15 / 3) |
| apogee | height | 100% (0 / 0) | 98.8% (8 / 0) | 98.3% (11 / 2) |
| apogee | speed | 100% (0 / 0) | 99.6% (2 / 1) | 99.9% (1 / 0) |
| a drawn moment | height | 100% (0 / 0) | 98.2% (12 / 0) | 98.8% (9 / 0) |
| a drawn moment | speed | 98.6% (1 / 1) | 98% (4 / 10) | 97.1% (10 / 12) |

### Health

The smoothed flights' health cards, summed.

| | Tuning | A | B |
|---|---:|---:|---:|
| GNSS: logs | 24 | 141 | 151 |
| GNSS: samples rejected / logged / not weighed | 0 / 25600 / 4980 | 6 / 125000 / 25700 | 7 / 135000 / 24400 |
| GNSS: logs with a rejection | 0 | 3 | 4 |
| GNSS: resets | 0 | 0 | 0 |
| accelerometer: logs | 38 | 171 | 182 |
| accelerometer: samples rejected / logged / not weighed | 0 / 4250000 / 3800000 | 0 / 17600000 / 15500000 | 0 / 17500000 / 15300000 |
| accelerometer: logs with a rejection | 0 | 0 | 0 |
| accelerometer: resets | 0 | 0 | 0 |
| barometer: logs | 142 | 683 | 751 |
| barometer: samples rejected / logged / not weighed | 408 / 819000 / 208 | 1320 / 3360000 / 1020 | 1470 / 3670000 / 1140 |
| barometer: logs with a rejection | 53 | 253 | 275 |
| barometer: resets | 4 | 12 | 13 |
| GNSS receivers trusted | 22 | 127 | 138 |
| Transonic spans de-weighted | 87 | 391 | 446 |
| Charge spans de-weighted | 142 | 683 | 751 |
| Steps the pass back kept forward | 0 | 0 | 0 |

### A health card for each logger

Each logger's first smoothed flight in the tuning set; times are on the log's clock.

**perfectflite**, flight 16:

```text
pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
barometer: 10569 samples, 10567 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.712; largest test ratio 0.651 at 266 s, Mach 0.02
barometer de-weighted: transonic 7.40–14.2 s, charge 31.6–32.5 s
pass back: every step smoothed
```

**rrc3**, flight 21:

```text
pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
barometer: 5472 samples, 5470 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.686; largest test ratio 0.494 at 14.2 s, Mach 0.49
barometer de-weighted: charge 27.9–29.9 s
pass back: every step smoothed
```

**eggtimer**, flight 9:

```text
pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
barometer: 750 samples, 748 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.639; largest test ratio 0.424 at 25.1 s, Mach 0.07
barometer de-weighted: charge 26.6–27.9 s
pass back: every step smoothed
```

**altos**, flight 1:

```text
pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
accelerometer set aside: too little of the pad to take its level from
barometer: 5067 samples, 5065 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.705; largest test ratio 0.417 at 27.6 s, Mach 0.20
GNSS: 2744 samples, 2378 fused, 0 rejected, 366 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.0902; largest test ratio 0.0677 at 216 s, Mach 0.02
barometer de-weighted: transonic 12.7–13.3 s, charge 33.6–35.9 s
GNSS trusted from 56.1 s
pass back: every step smoothed
```

**imu-500hz**, flight 0:

```text
barometer: 3220 samples, 3220 fused, 0 rejected, 0 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.569; largest test ratio 0.744 at 13.5 s, Mach 0.54
accelerometer: 32202 samples, 12994 fused, 0 rejected, 19208 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.00320; largest test ratio 0.0360 at 6.57 s, Mach 0.00
barometer de-weighted: transonic 8.70–13.5 s, charge 29.6–32.0 s
barometer less accelerometer at apogee: 91.5 m
pass back: every step smoothed
```

## The readings' 90% intervals

Each flight's own log read by `hpr_flightdata::readings`, and each reading that states a 90% interval compared with the flight's truth (M7.2e1 to M7.2e3, ADR-257 §1–2, ADR-308). An interval runs from the reading less its 95% share of its bound to the reading less its 5% share; the shares are the 5% and 95% points of the readings' errors as shares of their bounds on the calibration set's 2000 flights (362 of them the GNSS-only tracker's, which give no apogee), a seed of their own that the test sets never share. `cargo xtask synthetic` fits them again and fails unless they equal the library's to three significant figures. A reading **holds** when the two-sided 99.9% Clopper–Pearson band on the share of truths below its interval and the band on the share above each hold 5%, and the band on the share inside holds 90%; and every probe must fail that test. The command also fails if a reading is withheld from a log with a barometer, or read with no interval, on any of the three sets: either would leave the counts with its misses. Excused are the readings left out by their own rules, counted in the next table. A set that compares under 400 of a reading is too small for every probe to fail, so there the two sets are judged together ([the probes](#the-probes)). The top acceleration's interval is fitted, and its row, errors, design and day's-air counts below are taken, on the AltOS logs alone: the 500 Hz IMU's part reads closer, so there the interval holds more than it states. Only the counts by logger show that part's, and the command fails if more of them miss than the interval states (#1070, ADR-483).

### What the readings withhold by rule

From a log with a barometer. `transonic`: the top speed at or above 227.7 m/s, where the barometer's port may read the transonic flow over the nose, and a burnout taken from it. The rule looks at the reading, not the truth, so the test holds the top speeds a user is given. `no_accelerometer`: a top acceleration on a log without one. `short_pad`: a liftoff, and the flight time from it, where the file keeps under three rows of the pad, or its logger starts every file in the climb, as an RRC3 does; and an RRC3's top speed and burnout where its file, which starts in the climb, may start past the fastest of it. `sampled_too_slowly`: a canopy's rate and the main's opening where the logger writes under the 4 samples a second a one-second fit takes. `track_gap`: the same three from such a logger, where the reader names a gap or a stopped sensor in its last seconds first; it gives them on no flight. `starts_in_the_thrust`: a top acceleration read as a floor with no lower end, as the file keeps under one row of the pad and the top may lie before it. `gravity_unstated`: such a file's top acceleration where its samples say otherwise than its family of whether gravity is in them, with no pad to settle it. All but `transonic` and an RRC3's top speed are told by the file and its logger; those two by the speeds the reading fits. A reading that lost more of these than it should would show only as a larger count here.

| Set | Logger | Reading | Reason | Left out | Flights |
|---|---|---|---|---:|---:|
| Calibration | perfectflite | liftoff | `short_pad` | 64 | 333 |
| Calibration | perfectflite | top speed | `transonic` | 201 | 333 |
| Calibration | perfectflite | flight time | `short_pad` | 64 | 333 |
| Calibration | perfectflite | top acceleration | `no_accelerometer` | 333 | 333 |
| Calibration | perfectflite | burnout | `transonic` | 201 | 333 |
| Calibration | rrc3 | liftoff | `short_pad` | 344 | 344 |
| Calibration | rrc3 | top speed | `transonic` | 222 | 344 |
| Calibration | rrc3 | flight time | `short_pad` | 344 | 344 |
| Calibration | rrc3 | top acceleration | `no_accelerometer` | 344 | 344 |
| Calibration | rrc3 | burnout | `transonic` | 222 | 344 |
| Calibration | eggtimer | liftoff | `short_pad` | 178 | 320 |
| Calibration | eggtimer | top speed | `transonic` | 198 | 320 |
| Calibration | eggtimer | flight time | `short_pad` | 178 | 320 |
| Calibration | eggtimer | top acceleration | `no_accelerometer` | 320 | 320 |
| Calibration | eggtimer | burnout | `transonic` | 198 | 320 |
| Calibration | eggtimer | drogue rate | `sampled_too_slowly` | 319 | 320 |
| Calibration | eggtimer | drogue rate | `track_gap` | 1 | 320 |
| Calibration | eggtimer | main opening | `sampled_too_slowly` | 319 | 320 |
| Calibration | eggtimer | main opening | `track_gap` | 1 | 320 |
| Calibration | eggtimer | main rate | `sampled_too_slowly` | 319 | 320 |
| Calibration | eggtimer | main rate | `track_gap` | 1 | 320 |
| Calibration | altos | liftoff | `short_pad` | 88 | 346 |
| Calibration | altos | top speed | `transonic` | 230 | 346 |
| Calibration | altos | flight time | `short_pad` | 88 | 346 |
| Calibration | altos | top acceleration | `gravity_unstated` | 1 | 346 |
| Calibration | altos | top acceleration | `starts_in_the_thrust` | 196 | 346 |
| Calibration | altos | burnout | `transonic` | 5 | 346 |
| Calibration | imu-500hz | top speed | `transonic` | 193 | 295 |
| A | perfectflite | liftoff | `short_pad` | 19 | 144 |
| A | perfectflite | top speed | `transonic` | 93 | 144 |
| A | perfectflite | flight time | `short_pad` | 19 | 144 |
| A | perfectflite | top acceleration | `no_accelerometer` | 144 | 144 |
| A | perfectflite | burnout | `transonic` | 93 | 144 |
| A | rrc3 | liftoff | `short_pad` | 139 | 139 |
| A | rrc3 | top speed | `transonic` | 90 | 139 |
| A | rrc3 | flight time | `short_pad` | 139 | 139 |
| A | rrc3 | top acceleration | `no_accelerometer` | 139 | 139 |
| A | rrc3 | burnout | `transonic` | 90 | 139 |
| A | eggtimer | liftoff | `short_pad` | 118 | 181 |
| A | eggtimer | top speed | `transonic` | 110 | 181 |
| A | eggtimer | flight time | `short_pad` | 118 | 181 |
| A | eggtimer | top acceleration | `no_accelerometer` | 181 | 181 |
| A | eggtimer | burnout | `transonic` | 110 | 181 |
| A | eggtimer | drogue rate | `sampled_too_slowly` | 181 | 181 |
| A | eggtimer | main opening | `sampled_too_slowly` | 181 | 181 |
| A | eggtimer | main rate | `sampled_too_slowly` | 181 | 181 |
| A | altos | liftoff | `short_pad` | 52 | 185 |
| A | altos | top speed | `transonic` | 117 | 185 |
| A | altos | flight time | `short_pad` | 52 | 185 |
| A | altos | top acceleration | `starts_in_the_thrust` | 97 | 185 |
| A | altos | burnout | `transonic` | 2 | 185 |
| A | imu-500hz | top speed | `transonic` | 117 | 171 |
| B | perfectflite | liftoff | `short_pad` | 18 | 132 |
| B | perfectflite | top speed | `transonic` | 90 | 132 |
| B | perfectflite | flight time | `short_pad` | 18 | 132 |
| B | perfectflite | top acceleration | `no_accelerometer` | 132 | 132 |
| B | perfectflite | burnout | `transonic` | 90 | 132 |
| B | rrc3 | liftoff | `short_pad` | 176 | 176 |
| B | rrc3 | top speed | `short_pad` | 1 | 176 |
| B | rrc3 | top speed | `transonic` | 111 | 176 |
| B | rrc3 | flight time | `short_pad` | 176 | 176 |
| B | rrc3 | top acceleration | `no_accelerometer` | 176 | 176 |
| B | rrc3 | burnout | `short_pad` | 1 | 176 |
| B | rrc3 | burnout | `transonic` | 111 | 176 |
| B | eggtimer | liftoff | `short_pad` | 86 | 169 |
| B | eggtimer | top speed | `transonic` | 99 | 169 |
| B | eggtimer | flight time | `short_pad` | 86 | 169 |
| B | eggtimer | top acceleration | `no_accelerometer` | 169 | 169 |
| B | eggtimer | burnout | `transonic` | 99 | 169 |
| B | eggtimer | drogue rate | `sampled_too_slowly` | 169 | 169 |
| B | eggtimer | main opening | `sampled_too_slowly` | 169 | 169 |
| B | eggtimer | main rate | `sampled_too_slowly` | 169 | 169 |
| B | altos | liftoff | `short_pad` | 45 | 186 |
| B | altos | top speed | `transonic` | 127 | 186 |
| B | altos | flight time | `short_pad` | 45 | 186 |
| B | altos | top acceleration | `starts_in_the_thrust` | 95 | 186 |
| B | altos | burnout | `transonic` | 4 | 186 |
| B | imu-500hz | top speed | `transonic` | 126 | 182 |

### The shares

| Reading | Readings fitted | 5% share | 95% share |
|---|---:|---:|---:|
| liftoff | 964 | 0.203 | 0.481 |
| apogee height | 1638 | -0.626 | 0.618 |
| apogee time | 1638 | -0.39 | 0.218 |
| top speed | 594 | -0.218 | 0.271 |
| landing | 1638 | -0.302 | 0.178 |
| flight time | 964 | -0.366 | -0.0614 |
| descent rate | 1638 | -0.468 | 0.474 |
| top acceleration | 148 | -0.523 | 0.555 |
| burnout | 565 | -0.292 | -0.0226 |
| drogue rate | 636 | -0.615 | 0.592 |
| main opening | 636 | 0.126 | 0.529 |
| main rate | 1318 | -0.582 | 0.575 |

### The floors' shares

A floor's truth may lie any amount above it, so it states a lower end only: the reading less its 95% share of its bound. Its standard error is the 95% share less the median, times the bound, over 1.645. No flight's own accelerometer clips, so the top acceleration's floors come from each flight's log with its accelerometer clipping at 8 g and its top scaled to anywhere the reader can call it clipped and the part may not have clipped: from (1 − 0.3/8)/(1 + s) to 1/(1 − s) of that clip, s the part's scale error, ±3% on the 500 Hz IMU and ±10% on the AltOS part.

| Reading | Floors fitted | 95% share | Median share |
|---|---:|---:|---:|
| top acceleration | 350 | 0.25 | -0.129 |
| burnout | 447 | -0.0411 | -0.196 |

### The test

The truths below, inside and above each interval, then the shares, each set's flights flown. Floors are tested below; withheld readings, and a drogue or a main's opening on a flight with one canopy, aren't compared.

| Set | Reading | Compared | Below / inside / above | Below | Above | Floors | Withheld | Result |
|---|---|---:|---:|---:|---:|---:|---:|---|
| A | liftoff | 492 | 17 / 447 / 28 | 3.46% | 5.69% | 0 | 508 | holds |
| A | apogee height | 820 | 53 / 724 / 43 | 6.46% | 5.24% | 0 | 180 | holds |
| A | apogee time | 820 | 35 / 745 / 40 | 4.27% | 4.88% | 0 | 180 | holds |
| A | top speed | 293 | 11 / 263 / 19 | 3.75% | 6.48% | 0 | 707 | holds |
| A | landing | 820 | 39 / 745 / 36 | 4.76% | 4.39% | 0 | 180 | holds |
| A | flight time | 492 | 21 / 451 / 20 | 4.27% | 4.07% | 0 | 508 | holds |
| A | descent rate | 820 | 45 / 735 / 40 | 5.49% | 4.88% | 0 | 180 | holds |
| A | top acceleration | 88 | 5 / 81 / 2 | 5.68% | 2.27% | 181 | 644 | holds |
| A | burnout | 308 | 11 / 288 / 9 | 3.57% | 2.92% | 217 | 475 | holds |
| A | drogue rate | 334 | 28 / 295 / 11 | 8.38% | 3.29% | 0 | 361 | holds |
| A | main opening | 334 | 24 / 292 / 18 | 7.19% | 5.39% | 0 | 361 | holds |
| A | main rate | 639 | 38 / 574 / 27 | 5.95% | 4.23% | 0 | 361 | holds |
| B | liftoff | 520 | 27 / 467 / 26 | 5.19% | 5% | 0 | 480 | holds |
| B | apogee height | 845 | 42 / 761 / 42 | 4.97% | 4.97% | 0 | 155 | holds |
| B | apogee time | 845 | 45 / 763 / 37 | 5.33% | 4.38% | 0 | 155 | holds |
| B | top speed | 291 | 10 / 269 / 12 | 3.44% | 4.12% | 0 | 709 | holds |
| B | landing | 845 | 38 / 766 / 41 | 4.5% | 4.85% | 0 | 155 | holds |
| B | flight time | 520 | 23 / 469 / 28 | 4.42% | 5.38% | 0 | 480 | holds |
| B | descent rate | 845 | 39 / 762 / 44 | 4.62% | 5.21% | 0 | 155 | holds |
| B | top acceleration | 90 | 7 / 77 / 6 | 7.78% | 6.67% | 187 | 632 | holds |
| B | burnout | 323 | 22 / 284 / 17 | 6.81% | 5.26% | 217 | 460 | holds |
| B | drogue rate | 352 | 18 / 321 / 13 | 5.11% | 3.69% | 0 | 324 | holds |
| B | main opening | 352 | 12 / 320 / 20 | 3.41% | 5.68% | 0 | 324 | holds |
| B | main rate | 676 | 28 / 621 / 27 | 4.14% | 3.99% | 0 | 324 | holds |

### The floors' test

Each floor's lower end against the flight's truth: the band on the share of truths below it must hold 5%, the coverage test's lower tail. Raised by one standard error and lowered by two, it must fail.

| Set | Reading | Compared | Below | Share | Band | Raised one standard error | Lowered two standard errors | Result |
|---|---|---:|---:|---:|---|---:|---:|---|
| A | top acceleration | 181 | 2 | 1.1% | 0.0177% to 6.48% | 49, fails | 0, fails | holds |
| A | burnout | 217 | 12 | 5.53% | 1.75% to 12.5% | 62, fails | 0, fails | holds |
| B | top acceleration | 187 | 3 | 1.6% | 0.0805% to 7.24% | 43, fails | 0, fails | holds |
| B | burnout | 217 | 6 | 2.76% | 0.45% to 8.52% | 52, fails | 0, fails | holds |

### The top acceleration's lower ends past the clip

The same lower ends on each flight's log with its top as flown, past the clip by as much as its design takes it. How far is the design's, and no log says, so the test above is on the tops near the clip; here the band on the share below must reach down to 5%: they miss no more. Read whole are the tops with no lower end, out of each count: those near the clip, then those as flown.

| Set | Compared | Below | Share | Band | Read whole, near the clip | Read whole, as flown |
|---|---:|---:|---:|---|---:|---:|
| A | 252 | 0 | 0% | 0% to 2.97% | 175 | 104 |
| B | 281 | 0 | 0% | 0% to 2.67% | 182 | 87 |

### The floors by logger and by design

Floors compared, and truths below the lower end, in bold where that group alone would fail the floors' test. The test is on each set as a whole. The AltOS part has no 8 g setting: its log is written clipping there to reach the count, and its family states no range, so the reader tells the clip by its flat top.

| Set | Reading | Group | Compared | Below |
|---|---|---|---:|---:|
| A | top acceleration | altos | 74 | 2 |
| A | top acceleration | imu-500hz | 107 | 0 |
| A | top acceleration | rocketpy-bella-lui | 15 | 0 |
| A | top acceleration | rocketpy-calisto-getting-started-motor-at-minus-1.255 | 18 | 1 |
| A | top acceleration | rocketpy-calisto-tests-motor-at-minus-1.373 | 21 | 0 |
| A | top acceleration | rocketpy-cavour | 18 | 0 |
| A | top acceleration | rocketpy-genesis | 21 | 0 |
| A | top acceleration | rocketpy-juno-iii | 19 | 0 |
| A | top acceleration | rocketpy-lince | 19 | 0 |
| A | top acceleration | rocketpy-ndrt-2020-nose-to-tail | 18 | 0 |
| A | top acceleration | rocketpy-prometheus-2022-generic-motor | 16 | 0 |
| A | top acceleration | rocketpy-valetudo | 16 | 1 |
| A | burnout | altos | 46 | 6 |
| A | burnout | eggtimer | 71 | 1 |
| A | burnout | perfectflite | 51 | 2 |
| A | burnout | rrc3 | 49 | 3 |
| A | burnout | rocketpy-bella-lui | 61 | 9 |
| A | burnout | rocketpy-calisto-getting-started-motor-at-minus-1.255 | 4 | 0 |
| A | burnout | rocketpy-calisto-tests-motor-at-minus-1.373 | 1 | 0 |
| A | burnout | rocketpy-juno-iii | 26 | 0 |
| A | burnout | rocketpy-ndrt-2020-nose-to-tail | 58 | 1 |
| A | burnout | rocketpy-valetudo | 67 | 2 |
| B | top acceleration | altos | 79 | 3 |
| B | top acceleration | imu-500hz | 108 | 0 |
| B | top acceleration | rocketpy-bella-lui | 16 | 0 |
| B | top acceleration | rocketpy-calisto-getting-started-motor-at-minus-1.255 | 24 | 0 |
| B | top acceleration | rocketpy-calisto-tests-motor-at-minus-1.373 | 20 | 0 |
| B | top acceleration | rocketpy-cavour | 27 | 1 |
| B | top acceleration | rocketpy-genesis | 20 | 0 |
| B | top acceleration | rocketpy-juno-iii | 20 | 0 |
| B | top acceleration | rocketpy-lince | 16 | 0 |
| B | top acceleration | rocketpy-ndrt-2020-nose-to-tail | 14 | 1 |
| B | top acceleration | rocketpy-prometheus-2022-generic-motor | 17 | 1 |
| B | top acceleration | rocketpy-valetudo | 13 | 0 |
| B | burnout | altos | 41 | 2 |
| B | burnout | eggtimer | 70 | 2 |
| B | burnout | perfectflite | 42 | 0 |
| B | burnout | rrc3 | 64 | 2 |
| B | burnout | rocketpy-bella-lui | 62 | 6 |
| B | burnout | rocketpy-calisto-getting-started-motor-at-minus-1.255 | 5 | 0 |
| B | burnout | rocketpy-calisto-tests-motor-at-minus-1.373 | 3 | 0 |
| B | burnout | rocketpy-juno-iii | 34 | 0 |
| B | burnout | rocketpy-ndrt-2020-nose-to-tail | 43 | 0 |
| B | burnout | rocketpy-valetudo | 70 | 0 |

### The probes

Each interval narrowed to 0.8 of its width about its middle, widened to 1.25, and shifted down by one stated standard error (its width over 2 × 1.645): below / inside / above. Each must fail the test. A set that compares under 400 of a reading is too small to fail the narrowed one 96 times in 100, so there the two sets are judged together, below.

| Set | Reading | narrowed to 0.8 | widened to 1.25 | shifted down one standard error |
|---|---|---:|---:|---:|
| A | liftoff | 41 / 386 / 65, fails | 7 / 478 / 7, fails | 1 / 306 / 185, fails |
| A | apogee height | 112 / 599 / 109, fails | 0 / 820 / 0, fails | 0 / 542 / 278, fails |
| A | apogee time | 51 / 691 / 78, fails | 5 / 798 / 17, fails | 1 / 600 / 219, fails |
| A | top speed | 21 / 241 / 31, fails | 1 / 285 / 7, fails | 0 / 217 / 76, fails |
| A | landing | 68 / 653 / 99, fails | 21 / 791 / 8, fails | 9 / 415 / 396, fails |
| A | flight time | 32 / 413 / 47, fails | 10 / 477 / 5, fails | 5 / 343 / 144, fails |
| A | descent rate | 90 / 635 / 95, fails | 2 / 814 / 4, fails | 0 / 549 / 271, fails |
| A | top acceleration | 6 / 76 / 6, passes on so few | 0 / 88 / 0, fails | 0 / 58 / 30, fails |
| A | burnout | 67 / 220 / 21, fails | 0 / 306 / 2, fails | 0 / 259 / 49, fails |
| A | drogue rate | 53 / 241 / 40, fails | 0 / 334 / 0, fails | 0 / 223 / 111, fails |
| A | main opening | 67 / 230 / 37, fails | 2 / 328 / 4, fails | 0 / 262 / 72, fails |
| A | main rate | 83 / 485 / 71, fails | 0 / 639 / 0, fails | 0 / 427 / 212, fails |
| B | liftoff | 42 / 418 / 60, fails | 14 / 497 / 9, fails | 4 / 319 / 197, fails |
| B | apogee height | 122 / 603 / 120, fails | 0 / 845 / 0, fails | 0 / 569 / 276, fails |
| B | apogee time | 67 / 699 / 79, fails | 11 / 817 / 17, fails | 0 / 630 / 215, fails |
| B | top speed | 34 / 226 / 31, fails | 1 / 284 / 6, fails | 0 / 208 / 83, fails |
| B | landing | 56 / 687 / 102, fails | 27 / 811 / 7, fails | 10 / 432 / 403, fails |
| B | flight time | 42 / 431 / 47, fails | 11 / 500 / 9, fails | 3 / 374 / 143, fails |
| B | descent rate | 108 / 628 / 109, fails | 0 / 841 / 4, fails | 0 / 575 / 270, fails |
| B | top acceleration | 13 / 62 / 15, fails | 0 / 90 / 0, fails | 0 / 67 / 23, fails |
| B | burnout | 72 / 215 / 36, fails | 0 / 311 / 12, fails | 0 / 259 / 64, fails |
| B | drogue rate | 64 / 238 / 50, fails | 0 / 352 / 0, fails | 0 / 242 / 110, fails |
| B | main opening | 58 / 247 / 47, fails | 6 / 340 / 6, fails | 0 / 274 / 78, fails |
| B | main rate | 104 / 488 / 84, fails | 0 / 676 / 0, fails | 0 / 470 / 206, fails |

The readings a set compares under 400 of, on sets A and B together:

| Reading | narrowed to 0.8 | widened to 1.25 | shifted down one standard error |
|---|---:|---:|---:|
| top speed | 55 / 467 / 62, fails | 2 / 569 / 13, fails | 0 / 425 / 159, fails |
| top acceleration | 19 / 138 / 21, fails | 0 / 178 / 0, fails | 0 / 125 / 53, fails |
| burnout | 139 / 435 / 57, fails | 0 / 617 / 14, fails | 0 / 518 / 113, fails |
| drogue rate | 117 / 479 / 90, fails | 0 / 686 / 0, fails | 0 / 465 / 221, fails |
| main opening | 125 / 477 / 84, fails | 8 / 668 / 10, fails | 0 / 536 / 150, fails |

### Each reading's error side

Each reading's mean error, the reading less the truth, over the readings compared, with the largest error's size and the share of truths above the interval (ADR-257 §2). For the apogee's height, the top speed, the top acceleration, the mean descent rate and each canopy's, a reading too low is the flattering side: a waiver's height, a fin's margin (the top speed is vertical), the load the airframe took, a descent gentler than it was. The share of truths above the interval is that side's test, and the shifted-down probe its mutation probe; the times have none here. The mean is given at the figures of the largest error, the digits every platform shares, and with its sign: +0 is a mean too small for those figures that isn't below zero.

| Set | Reading | Flattering side | Mean error | Largest error | Truths above |
|---|---|---|---:|---:|---:|
| A | liftoff | none | +0.235 s | 0.461 s | 5.69% |
| A | apogee height | low | +1 m | 229 m | 5.24% |
| A | apogee time | none | -0.072 s | 0.586 s | 4.88% |
| A | top speed | low | +1.2 m/s | 20 m/s | 6.48% |
| A | landing | none | -0.29 s | 1.14 s | 4.39% |
| A | flight time | none | -0.55 s | 1.35 s | 4.07% |
| A | descent rate | low | -0.07 m/s | 6.23 m/s | 4.88% |
| A | top acceleration | low | +0.1 m/s² | 13.4 m/s² | 2.27% |
| A | burnout | none | -0.043 s | 0.139 s | 2.92% |
| A | drogue rate | low | +0.02 m/s | 1.5 m/s | 3.29% |
| A | main opening | none | +0.416 s | 0.686 s | 5.39% |
| A | main rate | low | +0.01 m/s | 5.75 m/s | 4.23% |
| B | liftoff | none | +0.238 s | 0.416 s | 5% |
| B | apogee height | low | -0 m | 228 m | 4.97% |
| B | apogee time | none | -0.061 s | 0.574 s | 4.38% |
| B | top speed | low | +1.4 m/s | 22.6 m/s | 4.12% |
| B | landing | none | -0.29 s | 1.13 s | 4.85% |
| B | flight time | none | -0.54 s | 1.36 s | 5.38% |
| B | descent rate | low | -0.05 m/s | 6.34 m/s | 5.21% |
| B | top acceleration | low | +0.5 m/s² | 14.6 m/s² | 6.67% |
| B | burnout | none | -0.044 s | 0.156 s | 5.26% |
| B | drogue rate | low | +0 m/s | 1.48 m/s | 3.69% |
| B | main opening | none | +0.402 s | 0.786 s | 5.68% |
| B | main rate | low | +0.03 m/s | 5.78 m/s | 3.99% |

### By design

Below / inside / above, and in bold where that design's counts alone would fail the test. The test is on each set as a whole, so a reading can hold on the set and miss on a design.

Set A:

| Design | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 2 / 48 / 1 | 2 / 73 / 1 | 2 / 72 / 2 | 2 / 73 / 1 | 3 / 68 / 5 | 3 / 44 / 4 | **0 / 76 / 0** | 0 / 13 / 0 | 0 / 15 / 0 | none | none | 1 / 59 / 0 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 0 / 40 / 1 | 7 / 73 / 2 | 4 / 72 / 6 | 0 / 2 / 3 | **0 / 82 / 0** | 1 / 40 / 0 | 9 / 71 / 2 | 2 / 4 / 0 | 0 / 34 / 0 | 8 / 54 / 1 | 0 / 63 / 0 | 6 / 56 / 1 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 0 / 46 / 4 | 0 / 79 / 3 | 6 / 68 / 8 | 0 / 1 / 1 | **0 / 82 / 0** | 2 / 48 / 0 | 3 / 77 / 2 | 0 / 6 / 1 | 1 / 36 / 0 | 3 / 59 / 3 | 0 / 65 / 0 | 2 / 62 / 1 |
| rocketpy-cavour | **0 / 43 / 11** | 6 / 73 / 6 | 3 / 78 / 4 | none | **33 / 52 / 0** | **10 / 44 / 0** | 1 / 81 / 3 | 1 / 10 / 0 | 0 / 33 / 0 | none | none | 6 / 55 / 6 |
| rocketpy-genesis | 0 / 43 / 8 | 8 / 78 / 3 | 4 / 82 / 3 | none | 0 / 87 / 2 | 0 / 51 / 0 | 9 / 72 / 8 | 1 / 6 / 1 | 0 / 39 / 0 | 8 / 60 / 3 | **0 / 53 / 18** | 8 / 62 / 1 |
| rocketpy-juno-iii | **9 / 38 / 0** | 4 / 65 / 7 | 3 / 71 / 2 | **2 / 26 / 8** | 2 / 73 / 1 | 1 / 39 / 7 | 3 / 64 / 9 | 0 / 12 / 0 | 3 / 22 / 0 | none | none | 3 / 49 / 7 |
| rocketpy-lince | 0 / 39 / 1 | 8 / 58 / 7 | 3 / 66 / 4 | none | 0 / 72 / 1 | 0 / 40 / 0 | **11 / 52 / 10** | 0 / 8 / 0 | 0 / 27 / 6 | none | none | 6 / 42 / 7 |
| rocketpy-ndrt-2020-nose-to-tail | 0 / 47 / 2 | 5 / 82 / 5 | 4 / 85 / 3 | 0 / 91 / 1 | **0 / 70 / 22** | 0 / 48 / 1 | **0 / 92 / 0** | 1 / 5 / 0 | 7 / 27 / 0 | 2 / 64 / 2 | **17 / 51 / 0** | 0 / 68 / 0 |
| rocketpy-prometheus-2022-generic-motor | 0 / 53 / 0 | 9 / 69 / 5 | 4 / 72 / 7 | none | **0 / 83 / 0** | 0 / 53 / 0 | 9 / 68 / 6 | 0 / 12 / 0 | 0 / 40 / 3 | 7 / 58 / 2 | 7 / 60 / 0 | 4 / 61 / 2 |
| rocketpy-valetudo | 6 / 50 / 0 | 4 / 74 / 4 | 2 / 79 / 1 | 7 / 70 / 5 | 1 / 76 / 5 | 4 / 44 / 8 | **0 / 82 / 0** | 0 / 5 / 0 | 0 / 15 / 0 | none | none | 2 / 60 / 2 |

Set B:

| Design | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 4 / 50 / 0 | 4 / 82 / 1 | **0 / 87 / 0** | 0 / 84 / 2 | 1 / 78 / 8 | **3 / 40 / 11** | **0 / 87 / 0** | 0 / 6 / 0 | 0 / 24 / 0 | none | none | 3 / 65 / 2 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 0 / 54 / 2 | 5 / 82 / 4 | 5 / 83 / 3 | 0 / 3 / 3 | 0 / 88 / 3 | 2 / 54 / 0 | 6 / 82 / 3 | 1 / 5 / 2 | 0 / 46 / 0 | 5 / 67 / 2 | 2 / 72 / 0 | 3 / 70 / 1 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 0 / 64 / 3 | 3 / 96 / 3 | 6 / 90 / 6 | 0 / 4 / 1 | **0 / 102 / 0** | 1 / 66 / 0 | 8 / 91 / 3 | 1 / 12 / 0 | 8 / 33 / 0 | 2 / 82 / 3 | 1 / 86 / 0 | 2 / 84 / 1 |
| rocketpy-cavour | **0 / 41 / 10** | 2 / 71 / 5 | 5 / 69 / 4 | none | **34 / 44 / 0** | 6 / 45 / 0 | 1 / 72 / 5 | 1 / 10 / 1 | 0 / 43 / 0 | none | none | 3 / 57 / 5 |
| rocketpy-genesis | 0 / 52 / 5 | 5 / 86 / 1 | 3 / 82 / 7 | none | 0 / 91 / 1 | 4 / 53 / 0 | 5 / 83 / 4 | 3 / 6 / 2 | 0 / 39 / 0 | 5 / 69 / 1 | **0 / 55 / 20** | 4 / 71 / 0 |
| rocketpy-juno-iii | **16 / 43 / 0** | 6 / 71 / 7 | 5 / 77 / 2 | 3 / 35 / 5 | 2 / 78 / 4 | 4 / 46 / 9 | 8 / 66 / 10 | 0 / 13 / 0 | 6 / 18 / 0 | none | none | 5 / 53 / 8 |
| rocketpy-lince | 0 / 35 / 3 | 1 / 69 / 7 | 6 / 65 / 6 | none | **0 / 77 / 0** | 3 / 35 / 0 | 6 / 60 / 11 | 0 / 6 / 1 | **0 / 22 / 10** | none | none | 2 / 55 / 6 |
| rocketpy-ndrt-2020-nose-to-tail | 0 / 38 / 3 | 7 / 56 / 5 | 6 / 60 / 2 | 0 / 68 / 0 | **0 / 51 / 17** | 0 / 40 / 1 | 0 / 68 / 0 | 1 / 3 / 0 | **8 / 17 / 0** | 2 / 48 / 3 | 3 / 50 / 0 | 0 / 53 / 0 |
| rocketpy-prometheus-2022-generic-motor | 0 / 51 / 0 | 4 / 73 / 6 | 5 / 73 / 5 | none | **0 / 83 / 0** | 0 / 51 / 0 | 5 / 70 / 8 | 0 / 11 / 0 | 0 / 29 / 7 | 4 / 55 / 4 | 6 / 57 / 0 | 2 / 59 / 2 |
| rocketpy-valetudo | 7 / 39 / 0 | 5 / 75 / 3 | 4 / 77 / 2 | 7 / 75 / 1 | 1 / 74 / 8 | 0 / 39 / 7 | **0 / 83 / 0** | 0 / 5 / 0 | 0 / 13 / 0 | none | none | 4 / 54 / 2 |

### By logger and by the day's air

Below / inside / above, and in bold where that group's counts alone would fail the test. The test is on each set as a whole, but the top acceleration's on the AltOS logs; these groups show where its misses fall. A barometric height is off by about the day's offset from the standard atmosphere over its temperature, so the misses of the height, the top speed and the rates of descent gather on the coldest and warmest days: a warm day reads low, and its truth lies above the interval.

#### By logger

Set A:

| Logger | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| perfectflite | 0 / 111 / 14 | 11 / 123 / 10 | 13 / 130 / 1 | 1 / 46 / 4 | 9 / 124 / 11 | 2 / 120 / 3 | 8 / 131 / 5 | none | none | 6 / 59 / 1 | 3 / 58 / 5 | 10 / 127 / 7 |
| rrc3 | none | **2 / 136 / 1** | 6 / 133 / 0 | 2 / 43 / 4 | 4 / 135 / 0 | none | 7 / 128 / 4 | none | none | 6 / 72 / 3 | 4 / 77 / 0 | 8 / 127 / 4 |
| eggtimer | 1 / 54 / 8 | 15 / 157 / 9 | **0 / 167 / 14** | 3 / 61 / 7 | **16 / 165 / 0** | **17 / 46 / 0** | 6 / 167 / 8 | none | none | none | none | none |
| altos | 9 / 121 / 3 | 13 / 160 / 12 | **5 / 158 / 22** | 4 / 62 / 2 | 9 / 172 / 4 | 2 / 129 / 2 | 13 / 159 / 13 | 5 / 81 / 2 | 11 / 125 / 1 | 9 / 78 / 2 | 4 / 77 / 8 | 11 / 165 / 9 |
| imu-500hz | 7 / 161 / 3 | 12 / 148 / 11 | 11 / 157 / 3 | 1 / 51 / 2 | **1 / 149 / 21** | **0 / 156 / 15** | 11 / 150 / 10 | **0 / 171 / 0** | **0 / 163 / 8** | 7 / 86 / 5 | 13 / 80 / 5 | 9 / 155 / 7 |

Set B:

| Logger | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| perfectflite | 3 / 103 / 8 | 5 / 121 / 6 | 16 / 114 / 2 | 0 / 40 / 2 | 4 / 122 / 6 | 0 / 112 / 2 | 5 / 122 / 5 | none | none | 4 / 69 / 2 | 1 / 73 / 1 | 4 / 124 / 4 |
| rrc3 | none | **1 / 171 / 4** | 11 / 161 / 4 | 2 / 61 / 1 | **6 / 170 / 0** | none | 4 / 168 / 4 | none | none | 2 / 84 / 4 | 3 / 82 / 5 | 6 / 166 / 4 |
| eggtimer | 1 / 73 / 9 | 13 / 145 / 11 | **0 / 155 / 14** | 2 / 65 / 3 | **14 / 155 / 0** | **20 / 63 / 0** | 7 / 154 / 8 | none | none | none | none | none |
| altos | 17 / 118 / 6 | 11 / 164 / 11 | 4 / 168 / 14 | 3 / 52 / 4 | 12 / 167 / 7 | 3 / 134 / 4 | **10 / 155 / 21** | 7 / 77 / 6 | **22 / 114 / 5** | 5 / 81 / 5 | 6 / 75 / 10 | 7 / 166 / 13 |
| imu-500hz | 6 / 173 / 3 | 12 / 160 / 10 | 14 / 165 / 3 | 3 / 51 / 2 | **2 / 152 / 28** | **0 / 160 / 22** | 13 / 163 / 6 | **0 / 182 / 0** | **0 / 170 / 12** | 7 / 87 / 2 | 2 / 90 / 4 | 11 / 165 / 6 |

#### By the day's air

Set A:

| The day's air | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| colder than −10 K | 1 / 68 / 8 | **53 / 79 / 0** | 3 / 121 / 8 | **9 / 25 / 0** | 7 / 122 / 3 | 4 / 73 / 0 | **45 / 87 / 0** | 1 / 11 / 0 | 0 / 44 / 1 | **28 / 27 / 0** | 1 / 51 / 3 | **38 / 62 / 0** |
| −10 to +10 K | 14 / 295 / 19 | **0 / 551 / 0** | 24 / 500 / 27 | **2 / 198 / 1** | 26 / 502 / 23 | 14 / 299 / 15 | **0 / 551 / 0** | 3 / 55 / 2 | 5 / 193 / 7 | **0 / 225 / 0** | 16 / 195 / 14 | **0 / 430 / 0** |
| warmer than +10 K | 2 / 84 / 1 | **0 / 94 / 43** | 8 / 124 / 5 | **0 / 40 / 18** | 6 / 121 / 10 | 3 / 79 / 5 | **0 / 97 / 40** | 1 / 15 / 0 | 6 / 51 / 1 | **0 / 43 / 11** | 7 / 46 / 1 | **0 / 82 / 27** |

Set B:

| The day's air | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| colder than −10 K | 6 / 89 / 2 | **42 / 121 / 0** | 13 / 142 / 8 | 8 / 45 / 0 | 5 / 149 / 9 | 4 / 86 / 7 | **39 / 124 / 0** | 1 / 12 / 0 | 5 / 52 / 5 | **18 / 55 / 0** | 3 / 65 / 5 | **28 / 108 / 0** |
| −10 to +10 K | 14 / 294 / 18 | **0 / 526 / 0** | 23 / 479 / 24 | **2 / 167 / 0** | 25 / 479 / 22 | 14 / 298 / 14 | **0 / 526 / 0** | 6 / 45 / 4 | 14 / 177 / 10 | **0 / 212 / 0** | 6 / 194 / 12 | **0 / 417 / 0** |
| warmer than +10 K | 7 / 84 / 6 | **0 / 114 / 42** | 9 / 142 / 5 | **0 / 57 / 12** | 8 / 138 / 10 | 5 / 85 / 7 | **0 / 112 / 44** | 0 / 20 / 2 | 3 / 55 / 2 | **0 / 54 / 13** | 3 / 61 / 3 | **0 / 96 / 27** |

### With the day's air given

When the flyer gives the pad's temperature, `hpr_flightdata::readings::known_air` corrects the apogee height, the top speed and the mean descent rate for it: the log's heights above the pad times the pad's temperature over the standard atmosphere's at the pad's pressure altitude, exact for air that keeps the standard's lapse, as the synthetic flights' does (ADR-409). The pad's pressure altitude comes from the log's pressure, or, for a logger that writes heights alone, from the pad's pressure the flyer gives. Each flight's given air is drawn on a stream of its own: the pad's true temperature off by the thermometer's ±2 K, evenly, and, where the log has no pressure, the pad's pressure off by ±1 hPa. The real air doesn't keep the standard's lapse, so the flight's corrected apogee height and descent rate are then moved by the share that leaves on a height at its apogee, drawn for the band of its day's offset at the pad (the pad's true temperature less the standard's at the pad's pressure altitude, as the soundings' bands are taken) from the percentiles of that error on IGRA's soundings at nine US stations, afternoon and late morning equally (`docs/research/known-air-height-error.md`): on cold days it reads low, on warm afternoons high. Its corrected top speed is moved by the share the same soundings leave on a speed at the height the top speed is flown at, drawn at the same probability (`docs/research/known-air-speed-error.md`): at the pad it reads low. Each band of the day's offset has its own shares, fitted on the calibration set's flights of that band as the others are, of the reading's bound scaled as the reading is. Four ends are taken farther out, each a 5% share, past which the truth lies above the interval, the flattering side: the apogee height's and the descent rate's on days colder than −10 K, and the top speed's there and on days from −10 to +10 K. Each is at Wilks's rank for a one-sided 95/95 bound: the 8th lowest of the height's 283 cold shares, and the 1st lowest of the top speed's 81 cold ones and the 13th of its 393 between. The split-conformal rank, which every other end takes of its own band's shares, would be the 14th, the 4th and the 19th (ADR-416, #1786). With 95% confidence over the flights fitted, no more than 5% of truths lie above the interval on synthetic days drawn as that band's are. Sets A and B prompted the rank, so their counts below are not an independent test of it. The flyer's thermometer, with 0.1 K more for the pad's pressure altitude, can put a day within 2.1 K of a band's edge on either side of it. There the library takes the lower of the two bands' 5% shares and the higher of their 95% shares (#1786), so its interval holds what the day's own band's would. A reading **holds** when the test above passes on the set as a whole and on each band of the day's offset at the pad, the bands the tables below count by; its probes must fail on four sets together, but for one (below): A, B and a second seed of each, as many flights of the same model again. Those are the flights two loggers fly (ADR-312), the first logger's log alone, on seeds fixed before any reading was corrected for the day's air. On those two a reading holds when its counts, by the same 99.9% bands, allow an interval that holds at least 90% and tails that miss no more than 5% each: near a band's edge, and at those four ends, it is made wider than 90% on purpose (ADR-409's amendment). The corrected height on set A as a whole is held to the same: its interval holds one truth more than the test above lets one of 90% hold, the safe side, and a gap. Where a count fails the two-sided test, the row reads *allows at least 90%*. Each reading's counts on the four sets together must allow that too. And at each of those four ends the truth may lie above the interval on no more than 1 in 20 of its band's readings on the two second seeds together. A top speed whose correction reaches 227.7 m/s is withheld, as the reading itself would be. Two descent rates are withheld against the rules and let through by name, as each log's barometer drifts until the ground reads above the height a landing is read within: pair-a flight 421 (altos): descent rate withheld (EndsBeforeLanding); pair-b flight 864 (perfectflite): descent rate withheld (EndsBeforeLanding).

| Reading | The day's air | Readings fitted | 5% share | 95% share |
|---|---|---:|---:|---:|
| apogee height | colder than −10 K | 283 | -0.942 | 0.0885 |
| apogee height | −10 to +10 K | 1095 | -0.373 | 0.232 |
| apogee height | warmer than +10 K | 260 | -0.0972 | 0.33 |
| top speed | colder than −10 K | 81 | -0.355 | 0.191 |
| top speed | −10 to +10 K | 393 | -0.0625 | 0.166 |
| top speed | warmer than +10 K | 97 | -0.0513 | 0.194 |
| descent rate | colder than −10 K | 283 | -0.736 | 0.0765 |
| descent rate | −10 to +10 K | 1095 | -0.303 | 0.181 |
| descent rate | warmer than +10 K | 260 | -0.0746 | 0.263 |

Below / inside / above, and in bold where the counts fail the test.

| Set | Reading | Compared | Below / inside / above | colder than −10 K | −10 to +10 K | warmer than +10 K | Withheld | Result |
|---|---|---:|---:|---:|---:|---:|---:|---|
| A | apogee height | 820 | **26 / 766 / 28** | 1 / 125 / 6 | 17 / 517 / 20 | 8 / 124 / 2 | 180 | allows at least 90% |
| A | top speed | 277 | 8 / 263 / 6 | 0 / 34 / 0 | 8 / 183 / 6 | 0 / 46 / 0 | 723 | holds |
| A | descent rate | 820 | 27 / 764 / 29 | 0 / 127 / 5 | 18 / 515 / 21 | 9 / 122 / 3 | 180 | holds |
| B | apogee height | 845 | 27 / 784 / 34 | 3 / 152 / 5 | 17 / 493 / 25 | 7 / 139 / 4 | 155 | holds |
| B | top speed | 276 | 7 / 263 / 6 | 0 / 51 / 0 | 5 / 157 / 6 | 2 / 55 / 0 | 724 | holds |
| B | descent rate | 845 | 35 / 777 / 33 | 1 / 151 / 8 | 28 / 486 / 21 | 6 / 140 / 4 | 155 | holds |
| Two loggers, A | apogee height | 838 | 23 / 779 / 36 | **0 / 155 / 3** | 22 / 501 / 31 | 1 / 123 / 2 | 162 | allows at least 90% |
| Two loggers, A | top speed | 288 | 15 / 263 / 10 | 1 / 55 / 0 | 13 / 162 / 10 | 1 / 46 / 0 | 712 | holds |
| Two loggers, A | descent rate | 837 | 29 / 777 / 31 | 1 / 153 / 4 | 25 / 504 / 25 | 3 / 120 / 2 | 163 | holds |
| Two loggers, B | apogee height | 814 | **25 / 760 / 29** | 1 / 129 / 2 | 19 / 509 / 21 | 5 / 122 / 6 | 186 | allows at least 90% |
| Two loggers, B | top speed | 271 | 8 / 252 / 11 | 0 / 31 / 0 | 6 / 174 / 7 | 2 / 47 / 4 | 729 | holds |
| Two loggers, B | descent rate | 813 | **24 / 759 / 30** | 2 / 128 / 2 | 17 / 509 / 22 | 5 / 122 / 6 | 187 | allows at least 90% |

Truths above the interval on sets A and B together, of the readings compared, by the day's air: the flattering side, where the corrected reading is low. None may pass 1 in 20 (ADR-416).

| Reading | colder than −10 K | −10 to +10 K | warmer than +10 K |
|---|---:|---:|---:|
| apogee height | 11 of 292, 3.77% | 45 of 1089, 4.13% | 6 of 284, 2.11% |
| top speed | 0 of 85, 0% | 12 of 365, 3.29% | 0 of 103, 0% |
| descent rate | 13 of 292, 4.45% | 42 of 1089, 3.86% | 7 of 284, 2.46% |

The probes on the four sets together, their counts summed: a set's top speeds number under 300, too few for the test to tell an interval narrowed to 0.8 from its own. ADR-409 takes ADR-257's remedy for a coverage test a correct implementation fails, the flights doubled on seeds fixed the same way, to these probes. Each must fail the test, but for one. The top speed's interval narrowed to 0.8 still passes, a gap: on cold days its upper limit is the lowest of the band's few shares, so far out that 0.8 of the intervals still holds nearly 90% of the truths over all days. The interval itself errs on the safe side; what isn't shown is that the test would see one 20% too narrow (ADR-409's amendment). Below / inside / above.

| Reading | narrowed to 0.8 | widened to 1.25 | shifted down one standard error |
|---|---:|---:|---:|
| apogee height | 323 / 2764 / 230, fails | 12 / 3259 / 46, fails | 0 / 2694 / 623, fails |
| top speed | 75 / 983 / 54, **passes** | 12 / 1083 / 17, fails | 2 / 901 / 209, fails |
| descent rate | 362 / 2732 / 221, fails | 21 / 3243 / 51, fails | 0 / 2730 / 585, fails |
