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
| Apogee above the pad, m | 472 / 2850 / 4420 | 411 / 2800 / 4740 | 440 / 2800 / 4810 |
| Top Mach number | 0.28 / 0.752 / 1.12 | 0.269 / 0.738 / 1.18 | 0.27 / 0.747 / 1.15 |
| Top vertical speed, m/s | 90.3 / 246 / 367 | 82.9 / 244 / 375 | 84.6 / 246 / 375 |
| Liftoff to landing, s | 36.2 / 170 / 611 | 32.1 / 161 / 620 | 33.3 / 171 / 606 |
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
| imu-500hz | 38, 0.415 | 38, 0.677 | 38, 0.267 | 14, 0.263 | 38, 0.382 | 38, 0.36 | 38, 0.549 |
| 500 Hz, altitude, no step | 171, 0.493 | 171, 0.705 | 171, 0.387 | 54, 0.296 | 170, 0.402 | 170, 0.43 | 170, 0.578 |
| 500 Hz, altitude in 0.3048 m steps | 171, 0.476 | 171, 0.703 | 171, 0.486 | 54, 0.296 | 171, 0.404 | 171, 0.426 | 171, 0.576 |
| 500 Hz, altitude in 10 m steps | 171, 0.526 | 171, 0.645 | 171, 0.127 | 54, 0.372 | 171, 0.431 | 171, 0.458 | 171, 0.467 |
| 500 Hz, pressure alone in 1 Pa steps | 171, 0.487 | 171, 0.704 | 171, 0.393 | 54, 0.296 | 171, 0.409 | 171, 0.436 | 171, 0.587 |
| 500 Hz, pressure alone in 10 Pa steps | 171, 0.469 | 171, 0.7 | 171, 0.618 | 54, 0.297 | 171, 0.476 | 171, 0.46 | 171, 0.568 |
| 500 Hz, pressure alone in 100 Pa steps | 171, 0.442 | 171, 0.648 | 171, 0.283 | 54, 0.327 | 171, 0.549 | 171, 0.462 | 171, 0.472 |
| 100 Hz, altitude, no step | 171, 0.492 | 171, 0.704 | 171, 0.44 | 54, 0.326 | 171, 0.451 | 171, 0.399 | 171, 0.582 |
| 100 Hz, altitude in 0.3048 m steps | 171, 0.473 | 171, 0.703 | 171, 0.567 | 54, 0.334 | 171, 0.43 | 171, 0.388 | 171, 0.574 |
| 100 Hz, altitude in 10 m steps | 171, 0.519 | 171, 0.645 | 171, 0.317 | 54, 0.353 | 171, 0.433 | 171, 0.459 | 171, 0.462 |
| 100 Hz, pressure alone in 1 Pa steps | 171, 0.484 | 171, 0.704 | 171, 0.421 | 54, 0.327 | 171, 0.444 | 171, 0.391 | 171, 0.578 |
| 100 Hz, pressure alone in 10 Pa steps | 171, 0.487 | 171, 0.7 | 171, 0.419 | 54, 0.335 | 171, 0.407 | 171, 0.412 | 171, 0.578 |
| 100 Hz, pressure alone in 100 Pa steps | 171, 0.427 | 171, 0.648 | 171, 0.588 | 53, 0.378 | 171, 0.538 | 171, 0.488 | 171, 0.47 |
| 20 Hz, altitude, no step | 171, 0.463 | 171, 0.71 | 171, 0.335 | 54, 0.353 | 170, 0.386 | 170, 0.354 | 170, 0.576 |
| 20 Hz, altitude in 0.3048 m steps | 171, 0.435 | 171, 0.708 | 171, 0.32 | 54, 0.354 | 171, 0.371 | 171, 0.344 | 171, 0.57 |
| 20 Hz, altitude in 10 m steps | 171, 0.494 | 171, 0.67 | 171, 0.482 | 52, 0.496 | 171, 0.425 | 171, 0.421 | 171, 0.466 |
| 20 Hz, pressure alone in 1 Pa steps | 171, 0.454 | 171, 0.71 | 171, 0.329 | 54, 0.355 | 171, 0.372 | 171, 0.348 | 171, 0.574 |
| 20 Hz, pressure alone in 10 Pa steps | 171, 0.411 | 171, 0.702 | 171, 0.653 | 54, 0.328 | 171, 0.406 | 171, 0.377 | 171, 0.57 |
| 20 Hz, pressure alone in 100 Pa steps | 171, 0.42 | 171, 0.648 | 171, 0.562 | 53, 0.547 | 171, 0.496 | 171, 0.442 | 171, 0.47 |
| 5 Hz, altitude, no step | 171, 0.327 | 171, 0.708 | 171, 0.538 | 0 | 170, 0.408 | 170, 0.295 | 170, 0.573 |
| 5 Hz, altitude in 0.3048 m steps | 171, 0.312 | 171, 0.706 | 171, 0.518 | 0 | 170, 0.405 | 170, 0.281 | 170, 0.567 |
| 5 Hz, altitude in 10 m steps | 171, 0.439 | 171, 0.669 | 171, 0.187 | 0 | 171, 0.408 | 171, 0.372 | 171, 0.46 |
| 5 Hz, pressure alone in 1 Pa steps | 171, 0.322 | 171, 0.707 | 171, 0.53 | 0 | 170, 0.407 | 170, 0.292 | 170, 0.571 |
| 5 Hz, pressure alone in 10 Pa steps | 171, 0.322 | 171, 0.7 | 171, 0.689 | 0 | 171, 0.399 | 171, 0.28 | 171, 0.558 |
| 5 Hz, pressure alone in 100 Pa steps | 171, 0.371 | 171, 0.646 | 171, 0.216 | 0 | 171, 0.5 | 171, 0.417 | 171, 0.487 |
| 1 Hz, altitude, no step | 158, 0.298 | 171, 0.694 | 171, 0.366 | 0 | 171, 0.441 | 158, 0.257 | 171, 0.512 |
| 1 Hz, altitude in 0.3048 m steps | 159, 0.284 | 171, 0.692 | 171, 0.358 | 0 | 171, 0.44 | 159, 0.252 | 171, 0.512 |
| 1 Hz, altitude in 10 m steps | 168, 0.195 | 171, 0.619 | 171, 0.248 | 0 | 171, 0.415 | 168, 0.295 | 171, 0.443 |
| 1 Hz, pressure alone in 1 Pa steps | 133, 0.288 | 133, 0.693 | 133, 0.362 | 0 | 133, 0.428 | 133, 0.256 | 133, 0.51 |
| 1 Hz, pressure alone in 10 Pa steps | 135, 0.274 | 135, 0.676 | 135, 0.334 | 0 | 135, 0.42 | 135, 0.242 | 135, 0.491 |
| 1 Hz, pressure alone in 100 Pa steps | 139, 0.198 | 139, 0.609 | 139, 0.232 | 0 | 139, 0.394 | 139, 0.288 | 139, 0.45 |
| 0.5 Hz, altitude, no step | 88, 0.356 | 171, 0.607 | 171, 0.422 | 0 | 152, 0.349 | 79, 0.249 | 152, 0.392 |
| 0.5 Hz, altitude in 0.3048 m steps | 88, 0.316 | 171, 0.605 | 171, 0.415 | 0 | 153, 0.349 | 79, 0.244 | 153, 0.39 |
| 0.5 Hz, altitude in 10 m steps | 94, 0.249 | 170, 0.566 | 170, 0.312 | 0 | 168, 0.326 | 93, 0.197 | 168, 0.334 |
| 0.5 Hz, pressure alone in 1 Pa steps | 55, 0.307 | 55, 0.607 | 55, 0.421 | 0 | 50, 0.349 | 50, 0.248 | 50, 0.38 |
| 0.5 Hz, pressure alone in 10 Pa steps | 56, 0.308 | 56, 0.598 | 56, 0.385 | 0 | 52, 0.348 | 52, 0.235 | 52, 0.37 |
| 0.5 Hz, pressure alone in 100 Pa steps | 59, 0.201 | 59, 0.531 | 59, 0.238 | 0 | 58, 0.327 | 58, 0.168 | 58, 0.279 |
| its accelerometer at 500 Hz | 71, 0.472 | 71, 0.681 | 71, 0.571 | 23, 0.327 | 71, 0.538 | 71, 0.36 | 71, 0.577 |
| its accelerometer at 100 Hz | 71, 0.472 | 71, 0.681 | 71, 0.571 | 23, 0.327 | 71, 0.538 | 71, 0.36 | 71, 0.577 |
| its accelerometer at 20 Hz | 71, 0.472 | 71, 0.681 | 71, 0.571 | 23, 0.327 | 71, 0.538 | 71, 0.36 | 71, 0.577 |
| its accelerometer set to ±8 g | 38, 0.415 | 38, 0.677 | 38, 0.267 | 14, 0.263 | 38, 0.382 | 38, 0.36 | 38, 0.549 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | 171, 0.309 | 171, 0.679 | 171, 0.32 | 54, 0.354 | 171, 0.225 | 171, 0.248 | 171, 0.526 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | 49, 0.183 | 171, 0.648 | 171, 0.32 | 54, 0.354 | 171, 0.172 | 49, 0.143 | 171, 0.471 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | 0 | 171, 0.648 | 171, 0.32 | 54, 0.354 | 171, 0.172 | 0 | 171, 0.471 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | 171, 0.274 | 171, 0.667 | 171, 0.653 | 54, 0.328 | 171, 0.194 | 171, 0.227 | 171, 0.51 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | 18, 0.143 | 18, 0.525 | 18, 0.353 | 5, 0.261 | 18, 0.0961 | 18, 0.12 | 18, 0.307 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | 1, 0.142 | 1, 0.462 | 1, 0.109 | 0 | 1, 0.0613 | 1, 0.0955 | 1, 0.234 |
| altos | 33, 0.472 | 33, 0.681 | 33, 0.571 | 9, 0.327 | 33, 0.538 | 33, 0.305 | 33, 0.577 |
| gnss-tracker | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| eggtimer | 39, 0.435 | 39, 0.679 | 39, 0.294 | 14, 0.296 | 39, 0.371 | 39, 0.34 | 39, 0.538 |
| perfectflite | 31, 0.412 | 31, 0.708 | 31, 0.298 | 10, 0.314 | 31, 0.351 | 31, 0.326 | 31, 0.57 |
| rrc3 | 30, 0.358 | 30, 0.625 | 30, 0.416 | 7, 0.193 | 30, 0.364 | 30, 0.329 | 30, 0.502 |

### The accelerometer's readings and the canopies'

