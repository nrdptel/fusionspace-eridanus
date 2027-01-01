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
| Apogee above the pad, m | 469 / 2830 / 4310 | 408 / 2760 / 4600 | 436 / 2780 / 4620 |
| Top Mach number | 0.279 / 0.749 / 1.11 | 0.269 / 0.735 / 1.14 | 0.269 / 0.744 / 1.14 |
| Top vertical speed, m/s | 90.1 / 245 / 362 | 82.7 / 244 / 370 | 84.4 / 245 / 371 |
| Liftoff to landing, s | 36 / 168 / 607 | 31.9 / 159 / 616 | 33.1 / 168 / 604 |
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
| imu-500hz | 38, 0.386 | 38, 0.673 | 38, 0.493 | 14, 0.271 | 38, 0.393 | 38, 0.357 | 38, 0.546 |
| 500 Hz, altitude, no step | 171, 0.493 | 171, 0.705 | 171, 0.387 | 54, 0.296 | 170, 0.402 | 170, 0.43 | 170, 0.578 |
| 500 Hz, altitude in 0.3048 m steps | 171, 0.476 | 171, 0.703 | 171, 0.486 | 54, 0.296 | 171, 0.404 | 171, 0.426 | 171, 0.571 |
| 500 Hz, altitude in 10 m steps | 171, 0.526 | 171, 0.645 | 171, 0.249 | 54, 0.372 | 171, 0.431 | 171, 0.458 | 171, 0.467 |
| 500 Hz, pressure alone in 1 Pa steps | 171, 0.487 | 171, 0.704 | 171, 0.597 | 54, 0.296 | 171, 0.409 | 171, 0.436 | 171, 0.576 |
| 500 Hz, pressure alone in 10 Pa steps | 171, 0.469 | 171, 0.7 | 171, 0.618 | 54, 0.297 | 171, 0.476 | 171, 0.46 | 171, 0.587 |
| 500 Hz, pressure alone in 100 Pa steps | 171, 0.442 | 171, 0.648 | 171, 0.283 | 54, 0.327 | 171, 0.549 | 171, 0.462 | 171, 0.472 |
| 100 Hz, altitude, no step | 171, 0.492 | 171, 0.704 | 171, 0.44 | 54, 0.326 | 171, 0.451 | 171, 0.399 | 171, 0.586 |
| 100 Hz, altitude in 0.3048 m steps | 171, 0.473 | 171, 0.703 | 171, 0.567 | 54, 0.334 | 171, 0.43 | 171, 0.388 | 171, 0.578 |
| 100 Hz, altitude in 10 m steps | 171, 0.519 | 171, 0.645 | 171, 0.317 | 54, 0.353 | 171, 0.433 | 171, 0.459 | 171, 0.462 |
| 100 Hz, pressure alone in 1 Pa steps | 171, 0.484 | 171, 0.704 | 171, 0.421 | 54, 0.327 | 171, 0.444 | 171, 0.391 | 171, 0.581 |
| 100 Hz, pressure alone in 10 Pa steps | 171, 0.487 | 171, 0.7 | 171, 0.419 | 54, 0.335 | 171, 0.407 | 171, 0.412 | 171, 0.578 |
| 100 Hz, pressure alone in 100 Pa steps | 171, 0.427 | 171, 0.648 | 171, 0.588 | 53, 0.378 | 171, 0.538 | 171, 0.488 | 171, 0.47 |
| 20 Hz, altitude, no step | 171, 0.463 | 171, 0.71 | 171, 0.579 | 54, 0.353 | 170, 0.386 | 170, 0.354 | 170, 0.58 |
| 20 Hz, altitude in 0.3048 m steps | 171, 0.435 | 171, 0.708 | 171, 0.32 | 54, 0.354 | 171, 0.371 | 171, 0.344 | 171, 0.576 |
| 20 Hz, altitude in 10 m steps | 171, 0.494 | 171, 0.67 | 171, 0.482 | 52, 0.496 | 171, 0.425 | 171, 0.421 | 171, 0.466 |
| 20 Hz, pressure alone in 1 Pa steps | 171, 0.454 | 171, 0.71 | 171, 0.569 | 54, 0.355 | 171, 0.372 | 171, 0.348 | 171, 0.578 |
| 20 Hz, pressure alone in 10 Pa steps | 171, 0.411 | 171, 0.702 | 171, 0.653 | 54, 0.328 | 171, 0.406 | 171, 0.377 | 171, 0.573 |
| 20 Hz, pressure alone in 100 Pa steps | 171, 0.42 | 171, 0.648 | 171, 0.562 | 53, 0.547 | 171, 0.496 | 171, 0.442 | 171, 0.47 |
| 5 Hz, altitude, no step | 171, 0.327 | 171, 0.708 | 171, 0.548 | 0 | 170, 0.408 | 170, 0.295 | 170, 0.577 |
| 5 Hz, altitude in 0.3048 m steps | 171, 0.312 | 171, 0.706 | 171, 0.527 | 0 | 170, 0.405 | 170, 0.281 | 170, 0.57 |
| 5 Hz, altitude in 10 m steps | 171, 0.439 | 171, 0.669 | 171, 0.29 | 0 | 171, 0.408 | 171, 0.372 | 171, 0.46 |
| 5 Hz, pressure alone in 1 Pa steps | 171, 0.322 | 171, 0.707 | 171, 0.539 | 0 | 170, 0.407 | 170, 0.292 | 170, 0.575 |
| 5 Hz, pressure alone in 10 Pa steps | 171, 0.322 | 171, 0.7 | 171, 0.689 | 0 | 171, 0.399 | 171, 0.28 | 171, 0.558 |
| 5 Hz, pressure alone in 100 Pa steps | 171, 0.371 | 171, 0.646 | 171, 0.216 | 0 | 171, 0.5 | 171, 0.417 | 171, 0.487 |
| 1 Hz, altitude, no step | 158, 0.298 | 171, 0.694 | 171, 0.366 | 0 | 171, 0.441 | 158, 0.257 | 171, 0.512 |
| 1 Hz, altitude in 0.3048 m steps | 159, 0.284 | 171, 0.692 | 171, 0.358 | 0 | 171, 0.44 | 159, 0.252 | 171, 0.512 |
| 1 Hz, altitude in 10 m steps | 168, 0.195 | 171, 0.619 | 171, 0.248 | 0 | 171, 0.415 | 168, 0.295 | 171, 0.443 |
| 1 Hz, pressure alone in 1 Pa steps | 133, 0.288 | 133, 0.693 | 133, 0.362 | 0 | 133, 0.428 | 133, 0.256 | 133, 0.51 |
| 1 Hz, pressure alone in 10 Pa steps | 135, 0.274 | 135, 0.676 | 135, 0.334 | 0 | 135, 0.42 | 135, 0.242 | 135, 0.491 |
| 1 Hz, pressure alone in 100 Pa steps | 139, 0.198 | 139, 0.609 | 139, 0.361 | 0 | 139, 0.394 | 139, 0.288 | 139, 0.45 |
| 0.5 Hz, altitude, no step | 88, 0.356 | 171, 0.607 | 171, 0.422 | 0 | 152, 0.349 | 79, 0.249 | 152, 0.392 |
| 0.5 Hz, altitude in 0.3048 m steps | 88, 0.316 | 171, 0.605 | 171, 0.415 | 0 | 153, 0.349 | 79, 0.244 | 153, 0.39 |
| 0.5 Hz, altitude in 10 m steps | 94, 0.249 | 170, 0.566 | 170, 0.312 | 0 | 168, 0.326 | 93, 0.197 | 168, 0.334 |
| 0.5 Hz, pressure alone in 1 Pa steps | 55, 0.307 | 55, 0.607 | 55, 0.421 | 0 | 50, 0.349 | 50, 0.248 | 50, 0.38 |
| 0.5 Hz, pressure alone in 10 Pa steps | 56, 0.308 | 56, 0.598 | 56, 0.385 | 0 | 52, 0.348 | 52, 0.235 | 52, 0.37 |
| 0.5 Hz, pressure alone in 100 Pa steps | 59, 0.201 | 59, 0.531 | 59, 0.238 | 0 | 58, 0.327 | 58, 0.168 | 58, 0.279 |
| its accelerometer at 500 Hz | 62, 0.467 | 71, 0.684 | 71, 0.571 | 23, 0.327 | 71, 0.539 | 62, 0.357 | 71, 0.578 |
| its accelerometer at 100 Hz | 62, 0.467 | 71, 0.684 | 71, 0.571 | 23, 0.327 | 71, 0.539 | 62, 0.357 | 71, 0.578 |
| its accelerometer at 20 Hz | 62, 0.467 | 71, 0.684 | 71, 0.571 | 23, 0.327 | 71, 0.539 | 62, 0.357 | 71, 0.578 |
| its accelerometer set to ±8 g | 38, 0.386 | 38, 0.673 | 38, 0.493 | 14, 0.271 | 38, 0.393 | 38, 0.357 | 38, 0.546 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | 171, 0.309 | 171, 0.681 | 171, 0.32 | 54, 0.354 | 171, 0.225 | 171, 0.248 | 171, 0.531 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | 49, 0.183 | 171, 0.648 | 171, 0.32 | 54, 0.354 | 171, 0.172 | 49, 0.143 | 171, 0.471 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | 0 | 171, 0.648 | 171, 0.32 | 54, 0.354 | 171, 0.172 | 0 | 171, 0.471 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | 171, 0.274 | 171, 0.667 | 171, 0.653 | 54, 0.328 | 171, 0.194 | 171, 0.227 | 171, 0.512 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | 18, 0.143 | 18, 0.525 | 18, 0.353 | 5, 0.261 | 18, 0.0961 | 18, 0.12 | 18, 0.307 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | 1, 0.142 | 1, 0.462 | 1, 0.135 | 0 | 1, 0.0613 | 1, 0.0955 | 1, 0.235 |
| altos | 24, 0.467 | 33, 0.684 | 33, 0.571 | 9, 0.327 | 33, 0.539 | 24, 0.304 | 33, 0.578 |
| its own, with an 18.5 kPa dip for 0.1 s | 90, 0.467 | 153, 0.712 | 153, 0.571 | 54, 0.327 | 153, 0.393 | 90, 0.382 | 153, 0.578 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | 90, 0.467 | 65, 0.684 | 65, 0.571 | 23, 0.296 | 65, 0.317 | 32, 0.304 | 65, 0.579 |
| its own, with 821 m up in 1.1 s and back | 90, 0.467 | 0 | 0 | 0 | 0 | 0 | 0 |
| gnss-tracker | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| eggtimer | 15, 0.442 | 39, 0.68 | 39, 0.447 | 14, 0.296 | 39, 0.454 | 15, 0.195 | 39, 0.509 |
| perfectflite | 26, 0.465 | 31, 0.709 | 31, 0.298 | 10, 0.314 | 31, 0.335 | 26, 0.382 | 31, 0.573 |
| rrc3 | 0 | 30, 0.591 | 30, 0.416 | 7, 0.193 | 30, 0.243 | 0 | 30, 0.492 |

