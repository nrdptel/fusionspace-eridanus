# ADR-419: M10.2b19, the synthetic logs' and the receiver's warnings (2026-12-11)

- **Status:** accepted; meets [M10.2b19][m10-2b19] ([ADR-418][adr-418] decision 1); changes no sort, tolerance, reference, reading, bound or interval
- **Summary:** Seven issues say where the synthetic flights the analyzer's bounds and intervals were judged on differ from real logs, or that no real flight has checked them. Each now prints a warning by number wherever HPR Sim prints a number it bears on and the log shows its condition: on the readings, on the smoothed track, and on the fit. The readings keep how long the log holds before liftoff and the format it was read as, so a short pad and a logger's family can be told. The apogee's height and its interval become two parts, so the fit, which prints the height without its interval, doesn't carry the intervals' warnings.

[m10-2b19]: ../decisions-and-roadmap.md#m10-2b19
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-418]: 0418-m10-2b12-in-three-and-the-accelerometers-warnings.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[readings]: ../physics/log-readings.md#warnings-that-name-an-issue
[smoother]: ../physics/smoother.md#its-warnings
[fit]: ../physics/flight-fit.md#its-warnings
[i717]: https://github.com/nrdptel/fusionspace-eridanus/issues/717
[i725]: https://github.com/nrdptel/fusionspace-eridanus/issues/725
[i875]: https://github.com/nrdptel/fusionspace-eridanus/issues/875
[i876]: https://github.com/nrdptel/fusionspace-eridanus/issues/876
[i958]: https://github.com/nrdptel/fusionspace-eridanus/issues/958
[i981]: https://github.com/nrdptel/fusionspace-eridanus/issues/981
[i1052]: https://github.com/nrdptel/fusionspace-eridanus/issues/1052
[i1299]: https://github.com/nrdptel/fusionspace-eridanus/issues/1299

