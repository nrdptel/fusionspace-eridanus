# ADR-411: Intel Macs join the release, and are checked each night (2026-12-08)

- **Status:** accepted; meets [M10.2a7](../decisions-and-roadmap.md#m10-2a7) ([ADR-405][adr-405]): closes [#438][i438] by a fix that meets its *done when*, inside [ADR-399][adr-399]'s one session; amends [ADR-222][adr-222] decision 1 (Intel Macs are checked each night, not on every pull request) and [ADR-138][adr-138]'s count of Rosenbrock's global minima (300 seeds, not 20)
- **Summary:** Intel Macs are the sixth platform release 0.2 is built for. Two things kept them out: an optimizer test whose count over 20 random seeds came out one short there, and a license tool that wouldn't install. The count now runs over 300 seeds and is held to the same published rate, so it measures the method on any machine. The tool is built from source on the Intel Mac. GitHub runs only five Mac jobs at once for this repository, and the Intel jobs are slow, so they run each night instead of on every pull request. The release builds and tests an Intel Mac archive and wheel like the other five.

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
release 0.2.

- **A count over 20 seeds.** CMA-ES is the optimizer behind `hpr optimize`. One of its tests
  minimizes Rosenbrock's function in ten variables from seeds 1 to 20. The function has a local
  minimum beside its global one, so some runs end in the wrong one, and the test asked for the
  global minimum from at least 17 of the 20. That is the low end of what S. Kern, N. Hansen and
  P. Koumoutsakos report at 4 to 16 variables, 17 to 19 of 20 ("Local meta-models for
  optimization using evolution strategies", *PPSN IX*, 2006, Table 3). [ADR-138][adr-138] measured exactly 17 on
  Apple silicon, and 290 of seeds 1 to 300. The Intel Mac reached it from 16.

  Which minimum a run ends in is settled in its first generations. Each platform's math library
  rounds `exp` and `ln` its own way in the last bit, and on this function such a difference grows
  until the run takes the other path. The same code gave three counts over seeds 1 to 20: 17 on
  Apple silicon, 16 on the Intel Mac machine, and 20 when the Intel build ran on Apple silicon
  under Rosetta, Apple's translator for Intel programs. Over seeds 1 to 300 the Apple-silicon
  build and the Intel build under Rosetta each reached the global minimum from 290, and each
  missed it from ten seeds: 9, 11, 15, 31, 134, 148, 155, 167, 174 and 194 on the first, and 66,
  76, 117, 134, 190, 193, 204, 230, 259 and 282 on the second. Only seed 134 is on both lists. So
  the rate belongs to the method, and which seeds miss belongs to the machine. If each seed
  reaches the global minimum 290 times in 300, 20 seeds give 16 or fewer once in about 260 tries
  (0.39%), and 17 or fewer once in 36. The test sat on its own bound and failed by chance.

- **A tool with no Intel Mac program.** The release's archives and wheels carry the license
  texts of every crate compiled in, which `cargo about` writes. The workflow installs it as a
  ready-made program, and [its releases][about] from 0.9.0 to 0.9.3 have none for Intel Macs. The
  install step ended without one, and the build stopped at "no such command: `about`".

Fixing both showed a third thing: what the Intel Mac costs CI. [GitHub runs at most five macOS
jobs at once][limits] for an account on its Free, Pro or Team plan, on Intel and Apple-silicon
machines together, as the runs below show. The Apple-silicon jobs already wait on that. In main's
run 47920242844 on December 7, 2026, the 15 macOS jobs took 8,022 s between them. The six parts
of the fit's slice started 6 to 14 minutes after the run made them, and the tests' parts waited
12 to 14 minutes after their build. The run took 29 min 39 s, and its last macOS job ended 41 s
before it did. A run of every per-platform job on the Intel Mac too (run 48014219077, this
branch, with nothing cached) never had more than five macOS jobs going. Its Intel jobs took:

| Job on `macos-15-intel` | Time | The same job on `macos-latest`, same run |
|---|---|---|
| the tests' build | 719 s | 519 s |
| the examples | 1,186 s | 589 s |
| the reports | 450 s | 186 s |
| the Python package | 523 s | 161 s |
| `validate` | 807 s | 502 s |
| the fit's slice, one twelfth | 973 to 2,107 s (four parts) | 522 to 861 s for one sixth (four parts) |

The fit's slice alone, at about 1,400 s a twelfth, is over four hours of machine time. Five jobs
at a time, the Intel jobs would add more than an hour to every pull request's run, which takes
half an hour now.

**Decision.**

1. **Rosenbrock's count runs over 300 seeds, held to the same rate.** The test asks for the
   global minimum from at least 85% of seeds 1 to 300, which is 255. That is still Kern, Hansen
   and Koumoutsakos's low end, 17 of 20, now on fifteen times the seeds. Every run must still end
   at one of the two minima, on every platform. pycma, the reference program, ran seeds 1 to 20,
   so the evaluation counts are compared with pycma's over those 20 as before. The test takes
   2.7 s in an unoptimized build on Apple silicon.

   What that changes, for a method that reaches the global minimum at a given true rate, if seeds
   are independent draws:

   | True rate | Passed 17 of 20 | Passes 255 of 300 |
   |---|---|---|
   | 96.7% (measured) | 99.6% of the time | every time |
   | 90% | 87% | 99.8% |
   | 85% | 65% | 54% |
   | 80% | 41% | 1.6% |
   | 75% | 23% | 0.002% |

   The new count fails a method below the published rate almost surely, where the old one
   passed it often. It never fails the method as measured, where the old one failed it on one
   platform in about 260. It gives up one thing: a fall from 97% to about 90% passes. The old
   count caught that only 13% of the time, and no source says 90% would be wrong.

   A probe shows what each count sees. With one parent in place of five, a method weakened on
   purpose, seeds 1 to 20 gave 19, more than the unchanged method's 17, and seeds 1 to 300 gave
   265 against 290. The count over 20 would have read the weaker method as the better one. The
   count over 300 shows the fall and still passes it, at 88%. Three other tests in the file fail
   that method: the parameters against pycma's, the update worked out again generation by
   generation, and the ellipsoid's runs.

   Not chosen: 16 of 20, which fits one more machine and nothing else; and a bound worked out
   from the measured 290 of 300, which would judge the method by its own earlier run.

2. **`cargo about` is built on the Intel Mac.** There the release's jobs run
   `cargo install cargo-about@0.9.2 --locked --features cli`, the version the other five install
   ready-made. The `cli` feature matters: without it cargo builds the crate's library, installs
   no program and reports success. The build took 197 s of the wheel's job (run 48018172253).

3. **Intel Macs are checked each night, not on every pull request.** This amends
   [ADR-222][adr-222] decision 1 for the Intel Mac alone. The tests, the examples, the Python
   package, the reports, `validate` and the fit's slice each have a job on `macos-15-intel` that
   takes the other platforms' steps whole (YAML anchors, so a step added for the five runs on the
   sixth). They run on the nightly run and on a run started by hand with `full`, as the flight
   censuses have since [ADR-149][adr-149]'s amendment. The censuses' own matrix gains the Intel
   Mac. A job named `Intel Mac` passes only when every one of them did, and the night's alert
   waits for it, so a night that fails on the Intel Mac files the same `P-critical` issue as any
   other. `cargo test -p xtask` holds all of this in `ci.yml`.

   What that gives up: a change that breaks only the Intel Mac can merge, and is found by that
   night's run instead of by its own pull request. The release workflow isn't part of this
   decision: it builds and smoke-tests the Intel Mac's files on every run, as it does the
   others'.

   The tests run in six parts there and the fit's slice in twelve. A night's jobs aren't held to
   the 20 minutes a pull request's are.

4. **The release builds six.** `release.yml`'s `cli` and `wheel` jobs build and smoke-test an
   archive and a wheel on `macos-15-intel`, and the Homebrew formula is installed and tested
   there from that archive. [Install a release](../getting-started.md#install-a-release) and
   [How a release is built](../releasing.md) list the Intel Mac files from release 0.2.

**Consequences.** [ADR-399][adr-399]'s way out isn't used: release 0.2 is built for six
platforms. The nightly run grows by the Intel Mac's jobs, five Mac jobs at a time. Checking Intel
Macs on every pull request again needs more than five Mac jobs at once, which GitHub gives only
on its Enterprise plan (50), or Intel jobs several times faster. GitHub retires `macos-15-intel`
in fall 2027; [ADR-222][adr-222] decision 4 already says what happens then.
