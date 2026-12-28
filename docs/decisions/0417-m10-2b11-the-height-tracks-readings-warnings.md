# ADR-417: M10.2b11: the height track's readings' warnings (2026-12-09)

- **Status:** accepted; meets M10.2b11 ([ADR-414][adr-414]); changes no sort, tolerance or reference; the warnings of #773 and #1103 retired with their fix by [ADR-473](0473-a-logs-start-read-without-its-first-samples.md)
- **Summary:** M10.2b11 holds thirteen issues that bear on the readings HPR Sim takes off a log's height track. Twelve now print a warning by number wherever HPR Sim prints the reading each bears on, each on its own condition. The thirteenth, [#871](https://github.com/nrdptel/fusionspace-eridanus/issues/871), is fixed: a log whose altimeter's own temperature moved more than 3 K from its pad value before apogee, or faster than 1 K/s, gets a note: under its apogee in `hpr analyze`, and among the notes of `hpr compare` and `hpr fit`.

[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-415]: 0415-m10-2b10-the-smoother-s-the-fit-s-and-the-comparison-s-warnings.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[bay]: ../research/altimeter-bay-temperature.md
[page]: ../physics/log-readings.md#warnings-that-name-an-issue
[sensor]: ../physics/log-readings.md#the-altimeters-own-temperature
[i701]: https://github.com/nrdptel/fusionspace-eridanus/issues/701
[i761]: https://github.com/nrdptel/fusionspace-eridanus/issues/761
[i773]: https://github.com/nrdptel/fusionspace-eridanus/issues/773
[i774]: https://github.com/nrdptel/fusionspace-eridanus/issues/774
[i779]: https://github.com/nrdptel/fusionspace-eridanus/issues/779
[i805]: https://github.com/nrdptel/fusionspace-eridanus/issues/805
[i871]: https://github.com/nrdptel/fusionspace-eridanus/issues/871
[i872]: https://github.com/nrdptel/fusionspace-eridanus/issues/872
[i1056]: https://github.com/nrdptel/fusionspace-eridanus/issues/1056
[i1062]: https://github.com/nrdptel/fusionspace-eridanus/issues/1062
[i1103]: https://github.com/nrdptel/fusionspace-eridanus/issues/1103
[i1281]: https://github.com/nrdptel/fusionspace-eridanus/issues/1281
[i1301]: https://github.com/nrdptel/fusionspace-eridanus/issues/1301

