# Fitting a simulation to a flight

`hpr fit` moves a simulation's drag, impulse, wind and mass until it passes through a log's
heights, and gives most of them a 90% interval.

This page is for a flyer who has flown a rocket and wants to know what the flight says about the
simulation of it. Seeing how far the two lie apart, with nothing fitted, is
[Comparing a flight with its simulation](comparing-a-flight.md). The method and its tests are on
[the least-squares fit's page](physics/flight-fit.md).

> **How far to trust it.** A fitted scale is the factor that best fits this one flight. It isn't the
> rocket's drag at every speed. The fit takes the design, the motor's file, the rail, the site and the air as right.
> Whatever they or the simulation get wrong goes into the scales, with nothing to say so.
> The 90% intervals were tested on [synthetic flights](physics/synthetic-flights.md) only, and no
> real flight has checked them ([what it leaves out](#what-it-leaves-out)). One fails its test:
> the drag scale's lower end reads too high more often than a 90% interval should
> ([the caveat](#the-caveat)).

The tests run the command on one public logged flight, NDRT's 2020 flight, and on the invented log
below. The project's automated checks (CI) fetch that flight's log from RocketPy's public data on
Linux, and fail there without it. CI's macOS and Windows jobs, and a machine of your own that
hasn't fetched the log, skip the public flight. That flight shows that the command runs on a real log, not
that its answer is right. Its fitted drag scale lies below 0.8, outside the range
the intervals were tested over, and prints [marked so](#the-mark-on-a-value-outside-the-tested-range).

## Run it

Give the log, then the design, its motor and the launch, as `hpr sim` takes them
([the command line](cli.md#hpr-fit)). A log that is a plain table needs `--mapping`, the file that
says which column is which ([Reading a flight log](reading-a-flight-log.md#from-the-command-line)).
This example's log is invented. It is the repository's Level 1
guide rocket flown in a 6 m/s (13 mph) wind. Its heights are read low by a chosen 4% and rounded
to a foot
([how it is made](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/logs/compare/make.py)).
The fit is told the day's wind. It also solves for a barometer's scale
([the method](physics/flight-fit.md#how-it-works)), but is told that it is 1 give or take 0.14%,
one standard deviation. That is far less than 4%.

The example's files are in the repository, not in the release's archive. Run it from a copy of
the repository (`git clone https://github.com/nrdptel/fusionspace-eridanus`), inside its folder, `cd fusionspace-eridanus`. See where
the error goes:

<!-- cli: example `hpr fit validation/fixtures/logs/compare/level-1-flown.csv validation/fixtures/ork/guides/level-1.ork --mapping validation/fixtures/logs/compare/level-1.mapping.json --wind 6`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr fit validation/fixtures/logs/compare/level-1-flown.csv validation/fixtures/ork/guides/level-1.ork --mapping validation/fixtures/logs/compare/level-1.mapping.json --wind 6
level-1-flown.csv, its simulation fitted to it
  flown: level-1.ork, [H170M-10]
  on the launch day: a wind entered of 6.0 m/s from 0°, the same at every height; the 1976 standard atmosphere's air
  each simulated height is read as a barometer on the pad would read it, as the log's is

Read from the log
  liftoff  10.10 s, within 1.04 s
           measured, from the logger's barometric altitude
  apogee   1015.6 m (3332 ft), within 77.2 m (253 ft), at 21.65 s, within 0.93 s
           measured, from the logger's barometric altitude
  heights  51 of 51 quarter-second bins from 1 s before liftoff to apogee
           measured, from the logger's barometric altitude
  drift    none: the log holds no latitude and longitude

Fitted by least squares
                         fitted      90% interval      told before the log
                         factor      factor            factor
  drag scale             1.036       0.981 to 1.086 *  1.000 ± 0.109
  impulse scale          0.955       0.921 to 0.990    1.000 ± 0.033
  burn time scale        1.035       none              1.000 ± 0.055
  wind toward the east   0.0 m/s     none              0.0 ± 3.9 m/s
                         (0 ft/s)                      (0 ± 13 ft/s)
  wind toward the north  -6.4 m/s    none              -6.0 ± 3.9 m/s
                         (-21 ft/s)                    (-20 ± 13 ft/s)
  structure mass scale   1.003       0.985 to 1.022    1.000 ± 0.011
  * This interval fails its test: the caveat below.
  The burn time scale states no interval: not asked of the fit.
  The wind states no interval: a log of height alone can't tell the wind.
  So the fit is told a wind of at least 5.16 m/s (16.9 ft/s), the wind its intervals were sized in.
  The structure mass scale mostly repeats what the fit was told: a climb can't weigh a rocket.
  Caveat. The drag scale's 90% interval fails its test. On 1,000 synthetic flights flown with a
  model unlike the fit's own, 79 truths lay below the interval, where a 90% interval leaves 50. So
  its lower end can read too high: take the fitted drag scale as reading high, and a flight
  predicted with it as reading low. Recorded, not fixed:
  https://github.com/nrdptel/fusionspace-eridanus/issues/1108

The fitted flight
  heights' residual  0.8 m (3 ft) RMS, 0.2% of the heights' spread
  apogee             1014.4 m (3328 ft), top Mach 0.80; as stated, 1058.3 m (3472 ft)
  simulations flown  52

How far to trust it. Fitted: the simulation's drag, impulse, wind and mass moved until it passes
through the log, on the inputs you gave. A scale is the factor that best fits this one flight, not
the rocket's drag at every speed, and the simulation's own errors go into the scales with nothing to
say so. The 90% intervals were tested on synthetic flights only: no real flight has checked them.
Don't size a flight to a waiver or a field's ceiling from a fitted scale alone; the altimeter's own
reading is the one to log, and the range safety officer decides.
More: https://hpr.fusionspace.co/fitting-a-flight.html
warning: readings, issue #701: the heights are the altitude the log's record holds, for most loggers the logger's own height column, and nothing here checks it against the height a logged pressure gives; public logs' height columns have read above their own pressure's height, and a pad reading taken off inside the logger can carry a step, so a height, speed or rate off the track may be off by more than its bound
warning: readings, issue #761: a charge's pressure transient that climbs into the track's top no faster than a coast can reads as the apogee, however high it stands; no synthetic logger writes one, so the apogee's height, its time, their bounds and the rates of descent measured from the apogee were never held against one
warning: readings, issue #774: the apogee time's bound counts the track's noise once where the other bounds count it at both ends, so it may be too narrow, and the mean descent rate's bound, which carries it, with it; it held on the synthetic flights it was tuned on
warning: readings, issue #1301: the bounds take the barometer's gain error as 0.25% of the pressure's change from the pad, a reading of the MS5607 datasheet's band for a sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or hotter sensor the sheet's band is wider than the bounds take, so the heights', the top speed's and the descent rates' bounds may be too narrow
warning: fit, issue #725: the fit's 90% intervals were counted on synthetic flights whose loggers' noise was drawn from datasheets and a few public logs. No synthetic log has been compared as a whole with real logs of its family. A real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say
warning: fit, issue #958: the synthetic barometers the fit's intervals were counted on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz. The fast correlated term fitted to it is drawn on every synthetic logger, and how that moves the intervals isn't measured
warning: fit, issue #1221: on some designs of one synthetic set the impulse scale's 90% interval held fewer of the truths than 90 in 100, most of the misses below it; on a rocket like those the fitted impulse reads high and its interval is too narrow
warning: fit, issue #1299: the fit's intervals were counted on a synthetic Blue Raven's barometer written at 500 Hz; a real one writes 50 Hz. On a log that may be a Blue Raven's, they were judged on samples ten times as dense as its file's. How that moves them isn't measured
warning: drag, issue #67: a cone-like nose's or shoulder's pressure drag reads high from Mach 0.7 (about twice a measured cone's at Mach 0.85, still +15% at 1.5). On MIL-HDBK-762's 3:1 tangent ogive it gives 0.006 at Mach 0.7, where the handbook has 0. At Mach 0.9 it is about 9 times the handbook's 0.007 (#1828). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.80 at 1.8 s
warning: drag, issue #68: base drag reads high from Mach 0.6 to 1.2 (0.225 against a measured 0.156 at Mach 0.9). Measured bases held with no sting put the rule 0.028 to 0.084 high on the base area from Mach 0.6 to 0.9 (#1812). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. On Hart's measured free flight of a fin-stabilized body, HPR Sim's formulas worked by hand read the whole drag 19% to 38% high from Mach 0.8 to 1.2. It peaks at Mach 1.08, not 1.04 to 1.05 (#635). What that does to a real flight's apogee is not yet sized (#709). This flight reaches Mach 0.80 at 1.8 s
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Near Mach 1 and above, the drag a tunnel model's fins added measured about twice what the fins alone give, so the drag there reads low too. This flight reaches Mach 0.80 at 1.8 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high on a full-scale base: 0.024 at Mach 0.71, 0.035 at 0.82. So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.80 at 1.8 s
warning: flight, issue #1813: a motor's ejection delay is timed from its thrust curve's last point. NFPA 1125 §7.8.4, and the certifiers with it, start it where the thrust falls below 5% of its peak. On this flight's motor that point comes 0.23 s before the curve's last. On the 924 catalog motors' curves the last point comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires that much late, and the optimum delay reads that much short. Where the charge fires near or before apogee, the deployment speed reads low, the side that flatters; well after it, high
warning: drag, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee then reads low, the side that flatters a waiver. From below it the apogee reads high if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: stability, issue #1290: on one of two wind-tunnel models, the center of pressure sat 0.11 to 0.92 calibers aft of the tunnel's at Mach 0.6 and 0.8, as the report's curve reads; fitted over −3° to 4°, about 0.08 at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 0.80 at 1.8 s
warning: stability, issue #1198: the center of pressure sat 0.67 to 1.35 calibers aft of a wind tunnel's on two models at Mach 0.9, so past Mach 0.8 the flight margin may read high. Three comparisons that would size this are not yet made in full, and a fourth gap is read by eye only. NASA's four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel from Mach 0.6 past Mach 1. HPR Sim is not yet scored against either. The Basic Finner is not scored from Mach 0.78 to 1. At Mach 1.08, just past it, HPR Sim's center of pressure sits forward of the measured one, the safe side (#619). On one fin planform, read by eye, the fins' lift rises faster from Mach 0.8 to 1 than in NASA TN 3671 and DATCOM (#1346). This flight reaches Mach 0.80 at 1.8 s
warning: flight, issue #1538: the rocket meets the air at 14.2° at 0.13 s, within 1 s of leaving the rail, as a crosswind turns it. HPR Sim's normal force at such angles is in question. On RocketPy's thirteen example designs, HPR Sim's is 1.23 to 2.71 times RocketPy's at 9.7° to 25.6°. A body alone measured at Mach 0.12 needs a quarter to a half of HPR Sim's body lift from 5° to 17°. Nothing measured on a whole hobby rocket says which is nearer, so how fast it weathercocks, its path and its drift may read high or low
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift reads too near nominal, by 14 m to 76 m, the side that flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high, the safe side for a waiver
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.80 at 1.8 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.80 at 1.8 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>
note: the file's 1 recovery device flies as OpenRocket flies it. Each opens fully at its event, with the file's drag coefficient or OpenRocket's own. Once one opens, the rocket descends as a point under the open devices' drag alone
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
note: the log was read in the units your mapping or layout states, so the fit holds only if those are right
note: a log's main altitude, or a column you mapped, is taken as a barometer's: give --height-reads height-climbed for a GPS receiver's
note: no temperature was given, so the fit flew the standard atmosphere's. On a warmer day the impulse fitted to a barometer's heights reads low, and so does the drag fitted to a GPS receiver's; on a colder one both read high. No direction is given for the drag fitted to a barometer's heights. The 90% intervals don't allow for any of it: they were tested on fits told the day's air. Give --temperature, --weather or --launch-time
note: the fit flies the climb with nothing open: a flight whose parachute opened before apogee was slowed by it, and the fit puts that into the drag scale
```

<!-- cli: end -->

The fitted flight passes through the log: its heights miss by 0.8 m (3 ft) RMS. It got there with
an impulse scale of `0.955` and a drag scale of `1.036`. Neither is what happened. The motor gave its
whole impulse and the logger read low. A close fit shows that some set of scales explains the log.
It doesn't show that those scales are the cause.

The line that starts "So the fit is told a wind of at least" prints on every log of height alone
([why](#the-wind-on-a-log-of-height-alone)).

## Read the result

A **scale** is a factor on what the design or the motor's file states. A scale of 1 leaves it as
stated, and 1.05 is 5% more.

**Read from the log** lists what the fit took from the log. It fits the heights from a second
before the liftoff to the apogee, in quarter-second bins, each bin holding the median of its
samples. A log with latitude and longitude adds its drift. Under each is where it came from: the
sensor, and whether it was measured or derived, as [`hpr analyze`](reading-a-flight-log.md) reads
it.

**Fitted by least squares** has a row for each parameter. Under each column's name the head
says `factor`: a scale is a factor with no unit, and a wind gives its own unit beside its value.
Each row is a parameter:

- The **drag scale** multiplies the rocket's drag with no lift, at every speed.
- The **impulse scale** multiplies the motor's total impulse, and the **burn time scale** its burn
  time. The burn time's scale is moved so that a longer or shorter burn doesn't lean on the other
  scales. Its interval was never tested, so it states none: "not asked of the fit".
- The **wind** is one constant wind, toward the east and toward the north. The example's wind
  blows from 0°, the north, so it is −6 m/s (−20 ft/s) toward the north. A log of height alone
  can't tell a wind. There it has no interval, and its fitted value mostly repeats what the fit
  was told ([the wind on a log of height alone](#the-wind-on-a-log-of-height-alone)).
- The **structure mass scale** multiplies the mass of the rocket without its motors. A flight's
  heights can't weigh a rocket: this value and its interval mostly repeat what the fit was told, the
  design's mass give or take 1.1%. If the rocket is heavier than its file says, the fit puts that
  into the impulse and the drag: both read low by about as much, and the heights still fit. So weigh it. A line under the table says this too.

The **90% interval** is sized so that, over many flights, the true value lies inside 9 times in 10
([how well it holds](physics/flight-fit.md#how-well-it-holds)). It holds over a set of flights, not
on each one. Each printed end is rounded outward, so the interval never claims less than it holds.

**Told before the log** is what the fit started from: the stated value, give or take one standard
deviation. Those ranges are the ones the intervals were sized with, so the command has no option to
change them. Compare each fitted value with it. A scale that lands several of those deviations away
is a sign that the design, the motor or the log isn't the flight's. In the example the impulse
scale sits more than one deviation low. In this invented log that comes from the heights read low
by the chosen 4%, not from the motor.

**The fitted flight** gives the heights' residual, the fitted flight's apogee beside the apogee as
stated, and how many simulations the fit flew. Both apogees are the climb's as the fit flies it,
with no recovery device opening.

The **notes** at the end say what the fit took on trust. They name the units your mapping states
and the kind of height it took the log's for. They also say that nothing opened on the way up.
With no temperature given, one says that the fit flew the standard atmosphere's, and what a warm
or a cold day then does to the fitted figures ([the launch day](#the-launch-day)). One note is
`hpr sim`'s own, on how the file's recovery devices fly: the flight the warnings come from is flown
whole.

### The wind on a log of height alone

A wind from any direction lowers a flight's top, and heights alone can't tell how much of a low
flight is wind. The intervals were sized on fits told a wind of 5.16 m/s (16.9 ft/s)
([the method](physics/flight-fit.md#how-it-works)), and no test covers a fit told less. So on a log
with no latitude and longitude the fit is told a wind of at least that. A slower wind you give is
raised to it along its own direction, and calm air to that toward the east. A stronger wind stands as given, as the
example's 6 m/s (13 mph) does. A line under the table states the floor. A log with a track is told the wind
you give, with no floor.

The fit's last digits can differ from one computer to another. The outputs on this page were written
on macOS. The tests hold them exactly there. On Linux and Windows they check only the wording: any
number counts as a number, a run of spaces counts as one, and the warnings aren't compared.

### The wind on a log with a track

A log with latitude and longitude lets the fit state the wind's interval. A rocket turns into the
wind under thrust and flies upwind, and the air then carries it back. So its drift doesn't grow
steadily with the wind, and a track can be fitted fairly well by two winds: the flight's, and
another far from it. A search from the wind you give can settle at the wrong one. The 54 mm
(2.1 in) design's own flight in a wind of 9 m/s (20 mph) toward the east, fitted from calm air,
once came out as a wind the other way, with a narrow interval
([issue #1646](https://github.com/nrdptel/fusionspace-eridanus/issues/1646) has the numbers).

So after its first search the fit scans the wind. It flies the flight in calm air and in winds
every 1.5 m/s (4.9 ft/s) up to 12 m/s (39 ft/s), in 12 directions, and searches again from the
three lowest of that scan's lows (points no higher than their neighbors) away from its first answer. The answer that fits the log best
stands. One found from the scan counts only within 12 m/s (27 mph), and the search from the wind
you give counts wherever it ends
([the method](physics/flight-fit.md#a-second-answer-in-the-wind)). A test fits that design's
flights in winds of 2 m/s (4.5 mph), 4, 6 and 9 m/s (20 mph) from calm air, one of them off a
3 m (9.8 ft) rail and one told a wrong wind of 3 m/s (6.7 mph). Each interval holds the wind the
flight was flown in (`fit_finds_the_wind_a_track_was_flown_in_from_calm_air`).

The scan found the wind on each of that test's flights, but it doesn't rule out a wrong answer,
and no test counts how often one remains. It can miss a second answer between its points. It was
tried on one design's flights and on the [synthetic flights](physics/synthetic-flights.md). It
also ran on the two real logs with a track that
[the report of fits of real logs](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/from-boost.md) fits,
but no real flight has its wind measured apart from its log to check the fitted one against. If the fitted wind differs
from the field's by more than its interval, distrust the other scales too. The scan
adds 97 flights of the simulation to a fit of a log with a track, and each search from it more.

**A second answer past 12 m/s (27 mph).** A search from the scan that ends past that speed isn't
taken. That speed is more than the 20 mph (8.9 m/s) the NAR's high-power safety code allows, and
beyond it lie lows the scan never saw. But a flight can be flown in such a wind, and then the answer left out is
the flight's. So the fit says when a search ended past the scan's reach and fits the log better than the
fitted wind. A caveat prints under the table, and `--json` gives it as `wind_past_scan`. On a
simulated flight of that design in a wind of 12.5 m/s (28 mph) toward the east, fitted from calm
air, it reads:

```text,wrap
Caveat. The wind has a second answer, which the fit didn't take. A search ended at a wind of 12.2 m/s (27.3 mph) from 270°, past the 12 m/s (26.8 mph) the fit's scan of the wind reaches. It fits the log better than the fitted wind: a misfit (χ²) of 15.3 against 127.8. Past the scan's reach the fit can't tell the flight's wind from a wrong one, so the fitted wind stands. If the day's wind was near the second answer, fit again with that wind given. If you have no record of the day's wind, take the fitted wind, and the scales fitted with it, as unsettled. On the command line: `--wind 12.2 --wind-from 270`.
```

A wind toward the east blows from the west, which is 270° clockwise from north. The misfit, χ², is
the sum the fit makes as small as it can: each height's and each track point's miss over its noise,
squared, plus a term for the ranges the fit is told
([the method](physics/flight-fit.md#how-it-works)). The lower of two fits the log better. A fit
given `--weather` or `--launch-time` prints the caveat without its last line of options, as
`--wind` can't be given beside either. To fit again there, give `--wind` and `--wind-from` in
place of that option. The refit then flies without that option's air.

The fitted wind on that flight blew more than 4 m/s (9 mph) the other way, and its interval
missed the flight's wind. Fitted again with those two options, the fitted wind agrees with the
flight's to within 0.5 m/s (2 ft/s), and the fit says no second answer
(`fit_says_the_second_answer_it_leaves_past_the_wind_scans_reach`, which also holds the block
above to a run). Its interval can still miss
by a little, as the fitted wind reads slow
([issue #1651](https://github.com/nrdptel/fusionspace-eridanus/issues/1651)).

The caveat doesn't say which answer is the flight's. On the fit report's slice of
[synthetic flights](physics/synthetic-flights.md), 2 of the 195 fits of a track print it
(`the_slice_says_a_second_answer_twice_and_both_are_wrong`). Both times the second answer is the
wrong one: it lies more than 3 m/s (9.8 ft/s) from the report's true wind. The fitted wind agrees
with that true wind to within 1 m/s (4 ft/s). The slice can't show a second answer that is right, as none of its fits of a track
has a true wind past the scan's reach; the flight above, in a wind of 12.5 m/s (28 mph), does. So where the caveat prints, check it against the wind on the field that day. If
that was near the second answer, fit again from it. If it was near the fitted wind, the fitted
wind stands. With no record of the day's wind, take the fitted wind and the scales as unsettled.
The caveat isn't counted over all the synthetic flights yet
([issue #1652](https://github.com/nrdptel/fusionspace-eridanus/issues/1652)).

### The mark on a value outside the tested range

The intervals were tested on [synthetic flights](physics/synthetic-flights.md) whose true values
were drawn from fixed ranges:

- the drag scale, a range of 0.8 to 1.2;
- the impulse scale, a range of 0.94 to 1.06;
- the burn time scale, a range of 0.9 to 1.1;
- the structure's mass, a range of 2% either side of the weighed one;
- the wind, a range up to 8.9 m/s (29 ft/s).

The fastest of the first 1,000 flights of each set reached Mach 1.18, and the highest 4,810 m
(15,780 ft). The fit was counted on some later ones too, whose speeds are in no report. A fitted
flight past Mach 1.18 says so in a note.

A fitted value outside its range prints with a **†**, and a line under the
table names the range. No test covers the fit's intervals out there, that parameter's or another's.
The mark is a limit on what was tested. It doesn't say the fit is wrong, and a fit with no mark
isn't shown right by it.

### The caveat

The drag scale's interval is marked with a `*`, and a caveat under the table says why. On 1,000
synthetic flights flown with a model unlike the fit's own, 79 true values, the message's "truths", lay below the interval,
where a 90% interval leaves 50. So the fitted drag can read high, and a flight predicted with it reads low:
the side that flatters a field's ceiling
([which miss flatters](trusting-a-simulation.md#which-miss-flatters)). I've recorded that gap and
not widened the interval to hide it
([issue #1108](https://github.com/nrdptel/fusionspace-eridanus/issues/1108)). The caveat prints
with the intervals until the interval passes its test.

### The warnings

After the result come the warnings `hpr sim` gives for the same flight, one for each known issue
the fitted flight meets. Drag that reads high past Mach 0.8 is one
([the accuracy note on every result](cli.md#the-accuracy-note-on-every-result)). They matter more
here. Where the simulation's drag is known to read wrong, the drag scale takes that error in.

Among the design's warnings at the end, one starts `warning: the fitted flight` where that flight is
[unstable under power](physics/metrics.md#unstable-under-power). Its apogee is then not a prediction, and
the scales fitted to it say little.

First come those of the two readings the fit's window rests on, the log's liftoff and apogee,
each starting `warning: readings, issue`
([each one's condition](physics/log-readings.md#warnings-that-name-an-issue)). A liftoff or an
apogee that leans moves where the window starts and ends.

Then come the fit's own, each starting `warning: fit, issue`. Every fit carries two. One is on
the synthetic loggers its intervals were counted on, whose noise was never compared with real
logs ([#725](https://github.com/nrdptel/fusionspace-eridanus/issues/725)). The other is on the
impulse scale ([#1221](https://github.com/nrdptel/fusionspace-eridanus/issues/1221)). On some designs of one synthetic set its interval held fewer
truths than it states, most of the misses below it. So the fitted impulse may read high. A fit
of a barometer's heights carries one on the synthetic barometers' noise
([#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958)). One that may be a Blue
Raven's, including a table read by a mapping, carries another on their sample rate
([#1299](https://github.com/nrdptel/fusionspace-eridanus/issues/1299)). A fit
of a log with latitude and longitude carries one on the wind fitted from a track
([#1651](https://github.com/nrdptel/fusionspace-eridanus/issues/1651)). On noise-free synthetic logs that wind read slower than the wind flown. The same warning names
[#1817](https://github.com/nrdptel/fusionspace-eridanus/issues/1817): the track's fixes are turned
into meters on a sphere, and taken from the log's first position channels. Four more
come only where they apply ([the nine warnings](physics/flight-fit.md#its-warnings)). One is for a
fitted flight that misses the log's heights by 1 m (3.3 ft) RMS or more
([#1108](https://github.com/nrdptel/fusionspace-eridanus/issues/1108)). On synthetic flights fitted
no closer than that, the drag scale's and the wind's 90% intervals held the true value about 8
times in 10, not 9. Past a miss of 2.6% of the heights' spread, the intervals are untested. One is for
a fit that stopped before it settled. One is for a fit whose noise came from an answer it didn't
keep. The last is for a barometric log that climbed past 4,800 m (15,748 ft).

The design's and the motor file's warnings follow the notes, as `hpr sim` gives them. So do the
weather profile's. One is for a site more than 100 km (62 mi) from where the profile was
measured. Another is for a fitted flight that rose past the profile's top level. The fit flies
one fitted wind at every height, so past the top it is the air that carries on as the standard
atmosphere's. The third comes with every profile: it keeps no time, so nothing checks it against
the launch's ([the weather's warnings](VALIDATION.md#the-weather-warnings)).

## The launch day

Without weather options the fit flies the 1976 standard atmosphere. If the day was warmer, the impulse
fitted to a barometer's heights reads low, and so does the drag fitted to a GPS receiver's. If it was
colder, both read high. No direction is given for the drag fitted to a
barometer's heights. The 90% intervals don't allow for any of it, and a note says so.

Give the launch day's air and wind with the options `hpr sim` takes: `--wind` and `--wind-from`, `--temperature`, `--pressure`, a
`--weather` file, or `--launch-time` for Open-Meteo's archive at the site
([Launch-day weather](weather.md)). The air is flown as given. The wind, averaged over the climb,
becomes what the fit is told before the log. On a log of height alone a wind of less than 5.16 m/s
(16.9 ft/s) is raised to that ([why](#the-wind-on-a-log-of-height-alone)):

```text
hpr fit flight.pf2 rocket.ork --motor CTI-J350 --wind 4 --wind-from 270 --temperature 28
```

A log's main altitude is taken as a barometer's, and the simulated height is read the same way in
that air. If the height is a GPS receiver's, give `--height-reads height-climbed`.

## When it refuses

The command stops with its reason, and prints no numbers, when:

- the log has no apogee the reader will state, or its climb can't be read
  ([when a log has nothing to fit](physics/flight-fit.md#when-a-log-has-nothing-to-fit));
- the flight comes apart in the air, as a stage that separates does. The fit doesn't follow the
  parts;
- no flight of the design passes through the log. The best fit's residual is more than a tenth of
  the heights' spread, the cut
  [the method's page](physics/flight-fit.md#when-a-log-has-nothing-to-fit) gives. Check the design,
  its motor and `--height-reads`, and look at the two with `hpr compare`.

A fit that isn't refused can still be of the wrong rocket. In a test, a 54 mm (2.1 in) design passes the
Level 1 rocket's log to under 2 m (7 ft) RMS. Its drag scale comes out above 1.4 and its impulse
scale below 0.8. Both print marked as outside their tested ranges, and nothing else flags it.

## From Python

`FlightLog.fit` runs the same fit and gives the same numbers as a dict ([Python](python.md)). This
example fits the same log as the command above did. The site is at sea level, in standard air with
the same 6 m/s (13 mph) wind, and the rail is 1.5 m (4.9 ft). `recovery=True` reads the file's
parachute, so the warnings are the whole flight's. It prints each parameter with its interval or
the reason it has none, the caveat's counts, and how many known issues the fitted flight meets:

<!-- python: example -->
```python
from fusionspace import hpr

folder = "validation/fixtures/logs/compare"
log = hpr.FlightLog.read(f"{folder}/level-1-flown.csv", mapping=f"{folder}/level-1.mapping.json")
rocket = hpr.Rocket.from_file("validation/fixtures/ork/guides/level-1.ork", recovery=True)
site = hpr.Environment(0.0, 0.0, 0.0, wind_speed_m_s=6.0)
fitted = log.fit(rocket, site, rail_length_m=1.5)
for row in fitted["parameters"]:
    interval = row["interval_90"]
    said = f"{interval['low']:.3f} to {interval['high']:.3f}" if interval else row["no_interval"]
    print(f"{row['parameter']}: {row['value']:.3f}, {said}")
drag = fitted["parameters"][0]
print(f"{drag['caveat']['below']} of {drag['caveat']['flights']} truths lay below the drag's")
print(len(fitted["issue_warnings"]), "known issues met")
```

```text
drag_scale: 1.036, 0.981 to 1.085
impulse_scale: 0.955, 0.922 to 0.990
burn_time_scale: 1.035, not_asked
wind_east_m_s: 0.014, height_alone
wind_north_m_s: -6.375, height_alone
mass_scale: 1.003, 0.985 to 1.021
79 of 1000 truths lay below the drag's
20 known issues met
```
<!-- python: end -->

`not_asked` is the burn time's scale, whose interval was never tested, and `height_alone` is the
wind on a log with no latitude and longitude. The example rounds each end of an interval to the
nearest thousandth, where the command rounds it outward. The last line counts the
[warnings](#the-warnings): `issue_warnings` holds each one's `issue` number, `message` and `url`.
`fit_issues` holds the fit's own in the same shape, and `reading_issues` those of the log's
liftoff and apogee, each with the readings it `bears_on`.
The environment's wind, averaged over the climb, is what the fit is told before the log. The same
floor holds on a log of height alone. Each parameter's `stated` holds that mean and its standard
deviation. `tested_range` holds the range the intervals were tested over, and
`outside_tested_range` says whether the value lies outside it. `readings` holds what was read from
the log, with each `source` and `provenance`. `wind_past_scan` is `None`, or
[the second answer past the scan](#the-wind-on-a-log-with-a-track) as a dict with its `message`.
`fitted["text"]` is the whole result as lines to print, in SI units.

## What it leaves out

- Everything after apogee, and the accelerometer. The fit reads heights, and a track if the log has
  one.
- A parachute that opened before apogee. The fit flies the climb with nothing open, so an early
  ejection's drag goes into the drag scale. A note says so.
- A wind that changes with height. The fitted wind is one constant wind.
- A second answer for the wind that the scan misses between its points, on a log with a track.
  One past 12 m/s (27 mph) is said only where a search from the scan ended there
  ([the scan](#the-wind-on-a-log-with-a-track)).
- A logger that reads far low or high. The fit is told a barometer's scale is 1 give or take
  0.14%, and the example's chosen 4% error shows up in the other scales.
- A flight that separates in the air, which is refused.
- A check on a real flight's fitted values against something measured apart from the log, such as a
  weighed mass or a static test's impulse. I have no such flight yet
  ([the register's row on the fit](evidence.md#g38);
  [the issue that asks for one](https://github.com/nrdptel/fusionspace-eridanus/issues/1104)).
- The [Bayesian option](physics/flight-fit.md#the-bayesian-option), which is in the Rust library
  only. More of its intervals fail their tests.

Don't size a flight to a waiver or a field's ceiling from a fitted scale alone. The altimeter's own
reading is the one to log, and the range safety officer decides.
