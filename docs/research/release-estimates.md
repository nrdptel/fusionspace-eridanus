# Release estimates: how they were made

This note shows how the plan's release estimates were made. Trust them as padded guesses, not
promises.

**Bottom line:** on November 28, 2026, each release's estimate on [the
plan](https://hpr.fusionspace.co/plan.html#when-each-release-may-come) was made from three inputs:
the roadmap's queue, how many increments finished milestones took, and the pace of merges on `main`.
At that pace alone, release 0.2 would come about December 4, 2026 and 1.0 about May 6, 2027. Work
here has run long, so each stretch of the queue is padded: its time doubled before 0.2, tripled
before 0.3 and before 0.4, and quadrupled before 0.5 and before 1.0, the stretches that hold the
app, the newest kind of work. The factors are judgments, largest for the app. The stretches add up,
so a release that slips moves every later one with it. That puts 0.2 by the end of December 2026,
0.3 by the end of June 2027, 0.4 by the end of September 2027, 0.5 by the end of December 2027 and
1.0 by the end of May 2028. Four of the five moved a month later on this day: the pace fell from
13.5 increments a week to 12.3, and a seventh measurement against the logs joined the queue ahead
of 0.3. 0.3's padded date is June 7 and 0.5's is December 3, each in the first week of its month,
so a little less work puts each back a month, and the earlier pace puts 0.3 back a month and
0.5 back two. They are estimates, not
promises: a release comes out only when its checklist passes.

## The inputs

1. **The queue.** On November 28, 2026, [the roadmap's queue](../ROADMAP.md#queue) put release
   0.2 at place 2, 0.3 at 19, 0.4 at 32, 0.5 at 36 and 1.0 at 47. The queue is worked in
   order, so a release comes after the entries ahead of it, not only those its checklist names.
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
3. **The pace.** From October 30 to November 27, 2026 (UTC), 29 days, 51 merges whose title starts with
   a milestone id landed on `main`: 12.3 a week. This command prints the count:
   `TZ=UTC git log 53152e12 --since=2026-10-30T00:00 --until=2026-11-28T00:00 --format=%s | grep -cE '^M[0-9]+\.[0-9]+'`.
   It counts a follow-up or a merge landed again too, and misses an increment whose title names
   its milestone later on, so it stands for the increments merged only roughly. Two days earlier
   the same count over October 28 to November 25 was 56, 13.5 a week. Between the two counts
   October 28 and 29 dropped out, with six such merges, and November 26 and 27 came in, with one.

## Each entry's size

Low and high are the fewest and the most increments the entry might take, judged against the
finished milestones above. The middle is halfway between them. An M-number names a milestone in
[the roadmap](../ROADMAP.md).

| place | entry | low | high | middle |
|---|---|---|---|---|
| 1 | M0.9g the figures' digits and the command line's words | 2 | 4 | 3 |
| 2 | M10.2 release 0.2 | 5 | 12 | 8.5 |
| | **before 0.2** | 7 | 16 | 11.5 |
| 3 | M0.13 awareness and care on the sites | 2 | 5 | 3.5 |
| 4 | M1.14 the rest: b12, c, d, e, f, g | 19 | 56 | 37.5 |
| 5 | M2.3c2 logged traces | 1 | 3 | 2 |
| 6 to 12 | M2.12 to M2.18, seven measurements against the logs | 14 | 35 | 24.5 |
| 13 | M2.3d4 a stage's override that adds to its parts | 2 | 4 | 3 |
| 14 | M2.3c9 every flight OpenRocket flies | 2 | 5 | 3.5 |
| 15 | M7.3 the Bayesian fit's last two parts | 2 | 4 | 3 |
| 16 | M2.3c3 OpenRocket's newest release | 1 | 3 | 2 |
| 17 | M2.6 an open benchmark | 3 | 6 | 4.5 |
| 18 | M7.4 fault diagnosis | 8 | 20 | 14 |
| 19 | M10.3 release 0.3 | 4 | 10 | 7 |
| | **from 0.2 to 0.3** | 58 | 151 | 104.5 |
| 20 | M2.11 fin flutter held to measurement | 3 | 6 | 4.5 |
| 21 | M2.3c7 faster than sound: published flights | 2 | 5 | 3.5 |
| 22 | M6.3 challenge specs and presets | 3 | 8 | 5.5 |
| 23 | M6.4 airbrakes | 3 | 8 | 5.5 |
| 24 | M6.2e robust mode | 2 | 4 | 3 |
| 25 | M6.6 submission packs | 3 | 8 | 5.5 |
| 26 | M6.7 ejection charges | 3 | 6 | 4.5 |
| 27 | M3.5 RASAero files | 3 | 6 | 4.5 |
| 28 | M3.6 RocketPy files | 2 | 5 | 3.5 |
| 29 | M2.9 the other tools' cells | 2 | 4 | 3 |
| 30 | M6.8 the field kit | 3 | 6 | 4.5 |
| 31 | M0.7b rocketry explained: recovery, wind and motors | 2 | 4 | 3 |
| 32 | M10.4 release 0.4 | 4 | 10 | 7 |
| | **from 0.3 to 0.4** | 35 | 80 | 57.5 |
| 33 | M4.4 C and WebAssembly bindings | 3 | 6 | 4.5 |
| 34 | M9.0 the user-interface choice | 2 | 5 | 3.5 |
| 35 | M9.2 3D replay with the ghost | 5 | 15 | 10 |
| 36 | M10.5 release 0.5, the app preview | 10 | 25 | 17.5 |
| | **from 0.4 to 0.5** | 20 | 51 | 35.5 |
| 37 | M0.7c rocketry explained: live figures | 2 | 4 | 3 |
| 38 | M5.6a a catalog of HPR Sim's own | 2 | 5 | 3.5 |
| 39 | M8.2 the edit model | 3 | 8 | 5.5 |
| 40 | M9.1 the desktop app | 10 | 25 | 17.5 |
| 41 | M5.6b parachutes and recovery hardware | 2 | 5 | 3.5 |
| 42 | M8.1 the design assistant | 5 | 12 | 8.5 |
| 43 | M5.6c motor hardware and rail buttons | 2 | 5 | 3.5 |
| 44 | M5.6d more makers and electronics | 2 | 5 | 3.5 |
| 45 | M3.4 RockSim files | 3 | 6 | 4.5 |
| 46 | M9.3 the web app | 5 | 15 | 10 |
| 47 | M10.6 release 1.0 | 5 | 12 | 8.5 |
| | **from 0.5 to 1.0** | 41 | 102 | 71.5 |

M1.14's rest is b12 1 to 3, c 5 to 15, d 5 to 15, e 3 to 10, f 3 to 8 and g 2 to 5. Its h, the
Mach 2.5 to 3.5 band, isn't sized: release 0.3 doesn't need it ([M10.3](../ROADMAP.md#phase-8-releases-adr-162)),
and [the plan](https://hpr.fusionspace.co/plan.html#what-10-includes-and-what-comes-after) puts
that band after 1.0. The roadmap still files it under M1.14, at place 4; worked there, before 0.3,
it would move 0.3 and every later release.

## The arithmetic

Each stretch's middle, at 12.3 increments a week, then padded, then added up from November 28,
2026, in whole days, a part of a day dropped. The last column rounds the padded date up to the end
of its month.

| release | weeks at the pace | at the pace alone | padding | padded weeks, summed | padded date | posted |
|---|---|---|---|---|---|---|
| 0.2 | 0.93 | December 4, 2026 | 2 times | 1.87 | December 11, 2026 | end of December 2026 |
| 0.3 | 8.50 | February 2, 2027 | 3 times | 27.36 | June 7, 2027 | end of June 2027 |
| 0.4 | 4.67 | March 6, 2027 | 3 times | 41.38 | September 13, 2027 | end of September 2027 |
| 0.5 | 2.89 | March 26, 2027 | 4 times | 52.93 | December 3, 2027 | end of December 2027 |
| 1.0 | 5.81 | May 6, 2027 | 4 times | 76.18 | May 14, 2028 | end of May 2028 |

## Why padded this much

- **Milestones grow.** The log importers took 27 increments where two were planned.
- **The queue grows.** In November, planning reviews added at least seven milestones ahead of 0.3:
  descent rates ([ADR-338](../decisions/0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md)),
  landing points ([ADR-347](../decisions/0347-the-2026-11-14-review-landing-points-held-to-tracked-landings-predictions-first.md)),
  speed off the rail ([ADR-352](../decisions/0352-the-2026-11-16-review-speed-off-the-rail-held-to-accelerometer-logs-predictions-first.md)),
  drag in the coast ([ADR-360](../decisions/0360-the-2026-11-19-review-drag-in-the-coast-held-to-accelerometer-logs-predictions-first.md)),
  the next flight from the last one's log
  ([ADR-370](../decisions/0370-the-2026-11-22-review-the-next-flight-predicted-from-the-last-ones-log.md)),
  time to apogee
  ([ADR-380](../decisions/0380-the-2026-11-26-review-time-to-apogee-held-to-the-logs-predictions-first.md))
  and the top speed
  ([ADR-388](../decisions/0388-the-2026-11-28-review-the-top-speed-held-to-the-logs-predictions-first.md)).
  That last one, 2 to 5 increments ahead of 0.3 and so tripled, adds about 0.85 week to every
  release from 0.3 on. Without it the same arithmetic gives June 1, 2027 for 0.3, September 7 for
  0.4, November 27 for 0.5 and May 8, 2028 for 1.0.
- **The pace moves.** Between November 26 and November 28 the count of the 29 days before fell
  from 56 merges to 51, 13.5 a week to 12.3, and that alone moved the months posted for 0.3, 0.4
  and 1.0 one later.
  At 13.5 a week, with the top speed's milestone in, the padded dates are December 9, 2026, May
  21, 2027, August 18, 2027, October 31, 2027 and March 27, 2028, none later than the month posted
  on November 26. So a posted month can move back as easily as it moved on.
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
