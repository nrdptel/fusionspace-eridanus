# ADR-418: M10.2b12 in three, and the accelerometer's warnings (2026-12-10)

- **Status:** accepted; splits [M10.2b12][m10-2b12] ([ADR-414][adr-414] decision 1) into M10.2b12, M10.2b19 and M10.2b20, each with its own *done when*; meets M10.2b12; changes no sort, tolerance or reference
- **Summary:** ADR-414 gave M10.2b12 seventeen issues, and their numbers print in four places: the accelerometer's readings, a Blue Raven log's events, every interval the readings and the smoother print, and the validation reports with the accuracy page that quotes them. M10.2b12 is cut in three by where they print, and the first is met here. Three issues of the accelerometer's top acceleration and burnout now print a warning by number where `hpr analyze`, `hpr compare` and Python print those readings: two on a condition the log shows, and the third on every interval and lower end. The Blue Raven reader now says that each `*_fired` event comes 1.5 s after its output first turns on, which fixes [#1180](https://github.com/nrdptel/fusionspace-eridanus/issues/1180).

[m10-2b12]: ../decisions-and-roadmap.md#m10-2b12
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-417]: 0417-m10-2b11-the-height-tracks-readings-warnings.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[page]: ../physics/log-readings.md#warnings-that-name-an-issue
[latency]: ../research/apogee-fire-latency-in-logs.md#5-blue-raven-and-blue-jay-the-column-that-trails-the-charge
[i787]: https://github.com/nrdptel/fusionspace-eridanus/issues/787
[i789]: https://github.com/nrdptel/fusionspace-eridanus/issues/789
[i1070]: https://github.com/nrdptel/fusionspace-eridanus/issues/1070
[i1180]: https://github.com/nrdptel/fusionspace-eridanus/issues/1180
[i1933]: https://github.com/nrdptel/fusionspace-eridanus/issues/1933

**Context.** [ADR-414][adr-414] gives each issue of an increment three outcomes. HPR Sim prints a
warning naming it wherever it prints the number the issue bears on, with tests on both sides of
its condition. Or a merged fix that meets the issue's own *done when* closes it. Or the record
gains a measurement or a cited source, checked by a physics review, that shows its sign is the
safe one. M10.2b12 holds seventeen: #674, #676, #717, #725, #787, #789, #875, #876, #958, #1052,
#1070, #1180, #1299, #1344, #1403, #1767 and #1774.

A survey on December 10, 2026 read each issue's text and where its number prints. It found four
places:

- **The accelerometer's readings** (3): [#787][i787], [#789][i789] and [#1070][i1070] bear on
  the top acceleration and burnout, which `hpr analyze`, `hpr compare`'s rows and Python print.
- **A Blue Raven log's events** (1): [#1180][i1180], in the reader.
- **The intervals judged on synthetic logs or on no real flight** (7): #717, #725, #875, #876,
  #958, #1052 and #1299. They bear on every interval the readings and the smoother print, on
  the smoother's fusion of a GNSS receiver, and on the fit's drag.
