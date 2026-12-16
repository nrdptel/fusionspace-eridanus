# ADR-435: M10.2b26, design files read as OpenRocket applies them (2026-12-16)

- **Status:** accepted; meets [M10.2b26][m10-2b26] ([ADR-434][adr-434] decision 1); amends [ADR-055][adr-055] (which configurations a `.ork` flies) by one rule; changes no sort, tolerance or reference
- **Summary:** M10.2b26's five issues are each fixed. A fin tab is placed by the last `<tabposition>` a file writes, as OpenRocket 24.12 applies it, with `absolute` and `after` read as it measures them (#1067). A mass override that OpenRocket saved into the part's own mass is read as OpenRocket reads it, now probed and pinned (#916). A `.ork` motor's nozzle exit flies, against standard sea-level pressure, as OpenRocket 26.xx flies it (#1353). A design whose stored simulation flies on aerodynamic tables is refused, with a message naming the table (#879). A fabric over 1 kg/m² is warned of in a parts file and in a design (#1552).

[m10-2b26]: ../decisions-and-roadmap.md#m10-2b26
[adr-055]: 0055-m3-1c-split-and-the-motors-a-ork-flies-its-own.md
[adr-309]: 0309-a-fin-tab-weighed-as-stated.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-434]: 0434-m10-2b17-in-three-and-the-motors-a-file-names.md
[ork]: ../format/ork.md
[orc]: ../format/orc.md
[motor]: ../physics/motor.md#thrust-at-altitude
[checks]: ../physics/design.md#checks
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md

**Context.** [ADR-434][adr-434] gives M10.2b26 five issues on a design file as it is read. Each
needs one of [ADR-412][adr-412]'s three outcomes: a warning naming it wherever HPR Sim prints the
number it bears on, a merged fix meeting the issue's own *done when*, or a cited source showing
its sign safe. Each gets a fix. Two need a file only OpenRocket's development line writes, its edge
build of 2026-10-07 (`26.xx-SNAPSHOT-44feea394`), and two need probe designs run in OpenRocket
24.12.

**Decision.**

1. **#1067: a fin tab is placed by its last `<tabposition>`.** Nine new probe designs in
   `validation/oracles/openrocket/conventions.py` place a 50 mm tab on a 100 mm root by one word,
   by two copies whose words disagree, written in both orders, each 20 mm from its end, and by
   `front` at 10 mm, then `top` at 20 mm. On the five that write two copies, OpenRocket 24.12
   applies the last. It measures `absolute` from the root's leading edge, as
   `front`, and `after` from the root's trailing edge. It saves the place twice with the same
   number, the older word first: `front` then `top`, `center` then `middle`, `end` then `bottom`,
   and `center` then `absolute` or `after`, as each probe's `saved_tabs` records.
   The reader took the first copy, so an `absolute` tab sat 25 mm aft of OpenRocket's on the
   probe, and warned of `absolute` and `after` alone as words it didn't know, which left the
   design unflown. It now reads the last copy and each word as
   OpenRocket does, to 1e-12 m on all nine (`a_fin_tab_is_where_openrocket_puts_it`). The writer
   writes the place back measured from the end the last copy names, so a moved tab reads back
   where the design puts it, and reads the word from `relativeto` alone, as the reader does. Its
   first copy names that same end, so a tab placed by `after` is written back `after`, then
   `after`, where OpenRocket writes `center` first. Both programs apply the second copy, so the
   tab reads back in the same place.

2. **#916: the reading stays; the rule is probed and stated.** OpenRocket 24.12 saves a mass
   component under a mass override with the override's figure in `<mass>` too (openrocket#3398):
   a 0.1 kg part under a 0.5 kg override is saved `<overridemass>0.5</overridemass>`,
   `<overridesubcomponentsmass>false</overridesubcomponentsmass>`, `<mass>0.5</mass>`. Cleared
   before saving, it saves `<mass>0.1</mass>`; cleared after, the file says 0.5 kg and OpenRocket
   weighs 0.5 kg. HPR Sim already read `<mass>` and `<overridemass>` as OpenRocket does, and three
   probe designs now pin it, each probe's center of mass to 1e-9 m
   (`a_mass_override_saved_into_the_mass_is_read_as_openrocket_reads_it`). A file can't say which
   mass was meant, so the [`.ork` page][ork] says to check such a part.

