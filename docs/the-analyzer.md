# FusionSpace HPR · Analyzer

The analyzer reads a rocket's flight log, says what it shows and how far to trust each reading,
and sets it beside a simulation.

This is the first page of the analyzer's guide. It's for a flier or a team with an altimeter's
log who wants to know what their rocket did and where the simulation missed. It says what the
analyzer is, who it's for, how far its readings can be trusted, and how to install it.
[A tour of the analyzer](analyzer-tour.md) comes next and shows it working.

> **How far to trust it.** A test reads every number on this page from a committed report. Each
> reading states a bound on its error, set and checked on HPR Sim's synthetic flights. No real
> flight with a truth apart from its log has checked them yet
> ([the issue that tracks it](https://github.com/nrdptel/fusionspace-eridanus/issues/1052)).
> Before this release, three written flyers, personas standing in for fliers, did this guide's
> tasks from its files alone ([the flyers' pass](analyzer-flyers-pass.md)). That shows a careful
> newcomer could follow it, not that fliers want the analyzer or trust its numbers. The safety
> code and the range safety officer (the RSO) decide whether a rocket flies.

The analyzer has read 6 public teams' logs, each beside HPR Sim's flight of the team's design in
its day's reanalyzed weather ([report][residuals]). It read the apogee from 5 of them and
withheld the other's. HPR Sim's apogees missed those 5 by −11.2% to +9.4% one by one, 6.4% on
average without signs. A seventh log starts at launch, too late for its
liftoff to be read, so nothing lines its clock up with a flight.

## What it is

It's three commands of the `hpr` command line. All three run offline, but for two cases.
`compare` and `fit` fetch the launch day's weather when you ask. They, and `analyze` with `--design`,
fetch a motor's curve when neither the design file nor the bundled catalog has it, unless you give
`--offline`. The commands are:

- `hpr analyze` reads a log on its own, with no design file. It gives the liftoff, the apogee,
  the top speed, the landing, the flight time and the descent rates. Each comes with the bound
  its error stayed within, and most with an interval that held the truth nine times in ten. A
  reading the log can't support is withheld, with the reason
  ([Reading a flight log](reading-a-flight-log.md)). It reads the altimeters it knows by their
  own formats. Any other logger's file it reads once you say what its columns hold
  ([Reading your own logger](your-own-logger.md)).
- `hpr compare` sets the log beside HPR Sim's flight of the design. It shows how far the heights,
  the speeds and each reading lie apart, phase by phase
  ([Comparing a flight with its simulation](comparing-a-flight.md)).
- `hpr fit` moves the simulation's drag, impulse, wind and mass until it passes through the log's
  heights. It gives most of them an interval
  ([Fitting a simulation to a flight](fitting-a-flight.md)). Two of them, on the drag and on
  the wind toward the east, each fail a synthetic test. The fitted drag can read high, and the real
  wind can be further toward the west than its interval says
  ([the caveat](fitting-a-flight.md#the-caveat)).

Python reads the same logs and takes the same readings ([Python](python.md)). Like the simulator,
the analyzer prints the known gaps that bear on what it read, each naming the issue that tracks
it. The analyzer isn't ready to rely on yet.
[Start here](start-here.md) lists what works today and what doesn't yet.

## Who it is for

I built the analyzer for three kinds of user:

- A flier who has flown and wants to know how high the rocket went and how fast it came down,
  with the error stated.
- A team that has to compare a flight with its simulation, as NASA Student Launch asks after
  each subscale and full-scale flight.
- A developer who wants a log reader inside a program or a notebook, for many makers' files.

It doesn't download a log from an altimeter, so use the maker's program for that. It doesn't
replay a flight in three dimensions yet. For a record attempt, go by the logger's own figures.

## Install it

The analyzer comes with HPR Sim, and the latest release holds all of it: reading a log,
`compare`, `fit`, and `FlightLog` in Python; the first release held only its first part. Download
the archive for your system from
[the releases page](https://github.com/nrdptel/fusionspace-eridanus/releases), or use a package
manager; [Install a release](getting-started.md#install-a-release) lists the systems
each file serves.

To follow `main`, which may hold changes made since the release
([which version these pages describe](getting-started.md#which-version-these-pages-describe)),
build `hpr` from a copy of the repository, with Rust installed:

```text
git clone https://github.com/nrdptel/fusionspace-eridanus
cd fusionspace-eridanus
cargo build --release -p fusionspace-hpr-cli
```

The program is then `target/release/hpr`. [Python](python.md#install-it) says how to build the
Python package from the repository.

## Next

- [A tour of the analyzer](analyzer-tour.md) reads the guide rocket's log and sets it beside its
  simulation. Then it shows how the analyzer read a public team's flight.
- The task pages are [Reading a flight log](reading-a-flight-log.md),
  [Reading your own logger](your-own-logger.md),
  [Comparing a flight with its simulation](comparing-a-flight.md) and
  [Fitting a simulation to a flight](fitting-a-flight.md).
- [Compared with other log tools](analyzer-compared.md) sets the analyzer beside the tools fliers
  read their logs with.
- [The flyers' pass](analyzer-flyers-pass.md) says how three written flyers did
  with the guide alone, and what they met.
- [HPR Sim](the-simulator.md) is the simulator's guide.

The public teams' flights above are among those RocketPy's documentation flies against their teams'
logs. University rocketry teams published them. HPR Sim flies each in ERA5 weather: generated
using Copernicus Climate Change Service information 2026, and contains modified Copernicus
Climate Change Service information 2026. Neither the European Commission nor ECMWF is responsible
for any use made of it. The [residuals report][residuals] gives the full attribution and the
ERA5 citation.

[residuals]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md
