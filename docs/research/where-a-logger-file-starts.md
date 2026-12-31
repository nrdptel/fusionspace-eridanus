# Where a logger's file starts

How much of the pad does each family of altimeter keep in the file it writes, and what do its heights count from? The
synthetic loggers are cut by the answer ([the loggers](../physics/synthetic-flights.md#the-loggers), ADR-483), and
the reader places an RRC3's pad by it ([before the first sample](../physics/log-readings.md#before-the-first-sample)).

Measured on 2026-12-23 over the project's sample files. They are other people's flights, so only counts and spans are
given. The public files' starts are in [public logs](public-logs-evidence-gaps.md) §5. **Inference** marks this
note's reasoning.

**In short.**

- PerfectFlite, Eggtimer and AltOS files start within a second of liftoff, on either side of it, but for one Eggtimer's 1.22 s after. A Blue Raven's low-rate set
  keeps 1.7 to 1.9 s.
- An RRC3's file starts in the climb, a second before its arming altitude, and its heights count from that first row.
- How far to trust it: a file doesn't say when its rocket left the pad, so each start is an estimate from the climb.

## 1. The pad each file keeps

Liftoff is taken where a least-squares line through the square root of the heights from 5 to 60 m meets the pad. That is
exact for a steady acceleration from rest, which a real motor's isn't (**Inference**). Files with a top under 100 m, or a line
giving under 15 or over 600 m/s², are left out. The table gives seconds of pad kept before that liftoff, negative for a
file that starts after it:

| Family | Files | 10% | 25% | 50% | 75% | 90% |
|---|--:|--:|--:|--:|--:|--:|
| PerfectFlite | 157 | −0.22 | −0.10 | 0.11 | 0.35 | 0.51 |
| Eggtimer | 39 | −0.75 | −0.51 | −0.27 | −0.11 | 0.41 |
| AltOS, 100 Hz up | 33 | −0.38 | −0.24 | 0.11 | 0.24 | 0.31 |
| Blue Raven, 50 Hz set | 38 | 1.67 | 1.74 | 1.80 | 1.86 | 1.90 |

One check: a Blue Raven's files state on their own clock that they start about 1.9 s before the liftoff they detect,
0.1 s more than the line's middle file.

## 2. An RRC3's heights count from its first row

- **What the maker says.** Once the rocket passes the arming altitude, 300 ft (91 m) as shipped, the altimeter writes the last second,
  20 samples, then the rest of the flight (*RRC3+/RRC3 User Manual*, rev. 1.71, pp. 3, 11 and 23).
- **What the files show.** In all 51 files the first row reads 0. One opens in a surge of pressure and is left out of what follows. In the
  other 50 the export's heights are the climb in pressure from that row's, to within 0.25 m over 40 rows. In 48 the rocket is already climbing, at 25 to 119 m/s over the
  first ten rows.
- **How far below it the ground is.** The 34 files that end at rest end 4.2, 15.0 and 22.4 m below the first row (10%, 50% and
  90% of files). PerfectFlite's 149 end 3.8 m below, 1.8 m below and 0.9 m above theirs.
- **The pad from the arming altitude.** Taking the 20th row for the one that passed 300 ft puts the pad 3.9, 13.9 and
  25.8 m below the first row, and within 5 m of the landing on 28 of the 34.

## 3. Rates

- The barometer runs at 50 Hz in all 42 Blue Raven files.
- All 42 Eggtimer files climb at 20 Hz, and 38 of them descend at 2 Hz.
- The first row is exactly 0 in 47 of the 157 PerfectFlite files.

## Open questions

- What does a raw RRC3 download (`.rff`) count its heights from? The six in hand weren't measured here.
- How often is an RRC3 set to arm from another altitude? A file doesn't say.

## Sources

- The project's sample files, by family and count as above; none is public.
- MissileWorks, *RRC3+/RRC3 User Manual*, rev. 1.71.
