# ADR-425: M10.2b15 in four, and the transonic margin and fins in line (2026-12-13)

- **Status:** accepted; splits [M10.2b15][m10-2b15] ([ADR-414][adr-414] decision 1) into M10.2b15, M10.2b21, M10.2b22 and M10.2b23, each with its own *done when*; meets M10.2b15; changes no sort, tolerance, reference or aerodynamic model
- **Summary:** ADR-414 gave M10.2b15 seventeen stability issues. They print in four places: the transonic margin with fin sets in line, tube fins, the shapes past the base and faster than sound with a flight on an imported normal-force table, and the margin's printed figures. They are more than a session holds, so M10.2b15 is cut in four by those places, and the first is met here. #1198's warning now names four checks of the normal force through Mach 1 not yet made in full (#618, #619, #710, #1346). A new warning names #730 on a rocket with one fin set behind another, as a two-stage stack has, where the margin may read high.

[m10-2b15]: ../decisions-and-roadmap.md#m10-2b15
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-418]: 0418-m10-2b12-in-three-and-the-accelerometers-warnings.md
[adr-422]: 0422-m10-2b13-the-subsonic-drag-warnings.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[hagerty]: ../research/hagerty-tunnel-lift.md#5-two-fin-sets-in-line
[full-paper]: ../research/hagerty-full-paper.md
[tandem]: ../research/tandem-fin-downwash.md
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

M10.2b14's eleven issues took a session; these seventeen are more than one holds.
[ADR-412][adr-412]'s clause reads: "If the record lists more than a session holds, one ADR splits
them, each issue named in one increment." [ADR-414][adr-414] split M10.2b3 by it, and
[ADR-418][adr-418] split M10.2b12, one of those increments, the same way.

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

2. **#1198's warning names four comparisons.** #618 (NASA's four-fin body), #710 (Allen 2001's fin
   pairs and body), #619 (the Basic Finner from Mach 0.78 to 1.29) and #1346 (the fins' transonic
   rise against TN 3671 and DATCOM) each bear on the fins' normal force through Mach 1, where #1198
   already warns: every flight with a margin past Mach 0.8. Each is a comparison not yet made in
   full, so the warning names them as such, as [ADR-422][adr-422] names an issue on another's
   condition. Two choices:

   - **#619 is given its safe side.** Its record gives the band from Mach 0.78 to 1 unscored, and
     HPR Sim's center of pressure forward of the measured one past Mach 1, the safe side. At Mach
     1.077 the gap is beyond the measurement's probable error; at Mach 1.293 it is inside it. The
     warning says the band is unscored and gives the safe side at Mach 1.08 only, so it neither
     claims the margin reads high where #619's own point reads the other way nor gives a sign the
     second point can't settle. It quotes no center-of-pressure figure from those points.
   - **#1346 is one planform's, read by eye.** The 43% rise its record gives is on the Arcas
     Robin's fins. The published charts it is set against were read by eye and the gap is not
     scored, so the warning says "on one fin planform, read by eye", and names TN 3671 and
     DATCOM.

3. **#730 warns on its own condition, by one rule.** Every pair of fin or tube fin sets on the
   same airframe or pod set meets it, on any stages, but two fin sets on one stage whose roots
   overlap along the axis by more than a touch. Those sit side by side at one station, #325's
   place, where #325 warns past four fins. So the only pairs on one body neither warns of are fin sets side by
   side on one stage with four fins or fewer between them, where #325 finds no interference to
   miss. Sets that touch end to end meet #730 (and #325 too, past four fins), as do sets on two
   stages that overlap and a tube fin set beside another, which #325 doesn't count. Both sets of a
   pair are listed. The
   warning holds at any speed, as the measurement is at low speed and nothing in it turns at a
   Mach number. Its text quotes [the note][hagerty] and [the later one][full-paper]: the rocket's
   normal-force slope, its sets summed as HPR Sim sums them, came to 36.6 per radian against 14.8
   to 19.2 measured. On the model's fin stations, sourced from the kit's parts, that puts the center of
   pressure 1.0 to 2.0 calibers forward of the summed one. It says "by as much or more": another
   tunnel's rectangular sets in line at Mach 1.62 read up to 2.6 calibers off ([the downwash
   note][tandem]), so the low-speed figure is no bound. Four things are choices:

   - **Any stage.** A booster's fins behind its sustainer's are the measured case. The warning is
     the flight's, as each stability warning is: it holds whichever phase the flight's least
     margin falls in, the cautious side.
   - **Tube fins count.** Nothing measures a tube fin set in another's downwash, but it flies in
     the same downwash; counting it, behind or beside another set, is the cautious side.
   - **Pods don't cross.** Sets on different pod sets, or a pod's beside the airframe's, are not
     counted: the measurement is of sets in line on one body.
   - **A NaN station counts,** so a broken station can't hide the warning.

   The record's row for #730 keeps its 1.0 to 2.0 calibers, the later note's figure on the kit's
   sourced stations, which rules out the spacing behind the first note's 0.8.

**Alternatives considered.**

- **All seventeen in one increment, as ADR-414 planned.** Rejected: M10.2b14's eleven, none of
  them needing a new warning path, took a session; these need new paths or checks, #672's first.
- **Name #730 inside #325's warning.** Rejected: #325's condition is sets at one station, and
  most pairs #730 holds for, a booster's fins behind a sustainer's among them, meet no part of it,
  so the name would print only where the other issue holds (ADR-414).
- **#730 as the strict other side of #325's overlap,** roots neither overlapping nor touching.
  Rejected: #325 counts one stage and plain fin sets only, so touching sets of four fins or fewer,
  sets on two stages that overlap and a tube fin set beside another would meet neither warning,
  the flattering side.
- **A warning of its own for each of #618, #619, #710 and #1346.** Rejected: their condition is
  #1198's, and four more lines on every transonic flight would say one thing five times.

**Consequences.** Every flight with a margin past Mach 0.8 prints #1198's warning with six more
sentences. A two-stage stack, or any rocket with one fin set behind another, prints #730's
warning at any speed ([the stability warnings][validation]), and so does any other pair of fin or
tube fin sets on one body that doesn't sit side by side on one stage, two tube fin sets beside
each other included. Two and two fin sets side by side on one stage meet neither #730 nor #325. The record marks the five rows
warned, and [its note][note]'s counts follow: 88 of the 146 are warned by name. The roadmap lists
M10.2b21 to M10.2b23 under M10.2b3, each pointing here for its *done when*.

*Amended 2026-12-20 ([#2000](https://github.com/nrdptel/fusionspace-eridanus/issues/2000)):* the
context said "these seventeen, three of them hard" and the summary "Three are hard"; no record names
the three, so both now say only that the seventeen are more than a session holds. The context's
paraphrase of ADR-412 now quotes its clause. #1198's warning now calls #1346 a gap read by eye
beside three comparisons not yet made in full, so the summary says four checks. The consequences
now name the other pairs #730 counts and the side-by-side sets that meet neither warning.
