# ADR-470: Work that is ready goes first in the queue (2026-12-26)

- **Status:** accepted; amends the [queue][queue]'s order from [ADR-322][adr-322] §1 and the places that nine reviews gave [M2.12][m2-12] to [M2.20][m2-20], from [ADR-338][adr-338] §2 to [ADR-401][adr-401] §2; amends [ADR-452][adr-452] §7, app work after release 0.3's milestones, for parts that are ready; adds [M9.9][m9-9]; changes no *done when*
- **Summary:** Many entries of the queue have parts that are written and tested but not merged, and they go stale as `main` moves. They now go ahead of the nine checks of the simulator against logged flights that aren't begun, M2.12 to M2.20. The nine still come before release 0.3, in the same order, each with its predictions merged before its errors. They will judge the physics and the log reader that release 0.3 ships, not an older version that the waiting changes replace. No milestone's place in the queue moves across a release, and the months estimated for the releases aren't made again. A new milestone after release 1.0 lets several people edit one design together.

[queue]: ../ROADMAP.md#queue
[estimates]: ../research/release-estimates.md
[m0-7b]: ../decisions-and-roadmap.md#m0-7b
[m0-13]: ../decisions-and-roadmap.md#m0-13
[m1-14]: ../decisions-and-roadmap.md#m1-14
[m2-3c2]: ../decisions-and-roadmap.md#m2-3c2
[m2-3c3]: ../decisions-and-roadmap.md#m2-3c3
[m2-3c7]: ../decisions-and-roadmap.md#m2-3c7
[m2-3c9]: ../decisions-and-roadmap.md#m2-3c9
[m2-3d4]: ../decisions-and-roadmap.md#m2-3d4
[m2-6]: ../decisions-and-roadmap.md#m2-6
[m2-11]: ../decisions-and-roadmap.md#m2-11
[m2-12]: ../decisions-and-roadmap.md#m2-12
[m2-20]: ../decisions-and-roadmap.md#m2-20
[m3-5]: ../decisions-and-roadmap.md#m3-5
[m3-6]: ../decisions-and-roadmap.md#m3-6
[m6-3]: ../decisions-and-roadmap.md#m6-3
[m6-6]: ../decisions-and-roadmap.md#m6-6
[m6-7]: ../decisions-and-roadmap.md#m6-7
[m7-3]: ../decisions-and-roadmap.md#m7-3
[m7-4a]: ../decisions-and-roadmap.md#m7-4a
[m8-2]: ../decisions-and-roadmap.md#m8-2
[m9-3]: ../decisions-and-roadmap.md#m9-3
[m9-9]: ../decisions-and-roadmap.md#m9-9
[m9-9-note]: ../research/live-collaboration.md
[m10-3]: ../decisions-and-roadmap.md#m10-3
[adr-144]: 0144-the-2026-10-03-planning-review-leaner-bookkeeping.md
[adr-322]: 0322-the-2026-11-05-progress-review-accuracy-before-reader-facing-work.md
[adr-338]: 0338-the-2026-11-11-review-descent-rates-held-to-the-logs-predictions-first.md
[adr-401]: 0401-the-2026-12-04-review-the-fast-flights-top-speed-held-to-the-accelerometer-logs.md
[adr-452]: 0452-the-1-0-cut-list.md

**Context.** The roadmap is worked in its queue's order. By December 26, 2026, parts of many entries
further down were ready: written and tested on branches of their own, and waiting for the full
gate, the reviews and CI. Among them are corrections to the drag and stability models
([M1.14][m1-14]) and to how a flight log is read, a reader for RASAero II's files ([M3.5][m3-5])
and the competition kit ([M6.3][m6-3], [M6.6][m6-6]). Two things argue for merging them now:

- **They go stale.** A change merged to `main` can conflict with every branch that waits. The later
  a branch is merged, the more of its tests and figures have to be made again.
- **The nine checks would judge the wrong version.** M2.12 to M2.20 compare the simulator with
  logged flights: descent rates, landing points, the speed off the rail and six more. None is
  begun. Each publishes its predictions before its errors, so a check can be made blind only once.
  The waiting changes move both sides of the comparison, the simulated flight and the value read
  from the log. Made first, the nine would describe a version that no release ships.

[ADR-322][adr-322] put measured accuracy ahead of what readers see. That reason stands: release
0.3 still waits for all nine checks.

**Decision.**

1. **The order up to release 0.3.** [M0.13][m0-13] was at the head, and is done. [M2.6][m2-6] comes next: its open
   benchmark is ready, and it lets anyone check the simulator's accuracy on public flights. M1.14
   follows, then the entries with ready parts: [M2.3c2][m2-3c2], [M2.3d4][m2-3d4], [M2.3c9][m2-3c9], [M2.11][m2-11],
   [M7.4a][m7-4a], M6.3, M6.6, M3.5 and [M3.6][m3-6], then [M2.3c7][m2-3c7], which
   reads RASAero II's files with M3.5's importer. Then M2.12 to M2.20, in their old order. Then
   [M7.3][m7-3], [M2.3c3][m2-3c3], [M6.7][m6-7] and [M0.7b][m0-7b]. Release 0.3 ([M10.3][m10-3])
   comes right after them, as before, and nothing after it moves.
2. **A ready part goes before one that isn't.** An entry's parts that aren't ready don't hold back
   the ready parts of the entries behind it. Fixes for open issues that are ready go in the same
   way, and `P-critical` issues still come before everything.
3. **The app's ready parts may go in before release 0.3,** each under its own checks. The queue
   keeps the app's milestones after release 0.3, which doesn't wait for them. A known wrong number
   in shipped physics still blocks a new user-facing surface ([ADR-144][adr-144] §6).
4. **The nine checks wait for what is ready.** None of them publishes its predictions while a ready
   change to the physics or to the log reader is still to be merged.

5. **One milestone joins after release 1.0:** [M9.9][m9-9], one design edited by several people at the same
   time, right after the web app ([M9.3][m9-3]) that it runs in. A school team passes one design file
   around, and two members' changes to it can't be put together today. The edit model planned for the
   app ([M8.2][m8-2]) will make each change a command on one part, so nothing before release 1.0 has
   to wait for it. [Its note][m9-9-note] has the workflow, the checks and what it might cost.

**What is loosened, and what isn't.** Only the order, and one new milestone. No open milestone's *done when*, test, tolerance or validation
case changes. A branch that was tested when it was written is still a draft: it passes the same
gate, reviews and CI as any other change.

**Consequences.**

- The next comparisons with logged flights come later than planned. Until then the accuracy pages
  stand on the ones already made.
- The months estimated for releases 0.3 and 1.0 aren't made again. Each release has the same entries
  ahead of it in the queue as before ([the estimates][estimates]).
- Older records give the nine checks the places they had then. The roadmap's [queue][queue] is the
  order in force.
