# Comparing a flight with its simulation

`hpr compare` shows how far a flight's logged height, speed and readings lie from a simulation of it.

This page is for a flyer or a team who has flown and wants to see where the simulation parted from the
flight. NASA Student Launch's handbook asks for this comparison after a team's subscale flight and again
after its full-scale flight. With `--plot` the command draws it: the log beside the simulation as
designed and, if you give it, under the launch day's weather ([Draw it](#draw-it)). Reading a log with no simulation is [Reading a flight log](reading-a-flight-log.md).

> **How far to trust it.** A residual is one flight against one simulation, and it describes them. It is
> the sum of what the logger, the simulation and the lining up of their clocks each got wrong. It can't
> tell them apart. It says neither is right. The simulated numbers state no error here. To move the simulation onto the log, there is
> [`hpr fit`](fitting-a-flight.md). Its drag interval fails one synthetic test
> ([the fit's page](physics/flight-fit.md#how-well-it-holds)). The method is tested on flights with a known answer. It has
> been run on 6 of the 12 public logged flights ([the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md)).
> Those show what it gives, not that it is right about them.

## Run it

Give the log, then the design, its motor and the launch, as `hpr sim` takes them ([the command line](cli.md)).
This example's log is invented. It is the repository's Level 1 guide rocket flown in a 6 m/s (13 mph) wind,
with its heights read 4% low and rounded to a foot ([how it is made](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/logs/compare/make.py)).
The simulation flies the same rocket in calm air, so you can see what a known lean looks like.
The example's three files are in the repository, not in the release's archive. Run it from a
copy of the repository (`git clone https://github.com/nrdptel/fusionspace-eridanus`), inside its folder, `cd fusionspace-eridanus`:

<!-- cli: example `hpr compare validation/fixtures/logs/compare/level-1-flown.csv validation/fixtures/ork/guides/level-1.ork --mapping validation/fixtures/logs/compare/level-1.mapping.json`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr compare validation/fixtures/logs/compare/level-1-flown.csv validation/fixtures/ork/guides/level-1.ork --mapping validation/fixtures/logs/compare/level-1.mapping.json
level-1-flown.csv against its simulation
  flown: level-1.ork, [H170M-10]
  as designed: the 1976 standard atmosphere and no wind, at the site
  clocks: a shared liftoff, within 2.03 s; the log's at 10.10 s, the simulation's 0.10 s after ignition
  the simulation's height is read as a barometer on the pad would read it, as the log's is

Residuals, logged less simulated
  height
    ascent   0.0 to 11.5 s, 116 samples
             mean -33.9 m (-111 ft), RMS 37.0 m (122 ft)
             largest -49.0 m (-161 ft) at 11.30 s
    descent  11.5 to 243.9 s, 2324 samples
             mean -26.8 m (-88 ft), RMS 29.5 m (97 ft)
             largest -48.9 m (-160 ft) at 11.60 s
  speed, up
    ascent   0.0 to 11.5 s, 116 samples
             mean -4.2 m/s (-14 ft/s), RMS 14.1 m/s (46 ft/s)
             largest -44.1 m/s (-145 ft/s) at 0.90 s
    descent  11.5 to 243.9 s, 2324 samples
             mean +0.2 m/s (1 ft/s), RMS 0.2 m/s (1 ft/s)
             largest +2.1 m/s (7 ft/s) at 12.00 s

Readings, the simulation read as the log is
  apogee, above the pad
    logged     1015.6 m (3332 ft) (measured), within 77.2 m (253 ft), 90% interval 966.7 to 1063.8 m (3171 to 3491 ft)
    simulated  1064.4 m (3492 ft)
    logged less simulated  -48.9 m (-160 ft)
  apogee's time, after liftoff
    logged     11.55 s (measured), within 1.97 s
    simulated  11.50 s
    logged less simulated  +0.05 s
  top speed
    withheld on both: the climb's speed reaches 269.4 m/s, at or above 227.7 m/s, where the barometer's port may read the transonic flow over the nose
  top acceleration
    withheld on both: the log has no accelerometer; HPR Sim doesn't difference a height twice to make one, as its steps would read as spikes of many g
  burnout, after liftoff
    withheld on both: burnout from the speed's peak needs the top speed, which is withheld (the climb's speed reaches 269.4 m/s, at or above 227.7 m/s, where the barometer's port may read the transonic flow over the nose)
  flight time
    logged     243.90 s (measured), within 5.10 s, 90% interval 244.56 to 245.80 s
    simulated  245.20 s
    logged less simulated  -1.30 s
  drogue descent
    withheld on both: the descent shows no drogue's leg, which at the ground's density falls faster than 7.2 m/s up to the main's opening. That mark is 1.6 times the rate near the ground, 4.2 m/s, or 3 m/s more if that is more. A drogue's leg would also fall on median faster than 1.4 times the rate near the ground. So the rocket came down under one canopy, or under a drogue no faster than the mark, which reads as one. The main's descent is then the whole descent's, from apogee
  main's opening, above the pad
    withheld on both: the descent shows one canopy
  main descent
    logged     4.4 m/s (15 ft/s) (derived), within 0.4 m/s (2 ft/s), 90% interval 4.1 to 4.6 m/s (13 to 15 ft/s)
    simulated  4.6 m/s (15 ft/s)
    logged less simulated  -0.2 m/s (-1 ft/s)

How far to trust it. A log, measured, against a simulation of it, on the inputs you gave. A residual
is the logged value less the simulated one, the sum of what the logger, the simulation and the
lining up of their clocks each got wrong: it can't tell them apart, and it says neither is right.
The simulated numbers state no error here. Each reading states the bound its error stayed within on
HPR Sim's synthetic flights. They cover rates from 500 to 0.5 samples a second, steps up to 10 m or
100 Pa, and air within 15 K of standard. A reading the log can't support is withheld, with the
reason. The top speed is derived from the heights, and withheld from Mach 0.8, where a barometer's
port may read the flow over the nose. For a record or a certification, the altimeter's own reading
is the one to log, and the range safety officer decides.
More: https://hpr.fusionspace.co/comparing-a-flight.html
warning: readings, issue #701: the heights are the altitude the log's record holds, for most loggers the logger's own height column, and nothing here checks it against the height a logged pressure gives; public logs' height columns have read above their own pressure's height, and a pad reading taken off inside the logger can carry a step, so a height, speed or rate off the track may be off by more than its bound
warning: readings, issue #725: the 90% intervals and lower ends were fitted and judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder, runs on longer from sample to sample, or dips deeper at a charge can make an interval hold less than it says
warning: readings, issue #761: a charge's pressure transient that climbs into the track's top no faster than a coast can reads as the apogee, however high it stands; no synthetic logger writes one, so the apogee's height, its time, their bounds and the rates of descent measured from the apogee were never held against one
warning: readings, issue #774: the apogee time's bound counts the track's noise once where the other bounds count it at both ends, so it may be too narrow, and the mean descent rate's bound, which carries it, with it; it held on the synthetic flights it was tuned on
warning: readings, issue #805: the descent reads as one canopy's, and so does one under a drogue no faster than the walk's mark, 1.6 times the rate near the ground or 3 m/s more, whichever is more; if the rocket fell under a drogue first, the rate given is the whole descent's, higher than the main's own, and its bound may not reach the main's true rate
warning: readings, issue #958: the synthetic barometers the intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals of readings off a barometer isn't measured
warning: readings, issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate were fitted and checked on synthetic flights alone; no real flight with a truth taken apart from its log, such as a second logger's or a ground tracker's record, has checked them, and a real logger's port, noise or day's air may make them miss more often than they say. A warm day does: on the synthetic flights flown more than 10 K warmer than the standard atmosphere, above about 25 °C at sea level, the apogee's height, the top speed and the rates of descent lay above their intervals more often than 1 time in 5. Give hpr analyze the day's --temperature: without it their bounds allow for 15 K, about 30 °C at sea level, and a hotter day can pass even those
warning: readings, issue #1062: the 90% intervals of liftoff, landing and the flight time are fitted over the synthetic loggers together and lean by logger; a logger's sample rate and step move each reading in ways one share of its bound doesn't follow, so on some loggers an interval holds less than it says
warning: readings, issue #1299: the synthetic flights the intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, an interval was judged on samples up to ten times as dense as its file's, and how that moves it isn't measured
warning: readings, issue #1301: the bounds take the barometer's gain error as 0.25% of the pressure's change from the pad, a reading of the MS5607 datasheet's band for a sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or hotter sensor the sheet's band is wider than the bounds take, so the heights', the top speed's and the descent rates' bounds may be too narrow
warning: comparison, issue #1262: the log's liftoff is read less closely than the simulation's, whose track has no noise and no gaps. Noise or height steps on the pad can time the log's liftoff late, and a climb the simulation over-predicts then shows smaller height residuals than it has. A gap in the log's samples at liftoff can time it early, and a climb the simulation under-predicts then shows smaller ones too
warning: comparison, issue #1262: a barometric reading's interval is mostly the day's air; a simulation flown in the standard atmosphere leaves the day's air in the residuals, and one flown in the day's air has already taken it, so a simulated reading inside the log's interval agrees less closely than it looks
warning: smoother, issue #725: the smoother's 90% intervals were judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say
warning: smoother, issue #958: the synthetic barometers the smoother's intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals isn't measured
warning: smoother, issue #981: the smoother's 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them, and a real logger's port, noise or charges may make them miss more often than they say
warning: smoother, issue #1041: with no trusted GNSS track across the flight's heights, the smoothed heights and speeds hold the day's air at a prior of 15 K either side of the standard atmosphere, which no measurement of launch days backs; on a day hotter than that the truth lies outside the interval, the heights and speeds reading too small, and on a colder day too large
warning: smoother, issue #1299: the synthetic flights the smoother's intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, the intervals were judged on samples up to ten times as dense as its file's, and how that moves them isn't measured
warning: smoother, issue #1760: the smoothed vertical speed at apogee leans low on the synthetic flights, the truth above its 90% interval more often than below, cause not found; near apogee a climb may read slower than it was and a fall faster
warning: smoother, issue #1950: the log may be a Blue Raven's, and the smoother de-weights its barometer for 0.5 s from each charge; on a public Blue Raven log the main charge's window ran from 47.80 to 48.30 s, and its pulse ran on past it, the barometer reading 1445.6 ft at 47.80 s, 4133.7 ft at 48.32 s and 1208.8 to 2247.3 ft from 48.84 to 49.20 s, so a charge's pressure can reach the smoothed heights and speeds near it; how long Blue Raven pulses last, and which way they move the track, isn't measured
warning: drag, issue #67: a cone-like nose's or shoulder's pressure drag reads high from Mach 0.7 (about twice a measured cone's at Mach 0.85, still +15% at 1.5). On MIL-HDBK-762's 3:1 tangent ogive it gives 0.006 at Mach 0.7, where the handbook has 0. At Mach 0.9 it is about 9 times the handbook's 0.007 (#1828). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.84 at 1.7 s
warning: drag, issue #68: base drag reads high from Mach 0.6 to 1.2 (0.225 against a measured 0.156 at Mach 0.9). Measured bases held with no sting put the rule 0.028 to 0.084 high on the base area from Mach 0.6 to 0.9 (#1812). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. On Hart's measured free flight of a fin-stabilized body, HPR Sim's formulas worked by hand read the whole drag 19% to 38% high from Mach 0.8 to 1.2. It peaks at Mach 1.08, not 1.04 to 1.05 (#635). What that does to a real flight's apogee is not yet sized (#709). This flight reaches Mach 0.84 at 1.7 s
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Near Mach 1 and above, the drag a tunnel model's fins added measured about twice what the fins alone give, so the drag there reads low too. This flight reaches Mach 0.84 at 1.7 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high on a full-scale base: 0.024 at Mach 0.71, 0.035 at 0.82. So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.84 at 1.7 s
warning: flight, issue #1813: a motor's ejection delay is timed from its thrust curve's last point. NFPA 1125 §7.8.4, and the certifiers with it, start it where the thrust falls below 5% of its peak. On this flight's motor that point comes 0.22 s before the curve's last. On the 924 catalog motors' curves the last point comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires that much late, and the optimum delay reads that much short. Where the charge fires near or before apogee, the deployment speed reads low, the side that flatters; well after it, high
warning: drag, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee then reads low, the side that flatters a waiver. From below it the apogee reads high if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: stability, issue #1290: on one of two wind-tunnel models, the center of pressure sat 0.11 to 0.92 calibers aft of the tunnel's at Mach 0.6 and 0.8, as the report's curve reads; fitted over −3° to 4°, about 0.08 at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 0.84 at 1.7 s
warning: stability, issue #1198: the center of pressure sat 0.67 to 1.35 calibers aft of a wind tunnel's on two models at Mach 0.9, so past Mach 0.8 the flight margin may read high. Three comparisons that would size this are not yet made in full, and a fourth gap is read by eye only. NASA's four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel from Mach 0.6 past Mach 1. HPR Sim is not yet scored against either. The Basic Finner is not scored from Mach 0.78 to 1. At Mach 1.08, just past it, HPR Sim's center of pressure sits forward of the measured one, the safe side (#619). On one fin planform, read by eye, the fins' lift rises faster from Mach 0.8 to 1 than in NASA TN 3671 and DATCOM (#1346). This flight reaches Mach 0.84 at 1.7 s
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift reads too near nominal, by 14 m to 76 m, the side that flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high, the safe side for a waiver
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.84 at 1.7 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.84 at 1.7 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>
note: the file's 1 recovery device flies as OpenRocket flies it. Each opens fully at its event, with the file's drag coefficient or OpenRocket's own. Once one opens, the rocket descends as a point under the open devices' drag alone
note: the log was read in the units your mapping or layout states, so its readings' bounds hold only if those are right
note: a log's main altitude, or a column you mapped, is taken as a barometer's: give --height-reads height-climbed for a GPS receiver's
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
```

<!-- cli: end -->

The height's mean residual is negative in both phases, because the log reads low. It is largest at apogee,
and it shrinks with the height on the way down. A reading says "withheld" when the log can't support it, with
the reason beside it, as here for the top speed and the acceleration. A reading marked ["a floor"](glossary.md#floor), which this log has none of,
means the true value may lie any amount above it. The warnings and the notes at the end go to the error stream.

**Each warning names a known issue.** The first are the log's readings', the comparison's own and
the smoothed speeds' ([what it warns of](#what-it-warns-of)). The rest name a known issue the simulated flight meets: a
place where the simulation is known to read wrong, or may, on a flight like this one.
[The list](VALIDATION.md#operating-envelope) has each of those issues' conditions, and the recovery
page [the descent's](physics/recovery.md#its-warnings). They are those
of the flight the residuals are against: the launch day's where you give its conditions, else the
flight as designed. `hpr sim` prints the same ones for that flight, given the same site and
options. The `help:` line gives the issues' address, with a warning's number in place of
`<number>`.

A drag warning bears on the residuals directly. A residual is logged less simulated, so an error in the
simulated height goes into it whole. Here the flight passes Mach 0.8, where the drag is known to read high
([issue #67](https://github.com/nrdptel/fusionspace-eridanus/issues/67),
[issue #68](https://github.com/nrdptel/fusionspace-eridanus/issues/68)). A drag that reads high makes the
simulated apogee low, so the apogee's residual reads higher than it would against a true model, whatever
its sign.

A stability warning bears on the margin, which a residual in height or speed doesn't measure. A warning
says which way a number leans, not by how much on your flight.

The simulation flies the conditions you give it. With no wind or air given, it flies a calm standard day,
which isn't the day you flew. `--json` adds every sample's residual, for a plot of your own, and holds the
notes. It holds the simulated flight's warnings as `issues`, each with the fields
[`hpr sim`'s JSON](cli.md#flying-a-design) gives them: its `issue` number, `kind`, `url` and `message` among them.
The readings' are `reading_issues`, the comparison's own `comparison_issues` and the smoothed
speeds' `speed_issues`.
A logger HPR Sim has no reader for is read by `--mapping` or `--layout`, as in
[Reading your own logger](your-own-logger.md).

## Draw it

`--plot flight.svg` draws the log's altitude and vertical speed against the time since liftoff, from
liftoff to landing. Beside them it draws the simulation's:

- **As designed:** the 1976 standard atmosphere and no wind, at the site. It is what the design
  predicted before anyone looked at the day. It is always drawn.
- **On the launch day:** the day's air and wind, drawn when you give them. They come from one of
  four sources in the table; the first two differ only in where the time comes from. The residuals
  in the text are then against this flight, and otherwise against the flight as designed.

Give one source. `--launch-time` can't be combined with the others, and `--weather` can't go with
`--wind`, `--temperature` or `--pressure`, as it gives its own wind and air.

| you give | the launch day's air and wind |
|---|---|
| `--launch-time 2023-06-23T23:00Z` | [Open-Meteo](weather.md)'s archive of past forecasts at the site, for that time in UTC |
| `--launch-time log` | the same, at the time the log's GPS receiver gives at liftoff: an AltosUI CSV's |
| `--weather profile.json` | a profile `hpr weather` wrote, which must give winds and reach down to the site's height |
| `--wind`, `--wind-from`, `--temperature`, `--pressure` | values you enter: a wind the same at every height, from the north unless `--wind-from` says otherwise, and the air at the pad |

The site is `--latitude` and `--longitude` where you give them. Where you give neither, it is the
log's own: the median of its last GNSS (satellite navigation) fixes before liftoff, as
[`hpr analyze --ghost`](cli.md#a-ghost-file) places its pad. A log with no fix needs `--latitude`
and `--longitude` before `--launch-time` will run. The height is always `--elevation`'s.

The first run with `--launch-time` fetches the weather, so it needs a network. After that,
`--offline` answers that site and time from the cache. The values you enter never need a network.

Entered air is the standard atmosphere shifted to pass through your temperature and pressure at the
pad ([the standard atmosphere](physics/atmosphere.md)). Leave one out and it is the standard's at
`--elevation`. The pressure is the station's own, not one reduced to sea level as a weather report
gives it. At a field elevation of 1,400 m (4,593 ft), the standard pressure is 856 hPa, and a weather report's
1,013 hPa is about 18% higher. A pressure more than 15% from the standard's at the pad's height is
refused, so that one is.

The figure follows `hpr sim --plot`'s style. The log is solid and dark, its heights as it logged
them and its speed [the smoother's](physics/smoother.md), derived from them. Each simulation is
dashed: thin as designed, thick on the launch day. Each is read as the log's sensor reads it, so on
a barometric log it is what a barometer on the pad would have read. Under the panels a table gives
each reading three ways: the log's, with its bound and where it came from (measured or derived,
from which track), then each simulation's. Under it, the figure says where the site and each
simulation's air and wind came from, with the weather source's credit. The figure's data go beside
it as a CSV file, with a sidecar naming the program that wrote them.

A logged sample far off both simulations, such as an ejection charge's pressure spike, would stretch
the axis until the flight is a line along its foot. So an axis holds the simulations' values, and
the log's within one span of them either side. A logged sample past that runs off the panel's edge,
and the figure counts such samples and gives the furthest.

For example, on Prometheus, a public flight from the 2022 Spaceport America Cup whose AltosUI log
is in [RocketPy's data](https://github.com/RocketPy-Team/RocketPy):

```text
hpr compare 2022-06-24-serial-5115-flight-0001-TeleMetrum.csv \
    validation/designs/rocketpy-prometheus-2022-generic-motor.json --config example \
    --elevation 1401 --rail-length 5.18 --inclination 80 --heading 75 \
    --launch-time log --plot prometheus.svg
```

The site comes from the log's fixes, 32.93950° N, 106.91145° W, and the time from its GPS at
liftoff, 15:17:16 UTC on June 24, 2022. The launch day's air and wind are Open-Meteo's for that hour at
its nearest grid point. The log's apogee reads 3,892.1 m (12,769 ft) above the pad. The two
simulations' apogees, read the way its barometer reads them, are 4,052.5 m (13,296 ft) as designed
and 3,955.4 m (12,977 ft) on the launch day, so the apogee's residual against the launch day is
−63.3 m (−208 ft). A test runs this command on a recorded copy of Open-Meteo's answer and checks
these numbers
([`compare_plots_a_public_flight_on_its_logs_own_site_and_day`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-cli/tests/cli.rs)).
It needs a checkout of RocketPy's data, so it runs where that is present, not in every build.
That design's `.json` holds no parachute, so both simulations fall from apogee and their descents
mean nothing, as the notes say.

The launch day's line flies a weather model's air and wind, hourly and on a grid some kilometers
wide, not a measurement at the pad. So the gap between it and the log isn't all the simulator's.
How far back Open-Meteo's archive of past forecasts reaches is Open-Meteo's to say; for a flight
before it, give a profile from another source through `--weather`.

## What a residual is

A **residual** is the logged value less the simulated one. A positive height residual means the log read
higher than the simulation did. A positive speed residual means the log read faster upward, so during
the descent it means a slower fall, and a negative one a faster fall. A descent's rate in the readings is a
size, not a velocity, so there a positive difference means the log fell faster.

They come by phase, cut at the log's own burnout and apogee: boost, coast and descent; or ascent and
descent where the log's burnout can't be read whole; or one flight where its apogee can't. Each phase gives:

- the **mean**, with its sign, which shows a steady lean;
- the **RMS** (root mean square), which shows the size whatever the sign;
- the **largest**, with its sign and when it fell, which shows a single bad moment.

Here is a real one: Bella Lui's 2020 flight, from [the report](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md). Its ascent's height residual has a
mean of −0.6 m (−2.0 ft) and an RMS of 3.5 m (11 ft). Its descent's mean is −10.4 m (−34 ft) and its RMS
11.5 m (38 ft). So the simulation climbed with the log and then fell a little more slowly than it.
Two open issues bear on these residuals, and the report lists both. A barometer's port or vent can make its
trace read low in the climb, which makes a simulation that climbs too slowly look closer ([#1344](https://github.com/nrdptel/fusionspace-eridanus/issues/1344)). So a
small ascent residual doesn't prove the climb is right. Bella Lui's altimeter is also taken as barometric without
evidence of how it made its height ([#674](https://github.com/nrdptel/fusionspace-eridanus/issues/674)).

## How the two are made comparable

A logged height and a simulated one aren't the same quantity, so the simulation is read the way the log is.
HPR Sim writes the simulated flight as a noise-free log and hands it to the same reader. It samples it as
often as the real log did between liftoff and apogee, every 0.01 to 2 s. The descent is left out of that
count, as some loggers record less often after apogee. Where most of the climb's own samples come at a slow rate,
the simulation is read at that rate too. Its climb can then look closer to the log than it is, and no warning
names that cause.

That rate is the heights'. A simulated accelerometer is read every 0.01 s, whatever the log's rate. A motor's
peak can be shorter than the time between two of the log's heights.

Reading both the same way has three effects.

- **The height.** A barometric logger reads the [standard atmosphere](glossary.md)'s altitude of the pressure
  around it, so on a warm day it reads low. The simulated height is turned into what that barometer would read
  in the air you gave the simulation. A log's main altitude, or a column you map as a pressure or an altitude
  above ground or sea level, is taken as a barometer's. If it is a GPS receiver's, give `--height-reads height-climbed`. A log holding only a GPS channel is refused, as
  its liftoff can't be read. The output says which reading it used.
- **The readings.** Apogee, top speed and the rest come through the same filters on both sides. Each logged
  reading keeps its bound, its 90% interval and whether it was measured or derived, as
  [`hpr analyze`](reading-a-flight-log.md) gives it. The simulated cell has no interval or provenance, as it wasn't
  measured. In `--json` it keeps a bound, which is only the reader's.
- **The clocks.** A log's clock has no ignition on it, so the two line up by what the reader calls liftoff on
  each. The output gives the bound on that, from 1.63 to 3.14 s on [the 6 public flights compared this way](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md). That is what the reader
  can promise of a liftoff, not a measured misalignment. On a log with coarse steps, the log's liftoff reads
  late, so an ascent's height residual leans positive. A log that starts at launch, too late for its
  liftoff to be read, is refused, as one of the public flights' was: nothing would line the clocks up. Set the logger to keep a few
  seconds from before liftoff, if it can.

The heights are the log's own samples, not smoothed. An ejection charge's pressure spike, or a garbled row,
shows as a residual. The speeds are [the smoother's](physics/smoother.md), each with its standard error in
`--json`, with any GPS set aside on a barometric log, so they stay on the height's scale. If the smoother can't
read the log, the speed says why.

## What it warns of

After the result, `hpr compare` prints a warning for each known issue that bears on it, by number.
A warning withdraws nothing. It says what to trust less.

- **The log's readings'**, each starting `warning: readings, issue`. They are the known issues of
  the readings this comparison shows from the log: its liftoff, apogee, top speed, flight time
  and canopies. Each says where a reading, its bound or its interval may lean, or was never
  checked ([each one's condition](physics/log-readings.md#warnings-that-name-an-issue)). A
  reading that leans moves its row's difference from the simulation by as much.
- **The comparison's own** ([#1262](https://github.com/nrdptel/fusionspace-eridanus/issues/1262)), in two parts, each where it holds. A height read as a
  barometer's carries an interval that is mostly the day's air. A simulation flown in the standard
  atmosphere leaves the day's air in the residuals. One flown in the day's air has already taken
  it. Either way, a simulated reading inside the log's interval agrees less closely than it looks.
  The second part is about the clocks. The simulation's liftoff is read on a track with no noise
  and no gaps. Noise or height steps on the log's pad can time its liftoff late. A climb the
  simulation over-predicts then shows smaller height residuals than it has. A gap in the log's
  samples at liftoff can time it early, which does the same for an under-predicted climb. That part
  prints when the pad's noise or steps, or a gap nearby, make the log's liftoff less certain than
  the simulation's. It also prints when the next height after the log's liftoff comes more than two
  and a half of the climb's usual sample intervals later. One lost sample makes it two, and doesn't
  set that off.
- **The smoother's**, on the speeds. No real flight has checked its intervals ([#981](https://github.com/nrdptel/fusionspace-eridanus/issues/981)). Its
  speed at apogee leans low on the synthetic flights ([#1760](https://github.com/nrdptel/fusionspace-eridanus/issues/1760)). And where no trusted GNSS track
  spans the flight's heights, the smoothed speeds hold the day's air at a prior, as the heights
  do ([#1041](https://github.com/nrdptel/fusionspace-eridanus/issues/1041)), and past 4,800 m (15,748 ft) the barometer's gain is allowed too little
  ([#1752](https://github.com/nrdptel/fusionspace-eridanus/issues/1752)). Six more say where the synthetic flights its intervals were judged on
  differ from this log: their loggers' noise ([#725](https://github.com/nrdptel/fusionspace-eridanus/issues/725)), on every comparison, and their
  barometers' ([#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958)), their pads ([#876](https://github.com/nrdptel/fusionspace-eridanus/issues/876)), a Blue Raven's or an Eggtimer's
  sample rates ([#1299](https://github.com/nrdptel/fusionspace-eridanus/issues/1299)), a supersonic Blue Raven's coast ([#875](https://github.com/nrdptel/fusionspace-eridanus/issues/875)) and a GNSS
  receiver's lag ([#717](https://github.com/nrdptel/fusionspace-eridanus/issues/717)), each where the log shows it
  ([the smoother's warnings](physics/smoother.md#its-warnings)). One more is for a log that may be a Blue
  Raven's. A charge's pressure pulse can outlast the half second in which the smoother gives the barometer less weight,
  so the speeds near it may be off ([#1950](https://github.com/nrdptel/fusionspace-eridanus/issues/1950)).
- **The simulated flight's**, as `hpr sim` gives them. They say where the drag, the stability or
  the flight path is known to read wrong on a flight like this one.

`--json` holds them as `reading_issues`, `comparison_issues`, `speed_issues` and `issues`. The design's and the
motor file's warnings follow the notes, as `hpr sim` gives them. So do the weather profile's. One
is for a site more than 100 km (62 mi) from where the profile was measured. Another is for a
simulated flight that rose past the profile's top level, where the top's wind is held. The third
comes with every profile: it keeps no time, so nothing checks it against the launch's
([the weather's warnings](VALIDATION.md#the-weather-warnings)). `--json`
holds all of these as `warnings`. So is one that starts `the simulated flight`, where that flight is
[unstable under power](physics/metrics.md#unstable-under-power): its apogee is then not a prediction.
A figure `--plot` writes holds no warning. The run that writes
it prints them.

## What it leaves out

- A log that reads no landing stops at its end, and says so. A log that outlasts the simulated flight counts
  those samples and compares them with nothing.
- A one-stage design with no parachute falls ballistically after apogee, so a note says its descent means nothing.
  `hpr sim` flies no recovery device from a rocket's `.json`; an `.ork` or `.hpr` flies its own.
- On a staged flight the simulated track is the stack's, then the upper stage's, so a booster's log compares
  only up to the split.
- `--launch-time log` reads a time from an AltosUI CSV only. AltOS's telemetry and flash records
  keep two digits of the year, and the flash's date may not be the flight's. Some other formats,
  such as GPX or NMEA tracks, do state dates, but the command doesn't read them yet, so give the time.
- The weather source's air and wind are a model's, hourly, on a grid some kilometers wide, not a
  measurement at the pad. The figure shows the gap between the log and each simulation; it doesn't
  say which part is the weather's.
- The simulated flight's warnings are those of the flight the residuals are against. With `--plot` under the launch
  day's conditions, the command prints the launch day's warnings only, and the figure itself holds
  none. `hpr sim` at the same site, without the launch day's conditions, prints those of the
  flight as designed.
- A warning covers a known issue. An error in the simulation that no issue records still goes into
  the residuals, with nothing to say so.
- It fits nothing. [`hpr fit`](fitting-a-flight.md) fits the drag, impulse, wind and mass to the
  log.

For a record or a certification, the altimeter's own reading is the one to log, and the range
safety officer decides.
