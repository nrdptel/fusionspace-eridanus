# The flattering-side sort: the issues opened since

Which core-envelope issues opened after [the flattering-side sort](flattering-side-sort.md)'s day can make a number HPR Sim
prints look safer than it is, and which print a warning naming them? Release 0.2's checklist asks for both, as the sort does.
How far to trust it: each sort rests on what the issue and its comments show, not on a new measurement; a blind audit of 10
agreed on 9 (below). The rules, the five sorts and the flattering side of each number are the first note's §2.

## The population

[ADR-451](../decisions/0451-m10-2b8-the-checklist.md), for [M10.2b8](../decisions-and-roadmap.md#m10-2b8), sorts the same
way each issue opened, reopened or labeled `P-critical` or `env-core` after the record's day, to December 20, 2026: 149, all
opened in that time, none reopened or labeled later. A merged fix had closed 43 of them, which have no row.
#2150, a night run's timing flake closed by hand, keeps one. So 106 rows are sorted, each marked `since = true`.

## What the sort found

| sort | issues | warned by name | not warned |
|---|---|---|---|
| flattering | 20 | 8 | 12 |
| mixed | 12 | 2 | 10 |
| unknown sign | 12 | 1 | 11 |
| safe side | 3 | not needed | not needed |
| not an accuracy error | 59 | not needed | not needed |
| all | 106 | 11 | 33 |

**Warned by name (11):** #1807, #1811, #1812, #1814, #1815, #1826, #1827, #1828, #1878, #1888 and #1984. **Not warned (33):** #1805, #1813, #1817, #1818, #1829, #1830, #1831, #1870, #1871, #1881, #1882, #1936, #1942, #1950, #1977, #2041, #2045, #2059, #2078, #2080, #2109, #2114, #2124, #2127, #2133, #2134, #2135, #2136, #2137, #2138, #2139, #2140 and #2149.

## The blind audit

The 10 open issues of these whose SHA-256 of `ADR-412:<n>` is lowest, sorted from the issues
alone by a validation audit that saw no draft. They are #1812, #1816, #1848, #1849, #1852, #1869, #1872, #2038, #2114 and #2134. It agreed with the sort on whether a warning is
needed for 9. On #2114 it read mixed where the sort read safe, and the row takes mixed, the cautious sort (ADR-451
decision 3): one disagreement, under the limit of 1 fixed before the sort came back.