| Log | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|
| imu-500hz | 38, 0.282 | 38, 0.0861 | 16, 0.648 | 16, 0.588 | 38, 0.617 |
| 500 Hz, altitude, no step | 0 | 54, 0.0424 | 87, 0.672 | 87, 0.621 | 170, 0.683 |
| 500 Hz, altitude in 0.3048 m steps | 0 | 54, 0.0471 | 87, 0.669 | 87, 0.622 | 171, 0.682 |
| 500 Hz, altitude in 10 m steps | 0 | 54, 0.0566 | 87, 0.604 | 87, 0.57 | 171, 0.673 |
| 500 Hz, pressure alone in 1 Pa steps | 0 | 54, 0.0424 | 87, 0.672 | 87, 0.621 | 171, 0.683 |
| 500 Hz, pressure alone in 10 Pa steps | 0 | 54, 0.044 | 87, 0.661 | 87, 0.628 | 171, 0.677 |
| 500 Hz, pressure alone in 100 Pa steps | 0 | 54, 0.0989 | 87, 0.617 | 87, 0.56 | 171, 0.625 |
| 100 Hz, altitude, no step | 0 | 54, 0.0115 | 87, 0.673 | 87, 0.627 | 171, 0.679 |
| 100 Hz, altitude in 0.3048 m steps | 0 | 54, 0.0115 | 87, 0.671 | 87, 0.626 | 171, 0.675 |
| 100 Hz, altitude in 10 m steps | 0 | 54, 0.035 | 87, 0.604 | 87, 0.563 | 171, 0.635 |
| 100 Hz, pressure alone in 1 Pa steps | 0 | 54, 0.0115 | 87, 0.672 | 87, 0.639 | 171, 0.676 |
| 100 Hz, pressure alone in 10 Pa steps | 0 | 54, 0.0115 | 87, 0.666 | 87, 0.626 | 171, 0.672 |
| 100 Hz, pressure alone in 100 Pa steps | 0 | 53, 0.125 | 87, 0.616 | 87, 0.569 | 171, 0.625 |
| 20 Hz, altitude, no step | 0 | 54, 0.0677 | 87, 0.681 | 87, 0.627 | 170, 0.678 |
| 20 Hz, altitude in 0.3048 m steps | 0 | 54, 0.0677 | 87, 0.678 | 87, 0.631 | 171, 0.677 |
| 20 Hz, altitude in 10 m steps | 0 | 52, 0.366 | 87, 0.607 | 87, 0.566 | 171, 0.635 |
| 20 Hz, pressure alone in 1 Pa steps | 0 | 54, 0.0677 | 87, 0.68 | 87, 0.627 | 171, 0.678 |
| 20 Hz, pressure alone in 10 Pa steps | 0 | 54, 0.0677 | 87, 0.674 | 87, 0.636 | 171, 0.674 |
| 20 Hz, pressure alone in 100 Pa steps | 0 | 53, 0.544 | 87, 0.615 | 87, 0.565 | 171, 0.625 |
| 5 Hz, altitude, no step | 0 | 0 | 87, 0.688 | 87, 0.565 | 170, 0.681 |
| 5 Hz, altitude in 0.3048 m steps | 0 | 0 | 87, 0.684 | 87, 0.565 | 170, 0.679 |
| 5 Hz, altitude in 10 m steps | 0 | 0 | 87, 0.61 | 87, 0.556 | 171, 0.634 |
| 5 Hz, pressure alone in 1 Pa steps | 0 | 0 | 87, 0.686 | 87, 0.565 | 170, 0.68 |
| 5 Hz, pressure alone in 10 Pa steps | 0 | 0 | 87, 0.681 | 87, 0.528 | 171, 0.678 |
| 5 Hz, pressure alone in 100 Pa steps | 0 | 0 | 87, 0.61 | 87, 0.562 | 171, 0.624 |
| 1 Hz, altitude, no step | 0 | 0 | 0 | 0 | 0 |
| 1 Hz, altitude in 0.3048 m steps | 0 | 0 | 0 | 0 | 0 |
| 1 Hz, altitude in 10 m steps | 0 | 0 | 76, 0.583 | 76, 0.618 | 96, 0.566 |
| 1 Hz, pressure alone in 1 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 1 Hz, pressure alone in 10 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 1 Hz, pressure alone in 100 Pa steps | 0 | 0 | 65, 0.595 | 65, 0.617 | 83, 0.57 |
| 0.5 Hz, altitude, no step | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, altitude in 0.3048 m steps | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, altitude in 10 m steps | 0 | 0 | 46, 0.493 | 46, 0.586 | 46, 0.44 |
| 0.5 Hz, pressure alone in 1 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, pressure alone in 10 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, pressure alone in 100 Pa steps | 0 | 0 | 0 | 0 | 0 |
| its accelerometer at 500 Hz | 71, 0.58 | 71, 0.0861 | 36, 0.648 | 36, 0.621 | 71, 0.661 |
| its accelerometer at 100 Hz | 71, 0.69 | 69, 0.172 | 36, 0.648 | 36, 0.621 | 71, 0.661 |
| its accelerometer at 20 Hz | 71, 0.621 | 70, 0.262 | 36, 0.648 | 36, 0.621 | 71, 0.661 |
| its accelerometer set to ±8 g | 38, 0.283 | 38, 0.186 | 16, 0.648 | 16, 0.588 | 38, 0.617 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | 0 | 54, 0.0677 | 87, 0.678 | 87, 0.633 | 171, 0.677 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | 0 | 54, 0.0677 | 87, 0.678 | 87, 0.631 | 171, 0.677 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | 0 | 54, 0.0677 | 87, 0.678 | 87, 0.631 | 171, 0.677 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | 0 | 54, 0.0677 | 87, 0.674 | 87, 0.636 | 171, 0.674 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | 0 | 5, 0 | 4, 0.508 | 4, 0.552 | 18, 0.674 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | 0 | 0 | 0 | 0 | 1, 0.679 |
| altos | 33, 0.69 | 31, 0.0682 | 20, 0.637 | 20, 0.621 | 33, 0.661 |
| gnss-tracker | 0 | 0 | 0 | 0 | 0 |
| eggtimer | 0 | 14, 0 | 23, 0.625 | 23, 0.585 | 39, 0.664 |
| perfectflite | 0 | 10, 0 | 11, 0.678 | 11, 0.52 | 31, 0.677 |
| rrc3 | 0 | 7, 0 | 17, 0.586 | 17, 0.574 | 30, 0.605 |

### Readings withheld

Each reading withheld, by reason; beside them, a drogue or a main's opening that the truth has none of, on a flight that came down under one canopy or none, as none to read.

