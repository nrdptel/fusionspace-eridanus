# ADR-443: M10.2b32: the weather, a dry profile, a wind table near the ground and a profile's unchecked time (2026-12-18)

- **Status:** accepted; meets [M10.2b32][m10-2b32] ([ADR-440][adr-440] decision 1); warns of [#595][i595], [#890][i890] and [#1263][i1263] by name, and sorts [#665][i665] again, as no accuracy error, with a test that fails if a flight starts to fly what it is about; changes no tolerance or reference
- **Summary:** [ADR-440][adr-440] gave M10.2b32 four issues on the weather. A flight in air from a profile whose levels give no humidity, as every ERA5 profile's, now warns of #595: its air is too dense on a humid day, so the apogee reads low. A flight whose wind is a table that isn't calm warns of #890: no law of the boundary layer joins the table near the ground. Every flight in a `--weather` profile warns of #1263: the profile keeps no time, so nothing checks it against the launch's. #665, the Dryden turbulence, bears on no number HPR Sim prints, because no flight flies it, so the record moves it to no accuracy error.

[m10-2b32]: ../decisions-and-roadmap.md#m10-2b32
[adr-440]: 0440-m10-2b18-in-six-and-the-rail-exit-warnings.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-420]: 0420-m10-2b20-the-reports-warnings.md
[i595]: https://github.com/nrdptel/fusionspace-eridanus/issues/595
[i665]: https://github.com/nrdptel/fusionspace-eridanus/issues/665
[i890]: https://github.com/nrdptel/fusionspace-eridanus/issues/890
[i1263]: https://github.com/nrdptel/fusionspace-eridanus/issues/1263
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[warnings]: ../VALIDATION.md#the-weather-warnings
[humidity]: ../research/era5-surface-temperature.md#4-humidity-a-larger-one-sided-term
[turbulence]: ../physics/turbulence.md

**Context.** [ADR-414][adr-414] decision 1's rule holds for each issue: a warning naming it
wherever HPR Sim prints the number it bears on, a merged fix meeting its own *done when*, or a
cited source showing its sign safe. On December 17, 2026 none of the four was warned of by name:

- **#595**, flattering: ERA5's reader leaves out the humidity, so an ERA5 profile is flown dry.
  [A research note][humidity] works it out for three air states: the air 0.25% to 1.14% too
  dense, the apogee 0.08% to 0.65% low. No flight in humid air has checked it. Every other
  source `hpr weather` reads gives the humidity.
- **#890**, of unknown sign: a wind table holds its lowest level's wind below it and runs in
  straight lines between levels. No power or log law joins it near the ground, where the rocket
  leaves the rail.
- **#1263**, mixed: a saved profile keeps no valid time. A Wyoming sounding is the latest at or
  before the time asked for, which need not be the nearest, and ERA5 blends a file's two times
  however far apart. Cooler or windier air than the launch's reads the apogee low, and calmer air
  the drift short; warmer air errs the safe way.
- **#665**, of unknown sign by the register's rule: evidence row G12, the Dryden turbulence
  [the turbulence page][turbulence] describes. The rule sorts a row unknown because a printed
  number rests on a model nothing checked. Row G12's own claim is that no flight uses the model.

**Decision.**

1. **#595 warns, and the reader's fix stays the issue's.** `KnownIssue::DryProfileAir` warns on a
   flight whose air is a profile with no humidity on its levels. The atmosphere says so through a
   new `Atmosphere::table_without_humidity`, true for such a `SoundingProfile` and false for the
   standard atmosphere, which is dry by definition. A profile that gives humidity, even 0, is
   flown as given and doesn't warn. The message quotes the note's three air states, says no
   flight in humid air has checked them, and says a hotter, more humid day reads lower, since
   three states are no bound.

2. **#890 warns on every wind table that isn't calm.** `KnownIssue::WindTableNearGround` warns
   where the flight's wind has a table's ends (`Wind::table_heights_msl_m`). Nothing in a table
   says how far its levels near the ground are from the real wind's curve, so no height or
   spacing makes a cutoff. A calm table doesn't warn: the wind near the ground is calm too.

3. **Both are the weather's, of kind `flight`, with no Mach condition.** `hpr sim`, `hpr mc`'s
   nominal flight, `hpr fit` and `hpr compare` carry them, as `weather_issue_warnings` gives them
   to the library's flight. A fit swaps the profile's winds for one fitted wind, so it can meet
   #595 but not #890. Python flies no weather profile or wind table, and a wind it gives as a
   function is no table, so it meets neither. Tests pin each in `hpr sim`, `hpr mc`, `hpr fit`
   and `hpr compare`.

4. **#1263 warns on every `--weather` flight.** The profile keeps no time, so nothing can tell a
   profile of the launch's hour from another's. The warning is on the setup's list, at the
   profile's file, so `hpr sim`, `hpr mc`, `hpr fit` and `hpr compare` each print it. Storing
   the time, warning on a gap and picking the nearest sounding stay the issue's.

5. **#665 is no accuracy error, and a test holds it there.** No crate names Dryden in its
   sources, examples, benches or Python, outside `hpr-atmos`'s own model, and no report xtask
   writes flies it. The library hands the model out (`hpr::hpr_atmos`), but nothing it flies uses
   it. So nothing HPR Sim prints rests on it, and the register's rule, which sorts
   a printed number, doesn't apply. This is the move [the note][note] made for #1352, a margin
   for airbrakes that aren't built. `no_flight_flies_the_turbulence_665_is_about` in
   `xtask/src/flattering_sort.rs` fails if one starts to, so #665 is sorted again then and warned
   of where it prints. Row G12 stays as it is; the issue stays open for its sample.

6. **The reports keep their own issues.** The validation reports fly ERA5 profiles, so their
   flights meet #595 and #890, as they meet the drag's and the path's issues. [ADR-420][adr-420]
   gave the reports' *Known issues* sections the issues of their logs and their protocol, and
   every flight issue since has warned on the flight, not in the reports. These two do the same.

**Alternatives considered.**

- **Fix #595 here: read ERA5's relative humidity.** Rejected for this increment: it moves every
  report flown in ERA5's air, among them the private collection's, its held-out half and the
  flights predicted first, whose numbers then need regenerating and reviewing. The issue's own
  *done when* asks for that, so the fix stays the issue's.
- **Warn of #595 only on a profile `hpr weather era5` wrote.** Rejected: a profile written by
  hand, or by another tool, with no humidity is flown dry the same way, and the saved file's
  `kind` is not read back by `--weather`.
- **Warn of #890 only where a profile's first level above the ground is more than 10 m up.**
  Rejected: a level 10 m up still leaves straight lines from there to the next, hundreds of
  meters higher, where the real wind curves most.
- **Add #595 to the reports' *Known issues*.** Rejected here, as decision 6 says: the reports
  would then owe every flight issue, which is one rule for all of them, not this increment's.
- **Keep #665 unknown and warn of it.** Rejected: there is no number to warn beside.

**Consequences.** [The record][record] marks #595, #890 and #1263 warned and sorts #665 as no
accuracy error, and [its note][note]'s counts follow: 114 of 119 warned by name, 5 left for
M10.2b33 and M10.2b34. [The validation page][warnings] gives the warnings. Every `--weather`
flight prints #1263's warning. One whose profile has some wind prints #890's too, except a fit's,
and one whose profile gives no humidity, as ERA5's, prints #595's. M10.2b33, Python and the
guides, is next.
