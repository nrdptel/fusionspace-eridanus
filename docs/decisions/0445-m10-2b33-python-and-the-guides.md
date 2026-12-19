# ADR-445: M10.2b33: Python and the guides, the checks Python lacked and the optimizer guide's fix (2026-12-19)

- **Status:** accepted; meets [M10.2b33][m10-2b33] ([ADR-440][adr-440] decision 1); closes [#1239][i1239] by a fix that meets its own *done when*, and lists [#1272][i1272] as closed by the fix that met its own on December 18; changes no sort, tolerance or reference
- **Summary:** [ADR-440][adr-440] gave M10.2b33 two issues, and both now close with fixes. Python now does three things `hpr sim` does that it skipped (#1239). It refuses a longitude outside −180 to 180, which the library would wrap: a slip such as `-1069.7` moved the site to 10.3° E. `Rocket.from_file` runs the design checks on the configuration flown, keeps each warning in `notes` in the finding's own sentence, and raises every note as a `UserWarning`. `Flight` notes a parachute set to open above the apogee, which opens at the apogee, in a new `Flight.notes` and as a `UserWarning`. #1272, the optimizer guide's fins and limits, was closed by pull request #2121 on December 18; the record now lists it.

[m10-2b33]: ../decisions-and-roadmap.md#m10-2b33
[adr-440]: 0440-m10-2b18-in-six-and-the-rail-exit-warnings.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[i1239]: https://github.com/nrdptel/fusionspace-eridanus/issues/1239
[i1272]: https://github.com/nrdptel/fusionspace-eridanus/issues/1272
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[python]: ../python.md
[above]: ../physics/recovery.md#a-height-above-the-apogee

**Context.** [ADR-414][adr-414] decision 1's rule holds for each issue: a warning naming it
wherever HPR Sim prints the number it bears on, a merged fix meeting its own *done when*, or a
cited source showing its sign safe. On December 17, 2026 neither issue had an outcome:

- **#1239**, of unknown sign: three checks and notes `hpr sim` gives were missing from the
  Python package. A trigger set above the apogee opened there with no note. The design checks'
  warnings were dropped, and a file's notes sat in `rocket.notes`, never raised. A longitude past
  ±180° was wrapped, so the landing's latitude and longitude printed wrong. Its *done when*: each
  behaves as in `hpr sim`, and a Python test pins each.
- **#1272**, flattering: the optimizer guide's example said "within every limit" of fins that
  the flutter rule flags, its limits held on one flight, and Morris could read an effect zero
  after the advised ten paths. Pull request #2121 met its *done when* and closed it on
  December 18, 2026, after ADR-440 was written. [The record][record] still held its row.

**Decision.**

1. **A longitude outside −180 to 180 is refused.** `Environment` raises `HprError` for one, and
   for NaN, before the library sees it. The range and the reason are `hpr sim`'s `--longitude`
   refusal: the library would wrap it, and none is meant there.

2. **`Rocket.from_file` runs the design checks on the configuration flown.** The other
   configurations are set aside first, as `hpr sim` sets them aside, so another's finding isn't
   this flight's; a test pins it. Each warning goes at the end of `notes`, after
   `design checks: `, in the finding's own sentence, the parts by name. A test holds a step's
   note to `hpr sim`'s JSON warning, word for word. A configuration is named by its id, the one
   `from_file` takes, where `hpr sim` gives its label. A check's error isn't noted: `Flight`
   already refuses such a design (`SimError::DesignChecks`), as `hpr sim` refuses it without
   `--accept-design-errors`. `Flight` checks every configuration the file holds, though, so it
   also refuses an error in one that isn't flown, which `hpr sim` sets aside. That was so
   before this increment; the follow-up issue keeps it.

3. **Every note `from_file` keeps is raised as a `UserWarning`.** That covers the reader's
   warnings, what isn't flown, the stages flown as one stack and the design checks. A script sees
   them without asking, as `Motor.from_catalog` already raises its file's warnings. They stay in
   `notes` too.

4. **A parachute set above the apogee is noted.** `Flight` gains `notes`, raised as `UserWarning`s
   too. A device whose altitude trigger is above the flight's apogee gets `hpr sim`'s note: it
   opened at apogee, and what an Altus Metrum altimeter and a Jolly Logic Chute Release do then
   ([a height above the apogee][above]). A file's own device, flown with `recovery=True`, adds
   that OpenRocket's flight of the file never opens it, as `hpr sim` says. A test holds that note
   to `hpr sim`'s, word for word, less its height in feet: Python's numbers are SI. Python flies
   one stack, so every device is on body 0, whose apogee is the flight's.

5. **#1272 is listed as closed.** [The record][record] moves its row to the closed list with
   #2121's outcome, as ADR-440 moved #1251's.

**Alternatives considered.**

- **Raise design errors from `from_file`.** Rejected: `Flight` refuses them already, and so do `Rocket.margin` and `mass_properties`. Refusing at the read would also stop
  a script that reads a file only for its notes or its design's JSON.
- **Run the design checks on a rocket built part by part.** Not done here: `hpr sim` reads only
  files, so the issue's parity is a file's. A built rocket's nose narrower than its tube is a
  step the checks would find; the follow-up issue keeps it.
- **Add `hpr sim`'s margin clause to a motor case past its mount.** Not done here: `hpr sim` ends
  that finding with the static margin with the case where it would stop. Python's note gives the
  finding alone, and `Rocket.margin` gives the margin; the follow-up issue keeps the clause.
- **Quote the feet in the apogee note.** Rejected: Python's numbers are SI. A device added with
  `add_parachute` is no file's, so its note leaves out the OpenRocket sentence.
- **Port `hpr sim`'s configuration labels.** Not done here: a label is the configuration's name
  or its motors and delays in brackets, by `hpr sim`'s own rules for a delay. Python takes and
  gives configurations by id, so its notes do too.

**How #1239's *done when* is read.** It names three behaviors, and each now holds in Python with
a test pinning it: the note for a trigger above the apogee, the design checks and file notes
raised as `UserWarning`s, and a longitude outside ±180° refused. The differences above are in a
design check's sentence (a configuration's name, the margin clause), in what a flight refuses
past the configuration flown, and in a built rocket's checks. None of them stops a check, note
or refusal the issue names from happening, so this record takes the *done when* as met.

**Consequences.** [The record][record] lists #1239 and #1272 as closed by fixes, and
[its note][note]'s counts follow: 114 of 117 warned by name, 3 left for M10.2b34 (#1033, #1348,
#1521). [The Python page][python] gives the longitude's range, the design checks' notes and
`Flight.notes`. A script reading a file that has notes now sees a `UserWarning` for each. M10.2b34,
roll damping and the Earth's rate, is next, with M10.2b3's own *done when*.
