# FusionSpace HPR · Analyzer

The analyzer reads a rocket's flight log, says what it shows and how far to trust each reading,
and sets it beside a simulation.

This is the first page of the analyzer's guide, for a flier or a team with an altimeter's log who
wants to know what their rocket did, and why it parted from the simulation. It says what the
analyzer is, who it's for, how far its readings can be trusted, and how to install it.
[A tour of the analyzer](analyzer-tour.md) comes next and shows it working.

> **How far to trust it.** A test reads every number on this page from a committed report. The
> analyzer's readings are the logger's own samples, not simulated. Each states a bound on its
> error, set and checked on HPR Sim's synthetic flights. No real flight with a truth apart from
> its log has checked them yet
> ([the issue that tracks it](https://github.com/nrdptel/fusionspace-eridanus/issues/1052)). The analyzer has
> read 7 public teams' logs, each beside HPR Sim's flight of the team's design in its day's
> reanalyzed weather ([report][residuals]). It read the apogee from 6 of them, and withheld the
> other's with its reason. HPR Sim's apogees missed those 6 by −9.13% to +10.44% one by one,
> 6.0% on average without signs. A miss is one flight against one simulation: it doesn't say
> which is wrong. The safety code and the range safety officer (the RSO) decide whether a rocket
> flies.

## What it is

It's three commands of the `hpr` command line, and none needs a network:

- `hpr analyze` reads a log on its own, with no design file. It gives the liftoff, the apogee,
  the top speed, the landing, the flight time and the descent rates. Each comes with the bound
  its error stayed within, most with an interval that held the truth nine times in ten, or is
  withheld with the reason the log
  can't support it ([Reading a flight log](reading-a-flight-log.md)). It reads the formats of
  the altimeters it knows by itself, and any other logger's file once you say what its columns
  hold ([Reading your own logger](your-own-logger.md)).
- `hpr compare` sets the log beside HPR Sim's flight of the design: how far the heights, the
  speeds and each reading lie apart, phase by phase
  ([Comparing a flight with its simulation](comparing-a-flight.md)).
- `hpr fit` moves the simulation's drag, impulse, wind and mass until it passes through the log's
  heights, and gives most of them an interval
  ([Fitting a simulation to a flight](fitting-a-flight.md)).

Python reads the same logs and takes the same readings ([Python](python.md)). Like the simulator,
the analyzer prints the known gaps that bear on what it read, each naming the issue that tracks
it. The first release is out, but the analyzer isn't ready to rely on yet.
[Start here](start-here.md) lists what works today and what doesn't yet.

## Who it is for

I built the analyzer for three kinds of user:

- A flier who has flown and wants to know how high the rocket went and how fast it came down,
  with the error stated rather than one bare number.
- A team that has to compare a flight with its simulation, as NASA Student Launch asks after
  each subscale and full-scale flight, and wants to see where the two parted.
- A developer who wants a log reader inside a program or a notebook, for many makers' files.

It doesn't download a log from an altimeter, so use the maker's program for that. It doesn't
replay a flight in three dimensions yet. For a record attempt, go by the logger's own figures.

## Install it

The analyzer comes with HPR Sim, in the same download:

- For the command line, download the archive for your system from
  [the releases page](https://github.com/nrdptel/fusionspace-eridanus/releases) and put `hpr` on
  your path. With Rust installed, you can run `cargo install fusionspace-hpr-cli --locked`
  instead.
- For Python, run `pip install fusionspace-hpr`, then import it with `from fusionspace import hpr`.

[Install a release](getting-started.md#install-a-release) lists the systems each file serves, and
what to do on macOS when it can't check the program.

## Next

- [A tour of the analyzer](analyzer-tour.md) reads the guide rocket's log and sets it beside its
  simulation. Then it shows how the analyzer read a public team's flight.
- The task pages are [Reading a flight log](reading-a-flight-log.md),
  [Reading your own logger](your-own-logger.md),
  [Comparing a flight with its simulation](comparing-a-flight.md) and
  [Fitting a simulation to a flight](fitting-a-flight.md).
- [HPR Sim](the-simulator.md) is the simulator's guide.

The trust note's flights are among those RocketPy's documentation flies against their teams'
logs. University rocketry teams published them. HPR Sim flies each in ERA5 weather: generated
using Copernicus Climate Change Service information 2026, and contains modified Copernicus
Climate Change Service information 2026. Neither the European Commission nor ECMWF is responsible
for any use made of it. The [logged flights' report][fixture-report] gives the full attribution
and the ERA5 citations.

[residuals]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/flight-residuals.md
[fixture-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md
