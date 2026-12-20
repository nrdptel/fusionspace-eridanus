# Record: persona B (NASA Student Launch flight lead), FusionSpace HPR 0.2.0, Apple-silicon Mac

Folder: /tmp/flyers/B. Clock times are from `date +%H:%M:%S`. The clock moved very little while I read the
pages (the whole pass shows as under 2 minutes), so every task was far inside its budget.
Files I made: bin/hpr (the installed copy), install/ (the unpacked archive), data/ (the guide's example
log, design and mapping, downloaded with curl), txt/ (the guide pages as text), out-*.out / out-*.err (command
outputs), warnings-compare.txt.

## B1: Install the command line from the archive
- Start 07:01:40, end 07:01:59. About 0.3 min by the clock. Tries: 1 of 3. **SUCCESS**
- Answer, copied from the output of `hpr --version`:
  `FusionSpace HPR 0.2.0 · FS-ACHERNAR · SW · TOOL 001`
  (it prints the name, then 0.2.0, then a tag; the guide says it "prints FusionSpace HPR and the version")
- Steps:
  1. Read site/the-analyzer.html ("Install it"). It says the release out now has no compare or fit and to build
     from the repository. The rules say my files are 0.2.0, so I ignored that and followed its other line:
     "download the archive for your system from the releases page; Install a release lists the systems".
  2. Read site/getting-started.html, "Install a release". The table gives the Apple-silicon archive,
     fusionspace-hpr-0.2.0-aarch64-apple-darwin.tar.gz, which is the file in my folder. The "By hand" line
     says: "Download the archive for your system ... unpack it, and put hpr on your path."
  3. `tar -tzf` to see what is inside (5 items, below), then `tar -xzf` into a new empty folder install/.
  4. `cp install/.../hpr bin/hpr` and `export PATH=/tmp/flyers/B/bin:$PATH` (a bin folder inside FOLDER stood in
     for a real PATH folder), then `hpr --version`. It printed the line above, exit 0.
  5. `xattr -l` on the archive showed only `com.apple.provenance`, no `com.apple.quarantine`, so the guide's
     Gatekeeper step (`xattr -d com.apple.quarantine hpr`) never came up and I couldn't test it.
