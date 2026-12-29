# ADR-475: A flight log's text is read as it shows, noted or refused (2026-12-24)

- **Status:** accepted; goes on from [ADR-472][adr-472]; in a table read by its header, a thousands mark in a column that gives a reading now refuses the file, where [ADR-268][adr-268] made it a gap
- **Summary:** Some text logs could be read wrong: heights a thousand times too small, meters taken for feet, two flights mixed by their times. `hpr` now refuses some such logs, notes others, and its page on flight logs says which it doesn't see.

[adr-472]: 0472-warn-of-what-cant-be-right.md
[adr-473]: 0473-a-logs-start-read-without-its-first-samples.md
[adr-268]: 0268-tables-read-by-their-headers-before-the-rest.md
[tables]: ../format/flight-logs.md#tables-read-by-their-headers
[cut]: ../format/flight-logs.md#files-cut-off-or-joined
[mapping]: ../your-own-logger.md#the-mapping-edited
[kml]: ../format/flight-logs.md#gps-logs

**Context.** The readers of flight logs were given the same damaged and hand-built files as the rest
([ADR-472][adr-472]). Some invented logs gave a wrong apogee, lower than the true one, which flatters:

| The log | Read | Meant |
|---|---|---|
| heights grouped with a point, `1.234`, beside whole numbers under 1,000 | apogee 993 m (3,258 ft), by 0.2.0 | 1,234 m (4,049 ft) |
| a column mapping made for heights in feet, on a file in meters | apogee 305 m (1,000 ft) | 1,000 m (3,281 ft) |
| heights in meters under a PerfectFlite's column names | apogee 305 m (1,000 ft) | 1,000 m (3,281 ft) |

Just before this change `hpr analyze` withheld the first one's apogee, as the log holds none of the climb to it. Its
reason spoke of the logger, not of the thousands mark, and the record still held the wrong heights.

**Decision.**

1. **A log is refused where the reader sees that nothing in it says which thing it means.** That covers a
   table of two flights, told by a second header or by an AltOS serial or flight number that changes; an
   AltOS or PerfectFlite file that names twice a column its reader knows, other than AltOS's two `altitude`
   columns; and a table whose `1.250`, beside whole numbers,
   nothing tells from 1,250. A whole number as long with no mark, `1500`, tells it. A `9950` tells nothing
   of a `10.250`, as some locales mark thousands from five digits up only. A comma between the
   cells, or a decimal point in another column, is taken as a reason to read the point as a decimal one,
   though it doesn't prove it of this column. A note then names the first such column. A
   column whose every number has the mark, as heights above sea level that are all `1.191` and up, gets no
   note there. `1,250` in a file of decimal commas is read as 1.25 with no note ([the rules][tables]).
2. **A unit the file doesn't state is said to be assumed.** A PerfectFlite export's header names no
   unit, so its record notes that feet were taken. One that holds a height with a fraction is
   refused, as those exports write whole feet.
3. **A column mapping is held to the file's header,** where that names as many columns. It is refused where
   the header has its column at another place, or states another unit under another name. Any other difference is a note
   ([the mapping][mapping]).
4. **A last line that looks cut is kept, with a note.** It has no line end and is shorter than the
   row before it. Some readers don't look, RRC3's and MARSA's among them. Many whole files end with no line end, so that alone isn't noted ([files cut
   off][cut]).
5. **A second tracker's times start on its own day.** Two BeeLine tracks of one flight, both heard
   across midnight, now share their days, within [the limits for KML times][kml]. The second
   used to land a day late. Times of day alone can't tell a second tracker from a later day's flight
   at the same hours, so a note counts the tracks read a day earlier.

**Rejected.**

- **Reading a cell such as `1.250` as a gap.** A gap there ends a climb to 1,250 ft at its last reading
  under 1,000 ft, which reads low.
- **Refusing every log with no line end.** Many good ones have none.

**Consequences.** A log read before may now be refused, with the reason and what to do. A script that matched the
old text may break. No JSON field or reason is added. A last line cut to a number as long as the one above it
goes unseen. The same check found logs that start in mid-air read from no pad. In the two
sweeps this change adds as tests, those now hold their bound or are withheld, by the rules of [ADR-473][adr-473]
and of the records before it. What they don't catch is [on the page](../physics/log-readings.md).
