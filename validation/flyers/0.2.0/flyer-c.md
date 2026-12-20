# Record: persona C (IREC team data lead), FusionSpace HPR 0.2.0 usability pass

Setup: Apple-silicon Mac, system python3 3.15.2. Everything inside /tmp/flyers/C. I read the site's HTML by converting
it to text with a small script of my own (scripts/ and h2t.py, not the program's code). I never opened the package's
source or any repository source or .git. Data files came from curl of single files from raw.githubusercontent.com
(level-1-flown.csv, level-1.mapping.json, level-1.ork, own-logger/flight.csv), laid out under
/tmp/flyers/C/repo/validation/fixtures/... so the guide's relative paths work. I did NOT download the guide's finished
mapping for the unknown logger (own-logger/flight.mapping.json); I compared my result with the guide's printed output.
Clock note: `date` ran 07:01:44 at the first command; the whole pass took about 2 minutes by that clock (the tools are
fast; reading the pages is the bulk of the real effort and shows as little clock time).

## C1: install the wheel in a new virtual environment
- Start 07:01:59; pip finished 07:02:02, then two import checks. I did not clock the end separately: it lies between
  07:02:03 and 07:02:39 (the next reading). Under 1 minute. Tries: 1 of 3. **SUCCESS**
- Answer: `from fusionspace import hpr; print(hpr.__version__)` printed `0.2.0`. pip also said
  `Successfully installed fusionspace-hpr-0.2.0 numpy-2.5.5`.
- Steps:
  1. Read FOLDER/rules.txt and site/the-analyzer.html (the entry page), then site/python.html (its "Install it"
     section, and the table of every call) and site/getting-started.html ("Install a release") to learn the package
     name, the import, and that the wheel serves CPython 3.10+.
  2. `python3 -m venv /tmp/flyers/C/venv` then
     `venv/bin/pip install ./fusionspace_hpr-0.2.0-cp310-abi3-macosx_11_0_arm64.whl` (the guide's `pip install
     fusionspace-hpr==0.2.0` would fetch from PyPI, which the rules forbid, so I gave pip the local wheel). pip pulled
     numpy from PyPI.
  3. `venv/bin/python -c "from fusionspace import hpr; print(hpr.__version__)"` -> `0.2.0`. The module exposes
     DragTable, Environment, Flight, FlightLog, HprError, MonteCarlo, Motor, Rocket, materials.
- Problems:
  - python.html (and the whole guide) never says how to see the installed version from Python. I guessed
    `hpr.__version__`, which exists. Cosmetic/slowed (a few seconds). I searched all pages for `__version__` and
    `importlib.metadata`: no hit.
  - python.html "Install it" and getting-started.html "Install a release" describe installing from PyPI or building
    from the repository. Neither says how to install a downloaded .whl file (`pip install ./file.whl`). I knew it, a
    less experienced user may not. Cosmetic.
  - Python here is 3.15.2; the page says tested on 3.10 and 3.13. The abi3 wheel installed and ran fine; no problem,
    only noting that 3.15 works.

## C2: read the guide rocket's log from Python
- Start 07:02:44, end 07:02:48. Tries: 2 of 5 (one dumping the whole dict to find the key names, one formatted).
  **SUCCESS**
- Answer (from `log.readings()["apogee"]`):
  - `height_m` 1015.5936 m above the pad, `bound_m` 77.114 m
  - 90% interval `height_interval_m`: low 966.7804 m, high 1063.8670 m (printed rounded to 0.1 m: 966.8 to 1063.9 m)
  - time `time_s` 21.65 s, `time_bound_s` 0.921 s, `time_interval_s` 21.4446 to 21.9622 s; 11.55 s after liftoff
  - source barometer, provenance measured, method highest_filtered, `is_floor` False
  - `FlightLog(generic_table, 1 channels, 2596 samples on the primary track)`
  - The guide's tour prints, for the same log from the command line: "apogee 1015.6 m (3332 ft) above the pad, within
    77.2 m (253 ft), 90% interval 966.7 to 1063.9 m". Same numbers; see the rounding problem below.
- Steps:
  1. Read site/analyzer-tour.html: found the guide rocket's log (validation/fixtures/logs/compare/level-1-flown.csv,
     mapping level-1.mapping.json), and the CLI output to compare against.
  2. Read site/your-own-logger.html "From Python": gives `hpr.FlightLog.read(path, mapping=...)` and
     `log.readings()`, with the apogee keys `height_m`, `bound_m`, `source`, `provenance`, `method`.
  3. Downloaded the log, its mapping and the .ork with curl.
  4. scripts/c2.py: `FlightLog.read(".../level-1-flown.csv", mapping=".../level-1.mapping.json")`, `log.readings()`,
     printed the keys and the apogee dict; scripts/c2b.py formatted it.
- Problems:
  - Key names of the 90% interval (`height_interval_m`, `time_interval_s`) are not on the Python how-to page
    (your-own-logger.html#from-python, nor python.html's table, which only says "some with a 90% interval"). They are
    listed in physics/log-readings.html "The 90% intervals" (found later by search). I found them by printing the
    dict. Slowed (a minute).
  - Python's readings() gives unrounded floats (bound_m 77.114, interval 966.7804). The command line prints the same
    numbers rounded OUTWARD (77.2 m, 966.7 to 1063.9 m); a plain `:.1f` in Python gives 77.1 and 966.8, i.e. a bound
    one step narrower than the guide's own tour prints. The fit section states that "the example rounds each end ...
    to the nearest thousandth, where the command rounds it outward", but the readings() pages say nothing about it. A
    data lead quoting an interval from Python would quote a slightly tighter interval than the tool's. Confused
    (cosmetic size, but it is on the flattering side, narrower).
  - analyzer-tour.html says "an interval need not hold its reading: liftoff is read late". The flight time's interval
    (244.56 to 245.80 s around a reading of 243.90 s) also lies outside its reading and the explanation only names
    liftoff. Cosmetic/confused.

## C3: fit the simulation to that log from Python
- Start 07:03:01, end 07:03:06. Tries: 2 of 5 (the guide's example as written; a rerun printing the full rows).
  **SUCCESS**
- Answer (`log.fit(rocket, site, rail_length_m=1.5)`, rocket = level-1.ork with recovery=True, site =
  Environment(0,0,0, wind_speed_m_s=6.0), as the guide's example):

  | parameter | value | 90% interval (`interval_90`) |
  |---|---|---|
  | drag_scale | 1.036 (1.03601) | 0.981 to 1.085 (0.98110 to 1.08535) |
  | impulse_scale | 0.955 (0.95466) | 0.922 to 0.990 (0.92199 to 0.98954) |
  | burn_time_scale | 1.035 (1.03476) | none: `no_interval` = not_asked |
  | wind_east_m_s | 0.014 | none: `no_interval` = height_alone |
  | wind_north_m_s | -6.375 | none: `no_interval` = height_alone |
  | mass_scale | 1.003 (1.00344) | 0.985 to 1.021 (0.98548 to 1.02118) |

  Also: drag caveat 79 of 1000 truths lay below the drag's interval (a 90% interval leaves 50), so the drag's lower
  end can read too high; 17 known issues met; converged True; residual 0.82 m RMS (0.23% of the heights' spread);
  52 simulations flown; fitted apogee 1014.4 m against 1058.3 m as stated, top Mach 0.80; height_read_as barometer.
  These match the guide's printed output digit for digit.
- Steps:
  1. Read site/fitting-a-flight.html (Run it, Read the result, From Python).
  2. scripts/c3.py = the page's "From Python" example with absolute paths; printed rows, caveat count, issue count,
     the result's key names, and `fitted["text"]`.
  3. scripts/c3b.py printed each parameter row in full (value, standard_error, stated, interval_90, caveat,
     tested_range, outside_tested_range). No value is outside its tested range.
- Problems:
  - fitting-a-flight.html "Run it": the printed command is
    `hpr fit validation/fixtures/ork/guides/level-1.ork validation/fixtures/logs/compare/level-1-flown.csv --mapping ...`
    i.e. design first, log second. That fails when run:
    `error: validation/fixtures/ork/guides/level-1.ork: table read by its header line 2: the clock's cell
    "<openrocket version=\"1.10\" creator=\"hpr-sim guide rocket (hand-authored" isn't a number` and the help line
    blames the mapping file. With the log first (`hpr fit <log> <design> ...`, as the page's prose "Give the log, then
    the design" and its later example `hpr fit flight.pf2 rocket.ork` say) the output matches the page's printed
    output exactly (74 lines, 0 differences). So the page's headline command has its two arguments swapped. I used
    Python for the task, so it did not block me; for a CLI reader it blocks the page's main example (slowed/confused;
    I found it only because I cross-checked). Also the error does not hint at swapped arguments.
  - fitted["text"] (Python) lacks the CLI's "How far to trust it" paragraph and the notes (units taken on trust,
    nothing opened on the climb), and its "Read from the log" lines differ from the CLI's wording ("drift none: a log
    of height alone" vs the CLI's "none: the log holds no latitude and longitude"). The page does say text is "as lines
    to print", so it is not wrong, but a data lead who prints `text` into a report loses the standing caveat. Cosmetic.
  - The `interval_90` ends printed with :.3f give 1.085 for the drag's high end where the CLI/guide's table prints
    1.086; the page explains this (nearest thousandth versus outward). OK.

## C4: read the guide's unknown logger by writing its mapping file myself
- Start 07:03:10, end 07:03:26. Tries: 2 reads of 5 (CLI, then Python) after one slip of my own described below.
  **SUCCESS**
- Answer: apogee **409.5 m (1344 ft) above the pad**, within 33.1 m (109 ft), 90% interval 388.5 to 430.3 m (1274 to
  1412 ft) as the command prints it; at 10.50 s, within 0.99 s, 90% interval 10.28 to 10.84 s, 9.30 s after liftoff.
  From Python (unrounded): `height_m` 409.4988, `bound_m` 33.069, interval 388.6 to 430.2 when printed with :.1f.
  This is the guide's own number: your-own-logger.html prints "apogee 409.5 m (1344 ft) above the pad, within 33.1 m
  (109 ft), 90% interval 388.5 to 430.3 m (1274 to 1412 ft)" for its mapping. I diffed my command's whole output
  against the guide's printed block (47 non-blank lines): 0 differences. A mapping dict edited in Python
  (`FlightLog.header_mapping(...)`, then Alt's quantity and unit and `"primary": 1`) gave the identical apogee
  (409.4988), so did my hand-written file.
- My mapping file (/tmp/flyers/C/work/flight.mapping.json): header_line 2, separator ",", decimal_comma false, clock 0,
  primary 1, columns: "Time (ms)" quantity null unit "ms"; "Alt" quantity "altitude_above_ground" unit "ft";
  "Pressure (Pa)" quantity "pressure" unit "pa"; "Accel X (g)" quantity "acceleration" unit "g".
- Steps:
  1. Read site/your-own-logger.html (the table, "What the header states", "The mapping, edited", "From Python").
  2. Unpacked the command-line archive into its own folder (cli/) to use `hpr`. `hpr --version` printed
     `FusionSpace HPR 0.2.0 · FS-ACHERNAR · SW · TOOL 001`.
  3. Looked at the log's first lines: a comment line, a header on line 2 (`Time (ms),Alt,Pressure (Pa),Accel X (g)`),
     then rows. Then `hpr analyze validation/fixtures/logs/own-logger/flight.csv --print-mapping` and saved it. My
     slip: I first piped it through `2>&1 | tee`, which put the stderr note/help lines in the file; I noticed at once
     and re-ran with `>` only as the guide says (the note and help go to stderr, so `>` gives clean JSON: good).
  4. Edited the file by hand as the guide says: Alt's quantity -> altitude_above_ground, unit -> ft, and added
     "primary": 1.
  5. `hpr analyze .../flight.csv --mapping /tmp/flyers/C/work/flight.mapping.json` -> the output above.
  6. scripts/c4.py: the same from Python, with my file as `mapping=` and with the dict edit.
  7. Extra probes of the guide's claims, all as the guide says: a unit written `3` is refused with
     "`columns[1].unit`: invalid type: integer `3`, expected a string at line 16 column 15" (the very text the page
     prints); a misspelled `primry` is refused naming the field and the allowed ones (CLI and Python HprError); Alt
     left with quantity null while primary is set is refused ("must be altitude_above_ground").
- Problems:
  - A mapping that leaves out "primary" does not fail: the command reads the log from the pressure channel by the 1976
    standard atmosphere and prints readings (apogee 409.5 m, within 33.3 m, at 10.60 s instead of 10.50 s; heading
    "no primary track: each channel on its own clock" then readings anyway). The guide only shows the no-primary case
    for a GPS-only table, where everything is withheld, so a reader who forgets "primary" gets plausible, slightly
    different numbers; the one line "readings from the pressure, by the 1976 standard atmosphere" is the only hint.
    Confused (not blocking).
  - With Alt's unit given as m instead of ft, the apogee is withheld with a long reason (the climb is faster than a
    coast allows). Good behaviour, only noting it works.
  - The refusal help text and the python docstring point to `schema/cli/analyze-mapping.schema.json`, a path that
    exists only in the repository; the release archive and the wheel have no schema folder. The guide links the file on
    GitHub, but the program's own message gives a path the reader does not have. Cosmetic.
  - your-own-logger.html, "The mapping, edited": the sentence "The file the folder holds:" before the finished mapping
    doesn't say which folder or file it means (the repository's own-logger/flight.mapping.json). I read it as the
    finished file and compared my result with the page's printed output instead. Cosmetic.

