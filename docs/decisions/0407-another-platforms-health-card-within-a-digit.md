# ADR-407: Another platform's health card, its figures within a digit (2026-12-06)

- **Status:** accepted; fixes [#1776](https://github.com/nrdptel/fusionspace-eridanus/issues/1776), the nightly run's failed census. Amends how the synthetic census is held off macOS ([ADR-372][adr-372])
- **Summary:** The census's health cards print one flight's figures to three significant digits, and that flight differs a little off the Mac. On Linux on x86-64 the tuning set's first PerfectFlite flight's mean NIS reads 0.70710 against the Mac's 0.70752, either side of 0.7075, so its card says 0.707 where the committed one says 0.708. Off macOS a card's words are now held exactly and each figure within one unit of its last printed digit. On macOS, where the census is written, it is still held byte for byte

[adr-372]: 0372-the-census-in-one-build-and-a-sets-failed-draws-by-its-five-posteriors.md

**Context.** The synthetic census (`cargo xtask synthetic`) is written on macOS and checked each
night on five platforms. [ADR-372][adr-372] let an interval test's counts stand one flight off on
the other four, with their bands following, and held every other number, word and field exactly.
Its cards are the smoother's health card for each logger's first smoothed flight: sample counts,
the share inside the gate, the mean NIS (normalized innovation squared), the largest test ratio and
the de-weighted spans, as `hpr smooth` prints them.

On 2026-12-06 the nightly run failed on Linux x86-64, Linux on ARM and Windows on x86-64; macOS
and Windows on ARM passed. Each failed on the same card. Printing both texts on Linux x86-64 showed where: the PerfectFlite card's mean
NIS 0.707 against 0.708 and its largest test ratio 0.676 against 0.677. At full precision the Mac
reads 0.7075206 and 0.6769142, Linux 0.7070960 and 0.6764480: 0.06% and 0.07% apart, with the same
de-weighted spans to the last bit. Both Mac figures sit within 5e-4 of a rounding edge, so a
0.06% move prints one unit lower. The card first sat there after
[#1761](https://github.com/nrdptel/fusionspace-eridanus/pull/1761) moved that flight's charge
span; before, its figures lay further from their edges.

**Decision.** Off macOS, a card's text with each figure taken out must match the committed one
exactly, with the same number of figures, and each figure must lie within one unit of its last
printed digit (0.001 for 0.708, 0.1 for 31.6, 1 for 10755). Every other text in the census is
still held exactly, and the Mac's check is unchanged. The test
`another_platforms_health_card_stands_a_digit_off_at_most` pins the Linux case, and that two units
off, a changed word, and a figure more or fewer each fail.

**What this gives up.** Off macOS a card's figure may now move by one printed unit without the
check noticing: a sample count by one, a share by 0.1 points, a mean NIS by 0.001. A change in the
smoother that moved one flight's card by less than that on Linux but not on the Mac would pass
there; the Mac's byte-for-byte check, run before every merge that can move the census, still
catches it. Storing fewer digits was the other way, but the card is the text `hpr smooth` prints,
and three digits is what a reader needs from it.

**Why the platforms' flights differ.** Not settled here. The census's counts already move by a
flight off the Mac (ADR-372), so the flights are known to differ; a 0.06% move in one flight's
mean NIS is consistent with that but its cause was not traced.
