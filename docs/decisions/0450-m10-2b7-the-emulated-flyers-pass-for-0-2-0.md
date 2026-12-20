# ADR-450: M10.2b7: the emulated flyers' pass for release 0.2.0 (2026-12-20)

- **Status:** accepted; meets [M10.2b7][m10-2b7] ([ADR-412][adr-412]); the first pass of [ADR-377][adr-377] §3; adds no model and changes no tolerance or reference
- **Summary:** Three written flyers, played by two reviewers that built none of it, did twelve tasks from a `Release` build's files and the analyzer's guide alone. All twelve succeeded inside their budgets. They caught two of the three defects a third reviewer planted in their copy, so the pass stands. The command line now refuses a design given where the log goes, and six pages were fixed. The other 24 problems are filed in #2166. The record says what the pass doesn't show, and so do the changelog and the guide's trust note.

[m10-2b7]: ../decisions-and-roadmap.md#m10-2b7
[adr-377]: 0377-no-release-waits-on-users-and-release-0-2-comes-next.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-449]: 0449-m10-2b6-the-version-the-changelog-and-a-readme-that-leads-with-a-flight.md
[page]: ../analyzer-flyers-pass.md
[i2165]: https://github.com/nrdptel/fusionspace-eridanus/issues/2165
[i2166]: https://github.com/nrdptel/fusionspace-eridanus/issues/2166

**Context.** [ADR-412][adr-412] set M10.2b7's *done when* from [ADR-377][adr-377] §2 and §3:
three personas, each from a cited public source, and their tasks with what counts as success,
committed before the pass; three flyers, played by at least two reviewers that built none of it,
starting from a `Release` dispatch's files and the guide alone; two or three defects planted by a
reviewer who plays no flyer, at least one caught or the pass runs again; each task's success,
time, steps and problems recorded; each problem fixed or filed; and what the pass doesn't show,
said in the record, the changelog's 0.2.0 entry and the analyzer's guide. Two facts shaped how:

- **The guide still says 0.2.0 is being prepared** ([ADR-449][adr-449] decision 1). Those
  sentences change in the commit the release is built from, so a pass run now reads them.
- **The forum threads fliers ask in can't be a persona's source.** Their terms bar reuse, so the
  personas come from rule books: the NAR's and Tripoli's Level 1 procedures, NASA Student Launch's
  2027 handbook, and the 2027 IREC rules. Each matches one of the three users the analyzer's guide
  names.

**Decision.**

1. **The plan was committed first.** [The record][page]'s personas and tasks were committed as
   `8a6cad3c` at 12:33 UTC on December 20, 2026, and the flyers started at 13:01 UTC. Success is
   judged against what the release prints for the same command, by the person running the pass.
2. **The files were a `Release` build of `main` at `e93d70b9`,** run 50624957568 with *publish*
   off: the Apple-silicon archive and its wheel, with the docs site built from the same commit's
   pages. Each flyer had a folder of its own copy and might download what the guide links to,
   never the program's source. Each flyer's brief, with its persona and its tasks' success words,
   is committed beside its record.
3. **Two reviewers played the three flyers,** at the same time. One played the Level 1 flier; the
   other the Student Launch flight lead and the IREC data lead. A third planted the defects and
   played none. Each
   flyer was told the files are 0.2.0, so where the guide sends them to the repository for
   `compare`, `fit` or `FlightLog`, the release's own files serve.
4. **Three defects, one of each kind:** `LICENSE-MIT` left out of the archive, the fitting page's
   command with its files swapped, and the own-logger page's unit given as m for ft. The first two
   were caught, the second by two flyers. Nobody caught the third: C's mapping had the right unit,
   and when C tried m and saw the apogee withheld, C took it for the analyzer working well.
5. **What the pass found is fixed where it's small.** The command line's `hpr analyze`,
   `hpr compare` and `hpr fit` now refuse a design given as the log and say to give the log
   first. Planting the swapped command showed that their error blamed the mapping instead. A
   refusal test pins each. Six pages say how to put `hpr` on the path, install a downloaded wheel,
   read the version, find the examples' files, read each interval's key, and round an interval
   outward before quoting it. Python's readings are unrounded, so a plain rounding can quote an
   interval narrower than the one stated. The rest is filed in [#2166][i2166], one checklist.
6. **A test holds the record's parts.** `cargo test -p xtask` fails when a persona lacks a cited
   source, a task lacks its budget or its result, a task is marked done past its budget, the
   planted defects number other than two or three or no flyer caught one, the link to the plan's
   commit, the `Release` run or the filed issue is missing, or the record, the changelog's entry
   or the guide's trust note stops saying what the pass doesn't show. Whether the commit came
   before the pass, and who played each flyer, it can't check; the record and the briefs say.

**Alternatives considered.**

- **One reviewer for all three flyers.** Rejected: [ADR-377][adr-377] §2 asks for more than one,
  since one reviewer meets much the same problems each time.
- **Rewrite the guide's "being prepared" sentences in the flyers' copy.** Rejected: that would
  test text the release doesn't yet hold. The flyers were told the files are 0.2.0 instead, and the
  record says the published wording went untested.
- **Fix every problem in this pull request.** Rejected: half change the command line's output,
  which would regenerate every example in the guide for wording a flyer got past.

**Consequences.** Release 0.2.0's checklist ([M10.2b8](../decisions-and-roadmap.md#m10-2b8)) has
its flyers' pass. The "being prepared" sentences confused all three flyers, which bears out
[ADR-449][adr-449] decision 1's step; [#2165][i2165] asks for it in that checklist. Release 0.5's study
pools this pass's two catches out of three with the later passes' ([ADR-377][adr-377] §4).