- Problems:
  - getting-started.html, "Install a release", "By hand" line (slowed, for a non-programmer): "put hpr on your
    path" with no command or folder for a Mac. I expected a line like `mkdir -p ~/bin && cp hpr ~/bin` plus how
    to add it to zsh's PATH, or `sudo cp hpr /usr/local/bin`. A flyer who isn't a programmer would stall here.
    I got round it with a bin folder and an export that lasts one shell.
  - The same page, just above "Three cautions" (cosmetic): says "Each archive and wheel holds the project's two licenses".
    The archive holds only LICENSE-APACHE (plus README.md, THIRD-PARTY-LICENSES.txt, THIRD-PARTY-NOTICES.md and
    hpr). There is no LICENSE-MIT, and the archive's README.md line 387 links `LICENSE-MIT`, a dead link in the
    unpacked folder. The wheel does hold LICENSE-MIT (`unzip -l` shows it), so the archive and the page disagree.
  - the-analyzer.html "Install it" and getting-started.html "Install a release" (confused; expected for this
    pass, so I list it but don't count it against the release): they say 0.2.0 is "being prepared", that "each
    line that names 0.2.0 fails", and that the release out holds "no compare or fit". The footer of every page
    says "Version 0.2.0 ... In preparation". A flyer holding the 0.2.0 archive is told it can't exist. These pages
    must change at release.
  - Not a problem: `hpr --version` prints more than `0.2.0` on one line, but it contains it and the guide says so.

## B2: Set the guide rocket's log beside its simulation with `hpr compare`
- Start 07:02:02, end 07:02:11. About 0.15 min by the clock. Tries: 1 of 5. **SUCCESS**
- Answer, copied from the output (the apogee block of "Readings, the simulation read as the log is"):
  ```
  apogee, above the pad
    logged     1015.6 m (3332 ft) (measured), within 77.2 m (253 ft), 90% interval 966.7 to 1063.9 m (3171 to 3491 ft)
    simulated  1064.4 m (3492 ft)
    logged less simulated  -48.9 m (-160 ft)
  ```
  The apogee's miss is **-48.9 m (-160 ft)**, logged less simulated. It is negative, so **the simulation read
  higher** (1064.4 m against the log's 1015.6 m; the simulation over-predicted). No percentage is printed;
  by my arithmetic it is about -4.6% of the simulated apogee. Its time: logged 11.55 s, simulated 11.50 s,
  difference +0.05 s. The simulated apogee (1064.4 m) lies just outside the log's own 90% interval
  (966.7 to 1063.9 m), above its top end by 0.5 m.
- Steps:
  1. From the-analyzer.html, "Next", to analyzer-tour.html, then to comparing-a-flight.html ("Run it"), which
     has the guide rocket's command. I used the page the task named, comparing-a-flight.
  2. The command's paths (validation/fixtures/logs/compare/level-1-flown.csv, validation/fixtures/ork/guides/level-1.ork,
     validation/fixtures/logs/compare/level-1.mapping.json) are inside the repository. Rule 5 lets me fetch
     example files, so I curled the three files from raw.githubusercontent.com/nrdptel/fusionspace-eridanus/main/
     into data/ with the same relative paths. The guesses at the URLs worked first time.
  3. From data/: `hpr compare validation/fixtures/logs/compare/level-1-flown.csv validation/fixtures/ork/guides/level-1.ork --mapping validation/fixtures/logs/compare/level-1.mapping.json`
     (stdout to out-compare.out, stderr to out-compare.err). Exit 0.
  4. `diff` of my stdout against the page's printed example: identical. The stderr (35 warnings, 3 notes) is also
     identical to the page's.
  5. Read the page's "What a residual is" for the sign: "A positive height residual means the log read higher
     than the simulation did", so the negative apogee miss means the log read lower.
- Problems:
  - comparing-a-flight.html "Run it" (slowed): the example uses repository paths, and no page I read tells a flyer who
    has only the archive where to get level-1-flown.csv, level-1.ork and level-1.mapping.json. The page links make.py
    ("how it is made") but not the three files themselves. A non-programmer would have to know to clone the
    repository. I worked it out only because the paths look like a repository's and rule 5 let me curl.
  - The output (cosmetic): -48.9 m is printed but 1015.6 - 1064.4 = -48.8 from the two printed numbers (unrounded
    values differ). A flyer checking the subtraction by hand sees a 0.1 m mismatch. The ft figures do agree.
  - The output (cosmetic/wish): the sign convention is "logged less simulated", the reverse of the "predicted
    minus actual" a NASA report states. It is clearly labelled, and the page explains it, but there is no percent
    miss, which a Student Launch report usually quotes.
  - The output (confused, small): the apogee's own line says the simulated 1064.4 m is above the log's 90% interval,
    yet the "How far to trust it" paragraph and warning #1262 say a simulated reading inside the interval agrees
    less closely than it looks. The reading was a near miss either way, and the page doesn't say what to make of
    a simulated value just outside the interval.

## B3: Fit the simulation to the log with `hpr fit`, with the wind the guide gives
- Start 07:02:20, end 07:02:37. About 0.3 min by the clock. Tries: 2 of 5 (the first failed, on the guide's
  own example). **SUCCESS**
- Answer, copied from the output ("Fitted by least squares"):
  ```
                           fitted      90% interval      told before the log
                           factor      factor            factor
    drag scale             1.036       0.981 to 1.086 *  1.000 ± 0.109
    impulse scale          0.955       0.921 to 0.990    1.000 ± 0.033
    ...
    * This interval fails its test: the caveat below.
  ```
  **Fitted drag scale 1.036, 90% interval 0.981 to 1.086, marked with `*`.** The wind the guide gives is
  `--wind 6` (6 m/s from 0°, north).
  The caveat, as printed:
  ```
  Caveat. The drag scale's 90% interval fails its test. On 1,000 synthetic flights flown with a
  model unlike the fit's own, 79 truths lay below the interval, where a 90% interval leaves 50. So
  its lower end can read too high: take the fitted drag scale as reading high, and a flight
  predicted with it as reading low. Recorded, not fixed:
  https://github.com/nrdptel/fusionspace-eridanus/issues/1108
  ```
  In my words: the interval's lower end can sit too high, so the fitted drag can read high, and a flight
  predicted with it reads low (the side that flatters a field's ceiling). Issue #1108.
  Also printed: the fitted flight misses the log's heights by 0.8 m RMS; apogee as fitted 1014.4 m, top Mach 0.80;
  as stated 1058.3 m; 52 simulations flown. The impulse scale is 0.955 (0.921 to 0.990), so the fit blames part
  of the log's low heights on the motor, which the page says is not what happened (the log was made to read 4% low).
- Steps:
  1. Read comparing-a-flight.html's "Next", then fitting-a-flight.html ("Run it").
  2. **Try 1** (the guide's command, copied exactly): `hpr fit validation/fixtures/ork/guides/level-1.ork validation/fixtures/logs/compare/level-1-flown.csv --mapping validation/fixtures/logs/compare/level-1.mapping.json --wind 6`.
     FAILED at once, exit 1, prints nothing on stdout. stderr:
     `error: validation/fixtures/ork/guides/level-1.ork: table read by its header line 2: the clock's cell "<openrocket version=\"1.10\" creator=\"hpr-sim guide rocket (hand-authored" isn't a number`
     `help: check validation/fixtures/logs/compare/level-1.mapping.json against the log: the field or column the error names`
  3. Looked at `hpr fit --help`: `Usage: hpr fit [OPTIONS] <LOG> <DESIGN>`. The log comes first, as in hpr compare, and
     as the page's own sentence says ("Give the log, then the design"). The page's example puts the design first.
  4. **Try 2**: same command with the two files swapped: `hpr fit validation/fixtures/logs/compare/level-1-flown.csv validation/fixtures/ork/guides/level-1.ork --mapping validation/fixtures/logs/compare/level-1.mapping.json --wind 6`.
     Exit 0, the output above. `diff` against the page: stdout identical, stderr (31 lines: 26 warnings, 1 help, 4 notes)
     identical.
- Problems:
  - fitting-a-flight.html "Run it", the first command (**slowed**, cost a try, and the first command a reader copies
    fails): the example lists the design before the log, but `hpr fit` takes the log first. The page's own prose says
    "Give the log, then the design", and its second example (`hpr fit flight.pf2 rocket.ork ...`) has the log first.
    The raw HTML says the command block is "written by `cargo xtask cli`", so the printed order is a generator
    or template bug. The page's output below it is correct for the swapped order.
  - The error for the swapped order (**confused**): it says the .ork's header line 2 "isn't a number" in "the clock's
    cell", and its help line tells me to check the mapping against the log. Neither tells me I gave a design where a
    log goes. I'd expect something like "this looks like an OpenRocket design, not a log: give the log first". It took
    me reading `--help` to see it.
  - The persona's want (**confused**, the main one): a Student Launch team estimates the full-scale rocket's drag
    *coefficient*. `hpr fit` gives a *scale* on the design's own drag (1.036), not a Cd. Nothing on the fit or compare
    pages says how to turn the scale into a Cd, or where to read the design's starting Cd (`hpr sim`'s output has
    no drag coefficient; I checked). The page also says the scale "isn't the rocket's drag at every speed", and the
    caveat says it reads high, and the interval fails its own test. A team has to be told what it may put in a report.
  - The output (cosmetic): the line "So the fit is told a wind of at least 5.16 m/s (16.9 ft/s), the wind its intervals
    were sized in" prints on a run where I gave 6 m/s, which is already above it. The page says it prints on every log of
    height alone, so it is by design, but it reads as if my wind had been changed. The wind rows also read a given
    wind from 0° as "-6.0 toward the north" and fit -6.4; a flyer who gave "6" has to work out the sign.
  - Same dependency as B2: the example files come from the repository and aren't linked from the page.

## B4: List the warnings that bear on the comparison
- Start 07:02:51, end 07:03:29 (the end includes extra checks I did for the problem list). Tries: 1 of 2. **SUCCESS**
- Answer: `hpr compare` printed 35 `warning:` lines on the error stream. The issue numbers, in printed order and
  grouped by the label each line carries:
  - `readings` (the log's readings): #701, #725, #761, #774, #805, #958, #1052, #1062, #1103, #1299, #1301
  - `comparison` (the comparison's own): #1262, #1262 (two lines under one number: the day's air, and the clocks)
  - `smoother` (the speeds): #725, #958, #981, #1041, #1299, #1760
  - `drag` (the simulated flight's): #67, #68, #858, #69, #18, #913, #741, #756, #1038
  - `flight`: #1264
  - `stability`: #172, #1290, #1198
  - `flight`: #1201, #1521, #1019
  The 31 different numbers, sorted:
  **18, 67, 68, 69, 172, 701, 725, 741, 756, 761, 774, 805, 858, 913, 958, 981, 1019, 1038, 1041, 1052, 1062, 1103,
  1198, 1201, 1262, 1264, 1290, 1299, 1301, 1521, 1760.**
  (#1262 appears twice; #725, #958 and #1299 appear once under `readings` and once under `smoother`.)
  Each warning's text also names other issues in brackets (#1346, #484, #585, #618, #619, #633, #635, #667, #709,
  #710, #782); I don't count them as printed warnings. A `help:` line gives the address,
  https://github.com/nrdptel/fusionspace-eridanus/issues/<number>.
  The ones the guide singles out for this flight, from comparing-a-flight.html "What it warns of": #67 and #68
  (drag reads high from Mach 0.8, and this flight reaches Mach 0.84 at 1.7 s, so the simulated apogee reads low and
  the apogee's residual reads higher than it would against a true model) and #1262 (the day's air stays in the
  residuals; the log's clock can read late). The other drag lines (#858, #69, #18, #913) and #1264, #1201 also say
  which way the simulated apogee leans, some high and some low.
- Steps: read comparing-a-flight.html "What it warns of" and "A drag warning bears on the residuals directly"; kept the
  stderr of my B2 run (out-compare.err); `grep -E "^warning:"` with `sed` to pull "label #number" into
  warnings-compare.txt; `sort -n -u` for the distinct numbers; counted by label (11 readings, 2 comparison,
  6 smoother, 9 drag, 4 flight, 3 stability = 35).
- Problems:
  - The `hpr compare` output (**slowed**): 35 warnings, each one a single line of up to about 1,070 characters, with no list
    of issue numbers up front or at the end. I had to pull them out with grep and sed. A flyer wanting "which issues
    bear on my flight" gets a wall of text on the terminal, with the result scrolled off the top.
  - Duplicates (**confused**): #1262 prints twice and #725, #958 and #1299 print once under `readings` and once under
    `smoother`, so a count of lines (35) is not a count of issues (31). The page doesn't say the counts differ.
  - `help: issues: https://github.com/.../issues/<number>` (cosmetic): a placeholder the reader has to fill in by
    hand, 31 times. A link per warning would help.
  - The warnings go to the error stream, so `hpr compare ... > result.txt` leaves them on screen and out of the
    file. The page does say this ("go to the error stream"), but a team pasting the output into a report
    gets half of it.
  - Which warnings are live (cosmetic/confusing): #1299 (a Blue Raven's or an Eggtimer's sample rates) and #958
    (a Blue Raven's noise) printed for this invented table read through a mapping. The page says each of that
    group prints "where the log shows it", and the fit page says a table read by a mapping "may be a Blue Raven's",
    so this is probably by design. But a flyer can't tell from the output which of the 31 apply to their own logger
    and which print because the file's family is unknown.

## Anything else that looked wrong
- the-analyzer.html, "Who it is for": "I built the analyzer for three kinds of user", in the first person while the
  rest of the page says "HPR Sim" and "the analyzer"; start-here also says "I'm building". Cosmetic.
- Every page's footer says "Version 0.2.0 / Issued 2026-12-20 / In preparation", next to text that says the
  release "being prepared" hasn't come out; for a person who holds the files it reads as a contradiction.
- The command-line archive is smaller in contents than the wheel (no LICENSE-MIT); see B1.
- The first fit error (try 1) came with exit code 1 and an empty stdout, as it should, but nothing told me which of
  the two paths was the unexpected one.
- I didn't test the Python wheel, `--plot`, or the xattr quarantine step: none was a task, and the archive had no
  quarantine flag.
