# How often the apogee ranges hold the logs

Written by `cargo xtask apogee-ranges`; do not edit (M2.8a, decision record [ADR-386](../../docs/decisions/0386-m2-8-in-two-the-ranges-coverage-measured-first.md)). A Monte Carlo run flies a design many times with its inputs scattered, and gives a range of apogees. A 90% range says that nine real flights in ten end inside it. This page counts whether they do. Each flight of the private collection that is [compared with its log](fixture-flights.md) is flown 1,000 times more, its inputs drawn about the design file's values, and the logged apogee is placed against that run's 50% and 90% ranges. The collection's license allows only aggregates, so no flight is named or numbered here.

How far to trust it: the counts are of 60 flights, 23 of them held out, so each share comes with wide bounds, and the flights are the ones fliers chose to publish with a design file and a log. The spreads are stated ones, taken from published figures before any count was made, and nothing was fitted to these flights.

## The run

- **The flights:** each flight as the [collection's report](fixture-flights.md) flies it: the design as read, in the day's ERA5 air and wind, from its rail, nothing deployed. The run is the one `hpr mc` flies: every input an independent normal draw about its value, one random stream a sample and input. A flight's seed is the first eight bytes of the SHA-256 of its id followed by `ADR-386`.
- **A range** at 50% runs from the run's 25% point to its 75% point, and at 90% from its 5% point to its 95% point, of the height the center of mass climbed. The logged apogee is that height too, as the collection's report reads it from the log.
- **A sample that fails** can't help a range hold: the low edge counts each failed sample as above the run's apogees and the high edge as below them, the narrowest range they could have left. A run with no range left, or one that can't be set up, is a miss.
- **The bounds** on each share are the two-sided 95% Clopper–Pearson interval: the shares of all such flights that this many could have come from. A level outside the bounds is a range these flights show to be wrong; a level inside them is one they can't tell from right.

The standard deviation of each input drawn, the same for every flight:

| input | standard deviation | where it is stated |
|---|---:|---|
| mass without motors | 10.75% | docs/research/as-built-mass-growth.md: over 24 rockets with both a design-file mass and a scale mass, the scale's stands −1.4% to +13.1% from the file's at the quartiles, a standard deviation of 10.75% for a normal spread (the range over 1.349) |
| zero-lift drag coefficient | 16.3% | docs/research/flight-derived-cd.md, §2: 14 published fits of a coasting rocket's drag stand at 0.89 to 1.11 of the design code's at the quartiles, a standard deviation of 16.3% for a normal spread (the range over 1.349); the note behind the run's inputs, docs/research/dispersion-sigmas.md, under What this suggests, item 1, gives 10% to 16% for a design file's drag, and this is its wider end |
| total impulse | 3.56% | docs/research/hpr-lot-impulse.md, §2: 21 AeroTech H to L motors that Tripoli Motor Testing tested a second time differ by a standard deviation of 3.56 points between their two tests; a flown motor stands from 2.5% to 3.56% off its file's curve where each test fired one motor, and that range's wider end is taken; where each test's figure is the mean of three motors the top would be 5.03%, which isn't taken |
| burn time, at the same impulse | 9.2% | docs/research/hpr-burn-time-scatter.md, §3: over 14 AeroTech H to L motors tested again years apart, one test's burn time stands 9.2% from its motor's mean; within one lot and session the same note finds 4.1%, and the wider is taken; docs/research/dispersion-sigmas.md's table lists 10.7% measured in one hobby source and up to 19% assumed in others, which aren't taken |
| rail's angle above the horizon | 1° | docs/research/dispersion-sigmas.md, §5: a tilt of 1° in five of the seven hobby sources that disperse a launch angle, 1.5° and 2° in the other two; each assumes it and none measured it |
| rail's heading | 5° | docs/research/dispersion-sigmas.md, §5: 1° to 5° of heading in the hobby sources that disperse one by a standard deviation, each assumed, and that range's wider end is taken; some draw it evenly over a full turn instead, which isn't taken |

Left at the values flown, each of which would widen a range: the wind and the air, the center of mass, and the altimeter's own scatter. The [decision record](../../docs/decisions/0386-m2-8-in-two-the-ranges-coverage-measured-first.md) says what is known of each one's size. The mass is drawn stage by stage, so a staged rocket's whole mass spreads by less than the figure above. Each bound is rounded outward, the lower one down and the upper one up.

## The 50% range

| flights | count | held | share | 95% bounds | 50% inside the bounds | log below the range | log above the range | no range |
|---|---:|---:|---:|---|---|---:|---:|---:|
| every flight compared | 60 | 23 | 38.33% | 26.07% to 51.79% | yes | 25 | 12 | 0 |
| without the early deployments | 41 | 17 | 41.46% | 26.31% to 57.90% | yes | 12 | 12 | 0 |
| without the flights the catalog proposes below tier A | 49 | 19 | 38.78% | 25.19% to 53.77% | yes | 19 | 11 | 0 |
| the calibration half | 37 | 16 | 43.24% | 27.09% to 60.52% | yes | 12 | 9 | 0 |
| the held-out half | 23 | 7 | 30.43% | 13.21% to 52.92% | yes | 13 | 3 | 0 |

## The 90% range

| flights | count | held | share | 95% bounds | 90% inside the bounds | log below the range | log above the range | no range |
|---|---:|---:|---:|---|---|---:|---:|---:|
| every flight compared | 60 | 51 | 85.00% | 73.42% to 92.91% | yes | 8 | 1 | 0 |
| without the early deployments | 41 | 38 | 92.68% | 80.07% to 98.47% | yes | 2 | 1 | 0 |
| without the flights the catalog proposes below tier A | 49 | 43 | 87.76% | 75.23% to 95.38% | yes | 6 | 0 | 0 |
| the calibration half | 37 | 32 | 86.49% | 71.22% to 95.47% | yes | 4 | 1 | 0 |
| the held-out half | 23 | 19 | 82.61% | 61.21% to 95.05% | yes | 4 | 0 | 0 |

A log below its range is a flight the run flew higher than; a log above it, one the run kept lower than.

## The ranges' edges

A right 50% range has a quarter of its logs past each edge, and a right 90% range a twentieth. A range that sits too high for its logs can still hold a share near its level: its misses are then nearly all below it, and its low edge is wrong though the level is inside the bounds above. The bounds here are on the share past the edge, taken the same way, as if the flights were independent. Flights of one design or one flier aren't, so the true bounds are wider.

| flights | edge | logs past it | share | 95% bounds | due | due inside the bounds |
|---|---|---:|---:|---|---:|---|
| every flight compared | 50% range, low | 25 | 41.67% | 29.06% to 55.12% | 25% | no |
| every flight compared | 50% range, high | 12 | 20.00% | 10.78% to 32.34% | 25% | yes |
| without the early deployments | 50% range, low | 12 | 29.27% | 16.12% to 45.54% | 25% | yes |
| without the early deployments | 50% range, high | 12 | 29.27% | 16.12% to 45.54% | 25% | yes |
| without the flights the catalog proposes below tier A | 50% range, low | 19 | 38.78% | 25.19% to 53.77% | 25% | no |
| without the flights the catalog proposes below tier A | 50% range, high | 11 | 22.45% | 11.77% to 36.63% | 25% | yes |
| the calibration half | 50% range, low | 12 | 32.43% | 18.01% to 49.79% | 25% | yes |
| the calibration half | 50% range, high | 9 | 24.32% | 11.77% to 41.20% | 25% | yes |
| the held-out half | 50% range, low | 13 | 56.52% | 34.49% to 76.81% | 25% | no |
| the held-out half | 50% range, high | 3 | 13.04% | 2.77% to 33.59% | 25% | yes |
| every flight compared | 90% range, low | 8 | 13.33% | 5.93% to 24.60% | 5% | no |
| every flight compared | 90% range, high | 1 | 1.67% | 0.04% to 8.94% | 5% | yes |
| without the early deployments | 90% range, low | 2 | 4.88% | 0.59% to 16.54% | 5% | yes |
| without the early deployments | 90% range, high | 1 | 2.44% | 0.06% to 12.86% | 5% | yes |
| without the flights the catalog proposes below tier A | 90% range, low | 6 | 12.24% | 4.62% to 24.77% | 5% | yes |
| without the flights the catalog proposes below tier A | 90% range, high | 0 | 0.00% | 0.00% to 7.26% | 5% | yes |
| the calibration half | 90% range, low | 4 | 10.81% | 3.02% to 25.42% | 5% | yes |
| the calibration half | 90% range, high | 1 | 2.70% | 0.06% to 14.17% | 5% | yes |
| the held-out half | 90% range, low | 4 | 17.39% | 4.95% to 38.79% | 5% | yes |
| the held-out half | 90% range, high | 0 | 0.00% | 0.00% to 14.82% | 5% | yes |

## Where the logs fall in their runs

Each flight is counted in the tenth of its run its logged apogee falls in: the first column counts the logs below the lowest tenth of their run's apogees, the last those above the highest. Runs whose ranges hold as often as they say fill the ten evenly. The offset is the median, over the flights, of the logged apogee less the run's median, as a share of that median.

| flights | median offset | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| every flight compared | -5.23% | 13 | 6 | 12 | 7 | 5 | 2 | 2 | 2 | 7 | 4 |
| without the early deployments | -3.64% | 3 | 3 | 12 | 4 | 4 | 1 | 1 | 2 | 7 | 4 |
| without the flights the catalog proposes below tier A | -4.95% | 11 | 5 | 9 | 5 | 4 | 1 | 2 | 2 | 7 | 3 |
| the calibration half | -2.20% | 4 | 5 | 5 | 5 | 5 | 2 | 1 | 2 | 5 | 3 |
| the held-out half | -9.42% | 9 | 1 | 7 | 2 | 0 | 0 | 1 | 0 | 2 | 1 |

## How wide the runs are

Each width and standard deviation is a share of its run's median apogee; the medians are over the set's flights.

| flights | median width of the 50% range | median width of the 90% range | median standard deviation | least | most |
|---|---:|---:|---:|---:|---:|
| every flight compared | 13.59% | 34.25% | 10.60% | 9.02% | 17.69% |
| without the early deployments | 13.58% | 33.83% | 10.45% | 9.02% | 14.93% |
| without the flights the catalog proposes below tier A | 13.58% | 33.91% | 10.53% | 9.09% | 17.69% |
| the calibration half | 13.53% | 34.59% | 10.67% | 9.02% | 15.96% |
| the held-out half | 13.71% | 33.91% | 10.45% | 9.09% | 17.69% |

## Samples that failed

| flights | samples | failed | flights with a failed sample | runs that couldn't be set up |
|---|---:|---:|---:|---:|
| every flight compared | 60,000 | 0 | 0 | 0 |
| without the early deployments | 41,000 | 0 | 0 | 0 |
| without the flights the catalog proposes below tier A | 49,000 | 0 | 0 | 0 |
| the calibration half | 37,000 | 0 | 0 | 0 |
| the held-out half | 23,000 | 0 | 0 | 0 |
