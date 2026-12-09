# ADR-415: M10.2b10: the smoother's, the fit's and the comparison's warnings (2026-12-09)

- **Status:** accepted; meets M10.2b10 ([ADR-414][adr-414]); changes no sort, tolerance or reference
- **Summary:** M10.2b10 holds eleven issues that bear on the smoothed track, the fit and the comparison. Ten now print a warning by number wherever HPR Sim prints the number each bears on, on a condition the log or the fit can show. The eleventh, [#1726](https://github.com/nrdptel/fusionspace-eridanus/issues/1726), is fixed, in that `hpr fit` and `hpr compare` give the setup's warnings, as `hpr sim` does. This record says which condition each warning has, and why.

[adr-409]: 0409-the-intervals-on-a-given-days-air.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[smoother]: ../physics/smoother.md#its-warnings
[fit]: ../physics/flight-fit.md#its-warnings
[compare]: ../comparing-a-flight.md#what-it-warns-of
[synthetic]: ../physics/synthetic-flights.md
[i981]: https://github.com/nrdptel/fusionspace-eridanus/issues/981
[i1041]: https://github.com/nrdptel/fusionspace-eridanus/issues/1041
[i1073]: https://github.com/nrdptel/fusionspace-eridanus/issues/1073
[i1221]: https://github.com/nrdptel/fusionspace-eridanus/issues/1221
[i1262]: https://github.com/nrdptel/fusionspace-eridanus/issues/1262
[i1597]: https://github.com/nrdptel/fusionspace-eridanus/issues/1597
[i1651]: https://github.com/nrdptel/fusionspace-eridanus/issues/1651
[i1654]: https://github.com/nrdptel/fusionspace-eridanus/issues/1654
[i1726]: https://github.com/nrdptel/fusionspace-eridanus/issues/1726
[i1752]: https://github.com/nrdptel/fusionspace-eridanus/issues/1752
[i1760]: https://github.com/nrdptel/fusionspace-eridanus/issues/1760

**Context.** [ADR-414][adr-414] gives each issue of an increment three outcomes: a warning naming
it wherever HPR Sim prints the number it bears on, with tests on both sides of its condition; a
merged fix that meets the issue's own *done when*; or evidence, checked by a physics review, that
its sign is the safe one. M10.2b10's eleven are [#981][i981], [#1041][i1041], [#1073][i1073],
[#1221][i1221], [#1262][i1262], [#1597][i1597], [#1651][i1651], [#1654][i1654], [#1726][i1726],
[#1752][i1752] and [#1760][i1760]. ADR-414 also settled how a warning reads. A condition a log
can't show warns wherever it may hold, no warning quotes a count that can go stale, a number
that isn't finite warns, and the warnings go to standard error.

**Decision.**

1. **The smoother's five** ([the page][smoother]; `SmootherIssue` in
   `crates/hpr-flightdata/src/smoother/issues.rs`).
   - [#981][i981] warns on every smoothed track. No log can show that a real flight has checked
     the intervals.
   - [#1041][i1041] warns on a track with no trusted GNSS. Only there do the heights rest on the
     prior for the day's air, and a log can't show how hot its day was.
   - [#1073][i1073] warns where the health card already says the smoothed apogee is past the
     reading's bound. The card measures the condition, so the warning takes it whole.
   - [#1752][i1752] warns on a track with no trusted GNSS that climbs past 4,800 m (15,748 ft)
     above its pad. The line is the highest apogee of [the synthetic flights][synthetic], 4,810 m
     (15,781 ft) on set B, to the 100 m below. Below it the tests' logs carry a gain error of the
     size the prior falls short of, so the coverage counted there already holds what the
     shortfall costs. Above it nothing is measured. A test reads the committed report and fails
     if the sets' highest apogee leaves the line.
   - [#1760][i1760] warns on every smoothed track, but only where the smoothed speeds print. The
     lean was measured at apogee on synthetic flights with its cause not found, so no log shows
     itself free of it.
2. **Each surface prints the issues of the numbers it shows.** `hpr analyze` prints the smoothed
   apogee and its interval, so it gives the four that bear on the heights and leaves out
   [#1760][i1760]. `hpr compare` takes the smoothed speeds for its speed residuals, so it gives
   the two that bear on the speeds, [#981][i981] and [#1760][i1760]. Python's `smoothed()` gives
   the whole track, so it lists every one, each marked with what it bears on.
3. **The fit's five** ([the page][fit]; `FitIssue` in `crates/hpr/src/fit.rs`).
   - [#1221][i1221] warns on a fit that states the impulse scale's interval. Which rockets are
     like the two designs that missed isn't known, so it can't be narrowed further. The issue's
     other part is the Bayesian option's intervals. No command, library call or Python method
     gives those to a user yet, so nothing prints them; whatever first prints them takes the
     warning with it.
   - [#1597][i1597] warns on a fit that stopped before it settled. That is the case the issue
     found to differ between platforms. A settled fit hasn't been seen to differ.
   - [#1651][i1651] warns on a fit of a log with a track, the only fit that finds a wind from
     the log.
   - [#1654][i1654] warns on its exact condition. The fit now records whether the answer that
     stands at the end was searched from another of the first pass's answers than the one that
     stood there (`noise_from_another`). Only then do the noise and height bins belong to an
     answer the fit didn't keep.
   - [#1752][i1752] warns on a barometric log whose apogee is past the same 4,800 m.
4. **The comparison's [#1262][i1262] prints in two parts, each on its own condition**
   ([the guide][compare]; `ComparisonIssue` in `crates/hpr-forensics/src/residuals.rs`). The
   issue names two things that make a comparison look closer than it is. The day's-air part
   warns on a height read as a barometer's. The liftoff part warns when the log's liftoff bound
   is the wider of the two, which the comparison measures. One warning for both would name a
   cause that doesn't apply.
5. **[#1726][i1726] is fixed, not warned of.** Its *done when* asks that `hpr fit` and
   `hpr compare` give the warnings of the design, the motor file and the weather profile that
   `hpr sim` gives. Both now do, in the text and as `warnings` in `--json`. A flight that rises
   past the profile's top level is named for the flight that rose: the simulated flight in a
   comparison, the fitted flight in a fit. The fit flies one fitted wind at every height, so
   its warning speaks of the air table's top, not the wind's.
6. **The record follows.** [The record][record] marks the ten `warned`, each naming the type
   that warns, and lists [#1726][i1726] as closed by a fix. [The note][note] counts 36 of 150
   warned by name and 114 not. `cargo test -p xtask` holds each warning's text to the issue
   number the record names.

**Alternatives considered.**

- **Evidence that a sign is safe, for any of the ten.** Rejected: none has a measurement or a
  cited source that shows it, and for several the cause isn't found.
- **Warn of [#1752][i1752] on every barometric track.** Rejected: below the line the synthetic
  flights' coverage already counts the shortfall, and a warning that prints where the tests hold
  says less than none. The line moves only with the report.
- **Warn of [#1760][i1760] under `hpr analyze`.** Rejected: it prints no smoothed speed. Its
  apogee row is a height and a time.
- **Warn of [#1654][i1654] on every fit.** Rejected: the fit can tell whether it kept another
  answer, and on most fits it doesn't.
- **A warning in place of [#1726][i1726]'s fix.** Rejected: the warnings it asks for already
  exist in `hpr sim`, and carrying them costs less than telling a reader to run it.

**Consequences.** M10.2b10 is met. `hpr analyze` now writes at least one warning to standard
error for every log it smooths, so a script that treats any standard error as a failure should
read the exit code instead. The JSON documents gain fields and lose none: the `smoother`'s
`issues`, a comparison's `comparison_issues`, `speed_issues` and `warnings`, and a fit's
`fit_issues` and `warnings`. No real log with a trusted GNSS track is among the public fixtures,
so [#1041][i1041]'s other side is shown in the library's tests, on a synthetic log smoothed with
its receiver trusted.
