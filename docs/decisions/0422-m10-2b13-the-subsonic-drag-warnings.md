# ADR-422: M10.2b13, the subsonic drag warnings (2026-12-12)

- **Status:** accepted; meets [M10.2b13][m10-2b13] ([ADR-414][adr-414] decision 1); changes no sort, tolerance, reference, drag model or report's data
- **Summary:** Ten open issues bear on HPR Sim's drag, nine below the speed of sound and #1514 past it: a fin's edges and its junction with the body, its friction, a square trailing edge, a rail button's screw head, a drawn step in radius, the base behind a boattail and the finish. Each is now named by a warning on every flight that meets its condition, and on the fit and comparison of such a flight. Six are new warnings. Four are named in the warning of an issue that holds on the same condition, so a finned rocket prints two more lines rather than six.

[m10-2b13]: ../decisions-and-roadmap.md#m10-2b13
[adr-163]: 0163-the-second-pass-products-and-priorities.md
[adr-180]: 0180-the-drag-issue-warnings.md
[adr-190]: 0190-the-friction-and-freeform-fin-warnings.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[excrescence]: ../research/excrescence-drag.md
[validation]: ../VALIDATION.md#operating-envelope
[i18]: https://github.com/nrdptel/fusionspace-eridanus/issues/18
[i69]: https://github.com/nrdptel/fusionspace-eridanus/issues/69
[i484]: https://github.com/nrdptel/fusionspace-eridanus/issues/484
[i585]: https://github.com/nrdptel/fusionspace-eridanus/issues/585
[i614]: https://github.com/nrdptel/fusionspace-eridanus/issues/614
[i782]: https://github.com/nrdptel/fusionspace-eridanus/issues/782
[i858]: https://github.com/nrdptel/fusionspace-eridanus/issues/858
[i864]: https://github.com/nrdptel/fusionspace-eridanus/issues/864
[i870]: https://github.com/nrdptel/fusionspace-eridanus/issues/870
[i1514]: https://github.com/nrdptel/fusionspace-eridanus/issues/1514
[i1572]: https://github.com/nrdptel/fusionspace-eridanus/issues/1572

**Context.** [ADR-414][adr-414] gives M10.2b13 ten issues: #69, #484, #585, #614, #782, #858,
#864, #870, #1514 and #1572. [M10.2b2's record][record] sorts one of unknown sign, two flattering
and seven mixed, and none was named by a warning. Each needs one of [ADR-412][adr-412]'s three
outcomes: a warning naming it wherever HPR Sim prints the number it bears on, a merged fix, or
evidence that its sign is safe. None has a fix ready: #864's and #870's need new drag terms with a
cited law, and #858 waits on #614's runs. None has evidence of a safe sign: drag that reads low
flatters a charge on a fixed delay ([the note][note] §2), and that is the side most of them read.
So each gets a warning. `crates/hpr-sim/src/issues.rs` already warns of drag issues by number
([ADR-180][adr-180]), and the fit and the comparison carry a flight's warnings
([ADR-163][adr-163] §4, M10.2b1), so the warnings go there.

**Decision.**

