# The smoother

See how FusionSpace HPR estimates a flight's height and vertical speed from all of a log's
sensors, and how well its 90% intervals hold.

## In short

- **What it models:** a flight's height and vertical speed at every sample of a
  [flight log](../glossary.md#flight-log), from its barometer, axial accelerometer and GNSS
  receiver together. A Kalman filter runs forward over every sample. A Rauch-Tung-Striebel pass
  then runs back, so each moment uses the whole flight. Each estimate comes with a standard error
  and a 90% interval. A [health card](#the-health-card) says how each sensor fared. It is in the
  Rust library, `hpr_flightdata::smoother`. [`hpr analyze`](../cli.md#hpr-analyze) prints the
  smoothed apogee and the card, and Python's `FlightLog.smoothed()` gives the whole track.
- **Sources:** the textbook filter and pass back, and the project's notes on sensor noise, the
  port's Mach error and GNSS lag ([Sources](#sources)). The rest are HPR Sim's choices, recorded
  in [ADR-300, the smoother and its check][adr-300].
- **How well it is validated:** only on [the synthetic flights](synthetic-flights.md), whose
  truth is known. There, at burnout, the top speed, apogee and a drawn moment, 95.1% to 99.3% of
  set B's truths lie inside the 90% intervals ([How well it holds](#how-well-it-holds)). A truth
  is a synthetic flight's true height or speed. The lowest any one logger's intervals hold is 90.3%,
  on the tuning set. The smoother's rules were set
  on that set ([the sets](synthetic-flights.md#the-sets)). Sets A and B were run while they
  were set, so they aren't untouched tests. A real log comes with no truth taken apart from it, so the smoother is unvalidated on real logs
  ([evidence row G33](../evidence.md#g33)). Tracking from the ground can't stand in for one: a
  contest's optical track gives one height and no speed. Its apogee scatters about 2% (one
  standard deviation) from a calibrated altimeter at best, and 3% to 5% typically. So it can expose
  a gross bias but can't test the 90% intervals ([the note on truth flights][truth]). A test
  range's best tracking is good enough, but no public hobby log was found with a range's track.
- **What it leaves out:** the horizontal track and the rocket's attitude. A log that starts at
  launch has no pad to zero the barometer on, so the pad is assumed, the card says so, and its
  accelerometer is set aside ([A log written from launch](#a-log-written-from-launch), and
  [evidence row G33](../evidence.md#g33)). A log too long to hold in memory is withheld. So is a
  track whose vertical speed passes 11,186 m/s (36,699 ft/s), Earth's escape speed. That is an estimate that
  ran away, not a rocket ([A track that runs away](#a-track-that-runs-away)).
  On a high flight with no GNSS track it carries less of the barometer's gain error than the
  gain can reach ([The gain higher up](#the-gain-higher-up)).

## How it works

The filter's state is the height above the pad and the vertical speed and acceleration. It also
holds the sensors' own errors: the accelerometer's bias, scale and tilt, the barometer's slow
noise and drift, and the receiver's offset. A log without an accelerometer, or with a clipped
one, runs the same model with nothing measuring the acceleration. Each estimate's 90% interval
is the estimate ± 1.645 standard errors.

Three things a log can't settle are carried into each interval instead of guessed:

- The day's air. A barometer reads height through the standard atmosphere. On a day 10 K warmer,
  every height it gives is about 3.5% short, and nothing else in the log can tell. Only a GNSS
  receiver's heights measure it. The barometer's gain error is carried with the day's air, as
  the same share of the same height. That is too little higher up
  ([The gain higher up](#the-gain-higher-up)).
- The static port's error. A port reads the flow as well as the air: its pressure coefficient
  times the dynamic pressure. The log is smoothed twice, the coefficient a standard deviation
  apart, and each interval is widened by the difference.
- Charges. Each charge's pressure pulse would read as a jump in height. The barometer is
  de-weighted for half a second after each charge the log names. It is also de-weighted around
  its own apogee in every log.

The barometer is de-weighted from Mach 0.8 too, because near Mach 1 the port's error can reach
hundreds of meters. Any sensor's sample is rejected when it misses the estimate by more than five
of its standard deviations.

A rocket swinging under its canopy can scatter its barometer's readings by meters, far more than
it showed at rest. So past apogee, each barometer sample's noise also holds the log's own scatter
about a smooth curve through six seconds of it. That scatter is taken as correlated over 2
seconds, so a swing isn't averaged away. Swings of 3 to 6 m (10 to 20 ft) that last up to a second stay inside
their intervals in the tests. A slower one, correlated over 3 seconds, is partly read as motion,
and its intervals miss more often than they claim.

A GNSS receiver lags a climb by up to hundreds of meters, all the while flagging its fix good. So
its fixes count only once its speed has agreed with the smoother's for 2 seconds.

### The gain higher up

A barometer's gain error is a share of the pressure that has fallen since the pad. Higher up, air
is thinner, so the same pressure spans more height, and the error is a larger share of the height.
The smoother carries it as a share that grows more slowly. With no GNSS track, nothing in the
log widens that share, and the range its prior allows falls short of the gain's error. Over pads
up to 3 km (1.9 mi) and days 15 K either side of the standard, it falls short by up to 0.011% of
the height at 1 km (0.62 mi), 0.038% at 3 km (1.9 mi) and 0.21% at 9 km (5.6 mi), about 19 m
(62 ft) there. What that costs the intervals' coverage is untested: no synthetic flight climbs
past 5 km (3.1 mi) above its pad. The test
`the_gains_part_of_the_air_prior_falls_short_higher_up` prints these. The
[readings' bounds](log-readings.md#what-each-bound-holds) take the full growth
([#1752](https://github.com/nrdptel/fusionspace-eridanus/issues/1752)).

## How well it holds

The check, run by `cargo xtask synthetic`, compares each flight's smoothed height and speed with
the truth. It does so at burnout, the top speed, apogee and one moment per flight, drawn at random from
those its log holds. A cell fails if either side's misses are shown, at 99.9% confidence, to pass 5%, half of
what a 90% interval allows. Each set's cells and each logger's must hold, and the check fails on a log withheld
for any reason but two: it has no barometer, or its file starts too late in the climb for a liftoff to be read.

The rules were set on the tuning set. But sets A and B were run as each change landed, and some
changes were found on them ([ADR-300][adr-300], item 13). On set B, 751 of the 1,000 flights were
smoothed. Of the rest, 155 logs have no barometer and 94 start too late. The share whose truth lay inside the 90% interval
was:

| Moment | Height | Speed | Median standard error (height, speed) |
|---|---:|---:|---:|
| Burnout | 96.4% | 97.7% | 59.4 m (195 ft), 13.4 m/s (44 ft/s) |
| Top speed | 96.9% | 95.1% | 62.9 m (206 ft), 14.5 m/s (47.6 ft/s) |
| Apogee | 98.5% | 99.3% | 87 m (285 ft), 1.47 m/s (4.82 ft/s) |
| A drawn moment | 98.4% | 97.6% | 20.7 m (67.9 ft), 1.09 m/s (3.58 ft/s) |

The intervals are wide on purpose. Two terms are expected to lead the height interval: the
day's air, which a log without a GNSS receiver can't measure, and the port's error. The widest
are on barometer-only loggers, in the report's JSON per logger: up to 413 m (1,355 ft) at
burnout, on set A, and 260 m/s (853 ft/s) at a drawn moment, on set B.

Like real files, most of these logs start by liftoff ([where each starts](synthetic-flights.md#the-clock-and-the-files-start)).
So 569 of set B's 751 were smoothed on [an assumed pad](#a-log-written-from-launch), and all 151 AltOS-like ones with their
accelerometer set aside. Only the 500 Hz IMU's 182 logs test a pad, and an accelerometer, of the log's own.

Across the three sets, each set's cells hold 95.1% to 100% of their truths. Per logger, the
lowest cell holds 91.2% of its truths on set B, the 500 Hz IMU's speed at the top speed, and 93.6% on set A, the
AltOS logger's height at apogee. On the tuning set the lowest hold 90.3% of their truths: the PerfectFlite logger's height
at burnout and at the top speed, and its speed at burnout. The rule still allows them: neither
side's misses are shown to pass 5% of the truths.

The [calibration set](synthetic-flights.md#the-sets) is a fourth set of 2,000 synthetic flights,
drawn as the tuning set's are, alternating set A's model and set B's. Its seed was fixed after the
smoother was tuned. It isn't part of the report's check: `cargo xtask synthetic --smoother
calibration` prints its cells on request.

**The speed at apogee.** Before the fix for
[issue #1664](https://github.com/nrdptel/fusionspace-eridanus/issues/1664), the truth lay above
the speed's 90% interval at apogee far more often than below it. On the calibration set it did 69
times against 7 in 1,638 smoothed logs. On the tuning set it did 6 times in the RRC3 logger's 30, a
cell of 80% ([issue #1595](https://github.com/nrdptel/fusionspace-eridanus/issues/1595)). The
true vertical speed at apogee is near zero. A truth above the interval meant the smoother read the
speed below zero, as if the rocket had started down.

Most of it was the apogee charge. Every synthetic design with parachutes opens its first at
apogee, so its charge fires at the true apogee
([`designs.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-forensics/src/synthetic/designs.rs)).
The charge's pressure pulse has roughly the shape of the one in a public log of a PerfectFlite
Pnut altimeter ([the pulse](synthetic-flights.md#the-pressure)), at 0 to 2 times its size. It first reads up to 16 m
(52 ft) low, then up to 32 m (105 ft) high. The smoother sets the barometer aside around its own
apogee, from the first sample within 5 m (16 ft) of the highest one, because a charge is expected
there. But the pulse's peak could be the highest sample, more than 5 m (16 ft) above the coast's top. Then
the span began at the peak, about 0.1 s after the charge. The pulse's opening dip was fused at
full weight and read as the start of the fall. That pulse lasts 0.3 s, seven samples 0.05 s apart, so the span now
opens no later than half a second before the highest sample. A bay that rings longer than that, as one flight in
[the ejection dip note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/ejection-dip-cause.md) does, could still leave its charge outside the
span.

With that fix the truth lay above the speed's interval at apogee 8 times and below it twice in the
1,638. The intervals widened: their median standard error at apogee rose from 1.23 to 1.42 m/s (4.0
to 4.7 ft/s). Those counts, and the ones before the fix, are on the synthetic logs as they were
written then. On the logs written now ([where each file
starts](synthetic-flights.md#the-clock-and-the-files-start)), the truth lies above 4 times and below
3 times in 1,422 (the other 216 files start too late to smooth), with a median standard error of 1.45 m/s (4.8 ft/s)
(`cargo xtask synthetic --smoother calibration`). The calibration set showed the lean, so it isn't
an untouched test of the fix. The report's sets show the same: its apogee-speed row puts 99.3% to
100% of truths inside these intervals. Over all the loggers they now hold more than their stated
90%, the safe side for an interval.

The 500 Hz IMU logger still leans. The truth lies above its interval on 4 of its 295 smoothed logs
in the calibration set, 2 of 171 in set A and 5 of 182 in set B, and below it on none. An even split
would put half on each side. All 11 fall on one side about once in 1,000 by chance. Its intervals at
apogee are the narrowest of the five loggers': a median standard error of 0.76 m/s (2.5 ft/s) on the
calibration set, against 1.5 to 1.8 m/s (4.8 to 5.8 ft/s) for the others. It alone carries a low-g
accelerometer ([the loggers](synthetic-flights.md#the-loggers)), fused up to apogee, the likely
reason. A small lean in the speed at apogee would then show in its misses where it doesn't in
the others'. Its cause isn't found, so it stays, and
[issue #1760](https://github.com/nrdptel/fusionspace-eridanus/issues/1760) follows it.

The check also runs a setting made to fail. Each log with a GNSS track is smoothed again with
its receiver trusted from liftoff, which is wrong on purpose: a receiver lags a climb. `hpr
analyze` can't be set that way. The check must catch it, and it does. B's 151 smoothed logs with
a GNSS track were smoothed again that way, the rest left as they were. Two of them ran away and
were withheld ([A track that runs away](#a-track-that-runs-away)). That leaves 749 of B's 751
smoothed flights. Of those, 81 apogee truths lay below the interval, where a 90% interval would leave about 37.
Every set and moment is in [the report][mutation].

### A track that runs away

The smoother withholds a track whose vertical speed passes 11,186 m/s (36,699 ft/s) anywhere in
the log, up or down. That is Earth's escape speed at its surface, the 11.186 km/s of
[NASA's Earth Fact Sheet](https://nssdc.gsfc.nasa.gov/planetary/factsheet/earthfact.html). No
rocket that comes back flew it, so a track that reads it is an estimate that ran away. The
bound catches a runaway. It doesn't make a track under it right: the intervals and the health
card do that work. [The decision record][adr-365] has the measurements behind it.

**If your log is withheld.** `hpr analyze` prints `withheld:` on its `smoother` row and this
reason, with your log's speed and time in it:

```text
the smoother's vertical speed reads <speed> m/s at <time> s, past Earth's escape speed, 11186 m/s either way: the estimate ran away
```

That row takes the place of the smoothed apogee and the health card. The
[readings](log-readings.md) above it (liftoff, apogee, top speed, landing) are read from the
log, not from the smoothed track. Go by those. Of the [sample logs' 1,058 records][survey], 1
is withheld so, an `altos-csv` log (a log family in that survey). Why it runs away isn't traced yet
([an open issue](https://github.com/nrdptel/fusionspace-eridanus/issues/1073)). It doesn't by
itself mean a sensor is broken. Before the bound, `hpr analyze` printed such tracks, so
output saved earlier for such a log shows a runaway track.

**How the check's wrong setting runs away.** Each sample passes a gate: one that misses the
estimate by more than five of its standard deviations is rejected. A sensor rejected for a
whole second is taken back, which the [health card](#the-health-card) counts as a reset. The
smoother then treats the estimate, not the sensor, as wrong. It widens the uncertainty of the
height, speed and acceleration by the size of the gap, so the estimate jumps to the sensor.
That is right when the estimate has drifted and the sensor hasn't.

It goes wrong when two sensors of the height disagree past their gates and both can be taken
back. A take-back reads the gap as motion the filter missed and leaves the speed and
acceleration wide open. The other sensor's samples, fused against that, swing the speed. A
second later the next take-back can meet a wider gap, and the gap can grow without limit.

The barometer and the GNSS receiver both measure height. As shipped, the receiver is never
taken back. After two rejections in a row it is no longer trusted, and it must agree with the
smoother for 2 s again. The barometer can be taken back, and so can the accelerometer before
apogee, but those two don't measure the same thing. Trusted from liftoff, the receiver is taken
back as the barometer is, and the two can feed each other.

An invented flight shows it (the smoother's test
`a_track_past_escape_speed_is_withheld_as_diverged`). The rocket's top speed is 98.1 m/s
(322 ft/s). Its barometer logs at 20 Hz. Its receiver logs at 5 Hz and, from apogee on, its
altitude error grows by 20 m (66 ft) every second, as no real receiver's does. Trusted from
liftoff, the track is withheld as diverged. Trusted by agreement, as shipped, the same log
smooths. Its top speed reads within 2 m/s (6.6 ft/s) of the true 98.1 m/s (322 ft/s). At 30 s,
on the way down, the true height and speed lie inside their 90% intervals.

On the synthetic flights, the wrong setting runs away on 4 of the 141 logs set A smooths
again. It does so on 2 of set B's 151 and on 1 of the tuning set's 24
([the report][mutation]). Those logs leave the wrong setting's cells, and it still fails on the
rest, as it must. As shipped, the check fails if a single synthetic log with a barometer is
withheld, for this reason or another, but for the few whose file starts too late in the climb to start a track from.

**A gap across the top.** Where the readings withhold the apogee for
[a gap in the heights](log-readings.md#a-gap-in-the-heights), the track is withheld too, as
`track_gap`. With no height across the top, the smoothed one would be the motion model's. The same holds for
[a sensor that stays at one height](log-readings.md#a-sensor-that-stays-at-one-height) through the top. The smoother would take
those heights for the rocket's own. It still does where the sensor lets go before the top and catches up fast. The smoothed top can then read hundreds
of meters high, with no note ([#2264](https://github.com/nrdptel/fusionspace-eridanus/issues/2264)). The readings' apogee holds there.

### Its warnings

Ten known issues bear on a smoothed number. Each command that prints one prints a warning naming
each issue that bears on what it shows and that the log meets. A warning withdraws nothing. It
says what to trust less. `Smoothed::issues` in the library gives them.

| Issue | What it says | When it warns |
|---|---|---|
| [#717](https://github.com/nrdptel/fusionspace-eridanus/issues/717) | No hobby receiver's altitude lag in a boost has been measured against an independent height. One flyer reports a receiver up to 440 m (1,440 ft) behind under a valid fix ([GNSS in the boost](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/gnss-in-boost.md)), and the lag's size and sign where the smoother fuses it are unknown | A track that fuses a receiver's fixes it trusts |
| [#725](https://github.com/nrdptel/fusionspace-eridanus/issues/725) | The intervals were judged on synthetic loggers whose noise was drawn from datasheets and a few public logs, and no synthetic log has been compared as a whole with real logs of its family. A real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say | Every smoothed track |
| [#875](https://github.com/nrdptel/fusionspace-eridanus/issues/875) | On four of five supersonic Blue Raven logs the accelerometer's speed, scale-corrected, read 3.7 to 4.6% of the top speed above the barometer's near apogee. The error builds in the coast, and the synthetic Blue Raven never draws it, so the heights and speeds after burnout may lean with their intervals not showing it | A track that may be a Blue Raven's (below), that fuses its accelerometer and reaches 227.7 m/s (747 ft/s), the readings' transonic cut |
| [#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958) | The synthetic barometers draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz. The fast correlated term fitted to that is drawn on every synthetic logger, and how that moves the intervals isn't measured | A track that fuses a barometer |
| [#981](https://github.com/nrdptel/fusionspace-eridanus/issues/981) | The 90% intervals are checked on synthetic flights alone. No real flight with a truth taken apart from its log has checked them, and a real logger's port, noise or charges may make them miss more often than they say | Every smoothed track |
| [#1041](https://github.com/nrdptel/fusionspace-eridanus/issues/1041) | The day's air is held at a prior of 15 K (27 °F) either side of the standard atmosphere. No measurement of launch days backs that range. On a day hotter than it the truth lies outside the interval, the heights and speeds reading too small, and on a colder day too large | A track whose air rests on its prior |
| [#1073](https://github.com/nrdptel/fusionspace-eridanus/issues/1073) | The smoothed apogee lies past the reading's bound, for causes not all traced. Go by the reading | A track whose health card says so |
| [#1752](https://github.com/nrdptel/fusionspace-eridanus/issues/1752) | The allowance for the barometer's gain falls short of the gain's error by more the higher the track ([the gain higher up](#the-gain-higher-up)). What that costs is untested up there, so the intervals may be too narrow | A track whose air rests on its prior and that climbs past 4,800 m (15,748 ft) above its pad |
| [#1760](https://github.com/nrdptel/fusionspace-eridanus/issues/1760) | The vertical speed at apogee leans low on the synthetic flights, cause not found. Near apogee a climb may read slower than it was and a fall faster | Every smoothed track, on its speeds |
| [#1950](https://github.com/nrdptel/fusionspace-eridanus/issues/1950) | A Blue Raven's charge can outlast the barometer's 0.5 s charge window. On a public Blue Raven log the main's window ran from 47.80 to 48.30 s, and the barometer read 440.6 m (1,445.6 ft) at 47.80 s, 1,260.0 m (4,133.7 ft) at 48.32 s and 368.4 to 685.0 m (1,208.8 to 2,247.3 ft) from 48.84 to 49.20 s, so the pulse reaches the smoothed heights and speeds near it. How long Blue Raven pulses last, and which way they move the track, isn't measured | A track that may be a Blue Raven's, or whose file can't show its logger, whose barometer was de-weighted for a charge |

**When the air rests on its prior.** Only a trusted GNSS receiver's fixes measure the day's air,
and only by the heights they span, as the receiver's own offset is free. So a receiver trusted at
some moment isn't enough. The health card's figures hold the spread the air ends the log with,
as a share of its prior's (`air_sd_over_prior`). The air counts as measured under a half, which is
HPR Sim's choice. At a half the prior holds a quarter of what the log knows of the air. A log
with no receiver, or one never trusted, ends at 1. A log can't show that its day was hot, so
[#1041](https://github.com/nrdptel/fusionspace-eridanus/issues/1041) warns on every track whose air rests on the prior. The smoother's tests show both
sides on invented logs. Fixes across a descent from past 4,800 m (15,748 ft) end under 0.2, and
the warning leaves. Fixes kept for 3 s near the top of a low flight end over 0.99, and it stays
(`a_receivers_fixes_measure_the_air_only_across_enough_height`).

**The gain's line.** The shortfall grows with the height, and what it costs the intervals is
untested where no synthetic flight climbs. The highest apogee in
[the synthetic flights](synthetic-flights.md)' census is 4,810 m (15,781 ft) above the pad. The
line is that, to the 100 m (328 ft) below, and a test holds it to the report. Below the line
the warning isn't printed. That is HPR Sim's choice: the coverage counted above pools flights of
every height, so it doesn't measure the shortfall's cost just under the line.

**Where the synthetic flights differ.** Four of the issues say where the synthetic flights the
intervals were judged on differ from real logs or real receivers. One of them,
[#725](https://github.com/nrdptel/fusionspace-eridanus/issues/725), the synthetic loggers' noise, warns on every track, as no log can show its noise
matches theirs. The other three warn where the log shows their condition:

- **A receiver it trusts** ([#717](https://github.com/nrdptel/fusionspace-eridanus/issues/717)). The [health card](#the-health-card) names the moment the smoother first trusts the receiver
  (`gnss_trusted_s`). A track that never trusts one, or has none, fuses no receiver's altitude
  and gets none.
- **A fast Blue Raven** ([#875](https://github.com/nrdptel/fusionspace-eridanus/issues/875)). The smoother keeps the vertical speed alone, so the
  line is on that: the readings' [transonic cut](log-readings.md#each-reading), 227.7 m/s
  (747 ft/s). That is Mach 0.8 in the coldest air the readings allow, 201.65 K, where Mach 1 is
  284.7 m/s (934 ft/s). A climb past Mach 1 within 36° of the vertical crosses the line in that
  air, and in warmer air one further off does too. One that crosses it may have stayed under
  Mach 1, and then the warning is only cautious. A track that doesn't fuse its accelerometer, or
  stays under the line, gets none. The log's format names a Blue Raven: its CSV or USB download.
  A table read by its header or a mapping, records read by a layout, a console capture, and a
  track saved before the format was kept can't show their logger, so each counts as one.
- **A barometer** ([#958](https://github.com/nrdptel/fusionspace-eridanus/issues/958)). A track of a receiver and an accelerometer alone gets
  none.

Each command prints the ones that bear on what it shows. `hpr analyze` shows the smoothed apogee,
so it leaves out the speed's [#1760](https://github.com/nrdptel/fusionspace-eridanus/issues/1760). `hpr compare` takes the smoothed speeds for its speed
residuals, so it leaves out the apogee's [#1073](https://github.com/nrdptel/fusionspace-eridanus/issues/1073). Python's `FlightLog.smoothed()` gives the
whole track, so its `issues` lists every one the track meets. Each is marked with whether it
bears on the heights or the speeds. On the invented log
`validation/fixtures/logs/synthetic-pnut.pf2`, a barometer alone that tops out at 390 m
(1,280 ft), [`hpr analyze`](../cli.md#hpr-analyze) ends with four of the ten, in the order of
their numbers: the synthetic loggers' noise (#725), the barometer's (#958), no real flight's
(#981) and the day's air's (#1041). Put a warning's number where the last line says `<number>`
for its page:

```text
warning: smoother, issue #725: the smoother's 90% intervals were judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say
warning: smoother, issue #958: the synthetic barometers the smoother's intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, and the fast correlated term fitted to it is drawn on every synthetic logger; how that moves the intervals isn't measured
warning: smoother, issue #981: the smoother's 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them, and a real logger's port, noise or charges may make them miss more often than they say
warning: smoother, issue #1041: with no trusted GNSS track across the flight's heights, the smoothed heights and speeds hold the day's air at a prior of 15 K either side of the standard atmosphere, which no measurement of launch days backs; on a day hotter than that the truth lies outside the interval, the heights and speeds reading too small, and on a colder day too large
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>
```

## A log written from launch

Many loggers write little before they detect the launch. Of the
[1,058 records of the sample logs][survey], 594 are smoothed: 447 on an assumed pad and 147 on their
own. A log with no zero and no pad to stand on, such as a track of pressures that starts well after
liftoff, gives no liftoff and is still withheld. Where only the log's first three samples stand at the pad, [the readings
withhold liftoff](log-readings.md#a-logs-first-samples), as one or two of them may be bad. The smoother still starts
from them, because it sets such samples aside itself. With fewer than five barometer samples on the pad, the smoother
assumes it:

- **The height** stands on the same zero as [the readings](log-readings.md): the logger's own, or
  whatever pad samples the log does hold. An RRC3's own zero is [in the climb](log-readings.md#before-the-first-sample), so its pad is
  placed below, with an even spread over how far. A zero that is the pad's only by a column's name may be
  off by up to 19.9 m (65 ft) either way. The height's standard error carries it as an even spread
  over that range, 11.5 m (38 ft). A pad the log's samples place only roughly is carried the same
  way, over how far off [the readings](log-readings.md#the-pad-and-the-climb) take it to be. An RRC3's
  zero is usually in the climb, so the heights stand on [the pad the readings place](log-readings.md#before-the-first-sample),
  and the standard error carries that pad's error the same way. From that error alone, the smoothed apogee's 90% interval would
  reach only about 95% as far. So on a low flight it can just miss the true height on an RRC3 armed at 100 ft (30 m) whose file starts almost on the pad.
  A log's own pad can be off too, where the track rests at two levels before the climb, and its standard error holds that as well.
- **The barometer's noise** comes from the flight's own scatter past apogee.
- **Nothing is held still.** The height, speed and acceleration start with wide priors, HPR Sim's
  choices: 100 m (328 ft), 100 m/s (328 ft/s) and about 30 g. Priors that wide would take a bad sample as
  the truth. So for the first second, or the first ten samples if that is longer, each sample fused
  is the median of the five about it, and the first two aren't weighed. How far one or two bad
  samples may move the readings' zero is in the pad's error, or the readings are withheld
  ([a log's first samples](log-readings.md#a-logs-first-samples)).
- **The accelerometer is set aside** if it has too little of the pad to take its level from.

To test this, each synthetic flight's log is cut at liftoff and smoothed again. One that already
starts later is left as it is. The cut keeps the logger's own zero, which is the pad's on every
barometer but the RRC3's, so only an RRC3's log tests the error in a zero. On the [report][launch]'s sets A and B, every cell
holds, overall and per logger (the command fails otherwise): 95.9% to 99.9% of truths lie inside the
90% intervals overall. Real logs have no such truth ([evidence row G33](../evidence.md#g33)). Their
smoothed apogee falls outside the reading's bound on 17 of the 447 on an assumed pad and 14 of the
147 on their own. A log's own pad doesn't prevent it
([an open issue](https://github.com/nrdptel/fusionspace-eridanus/issues/1073)). The card then says
so, and the reading is the one to go by.

[launch]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md#logs-written-from-launch
[survey]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/log-import.md#the-smoother

## The health card

A barometer-only log from the tuning set, as the report prints it:

```text,wrap
pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
barometer: 5501 samples, 5499 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.713; largest test ratio 0.647 at 141 s, Mach 0.01
barometer de-weighted: charge 28.1–30.1 s
pass back: every step smoothed
```

Each sample is fused into the estimate, rejected at the gate, or not weighed. A GNSS fix isn't
weighed before it is trusted, nor an accelerometer sample that is clipped or past apogee, nor a barometer's first two on an assumed pad. A reset is a sensor taken back after a second of rejections. The test ratio is
a sample's squared miss over five standard deviations squared. Above 1, the sample is rejected.
The mean NIS (normalized innovation squared) is the squared miss over its variance. It is near 1
when a sensor's noise is what the smoother takes it to be. Below 1, the smoother takes the sensor as
noisier than it was, which isn't a fault. The
last line says whether the pass back solved every step.

Three lines appear only when they apply: `pad assumed`, `accelerometer set aside`, and
`smoothed apogee ... past the reading's bound: go by the reading`.

On a log that ends on the climb, the smoothed apogee is a [floor](../glossary.md#floor) with no
interval, as the reading's is: the track's highest point is only where the log stopped, not the
rocket's peak. That holds where the reading's apogee is withheld too.

## Sources

The filter and the pass back are the textbook ones (Särkkä and Svensson, *Bayesian Filtering and
Smoothing*, 2nd edition, 2023). The sensors' errors come from the [sensor noise note][noise]. The
port's error near Mach 1 comes from the [Mach error note][mach], and the GNSS receiver's lag from
the [GNSS note][gnss]. The rest are HPR Sim's choices, recorded in
[ADR-300, the smoother and its check][adr-300].

[noise]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/altimeter-sensor-noise.md
[mach]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/altimeter-mach-error.md
[gnss]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/gnss-in-boost.md
[truth]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/smoother-truth-flights.md
[adr-300]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0300-the-smoother-and-its-check.md
[report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md#the-smoother-against-the-truth
[mutation]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/synthetic-flights.md#trusting-the-gnss-receiver-from-liftoff
[adr-365]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0365-a-smoothed-track-past-earths-escape-speed-is-withheld-as-diverged.md
