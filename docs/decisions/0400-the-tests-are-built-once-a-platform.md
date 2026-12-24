# ADR-400: The tests are built once a platform, and the jobs' budget still reads one run (2026-12-03)

- **Status:** accepted; addresses [issue #1711][i1711], whose ten runs of main are read after the merge; replaces [ADR-383][adr-383] decision 3's layout of the test jobs; keeps [ADR-149][adr-149]'s budget and ADR-383's repair as they are; decision 3 amended 2026-12-23 by [ADR-459](0459-one-optimized-build-a-platform-and-one-test-program-a-crate.md): `macos-latest`'s tests run in four parts
- **Summary:** Each of CI's test parts built every test before it ran its share, and on `windows-latest` the build was most of the part: another part would have trimmed only its share of the tests. Each platform now builds its tests once, packs them into an archive, and runs them in parts from it. The jobs' budget goes on reading main's last run alone, not a median of several.

[adr-149]: 0149-m0-5e-g-reviews-while-ci-runs-a-faster-gate-and.md
[adr-383]: 0383-a-branchs-own-run-repairs-the-jobs-budget.md
[i1711]: https://github.com/nrdptel/fusionspace-eridanus/issues/1711
[i1712]: https://github.com/nrdptel/fusionspace-eridanus/pull/1712
[archive]: https://nexte.st/docs/ci-features/archiving/

**Context.** A job of a pull request's CI may take 20 minutes (1,200 s, ADR-149), and no pull
request opens while main's last run has a job over that (ADR-383). [Issue #1711][i1711] asked
that no test part pass 1,000 s on ten runs of main in a row, and that it be decided whether the
budget should read more than one run.

[#1712][i1712] split the test job further (five parts on `macos-latest`, six on
`windows-latest`, three on `windows-11-arm`) and made its slowest test fast. That was not enough.
On main's 16 runs from that merge (863b7feb, 2026-12-02) to 46cc6db8 (2026-12-03), a
`windows-latest` part ran past 1,000 s on 8, the longest 1,087 s. The parts' own logs say why.
Each part built the whole workspace's tests, then ran its share:

| platform | parts read | build | a part's tests | a run's tests, all parts |
|---|---:|---:|---:|---:|
| `windows-latest` | 96 | 382 to 854 s, median 550 | 41 to 319 s | 685 to 1,074 s |
| `windows-11-arm` | 48 | 250 to 510 s, median 418 | 154 to 327 s | 702 to 767 s |
| `macos-latest` | 80 | 153 to 638 s, median 471 | 60 to 323 s | 723 to 1,070 s |

The build is nextest's `Finished` line and the tests its `Summary` line, read from each part's
log. On `windows-latest` the median part spent 550 s building and 146 s testing. A seventh part
would have taken about 20 s of tests off each part and nothing off its build.

**Decisions.**

1. **One build a platform.** `test (<os>, build)` builds every test of the workspace, packs the
   test programs into one archive with [cargo-nextest's `archive`][archive], and hands it on as
   an artifact kept for a day. It then runs the doctests, which nextest doesn't run and which
   need the build. `test (<os>, K/N)` checks the repository out, fetches its platform's archive
   and runs part K of N from it (`cargo nextest run --archive-file`, the same `count:K/N`
   split as before), building nothing. Every test still runs once on each platform, and the
   build's options are the archive's, so the parts can't run a different build.
2. **Each platform's parts wait for that platform's build alone.** A matrix job can only wait
   for another job whole, so one build job over the five platforms would have held Linux's parts
   until the slowest build ended. Each platform has a build job and a parts job of its own; the
   steps are written once and shared between the ten jobs by YAML anchors.
3. **The parts.** Three on `ubuntu-latest`, `macos-latest` and `windows-11-arm`, two on
   `ubuntu-24.04-arm`, five on `windows-latest`: 16 parts and 5 builds, where 18 parts each
   built. A part is now its share of the tests and about a minute of setup.
4. **The required checks.** `test (<os>)` passes only when all five builds and all five sets of
   parts passed. A part whose build failed is skipped, and a skipped part is no pass.
5. **A test finds the program it runs at run time.** A test run from an archive has no build
   directory: the `hpr` program is where the archive was unpacked, and nextest names the place
   in `CARGO_BIN_EXE_hpr` when it runs the test. The CLI's tests took the path cargo gave when
   it compiled them (`assert_cmd`'s `cargo_bin_cmd!`), which exists only in the job that built.
   They now read the variable at run time and fall back to the compile-time path when it is
   unset. A test fails any other use of the compile-time path.
6. **The budget still reads one run.** The question was whether one run is too noisy a
   measure: the same tree gave one part 827 s, 915 s and 1,349 s. Of main's 45 passing runs of
   a pull request's checks from 2026-11-26 to 2026-12-03, a job passed 1,200 s on four.
   Two were a real slowdown (both runs at e533d0aa, which ADR-383 answered). Two were noise:
   a `macos-latest` test part at 1,246 s that had taken 625 to 1,125 s on the five runs before,
   and the `windows-latest` part at 1,349 s. A median of the last three runs would have passed both, but it would also
   pass a job that breaks the budget on one run in three, which is a pull request in three
   waiting past the 20 minutes the budget exists to hold, and it would need each job matched by
   name across a change of layout such as this one. The cheaper answer to noise is distance from
   the line, which decision 1 gives the test jobs, and ADR-383's repair when a run is slow all
   the same: one run started by hand on the branch.

**Consequences.**

- On the branch's own run the longest test job took 596 s, where a `windows-latest` part passed
  1,000 s on half of main's runs before (*Measured*, below).
- A platform's tests now end one build and one part after they start, not one part with its
  own build. The parts can no longer hide a slow build among themselves, and a slow build shows
  as one job by name.
- Decision 6 is to be looked at again if a job of a pull request's checks passes 1,200 s on a
  run of main while the runs before and after it, on trees that don't change that job, hold it
  under 1,000 s, twice in any 30 runs. The jobs nearest the line are now the fit's slices, which
  this change doesn't touch.
- A test that reads a file from the build directory, or takes a program's path at compile time,
  passes on the Mac's gate (which builds and runs in one place) and fails in CI's parts. The
  second has a test; the first has none, and CI's run of the pull request is what finds it.
- `xtask/src/ci_budget.rs`: `every_platforms_test_parts_cover_its_tests_once` holds the layout
  (each platform's build, its parts 1 to N, what each runs, and the ten jobs the required
  checks wait for), and `no_test_takes_a_programs_path_from_compile_time` holds decision 5.
  `crates/hpr-cli/tests/support/bin.rs` is the one place that names the program.

**Measured.** One run of every check on the branch, started by hand before the pull request
(run 47271348848, 2026-12-03), every job passing:

| platform | build job | of it, the build | parts | a part's tests | tests run |
|---|---:|---:|---|---:|---:|
| `ubuntu-latest` | 309 s | 248 s | 233, 299, 398 s | 174 to 288 s | 4,730 |
| `ubuntu-24.04-arm` | 314 s | 258 s | 391, 310 s | 246 to 335 s | 4,730 |
| `macos-latest` | 528 s | 462 s | 356, 542, 261 s | 225 to 477 s | 4,730 |
| `windows-latest` | 596 s | 520 s | 340, 174, 215, 264, 340 s | 113 to 284 s | 4,724 |
| `windows-11-arm` | 523 s | 418 s | 239, 391, 247 s | 189 to 327 s | 4,724 |

The parts of a platform add up to the same count on both Linux platforms and on both Windows
ones, six fewer on Windows (tests that Windows passes over). Main's run at 1540cd42, before the
change, ran 4,729 and 4,723: the branch adds one test, and none is lost. A build job is
its build and 56 to 105 s more (setup, the archive, the upload and the doctests), so with
the builds read above (382 to 854 s on `windows-latest`) the longest build job would have run
about 930 s. That is under the issue's 1,000 s but not far under it on the slowest runner:
whether ten runs of main in a row hold is read on main after the merge, on the issue.

The same run timed the `windows-latest` build job six more times from an empty cache, three with
the toolchain's own linker and three with LLVM's `lld-link`: 511, 836 and 609 s against 530, 818
and 605 s. The linker makes no difference that shows, and two identical jobs on two runners
differed by 325 s. An earlier run's single pair had read 2 minutes in the other linker's favor,
which was that noise.
