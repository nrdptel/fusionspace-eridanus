# A tour of the analyzer

Read a flight log with the analyzer, set it beside its simulation, and see how it read a public
team's flight.

This tour is for a flier who has the analyzer installed, or is deciding whether to install it.
They want to see in a few minutes what it does with a log. The tour shows what it prints, how to
read it, and what it found on a public flight. It reads the log of the small rocket the how-to
guides use, then turns to a team's flight that left a log. Each step links to the page that
covers it in full.

[FusionSpace HPR · Analyzer](the-analyzer.md) says what the analyzer is and how to install it.

> **How far to trust it.** A test reads every number in this tour's text from a committed report.
> CI reruns its commands and Python and redraws its picture from a command's output. The guide rocket's log is
> invented from a simulation with its heights read low, so it shows the reading, not a real
> flight.
>
> The tour ends on a public flight. It's one of 6 public teams' logs set beside HPR Sim's flight.
> Where the analyzer read the apogee, HPR Sim's missed the logged one by 6.1% on average without signs
> ([report][residuals]). A miss doesn't say which is wrong. The safety code and the range safety officer (the
> RSO) decide whether a rocket flies.

## Read a log

**`hpr analyze` reads a log on its own, with no design file, and says what the rocket did.** The
tour's log is
[`validation/fixtures/logs/compare/level-1-flown.csv`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/logs/compare/level-1-flown.csv).
It is the guide rocket's flight in a wind, with its heights read low and rounded to a foot
([how it is made](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/logs/compare/make.py)).
Its mapping file says what its one column holds and in which unit, as you'd write one for your own
logger ([Reading your own logger](your-own-logger.md)).

Run the commands from a copy of the repository
(`git clone https://github.com/nrdptel/fusionspace-eridanus`). The picture shows the run as a
terminal shows it, with five parts marked:

