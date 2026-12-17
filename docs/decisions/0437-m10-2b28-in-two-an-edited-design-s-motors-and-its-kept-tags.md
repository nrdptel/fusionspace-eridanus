# ADR-437: M10.2b28 in two: an edited design's motors, and its kept tags (2026-12-17)

- **Status:** accepted; splits [M10.2b28][m10-2b28] ([ADR-436][adr-436] decision 1) into M10.2b28 and M10.2b29, each with its own *done when*; meets M10.2b28; puts M10.2b29 between it and M10.2b18; changes no sort, tolerance or reference
- **Summary:** #1240 asks four things of a `.ork` written from a design edited by hand. Three are warnings the writer can give at once: the design's two lists of motors disagreeing, a second motor in one mount, and a delay of zero or plugged. The fourth needs every tag the design keeps from the file to be found by its part's id, which reaches through the reader and the whole writer. So M10.2b28 takes the three warnings, met here, and M10.2b29 takes the kept tags, after which #1240 is met whole.

[m10-2b28]: ../decisions-and-roadmap.md#m10-2b28
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-418]: 0418-m10-2b12-in-three-and-the-accelerometers-warnings.md
[adr-425]: 0425-m10-2b15-in-four-and-the-transonic-margin-and-fins-in-line.md
[adr-430]: 0430-m10-2b16-in-three-and-the-flutter-readings-warnings.md
[adr-434]: 0434-m10-2b17-in-three-and-the-motors-a-file-names.md
[adr-436]: 0436-m10-2b27-in-two-a-stage-s-override-its-inertia-and-its-center-written-back.md
[hpr]: ../format/hpr.md
[ork]: ../format/ork.md
[record]: ../research/flattering-side-sort.toml

**Context.** [ADR-436][adr-436] gives M10.2b28 one issue, #1240: a `.ork` written from an edited
design can be another rocket, with no warning. Its *done when* has four parts, and a survey on
December 17, 2026 read what each needs:

- **The motors held twice.** `hpr sim` flies the rocket's configurations; the writer writes the
  design's other list, the motors the `.ork` was read with. The *done when* asks for a warning
  where they disagree on a flown motor, its delay or its ignition, or a writer that writes the
  flown list. The writer already holds both lists and the reader's own rule for lighting a
  configuration's motors from their events, so a warning is one pass.
- **A second motor in one mount, and a delay of zero or plugged.** Today the writer writes a
  mount's first motor and leaves out the rest, and writes a delay of zero or plugged as `none`,
  with no warning for either. A warning for each is one check.
- **Kept tags placed by position.** The reader records each kept tag by its path, a place among
  its siblings. Keying them by the part's id means the reader records each owner's id, and each of
  the writer's lookups of a kept tag (where kept parts sit, which flags it writes, how many copies
  of a tag it makes, which tag name a part was read from) follows it. That is more than a session
  holds beside the three warnings and a release's checks.

**Decision.**

1. **Two increments.** Each fails on the tree as it stood on December 17, 2026: the writer gave
   none of the three warnings, and kept tags were found by their place.

   - **M10.2b28, an edited design's motors written to `.ork`:** `hpr convert` to `.ork` warns
     when the design's flown configurations and the motors it is written from disagree on any
     flown motor, delay or ignition; a second motor in one mount and a delay of zero or plugged
     each warn; a test pins each. Met here.
   - **M10.2b29, an edited design's kept tags found by part:** a kept tag whose part has changed
     kind or identity since it was kept is dropped with a warning, not moved; each kept tag is
     keyed by its part's id, not its place; a test pins it. With M10.2b28 that meets #1240's
     *done when* whole, under [ADR-414][adr-414] decision 1's rule.

   M10.2b29 comes after M10.2b28 and before M10.2b18. M10.2b3's own *done when* is unchanged; it
   has been split by [ADR-418][adr-418], [ADR-425][adr-425], [ADR-430][adr-430],
   [ADR-434][adr-434], [ADR-436][adr-436] and this record, and the roadmap names them as
   "ADR-414; its splits to -437" to keep its line within the budget.

2. **The motors are warned of, not rewritten.** Writing the flown list instead would need each
   flown motor turned back into what a `.ork` names. A flown configuration holds a curve ready to
   fly and an ignition in HPR Sim's terms, such as a time after launch; the file names a curve by
   maker, designation and digest, and an ignition by an event OpenRocket lights from. No code turns
   the one back into the other yet. So the writer keeps writing the list the file was read with,
   and `export::motors::warnings` sets each flown configuration beside the one the file would be
   read back as. It runs the reader's own steps for a configuration (whether it flies, when each
   motor lights, and the motor it flies) on what the file holds: the first motor in each motor
   mount, in that mount's stage. A configuration one list holds and the other doesn't, one the
   file's reader would not fly, or a mount whose motor differs in anything HPR Sim flies is warned
   of, naming both lists. That is the designation, the thrust curve, the case size, the ejection
   delay, the ignition and the failed tubes. A design read from a `.ork` and written back
   unedited gets no warning, since the reader built its flown list by those same steps: `cargo
   xtask ork` wrote the 73 designs of the reference library back out on December 17, 2026 and
   printed `export warnings: none`.

3. **The two drops warn.** A second motor in one mount names both motors and says the first is
   written. A delay of zero or plugged, which a RASP file's `0` can mean, says it is written
   `none`, plugged, so a device set to open on the motor's charge never opens in OpenRocket, and
   that a charge at burnout needs a delay of 0 s.

4. **#1240 stays open, and [the record][record] doesn't mark it.** It is met when M10.2b29 is.

**What moved.** No number HPR Sim prints, and no byte of a written `.ork`. Converting an edited
design to `.ork` can now warn. `a_design_whose_written_motors_differ_from_what_flies_is_warned_of`
pins each of the writer's warnings, each field of a motor and each way a configuration can be
missing, through `warnings` and through the writer.
`convert_to_ork_warns_when_the_flown_motors_differ_from_the_written` pins an edited delay and a
thrust curve swapped under the same name through `hpr convert`. The reader's step to the stage
below a motor no longer overflows on a stage number past every stage.

**Alternatives considered.**

- **M10.2b28 whole in one increment.** Rejected: keying the kept tags reaches through the reader
  and the writer, and the three warnings share none of that work.
- **Write the flown list.** Rejected for now (decision 2): it needs a turn back from HPR Sim's
  terms to the file's that nothing has yet, where the warning needs none.
- **Warn of the delay alone, the case #1240's text measures.** Rejected: its *done when* names the
  motor and the ignition too, and each is one comparison more.

**Consequences.** M10.2b28 and M10.2b29 each point here for their *done when*: M10.2b28's line is
archived with this record, and the roadmap names M10.2b29 under M10.2b3. [The `.hpr`
page][hpr] and [the `.ork` page][ork] say what the writer now warns of.
