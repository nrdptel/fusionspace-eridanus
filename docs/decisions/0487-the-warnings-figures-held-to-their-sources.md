# ADR-487: The aerodynamic warnings' figures, held to their sources (2026-12-21)

- **Status:** accepted; finishes what [ADR-451](0451-m10-2b8-the-checklist.md) decision 4 left open under #1812, #1826, #1827, #1828 and #2127; replaces [ADR-180](0180-the-drag-issue-warnings.md) decision 5's words for #222; [ADR-489](0489-a-shape-the-march-cant-turn-costs-its-own-share.md) replaces its words for #2127 and #2169; changes no model, tolerance or reference
- **Summary:** Finishes five issues whose warnings ADR-451 started. Each size they ask a warning to quote is now recomputed by a test from its fixture, research note or model run. Base drag's range grows to 0.024 to 0.101, as a finned body flown free and NASA TP-2638's base were left out. On a 3:1 tangent ogive, #222's message now says most of the gap is HPR Sim's at Mach 1 and 1.1 and OpenRocket 24.12's confirmed defect from Mach 1.3, with HPR Sim still 10% to 22% high at Mach 1.5. A conical flare with a boattail or a second flare behind it now warns as #2127 and names the flare. The two shape warnings give their sizes at zero angle of attack.

[i222]: https://github.com/nrdptel/fusionspace-eridanus/issues/222
[i1812]: https://github.com/nrdptel/fusionspace-eridanus/issues/1812
[i1826]: https://github.com/nrdptel/fusionspace-eridanus/issues/1826
[i1827]: https://github.com/nrdptel/fusionspace-eridanus/issues/1827
[i1828]: https://github.com/nrdptel/fusionspace-eridanus/issues/1828
[i2127]: https://github.com/nrdptel/fusionspace-eridanus/issues/2127
[i2169]: https://github.com/nrdptel/fusionspace-eridanus/issues/2169
[adr-181]: 0181-the-stability-issue-warnings.md
[base]: ../research/cylinder-base-drag.md
[low]: ../research/subsonic-base-drag-low-mach.md
[ogive]: ../research/ogive-wave-drag.md
[spread]: ../research/ogive-drag-reference-spread.md
[bevel]: ../research/beveled-fin-detached-shock.md
[fin]: ../research/fin-wave-drag.md
[boattail]: ../research/steep-boattail-transonic-drag.md

**Context.** A warning's figure is a claim about the simulator's own error. Typed by hand, it goes
stale when the model or the evidence moves: #73's range once quoted a row from before the
boattail's rise moved ([#1827][i1827]). [ADR-451](0451-m10-2b8-the-checklist.md) met release
0.2.0's checklist with a warning on each issue's condition. It left the rest of each *done when*:
tests that tie the figures to their sources, an ogive's sizes, #222's message and the record's rows.

**Decision.**

1. **Each size the five issues ask for is computed in a test.** The boattails' two ranges and the
   ogive's sizes come from the committed drag comparison and the model; OpenRocket's near-zero
   ogive from the committed probes; the bevel's share, the measured bases and the ogive's
   references from tables in the research notes, copied into the tests with their report and the
   note's section. A message's text is matched against the computed figure at the digits it
   prints. Older figures beside them, such as base drag's 17% at Mach 2 and #222's *about twice*,
   keep the sources their warnings cite. The steep boattail's edge is the model's own constant,
   so the two can't part.
2. **Base drag's range takes in the sets the two base-drag notes trace.** ([#1812][i1812])
   The message quoted 0.028 to 0.084 above the measured values on the base area from Mach 0.6 to
   0.9. That left out Hart's finned body in free flight, the nearest of the sets to a rocket, at
   0.067 to 0.101, and NASA TP-2638's strut-held base at 0.024 ([the base drag note][base], [the
   low-Mach note][low]). It now quotes 0.024 to 0.101 and says the bases are near zero angle of
   attack: TP-2638's own at 3.4° puts the rule 0.013 low at Mach 0.71. The flat bases that the
   boattail notes read, such as Compton's, fall inside the range. MIL-HDBK-762's
   Fig. 5-140 points, whose holding is unstated, are left out. So are two levels on
   Hoerner's compiled chart with their bodies unstated: a Johns Hopkins finned
   flight's, about 0.056 at Mach 0.5 to 0.6, would put the rule 0.111 high at Mach 0.6, and a
   smooth projectile's, about 0.23, would put it 0.063 low. The edge stays at Mach 0.6, where every
   traced set with a point there reads the rule high; at Mach 0.5 they part, 0.005 low to about 0.011 high. The low
   side past Mach 1.2 now also names Hart's finless body, which puts the rule 11% low by Mach 1.28.