![What `hpr analyze` prints for the guide rocket's log, as a terminal shows it, with balloons A to E at how the file was read, the readings, the smoothed apogee and health card, the trust note and the warnings.](images/analyzer-tour-analyze.svg)

- **A, how it was read.** The file, the mapping that read it, and how many samples it holds over
  what time. Then the logger's sampling and step, which set how fine a reading can be.
- **B, the readings.** The liftoff, the apogee, the top speed, the landing, the flight time, the
  descent rates, the top acceleration and the burnout. Each gives the bound its error stayed
  within on HPR Sim's synthetic flights. Most also give an interval the truth fell in nine times
  in ten. An interval need not hold its reading: liftoff is read late, so its interval lies
  before it ([the intervals](physics/log-readings.md#the-90-intervals)). A reading the log can't
  support is withheld, with the reason. Here four are, the top speed because the climb is fast
  enough that the barometer's port may read the flow over the nose.
- **C, the smoother.** A second reading of the apogee, from a track smoothed through every
  sample. Under it, a health card says how many samples the smoother weighed and which stretches
  it trusted less ([the smoother](physics/smoother.md)).
- **D, how far to trust it.** What the readings are, what their bounds were checked on, and what
  to do before relying on them.
- **E, the warnings.** Each names a known gap in how the readings or the smoother work, and the
  issue that tracks it. It says which way the gap can push them, or that the way isn't measured. Most say the
  intervals were judged on synthetic flights alone.

The same run as text, to copy or search:

<!-- cli: example `hpr analyze validation/fixtures/logs/compare/level-1-flown.csv --mapping validation/fixtures/logs/compare/level-1.mapping.json` -->

```text,wrap
$ hpr analyze validation/fixtures/logs/compare/level-1-flown.csv --mapping validation/fixtures/logs/compare/level-1.mapping.json
level-1-flown.csv: read by the mapping level-1.mapping.json
2596 samples, from 0.00 s to 259.50 s
readings from the logger's barometric altitude, sampled every 0.100 s in steps of 0.305 m, after a 0.40 s running median
1 channel: Altitude (ft) (altitude above ground)

liftoff           10.10 s, within 1.04 s, 90% interval 9.67 to 9.93 s
apogee            1015.6 m (3332 ft) above the pad, within 77.2 m (253 ft), 90% interval 966.7 to 1063.8 m (3171 to 3491 ft); at 21.65 s, within 0.93 s, 90% interval 21.44 to 21.96 s, 11.55 s after liftoff
top speed         withheld: the climb's speed reaches 269.4 m/s, at or above 227.7 m/s, where the barometer's port may read the transonic flow over the nose
landing           254.00 s, within 4.06 s, 90% interval 253.49 to 255.36 s; 232.35 s from apogee, at 4.4 m/s (15 ft/s) on average, within 0.5 m/s (2 ft/s), 90% interval 4.1 to 4.6 m/s (13 to 16 ft/s)
flight time       243.90 s, within 5.10 s, 90% interval 244.56 to 245.80 s
drogue descent    withheld: the descent shows no drogue's leg, which at the ground's density falls faster than 7.2 m/s up to the main's opening. That mark is 1.6 times the rate near the ground, 4.2 m/s, or 3 m/s more if that is more. A drogue's leg would also fall on median faster than 1.4 times the rate near the ground. So the rocket came down under one canopy, or under a drogue no faster than the mark, which reads as one. The main's descent is then the whole descent's, from apogee
main descent      4.4 m/s (15 ft/s), within 0.4 m/s (2 ft/s), 90% interval 4.1 to 4.6 m/s (13 to 15 ft/s), from apogee at 21.65 s to landing at 254.00 s, 1015.6 m (3332 ft) to 1.8 m (6 ft) up; the mean rate from apogee: height lost over time taken, so the fall from rest there is included
top acceleration  withheld: the log has no accelerometer; HPR Sim doesn't difference a height twice to make one, as its steps would read as spikes of many g
burnout           withheld: burnout from the speed's peak needs the top speed, which is withheld above
smoothed apogee   1016.1 m (3334 ft), 90% interval 962.7 to 1069.5 m (3158 to 3509 ft), at 21.70 s
health card       barometer: 2596 samples, 2596 fused, 0 rejected, 0 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.0273; largest test ratio 0.0315 at 10.2 s, Mach 0.03
                  barometer de-weighted: transonic 11.3–13.0 s, charge 20.6–23.6 s
                  pass back: every step smoothed

How far to trust it. The logger's own samples, read by HPR Sim in the units your mapping, layout or
FIP header states, not simulated. They are as right as those units are. Each reading states the
bound its error stayed within on HPR Sim's synthetic flights. They cover rates from 500 to 0.5
samples a second, steps up to 10 m or 100 Pa, and air within 15 K of standard. A reading the log
can't support is withheld, with the reason. The top speed is derived from the heights, and withheld
from Mach 0.8, where a barometer's port may read the flow over the nose. Those bounds hold only if
the units are right. Check a unit against a known height, such as the launch site's elevation from a
GPS altitude. For a record, go by the logger's own figures.
More: https://hpr.fusionspace.co/your-own-logger.html
warning: readings, issue #701: the heights are the altitude the log's record holds, for most loggers the logger's own height column, and nothing here checks it against the height a logged pressure gives; public logs' height columns have read above their own pressure's height, and a pad reading taken off inside the logger can carry a step, so a height, speed or rate off the track may be off by more than its bound
warning: readings, issue #725: the 90% intervals and lower ends were fitted and judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder, runs on longer from sample to sample, or dips deeper at a charge can make an interval hold less than it says
warning: readings, issue #761: a charge's pressure transient that climbs into the track's top no faster than a coast can reads as the apogee, however high it stands; no synthetic logger writes one, so the apogee's height, its time, their bounds and the rates of descent measured from the apogee were never held against one
warning: readings, issue #774: the apogee time's bound counts the track's noise once where the other bounds count it at both ends, so it may be too narrow, and the mean descent rate's bound, which carries it, with it; it held on the synthetic flights it was tuned on
warning: readings, issue #805: the descent reads as one canopy's, and so does one under a drogue no faster than the walk's mark, 1.6 times the rate near the ground or 3 m/s more, whichever is more; if the rocket fell under a drogue first, the rate given is the whole descent's, higher than the main's own, and its bound may not reach the main's true rate
warning: readings, issue #958: the synthetic barometers the intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals of readings off a barometer isn't measured
warning: readings, issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate were fitted and checked on synthetic flights alone; no real flight with a truth taken apart from its log, such as a second logger's or a ground tracker's record, has checked them, and a real logger's port, noise or day's air may make them miss more often than they say. A warm day does: on the synthetic flights flown more than 10 K warmer than the standard atmosphere, above about 25 °C at sea level, the apogee's height, the top speed and the rates of descent lay above their intervals more often than 1 time in 5. Give hpr analyze the day's --temperature: without it their bounds allow for 15 K, about 30 °C at sea level, and a hotter day can pass even those
warning: readings, issue #1056: the apogee time's 90% interval is fitted over the synthetic loggers together and leans by logger; on the synthetic AltOS logs, whose sample rate drops at apogee, the truth lay later than the interval more often than 1 time in 20, and on another synthetic logger's earlier, so the interval may hold less than it says
warning: readings, issue #1062: the 90% intervals of liftoff, landing and the flight time are fitted over the synthetic loggers together and lean by logger; a logger's sample rate and step move each reading in ways one share of its bound doesn't follow, so on some loggers an interval holds less than it says
warning: readings, issue #1299: the synthetic flights the intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, an interval was judged on samples up to ten times as dense as its file's, and how that moves it isn't measured
warning: readings, issue #1301: the bounds take the barometer's gain error as 0.25% of the pressure's change from the pad, a reading of the MS5607 datasheet's band for a sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or hotter sensor the sheet's band is wider than the bounds take, so the heights', the top speed's and the descent rates' bounds may be too narrow
warning: smoother, issue #725: the smoother's 90% intervals were judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say
warning: smoother, issue #958: the synthetic barometers the smoother's intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals isn't measured
warning: smoother, issue #981: the smoother's 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them, and a real logger's port, noise or charges may make them miss more often than they say
warning: smoother, issue #1041: with no trusted GNSS track across the flight's heights, the smoothed heights and speeds hold the day's air at a prior of 15 K either side of the standard atmosphere, which no measurement of launch days backs; on a day hotter than that the truth lies outside the interval, the heights and speeds reading too small, and on a colder day too large
warning: smoother, issue #1299: the synthetic flights the smoother's intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, the intervals were judged on samples up to ten times as dense as its file's, and how that moves them isn't measured
warning: smoother, issue #1950: the log may be a Blue Raven's, and the smoother de-weights its barometer for 0.5 s from each charge; on a public Blue Raven log the main charge's window ran from 47.80 to 48.30 s, and its pulse ran on past it, the barometer reading 1445.6 ft at 47.80 s, 4133.7 ft at 48.32 s and 1208.8 to 2247.3 ft from 48.84 to 49.20 s, so a charge's pressure can reach the smoothed heights and speeds near it; how long Blue Raven pulses last, and which way they move the track, isn't measured
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>
```

<!-- cli: end -->

[Reading a flight log](reading-a-flight-log.md) explains each reading, and the bounds behind them.

## Set it beside its simulation

**`hpr compare` reads the same log, flies the design, and says where the two parted.** It takes
the log, the guide rocket's design file and the same mapping:

<!-- cli: example `hpr compare validation/fixtures/logs/compare/level-1-flown.csv validation/fixtures/ork/guides/level-1.ork --mapping validation/fixtures/logs/compare/level-1.mapping.json` -->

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

- The header says what was flown and in what air. With no weather given, the design flies in
  the standard atmosphere and no wind, which this log's flight didn't have. It also says how the
  two clocks were lined up, and that the simulation's height is read as the log's barometer would
  read it.
- The residuals are the logged height and speed less the simulated ones, phase by phase. The
  log's heights were read low, so the height's residuals are below zero all the way.
- The readings set each of the log's readings beside the same reading taken from the
  simulation.

A residual can't say whether the log, the simulation or the clocks got it wrong.
[Fitting a simulation to a flight](fitting-a-flight.md) finds which inputs would explain the
flight. It moves the drag, impulse, wind and mass until the simulation passes through the log.
Its drag interval fails one of its synthetic tests: the fitted drag can read high, so a flight
predicted with it reads low ([the caveat](fitting-a-flight.md#the-caveat)).
[Comparing a flight with its simulation](comparing-a-flight.md) covers the weather and the plot.

## From Python

**The `fusionspace.hpr` package reads the same log and fits it.** `FlightLog.read` takes the log
and its mapping, and `readings()` gives what `hpr analyze` printed as a dict. `fit` runs the fit
`hpr fit` runs ([Fitting a simulation to a flight](fitting-a-flight.md#run-it)). Install the
package from the latest release, or build it from your copy of the repository
([Python](python.md#install-it)). Run this from the repository's root. It prints the apogee and
why the top speed was withheld. Then it fits the guide rocket's flight to the log. The
`Environment` is a latitude, a longitude and an elevation: sea level, in standard air with no
wind given. The rail is the commands' default:

<!-- python: example -->
```python
from fusionspace import hpr

folder = "validation/fixtures/logs/compare"
log = hpr.FlightLog.read(f"{folder}/level-1-flown.csv", mapping=f"{folder}/level-1.mapping.json")
readings = log.readings()
apogee = readings["apogee"]
print(f"apogee {apogee['height_m']:.1f} m above the pad, within {apogee['bound_m']:.1f} m")
print(f"top speed {readings['max_speed']['status']}: {readings['max_speed']['reason']}")
rocket = hpr.Rocket.from_file("validation/fixtures/ork/guides/level-1.ork")
fitted = log.fit(rocket, hpr.Environment(0.0, 0.0, 0.0), rail_length_m=1.5)
for row in fitted["parameters"]:
    interval = row["interval_90"]
    said = f"{interval['low']:.3f} to {interval['high']:.3f}" if interval else row["no_interval"]
    print(f"{row['parameter']}: {row['value']:.3f}, {said}")
print(f"the fitted flight misses the log by {fitted['rms_m']:.1f} m RMS")
```

```text
apogee 1015.6 m above the pad, within 77.1 m
top speed withheld: transonic
drag_scale: 1.038, 0.985 to 1.086
impulse_scale: 0.954, 0.921 to 0.989
burn_time_scale: 1.035, not_asked
wind_east_m_s: 5.542, height_alone
wind_north_m_s: 0.042, height_alone
mass_scale: 1.003, 0.986 to 1.021
the fitted flight misses the log by 0.8 m RMS
```
<!-- python: end -->

The apogee is the one `hpr analyze` printed, and a test holds the two equal. The bound's last digit
can differ, as the command rounds a bound up and the example to the nearest tenth. `transonic` is
the reason's code for the withheld top speed, as the JSON output gives it. The fit's lines are its
parameters. Each `_scale` multiplies the design's or the motor file's own value, so one is no change, and most come
with an interval. `not_asked` marks the burn time's scale, whose interval was never tested.

The east wind is no finding. Heights alone can't tell wind from a low flight. So on a log with no
latitude and longitude, the fit is told a floor of wind, toward the east when none is given.
`height_alone` marks that wind, which has no interval
([the wind on a log of height alone](fitting-a-flight.md#the-wind-on-a-log-of-height-alone)).
The log is invented, so these answers aren't checked against a real flight here. The drag's
interval carries the caveat above, and the impulse's has one of its own
([the warnings](fitting-a-flight.md#the-warnings)). A fit's last digits differ by platform: the
lines the fit prints, from `drag_scale` to the RMS miss, can end in other digits on another
machine. So CI holds the block's numbers exactly only on the Mac that wrote them. Elsewhere it
masks each number and checks the words, such as `not_asked` and `height_alone`.
[Fitting a simulation to a flight](fitting-a-flight.md#from-python) gives the rest of what `fit`
returns.

## A public flight

The guide rocket's log is invented, so it says nothing about real loggers. The public teams'
logs in the [residuals report][residuals] are real. The analyzer reads each one as it reads any
log. HPR Sim flies the team's design in a [reanalysis](glossary.md#reanalysis) of its day's
weather, read as the team's altimeter would read it.

The tour takes the middle one by a rule, not by choice. Of the 5 flights whose log reaches the
landing and reads the apogee, it takes the one whose miss, without its sign, is the median.
That's Genesis, EuRoC 2023, the report's case *genesis*. EuRoC is the European Rocketry Challenge. If a rerun of the report moves
the middle, the tour moves to the new one.

Genesis's log read the apogee at 2,915 m (9,564 ft) above the pad, 23.69 s after liftoff. Its
bound is 218 m (715 ft), and its interval runs from 2,776 m (9,108 ft) to 3,053 m (10,016 ft).
Read the same way, HPR Sim's flight of its design topped out at 2,745 m (9,006 ft), at 23.04 s.
That's a miss of −5.8%, so HPR Sim read low, below the log's interval. The log's own bound is
wider than the gap between them. A barometer's port or vent can also read the climb's heights off by
tens to hundreds of meters ([a known issue](https://github.com/nrdptel/fusionspace-eridanus/issues/1344)).
For a waiver or a field's ceiling, a low reading is the side that flatters: the rocket climbs past
the height that was planned for.

A miss here is the simulated apogee less the logged one, over the logged one, so a low reading is
below zero. The report's residuals go the other way, the logged value less the simulated one. Its
page gives each reading's interval where it states one, and its JSON file also gives the
bound.

One flight says little alone, so here it is beside the rest. Of the report's 6 logs, the analyzer
read the apogee from 5. It withheld the other's: that log's top is a spike, such as a charge's,
so which sample is the apogee can't be told. On those 5, HPR Sim's apogee missed by −9.1% to
+10.4% one by one, 6.1% on average without signs and +0.1% with them. A seventh log, Cavour's, isn't
among them. It starts at launch, too late for its liftoff to be read, so the report can't set it beside a
flight. [The report on the flights' apogees][real] still scores it. The report's known issues say the
altimeters are taken as barometric without evidence, and the designs' fin edges are guesses.

**Sources.** The public flights are among those RocketPy's documentation flies against their
teams' logs. The reanalysis is ERA5, generated using Copernicus Climate Change Service information
2026, and contains modified Copernicus Climate Change Service information 2026. Neither the
European Commission nor ECMWF is responsible for any use made of it. The
[residuals report][residuals] gives the full attribution and the ERA5 citation.

## Where next

- For your own log, start with [Reading a flight log](reading-a-flight-log.md). If the analyzer
  doesn't know your logger, read [Reading your own logger](your-own-logger.md).
- To set a flight beside its simulation, read
  [Comparing a flight with its simulation](comparing-a-flight.md) and
  [Fitting a simulation to a flight](fitting-a-flight.md).
- [Compared with other log tools](analyzer-compared.md) says what the analyzer does beside the
  tools fliers read their logs with.
- Every command and flag is in [The command line](cli.md).
- To simulate a flight first, take [A tour of HPR Sim](simulator-tour.md).

[residuals]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md
[real]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md