**Context.** [ADR-414][adr-414] gives each issue of an increment three outcomes: a warning naming
it wherever HPR Sim prints the number it bears on, with tests on both sides of its condition; a
merged fix that meets the issue's own *done when*; or evidence, checked by a physics review, that
its sign is the safe one. M10.2b11's thirteen are [#701][i701], [#761][i761], [#773][i773],
[#774][i774], [#779][i779], [#805][i805], [#871][i871], [#872][i872], [#1056][i1056],
[#1062][i1062], [#1103][i1103], [#1281][i1281] and [#1301][i1301]. ADR-414 also settled how a
warning reads. A condition a log can't show warns wherever it may hold, no warning quotes a count
that can go stale, and the warnings go to standard error. [ADR-415][adr-415] added that each
surface prints the issues of the numbers it shows, and that a number that isn't finite warns.

**Decision.**

1. **Twelve warn, from one type** ([the page][page]; `ReadingsIssue` in
   `crates/hpr-flightdata/src/readings/issues.rs`). Each names the readings it bears on, as
   parts: a time and its 90% interval are separate parts where an issue bears on the interval
   alone. `Readings::issues` gives the ones a log meets, and `Readings::issues_on` those that
   bear on the parts a surface prints. An issue bears on its own reading and on the readings
   built from it, as the code builds them:
   - The mean descent rate's bound carries the apogee's height and time bounds and the pad's
     error. So [#761][i761], [#773][i773] and [#774][i774]'s third point bear on it. The rate
     is taken to the landing mark, which is set from the pad's level. So [#1103][i1103] bears
     on it too.
   - The top speed is the fastest of the climb's fits over 0.5 s, centered on its samples from
     liftoff on. On a log written from launch, the first of them hold its first samples. So
     [#1103][i1103] bears on it.
   - A canopy's leg that starts at the apogee is measured from the apogee's own sample. So
     [#761][i761] bears on the drogue's rate, and on the main's where the descent reads as one
     canopy's.
   - The main's opening height is above the pad the log's start gives. So [#773][i773] and
     [#1103][i1103] bear on it.
   - A time's 90% interval is a share of its bound. So an issue of a time bears on its interval.

   One test pins the whole table (`each_issue_bears_on_its_reading_and_on_those_built_from_it`).
2. **Nine warn on every reading of their kind.** No log can show their condition is absent.
   - [#761][i761], on every apogee. A record doesn't say whether a charge's transient stood in
     its top.
   - [#774][i774]'s third point, on every apogee time. Its bound counts the track's noise once
     on every track.
   - [#1103][i1103], on every apogee. A log doesn't show that its first samples are good
     (decision 7).
   - [#779][i779], on every main opening. A track doesn't show how long the canopy took to fill.
   - [#872][i872] and [#1281][i1281], on every top speed. A log doesn't show its port's
     coefficient, or whether its climb reads high by a port or low by a lag.
   - [#1056][i1056], on every apogee time's 90% interval, and [#1062][i1062], on every interval
     of liftoff, landing and the flight time. Each leans by logger on the synthetic sets. A
     log's format names its logger, not whether that logger behaves as one of the synthetic
     ones, so neither is narrowed to a format.
   - [#1301][i1301], on every bound that takes the barometer's gain. The issue calls the gain a
     reading of the datasheet's band, and a log doesn't show its sensor is within 0 to 50 °C.
     A log with a temperature column could narrow it. That is left out: the column may not be
     the pressure sensor's own.
3. **[#701][i701] warns on a track that is the record's own altitude or an altitude channel.**
   A log read from its pressure channel is turned into heights by HPR Sim and gets no warning.
   A record can't say whether its altitude is the logger's own column or its reader's
   conversion of a pressure, so every record's own altitude warns. Some of those are a reader's
   conversion, and their warning is the cautious side.
4. **[#773][i773] warns on a stay too short for the pad's noise in full.** The pad's check holds
   the climb before the log's first sample from how long the track stays within half the rise
   $r$ of its start: $v \le (r - \tfrac12 A t^2)/t$. The issue's point is that the stay's two
   ends may each carry the noise the rise was sized for. That is a difference of up to $r$, and
   the track moves up to $\tfrac12 r$ more, so the climb is held only under $\tfrac32 r$. The
   warning comes where $\tfrac32 r - \tfrac12 A t^2 > 0$: a stay under $\sqrt{3r/A}$. It also
   comes on a liftoff at the log's start whose zero only a mapping's or a header's word vouches
   for, where the zero's error leaves out the first sample's noise. A longer pad gets none. That
   is this record's own working from the inequality, not a measurement: past $\sqrt{3r/A}$ the
   check holds no climb with the noise in full. The rise is never under 4 m (13 ft), where that
   stay is 0.78 s. The readings record which holds (`pad_noise_half_budgeted`).
5. **[#774][i774]'s first point warns where the top speed plus its whole bound reaches
   227.7 m/s** (747 ft/s), the speed from which the readings withhold a top speed for the
   barometer's port. The issue works the fit's cut of a peak out at about 20 m/s (66 ft/s) for
   a 30 g boost with 13 g of drag, and asks that the top plus an allowance be held against the
   cut. Where the bound holds, a true top past the cut leaves the reading within its bound of
   it, so the bound is that allowance. The issue records no reading outside its bound on the
   tuning set.
6. **[#805][i805] warns on a descent the readings took as one canopy's.** That is the case the
   issue describes: a drogue no faster than the mark reads as one canopy, and the rate given is
   the whole descent's. A descent read as two canopies' gets none.
7. **[#1103][i1103] warns on every apogee.** No log shows that its first samples are good. The
   issue lists its cases at 5 samples a second and slower, and says the band reaches faster
   rates on a faster boost. This increment first warned only on a track sampled slower than 10
   times a second. A physics review asked for the boost's part, and a test now pins a case at
   10 a second (`bad_first_samples_read_as_the_pad_at_ten_samples_a_second_and_slower`). An
   invented flight to 86 m (282 ft), written from launch, has its first two samples set to 16 m
   (52 ft), and reads its apogee low by more than its bound. The band follows the apogee's
   bound as well as the boost, and no rate has been shown clear across rockets. The same test
   reads landing early and the flight time short, each by more than its bound, on a flight to
   514 m (1,686 ft) at 2.5 samples a second. So the warning bears on liftoff, landing and the
   flight time too, which rest on the same pad. That test's fall is at one rate, which leaves
   its mean descent rate inside its bound. A fall that slows near the ground isn't pinned, so
   the warning bears on the mean descent rate as well. A second physics review found the top
   speed left out, and a second test pins it at 10 samples a second
   (`bad_first_samples_read_the_top_speed_high_at_ten_samples_a_second`). A flight that tops out
   at 40 m/s (131 ft/s), its first two samples set to −20 m (−66 ft), reads its top speed high
   by more than its bound: the climb's first fits hold both samples and take the step up to the
   real track as speed. So the warning bears on the top speed too. The issue's own cases list
   neither the rate of 10 a second nor landing, the flight time and the top speed. The tests pin
   the misreading, not what the readings should do: the issue's fix turns them over.
8. **Each surface prints the issues of the readings it shows.** `hpr analyze` and Python's
   `FlightLog.readings()` show every reading, so they give all a log meets. `hpr compare` shows
   liftoff, the apogee, the top speed, the flight time with its interval and the canopies, and
   gives those. `hpr fit` rests its window on the log's liftoff and apogee and prints both, with
   no interval, and gives those: it leaves out the intervals' [#1056][i1056] and
   [#1062][i1062]. The fit's own text, which Python prints, carries them too. In `--json` each
   is in `reading_issues` with the parts it bears on.
9. **[#871][i871] is fixed, not warned of** ([the page][sensor]; `SensorTemperature` in
   `crates/hpr-flightdata/src/readings/sensor_temperature.rs`). Its *done when* asks for a note
   beside the apogee on a log whose sensor moves more than 3 K from its pad value before apogee,
   or faster than 1 K/s, with the reading unchanged, tests on each side of both lines, and the
   rule on the log-readings page. The lines are [the research note][bay]'s. Three choices are
   HPR Sim's:
   - The pad value is the median over the pad's last 5 s, as the research note takes it.
   - The move is read after a running median over 1 s, the span the research note reads its
     apogee value over. A spike shorter than half of it is set aside.
   - The rate is taken between a sample and the first at least 1 s after it. A column written to
     a whole degree steps by 1 K between two samples, and a shorter span would read each step as
     a fast change.

   `hpr analyze` prints it in the row under the apogee's, and `hpr compare` and `hpr fit` with
   their notes. The note sizes no error and gives no sign: the research note finds none stated
   by any maker. The lines are a choice from one sample, not its edge: the sample's warmest log
   rose 10.5 K in 8 s and read 6.7 K over its pad value at apogee, past both. So the readings
   call the flag `past_the_lines`, and their pages don't say such a log lies outside the
   sample. The research note's own item 4 still words it so.
10. **The record follows, and its check keeps the audit's 30.** [The record][record] marks the
    twelve `warned`, each naming the variant that warns, and lists [#871][i871] as closed by
    this fix. [#871][i871] is one of the blind audit's 30, the first of them a fix has closed.
    The audit drew its sample and counted its agreements with [#871][i871] in it. So the closed
    entry keeps the record's sort and the audit's, and `cargo test -p xtask` draws the sample
    over the rows and the fixed issues together. Without that, the 31st-lowest issue would
    enter a sample no audit sorted. [The note][note] counts 47 of 148 warned by name and 101
    not.

**Alternatives considered.**

- **Evidence that a sign is safe, for any of the twelve.** Rejected: six are sorted flattering
  and two mixed on their own evidence, and the four of unknown sign have no measurement that
  shows a safe side.
- **Fix [#773][i773] by widening the pad's bound.** Rejected for this increment: the bound
  feeds every reading that carries the pad's error, and the synthetic report's shares would
  move. A warning says the same thing without changing a number.
- **Warn of [#1056][i1056] only on AltOS logs.** Rejected: the issue found a second synthetic
  logger leaning the other way, and a logger the synthetic sets don't model may lean either
  way.
- **Warn of [#1103][i1103] only on a track sampled slower than 10 times a second.** Rejected
  after a physics review: decision 7's test reads an apogee low at 10 a second, so a line by
  rate alone leaves a flattering-side case unwarned.
- **Withhold the apogee past the sensor's lines.** Rejected: [#871][i871] asks that the reading
  stay as read, and nothing sizes the term.
- **Keep [#871][i871]'s row in the record after its fix.** Rejected: the record sorts open
  issues, and a fixed one has nothing left to warn of.

**Consequences.** M10.2b11 is met. `hpr analyze` now writes several warnings to standard error
for every log it reads an apogee from, so a script that treats any standard error as a failure
should read the exit code instead. The JSON documents gain fields and lose none: `hpr analyze`'s
`reading_issues` and `sensor_temperature`, and `reading_issues` in `hpr compare`'s and
`hpr fit`'s. The readings gain `pad_noise_half_budgeted`. No reading, bound or interval changes.
Two sides are shown on values set by hand in a test and not by a run: a top speed exactly at
the cut, and one that isn't a number. The rest are shown on invented logs read whole.
