# Monte Carlo dispersion

Fly a rocket many times with its uncertain inputs scattered, see how far its apogee and landing
spread, and choose each input's scatter.

No two flights of one rocket are the same. The motor burns a little hotter or cooler than its
label, and the rocket weighs a few grams more than the plan. The wind isn't the forecast's.

A [Monte Carlo](glossary.md#monte-carlo) run flies the rocket hundreds or thousands of times. Each
time it draws the uncertain inputs afresh around their planned (nominal) values. The run shows how
far the apogee and the landing spread, and draws the ellipse the landings fall in.

This page runs one, says what each [dispersion](glossary.md#dispersion) does to a flight, and how
to choose the numbers. Its examples need some Rust and follow on from [The builder](the-builder.md).
[`hpr mc`](cli.md#hpr-mc) runs the same from the command line, with no code
([below](#from-the-command-line)), and `hpr.MonteCarlo` from Python
([From Python](#from-python)).

> **How far to trust it.** The spread a run gives is only as good as the uncertainties you give it
> and HPR Sim's flight models. Against real flights' logs those models' apogees miss by more than
> the project's target ([Accuracy](accuracy.md)).
>
> - [`montecarlo.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/src/montecarlo.rs)'s
>   tests pin the sampling (below).
> - The [landing ellipses](#landing-ellipses) are tested against normal spreads with known answers.
> - On 60 logged flights flown with a design file's spreads, the 90% apogee range held the log on 51
>   and the 50% range on 23
>   ([the count](#a-set-that-has-been-counted-against-real-flights)).
> - No landing spread or ellipse has been compared with a real flight.
> - A run leaves out correlations between inputs, distributions other than the
>   [normal](glossary.md#normal-distribution), and the inputs listed under
>   [What is not dispersed](#what-is-not-dispersed).

A run flies what `Flight::builder` sets up, a staged flight's separations included. Events of
your own can't be part of one yet.

Sampling tests check that:

- the same [seed](glossary.md#seed) gives the same run, bit for bit, however many flights it
  has and however many threads fly them;
- a run with no dispersion flies the nominal flight in every sample;
- each dispersion moves its input as the table below says;
- a dispersed motor keeps its [specific impulse](glossary.md#specific-impulse);
- failed flights are counted.

## Running a dispersion

Rust, the command line and Python fly the same flights for the same seed.

### A run of 200 flights

The example program
[`crates/hpr/examples/monte_carlo.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/monte_carlo.rs)
takes the 54 mm (2.1 in) rocket of [The builder](the-builder.md) on a Cesaroni H54
([motor designation](glossary.md#motor-designation) 168H54-10A). It flies at Spaceport America in
a forecast wind of 4 m/s (8.9 mph) from the west, off a rail leaned 5° into the wind. The program
disperses the rocket's mass, its center of mass, its drag, the motor's impulse and burn time, the
wind and the rail. It flies 200 flights. Run it from a copy of the repository with:

```text
cargo run --example monte_carlo -p fusionspace-hpr
```

The heart of it:

```rust,ignore
let launch = Flight::builder(&rocket, &environment, 1.8)
    .inclination_deg(85.0)
    .heading_deg(270.0);
let dispersion = Dispersion {
    dry_mass_sd_fraction: 0.02,              // 2% of the mass without the motor
    cg_sd_m: 0.005,                          // 5 mm
    drag_sd_fraction: 0.05,                  // 5% of the drag coefficient
    impulse_sd_fraction: 0.03,               // 3% of the motor's total impulse
    burn_time_sd_fraction: 0.02,             // 2% of its burn time
    wind_speed_sd_fraction: 0.25,            // 25% of the wind's speed
    wind_heading_sd_rad: 15_f64.to_radians(),
    rail_elevation_sd_rad: 1_f64.to_radians(),
    rail_azimuth_sd_rad: 2_f64.to_radians(),
    ..Dispersion::default()
};
let monte_carlo = MonteCarlo::new(launch.inputs()?, dispersion)?;
let run = monte_carlo.run(2026, 200);          // seed 2026, 200 flights
let apogee = run.apogee()?;                    // the apogees' spread
let landing = run.landing()?;                  // where they landed
let ellipse = landing
    .prediction_ellipse(0.95)?                 // where the next flight lands, 95 times in 100
    .ok_or("too few landings")?;
```

It prints:

<!-- quote: crates/hpr/examples/monte_carlo.output.txt -->
```text
My 54 mm rocket on a 168H54-10A, from a 1.8 m rail at 85°, heading west into a 4 m/s west wind
200 flights, seed 2026: 0 failed
Not yet validated: see the Accuracy page before trusting these numbers.

                       nominal     mean  std dev       5%   median      95%
apogee (m)              1072.0   1078.4     47.6   1000.9   1080.8   1156.5
landing distance (m)     616.4    613.7    190.6    310.7    624.2    919.0
landing east (m)         616.4    581.4    191.7    256.6    589.7    880.6
95/95 upper bounds: apogee 1163 m, landing distance 990 m

Landing ellipses, centered 581 m east and 21 m south of the pad:
                       semi-major  semi-minor  heading  landings inside  at least
50%                         234 m       221 m     143°            48.5%     41.4%
95%                         486 m       459 m     143°            94.5%     89.8%
95%, the next flight        493 m       465 m     143°            95.0%     91.0%

Reached 1,100 m: 34.0% of the flights
  of all such flights, at least 28.4% and at most 40.0%, each at 95%
Apogee with 5% less drag: +29 m; with 5% more: -27 m
```

How to read it:

- **Nominal** is the one flight with every input at its planned value.
- **Landing distance** is how far from the pad the rocket lands, and **landing east** is the
  eastward, downwind, part of it. The nominal flight lands due east, so the two are equal. In the
  run the wind's heading has a standard deviation of 15°, which pushes some flights north or
  south. So the mean landing east is smaller than the mean distance.
- **Std dev** is the [standard deviation](glossary.md#standard-deviation). If the spread is normal,
  about two values in three lie within one standard deviation of the mean. **5%** and **95%** are
  [percentiles](glossary.md#percentile): one flight in twenty went lower than the 5th percentile,
  one in twenty higher than the 95th. So nine flights in ten reached between about 1,000 m
  (3,280 ft) and 1,160 m (3,810 ft).
- **95/95 upper bounds** are what to plan a waiver's ceiling or a field's edge with, not the 95%
  column. The 95% column is this sample's own percentile: from another seed it moves. It sits below
  the true 95th percentile of all such flights more often than not, at 100 flights and at 200 alike.
  The 95/95 bound sits above that true percentile with 95% confidence (Wilks's tolerance bound,
  below). Here it is 1,160 m (3,810 ft) for the apogee, which differs from the column's figure by
  about 7 m (23 ft), and 990 m (3,248 ft) for the landing distance against 919 m (3,015 ft). It
  covers only the scatter the run was given, not the model's own error. [Accuracy](accuracy.md)
  gives the apogee's, against logged flights; the landing distance's hasn't been compared with real
  flights yet. A waiver or a field needs room for that error too. For drift, one part is known: each parachute flies
  one drag coefficient at every speed, which can read every flight's drift short. A flat circular main on the middle of Knacke's
  range, 0.775, drifts 3.5% to 12% farther than the run flies it on long suspension lines, at 15 to 22 ft/s (4.6 to 6.7 m/s). Past
  the bound, allow at least 12% of the drift under the main, not of the bound itself. A canopy on its maker's figure can be further out
  ([which way it errs](physics/recovery.md#which-way-one-drag-coefficient-errs)). The landing distance's bound says how far
  from the pad. The next-flight ellipse below shows where the simulated landings sit against the
  field's boundary, for the range safety officer to judge. Where some of the flights are unstable
  under power, the bounds and the ellipses are marked *not a prediction*, with how many: how high
  and how far a rocket goes once it turns over isn't something HPR Sim can tell. The landing distance's
  bound and the ellipses are marked the same way where some flights had no recovery device open soon
  after apogee.
- **At least**, beside each ellipse, is a lower bound on the share of all such flights it holds,
  at about 95% confidence. The 200 flights' own share, 94.5% for the 95% ellipse, could be luck.
  An ellipse also fits the landings it was drawn from better than the ones to come. So the bound
  counts a landing only if the ellipse of the other 199 holds it.

**The mean isn't the nominal flight.** The mean apogee is above the nominal one, and the two differ
by 6.4 m (21 ft). With 200 flights the mean itself is uncertain by about
$47.6/\sqrt{200} = 3.4\,\mathrm{m}$ (its [standard error](glossary.md#standard-error)). So the
difference is twice the standard error, and chance can account for most of it.

Part of the gap is that the apogee doesn't respond evenly to drag. With 5% less drag it moves up by
29 m (95 ft), and with 5% more it moves down by 27 m (89 ft). So an even spread of drag lifts the
mean apogee by about 1 m (3.3 ft).

**The landing spreads far more than the apogee.** The landing distance's standard deviation is 191 m
(627 ft), about a third of its mean of 614 m (2,014 ft). The apogee's is 48 m (157 ft), a 4%
share of its mean of 1,080 m (3,540 ft). Under the parachute the drift is the wind's speed times the
time in the air, and the wind's speed is the most uncertain input here.

### From the command line

[`hpr mc`](cli.md#hpr-mc) flies any design [`hpr sim`](cli.md#hpr-sim) flies, a staged `.ork`
included. Each dispersion is an option in the units the command line uses elsewhere: degrees for
angles, a fraction for a percentage (`--impulse-sd 0.03` is 3%). It prints the apogee's and the
landing distance's spreads, and when a device opens the opening shock's and opening airspeed's
(after a [separation](glossary.md#separation) with nothing left to burn, the part that keeps the
nose counts too; [`hpr mc`](cli.md#hpr-mc) gives the rule), the landing ellipses below and the failed flights.
Under them, a table spreads the [static margin](glossary.md#stability-margin) on the pad, off the rail
and the least in flight, each rounded down and its standard deviation up, so a margin just short of
a round number never prints as meeting it. `--cg-sd` and `--mass-sd` move it. On a rocket with one fin
set behind another the margin reads high, so a table of its low ends comes first
([A fin set behind another](physics/aero.md#a-fin-set-behind-another)).
`--export runs.csv` writes every flight's draw and outcome, one row a flight. The command's runs
are the library's for the same seed, bit for bit: a test compares them
(`mc_flies_a_public_ork_as_the_library_does`).

```text
hpr mc my-rocket.ork --runs 200 --seed 2026 --wind 4 --wind-from 270 \
  --mass-sd 0.02 --drag-sd 0.05 --impulse-sd 0.03 --wind-sd 0.25 --wind-from-sd 15
```

### From Python

`hpr.MonteCarlo` in the [Python package](python.md#monte-carlo) flies the same run and returns it as
NumPy arrays. Each array is one column of the table `hpr mc --export` writes. Failed flights are
counted, and their figures are NaN. `hpr.MonteCarlo` takes the same fifteen dispersions as `hpr mc`'s
options, named for their units (`impulse_sd_fraction`, `wind_from_sd_deg`).

A test runs both on 40 flights with every input scattered and finds every number equal, bit for bit.
That holds on one platform, with both built in release mode
([`test_a_run_is_hpr_mcs_bit_for_bit`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-py/tests/test_montecarlo.py)).
Landing ellipses aren't in Python yet; NumPy finds them from the landing arrays. `run.spread(name)`
gives a column's spread, and its 5% and 95% percentiles with each failed flight placed past that end
([Failed flights are counted](#failed-flights-are-counted)). A configuration that drops a stage
can't be read from Python yet, so it runs only from Rust and `hpr mc`.

## Landing ellipses

A [landing ellipse](glossary.md#landing-ellipse) is the outline a range safety officer or a
competition asks for. It's an area the rocket lands inside, say, 95 times in 100. The safety code
and the range safety officer decide whether a field is big enough. Drawn on a map, the
*next-flight* ellipse below ([`Scatter::prediction_ellipse`]) shows where the simulated landings
sit against the field's boundary in this wind. How close they come to real landings hasn't been
tested.

Each flight's landing is the landing of one part: the part that keeps the nose, the same part
whose apogee `hpr mc` reports. For a rocket that stays in one piece, that's the whole rocket. After
a powered [separation](glossary.md#separation) it's the [sustainer](glossary.md#sustainer). After a
split with nothing left to burn, it's the forward part with the nose. On a payload rocket that drops
its booster when the booster motor's charge fires, before or after apogee, that's the payload. A
booster's landing, or any other dropped part's, isn't in the ellipses or in the landing distance's
spread. So the ellipse can be smaller than the area all the parts come down in, and sit away from
where a booster lands. When the design can come apart, `hpr mc` heads its landing lines
`where each flight's part that keeps the nose landed; the other parts are left out`, and its JSON's
`landing.separates` is `true`. `--export` writes each dropped part's landing in its own columns:
`part 1 landing east [m]` and the rest in the CSV's header. Python can't fly a rocket that drops a
part yet, so its table has no such columns. An
[ejection](glossary.md#ejection), a piece let go at a joint, is flown only by the Rust library's
`Simulation`. Neither `hpr mc` nor a Monte Carlo run flies one: a `.ork`'s nose cone on a shock cord
comes down with the rest, as one piece under its recovery devices. In the API, [`Run::landing`] takes
each flight's [`FlightSummary::nose_landing`].

The ellipse assumes the landings follow a [normal distribution](glossary.md#normal-distribution).
It's only as good as the run's landings, which carry the flight models' errors and those of the
dispersions you chose. Neither has been compared with real flights yet.

The simulator draws the ellipse from the run's landing points ([`Run::landing`], then
[`Scatter::ellipse`]) in three steps. Its *semi-major* and *semi-minor* axes are its half-lengths
along its long and short directions.

1. The center is the landings' mean: here 581 m (1,906 ft) east and 21 m (69 ft) south of the
   pad.
2. The axes come from the landings' [covariance](glossary.md#covariance). It gives the direction
   they spread most, the *major axis*, and the direction across it, the *minor axis*, with a
   standard deviation along each. Here the landings' standard deviations are about 199 m (653 ft)
   and 188 m (617 ft). The spread is nearly round: the wind's uncertain heading (a chosen spread of
   15°) spreads the landings sideways about as much as its uncertain speed (a chosen spread of 25%)
   spreads them downwind.
3. The size is how many standard deviations, $k$, the ellipse reaches along each axis. If the
   landings follow a two-dimensional [normal distribution](glossary.md#normal-distribution), that
   ellipse holds the share

   $$
   p = 1 - \exp(-k^2/2)
   $$

   of them. So the ellipse of level $p$ has

   $$
   k = \sqrt{-2 \ln(1 - p)}
   $$


   | Chosen level $p$ | Scale factor $k$ |
   |--:|--:|
   | 50% | 1.177 |
   | 90% | 2.146 |
   | 95% | 2.448 |
   | 99% | 3.035 |

   Take the 95% ellipse, for example. Its semi-axes for these landings are 486 m (1,594 ft) and
   459 m (1,506 ft), $k = 2.448$ times those standard deviations.

In two dimensions it takes more standard deviations than in one to hold a share such as 95%: 2.448
against 1.960.
That's because a landing can stray in two directions at once.

**Heading** is the major axis's direction, clockwise from north, between 0° and 180°. Here the
heading is 143°, running from north-west to south-east. With axes this close to equal the heading
means little: a few landings more or less could turn it a long way. A circle has no heading; the
simulator then reports 90°, east.

**The next flight.** The mean and covariance of 200 flights are only estimates. So an ellipse
drawn from them holds a little less than its level of the flights still to come. For normal
landings [`Scatter::prediction_ellipse`] allows for that exactly. For others it doesn't. On landings
along an arc, or from a scattered wind cut off at calm, it can hold less than its level. The landing distance's 95/95 upper bound takes no shape for granted, so it holds along an
arc too ([how it is chosen](#failed-flights-are-counted)).

The next-flight ellipse's $k$ comes from Hotelling's $T^2$ distribution, which accounts for the
mean and the spread both being estimated from the same flights. For $n$ landings:

$$
k^2 = \frac{n^2 - 1}{n}\left[(1 - p)^{-2/(n - 2)} - 1\right]
$$

With 200 landings the next-flight ellipse's axes are 1.3% longer: 493 m (1,617 ft) against 486 m
(1,594 ft). With 10 they would be 36% longer.

Read the other way, the same formula gives the share of the next flight a plain ellipse holds
([`ellipse::prediction_level`]). From 10 landings, the ellipse drawn for a share of 95% holds a
share of 84.9% of the next flight, were the landings normal; from 100 landings, a share of 94.2%.
With 3 to 49 landings, `hpr mc` prints that share for each plain ellipse under its table and points
to the next-flight row ([`hpr mc`](cli.md#hpr-mc)). For a range call, use the next-flight row.
Each of these shares is of the flights that land. When some of a run's flights failed or ran out of
time before the ground, `hpr mc` says so under the table, at any count.

**Landings inside** counts the run's landings each ellipse really holds
([`Scatter::share_inside`]). Here the shares are 48.5%, 94.5% and 95.0%. Those are within the
[standard error](glossary.md#standard-error) of a share $p$ from a run of 200, $\sqrt{p(1 - p)/200}$:
about 3.5 percentage points at 50%, 1.5 at 95%. So the landings are consistent with a normal
spread, though that doesn't prove it.

With few landings the shares run high, because the ellipse is fitted to the same points. With three
landings, for example, even the 50% ellipse holds all three. If the share is far from the level in a
run of hundreds of flights, the landings aren't normal. An uncertain wind heading in a strong wind
spreads them along an arc, and an ellipse is then the wrong shape. Look at the points
([`Scatter::points`]).

The bound beside the share allows for the ellipse being fitted to the landings it counts.
[`Scatter::share_inside_own`] counts a landing as inside only if the ellipse drawn from the others
holds it. A test on made-up normal landings, 3 to 100 of them, holds the bound to lie above the
ellipse's true share in under 6.8% of runs, where a 95% bound should in 5%. No test covers landings
that aren't normal. Counting each landing against the ellipse it helped draw does worse. For the 95%
ellipse that bound lies above the true share in at least 40% of runs of 3 landings and 10% of runs
of 10. For an ellipse you drew before
the run, [`Scatter::share_inside`]'s own bound is the right one.

A failed flight has no landing. It counts as outside for the share's `low` and `low_bound`, and
inside for its `high` and `high_bound`
([Failed flights are counted](#failed-flights-are-counted)).

> **How far to trust it.** The ellipse math is tested against normal spreads whose answers are
> known exactly
> ([`ellipse.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-analysis/src/ellipse.rs)'s
> tests):
>
> - The scale matches the NIST/SEMATECH handbook's chi-square table and its closed form.
> - The axes and heading of turned, stretched covariances come back to 1e-14.
> - Integrating a normal density over its ellipse gives the level to 1e-12.
> - 100,000 random points drawn from a known normal spread give back its covariance, and land inside
>   each ellipse at its level, within five standard errors.
> - A new point lands inside the next-flight ellipse of 3, 5 or 20 others at its level, within
>   five standard errors. It lands inside the plain ellipse visibly less often, at the share
>   `prediction_level` gives, within five standard errors.

The tests can catch a wrong ellipse. Take a spread 200 m (656 ft) long and 30 m (98 ft) wide,
one standard deviation each way. Its 95% ellipse, turned 5.7° (0.1 rad) off the spread's axes, holds a
share of 90.6%, and the test pins that.

## What each dispersion does

Each dispersion is a standard deviation: zero, the default, leaves its input at the nominal value.
For each flight the simulator draws a standard normal number $z$ (mean 0, standard deviation 1) for
each input. It moves the input by $\sigma z$, with $\sigma$ the standard deviation you gave. A
rocket of more than one stage gets a draw for each stage, whether its stages fly together or
separate. So its whole mass spreads by less than the figure you give: two stages of equal mass,
each at 10%, scatter together by 7.1%. If one error is behind both, such as a scale that reads
high, give a larger figure. Each motor, each parachute and each fin gets its own draw.

| Field | What each flight flies |
|---|---|
| `dry_mass_sd_fraction` | Each stage's mass without motors times $1 + \sigma z$. Its moments of inertia scale with it. |
| `cg_sd_m` | Each stage's [center of mass](glossary.md#center-of-gravity-cg) moved $\sigma z$ meters towards the tail (towards the nose when negative). The example's 5 mm (0.20 in) suits a balance point you measured. A design file's own center of mass errs more: on 13 public designs whose builders measured it, the file's sat a median 0.23 [caliber](glossary.md#caliber), 30 mm (1.2 in), from the measured one, a standard deviation of 0.40 caliber ([the note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/cg-known-to.md#4-the-design-file-against-the-balance-point-13-pairs)). |
| `drag_sd_fraction` | The rocket's zero-lift [drag coefficient](glossary.md#drag-coefficient) times $1 + \sigma z$, whether HPR Sim's own, a drag table's or a [drag model's](custom-models.md). |
| `impulse_sd_fraction` | Each motor's thrust and propellant mass, both times $1 + \sigma z$. Its [total impulse](glossary.md#total-impulse) changes and its specific impulse doesn't, as for a motor that holds a little more or less of the same propellant. |
| `burn_time_sd_fraction` | Each motor's thrust curve stretched in time by $1 + \sigma z$ and its thrust divided by the same: a longer, softer burn of the same impulse. |
| `ejection_delay_sd_s` | Each motor's [ejection delay](glossary.md#ejection-delay) plus $\sigma z$ seconds, never below zero. |
| `wind_speed_sd_fraction` | The wind at every height times $1 + \sigma z$, never below calm. A calm forecast stays calm. |
| `wind_heading_sd_rad` | The wind at every height turned $\sigma z$ clockwise: the forecast's direction, give or take. |
| `rail_elevation_sd_rad` | The rail's angle above the horizon plus $\sigma z$. Past vertical, it leans the other way. |
| `rail_azimuth_sd_rad` | The rail's heading plus $\sigma z$, clockwise. |
| `deployment_lag_sd_s` | Each recovery device's lag after its trigger plus $\sigma z$ seconds, never below zero. So on a device with no lag, half the flights keep none, and the mean lag is $0.4\,\sigma$, not zero. A part's [tumble](glossary.md#tumble-recovery), which the simulator adds to a separated part with no device open, starts at the split and has no lag to scatter. |
| `cg_lateral_sd_m` | Each stage's center of mass moved off the axis, without its motors: $\sigma z$ meters along each of the body's two cross axes, with a draw for each ([A rocket built a little off](physics/asymmetries.md)). |
| `thrust_tilt_sd_rad` | Each motor's thrust tilted about its nozzle, by $\sigma z$ toward each cross axis. |
| `thrust_offset_sd_m` | Each motor's thrust line moved $\sigma z$ meters along each cross axis. |
| `fin_incidence_sd_rad` | Each fin turned $\sigma z$ from the angle the design sets it at. |

Six cases need a word:

- A draw that makes an input impossible fails that flight. With a mass spread such as 60%, a draw of
  $z$ below $-1/0.6 = -1.67$ gives a negative mass; a rail drawn below the horizon is another. That
  flight is kept in the run as failed, with its reason, and counted (next section). The two delays
  and the wind's speed are the exceptions. A charge can't fire before its event and a wind can't
  blow at less than calm, so a draw below zero is flown as zero.
- A dispersion can be given and change nothing. A run catches five such options. A wind that is calm
  at every height stays calm when it's scaled or turned. So in still air the wind's speed and
  direction scatter nothing. A flight reads a motor's [ejection delay](glossary.md#ejection-delay)
  only where a recovery device or a separation fires on it. So the delay scatters nothing if no
  device or separation fires on a motor's timed delay, as with a plugged motor, which has none. With no
  recovery device that deploys, there is no lag to scatter. And with no flat fins on the airframe,
  there is no fin angle to scatter. `hpr mc` warns of each such option and
  leaves it off its `scattered, one standard deviation each:` line. Its JSON keeps the option in
  `dispersion`, as given, and lists it in `idle_options`. Python's `MonteCarlo` issues a
  `UserWarning` for each. Other cases go uncaught, such as a lag on a device whose trigger never
  fires. A wind of your own, such as a Python wind function, is never taken as calm. So its
  scatters are never called idle, even if it returns zero everywhere.
- A [cluster](glossary.md#cluster) is one draw of impulse and burn time. The simulator holds a
  cluster as one motor in a mount with several tubes, so all its motors get the same. Each of its
  motors still gets a thrust tilt and offset of its own.
- A vertical rail leans along one line. The elevation is dispersed in the plane of the rail's
  heading. So on a vertical rail with only its elevation dispersed, every flight leans towards or
  away from that heading, never sideways. RocketPy disperses its rail the same way, an inclination
  and a heading (`rocketpy/stochastic/stochastic_flight.py:21-24`, version 1.13.0). A heading
  spread of a few degrees turns that line by as little. At 5° the leans across it are 11 times
  smaller than those along it, so in calm air the landing ellipse is thin too. For leans as large
  in every direction, give the heading a standard deviation of 90°.
- Every flight of a staged run separates where the nominal one does. It separates at the same
  event, or at the same time for a split the file times in seconds. A split timed by a burnout
  follows the dispersed burn; one timed in seconds doesn't. If a booster still burns at a split
  timed in seconds, the flight stops with its error and counts as failed. The exception is a split
  that may drop a burning motor, as OpenRocket's first burnout of a stage does
  ([the decision record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0172-a-stage-s-first-burnout.md)).
  Such a stage holds motors in more than one mount, each with a burn time of its own in every
  flight. The split comes at the burnout of whichever mount burns out first in the nominal flight. Under
  power, with a motor above still to burn, it drops any other still burning, with the thrust that one had
  left. Such a flight's apogee reads low if the real split waits for the last burnout. An apogee that reads low is the risky side for a waiver, so a note
  in `hpr mc` and beside `hpr sim`'s ranges says that a flight may drop one. With no motor above still
  to burn, a flight whose other motor burns on stops with its error and counts as failed. `--delay-sd`
  moves a booster's ejection charge, and the parachute it fires, but not a split the file times in
  seconds.
- A part dropped on the way up needs its device open. After a split with nothing left to burn, each
  part flies as a point with only its open devices' drag. A part whose device fired by the split but
  waits out a dispersed lag would climb through the lag with no drag. So the simulator refuses that
  flight, and it counts as failed.

## How a run behaves

### Failed flights are counted

A run never drops a flight. [`Run::failed`] lists those that failed, saying whether the draw made
an impossible input or the flight refused it. A spread like [`Run::apogee`] counts every flight
tried: `attempted()` is the run's size, `count()` the flights that gave a value, and `missing()`
the rest. Its mean and percentiles are over the flights that gave a value, so many failures can
bias them: check `missing()` first.

How much a failure can move a percentile has a bound. If every failed flight had gone past one end,
the 95th percentile of all the flights tried is the percentile of the flown ones with the failed
ones counted as infinitely high. The percentile is the straight-line rule NumPy uses by default:
with $n$ values sorted, the $p$ percentile sits at position $h = (n - 1)p$, counted from 0.

Say 100 flights are tried and 2 fail. The 95th percentile of all 100 sits at position
$h = 99 \times 0.95 = 94.05$. With the 2 failures placed last, positions 94 and 95 are the 95th and
96th smallest flown values, so it lies $94.05 - 94 = 0.05$ of the way from one to the other. Over
the 98 flown flights alone it sits at $97 \times 0.95 = 92.15$, which is $94.05 - 92.15 = 1.9$
places lower. With 5 or more of the 100 failed, position 95 is a failed flight, and the answer can't
be bounded.

`hpr mc` prints both ends whenever a flight has no value ([its output](cli.md#hpr-mc)), and
Python's `MonteCarlo.spread` gives the same numbers. From Rust,
`quantile_counting_missing(0.95, MissingEnd::Above)` gives the 95th percentile's worst case, and
`MissingEnd::Below` the 5th's; too many failures give [`CountedQuantile::Unbounded`].

A share such as "reached at least 1,100 m (3,609 ft)" comes from `share_at_least(1100.0)` as four
numbers. Two are the run's own:

- `low` counts a failed flight as not reaching it;
- `high` counts it as reaching it.

With no failures those two are equal. But a run is a sample, and the share of all such flights
could be higher or lower than the sample's. So the other two bound it, each at 95% confidence:

- `low_bound`, the one-sided Clopper-Pearson lower bound (C. J. Clopper and E. S. Pearson,
  *Biometrika* 26(4), 404–413, 1934) on the flights that reached it, a failed
  flight counted as not reaching it;
- `high_bound`, the upper bound, a failed flight counted as reaching it.

In the example 68 of 200 flights reached at least 1,100 m (3,609 ft): 34.0%, and the share of all
such flights lies between 28.4% and 40.0%. A count of zero isn't "never": none of 100 still allows
up to 3.0% (1 − 0.05^(1/100) = 2.95%, the rule of three's 3/100 in exact form). That is how `hpr mc`
gives each envelope flag. A flag raised on 1 of 100 flights, with 3 more failed, is at most 9.0%:
each failed flight is counted as one that may have raised it. A flag no flight raised is listed with
its bound too.

**The 95/95 bound** (`upper_95_95()`) is Wilks's one-sided tolerance bound. It is the m-th
largest of the n flights, with m the largest order for which at least m of n flights lie above
the true 95th percentile with 95% confidence: the chance that a binomial count of n at 5% is at
least m is 0.95 or more. At 100 flights m is 2, the second largest; at 200 it is 5; at 59 it is
1, the largest; and below 59 flights there is none (S. S. Wilks, *Annals of Mathematical
Statistics* 12(1), 91–96, 1941). A failed flight is counted above every value, the worst case for
an upper bound, so with m or more failures it is unbounded. For a normal spread at 100 flights,
the second largest sits about 2.15 standard deviations above the mean on average, against 1.645
for the true 95th percentile. `lower_95_95()` is the same from the other end, the m-th smallest, with
a failed flight counted below every value. It is the one for a stability margin, whose low side is the
unsafe one.

<a id="known-issues-are-counted"></a>**The simulator's known errors are counted the same way.** The nominal flight meets some of its
[known issues](VALIDATION.md#operating-envelope), and a scattered flight can meet others. Take the test design built on a 54 mm (2.1 in) body tube, flown on an I200W. Its nominal top speed is
Mach 0.974. With its impulse scattered 5%, 5 of 24 flights pass Mach 1, and only those 5 meet the
issues of the drag faster than sound. At 95% confidence, up to 39.0% of all such flights may
(the test `mc_counts_each_known_issue_over_its_flights`). So `hpr mc` and Python's `run.issue_counts` give each issue
with how many flights meet it, whether the nominal one does, and the same bound. In Rust, `hpr::issue_counts::IssueTally` flies the run and counts
them.

### The same seed, the same run

Every number a flight draws comes from its own stream of random numbers. The stream is picked out
by the run's seed, the flight's number in the run and the input it's for. So:

- flight 37 of a run is the same flight in a run of 100 or of 10,000;
- a run flown on one thread or on twelve is the same, bit for bit (with the `parallel` feature,
  [`run_parallel`]);
- turning a dispersion on or off doesn't change what the other inputs draw.

To fly on several threads, turn on the `parallel` feature where your program depends on the `hpr`
library. [Using it from your own program](api.md#using-it-from-your-own-program) describes how.
Then call `run_parallel` instead of `run`:

```toml
[dependencies]
fusionspace-hpr = { git = "https://github.com/nrdptel/fusionspace-eridanus", rev = "<commit>", features = ["parallel"] }
```

On another platform (operating system and processor) a draw can differ in its last binary digit,
because the normal numbers use the platform's logarithm. A run then agrees to many digits, not to
the bit.
[The decision record on Monte Carlo dispersion](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0134-monte-carlo-dispersion-independent-normals-one.md)
sets out the draws.

### How long a run takes

On the development machine, an Apple M5 with 10 cores, these are the times for 10,000 flights of
a Level 2 rocket. That's a rocket on a J, K or L [impulse class](glossary.md#impulse-class) motor.
Each flight runs from ignition to the ground, under a drogue and a main. The figures are the
newest recorded, from October 2026:

| rocket | peak Mach | 10,000 flights, 10 threads | one flight, one thread |
|---|--:|--:|--:|
| Valetudo, one of RocketPy's examples: 9.7 kg on a K400C | 0.3 to 0.4 | 2.36 to 2.38 s | 1.65 ms |
| a 66 mm (2.6 in) rocket with a 54 mm motor mount on a K940 | 1.6 to 2.0 | 7.18 to 7.33 s | 4.86 ms |

The 10,000 flights were timed in two runs on October 20, 2026, after a change that made each
flight faster. Each range spans the two runs. One flight alone was last recorded on October 15,
before that change, so those times err slow.

No flight failed. These are release builds, with optimization on: add `--release` to
`cargo run`, or build your program with it. A debug build, what plain `cargo run` gives, is
many times slower. To time it on your own machine, from a copy of the repository:

```text
cargo bench -p fusionspace-hpr --features parallel --bench ten_thousand
```

It takes about a minute. Its output, the before-and-after numbers and where the time goes are
on [Performance](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/perf.md). Other machines
haven't been timed.

A rocket that passes Mach 1.2 flies on a supersonic table. The table holds the body's lift and
center of pressure by the shock-expansion method
([The body faster than sound in a flight](physics/aero.md#the-body-faster-than-sound-in-a-flight)).
They're worked out once at every 0.05 Mach and then looked up. Building the table takes about a
fifth of a second for the rocket above.

A dispersion changes the rocket's masses, its motor, the weather, a scale on its drag and its small
build errors, never its drawn shape. So the flights of a run share the nominal flight's table: the run builds it once. Each
flight also reuses the nominal rocket's layout, its parts placed and weighed. Every flight flies
exactly as it would alone, bit for bit. A unit test holds a supersonic flight to that, on one, two
and five threads (`samples_share_the_nominal_table_and_fly_as_alone`).

Before this speed-up ([sharing the table](decisions-and-roadmap.md#m6-1d), October 2026), each
flight built its own table. The supersonic run above then took 264 s. To fly draws of your own, as a
[sensitivity analysis](sensitivity.md) does, use `monte_carlo.fly(&draw)`, which shares the work.
Flying a draw's inputs yourself, `monte_carlo.inputs(&draw)?.fly()`, builds its own table and
layout.

A two-stage rocket's sustainer, built when the stages separate, still builds its own table in every
flight. Issue [#285](https://github.com/nrdptel/fusionspace-eridanus/issues/285) is about making
each flight itself faster.

The times say nothing about how accurate a Mach 2 flight is. The fastest public flight HPR Sim is
compared on reaches Mach 1.15, and that's against OpenRocket, not a log
([The body faster than sound in a flight](physics/aero.md#the-body-faster-than-sound-in-a-flight)).

## Choosing the numbers

The spread a run gives is the spread you put in. Some places to start:

- **Motor impulse** has its limit in NFPA 1125, the code commercial motors are certified to
  (§8.1.7 and §8.2.7). Over a motor type's certification firings, the "standard deviation of the
  total impulse data shall be no greater than 6.7 percent of the mean". Four National Association
  of Rocketry (NAR) certification reports measured 1.3% to 3.1%: an Estes C6 (2.0%), D12 (3.1%),
  E12 (1.28%) and an AeroTech G80 (2.3%). The G80's report is hosted on
  [ThrustCurve.org](https://www.thrustcurve.org/motors/cert/60c63bfcb5bc370004713e8f/G80-20071207.pdf).
  So 2% to 3% is a fair guess, and 6.7% the most the code allows.
- **Ejection delay.** The code lets a measured delay differ from its label by "1.5 seconds or
  20 percent (whichever is greater, but not to exceed 3 seconds)". The E12 and G80 reports'
  firings of one delay scatter by 0.2 to 0.9 s. Those are firings on a test stand; in flight,
  delays scatter wider. On 30 logged flights, 12 motor types from a C6 to a J270W, the delay
  timed from each log's accelerometer had a standard deviation of 1.03 s about its label, and
  0.49 s within one motor type ([the delays read from flight logs](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/delay-offset-in-flight-logs.md)). A spread fitted to
  the stand's firings held 21 or 22 of the 30 inside its 90% interval, 70% to 73%
  ([motor delay spread](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/motor-delay-spread.md#7-a-delay-distribution-a-monte-carlo-could-fly-inference), §7). Of the 30, 26 were model motors, so the figure says
  little of high power. A `--delay-sd` taken from the stand is too narrow for flights, and puts too
  few of them at a fast deployment. About 1 s matches the spread of those 30 flights about their
  labels; about 0.5 s is the spread within one motor type, about that type's own average in
  flight. A delay's average can sit more than a second from
  its label: the G80's 7 s delay averaged 5.88 s. A dispersion is about the nominal value, so give
  the delay you expect, not only the one printed on the motor. `hpr mc` scatters the delay only
  when you give `--delay-sd`.
- **Burn time.** The code sets no limit of its own. The four reports disagree: the E12's and G80's
  burn times scatter by 1.5% and 1.8%, the older C6's and D12's by 17% and 18%. Why isn't recorded;
  the older sheets may time the burn differently. Start from a few percent for a composite motor,
  and try a larger value to see whether it matters to your flight.
- **Mass, center of mass and drag** depend on how well you know your rocket. A rocket weighed
  ready to fly needs a smaller mass dispersion than one weighed on paper. Drag is usually the least
  certain of the three: [Accuracy](accuracy.md) shows how far HPR Sim's drag sits from other
  programs' and from wind-tunnel data.
- **Build errors** have [a table of their own](#build-errors), below.
- **Wind** depends on the forecast, its age and the hour. A [sounding](glossary.md#sounding) of the
  day, or a forecast's spread between models, is a better guide than a guess.

The NFPA wording is the 2019 edition's. It's quoted in the public first-draft documents of the
code's next revision
([public inputs 4 and 5](https://docinfofiles.nfpa.org/files/AboutTheCodes/1125/1125_A2021_PYR_AAA_FD_PIResponses.pdf)).
The draft's first revisions, FR-7 and FR-8, keep both sentences
([`1125_A2021_PYR_AAA_FD_FRStatements.pdf`](https://docinfofiles.nfpa.org/files/AboutTheCodes/1125/1125_A2021_PYR_AAA_FD_FRStatements.pdf)).
The edition in force today hasn't been checked.

### A set that has been counted against real flights

One set of numbers has been checked against logs. It's for a rocket known only by its design file
and its motor's published curve, with nothing weighed or measured:

| input | chosen standard deviation | `hpr mc` option |
|---|---:|---|
| mass without motors | 10.75% | `--mass-sd 0.1075` |
| drag coefficient | 16.3% | `--drag-sd 0.163` |
| total impulse | 3.56% | `--impulse-sd 0.0356` |
| burn time | 9.2% | `--burn-time-sd 0.092` |
| rail's tilt | 1° | `--inclination-sd 1` |
| rail's heading | 5° | `--heading-sd 5` |

Each comes from a published figure
([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/apogee-ranges.md)
names each source, and the wider figures it didn't take). The impulse and burn-time figures are
wider than the starting points above on purpose. Those starting points come from certification
reports, each of motors fired together: the impulse's from all four, the burn time's from the two
newer ones. The table's figures are for a motor bought
later than the one its file was measured on: the same motor types tested a second time, years
apart where the dates are known.

With these, on 60 logged flights, a run's 90% apogee range held the log on 51 and its 50% range on
23. The 50% range held under half, but 60 flights can't tell its share from 50%, nor from 27%. The
90% range's share can't be told from 90%, nor from 74%. But both sit too high. A right 90% range has
3 flights below it and 3 above, and this one had 8 below and 1 above. Flights of one design miss alike, so that is less sure than 60 separate flights
would make it ([#1814](https://github.com/nrdptel/fusionspace-eridanus/issues/1814)). On those 60 flights HPR Sim's apogees from a design file run above the logs on average,
and a run scatters its inputs about the file's values
([how often the ranges hold](accuracy.md#how-often-the-apogee-ranges-hold-the-logs)).

Two commands fly this set. `hpr sim` flies it after its own flight and prints both ranges under
its apogee, each with its count, unless it's told not to or the run can't give both
([the apogee's ranges](cli.md#the-apogees-ranges)). Its `--plot` draws them as a band. `hpr mc`
with the six options and `--runs 1000` flies the same 1,000 flights on its default seed. Its `5%`
and `95%` rows give the 90% range's edges before rounding, if every flight reaches an apogee, none is
unstable under power and none lights a motor after its apogee. `hpr mc` rounds to the nearest tenth
of a meter and the nearest foot, where `hpr sim` rounds outward. It doesn't print the 50% range's edges.

The count isn't quite the run either command gives you. It flew each rocket with nothing
deployed, in the day's wind and air with no spread on either, 1,000 flights a run, and took the
apogee as the height climbed. Your run is of the flight you typed, with its recovery, its air
and its wind as you gave them; only the six inputs are scattered. A charge that fires before
apogee, or the standard atmosphere on a warm day, is in your ranges and wasn't in the count.

A scattered flight can reach no apogee: a rocket heavy for its motor may never leave the pad. Such a
flight has no height to rank. `hpr sim`'s ranges count it beyond both ends, so each end is as far
out as those flights could have put it, and it prints how many there were. `hpr mc` gives the same
two edges as its `5%, at worst` and `95%, at worst` rows, not as its plain `5%` and `95%`. It says
how many of the flights had an apogee, how many stopped with an error and how many never left the
rail. Past about 1 such flight in 20, an edge of the 90% range falls on one of them, and `hpr sim`
gives no ranges and says why. None of the count's 60,000 flights was one. `hpr sim` counts two more
kinds so, which `hpr mc` ranks: [a flight unstable under power, and one that lit a motor after its
apogee](cli.md#the-apogees-ranges).

So these numbers are a place to start for a rocket you haven't weighed. On those 60 flights the
log ended below the middle of its run more often than above it. No count covers a run on tighter
spreads yet.

### What is not dispersed

- Inputs are independent: a heavier rocket isn't also draggier.
- Every dispersion is normal; there are no uniform or skewed ones.
- Moving a stage's center of mass keeps its inertia about the center.
- A bent airframe, a loose coupler and a cant shared by a whole fin set aren't scattered. Each fin's
  angle is drawn on its own.
- The drag dispersion scales the zero-lift drag only, not the [normal force](glossary.md#normal-force)
  or the moments; a recovery device's drag isn't dispersed.
- A stretched thrust curve keeps its shape.
- The atmosphere's temperature and pressure, a motor's ignition time, a separation's trigger or
  time, and events of your own.

### Build errors

No hobby maker we searched publishes a size for any of these errors, so every size here is an assumption, not a measurement. The notes
linked hold larger errors too: the high ends are not limits.

The option for each row of the table below:

- `--thrust-tilt-sd`: the thrust's tilt
- `--thrust-offset-sd`: the thrust's offset
- `--cg-lateral-sd`: the center of gravity, off the axis
- `--fin-angle-sd`: each fin's angle

| scatter | assumed spread to start with | high end of the setting | estimated from |
|---|---|---|---|
| thrust's tilt | a tilt of 0.1° | a tilt of 0.5° | tolerances and a few reported motor tests ([the thrust line's note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hobby-thrust-misalignment.md)) |
| thrust's offset | leave it out | leave it out | the tilt above already stands for the whole thrust-line error |
| center of gravity | 0.0003 m (0.001 ft) | 0.0005 m (0.0016 ft) | tolerances ([the center of gravity's note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/lateral-cg-offset.md)) |
| each fin's angle | leave it out | an assumed 0.7° | the roll of 42 logged rockets ([the roll note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/roll-rate-as-flown.md)) |

- **Thrust line.** A hobby motor's thrust is plausibly tilted 0.1° to 1.5° off its axis, so `--thrust-tilt-sd 0.1` is
  a careful builder's rocket.
- **Center of gravity.** Beyond what a design draws, such as its rail buttons, a typical build sits
  0.47 mm (0.019 in) off at 54 mm (2.1 in) across and 0.66 mm (0.026 in) at 98 mm (3.9 in). Those are root
  mean square sizes. The option takes one axis's spread, which is smaller by √2: 0.0003 m (0.001 ft) to
  0.0005 m (0.0016 ft).
- **Fins.** Those rockets' logged roll fits a cant of 0.38° (root mean square) averaged over the fins. If
  each fin erred alone, the assumed spread of one fin's angle would be near 0.7°, the high end. If a jig
  set them all, most of it is a shared cant and one fin's own error is far less.

A spin spreads a crooked motor's push round, so scattered fins can *shrink* the landings' spread. For a
landing area, run once without them and once at the high end, and take the larger.

## What comes next

The run gives each flight's whole [`FlightSummary`](api/hpr_sim/metrics/struct.FlightSummary.html),
so any number a flight reports can be spread with `run.distribution(...)`, as the example does for
the landing. To find which input moves the apogee most, see
[Sensitivity analysis](sensitivity.md).

The API reference is [`hpr_analysis::montecarlo`](api/hpr_analysis/montecarlo/index.html),
[`hpr_analysis::statistics`](api/hpr_analysis/statistics/index.html) and
[`hpr_analysis::ellipse`](api/hpr_analysis/ellipse/index.html).

[`Run::failed`]: api/hpr_analysis/montecarlo/struct.Run.html#method.failed
[`CountedQuantile::Unbounded`]: api/hpr_analysis/statistics/enum.CountedQuantile.html#variant.Unbounded
[`Run::apogee`]: api/hpr_analysis/montecarlo/struct.Run.html#method.apogee
[`run_parallel`]: api/hpr_analysis/montecarlo/struct.MonteCarlo.html#method.run_parallel
[`Run::landing`]: api/hpr_analysis/montecarlo/struct.Run.html#method.landing
[`FlightSummary::nose_landing`]: api/hpr_sim/metrics/struct.FlightSummary.html#method.nose_landing
[`Scatter::ellipse`]: api/hpr_analysis/ellipse/struct.Scatter.html#method.ellipse
[`Scatter::prediction_ellipse`]: api/hpr_analysis/ellipse/struct.Scatter.html#method.prediction_ellipse
[`Scatter::share_inside`]: api/hpr_analysis/ellipse/struct.Scatter.html#method.share_inside
[`Scatter::share_inside_own`]: api/hpr_analysis/ellipse/struct.Scatter.html#method.share_inside_own
[`Scatter::points`]: api/hpr_analysis/ellipse/struct.Scatter.html#method.points
[`ellipse::prediction_level`]: api/hpr_analysis/ellipse/fn.prediction_level.html
