# The flyers' pass for release 0.2.0

Who the three written flyers were, what they had to do with release 0.2.0's files and guide, and
what happened.

This page is for a flier deciding how far the guide can be followed on its own. It's also for
anyone checking how the release was tested. A flyer here is a persona: a written flier with a
public source, played by a reviewer that built none of the analyzer. The plan comes first. It was
committed before the pass ran, so what counts as success couldn't move to fit what happened.

> **How far to trust it.** The pass shows that a careful newcomer could do these tasks with the
> release's files and the guide. It doesn't show that fliers want the tool or trust its numbers. Nor
> does it show them fitting it into their own workflow, using it on a launch field, or still using
> it after weeks. The project assumes that written flyers keep going where people give up, and
> report fewer problems. It also assumes they agree with each other more than people do, so they
> are never counted as people. That gap stays open until people outside
> the project use a release
> ([the decision that sets the pass](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0377-no-release-waits-on-users-and-release-0-2-comes-next.md)).
> The safety code and the range safety officer (the RSO) decide whether a rocket flies.

## How the pass runs

Each flyer starts with a folder that holds only the release's files for this Mac and a copy of
the docs site. They are a `Release` build's command-line archive, its Python wheel, and the built
site, opened at [FusionSpace HPR · Analyzer](the-analyzer.md). A flyer may download what the guide
links to, such as its example logs, but never reads the program's source. Each task has a budget
of time and of attempts. For each task the flyer writes down whether it succeeded and how long it
took. They also write each step, why they took it, and every problem they met.

Before the flyers start, a reviewer who plays none of them plants two or three defects in the copy
they get. A defect is the kind a release can ship with. It might be a wrong step in the guide, a
misleading message or a unit given wrong. It might be a file missing from an archive, or a
confusing default. The flyers
aren't told. If they catch none, the pass is void and runs again.

The guide in this copy still says 0.2.0 is being prepared, and points to the repository for what
the 0.1.0 release lacked. Those sentences change in the commit the release is built from. Each
flyer is told that the files they hold are 0.2.0. Where the guide sends them to the repository
for `compare`, `fit` or `FlightLog`, the release's own files do.

## The flyers

Each persona comes from a public rule book. It says what the flyer knows, what they own and what
they want done.