| Log | Reading | Reason | Flights |
|---|---|---|---:|
| imu-500hz | top speed | `transonic` | 24 |
| imu-500hz | drogue rate | none to read | 22 |
| imu-500hz | main opening | none to read | 22 |
| 500 Hz, altitude, no step | top speed | `transonic` | 117 |
| 500 Hz, altitude, no step | landing | `ends_before_landing` | 1 |
| 500 Hz, altitude, no step | flight time | `ends_before_landing` | 1 |
| 500 Hz, altitude, no step | descent rate | `ends_before_landing` | 1 |
| 500 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, altitude, no step | burnout | `transonic` | 117 |
| 500 Hz, altitude, no step | drogue rate | `ends_before_landing` | 1 |
| 500 Hz, altitude, no step | drogue rate | none to read | 83 |
| 500 Hz, altitude, no step | main opening | `ends_before_landing` | 1 |
| 500 Hz, altitude, no step | main opening | none to read | 83 |
| 500 Hz, altitude, no step | main rate | `ends_before_landing` | 1 |
| 500 Hz, altitude in 0.3048 m steps | top speed | `transonic` | 117 |
| 500 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, altitude in 0.3048 m steps | burnout | `transonic` | 117 |
| 500 Hz, altitude in 0.3048 m steps | drogue rate | none to read | 84 |
| 500 Hz, altitude in 0.3048 m steps | main opening | none to read | 84 |
| 500 Hz, altitude in 10 m steps | top speed | `transonic` | 117 |
| 500 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, altitude in 10 m steps | burnout | `transonic` | 117 |
| 500 Hz, altitude in 10 m steps | drogue rate | none to read | 84 |
| 500 Hz, altitude in 10 m steps | main opening | none to read | 84 |
| 500 Hz, pressure alone in 1 Pa steps | top speed | `transonic` | 117 |
| 500 Hz, pressure alone in 1 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, pressure alone in 1 Pa steps | burnout | `transonic` | 117 |
| 500 Hz, pressure alone in 1 Pa steps | drogue rate | none to read | 84 |
| 500 Hz, pressure alone in 1 Pa steps | main opening | none to read | 84 |
| 500 Hz, pressure alone in 10 Pa steps | top speed | `transonic` | 117 |
| 500 Hz, pressure alone in 10 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, pressure alone in 10 Pa steps | burnout | `transonic` | 117 |
| 500 Hz, pressure alone in 10 Pa steps | drogue rate | none to read | 84 |
| 500 Hz, pressure alone in 10 Pa steps | main opening | none to read | 84 |
| 500 Hz, pressure alone in 100 Pa steps | top speed | `transonic` | 117 |
| 500 Hz, pressure alone in 100 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 500 Hz, pressure alone in 100 Pa steps | burnout | `transonic` | 117 |
| 500 Hz, pressure alone in 100 Pa steps | drogue rate | none to read | 84 |
| 500 Hz, pressure alone in 100 Pa steps | main opening | none to read | 84 |
| 100 Hz, altitude, no step | top speed | `transonic` | 117 |
| 100 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, altitude, no step | burnout | `transonic` | 117 |
| 100 Hz, altitude, no step | drogue rate | none to read | 84 |
| 100 Hz, altitude, no step | main opening | none to read | 84 |
| 100 Hz, altitude in 0.3048 m steps | top speed | `transonic` | 117 |
| 100 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, altitude in 0.3048 m steps | burnout | `transonic` | 117 |
| 100 Hz, altitude in 0.3048 m steps | drogue rate | none to read | 84 |
| 100 Hz, altitude in 0.3048 m steps | main opening | none to read | 84 |
| 100 Hz, altitude in 10 m steps | top speed | `transonic` | 117 |
| 100 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, altitude in 10 m steps | burnout | `transonic` | 117 |
| 100 Hz, altitude in 10 m steps | drogue rate | none to read | 84 |
| 100 Hz, altitude in 10 m steps | main opening | none to read | 84 |
| 100 Hz, pressure alone in 1 Pa steps | top speed | `transonic` | 117 |
| 100 Hz, pressure alone in 1 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, pressure alone in 1 Pa steps | burnout | `transonic` | 117 |
| 100 Hz, pressure alone in 1 Pa steps | drogue rate | none to read | 84 |
| 100 Hz, pressure alone in 1 Pa steps | main opening | none to read | 84 |
| 100 Hz, pressure alone in 10 Pa steps | top speed | `transonic` | 117 |
| 100 Hz, pressure alone in 10 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, pressure alone in 10 Pa steps | burnout | `transonic` | 117 |
| 100 Hz, pressure alone in 10 Pa steps | drogue rate | none to read | 84 |
| 100 Hz, pressure alone in 10 Pa steps | main opening | none to read | 84 |
| 100 Hz, pressure alone in 100 Pa steps | top speed | `transonic` | 118 |
| 100 Hz, pressure alone in 100 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 100 Hz, pressure alone in 100 Pa steps | burnout | `transonic` | 118 |
| 100 Hz, pressure alone in 100 Pa steps | drogue rate | none to read | 84 |
| 100 Hz, pressure alone in 100 Pa steps | main opening | none to read | 84 |
| 20 Hz, altitude, no step | top speed | `transonic` | 117 |
| 20 Hz, altitude, no step | landing | `ends_before_landing` | 1 |
| 20 Hz, altitude, no step | flight time | `ends_before_landing` | 1 |
| 20 Hz, altitude, no step | descent rate | `ends_before_landing` | 1 |
| 20 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude, no step | burnout | `transonic` | 117 |
| 20 Hz, altitude, no step | drogue rate | `ends_before_landing` | 1 |
| 20 Hz, altitude, no step | drogue rate | none to read | 83 |
| 20 Hz, altitude, no step | main opening | `ends_before_landing` | 1 |
| 20 Hz, altitude, no step | main opening | none to read | 83 |
| 20 Hz, altitude, no step | main rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | top speed | `transonic` | 117 |
| 20 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps | burnout | `transonic` | 117 |
| 20 Hz, altitude in 0.3048 m steps | drogue rate | none to read | 84 |
| 20 Hz, altitude in 0.3048 m steps | main opening | none to read | 84 |
| 20 Hz, altitude in 10 m steps | top speed | `transonic` | 119 |
| 20 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 10 m steps | burnout | `transonic` | 119 |
| 20 Hz, altitude in 10 m steps | drogue rate | none to read | 84 |
| 20 Hz, altitude in 10 m steps | main opening | none to read | 84 |
| 20 Hz, pressure alone in 1 Pa steps | top speed | `transonic` | 117 |
| 20 Hz, pressure alone in 1 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, pressure alone in 1 Pa steps | burnout | `transonic` | 117 |
| 20 Hz, pressure alone in 1 Pa steps | drogue rate | none to read | 84 |
| 20 Hz, pressure alone in 1 Pa steps | main opening | none to read | 84 |
| 20 Hz, pressure alone in 10 Pa steps | top speed | `transonic` | 117 |
| 20 Hz, pressure alone in 10 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, pressure alone in 10 Pa steps | burnout | `transonic` | 117 |
| 20 Hz, pressure alone in 10 Pa steps | drogue rate | none to read | 84 |
| 20 Hz, pressure alone in 10 Pa steps | main opening | none to read | 84 |
| 20 Hz, pressure alone in 100 Pa steps | top speed | `transonic` | 118 |
| 20 Hz, pressure alone in 100 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, pressure alone in 100 Pa steps | burnout | `transonic` | 118 |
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
| 1 Hz, altitude, no step | flight time | `short_pad` | 13 |
| 1 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 1 Hz, altitude, no step | burnout | `sampled_too_slowly` | 171 |
| 1 Hz, altitude, no step | drogue rate | `sampled_too_slowly` | 171 |
| 1 Hz, altitude, no step | main opening | `sampled_too_slowly` | 171 |
| 1 Hz, altitude, no step | main rate | `sampled_too_slowly` | 171 |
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
| 0.5 Hz, altitude, no step | landing | `ends_before_landing` | 19 |
| 0.5 Hz, altitude, no step | flight time | `ends_before_landing` | 9 |
| 0.5 Hz, altitude, no step | flight time | `short_pad` | 83 |
| 0.5 Hz, altitude, no step | descent rate | `ends_before_landing` | 19 |
| 0.5 Hz, altitude, no step | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, altitude, no step | burnout | `sampled_too_slowly` | 171 |
| 0.5 Hz, altitude, no step | drogue rate | `ends_before_landing` | 19 |
| 0.5 Hz, altitude, no step | drogue rate | `sampled_too_slowly` | 152 |
| 0.5 Hz, altitude, no step | main opening | `ends_before_landing` | 19 |
| 0.5 Hz, altitude, no step | main opening | `sampled_too_slowly` | 152 |
| 0.5 Hz, altitude, no step | main rate | `ends_before_landing` | 19 |
| 0.5 Hz, altitude, no step | main rate | `sampled_too_slowly` | 152 |
| 0.5 Hz, altitude in 0.3048 m steps | liftoff | `short_pad` | 83 |
| 0.5 Hz, altitude in 0.3048 m steps | top speed | `sampled_too_slowly` | 171 |
| 0.5 Hz, altitude in 0.3048 m steps | landing | `ends_before_landing` | 18 |
| 0.5 Hz, altitude in 0.3048 m steps | flight time | `ends_before_landing` | 9 |
| 0.5 Hz, altitude in 0.3048 m steps | flight time | `short_pad` | 83 |
| 0.5 Hz, altitude in 0.3048 m steps | descent rate | `ends_before_landing` | 18 |
| 0.5 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, altitude in 0.3048 m steps | burnout | `sampled_too_slowly` | 171 |
| 0.5 Hz, altitude in 0.3048 m steps | drogue rate | `ends_before_landing` | 18 |
| 0.5 Hz, altitude in 0.3048 m steps | drogue rate | `sampled_too_slowly` | 153 |
| 0.5 Hz, altitude in 0.3048 m steps | main opening | `ends_before_landing` | 18 |
| 0.5 Hz, altitude in 0.3048 m steps | main opening | `sampled_too_slowly` | 153 |
| 0.5 Hz, altitude in 0.3048 m steps | main rate | `ends_before_landing` | 18 |
| 0.5 Hz, altitude in 0.3048 m steps | main rate | `sampled_too_slowly` | 153 |
| 0.5 Hz, altitude in 10 m steps | liftoff | `step_too_coarse` | 1 |
| 0.5 Hz, altitude in 10 m steps | liftoff | `short_pad` | 76 |
| 0.5 Hz, altitude in 10 m steps | apogee height | `step_too_coarse` | 1 |
| 0.5 Hz, altitude in 10 m steps | apogee time | `step_too_coarse` | 1 |
| 0.5 Hz, altitude in 10 m steps | top speed | `sampled_too_slowly` | 170 |
| 0.5 Hz, altitude in 10 m steps | top speed | `step_too_coarse` | 1 |
| 0.5 Hz, altitude in 10 m steps | landing | `ends_before_landing` | 2 |
| 0.5 Hz, altitude in 10 m steps | landing | `step_too_coarse` | 1 |
| 0.5 Hz, altitude in 10 m steps | flight time | `ends_before_landing` | 1 |
| 0.5 Hz, altitude in 10 m steps | flight time | `step_too_coarse` | 1 |
| 0.5 Hz, altitude in 10 m steps | flight time | `short_pad` | 76 |
| 0.5 Hz, altitude in 10 m steps | descent rate | `ends_before_landing` | 2 |
| 0.5 Hz, altitude in 10 m steps | descent rate | `step_too_coarse` | 1 |
| 0.5 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, altitude in 10 m steps | burnout | `sampled_too_slowly` | 170 |
| 0.5 Hz, altitude in 10 m steps | burnout | `step_too_coarse` | 1 |
| 0.5 Hz, altitude in 10 m steps | drogue rate | `ends_before_landing` | 2 |
| 0.5 Hz, altitude in 10 m steps | drogue rate | `sampled_too_slowly` | 122 |
| 0.5 Hz, altitude in 10 m steps | drogue rate | `step_too_coarse` | 1 |
| 0.5 Hz, altitude in 10 m steps | main opening | `ends_before_landing` | 2 |
| 0.5 Hz, altitude in 10 m steps | main opening | `sampled_too_slowly` | 122 |
| 0.5 Hz, altitude in 10 m steps | main opening | `step_too_coarse` | 1 |
| 0.5 Hz, altitude in 10 m steps | main rate | `ends_before_landing` | 2 |
| 0.5 Hz, altitude in 10 m steps | main rate | `sampled_too_slowly` | 122 |
| 0.5 Hz, altitude in 10 m steps | main rate | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 1 Pa steps | liftoff | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | apogee height | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | apogee time | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | top speed | `sampled_too_slowly` | 55 |
| 0.5 Hz, pressure alone in 1 Pa steps | top speed | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | landing | `ends_before_landing` | 5 |
| 0.5 Hz, pressure alone in 1 Pa steps | landing | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | flight time | `ends_before_landing` | 5 |
| 0.5 Hz, pressure alone in 1 Pa steps | flight time | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | descent rate | `ends_before_landing` | 5 |
| 0.5 Hz, pressure alone in 1 Pa steps | descent rate | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, pressure alone in 1 Pa steps | burnout | `sampled_too_slowly` | 55 |
| 0.5 Hz, pressure alone in 1 Pa steps | burnout | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | drogue rate | `ends_before_landing` | 5 |
| 0.5 Hz, pressure alone in 1 Pa steps | drogue rate | `sampled_too_slowly` | 50 |
| 0.5 Hz, pressure alone in 1 Pa steps | drogue rate | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | main opening | `ends_before_landing` | 5 |
| 0.5 Hz, pressure alone in 1 Pa steps | main opening | `sampled_too_slowly` | 50 |
| 0.5 Hz, pressure alone in 1 Pa steps | main opening | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 1 Pa steps | main rate | `ends_before_landing` | 5 |
| 0.5 Hz, pressure alone in 1 Pa steps | main rate | `sampled_too_slowly` | 50 |
| 0.5 Hz, pressure alone in 1 Pa steps | main rate | `short_pad` | 116 |
| 0.5 Hz, pressure alone in 10 Pa steps | liftoff | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | apogee height | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | apogee time | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | top speed | `sampled_too_slowly` | 56 |
| 0.5 Hz, pressure alone in 10 Pa steps | top speed | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | landing | `ends_before_landing` | 4 |
| 0.5 Hz, pressure alone in 10 Pa steps | landing | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | flight time | `ends_before_landing` | 4 |
| 0.5 Hz, pressure alone in 10 Pa steps | flight time | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | descent rate | `ends_before_landing` | 4 |
| 0.5 Hz, pressure alone in 10 Pa steps | descent rate | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, pressure alone in 10 Pa steps | burnout | `sampled_too_slowly` | 56 |
| 0.5 Hz, pressure alone in 10 Pa steps | burnout | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | drogue rate | `ends_before_landing` | 4 |
| 0.5 Hz, pressure alone in 10 Pa steps | drogue rate | `sampled_too_slowly` | 52 |
| 0.5 Hz, pressure alone in 10 Pa steps | drogue rate | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | main opening | `ends_before_landing` | 4 |
| 0.5 Hz, pressure alone in 10 Pa steps | main opening | `sampled_too_slowly` | 52 |
| 0.5 Hz, pressure alone in 10 Pa steps | main opening | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 10 Pa steps | main rate | `ends_before_landing` | 4 |
| 0.5 Hz, pressure alone in 10 Pa steps | main rate | `sampled_too_slowly` | 52 |
| 0.5 Hz, pressure alone in 10 Pa steps | main rate | `short_pad` | 115 |
| 0.5 Hz, pressure alone in 100 Pa steps | liftoff | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | liftoff | `short_pad` | 111 |
| 0.5 Hz, pressure alone in 100 Pa steps | apogee height | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | apogee height | `short_pad` | 111 |
| 0.5 Hz, pressure alone in 100 Pa steps | apogee time | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | apogee time | `short_pad` | 111 |
| 0.5 Hz, pressure alone in 100 Pa steps | top speed | `sampled_too_slowly` | 59 |
| 0.5 Hz, pressure alone in 100 Pa steps | top speed | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | top speed | `short_pad` | 111 |
| 0.5 Hz, pressure alone in 100 Pa steps | landing | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | landing | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | landing | `short_pad` | 111 |
| 0.5 Hz, pressure alone in 100 Pa steps | flight time | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | flight time | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | flight time | `short_pad` | 111 |
| 0.5 Hz, pressure alone in 100 Pa steps | descent rate | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | descent rate | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | descent rate | `short_pad` | 111 |
| 0.5 Hz, pressure alone in 100 Pa steps | top acceleration | `no_accelerometer` | 171 |
| 0.5 Hz, pressure alone in 100 Pa steps | burnout | `sampled_too_slowly` | 59 |
| 0.5 Hz, pressure alone in 100 Pa steps | burnout | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | burnout | `short_pad` | 111 |
| 0.5 Hz, pressure alone in 100 Pa steps | drogue rate | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | drogue rate | `sampled_too_slowly` | 58 |
| 0.5 Hz, pressure alone in 100 Pa steps | drogue rate | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | drogue rate | `short_pad` | 111 |
| 0.5 Hz, pressure alone in 100 Pa steps | main opening | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | main opening | `sampled_too_slowly` | 58 |
| 0.5 Hz, pressure alone in 100 Pa steps | main opening | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | main opening | `short_pad` | 111 |
| 0.5 Hz, pressure alone in 100 Pa steps | main rate | `ends_before_landing` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | main rate | `sampled_too_slowly` | 58 |
| 0.5 Hz, pressure alone in 100 Pa steps | main rate | `step_too_coarse` | 1 |
| 0.5 Hz, pressure alone in 100 Pa steps | main rate | `short_pad` | 111 |
| its accelerometer at 500 Hz | top speed | `transonic` | 48 |
| its accelerometer at 500 Hz | drogue rate | none to read | 35 |
| its accelerometer at 500 Hz | main opening | none to read | 35 |
| its accelerometer at 100 Hz | top speed | `transonic` | 48 |
| its accelerometer at 100 Hz | burnout | `transonic` | 2 |
| its accelerometer at 100 Hz | drogue rate | none to read | 35 |
| its accelerometer at 100 Hz | main opening | none to read | 35 |
| its accelerometer at 20 Hz | top speed | `transonic` | 48 |
| its accelerometer at 20 Hz | burnout | `transonic` | 1 |
| its accelerometer at 20 Hz | drogue rate | none to read | 35 |
| its accelerometer at 20 Hz | main opening | none to read | 35 |
| its accelerometer set to ±8 g | top speed | `transonic` | 24 |
| its accelerometer set to ±8 g | drogue rate | none to read | 22 |
| its accelerometer set to ±8 g | main opening | none to read | 22 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | top speed | `transonic` | 117 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | burnout | `transonic` | 117 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | drogue rate | none to read | 84 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | main opening | none to read | 84 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | liftoff | `short_pad` | 122 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | top speed | `transonic` | 117 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | flight time | `short_pad` | 122 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | burnout | `transonic` | 117 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | drogue rate | none to read | 84 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | main opening | none to read | 84 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | liftoff | `short_pad` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | top speed | `transonic` | 117 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | flight time | `short_pad` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | burnout | `transonic` | 117 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | drogue rate | none to read | 84 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | main opening | none to read | 84 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | top speed | `transonic` | 117 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | burnout | `transonic` | 117 |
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
| altos | top speed | `transonic` | 24 |
| altos | burnout | `transonic` | 2 |
| altos | drogue rate | none to read | 13 |
| altos | main opening | none to read | 13 |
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
| eggtimer | top speed | `transonic` | 25 |
| eggtimer | top acceleration | `no_accelerometer` | 39 |
| eggtimer | burnout | `transonic` | 25 |
| eggtimer | drogue rate | none to read | 16 |
| eggtimer | main opening | none to read | 16 |
| perfectflite | top speed | `transonic` | 21 |
| perfectflite | top acceleration | `no_accelerometer` | 31 |
| perfectflite | burnout | `transonic` | 21 |
| perfectflite | drogue rate | none to read | 20 |
| perfectflite | main opening | none to read | 20 |
| rrc3 | top speed | `transonic` | 23 |
| rrc3 | top acceleration | `no_accelerometer` | 30 |
| rrc3 | burnout | `transonic` | 23 |
| rrc3 | drogue rate | none to read | 13 |
| rrc3 | main opening | none to read | 13 |

