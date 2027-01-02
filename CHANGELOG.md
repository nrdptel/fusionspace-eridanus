# Changelog

Each release of FusionSpace HPR (called hpr-sim before release 0.1) has an entry here: what it holds, what works, how far to trust it, and the
gaps known when it was built. One version number covers every crate, the `hpr` command line and
the Python package. Until 1.0, a new minor version (0.2, 0.3) may change the library's API; a
patch release (0.1.1) is made only to fix a critical issue
([the release plan](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0162-the-suite-and-its-releases.md)).

## 0.2.3 (2026-12-26)

**Release 0.2.2 with fixes for numbers that could be wrong with no warning, and for files that could stall
the program.** Before it:

- **`hpr analyze` could read an apogee too low, past the bound it states.** It did so on three kinds of
  flight log: one whose barometer sticks or reaches the end of its range, one from a logger that slows down
  before the top, and a CSV file from an RRC3 altimeter, which usually starts once the rocket is climbing.
- **`hpr` could fly the wrong motor, or a damaged thrust curve.** `AeroTech G12-5`, a G12 with a 5 s delay,
  flew the G125T, with more than ten times the thrust. A motor file fetched from ThrustCurve.org flew with
  none of its faults said. Now a fetched file that a stray comment cuts in two is passed over, and what `hpr`
  finds wrong in a file it flies is printed. It can't find every fault.
- **`hpr compare` could make a simulation that flies high look closer to its log than it is,** on a log that
  slows down after the top.
- **A small file could hold `hpr` for minutes or fill the computer's memory.** And a Python Monte Carlo run
  could wait forever in a forked process.

It also adds one thing to the library: a flight from one JSON request.

If any of these may fit a log you have read, compared or fitted, or a motor you have flown here, or you
aren't sure, install 0.2.3 and run it again.
Every number it prints is still an estimate from a model or a reading of a log, never a go/no-go
verdict: a motor's printed data and your range safety officer decide.

### What it holds

