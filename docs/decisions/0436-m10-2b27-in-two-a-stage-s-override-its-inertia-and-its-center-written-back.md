# ADR-436: M10.2b27 in two: a stage's override, its inertia and its center written back (2026-12-16)

- **Status:** accepted; splits [M10.2b27][m10-2b27] ([ADR-434][adr-434] decision 1) into M10.2b27 and M10.2b28, each with its own *done when*; meets M10.2b27; puts M10.2b28 between it and M10.2b18; changes no sort, tolerance or reference
- **Summary:** M10.2b27's four issues are two kinds of work. Three are about a stage's override: the inertia beside it on the axis (#1424) and on a parallel stage (#1432), and its center written back after an edit (#1479). The fourth, #1240, needs every tag a `.ork` design keeps to be found by its part's id when it is written back, which reaches through the whole writer. So M10.2b27 keeps the first three, met here, and M10.2b28 takes #1240. A flight now warns of #1424 and #1432 where they apply, and a kept stage center gives way to the center or mass an edited design states (#1479).

[m10-2b27]: ../decisions-and-roadmap.md#m10-2b27
[adr-340]: 0340-a-stage-s-overrides-leave-its-parts-in-place-as-openrocket-weighs-them.md
[adr-342]: 0342-the-errors-before-the-remaining-openrocket-parity-probes.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-434]: 0434-m10-2b17-in-three-and-the-motors-a-file-names.md
[design]: ../physics/design.md#inertia-beside-a-stages-override
[warnings]: ../VALIDATION.md#the-flight-path-warnings
[ork]: ../format/ork.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md

**Context.** [ADR-434][adr-434] gives M10.2b27 four issues on a design written back and its
inertia. Each needs one of [ADR-412][adr-412]'s three outcomes: a warning naming it wherever HPR
Sim prints the number it bears on, a merged fix meeting the issue's own *done when*, or a cited
source showing its sign safe. A survey on December 16, 2026 read what each needs:

- **#1240, an edited design converted to `.ork`.** Its *done when* asks that each tag the design
  keeps from the file be found by its part's id, not by its place, and dropped with a warning when
  that part has changed. Today the reader records a kept tag by its path alone. The writer looks
  kept tags up by path in a dozen places: where kept parts sit, which flags it writes, how many
  copies of a tag it makes, and which tag name a part was read from. Keying them by id means the
  reader records each owner's id and every one of those lookups follows it. With its two warnings
  of motors held twice and its two drops, it is more than a session holds beside the other three.
- **#1479, a stage's center written back.** One rule in the stage's writer, over its kept
  override tags.
- **#1424 and #1432, the inertia beside a stage's override.** Their *done when* holds HPR Sim to
  OpenRocket 24.12's figure. That figure is no one body's: OpenRocket sums the stage's parts where
  the design puts them beside a point at the stated center, about a rocket center it takes from
  the stated one. The sum is more than one body's by `2 m (x − c)(c − X)`, with the parts' mass
  `m`, their center `x`, the stated center `c` and the rocket's center `X`
  (`openrockets_sum_with_a_parallel_stages_covering_center_is_no_bodys`). Under a mass that covers
  a parallel stage's boosters it counts their mass twice. A comment on #1424 asks for a record
  saying so, rather than a copy of the double count.

**Decision.**

1. **Two increments.** Each *done when* is [ADR-414][adr-414] decision 1's rule over its own
   issues, and each fails on the tree as it stood on December 16, 2026: [the record][record]
   marked none of the four warned, and none was fixed.

   - **M10.2b27, a stage's override, its inertia and its center written back:** #1424, #1432,
     #1479. Met here.
   - **M10.2b28, an edited design converted to `.ork`:** #1240.

   M10.2b28 comes after M10.2b27 and before M10.2b18, which still holds M10.2b3's own *done
   when*, whole.