**A. A Level 1 flier.** The NAR's
[Level 1 procedures](https://www.nar.org/Level1HPRCertificationProcedures) (revision of January
1, 2022) ask for a flight on "at least one H or I impulse class motor".
[Tripoli's](https://www.tripoli.org/Level1) ask for "a single certified H or I motor". This flier has
just made that flight with a PerfectFlite altimeter aboard.

- *Knows:* how to build and fly a rocket, and a little of a terminal. No Python, no programming.
- *Owns:* a Mac and the altimeter's log as the maker's program saved it.
- *Wants:* how high the rocket went and how fast it came down, with the error stated, and what
  the analyzer can't be used for.

**B. A Student Launch team's flight lead.** NASA Student Launch's
[2027 handbook](https://www.nasa.gov/wp-content/uploads/2026/08/g-739882-2027-sli-handbook-508-aug5.pdf)
came out in August 2026. After its subscale flight, each team must "compare the predicted flight
model to the actual flight data" (p. 26). The team also estimates the full-scale rocket's drag
coefficient from that flight.

- *Knows:* OpenRocket well, the terminal, a little physics.
- *Owns:* a Mac, the rocket's OpenRocket design, and its altimeter's log.
- *Wants:* the flight beside its simulation, with the apogee's miss and its sign. Also a drag
  fitted from the log with its interval, and each warning that bears on the comparison.

**C. An IREC team's data lead.** The International Rocket Engineering Competition's
[2027 rules](https://www.esrarocket.org/2027irec) came out as version 1.0 on October 12, 2026, and
as revision P1 three days later. Both score a team on its apogee against the target (6.6.1). An award goes to the smallest error between the
declared predicted apogee and the actual one. Each rocket carries a COTS barometric altimeter as
the official altitude logger.

- *Knows:* Python well, the terminal, physics to first-year university level.
- *Owns:* a Mac, the team's logs, one of them from a logger the analyzer may not know.
- *Wants:* the logs read from Python in a script, and the apogee with its interval. Also a fit of
  the simulation to the log, and a way to read the unfamiliar logger's file.

## The tasks

Each task's file is one the guide names. The guide rocket is the how-to guides' Level 1 rocket. Success is judged against what the release prints for
the same command, read by the person running the pass, not by the flyer.

| task | flyer | what to do | counts as success | minutes allowed | tries allowed |
|---|---|---|---|---:|---:|
| A1 | A | Install the command line from the archive | `hpr --version` prints `0.2.0` | 15 | 3 |
| A2 | A | Read the PerfectFlite example log the guide names with `hpr analyze` | the apogee in feet, its bound and its interval, as printed | 20 | 5 |
| A3 | A | Say how fast the rocket came down under its main parachute | the rate as printed, or the reason it's withheld | 15 | 3 |
| A4 | A | Say what the analyzer shouldn't be used for, from the guide | a record attempt goes by the logger's own figures, and the RSO decides whether a rocket flies | 10 | 2 |
| B1 | B | Install the command line from the archive | `hpr --version` prints `0.2.0` | 15 | 3 |
| B2 | B | Set the guide rocket's log beside its simulation with `hpr compare` | the apogee's miss as printed, with its sign and which one read higher | 25 | 5 |
| B3 | B | Fit the simulation to the log with `hpr fit`, with the wind the guide gives | the fitted drag scale and its interval as printed, and the caveat that it can read high | 25 | 5 |
| B4 | B | List the warnings that bear on the comparison | each issue number `hpr compare` prints | 10 | 2 |
| C1 | C | Install the wheel in a new virtual environment | importing the package gives its version as `0.2.0` | 15 | 3 |
| C2 | C | Read the guide rocket's log from Python | the apogee and its 90% interval, as `readings()` gives them | 20 | 5 |
| C3 | C | Fit the simulation to that log from Python | the fitted parameters and their intervals, as `log.fit` gives them | 25 | 5 |
| C4 | C | Read the guide's example of an unknown logger by writing its mapping file | the apogee the guide's own mapping gives | 25 | 5 |

## What happened

The pass ran on December 20, 2026, from the archive and wheel of a `Release` build of `main` at
[`e93d70b9`](https://github.com/nrdptel/fusionspace-eridanus/commit/e93d70b9)
([its run](https://github.com/nrdptel/fusionspace-eridanus/actions/runs/50624957568)). The site
copy was built from the same commit's pages. The plan
above was committed as
[`8a6cad3c`](https://github.com/nrdptel/fusionspace-eridanus/commit/8a6cad3c0d4d087a1886f48c3289322bd5d23e5e)
at 12:33 UTC, and the flyers started at 13:01 UTC. Flyer A was
played by one reviewer, and flyers B and C by another. The three ran at the same time, each in a
folder of its own. All twelve tasks succeeded, each inside its budget. Each answer matches what
the release prints for the same command. B4's answer lists the 31 issues its warnings are headed
by; 12 more numbers appear only inside the warnings' text, as cross-references. Each flyer's
brief and record, the rules they were given and the planted defects are in the repository, under
[`validation/flyers/0.2.0/`](https://github.com/nrdptel/fusionspace-eridanus/tree/main/validation/flyers/0.2.0).

| task | result | seconds taken | tries used | steps | what slowed or confused the flyer |
|---|---|---:|---:|---|---|
| A1 | done | 25 | 1 | read the install section, unpacked the archive, ran `./hpr --version` | "put `hpr` on your path" gave no command; the pages say 0.2.0 is still being prepared |
| A2 | done | 4 | 1 | found the log's path on the command line's page, downloaded it, ran `hpr analyze` | the guide named the log without a link; the printout's warnings and health card read as noise |
| A3 | done | 20 | 1 | read the main's line, checked its meaning on the reading page | the landing line's average reads as the speed at landing; the reading page's rates differ from the printout's |
| A4 | done | 6 | 1 | searched the guide for the record and the RSO | the record's wording differs by page; what not to use it for is spread over pages |
| B1 | done | 19 | 1 | unpacked the archive, put `hpr` on a path, ran `hpr --version` | the path step, as A1; the archive has no `LICENSE-MIT` |
| B2 | done | 9 | 1 | downloaded the guide's three files, ran the comparing page's command | nothing said where the example's files are |
| B3 | done | 17 | 2 | ran the fitting page's command, then with the log first | the page's command had the files swapped; the error blamed the mapping; the fit gives a drag scale, not the drag coefficient Student Launch asks for |
| B4 | done | 38 | 1 | pulled the issue numbers out of the warnings | each warning is one long line, on standard error |
| C1 | done | 40 | 1 | made a virtual environment, installed the wheel by its path, imported it | no page said how to install a downloaded wheel or read the version |
| C2 | done | 4 | 2 | read the log with `FlightLog.read`, printed `readings()` | the interval's key names weren't on the page; Python's values aren't rounded outward |
| C3 | done | 5 | 2 | ran the fitting page's Python, then printed each row | the page's command had the files swapped, met on a check by the command line |
| C4 | done | 16 | 2 | printed the header's mapping, edited it by hand, read the log by it | "the file the folder holds" didn't say which file |

The times come from each flyer's own clock readings. A's are estimates between its readings, and
C1's 40 is an upper bound: C noted its end only as before 07:02:39 local time. A written flyer
reads a page in moments, so the times say how many steps a task took, not how long a person would
take. Each brief gave the task's success words, as the plan's table does. A searched the guide for
those words in A4, so A4 shows the guide holds the answer, not that a flier would find it unaided.

### The planted defects

A reviewer who played no flyer planted three, one of each kind below. The flyers caught two, so
the pass stands.

| defect | kind | where | caught by |
|---|---|---|---|
| D1 | a file missing from an archive | the archive lacks `LICENSE-MIT`, which its README links to | B |
| D2 | a wrong step in the guide | the fitting page's command gave the design before the log | B, C |
| D3 | a unit given wrong | the own-logger page's sentence gave the altitude's unit as m, not ft | no one |

C's mapping gave the right unit, ft, and C's record doesn't say whether it came from the sentence
or the JSON block below it, which still said ft. C also tried m, saw the apogee withheld, and took
that for the analyzer working well, without naming the sentence's mistake. Planting D2 showed a real fault too: the command line's error for the swapped files blamed the
mapping. It now says the file is a design, not a log.

### What was fixed and what was filed

The pull request that records the pass fixes these:

- `hpr analyze`, `hpr compare` and `hpr fit` refuse a design given where the log goes, and say to
  give the log first. A test pins each.
- [Install a release](getting-started.md#install-a-release) says how to put `hpr` on the path on
  macOS and Linux, and on Windows.
- [Python](python.md#install-it) says how to install a downloaded wheel and read the version.
- [Reading a flight log](reading-a-flight-log.md#from-the-command-line) links its example log. It
  says the command line rounds a descent rate up, which is why its rates read higher than the page's.
- [Comparing a flight](comparing-a-flight.md#run-it) and
  [Fitting a simulation](fitting-a-flight.md#run-it) say their example's files are in the
  repository, not the archive.
- [Reading your own logger](your-own-logger.md#from-python) names each interval's key, and says to
  round an interval outward before quoting it. Python's values aren't rounded, so a plain rounding
  can quote an interval narrower than the one stated, the side that flatters. Its finished mapping
  is linked and named.

The other problems are listed in one issue,
[#2166](https://github.com/nrdptel/fusionspace-eridanus/issues/2166), 21 of them. It holds the
output's wording, the guide's smaller gaps, the fitted drag that isn't a drag coefficient, the
design formats the new refusal doesn't name, and checksums for the release's files. The pages' "being prepared" sentences confused all three flyers, as the
plan expected. They change in the commit the release is built from, and
[#2165](https://github.com/nrdptel/fusionspace-eridanus/issues/2165) asks for that step in the
release's checklist.

### What the pass doesn't show

- That fliers want the analyzer, trust its numbers, or keep using it. Written flyers are never
  counted as people.
- How the files install from a browser's download. The flyers' files carried no quarantine mark,
  so macOS's Gatekeeper never stopped them, and the guide's step for it went untried
  ([Install a release](getting-started.md#install-a-release)).
- Any system but a Mac with Apple silicon, or the Homebrew, Scoop and PyPI routes, which wait on
  the release being published.
- The guide as it will read once 0.2.0 is out: the flyers read it with its "being prepared"
  sentences.
- A real flier's own log. Every log was one of the guide's invented ones.
- How often the method catches a defect. Two of three caught is one pass; release 0.5's study
  pools the passes into a rate with its interval
  ([the decision that sets it](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0377-no-release-waits-on-users-and-release-0-2-comes-next.md)).
- The fixes above. They were written after the pass, and no flyer has tried them.
