# The least-squares fit

See how the library fits a flight's [log](../glossary.md#flight-log) to a simulation for drag,
impulse, wind and mass, and where the fit fails its tests.

## In short

- **What it models:** the simulator's inputs are changed until the simulated flight passes through
  the log's samples up to apogee, read the way the log's sensor reads it. It fits a scale on the
  drag and one on the impulse. It fits a constant wind in two components, and the mass within what
  the weighing says. Each comes back with a 90% interval.
- **Sources:** Levenberg-Marquardt as in *Numerical Recipes*; the widening for correlated residuals
  from Wilks; the wind's growth with height from IEC 61400-1 ([Sources](#sources)). The test of an
  interval is [ADR-257's][adr-257].
- **How well it is validated:** use the least-squares intervals. Two of their 10 tests fail, and
  3 of the Bayesian option's 10. Both are tested only on
  [synthetic flights](synthetic-flights.md), and only as a whole. By least squares, each
  parameter's interval is tested on two sets of test flights
  ([the sets](synthetic-flights.md#the-sets)). A truth is the value a test flight was flown with.
  On set B the drag scale's interval misses on the low side: 75 of 1,000 truths lie below it,
  where the test passes at 74 or fewer. There the fitted drag reads high, so a
  flight predicted with it would come out low. It's a recorded gap
  ([ADR-368, the gap recorded and not fitted away][adr-368];
  [issue #1108](https://github.com/nrdptel/fusionspace-eridanus/issues/1108)). On set A the interval on
  the wind toward the east misses on the low side too: 106 of 1,500 truths lie below it, where the
  test passes at 104 or fewer. So the real wind can be further toward the west than that interval
  says. It's the second recorded gap ([ADR-495, the wind's gap][adr-495];
  [issue #2297](https://github.com/nrdptel/fusionspace-eridanus/issues/2297)). Every other interval
  passes on both sets. Set A flies the
  simulator's own model; set B flies a deliberately different one. On set B a truth is the fit to
  the same flight with no noise, for all but the mass. The wind passes only on logs with a track, the log's latitude and longitude. Choices in the model were made after seeing those two sets; the intervals' sizes come
  from a third. An interval holds 90% over a set, not on each design or flight
  ([How well it holds](#how-well-it-holds)). No real flight has checked its intervals
  ([evidence row G38](../evidence.md#g38)). On a real flight, the model's own errors go into the
  scales with nothing to say so. The Bayesian option draws the unknowns' possible values at random rather than
  reading the curvature at the answer. Its intervals pass 7 of their 10 tests, 5 parameters on each
  of 2 sets. The wind passes on set A alone, on a model of the receiver tuned on many of those same flights.
  Set A's drag reads low, 88 above its intervals. That makes the rocket look better than it flew. Set B's wind
  intervals are too narrow. Until all pass, use the least-squares intervals
  ([The Bayesian option](#the-bayesian-option)).
- **What it leaves out:** anything past apogee, and the accelerometer. A log whose only height is a
  GNSS receiver's isn't fitted, since the log reader takes no apogee from it; that's every log with
  nothing to fit among the sets' counted draws, about one in six ([when](#when-a-log-has-nothing-to-fit)). Its wind is
  constant with height; on a log of height alone, a wind that grows with height only widens the intervals. It's
  told the design, rail, site and the day's air, and takes them as right. `hpr fit` and Python's
  `FlightLog.fit` run it ([Fitting a simulation to a flight](../fitting-a-flight.md)). Its [prediction from the boost](#apogee-from-the-boost) has been
  compared with a logged apogee on 2 public flights, both cut after their burn, on logs that
  stay under 227.7 m/s (747 ft/s): an anecdote, not a measure.

## How it works

The fit reads the log's heights, as a median every 0.25 s, from a second before liftoff to apogee.
A track is the log's latitude and longitude, from a GNSS receiver such as GPS. Where the log holds
one with a fix from before liftoff to measure it from, the fit reads the drift as well. The drift is what
speaks to the wind. A file that starts at launch may hold no such fix, and is read as a log of height
alone. On a log of height alone it
flies the simulation about 70 times a fit, which takes about a second of one processor core. On a log
with a track it's about 190, with [the wind's scan](#a-second-answer-in-the-wind) and the search for
the posterior's peak: the medians on set A's slice of [the report][report]. It steps the inputs by the
Levenberg-Marquardt rule, a damped Gauss-Newton search, until the sum $\chi^2$ stops falling. It
has three parts, the heights', the track's and the stated ranges':

$$\chi^2 = H + T + P$$

$$H = \sum_i \frac{(y_i - \hat y_i)^2}{\sigma^2}$$

$$T = \sum_k \frac{(r_k - \hat r_k)^2}{\sigma_r^2}$$

$$P = \sum_j \frac{(x_j - \mu_j)^2}{s_j^2}$$

Here $y_i$ is a logged height and $\hat y_i$ the simulated height, read as the sensor reads it.
$r_k$ and $\hat r_k$ are the same for the track, and $x_j$ is an input. The last part holds each input
to what's stated of it, as a range: $\mu_j$ is the range's middle, and $s_j$ sets its width. That's
why a log with no word on the wind gives back the wind's stated range. $\sigma$ and $\sigma_r$ are
the root-mean-square of the fit's own residuals. They're at least 3 m (10 ft) on height, a
barometer's noise ([log readings](log-readings.md)). On the track they're at least 10 m (33 ft), a
judgment for a receiver's errors, which run on from fix to fix ([ADR-316][adr-316]).

On the synthetic flights, the stated ranges are those the flights draw from
([what a flight draws](synthetic-flights.md#what-a-flight-draws)):

| Input | Stated range | Its 90% width (factor; the wind's in m/s) |
|---|---|---:|
| drag scale (times the simulator's drag) | 0.8 to 1.2 | 0.36 |
| impulse scale (times the motor's rated impulse) | 0.94 to 1.06 | 0.108 |
| mass (times the weighed mass) | 0.98 to 1.02 | 0.036 |
| wind, each of east and north | a speed up to 8.94 m/s (29.3 ft/s), any way | 12.7 (41.7 ft/s) |

A sensor's errors would otherwise land in the drag, so the fit also solves for them. On every log
that's the clock offset, the height offset and a height that drifts over the flight. On a barometer
it's also the reading's gain, a scale on the heights it reads. The fit is told the gain is 1 give
or take 0.14%, one standard deviation. That is an MS5607's ±0.25%
([the pressure's terms](synthetic-flights.md#the-pressure)) taken as an even draw. And it's the
port's pressure coefficient: how much the airflow past the vent lowers the pressure it reads. A barometer's bins at
or past Mach 0.8 are left out, where the port's error grows past the range the fit holds. The cut is
taken again from the flight each pass finds. Its heights also end before a charge fired at the top. A charge fired at the
top fills the bay, and the barometer reads low while the gas lasts. The last quarter-second bin before the log
reader's apogee may hold little else. So in the last second, the first bin more than 2 m (6.6 ft) under the one before it is
left out, with any after it. A rocket falls 0.3 m (1 ft) in the
first quarter second after its top, and more than 2 m (6.6 ft) a bin only from about 0.7 s after it. The rule
ends 147 of the 2,000 synthetic logs counted a bin sooner. On 132 of them the charge reached the bay, and on 15 a last bin of a sample or two was noise
([ADR-483][adr-483]). A charge that fires more than a second before the reader's apogee isn't looked for. Heights read as a GNSS receiver's are left as they are. The burn time also has a scale, not reported, since a motor's
impulse and its burn trade against each other. A wind of either sign lowers the top. So a log of height
alone is flown in a wind of the stated range's root-mean-square speed, 5.16 m/s (16.9 ft/s).
[`hpr fit`](../fitting-a-flight.md#the-wind-on-a-log-of-height-alone) keeps that as a floor: on such a
log a wind you give that is slower is raised to it, along its own direction, and a stronger one stands.

The parameters' standard errors come from the fit's curvature, taken from the product of its
Jacobian with itself as Gauss-Newton does ([standard error](../glossary.md#standard-error)). Two things widen them:

- **Residuals that run on.** A misfit is correlated from bin to bin, so the bins tell less than as
  many independent ones. The heights' and the track's noise variances are each widened by
  $(1+\rho)/(1-\rho)$, where $\rho$ is the residuals' correlation from one bin to the next, capped
  at 0.9. A residual with $\rho = 0.5$ triples it. It's an approximation: Wilks gives the factor for
  the variance of a mean, and the cap is a judgment. The calibrated shares take up what it misses.
- **A wind heights can't tell.** On a log of height alone the wind is unknown, and its loss grows as
  its speed squared. The fit moves its answer, to first order, to a calm and to a strong wind: the
  stated wind's speed plus half its 90% width. On the synthetic flights that's 5.16 m/s (16.9 ft/s)
  plus 6.37 m/s (20.9 ft/s), 11.5 m/s (37.7 ft/s) at 18.3 m (60 ft) above the pad, past the 8.94 m/s (29.3 ft/s)
  they draw. It's grown with height as $(z/18.3\,\text{m})^{0.2}$. With $\delta$ the larger of the
  two moves, $\delta^2/3$ joins the variance, as a uniform spread over $\pm\delta$ would.

Each 90% interval is then a standard error times two factors, its low and high shares. They're found
on the [calibration set](synthetic-flights.md#the-sets), kept apart from the test flights. They're
the 5th and 95th percentiles there of each fit's error over its standard error. Logs of height alone have one pair of
shares, on the calibration set's height-alone logs with something to fit. Logs with a track have
another, on 1,000 flights of its logger with a barometer and receiver.

Each fit also says whether it stopped at the bottom of $\chi^2$ within 60 steps a pass.

### A second answer in the wind

On a log with a track, $\chi^2$ can have a second low in the wind, far from the flight's
([issue #1646](https://github.com/nrdptel/fusionspace-eridanus/issues/1646)). A rocket turns into
the wind under thrust and flies upwind. The air then carries it back. So its drift doesn't grow
steadily with the wind. The search steps downhill from where it starts, so it can settle in the
wrong low. Take the 54 mm (2.1 in) synthetic design, flown in 9 m/s (20 mph) toward the east. A
search from calm air once settled at a wind toward the west, with a narrow interval
([the issue](https://github.com/nrdptel/fusionspace-eridanus/issues/1646) has the numbers).

So after the first pass the fit scans the wind. It flies 97 constant winds, its other inputs held
where that pass left them. They're calm air and every 1.5 m/s (4.9 ft/s) up to 12 m/s (39 ft/s),
in 12 directions 30° apart. A point of the scan whose $\chi^2$ is no higher than its neighbors' is a
low. One within 1.5 m/s (4.9 ft/s) of the first answer's wind lies in the low the search already found, and
is passed over. The search starts again from the three lowest of the rest. Every answer goes on to
the second pass, and the one with the lowest $\chi^2$ there stands. That pass's noise sets the
track's weight. At the first pass's guess, twice the floor, the wind's stated range could favor
the wrong low.

An answer found from a low of the scan counts only if its wind lies inside the scan's reach. That limit is 12 m/s (39 ft/s). Past that lie
lows the scan never saw. One such search is in [the report's slice][slice]: set B's flight 14,569 flew in
6.4 m/s (14 mph), and its search from a low of the scan ends at 12.2 m/s (27 mph), with a lower
$\chi^2$ than the answer near the flight's wind. [The decision record][adr-382] has the rule. The search
from the stated wind counts wherever it ends. The scan's lowest point needn't be the flight's wind,
since the other inputs are held where a wrong wind left them. That's why it starts from several
lows. A low between the scan's points can still be missed. And where two lows both lie inside the
reach, the wind the fit is told can favor the wrong one: that design's flight in 11.5 m/s (26 mph)
stands at 6.8 m/s (15 mph) fitted from calm air, and at 11.2 m/s (25 mph) told its wind
(`fit_from_calm_air_reads_a_wind_past_the_farthest_drift_slow`). A wind past 12 m/s (27 mph), past the
20 mph (8.9 m/s) the NAR's high-power safety code allows, is taken only from the search from the
wind given.

An answer that rule leaves out isn't dropped in silence. Say a search from a low of the scan ends
past 12 m/s (39 ft/s) with a lower $\chi^2$ than the answer that stands. The fit then reports it
with its wind and both values of $\chi^2$ at the last pass. It must lie more than 1.5 m/s
(4.9 ft/s) from the standing answer's wind. Nearer, it is the same low found twice. The fit
doesn't choose between the two. Take the 54 mm (2.1 in) synthetic design flown in 12.5 m/s (28 mph) and
fitted from calm air. The answer left is the flight's wind, at a $\chi^2$ of about 20 against
about 47. On the [report's slice][slice], 2 of the 187 fits of a track report one. Both are
wrong, at 20.3 against 54.5 and 16.6 against 18.1: each lies more than 3 m/s (9.8 ft/s) from the
report's true wind. The slice shows no answer left that is right. One of its fits of a
track has a true wind past 12 m/s (27 mph). It took that wind as its answer, to within 1 m/s (3 ft/s). No cut on that gap
was tested, so the fit applies none. A count over all the synthetic flights is
[issue #1652](https://github.com/nrdptel/fusionspace-eridanus/issues/1652).
[The guide](../fitting-a-flight.md#the-wind-on-a-log-with-a-track) shows the caveat `hpr fit`
prints and what to do about it.

### When a log has nothing to fit

A log with nothing to fit gets no answer: `hpr fit` stops with the reason, and Python raises it as an
error. Inside it, the solver `hpr_forensics::fit::fit` gives back the stated range, marked as not fitted, so
that the tests can count it. A log has nothing to fit when any of these holds:

- the log has no height channel, or the log reader finds no apogee or pad height in it;
- the pad its samples place may be more than 19.9 m (65 ft) from where the log reader takes it to
  be (an RRC3's pad, which the reader places by its maker's rule, is taken whatever its error);
- its climb, from liftoff (or its first sample) to apogee, isn't positive or would run past
  1,000 s;
- its climb fills too few bins 0.25 s long, as many as the fit's unknowns or fewer;
- a barometer has too few bins below Mach 0.8;
- the fit's heights stand far from the log: an RMS residual past a limit of 0.1 of the spread of
  the heights it read;
- a simulation can't fly, or the curvature can't be inverted.

On the synthetic flights, every log with nothing to fit has only a GNSS receiver's height. That's
216 of set A's first 1,216, and 193 of set B's first 1,193. No other cause in the list
removed a flight from either set ([the report][report]).

### A worked example

Flight 83 of set A flies the Calisto design (one of the
[example rockets](../glossary.md#example-rockets)) in its getting-started variant with the motor at
−1.255 m (−4.12 ft), with a logger that holds a track. It is the set's first flight of that design whose file
has a fix from before liftoff. The report keeps only counts, so a test,
`the_pages_worked_example_is_a_real_flights`, fits this flight again and checks these rows.
Its heights fit to 1.58 m (5.2 ft), in 258 simulated flights. The table is the least-squares fit's;
some of those flights are the Bayesian option's, finding where to start its draws. A factor is times the simulator's
value; the mass's, times the weighed mass:

| Parameter | Fitted (factor) | 90% interval (factor) | Truth (factor) |
|---|---:|---:|---:|
| drag scale | 0.879 | 0.842 to 0.902 | 0.897 |
| impulse scale | 0.993 | 0.975 to 1.009 | 1.008 |
| mass on the weighed mass | 1.002 | 0.985 to 1.019 | 1.019 |

| Parameter | Fitted (m/s) | 90% interval (m/s) | Truth (m/s) |
|---|---:|---:|---:|
| wind toward the east, m/s | −2.41 | −2.57 to −2.25 | −2.39 |
| wind toward the north, m/s | 7.91 | 7.62 to 8.24 | 7.93 |

So this flight says its drag was about 12% under what the simulator took, and that the motor gave
about its rated impulse. It says the wind blew at about 2.4 m/s (7.9 ft/s) toward the west and 7.9 m/s
(25.9 ft/s) toward the north. The impulse's truth lies near the top of its interval, and the mass's at the very top. The interval on
the mass is nearly its stated ±2%: this flight doesn't weigh the rocket any better than a scale does.

## How well it holds

[ADR-257][adr-257] sets the test. Set B's drag curve, thrust and wind are shaped otherwise, so it
has no flown drag or impulse scale or wind. Their truth is the same fit run on the flight's
noise-free samples; only the mass keeps its flown value. That fit is also given the flight's drift,
even where the log held no track. Height alone can't tell the wind's loss from the drag's. On each set, the truths below an interval, inside it and above it
are counted. Each count must fit a 99.9% Clopper-Pearson band (an exact binomial interval) around
5%, 90% and 5%. An
interval narrowed to 0.8, widened to 1.25, or shifted down one standard error must fail it.
[The report][report] holds every count and each design's ([how CI checks it](../VALIDATION.md#in-ci-and-regenerating-the-references)).

Each set counts its first 1,000 logs with something to fit. Of set A's first 1,216 flights, 216 had
nothing to fit; of set B's first 1,193, 193. Each has only a GNSS receiver's height. A wind's counts are on 1,500 flights of the logger with
a barometer and a GNSS receiver, some past those, every one fitted with a track.

The counts are flights:

| Parameter | Set A below, inside, above (no unit) | Set B below, inside, above (no unit) |
|---|---:|---:|
| drag scale | 48, 881, 71 | 75, 882, 43: fails |
| impulse scale | 43, 909, 48 | 46, 909, 45 |
| wind toward the east, m/s | 106, 1,324, 70: fails | 80, 1,347, 73 |
| wind toward the north, m/s | 89, 1,337, 74 | 72, 1,364, 64 |
| mass on the weighed mass | 42, 910, 48 | 45, 895, 60 |

At 1,000 flights a tail passes with 29 to 74 truths, and at the wind's 1,500 with 49 to 104. So set B's drag and set A's wind toward
the east fail on their lower tails, and every other interval passes on both sets.

A log tells of a parameter, the report's "identified", when the median interval on set A is at most
half the stated range's 90% width:

| Parameter | Median width (factor) | Stated width (factor) |
|---|---:|---:|
| drag scale | 0.114 | 0.36 |
| impulse scale | 0.0436 | 0.108 |
| mass on the weighed mass | 0.0349 | 0.036 |

So it tells of the drag and impulse, and not of the mass. On logs with a track, a wind's median
width is 0.467 m/s (1.53 ft/s) east and 0.49 m/s (1.61 ft/s) north, of 12.7 m/s (41.7 ft/s) stated.

On pure noise nothing is told ([the report's noise table][report]). The log reader turns noise of
±5 m (16 ft) and ±1,000 m (3,281 ft) away. Noise is also handed straight to the fit. On height alone it's
±5 m (16 ft), ±50 m (164 ft) or ±1,000 m (3,281 ft). With a track of ±5 m (16 ft), it's ±5 m (16 ft)
or ±1,000 m (3,281 ft). It says nothing in all 200
flights of each. The fit's residual is at least 0.952 of the heights' spread, against 0.1 allowed.

Those counts have limits:

- Sets A and B were seen. The stop before a charge, the barometer's unknowns, the track's floor, the split of shares by track
  and set B's truth were chosen after reading their counts. So were which logs are counted and which
  hold a wind, the wind's flight count, the misfit's cut of 0.1, and both widenings. Only the shares themselves come from flights kept apart. With the shares as they
  stood before that stop, set B's drag would just have passed ([the count](https://github.com/nrdptel/fusionspace-eridanus/issues/1108#issuecomment-8234748164)).
- Set B's drag fails. 75 of its 1,000 truths lie below their intervals, 1 more than passes. Its 882
  inside and 43 above pass. Its fit runs high by 0.00577 on average, and what makes it run high
  isn't measured. A drag scale that reads high makes a flight predicted with it come out low, the
  side that flatters a field's ceiling
  ([which miss flatters](../trusting-a-simulation.md#which-miss-flatters)). On a flight whose
  model differs as set B's does, take the drag interval's lower end as too high about 8 times in
  100. A 90% interval means 5. The interval isn't widened to pass. The gap is recorded
  ([ADR-368, the gap recorded and not fitted away][adr-368];
  [issue #1108](https://github.com/nrdptel/fusionspace-eridanus/issues/1108)).
- Set A's wind toward the east fails. 106 of its 1,500 truths lie below their intervals, 2 more than
  pass. Its 1,324 inside and 70 above pass. It passed, with 101 below, before the model's drag and fins
  changed. One design moved most: on Valetudo 18 of 135 truths now lie below, where 4 did.
  Why isn't measured. The lower end of such an interval can read too high, so the real wind can be
  further toward the west than it says. That gap is recorded too
  ([ADR-495, the wind's gap][adr-495];
  [issue #2297](https://github.com/nrdptel/fusionspace-eridanus/issues/2297)).
- Two tries to close the drag's gap failed, so it stays. Each fitted the interval's low and high factors
  ([the shares](#how-it-works)) apart for two kinds of fit. The first split the flights by whether
  their heights fit within 1 m (3.3 ft). On set B it failed two parameters and two of their
  classes, one of them a parameter that passes today
  ([ADR-384, the first split measured][adr-384]). The second set apart the calibration set's
  best-fitting 5%, by how small the fit's residual is beside the spread of the heights. With it
  every parameter passed on both sets. But the rest of set B, 973 of its 1,000 flights, left too
  many truths below their drag intervals. There were 73, one more than the test allows
  ([ADR-385, the second split][adr-385]). Neither is in force.
- Coverage holds over a set, not on each design. On set B, the Prometheus design's drag interval
  holds 70 of its 96 truths, and its wind toward the north 122 of 159. On set A, the Bella Lui design's
  drag interval holds 64 of 92.
- Coverage holds over a set, not on each flight. A flight whose heights fit to 1 m (3.3 ft) or worse
  misses more often. Set B's drag interval holds 293 of 370 such flights, and 589 of 630 that fit
  better (the issue that tracks it: [#1108](https://github.com/nrdptel/fusionspace-eridanus/issues/1108)).
- Some fits stop short of the bottom of $\chi^2$. Among the flights counted and the wind's, 6 on set
  A and 9 on set B did, counting set B's truths' own fits.
- A wind on a log of height alone isn't counted and shouldn't be read. Height alone can't tell a
  steady wind from one that changes with height.

### Its warnings

Eight known issues bear on a fit's own numbers. `hpr fit` prints a warning naming each one the fit
meets, before the warnings of the fitted flight, and `--json` holds them as `fit_issues`.
`LogFit::fit_issues` in the library gives them, and Python's `fit` lists them under the same name.

| Issue | What it says | When it warns |
|---|---|---|
| [#725](https://github.com/nrdptel/fusionspace-eridanus/issues/725) | The fit's intervals were counted on synthetic loggers whose noise was drawn from datasheets and a few public logs, and no synthetic log has been compared as a whole with real logs of its family. A real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say | Every fit |
| [#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958) | The synthetic barometers draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, and the fast correlated term fitted to that is drawn on every synthetic logger. How that moves the intervals isn't measured | A fit of a barometer's heights, read as a barometer's or as a height climbed |
| [#1108](https://github.com/nrdptel/fusionspace-eridanus/issues/1108) | The fitted flight misses the log's heights by 1 m (3.3 ft) RMS or more. On the two sets' flights fitted no closer than that, the 90% intervals held the true drag scale in 514 of 649, the impulse scale in 564 of 649, and, with a track, the wind toward the east in 768 of 906 and toward the north in 780 of 906, with misses on both sides. Read the drag scale's as about 8 in 10, and the impulse scale's and the wind's as about 85 in 100. No fit counted missed by more than 3.0% of its heights' spread, so past that the intervals are untested | A fit whose heights' residual is 1 m (3.3 ft) RMS or more |
| [#1221](https://github.com/nrdptel/fusionspace-eridanus/issues/1221) | On some of set B's designs the impulse scale's 90% interval held fewer of the truths than 90 in 100, most of the misses below it. On a rocket like those the fitted impulse reads high and its interval is too narrow | Every fit, as each fits the impulse scale |
| [#1597](https://github.com/nrdptel/fusionspace-eridanus/issues/1597) | The fit stopped before it settled. A fit can stop so on one platform and settle on another, so its answer may not be the one another computer gives | A fit that stopped before it settled |
| [#1651](https://github.com/nrdptel/fusionspace-eridanus/issues/1651) | The wind fitted from a track read slower than the wind flown on every noise-free synthetic log tried. In the fastest of those winds its 90% interval missed the wind flown. The cause isn't found. The warning also names [#1817](https://github.com/nrdptel/fusionspace-eridanus/issues/1817): the fit turns the track's fixes into meters on a sphere, not the pad's WGS 84 frame, so at 33° N a drift of 400 m (1,312 ft) east and 300 m (984 ft) north reads 399.16 m (1,309.6 ft) and 300.79 m (986.8 ft), a few tenths of a percent off; and it takes the log's first latitude and longitude, which on a ground station's log or a GPX file of several segments may not be the rocket's | A fit of a log with a track |
| [#1654](https://github.com/nrdptel/fusionspace-eridanus/issues/1654) | The fit sizes the log's noise, and picks the heights it reads, at the first answer it finds. It then searches again and may keep another. The standard errors and intervals then rest on an answer the fit didn't keep. How far that moves them isn't measured | A fit that kept another answer than its first |
| [#1752](https://github.com/nrdptel/fusionspace-eridanus/issues/1752) | The fit's allowance for the barometer's gain falls short of the gain's error by more the higher the flight. On a high flight the rest can go into the fitted parameters | A barometric log whose apogee is past 4,600 m (15,092 ft) above its pad |

The gain's line is the one [the smoother](smoother.md#its-warnings) warns at, the top of the
synthetic flights' census. The apogees of the flights the fit's own intervals were counted on
are in no report, so the line says nothing of how high those reached. For
[#1654](https://github.com/nrdptel/fusionspace-eridanus/issues/1654), another answer is one whose wind lies more than a step of the wind's scan from the
first's, as the scan's own lows are told apart. A synthetic flight flown in 6 m/s (13 mph), its
fit told the air was calm, meets it. The same flight told its own wind doesn't
(`fit_finds_the_wind_a_track_was_flown_in_from_calm_air`).

Five issues say where the [synthetic flights](synthetic-flights.md) behind the analyzer's
intervals differ from real logs. Two reach the fit, and both are its own warnings above: #725 and
#958. Three don't reach it. The fit's heights come from the height track alone, from a second
before liftoff to apogee, so a Blue Raven's accelerometer in the coast
([#875](https://github.com/nrdptel/fusionspace-eridanus/issues/875)) never enters it. A log of a GNSS
receiver alone gives no apogee to fit ([#717](https://github.com/nrdptel/fusionspace-eridanus/issues/717)). And the fit prints no
reading's interval, which is what [#1052](https://github.com/nrdptel/fusionspace-eridanus/issues/1052) bears on.

## The Bayesian option

`hpr_forensics::fit::bayesian` runs the least-squares fit, then draws the posterior of the same
unknowns around its answer. [ADR-317][adr-317] chose importance sampling; [ADR-320][adr-320] draws
the wind first, then the rest. Its 90% intervals don't pass
their test yet: 7 of the 10 tests pass, 5 parameters on each of 2 sets. Set A's drag
misses too many truths on one side, so there it's too narrow or off center. Set B's two wind components miss too many
in all: they're too narrow.
Until they pass, read the least-squares intervals, which fail two tests of their own 10
([set B's drag and set A's wind toward the east](#how-well-it-holds)). It's in the Rust library only, and like the fit, no real flight has checked
it.

The posterior is what the fit's unknowns could be, given the log and the stated ranges. The
least-squares fit reads its uncertainty off the curvature at its answer, as if the posterior were a
bell curve. It then multiplies that standard error by two shares, factors fitted on the calibration
set so that its intervals hold ([How it works](#how-it-works)). The Bayesian option uses none. The Bayesian option
draws points around the answer at random and flies each one. It weighs each point by the posterior's
value there divided by how likely the draw was to land there. So the points it lands on often don't
count extra: that's importance sampling. Each parameter's 90% interval is the weighted points' 5% and 95%
points, as they come, with no shares. So a posterior that bends or leans one way shows as it is.

How it draws:

- **The wind first.** On a log of height alone the heights can't tell the wind. The drag, the
  impulse and the clock offset follow the wind along a curve. So each draw takes the wind first, then the
  other unknowns around where one step of the least-squares fit's search puts them in that wind. That step is a flight,
  so each draw flies twice.
- **A pilot widens the draws.** 100 pilot draws measure how far the posterior reaches. Where it
  reaches past the bell curve, the next 400 draws are spread wider, up to twice as wide, and never
  narrower (Oh and Berger). Only those 400 are read.
- **The sensor's linear unknowns are worked out exactly.** The height offset, the drift, and a
  barometer's gain and port coefficient each enter the heights linearly. So their part of the
  posterior has a closed form. Seven unknowns are drawn, not eleven; eight with the shear, below.
- **On height alone, the wind's shear is drawn too.** How fast the wind grows with height is an
  unknown there. It's an exponent whose stated range runs from 0, a constant wind, to 0.2, IEC 61400-1's
  normal profile. The least-squares fit carries the same doubt in its errors instead.
- **On a track, the receiver's filter, noise and pad are unknowns too** ([ADR-321][adr-321]). A
  GNSS receiver smooths its raw fixes with a filter. The filter lags behind a hard boost and catches
  up after burnout ([GNSS in the boost](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/gnss-in-boost.md)).
  The posterior models it as a standard two-pole loop of damping $1/\sqrt{2}$, the usual
  choice for such a loop. The loop's speed is its natural frequency: the lower it is, the more the filter lags.
  Under a steady acceleration $a$ the lag settles at $a/\omega_n^2$. A 10 g boost leaves a 5 rad/s
  filter 3.9 m (13 ft) behind. A 1 rad/s one would trail by 98 m (322 ft), had the boost lasted
  long enough.
  - The frequency's stated range runs from 0.2 to 5 rad/s, evenly in its logarithm. The synthetic
    receivers' range runs from 0.25 to 1 rad/s. The research note's simulation of a boost used
    0.47 to 0.69 rad/s, a range set by the process noise it chose. The loop speeds of the u-blox, Quectel and SkyTraq parts it read are unpublished,
    and no consumer receiver's filter lag has been measured against a truth in a real boost.
  - The track's noise runs on from one bin to the next by a correlation $\varphi$ whose stated range
    runs from 0 to 0.99. That's a first-order autoregression; its exact likelihood is J. D. Hamilton's (*Time
    Series Analysis*, 1994, §5.2). Its size takes Jeffreys' prior $1/\sigma$ and is integrated out in
    closed form (G. E. P. Box and G. C. Tiao, *Bayesian Inference in Statistical Analysis*, 1973,
    §2.4).
  - The pad's position is an offset of its own on each axis, under a flat prior, also integrated
    out in closed form.

  None of these is fitted, and nothing more is flown for them. Only the search for where the draws
  start flies more, about 21 flights a fit. If the fit is given a noise level rather than taking
  it from the log, the track is read the old way, as the least-squares fit states it.

  This model's limits: the synthetic receivers are filters of this same shape, inside the stated
  range. So the wind's counts below don't test the shape. The noise model, the filter, the pad and
  where the draws start were chosen after reading counts on the first 300 tracked flights of each
  set as it then was, many of them among the 1,500 counted. A receiver of another shape is outside this model. So is one that also measures its
  speed from the satellites' Doppler shift and lags under 1 m (3.3 ft). No real flight has checked it.

A fit with something to fit flies about 1,000 times. Least squares flies about 70 on set A's logs of height alone, and 170 on those with a track.
On a log with a track, the search for the posterior's peak adds about 21. In one run on a 10-core
Mac before the wind's scan, the whole report took 1 hour 48 minutes, against about 16 minutes by least squares alone
([ADR-320](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0320-m7-3c2-the-bayesian-option-in-two-blocks.md), the Bayesian option in two blocks). So each pull request checks every
21st fit, its posterior with it, and CI fits the whole each night
([In CI](../VALIDATION.md#in-ci-and-regenerating-the-references)).

### How well the Bayesian option holds

It's held to the same test as the least-squares fit, on the same flights
([How well it holds](#how-well-it-holds)). The counts are flights:

| Parameter | Set A below, inside, above (no unit) | Set B below, inside, above (no unit) |
|---|---:|---:|
| drag scale | 34, 878, 88: fails | 61, 884, 55 |
| impulse scale | 74, 880, 46 | 63, 897, 40 |
| wind toward the east, m/s | 79, 1,343, 78 | 110, 1,291, 100: fails |
| wind toward the north, m/s | 68, 1,365, 67 | 99, 1,304, 98: fails |
| mass on the weighed mass | 53, 881, 66 | 57, 876, 67 |

On the 1,000 flights of drag, impulse and mass, a tail passes with 29 to 74 truths, and the inside
with 868 to 930. On the wind's 1,500, a tail passes with 49 to 104, and the inside with 1,311 to
1,387. What holds and what fails, as far as it's known:

- **The wind passes on set A and fails on set B.** The track is read as a receiver reports it
  ([ADR-321][adr-321]). Its median width on set A is 0.344 m/s (1.13 ft/s) east, against least
  squares' 0.467 m/s (1.53 ft/s). On set B 110 truths toward the east fall below. Inside are 1,291
  toward the east and 1,304 toward the north, where 1,311 is the fewest that pass. So there they're too
  narrow. The same intervals widened to 1.25 times pass on both components. Set B's wind grows with
  height, and on a track the posterior's wind doesn't, which may be why; that isn't measured. It
  passed on both sets until the synthetic files started where real ones do ([ADR-483][adr-483]).
  Whether the shorter pad or the slower heights did it isn't measured either.
- **The wind's counts lean on thin posteriors.** On the committed slice, every 21st fit, 278 wind
  intervals are counted. The 208 from posteriors of 100 or more effective draws miss 12 truths,
  5.8%, where 10% belong. The 70 under 100 miss 17, 24%. So the well-drawn intervals may be
  too wide, and the thin ones are too narrow. The report doesn't split its counts this way yet.
- **Set A's drag sits low.** 88 of its drag truths fall above. 83 of the 88 are on logs of height alone, 947 of
  its 1,000 flights. Height-alone logs are the only ones where
  the shear is drawn, though set A's wind doesn't shear. That points at the shear's stated range,
  but it isn't measured yet. Set A's drag is
  open work for [M7.3c6, the drag on logs of height alone][m7-3c6]. The rest are open work for
  [M7.3c7, every count passing][m7-3c7].
- **Set A's impulse passes at its edge.** 74 of its truths fall below, the most that pass. So it
  leans high, which flatters the motor.

On set A, drag and impulse are identified. Their median widths, as factors, are 0.0955 and 0.0421
(least squares: 0.114 and 0.0436), of 0.36 and 0.108 stated. The mass isn't, at 0.034 of 0.036. On pure noise
nothing is identified by either method. But the reader or the fit turns away every noise log before a posterior is
drawn, so that says nothing of the sampler itself.

The draws are counted too. A posterior's effective draws are how many equally weighted draws its
weighted ones are worth (Kish): 400 draws with one heavy weight are worth about 1. Under 100, a
result is flagged as too few to read, but its interval still counts in the table above: so few
draws can leave an interval too narrow or off center, so take it as rough. All 10 tests, the 7
that pass and the 3 that fail, include those posteriors. On the wind, the slice suggests they
cause more than their share of misses (above). Of the
flights counted, 2,447 on set A had a posterior, 673 of them with fewer than 100 effective draws. Across all 2,447, the fewest was 1 and the median 147. On set B, 893 of 2,451 had fewer than 100;
the fewest was 1 and the median 128. That's over a quarter on set A and over a third on set B, the
loss on logs with a track. A
draw fails when it can't be weighed, as when its flight can't fly. That's 1,067 of 1,223,500 on set A,
and 1,288 of 1,225,500 on set B. On set B one flight with something to fit has no posterior; on set
A every one has. Making the counts pass is
[M7.3c4, the Bayesian intervals passing][m7-3c4].

### The sampler's tests

The sampler, `hpr_forensics::posterior`, is also tested on made-up distributions whose answer is
known. In one, the unknowns are $x$ and a noise term, each a standard normal, and $y$ is $0.5x^2$
plus the noise. $y$'s standard deviation is 1.22. A bell curve at the peak would put $y$'s median at
0 and its 90% interval at ±1.645, a standard normal's 5% and 95% points. With 160,000 draws, the
sampler gives a median of 0.43 and an interval of −1.35 to 2.57.

The tests hold each of those three within 0.08 of the true distribution's points, worked out by
Simpson's rule: about a fifteenth of $y$'s standard deviation. Drawn in two blocks, $x$ first, they
hold within 0.08, or 0.15 with the second block centered poorly. Other tests hold a correlated bell
curve within 0.06 standard deviations, show the sampler going wrong when the draw's own
likelihood is left out of the weights, and check that a pilot widens and never narrows. On the
fit, a straight line's drag, impulse and two winds come within a tenth of a standard error of their
closed forms. A result under 100 effective draws is flagged as too few to read. Run `cargo test -p fusionspace-hpr-forensics posterior` and
`cargo test -p fusionspace-hpr-forensics fit::tests`.

## Apogee from the boost

The library predicts a flight's apogee from its climb and the start of its coast: a log cut after
burnout, once the climb speed has kept falling for 0.75 s (`hpr_forensics::boost`). That is 1.09 s to 2.30 s after burnout on the synthetic
flights below, and 1.3 s (Bella Lui) and 3.5 s (NDRT 2020) after the burn on the two public ones.
It is run on 7 of the 12 public flights, those compared along their climb.
It predicts 2 of the 7, Bella Lui and NDRT 2020, both cut after the motor's burn.
That is too few to say at 95% whether it beats the forward simulation
([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/from-boost.md)).
The other 5 reach the speed limit described below before a cut.
The private collection's manifest keeps 72 flights in its apogee errors. Of them, 66 have a barometer's log
the analyzer reads an apogee from ([the count](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/collection-boost.md)).
25 are cut. 38 are refused at the speed limit and 2 as sampled under 8 Hz. 1 is refused for a top speed read across
the pad (below), which bad readings may have read. Of those 25, the 19 whose motor's burn and log's liftoff are known are each cut after its thrust
curve's burn. For the other 6 it isn't known.
Of the 25, 21 are predicted. HPR Sim's forward simulation refuses the design of 2, and 1 has no weather file for its day. There is nothing to fit or compare for those.
One more has too little up to its cut to fit. The flights are split into two halves by a hash of each flight's id
([ADR-322, held-out flights](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0322-the-2026-11-05-progress-review-accuracy-before-reader-facing-work.md)).
A third is held out in expectation and the rest are the calibration half; neither is blind, as the fixture report's forward errors on its 60 flights were published before the split.
On the 12 in the calibration half the prediction's mean absolute apogee error is 3.2%, against the forward simulation's
9.4% on the same flights. On the 9 held out it is 3.5%, against 16.8%. The difference is each flight's absolute
error from the prediction less the forward simulation's, averaged, in percentage points. Each half's paired bootstrap
95% interval on it lies below zero: −10.08 to −2.74 and −18.87 to −7.98 points. The bootstrap draws flights, not designs.
Flights of one design may miss alike, and these intervals are then narrower than 95% needs
([#2269](https://github.com/nrdptel/fusionspace-eridanus/issues/2269)). And a design flown in both
halves makes the held-out half less apart than it sounds. The numbers are in
[the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/collection-boost.md), and the
choices behind them in [ADR-329](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0329-m7-3d6-the-collections-errors-by-halves.md).
Both methods fly nothing deployed, and 10 of the 21 flights deployed something before apogee. Without them (8 and 3
flights) the difference is −7.0 and −7.4 points. Three flights are too few to resample, and their sign-flip interval
is unbounded. The fitted impulse scale averages 0.958 in the calibration half, a factor on the thrust curve's impulse. That
is a fit's factor, not a measured impulse. It may take up some of what the model gets wrong in the boost, as the other
scales may.

Open issues bear on the numbers in this part. The [public flights' report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/from-boost.md) and
the [collection's report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/collection-boost.md) list them with the flights each covers. One bears on every
prediction from the cut, and on each mean, difference and interval of them. Bad readings that run past ignition, and
a barometer that stalls in the coast, can still move the cut. On synthetic logs they move it by 1.1 s early to 1.4 s late
([#1774](https://github.com/nrdptel/fusionspace-eridanus/issues/1774)). On those logs the moved cut alone shifts the predicted
apogee by 3% at most, and the bad readings shift it more, as the fit reads them though the cut's rules pass over
them ([#2059](https://github.com/nrdptel/fusionspace-eridanus/issues/2059); [what a moved cut does](#what-a-moved-cut-does)). The
reports' warning names both issues.
[#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676) bears on every error on real flights here. No flight is held out from every choice of model and
every fit with its prediction written first. [#674](https://github.com/nrdptel/fusionspace-eridanus/issues/674) and [#1403](https://github.com/nrdptel/fusionspace-eridanus/issues/1403) bear on the public flights'
errors, Bella Lui's among them, and on the correction's public rows. Some of those altimeters are taken as
barometric without evidence of how they made their heights. If a log gives a height climbed instead (a true
height above the pad, not a pressure turned into a height), its error
moves by the gap between the two readings that day. The private collection's own errors aren't covered.

Two more limits apply to flights logged by an RRC3, whose file usually starts in the climb
([the pad below it](log-readings.md#before-the-first-sample)). A fit takes the pad the readings place and doesn't
carry that pad's error, so its intervals leave it out ([#2221](https://github.com/nrdptel/fusionspace-eridanus/issues/2221)).
And a flight's logged apogee, where it is the CSV's highest height, counts from the file's first row, so it is low by the climb
before the file ([#2220](https://github.com/nrdptel/fusionspace-eridanus/issues/2220)).

[The collection's report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/collection-boost.md)
splits each flight's forward error at the cut. The numbers below are from it. The prediction's error is the share made
after the cut. The forward error less the prediction's is the share made up to it. There the motor's thrust, the
rocket's mass and the boost's own drag set the climb. On the calibration half that share averages +7.4 percentage
points of the logged apogee: the forward simulation's climb up to the cut put its apogee that much too high. It is
the larger share on 9 of the 12 flights. On the held-out half it averages +13.7 points and is the larger share on all 9. Without the flights
that deployed something before apogee it is +8.8 and +10.7 points. The prediction's own mean error is near zero,
−0.6% and −0.02%, so the share up to the cut is nearly the whole forward error. This is a split of two simulations'
errors, not a measurement of the motor. The fit also moves the drag, the mass and the wind within what it was told,
and those carry into the coast.

Each fit is told the motor delivers its rated impulse to a chosen standard deviation of 0.033, and that pulls its impulse
scale toward 1. So each calibration log is fitted again with that range made 100 times wider, and the log alone
speaks. The 12 impulse scales then average a factor of 0.948, with a standard error of 0.013 on that mean, and 11 of them are below 1.
That is 12 flights of one half of one collection: it says what these logs show, not what motors deliver. A
barometer's boost can't tell a motor that delivered less from a rocket built heavier than its files. That scale
carries both, and whatever the model gets wrong in the boost.

A flight is flagged when its log and its files disagree by more than the limit below. None of the 12 is.
The cause of a flag could be the files, the motor or the model of the boost. The limit is 13.1%. Past that, NAR, one of the
bodies that certify motors, tests a motor again as a new type. NAR's rule is for a test firing against the certified
mean. Using it for a flown motor against its rated impulse is this project's inference, and the report gives the
source. The scale's distance from 1, less two of its own standard errors, must be more than the limit. A flagged
flight stays in every number on this page.
[ADR-346, the rule before the fit](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0346-m7-5-in-three-the-rule-before-the-fit.md),
fixes how a correction is fitted on the calibration half. It also fixes how the correction is judged, on the held-out
half and the public flights. It was written after a look at the calibration half's fits and before any correction was
fitted or flown.

**The correction was fitted and judged, and it failed.** It is two scales, fitted on the calibration half: one on
every motor's impulse, one on the drag. The drag scale comes from the coasts. For each flight with nothing deployed
before apogee, a bisection finds the drag at which the boost, refitted with the drag held there, flies on to the
logged apogee. The scale is those values' mean, and its 95% interval comes from Student's t. The impulse scale comes
from the boosts, refitted at that drag. It is their weighted mean, and its interval comes from their weighted spread
([Merkatas and others, *Metrologia*, 2019](https://arxiv.org/abs/1905.09551), §3.1). A scale counts only if its interval excludes 1, and it is
rounded to two decimals.

Two fits were planned, with and without the flagged flights. None of the 12 is flagged on the simulator as it
is now, so the two are the same. The drag's interval holds 1, so the drag stays as the model has it. The impulse scale
is 0.94: the boosts, on the files' masses, climb as if every motor gave 94% of its rated impulse. That correction
takes the held-out half's mean absolute error from 14.5% to 9.5%, and its mean error from +11.3% to +3.9%.
On the 12 public flights it takes the mean absolute error from 9.4% to 12.6%, and the mean error from −5.4%
to −12.6%. These are the report's figures on the simulator as it is now: the report flies the correction again
whenever the model changes, and the verdict's decision record keeps those of the day it was judged. The rule said the public flights must get no worse, so the verdict is a fail and nothing ships.
[ADR-348](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0348-m7-5b-the-correction-fails-on-the-public-flights.md)
records it. No correction ships, so the simulator's flight results are unchanged. The collection reads high and the
public flights read low, and one scale didn't serve both. The 12 public flights are few. The
bootstrap interval of their error's growth, −0.30 to 6.39 points, holds 0, and so does the exact sign-flip
interval, −0.87 to 7.40 points. So the harm is not shown with confidence. Nor do they give support to one bias shared by
both sets of flights. It doesn't say where the collection's high reading comes from. The report keeps the measurement
for the work on causes. Some of its numbers are held back: the terms the owners shared these flights under allow only
aggregates, figures over several flights, and two figures over sets that differ by one or two flights would give
those flights' own values by subtraction.

The [scoreboard](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md) lists the
calibration half's mean absolute apogee error, 3.1%, as `accuracy.from-boost`, with which flights it counts
([ADR-330](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0330-m7-3d7-the-from-boost-scoreboard-row.md), the row).

**The cut.** The library follows the climb speed: a straight line fitted to each half second of
heights. One reading far from the rest is left out, as the analyzer's spike rule does. The cut needs
the speed to stay 10% below its peak, and at least 10 m/s (32.8 ft/s) below it, for 0.75 s. It
comes at the first sample where that holds and the speed is the lowest of those 0.75 s. It also never comes unless the fitted height stands more than 10 m (32.8 ft) above the pad.
The pad is the fitted height where the line last stood still: where that half second's fitted speed was
under 5 m/s (16.4 ft/s), up or down. Before that, it is the first window that gives a line, five samples or more.
Before liftoff the pad also follows the line down: the rocket can't stand below its pad, so a line under it is the
barometer's. Without that, a step down that stays just before ignition (the reading drops and stays down) left the
pad above the step. Liftoff, and so the top speed, then waited for the climb to make up the step. In the test below
such logs were cut up to 1.50 s late ([#1767](https://github.com/nrdptel/fusionspace-eridanus/issues/1767)).

A few readings can also drop under the pad and come back. The rocket stood on its pad all through them, so they are
the barometer's error. HPR Sim moves such a run up to the pad's height before it fits a line across the jump back
([#2004](https://github.com/nrdptel/fusionspace-eridanus/issues/2004)). Left low, the jump reads as climb. In the fourth
test below that gives a top speed up to 11.9 m/s (39 ft/s) over the flight's own. It is too little for the refusal of
such a top to catch, so the cut comes early. A run is moved when all of these hold:

- It comes before liftoff is read, and every reading in it is more than 10 m (33 ft) under the pad.
- The height read after it jumps up by more than 10 m (33 ft), to within 2 m (6.6 ft) of the pad's height.
- The run itself doesn't climb: its last height is within 2 m (6.6 ft) of its lowest.

The last two tell a bad run from a step down that stays, whose climb rises through the pad's height. A rocket only
climbs after ignition, so during the run it stood no higher than at the reading after it. Moving the run then takes
little of a climb away. Three kinds of bad reading are left as they are: high ones, a run that goes on until the rocket has
left the pad, and readings less than 10 m (33 ft) low. The last can still bring the cut early: 145 times in 48,636 in the
fifth test below, by 0.50 s at most. Only the cut is found on the moved readings. The fit of the flight still reads the run as
it was logged, and [what a moved cut does](#what-a-moved-cut-does) sizes that too.

Three bad readings in a row on the pad can lift the fit past 10 m (32.8 ft) for one sample. The fitted speed
then falls back and stays down, as it does after burnout, so this height rule stops a cut there.
They can also read a speed faster than the flight's own top. Once they leave the window the line
stands still again. The pad is read afresh there, and the top speed and climb read before it are dropped
([#1362](https://github.com/nrdptel/fusionspace-eridanus/issues/1362)). A step up on the pad that
stays settles the same way, at its new height.

Bad readings close enough to ignition leave the line no time to stand still between them and the climb.
They can make the fitted speed read faster than the rocket flew. Once they leave the half-second window,
the speed drops to the true climb speed and then rises with it. So a fall that climbs back from its lowest
by the cut's own fall is read as a new climb. That fall is 10% of the top, at least 10 m/s (32.8 ft/s).
The fall must still have been running at the sample before. The top speed is then read again
from there ([#1441](https://github.com/nrdptel/fusionspace-eridanus/issues/1441)).
A burn shorter than the half-second window can end before the bad readings leave it. The speed then falls straight
into the coast, and the bad readings stay the top speed: the log would be cut after burnout, but early. Such a top
comes from a window that reaches back to the pad. Take the fitted line back to the window's first sample: its height
there is at most 10 m (33 ft) above the pad's. The pad here is where the line last stood still, before it followed
the line down. The window after it is the first half second whose readings all come after that window's last
reading, or at it. None of the bad readings are in it, so it reads the flight's own speed, far slower than the bad
top. A true top can come from such a window too, from a burn that ends inside it. Its window after is slower only by
what the coast takes off. Gravity takes at most 4.9 m/s (16.1 ft/s) between the two windows' middles. They are half a second apart, or a little
less where the samples are sparse. The limit is 10 m/s (32.8 ft/s) more than that. Where the window after reads more than
14.9 m/s (48.9 ft/s) slower, the log gets no cut. It gets none either where the top's window's own last quarter second reads more than 10 m/s
(32.8 ft/s) slower than the whole. That half holds enough readings to fit only at about 16 samples a second or more. The library's `try_cut` then returns `NoCut::TopFromPad`, with that top, its time and both
speeds. The reports list it as "a top read across the pad that its window's later half or the next window doesn't bear out".

The test `a_step_down_or_a_short_burn_just_after_bad_readings_is_cut_clean_or_refused` sweeps steps down that stay,
the height dropping 30 to 100 m (98 to 328 ft), on eight synthetic flights. Their burns last 0.125 to 6 s, and the
steps start 1.5 s to 0.05 s before ignition. On the three shortest burns it also flies three bad readings in a row,
high or low, and steps up that stay. That makes 1,440 logs. Each is cut at its clean log's sample or refused, 3 of
them for such a top ([#1767](https://github.com/nrdptel/fusionspace-eridanus/issues/1767)). The test also walks each
log with the three rules off. Then 40 are cut 0.05 to 1.50 s late, all steps down of 60 m (197 ft) or 100 m (328 ft).
Another 15 are cut 1.00 to 1.35 s early. A second test puts a smooth dip of 20 to 80 m (66 to 262 ft) in the height on
the pad, ending just before ignition. Of its 432 logs, 431 are cut where their clean log is and 1 is refused.

A third test flies bad readings of the height, 30 to 100 m (98 to 328 ft) off, before the three shortest burns. Its 2,808 logs are
sampled every 0.1, 0.07, 0.05 and 0.02 s. 2,670 are cut at their clean log's sample, and 138 with high readings are refused as
transonic ([#1979](https://github.com/nrdptel/fusionspace-eridanus/issues/1979)). Before low runs were moved up to the pad,
26 were refused for such a top and 290 as transonic. Before
[ADR-424](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0424-the-boost-cut-checks-a-pad-top-against-the-window-after-it.md)
added the window after, 19 of those 26 were cut early.

A fourth test flies smaller bad readings of the height the same way, 4 to
25 m (13 to 82 ft) off: 5,616 logs. Each is cut at its clean log's sample. With low runs left where they are, 12 are
cut 0.10 to 1.05 s early. A fifth flies low runs alone, one to eight readings long, before four burns of
0.125 to 0.5 s, each on 21 draws of the noise. All 97,272 logs whose heights read 11 to 60 m (36 to 197 ft) low are cut at their clean log's sample.
In another 48,636 the heights read 6 to 10 m (20 to 33 ft) low, and the run isn't moved. Of these, 145 are cut early, by 0.50 s at most. All of them are on
the shortest burn, 0.125 s ([#1774](https://github.com/nrdptel/fusionspace-eridanus/issues/1774)). A sixth flies steps down of 11 to 30 m
(36 to 98 ft) that stay, before climbs with an acceleration of 400 to 640 m/s² (41 to 65 g). None of its 9,600 cuts is moved by the rule for low runs.

The sweeps' climbs have no drag. Drag may slow a light model rocket hard just after a burn shorter than half a second. Such a log can be refused too. No such flight has been flown through the rule. The refusal costs logs:
on 90 of the dip test's 1,826 dipped logs (below) it refuses a log with a dip in the burn. Walked without the
refusal, each of the 90 is cut 0.76 to 1.73 s early
([ADR-421](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0421-the-boost-cut-s-pad-and-a-bad-top.md)).
One flight of the private collection is refused this way. It had no prediction before either, and whether its log
holds bad readings isn't checked. So there are three rules: the pad follows the line down, a top read across the pad is refused, and low runs are moved up
to the pad. All three were checked on synthetic flights only. Those were the sweeps'
drag-free climbs with 0.3 m (1 ft) of noise, and set A's flights in the dip test. None of them moved a public
flight's cut, and moving the low runs moved none of the private collection's either. No real log is known to hold such a run.

The rule for a fall that climbs back reads a top again only when the window that read it reaches back to the pad. Take the fitted line
back to the window's first sample. Its height there must be at most 10 m (33 ft) above the pad's.
Bad readings on the pad lift only such a window. A top read from a window wholly above the pad isn't read
again by this rule.

This matters for a barometer whose reading stalls in the coast: for a few samples it climbs far slower than
the rocket, then carries on. One public log, NDRT 2020's, does that about every 0.65 s (measured once, not
committed). With the rule on every fall, as it first merged, the speed's swing back up after each stall read
as a new climb. The log was cut at 13.99 s on its own clock, 3.1 s before its apogee there. Its committed cut
is at 7.39 s on that clock: 6.90 s after liftoff, which the log puts at 0.49 s.
Its prediction from the boost then read nearly the whole climb. Its error looked smaller for the wrong
reason: 0.7% high, not 3.6% low (run once, not committed;
[#1771](https://github.com/nrdptel/fusionspace-eridanus/issues/1771)).

A test flies two synthetic logs that stall like this, one keeping the lag and one catching up. The first is
cut at the same sample as the log without the stalls, the second within three samples of it. With the rule
on every fall the first was cut about 11 s late (19.65 s against 8.65 s; run once, not committed). A short burn's own top can be read from a window that reaches
back to the pad, and then its coast's stalls can still read as new climbs. On twelve synthetic logs with no drag and
burns of 0.3 to 2.8 s, stalls move the cut from 0.40 s earlier to 0.30 s later. None runs on into the
coast ([#1774](https://github.com/nrdptel/fusionspace-eridanus/issues/1774)). [What a moved cut does](#what-a-moved-cut-does)
flies them, and the same climbs with drag. Burns under 0.3 s weren't tried, and twelve logs are a sample, not a bound.

A fast climb doesn't stand still before its cut. A reading that dips in the boost can bring the speed
under 5 m/s (16.4 ft/s), and the pad is then read again there; the dip test below still finds every cut after burnout.
Two figures back the 5 m/s (16.4 ft/s), each measured once on sets A and B's first 200 synthetic flights and not committed.
No speed from liftoff to the cut read under 17.6 m/s (57.7 ft/s), and 98.8% and 98.4% of the pad's windows read still.
A climb whose top speed is under about 22 m/s (72 ft/s) reaches 5 m/s (16.4 ft/s) before its cut.
That is 5 m/s (16.4 ft/s), plus the 10 m/s (32.8 ft/s) fall, plus 0.75 s of gravity; drag raises it a little.
Such a slow climb is now refused as never lifting off; the walk before this rule cut some (measured once, not committed). A test refuses a climb whose top is 18 m/s (59 ft/s) and cuts one at 30 m/s (98 ft/s). After burnout gravity alone
takes 9.8 m/s (32.2 ft/s) off the speed every second, drag more, so the speed keeps falling. A
barometer's reading can dip during the boost and catch up
([#1307](https://github.com/nrdptel/fusionspace-eridanus/issues/1307)). In the burns of the seven public flights'
logs compared first, the speed fell that far for up to 0.48 s, then recovered (measured once). The deepest such
fall was 63.2 m/s (207 ft/s), a one-off measurement not committed. The 0.75 s passes such a
dip. The catch-up can read above the true speed. On 324 of the 1,826 dipped logs below a fall lasted over 0.5 s, likely the fall back from that overshoot (not traced). But on the synthetic dips the speed
had begun to rise again while the motor burned, so it wasn't the lowest of the last 0.75 s. So on the
synthetic flights' motors the cut comes after burnout, and the log keeps the start of the coast. The log up to the cut is fitted, and the fit
flown on to apogee.

**What gets no cut.**

- A GNSS tracker's log. In the boost a receiver's altitude can drop out or lag the climb
  ([GNSS in the boost](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/gnss-in-boost.md)).
  One flyer reports a lag of up to 440 m (1,444 ft).
- A barometer's log whose fitted climb speed reaches 227.7 m/s (747 ft/s) before the cut, Mach 0.8 in the
  coldest air. Nearer the speed of sound ([transonic](../glossary.md#transonic-and-supersonic)
  flow), the pressure at the port may stop following the height. The analyzer withholds its top
  speed there too.
- A log sampled slower than 8 or faster than 500 times a second.
- A log that never climbs 10 m (32.8 ft) above where it last stood still.
- A climb whose top speed is under about 22 m/s (72 ft/s): it stands still again before its cut.
- A log whose speed never drops as far as the cut needs for 0.75 s.
- A log whose top speed's window reaches back to the pad, and whose later half or next window reads too much
  slower than the top (above). Bad readings before a
  short burn do this, and so does a deep dip.

[Set A](synthetic-flights.md#the-sets)'s first 200 synthetic flights are mostly fast. Of them, 52
were cut, each after the true peak of its vertical speed. Each cut came 1.09 s to 2.30 s after
burnout. 43 GNSS logs and 105 fast flights were refused. Flown on the forces before [ADR-490](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md), the slowest of those truly peaked at
221.3 m/s (726 ft/s). The fitted speed reads a little above the true one. Five single bad readings were tried, 12 to 100 m (39 to 328 ft) off. They sat at
the pad, the first sample, or halfway or four fifths through the burn. They moved the cut on 6 of the 260 spiked logs of cut flights (785 in all), none by more than 0.70 s (measured).
The same five were then tried as two and as three bad readings in a row. Of the 260 logs of cut flights at each length, two in a row
moved 9 cuts, by as much as 0.10 s, and left 1 log uncut. Three in a row moved 22, by as much as 1.35 s. Three in a row also left 41 of
those 260 logs uncut: the speed then read past 227.7 m/s (747 ft/s), so they were refused. Every cut in these
runs still came after the peak and after burnout. Four or more in a row weren't tried in those runs; the sweep below goes to eight. Steps up on
the pad that stay were tried too, from halfway through it, on the 157 barometer logs of those 200 flights. Steps of 8 m (26 ft), 12 m (39 ft), 30 m (98 ft) and 60 m (197 ft)
each cut the same 52 flights, at the same sample as without the step. They were refused for their speed on the other 105. A test pins
that each cut lands at the clean log's sample; the counts are measured.
A step of 100 m (328 ft) was refused on all 157. Before the pad was read where the line stood still,
steps of 12 to 60 m (39 to 197 ft) cut 142 of those logs before the peak. That was measured once, not committed.

A test flies three logs it builds, each with a blip on the pad faster than the flight's top speed.
A fourth has a 15 m (49 ft) step. Each is now cut where its clean log is, the same log without the bad
readings. Before, all four were cut
early, two of them before burnout, one 0.05 s after ignition. The test also moves the bad readings
across the pad, starting them anywhere from 1.50 s to 2.95 s, with ignition at 3.0 s. It adds two harder climbs
to 80 m/s (262 ft/s). One accelerates at 80 m/s² (8 g) for 1 s, the other at 160 m/s² (16 g) for 0.5 s. Each of the 1,440 logs is cut
where its clean log is, after its peak and burnout, or refused for its speed. A cut log's top speed is its clean log's.
The test prints how many were refused: 24.

A second test flies seven logs from [#1441](https://github.com/nrdptel/fusionspace-eridanus/issues/1441), the
issue that found such logs cut early. Their bad readings start 0.05 to 0.35 s before ignition. Each is now
cut where its clean log is, with its clean log's top speed. Before the rule for a fall that climbs back, a test
pinned two of them cut early. Both were the flight whose thrust tails off slowly, each cut before its burnout.

A sweep then varies the rate and the run. Of its 6,144 logs, 40 are still cut at another sample than their clean
log's, 13 early and 27 late. It flies the first test's six flights (the four logs and the two harder climbs) at 10,
about 14, 20 and 50 samples a second. Each log has 1 to 8 bad readings in a row, up or down, each reading off by the
flight's own amount, 15 to 100 m (49 to 328 ft). The step's flight has a step that stays instead. They start from
0.6 s before ignition to 0.15 s after it. 5,474 logs are cut where their clean log is, and 467 are refused for their
speed. Every log with all its bad readings on the pad is cut where its clean log is or refused for its speed. Before
the pad followed the line down and such a top was refused, 24 of them were cut elsewhere. Those
were runs of five or more 60 m (197 ft) high on the two harder climbs. The others have a bad reading at or after
ignition, or a run ending at the sample just before it. Among them, 163 are refused for a top read across the pad
and 40 are cut elsewhere. The test pins these counts as bounds, and fails if any grows.
Those logs are open in [#1774](https://github.com/nrdptel/fusionspace-eridanus/issues/1774).

Without the height rule, three readings 12 m (39 ft) too high
in a row on the pad gave 33 cuts before the speed's peak, of the 157 logs spiked
there (all but the 43 GNSS logs; measured once, not pinned by a test). 32 came
before ignition, the other 0.04 s after it, and all 2.4 to 7.9 s before burnout. A test pins the order, the
spikes, the place of every cut and at least 51 cuts; the counts and times are measured.

A third test puts a dip in each cut flight's height: 0.2 to 0.6 s long, 10 to 40 m (33 to 131 ft) deep. It starts at
ignition, or 0.3 or 0.6 of the way through the burn. Of 2,340 dipped logs, 1,826 have a speed that falls by the
cut's amount (10% of the top, at least 10 m/s (33 ft/s)) before burnout. 1,586 of them were cut, 0.14 s to 2.30 s
after burnout. 150 were refused at the speed limit, which a catch-up can reach, and 90 for a top read across the pad
(above). None was cut in the burn. On 1,282 dipped logs every fall lasted 0.5 s at most and recovered in the burn,
as the public logs' did. Those falls went as deep as 95.8 m/s (314 ft/s), past the public logs' 63.2 m/s (207 ft/s).
On 220 more a fall still ran at burnout. Its depth takes in the coast's, so it isn't counted. A fall ends where the
speed comes back within the cut's fall of its top. It also ends where it climbs back from its lowest as a new climb,
if its top's window reached back to the pad. Of the 1,586 cut, 1,256 were cut at the same sample as the flight
without its dip, none later and the rest earlier.

Those logs hold the 2 to 10 s their logger ran on the pad. The test also writes each as [its family's files start](synthetic-flights.md#the-clock-and-the-files-start),
most within a second of liftoff. Then 1,617 have such a fall. 1,361 are cut, 1,047 of them at the same sample as the flight without its dip and none
later. 149 are refused at the speed limit and 107 for a top read across the pad.

**Why it can be trusted not to peek.** A test replaces every sample's value and time after the
cut with noise, and the prediction stays the same, bit for bit. It runs on three logs, one with a GNSS
receiver's channels beside its barometer. Letting the prediction read half a second more changes
it. A channel on a clock of its own is cut at its first time past the cut or out of order; the samples before that are read wherever the file puts them. Run
`cargo test -p fusionspace-hpr-forensics boost`.

**A worked example.** NDRT 2020's motor burns 3.43 s. Its barometer's log is cut 6.94 s after
liftoff, its climb speed at least 10% below its 168.5 m/s (553 ft/s) top for 0.75 s. That top
is 1.4 s into the coast, a reading above the speed at burnout. So the cut comes about 3.5 s after the burn ends. The fit to the log
up to there flies on to 1,270 m (4,170 ft), as the barometer reads it. The log's apogee is 1,320 m
(4,332 ft): the prediction is 3.5% low. The forward simulation, nothing fitted, reads 1,460 m
(4,790 ft), 10.4% high. ERA5's wind, averaged and held constant with height as the fit holds it,
moves it down 3.8 points: the rocket reaches 1,410 m (4,630 ft), 6.6% high. Fitting the boost
moves it down further, past the log, to the 3.5% low. The log up to the cut says
little of the drag, so the fit leaves it at 0.94, near the 1 it was told. It reads the impulse
as a factor of 0.952. The whole log reads the impulse 0.95 and the drag 0.70. Each percentage is the report's, from the heights before they are rounded. The other flights are in
([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/from-boost.md)).

### What a moved cut does

Bad readings near ignition, and a barometer that stalls in the coast, can still cut a log early or late. This section sizes what
that does to the predicted apogee, so you can judge a prediction from a log that holds some. The figures are what one test
prints, `a_moved_cut_moves_the_predicted_apogee_little_and_the_bad_readings_more` in
[`boost.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-forensics/src/boost.rs). It fails if a range grows by more than about a tenth of a point.

The test builds each log by hand, climbing straight up, and predicts it with a simple model of the same climb. The *clean
log* is the same flight without the bad readings. Each log is predicted three times: with the drag told right, 20% too high and 20%
too low. The runs of bad readings are 8 to 60 m (26 to 197 ft) off and one to eight readings long, on six climbs to 79 to
194 m/s (260 to 637 ft/s). Four of the climbs have the drag of a 54 mm (2.1 in) rocket of 1 kg (2.2 lb), and two that of a
98 mm (3.9 in) rocket of 10 kg (22 lb). On the logs that flew no drag, the 20% is of the small rocket's.

In the table a minus sign means a cut that came early, or a predicted apogee lower than the clean log's. *The cut alone*
is the clean log, read up to where the bad log was cut. *As logged* is the bad log itself.

| Logs | Cut moved by | The cut alone | As logged | No prediction |
|---|---|---:|---:|---|
| Low runs that go past ignition | −1.10 to +0.30 s | −1.9% to +2.6% | −3.0% to +13.1% | 414 of 4,434 |
| High runs that go past ignition | −0.05 to +1.40 s | −1.7% to +0.6% | −12.0% to +2.3% | 1,053 of 5,727 |
| Low and high runs that end by ignition | not moved | none | −3.0% to +4.2% | 276 of 2,301 |
| Stalls in the coast, the small rocket's drag | −0.40 to +0.50 s | −0.8% to +1.0% | −18.5% to +0.4% | 0 of 36 |
| Stalls in the coast, no drag | −0.40 to +0.30 s | −2.1% to +2.3% | −27.5% to +6.5% | 0 of 36 |
| Runs 60 m (197 ft) off across a 0.5 s burn, no drag | −0.07 to +0.40 s | −0.3% to +0.5% | −1.5% to +1.6% | 834 of 1,131 |

The last column counts the predictions that fail once a log is cut, of three to a log. Logs that can't be cut aren't counted. Every cut falls after burnout.

So where the cut lands matters little: 3% of the apogee at most. For 129 predictions from low runs the cut came so early that the clean
log held too little to fit. Those have no size. The bad readings matter more, because the fit reads them
too ([#2059](https://github.com/nrdptel/fusionspace-eridanus/issues/2059)). The largest errors from low ones put the
predicted apogee high, and those from high ones put it low. In the last row every log whose cut moved is still cut. The fit then refuses to predict it, so none of those
gets a prediction. Its *as logged* range is of the logs cut where their clean log is.
A barometer that stalls and keeps its lag reads every later height low, its own apogee too. Cut where its clean log is, such a log is
still predicted up to 27.5% low. That error is the barometer's, not the cut's.

> **How far to trust it.** These are sizes from logs built by hand, not from flights. Each log has 0.3 m
> (1 ft) of noise in its height. The model that fits it is the one that made it, with its drag known to 20%. A real flight's
> prediction may move more, and other climbs can move the cut further. No real log has been checked for such a run, so look at a log's heights near ignition
> before you rely on its prediction.

## Sources

- K. Levenberg, "A method for the solution of certain non-linear problems in least squares",
  *Quarterly of Applied Mathematics* 2, 1944.
- D. W. Marquardt, "An algorithm for least-squares estimation of nonlinear parameters", *Journal of
  the Society for Industrial and Applied Mathematics* 11, 1963.
- W. H. Press et al., *Numerical Recipes*, §15.5: the damped normal equations and the covariance.
- D. S. Wilks, *Statistical Methods in the Atmospheric Sciences*, 3rd ed., Academic Press, 2011,
  eq. 5.12: a correlated series' effective number of independent values.
- IEC 61400-1:2019, *Wind energy generation systems, part 1: design requirements*, §6.3.2.2: the
  normal wind profile, a power law of exponent 0.2.
- [ADR-316, the fit's decisions, with the measurements behind them][adr-316].
- J. Geweke, "Bayesian inference in econometric models using Monte Carlo integration",
  *Econometrica* 57(6), 1989, pp. 1317–1339: importance sampling, and a proposal's tails.
- L. Kish, *Survey Sampling*, Wiley, 1965: the effective sample size of weighted draws.
- M.-S. Oh and J. O. Berger, "Adaptive importance sampling in Monte Carlo integration", *Journal
  of Statistical Computation and Simulation* 41, 1992: widening the draws from a pilot's.
- [ADR-317, the Bayesian option's plan][adr-317].
- [ADR-320, the Bayesian option's decisions, with the measurements behind them][adr-320].
- J. A. Hartigan, "Using subsample values as typical values", *Journal of the American
  Statistical Association* 64, 1969, pp. 1303–1317: the exact sign-flip interval the public
  flights' report gives on the prediction's difference from the forward simulation.
- [ADR-325, the public flights' prediction, with the measurements behind it][adr-325].
- B. Efron and R. J. Tibshirani, *An Introduction to the Bootstrap*, Chapman & Hall, 1993, §13.3:
  the collection's percentile interval.

[adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
[adr-316]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0316-m7-3b-the-least-squares-fit.md
[adr-317]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0317-m7-3c-in-two-the-sampler-then-the-test.md
[adr-320]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0320-m7-3c2-the-bayesian-option-in-two-blocks.md
[adr-321]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0321-m7-3c4-in-three-the-track-as-a-receiver-reads-it.md
[adr-382]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0382-the-fits-wind-scan-on-a-log-with-a-track.md
[adr-325]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0325-m7-3d2-the-public-flights-prediction-from-the-boost.md
[adr-483]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0483-synthetic-loggers-written-like-their-families-files.md
[adr-368]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0368-the-fits-drag-interval-fails-set-bs-test-on-the-default-flight-recorded.md
[adr-384]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0384-m7-3g-in-three-the-split-by-the-residual-measured.md
[adr-385]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0385-m7-3g2-a-second-rule-passes-every-row-and-fails-a-class.md
[adr-495]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0495-the-fits-wind-toward-the-east-fails-set-as-test-recorded.md
[m7-3c4]: ../decisions-and-roadmap.md#m7-3c4
[m7-3c6]: ../decisions-and-roadmap.md#m7-3c6
[m7-3c7]: ../decisions-and-roadmap.md#m7-3c7
[report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fit-intervals.md
[slice]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fit-intervals.slice.json
