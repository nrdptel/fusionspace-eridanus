# ADR-481: The search index is packed small and unpacked in the reader's browser (2026-12-30)

- **Status:** accepted; settles [#1522][i1522], by a way the issue didn't list; keeps the size limit of [ADR-354][adr-354] and changes the file it holds
- **Summary:** The file the site's search reads was 9.31 MB, 689,011 bytes under its limit, with 9 to 13 days of writing left. It is now written as lists and numbers, with a short script that turns it back into the same index in the reader's browser: 2.47 MB, with a year or more left at the rate the guide grows. A search finds the same sections in the same order. Leaving pages or figures out, or splitting the search by part, saved less or changed what a search finds. A reader's download falls from 2.08 to 1.42 MB, and is back at 2.08 MB in 69 to 90 days at that rate.

[adr-354]: 0354-the-search-index-is-held-to-mdbooks-own-bar.md
[i1522]: https://github.com/nrdptel/fusionspace-eridanus/issues/1522
[guide]: ../writing.md#the-search-index

**Context.** mdBook writes one file, `searchindex.js`, that a page loads when a reader first opens the
search. It holds every section's text and a tree with a node for each letter of each word, so it grows
with the guide. The build holds it to 10,000,000 bytes, the size past which mdBook warns that an index is
very large ([ADR-354][adr-354]). [#1522][i1522] asked for a measured way to make it lighter before it got there.

**Measured** on the site as built on December 24, 2026: 529 sections, 87 pages and 794,609 words. The gzip size
is what a reader downloads, at the level the build measures. *Days left* is the room under the limit, at the rate that
form of the file grew with the guide's own text, over 43 days to December 23 and over the last 13:

| The file | Bytes | Compressed with gzip | Days left, by the 43 and the 13 days | What a search loses |
|---|--:|--:|--:|---|
| As it was | 9,310,989 | 2,081,543 | 13, 9 | |
| The records page left out | 8,822,196 | 1,932,494 | 25, 16 | the first five results change for 5 of 25 searches |
| That and five more long or generated pages left out | 7,627,021 | 1,658,581 | 63, 39 | the first five change for 10 of 25 |
| Long figures and commit ids left out of the word list | 9,187,930 | 2,054,484 | 16, 11 | the first five change for 2 of 25 |
| Split in four, by part of the guide | 3,516,308 the largest | 702,916 the largest | 248, 126 for the guides | 19 of 25 searches have their first five in more than one part |
| **Packed, this decision** | **2,473,640** | **1,423,371** | **549, 375** | nothing |

The 25 searches are 14 a rocketeer might type and 11 a contributor might.

**Decision.**

1. **The build packs the index.** Each word of the guide is written once, and each section's text as its
   words' places in that list. Each word the search looks up is written once, with the sections that use it.
   `xtask/src/site/packed.rs` writes the file and `search-unpack.js`, at its head, reads it back. mdBook's own
   search script gets the object it always got, so nothing in it changes.
2. **This isn't one of the issue's four candidates.** The issue asked for a record that "measures at least two of
   these on the built site and picks one". Three are measured above, and none is picked: two leave something out
   of search and one splits it. The fourth, shorter pages, goes on by itself. Packing loses nothing and leaves the
   most room of any in the table, so the issue's purpose is met and its wording isn't. A smaller form was
   measured too: 2,016,530 bytes, or 1,180,671 compressed. It leaves out the search's words and works them out
   again on the page. A prototype took 469 ms to open in Node.js, against 171 ms for one with its words, so it
   isn't used.
3. **The build proves it in a browser** (`xtask/src/site/searched.rs`). Chrome unpacks the file that ships, and
   every section, word, weight and address must match the index that was packed. The comparison is tried on four
   changed copies, and must see each. Then a page's own search box must list sections for a word.
4. **The limit stays at 10,000,000 bytes of the file.** The build's summary line now also says how many days
   the room lasts at 20,062 bytes a day, the faster of the two rates (the 43 days gave 13,689), and in how
   many days a reader's download will be as heavy as it was before.

**What it costs a reader.** Timed in Chrome, on an Apple laptop slowed 13.7 times, as the site's speed check
slows a machine to stand in for a phone, each the middle of three runs:

| The file | Script, on that phone | Memory held | Download on slow 4G, at 188,743 bytes a second |
|---|--:|--:|--:|
| As it was | 0.87 s | 24 MB | 11 s |
| Packed | 0.85 s | 19 MB | 8 s |
| Packed, with today's sections copied four times | 2.5 s | 58 MB | 23 s |

The copies add no new words, so a guide really four times as long would cost more than that row. How much more
wasn't measured. The first draft of the script held 66 MB: Chrome gave each word's list of sections an array as long as its highest
section number. The script now makes those lists sparse.

**How far to trust it.**

- **The limit means less than it did.** It was mdBook's own bar for an index of one form, and a packed file
  that heavy holds about four times the words. At the limit a reader would download about 5.8 MB, or 31 s on
  that slow 4G, if the file went on compressing as it did on December 30, 2026.
- **The room was measured again on December 30, 2026,** the day this went in: 2,570,778 bytes, with room for 370
  days at the faster rate, and a download as heavy as before in 62 days. So from about January 5, 2027 the build's
  line shows under a year.
- **A reader's download stays lighter than it was for 69 to 90 days,** at 9,534 and 7,291 bytes a day compressed.
  A limit there, at the 2.08 MB that ADR-354 reckoned a reader might pay, would guard the reader better, and
  would stop the guide again within three months. So the build prints the day and doesn't fail on it.
  The next step by then is the search split by part: packed, its largest file was 515,936 bytes compressed.
- **The rates are the guide's last six weeks,** its text at three dates indexed the same way. The latest
  copy came out 3% heavier than the real file.
- **The form is the site's own.** Any other program that read `searchindex.js` can't now. Nothing in the
  repository did. `mdbook serve` still writes mdBook's.
- **Not measured on a real phone,** or in Safari or Firefox. The script uses no feature newer than what mdBook's
  own script needs, but its memory was only read in Chrome.
