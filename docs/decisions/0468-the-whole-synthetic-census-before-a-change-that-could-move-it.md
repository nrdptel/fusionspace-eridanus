# ADR-468: The whole synthetic census before a change that could move it merges (2026-12-26)

- **Status:** accepted; amends [ADR-149][adr-149]'s 2026-11-03 amendment, decision 2 (the censuses each night), for one census of the three, and sets aside its reason for not running a census only when a change touches its code; uses [ADR-459][adr-459]'s shared build; settles [#2199][i2199]
- **Summary:** The synthetic flights' census is a committed report of 4,200 invented flights and how well the log reader reads them. Until now only the nightly run flew it whole, so a change to the log reader could merge and leave the report stale, and one did. A pull request that changes a file the census is made from now flies all of it first, on one Linux platform, and can't merge until it passes. It takes none of the five Macs a run waits for: of the 26 runs made since the shared build, played back, one ends 0.8 minutes later. Seven in ten of December's changes would have skipped it.

[adr-149]: 0149-m0-5e-g-reviews-while-ci-runs-a-faster-gate-and.md
[adr-372]: 0372-the-census-in-one-build-and-a-sets-failed-draws-by-its-five-posteriors.md
[adr-407]: 0407-another-platforms-health-card-within-a-digit.md
[adr-459]: 0459-one-optimized-build-a-platform-and-one-test-program-a-crate.md
[i2199]: https://github.com/nrdptel/fusionspace-eridanus/issues/2199
[i2195]: https://github.com/nrdptel/fusionspace-eridanus/issues/2195
[pr2193]: https://github.com/nrdptel/fusionspace-eridanus/pull/2193

**Context.** [#2193][pr2193] changed how the log reader reads a canopy's descent. Its checks passed: a
pull request flies one synthetic flight in 21. The report those flights are held to no longer
matched the other 20. The night's run found it hours later ([#2195][i2195]), with a release already
drafted on top.

[ADR-149][adr-149] moved the census to the night because it ran on five platforms, in jobs that each
built the program first, and its two halves took 17 and 19 minutes on Windows. It passed over running it only when a
change touches its code, since the analyzer's pull requests mostly do. Two things have changed. One
build a platform now serves every job that wants it ([ADR-459][adr-459]). And one platform is enough
to catch a stale report, as *What one platform can miss* shows.

**Decisions.**

1. **Which changes.** CI's `scope` job compares a pull request's or a push's changed files, by old
   name and new, with what the census is made from:
   - the source of nine crates, and the data they embed: the log reader, the code that makes the
     flights and scores them (`hpr-forensics`), the simulator that flies them, and the crates those
     are built from;
   - the command's own code in xtask, the designs flown, and the committed report;
   - what sets the build, every `Cargo.toml` but the app's with it, and `ci.yml` itself. The app is
     a workspace of its own, whose files the census never builds from.

   When the list of files can't be had, is empty, or is 300 long (GitHub gives no more), the census
   flies. The night's run leaves it to its `census` jobs, on six platforms. A full run started by
   hand flies it in both places, since `validate` doesn't wait for `census`.
2. **One platform, `ubuntu-24.04-arm`,** the quickest at it in three of the four full runs read. It
   runs `synthetic --check --other-platform`, as it does each night. That allows an interval test's
   counts one flight each way, and a health card's figures one unit of their last digit
   ([ADR-372][adr-372], [ADR-407][adr-407]).
3. **Two jobs,** `tuning,a` and `b,calibration`, the night's own halves.
4. **What stops the merge.** A job named `whole synthetic flights` passes when both halves passed, or
   when `scope` passed and said that none was asked for. `validate (<os>)` waits for it, and main
   already requires that check, so no setting changes.

**What one platform can miss.** A change that moves an interval test's counts by a single flight, or
a figure of a card by one digit, passes here and fails on the Mac that night. By December 25 the
report had changed 26 times on main since it began. I compared each old report with the new one by this check's rule:
had the change been made and the report left as it was, 25 would have failed. The other changed the
build the census is written in, not the code ([ADR-372][adr-372]), and moved one flight.

**What it costs.**

| | `tuning,a` | `b,calibration` |
|---|---:|---:|
| The census's step on `ubuntu-24.04-arm`, in four full runs | 532 to 765 s, some of it the build | 311 to 373 s |

- **The end of a run.** The build these jobs take is done 2.6 to 5.3 minutes into a run, with 22 to 27
  of the 40 machines busy. I played back all 26 runs made since [ADR-459][adr-459], from their own
  jobs' times and what each job waits for, on five Macs and 40 machines, with the two jobs added at
  570 and 420 s. The census ends 12.2 to 14.8 minutes in, or by 18.1 at the longest step above. The
  run's end, 22 to 26 minutes in, moves in one of them, by 0.8 minutes. All 40 machines are busy at
  some moment while the census flies in 13 of them.
- **When `validate` passes.** 12.3 to 17.3 minutes in, where it was 9.4 to 17.3: still well before the
  run's end.
- **On Macs instead,** where the check is exact, the same playback ends the run 2.3 to 7.9 minutes
  later, at 850 and 680 s.
- **How often.** Of the 263 changes merged to main from December 1 to 25, 81 would have flown it
  (31%), or 47% of the 173 that weren't research notes alone. Since the census began, 220 of 752
  (29%). None of the 26 that moved the report would have been missed.
- **Everyone else** gets one job more, of a few seconds, on Linux.

These are estimates from the night's jobs and from a playback that comes within 0.6 minutes of the
runs it plays, but for one that waited beside the night's. It lets no other run take a machine. It
was made on December 25, before the app's jobs joined a run and two logs' census joined `validate`.
The first pull requests that run it give the real times.

**What holds it.** Tests in `xtask/src/ci_layout.rs` hold the two jobs word for word, and hold
`validate` to waiting for them. One works out from the code which files the census is made from:
the modules the command uses, the crates they name, and the crates those depend on. Over every
file in the repository, `scope`'s list must take those and no others, a design the census doesn't
fly aside. A new dependency fails the test until the list has it. Another runs `scope`'s own script on
changes of each kind. In `xtask/src/synthetic.rs`, a test makes the committed report stale by a
number, or by one for each job. The job that flies a number's set must fail and name it, and not the
other's.

**Not chosen.**

- **The log reader alone,** with the code that makes the flights and scores them. That would fly for 85
  changes since the census began, not 220. But one change that moved the report was in the
  simulator alone, to where the rail starts (44bf3bba), and it wouldn't have flown for that.
- **All six platforms.** The night does that, and the Macs are what a run waits for.
- **The slice flown exactly.** It covers one flight in 21, and only the whole set shows a coverage
  count.

**Consequences.**

- A change meant to move the census has to commit the new report, written on a Mac with
  `cargo xtask synthetic`, before it can merge. The failure says so.
- The two jobs run on main's pushes too. So a merge that goes stale by meeting another is usually
  found by that push's run, and otherwise by the night's. `cargo xtask ci-budget` holds the jobs to
  their 20 minutes when the run it reads flew them.
- The other two censuses keep their own rules: two logs' flies whole on this same platform on every
  pull request that isn't research notes alone ([ADR-149][adr-149], amended 2026-12-25), and the
  fit's only at night.
