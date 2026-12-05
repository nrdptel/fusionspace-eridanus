# ADR-404: Main's own gate keeps to the checks CI can't run (2026-12-05)

- **Status:** accepted; amends [ADR-324][adr-324] decision 2 (main's own gate); keeps its other decisions
- **Summary:** Main's own gate ran every step of the gate on each new tip of main, about 28 minutes a run, before the next piece of work started. In 97 runs it found no defect. CI runs every one of those steps but one on each push to main. The gate now runs only that one, the checks on the reference data under the gitignored `refs/`, and leaves the rest to CI's run on main.

[adr-324]: 0324-one-full-gate-a-pull-request.md

**Context.** [ADR-324][adr-324] decision 2 gave main a gate of its own on the maintainer's Mac.
On each new tip of main, before the next piece of work starts, every step of `scripts/gate.sh`
runs, the `refs/` checks and the Python suite included. A pull request's later commits run only
the steps they touch, so this was there to catch what they could let through: a `refs/` check a
late commit didn't run, a report that moved in its last digits, or two pull requests that pass
apart and fail together.

Its runs from 2026-11-06 to 2026-12-05, from the gate's history (one line a run, kept on the
maintainer's Mac and not in the repository, so these figures can't be rechecked from it):

| | |
|---|---|
| full runs | 97, 45.9 hours in all |
| a run, over the last 20 | median 1,671 s, from 1,572 to 2,343 s |
| failed | one, the site step on 62204939 (2026-11-15), which passed when run again unchanged |
| defects found | none |

CI's run on each push to main runs every job of a pull request's run, 94 on 2026-12-05, and then
deploys the site. They cover formatting, lints, the tests and doctests on five platforms, the
examples, the Python suite and the reports' checks on five platforms, the fit's slices, the evidence
register, the WebAssembly check, the dependency check and the site. Of main's last 40 push runs on
2026-12-05, 36 had passed, three had failed and one was still running. One of the three failed the
site check on a tip (19144155) that main's own gate had passed.

The part of the gate CI can't run is `refs`: 20 checks that read the reference data kept under the
gitignored `refs/`, which never leaves the maintainer's Mac. In the gate's latest runs that named
them without the reports' check, they took 512 to 516 s.

**Decisions.**

1. **Main's gate runs the `refs/` checks.** On each new tip of main, before the next piece of
   work starts, `scripts/gate.sh refs` runs. A failed check runs once more before the failure is
   recorded, as before, and a recorded failure is fixed first, test first.
2. **CI's run on main is the rest of it.** A failed run of CI on main's tip is the next piece of
   work's first job, as a failed main gate is. Its failed jobs are run once more, and if they fail
   again, main is fixed first.
3. **What moves later.** The Mac's own check of the reports, which holds them byte for byte, no
   longer runs on main's tip. A report that moved in its last digits on main is now caught by the
   next pull request's full gate, which merges main first, rather than before that pull request's
   work starts. That check found nothing in the 97 runs.

**Alternatives.**

- *Keep the full gate on main.* About 28 minutes before every piece of work, for no defect found
  in 97 runs.
- *`refs` and the reports' check.* About 18 minutes, keeping the byte-for-byte check of the reports
  on main. It found nothing in the 97 runs, and every pull request's full gate runs it anyway.
- *No gate on main.* The `refs/` checks would then run only in pull requests that change physics,
  so a check two pull requests broke together would wait for the next one that does.

**Consequences.**

- About 9 minutes a run instead of about 28.
- The gate's own history keeps counting its runs, their time and what they catch. If a defect
  turns up that the full gate would have caught before CI on main or the next pull request did,
  this decision is looked at again.