The same parts as 0.2.0, below, for the same six systems.
[Install a release](https://hpr.fusionspace.co/getting-started.html#install-a-release) names each
system's files and says how to install each.

### What works

Everything 0.2.2 did, below, and:

- **A barometer that stays long at one height counts as a gap in the log.** What the rocket could have climbed
  meanwhile goes in the apogee's bound, which is how far off the reading may be. If that is too much, the
  apogee is withheld, and the reason says why. If the barometer never moves again, the apogee is a floor: the
  rocket went at least that high. One invented flight reached 1,708.8 m (5,606 ft), and its barometer read
  no higher than 1,523.8 m (4,999 ft). 0.2.2 read 1,523.8 m within 113.3 m (4,999 ft within 372 ft), and 0.2.3 withholds it
  ([#2205](https://github.com/nrdptel/fusionspace-eridanus/issues/2205),
  [the rule](https://hpr.fusionspace.co/physics/log-readings.html#a-sensor-that-stays-at-one-height)).
- **A logger that slows down before the top is read at its rate there.** One invented flight reached 131.9 m
  (433 ft). 0.2.2 read 117.1 m within 12.2 m (384 ft within 40 ft), and 0.2.3 reads within 3 m (10 ft) of its top
  ([#2204](https://github.com/nrdptel/fusionspace-eridanus/issues/2204),
  [the rule](https://hpr.fusionspace.co/physics/log-readings.html#a-log-that-slows-before-its-top)).
- **An RRC3's CSV file no longer reads its apogee low by the climb it leaves out.** It usually starts one second
  before the rocket passes the altimeter's arming altitude, and counts its heights from there. The pad is now
  placed below the file's first row, taking the altimeter to be armed at 300 ft (91 m), as it ships. That is an
  estimate, so the apogee can still be off either way, and its bound allows for that. One invented flight
  reached 250.1 m (821 ft). 0.2.2 read 208.1 m within 19.8 m (683 ft within 65 ft), and 0.2.3 reads within
  5 m (16 ft) of its top
  ([#2212](https://github.com/nrdptel/fusionspace-eridanus/issues/2212),
  [the rule](https://hpr.fusionspace.co/physics/log-readings.html#before-the-first-sample)).
- **Liftoff and the flight time are withheld on such an RRC3 file,** as the rocket left the pad before it
  begins. So it can no longer be compared with a simulation, or put on one timeline with another log.
- **A motor named with its delay in seconds never flies another motor.** `H14-8` flew the H148R. Such a name
  is now refused, but for the kinds under *Known gaps*. The refusal gives the motors it could mean and how to
  give the delay. For `H128W-14` it suggests `--motor H128W --delay 14`. A design file's motor is looked up by the same rule
  ([#2228](https://github.com/nrdptel/fusionspace-eridanus/issues/2228),
  [a name with its delay](https://hpr.fusionspace.co/cli.html#a-name-with-its-delay)).
- **A few motor names must now be typed another way.** `A8-3` and `B4-4` no longer pick Quest's motors, since
  they also name another maker's A8 or B4 with its delay. Quest's are `Quest A8-3` and `Quest B4-4`. A hyphen
  or a space between two digits has to be there: `1266J760-19A` is found, and `1266J76019A` no longer is.
- **A fetched motor file's warnings are printed,** and so is a thrust curve more than 1% from ThrustCurve.org's
  record. One invented motor's file was cut short by a stray comment. A rocket flew to 649.6 m (2,131 ft)
  on it, where the whole file takes it to 1,485.8 m (4,875 ft), and nothing said so. 0.2.3 passes
  over a file cut in two like that, and refuses the motor if no other file of it reads. It can still fly a
  curve damaged another way, even one far from ThrustCurve.org's figures, with only a warning, or
  none, so read any warnings
  ([#2209](https://github.com/nrdptel/fusionspace-eridanus/issues/2209)). A fetched file that holds a second motor
  is passed over. `Motor::warnings` gives the warnings in Rust. Python raises each as a `UserWarning` when it
  reads a motor file, and keeps them in `warnings`.
- **A file may only ask for so much.** A design, motor, weather or log file that asks for more work than
  a set limit is refused, with the reason. A design with more than 256 parts and motors still flies, but its
  apogee gets no ranges, and a line says why
  ([what a file from outside may ask for](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0462-what-a-file-from-outside-may-ask-for.md)).
- **`hpr compare` reads the simulated flight as often as the log's climb.** On a log that slows down after the
  top, it read the simulated climb too coarsely, so a simulation that flies high could look closer to the
  log than it is ([#2187](https://github.com/nrdptel/fusionspace-eridanus/issues/2187)). That was a known gap
  of 0.2.1 and 0.2.2.
- **A Python Monte Carlo run finishes in a forked process,** as `multiprocessing` makes on Linux up to Python
  3.13. Ctrl-C now stops a run made on Python's main thread, once the flights being computed have finished. A run
  gives the numbers it gave before
  ([#2225](https://github.com/nrdptel/fusionspace-eridanus/issues/2225)).
- **The library flies a flight from one JSON request,** through `hpr::request`. A C interface and a WebAssembly
  package use it. Neither is among this release's files: you build them from the repository
  ([C and the browser](https://hpr.fusionspace.co/c-and-the-browser.html)).

In Rust, a log's readings gain one field, `pad_placed_within_m`: how far the pad may lie from where an RRC3's
file places it. Code that reads the other fields still builds; code that makes its own `Readings`, or takes one
apart without `..`, must name the field. The library gains names besides, and loses none.

### How far to trust it

As 0.2.2, below, with these differences. No flight, drag or motor model changed. So the apogee
`hpr sim` gives moves only where 0.2.2 flew a motor, a curve or a file that 0.2.3 refuses or passes over.
Two other simulated numbers can move with the log beside them. `hpr compare` reads its simulated flight more
finely. What `hpr fit` finds and predicts can move, or be refused, on any log the new rules read differently: one
whose barometer stays at one height, one that slows down before the top, or an RRC3's.

The new log rules were checked on invented flights, whose truth is known. The invented RRC3 files were written by the
same rule that reads them, so they can't show that the rule is right. No real log has a measured height beside it, so
none can show that a reading is right.

The new rules also withhold some readings that may have been sound. Of the 1,058 records in the project's
sample logs, 574 now give an apogee, where 590 did.

### Known gaps

Those of 0.2.2, below, less the one on `hpr compare` that 0.2.1 lists. And these on reading a log:

- A barometer that sticks for a while on the way down can read the main's opening, and its descent rate, far
  too high ([#2217](https://github.com/nrdptel/fusionspace-eridanus/issues/2217)).
- A short stay at one height, one hidden in noise, or one in a slow log can still pass. The apogee can then
  read low past its bound, with no warning, and the top speed and burnout can be wrong too.
- A main that fails near the ground is averaged away in the main's descent rate, so a hard landing can read soft
  ([#2214](https://github.com/nrdptel/fusionspace-eridanus/issues/2214)).
- An RRC3 set to arm below 300 ft can read up to about 61 m (200 ft) too high. That is inside its bound, unless a
  surge of pressure disturbed the file's first rows
  ([#2222](https://github.com/nrdptel/fusionspace-eridanus/issues/2222)). `hpr fit` doesn't carry the error in
  an RRC3's pad ([#2221](https://github.com/nrdptel/fusionspace-eridanus/issues/2221)).
- The counts behind `hpr fit`'s 90% intervals were made before these log rules, and haven't been made again
  ([#2216](https://github.com/nrdptel/fusionspace-eridanus/issues/2216)).

And on files and motors:

- The limits on a file count steps, not how long a step takes. A design made to use every limit can still
  take far longer than a real one. `hpr sim --no-spread` leaves out the scattered flights behind the ranges.
- Two kinds of name with a delay still go to ThrustCurve.org, which drops the delay. One is of a motor that
  isn't in the bundled catalog, and the other has its delay typed another way, such as `G12-5s` or `H128W14`.
  The right motor can then fly with no ejection charge, and nothing says that the delay was dropped.
- A name that ends as a delay does sets no delay. `168H54-10A` is a motor's own name, and flies with no ejection
  charge until you add `--delay 10`. `G75-M` is AeroTech's G75M, not another G75 with a medium delay.

## 0.2.2 (2026-12-23)

**Release 0.2.1 with fixes to what `hpr analyze` reads from a flight log.** It could read these logs
wrong, with no warning:

- **One that misses part of the flight.** A radio loses packets, a card stalls, or a clock jumps, and
  the log holds nothing for a while. The analyzer read such a log as if it held every sample. On one
  invented flight to 1,465 m (4,806 ft) with 20 seconds lost around the top, it read 1,319 m within 98 m
  (4,326 ft within 323 ft).
- **One where a charge jolts the logger just before the top.** The jolt could be read as burnout,
  seconds late.
- **One from a rocket that landed on ground above the pad, or a logger that slows as it lands.** The
  descent could read too slow, with no gap in the log.

If any of these may fit a log you have read, compared or fitted, or you aren't sure, install 0.2.2 and run
it again.
Every number it prints is still an estimate from a model or a reading of a log, never a go/no-go
verdict: a motor's printed data and your range safety officer decide.

### What it holds

The same parts as 0.2.0, below, for the same six systems.
[Install a release](https://hpr.fusionspace.co/getting-started.html#install-a-release) names each
system's files and says how to install each.

### What works

Everything 0.2.1 did, below, and:

- **A gap in the heights goes in a reading's bound, or withholds the reading.** The bound is how far
  off a reading may be. The analyzer works out what each gap could have hidden from the apogee, the top
  speed, the descent rates and the times. If that is within the reading's bound, it is added to it. If it is
  more, the reading is withheld, and the reason says why
  ([A gap in the heights](https://hpr.fusionspace.co/physics/log-readings.html#a-gap-in-the-heights)).
  Rows with a blank height count as lost. The time the main opened takes the gap into its bound, however
  long. Where a gap may hide the opening, the row says that the main may have opened higher than the height
  given.
- **A gap in the accelerometer's samples counts too.** One in the thrust, or between liftoff and the
  first burn the log shows, makes the top acceleration a floor: the peak may lie in the gap, and be
  higher. Where all the log shows after such a gap is a jolt, the top acceleration is withheld. A gap over
  the thrust's end leaves burnout to the top speed's time. Before, burnout could read seconds late, and so
  the time from burnout to apogee short. A burn that a gap cuts short still counts as one.
- **A charge's jolt just before the top isn't read as burnout.** Burnout is then the top speed's time,
  given as a floor. Before, on an invented flight whose motor stopped at 6.60 s, a jolt half a second
  before the top read as burnout at 15.19 s, within 0.10 s
  ([#2192](https://github.com/nrdptel/fusionspace-eridanus/issues/2192)). Nor is a jolt in the last second
  before the top, or one beside a gap, read as the top acceleration.
- **A logger that slows as the rocket lands no longer reads the main slow.** The main's rate now ends at the
  last sample in the air, so it counts no time on the ground.
- **`hpr compare` and `hpr fit` take the same readings,** so neither uses an apogee that is withheld for
  a gap.
- **A landing on ground well above the pad is withheld,** and with it the descent read from it. Before, it
  could read minutes late, and so the descent slower than it was. On ground only a little higher, time
  at rest no longer counts in a canopy's rate where it would move it by much.
- **`hpr analyze --json`, the library and Python name the two new reasons,** `track_gap` and
  `down_above_the_pad`. The library's lists of reasons are open to additions, so code that matches on
  them still builds. The main's opening gains one field, `height_is_floor`. Code that reads an opening's
  fields still builds; code that makes its own, or takes one apart without `..`, must name the field.

### How far to trust it

The gap rules were checked on invented flights, whose truth is known, not on real logs with a gap. The rest
is as in 0.2.1, below. No simulated number moved. A log that samples at one rate and has no gap reads as it
did in 0.2.1, but in two cases: the heights settle above the pad's after the landing, on higher ground or as
the day's pressure drifts; or a charge jolts the logger near the top.

These counts say what changed, not that it is right
([#2193](https://github.com/nrdptel/fusionspace-eridanus/pull/2193)). Of 1,347 real log files that both
versions read, 63 read differently and none is newly refused. Of those, 50 have a gap, blank rows or a
change in how often they sample: 7 lose a reading, and in the rest a bound or a floor changes, or a
value moves within its new bound. In 7 others a canopy's rate had taken in time at rest. Another 4 landed on
higher ground, and 2 had burnout read at a jolt near the top.

### Known gaps

Those of 0.2.1, below, and these on reading a log:

- A clock that stops while samples are lost, or a time column that only counts the rows, leaves a short gap
  or none. The track then climbs or falls faster than it did, and no reading can say so.
- A second motor that lights in a gap, or just before it, goes unnoticed if the gap also hides the top and
  part of the fall. The top speed is then the first motor's, and the apogee may read low.
- Where the heights start only a moment before a gap that holds liftoff and the first of two burns, the top
  speed can be the second motor's.
- A second motor's whole burn can be lost in a gap in the accelerometer's coast. The top acceleration and
  burnout are then the first motor's, and nothing says so.
- A clock that jumps while samples are lost too can hide in the speeds either side of the gap. The mean
  descent can then read slow, past its bound. In a slowly sampled log, a clock jump with no lost samples can
  go unseen, mostly near the top. The flight time and the time from liftoff to apogee can then be off by about
  as much as the jump, or more, and the mean descent can be well off, past their bounds.
- Where a gap may hide the main's opening, the height given can itself read high: a few meters, or tens of
  meters under a drogue not much faster than the main. The main may have opened lower than it, as well as higher
  ([#805](https://github.com/nrdptel/fusionspace-eridanus/issues/805)).
- A logger that drops its sample rate in the descent can read as one canopy, with the main's rate too fast,
  as in 0.2.1.
- On ground well below the pad, the landing reads seconds early, past its bound.
- A charge that fires before the earliest time the apogee's bound allows can still be read as burnout.
- A log that starts in the air, seconds before the top, can take its first heights for the pad, whether it
  holds pressures, altitudes above sea level or heights above the logger's own zero. Every reading is then of
  the flight above that height. The apogee is about the climb since the log began, or less, and the landing is
  when the rocket falls back to where the log began.

## 0.2.1 (2026-12-22)

**Release 0.2.0 with one fix, to a number a flyer may hold to a safety minimum.** `hpr sim` printed
one speed off the rail, as the last rail guide leaves. The International Rocket Engineering
Competition's (IREC's) minimum speed counts an earlier, slower instant, with one guide left on the
rail. So does the European Rocketry Challenge's (EuRoC's), for a rocket with two guides. So a
rocket could look over a minimum it was under. If you hold a design to one, install 0.2.1 and read the
new line. Every number it prints is still an estimate from a model or a reading of a log, never a
go/no-go verdict: a motor's printed data and your range safety officer decide.

### What it holds

The same parts as 0.2.0, below, for the same six systems.
[Install a release](https://hpr.fusionspace.co/getting-started.html#install-a-release) names each
system's files and says how to install each.

### What works

Everything 0.2.0 did, below, and:

- **`hpr sim` prints the speed with one rail guide left,** under the rail exit speed as `with one
  guide left`, for a design with two or more guides at different stations. On *Getting started*'s
  rocket off a 3 m (9.8 ft) rail it is 12.5 m/s (41 ft/s), under the 16.2 m/s (53 ft/s) that 0.2.0
  printed alone. The rail exit speed itself is unchanged
  ([Flight metrics](https://hpr.fusionspace.co/physics/metrics.html#heights)).
- **The library, Python and `hpr sim --json` give it** as `tip_off_speed_m_s`. The library's
  `FlightSummary` gains that field, so code that builds one by hand has to add it.

### How far to trust it

As 0.2.0, below. No model changed, so no figure 0.2.0 printed has moved. A test holds the new speed
to a calculation by hand and to RocketPy's flight of the same rocket.

### Known gaps

Those of 0.2.0, below, and five on the speed off the rail:

- A design file that draws fewer than two guides gets no new line. Add the guides where the rocket has
  them.
- The rail has no friction, so both speeds off it read high by what a real rail rubs off.
- With three guides, two of them behind the center of gravity, EuRoC counts an instant earlier than
  the one with one guide left, so the new line reads high for its rule.
- IREC holds a cluster to its minimum on any single motor lit on the ground. `hpr sim` flies all the
  motors lit at launch together, so for a cluster both speeds read high beside that minimum.
- The table `hpr mc --export` writes has only the last guide's speed.

Two more are in 0.2.0 too. The first was found after it was built, and the second is in its list below:

- **`hpr compare` can show a smaller height error over the climb than there was, with no warning,**
  when the logger slowed down after apogee
  ([#2187](https://github.com/nrdptel/fusionspace-eridanus/issues/2187)). A simulation that flies high
  then looks closer to the log than it is. The issue sizes it on one invented log.
- **The warning about a center of gravity off the axis gives too small a drift**
  ([#2134](https://github.com/nrdptel/fusionspace-eridanus/issues/2134)). Its 14 to 76 m (46 to
  249 ft) is for a typical build. A research note works out 56 to 262 m (184 to 860 ft) at apogee
  with every tolerance it assumes at its limit, on two invented rockets in calm air. That is no bound.

## 0.2.0 (2026-12-21)

**The second release: the flight log analyzer beside the simulator, and a warning wherever a
flight meets one of the 153 issues that the flattering-side sort found can, or may, make a
number look safer than it is.** Every number it prints
is an estimate from a model or a reading of a log, never a go/no-go verdict: a motor's printed data
and your range safety officer decide.

### What it holds

- **The command line, `hpr`,** as an archive for six systems: Linux on x86-64, Linux on 64-bit
  ARM, Macs with Apple silicon, Intel Macs, Windows on x86-64 and Windows on ARM. Linux on 64-bit
  ARM, Intel Macs and Windows on ARM are new. It also comes from crates.io as `fusionspace-hpr-cli`.
  Homebrew installs it on a Mac or on Linux, Scoop on Windows, and `cargo binstall` downloads the
  archive rather than compiling. The Linux archives need the GNU C library (glibc) 2.17 or later.
  The Windows `hpr.exe` carries its C runtime, so it no longer needs Microsoft's Visual C++
  Redistributable.
- **The Python package, `fusionspace-hpr`,** which imports as `fusionspace.hpr`: one wheel per
  system for CPython 3.10 and later (CPython 3.11 and later on Windows on ARM), and the source
  package ([Python](https://hpr.fusionspace.co/python.html)).
- **The library: 13 crates on crates.io,** `fusionspace-hpr`, the front door (`use hpr::…` in
  code), and the `fusionspace-hpr-*` crates under it
  ([the API reference](https://hpr.fusionspace.co/api.html)). Its API changed from 0.1.0's, as a
  minor version before 1.0 may.
- **The license files,** as in 0.1.0: each archive and wheel carries the two licenses, MIT and
  Apache-2.0, the notices of outside sources and the license texts of every crate compiled in
  ([How a release is built](https://hpr.fusionspace.co/releasing.html)).

[Install a release](https://hpr.fusionspace.co/getting-started.html#install-a-release) names each
system's files and says how to install each.

### What works

Everything 0.1.0 did, below, and what follows. [Start here](https://hpr.fusionspace.co/start-here.html#what-works-today)
has each part with its pages.

- **The analyzer.** `hpr analyze` reads a flight log on its own, with no design file: by a
  format's own reader, or another logger's table by a column mapping and binary records by a
  record layout. From any logger's barometric altitude or pressure it takes the liftoff, apogee,
  top speed and landing, each within a bound held on synthetic flights, or withholds one with
  the reason. Two logs of one flight read side by side on one timeline, never averaged, and
  a ghost file carries them on one clock, as JSON, CZML or glTF ([A tour of the analyzer](https://hpr.fusionspace.co/analyzer-tour.html),
  [Compared with other log tools](https://hpr.fusionspace.co/analyzer-compared.html)).
- **A log beside its simulation.** `hpr compare` sets a log against the flight simulated for it,
  with that flight's warnings, and draws both. `hpr fit` fits the drag, impulse, wind and mass the
  log points to, most with a 90% interval
  ([Comparing a flight](https://hpr.fusionspace.co/comparing-a-flight.html),
  [Fitting a flight](https://hpr.fusionspace.co/fitting-a-flight.html)).
- **The apogee's ranges.** `hpr sim` prints the apogee's 50% and 90% ranges under the apogee, each
  with how many of 60 logged flights such a range held, and draws them on its plot.
- **The motors.** ThrustCurve.org's 1,004 solid motors are bundled, as of October 28, 2026, where
  0.1.0 had 32. The 924 with a curve file fly offline, and `hpr motors update` fetches newer ones.
- **The warnings.** Each of the 153 issues in *Known gaps* below prints a warning naming it
  on a flight, log, fit or comparison that meets its condition. Two closed issues warn too: the
  flight margin may read high from Mach 0.6
  ([#1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290)) and past Mach 0.8
  ([#1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198)). So does one opened after
  its update: past Mach 1.2, a body shape the supersonic method has no rule for, such as a widening
  transition leading the body, may read the margin high
  ([#2169](https://github.com/nrdptel/fusionspace-eridanus/issues/2169)).
- **Tip-off,** the rocket pitching as it leaves the rail, is flown by default for a design with
  two or more rail guides at different stations.
- **From Python:** `FlightLog` and `log.fit`, `MonteCarlo.spread`, the `tip_off=` argument,
  `Motor.warnings` and `Flight.notes`; `Rocket.from_file` runs the design checks and raises their
  warnings as `UserWarning`s.
- **Two product guides,** each with a tour and a comparison with other tools:
  [the simulator's](https://hpr.fusionspace.co/the-simulator.html) and
  [the analyzer's](https://hpr.fusionspace.co/the-analyzer.html).

### How far to trust it

[Accuracy](https://hpr.fusionspace.co/accuracy.html) has every comparison, gaps included.
In brief:

- **Against 60 logged flights of fliers' own designs, flown in their day's air, HPR Sim's apogees
  are +8.0% above the logs on average (12.1% without signs), and OpenRocket's +6.7% (11.3%).**
  Neither meets the 5% target. HPR Sim's apogee was within 10% on 31 of them and read low on 15,
  by at most 20%. On the 23 held out from later choices of model, HPR Sim misses by 16.3% without
  signs
  ([private collection](https://hpr.fusionspace.co/accuracy.html#real-flights-of-the-private-collection)).
- **Against 12 public real flights, the mean absolute apogee error is 8.8%,** within 5% on 3 of
  the 12. One by one they miss by −29.16% to +10.39%, and 7 of the 12 read low
  ([real flights](https://hpr.fusionspace.co/accuracy.html#real-flights)).
- **The apogee's ranges.** On those 60 flights a 90% range held the logged apogee on 50, and a 50%
  range on 18, too few for a 50% range; in most misses the logged apogee fell below its range.
- **Given the same drag, whole flights match RocketPy's:** 142 of 142 gated metrics pass on 9
  flights ([against RocketPy](https://hpr.fusionspace.co/accuracy.html#whole-flights-against-rocketpy)).
- **The analyzer's and the fit's 90% intervals were tested on synthetic flights only;** no real
  flight has checked them ([Fitting a flight](https://hpr.fusionspace.co/fitting-a-flight.html)).
- **Three written flyers did twelve tasks from this release's files and its guide alone,** and
  all twelve succeeded. They caught two of the three defects planted in their copy. That shows a
  careful newcomer could follow the guide. It doesn't show that fliers want the analyzer, trust
  its numbers or keep using it, and written flyers aren't counted as people
  ([the flyers' pass](https://hpr.fusionspace.co/analyzer-flyers-pass.html)).

The 60 flights' weather is ERA5, a reanalysis of past weather, generated using Copernicus Climate
Change Service information 2026, and contains modified Copernicus Climate Change Service
information 2026; neither the European Commission nor ECMWF is responsible for any use made of it.

### Known gaps

**Errors that can flatter a number.** These are the 153 issues that [the flattering-side
sort](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/flattering-side-sort.md)
and [its update](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/flattering-side-sort-since.md)
found can, or may, make a number look safer than it is on some flight: a margin or a speed off the
rail too high, an apogee, a top speed or a drift too low, or an interval narrower than it claims. 54
err on that side, 41 err either way by the flight, and for 58 the sign isn't known. The first sort
covered the issues open on December 8, 2026. The update covered the 149 opened from then to
December 20. Each prints
a warning naming it where a flight, a log, a fit or a comparison meets its condition. Near a limit,
leave room on the side the error leans: a margin to spare above the minimum, an apogee estimate
below the waiver's ceiling with room above it, a recovery area wider than the drift printed. Some
of them have closed since the sort without removing their error, and their warnings still print, among them
[#585](https://github.com/nrdptel/fusionspace-eridanus/issues/585), which sized the bias a smooth
finish leaves, and [#1788](https://github.com/nrdptel/fusionspace-eridanus/issues/1788) and
[#1790](https://github.com/nrdptel/fusionspace-eridanus/issues/1790), two issues about the day's-air
correction.

**Fixed since 0.2.0,** but in no 0.2 release after it: on the project's main branch, and in the next minor release. The
tables below keep them, since those releases have them:

- **Faster than sound, one odd shape no longer switches the whole body to a cruder theory**
  ([#87](https://github.com/nrdptel/fusionspace-eridanus/issues/87),
  [#120](https://github.com/nrdptel/fusionspace-eridanus/issues/120),
  [#121](https://github.com/nrdptel/fusionspace-eridanus/issues/121),
  [#2127](https://github.com/nrdptel/fusionspace-eridanus/issues/2127)). Past Mach 1.2, 0.2.0 to 0.2.3 move the whole
  body to another theory if it has a step in radius, a long lip, a steep nose tip or a flare that isn't quite a cone.
  With full-size fins that puts the center of pressure too far aft, so the margin reads high. With small fins or none it can go the other way. Now each shape changes its own share
  alone. In the library, `AeroModel::supersonic_readings` and `hpr_aero::SupersonicReading` replace
  `AeroModel::supersonic_fallback` and `SupersonicFallback`, and `stability_issue_warnings` takes a slice of them. #87, #120 and #121 stay open for what is left: no wind-tunnel test of some of these shapes was found, so their
  share is an estimate, and the flight still warns.
- **The flat base's drag is held to measured bases,** coasting
  ([#913](https://github.com/nrdptel/fusionspace-eridanus/issues/913)) and while a motor burns
  ([#633](https://github.com/nrdptel/fusionspace-eridanus/issues/633)). While a motor burns, 0.2.0 to 0.2.3 take the
  area of its case off the base. So a rocket whose motor nearly fills its airframe keeps almost no base drag under
  power, and its apogee reads high. Coasting, they read the base's drag low below Mach 0.5 and high past it, against
  a full-scale flat base. The guides' Level 1 rocket now peaks at 1,043 m (3,423 ft) where it peaked at 1,065 m
  (3,494 ft). Coasting, it is still up to 0.054 high on the base's area from Mach 0.6 to 0.95 (apogee low). It is low
  past Mach 1.5, and up to 0.023 low near Mach 1.25 on one body (apogee high). Under power it is up to 0.08 either way from Mach 0.6 to 0.9, and from 0.13 low to 0.12
  high faster, against jets near the outside air's pressure. Slower than Mach 0.6, where every burn starts, no
  flat base with a jet has been checked, and no hobby rocket's base has been measured at all.
- **The library loses the base rule it no longer needs:** `with_full_base_drag_under_power`, `with_pod_motors`,
  `MOTOR_POD_SETS`, `IssueDetail::MotorBurned` and the two motor areas of `DragConditions`, whose `thrusting` now
  takes the Reynolds number alone. `KnownIssue::BaseDragRule` is now `PoweredBaseDrag`.
- **Drag faster than sound, and at a step in radius, follows measured data and published methods**
  ([#222](https://github.com/nrdptel/fusionspace-eridanus/issues/222),
  [#616](https://github.com/nrdptel/fusionspace-eridanus/issues/616),
  [#706](https://github.com/nrdptel/fusionspace-eridanus/issues/706),
  [#864](https://github.com/nrdptel/fusionspace-eridanus/issues/864)). 0.2.0 to 0.2.3 read an ogive nose up to 37% high
  against measured ones faster than sound, charge an airfoil fin's whole thickness as a blunt edge, and give a step
  within the boundary layer the drag of a flat face in clear air. So the apogee reads low. What is left errs both ways:
  past Mach 1.2 noses read from 26% low to 12% high against the measured set.
  The ring around a motor tube that sticks out of a flat tail keeps the tail's base drag while the tube is short. As the
  tube lengthens, the drag falls smoothly to that of an ordinary step. Behind a flat tail the rule leans toward more drag from Mach 0.4 to 0.9 and may give too little drag near Mach 1; behind a boattail it can lean toward less drag.
  No measurement on a hobby rocket checks it. This is for a body tube at the tail: an inner tube that sticks out adds no drag ([#2298](https://github.com/nrdptel/fusionspace-eridanus/issues/2298)).
- **A fin's force at a large angle of attack follows a published curve through its stall**
  ([#1538](https://github.com/nrdptel/fusionspace-eridanus/issues/1538), in part). It is the U.S. Air Force DATCOM's,
  held to seven wind-tunnel models. 0.2.0 to 0.2.3 let the force grow with the sine of the angle, with no stall. On
  thirteen example designs in a 20 mph (8.94 m/s) crosswind the change moves the landing point by up to 8.2% of the
  apogee, and the apogee by up to 1.2%, lower on ten of them. The margin at zero angle is as it was. No real flight
  has checked the force just off the rail, so #1538 stays open and the flight still warns. A badly unstable rocket can now
  settle into a climb where it turned over before, and its apogee can read too high: it is no prediction, as the warning says.
  A rocket with no parachute open can now glide down tail first, so its landing speed, or the speed at a main that opens late,
  can read far too slow: 16.4 m/s (54 ft/s) on the level 1 guide rocket, where the small-angle rule gave 70.8 m/s (232 ft/s). The warnings say so.
- **New, and not a fix: a fitted wind toward the east prints a caveat, as the fitted drag does.** Its 90% interval now
  fails a test on synthetic flights, so the real wind can be further toward the west than it says
  ([#2297](https://github.com/nrdptel/fusionspace-eridanus/issues/2297)). In the library, `KNOWN_GAPS`
  lists two gaps, and it and `known_gap_of` give `KnownGap` values where they gave tuples.
- **New, and not a fix: a flight and `hpr mc` can take a rocket built a little off:** a crooked motor, a center of
  gravity off the axis, or crooked fins ([#1927](https://github.com/nrdptel/fusionspace-eridanus/issues/1927)). Each is
  zero unless you give it. What each moves is held to RocketPy on thirteen of its example rockets, and no logged
  flight has checked it. `hpr sim` and Python's `Flight` don't take them for a single flight; the Rust library does.
- **A two-stage rocket's margin is given from its low end**
  ([#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730)). A fin set flying behind another lifts less than
  it does alone. 0.2.0 to 0.2.3 count it whole, so such a margin reads high. It now comes as a range, low end first:
  the low end keeps the rear set at a low share of its lift, set from two wind-tunnel tests and theory. It is in
  `hpr sim`, its JSON, `hpr mc`, Python and the request report. The flight itself has not changed.
  - `static_margin_cal`, which returns one number, returns the low end for such a rocket.
  - Each margin in `hpr sim`'s JSON gains a `low_end`, `null` on every other rocket, and `hpr mc`'s JSON gains each
    margin's low end beside it.
  - `hpr mc --export` and Python's `run[...]` gain the columns `min_static_margin_low_end_cal`,
    `min_flight_margin_low_end_cal` and `margin_low_end`, so a script that reads the export by column number shifts.
  - In the library, `FlightSummary`'s least margins are `LeastMargin` values where they were `Peak`, and
    `FIN_SETS_TOUCH_M` moves from `hpr_sim::issues` to `hpr_aero::fins_in_line`.
- **The rail's travel is measured from the lowest part.** A motor mount past the tube, an aft shoulder with
  nothing behind it or a fin's tab is what the rocket stands on. 0.2.0 warned of one and still measured from the tube or
  the nozzle, so the speed off the rail read high
  ([#1494](https://github.com/nrdptel/fusionspace-eridanus/issues/1494)).
- **A command on a bad network ends in a stated time, and keeps what it has.** 0.2.0 put no
  limit on a command's requests together, and a server that trickled its encrypted handshake could hold one request far
  past its minute ([#2239](https://github.com/nrdptel/fusionspace-eridanus/issues/2239)). It also threw an answer away when the disk was full. A saved answer that was
  cut short or damaged could be read as whole. `hpr compare` and `hpr fit` flew a motor from an old copy and
  didn't say so. A path typed as a motor's name was sent to ThrustCurve.org. Now a command waits two minutes
  at most on one service (`hpr motors update` 11), and uses an answer it couldn't save. It checks the
  bytes of each answer it saves, says when a copy is old, and refuses a name that isn't written as a motor's is
  ([At a launch site](https://hpr.fusionspace.co/online-data.html#at-a-launch-site)).
- **The readings are held to the log without its first three samples,** as one or two of them can be bad. In 0.2.0 one or two bad ones at the
  height the climb is about to pass can read the apogee low, past its bound
  ([#1103](https://github.com/nrdptel/fusionspace-eridanus/issues/1103)).
- **The pad's error takes in the noise at both ends of a short pad.** In 0.2.0 a short pad that drifts by up to 2 m (6.6 ft) either
  way can read liftoff outside its bound ([#773](https://github.com/nrdptel/fusionspace-eridanus/issues/773)).
- **A log that starts high in the coast no longer takes that for the pad.** In 0.2.0 a log that
  starts within seconds of the top can read a far too low apogee, and one that starts
  earlier in the coast a top speed too low, past its bound.
- **Liftoff's bound reaches a pad that drifted slowly.** In 0.2.0 a pad of several minutes can read liftoff early,
  past its bound. Now it holds for a drift of up to 0.015 m/s (0.05 ft/s). A faster one can still read liftoff minutes early
  ([#2248](https://github.com/nrdptel/fusionspace-eridanus/issues/2248)).
- **More readings are withheld, and more bounds are wider.** So `hpr compare` now refuses more logs, such as one
  that starts at launch. The library loses `ReadingsIssue::PadNoise`, `ReadingsIssue::FirstSamples` and
  `Readings::pad_noise_half_budgeted`, whose warnings no longer print.
- **A swing after an Eggtimer's charge is withheld or goes into the apogee's bounds,** where the log slows within about a second of its top (held on invented flights of 100 m (328 ft) and up). An Eggtimer writes 20 samples a second up and 2 a second down. In 0.2.0 a swing of a second or
  two after its charge can be read as the apogee, past both bounds. How far a top lies above where the coast before it could end, and how far from it in time, now goes in the
  apogee's bounds. A top past the height's bound, or more than 4 s from the coast's end, is withheld as `disturbed_top`.
  Where a log slows earlier than that, a swing can still pass ([#2276](https://github.com/nrdptel/fusionspace-eridanus/issues/2276)).
- **An Eggtimer's top speed is read whenever its climb was sampled fast enough.** In 0.2.0 a long descent at 2 samples a second withholds it as `sampled_too_slowly`.
- **A fit reads a drift track only from a fix before liftoff.** In 0.2.0 a log with none is measured from its first fix in the climb, and the drift missed goes into
  the fitted wind.
- **A fit no longer reads the pressure of a charge fired at the top for a height,** on heights read as a barometer's. In 0.2.0 the last quarter second a fit reads can fall after the charge has fired, and
  then its height reads up to hundreds of meters low. It pulls the fitted drag, or makes `hpr fit` refuse the log. Of the last second's heights, the fit now leaves out the first
  that drops more than 2 m (6.6 ft) under the one before it, and any after it. A charge fired more than a second before
  the apogee read isn't looked for. The fit's intervals are fitted and checked again.
- **The simulated loggers the readings are checked on now write files like real ones.** In 0.2.0 two of them write ten
  times the samples a real one does ([#1299](https://github.com/nrdptel/fusionspace-eridanus/issues/1299)), every one starts its file
  2 to 10 s before liftoff, where most real files start within half a second of it
  ([#876](https://github.com/nrdptel/fusionspace-eridanus/issues/876)), and none carries a charge's gas at the size public logs show
  ([#761](https://github.com/nrdptel/fusionspace-eridanus/issues/761)). The 90% intervals of a log's readings are fitted again on the new
  files, so they move a little. The bounds don't. The barometer's gain in those bounds stays at 0.25%, now stated as a margin
  ([#1301](https://github.com/nrdptel/fusionspace-eridanus/issues/1301)). The four issues' warnings are gone. The library loses
  `ReadingsIssue::{ChargeTransient, ShorterPad, SyntheticRates, GainBand}`, `SmootherIssue::{ShorterPad, SyntheticRates}`, `FitIssue::SyntheticRates`,
  `SYNTHETIC_PAD_S` and `LogFormat::may_be_eggtimer`.
- **Eight warnings give their size and side again, from the source.** Most now quote a larger error or a second side.
  0.2.0 says a center of gravity a little off the axis makes the drift at apogee read 14 to 76 m (46 to 249 ft) too near
  nominal. That is a typical build, on two invented rockets; with every tolerance at its limit it is 56 to 262 m (184 to
  860 ft) ([#2134](https://github.com/nrdptel/fusionspace-eridanus/issues/2134)). The warning about fins near the center of
  pressure ([#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020)) now prints on more designs. Ten warnings had
  no row of their own on the pages that size them, and have one.
- **`hpr mc` rounds the opening shock and the opening airspeed up,** as `hpr sim` does the airspeed. 0.2.0 rounds them to
  the nearest figure ([#2041](https://github.com/nrdptel/fusionspace-eridanus/issues/2041)). It also says when the
  landing ellipses leave out flights that never landed.
- **A motor file whose burnout mass is light is warned of where the record has no loaded mass.** In 0.2.0 such a file's burnout
  mass goes unchecked.
- **`hpr convert` warns where it can tell that a design's motor was changed** but its curve's digest or nozzle exit was not. In
  0.2.0 it says nothing, and a program that finds curves by their digest would fly the old motor. It can't tell when thrust
  points were edited in place, or when no table lists the digest.
- **An `RMC` position a GPS receiver estimated is not a fix.** In 0.2.0 one whose status says valid goes into the track though its
  mode says dead reckoned, or no fix.
- **Several drag and shape warnings quote sizes that tests hold to their sources.** 0.2.0 says base drag reads up to 0.084 too high as a
  coefficient on the base area; a finned body flown free makes it 0.101 ([#1812](https://github.com/nrdptel/fusionspace-eridanus/issues/1812)).
  The nose warning adds an ogive's sizes at Mach 1 and 1.1 ([#1828](https://github.com/nrdptel/fusionspace-eridanus/issues/1828)).
- **The warning about supersonic drag beside OpenRocket's says whose the gap is.** 0.2.0 calls it unresolved. On a 3:1 tangent ogive
  most of it is HPR Sim reading high at Mach 1 and 1.1, and an OpenRocket 24.12 defect from Mach 1.3 ([#222](https://github.com/nrdptel/fusionspace-eridanus/issues/222)).
- **The warning about a flare names that flare,** in the JSON too, also with a boattail or another flare behind it. Its size
  is at zero angle of attack, where the flight margin is taken: on a test rocket the center of pressure sits 0.06 calibers
  forward to 0.05 aft of a true cone's, so which way the margin errs isn't known ([#2127](https://github.com/nrdptel/fusionspace-eridanus/issues/2127)).
- **A motor's ejection delay starts where NFPA 1125 starts it,** where the thrust falls to 5% of its peak.
  0.2.0 starts it at the thrust curve's last point, a median 0.07 s later over 924 motors, and 3.65 s later on AeroTech's
  L400W. So charges fire that much sooner, and the optimum delay reads that much longer. In 0.2.0, a charge that fires
  before apogee shows an opening speed that is too low
  ([#1813](https://github.com/nrdptel/fusionspace-eridanus/issues/1813)).
- **`hpr sim`'s delay line says what its band is:** the tolerance NFPA 1125 sets for certification
  firings, which some flown delays leave, most of those early ([#1830](https://github.com/nrdptel/fusionspace-eridanus/issues/1830)).
- **In the library, a canopy on Knacke's fill constant fills over a distance.** One that opens near
  rest, as at apogee, could take many seconds in 0.2.0. A 1.5 m (4.9 ft) canopy on an 8.3 kg (18.3 lb)
  rocket moving level at 1 m/s (3.3 ft/s) took 12 s and 216 m (709 ft); it now takes 1.6 s and 12 m (39 ft) ([#1811](https://github.com/nrdptel/fusionspace-eridanus/issues/1811)).
- **The warning about a part wedged in a nose cone** now names #367, the open issue. Its words on the stability
  margin are 0.2.0's ([#1870](https://github.com/nrdptel/fusionspace-eridanus/issues/1870)).
- **The pages say what the program does.** Stale and wrong sentences across them are corrected. The warning
  on an unstable sustainer ([#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670)) no longer suggests a rail
  keeps one upright. It turns over from `hpr sim`'s default site too, and it can do so late there, with
  an apogee above a slightly tipped launch's. Two pages asked for release 0.1 of the library, and the first example in `hpr motors fetch`'s help was refused.
- **Burnout's bound runs on to where the thrust may have ended.** A motor's thrust can hold nearly level as it tails off, an air brake can open after it, and lost
  samples can hide its end. Off an accelerometer, 0.2.0 to 0.2.3 can then read burnout early or late by more than the bound they print: by up to 1 s against
  0.41 s on invented traces, and by 0.33 s against 0.06 s on one synthetic flight. So the burn read short or long. The bound is now wider on such a
  log. Its 90% interval is wider there too. If the bound reaches the top, or the samples stop in a fast coast, burnout comes from the top speed,
  or isn't given where that is withheld. It still
  misses a thrust that dies away very slowly, or that goes on weakly until the rocket has lost half its speed. No issue named this one, so the tables don't.
- **A motor still burning in the last second before the top no longer makes the top acceleration read 1 g low**
  ([#1131](https://github.com/nrdptel/fusionspace-eridanus/issues/1131)). On a log that doesn't say whether gravity is in its readings, 0.2.0 to 0.2.3 can take that push for a
  coast. The top is now withheld, and the reason says why.
- **The bound on when a main opened now holds on a coarse log**
  ([#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779), in part). An opening is read late, and 0.2.0 to
  0.2.3 can bound how late too tightly where a log has a few samples a second: by 1.0 s on a test descent whose opening
  they read 1.3 s late. No reading moves, only the bound. #779 stays open for the time a canopy takes to fill.
- **The warning that a log's barometer may be off by its gain starts lower,** at 4,600 m (15,092 ft) above the pad, not 4,800 m
  (15,748 ft): the highest synthetic flight that tests the analyzer now reaches 4,620 m (15,157 ft), not 4,810 m
  (15,781 ft)
  ([#1752](https://github.com/nrdptel/fusionspace-eridanus/issues/1752)).

Closed without removing the error, so their warnings still print: #1812, #1828 and #2127 above,
[#1826](https://github.com/nrdptel/fusionspace-eridanus/issues/1826) and [#1827](https://github.com/nrdptel/fusionspace-eridanus/issues/1827), whose drag still reads high, and [#1264](https://github.com/nrdptel/fusionspace-eridanus/issues/1264): a large streamer is flown past
the range of its drag fit, and a motor whose nozzle exit or test-stand pressure isn't given flies its curve as measured, whatever the air.
[#741](https://github.com/nrdptel/fusionspace-eridanus/issues/741): one parachute drag coefficient still flies at every speed. The recovery
page now gives which way that errs for a flat circular canopy on Knacke's middle figure: the drift reads short on long lines, the
landing energy low on short ones.

**The 54 that err on the flattering side:**

| issue | the number it bears on | which way it errs |
|---|---|---|
| [#18](https://github.com/nrdptel/fusionspace-eridanus/issues/18) | skin friction drag, apogee, top speed | drag reads high, apogee low |
| [#67](https://github.com/nrdptel/fusionspace-eridanus/issues/67) | nose pressure drag, apogee, top speed | drag reads high Mach 0.7 to 1.5 (#1828) |
| [#70](https://github.com/nrdptel/fusionspace-eridanus/issues/70) | fin drag, apogee, top speed | drag reads high past Mach 1, drawn as an airfoil, square or rounded (#1826) |
| [#72](https://github.com/nrdptel/fusionspace-eridanus/issues/72) | boattail wave drag, apogee, top speed | drag reads high from Mach 0.8 (#1827) and past Mach 1 |
| [#172](https://github.com/nrdptel/fusionspace-eridanus/issues/172) | stability margin | margin reads high |
| [#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179) | booster drift and apogee | booster apogee low, landing too close |
| [#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325) | stability margin | margin reads high |
| [#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326) | fin center of pressure, stability margin | margin reads high |
| [#354](https://github.com/nrdptel/fusionspace-eridanus/issues/354) | separated part drift and landing | drift short (descent fast) |
| [#367](https://github.com/nrdptel/fusionspace-eridanus/issues/367) | center of gravity, stability margin | margin reads high |
| [#585](https://github.com/nrdptel/fusionspace-eridanus/issues/585) | apogee (skin friction at default finish) | drag reads high, apogee low for smooth finishes |
| [#595](https://github.com/nrdptel/fusionspace-eridanus/issues/595) | apogee (ERA5 weather flights) | apogee reads low (dry air too dense) |
| [#635](https://github.com/nrdptel/fusionspace-eridanus/issues/635) | apogee, top speed (transonic drag) | drag reads high, apogee low |
| [#706](https://github.com/nrdptel/fusionspace-eridanus/issues/706) | apogee and top speed (supersonic nose drag) | drag reads high, apogee low |
| [#709](https://github.com/nrdptel/fusionspace-eridanus/issues/709) | apogee for flights past Mach 0.8 | transonic drag reads high, apogee low |
| [#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730) | stability margin | margin reads high with in-line fin sets |
| [#756](https://github.com/nrdptel/fusionspace-eridanus/issues/756) | drogue descent time and drift | drift and descent time read short (rate reads high) |
| [#773](https://github.com/nrdptel/fusionspace-eridanus/issues/773) | log liftoff reading's bound | bound too narrow with correlated pad noise |
| [#774](https://github.com/nrdptel/fusionspace-eridanus/issues/774) | log top speed and apogee-time bound | top speed fit reads low; bound narrow |
| [#779](https://github.com/nrdptel/fusionspace-eridanus/issues/779) | main opening time bound | bound too narrow |
| [#787](https://github.com/nrdptel/fusionspace-eridanus/issues/787) | accelerometer burnout bound | bound too narrow for correlated noise |
| [#864](https://github.com/nrdptel/fusionspace-eridanus/issues/864) | drag and apogee | drag high, apogee low |
| [#872](https://github.com/nrdptel/fusionspace-eridanus/issues/872) | top-speed reading's bound | bound too narrow |
| [#876](https://github.com/nrdptel/fusionspace-eridanus/issues/876) | log readings' intervals | bounds too narrow on real files |
| [#1019](https://github.com/nrdptel/fusionspace-eridanus/issues/1019) | max Mach | max Mach reads low |
| [#1041](https://github.com/nrdptel/fusionspace-eridanus/issues/1041) | smoother apogee interval | interval too narrow on hot days |
| [#1056](https://github.com/nrdptel/fusionspace-eridanus/issues/1056) | apogee time interval | interval covers less than 90% |
| [#1062](https://github.com/nrdptel/fusionspace-eridanus/issues/1062) | log liftoff, landing and flight-time intervals | interval covers less than 90% for some loggers |
| [#1221](https://github.com/nrdptel/fusionspace-eridanus/issues/1221) | fit impulse and drag intervals | impulse reads high; intervals under 90% |
| [#1262](https://github.com/nrdptel/fusionspace-eridanus/issues/1262) | `hpr compare` residuals | comparison looks closer than the data support |
| [#1344](https://github.com/nrdptel/fusionspace-eridanus/issues/1344) | real-flight climb RMS on the accuracy page | comparison looks closer than it is |
| [#1494](https://github.com/nrdptel/fusionspace-eridanus/issues/1494) | speed off the rail | rail-exit speed reads high |
| [#1651](https://github.com/nrdptel/fusionspace-eridanus/issues/1651) | fitted wind (log with a track), drift | wind reads 0.05 to 0.43 m/s slow; 90% interval misses past 12 m/s |
| [#1752](https://github.com/nrdptel/fusionspace-eridanus/issues/1752) | smoother and fit intervals on high flights | barometer gain prior too narrow higher up |
| [#1760](https://github.com/nrdptel/fusionspace-eridanus/issues/1760) | log speed at apogee (smoother), deployment speed | speed at apogee reads low on average |
| [#1777](https://github.com/nrdptel/fusionspace-eridanus/issues/1777) | stability margin | margin reads high |
| [#1790](https://github.com/nrdptel/fusionspace-eridanus/issues/1790) | corrected top speed interval on a humid field | top speed reads low; truth above interval more than 1 in 20 |
| [#1805](https://github.com/nrdptel/fusionspace-eridanus/issues/1805) | corrected apogee and descent rate (`hpr analyze --temperature`) | corrected heights read low on a humid field; a cold day missed |
| [#1807](https://github.com/nrdptel/fusionspace-eridanus/issues/1807) | flutter speed and figure 3 ratio | flutter speed reads high |
| [#1812](https://github.com/nrdptel/fusionspace-eridanus/issues/1812) | base drag, apogee, top speed (Mach 0.6 to 0.8) | drag reads high from about Mach 0.6 |
| [#1814](https://github.com/nrdptel/fusionspace-eridanus/issues/1814) | Clopper-Pearson bounds on how often the apogee ranges hold the 60 logged flights | coverage intervals too narrow |
| [#1815](https://github.com/nrdptel/fusionspace-eridanus/issues/1815) | burn-time scatter: `hpr mc` and validation apogee ranges, rail-exit speed, peak acceleration | burn-time spread too narrow |
| [#1826](https://github.com/nrdptel/fusionspace-eridanus/issues/1826) | fin leading-edge drag past Mach 1, apogee, top speed, drift | drag reads high past Mach 1 |
| [#1827](https://github.com/nrdptel/fusionspace-eridanus/issues/1827) | steep boattail transonic drag, apogee (Mach 0.8 to 1.0) | drag reads high, apogee low; #72's warning names it from Mach 0.8 |
| [#1828](https://github.com/nrdptel/fusionspace-eridanus/issues/1828) | nose pressure drag below Mach 0.8, apogee, top speed; warning text | drag reads high below Mach 0.8; #67's warning names it from Mach 0.7 |
| [#1829](https://github.com/nrdptel/fusionspace-eridanus/issues/1829) | top acceleration's bound (a load, `hpr analyze`) | bound too narrow for a part that reads low |
| [#1830](https://github.com/nrdptel/fusionspace-eridanus/issues/1830) | `hpr sim`'s delay band and the deployment speed at its short end | band holds less than it claims, mostly early |
| [#1888](https://github.com/nrdptel/fusionspace-eridanus/issues/1888) | corrected apogee and descent rate intervals (`hpr analyze --temperature`) | corrected height reads low; truth above the interval more than 1 in 20 |
| [#1977](https://github.com/nrdptel/fusionspace-eridanus/issues/1977) | corrected top speed's interval on a humid field (`hpr analyze --temperature`) | truth above the interval more than 1 in 20 |
| [#2124](https://github.com/nrdptel/fusionspace-eridanus/issues/2124) | highest height after a late ignition on a flight begun in the air | a late climb left out: the top reads low |
| [#2127](https://github.com/nrdptel/fusionspace-eridanus/issues/2127) | supersonic center of pressure, stability margin | CP aft, margin reads high |
| [#2133](https://github.com/nrdptel/fusionspace-eridanus/issues/2133) | descent rate with a drogue beside an open main | descent rate reads low |
| [#2135](https://github.com/nrdptel/fusionspace-eridanus/issues/2135) | a tilted rail's tip-off turn, drift and landing area | turn reads low, landing nearer the pad |
| [#2139](https://github.com/nrdptel/fusionspace-eridanus/issues/2139) | supersonic center of pressure of cone-cylinders, stability margin | CP aft, margin reads high |

**The 41 that err either way,** by the flight or by the case. Each warns as if it flattered:

| issue | the number it bears on | which way it errs |
|---|---|---|
| [#68](https://github.com/nrdptel/fusionspace-eridanus/issues/68) | base drag, apogee, top speed | drag high Mach 0.6 to 1.2 (#1812); low below 0.5 and above 1.5 |
| [#69](https://github.com/nrdptel/fusionspace-eridanus/issues/69) | fin interference drag, apogee | drag low near Mach 1 and above; high below Mach 0.8 |
| [#73](https://github.com/nrdptel/fusionspace-eridanus/issues/73) | subsonic boattail drag, apogee | high on steep boattails; low on long ones |
| [#87](https://github.com/nrdptel/fusionspace-eridanus/issues/87) | normal force, center of pressure, stability margin | margin high on finned rockets past Mach 1.2 |
| [#120](https://github.com/nrdptel/fusionspace-eridanus/issues/120) | normal force, center of pressure, stability margin | margin high with full-size fins; low with small or none |
| [#121](https://github.com/nrdptel/fusionspace-eridanus/issues/121) | normal force, center of pressure, stability margin | margin high with full-size fins from Mach 2 |
| [#222](https://github.com/nrdptel/fusionspace-eridanus/issues/222) | supersonic pressure and base drag, apogee | nose drag high from Mach 1 to 1.5, close by Mach 2; powered base drag low |
| [#484](https://github.com/nrdptel/fusionspace-eridanus/issues/484) | fin skin friction drag, apogee | drag reads low: apogee high (safe); deployment speed low when a fixed delay fires soon after apogee (flattering) |
| [#614](https://github.com/nrdptel/fusionspace-eridanus/issues/614) | apogee (subsonic fin-edge drag) | LE terms read high (apogee low); square TE reads low |
| [#616](https://github.com/nrdptel/fusionspace-eridanus/issues/616) | apogee, top speed (nose wave drag) | drag high on slender noses near Mach 2 and at 1.4-1.5; low at Mach 3 |
| [#622](https://github.com/nrdptel/fusionspace-eridanus/issues/622) | apogee, top speed (supersonic fin trailing edge) | drag reads low: apogee high (safe); deployment speed low when a fixed delay fires soon after apogee (flattering) |
| [#633](https://github.com/nrdptel/fusionspace-eridanus/issues/633) | apogee, top speed (power-on base drag) | drag reads low: apogee high (safe); deployment speed low when a fixed delay fires soon after apogee (flattering) |
| [#675](https://github.com/nrdptel/fusionspace-eridanus/issues/675) | flutter speed and flutter margin | reads high on coupled laminates and wood wings near Mach 1 |
| [#725](https://github.com/nrdptel/fusionspace-eridanus/issues/725) | analyzer intervals judged on synthetic logs | ejection pulses too shallow (flattering); pad noise louder (safe) |
| [#741](https://github.com/nrdptel/fusionspace-eridanus/issues/741) | descent time, drift, landing energy | drift short on long lines; descent rate low on short lines |
| [#782](https://github.com/nrdptel/fusionspace-eridanus/issues/782) | apogee (surface roughness) | printed parts: apogee high (safe); bare paper tubes: friction high, apogee low (flattering) |
| [#789](https://github.com/nrdptel/fusionspace-eridanus/issues/789) | log top acceleration and burnout | short second burn missed: top reads low |
| [#805](https://github.com/nrdptel/fusionspace-eridanus/issues/805) | log main descent rate and its bound | rate reads high; bound misses the true rate |
| [#858](https://github.com/nrdptel/fusionspace-eridanus/issues/858) | drag and apogee | leading-edge drag high (apogee low); trailing-edge low |
| [#870](https://github.com/nrdptel/fusionspace-eridanus/issues/870) | apogee | drag reads low: apogee high (safe); deployment speed low when a fixed delay fires soon after apogee (flattering) |
| [#913](https://github.com/nrdptel/fusionspace-eridanus/issues/913) | apogee (base drag) | drag high Mach 0.71 to 0.82, low below 0.5 |
| [#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020) | stability margin (fin-body carryover) | margin low on most rockets; high where the center of pressure lies aft of a fin set's carryover, as on the Base drag hack, whose tail widens behind its fins |
| [#1038](https://github.com/nrdptel/fusionspace-eridanus/issues/1038) | opening load | Instant reads low on 500 Hz Blue Raven logs |
| [#1070](https://github.com/nrdptel/fusionspace-eridanus/issues/1070) | log top acceleration interval | reads low (truth above) on AltOS logs; over-covers on 500 Hz IMU |
| [#1103](https://github.com/nrdptel/fusionspace-eridanus/issues/1103) | log apogee reading | high first samples read apogee low at slow rates; low ones read high |
| [#1108](https://github.com/nrdptel/fusionspace-eridanus/issues/1108) | fit drag-scale interval | too narrow when heights fit worse than 1 m; too wide when within 1 m |
| [#1165](https://github.com/nrdptel/fusionspace-eridanus/issues/1165) | streamer descent rate and drift | pleated: descent high, drift short; rolled: descent low |
| [#1263](https://github.com/nrdptel/fusionspace-eridanus/issues/1263) | apogee and drift under --weather | cooler or windier air reads the apogee low, calmer air the drift short; warmer air is safe |
| [#1264](https://github.com/nrdptel/fusionspace-eridanus/issues/1264) | streamer descent rate; apogee at high sites | descent low on large streamers by paper trend; apogee low at altitude |
| [#1513](https://github.com/nrdptel/fusionspace-eridanus/issues/1513) | drag and apogee, Basic Finner | drag high at Mach 1.08; low at Mach 1.83-3.15 |
| [#1514](https://github.com/nrdptel/fusionspace-eridanus/issues/1514) | drag and apogee, square fin trailing edges | drag reads low: apogee high (safe); deployment speed low when a fixed delay fires soon after apogee (flattering) |
| [#1774](https://github.com/nrdptel/fusionspace-eridanus/issues/1774) | boost cut, so a log's prediction from the cut | cut early on 13 logs of a sweep, late on 27; the predicted apogee either way |
| [#1788](https://github.com/nrdptel/fusionspace-eridanus/issues/1788) | corrected apogee and its interval (day's air) | flattering where the pad temperature comes from a distant station; reads high if a logger takes the pad as sea level |
| [#1811](https://github.com/nrdptel/fusionspace-eridanus/issues/1811) | descent drift and time, fill speed, opening load (library Inflation::knacke callers) | drift short; descent and fill speed high |
| [#1813](https://github.com/nrdptel/fusionspace-eridanus/issues/1813) | a motor delay's firing time and deployment speed, and the optimum delay | charge fires late in the simulation: speed low where it fires near or before apogee, high well after; optimum delay short |
| [#1870](https://github.com/nrdptel/fusionspace-eridanus/issues/1870) | center of gravity, stability margin (part wedged in a nose or transition) | margin high where room widens aft, low where it narrows |
| [#1984](https://github.com/nrdptel/fusionspace-eridanus/issues/1984) | fin-body junction drag and step drag where the warnings miss | junction drag low on fins thicker than about 7% of chord; a step's drag high where unwarned |
| [#2059](https://github.com/nrdptel/fusionspace-eridanus/issues/2059) | apogee predicted from the boost cut | 12% low to 14% high |
| [#2114](https://github.com/nrdptel/fusionspace-eridanus/issues/2114) | rail-exit speed | a guideless design's rail-exit speed reads high, and #1201's warning names this issue; a guide with no copies reads it low, the safe side |
| [#2134](https://github.com/nrdptel/fusionspace-eridanus/issues/2134) | drift and landing spread (`hpr mc`), apogee | drift too near nominal; apogee high |
| [#2136](https://github.com/nrdptel/fusionspace-eridanus/issues/2136) | pitch damping near Mach 1 (Basic Finner) | high against DREV, low against DRDC |

**The 58 whose sign isn't known,** since no reference sizes it yet. Each warns as if it flattered:

| issue | the number it bears on | which way it errs |
|---|---|---|
| [#8](https://github.com/nrdptel/fusionspace-eridanus/issues/8) | wind profile, drift and apogee | sign turns with the case |
| [#64](https://github.com/nrdptel/fusionspace-eridanus/issues/64) | fin normal force, stability margin | sign against a reference not measured |
| [#106](https://github.com/nrdptel/fusionspace-eridanus/issues/106) | pitch and yaw damping, flight path | sign turns with the case |
| [#213](https://github.com/nrdptel/fusionspace-eridanus/issues/213) | trim and roll, flight path | sign turns with the case |
| [#219](https://github.com/nrdptel/fusionspace-eridanus/issues/219) | drift and apogee | sign turns with the CG offset |
| [#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228) | tube-fin drag and center of pressure | drag low; CP sign not measured |
| [#234](https://github.com/nrdptel/fusionspace-eridanus/issues/234) | tube fins: margin | theory says margin low; unmeasured |
| [#618](https://github.com/nrdptel/fusionspace-eridanus/issues/618) | stability margin through Mach 1 | CP sign not given |
| [#619](https://github.com/nrdptel/fusionspace-eridanus/issues/619) | stability margin through Mach 1 | CP forward at 1.08 and 1.29; band unmeasured |
| [#666](https://github.com/nrdptel/fusionspace-eridanus/issues/666) | dropped booster's descent and drift | sign not measured |
| [#667](https://github.com/nrdptel/fusionspace-eridanus/issues/667) | apogee, top speed (power-on base drag) | sign unsettled |
| [#668](https://github.com/nrdptel/fusionspace-eridanus/issues/668) | flight path, drift (CG off axis) | sign not measured |
| [#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670) | apogee of an unstable sustainer; flight off a rod or rail | sign not measured |
| [#672](https://github.com/nrdptel/fusionspace-eridanus/issues/672) | normal force and center of pressure from a RASAero II export | sign not measured |
| [#673](https://github.com/nrdptel/fusionspace-eridanus/issues/673) | ejected parts' deployment paths | sign not measured |
| [#674](https://github.com/nrdptel/fusionspace-eridanus/issues/674) | real-flight apogee error on the accuracy page | sign turns with the day and the flight: a log that is a height raises HPR Sim's compared heights on a day warmer than standard, so a high error grows and a low one shrinks; whether any log is a height is not known |
| [#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676) | apogee | sign not measured |
| [#678](https://github.com/nrdptel/fusionspace-eridanus/issues/678) | supersonic drag, apogee | sign against measurement not known |
| [#679](https://github.com/nrdptel/fusionspace-eridanus/issues/679) | tube fins' normal force and center of pressure, so stability margin | sign not measured |
| [#680](https://github.com/nrdptel/fusionspace-eridanus/issues/680) | flared body's supersonic normal force, so stability margin | sign not measured |
| [#681](https://github.com/nrdptel/fusionspace-eridanus/issues/681) | boattail and blunt-tip supersonic normal force and CP, so stability margin | sign not measured |
| [#701](https://github.com/nrdptel/fusionspace-eridanus/issues/701) | log apogee reading | columns read high on public logs; pad-step sign not given |
| [#710](https://github.com/nrdptel/fusionspace-eridanus/issues/710) | normal-force slope and center of pressure, so flight margin | sign not measured |
| [#717](https://github.com/nrdptel/fusionspace-eridanus/issues/717) | fit and apogee from a GNSS height track | sign not measured |
| [#761](https://github.com/nrdptel/fusionspace-eridanus/issues/761) | log apogee reading and its bound | sign not measured |
| [#767](https://github.com/nrdptel/fusionspace-eridanus/issues/767) | tube-fin normal force, center and drag | sign not given |
| [#875](https://github.com/nrdptel/fusionspace-eridanus/issues/875) | log readings' intervals, drag fit | sign not measured |
| [#890](https://github.com/nrdptel/fusionspace-eridanus/issues/890) | drift, apogee (wind near ground) | sign not measured |
| [#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958) | log readings' intervals | sign not measured |
| [#981](https://github.com/nrdptel/fusionspace-eridanus/issues/981) | smoother's intervals | coverage on real flights not measured |
| [#1033](https://github.com/nrdptel/fusionspace-eridanus/issues/1033) | roll rate | roll damping reads high, spin low |
| [#1052](https://github.com/nrdptel/fusionspace-eridanus/issues/1052) | log readings' 90% intervals | coverage on real flights not measured |
| [#1073](https://github.com/nrdptel/fusionspace-eridanus/issues/1073) | smoothed apogee (log analyzer) | sign not measured |
| [#1281](https://github.com/nrdptel/fusionspace-eridanus/issues/1281) | log top speed reading | sign not measured on the low readers |
| [#1299](https://github.com/nrdptel/fusionspace-eridanus/issues/1299) | smoother interval coverage figures on synthetic sets | sign not measured |
| [#1301](https://github.com/nrdptel/fusionspace-eridanus/issues/1301) | log readings' barometer gain bound | bound narrow outside 0 to 50 °C |
| [#1346](https://github.com/nrdptel/fusionspace-eridanus/issues/1346) | stability margin, Mach 0.8-1.0 | fin lift rises too steeply; level not scored |
| [#1348](https://github.com/nrdptel/fusionspace-eridanus/issues/1348) | roll damping (roll rate) | roll damping reads high; no flattering direction listed |
| [#1403](https://github.com/nrdptel/fusionspace-eridanus/issues/1403) | EuRoC 2022 compared apogee errors | sign not established |
| [#1424](https://github.com/nrdptel/fusionspace-eridanus/issues/1424) | inertia across the axis with a motor aboard | reads 1.6% low at launch, 1.1% at burnout |
| [#1432](https://github.com/nrdptel/fusionspace-eridanus/issues/1432) | rocket inertia with a parallel stage's covering override | reads 0.07-4.67% low vs OpenRocket |
| [#1521](https://github.com/nrdptel/fusionspace-eridanus/issues/1521) | body rates and attitude in long near-vacuum coasts | sign not given |
| [#1538](https://github.com/nrdptel/fusionspace-eridanus/issues/1538) | normal force off the rail in a crosswind; weathercocking | sign against reality unknown |
| [#1572](https://github.com/nrdptel/fusionspace-eridanus/issues/1572) | base drag behind a boattail below Mach 0.8, so apogee | sign not measured |
| [#1597](https://github.com/nrdptel/fusionspace-eridanus/issues/1597) | fit's drag, impulse and wind | sign not measured; answer depends on platform's stop |
| [#1654](https://github.com/nrdptel/fusionspace-eridanus/issues/1654) | fit's standard errors and intervals | sign not measured |
| [#1782](https://github.com/nrdptel/fusionspace-eridanus/issues/1782) | corrected apogee, top speed and descent rate intervals (`hpr analyze --temperature`) | sign not measured on a real flight |
| [#1817](https://github.com/nrdptel/fusionspace-eridanus/issues/1817) | ghost file track, fitted wind from a track | sign turns with layout and direction |
| [#1878](https://github.com/nrdptel/fusionspace-eridanus/issues/1878) | design-file mass spread (apogee ranges), as-built growth in the real-flights report | spread wide; growth's effect unsigned |
| [#1936](https://github.com/nrdptel/fusionspace-eridanus/issues/1936) | logged top acceleration and burnout on a log that starts in the coast | a shock taken as the burn; sign not given |
| [#1950](https://github.com/nrdptel/fusionspace-eridanus/issues/1950) | smoothed barometric height near Blue Raven charges | charge pressure outside the window; sign not given |
| [#2078](https://github.com/nrdptel/fusionspace-eridanus/issues/2078) | inertia across the axis under a covering mass override on a stage on the axis with a motor aboard | not probed; OpenRocket's sum may exceed HPR Sim's by m (x - X)^2 |
| [#2080](https://github.com/nrdptel/fusionspace-eridanus/issues/2080) | roll damping past Mach 1.5, roll rate of canted fins | damping high; the roll rate's side unsettled |
| [#2109](https://github.com/nrdptel/fusionspace-eridanus/issues/2109) | catalog motor case length and center of mass, stability margin | length off the certification figure; sign not given |
| [#2137](https://github.com/nrdptel/fusionspace-eridanus/issues/2137) | pitch damping, angle-of-attack motion | pitch damping reads low; no flattering direction given |
| [#2138](https://github.com/nrdptel/fusionspace-eridanus/issues/2138) | canted fins' roll rate and roll damping | spin about 22% low, damping 78% to 90% high |
| [#2140](https://github.com/nrdptel/fusionspace-eridanus/issues/2140) | cone normal-force slope near the sonic angle, nose center of pressure, margin | slope reads high near the sonic angle; margin sign not given |
| [#2149](https://github.com/nrdptel/fusionspace-eridanus/issues/2149) | skin-friction roughness of outside parts with unread finish words | 15 parts flown at 60 um; the real finish may be smoother or rougher |

**The fit's drag interval fails its test.** On 1,000 synthetic flights flown with a model unlike
the fit's own, 76 true drag scales lay below `hpr fit`'s 90% interval, where a 90% interval leaves
50, so on a real flight the fitted drag's interval may hold less than it says. `hpr fit` prints a
caveat beside it. The two rules tried to correct it each failed a check, and the release goes
ahead without one
([the record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0385-m7-3g2-a-second-rule-passes-every-row-and-fails-a-class.md);
[Fitting a flight](https://hpr.fusionspace.co/fitting-a-flight.html)).

**Two checks of the site's speed stay open.** On the longest pages, the check of how fast a tap on
the menu answers gives verdicts that change with the speed of the machine running it
([#462](https://github.com/nrdptel/fusionspace-eridanus/issues/462), [#504](https://github.com/nrdptel/fusionspace-eridanus/issues/504)). What stays open is the check's own reading on fast
machines, left open when the release's issues were closed
([the record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0410-the-site-checks-on-any-runner.md)).

**Not in this release:**

- `hpr diagnose`, which would say what went wrong in a flight, and `hpr optimize`, which would
  search a design from the command line: both refuse.
- RockSim, RASAero and RocketPy files; C and WebAssembly interfaces; a desktop, web or mobile app.
- Motors other than commercial solids: no hybrids, liquids or research motors.
- Effects a flight leaves out: gusts and a motor's thrust off its axis. A turbulence model exists,
  but no flight uses it.
- From Python: no staged flights, no motor swapped into a design read from a file, no Monte Carlo
  landing ellipses, no built-in winds that change with height or weather files, and no parts
  catalog ([what is not here yet](https://hpr.fusionspace.co/python.html#what-is-not-here-yet)).
- The validation harness isn't published: its check runs from a copy of the repository, as
  `cargo xtask validate --check`.
- Some of the private collection's flights aren't flown yet, each for a cause with its own issue
  ([private collection](https://hpr.fusionspace.co/accuracy.html#real-flights-of-the-private-collection)).

## 0.1.0 (2026-10-08)

**The first release: the simulator, as a Rust library, the `hpr` command line and the Python
package, on crates.io, PyPI and the releases page.** Every number it prints is an
estimate from a model, never a go/no-go verdict: a motor's printed data and your range safety
officer decide.

### What it holds

- **The command line, `hpr`,** as an archive for Linux on x86-64, Macs with Apple silicon and
  Windows on x86-64, or from crates.io as `fusionspace-hpr-cli`. It flies a design (`hpr sim`), scatters it
  (`hpr mc`), looks up motors (`hpr motors`), converts design files (`hpr convert`), reads a flight
  log (`hpr analyze`) and fetches a launch day's weather (`hpr weather`)
  ([The command line](https://hpr.fusionspace.co/cli.html)). The Linux archive needs the
  GNU C library (glibc) 2.17 or later: RHEL and CentOS 7, Debian 8, Ubuntu 14.04 and anything
  newer, but not a distribution built on musl, such as Alpine.
- **The Python package, `fusionspace-hpr`,** which imports as `fusionspace.hpr`: one wheel per operating system for
  CPython 3.10 and later (on Linux a manylinux2014 wheel, for glibc 2.17 or later), and the
  source package ([Python](https://hpr.fusionspace.co/python.html)).
- **The library: 13 crates on crates.io,** `fusionspace-hpr`, the front door (`use hpr::…` in
  code), and the `fusionspace-hpr-*` crates under it
  ([the API reference](https://hpr.fusionspace.co/api.html)).
- **The license files.** Each archive and wheel carries FusionSpace HPR's two licenses, MIT and
  Apache-2.0, its notices of outside sources, and the license texts of every crate compiled in;
  each crate on crates.io carries the two licenses
  ([How a release is built](https://hpr.fusionspace.co/releasing.html)).

[Getting started](https://hpr.fusionspace.co/getting-started.html#install-a-release) says
how to install each.

### What works

- **The environment:** WGS 84 gravity and the Earth's rotation; the 1976 US Standard Atmosphere
  with offsets and humidity; soundings, ERA5 files and online forecasts; constant, layered and
  power-law wind with seeded turbulence.
- **Motors:** `.eng` and `.rse` thrust curves, 32 bundled motors, and any other fetched from
  ThrustCurve.org by name and cached for offline use.
- **Rockets:** nose cones, tubes, transitions, fins, pods and the parts inside them, their mass
  properties, and design checks that warn on everyday fits and refuse only what can't be built.
- **Aerodynamics** modeled from Mach 0 to 5 at small angles of attack: the normal force, the
  center of pressure and the drag. Whole flights are checked mostly below about Mach 1.15
  (*How far to trust it*, below).
- **Flight:** six degrees of freedom from the rail to the ground, with staging, separations,
  parachutes, streamers and tumbling.
- **Design files:** OpenRocket `.ork` files read and flown, and written back; the HPR design
  format (`.hpr`); OpenRocket's parts catalog built in. `hpr sim` flies 136 of the 170 motor configurations
  in the reference library and OpenRocket's examples as saved
  ([`.ork` design files](https://hpr.fusionspace.co/format/ork.html#how-many-configurations-hpr-sim-flies)).
- **Flight logs:** a PerfectFlite `.pf2` log read on its own, with liftoff, apogee, top speed and
  landing taken from it.
- **Monte Carlo** from Rust, `hpr mc` and Python, seeded so a run repeats exactly, with failed
  flights counted; **optimization** (CMA-ES, NSGA-II and EGO) from Rust.

[Start here](https://hpr.fusionspace.co/start-here.html#what-works-today) has each part with
its pages.

### How far to trust it

[Accuracy](https://hpr.fusionspace.co/accuracy.html) has every comparison, gaps included.
In brief:

- **Against seven public real flights, HPR Sim's apogees miss by 6.04% on average,** outside the 5%
  target ([real flights](https://hpr.fusionspace.co/accuracy.html#real-flights)).
- **Against 55 flights of a private collection, HPR Sim's apogees are 9.83% above the logs on
  average, and OpenRocket's 9.00%** ([private collection](https://hpr.fusionspace.co/accuracy.html#real-flights-of-the-private-collection)).
- **Given the same drag, whole flights match RocketPy's within 3%** in apogee, speeds, burnout and
  flight time on six of its example rockets
  ([against RocketPy](https://hpr.fusionspace.co/accuracy.html#whole-flights-against-rocketpy)).
- **The drag reads high at most speeds against NASA's Arcas Robin wind tunnel,** most of all with
  fins past Mach 1: 2 of 44 measurements are within the 10% target
  ([Aerodynamics](https://hpr.fusionspace.co/physics/aero.html#drag-against-the-arcas-robin-wind-tunnel)).
- **Whole flights are checked mostly below about Mach 1.15.** Faster flights still fly, and a
  flight beyond the validated range, at a high angle of attack or outside the envelope says so
  ([Start here](https://hpr.fusionspace.co/start-here.html#how-far-to-trust-it)).

### Known gaps

**Errors on the flattering side.** These open issues make a number look safer than it is: a
stability margin too high, or an apogee, a top speed or a drift too low. A flight whose shape or
speed meets an issue below prints a warning naming it, as its *warns* column says; one exception is
`hpr mc`'s drawn deployment lags (#354), which warn only for the nominal flight.
Near a limit, leave room on the side the error leans: a margin to spare above the minimum, an
apogee estimate below the waiver's ceiling with room above it, a recovery area wider than the
drift printed.

| issue | the error | the number it flatters | warns |
|---|---|---|---|
| [#87](https://github.com/nrdptel/fusionspace-eridanus/issues/87), [#120](https://github.com/nrdptel/fusionspace-eridanus/issues/120), [#121](https://github.com/nrdptel/fusionspace-eridanus/issues/121) | a step in radius, a long lip or a steep pointed tip takes the whole body off the supersonic method | the margin, past Mach 1.2 | yes |
| [#172](https://github.com/nrdptel/fusionspace-eridanus/issues/172) | margins above OpenRocket's on private designs, cause unknown | the margin, on every flight | yes, quoting the largest gap: four private designs read 0.0350 to 0.1108 calibers more stable than in OpenRocket ([How far to trust the margin](https://hpr.fusionspace.co/stability-for-certification.html#how-far-to-trust-the-margin)) |
| [#222](https://github.com/nrdptel/fusionspace-eridanus/issues/222) | supersonic pressure drag about twice OpenRocket's; which is right isn't known | the apogee and top speed, past Mach 1 | yes |
| [#67](https://github.com/nrdptel/fusionspace-eridanus/issues/67) | a cone-like nose's or shoulder's transonic pressure drag reads high: +87% at Mach 0.8 and +105% at 0.85 against a measured 3:1 cone, still +15% at Mach 1.5 | the apogee and top speed, past Mach 0.8 | yes, on a nose or shoulder whose shape takes the closed-form cone formula, past Mach 0.8 |
| [#68](https://github.com/nrdptel/fusionspace-eridanus/issues/68) | base drag reads high from Mach 0.8 to 1.2, low from Mach 1.5 | the apogee and top speed, from Mach 0.8 to 1.2 | yes |
| [#70](https://github.com/nrdptel/fusionspace-eridanus/issues/70) | a sharp fin section's drag reads high | the apogee and top speed, past Mach 1 | yes |
| [#72](https://github.com/nrdptel/fusionspace-eridanus/issues/72) | a boattail steeper than 10°: its drag reads high | the apogee and top speed, past Mach 1 | yes |
| [#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325) | fin sets at one station counted apart for fin–fin interference: about 0.029 of the 0.071 to 0.076 calibers that OpenRocket's *Pods--airframes and winglets* example reads more stable than in OpenRocket | the margin, when the sets share more than four fins | yes |
| [#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326) | a kinked freeform fin's center of pressure, the rest of that example's gap | the margin | yes, on every freeform fin set, at any speed |
| [#64](https://github.com/nrdptel/fusionspace-eridanus/issues/64) | a forward-swept fin's supersonic lift reads high | the margin, past Mach 1 | yes |
| [#367](https://github.com/nrdptel/fusionspace-eridanus/issues/367) | a packed mass drawn too wide for a nose cone's or a shoulder's room, where its center of gravity can't sit | the margin | yes, in the design checks' warning |
| [#18](https://github.com/nrdptel/fusionspace-eridanus/issues/18) | skin friction is taken as fully turbulent: on a smooth surface the drag reads high, by about 2% on RocketPy's Calisto at Mach 0.3 | the apogee and top speed | yes, on every flight on HPR Sim's drag |
| [#73](https://github.com/nrdptel/fusionspace-eridanus/issues/73) | the subsonic boattail rule: no drag for a long boattail where measurements give some, and on 16° ones from 30.2% too low to 41.7% too high | the apogee and top speed, below Mach 1, where it reads high | yes, for a boattail steeper than 9.5° (`atan(1/6)`), where the rule starts to give it drag |
| [#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179) | a booster dropped at a separation tumbles side-on from the split, with no airframe drag, where a real one first coasts nose-first | the booster's peak and drift, which likely read short | yes, on every flight that drops a booster, at any speed |
| [#354](https://github.com/nrdptel/fusionspace-eridanus/issues/354) | a separated part has no drag at all until its first device opens | its drift, which likely reads short for a falling part | yes, when a separated part starts with nothing open; `hpr mc` warns only for its nominal flight, not for a drawn lag |
| [#219](https://github.com/nrdptel/fusionspace-eridanus/issues/219) | a center of gravity off the axis, as an off-axis lug, rail button or pod puts it: HPR Sim flies the moment the thrust makes about it, OpenRocket doesn't, and no reference sizes it | the apogee or the drift, low or high by which side the offset faces | yes, when the center of gravity sits more than 1e-9 m off the axis, which most designs with a lug or a rail button do |
| [#213](https://github.com/nrdptel/fusionspace-eridanus/issues/213) | a single pod's drag and normal force act on the axis, so their moments are left out | the apogee or the drift, low or high by which side the pod faces | yes, on a pod set of one pod off the axis that holds a part |
| [#106](https://github.com/nrdptel/fusionspace-eridanus/issues/106) | inside the supersonic join, a body part's pitch and yaw damping is sampled away from its own center of pressure; the margins don't use it | the apogee or the drift, either way, unsized | yes, past the join's start, Mach 1.2 or later |
| [#8](https://github.com/nrdptel/fusionspace-eridanus/issues/8) | a near-calm wind level, 1.5 m/s or less, still turns the interpolated direction | the drift, likely short where the other levels share one direction, and the apogee | yes, from the library, on a wind table whose near-calm level turns inside the flight's heights |

**Four of the rows above err either way.** [#8](https://github.com/nrdptel/fusionspace-eridanus/issues/8), [#106](https://github.com/nrdptel/fusionspace-eridanus/issues/106), [#213](https://github.com/nrdptel/fusionspace-eridanus/issues/213) and [#219](https://github.com/nrdptel/fusionspace-eridanus/issues/219) can read low on some flights and high on others, so each warns as if it flattered, as a `warning: flight:` line. They give a direction, not a size: where the apogee or the drift sits near a limit, leave room on both sides.

**Three print no wrong number.** HPR Sim never prints [#104](https://github.com/nrdptel/fusionspace-eridanus/issues/104)'s figure, a body part's own center of pressure (every one it prints is the whole rocket's), and its `.ork` reader refuses a file whose surface finish ([#360](https://github.com/nrdptel/fusionspace-eridanus/issues/360)) or pair of mass-override flags ([#361](https://github.com/nrdptel/fusionspace-eridanus/issues/361)) it can't read, rather than flying it.

**Near the speed of sound,** between Mach 0.8 and 1.2, the center of pressure sits up to 2.36
calibers off NASA's wind-tunnel data, behind it wherever it misses by more than half a caliber, so
the margin there reads high. A flight past the validated speed carries a flag
([Accuracy](https://hpr.fusionspace.co/accuracy.html#known-gaps)).

**A flight that turns unstable under power,** its static margin below zero while a motor burns,
is flagged: `hpr sim` says its apogee is not a prediction
([#335](https://github.com/nrdptel/fusionspace-eridanus/issues/335);
[Unstable under power](https://hpr.fusionspace.co/physics/metrics.html#unstable-under-power)).
Where HPR Sim can give no margin, a pitching moment that turns the rocket away under power raises
the same warning. A margin that turns negative only after burnout is printed but not flagged.

**Not in this release:**

- Motors other than commercial solids: no hybrids, liquids or research motors.
- From Python: no staged flights, and a design's parachutes fly only with `recovery=True`.
- `hpr mc` scatters one wind for every height
  ([#265](https://github.com/nrdptel/fusionspace-eridanus/issues/265)).
- The validation harness isn't published: its check runs from a copy of the repository, as
  `cargo xtask validate --check`.
- 22 of the private collection's 83 flights aren't flown yet, each for a cause with its own issue
  ([#181](https://github.com/nrdptel/fusionspace-eridanus/issues/181), and
  [#357](https://github.com/nrdptel/fusionspace-eridanus/issues/357) to
  [#364](https://github.com/nrdptel/fusionspace-eridanus/issues/364)).
