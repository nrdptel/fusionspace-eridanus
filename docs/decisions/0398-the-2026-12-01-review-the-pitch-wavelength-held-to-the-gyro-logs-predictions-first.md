# ADR-398: The 2026-12-01 review: the pitch wavelength held to the gyro logs, predictions first (2026-12-01)

- **Status:** accepted; promotes [M2.19][m2-19] to the [queue][queue], thirteenth, after [M2.18][m2-18] (the top speed against the logs), in two increments: [M2.19a][m2-19a], the reading, its check and the predictions merged first, then [M2.19b][m2-19b], the errors, for HPR Sim and OpenRocket 24.12; makes the [release estimates][estimates] again, which moves four of the five later (decision 6).
- **Summary:** A stability margin says where the air pushes. No scoreboard row checks it against a flight. A rocket knocked off its path swings about it, and the distance it flies in one swing depends on its margin, its normal-force slope, its pitch inertia and the air, not on its speed. This record promotes an idea held since 2026-10-03: that distance, read from a log's rate gyro and its barometer, set against each program's own, fingerprinted before any error. The rows are `accuracy.pitch-wavelength` and `bias.pitch-wavelength`. At most 32 flights the collection keeps carry such a gyro.

[m2-19]: ../decisions-and-roadmap.md#m2-19
[m2-19a]: ../decisions-and-roadmap.md#m2-19a
[m2-19b]: ../decisions-and-roadmap.md#m2-19b
[m2-18]: ../decisions-and-roadmap.md#m2-18
[m2-18a]: ../decisions-and-roadmap.md#m2-18a
[m2-15a]: ../decisions-and-roadmap.md#m2-15a
[m2-14]: ../decisions-and-roadmap.md#m2-14
[m2-3d4]: ../decisions-and-roadmap.md#m2-3d4
[m0-9g]: ../decisions-and-roadmap.md#m0-9g
[queue]: ../ROADMAP.md#queue
[ideas]: ../research/ideas.md
[idea]: ../research/ideas-flight-data.md
[note]: ../research/pitch-wavelength-from-gyro-logs.md
[estimates]: ../research/release-estimates.md
[plan]: ../plan.md#when-each-release-may-come
[flight]: ../physics/flight.md
[metrics]: ../physics/metrics.md
[aero]: ../physics/aero.md
[synthetic]: ../physics/synthetic-flights.md
[reading]: ../physics/log-readings.md#each-reading
[stability]: ../stability-in-flight.md
[trust]: ../trusting-a-simulation.md
[accuracy]: ../accuracy.md
[score]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/scoreboard.md
[fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md
[or3515]: https://github.com/openrocket/openrocket/issues/3515
[adr-151]: 0151-hpr-sim-fixtures-joins-the-reference-library-as.md
[adr-279]: 0279-the-2026-10-17-review-fin-flutter-held-to-measurement.md
[adr-322]: 0322-the-2026-11-05-progress-review-accuracy-before-reader-facing-work.md
[adr-332]: 0332-m2-7-in-two-the-halves-and-the-fits-guard-then-predictions-first.md
[adr-333]: 0333-m2-7b-new-flights-predicted-first.md
[adr-352]: 0352-the-2026-11-16-review-speed-off-the-rail-held-to-accelerometer-logs-predictions-first.md
[adr-360]: 0360-the-2026-11-19-review-drag-in-the-coast-held-to-accelerometer-logs-predictions-first.md
[adr-388]: 0388-the-2026-11-28-review-the-top-speed-held-to-the-logs-predictions-first.md
[adr-393]: 0393-m0-9g4-the-digits-check-and-the-pages-in-seventeen.md

**Context.** Each review raises one bar on accuracy against real flights while the project has
no outside users ([ADR-322][adr-322]). The rows on the [scoreboard][score] and the seven
milestones promoted since 2026-11-11 score how high a rocket goes, how fast it comes down, where
it lands, how fast it leaves the rail, its drag in the coast, its next flight's height, when it
reaches the top and how fast it goes. None scores whether it is as stable as the simulator says.

A flyer leans on that number. `hpr sim`'s readout leads with the stability margin, [a guide of
its own](../stability-for-certification.md) covers checking it for a certification flight, and
[the stability guide][stability] sets HPR Sim's center of pressure against a wind tunnel's. A
wind tunnel is not a flight. The guide's last section says what it leaves out: how a disturbed
rocket in flight settles.

