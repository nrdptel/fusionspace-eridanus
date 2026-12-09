# ADR-415: M10.2b10: the smoother's, the fit's and the comparison's warnings (2026-12-09)

- **Status:** accepted; meets M10.2b10 ([ADR-414][adr-414]); changes no sort, tolerance or reference
- **Summary:** M10.2b10 holds eleven issues that bear on the smoothed track, the fit and the comparison. Ten now print a warning by number wherever HPR Sim prints the number each bears on, each on its own condition. The eleventh, [#1726](https://github.com/nrdptel/fusionspace-eridanus/issues/1726), is fixed, in that `hpr fit` and `hpr compare` give the setup's warnings, as `hpr sim` does. This record says which condition each warning has, and why.

[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[smoother]: ../physics/smoother.md#its-warnings
[gain]: ../physics/smoother.md#the-gain-higher-up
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
can't show warns wherever it may hold, no warning quotes a count that can go stale, and the
warnings go to standard error.

**Decision.**

1. **The smoother's five** ([the page][smoother]; `SmootherIssue` in
   `crates/hpr-flightdata/src/smoother/issues.rs`).
   - [#981][i981] warns on every smoothed track. No log can show that a real flight has checked
     the intervals.
   - [#1041][i1041] warns on a track whose air rests on its prior. A log can't show how hot its
     day was.
   - [#1073][i1073] warns where the health card already says the smoothed apogee is past the
     reading's bound. The card measures the condition, so the warning takes it whole.
   - [#1752][i1752] warns on a track whose air rests on its prior and that climbs past 4,800 m
     (15,748 ft) above its pad.
   - [#1760][i1760] warns on every smoothed track, but only where the smoothed speeds print. The
     lean was measured at apogee on synthetic flights with its cause not found, so no log shows
     itself free of it.
2. **The air rests on its prior unless the log's fixes brought its spread under half the
   prior's.** A first draft warned of [#1041][i1041] and [#1752][i1752] on a track with no
   trusted GNSS receiver. A physics review found that too narrow. A receiver's own offset is
   free, so its fixes tell the air only by the heights they span, and one trusted for a few
   seconds tells it almost nothing. The health card now holds the spread the air ends the log
   with as a share of its prior's (`air_sd_over_prior`), and the two warn unless it is under a
   half. The half is HPR Sim's choice: there the prior holds a quarter of what the log knows of
   the air. The smoother's tests show both sides on smoothed logs, and a share that isn't a
   number warns.
3. **The gain's line is the top of the synthetic flights' census.** [#1752][i1752] records that
   the prior's shortfall grows with the height ([the gain higher up][gain]) and that what it
   costs the intervals is untested where no synthetic flight climbs. The highest apogee in
   [the census][synthetic] is 4,810 m (15,781 ft), on set B. The line is that, to the 100 m
   below, and a test reads the committed report and fails if the two part. Not warning below
   the line is a choice, not a measurement: the coverage counts pool flights of every height, so
   they don't size the shortfall's cost just under it. The fit warns at the same line. The
   apogees of the flights the fit's own intervals were counted on are in no report, so for the
   fit the line is borrowed, and its warning doesn't say what the fit was tested to.
4. **Each surface prints the issues of the numbers it shows.** `hpr analyze` prints the smoothed
   apogee, a height with its interval and the time of the highest smoothed height. It gives the
   four that bear on the heights and leaves out [#1760][i1760]. `hpr compare` takes the smoothed
   speeds for its speed residuals. A smoothed speed is taken off the barometer's scale by the
   day's air as a height is, so every issue but the apogee's [#1073][i1073] bears on it.
   Python's `smoothed()` gives the whole track, so it lists every one, each marked with what it
   bears on. The files `hpr compare --plot` writes hold no warning, as they hold none of the
   flight's. The run that writes them prints the warnings.
5. **The fit's five** ([the page][fit]; `FitIssue` in `crates/hpr/src/fit.rs`).
   - [#1221][i1221] warns on every fit, as each fits the impulse scale. Which rockets are like
     the designs that missed isn't known, so it can't be narrowed. A first draft warned only
     where the scale's interval is stated. The fitted impulse reads high with or without one.
     The issue's other part is the Bayesian option's wind prior. That option is in the Rust
     library alone (`hpr_forensics::fit::bayesian`), and no command or Python method prints its
     intervals. Its doc comment names the issue.
   - [#1597][i1597] warns on a fit that stopped before it settled, the case the issue found to
     differ between platforms.
   - [#1651][i1651] warns on a fit of a log with a track, the only fit that finds a wind from
     the log.
   - [#1654][i1654] warns where the fit kept another answer than its first pass's. The fit now
     records that (`noise_from_another`). Another answer is one whose wind lies more than a
     step of the wind's scan from the first's, the test the scan's own lows are told apart by.
     Only then do the noise and height bins belong to an answer the fit didn't keep.
   - [#1752][i1752] warns on a barometric log whose apogee is past the same 4,800 m.
6. **The comparison's [#1262][i1262] prints in two parts, each on its own condition**
   ([the guide][compare]; `ComparisonIssue` in `crates/hpr-forensics/src/residuals.rs`). The
   issue names three ways a comparison looks closer than it is. Two are the day's air: it stays
   in the residuals of a simulation flown in the standard atmosphere, and it makes up most of
   the log's interval. One part warns of both, on a height read as a barometer's. The third is
   the liftoffs, read at different allowances. Its part warns when the log's liftoff bound is
   the wider of the two, which the comparison measures. One warning for all three would name a
   cause that doesn't apply.
7. **[#1726][i1726] is fixed, not warned of.** Its *done when* asks that `hpr fit` and
   `hpr compare` give the setup's warnings that `hpr sim` gives, with a test of the weather
   profile's distance warning in each. Both now do, in the text and as `warnings` in `--json`. A
   flight that rises past the profile's top level is named for the flight that rose: the
   simulated flight in a comparison, the fitted flight in a fit. The fit flies one fitted wind
   at every height, so its warning speaks of the air table's top, not the wind's.
8. **A number that isn't finite warns.** ADR-414 chose that for one cold-day line. Here it holds
   for each measured condition: the air's share, a track's heights, a fit's apogee, how far a
   fit's wind moved and a liftoff's bound.
9. **The record follows.** [The record][record] marks the ten `warned`, each naming the type
   that warns, and lists [#1726][i1726] as closed by this fix. [The note][note] counts 36 of 150
   warned by name and 114 not. `cargo test -p xtask` holds each warning's text to the issue
   number the record names.

**Alternatives considered.**

- **Evidence that a sign is safe, for any of the ten.** Rejected: none has a measurement or a
  cited source that shows it, and for several the cause isn't found.
- **Warn of [#1752][i1752] on every track whose air rests on its prior.** Rejected: the issue
  records the cost as untested where no synthetic flight climbs, and sizes the shortfall at up
  to 0.038% of the height at 3 km (1.9 mi). The line moves only with the report.
- **Warn of [#1041][i1041] wherever no receiver was trusted.** Rejected after the review, as
  decision 2 says.
- **Warn of [#1760][i1760] under `hpr analyze`.** Rejected: it prints no smoothed speed.
- **Warn of [#1654][i1654] on every fit.** Rejected: the fit can tell whether it kept another
  answer.
- **A warning in place of [#1726][i1726]'s fix.** Rejected: the warnings it asks for already
  exist in `hpr sim`, and carrying them costs less than telling a reader to run it.

**Consequences.** M10.2b10 is met. `hpr analyze` now writes at least one warning to standard
error for every log it smooths, so a script that treats any standard error as a failure should
read the exit code instead. The JSON documents gain fields and lose none: the `smoother`'s
`issues` and its health card's `air_sd_over_prior`, a comparison's `comparison_issues`,
`speed_issues` and `warnings`, and a fit's `fit_issues` and `warnings`. Some sides are shown on
values set by hand in a test and not by a run: [#1073][i1073]'s warned side, [#1597][i1597]'s
warned side, [#1221][i1221]'s silent side and the fit's [#1752][i1752] past the line. The
smoother's [#1041][i1041] and [#1752][i1752] are shown from both sides on smoothed invented
logs.
