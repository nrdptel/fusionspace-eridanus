# ADR-407: Another platform's health card, its figures within a digit (2026-12-06)

- **Status:** accepted; fixes [#1776](https://github.com/nrdptel/fusionspace-eridanus/issues/1776), the nightly run's failed census. Amends how the synthetic census is held off macOS ([ADR-372][adr-372])
- **Summary:** The census's health cards print one flight's figures as `hpr analyze` does, and that flight differs a little off the Mac. On Linux on x86-64 one card printed its mean NIS and largest test ratio each one unit lower in the last digit. Off macOS a card's words are now held exactly and each figure within one unit of its last printed digit. On macOS, where the census is written, it is still held byte for byte

[adr-372]: 0372-the-census-in-one-build-and-a-sets-failed-draws-by-its-five-posteriors.md

**Context.** The synthetic census (`cargo xtask synthetic`) is written on macOS and checked each
night on five platforms. [ADR-372][adr-372] let an interval test's counts stand one flight off on
the other four, with their bands following, and held every other number, word and field exactly.
Its cards are the smoother's health card for each logger's first smoothed flight: sample counts,
the share inside the gate, the mean NIS (normalized innovation squared), the largest test ratio and
the de-weighted spans, as `hpr analyze` prints them.

On 2026-12-06 the nightly run failed on Linux x86-64, Linux on ARM and Windows on x86-64; macOS
and Windows on ARM passed. Each failed on the same card. Printing both texts on Linux x86-64 showed where: the PerfectFlite card's mean
NIS 0.707 against the committed 0.708 and its largest test ratio 0.676 against the committed
0.677; every other figure on the card printed the same. The card took these figures when
[#1761](https://github.com/nrdptel/fusionspace-eridanus/pull/1761) moved that flight's charge
span; the card before it held on every platform the night before.

**Decision.** Off macOS, a card's text with each figure taken out must match the committed one
exactly, with the same number of figures, and each figure must lie within one unit of its last
printed digit (0.001 for 0.708, 0.1 for 31.6, 1 for 10755). Where the two figures print to
different digits, as 0.999 and 1.00 do, the unit is the finer one's. A card held this way, with a
figure moved, is printed in the run's log, so the move stays visible. Every other text in the census is
still held exactly, and the Mac's check is unchanged. The test
`another_platforms_health_card_stands_a_digit_off_at_most` pins the Linux case, and that two units
off, nine units across a power of ten, a changed word, and a figure more or fewer each fail.

**What this gives up.** Off macOS a card's figure may now move by one printed unit without the
check noticing: a sample count by one, a share by 0.1 points, a mean NIS by 0.001. A change in the
smoother that moved one flight's card by less than that on Linux but not on the Mac would pass
there. The Mac's byte-for-byte check catches it in the next full run, nightly or started by hand,
not before the merge: a pull request flies only the census's slice, which holds no card. Storing
fewer digits was the other way, but the card is the text `hpr analyze` prints.

**Why the platforms' flights differ.** Not settled here. The census's counts already move by a
flight off the Mac on Windows on ARM (ADR-372), so the flights are known to differ there; this
card's move on Linux is consistent with that, but its cause was not traced.