The question became pressing in November. OpenRocket's 26.11 beta replaced Barrowman's factor
for how the body raises the fins' normal force with the model of NACA Report 1307, and one
reporter's margin rose by about a caliber ([openrocket#3515][or3515]). The one reply so far, on
2026-11-30, says OpenRocket has never had an option to go back. HPR Sim and OpenRocket 24.12 both
use Barrowman's factor ([the aerodynamics page][aero]). When 26.11 is released, a flyer may see
two tools about a caliber apart on one design, and nothing measured in flight says which is
nearer.

A flight can say. A rocket knocked off its path swings about it, and [a note written for this
review][note] works out what the swing holds. With $K_1$ the restoring moment for each radian
of angle of attack and $I$ the pitch inertia, the swing's frequency is $\sqrt{K_1/I}$ over
$2\pi$. $K_1$ grows as the speed squared, so the distance flown in one swing, the pitch
wavelength, does not depend on the speed:

$$
\lambda = 2\pi\sqrt{\frac{2I}{\rho A \sum C_{N\alpha i} \ell_i}}
$$

Here $\rho$ is the air's density, $A$ the reference area, $C_{N\alpha i}$ each part's
normal-force slope and $\ell_i$ its lever arm aft of the center of mass. The sum is the slope
times the margin's length. A margin one caliber larger shortens the wavelength by 11% on a 4
caliber margin and by 18% on a 2 caliber margin, the slope held fixed. If the extra caliber
comes from a larger fin slope, the slope grows too, and the wavelength shortens by more.

Three things exist today.

- **The logs.** 32 of the private collection's 72 flights that its manifest doesn't exclude have
  a log with a three-axis rate gyro, 16 in the calibration half and 16 in the held-out half
  ([the note][note], counts only). By sample rate, 16 log at 100 Hz or more, 1 between 30 and
  99 Hz, 10 between 15 and 30 Hz and 5 under 15 Hz. The [fixture report][fixture] compares 60 of
  the 72. An uncommitted pass put 28 of the 32 among those 60, so [M2.19a][m2-19a] states its
  own count. The analyzer keeps a gyro's columns from most of its readers as angular rates. No
  reading and no fit uses one, so these traces have fed no number the project has published.
- **The simulator's swing.** HPR Sim's flight is checked against the linear model the formula
  comes from, in a test with no drag or gravity: at 100 m/s (328 ft/s) the model's period is
  1.44954 s and the flight's 1.44965 s ([the flight equations][flight]). Its metrics give the pitch-moment slope through the climb
  ([the metrics page][metrics]), and the mass properties give the pitch inertia at any time. No
  function gives a wavelength or a frequency, and the metrics page lists a damping ratio as left
  out.
- **One public flight, looked at.** On Macie XL's second flight, logged at 100 Hz, the pitch and
  yaw rates swing through the 11 s of coast looked at ([the note][note]). The strongest line of
  the spectrum falls from about 2.7 Hz to under 1 Hz as the rocket slows. The distance flown in
  one swing has a median of 48.8 m (160 ft) on the pitch axis and 40.9 m (134 ft) on the yaw
  axis, over nine windows. The stored OpenRocket run in the same repository gives 43.2 to 46.4 m
  (142 to 152 ft) by the linear model, between the two. Window by window the look scatters from
  32 to 63 m (105 to 208 ft). The log's own tilt column runs from 14° to 63° through those
  windows, so the height climbed is 3% to 23% short of the distance flown. It is a crude
  spectrum with no interval, on a flight chosen because its files are public.

So the swing is there to read, and a crude reading is far too coarse to score a simulator or
to show the speed dropping out. The reading has to be built and checked first.

Nine hazards shape the rule.

- **A frequency mostly measures the speed.** The swing's frequency goes as the speed, and both
  programs' apogees run high on the collection, by +8.01% and +6.72% on average
  (`bias.collection`). A frequency compared at one time would mix the stability model's error
  with the speed's. So the reading is the wavelength, and the prediction is a wavelength too.
  The slope still changes with the Mach number, so a speed error leaks in where it changes
  fast; the check's line on impulse sizes the leak.
