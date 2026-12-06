# ADR-406: The gate's default run leaves the examples check to CI (2026-12-06)

- **Status:** accepted; narrows the gate's default run ([ADR-324][adr-324]); keeps its other decisions and [ADR-149][adr-149]'s 30-minute budget
- **Summary:** The gate's default run no longer runs the examples check; `scripts/gate.sh examples` still runs it by name. CI runs the same check on five platforms on every pull request, and main requires those jobs. The step ran every example program and held what each prints to its committed output, about two minutes of each full run: in 522 runs it failed three times, and not once in its last 133. Meanwhile 15 of the 62 full gates that passed from November 30 to December 6 ran past the gate's 30 minutes.

[adr-149]: 0149-m0-5e-g-reviews-while-ci-runs-a-faster-gate-and.md
[adr-324]: 0324-one-full-gate-a-pull-request.md

**Context.** The gate (`scripts/gate.sh`) is the maintainer's local run of most of CI's checks
([ADR-324][adr-324]). One of its default steps was `examples`: `cargo xtask examples --check`
runs every example program and fails if one fails or prints anything but its committed
`<name>.output.txt`, the files the documentation's pages quote.

The step's runs, from the gate's history (one line a run, kept on the maintainer's Mac and not in
the repository, so these figures can't be rechecked from it):

| the `examples` step | |
|---|---|
| runs, 2026-10-20 to 2026-12-06 | 522, 18.7 hours in all |
| failed | three: 2026-10-25, 11-20 and 11-22 (UTC) |
| runs since the last failure | 133, none failed |
| seconds a run, in the full gates below | median 117.5, from 110 to 144 |

The gate has a budget of 30 minutes ([ADR-149][adr-149]). `cargo xtask ci-budget` fails a branch
whose newest passing full gate took longer, before its pull request opens and again before it
merges. The full gates that passed from 2026-11-30 to 2026-12-06, from the same history; the
`refs/` checks are those on the private reference data in the gitignored `refs/`, which join a
run when the branch changes a physics crate or another file they read:

| full gates that passed, 11-30 to 12-06 | all | those that also ran the `refs/` checks |
|---|---|---|
| how many | 62 | 38 |
| median time | 1,676.5 s | 1,743.5 s |
| over 30 minutes | 15 | 13 |
| over 30 minutes, with the examples step's own seconds taken off each | 6 | 4 |
| median time, with them taken off | 1,551 s | 1,618.5 s |

The last two rows are arithmetic on those runs, not a measurement of the gate without the step.

CI's `examples` job runs the same command on Linux and Windows (x86-64 and ARM) and on macOS, on
every pull request and every push to main, except one that changes only research notes. Main's
branch protection requires all five jobs to pass on a pull request's head before it merges.

**Decisions.**

1. **The gate's default run leaves `examples` out.** A full gate is a run of every default step,
   so a full gate no longer runs it, and its time no longer counts toward the 30 minutes.
2. **CI's `examples` jobs are the check.** They are unchanged: five platforms, every pull request,
   required before a merge.
3. **The step stays, by name.** `scripts/gate.sh examples` runs it. A change that means to move
   what an example prints writes the new output with `cargo xtask examples` and can run the step
   before it pushes. Run on a branch, the step's time is added to that branch's gate time, as any
   step the full gate lacked is.
4. **What moves later.** A change that moves an example's output without meaning to is caught by
   CI after its pull request opens, not by the gate before. The step failed three times in 522
   runs.

**Alternatives.**

- *Keep the step.* About two minutes of every full gate, for three failures in 522 runs and none
  in the last 133, with one full gate in four past its budget.
- *Run it only when a physics crate changed.* Those are the runs nearest the budget, since the
  `refs/` checks join them: 13 of their 38 ran past it. The step would stay where its time costs
  most.
- *A longer budget.* The budget is what keeps the gate from growing. It stays at 30 minutes.

**Consequences.**

- A full gate is about two minutes shorter.
- The gate's history keeps counting full gates over 30 minutes, and CI's history shows each pull
  request whose `examples` job failed. The next review of how the work runs reads both. If CI's
  `examples` job fails on more than three pull requests in the next 100, this decision is looked
  at again.
