# The open benchmark

Score any rocket simulator on 12 public real flights by one rule, and see how HPR Sim and
OpenRocket did.

This page is for anyone who writes a simulator or chooses one. Each flight comes with its design,
its motor, its launch, its weather and its altimeter's log. A simulator answers with one
number a flight, the apogee. One command then holds every simulator's answers to the logs in the
same way. HPR Sim's own claims about its accuracy can be checked here, and beaten.

> **How far to trust it.** The scores are measured errors, on flights that really flew. But 12
> flights are few, so a small gap between two simulators may be luck. Seven of the 12 altimeters
> are assumed to be barometric (evidence rows [G21](evidence.md#g21) and [G39](evidence.md#g39)),
> and none is calibrated. The logged apogees are public, so a score can't show how a simulator does
> on a flight nobody has seen. HPR Sim was developed with these flights in view, which favors it,
> and so does [one rule in its drag](#scores). Some inputs [aren't known](#the-flights). No score
> says a rocket is safe to fly: that's for the safety code and your range safety officer.

## Scores

The first number to read is the mean absolute error: the average miss, high or low, as a share of
the logged [apogee](glossary.md#apogee). The mean error keeps the signs, so it shows a lean: minus
is too low. The full figures are in the [committed report][report].

<!-- benchmark: scores; written by `cargo xtask benchmark` from validation/reports/benchmark.json; do not edit -->

| Simulator | Flights flown | Mean absolute apogee error, % | Mean apogee error, % | Flights within 5% |
|---|---:|---:|---:|---:|
| HPR Sim 0.2.3 | 12 | 8.8 | −4.6 | 3 |
| OpenRocket 24.12 | 12 | 9.3 | −6.0 | 4 |

On the 12 flights flown by both, of 11 rockets, HPR Sim's mean absolute error is 0.4 points smaller than OpenRocket's. HPR Sim came closer on 7 and OpenRocket on 5. The 95% interval on that difference runs from 1.6 points in HPR Sim's favor to 0.6 points in OpenRocket's. It holds zero, so these flights don't settle which one is closer.

**One rule in HPR Sim's drag favors it here.** While a motor burns, HPR Sim takes the motor case's area off the drag of the rocket's base. OpenRocket keeps the whole base, and wind-tunnel tests don't support HPR Sim's rule. It makes HPR Sim's apogees higher, and most of them here are too low. Changing the rule is [open work](https://github.com/nrdptel/fusionspace-eridanus/issues/633). With the whole base kept, HPR Sim would have scored:

| With the whole base kept | Mean absolute apogee error, % | Mean apogee error, % | Flights it came closer on |
|---|---:|---:|---:|
| HPR Sim | 9.3 | −6.1 | 4 |
| OpenRocket, as above | 9.3 | −6.0 | 8 |

The two are then level, so that rule is all of HPR Sim's lead.

<!-- benchmark: scores end -->

The interval comes from a paired bootstrap. It draws the rockets again at random, with repeats,
10,000 times, and takes the difference each time. The rockets are drawn whole, because two flights
of one rocket share whatever its design file gets wrong
([why by rocket][adr-279]). With 11 rockets it's approximate, and may be too narrow.

HPR Sim and OpenRocket each flew their own drag, from the design. OpenRocket can't take a measured
column of air, only the standard atmosphere set to the pad's temperature and pressure. It also
works out its own moments of inertia. So its errors include both differences, as they would for
you. OpenRocket read the `.ork` files. HPR Sim read the same airframes in its own format, but for
Macie XL's `.ork`.

HPR Sim has had these logs' help. A correction fitted to other flights, a 0.94 scale on every
motor's impulse, was turned down because these flights got worse with it. It would have taken HPR
Sim's average miss here from 8.8% to 11.9%, behind OpenRocket's
([how it was fitted and judged](physics/flight-fit.md#apogee-from-the-boost)). So HPR Sim's file
names all 12 logs as used. OpenRocket's file names none: this project flew it and set nothing by
them. What its developers used isn't known here.

How the flights are counted matters too. The report also scores the nine flights flown in their own
day's air, and every log read as a true height. HPR Sim flies its own base-drag rule in all of
these. HPR Sim's average miss is the smaller on each of those, by no more than 0.2 points. With both
changes at once, OpenRocket's is, by 0.3 points ([the scores table][report]).

Simulators are listed by flights flown, then by mean absolute error. One that flew fewer flights
can't pass one that flew more.

## The flights

EuRoC is the European Rocketry Challenge, held in Portugal.

<!-- benchmark: flights; written by `cargo xtask benchmark` from validation/reports/benchmark.json; do not edit -->

| Flight | Logged apogee, m (ft) | HPR Sim's apogee error, % | OpenRocket's apogee error, % |
|---|---:|---:|---:|
| Bella Lui, EPFL Rocket Team, 2020 | 459 (1,506) | +1.1 | +0.6 |
| NDRT 2020, Notre Dame Rocketry Team | 1,320 (4,331) | +10.4 | +8.0 |
| Prometheus, Western Engineering, Spaceport America Cup 2022 | 3,896 (12,782) | −9.2 | −12.4 |
| Juno III, Projeto Jupiter, Spaceport America Cup 2023 | 3,152 (10,341) | −5.5 | −10.1 |
| Cavour, Politecnico di Torino, EuRoC 2023 | 2,785 (9,137) | +5.8 | +4.6 |
| Genesis, EuRoC 2023 | 2,917 (9,570) | −5.9 | −7.4 |
| Lince, EuRoC 2023 | 3,588 (11,772) | +3.9 | +2.4 |
| Astra, Faraday Rocketry UPV, EuRoC 2022 | 3,249 (10,659) | −6.5 | −6.8 |
| Andromeda, Aristotle Space and Aeronautics Team, EuRoC 2022 | 3,439 (11,283) | +4.1 | +3.8 |
| Erebus 11, BME Suborbitals, EuRoC 2022 | 3,002 (9,849) | −8.1 | −9.3 |
| Macie XL, flight 1 | 843 (2,766) | −16.2 | −16.4 |
| Macie XL, flight 2 | 978 (3,209) | −29.2 | −29.3 |

<!-- benchmark: flights end -->

**Some of these misses may be the inputs', not the simulators'.** Not everything about a flight is
known:

- Andromeda flew with air brakes, and no record says when they opened. Its motor file is also
  stronger than the motor it's named for.
- No record gives Macie XL's day, its rail or its weighed mass. Its two flights are the largest
  misses, for both simulators.
- Prometheus is flown in the air of a year after its flight.

Seven of the 12 haven't been checked for gaps like these, so the list may not be complete.
[`cases.json`][cases] records what was found for the other five.

These are the same flights as in [Real flights](accuracy.md#real-flights), which says how each
was chosen and what HPR Sim's misses may come from. Ten are university rockets from RocketPy's
documentation. The other two are one flyer's rocket, from its public OpenRocket file.

Everything about a flight is in [`cases.json`][cases], or in a file it names:

- **Design:** an OpenRocket `.ork` file. The ten made here hold the airframe alone, with no
  motor and no parachute. Each is also there in HPR Sim's own JSON. Don't fly the motor in that
  JSON: it can be a stand-in for the flight's.
- **Motor:** a link to its thrust file, with the cut or the scaling the flight needs, and the
  impulse it should come to. Take only the thrust from the file. The weights at its top are often
  not the flight's. For five flights its diameter differs from the `case_diameter_m` in
  `cases.json`, which HPR Sim's drag uses ([the list][readme]).
- **Mass and balance:** without the motor, at liftoff and at burnout. They say what the motor
  adds. Check yours against them before you fly. The moments of inertia are there too, since an
  OpenRocket file has nowhere to state them.
- **Weather:** a table of pressure, temperature and wind by height, from the
  [ERA5](format/era5.md) record. For nine flights it's the day and hour their example gives.
  Prometheus flew in June 2022, and its example reads a file of June 2023. No record gives Macie
  XL's days, so its two flights use the standard atmosphere and the steady wind saved in its file.
- **Log:** a link, with the apogee read from it and how it was read.

[What each field means][readme], with its unit and its sign, is listed beside the files.

Each file is listed with its source, its SHA-256 hash and what it may be used under. RocketPy's
thrust files state no license, and neither do its logs, so they're linked and not copied. Its
notebooks each name a person who gave permission to use the log. That permission was given to
RocketPy, so ask the team before you republish one. The weather is Copernicus data under CC BY 4.0.

## The rule

A simulator gives the greatest height its rocket's center of mass reaches above where it started
on the pad. It's a true height, in meters.

The scorer turns that into what the altimeter would have read. A
[barometric altimeter](glossary.md#barometric-altimeter) measures pressure, and reports the height
at which the [standard atmosphere](glossary.md#standard-atmosphere) has that pressure. On a warm
day it reads low, on a cold one high. In air 20&nbsp;K warmer than the standard it reads 6.5% less than
the height climbed
([the worked example](physics/atmosphere.md#pressure-altitude-what-a-barometric-altimeter-reads)).

So the scorer takes the pressure of the case's own air at the simulator's height
([how a table is read][readme]). It reads that as an altitude in the standard atmosphere, and
takes away the same reading at the pad. Then:

$$
\begin{aligned}
\text{error} &= \frac{\text{reading}}{\text{logged apogee}} - 1
\end{aligned}
$$

The scorer does this step for every simulator, from the same table of air. A simulator that
reported its own pressure altitude would bring its own atmosphere into the score.

## Score your simulator

You need a copy of [the repository][repo] and [Rust](https://rustup.rs). No account, and nothing
is sent anywhere.

1. Fly each case from [`cases.json`][cases]: its design, motor, mass, site and rail, in its
   weather. Leave the recovery closed until the apogee. What a case doesn't state is your
   simulator's to choose.
2. Write the heights to a predictions file, as below. Answer every case, by its `id` in
   `cases.json`: with `apogee_m`, or with `not_flown` and the reason.
3. Score it:

   ```text
   cargo xtask benchmark --score my-simulator.json
   ```

   It prints each flight's reading and error, then the means. It writes nothing.

Two of the 12 answers are shown here. A file that leaves any out is refused.

```json
{
  "format": "fusionspace-hpr-benchmark-predictions",
  "cases_version": 1,
  "simulator": "My simulator",
  "simulator_version": "2.1",
  "how": "each airframe and motor typed in by hand, with the case's weather table",
  "drag": "its own, from the design",
  "logs_used": [],
  "predictions": [
    { "case": "bella-lui", "apogee_m": 500.0 },
    { "case": "juno-iii", "not_flown": "it can't stretch a thrust curve" }
  ]
}
```

`logs_used` names the cases whose logs you used to set, choose or turn down anything: a drag, a
mass, a wind, a correction. Comparing a finished result with a log doesn't count. Changing
something, or leaving it as it was, because of what a log said does. The report prints it under
the scores, with your `how`. Nobody can check it, so it rests on your word.

To have a simulator listed here, add its file to the [predictions folder][predictions]. Run
`cargo xtask benchmark`, then `cargo xtask scoreboard`. Open a pull request with the file and what
those commands write. Say in its `how` how each flight was flown, and what you chose yourself.
HPR Sim's file is there, and so is OpenRocket's, with [the script that flew it][openrocket-script].

The cases have a version, 1 today. It goes up when a flight, a logged apogee, an input or the
rule changes. Scores on different versions don't compare.

## What it leaves out

- Flights nobody has seen. Every log here was public before any simulator was scored. Predictions
  written before the log is read are a separate piece of work
  ([held-out flights](decisions-and-roadmap.md#m2-7)).
- Speed, stability, drift and descent.
- Fast flights. None of the 12 is clearly supersonic. The fastest in HPR Sim, Andromeda, reaches
  Mach 1.02 ([real flights' report][real-report]). So a score says nothing about drag well past
  the speed of sound.
- What the designs get wrong. The examples give no finish, no fin thickness and no size for the
  rail buttons. So in the ten made here these are filled in, with nearly all the fins' edges
  ([what was filled in][readme]). They change the drag. A simulator can match a log for the wrong
  reason.
- RocketPy's own score. It takes a rocket's drag as an input, and its documentation flies ten of
  these flights on curves the examples give. Scoring it by this rule is planned
  ([the other tools' cells](decisions-and-roadmap.md#m2-9)).

The choices behind the benchmark, and what was turned down, are in
[its decision record][adr-471].

[adr-279]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0279-the-2026-10-17-review-fin-flutter-held-to-measurement.md
[adr-471]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0471-the-open-benchmark-one-number-a-flight-one-rule.md
[cases]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/benchmark/cases.json
[openrocket-script]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/benchmark.py
[predictions]: https://github.com/nrdptel/fusionspace-eridanus/tree/main/validation/benchmark/predictions
[readme]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/benchmark/README.md
[real-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md
[repo]: https://github.com/nrdptel/fusionspace-eridanus
[report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/benchmark.md