1. **Six new warnings, and #18's names two more.** Each is a `KnownIssue` of kind drag, raised
   only on HPR Sim's own drag (a flight on a drag table or model of its own meets none):

   | issue | its condition | which way the drag leans |
   |---|---|---|
   | [#858][i858], naming [#614][i614] | a fin set or a tube fin set (its walls take the square edges' rules), on any flight | high at a square or round leading edge, low at a square trailing edge |
   | [#69][i69], naming [#484][i484] | a fin set or a tube fin set, on any flight | the junction high below Mach 0.8, the chord's friction low; past Mach 0.8 the message adds the junction's low side near Mach 1 |
   | [#1514][i1514] | a square-edged fin set, past Mach 1 | low |
   | [#870][i870] | a rail button with a screw head above zero, on any flight | low |
   | [#864][i864] | a step in radius between two body parts (decision 3), on any flight | high |
   | [#1572][i1572] | a base the boattail rule relieves, on any vehicle the flight flies | unknown |
   | [#18][i18], now naming [#585][i585] and [#782][i782] | every flight, as before ([ADR-190][adr-190]) | high on a finish smoother than drawn, low on a bare print rougher than drawn |

   The figures each message quotes are its issue's own. [The list of drag warnings][validation]
   gives each, and the Aerodynamics page's drag limits link each one's research note.

2. **One warning per condition.** Where two issues hold on the same condition, bear on the same
   number and read from the same evidence, one warning names both. #585 and #782 hold wherever
   #18 does; #614 sizes #858's terms against the flights; #484's friction is the fin term beside
   #69's junction. One warning each would print seven lines on every finned rocket, four of them
   on the condition of another. The JSON's `issue` stays the warning's own number. The message names the
   other, and the record's check finds that name in the printed text, as it does for warnings
   outside `issues.rs`. ADR-414 rejected one warning naming issues whose conditions differ; these
   share theirs.

3. **A step's condition.** The drag buildup charges a step up a flat face's drag and a step down
   a base's, wherever a body part's fore radius differs from the aft radius of the one ahead, on
   the airframe or in a pod set. A pod's first part and the nose's tip are no steps.
   - **A step up warns at any height.** Below Mach 1 a forward step taller than the boundary layer
     still measured about 0.41 against a flat face's 0.87 (NASA TR R-100, p. 11, Fig. 4, from
     #864's comment of 2026-12-09).
   - **A step down warns when it is shorter than the layer at its station.** The layer is
     Hoerner's flat plate, `δ = 0.154 x Re_x^(−1/7)` ([the excrescence note][excrescence] §1),
     `x` from the front of the airframe or pod, `ν` 1.5e-5 m²/s, at the flight's top Mach number
     times standard sea-level air's speed of sound. A taller step down is a base, which the rule
     fits.
   - **The top speed gives the thinnest layer the flight has.** A step down under it is inside the
     layer the whole flight. One between it and a slower speed's layer is inside it only while the
     rocket is slower and its drag smaller. At the layer's height, #864's own done-when has the
     step law meet the base rule, so a step near it is charged about right. `δ` goes as
     `V^(−1/7)`: halving the speed thickens it by 10%.
   - **A NaN radius, station or speed warns,** so a broken number can't hide one.

4. **The base behind a boattail is each vehicle's own.** #1572 warns when the drag buildup gives
   a base relief below Mach 0.8 from a boattail ahead of it: a source with a share of the flow
   whose base pressure ratio at Mach 0 is under 1. A step down's corner, a boattail of no length,
   gives none. The flight reads the stack and each sustainer it flew, since a sustainer's tail is
   no base on the stack. Every flight is below Mach 0.8 for a time, so it warns at any speed.

5. **What drag that reads low flatters.** The message of each warning this record adds or
   extends whose drag may read low says so in one phrase: the apogee and top speed read high, and where a fixed delay fires soon
   after apogee the deployment speed reads low. That is the sort's own reading ([the note][note]
   §2), which moved #484, #870 and #1514 from safe to mixed.

6. **What the conditions don't read.** As the drag warnings before them, none reads a part's
   stated drag: a part whose drag the file states still warns of its shape. That over-warns, the
   safe side. #585's own claim holds where a part's friction is on the fully rough branch; its
   warning, #18's, holds on every flight, which over-warns a smooth finish drawn as smooth.

7. **The record.** The ten rows are marked `warned`, each naming the warning; [the note][note]'s
   counts become 72 of 146 warned and 74 not.

**Alternatives considered.**

- **One warning an issue.** Rejected (decision 2): seven lines on every finned flight, four of
  them on the condition of another.
- **A list of the other issues' numbers in the JSON.** Not now: the message names them, and the
  `issue` field keeps one number a warning, as every reader of it expects. A field can be added
  if a reader needs the numbers apart.
- **A step down by the layer at a slow speed, or at every speed.** Rejected (decision 3): the
  layer thickens without bound as the rocket slows, so every step down would warn, bases
  included.
- **#585 only where a part's friction is roughness-limited at the top speed.** Rejected: #782,
  on the same warning, holds at any finish, and #18 warns on every flight anyway.
- **A fix for #870 or #864.** Not in this increment: each needs a cited law with its range and a
  test against it, the issue's own done-when.

**Consequences.** A finned flight prints two more drag warnings, #858's and #69's, and #18's is
longer; a design with a drawn step, a proud screw head, a square fin past Mach 1 or a boattailed
base prints one more for each. The pages that quote `hpr sim`'s output are rewritten from it. The
JSON's shape is unchanged; its `issue` numbers gain 69, 858, 864, 870, 1514 and 1572. M10.2b14
takes the faster-than-sound drag issues next.