## Errors on the tuning set

Each reading's errors, the reading less the truth, over every tuning flight and every log above together, beside the mean bound the readings stated. Each error is held to its own reading's bound, which differs from flight to flight and log to log, so the least or the most may pass the mean bound; the mean is for scale, and is given at the decimal place of the larger of the least and the most to three figures, the digits every platform shares. A canopy's rates are compared with the truth over the span the reader chose, its leg's ends, so an opening read early or late shows in the opening's error, not in the rates'. A floor, a burnout from the speed's peak or a clipped top acceleration, is apart: it holds while it is no more than its bound above the truth, and may lie any amount below it.

| Reading | Given | Mean error | Least | Most | Mean bound |
|---|---:|---:|---:|---:|---:|
| liftoff | 6268 | 0.21 s | -1.79 s | 1.21 s | 2.11 s |
| apogee height | 6831 | 1 m | -178 m | 198 m | 207 m |
| apogee time | 6831 | 0.04 s | -1.06 s | 1.18 s | 1.45 s |
| top speed | 1326 | 2.2 m/s | -9.49 m/s | 28.2 m/s | 38.5 m/s |
| landing | 6777 | -0.64 s | -4.4 s | 2.21 s | 4.35 s |
| flight time | 6234 | -0.9 s | -5.06 s | 2.98 s | 6.2 s |
| descent rate | 6777 | 0 m/s | -12.4 m/s | 5.62 m/s | 4.16 m/s |
| top acceleration | 223 | 0.8 m/s² | -12.3 m/s² | 13 m/s² | 15.3 m/s² |
| top acceleration, a floor | 99 | -15.4 m/s² | -75.9 m/s² | 11.8 m/s² | 17.4 m/s² |
| burnout | 296 | -0.0103 s | -0.0943 s | 0.0476 s | 0.551 s |
| burnout, a floor | 1241 | -0.24 s | -1.33 s | 0.718 s | 1.3 s |
| drogue rate | 2838 | 0.04 m/s | -1.6 m/s | 1.36 m/s | 1.82 m/s |
| main opening | 2838 | 0.73 s | -0.00484 s | 5.3 s | 2.04 s |
| main rate | 5449 | 0.04 m/s | -5.77 m/s | 5.06 m/s | 1.75 m/s |

No tuning flight's true top acceleration reaches the range its own part clips at: the nearest, flight 57's on its imu-500hz logger, comes to 0.492 of it. With its accelerometer set to ±8 g, 28 of the 38 flights logged so have a true top that reaches that range, and 10 don't. Tops read as floors: 99; clipped at the part's range, 28; held flat at the top, 4; where the accelerometer holds the thrust only in part, with no start or no end to it, 0; sampled too seldom to be sure of the motor's peak, 67.

Clipped at the part's range: its accelerometer set to ±8 g, imu-500hz flights 0, 3, 4, 5, 7, 8, 26, 31, 34, 49, 57, 70, 73, 107, 111, 118, 123, 132, 133, 138, 141, 160, 163, 167, 175, 190, 196, 198.

Held flat at the top: its accelerometer at 20 Hz, altos flights 78, 122, 144, 161.

## The smoother against the truth

Each flight's own log smoothed (`hpr_flightdata::smoother`, M7.2d, ADR-300) and its height above the pad and vertical speed compared with the truth's at burnout, the top vertical speed, apogee and one moment drawn per flight. Each cell gives the share of flights whose truth lies inside the smoother's 90% interval, then how many lay below and above it. A cell **fails** when the lower edge of the 99.9% Clopper–Pearson band on either side's miss share is above 5%. Logs without a barometer are withheld.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| Flights smoothed | | 171 | 820 | 845 |
| burnout | height | 96.5% (5 / 1) | 97.6% (18 / 2) | 96.8% (26 / 1) |
| burnout | speed | 96.5% (3 / 3) | 96.2% (17 / 14) | 96.8% (17 / 10) |
| top speed | height | 96.5% (5 / 1) | 97.4% (19 / 2) | 97.4% (21 / 1) |
| top speed | speed | 95.9% (7 / 0) | 96.3% (28 / 2) | 94.1% (48 / 2) |
| apogee | height | 98.8% (2 / 0) | 97.7% (15 / 4) | 97.3% (20 / 3) |
| apogee | speed | 100% (0 / 0) | 99.6% (1 / 2) | 100% (0 / 0) |
| a drawn moment | height | 98.2% (2 / 1) | 97.1% (20 / 4) | 97.2% (22 / 2) |
| a drawn moment | speed | 97.7% (2 / 2) | 96.3% (14 / 16) | 97.4% (12 / 10) |

### The standard errors

The median and the largest, of height in m and of speed in m/s.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| burnout | height | 58.9 / 346 | 59 / 413 | 59.3 / 403 |
| burnout | speed | 11.7 / 170 | 11.4 / 185 | 11.2 / 237 |
| top speed | height | 62 / 300 | 61.4 / 336 | 62 / 358 |
| top speed | speed | 13.4 / 228 | 12 / 215 | 10.9 / 213 |
| apogee | height | 86.4 / 143 | 85.3 / 159 | 85.1 / 158 |
| apogee | speed | 1.43 / 2.06 | 1.42 / 2.28 | 1.42 / 2.2 |
| a drawn moment | height | 24.5 / 158 | 20.7 / 232 | 18.5 / 249 |
| a drawn moment | speed | 0.992 / 90.3 | 1.05 / 140 | 1.02 / 260 |

### By logger

The share inside the interval, each set's flights by logger.

#### Tuning