- **The wavelength is a distance flown, and a log gives heights.** A barometer's heights are
  short of the path by the cosine of the climb's tilt, and off by the day's air. On the public
  flight the log's tilt runs from 14° to 63° through the windows looked at, and the stored
  run's axis is 4° to 22° off vertical at nine times in them. A prediction that flies straighter
  than the rocket did would climb more height in each swing and read long, which would hide a
  short one. So each side's distance is built from its own tilt: the log's from the log, and
  the prediction's from its own flight. Neither side borrows the other's tilt. The day's air
  enters both sides the same way.
- **Two loggers, two clocks.** The gyro and the barometer may be different loggers. On the
  public flight they are, 0.50 s apart. The reading's interval must carry the clocks' offset.
- **A rolling rocket turns its axes.** One body axis of a rolling rocket shows the swing shifted
  by the roll rate. The reading takes the two transverse axes together, turned back through
  the roll the third axis measures. Where the roll rate
  nears the swing's frequency the two motions couple and the linear model is not the flight, so
  those windows are refused.
- **The swing is small and damped, and may be driven.** On the public flight it is 1.0 to 2.8 rate units
  (rms). A swing is damped, and gusts may start it again, so the spectrum's strongest line
  may be a driven response, off the free frequency. The check below bounds how far, on the
  gusts it names.
- **Slow loggers.** 15 of the 32 flights log under 30 Hz. A swing at 3 Hz has 3 to 7 samples a
  cycle at 10 to 20 Hz.
- **The wavelength holds more than the center of pressure.** It holds the pitch inertia, which
  comes from the design file's masses and not from the built rocket, and the normal-force
  slope. An error in it is not the margin's alone (decision 4).
- **Short is the flattering side.** A predicted wavelength shorter than the log's says the
  simulator holds the rocket stiffer than it flew: a larger margin or slope, or less inertia.
- **The burn is another problem.** Under thrust the mass, the center of mass and the inertia
  change and the jet damps the swing. The reading is taken in the coast only.

**Decision.**

