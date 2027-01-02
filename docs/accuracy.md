# Accuracy

Judge how far to trust HPR Sim's numbers from its checks against other programs and real flights,
model by model, with every known gap.

This page gathers every check HPR Sim has passed so far, and every known gap, in words and
numbers. [Trusting a simulation](trusting-a-simulation.md) explains what they mean for a flier.

**When both codes fly the same drag ([same-drag](glossary.md#same-drag-and-predicted-mode)), HPR
Sim's whole flights match RocketPy's in height, speed and time. Without wind they also land where
RocketPy's do. In wind they agree for a rocket that leaves the rail fast. For one that leaves it
slowly they differ, in large part because HPR Sim includes a sideways force on the body that
RocketPy leaves out.**

With each code's own drag ([predicted](glossary.md#same-drag-and-predicted-mode)), HPR Sim's heights
differ from RocketPy's by −11.371% to +9.381% ([report][report]). The larger gaps are where its drag
differs most from the example's.

Against MAPLEAF, a third open-source simulator, HPR Sim flew three subsonic flights straight
up in calm air. On the same drag and gravity, the two codes' apogees agree within 0.03 m (0.1 ft).
That's less than MAPLEAF's own apogee moves between its two time steps. With each code's own drag they
differ by −0.97% to +6.73%. Neither code is the truth: this compares the two, not either with a
real flight ([MAPLEAF](#three-flights-against-mapleaf), [report][mapleaf-report]).

**Against the logs of 12 public real flights, HPR Sim's apogees miss by 9.4% on average, outside
the 5% target ([evidence row G24](evidence.md#g24)). One by one they miss by −29.68% to +9.36%,
and 7 of the 12 read low** ([real flights](#real-flights), [report][real-report]). Seven were
compared as soon as they were flown. Of their five misses past 5%, four are consistent with HPR
Sim's drag, and one with the motor's impulse. Five were
[predicted first](#predicted-before-compared). All five miss past 5%, and no explanation is
claimed for them. Seven of the 12 altimeters' kinds are assumed, and none is calibrated
(evidence rows [G21](evidence.md#g21) and [G39](evidence.md#g39)).

**Against 60 more flights from a private collection, HPR Sim's apogees are +6.2% above the logs on
average. They miss by 10.9% (mean absolute), also outside the target. OpenRocket's are +6.7%
above** ([private collection](#real-flights-of-the-private-collection), [report][fixture-report]).

**On those 60 flights, with wide input spreads taken from published figures, a Monte Carlo run's
90% apogee range held the logged apogee on 51 (85.00%, bounds 73.42% to 92.91%) and its 50% range on
23 (38.33%, bounds 26.07% to 51.79%). Most misses were flights that ended below the range**
([how often the ranges hold](#how-often-the-apogee-ranges-hold-the-logs), [report][ranges-report]).

No flight here is blind yet: all were seen during development. [Blind
flights](decisions-and-roadmap.md#m2-7) will be predicted before their logs are read. Five of the
public flights had their predictions merged before they were compared
([predicted before compared](#predicted-before-compared)). They aren't blind either: their measured
apogees were already public.

> **How far to trust it.** Comparisons, most of them with other programs. Agreement with RocketPy or
> OpenRocket shows that HPR Sim computes what they compute, not that any of them matches the world.
> Only the real flights are measurements, and on them the apogee misses by more than the 5% target
> on average ([public][real-report], [private][fixture-report]).
>
> The [census](#the-census) adds no evidence of its own. It's exactly as good as the reports it
> counts. Where a number matters, plan with the whole
> range a row gives, not one figure, and log the flight with your own altimeter.

What has been checked so far:

- Each model on its own, against exact answers, its published source and, in places,
  [RocketPy](glossary.md#rocketpy), an open-source flight simulator.
- The descent under a parachute, against RocketPy, for five rockets.
- Whole flights from the pad to the ground, against RocketPy, for six rockets flown with one
  declared drag coefficient. One flies past Mach 1.
- The same flights with each code's own drag, reported against a target rather than gated, the one
  past Mach 1 included.
- Twelve public real flights, ten of them flown in ERA5 weather, nine in their own day's. Their apogees are
  compared with their altitude logs, and for seven the climb too ([real flights](#real-flights)).
- Those public flights by OpenRocket, scored by the same rule as HPR Sim's
  ([the open benchmark](benchmark.md)).
- 60 more real flights of a private collection, flown by HPR Sim and OpenRocket in the weather of
  their day. They're compared with their logged apogees as aggregates
  ([private collection](#real-flights-of-the-private-collection), [report][fixture-report]).
- The normal force and center of pressure from Mach 0.6 to 4.63, against NASA's wind-tunnel tests
  of a sounding rocket. Also against [RASAero II](glossary.md#rasaero-ii), another code
  ([fixture][nf-fixture]). And from Mach 1.08 to 3.15 against free flights of the Basic Finner, a
  standard finned test body, in a Canadian aeroballistic range
  ([Aerodynamics](physics/aero.md#the-basic-finners-normal-force-against-drevs-range)).
- Drag from Mach 0.6 to 4.63 against the same wind-tunnel tests, the forebody only
  ([Aerodynamics](physics/aero.md#drag-against-the-arcas-robin-wind-tunnel)). And the drag and
  pitch damping from Mach 1.08 to 3.15 against the Basic Finner's free flights
  ([Aerodynamics](physics/aero.md#the-basic-finners-drag-and-pitch-damping-against-drevs-range)).
- A boattail's own drag and its base pressure, from Mach 0.3 to 3.24, against measured boattails
  in six NACA and NASA reports ([drag fixture][drag-fixture]).
- The roll that [canted](glossary.md#cant) fins give, from Mach 1.5 to 4.63, against NASA's
  Arcas Robin wind-tunnel tests. The roll damping from Mach 1.5 to 3, against the Basic Finner's,
  a standard finned test body ([roll fixture][roll-fixture]).
- Drag from Mach 0.1 to 2.0 against the curves labeled RASAero II in RocketPy's example rockets
  ([Aerodynamics](physics/aero.md#drag-against-rasaero-ii-through-mach-2)). Drag from Mach 0.5 to
  3.2 against a worked example in MIL-HDBK-762, the U.S. Army's handbook for designing unguided
  rockets ([Aerodynamics](physics/aero.md#drag-against-mil-hdbk-762s-sample-calculation)).
- The readings `hpr analyze` takes from a flight log, against an invented log whose every
  reading is known ([evidence row G10](evidence.md#g10)). Each is within the bound its rounding
  and filter allow ([Flight-log readings](physics/log-readings.md#checked-against)).

Every number here links to the page or file it comes from. [Checking a claim](checking-a-claim.md)
shows how to follow one back to its source and its test, and
[how the site keeps the two in step](checking-a-claim.md#rules-that-keep-the-trail-honest).

## The census

**In short: the census counts the numbers the validation reports hold HPR Sim to, once each. It
says what each group was compared with, how, how many flights it holds and how fast they flew.
It's also a check: CI fails when any of those numbers moves, better or worse, until the change is
accepted with a written reason.**

CI flies the harness's RocketPy comparisons again on every change. The OpenRocket and
real-flight reports need files that CI doesn't have, so CI holds their committed numbers. A change
to the code that would move them is caught only when someone runs them again and commits the result.

<!-- census: written by `cargo xtask census --accept` from validation/reports/census.json; do not edit -->

| compared with | kind | held to | flights (speed) | result |
|---|---|---|---|---|
| [RocketPy 1.13.0](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): descents under a parachute | code-to-code, same inputs | gate: each metric's tolerance, 0.1% to 3% | 5 descents | 30 of 30 gated metrics pass |
| [RocketPy 1.13.0, patched](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): whole flights on the same drag | code-to-code, same inputs | gate: each metric's tolerance, 0.05% to 3% | 9 flights (8 subsonic, 1 transonic) | 145 of 145 gated metrics pass; apogee −0.08% to +0.29%; 8 not scored, each for a written reason |
| [RocketPy 1.13.0, patched](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): whole flights, each code on its own drag | code-to-code, each code's own drag | target: each metric's tolerance, 0.1% to 3%, reported, not enforced | 6 flights (5 subsonic, 1 transonic) | 75 of 102 metrics within target; apogee −11.37% to +9.38% |
| [OpenRocket 24.12](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): calm flights of OpenRocket's examples | code-to-code, each code's own model | no target; an apogee more than 5% off needs a written cause | 54 flights (53 subsonic, 1 transonic); 3 more not flown | apogee −5.39% to +53.82%; apogee within 5% on 46 of 53, largest speed within 5% on 52 of 53, margin within 0.2&nbsp;calibers on 52 of 53, launch mass within 1% on 54 of 54, mass at rod clearance within 1% on 50 of 54, center of mass at rod clearance within 0.2&nbsp;calibers on 54 of 54; 3 values withheld by the report |
| [OpenRocket 24.12](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): calm flights of the private designs | code-to-code, each code's own model | no target; an apogee more than 5% off needs a written cause | 35 flights (28 subsonic, 6 transonic, 1 supersonic); 2 more not flown | apogee −7.43% to +1.08%; apogee within 5% on 30 of 35, largest speed within 5% on 35 of 35, margin within 0.2&nbsp;calibers on 35 of 35, launch mass within 1% on 35 of 35, mass at rod clearance within 1% on 35 of 35, center of mass at rod clearance within 0.2&nbsp;calibers on 35 of 35 |
| [the public flights' altimeter logs](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): real flights | measured | target: mean absolute apogee error 5% | 12 flights (5 subsonic, 7 transonic) | mean absolute apogee error 9.4% (target 5%, missed); apogee −29.68% to +9.36%; apogee within 5% on 2 of 12, climb's RMS height error within 3% of apogee on 2 of 7 |

<!-- census: end -->

**Reading the table.**

- *Compared with* names the reference and its version ([census][census]):
  [RocketPy](glossary.md#rocketpy), [OpenRocket](glossary.md#openrocket) or the public flights'
  altimeter logs. "Patched" means RocketPy 1.13.0 runs with two fixes from RocketPy's own pull requests.
  They correct the point it takes the burn's turning moments about
  ([whole flights against RocketPy](#whole-flights-against-rocketpy)).
- *Kind* says whether both programs flew the same inputs, each flew its own model, or HPR Sim was
  compared with a measurement.
- *Held to* is what each report holds its numbers to ([gate and target](glossary.md#gate-and-target)).
  A gate fails the run when a number falls outside it. A target is reported: missing it never fails
  the run. The OpenRocket comparisons have neither, only a line past which an apogee needs a written
  cause.
- *Flights (speed)* classes each flight by its largest [Mach number](glossary.md#mach-number):
  subsonic below 0.8, transonic from 0.8 to 1.2, supersonic above 1.2 ([census][census]). For the
  harness's flights that's RocketPy's largest Mach number, and for OpenRocket's flights
  OpenRocket's. For the logged flights it's HPR Sim's own, since a log has none. A configuration an
  OpenRocket report lists and HPR Sim doesn't fly yet is counted as "not flown", with the report's
  reason.
- Four open issues bear on the real flights' rows. The [census][census] lists the rows each
  covers. [#674](https://github.com/nrdptel/fusionspace-eridanus/issues/674) and [#1403](https://github.com/nrdptel/fusionspace-eridanus/issues/1403): some altimeters are taken as barometric (a
  pressure turned into a height) without evidence (rows [G21](evidence.md#g21) and [G39](evidence.md#g39) of the evidence register).
  [#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676): no flight is held out from every choice of model. [#1344](https://github.com/nrdptel/fusionspace-eridanus/issues/1344): a
  barometer's port or vent can throw off its reading in the climb. They're explained
  [below](#real-flights).

**What it counts.** Each of these is one row of the census ([census][census]):

- every metric of every case in the harness's report, and each known gap;
- each real flight's apogee, and the RMS of the climb for the seven compared along it;
- each OpenRocket flight's apogee, largest speed, stability margin, mass at launch and at rod
  clearance, and center of mass there, and each configuration not flown.

It leaves out the reports' figures that explain a difference rather than measure one. A real
flight's apogee on its team's own drag is one.

**The check.** The census accepted last is committed, with a page of its own
([census][census]). `cargo xtask validate --check`, which CI runs on macOS, Windows and Linux,
holds every row of the committed reports to it. To run it yourself, clone the repository and run
`cargo xtask validate --check`. It fails when:

- a row's difference moves by more than its slack, in either direction;
- a row's standing changes, for instance a miss that starts meeting its target;
- a row comes or goes, for instance a flight HPR Sim used to refuse and now flies;
- a group's reference changes, such as a new version of OpenRocket.

A row's slack is 0.1% of its scale. For a harness row it's at least the harness's reproduction
bound: the larger of 2e-6 in the metric's own unit and 1e-7 of the value. The scale is the row's own
tolerance where it has one. Otherwise it's the bar of its kind. That's 3% of its reference for a
harness metric not scored, 5% for an OpenRocket apogee or largest speed and 1% for an OpenRocket
mass. It's 0.2 calibers for a stability margin or center of mass, and 5% for a logged apogee. A
logged climb's RMS gets 3% of the apogee, the bound three RocketPy comparisons hold a flight's
height RMS to ([census][census]). For example, a 3% tolerance on a 1,000 m (3,281 ft) apogee allows
30 m (98 ft). The census lets the difference move by 0.03 m (0.098 ft) before it fails.

So the census holds a number to where it was, not to its target. A flight on each code's own drag,
whose bound is only a target, is held that way too ([census][census]). That keeps HPR Sim's own
aerodynamics from drifting unseen inside the target.

**Accepting a change.** `cargo xtask census --accept --reason "<why>"` writes the new census and
the table above. The reason and the list of what changed go into the census page. So a worse
number can still merge, but only in writing, in the change that brings it. An improvement has to
be accepted too. Otherwise it could slip back later without anyone seeing.

### The scoreboard

**In short: the [scoreboard][scoreboard] sets HPR Sim beside OpenRocket and RocketPy, one table
per axis the project judges itself by.** The axes are:

- accuracy against logged flights;
- bias;
- whether predicted ranges hold real flights;
- speed;
- round trips through each tool's design file;
- features;
- steps to a first answer.

Every number is read from a committed report. Many cells aren't measured yet. Each says so and
links the milestone that will measure it. On each row where HPR Sim and another tool both are, it
says which is ahead.

It's also a check. CI fails when one of HPR Sim's numbers there gets worse than the one main
holds, counts fewer flights, or stops being measured. The exception is a cell a decision record
accepts for the release the change ships in
([how the scoreboard works](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0240-the-scoreboard.md)).
The other tools' numbers, and HPR Sim's on held-out flights, are shown, not held. `cargo xtask
scoreboard` writes it from the committed reports.

Its steps rows count how many steps it takes to open a design's `.ork` file, fly it once and get
its landing spread. Commands, script lines, clicks and typed entries are each counted apart. These
are counts of documented steps, not timings, and installing isn't counted
([what counts as a step](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0241-steps-to-a-first-answer.md)).

- **HPR Sim:** 2 commands, or 10 lines of Python, from files a test runs, so every counted step
  works ([its steps][steps]). [The app's](app.md) first window isn't counted here yet.
- **OpenRocket 24.12:** 7 clicks to open and fly a design, from its documentation. It has no
  Monte Carlo to spread the landing, and no command or documented script that flies a design
  ([its steps][steps]).
- **RocketPy 1.13.0:** it reads no `.ork` file. A rocket is typed in as Python instead
  ([its steps][steps]).

## Reading the evidence

How the numbers are written, and the four kinds of check they come from.

### How to read the numbers

- **Powers of ten.** Very small and very large numbers are written the way programs print them.
  The number after the `e` says how many places the decimal point moves, to the left when it's
  negative. So 1e-12 is a millionth of a millionth, a 1 in the twelfth decimal place, and 1e6 is a
  million. Both appear in the [Frames](physics/frames.md) rows of the results table below.
- **Absolute differences** carry a unit. They say how far apart two values are, in that unit.
  [Geodesy](physics/geodesy.md)'s round trips return heights within 2e-8 m, twenty billionths of a
  meter.
- **Relative differences** are marked *relative*: the difference as a fraction of the value
  it's compared with. [Gravity](physics/gravity.md) within 2e-14 relative means within two parts
  in a hundred million million. A percentage is a relative difference counted in hundredths.
- **Signs.** A signed difference is HPR Sim's value less the one it's compared with, over that one.
  A plus means HPR Sim's value is the larger in size, a minus the smaller.
- **Known issues.** The reports on real flights and on the apogee from the boost list six open
  issues under *Known issues*, each where it bears on their numbers, with the flights or cells it
  covers. This page names the four on real flights in its census notes and its
  [real flights](#real-flights) part, and [the fit page](physics/flight-fit.md#apogee-from-the-boost)
  adds the two on the boost cut.

### Four kinds of evidence

A model can be checked in four ways, from the weakest to the strongest evidence that it matches
reality. They're set out in the project's [validation plan][plan].

| kind | what is compared | what agreement shows |
|---|---|---|
| **Analytic** | The code against exact answers: formulas solved by hand (closed forms), conservation laws, and round trips (converting a value and converting it back) | The code computes what its equations say |
| **Published source** | The code against a source's printed tables and worked examples | The code implements the source correctly |
| **Another code** | HPR Sim against another simulator, such as RocketPy, flying the same inputs | The two codes agree on the physics; not that either matches reality |
| **Real flights** | HPR Sim against measured flights | The model matches reality, within the flight's own uncertainty, which here is not measured |

The first three check the code. Only the fourth checks the physics against the world.

Twelve public flights have been compared so far, each as a whole. That's the apogee, and for
seven the climb to it, not each model on its own ([real flights](#real-flights)). Two recovery models are also checked
against published drop tests ([Recovery](physics/recovery.md)), and the normal force against
NASA's wind-tunnel tests of the Arcas Robin ([Aerodynamics](physics/aero.md#normal-force-through-mach-1)): measurements,
but not flights.

## Model by model

Which checks each model has passed, then its headline result.

### Where each model stands

A tick means the model has been checked that way; a "no" means it hasn't yet. *In the descents
only* means RocketPy's air density and wind were compared with HPR Sim's at the 23 heights its
parachute descents sample. That was part of the descent comparison, and nowhere else
([Recovery](physics/recovery.md#against-rocketpy)).

| model | analytic | published source | another code | real flights |
|---|---|---|---|---|
| [Frames](physics/frames.md) | ✓ | no | ✓ RocketPy; the codes of NASA's check cases 1 to 3 and 6 to 10 | no |
| [Geodesy](physics/geodesy.md) | ✓ | ✓ | no | no |
| [Gravity](physics/gravity.md) | ✓ | ✓ | ✓ RocketPy; the codes of NASA's check case 1, whose field stops at its second term | no |
| [The magnetic field](physics/magnetic.md) | no | ✓ | no | no |
| [Atmosphere](physics/atmosphere.md) | ✓ | ✓ | ✓ RocketPy, in the descents only; the codes of NASA's check cases 6 to 10 | partial: its pressure altitude against two altimeters' readings of their own pressure, to 0.195 m (0.64 ft) and 1.321 m (4.33 ft, [report][real-report]) |
| [Wind](physics/wind.md) | ✓ | no | ✓ RocketPy, in the descents only; the codes of NASA's check cases 7 and 8 | no |
| [Turbulence](physics/turbulence.md) | ✓ | no | no | no |
| [Design tree](physics/design.md) | ✓ | no | ✓ RocketPy, mass properties only | no |
| [Shapes](physics/shapes.md) | ✓ | no | ✓ OpenRocket, probe parts and the parts catalog | no |
| [Mass properties](physics/mass.md) | ✓ | no | ✓ OpenRocket, the structure without motors, and the parts of its parts catalog | no |
| [Solid motors](physics/motor.md) | ✓ | no | ✓ RocketPy, ThrustCurve.org; OpenRocket for a curve file's own numbers | no |
| [Aerodynamics](physics/aero.md) | ✓ | ✓ Barrowman's examples; MIL-HDBK-762's drag example, fins left out: 10 of 12 within 10%, the body reading 5% to 10% low from Mach 1.2 | partial: drag and the normal force against RASAero II to Mach 2, the drag with the fins and finish guessed and 5% to 15% low faster than sound; and in whole flights, against a target | partial: in the seven flights compared first, four of the five apogees past 5% are consistent with its drag ([real flights](#real-flights), [report][real-report]); wind tunnel ✓: normal force, drag and boattails; the Arcas Robin's drag reads high at every speed |
| [Rigid-body flight](physics/flight.md) | ✓ | no | ✓ RocketPy, with the drag given; and on each code's own drag, against a target; OpenRocket on 53 configurations of its examples ([results](format/ork.md#the-simulators-flights-against-openrockets)); the codes of NASA's check cases 1 to 3 and 6 to 10, on a free body under the cases' damping and drag ([results](physics/flight.md#a-free-body-against-nasas-check-cases)) | partial: 12 public logged flights, as a whole: apogees 9.4% off on average, outside the 5% target ([evidence row G24](evidence.md#g24)) ([real flights](#real-flights), [report][real-report]) |
| [A rocket built a little off](physics/asymmetries.md) | ✓ a shifted thrust line's and a turned fin's force and moment, by hand | no | ✓ RocketPy, what each error moves on thirteen of its example rockets ([report][asymmetries-report]) | no |
| [Time integration](physics/integration.md) | ✓ | no | partial: NASA's check case 2, together with the rigid-body equations, against the two of its codes that agree with each other | no |
| [Recovery](physics/recovery.md) | ✓ | ✓ | ✓ RocketPy | no (drop tests ✓) |
| [Staging](physics/staging.md) | ✓ ignition times, the mass step and momentum, against hand sums | no | ✓ OpenRocket: its two-stage, three-stage, cluster and air-start examples, every flight within 5% but one, the three-stage example on C6 motors, 5.39% low in apogee (three cluster apogees and two three-stage ones against OpenRocket's flight with no parachute, because its parachute opened before apogee) ([results](format/ork.md#staged-clustered-and-air-start-flights)) | no |
| [Moving mass](physics/moving-mass.md) | ✓ the mass properties and the static margin against hand calculations, and both momenta kept in free flight | no | no | no |
| [Released mass](physics/released-mass.md) | ✓ the mass properties after a release against hand calculations, and mass and both momenta kept across it in free flight | no | no | no |
| [Flight metrics](physics/metrics.md) | ✓ the boost's peak, the margins of the page's finless rocket with a boattail (including where a margin is withheld) and the landing placement against hand calculations; max q and top Mach against a 1 ms record; the least margins against 1 ms steps and a scan of every step; the flight margin and the optimum delay against HPR Sim's own models and a flight with no recovery | no | no | no |
| [Fin flutter](physics/flutter.md) | ✓ the scaling in thickness, stiffness and pressure, and the margin at max q against a 1 ms record | ✓ Martin's formula and both of his worked examples reproduced, with his verdicts against his figure 3 band | ✓ RocketPy's function, whose halved constant reads √2 high, and John Bennett's calculator, the same within 0.1% but for one choice of his ([two other calculators](physics/flutter.md#two-other-calculators)) | partial: 92 fins and wings of 85 published designs, measured to flutter in wind tunnels, on rockets and on a dropped bomb: HPR Sim's speed is 76% below to 81% above the onset, which isn't a bound ([held to measurement](physics/flutter.md#held-to-measurement)); none is a hobby rocket's ([evidence row G22](evidence.md#g22)) |
| [Flight-log readings](physics/log-readings.md) | ✓ each reading of an invented flight within the bound its rounding and filter allow | no | partial: one public altimeter log's apogee, read at 1,010 ft against the 1,009 ft the altimeter's software states from the same trace; checked only where the log is fetched, not in CI | no |
| [Synthetic flights](physics/synthetic-flights.md) | ✓ each noise term on a truth built for it, failing when changed | no: the terms are taken from datasheets and public logs, not yet compared with real logs' statistics | no | no |
| [Two logs on one timeline](physics/log-readings.md#two-logs-on-one-timeline) | ✓ the offset within its bound on all 1,139 two-logger and 33 staged synthetic flights that gave one, largest error 0.20 s; its 90% interval passes the coverage test on both two-logger sets, narrowed, widened and shifted each failing | no | partial: [one real pair, a weak check](evidence.md#g35): RocketPy's Prometheus, 0.05 s from the offset its two boards' GPS time gives, where a zero offset would miss by 0.13 s; [no real staged flight](evidence.md#g36) | no |
| [A log against its simulation](comparing-a-flight.md) | ✓ the sign, a barometer's reading on a warm day and the clock on constructed flights; a log of the simulation's own flight leaves an RMS under 1 m (3.3 ft) | no | partial: [6 of the 7 public flights compared along the climb](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md) are reported (the log of the other, Cavour's, starts at launch, so its liftoff can't be read), and each one's simulated apogee, read by the log's reader, stays within 0.5 m (1.6 ft) of the flight's own event; this reports residuals, and checks no claim about them | no |
| [Ghost files](format/ghost-files.md) | ✓ each format read back by outside readers and held to the others within 1 cm (0.39 in); a [simulated track](format/ghost-files.md#a-simulated-flight-beside-the-log) lies on logs made from the same flight within their noise, once the 0.05 s or less between the clocks is taken out; that was shown on invented logs only ([evidence row G44](evidence.md#g44)) | no | ✓ [all 22 real flight logs in RocketPy's repository](evidence.md#g37) with an altitude or a GNSS track: of the 16 logs with a barometer's or a filtered height, 13 peak within 2% of a recorded apogee in RocketPy's notebooks and 3 about 0.3% from its simulated one; the two with only a receiver's altitude 4.9% and 5.9% over | no |
| [The least-squares fit](physics/flight-fit.md) | ✓ each parameter's 90% interval is tested on sets A and B of the synthetic flights, the wind's on logs with a track, sets seen while its model was chosen. All pass but two, which fail on their lower tails. On set B 75 of 1,000 truths lie below the drag scale's, where at most 74 pass: the fitted drag reads high, so a flight predicted with it would come out low. On set A 106 of 1,500 lie below the interval on the wind toward the east, where at most 104 pass, so the real wind can be further toward the west ([how well it holds](physics/flight-fit.md#how-well-it-holds)). Both are recorded gaps ([ADR-368, recorded and not fitted away](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0368-the-fits-drag-interval-fails-set-bs-test-on-the-default-flight-recorded.md); [ADR-495, the wind's](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0495-the-fits-wind-toward-the-east-fails-set-as-test-recorded.md)) | no | no | no: no real flight with its inputs measured apart from its log yet ([evidence row G38](evidence.md#g38)) |
| [The smoother](physics/smoother.md) | ✓ at burnout, the top speed, apogee and a drawn moment, the three sets' cells hold between 95.7% and 100% of the synthetic flights' truths inside its 90% intervals, and no logger's cell fewer than 91.7%; the test sets were seen while its rules were set ([how well](physics/smoother.md#how-well-it-holds)) | no | no | no: no real log with a truth taken apart from it yet ([evidence row G33](evidence.md#g33)) |
| [Interpolation](physics/interpolation.md) | ✓ | no | no | no |
| [Quadrature](physics/quadrature.md) | ✓ | no | no | no |

### Results by model

The headline results, one check to a row. Each model page opens with *In short*. Its verification
section lists every test and its [tolerance](glossary.md#tolerance): how far a result may be from
its reference and still pass.

| model | compared with | how close |
|---|---|---|
| [Frames](physics/frames.md) | RocketPy's starting attitude, worked out from the launch rail's angles, for 8 rail setups | within 1e-12 rad |
| [Frames](physics/frames.md) | an exactly solvable spin whose axis sweeps round a cone (coning), over 1e6 integration steps | attitude within 1e-9 rad |
| [Frames](physics/frames.md) | the codes of NASA's check cases 1 and 2 ([a free body against them](physics/flight.md#a-free-body-against-nasas-check-cases), [report][check-cases]): the height above the ellipsoid read back from the launch frame along a 4.4 km (2.7 mi) fall down the site's vertical on the equator, where the ellipsoid's shape hardly enters, and the Earth's rate turned into the body's axes | with the two named model differences taken off, the largest difference left in any kept code is 0.1364 mm (0.0054 in) of altitude and 0.001005 deg/s of inertial rate, both inside the codes' spread; read at every sample, the rates are left just past it (the rigid-body flight row); the attitude is not compared |
| [Frames](physics/frames.md) | NASA's check cases 9 and 10, a sphere with a constant drag coefficient shot from sea level at the cases' chosen 1,000 ft/s (305 m/s) up and as much east or north for 30 s, kilometers downrange, against six codes' published positions, one left out in case 10 ([a free body against them](physics/flight.md#a-free-body-against-nasas-check-cases), [report][check-cases]) | the position ends 1,980 and 1,977 mm (78 in) from the farthest kept code, inside the codes' spreads of 1,989 and 1,986 mm (78 in); with the gravity and the codes' own air taken off, 0.03830 mm (0.0015 in) and 0.04217 mm (0.0017 in) from the nearest, but 1,991 and 1,988 mm (78 in) from the farthest, just past the spread, so no cause is claimed |
| [Geodesy](physics/geodesy.md) | the ellipsoid values printed in Table 3.5 of the [WGS 84](glossary.md#wgs-84) standard | to their printed digits |
| [Geodesy](physics/geodesy.md#distance-and-bearing-geodesics) | Karney's published test set of 500,000 WGS 84 geodesics, solved both ways | all 500,000 within Karney's 15 nm (nanometers): distance within 11.18 nm, far point within 14.02 nm, heading there within 13.99 nm; the computed bearing and distance, flown forward from the first place, land within 11.26 nm. CI checks every 500th line and the 21 mirror lines; the whole set where downloaded, measured on macOS |
| [A launch site's elevation from a file](elevation.md#how-the-file-reader-is-checked) | GDAL 3.12.2's reading, through rasterio 1.5.2, of seven GeoTIFF files cut from a USGS tile and of the whole tile ([the tests](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-io/tests/geotiff_rasterio.rs)) | the same corner and pixel size to the last bit, the same sums over all 13 million pixels, and the same pixel and value at all 2,368 of 2,800 places on the seven files (9 of them nodata) and all 1,696 of 2,000 on the tile, the rest off the edge; the whole tile only where downloaded |
| [Geodesy](physics/geodesy.md) | round trips at random points from −10 km (−6.2 mi) to +1000 km (621 mi): latitude, longitude and height to Earth-centered x, y, z, and back | latitude within 1e-14 rad, height within 2e-8 m |
| [Gravity](physics/gravity.md) | the WGS 84 formulas, worked to 40 digits by a separate script, at 11 points from the equator to both poles and up to 200 km (124 mi) high | gravity's strength within 2e-14 relative |
| [Gravity](physics/gravity.md) | RocketPy's gravity formula, at 8 points | under 1e-12 relative |
| [Gravity](physics/gravity.md) | NASA's check case 1, a sphere falling for 30 s from 30,000 ft (9,144 m) with no drag, against five codes' published histories, a sixth left out ([a free body against them](physics/flight.md#a-free-body-against-nasas-check-cases), [report][check-cases]) | the altitude ends 19.51 mm (0.77 in) lower, 137 times the codes' spread of 0.1424 mm (0.0056 in). The codes' field stops at its second term; the terms normal gravity holds past it account for 19.50 mm (0.77 in), worked out apart from the flight, which leaves 0.1364 mm (0.0054 in) of a kept code's largest difference, inside the spread |
| [The magnetic field](physics/magnetic.md) | NOAA's test values for WMM2025: the report's 12 test points and NCEI's 100 high-precision points | the 12 to their last printed digit; the 100 to their last digit in declination, inclination, the east component and four rates. The north component differs at 97 points by up to 8e-4 nT, and the horizontal and total intensities by up to as much with it; the down component, moved by the same residue, by up to 3e-6 nT, and the rates of the north, horizontal and total components by up to 2e-6 nT a year. A test places the north component's difference in NCEI's file; the rates' difference has no known cause |
| [Atmosphere](physics/atmosphere.md) | the tables of the 1976 [standard atmosphere](glossary.md#standard-atmosphere), at 32 heights from −2 to 86 km (−1.2 to 53 mi) | every value within 0.1% |
| [Atmosphere](physics/atmosphere.md) | CIPM-2007 (Picard et al., 2008), a published reference formula for the density of humid air that treats air as a real gas, from 15 to 27 °C | humid-air density within 0.047% |
| [Atmosphere](physics/atmosphere.md) | RocketPy's air density, at the 23 heights its descents sample ([Recovery](physics/recovery.md#against-rocketpy)) | within 4e-4 relative |
| [Atmosphere](physics/atmosphere.md) | NASA's check case 6, a sphere with a constant drag coefficient dropped for 30 s from 30,000 ft (9,144 m) through still air, against five codes' published positions, a sixth left out ([a free body against them](physics/flight.md#a-free-body-against-nasas-check-cases), [report][check-cases]) | the position ends 102.6 mm (4.0 in) from the farthest kept code, past the codes' spread of 85.03 mm (3.3 in). The codes don't fly the same air: one's density runs up to 2e-3 above the 1976 standard atmosphere's. The gravity past the codes' second term and each code's own density, flown apart from the flight, leave 77.57 mm (3.1 in) of the farthest kept code's difference, inside the spread; that code is brought inside, not explained |
| [Wind](physics/wind.md) | RocketPy's wind, at the same heights ([Recovery](physics/recovery.md#against-rocketpy)) | each component within 1e-9 m/s |
| [Wind](physics/wind.md) | the drift of RocketPy's four descents with wind ([Recovery](physics/recovery.md#against-rocketpy)) | the distance drifted within 0.3% |
| [Wind](physics/wind.md) | NASA's check cases 7 and 8, case 6's sphere in a steady 20 ft/s (6.1 m/s) wind and in one that grows with height to 70 ft/s (21 m/s) at the start, against five codes' published positions, a sixth left out ([a free body against them](physics/flight.md#a-free-body-against-nasas-check-cases), [report][check-cases]) | the position ends 102.8 mm (4.0 in) and 105.0 mm (4.1 in) from the farthest kept code, past the codes' spreads of 85.24 mm (3.4 in) and 87.74 mm (3.5 in); the same model difference as case 6's leaves 77.63 and 77.68 mm (3.1 in) of the farthest kept code's differences, inside, bringing SIM 1 inside without explaining it |
| [Turbulence](physics/turbulence.md) | the [Dryden](glossary.md#turbulence-dryden) gust spectra, published formulas for how gust strength spreads over wavelength, over 2²⁰ random samples (about a million) | within 4 standard errors (the scatter expected by chance) in every octave band (a range of wavelengths spanning a factor of two): ±1–3% in the wide bands. Unvalidated for rockets ([evidence row G12](evidence.md#g12)) |
| [Design tree](physics/design.md) | a rocket worked by hand, loaded, burning and burnt out | mass within 1e-12 kg, center of mass within 1e-12 m, inertia within 1e-12 relative |
| [Design tree](physics/design.md) | RocketPy, for twelve cases of its example rockets, at the times its equation solver computed the burning grains (up to 60 per case; the thirteenth case, Prometheus's, has a motor with no such times) | mass, center of mass and inertia within 8e-10 relative (the center as a fraction of the rocket's length) |
| [Design tree](physics/design.md) | RocketPy, for all thirteen cases, at 103 even times through the burn and after it, where RocketPy interpolates between its solver's times | mass within 2e-5 relative, inertia within 3e-5 relative |
| [Design tree](physics/design.md) | the propellant mass left in the grains, at both sets of times | within 3e-9 of the initial propellant mass at the solver's times, and within 7e-5 between them |
| [Shapes](physics/shapes.md) | exact formulas (closed forms) for filled noses and transitions | within 1e-10 relative |
| [Shapes](physics/shapes.md) | separately computed high-precision integrals, for 22 noses and transitions | within 1e-12 relative |
| [Shapes](physics/shapes.md) | the same kind of integrals, for 20 hollow shells of a given wall thickness | within 1e-10 relative |
| [Shapes](physics/shapes.md) | [OpenRocket](glossary.md#openrocket) 24.12's mass of three walled probe parts: a conical and an ogive nose and a conical transition ([probes](format/ork.md#inside-a-nose-cone-or-a-transition)) | within 4e-5 relative (the test holds 5e-5) |
| [Mass properties](physics/mass.md) | a cone, a tube, four fins and an off-axis payload, added up by hand | within 1e-11 relative |
| [Mass properties](physics/mass.md) | fin cross-sections, against exact numerical integration | within 1e-13 relative |
| [Mass properties](physics/mass.md) | material densities, converted from the units their sources print | the sources' values, such as white ash at 678 kg/m³ |
| [Mass properties](physics/mass.md#checked-against-openrocket) | [OpenRocket](glossary.md#openrocket) 24.12's structure (every stage, no motor), on 71 compared designs in the current scratch-excluding survey | mass within 1% on 70 and center of mass within 1% of length on 70, the one file outside with a named cause: airfoil fins OpenRocket weighs by a factor, a cause named only when weighing them its way brings the design within both thresholds; pitch inertia within 1% on 63, the 8 outside with no named cause yet but the two copies of OpenRocket's tube fin example (below); roll inertia a median 1.619% apart, which OpenRocket's shortcut for fins accounts for, and on the cluster designs its stacking of their tubes on the axis ([clusters](physics/mass.md#clusters-and-fillets)): with the shortcut in HPR Sim's place the median is 0.000%, and 7 files (4 distinct designs) remain outside 1% with a named cause. |
| [Mass properties](physics/mass.md) | the same survey, tube fins and airfoil fins | A ring of tube fins departs in both inertias, kept on purpose: OpenRocket's roll inertia for it is more than any mass inside the ring could have, and its pitch inertia, per unit of mass, is one tube's own times the number of tubes, with nothing for how far they sit from the axis. On the tube fin example's long tubes that comes out larger, which accounts for HPR Sim's being 1.98% below ([tube fins](physics/mass.md#tube-fins)). HPR Sim's airfoil fins are 19.4% lighter than OpenRocket's, a departure kept on purpose ([fins](physics/mass.md#fins-rail-buttons-and-roll-inertia)). |
| [Mass properties](physics/mass.md) | what a file leaves unsaid (a wall of no thickness, no material) and which override wins, held to OpenRocket's on 32 probe designs, and each fin section and each kind of part alone on 50 more, packed parts among them ([packed parts](physics/mass.md#packed-parts)) | On those that ask what a file leaves unsaid: mass within 0.001%, center of mass within 0.001 mm (0.000039 in), bar an elliptical fin's 0.18%, and an attached tube that writes no thickness (−2.4% on the committed probe; measured in [the `.ork` conventions decision][adr-061]). On the override probes: two rules kept as measured departures, and flags that disagree (4.7 mm (0.19 in)) ([probes](physics/mass.md#what-a-ork-leaves-unsaid-and-overrides)); a stage's override on the lower of two stages, the rocket's inertia across the axis 4.95% and 3.33% over, and 1.6% and 1.1% under with a motor aboard (worked by hand) ([decision][adr-340]) |
| [Mass properties](physics/mass.md) | fin fillets, on 9 of those probes ([fillets](physics/mass.md#fin-fillets), [decision][adr-101]) | agree to 1e-15 in the fillets' mass and center of mass (the test holds 1e-12), the whole probe's pitch inertia up to 0.64% apart |
| [Mass properties](physics/mass.md) | an automatic radius inside a nose cone, on 14 more probes (13 of which HPR Sim flies) | puts every part inside but one packed mass component ([#186](https://github.com/nrdptel/fusionspace-eridanus/issues/186)) at OpenRocket's mass to 1e-14 and station to 1e-15, as the test holds them; the nose cones' and the transition's own walls keep their earlier gaps, up to 4e-5 of mass and up to 3e-6 m ([the format guide](format/ork.md#inside-a-nose-cone-or-a-transition)) |
| [Mass properties](physics/mass.md) | a tube fin set whose radius OpenRocket works out from the body, on 19 more probes | has OpenRocket's radius and wall within 1e-15 and every part's mass within 1e-14 but the one nose cone among those probes, within 5e-5 ([the format guide](format/ork.md#tube-fins-sized-from-the-body)) |
| [Mass properties](physics/mass.md) | [OpenRocket](glossary.md#openrocket) 24.12's mass and center of mass of the parts in its [parts catalog](format/orc.md) that the builder makes (all 3,449 but four it refuses) ([test](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/tests/catalog_openrocket.rs), [The builder](the-builder.md#the-masses-against-openrocket)) | tubes, rings, bulkheads, lugs, parachutes and streamers within 1e-14 of the mass; nose cones and transitions within 1e-3 of the mass, and their center of mass within 1e-3 of the part's length (up to 7e-4 and 1e-3); but four blunt hollow nose cones, up to 5e-3 heavier here and up to 2e-3 of their length apart in center, where the two codes define a wall differently; masses stated in ounces, 8.8 parts in 10 billion apart (OpenRocket's rounded ounce); and one streamer, whose stated mass OpenRocket ignores. A hollow part's shoulder weighs nothing in OpenRocket and has the part's wall here, and is taken out before comparing |
| [Solid motors](physics/motor.md) | [ThrustCurve.org](glossary.md#thrustcurveorg)'s own statistics code (total impulse, burn time, average and peak thrust), on the 412 files that pass the 1% check; the 1,289 that fail have only that check ([the whole catalog](physics/motor.md#the-whole-catalog)) | within 3e-15 relative, reading two or more samples at the same time as a step. ThrustCurve.org's code averages such samples, and on 6 files that moves total impulse, burn time, average or peak thrust, by up to 7% (a peak thrust) ([validation](physics/motor.md#validation)) |
| [Solid motors](physics/motor.md#validation) | [OpenRocket](glossary.md#openrocket) 24.12's own reading of the same 32 curve files (total impulse, peak thrust, the 5%-of-peak burn-time window and the curve's duration) | every one bit for bit equal. Its average thrust divides the window's own impulse by the window where HPR Sim divides the whole curve's, so HPR Sim's is +0.0107% to +0.3147% higher (median +0.0965%). Nothing else in the motor model is compared with OpenRocket |
| [Solid motors](physics/motor.md) | RocketPy's solid-motor model, on three bundled motors, at 203 times each | total mass and inertias within 8e-5 relative; the propellant's own mass and inertias within 1e-4 of their values at ignition |
| [Aerodynamics](physics/aero.md) | [Barrowman's](glossary.md#barrowmans-method) five worked examples, at Mach 0 (low speed): each rocket's [normal-force slope](glossary.md#normal-force-slope) and [center of pressure](glossary.md#center-of-pressure-cp) | every center of pressure within 1%. Every slope within 1% too, except the six-fin Recruiter's: +2.87% (+3.42% on its fins alone) |
| [Aerodynamics](physics/aero.md) | drag curves labeled [RASAero](glossary.md#rasaero-ii) in RocketPy's examples, at [Mach](glossary.md#mach-number) 0.3, with the fins and surface finish guessed because the curves don't record them | within 10% in five of seven cases, from −7.6% to +4.1%, one of them [power-on](glossary.md#power-on-and-power-off-drag) (motor burning). The other two are Valetudo's, in the next row |
| [Aerodynamics](physics/aero.md) | Valetudo's drag table, which is 1.44 times the drag in the [OpenRocket](glossary.md#openrocket) export for the same rocket | −45.1% power-off and −44.9% power-on. Against the OpenRocket export, HPR Sim is 20.8% under as designed here. With the export's own surface finish and launch lugs it is 0.9% over, and with its shape as well 6.5% over |
| [Aerodynamics](physics/aero.md#drag-against-rasaero-ii-through-mach-2) | the same curves every 0.05 from Mach 0.1 to 2.0, as far as each reaches; Calisto's, the one real RASAero II export, to Mach 2 | Calisto within 10% at 15 of 15 subsonic Mach numbers, 6 of 7 transonic and 8 of 17 supersonic, where HPR Sim reads −14.9% to −5.1%, lowest at Mach 2 (−29.8% to −24.4% before the boattail's supersonic wave drag) ([evidence row G26](evidence.md#g26)). Other plausible fins put 14 to 17 of the 17 within 10%, though none puts every row within it, so most of what is left is within the unrecorded inputs; part of it is HPR Sim's body, which reads low faster than sound against MIL-HDBK-762 too |
| [Aerodynamics](physics/aero.md#drag-against-mil-hdbk-762s-sample-calculation) | MIL-HDBK-762's worked drag example, a rocket whose every term the handbook calculates, from Mach 0.5 to 3.2: a calculation with every input known, not a measurement. Its fins are sharp-edged wedges, which HPR Sim can't represent, so their pressure drag is left out on both sides | 10 of 12 within 10%. At Mach 0.95 and 1.0, +21.3% and +23.8%, mostly the nose and the base; from Mach 1.2, −4.8% to −9.9%, friction, and from Mach 1.6 the base |
| [Rigid-body flight](physics/flight.md) | the exact motion of a tumbling, spinning rocket in a vacuum, over 22 s | the center of mass within 2e-6 m of the exact parabola |
| [Rigid-body flight](physics/flight.md) | NASA's check case 2, a brick of three unequal moments of inertia tumbling for 30 s with no aerodynamics, against four codes' published histories, a fifth left out ([a free body against them](physics/flight.md#a-free-body-against-nasas-check-cases), [report][check-cases]) | the inertial body rates' largest differences are 0.01077, 0.01633 and 0.005500 deg/s in roll, pitch and yaw, past the codes' spreads of 0.0008991, 0.001242 and 0.0003532 deg/s. HPR Sim's rotational equations leave the Earth's rate out ([#1521](https://github.com/nrdptel/fusionspace-eridanus/issues/1521)); that accounts for all but 0.0008818, 0.001005 and 0.0001268 deg/s at each code's largest difference, each inside the spread. Read at every sample instead, what is left is past the spread by up to 0.0000001701 deg/s |
| [Rigid-body flight](physics/flight.md) | NASA's check case 3, case 2's brick with a constant damping coefficient on each axis, applied by the test, against four codes' published histories, a fifth left out ([a free body against them](physics/flight.md#a-free-body-against-nasas-check-cases), [report][check-cases]) | the inertial body rates' largest differences are 0.004873, 0.005633 and 0.005102 deg/s in roll, pitch and yaw, past the codes' spreads of 0.003609, 0.003792 and 0.003503 deg/s. The Earth's rate left out of the rotational equations, with the same damping on both sets, accounts for all but 0.003176, 0.001123 and 0.0007793 deg/s, each inside the spread; at every sample roll and yaw stay inside and pitch comes to the spread |
| [Aerodynamics](physics/aero.md) | NASA's wind-tunnel tests of the half-scale Arcas Robin and a longer version, Mach 0.6 to 4.63: [normal-force slope](glossary.md#normal-force-slope) and center of pressure, 22 readings at 12 Mach numbers ([fixture][nf-fixture]) | from Mach 1.5, every slope within target: +9.0% to −3.4% (short) and +9.2% to −2.5% (long), since the committed designs fly the shock-expansion method to their base; the center of pressure within 0.53 [calibers](glossary.md#caliber), which misses the half-caliber target on the long model at Mach 1.8 and 2.3, where that model's body alone reads 15% to 19% high (fins off, the short model's reads as much as 40% high at Mach 1.5: the crossflow excess [sized at every speed](decisions-and-roadmap.md#m1-8e6)); from Mach 0.8 to 1.2, 2 of 9 within 15% and half a caliber |
| [Aerodynamics](physics/aero.md) | RASAero II's normal-force slope and center of pressure for Calisto, Mach 0.1 to 2.0 ([fixture][nf-fixture]) | within 15% and half a caliber at 11 of 15 Mach numbers; HPR Sim's slope rises with Mach through subsonic flow where RASAero II's stays flat (+21.9% at Mach 0.9), and from Mach 1.5, where its von Kármán nose flies the shock-expansion method behind a [Newtonian cap](physics/aero.md#blunt-tips), reads +8.3% to +12.9% |
| [Aerodynamics](physics/aero.md#checking-the-shock-expansion-method) | the body faster than sound, by a method no flight uses yet: the tables of NACA TN 3527, its source, for 144 cone- and ogive-cylinders at Mach 3 to 6.28, both its authors' own values and their wind-tunnel measurements of the normal-force slope and center of pressure ([fixture][se-fixture]) | against the measurements, 117 of 120 slopes within ±0.2 per radian (−0.278 to +0.251) and 109 of 120 centers of pressure within 0.2 calibers (−0.540 to +0.328); against the authors' values, 102 of 144 slopes within 0.05 (−0.134 to +0.146) and 125 of 144 centers of pressure within 0.1 calibers (−0.670 to +0.257), so the targets are not met, where a separate implementation of the same equations, an uncommitted script, agrees with HPR Sim outside the 12 rows at the method's limit ([#81](https://github.com/nrdptel/fusionspace-eridanus/issues/81)) |
| [Aerodynamics](physics/aero.md#checking-the-shock-expansion-method) | the same method on the Arcas Robin's nose and cylinder, against its measured body alone, Mach 1.5 to 4.63, 11 readings; no target, since the measurement includes the boattail and crossflow ([fixture][se-fixture]) | the short model within 5% from Mach 1.8 to 2.96, +16.4% at 1.5, −15.0% and −18.7% at 3.96 and 4.63; the long model −13.7% to −26.4% |
| [Aerodynamics](physics/aero.md#blunt-tips) | a blunt or vertical nose tip's Newtonian cap ahead of the same method: NASA TN D-4865's sphere-cone (a nose radius of 0.175 diameters on an 11.5° cone), its measured normal-force slope and center of pressure at Mach 1.50 to 4.63, 6 readings; and the Arcas Robin's committed power-series nose on its cylinder and boattail, the lip left off, against its measured body alone, 11 readings; no target ([fixture][bt-fixture]) | the sphere-cone like for like (at its plotted angles, body lift included) −1.2% to +32.1%, high from Mach 2.96, where the report's own method reads −3.3% to +13.6% overall, and the center of pressure within 0.06 diameters; the Arcas Robin like for like −4.8% to +40.2%, below the fitted secant ogive's +3.4% to +41.0% at every Mach number and nearer the tunnel at nine of its eleven rows. No measurement checks a tip that isn't spherical, and a nose that is nearly a cone but for a vanishing tip carries an unmeasured bias ([issue #101](https://github.com/nrdptel/fusionspace-eridanus/issues/101)) |
| [Aerodynamics](physics/aero.md#a-lip-in-a-boattails-wake) | the lip at the Arcas Robin's base, a reflexed flare behind its boattail, which HPR Sim marches as a straight tube faster than sound, adding no lift of its own: what the measured fins-off pitching moment says the lip's share is, 11 readings at Mach 1.5 to 4.63; no target ([fixture][lip-fixture]) | one share fitted to every row is +0.019 ± 0.019 per radian, so slender-body theory's 0.178 sits 8.5 standard errors above it; fitted to each model alone it is −0.019 ± 0.022 (short, whose six rows disagree among themselves, $\chi^2$ per degree of freedom 7.1) and +0.108 ± 0.034 (long, whose five agree, 0.9). The number blames the lip for every miss in the center of pressure, so it rejects slender-body theory's 0.178 but cannot separate zero from Seiff's embedded Newtonian bound (0.044 down to 0.014) |
| [Aerodynamics](physics/aero.md#what-a-marched-flare-is-worth) | NASA TN D-4865's model 2, the one flared body in the sources whose normal force and pitching moment are printed: a blunt 2.75° cone with an 18.5° flare, Mach 1.50 to 4.63, six readings, three of them with its boundary layer separated; no target ([fixture][flare-fixture]) | like for like (at its plotted angles, body lift included) the normal-force slope −1.9% at Mach 1.90, +7.0% at 2.30, +13.4% at 2.96 and +51.5% and +50.4% at 3.95 and 4.63, with the center of pressure within 0.05 calibers through Mach 2.96 and 0.088 at 3.95. |
| [Aerodynamics](physics/aero.md) | that flare's separated boundary layer, against the unflared model 1 ([fixture][flare-fixture]) | The report's shadowgraphs show that flare's boundary layer separated from Mach 2.96 up, though the cost only shows in the two fastest rows: the unflared model 1 reads +29.7% and +32.1% there against +12.5% at 2.96, so the flare itself adds 21.7 and 18.3 percentage points at 3.95 and 4.63 and between −1.9 and +0.9 below. |
| [Aerodynamics](physics/aero.md) | a flared body below about Mach 1.5289 | the march has no reading of the flare, which holds the share it has at that speed: drawing the flare out to the steepest turn its shock holds lands past the steepest the march itself takes. At the report's Mach 1.50 the body then reads +10.8% in the slope, and its center of pressure 0.18 calibers aft of the tunnel's, the side that flatters |
| [Aerodynamics](physics/aero.md#the-body-alone-against-the-15-target) | the Arcas Robin's body alone, fins off, against the 15% target the milestone set before the work began, 11 readings at Mach 1.5 to 4.63, the same bodies as the row above, with the lip in place, which moves them under a point; the boattail cap does not reach these, whose boattail is 15° ([fixture][body-gap-fixture]) | not met on six rows: the short model +39.6% at Mach 1.5, +25.5% at 1.8, +16.6% at 2.3 and 2.96, and the long +19.0% at 1.8 and +15.2% at 2.3; at Mach 3.96 and 4.63 both are within 5%. |
| [Aerodynamics](physics/aero.md) | where the miss sits, which can only be told so far | the measurement's own fit trades its slope at $\alpha \to 0$ against its curvature at a correlation of −0.96. At $\alpha \to 0$ HPR Sim is within 1.5 standard errors on every row outside the target, and on five of the six most of the gap is in the curvature body lift adds (1.3 to 2.8 times the measured, and ×12.20 at Mach 1.8 where the tunnel's curve barely bends); on the sixth, the short model at Mach 2.96, 77% of the gap is HPR Sim's own $\alpha \to 0$ slope |
| [Aerodynamics](physics/aero.md) | NASA's wind-tunnel tests of the same two models, Mach 0.6 to 4.63: drag on the forebody (the models' bases sat on a sting), fins on and off, 44 readings ([Aerodynamics](physics/aero.md#drag-against-the-arcas-robin-wind-tunnel)) | 3 of 44 within 10%, and every reading high. With the fins off, +13.5% to +24.1% from Mach 1.5 and +6.7% to +51.8% below, most of it the models' 15° boattail, which HPR Sim over-predicts in a thick boundary layer. With the fins on, from Mach 1.5, +12.6% to +31.2%: HPR Sim's fins' drag falls from 0.144 to 0.071 and the measured from 0.153 to 0.046 (+39.4% to +154.0% until airfoil fins took [a thin section's drag](physics/aero.md#airfoil-fins-faster-than-sound)). HPR Sim's base drag behind a plain cylinder is not measured by the tunnel; the row below checks it |
| [Aerodynamics](physics/aero.md#the-flat-base) | measured flat bases: coasting from Mach 0.3 to 1.25 with nothing behind them, from three NACA and NASA reports, and around a jet near the outside air's pressure from Mach 0.6 to 2.4, from seven; no target ([fixture](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/flat-base-pressure.json)) | base drag coefficient, coasting, on the base's area: −0.002 to +0.002 to Mach 0.82 on the full-scale base the rule is fitted to; +0.007 to +0.054 from Mach 0.6 to 0.95 on the three it isn't, and −0.023 to +0.046 from Mach 1. With a jet, over 154 readings, −0.071 to +0.067 from Mach 0.6 to 0.9, −0.130 to +0.114 from Mach 0.98 to 1.2 and −0.122 to +0.086 from Mach 1.6 to 2.4. None is a hobby rocket's |
| [Aerodynamics](physics/aero.md#the-basic-finners-normal-force-against-drevs-range) | the Basic Finner's normal-force slope and center of pressure at a small angle of attack, from fits of free flights in the range of Canada's DREV, Mach 1.08 to 3.15, six Mach numbers; no target. It leaves out the fins' wedge section, the spin of the models whose fins were canted, and the table's two rows past Mach 3.5 ([report][finner-nf]) | the slope low on every row, where the fits' probable errors are 1% to 4%: 11.2% and 16.1% low from Mach 1.5 to 2.5, 24.9% low at both Mach numbers below 1.5, and 9.3% and 13.0% low from Mach 2.5 to 3.5. The center of pressure forward of the measured one on every row, which understates stability: 0.34 and 0.18 calibers from Mach 1.5 to 2.5, 0.07 and 0.03 below, 0.27 and 0.23 above. At each fit's root-mean-square yaw, about 1°, the slope's miss is 1.0 to 2.4 percentage points smaller. The cause is not found |
| [Aerodynamics](physics/aero.md#roll-forcing-and-damping) | NASA's wind-tunnel tests of the two Arcas Robin models, Mach 1.5 to 4.63: [roll forcing](glossary.md#roll-damping-and-roll-forcing), the rolling moment per degree of cant, 11 readings ([roll fixture][roll-fixture]) | from Mach 2.3, all 8 within 5.3%; at Mach 1.5 and 1.8, +14.3% to +47.8% |
| [Aerodynamics](physics/aero.md#the-basic-finners-drag-and-pitch-damping-against-drevs-range) | the Basic Finner's zero-lift drag and pitch damping, against the same fits of DREV's free flights, Mach 1.08 to 3.15, six Mach numbers; no target. The fins' wedge section, which the design can't draw, is modeled from published figures, a band. It leaves out the fins' bases beside the body's, the canted models' roll, and the drag's growth with angle ([report][finner-dd]) | the drag 18.3% and 22.1% low from Mach 1.5 to 2.5, 22.8% and 21.0% low from Mach 2.5 to 3.5, below every shot of its row and below DREV's even with the fins' bases at a vacuum; below Mach 1.5, 7.0% high at Mach 1.077 (band 12.6% low to 14.0% high) and 7.5% low at 1.293, below every shot. The cause is not found. The pitch damping 24.7% and 26.2% low from Mach 1.5 to 2.5, 39.6% and 30.4% low from 2.5 to 3.5, and 16.8% low at Mach 1.293: less damping than measured, the side that does not flatter. At Mach 1.077 it is 25.4% high, the side that does |
| [Aerodynamics](physics/aero.md#roll-forcing-and-damping) | The Basic Finner's roll damping measured in the US Naval Ordnance Laboratory's (NOL's) wind tunnel, Mach 1.53 to 2.76 ([roll fixture][roll-fixture]); in the free-flight range of Canada's DREV, Mach 1.83 to 3.15, from cached readings ([DREV statistics][drev-stats]); and Barrowman's computed value at Mach 0.07 | +11.7% to +27.5% against NOL's tunnel, most at Mach 1.53: HPR Sim overstates the damping. Against DREV, 8.8% high on average and 12.4% at most in the core band (Mach 1.83 and 2.38); 5.0% on average and 8.7% at most in the extended band (2.72 and 3.15). −2.0% against Barrowman's computed value (a theory curve, not a measurement; it confirmed how HPR Sim reads his method). Barrowman's Fig. 5-7 points, once scored here (HPR Sim 5.9% to 16.2% below them), sit 1.27 times BRL 799's range data ([Aerodynamics](physics/aero.md#roll-against-the-arcas-robin-and-the-basic-finner)) and are no longer scored |
| [Aerodynamics](physics/aero.md#boattails-faster-than-sound) | conical boattails measured in six NACA and NASA reports, jet off, Mach 0.3 to 3.24: the boattail's own pressure drag and the base pressure behind it ([drag fixture][drag-fixture]) | attached boattails of 3° to 10° from Mach 1.2: −21.9% to +28.3%, within 0.0123 (58 readings); from Mach 1.0 to 1.1, −18.2% to −5.4% (4), and −46.2% to +60.0% at points near Mach 1 their report calls questionable (27); through the rise from Mach 0.85 to 0.95, −77.5% to +7.6% (28); under Niskanen's rule to Mach 0.8, −100% to −82.7% (58). 16° in a boundary layer a fifth of the diameter thick, +26.4% to +54.1% (9). Separated 30° and 45°, −2.8% to +6.6% (3, which set the separation angles). |
| [Aerodynamics](physics/aero.md) | the base drag behind them | within 0.0102 of the measured on the cylinder's area, though behind small bases that is up to about 40% of the base's own drag (8 of the 12 set the ratio below Mach 2.5) |
| [Aerodynamics](physics/aero.md#tube-fins-against-openrocket) | [OpenRocket](glossary.md#openrocket) 24.12's normal-force slope and center of pressure for tube fins, on 14 probe designs and its *Tube fin rocket*, at Mach 0.05 to 0.75 ([the decision that measured it][adr-102]); a code-to-code comparison. Tube fins as a whole are unvalidated ([evidence row G27](evidence.md#g27)): no measurement of a tube fin's lift was found, and one weak one of its center, which can't tell the two codes apart | not within the quarter caliber that [the tube-fin lesson](decisions-and-roadmap.md#l19) asks: HPR Sim's center of pressure is 0.42 to 3.0 calibers forward of OpenRocket's on every probe up to Mach 0.5, and 1.07 on the *Tube fin rocket*. From Mach 0.6, where OpenRocket moves the tubes' center to their leading edge, 5 of 28 are within it. OpenRocket's tubes lift 1.26 to 1.86 times HPR Sim's, and up to Mach 0.5 it puts their center at a quarter of their length, ahead of which HPR Sim's lies. All 70 probe gaps, and the *Tube fin rocket*'s, are pinned by a test |
| [Rigid-body flight](physics/flight.md) | RocketPy's whole flights from the pad to the ground, for six rockets, one past Mach 1, both codes flying one declared drag coefficient | heights, speeds, times and accelerations within 3% ([below](#whole-flights-against-rocketpy)), the largest +1.783% in the [report][report]; the path too, except the drifts of Juno III and Bella Lui in wind, reported, not scored, as measured differences between the models ([the decision][adr-026]) |
| [Rigid-body flight](format/ork.md#the-simulators-flights-against-openrockets) | [OpenRocket](glossary.md#openrocket) 24.12's calm flights of the 54 configurations of its examples that HPR Sim flies, each figure by OpenRocket's own definition: apogee, largest speed, and the [stability margin](glossary.md#stability-margin) at rod clearance ([report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md)); a code-to-code comparison, with no target set. OpenRocket aborts one, so the figures are over the other 53, and that one is compared at two points up to the abort ([flights OpenRocket aborted](format/ork.md#flights-openrocket-aborted)) | margin within 0.02 calibers on 41 of 53, taken with the air along the axis as OpenRocket's is; the *Tube fin rocket*'s is 1.08 calibers below OpenRocket's ([tube fins](physics/aero.md#tube-fins)), the three-stage example's three are 0.039 to 0.058 below, cause not yet sized ([#185](https://github.com/nrdptel/fusionspace-eridanus/issues/185)), and the five of *Pods-\-airframes and winglets* are 0.071 to 0.076 above, the flattering side ([#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325) and [#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326), two open causes in the fins), and the three of *Pods-\-powered with recovery deployment* are 0.070 above, cause not yet traced. |
| [Rigid-body flight](format/ork.md) | the same flights, apogee and largest speed; where OpenRocket's parachute opens before apogee, its flight with nothing deployed | With no named cause, apogee −5.39% to +3.78% on 37 of 38 flights (36 of them low), and largest speed −3.01% to +2.87% on 52 of 53. The other flight is one of *Pods-\-powered with recovery deployment*'s, +53.82% and −7.45%: its unstable sustainer turns over in OpenRocket and climbs in HPR Sim, and no logged flight checks either. HPR Sim's flat base drags more than OpenRocket's at low speed ([the flat base](physics/aero.md#the-flat-base)). Low is the flattering side for a waiver's ceiling. The staged, cluster, air-start and parallel-booster examples were held to 5%, the bar [the staging milestone](decisions-and-roadmap.md#m1-9c) set before measuring. All meet it but two: the one above, and the three-stage rocket's on C6 motors, 5.39% low in apogee. |
| [Rigid-body flight](format/ork.md#staged-clustered-and-air-start-flights) | the three-stage example, *Three stage low power rocket* | two of its three flights are within 5%, against OpenRocket's flight with no parachute, since its parachute opened before apogee. The third, on C6-7, C6-0 and C6-0 motors, reads −5.39% in apogee and −3.01% in largest speed. The report names no cause for it: a rocket that drops stages can't be flown on OpenRocket's own drag ([the flight past the tolerance](physics/staging.md#past-the-tolerance)). |
| [Rigid-body flight](format/ork.md) | the five apogees an early parachute moves by more than 5% | OpenRocket's parachute opening while the rocket still climbs (HPR Sim's flight compared here flies none), up to +10.73%. OpenRocket flying those five again without it brings all five within 5%, from −4.38% to −0.06% ([sizing the causes](decisions-and-roadmap.md#m2-2e4)). |
| [Rigid-body flight](format/ork.md) | *Base drag hack (short-wide)* on a D12-3 and an E12-4 | whose part set to no drag flies as OpenRocket flies it ([a part's drag override](decisions-and-roadmap.md#m4-5h)): +6.66% and +4.41%, and −0.06% and +2.65% against OpenRocket's flight with nothing deployed. With recovery in both, the basis [the E12-4's milestone](decisions-and-roadmap.md#m4-5o) judged, +0.25% and +2.56%. HPR Sim keeps a value for its very blunt nose read between Hoerner's measured round heads, lower than OpenRocket's ([the decision](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0173-a-blunt-ellipsoid-s-subsonic-pressure-drag-from-hoerner.md), [#177](https://github.com/nrdptel/fusionspace-eridanus/issues/177)), and its higher base drag now offsets part of that. |
| [Rigid-body flight](format/ork.md) | the *Tube fin rocket* | reads +3.78%, and came within 0.03% when HPR Sim flew OpenRocket's own drag, so the gap is HPR Sim's drag. Its tube fins' probably reads low ([#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228)). |
| [Rigid-body flight](format/ork.md) | the flight OpenRocket aborts, *Pods-\-powered with recovery deployment*'s first configuration | within 5% at both points (height −1.30% and −1.96%, speed −0.60% and +1.94%), weaker evidence than an apogee ([its milestone](decisions-and-roadmap.md#m4-5n)) |
| [Rigid-body flight](format/ork.md#the-simulators-flights-of-the-private-designs) | [OpenRocket](glossary.md#openrocket) 24.12's calm flights of the 35 configurations of 11 private designs that HPR Sim flies, published only as differences under anonymized ids ([report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-library-flights.md)); a code-to-code comparison, with no target set | covers 11 of the 12 private designs. Apogee −7.43% to +1.08%, with 30 of 35 within 5%. The other five are all `C03`'s, 6.09% to 7.43% low, the flattering side for a waiver's ceiling. Their cause is the drag coefficient: on OpenRocket's own drag all five come within 0.04% ([`C03`'s drag](format/ork.md#c03-and-a-cause-in-the-drag)). The one supersonic flight, `C06/1`, reads −0.53% in apogee and +0.45% in largest speed. It read +13.60% before HPR Sim's supersonic [nose and airfoil fins](physics/aero.md#drag-through-mach-1) and its [base under power](physics/aero.md#the-flat-base) were held to measurements. No hobby rocket's measurement checks that base under power ([evidence row G14](evidence.md#g14)). Largest speed −4.03% to +0.90%. |
| [Rigid-body flight](format/ork.md) | the same flights' stability margin ([report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-library-flights.md)) | differs by −0.0166 to +0.1108 calibers. HPR Sim calls four designs clearly more stable than OpenRocket does: `C09` by 0.0350 to 0.0478 and `C03` by 0.0564 to 0.0730 on every flight, cause not yet traced ([#172](https://github.com/nrdptel/fusionspace-eridanus/issues/172)); `C08`, a two-stage design, by 0.1108, a center-of-mass gap with a lead but no measured cause ([#186](https://github.com/nrdptel/fusionspace-eridanus/issues/186)); and `C06/1` by +0.0604, most of it a center of mass 0.0447 calibers forward of OpenRocket's, with a lead but no measured cause: its airfoil fins, which OpenRocket weighs by a factor of 0.85 (the [mass survey's fin-section cause](physics/mass.md#checked-against-openrocket), sized on the structure alone). |
| [Rigid-body flight](format/ork.md) | a fifth design, `C12`, launched from a tilted rod: its margin | differs by 0.0125 to 0.0366 calibers, most of it OpenRocket's rocket clearing the rod at an angle of attack: at that angle the two differ by 0.0045 to 0.0111 ([a tilted launch rod](format/ork.md#a-tilted-launch-rod)) |
| [Time integration](physics/integration.md) | a separate line-by-line transcription of `DOPRI5`, the published Fortran integrator by Hairer and Wanner that HPR Sim's [Dormand-Prince](glossary.md#dormand-prince-and-rk4) stepper follows, on the problem Hairer's own example program for `DOPRI5` solves: the Arenstorf orbit, the closed, looping path of a small body pulled by two large ones that circle each other | the same step counts |
| [Time integration](physics/integration.md) | a vertical flight with drag that has an exact solution | apogee, deployment and landing times within 2e-8 s |
| [Time integration](physics/integration.md) | NASA's check case 2 again, the model difference taken off, at the default tolerances and at 1e-12 ([a free body against them](physics/flight.md#a-free-body-against-nasas-check-cases), [report][check-cases]) | the body rates sit 0.0000005866, 0.0000009229 and 0.0000002790 deg/s from the code nearest them at the default tolerances (SIM 1 or SIM 4, which agree with each other; the other two kept codes are up to 0.00005 and 0.002 deg/s away), and 0.000000002126, 0.000000003051 and 0.000000001089 deg/s at 1e-12: the first three are step error, read from HPR Sim's own two flights. Not a check of the steps alone |
| [Recovery](physics/recovery.md) | RocketPy's descents under a parachute, for five rockets | every descent metric within 3% ([below](#the-descent-under-a-parachute-against-rocketpy)) |
| [Recovery](physics/recovery.md) | the same descents: the heights where the later parachutes fire, and the descent rate under the drogue | within 0.17% and 0.01% |
| [Recovery](physics/recovery.md) | published drop tests of five small models falling with nothing deployed ([tumbling](glossary.md#tumble-recovery)) | descent rate −10 to +19% off |
| [Recovery](physics/recovery.md) | Kidwell's [streamer](glossary.md#streamer) drop tests (2001) | descent rate reads +9% fast for his one flat streamer, and +58% fast for one folded into pleats, which HPR Sim doesn't model |
| [Interpolation](physics/interpolation.md) | the exact formula of a smooth curve (a spline) through three points, $y = 3x/2 - x^3/2$ | matched |
| [Interpolation](physics/interpolation.md) | property tests, which check a rule on many randomly generated tables | every table passes exactly through its own points |
| [Quadrature](physics/quadrature.md) | polynomials, whose integrals are known exactly | exact up to degree 22 |
| [Quadrature](physics/quadrature.md) | six test integrals with known answers, one of them infinite at an end | within 1e-11 relative |

## Against other simulators

The descents and whole flights compared with RocketPy, on the same drag and on each code's own,
and three flights compared with MAPLEAF.

### The descent under a parachute, against RocketPy

This is one of the two comparisons the validation harness runs. The other is
[whole flights](#whole-flights-against-rocketpy). The harness is the program behind
`cargo xtask validate`. It flies every [validation case](glossary.md#validation-case) and writes
the committed report.

Five of RocketPy's [example rockets](glossary.md#example-rockets) are flown down in both codes,
set up the same way:

- the same starting state near apogee, with the first parachute opening at once;
- the same [drag areas](glossary.md#drag-area), deployment triggers and wind;
- the random noise RocketPy can add to each parachute switched off, so its runs repeat exactly;
- RocketPy's gravity formula and its way of interpolating the wind (by its east and north
  components), in place of HPR Sim's defaults.

The committed [validation report][report] gives the six numbers below for each descent. All were
scored, and all are within tolerance. The largest difference is +2.865%.

Each metric must agree within 3% of RocketPy's value (landing speed 0.1%, [the tighter
gate][adr-310]; most others 0.3%, [a tighter gate][adr-319]), with no absolute floor. Each case
file argues why,
for example [NDRT's][ndrt-case]. A floor would be a fixed allowance, in meters or
seconds, that passes any smaller difference. The metrics:

- `descent_time_s`: the time from the shared start to landing.
- `impact_speed_m_s`: the vertical speed at landing. The wind adds to the speed over the ground.
- `mean_descent_rate_m_s`: the start's height over the descent time, so it repeats the descent
  time in another form.
- `drift_m`: how far the rocket lands from where the descent started, not from the pad.
  `drift_east_m` and `drift_north_m` are its east and north parts. A drift to the south or west
  is negative.

A difference is HPR Sim's value less RocketPy's, over RocketPy's. A positive one means HPR Sim's
value is larger in size, in the same direction. NDRT drifts south, and HPR Sim carries it further
south.

Every result of the report, as HPR Sim's difference from RocketPy:

| case | descent time, % (`descent_time_s`) | impact speed, % (`impact_speed_m_s`) | mean descent rate, % (`mean_descent_rate_m_s`) | drift, % (`drift_m`) | east drift, % (`drift_east_m`) | north drift, % (`drift_north_m`) |
|---|--:|--:|--:|--:|--:|--:|
| [`descent-calisto-tests-motor-at-minus-1.373`][report] | +0.077% | −0.029% | −0.077% | +0.075% | +0.074% | +0.080% |
| [`descent-valetudo`][report] | −0.019% | +0.004% | +0.019% | −0.889% | −0.889% | −1.766% |
| [`descent-ndrt-2020-nose-to-tail`][report] | +0.705% | +0.012% | −0.700% | +0.276% | +0.214% | +2.865% |
| [`descent-prometheus-2022-generic-motor`][report] | +0.083% | −0.030% | −0.083% | +0.083% | +0.086% | +0.082% |
| [`descent-juno-iii`][report] | −0.018% | −0.008% | +0.018% | −0.018% | −0.018% | −0.018% |

Each case is named after the RocketPy example it flies. Three names carry more:

- `descent-calisto-tests-motor-at-minus-1.373` is Calisto as RocketPy's own tests build it. They
  put the motor at −1.373 m (−4.50 ft) in RocketPy's coordinates. RocketPy's getting-started
  notebook puts it at −1.255 m (−4.12 ft, [notes on RocketPy's example rockets][rocket-notes]).
- `descent-ndrt-2020-nose-to-tail` is the NDRT 2020 rocket, which RocketPy's example measures from
  the nose toward the tail ([notes on RocketPy's example rockets][rocket-notes]).
- `descent-prometheus-2022-generic-motor` is Prometheus 2022, whose motor RocketPy describes with
  its generic-motor model. That model treats the propellant as a solid cylinder
  ([notes on RocketPy's example rockets][rocket-notes],
  [Recovery](physics/recovery.md#against-rocketpy)).

The Valetudo case flies RocketPy's own example, not the flight on
[Getting started](getting-started.md). From the shared start, 800 m (2,625 ft) above the ground,
it falls in still air under the example's one drogue. With RocketPy's drag area of 0.4537 m², it
lands at 17.6 m/s (57.8 ft/s). Getting started flies the same airframe from the pad. That
flight has its own drogue and a main parachute, in a 5 m/s (16 ft/s) wind
([case file][valetudo-case], [Recovery](physics/recovery.md#against-rocketpy)).

In still air, Valetudo's drift, 0.19 m (0.62 ft), comes only from the Earth's rotation (the
[Coriolis acceleration](glossary.md#coriolis-acceleration)). Its north part is 19 µm. So a small
difference there is a large fraction ([Recovery](physics/recovery.md#against-rocketpy)).

The largest gap, NDRT's north drift, most likely comes from [added mass](glossary.md#added-mass).
RocketPy counts the air a canopy drags along: 15.9 kg for NDRT's main, against the rocket's
20.8 kg. HPR Sim has no such term, so the two respond differently as the canopy opens
([Recovery](physics/recovery.md#against-rocketpy)). That explanation fits the size of the gap, but
no test has isolated it yet.

What this shows: the two codes agree on the physics of a descent. It says nothing about whether
either matches a real parachute on a real day.

### Whole flights against RocketPy

Six of RocketPy's example rockets are flown from the pad to the ground in both codes. They're
Calisto, Valetudo, NDRT 2020, Juno III, Bella Lui and Prometheus 2022. They're set up the same
way ([the decision on what's compared][adr-021]):

- One declared [drag coefficient](glossary.md#drag-coefficient), a constant 0.5
  ([case file][juno-case]), on the same reference area.
- The example's launch rail, site, parachutes and motor. The thrust curve is flown as measured,
  with no correction for the site's thinner air, as RocketPy's examples fly it.
- RocketPy's gravity formula, standard atmosphere and frictionless rail, and a declared wind.
- The random noise RocketPy can add to each parachute switched off.

This is [same-drag](glossary.md#same-drag-and-predicted-mode) mode. It checks the equations of
motion, the motor and the air, not the drag. HPR Sim's own drag is compared
[below](#whole-flights-with-each-codes-own-drag).

**In short: how high, how fast and how long agree. So does where the rocket goes, except for
rockets that leave the rail slowly in a wind.** One of the six flights passes Mach 1, and three
fly again in calm air. In all nine, the heights, speeds, times and accelerations agree within the
3% of each case's gate ([case file][juno-case]), but for the ones not scored, named below. The largest difference is +1.783%
([report][report]).

*Still air* means an example flown with no wind (Valetudo's). *Calm air* is a windy case flown
again with its wind switched off. The apogee and landing points agree too, within 3%, in every
flight without wind. In wind they do for Calisto, NDRT 2020 and Prometheus 2022
([the wind-path decision][adr-026]).

Juno III and Bella Lui leave the rail slowly in the wind, at a steep angle to the airflow. There
HPR Sim's [body lift](glossary.md#body-lift) and [its fins' stall][adr-494], which RocketPy leaves
out, move their drifts. So do its later release from the rail and, for Juno III, its simpler fin
model. Together they put the drifts 5.048% to 16.417% from RocketPy's ([report][report]).
These four drifts are [reported][report], not scored. So
[the validation milestone's](decisions-and-roadmap.md#m2-1) landing offset is met except where the
two codes' models differ.

Prometheus 2022's drifts differ by +0.352% and −0.425%, and NDRT 2020's at apogee by
−2.666%. They were past 3% until HPR Sim's fins took [their curve past small
angles][adr-494]. Now they are scored like the rest.

Each of fifteen numbers per flight must agree within 3% of RocketPy's, with no absolute floor.
Rail-exit speeds must agree within 0.05%, landing speeds within 0.1%, burnout and top speeds and
six burnout heights within 0.2%, six apogees within 0.35%, rail-exit times within 0.5%, and six
apogee times within 1% ([the tighter gates][adr-289], [more][adr-294], [the speeds][adr-310],
[the apogees][adr-318]). The six are the flights with no written model difference. No same-drag
apogee may read below RocketPy's by more than 0.001%, since an apogee too low could wrongly clear
a waiver. The one exception is Prometheus 2022's. It reads 0.082% low and may read no lower than
0.085%, since HPR Sim's fins turn it further into the wind than RocketPy's do ([the fins at large
angles][adr-494]). The other eight read high. Each case file argues why, for example [Juno
III's][juno-case]. A number left unscored has its reason in its case file. Two more numbers compare
the whole trace, explained after the tables.

The numbers are measured as RocketPy defines them, with one exception. Each code's solver advances
the flight in [time steps](glossary.md#adaptive-time-step) and keeps the state at each step's end.
RocketPy takes each maximum (top speed, top Mach, top acceleration) only at those step ends. HPR
Sim also searches between its own step ends for the true peak. So its number doesn't depend on
where its solver happened to step.

That search can only raise a maximum. Against HPR Sim's old step-end readings it raised them by at
most 7e-5 of themselves (NDRT 2020's top speed). How much RocketPy's own step ends miss wasn't
measured. Either way it's far inside the 3% gate
([the decision that also sets how peaks are found in both modes][adr-023]).

The definitions:

- `apogee_agl_m` and `apogee_time_s`: the highest point, and when.
- `flight_time_s`: the time from ignition to landing.
- `max_speed_m_s` and `max_mach`: the top speed over the ground, and the top
  [Mach number](glossary.md#mach-number).
- `rail_exit_speed_m_s` and `rail_exit_time_s`: when the forward rail button reaches the top of
  the rail, and the speed then. HPR Sim's own rail-exit event waits for the last button, so the
  comparison finds RocketPy's instant instead.
- `burnout_altitude_agl_m` and `burnout_speed_m_s`: at the end of the thrust curve.
- `impact_speed_m_s`: the vertical speed at landing.
- `max_acceleration_power_on_m_s2`: the largest acceleration while the motor burns.
- `max_acceleration_m_s2` and `max_acceleration_time_s`: the largest over the whole flight, and
  when. For NDRT 2020 that's its main parachute opening, not a flight load
  ([case file][ndrt-flight-case]).
- `apogee_drift_m` and `landing_drift_m`: how far from the pad, along the ground, the apogee and
  the landing point are.

Speeds and accelerations are those of the rocket's [center of dry mass](glossary.md#center-of-dry-mass),
the point RocketPy's flight follows. Heights are measured from where that point starts, as
RocketPy's are. HPR Sim's own output follows the loaded rocket's center of mass.

The nine flights are the six, and Juno III, Calisto and Bella Lui again in calm air. The
[validation report][report] scores all but eight of their numbers, and all the scored ones are
within tolerance. The eight are measured and reported but not scored, each for a reason in its
case file (below). Every result of the report, as HPR Sim's difference from RocketPy:

| case | apogee, % (`apogee_agl_m`) | apogee time, % (`apogee_time_s`) | flight time, % (`flight_time_s`) | top speed, % (`max_speed_m_s`) | top Mach, % (`max_mach`) |
|---|--:|--:|--:|--:|--:|
| [`flight-calisto-tests-motor-at-minus-1.373`][report] | +0.018% | +0.072% | +0.102% | +0.008% | −0.116% |
| [`flight-valetudo`][report] | +0.110% | +0.216% | +0.219% | +0.035% | −0.026% |
| [`flight-ndrt-2020-nose-to-tail`][report] | +0.058% | +0.118% | +0.616% | +0.030% | +0.003% |
| [`flight-prometheus-2022-generic-motor`][report] | −0.082% | −0.034% | +0.005% | −0.016% | −0.161% |
| [`flight-juno-iii`][report] | +0.291% | +0.187% | +0.215% | +0.011% | −0.184% |
| [`flight-bella-lui`][report] | +0.182% | +0.119% | +0.116% | +0.010% | −0.051% |
| [`flight-juno-iii-calm`][report] | +0.084% | +0.068% | +0.063% | +0.015% | −0.123% |
| [`flight-calisto-tests-motor-at-minus-1.373-calm`][report] | +0.044% | +0.085% | +0.116% | +0.022% | −0.105% |
| [`flight-bella-lui-calm`][report] | +0.038% | +0.019% | −0.030% | +0.020% | −0.018% |

| case | rail-exit speed, % (`rail_exit_speed_m_s`) | rail-exit time, % (`rail_exit_time_s`) | burnout height, % (`burnout_altitude_agl_m`) | burnout speed, % (`burnout_speed_m_s`) | impact speed, % (`impact_speed_m_s`) |
|---|--:|--:|--:|--:|--:|
| [`flight-calisto-tests-motor-at-minus-1.373`][report] | −0.010% | −0.072% | +0.003% | +0.012% | −0.019% |
| [`flight-valetudo`][report] | −0.002% | −0.100% | +0.048% | +0.042% | +0.009% |
| [`flight-ndrt-2020-nose-to-tail`][report] | −0.009% | −0.085% | −0.006% | +0.042% | +0.022% |
| [`flight-prometheus-2022-generic-motor`][report] | −0.014% | −0.033% | −0.058% | −0.015% | −0.009% |
| [`flight-juno-iii`][report] | −0.005% | −0.142% | +0.110% | +0.016% | −0.002% |
| [`flight-bella-lui`][report] | −0.013% | −0.029% | +0.068% | +0.013% | +0.021% |
| [`flight-juno-iii-calm`][report] | −0.002% | −0.137% | +0.041% | +0.020% | +0.001% |
| [`flight-calisto-tests-motor-at-minus-1.373-calm`][report] | −0.001% | −0.074% | +0.023% | +0.025% | −0.003% |
| [`flight-bella-lui-calm`][report] | −0.000% | −0.032% | +0.012% | +0.024% | +0.021% |

| case | peak acceleration, burning, % (`max_acceleration_power_on_m_s2`) | peak acceleration, % (`max_acceleration_m_s2`) | peak acceleration time, % (`max_acceleration_time_s`) | apogee drift, % (`apogee_drift_m`) | landing drift, % (`landing_drift_m`) |
|---|--:|--:|--:|--:|--:|
| [`flight-calisto-tests-motor-at-minus-1.373`][report] | +0.099% | +0.099% | −96.811% | +0.042% | −0.325% |
| [`flight-valetudo`][report] | +0.248% | +0.248% | +0.006% | −0.926% | −1.960% |
| [`flight-ndrt-2020-nose-to-tail`][report] | −0.020% | +83.059% | +0.156% | −2.666% | +1.238% |
| [`flight-prometheus-2022-generic-motor`][report] | −0.028% | +19.062% | −0.083% | +0.352% | −0.425% |
| [`flight-juno-iii`][report] | −0.102% | −0.102% | +0.001% | −16.417% | +15.710% |
| [`flight-bella-lui`][report] | +1.783% | +1.783% | +0.001% | −5.048% | −11.204% |
| [`flight-juno-iii-calm`][report] | −0.012% | −0.012% | +0.046% | −1.700% | −1.754% |
| [`flight-calisto-tests-motor-at-minus-1.373-calm`][report] | +0.108% | +0.108% | −96.811% | −0.240% | −0.385% |
| [`flight-bella-lui-calm`][report] | +1.778% | +1.778% | +0.001% | −1.154% | −0.799% |

The last two numbers compare the whole trace, not one point of it. The series height RMS
(`series_height_rms_m`) is the root mean square of HPR Sim's height less RocketPy's. To get it,
square each difference, average the squares and take the square root. The series speed RMS
(`series_speed_rms_m_s`) is the same for speed. Both follow the center of mass without
propellant, the point RocketPy's series records.

Both are taken at RocketPy's 120 series times, from ignition until HPR Sim lands. Both codes'
clocks start at ignition on the rail, so no time shift is fitted. A fitted shift would hide a real
difference in the burn or on the rail ([case file][juno-case]). Every time counts the same, so the
long descent weighs most. A difference during the burn shows in the burnout and top-speed numbers
instead.

Exact agreement would give 0, so these two are in meters and meters per second, not percentages.
Each is held to 3% of RocketPy's apogee (for height) or top speed (for speed), or 1% and 0.5%
([more][adr-294]). That's [the validation milestone's](decisions-and-roadmap.md#m2-1) 3% for one
number, applied to the whole trace ([case file][juno-case]).

All nine flights pass, each well inside its bound (the table below). The largest height RMS is
Juno III's, 6.59 m (22 ft), under a tenth of its 78.4 m (257 ft) bound. Every height
RMS is under three tenths of its bound, and each speed RMS under a third ([report][report]). Prometheus
2022's apogee is the one that reads low, by 0.082%. HPR Sim's fins account for that. RocketPy flown
with HPR Sim's body lift, rail release and fins at large angles reaches 3,676.1 m (12,061 ft). That
is within 0.2 m (0.7 ft) of HPR Sim's own ([case file][prometheus-case]).

| case | height RMS, m (`series_height_rms_m`) | height bound, m | speed RMS, m/s (`series_speed_rms_m_s`) | speed bound, m/s |
|---|--:|--:|--:|--:|
| [`flight-calisto-tests-motor-at-minus-1.373`][report] | +1.23 | 26.1 | +0.0568 | 1.21 |
| [`flight-valetudo`][report] | +1.99 | 7.7 | +0.177 | 0.56 |
| [`flight-ndrt-2020-nose-to-tail`][report] | +2.06 | 12.1 | +0.0952 | 0.91 |
| [`flight-prometheus-2022-generic-motor`][report] | +2.68 | 110.3 | +0.0318 | 10 |
| [`flight-juno-iii`][report] | +6.59 | 78.4 | +0.362 | 6.7 |
| [`flight-bella-lui`][report] | +0.864 | 15.9 | +0.139 | 2.9 |
| [`flight-juno-iii-calm`][report] | +1.92 | 26.2 | +0.0629 | 1.13 |
| [`flight-calisto-tests-motor-at-minus-1.373-calm`][report] | +1.76 | 26.1 | +0.0468 | 1.21 |
| [`flight-bella-lui-calm`][report] | +0.173 | 5.4 | +0.0361 | 0.49 |

What the two codes still do differently, and what it moves:

- **In wind: the fins and body at a steep angle, the rail release and Juno III's fins.** A rocket
  that leaves the rail slowly in a wind meets the airflow at a steep angle. Juno III leaves at 18
  m/s (59 ft/s) in an 8.5 m/s (28 ft/s) wind, 26° off it ([the wind-path decision][adr-026]). Four
  things differ there.
  - HPR Sim's normal force includes [body lift](glossary.md#body-lift), which grows with the square
    of that angle. RocketPy's doesn't. Much of it acts ahead of the rocket's center of mass, the
    nose's above all. So it moves the center of pressure forward and weakens the moment that
    [turns the rocket into the wind](glossary.md#weathercocking). HPR Sim turns into it less.
  - HPR Sim's fins [push harder than their small-angle slope says, then stall][adr-494].
    RocketPy's follow the slope at every angle.
  - HPR Sim keeps the rocket guided until its last
    [rail button](glossary.md#rail-exit-and-rail-exit-velocity) leaves the rail. RocketPy frees it
    at the first.
  - Juno III's example gives its fins an airfoil lift curve, which RocketPy uses and HPR Sim can't
    model. RocketPy's fin slope is 7.6% higher than HPR Sim's flat-plate one
    ([the wind-path decision][adr-026]).

  Juno III's apogee drift is 331.5 m (1,088 ft) from the pad in HPR Sim and 396.6 m (1,301 ft) in RocketPy
  (−16.417%). Adding HPR Sim's choices to RocketPy one at a time moves RocketPy's apogee drift
  ([the wind-path decision][adr-026], measured by
  [`wind_response.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/rocketpy/wind_response.py)).
  It's 360.7 m (1,183 ft) with HPR Sim's rail release and 286.5 m (940 ft) with its body lift
  too. With its fin slope as well, it's 248.3 m (815 ft), and with its fins at large angles
  328.1 m (1,076 ft). Every windy drift lands within 2% of HPR Sim's the same way. Bella Lui's drifts
  are −5.048% and −11.204%. These four are reported but not scored, as measured
  differences between the models. Every other drift is scored and passes. They are Calisto's, NDRT 2020's and
  Prometheus 2022's in wind, Valetudo's in still air and all six in calm air
  ([report][report], [case file][juno-case]).
- **RocketPy's own equations, corrected.** RocketPy 1.13.0 takes the turning moments during the
  burn about the wrong point. That point is as far in front of the rocket's
  [center of dry mass](glossary.md#center-of-dry-mass) as the real center of mass is behind it.
  That makes its rockets too stable while the motor burns, so they turn into the wind too far. The
  fix is [a pull request to RocketPy](https://github.com/RocketPy-Team/RocketPy/pull/1196),
  now merged. It builds on
  [an earlier one](https://github.com/RocketPy-Team/RocketPy/pull/1188), merged too. No release
  carries either yet. RocketPy 1.13.0 as installed still has the error, and the comparison
  applies both fixes ([the wind-path decision][adr-026]). Without them, Juno III's apogee drift
  was 582.4 m (1,911 ft). HPR Sim's drifts in wind were up to −60.8% short of RocketPy's at apogee
  and +151% beyond it at landing (the question of [issue #50][issue-50]).
- **On the rail,** HPR Sim keeps the terms for the center of mass moving inside the body as the
  propellant burns. RocketPy's rail equation leaves them out. At a sharp ignition spike, with
  thrust and mass the same to five digits, HPR Sim's acceleration is 1.2 to 1.3 m/s² higher.
  That's Bella Lui's +1.783%, whose peak is 7 ms after ignition ([report][report],
  [case file][bella-case]).
- **Calisto's two peaks.** Calisto's acceleration peaks twice, 0.9% apart: on the rail at 0.05 s
  and at 1.568 s. The same rail terms make HPR Sim's first peak the higher. So
  `max_acceleration_time_s` moves from one peak to the other (−96.811%), and it's reported but
  not scored. The peak's size is scored, but its +0.099% compares two instants. At the first peak, on the rail at
  0.05 s, HPR Sim is 1.05% higher ([report][report], [case file][calisto-case]).
- **The main opening.** RocketPy adds the air a canopy drags along
  ([added mass](glossary.md#added-mass)), and HPR Sim has none. So NDRT's peak deceleration as its
  main opens is +83.059% in HPR Sim, and Prometheus 2022's is +19.062%. Both are reported but not
  scored. Their times are scored, since both codes put them where the main opens
  ([report][report], [case file][ndrt-flight-case]).

**Prometheus 2022 flies through Mach 1.** Both flights peak just above Mach 1, HPR Sim's
0.161% below RocketPy's. Until [the normal force through Mach 1](decisions-and-roadmap.md#m1-8a), HPR
Sim stopped any flight at Mach 1, and the case was a known gap. Now it flies on its drag table to
the ground ([Aerodynamics](physics/aero.md#fins-through-mach-1)). Its largest scored difference is
−0.425%, in its landing drift ([report][report]). This flight is a light test of the transonic
normal force. No committed check measures its angle of attack there. A local probe found it below
0.11 degrees from Mach 0.8 to 1.2 ([case file][prometheus-case]).

What this shows: where rockets leave the rail slowly in a wind, the models differ, and which code
is nearer the truth is for real flights to say. The [real flights](#real-flights) below so far compare heights, not drift. This says nothing
about HPR Sim's own drag, which the next section compares, or about a real flight. The comparison
with OpenRocket is on its own page
([HPR Sim's flights against OpenRocket's](format/ork.md#the-simulators-flights-against-openrockets)).

### Whole flights with each code's own drag

The same six flights fly again, in [predicted](glossary.md#same-drag-and-predicted-mode) mode.
HPR Sim flies its own drag, from each design's shape, where same-drag mode gives it the declared
one. Both modes use HPR Sim's own [normal force](physics/aero.md), so only the drag differs.
Everything else is set up as in the same-drag flights above
([the predicted-mode decision][adr-023]).

RocketPy flies the drag each of its examples ships, as RocketPy 1.13.0 flies the example. That's a
drag curve for Calisto, Valetudo and Juno III, and a function of Mach for Prometheus 2022
([case file][prometheus-predicted-case]). It's a constant for NDRT 2020 (0.44,
[case file][ndrt-predicted-case]) and Bella Lui (0.43, [case file][bella-predicted-case]).

**In short: HPR Sim's heights are within 3% of RocketPy's for Calisto (+0.105%), Bella Lui
(+0.347%) and Juno III (+1.468%).** They're well above for Valetudo (+9.293%) and NDRT 2020
(+9.381%), where HPR Sim's drag is well below the example's. They're below for Prometheus 2022
(−11.371%), where its drag is above the example's through the coast ([report][report]). These are
results, not a pass or fail.

Neither code's drag is the truth. Each example's drag came from RASAero, OpenRocket or its team's
own estimate. So each number is compared with the same-drag flights' 3%
([the validation milestone](decisions-and-roadmap.md#m2-1)), but only as a
[target](glossary.md#gate-and-target). The rail-exit and landing speeds are compared with 0.1% and
the rail-exit time with 0.5% ([the tighter targets][adr-310]). A miss doesn't fail the test suite. It's reported and
explained in its case file ([Valetudo's][valetudo-predicted-case] and
[NDRT 2020's][ndrt-predicted-case], for example). The report is committed, so any number that
moves shows up in review.

Every predicted result of the report, as HPR Sim's difference from RocketPy:

| case | apogee, % (`apogee_agl_m`) | apogee time, % (`apogee_time_s`) | flight time, % (`flight_time_s`) | top speed, % (`max_speed_m_s`) | top Mach, % (`max_mach`) |
|---|--:|--:|--:|--:|--:|
| [`predicted-calisto-tests-motor-at-minus-1.373`][report] | +0.105% | −0.098% | +0.123% | +0.130% | +0.006% |
| [`predicted-valetudo`][report] | +9.293% | +5.705% | +8.199% | +2.026% | +1.970% |
| [`predicted-ndrt-2020-nose-to-tail`][report] | +9.381% | +5.884% | +6.278% | +1.153% | +1.127% |
| [`predicted-prometheus-2022-generic-motor`][report] | −11.371% | −6.708% | −7.679% | −2.744% | −2.893% |
| [`predicted-juno-iii`][report] | +1.468% | +0.847% | +1.218% | +0.272% | +0.078% |
| [`predicted-bella-lui`][report] | +0.347% | +0.213% | +0.255% | +0.035% | −0.027% |

| case | rail-exit speed, % (`rail_exit_speed_m_s`) | rail-exit time, % (`rail_exit_time_s`) | burnout height, % (`burnout_altitude_agl_m`) | burnout speed, % (`burnout_speed_m_s`) | impact speed, % (`impact_speed_m_s`) |
|---|--:|--:|--:|--:|--:|
| [`predicted-calisto-tests-motor-at-minus-1.373`][report] | −0.013% | −0.070% | +0.051% | +0.233% | −0.020% |
| [`predicted-valetudo`][report] | +0.025% | −0.108% | +1.174% | +2.555% | +0.009% |
| [`predicted-ndrt-2020-nose-to-tail`][report] | −0.002% | −0.086% | +0.587% | +1.288% | +0.022% |
| [`predicted-prometheus-2022-generic-motor`][report] | −0.017% | −0.030% | −1.519% | −2.979% | −0.008% |
| [`predicted-juno-iii`][report] | −0.004% | −0.142% | +0.248% | +0.305% | −0.002% |
| [`predicted-bella-lui`][report] | −0.017% | −0.027% | +0.080% | +0.043% | +0.021% |

| case | peak acceleration, burning, % (`max_acceleration_power_on_m_s2`) | peak acceleration, % (`max_acceleration_m_s2`) | peak acceleration time, % (`max_acceleration_time_s`) | apogee drift, % (`apogee_drift_m`) | landing drift, % (`landing_drift_m`) |
|---|--:|--:|--:|--:|--:|
| [`predicted-calisto-tests-motor-at-minus-1.373`][report] | −0.098% | −0.098% | +0.002% | −0.215% | −0.323% |
| [`predicted-valetudo`][report] | +0.250% | +0.250% | −0.030% | +11.191% | +9.308% |
| [`predicted-ndrt-2020-nose-to-tail`][report] | +0.512% | +83.059% | +8.751% | +12.652% | +11.360% |
| [`predicted-prometheus-2022-generic-motor`][report] | −0.531% | +19.062% | −10.606% | −13.369% | −12.458% |
| [`predicted-juno-iii`][report] | −0.024% | −0.024% | +0.002% | −14.463% | +17.335% |
| [`predicted-bella-lui`][report] | +1.797% | +1.797% | −0.029% | −4.791% | −10.904% |

The whole-trace numbers, in meters and meters per second, are defined as for the same-drag
flights. [Valetudo's][valetudo-predicted-case], [NDRT 2020's][ndrt-predicted-case] and
[Prometheus 2022's][prometheus-predicted-case] height RMS are outside the target. So is NDRT
2020's speed RMS. They miss for the reason their apogees do: HPR Sim's own drag differs from those
examples' drag. Each bound is 3% of that case's own RocketPy apogee or top speed, so it differs
from the same-drag bound. Juno III's height RMS, 39.2 m (129 ft), is inside its 83.9 m (275 ft) here,
at under half of it ([report][report]).

| case | height RMS, m (`series_height_rms_m`) | height bound, m | speed RMS, m/s (`series_speed_rms_m_s`) | speed bound, m/s |
|---|--:|--:|--:|--:|
| [`predicted-calisto-tests-motor-at-minus-1.373`][report] | +2.34 | 84.6 | +0.132 | 7.4 |
| [`predicted-valetudo`][report] | +69.3 | 20.9 | +2.58 | 3.2 |
| [`predicted-ndrt-2020-nose-to-tail`][report] | +105 | 38.1 | +6.26 | 5.5 |
| [`predicted-prometheus-2022-generic-motor`][report] | +409 | 128.8 | +8.78 | 10.3 |
| [`predicted-juno-iii`][report] | +39.2 | 83.9 | +0.550 | 6.8 |
| [`predicted-bella-lui`][report] | +1.83 | 16.2 | +0.137 | 2.9 |

Why the misses, largest first:

- **Valetudo and NDRT 2020 fly high: the drag.** HPR Sim's drag coefficient at Mach 0.3 is −45.1%
  from Valetudo's table. That table is hand-edited, at 1.44 times the drag of the OpenRocket
  export for the same rocket ([Aerodynamics](physics/aero.md#verification)). For NDRT 2020 it's
  0.332 against the example's constant 0.44 ([case file][ndrt-predicted-case]). These drags are
  compared at Mach 0.3 only. Less drag also means a later apogee, a longer descent and
  further to drift. That moves their times and drifts too.
- **HPR Sim's drag here is for the design as transcribed.** Where RocketPy's examples say nothing,
  the designs' fin thickness and edges and their surface finish are placeholders. These results
  compare HPR Sim's drag for those designs, not for the rockets as built. For Valetudo, the
  rocket's own OpenRocket finish and launch lugs take HPR Sim's drag coefficient from 0.577 to
  0.73. The file's body length and nose as well take it to 0.78
  ([Aerodynamics](physics/aero.md#drag-verification)). So a miss here isn't a gap for HPR Sim to
  close toward the example's drag.
- **The drifts of Juno III and Bella Lui in wind.** The causes are HPR Sim's body lift, its fins at
  large angles and its rail release, and Juno III's fin slope. They act as in same-drag mode ([the
  wind-path decision][adr-026]).
- **Prometheus 2022 flies low: the drag again, the other way.** Since
  [the drag through Mach 1](decisions-and-roadmap.md#m1-8b1), it passes Mach 1 on HPR Sim's own
  drag. It peaks at Mach 1.018 against RocketPy's 1.048. Its drag coefficient, coasting and under power,
  rises a little toward Mach 0.8, where the example's falls. So HPR Sim burns out slower, peaks −11.371% low
  and sooner, and its drifts and times follow ([report][report], [case file][prometheus-predicted-case]).
- **NDRT 2020's and Prometheus 2022's peak deceleration** at their main openings, +83.059% and
  +19.062%, are the added-mass difference explained above. Their times move +8.751% and −10.606%
  with the apogee ([report][report], [case file][ndrt-predicted-case]).

What this shows: with its own drag, the larger gaps are the two drags differing, not the flight. It doesn't say
which drag is right. The [real flights](#real-flights) below start to, one rocket at a time.

### Three flights against MAPLEAF

[MAPLEAF][mapleaf] is a third open-source flight simulator. It was written apart from HPR Sim and
from RocketPy, and it has its own aerodynamics. One apogee mixes two questions: do two codes fly a
rocket the same way, and do they give it the same drag? This comparison takes them apart. It
covers three public designs: Valetudo, Bella Lui and NDRT 2020, the RocketPy examples with a
tangent-ogive nose, the one curved nose MAPLEAF has. They are flown straight up in calm air to
[apogee](glossary.md#apogee), all below Mach 0.56. It says nothing about wind, a leaning rail, the
descent or supersonic flight. Neither code is the truth, and nothing here is held to a tolerance
([report][mapleaf-report], [the decision][adr-378]).

**In short: given the same drag and the same gravity, the two codes' apogees agree within
0.03 m (0.1 ft). With each code's own drag they differ by up to +6.73%**
([report][mapleaf-report]).

Each figure is HPR Sim's value less MAPLEAF's, as a percentage of MAPLEAF's
([report][mapleaf-report]).

| design | apogee, same drag | apogee, same drag and gravity | apogee, own drag | rail-exit speed, own drag |
|---|---:|---:|---:|---:|
| [Valetudo][mapleaf-report] | +0.35% | −0.00007% | −0.97% | +0.023% |
| [Bella Lui][mapleaf-report] | +0.13% | −0.00007% | +0.23% | +0.007% |
| [NDRT 2020][mapleaf-report] | +0.13% | −0.00154% | +6.73% | +0.005% |

- **The same drag.** Both codes fly one table of
  [drag coefficient](glossary.md#drag-coefficient) against Mach number, so what is left between
  them is everything but the drag. HPR Sim's apogees are then 0.13% to 0.35% above MAPLEAF's, and
  its [rail-exit speeds](glossary.md#rail-exit-and-rail-exit-velocity) 0.007% to 0.034% above
  ([report][mapleaf-report]).
- **The same gravity too.** MAPLEAF's gravity is the same at every latitude. HPR Sim's follows
  the site, and at these three it is 0.12% to 0.32% lower. Flown once more with its gravity
  matched to HPR Sim's at the pad (a *gravity-matched* flight), MAPLEAF's apogees come within
  0.03 m (0.1 ft) of HPR Sim's.
  Between its two time steps MAPLEAF's own apogee in those flights moves by up to 0.03 m
  (0.1 ft), so a difference smaller than that is not resolved ([the table][mapleaf-matched]).
- **A force MAPLEAF leaves out.** Beside the thrust, HPR Sim's equations of motion carry
  [internal-momentum](glossary.md#internal-momentum) terms: the effect of propellant and gas
  moving inside the burning motor. RocketPy's carry them too
  ([flight mechanics](physics/flight.md)). MAPLEAF's motor force is the thrust curve alone. As a
  measurement, MAPLEAF's gravity-matched flights were flown again with those terms added to its
  thrust as one force. At MAPLEAF's finer time step its apogee then falls by as much as 0.105 m
  (0.345 ft). At that step HPR Sim's apogees are 0.006 to 0.083 m (0.021 to 0.271 ft) above
  MAPLEAF's, where without the force they were within 0.03 m (0.1 ft). Those flights also move
  by as much as 0.065 m (0.214 ft) between MAPLEAF's two time steps. Whether the force brings the
  two codes' apogees nearer or parts them depends on the step. So the comparison sizes these terms
  and doesn't settle them ([the table][mapleaf-momentum]).
- **Each code's own drag.** Each works its aerodynamics out from the same outside shape. HPR
  Sim's apogee is 0.97% below MAPLEAF's for Valetudo, 0.23% above for Bella Lui and 6.73% above
  for NDRT 2020. Just after burnout, HPR Sim's drag coefficient is 2.4% above MAPLEAF's for
  Valetudo, and 7.7% and 25.6% below for the other two. MAPLEAF's is the higher on 11 of the 12
  parts both codes have ([by part][mapleaf-drag]). MAPLEAF was flown with its defaults. Like HPR Sim, it then takes
  the [boundary layer](glossary.md#boundary-layer) as
  [turbulent over the whole rocket](physics/aero.md#drag).
- **Where NDRT 2020's drag difference comes from.** Just after burnout MAPLEAF's drag
  coefficient for NDRT 2020 is 0.1157 above HPR Sim's. Split by term,
  [base drag](glossary.md#base-drag) is 58.7% of that difference and skin friction 43.7%, and the
  rail buttons, which only HPR Sim has, take 3.5% back. The two codes' base coefficients
  are within 2% of each other at that speed, so most of the difference is the area. MAPLEAF charges it on a base as
  wide as the rocket's largest tube. NDRT 2020 ends in a narrower one, so MAPLEAF's base area is
  1.715 times HPR Sim's ([by term][mapleaf-drag-terms]).
- **The friction's length.** MAPLEAF takes each body part's friction coefficient on that
  part's own length, and the fins' on their
  [mean aerodynamic chord](glossary.md#mean-aerodynamic-chord-mac). HPR Sim takes the whole
  rocket's length for every part. A shorter length gives a higher coefficient, and MAPLEAF's
  friction is the higher on every part ([by term][mapleaf-drag-terms]).
- **What the measurements say of it.** Four committed measurements bear on the difference,
  and they don't all point one way. NDRT 2020's logged flight points to MAPLEAF's whole drag as
  the nearer: on its own drag, HPR Sim's apogee is 9.36% above the log. That is one flight of
  a design whose fin edges and finish are placeholders, and it doesn't say which term is short.
  A base measured in flight behind a [boattail](glossary.md#boattail) holds HPR Sim's base rule
  the nearer. So does a flat base in a wind tunnel, but HPR Sim's rule is fitted to it. A wind-tunnel
  body's drag reads high in HPR Sim before any higher friction.
  So the comparison doesn't settle which term leaves HPR Sim's drag short on NDRT 2020
  ([against a measurement][mapleaf-measured]).
- **A leaning rail.** MAPLEAF at the pinned commit doesn't fly a leaning rail as given. On a
  rail 5.3° from the vertical it moves the rocket up a line 10.60° from the vertical, with its
  body 5.30° from it. So every flight here leaves a vertical rail in both codes
  ([the measurement][mapleaf-rail]).

What this shows: once the drag and the gravity are shared, the two codes' apogees on these three
straight-up flights are within 0.03 m (0.1 ft) of each other ([the table][mapleaf-matched]). It
doesn't say which code's drag is right. The [real flights](#real-flights) below start to, one
rocket at a time.

[mapleaf]: https://github.com/henrystoldt/MAPLEAF
[mapleaf-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/mapleaf-flights.md
[mapleaf-matched]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/mapleaf-flights.md#with-mapleafs-gravity-matched
[mapleaf-momentum]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/mapleaf-flights.md#with-the-internal-momentum-force-added
[mapleaf-drag]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/mapleaf-flights.md#the-drag-each-flew
[mapleaf-drag-terms]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/mapleaf-flights.md#what-the-split-says
[mapleaf-measured]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/mapleaf-flights.md#against-a-measurement
[mapleaf-rail]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/mapleaf-flights.md#mapleaf-on-a-leaning-rail
[adr-378]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0378-mapleaf-as-a-second-open-oracle-flown-on-three-public-designs.md

## Real flights

**In short: HPR Sim has flown 12 public real flights and compared each with its altitude log.
Read the way each log's altimeter reads the air, HPR Sim's [apogees](glossary.md#apogee) miss the
logs' by 9.4% on average. That's outside the 5% target ([evidence row G24](evidence.md#g24)).
With its sign the mean is −5.4%, and 7 of the 12 read low ([report][real-report]). Each log is
compared as logged. Where something is known to make a log read low or high, it is corrected
only where each miss is held to its band ([the corrections][real-data-part],
[the band](#the-band)).**

**Seven are RocketPy's [logged flights](decisions-and-roadmap.md#m2-3b), flown in ERA5 weather
and compared as soon as they were flown ([the decision][adr-082]). Their mean is 6.4%,
and −1.1% with its sign. Five of them miss by more than 5%. Each has an explanation checked
against the report's numbers: four are consistent with HPR Sim's drag, and one with the motor's
impulse. The other five flights were [predicted first](#predicted-before-compared). They miss by
13.5% on average, and no explanation is claimed for them ([report][real-report]).**

Seven of the 12 altimeters' kinds are assumed and none is calibrated (evidence rows
[G21](evidence.md#g21) and [G39](evidence.md#g39)). In the ten designs built from
RocketPy's examples, a fin's edge shape is a placeholder where no airfoil file or published section gives it
([the predictions' note on what is traced][predictions]). So read the numbers as
those 12 flights' ([report][real-report]), not as a bound on every rocket. The rest of this part is about the seven
compared first. The five predicted first have [their own part](#predicted-before-compared).

**Known issues.** Four open issues bear on these numbers. The [report][real-report] lists each
with the flights it covers. None of them changes a printed number.

- [#674](https://github.com/nrdptel/fusionspace-eridanus/issues/674) and [#1403](https://github.com/nrdptel/fusionspace-eridanus/issues/1403): seven altimeters are taken as barometric without
  evidence of how each made its height. If a log gives a height climbed instead, its error moves
  by the gap between the two readings on that day. Reading all seven as heights takes the mean
  over the 12 flights from 9.4% to 9.5% ([report][real-report]; *Reading the logs*, below).
- [#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676): no flight here is held out from every choice of model and every fit with its
  prediction written before its log is read. The five predicted first had their predictions
  written first, but the model has changed since. So these errors don't yet measure a flight the
  model has never seen, and which way that moves them isn't measured.
- [#1344](https://github.com/nrdptel/fusionspace-eridanus/issues/1344): a barometer's port or vent can make its trace read tens to hundreds of
  meters off during the climb. A trace read low makes a simulation that climbs too slowly look
  closer, so the climb RMS below may flatter HPR Sim.

**What is flown.** [RocketPy](glossary.md#rocketpy)'s documentation flies more than a dozen
rockets against their teams' logs. HPR Sim flies ten of them the way a user would: the seven here, and three of the flights
[predicted first](#predicted-before-compared). The design is
built from the example's masses and shapes, with HPR Sim's own aerodynamics. The thrust is the
example's own file, read as RocketPy reads it, to the same total impulse.

It flies from the example's launch rail and site. The weather is the launch hour's, from the
example's ERA5 file, a [reanalysis](glossary.md#reanalysis) of the atmosphere
([ERA5 weather files](format/era5.md)). Genesis and Lince were added to the public designs for this.

**What is left out, and why.** The sample is the documented flights HPR Sim can fly today:

| rockets | why not yet |
|---|---|
| Camões, Halcyon, Hedy | they fly their teams' own motors, outside HPR Sim's scope of commercial motors ([decision][adr-082]) |
| Valetudo, Defiance | their logs give an apogee, not a climb ([decision][adr-082]) |
| Valkyrie | its inputs are only in a data file ([decision][adr-082]) |

Astra, Andromeda and Erebus 11 are no longer left out: they are three of the five
[predicted first](#predicted-before-compared). Erebus 11 flies a
[COTS motor](glossary.md#cots-motor), a Cesaroni Pro54 K, most likely the 2437K660. Its thrust
file gives a total impulse of 2,418 N·s and a burn of 3.657 s, against that motor's 2,437 N·s and 3.69 s
([decision][adr-082]).

Juno III flies its team's own motor too, but its design was already public. HPR Sim flies the
thrust file as it would any other: nothing of the motor is modeled ([decision][adr-082]).

The [private designs](format/ork.md#the-simulators-flights-of-the-private-designs) add none. None is
the rocket of a flight in the [private collection of logs](VALIDATION.md#real-flight-data), so none
has a log to compare with ([the decision][adr-083]). A private flight collection added on
October 4, 2026 pairs designs with their flights' logs. Its 60 compared flights are
[below](#real-flights-of-the-private-collection).

**Reading the logs.** Every log here comes from a [barometric
altimeter](glossary.md#barometric-altimeter), or is assumed to
(evidence rows [G21](evidence.md#g21) and [G39](evidence.md#g39)). Such an altimeter turns pressure
into the [standard atmosphere](glossary.md#standard-atmosphere)'s altitude. On a day warmer than the
standard it reads less than the height climbed, and more on a cold one. It reads 6.5% less on a day
20 K warmer ([worked example](physics/atmosphere.md#pressure-altitude-what-a-barometric-altimeter-reads)).

Two logs record their pressure, and their heights are that reading, to 0.195 m (0.64 ft) and 1.321 m (4.33 ft)
([report][real-report]). So HPR Sim's height is read the same way, from the pressure of the air it
flew in at its center of mass. The table gives HPR Sim's apogee both ways. The reading moves it from −7.9% (Juno
III, in June at Spaceport America) to +1.7% (NDRT 2020, in February) ([report][real-report],
[decision][adr-082]).

The kind of four of these seven altimeters is assumed rather than known
([evidence row G21](evidence.md#g21)), and so is the kind of the three EuRoC 2022 ones among the
flights predicted first ([evidence row G39](evidence.md#g39)). Each row of the
[report][real-report] gives its evidence. Reading all 12 logs as heights would give a mean of
8.3%, but five logs are known to be barometric. Reading only the seven assumed ones as heights
gives 9.5%: the target is missed either way. Read that way, among the seven compared first,
Lince, whose simulated apogee as a height climbed is 3,880 m (12,730 ft) against its log's 3,588 m
(11,772 ft), would miss by more than 5% with no checked explanation, and Genesis wouldn't
([report][real-report], [decision][adr-082]).

Two logs also carry satellite (GNSS) heights, a geometric reference. Their barometric apogees are
0.943 and 0.935 of the satellite ones. HPR Sim's conversion makes its own apogee 0.931 and 0.921
of its height ([report][real-report]). That's the same direction and nearly the same size, 1 to
2 points lower on both, on the side of both flights' misses. Juno III's log is cut up to 20 m (66 ft)
below its apogee, which would put its own ratio as high as 0.941 ([decision][adr-082]).

Four of the seven logs are cut by hand just before a transient at their apogee, where the reading jumps. Juno
III's rises 62 m (203 ft) in 0.3 s as it levels off. The team's reported apogee is that
spike. At the cut its own velocity column still reads 17.5 m/s (57 ft/s) up. So its apogee may be 10 m (33 ft) to
20 m (66 ft) low ([report][real-report]). Cavour's is read to its apogee event, just after its
coast reached its logged peak of 2,785 m (9,137 ft). Two rows later the log's filtered height is 2,789 m (9,150 ft),
the team's official apogee: a rise of 8 m (26 ft) in 0.2 s from a fall of 5 m/s (16 ft/s), which
the rocket can't fly. It comes about 2 s before the drogue charge most likely fires
([decision][adr-293]).

**What is compared.**

- The apogee: the log's highest reading, against HPR Sim's highest point read the same way. A
  plus means HPR Sim flies higher.
- The climb: the root mean square (RMS) of HPR Sim's height less the log's over the ascent, the
  report's *trace RMS*. A log's clock starts when its altimeter says so, not at ignition. So both
  clocks are set to zero where each first reaches 30 m (98 ft). The RMS runs from there to the first of
  the two apogees ([report][real-report]). The descent isn't compared: which parachute opened,
  and when, was the team's.

The logs, thrust files and weather files are other people's data, so they stay out of the
repository. `cargo xtask real-flights` reads them from pinned copies of RocketPy and of the Macie XL repository (fetched with
`cargo xtask refs fetch rocketpy rocketry-files`) and commits only the numbers ([report][real-report]).

| flight | log apogee (m) | HPR Sim apogee (m) | apogee error | HPR Sim as a height (m) | climb RMS (m) | error on the team's drag |
|---|---:|---:|---:|---:|---:|---:|
| [Bella Lui, EPFL, 2020][real-report] | 459.0 | 461 | +0.39% | 461 | 2.3 | +0.24% |
| [NDRT 2020, Notre Dame][real-report] | 1,320.4 | 1,440 | **+9.36%** | 1,420 | 83.5 | +0.25% |
| [Prometheus, Western Engineering, 2022][real-report] ¹ | 3,896 | 3,460 | **−11.25%** | 3,710 | 233.0 | +0.09% |
| [Juno III, Projeto Jupiter, 2023][real-report] | 3,152 | 2,930 | **−7.09%** | 3,180 | 230.0 | −8.66% |
| [Cavour, Politecnico di Torino, 2023][real-report] | 2,785 | 2,930 | **+5.31%** | 3,040 | 115.9 | −2.20% |
| [Genesis, EuRoC 2023][real-report] | 2,917 | 2,690 | **−7.82%** | 2,820 | 126.3 | −0.13% |
| [Lince, EuRoC 2023][real-report] | 3,588 | 3,710 | +3.51% | 3,880 | 68.8 | −12.32% |

¹ Flown in the weather of the same day a year later, 2023, as RocketPy's example flies it. No
file of the flight's day is available ([report][real-report]).

Over these seven the mean absolute apogee error is 6.4%, and over all 12 it is 9.4%, against
the 5% target of the [validation plan][plan] ([gate and target](glossary.md#gate-and-target)). The largest climb RMS is
Juno III's, 7.3% of its apogee ([report][real-report]). No target is set on the climb. The
[census](#the-census) counts each climb against a bar of 3% of its apogee, the bound three RocketPy
comparisons hold a height RMS to. Bella Lui and Lince are within it ([census][census]). A trace
read low by a port's pressure error or a vent's lag makes a slow simulated climb look closer
([#1344](https://github.com/nrdptel/fusionspace-eridanus/issues/1344)).

**The last column is a diagnostic, not a prediction.** It flies each flight again on the drag the
example's RocketPy notebook specifies, in place of HPR Sim's. That drag is the team's estimate, a
table, a curve from RASAero II or a CFD analysis, or a constant given with no source. When the error
falls inside 5%, the miss is consistent with HPR Sim's drag. Neither drag is the truth. A team may
have tuned its drag to this very flight. On the teams' drag the seven's mean absolute error is
3.4% ([report][real-report]).

A notebook can reshape its thrust file to a stated burn time and total impulse, as Juno III's does.
Where one does, a second diagnostic flies the file as recorded.

**The five of the seven past 5%.** Each explanation is a claim the report checks against its own
numbers. A change to HPR Sim that makes one false fails `cargo xtask real-flights --check`, which
runs only where the pinned copies are. CI checks each claim against the committed numbers
([decision][adr-082]).

- NDRT 2020 is +9.36%, consistent with HPR Sim's drag. On the team's constant drag coefficient,
  0.44, the apogee is +0.25% ([report][real-report]). HPR Sim's own drag is lower, as it was against
  RocketPy flying the same constant.
- Prometheus is −11.25%, consistent with HPR Sim's drag. On the team's drag table the apogee is
  +0.09% ([report][real-report]). The barometric reading uses the temperatures of 24 June 2023,
  a year after the flight. Against the satellite heights, HPR Sim's conversion reads 1 to 2 points
  below the altimeter, both here and on Juno III. Juno III flew in its own day's weather, so the
  wrong day's share of the miss can't be told apart.
- Juno III is −7.09%, consistent with the motor's impulse. The notebook reshapes the team's
  own motor curve to 8,800 N s, 4.9% less than the file. On the file as recorded (9,251.7 N s, its
  negative end read as zero) the apogee is +1.38%. On the team's drag it's −8.66%
  ([report][real-report]).
- Cavour is +5.31%, consistent with HPR Sim's drag. On the curves the team labels RASAero II the
  apogee is −2.20% ([report][real-report]). HPR Sim's drag is below those curves, by 5% at Mach 0.3
  with the motor off or burning, and by 19% at Mach 0.85 ([Aerodynamics](physics/aero.md#drag-verification)).
- Genesis is −7.82%, consistent with HPR Sim's drag. On the team's curves the apogee is −0.13%
  ([report][real-report]).

These are consistent explanations, not proofs. The teams' drags, and the impulse a notebook sets,
are estimates too. Lince, inside the target on HPR Sim's drag, is −12.32% on its team's. That isn't
investigated ([report][real-report]).

> **How far to trust it.** For the seven compared first: measurements, but from altimeters not calibrated here. A barometer's error, the filter
> of the four that are filtered, and the assumed kind of four of them all sit in the reference.
> Drift and landing aren't compared. Speeds are, on another page
> ([a log against its simulation](comparing-a-flight.md)). HPR Sim's designs of these rockets have
> placeholder fin edges and surface finish, which move its drag.

### Predicted before compared

**In short: five more public flights were predicted before they were compared, and are now
compared. Three are RocketPy's logged flights from EuRoC 2022: Astra, Andromeda and Erebus 11. Two
are flights of Macie XL, an OpenRocket design in a public repository. Those two are flown as the
simulations saved in that design file, in standard air: no record gives the day's weather. The five
predicted [apogees](glossary.md#apogee) were merged, that is, committed to the project's public
history, before any of them was compared with its log
([the predictions][predictions]; decisions: [the three][adr-334], [the two][adr-337]). Against
their logs they miss by −7.11%, +5.17%, −8.79%, −16.91% and −29.68%. That is 13.5% on average,
and −11.5% with its sign ([report][real-report], [the decision][adr-342]). All five predictions
were revised after they merged: Erebus 11's by a change to the base drag, Astra's, Andromeda's
and Erebus 11's when the tip-off phase became the default, and Macie XL's first when its motor
took the masses of the file its design names. Later changes to HPR Sim's aerodynamics moved all
five. Both numbers are kept for each.**

Two open issues bear on these errors, and the [report][real-report] lists both. Three of the five
altimeters are taken as barometric without evidence of their make or sensor
([#1403](https://github.com/nrdptel/fusionspace-eridanus/issues/1403)). And though each prediction was written before its log was read, no flight is
held out from every choice of model and every fit made since ([#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676)).

The seven flights above were compared as soon as they were flown. A number published only after
its comparison could have been tuned to its own miss, even without meaning to. These five went the
other way round. Their inputs, the rule each log's apogee is read by, and HPR Sim's
predictions went onto `main` first. The comparison came in a later change, which prints each
prediction below beside its error
([twelve public flights, predictions first](decisions-and-roadmap.md#m2-3d)).

| flight | impulse flown (N·s) | merged prediction (m) | HPR Sim today (m) | log apogee (m) | apogee error | as a height climbed (m) | every input traced |
|---|---:|---:|---:|---:|---:|---:|---|
| [Astra][real-report] ([Cesaroni 4263L1350-P][predictions]) | 4,280 | 3,040 | 3,020 | 3,250 | **−7.11%** | 3,140 | yes |
| [Andromeda][real-report] ([its team's thrust file][predictions]) | 9,870 | 3,580 | 3,620 | 3,439 | **+5.17%** | 3,770 | no |
| [Erebus 11][real-report] ([a Cesaroni Pro54 K, the example's thrust file][predictions]) | 2,418 | 2,710 | 2,740 | 3,002 | **−8.79%** | 2,830 | yes |
| [Macie XL, flight 1][real-report] ([AeroTech I284W][predictions]) | 600 | 706 | 700 | 842.8 | **−16.91%** | 700 | no |
| [Macie XL, flight 2][real-report] ([Cesaroni 601I350-16A][predictions]) | 601 | 693 | 688 | 977.8 | **−29.68%** | 688 | no |

The error is of the apogee flown today, which is no longer the merged prediction for any of the
five. Astra and Macie XL's two flights now fly lower than the merged predictions, and Andromeda and
Erebus 11 higher. The merged predictions missed the logged apogees by −6.54%, +4.14%, −9.58%,
−16.21% and −29.17% ([report][real-report]).

Erebus 11's apogee rose when [ADR-362](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0362-base-drag-behind-a-boattail-below-mach-0-8-held-to-the-hermes-a-3a.md)
relieved the base behind a boattail below Mach 0.8.
[The tip-off phase becoming the
default](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0367-the-tip-off-phase-is-the-default-what-moved-and-what-flies-held-straight.md)
then moved it, Astra and Andromeda. Macie XL's first flight moved when its motor took [the masses of
the file the design
names](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0434-m10-2b17-in-three-and-the-motors-a-file-names.md).
Last came three changes to the aerodynamics: the [drag past Mach 1][adr-490], the [base
drag][adr-491] and the [fins at large angles][adr-494]. Macie XL's second flight moved by the last
two.

**What the comparison shows.** Four of the five read low, and all five miss by more than 5%. The
[report][real-report] claims no explanation for them. The two diagnostics it flies among the seven, each team's drag
and Juno III's thrust file as recorded, aren't flown for these five, and their climbs aren't compared
([the open issue](https://github.com/nrdptel/fusionspace-eridanus/issues/1436)). What the report
does give is each flight's tags, written before the comparison.

Astra and Erebus 11 are the two tagged as having every input traced. Both read low, by −7.11% and
−8.79%. The seven compared first carry no tag, because they were compared
before tags existed, so they are counted in neither tagged group. Over
the 10 flights flown in ERA5 weather the mean is 6.6%, and −1.8% with its sign
([report][real-report], [the decision][adr-342]).

**How each log is read.** By the rule merged with its prediction, which a test holds the reader
to. The three EuRoC 2022 logs give the highest reading of their height column, with the log read
whole. The two Macie XL logs give the apogee in the altimeter's own header, never the highest
sample. On flight 1 a spike of one sample lifts the highest sample to 1,052.8 m (3,454 ft), which is
210.0 m (689 ft) above the header's apogee ([report][real-report]). Each log must be the file
whose [digest](glossary.md#digest) was committed with its prediction.

**A prediction that changes.** A merged prediction is never edited. If a later change to HPR Sim
or to an input moves one, `cargo xtask real-flights` fails until the code lists a revision for
it: the number flown now, and the reason. The report then prints both numbers and both errors,
and gives the means over the merged predictions too. All five have been. Erebus 11 was revised by
[ADR-362](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0362-base-drag-behind-a-boattail-below-mach-0-8-held-to-the-hermes-a-3a.md),
the base drag behind a boattail. Astra, Andromeda and Erebus 11 were revised when
[the tip-off phase](physics/flight.md#tip-off) became the default: each has two rail buttons.
Macie XL's first flight was revised when its motor took the masses of the file its design names.
The later changes to the aerodynamics revised all five.
On the predictions as first merged, the 12 flights miss by 9.2% on average, and by −5.4%
with the sign ([report][real-report]).

The predicted apogee is what a [barometric altimeter](glossary.md#barometric-altimeter) would
read in the air the flight is flown in: the day's for the three EuRoC 2022 flights, the stored
simulation's standard atmosphere for the two Macie XL flights. Each log is taken to be a
barometric altimeter's. For the three EuRoC 2022 flights that is assumed: no
notebook says how its altimeter makes a height ([evidence row G39](evidence.md#g39)). Astra's
reading is 3,020 m (9,910 ft), against a predicted climb of 3,140 m (10,300 ft)
([the predictions][predictions]). The reading is the lower of the two because an altimeter turns
pressure into height with the standard atmosphere, and the air over the site that day was warmer
than that
([pressure altitude](physics/atmosphere.md#pressure-altitude-what-a-barometric-altimeter-reads),
[the weather's record][euroc-weather]). The comparison uses the reading, as it does for the
seven.

**Traced** means the flight's own record, here RocketPy's example notebook, states every input
that moves the apogee, bar what no RocketPy example records: the surface finish, the rail
buttons' size, the fins' thickness where no airfoil file gives it, and their edge shape where no
airfoil file or published section does. Those are placeholders in the designs built from the examples, the seven's too, and
they move the drag (the seven's fin edges are [evidence row G21](evidence.md#g21)'s guesses). So a traced
flight's inputs are stated, not exact.

**How the three EuRoC 2022 flights are flown.** By the seven's method: the design built from the example's masses and shapes,
on the example's own thrust file, from its rail and site, in the launch hour's ERA5 air. The three
share one weather file in a newer format. A committed script converts it and checks that the four
fields' values survived bit for bit ([ERA5 weather files](format/era5.md#converting-a-current-file)).

**Andromeda is tagged not traced.** Two things that move its apogee aren't settled by its record.
It flew air brakes, and nothing public says whether, when or how far they opened. If they did, a
flight with none, like this one, reads high by an unknown amount. Its thrust file also holds
9,866.7 N·s, more than the 8,428.7 N·s on the bundled certified curve of the Cesaroni M2020 it is
named for. On that curve the same design, at the same mass, is predicted at 3,050 m (10,010 ft).
That figure is shown for scale and enters no average of errors. Against the log it reads
−11.32% ([report][real-report]). The counted prediction is the
team's file's, as every RocketPy flight here flies its example's own thrust file. It is also the
one prediction of the five that passes Mach 1, at Mach 1.014
([the predictions][predictions],
[Andromeda's thrust curve](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/andromeda-impulse.md)).

**The two Macie XL flights** have no example notebook. Their record is
[a public repository](https://github.com/rlhatcher/rocketry-files/tree/2ddcaf8858a71f9b4d910877c603ed95fe0a9769/macie)
(MIT): one OpenRocket design file, a page about the rocket and each flight's logs. HPR Sim reads
the file whole, as OpenRocket 24.12 saved it. Its stage's mass override adds to its parts
([a stage's added mass](physics/design.md#a-stages-added-mass)). The file holds a stored simulation
named for each flight: an OpenRocket run saved inside the design file, with its motor and its
launch conditions. That is what is flown: its motor, from its vertical 1 m (3.3 ft) rod, in its
steady 2 m/s (6.6 ft/s) wind and the standard atmosphere, at sea level
([the Macie XL predictions](decisions-and-roadmap.md#m2-3d5)). Four things are left out: the
stored wind's turbulence, the parachutes (the file opens one at apogee and the other lower, on
the way down, so neither moves the apogee), the day's weather and each pad's height above sea
level.

ThrustCurve.org can hold several data files for one motor, and HPR Sim bundles them. Each motor's
thrust comes from the bundled file that the design names by its [digest](glossary.md#digest), the
file holding the curve OpenRocket flies. For the I284W that is not the first file of the bundle,
whose thrust is as far from OpenRocket's curve as 0.373 of that curve's peak thrust
([the decision][adr-337]). Each flies that file's masses too, which are OpenRocket's: for the I284W
310 g of propellant and 555 g loaded, where the bundle's first file gives 314 g and 556 g. Both logs are a PerfectFlite altimeter's, which is barometric
([`.pf2` files](format/pf2.md)). At these apogees, in the standard atmosphere, the reading and
the climb agree within 0.1 m (0.4 ft).

**Both are tagged not traced** ([the decision][adr-337]). For these two the record is the
repository: its design file, its page and its logs. It gives no date, weather or rail. Of the
launch site it gives only each log's pad height above sea level, 3.7 m (12 ft) for flight 1 and
11.3 m (37 ft) for flight 2. The stored simulation's conditions are flown, its sea level among
them; all nine simulations in the file carry the same ones. Nothing says the rocket was weighed as
flown. And HPR Sim's `.ork` reader warns on both curve files. The I284W file's impulse is 1.28%
from ThrustCurve.org's figure for the motor. The 601I350-16A file's loaded mass is 616 g,
against ThrustCurve.org's record of 782 g. The file the design names is flown all the same, and
each warning is kept with its prediction.

The design file also keeps the apogees OpenRocket's own runs of the two simulations reached,
705 m (2,313 ft) and 692 m (2,270 ft) ([the decision][adr-337]). They are another simulator's
numbers, not measurements, and are shown beside the predictions without being counted. Where the
two programs agree, that is one program agreeing with another on the same file. It says nothing
about how close either is to what flew.

Against the logs those two runs read −16.40% and −29.26%, beside HPR Sim's −16.91% and −29.68%
([report][real-report]). So both programs miss these two flights by about as much, on a file
whose record leaves the day's air, the rail and the flown mass untraced. The report doesn't say
which input, if any, is behind the miss.

The choice to fly each stored simulation's own conditions, and the tags, were written after HPR
Sim had first flown the file at `hpr sim`'s defaults, and that run's apogee had been seen
([the decision][adr-337]). That order is the
maintainer's statement; no check can show it.

> **How far to trust it.** Measurements, but from altimeters not calibrated here, and three of the
> five altimeters' kinds are assumed ([evidence row G39](evidence.md#g39)). Three of the
> five flights are tagged not traced, so their misses hold an unknown share from inputs no record
> gives. The measured apogees were already published, so the targets were known when the inputs
> were written down. Merging first does one thing:
> an input changed after seeing HPR Sim's own miss now shows as a change to a merged number.

RocketPy and the Macie XL repository had published the measured apogees before the predictions
were made. Each log was also looked at, for its columns and for a spike near its peak, before its
rule was fixed. The code keeps the merged apogees as first merged, to the digit the page prints,
and each revision beside its own ([report][real-report]). A test that CI runs fails a committed report whose
prediction has moved from them with no revision listed.

**Flying them again** needs RocketPy's files and the Macie XL repository's, which CI doesn't
have. After `cargo xtask refs fetch rocketpy rocketry-files` and the weather file's
[conversion](format/era5.md#converting-a-current-file),
`cargo xtask public-predictions --check` fails when a prediction flown now differs from the
committed one. `cargo xtask real-flights --check` flies all 12, reads the five logs again and
fails when the committed report doesn't reproduce. The list of merged apogees is in the code, so a change to it shows in the code's
history.

**How much of each miss the integrator could be.** Part of any miss could come from the
numerical integration itself. To bound it, each of the 12 public flights above is flown twice
more: as the report flies it, and with the integrator's error tolerances divided by 32, which
takes 1.26 to 1.99 times the steps. ASME V&V 20 is a standard for putting an uncertainty on a
comparison of a simulation with a measurement, and its solution verification is built on
Roache's grid convergence index. That index, here on two runs, turns the two apogees into the
integrator's part of a validation uncertainty, u_num
([the integrator's part, M1.14b16](decisions-and-roadmap.md#m1-14b16)).
[The decision behind it][adr-373] gives its assumptions; the standard itself wasn't read, only
open texts on it. The largest
u_num is 4.5968 mm (0.18 in), and every flight's miss is at least 1,400 times its own
([the report's section][real-uncertainty]). So a finer step can't account for any of these
misses. This doesn't test the models, the inputs or the logs.

**How much of each miss the log could be.** Part of a miss could also be the log's own error.
For 8 of the 12 flights a published accuracy exists. The altimeter's own manual gives one for
3. For the other 5 it is the datasheet of the pressure sensor the maker names. Prometheus's
TeleMetrum is the exception: its manual lists two sensors. The report takes the MS5607, whose
output steps by 1 Pa, as its log does. The report combines that accuracy with
the sensor's noise, the log's resolution (the smallest step it records) and its filter, where
those are known. The result is the log's part of the validation uncertainty, u_D: one
[standard deviation](glossary.md#standard-deviation) of the logged apogee
([the log's part, M1.14b17](decisions-and-roadmap.md#m1-14b17)). [The decision behind it][adr-375] gives each
rule and its source. The largest u_D is 10.1 m (33.1 ft), on Prometheus
([the report's section][real-data-part]).

Where something is known to make a log read low or high, the report corrects the log's apogee
for it instead of adding it to u_D. A correction is what is added to the log's apogee, so a
positive one says the log reads low. The largest is on Juno III, +16.3 m (53.5 ft). The report
reads that log only to 24.60 s, while the rocket is still climbing. Juno III's miss, HPR Sim
less the log, is −223.6 m (−734 ft) on the log as logged. Against its corrected log it is
−239.9 m (−787 ft). Measured that way, each of the 8 misses is at least 15 times its own u_D
([the same section][real-data-part]). So the log's part can't account for these misses either.
The misses above stay on the logs as logged ([the decision][adr-376]). A correction is worked
out for only 8 of the 12 logs, so correcting those rows would put two kinds of figure in one
mean. The other 4
flights have no published accuracy. One log is the team's own avionics, and RocketPy's notebooks
call the other three only "COTS altimeter". The report lists them by name and gives them no u_D.

These are published figures for a kind of altimeter or sensor, not calibrations of the units
that flew. Pairs of altimeters flown on one rocket suggest that one altimeter's apogee has a
standard deviation of about 0.34% of the apogee, taking its errors as normal. The largest gaps
between pairs run wider than that. The figure takes one pair from each of 60 published flights
([the note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/dual-altimeter-spread.md)).
A flight that carried three altimeters has three pairs, and any of them could stand in for it.
Which one does moves the figure between 0.26% and 0.41%. Redrawing the 60 flights at random 4,000
times puts it between about 0.25% and 0.65% in 95% of the draws (the note gives the method).
On 7 of the 8, u_D is under 0.34% ([the section][real-data-part]). The ranges' ends are rounded
to 0.01 percentage points, so a true end may lie up to 0.005 further out. Count again with each
end moved out that far. Then 4 to 7 of 8 are under, depending on which pair stands in for a
three-altimeter flight, and 3 to 8 across the resampled range (3 at its low end, all 8 at its
high end). So these flights can't settle which way u_D errs; at 0.34% alone, u_D would look more
likely too small than too large. Too small a u_D makes the band below narrower, which a miss fits
inside less easily.

One thing is left out of u_D on purpose. A
[barometric altimeter](glossary.md#barometric-altimeter) reports the
[standard atmosphere](glossary.md#standard-atmosphere)'s altitude of the pressure around it. On
a warm day that is less than the height climbed: by as much as 282 m (925 ft) on these
flights. HPR Sim's apogee is read the same way, so that difference is in both numbers. The
report's table also turns both apogees into heights climbed. A miss then changes by
as much as 27.7 m (90.9 ft) on one flight. On another it changes by as much as 0.12 percentage
points of the apogee ([the report's table][real-conversion]). That change is the miss itself counted in the day's
air, not an error of the log. What this doesn't cover is an error in the air the flight is
simulated in. That is an input's uncertainty: the air's temperature is one of the five inputs
below.

**How much of each miss the inputs could be.** HPR Sim flies each flight on a stated mass,
thrust curve, rail angle and air: its example's, or a design file's in standard air for the two
Macie XL flights. None of those is exact, so part of a miss could be theirs. The report gives
five inputs a [standard deviation](glossary.md#standard-deviation) each, and lists every figure
with its source ([the report's section][real-input-part]):

- **the mass without motors:** 0.5% for a team's stated mass, taken as weighed, and 10.75% for a
  design file's ([the same section][real-input-part]);
- **each motor's [total impulse](glossary.md#total-impulse):** 2.5%
  ([the same section][real-input-part]);
- **the wind:** 2 m/s (6.6 ft/s) on each of two axes, for ERA5's wind at the flight's hour
  ([the same section][real-input-part]);
- **the rail's angle:** 1° on each of two axes ([the same section][real-input-part]);
- **the air's temperature:** 0.9 K, for ERA5's air at the flight's hour
  ([the same section][real-input-part]).

Three flights fly wind and air that aren't their own day's: Prometheus and the two Macie XL
flights. They take wider figures, 4.47 m/s (14.7 ft/s) on each axis of the wind and 8.66 K for
the air. The report then
flies each of the 12 flights 200 times more with all five drawn at once. That is a
[Monte Carlo](glossary.md#monte-carlo) run on a Latin hypercube. Each input's distribution is
cut into 100 equally likely shares. Every share is flown once in each of two sets
([the same section][real-input-part]). The standard deviation of the 200 apogees is the inputs'
part of the validation uncertainty, u_input
([the inputs' part, M1.14b18](decisions-and-roadmap.md#m1-14b18)).
[The decision behind it][adr-376] gives the reasons. The drag is not one of the inputs: it is
what the comparison tests.

u_input is by far the largest of the three parts. It runs from 23.7 m (78 ft) on Bella Lui to
153.1 m (502 ft) on Prometheus ([the report's section][real-input-part]). On 10 of the 12
flights the largest share of it is the motor's total impulse. These are figures for a kind of
input, not measurements of the rockets that flew. No team here published a measured uncertainty
for its own rocket's mass or motor. The impulse's figure is a floor. A commercial motor's file
is taken to be one test of its type on a stand. For 21 AeroTech motor types that Tripoli Motor
Testing tested a second time, the two tests differ by a standard deviation of 3.56%. Some of
those motors changed between their tests. The 21 pairs are all AeroTech's. Other makers' motors
are given the same figure: no pairs were found for them. If all of that scatter is the test stand's, a flown motor stands 2.5%
from its file, the figure used. If all of it is from motor to motor, it stands 3.56% off where
each test fired one motor. It stands 5.03% off where each test's figure is the mean of three
motors. That top assumes three motors in each test. Had a test fired more, the top would be
higher still, and unequal counts could move it either way. Neither the split nor the number
fired is known. The 2.5% floor assumes both tests' stands measure equally well: if the file's
stand measured better than the retest's, the floor would be lower. It is also a floor for the
random part only. Both tests of a pair may share a calibration error of the stand. That error
cancels in the pair's difference, so the pairs can't show it. But it would still separate a
flown motor from its file. Three flights (Juno III, Andromeda and Erebus 11) fly a team's own curve or one of no
stated origin. They borrow the 2.5% ([the same section][real-input-part]).

<a id="the-band"></a>**The band.** The three parts are u_num (the integrator), u_D (the log)
and u_input (the inputs). They combine into the validation uncertainty, u_val: the square root
of the sum of their squares. u_val is one standard deviation of the miss that a perfect model
could still show. A miss is within its band when it is no more than twice u_val from zero. That
covers about 95% if the three errors are roughly normal. The report holds each miss, measured
against its corrected log, to its band ([the report's section][real-band]). Of the 8 flights
with a u_D, 4 are within (Juno III, Cavour, Lince and the first Macie XL flight) and 4 are
outside. HPR Sim reads high on 1 of the 4 (NDRT 2020). It reads low on 3 (Prometheus, Genesis and
the second Macie XL flight). The 4 flights with no u_D get no band.

That count moves with the inputs' figures, both ways ([the same section][real-band]). With the
impulse at 3.56%, 5 of the 8 would be within. At 5.03%, Prometheus and Genesis would join them,
for 7 of the 8. Only the second Macie XL flight is outside at all three figures. The other way, a rocket
as built is usually heavier than its design file, by a median 7.4%. The note behind that median
has low confidence in it as a figure for rockets in general. One team supplies many of the
rockets in it. With that growth taken out of the two Macie XL flights, the first would be outside too on the figures
used, and 3 of the 8 would be within.

How to read a band:

- **A miss outside its band** is more than the integrator, the inputs and the log can account
  for between them, on the figures above. What is left has the miss's sign, and its size is the
  miss, give or take the band. It is the model's own error together with anything the inputs'
  part leaves out (the burn time, the center of mass, a misalignment, the rail's friction) and
  the known effects the report doesn't correct ([its lists][real-input-part]).
- **A miss within its band is not a pass.** It says this comparison can't tell the model's error
  from the inputs', the log's and the integrator's. The model's error could be anything up to
  the miss plus the band, either way.
- **Meeting the band is not the aim.** A wider band is easier to meet, and the band widens with
  every input that is known less well. So a count of flights within their bands would improve
  by knowing less about them. What the band gives is the size and sign of what is left, on the
  flights where that can be told.

### Real flights of the private collection

These are a private collection's [logged apogees](decisions-and-roadmap.md#m2-3c1)
([the decision][adr-184]), [rechecked](decisions-and-roadmap.md#m2-3c5) against the collection's
catalog ([the recheck][adr-238]). **In short: HPR Sim and [OpenRocket](glossary.md#openrocket) flew
60 real flights in the weather of their day. Both over-predict: HPR Sim's
[apogees](glossary.md#apogee) are +6.2% above the logs on average (mean absolute 10.9%),
OpenRocket's +6.7% (11.3%). HPR Sim is slightly closer on both. The two codes agree within 5%
on all 60 ([report][fixture-report]). Neither meets the 5% target.**

An open issue bears on HPR Sim's errors here ([#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676)): no flight is held out from every
choice of model and every fit with its prediction written before its log is read. The held-out
half below is held out from later choices only, not blind. Which way that moves the errors isn't
measured ([report][fixture-report]).

Where the two codes differ from each other, it is mostly in drag: drag is the largest part of
the gap on 62 of the 68 flights both fly ([report][fixture-report];
[the gap between the two codes, by cause](#the-gap-between-the-two-codes-by-cause)).

The [report][fixture-report]'s histogram gives the low side, the one a waiver depends on: its bins
below zero hold the flights whose simulated apogee is below the logged one.

The gap to the logs is mostly not a difference between the two codes, and what causes it isn't
shown here. The flights' owners allow only aggregate statistics, so no flight is named here.

**Held out.** A hash of each flight's id holds out a third in expectation, here 23 of the 60
([decision](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0332-m2-7-in-two-the-halves-and-the-fits-guard-then-predictions-first.md)).
On them HPR Sim misses by 14.5% (mean absolute) and OpenRocket by 15.0%; on the other 37, 8.7%
and 8.95% ([report][fixture-report]). Fits across flights, the scoreboard's check included, leave
the 23 out. All 60 were seen before the split, so neither half is blind. A flight added later is
compared only once its prediction, made with no logged apogee, has its hash merged first.

**What is flown.** The collection pairs each design as flown with its own flight's log, the
motor, date, site and the [ERA5](glossary.md#reanalysis) weather of the day
([decision](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0151-hpr-sim-fixtures-joins-the-reference-library-as.md)).
Of its 89 best-documented flights (tier A, a first grading), 83 have an OpenRocket `.ork` design
([report][fixture-report]). Its catalog, a
second reading of each flight's sources made later, proposes a tier for each again
([recheck][adr-238]):

- A: the design, motor, log, day and site are each tied to the flight;
- B: one of them is inferred, most often the motor;
- C: the design isn't shown to be the rocket flown.

HPR Sim flies the whole ERA5 profile of the launch hour: temperature, pressure and wind at every
level. OpenRocket 24.12 can take only a temperature and pressure at the pad, with the standard
atmosphere above. So it gets those, and the same wind every 50 m (164 ft) ([report][fixture-report]).
Both fly OpenRocket's curve for the motor the file names, from the same rail, with no parachute
opened. A third row flies HPR Sim in OpenRocket's air, which shows
how much of the difference between the codes is the atmosphere.

**What each log says.** Every log here is a [barometric
altimeter](glossary.md#barometric-altimeter)'s. Such an altimeter turns pressure into the
[standard atmosphere](glossary.md#standard-atmosphere)'s altitude and subtracts the pad's. So on a
warm day it reads less than the height climbed
([worked example](physics/atmosphere.md#pressure-altitude-what-a-barometric-altimeter-reads)).

The comparison turns each reading back into a height through the day's ERA5 air. Across these
flights the heights came out 1.0366 times the readings on average, from 0.9601 to 1.0777 times
([report][fixture-report]). Where a log's highest value was an ejection charge's pressure spike,
the reading before the charge was taken. Of the 83 readings, 24 differ from the collection's own
figure by more than 0.5%, each with its reason recorded ([decision][adr-184]).

| [report][fixture-report] | flights |
|---|---:|
| [tier A, from a `.ork`][fixture-report] | 83 |
| [flown by HPR Sim][fixture-report] | 68 |
| [flown by OpenRocket 24.12][fixture-report] | 79 |
| [flown by both][fixture-report] | 68 |
| [left out: an airbrake or canard acted on the climb][fixture-report] | 6 |
| [left out: the design posted is not the rocket flown][fixture-report] | 1 |
| [left out: the rocket tumbled through its climb][fixture-report] | 1 |
| [compared with the log][fixture-report] | 60 |

| [over 60 flights][fixture-report] | mean | median | mean absolute | flights within 5% | flights within 10% |
|---|---:|---:|---:|---:|---:|
| [HPR Sim][fixture-report] | +6.2% | +6.1% | 10.9% | 14 | 31 |
| [HPR Sim held straight on the rail][fixture-report] | +6.2% | +6.1% | 10.9% | 14 | 31 |
| [OpenRocket 24.12][fixture-report] | +6.7% | +6.1% | 11.3% | 13 | 31 |
| [HPR Sim in OpenRocket's air][fixture-report] | +6.35% | +6.3% | 11.0% | 13 | 31 |
| [HPR Sim against OpenRocket][fixture-report] | −0.46% | −0.60% | 1.34% | 60 | 60 |

Each error is the simulated apogee less the logged one, over the logged one, in percent. So a
positive error is a prediction above the log. The mean absolute error averages the errors without
their signs.

The first row is HPR Sim as it flies by default: a design with two or more rail guides at
different stations leaves the rail by [the tip-off phase](physics/flight.md#tip-off). OpenRocket has no
such phase. So each row that compares
with OpenRocket flies HPR Sim held straight on the rail, the phase off: the second row, the last two, and
every split of the gap below.

The last row is HPR Sim's apogee less OpenRocket's, over OpenRocket's. A positive
value means HPR Sim flies higher. "Within 5%" and "within 10%" count the flights whose error is
strictly smaller than that, either way ([report][fixture-report]).

#### How often the apogee ranges hold the logs

A [Monte Carlo](glossary.md#monte-carlo) run flies a design many times with its inputs scattered,
and gives a range of apogees. A 90% range claims that nine real flights in ten end inside it.
[This check](decisions-and-roadmap.md#m2-8a) ([the decision][adr-386]) counts whether they do, on
the 60 flights above. **In short: with input spreads taken from published figures, the 90% range
held the logged apogee on 51 of the 60 flights (85.00%), and the 50% range on 23 (38.33%). Sixty
flights can't tell either share from its range's name: the 50% range's could be from 26.07% to
51.79%, and the 90% range's from 73.42% to 92.91%. But both ranges sit too high. Of the logs, 8 lie
below the 90% range and 1 above, where a right range has 3 each** ([report][ranges-report]).

[`hpr sim`](cli.md#the-apogees-ranges) prints these two ranges under the apogee it predicts,
unless it's told not to or the run can't give both. Each has its count beside it, from the first
and fourth rows below. Its plot draws them as a band.

| [range and flights][ranges-report] | flights compared | flights it held | share held | 95% bounds on the share |
|---|---:|---:|---:|---:|
| [the 50% range, every flight compared][ranges-report] | 60 | 23 | 38.33% | 26.07% to 51.79% |
| [the 50% range, the calibration half][ranges-report] | 37 | 16 | 43.24% | 27.09% to 60.52% |
| [the 50% range, the held-out half][ranges-report] | 23 | 7 | 30.43% | 13.21% to 52.92% |
| [the 90% range, every flight compared][ranges-report] | 60 | 51 | 85.00% | 73.42% to 92.91% |
| [the 90% range, the calibration half][ranges-report] | 37 | 32 | 86.49% | 71.22% to 95.47% |
| [the 90% range, the held-out half][ranges-report] | 23 | 19 | 82.61% | 61.21% to 95.05% |

The halves are the split described under *Held out* above ([report][ranges-report]): 23 flights
that fits across flights leave out, and the other 37, the calibration half. No spread here was
fitted to either, so the split shows only whether the count holds across it.

Each flight was flown 1,000 more times, as [`hpr mc`](cli.md#hpr-mc) flies a run, from the same
inputs as the comparison above: the design as read, the day's air and wind, its rail
([report][ranges-report]). Six inputs are drawn about the design file's values, each with a
[standard deviation](glossary.md#standard-deviation) stated before any flight was counted: the
mass without motors (10.75%), the drag coefficient (16.3%), the motor's total impulse (3.56%), its
burn time (9.2%), the rail's tilt (1°) and its heading (5°).

The [report][ranges-report] gives each one's source. None was fitted to these flights. The 50%
range runs from the run's 25% point to its 75% point, and the 90% range from its 5% point to its
95% point. A sample that fails counts against its range. None of the 60,000 did.

The bounds are two-sided 95% [Clopper-Pearson](glossary.md#clopper-pearson-bound) intervals, each
rounded outward. They give the shares, over all such flights, that could have given a count like
this one. A level outside its bounds is a range these flights show to be wrong. A level inside
them isn't shown to be right: the flights only can't tell it from right. The held-out half's 23
flights can't tell a 90% range from one that holds 61.21% ([report][ranges-report]).

What the misses show:

- **The misses are mostly logs below the range** ([report][ranges-report]). At 50%, the log is below
  the range on 25 of the 60 flights and above it on 12. At 90%, it's below on 8 and above on 1. The
  logged apogee sits a median 5.2% below its run's median apogee. That is the same lean as
  the over-prediction in the table above: a run scatters its inputs about the file's values.
- **So both ranges sit too high** ([report][ranges-report]). A right 90% range has 5% of its logs
  below it and 5% above. This one has 13.33% below, with 95% bounds of 5.93% to 24.60%, and 1.67%
  above, with bounds of 0.04% to 8.94%. A right 50% range has 25% below it, and this one has 41.67%,
  with bounds of 29.06% to 55.12%. The bounds take the 60 flights as independent, and flights of one
  design or one flier aren't
  ([#1814](https://github.com/nrdptel/fusionspace-eridanus/issues/1814)). Were they worth fewer
  independent ones, the bounds on the share below the 90% range would take in 5%, and the lean
  wouldn't be shown there. Six of the 8 logs below are among the 19 early deployments (*Early
  deployments*, below). The 41 flights without them have 2, about what a right range has. Their 50%
  range has 12 logs below it and 12 above, where about 10 each are due: no lean shows.
- **How wide the runs are** ([report][ranges-report]). A run's standard deviation is a median
  10.60% of its apogee, from 9.02% to 17.69%. Its 50% range is a median 13.59% of the apogee wide,
  and its 90% range 34.25%.
- **The held-out half does worse** ([report][ranges-report]): 7 of its 23 flights at 50%, and 19 at
  90%. Its logs sit a median 9.4% below their runs' medians, against 2.2% in the calibration half.
- **Without the early deployments** ([report][ranges-report]; *Early deployments*, below), over
  41 flights, the 90% range holds 38 (92.68%). The 50% range holds 17 (41.46%).

The counts were predicted before the first run: about 20 of the 60 at 50% and about 47 at 90%,
the misses mostly logs below the range ([the decision][adr-386]). They first came out at 18 and 50
([ADR-386][adr-386]). On the drag corrected since, most of all [the base's][adr-491], they are 23
and 51 ([report][ranges-report]).

The wind, the air, the center of mass and the altimeter's own scatter stay at the values flown.
Each would widen a range. [The decision][adr-386] gives what is known of each one's size: the
wind's, the air's and the altimeter's parts are small beside the spreads drawn, and no stated
spread was found for the center of mass. The landing spread isn't part of this count.

> **How far to trust it.** One count, over 60 flights that fliers chose to publish, all seen
> during development ([report][ranges-report]). The spreads were stated, and the counts predicted,
> before the first run. The spreads haven't changed since. The flight models have, and the counts
> with them. It checks one set of spreads:
> a design file's. A run on tighter ones, for a rocket weighed and measured, makes a claim this
> count doesn't cover. It checks the apogee only. No landing spread or ellipse has been compared
> with a real flight.

#### The gap between the two codes, by cause

The last row above is over the 60 flights compared with a log. Both codes fly 68: those 60 and
the 8 left out of the errors above, which the split can use because it needs no log. Over the
68, HPR Sim's apogee is 0.60% below OpenRocket's on average (mean absolute 1.42%,
[report][fixture-report]). [The split](decisions-and-roadmap.md#m2-3c12) ([decision][adr-349])
sizes how much of that gap each input carries. HPR Sim flies each flight again with OpenRocket's
own inputs in place of its own, one after another, each added to the ones before:

1. **Thrust:** the thrust OpenRocket flew, against time.
2. **Mass:** OpenRocket's mass and [center of mass](glossary.md#center-of-gravity-cg), against time.
3. **Drag:** OpenRocket's [drag coefficient](glossary.md#drag-coefficient) along its own flight,
   against [Mach number](glossary.md#mach-number), one curve while the motor burns and one after.
4. **Air:** OpenRocket's air, the standard atmosphere through the pad's temperature and pressure,
   in place of the day's profile.

Each swap moves HPR Sim's apogee, and that move is the swap's *part*: the apogee before the swap
less the apogee after it, over OpenRocket's apogee. A positive part means the input as HPR Sim
has it flies higher than OpenRocket's does. So a positive drag part means HPR Sim's drag is the
lower of the two over that flight. *Other* is everything after the third swap, in two pieces.
*The air* is the fourth swap's part. *The rest* is what remains once all four inputs are
OpenRocket's: HPR Sim's apogee on them less OpenRocket's own. Thrust, mass, drag and other sum
to the whole on every flight, and the run that writes the report stops on a flight where they
don't.

In the table, a part *dominates* a flight when its absolute value is the largest of the four.
The last column counts the flights where a part's absolute value is over 1%
([report][fixture-report]). A cell reading n/a is not counted. The rows below the four parts
are pieces of other (the air and the rest) or checks on the parts (the whole, and drag swapped
first), so none of them dominates a flight. Of those rows only the rest counts its flights over
1%, for the reading of the mass swap below.

| [over 68 flights][fixture-report] | mean | median | mean absolute | flights it dominates | flights where it exceeds 1% |
|---|---:|---:|---:|---:|---:|
| [thrust][fixture-report] | +0.00% | +0.00% | 0.00% | 0 | 0 |
| [mass][fixture-report] | +0.10% | +0.00% | 0.11% | 1 | 1 |
| [drag][fixture-report] | −0.60% | −0.64% | 1.37% | 62 | 36 |
| [other][fixture-report] | −0.10% | −0.04% | 0.31% | 5 | 5 |
| [other: the air][fixture-report] | −0.15% | −0.17% | 0.25% | n/a | n/a |
| [other: the rest][fixture-report] | +0.05% | +0.12% | 0.31% | n/a | 3 |
| [the whole][fixture-report] | −0.60% | −0.70% | 1.42% | n/a | n/a |
| [drag, swapped first][fixture-report] | −0.61% | −0.64% | 1.37% | n/a | n/a |

All 68 flights are split. None lacks an input in OpenRocket's record, none is refused by
HPR Sim, and none fails the check on the thrust and mass swaps
([report][fixture-report], [thrust and mass from another program](physics/flight.md#thrust-and-mass-from-another-program)).

What the rows say:

- **Drag is most of the gap.** It is the largest part on 62 of the 68 flights, and its mean
  absolute value, 1.37%, is nearly the whole's 1.42% ([report][fixture-report]). Its sign varies
  from flight to flight. Its mean is −0.60%: on average HPR Sim's drag is the higher. Swapped first
  instead of third, its median and mean absolute value are the drag row's to the report's two
  decimals, and its mean is −0.61%. The report puts the drag swap in only these two places, first and third.
- **Thrust is nil.** Both codes fly the same thrust curve for each motor. Swapping in the
  thrust OpenRocket made of it moves the apogee by 0.00% on average, to the report's two
  decimals ([report][fixture-report]).
- **Mass is small on most flights.** Its median part is 0.00%, and it exceeds 1% on one flight, so
  its mean part, +0.10%, isn't typical of the flights ([report][fixture-report]).
- **The air is small.** With thrust, mass and drag already OpenRocket's, HPR Sim flies 0.15%
  lower on average in the day's profile than in OpenRocket's air (mean absolute 0.25%,
  [report][fixture-report]).
- **The rest holds what no swap replaces.** With all four inputs OpenRocket's, HPR Sim still
  flies 0.05% above OpenRocket on average (mean absolute 0.31%, [report][fixture-report]). What
  stays HPR Sim's through every swap is in it: the [normal force](glossary.md#normal-force), the
  [center of pressure](glossary.md#center-of-pressure-cp), the damping of pitching and yawing
  motion, the inertia, the steps in time, gravity, and what the drag table leaves out. None of those
  is measured apart here.

**The mass swap and stability.** After the mass swap HPR Sim flies OpenRocket's center of mass
against its own center of pressure. Where the two codes put the center of mass apart, that
moves HPR Sim's stability margin. What it does to the apogee is in the mass row, and no later
swap undoes it: the flight on all four swaps keeps it, and the rest is measured from that flight
to OpenRocket's own. So the rest can take back what the mass row holds. On the one flight where
the mass part is over 1%, the rest is over 1% too, with the opposite sign, which fits that
reading and doesn't prove it ([report][fixture-report]). The report counts such a flight by the
two signs and the 1% floor alone, not by how much of the mass part the rest takes back. On that
flight's design the two codes weigh the rocket the same but put its center of mass apart. It has
mass overrides that cover the parts inside, with no center given, and there HPR Sim keeps the
center the parts lay out, where OpenRocket takes the overriding part's own
([a weighed tube](physics/mass.md#a-weighed-tube),
[#1486](https://github.com/nrdptel/fusionspace-eridanus/issues/1486)). No run has shown how much
of the gap that rule makes.

As a worked example on a design anyone can run, take
[`mach-probe`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/history-flights/mach-probe.ork), an invented test
rocket that both codes fly faster than sound in still standard air. HPR Sim's apogee is 1.20%
above OpenRocket's, and the drag part is 1.17%: over that flight HPR Sim's drag is the lower. Thrust and
mass are each under 0.005%, the rest is under 0.05%, and the air's part is zero, since both fly
the same air. On the slower
[`pods-none`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/pod-flights/pods-none.ork)
the whole is −0.70% and the drag part −0.72%: there HPR Sim's drag is the higher. A test holds each
of those ([the
test](https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/gap_split.rs),
`the_public_flights_split`). From a clone, `cargo test -p xtask the_public_flights_split` runs it.
It needs neither OpenRocket nor the private flights: OpenRocket's record of both designs is
committed.

The split has limits. The drag swap is a table in Mach number read from OpenRocket's own
flight, so it leaves out how OpenRocket's drag changes with the
[Reynolds number](glossary.md#reynolds-number) and the angle of attack away from that flight's
path. The air's part is taken with that table in place, so it holds the air's density and speed
of sound, not what the air does to friction. The mass swap keeps HPR Sim's inertia and can
change its stability, as above. And the split doesn't say which part of the drag differs.
One part is sized by itself, [below](#the-tangent-ogive-noses-line): the pressure drag of
tangent-ogive noses above Mach 1. And the drag part is split
[by Mach band](#the-drag-part-by-mach-band).

> **How far to trust it.** The split is code against code. It sizes where the two simulators
> differ, and says nothing about which is nearer a real flight. Over the 60 compared, each
> code's mean absolute miss from the logs (10.9% and 11.3%) is about eight times the mean
> absolute gap between the two (1.4%, [report][fixture-report]). The thrust and mass swaps are
> checked on every flight: flown on its own thrust and mass, sampled at OpenRocket's times, each
> flight must come back to its own apogee within 0.05%. The largest difference was 0.018%
> ([report][fixture-report]). The split's limits are in the paragraph just before this note.

**Early deployments.** On 19 of the 60, a parachute charge fired or the rocket separated before
the highest reading, while it was still climbing ([report][fixture-report]). The readers' notes
put each at under 1.5 s before the peak and a few meters of climb. So the apogee barely moves
([decision][adr-184]). Without them, over 41 flights, HPR Sim is +2.0% (mean absolute 8.6%) and
OpenRocket +2.4% (8.8%). The two sets differ in which rockets they hold more than in what the
early charges cost.

**The recheck.** The catalog flagged 68 of the 83 flights where its reading and this
comparison's differed. Each flag was settled against the flight's log and sources
([decision][adr-238]). Most changed nothing: a simulator's miss, a spin or a recovery fault after
apogee stays in the comparison. Four flights changed, and every flight gained its proposed tier:

- one launch day moved to the event's date;
- one logged apogee dropped 0.23%, to the reading before a drogue charge ([decision][adr-238]);
- one flight left the errors because it tumbled through its climb, which the drawn design, at over
  3 [calibers](glossary.md#caliber) of margin, can't show;
- one left because its posted design is the flier's later, heavier rebuild.

**Nothing in HPR Sim changed at the recheck; the comparison's flights did.** The recheck lowered
HPR Sim's mean error over the compared flights, and the tumbling flight explains more than all of
the fall: its error was the largest in the set by a wide margin, and leaving it out lowered the
mean by 1.28 points. Leaving out the rebuild raised it by 0.19 ([decision][adr-238]). Later,
HPR Sim came to read a fin tab as its file states it, even past the root's ends
([decision][adr-309]), and so flies seven more of the flights ([#357](https://github.com/nrdptel/fusionspace-eridanus/issues/357)), which gives the 60
compared above ([report][fixture-report]).

The catalog proposes 15 flights below tier A ([decision][adr-238]). Over the 49 compared flights it
keeps in tier A ([report][fixture-report]):

| [over 49 flights][fixture-report] | mean | median | mean absolute | flights within 5% | flights within 10% |
|---|---:|---:|---:|---:|---:|
| [HPR Sim][fixture-report] | +5.53% | +5.70% | 10.53% | 10 | 26 |
| [OpenRocket 24.12][fixture-report] | +6.1% | +5.8% | 10.8% | 10 | 26 |

**What is not flown, and why.** Of the 83, HPR Sim flies 68, and each cause of the rest has an open
issue ([report][fixture-report]). OpenRocket flies 79, missing the motor in one
([#362](https://github.com/nrdptel/fusionspace-eridanus/issues/362)). For HPR Sim, most are small
reading problems in its `.ork` importer that OpenRocket accepts:

- a fin outline with a repeated point (3, [#358](https://github.com/nrdptel/fusionspace-eridanus/issues/358));
- rail buttons spaced forward (1, [#359](https://github.com/nrdptel/fusionspace-eridanus/issues/359));
- unread surface finishes (3, [#360](https://github.com/nrdptel/fusionspace-eridanus/issues/360));
- two override flags read as one (1, [#361](https://github.com/nrdptel/fusionspace-eridanus/issues/361));
- a part in an off-axis inner tube (2, [#181](https://github.com/nrdptel/fusionspace-eridanus/issues/181)).

Two fly motors whose curve OpenRocket's database lacks
([#362](https://github.com/nrdptel/fusionspace-eridanus/issues/362)). In three more the collection
itself falls short: two designs don't hold the flown motor
([#363](https://github.com/nrdptel/fusionspace-eridanus/issues/363)) and one flight's day has no
weather file ([#364](https://github.com/nrdptel/fusionspace-eridanus/issues/364)).

> **How far to trust it.** Logged measurements, read by hand from free text and logs and checked for
> form, then rechecked against the collection's catalog, a second reading of the same sources ([the recheck][adr-238]). Of the 83
> flights, 26 have no known launch hour and fly at local noon ([report][fixture-report]). The altimeters aren't calibrated. The
> designs are what their fliers drew, whose masses some fliers measured and some didn't.
>
> Both codes over-predicting alike is common in hobby rocketry, where the real airframe carries rail buttons,
> paint and joints a design leaves out. But this comparison doesn't show which.

The six tier-A flights in other formats wait until HPR Sim reads [RockSim](decisions-and-roadmap.md#m3-4),
[RASAero](decisions-and-roadmap.md#m3-5) and [RocketPy](decisions-and-roadmap.md#m3-6) files.
The climb traces wait for [their logs to be read](decisions-and-roadmap.md#m2-3c2).

**Sources.** The flights are published by university rocketry teams, rocketry courses and
hobbyists on GitHub, team websites and The Rocketry Forum. The weather is ERA5, generated using
Copernicus Climate Change Service information 2026, and contains modified Copernicus Climate
Change Service information 2026. Neither the European Commission nor ECMWF is responsible for any
use made of it. The [report][fixture-report] gives the full attribution and the ERA5 citations.

#### The tangent-ogive nose's line

This part goes back to [the gap between the two codes](#the-gap-between-the-two-codes-by-cause)
and sizes one difference inside its drag part: the pressure drag of a
[tangent ogive](glossary.md#tangent-ogive) nose above Mach 1
([M2.3c13, the nose's line](decisions-and-roadmap.md#m2-3c13), [decision][adr-350]). Pressure
drag is the drag from the air's pressure on the nose, mostly
[wave drag](glossary.md#wave-drag) past Mach 1. It is for anyone comparing the two codes on a
rocket that flies faster than sound. Like the split, it is code against code, and here over 3
flights only. None of the 3 passes Mach 1.3, so the line sizes how the two noses differ between
Mach 1 and 1.3 ([report][fixture-report]). The public probe covers that band too: there
OpenRocket 24.12's nose coefficient is below HPR Sim's at each of the 31 Mach numbers from 1 to
1.3, in steps of 0.01, by 0.064 to 0.163 on the nose's base area
([the probe](physics/aero.md#a-tangent-ogive-past-mach-1-beside-openrocket-2412)).

From Mach 1.3 up, OpenRocket 24.12 gives a tangent-ogive nose almost no pressure drag. HPR Sim
takes its drag from a chart in the US Air Force's design handbook, the [DATCOM](glossary.md#datcom).
On an invented rocket at Mach 1.5 the nose's coefficient is 0.00073 in OpenRocket and 0.108 in HPR
Sim, both on the nose's base area ([the
probe](physics/aero.md#a-tangent-ogive-past-mach-1-beside-openrocket-2412)). Between Mach 1 and 1.3
OpenRocket joins its two ends, and HPR Sim joins Mach 1 to 1.2. HPR Sim's rises to 0.199 at Mach
1.05, and OpenRocket's to a hump of 0.076 at Mach 1.1, falling to 0.00098 at Mach 1.3 ([the
probe](physics/aero.md#a-tangent-ogive-past-mach-1-beside-openrocket-2412)). A maintainer of
OpenRocket confirmed the defect and merged a fix, which no release carried by November 14, 2026
([the probe's section](physics/aero.md#a-tangent-ogive-past-mach-1-beside-openrocket-2412)).

The line is taken inside the drag step. With thrust and mass already OpenRocket's, HPR Sim
flies once more with one thing changed: above Mach 1, the nose's pressure drag is the one
OpenRocket reports for that nose, at each Mach number. Everything else in the drag stays
HPR Sim's. On the probe, whose tube is as wide as the nose's base, at Mach 1.5 that takes
0.130 off the rocket's drag coefficient and puts 0.00073 back
([the probe's table](physics/aero.md#a-tangent-ogive-past-mach-1-beside-openrocket-2412)). The
flight after that is the drag swap as before, on OpenRocket's whole drag.

- *The nose's line* is the apogee before the nose's swap less the apogee after it, over
  OpenRocket's apogee. A negative line means HPR Sim climbs lower on its own nose drag than
  on OpenRocket's.
- *The rest of the drag* is the apogee after the nose's swap less the apogee on OpenRocket's
  whole drag.

The two sum to the flight's drag part, and the run that writes the report stops on a flight
where they don't.

The line's flights are those both codes fly whose own HPR Sim flight passes Mach 1 with a
tangent-ogive nose: 3 of the 68. All 3 are swapped ([report][fixture-report]).

| [over the 3 flights swapped][fixture-report] | mean | median | mean absolute |
|---|---:|---:|---:|
| [the nose's pressure drag above Mach 1][fixture-report] | −1.32% | −0.91% | 1.32% |
| [the rest of the drag][fixture-report] | −2.30% | −2.10% | 2.86% |
| [the drag part][fixture-report] | −3.62% | −4.49% | 3.74% |

What the rows say:

- **The nose's line is small, and negative.** On its own nose drag HPR Sim
  climbs 1.32% lower on average than on OpenRocket's. The mean absolute value is the same to
  two decimals, so the line is negative on every one of the 3, to that rounding
  ([report][fixture-report]).
- **These flights only just pass Mach 1.** Their top Mach numbers, by HPR Sim's own flights,
  average 1.08, and none passes Mach 1.3 ([report][fixture-report]). That is the band from
  Mach 1 to 1.3, where the probe's runs from Mach 1 to 1.3 set the two noses side by side
  ([the probe](physics/aero.md#a-tangent-ogive-past-mach-1-beside-openrocket-2412)). So the line sizes how the two codes' noses
  differ just past Mach 1, not the near-zero drag OpenRocket gives from Mach 1.3 up. It says
  nothing of a faster flight.
- **The rest of the drag is the larger.** Its mean absolute value is 2.86% against the nose's
  1.32%, with a mean of −2.30% and a median of −2.10% ([report][fixture-report]). In the means
  the rest is most of the drag part, −2.30% of −3.62%.

A flight of the line that can't be swapped is counted under a reason. *The column* here is
OpenRocket's pressure drag for the nose against Mach number, as recorded for that design. The
reasons: more than one nose cone; a flight not split; no column in OpenRocket's record; a nose
whose drag the design states, itself or through a stage or parent that covers it; or a flight
that HPR Sim fails with the column in or that leaves the Mach numbers the column covers. Each
counts 0 flights ([report][fixture-report]). A
test holds the rule for the line's flights and each reason on public designs
([the tests](https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/nose_line/tests.rs));
from a clone, `cargo test -p xtask nose_line` runs them without OpenRocket or the private
flights.

The flight this difference was first found on is not in the line. It is in the design
library's report, not this one, and that report holds no record of OpenRocket's thrust and
mass against time, which the line is taken on
([#222, the supersonic drag gap to OpenRocket](https://github.com/nrdptel/fusionspace-eridanus/issues/222)).
The library's report swaps the nose on it instead, on HPR Sim's own thrust and mass. The swap
moves the flight's apogee from −0.53% to +9.45% of OpenRocket's
([a supersonic flight](format/ork.md#a-supersonic-flight-and-a-cause-in-the-drag)).

> **How far to trust it.** The line is code against code, over 3 flights that reach Mach 1.08
> on average ([report][fixture-report]). It sizes what one difference between the two
> simulators does to the apogee there. It doesn't say which nose drag is nearer a real
> tangent ogive: between Mach 1 and 1.24, where these flights are, no measured one has been found
> ([evidence row G40, the nose's pressure drag past Mach 1](evidence.md#g40)). From Mach 1.24, HPR
> Sim's is [held to measured ones](physics/aero.md#a-noses-drag-against-measured-ones).
> The swap is OpenRocket's number for the nose at zero angle of attack, so it leaves out how
> that drag changes with the angle of attack.

#### The drag part by Mach band

This part takes the drag difference between HPR Sim and OpenRocket in
[the gap between the two codes](#the-gap-between-the-two-codes-by-cause) and splits it by the
speed the drag acts at, over the same 68 flights of the private collection
([report][fixture-report];
[M1.14i1, the drag part by Mach band](decisions-and-roadmap.md#m1-14i1), [decision][adr-359]).
It is for anyone asking where the two codes' drag differs, and it set what the project works
on next. By mean absolute value, the largest share is below Mach 0.8. Like the split, the
parts are code against code: they don't say which code is nearer a real flight, and the
flights are private, so no table by flight is shown. A second table sets the bands beside the
logs.

The bands are in [Mach number](glossary.md#mach-number): below 0.8, from 0.8 to 1.2, and above
1.2 ([report][fixture-report]). The report's data names them subsonic, transonic and
supersonic ([as data][fixture-report-json]); the first stops at Mach 0.8, short of the speed
of sound, where the second begins
([transonic and supersonic](glossary.md#transonic-and-supersonic)). A Mach number at an edge
is in the faster band
([the tests](https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/drag_bands/tests.rs),
`a_mach_number_s_band`). With thrust and mass already OpenRocket's, HPR Sim flies three
more times. First OpenRocket's [drag coefficient](glossary.md#drag-coefficient) replaces its
own below Mach 0.8 only. Then it does below Mach 1.2. Then at every Mach number, which is the
split's drag swap. Outside the bands swapped the drag stays HPR Sim's own.

- *A band's part* is the apogee before its swap less the apogee after it, over OpenRocket's
  apogee. A positive part means HPR Sim's drag in that band is the lower of the two over that
  flight.
- A flight *has a part in* a band when that part is not zero: the swap changed the flight. A
  swap that changes no drag the flight reads leaves it the same to the last digit, so its part
  there is exactly zero. The flights with a part are the ones that reach the band, or come
  close enough that one of the solver's time steps reads the drag inside it.
- A band *dominates* a flight when its part's absolute value is the largest of the three. The
  table's last column counts the flights where that absolute value is over 1%
  ([report][fixture-report]).

The three parts sum to the flight's drag part, and the run that writes the report stops on a
flight where they don't. All 68 flights split are split by band ([report][fixture-report]).

| [over 68 flights][fixture-report] | flights with a part in it | mean | median | mean absolute | mean absolute over those flights | flights it dominates | flights where it exceeds 1% |
|---|---:|---:|---:|---:|---:|---:|---:|
| [below Mach 0.8][fixture-report] | 68 | −0.61% | −0.63% | 1.07% | 1.07% | 50 | 30 |
| [Mach 0.8 to 1.2][fixture-report] | 28 | −0.01% | +0.00% | 0.33% | 0.81% | 17 | 6 |
| [above Mach 1.2][fixture-report] | 7 | +0.02% | +0.00% | 0.02% | 0.19% | 1 | 0 |
| [the drag part][fixture-report] | 68 | −0.60% | −0.64% | 1.37% | | | |

The mean, the median and the mean absolute value are over all 68 flights, zeros included, so
the two faster bands' medians are +0.00%: most flights have no part there. The next column is
over the band's own flights only ([report][fixture-report]).

What the rows say:

- **Below Mach 0.8 is the largest band.** Its mean absolute part is 1.07% of the apogee,
  against 0.33% and 0.02%, and it dominates 50 of the 68 flights ([report][fixture-report]).
  Every flight has a part in it.
- **The faster bands are smaller, even where they act.** Over the flights with a part in them,
  the mean absolute part is 0.81% from Mach 0.8 to 1.2 and 0.19% above Mach 1.2. Their swaps
  change only 28 and 7 flights ([report][fixture-report]).
- **Below Mach 0.8 the sign varies from flight to flight.** The mean part is −0.61% against a mean
  absolute part of 1.07% ([report][fixture-report]).
- **Above Mach 1.2 the two drags are close.** Over the 7 flights with a part in that band, the
  mean absolute part is 0.19%, and none of the 7 is over 1% ([report][fixture-report],
  [as data][fixture-report-json]).

Each swap changes the speed the next band is flown at, so a band's part depends on the swaps
before it. To check that, each band is also swapped alone, first: on HPR Sim's own thrust and
mass, with its own drag in the other two bands. Over the collection the two ways give the same
sizes: alone, the three bands' mean absolute parts are 1.07%, 0.33% and 0.02%
([report][fixture-report]).

**Beside the logs.** Four kinds of flight are set beside the logged apogees of the 60 flights
compared: HPR Sim's own, HPR Sim's with one band swapped alone, HPR Sim's on OpenRocket's whole
drag, and OpenRocket's own. Each row is the apogee less the logged one, over the logged one. A
row *moves* a flight when its apogee is not that of HPR Sim's own flight. The last two columns
count the moved flights that come nearer their log than HPR Sim's own flight, and the ones
that go farther ([report][fixture-report]). The first row is HPR Sim's own flight held straight
on the rail, as every HPR Sim flight in this table is, since OpenRocket has no tip-off phase.
So its mean is +6.21% where HPR Sim's default flight's is +6.22%. The last row
is OpenRocket's own flight. The four between fly HPR Sim's own thrust and mass, and none of
them is a model HPR Sim could fly: the coefficient is read, by Mach number, along OpenRocket's
own flight of the same design.

| [HPR Sim's drag, over 60 flights][fixture-report] | flights moved | mean | median | mean absolute | flights nearer their log | flights farther from it |
|---|---:|---:|---:|---:|---:|---:|
| [its own, held straight on the rail][fixture-report] | | +6.21% | +6.10% | 10.90% | | |
| [OpenRocket's below Mach 0.8, its own above][fixture-report] | 60 | +6.81% | +6.67% | 11.27% | 26 | 34 |
| [OpenRocket's from Mach 0.8 to 1.2, its own elsewhere][fixture-report] | 25 | +6.15% | +6.38% | 10.84% | 14 | 11 |
| [OpenRocket's above Mach 1.2, its own below][fixture-report] | 7 | +6.19% | +6.10% | 10.91% | 5 | 2 |
| [OpenRocket's at every Mach number][fixture-report] | 60 | +6.73% | +6.31% | 11.22% | 24 | 36 |
| [OpenRocket's own flight, for comparison][fixture-report] | 60 | +6.72% | +6.08% | 11.26% | 26 | 34 |

- **On OpenRocket's whole drag, HPR Sim's mean absolute error is near OpenRocket's:**
  11.22% against 11.26%. Its own drag does better, 10.90% ([report][fixture-report]).
- **The band below Mach 0.8 moves the score the most, and for the worse.** Its swap alone takes
  HPR Sim's mean absolute error from 10.90% to 11.27%. The band from Mach 0.8 to 1.2 takes it
  to 10.84%, and the one above Mach 1.2 to 10.91%. Part of that is reach: the first swap moves
  all 60 flights, the others 25 and 7 ([report][fixture-report]).
- **Most flights go farther.** With OpenRocket's drag below Mach 0.8, 26 flights come nearer
  their log and 34 go farther ([report][fixture-report]).

As a worked example on designs anyone can run, take the two public test rockets of
[the split](#the-gap-between-the-two-codes-by-cause).
[`pods-none`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/pod-flights/pods-none.ork)
stays below Mach 0.8, so its drag part of −0.72% is all in the slowest band, and its parts in the
other two are exactly zero.
[`mach-probe`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/history-flights/mach-probe.ork)
passes Mach 1.2. Its three parts are −0.26%, +0.70% and +0.72%. Unrounded, they sum to its drag part
of 1.17%. So a drag part can hide parts of both signs. Nearly all of this one came with
[M1.14d](decisions-and-roadmap.md#m1-14d), which takes a cone's drag past Mach 1.2 from exact theory.
That reads lower than OpenRocket's rule. The one
[measured cone](physics/aero.md#a-noses-drag-against-measured-ones) lies between the two near Mach 1.9:
HPR Sim reads 4.9% low and that rule 4.0% high. Drag that reads low puts the apogee high. A test holds each of
those ([the tests](https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/drag_bands/tests.rs),
`the_public_flights_split_by_band`). From a clone, `cargo test -p xtask drag_bands` runs it,
with neither OpenRocket nor the private flights.

**What it decided.** The band below Mach 0.8 was worked on next:
[M1.14i, drag below Mach 0.8](decisions-and-roadmap.md#m1-14i)
([the decision that orders the work][adr-359]). Over these flights it has the largest mean
absolute part, 1.07% against 0.33% and 0.02%, and it dominates the most of them
([report][fixture-report]). The faster bands act on only 28 and 7 flights; they keep the steps
they had. The steps
[the accuracy work](decisions-and-roadmap.md#m1-14) takes by Mach band began at Mach 0.8, so
this band needed one of its own. That step first splits the band's part into friction, pressure
and [base drag](glossary.md#base-drag). It then looks for a measurement of the largest of the
three, from a wind tunnel or a flight, to check HPR Sim's model against; if it finds none to
add, the step ends there with the gap written down. It does not make HPR Sim's drag
OpenRocket's.

> **How far to trust it.** The parts are code against code, over the split's 68 flights and
> with its limits. At a band's edge the coefficient steps from one code's to the other's:
> that is part of what is measured, not a model. The rows beside the logs don't show that
> OpenRocket's drag is the truer one in any band. Both codes climb above the logs on average,
> so more drag from any cause moves the mean toward them, and a wrong mass or thrust would
> read the same way. No size is given unless it is over at least three flights, since the
> flights are private ([report][fixture-report]).

#### The slowest band, by term

This part takes [the band below Mach 0.8](#the-drag-part-by-mach-band) and splits its share of
the drag difference by the term of the drag it comes from: friction, pressure and
[base drag](glossary.md#base-drag), over the same 68 flights
([report][fixture-report]; [M1.14i2, the part below Mach 0.8 by term](decisions-and-roadmap.md#m1-14i2),
[decision][adr-359]). It is for anyone asking which of HPR Sim's drag models to check first.
By mean absolute value the largest term is the base drag, only just ahead of the pressure
term. By the mean, pressure is much the largest, and the base, of the other sign, cancels part
of it. Like the bands, the parts are code against code. A measured reference of that term is then the check
([below](#the-base-under-power-against-a-measured-flight)).

**The terms, set against each other.** OpenRocket's flight data splits its
[drag coefficient](glossary.md#drag-coefficient) into friction, pressure and base. The two
codes don't file every part of the drag under the same name, so a small probe flies one public
design four more times in OpenRocket, each time with one thing added, and records which of
OpenRocket's terms moves ([record][drag-terms-record], written by
[`drag_terms.py`][drag-terms-script]):

- A [launch lug or rail buttons](glossary.md#rail-button-launch-lug-and-guide) raise OpenRocket's
  pressure term by 0.012 to 0.018 and leave its base alone. HPR Sim files them as parasitic
  drag, so its pressure term here is its pressure plus its parasitic drag.
- A drag coefficient stated for a part shows up in none of OpenRocket's three terms: the
  coefficient less the three is the stated value, 0.3 on the body tube and three times 0.3 on a
  three-fin set ([the probe][drag-terms-script]). So the fourth term, *the rest*, is a stated
  coefficient in both codes.

Each code's four terms sum to its whole coefficient, under power and coasting, and a test holds
both sums and the probe's record
([the tests](https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/drag_terms/tests.rs),
`each_codes_four_terms_sum_to_its_whole`,
`openrocket_books_lugs_and_buttons_as_pressure_and_stated_drag_in_the_rest`).

**The split.** With thrust and mass already OpenRocket's, HPR Sim flies four more times.
OpenRocket's friction replaces its own below Mach 0.8, then its pressure too, then its base,
then its rest. Above Mach 0.8 the drag stays HPR Sim's own. A term's part is the apogee before
its swap less the apogee after it, over OpenRocket's apogee. A positive part means HPR Sim's
term is the lower of the two over that flight. The last of the four flights is the band's own
flight below Mach 0.8, to the last digit, so the four parts sum to the band's part, and the
run that writes the report stops on a flight where they don't. All 68 flights split by band
are split by term ([report][fixture-report]).

| [over 68 flights][fixture-report] | flights with a part in it | mean | median | mean absolute | flights it dominates | flights where it exceeds 1% |
|---|---:|---:|---:|---:|---:|---:|
| [friction][fixture-report] | 68 | −0.17% | −0.16% | 0.17% | 4 | 0 |
| [pressure, launch lugs and rail buttons among it][fixture-report] | 68 | −0.62% | −0.10% | 0.65% | 22 | 12 |
| [base][fixture-report] | 68 | +0.18% | +0.21% | 0.69% | 42 | 18 |
| [the rest: stated drag coefficients][fixture-report] | 0 | +0.00% | +0.00% | 0.00% | 0 | 0 |
| [the part below Mach 0.8][fixture-report] | 68 | −0.61% | −0.63% | 1.07% | | |

A term dominates a flight when its part is the largest of the four in absolute value, and the
last column counts the flights where its part is over 1% of the apogee
([report][fixture-report]).

What the rows say:

- **The base is the largest term by mean absolute value.** Its mean absolute part is 0.69% of
  the apogee, against 0.65% for pressure and 0.17% for friction, and it dominates 42 of the 68
  flights ([report][fixture-report]). On average it is positive: HPR Sim's base drag is the
  lower of the two.
- **The two codes' base drags differ in their coefficient.** On a flat base at Mach 0.3, on the public test
  rocket, HPR Sim gives 0.152 and OpenRocket 0.132, and a test pins both
  ([the tests](https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/drag_terms/tests.rs),
  `both_codes_terms_are_pinned_at_mach_0_3_and_0_6`). Faster than about half the speed of sound HPR
  Sim's is the lower. Both keep the whole base while a motor burns, HPR Sim since
  [ADR-491](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0491-the-flat-base-held-to-its-measurements.md).
  Behind a boattail below Mach 0.8, HPR Sim keeps $d_B/d_1$ of the flat-base value and OpenRocket
  all of it, since
  [ADR-362](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0362-base-drag-behind-a-boattail-below-mach-0-8-held-to-the-hermes-a-3a.md)
  ([below](#the-base-under-power-against-a-measured-flight)). Swapped alone, the base moves HPR
  Sim's apogee by a mean absolute 0.67%; swapped only while a motor burns, by 0.19%
  ([report][fixture-report]).
- **Pressure and the base partly cancel.** The pressure term is negative on average, HPR Sim's
  the higher. Its mean, −0.62%, is far from its median, −0.10%, and it is over 1% on 12
  flights. The base, positive on average, takes back part of it: the band's mean part is
  −0.61% ([report][fixture-report]).
- **Friction is small.** Its part dominates 4 of the 68 flights and is over 1% on none
  ([report][fixture-report]). On the
  public test rocket HPR Sim's friction drag coefficient is the higher: 0.307 against OpenRocket's 0.303 at
  Mach 0.3
  ([the tests](https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/drag_terms/tests.rs),
  `both_codes_terms_are_pinned_at_mach_0_3_and_0_6`).
- **No flight states a drag coefficient** in either code, so the rest is zero on every flight.

**Beside the logs.** As with the bands, each term is also swapped alone, on HPR Sim's own
thrust and mass, and set beside the logged apogees of the 60 flights compared. The columns are
the bands' ([report][fixture-report]).

| [HPR Sim's drag, over 60 flights][fixture-report] | flights moved | mean | median | mean absolute | flights nearer their log | flights farther from it |
|---|---:|---:|---:|---:|---:|---:|
| [its own, held straight on the rail][fixture-report] | | +6.21% | +6.10% | 10.90% | | |
| [OpenRocket's friction below Mach 0.8][fixture-report] | 60 | +6.38% | +6.22% | 10.97% | 15 | 45 |
| [OpenRocket's pressure below Mach 0.8][fixture-report] | 60 | +6.81% | +6.40% | 11.00% | 27 | 33 |
| [OpenRocket's base below Mach 0.8][fixture-report] | 60 | +6.04% | +5.59% | 11.08% | 23 | 37 |
| [OpenRocket's rest below Mach 0.8][fixture-report] | 0 | +6.21% | +6.10% | 10.90% | 0 | 0 |
| [OpenRocket's whole drag below Mach 0.8][fixture-report] | 60 | +6.81% | +6.67% | 11.27% | 26 | 34 |

Each of OpenRocket's terms alone raises HPR Sim's mean absolute error from 10.90%: friction
to 10.97%, pressure to 11.00% and base to 11.08%. The base is the only one of the three that lowers
the mean error, and only slightly, yet 37 of the 60 flights go farther from their
log with it ([report][fixture-report]). None of this shows which code's term is the truer one:
both codes climb above the logs on average, so more drag from any cause moves the mean toward
them.

As a worked example anyone can run, take
[`pods-none`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/pod-flights/pods-none.ork),
which stays below Mach 0.8 and burns there. Its band's part of −0.72% splits into −0.37%
friction, +0.05% pressure, −0.39% base and 0% rest, which sum to it before they are rounded. The base's
part has two sides. Under thrust alone, OpenRocket's base would take 0.425% off HPR Sim's apogee: most of the
boost's drag is above Mach 0.53, where HPR Sim's base drags less. Most of the coast is slower than
that, where it drags more, and that outweighs the boost ([the
tests](https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/drag_terms/tests.rs),
`the_public_flights_split_by_term`; from a clone, `cargo test -p xtask drag_terms`).

#### The base under power, against a measured flight

This part sets HPR Sim's [base drag](glossary.md#base-drag) below Mach 0.8, coasting and with
the motor burning, beside a measured flight (the rows are in the
[fixture report][fixture-report]). It is for anyone weighing the term above against something
other than another code. It stops at Mach 0.8 because that is the band the term split covers.

> **How far to trust it.** A measurement, from one vehicle's flight, with a long
> [boattail](glossary.md#boattail) and a motor unlike a hobby motor. It tests the rules on that
> vehicle; it doesn't say which one fits a hobby rocket.

**The reference.** A 1955 NACA report gives free flights of rocket-propelled models of the
Hermes A-3A from Wallops Island, with the sustainer motor burning and then coasting, and the
pressure on the base measured during both ([Jackson 1955, NACA RM SL55F15](https://ntrs.nasa.gov/citations/20010057623),
a US government work in the public domain). Its figure 20 gives the base drag coefficient on
the model's largest cross-section, from Mach 0.6 to 1.8, with the motor burning and (from
about Mach 0.65) coasting. The report believes the error of these faired curves to be less than
±0.005 (printed p. 10). The curves are read off the figure by pixels to ±0.001 more
([the reading script](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/naca/hermes_base_drag.py),
[the readings and the model's sizes](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/hermes-a3a-base-drag.json)).
At Mach 0.7 the report's own base pressures, in its figure 22, read by eye
([a research note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/power-on-base-drag.md)), give base drag 0.0042 above figure 20 under power and 0.0057 above
it coasting, about the stated error. The figures don't settle which is right
([the readings' notes](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/hermes-a3a-base-drag.json)).

The model is 8 in across, with a 4.5° cone narrowing to a 4.8 in base. Its motor, a nominal
5 in case, sits forward in the body, and a blast tube carries the jet to a 3.0 in nozzle exit at
the base. The jet leaves below the outside air's pressure, past fixed vanes in it
([the model's sizes](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/hermes-a3a-base-drag.json)).

**HPR Sim's rule and OpenRocket's.** Below Mach 0.8, HPR Sim's base drag coefficient on the
base is $0.15\,(1 - M^2)^{-1/8}$ ([The flat base](physics/aero.md#the-flat-base)), the same coasting
and with the motor burning, on the whole base. Behind a boattail it keeps $d_B/d_1$ of that, the
base's diameter over the boattail's fore diameter (the largest, where the boattail starts at it): a
conical afterbody's base drag scales with that ratio cubed on the largest cross-section where the
rule on the base's area scales with its square (Stoney, NASA TR R-100, 1961, p. 11, from tunnel
data;
[ADR-362](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0362-base-drag-behind-a-boattail-below-mach-0-8-held-to-the-hermes-a-3a.md),
which this reference decided). OpenRocket 24.12 keeps the whole base under power too, on
$0.12 + 0.13\,M^2$ with no relief behind a boattail.

As a worked example at Mach 0.7: $1 - M^2 = 0.51$ and $0.15 \times 0.51^{-1/8} = 0.1632$
on the base. The base is $(4.8/8)^2 = 0.36$ of the largest cross-section, and behind the cone
it keeps $4.8/8 = 0.6$ of the rule, so HPR Sim gives $0.1632 \times 0.36 \times 0.6 =
0.0352$. The flight measured 0.0105 coasting and 0.0244 under power ([fixture report][fixture-report]).

The table's last column is the ring of base around the nozzle exit, $(4.8^2 - 3.0^2)/8^2 = 0.219$ of the
largest cross-section, the area the report measured on. HPR Sim doesn't fly it.

| Mach | measured base drag coefficient, power off | measured base drag coefficient, under power | HPR Sim's base drag coefficient, power off and under power | the same rule's base drag coefficient, on the ring around the nozzle exit |
|---:|---:|---:|---:|---:|
| [0.65][fixture-report] | 0.0127 | 0.0270 | 0.0347 | 0.0211 |
| [0.70][fixture-report] | 0.0105 | 0.0244 | 0.0352 | 0.0215 |
| [0.75][fixture-report] | 0.0096 | 0.0221 | 0.0359 | 0.0219 |
| [0.79][fixture-report] | 0.0086 | 0.0204 | 0.0366 | 0.0223 |

([fixture](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/base-drag-under-power.json),
written by `cargo xtask aero`; the same rows are in the [fixture report][fixture-report])

What the rows say. Which way each rule errs, past the stated error and the reading, is held by a
test
([the tests](https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/aero_base_power/tests.rs),
`the_base_rule_reads_high_coasting_and_under_power`, with mutation probes in
[ADR-362](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0362-base-drag-behind-a-boattail-below-mach-0-8-held-to-the-hermes-a-3a.md)):

- **Under power, HPR Sim reads high**, by 0.008 to 0.016: 1.2 to 1.8 times the measured. Too much drag gives too
  low an apogee, the side that flatters a flight near a waiver's ceiling
  ([which error flatters](drag-through-mach-1.md#which-error-flatters);
  [fixture report][fixture-report]). The ring around the nozzle exit alone would come within 0.006,
  inside the stated error and the reading together. OpenRocket 24.12's rule, with no relief, reads higher still at all four speeds.
- **Before
  [ADR-491](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0491-the-flat-base-held-to-its-measurements.md)
  it read low by the whole measured base drag coefficient,** 0.0204 to 0.0270. HPR Sim took the
  motor case's area off the base, and this case is wider than the base. One boattailed base is too
  little to choose the ring on: on flat bases around jets the whole base is the nearer below Mach 1
  ([The flat base](physics/aero.md#the-flat-base)).
- **Coasting, HPR Sim reads high,** by 0.022 to 0.028: its value is 2.7 to 4.3 times the
  measured. Before
  [ADR-362](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0362-base-drag-behind-a-boattail-below-mach-0-8-held-to-the-hermes-a-3a.md)
  it read high by 0.050 to 0.064, 5.0 to 8.4 times. Hoerner's rule, which also lowers the base for a
  thicker boundary layer, reads high by 0.012 to 0.016 ([fixture report][fixture-report]; [the rules
  side by
  side](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/subsonic-boattail-base-drag.md)).
- **The jet raised the measured base drag**, to 2.1 to 2.4 times its coasting value, as the
  report says in its own words: "more than twice". HPR Sim's rule keeps it. So under power it comes
  closer for the wrong reason: it already reads high coasting. Kept on the measured coasting value instead,
  the whole base would read low, by 0.0118 to 0.0143 ([fixture report][fixture-report]).

What it leaves out: one vehicle and one motor, whose jet left through a blast tube, past fixed
vanes, below the outside air's pressure. How far the result carries to another motor and base
is not measured. The base model was changed on this reference for a boattailed base, power off
([M1.14i3](decisions-and-roadmap.md#m1-14i3), [ADR-362](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0362-base-drag-behind-a-boattail-below-mach-0-8-held-to-the-hermes-a-3a.md)), and what that moved is
above ([the slowest band, by term](#the-slowest-band-by-term)). Nothing
here covers the jet ([evidence row G14](evidence.md#g14)), and no hobby rocket's base behind a
boattail has been measured ([evidence row G41](evidence.md#g41)).

## Known gaps

These are the largest known differences and missing pieces. Each model page's *In short* lists the
rest.

- **HPR Sim's own drag in a whole flight.** Its heights differ from RocketPy's by −11.371% to
  +9.381%, where its drag differs from the examples' ([report][report]). Against the seven real
  flights compared first, four of the five apogees more than 5% from their logs are consistent with
  HPR Sim's drag ([real flights](#real-flights), [real-flight report][real-report]).
- **All five public flights predicted first miss by more than 5%,** and no explanation
  is claimed for them. The five miss by −29.68% to +5.17%, four of them low
  ([predicted before compared](#predicted-before-compared), [real-flight report][real-report]).
- **Drag faster than sound reads high** against NASA's wind tunnel. With the
  fins on, it's +12.6% to +31.2% from Mach 1.5 to 4.63. The tunnel's fins are thin double wedges, which
  HPR Sim flies as airfoils. Drawn square or rounded they would take a blunt leading edge's formula, and
  nothing models a sharp fin's own wave drag. Niskanen's cone, which ogives share to Mach 1,
  reads 45% to 105% above a measured cone from Mach 0.8 to 1.0
  ([Aerodynamics](physics/aero.md#drag-against-the-arcas-robin-wind-tunnel)).
- **A steep boattail's drag reads high** in a thick boundary layer. Boattails of 16° read +26.4% to
  +54.1% from Mach 1.0 to 1.28. The Arcas Robin's 15° boattail puts its forebody, fins off,
  +13.5% to +24.1% high from Mach 1.5. From Mach 1.0 to 1.2 it's +20.3% to +50.8%. No cited
  correction exists in the sources used (issue [#72](https://github.com/nrdptel/fusionspace-eridanus/issues/72);
  [Aerodynamics](physics/aero.md#boattails-faster-than-sound)).
- **Drag reads low against RASAero II's Calisto from Mach 1.05**, by more than 10% there and from Mach 1.6.
  At Mach 2 it's −14.9%. Those are with the fins and finish the Mach 0.3 check declares. Part of
  it is HPR Sim's body, which reads 5% to 10% low from Mach 1.2 against MIL-HDBK-762's worked
  example as well
  ([Aerodynamics](physics/aero.md#drag-against-rasaero-ii-through-mach-2)).
- **Drag and pitch damping read low on the Basic Finner faster than sound.** Against its free
  flights from Mach 1.83 to 3.15, with its wedge fins' drag modeled from published figures, HPR
  Sim's drag reads 18.3% to 22.8% low and its pitch damping 24.7% to 39.6% low; at Mach 1.077 the
  damping reads 25.4% high, the side that flatters. The drag's cause is not found ([#1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513)). A square
  fin's trailing edge may also take too little drag faster than sound
  ([#1514](https://github.com/nrdptel/fusionspace-eridanus/issues/1514);
  [Aerodynamics](physics/aero.md#the-basic-finners-drag-and-pitch-damping-against-drevs-range)).
- **Roll: the forcing high near Mach 1.5, the damping high, nothing committed below Mach 1.5.**
  The roll forcing from canted fins reads +47.8% at Mach 1.5
  and +14.3% to +17.8% at 1.8 against NASA's wind tunnel. There, linear theory's load climbs toward
  Mach 1 faster than the fins' does. The roll damping reads 11.7% to 27.5% high against the Basic
  Finner's in NOL's wind tunnel, Mach 1.53 to 2.76, and against DREV's free-flight range 8.8% high
  on average in the core band and 5.0% in the extended band. No committed comparison checks either below Mach 1.5, where uncommitted
  measured sets put the damping 24.5% to 200% high
  ([Aerodynamics](physics/aero.md#roll-forcing-and-damping)).
- **A flared rocket's supersonic normal force rests on one measured flare.** A conical flare now
  flies the shock-expansion method ([the change](decisions-and-roadmap.md#m1-8e17)). On a test
  rocket with a 10° flare, its [center of pressure](glossary.md#center-of-pressure-cp) moves 0.089 to
  0.238 [calibers](glossary.md#caliber) forward of the old model's ([evidence row G28](evidence.md#g28)).
  The move grows with Mach number. The one measurement beside it is NASA TN
  D-4865's model 2, an 18.5° flare on a 2.75° cone. It isn't that rocket
  ([Aerodynamics](physics/aero.md#what-a-marched-flare-is-worth)). No other flare angle has been
  checked. The reading a flare steeper than its corner's limit gets has been checked against
  nothing at all. A flare shallow enough to *reduce* its own element (a few thousandths of a degree
  on that rocket) takes the older generalized method instead. No measurement checks that
  either. It leaves a step where the corner's pressure crosses its tangent cone's
  ([Aerodynamics](physics/aero.md#a-near-flat-flare)). On a body with a short shoulder that crossing
  isn't near-flat at all (its turn is 1.4° and 0.7° on the two such bodies there). On those two bodies the step
  is as much as +4.34% of the body's normal force and 0.251 calibers, each the larger of the
  two. Its exact size for any conical flare is on that page.
- **Some shapes carry a share nothing measures faster than sound.** Past Mach 1.2 a step in a body's
  radius ([#87](https://github.com/nrdptel/fusionspace-eridanus/issues/87)) and a lip out of its
  boattail's wake ([#120](https://github.com/nrdptel/fusionspace-eridanus/issues/120)) are read by
  rule. So is a flare that isn't conical, or has a part that lifts behind it
  ([#2127](https://github.com/nrdptel/fusionspace-eridanus/issues/2127)). The sizes
  here are for a 54 mm (2.1 in) test rocket at Mach 3. A step's reading may put the center of pressure up
  to 0.09 calibers too far aft for each millimeter of radius. A lip's may put it up to 0.11 too far aft
  for each millimeter it rises. That is for a lip no longer than 300 mm (12 in). With fins half the size
  they are 0.35 and 0.32. The rest of the body keeps the measured method
  ([a step](physics/aero.md#a-step-in-radius), [a lip](physics/aero.md#a-lip-in-a-boattails-wake)).
  A body led by a transition in place of a nose still takes [slender-body theory](glossary.md#slender-body-theory) whole
  ([#2169](https://github.com/nrdptel/fusionspace-eridanus/issues/2169)). On a test rocket with fins that reads more stable, by up to 0.78 calibers.
- **A steep pointed nose reads more stable than it is on most measured runs.** Past Mach 1.2 a tip too
  steep for the method's start is read as the steepest cone that isn't
  ([#121](https://github.com/nrdptel/fusionspace-eridanus/issues/121)). On four cone-cylinders with tips
  of 33° and 40°, the body's push toward unstable reads 22% low to 7% high at no angle of attack.
  Fitted over the tunnel's angles, body lift included, it reads 18% low to 16% high. Each was run at Mach 1.46
  and 1.96 ([cone-cylinder fixture][cone-cylinder-fixture],
  [Aerodynamics](physics/aero.md#a-steep-pointed-tip)).
- **The normal force near and far past Mach 1.** Against NASA's wind tunnel, between Mach 0.8
  and 1.2 HPR Sim's slope runs up to +29.7% high. Its center of pressure sits up to about 2.41
  [calibers](glossary.md#caliber) aft of the tunnel's, on the longer model at Mach 1. So the margin can
  read high there, the side that flatters
  ([#1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198) warns). From Mach 1.5 up its
  slope holds to within 9.2% ([fixture][nf-fixture],
  [Aerodynamics](physics/aero.md#normal-force-through-mach-1)). Its center of pressure holds to 0.53
  calibers, missing the half-caliber target on the long model ([Aerodynamics: body
  lift](physics/aero.md#body-lift)). On another body, the Basic Finner, free flights from Mach 1.08
  to 3.15 show HPR Sim's slope 9.3% to 24.9% low and its center of pressure 0.03 to 0.34 calibers
  forward ([Aerodynamics](physics/aero.md#the-basic-finners-normal-force-against-drevs-range)).
- **Tube fins' center of pressure has one weak measurement, and OpenRocket's differs.** HPR Sim's is 0.42 to
  3.0 calibers forward of OpenRocket 24.12's on 14 probe designs up to Mach 0.5. On OpenRocket's
  *Tube fin rocket* it's 1.07, and HPR Sim gives the margin as 0.79 calibers to OpenRocket's 1.87.
  The one measurement found, Avecilla's 1997 blower-jet test of four small models, can't tell
  the codes apart. Over three models, HPR Sim misses the shift from flat fins to tubes by 7.1 mm
  (0.28 in) RMS. OpenRocket misses it by 7.4 mm (0.29 in). The models were rebuilt by hand, with some
  geometry assumed
  ([the note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/tube-fin-nar-reports.md#1-avecilla-stability-of-tube-fins-naram-39-1997-a-measured-cp)). HPR Sim leaves out the body's
  interference, which slender-body theory predicts
  ([#234](https://github.com/nrdptel/fusionspace-eridanus/issues/234)). Its tube-fin drag
  probably reads low ([#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228); [tube
  fins](physics/aero.md#tube-fins-against-openrocket)). Check a tube-fin design in both programs and
  treat the smaller margin as the more cautious estimate, not a bound.
- **Drag against the RASAero curves** at Mach 0.3 is within 10% in five of seven cases, with the
  fins and finish guessed, as the curves don't record them. The other two are Valetudo's, −45.1% and −44.9%,
  against a table 1.44 times the OpenRocket export's ([Aerodynamics](physics/aero.md#verification)).
- **Six fins.** The [normal-force slope](glossary.md#normal-force-slope) of Barrowman's six-fin
  Recruiter is +2.87% above his printed value, mostly from HPR Sim's different six-fin rule
  ([Aerodynamics](physics/aero.md#verification)).
- **Tumbling** is −10 to +19% off its source's own drop tests. It's used far outside the fit
  behind it. That fit comes from small models falling at 5.0 to 6.6 m/s (16 to 22 ft/s). If Valetudo came down
  tumbling, with nothing deployed, HPR Sim would bring it down at 36.4 m/s (119 ft/s). The default streamer model
  reads +58% fast on a pleated streamer ([Recovery](physics/recovery.md)).
- **Opening loads,** the force on the rocket as a canopy opens, are no safe bound either way. With
  a [filling time](glossary.md#inflation-and-filling-time), HPR Sim leaves out the brief rise of
  drag above its steady value while the canopy fills. Opening at once, it ignores how a light rocket
  slows while the canopy fills. The deployment speed can itself read high or low. A
  [separated](glossary.md#separation) body falls with no drag until its device opens,
  but for a dropped booster or middle stage, which tumbles
  ([Recovery](physics/recovery.md#inflation)).
- **No added mass under a canopy.** It's the likely cause of the 2.86% drift difference above
  ([Recovery](physics/recovery.md#against-rocketpy)). It also causes NDRT's +83.059% and
  Prometheus 2022's +19.062% peaks as their mains open in the whole flight ([report][report],
  [case file][ndrt-flight-case]).
- **Body lift in wind.** A slow rocket leaves the rail at a steep angle to a crosswind. There
  HPR Sim's body lift, which RocketPy leaves out, is the largest reason its drift differs. How much body lift a rocket
  body makes is itself uncertain. HPR Sim takes it from Jorgensen's crossflow term
  ([Aerodynamics](physics/aero.md#bodies-of-revolution)), whose factor is about 0.9 for these
  rockets at low speed. Flown in RocketPy with HPR Sim's rail release and fins, that puts Juno III's
  apogee drift at 328.1 m (1,076 ft) from the pad. HPR Sim's own is 331.5 m (1,088 ft, [case
  file][juno-case]). The same runs set Galejs's constant $K$, which HPR Sim used before, across its
  source's range. It gives 321.1 m (1,053 ft) at 1.0, 313.3 m (1,028 ft) at 1.1 and 281.2 m (923 ft)
  at 1.5. With no body lift at all, the drift would be 397.1 m (1,303 ft)
  ([Aerodynamics](physics/aero.md#limits-and-verification)). Only real flights can say which is
  right. The [real flights](#real-flights) so far compare heights, not drift.
- **Airfoil fins.** HPR Sim's fins use the flat-plate lift slope. It can't model an airfoil lift
  curve such as the one Juno III's example gives its fins, which makes RocketPy's fin slope 7.6%
  steeper ([decision][adr-026]).
- **Turbulence** is an aircraft model, unvalidated for rockets, and no flight uses it yet
  ([Turbulence](physics/turbulence.md)) ([evidence row G12](evidence.md#g12)).
- **Wall and fin mass** may follow different conventions from OpenRocket's, which its documentation
  doesn't state. Six are measured so far ([Mass properties](physics/mass.md#checked-against-openrocket)).
  OpenRocket's nose cone walls are measured across each station, HPR Sim's square to the surface:
  the same on a cone, HPR Sim's up to 0.48% heavier on three blunt noses
  ([Shapes](physics/shapes.md)).

[ndrt-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/descent-ndrt-2020-nose-to-tail.toml
[plan]: VALIDATION.md#principles
[census]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md
[real-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md
[asymmetries-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/asymmetries.md
[real-uncertainty]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md#how-much-of-each-error-the-integrator-could-be
[adr-373]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0373-m1-14b7-in-three-the-numerical-part-first.md
[real-data-part]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md#how-much-of-each-error-the-log-could-be
[real-conversion]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md#the-barometers-conversion-in-both-readings
[adr-375]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0375-m1-14b17-the-logs-part-of-a-real-flights-validation-uncertainty.md
[adr-376]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0376-m1-14b18-the-inputs-part-and-the-band.md
[real-input-part]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md#how-much-of-each-error-the-inputs-could-be
[real-band]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md#the-band-each-error-against-its-validation-uncertainty
[check-cases]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/check-cases.md
[fixture-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md
[ranges-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/apogee-ranges.md
[fixture-report-json]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.json
[drag-terms-record]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/openrocket-drag-terms.json
[drag-terms-script]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/drag_terms.py
[steps]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md#steps-one-by-one
[scoreboard]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[adr-289]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0289-the-2026-10-24-review-the-rocketpy-speed-and-apogee-gates-tightened.md
[adr-294]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0294-the-2026-10-26-review-the-rocketpy-times-burnout-heights-and-traces-tightened.md
[adr-310]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0310-the-2026-10-31-review-the-rocketpy-rail-exit-and-landing-speeds-tightened.md
[adr-319]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0319-the-2026-11-04-review-the-rocketpy-descents-tightened.md
[adr-318]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0318-the-2026-11-02-review-the-cause-free-apogees-tightened.md
[adr-293]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0293-cavours-log-read-to-its-apogee-event.md
[adr-184]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0184-logged-apogees-of-the-private-collection.md
[adr-349]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0349-m2-3c6-in-four-the-public-nose-probe-first.md
[adr-386]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0386-m2-8-in-two-the-ranges-coverage-measured-first.md
[adr-350]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0350-m2-3c13-the-nose-s-line-and-why-222-s-flight-is-not-in-it.md
[adr-359]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0359-drag-below-mach-0-8-next-the-drag-part-of-the-gap-to-openrocket-by-mach-band.md
[adr-238]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0238-the-corpus-rechecked-against-the-catalog.md
[adr-490]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md
[adr-491]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0491-the-flat-base-held-to-its-measurements.md
[adr-494]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0494-fins-at-large-angles.md
[adr-309]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0309-a-fin-tab-weighed-as-stated.md
[adr-102]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0102-tube-fins-centre-of-pressure-measured-against.md
[adr-082]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0082-real-flights-read-from-refs-compared-over-the.md
[adr-334]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0334-m2-3d1-in-three-the-euroc-2022-predictions-first.md
[adr-337]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0337-the-macie-xl-predictions-each-flight-s-stored-simulation-flown-as-saved.md
[adr-342]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0342-the-errors-before-the-remaining-openrocket-parity-probes.md
[predictions]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/public-predictions.md
[euroc-weather]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/weather/euroc-2022-conversion.json
[adr-083]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0083-m2-3c-blocked-no-private-design-is-the-rocket-of.md
[report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/latest.md
[rocket-notes]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/rocketpy-rocket-mass.md
[valetudo-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/descent-valetudo.toml
[adr-021]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0021-whole-flights-against-rocketpy-what-is-compared.md
[adr-023]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0023-predicted-mode-each-codes-own-drag-reported.md
[bella-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/flight-bella-lui.toml
[calisto-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/flight-calisto-tests-motor-at-minus-1.373.toml
[issue-50]: https://github.com/nrdptel/fusionspace-eridanus/issues/50
[bella-predicted-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/predicted-bella-lui.toml
[ndrt-predicted-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/predicted-ndrt-2020-nose-to-tail.toml
[prometheus-predicted-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/predicted-prometheus-2022-generic-motor.toml
[valetudo-predicted-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/predicted-valetudo.toml
[juno-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/flight-juno-iii.toml
[adr-026]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0026-the-path-in-wind-rocketpys-corrected-equations.md
[adr-061]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0061-what-a-ork-leaves-unsaid-read-as-openrocket.md
[adr-101]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0101-openrockets-mass-conventions-rolled-up-m2-2-left.md
[adr-340]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0340-a-stage-s-overrides-leave-its-parts-in-place-as-openrocket-weighs-them.md
[ndrt-flight-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/flight-ndrt-2020-nose-to-tail.toml
[prometheus-case]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/cases/flight-prometheus-2022-generic-motor.toml
[nf-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/normal-force-vs-mach.json
[se-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/shock-expansion.json
[bt-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/blunt-tips.json
[lip-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-lip.json
[flare-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/marched-flare.json
[cone-cylinder-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/cone-cylinders.json
[body-gap-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/arcas-robin-body-gap.json
[drag-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/drag-vs-mach.json
[roll-fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/roll-vs-mach.json
[finner-nf]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/basic-finner-normal-force.json
[finner-dd]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/basic-finner-drag-damping.json
[drev-stats]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/basic-finner-roll-damping-drev.json
