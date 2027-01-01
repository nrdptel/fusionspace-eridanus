# Optimization

Search for the design that gives the result you want, such as a target apogee or the lightest stable
fins, with HPR Sim's optimizers.

Sometimes you know the result you want and need the design that gives it: that's
[optimization](glossary.md#optimization). That might be a rocket that reaches a competition's target
of exactly 3,048 m (10,000 ft), or the lightest fins that keep it stable. An *optimizer* searches
for that design. It tries designs, flies each one, and uses what it learns to choose better ones,
until it finds the best it can.

This page shows HPR Sim's optimizer, [CMA-ES](glossary.md#cma-es). It runs on test functions
whose answers are known. Then it finds the nose ballast and body length that send a rocket to
3,048 m (10,000 ft) with a chosen stability margin. Then it chooses a motor and a catalog nose
cone, within a competition's limits on stability and speed off the rail.

Then a second optimizer, [NSGA-II](glossary.md#nsga-ii), weighs two goals against each other: how
much apogee each extra [caliber](glossary.md#caliber) of stability costs. A third,
[EGO](#few-evaluations-ego), is for models so slow that only tens of evaluations can be afforded.
Using any of them needs some Rust.

> **How far to trust it.** All three optimizers are tested against answers known exactly; CMA-ES
> and NSGA-II also against outside implementations, EGO not yet. On a rocket, their answers are only
> as good as the simulator's flight models. Against real flights' logs, their apogees miss by
> more than the project's target ([Accuracy](accuracy.md)).

What was checked:

- **Tested:** four standard test functions of ten variables are run from 20 seeds each, and
  Rosenbrock's function from 300. Every
  run reaches a value of $10^{-10}$ or less, which puts its best point within $10^{-5}$ of the known
  minimum ($10^{-4}$ for Rosenbrock's function). The exception is Rosenbrock's function: on a Mac
  with Apple silicon, 10 of its 300 runs end in its known local minimum instead. An *evaluation* is one call of your model:
  here, one flight. Over the 20 seeds, the median number of evaluations is within 25% of
  pycma's, the method's author's own Python implementation run from the same starts. That 25% is
  the test's bound; measured, they agree within 5%. Twelve generations of a three-variable run are
  recomputed by a separate implementation of the published formulas, and agree to rounding
  ([`tests/optimize.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/tests/optimize.rs)).
  A run is repeated bit for bit from its [seed](glossary.md#seed) (`a_seed_fixes_the_run` in
  [`optimize/cmaes.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/src/optimize/cmaes.rs)).
- **Checked by re-flying:** the design each of the first two examples finds is flown again from
  scratch. It's flown once more with the flight's numerical integration 100 times stricter
  ([tolerances](glossary.md#tolerance)). Both examples' designs reach apogee within a
  tolerance of 0.1 m (0.3 ft) of the target, 3,048 m (10,000 ft).
- **Limits** (a minimum stability margin, say): held to three test problems whose answers on
  their limits are known exactly. Each is run from 20 seeds and held to $10^{-10}$
  ([`tests/constrained.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/tests/constrained.rs)).
  The second example's winner is flown again and keeps its margin limits over the whole
  ascent and its rail-exit limit.
- **Choices** (which motor, which catalog part): held to three test functions mixing
  continuous and whole-number variables, at two sizes, from 20 seeds each. Every run reaches
  the known minimum, with every whole number exactly right. The median evaluations are within
  25% of an outside implementation's (the test's bound; measured, they agree within 5%;
  [`tests/mixed.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/tests/mixed.rs)).
  The second example chooses a motor and a nose cone that hit 3,048 m (10,000 ft), checked by
  flying them again ([Choices](#choices-a-motor-a-catalog-part)). It finds *a* design that does; it
  doesn't promise the best of several that would.
- **Trade-offs** between goals (a [Pareto front](glossary.md#pareto-front)): NSGA-II is held to
  three test problems whose fronts are known exactly, from 20 seeds each. It's also held to
  pymoo, an outside implementation run with the same settings. Every run's front lies within
  twice pymoo's worst distance from the true front (the test's bound). At the median, HPR Sim's
  fronts lie closer to the true front than pymoo's, a difference of 1% to 8%, and cover it as
  evenly, within 3%.
  For the medians, the test allows a factor of 1.25 either way
  ([Trade-offs](#trade-offs-a-pareto-front)). The third example's front designs are flown again
  and give the same apogee and margin to the bit. That shows the result repeats, not that it's
  right. At a margin of 2.5 calibers the front is within the example's tolerance, 0.5%, of the
  apogee CMA-ES finds alone.
- **Few evaluations** (EGO): two standard test functions with several local minima, Branin's
  (two variables) and Hartmann's (three), are run from 20 seeds each. They end within 1% of
  their known minima in 50 evaluations (the test's bound; measured, within 0.13%). Hartmann's
  six-variable function needs its values transformed first, as the method's authors did. Then
  all 20 runs end within 1% in 250 evaluations (measured, within 0.29%), against 6 of 20
  without. That check takes minutes in a release build, and would take hours in the debug build
  CI's tests use, so CI leaves it out. The maintainer's pre-push script,
  [`scripts/gate.sh`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/CONTRIBUTING.md#how-a-change-ships),
  runs it instead whenever a change touches EGO's code ([Few evaluations](#few-evaluations-ego)).
- **Left out, for now:** optimizing a [Monte Carlo](glossary.md#monte-carlo) run's statistics,
  and EGO beyond six variables. Also left out is a rule that stops NSGA-II when its front has
  settled (it runs the generations it's given). The first is planned
  ([robust mode](decisions-and-roadmap.md#m6-2e)); no milestone plans the other two. There's no command-line or Python
  front end yet.

## The optimizer

### What the optimizer does

The optimizer changes *variables*: numbers in the design, such as a ballast mass or a body length
([`Variable`]). For each variable you give three things:

- a **start**, the value to begin from;
- a **step**, how far to try from the start at first;
- optional **bounds**, the range the variable must stay in.

It *minimizes* one number your model returns. To maximize something, minimize its negative. To hit
a target, minimize the squared miss: $(\mathrm{apogee} - 3{,}048\,\mathrm{m})^2$ is smallest, zero, on the target.

### How CMA-ES searches

CMA-ES is the *covariance matrix adaptation evolution strategy*, N. Hansen's method ("The CMA
Evolution Strategy: A Tutorial", [arXiv:1604.00772](https://arxiv.org/abs/1604.00772), 2023). It
keeps a cloud of likely designs, shaped like a stretched, tilted ball (a
[normal distribution](glossary.md#normal-distribution)). Each *generation*, it repeats four steps:

1. **Sample.** Draw a handful of designs from the cloud: $\lambda = 4 + \lfloor 3 \ln n \rfloor$ of them for $n$
   variables, so 6 for two variables and 10 for ten.
2. **Rank.** Fly each one and sort them by the number to minimize. Only the order matters, not the
   values.
3. **Move.** Move the cloud's center to a weighted average of the better half, the best weighted
   most.
4. **Learn.** Stretch and tilt the cloud toward the directions the good designs lay in. Widen it
   when successive moves go the same way, which means the steps are too short. Shrink it when
   they cancel out, which means the steps overshoot.

So the cloud learns the problem's shape. If the apogee depends far more on one variable than on
another, or on a combination of them, the cloud stretches to match. No derivatives are needed,
which suits flights. Their outputs wobble slightly in the last digits as the integrator's steps
change, which would spoil a slope.

The formulas and default settings are the tutorial's (Appendix A and Table 1). Table 1 also gives
the worse half of each generation negative weights, which push the cloud away from them: the
*active* variant. HPR Sim gives them zero weight, as the tutorial's own code does.

The cloud is shaped in each variable divided by its step, as the tutorial advises. So variables
in meters and in kilograms start on an equal footing.
[`hpr_analysis::optimize::cmaes`](api/hpr_analysis/optimize/cmaes/index.html) lists every equation.

#### Bounds

A sampled design outside a variable's bounds is thrown away and drawn again, the tutorial's
simplest way of handling bounds. It works well while the answer lies inside the range. If it
lies on a bound, the run slows down near it. If any design of a generation is still outside
after 1,000 tries, the run stops and says so. With many variables near their bounds this comes
soon: each such variable halves the chance that a draw falls inside.

#### When a run stops

A run stops at the first of these ([`Stop`]):

| Stop | When |
|---|---|
| `Target` | a value at or below the target you set: a miss small enough |
| `Evaluations` | the number of evaluations you allowed is used up (10,000 by default) |
| `TolX` | the cloud has shrunk below $10^{-12}$ of each variable's step: the run has converged |
| `TolFun` | the values have stopped changing by more than $10^{-12}$, in your model's units |
| `Condition` | the cloud is $10^7$ times longer than it is wide, too thin to keep accurate, or its numbers have overflowed |
| `Bounds` | a design of a generation couldn't be drawn inside the bounds (in the first generation, `start` returns an error instead) |

Both tolerances can be changed or turned off (`with_tolerance_x`, `with_tolerance_value`).

The result ([`Optimum`]) gives the best design found, its value, how many evaluations the run made,
and why it stopped. If every design so far failed (your model returned infinity for each), the
value is infinite: check it before using the design.

### Checked against

Four test functions from CMA-ES's authors (N. Hansen, S. D. Müller and P. Koumoutsakos,
*Evolutionary Computation* 11(1), 2003, Table 1), each with ten variables
([`hpr_analysis::optimize::benchmark`](api/hpr_analysis/optimize/benchmark/index.html)):

| Function | What it tests | Minimum |
|---|---|---|
| sphere, $\sum x_i^2$ | the step size alone | 0 at $x = 0$ |
| ellipsoid | stretching the cloud: coefficients from 1 to $10^6$, so the cloud must grow 1,000 times longer one way than the other | 0 at $x = 0$ |
| rotated ellipsoid | the same, tilted so that no single variable lines up with it | 0 at $x = 0$ |
| Rosenbrock's function | following a long, curved valley | 0 at $x = 1$ |

Each run starts with every variable at 1 (at 0 for Rosenbrock's function) and steps of 0.5. It
goes until the value is $10^{-10}$ or less, the stopping value of the 2003 paper. The tests in
[`tests/optimize.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/tests/optimize.rs)
run each function from 20 seeds, Rosenbrock's from 300, and check:

- Every sphere and ellipsoid run reaches the minimum, which puts its best point within $10^{-5}$ of
  $x = 0$.
- On a Mac with Apple silicon, 290 of Rosenbrock's 300 runs reach the minimum at $x = 1$, a share
  of 97%. The other 10 end in the function's local minimum near $(-1, 1, \ldots, 1)$. The test
  requires at least 255 of 300, which is 85%, the same share as 17 of 20. CMA-ES's authors report 1
  to 3 runs of 20 missing the global minimum at 4 to 16 variables (S. Kern, N. Hansen and
  P. Koumoutsakos, "Local meta-models for optimization using evolution strategies", *PPSN IX*,
  2006). In 1 of 20 runs, pycma ends in the local minimum.

  The count is over 300 seeds because which seeds miss differs from one platform to the next:
  seeds 1 to 20 alone gave 17 on a Mac with Apple silicon and 16 on an Intel Mac. The likely
  cause, which hasn't been isolated, is each platform's math library rounding in the last bit
  ([the decision record for the count](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0411-intel-macs-join-the-release-and-are-checked-each-night.md)
  has both machines' figures).
- The median number of evaluations is within 25% of pycma's from the same starts (the test's
  bound). Measured, they agree within 5%:

| Function | HPR Sim, median evaluations | pycma 4.5.0, median evaluations |
|---|--:|--:|
| sphere | 1,635 | 1,640 |
| ellipsoid | 5,920 | 5,910 |
| rotated ellipsoid | 6,010 | 5,930 |
| Rosenbrock | 6,445 | 6,195 |

- Tilting the ellipsoid changes the count by under 10%: the cloud learns the tilt.
- A second, separate implementation of the tutorial's formulas checks twelve generations, with
  steps that differ 200-fold. Every generation's mean, cloud size and shape match it to rounding.
  That implementation takes the cloud's inverse square root by a different method (the
  Denman-Beavers iteration). The check passes through both branches of the step that pauses the
  shape's learning when the cloud grows fast.
- The default settings that pycma also takes from the tutorial's Table 1 match its values to
  rounding. In a few places, pycma departs from the table by its author's choice, such as how
  fast the cloud's size adapts. That's why the counts differ a little.

The tests catch real faults. Take out the step that learns the cloud's shape from a generation's
better half (the *rank-$\mu$ update*, $\mu$ being the size of that half). Then the ellipsoid takes a
third more evaluations (7,875), and the pycma comparison fails.

A reviewer found three faults the pycma comparison misses. The shape's learning never paused, the
pause's test was off by one generation, and the mean's step wasn't scaled back to the variable's
units. Each fails the second implementation's check. These were one-off checks, recorded in
[the decision record for this work](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0138-optimization-cma-es-first-held-to-test-functions.md),
not run in CI.

pycma is run by
[`validation/oracles/cmaes/pycma_runs.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/cmaes/pycma_runs.py),
whose results are committed beside the test.

## Using the optimizer

### An example

The example program
[`crates/hpr/examples/optimization.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/optimization.rs)
runs CMA-ES on three of the test functions. Then it takes a 66 mm (2.6 in) rocket on a J295. The
rocket starts from a 3 m (9.8 ft) rail at 85°, into a wind of 5 m/s (11 mph).

The example finds the nose ballast and body tube length that give the rocket two things at once. One
is an apogee at the target, 3,048 m (10,000 ft) above the pad. The other is a static margin of 2.00
[calibers](glossary.md#caliber) at launch mass (at Mach 0.3). Run the example from a copy of the
repository with:

```text
cargo run --example optimization -p fusionspace-hpr
```

Why two goals? With one goal, the apogee, and two variables, there's a whole curve of answers.
More ballast and a shorter body cancel out, and the run would stop at whichever hit it reached
first. A second goal, the margin, leaves one design that meets both. So the answer is the
rocket's, not the run's.

The heart of it, abridged from the example:

```rust,ignore
let variables = vec![
    Variable::new("nose ballast (kg)", 0.3, 0.15)?.within(0.0, 1.0)?,
    Variable::new("body tube (m)", 1.0, 0.1)?.within(0.6, 1.4)?,
];
let optimizer = Cmaes::new(variables)?
    .with_target(1e-4)?            // stop within a centimeter and a ten-thousandth of a caliber
    .with_max_evaluations(2_000)?;
let optimum = optimizer.minimize(seed, |x| {
    // (apogee miss in m)² + (margin miss in hundredths of a caliber)²;
    // a design the simulator refuses ranks last
    miss(x[0], x[1], FlightSettings::default()).unwrap_or(f64::INFINITY)
})?;
```

`miss` builds the rocket with that ballast and body length, flies it, and adds the two squared
misses. Each miss is in a unit that makes a miss of one about equally bad. A design that can't fly
returns infinity, which ranks below every real flight.

Then the example flies the winner twice more. The first flight is from a fresh build, and must
give the optimizer's result to the last bit. The second has the integrator's tolerances 100 times
tighter, and must still reach apogee within a tolerance of 0.1 m (0.3 ft) of the target, 3,048 m
(10,000 ft).

The example prints whether each test function reached its minimum, not how many evaluations it
took. Operating systems round the last bit of `ln` and `exp` differently, and an optimizer's path
amplifies that. So the counts move by a few per cent between macOS, Linux and Windows. The
medians [above](#checked-against) are the test's, on the development machine. The example prints:

<!-- quote: crates/hpr/examples/optimization.output.txt -->
```text
CMA-ES on three test functions, 10 variables from 1.0, run to f ≤ 1e-10 (seed 2026)
function             reached f ≤ 1e-10   best point within 1e-5 of x = 0
sphere                             yes                               yes
ellipsoid                          yes                               yes
rotated ellipsoid                  yes                               yes

A 66 mm rocket on a J295: find the nose ballast and body length for a 3,048 m apogee
and a static margin of 2.00 calibers at launch mass, at Mach 0.3
Not yet validated: see the Accuracy page before trusting these numbers.
Start: 0.30 kg of ballast, a 1.00 m body: apogee 3060.0 m, margin 1.69 calibers
Found: 0.47 kg of ballast, a 0.95 m body (stopped: Target)
Flown again: apogee 3048.0 m, margin 2.00 calibers
Flown again, tolerances 100 times tighter: apogee 3048.0 m
```

The rocket started 12 m (39 ft) too high, with a margin of 1.69 calibers. The optimizer found the
design in a few hundred flights. Flown again with tighter
tolerances, its apogee is the same to a tenth of a meter. Limits on other things, such as the rail-exit
speed, are the subject of [Limits on a design](#limits-on-a-design). The second example uses them.

### Evaluating designs your own way

`minimize` flies one design after another. To fly a generation's designs on several threads or
machines, use the run's steps yourself ([`Run`]). `Cmaes::start` draws the first generation, and
`candidates` lists its designs. `tell` takes their values, in the same order, and draws the next.
`tell` returns the result once the run stops.

### Choosing the numbers

- **Steps:** about a quarter to a third of the range the answer is likely in, in the variable's
  own units. Steps of very different sizes are fine.
- **Target:** for a target apogee, the squared miss you accept: `0.1 * 0.1` for a tolerance of 0.1 m
  (0.3 ft).
  Without a target, a run goes on until it converges, which can take many more flights than a hit
  needs.
- **Evaluations:** a cap on flights, 10,000 by default. The first example's two variables needed
  a few hundred flights, and the second example's four variables 384. The ten-variable test functions take
  1,600 to 6,500 evaluations to converge.
- **Population:** leave it at the default unless the output has many local minima. Then a larger
  population ([`Cmaes::with_population`]) searches more widely, at more flights per generation.
- **Seed:** a different seed gives a different run. Rerun with two or three seeds if the answer
  matters: if they agree, the answer isn't luck.
- **NSGA-II's population and generations:** the number of flights is the population times the
  generations. The defaults, 100 designs for 250 generations, are 25,000 flights, sized for 30
  variables. The third example's two variables needed 20 designs for 25 generations, 500 flights, to
  pass its check's 0.5% tolerance. The population is also how many designs the front can hold.

### Limits on a design

A design usually has limits as well as a goal. It needs a stability margin of at least 1.5
calibers, say, or a rail-exit speed of at least 15 m/s (49 ft/s). The optimizer takes them as
constraints, each written as a number $g$ that must not be above zero. A margin of at least 1.5
calibers is $g = 1.5 - \mathrm{margin}$. The simulator's rail-exit speed is taken as the last
guide leaves. With two or more guides at different stations, it reads higher than the speed where
[tip-off](glossary.md#tip-off) begins ([Flight metrics](physics/metrics.md#heights)).

Your model returns an [`Evaluation`]: the value, and the *violation*, the sum of every $g$ that is
above zero. `Evaluation::constrained(value, &[g1, g2])` adds them up.

Candidates are ranked by K. Deb's feasibility rules, from Deb's 2000 paper
([the decision record][adr-139]):

| Comparing | The better one is |
|---|---|
| one that keeps every limit, one that doesn't | the one that keeps them |
| two that keep every limit | the smaller value |
| two that break some | the smaller violation |

No penalty weight is needed, because a value is never weighed against a violation. Do scale the
limits so they count alike. For example, a margin 0.1 caliber short and a rail speed 0.1 m/s (0.3
ft/s) short aren't equally bad. So divide each $g$ by a size you care about, such as the 1.5
calibers or the 15 m/s (49 ft/s).

Candidates that break a limit are kept and ranked, not redrawn. So a run can close in on an answer
that sits on a limit, as most good designs do. Only a point that keeps every limit counts as
reaching a target. The [`Optimum`] reports its `violation`, zero when it keeps them all.

The limits hold on one flight, the nominal one, with every input at its planned value. A run that
closes in on a limit stops on it, so its answer usually keeps that limit with nothing to spare. A
real rocket is built and flown a little differently, and a figure such as the margin is a model's,
with its own error ([Accuracy](accuracy.md)). So write each limit with an allowance beyond the rule
you must meet. Then fly the winner through a dispersion: in code ([Monte Carlo
dispersion](monte-carlo.md)), or with [`hpr mc`](cli.md#hpr-mc) on the winner saved as a design
file. Check that every dispersed flight keeps the limits too. The `--export` table gives each
flight's rail-exit speed and least margins, so those limits can be checked there. That speed is the
last guide's. With two or more guides it reads above the speed with one guide left, which the table
doesn't give, so it can't show that a competition's minimum is kept. It has no largest margin and
no flutter figure either: work those out for the dispersed designs yourself.

The [`Optimum`]'s `at_bound` says which variables ended on one of their bounds, low or high. A run
never moves a continuous variable onto a bound: its draws close on the bound from inside. So a
continuous variable counts as on one when its best value, or the run's final mean in it, lies
within 100 of the run's final standard deviations in that variable of the bound. An integer
variable is on a bound when its value equals it. Take it as a hint, not a proof: a run that stopped
with its steps still wide can flag a variable that sits inside. A variable on its bound often means
the goal pushes it there and nothing holds it back, which may mean a missing limit. For a choice
from a list, a motor or a part, it only means the first or last item won.

A fin variable needs a flutter limit. Without one, nothing stops a run from choosing thin or long
fins. A thinner fin is lighter and has less drag, so a run for the highest apogee that varies fin
thickness is pushed toward the thickness's lower bound, though the flutter speed grows as the
thickness to the power 1.5. Write the limit from Martin's chart, as HPR Sim's [flutter
check](physics/flutter.md#the-line-in-martins-data) does: [`FlutterPanel`]'s `figure_3_ratio` at the
launch site's pressure, $D/G_E$, must be below the band, which runs from 0.25 to
0.31 (`FIGURE_3_BAND`). As a limit scaled by the band's lower edge, that's $g = (D/G_E)/0.25 - 1$.
The reading decides only below Mach 2 ([Which reading
decides](physics/flutter.md#the-line-in-martins-data)). A design whose `FlutterPanel` can't be built
returns `Evaluation::failed()`. Below the band is no guarantee: a wing Langley tested sat below it
and still fluttered ([A rocket's fins](physics/flutter.md#a-rockets-fins)). Give this limit an
allowance too. Give each fin set its own limit: the first set isn't always the weakest. A run whose
designs can pass Mach 2 also needs `FlutterPanel`'s `margin`, $V_f/V$, at 1 or more, as the chart
alone doesn't decide there. The shear modulus $G_E$ is your fin material's. HPR Sim has one for 14 built-in
materials, but not for G10 fiberglass ([Shear moduli](physics/flutter.md#shear-moduli)).

For a bound the answer will sit on, leave the variable unbounded on that side and write the bound as
a limit. Clamp the value you fly (no negative ballast), and work the limit out from the unclamped
one. A design that can't be flown at all returns `Evaluation::failed()`, which ranks behind every
other. A run that never keeps every limit says so: its `violation` is above zero.

The tests hold this to three problems whose answers on their limits are known exactly:

| Problem | Limit | Answer |
|---|---|---|
| $\sum x_i^2$, 10 variables | $x_0 \ge 1$ | 1, at $x = (1, 0, \ldots, 0)$ |
| $\sum x_i^2$, 10 variables (the "tangent" problem) | $\sum x_i \ge 10$ | 10, at every $x_i = 1$ |
| g06 of the CEC 2006 benchmark, 2 variables | inside one circle, outside another | −6,961.81388, where the circles cross |

From each of 20 seeds the run reaches the answer to $10^{-10}$ of its size, and to within
$10^{-4}$ of the point. That holds also when the run starts where the limit is broken.

## Choices: a motor, a catalog part

Some variables are choices from a list rather than amounts: which motor, which nose cone from a
maker's catalog. Make each one an *integer variable* ([`Variable::integer`]). It takes only the
whole numbers from its low bound to its high one. Your model uses the number as a place in your
list: 0 for the first motor, 1 for the second, and so on.

The optimizer still draws a real number for the variable, and gives your model the nearest whole
number. Left at that, the cloud would shrink in that variable until every draw rounded to the same
number. The choice would then freeze, even with a better one next to it.

*CMA-ES with margin* (R. Hamano, S. Saito, M. Nomura and S. Shirakawa, GECCO 2022,
[arXiv:2205.13482](https://arxiv.org/abs/2205.13482)) prevents that. After each generation it
keeps at least a small chance that a draw lands on another value. That chance is the *margin*,
which has nothing to do with a stability margin. The method keeps it by moving the cloud's center
towards the edge between two values, or by widening the cloud in that variable.

The margin is $1/(n\lambda)$, for $n$ variables and $\lambda$ designs a generation: 1 in 32 for the
example below. So a choice is never final: its neighbors keep being tried.

Put the list in an order where neighbors are alike, such as motors by total impulse. The
optimizer steps between neighboring numbers, so in that order a step up means a little more
motor. A list in no order still works, but the search has less to go on.

### The example

The example program
[`crates/hpr/examples/motor_and_nose.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/motor_and_nose.rs)
builds a rocket of nominal size 2.6 in, from Madcow Rocketry's parts in the built-in
[catalog](the-builder.md#parts-from-a-catalog). The parts are a 1.0 m (39 in) fiberglass body
tube, an 18&nbsp;in motor tube and three fiberglass fins. The example flies the rocket from a 3 m
(9.8 ft) rail at 85° into a wind of 5 m/s (11 mph). The optimizer chooses four things:

| Variable | Kind | Range |
|---|---|---|
| the motor | integer | five of the built-in catalog's 54 mm motors that fit the tube, in order of total impulse |
| the nose cone | integer | four Madcow nose cones for 2.6 in, shortest first |
| the nose ballast | continuous | 0 to 1.5 kg |
| the fins' span | continuous | 3–15 cm (1.2–5.9 in) |

The five are a set picked by hand, not every motor that fits. Of the built-in catalog's 54 mm
motors with a thrust curve, 125 are no longer than the 18&nbsp;in motor tube. That's
ThrustCurve.org's catalog as of October 28, 2026; a motor added since isn't counted.

The goal is the squared miss from 3,048 m (10,000 ft). The limits come from the International
Rocket Engineering Competition's rules (its *Design, Test & Evaluation Guide*, 2025). The limits
hold over the whole ascent, from the rail exit to apogee (§10.3.1 says "from launch"; on the rail,
the rail holds the rocket):

- a [stability margin](glossary.md#stability-margin) of at least 1.5
  [calibers](glossary.md#caliber) in flight (§10.3.1 asks for a "dynamic" margin). The example
  takes the *flight margin*, the margin at the flight's own Mach number, as the
  [flight metrics](physics/metrics.md) define it;
- a *static* margin, the one at Mach 0, of no more than 4 calibers, and a flight margin of no more
  than 6. Both keep the rocket from being over-stable (§10.4.1);
- a rail-exit speed of at least 30 m/s (98 ft/s) (§10.2.1); the 2026 and 2027 guides ask for
  25 m/s (82 ft/s).

The margins change through the flight. The center of mass moves forward as the motor burns, so the
margin grows, and the flight margin changes with speed. For the lower limit the example uses the
least flight margin of the ascent. The flight finds that least value inside its steps, not only at
their ends.

For the upper limits the example uses the largest static and flight margins seen at the end of
each integration step. The static margin only grows during the burn and stays put after it, so
its largest is exact. A peak of the flight margin between two step ends could be missed. The
winner's largest flight margin, 4.61 calibers, is well under its limit of 6.

The heart of it, abridged from the example. Set a choice's bounds with `within`, then mark it
`integer`. With limits, use the run's steps yourself ([`Run`]) and give `tell_constrained` an
[`Evaluation`] per design:

```rust,ignore
let variables = vec![
    Variable::new("motor", 2.0, 1.0)?.within(0.0, 4.0)?.integer()?, // a place in the motor list
    Variable::new("nose", 1.0, 1.0)?.within(0.0, 3.0)?.integer()?,  // a place in the nose list
    Variable::new("nose ballast (kg)", 0.4, 0.15)?.within(0.0, 1.5)?,
    Variable::new("fin span (m)", 0.07, 0.015)?.within(0.03, 0.15)?,
];
let mut run = Cmaes::new(variables)?.with_target(1e-4)?.with_max_evaluations(3_000)?.start(seed)?;
let optimum = loop {
    let mut evaluations = Vec::new();
    for x in run.candidates() {
        // x[0] and x[1] are whole numbers within their bounds
        let (motor, nose) = (x[0] as usize, x[1] as usize);
        let design = Design { nose, ballast_kg: x[2], fin_span_m: x[3] };
        evaluations.push(match flyer.fly(&motors[motor], &design) {
            Ok(flown) => {
                let miss = flown.apogee_m - 3048.0;
                Evaluation::constrained(miss * miss, &flown.limits()) // each limit g ≤ 0
            }
            Err(_) => Evaluation::failed(), // a design that can't fly ranks last
        });
    }
    if let Some(optimum) = run.tell_constrained(&evaluations)? {
        break optimum;
    }
};
```

`Design`, `Flyer::fly` and `limits` are the example's own. They build the rocket, fly it, and write
each limit as a number $g$ that must not be above zero ([Limits on a design](#limits-on-a-design)).
A draw for an integer variable outside its bounds is clamped to the nearest end, not drawn again.
Run the example from a copy of the repository with:

```text
cargo run --example motor_and_nose -p fusionspace-hpr
```

It takes about half a minute in a debug build. It prints:

<!-- quote: crates/hpr/examples/motor_and_nose.output.txt -->
```text
A 2.6 in rocket of Madcow Rocketry's parts: choose the motor, the nose cone, the nose
ballast and the fin span for a 3,048 m apogee, with margins over the ascent of at
least 1.5 calibers (flight), at most 4 (static) and 6 (flight), and at least 30 m/s off a 3 m rail
Not yet validated: see the Accuracy page before trusting these numbers.
motor    total impulse (N·s)   designs flown   nearest apogee within the limits
J450DM                1061.6               3   2633 m
J300LR                1212.8               4   none
J760                  1267.3              28   3073 m
K400C                 1307.3             316   3048 m
K940                  1636.1              33   3142 m
Found: the K400C with the PNC26K-W nose (3:1 ogive, plastic), 0.33 kg of ballast, fins 8.6 cm in span
(stopped: Target, after 384 flights)
Flown again: apogee 3048.0 m, top speed Mach 1.21, rail exit 34.0 m/s, liftoff mass 2.58 kg;
margins over the ascent: flight 2.86 to 4.61 calibers, static at most 3.70
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at (https://github.com/nrdptel/fusionspace-eridanus/issues/1201)
Flown again, tolerances 100 times tighter: apogee 3048.0 m, rail exit 34.0 m/s
Both flights within 0.1 m of 3,048 m and within the margin and rail-exit limits: yes
The limits leave out flutter. Below Martin's band at the site, these fins need a shear modulus above 13.6 GPa; HPR Sim has none for G10.
```

The table counts the designs the run flew with each motor. The total impulse is from the motor's
thrust curve. The last column is the apogee nearest the target of 3,048 m (10,000 ft) among the
designs that kept every limit.

The run tried every motor. Its few J450DM designs that kept the limits fell well short. None of
its J300LR designs kept them all. It settled on the K400C and stopped once it was within a
centimeter of the target.

The winner was flown again, with the integrator's tolerances as set and then 100 times tighter.
Both flights are within a tolerance of 0.1 m (0.3 ft) of the target, 3,048 m (10,000 ft), and
keep every limit over the whole ascent. The designs have no rail button or launch lug, so the
warning under the first says their rail-exit speed is taken where the aft end passes the rail's
top: an upper bound. On a real rail the winner leaves slower than 34.0 m/s (112 ft/s), and could miss
the 30 m/s (98 ft/s) limit. Give a design its guides before trusting a rail-exit limit it keeps. With two
or more guides, hold the limit to `tip_off_speed_m_s`, the speed with one guide left on the rail:
§10.2.3 of the competition's 2025 guide counts the rail only to that instant.

The limits the example checks are the margins and the rail-exit speed listed above, and none of them
is flutter. The winner's fins are 3.175 mm (0.125 in) G10, and HPR Sim has no shear modulus for G10,
so the example can't check them ([Shear moduli](physics/flutter.md#shear-moduli)). Its last line
solves Martin's chart for the shear modulus that would put these fins at the band's lower edge, at
the pressure of the 1,400 m (4,593 ft) launch site. To sit below the band, these fins would need a
shear modulus above 13.6 GPa ([The line in Martin's
data](physics/flutter.md#the-line-in-martins-data)). That's over two and a half times the built-in
carbon fiber's 4.83 GPa. HPR Sim has no modulus for G10, so its own rule can't show these fins safe.
Take the winner as a demonstration of the search, not a design to build. Your own run needs a
flutter limit ([Limits on a design](#limits-on-a-design)).

Read the table as what this one run saw, not as what each motor can do. A few designs, or a few
dozen, say little about a motor.

The answer isn't unique. A scan of every motor and nose over the ballast and the fin span was run
once on the development machine, and not kept. It flew the drag HPR Sim had before
[M1.14d](decisions-and-roadmap.md#m1-14d), which read higher past Mach 1, before
[the flat base was held to measurements](physics/aero.md#the-flat-base) and before the
[fins' curve at large angles](physics/aero.md#fins-at-large-angles). The scan found the J760,
the K400C and the K940 can each hit the target of 3,048 m (10,000 ft) within the limits. Each can do
it with any of the four noses.

A hit with any of them scores the same, so another seed may settle on another. To prefer one, say so
in the goal. A small cost for liftoff mass is one way.

Unlike the first example's counts, this run's have to come out the same on every platform. CI
checks the output on macOS, and on Linux and Windows on x86-64 and ARM, whose last bits of `ln`
and `exp` differ. On the development machine, on the drag before [the flat base was held to
measurements](physics/aero.md#the-flat-base) and before the fins' curve, the run was also tried with the starting steps moved by
a few bits, and with each apogee moved by up to 0.07 mm (0.003 in). Neither changed a line of the
output. A bigger change does: with the integrator's tolerance 1% tighter or looser, the run took 560
flights to that run's motor, nose and fin span. Those trials aren't kept.

Your own runs repeat bit for bit on one machine from the same seed. On another machine, a run can
take another path.

Some goals change only when the choice changes, such as "the smallest motor that can do it". Such
a goal gives the search nothing to follow between choices. For that question, run the optimizer
once for each motor, the motor fixed, and compare. The continuous search then only has to find a
design that keeps the limits.

The body tube's length is fixed on purpose. Past Mach 1.2 a flight needs a table of the body's
supersonic pressures, which takes a fifth of a second or more to build. Designs with the same
outside shape can share one table. So with the length fixed, the example builds at most four,
one per nose cone.

With the length a variable, every design past Mach 1.2 would build its own, and the run could take
minutes. The [first example](#an-example) does vary the length, so its rocket flies on a slow-burning
motor that keeps nearly every design below Mach 1.2. This example shows how to share the table, in its
`Flyer::fly`.

The catalog lists the plastic nose cone 0.05 mm (0.0020 in) narrower than the tube (2.638 in, against
the tube's 2.640 in). So a design with it has a small step up in radius at their joint. The table's
method reads the bodies on both sides of it, and the step carries
[a share no measurement checks](physics/aero.md#a-step-in-radius), less than 0.01 per radian here. The
winner has this nose, and its simulated top speed is Mach 1.21, so just past Mach 1.2 the step counts in it.

### Checked against

Three test functions of Hamano and co-authors (§5.1 of their paper), each with half its variables
continuous and half whole numbers
([`benchmark::mixed`](api/hpr_analysis/optimize/benchmark/mixed/index.html)):

| Function | Whole-number variables | Minimum |
|---|---|---|
| SphereInt, $\sum x_i^2$ | −10 to 10 | 0 at $x = 0$ |
| EllipsoidInt, the ellipsoid above | −10 to 10, with the largest coefficients | 0 at $x = 0$ |
| SphereOneMax, $\sum x_i^2$ + the number of zeros | 0 or 1 | 0 at continuous 0, every whole number 1 |

Each runs with 10 and with 20 variables, from 20 seeds, to a value of $10^{-10}$. The starts and
settings are those of
[`validation/oracles/cmawm/cmawm_runs.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/cmawm/cmawm_runs.py).
That script runs the same functions with `cmaes` 0.13.1, an outside implementation (MIT) adapted
from the method's authors' code. The script's runs have the active weights off, as HPR Sim's are.

Every run of every case reaches the minimum, with each whole number exactly right. The median
evaluations are within the test's 25% of the outside implementation's. Measured, they agree
within 5%:

| Function | Variables | HPR Sim, median evaluations | Outside `cmaes` 0.13.1, median evaluations |
|---|--:|--:|--:|
| SphereInt | 10 | 1,855 | 1,850 |
| SphereInt | 20 | 3,870 | 3,798 |
| EllipsoidInt | 10 | 3,460 | 3,625 |
| EllipsoidInt | 20 | 9,246 | 9,372 |
| SphereOneMax | 10 | 1,925 | 1,955 |
| SphereOneMax | 20 | 3,828 | 3,726 |

A unit test checks the margin itself after every generation of a mixed run, with each kind of
whole-number variable (`integer_draws_keep_the_margin` in
[`optimize/cmaes.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/src/optimize/cmaes.rs)).
Another sets up a run's state by hand. It checks one correction of each kind against the paper's
equations, worked out to 40 digits (`margin_correction_matches_the_equations`). With the margin
taken out, three of the six cases fail: some runs stall with a whole number stuck on a wrong
value. That was a one-off check, recorded in
[the decision record for choices](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0140-discrete-choices-by-cma-es-with-margin.md),
not run in CI.

## Trade-offs: a Pareto front

Often two goals conflict. Bigger fins or more nose weight make a rocket more stable, and both cost
apogee. There's no single best design then. Instead there's a set of designs, none of which can
improve one goal without giving up some of the other: the [Pareto front](glossary.md#pareto-front).

A design *dominates* another when it's no worse in either goal and better in at least one. The
front is the designs nothing dominates. Knowing the front shows what each extra caliber of
stability costs, before you pick one design from it.

CMA-ES finds one design. For a front, HPR Sim has [NSGA-II](glossary.md#nsga-ii), a genetic
algorithm by K. Deb and co-authors (2002). It keeps a population of designs and, each
generation:

1. breeds as many children as there are parents. Each pair of parents is chosen by two
   tournaments. In each, of two designs picked at random, the one on a better front wins. On the
   same front, the one further from its neighbors wins, by its *crowding distance*. It adds up the
   gaps between the design's two neighbors' values of each goal. Each gap is taken as a share of
   that goal's range in the front. Every design plays two tournaments a generation. A pair's
   children mix their parents' values (*crossover*), then a few values are nudged at random
   (*mutation*);
2. flies the children;
3. sorts parents and children together into fronts: the designs nothing dominates, then those
   only the first front dominates, and so on;
4. keeps the best half, front by front. The front that doesn't fit whole keeps its designs with
   the most room around them. So the front stays spread out instead of bunching up.

Each variable needs a low and a high bound. The first generation is drawn evenly between them,
and the variable's start and step aren't used. The defaults are the paper's: 100 designs, 250
generations and crossover of 90% of pairs. The default mutation is of one variable in $n$, the
number of variables, on average ([`Nsga2`]).

NSGA-II makes every goal as small as it can; to maximize one, give its negative. It runs the
generations it's given, and has no test of when the front has settled. Run it again from a
second seed, or for more generations, and compare the fronts.

Limits work as they do for CMA-ES. [`Goals::constrained`] takes each limit as a number
$g \le 0$, and a design that keeps every limit beats one that doesn't. A design that can't be
flown is [`Goals::failed`], behind every other.

### The example

The example program
[`crates/hpr/examples/pareto_front.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/pareto_front.rs)
takes the 66 mm (2.6 in) rocket of [An example](#an-example), on a J760. The rocket's body is fixed
at 1.0 m (39 in). The example varies two things, the nose ballast (in the range 0 to 0.8 kg) and the
fins' span, 4–10 cm (1.6–3.9 in).

The two goals are the highest apogee, and the largest static margin at launch mass, at Mach 0.3.
Every design must keep at least 1.5 calibers. The heart of it, abridged:

```rust,ignore
let variables = vec![
    // A start and step are required by `Variable`; NSGA-II uses only the bounds.
    Variable::new("nose ballast (kg)", 0.3, 0.15)?.within(0.0, 0.8)?,
    Variable::new("fin span (m)", 0.06, 0.015)?.within(0.04, 0.10)?,
];
let optimizer = Nsga2::new(variables, 2)?.with_population(20)?.with_generations(25)?;
let front = optimizer.minimize_constrained(seed, |x| match flyer.design(x[0], x[1]) {
    // Both goals as large as they can be: their negatives as small.
    Ok((apogee, margin)) => Goals::constrained(vec![-apogee, -margin], &[1.5 - margin]),
    Err(_) => Goals::failed(), // a design that can't fly ranks last
})?;
for member in &front.members {
    // member.point: ballast and span; member.objectives: −apogee and −margin
}
```

`flyer.design` is the example's own: it builds the rocket, works out its margin and flies it. Run
the example from a copy of the repository with:

```text
cargo run --example pareto_front -p fusionspace-hpr
```

It takes about a minute in a debug build. It prints:

<!-- quote: crates/hpr/examples/pareto_front.output.txt -->
```text
A 66 mm rocket on a J760: how much apogee each caliber of static margin costs, over
its nose ballast (0 to 0.8 kg) and fin span (4 to 10 cm), with a margin of at least
1.5 calibers at launch mass, at Mach 0.3
Not yet validated: see the Accuracy page before trusting these numbers.
NSGA-II: 20 designs a generation, 25 generations, 500 flights (seed 2026)
The front: 20 designs, each flown again to the same apogee and margin

margin (cal)   apogee on the front (m), interpolated between the two designs either side
         2.0       3130
         2.5       3070
         3.0       3010
         3.5       2950

At 2.5 calibers, CMA-ES alone (200 flights): apogee 3070 m; the front within 0.5%: yes
```

Between 2 and 3.5 calibers, each extra half caliber of margin costs this rocket 60 m (197 ft)
of apogee. Each apogee in the table is interpolated in a straight line between the two
front designs whose margins bracket it. Two checks back the front up:

- Every one of its 20 designs is flown again from a fresh build and gives the same apogee and
  margin to the last bit. That shows the result repeats; it doesn't show it's right.
- At 2.5 calibers, CMA-ES alone is told to find the highest apogee with at least that margin. In
  200 flights it ends at the front's own 3,070 m (10,070 ft), as the example prints both
  to the tens of meters. The front is within the example's tolerance, 0.5% of that apogee.

How much that depends on the seed was measured once, on the development machine, and isn't checked
in CI. It flew the drag HPR Sim had before [M1.14d](decisions-and-roadmap.md#m1-14d), before
[the flat base was held to measurements](physics/aero.md#the-flat-base) and before the fins' curve. From each of
the 26 seeds 2020 to 2045, the front came within the 0.5% tolerance. The front ranged from 0.46%
below CMA-ES's apogee to 0.18% above. CMA-ES's own answer in 200 flights varied by 0.24% over those
seeds.

An earlier version of the example missed the check. With 20 designs for 12 generations its front
fell short of CMA-ES's apogee, a difference of 0.66%, and the generations were raised to 25. (Before
that, 24 designs over wider ranges spread the front from 1.5 to 5.3 calibers, too thinly, and the
ranges were narrowed.) The 0.5% wasn't changed
([the decision record for trade-offs](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0141-several-goals-by-nsga-ii.md)).

### Checked against

Three test problems of E. Zitzler, K. Deb and L. Thiele (2000), whose fronts are known exactly
([`benchmark::zdt`](api/hpr_analysis/optimize/benchmark/zdt/index.html)). Each has 30
variables, each from 0 to 1:

| Problem | The front | What it tests |
|---|---|---|
| ZDT1 | $f_2 = 1 - \sqrt{f_1}$, $f_1$ from 0 to 1 | a convex front |
| ZDT2 | $f_2 = 1 - f_1^2$ | a concave front |
| ZDT3 | $f_2 = 1 - \sqrt{f_1} - f_1 \sin(10\pi f_1)$, in five separate pieces | a broken front |

Each is run from 20 seeds with the paper's settings: 100 designs for 250 generations, 25,000
evaluations. Two numbers measure a run's front against the true one:

- the **generational distance** (GD): the mean, over the front's designs, of each one's distance
  to the true front. Small when the front lies on the true one.
- the **inverted generational distance** (IGD): the mean, over points spread along the true
  front, of each one's distance to the nearest design. Small only if the front also covers all of
  the true one, evenly. The points are at 1,000 evenly spaced $f_1$; on ZDT3, the 265 of them
  that fall on its pieces.

HPR Sim measures GD to the true front's curve itself, not to points along it. The same problems
are run with pymoo 0.6.2, an outside implementation (Apache-2.0) by J. Blank and K. Deb. It's set
up as the paper describes and run from seeds 1 to 20
([`pymoo_runs.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/nsga2/pymoo_runs.py)).
Both sets of columns below are scored by HPR Sim's measures; the pymoo columns are pymoo's
fronts.

The rules were set from pymoo's runs before HPR Sim's were measured. Every HPR Sim run must be
within twice pymoo's worst. HPR Sim's median must be no more than 25% above pymoo's, the margin
CMA-ES's tests allow against pycma.

Review of the first results added a second rule: the median no more than 20% below pymoo's, a factor
of 1.25 either way. On these problems every variable but the first is best at its lower bound. An
optimizer that drifts toward its bounds would score better than pymoo without being better.
Both measures are distances in the objectives' own scale, pure numbers with no unit. The table
gives each in thousandths, so its first figure, 1.07, is a distance of 0.00107. Measured:

| Problem | Measure, in thousandths | HPR Sim median (no unit) | HPR Sim worst (no unit) | pymoo median (no unit) | pymoo worst (no unit) | Bound on every run (no unit) |
|---|---|--:|--:|--:|--:|--:|
| ZDT1 | GD | 1.07 | 1.36 | 1.10 | 1.46 | 2.92 |
| ZDT1 | IGD | 4.90 | 5.66 | 4.96 | 5.48 | 11.0 |
| ZDT2 | GD | 0.978 | 1.40 | 0.985 | 1.41 | 2.82 |
| ZDT2 | IGD | 5.01 | 5.44 | 5.08 | 5.35 | 10.7 |
| ZDT3 | GD | 0.413 | 0.702 | 0.450 | 0.653 | 1.31 |
| ZDT3 | IGD | 5.38 | 34.0 | 5.51 | 33.9 | 67.8 |

At the median, HPR Sim's fronts lie closer to the true front than pymoo's, a difference of 1% to
8%. They cover it as evenly: HPR Sim's IGD is the smaller, a difference of 1.3% to 2.3%. Each
problem's worst HPR Sim run is 1.9 to 2.1 times inside its bound.

The worst ZDT3 run of each has an IGD six times its median. Each of those runs missed part of the
front, a known hazard on a front in pieces. The per-run bound on ZDT3's IGD is loose for the same
reason, set by pymoo's one such run. The median rule is what holds ZDT3's coverage.

The table's numbers come from
`cargo test -p fusionspace-hpr-analysis --test integration nsga2:: -- --nocapture`
([`tests/nsga2.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/tests/nsga2.rs)).
The same test checks HPR Sim's [`generational_distance`] against pymoo's own, on pymoo's fronts
and 500 reference points, to $10^{-12}$.

Deb and co-authors' own runs (their Table II) report a mean distance of 0.033, 0.072 and 0.115 on
these three problems. They measured it to 500 reference points on the true front. Their means are 18
to 87 times pymoo's mean here, to the same 500 reference points (0.0013 to 0.0019). Why the paper's
are so much larger wasn't investigated.

Unit tests check the pieces by hand
([`optimize/nsga2.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/src/optimize/nsga2.rs)):

- fronts and crowding distances of small sets worked out on paper;
- that crossover spreads children by its authors' distribution, far from a bound and cut at one,
  within five standard errors over 100,000 draws;
- that mutation steps do likewise, cut at each side's bound, also within five standard errors
  over 100,000 draws;
- that crossover's two children come out in either order;
- that children never leave a variable's bounds, nor pile up on them;
- that a failed design, or one breaking a limit, ranks behind every design that keeps them.

ZDT3's five pieces were solved to 40 digits and are checked against the equations that define
their ends ([`benchmark.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/src/optimize/benchmark.rs)).
They agree with pymoo's to its ten digits, except where pymoo prints the second piece's start as
`0.182228780`, a digit short of `0.1822287280`.

## Few evaluations: EGO

CMA-ES and NSGA-II spend hundreds of flights. That's fine when a flight takes a tenth of a
second. It's not when one evaluation is a long Monte Carlo run, or a slow outside program. *EGO*
(efficient global optimization; D. R. Jones, M. Schonlau and W. J. Welch, 1998), a form of
Bayesian optimization, is built for that case. It spends its effort thinking between
evaluations, so it needs only tens of them.

It works like this:

1. It evaluates an *initial design*: points spread evenly over the box the variables' bounds
   make, 10 for each variable. The design is a *Latin hypercube*. Each variable's range is cut into
   as many equal slices as there are points, and each slice gets one point.
2. It fits a *surrogate*: a smooth guess at the model, drawn through every point evaluated so
   far. The surrogate is *kriging* (a Gaussian process). Besides its guess $\hat{y}$ at any point, it
   gives a standard error $s$: zero at the points already evaluated, and growing away from them.
3. It asks where an evaluation is most worth making. The *expected improvement* at a point is
   the average amount by which an evaluation there would beat the best value so far. Outcomes
   that don't beat it count as zero. Expected improvement is large where the guess is low, and
   where the guess is unsure.
4. It evaluates the point of largest expected improvement, refits, and repeats.

Each variable needs a low and a high bound, as for NSGA-II; its start and step aren't used.
By default a run stops after 20 evaluations per variable. [`Ego::with_max_evaluations`] sets
the budget, and [`Ego::with_target`] stops at a good enough value.

[`Ego::with_tolerance_improvement`] stops once no point is expected to gain more than a set
amount. The amount is in the model's units (with a transform, below, in the transformed units).
The tolerance is off by default.

Jones and co-authors stop at a tolerance of 1% of the best value's size. That can end a run well
short of 1% from the minimum. On Hartmann's three-variable function, 8 of 20 runs (seeds 1 to 20)
stopped more than 1% away, the worst 4.7% above the minimum (a reviewer's measurement). Use a
smaller tolerance (the paper suggests 0.1%) where it matters.

A stop at a share of the best value's size never fires for a goal near zero (a miss): there, give
an amount. A model that fails at a design returns $+\infty$; EGO fits it as the worst value so far
and goes on.

A worked example, on Branin's function of two variables: its least value is
$5/(4\pi) \approx 0.397887$, at three points. The initial design takes 20 evaluations, and 30 more
follow. The `1` is the [seed](glossary.md#seed). This is the example on [`Ego`]'s API page, which
runs as a test from seed 1; `tests/ego.rs` runs seeds 1 to 20:

```rust,ignore
use hpr_analysis::optimize::Variable;
use hpr_analysis::optimize::benchmark::global::{BRANIN_MINIMUM, branin};
use hpr_analysis::optimize::ego::Ego;

let variables = vec![
    Variable::new("x0", 2.5, 3.0)?.within(-5.0, 10.0)?,
    Variable::new("x1", 7.5, 3.0)?.within(0.0, 15.0)?,
];
let optimum = Ego::new(variables)?.with_max_evaluations(50)?.minimize(1, branin)?;
assert_eq!(optimum.evaluations, 50);
assert!(optimum.value < 1.01 * BRANIN_MINIMUM);
```

### Transforming the values

The surrogate assumes the model varies about as much everywhere. Some models don't. Hartmann's
six-variable function is nearly flat at values near zero over most of its box, then drops into
narrow wells, the deepest at −3.32237. Fitted to the raw values, the surrogate misjudges how deep
an unexplored well could be, and EGO settles in the second-deepest, a local minimum near −3.20.

Jones and co-authors meet this by fitting the surrogate to a transformation of the values. They
choose the transformation by checking how well the fit predicts points left out of it. They
"typically try the log transformation, $\ln(y)$, or the inverse transformation, $-1/y$" (§3,
p. 468). On their test functions this chose $\ln y$ for Goldstein and Price's function and
$-\ln(-y)$ for Hartmann's six-variable function (§4.2, p. 474). [`Ego::with_transform`] offers
the two log transformations:

- `Transform::Log`, $z = \ln y$, for a model whose values are all positive;
- `Transform::NegativeLog`, $z = -\ln(-y)$, for one whose values are all negative.

Both rise with $y$, so the least $z$ is at the least $y$. The surrogate, its guess and the
expected improvement are all on the $z$ scale, as in the paper. The best point, a target and the
result stay in the model's units.

$-\ln(-y)$ turns $y = -3.32$ into $z = -1.20$, and $y = -0.01$ into $z = 4.6$. It pulls the deep
wells close together and pushes the near-zero plateau far out. So the wells no longer look like
narrow spikes against a flat floor. Jones and co-authors chose it after checking the fit (§4.2) and
give no deeper reason; neither does HPR Sim.

A value outside the transform's range (zero or positive under $-\ln(-y)$) is an error, not
something to fit. The simulator doesn't choose a transform for you: it runs none of the paper's
checks of the fit.

A worked example: Hartmann's six-variable function from seed 10, in 100 evaluations, the initial
design's 60 included. Its second-lowest minimum is −3.20316, a well 3.6% above the deepest one.
With the transform, `tests/ego.rs` prints the run's best value as `-3.30740` on macOS, 0.45% above
the minimum, so it found the deepest well. Without the transform, it prints `-3.20245` for the same
seed, inside the shallower well.

How close the run gets inside the deepest well depends on the computer. The same run ended 1.01%
above the minimum on Linux and 1.47% above it on Windows. That's most likely because a seeded run
magnifies the last-bit differences between the systems' maths libraries; Rust's arithmetic is the
same on all three. So the test in `tests/ego.rs` checks only which well the run ends in, a value
below a threshold, −3.2032. The test accepts any run up to 3.59% above the minimum:

```rust,ignore
use hpr_analysis::optimize::benchmark::global::hartmann6;
use hpr_analysis::optimize::ego::{Ego, Transform};

// `variables`: six, each within [0, 1].
let optimum = Ego::new(variables)?
    .with_max_evaluations(100)?
    .with_transform(Transform::NegativeLog)
    .minimize(10, hartmann6)?;
assert!(optimum.value < -3.2032); // below the second-lowest minimum
```

### Checked against

[`tests/ego.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/tests/ego.rs)
runs EGO from seeds 1 to 20 on two test functions. Branin's has three minima of one value, and
Hartmann's has local minima above its least. The rule is Jones and co-authors' measure of success:
the best value within a tolerance of 1% of the minimum's size. The budget was set from a probe on
seeds 1 to 10 at 40 evaluations, where Branin's worst run missed by 1.03%. At 50, the 20 seeds gave
the gaps below (macOS debug build; print them with
`cargo test -p fusionspace-hpr-analysis --test integration ego:: -- --nocapture`).

| Function | Variables | Minimum (no unit) | Budget | Worst of 20 runs |
|---|--:|--:|---|---|
| Branin | 2 | 0.397887 | 50 evaluations | 0.118% above |
| Hartmann 3 | 3 | −3.86278 | 50 evaluations | 0.124% above |
| Hartmann 6, $-\ln(-y)$ | 6 | −3.32237 | 250 evaluations | 0.289% above |

Branin's minimum is exact. Hartmann's is the value printed to six figures, and the test checks
it by polishing with CMA-ES from the printed point.

Unit tests in
[`optimize/ego.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/src/optimize/ego.rs)
check:

- that the surrogate passes through its points;
- its fit, guess and standard error on three points, against the formulas worked by hand;
- the expected improvement's limits;
- that the initial design fills every slice.

Unlike CMA-ES and NSGA-II, EGO isn't compared with an outside implementation. The minima are
known exactly, which is what the milestone asks for.

Hartmann's six-variable function is held to the same rule with the $-\ln(-y)$ transform, from
seeds 1 to 20. That runs in a program of its own,
[`benches/ego_hartmann6.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/benches/ego_hartmann6.rs)
(`cargo bench -p fusionspace-hpr-analysis --bench ego_hartmann6`).

Every run ended within the rule's 1% limit. The last got there at evaluation 205. The budget of 250
was set from these same runs, with 45 to spare, so treat the 20 of 20 as in-sample. Jones and
co-authors needed 121 evaluations from one run. They began from 65 initial points and used an exact
search for the largest expected improvement.

Without the transform, 14 of the same 20 runs ended at the local minimum near −3.20 after 250
evaluations. They ended 3.6% to 3.7% above the minimum. The 6 that found the deepest well got within
the 1% limit by evaluation 78 in 5 of them, and at 241 in the sixth. So the transform is the more
reliable route, not always the faster one.

The 20 runs take about 3 minutes spread over 10 cores in a release build. CI's tests use a debug
build, about 20 times slower, where they would take hours. So the maintainer's pre-push script,
`scripts/gate.sh`, runs the program whenever a change touches EGO's code (`scripts/gate.sh ego`
runs it alone). CI runs only the one-seed example above, with and without the transform.

The program's numbers are from macOS; the debug and release builds gave the same runs bit for
bit there. Nobody has run the 20 on Linux or Windows. A run there may end further from the
minimum, or even in the shallower well, 3.6% above it. The one-seed example's spread above (0.45% to
1.47%) shows that runs move; it doesn't bound how far.

EGO takes no limits, whole-number variables or noisy outputs yet
([the decision record for EGO](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0142-few-evaluations-by-ego.md);
for the transform, [a second record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0152-hartmann-6-by-egos-log-transform.md)).

## Left out

- A choice is a whole number in a list you order. There's no separate handling for choices with
  no order, beyond putting alike ones next to each other.
- Limits are inequalities only. For an equality $h = 0$, write $\lvert h \rvert - \varepsilon \le 0$ with a small $\varepsilon$.
- NSGA-II takes only continuous variables with two bounds: no choices from a list yet. It
  runs the generations it is given, with no test of when its front has settled.
- EGO is checked on two, three and six variables only. It doesn't choose a transform of the
  values for you (the paper checks the fit to choose one), and offers no $-1/y$. It takes no
  limits, whole-number variables or noisy outputs.
- No optimizing of a Monte Carlo run's statistics, such as the chance of landing within a
  distance.
- No command-line or Python front end yet.

The API reference is
[`hpr_analysis::optimize`](api/hpr_analysis/optimize/index.html).

[`Variable`]: api/hpr_analysis/optimize/struct.Variable.html
[`Variable::integer`]: api/hpr_analysis/optimize/struct.Variable.html#method.integer
[`Evaluation`]: api/hpr_analysis/optimize/struct.Evaluation.html
[`Ego`]: api/hpr_analysis/optimize/ego/struct.Ego.html
[`Ego::with_max_evaluations`]: api/hpr_analysis/optimize/ego/struct.Ego.html#method.with_max_evaluations
[`Ego::with_target`]: api/hpr_analysis/optimize/ego/struct.Ego.html#method.with_target
[`Ego::with_tolerance_improvement`]: api/hpr_analysis/optimize/ego/struct.Ego.html#method.with_tolerance_improvement
[`Ego::with_transform`]: api/hpr_analysis/optimize/ego/struct.Ego.html#method.with_transform
[adr-139]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0139-optimization-constraints-by-debs-feasibility.md
[`Stop`]: api/hpr_analysis/optimize/cmaes/enum.Stop.html
[`Optimum`]: api/hpr_analysis/optimize/cmaes/struct.Optimum.html
[`FlutterPanel`]: api/hpr_sim/flutter/struct.FlutterPanel.html
[`Run`]: api/hpr_analysis/optimize/cmaes/struct.Run.html
[`Cmaes::with_population`]: api/hpr_analysis/optimize/cmaes/struct.Cmaes.html#method.with_population
[`Nsga2`]: api/hpr_analysis/optimize/nsga2/struct.Nsga2.html
[`Goals::constrained`]: api/hpr_analysis/optimize/nsga2/struct.Goals.html#method.constrained
[`Goals::failed`]: api/hpr_analysis/optimize/nsga2/struct.Goals.html#method.failed
[`generational_distance`]: api/hpr_analysis/optimize/nsga2/fn.generational_distance.html