## Anything else that looked wrong
- the-analyzer.html "Install it" still says the release out now has only the first part, "reads a PerfectFlite log ...
  and has no compare or fit" and "The release's Python package has no FlightLog", and analyzer-tour.html line says the
  same; python.html and getting-started.html say 0.2.0 is "being prepared" and the footer says "In preparation" next
  to "Issued 2026-12-20". The rules said to expect this, but it contradicts the files in the folder: the wheel has
  FlightLog and log.fit, the archive has hpr compare and hpr fit.
- On the first page, the install says to build from the repository to get compare/fit/FlightLog; nothing says the
  release files alone are enough once 0.2.0 is out, apart from the table in getting-started.html "Release 0.2.0's
  files, by system".
- analyzer-tour.html text: liftoff "10.10 s, within 0.89 s, 90% interval 9.67 to 9.93 s" and flight time "243.90 s ...
  90% interval 244.56 to 245.80 s": a 90% interval that excludes its own reading looks like an error to a first-time
  reader even with the one-sentence explanation. Same on the own-logger page (liftoff 1.20 s, interval 0.69 to
  0.99 s).
- The IREC rules the persona works under reward the error between a declared predicted apogee and the actual one and
  require a COTS barometric altimeter. The analyzer pages warn at length (issues #701, #1052 and others) that no real
  flight has checked the intervals yet and say "for a record, go by the logger's own figures"; for a team that needs a
  logger's apogee to be the official figure, the guide never says how the analyzer's apogee relates to the altimeter's
  own stated apogee (log.stated holds it; I saw it mentioned in physics/log-readings.html). Not a defect of the tasks.
- Every command prints 15 to 20 lines of warnings after a short result; correct per the guide's design but heavy for a
  quick read. `fitted["issue_warnings"]` carries the fit's; readings() has an `issues` key (not inspected) so a script may be able to drop them.
- Python on this Mac is 3.15.2 (very new); numpy 2.5.5 had a wheel; no trouble.
