# ADR-411: Intel Macs join the release, and are checked each night (2026-12-08)

- **Status:** accepted; meets [M10.2a7](../decisions-and-roadmap.md#m10-2a7) ([ADR-405][adr-405]): closes [#438][i438] by a fix that meets its *done when*, inside [ADR-399][adr-399]'s one session; amends [ADR-222][adr-222] decision 1 (Intel Macs are checked each night, not on every pull request) and [ADR-138][adr-138]'s count of Rosenbrock's global minima (300 seeds, not 20)
- **Summary:** Intel Macs are the sixth platform release 0.2 is built for. Three things kept them out: an optimizer test whose count over 20 random seeds came out one short there, a license tool that wouldn't install, and a test that held every Mac to an Apple-silicon Mac's last digit. The count now runs over 300 seeds, held to the same 85%. The tool is built from source there. The digit is held on Apple silicon alone. GitHub runs only five Mac jobs at once here, so the Intel jobs run each night instead of on every pull request. The release builds and tests an Intel Mac archive and wheel like the other five.

[adr-138]: 0138-optimization-cma-es-first-held-to-test-functions.md
[adr-149]: 0149-m0-5e-g-reviews-while-ci-runs-a-faster-gate-and.md
[adr-222]: 0222-six-platforms-tested-on-every-pull-request.md
[adr-399]: 0399-intel-macs-may-wait-for-a-later-release.md
[adr-405]: 0405-m10-2a-in-seven-the-releases-issues-one-increment-each.md
[i438]: https://github.com/nrdptel/fusionspace-eridanus/issues/438
[limits]: https://docs.github.com/en/actions/reference/limits
[about]: https://github.com/EmbarkStudios/cargo-about/releases

**Context.** [ADR-222][adr-222] named six platforms for CI's per-platform jobs and for the
release's files: Linux, Windows and Macs, each on x86-64 and on 64-bit ARM. Five have run since.
The first run on GitHub's Intel Mac machine, `macos-15-intel`, failed two things, kept as
[#438][i438]. [ADR-399][adr-399] gave the work one session before Intel Macs dropped from
release 0.2. This work's first run there found a third.

- **A count over 20 seeds.** CMA-ES is the optimizer in the library's `optimize` module. One of
  its tests minimizes Rosenbrock's function in ten variables from seeds 1 to 20. The function has
  a local minimum beside its global one, so some runs end in the wrong one, and the test asked
  for the global minimum from at least 17 of the 20. That is the low end of what S. Kern,
  N. Hansen and P. Koumoutsakos report at 4 to 16 variables, 17 to 19 of 20 ("Local meta-models
  for optimization using evolution strategies", *PPSN IX*, 2006, Table 3). [ADR-138][adr-138]
  measured exactly 17 on Apple silicon, and 290 of seeds 1 to 300. The Intel Mac reached it from
  16, in October, at an earlier commit.

  Which seeds miss differs from one platform to the next. The test now prints its count and the seeds that end in
  the local minimum
  (`cargo test -p fusionspace-hpr-analysis --test integration rosenbrock -- --nocapture`). On Apple
  silicon it gives 17 of the first 20 and 290 of 300, missing from seeds 9, 11, 15, 31, 134, 148,
  155, 167, 174 and 194. The Intel build run on Apple silicon under Rosetta, Apple's translator
  for Intel programs (the same command with `--target x86_64-apple-darwin`), gives 20 of the
  first 20 and 290 of 300, missing from seeds 66, 76, 117, 134, 190, 193, 204, 230, 259 and 282.
  Only seed 134 is on both lists. The likely cause, which hasn't been isolated, is that each
  platform's math library rounds some functions its own way in the last bit, and a run that
  starts a bit apart can take the other path. The Intel Mac machine's own count over 300 seeds
  wasn't read: the test passes there, so it is at least 255. If each seed is an independent
  draw that reaches the global minimum with a chance of 290 in 300, 20 seeds give 16 or fewer once in about 260 tries (0.39%), and 17 or
  fewer once in 36. The test sat on its own bound.

- **A tool with no Intel Mac program.** The release's archives and wheels carry the license
  texts of every crate compiled in, which `cargo about` writes. The workflow installs it as a
  ready-made program, and [its releases][about] from 0.9.0 to 0.9.3 have none for Intel Macs. The
  install step ended without one, and the build stopped at "no such command: `about`".

- **A digit held on every Mac.** A fit's last digits move from one platform to the next, so the
  guide's quoted outputs are held to the digit only where they are written, on a Mac with Apple
  silicon, and by their words elsewhere. One test of `hpr fit` asked for the digits on any Mac.
  On the Intel Mac the fit printed a misfit of 127.7 where the guide quotes 127.8 (run
  48014219077, `test (macos-15-intel, 1/6)`).

The same run showed what the Intel Mac costs CI. [GitHub runs at most five macOS jobs at
once][limits] for an account on its Free, Pro or Team plan, and Intel and Apple-silicon jobs
count together: neither run below had more than five going. The Apple-silicon jobs already wait
on that. In main's run 47920242844 on December 7, 2026, the 15 macOS jobs took 8,022 s between
them. The six parts of the fit's slice started 6 to 15 minutes after the run made them, and the
tests' parts waited 11 to 14 minutes after their build. The run took 29 min 39 s, and its last
macOS job ended 41 s before it did.

Run 48014219077, on this branch, ran every per-platform job of a pull request on the Intel Mac
too. Its Intel jobs
started with nothing cached. Its Apple-silicon jobs started from main's caches, so the two
columns aren't like for like:

| Job | On `macos-15-intel`, nothing cached | On `macos-latest`, from main's caches |
|---|---|---|
| the tests' build | 719 s | 519 s |
| the tests' parts | 241 to 425 s (six) | 200 to 448 s (three) |
| the examples | 1,186 s | 589 s |
| the reports | 450 s | 186 s |
| the Python package | 523 s | 161 s |
| `validate` | 807 s | 502 s |
| the fit's slice | 802 to 2,107 s (twelve parts, 14,694 s in all) | 522 to 869 s (six parts, 4,449 s in all) |
| all of them | 20,290 s (23 jobs) | 7,610 s (15 jobs, with the iPhone build) |

Five jobs at a time, 20,290 s is 68 minutes added to a pull request's run, which takes half an
hour now. That is a first run's cost. With caches the Intel jobs would take less, by an amount
that wasn't measured. If they took no longer than the Apple-silicon jobs did here, they would
still add 25 minutes.

**Decision.**

1. **Rosenbrock's count runs over 300 seeds, held to the same rate.** The test asks for the
   global minimum from at least 85% of seeds 1 to 300, which is 255. That is still Kern, Hansen
   and Koumoutsakos's low end, 17 of 20, now on fifteen times the seeds. Their runs started
   anywhere in [−5, 5]ⁿ and the test's start at 0 with steps of 0.5, so 85% is a bar borrowed
   from the paper, as it was before, not a rate published for this start. Every run must still
   end at one of the two minima, on every platform. pycma, the reference program, ran seeds 1 to
   20, so the evaluation counts are compared with pycma's over those 20 as before.

   What that changes, for a method that reaches the global minimum at a given true rate, if seeds
   are independent draws:

   | True rate | Passed 17 of 20 | Passes 255 of 300 |
   |---|---|---|
   | 96.7% (measured) | 99.6% of the time | every time |
   | 90% | 87% | 99.8% |
   | 85% | 65% | 54% |
   | 80% | 41% | 1.6% |
   | 75% | 23% | 0.002% |

   The new count passes a method at 80% once in about 60 runs, where the old one passed it 41% of
   the time. It doesn't fail the method as measured, where the old one failed it on one platform
   in about 260. It gives up this: a fall that stays above about 86% passes more often than it did,
   at 90% nearly always, where the old count failed it 13% of the time.

   Not chosen: 16 of 20, which fits one more machine and nothing else; and a bound worked out
   from the measured 290 of 300, which would judge the method by its own earlier run.

2. **`cargo about` is built on the Intel Mac.** There the release's jobs run
   `cargo install cargo-about@0.9.2 --locked --features cli`, the version the other five install
   ready-made. The `cli` feature matters: without it cargo builds the crate's library, installs
   no program and reports success. The build took 197 s of the wheel's job and 281 s of the
   archive's (run 48018172253).

3. **The guide's digits are held on Apple silicon alone.** The `hpr fit` test compares the
   guide's quoted caveat to the digit on macOS on Apple silicon, and with any number standing for
   a number everywhere else, the Intel Mac now among them. That is the rule `cargo xtask` already
   follows for the guide's other fitted outputs.

4. **Intel Macs are checked each night, not on every pull request.** This amends
   [ADR-222][adr-222] decision 1 for the Intel Mac alone. The tests, the examples, the Python
   package, the reports, `validate` and the fit's slice each have a job on `macos-15-intel` that
   takes the other platforms' steps whole (YAML anchors, so a step added for the five runs on the
   sixth). They run on the nightly run and on a run started by hand with `full`, as the flight
   censuses have since [ADR-149][adr-149]'s amendment. The censuses' own matrix gains the Intel
   Mac. A job named `Intel Mac` passes only when every one of them did, and the night's alert
   waits for it, so a night that fails on the Intel Mac files the same `P-critical` issue as any
   other. `cargo test -p xtask` holds this layout in `ci.yml`, and breaks it twelve ways to see
   each caught.

   What that gives up: a change that breaks only the Intel Mac can merge, and is found by that
   night's run instead of by its own pull request. The release workflow isn't part of this
   decision: it builds and smoke-tests the Intel Mac's files on every run, as it does the
   others'.

   The tests run in six parts there and the fit's slice in twelve. A night's jobs aren't held to
   the 20 minutes a pull request's are.

5. **The release builds six.** `release.yml`'s `cli` and `wheel` jobs build and smoke-test an
   archive and a wheel on `macos-15-intel`, and the Homebrew formula is installed and tested
   there from that archive. [Install a release](../getting-started.md#install-a-release) and
   [How a release is built](../releasing.md) list the Intel Mac files from release 0.2.

**Consequences.** [ADR-399][adr-399]'s way out isn't used: release 0.2 is built for six
platforms. The nightly run grows by the Intel Mac's jobs, five Mac jobs at a time. On main those
jobs save caches as the others do. The repository's caches were at GitHub's 10 GB limit when this was
written, so whether an Intel cache lasts until the next night isn't known. Checking Intel Macs on every pull request again needs more than five Mac jobs at once.
GitHub's table gives 50 to its Enterprise plan, and the page says its support can raise a limit
on request. GitHub retires `macos-15-intel` in fall 2027; [ADR-222][adr-222] decision 4 already
says what happens then.
