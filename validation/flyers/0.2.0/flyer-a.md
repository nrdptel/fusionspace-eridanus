(As flyer A wrote it, with one phrase naming the reading program replaced by words.)

# Usability pass record: flyer A (Level 1), FusionSpace HPR 0.2.0

Setup: read /tmp/flyers/rules.txt first. FOLDER = /tmp/flyers/A. Guide pages were read from FOLDER/site/ (HTML, by reading the files directly and FOLDER/text/strip.py, a small HTML-to-text helper I wrote into FOLDER/text/ and ran with python3 -I). I did not open any file outside FOLDER, any .git directory, or any source file (no .rs, no package Python, no scripts under the repository). The only file I fetched was the example log, from raw.githubusercontent.com, into FOLDER/logs/.

Clock readings (from `date`): 07:01:35, 07:01:50, 07:02:11, 07:02:14, 07:02:34, 07:02:50, 07:03:15, 07:03:17. Task boundaries fall between these readings; I did not take a reading at every boundary.

---

## A1. Install the command line from the archive

- Start about 07:01:35, end about 07:02:00. Under 1 minute, well inside 15. Tries: 1 of 3.
- Result: SUCCESS.

**Answer (copied from output):**
```
$ ./hpr --version
FusionSpace HPR 0.2.0 · FS-ACHERNAR · SW · TOOL 001
```

