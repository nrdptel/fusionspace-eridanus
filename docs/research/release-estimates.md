# Release estimates: how they were made

This note shows how the plan's release estimates were made. Trust them as padded guesses, not
promises.

**Bottom line:** on December 21, 2026, after the 1.0 cut list
([ADR-452](../decisions/0452-the-1-0-cut-list.md)), each release's estimate on [the
plan](https://hpr.fusionspace.co/plan.html#when-each-release-may-come) was made again from three
inputs: the roadmap's queue, how many increments finished milestones took, and the pace of merges
on `main`. The cut makes two stretches of the queue where there were four: release 0.3 now holds
the competition kit, and release 1.0 the app with its beta download. Ten milestones moved after
1.0. At the pace alone, without the 17 small pieces of the digits check, release 0.3 would come
about March 18, 2027 and 1.0 about April 25, 2027. Work here has run long, so each stretch is
padded: its time tripled before 0.3, and quadrupled before 1.0, the stretch that holds the app,
the newest kind of work. The factors are judgments. The stretches add up, so a release that slips
moves the later one with it. The padded dates are September 9, 2027 for 0.3 and February 6, 2028
for 1.0, posted as the end of September 2027 and the end of February 2028. At the pace with the
digits check's pieces counted, they would be July 3, 2027 and October 21, 2027. The plan posts the
slower pace's months, as on December 4: the work ahead won't share those small pieces. They are
estimates, not promises: a release comes out only when its checklist passes.

**Made again on December 26, 2026, both a month later:** release 0.3 by the end of October 2027
and release 1.0 by the end of March 2028. The pace fell to 10.4 increments a week. [The
recheck](#the-recheck-of-december-26) shows the arithmetic; the sections before it are December 21's.

## The inputs

1. **The queue.** On December 21, 2026, [the roadmap's queue](../ROADMAP.md#queue) put release
   0.3 at place 27 and 1.0 at 37. The queue is worked in order, so a release comes after the
   entries ahead of it, not only those its checklist names. (On December 4 it put 0.2 at place 2,
   0.3 at 21, 0.4 at 34, 0.5 at 38 and 1.0 at 49.)
2. **What a milestone takes.** An entry is split into increments as it is worked, each merged on
   its own. Counted in [the finished roadmap](../roadmap-done.md) as increments with no parts of
   their own, the log importers (M7.1) took 27, though
   [ADR-251](../decisions/0251-flight-log-importers-in-two-increments.md) planned two; readings
   and smoothing (M7.2) took 10; release 0.1 (M10.1) 12; the fit from the boost (M7.3d) 6, as its
   M7.3d3 split into M7.3d4 to M7.3d7; every solid motor offline (M5.7) 5. Some ran short: the
   post-flight comparison drawn (M7.3e), sized here at 3 to 6 on November 24, merged as one; the
   fit on the command line (M7.3f), sized at 2 to 4, merged as one; and honest uncertainty (M2.8),
   sized at 3 to 6, took two. The least-squares intervals (M7.3g), sized at 2 to 6, took two and
   ended without passing
   ([ADR-385](../decisions/0385-m7-3g2-a-second-rule-passes-every-row-and-fails-a-class.md)).
   One ran long: the figures' digits and the command line's words (M0.9g), sized here at 2 to 4,
   was planned in seventeen once its check counted the figures
   ([ADR-393](../decisions/0393-m0-9g4-the-digits-check-and-the-pages-in-seventeen.md)); all
   seventeen merged before release 0.2.
3. **The pace.** From November 22 to December 20, 2026 (UTC), 29 days, 65 merges whose title starts
   with a milestone id landed on `main`: 15.7 a week. This command prints the count:
   `TZ=UTC git log 9d60f789 --since=2026-11-22T00:00 --until=2026-12-21T00:00 --format=%s | grep -cE '^M[0-9]+\.[0-9]+'`.
   Ending the same command `| grep -E '^M[0-9]+\.[0-9]+' | grep -c '^M0\.9g'` instead finds 17
   of them the digits check's, which leaves 48, 11.6 a week. The count takes in a follow-up or a merge
   landed again too, and misses an increment whose title names its milestone later on, so it
   stands for the increments merged only roughly. On December 4 the same count over November 5 to
   December 3 was 53, 12.8 a week. Release 0.2's own milestone (M10.2), sized here at 5 to 12,
   took 37 merges whose title starts `M10.2`.

## Each entry's size

Low and high are the fewest and the most increments the entry might take, judged against the
finished milestones above. The middle is halfway between them. An M-number names a milestone in
[the roadmap](../ROADMAP.md). The sizes are those of December 4. Every milestone merge since
then was the digits check's (M0.9g) or release 0.2's (M10.2), both before 0.2, so no entry after
0.2 has closed. Where the cut list trims an
entry, its saving comes off both ends.

| place | entry | low | high | middle |
|---|---|---|---|---|
| 1 | M0.13 awareness and care on the sites | 2 | 5 | 3.5 |
| 2 | M1.14 the rest: b12, c, d, e, f, g | 19 | 56 | 37.5 |
| 3 | M2.3c2 logged traces | 1 | 3 | 2 |
| 4 to 12 | M2.12 to M2.20, nine measurements against the logs | 18 | 45 | 31.5 |
| 13 | M2.3d4 a stage's override that adds to its parts | 2 | 4 | 3 |
| 14 | M2.3c9 every flight OpenRocket flies | 2 | 5 | 3.5 |
| 15 | M7.3 the Bayesian fit's last two parts | 2 | 4 | 3 |
| 16 | M2.3c3 OpenRocket's newest release | 1 | 3 | 2 |
| 17 | M2.6 an open benchmark | 3 | 6 | 4.5 |
| 18 | M7.4a diagnosis of the common faults (M7.4's 8 to 20, less 5) | 3 | 15 | 9 |
| 19 | M2.11 fin flutter held to measurement | 3 | 6 | 4.5 |
| 20 | M2.3c7 faster than sound: published flights | 2 | 5 | 3.5 |
| 21 | M6.3 challenge specs and presets | 3 | 8 | 5.5 |
| 22 | M6.6 submission packs | 3 | 8 | 5.5 |
| 23 | M6.7 ejection charges | 3 | 6 | 4.5 |
| 24 | M3.5 RASAero files | 3 | 6 | 4.5 |
| 25 | M3.6 RocketPy files | 2 | 5 | 3.5 |
| 26 | M0.7b rocketry explained: recovery, wind and motors | 2 | 4 | 3 |
| 27, 28 | M10.3 release 0.3, with M10.4's checklist (4 to 10 each, less 3) | 5 | 17 | 11 |
| | **from 0.2 to 0.3** | 79 | 211 | 145 |
| 29 | M4.4 C and WebAssembly bindings | 3 | 6 | 4.5 |
| 30 | M9.0 the user-interface choice | 2 | 5 | 3.5 |
| 31 | M5.6a a catalog of HPR Sim's own | 2 | 5 | 3.5 |
| 32 | M8.2 the edit model | 3 | 8 | 5.5 |
| 33 | M9.1 the desktop app | 10 | 25 | 17.5 |
| 34 | M9.2a the ghost, a time scrubber and one camera (M9.2's 5 to 15, less 4) | 1 | 11 | 6 |
| 35 | M0.7c rocketry explained: live figures | 2 | 4 | 3 |
| 36 | M10.5 the app's beta download (release 0.5's 10 to 25, less 7.5) | 2.5 | 17.5 | 10 |
| 37 | M10.6 release 1.0 | 5 | 12 | 8.5 |
| | **from 0.3 to 1.0** | 30.5 | 93.5 | 62 |

The cut list's savings, in middles: M7.4's rarer faults 5, M10.4 merged into M10.3 3, M9.2's
terrain, wind and cameras 4, and release 0.5 folded into the beta 7.5, since the app's shell is
built once, in M9.1. Moved after 1.0, with their middles of December 4: M6.4 5.5, M6.2e 3, M2.9 3,
M6.8 4.5, M8.1 8.5, M5.6b 3.5, M5.6c 3.5, M5.6d 3.5, M3.4 4.5 and M9.3 10. Padded, the queue ahead
of 1.0, after 0.2, went from 935 increments to 683.

M1.14's rest is b12 1 to 3, c 5 to 15, d 5 to 15, e 3 to 10, f 3 to 8 and g 2 to 5. Its h, the
Mach 2.5 to 3.5 band, isn't sized: release 0.3 doesn't need it ([M10.3](../ROADMAP.md#phase-8-releases-adr-162)),
and [the plan](https://hpr.fusionspace.co/plan.html#what-release-10-includes-and-what-comes-after) puts
that band after 1.0. The roadmap still files it under M1.14, at place 2; worked there, before 0.3,
it would move 0.3 and every later release.

## The arithmetic

Each stretch's middle, at 11.6 increments a week (48 over 29 days, unrounded), then padded, then
added up from December 21, 2026, in whole days, a part of a day dropped. The last column is the
plan's month: the padded date rounded up to the end of its month. A faster pace alone moves a
month earlier only when two rechecks in a row find it earlier; a change to the queue, as the cut
of December 21, moves it at once.

| release | weeks at the pace | at the pace alone | padding | padded weeks, summed | padded date | posted |
|---|---|---|---|---|---|---|
| 0.3 | 12.51 | March 18, 2027 | 3 times | 37.54 | September 9, 2027 | end of September 2027 |
| 1.0 | 5.35 | April 25, 2027 | 4 times | 58.95 | February 6, 2028 | end of February 2028 |

At 15.7 a week (65 over 29 days), the padded dates are July 3, 2027 and October 21, 2027.

The December 4 estimate, on the queue before the cut, at 12.8 a week:

| release | weeks at the pace | at the pace alone | padding | padded weeks, summed | padded date | posted |
|---|---|---|---|---|---|---|
| 0.2 | 1.09 | December 11, 2026 | 2 times | 2.19 | December 19, 2026 | end of December 2026 |
| 0.3 | 8.72 | February 10, 2027 | 3 times | 28.34 | June 20, 2027 | end of July 2027 |
| 0.4 | 4.49 | March 14, 2027 | 3 times | 41.82 | September 22, 2027 | end of October 2027 |
| 0.5 | 2.77 | April 2, 2027 | 4 times | 52.92 | December 9, 2027 | end of January 2028 |
| 1.0 | 5.59 | May 11, 2027 | 4 times | 75.27 | May 13, 2028 | end of July 2028 |

## The recheck of December 26

- **The pace.** Input 3's command, from November 27 to December 25 on `7840c2c26`, finds 60 merges, 17 of them the
  digits check's. That leaves 43, 10.4 a week, against 11.6 on December 21. Much of the work since then went to
  releases 0.2.1 to 0.2.3 and the defects they fix, which carry no milestone id.
- **The queue.** M0.13's first piece merged, so its middle goes from 3.5 to 2.5. M4.4 (4.5) and M9.0 (3.5)
  closed, each in one merge. So 144 increments are left before 0.3, and 54 from 0.3 to 1.0.

| release | weeks at the pace | at the pace alone | padding | padded weeks, summed | padded date | posted |
|---|---|---|---|---|---|---|
| 0.3 | 13.87 | April 2, 2027 | 3 times | 41.62 | October 13, 2027 | end of October 2027 |
| 1.0 | 5.20 | May 8, 2027 | 4 times | 62.43 | March 7, 2028 | end of March 2028 |

A slower pace moves a month later at once; only an earlier month waits for two rechecks in a row.
At the pace with the digits check's pieces counted, 14.5 a week, the padded dates are July 22 and
November 4, 2027. M4.4's merge carries no id in its title. Counted, it would make the pace 10.6 a
week, 0.3's date October 6, 2027 and 1.0's February 26, 2028, a month earlier than posted for 1.0.

## Why padded this much

- **Milestones grow.** The log importers took 27 increments where two were planned, and release
  0.2 (M10.2) took 37 merges where 5 to 12 were sized.
- **The queue grows.** Since November 11, planning reviews have added nine milestones ahead of
  0.3: descent rates ([ADR-338](../decisions/0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md)),
  landing points ([ADR-347](../decisions/0347-the-2026-11-14-review-landing-points-held-to-tracked-landings-predictions-first.md)),
  speed off the rail ([ADR-352](../decisions/0352-the-2026-11-16-review-speed-off-the-rail-held-to-accelerometer-logs-predictions-first.md)),
  drag in the coast ([ADR-360](../decisions/0360-the-2026-11-19-review-drag-in-the-coast-held-to-accelerometer-logs-predictions-first.md)),
  the next flight from the last one's log
  ([ADR-370](../decisions/0370-the-2026-11-22-review-the-next-flight-predicted-from-the-last-ones-log.md)),
  time to apogee
  ([ADR-380](../decisions/0380-the-2026-11-26-review-time-to-apogee-held-to-the-logs-predictions-first.md)),
  the top speed
  ([ADR-388](../decisions/0388-the-2026-11-28-review-the-top-speed-held-to-the-logs-predictions-first.md))
  the pitch wavelength
  ([ADR-398](../decisions/0398-the-2026-12-01-review-the-pitch-wavelength-held-to-the-gyro-logs-predictions-first.md))
  and the fast flights' top speed
  ([ADR-401](../decisions/0401-the-2026-12-04-review-the-fast-flights-top-speed-held-to-the-accelerometer-logs.md)).
  That last one, 2 to 5 increments ahead of 0.3 and so tripled, added about 0.8 week to every
  release from 0.3 on. Without it, December 4's arithmetic gave June 14, 2027 for 0.3, September 16
  for 0.4, December 3, 2027 for 0.5 and May 8, 2028 for 1.0.
- **A milestone grew, then ran fast.** M0.9g, sized at 2 to 4 before its check counted the
  figures, was planned in seventeen ([ADR-393](../decisions/0393-m0-9g4-the-digits-check-and-the-pages-in-seventeen.md));
  13 had merged by December 4; nine merged in that window's last three days (December 1 to 3, UTC), each after
  the check's first (M0.9g4) a page or a group of pages.
- **The pace moves.** Between December 1 and December 4 the count of the 29 days before rose from
  48 merges to 53, 11.6 a week to 12.8, most of it M0.9g's. At the earlier pace (48 in 29 days), on December 4's queue, the
  padded dates were December 20, 2026, July 11, 2027, October 23, 2027, January 17, 2028 and July 7,
  2028, each inside the month the plan posted. So the posted months stood until a second recheck
  found them earlier.
- **Some targets may not be met.** The fit's intervals (M7.3g) didn't pass their test again: M7.3g
  ended with its gap recorded, and release 0.2 goes ahead without it
  ([ADR-385](../decisions/0385-m7-3g2-a-second-rule-passes-every-row-and-fails-a-class.md)).
  Release 0.3 needs HPR Sim's mean apogee error on the held-out flights below OpenRocket's
  ([M10.3](../ROADMAP.md#phase-8-releases-adr-162)). On the private collection, HPR Sim's apogees miss by
  12.10% on average (mean absolute) and OpenRocket's by 11.26% ([the plan](../plan.md#how-feasible-each-goal-is)).
  Either one held back would mean a decision record and more work.
- **The app is a new kind of work:** a user-interface choice first, then an acceptance pass on
  each of its milestones.

## Keeping them current

Each planning review rechecks these estimates by this method, on the queue and the pace of the
day, and moves a slipping one later on the plan page, and in README's status line for the next
release, saying why.