1. **M2.19, the pitch wavelength against the gyro logs, in two increments.** M2.19 is met when
   both are.
   - **M2.19a, the reading, its check and the predictions.** *Done when:* a pull request of its
     own merges them, and computes no error.
     - **The reading.** The analyzer gains the pitch wavelength: over a window of the coast, the
       distance flown over the swings counted, with a 90% interval. The distance is each step
       of height, from a barometer's track the analyzer's rules trust there, over the cosine of
       the tilt at that time. The tilt is the angle of the rocket's long axis from vertical,
       from the gyro's three rates integrated from the attitude the log's own accelerometer
       gives at rest on the pad, or the logger's own tilt where the log carries one; the
       record says which. The swings are counted from the gyro's two transverse axes
       taken together, turned back through the measured roll. The window, the tilt, the count
       and the interval follow a rule that reads the log alone.
       The interval carries the clocks' offset where the gyro and the barometer are two
       loggers. [The readings page][reading] gains its row, with the linear model's source
       cited from a document read for it.
     - **What it refuses.** A flight with no three-axis rate log; a log that gives no tilt,
       having none of its own and no attitude at rest on the pad or no documented unit for the
       rates to integrate; a coast with no swing above the gyro's noise; a window where the
       roll rate nears the swing's frequency; a swing with too few samples a cycle; a window
       with no trusted height; a window where the tilt passes a bound set above 20°; a window where the
       barometer's climb rate falls under a bound, as it does near apogee. Each bound is a
       number the rule states, and each refusal gives its cause. No refusal is decided from a prediction or an
       error.
     - **The predictions.** Each program's prediction is its own wavelength over the same
       window of time since liftoff: its distance flown there over its swings. The distance is
       built as the log's is. The height is what its flight climbs, flown as the fixture report
       flies it with nothing deployed, turned into what the log's altimeter would read in the
       day's air, the flight's ERA5 profile for both programs ([M2.18a][m2-18a] does the same).
       Each step of it is taken over the cosine of that flight's own tilt. The swings are the integral over the window of the
       damped frequency of the linear pitch model, built at each instant from the program's own
       normal-force slopes and their stations, pitch damping, mass, pitch inertia, speed and
       air. HPR Sim's is the one at this increment's merge. OpenRocket 24.12's is from the
       oracle's run, and the change that stores what the model needs against time merges here.
       A test shows HPR Sim's own flight, disturbed in still air, turning the swings its linear
       model counts, to within the 1% the check's Zero line allows. Where OpenRocket's own flight swings enough to read, its swings read by
       the log's rule are shown beside and not scored. A prediction takes from the log only the
       window's two times, the altimeter's kind and the two loggers' clock offset. A test shows
       the prediction unchanged when the gyro's rates inside the window are replaced, the window
       kept. A prediction reads only the flight's plan, the fields [ADR-333][adr-333] lets a
       prediction read, the design file, the motor file and the day's ERA5 file.
     - **The error.** The predicted wavelength less the log's, over the log's. A prediction is
       short when it is below the log's reading, and short is the flattering side.
     - **The synthetic check.** [The synthetic logs][synthetic] carry no gyro today. They gain a
       rate gyro's three channels: the flight's body rates through a noise, a bias, a logger
       family's sample rate, a scale error and a mounting a few degrees off the axes. The flights are flown
       through `hpr-atmos`'s Dryden gusts over a range of strengths the record states, so the
       swing is driven as a real one may be. Before any record is written,
       the comparison is run on these logs with the flight that made each log as its
       prediction, so the true error is zero. The set has at least 300 readings, counted after
       the rule's refusals, and at least 50 readings at each of these levels: sample rates of
       100 Hz or more, of 15 to 30 Hz and under 15 Hz; a roll rate above a tenth of the swing's
       frequency; the gyro and the barometer on two clocks; and climbs whose mean tilt over the
       window is 20° or more. Each interval of a mean below is made by resampling logs, and
       the set grows until each is as narrow as its line asks. Five lines:
       - *Coverage.* The share of readings whose interval holds the prediction isn't below 90%
         by a one-sided exact binomial test at the 5% level, and each level passes the same
         test. Only a sample-rate level may be refused whole, by a bound the log alone gives;
         its logs are then counted with the refusals and the record names the bound. The
         rolling, two-clock and tilted levels each keep their 50 readings.
       - *Zero.* The mean error's 95% interval holds zero and reaches no further than 1% of the
         wavelength either side of the mean; the set grows until it is that narrow. On each
         level the mean error's interval holds zero too, at 95% over the levels together (each
         at 1 − 0.05/k for k levels).
       - *Sign.* A test pins which sign means short, on cases that include a prediction equal
         to its reading.
       - *Stiffness from speed.* Against the same logs, predictions flown with every fin's
         normal-force slope raised by 25% have a mean error whose 95% interval is below zero.
         Predictions flown with 10% more impulse have a mean error whose 95% interval lies
         within 2% of zero, and the two intervals don't overlap. This line shows that the
         comparison answers to the stability model and not to the speed.
       - *Tilt.* Against the tilted level's logs, predictions flown in still air from a
         vertical rail, which climb straighter than the logs' flights did, have a mean error
         whose 95% interval lies within 2% of zero. This line shows that a prediction's
         straighter climb does not read as a longer wavelength.

       Five wrong comparisons each fail a line named for them. One that reads one body axis
       alone fails Coverage or Zero on the rolling level. One that scores the swing's frequency
       at a matched time, and not the wavelength, fails Stiffness from speed. One that builds
       the prediction on the inertia at liftoff, motor full, fails Zero. One that flips the
       error's sign fails Sign and Stiffness from speed. One that takes the height climbed for
       the distance flown fails Tilt on the log's side and, on the prediction's side only, Zero
       on the tilted level.
     - **The record.** For each flight in the manifest one record holds: its id; its plan; the
       SHA-256 fingerprint (a hash that changes if one byte does) of its design file, of its
       motor's file and of its ERA5 file; the commit that flew it; the gyro's log and the
       barometer's; the window; the reading with its interval, or the cause it is refused; each
       program's prediction, or the cause it has none; and its cause if it is left out. A
       flight that is refused or left out keeps its record. A record is never written over an
       older one. No plan field is changed for this comparison.
     - **The seal.** As [M2.15a][m2-15a]'s ([ADR-360][adr-360]): each record's SHA-256 merged
       in a list of its own, and a digest of the sorted ids beside it, both read at the merge
       base.
     - **The public flights.** Each of the 12 gets a record sealed the same way. Macie XL's
       second flight is marked as not predicted first: [the note][note] looked at its swing
       beside a simulation.
   - **M2.19b, the errors.** *Done when:*
     - The fixture report computes each error from the records [M2.19a][m2-19a] merged. The
       run stops, comparing nothing, when a sealed flight's record is missing, isn't on the
       list read at the merge base as [ADR-333][adr-333]'s is, doesn't match its hash, or is
       of another plan, design file, motor file or ERA5 file than the flight compared, as
       [M2.14][m2-14]'s run stops ([ADR-352][adr-352]). A figure from the model as it then
       stands may be shown beside, marked as not the prediction.
     - The report gives, as aggregates, for each program over the flights that both fly and
       that have a reading:
       - the flights compared;
       - the mean absolute and the mean signed error, in percent of the reading, each mean
         with a 95% interval made by resampling flights and by resampling designs
         ([ADR-279][adr-279]);
       - how many predictions are short and how many long, and the largest short error;
       - the median half-width of the readings' intervals;
       - how many readings have the prediction inside their interval, out of how many.
     - It gives the same aggregates on each half of the collection ([ADR-332][adr-332]) and
       for each sample-rate level of the synthetic check, each beside the whole.
     - Every flight in the collection's manifest that isn't compared is counted by cause, so
       the compared and the not compared add up to the manifest.
     - The public flights get the same aggregates, those not predicted first marked.
     - The scoreboard gains `accuracy.pitch-wavelength`, the mean absolute error in percent of
       the reading, lower better, and `bias.pitch-wavelength`, the mean signed error, nearer
       zero better, each for HPR Sim and OpenRocket 24.12. Both rows give the count of flights
       and the median half-width of the readings' intervals. The bias row says that a short
       prediction is the flattering side, and that the wavelength holds the pitch inertia and
       the normal-force slope as well as the margin.
     - The scoreboard's check holds HPR Sim's two cells by the calibration half's figures, as
       it holds `accuracy.collection` ([ADR-332][adr-332]); OpenRocket's are shown, not held.
     - The report sets decision 3's predictions beside what was measured, each marked held or
       not.
     - [The stability guide][stability], [the guide to trusting a simulation][trust] and [the
       accuracy page][accuracy] state the measured errors, the largest short one, how many
       flights they rest on, how wide the readings' intervals are and what the figures leave
       out.
