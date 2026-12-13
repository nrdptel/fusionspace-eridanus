# ADR-423: M10.2b14, the fast drag warnings (2026-12-12)

- **Status:** accepted; meets [M10.2b14][m10-2b14] ([ADR-414][adr-414] decision 1); changes no sort, tolerance, reference, drag model or report's data
- **Summary:** Of eleven open issues, ten bear on HPR Sim's drag near and past the speed of sound and one on its top Mach number, which reads low against RocketPy's. The drag's are an ogive's supersonic pressure drag, the base below Mach 1 and while a motor burns, the whole drag faster than sound, and the transonic peak. Each is now named by a warning wherever a flight meets its condition. Four are new warnings. Seven are named in the warning of an issue that holds on the same condition. Every flight on HPR Sim's drag prints two more lines, and one on a drag table of its own one more.

[m10-2b14]: ../decisions-and-roadmap.md#m10-2b14
[adr-163]: 0163-the-second-pass-products-and-priorities.md
[adr-180]: 0180-the-drag-issue-warnings.md
[adr-201]: 0201-the-unknown-signs.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[adr-422]: 0422-m10-2b13-the-subsonic-drag-warnings.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[base-low]: ../research/subsonic-base-drag-low-mach.md
[power-on]: ../research/power-on-base-drag.md
[hot-jet]: ../research/hot-jet-subsonic-base.md
[ogive]: ../research/ogive-wave-drag.md
[ogive-slender]: ../research/ogive-wave-drag-slender.md
[ogive-spread]: ../research/ogive-drag-reference-spread.md
[report]: ../../validation/reports/latest.md
[validation]: ../VALIDATION.md#operating-envelope
[top-mach]: ../VALIDATION.md#the-top-mach-warning
[i68]: https://github.com/nrdptel/fusionspace-eridanus/issues/68
[i616]: https://github.com/nrdptel/fusionspace-eridanus/issues/616
[i622]: https://github.com/nrdptel/fusionspace-eridanus/issues/622
[i633]: https://github.com/nrdptel/fusionspace-eridanus/issues/633
[i635]: https://github.com/nrdptel/fusionspace-eridanus/issues/635
[i667]: https://github.com/nrdptel/fusionspace-eridanus/issues/667
[i678]: https://github.com/nrdptel/fusionspace-eridanus/issues/678
[i706]: https://github.com/nrdptel/fusionspace-eridanus/issues/706
[i709]: https://github.com/nrdptel/fusionspace-eridanus/issues/709
[i913]: https://github.com/nrdptel/fusionspace-eridanus/issues/913
[i1019]: https://github.com/nrdptel/fusionspace-eridanus/issues/1019
[i1513]: https://github.com/nrdptel/fusionspace-eridanus/issues/1513
[i1514]: https://github.com/nrdptel/fusionspace-eridanus/issues/1514

**Context.** [ADR-414][adr-414] gives M10.2b14 eleven issues: #616, #622, #633, #635, #667, #678,
#706, #709, #913, #1019 and #1513. [M10.2b2's record][record] sorts four flattering (#635, #706,
#709, #1019), five mixed (#616, #622, #633, #913, #1513) and two of unknown sign (#667, #678).
None was named by a warning; #68's and #222's covered part of some conditions without naming
them. Each needs one of [ADR-412][adr-412]'s three outcomes: a warning naming it wherever HPR Sim
prints the number it bears on, a merged fix, or evidence that its sign is safe.

None has a fix ready. #706 needs a supersonic method chosen between two the notes weigh; #633's
rule waits on measurements that #667's flight reads the other way; #1513's and #1019's causes are
not found. #616, #622, #635, #709 and #913 ask for a reference pinned or a bias sized, each a
validation case of its own, and #678 for a file no one has published. None has evidence of a safe
sign. So each gets a warning or a name in one, in `crates/hpr-sim/src/issues.rs`, which the fit
and the comparison carry ([ADR-163][adr-163] §4).

**Decision.**

