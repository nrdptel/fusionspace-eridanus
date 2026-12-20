# ADR-451: M10.2b8: release 0.2.0's checklist (2026-12-20)

- **Status:** accepted; works toward [M10.2b8][m10-2b8] ([ADR-412][adr-412]); sorts the issues opened since [M10.2b2][m10-2b2]'s record and warns of those that need it; moves three drag warnings' edges earlier and widens a fourth on their issues' evidence; adds the warnings the sort asks for; changes no model, tolerance or reference
- **Summary:** 149 issues were opened with `env-core` or `P-critical` between the flattering-side sort's day, December 8, 2026, and December 20. The record now sorts each of them the same way. A merged fix had closed 43 by then, and this milestone's pull request fixes seven more. Of the 99 left, 36 need a warning, and each now prints one naming it. A blind audit re-sorted 10 of them and disagreed on one. The pages' *being prepared* sentences and the footer's *In preparation* now have a step of their own, in the commit the publishing dispatch builds from.

[m10-2b2]: ../decisions-and-roadmap.md#m10-2b2
[m10-2b8]: ../decisions-and-roadmap.md#m10-2b8
[adr-162]: 0162-the-suite-and-its-releases.md
[adr-188]: 0188-release-notes-and-the-flattering-side-survey.md
[adr-412]: 0412-m10-2b-in-eight-the-release-one-part-of-its-checklist-each.md
[adr-429]: 0429-m10-2b23-the-margins-printed-figures.md
[adr-449]: 0449-m10-2b6-the-version-the-changelog-and-a-readme-that-leads-with-a-flight.md
[sort]: ../research/flattering-side-sort.md
[i2114]: https://github.com/nrdptel/fusionspace-eridanus/issues/2114
[i2165]: https://github.com/nrdptel/fusionspace-eridanus/issues/2165
[i2166]: https://github.com/nrdptel/fusionspace-eridanus/issues/2166

**Context.** [ADR-412][adr-412] left the checklist for last: [ADR-162][adr-162] §2's list
holds at a commit on `main`, shown by a `Release` dispatch from that commit, and every issue
opened, reopened or labeled `P-critical` or `env-core` since M10.2b2's record is sorted the same
way, with no flattering-side issue left unwarned in the changelog's known gaps. The record's day
was December 8, 2026. The project files a follow-up issue for each review's leftovers, so twelve
days added 149.

**Decision.**

1. **The population.** Every issue that carries `env-core` or `P-critical` and was updated since
   December 8 was read with its timeline. Those opened after the record's day, or reopened or
   labeled since, are the population: 149, all opened between December 9 and 19, none reopened
   and none labeled later. 145 carry `env-core`; 4 are night-run failures labeled `P-critical`,
   all closed. 44 of the 149 are closed: 43 by a merged pull request (#2086 by hand once #2076,
   which fixed it, had passed a full run) and one, #2150, by hand as a timing flake. A closed
   issue keeps a row unless a merged fix closed it, as ADR-412 asks, so #2150 is sorted.
2. **One record, its new rows marked.** The 99 rows left once the seven fixed here are out go in the same file, each marked
   `since = true`, with the population and its closed issues in a `[since]` table. M10.2b2's tests
   read its own rows only, so its population, its counts and its audit of 30 stay as they were
   drawn. The changelog's test and the warnings' test read every row.
3. **A blind audit of 10.** ADR-412's rule, at a third of its size: the 10 open issues of the
   population whose SHA-256 of `ADR-412:<n>` is lowest, sorted from the issues alone by a validation
   audit that saw no draft. More than 1 disagreement on whether a warning is needed would have
   sorted all 99 again, the same share as ADR-412's 3 of 30. The audit disagreed on one: [#2114][i2114], sorted safe (a guide
   with no copies reads the rail-exit speed low), which the audit read as mixed, since the
   library's examples print a guideless rail-exit speed with no warning and one meets a 100 ft/s
   minimum on the side that flatters. It takes the cautious sort, mixed, and #1201's warning,
   which every guideless design's rail-exit speed carries, now names it.
4. **A warning naming an issue meets the checklist; its issue's other work stays open.** Several
   of the 36 are follow-ups whose own *done when* asks more than a warning: a test that ties a
   quoted figure to its fixture, an amended record. ADR-412 asks for one of three outcomes, and a
   warning naming the issue on its condition is the first. The rest of such an issue stays open
   under it. Three drag warnings move their edges earlier on their issues' evidence, and a fourth
   widens, which only warns more flights: base drag from Mach 0.6 (#1812), a cone-like nose from
   0.7 (#1828), a steep boattail from 0.8 (#1827), and the sharp-fin warning, still past Mach 1,
   on fins of every section (#1826). A fin set thicker than 7% of its root chord warns of #1984 at any speed. Seven
   issues are fixed outright instead (#1818, #1831, #1871, #1881, #1882, #1942 and #2045), and
   the record lists them as closed by this milestone's pull request. #2041 asked for figures
   rounded on their cautious side. Its fix rounds a simulated top speed up, as a flutter margin
   wants, and a log's top speed down, as [ADR-429][adr-429] reads a log, so it moves to *not an
   accuracy error*: the figures' own error is unchanged.
5. **The words that say a release is out.** [ADR-449][adr-449] decision 1 named 0.2.0 *being
   prepared* on the pages, and the footer of every page reads *In preparation*. All three flyers
   read the two as a contradiction while holding 0.2.0's files ([#2166][i2166]). `docs/releasing.md`
   now opens its publishing steps with the change, in one pull request merged just before the
   publishing dispatch, and a test holds its list to every tracked file that says *being
   prepared*, so a new such sentence fails it ([#2165][i2165]).

6. **The box is checked in the merged pull request, and the dispatch from `main` follows it.**
   The project marks a milestone met in the pull request that meets it (`cargo xtask records`),
   and a dispatch from `main` can only run once that pull request has merged. A squash merge of a
   branch up to date with `main` gives `main` the branch head's tree byte for byte, so a `Release`
   run from the pull request's last head builds what `main`'s merge commit holds. The run from the
   merge commit follows in the same cycle and is the *done when*'s evidence. If any of its jobs but
   the publishing ones fails, M10.2 goes back to open in `ROADMAP.md`, and its fix goes through a
   pull request of its own.

**Alternatives considered.**

- **A second record file for the issues since.** Rejected: the changelog's known gaps and the
  warnings' test must read both, and one file with a marker keeps one place to look.
- **The audit at ADR-412's size, 30.** Rejected: the population is a third of the size, and
  ADR-412's share of disagreements carries over.
- **Each follow-up's whole *done when* before the release.** Rejected: ADR-412 asks for a
  warning, a fix or a safe sign, and the release goes ahead on the first.

**Consequences.** No issue in the record needs a warning it lacks. The roadmap marks M10.2b8 met
in its pull request (decision 6), and the `Release` dispatch from `main`'s merge commit is its
evidence. The changelog's known gaps list
every one of the 153 accuracy issues the two sorts found open, each with the warning that names
it.