### The accelerometer's readings and the canopies'

| Log | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|
| imu-500hz | 38, 0.282 | 38, 0.0861 | 16, 0.642 | 16, 0.553 | 38, 0.62 |
| 500 Hz, altitude, no step | 0 | 54, 0.0424 | 87, 0.672 | 87, 0.621 | 170, 0.685 |
| 500 Hz, altitude in 0.3048 m steps | 0 | 54, 0.0471 | 87, 0.669 | 87, 0.622 | 171, 0.683 |
| 500 Hz, altitude in 10 m steps | 0 | 54, 0.0566 | 87, 0.604 | 87, 0.565 | 171, 0.673 |
| 500 Hz, pressure alone in 1 Pa steps | 0 | 54, 0.0424 | 87, 0.672 | 87, 0.621 | 171, 0.684 |
| 500 Hz, pressure alone in 10 Pa steps | 0 | 54, 0.044 | 87, 0.661 | 87, 0.628 | 171, 0.676 |
| 500 Hz, pressure alone in 100 Pa steps | 0 | 54, 0.0989 | 87, 0.617 | 87, 0.552 | 171, 0.625 |
| 100 Hz, altitude, no step | 0 | 54, 0.0115 | 87, 0.673 | 87, 0.627 | 171, 0.682 |
| 100 Hz, altitude in 0.3048 m steps | 0 | 54, 0.0115 | 87, 0.671 | 87, 0.626 | 171, 0.678 |
| 100 Hz, altitude in 10 m steps | 0 | 54, 0.035 | 87, 0.604 | 87, 0.557 | 171, 0.635 |
| 100 Hz, pressure alone in 1 Pa steps | 0 | 54, 0.0115 | 87, 0.672 | 87, 0.639 | 171, 0.679 |
| 100 Hz, pressure alone in 10 Pa steps | 0 | 54, 0.0115 | 87, 0.666 | 87, 0.626 | 171, 0.672 |
| 100 Hz, pressure alone in 100 Pa steps | 0 | 53, 0.125 | 87, 0.616 | 87, 0.569 | 171, 0.625 |
| 20 Hz, altitude, no step | 0 | 54, 0.0677 | 87, 0.681 | 87, 0.627 | 170, 0.68 |
| 20 Hz, altitude in 0.3048 m steps | 0 | 54, 0.0677 | 87, 0.678 | 87, 0.631 | 171, 0.678 |
| 20 Hz, altitude in 10 m steps | 0 | 52, 0.366 | 87, 0.607 | 87, 0.562 | 171, 0.635 |
| 20 Hz, pressure alone in 1 Pa steps | 0 | 54, 0.0677 | 87, 0.68 | 87, 0.627 | 171, 0.68 |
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
| 1 Hz, altitude in 10 m steps | 0 | 0 | 76, 0.606 | 76, 0.643 | 96, 0.558 |
| 1 Hz, pressure alone in 1 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 1 Hz, pressure alone in 10 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 1 Hz, pressure alone in 100 Pa steps | 0 | 0 | 65, 0.595 | 65, 0.617 | 83, 0.57 |
| 0.5 Hz, altitude, no step | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, altitude in 0.3048 m steps | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, altitude in 10 m steps | 0 | 0 | 45, 0.487 | 45, 0.619 | 45, 0.519 |
| 0.5 Hz, pressure alone in 1 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, pressure alone in 10 Pa steps | 0 | 0 | 0 | 0 | 0 |
| 0.5 Hz, pressure alone in 100 Pa steps | 0 | 0 | 0 | 0 | 0 |
| its accelerometer at 500 Hz | 71, 0.521 | 71, 0.0861 | 36, 0.642 | 36, 0.614 | 71, 0.663 |
| its accelerometer at 100 Hz | 71, 0.622 | 69, 0.172 | 36, 0.642 | 36, 0.614 | 71, 0.663 |
| its accelerometer at 20 Hz | 71, 0.58 | 70, 0.262 | 36, 0.642 | 36, 0.614 | 71, 0.663 |
| its accelerometer set to ±8 g | 38, 0.283 | 38, 0.186 | 16, 0.642 | 16, 0.553 | 38, 0.62 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | 0 | 54, 0.0677 | 87, 0.678 | 87, 0.633 | 171, 0.679 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | 0 | 54, 0.0677 | 87, 0.678 | 87, 0.631 | 171, 0.678 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | 0 | 54, 0.0677 | 87, 0.678 | 87, 0.631 | 171, 0.678 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.3 s before liftoff | 0 | 54, 0.0677 | 87, 0.674 | 87, 0.636 | 171, 0.674 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.1 s after liftoff | 0 | 5, 0 | 4, 0.508 | 4, 0.509 | 18, 0.674 |
| 20 Hz, pressure alone in 10 Pa steps, from 0.5 s after liftoff, its zero first | 0 | 0 | 0 | 0 | 1, 0.679 |
| altos | 33, 0.622 | 31, 0.0682 | 20, 0.628 | 20, 0.614 | 33, 0.663 |
| its own, with an 18.5 kPa dip for 0.1 s | 63, 0.622 | 92, 0.0861 | 64, 0.682 | 64, 0.614 | 118, 0.679 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | 26, 0.591 | 39, 0.0682 | 18, 0.627 | 18, 0.614 | 30, 0.663 |
| its own, with 821 m up in 1.1 s and back | 0 | 0 | 0 | 0 | 0 |
| gnss-tracker | 0 | 0 | 0 | 0 | 0 |
| eggtimer | 0 | 14, 0 | 0 | 0 | 0 |
| perfectflite | 0 | 10, 0 | 11, 0.678 | 11, 0.519 | 31, 0.679 |
| rrc3 | 0 | 7, 0 | 17, 0.586 | 17, 0.529 | 30, 0.617 |

### Readings withheld

Each reading withheld, by reason; beside them, a drogue or a main's opening that the truth has none of, on a flight that came down under one canopy or none, as none to read.

| Log | Reading | Reason | Flights |
|---|---|---|---:|
| imu-500hz | top speed | `transonic` | 23 |
| imu-500hz | landing | `ends_before_landing` | 1 |
| imu-500hz | flight time | `ends_before_landing` | 1 |
| imu-500hz | descent rate | `ends_before_landing` | 1 |
| imu-500hz | drogue rate | `ends_before_landing` | 1 |
| imu-500hz | drogue rate | none to read | 21 |
| imu-500hz | main opening | `ends_before_landing` | 1 |
| imu-500hz | main opening | none to read | 21 |
| imu-500hz | main rate | `ends_before_landing` | 1 |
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
| 20 Hz, altitude in 0.3048 m steps | top speed | `transonic` | 116 |
| 20 Hz, altitude in 0.3048 m steps | landing | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | flight time | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | descent rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps | burnout | `transonic` | 116 |
| 20 Hz, altitude in 0.3048 m steps | drogue rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | drogue rate | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps | main opening | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps | main opening | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps | main rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 10 m steps | top speed | `transonic` | 118 |
| 20 Hz, altitude in 10 m steps | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 10 m steps | burnout | `transonic` | 118 |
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
| its accelerometer at 500 Hz | liftoff | `short_pad` | 9 |
| its accelerometer at 500 Hz | top speed | `transonic` | 48 |
| its accelerometer at 500 Hz | flight time | `short_pad` | 9 |
| its accelerometer at 500 Hz | drogue rate | none to read | 35 |
| its accelerometer at 500 Hz | main opening | none to read | 35 |
| its accelerometer at 100 Hz | liftoff | `short_pad` | 9 |
| its accelerometer at 100 Hz | top speed | `transonic` | 48 |
| its accelerometer at 100 Hz | flight time | `short_pad` | 9 |
| its accelerometer at 100 Hz | burnout | `transonic` | 2 |
| its accelerometer at 100 Hz | drogue rate | none to read | 35 |
| its accelerometer at 100 Hz | main opening | none to read | 35 |
| its accelerometer at 20 Hz | liftoff | `short_pad` | 9 |
| its accelerometer at 20 Hz | top speed | `transonic` | 48 |
| its accelerometer at 20 Hz | flight time | `short_pad` | 9 |
| its accelerometer at 20 Hz | burnout | `transonic` | 1 |
| its accelerometer at 20 Hz | drogue rate | `ends_before_landing` | 1 |
| its accelerometer at 20 Hz | drogue rate | none to read | 34 |
| its accelerometer at 20 Hz | main opening | `ends_before_landing` | 1 |
| its accelerometer at 20 Hz | main opening | none to read | 34 |
| its accelerometer at 20 Hz | main rate | `ends_before_landing` | 1 |
| its accelerometer set to ±8 g | top speed | `transonic` | 23 |
| its accelerometer set to ±8 g | landing | `ends_before_landing` | 1 |
| its accelerometer set to ±8 g | flight time | `ends_before_landing` | 1 |
| its accelerometer set to ±8 g | descent rate | `ends_before_landing` | 1 |
| its accelerometer set to ±8 g | drogue rate | `ends_before_landing` | 1 |
| its accelerometer set to ±8 g | drogue rate | none to read | 21 |
| its accelerometer set to ±8 g | main opening | `ends_before_landing` | 1 |
| its accelerometer set to ±8 g | main opening | none to read | 21 |
| its accelerometer set to ±8 g | main rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | top speed | `transonic` | 116 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | burnout | `transonic` | 116 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | drogue rate | none to read | 84 |
| 20 Hz, altitude in 0.3048 m steps, from 0.3 s before liftoff | main opening | none to read | 84 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | liftoff | `short_pad` | 122 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | top speed | `transonic` | 117 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | flight time | `short_pad` | 122 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | top acceleration | `no_accelerometer` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | burnout | `transonic` | 116 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | drogue rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | drogue rate | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | main opening | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | main opening | none to read | 83 |
| 20 Hz, altitude in 0.3048 m steps, from 0.1 s after liftoff | main rate | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | liftoff | `short_pad` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | top speed | `transonic` | 116 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | landing | `ends_before_landing` | 1 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | flight time | `short_pad` | 171 |
| 20 Hz, altitude in 0.3048 m steps, from 0.5 s after liftoff, its zero first | descent rate | `ends_before_landing` | 1 |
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
| altos | liftoff | `short_pad` | 9 |
| altos | top speed | `transonic` | 24 |
| altos | flight time | `short_pad` | 9 |
| altos | burnout | `transonic` | 2 |
| altos | drogue rate | none to read | 13 |
| altos | main opening | none to read | 13 |
| its own, with an 18.5 kPa dip for 0.1 s | liftoff | `short_pad` | 63 |
| its own, with an 18.5 kPa dip for 0.1 s | top speed | `transonic` | 99 |
| its own, with an 18.5 kPa dip for 0.1 s | flight time | `short_pad` | 63 |
| its own, with an 18.5 kPa dip for 0.1 s | top acceleration | `no_accelerometer` | 90 |
| its own, with an 18.5 kPa dip for 0.1 s | burnout | `transonic` | 61 |
| its own, with an 18.5 kPa dip for 0.1 s | drogue rate | `sampled_too_slowly` | 35 |
| its own, with an 18.5 kPa dip for 0.1 s | drogue rate | none to read | 54 |
| its own, with an 18.5 kPa dip for 0.1 s | main opening | `sampled_too_slowly` | 35 |
| its own, with an 18.5 kPa dip for 0.1 s | main opening | none to read | 54 |
| its own, with an 18.5 kPa dip for 0.1 s | main rate | `sampled_too_slowly` | 35 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | liftoff | `short_pad` | 63 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | apogee height | `disturbed_top` | 88 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | apogee time | `disturbed_top` | 88 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | top speed | `transonic` | 42 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | top speed | `disturbed_top` | 88 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | landing | `disturbed_top` | 88 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | flight time | `short_pad` | 63 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | flight time | `disturbed_top` | 58 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | descent rate | `disturbed_top` | 88 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | top acceleration | `no_accelerometer` | 90 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | top acceleration | `disturbed_top` | 37 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | burnout | `transonic` | 26 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | burnout | `disturbed_top` | 88 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | drogue rate | `sampled_too_slowly` | 35 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | drogue rate | `disturbed_top` | 88 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | drogue rate | none to read | 12 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | main opening | `sampled_too_slowly` | 35 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | main opening | `disturbed_top` | 88 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | main opening | none to read | 12 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | main rate | `sampled_too_slowly` | 35 |
| its own, with 70 m peak to peak at 2 Hz for 1 s | main rate | `disturbed_top` | 88 |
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
| rrc3 | flight time | `short_pad` | 30 |
| rrc3 | top acceleration | `no_accelerometer` | 30 |
| rrc3 | burnout | `transonic` | 23 |
| rrc3 | drogue rate | none to read | 13 |
| rrc3 | main opening | none to read | 13 |

