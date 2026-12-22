# ADR-455: The gate's default run keeps the quick checks and what CI can't check (2026-12-21)

- **Status:** accepted; amends [ADR-324][adr-324] decision 1 (what a full gate and a fix's gate run) and replaces its decision 3 (the site step on prose); amends [ADR-149][adr-149] §4 (the gate's test step); keeps the 30-minute budget and every CI job; rests on [ADR-222][adr-222]'s platforms, which it leaves as they are
- **Summary:** The gate (`scripts/gate.sh`) is the maintainer's local run of the quicker of CI's checks. Its default run now leaves the site, the Python suite and 33 slow tests to CI, which main requires to pass. It keeps the quick steps, the page checks, the other tests, and everything that reads the private reference data CI doesn't have. The tests that most often catch a stale page or record run before the other tests, which are skipped if they fail. Past gates, worked out again, fall from a median of 22 to 14 minutes with the reference checks and from 9 to 4 without. The wait for CI ends at the first failed check.

[adr-149]: 0149-m0-5e-g-reviews-while-ci-runs-a-faster-gate-and.md
[adr-222]: 0222-six-platforms-tested-on-every-pull-request.md
[adr-282]: 0282-the-project-tests-each-ui-milestone-itself.md
[adr-324]: 0324-one-full-gate-a-pull-request.md
[adr-404]: 0404-mains-own-gate-keeps-to-the-checks-ci-cant-run.md
[adr-406]: 0406-the-gates-default-run-leaves-the-examples-check-to-ci.md
[ci-run]: https://github.com/nrdptel/fusionspace-eridanus/actions/runs/50739146328

**Context.** Two steps have already left the gate's default run for CI: `examples`
([ADR-406][adr-406]) and `validate` (2026-12-19). Its history (one line a run, kept on the
maintainer's Mac and not in the repository, so these figures can't be rechecked from it) shows
what the four steps this record changes cost. From 2026-12-14 to 12-21, 7.6 days, the gate ran 505
times, 77.4 hours in all. The `refs/` checks, which stay, took 20.1 of them.

| step | runs | failed | hours |
|---|---:|---:|---:|
| `test`, every test | 222 | 46 | 20.1 |
| `site`, the site built and laid out | 163 | 8 | 13.0 |
| `python`, the Python package's suite | 191 | 3 | 4.7 |
| `docs`, xtask's tests alone, in a build of their own | 100 | 28 | 3.5 |

- **The slow tests.** In one full run of 2026-12-21, 42 of 5,120 tests took 15 s or more, 60% of
  the tests' time added up.
- **What CI does with them.** In [one passing run on main][ci-run], 38 of the 42 ran for 3.4 s or
  more on each of CI's five platforms. The other four ended within 0.11 s on all five: they read
  files under `refs/`, which CI doesn't have, and pass without checking anything.
- **What they catch.** The work's own output from 2026-12-01, 22:03 UTC, to 12-21 names failed tests
  in 71 pieces of work (one sitting each, usually a few pull requests). Five of the 38 failed in
  three or more of them; all five check the committed pages, guides or printed outputs. The other 33
  failed in 8. These counts include failures made on purpose, to test a test, and one of the 8 was
  seen only in CI's log. In the gate itself, the `test` step failed 83 times in that span. The tests
  that failed are known for 69 of those, and one had a test among the 33.
- **The order.** Of those 69, 53 had a failed test of xtask's, and 47 of the 53 had no other
  crate's. Those tests ran last.
- **The wait.** `scripts/ci-wait.sh` waited for every check to end, though the work merges only when
  all of them pass.

**Decisions.**

1. **The default run** is `fmt`, `deny`, `evidence`, `clippy`, `doc`, `wasm`, `quick` and `test`. As
   before, a change adds the checks it needs: `pages` when it touches what they read, `refs` when
   it touches physics, and `ego` when it touches EGO. `python-refs` is new (decision 3).
2. **Left to CI:** `site` on every change, not only on prose; `python`; and 33 slow tests, listed
   by name in the nextest profile `gate` (`.config/nextest.toml`). Each still runs by name:
   `scripts/gate.sh site`, `python` or `slow`. Main requires CI's jobs for all three, and they run on
   every pull request, except that one changing only research notes skips the Python suite.
