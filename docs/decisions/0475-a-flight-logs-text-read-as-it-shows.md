# ADR-475: A flight log's text is read as it shows, noted or refused (2026-12-24)

- **Status:** accepted; goes on from [ADR-472][adr-472]; in a table read by its header, a thousands mark in a column that gives a reading now refuses the file, where [ADR-268][adr-268] made it a gap
- **Summary:** Some text logs could be read wrong: heights a thousand times too small, meters taken for feet, two flights mixed by their times. `hpr` now refuses a log where nothing in it says which was meant, and notes most of the others.

[adr-472]: 0472-warn-of-what-cant-be-right.md
[adr-473]: 0473-a-logs-start-read-without-its-first-samples.md
[adr-268]: 0268-tables-read-by-their-headers-before-the-rest.md
[tables]: ../format/flight-logs.md#tables-read-by-their-headers
[cut]: ../format/flight-logs.md#files-cut-off-or-joined
[mapping]: ../your-own-logger.md#the-mapping-edited

**Context.** The readers of flight logs were given the same damaged and hand-built files as the rest
([ADR-472][adr-472]). Two invented logs gave a wrong apogee, each lower than the true one, which flatters:

| The log | Read | Meant |
|---|---|---|
| heights grouped with a point, `1.234`, beside whole numbers under 1,000 | apogee 993 m (3,258 ft), by 0.2.0 | 1,234 m (4,049 ft) |
| a column mapping made for heights in feet, on a file in meters | apogee 305 m (1,000 ft) | 1,000 m (3,281 ft) |

Just before this change `hpr analyze` withheld the first one's apogee, as its heights jump too fast for a rocket. Its
reason spoke of the logger, not of the thousands mark, and the record still held the wrong heights.

**Decision.**

1. **A log is refused where nothing in it says which thing it means.** That covers a file of two flights,
   told by a second header or by an AltOS serial or flight number that changes; an AltOS or PerfectFlite
   file that names a column twice; and a file whose `1.250` nothing tells from 1,250. A comma between the
   cells, or a decimal point in another column, is taken as a reason to read the point as a decimal one,
   though it doesn't prove it of this column. A note then names the first such column. `1,250` in a file
   of decimal commas is read as 1.25 with no note ([the rules][tables]).
2. **A unit the file doesn't state is said to be assumed.** A PerfectFlite export's header names no
   unit, so its record notes that feet were taken. One that holds a height with a fraction is
   refused, as those exports write whole feet.
3. **A column mapping is held to the file's header.** It is refused where the header has its column
   at another place, or states another unit under another name. Any other difference is a note
   ([the mapping][mapping]).
4. **A last line that looks cut is kept, with a note.** It has no line end and is shorter than the
   row before it. Many whole files end with no line end, so that alone isn't noted ([files cut
   off][cut]).
5. **A second tracker's times start on its own day.** Two BeeLine tracks of one flight, both heard
   across midnight, now share their days. The second used to land a day late.

**Rejected.**

- **Reading a cell such as `1.250` as a gap.** A gap there ends a climb to 1,250 ft at its last reading
  under 1,000 ft, which reads low.
- **Refusing every log with no line end.** Many good ones have none.

**Consequences.** A log read before may now be refused, with the reason and what to do. A script that matched the
old text may break. No JSON field or reason is added. A last line cut to a number as long as the one above it
goes unseen. The same check found logs that start in mid-air read from no pad. [ADR-473][adr-473]'s rules
withhold those in the two sweeps this change adds as tests. What they don't catch is
[on the page](../physics/log-readings.md).
