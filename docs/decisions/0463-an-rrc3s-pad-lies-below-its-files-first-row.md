# ADR-463: An RRC3's pad lies below its file's first row (2026-12-25)

- **Status:** accepted; settles [#2212][i2212]
- **Summary:** An RRC3 writes its file from one second before the rocket passes its arming altitude, and the CSV export counts heights from there. The readings took that first row for the pad, so the apogee read low by the climb before the file, on a slow, low flight past its stated bound. They now place the pad below the first row by the maker's own rule, with an error that takes in every arming altitude the altimeter can be set to. Liftoff and the flight time are withheld on every file placed this way, and every height on a file that breaks the rule.
- **Scoreboard:** `accuracy.from-boost.hpr` is accepted for release 0.3 at 3.22%, from 3.15%. The apogee predicted from an RRC3's log now stands on the pad placed. The reference apogees it is held to aren't edited here, and those taken from an RRC3's CSV still count from the first row.

[i2212]: https://github.com/nrdptel/fusionspace-eridanus/issues/2212
[i2220]: https://github.com/nrdptel/fusionspace-eridanus/issues/2220
[i2221]: https://github.com/nrdptel/fusionspace-eridanus/issues/2221
[i2222]: https://github.com/nrdptel/fusionspace-eridanus/issues/2222

**Context.** An apogee read low is the flattering side for a waiver's ceiling. The *RRC3+/RRC3 User
Manual* (rev. 1.71, p. 23) says that once the rocket passes the arming altitude, the altimeter
stores the second before, 20 samples, then the rest. The arming altitude is 300 ft (91 m) as it
ships, and can be set from 100 ft (30 m) to 300 ft (pp. 3, 10, 11). The project holds 51 RRC3 CSV
files read whole. In all 51 the first row's height is zero, and in 48 the rocket is already climbing there, at 25
to 119 m/s (82 to 390 ft/s) over the first ten rows.

**Decision.**

1. **The pad is 300 ft less the mean of the 19th and 20th rows' heights below the first row.** Each
   height is the median of its row and the two beside it. That the 20th row is the one that passed
   the arming altitude is an inference from the manual's 20 samples, checked below.
2. **The pad's error takes in every arming altitude.** It reaches from the first row, or a little above it for a quick rocket, down to 300 ft
   less the 18th row's height, and 3 m (9.8 ft) of noise more. The whole error widens the
   apogee's bound and its 90% interval, the one corrected for the day's air too, as the file doesn't say what the altimeter was set to.
3. **What came before the file is withheld by name.** Liftoff and the flight time are `short_pad` on
   every file placed this way, or `disturbed_pad` where the first rows dip. The analyzer gave 13 liftoffs and 8 flight times on these files
   before, and gives none now.
4. **A file that breaks the rule has its heights withheld,** as `disturbed_pad`: one past 300 ft,
   and 3 m of noise, by its 18th row, or one whose first 21 rows aren't at 20 samples a second. One
   sample file is 152.6 m (501 ft) past 300 ft there, and it opens in a surge of pressure. The next nearest
   is 10.7 m (35 ft) under 300 ft.
5. **Landing is read on the ground the file ends on.** The altimeter takes the rocket for landed once
   it falls no faster than 3 ft/s for 2 s (p. 10). Where the file's last 2 s are that still, and within the
   pad's error, the landing is read there. Otherwise it is withheld.
6. **A file that holds its pad is read as any other log.** One's 2nd row stands within 19.9 m (65 ft) of its zero, and its 20th within 2 m (6.6 ft) of that. The other
   passes four tests: its first three rows stand within 1 m (3.3 ft) of zero, its 20th is the first past 100 ft (30 m), the climb into that row
   is under 17 m (56 ft), and its 11th row has climbed at most a quarter as far as its 20th. It is taken for armed at 100 ft,
   with the rocket on the pad at its first row. The public Juno III log is that kind, and none of the 51 is either.
   The quarter is there because noise, or one high first row, can leave a slow climb's first rows near zero. At a
   steady acceleration, a rocket has made more than 27% of its climb to the 20th row by the 11th if it was already off the pad at the first.
7. **The ghost and the smoother stand on the same pad.** The smoother carries the pad's error in
   its heights' standard error.

**Measured.** On the 50 sample files placed, from the lowest to the highest:

| | lowest | 10% | middle | 90% | highest |
|---|---:|---:|---:|---:|---:|
| the pad below the first row | 0.0 m (0 ft) | 3.9 m (13 ft) | 13.9 m (46 ft) | 25.8 m (85 ft) | 48.6 m (159 ft) |
| its error | 11.6 m (38 ft) | 12.6 m (41 ft) | 16.0 m (52 ft) | 25.8 m (85 ft) | 68.7 m (225 ft) |

- On 34 of the 50 the last 3 s span under 3 m (10 ft). If each rocket landed level with its pad, the pad
  placed is within 5 m (16 ft) of that ground on 28 files, none is past its error, and the furthest is
  11.2 m (37 ft) off.
- Read with the 20th row as the one that passed, the median signed difference from that ground is 0.4 m
  (1 ft). With the 19th it is 6.1 m (20 ft), and with the 21st 7.0 m (23 ft) the other way. The same
  landings chose the row, so they are no separate test of it, and no file has a measured pad height.
- These figures were measured once, on the 51 files. No committed report holds them.
- A test flies the issue's three flights with the altimeter armed at 300, 200 and 100 ft. The
  apogee's bound holds the true height on all nine.

**Not chosen.**

- **The landing as the pad.** Some files don't end at rest, and a rocket may land above or
  below its pad.
- **A depth capped by the rocket's speed at the first row.** A rocket that already coasts there has
  slowed, so the cap would put the pad too high and the apogee too low.
- **A narrower error for an altimeter left at 300 ft.** Nothing at hand says how many are.

**Consequences.**

- An altimeter armed at 100 ft has its apogee and ghost read about 61 m (200 ft) too high, inside the stated bound, unless
  the file passes item 6's tests. At a steady acceleration, noise aside, a rocket that left the pad before the file's first
  row, or right at it, doesn't pass them. High is the safe side for a ceiling, not for a contest ([#2222][i2222]).
- With no liftoff, such a log can't be compared with a simulation or put on a timeline with another
  log. The analyzer gave 13 of the 51 a liftoff before, taken from the climb.
- The rule can take a log that holds its pad for one that starts in the climb. Of the 2,000 two-logger
  synthetic flights one RRC3 log does so: its first row isn't zero, and noise sets its first rows
  apart. Its liftoff is withheld, and `cargo xtask two-logs` counts it.
- The raw `.rff` download has no zero, so nothing places its pad, and it is withheld as before.
- A fit to such a log stands on the pad placed and doesn't carry its error ([#2221][i2221]).
- Where a flight's reference apogee is an RRC3 CSV's highest height, it is low by the climb before
  the file. The reference data isn't edited here ([#2220][i2220]).
- The prediction from the boost has a mean absolute apogee error of 3.22% on the private collection's
  12 calibration flights, up from 3.15%. An RRC3's prediction rises with its pad and its reference
  apogee doesn't. Keeping the old figure would mean keeping the first row as the pad.
