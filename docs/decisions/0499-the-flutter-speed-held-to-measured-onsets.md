# ADR-499: The flutter speed held to measured onsets (2026-12-24)

- **Status:** accepted; carries out [M2.11][m2-11] ([ADR-279][adr-279] §1)
- **Summary:** The validation report scores HPR Sim's flutter speed on 92 fins and wings, of 85 published designs from six groups, at the lowest dynamic pressure each was measured to begin fluttering at. Every test read whose report tabulates an onset in air at a small angle and settles one shear modulus is in, whatever its answer, but for those that may be among Martin's own, outlines that aren't trapezoids, and roots cut away or freed as the thing under test. The speed is 76% below to 81% above the onset. Martin's line puts none of them on its safe side, though few are stiff enough to test it. It puts there three of nine more wings seen shaking in flight, each with a doubt attached. No model changes: the errors are reported and pinned, with no tolerance and no correction factor.

[m2-11]: ../decisions-and-roadmap.md#m2-11
[adr-279]: 0279-the-2026-10-17-review-fin-flutter-held-to-measurement.md
[adr-78]: 0078-fin-flutter-by-naca-tn-4197-the-lower-reading.md
[held]: ../physics/flutter.md#held-to-measurement
[readings]: ../physics/flutter.md#readings-where-the-source-leaves-room
[g22]: ../evidence.md#g22
[i-675]: https://github.com/nrdptel/fusionspace-eridanus/issues/675
[onsets-note]: ../research/flutter-measured-onsets.md
[transonic-note]: ../research/transonic-fin-flutter-onsets.md
[laminate-note]: ../research/laminate-fin-flutter-onsets.md
[tests-note]: ../research/fin-flutter-tests.md
[martin-check]: ../research/flutter-onsets-read-for-the-score.md#3-whether-martins-chart-holds-any-of-them

**Context.** HPR Sim's flutter readings rest on D. J. Martin's criterion, NACA TN 4197 (1958). They
reproduced his own examples and nothing else. [ADR-279][adr-279] asked for at least three fins that
other people measured fluttering, from two groups or more, each scored with its sign. Four notes had
since gathered far more than three ([onsets][onsets-note], [transonic][transonic-note],
[laminates][laminate-note], [flight tests][tests-note]), and their ratios ran from 0.14 to above 2. So
which fins to score decides what the headline says, and the rule has to be one that can't pick answers.

**Decision.**

1. **The rule of entry.** A fin is scored if its report tabulates the speed at which flutter began, in
   air and at a small angle to it (3° or less, where the report gives one), and if one shear modulus
   follows from the report's text, its tables, a handbook or lamination theory. Neither its size nor its
   answer keeps it out. Three things do: it may be one of Martin's points (rule 6), its outline isn't a
   trapezoid, which is all eq. 18 takes, or its root was cut away or freed as the thing under test. This
   is wider than fins like a hobby rocket's, on purpose: a limit on size or kind would have dropped the
   largest flattering errors. Tests in Freon are out because a rocket doesn't fly in it. The highest of
   them reads 47% above. What was read and not scored is listed in the report with its reason and, where
   it can be worked out, with what HPR Sim's speed would be over it.
2. **The score is $V_f/V - 1$, at the onset of the lowest dynamic pressure,** in that onset's own air.
   Eq. 18 gives a flutter dynamic pressure that depends on the fin alone, so that onset is where the
   error is highest. The dynamic pressure is the one the report tabulates. A row whose printed pressure,
   density and speed disagree by more than 4% is refused and listed, unless the report's own plot shows
   which one is right: rounding alone makes some rows miss by up to 3.6%, and the two refused rows miss
   by 13% and 19%. A report that doesn't give its air is taken at sea level, which reads low if the air
   was thinner.
3. **The modulus is the one HPR Sim would be given.** A plate's is its material's, and a laminate's is
   both its effective value in twist, $12 D_{66}/t^3$, and its ply's own. A built-up wing's comes from
   its measured twist by Martin's eq. 12. The RAE's swept wings have theirs in the line of flight and
   square to the sweep. Each of these is scored, and the headline is the largest error. Eq. 12 on a flat
   plate would double its modulus and raise its speed by $\sqrt{2}$, a reading HPR Sim doesn't take
   ([readings][readings]). The page and the report say so.
4. **A plate its report says diverged is listed apart,** its divergence speed beside HPR Sim's flutter
   speed, even where the same speed is tabulated as the start of an oscillation. Eq. 18 is a flutter
   criterion. But the page says how far below that speed they failed, since a flier who trusts it is
   misled either way.
5. **A wing seen fluttering at a speed no table settles is held to the line only.** Eight of Langley's
   rocket-flown wings are, and one of the RAE's, whose report couldn't say for certain that its bursts
   were flutter. The side needs the outline and the stiffness, not the speed.
6. **None of them is one of Martin's wings.** He lists none, so this rests on dates and on his chart
   ([the check][martin-check]). His figure 3 is NACA RM L51J30's of November 1951, printed again with
   every solid mark in the same place. All but one of Langley's scored wings were first reported in 1953
   or later. The other, TN 3902's, was reported in May 1951, so he could have used it. It isn't on the
   chart: near its modulus, 4.0 × 10⁶ psi, the chart has one solid mark, 27% below the lowest place
   these wings could take. The RAE's straight wings come from reports it received in 1950 and 1952.
   They would form a row on the chart that isn't there, and he cites neither report. Its tunnel delta, of 1950 too, is off
   the chart's left edge. The wings of rule 5 are later than the chart or absent from it. Langley tests
   from before the chart that can't be ruled out are left out and listed.
7. **No tolerance, and no factor.** The errors don't look like one cause's. The speed reads high on a
   wing in thin air near Mach 1, on plies that couple bending to twist, on a plate turned forward, on
   wings that thin toward the tip and on most built-up wings, and far low on flat metal plates. A factor that brought the worst fin to
   the safe side would divide the speed by 1.81, and read flat plates down to 86% low. Tests pin each
   fin's error and side, so a change in either is seen.
8. **Two calculators run on the same fins.** RocketPy's function has half of eq. 18's constant, so its
   speeds are √2 high. Bennett's agrees within 0.1% once its one different choice is divided out: it
   takes $\varepsilon$ from the outline's centroid, where Martin's constant holds 0.25. On the plates
   turned forward that is negative, and it gives no answer.
9. **The scoreboard's cell is the largest flattering error over the 85 designs.** RocketPy's is measured
   on the same fins. OpenRocket's says its guide lists flutter as a planned feature.
10. **Row [G22][g22] rises from the published formula alone to measured fins that aren't a hobby
    rocket's.** What would settle it is still a hobby fin's own onset, so [#675][i-675] stays open.

**Consequences.**

- [The flutter page][held] now states how far off the speed is, by kind of fin, and which kinds read on
  the flattering side. HPR Sim's advice stands: below Mach 2 the line decides, and the speed alone is not a
  safe line ([ADR-78][adr-78]).
- The line itself can flatter a wing whose stiffness is worked out from one section. Langley's
  steel-inlaid delta reads 0.18 on that, the safe side, and 0.39 to 0.71 on its measured twist. It also
  passes a solid magnesium wing that shook weakly in bending alone, 0.10, which neither the line nor
  eq. 18 claims to cover, and a solid spruce delta that shook in bursts near Mach 1.63, 0.23.
- A new onset is one entry in `validation/fixtures/flutter/measured-onsets.toml`. The two calculators
  have to be run again on it, and a test fails until they are.
