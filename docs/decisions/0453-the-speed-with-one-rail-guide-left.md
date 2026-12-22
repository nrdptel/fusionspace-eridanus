# ADR-453: The speed with one rail guide left (2026-12-21)

- **Status:** accepted; adds a metric and a printed line; changes no model, no figure already printed, no tolerance and no reference
- **Summary:** `hpr sim` printed one speed off the rail, as the last rail guide leaves. Two competitions' minimums count an earlier, slower instant: with two guides, when one is left and the rocket is first free to turn. On *Getting started*'s rocket the printed 16.2 m/s (53 ft/s) was 29% above that speed, with no warning. The summary now keeps both, and `hpr sim` prints the second as `with one guide left`.

[metrics]: ../physics/metrics.md#heights
[tip-off]: ../physics/flight.md#tip-off
[accuracy]: ../accuracy.md
[certification]: ../stability-for-certification.md#rail-exit-speed
[friction]: ../research/rail-friction-exit-speed.md
[i1201]: https://github.com/nrdptel/fusionspace-eridanus/issues/1201
[i1808]: https://github.com/nrdptel/fusionspace-eridanus/issues/1808

**Context.** The flight already stops its solver where the guide ahead of the last one leaves the
rail, since the rocket pivots on its last guide from there ([tip-off][tip-off]). It kept no speed
there. [#1808][i1808] had pages say that speed is lower. But the
certification page set the printed speed beside a minimum of 25 m/s (82 ft/s), and named no rule for
the instant. The rules do:

- **IREC**, the Spaceport America Cup's guide, bases its minimum on an "effective" rail length, which
  ends at "the instant when only one rail button is connected to the rail" (*Design, Test, &
  Evaluation Guide* 2026 v1.1, §5.3.1 and §5.3.2, p. 12; the same words in 2027 REV P1, p. 19).
- **EuRoC** takes the instant the rocket is first free to turn, in general as the last guide ahead of
  the center of gravity separates (*System Requirements Document* v1.1, RQT-1100, p. 62). With two
  guides that is the same instant.
- **NASA's *Student Launch* handbook** asks for its speed "at rail exit" and says no more.

IREC's own example has buttons 1 ft and 4 ft (0.3 m and 1.2 m) from the bottom on a 17 ft (5.2 m)
rail, so 13 ft (4 m) count and not 16 ft (4.9 m). There, at a steady acceleration, the printed speed is
about 11% higher than the one its rule counts. On a short rail the gap is wider. That is the flattering side of a safety figure:
a rocket can look over a minimum it is under.

**Decision.**

1. **A metric of its own.** `FlightSummary` gains `tip_off_speed_m_s`, the speed of the center of
   mass at the start of tip-off, with its time and height. It is `None` with fewer than two guides at
   different stations, with tip-off turned off, and for a rocket that never got that far. `Flight` in
   Rust and Python, and `hpr sim --json`, carry it under the same name.
2. **Printed under the rail exit speed**, as `with one guide left`, and rounded down as that line is,
   since both stand beside a minimum.
3. **The rail exit speed keeps its meaning**, the last guide leaving, so no figure already printed
   moves.
4. **The pages say which rule counts which instant.** [Flight metrics][metrics] gives both rules,
   and [the certification page][certification] tells a flyer with two or more guides to hold the
   design to the new line. It also says the Cup holds a cluster to its minimum on any single motor
   (2027 REV P1, §5.3.5), where both speeds, flown on all of them, read high.

**Rejected.**

- **Printing the lower speed as the rail exit speed.** The library's event, the comparison with
  MAPLEAF and every printed line so far use the later instant, and NASA's handbook asks for the speed
  "at rail exit". Two lines, each with its name, leave the choice to the flyer's own rules. The
  comparison with RocketPy already reads the earlier instant, since RocketPy stops guiding a rocket
  there ([Accuracy][accuracy]). A test holds the new figure itself to RocketPy's within 0.5%.
- **A warning in place of the figure.** A flyer who holds a design to a minimum needs the number.
- **EuRoC's instant for three or more guides.** Two of them behind the center of gravity make
  EuRoC's instant earlier than this one, so the speed reads high for that rule. The pages say so.
  With two guides the two instants are one.

**Consequences.** The `hpr sim` schema gains one field, and `hpr sim` one line for a design with two
or more guides. A design with no guides is unchanged: its speed is taken as its aft end passes the
top, and [#1201][i1201] warns of it. The rail still has no friction, so both speeds read high by what
a rail rubs off ([the note][friction]). The table `hpr mc --export` writes has the last guide's speed
only. The released 0.2.0 has the single line.
