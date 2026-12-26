# ADR-461: A stopped sensor counts as a gap, and a slowing log is read at its rate there (2026-12-24)

- **Status:** accepted; amended 2026-12-26 (below: a sensor that stops on the way down); widens bounds, makes some apogees floors and withholds some readings that were given; loosens no tolerance and edits no reference
- **Summary:** `hpr analyze` could read an apogee far too low, past its own bound, with nothing said. A barometer at the end of its range, or stuck, gives whole samples of one height, and they read as the top of the flight. Such a stay now counts as a gap in the log. A logger that writes fewer samples by the top had its top smoothed over seconds. It is now smoothed at the rate it samples there.

[stuck]: ../physics/log-readings.md#a-sensor-that-stays-at-one-height
[slows]: ../physics/log-readings.md#a-log-that-slows-before-its-top
[adr-457]: 0457-a-gap-in-a-flight-log-goes-in-the-bound.md

**Context.** Each reading of a flight log states a bound its error stays within.
[ADR-457][adr-457] put samples lost in that bound. Two faults leave every sample in the log and still read the
apogee low, the flattering side for a waiver: a sensor that stops
([#2205](https://github.com/nrdptel/fusionspace-eridanus/issues/2205)), and a log that slows down before its top
([#2204](https://github.com/nrdptel/fusionspace-eridanus/issues/2204)). Both were found on invented flights.

**Decision.**

1. **A sensor that stays at one height counts as a gap.** A flight stays within a step and
   1 m (3.3 ft) of its top no longer than a coast's last stretch and a slow canopy's first take
   ([the rule][stuck]). At a height the track then jumps up from, it stays no longer than it climbs and falls there.
   What the rocket could have climbed in a longer stay goes in the bound. Past half the bound, the apogee is
   withheld as `track_gap`, as the smoother takes those heights for the rocket's own.
   A canopy's rate from apogee takes the stay in its bound too, or is withheld.
2. **A stay to the log's end makes the apogee a floor.** The rocket went at least that high.
3. **A log that doesn't state its step is read twice.** The rule needs the step. One reading takes the smallest gap
   between two heights for it, the other the largest step that all the heights lie on. What either withholds is withheld, the
   wider bound stands, and two different top speeds are withheld. Each reading finds stays the other misses.
4. **A log that holds none of its climb gives no apogee.** Such is a logger that repeats the pad's height until after the top. So
   too is one whose track jumps to its top sooner than 0.6 of the time a coast without drag takes.
5. **The top speed and liftoff follow.** No top speed is given beside a stay that may hide a faster climb. A track that leaves the
   pad faster than a rocket at 100 g could gives neither liftoff nor a top speed. After a slower jump, liftoff's bound
   reaches back by the longest climb there.
6. **A log that slows before its top is read at its rate there.** The running median takes a count of samples, set by the
   whole log's rate, and so spanned seconds at the top. About the top the count now comes from the interval there. What the
   median can still lose goes in the bound and the intervals ([the rule][slows]).

**Rejected.**

- **Withholding every log that slows.** It holds the bounds too, but it loses flights whose tops read well at the rate there.
- **Asking a log with samples lost at the pad whether it holds none of its climb,** by the one-sample rule. The coast's time is asked instead.
- **Telling a stuck sensor from a rocket held up by rising air.** The track can't.

**Consequences.** A light rocket that hangs in rising air, or comes down slower than 3 m/s (9.8 ft/s), can lose a sound
apogee, or get a wider bound. So can a low flight sampled once a second or slower. That is the safe side. Of the sample
logs' 1,058 records, 574 now give an apogee, where 590 did. Liftoff is given from 533, where it was from 549, and a top speed from 346, where it
was from 353. The logs have no truth beside them, so how many of those readings were sound isn't known. Five of the 90%
intervals' ends were fitted again, as the bounds moved: by 0.003 of a bound or less. Some stays still pass: short ones, ones hidden in noise, and ones in slow
logs. The page names them ([what it leaves out][stuck]). No JSON field or reason is
added. The fit's report, `validation/reports/fit-intervals.md`, was written before these rules. It has been written again since, and no
count changed. For logs of noise alone, ±1,000 m (3,281 ft) of it put through the log reader, the smallest residual rose from 0.995 to 1 ([#2216](https://github.com/nrdptel/fusionspace-eridanus/issues/2216)).

**Amended 2026-12-26 ([#2217](https://github.com/nrdptel/fusionspace-eridanus/issues/2217)): a sensor that stops on the way down.**
Decision 1 looked for a stay before the top and about it. One in the descent still read as a canopy. On an invented
flight, the main read 16.0 m/s (52 ft/s) within 1.3 m/s (4.3 ft/s), of a true 6.0 m/s (20 ft/s). With another stop its opening read 400 m (1,312 ft)
too high. Such a stay now counts as a gap for the two canopies ([the rule][down]). It must last longer than a
canopy could hold the rocket at one height, and end in a drop that no fall from rest makes by the next sample, or in lost samples and a drop. The second tells a stopped sensor from
a rocket that hung in a tree. The canopies are then read as if its samples were lost, by the rules ADR-457 set for that. The clock
ran on over it, so between a drogue and a main told apart it moves no rate by itself. In a descent that shows one canopy it may hide another, so it counts whole.
Looking for the stay alone, without the drop, was rejected: it withholds the rate of a rocket that hung in a tree under one canopy, though no sensor stopped. A stop too short for the rule still passes
([#2234](https://github.com/nrdptel/fusionspace-eridanus/issues/2234)). No reason or JSON field is added.

[down]: ../physics/log-readings.md#a-sensor-that-stops-on-the-way-down