3. **#1353: a `.ork` motor's nozzle exit flies, against sea-level pressure.** OpenRocket 26.xx
   saves `<nozzleexitdiameter>`, in meters, at the end of a `<motor>`. The reader makes it the
   motor's nozzle, with standard sea-level pressure, 101,325 Pa, as the pressure the curve was
   measured at, the [motor page][motor]'s stand-in. A negative exit, or one wider than the case,
   is dropped with a warning, which leaves the configuration unflown. The exit is written back.
   `validation/oracles/openrocket/edge_probes.py` gives the edge build's own example design's
   A8 a 12.3 mm exit, saves it with the exit and without, and flies each in both programs,
   OpenRocket's random seed fixed. Its record, `validation/fixtures/ork/openrocket-edge-probes.json`,
   holds the run of December 16, 2026; the apogees to the nearest 0.1 m:

   | launch site | OpenRocket 26.xx, without; with | HPR Sim, without; with |
   |---|---|---|
   | sea level | 50.4 m; 50.7 m | 51.2 m; 51.4 m |
   | 1,400 m | 51.3 m; 110.1 m | 52.1 m; 110.9 m |

   The exit adds 58.8 m from 1,400 m in both (58.83 m and 58.81 m), so OpenRocket's correction
   takes the same reference pressure; the test
   `a_nozzle_exit_and_aerodynamic_tables_from_openrocket_26_are_read_as_it_writes_them` holds the
   two gains within 0.05 m of each other. A nozzle that size is too wide for an A8: the probe tests
   only the correction.

4. **#879: a design flown on aerodynamic tables is refused, whole.** OpenRocket 26.xx saves a
   simulation's drag and stability tables in its `<conditions>`, as `<draglookup>` and
   `<stabilitylookup>` holding the CSV's lines as `<row>`s, and still names `BarrowmanCalculator`.
   The same script gives the example's first simulation a drag table and a stability table,
   saves it as `tables.ork`, and records those tags. At f93c9d44, the main branch before this
   change, no code in `crates/` reads `<draglookup>` or `<stabilitylookup>` (`git grep` finds
   none), so `hpr sim` flew such a file's parts with the tables unread. Now, when any stored simulation
   flies on a table, every configuration is left out
   (`NotFlown::AerodynamicTables`, checked after every other reason), `--motor` is refused too,
   and the message names the simulation, the table and its file, and says to remove the tables in
   OpenRocket and save again. A stored result flown on a table is no OpenRocket reference
   (`StoredReferenceExclusion::AerodynamicTables`). The tables are recorded and kept with the
   design.

5. **#1552: a fabric over 1 kg/m² is warned of.** The heaviest cloth the parachute industry's
   nylon standard lists, Type III of PIA-C-8021C (2013, §1.2), may weigh at most
   14.00 oz/yd², 474.7 g/m². The bound is about twice that, 1 kg/m². The `.orc` reader warns of a
   surface material over it, as it does of one under 1 g/m², and reads it as written, as
   OpenRocket does; none of the 16 built-in files has one. A `.ork` carries each part's material
   but no parts file, and any warning in its walk leaves the design unflown ([ADR-055][adr-055]).
   So the `.ork` side is a design check instead, `fabric_too_heavy`: a warning on a canopy or a
   streamer cut from such a fabric that no mass override covers, which `hpr sim` prints with the
   other [checks][checks].

**What moved.** No report: the gate's `validate` and `refs` steps regenerated every validation
report, and none changed.

**Alternatives considered.**

- **#879: leave out only the configurations whose simulation names a table.** Rejected: a table
  speaks for the rocket, not for one motor, and a configuration flown with `--motor` or from Python
  would fly the parts' model silently beside it.
- **#879: fly the tables.** Out of this milestone; the message says HPR Sim doesn't yet.
- **#1067: keep the first copy and warn when the two disagree.** Rejected: the probes settle which
  copy OpenRocket applies, so a warning would name an error HPR Sim can fix.
- **#1353: take the reference pressure at the launch site.** Rejected: OpenRocket 26.xx's flights
  above take sea level, and a test stand's elevation is not in the file.
- **#1552: warn in the `.ork` reader.** Rejected: under ADR-055 any warning there leaves the
  design unflown, which would refuse a design that flies as stated.

**Consequences.** [The record][record] lists the five issues closed by this change, and
[its note][note]'s counts follow. The [`.ork`][ork] and [`.orc`][orc] pages, the [motor
page][motor] and [the checks][checks] say what is read and why. [ADR-309][adr-309]'s tab, weighed
as stated, is unchanged; only its place moves. M10.2b27 is next.
