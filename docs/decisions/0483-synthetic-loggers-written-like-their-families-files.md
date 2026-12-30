# ADR-483: Synthetic loggers written like their families' files (2026-12-23)

- **Status:** accepted; amends [ADR-280][adr-280] §3 (the logger table, the pulse, the clock), [ADR-281][adr-281]'s consequence on a charge's transient and [ADR-300][adr-300] item 11 (what the smoother's check asks), [ADR-316][adr-316] (the heights a fit reads) and [ADR-368][adr-368] (its gap's count); closes [#1301][i1301], [#1299][i1299], [#876][i876] and [#761][i761], whose warnings leave the readings, the smoother and the fit
- **Summary:** each synthetic logger writes at its family's own rates and starts its file where that family's real files start; a charge's gas dips the height as public logs show; an RRC3's log starts a second before 300 ft and counts its heights from there, as the readings now expect; the MS5607's 0.25% gain stays, now as a stated margin; the 90% intervals are fitted and judged again on the sets as they now are, the fit's after it stopped reading a charge's pressure for a height

[adr-280]: 0280-m7-2-in-seven-the-synthetic-flights-first.md
[adr-281]: 0281-readings-on-every-logger.md
[adr-257]: 0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
[adr-300]: 0300-the-smoother-and-its-check.md
[adr-316]: 0316-m7-3b-the-least-squares-fit.md
[adr-368]: 0368-the-fits-drag-interval-fails-set-bs-test-on-the-default-flight-recorded.md
[adr-382]: 0382-the-fits-wind-scan-on-a-log-with-a-track.md
[adr-461]: 0461-a-stopped-sensor-and-a-slowing-log.md
[adr-463]: 0463-an-rrc3s-pad-lies-below-its-files-first-row.md
[page]: ../physics/synthetic-flights.md
[clock]: ../physics/synthetic-flights.md#the-clock-and-the-files-start
[charge]: ../physics/synthetic-flights.md#a-charge
[noise]: ../research/altimeter-sensor-noise.md
[smoothing]: ../research/altimeter-smoothing-methods.md
[gaps]: ../research/where-a-logger-file-starts.md
[dip]: ../research/ejection-dip-cause.md
[anomalous]: ../research/anomalous-public-flights.md
[i725]: https://github.com/nrdptel/fusionspace-eridanus/issues/725
[i761]: https://github.com/nrdptel/fusionspace-eridanus/issues/761
[i762]: https://github.com/nrdptel/fusionspace-eridanus/issues/762
[i876]: https://github.com/nrdptel/fusionspace-eridanus/issues/876
[i1108]: https://github.com/nrdptel/fusionspace-eridanus/issues/1108
[i1299]: https://github.com/nrdptel/fusionspace-eridanus/issues/1299
[i1301]: https://github.com/nrdptel/fusionspace-eridanus/issues/1301

**Context.** The bounds and 90% intervals of every flight-log reading are held on synthetic logs, so they are
only as good as those logs are like real ones. [ADR-280][adr-280] fixed the loggers' ranges before any interval
existed, and said that changing one takes a record and a new census. Four things in them were wrong or undecided:

- **The rates ([#1299][i1299]).** The profile like a Blue Raven wrote its barometer at 500 Hz. The real one logs it at
  50 Hz, and only its accelerometers and gyros at 500 Hz. The profile like an Eggtimer wrote its descent at 20 Hz, where the
  maker's default after apogee is 2 Hz ([the smoothing note][smoothing] §2). Both gave the readings and the smoother ten
  times the samples a user's file has.
- **The start ([#876][i876]).** Every log began 2 to 10 s before liftoff. Of the families here only a GNSS tracker does.
  The rest write from the launch they detect, a second or two of pad at most ([where a file starts][gaps] §1). A long pad
  gives a good zero and a clean liftoff, so readings held on it could state bounds that real files miss: the
  flattering side.
- **A charge ([#761][i761]).** Each charge punched one shape of pulse, from one public log, scaled by 0 to 2. Public
  StratoLogger logs show something else as well, larger and shorter: gas from the charge raising the bay's pressure for one or two
  samples ([the ejection dip note][dip]). And no log carried the largest transients seen.
- **The gain ([#1301][i1301]).** An MS5607's ±1.0 mbar after a zero was read as a gain of ±0.25%, over a 400 mbar span
  the datasheet doesn't give. Its span is 800 mbar.

**Decision.**

1. **Rates.** The 500 Hz IMU profile writes its barometer at 50 Hz and its accelerometer at 500 Hz, each on its own
   clock. The Eggtimer profile writes 20 Hz to apogee and 2 Hz after it. The others were right.
2. **The file's start.** The logger still runs for 2 to 10 s on the pad and takes its zero from all of it. Its file keeps only
   the end of that, a span drawn evenly between the 10% and 90% points measured on the project's sample files of its
   family. A negative span starts after liftoff:

   | Profile | Pad kept, s | Files | Their median, s |
   |---|---|--:|--:|
   | PerfectFlite | −0.2 to 0.5 | 157 | 0.11 |
   | Eggtimer | −0.75 to 0.4 | 39 | −0.27 |
   | AltOS | −0.4 to 0.3 | 33 | 0.11 |
   | 500 Hz IMU | 1.65 to 1.9 | 38 | 1.80 |
   | GNSS tracker | all 2 to 10 | none | none |
   | RRC3 | by its own rule, item 3 | 50 | see item 3 |

   Liftoff there is where a line through the square root of the heights from 5 to 60 m (16 to 197 ft) reaches the pad, as
   under a steady acceleration from rest. Files whose line gave an acceleration outside 15 to 600 m/s² are left out.
   The same measure puts the Blue Raven's start 1.80 s before liftoff. Those files' own clock starts 1.90 to 1.98 s before the liftoff
   they detect, which comes about 0.12 s after the accelerometer first moves, so a middle start is good to about 0.05 s and one file's to
   about 0.3 s. One file in ten starts later than any drawn, by up to 0.85 s after liftoff on a PerfectFlite, 0.75 s on an AltOS and
   1.22 s on an Eggtimer. The AltOS files are two groups, 23 that start before liftoff and 10 after, with few between; the draw is even.
3. **An RRC3's file starts in the climb, and its heights count from there.** [ADR-463][adr-463] has the maker's rule and what the 51 sample files show of it, and the
   readings place the pad by it. The simulated RRC3 wrote every log from a long pad, so no bound or interval had met that rule. Now its file starts 20 samples up to the one that passes 300 ft
   and counts its heights from its first. So every one is read on a pad placed, with that rule's error in its bounds, and its liftoff and flight time are withheld by name. It is drawn armed at 300 ft
   alone, as the altimeter ships: ADR-463's own test flies 200 and 100 ft.
4. **A charge's gas.** The first charge raises the bay's pressure on 7 flights in 10, by 0.2 to 3.4 kPa; each later one on 7 in
   15, by 0.3 to 1.2 kPa; for 0.05 to 0.10 s, one or two samples at 20 Hz ([the dip note][dip] §5). Those are counts of 10 and 15, so the two shares could be
   35 to 93% and 21 to 73%. The later charges counted are mains; 6 backup charges fired 1 to 2 s after a first dipped none. It adds to the pulse, which stays as it was. It is drawn
   once per flight for the first charge and once for the rest.
5. **Three larger transients are held, not drawn.** On every tuning flight with a barometer and a charge, the readings are also held on
   its own log with, at the first charge: an 18.5 kPa dip for 0.1 s; 70 m (230 ft) peak to peak at 2 Hz for a second; and 821 m
   (2,694 ft) up in 1.1 s from 1.6 s after ([the page][charge] has each one's source). A reading given holds its bound there, or it is withheld
   by name. The 90% intervals aren't fitted on them: each was seen once, so none has a rate to draw it at.
   On the 35 Eggtimer-like flights that carry the swing, the log writes 2 samples a second after apogee, so a running median over a fixed count of samples spans 3 s there, and the
   swing came through it too slow for the two checks of a disturbed top: it broke a bound on 21 of them. [ADR-461][adr-461] item 6 since reads such a top at the log's rate there, and with it those two checks withhold
   the swing on all 153 flights by themselves. But a slower or smaller swing still passes them, and nothing in them says that a top is the coast's. So there is a third check, where a log slows down by its top. On the tuning
   set it changes no reading; the tests of a swing among slow samples (`tests/slow_top.rs`) fail without it. From a height and a climb at $v$ a coast ends within
   $v/g$ and no more than $v^2/(2g)$ higher, as gravity and drag both slow it. The samples before the log slows say so to within the noise. How far a top is past that goes in the apogee's bounds, as what a gap could hide does, and where it is more than the height's
   bound, or 4 s, the top is withheld. A top too high for the coast can also come before its end, and then the time's bound reaches that end. A form that withheld every such top would cost 15 AltOS and Eggtimer sample files their apogee. Those tops stand 4 to 31 m (13 to 102 ft) above the most the coast allows
   and come 1.0 s after its end in the middle, 1.5 s at most. Why they come late isn't known, but they don't look like a swing. Each rate read from such a top has its bound
   widened alike or is withheld, and where the leg from it can't be read, no main's opening is given: the fall may be the disturbance's. A top speed read after the coast could have ended, or by where
   the log slows, is the disturbance's too, and is withheld.
   A first form of it, that the samples may not climb faster into the top than just before, was dropped: a swing up at one speed passes it. It is asked only of a log that slows
   as its coast ends, within 4 s of the end $v/g$ gives: one that loses rows sooner may have a stage still to light, which would cost an honest apogee. On such a log a swing can still pass. Drag ends a coast before
   $v/g$, so the check is held only where a log slows within about 1 s of its top. On invented flights with drag, all 586 apogees given held there, and where the log slowed 1.5 to 3.5 s before the top, 210 of 1,091 didn't
   ([#2276](https://github.com/nrdptel/fusionspace-eridanus/issues/2276)). Main had no such check. And on any log, both canopies are withheld as `track_gap` where a sensor stood still through the top and then falls
   fast for only a moment, as that fall may be a disturbance's end.
6. **The gain stays ±0.25%, as a margin.** Over the datasheet's 800 mbar its ±1.0 mbar at 0 to 50 °C is ±0.125%, and its
   ±2.5 mbar at −20 to 85 °C is ±0.3125% ([the noise note][noise] §2). The gain lies between, twice the first. The fit's barometer
   scale and the readings' bounds take the same figure. A test holds it between the two rows. It is a margin where the error grows with the
   change. The sheet allows ±1.0 mbar at any change, and under about 4 km (2.5 mi) of climb that whole ±1.0 mbar would be more than this gain.
7. **The seeds and every other draw stay,** but for the smoother's moment (11). What is new is drawn after all the rest, so each flight and its logger's terms are the ones they
   were. Its noise is too, but on the barometers whose rates changed. The AltOS-like accelerometer has its own reading on the pad taken out, as AltOS writes it: about 0 at
   rest. Cut near liftoff with gravity left in, one flight in four's file no longer said which way up it reads, and its top acceleration was lost; 3 of the 34 sample files with one are. The calibration set fits the intervals' shares again, and sets A and B judge them once.
8. **Two loggers that may both hold a liftoff.** The clock offset between two logs is counted on the flights whose two loggers' files may
   hold one, the first 1,000 or 2,000 of each set: not an RRC3's or a tracker's. The choice is by family and never by what a log says.
   About two in five of the files with a barometer now start too late for their liftoff to be read, so the flights as drawn would leave too few offsets for the test to
   fail an interval narrowed to 0.8 of its width. The staged set still draws every logger. The shares are fitted, and the test and its probes made, on the offsets
   whose interval is those shares alone. Over a quarter of the calibration set's now have a wider one, for a pad that drifted, a gap by liftoff or a log's first samples, and few truths miss
   those: with them in, the interval narrowed to 0.8 passed on both sets. They must miss no more than they state.
9. **The top acceleration's interval is fitted, and tested, on the AltOS-like logs alone.** Two parts give one: AltOS's, whose scale is off by up to 10%, and the
   500 Hz IMU's, by up to 3%, under one bound. Fitted on both, the interval held every truth on the second and fewer than it states on the first
   ([#1070](https://github.com/nrdptel/fusionspace-eridanus/issues/1070)): 151 of 185 on set A before this record. These logs would have made that worse. An AltOS file that starts in the thrust reads its top as
   a floor, with no interval, so the IMU's share of the readings grew, the interval narrowed, and it held 67 of 88 and 59 of 90. That is the flattering side for a load. Fitted on the first part, it holds what it states there and more on the
   second, and `cargo xtask synthetic` fails if more of the second's truths miss than it states. A part further off than AltOS's isn't covered, and the warning says so. A pair for each part would serve the second better; the reader would have to know the part on every format, so that stays with #1070.
10. **A probe needs the readings to fail.** [ADR-257][adr-257] asks each interval narrowed to 0.8, widened to 1.25 or shifted to fail its test. For normal errors the narrowed one holds 81.2%, and on 400 readings
   the band on the share inside leaves that out 96 times in 100, on 300 only 88. A set that compares fewer than 400 of a reading judges its probes on the two sets together, as ADR-409 does for the readings corrected for the
   day's air. The widened one fails 92 times in 100 on 400. That is the top speed, the top acceleration, burnout, the drogue's rate and the main's opening. The top acceleration compares only 178 on both
   sets, where a narrowed interval fails 59 times in 100 and a widened one 29: both failed, but on so few that says little. More AltOS flights would settle it. The intervals' own test stays on each set alone. Without this, the top acceleration's narrowed interval comes out as passing on set A.
11. **The smoother is asked only what a file holds.** [ADR-300][adr-300] item 11 compares each smoothed log with the truth at burnout, the top speed, apogee and one moment drawn from liftoff to
   landing. It fails on a log withheld for any reason but having no barometer. Files now start late, so two things change. A file that starts too late for a liftoff to be read gives no track, and is
   counted by that name: 29 logs in the tuning set, 137 in set A and 94 in set B. And the moment is drawn from the file's first sample where that comes after liftoff. The random number stays,
   so a file that starts by liftoff keeps its moment. Drawn from liftoff, the moment fell before the first sample of 1 file in the tuning set and 2 in each of A and B. There is no track there to show
   a user, and each counted as a miss on both sides. A track that starts later than its file still misses. The drawn moment's misses on height, below and above the interval, went from 2 and 1 to 1 and 0
   on the tuning set, 14 and 3 to 12 and 1 on set A, and 12 and 4 to 10 and 2 on set B. Every cell held both ways.
12. **The fit stops before the charge.** [ADR-316][adr-316] has the fit read heights up to the reader's apogee, as a median every quarter second. The charge
   fires at the top, and the reader's apogee may lie just past it. So the last bin, a part of one, could hold little but the bay's pressure and read hundreds of meters low. Six flights fitted so badly that the fit
   refused them, which no log with a barometer may do by `cargo xtask fit`'s own rule. Milder ones pulled the drag. In a barometer's window that ends at apogee, the fit now looks at the bins of the last second, about as far past the flight's apogee as the reader's may
   lie. It leaves out the first that stands more than 2 m under the one before it, and any after. A rocket at its top falls at most 0.3 m in a bin, so nothing of the climb looks so. A window that ends in the climb, as the
   boost's does, and a receiver's heights are read as they were.

**Measured.** `cargo xtask synthetic` and `cargo xtask two-logs`, whose reports are in `validation/reports/`.

- **The bounds.** On the tuning set's 200 flights no reading misses its bound, the three large transients' logs with them. An 821 m swing's top is withheld as `disturbed_top` on all 153 logs that carry it, a 2 Hz ring's on 88. The other 65, and all 153 with an 18.5 kPa dip, give an apogee within its bound.
- **The intervals.** Each of the 12 readings' passes on set A and on set B, and every probe fails, the small sets' on the two together. The shares that moved most are the landing's, the
  flight time's and the top acceleration's, by up to 0.054 of a bound, and the apogee time's low one, by 0.043. The others moved by 0.02 or less, and those corrected for the day's air by 0.025 or less.
- **One logger's flight time.** The interval is fitted over every logger, and on the Eggtimer-like logs it now holds 41 of 63 truths on A and 46 of 83 on B, where 166 of 181 and 159 of 169 were before: few of
  their files hold a liftoff, and a truth it misses lies below it. The reading's warning says it leans by logger ([#1062](https://github.com/nrdptel/fusionspace-eridanus/issues/1062)), and the page gives the counts.
- **The top acceleration.** Its interval holds 82 of 88 truths on A and 78 of 90 on B on the AltOS-like logs, and all 353 on the IMU's.
- **Two logs.** All 1,138 offsets given on the two sets lie within their bound. The interval made of the shares alone holds 372 of 410 and 408 of 441; the wider ones 155 of 158 and 128 of 129.
- **The fit.** Item 12 ends 147 of the 2,000 logs counted on the two sets a bin sooner, never two. On 132 the first charge reached the bay, a median of 76 m and at most 458 m under the bin before; on 15 a last bin
  of a sample or two was noise, at most 7.1 m. Now every log with nothing to fit is a receiver's alone again, 216 of the first 1,216 flights of set A and 193 of the first 1,193 of set B, and the largest residual is 1.93% of its heights' spread,
  where it was 20.3%. By least squares nine of the ten tests pass and every probe fails. Set B's drag still fails on its lower tail alone, 76 truths below where 74 pass, so [ADR-368][adr-368]'s gap stays on the list,
  from 79 to 76. With the calibration set's shares as they stood before item 12 it read 74, which would have passed; the shares are the calibration set's and not a choice, so the 76 stands.
  The two sets have been read more than once now. The Bayesian option passes 5 of its 10 where it passed 7: set B's two winds and set A's impulse fail, and set B's impulse passes.
  The slice's fits of a track that say a second wind past the scan's reach are 1 of 187, and it is wrong, where [ADR-382][adr-382] counted 2 of 195, both wrong.
  On the public flights item 12 moves one whole-log fit, Prometheus's: its drag scale from 1.045 to 1.046.

**Rejected.**

- **±0.125% for the gain,** the 0 to 50 °C row on its own span. A bay in the sun or on a winter field leaves that span, and the
  sheet doesn't say that the error grows in proportion to the change. A smaller gain narrows the bounds and the fit's prior: the flattering side.
- **A pad of 0.3 to 2 s for every family,** as [#876][i876] first put it. The sample files say most start within half a second of
  liftoff, either way.
- **Zeroing every family's heights on the file's own first samples.** Only the RRC3's does. PerfectFlite's and Eggtimer's files that start in the climb
  still read heights above the pad.
- **A span drawn for the RRC3 as for the others.** The line through its heights takes their zero for the pad, so it puts liftoff too late:
  0.23 s before the file at the median, and 0.65 s with the landing for the pad. The maker's rule needs no line.
- **Drawing the three large transients.** One flight each gives no rate.

**Consequences.**

- **An RRC3's raw `.rff` isn't placed so yet.** It holds the same samples as pressures, with no zero, so nothing places its pad, and its heights are
  withheld on all 6 of the sample downloads, as they were ([ADR-463][adr-463]).
- **A drift track needs a fix from before liftoff.** A fit measured it from the first fix where there was none, up to 10 s into the climb, and the missed drift
  went into the fitted wind. Such a log is now read as one of height alone, and the wind's shares are fitted on the logs that hold one.
- **What a file can't show is counted by name.** The censuses take these as the reader's own rule and not as a reading lost, each told by the file and its logger, but an RRC3's top speed by the speeds it fits, and none by how far
  a reading is off: a liftoff or flight time withheld as `short_pad` where a file keeps less than three rows of the pad, and on every RRC3's; an RRC3's top speed or burnout withheld so, as its
  file may start past the fastest of the climb; a canopy's rate or the main's opening where a logger writes under the 4 samples a second a one-second fit takes, as an Eggtimer does; a top acceleration read as a
  floor with no lower end, where a file keeps under one row of the pad, as over half the AltOS-like ones do; an RRC3's landing, and the rates read to it, where its file doesn't end within the pad's own error of the pad placed ([ADR-463][adr-463], item 5); and a track the smoother can't start.
  The census report counts each by logger. Every simulated file ends on the ground, so the census also fails if more than 1 in 100 of a set's RRC3 files lose their landing so.
- **An Eggtimer's top speed is judged by its climb.** The reader asked the whole log's median interval, and most of a long flight's samples are its descent's, 0.5 s apart. So it withheld the top speed on 197 of
  the 670 Eggtimer-like flights, though the climb was sampled at 20 a second. It now asks the climb's own.
- **The boost cut's dip test is pinned again.** It pins counts of these logs, and [the cut](../physics/flight-fit.md)'s rule doesn't change. With all their pad, 1,794 dipped logs have a fall the cut must pass
  where 1,801 had, and 1,236 are cut at the sample the flight without its dip is, where 1,240 were: 68.9% both times. So that floor goes from 1,240 to 1,236 and the ceiling on refusals from 90 to 89. The logs
  as their files start have pins of their own: of 1,587, 1,337 are cut, 1,029 of them at that sample, and none in the burn.
- **Four warnings go:** `ReadingsIssue::{ChargeTransient, ShorterPad, SyntheticRates, GainBand}`, `SmootherIssue::{ShorterPad,
  SyntheticRates}` and `FitIssue::SyntheticRates`, with `SYNTHETIC_PAD_S`. A saved comparison or track that names one still loads, without it.
- **One limit isn't closed, and the page keeps it.** A transient that climbs into the top no faster than a coast, at most 16.42 m
  (53.9 ft) in its last second at 20 Hz on a PerfectFlite, or that stands across a hole longer than 1 s
  ([#762][i762]), still reads as the apogee. No sample or public log shows one.
- **What is still unlike a real log** is the noise as a whole ([#725][i725]).
- **[#1108][i1108] stays open.** Set B's drag still fails by two, and a fit that misses its heights by 1 m or more still holds fewer truths than it states: the drag's 542 of 661.