2. **Thirteenth in the queue,** after [M2.18][m2-18] and before [M2.3d4][m2-3d4], a stage's
   override that adds to its parts. It needs no reading the milestones ahead of it add. It
   follows them because reviews add their promotions in the order made.
3. **The prediction, written before any error.** Both programs read the same design file and
   use the same factor for the body's lift on the fins. Nothing measured says which way that
   factor errs in flight. OpenRocket's change holds that it is too small, which would make both
   programs' wavelengths long. The public flight's look doesn't say: its two medians, 48.8 and
   40.9 m, sit either side of the stored run's 43.2 to 46.4 m. So, on the calibration half's
   flights compared:
   - each program's mean signed error is above zero, the predictions long;
   - HPR Sim's mean signed error is between 0% and +15%;
   - the two programs' mean signed errors differ by less than 5 points;
   - HPR Sim's mean absolute error is under 20%.

   These are this record's judgment and not a fit. The sign is a guess from one tool's change
   of model. A margin a caliber larger than a program holds leaves its wavelength 15% long on a
   3 caliber margin, the square root of 4/3, and the 15% is that. The 5 points rest on the two programs
   sharing the file and the factor; their inertias and body lift may differ by more.
4. **What the rows can't say.** They don't measure the center of pressure. The wavelength holds
   the margin times the normal-force slope, over the pitch inertia, and the inertia is the
   design file's, not the built rocket's. An error can be any of the three, or the center of
   mass, which moves two of them. They say nothing of a flight that flew straight, since a
   reading exists only where the rocket swings, nor of the burn, nor of angles of attack past
   the small ones a coast's swing reaches. They are the coast's, at its speeds, below where the
   analyzer withholds a barometer's heights. The distance flown rests on a tilt integrated from
   the gyro or taken from the logger, and on the rocket pointing along its path through the air, which holds only on
   average. The damping is not scored. A prediction inside its
   reading's interval is not shown right. And at most 32 flights carry the gyro, 15 of them
   logged under 30 Hz, so the rows may rest on a dozen flights or fewer for each half.
5. **Nothing else moves.** No tolerance changes, this record adds no check today (M2.19b's rows
   are held only once it lands), no queued milestone's *done when* is changed and no reading the
   analyzer has is changed.