2. **#1424 and #1432 are warned of, not closed.** Neither tool's inertia is measured on a flying
   rocket. A stage's overrides say what it weighs and where it balances, not how its mass is
   spread. HPR Sim weighs the stage as one body at its stated center ([ADR-340][adr-340]); copying
   OpenRocket's sum would trade that for a sum no body gives. So each issue stays open and a
   flight warns of it, as `hpr_sim::issues::stage_inertia_issue_warnings` decides:

   - **#1424:** a stage on the axis whose overrides state its mass or its center of gravity and
     leave its parts in place, the rule the `.ork` reader gives a stage whose override covers its
     parts.
   - **#1432:** a parallel stage whose overrides state its mass or its center, by the same rule.
   - **Neither** where the stage states its inertia too, which replaces the tensor under either
     rule, or under HPR Sim's default rule, which moves and rescales the stage as one body. No
     `.ork` override is read with that rule, and the `.ork` writer already warns when it writes
     one.

   Each is a `warning: flight, issue #N:` line, of kind `flight`: how far the rocket turns into a
   wind or off a tilted rail goes with its inertia, so the apogee and the drift may read low or
   high. It holds at any speed and on a drag of the flight's own. The layout carries each stage's
   overrides and rule for it (`PlacedStage::overrides`, `PlacedStage::override_rule`). The pages
   give the measured gaps ([the design page][design], [the flight-path warnings][warnings]).

3. **What the warnings cover beyond the issues' probes.** The lower of two stages, whose
   difference [ADR-342][adr-342] keeps pinned, meets #1424's condition too, and warns: it is the
   same sum. So does a mass override alone that covers a stage on the axis. On OpenRocket's probes
   of one stage with no motor aboard the two tools agree on it, but there the rocket's center is
   the stage's, and any sum agrees. The sum pinned on the lower stage holds the stated mass, the
   whole stage's, beside the parts, so it counts the parts twice: once a motor or another stage
   moves the rocket's center `X` off the stage's `x`, it is more than one body's by `m (x − X)²`.
   No probe has measured that with a motor aboard, so
   [#2078](https://github.com/nrdptel/fusionspace-eridanus/issues/2078) asks for one; until then
   the warning covers it.

4. **#1479: what the design now states replaces a kept stage center.** A stage's `<overridecg>`
   that covers none of its parts, beside no mass override, changes nothing in OpenRocket, so the
   reader leaves it out of the design and keeps it, and every flag beside it, as written. Once the
   design states the stage's mass, its center or an added mass, the writer writes those, and the
   kept tags are left out of the splice. Put back, they replaced what was written, and the stage
   read back with the file's old center, or its added mass at the old station.
   `a_kept_stage_center_gives_way_to_an_edited_center_or_added_mass` edits such a stage four
   ways: a center that covers its parts, an added mass at a station, one with none, and a stage
   mass alone. Each reads back as edited, and the unedited stage still writes its kept center
   back. It failed on the tree before this change. A center kept because it isn't a number says
   nothing the design states unless the design states a center, so beside a mass alone it goes
   back as kept (`a_kept_stage_center_that_is_no_number_goes_back_beside_a_mass`).

**What moved.** No number HPR Sim prints. Flights of designs that meet #1424's or #1432's
condition gain a warning. A design read from a `.ork` and written back unedited writes the same
file.

**Alternatives considered.**

- **M10.2b27 whole in one increment.** Rejected: #1240 alone reaches through the writer, and the
  three others touch only a stage's override tags.
- **Close #1424 and #1432 by matching OpenRocket's sum.** Rejected: the sum is no rigid body's,
  and under a covering mass it counts the boosters twice. It would trade one guess for a worse one.
- **Warn under the default rule too.** Rejected: no `.ork` is read with it, so no OpenRocket figure
  stands beside it, and the issues are about OpenRocket's sum.
- **Warn of #1240 on every `.ork` written from a design that keeps tags.** It would meet ADR-414's
  rule. Rejected: an unedited design writes back exactly, so the warning would name an error it doesn't
  have, and one that keying the tags by id removes.

**Consequences.** M10.2b27 and M10.2b28 each point here for their *done when*: M10.2b27's line is
archived with this record, and the roadmap names M10.2b28 under M10.2b3. [The record][record] marks #1424 and
#1432 warned and lists #1479 as closed by a fix, and [its note][note]'s counts follow. The [`.ork`
page][ork] says a kept stage center gives way to an edited one.
