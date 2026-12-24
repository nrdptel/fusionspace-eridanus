# ADR-459: One optimized build a platform, and one test program a crate (2026-12-23)

- **Status:** accepted; amends [ADR-149][adr-149]'s 2026-11-04 amendment (how `validate` and the fit's slice are laid out), [ADR-400][adr-400] decision 3 (`macos-latest`'s test parts, now four) and [ADR-227][adr-227] decision 1 (where the iPhone build runs); keeps every check, every platform of [ADR-222][adr-222] and [ADR-411][adr-411], every required check's name and the 20-minute budget; answers [issue #1190][i1190]
- **Summary:** A pull request's CI took a median of 30 minutes, and its macOS jobs ended last. GitHub runs five macOS jobs at once here, and seven of a run's fifteen each built the same optimized program for about 5 minutes. Each platform now builds it once and hands it on. The iPhone build joins the reports' macOS job, and macOS's tests run in four parts. A model of the run gives 29 minutes for the old layout and 22 for the new, so most runs still take over 20. Each crate's integration tests are one program instead of up to 40, and the development builds carry less debug information.

[adr-149]: 0149-m0-5e-g-reviews-while-ci-runs-a-faster-gate-and.md
[adr-222]: 0222-six-platforms-tested-on-every-pull-request.md
[adr-227]: 0227-phones-built-on-every-pull-request.md
[adr-400]: 0400-the-tests-are-built-once-a-platform.md
[adr-411]: 0411-intel-macs-join-the-release-and-are-checked-each-night.md
[i882]: https://github.com/nrdptel/fusionspace-eridanus/issues/882
[i1018]: https://github.com/nrdptel/fusionspace-eridanus/issues/1018
[i1190]: https://github.com/nrdptel/fusionspace-eridanus/issues/1190
[i1427]: https://github.com/nrdptel/fusionspace-eridanus/issues/1427
[limits]: https://docs.github.com/en/actions/reference/limits
[r1]: https://github.com/nrdptel/fusionspace-eridanus/actions/runs/50739146328
[r2]: https://github.com/nrdptel/fusionspace-eridanus/actions/runs/50699550882

**Context.** [Issue #1190][i1190] asks for a median of under 20 minutes from a pull request's push
to its last check, or a record of why not. Main's push runs stand in for pull requests here: they
run the same jobs, and the 35 pull-request runs of 2026-12-18 to 12-22 that passed at the first
attempt took a median of 29.6 minutes. The figures below come from GitHub's job records of 13 of
main's 14 push runs from 2026-12-19, 22:10 UTC, to 12-21, 13:07 UTC. The fourteenth had been run
again, and its record couldn't be read. Six of the 13 failed, each only in the site's checks, on
Linux.

| | median | range |
|---|---:|---:|
| The whole run | 30.0 min | 26.1 to 36.7 |
| Its last macOS job ends | 29.5 min | 25.9 to 35.9 |
| Its last job on any other platform ends, by platform | 16.3 to 20.1 min | 12.7 to 21.3 |
| The macOS jobs' run time, added up (15 jobs) | 7,446 s | 6,668 to 8,135 |

- **Five Macs.** [GitHub runs at most five macOS jobs at once][limits] on this account
  ([ADR-411][adr-411]). At 7,446 s, five Macs need 25 minutes if none is ever idle. Twelve of the
  13 runs also had 40 jobs going at once at their busiest, and the other 39, so the model below takes
  40 as the limit for all platforms together.
- **The same build, seven times.** `validate` and each part of the fit's slice run xtask in the
  `report-check` profile, which is optimized and slow to build. Each job built it for itself. In two
  runs' logs ([one][r1], [two][r2]) a macOS part of the fit's slice spent 215 to 384 s building, a
  median of 313 s, and 229 to 339 s fitting. The five platforms' 28 parts and five `validate` jobs
  made 33 such builds a run (the other platforms' times are the first run's):

| platform | jobs that built it | the build, median | the slice's fits, all parts |
|---|---:|---:|---:|
| `ubuntu-latest` | 6 | 205 s | 1,872 s |
| `ubuntu-24.04-arm` | 4 | 194 s | 1,304 s |
| `macos-latest` | 7 | 313 s | 1,845 s |
| `windows-latest` | 11 | 378 s | 2,319 s |
| `windows-11-arm` | 5 | 311 s | 1,488 s |

- **Many test programs.** Cargo makes a program of every file in a crate's `tests/`, and each one
  links the crate and all it depends on again. The workspace had 72 of them, 40 in
  `hpr-flightdata` alone.

**Decisions.**

1. **One optimized build a platform.** `optimized build (<os>)` builds xtask in `report-check` and
   hands the program on as an artifact kept for a day. `validate (<os>, checks)` and `fit slice
   (<os>, K/N)` fetch it and run the commands they ran before, and build nothing. As with the tests
   ([ADR-400][adr-400]), each platform has jobs of its own, so none waits for another's build. The
   Intel Mac's nightly jobs share a build the same way.
2. **Fewer parts for the slice.** A part no longer pays for a build, so it needs no more than its
   share of the fits: four parts on `ubuntu-latest`, `macos-latest` and `windows-11-arm`, three on
   `ubuntu-24.04-arm`, six on `windows-latest`. That is 21 where there were 28.
3. **Four test parts on `macos-latest`,** where there were three. They are the last jobs of a run to
   get a Mac, so the longest of them ends the run.
4. **The iPhone build joins `reports (macos-latest)`,** as its last step. The two were the shortest
   macOS jobs, 191 and 159 s, and about 30 s of each was setup. The model below puts the run's end
   0.3 minutes sooner for it. No other jobs merge. With `examples` and `reports` in one job and the
   Python package and the iPhone build in another, the end comes a minute later: only four macOS
   jobs are then ready when a run starts, so the fifth Mac waits for the first build to end.
5. **The required names stay.** `validate (<os>)` and `phone (ios)` are now checks that pass only
   when every job behind them did, as `test (<os>)` and `fit slice (<os>)` have been. A job skipped
   because its build failed is no pass. So one platform's failure fails all five `validate (<os>)`,
   and the job that failed shows by its own name.
6. **One test program a crate.** A crate with more than one file in `tests/` has a `tests/main.rs`
   that names each of them as a module, and `autotests = false`. The files stay where they were; a
   test's name gains its file's, as in `altos_csv::a_telemetry_flight_with_gps`. Run one file's
   tests with `cargo test -p <crate> --test integration <file>::`.
7. **Less debug information in the development and test builds.** `Cargo.toml` sets
   `line-tables-only` for the workspace's crates and none for the crates they depend on. A panic
   still names its file and line. CI had set the first by an environment variable; now every
   development and test build has both. Release and `report-check` builds carry none, as before.
   Debug information doesn't change the code a build makes, so no number moves. For a debugger, set
   `CARGO_PROFILE_DEV_DEBUG=full`.

**What holds it.** `xtask/src/ci_layout.rs` reads `ci.yml` and fails if a platform loses a check, a
part of the slice or its own build, if a check that stands for other jobs could pass with its step
turned off, or if the rule that lets a change to research notes alone skip these jobs' steps changes
by a word. It breaks the file 22 ways to see each caught. `xtask/src/test_programs.rs` fails if a
file in `tests/` isn't named in its crate's `tests/main.rs`: such a file would be compiled by
nothing, and its tests would never run. It also fails if a row of the [evidence
register](../evidence.md) names a test that isn't there, since only the maintainer's gate runs those
by name.

**Why not under 20 minutes.** A model of the run starts each job in the order it's ready, on five Macs
and 40 machines in all. Each draw takes one of the 13 runs and its own job times. The builds' and
the fits' shares of them come from that run's logs on macOS, and from one run's logs on the other
platforms. The four test parts are dealt out again from that run's own times for each test, and the
fits' parts are as uneven as the logs show. Over 600 draws it gives:

| layout | median | 10% to 90% | under 20 min |
|---|---:|---:|---:|
| before | 28.7 min | 26.2 to 31.3 | none |
| after | 21.9 min | 20.2 to 23.8 | 5% |
| after, with ten macOS jobs at once | 19.5 min | 18.3 to 21.1 | 57% |

- **Its error.** The model's script isn't in the repository, so these figures can't be rerun from a
  clone. The model reads 1.3 minutes under the measured 30.0. About half a minute of that is
  the summary jobs after the last Mac, which it leaves out. Four of the 13 runs also overlapped
  another run that uses Macs. So expect 22.5 minutes or a little more. It counts nothing for the
  smaller debug information or the fewer test programs.
- **The Macs.** By the model, the jobs left take about 5,500 s of Mac time, which is 18.4 minutes on
  five Macs with no gap. With more Macs, Windows's tests and fits end the run instead, at 19.5
  minutes.
- **What it would take.** With the half minute the model leaves out, ten Macs alone would put about
  four runs in ten under 20. Most runs would need faster jobs on Windows as well. [GitHub's
  limit][limits] of five macOS jobs is the same on its Free, Pro and Team plans.

So the median isn't held to 20 minutes; the 20 minutes a job may take ([ADR-149][adr-149]) stand.

**Not chosen.**

- **The slice on fewer platforms.** No pull request would then show that a dropped platform's fits
  differ.
- **One job for all four short macOS checks.** The model puts the run's end nearly 2 minutes later
  than with the one merge, and the job at 1,062 to 1,132 s, near its limit of 1,200 s.
- **Other splits on macOS.** Five or six parts for the slice end the run no sooner than four. Three
  test parts instead of four end it about a minute later.

**Measured on the maintainer's Mac.** For `hpr-flightdata`'s tests, which went from 39 programs to one
when this was measured, on main at 8be5e643 (a fortieth file came since), an Apple M5 needed 148 s of
CPU time for a cold build where it had needed 218 s, and wrote 440 MB where it had written 1,040 MB
(830 MB with the line tables CI already used). After a change to the crate, a rebuild took 117 and
145 s of CPU time, from 201 and 175 s. The Mac was busy, so the times are rough. At that commit the
five crates list the same 2,200 tests before and after, their new names' prefixes aside, and all of
them pass after. [The performance page](../perf.md) has the command and the rest. Linux and
Windows weren't measured.

**Consequences.**

- `validate (macos-latest, checks)` should take 2 to 4 minutes, inside the 300 s [#882][i882] asks for.
  It took at most 553 s in the 13 runs, already inside the 900 s of [#1427][i1427], and no
  `validate` job took over 693 s, inside [#1018][i1018]'s 15 minutes. Each is to be read on main's
  runs after the merge. #1427 also suggested keeping to five macOS jobs. A run has 14, so that
  isn't followed.
- A test that relies on being alone in its program could now meet another's state under `cargo test`.
  nextest, which CI and the gate use, still runs each test in a process of its own.
- A new file in `tests/` needs a line in `tests/main.rs`. The test above says so when it's missing.
- The nightly censuses still build the program in each job. A night isn't held to the 20 minutes.
