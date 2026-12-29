# PerfectFlite `.pf2` flight logs

See how HPR Sim reads the flight log a PerfectFlite altimeter saves, a `.pf2` file of barometric
heights and speeds, and what it refuses.

A `.pf2` file is the flight log a PerfectFlite altimeter's software saves: the Pnut's, the
StratoLogger's and the StratoLoggerCF's alike. It is plain text: a few lines about the altimeter
and the flight, then one row per sample, about 20 a second. Each row holds the time, altitude,
speed, temperature and battery voltage. A PerfectFlite has a barometer and no accelerometer, so every
height and speed in it comes from air pressure.

**To read a flight from one**, run [`hpr analyze`](../cli.md#hpr-analyze) on it, or see
[Flight-log readings](../physics/log-readings.md) for what is read and how.

This page is the reference for HPR Sim's reader. PerfectFlite publishes no specification of the
format, so everything here was learned from exported files. Debrief, the project owner's earlier
flight-log analyzer, learned it that way, and this reader follows Debrief's. Every `.pf2` among
the project's sample logs is read: 175 files. Of them, 101 are a StratoLoggerCF's, 39 a Pnut's
and 35 a StratoLogger (SL100)'s ([the survey](flight-logs.md#how-it-was-checked)).

> **How far to trust it.** The layout below is what those files and Debrief's reader agree on. A
> variant it doesn't cover is refused or noted, not guessed at.

Code: `hpr_flightdata::perfectflite`
([API reference](../api/hpr_flightdata/perfectflite/index.html)), written for
[M4.2d](../decisions-and-roadmap.md#m4-2d), the milestone that added `hpr analyze`.

## The layout

```text
PerfectFlite Pnut
Firmware: 1.0
Software: 1.1
Serial Number: 0
Apogee: 1281' AGL
Ground Elevation: 600' MSL
NumSamps: 984
Flight Number: 1
Comments: invented for hpr-sim's tests; no real flight's data

Data: (Time, Altitude, Velocity, Temperature (F), Voltage)
0.00, 0, 0, 70.00, 4.20
0.05, 0, 0, 70.00, 4.20
0.10, 0, 0, 70.00, 4.20
0.15, 0, 0
```

That is the head of the [invented log](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/logs/synthetic-pnut.pf2)
the tests and the [command-line guide](../cli.md#hpr-analyze) read.

| part | what HPR Sim reads |
|---|---|
| first line | the altimeter's name. It must contain `PerfectFlite`, or the file is refused |
| `Apogee:` | the apogee the altimeter worked out, in feet above the pad, marked `'`, `ft` or `feet`. A value that isn't a plain number of feet, such as `PWRLOSS` (the power failed in flight) or `1,009'`, is noted, not read |
| `Ground Elevation:` | the pad's height above sea level, in feet, marked the same way |
| `NumSamps:` | the sample count; if the rows differ, a note says so |
| `Serial Number:`, `Firmware:`, `Flight Number:` | kept as the file states them |
| `Data:` | the columns, in order |
| the rows | numbers separated by commas, one row per sample |

Other `Key: value` lines, such as `Software:` and `Comments:`, are skipped.

The columns and their units:

| column | unit in the file | HPR Sim's unit |
|---|---|---|
| `Time` | seconds from the altimeter's start | s |
| `Altitude` | feet above the altimeter's reading on the pad | m |
| `Velocity` | feet per second, up; the altimeter works it out from its own altitude | m/s |
| `Temperature (F)` | degrees Fahrenheit, inside the electronics bay | K |
| `Voltage` | volts, the battery | V |

A row may stop after the speed: the temperature and voltage are logged less often. A missing
cell is a gap, stored as `NaN`. A foot is 0.3048 m (1.000 ft) by definition. Lines may end in `\r\n`, `\n` or a
lone `\r`, and a leading byte-order mark is skipped. [`hpr analyze`](../cli.md#hpr-analyze)
reads bytes that aren't UTF-8, such as a Latin-1 degree sign in a comment, as replacement
characters, so the numbers still read.

## What is refused, and what is noted

A file is refused, with its line number, when:

- a row holds something that isn't a finite number, or more values than there are columns;
- a time doesn't come after the one before it;
- a row stops before its time or its altitude;
- the `Data:` line names no time or no altitude column, or names twice a column the reader knows;
- a stated height is marked with another unit, such as `m`: the reader knows only feet, and won't
  read meters as feet;
- a line after the rows began isn't a row.

These are noted and read around. [`hpr analyze`](../cli.md#hpr-analyze) prints each note as a
`note:` line, and its JSON output lists them in `log.notes`. A file with many unreadable lines
keeps the first 20 notes about them and counts the rest in one more:

- no `Data:` line: the columns are taken to be the five above, in that order, as Debrief takes them;
- a column the reader doesn't know: kept as written, among the record's channels, marked
  unrecognized ([the record](flight-logs.md#the-record));
- a line in the header that isn't `Key: value`: skipped;
- a sample count that differs from `NumSamps:`;
- a stated apogee or ground elevation that can't be read as feet, such as `PWRLOSS`, `1,009'`,
  or `1009 AGL` with no unit.

## Where this comes from

Debrief's `lib/parsers/perfectflite.ts` (MIT, the project owner's own) reads the same layout. It
was written from exported files and cites no document. HPR Sim's reader differs in these ways:

- Debrief assumes the column order; HPR Sim takes it from the `Data:` line when there is one.
- Debrief skips any line that isn't a row; HPR Sim refuses one after the rows have begun.
- Debrief reads a stated apogee only when it is marked `'`. HPR Sim also accepts `ft` and
  `feet`, and refuses a height marked with another unit.

The public Pnut log marks its apogee with `'`, as `1009' AGL`, and its rows agree with that
figure ([Flight-log readings](../physics/log-readings.md#checked-against)).