**Context.** [ADR-418][adr-418] gave M10.2b19 seven issues: [#717][i717], [#725][i725],
[#875][i875], [#876][i876], [#958][i958], [#1052][i1052] and [#1299][i1299]. Its *done when* is
[ADR-414][adr-414] decision 1's rule over them: each meets one of three outcomes, and the warned
ones are marked in [the record][record], with [its note][note]'s counts following. The outcome
taken here for all seven is a warning naming the issue wherever HPR Sim prints the number it bears
on, with tests on both sides of each condition. None was fixed, and none has evidence of a safe
sign.

Their numbers print in three places. The readings print in `hpr analyze`, in `hpr compare`'s rows,
in `hpr fit` (liftoff and the apogee, with their bounds) and in Python's `readings()`. The smoothed
track prints in `hpr analyze` (its apogee), in `hpr compare` (its speeds) and in Python's
`smoothed()`. The fit's own intervals print in `hpr fit` and Python's `fit`.

**Decision.**

1. **Each warns where it reaches, on the condition the log shows.** The readings' warnings are
   `ReadingsIssue` variants, the smoother's `SmootherIssue` and the fit's `FitIssue`, as
   M10.2b10 and M10.2b11 built them; [the readings][readings], [the smoother][smoother] and
   [the fit][fit] pages give each condition.

   | issue | readings | smoothed track | fit |
   |---|---|---|---|
   | #717 | none: no reading comes off a receiver's altitude | a track that fuses a receiver it trusts | none: a log of a receiver alone has no apogee to fit |
   | #725 | every interval and lower end | every track | every fit |
   | #875 | none: the issue's coast error doesn't change which sample is the boost's top or the coast's least | a track that may be a Blue Raven's, fuses its accelerometer and reaches 227.7 m/s | none: the fit's heights are the height track's alone |
   | #876 | a pad under 2 s, or none read: every reading but the canopies' rates | the same pad, carried onto the track | through the readings', on liftoff and the apogee |
   | #958 | every interval and lower end off a barometric track | a track that fuses a barometer | a barometer's heights, however `--height-reads` takes them |
   | #1052 | the intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate | none: [#981][i981] is the smoother's own row and warns on every track | none: the fit prints no reading's interval |
   | #1299 | the intervals off the barometer of a log that may be a Blue Raven's; an Eggtimer's from the apogee down | a track that may be a Blue Raven's or an Eggtimer's | a barometer's heights from a log that may be a Blue Raven's |

2. **Where each doesn't reach.** The readings withhold an apogee off a GNSS receiver's altitude,
   and the fit refuses a log whose apogee is withheld, so #717 reaches neither. #875's evidence is
   an error the issue fits, on one flight, as a gain about 3% low on the coast's deceleration plus
   a 23 mg offset. The readings' top acceleration is the boost's highest reading, before the
   coast. Burnout is read next to the least reading after the trace falls below zero, and a
   positive gain and an offset don't change which sample is least. The fit's heights come from
   the height track alone (`LogFit::readings.height_track`), from a second before liftoff to
   apogee, so the accelerometer, and an Eggtimer's descent at 2 Hz, never enter it.

3. **What the readings keep now.** `Readings::pad_s` is the time from the first sample the
   readings keep to liftoff's earliest time, its time less its bound, and `Smoothed::pad_s`
   carries it, so the track and the readings warn of one pad. `Readings::log_format`,
   `Smoothed::log_format` and `LogFit::log_format` give the format the log was read as. All five
   are `serde(default)`, so a saved record without them still reads. `LogFormat::family` places
   every format by an exhaustive match, so a format added later has to be placed:
   `may_be_blue_raven` and `may_be_eggtimer` read it.

4. **The cautious side of each line.**
   - The pad is measured to liftoff's earliest time, so a pad that may be under 2 s warns. A log
     with no liftoff read, or a pad that isn't a number, warns.
   - The 2 s is `SYNTHETIC_PAD_S`. The synthetic logger draws its pad from it, so the line and
     the draw can't part.
   - A format that can't show its logger (a table read by its header or a mapping, records read
     by a layout, a console capture, a Featherweight summary) warns as a Blue Raven's for #875
     and #1299, and so does a record with no format, saved before it was kept.
   - The fit's #958 and #1299 take the height track's sensor as well as how `--height-reads`
     takes it: a barometer's heights read as a height climbed are still its samples.
   - #875's line is the vertical speed, all the smoother keeps: the readings' transonic cut,
     227.7 m/s, Mach 0.8 in the coldest air the readings allow (201.65 K). Mach 1 there is
     284.7 m/s, so a climb past it within 36° of the vertical crosses the line, and in warmer
     air one further off. A speed that isn't a number counts as fast.
   - #717 warns on any receiver the smoother trusts, at whatever moment, since no lag in a boost
     has been measured.

5. **The apogee's height and its interval split.** `Part::ApogeeHeightInterval` joins the parts.
   Every issue that bore on `apogee_height` bears on it too. `hpr compare`'s rows print the
   apogee's interval and take it; the fit prints the height with its bound alone and doesn't.

6. **The record follows.** [The record][record] marks the seven `warned`, each naming the
   variants that warn. [The note][note] counts 57 of 147 warned by name and 90 not.

**Alternatives considered.**

- **The pad to liftoff's own time.** Rejected: a pad within its bound of 2 s may be shorter than
  any synthetic log's, the flattering side for #876.
- **#875 on the speed along the path.** Rejected: the smoother keeps no angle to turn a vertical
  speed into one.
- **#875 on burnout and the top acceleration.** Rejected by decision 2: the error the issue
  measures moves neither.
- **#1052 on the smoother's intervals.** Rejected: its evidence-register row is the readings'.
  The smoother's has its own, [#981][i981], which already warns on every track.
- **#717 on the readings' withheld GNSS apogee.** Rejected: nothing prints a number from it, and
  the reason the readings give names the receiver's lag.

**Consequences.** M10.2b19 is met. A log now warns of more issues: every reading with an interval
carries #725, the seven height-track intervals #1052, every barometer's intervals #958, a table
read by a mapping #1299, and every smoothed track #725. The JSON documents
gain `apogee_height_interval` in `bears_on` and the new issues in `reading_issues`,
`smoother.issues`, `speed_issues` and `fit_issues`. Python's readings gain `pad_s` and
`log_format`. The library gains `LogFormat::family` and `Source::is_barometric`. No reading, bound or interval changes. M10.2b20 is next under
[ADR-418][adr-418].
