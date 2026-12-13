# ADR-425: M10.2b15 in four, and the transonic margin and fins in line (2026-12-13)

- **Status:** accepted; splits [M10.2b15][m10-2b15] ([ADR-414][adr-414] decision 1) into M10.2b15, M10.2b21, M10.2b22 and M10.2b23, each with its own *done when*; meets M10.2b15; changes no sort, tolerance, reference or aerodynamic model
- **Summary:** ADR-414 gave M10.2b15 seventeen stability issues. They print in four places: the transonic margin with fin sets in line, tube fins, the shapes past the base and faster than sound with a flight on an imported normal-force table, and the margin's printed figures. Three are hard, so M10.2b15 is cut in four by those places, and the first is met here. #1198's warning now names the four checks of the normal force through Mach 1 not yet made (#618, #619, #710, #1346). A new warning names #730 on a rocket with one fin set behind another, as a two-stage stack has, where the margin reads high.

[m10-2b15]: ../decisions-and-roadmap.md#m10-2b15
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-418]: 0418-m10-2b12-in-three-and-the-accelerometers-warnings.md
[adr-422]: 0422-m10-2b13-the-subsonic-drag-warnings.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[hagerty]: ../research/hagerty-tunnel-lift.md#5-two-fin-sets-in-line
[validation]: ../VALIDATION.md#the-stability-warnings

**Context.** [ADR-414][adr-414] gives each of M10.2b3's increments three outcomes for each issue
that [M10.2b2's record][record] lists as flattering, mixed or of unknown sign with no warning. A
warning names the issue wherever HPR Sim prints the number it bears on, with tests on both sides
of its condition. Or a merged fix that meets the issue's own *done when* closes it. Or the record
gains a measurement or a cited source, checked by a physics review, that shows its sign is the safe
one. M10.2b15 holds seventeen: #228, #234, #618, #619, #672, #679, #680, #681, #710, #730, #767,
#1020, #1223, #1249, #1346, #1354 and #1777. None is warned of by name, fixed or shown safe.

A survey on December 13, 2026 read each issue and its row. Their numbers print in four places:

- **The margin through Mach 1, and fin sets in line** (5): #618, #619, #710 and #1346 are checks of
  the fins' normal force through Mach 1 not yet made, on #1198's condition. #730 is a fin set in
  another's downwash, a layout condition beside #325's.
- **Tube fins** (4): #228, #234, #679 and #767, every tube fin set, none warned of yet.
- **Past the base and faster than sound** (4): fins past the body's aft end (#1020), a flare
  (#680) and a boattail or blunt tip (#681) past the supersonic join, and a flight on an imported
  normal-force table (#672). That flight prints no stability warning today
  (`crates/hpr/src/flight.rs` skips them for a table), so #672 needs that path first.
- **The margin's printed figures** (4): the rounding of the margin, the rail-exit speed and the
  descent rate (#1223), the pad's margin and the caliber's label (#1249), where the center of
  gravity comes from (#1354), and the design checks' follow-ups (#1777, whose sort the survey
  doubts: a shoulder drawn too long carries mass aft, which reads the margin low).

M10.2b14's eleven issues took a session; these seventeen, three of them hard, are more than one
holds. ADR-412 lets an increment split once more where its list is more than a session holds, as
[ADR-418][adr-418] split M10.2b12.

**Decision.**

1. **Four increments.** Each *done when* is [ADR-414][adr-414] decision 1's rule over its own
   issues, and each fails on the tree as it stood on December 13, 2026: no issue below was warned
   of by name ([the record][record] marks each `warned = false`).

   - **M10.2b15, the transonic margin and fins in line:** #618, #619, #710, #730, #1346.
   - **M10.2b21, tube fins:** #228, #234, #679, #767.
   - **M10.2b22, past the base, faster than sound and on an imported table:** #672, #680, #681,
     #1020.
   - **M10.2b23, the margin's printed figures:** #1223, #1249, #1354, #1777.

   They keep ADR-414's order, stability before recovery: M10.2b21 to M10.2b23 come after M10.2b15
   and before M10.2b16. M10.2b18 still holds M10.2b3's own *done when*, whole.

2. **#1198's warning names four checks.** #618 (NASA's four-fin body), #710 (Allen 2001's fin
   pairs and body), #619 (the Basic Finner from Mach 0.78 to 1.29) and #1346 (the fins' transonic
   rise against TN 3671 and DATCOM) each bear on the fins' normal force through Mach 1, where #1198
   already warns: every flight with a margin past Mach 0.8. Each is a check not yet made, so the
   warning names them as such, as [ADR-422][adr-422] names an issue on another's condition. Two
   choices:

   - **#619 is given its safe side.** Its record gives two measured points past Mach 1 where
     HPR Sim's center of pressure sits forward of the measured one, the safe side, and the band
     from Mach 0.78 to 1 unscored. The warning says both, so it doesn't claim the margin reads high where #619's own
     points read the other way. It quotes no figure from those points.
   - **#1346 is one planform's.** The 43% rise its record gives is on the Arcas Robin's fins, so
     the warning says "on one fin planform".

3. **#730 warns on its own condition.** A fin or tube fin set flies behind another when their
   roots neither overlap nor touch along the axis, on the same airframe or pod set, on any
   stages. Both sets are listed. It is the other side of #325's overlap: two sets that touch share
   a station, and #325 holds there with more than four fins between them. The warning holds at
   any speed, as the measurement is at low speed and nothing in it turns at a Mach number. Its
   text quotes [the note][hagerty]: the two sets summed as HPR Sim sums them gave 36.6 per radian
   against 14.8 to 19.2 measured, and on assumed fin positions that puts the center of pressure
   0.8 to 2.0 calibers forward of the summed one. Four things are choices:

   - **Any stage.** A booster's fins behind its sustainer's are the measured case. The warning is
     the flight's, as each stability warning is: it holds whichever phase the flight's least
     margin falls in, the cautious side.
   - **Tube fins count.** Nothing measures a tube fin set in another's downwash, but it flies in
     the same downwash; counting it is the cautious side.
   - **Pods don't cross.** Sets on different pod sets, or a pod's beside the airframe's, are not
     counted: the measurement is of sets in line on one body.
   - **A NaN station counts as apart,** so a broken station can't hide the warning.

   The record's row for #730 gave the center of pressure's move as 1.0 to 2.0 calibers; the note
   and the issue give 0.8 to 2.0, so the row now says 0.8 to 2.0, the issue's own evidence.

**Alternatives considered.**

- **All seventeen in one increment, as ADR-414 planned.** Rejected: M10.2b14's eleven, none of
  them needing a new warning path, took a session; three of these need new paths or checks.
- **Name #730 inside #325's warning.** Rejected: its condition is the other side of #325's, so
  no flight meets both for one pair of sets, and a warning that names an issue that doesn't apply
  says less than none (ADR-414).
- **A warning of its own for each of #618, #619, #710 and #1346.** Rejected: their condition is
  #1198's, and four more lines on every transonic flight would say one thing five times.

**Consequences.** Every flight with a margin past Mach 0.8 prints #1198's warning with four more
sentences. A two-stage stack, or any rocket with one fin set behind another, prints #730's
warning at any speed ([the stability warnings][validation]). The record marks the five rows
warned, and [its note][note]'s counts follow: 88 of the 146 are warned by name. The roadmap lists
M10.2b21 to M10.2b23 under M10.2b3, each pointing here for its *done when*.
