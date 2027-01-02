# ADR-498: A margin with one fin set behind another is given from its low end (2026-12-25)

- **Status:** accepted; adds a low end to a printed margin and changes no flight, tolerance or reference; follows [ADR-425][adr-425]'s decision 3, which gave the warning
- **Summary:** A fin set behind another, as a booster's behind a sustainer's, flies in its downwash and lifts less than it does alone. HPR Sim counts each set as if alone, so such a rocket's margin reads high, by 1.0 to 2.0 calibers on the one low-speed tunnel model. No published method is ready to size that loss below Mach 1. So the margin now comes with a low end, given first: the rear set keeps only a low share of its lift, set from two tunnel tests and theory. The flight itself stays on the sum.

[adr-477]: 0477-a-rocket-is-judged-at-its-own-speed-too.md
[adr-425]: 0425-m10-2b15-in-four-and-the-transonic-margin-and-fins-in-line.md
[guide]: ../physics/aero.md#a-fin-set-behind-another
[downwash]: ../research/tandem-fin-downwash.md
[hagerty]: ../research/hagerty-tunnel-lift.md#5-two-fin-sets-in-line
[stations]: ../research/hagerty-full-paper.md
[fixture]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/aero/fins-in-line.json

**Context.** Barrowman's method, and HPR Sim with it, adds up the fin sets of a rocket as if each flew
alone ([#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730)). Two tunnel tests say how wrong that is.
Hagerty's two-stage model rocket of 1975, at low speed, had a slope of 14.8 to 19.2 per radian where the sum
gives 36.6 ([the readings][hagerty]). That puts its center of pressure 1.0 to 2.0 calibers forward of the summed one on the
kit's 5.0 in spacing ([the stations][stations]). Grigsby's 28 models at Mach 1.62 (NACA RM L51J15, 1952) lose lift the same
way. Since [ADR-425][adr-425] a flight has warned of it, but the margin printed didn't move.

**Decision.**

1. **No method for the downwash is taken up.** None is ready below Mach 1 ([the survey][downwash]):

   | Method | Checked on tandem fins | Why not |
   |---|---|---|
   | NACA Report 1307's rolled-up vortex, as in DATCOM and Missile DATCOM | at Mach 1.62, 0.04 to 0.35 low in the rear set's share | on Hagerty's close pair it keeps 0.63 of the lift, where 0.04 to 0.19 was measured: high, the flattering side |
   | Jones's slender-wing rule (NACA Report 835) | none | keeps 0.29 on Hagerty's model: high again. On equal spans it keeps nothing, under every measured share |
   | Hagerty's own rule, the span outside the front fins | his model alone | keeps 0.16, inside the measured range, but rests on that one model |

   A model that reads high would print a wrong margin with more confidence than the sum does.
2. **The margin gets a low end.** It is the same sum with each rear set at a low share of its lift, set from the two tunnel
   tests ([the table and the rule][guide]): 0.03 in line, the least measured rounded down, and 0.30 for four fins turned
   45° behind four. A pair nothing was measured on, as tube fins, takes 0.03. A rear set that spans wider keeps
   what Jones's rule leaves it, less 0.26, the most a measured share fell under that rule, where that is more. That needs no fewer fins
   than stand ahead of it in all the sets together, those at one angle counted once.
3. **The turned share is under every measured one, on purpose.** Grigsby's turned pairs kept 0.61 or more near 0°, at Mach 1.62
   alone. Two of them fell to about 0.52 at 7° to 9°. Nothing was measured on one at low speed, where Hagerty's fins in line lost
   0.25 more than Jones's rule says. So it takes that rule's 0.56 less the same 0.26.
4. **It is a low end, not a bound.** Few models stand behind it, and one share serves every Mach number. The page and the
   message say so.
5. **The high margin can't be read alone.** The low end sits inside each margin's record, so it goes wherever the margin
   does: `hpr sim`'s text and JSON, a flight's summary in Rust and Python, and `hpr::request`'s report. The text prints a range,
   low end first. `hpr mc` prints the low ends' table first, and its JSON and export hold each low end beside the high figure.
   A call that returns one number, `static_margin_cal`, returns the low end.
   The app says how low each margin it shows can go, in the note under them.
   The margin at the flight's own Mach number ([ADR-477][adr-477]) has its own low end, by the same rule: in the three least
   flight margins of a summary, in `hpr sim`'s `flight margin` line and in `hpr mc`'s column. Each of those prints where the
   margin or its low end reads lower than the static one's.
6. **The flight stays on the sum.** So do the triggers of the unstable flag and the [#670](https://github.com/nrdptel/fusionspace-eridanus/issues/670) warning, which describe the flight that was flown.
   Their messages quote the low end first, that of the margin that is below zero: the static one or the one at the flight's own Mach number.
   Where only the low end is below zero, the text says the rocket may be unstable.
7. **One rule says which set is behind which,** shared by the warning and the low end: the set whose root's middle lies further aft.
   With several rear sets the low end cuts them from the tail forward, one after another, and keeps the least margin any of these gives.

**What it is worth.** `cargo xtask aero` writes [the comparison][fixture]. All 56 of Grigsby's measured margins lie between the low end and the
sum, and so do six fits of Hagerty's one lift test. The low end lies 0.20 to 1.89 calibers under Grigsby's margins and 0.06 to 0.72 under
Hagerty's. Its margins are kept to six decimals, where the platforms agree. The sum lies 0.13 to 2.59 and 1.31 to 1.97 over them. The shares were set from these same models, so this is no
independent check. Hagerty measured no moment, so his center of pressure is worked out from the lift, on the kit's stations. His least share is 0.04 ± 0.08 (one
standard error). One error lower that fit's margin would be 0.35 calibers under the low end; a share of 0 takes off 0.14 more than 0.03.

**What the low end would do to a flight.** It can turn a flight that stands into one that tumbles. The synthetic two-stage rocket, flown whole
from a 6 m rail in a 5 m/s wind, leans 2.4° at burnout and reaches 2,455 m, with a least margin of 0.97 calibers. With the booster's fins at
their 0.03 the least margin is −1.71 calibers. The rocket turns over under power. It stops climbing at 84 m with its motor still burning, and is 135° from the vertical at burnout. The
force table it flies on ends at 15°, so 84 m sizes the difference and predicts nothing. The low end is for reading a margin with caution. Flown,
it would give an apogee far too low, the wrong side for a waiver, on a rocket that may well be stable. So the flight keeps the sum. The figures
are held by the test `the_low_end_would_move_a_two_stage_flight_this_far`.

**Rejected.**

- **Flying the low end.** A flight on it would turn less into the wind and fly on, or tumble, for a loss that is sized near 0°. In line, the
  share grows with angle: a third at 23° on Hagerty's model, 0.85 at 12° on Grigsby's.
- **Grigsby's own least share for each kind:** 0.41 for pointed fins in line, 0.61 turned, 0.74 for both. They hold at Mach 1.62 near 0°,
  and a static margin is taken at Mach 0. Even at Mach 1.62 two of the 56 measured margins came out below such a low end, by 0.08 and 0.01
  calibers: a share of the lift isn't quite a share of the moment.
- **One share of 0.03 for every pair.** It is lower still. On Grigsby's turned models it puts the low end 1.7 to 2.8 calibers under the measured margin, against 0.8 to 1.6 at 0.30.
- **Taking a wider rear set at 0.03.** Small fins ahead of large ones would read as if the tail were almost gone.

**Consequences.** A two-stage design's JSON and summary carry a new `low_end` in each margin, `null` on every other rocket. `hpr mc`'s JSON and
export gain columns. `static_margin_cal` falls on such a rocket and doesn't move on any other. An optimizer that holds
that number above a floor now holds the low end. #730 is met. Interference between sets side by side
([#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325)) and freeform fins ([#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326)) stay as they were.
