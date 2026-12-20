# The flyers' pass for release 0.2.0

Three written flyers tried the release's files and the analyzer's guide before 0.2.0 went out.
This page gives who they were, what they had to do, and what happened.

This page is for a flier deciding how far the guide can be followed on its own. It's also for
anyone checking how the release was tested. A flyer here is a persona: a written flier with a
public source, played by a reviewer that built none of the analyzer. The plan comes first. It was
committed before the pass ran, so what counts as success couldn't move to fit what happened.

> **How far to trust it.** The pass shows that a careful newcomer could do these tasks with the
> release's files and the guide. It doesn't show that fliers want the tool or trust its numbers. Nor
> does it show them fitting it into their own workflow, using it on a launch field, or still using
> it after weeks. Written
> flyers keep going where people give up and report fewer problems. They agree with each other
> more than people do, so they are never counted as people. That gap stays open until people outside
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
[2027 rules](https://www.esrarocket.org/2027irec) are version 1.0, of October 12, 2026. They score
a team on its apogee against the target (6.6.1). An award goes to the smallest error between the
declared predicted apogee and the actual one. Each rocket carries a COTS barometric altimeter as
the official altitude logger (3.5.2).

- *Knows:* Python well, the terminal, physics to first-year university level.
- *Owns:* a Mac, the team's logs, one of them from a logger the analyzer may not know.
- *Wants:* the logs read from Python in a script, and the apogee with its interval. Also a fit of
  the simulation to the log, and a way to read the unfamiliar logger's file.

## The tasks

Each task's file is one the guide names. Success is judged against what the release prints for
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

The pass hasn't run yet. This section will hold each task's result, time, steps and problems,
the planted defects and which were caught, and what was fixed or filed.