6. **The release estimates, made again.** By [the estimates' method][estimates], on this day's
   queue and at 11.6 merged increments a week (48 in the 29 days from November 2 to November
   30), the padded dates are December 26, 2026 for release 0.2, July 10, 2027 for 0.3, October
   22, 2027 for 0.4, January 16, 2028 for 0.5 and July 6, 2028 for 1.0. [The plan][plan] posts
   each as the end of its month. So 0.2 stands at the end of December 2026, 0.3 moves to the end
   of July 2027, 0.4 to the end of October 2027, 0.5 to the end of January 2028 and 1.0 to the
   end of July 2028, two months later. Three things moved them. [M0.9g][m0-9g], the figures'
   digits, was sized at 2 to 4 increments and has 11 left by its own plan
   ([ADR-393][adr-393]); sized now at 11 to 14 in a stretch whose time is doubled, it adds about
   1.6 weeks to every release. The pace fell from 12.3 a week to 11.6. And M2.19, sized at 2 to
   5 increments as each of the seven measurements before it is, in a stretch whose time is
   tripled, adds about 0.9 week to every release from 0.3 on. Without M2.19 the same arithmetic
   gives July 3, 2027, October 16, 2027, January 9, 2028 and June 30, 2028: only 1.0's month
   moves with it. 0.2's padded date is in its month's last week, so a little more work moves it
   to January.

**Consequences.**

- Whether a rocket is as stable in flight as the simulator says gets a real-flight row, with a
  cell for each program and the flattering side stated. It is the first row that reads a gyro.
- When it lands, the two cells say whether Barrowman's factor leaves the two programs long,
  short or neither on these flights. They don't say that the factor is the cause: the inertia
  and the slope are in the same number (decision 4).
- When [M2.3c3](../decisions-and-roadmap.md#m2-3c3) brings OpenRocket's newest release, its
  wavelength on the same records would say whether the 26.11 change moved it toward the logs.
  This record adds nothing to that milestone.
- The analyzer gains its first reading from a gyro and the synthetic logs their first gyro,
  both of which later readings can use.
- The rows may rest on few flights. They are honest only with the count and the readings' width
  beside them, so [M2.19b][m2-19b]'s *done when* asks for both.
- The queue grows by one entry ahead of release 0.3, the eighth such measurement not yet
  started. Four release estimates move later, one by two months (decision 6).
- The review's new ideas are in [the backlog][ideas], under its date.

**How it was checked.** The two mean errors are [the scoreboard][score]'s `bias.collection`
cells. That OpenRocket's 26.11 beta replaced Barrowman's interference factor with NACA Report
1307's model, that the reporter's stability "moved up by about 1 caliber" and the reply of
2026-11-30 are [openrocket#3515][or3515]'s text. That HPR Sim's factor is Barrowman's
straight-line fit is [the aerodynamics page][aero]'s; that OpenRocket 24.12 uses the same is
that page's citation of its technical documentation's equation 3.56 beside Barrowman's
equation 77. The linear model, its 1.44954 s and 1.44965 s are [the flight equations'
page][flight]'s; the formula's two steps are [the note][note]'s section 1, and 1 less the
square root of 4/5 is 10.6% and of 2/3 is 18.4%. The counts 83, 72, 37, 32, 16 and 16, the
rates' 16, 1, 10 and 5 and the uncommitted 28 are the note's section 3; 10 and 5 make the 15
under 30 Hz. The public flight's figures, its tilt and the stored run's angle off vertical
are the note's section 2 and its table; the square root of 4/3 is 1.155. That `hpr-atmos` has
Dryden gusts is its `dryden` module's. That no
reading uses a rate channel: `Quantity::AngularRate` is named only in `hpr-flightdata`'s log
readers and their tests, and by no file of its readings, its smoother or `hpr-forensics`. That
the synthetic logs carry no gyro: [their page][synthetic] names none, and the generator's
logger is in `hpr-forensics`. That the readout leads with the margin is the opening comment of
`hpr-cli`'s `sim_text.rs`; that the metrics give the pitch-moment slope is [the metrics
page][metrics]'s stability section. The stop rule's words are
[ADR-352's][adr-352] for M2.14b, and the record's and the seal's are [ADR-388's][adr-388]. The
scoreboard holds no `accuracy.pitch-wavelength` row and the readings page no pitch wavelength,
so both *done when*s fail today. Decision 6's 1.6 weeks is 9.5 more increments at 11.6 a week,
doubled, and its 0.9 week is 3.5 increments at 11.6 a week, tripled. The estimates' arithmetic
is in [the estimates' note][estimates], with the command that counts the 48 merges. `cargo test
-p xtask` checks that the queue's ids are open in the roadmap.