3. **Kept, since CI lacks files they read,** on all its platforms or some.
   - The four slow tests that read `refs/`.
   - The byte-for-byte comparison of `theme/` with the design system. The `site` step made it, and
     one of xtask's tests makes the same comparison, on every run.
   - Two tests of the Python suite. One reads private samples, so CI skips it everywhere. The other
     fits a public flight's log, which CI's Linux jobs alone fetch. They join `refs` as a check of
     their own, so main's own gate ([ADR-404][adr-404]) now runs them too. Without `refs`, they run
     as `python-refs` on the changes that used to bring in the whole suite, a page's words aside, and
     on changes to xtask's own log records.
4. **Kept by choice:** the five slow tests that failed in three or more pieces of work. A failure
   seen in CI costs a push and another CI run, 32 minutes in the run above.
5. **xtask's tests first.** They are a step of their own, `quick`, before the other tests. When it
   fails, the other tests and the slow steps are skipped. Naming `test` runs both. `docs` is now
   another name for `quick`, on the same build as the rest.
6. **The wait for CI ends at the first failed or cancelled check,** and names it. Two looks in a row,
   30 s apart, must show it, since just after a push GitHub can still show the last commit's
   cancelled checks; a pass needs two as well. `CI_WAIT_ALL=1` waits for them all.
7. **Captures** of a changed page, looked at for clipping ([ADR-282][adr-282]), still follow a
   passing layout check: `scripts/gate.sh site`, or the site CI built and checked
   ([ADR-324][adr-324], decision 4).

**What holds it.** Tests in xtask fail when CI stops running a step left to it, when
its test runs name a profile or a filter, when the list names a test that doesn't exist, or when a listed test reaches
`refs/` through its own file's functions and constants. They fail when a Python test that skips
without a file under `refs/` isn't one the gate runs. They run the gate itself on stand-in commands,
to hold which steps the kinds of change tried bring in. That CI's parts run every test once on each
platform was tested already.

**What it saves.** These are worked out, not measured. The 20 full gates that passed from 2026-12-19
to 12-21 include 14 without `validate`. For each, the seconds of its `site` and `python` steps come
off, and 125 s for the tests:

| full gates that passed | how many | median, before | median, after |
|---|---:|---:|---:|
| with the `refs/` checks | 7 | 1,297 s | 837 s |
| without them | 7 | 534 s | 250 s |

The 125 s is the 303 s that the tests took in a later full run of 2026-12-21, less the 178 s that a
replay of that run's times on ten cores gives for the two steps. The same replay gives 306 s for the
whole. Two small costs are left out: a second start of the test runner, and the Python tests that
stay.

**What moves later, and what is lost.**

- A site, Python or slow-test failure now shows in CI, after the pull request opens. In the week
  above those were 8, 3 and, of the 39 failed test steps whose tests are known, 1.
- The Python suite had joined the gate on 2026-10-28 because CI's Python job failed in 7 of the 71
  failed CI runs of the two weeks before (issue 919). In the week above, the gate's `python` step failed 3 times in 191 runs.
- CI lays the site out with Chrome on Linux. Chrome on macOS now does so only when `site` is named.
- The list goes stale as tests are added. The gate lists, without failing, a test that took 30 s
  and that the profile doesn't name.
- The check for `refs/` reads one source file. A listed test that comes to read `refs/` through
  another file would pass it, and then pass in CI unseen. A test's time in CI shows it.
- Found on the way, and older than this record: since `validate` left the default run, no automatic
  run compares the slice of the [flight fits](../physics/flight-fit.md) digit for digit. CI compares
  the slice's words and not its numbers, and the nightly run holds the whole report's figures within
  5% or 0.002, whichever is more. `scripts/gate.sh validate` still compares every digit.

**Alternatives.**

- *Leave out every slow test CI can run.* By the replay it would save 14 s more a run. The five
  kept failed in 28 of the 71 pieces of work.
- *Run a slow test only when its crate changes.* Of the 114 changes to Rust code merged since
  2026-12-01 (UTC), 104 touch `hpr-forensics`, `hpr-cli` or xtask, which hold 27 of the 33. It would
  save little.
- *Report every failure before stopping.* It would show both failures in the 6 of those 53 runs that
  had one on each side, and cost the other 47 about a minute and a half each.

**How it's judged.** The next review of how the work runs compares the gate's hours a week with the
71 hours that the figures above come to, and counts the CI runs that failed on a check this record moved.
If those cost more time than the gate saves, the check goes back.