- **The validation reports and the accuracy page** (6): the apogee predicted from the boost
  prints only in the reports (#1767, #1774), and the real-flight figures the accuracy page
  quotes come from them (#674, #676, #1344, #1403). The record counts no warning a report
  prints yet.

M10.2b11's thirteen, all in one place, took a pull request of thirteen commits. Seventeen in four
places, two of them new kinds of surface, are more than a session holds.

**Decision.**

1. **Three increments.** Each *done when* is [ADR-414][adr-414] decision 1's rule over its own
   issues: each meets one of the three outcomes. The record marks each warned issue `warned`,
   naming what warns, and [its note][note]'s counts and lists follow (`cargo test -p xtask`).
   Each fails on the tree as it stood on December 10, 2026: no issue below was warned of by
   name, and none was fixed.

   - **M10.2b12, the accelerometer's readings and the Blue Raven's events:** #787, #789, #1070,
     #1180.
   - **M10.2b19, the synthetic logs, the GNSS receiver and the intervals' evidence:** #717,
     #725, #875, #876, #958, #1052, #1299.
   - **M10.2b20, the boost cut and the accuracy page:** #674, #676, #1344, #1403, #1767, #1774.

   They keep ADR-414's order, the analyzer's first: M10.2b19 and M10.2b20 come before M10.2b13.
   They take the ids after M10.2b18, as ADR-414's took those after M10.2b8.

2. **M10.2b12 is met with this record.** `hpr_flightdata::readings::ReadingsIssue` gains three
   variants, and [the page][page] gives each one's condition:

   - **[#787][i787] warns on burnout read off the accelerometer, and its interval.** Burnout's
     bound takes the noise of the averaged trace as the samples' noise over the square root of
     the samples averaged. Noise that runs from sample to sample keeps more of itself, so the
     bound may be too narrow. The log shows where burnout came from. Burnout from the speed's
     peak averages no accelerometer trace and gets none.
   - **[#789][i789] warns where the accelerometer's trace rises past 2 g again before apogee,
     after its running mean has fallen through zero.** The readings find the spans of the cleaned trace past 2 g from liftoff's earliest
     time to apogee, each ending where the trace's running mean next falls through zero. They
     tell a burn from a shock by whether a span holds past 2 g for 0.5 s in all. With one span
     there is nothing to tell apart. A second burn that starts before the mean falls through
     zero lies in the first's span, which is searched for the top whole. With two spans or more,
     a short second burn can be taken for a shock, and a long shock for a burn. The count is
     the accelerometer's new `spans`. A pulse the spike filter takes out is no span: the
     tests' 30 ms charge's shock gives none. The warning bears on the top acceleration and
     burnout, with their intervals and lower ends. That includes burnout from the speed's peak
     where two burns sent it there, as the issue's second misreading does.
   - **[#1070][i1070] warns on every interval and lower end of the top acceleration and
     burnout.** The issue finds the top's interval leaning by logger on the synthetic sets, and
     burnout's leaning less. Its last paragraph finds a clipped top's lower end and a burnout
     floor's lower end leaning too. So a log with no accelerometer, whose burnout is the speed's
     peak's floor, warns on that floor's lower end. That is the cautious reading of the issue,
     whose title names only the top's interval.

   An interval and a lower end are separate parts (`Part::TopAccelerationInterval` and
   `Part::TopAccelerationLowerEnd`, the same for burnout), as [ADR-417][adr-417] separated the
   apogee time's interval. `hpr compare`'s rows print the top acceleration with its interval and
   burnout with neither, so it warns of those parts alone. `hpr analyze` and Python's
   `FlightLog.readings()` print every part. `hpr fit` prints neither reading, and warns of none
   of the three.

3. **[#1180][i1180] is fixed, not warned of.** Its *done when* has three points, each met. The
   reader's module docs say that each `*_fired` event rises 1.5 s after its output first turns
   on, citing the Blue Raven guide's p15: "This event turns true 1.5 seconds after the apogee
   deployment channel first turns on", and the other channels' "similar". So the output fired
   at the event's time less 1.5 s. Each `*_fired` column that gives an event adds a note to the
   record saying so, which `hpr analyze` prints with the file's other notes. A note goes in the
   record's notes because an event has no note of its own. Two tests and the low-rate sample's
   snapshot pin the note's words. The delay is `blueraven::FIRED_DELAY_S`. In
   [the latency note][latency]'s 15 public low-rate logs whose apogee output's voltage
   collapses, it collapses 1.50 to 1.52 s before `Apo_fired` rises.

4. **The record follows.** [The record][record] marks the three `warned`, each naming the
   variant that warns, and lists [#1180][i1180] as closed by this fix. [The note][note] counts
   50 of 147 warned by name and 97 not.

**Alternatives considered.**

- **All seventeen in one increment.** Rejected: four places to print in, two of them new kinds
  of surface, are more than a session holds.
- **The evidence register's four rows together** (#674, #676, #1052, #1403). Rejected: their
  numbers print in two places, #1052's on the readings' intervals and the other three's on the
  accuracy page, so each place's code would be opened twice.
- **[#789][i789] on every top acceleration.** Rejected: a log shows how many times its trace
  rose past 2 g, and with one span no burn is told from a shock.
- **[#1070][i1070] on the accelerometer's own intervals alone.** Rejected: the issue's text
  reports a burnout floor's lower end leaning too, on one synthetic design.
- **Move each `*_fired` event 1.5 s earlier.** Rejected: [#1180][i1180] asks for the docs and a
  note, and a reader keeps a column as written. The guide's 1.5 s is a definition, and a moved
  event would need a bound of its own.

**Consequences.** M10.2b12 is met; [the roadmap](../ROADMAP.md) lists M10.2b19 and M10.2b20
under M10.2b3, each pointing here for its *done when*. The JSON documents gain six values in
`bears_on` and lose none, and the readings' `Accelerometer` gains `spans`. No reading, bound or
interval changes. A log whose top speed is read now warns of [#1070][i1070] on its burnout
floor's lower end, with or without an accelerometer. A Blue Raven record whose `*_fired` flags
rise gains a note for each. The smoother still opens a charge's window at the `Main_fired`
event's time, 1.5 s after the charge, and reads no charge from `Apo_fired`: [#1933][i1933]
moves it to the output's firing.
