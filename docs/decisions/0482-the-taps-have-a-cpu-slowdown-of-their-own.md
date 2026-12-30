# ADR-482: The taps have a CPU slowdown of their own (2026-12-30)

- **Status:** accepted; amends [ADR-232][adr-232] (the CPU slowdown the inputs are timed at) and [ADR-410][adr-410] decision 5 (how [#504][i504] is worked on)
- **Summary:** The site's speed check slows the CPU so that any machine stands in for one phone, by a factor from a JavaScript benchmark. The benchmark says one CI runner is over twice as fast as another, but the speeds they draw a page at differ less. So a fast runner, slowed more, took longer over the same tap, and a page near the limit could pass on one runner and fail on the next. The taps and keys are timed at the geometric mean of 15 and that factor, as 44 readings of the same pages showed a runner's drawing to need, and never at less than the factor itself. In 40 readings since, slow and fast runners agree.

[adr-232]: 0232-the-pages-vitals-measured.md
[adr-410]: 0410-the-site-checks-on-any-runner.md
[i462]: https://github.com/nrdptel/fusionspace-eridanus/issues/462
[i504]: https://github.com/nrdptel/fusionspace-eridanus/issues/504
[pr2274]: https://github.com/nrdptel/fusionspace-eridanus/pull/2274
[pr2275]: https://github.com/nrdptel/fusionspace-eridanus/pull/2275
[speed]: ../writing.md#how-fast-the-pages-load

**Context.** The [speed check][speed] loads each page of the guide in headless Chrome as a mid-tier phone,
presses Tab, taps the menu button twice, and holds the slowest answer (Interaction to Next Paint, INP) to
200 ms. It slows the CPU by a factor taken from the machine's BenchmarkIndex, a JavaScript benchmark.
[#504][i504] reported that the verdict followed the runner. [ADR-410][adr-410] made the tap cheaper and
measured why, but left the factor alone: setting it by drawing speed needs a phone's drawing speed, which
nobody here has measured.

**Measured, at the machine's own factor.** CI's logs from December 8 to 24, 2026, after that change, gave 570
readings of a part's slowest INP. They come from 174 run attempts, runs 47958570520 to 51644210894:

| CPU slowed (times) | Parts | Median of the slowest INP | Most |
|---|--:|--:|--:|
| under 7 | 168 | 56 ms | 112 ms |
| 7 to 9 | 97 | 72 ms | 120 ms |
| 9 to 11 | 152 | 80 ms | 200 ms |
| 11 to 13 | 98 | 88 ms | 152 ms |
| 13 or more | 55 | 88 ms | 128 ms |

So the fastest runners read about 1.6 times what the slowest did.

**Measured, with every input at 15 times.** The first form of this change timed every input with the CPU slowed 15
times, the most a CI runner had been slowed. A throwaway branch ([#2275][pr2275], closed) ran each of the site's
four parts ten times on one commit. With [#2274][pr2274]'s own run of the same pages, that is 44 readings:

| The runner's own factor (times) | Parts | Median of the slowest INP | Most |
|---|--:|--:|--:|
| under 7 | 13 | 152 ms | 200 ms |
| 7 to 11 | 24 | 132 ms | 200 ms |
| 11 or more | 7 | 104 ms | 120 ms |

Every part passed, but the trend had turned round: now the slowest runners read about 1.5 times what the fastest did,
and two readings stood at the limit. Within a part, the slowest INP went as the runner's own factor to the power -0.48. Drawing
the readings again at random gives a 95% interval of -0.67 to -0.32. So a runner's need for slowing, to draw as another
does, goes as about the square root of the factor its scripts need.

**Decision.**

1. **The inputs are timed at the geometric mean of 15 and the machine's own factor,** the square root of their product, or
   at that factor where it is more (`input_slowdown` in `xtask/src/site/vitals.rs`). A runner whose pages load at a slowdown
   of 6 has its taps timed at 9.5. At 12 it is 13.4. 15 is the most a CI runner is known to have been slowed: 15.0
   times, at a BenchmarkIndex of 4,101 ([#504][i504]). There the two are the same, so the fastest runner is timed as it was, and
   the slower ones are slowed more than before. A faster laptop keeps its own, larger factor.
2. **Pages still load at the machine's own factor.** Drawing is most of a tap's time. A load also waits on
   the network and runs the page's script.
3. **The check proves both slowdowns.** Before the first page it runs the benchmark again under each. After the
   last page it runs it under the slowdown that page left on, and once more under the other. It notes the slowdown
   each page begins to load under and the least its inputs are sent under, and refuses a reading taken at any other. The page whose menu button
   keeps it busy must still fail its INP alone.
4. **The line that starts `page vitals:` gives both factors,** and `scripts/site-vitals-by-runner.py` reads them.
   With `--attempts` it reads every attempt of a run, each job once.

**Measured, under this decision.** The same branch ran the four parts ten times again, with only the rule changed, not the pages:

| The runner's own factor (times) | Parts | Median of the slowest INP | Most |
|---|--:|--:|--:|
| under 7 | 10 | 92 ms | 120 ms |
| 7 to 11 | 20 | 96 ms | 136 ms |
| 11 or more | 10 | 96 ms | 152 ms |

Every part passed on every runner, slow or fast, with 48 ms or more to spare. Within a part, the power is now 0.14, with a 95%
interval of -0.10 to 0.35, so no trend shows. That settles [#504][i504].

**What was considered and not done.**

- **One slowdown for every input,** 15 times. Measured above: it made the slow runners the strict ones, and put pages that pass
  comfortably on a fast runner at the limit on a slow one.
- **A smaller factor on fast runners.** It would even the readings too, but by passing what now
  fails, and with no phone measured to say it's fair.
- **The median of more loads.** It steadies one runner's reading. The readings above differ between runners by the
  factor, which more loads leave as it is.
- **A benchmark of drawing beside the script one.** It would read each machine's drawing where this rule infers it. It is the
  next step if the runners part again.

**How far to trust it.**

- **The rule is CI's runners' own.** It was fitted to one provider's Linux machines, on one day. The 570 readings, taken at
  each runner's own factor, give a power of about 0.36, by their bands' medians, where the 44 give 0.48.
- **15 isn't a phone's drawing speed.** Nobody has measured one here. It errs on the slow side of Lighthouse's own
  mobile preset, which slows a high-end desktop 4 times.
- **Forty readings can hide a small trend.** The interval above allows a runner to read up to 27% more than one that
  needs half its slowdown.
- **The limit is stricter on every runner in the 570-reading sample,** as none was slowed as much as 15 times.
- **LCP still moves with the runner,** by about 0.2 s: a part's slowest page has a median of 2.14 s on
  runners slowed under 7 times and 2.33 s on those slowed 11 times or more, against a limit of 2.5 s (the print page left out,
  as it loads differently since December 22). This decision doesn't change that.
- **[#462][i462] stays open.** It asks for the longest pages under 160 ms on a runner slowed 12 times or more, and
  ADR-410 records one of 176 ms.

**Consequences.** A page near the limit is judged much alike wherever it lands: one reading still differs from the next, by tens of
milliseconds, but no trend with the runner's speed shows. A runner slowed more than 15 times would time its inputs at its own factor, and bring the old
trend back above that; the summary line shows it.