3. **#222 says whose the gap is, by speed.** ([#1828][i1828], [#222][i222])
   [ADR-180](0180-the-drag-issue-warnings.md) decision 5 had it say that which tool is right is
   unresolved. For a 3:1 tangent ogive's nose it no longer is. At Mach 1 and 1.1, against
   MIL-HDBK-762's ogive, 69% and 79% of the gap is HPR Sim's own excess, #67's. At Mach 1.3 about
   two thirds is OpenRocket's and at 1.5 over four fifths: OpenRocket 24.12 gives 0.0007 there on a
   3:1 nose, a defect its developers confirmed, where a tunnel test and theory give 0.107 to 0.119.
   HPR Sim gives 0.130, so it still reads 10% to 22% high ([the ogive note][ogive], [the reference
   spread][spread]). For airfoil fins it says that a thin one's drag probably reads high,
   scaled from tests of one airfoil section. That is [the fin note][fin]'s inference, and no
   test of a whole fin has settled it, so it gives no size. A thick fin isn't sized. The message keeps its condition, *if
   HPR Sim's drag is high*: near Mach 3 the references' own spread holds a 3:1 nose's value, and
   the fins' side is not measured.
4. **The flare the run took is the one named.** ([#2127][i2127]) The supersonic method takes a
   conical flare only as the last part that carries lift. A boattail or a second flare behind it
   takes the whole body off the method. The switch then named the second flare, or, for a
   boattail, no part ([#2169][i2169]). The shape at fault is the flare ahead of a lifting part,
   which is #2127's condition, so it is now `SupersonicFallback::Flare` with the first flare's
   id. #2169 keeps the shapes with no flare to name: a widening transition leading the body, a
   boattail behind a lip its wake shelters, and the method failing on a body it took. A step in
   radius behind the flare stays #87's, as before.
5. **The two shape warnings are sized at zero angle of attack.** #2127's and #2169's messages quoted
   how far the center of pressure moves at 4°, up to 0.91 and 1.20 calibers. Both of the simulator's
   margins are taken at zero angle, where both move further: 1.67 calibers at Mach 4 with a part
   behind a 2° flare and fins 0.4 calibers in span, and up to 0.78 on a leading transition with fins
   1.11 calibers in span. Neither is a bound: smaller fins move the first further, and the second is
   the largest fins' and the fastest speed's tried. So the flare's message says that smaller fins
   moved it further, and the other's that its size is the largest fins' tried. Both add that the
   static margin does not change, as it is taken at Mach 0. The flight margin counts as well:
   `hpr sim` calls a rocket unstable on either ([ADR-477](0477-a-rocket-is-judged-at-its-own-speed-too.md)),
   so where it reads high, one unstable at its own speed may get no such warning. A size
   quoted at 4° told a reader the flight margin was nearer the method's than it is, so both now give
   the zero-angle size and say the margins are taken there. The tests pin both angles.
6. **One reading is checked and kept.** ([#1827][i1827]) Cubbage's 16° boattail of closure 0.55 at
   Mach 1.2 was read again from his report. His two models read 0.194 and 0.230 there, whose mean
   is the fixture's 0.212, so the row stays as it is ([the steep boattail note][boattail]). Neither
   boattail warning's edge rests on it. Against the lower model alone #72's supersonic range would
   reach +65%, not +54%.

**Alternatives considered.**

- **Moving base drag's edge under Mach 0.6.** Rejected: at Mach 0.5 the traced sets disagree on
  the sign, and by no more than about 0.011.
- **#222's size at Mach 2 and 3 too.** Rejected: at Mach 2 a 3:1 nose is within 6% of NACA's tests
  and theory, but a 5.75:1 one reads 38% high (#706's warning says so on the same flight), and at
  Mach 3 the references span 0.083 to 0.105, HPR Sim's 0.086 inside them.
- **A size for airfoil fins.** Rejected: the note's ratio compares a swept fin with an unswept
  section at the free stream's Mach number, and its size moves with how the sweep is taken.
- **Marching the body past a flare with a part behind it.** That is a model, with evidence of its
  own to find ([#2127][i2127]'s other *done when*); the warning is right until one exists.

**Consequences.** A flight past Mach 1.2 with a boattail behind a conical flare moves from
#2169's warning to #2127's and names the flare. No simulated number moves. Changing a drag
comparison row that a warning quotes, or the rule it scores, now fails a warning's test until its
words are brought up to date.
