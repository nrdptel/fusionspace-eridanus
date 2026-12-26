# ADR-440: M10.2b18 in six, and the rail-exit warnings (2026-12-17)

- **Status:** accepted; splits [M10.2b18][m10-2b18] ([ADR-414][adr-414] decision 1) into M10.2b18 and M10.2b30 to M10.2b34, each with its own *done when*, M10.2b3's own *done when* whole in M10.2b34; meets M10.2b18; changes no sort, tolerance or reference; its decision 3, a warning on a part past the aft end, is replaced by [ADR-466][adr-466]'s fix
- **Summary:** M10.2b18's twenty issues are the last of M10.2b3's. Eighteen are still open with no outcome, more than a session holds. A survey on December 17, 2026 sorted them by where their numbers print, into six increments. The first, the rail, is met here. A flight of a design with no rail button or launch lug now warns that its rail-exit speed is an upper bound, which closes #1201. A flight with guides warns where a part inside the body, an aft shoulder or a fin's tab reaches past the aft end the rail's travel is measured from (#1494). The record also lists #1251 as closed: a fix merged on December 15 met it.

[m10-2b18]: ../decisions-and-roadmap.md#m10-2b18
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-434]: 0434-m10-2b17-in-three-and-the-motors-a-file-names.md
[adr-466]: 0466-every-part-past-the-tube-is-the-rails-aft-end.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[rail]: ../VALIDATION.md#the-rail-warnings
[phases]: ../physics/flight.md#phases

**Context.** [ADR-414][adr-414] gives M10.2b18 twenty issues, and M10.2b3's own *done when*:
every issue [the record][record] lists as flattering, mixed or of unknown sign has one of
[ADR-412][adr-412]'s three outcomes. That is a warning naming it wherever HPR Sim prints the number
it bears on, a merged fix meeting its own *done when*, or a cited source showing its sign safe.
Two of the twenty need nothing more. #1220 closed with a fix, and the record lists it.
#1251 closed on December 15 with pull request #2046, which met its *done when*: the launch line
says `--wind` is the same at every height and points to `--weather`, and `hpr sim` and `hpr mc`
note a `.ork`'s stored site, rod or wind that isn't flown. The record still held its row.

A survey on December 17, 2026 read the other eighteen, their rows and where each number prints:

- **The rail** (2): no guides (#1201), and a part past the aft end (#1494). Both bear on the
  rail-exit speed and read it high.
- **Scattered flights and the Monte Carlo** (3): the apogee's ranges past a weather profile's top
  (#1727), the 95% ellipse at few runs (#1253), and the delay spread the Monte Carlo page gives
  (#1474).
- **The flight's path** (4): a center of gravity off the axis in calm air (#668), an unstable
  sustainer and rod against rail (#670), a motor lit after apogee (#1236), and the normal force
  off the rail in a crosswind (#1538). Each prints through the flight's own warnings.
- **The weather** (4): ERA5's humidity (#595), turbulence (#665), the wind below a table's lowest
  level (#890), and how far a profile is from the launch's time and place (#1263).
- **Python and the guides** (2): checks `hpr sim` makes that Python doesn't (#1239), and the
  optimizer guide's fins within every limit (#1272).
- **Roll damping and the Earth's rate** (3): the Basic Finner's measured roll damping (#1033,
  #1348), and the Earth's rate left out of the rotational equations (#1521).

[ADR-434][adr-434] cut M10.2b17's twelve by the same rule. These eighteen share less code still.

**Decision.**

1. **Six increments.** Each *done when* is [ADR-414][adr-414] decision 1's rule over its own
   issues, and each fails on the tree as it stood on December 17, 2026: no issue below was warned
   of by name ([the record][record] marks each `warned = false`), and none was fixed.

   - **M10.2b18, the rail:** #1201, #1494.
   - **M10.2b30, scattered flights and the Monte Carlo:** #1253, #1474, #1727.
   - **M10.2b31, the flight's path:** #668, #670, #1236, #1538.
   - **M10.2b32, the weather:** #595, #665, #890, #1263.
   - **M10.2b33, Python and the guides:** #1239, #1272.
   - **M10.2b34, roll damping and the Earth's rate:** #1033, #1348, #1521. Also M10.2b3's own
     *done when*, whole.

   M10.2b30 to M10.2b34 follow M10.2b18 in that order, before M10.2b4.

2. **#1201 closes with its warning.** Its *done when* asks for one, and a test on each side.
   `KnownIssue::NoRailGuides` warns on a flight that leaves the rail when the design has no rail
   button or launch lug. It says the rail exit is taken where the aft end passes the rail's top,
   as from a tower, the longest travel the rail allows. So the rail-exit speed is an upper bound and reads high.
   HPR Sim keeps flying a guideless design that way ([Phases][phases]), since a tower guides the
   body to its aft end.

3. **#1494 is warned of, not fixed.** The rocket stands on the aft-most point of its body, its
   outside parts and its nozzles. A part inside the body, a nose cone's or transition's aft
   shoulder, and a fin's tab aren't counted. `KnownIssue::PartPastAftEnd` warns where one reaches
   past that point by more than round-off, 1 nm, the slack the design checks give an internal
   part past its parent's end. Its `parts` name each such part, in the JSON and in Python, and its
   message quotes the farthest's reach. It warns only with guides: without them the travel is the
   rail's whole length, wherever the aft end sits, so #1201 alone holds. The fix, counting those
   parts in the aft end, stays the issue's.

4. **Both are the rail's and hold whatever the drag.** Each is of kind `flight`, with no Mach
   condition, and only on a flight that left the rail. So `hpr sim`, `hpr mc`'s nominal flight,
   `hpr fit`, `hpr compare` and Python's `Flight.issue_warnings` carry them
   ([the rail's warnings][rail]). Python's `MonteCarlo` gave the rail-exit speed with no
   flight's warning, of any issue. It gains `issue_warnings`, the nominal flight's, as `hpr mc`
   warns of them.

5. **Each pins which way it errs.** Two flown tests show the printed speed reads high. The same
   rocket, its mass and drag unchanged, leaves the rail faster with no guides than on its buttons. On
   an aft end 20 mm farther aft, as a part past it would put it, it leaves slower than flown.

**Alternatives considered.**

- **Fix #1494 here.** Rejected for this increment: the fix moves the rail exit of every design
  with such a part, and the reports that fly them, which then need regenerating and reviewing.
  The warning meets ADR-414's rule; the issue stays open for the fix.
- **Give the guide rocket rail buttons.** The guides' example, `level-1.ork`, has no guides, so
  each page that runs it now shows #1201's warning. Rejected: every figure the guides quote from
  it would move, for a warning that is true of the file as drawn. *Fly your .ork* now calls its
  rail-exit speed an upper bound.
- **Warn of #1494 only past a size, such as 1 mm.** Rejected: any overhang reads the speed high,
  and no measurement says which size matters. The warning quotes the reach instead.
- **Fewer, larger increments.** Rejected: the six share little code, and two need research first
  (#1538 needs an independent reference, #1521 a measured cost).

**Consequences.** The roadmap names M10.2b30 to M10.2b34 under M10.2b3 and points here for each
*done when*; M10.2b18's line is archived with this record. [The record][record] lists #1201 and
#1251 as closed by a fix and marks #1494 warned, and [its note][note]'s counts follow: 108 of 124
warned by name, 16 left. Every guide page that runs `level-1.ork` gains #1201's warning line, and
`hpr sim`'s output on it one line on standard error.