1. **Four new warnings, and two old ones name three more.** The first three are drag warnings,
   raised only on HPR Sim's own drag; #1019's is a flight warning:

   | issue | its condition | which way it leans |
   |---|---|---|
   | [#706][i706], naming [#616][i616] | an ogive nose, or an ogive transition widening aft (a shoulder), past Mach 1 | high; past Mach 1.98 the message adds the low side |
   | [#913][i913], naming [#633][i633] and [#667][i667] where a motor burned | every flight on HPR Sim's drag | low; past Mach 0.5 the message adds the high side; #633's case rule low, #667's powered flights high from Mach 0.8 to 1.8 |
   | [#1513][i1513], naming [#678][i678] | every rocket, past Mach 1 | high; the low side #678's up to Mach 1.077 and the Basic Finner's past it |
   | [#1019][i1019] | every flight, whatever its drag | the top Mach number low |
   | [#68][i68], now naming [#635][i635] and [#709][i709] | every rocket past Mach 0.8, as before | high |
   | [#1514][i1514], now naming [#622][i622] | a square-edged fin set past Mach 1, as before | low |

   The figures each message quotes are its issue's own or its research note's. [The list of drag
   warnings][validation] gives each, and the Aerodynamics page's drag limits link each note.

2. **Each edge is the last Mach number measured on a side,** as #68's turns past Mach 1.2. Edges
   are exclusive, as every warning's are.
   - **#913, Mach 0.5.** Against NASA TP-2638's full-scale flat base, Fleeman's rule reads 0.021
     low at Mach 0.30 and 0.005 low at 0.50, then 0.024 high at 0.71 and 0.035 at 0.82; with three
     more tests it reads 0.02 to 0.04 low from Mach 0.06 to 0.30 ([the note][base-low]). Every flight is slower than Mach 0.5 for a while, so every flight
     warns of the low side; one past 0.5 adds the high side.
   - **#706, Mach 1.98.** The high readings run to Mach 1.98: 28% at Mach 1.44 on Report 1386's
     2.93:1 nose, 38% (22% to 60%) on RM A53E01's 5.75:1 nose at 1.98. At 1.98 a 3:1 nose reads
     2% to 3% under TN 3716's (inside its ±0.005), and theory at Mach 3 sits 6% to 7% under
     ([the notes][ogive]; [slender ogives][ogive-slender]; [the spread][ogive-spread]). So a flight
     past 1.98 adds the low side.
   - **#1513, Mach 1.077.** The Basic Finner's drag, its wedge fins' drag taken from published
     figures as HPR Sim can't draw them, read 10.1% high at Mach 1.077 (−9.5% to +17.1% across
     those figures' spread), 3.5% low at 1.293 and 16.5% to 21.3% low from 1.832 to 3.147. A
     flight past 1.077 adds that low side.
   - **#678, Mach 1.** On RocketPy's Calisto, HPR Sim's drag reads 10.1% under RASAero II's at
     Mach 1.05 and 5.1% to 14.9% under from Mach 1.2 to 2.0, a code's curve no measurement checks
     (*Drag against RASAero II through Mach 2*, Aerodynamics). Every #1513 warning names it, and up
     to Mach 1.077, where the Basic Finner gives no low side, it gives that side.

3. **#913 names #633 and #667 only where a motor burned.** Both are about the base while a motor
   burns; a flight with a liftoff, an ignition or a burnout has burned one. A payload dropped with
   nothing to burn meets the base rule but neither of them. The warning carries that as its
   detail (`IssueDetail::MotorBurned`), so the condition is the flight's, not the message's.

4. **#1019 warns on every flight, at no edge.** Its 0.235% is the largest of nine flights, not a
   bound: a tenth flight can read lower. Its message says that
   a flight just under any edge may be past it, which covers every edge at once. It is no drag
   error, since the top speeds agree within 0.052%, so it is a flight warning and prints on a
   flight on a drag table of its own too ([ADR-201][adr-201]'s kind). A test reads
   [the committed report][report] and fails if either figure moves.

5. **#1019's probe.** The cause was sought and not found. The harness refines each peak by
   golden-section search rather than reading a sample (`crates/hpr-validate/src/run.rs`), so
   sampling doesn't explain the gap. The issue's comment records what else was ruled out.

6. **One warning per condition, as [ADR-422][adr-422] decided.** #635 and #709 bear on #68's
   transonic drag on every rocket past Mach 0.8; #622 would size #1514's term; #616 would score
   #706's nose; #633 and #667 are the base #913 rules on; #678 is #1513's drag past Mach 1
   against another code. The JSON's `issue` stays the warning's own number, and the record's check finds
   each name in the message's source.

7. **The record.** The eleven rows are marked `warned`, each naming its warning; [the note][note]'s
   counts become 83 of 146 warned and 63 not.

**Alternatives considered.**

- **#913 only past Mach 0.71,** where its high side starts. Rejected: the low side holds on every
  flight, and drag that reads low flatters a charge on a fixed delay, whose deployment speed then
  reads low ([the note][note] §2).
- **#1019 only near an edge.** Rejected (decision 4): its size is a sample's largest, and the
  edges it bears on are every warning's, the envelope's and the validated range's.
- **#678 only past Mach 1.2,** where Niskanen's supersonic band starts. Rejected: its rows read
  under from Mach 1.05, and up to Mach 1.077 #1513 would print no low side.
- **#678 past Mach 0.8.** Rejected: below Mach 1 its rows straddle zero.
- **A fix for #633,** the nozzle exit's area off the base. Not here: #633's own done-when chooses
  a rule from the measurements, and #667's flight measured a base thrust the exit rule doesn't
  give.
- **One warning an issue.** Rejected (decision 6): seven more lines, each on another's
  condition; every flight that burns a motor would print two of them, #633's and #667's.

**Consequences.** Every flight on HPR Sim's drag prints two more warnings, #913's and #1019's;
a flight on a drag table of its own prints #1019's. A flight past Mach 1 prints #1513's, and one
with an ogive nose or shoulder past Mach 1 #706's. #68's and #1514's messages are longer. The
pages that quote `hpr sim`'s output are rewritten from it. The JSON's shape is unchanged; its
`issue` numbers gain 706, 913, 1019 and 1513. M10.2b15 takes the stability issues next.
