# The flattering-side sort: the issues opened since

Which core-envelope issues opened after [the flattering-side sort](flattering-side-sort.md)'s day can make a number HPR Sim
prints look safer than it is, and which print a warning naming them? Release 0.2's checklist asks for both, as the sort does.
How far to trust it: each sort rests on what the issue and its comments show, not on a new measurement; a blind audit of 10
agreed on 9 (below). The rules, the five sorts and the flattering side of each number are the [first note](flattering-side-sort.md)'s §2. The labels are the
project's: `env-core` marks an issue inside the core envelope, Mach 0 to 2.5, and `P-critical` one to fix first.

## The population

[ADR-451](../decisions/0451-m10-2b8-the-checklist.md), for [M10.2b8](../decisions-and-roadmap.md#m10-2b8), sorts the same
way each issue opened, reopened or labeled `P-critical` or `env-core` after the record's day, to December 20, 2026: 149, all
opened in that time, none reopened or labeled later. A merged fix had closed 43 of them by then, and
pull request #2168 fixes 7 more. Since then
[ADR-488](../decisions/0488-a-delay-from-the-burns-end-and-a-canopy-filled-over-a-distance.md)'s pull request closes 4: #1811, #1813, #1830 and #1870. None of those has a row.
#2150, a night run's timing flake closed by hand, keeps one. So does #1847, one sentence of the motor guide, which the same pull request closes.
[ADR-487](../decisions/0487-the-warnings-figures-held-to-their-sources.md)'s pull request closed five more, #1812, #1826, #1827, #1828 and #2127, which asked for a warning or a
better one. The errors stay, so their rows do too. So 95 rows are left, each marked `since = true`.

## What the sort found

| sort | issues | warned by name | not warned |
|---|---|---|---|
| flattering | 16 | 16 | 0 |
| mixed | 5 | 5 | 0 |
| unknown sign | 11 | 11 | 0 |
| safe side | 3 | not needed | not needed |
| not an accuracy error | 60 | not needed | not needed |
| all | 95 | 32 | 0 |

**Warned by name (32):** #1805, #1807, #1812, #1814, #1815, #1817, #1826, #1827, #1828, #1829, #1878, #1888, #1936, #1950, #1977, #1984, #2059, #2078, #2080, #2109, #2114, #2124, #2127, #2133, #2134, #2135, #2136, #2137, #2138, #2139, #2140 and #2149. **Not warned (0):** none.

## The blind audit

The 10 of these, open when it was drawn, whose SHA-256 of `ADR-412:<n>` is lowest, sorted from the issues
alone by a validation audit. They are #1812, #1816, #1848, #1849, #1852, #1869, #1872, #2038, #2114 and #2134. It agreed with the sort on whether a warning is
needed for 9. On #2114 it read mixed where the sort read safe, and the row takes mixed, the cautious sort (ADR-451
decision 3): one disagreement, at the limit of 1 and not past it.