## Errors on the tuning set

Each reading's errors, the reading less the truth, over every tuning flight and every log above together, beside the mean bound the readings stated. Each error is held to its own reading's bound, which differs from flight to flight and log to log, so the least or the most may pass the mean bound; the mean is for scale, and is given at the decimal place of the larger of the least and the most to three figures, the digits every platform shares. A canopy's rates are compared with the truth over the span the reader chose, its leg's ends, so an opening read early or late shows in the opening's error, not in the rates'. A floor, a burnout from the speed's peak or a clipped top acceleration, is apart: it holds while it is no more than its bound above the truth, and may lie any amount below it.

| Reading | Given | Mean error | Least | Most | Mean bound |
|---|---:|---:|---:|---:|---:|
| liftoff | 6443 | 0.21 s | -1.79 s | 1.21 s | 2.08 s |
| apogee height | 7049 | 1 m | -178 m | 198 m | 206 m |
| apogee time | 7049 | 0.02 s | -1.06 s | 1.18 s | 1.44 s |
| top speed | 1403 | 2.2 m/s | -9.49 m/s | 28.2 m/s | 38.5 m/s |
| landing | 6995 | -0.63 s | -4.4 s | 2.21 s | 4.29 s |
| flight time | 6261 | -0.9 s | -5.06 s | 2.98 s | 6.19 s |
| descent rate | 6995 | 0 m/s | -12.4 m/s | 5.62 m/s | 4.09 m/s |
| top acceleration | 212 | 0.4 m/s² | -10.9 m/s² | 12.4 m/s² | 14.4 m/s² |
| top acceleration, a floor | 199 | -7.7 m/s² | -75.9 m/s² | 11.5 m/s² | 16.6 m/s² |
| burnout | 371 | -0.0128 s | -0.0943 s | 0.0476 s | 0.606 s |
| burnout, a floor | 1297 | -0.24 s | -1.33 s | 0.718 s | 1.3 s |
| drogue rate | 2897 | 0.03 m/s | -1.6 m/s | 1.33 m/s | 1.82 m/s |
| main opening | 2897 | 0.72 s | -0.26 s | 5.3 s | 2.03 s |
| main rate | 5558 | 0.04 m/s | -5.77 m/s | 5.06 m/s | 1.73 m/s |

No tuning flight's true top acceleration reaches the range its own part clips at: the nearest, flight 57's on its imu-500hz logger, comes to 0.492 of it. With its accelerometer set to ±8 g, 28 of the 38 flights logged so have a true top that reaches that range, and 10 don't. Tops read as floors: 199; clipped at the part's range, 28; held flat at the top, 4; where the accelerometer holds the thrust only in part, with no start or no end to it, 120; sampled too seldom to be sure of the motor's peak, 47.

Clipped at the part's range: its accelerometer set to ±8 g, imu-500hz flights 0, 3, 4, 5, 7, 8, 26, 31, 34, 49, 57, 70, 73, 107, 111, 118, 123, 132, 133, 138, 141, 160, 163, 167, 175, 190, 196, 198.

Held flat at the top: its accelerometer at 20 Hz, altos flights 19, 85, 100, 144, 158.

The thrust held in part: altos, altos flights 11, 19, 45, 65, 78, 85, 100, 103, 105, 114, 122, 129, 137, 144, 145, 153, 158, 161, 162, 171, 172; its accelerometer at 500 Hz, altos flights 11, 19, 45, 65, 78, 85, 100, 103, 105, 114, 122, 129, 137, 144, 145, 153, 158, 161, 162, 171, 172; its accelerometer at 100 Hz, altos flights 11, 19, 45, 65, 78, 85, 100, 103, 105, 114, 122, 129, 137, 144, 145, 153, 158, 161, 162, 171, 172; its accelerometer at 20 Hz, altos flights 11, 19, 25, 45, 59, 65, 85, 100, 103, 105, 114, 129, 137, 145, 153, 158, 162, 169, 171, 172; its own, with an 18.5 kPa dip for 0.1 s, altos flights 11, 19, 45, 78, 85, 100, 105, 114, 122, 129, 137, 144, 145, 153, 158, 161, 162, 171, 172; its own, with 70 m peak to peak at 2 Hz for 1 s, altos flights 11, 19, 78, 85, 100, 105, 114, 122, 129, 137, 144, 145, 153, 158, 161, 162, 171, 172.

## The smoother against the truth

Each flight's own log smoothed (`hpr_flightdata::smoother`, M7.2d, ADR-300) and its height above the pad and vertical speed compared with the truth's at burnout, the top vertical speed, apogee and one moment drawn per flight, of those its log holds. Each cell gives the share of flights whose truth lies inside the smoother's 90% interval, then how many lay below and above it. A cell **fails** when the lower edge of the 99.9% Clopper–Pearson band on either side's miss share is above 5%. Logs without a barometer are withheld, and so are the few whose file starts too late in the climb to start a track from.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| Flights smoothed | | 142 | 683 | 751 |
| burnout | height | 95.8% (6 / 0) | 97.5% (17 / 0) | 96.4% (27 / 0) |
| burnout | speed | 97.9% (0 / 3) | 97.5% (5 / 12) | 97.7% (9 / 8) |
| top speed | height | 95.8% (6 / 0) | 97.8% (15 / 0) | 96.9% (22 / 1) |
| top speed | speed | 97.2% (4 / 0) | 97.5% (16 / 1) | 95.1% (35 / 2) |
| apogee | height | 99.3% (1 / 0) | 98.7% (9 / 0) | 98.5% (8 / 3) |
| apogee | speed | 100% (0 / 0) | 99.4% (2 / 2) | 99.3% (0 / 5) |
| a drawn moment | height | 99.3% (1 / 0) | 98.1% (12 / 1) | 98.4% (10 / 2) |
| a drawn moment | speed | 99.3% (0 / 1) | 97.2% (8 / 11) | 97.6% (9 / 9) |

### The standard errors

The median and the largest, of height in m and of speed in m/s.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| burnout | height | 58.3 / 353 | 59.6 / 413 | 59.4 / 398 |
| burnout | speed | 13 / 171 | 13.4 / 183 | 13.4 / 237 |
| top speed | height | 61.2 / 299 | 62 / 336 | 62.9 / 353 |
| top speed | speed | 15.7 / 192 | 14.5 / 208 | 14.5 / 213 |
| apogee | height | 88.7 / 143 | 86.7 / 159 | 87 / 158 |
| apogee | speed | 1.46 / 2.43 | 1.41 / 2.66 | 1.47 / 2.6 |
| a drawn moment | height | 28.7 / 165 | 21.1 / 240 | 20.7 / 245 |
| a drawn moment | speed | 1.03 / 82.4 | 1.09 / 91.9 | 1.09 / 260 |

### By logger

The share inside the interval, each set's flights by logger.

#### Tuning

