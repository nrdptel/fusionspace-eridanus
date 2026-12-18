# ADR-441: M10.2b30: few landings' ellipses, the scattered flights past the top, and the delay in flight (2026-12-17)

- **Status:** accepted; meets [M10.2b30][m10-2b30] ([ADR-440][adr-440] decision 1); closes [#1253][i1253], [#1474][i1474] and [#1727][i1727], each by a fix that meets its own *done when*; changes no sort, tolerance or reference
- **Summary:** [ADR-440][adr-440] gave M10.2b30 three issues, each with a number a reader plans by and nothing to say where it may read on the flattering side. All three close with fixes. From fewer than 50 landings, `hpr mc` now says under its ellipses how much of the next flight the plain ones hold: from 10 landings the 95% ellipse holds 84.9% of it. `hpr sim` checks the 1,000 scattered flights behind its apogee's ranges against a `--weather` profile's top, as `hpr mc` checks its own. The Monte Carlo page gives the delay's spread in flight, 1.03 s on 30 logged flights, beside the test stand's 0.2 to 0.9 s.

[m10-2b30]: ../decisions-and-roadmap.md#m10-2b30
[adr-440]: 0440-m10-2b18-in-six-and-the-rail-exit-warnings.md
[adr-414]: 0414-m10-2b3-in-ten-the-warnings-by-where-their-numbers-print.md
[i1253]: https://github.com/nrdptel/fusionspace-eridanus/issues/1253
[i1474]: https://github.com/nrdptel/fusionspace-eridanus/issues/1474
[i1727]: https://github.com/nrdptel/fusionspace-eridanus/issues/1727
[record]: ../research/flattering-side-sort.toml
[note]: ../research/flattering-side-sort.md
[ellipses]: ../monte-carlo.md#landing-ellipses
[numbers]: ../monte-carlo.md#choosing-the-numbers
[delay]: ../pick-a-motor.md#choose-the-delay
[logs]: ../research/delay-offset-in-flight-logs.md
[top]: ../cli.md#what-the-profile-leaves-out

**Context.** [ADR-414][adr-414] decision 1's rule asks each issue for one of three outcomes: a
warning naming it wherever its number prints, a merged fix that meets its own *done when*, or a
cited source showing its sign safe. M10.2b30's three are in [the record][record] as flattering
(#1253, #1474) and of unknown sign (#1727), none warned. Each issue's own *done when* is small and
says what the output or the page must say, so a fix is the shorter road for each.

**Decision.**

1. **#1253: the plain ellipses' share of the next flight.** For normal landings, an ellipse of
   scale `k` about `n` landings' mean and covariance holds the next flight with the chance
   `1 − (1 + k² n / (n² − 1))^(−(n − 2)/2)`. That is the `F` distribution the next-flight ellipse
   already inverts, read the other way, and `prediction_level` gives it. With the plain 95%
   ellipse's `k² = 2 ln 20` it gives the issue's figures, each to the nearest tenth: 70.3%, 84.9%, 90.6% and 94.2% from 5,
   10, 20 and 100 landings. A test checks it by hand, as the inverse of the prediction scale, and
   against 20,000 simulated next flights each at 3, 5 and 20 landings.
   - **The note's line is 50 landings,** the issue's own example. From 49 landings the 95%
     ellipse holds under 93.4% of the next flight. The line counts landings, not runs: the ellipses are
     fitted to the landings, so a run of 100 with 60 failed has a 40-landing ellipse.
   - **The note gives each plain ellipse's share, rounded down,** the side that says it holds
     less. It points to the `95%, the next flight` row for where the next flight lands. With two
     landings there is no next-flight row; the note says two landings can't size the share.
   - **The JSON gives the share** on each plain ellipse as `next_flight_share`, from 3 landings on, and
     `null` on the next-flight ellipse, whose level is that share.

2. **#1727: the scattered flights past the top.** `hpr sim` flies 1,000 flights more, each to its
   apogee, for the apogee's ranges. Where any rises past the `--weather` profile's top level, a
   warning at the profile's file says how many did, of how many reached an apogee, how high the
   highest went and how far past, and whether the flight itself stayed below. Those that reached
   no apogee are counted as unread, as in `hpr mc`. The warning has its own words, not `hpr mc`'s:
   these flights stop at their apogees, so what the held wind does to a landing doesn't apply to
   them. Their apogees were flown in air and wind the profile doesn't give. No warning comes when
   every scattered flight stays under the top, whatever the flight did; the flight's own warning
   covers it.

3. **#1474: the delay's spread in flight.** The page change alone; no default changes. [Choosing
   the numbers][numbers] gives the test stand's 0.2 to 0.9 s and, beside it, the flights' figure:
   30 logged flights of 12 motor types had a standard deviation of 1.03 s about their labels,
   0.49 s within one type ([the note][logs]). A spread fitted to the stand's firings held 21 or 22 of
   the 30 in its 90% interval. The page says 26 of the 30 were model motors. [Choose the delay][delay]
   says the `delay` line's band is the code's tolerance, not an interval that holds a stated share
   of firings: in flight, 9 of 69 fired outside it, 13%, between 6.1% and 23.3% at 95% confidence.
   `--delay-sd` stays 0, and the design-file spreads behind `hpr sim`'s ranges scatter no delay.

**Alternatives considered.**

- **Print the share at every count.** Rejected: from 100 landings, the default run, the 95%
  ellipse holds 94.2% of the next flight, and a note on every run would say less than the
  next-flight row beside it. The JSON carries it from 3 landings on.
- **Count runs, not landings, for the note's line.** Rejected: the ellipses are drawn from the
  landings, and a run whose flights fail has fewer.
- **Give `hpr sim` `hpr mc`'s message.** Rejected: its last clause is about the landing's drift,
  and `hpr sim`'s scattered flights end at their apogees.
- **Make `--delay-sd` default to 1 s.** Rejected by the issue's own *done when*: a default would
  move every run's deployment, and the delay scatters nothing unless a charge fires on it.

**Consequences.** [The record][record] lists #1253, #1474 and #1727 as closed by fixes, and
[its note][note]'s counts follow: 108 of 121 warned by name, 13 left for M10.2b31 to M10.2b34.
`hpr mc --json` gains `next_flight_share` on each ellipse. A `hpr sim` run with `--weather` can
print one more warning for each top level its scattered flights pass, at the profile's file ([what the profile leaves out][top]). M10.2b31, the
flight's path, is next.
