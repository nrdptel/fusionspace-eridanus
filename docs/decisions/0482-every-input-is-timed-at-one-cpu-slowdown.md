# ADR-482: Every input is timed at one CPU slowdown (2026-12-30)

- **Status:** accepted; amends [ADR-232][adr-232] (the CPU slowdown the inputs are timed at) and [ADR-410][adr-410] decision 5 (how [#504][i504] is worked on)
- **Summary:** The site's speed check slows the CPU so that any machine stands in for one phone, by a factor from a JavaScript benchmark. The benchmark says one CI runner is over twice as fast as another, but the speeds they draw a page at differ less. So a fast runner, slowed more, took longer over the same tap, and a page near the limit passed on one runner and failed on the next. Pages still load at the machine's own factor. The taps and keys are now timed at 15 times or more on every machine: the most a CI runner had been slowed, so no input is timed more easily than before.

[adr-232]: 0232-the-pages-vitals-measured.md
[adr-410]: 0410-the-site-checks-on-any-runner.md
[i462]: https://github.com/nrdptel/fusionspace-eridanus/issues/462
[i504]: https://github.com/nrdptel/fusionspace-eridanus/issues/504
[speed]: ../writing.md#how-fast-the-pages-load

**Context.** The [speed check][speed] loads each page of the guide in headless Chrome as a mid-tier phone,
presses Tab, taps the menu button twice, and holds the slowest answer (Interaction to Next Paint, INP) to
200 ms. It slows the CPU by a factor taken from the machine's BenchmarkIndex, a JavaScript benchmark.
[#504][i504] reported that the verdict followed the runner. [ADR-410][adr-410] made the tap cheaper and
measured why, but left the factor alone: setting it by drawing speed needs a phone's drawing speed, which
nobody here has measured.

A sample of CI's logs from December 8 to 24, 2026, after that change, gave 570 readings of a part's slowest INP.
They come from 174 run attempts, runs 47958570520 to 51644210894:

| CPU slowed (times) | Parts | Median of the slowest INP | Most | Median carried to 15 times, no fixed part | The same, 25.6 ms fixed |
|---|--:|--:|--:|--:|--:|
| under 7 | 168 | 56 ms | 112 ms | 138 ms | 100 ms |
| 7 to 9 | 97 | 72 ms | 120 ms | 126 ms | 106 ms |
| 9 to 11 | 152 | 80 ms | 200 ms | 116 ms | 102 ms |
| 11 to 13 | 98 | 88 ms | 152 ms | 113 ms | 107 ms |
| 13 or more | 55 | 88 ms | 128 ms | 100 ms | 97 ms |

So the fastest runners read about 1.6 times what the slowest did. The last two columns estimate the same taps at one slowdown.
Part of a tap's time may not grow with the slowdown, such as the wait for the next frame, and the logs don't say how
much. With none, the slowest runners would read 1.4 times the fastest. With 25.6 ms, which a straight line through the
readings gives, they would read the same. On a Mac slowed 15 to 40 times, the menu tap's time on two long pages grew
about in step with the slowdown, which points to the first of these. CI's machines are Linux
on other hardware, so they may differ. Either way the runners' drawing speeds differ less than their BenchmarkIndex, 1,617 to 4,038.

**Decision.**

1. **The inputs are timed with the CPU slowed 15 times,** or by the machine's own factor where that is
   more (`INPUT_SLOWDOWN` in `xtask/src/site/vitals.rs`). 15 is the most a CI runner is known to have been slowed: 15.0
   times, at a BenchmarkIndex of 4,101 ([#504][i504]). So the runners time their inputs under one
   slowdown, and none more easily than before. A faster laptop keeps its own, larger factor.
2. **Pages still load at the machine's own factor.** The load is mostly the network's wait, the same everywhere,
   and the page's script, which BenchmarkIndex does stand for.
3. **The check proves both slowdowns.** Before the first page it runs the benchmark again under each. After the
   last page it runs it under the slowdown that page left on, and once more under the other. It notes the slowdown
   each page begins to load under and the least its inputs are sent under, and refuses a reading taken at any other. The page whose menu button
   keeps it busy must still fail its INP alone.
4. **The line that starts `page vitals:` gives both factors,** and `scripts/site-vitals-by-runner.py` reads them.
   With `--attempts` it reads every attempt of a run, so one commit can be compared on slow and fast runners.

**What was considered and not done.**

- **A smaller factor on fast runners.** It would even the readings too, but by passing what now
  fails, and with no phone measured to say it's fair.
- **The median of more loads.** It steadies one runner's reading. The readings above differ between runners by the
  factor, which more loads leave as it is.
- **A benchmark of drawing beside the script one.** It could take out the difference that is left. It is the next step
  if the runs show one that matters: the fastest runners' score would do as its mark, with no phone measured.

**How far to trust it.**

- **The limit is stricter on most runners.** They were slowed under 9 times in 265 of the 570 readings. Carried
  to 15 times, 4 to 12 of the 570 pass 200 ms, and the check loads such a page twice more and takes the middle reading.
- **The last two columns are estimates.** The same
  commit, timed on slow and fast runners after this change, is the measurement: (open: fill in from the pull request's runs).
- **15 isn't a phone's drawing speed.** Nobody has measured one here. It errs on the slow side of Lighthouse's own
  mobile preset, which slows a high-end desktop 4 times.
- **A page's first paint still moves with the runner,** by about 0.2 s: the slowest one has a median of 2.14 s on
  runners slowed under 7 times and 2.33 s on those slowed 11 times or more, against a limit of 2.5 s (the print page left out,
  as it loads differently since December 22). This decision doesn't change that.
- **[#462][i462] stays open.** It asks for the longest pages under 160 ms on a runner slowed 12 times or more. The
  sample's 91 such readings are at most 152 ms, but ADR-410 records one of 176 ms. Every run now gives such a reading.

**Consequences.** A page near the limit is judged under one slowdown wherever it lands. What is left of the runner's
part now makes a slow one stricter, where a fast one was. A runner slowed more than 15 times would bring the trend back above that; the summary
line shows it.