| Moment | State | altos | eggtimer | imu-500hz | perfectflite | rrc3 |
|---|---|---:|---:|---:|---:|---:|
| burnout | height | 91.7% (2 / 0) | 100% (0 / 0) | 100% (0 / 0) | 90.3% (3 / 0) | 96.7% (1 / 0) |
| burnout | speed | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 90.3% (0 / 3) | 100% (0 / 0) |
| top speed | height | 91.7% (2 / 0) | 100% (0 / 0) | 100% (0 / 0) | 90.3% (3 / 0) | 96.7% (1 / 0) |
| top speed | speed | 100% (0 / 0) | 100% (0 / 0) | 92.1% (3 / 0) | 96.8% (1 / 0) | 100% (0 / 0) |
| apogee | height | 95.8% (1 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| apogee | speed | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | height | 95.8% (1 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | speed | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 96.8% (0 / 1) | 100% (0 / 0) |

#### A

| Moment | State | altos | eggtimer | imu-500hz | perfectflite | rrc3 |
|---|---|---:|---:|---:|---:|---:|
| burnout | height | 96.5% (5 / 0) | 95.6% (4 / 0) | 100% (0 / 0) | 96.5% (5 / 0) | 97.8% (3 / 0) |
| burnout | speed | 99.3% (0 / 1) | 95.6% (0 / 4) | 97.7% (4 / 0) | 96.5% (0 / 5) | 97.8% (1 / 2) |
| top speed | height | 97.9% (3 / 0) | 95.6% (4 / 0) | 100% (0 / 0) | 96.5% (5 / 0) | 97.8% (3 / 0) |
| top speed | speed | 98.6% (2 / 0) | 97.8% (2 / 0) | 95.3% (8 / 0) | 97.9% (2 / 1) | 98.6% (2 / 0) |
| apogee | height | 93.6% (9 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) | 100% (0 / 0) |
| apogee | speed | 98.6% (2 / 0) | 100% (0 / 0) | 98.8% (0 / 2) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | height | 94.3% (8 / 0) | 97.8% (2 / 0) | 98.8% (1 / 1) | 100% (0 / 0) | 99.3% (1 / 0) |
| a drawn moment | speed | 95% (1 / 6) | 98.9% (1 / 0) | 98.2% (3 / 0) | 97.9% (2 / 1) | 96.4% (1 / 4) |

#### B

| Moment | State | altos | eggtimer | imu-500hz | perfectflite | rrc3 |
|---|---|---:|---:|---:|---:|---:|
| burnout | height | 96% (6 / 0) | 95.5% (5 / 0) | 98.9% (2 / 0) | 96.2% (5 / 0) | 94.9% (9 / 0) |
| burnout | speed | 99.3% (0 / 1) | 98.2% (0 / 2) | 95.6% (8 / 0) | 97.7% (1 / 2) | 98.3% (0 / 3) |
| top speed | height | 96% (6 / 0) | 96.4% (4 / 0) | 99.5% (0 / 1) | 97.7% (3 / 0) | 94.9% (9 / 0) |
| top speed | speed | 97.4% (4 / 0) | 98.2% (2 / 0) | 91.2% (16 / 0) | 93.9% (6 / 2) | 96% (7 / 0) |
| apogee | height | 94% (8 / 1) | 100% (0 / 0) | 100% (0 / 0) | 98.5% (0 / 2) | 100% (0 / 0) |
| apogee | speed | 100% (0 / 0) | 100% (0 / 0) | 97.3% (0 / 5) | 100% (0 / 0) | 100% (0 / 0) |
| a drawn moment | height | 94.7% (8 / 0) | 98.2% (1 / 1) | 99.5% (0 / 1) | 99.2% (1 / 0) | 100% (0 / 0) |
| a drawn moment | speed | 96.7% (1 / 4) | 99.1% (0 / 1) | 97.8% (4 / 0) | 96.2% (3 / 2) | 98.3% (1 / 2) |

### Trusting the GNSS receiver from liftoff

The same flights, each log with a GNSS track smoothed again with its receiver trusted from liftoff rather than once its speed agrees with the smoother's. A receiver lags a climb, so this must fail. On some flights the receiver and the barometer then disagree past their gates, both are taken back, and the estimate runs away: a track whose speed passes 11,186 m/s, Earth's escape speed, is withheld as diverged and leaves the cells, which then count fewer flights than the check's.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| Flights smoothed again | | 24 | 141 | 151 |
| Of them, withheld as diverged | | 1 | 4 | 2 |
| burnout | height | 95% (5 / 2) | 94.6% (21 / 16) | 94.1% (25 / 19) |
| burnout | speed | 92.9% (7 / 3) | 92.6% (37 / 13) | 92.9% (45 / 8) |
| top speed | height | 93.6% (5 / 4) | 94.3% (18 / 21) | 94.7% (20 / 20) |
| top speed | speed | 92.2% (11 / 0) | 90.9% (50 / 12) | 89.6% (68 / 10) **fails** |
| apogee | height | 89.4% (15 / 0) | 86.6% (91 / 0) **fails** | 88.9% (81 / 2) **fails** |
| apogee | speed | 100% (0 / 0) | 97.8% (12 / 3) | 98.5% (5 / 6) |
| a drawn moment | height | 90.1% (14 / 0) | 87.6% (80 / 4) **fails** | 91.1% (61 / 6) **fails** |
| a drawn moment | speed | 97.2% (1 / 3) | 94.7% (13 / 23) | 96.5% (11 / 15) |

### Logs written from launch

The same flights, each log cut at the truth's liftoff, every sensor, as a logger that writes only from launch would have written it on the same zero. Each is smoothed on an assumed pad, and held as the check above is: it fails on a cell that fails, overall or for a logger, or a log withheld with a barometer. Its standard errors and sums of samples are held to two figures, the whole logs' to three, since CI's Linux runners read them in another third figure's bin, for a cause not yet traced (ADR-308): a drift shows here only past a second figure's edge.

| Moment | State | Tuning | A | B |
|---|---|---:|---:|---:|
| Flights smoothed | | 142 | 683 | 751 |
| Accelerometers set aside | | 62 | 312 | 331 |
| Apogees past the reading's bound | | 0 | 0 | 1 |
| burnout | height | 93% (10 / 0) | 97.2% (19 / 0) | 95.9% (31 / 0) |
| burnout | speed | 97.2% (0 / 4) | 98% (1 / 13) | 98.5% (1 / 10) |
| top speed | height | 93% (10 / 0) | 97.4% (18 / 0) | 96.3% (28 / 0) |
| top speed | speed | 98.6% (2 / 0) | 98.2% (10 / 2) | 96.9% (21 / 2) |
| apogee | height | 99.3% (1 / 0) | 98.7% (9 / 0) | 98.5% (8 / 3) |
| apogee | speed | 100% (0 / 0) | 99.7% (2 / 0) | 99.9% (0 / 1) |
| a drawn moment | height | 99.3% (1 / 0) | 98.2% (12 / 0) | 98.4% (10 / 2) |
| a drawn moment | speed | 99.3% (0 / 1) | 97.1% (8 / 12) | 97.5% (9 / 10) |

### Health

The smoothed flights' health cards, summed.

| | Tuning | A | B |
|---|---:|---:|---:|
| GNSS: logs | 24 | 141 | 151 |
| GNSS: samples rejected / logged / not weighed | 0 / 25800 / 5280 | 8 / 126000 / 24500 | 7 / 136000 / 24700 |
| GNSS: logs with a rejection | 0 | 4 | 4 |
| GNSS: resets | 0 | 0 | 0 |
| accelerometer: logs | 38 | 171 | 182 |
| accelerometer: samples rejected / logged / not weighed | 0 / 4220000 / 3770000 | 0 / 17700000 / 15600000 | 0 / 17500000 / 15300000 |
| accelerometer: logs with a rejection | 0 | 0 | 0 |
| accelerometer: resets | 0 | 0 | 0 |
| barometer: logs | 142 | 683 | 751 |
| barometer: samples rejected / logged / not weighed | 497 / 819000 / 208 | 1510 / 3380000 / 1020 | 1530 / 3690000 / 1140 |
| barometer: logs with a rejection | 57 | 264 | 282 |
| barometer: resets | 5 | 14 | 16 |
| GNSS receivers trusted | 23 | 130 | 141 |
| Transonic spans de-weighted | 87 | 394 | 454 |
| Charge spans de-weighted | 142 | 683 | 751 |
| Steps the pass back kept forward | 0 | 0 | 0 |

### A health card for each logger

Each logger's first smoothed flight in the tuning set; times are on the log's clock.

**perfectflite**, flight 16:

```text
pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
barometer: 10638 samples, 10636 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.705; largest test ratio 0.677 at 266 s, Mach 0.02
barometer de-weighted: transonic 7.40–14.2 s, charge 31.6–32.6 s
pass back: every step smoothed
```

**rrc3**, flight 21:

```text
pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
barometer: 5501 samples, 5499 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.713; largest test ratio 0.647 at 141 s, Mach 0.01
barometer de-weighted: charge 28.1–30.1 s
pass back: every step smoothed
```

**eggtimer**, flight 9:

```text
pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
barometer: 757 samples, 755 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.648; largest test ratio 0.343 at 25.1 s, Mach 0.07
barometer de-weighted: charge 26.6–29.1 s
pass back: every step smoothed
```

**altos**, flight 1:

```text
pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
accelerometer set aside: too little of the pad to take its level from
barometer: 5084 samples, 5082 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.728; largest test ratio 0.429 at 42.4 s, Mach 0.05
GNSS: 2754 samples, 2395 fused, 0 rejected, 359 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.0924; largest test ratio 0.0643 at 216 s, Mach 0.02
barometer de-weighted: transonic 12.7–13.4 s, charge 33.8–35.9 s
GNSS trusted from 55.4 s
pass back: every step smoothed
```

**imu-500hz**, flight 0:

```text
barometer: 3226 samples, 3208 fused, 18 rejected, 0 not weighed, 0 resets; 99.4% inside the gate; mean NIS 0.587; largest test ratio 67.9 at 9.04 s, Mach 0.81
accelerometer: 32264 samples, 13017 fused, 0 rejected, 19247 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.00319; largest test ratio 0.0360 at 6.57 s, Mach 0.00
barometer de-weighted: transonic 8.70–13.5 s, charge 29.6–32.2 s
barometer less accelerometer at apogee: 90.5 m
pass back: every step smoothed
```

## The readings' 90% intervals

Each flight's own log read by `hpr_flightdata::readings`, and each reading that states a 90% interval compared with the flight's truth (M7.2e1 to M7.2e3, ADR-257 §1–2, ADR-308). An interval runs from the reading less its 95% share of its bound to the reading less its 5% share; the shares are the 5% and 95% points of the readings' errors as shares of their bounds on the calibration set's 2000 flights (362 of them the GNSS-only tracker's, which give no apogee), a seed of their own that the test sets never share. `cargo xtask synthetic` fits them again and fails unless they equal the library's to three significant figures. A reading **holds** when the two-sided 99.9% Clopper–Pearson band on the share of truths below its interval and the band on the share above each hold 5%, and the band on the share inside holds 90%; and every probe must fail that test. The command also fails if a reading is withheld from a log with a barometer, or read with no interval, on any of the three sets: either would leave the counts with its misses. Excused are the readings left out by their own rules, counted in the next table. A set that compares under 400 of a reading is too small for every probe to fail, so there the two sets are judged together ([the probes](#the-probes)). The top acceleration's interval is fitted, and its row, errors, design and day's-air counts below are taken, on the AltOS logs alone: the 500 Hz IMU's part reads closer, so there the interval holds more than it states. Only the counts by logger show that part's, and the command fails if more of them miss than the interval states (#1070, ADR-483).

### What the readings withhold by rule

From a log with a barometer. `transonic`: the top speed at or above 227.7 m/s, where the barometer's port may read the transonic flow over the nose, and a burnout taken from it. The rule looks at the reading, not the truth, so the test holds the top speeds a user is given. `no_accelerometer`: a top acceleration on a log without one. `short_pad`: a liftoff, and the flight time from it, where the file keeps under three rows of the pad, or its logger starts every file in the climb, as an RRC3 does; and an RRC3's top speed and burnout where its file, which starts in the climb, may start past the fastest of it. `sampled_too_slowly`: a canopy's rate and the main's opening where the logger writes under the 4 samples a second a one-second fit takes. `starts_in_the_thrust`: a top acceleration read as a floor with no lower end, as the file keeps under one row of the pad and the top may lie before it. `gravity_unstated`: such a file's top acceleration where its samples say otherwise than its family of whether gravity is in them, with no pad to settle it. All but `transonic` and an RRC3's top speed are told by the file and its logger; those two by the speeds the reading fits. A reading that lost more of these than it should would show only as a larger count here.

| Set | Logger | Reading | Reason | Left out | Flights |
|---|---|---|---|---:|---:|
| Calibration | perfectflite | liftoff | `short_pad` | 64 | 333 |
| Calibration | perfectflite | top speed | `transonic` | 204 | 333 |
| Calibration | perfectflite | flight time | `short_pad` | 64 | 333 |
| Calibration | perfectflite | top acceleration | `no_accelerometer` | 333 | 333 |
| Calibration | perfectflite | burnout | `transonic` | 204 | 333 |
| Calibration | rrc3 | liftoff | `short_pad` | 344 | 344 |
| Calibration | rrc3 | top speed | `transonic` | 226 | 344 |
| Calibration | rrc3 | flight time | `short_pad` | 344 | 344 |
| Calibration | rrc3 | top acceleration | `no_accelerometer` | 344 | 344 |
| Calibration | rrc3 | burnout | `transonic` | 226 | 344 |
| Calibration | eggtimer | liftoff | `short_pad` | 178 | 320 |
| Calibration | eggtimer | top speed | `transonic` | 200 | 320 |
| Calibration | eggtimer | flight time | `short_pad` | 178 | 320 |
| Calibration | eggtimer | top acceleration | `no_accelerometer` | 320 | 320 |
| Calibration | eggtimer | burnout | `transonic` | 200 | 320 |
| Calibration | eggtimer | drogue rate | `sampled_too_slowly` | 320 | 320 |
| Calibration | eggtimer | main opening | `sampled_too_slowly` | 320 | 320 |
| Calibration | eggtimer | main rate | `sampled_too_slowly` | 320 | 320 |
| Calibration | altos | liftoff | `short_pad` | 88 | 346 |
| Calibration | altos | top speed | `transonic` | 234 | 346 |
| Calibration | altos | flight time | `short_pad` | 88 | 346 |
| Calibration | altos | top acceleration | `gravity_unstated` | 1 | 346 |
| Calibration | altos | top acceleration | `starts_in_the_thrust` | 197 | 346 |
| Calibration | altos | burnout | `transonic` | 5 | 346 |
| Calibration | imu-500hz | top speed | `transonic` | 196 | 295 |
| A | perfectflite | liftoff | `short_pad` | 19 | 144 |
| A | perfectflite | top speed | `transonic` | 94 | 144 |
| A | perfectflite | flight time | `short_pad` | 19 | 144 |
| A | perfectflite | top acceleration | `no_accelerometer` | 144 | 144 |
| A | perfectflite | burnout | `transonic` | 94 | 144 |
| A | rrc3 | liftoff | `short_pad` | 139 | 139 |
| A | rrc3 | top speed | `transonic` | 92 | 139 |
| A | rrc3 | landing | `ends_before_landing` | 1 | 139 |
| A | rrc3 | flight time | `short_pad` | 139 | 139 |
| A | rrc3 | descent rate | `ends_before_landing` | 1 | 139 |
| A | rrc3 | top acceleration | `no_accelerometer` | 139 | 139 |
| A | rrc3 | burnout | `transonic` | 92 | 139 |
| A | rrc3 | drogue rate | `ends_before_landing` | 1 | 139 |
| A | rrc3 | main opening | `ends_before_landing` | 1 | 139 |
| A | rrc3 | main rate | `ends_before_landing` | 1 | 139 |
| A | eggtimer | liftoff | `short_pad` | 118 | 181 |
| A | eggtimer | top speed | `transonic` | 114 | 181 |
| A | eggtimer | flight time | `short_pad` | 118 | 181 |
| A | eggtimer | top acceleration | `no_accelerometer` | 181 | 181 |
| A | eggtimer | burnout | `transonic` | 114 | 181 |
| A | eggtimer | drogue rate | `sampled_too_slowly` | 181 | 181 |
| A | eggtimer | main opening | `sampled_too_slowly` | 181 | 181 |
| A | eggtimer | main rate | `sampled_too_slowly` | 181 | 181 |
| A | altos | liftoff | `short_pad` | 52 | 185 |
| A | altos | top speed | `transonic` | 118 | 185 |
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
| B | eggtimer | top speed | `transonic` | 100 | 169 |
| B | eggtimer | flight time | `short_pad` | 86 | 169 |
| B | eggtimer | top acceleration | `no_accelerometer` | 169 | 169 |
| B | eggtimer | burnout | `transonic` | 100 | 169 |
| B | eggtimer | drogue rate | `sampled_too_slowly` | 169 | 169 |
| B | eggtimer | main opening | `sampled_too_slowly` | 169 | 169 |
| B | eggtimer | main rate | `sampled_too_slowly` | 169 | 169 |
| B | altos | liftoff | `short_pad` | 45 | 186 |
| B | altos | top speed | `transonic` | 129 | 186 |
| B | altos | flight time | `short_pad` | 45 | 186 |
| B | altos | top acceleration | `starts_in_the_thrust` | 96 | 186 |
| B | altos | burnout | `transonic` | 4 | 186 |
| B | imu-500hz | top speed | `transonic` | 128 | 182 |

### The shares

| Reading | Readings fitted | 5% share | 95% share |
|---|---:|---:|---:|
| liftoff | 964 | 0.203 | 0.481 |
| apogee height | 1638 | -0.629 | 0.619 |
| apogee time | 1638 | -0.379 | 0.226 |
| top speed | 578 | -0.215 | 0.276 |
| landing | 1638 | -0.307 | 0.178 |
| flight time | 964 | -0.371 | -0.0806 |
| descent rate | 1638 | -0.466 | 0.47 |
| top acceleration | 148 | -0.546 | 0.554 |
| burnout | 565 | -0.0653 | 0.0686 |
| drogue rate | 636 | -0.611 | 0.591 |
| main opening | 636 | 0.133 | 0.545 |
| main rate | 1318 | -0.583 | 0.57 |

### The floors' shares

A floor's truth may lie any amount above it, so it states a lower end only: the reading less its 95% share of its bound. Its standard error is the 95% share less the median, times the bound, over 1.645. No flight's own accelerometer clips, so the top acceleration's floors come from each flight's log with its accelerometer clipping at 8 g and its top scaled to anywhere the reader can call it clipped and the part may not have clipped: from (1 − 0.3/8)/(1 + s) to 1/(1 − s) of that clip, s the part's scale error, ±3% on the 500 Hz IMU and ±10% on the AltOS part.

| Reading | Floors fitted | 95% share | Median share |
|---|---:|---:|---:|
| top acceleration | 348 | 0.245 | -0.13 |
| burnout | 438 | -0.0335 | -0.193 |

### The test

The truths below, inside and above each interval, then the shares, each set's flights flown. Floors are tested below; withheld readings, and a drogue or a main's opening on a flight with one canopy, aren't compared.

| Set | Reading | Compared | Below / inside / above | Below | Above | Floors | Withheld | Result |
|---|---|---:|---:|---:|---:|---:|---:|---|
| A | liftoff | 492 | 17 / 447 / 28 | 3.46% | 5.69% | 0 | 508 | holds |
| A | apogee height | 820 | 51 / 730 / 39 | 6.22% | 4.76% | 0 | 180 | holds |
| A | apogee time | 820 | 37 / 741 / 42 | 4.51% | 5.12% | 0 | 180 | holds |
| A | top speed | 285 | 8 / 263 / 14 | 2.81% | 4.91% | 0 | 715 | holds |
| A | landing | 819 | 49 / 734 / 36 | 5.98% | 4.4% | 0 | 181 | holds |
| A | flight time | 492 | 27 / 451 / 14 | 5.49% | 2.85% | 0 | 508 | holds |
| A | descent rate | 819 | 49 / 724 / 46 | 5.98% | 5.62% | 0 | 181 | holds |
| A | top acceleration | 88 | 5 / 82 / 1 | 5.68% | 1.14% | 181 | 644 | holds |
| A | burnout | 307 | 10 / 286 / 11 | 3.26% | 3.58% | 211 | 482 | holds |
| A | drogue rate | 333 | 27 / 292 / 14 | 8.11% | 4.2% | 0 | 362 | holds |
| A | main opening | 333 | 21 / 286 / 26 | 6.31% | 7.81% | 0 | 362 | holds |
| A | main rate | 638 | 36 / 575 / 27 | 5.64% | 4.23% | 0 | 362 | holds |
| B | liftoff | 520 | 27 / 467 / 26 | 5.19% | 5% | 0 | 480 | holds |
| B | apogee height | 845 | 39 / 765 / 41 | 4.62% | 4.85% | 0 | 155 | holds |
| B | apogee time | 845 | 51 / 752 / 42 | 6.04% | 4.97% | 0 | 155 | holds |
| B | top speed | 286 | 8 / 262 / 16 | 2.8% | 5.59% | 0 | 714 | holds |
| B | landing | 845 | 38 / 774 / 33 | 4.5% | 3.91% | 0 | 155 | holds |
| B | flight time | 520 | 42 / 455 / 23 | 8.08% | 4.42% | 0 | 480 | holds |
| B | descent rate | 845 | 39 / 760 / 46 | 4.62% | 5.44% | 0 | 155 | holds |
| B | top acceleration | 90 | 6 / 78 / 6 | 6.67% | 6.67% | 186 | 632 | holds |
| B | burnout | 325 | 25 / 281 / 19 | 7.69% | 5.85% | 214 | 461 | holds |
| B | drogue rate | 352 | 20 / 316 / 16 | 5.68% | 4.55% | 0 | 324 | holds |
| B | main opening | 352 | 21 / 312 / 19 | 5.97% | 5.4% | 0 | 324 | holds |
| B | main rate | 676 | 34 / 613 / 29 | 5.03% | 4.29% | 0 | 324 | holds |

### The floors' test

Each floor's lower end against the flight's truth: the band on the share of truths below it must hold 5%, the coverage test's lower tail. Raised by one standard error and lowered by two, it must fail.

| Set | Reading | Compared | Below | Share | Band | Raised one standard error | Lowered two standard errors | Result |
|---|---|---:|---:|---:|---|---:|---:|---|
| A | top acceleration | 181 | 2 | 1.1% | 0.0177% to 6.48% | 51, fails | 0, fails | holds |
| A | burnout | 211 | 12 | 5.69% | 1.8% to 12.9% | 54, fails | 0, fails | holds |
| B | top acceleration | 186 | 2 | 1.08% | 0.0172% to 6.31% | 44, fails | 0, fails | holds |
| B | burnout | 214 | 7 | 3.27% | 0.637% to 9.35% | 45, fails | 1, fails | holds |

### The top acceleration's lower ends past the clip

The same lower ends on each flight's log with its top as flown, past the clip by as much as its design takes it. How far is the design's, and no log says, so the test above is on the tops near the clip; here the band on the share below must reach down to 5%: they miss no more. Read whole are the tops with no lower end, out of each count: those near the clip, then those as flown.

| Set | Compared | Below | Share | Band | Read whole, near the clip | Read whole, as flown |
|---|---:|---:|---:|---|---:|---:|
| A | 252 | 0 | 0% | 0% to 2.97% | 175 | 104 |
| B | 282 | 0 | 0% | 0% to 2.66% | 182 | 86 |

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
| A | top acceleration | rocketpy-prometheus-2022-generic-motor | 16 | 1 |
| A | top acceleration | rocketpy-valetudo | 16 | 1 |
| A | burnout | altos | 47 | 6 |
| A | burnout | eggtimer | 71 | 2 |
| A | burnout | perfectflite | 51 | 2 |
| A | burnout | rrc3 | 47 | 3 |
| A | burnout | rocketpy-bella-lui | 61 | 9 |
| A | burnout | rocketpy-calisto-getting-started-motor-at-minus-1.255 | 4 | 0 |
| A | burnout | rocketpy-calisto-tests-motor-at-minus-1.373 | 1 | 0 |
| A | burnout | rocketpy-juno-iii | 25 | 0 |
| A | burnout | rocketpy-ndrt-2020-nose-to-tail | 58 | 1 |
| A | burnout | rocketpy-valetudo | 67 | 2 |
| B | top acceleration | altos | 78 | 2 |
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
| B | burnout | altos | 39 | 2 |
| B | burnout | eggtimer | 69 | 2 |
| B | burnout | perfectflite | 42 | 1 |
| B | burnout | rrc3 | 64 | 2 |
| B | burnout | rocketpy-bella-lui | 62 | 6 |
| B | burnout | rocketpy-calisto-getting-started-motor-at-minus-1.255 | 4 | 0 |
| B | burnout | rocketpy-calisto-tests-motor-at-minus-1.373 | 3 | 0 |
| B | burnout | rocketpy-juno-iii | 34 | 0 |
| B | burnout | rocketpy-ndrt-2020-nose-to-tail | 43 | 0 |
| B | burnout | rocketpy-valetudo | 70 | 0 |

### The probes

Each interval narrowed to 0.8 of its width about its middle, widened to 1.25, and shifted down by one stated standard error (its width over 2 × 1.645): below / inside / above. Each must fail the test. A set that compares under 400 of a reading is too small to fail the narrowed one 96 times in 100, so there the two sets are judged together, below.

| Set | Reading | narrowed to 0.8 | widened to 1.25 | shifted down one standard error |
|---|---|---:|---:|---:|
| A | liftoff | 41 / 386 / 65, fails | 7 / 478 / 7, fails | 1 / 306 / 185, fails |
| A | apogee height | 113 / 603 / 104, fails | 0 / 820 / 0, fails | 0 / 544 / 276, fails |
| A | apogee time | 58 / 681 / 81, fails | 9 / 794 / 17, fails | 2 / 577 / 241, fails |
| A | top speed | 20 / 235 / 30, fails | 1 / 279 / 5, fails | 0 / 208 / 77, fails |
| A | landing | 72 / 650 / 97, fails | 28 / 786 / 5, fails | 10 / 419 / 390, fails |
| A | flight time | 42 / 411 / 39, fails | 18 / 468 / 6, fails | 5 / 346 / 141, fails |
| A | descent rate | 91 / 631 / 97, fails | 4 / 810 / 5, fails | 0 / 553 / 266, fails |
| A | top acceleration | 6 / 77 / 5, passes on so few | 0 / 88 / 0, fails | 0 / 60 / 28, fails |
| A | burnout | 22 / 257 / 28, fails | 4 / 303 / 0, fails | 1 / 150 / 156, fails |
| A | drogue rate | 54 / 240 / 39, fails | 0 / 333 / 0, fails | 0 / 223 / 110, fails |
| A | main opening | 58 / 221 / 54, fails | 4 / 318 / 11, fails | 1 / 256 / 76, fails |
| A | main rate | 87 / 480 / 71, fails | 0 / 638 / 0, fails | 0 / 426 / 212, fails |
| B | liftoff | 42 / 418 / 60, fails | 14 / 497 / 9, fails | 4 / 319 / 197, fails |
| B | apogee height | 121 / 604 / 120, fails | 0 / 845 / 0, fails | 0 / 569 / 276, fails |
| B | apogee time | 72 / 693 / 80, fails | 8 / 827 / 10, fails | 0 / 620 / 225, fails |
| B | top speed | 29 / 226 / 31, fails | 1 / 279 / 6, fails | 0 / 203 / 83, fails |
| B | landing | 64 / 686 / 95, fails | 18 / 823 / 4, fails | 4 / 441 / 400, fails |
| B | flight time | 61 / 410 / 49, fails | 21 / 493 / 6, fails | 10 / 388 / 122, fails |
| B | descent rate | 111 / 626 / 108, fails | 0 / 841 / 4, fails | 0 / 572 / 273, fails |
| B | top acceleration | 13 / 66 / 11, fails | 0 / 90 / 0, fails | 0 / 67 / 23, fails |
| B | burnout | 33 / 249 / 43, fails | 13 / 309 / 3, fails | 1 / 161 / 163, fails |
| B | drogue rate | 66 / 235 / 51, fails | 0 / 352 / 0, fails | 0 / 238 / 114, fails |
| B | main opening | 51 / 253 / 48, fails | 3 / 343 / 6, fails | 2 / 273 / 77, fails |
| B | main rate | 107 / 486 / 83, fails | 0 / 676 / 0, fails | 0 / 465 / 211, fails |

The readings a set compares under 400 of, on sets A and B together:

| Reading | narrowed to 0.8 | widened to 1.25 | shifted down one standard error |
|---|---:|---:|---:|
| top speed | 49 / 461 / 61, fails | 2 / 558 / 11, fails | 0 / 411 / 160, fails |
| top acceleration | 19 / 143 / 16, fails | 0 / 178 / 0, fails | 0 / 127 / 51, fails |
| burnout | 55 / 506 / 71, fails | 17 / 612 / 3, fails | 2 / 311 / 319, fails |
| drogue rate | 120 / 475 / 90, fails | 0 / 685 / 0, fails | 0 / 461 / 224, fails |
| main opening | 109 / 474 / 102, fails | 7 / 661 / 17, fails | 3 / 529 / 153, fails |

### Each reading's error side

Each reading's mean error, the reading less the truth, over the readings compared, with the largest error's size and the share of truths above the interval (ADR-257 §2). For the apogee's height, the top speed, the top acceleration, the mean descent rate and each canopy's, a reading too low is the flattering side: a waiver's height, a fin's margin (the top speed is vertical), the load the airframe took, a descent gentler than it was. The share of truths above the interval is that side's test, and the shifted-down probe its mutation probe; the times have none here. The mean is given at the figures of the largest error, the digits every platform shares, and with its sign: +0 is a mean too small for those figures that isn't below zero.

| Set | Reading | Flattering side | Mean error | Largest error | Truths above |
|---|---|---|---:|---:|---:|
| A | liftoff | none | +0.235 s | 0.461 s | 5.69% |
| A | apogee height | low | +1 m | 238 m | 4.76% |
| A | apogee time | none | -0.068 s | 0.679 s | 5.12% |
| A | top speed | low | +1.2 m/s | 20.4 m/s | 4.91% |
| A | landing | none | -0.3 s | 1.12 s | 4.4% |
| A | flight time | none | -0.55 s | 1.4 s | 2.85% |
| A | descent rate | low | -0.07 m/s | 6.72 m/s | 5.62% |
| A | top acceleration | low | +0.1 m/s² | 13.8 m/s² | 1.14% |
| A | burnout | none | -0.0154 s | 0.0893 s | 3.58% |
| A | drogue rate | low | +0.02 m/s | 1.51 m/s | 4.2% |
| A | main opening | none | +0.404 s | 0.767 s | 7.81% |
| A | main rate | low | +0.01 m/s | 5.74 m/s | 4.23% |
| B | liftoff | none | +0.238 s | 0.416 s | 5% |
| B | apogee height | low | -0 m | 235 m | 4.85% |
| B | apogee time | none | -0.062 s | 0.636 s | 4.97% |
| B | top speed | low | +1.4 m/s | 22.9 m/s | 5.59% |
| B | landing | none | -0.29 s | 1.17 s | 3.91% |
| B | flight time | none | -0.54 s | 1.43 s | 4.42% |
| B | descent rate | low | -0.05 m/s | 6.61 m/s | 5.44% |
| B | top acceleration | low | +0.5 m/s² | 14.6 m/s² | 6.67% |
| B | burnout | none | -0.016 s | 0.114 s | 5.85% |
| B | drogue rate | low | +0 m/s | 1.49 m/s | 4.55% |
| B | main opening | none | +0.407 s | 0.942 s | 5.4% |
| B | main rate | low | +0.03 m/s | 5.84 m/s | 4.29% |

### By design

Below / inside / above, and in bold where that design's counts alone would fail the test. The test is on each set as a whole, so a reading can hold on the set and miss on a design.

Set A:

| Design | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 2 / 48 / 1 | 2 / 74 / 0 | 0 / 75 / 1 | 0 / 75 / 1 | 2 / 68 / 6 | 2 / 45 / 4 | **0 / 76 / 0** | 0 / 13 / 0 | 0 / 15 / 0 | none | none | 2 / 58 / 0 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 0 / 40 / 1 | 7 / 73 / 2 | 4 / 73 / 5 | 0 / 3 / 1 | **0 / 82 / 0** | 1 / 40 / 0 | 10 / 70 / 2 | 2 / 4 / 0 | 0 / 34 / 0 | 8 / 54 / 1 | 0 / 63 / 0 | 7 / 55 / 1 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 0 / 46 / 4 | 0 / 79 / 3 | 7 / 67 / 8 | 0 / 0 / 1 | **0 / 82 / 0** | 2 / 48 / 0 | 5 / 74 / 3 | 0 / 6 / 1 | 0 / 37 / 0 | 3 / 58 / 4 | 1 / 64 / 0 | 2 / 63 / 0 |
| rocketpy-cavour | **0 / 43 / 11** | 6 / 74 / 5 | 2 / 76 / 7 | none | **46 / 39 / 0** | **11 / 43 / 0** | 1 / 79 / 5 | 2 / 9 / 0 | 2 / 27 / 4 | none | none | 6 / 55 / 6 |
| rocketpy-genesis | 0 / 43 / 8 | 7 / 79 / 3 | 6 / 81 / 2 | none | **0 / 89 / 0** | 3 / 48 / 0 | 9 / 71 / 9 | 1 / 7 / 0 | 2 / 37 / 0 | 8 / 60 / 3 | **0 / 45 / 26** | 8 / 61 / 2 |
| rocketpy-juno-iii | **9 / 38 / 0** | 4 / 65 / 7 | 3 / 70 / 3 | 2 / 23 / 5 | 1 / 73 / 2 | 2 / 43 / 2 | 4 / 63 / 9 | 0 / 12 / 0 | 0 / 24 / 0 | none | none | 3 / 49 / 7 |
| rocketpy-lince | 0 / 39 / 1 | 8 / 58 / 7 | 2 / 67 / 4 | none | 0 / 72 / 1 | 4 / 36 / 0 | **11 / 50 / 12** | 0 / 8 / 0 | 1 / 26 / 6 | none | none | 6 / 42 / 7 |
| rocketpy-ndrt-2020-nose-to-tail | 0 / 47 / 2 | 5 / 82 / 5 | 6 / 82 / 4 | 0 / 91 / 1 | **0 / 71 / 20** | 0 / 49 / 0 | **0 / 91 / 0** | 0 / 6 / 0 | 0 / 33 / 1 | 1 / 64 / 2 | 10 / 57 / 0 | 0 / 67 / 0 |
| rocketpy-prometheus-2022-generic-motor | 0 / 53 / 0 | 9 / 70 / 4 | 5 / 71 / 7 | none | **0 / 83 / 0** | 0 / 53 / 0 | 9 / 68 / 6 | 0 / 12 / 0 | 5 / 38 / 0 | 7 / 56 / 4 | 10 / 57 / 0 | 1 / 64 / 2 |
| rocketpy-valetudo | 6 / 50 / 0 | 3 / 76 / 3 | 2 / 79 / 1 | 6 / 71 / 5 | 0 / 75 / 7 | 2 / 46 / 8 | **0 / 82 / 0** | 0 / 5 / 0 | 0 / 15 / 0 | none | none | 1 / 61 / 2 |

Set B:

| Design | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rocketpy-bella-lui | 4 / 50 / 0 | 3 / 83 / 1 | 2 / 84 / 1 | 0 / 81 / 5 | 2 / 79 / 6 | 3 / 43 / 8 | **0 / 87 / 0** | 0 / 6 / 0 | 0 / 24 / 0 | none | none | 4 / 64 / 2 |
| rocketpy-calisto-getting-started-motor-at-minus-1.255 | 0 / 54 / 2 | 4 / 83 / 4 | 9 / 77 / 5 | 0 / 2 / 3 | 0 / 88 / 3 | 2 / 54 / 0 | 6 / 82 / 3 | 1 / 5 / 2 | 0 / 45 / 1 | 5 / 67 / 2 | 1 / 72 / 1 | 4 / 69 / 1 |
| rocketpy-calisto-tests-motor-at-minus-1.373 | 0 / 64 / 3 | 3 / 97 / 2 | 13 / 85 / 4 | 0 / 4 / 1 | **0 / 101 / 1** | 5 / 62 / 0 | 9 / 90 / 3 | 1 / 12 / 0 | 0 / 41 / 0 | 3 / 80 / 4 | 2 / 85 / 0 | 2 / 82 / 3 |
| rocketpy-cavour | **0 / 41 / 10** | 2 / 71 / 5 | 4 / 72 / 2 | none | **31 / 47 / 0** | 7 / 44 / 0 | 0 / 74 / 4 | 1 / 10 / 1 | **9 / 29 / 5** | none | none | 3 / 57 / 5 |
| rocketpy-genesis | 0 / 52 / 5 | 5 / 86 / 1 | 4 / 83 / 5 | none | 0 / 89 / 3 | 6 / 51 / 0 | 7 / 81 / 4 | 2 / 7 / 2 | 7 / 32 / 0 | 5 / 68 / 2 | **0 / 57 / 18** | 5 / 70 / 0 |
| rocketpy-juno-iii | **16 / 43 / 0** | 6 / 71 / 7 | 8 / 71 / 5 | 2 / 31 / 6 | 3 / 80 / 1 | 4 / 46 / 9 | 7 / 66 / 11 | 0 / 13 / 0 | 0 / 26 / 0 | none | none | 6 / 52 / 8 |
| rocketpy-lince | 0 / 35 / 3 | 1 / 69 / 7 | 5 / 66 / 6 | none | **0 / 77 / 0** | 4 / 34 / 0 | **6 / 59 / 12** | 0 / 6 / 1 | **4 / 15 / 13** | none | none | 2 / 55 / 6 |
| rocketpy-ndrt-2020-nose-to-tail | 0 / 38 / 3 | 7 / 56 / 5 | 2 / 62 / 4 | 0 / 68 / 0 | **0 / 55 / 13** | 0 / 41 / 0 | 0 / 68 / 0 | 1 / 3 / 0 | 0 / 25 / 0 | 3 / 46 / 4 | 8 / 45 / 0 | 0 / 53 / 0 |
| rocketpy-prometheus-2022-generic-motor | 0 / 51 / 0 | 4 / 73 / 6 | 1 / 76 / 6 | none | **0 / 83 / 0** | 2 / 49 / 0 | 4 / 70 / 9 | 0 / 11 / 0 | 5 / 31 / 0 | 4 / 55 / 4 | 10 / 53 / 0 | 3 / 58 / 2 |
| rocketpy-valetudo | 7 / 39 / 0 | 4 / 76 / 3 | 3 / 76 / 4 | 6 / 76 / 1 | 2 / 75 / 6 | **9 / 31 / 6** | **0 / 83 / 0** | 0 / 5 / 0 | 0 / 13 / 0 | none | none | 5 / 53 / 2 |

### By logger and by the day's air

Below / inside / above, and in bold where that group's counts alone would fail the test. The test is on each set as a whole, but the top acceleration's on the AltOS logs; these groups show where its misses fall. A barometric height is off by about the day's offset from the standard atmosphere over its temperature, so the misses of the height, the top speed and the rates of descent gather on the coldest and warmest days: a warm day reads low, and its truth lies above the interval.

#### By logger

Set A:

| Logger | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| perfectflite | 0 / 111 / 14 | 11 / 125 / 8 | 14 / 130 / 0 | 1 / 45 / 4 | 11 / 127 / 6 | 2 / 122 / 1 | 9 / 129 / 6 | none | none | 6 / 57 / 3 | 4 / 60 / 2 | 10 / 127 / 7 |
| rrc3 | none | **1 / 137 / 1** | 4 / 134 / 1 | 2 / 43 / 2 | 7 / 131 / 0 | none | 6 / 126 / 6 | none | none | 6 / 71 / 3 | 3 / 73 / 4 | 9 / 125 / 4 |
| eggtimer | 1 / 54 / 8 | 15 / 157 / 9 | **0 / 163 / 18** | 3 / 60 / 4 | **12 / 169 / 0** | **22 / 41 / 0** | 8 / 164 / 9 | none | none | none | none | none |
| altos | 9 / 121 / 3 | 13 / 161 / 11 | 3 / 163 / 19 | 1 / 64 / 2 | 12 / 168 / 5 | 3 / 129 / 1 | 13 / 158 / 14 | 5 / 82 / 1 | 0 / 126 / 10 | 8 / 79 / 2 | **8 / 68 / 13** | 10 / 166 / 9 |
| imu-500hz | 7 / 161 / 3 | 11 / 150 / 10 | 16 / 151 / 4 | 1 / 51 / 2 | **7 / 139 / 25** | **0 / 159 / 12** | 13 / 147 / 11 | **0 / 171 / 0** | 10 / 160 / 1 | 7 / 85 / 6 | 6 / 85 / 7 | 7 / 157 / 7 |

Set B:

| Logger | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| perfectflite | 3 / 103 / 8 | 5 / 121 / 6 | 12 / 116 / 4 | 0 / 38 / 4 | 5 / 123 / 4 | 1 / 109 / 4 | 5 / 120 / 7 | none | none | 4 / 69 / 2 | 3 / 71 / 1 | 4 / 124 / 4 |
| rrc3 | none | **1 / 172 / 3** | 7 / 165 / 4 | 2 / 60 / 2 | **4 / 172 / 0** | none | 6 / 167 / 3 | none | none | 2 / 82 / 6 | 3 / 85 / 2 | 8 / 163 / 5 |
| eggtimer | 1 / 73 / 9 | 12 / 146 / 11 | **0 / 152 / 17** | 2 / 63 / 4 | **17 / 152 / 0** | **37 / 46 / 0** | 7 / 153 / 9 | none | none | none | none | none |
| altos | 17 / 118 / 6 | 9 / 166 / 11 | 6 / 165 / 15 | 3 / 50 / 4 | 10 / 168 / 8 | 4 / 136 / 1 | 9 / 157 / 20 | 6 / 78 / 6 | **0 / 125 / 18** | 6 / 80 / 5 | 7 / 74 / 10 | 9 / 164 / 13 |
| imu-500hz | 6 / 173 / 3 | 12 / 160 / 10 | **26 / 154 / 2** | 1 / 51 / 2 | **2 / 159 / 21** | **0 / 164 / 18** | 12 / 163 / 7 | **0 / 182 / 0** | **25 / 156 / 1** | 8 / 85 / 3 | 8 / 82 / 6 | 13 / 162 / 7 |

#### By the day's air

Set A:

| The day's air | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| colder than −10 K | 1 / 68 / 8 | **51 / 81 / 0** | 6 / 118 / 8 | 7 / 27 / 0 | 9 / 121 / 2 | 6 / 70 / 1 | **49 / 83 / 0** | 1 / 11 / 0 | 3 / 39 / 3 | **27 / 28 / 0** | 1 / 52 / 2 | **36 / 64 / 0** |
| −10 to +10 K | 14 / 295 / 19 | **0 / 551 / 0** | 25 / 499 / 27 | **1 / 194 / 0** | 32 / 491 / 27 | 17 / 299 / 12 | **0 / 550 / 0** | 4 / 55 / 1 | 5 / 193 / 6 | **0 / 224 / 0** | 16 / 189 / 19 | **0 / 429 / 0** |
| warmer than +10 K | 2 / 84 / 1 | **0 / 98 / 39** | 6 / 124 / 7 | **0 / 42 / 14** | 8 / 122 / 7 | 4 / 82 / 1 | **0 / 91 / 46** | 0 / 16 / 0 | 2 / 54 / 2 | **0 / 40 / 14** | 4 / 45 / 5 | **0 / 82 / 27** |

Set B:

| The day's air | liftoff | apogee height | apogee time | top speed | landing | flight time | descent rate | top acceleration | burnout | drogue rate | main opening | main rate |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| colder than −10 K | 6 / 89 / 2 | **39 / 124 / 0** | 9 / 151 / 3 | 6 / 46 / 0 | 8 / 149 / 6 | 5 / 88 / 4 | **39 / 124 / 0** | 1 / 12 / 0 | 5 / 56 / 2 | **20 / 53 / 0** | 4 / 66 / 3 | **34 / 102 / 0** |
| −10 to +10 K | 14 / 294 / 18 | **0 / 526 / 0** | 35 / 455 / 36 | **2 / 165 / 0** | 22 / 484 / 20 | 30 / 281 / 15 | **0 / 526 / 0** | 5 / 46 / 4 | 15 / 174 / 11 | **0 / 212 / 0** | 7 / 191 / 14 | **0 / 417 / 0** |
| warmer than +10 K | 7 / 84 / 6 | **0 / 115 / 41** | 7 / 146 / 3 | **0 / 51 / 16** | 8 / 141 / 7 | 7 / 86 / 4 | **0 / 110 / 46** | 0 / 20 / 2 | 5 / 51 / 6 | **0 / 51 / 16** | 10 / 55 / 2 | **0 / 94 / 29** |

### With the day's air given

When the flyer gives the pad's temperature, `hpr_flightdata::readings::known_air` corrects the apogee height, the top speed and the mean descent rate for it: the log's heights above the pad times the pad's temperature over the standard atmosphere's at the pad's pressure altitude, exact for air that keeps the standard's lapse, as the synthetic flights' does (ADR-409). The pad's pressure altitude comes from the log's pressure, or, for a logger that writes heights alone, from the pad's pressure the flyer gives. Each flight's given air is drawn on a stream of its own: the pad's true temperature off by the thermometer's ±2 K, evenly, and, where the log has no pressure, the pad's pressure off by ±1 hPa. The real air doesn't keep the standard's lapse, so the flight's corrected apogee height and descent rate are then moved by the share that leaves on a height at its apogee, drawn for the band of its day's offset at the pad (the pad's true temperature less the standard's at the pad's pressure altitude, as the soundings' bands are taken) from the percentiles of that error on IGRA's soundings at nine US stations, afternoon and late morning equally (`docs/research/known-air-height-error.md`): on cold days it reads low, on warm afternoons high. Its corrected top speed is moved by the share the same soundings leave on a speed at the height the top speed is flown at, drawn at the same probability (`docs/research/known-air-speed-error.md`): at the pad it reads low. Each band of the day's offset has its own shares, fitted on the calibration set's flights of that band as the others are, of the reading's bound scaled as the reading is. One end is taken farther out: on days colder than −10 K the apogee height's and the descent rate's 5% share, past which the truth lies above the interval, the flattering side. It is the 8th lowest of the band's 283 shares, Wilks's rank for a one-sided 95/95 bound, where the split-conformal rank, which every other end takes of its own band's shares, would be the 14th (ADR-416, #1786). With 95% confidence over the flights fitted, no more than 5% of truths lie above the interval on synthetic days drawn as that band's are. Sets A and B prompted the rank, so their counts below are not an independent test of it. The flyer's thermometer, with 0.1 K more for the pad's pressure altitude, can put a day within 2.1 K of a band's edge on either side of it. There the library takes the lower of the two bands' 5% shares and the higher of their 95% shares (#1786), so its interval holds what the day's own band's would. A reading **holds** when the test above passes on the set as a whole and on each band of the day's offset at the pad, the bands the tables below count by; its probes must fail on sets A and B together (below). A top speed whose correction reaches 227.7 m/s is withheld, as the reading itself would be.

| Reading | The day's air | Readings fitted | 5% share | 95% share |
|---|---|---:|---:|---:|
| apogee height | colder than −10 K | 283 | -0.944 | 0.0904 |
| apogee height | −10 to +10 K | 1095 | -0.373 | 0.23 |
| apogee height | warmer than +10 K | 260 | -0.0969 | 0.33 |
| top speed | colder than −10 K | 81 | -0.0538 | 0.179 |
| top speed | −10 to +10 K | 383 | -0.0486 | 0.163 |
| top speed | warmer than +10 K | 96 | -0.055 | 0.192 |
| descent rate | colder than −10 K | 283 | -0.739 | 0.0714 |
| descent rate | −10 to +10 K | 1095 | -0.306 | 0.183 |
| descent rate | warmer than +10 K | 260 | -0.0814 | 0.261 |

Below / inside / above, and in bold where a band's counts fail the test.

| Set | Reading | Compared | Below / inside / above | colder than −10 K | −10 to +10 K | warmer than +10 K | Withheld | Result |
|---|---|---:|---:|---:|---:|---:|---:|---|
| A | apogee height | 820 | 27 / 765 / 28 | 1 / 125 / 6 | 17 / 517 / 20 | 9 / 123 / 2 | 180 | holds |
| A | top speed | 269 | 8 / 252 / 9 | 0 / 34 / 0 | 8 / 174 / 8 | 0 / 44 / 1 | 731 | holds |
| A | descent rate | 819 | 31 / 757 / 31 | 1 / 126 / 5 | 21 / 510 / 22 | 9 / 121 / 4 | 181 | holds |
| B | apogee height | 845 | 29 / 782 / 34 | 3 / 152 / 5 | 19 / 491 / 25 | 7 / 139 / 4 | 155 | holds |
| B | top speed | 268 | 6 / 251 / 11 | 0 / 47 / 3 | 4 / 151 / 7 | 2 / 53 / 1 | 732 | holds |
| B | descent rate | 845 | 37 / 775 / 33 | 2 / 150 / 8 | 26 / 487 / 22 | 9 / 138 / 3 | 155 | holds |

Truths above the interval on sets A and B together, of the readings compared, by the day's air: the flattering side, where the corrected reading is low. None may pass 1 in 20 (ADR-416).

| Reading | colder than −10 K | −10 to +10 K | warmer than +10 K |
|---|---:|---:|---:|
| apogee height | 11 of 292, 3.77% | 45 of 1089, 4.13% | 6 of 284, 2.11% |
| top speed | 3 of 84, 3.57% | 15 of 352, 4.26% | 2 of 101, 1.98% |
| descent rate | 13 of 292, 4.45% | 44 of 1088, 4.04% | 7 of 284, 2.46% |

The probes on sets A and B together, their counts summed: a set's top speeds number under 300, too few for the test to tell an interval narrowed to 0.8 from its own. ADR-409 takes ADR-257's remedy for a coverage test a correct implementation fails, the flights doubled on a second seed fixed the same way, which set B is, to these probes. Each must fail the test. Below / inside / above.

| Reading | narrowed to 0.8 | widened to 1.25 | shifted down one standard error |
|---|---:|---:|---:|
| apogee height | 172 / 1381 / 112, fails | 6 / 1635 / 24, fails | 0 / 1358 / 307, fails |
| top speed | 32 / 457 / 48, fails | 7 / 520 / 10, fails | 0 / 379 / 158, fails |
| descent rate | 183 / 1379 / 102, fails | 13 / 1626 / 25, fails | 0 / 1388 / 276, fails |