| Moment | State | altos | eggtimer | imu-500hz | perfectflite | rrc3 |
|---|---|---:|---:|---:|---:|---:|
| burnout | height | 97% (0 / 1) | 97.4% (1 / 0) | 100% (0 / 0) | 90.3% (3 / 0) | 96.7% (1 / 0) |
| burnout | speed | 90.9% (3 / 0) | 100% (0 / 0) | 100% (0 / 0) | 90.3% (0 / 3) | 100% (0 / 0) |
| top speed | height | 97% (0 / 1) | 97.4% (1 / 0) | 100% (0 / 0) | 90.3% (3 / 0) | 96.7% (1 / 0) |
| top speed | speed | 93.9% (2 / 0) | 97.4% (1 / 0) | 92.1% (3 / 0) | 96.8% (1 / 0) | 100% (0 / 0) |
| apogee | height | 93.9% (2 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| apogee | speed | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | height | 90.9% (2 / 1) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | speed | 93.9% (2 / 0) | 100% (0 / 0) | 97.4% (0 / 1) | 96.8% (0 / 1) | 100% (0 / 0) |

#### A

| Moment | State | altos | eggtimer | imu-500hz | perfectflite | rrc3 |
|---|---|---:|---:|---:|---:|---:|
| burnout | height | 98.4% (2 / 1) | 96.1% (7 / 0) | 99.4% (0 / 1) | 95.8% (6 / 0) | 97.8% (3 / 0) |
| burnout | speed | 92.4% (14 / 0) | 96.7% (0 / 6) | 98.2% (3 / 0) | 95.8% (0 / 6) | 98.6% (0 / 2) |
| top speed | height | 98.9% (1 / 1) | 95.6% (8 / 0) | 99.4% (0 / 1) | 95.8% (6 / 0) | 97.1% (4 / 0) |
| top speed | speed | 92.4% (14 / 0) | 98.3% (2 / 1) | 94.7% (9 / 0) | 97.9% (2 / 1) | 99.3% (1 / 0) |
| apogee | height | 90.3% (15 / 3) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 99.3% (0 / 1) |
| apogee | speed | 99.5% (1 / 0) | 100% (0 / 0) | 98.8% (0 / 2) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | height | 90.8% (15 / 2) | 99.4% (1 / 0) | 98.8% (1 / 1) | 100% (0 / 0) | 97.1% (3 / 1) |
| a drawn moment | speed | 93.5% (5 / 7) | 98.3% (2 / 1) | 95.3% (5 / 3) | 97.9% (2 / 1) | 97.1% (0 / 4) |

#### B

| Moment | State | altos | eggtimer | imu-500hz | perfectflite | rrc3 |
|---|---|---:|---:|---:|---:|---:|
| burnout | height | 99.5% (0 / 1) | 94.1% (10 / 0) | 98.9% (2 / 0) | 96.2% (5 / 0) | 94.9% (9 / 0) |
| burnout | speed | 95.7% (8 / 0) | 97% (0 / 5) | 95.6% (8 / 0) | 97.7% (1 / 2) | 98.3% (0 / 3) |
| top speed | height | 99.5% (0 / 1) | 94.7% (9 / 0) | 100% (0 / 0) | 97.7% (3 / 0) | 94.9% (9 / 0) |
| top speed | speed | 91.4% (16 / 0) | 97% (5 / 0) | 92.3% (14 / 0) | 93.9% (6 / 2) | 96% (7 / 0) |
| apogee | height | 88.7% (20 / 1) | 100% (0 / 0) | 100% (0 / 0) | 98.5% (0 / 2) | 100% (0 / 0) |
| apogee | speed | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | height | 90.3% (18 / 0) | 98.8% (1 / 1) | 100% (0 / 0) | 99.2% (1 / 0) | 98.3% (2 / 1) |
| a drawn moment | speed | 96.8% (2 / 4) | 96.4% (5 / 1) | 97.8% (2 / 2) | 96.2% (3 / 2) | 99.4% (0 / 1) |

### Trusting the GNSS receiver from liftoff

The same flights, each log with a GNSS track smoothed again with its receiver trusted from liftoff rather than once its speed agrees with the smoother's. A receiver lags a climb, so this must fail. On some flights the receiver and the barometer then disagree past their gates, both are taken back, and the estimate runs away: a track whose speed passes 11,186 m/s, Earth's escape speed, is withheld as diverged and leaves the cells, which then count fewer flights than the check's.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| Flights smoothed again | | 33 | 185 | 186 |
| Of them, withheld as diverged | | 1 | 8 | 6 |
| burnout | height | 93.5% (5 / 6) | 94.6% (20 / 24) | 92.6% (28 / 34) |
| burnout | speed | 90.6% (6 / 10) | 87.3% (72 / 31) **fails** | 89.3% (57 / 33) |
| top speed | height | 93.5% (5 / 6) | 95.2% (18 / 21) | 94.3% (24 / 24) |
| top speed | speed | 87.1% (16 / 6) | 88.3% (74 / 21) **fails** | 85.1% (98 / 27) **fails** |
| apogee | height | 87.1% (21 / 1) **fails** | 81.8% (144 / 4) **fails** | 82.4% (144 / 4) **fails** |
| apogee | speed | 96.5% (4 / 2) | 97.9% (11 / 6) | 97.7% (10 / 9) |
| a drawn moment | height | 89.4% (14 / 4) | 84.5% (112 / 14) **fails** | 85.5% (109 / 13) **fails** |
| a drawn moment | speed | 96.5% (3 / 3) | 94.8% (20 / 22) | 95.5% (20 / 18) |

### Logs written from launch

The same flights, each log cut at the truth's liftoff, every sensor, as a logger that writes only from launch would have written it on the same zero. Each is smoothed on an assumed pad, and held as the check above is: it fails on a cell that fails, overall or for a logger, or a log withheld with a barometer. Its standard errors and sums of samples are held to two figures, the whole logs' to three, since CI's Linux runners read them in another third figure's bin, for a cause not yet traced (ADR-308): a drift shows here only past a second figure's edge.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| Flights smoothed | | 171 | 820 | 845 |
| Accelerometers set aside | | 71 | 356 | 368 |
| Apogees past the reading's bound | | 0 | 1 | 1 |
| burnout | height | 92.4% (13 / 0) | 96.6% (28 / 0) | 95.5% (38 / 0) |
| burnout | speed | 96.5% (0 / 6) | 97.7% (2 / 17) | 98.1% (2 / 14) |
| top speed | height | 92.4% (13 / 0) | 96.7% (27 / 0) | 95.9% (35 / 0) |
| top speed | speed | 97.7% (4 / 0) | 97.9% (14 / 3) | 96.6% (27 / 2) |
| apogee | height | 99.4% (1 / 0) | 98.5% (12 / 0) | 98.2% (12 / 3) |
| apogee | speed | 100% (0 / 0) | 99.8% (2 / 0) | 99.8% (2 / 0) |
| a drawn moment | height | 99.4% (1 / 0) | 98.4% (13 / 0) | 98% (16 / 1) |
| a drawn moment | speed | 97.1% (2 / 3) | 96.7% (10 / 17) | 97.4% (9 / 13) |

### Health

The smoothed flights' health cards, summed.

| | Tuning | A | B |
|---|---:|---:|---:|
| GNSS: logs | 33 | 185 | 186 |
| GNSS: samples rejected / logged / not weighed | 2 / 38400 / 7930 | 17 / 185000 / 38200 | 21 / 175000 / 34700 |
| GNSS: logs with a rejection | 1 | 9 | 12 |
| GNSS: resets | 0 | 0 | 0 |
| accelerometer: logs | 71 | 356 | 368 |
| accelerometer: samples rejected / logged / not weighed | 0 / 4460000 / 3830000 | 0 / 18900000 / 16000000 | 0 / 18700000 / 15700000 |
| accelerometer: logs with a rejection | 0 | 0 | 0 |
| accelerometer: resets | 0 | 0 | 0 |
| barometer: logs | 171 | 820 | 845 |
| barometer: samples rejected / logged / not weighed | 3910 / 4880000 / 0 | 11300 / 20700000 / 0 | 10500 / 20700000 / 0 |
| barometer: logs with a rejection | 31 | 109 | 127 |
| barometer: resets | 9 | 27 | 37 |
| GNSS receivers trusted | 31 | 173 | 177 |
| Transonic spans de-weighted | 107 | 478 | 510 |
| Charge spans de-weighted | 171 | 820 | 845 |
| Steps the pass back kept forward | 0 | 0 | 0 |

### A health card for each logger

Each logger's first smoothed flight in the tuning set; times are on the log's clock.

**perfectflite**, flight 16:

```text
barometer: 10755 samples, 10755 fused, 0 rejected, 0 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.708; largest test ratio 0.677 at 266 s, Mach 0.02
barometer de-weighted: transonic 7.40–14.2 s, charge 31.6–32.6 s
pass back: every step smoothed
```

**rrc3**, flight 21:

```text
barometer: 5625 samples, 5625 fused, 0 rejected, 0 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.714; largest test ratio 0.646 at 141 s, Mach 0.01
barometer de-weighted: charge 28.1–30.1 s
pass back: every step smoothed
```

**eggtimer**, flight 9:

```text
barometer: 3069 samples, 3069 fused, 0 rejected, 0 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.695; largest test ratio 0.510 at 47.5 s, Mach 0.10
barometer de-weighted: charge 27.1–28.1 s
pass back: every step smoothed
```

**altos**, flight 1:

```text
barometer: 6064 samples, 6064 fused, 0 rejected, 0 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.679; largest test ratio 0.455 at 150 s, Mach 0.05
accelerometer: 6064 samples, 3496 fused, 0 rejected, 2568 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.0428; largest test ratio 0.0713 at 10.0 s, Mach 0.00
GNSS: 2852 samples, 2487 fused, 0 rejected, 365 not weighed, 0 resets; 100.0% inside the gate; mean NIS 1.19; largest test ratio 0.750 at 204 s, Mach 0.02
barometer de-weighted: transonic 12.8–13.4 s, charge 33.7–36.1 s
GNSS trusted from 46.2 s
barometer less accelerometer at apogee: -314 m
pass back: every step smoothed
```

**imu-500hz**, flight 0:

```text
barometer: 34606 samples, 34606 fused, 0 rejected, 0 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.614; largest test ratio 0.730 at 23.9 s, Mach 0.22
accelerometer: 34606 samples, 15406 fused, 0 rejected, 19200 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.00850; largest test ratio 0.0361 at 6.57 s, Mach 0.00
barometer de-weighted: transonic 8.68–13.5 s, charge 29.5–32.1 s
barometer less accelerometer at apogee: 88.8 m
pass back: every step smoothed
```

## The readings' 90% intervals

Each flight's own log read by `hpr_flightdata::readings`, and each reading that states a 90% interval compared with the flight's truth (M7.2e1 to M7.2e3, ADR-257 §1–2, ADR-308). An interval runs from the reading less its 95% share of its bound to the reading less its 5% share; the shares are the 5% and 95% points of the readings' errors as shares of their bounds on the calibration set's 2000 flights (362 of them the GNSS-only tracker's, which give no apogee), a seed of their own that the test sets never share. `cargo xtask synthetic` fits them again and fails unless they equal the library's to three significant figures. A reading **holds** when the two-sided 99.9% Clopper–Pearson band on the share of truths below its interval and the band on the share above each hold 5%, and the band on the share inside holds 90%; and every probe must fail that test. The command also fails if a reading is withheld from a log with a barometer, or read with no interval, on any of the three sets: either would leave the counts with its misses. Withheld by their own rules are the top speed at or above 227.7 m/s, where the barometer's port may read the transonic flow over the nose (it looks at the reading, not the truth, so the test holds the top speeds a user is given); a burnout taken from that speed; and a top acceleration on a log with no accelerometer.

### The shares

| Reading | Readings fitted | 5% share | 95% share |
|---|---:|---:|---:|
| liftoff | 1638 | 0.203 | 0.482 |
| apogee height | 1638 | -0.625 | 0.633 |
| apogee time | 1638 | -0.336 | 0.223 |
| top speed | 579 | -0.217 | 0.265 |
| landing | 1638 | -0.335 | 0.125 |
| flight time | 1638 | -0.384 | -0.135 |
| descent rate | 1638 | -0.472 | 0.49 |
| top acceleration | 641 | -0.495 | 0.568 |
| burnout | 565 | -0.065 | 0.0686 |
| drogue rate | 781 | -0.606 | 0.602 |
| main opening | 781 | 0.141 | 0.561 |
| main rate | 1638 | -0.569 | 0.585 |

### The floors' shares

A floor's truth may lie any amount above it, so it states a lower end only: the reading less its 95% share of its bound. Its standard error is the 95% share less the median, times the bound, over 1.645. No flight's own accelerometer clips, so the top acceleration's floors come from each flight's log with its accelerometer clipping at 8 g and its top scaled to anywhere the reader can call it clipped and the part may not have clipped: from (1 − 0.3/8)/(1 + s) to 1/(1 − s) of that clip, s the part's scale error, ±3% on the 500 Hz IMU and ±10% on the AltOS part.

| Reading | Floors fitted | 95% share | Median share |
|---|---:|---:|---:|
| top acceleration | 348 | 0.259 | -0.124 |
| burnout | 438 | -0.0335 | -0.193 |

### The test

The truths below, inside and above each interval, then the shares, each set's flights flown. Floors are tested below; withheld readings, and a drogue or a main's opening on a flight with one canopy, aren't compared.

| Set | Reading | Compared | Below / inside / above | Below | Above | Floors | Withheld | Result |
|---|---|---:|---:|---:|---:|---:|---:|---|
| A | liftoff | 820 | 35 / 729 / 56 | 4.27% | 6.83% | 0 | 180 | holds |
| A | apogee height | 820 | 55 / 720 / 45 | 6.71% | 5.49% | 0 | 180 | holds |
| A | apogee time | 820 | 39 / 740 / 41 | 4.76% | 5% | 0 | 180 | holds |
| A | top speed | 286 | 11 / 260 / 15 | 3.85% | 5.24% | 0 | 714 | holds |
| A | landing | 820 | 48 / 736 / 36 | 5.85% | 4.39% | 0 | 180 | holds |
| A | flight time | 820 | 51 / 736 / 33 | 6.22% | 4.02% | 0 | 180 | holds |
| A | descent rate | 820 | 46 / 731 / 43 | 5.61% | 5.24% | 0 | 180 | holds |
| A | top acceleration | 356 | 12 / 322 / 22 | 3.37% | 6.18% | 181 | 644 | holds |
| A | burnout | 307 | 10 / 286 / 11 | 3.26% | 3.58% | 211 | 482 | holds |
| A | drogue rate | 428 | 30 / 381 / 17 | 7.01% | 3.97% | 0 | 180 | holds |
| A | main opening | 428 | 24 / 375 / 29 | 5.61% | 6.78% | 0 | 180 | holds |
| A | main rate | 820 | 42 / 739 / 39 | 5.12% | 4.76% | 0 | 180 | holds |
| B | liftoff | 845 | 52 / 739 / 54 | 6.15% | 6.39% | 0 | 155 | holds |
| B | apogee height | 845 | 39 / 759 / 47 | 4.62% | 5.56% | 0 | 155 | holds |
| B | apogee time | 845 | 43 / 759 / 43 | 5.09% | 5.09% | 0 | 155 | holds |
| B | top speed | 288 | 8 / 263 / 17 | 2.78% | 5.9% | 0 | 712 | holds |
| B | landing | 845 | 35 / 780 / 30 | 4.14% | 3.55% | 0 | 155 | holds |
| B | flight time | 845 | 34 / 774 / 37 | 4.02% | 4.38% | 0 | 155 | holds |
| B | descent rate | 845 | 39 / 757 / 49 | 4.62% | 5.8% | 0 | 155 | holds |
| B | top acceleration | 368 | 18 / 330 / 20 | 4.89% | 5.43% | 187 | 632 | holds |
| B | burnout | 325 | 25 / 281 / 19 | 7.69% | 5.85% | 215 | 460 | holds |
| B | drogue rate | 436 | 23 / 392 / 21 | 5.28% | 4.82% | 0 | 155 | holds |
| B | main opening | 436 | 16 / 397 / 23 | 3.67% | 5.28% | 0 | 155 | holds |
| B | main rate | 845 | 38 / 761 / 46 | 4.5% | 5.44% | 0 | 155 | holds |

### The floors' test

Each floor's lower end against the flight's truth: the band on the share of truths below it must hold 5%, the coverage test's lower tail. Raised by one standard error and lowered by two, it must fail.

| Set | Reading | Compared | Below | Share | Band | Raised one standard error | Lowered two standard errors | Result |
|---|---|---:|---:|---:|---|---:|---:|---|
| A | top acceleration | 181 | 3 | 1.66% | 0.0831% to 7.47% | 52, fails | 0, fails | holds |
| A | burnout | 211 | 12 | 5.69% | 1.8% to 12.9% | 54, fails | 0, fails | holds |
| B | top acceleration | 187 | 3 | 1.6% | 0.0805% to 7.24% | 44, fails | 0, fails | holds |
| B | burnout | 215 | 7 | 3.26% | 0.634% to 9.31% | 45, fails | 1, fails | holds |

### The top acceleration's lower ends past the clip

The same lower ends on each flight's log with its top as flown, past the clip by as much as its design takes it. How far is the design's, and no log says, so the test above is on the tops near the clip; here the band on the share below must reach down to 5%: they miss no more. Read whole are the tops with no lower end, out of each count: those near the clip, then those as flown.

| Set | Compared | Below | Share | Band | Read whole, near the clip | Read whole, as flown |
|---|---:|---:|---:|---|---:|---:|
| A | 252 | 0 | 0% | 0% to 2.97% | 175 | 104 |
| B | 285 | 0 | 0% | 0% to 2.63% | 181 | 83 |

### The floors by logger and by design

Floors compared, and truths below the lower end, in bold where that group alone would fail the floors' test. The test is on each set as a whole. The AltOS part has no 8 g setting: its log is written clipping there to reach the count, and its family states no range, so the reader tells the clip by its flat top.

| Set | Reading | Group | Compared | Below |
|---|---|---|---:|---:|
| A | top acceleration | altos | 74 | 3 |
| A | top acceleration | imu-500hz | 107 | 0 |
| A | top acceleration | rocketpy-bella-lui | 15 | 0 |
| A | top acceleration | rocketpy-calisto-getting-started-motor-at-minus-1.255 | 18 | 1 |
| A | top acceleration | rocketpy-calisto-tests-motor-at-minus-1.373 | 21 | 0 |
| A | top acceleration | rocketpy-cavour | 18 | 1 |
| A | top acceleration | rocketpy-genesis | 21 | 0 |
| A | top acceleration | rocketpy-juno-iii | 19 | 0 |
| A | top acceleration | rocketpy-lince | 19 | 0 |
| A | top acceleration | rocketpy-ndrt-2020-nose-to-tail | 18 | 0 |
| A | top acceleration | rocketpy-prometheus-2022-generic-motor | 16 | 0 |
| A | top acceleration | rocketpy-valetudo | 16 | 1 |
| A | burnout | altos | 47 | 6 |
| A | burnout | eggtimer | 67 | 1 |
| A | burnout | perfectflite | 50 | 3 |
| A | burnout | rrc3 | 47 | 2 |
| A | burnout | rocketpy-bella-lui | 61 | 9 |
| A | burnout | rocketpy-calisto-getting-started-motor-at-minus-1.255 | 3 | 0 |
| A | burnout | rocketpy-juno-iii | 22 | 0 |
| A | burnout | rocketpy-ndrt-2020-nose-to-tail | 58 | 1 |
| A | burnout | rocketpy-valetudo | 67 | 2 |
| B | top acceleration | altos | 79 | 3 |
| B | top acceleration | imu-500hz | 108 | 0 |
| B | top acceleration | rocketpy-bella-lui | 17 | 1 |
| B | top acceleration | rocketpy-calisto-getting-started-motor-at-minus-1.255 | 24 | 0 |
| B | top acceleration | rocketpy-calisto-tests-motor-at-minus-1.373 | 20 | 0 |
| B | top acceleration | rocketpy-cavour | 27 | 1 |
| B | top acceleration | rocketpy-genesis | 20 | 0 |
| B | top acceleration | rocketpy-juno-iii | 20 | 0 |
| B | top acceleration | rocketpy-lince | 16 | 0 |
| B | top acceleration | rocketpy-ndrt-2020-nose-to-tail | 14 | 1 |
| B | top acceleration | rocketpy-prometheus-2022-generic-motor | 16 | 0 |
| B | top acceleration | rocketpy-valetudo | 13 | 0 |
| B | burnout | altos | 39 | 2 |
| B | burnout | eggtimer | 69 | 2 |
| B | burnout | perfectflite | 42 | 1 |
| B | burnout | rrc3 | 65 | 2 |
| B | burnout | rocketpy-bella-lui | 63 | 6 |
| B | burnout | rocketpy-calisto-getting-started-motor-at-minus-1.255 | 4 | 0 |
| B | burnout | rocketpy-calisto-tests-motor-at-minus-1.373 | 3 | 0 |
| B | burnout | rocketpy-juno-iii | 32 | 0 |
| B | burnout | rocketpy-ndrt-2020-nose-to-tail | 43 | 1 |
| B | burnout | rocketpy-valetudo | 70 | 0 |

### The probes

Each interval narrowed to 0.8 of its width about its middle, widened to 1.25, and shifted down by one stated standard error (its width over 2 × 1.645): below / inside / above. Each must fail the test.

| Set | Reading | narrowed to 0.8 | widened to 1.25 | shifted down one standard error |
|---|---|---:|---:|---:|
| A | liftoff | 64 / 628 / 128, fails | 9 / 798 / 13, fails | 2 / 472 / 346, fails |
| A | apogee height | 116 / 592 / 112, fails | 0 / 820 / 0, fails | 0 / 537 / 283, fails |
| A | apogee time | 69 / 678 / 73, fails | 5 / 802 / 13, fails | 3 / 677 / 140, fails |
| A | top speed | 23 / 235 / 28, fails | 3 / 277 / 6, fails | 0 / 213 / 73, fails |
| A | landing | 57 / 658 / 105, fails | 33 / 783 / 4, fails | 16 / 398 / 406, fails |
| A | flight time | 103 / 662 / 55, fails | 13 / 800 / 7, fails | 3 / 642 / 175, fails |
| A | descent rate | 93 / 635 / 92, fails | 0 / 818 / 2, fails | 0 / 563 / 257, fails |
| A | top acceleration | 23 / 292 / 41, fails | 1 / 350 / 5, fails | 0 / 258 / 98, fails |
| A | burnout | 22 / 257 / 28, fails | 4 / 303 / 0, fails | 1 / 148 / 158, fails |
| A | drogue rate | 65 / 311 / 52, fails | 0 / 428 / 0, fails | 0 / 286 / 142, fails |
| A | main opening | 68 / 300 / 60, fails | 7 / 415 / 6, fails | 1 / 332 / 95, fails |
| A | main rate | 106 / 612 / 102, fails | 0 / 820 / 0, fails | 0 / 545 / 275, fails |
| B | liftoff | 80 / 657 / 108, fails | 26 / 807 / 12, fails | 10 / 474 / 361, fails |
| B | apogee height | 137 / 579 / 129, fails | 0 / 845 / 0, fails | 0 / 561 / 284, fails |
| B | apogee time | 75 / 698 / 72, fails | 5 / 821 / 19, fails | 0 / 691 / 154, fails |
| B | top speed | 33 / 226 / 29, fails | 3 / 278 / 7, fails | 0 / 207 / 81, fails |
| B | landing | 43 / 697 / 105, fails | 25 / 817 / 3, fails | 8 / 397 / 440, fails |
| B | flight time | 76 / 691 / 78, fails | 9 / 821 / 15, fails | 1 / 657 / 187, fails |
| B | descent rate | 114 / 624 / 107, fails | 0 / 842 / 3, fails | 0 / 580 / 265, fails |
| B | top acceleration | 31 / 303 / 34, fails | 1 / 360 / 7, fails | 0 / 275 / 93, fails |
| B | burnout | 33 / 249 / 43, fails | 13 / 309 / 3, fails | 1 / 160 / 164, fails |
| B | drogue rate | 78 / 299 / 59, fails | 0 / 436 / 0, fails | 0 / 291 / 145, fails |
| B | main opening | 56 / 314 / 66, fails | 6 / 428 / 2, fails | 2 / 334 / 100, fails |
| B | main rate | 118 / 612 / 115, fails | 0 / 844 / 1, fails | 0 / 568 / 277, fails |

### Each reading's error side

Each reading's mean error, the reading less the truth, over the readings compared, with the largest error's size and the share of truths above the interval (ADR-257 §2). For the apogee's height, the top speed, the top acceleration, the mean descent rate and each canopy's, a reading too low is the flattering side: a waiver's height, a fin's margin (the top speed is vertical), the load the airframe took, a descent gentler than it was. The share of truths above the interval is that side's test, and the shifted-down probe its mutation probe; the times have none here. The mean is given at the figures of the largest error, the digits every platform shares, and with its sign: +0 is a mean too small for those figures that isn't below zero.

| Set | Reading | Flattering side | Mean error | Largest error | Truths above |
|---|---|---|---:|---:|---:|
| A | liftoff | none | +0.243 s | 0.471 s | 6.83% |
| A | apogee height | low | +1 m | 237 m | 5.49% |
| A | apogee time | none | +0.006 s | 0.481 s | 5% |
| A | top speed | low | +1.3 m/s | 20.4 m/s | 5.24% |
| A | landing | none | -0.37 s | 1.33 s | 4.39% |
| A | flight time | none | -0.62 s | 1.56 s | 4.02% |
| A | descent rate | low | -0.01 m/s | 6.72 m/s | 5.24% |
| A | top acceleration | low | -0 m/s² | 14.3 m/s² | 6.18% |
| A | burnout | none | -0.0154 s | 0.0893 s | 3.58% |
| A | drogue rate | low | +0.02 m/s | 1.5 m/s | 3.97% |
| A | main opening | none | +0.42 s | 0.767 s | 6.78% |
| A | main rate | low | -0 m/s | 5.76 m/s | 4.76% |
| B | liftoff | none | +0.247 s | 0.554 s | 6.39% |
| B | apogee height | low | +0 m | 235 m | 5.56% |
| B | apogee time | none | +0.006 s | 0.636 s | 5.09% |
| B | top speed | low | +1.3 m/s | 26.8 m/s | 5.9% |
| B | landing | none | -0.37 s | 1.17 s | 3.55% |
| B | flight time | none | -0.62 s | 1.5 s | 4.38% |
| B | descent rate | low | -0.01 m/s | 6.61 m/s | 5.8% |
| B | top acceleration | low | +0.4 m/s² | 15.7 m/s² | 5.43% |
| B | burnout | none | -0.016 s | 0.114 s | 5.85% |
| B | drogue rate | low | -0 m/s | 1.5 m/s | 4.82% |
| B | main opening | none | +0.413 s | 0.921 s | 5.28% |
| B | main rate | low | +0.01 m/s | 5.86 m/s | 5.44% |

### By design

Below / inside / above, and in bold where that design's counts alone would fail the test. The test is on each set as a whole, so a reading can hold on the set and miss on a design.

Set A:

| Design | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 2 / 72 / 2 | 2 / 73 / 1 | 2 / 72 / 2 | 1 / 75 / 0 | 0 / 69 / 7 | 0 / 67 / 9 | **0 / 76 / 0** | 0 / 39 / 0 | 0 / 15 / 0 | none | none | 2 / 73 / 1 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 0 / 80 / 2 | 8 / 72 / 2 | 5 / 69 / 8 | 0 / 3 / 1 | **0 / 82 / 0** | 3 / 79 / 0 | 9 / 71 / 2 | 4 / 28 / 2 | 0 / 34 / 0 | 8 / 72 / 2 | **0 / 82 / 0** | 5 / 75 / 2 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 0 / 75 / 7 | 2 / 76 / 4 | 3 / 76 / 3 | 0 / 0 / 2 | 0 / 81 / 1 | 4 / 78 / 0 | 2 / 77 / 3 | 0 / 34 / 3 | 0 / 37 / 0 | 2 / 77 / 3 | 1 / 81 / 0 | 2 / 78 / 2 |
| rocketpy-cavour | **0 / 64 / 21** | 7 / 72 / 6 | 10 / 67 / 8 | none | **48 / 37 / 0** | **27 / 58 / 0** | 1 / 80 / 4 | 3 / 29 / 1 | 2 / 27 / 4 | none | none | 7 / 71 / 7 |
| rocketpy-genesis | 0 / 77 / 12 | 8 / 76 / 5 | 4 / 82 / 3 | none | 0 / 87 / 2 | 1 / 88 / 0 | 10 / 71 / 8 | 2 / 36 / 1 | 2 / 37 / 0 | 8 / 76 / 5 | **0 / 60 / 29** | 8 / 77 / 4 |
| rocketpy-juno-iii | **22 / 54 / 0** | 3 / 65 / 8 | 3 / 70 / 3 | 2 / 23 / 5 | 0 / 74 / 2 | 0 / 66 / 10 | 4 / 64 / 8 | 1 / 30 / 0 | 0 / 24 / 0 | none | none | 4 / 64 / 8 |
| rocketpy-lince | 0 / 65 / 8 | 9 / 56 / 8 | 5 / 66 / 2 | none | **0 / 73 / 0** | **14 / 59 / 0** | **11 / 51 / 11** | 1 / 29 / 3 | 1 / 26 / 6 | none | none | **9 / 54 / 10** |
| rocketpy-ndrt-2020-nose-to-tail | 0 / 88 / 4 | 4 / 83 / 5 | 3 / 85 / 4 | 0 / 91 / 1 | **0 / 72 / 20** | 0 / 90 / 2 | **0 / 92 / 0** | 1 / 26 / 7 | 0 / 33 / 1 | 3 / 86 / 3 | 12 / 80 / 0 | **0 / 92 / 0** |
| rocketpy-prometheus-2022-generic-motor | 1 / 82 / 0 | 8 / 70 / 5 | 3 / 74 / 6 | none | **0 / 83 / 0** | 2 / 81 / 0 | 9 / 67 / 7 | 0 / 38 / 5 | 5 / 38 / 0 | 9 / 70 / 4 | 11 / 72 / 0 | 1 / 80 / 2 |
| rocketpy-valetudo | 10 / 72 / 0 | 4 / 77 / 1 | 1 / 79 / 2 | 8 / 68 / 6 | 0 / 78 / 4 | 0 / 70 / 12 | **0 / 82 / 0** | 0 / 33 / 0 | 0 / 15 / 0 | none | none | 4 / 75 / 3 |

Set B:

| Design | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 9 / 77 / 1 | 3 / 83 / 1 | 2 / 85 / 0 | 0 / 82 / 5 | 0 / 79 / 8 | 0 / 76 / 11 | **0 / 87 / 0** | 1 / 40 / 0 | 0 / 24 / 0 | none | none | 4 / 81 / 2 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 0 / 81 / 10 | 5 / 81 / 5 | 5 / 81 / 5 | 0 / 2 / 3 | **0 / 91 / 0** | 3 / 88 / 0 | 5 / 82 / 4 | 2 / 39 / 5 | 0 / 45 / 1 | 5 / 81 / 5 | 0 / 90 / 1 | 5 / 82 / 4 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 0 / 94 / 8 | 3 / 94 / 5 | 8 / 90 / 4 | 0 / 4 / 2 | **0 / 102 / 0** | **1 / 101 / 0** | 7 / 92 / 3 | 2 / 35 / 4 | 0 / 41 / 0 | 3 / 96 / 3 | 2 / 100 / 0 | 2 / 96 / 4 |
| rocketpy-cavour | **0 / 64 / 14** | 2 / 71 / 5 | 1 / 69 / 8 | none | **35 / 43 / 0** | **17 / 61 / 0** | 1 / 72 / 5 | 4 / 38 / 1 | **9 / 29 / 5** | none | none | 3 / 68 / 7 |
| rocketpy-genesis | 0 / 85 / 7 | 5 / 85 / 2 | 4 / 82 / 6 | none | 0 / 91 / 1 | **0 / 92 / 0** | 8 / 80 / 4 | 3 / 33 / 3 | 7 / 32 / 0 | 5 / 86 / 1 | **0 / 70 / 22** | 5 / 84 / 3 |
| rocketpy-juno-iii | **29 / 55 / 0** | 6 / 71 / 7 | 6 / 72 / 6 | 2 / 31 / 6 | 0 / 81 / 3 | **0 / 69 / 15** | 7 / 65 / 12 | 0 / 36 / 2 | 0 / 26 / 0 | none | none | 6 / 66 / 12 |
| rocketpy-lince | 0 / 66 / 11 | 2 / 68 / 7 | 4 / 69 / 4 | none | 0 / 76 / 1 | **12 / 65 / 0** | **5 / 59 / 13** | 1 / 28 / 3 | **4 / 15 / 13** | none | none | 4 / 64 / 9 |
| rocketpy-ndrt-2020-nose-to-tail | 0 / 65 / 3 | 5 / 57 / 6 | 3 / 63 / 2 | 0 / 68 / 0 | **0 / 54 / 14** | 0 / 68 / 0 | 0 / 68 / 0 | 4 / 20 / 1 | 0 / 25 / 0 | 6 / 56 / 6 | 4 / 64 / 0 | 0 / 68 / 0 |
| rocketpy-prometheus-2022-generic-motor | 1 / 82 / 0 | 3 / 73 / 7 | 6 / 73 / 4 | none | **0 / 83 / 0** | 1 / 82 / 0 | 6 / 69 / 8 | 1 / 34 / 1 | 5 / 31 / 0 | 4 / 73 / 6 | 10 / 73 / 0 | 1 / 80 / 2 |
| rocketpy-valetudo | **13 / 70 / 0** | 5 / 76 / 2 | 4 / 75 / 4 | 6 / 76 / 1 | 0 / 80 / 3 | 0 / 72 / 11 | **0 / 83 / 0** | 0 / 27 / 0 | 0 / 13 / 0 | none | none | 8 / 72 / 3 |

### By logger and by the day's air

Below / inside / above, and in bold where that group's counts alone would fail the test. The test is on each set as a whole; these groups show where its misses fall. A barometric height is off by about the day's offset from the standard atmosphere over its temperature, so the misses of the height, the top speed and the rates of descent gather on the coldest and warmest days: a warm day reads low, and its truth lies above the interval.

#### By logger

Set A:

| Logger | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| perfectflite | **0 / 126 / 18** | 11 / 124 / 9 | 7 / 136 / 1 | 1 / 45 / 4 | 13 / 127 / 4 | 11 / 130 / 3 | 8 / 131 / 5 | none | none | 6 / 58 / 2 | 1 / 62 / 3 | 10 / 128 / 6 |
| rrc3 | 1 / 125 / 13 | 8 / 124 / 7 | 6 / 129 / 4 | 2 / 43 / 2 | 9 / 123 / 7 | 4 / 132 / 3 | 8 / 123 / 8 | none | none | 6 / 72 / 3 | 2 / 74 / 5 | 6 / 127 / 6 |
| eggtimer | **3 / 155 / 23** | 15 / 158 / 8 | 20 / 157 / 4 | 3 / 60 / 4 | 10 / 166 / 5 | 13 / 166 / 2 | 8 / 166 / 7 | none | none | 6 / 85 / 3 | 5 / 85 / 4 | 9 / 163 / 9 |
| altos | 17 / 166 / 2 | 11 / 162 / 12 | **2 / 152 / 31** | 3 / 62 / 2 | 16 / 167 / 2 | 19 / 165 / 1 | 12 / 160 / 13 | **12 / 151 / 22** | 0 / 126 / 10 | 6 / 80 / 3 | 6 / 72 / 11 | 9 / 166 / 10 |
| imu-500hz | **14 / 157 / 0** | 10 / 152 / 9 | **4 / 166 / 1** | 2 / 50 / 3 | **0 / 153 / 18** | **4 / 143 / 24** | 10 / 151 / 10 | **0 / 171 / 0** | 10 / 160 / 1 | 6 / 86 / 6 | 10 / 82 / 6 | 8 / 155 / 8 |

Set B:

| Logger | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| perfectflite | 3 / 118 / 11 | 5 / 121 / 6 | 9 / 117 / 6 | 0 / 38 / 4 | 8 / 122 / 2 | 8 / 123 / 1 | 5 / 121 / 6 | none | none | 4 / 67 / 4 | 3 / 69 / 3 | 4 / 122 / 6 |
| rrc3 | 6 / 153 / 17 | 5 / 163 / 8 | 7 / 166 / 3 | 2 / 61 / 2 | 8 / 159 / 9 | 3 / 167 / 6 | 6 / 161 / 9 | none | none | 2 / 82 / 6 | 0 / 88 / 2 | 6 / 163 / 7 |
| eggtimer | **3 / 143 / 23** | 13 / 145 / 11 | **24 / 140 / 5** | 2 / 63 / 4 | 7 / 159 / 3 | 9 / 159 / 1 | 10 / 150 / 9 | none | none | 8 / 72 / 4 | 4 / 76 / 4 | 10 / 151 / 8 |
| altos | **23 / 160 / 3** | 4 / 169 / 13 | **2 / 156 / 28** | 3 / 50 / 4 | 12 / 172 / 2 | 12 / 172 / 2 | 7 / 161 / 18 | **18 / 148 / 20** | **0 / 125 / 18** | 2 / 85 / 4 | 5 / 79 / 7 | 7 / 162 / 17 |
| imu-500hz | **17 / 165 / 0** | 12 / 161 / 9 | **1 / 180 / 1** | 1 / 51 / 3 | **0 / 168 / 14** | **2 / 153 / 27** | 11 / 164 / 7 | **0 / 182 / 0** | **25 / 156 / 1** | 7 / 86 / 3 | 4 / 85 / 7 | 11 / 163 / 8 |

#### By the day's air

Set A:

| The day's air | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| colder than −10 K | 3 / 115 / 14 | **55 / 77 / 0** | 7 / 116 / 9 | **10 / 24 / 0** | 9 / 118 / 5 | 10 / 117 / 5 | **46 / 86 / 0** | 1 / 48 / 3 | 3 / 39 / 3 | **30 / 42 / 0** | 1 / 65 / 6 | **42 / 90 / 0** |
| −10 to +10 K | 27 / 489 / 35 | **0 / 551 / 0** | 24 / 499 / 28 | **1 / 194 / 0** | 32 / 497 / 22 | 34 / 495 / 22 | **0 / 551 / 0** | 10 / 217 / 14 | 5 / 193 / 6 | **0 / 287 / 0** | 16 / 255 / 16 | **0 / 551 / 0** |
| warmer than +10 K | 5 / 125 / 7 | **0 / 92 / 45** | 8 / 125 / 4 | **0 / 42 / 15** | 7 / 121 / 9 | 7 / 124 / 6 | **0 / 94 / 43** | 1 / 57 / 5 | 2 / 54 / 2 | **0 / 52 / 17** | 7 / 55 / 7 | **0 / 98 / 39** |

Set B:

| The day's air | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| colder than −10 K | 14 / 140 / 9 | **39 / 124 / 0** | 12 / 145 / 6 | 6 / 46 / 0 | 8 / 148 / 7 | 5 / 149 / 9 | **39 / 124 / 0** | 3 / 65 / 4 | 5 / 56 / 2 | **23 / 65 / 0** | 4 / 82 / 2 | **38 / 125 / 0** |
| −10 to +10 K | 30 / 457 / 39 | **0 / 526 / 0** | 24 / 469 / 33 | **2 / 165 / 0** | 21 / 487 / 18 | 20 / 485 / 21 | **0 / 526 / 0** | 12 / 205 / 11 | 15 / 174 / 11 | **0 / 268 / 0** | 8 / 243 / 17 | **0 / 526 / 0** |
| warmer than +10 K | 8 / 142 / 6 | **0 / 109 / 47** | 7 / 145 / 4 | **0 / 52 / 17** | 6 / 145 / 5 | 9 / 140 / 7 | **0 / 107 / 49** | 3 / 60 / 5 | 5 / 51 / 6 | **0 / 59 / 21** | 4 / 72 / 4 | **0 / 110 / 46** |

### With the day's air given

When the flyer gives the pad's temperature, `hpr_flightdata::readings::known_air` corrects the apogee height, the top speed and the mean descent rate for it: the log's heights above the pad times the pad's temperature over the standard atmosphere's at the pad's pressure altitude, exact for air that keeps the standard's lapse, as the synthetic flights' does (ADR-409). The pad's pressure altitude comes from the log's pressure, or, for a logger that writes heights alone, from the pad's pressure the flyer gives. Each flight's given air is drawn on a stream of its own: the pad's true temperature off by the thermometer's ±2 K, evenly, and, where the log has no pressure, the pad's pressure off by ±1 hPa. The real air doesn't keep the standard's lapse, so the flight's corrected apogee height and descent rate are then moved by the share that leaves on a height at its apogee, drawn for the band of its day's offset at the pad (the pad's true temperature less the standard's at the pad's pressure altitude, as the soundings' bands are taken) from the percentiles of that error on IGRA's soundings at nine US stations, afternoon and late morning equally (`docs/research/known-air-height-error.md`): on cold days it reads low, on warm afternoons high. Its corrected top speed is moved by the share the same soundings leave on a speed at the height the top speed is flown at, drawn at the same probability (`docs/research/known-air-speed-error.md`): at the pad it reads low. Each band of the day's offset has its own shares, fitted on the calibration set's flights of that band as the others are, of the reading's bound scaled as the reading is. One end is taken farther out: on days colder than −10 K the apogee height's and the descent rate's 5% share, past which the truth lies above the interval, the flattering side. It is the 8th lowest of the band's 283 shares, Wilks's rank for a one-sided 95/95 bound, where the split-conformal rank, which every other end takes of its own band's shares, would be the 14th (ADR-416, #1786). With 95% confidence over the flights fitted, no more than 5% of truths lie above the interval on synthetic days drawn as that band's are. Sets A and B prompted the rank, so their counts below are not an independent test of it. The flyer's thermometer, with 0.1 K more for the pad's pressure altitude, can put a day within 2.1 K of a band's edge on either side of it. There the library takes the lower of the two bands' 5% shares and the higher of their 95% shares (#1786), so its interval holds what the day's own band's would. A reading **holds** when the test above passes on the set as a whole and on each band of the day's offset at the pad, the bands the tables below count by; its probes must fail on sets A and B together (below). A top speed whose correction reaches 227.7 m/s is withheld, as the reading itself would be.

| Reading | The day's air | Readings fitted | 5% share | 95% share |
|---|---|---:|---:|---:|
| apogee height | colder than −10 K | 283 | -0.956 | 0.111 |
| apogee height | −10 to +10 K | 1095 | -0.375 | 0.239 |
| apogee height | warmer than +10 K | 260 | -0.0979 | 0.334 |
| top speed | colder than −10 K | 81 | -0.0537 | 0.179 |
| top speed | −10 to +10 K | 384 | -0.0486 | 0.16 |
| top speed | warmer than +10 K | 96 | -0.055 | 0.192 |
| descent rate | colder than −10 K | 283 | -0.764 | 0.0895 |
| descent rate | −10 to +10 K | 1095 | -0.295 | 0.195 |
| descent rate | warmer than +10 K | 260 | -0.0634 | 0.275 |

Below / inside / above, and in bold where a band's counts fail the test.

| Set | Reading | Compared | Below / inside / above | colder than −10 K | −10 to +10 K | warmer than +10 K | Withheld | Result |
|---|---|---:|---:|---:|---:|---:|---:|---|
| A | apogee height | 820 | 29 / 759 / 32 | 0 / 126 / 6 | 20 / 511 / 23 | 9 / 122 / 3 | 180 | holds |
| A | top speed | 269 | 8 / 251 / 10 | 0 / 33 / 1 | 8 / 173 / 9 | 0 / 45 / 0 | 731 | holds |
| A | descent rate | 820 | 30 / 759 / 31 | 0 / 127 / 5 | 21 / 511 / 22 | 9 / 121 / 4 | 180 | holds |
| B | apogee height | 845 | 33 / 777 / 35 | 3 / 151 / 6 | 21 / 488 / 26 | 9 / 138 / 3 | 155 | holds |
| B | top speed | 270 | 6 / 254 / 10 | 0 / 48 / 2 | 4 / 152 / 7 | 2 / 54 / 1 | 730 | holds |
| B | descent rate | 845 | 29 / 784 / 32 | 2 / 151 / 7 | 21 / 491 / 23 | 6 / 142 / 2 | 155 | holds |

Truths above the interval on sets A and B together, of the readings compared, by the day's air: the flattering side, where the corrected reading is low. None may pass 1 in 20 (ADR-416).

| Reading | colder than −10 K | −10 to +10 K | warmer than +10 K |
|---|---:|---:|---:|
| apogee height | 12 of 292, 4.11% | 49 of 1089, 4.5% | 6 of 284, 2.11% |
| top speed | 3 of 84, 3.57% | 16 of 353, 4.53% | 1 of 102, 0.98% |
| descent rate | 12 of 292, 4.11% | 45 of 1089, 4.13% | 6 of 284, 2.11% |

The probes on sets A and B together, their counts summed: a set's top speeds number under 300, too few for the test to tell an interval narrowed to 0.8 from its own. ADR-409 takes ADR-257's remedy for a coverage test a correct implementation fails, the flights doubled on a second seed fixed the same way, which set B is, to these probes. Each must fail the test. Below / inside / above.

| Reading | narrowed to 0.8 | widened to 1.25 | shifted down one standard error |
|---|---:|---:|---:|
| apogee height | 191 / 1356 / 118, fails | 9 / 1626 / 30, fails | 0 / 1351 / 314, fails |
| top speed | 36 / 458 / 45, fails | 9 / 520 / 10, fails | 0 / 383 / 156, fails |
| descent rate | 199 / 1357 / 109, fails | 10 / 1627 / 28, fails | 0 / 1387 / 278, fails |