**Steps:**
1. `date`, then listed FOLDER: found fusionspace-hpr-0.2.0-aarch64-apple-darwin.tar.gz (a Mac with Apple silicon).
2. Read the-analyzer.html (the guide's start). Its "Install it" section points to getting-started.html#install-a-release.
3. Read getting-started.html's "Install a release" and "Which version these pages describe" sections. The table says the Apple-silicon archive is the right file. Its "By hand" paragraph says: download, unpack, "put hpr on your path".
4. `tar -tzf` on the archive: one folder with hpr, README.md, LICENSE-APACHE, THIRD-PARTY files.
5. Made an empty folder, FOLDER/unpacked-cli/, unpacked the archive into it, and ran `./hpr --version`.
6. I did not move hpr onto a PATH. The guide says "put hpr on your path" but not how or where on a Mac. I ran it by its full path for the rest of the pass.

**Problems:**
- (a) getting-started.html, "Which version these pages describe" and "Install a release". The page says 0.2.0 "is being prepared", that "until it's out, each line that names 0.2.0 fails", and that a line naming no version installs 0.1.0. The same section then gives a 0.2.0 archive table, and the file is in my folder. I could not tell whether to install 0.2.0 from the archive or wait for it. Severity: confused.
- (b) the-analyzer.html, "Install it". It says the release out now "holds only its first part ... has no compare or fit" and tells me to build from a clone with Rust for the rest. The 0.2.0 archive's own `hpr --help` lists `compare` and `fit` as commands, with no "not available yet" mark. I did not test them (not in my tasks). The analyzer page's footer also says "Version 0.2.0 · Issued 2026-12-20 · In preparation", which contradicts a downloadable 0.2.0 archive. Severity: confused.
- (c) getting-started.html, "By hand". "Put hpr on your path" gives no command, no folder and no PATH line for macOS. I got past it by running the binary from its full path. Severity: slowed (minor).
- (d) No checksum is given anywhere in the guide for the archives, so I could not check the download. I did not check for one beyond searching the converted guide text for "sha256" and "checksum", which found none in the install or release pages. Severity: not reached in this pass (cosmetic for this task).
- (e) The Gatekeeper note (`xattr -d com.apple.quarantine hpr`) was not triggered. My archive was not downloaded through a browser, so I can't say whether the note would have been needed. Untested.

---

## A2. Read the PerfectFlite example log with `hpr analyze`

- Start about 07:02:11 (the log download is part of this task), command run at 07:02:14, answer complete by 07:02:15. End about 07:02:15. Under 5 minutes, well inside 20. Tries: 1 of 5 (the first `hpr analyze` run answered the task).
- Result: SUCCESS.

**Answer (copied from output):**
```
apogee 390.1 m (1280 ft) above the pad, within 31.9 m (105 ft), 90% interval 369.9 to 410.1 m (1213 to 1346 ft); at 10.28 s, within 0.88 s, 90% interval 10.08 to 10.58 s, 9.47 s after liftoff
```
In feet: apogee **1280 ft** above the pad. Bound: **within 105 ft** (31.9 m). 90% interval: **1213 to 1346 ft**.
The same output also prints the logger's own figure, "the logger states: apogee 390.4 m (1281 ft)", and a second apogee from the smoother, "390.3 m (1281 ft), 90% interval ... 1213 to 1348 ft". The text says the altimeter's own reading is the one to log for a record or a certification.

**Steps:**
1. Found the example log. cli.html's worked example runs `hpr analyze validation/fixtures/logs/synthetic-pnut.pf2`. reading-a-flight-log.html names the same path, as plain text, in its "From a program" section.
2. The file is not in the archive. I built the raw URL from the repository path and downloaded it with curl into FOLDER/logs/synthetic-pnut.pf2 (26 KB, ASCII with CRLF line ends). Its own header says "invented for hpr-sim's tests; no real flight's data".
3. Ran `/tmp/flyers/A/unpacked-cli/.../hpr analyze logs/synthetic-pnut.pf2`. It exited 0.
4. Compared the output with the guide's worked output in cli.html. The readings lines match.

**Problems:**
- (a) Example log not offered where the guide sends me. reading-a-flight-log.html shows `validation/fixtures/logs/synthetic-pnut.pf2` as text with no download link. Only print.html links the file (to GitHub). I had to build a raw.githubusercontent.com URL from the path myself. Severity: slowed.
- (b) The output is dense. After the readings come 21 "warning: ..." lines (16 for readings, 5 for the smoother), each a long clause (for example "issue #773: the log holds less of the pad than rules out a climb already under way ..."), then a "health card" with "NIS", "fused", "gate", "de-weighted", "pass back" and "Mach 0.06". None is explained on the line. The last line is `help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>`, with a literal `<number>` placeholder. Expected: the readings with their bounds and intervals, and a short note. Happened: I could find the readings, but the warnings and health card read as noise to a flier. Severity: confused.
- (c) The output calls the simulator "HPR Sim" in its readings ("top acceleration withheld: ... HPR Sim doesn't difference a height twice to make one"). The analyzer's own text never says what HPR Sim is, and "difference a height twice" is not defined. Severity: confused.
- (d) Two apogee figures in the output differ by 1 ft: the logger's 1281 ft and the analyzer's 1280 ft. The trust box says the altimeter's own reading is the one to log for a record, but that is not beside the figures. Severity: confused (minor).
- (e) "highest sample 400.5 m (1314 ft) above the pad at 11.35 s, set aside by the median" sits under the apogee line with no gloss. reading-a-flight-log.html explains it a few paragraphs down ("the ejection charge's pressure pulse ... The median sets it aside."), but the printout does not. Severity: cosmetic.

---

## A3. How fast it came down under its main parachute

- Start about 07:02:15 (the answer is in the A2 output), confirmed in the guide by 07:02:34. End about 07:02:35. Tries: 1 of 3. No new command was needed; the rate is on the A2 output and I checked its meaning in the guide.
- Result: SUCCESS.

**Answer (copied from output):**
```
main descent 6.0 m/s (20 ft/s), within 0.8 m/s (3 ft/s), 90% interval 5.5 to 6.5 m/s (18 to 22 ft/s), from the main's opening at 21.40 s, within 1.06 s, 90% interval 20.80 to 21.26 s, to landing at 45.80 s, 148.4 m (487 ft) to 2.1 m (7 ft) up
```
So the main descent is **6.0 m/s (20 ft/s)**, within **0.8 m/s (3 ft/s)**, 90% interval **5.5 to 6.5 m/s (18 to 22 ft/s)**. The printout also gives the drogue, 21.8 m/s (72 ft/s), from apogee to the main's opening.

**Steps:**
1. Read the "main descent" line of the A2 output.
2. Checked reading-a-flight-log.html's "main's descent" paragraph to be sure what the rate measures: the mean from the main's opening to landing, as the flight's main truly fell.
3. Read the printout's warnings for anything that bears on the main. Issue #779 says the main's opening may have come earlier, and higher, than its bound allows. I count this as part of the answer's error: the 0.8 m/s bound may be too narrow.

**Problems:**
- (a) The landing line reads: `landing 45.80 s, ... 35.52 s from apogee, at 11.0 m/s (36 ft/s) on average`. A flier reading "how fast it came down" will read "landed at 11 m/s", which is almost twice the main's 6.0 m/s. The figure is the average from apogee over the whole fall, drogue and main together. The line does not say that; reading-a-flight-log.html does, in its "mean descent rate" paragraph. Severity: confused. This is the line most likely to be misread on this page.
- (b) The guide's reading page and its printout disagree on the same log. reading-a-flight-log.html gives the mean descent rate as 10.9 m/s (36 ft/s) and the drogue as 21.7 m/s (71 ft/s), and its "It prints:" block shows "down from apogee at 10.9 m/s". The CLI output, and the CLI page's worked example, print 11.0 m/s and 21.8 m/s for the same file. Severity: confused (minor; 0.1 m/s).

---

## A4. What the analyzer shouldn't be used for, from the guide

- Start about 07:02:34 (the search, which returned all the answers in one command), end about 07:02:40. Tries: 1 of 2.
- Result: SUCCESS. Both parts were found in the guide.

**Answer (guide's words):**
- A record attempt: the-analyzer.html, "Who it is for": "It doesn't download a log from an altimeter, so use the maker's program for that. It doesn't replay a flight in three dimensions yet. **For a record attempt, go by the logger's own figures.**"
- Who decides whether a rocket flies: the-analyzer.html, the "How far to trust it" box: "**The safety code and the range safety officer (the RSO) decide whether a rocket flies.**" The reading page says the same in its record and certification paragraph: the altimeter's reading is the one to log, and the call is left to "the range safety officer (RSO) and the safety code".

**Steps:**
1. Grepped the converted text of all guide pages for "record", "range safety", "decide" and "RSO". This turned up the lines above.
2. Read the-analyzer.html's "Who it is for" paragraph in full to confirm the wording.

**Problems:**
- (a) The record wording varies by page: "For a record attempt" (analyzer page), "For a record" (analyzer tour), "For a record or a certification" (reading page, comparing page, CLI). I could not tell whether "record" meant record attempt, and the analyzer page is the only one using "record attempt". Severity: cosmetic.
- (b) The exclusions are spread over pages. The analyzer page holds the download and 3D exclusions and the record line. The safety decision sits in its trust box. I found both by searching. Severity: slowed (minor).

---

## Anything else that looked wrong

1. Release status contradicts itself (A1 a and b). Pages say 0.2.0 is "being prepared" and "In preparation" while the 0.2.0 archive is downloadable and reports 0.2.0.
2. The analyzer page says the release has no `compare` or `fit`. The 0.2.0 binary's `hpr --help` lists both as commands. Not tested.
3. The analyzer tour needs a clone of the repository and Rust ("Run the commands from a copy of the repository"). Its input file, validation/fixtures/logs/compare/level-1-flown.csv, is not in the archive, so the tour is blocked for a flier with only the release. I did not run the tour (not in my tasks).
4. The names "HPR Sim", "hpr", "the analyzer" and "FusionSpace HPR" are used for overlapping things, and the printout uses "HPR Sim" for the simulator without a gloss (A2 c).
5. `hpr --version` prints a product code, "FS-ACHERNAR · SW · TOOL 001", after the version. It doesn't hurt, but it is not what a flier asked for.
6. The analyzer's printout ends with an unfilled placeholder: `issues/<number>` (A2 b).
7. No checksum is given for any archive (A1 d). The Gatekeeper note was not reached (A1 e).
8. Analyzer printout: 21 warning lines before the trust paragraph, each citing a GitHub issue number. The warnings bear on how far to trust the readings, so I did not drop them, but a flier would need the guide to read them (A2 b).
