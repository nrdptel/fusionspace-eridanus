# The command line

This reference shows what each `hpr` command does and prints, and which exit codes it returns, for
use from a terminal or a script.

`hpr` is HPR Sim's command-line tool. Today it does seven things:

- It flies a design, read from an OpenRocket file or a
  [design file](glossary.md#design-file) in the HPR design format, and prints how the flight went. It flies a
  [separation](glossary.md#separation) under power, or several in turn.
- It flies a design many times, its uncertain inputs scattered at random
  ([Monte Carlo](monte-carlo.md)), and prints how far its apogee and landing spread.
- It looks up motors in the catalog built into it or in a motor file of your own. It searches
  vendors' stock and prices from [motor.fusionspace.co](https://motor.fusionspace.co).
- It converts motor files between the two common formats. It converts designs between OpenRocket's
  `.ork` and [the HPR design format](format/hpr.md) (`.hpr`, and `.hprz` with other files beside the
  design).
- It reads a flight log from an altimeter and prints what it says about the flight, with no design
  file and no simulation.
- It fetches a launch day's weather, or reads a weather file, and writes the air and wind over the
  site as a profile.
- It writes shell completion scripts.

Its other commands are registered but not available yet. Each refuses and names the
[milestone](glossary.md#milestone), the step of the roadmap, that brings it
([the table below](#the-commands)).

> **How far to trust it.**
>
> - `hpr sim` prints what the library computes. A
>   [test](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-cli/tests/cli.rs)
>   flies the rocket of [the example below](#flying-a-design) through `hpr sim` and the Rust
>   library, with identical numbers to the last bit.
> - On a `.ork` file's parachutes and streamers, `hpr sim`'s landing speed is within 0.2% of
>   OpenRocket's on all 53 example flights
>   ([Recovery](physics/recovery.md#from-an-openrocket-file)). A dropped stage's flight
>   is not validated ([evidence row G13](evidence.md#g13)). Unless a device opens no more than 1 s after
>   apogee, where and how fast its rocket comes down are not predictions
>   ([what it leaves out](#what-hpr-sim-doesnt-fly-yet)).
> - OpenRocket 24.12 opens the 32 first bundled motors `hpr convert` writes, reading 29 like
>   the originals; three differ only in type or a delay
>   ([other programs](#what-a-conversion-keeps)).

Whether RockSim opens the converted motors is not checked. [Accuracy](accuracy.md) says how close
`hpr sim`'s flights are to a real flight.

`hpr motors show` works out each figure with the code a flight uses. For a catalog motor it also
prints the warnings `hpr sim --motor` gives for flying the curve file a flight uses: a failing 1%
tolerance check, a light propellant mass, a loaded or burnout mass far from ThrustCurve.org's record, and a
propellant share outside the span its records give
([Solid motors](physics/motor.md#the-whole-catalog)). On the 412 files that pass
the 1% tolerance check, it matches ThrustCurve.org's statistics code to 3e-15, relative. On the 8 files
with two or more samples at the same time, that code's averaging of them is turned off for this
comparison ([Solid motors](physics/motor.md#validation)). `hpr` doesn't re-run the
validation cases. To run the project's automated check, clone the repository and run
`cargo xtask validate --check` ([what it checks](accuracy.md#the-census)). The tests in
[`crates/hpr-cli/tests/`](https://github.com/nrdptel/fusionspace-eridanus/tree/main/crates/hpr-cli/tests)
run every command as a user would, and check each `--json` document against its
[published schema](#json-output). `hpr weather` and `hpr motors search` carry their own notes on
how far to trust them ([weather](#hpr-weather), [stock](#motors-you-can-buy)).

## Running it

Release 0.2 has downloads for six systems
([Install a release](getting-started.md#install-a-release)). To run `hpr` from a copy of the
repository instead, set it up as [Getting started](getting-started.md#build-it-and-fly) shows,
then run it through Cargo:

```bash
cargo run -p fusionspace-hpr-cli -- motors list
```

Or install it once, so that `hpr` works from any directory:

```bash
cargo install --path crates/hpr-cli --locked
hpr --help
```

`hpr --help` says what the tool does, then how to call it, and its commands and options. Two or
three examples of real use follow, each with what it does, and last the address of this page. Every
command's `--help` has the same parts. It ends with the address of its own section of this page:
`hpr sim --help` ends with the one on `hpr sim` below.

`-h` is the short version: one line per option, and the examples' command lines without the words
about them. A test parses every example as `hpr` does, so none names an option that isn't there. It
doesn't run them.

`hpr --version` prints its version and its designation, `FS-ACHERNAR · SW · TOOL 001`. Achernar is
the simulator's internal name among FusionSpace's products. The rest is its number as a software
tool
([project Eridanus](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0198-the-2026-10-07-project-eridanus.md)).

FusionSpace is the family of programs whose design rules the simulator follows
([the product system](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0164-the-fusionspace-product-system.md)).
It named its products after the stars of project Eridanus in October 2026
([the new designation](decisions-and-roadmap.md#m10-1d7)). Before that, the simulator wrote
`FS · SW · TOOL 005`, and files stamped that way still read.

### The accuracy note on every result

`hpr sim` and `hpr mc` end their text result, and the plot, with a three-part trust note. It says
what kind of figure this is, what the apogee was checked against, with numbers, and what to rely on
instead. The note is on standard output, so `> flight.txt` keeps it. `--json` carries it as `trust`,
with `kind` set to `simulated`. So do the files `--export` writes: a JSON recording, and the sidecar
beside a CSV
([the decision](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0211-how-far-to-trust-a-result.md)).

`hpr weather`, `hpr analyze` and `hpr motors show` end the same way. Each note has the same three
parts and a link to the page that says more. `kind` names what their figures are:

- `forecast` for Open-Meteo, GFS and RAP;
- `measured` for a Wyoming balloon sounding and a flight log;
- `reanalysis` for an ERA5 file;
- `copied` for a motor's figures, taken from its curve file or computed from it.

Where nothing has compared a figure with a measurement of what it stands for, the note says "not yet
checked"
([the decision](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0213-units-and-trust-notes-on-every-readout.md)).
A forecast's winds are one such figure: nothing has compared them with measured ones.

The numbers cover the apogee only, on 60 logged flights of fliers' own designs, each flown in its
day's air from ERA5. Each logged apogee is the height climbed in that air. The simulated apogee
averaged 8.0% above the logged one. It was within 10% on 31 and read low on 15, by at most 20%
([Accuracy: real flights of the private collection](accuracy.md#real-flights-of-the-private-collection)).
A run without `--weather` flies the standard atmosphere, or with `--temperature` or `--pressure`
the standard shifted to the pad's air, and its note says which and the side it leans to: in
standard air, or at the standard's temperature with `--pressure` alone, a warmer day lets the
rocket climb higher than its apogee; in shifted air, warmer air aloft, as under a morning's
[inversion](glossary.md#inversion), does. A flight from a pad warmer than the standard's that
climbs past what balloon soundings have checked of the shifted air says above what height, and
that the rocket may climb higher there too ([a hot or cold day](#a-hot-or-cold-day)). A run with `--weather` flies the
day's air, as the report's flights were, and its note adds nothing. Speed, drift and the
margin have no measured spread yet.

Where `hpr sim` prints [the apogee's ranges](#the-apogees-ranges), the note under its readout and
on its plot adds what they were checked against. On those 60 flights a 90% range held the logged
apogee on 50 and a 50% range on 18, too few for a 50% range. Its exports carry the note without
that part: they hold the one flight, not the ranges.

The note asks for room above the apogee when planning a waiver, the permission to fly above a height
limit. It leaves the call to the RSO, the range safety officer.

### Colors and messages

The result alone goes to standard output. Every message line goes to standard error: a refusal, and
the `warning:`, `note:` and `help:` lines printed beside a result. With `--json`, standard output
gets one JSON document instead, holding the warnings in its own fields. Standard error stays empty
([JSON output](#json-output)).

Each message line starts with a word that says what it is. So it reads the same with or without
color:

| prefix | meaning | color |
|---|---|---|
| `error:` | what went wrong; the command stopped | bold red |
| `warning:` | something to check; the command went on | bold yellow |
| `note:` | something worth knowing about the result | bold |
| `help:` | what to do next, or where to read more; in a refusal, the last lines | bold blue |

The result itself is plain text, with two marks of emphasis when its stream gets color. Its first
line, which names what was read, and each table's header row are bold. In a `help:` or `note:` line,
what to type is bold blue. That covers a command in backticks, such as `` `hpr motors list` ``, and
an option the line names, such as `--config`.

A name read from a file shows each control character in it as `?`, or inside quotes as `\u{1b}`,
`\n` and the like, so a downloaded file can't send escape sequences to your terminal. Outside quotes,
line breaks are kept, and a result's tabs.

The colors are your terminal's own red, yellow and blue, so its theme decides how they look.
`hpr` decides for standard output and standard error separately, in this order:

1. `--color always` or `--color never`, if given.
2. `NO_COLOR` set to anything but an empty value: no color.
3. `FORCE_COLOR` set to anything but an empty value: color, even into a file or a pipe.
   `CLICOLOR_FORCE` does the same, set to anything but an empty value or `0`.
4. Otherwise (`--color auto`, the default) a stream gets color only when it is a terminal and
   `TERM` isn't `dumb`.

So `hpr sim rocket.ork > flight.txt` writes the flight alone to the file, in plain text. Its
`warning:`, `note:` and `help:` lines stay on the terminal, in color. `2> messages.txt` keeps those
in a file of their own. `> run.txt 2>&1` keeps the flight and its messages together, in order. A
pipe is the same: `hpr sim rocket.ork | less` pages the flight while the messages print on the
terminal.

The examples on this page show what a terminal shows: both streams, in the order `hpr` writes them.
So a `warning:` line appears among the result's lines, though it went to standard error. `--json`
output never has color, whatever the flag or the variables say. To turn color off everywhere, set
`NO_COLOR=1`. For one run, give `--color never`, which every command takes.

### Typing numbers, and what a refusal says

A number is read the way you would write it by hand. Spaces around it are dropped. A comma between
groups of three digits is a thousands separator: `--elevation 1,280` is an elevation of 1,280 m (4,199 ft). A `note:`
line says so (`note: --elevation 1,280 read as 1280 m`) before anything else, in case the comma
meant something else.

That holds for every option that takes a number, negative ones included. `--elevation -1,280` is
−1,280 m (−4,199 ft). `--longitude -106,970` is read as −106,970° (not −106.970°) and refused, as a longitude is at
most 180° east or west.

Any other comma is refused with a question. `3,9` is `3.9` in much of the world, but it could be a
typing slip. `0,500` is refused too, as no number grouped in thousands starts with 0. The decimal
point is always a period.

The `<M>` in the first line is the option's value, in meters. A usage error like this one exits with
[status 2](#exit-codes):

<!-- cli: example `hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --elevation 3,9`, exits 2 -->

```text,wrap
$ hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --elevation 3,9
error: invalid value '3,9' for '--elevation <M>'

help: a comma is read only between groups of three digits, as in 1,280: is 3,9 meant as 3.9? Write the decimal point as a period

help: for more information, try '--help'.
$ echo $?
2
```

<!-- cli: end -->

A refusal has two parts, as a compiler's does. First comes an `error:` line that says what went
wrong, named the way you typed it. That's the option with its value and unit, or the file's path.
Then come `help:` lines that say what to do, the most useful last.

Every refusal has at least one `help:` line. A command that isn't available yet (exit status 3)
names the milestone that brings it and where to follow it on the roadmap. A refusal that only a
fault in the simulator can cause asks you to report it at the issue tracker's address.

A latitude past the pole is refused in the degrees you gave, with the range `--latitude` takes:

<!-- cli: example `hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --latitude 95`, exits 1 -->

```text,wrap
$ hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --latitude 95
error: --latitude 95: the site's latitude is in degrees, from -90 to 90, north positive and south negative
help: for example `--latitude -33.9`
$ echo $?
1
```

<!-- cli: end -->

A refusal raised by the simulator, rather than by an option, says so. It rounds its number to four
significant digits and names the options that shaped the flight, as they were read. Here an
elevation of a billion meters, chosen only to force the refusal, puts the launch site where there's
next to no air. Nothing slows the rocket, and it passes Mach 5, where the aerodynamics stop:

<!-- cli: example `hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --elevation 1e9`, exits 1 -->

```text,wrap
$ hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --elevation 1e9
error: the flight stopped: it reached Mach 5.835; the aerodynamics stop at Mach 5 (the normal force's range)
help: the flight came from pods-none.ork with `--motor H54 --elevation 1e9`: check those values, or fly it without them
$ echo $?
1
```

<!-- cli: end -->

The `help:` line writes a number in plain digits when it is zero, or when its size, the sign aside,
is at least 0.001 and under a million. Any other number comes back in exponent form, so the billion
above reads `1e9`, and `1e300` would come back as `1e300`, not as 301 digits.

When no launch option was given, the `help:` line points at the design: its motor, masses and
parts.

A file that isn't there is named with the closest name in its folder, one or two letters away in any
case. An example is `help: is it rockets/vega.ork? It is the closest name in that folder`. When the
folder isn't there either, the folder is named instead.

A motor the bundled catalog lacks is named with the catalog's motors whose designation or common
name begins with what you typed. `H5` begins `H54`, the common name of `168H54-10A`. The refusal
also gives [ThrustCurve.org](#motors-from-thrustcurveorg)'s answer: the command that fetches the
motor, or, once the cache holds the answer, the motors that match the name:

<!-- cli: example `hpr motors show H5`, exits 1 -->

```text,wrap
$ hpr motors show H5
error: no motor in the bundled catalog is called H5
help: `hpr motors list` lists the catalog's motors, and a .eng or .rse file can be shown by its path
help: with a network connection, `hpr motors fetch H5` fetches it from ThrustCurve.org, and `hpr sim --motor` flies it
help: the catalog has H55W, 168H54-10A, 234H53-12A, H50 and HP-H550ST
$ echo $?
1
```

<!-- cli: end -->

### The commands

This table is written from the tool's own list of commands. So it names only what `hpr` has, and
only the files each command really reads. "Not yet" commands exit with [status 3](#exit-codes).

<!-- cli: commands, written by `cargo xtask cli` from the registered commands; do not edit -->

| command | what it does | reads | prints | status |
|---|---|---|---|---|
| `hpr sim` | Fly a design (.ork, .hpr, .hprz or a rocket's .json) off a rail and print its flight; save its recording with `--export` | `.ork`, `.hpr` or `.hprz`, a rocket's `.json`, a motor from the bundled catalog, `.eng` or `.rse`, or fetched from ThrustCurve.org | text, JSON, a recording as `.csv`, `.json`, `.parquet`, `.geojson` or `.kml` | available ([how to use it](cli.md#hpr-sim)) |
| `hpr convert` | Convert a motor file between .eng and .rse, write a catalog motor as either, or convert a design between .ork, .hpr and .hprz | `.eng`, `.rse`, the bundled catalog, a design as `.ork`, `.hpr` or `.hprz` | `.eng` or `.rse`, `.ork`, `.hpr` or `.hprz`, text, JSON | available ([how to use it](cli.md#hpr-convert)) |
| `hpr motors` | Look up motors in the bundled catalog, read a .eng or .rse motor file, fetch a curve from ThrustCurve.org, or search vendors' stock and prices | `.eng`, `.rse`, the bundled catalog, motor.fusionspace.co's stock and prices, fetched or saved, ThrustCurve.org's curves, fetched and cached | text, JSON | available ([how to use it](cli.md#hpr-motors)) |
| `hpr weather` | Fetch a launch day's weather, or read a weather file, as a profile of air and wind | Open-Meteo, a University of Wyoming sounding, GFS or RAP, fetched or saved, a whole GFS file, an ERA5 `.nc` | text, JSON, a profile as `.json` | available ([how to use it](cli.md#hpr-weather)) |
| `hpr mc` | Fly a design many times with its inputs scattered at random, and print how its apogee and landing spread; save every flight with `--export` | what `hpr sim` reads: a design and its motor | text, JSON, every flight's draw and outcome as `.csv` | available ([how to use it](cli.md#hpr-mc)) |
| `hpr optimize` | Search a design's parameters for a goal | - | - | not yet: [M6.3](decisions-and-roadmap.md#m6-3) |
| `hpr compare` | Set a flight log against a simulation of it: how far the logged height and speed lie from the simulated, and each reading beside the simulation's | a flight log, as `hpr analyze` reads it, a design, its motor and the launch, as `hpr sim` reads them | text, JSON, a figure as `.svg`, with its data as `.csv` | available ([how to use it](cli.md#hpr-compare)) |
| `hpr fit` | Fit a design's simulation to its flight's log: the drag, impulse, wind and mass it points to, most with a 90% interval | a flight log, as `hpr analyze` reads it, a design, its motor and the launch, as `hpr sim` reads them | text, JSON | available ([how to use it](cli.md#hpr-fit)) |
| `hpr analyze` | Read a flight log and print its readings, with no design file | a flight log in any layout HPR Sim reads, by its own reader, more logs of one flight, side by side on one timeline, a workbook's sheet or a raw dump's recording, as chosen, another logger's table by a column mapping, binary records or a console capture by a record layout, a Raven FIP export below no header, by the header stated, for a ghost file, a design and its launch, as `hpr sim` reads them | text, JSON, a ghost file as `.json`, `.czml` or `.gltf` | available ([how to use it](cli.md#hpr-analyze)) |
| `hpr diagnose` | Diagnose what went wrong in a flight from its log | - | - | not yet: [M7.4](decisions-and-roadmap.md#m7-4) |
| `hpr completions` | Print a shell completion script for `hpr` | - | a bash, elvish, fish, powershell or zsh script, JSON | available ([how to use it](cli.md#hpr-completions)) |

<!-- cli: end -->

## Flying and scattering

`hpr sim` flies a design once, and `hpr mc` flies it many times with its inputs scattered.

### `hpr sim`

`hpr sim` flies a design from a launch rail to the ground and prints what happened:

- its [stability margin](glossary.md#stability-margin) as it leaves the rail;
- its [apogee](glossary.md#apogee), and the apogee's
  [50% range and 90% range](#the-apogees-ranges);
- its speed off the rail;
- how its [ejection delay](glossary.md#ejection-delay) suits the climb;
- how fast it comes down;
- its [events](glossary.md#event);
- its top speed;
- where it came down.

It reads an [OpenRocket](glossary.md#openrocket) `.ork` file, or a design in
[the HPR design format](format/hpr.md): `.hpr`, or `.hprz` with its attachments. It also reads a
rocket's JSON (`.json`, the tree [Your own rocket](your-own-rocket.md) describes).

A `.hpr` or `.hprz` flies exactly as the `.ork` it was converted from
([converting a design](#converting-a-design)). It doesn't print the `.ork` reader's warnings,
though: `hpr convert` printed those.

#### Units

The text gives SI first. The US units a flyer in the United States reads follow in brackets
(parentheses): `1065.1 m (3494 ft)`. The figures of a command's result do this, as do the launch
line of `hpr sim` and `hpr mc` and the `--plot` figure. Some `note:` and `warning:` lines carry
brackets too, but many give SI alone. Other lines that give SI alone include these:

- A top speed withheld in `hpr analyze`, `hpr compare` or its `--plot` figure: the reason gives the
  speed in m/s alone.
- `hpr analyze`'s line on how it read the log, which gives the logger's step in meters.
- `hpr compare`'s line on the site, with its height and the rail's length.
- The wind entered, on the launch-day line of `hpr compare` and `hpr fit`.
- `hpr sim`'s note on a motor narrower than its mount, in millimeters.
- The design checks' warnings, which give lengths in millimeters.

The wind `hpr fit` fits and the air in `hpr analyze`'s lines on the day's air have rows of their
own in the table below.

A table's heading names both units, `m MSL (ft)`. Each cell gives the US figure in brackets after
the SI one, `1476.4 (4844)`:

| quantity | SI | US, in brackets |
|---|---|---|
| a height or a distance | meters to a tenth | whole feet |
| the rail's length | meters to a tenth | feet to a tenth |
| a speed | m/s to a tenth | whole ft/s |
| the wind | m/s | whole mph |
| the wind `hpr fit` fits | m/s to a tenth; the least it's told, to a hundredth | whole ft/s; the least it's told, ft/s to a tenth; mph to a tenth in its caveat on a second answer |
| a station along the rocket (the CG and CP) | meters to the millimeter | inches to a tenth |
| a motor's diameter and length | millimeters | inches to a hundredth and a tenth |
| an acceleration (`hpr analyze`) | m/s² to a tenth | g to a tenth |
| the air's temperature (`hpr weather`; the pad's in `hpr sim` and `hpr mc`) | °C to a tenth | whole °F |
| the pad's air in `hpr analyze`'s lines on the day's air | °C to a tenth from `--temperature`, kelvin to a tenth from the log's column; the offset from standard in kelvin | none |
| the air's pressure (`hpr weather`; the pad's in `hpr sim` and `hpr mc`) | hPa | none: weather pressure is given in hPa |
| a motor's masses | grams to a tenth | ounces to a tenth, pounds to a hundredth from one pound |
| thrust and impulse | N and N·s | none: motors are rated in them |

The plot's right-hand scales are feet, feet per second and g (standard gravity, 9.80665 m/s²). The
SI figure is the one to copy. The US one is rounded from it, to a whole foot for a height. That can
differ by a foot from converting a rounded SI figure.

The site's own prose still gives most heights and speeds in SI alone, until
[issue #400](https://github.com/nrdptel/fusionspace-eridanus/issues/400). The command output it
quotes follows the rule above.

There is no `--units` switch. Both units appear at once, so nothing needs choosing. A switch that
claimed to change units everywhere would also have to reach the exports.

Those stay SI: `--json` and the exported CSV and JSON files name each field with its unit
(`height_above_ground_m`). That's a published format that scripts read and a spreadsheet converts in
one column. The app will bring one units control for all of it
([US units in brackets](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0210-us-units-in-brackets.md),
which carries out §6 of
[the product system](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0164-the-fusionspace-product-system.md)).

#### Flying a design

This flies one of the repository's own test rockets, a small single-stage OpenRocket design. Its
file names an AeroTech H128W. `--motor H54` puts the catalog's Cesaroni H54 in its motor mount
instead:

<!-- cli: example `hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54
pods-none (pods-none.ork)
configuration 1 of 1: [H128W-0] with --motor H54
a simulated flight, not a measurement

static margin         2.63 calibers on the pad, 2.68 calibers off the rail; least in flight 2.68 calibers, at 0.15 s, before apogee
CG and CP             0.480 m (18.9 in) and 0.641 m (25.2 in) aft of the nose tip, off the rail; the CG from the parts as the file draws them
apogee                846.1 m (2776 ft) above the site at 11.21 s
apogee, 50% range     789.7 to 902.0 m (2590 to 2960 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     733.0 to 1016.2 m (2404 to 3334 ft); such a range held the logged apogee on 50 of 60 flights
rail exit speed       21.3 m/s (69 ft/s)
delay                 apogee 7.71 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end (#1813), with the charges held
vertical descent      no recovery device opened, so the fall is not a prediction

motor: 1 × 168H54-10A (from the bundled catalog, as of October 28, 2026) in `Motor mount`, lit at launch
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of vertical rail above its aft end, in calm air
note: the file has no recovery device, so the rocket falls from apogee on its airframe alone. The aerodynamics hold only at small angles of attack. Its landing time, speed and place, and any peak it sets in the fall, are not a prediction
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: apogee's ranges, issue #1814: the counts of logged flights such a range held treat the 60 flights as independent, but flights of one design or one owner share their errors, so how often such a range holds is known less closely than the count reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen to 65.2% to 94.4% if the flights count as 30 independent ones
warning: apogee's ranges, issue #1815: the motors' burn time is scattered by 9.2%, the low end of the 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the ranges may read a little narrow; the apogee moves little with burn time at a fixed impulse, so they would widen only a little
warning: apogee's ranges, issue #1878: the mass without motors is scattered by 10.75%, from the quartiles of 24 rockets' design-file and as-built masses. A re-check of 23 gives 10.4% the same way, but a standard deviation of 13.6%. Of the masses drawn, 90% lie within 17.7% of the file's, but only 18 of the 23 rockets did, and 4 of the other 5 were heavier. So on this count the ranges may read narrow, mostly at the low edge
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. This flight reaches Mach 0.53 at 2.3 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high on a full-scale base: 0.024 at Mach 0.71, 0.035 at 0.82. So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.53 at 2.3 s
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee then reads low, the side that flatters a waiver. From below it the apogee reads high if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift reads too near nominal, by 14 m to 76 m, the side that flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high, the safe side for a waiver
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.53 at 2.3 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.53 at 2.3 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

event                   time                 height                    speed
liftoff               0.00 s      0.3 m      (1 ft)     0.0 m/s     (0 ft/s)
rail exit             0.15 s      1.8 m      (6 ft)    21.3 m/s    (69 ft/s)
burnout               3.50 s    466.0 m   (1529 ft)   136.3 m/s   (447 ft/s)
apogee               11.21 s    846.1 m   (2776 ft)     0.1 m/s     (0 ft/s)
ground hit           29.71 s      0.0 m      (0 ft)    65.9 m/s   (217 ft/s)
(heights are the center of gravity's above the site; speeds are over the ground, and a deployment's
airspeed through the air)

top speed             178.3 m/s (585 ft/s) at 2.31 s
top Mach number       0.526
landing               17.4 m (57 ft) from the pad at 29.71 s, at 65.9 m/s (217 ft/s): with no recovery device opened soon after apogee, not a prediction

How far to trust it. Simulated from the design file, not measured. Against 60 logged flights of
fliers' own designs, the simulated apogee averaged 8.0% above the logged one. HPR Sim flew each in
its day's air from ERA5, a weather reanalysis, and each logged apogee is the height climbed in it.
The simulated apogee was within 10% on 31 and read low on 15, by at most 20%. On a separate set, 12
public logged flights, it read low on 7, the lowest by 29.2%. The apogee's ranges are from this
flight flown many times more with the mass without motors, the drag, the motors' impulse and burn
time and the rail's angles scattered, as for a rocket known only by its design file. On those 60
flights such a 90% range held the logged apogee on 50 and such a 50% range on 18, too few for a 50%
range; in most misses the logged apogee fell below its range. This flight was flown in the standard
atmosphere. On a day warmer than it at the site, the rocket can climb higher than this apogee;
--weather flies the day's air. Plan a waiver or a field's ceiling with room above this apogee; the
altimeter's reading is the one to log, and the range safety officer decides.
More: https://hpr.fusionspace.co/accuracy.html
```

<!-- cli: end -->

What each part says:

| lines | what they say |
|---|---|
| the first two | the rocket's name and its file; the [configuration](glossary.md#configuration) flown, by its number in the file and its name ([below](#the-motor-and-the-configuration)). `[H128W-0]` is the file's unnamed configuration, called by the motor it holds, and `with --motor H54` says the H54 flew in its place. The file's other configurations follow, each with why it doesn't fly as read, if it doesn't |
| `a simulated flight, not a measurement` | that every figure below comes from a model of the flight, not from a measurement |
| `static margin` | the [static margin](glossary.md#stability-margin) in [calibers](glossary.md#caliber), at Mach 0: on the pad with every motor loaded (`pad_stability` in the JSON), as the rocket leaves the rail, and its least value from there to apogee. Each is the weakest direction's, where the air crossing a fin set of one or two fins from the side gives the least; the JSON's `roll_rad` gives that direction ([Flight metrics](physics/metrics.md#stability-margins)). Each is rounded down to the hundredth, so one just short of a round number never prints as meeting it. Where a caliber isn't the widest body's diameter, as a design can count it in its nose's base or a diameter it gives, the line names it, and the JSON's `design.reference` gives both ([Check stability](stability-for-certification.md#read-the-margin)) |
| `flight margin` | the least margin at the flight's own Mach number from the rail exit to apogee, and when: printed only where it reads lower than the static margin's least, or where the static margin has none. A sustainer lit fast can print one; the flight above doesn't ([Unstable at its own speed](physics/metrics.md#unstable-at-its-own-speed)). `min_flight_margin_cal` in the JSON, which always gives it |
| `CG and CP` | the stations the margin off the rail comes from: the [center of gravity](glossary.md#center-of-gravity-cg) and the [center of pressure](glossary.md#center-of-pressure-cp), each in meters and inches aft of the nose tip, as the rocket leaves the rail. The margin is their distance apart over the reference diameter. The JSON gives them as `cg_station_m` and `cp_station_m`. Then where the center of gravity comes from: the parts as the file draws them, or a center of gravity the file states for each stage (an [override](glossary.md#override)), which is a measurement if you entered one, with the motor's added (`design.center_of_gravity` in the JSON) |
| `apogee` | the [apogee](glossary.md#apogee): the height of the center of gravity above the site, and when |
| `apogee, 50% range`, `apogee, 90% range` | between which heights the apogee fell in half, and in nine tenths, of 1,000 more flights with the inputs scattered, and on how many logged flights such a range held the logged apogee ([the apogee's ranges](#the-apogees-ranges)) |
| `rail exit speed` | the speed at [rail exit](glossary.md#rail-exit-and-rail-exit-velocity), rounded down in both units, so 49.51 ft/s prints as 49, never as meeting a 50 ft/s guideline. The events table's `rail exit` row rounds it the same way |
| `with one guide left` | the speed as the guide ahead of the last one leaves the rail, rounded down as the line above is. It is an earlier instant than the line above's, so a rocket still speeding up is slower there, and it is the one the International Rocket Engineering Competition's minimum counts ([rail exit speed](stability-for-certification.md#rail-exit-speed)). It prints for a design with two or more guides at different stations, unless `--no-tip-off` is given |
| `delay` | the coast, from burnout to apogee, in the flight flown with no charge firing, so an early charge doesn't cut it short. Then the delay the design sets, if any, and, for one motor lit at launch, how far before or after that apogee its charge fires, and how far the delay may fire short or long by NFPA 1125, with the vertical speed and the airspeed at either end where the simulator predicts them, rounded up in both units, since a deployment speed that reads low flatters the harness and the canopy ([Choose the delay](pick-a-motor.md#choose-the-delay)). `--motor` sets no delay without `--delay`, so the example shows the coast alone; one with a delay follows the table |
| `vertical descent` | the vertical speed under each set of open parachutes or streamers, when the next one opens and at landing, without the wind's drift, rounded up in both units, as are the landing's speed and the events table's `ground hit`, `charge` and `deployment` rows, the deployments' airspeeds and the `top speed` line: a top speed that reads low flatters a fin's flutter margin ([issue #2041](https://github.com/nrdptel/fusionspace-eridanus/issues/2041)). It rests on the drag area the file gives each device ([the landing](#the-landing), where an example shows it). With none open, it says so and gives no speed |
| `motor: ...` | the motor, how many of it fly (a [cluster](glossary.md#cluster)'s tubes and a [pod](glossary.md#pod) set's pods each carry one), and the motor mount it sits in, by name |
| `recovery: ...` | each parachute or streamer the file flies: its name, its event and delay, its drag area, and when it opened, such as ``recovery: `Drogue parachute` at apogee, 0.133 m² of drag area, opened at 9.12 s`` (`recovery` in the JSON, [below](#the-landing)); the example's file has none |
| `launched at ...` | the site, the rail and the wind, [below](#the-launch) |
| `note:` | what the flight leaves out of the design, and which numbers that spoils: a motor's ejection charge that nothing is set to, say ([a motor's charge set to nothing](physics/recovery.md#a-motors-charge-set-to-nothing)), or a device set above the apogee of the part that carries it ([a height above the apogee](physics/recovery.md#from-an-openrocket-file)) |
| `warning:` | what the simulator's `.ork` or motor-file reader accepted with a caveat, such as a part it left out, and what the [design's checks](physics/design.md#checks) found unusual but buildable, each in a sentence naming the parts; the same words about several parts of one name are printed once, with a count such as `(×2)` |
| `warning: profile.json, ...` | with `--weather`, a warning about the profile, named by its file: the flight rose past the profile's highest level, how high and how far past, and that the top level's wind was held there; or how many of the 1,000 scattered flights behind the apogee's ranges rose past it, and the highest; or the site lies more than 100 km (62 mi) from where the profile was measured; and, on every flight in a profile, that it keeps no time, so nothing checks it against the launch's ([issue #1263](https://github.com/nrdptel/fusionspace-eridanus/issues/1263); [what the profile leaves out](#what-the-profile-leaves-out)). Like every `warning:`, it changes no number and doesn't stop the run. In the JSON it is in `warnings`, its `at` the profile's file name |
| `warning: apogee's ranges, issue #N:` | a known issue the [apogee's ranges](#the-apogees-ranges) and their counts meet, printed wherever the ranges are: #1814, the counts treat the logged flights as independent; #1815, the burn time's spread is at its low end; #1878, the mass's spread is from its source's first reading. In the JSON each is in `apogee_spread.issues` |
| `warning: unstable:` | the rocket is unstable while a motor burns, before apogee or the first deployment, and the `apogee` figure says it is not a prediction ([Flight metrics: unstable under power](physics/metrics.md#unstable-under-power)). Either the static margin, or the margin at the flight's own Mach number, falls below zero; or, with no static margin to give, the pitching moment's slope $C_{m\alpha}$ is above zero. A `help:` line links that page. In the JSON, `flags` lists `unstable_under_power`, its `peak` the least margin in calibers (the summary's `min_powered_static_margin_cal` or `min_powered_flight_margin_cal`), or `unstable_without_margin`, its `peak` the largest $C_{m\alpha}$ per radian (`max_powered_moment_slope_per_rad`) |
| `warning: envelope:` | a flag of the [operating envelope](VALIDATION.md#operating-envelope): the flight went faster than any public flight the simulator has been compared with a reference on (currently Mach 1.146, rounded down; it rises as references are added), past the core band (Mach 2.5) or the envelope (Mach 3.5), or flew above 15° angle of attack while the air was strong enough to matter. Each says when, and a `help:` line links the page. A flag changes no number. In the JSON, `flags` lists them, each with its `flag`, the `peak` that raised it (its `value`, a Mach number or an angle in radians, with its `time_s` and height, as every peak has) and its `message` |
| `warning: drag, issue #N:`, `warning: stability, issue #N:`, `warning: flight, issue #N:` | a known error in the drag (#18, #67, #68, #69, #70, #72, #73, #222, #228, #706, #858, #864, #870, #913, #1513, #1514, #1572 or #1984), in a separated part's drag or flight (#179, #354 or #666, [when they warn](VALIDATION.md#the-separated-parts-warnings)), in the stability margin (#64, #87, #120, #121, #172, #325, #326, #672, #679, #680, #681, #730, #1020, #1198, #1290 or #1777), in the flight's path (#8, #106, #213, #219, #1424 or #1432, [when they warn](VALIDATION.md#the-flight-path-warnings); #670, #1236 or #1538, [these](VALIDATION.md#the-late-split-and-off-rail-warnings); #595 or #890, [the weather's](VALIDATION.md#the-weather-warnings)), in the rail exit speed (#1201, [when it warns](VALIDATION.md#the-rail-warnings)), in the descent and thrust (#741, #756, #1038, #1165, #1264 or #2073, [when they warn](physics/recovery.md#its-warnings)) or the top Mach number ([#1019](VALIDATION.md#the-top-mach-warning)) the flight meets ([conditions](VALIDATION.md#operating-envelope)) |
| the events | each [event](glossary.md#event)'s time, the height of the [center of gravity](glossary.md#center-of-gravity-cg) above the launch site, and the speed over the ground; the height at liftoff isn't zero, as the rocket stands on the rail. A deployment's row adds its airspeed, the speed through the air that sets the device's opening load: in a wind it differs from the speed over the ground. The JSON gives every event's `airspeed_m_s`, and the summary's `max_deployment_airspeed_m_s` the top one |
| the last figures | the top speed and [Mach number](glossary.md#mach-number), both rounded up, and the landing |

Each known issue's `warning:` line says which way its numbers lean, and one `help:` line after them
gives the issues' address, where `<number>` is the issue's. Three more flight warnings concern
how the rocket turns about itself: #1033 and #1348 on canted fins, whose spin reads low below
Mach 1.5, and #1521 on every flight where the Earth turns
([the roll damping's and the Earth's rate's](VALIDATION.md#the-roll-and-earth-rate-warnings)).
Four flight warnings concern the flight's path: #2124, a motor lit while falling with no apogee before it;
#2134 and #2135, a built rocket's center of gravity off its axis and a tilted rail's guide play;
and #2137, the pitch damping. Two warnings concern the descent: #1813, a charge on a motor's delay (flight),
and #2133, a drogue still open beside a main (drag). Four stability warnings concern the margin faster than sound:
#2127, a flare the supersonic method doesn't take; #2169, another body shape it has no rule for,
such as a widening transition leading the body; #2139, the method's center of pressure; and
#2140, a pointed tip near its sonic angle.
A flight on a drag table of your own
prints no drag warning except a separated part's (#179 and #354) and the descent's (#741, #756, #1038 and #1165), and keeps the stability and flight warnings. `hpr` takes no normal-force table; a flight
on one, from the Rust library's `FlightBuilder::normal_force_table`, prints #672 in place of HPR
Sim's own stability warnings ([the stability warnings](VALIDATION.md#the-stability-warnings)).

OpenRocket's example *A simple model rocket*, with its C6-5, prints this `delay` line:
`apogee 5.91 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end
(#1813), with the charges held; the motor's delay is 5 s; its charge fires
0.91 s before apogee; the delay may fire 1.5 s short or long by NFPA 1125's tolerance for
certification firings (flown delays leave it, most often early, #1830): climbing at 25.2 m/s
(83 ft/s) with an airspeed of 25.2 m/s (83 ft/s) to falling at 5.8 m/s (19 ft/s) with an
airspeed of 5.8 m/s (19 ft/s)`.

In the JSON, `issues` lists the drag, stability and flight warnings, each with its `issue` number, its `kind` (`drag`, `stability` or `flight`), `url`, the flight's `max_mach` peak, the `parts` that meet it (their ids; none for #8, #18, #68, #121, #172, #179, #219, #354, #595, #670, #890, #913, #1019, #1198, #1290, #1513, #1521 or #1538; for #1236 the mounts of the motors lit late, for #1033 and #1348 the canted fin sets) and its `message`. The JSON's `summary` holds what the warnings after a split, a late ignition and the rail read ([when they warn](VALIDATION.md#the-late-split-and-off-rail-warnings)), which the readout doesn't print: `late_ignitions` and `max_height_after_late_ignition_m` (the top of a climb after a late ignition, which #1236's message gives), `min_sustainer_static_margin_cal` and `max_sustainer_moment_slope_per_rad` (#670), and `max_angle_of_attack_off_rail_rad` (#1538, in radians).

Where two issues hold on the same condition, one warning's `message` names both and its `issue`
keeps the one number: #18's names #585 and #782, #69's names #484, #858's names #614, #68's
names #635 and #709, #706's names #616, #1514's names #622, #1513's names #678 and #219's
names #668. #913's names
#633 and #667 on a flight whose motor burned.

The text names configurations and parts by their names, in backticks, not by the long ids an
OpenRocket file gives them. A part with no name is called by its id. `--json` prints the same flight
as data, with the ids beside the names. The fields are each configuration's `id`, `name` and `label`
(what the text calls it), and each motor's `mount` and `mount_name`.

**A missing motor is fetched, then kept: it flies offline from the cache.** A `.ork` file names its
motor but rarely carries its [thrust curve](glossary.md#thrust-curve). The simulator's catalog
holds ThrustCurve.org's 1,004 solid motors, but a newer motor, or one ThrustCurve.org lists without
a curve file, isn't in it. When the file embeds no curve and the catalog lacks the motor, `hpr sim`
fetches it. It finds the motor on [ThrustCurve.org](glossary.md#thrustcurveorg) by the file's manufacturer
and designation, keeps it in the simulator's cache, and flies it. A note names the curve file, who
measured it and its license ([Motors from ThrustCurve.org](#motors-from-thrustcurveorg)).

For the motors of OpenRocket's own example designs, HPR Sim takes the ThrustCurve file that holds
OpenRocket's curve. For any other motor the curve may not be the one OpenRocket flies. No such
flight has been compared with OpenRocket's own curve yet. With `--offline`, or no network, and no
copy in the cache, `hpr sim` refuses and names the command that fetches it. Here the test rocket's
motor is an invented one, which no catalog holds (abridged):

```text
$ hpr sim validation/fixtures/ork/guides/no-curve.ork --offline
error: configuration [Z9-INVENTED] can't be flown as the file has it. No thrust curve for Z9-INVENTED: no embedded curve […]. Invented Z9-INVENTED is not in HPR Sim's cache of ThrustCurve.org, and the run is offline
help: with a network connection, `hpr motors fetch --manufacturer Invented Z9-INVENTED` fetches it into the cache
help: give a motor with --motor
```

Run that command once with a network connection, or fly the design once while online, and it
flies offline after. Or give a motor file you have: `hpr sim my-rocket.ork --motor my-motor.eng`.

#### The apogee's ranges

One apogee is a guess with nothing to say how good it is. So `hpr sim` flies the same flight
1,000 times more and prints two ranges under the apogee. Each of those flights draws six inputs
afresh ([dispersion](glossary.md#dispersion)): the mass without motors, the drag, the motors'
impulse and burn time, and the rail's two angles. The spreads are the ones for a rocket known
only by its design file. The Monte Carlo guide lists them, and links the report that names each
one's source
([A set that has been counted against real flights](monte-carlo.md#a-set-that-has-been-counted-against-real-flights)).

> **How far to trust it.** Simulated, and checked against 60 [logged flights](glossary.md#flight-log)
> of fliers' own designs. Each was flown as a run of 1,000 flights on these same spreads, and
> its logged apogee was placed against the run's two ranges. The 90% range held it on 50 of
> the 60: the logged apogee fell inside. The 50% range held it on 18, so it holds fewer flights
> than its name says. In most misses the logged apogee fell below its range. The spread is the
> inputs' scatter alone, not the model's error. Plan a waiver with room above the apogee; the
> RSO decides
> ([how often the ranges hold](accuracy.md#how-often-the-apogee-ranges-hold-the-logs)).

The test rocket above prints these two lines:

```text
apogee, 50% range     789.7 to 902.0 m (2590 to 2960 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     733.0 to 1016.2 m (2404 to 3334 ft); such a range held the logged apogee on 50 of 60 flights
```

- **The 50% range** runs from the 25% point to the 75% point
  ([percentiles](glossary.md#percentile)) of the 1,000 apogees: half of them lie inside. **The 90% range** runs from their 5%
  point to their 95% point.
- **The count** is what keeps a level honest. "90%" is the share of the scattered flights
  inside the range. Were the spreads and the model right, it would be the share of real flights
  too. That share was counted, and it is 50 of 60. Sixty flights can't pin it closely: its 95%
  bounds put that share between 71% and 92%, so the share isn't shown to be wrong. But the range
  sits too high. A right 90% range has 3 logs in 60 below it and 3 above, and this one had 9 below
  and 1 above. So don't count on its low edge as a height your rocket beats 19 times in 20. Seven of
  those 9 are among the 19 flights whose charge fired or whose parts separated before apogee; the
  other 41 had 2. For the 50% range the log fell below in 31 and above in 11, where a right one has
  15 each. No range is printed without its count.
- **The edges are rounded outward,** the low one down and the high one up. A printed range is
  never narrower than the range found.

Three known issues bear on the ranges. Beside them on the screen a `warning: apogee's ranges, issue
#N:` line names each, with which way it leans, and `--json` lists them. The plot's band doesn't:

- [#1814](https://github.com/nrdptel/fusionspace-eridanus/issues/1814): the count's bounds treat
  the 60 flights as independent. Flights of one design or one owner share their errors, so the
  share a range holds is known less closely than those bounds say.
- [#1815](https://github.com/nrdptel/fusionspace-eridanus/issues/1815): the burn time is
  scattered at the low end of how far a flown motor's burn can differ from its file's, so the
  ranges may read a little narrow.
- [#1878](https://github.com/nrdptel/fusionspace-eridanus/issues/1878): the mass's spread is the
  first reading of
  [its source](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/as-built-mass-growth.md),
  taken from the quartiles. A re-check gives a little less the same way. But quartiles say nothing
  of the rockets furthest from their files. And the draws are centered on the file's mass, though
  most rockets came out heavier. Only 18 of the 23 re-checked rockets lie in the range that holds
  90% of the masses drawn, where about 21 should. Of the other 5, 4 are heavier. So on this count
  the ranges may read narrow, mostly at the low edge.

The count's own flights differed from yours. Each rocket flew with nothing deployed, in the air
and wind of its day, and its apogee was taken as the height its center of mass climbed. Yours is
the flight you asked for, flown with its recovery, its air and its wind as you gave them. Only
the six inputs are scattered. Your flight may have a charge set to fire before apogee, or fly calm
air on a windy day or standard air on a warm one. Your ranges then carry that error.
The simulated flights in the count had none of these, though 19 of the logged ones deployed early.

A rocket of several stages has each stage's mass scattered on its own. So the standard deviation of
its whole mass is less than 10.75%, and for two equal stages that standard deviation is 7.6%. The impulse and burn time of the motor in each mount are drawn on their own too. If the
stages' errors go together, its ranges are too narrow, and a note says they may be.

`hpr mc` flies the same 1,000 flights when it's given the six spreads and `--runs 1000`, on its
default seed, 0. When every one of them reaches an apogee, none is unstable under power and none lights a motor
after its apogee, its `5%` and `95%` apogees are the 90% range's edges, before rounding. When some
reach no apogee, its `5%, at worst` and `95%, at worst` are (the next paragraph). `hpr mc` rounds to the nearest tenth of a meter and the nearest foot, where
`hpr sim` rounds outward. So a printed edge can differ by a tenth of a meter or a foot. With
`--json` both give the edges unrounded, alike to twelve digits. Use `hpr mc` to see the
landing's spread, or to scatter by figures of your own. No count covers a run on other spreads.

**A scattered flight can reach no apogee.** A rocket heavy for its motor may not leave the pad
in some of the 1,000. A flight can also stop with an error, as where a booster still burns at a split
the file times in seconds. Such a flight has no height to rank, so each range counts it beyond both of
its ends. Each end of a range is then as far out as those flights could have put it: a range
never looks tighter because flights went missing. The counts of logged flights beside the
ranges were made on runs with no such flight, and a wider range holds a log at least as often.
A line under the ranges says how many such flights there were, here `N`:

```text
apogee's ranges       N of the 1000 scattered flights failed or reached no apogee; each is counted beyond both ends of a range, so each end is as far out as those flights could have put it
```

`hpr mc` gives the same two edges as its `5%, at worst` and `95%, at worst` rows, rounded to
the nearest. It
counts a flight that stopped with an error as failed, and says how many never left the rail. Under
its table it says how many of the flights had an apogee.

**Two more kinds of scattered flight have an apogee no range can rank.** Each is counted beyond both
ends too, and the line under the ranges says how many there were of each:

- **A flight unstable under power.** `hpr sim` marks such an apogee `not a prediction` on your own
  flight, and it is none on a scattered one either. A rocket with a small margin can fly stable as
  drawn and be unstable in many of the 1,000. The mass drawn moves its center of gravity.
- **A flight that lit a motor after its apogee.** Its apogee is its first peak, and it can climb past
  that.

The counts of logged flights beside the ranges ranked any such flight by the height it reached, and
how many there were wasn't kept.

`hpr mc` ranks both kinds by the apogee they reached, so on such a rocket its edges lie closer in than
`hpr sim`'s. Its flags count the unstable ones.

The two commands also differ on a flight that fails after its apogee. `hpr mc` flies each flight to
the ground, and counts a flight that stops with an error on its way down as failed. `hpr sim` stops
each scattered flight at its apogee, unless a motor is still to light, so it ranks that flight by the
apogee it reached. `hpr sim`'s range is then the narrower, and `hpr mc`'s "at worst" edges lie farther
out. `hpr sim` still flies your own flight to the ground, and refuses it with the reason if it fails
there. [The decision record on stopping at the
apogee](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0391-the-ranges-scattered-flights-stop-at-their-apogee.md)
sets it out.

**When there are no ranges,** one line under the apogee says why. It starts
`apogee's ranges       not given:`.

- `--no-spread` leaves the 1,000 flights out. Use it where `hpr sim` runs many times, as in a
  script. Each of the 1,000 stops at its apogee (one that comes apart on its way up is flown
  on), so the ranges cost less than 1,000 whole flights do: on an Apple M5 they added about 0.1
  to 0.6 s on the three designs timed in
  [Performance](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/perf.md).
- An apogee marked `not a prediction`, for a rocket unstable under power, gets no ranges either.
  Nor does a flight that lights a motor after its apogee, which is then only its first peak.
- More than about 1 scattered flight in 20 may be counted beyond both ends. An edge of the 90% range
  then falls on such a flight and has no value. Neither range is given, and the line gives the counts.
  A scattered flight still climbing at its limit of integrator steps is stopped and counted with
  them. The limit is 50,000 steps. A design of more than 20 parts and motors gets fewer: 1,000,000
  divided by their number, as each step works out every part and every motor.
- If your own flight takes more steps than that limit to its apogee, the 1,000 aren't flown,
  as they would hold the command for minutes and give no range. Look for a wrong
  number in the design or the weather profile, or a thrust curve of thousands of points.
- A design that flies more than 256 parts and motors gets no ranges. A part in a pod set or
  a clustered tube counts once for each copy. The largest `.ork` design at hand counts 72.
- If the scattered flights can't be set up or ranked, the line gives the reason.

A flight that itself reaches no apogee prints no apogee line, and so no line for the ranges.
With `--json`, `apogee_spread_not_given` says so, and with `--plot` the caption does.

On a terminal, when the 1,000 flights take more than a moment, a progress line shows on standard
error, as `hpr mc` draws it.

In the JSON, `apogee_spread` holds the run: its `runs` and `seed`, the counts `without_apogee`,
`unstable` and `motor_lit_after_apogee` of the flights beyond both ends,
the apogees' `median_m`, the two `ranges`, and `dispersion`, the standard deviation of every
input `hpr mc` can scatter: the six above and zero for the rest. Each range has its `level`, its
edges `low_m` and `high_m` as found, and the count as `logs_held` of `logs`. Its `issues` holds
the three known issues above, each with its `issue` number, `message` and `url`, and is empty
with no ranges. With no ranges, `apogee_spread_not_given` holds the reason.

#### The landing

**A `.ork` file's parachutes and streamers fly, as OpenRocket flies them.** So do those of a `.hpr`
or `.hprz` converted from a `.ork`. `hpr sim` flies them through
[`hpr::ork::recovery`](api/hpr/ork/fn.recovery.html), so its numbers are the library's. Each opens
fully at once, the file's delay after its event. The rocket then comes down under the open devices'
drag alone.

The landing speed is within 0.03% of OpenRocket's on 50 of its 53 example flights, and within 0.2%
on all 53 ([Recovery](physics/recovery.md#from-an-openrocket-file)). Those flights are in calm air.
They check how fast and how long the rocket comes down, not where wind drifts it.

When the first device opens no more than 1 s after apogee, the landing is no longer marked "not a
prediction". Nor is a peak set once a device is open.

A later first opening, such as a main alone at 150 m (492 ft), keeps the mark. It stays on the
landing and on any peak in the fall before the opening. A note says how long the rocket fell first.
Where and how fast the device opens come from that fall, on the airframe alone, as below.

The JSON's `recovery` list gives each device's `name` and `body`, the part that carries it
([below](#separation)). It also gives `opens_at` (`apogee`, `altitude`, `ejection`, `launch` or
`separation`), `height_above_ground_m`, `delay_s`, `drag_area_m2` and `opened_s`.
`opened_airspeed_m_s` is how fast its part moved through the air as it opened, the speed the opening
load follows. A dropped part's parachute has no row in the events table, so its `recovery` line ends
with that speed, rounded up: `opened at 5.45 s, airspeed 63.2 m/s (208 ft/s)`.

A device the file sets to `never`, or to an ejection charge a plugged motor doesn't fire, opens
nothing. A note says so. One set to its stage's ejection charge, in a stage where no motor lights,
opens nothing too, as in OpenRocket. The note says "`Main` never opens: it opens at its stage's
ejection charge, and no motor of its stage lights". The other devices fly.

A device the simulator can't fly as written, such as one inside a part it doesn't read, is refused.
The rocket then flies with none, and a note says why.

This flies the repository's dual-deploy test rocket, a drogue at apogee and the main's opening at 150 m
(492 ft). It flies the catalog's H54 in place of its own motor. The H54 is a 29 mm (1.14 in)
motor in a 52.4 mm (2.06 in) bore, so a note says it flies with no adapter. The `vertical
descent` line gives the speed under the drogue as the main opens, then at landing. The note under
the landing line is about the airframe's own drag ([below](#the-airframes-own-drag)):

<!-- cli: example `hpr sim validation/fixtures/ork/loft-demo/demo-dual-deploy.ork --motor H54` -->

```text,wrap
$ hpr sim validation/fixtures/ork/loft-demo/demo-dual-deploy.ork --motor H54
Loft Demo 54mm — dual deploy (demo-dual-deploy.ork)
configuration 1 of 1: [K550W-P] with --motor H54
a simulated flight, not a measurement

static margin         6.17 calibers on the pad, 6.24 calibers off the rail; least in flight 6.24 calibers, at 0.27 s, before apogee
CG and CP             1.005 m (39.6 in) and 1.354 m (53.3 in) aft of the nose tip, off the rail; the CG from the parts as the file draws them
apogee                324.0 m (1063 ft) above the site at 9.12 s
apogee, 50% range     285.4 to 370.3 m (936 to 1215 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     239.1 to 441.9 m (784 to 1450 ft); such a range held the logged apogee on 50 of 60 flights
rail exit speed       11.2 m/s (36 ft/s)
delay                 apogee 5.62 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end (#1813), with the charges held
vertical descent      14.2 m/s (47 ft/s) at 150.0 m (492 ft) under `Drogue parachute`; 4.7 m/s (16 ft/s) at landing with `Main parachute` open too

motor: 1 × 168H54-10A (from the bundled catalog, as of October 28, 2026) in `Booster / motor bay`, lit at launch
recovery: `Main parachute` at 150 m (492 ft) on the way down, 1.052 m² of drag area, opened at 22.41 s
recovery: `Drogue parachute` at apogee, 0.133 m² of drag area, opened at 9.12 s
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of vertical rail above its aft end, in calm air
note: the 168H54-10A is 29.0 mm across, 23.4 mm narrower than the 52.4 mm bore of `Booster / motor bay`, and flies centered there with no adapter. An adapter's mass isn't included: it would move the apogee, up or down, and for an adapter aft of the center of gravity the margin reads high without it
note: the file's 2 recovery devices fly as OpenRocket flies them. Each opens fully at its event, with the file's drag coefficient or OpenRocket's own. Once one opens, the rocket descends as a point under the open devices' drag alone
note: the design's stored OpenRocket simulation of this configuration sets a launch HPR Sim doesn't fly. Its rod is 2 m (6.6 ft) long; this flight's rail is 1.5 m (4.9 ft). It flies a 3 m/s (7 mph) wind, direction not given; this flight flies calm air. --rail-length, --wind and --wind-from set them
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: apogee's ranges, issue #1814: the counts of logged flights such a range held treat the 60 flights as independent, but flights of one design or one owner share their errors, so how often such a range holds is known less closely than the count reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen to 65.2% to 94.4% if the flights count as 30 independent ones
warning: apogee's ranges, issue #1815: the motors' burn time is scattered by 9.2%, the low end of the 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the ranges may read a little narrow; the apogee moves little with burn time at a fixed impulse, so they would widen only a little
warning: apogee's ranges, issue #1878: the mass without motors is scattered by 10.75%, from the quartiles of 24 rockets' design-file and as-built masses. A re-check of 23 gives 10.4% the same way, but a standard deviation of 13.6%. Of the masses drawn, 90% lie within 17.7% of the file's, but only 18 of the 23 rockets did, and 4 of the other 5 were heavier. So on this count the ranges may read narrow, mostly at the low edge
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. This flight reaches Mach 0.19 at 2.7 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.19 at 2.7 s
warning: drag, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: drag, issue #2133: a device stays attached when a later one on its body opens, as a drogue beside a main. HPR Sim adds their whole drag areas. A research note estimates a drogue under an open main adds about 80% of its own drag, 50% to 90%. It reads that from a measured wake and 14 drogues seen in photos. So a typical design lands about 1% faster than flown, 0.5% to 2.7%. If the drogue adds nothing, it is 9.5% faster at a drogue with a fifth of the main's drag area. The descent rate and landing speed read low, the side that flatters. A harness that keeps the two canopies close loses more. No flight checks it
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee then reads low, the side that flatters a waiver. From below it the apogee reads high if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift reads too near nominal, by 14 m to 76 m, the side that flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high, the safe side for a waiver
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.19 at 2.7 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

event                   time                 height                    speed
liftoff               0.00 s      0.6 m      (2 ft)     0.0 m/s     (0 ft/s)
rail exit             0.27 s      2.1 m      (7 ft)    11.2 m/s    (36 ft/s)
burnout               3.50 s    163.1 m    (535 ft)    59.6 m/s   (196 ft/s)
apogee                9.12 s    324.0 m   (1063 ft)     0.0 m/s     (0 ft/s)
charge                9.12 s    324.0 m   (1063 ft)     0.1 m/s     (1 ft/s)
deployment            9.12 s    324.0 m   (1063 ft)     0.1 m/s     (1 ft/s), airspeed 0.1 m/s (1 ft/s)
charge               22.41 s    150.0 m    (492 ft)    14.2 m/s    (47 ft/s)
deployment           22.41 s    150.0 m    (492 ft)    14.2 m/s    (47 ft/s), airspeed 14.2 m/s (47 ft/s)
ground hit           53.94 s      0.0 m      (0 ft)     4.7 m/s    (16 ft/s)
(heights are the center of gravity's above the site; speeds are over the ground, and a deployment's
airspeed through the air)

top speed             65.9 m/s (217 ft/s) at 2.73 s
top Mach number       0.194
landing               0.4 m (1 ft) from the pad at 53.94 s, at 4.7 m/s (16 ft/s)
(the descent leaves out the airframe's own drag, so the fall reads fast and a wind's drift short.
Hanging level under `Drogue parachute` it could add 0.108 m² to the 0.133 m² open, and a steady fall
there would take 1.35 times as long. Flown with that drag added, the rocket lands 0.3 m (1 ft) from
the pad at 59.47 s. That landing can be nearer the pad than the one above, or farther. That is one
model's high end for the body, not a bound, and no logged descent has checked it:
https://hpr.fusionspace.co/physics/recovery.html#airframe-drag)

How far to trust it. Simulated from the design file, not measured. Against 60 logged flights of
fliers' own designs, the simulated apogee averaged 8.0% above the logged one. HPR Sim flew each in
its day's air from ERA5, a weather reanalysis, and each logged apogee is the height climbed in it.
The simulated apogee was within 10% on 31 and read low on 15, by at most 20%. On a separate set, 12
public logged flights, it read low on 7, the lowest by 29.2%. The apogee's ranges are from this
flight flown many times more with the mass without motors, the drag, the motors' impulse and burn
time and the rail's angles scattered, as for a rocket known only by its design file. On those 60
flights such a 90% range held the logged apogee on 50 and such a 50% range on 18, too few for a 50%
range; in most misses the logged apogee fell below its range. This flight was flown in the standard
atmosphere. On a day warmer than it at the site, the rocket can climb higher than this apogee;
--weather flies the day's air. Plan a waiver or a field's ceiling with room above this apogee; the
altimeter's reading is the one to log, and the range safety officer decides.
More: https://hpr.fusionspace.co/accuracy.html
```

<!-- cli: end -->

<a id="the-airframes-own-drag"></a>**The note under the landing line says which way the fall
and the drift err.** The descent leaves out the airframe's own drag, so the fall reads fast and a
wind's drift short. That is the side that flatters a field's size.

- `hpr sim` finds the part of the descent with the least drag area open. In the example that
  is the fall under the drogue.
- It takes the airframe hanging level there: a drag area of 1.2 times its length times its largest
  diameter. That drag area is a high end for the body, not a bound. A rocket that trails nose down
  adds much less, and fins across the air add more. The airframe is the vehicle that comes down:
  the whole rocket, or the sustainer if the rocket separates under power.
- A steady fall is one at the speed where the drag balances the weight. If a steady fall there
  would take at least 1.1 times as long with the airframe's drag added, it flies the flight again
  with that drag added. The drag is added from the first opening, or from apogee if that opening
  came on the way up. The note gives where that flight lands.

The second landing is this one model's high end for the body. No logged descent has checked it,
and the way the rocket really hangs can put the landing elsewhere. It can be the farther of
the two or the nearer: the example's rocket in a 6 m/s (20 ft/s) wind off a vertical rail lands
farther out with it, and off a rail leaning 10° in calm air it lands nearer. So plan a field
with room past both landings, and let the range safety officer decide. The example flies in
calm air off a vertical rail, so both landings are beside the pad, and the time is what moves.

No note doesn't mean the airframe's drag is in: below the 1.1 threshold a steady fall would take
under a tenth longer with it. In the JSON the note is `airframe_drag`:

- `side_area_m2`: the airframe's side area, its length times its largest diameter, in m².
- `drag_area_m2`: 1.2 times that.
- `under`: the device whose opening began the part of the descent with the least drag area open.
- `open_drag_area_m2`: the drag area open in that part.
- `descent_time_ratio`: how many times as long a steady fall there would take with the airframe's
  drag added as without it.
- `landing`: where the second flight lands.

It is `null` when no part of the descent reaches the 1.1 threshold, when the landing is not a
prediction, and when the flight didn't end on the ground as one vehicle under a device, as when
the rocket comes apart with nothing left to burn. Its `landing` is `null` if the second flight
fails or doesn't reach the ground.
[The recovery page](physics/recovery.md#airframe-drag) has the model, its sources and a table of
sizes.

**With no device open soon after apogee, the landing is not a prediction.** The rocket then falls
from apogee on its airframe alone, as the example's does. The simulator's aerodynamics hold only at
small [angles of attack](glossary.md#angle-of-attack), and a falling airframe turns far past them.
So where it lands, and how fast, are artifacts of the model. One test design glides tail-first far
from the pad in calm air (issue [#241](https://github.com/nrdptel/fusionspace-eridanus/issues/241)).

A top speed or Mach number set in the fall is an artifact too. A rocket that falls faster than it
climbed shows its top speed after apogee. `hpr sim` marks it "in the fall: not a prediction"
(`after_apogee` in the JSON). The ascent, up to apogee, is what to read.

#### Separation

**A `.ork` configuration whose [booster](glossary.md#booster) drops away under power flies. So does
one that drops several stages in turn, but a dropped stage's own flight is rough.** `hpr sim` reads
the staging from the file, as [`hpr::ork::separations`](api/hpr/ork/fn.separations.html) does, and
flies it with no `--motor`. A motor of your own can't be told when the stages separate, so with
`--motor` it is refused. Each parachute and streamer rides the part its stage is in
([`hpr::ork::separated_recovery`](api/hpr/ork/fn.separated_recovery.html)).

On both configurations of OpenRocket's *Two stage high power rocket*, the
[sustainer](glossary.md#sustainer)'s landing speed is +0.00% off OpenRocket's. Its flight time is
+0.32% and +0.73% off. On the first, its main opens 1.09 s before OpenRocket's. That's mostly
because its apogee is 1.79% lower and OpenRocket opens 8.9 m (29 ft) below the set height
([Staging](physics/staging.md#against-openrocket)).

After the split, each part flies as a point, with only its devices' drag. So the booster
[tumbles](glossary.md#tumble-recovery) from the split until its first own device opens. A sustainer
with no device tumbles from its apogee.

A real booster flies nose-first for a while. So its peak and landing are likely too low and too
close to the pad (issue [#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179)). A note
says so, and a map export draws no pin for it.

The sustainer, which keeps the nose, is part 0. The booster is part 1. Each device line names its
part (`on part 1`), and the booster's landing is printed as `landing, part 1`, marked rough. A
tumble the simulator adds counts as no recovery device for the landing's caveat. So a sustainer that
only tumbles lands with "not a prediction".

In the JSON, a device's `body` is `null` for the sustainer and the part's index otherwise. `added`
is true for a tumble the simulator added, and a tumble opened at the split has `opens_at`
`separation`. [The powered separation milestone](decisions-and-roadmap.md#m4-5g1) shipped this. The
[decision record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0159-a-powered-separation-in-hpr-sim.md)
says why each part needs a device.

The JSON's summary also gives each part's own [opening shock](glossary.md#opening-load) once it
flies apart from the rocket, in `body_max_descent_acceleration_m_s2`. Each entry has the part's
`body` number, the `value` in m/s², and its `time_s` and `height_above_ground_m`. A part with no
device of its own open has no entry. The value is the largest drag of that part's own open
devices over its own mass, so a booster's opening shock appears only in its own entry.

The flight's figure, `max_descent_acceleration_m_s2`, is the stack's while it is whole and then
the sustainer's. It never includes a dropped part. After a separation with no motor left to
burn, the sustainer flies on as part 0 and has an entry of its own as well, for its flight after
the split. The flight's figure counts that flight too, until an
[ejection](glossary.md#ejection) parts the sustainer; part 0's entry goes on past it.

A tumble counts as a device. So a booster that tumbles from a fast split reads the tumble's drag
there, which can be above its parachute's opening later. That drag is far outside the speeds the
tumble was fitted at, so it is no bound either way. A parachute that opens after such a tumble
likely reads low, because the tumble slows the part more than a real booster slows. Like the
flight's figure, a part's is not for sizing hardware
([how to read each part's figure](physics/recovery.md#the-opening-load)).

**Several separations fly too, one after another, from the tail forward.** At each split the stages
behind it drop away. The rest flies on as a new sustainer, which must still have a motor to burn.
The parts are numbered in the order they drop.

OpenRocket's *Three stage low power rocket* is one of the example designs OpenRocket ships. Its
booster is part 1 and its middle stage part 2, and the file names both `Booster stage`. On its first
configuration, an A8-5 above two B6-0s, the note says the stack comes apart under power 2 times.
Part 1, `Booster stage`, drops away at 0.857 s, and part 2, `Booster stage`, at 1.714 s. The
sustainer, part 0, flies on. The output then prints `landing, part 1` and `landing, part 2`, each marked rough like a booster's.

- **Against OpenRocket, on its own thrust curves.** All three configurations separate at
  OpenRocket's times. Their apogees and their largest speeds are within 2% of
  OpenRocket's ([Staging](physics/staging.md#several-separations)).
- **With the curves `hpr sim` fetches.** The file holds no curves, so `hpr sim` fetches them from
  ThrustCurve.org ([Motors from ThrustCurve.org](#motors-from-thrustcurveorg)), taking the files
  that hold OpenRocket's own curves. Its largest speeds are within 2% of OpenRocket's. The first
  configuration's largest speed reads 78.61 m/s (257.9 ft/s) against OpenRocket's 78.37 m/s
  (257.1 ft/s). With the file's parachutes, its apogees are within 2% of OpenRocket's own record,
  which opens them too. They're within 3% of OpenRocket's flight with nothing deployed.
- **Not validated:** the dropped middle stage's own flight, like the booster's (issue
  [#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179))
  ([evidence row G13](evidence.md#g13)).

[The several separations milestone](decisions-and-roadmap.md#m4-5g2) shipped this. Its
[decision record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0160-several-powered-separations.md)
(several powered separations) has the numbers.

**Boosters strapped beside the core fly too**, on a rocket of one stage on the axis. They form a
[parallel stage](glossary.md#parallel-stage), which burns with the core and drops at its own
separation. On OpenRocket's *Parallel booster staging*, the boosters' E12s light with the core's
I115W at launch. The note begins "the stack comes apart under power at 2.440 s: part 1,
`Booster Set`, drops away". Boosters with no motor that lights stay on to the landing, as OpenRocket
flies them.

Both configurations' apogees are within 2% of OpenRocket's
([Staging: Boosters beside the core](physics/staging.md#boosters-beside-the-core)). The dropped
boosters' own flight is not validated, like a booster's ([evidence row G13](evidence.md#g13)). The
[parallel staging milestone](decisions-and-roadmap.md#m4-5m) shipped this. Its
[decision record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0171-a-parallel-stage-is-a-pod-set-that-separates.md)
says how a parallel stage is read and flown.

**A booster may drop with motors still burning, when the file separates it at its first burnout.** A
stage with motors in more than one mount burns out when its first motor does, as OpenRocket flies
it. It drops the rest still burning. The dropped part flies with no thrust, so a note names the
motors and the impulse its flight leaves out. Scattered flights draw each mount's burn time on its own.
So some of them can drop a burning motor where the flight as designed drops none. Another note says so
beside `hpr sim`'s ranges and in `hpr mc`.

The first configuration of OpenRocket's *Pods-\-powered with recovery deployment* is
`[C6-7; 2× A3-4, B6-0]`. That lists its motors by stage, sustainer first, the stages separated by
`;`. Its note begins with the time of the drop, "part 1 drops at 0.860 s with `A3`, `A3` still burning". The impulse it gives,
0.509 N·s, is the one the report's
[*Parts dropped still burning*](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/openrocket-flights.md#parts-dropped-still-burning)
section holds.

This sustainer is unstable, with a least margin of −4.21 calibers. OpenRocket's record flies it from
a 0.15 m (5.9 in) rod at 28.61° N with no wind. In those conditions, HPR Sim's sustainer turns over
at 2.04 s. From `hpr sim`'s defaults, a 1.5 m (4.9 ft) rail with no wind, it does not. So the apogee
printed assumes it stays upright, and why the two differ is not traced
([evidence row G17](evidence.md#g17)).

`hpr sim` warns that the rocket is unstable under power and marks that apogee as not a prediction
([Flight metrics: unstable under power](physics/metrics.md#unstable-under-power);
[#335](https://github.com/nrdptel/fusionspace-eridanus/issues/335)). The
[pods milestone](decisions-and-roadmap.md#m4-5n) shipped this
([Staging: A booster dropped still burning](physics/staging.md#a-booster-dropped-still-burning)).

**A payload dropped with nothing left to burn flies when its own parachute opens at the split.**
Some rockets drop a payload section at the booster's ejection charge, after the motor has burned
out, sometimes before apogee. From the split, each part flies as a point with only its own devices'
drag, as OpenRocket flies a descent. A payload with nothing open would coast as if in a vacuum. So
`hpr sim` flies the split only if the part that keeps the nose has its own device open by then.

A device set to `lowerstageseparation` opens at the split, its delay after. Otherwise the
configuration is refused with "the part that keeps the nose, would coast with no drag from the
separation at …". To fly it, set one of the payload's devices to open at the split. In OpenRocket,
that's its deployment event "Lower stage separation" with no delay.

The payload is part 0, and its apogee is the flight's. Its own events, such as its apogee and its
landing, follow the stack's in the events table. The note begins "the stack comes apart at 4.860 s
with nothing left to burn: part 1, `Booster`, drops away". A dropped part that climbs higher gets a
note, "part 1 peaks at … above the flight's apogee". It matters because a waiver's height is the
highest any part reaches.

On OpenRocket's *Deployable payload* and *ARC payload rocket*, all six configurations fly,
*Deployable payload*'s five only with `--accept-design-errors`. Its nose cone's shoulder is 23 mm
(0.91 in) across in the 21 mm (0.83 in) bore behind it
([shoulders](physics/design.md#surfaces-shoulders-and-the-exhaust)). Two of the six separate
before apogee. The payload's apogee is within 2% of OpenRocket's, and every
descent meets the targets. Each deployment is within 0.1 s of OpenRocket's or 2% of its time,
whichever is larger. The landing speed and flight time are within 5%
([Recovery](physics/recovery.md#from-an-openrocket-file)).

Each of the *Deployable payload*'s five configurations also flies with warnings. Two are for the
payload and the parachute, 25 mm (0.98 in) across in a 21 mm (0.83 in) bore, so they can't fit as
drawn. Their width sets only their own inertia
([a packed part wider than its bore](physics/design.md#a-packed-part-wider-than-its-bore)).

- **What the refusal avoids.** Coasting from the split with no drag, the *Deployable payload*'s C6-3
  payload would reach an apogee of 269 m (883 ft). That's 4.00% above OpenRocket's apogee of 258 m
  (846 ft) for the same payload flying on its own airframe, a difference taken from the two
  unrounded heights.
- **Not validated:** the booster's flight after the split, as above (issue
  [#179](https://github.com/nrdptel/fusionspace-eridanus/issues/179))
  ([evidence row G13](evidence.md#g13)). Nor is a real payload whose parachute opens late, which
  would land later and farther away. OpenRocket's record holds no such flight.
- **The figure and the exports stop at the split.** `--plot` and `--export` follow the stack, which
  ends where it comes apart. After that, each part's flight is in the events and landings only, and
  a note says so.

[The unpowered separation milestone](decisions-and-roadmap.md#m4-5g3) shipped this. Its
[decision record](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0165-an-unpowered-separation-in-hpr-sim.md)
(a separation with nothing left to burn) has the numbers.

#### The launch

Every flight starts from a rail, at a site, in the
[standard atmosphere](glossary.md#standard-atmosphere) unless `--weather` gives a profile or
`--temperature` or `--pressure` shifts it to the pad's air. Without
options, the site is at sea level at 0° N, 0° E, and the air is calm. The rail is vertical, 1.5 m (4.9 ft) long, and has no friction.
`hpr sim` doesn't fly the launch conditions an OpenRocket file stores with its simulations. Give
them with these options. Where the file's stored simulations set another site elevation, rod
length, rod tilt or heading, or wind than the flight, a note names both. It compares the
simulations of the configuration flown, or every one where none is of that configuration, at the
figures the note prints for the file's values. A direction the file doesn't give isn't compared,
and with `--weather` the wind isn't. The stored turbulence, atmosphere and site coordinates
aren't compared.

**Set `--elevation` for any real field.** The air thins with height, so the same rocket flies higher
from a high site. From an elevation of 1,400 m (4,593 ft), the rocket above climbs about 8% higher than from sea
level. Latitude changes gravity only a little: at 45° N its apogee moves by under 0.2%. Set
`--latitude` and `--longitude` too before exporting a map, which is drawn where you say the pad is.

| option | what it sets | default |
|---|---|---|
| `--latitude DEG` | the site's latitude, degrees north (south is negative) | 0 |
| `--longitude DEG` | the site's longitude, degrees east (west is negative) | 0 |
| `--elevation M` | the site's height above sea level, m | 0 |
| `--rail-length M` | the rail's length, from the rocket's aft end to the rail's top, m | 1.5 m (4.9 ft) |
| `--inclination DEG` | the rail's angle above the horizon, degrees: 90 is vertical | 90 |
| `--heading DEG` | the direction the rail leans toward, clockwise from true north, degrees (add the [declination](physics/magnetic.md) to a compass reading) | 0 |
| `--wind M_S` | a wind of this speed at every height, m/s | calm |
| `--wind-from DEG` | where the wind blows from, clockwise from true north, degrees: 270 is a west wind | 0 |
| `--weather FILE` | the air and winds of an [`hpr weather` profile](#the-profile-file), not with `--wind`, `--wind-from`, `--temperature` or `--pressure`; `--elevation` must lie within its levels | standard |
| `--temperature C` | the air's temperature at the pad, °C, as you measured it: the standard atmosphere is shifted to pass through it ([a hot or cold day](#a-hot-or-cold-day)); not with `--weather` | the standard's at `--elevation` |
| `--pressure HPA` | the air's pressure at the pad, hPa: the station's own, not one reduced to sea level as a weather report gives it; not with `--weather` | the standard's at `--elevation` |
| `--no-tip-off` | holds the rocket straight until its last rail guide leaves the rail, then frees it with no turning rate, to compare with a program that has no tip-off phase, such as OpenRocket | not given: a design with two or more rail guides tips off |

**A wind read at the field.** `--wind` is one speed at every height, and the launch line says so.
By day the wind aloft blows harder than at the ground, so a reading taken at the field and flown
this way puts the descent's drift, and the landing ellipse of `hpr mc`, short. Measured over open
land, a handheld reading near 2 m (6.6 ft) puts a dual-deploy descent's drift 34% to 51% short
from noon to 5 p.m., and 49% to 59% short from 9 to 10 a.m. A 10 m (33 ft) reading, as an airport
reports, puts it 22% to 37% short from noon to 5 p.m. Those are the measured sites' medians from
April to September, with 3 m/s (6.7 mph) or more at 10 m (33 ft); one hour's can be far off either
way. A note says so whenever `--wind` gives a wind. With only a
field reading, read the drift as short by about these shares. To fly the wind as it changes with
height, give a forecast's or a sounding's profile with `--weather`, which `hpr weather` writes
([Wind: a ground reading flown at every height](physics/wind.md#a-ground-reading-flown-at-every-height)).

**Tip-off.** A design with two or more rail guides (rail buttons or launch lugs) at different
stations turns about its last guide once the guide ahead of it has left the rail, pushed by
gravity and by a crosswind ([Tip-off](physics/flight.md#tip-off)). That is the default, and no
flight has checked it: the phase is held to another code's, in still air. On the real flights it
moves each apogee by under 1%. The landing point can move more. No real flight's landing point
is compared yet, but on RocketPy's thirteen example designs, leaving the phase out moves it by as
much as 3.765% of the apogee ([what leaving it out costs](physics/flight.md#what-leaving-tip-off-out-costs)). `--no-tip-off` flies
without it, to compare with OpenRocket or with an older result. `hpr mc` and `hpr compare` take
the option too, and the JSON output's `launch.tip_off` says which was flown.

OpenRocket measures its launch rod's angle from the vertical instead, so its 5° is 85 here. This
flies the same rocket from Spaceport America's field, on a rail leaning 5° into a west wind:

<!-- cli: example `hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --latitude 32.99 --longitude -106.97 --elevation 1400 --rail-length 3 --inclination 85 --heading 270 --wind 5 --wind-from 270`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --latitude 32.99 --longitude -106.97 --elevation 1400 --rail-length 3 --inclination 85 --heading 270 --wind 5 --wind-from 270
pods-none (pods-none.ork)
configuration 1 of 1: [H128W-0] with --motor H54
a simulated flight, not a measurement

static margin         2.63 calibers on the pad, 2.70 calibers off the rail; least in flight 2.70 calibers, at 0.21 s, before apogee
CG and CP             0.478 m (18.8 in) and 0.641 m (25.2 in) aft of the nose tip, off the rail; the CG from the parts as the file draws them
apogee                877.4 m (2879 ft) above the site at 11.48 s
apogee, 50% range     818.8 to 932.1 m (2686 to 3058 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     762.2 to 1045.9 m (2500 to 3432 ft); such a range held the logged apogee on 50 of 60 flights
rail exit speed       30.1 m/s (98 ft/s)
delay                 apogee 7.98 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end (#1813), with the charges held
vertical descent      no recovery device opened, so the fall is not a prediction

motor: 1 × 168H54-10A (from the bundled catalog, as of October 28, 2026) in `Motor mount`, lit at launch
launched at 32.99000° N, 106.97000° W, 1400 m (4593 ft) above sea level, from 3 m (9.8 ft) of rail above its aft end, 85° above the horizon, leaning toward 270° T, in a 5 m/s (11 mph) wind from 270° T, the same at every height
note: the file has no recovery device, so the rocket falls from apogee on its airframe alone. The aerodynamics hold only at small angles of attack. Its landing time, speed and place, and any peak it sets in the fall, are not a prediction
note: the wind is flown at one speed at every height, but by day it blows harder aloft than at the field. Measured over open land, a handheld reading near 2 m (6.6 ft) flown so puts a dual-deploy descent's drift 34% to 51% short from noon to 5 p.m. From 9 to 10 a.m. it is 49% to 59% short. A 10 m (33 ft) reading, as airports report, puts it 22% to 37% short from noon to 5 p.m. These are the sites' medians from April to September, with 3 m/s (7 mph) or more at 10 m (33 ft). --weather flies a forecast's or a sounding's winds by height, as hpr weather writes them
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: apogee's ranges, issue #1814: the counts of logged flights such a range held treat the 60 flights as independent, but flights of one design or one owner share their errors, so how often such a range holds is known less closely than the count reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen to 65.2% to 94.4% if the flights count as 30 independent ones
warning: apogee's ranges, issue #1815: the motors' burn time is scattered by 9.2%, the low end of the 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the ranges may read a little narrow; the apogee moves little with burn time at a fixed impulse, so they would widen only a little
warning: apogee's ranges, issue #1878: the mass without motors is scattered by 10.75%, from the quartiles of 24 rockets' design-file and as-built masses. A re-check of 23 gives 10.4% the same way, but a standard deviation of 13.6%. Of the masses drawn, 90% lie within 17.7% of the file's, but only 18 of the 23 rockets did, and 4 of the other 5 were heavier. So on this count the ranges may read narrow, mostly at the low edge
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. This flight reaches Mach 0.56 at 2.4 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high on a full-scale base: 0.024 at Mach 0.71, 0.035 at 0.82. So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.56 at 2.4 s
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee then reads low, the side that flatters a waiver. From below it the apogee reads high if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: flight, issue #1538: the rocket meets the air at 9.3° at 0.21 s, within 1 s of leaving the rail, as a crosswind turns it. HPR Sim's normal force at such angles is in question. On RocketPy's thirteen example designs, HPR Sim's is 1.23 to 2.71 times RocketPy's at 9.7° to 25.6°. A body alone measured at Mach 0.12 needs a quarter to a half of HPR Sim's body lift from 5° to 17°. Nothing measured on a whole hobby rocket says which is nearer, so how fast it weathercocks, its path and its drift may read high or low
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift reads too near nominal, by 14 m to 76 m, the side that flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high, the safe side for a waiver
warning: flight, issue #2135: the rocket leaves a tilted rail with no play in its guides and no motion of the launcher. In missile tests those set the turn off the rail, 0 to 3.5 times the turn from gravity's pivot alone. On rigid hobby clamps a sketch gives up to 0.4° and 1.0°/s more down range. So the turn off the rail reads low, and the landing point may lie farther from the pad than flown. A landing area drawn from it is too small, the side that flatters. A soft mount's share is unbounded
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.56 at 2.4 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.56 at 2.4 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

event                   time                 height                    speed
liftoff               0.00 s      0.3 m      (1 ft)     0.0 m/s     (0 ft/s)
rail exit             0.21 s      3.3 m     (11 ft)    30.1 m/s    (98 ft/s)
burnout               3.50 s    468.6 m   (1537 ft)   144.4 m/s   (474 ft/s)
apogee               11.48 s    877.4 m   (2879 ft)    11.3 m/s    (37 ft/s)
ground hit           28.71 s      0.0 m      (0 ft)    70.3 m/s   (231 ft/s)
(heights are the center of gravity's above the site; speeds are over the ground, and a deployment's
airspeed through the air)

top speed             184.4 m/s (605 ft/s) at 2.35 s
top Mach number       0.556
landing               310.4 m (1018 ft) from the pad at 28.71 s, at 70.3 m/s (231 ft/s): with no recovery device opened soon after apogee, not a prediction

How far to trust it. Simulated from the design file, not measured. Against 60 logged flights of
fliers' own designs, the simulated apogee averaged 8.0% above the logged one. HPR Sim flew each in
its day's air from ERA5, a weather reanalysis, and each logged apogee is the height climbed in it.
The simulated apogee was within 10% on 31 and read low on 15, by at most 20%. On a separate set, 12
public logged flights, it read low on 7, the lowest by 29.2%. The apogee's ranges are from this
flight flown many times more with the mass without motors, the drag, the motors' impulse and burn
time and the rail's angles scattered, as for a rocket known only by its design file. On those 60
flights such a 90% range held the logged apogee on 50 and such a 50% range on 18, too few for a 50%
range; in most misses the logged apogee fell below its range. This flight was flown in the standard
atmosphere. On a day warmer than it at the site, the rocket can climb higher than this apogee;
--weather flies the day's air. Plan a waiver or a field's ceiling with room above this apogee; the
altimeter's reading is the one to log, and the range safety officer decides.
More: https://hpr.fusionspace.co/accuracy.html
```

<!-- cli: end -->

In this flight the rocket climbs about 4% higher than in the first example, at sea level, though
the altitude alone adds 8%. The rocket turns into the wind as it climbs, and the rail already leans
that way. So its climb tips away from the vertical. The wind does most of it.

#### A hot or cold day

`--temperature` and `--pressure` fly the pad's own air in place of the standard atmosphere's mild
day. Above the pad that air still cools as the standard's does, 6.5 °C a kilometer (3.6 °F per
1,000 ft). Balloon soundings on hot afternoons find it a little thinner than the day's air. By
inference, that leans the apogee slightly high, the safe side for a waiver's ceiling. No sounding
has checked it on a cold or mild day, under a morning's [inversion](glossary.md#inversion), or high
above the field.

The [standard atmosphere](glossary.md#standard-atmosphere) is a mild day: at a 1,400 m
(4,593 ft) field it puts 5.9 °C (43 °F) and 856 hPa. On a hotter day at the same pressure the air
is thinner, so the rocket meets less drag and climbs higher than a run in standard air says. A
colder day does the opposite: its denser air holds the rocket lower.

`--temperature` gives the pad's air, in °C, and `--pressure` its pressure, in hPa. HPR Sim then
flies the 1976 standard shifted to pass through them
([`Ussa76::anchored`](physics/atmosphere.md#offsets-and-launch-site-conditions)). If you give only
one, the other is the standard's value at `--elevation`. Give the station's own pressure, as a
barometer at the field reads it, not one reduced to sea level as a weather report gives it.

A pressure more than 15% off the standard's at `--elevation` is refused. That catches a report's
1,013 hPa only at a field above about 1,160 m (3,810 ft). At 1,400 m (4,593 ft), the two differ by
18%: 1,013 hPa against the standard's 856 hPa. Lower down, a reduced pressure is taken. It flies
air denser than the day's, so the apogee reads low, the side that flatters a ceiling. A temperature
outside −90 to 60 °C (−130 to 140 °F) is refused too, and so is either option beside `--weather`.

For example, these fly the 54 mm (2.1 in) rocket in
`validation/designs/synthetic-54mm-three-fin.json` from an elevation of 1,400 m (4,593 ft). The
first flies in standard air, the second on a 35 °C (95 °F) day:

```bash
hpr sim validation/designs/synthetic-54mm-three-fin.json --elevation 1400
hpr sim validation/designs/synthetic-54mm-three-fin.json --elevation 1400 --temperature 35
```

The first climbs about 1,680 m (5,510 ft), and the second 1,790 m (5,870 ft). The test
`a_hot_field_flies_the_standard_shifted_to_its_air` holds that the hot day flies higher, and that
`hpr mc` flies the same air. The second run prints the air it flew under its launch line:

```text,wrap
in air of 35.0 °C (95 °F) and 856.0 hPa at the pad: the 1976 standard atmosphere shifted to pass through them, its temperature still falling as the standard's does, 6.5 °C a kilometer (3.6 °F per 1,000 ft) up to 11 km (36089 ft) above sea level
```

Its JSON gives `atmosphere` as `standard shifted`, with `pad_temperature_k` and `pad_pressure_pa`.

Two checks say how far to trust this air. The first is of flights. The report's 60 logged flights
were also flown in this air, the standard through each pad's temperature and pressure as
[ERA5](glossary.md#era5) gives them. That's the row *HPR Sim in OpenRocket's air*. The simulated
apogee averaged 8.2% above the logged one, against 8.0% in the day's whole profile
([Accuracy: real flights of the private collection](accuracy.md#real-flights-of-the-private-collection)).
In the day's own air they read about as high, so that 8% isn't the shifted air's doing.

Those flights also flew the day's winds, which change with height, where a `--temperature` run
flies one `--wind` at every height. None was run from a reading taken at the field. This check
measures apogees flown in the shifted air. Which way that air leans on a hot afternoon comes from
the second check, and only by inference.

The second check is of the air itself, from balloon soundings at nine stations in the US West and
plains. On afternoons above 30 °C (86 °F) at the ground, the day's air cools faster than the
standard's for 3 km (1.9 mi) up. So the shifted air is a little thinner than the day's: on average,
about 1.5% at 1 km (0.62 mi) up and 2.6% at 3 km (1.9 mi).

Averaged from the field up to 6 km (3.7 mi) or 9 km (5.6 mi), the soundings find the shifted
air about 2% thinner than the day's. Averaged up to 6 km (3.7 mi), it was denser than the day's on
1 of 19,248 afternoons. Height by height, it turned denser somewhere between 1 km (0.62 mi) and
9 km (5.6 mi) on 5% of the soundings. Two research notes give the numbers:
[the hot-day lapse rate](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hot-day-lapse-rate.md)
and [the lapse rate higher up](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hot-day-lapse-above-3km.md).

By inference from how far a change in drag moves the apogee, and not from any measured apogee,
that thinner air leans the apogee high. For a flight to 3 km (1.9 mi) that's about 0.2 to 0.5%.
To 6 km (3.7 mi) or 9 km (5.6 mi), it's 0.6 to 1.2% on the project's own drag figures. On
invented example rockets it's 1.4 to 1.5%, and none of their flights read low. High is the safe
side for a waiver's ceiling.

That lean assumes the pad's temperature is right. At the soundings' fields, each 1 °C (1.8 °F)
entered too low makes the air about 0.3% denser near the pad, against the lean.

The soundings are of hot days alone: the ground was above 30 °C (86 °F) at every one. Besides the
afternoons, 468 late-morning soundings, about 9:25 to 10:25 local solar time, lean the same way,
less. The fields were 697 to 1,619 m (2,287 to 5,312 ft) above sea level, none higher. None checks
a cold or mild day.

Under a morning's inversion, air that warms with height, the air aloft is warmer than the shifted
air. Then the rocket can climb higher than the run says, the side that flatters a ceiling. The
note under a `--temperature` run says so.

The shift is meant to hold as high as the soundings back it. That's 10 km (6.2 mi) above the
field, but no higher than 11 km (6.8 mi) above sea level. There the standard's lowest layer ends,
and the shifted air stops cooling. The real air cools on, to its tropopause a median 15 to 16 km
(9.3 to 9.9 mi) above sea level on those afternoons. The soundings pass that height only in their
top kilometer above the higher fields, so they say little about the air past that change.

Higher than that, no sounding backs the shifted air. The shift holds all the way up, which a real
day's warmth does not
([offsets and launch-site conditions](physics/atmosphere.md#offsets-and-launch-site-conditions)).
So far above a warm pad, by the research note's inference, the shifted air may be denser than the
day's. The rocket can then climb higher than the run says.

A flight from a pad warmer than the standard's that climbs past that height says so in its note,
with the height (the test `a_high_flight_in_a_warm_pads_air_says_how_high_its_air_was_checked`).
`hpr sim` judges by its one flight's apogee, not by [the apogee's ranges](#the-apogees-ranges)
printed beside it. So the top of a range can pass the height with no word in the note. `hpr mc`
judges by the highest of its flights.

A pad no warmer than the standard's gets no such sentence, nor does a run with `--pressure` alone.
No sounding has checked their air that high either. For a flight that high, `--weather` flies a
profile of the day's air instead.

#### The motor and the configuration

- `--config NAME` flies the configuration of that number, name or id. The output's first lines
  list the file's configurations by number and name.
  - A configuration the file leaves unnamed is called by its motors and their
    [delays](glossary.md#ejection-delay) in brackets: `[C6-5]`, or `[C6-P]` for a plugged motor.
    Two motors make `[C6-5; B6-0]`. OpenRocket files usually leave them unnamed (50 of the 56 in
    OpenRocket's own examples).
  - `--config` ignores case and brackets, so `--config c6-5` takes `[C6-5]`, as does its
    number, such as `--config 4`.
  - A name two configurations share is refused, with their numbers. So is a word that is one
    configuration's number and another's id or name, with their names and ids.
  - Without `--config`, `hpr sim` flies the file's default configuration, or its only one. If it
    can't tell which, it refuses and lists them.
- `--motor NAME` flies a motor of the built-in catalog, by its
  [designation](glossary.md#motor-designation) or common name (`H54`, `168H54-10A`).
  `hpr motors list` shows the catalog. A name several motors share, as `G80` is, is refused with
  a name for each that finds it alone, such as `Roadrunner G80`
  ([A name several makers share](#a-name-several-makers-share)); so is a motor the catalog lists
  with no curve file. A name is also refused when another motor of that name fits the mount
  better ([A name that fits another motor's mount](#a-name-that-fits-another-motors-mount)). So is a
  catalog motor's name typed with its delay, such as `H128W-14` ([A name with its delay](#a-name-with-its-delay)).
  Any other name the catalog lacks is fetched from ThrustCurve.org
  and cached ([Motors from ThrustCurve.org](#motors-from-thrustcurveorg)), as
  `hpr motors fetch NAME` does. `--motor FILE` flies the motor in a `.eng` or `.rse` file
  ([RASP and RockSim files](glossary.md#rasp-and-rocksim-files)). If it warns that an entry was left
  out of the file, the motor may be cut short
  ([what is checked](physics/motor.md#a-motor-from-a-file)). By name or by file, the motor
  goes in the configuration's motor mount, in place of the file's motor. It lights at launch.
- `--delay S` gives `--motor`'s motor an [ejection delay](glossary.md#ejection-delay) of `S`
  seconds after burnout. `--delay P` makes it a plugged motor. Without it, the motor fires no
  ejection charge, so a parachute set to open on the charge stays shut. With it, the first line
  says `with --motor H125-CT --delay 10`. The `delay` line says how far from apogee the charge
  fires ([Pick a motor](pick-a-motor.md#choose-the-delay)).
- `--offline` takes a fetched motor from the cache alone, never the network. Setting the
  environment variable `HPR_OFFLINE=1` does the same for every command.
- `--mount NAME` says which mount `--motor` goes in, by its name or id. Use it when the design
  has several and no configuration says, or to move the motor to another. A name two mounts share
  is refused, with their ids. `--json` lists each motor's `mount` id too.
- `--accept-design-errors` flies a design whose [checks](physics/design.md#checks) find errors,
  such as a motor wider than its mount. The flight's notes then list the errors: such a rocket
  can't be built as drawn.

`hpr sim` refuses, with the reason, rather than fly something other than the design:

- with `--motor`, a configuration with motors in more than one mount, as `--motor` flies one;
- a rocket whose stages separate in a way `hpr sim` doesn't fly. Powered splits fly, one or
  several ([Separation](#separation)). These don't:
  - a split with nothing left to burn, beside another separation;
  - a lone split with nothing left to burn before apogee, with no device open on the part that
    keeps the nose;
  - a split at or after apogee, beside another separation;
  - a split that comes before the one behind it;
- a motor lit by a stage's separation, in a design that states no separation, such as a rocket's
  `.json`;
- with `--motor`, a `.ork` rocket of more than one stage, or a configuration that switches a
  stage off;
- a `.ork` rocket the simulator couldn't read exactly as written, such as one with a parallel stage
  on a rocket of several stages;
- a design whose checks find errors, unless `--accept-design-errors` is given;
- a hybrid motor in a `.rse` file, which says so: the simulator flies solid motors only. A `.eng`
  file doesn't say what kind of motor it holds, so a hybrid's is flown as a solid. Check the motor.

#### Exporting the recording

`--export FILE` writes the flight's recording: every quantity the simulator tracks, every 0.01 s and
at every event. `--interval` sets the recording interval, down to 0.001 s. The file's extension
picks the format. Repeat `--export` for several files. `hpr sim` won't write over a file it reads.

| extension | what it holds |
|---|---|
| `.csv` | one row per sample, with a header giving each column in words and its unit in brackets, such as `time [s]` |
| `.json` | the same columns and rows, each column's unit in its name (`time_s`), with the design, configuration, the catalog's date and how far to trust it |
| `.parquet` | the same, as Apache Parquet, for data tools such as pandas |
| `.geojson` | the rocket's path over the Earth, for web maps |
| `.kml` | the same path, for Google Earth |

The maps draw the whole path. They mark the landing point only when a recovery device opened.
With none open, the path after apogee and where it ends aren't predictions.

Each file names the program that wrote it, its version and its designation. A CSV file can't
without breaking a spreadsheet's reading of it. So `hpr sim` writes a small file beside it that
does, `flight.meta.json` for `flight.csv`. That file also gives the design and configuration
flown, the number of rows and the bundled motor catalog's as-of date. It holds the trust note
`hpr sim` ends with too (`kind` and `trust`, as `--json` has them).
[Exporting a flight](exporting-a-flight.md#which-program-wrote-a-file) says where each format
keeps it, and what each column and field means.

#### Plotting the flight

`--plot FILE.svg` draws the flight as one picture, to look at rather than to analyze. It shows the
altitude, the speed and the acceleration against time, in three panels over one time axis. Each
[event](glossary.md#event) is marked. The figure is always the same set, so any two flights read
alike. An SVG opens in any web browser.

The numbers behind it come from the same flight as the text. Beside the figure, `--plot` writes
the numbers it draws as a CSV file: `sim-plot.plot.csv` for `sim-plot.svg`
([The figure's data](#the-figures-data)). For every quantity the simulator tracks, use
`--export`. The name must end in `.svg` and its folder must exist.

- **Altitude:** the height of the [center of gravity](glossary.md#center-of-gravity-cg) above the
  launch site, as the events table gives it.
- **The band** across the altitude panel is [the apogee's ranges](#the-apogees-ranges). The whole
  band is the 90% range and its darker part the 50% range. It's the apogee's alone, so it runs
  the panel's width: it says nothing of the height at any other time. Only the apogee has been
  counted against logs. The caption gives both ranges' heights and each one's count: the 90%
  range's 50 of 60 logged flights and the 50% range's 18 of 60. The altitude scale grows to hold
  the band. With no ranges there is no band, and the caption says why. The band's heights are in
  the caption and in `--json`, not in the figure's CSV.
- **Speed:** the center of gravity's speed over the ground, whose peak is the `top speed` line.
  The thin line is its vertical speed, up positive. Under the parachutes, that's the `vertical descent`
  line's rate.
- **Acceleration:** the size of the nose tip's acceleration, and its vertical part (the thin line,
  up positive). The nose tip is the point the simulator's equations of motion track. The `--json`
  summary's peak acceleration is taken there too. For a rocket that isn't turning, every point of
  it accelerates alike. A recovery device opens fully at once ([the landing](#the-landing)), so
  its opening shows as a sharp spike. The spike is the motion's acceleration, which includes
  gravity, so it differs by up to g from the opening shock the `--json` summary gives
  (`max_descent_acceleration_m_s2`), which leaves gravity out: above or below it by up to g.
- **Not what an accelerometer reads.** The panel shows how the motion changes: zero on the pad,
  and in a coast about −10 m/s² vertically, gravity plus drag. An accelerometer reads about zero
  in that coast, and 9.8 m/s² on the pad.
- **Two scales:** each panel's left scale is SI, its title the quantity and its unit
  (`ALTITUDE · m AGL`). Its right scale is the US unit, at round values of its own. Those are feet
  above the ground, feet per second, and g, one standard gravity (9.80665 m/s²). Both scales
  measure the one quantity the panel draws, so the gridlines are the SI scale's alone.
- **Events:** each instant with events is a numbered balloon (a circle) above the panels, with a
  dotted line through them. The balloons sit in one row, in time order. Where two would overlap,
  as liftoff and rail exit do, the later one steps right. It points at its line with a short
  leader, a thin solid line, as a drawing's balloons do. Near the right edge they step back left
  instead, so each stays whole.
- **Panel heights:** each panel's height is chosen so its own lines' slopes can be compared. The
  eye compares slopes best near 45°. So the height is the one at which the panel's lines run at
  45° on average, each piece of line counted by its length. This is Cleveland's "banking to 45°",
  from "The Shape Parameter of a Two-Variable Graph" by W. S. Cleveland, M. E. McGill and R.
  McGill. It's in the *Journal of the American Statistical Association* 83, 1988.

  Heights stay between 120 and 360 px. A climb and a slow descent can't both meet the 45° target, so the
  climb draws steeper and the descent flatter. On the drawn figure below, the altitude
  and speed panels reach the 360 px cap. The acceleration panel is 252 px, where its slopes
  average 45°.
- **Not a prediction:** the fall from apogee is hatched and labeled unless a recovery device
  opens no more than 1 s after apogee. The hatching runs to the first opening, or to the ground. The
  summary's "not a prediction" marks follow the same rule, for the reason
  [the landing](#the-landing) gives. The example below has no hatching, as its drogue opens at
  apogee.

The figure is drawn in the chart style of the
[FusionSpace product system](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0164-the-fusionspace-product-system.md).
In that style, magenta marks a prediction, and every line here is one. There's no legend box. A
caption under the title says once what the lines mean:

| Line | Means |
|---|---|
| Dashed magenta, thick | A quantity's size, simulated by HPR Sim |
| Dashed magenta, thin | Its vertical part, up positive, so below zero on the way down |
| Chain (long dash, dot) | The ground, in the altitude panel; the other panels' zero lines are solid |
| Dotted | An event, under its numbered balloon |
| Hatched area | A fall that is not a prediction |

The caption's first line is the figure's summary: the apogee, its time and the top speed. They're
the summary's own numbers, with feet and feet per second in parentheses, the speed rounded up. The SVG carries the same
sentence as its description, which a screen reader reads out. Numbers on the figure are written
for reading, `1,000` and a real minus sign `−20`. Copy numbers from `--export` or `--json`, which
are plain.

In the caption, the notes and the balloons' tooltips, a number and its unit are joined by a
no-break space. So a wrapped line never ends between `100.0` and `m`.

The table under the figure gives each event a row: its balloon's number and time, the altitude
then in meters and feet, and its name. Each parachute or streamer is named. Under the event table
comes the [accuracy note](#the-accuracy-note-on-every-result).

The figure then ends in a title block, as a drawing does. So a plot on paper says what it is and
where it came from. It's a box with a 2 px border, and each field is a label in capitals over its
value:

| Field | Holds |
|---|---|
| OWNER | FusionSpace |
| TITLE | The design's name, cut at 80 characters |
| TYPE | `Simulated flight` |
| DESIGNATION | The program's designation, `FS-ACHERNAR · SW · TOOL 001` |
| PROGRAM | The program and its version, `FusionSpace HPR 0.2.3` |
| UNITS | The figure's units, SI with the US scales in brackets |
| DATA | The figure's CSV file ([below](#the-figures-data)) |
| MOTOR CATALOG | The day the bundled motor catalog was downloaded, as the [exports](exporting-a-flight.md#which-program-wrote-a-file) carry it, whether or not the flight's motor came from the catalog |

The block has no date of issue: the same flight draws the same figure, byte for byte, on any day.

The text is set in Cascadia Mono where it's installed, else another fixed-width font, so the
lines keep their widths. The title is 20 px. All other text, the balloons' numbers included, is
12 px, the smallest size the FusionSpace product system allows on a screen. The caption, balloon
row, event table and title block are spaced in that system's 4 px steps. That's 16 px from line
to line and 24 px from row to row. The time axis is titled at its right end, under the last
tick, as a drawing labels an axis.

The panels sample the flight every `--interval` (0.01 s unless set), at every event, and at the
start and end of each integration step. So a jump such as a parachute's opening is drawn at its
instant and full height. Where a pixel column of the figure covers many samples, it keeps the
column's first, least, greatest and last. A long descent stays a small file, and no sampled peak
is lost.

A peak the summary prints is found between samples, so the plotted one can sit just below it. In
the example, a test holds the plotted top speed and the main's opening peak within 1% of the
summary's
([the plot's design](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0157-hpr-sim-plot.md);
[its style](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0175-the-plot-in-the-product-system.md)).

This draws the dual-deploy rocket of [the landing](#the-landing):

```text
$ hpr sim validation/fixtures/ork/loft-demo/demo-dual-deploy.ork --motor H54 --plot sim-plot.svg
```

![The dual-deploy rocket's flight in three panels against time, 0 to 60 s, every line dashed.
Altitude climbs to 324 m (1,063 ft) at 9.12 s, falls quickly under the drogue to 150 m (492 ft) at
22.41 s, then slowly under the main to the ground at 53.94 s. A pale band crosses the altitude
panel from 239 to 442 m (784 to 1,450 ft), the apogee's 90% range; its darker part, 285 to
370 m (935 to 1,214 ft), is the 50% range. Speed peaks at 66 m/s (217 ft/s) near
2.7 s; the vertical speed settles under the drogue at −14 m/s (−46 ft/s) and under the main at
−4.7 m/s (−15 ft/s). Acceleration starts near 50 m/s², passes zero at top speed, sits at about −12 to
−10 m/s² vertically in the coast, and spikes to about 77 m/s² as the main opens. Six numbered
balloons: liftoff, rail exit, burnout, apogee with the drogue, the main, and the ground hit; the
table under the figure lists their nine events. A title block ends the figure.](images/sim-plot.svg)

`cargo xtask cli` draws this figure with the command above, so it shows what the current `hpr`
draws. This site shows it at its full 960 px, wider than the text, wherever the window has room.
In a narrower window it shrinks to fit, and a tap or click opens it at full size, in a box that
scrolls if the window is smaller than the figure. From the keyboard, Tab to the figure and
press Space to open or close it; the arrow keys, Page Up and Page Down move it, and
Escape closes it.

##### The figure's data

Every chart in the FusionSpace product system gives its data as well as its picture. That's for
a reader who can't see the figure or wants the numbers. So `--plot sim-plot.svg` also writes
`sim-plot.plot.csv`, with one row for each point the figure draws. Its header names each column
with its unit in brackets:

```text
time [s],altitude [m AGL],speed [m/s],vertical speed [m/s],acceleration [m/s^2],vertical acceleration [m/s^2]
```

The values are SI only, with no feet, and plain, as `--export`'s CSV writes them. The vertical
speed and acceleration, the panels' thin lines, have columns of their own. The rows aren't evenly
spaced: an event or a step's edge adds a row between the `--interval` ones.

Beside the CSV, `sim-plot.plot.meta.json` names the program that wrote it, the design and
configuration, and the row count. It also gives the catalog's date and the accuracy note, as an
exported CSV's [sidecar](exporting-a-flight.md#which-program-wrote-a-file) does. The `.plot` in
the names keeps them apart from an `--export sim-plot.csv` beside them. If a file the run reads
or writes has either name, the run stops before it flies. The text result ends with a `wrote`
line for each of the three files. `--json` names the two beside the figure under `plot_data`
(`path`, `rows`, `meta`).

#### What `hpr sim` doesn't fly yet

- **A rocket's `.json` has no recovery devices.** It holds no parachute, so the rocket falls from
  apogee on its airframe alone. That fall isn't a prediction, and the output's notes say so. A
  Rust program can fly one ([Getting started](getting-started.md)). The devices of a `.ork`, or of
  a `.hpr` or `.hprz` converted from one, fly ([the landing](#the-landing)). One set to open at
  the lower stage's separation (`lowerstageseparation`) flies only on a split with nothing left to
  burn ([separation](#separation)). Otherwise it's refused.
- **Separation, beyond powered splits.** A `.ork` configuration whose
  [booster](glossary.md#booster) drops away under power flies. So does one that drops several
  stages under power in turn ([separation](#separation)). A design whose only separation can come
  only after apogee flies as one [stack](glossary.md#stage). A stage set to come away at apogee, or
  at a height on the way down, stays on to the ground, and the landing is the stack's under every
  device that opens. Apart, one part can land faster than that and another can drift farther. A note
  says so, and `--json` names the stages under `separations_left_out`. Where a device opens soon after
  apogee, both landing lines say `as one stack` too. A design with no separation stated also flies as one stack, with a note. A payload dropped with nothing left to burn flies when its own device opens
  at the split. The rest, and a staged configuration with your own `--motor`, are refused by name
  ([the refusals](#the-motor-and-the-configuration)).

### `hpr mc`

`hpr mc` flies a design many times, each flight's uncertain inputs drawn afresh about their
planned values. It prints how far the [apogee](glossary.md#apogee) and the landing spread, with
the ellipses the landings fall in. It reads whatever [`hpr sim`](#hpr-sim) reads, with the same
options for the design, the motor and the launch. It flies each flight as `hpr sim` does, a
staged `.ork`'s separations included. [Monte Carlo dispersion](monte-carlo.md) explains the
method, what each dispersion does and how to choose the numbers.

> **How far to trust it.** The run is the Rust library's: a test flies the same design through
> `MonteCarlo::run` and gets the same flights, bit for bit, on one platform. The spread is only as
> good as the standard deviations you give and the simulator's flight models. Those aren't yet
> validated against repeated real flights ([Accuracy](accuracy.md)).

A run that takes more than a tenth of a second draws its progress on standard error, when that's
a terminal. Each line is drawn over the one before and is gone when the run ends:
`flying 412 of 1000 flights [========            ] 41%, about 6 s left`. The estimate assumes
the flights left take as long as those flown.

`> runs.txt` sends only the result to the file, so the progress still shows on the terminal.
With standard error into a file or a pipe, or with `--json`, it draws nothing. The flights are
the same either way.

#### Scattering a flight

This flies the repository's small test rocket on the catalog's Cesaroni H54 200 times. It flies
in a 4 m/s (8.9 mph) wind from the west, off a rail leaned 5° into it. Each flight's mass, drag,
motor, wind and rail are drawn afresh:

<!-- cli: example `hpr mc validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --runs 200 --seed 2026 --wind 4 --wind-from 270 --inclination 85 --heading 270 --mass-sd 0.02 --drag-sd 0.05 --impulse-sd 0.03 --burn-time-sd 0.02 --wind-sd 0.25 --wind-from-sd 15 --inclination-sd 1 --heading-sd 2` -->

```text,wrap
$ hpr mc validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --runs 200 --seed 2026 --wind 4 --wind-from 270 --inclination 85 --heading 270 --mass-sd 0.02 --drag-sd 0.05 --impulse-sd 0.03 --burn-time-sd 0.02 --wind-sd 0.25 --wind-from-sd 15 --inclination-sd 1 --heading-sd 2
pods-none (pods-none.ork)
configuration 1 of 1: [H128W-0] with --motor H54

200 simulated flights, seed 2026: 0 failed, up to 1.5% of flights at 95%
               apogee  landing distance
           m AGL (ft)            m (ft)
nominal  813.9 (2670)      286.9  (941)
mean     819.4 (2688)      283.2  (929)
std dev   34.4  (113)       44.8  (147)
5%       765.0 (2510)      208.8  (685)
median   818.8 (2686)      281.8  (925)
95%      870.8 (2857)      354.5 (1163)
95/95 upper bounds (at least 95% of flights below, at 95% confidence; a flight that gave no
value counts above): apogee 885.0 m (2904 ft); landing distance 383.7 m (1259 ft); the landing
distance is not a prediction, as 200 of 200 flights had no recovery device open soon after
apogee

static margin; the CG from the parts as the file draws them
         on the pad  off the rail  least in flight
           calibers      calibers         calibers
nominal        2.63          2.68             2.68
mean           2.63          2.68             2.68
std dev        0.04          0.04             0.04
5%             2.57          2.62             2.62
median         2.63          2.68             2.68
95%            2.69          2.74             2.74
95/95 lower bounds, calibers (at least 95% of flights above, at 95% confidence; a flight without
one counted below): on the pad 2.56; off the rail 2.61; least in flight 2.61

200 of 200 flights landed, centered 281.8 m (925 ft) west and 2.0 m (7 ft) north of the pad
0 didn't land, up to 1.5% of flights at 95%
landing ellipse                   semi-major            semi-minor  heading    flights inside
50%                          52.8 m (173 ft)       32.8 m (107 ft)   089° T   48.5% (≥ 41.9%)
95%                         109.7 m (360 ft)       68.1 m (223 ft)   089° T   93.5% (≥ 89.2%)
95%, the next flight        111.1 m (365 ft)       69.0 m (226 ft)   089° T   93.5% (≥ 89.8%)
(≥ …) is a lower bound on the share of all the flights this scatter could give, at about 95%,
each landing judged by the ellipse of the others, a failed flight counted outside
the ellipses are not a prediction, as 200 of 200 flights had no recovery device open soon after
apogee

motor: 1 × 168H54-10A (from the bundled catalog, as of October 28, 2026) in `Motor mount`, lit at launch
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of rail above its aft end, 85° above the horizon, leaning toward 270° T, in a 4 m/s (9 mph) wind from 270° T, the same at every height
scattered, one standard deviation each: --mass-sd 0.02, --drag-sd 0.05, --impulse-sd 0.03, --burn-time-sd 0.02, --wind-sd 0.25, --wind-from-sd 15, --inclination-sd 1, --heading-sd 2
note: the file has no recovery device, so the rocket falls from apogee on its airframe alone. The aerodynamics hold only at small angles of attack. Its landing time, speed and place, and any peak it sets in the fall, are not a prediction
note: the wind is flown at one speed at every height, but by day it blows harder aloft than at the field. Measured over open land, a handheld reading near 2 m (6.6 ft) flown so puts a dual-deploy descent's drift 34% to 51% short from noon to 5 p.m. From 9 to 10 a.m. it is 49% to 59% short. A 10 m (33 ft) reading, as airports report, puts it 22% to 37% short from noon to 5 p.m. These are the sites' medians from April to September, with 3 m/s (7 mph) or more at 10 m (33 ft). --weather flies a forecast's or a sounding's winds by height, as hpr weather writes them
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
no flight raised these flags; each could still be up to 1.5% of flights at 95%: a margin below
zero under power; a pitching moment that turns it away under power, with no margin; faster than
any public flight HPR Sim has been checked against; above 15° angle of attack after the rail;
past Mach 2.5, the core band's top; past Mach 3.5, the envelope's top
warning: drag of the nominal flight and 200 of 200 scattered, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag of the nominal flight and 200 of 200 scattered, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. This flight reaches Mach 0.53 at 2.3 s
warning: drag of the nominal flight and 200 of 200 scattered, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag of the nominal flight and 200 of 200 scattered, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high on a full-scale base: 0.024 at Mach 0.71, 0.035 at 0.82. So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.53 at 2.3 s
warning: flight of the nominal flight and 200 of 200 scattered, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee then reads low, the side that flatters a waiver. From below it the apogee reads high if the motor burns out below the stand's height, and either way if not
warning: stability of the nominal flight and 200 of 200 scattered, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: flight of the nominal flight and 195 of 200 scattered, up to 99.1% at 95%, issue #1538: the rocket meets the air at 10.4° at 0.15 s, within 1 s of leaving the rail, as a crosswind turns it. HPR Sim's normal force at such angles is in question. On RocketPy's thirteen example designs, HPR Sim's is 1.23 to 2.71 times RocketPy's at 9.7° to 25.6°. A body alone measured at Mach 0.12 needs a quarter to a half of HPR Sim's body lift from 5° to 17°. Nothing measured on a whole hobby rocket says which is nearer, so how fast it weathercocks, its path and its drift may read high or low
warning: flight of the nominal flight and 200 of 200 scattered, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight of the nominal flight and 200 of 200 scattered, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift reads too near nominal, by 14 m to 76 m, the side that flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high, the safe side for a waiver
warning: flight of the nominal flight and 200 of 200 scattered, issue #2135: the rocket leaves a tilted rail with no play in its guides and no motion of the launcher. In missile tests those set the turn off the rail, 0 to 3.5 times the turn from gravity's pivot alone. On rigid hobby clamps a sketch gives up to 0.4° and 1.0°/s more down range. So the turn off the rail reads low, and the landing point may lie farther from the pad than flown. A landing area drawn from it is too small, the side that flatters. A soft mount's share is unbounded
warning: flight of the nominal flight and 200 of 200 scattered, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.53 at 2.3 s
warning: flight of the nominal flight and 200 of 200 scattered, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight of the nominal flight and 200 of 200 scattered, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.53 at 2.3 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

How far to trust it. Simulated from the design file, not measured; the spread above comes from the
inputs' scatter alone, not from the model's error. Against 60 logged flights of fliers' own designs,
the simulated apogee averaged 8.0% above the logged one. HPR Sim flew each in its day's air from
ERA5, a weather reanalysis, and each logged apogee is the height climbed in it. The simulated apogee
was within 10% on 31 and read low on 15, by at most 20%. On a separate set, 12 public logged
flights, it read low on 7, the lowest by 29.2%. This run's flights were flown in the standard
atmosphere. On a day warmer than it at the site, the rocket can climb higher than this apogee;
--weather flies the day's air. Plan a waiver or a field's ceiling with room above this apogee; the
altimeter's reading is the one to log, and the range safety officer decides.
More: https://hpr.fusionspace.co/accuracy.html
```

<!-- cli: end -->

The table has a column for each figure and a row for each statistic. A column's head is the
figure's name over its units, so every number under it is one quantity. The first row is the
nominal flight's figure: the flight `hpr sim` flies with the same options. Then come the run's
mean, [standard deviation](glossary.md#standard-deviation), 5th percentile, median and 95th
percentile. Each cell gives the SI value, then the same figure in a second unit in parentheses, as
its head says: feet after meters for a length. The landing's center and the ellipses' axes give
feet in parentheses too. A failed flight counts as tried with no value.

The 95% row is the run's own percentile, and it moves from seed to seed. For a waiver's ceiling
or a field's edge, use the line under the table: the apogee's and the landing distance's 95/95
upper bounds. With 95% confidence, at least 95% of all the flights this scatter could give lie
below each (Wilks's tolerance bound: the second largest of 100 flights, the fifth of 200). It
takes 59 flights to give one, and a flight that gave no value, because it failed or never
left the rail, counts above every value, so enough of those leave it unbounded ([how it is
chosen](monte-carlo.md#failed-flights-are-counted)). In the JSON it is each spread's `upper_95_95`. It
covers only the scatter given here, not the model's own error. The note at the end gives the apogee's,
against logged flights; the landing distance's hasn't been compared with real flights yet. Leave room
for both. Where any flight is [unstable under power](physics/metrics.md#unstable-under-power), the
line and the landing ellipses say *not a prediction*, and how many flights are. The landing distance's
bound and the ellipses say it too where a flight had no recovery device open within 1 s of its apogee.
`hpr sim` marks its landing by the same rule.
The JSON counts those flights as the landing's `unbraked`.

Under the table and its 95/95 line, a second table spreads the
[static margin](glossary.md#stability-margin) in calibers: on the pad with every motor loaded, as
the rocket leaves the rail, and the least from there to apogee or the first deployment, the figures
`hpr sim`'s `static margin` line gives. Its rows are the first table's. Each cell is rounded down
to the hundredth and the standard deviation up, so a margin just short of a round number never
prints as meeting it, nor its spread as narrower than it is. `--cg-sd` and `--mass-sd` move it. A
flight that failed, or whose margin isn't defined, has no value. The two rows *at worst* then place
each such flight past that end, as the first table's do ([failed flights](monte-carlo.md#failed-flights-are-counted)). The
JSON gives the three as `pad_margin_cal`, `rail_exit_margin_cal` and `min_margin_cal`. Where the
least at each flight's own Mach number reads lower in any row, a fourth column, `flight margin`,
gives it ([Unstable at its own speed](physics/metrics.md#unstable-at-its-own-speed)). The JSON
always has it, as `min_flight_margin_cal`. The line under the table gives each margin's 95/95 lower
bound, the low side being the one that matters: with 95% confidence, at least 95% of all the flights
this scatter could give have more. It is the first table's bound turned over, each spread's
`lower_95_95` in the JSON, and it too takes 59 flights.

When a flight opened a recovery device, two more columns join the table, each when any flight has a
value for it. The opening shock is each flight's largest drag over the mass of the part hanging
from its devices, in m/s² and then in g: the [opening load](glossary.md#opening-load) over the
mass, without gravity. (A motor still burning when a device opens adds its thrust.) A canopy in
steady fall carries 1 g, so the figure reads at least about 1 g unless the flight reaches the
ground before its canopy reaches steady fall; a median near 1.0 g
means the openings were no harder than the steady fall. The opening airspeed is the fastest a
device on the stack, or on the part that keeps the nose, opened through the air, the speed that
load follows.

After a [separation](glossary.md#separation) with no motor left to burn, both figures count the
part that keeps the nose, and a line under the table says so. Its devices count whether they
opened before the split or after. Its shock is
its own devices' drag over its own mass, as the simulator flies that part as a point, with no
drag from its airframe. The part dropped aft counts in neither figure. An
[ejection](glossary.md#ejection) that parts the stack, or the part that keeps the nose, ends
the opening shock's count in the library's flights; `hpr mc` flies no ejection: from the charge on, neither the piece ahead of the parted joint (a
nose cone pushed off is that piece alone) nor the pieces behind it count. The opening airspeed
still counts the openings of the piece ahead.

`--delay-sd` and `--deployment-lag-sd` spread both: a charge late after apogee opens the device
faster, because the rocket has had longer to fall. The simulator opens a canopy at once by
default, and leaves out a canopy's drag overshoot, so the shock is no bound either way, and not a
number to size a shock cord from ([The opening load](physics/recovery.md#the-opening-load)). Use
it to compare designs and delays: its spread shows how the timing moves the load. A flight that
opened no device has no value, as a failed one has none.

The rows from the mean to the `95%` cover only the flights that have a value, so a failed flight
is left out of them. If the failed flights are the ones that would have flown highest or landed
farthest, the `95%` row reads low. With 5% failed, for example, it is about the 90th percentile
of all the flights tried. If they'd have been the lowest, the `5%` row reads high.

So when some flights have no value for a figure, `hpr mc` says how many have one, and adds two rows
to the table that count the failed flights, `5%, at worst` and `95%, at worst`. For the `5%` they're
placed below every flown flight, and for the `95%` above every one. That makes the `5%` the lowest
and the `95%` the highest they could be, whatever the failed flights would have done. This run's
mass scatter is 45%, chosen so that now and then a flight draws a negative mass and fails:

<!-- cli: example `hpr mc validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --runs 100 --mass-sd 0.45` -->

```text,wrap
$ hpr mc validation/fixtures/ork/pod-flights/pods-none.ork --motor H54 --runs 100 --mass-sd 0.45
pods-none (pods-none.ork)
configuration 1 of 1: [H128W-0] with --motor H54

100 simulated flights, seed 0: 2 failed, up to 6.2% of flights at 95%
                     apogee  landing distance
                 m AGL (ft)            m (ft)
nominal        846.1 (2776)        17.4  (57)
mean           822.8 (2700)        23.2  (76)
std dev         34.4  (113)        46.1 (151)
5%             769.9 (2526)        13.3  (43)
median         834.6 (2738)        16.5  (54)
95%            851.1 (2792)        33.3 (109)
5%, at worst   734.1 (2408)        12.4  (41)
95%, at worst  851.4 (2793)        36.7 (120)
the rows from mean to 95% count only the flights with a value, of 100: 98 with an apogee (the
rest up to 6.2% of flights at 95%), 98 with a landing (the rest up to 6.2% of flights at 95%);
the two rows at worst are the 5% and 95% with each of the others placed past that end
95/95 upper bounds (at least 95% of flights below, at 95% confidence; a flight that gave no
value counts above): apogee unbounded, too many flights gave no value; landing distance
unbounded, too many flights gave no value; the landing distance is not a prediction, as 98 of
100 flights had no recovery device open soon after apogee

static margin; the CG from the parts as the file draws them
               on the pad  off the rail  least in flight
                 calibers      calibers         calibers
nominal              2.63          2.68             2.68
mean                 2.60          2.64             2.64
std dev              0.60          0.60             0.60
5%                   1.46          1.50             1.50
median               2.75          2.80             2.80
95%                  3.25          3.30             3.30
5%, at worst         1.22          1.26             1.26
95%, at worst        3.38          3.43             3.43
95/95 lower bounds, calibers (at least 95% of flights above, at 95% confidence; a flight without
one counted below): on the pad unbounded, too many without one; off the rail unbounded, too many
without one; least in flight unbounded, too many without one
the rows from mean to 95% count only the flights with a value, of 100: 98 with a margin on the
pad (the rest up to 6.2% of flights at 95%), 98 with a margin off the rail (the rest up to 6.2%
of flights at 95%), 98 with a margin in flight (the rest up to 6.2% of flights at 95%); the two
rows at worst are the 5% and 95% with each of the others placed past that end

98 of 100 flights landed, centered 23.2 m (76 ft) east and 0.0 m (0 ft) south of the pad
2 didn't land, up to 6.2% of flights at 95%
landing ellipse                   semi-major            semi-minor  heading    flights inside
50%                          54.2 m (178 ft)          0.0 m (0 ft)   090° T   97.0% (≥ 92.4%)
95%                         112.8 m (370 ft)          0.0 m (0 ft)   090° T   97.0% (≥ 92.4%)
95%, the next flight        115.7 m (380 ft)          0.0 m (0 ft)   090° T   97.0% (≥ 92.4%)
(≥ …) is a lower bound on the share of all the flights this scatter could give, at about 95%,
each landing judged by the ellipse of the others, a failed flight counted outside
the ellipses are not a prediction, as 98 of 100 flights had no recovery device open soon after
apogee

motor: 1 × 168H54-10A (from the bundled catalog, as of October 28, 2026) in `Motor mount`, lit at launch
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of vertical rail above its aft end, in calm air
scattered, one standard deviation each: --mass-sd 0.45
note: the file has no recovery device, so the rocket falls from apogee on its airframe alone. The aerodynamics hold only at small angles of attack. Its landing time, speed and place, and any peak it sets in the fall, are not a prediction
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: 2 flights failed, the first flight 9, up to 6.2% of flights at 95%; mass override (kg) is outside its domain: -0.03909 (in 00000000-0000-4000-8000-000000000099)
no flight raised these flags; each could still be up to 6.2% of flights at 95%, counting the 2
that failed: a margin below zero under power; a pitching moment that turns it away under power,
with no margin; faster than any public flight HPR Sim has been checked against; above 15° angle
of attack after the rail; past Mach 2.5, the core band's top; past Mach 3.5, the envelope's top
warning: drag of the nominal flight and 98 of 100 scattered, or 100 counting the 2 that failed, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag of the nominal flight and 98 of 100 scattered, or 100 counting the 2 that failed, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. This flight reaches Mach 0.53 at 2.3 s
warning: drag of the nominal flight and 98 of 100 scattered, or 100 counting the 2 that failed, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag of the nominal flight and 98 of 100 scattered, or 100 counting the 2 that failed, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high on a full-scale base: 0.024 at Mach 0.71, 0.035 at 0.82. So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.53 at 2.3 s
warning: flight of the nominal flight and 98 of 100 scattered, or 100 counting the 2 that failed, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee then reads low, the side that flatters a waiver. From below it the apogee reads high if the motor burns out below the stand's height, and either way if not
warning: stability of the nominal flight and 98 of 100 scattered, or 100 counting the 2 that failed, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: flight of the nominal flight and 98 of 100 scattered, or 100 counting the 2 that failed, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight of the nominal flight and 98 of 100 scattered, or 100 counting the 2 that failed, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift reads too near nominal, by 14 m to 76 m, the side that flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high, the safe side for a waiver
warning: flight of the nominal flight and 94 of 100 scattered, or 96 counting the 2 that failed, up to 98.7% at 95%, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.53 at 2.3 s
warning: flight of the nominal flight and 98 of 100 scattered, or 100 counting the 2 that failed, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight of the nominal flight and 98 of 100 scattered, or 100 counting the 2 that failed, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.53 at 2.3 s
warning: drag of 13 of 100 scattered flights, not the nominal one, or 15 counting the 2 that failed, up to 22.2% at 95%, first in flight 6, issue #68: base drag reads high from Mach 0.6 to 1.2 (0.225 against a measured 0.156 at Mach 0.9). Measured bases held with no sting put the rule 0.028 to 0.084 high on the base area from Mach 0.6 to 0.9 (#1812). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.61 at 1.9 s
warning: stability of 13 of 100 scattered flights, not the nominal one, or 15 counting the 2 that failed, up to 22.2% at 95%, first in flight 6, issue #1290: on one of two wind-tunnel models, the center of pressure sat 0.11 to 0.92 calibers aft of the tunnel's at Mach 0.6 and 0.8, as the report's curve reads; fitted over −3° to 4°, about 0.08 at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 0.61 at 1.9 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

How far to trust it. Simulated from the design file, not measured; the spread above comes from the
inputs' scatter alone, not from the model's error. Against 60 logged flights of fliers' own designs,
the simulated apogee averaged 8.0% above the logged one. HPR Sim flew each in its day's air from
ERA5, a weather reanalysis, and each logged apogee is the height climbed in it. The simulated apogee
was within 10% on 31 and read low on 15, by at most 20%. On a separate set, 12 public logged
flights, it read low on 7, the lowest by 29.2%. This run's flights were flown in the standard
atmosphere. On a day warmer than it at the site, the rocket can climb higher than this apogee;
--weather flies the day's air. Plan a waiver or a field's ceiling with room above this apogee; the
altimeter's reading is the one to log, and the range safety officer decides.
More: https://hpr.fusionspace.co/accuracy.html
```

<!-- cli: end -->

Two of the 100 flights failed. The run's first line bounds that count too. At 95% confidence, two failures
in 100 flights put the share of all such flights that fail at up to 6.2%, and none in 100 still
puts it at up to 3.0% (`failed.up_to` in the JSON). Each other count carries its bound the same way:
each reason's `warning:` line (`up_to` on each of `failed.reasons`), the flights with no value
(`missing_up_to` on each spread) and those that didn't land (`landing.not_landed_up_to`). Counting the two moves the apogee's `5%` row from 770 m (2,530 ft) down
to 734 m (2,408 ft). Its `95%` row hardly moves: the table's `851.1` becomes `851.4`.

Read the two rows at worst instead of the plain ones, but don't size a waiver or a field from them.
They count the failed flights. They don't allow for the run being a sample. So the `95%, at worst` row can lie below the true
95th percentile of all such flights. The
line of 95/95 upper bounds allows for both. Where it reads `unbounded`, as here, the run gives no
ceiling: fix what makes the flights fail, or fly more.

A cell in the two rows at worst reads `unbounded` when so many flights gave no value that the
percentile's interpolation reaches one of them: at 100 flights, from 5. The run then
can't put a limit on that end of that figure. A figure every flight gave a value for shows `-`
in those two rows, since its `5%` and `95%` rows already count every flight. Read the
reasons the `warning:` lines give (the `--export` file's `reason` column has each flight's), fix
what makes the flights fail, and run it again. In the JSON these are each spread's
`p05_counting_missing` and `p95_counting_missing`, `{"value": ...}` or `"unbounded"`, and `null`
when every flight has a value. [Failed flights are counted](monte-carlo.md#failed-flights-are-counted)
shows the arithmetic.

[Monte Carlo dispersion](monte-carlo.md#landing-ellipses) explains the landing ellipses. They are
drawn about each flight's landing of the part that keeps the nose. When the design can come apart,
a heading over the landing lines says so (`landing.separates` in the JSON):
`where each flight's part that keeps the nose landed; the other parts are left out`. The
`50%` and `95%` ellipses hold that share of a normal scatter with the run's mean and spread. The last,
`95%, the next flight`, allows for the run's spread being only an estimate, so the next flight
lands inside it that often, were the landings normal. Landings along an arc, or bunched where a
scattered wind is cut off at calm, aren't, and it can hold less of them
([why](monte-carlo.md#landing-ellipses)). The `50%` and `95%` ellipses hold less of the next flight than their
levels. With 3 to 49 landings a note under the table says how much, were the landings normal: from
10 landings the 95% ellipse holds 84.9% of it (`next_flight_share` in the JSON). For where the
next flight lands, use the `95%, the next flight` row. `flights inside` counts the run's own landings inside each, a failed flight counted
outside. The figure after `≥` is a lower bound on the share of all such flights each holds, at
about 95% confidence (`inside_at_least` in the JSON). An ellipse fits the landings it was drawn from
better than the ones to come. So the bound judges each landing by the ellipse of the others. With
few landings it is then far below the share before it: from 3 landings it is 0% unless they lie on a
line.

An [envelope flag](VALIDATION.md#operating-envelope) the flights raise is a `warning:` line with
how many raised it, and how many more could have, counting each failed flight as one that may
have raised it before it failed. It ends with the share of all such flights that could raise it,
at 95% confidence. For one of 100 that share is up to 4.7%. The flags no flight raised follow the
ellipses on one line with their own bound, since none of 100 still leaves a share of up to 3.0%. In the JSON these are
`flags` and `unraised_flags`, each with its `flights`, `failed` and `up_to`. This rocket has no parachute, so its landings aren't a prediction, and the note says so.

An ellipse's `heading` is the direction of its long axis, in degrees clockwise from true north.
It's written as a map's bearing is: three digits and a `T` for true, such as `089° T`. True north
isn't the north a compass shows. Magnetic north is more than 10° away from it in much of the
western United States. Every bearing `hpr` prints is from true north, the rail's heading and the
wind's direction too. So is every one it reads ([`--heading`](#the-launch)).

#### The options

Each dispersion is one [standard deviation](glossary.md#standard-deviation), zero by default,
which leaves its input at its nominal value. With none given, every flight is the nominal one,
and a note says so. [Choosing the numbers](monte-carlo.md#choosing-the-numbers) gives values to
start from, with their sources.

| option | one standard deviation of | the library's field (in radians for an angle) |
|---|---|---|
| `--mass-sd FRACTION` | each stage's mass without motors, as a fraction of it (for example, `0.02` for 2%) | `dry_mass_sd_fraction` |
| `--cg-sd M` | each stage's center of mass along the axis, m | `cg_sd_m` |
| `--drag-sd FRACTION` | the zero-lift [drag coefficient](glossary.md#drag-coefficient) | `drag_sd_fraction` |
| `--impulse-sd FRACTION` | each motor's [total impulse](glossary.md#total-impulse), its propellant with it | `impulse_sd_fraction` |
| `--burn-time-sd FRACTION` | each motor's burn time, at the same impulse | `burn_time_sd_fraction` |
| `--delay-sd S` | each motor's [ejection delay](glossary.md#ejection-delay), s | `ejection_delay_sd_s` |
| `--wind-sd FRACTION` | the wind's speed at every height | `wind_speed_sd_fraction` |
| `--wind-from-sd DEG` | the wind's direction, about `--wind-from` or the profile's | `wind_heading_sd_rad` |
| `--inclination-sd DEG` | the rail's angle above the horizon | `rail_elevation_sd_rad` |
| `--heading-sd DEG` | the rail's heading | `rail_azimuth_sd_rad` |
| `--deployment-lag-sd S` | each recovery device's lag after its trigger, s | `deployment_lag_sd_s` |

An option the run knows changes no flight is warned of and left off the `scattered, one standard
deviation each:` line. That's `--wind-sd` and `--wind-from-sd` when the wind is calm at every
height, as it is with neither `--wind` nor `--weather`; `--delay-sd` when no recovery device or
separation fires on a motor's timed ejection delay, as with a plugged motor; and
`--deployment-lag-sd` when no recovery device deploys. The JSON keeps the option in `dispersion`,
as given, and lists it in `idle_options`. With only such options given, the note says no input is
scattered. Other options that change nothing go uncaught, such as a lag on a device whose trigger
never fires.

`--runs N` sets how many flights, 1 to 100,000 (100 by default). `--seed N` picks the random draws
(0 by default). The same seed, design and options give the same flights, bit for bit, on one
platform, whatever the machine's number of cores. Before it flies, `hpr mc` refuses a negative
standard deviation, a run of no flights, and an export that isn't a `.csv`.

#### Exporting every flight

`--export runs.csv` writes one row a flight, in index order: what it drew, then what its flight
came to. Each number is written in the shortest form that reads back to the same bits. So a
spreadsheet or a script reading the file gets the run's own numbers. A number a flight doesn't
have is an empty cell.

Beside the CSV, `runs.meta.json` names the program that wrote it, the design, the configuration
and the seed. It also gives the number of flights, the dispersion, the bundled motor catalog's
as-of date, and the trust note `hpr mc` ends with (`kind` and `trust`). The CSV's header gives
each column in words with its unit in brackets, `apogee [m]` for `apogee_m`, as Python's
`MonteCarlo.to_csv` does. The table below gives the columns by the names Python's `run[...]`
takes:

| columns | what they hold |
|---|---|
| `index`, `outcome`, `failed_at`, `reason` | the flight's number from 0; `flown` or `failed`; for a failed flight, whether its draw made an impossible input (`inputs`) or the flight refused it (`flight`), and the error |
| `drag_scale`, `wind_speed_scale`, `wind_turn_rad`, `rail_elevation_offset_rad`, `rail_azimuth_offset_rad` | the factors and offsets drawn for the drag, the wind and the rail (1 or 0 for an input not scattered) |
| `stage_N_dry_mass_scale`, `stage_N_cg_shift_m` | each stage's, counted from 1 at the nose |
| `motor_N_impulse_scale`, `motor_N_burn_time_scale`, `motor_N_ejection_delay_offset_s` | each motor's in the configuration flown |
| `device_N_deployment_lag_offset_s` | each recovery device's, a tumble's always 0 |
| `termination`, `apogee_m`, `apogee_time_s` | why the flight ended, and its apogee above the site |
| `rail_exit_speed_m_s`, `tip_off_speed_m_s`, `max_speed_m_s`, `max_mach`, `max_dynamic_pressure_pa`, `max_acceleration_m_s2`, `max_descent_acceleration_m_s2`, `max_deployment_airspeed_m_s`, `min_static_margin_cal`, `min_flight_margin_cal`, `max_angle_of_attack_rad` | the flight's peaks, as `hpr sim --json`'s `summary` has them; `max_descent_acceleration_m_s2` is the opening shock, and `tip_off_speed_m_s` the [slower speed with one rail guide left](physics/metrics.md#heights), empty with fewer than two guides |
| `landing_time_s`, `landing_east_m`, `landing_north_m`, `landing_distance_m`, `landing_latitude_deg`, `landing_longitude_deg`, `ground_hit_speed_m_s` | where and when it landed; after a split with nothing left to burn, where the part that keeps the nose landed |
| `part_N_landing_time_s`, `part_N_landing_east_m`, `part_N_landing_north_m`, `part_N_ground_hit_speed_m_s` | for a staged flight, each dropped part's landing |
| `flags` | the [operating envelope](VALIDATION.md#operating-envelope)'s flags the flight raised, and [`unstable_under_power` or `unstable_without_margin`](physics/metrics.md#unstable-under-power), separated by `;`; empty for a flight that raised none, and for a failed one, whose flags aren't known: leave out the rows whose `outcome` is `failed` before taking a share, or count each as raising the flag for the most it could be |

The same table is `hpr_analysis::table::RunTable` in the Rust library.

#### What the output warns of

Failed flights are counted, never dropped. Each cause is printed once, with how many flights
failed so and the first one's index, its row in the export. The value in the line is the first
one's: flights whose errors differ only in the value each drew are of one cause. A flight can also
run without an error and never leave the rail, when its motor can't lift it. It isn't among the
failed, and has no apogee and no landing. A `warning:` line counts those flights, gives the largest
share of all such flights they could be at 95% confidence, and says if the nominal flight is one
(`never_left_the_rail` in the JSON). The
[operating envelope](VALIDATION.md#operating-envelope)'s flags, and the flag for a rocket
[unstable under power](physics/metrics.md#unstable-under-power), are counted over the flights.

The [known issues](VALIDATION.md#operating-envelope) in the simulator's drag, stability and flight path
are counted too. Each line says whether the nominal flight meets the issue and how many of the scattered
ones do: `warning: drag of the nominal flight and 100 of 100 scattered, issue #18: …`.

The two can differ. With the impulse scattered, a design whose nominal flight stays under Mach 1 can
pass it on some flights, and only those meet the issues of the drag faster than sound:
`warning: drag of 4 of 24 scattered flights, not the nominal one, up to 34.2% at 95%, first in flight 3,
issue #1513: …`. The message's figures are then the first such flight's, given by its index in the
export. The `up to` is an upper limit, at 95% confidence, on the share of all such flights that would meet
the issue.

Two details:

- #1264 is counted twice, once for a streamer past its drag's fit and once for a motor's curve flown
  as measured.
- In the JSON, `issue_counts` has each issue with its `flights`, `failed` and `up_to`. `failed` counts the flights
  that failed, each of which may have met the issue. `issues` has the nominal flight's alone.

`hpr sim`'s notes on the flight's own numbers are the nominal flight's, such as a fall from
apogee before a device opened, each beginning "the nominal flight:".

A staged flight can fail where its nominal flight flies, and is counted with its reason:

- A separation timed in seconds isn't scattered. So a flight whose drawn burn is longer still
  burns at it, which the simulator refuses unless the split may drop a burning motor. A
  separation at a burnout follows the drawn burn.
- A part dropped on the way up with nothing left to burn flies as a point, with only its open
  devices' drag. A separation or an ejection charge can drop it. If its device fired by the split
  but waits out a drawn lag, the part would climb through the lag with no drag at all. So the
  flight is refused.

`--json` prints all of it as one document, its schema
[`schema/cli/mc.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/mc.schema.json).

## Motors and conversion

`hpr motors` looks up, reads, fetches and searches motors. `hpr convert` turns motor and design
files from one format into another.

### `hpr motors`

The catalog the simulator looks motors up in is ThrustCurve.org's whole solid catalog, captured
October 28, 2026: 1,004 motors, from class 1/8A to class O. The 80 with no curve file that reads are
listed, with a closing note naming them, but `hpr motors show` and `hpr sim --motor` refuse them
([the whole catalog](physics/motor.md#the-whole-catalog)). A maker's name before the designation
picks one maker's motor (`Estes C6`), and `--json` gives each motor's `selector`, the name that
finds it alone. `hpr motors fetch` fetches a newer motor's curve from ThrustCurve.org into the simulator's cache, for `hpr sim` to
fly ([fetching a motor](#motors-from-thrustcurveorg)), and `hpr motors update` fetches the ones
its records show the bundle lacks ([newer motors](#newer-motors-and-the-bundles-date)). Or download its `.eng` or `.rse` file
([RASP and RockSim files](glossary.md#rasp-and-rocksim-files)) and show that.
`hpr motors search` lists the motors vendors have in stock, with their prices
([Motors you can buy](#motors-you-can-buy)).

#### Listing the catalog

`hpr motors list` lists the catalog. Three filters narrow it, and each one given must match:

- `--class` takes an [impulse class](glossary.md#impulse-class), such as `J`. A motor's class is
  the one its designation names, which certification levels go by, as `hpr motors search`'s is.
  On 22 motors the curve's total impulse falls in another class
  ([The whole catalog](physics/motor.md#the-whole-catalog)).
- `--diameter` takes a casing diameter in millimeters, such as `54`, and matches to a tolerance of
  0.5 mm (0.020 in).
- `--manufacturer` takes a maker as the `maker` column spells it (`AeroTech`, `Cesaroni`, `Loki`,
  `Estes`, `Quest`, `AMW`) or its full name (`Cesaroni Technology`), in any case.

A class or diameter the catalog has no motor for lists none, and exits with 0. A class that
doesn't exist, a diameter that isn't a positive number, or a maker the catalog doesn't know is
refused with status 1. A misspelt maker would otherwise look like a maker with no motors.

The figures are the catalog's, each worked out from the motor's default ThrustCurve.org curve
file ([The bundled motors](physics/motor.md#the-bundled-motors)), or its record's with no file. The size, masses and
delays come from its header, the rest from its curve. The table's head has two lines: each
column's name, and under it its unit. In the `delays` column, `P` (or
`1000`) means plugged: the motor has no ejection charge
([ejection delay](glossary.md#ejection-delay)). The delays are as the header writes them, which
can be fewer than the maker sells.

<!-- cli: example `hpr motors list --class J --diameter 54 --manufacturer Loki`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr motors list --class J --diameter 54 --manufacturer Loki
6 motors from ThrustCurve.org's solid motor catalog: every solid motor's record and every data file but a restricted one, captured October 28, 2026; size and delays from each motor's default file's header, the rest from its curve, or from ThrustCurve.org's record where no file of it is bundled.

designation  maker  class   diameter      length  impulse  average  burn  delays
                             mm (in)     mm (in)      N·s        N     s  s
J350-SF      Loki   J      54 (2.13)  327 (12.9)    986.5    378.7  2.60  0
J820-LW      Loki   J      54 (2.13)  327 (12.9)   1144.5    791.1  1.45  0
J525-LW      Loki   J      54 (2.13)  327 (12.9)   1118.7    568.0  1.97  0
J175-LW      Loki   J      54 (2.13)  327 (12.9)   1157.1    195.5  5.92  0
J300LR       Loki   J      54 (2.13)  327 (12.9)   1212.8    297.0  4.08  P
J670LB       Loki   J      54 (2.13)  330 (13.0)   1267.1    674.5  1.88  P
```

<!-- cli: end -->

#### A name several makers share

Several makers sell motors under one name. Roadrunner and Estes each make a `G80`, and `G80` is
also the common name of AeroTech's G80T and of others. `hpr sim --motor` never picks a maker for
you: it refuses the name and lists a name for each motor that finds it alone. That name is the
designation where that finds one motor, or the maker's short name and the designation where it
finds several:

```text
$ hpr sim rocket.ork --motor G80
error: `G80` matches several motors: 93G80-14A, Roadrunner G80, PML G80T, G80-LW, AeroTech G80T, Estes G80
help: give --motor one of those names, each of which names one motor alone, such as `--motor 93G80-14A`
```

Give one of them, such as `--motor "Roadrunner G80"`; the quotes keep the space. A name is refused this
way even when only one of its motors has a curve file, so it never flies a maker you didn't name.
Within one maker, a designation wins over another motor's common name: `D5` is Quest's D5, not its
D5-P. `hpr motors list --json` gives each motor's name that finds it alone as `selector`, and the
JSON of a flight names the motor and the curve file it flew by ThrustCurve.org's ids (`motor_id`
and `simfile_id`). Python's and Rust's `from_catalog` follow the same rule.

#### A name with its delay

**Give the motor and its delay apart: `--motor H128W --delay 14`, not `--motor H128W-14`.** A catalog
motor's name typed with its delay is refused, with each motor it could mean:

```text
$ hpr sim rocket.ork --motor H128W-14
error: no motor in the bundled catalog matches `H128W-14`; without its delay, `14`, it matches H128W
help: give the delay apart, `--motor H128W --delay 14`
```

It isn't flown as an H128W, because a name sets no delay and the charge would never fire. Some full
designations end as a delay does, and still fly. `168H54-10A` is a motor's own name. It flies, but its
`-10A` sets nothing: there is no charge until you add `--delay 10`. `hpr sim` doesn't check the delay you give against the ones the motor is
sold with. If the catalog lists your delay, in seconds, for none of the motors the refusal names, the
refusal says so. `H14-8` is one: the H14ST is listed as plugged, with no charge.

A delay here is the last part after a hyphen or a space. It's one or two digits, with or without an
`A` or a `T` after them (`14A`, `3T`), or `P`, `S`, `M` or `L`. A letter can also be part of another
motor's name, and then that motor flies: `G75-M` is AeroTech's G75M. The output's `motor:` line
names the motor that flew.

Some designations end as a delay does. Quest makes an `A8-3`, and `A8-3` is also the A8 of Estes or
of Southern Cross Rocketry with a 3 s delay. So the name alone is refused as shared by several makers.
Say which maker, and add `--delay` for either: `--motor "Estes A8" --delay 3` or
`--motor "Quest A8-3" --delay 3`.

Case doesn't count in a name, nor do most spaces and hyphens: `j-360` is the J360, and `K 940` the
K940. A space or a hyphen between two digits does count, so type `1266J760-19A`, not `1266J76019A`.
Up to release 0.2.2 a hyphen there didn't count, so `H14-8`
flew the H148R, with ten times the thrust of an H14
([ADR-464](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0464-a-delay-typed-after-a-motors-name.md),
on a delay typed after a motor's name).

#### A name that fits another motor's mount

A designation outranks a common name, but not when the common name's motor fits the mount
better. Cesaroni's `J360` is a 38 mm (1.5 in) motor, and `J360` is also the common name of its
54 mm (2.1 in) `1016J360-15A`. In a 54 mm (2.1 in) mount, `J360` could mean either, so `hpr sim --motor` refuses it and
lists both, each with its diameter. For a design whose mount has a 54.0 mm (2.13 in) bore:

```text
$ hpr sim rocket.ork --motor J360
error: in a mount of 54.0 mm bore, `J360` matches several motors: J360 (38 mm), 1016J360-15A (54 mm)
help: give `--motor 1016J360-15A` for the closest fit; a narrower one of them, flown in an adapter, can be given only by its .eng or .rse file, by its path
```

The help offers only names that fly in that mount and aren't refused in turn. No catalog name
picks the 38 mm (1.5 in) `J360` alone in a 54 mm (2.1 in) mount, so for one flown in an adapter,
give its `.eng` or `.rse` file, as ThrustCurve.org offers it.

The rule follows the one a `.ork` file's motor is read by, in
[ADR-302](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0302-every-motor-by-name.md)
§1 on looking a motor up by name, but it measures the motor against the mount's bore rather
than against the case the file draws. `--motor` looks at every motor sharing the name. It refuses
the name if one of them fits the bore closer than the motor the name gives, by more than 1 mm
(0.039 in) of room, or fits where the named motor doesn't. Here a motor fits when it is at most
1 mm (0.039 in) wider than the bore. That other motor must fly in the bore
by the design checks' rule, which allows a nominal 18, 24 or 29 mm case a fraction of a millimeter
over the bore and other sizes none. In a 38 mm (1.5 in) mount the same `J360` names the 38 mm
(1.5 in) motor alone, as the 54 mm (2.1 in) one doesn't fit.

A motor named with `--motor` more than 5% narrower than the bore, such as a 38 mm (1.5 in) motor
in a 54 mm (2.1 in) mount, flies centered with no adapter. A note says so. The adapter's mass is
left out: it would move the apogee, up or down, and for an adapter aft of the center of gravity
the margin reads high without it. 5% is more than the 1.6% a 3.00 in (76.2 mm) bore leaves a
75 mm case. It is less than the 17% between 24 mm (0.94 in) and 29 mm (1.14 in), the smallest
step between these sizes, in millimeters: 13, 18, 24, 29, 38, 54, 75 and 98. A motor the design
file holds gets no such note.

#### A motor's figures

`hpr motors show` takes a motor's name or a file's path. A name can be the full
[designation](glossary.md#motor-designation) (`1266J760-19A`) or the common name (`J760`), in any
case, with or without spaces and hyphens, except [between two digits](#a-name-with-its-delay). When several motors share a name, it shows each of them
(`hpr sim --motor` refuses such a name instead).
An argument ending in `.eng` or `.rse` is read as a file. Anything else is looked up by name.

It works each figure out from the thrust curve, the list of time and thrust points in the motor's
file:

- The [total impulse](glossary.md#total-impulse) is the area under the curve, with its points
  joined by straight lines. For a motor from a file it sets the
  [impulse class](glossary.md#impulse-class). A catalog motor's class is the one its designation
  names, which certification levels go by. Where the curve's total impulse falls in another class,
  as on 22 of the 1,004 motors, a line under the class names that one
  ([issue #1831](https://github.com/nrdptel/fusionspace-eridanus/issues/1831)).
- The [burn time](glossary.md#burn-time) is measured the [NFPA 1125](glossary.md#nfpa-1125) way.
  It runs from when the thrust first rises past a threshold, 5% of its peak, to when it last falls
  back to it.
- The [average thrust](glossary.md#average-thrust) is the total impulse divided by that burn time.
- The masses and the casing size are the catalog's, or the file's for a file, with ounces or
  pounds and inches in parentheses.
- The impulse class comes with its range of total impulse, written as NFPA 1125 and NFPA 1127 write
  it. Each class runs from just above the one below's top to twice it, such as
  J (640.01–1,280 N·s), the lower end exclusive. Classes past O, beyond the standards' table,
  carry on the doubling.
- The designation is read for what it names, as the maker writes it. `H170M` is class H, a
  nominal average thrust of 170 N, and propellant M.
- Where the measured average thrust, rounded to a whole newton, differs from the nominal one, both
  are shown.
- The letters joined to the thrust are the maker's code for the propellant. For a catalog motor,
  the propellant's name is the one ThrustCurve.org gives. A file names no propellant, so for a
  file the code is shown alone. Estes's and Quest's joined letters aren't a propellant, so none
  is read for them. The `T` of `A10T` marks the 13 mm case of a mini motor.
- Letters after a hyphen aren't read as the propellant. The same place holds a delay for one
  maker (AeroTech's `J350W-L`) and a propellant for another (Loki's `H125-CT`). The exception is
  the form Cesaroni's own files write, `131-G84-GR-10A`. Even there, a single delay letter, as in
  `131-G84-P` (plugged), isn't read.

For a catalog motor, the last lines give each curve file: its format, who measured it, its license,
and its [1% tolerance check](physics/motor.md#the-bundled-motors) with each figure's gap. `(flown)` marks the
one the motor flies. `hpr motors list` gives its figures, as a
[test](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-cli/tests/cli.rs)
checks.

<!-- cli: example `hpr motors show J760`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr motors show J760
1266J760-19A (Cesaroni Technology), from the bundled catalog
  impulse class    J (640.01–1280 N·s)
  total impulse    1267.3 N·s
  average thrust   758.2 N measured; 760 N nominal, as the designation names it
  peak thrust      938.6 N
  burn time        1.67 s, from 0.001 s to 1.672 s (NFPA 1125, 5% of peak)
  propellant       White Thunder, as ThrustCurve.org names it
  propellant mass  576.0 g (1.27 lb) of 1076.8 g (2.37 lb) loaded
  casing           54 mm (2.13 in) across, 329 mm (13.0 in) long
  delays           8 s, 10 s, 12 s, 14 s, 16 s, 18 s, 19 s
  curve file       https://www.thrustcurve.org/simfiles/5f4294d20002e9000000074a/ (flown)
                   RASP (.eng), from a certification test, public domain
                   passes the 1% check: total impulse +0.13%, average thrust +0.07%, burn time +0.08%
  curve file       https://www.thrustcurve.org/simfiles/5f4294d20002e9000000074b/
                   RockSim (.rse), from a certification test, public domain
                   passes the 1% check: total impulse +0.13%, average thrust +0.07%, burn time +0.08%

How far to trust it. Copied from ThrustCurve.org's curve file, downloaded October 28, 2026, not
measured by HPR Sim: the size, masses and delays from the file's header, the impulse, thrusts and
burn time from its curve, which can differ from the maker's rated figures. Each file is checked
against ThrustCurve.org's figures and OpenRocket's reading of its impulse and peak thrust, not
against the maker's data: checks of the file, not of the motor. The motor's printed data and its
maker's instructions come first, and the range safety officer decides.
More: https://hpr.fusionspace.co/pick-a-motor.html
```

<!-- cli: end -->

A motor file shows every motor in it, as one `.eng` or `.rse` file can hold several. The
repository holds the catalog's curve files to try, such as:

```bash
hpr motors show crates/hpr-motor/data/thrustcurve/curves/5f4294d20002e90000000724.eng
```

Some motor data is ambiguous. A delay of `0` can mean an ejection charge at burnout, or a plugged
motor with no charge. The simulator shows it as "0 (at burnout, or plugged)" and ends the output
with a warning. The Estes F15 in the catalog is one example. The warning's "RASP spec" is the
`.eng` format's description ([RASP and RockSim files](glossary.md#rasp-and-rocksim-files)).

A motor file's delays aren't flown, so you choose one:

- With no `--delay`, `hpr sim --motor` fires no motor charge, as if the motor were plugged.
- With `--delay 0`, it fires the charge at burnout.

#### Motors you can buy

`hpr motors search` lists the motors that U.S. vendors carry, with who has each one in stock and
at what price. The list comes from [motor.fusionspace.co](https://motor.fusionspace.co), a free
site that reads a dozen vendors' public listings every hour. It covers AeroTech, Cesaroni and Loki
motors of class D and up. [Motor stock and prices](motor-stock.md) says what it publishes and how
the simulator reads it. Five filters narrow the list, and each one given must match:

- `--in-stock` keeps the motors at least one vendor has in stock.
- `--class` takes an [impulse class](glossary.md#impulse-class), such as `L`.
- `--diameter` takes a diameter in millimeters, such as `54`, and matches to a tolerance of
  0.5 mm (0.020 in).
- `--manufacturer` takes `AeroTech`, `Cesaroni` or `Loki`, or the full name the site uses
  (`Cesaroni Technology`, `Loki Research`), in any case.
- `--max-price` takes U.S. dollars, such as `150` or `149.99`. It keeps the motors in stock whose
  price for one motor, at the cheapest vendor with it in stock, is at most that. A motor sold in
  a pack counts at the pack's price divided by its size. The site works that out, to the cent
  ([What the site publishes](motor-stock.md#what-the-site-publishes)). `--max-price` never keeps
  a motor with no such price. A motor out of stock has none. Nor does one whose cheapest vendor
  shows no price, or prices it in another currency than U.S. dollars. Every vendor's price was in
  dollars on the recording.

The motors come cheapest first, by that price. Those with no such price, including every motor
out of stock, come last, by maker and designation.

A filter that can't match anything real is refused with status 1, as `hpr motors list` refuses
one. That's a class that doesn't exist, a maker the site doesn't cover, or a price that isn't
dollars and cents. A list with nothing in it exits with 0. When `--max-price` leaves nothing, the
last line names the cheapest motor in stock that the other filters keep, and its price. So you
know what one costs.

The list is fetched and saved as `hpr weather`'s answers are
([Online, offline, and saved answers](#online-offline-and-saved-answers)). The first search
fetches it over HTTPS and keeps a copy in the simulator's cache folder. A search within the hour
reads the copy, and `--offline` reads the copy however old it is. `--from FILE` reads a list
saved earlier, the site's `motors.json` or `in-stock.json`. It touches neither the network nor
the cache.

`--in-stock` and `--max-price` keep only motors in stock, so with either the simulator fetches
the site's list of motors in stock (about 1 MB). Otherwise it fetches the whole list (about
1.6 MB). The two are saved separately. Offline, a search of motors in stock reads the whole
list's copy when it has no copy of the in-stock one. A search of every motor needs the whole
list's copy.

Every list, even an empty one, carries two credit lines under its first two lines. The first is
the site's, "Motor stock data from motor.fusionspace.co", which its data license (CC BY 4.0)
asks for. It comes with the site's caution to check stock and price on the vendor's own page
before relying on them.

The second is ThrustCurve.org's, since the motors' figures (impulse, average thrust, burn time)
are its published values. The site repeats them ([Credit and terms](motor-stock.md#credit-and-terms)).
The JSON output carries both in `attribution`. Keep them wherever you show the list.

This reads the list of motors in stock that the tests use, recorded at 07:07 UTC on 1 October
2026. It keeps the L motors in stock at up to \$300 each:

<!-- cli: example `hpr motors search --in-stock --class L --max-price 300 --from crates/hpr-net/tests/fixtures/replay/motor-finder-in-stock.json`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr motors search --in-stock --class L --max-price 300 --from crates/hpr-net/tests/fixtures/replay/motor-finder-in-stock.json
4 motors (in stock, class L, at most $300.00 each) in motor.fusionspace.co's list built 2026-10-01T07:07:29Z.
Read from motor-finder-in-stock.json
Motor stock data from motor.fusionspace.co, licensed CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). It is aggregated from public vendor listings and ThrustCurve.org, provided as is, with no warranty. Check stock and price on the vendor's own page before relying on them
Motor data and thrust curves courtesy of ThrustCurve.org, https://www.thrustcurve.org/

designation  maker     class   diameter  impulse  average  burn    each    pack  vendor
                                mm (in)      N·s        N     s     USD  motors
L1520T       AeroTech  L      75 (2.95)   3715.9   1567.8  2.36  260.99       1  Balsa Machining Service
L850W        AeroTech  L      75 (2.95)   3646.2    850.0  4.42  282.74       1  Sirius Rocketry
3419L645-P   Cesaroni  L      75 (2.95)   3419.8    644.8  5.30  286.36       1  Performance Hobbies
3683L851-P   Cesaroni  L      75 (2.95)   3683.2    849.1  4.34  290.39       1  Animal Motor Works
```

<!-- cli: end -->

`each` is the price of one motor, in US dollars as the line under the head says, and `pack` how
many motors come in the pack, both at the vendor named last. A motor out of stock shows `-` for
both and `out of stock` for the vendor. A vendor that shows no price gives `-` under `each`. A
price in another currency names it in its own cell, such as `282.74 CAD`, and the head's `USD`
doesn't apply to that cell. The full product page is in the JSON output (`cheapest_in_stock.url`).
At \$150, the same recording lists nothing:

<!-- cli: example `hpr motors search --in-stock --class L --max-price 150 --from crates/hpr-net/tests/fixtures/replay/motor-finder-in-stock.json`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr motors search --in-stock --class L --max-price 150 --from crates/hpr-net/tests/fixtures/replay/motor-finder-in-stock.json
0 motors (in stock, class L, at most $150.00 each) in motor.fusionspace.co's list built 2026-10-01T07:07:29Z.
Read from motor-finder-in-stock.json
Motor stock data from motor.fusionspace.co, licensed CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/). It is aggregated from public vendor listings and ThrustCurve.org, provided as is, with no warranty. Check stock and price on the vendor's own page before relying on them
Motor data and thrust curves courtesy of ThrustCurve.org, https://www.thrustcurve.org/
None costs $150.00 or less: of the 20 motors in stock the other filters pass, the cheapest is AeroTech L1520T at $260.99.
```

<!-- cli: end -->

> **How far to trust it.** `hpr motors search` gives back the site's values unchanged. It reads
> the list with the same checks the library makes on every answer from the site
> ([What the simulator refuses](motor-stock.md#what-the-simulator-refuses)). Offline tests check its
> lists against recordings.
>
> Fetching online isn't tested automatically. Whether a vendor really has a motor at that price is
> the vendor's to say. A list fetched now, or read from a copy under an hour old, can be up to two
> hours behind the vendors' pages. A list read with `--offline` or `--from`, or after a failed
> fetch, is as old as the "built" time on its first line.
> See [how far to trust the stock list](motor-stock.md).

The tests in
[`crates/hpr-cli/tests/motors_search.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-cli/tests/motors_search.rs)
run `hpr motors search` offline on the recorded lists, from the file and from the cache. They check every motor
it lists, and their order, against the recording's own JSON, filtered by the test itself, not by
the simulator's code. With one L motor's price edited in a copy to \$149.99, just under the limit, the
`--max-price 150` search lists exactly that motor.

#### Motors from ThrustCurve.org

`hpr motors fetch NAME` finds a motor on [ThrustCurve.org](glossary.md#thrustcurveorg) and keeps
its curve in the simulator's cache ([Where the cache lives](online-data.md#where-the-cache-lives)).
`hpr sim` then flies it with no network. It's for a motor the bundled catalog lacks; `hpr sim`
fetches on its own too, so it matters most before a trip with no signal. This
is ThrustCurve's data, as its contributors uploaded it. The simulator checks that a file makes a
motor it can fly, not that its curve is right.

- **Before a trip.** For a `.ork` motor the catalog lacks, run the command `hpr sim --offline`
  prints for it, which names the file's manufacturer (`hpr motors fetch --manufacturer MAKER
  NAME`), or fly the design once online; either fills its cache. Without `--manufacturer`,
  `hpr motors fetch NAME` fills the cache for `hpr sim --motor NAME` instead.
- **Which motor.** `NAME` is a [designation](glossary.md#motor-designation) (`F27R/L`) or common
  name (`F27`), as ThrustCurve.org spells it. `--manufacturer` adds the maker, by name or
  abbreviation. ThrustCurve matches a designation exactly, any case. If no motor has it, the
  simulator asks for the common name. Exactly one motor must answer: `J450` names four makers'
  motors, and the refusal lists them, so give the designation or `--manufacturer`. A hybrid is
  refused, as the simulator flies solid motors only.
- **Which curve.** A motor can have several curve files. The simulator takes the first RASP
  (`.eng`) file that makes a motor it flies, ranked by who measured it. A certification test
  comes first, then the manufacturer, then a user, then a file that names no source. With none,
  it takes a RockSim (`.rse`) file the same way. A file that holds a second motor, even one that
  can't be read, is passed over, as the motor that reads may not be yours. A file whose masses are
  too far from ThrustCurve's record of the motor draws a `warning:`
  ([what is checked](physics/motor.md#a-motor-from-a-file)).

  `--file ID` takes the file with that id, from `hpr motors fetch`'s `curve file` line, first,
  when the motor has it and it reads. An offline refusal's command names it when the flight asks
  for a file. The output names the file, who measured it
  and its license, as ThrustCurve states them, and ThrustCurve's credit.
- **OpenRocket's curve for a `.ork` motor.** ThrustCurve can hold several files of one motor with
  different curves. OpenRocket may fly another than the first by that order. The Estes A8's first
  certification file burns for 0.536 s, and the one OpenRocket's examples fly burns for 0.73 s.

  A `.ork` records which curve OpenRocket flies by a [digest](glossary.md#digest), a fingerprint
  of the curve. `hpr sim` keeps a table from digest to the ThrustCurve file with that curve, for
  1,142 of the 1,228 solid digests in OpenRocket 24.12's database
  ([the motor a design file names](physics/motor.md#the-motor-a-design-file-names)). It takes that
  file first, from the bundled catalog or when it is fetched. A fetched motor's note says so.

  A bundled motor whose digest isn't in the table flies the catalog's own choice of file, and a
  `warning:` says its thrust and masses may not be the ones OpenRocket flies.

  A fetched motor whose digest isn't in the table flies the file by the order above, and its note
  says it may not be OpenRocket's curve. Where the table does name a file, an offline refusal's
  command carries it as `--file`. Offline, a named file the cache lacks is given up for the usual
  order's, with the same note.
- **Offline.** `--offline`, or `HPR_OFFLINE=1`, reads the cache alone, a copy of any age; with
  none, it fails with exit status 1. Online, a copy a day old is fetched again, and kept
  if the network fails or ThrustCurve.org refuses.
- **When ThrustCurve.org refuses.** It may want a key, or have had too many requests. The message
  says which, and how to fly without it. An address that refuses is asked once, or twice after a 429 or a 503 that asks for a wait of ten
  seconds or less. After a wanted key or too many requests, the command asks it nothing more until any wait it asked for is over ([When a service refuses](online-data.md#when-a-service-refuses)).
- **What goes to ThrustCurve.org.** `hpr sim --motor` reads a path that ends in `.eng` or `.rse` from your disk. Any
  other text goes to ThrustCurve.org only if it's written as a motor's name is, since a path can hold your
  name. A motor's name has a slash only in a fraction (`1/2A3`), between two propellants in capitals (`F27R/L`)
  or in its maker's name (`AMW/ProX`), and no ending such as `.txt`. A maker's name, typed or in a design, has a
  rule of its own like it. So `~/motors/H128W` and `H128W.txt` are refused, as are a blank name and an option in
  the quotes (`"H128W --delay 14"`). Plain words, such as a folder's name typed alone, are
  sent, and so are a folder and file in capitals that spell a motor (`K54MM/AB`). `hpr motors fetch`
  has the same rule.
- **If the motor can't be saved,** `hpr motors fetch` shows the motor and fails with exit status 1, as it may not
  fly offline. With `--json` it still prints the motor's document, whose `not_saved` says why. `hpr sim` flies it, and says so on a line under the motor's.

Printed online on October 4, 2026, pasted by hand (not run in CI) and edited to today's format:

```text
$ hpr motors fetch F27R/L
F27R/L (AeroTech), from ThrustCurve.org: fetched now
  curve file       5f4294d20002e90000000372, RASP (.eng), from a user, no license stated
  case             29 × 83 mm (1.14 × 3.3 in)
help: the bundled catalog has F27R/L too, and `hpr sim --motor` flies the catalog's curve
Motor data and thrust curves courtesy of ThrustCurve.org, https://www.thrustcurve.org/
```

Offline with nothing cached, it says what to run:

<!-- cli: example `hpr motors fetch H128W --offline`, exits 1; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr motors fetch H128W --offline
error: H128W is not in HPR Sim's cache of ThrustCurve.org, and the run is offline
help: with a network connection, `hpr motors fetch H128W` fetches it into the cache
$ echo $?
1
```

<!-- cli: end -->

The curves `hpr motors fetch` downloads aren't bundled. The simulator ships ThrustCurve.org's
solid catalog as of October 28, 2026
([the decision record on bundling it](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0288-every-solid-motor-ships-in-the-package.md)).
[The decision record on fetching motors](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0154-motors-fetched-from-thrustcurve-by-name.md)
has the reasoning for the fetch. Each file carries its contributor's own license.
ThrustCurve.org grants no license for its motor records; the project uses them as published facts,
with credit ([the decision record on ThrustCurve.org's records](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0287-thrustcurve-orgs-motor-records-used-as-published-facts.md)).

#### Newer motors and the bundle's date

`hpr motors update` says what the bundled catalog holds: the date of its ThrustCurve.org
snapshot, its motors and files, how many files pass [the 1% tolerance check](physics/motor.md#the-whole-catalog)
against their motor's record (and how many motors have at least one such file), and the bytes
compiled in.
ThrustCurve.org listed no motor newer than the bundle on October 29, 2026
([the decision record on the update](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0307-newer-motors-by-comparing-the-whole-catalog.md)),
so the online path below is tested only on its recorded answers of that day, with one motor and one file
taken out of the bundle; it hasn't yet found a real new one.

Online, it asks ThrustCurve.org for its whole solid catalog, or reads an answer under a day old
from the cache. It downloads a motor's files only if the bundle lacks the motor, ThrustCurve.org
lists a different number of files for it, or its record was updated on or after the snapshot's
date. Each motor or RASP or RockSim file the bundle lacks is fetched into the cache, and the
commands that find it there are printed:

- A new motor is read offline by name, `hpr motors fetch NAME`, and `hpr sim DESIGN --motor NAME`
  flies it, DESIGN being your design file. If the bundle has a motor by that name, `hpr sim
  --motor` looks there first and never reads the cache, so no `hpr sim` line is printed; that
  case, and a name several makers share, give the maker: `hpr motors fetch --manufacturer MAKER
  NAME`.
- A newer file of a bundled motor is only cached: `hpr sim --motor` keeps flying the bundled
  file, and `hpr motors fetch --file ID` shows the new one.
- A fetched curve is a contributor's upload, as in [fetching a motor](#motors-from-thrustcurveorg).
  The simulator checks that it makes a motor it can fly, and `hpr sim` warns when it flies a curve
  more than 1% from the record. The comparison with ThrustCurve.org's statistics code doesn't
  cover it.

A file swapped for another under the same motor, with the file count and date unchanged, isn't
found. `--json` prints the same as one document. On a slow network it stops after 11 minutes at most.
What it read is saved for a day, so running it again goes on from there. Online with the network down, it reads the
answers an earlier update cached, or fails with help naming the bundle's date if one is missing.
With `--offline` it never asks the network: it reads what an earlier update cached, or with any
answer missing names the bundle's date and succeeds:

<!-- cli: example `hpr motors update --offline`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr motors update --offline
The bundled catalog: ThrustCurve.org's solid motors as of October 28, 2026
  motors           1004, 924 with a file that reads
  files            1701, and 5 left out
  passing          412 files within 1% of their records, of 239 motors
  size             4.2 MB (4196056 bytes)
note: offline, with no whole update cached; online, `hpr motors update` looks for motors and files newer than October 28, 2026
Motor data and thrust curves courtesy of ThrustCurve.org, https://www.thrustcurve.org/
```

<!-- cli: end -->

### `hpr convert`

`hpr convert` writes a motor as a RASP `.eng` file or a RockSim `.rse` file, the two formats
ThrustCurve.org offers ([RASP and RockSim files](glossary.md#rasp-and-rocksim-files)). It writes a
design as a `.ork`, `.hpr` or `.hprz` file ([converting a design](#converting-a-design)). Give it the
file to read and the file to write. The extensions pick the formats. It reads a motor file, or a
motor of the bundled catalog by its name:

```bash
hpr convert H170M H170M.eng
```

A catalog motor is written with the size and masses the catalog gives, the ones the simulator
flies. Where its curve file's header says otherwise, a warning says so. Written as `.rse`, the
figures worked out from them are rescaled to match, and a warning says that too. Those are the mass
fraction, the specific impulse, and the mass and center of gravity at each point. The delays are
the curve file's, which can differ from the ones `hpr motors show` lists.

After the line naming the program, the file says where the curve came from. The line is "Copied
from the bundled motor catalog as of" the catalog's date, written YYYY-MM-DD, "the day its curve
files were downloaded". It's a `;` comment in `.eng` and an XML comment in `.rse`. A motor read
from a file gets no such line.

Converted again, a `.eng` file keeps the line as one of its comments. A `.rse` file's reader skips
XML comments, so it isn't carried on. An existing file of the output's name is replaced, but never
the file being read. To rewrite a `.eng` file in the simulator's layout, convert it to a new `.eng`
file name. Here the Estes F15's `.rse` file, from the catalog's curves, becomes a `.eng` file:

<!-- cli: example `hpr convert crates/hpr-motor/data/thrustcurve/curves/5f923edb1bca5800041716ab.rse F15.eng`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr convert crates/hpr-motor/data/thrustcurve/curves/5f923edb1bca5800041716ab.rse F15.eng
read   5f923edb1bca5800041716ab.rse
wrote  F15.eng: F15
warning: on line 3, in engine "F15", delay 0 in "0,4,6,8" is ambiguous: the RASP spec means an ejection charge at burnout, but files mostly mean plugged. A motor file's delays aren't flown: with none chosen, no motor charge fires, as if plugged. For a charge at burnout, choose a delay of 0 (`hpr sim --delay 0`, or `delay_s=0` in Python)
warning: in F15, a .eng maker is one word, so "Estes Industries, Inc." is written "Estes_Industries,_Inc."
warning: in F15, the comments' blank lines and the spaces that end their lines were left out: a .eng comment is one line of text
warning: in F15, Type, auto-calc-mass, auto-calc-cg, avgThrust, peakThrust, throatDia, exitDia, Itot, burn-time, massFrac, Isp, m, cg were left out: a .eng file has no place for them, and no number HPR Sim works out depends on them. HPR Sim works a motor's mass and center of gravity out from its curve and masses itself
```

<!-- cli: end -->

#### What a conversion keeps

Both formats give a motor's name, maker, diameter and length, its loaded and propellant masses, its
delays, and its [thrust curve](glossary.md#thrust-curve). The curve, the size and the masses are
kept. Converting a file and converting the result back gives each of them again, bit for bit, as
the simulator reads the file. A mass of 16 or 17 digits is the exception (below). The formats write
some things differently, and `hpr convert` translates:

| | `.eng` | `.rse` |
|---|---|---|
| masses | kilograms | grams |
| delays | `6-10-14` | `6,10,14` |
| a plugged motor's delay | `P` | `1000` |
| the curve's first point, zero thrust at ignition | left out | written |
| a name or maker of several words | joined by `_` | as it is |

Masses move between kilograms and grams by moving the decimal point, not by multiplying, which
would round. In a computer's arithmetic, `0.0041`&nbsp;kg times 1,000 is `4.1000000000000005`, while
moving the point gives `4.1`. A mass written with 16 or 17 digits may still change in its last
digit. A warning says so. Of the 32 first bundled files, two masses written with 17 digits are the only
ones that don't come back bit for bit; each carries the warning
([test](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-motor/src/convert.rs)).

A flight turns a `.rse` file's grams into kilograms by dividing by 1,000, and the catalog's by
multiplying by `0.001`. So the same motor flown from a `.eng` file and from its converted `.rse` can
differ in a mass's last digit, a part in $10^{16}$.

Some things come back written differently, though they mean the same:

- Delays spelled `p`, `1000` or with spaces come back in the table's spelling. The simulator
  reads them as the same delays.
- A name or maker of several words comes back with `_` between the words, in any `.eng` file
  `hpr convert` writes. A `.eng` header is seven fields split by spaces, and OpenRocket 24.12
  refuses one of eight ([the script](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/motor_files.py) checks it). A warning says so.
- A `.eng` motor whose delays are `-`, which names none, is written to `.rse` without delays, so
  converting it back to `.eng` needs `--delays`.
- Comments lose their blank lines and the spaces ending their lines, and comments after a `.eng`
  file's last motor are dropped. A warning says so.

A `.rse` file also gives figures a `.eng` file has no place for. They're the motor's type, its
total impulse, average and peak thrust, burn time, mass fraction,
[specific impulse](glossary.md#specific-impulse), and nozzle throat and exit diameters. Two flags
say whether RockSim works the mass and center of gravity out itself. The file gives both figures
at each point of the curve. The simulator doesn't use them for a solid motor. It works the mass and
center of gravity out from the curve and the masses, whichever format it reads.

Going to `.eng`, they're dropped, and a warning names them. Going to `.rse`, they're filled in the
way ThrustCurve.org's `.rse` files are. The total impulse comes from adding up the curve, and the
remaining propellant falls in step with the impulse delivered. The center of gravity is at half the
length, both flags are set, and the type is `unspecified`. The rules, and the counts of real files
behind them, are in the [`.rse` format notes](format/rse.md#writer-policy-strict-round-trip-stable).

`hpr convert` refuses to write a hybrid motor as `.eng`, which couldn't mark it as a hybrid (the
simulator models solid motors only). A `.eng` header must give delays. So a `.rse` motor without
them is refused until `--delays` gives them, such as `--delays P` for a plugged motor. `--delays`
fills only the motors that give none.

**Other programs.** OpenRocket 24.12 opens all 32 files `hpr convert` writes from the curves
first bundled; the rest of the catalog's files aren't tried yet
([issue #1002](https://github.com/nrdptel/fusionspace-eridanus/issues/1002)). A [script](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/motor_files.py) compares what OpenRocket reads from each converted file with what it
reads from the original. It compares the name, the maker as OpenRocket names it, the type, and
the diameter and length. It also compares the launch and burnout masses, the curve's points and
the delays. 29 of the 32 read the same.

- Two are `.rse` files that say the motor is reloadable or single-use. A `.eng` file can't say
  it, so OpenRocket reads the converted files' type as unknown. HPR Sim flies both types alike.
- The third is the Aerotech G69N's `.eng` file, which writes its plugged delay as `1000`.
  OpenRocket reads no delay from that original, but a plugged motor from the converted `.rse`.
  HPR Sim reads both as plugged, so the difference is in OpenRocket's reading of the original, not
  in what `hpr convert` wrote.

The project's automated tests don't run the script, as they have no OpenRocket.

#### Converting a design

Given design files, `hpr convert` takes a design between OpenRocket's `.ork` and
[the HPR design format](format/hpr.md). That format is `.hpr`, one JSON document, or `.hprz`, a zip
archive of the document with other files beside it. The extensions pick the formats, any of the
three to any.
Here one of the repository's public designs becomes a `.hpr`:

<!-- cli: example `hpr convert validation/fixtures/ork/loft-demo/demo-multi-config.ork demo.hpr`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr convert validation/fixtures/ork/loft-demo/demo-multi-config.ork demo.hpr
read   demo-multi-config.ork
wrote  demo.hpr: "Loft Demo 38mm — motor comparison", 2 motor configurations, HPR design format 0.2
warning: in openrocket/rocket/stage[0]/bodytube[1]/innertube[2], H128W's curve file 5f4294d20002e9000000000d is more than 1% from ThrustCurve.org's figures for it: total impulse +2.82%, average thrust +19.49%, burn time -8.48%
warning: in openrocket/rocket/stage[0]/bodytube[1]/innertube[2], G40W's curve file 5f4294d20002e90000000463 is more than 1% from ThrustCurve.org's figures for it: total impulse +1.94%, average thrust +13.72%, burn time -10.50%
```

<!-- cli: end -->

The document holds everything the simulator read from the `.ork`, including what it doesn't model.
So `hpr convert demo.hpr demo.ork` writes the `.ork` the simulator would write from the original,
byte for byte. `hpr sim demo.hpr` flies it to the same flight as the `.ork`. That holds for a
document left unedited. The motors are held twice, and an edit to one list and not the other is
warned of when the `.ork` is written ([what the format leaves out](format/hpr.md#what-is-not-there-yet)).
A color or a ring's count kept from the `.ork` goes back on the part with the same id. It is left
out, with a warning, when the edited document no longer has that part, or has it as another kind
of part ([editing a document by hand](format/hpr.md#reading-and-writing-one)). A document of
an older version of the format is migrated as it's read, and the output says from which version.

`hpr sim` may refuse `--motor` for a version 0.1 document, which didn't record whether the rocket
was read exactly as written. Converting the `.ork` again fixes that
([versions](format/hpr.md#versions)).

`--attach` adds a file to a `.hprz`, once for each file: a flight log, a photograph, anything, up
to 256 MiB for the whole container. Each goes at the top of the container, under its file name. A
name the container can't hold, such as `CON.txt`, is refused
([the container's name rules](format/hpr.md#the-container-hprz)). Converting a `.hprz` to a `.hprz`
keeps its attachments, and adds any `--attach` names. Converting one to a `.hpr` or a `.ork` leaves
its attachments out, and a warning names each.

With `--json`, the output
([`convert.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/convert.schema.json))
gives:

- the files read and written, with their formats;
- the rocket's name, and how many motor configurations the design holds;
- the version of the format the input was migrated from, if it was;
- the attachments written into a `.hprz`;
- the warnings: the `.ork` reader's, the `.ork` writer's, and each attachment left out.

## Logs and weather

`hpr analyze` reads an altimeter's flight log, `hpr compare` sets one against a simulation of it, `hpr fit` fits the simulation to it, and `hpr weather` writes the air and wind over a launch site.

### `hpr compare`

`hpr compare` sets a flight log against a simulation of that flight. It takes the log, then the design, its
motor and the launch as `hpr sim` takes them. It prints how far the logged height and speed lie from
the simulated, phase by phase, and each reading beside the simulation's. `--json` adds every sample's residual.
The warnings of each [known issue](VALIDATION.md#operating-envelope) the simulated flight meets follow the
result on the error stream, as `hpr sim` gives them, and `--json` holds them as `issues`.
Before them come those of the log's readings it shows, the comparison's own and the smoothed
speeds': `reading_issues`, `comparison_issues` and `speed_issues` in `--json`
([what it warns of](comparing-a-flight.md#what-it-warns-of)). After the
notes come the design's, the motor file's and the weather profile's warnings, as `hpr sim` gives
them, `warnings` in `--json`. Among them is one for a simulated flight that is
[unstable under power](physics/metrics.md#unstable-under-power): its apogee is not a prediction.
A log from another logger is read by `--mapping` or `--layout`, as `hpr analyze` reads it.
[Comparing a flight with its simulation](comparing-a-flight.md) says how to read the result.

```text
hpr compare flight.pf2 rocket.ork --motor CTI-J350 --wind 4
```

`--plot flight.svg` draws the log's altitude and vertical speed beside the simulation's, as designed
and, where you give its conditions, on the launch day. The launch day's air and wind come from `--launch-time` (Open-Meteo's archive
at the site), `--weather`, or values entered: `--wind`, `--temperature` and `--pressure`
([Draw it](comparing-a-flight.md#draw-it)).

```text
hpr compare flight.csv rocket.ork --motor CTI-J350 --elevation 1401 --launch-time log --plot flight.svg
```

### `hpr fit`

`hpr fit` fits a design's simulation to its flight's log by least squares. It takes the log, then the
design, its motor and the launch, as `hpr compare` takes them, with the same options but `--plot`.
It prints what it read from the log, each with its source and whether it was measured or derived.
Then it prints the drag scale, the impulse scale, the burn time scale, the wind and the structure's
mass scale, each with its 90% interval or why it has none, and what the fit was told before the log.
[Fitting a simulation to a flight](fitting-a-flight.md) says how to read the result.

```text
hpr fit flight.pf2 rocket.ork --motor CTI-J350
```

The launch day's air and wind come from `--launch-time`, `--weather`, or values entered. The wind
given, averaged over the climb, is what the fit is told of the wind before the log. On a log with
no latitude and longitude it is raised to the minimum, 5.16 m/s (16.9 ft/s), if it is slower
([why](fitting-a-flight.md#the-wind-on-a-log-of-height-alone)).

```text
hpr fit flight.pf2 rocket.ork --motor CTI-J350 --wind 4 --temperature 28
```

The drag scale's interval fails one of its tests on synthetic flights, so it prints with a caveat
that says which way it errs ([the caveat](fitting-a-flight.md#the-caveat)). On a log with latitude
and longitude the fit scans the wind for a second answer before it settles. Where a search ended
past the scan's limit of 12 m/s (27 mph) and fits the log better, a caveat says so, and `--json` gives it
as `wind_past_scan`
([the wind on a log with a track](fitting-a-flight.md#the-wind-on-a-log-with-a-track)). The warnings of each
known issue the fitted flight meets follow the result, as `hpr sim` gives them. Before them come
those of the log's liftoff and apogee, which the fit's window rests on, and the fit's own:
`reading_issues` and `fit_issues` in `--json`. After the notes come the design's, the motor file's and
the weather profile's warnings, `warnings` in `--json`
([the warnings](fitting-a-flight.md#the-warnings)). They say too where the fitted flight is
[unstable under power](physics/metrics.md#unstable-under-power), so that its apogee is not a prediction. A fitted value
outside the range the intervals were tested over prints with a `†`
([the mark](fitting-a-flight.md#the-mark-on-a-value-outside-the-tested-range)). A log with no
apogee, a flight that separates and a log no flight of the design passes through are refused, each
with its reason ([When it refuses](fitting-a-flight.md#when-it-refuses)). `--json` prints the
document that `schema/cli/fit.schema.json` describes.

### `hpr analyze`

`hpr analyze` reads the log an altimeter recorded during a flight. It prints what the log says:
when the rocket lifted off, how high it went, how fast it climbed, and when it landed. It needs
only the log. It takes no design file and runs no simulation. So it answers "what did my rocket
do?" for anyone who flew one, whatever they designed it in. Each reading comes with a bound and,
where it can, a 90% interval, and the last rows are the smoother's apogee and health card
([what they mean](reading-a-flight-log.md#the-90-intervals-and-the-health-card)). After the
readings, a `warning:` line on the error stream names each known issue the readings meet
([warnings that name an issue](physics/log-readings.md#warnings-that-name-an-issue)), then each
one the smoothed apogee meets ([the smoother's warnings](physics/smoother.md#its-warnings)).
`--json` holds them as `reading_issues` and the `smoother`'s `issues`. The row under the
apogee's names the change where the altimeter's own temperature moved more than 3 K from its pad
value before apogee, or faster than 1 K/s
([the altimeter's own temperature](physics/log-readings.md#the-altimeters-own-temperature)).
`--json` holds its figures as `sensor_temperature`.

It reads each layout HPR Sim knows by that layout's own reader. Another logger's file is read by a
JSON file you write for it ([Reading your own logger](your-own-logger.md) works one through). A
table is read by a column mapping, `--mapping`. Binary records, or a serial console's capture of
them, are read by a record layout, `--layout`. The readers cover these
([the layouts read](format/flight-logs.md)):

- PerfectFlite's `.pf2` logs, the Pnut's, the StratoLogger's and the StratoLoggerCF's
  ([the format](format/pf2.md))
- AltOS's CSV
- the Featherweight Raven's FIP CSV
- the Blue Raven's, the RRC3's and Eggtimer's CSV
- an Eggtimer TRS's terminal text
- PerfectFlite's exports and older `.pfa`
- AltimeterCloud's and Entacore AIM's CSV
- AerospaceNU's SillyGoose logs and its flight computer board's CSV and ground station text
- Silicdyne Fluctus's CSV
- the ARTS2's interpreted data
- a phone app's `launch` CSV
- an Eggtimer's download saved as RTF
- the Raven's `.FIPa` and the RRC3's `.rff` raw downloads
- the Featherweight app's flight summaries
- the R-DAS's raw text
- AltOS's radio telemetry and its `.eeprom` raw downloads
- the ARTS2's `.odf` and raw CSV
- Missile Works' RTx tracker's `.rtx` file and exports
- tables whose headers state their units
- the sheets of an Excel workbook
- binary records by a layout the caller states
- a Blue Raven's USB download
- a course's Teensy data logger
- one team's radio telemetry packets
- a Raven FIP export pasted below no header
- an AltiMAX's `.xls` export
- an AltiMAX's `.ALS` file
- Entacore AIM's `.xtra` files and raw dumps
- a MARSA altimeter's download
- AltOS's radio telemetry decoded to a table
- AltOS's CSV re-saved by a spreadsheet or cut to its columns
- tables whose headers state too little, by a column mapping
- GPS tracks

A workbook's sheets and a raw dump's recordings are read one at a time
([A file of several records](#a-file-of-several-records)). A zip archive is refused. Unpack it and
give the log inside. Formats no sample holds are
[listed as needing samples](format/flight-logs.md#formats-that-need-samples)
([evidence row G9](evidence.md#g9)).

`hpr analyze` takes its readings from any log's barometric altitude or pressure, whichever logger
wrote it ([readings on every logger](decisions-and-roadmap.md#m7-2b)). It states a bound on each.
A GPS track gives none: a receiver's height lags and drops out too much to bound
([the height track](physics/log-readings.md#the-height-track)).

Near the speed of sound a barometer reads the air wrongly. So the top speed is withheld as
`transonic` once the climb reaches 227.7 m/s (747 ft/s). That's Mach 0.8 in the coldest air the
bounds allow below 20 km (12 mi).

```bash
hpr analyze flight.pf2
```

Each reading is a value that says where it came from and how far it may be off. One the log can't
support is `withheld`, with the reason. The text output gives the reason as a sentence. The JSON
output adds its code, listed on
[Flight-log readings](physics/log-readings.md#when-a-reading-is-withheld). A log read with
readings withheld still exits with 0; a file the simulator can't read exits with 1
([Exit codes](#exit-codes)).

[The rest of the readings](decisions-and-roadmap.md#m7-2c) are the flight time, the descent under
each canopy with the main's opening, and the top acceleration and burnout. The top
acceleration comes only from an accelerometer along the rocket's axis, printed in m/s² and g.
Working it out from the altitude would turn the altitude's one-foot steps into spikes of many g.
It's what the part reads, the [specific force](glossary.md#specific-force), with gravity's 1 g in,
where `hpr sim`'s `max_acceleration_m_s2` is the rocket's own acceleration. A PerfectFlite has
none, so it's withheld as `no_accelerometer`.

On one log, the text rounds the top speed down and each descent rate up, so neither prints on
its flattering side; the JSON keeps them whole. On two logs or more, and in `hpr compare`, each
log's top speed and descent rates round the same way, a simulation's top speed and descent rates
round up as `hpr sim`'s do, and a difference or a spread rounds to nearest.

A bound is on the reading before it's rounded, which `--json` gives. So the printed reading plus
its printed bound can stop up to one last digit short of what the bound allows. A top speed of
`100.0 m/s`, `within 2.0 m/s`, can stand for one just under 102.1 m/s (335 ft/s). Near a limit, take both
from `--json`.

Burnout is then printed as no sooner than the top speed's time less its bound. That's a [floor](glossary.md#floor): the true
burnout comes no earlier and may come later by any amount
([Flight-log readings](physics/log-readings.md#the-accelerometer)).

A top acceleration can be a floor too. Where the part clipped and the top reached the range the
logger's family states, its line says "clipped at the part's range of …". Where it held flat below
that range, or none is stated, the line says "held flat at its top, so it may have been clipped".
Where the accelerometer holds the thrust only in part, with no start to it, no end or a gap in it,
the line says that. Where it took less than about 100 samples a second over the burn, a motor's peak can
lie between two of them. The line then says how often it was sampled
([an accelerometer sampled too seldom](physics/log-readings.md#an-accelerometer-sampled-too-seldom)).

The JSON marks each `is_floor`, and gives the clip's cause in `clip`, `range` or `flat`. `clip` is
`null` for a top that didn't clip. `thrust_in_part` marks a thrust with no start, no end or a gap.
`burn_interval_s` is the time between the samples over the burn, and past 0.0105 s the top is a floor.

A gap in the heights may hide the main's opening. The height given is then a floor, which can itself read high. Where HPR Sim sees that the main opened slowly, the height is also given as a floor. It doesn't see every slow opening, and a height with no floor marked can then read low. On invented flights whose main's rate hung near the speed that tells it from the drogue, the opening's time was past its bound on more than half of them
([the counts](physics/log-readings.md#slow-logs-checked)).
The `main descent` row ends "a gap may hide the opening, or it was slow, so the main may have opened higher", and the JSON has
`main_descent.opening.height_is_floor`.

A log that ends on the climb says so on its top speed and smoothed apogee as well as its apogee: "so
the rocket may have gone faster", "gone higher". None of the three states an interval or a lower end. The JSON has
`max_speed.is_floor` and `smoother.apogee_is_floor`.

What the file states about itself, such as the altimeter's own apogee, is printed beside the
simulator's readings, never in their place. Heights are meters above the altimeter's reading on
the pad, with feet in brackets. Times are seconds on the log's clock.

This example log is invented, so every reading can be checked against the flight it was made
from ([Reading a flight log](reading-a-flight-log.md) works through it). Its true apogee is
390.3 m (1,280.5 ft), at 10.26 s:

<!-- cli: example `hpr analyze validation/fixtures/logs/synthetic-pnut.pf2`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr analyze validation/fixtures/logs/synthetic-pnut.pf2
synthetic-pnut.pf2: PerfectFlite Pnut, serial 0, flight 1
984 samples, from 0.00 s to 49.15 s
readings from the logger's barometric altitude, sampled every 0.050 s in steps of 0.305 m, after a 0.30 s running median
4 channels: Altitude (altitude above ground), Velocity (speed), Temperature (F) (temperature), Voltage (voltage)
the logger states: apogee 390.4 m (1281 ft); ground elevation 182.9 m (600 ft) above sea level

liftoff           0.80 s, within 0.96 s, 90% interval 0.41 to 0.64 s
apogee            390.1 m (1280 ft) above the pad, within 31.9 m (105 ft), 90% interval 369.9 to 410.1 m (1213 to 1346 ft); at 10.28 s, within 0.88 s, 90% interval 10.08 to 10.57 s, 9.47 s after liftoff
                  highest sample 400.5 m (1314 ft) above the pad at 11.35 s, set aside by the median
top speed         78.3 m/s (256 ft/s), within 20.6 m/s (68 ft/s), 90% interval 72.8 to 82.8 m/s (239 to 272 ft/s), at 2.20 s, 71.9 m (236 ft) up: derived from the heights
landing           45.80 s, within 2.11 s, 90% interval 45.53 to 46.51 s; 35.52 s from apogee, at 11.0 m/s (36 ft/s) on average, within 2.1 m/s (7 ft/s), 90% interval 9.9 to 12.0 m/s (32 to 40 ft/s)
flight time       45.00 s, within 3.06 s, 90% interval 45.39 to 46.12 s
drogue descent    21.8 m/s (72 ft/s), within 2.2 m/s (8 ft/s), 90% interval 20.4 to 23.1 m/s (66 to 76 ft/s), from apogee at 10.28 s to the main's opening at 21.40 s, 390.1 m (1280 ft) to 148.4 m (487 ft) up; the mean rate from apogee: height lost over time taken, so the fall from rest there is included
main descent      6.0 m/s (20 ft/s), within 0.8 m/s (3 ft/s), 90% interval 5.5 to 6.5 m/s (18 to 22 ft/s), from the main's opening at 21.40 s, within 1.06 s, 90% interval 20.80 to 21.26 s, to landing at 45.80 s, 148.4 m (487 ft) to 2.1 m (7 ft) up
top acceleration  withheld: the log has no accelerometer; HPR Sim doesn't difference a height twice to make one, as its steps would read as spikes of many g
burnout           no sooner than 0.88 s: the top speed's time, 2.20 s (1.40 s after liftoff), less its bound, 1.32 s. Derived from the heights, burnout may have come later by any amount; 95% lower end 2.24 s
smoothed apogee   390.3 m (1281 ft), 90% interval 369.9 to 410.7 m (1213 to 1348 ft), at 10.25 s
health card       pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
                  barometer: 984 samples, 982 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.0199; largest test ratio 0.0152 at 21.7 s, Mach 0.06
                  barometer de-weighted: charge 10.9–11.9 s
                  pass back: every step smoothed

How far to trust it. Measured by the logger, read by HPR Sim from its log, not simulated. Each
reading states the bound its error stayed within on HPR Sim's synthetic flights. They cover rates
from 500 to 0.5 samples a second, steps up to 10 m or 100 Pa, and air within 15 K of standard. A
reading the log can't support is withheld, with the reason. The top speed is derived from the
heights, and withheld from Mach 0.8, where a barometer's port may read the flow over the nose. For a
record or a certification, the altimeter's own reading is the one to log, and the range safety
officer decides.
More: https://hpr.fusionspace.co/reading-a-flight-log.html
warning: readings, issue #701: the heights are the altitude the log's record holds, for most loggers the logger's own height column, and nothing here checks it against the height a logged pressure gives; public logs' height columns have read above their own pressure's height, and a pad reading taken off inside the logger can carry a step, so a height, speed or rate off the track may be off by more than its bound
warning: readings, issue #725: the 90% intervals and lower ends were fitted and judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder, runs on longer from sample to sample, or dips deeper at a charge can make an interval hold less than it says
warning: readings, issue #761: a charge's pressure transient that climbs into the track's top no faster than a coast can reads as the apogee, however high it stands; no synthetic logger writes one, so the apogee's height, its time, their bounds and the rates of descent measured from the apogee were never held against one
warning: readings, issue #774: the apogee time's bound counts the track's noise once where the other bounds count it at both ends, so it may be too narrow, and the mean descent rate's bound, which carries it, with it; it held on the synthetic flights it was tuned on
warning: readings, issue #779: the main's opening is read where the descent slows, and its bound takes the canopy as full the moment it opens; a real canopy takes time to stretch its lines and fill, so the main may have opened earlier than the bound allows, and higher
warning: readings, issue #872: the top speed's bound carries the barometer's port error at a wind tunnel's coefficient of 0.02; flight logs show steady port errors several times that, and on public flights with an accelerometer to check against, the barometer's top read high, on some by more than the bound holds
warning: readings, issue #876: the log holds less than 2 s before liftoff, or no liftoff was read to tell, and every synthetic log the bounds were tuned on and the intervals judged on starts 2 to 10 s before it; a shorter pad gives a poorer zero and a different start to the climb, so these bounds and intervals were never held to a log cut this close to launch
warning: readings, issue #958: the synthetic barometers the intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals of readings off a barometer isn't measured
warning: readings, issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate were fitted and checked on synthetic flights alone; no real flight with a truth taken apart from its log, such as a second logger's or a ground tracker's record, has checked them, and a real logger's port, noise or day's air may make them miss more often than they say. A warm day does: on the synthetic flights flown more than 10 K warmer than the standard atmosphere, above about 25 °C at sea level, the apogee's height, the top speed and the rates of descent lay above their intervals more often than 1 time in 5. Give hpr analyze the day's --temperature: without it their bounds allow for 15 K, about 30 °C at sea level, and a hotter day can pass even those
warning: readings, issue #1056: the apogee time's 90% interval is fitted over the synthetic loggers together and leans by logger; on the synthetic AltOS logs, whose sample rate drops at apogee, the truth lay later than the interval more often than 1 time in 20, and on another synthetic logger's earlier, so the interval may hold less than it says
warning: readings, issue #1062: the 90% intervals of liftoff, landing and the flight time are fitted over the synthetic loggers together and lean by logger; a logger's sample rate and step move each reading in ways one share of its bound doesn't follow, so on some loggers an interval holds less than it says
warning: readings, issue #1070: the top acceleration's 90% interval is fitted over the two synthetic loggers with an accelerometer together and leans by logger; on the synthetic AltOS logs the truth lay above it more often than 1 time in 10, the flattering side for a load, and on the 500 Hz inertial logs never outside it. Burnout's interval, a clipped top's lower end and a burnout floor's lower end lean too, so on some loggers or designs each holds less than it says
warning: readings, issue #1281: a barometer's port error reads the top speed high and a vented bay's lag reads it low, and which of the two a log's climb shows hasn't been read on the logs that read low in the climb; which way this top speed leans isn't known. A logger that smooths its heights before it logs them reads it low too, and no log says it was smoothed
warning: readings, issue #1301: the bounds take the barometer's gain error as 0.25% of the pressure's change from the pad, a reading of the MS5607 datasheet's band for a sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or hotter sensor the sheet's band is wider than the bounds take, so the heights', the top speed's and the descent rates' bounds may be too narrow
warning: smoother, issue #725: the smoother's 90% intervals were judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say
warning: smoother, issue #876: the log holds less than 2 s before liftoff, and every synthetic log the smoother's intervals were judged on starts 2 to 10 s before it; a shorter pad gives a poorer zero for the barometer and the accelerometer, so the intervals were never held to a log cut this close to launch
warning: smoother, issue #958: the synthetic barometers the smoother's intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals isn't measured
warning: smoother, issue #981: the smoother's 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them, and a real logger's port, noise or charges may make them miss more often than they say
warning: smoother, issue #1041: with no trusted GNSS track across the flight's heights, the smoothed heights and speeds hold the day's air at a prior of 15 K either side of the standard atmosphere, which no measurement of launch days backs; on a day hotter than that the truth lies outside the interval, the heights and speeds reading too small, and on a colder day too large
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>
```

<!-- cli: end -->

The highest sample in the file is 10.4 m (34 ft) above the apogee. It's the pressure pulse of the
ejection charge that fired a second after it. The readings are taken from the altitude after a
[running median](glossary.md#running-median), which sets that pulse aside.
[Reading a flight log](reading-a-flight-log.md) explains each reading, and how far to trust it.

#### A log with an accelerometer

A log with an accelerometer along the rocket's axis gives the top acceleration and burnout from
it. This invented log, written by the `make.py` beside it, is of a 2 kg rocket. Its motor pushes
120 N, a tenth more at its crest, from 2 s into the log, and stops at 3.45 s. Its accelerometer
writes, in g, what the part reads, gravity in.

A table of columns doesn't name its logger, so the first line says `unknown`. With no primary
track, the heights come from its altitude column and the accelerometer is read on its own clock:

<!-- cli: example `hpr analyze validation/fixtures/logs/accelerometer/axial.csv`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr analyze validation/fixtures/logs/accelerometer/axial.csv
axial.csv: unknown
no primary track: each channel on its own clock
readings from the barometric altitude channel, sampled every 0.010 s in steps of 0.010 m, after a 0.30 s running median
2 channels: Baro Alt AGL (m) (altitude above ground), Axial accel (g) (acceleration)

liftoff           2.30 s, within 0.81 s, 90% interval 1.98 to 2.17 s
apogee            272.3 m (893 ft) above the pad, within 22.8 m (75 ft), 90% interval 257.8 to 286.5 m (845 to 940 ft); at 9.91 s, within 0.80 s, 90% interval 9.72 to 10.18 s, 7.61 s after liftoff
top speed         68.9 m/s (226 ft/s), within 20.7 m/s (68 ft/s), 90% interval 63.4 to 73.5 m/s (208 to 241 ft/s), at 3.48 s, 55.9 m (183 ft) up: derived from the heights
landing           40.77 s, within 1.82 s, 90% interval 40.54 to 41.38 s; 30.87 s from apogee, at 8.8 m/s (29 ft/s) on average, within 1.8 m/s (6 ft/s), 90% interval 7.8 to 9.6 m/s (25 to 32 ft/s)
flight time       38.47 s, within 2.63 s, 90% interval 38.80 to 39.43 s
drogue descent    19.4 m/s (64 ft/s), within 2.4 m/s (8 ft/s), 90% interval 17.9 to 20.9 m/s (58 to 69 ft/s), from apogee at 9.91 s to the main's opening at 16.26 s, 272.3 m (893 ft) to 149.0 m (489 ft) up; the mean rate from apogee: height lost over time taken, so the fall from rest there is included
main descent      6.0 m/s (20 ft/s), within 0.7 m/s (3 ft/s), 90% interval 5.5 to 6.4 m/s (18 to 21 ft/s), from the main's opening at 16.26 s, within 0.98 s, 90% interval 15.71 to 16.13 s, to landing at 40.77 s, 149.0 m (489 ft) to 2.0 m (6 ft) up
top acceleration  65.4 m/s² (6.7 g), within 7.1 m/s², 90% interval 61.3 to 68.9 m/s², at 2.59 s
burnout           3.45 s, within 0.07 s, 90% interval 3.44 to 3.46 s, 1.15 s after liftoff: from the accelerometer
smoothed apogee   269.5 m (884 ft), 90% interval 255.4 to 283.6 m (838 to 931 ft), at 9.64 s
health card       barometer: 4611 samples, 4611 fused, 0 rejected, 0 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.291; largest test ratio 0.483 at 11.4 s, Mach 0.01
                  accelerometer: 4611 samples, 1197 fused, 0 rejected, 3414 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.000752; largest test ratio 0.00576 at 2.02 s, Mach 0.00
                  barometer de-weighted: charge 8.97–10.7 s
                  barometer less accelerometer at apogee: -0.0431 m
                  pass back: every step smoothed

How far to trust it. Measured by the logger, read by HPR Sim from its log, not simulated. Each
reading states the bound its error stayed within on HPR Sim's synthetic flights. They cover rates
from 500 to 0.5 samples a second, steps up to 10 m or 100 Pa, and air within 15 K of standard. A
reading the log can't support is withheld, with the reason. The top speed is derived from the
heights, and withheld from Mach 0.8, where a barometer's port may read the flow over the nose. For a
record or a certification, the altimeter's own reading is the one to log, and the range safety
officer decides.
More: https://hpr.fusionspace.co/reading-a-flight-log.html
warning: readings, issue #701: the heights are the altitude the log's record holds, for most loggers the logger's own height column, and nothing here checks it against the height a logged pressure gives; public logs' height columns have read above their own pressure's height, and a pad reading taken off inside the logger can carry a step, so a height, speed or rate off the track may be off by more than its bound
warning: readings, issue #725: the 90% intervals and lower ends were fitted and judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder, runs on longer from sample to sample, or dips deeper at a charge can make an interval hold less than it says
warning: readings, issue #761: a charge's pressure transient that climbs into the track's top no faster than a coast can reads as the apogee, however high it stands; no synthetic logger writes one, so the apogee's height, its time, their bounds and the rates of descent measured from the apogee were never held against one
warning: readings, issue #774: the apogee time's bound counts the track's noise once where the other bounds count it at both ends, so it may be too narrow, and the mean descent rate's bound, which carries it, with it; it held on the synthetic flights it was tuned on
warning: readings, issue #779: the main's opening is read where the descent slows, and its bound takes the canopy as full the moment it opens; a real canopy takes time to stretch its lines and fill, so the main may have opened earlier than the bound allows, and higher
warning: readings, issue #787: burnout's bound from the accelerometer takes the noise of its averaged trace as the samples' noise over the square root of the samples averaged, which holds only where each sample's noise is its own; a part whose noise runs from sample to sample, through its own filter or a slow drift, keeps more of it through the average, so burnout's bound and its interval may be too narrow, and the synthetic flights, which draw each sample's noise apart, can't show it
warning: readings, issue #872: the top speed's bound carries the barometer's port error at a wind tunnel's coefficient of 0.02; flight logs show steady port errors several times that, and on public flights with an accelerometer to check against, the barometer's top read high, on some by more than the bound holds
warning: readings, issue #876: the log holds less than 2 s before liftoff, or no liftoff was read to tell, and every synthetic log the bounds were tuned on and the intervals judged on starts 2 to 10 s before it; a shorter pad gives a poorer zero and a different start to the climb, so these bounds and intervals were never held to a log cut this close to launch
warning: readings, issue #958: the synthetic barometers the intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals of readings off a barometer isn't measured
warning: readings, issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate were fitted and checked on synthetic flights alone; no real flight with a truth taken apart from its log, such as a second logger's or a ground tracker's record, has checked them, and a real logger's port, noise or day's air may make them miss more often than they say. A warm day does: on the synthetic flights flown more than 10 K warmer than the standard atmosphere, above about 25 °C at sea level, the apogee's height, the top speed and the rates of descent lay above their intervals more often than 1 time in 5. Give hpr analyze the day's --temperature: without it their bounds allow for 15 K, about 30 °C at sea level, and a hotter day can pass even those
warning: readings, issue #1056: the apogee time's 90% interval is fitted over the synthetic loggers together and leans by logger; on the synthetic AltOS logs, whose sample rate drops at apogee, the truth lay later than the interval more often than 1 time in 20, and on another synthetic logger's earlier, so the interval may hold less than it says
warning: readings, issue #1062: the 90% intervals of liftoff, landing and the flight time are fitted over the synthetic loggers together and lean by logger; a logger's sample rate and step move each reading in ways one share of its bound doesn't follow, so on some loggers an interval holds less than it says
warning: readings, issue #1070: the top acceleration's 90% interval is fitted over the two synthetic loggers with an accelerometer together and leans by logger; on the synthetic AltOS logs the truth lay above it more often than 1 time in 10, the flattering side for a load, and on the 500 Hz inertial logs never outside it. Burnout's interval, a clipped top's lower end and a burnout floor's lower end lean too, so on some loggers or designs each holds less than it says
warning: readings, issue #1281: a barometer's port error reads the top speed high and a vented bay's lag reads it low, and which of the two a log's climb shows hasn't been read on the logs that read low in the climb; which way this top speed leans isn't known. A logger that smooths its heights before it logs them reads it low too, and no log says it was smoothed
warning: readings, issue #1299: the synthetic flights the intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, an interval was judged on samples up to ten times as dense as its file's, and how that moves it isn't measured
warning: readings, issue #1301: the bounds take the barometer's gain error as 0.25% of the pressure's change from the pad, a reading of the MS5607 datasheet's band for a sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or hotter sensor the sheet's band is wider than the bounds take, so the heights', the top speed's and the descent rates' bounds may be too narrow
warning: readings, issue #1829: the top acceleration's bound takes the accelerometer's scale error as a tenth of the reading, the ADXL375's ±10% sensitivity, but that 10% is a share of the truth. A part 10% low errs by 0.111 of its reading, so the term covers a part up to 9.1% low. By the issue's hand estimate, a quiet part 10% low under a true 50 g top reads 441.3 m/s², and the reading plus its bound comes to about 488.6 m/s², 0.35% under the truth, the flattering side for a load; the other terms have covered it so far, and no flight has shown such a miss
warning: smoother, issue #725: the smoother's 90% intervals were judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say
warning: smoother, issue #876: the log holds less than 2 s before liftoff, and every synthetic log the smoother's intervals were judged on starts 2 to 10 s before it; a shorter pad gives a poorer zero for the barometer and the accelerometer, so the intervals were never held to a log cut this close to launch
warning: smoother, issue #958: the synthetic barometers the smoother's intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals isn't measured
warning: smoother, issue #981: the smoother's 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them, and a real logger's port, noise or charges may make them miss more often than they say
warning: smoother, issue #1041: with no trusted GNSS track across the flight's heights, the smoothed heights and speeds hold the day's air at a prior of 15 K either side of the standard atmosphere, which no measurement of launch days backs; on a day hotter than that the truth lies outside the interval, the heights and speeds reading too small, and on a colder day too large
warning: smoother, issue #1299: the synthetic flights the smoother's intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, the intervals were judged on samples up to ten times as dense as its file's, and how that moves them isn't measured
warning: smoother, issue #1950: the log may be a Blue Raven's, and the smoother de-weights its barometer for 0.5 s from each charge; on a public Blue Raven log the main charge's window ran from 47.80 to 48.30 s, and its pulse ran on past it, the barometer reading 1445.6 ft at 47.80 s, 4133.7 ft at 48.32 s and 1208.8 to 2247.3 ft from 48.84 to 49.20 s, so a charge's pressure can reach the smoothed heights and speeds near it; how long Blue Raven pulses last, and which way they move the track, isn't measured
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>
```

<!-- cli: end -->

The top acceleration, 6.7 g, is the specific force, gravity's 1 g in. The rocket's own acceleration
was about 5.7 g. Burnout, 3.45 s within 0.07 s, is where the thrust's fall ends, the end of the
motor's burn ([Flight-log readings](physics/log-readings.md#the-accelerometer)).

Liftoff is read at 2.30 s, within 0.81 s, later than the motor's start. So burnout's 1.15 s after liftoff is less
than the motor's 1.45 s burn. Its time on the log's clock is the one to compare.

#### A file of several records

Some files hold more than one record. `hpr analyze` reads one of them at a time, by its own
reader. A spreadsheet's workbook holds sheets: an `.xlsx`, or an `.xls` written as one bare
worksheet, as an AltiMAX altimeter's Excel export is. Excel's own `.xls`, a compound file of
several streams, isn't read. An Entacore AIM raw dump can hold several recordings.

With no choice given, `hpr analyze` reads the workbook's one sheet that reads as a log, or the dump's one
recording. Where several sheets read, or none, or the dump holds several recordings, it refuses,
exit code 1, and names the choices:

- `--sheet N` reads the workbook's sheet `N`, counted from 0, as its layout's own reader reads it.
  The JSON output's `log` object gives it as `sheet`.
- `--recording N` reads the dump's recording `N`, counted from 0, given as `recording`. It takes
  none of `--mapping`, `--layout`, `--fip-header` and `--sheet`.

A sheet chosen for a dump, a recording chosen for a workbook, or either for a file of one record
is refused, saying why. A table on a sheet no reader takes is read by a column mapping and
`--sheet` ([below](#a-logger-of-your-own)).

The invented workbook `two-flights.xlsx` has three sheets, "First", "Notes" and "Second", and the
first and last read as logs. With no `--sheet`, `hpr analyze` refuses it: "2 of the
workbook's 3 sheets read as logs, sheets 0 (First), 2 (Second): choose one". `--sheet 2` reads the
second flight, made to peak at a nominal 548.0 m (1,798 ft) above the pad, and a note names the sheet:

<!-- cli: example `hpr analyze validation/fixtures/logs/several/two-flights.xlsx --sheet 2`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr analyze validation/fixtures/logs/several/two-flights.xlsx --sheet 2
two-flights.xlsx: unknown
no primary track: each channel on its own clock
readings from the barometric altitude channel, sampled every 0.200 s in steps of 0.020 m, after a 0.40 s running median
1 channel: Baro Alt AGL (m) (altitude above ground)

liftoff           1.20 s, within 1.63 s, 90% interval 0.11 to 1.58 s
apogee            547.8 m (1797 ft) above the pad, within 48.5 m (159 ft), 90% interval 515.1 to 580.1 m (1690 to 1904 ft); at 13.10 s, within 0.99 s, 90% interval 12.88 to 13.44 s, 11.90 s after liftoff
top speed         withheld: the track's samples come every 0.200 s, too far apart for a 0.5 s fit of 5 samples. That fit needs them at most 0.125 s apart
landing           withheld: the log ends at 40.00 s, 280.8 m above the pad. It ends before the altitude comes within 2.0 m of the pad and stays under 5.0 m for 1 s
flight time       withheld: the flight time needs landing, which is withheld above
drogue descent    withheld, as landing is
main descent      withheld, as landing is
top acceleration  withheld: the log has no accelerometer; HPR Sim doesn't difference a height twice to make one, as its steps would read as spikes of many g
burnout           withheld: burnout from the speed's peak needs the top speed, which is withheld above
smoothed apogee   546.6 m (1793 ft), 90% interval 512.3 to 580.8 m (1680 to 1906 ft), at 13.00 s
health card       pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
                  barometer: 201 samples, 199 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.00810; largest test ratio 0.0120 at 15.6 s, Mach 0.06
                  barometer de-weighted: charge 12.2–14.0 s
                  pass back: every step smoothed

How far to trust it. Measured by the logger, read by HPR Sim from its log, not simulated. Each
reading states the bound its error stayed within on HPR Sim's synthetic flights. They cover rates
from 500 to 0.5 samples a second, steps up to 10 m or 100 Pa, and air within 15 K of standard. A
reading the log can't support is withheld, with the reason. The top speed is derived from the
heights, and withheld from Mach 0.8, where a barometer's port may read the flow over the nose. For a
record or a certification, the altimeter's own reading is the one to log, and the range safety
officer decides.
More: https://hpr.fusionspace.co/reading-a-flight-log.html
note: read from the sheet "Second" of an Excel workbook, its cells as stored
warning: readings, issue #701: the heights are the altitude the log's record holds, for most loggers the logger's own height column, and nothing here checks it against the height a logged pressure gives; public logs' height columns have read above their own pressure's height, and a pad reading taken off inside the logger can carry a step, so a height, speed or rate off the track may be off by more than its bound
warning: readings, issue #725: the 90% intervals and lower ends were fitted and judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder, runs on longer from sample to sample, or dips deeper at a charge can make an interval hold less than it says
warning: readings, issue #761: a charge's pressure transient that climbs into the track's top no faster than a coast can reads as the apogee, however high it stands; no synthetic logger writes one, so the apogee's height, its time, their bounds and the rates of descent measured from the apogee were never held against one
warning: readings, issue #774: the apogee time's bound counts the track's noise once where the other bounds count it at both ends, so it may be too narrow, and the mean descent rate's bound, which carries it, with it; it held on the synthetic flights it was tuned on
warning: readings, issue #876: the log holds less than 2 s before liftoff, or no liftoff was read to tell, and every synthetic log the bounds were tuned on and the intervals judged on starts 2 to 10 s before it; a shorter pad gives a poorer zero and a different start to the climb, so these bounds and intervals were never held to a log cut this close to launch
warning: readings, issue #958: the synthetic barometers the intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals of readings off a barometer isn't measured
warning: readings, issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate were fitted and checked on synthetic flights alone; no real flight with a truth taken apart from its log, such as a second logger's or a ground tracker's record, has checked them, and a real logger's port, noise or day's air may make them miss more often than they say. A warm day does: on the synthetic flights flown more than 10 K warmer than the standard atmosphere, above about 25 °C at sea level, the apogee's height, the top speed and the rates of descent lay above their intervals more often than 1 time in 5. Give hpr analyze the day's --temperature: without it their bounds allow for 15 K, about 30 °C at sea level, and a hotter day can pass even those
warning: readings, issue #1056: the apogee time's 90% interval is fitted over the synthetic loggers together and leans by logger; on the synthetic AltOS logs, whose sample rate drops at apogee, the truth lay later than the interval more often than 1 time in 20, and on another synthetic logger's earlier, so the interval may hold less than it says
warning: readings, issue #1062: the 90% intervals of liftoff, landing and the flight time are fitted over the synthetic loggers together and lean by logger; a logger's sample rate and step move each reading in ways one share of its bound doesn't follow, so on some loggers an interval holds less than it says
warning: readings, issue #1299: the synthetic flights the intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, an interval was judged on samples up to ten times as dense as its file's, and how that moves it isn't measured
warning: readings, issue #1301: the bounds take the barometer's gain error as 0.25% of the pressure's change from the pad, a reading of the MS5607 datasheet's band for a sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or hotter sensor the sheet's band is wider than the bounds take, so the heights', the top speed's and the descent rates' bounds may be too narrow
warning: smoother, issue #725: the smoother's 90% intervals were judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say
warning: smoother, issue #876: the log holds less than 2 s before liftoff, and every synthetic log the smoother's intervals were judged on starts 2 to 10 s before it; a shorter pad gives a poorer zero for the barometer and the accelerometer, so the intervals were never held to a log cut this close to launch
warning: smoother, issue #958: the synthetic barometers the smoother's intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals isn't measured
warning: smoother, issue #981: the smoother's 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them, and a real logger's port, noise or charges may make them miss more often than they say
warning: smoother, issue #1041: with no trusted GNSS track across the flight's heights, the smoothed heights and speeds hold the day's air at a prior of 15 K either side of the standard atmosphere, which no measurement of launch days backs; on a day hotter than that the truth lies outside the interval, the heights and speeds reading too small, and on a colder day too large
warning: smoother, issue #1299: the synthetic flights the smoother's intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, the intervals were judged on samples up to ten times as dense as its file's, and how that moves them isn't measured
warning: smoother, issue #1950: the log may be a Blue Raven's, and the smoother de-weights its barometer for 0.5 s from each charge; on a public Blue Raven log the main charge's window ran from 47.80 to 48.30 s, and its pulse ran on past it, the barometer reading 1445.6 ft at 47.80 s, 4133.7 ft at 48.32 s and 1208.8 to 2247.3 ft from 48.84 to 49.20 s, so a charge's pressure can reach the smoothed heights and speeds near it; how long Blue Raven pulses last, and which way they move the track, isn't measured
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>
```

<!-- cli: end -->

#### Two logs of one flight

Give `hpr analyze` more than one log of a flight, each in a format it reads by itself, and it puts
them on one timeline and reads them side by side. Each altimeter counts from a zero of its own. The clocks are lined up by each log's liftoff, the logs' readings are never
averaged, and each reading's spread says how far apart they lie, not which is right. A log with no
liftoff, such as a GPS track, says so and sits on no timeline
([#1086](https://github.com/nrdptel/fusionspace-eridanus/issues/1086)). A log read by `--mapping` or
another of the options that name one file can't be one of them yet
([#1085](https://github.com/nrdptel/fusionspace-eridanus/issues/1085)). `--stages` says that the
logs are one logger to a stage, of a stack that left the pad together; it gives no spread, a
booster's readings and a sustainer's being of different bodies. Each log's warnings print under
its number, `warning: log 1, readings, issue` and so on, with one `help:` line after them all.

These two logs are invented, their clocks 53.5 s apart ([Reading a flight
log](reading-a-flight-log.md#two-logs-of-one-flight) has a real pair). "Within" is a bound: no
reading's error passed it on the synthetic flights, and the clock offset's came to 0.13 times it at
most. The 90% interval is where the truth lay nine times in ten, and it needn't hold the reading:
liftoff is read late, so its interval lies earlier, and the flight time reads short, so its interval
lies later
([the 90% intervals](reading-a-flight-log.md#the-90-intervals-and-the-health-card)). `unknown` is the
logger's name, which these two tables don't state. A staged flight's logs take the same arguments
and `--stages`: `hpr analyze sustainer.csv booster.csv --stages`.

<!-- cli: example `hpr analyze validation/fixtures/logs/two-logs/first-board.csv validation/fixtures/logs/two-logs/second-board.csv`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr analyze validation/fixtures/logs/two-logs/first-board.csv validation/fixtures/logs/two-logs/second-board.csv
2 logs of one flight on one timeline, by a shared liftoff: read side by side, never averaged
log 1  first-board.csv: unknown
       readings from the barometric altitude channel
       liftoff 41.20 s on its clock, within 0.91 s, 90% interval 40.83 to 41.05 s
log 2  second-board.csv: unknown
       readings from the barometric altitude channel
       liftoff -12.30 s on its clock, within 1.01 s, 90% interval -12.72 to -12.47 s

log 2's clock less log 1's: -53.50 s, within 1.91 s, 90% interval -53.59 to -53.41 s

apogee, above each log's own pad
  log 1  989.8 m (3247 ft), within 74.8 m (246 ft), 90% interval 942.4 to 1036.6 m (3092 to 3401 ft)
  log 2  1001.3 m (3285 ft), within 75.7 m (249 ft), 90% interval 953.4 to 1048.6 m (3128 to 3441 ft)
  spread 11.5 m (38 ft)

apogee's time, after each log's liftoff
  log 1  10.72 s, within 1.75 s
  log 2  10.65 s, within 1.90 s
  spread 0.07 s

smoothed apogee
  log 1  988.8 m (3244 ft), 90% interval 936.9 to 1040.7 m (3074 to 3415 ft)
  log 2  1000.8 m (3283 ft), 90% interval 948.3 to 1053.3 m (3111 to 3456 ft)
  spread 12.0 m (39 ft)

top speed
  log 1  176.3 m/s (578 ft/s), within 51.2 m/s (168 ft/s), 90% interval 162.8 to 187.5 m/s (534 to 616 ft/s)
  log 2  177.6 m/s (582 ft/s), within 41.2 m/s (135 ft/s), 90% interval 166.6 to 186.6 m/s (546 to 612 ft/s)
  spread 1.2 m/s (4 ft/s)

top acceleration
  log 1  withheld: the log has no accelerometer; HPR Sim doesn't difference a height twice to make one, as its steps would read as spikes of many g
  log 2  withheld: the log has no accelerometer; HPR Sim doesn't difference a height twice to make one, as its steps would read as spikes of many g

burnout, after each log's liftoff
  log 1  1.90 s, within 2.23 s, a floor: the true value may lie any amount above it
  log 2  2.00 s, within 2.38 s, a floor: the true value may lie any amount above it

flight time
  log 1  61.70 s, within 1.51 s, 90% interval 61.88 to 62.23 s
  log 2  61.70 s, within 1.71 s, 90% interval 61.90 to 62.30 s
  spread 0.00 s

drogue descent
  log 1  withheld: the descent shows no drogue's leg, which at the ground's density falls faster than 30.8 m/s up to the main's opening. That mark is 1.6 times the rate near the ground, 19.3 m/s, or 3 m/s more if that is more. A drogue's leg would also fall on median faster than 1.4 times the rate near the ground. So the rocket came down under one canopy, or under a drogue no faster than the mark, which reads as one. The main's descent is then the whole descent's, from apogee
  log 2  withheld: the descent shows no drogue's leg, which at the ground's density falls faster than 31.1 m/s up to the main's opening. That mark is 1.6 times the rate near the ground, 19.5 m/s, or 3 m/s more if that is more. A drogue's leg would also fall on median faster than 1.4 times the rate near the ground. So the rocket came down under one canopy, or under a drogue no faster than the mark, which reads as one. The main's descent is then the whole descent's, from apogee

main's opening, above each log's own pad
  log 1  withheld: the descent shows one canopy
  log 2  withheld: the descent shows one canopy

main descent
  log 1  19.4 m/s (64 ft/s), within 1.6 m/s (6 ft/s), 90% interval 18.4 to 20.3 m/s (60 to 67 ft/s)
  log 2  19.6 m/s (65 ft/s), within 1.6 m/s (6 ft/s), 90% interval 18.6 to 20.5 m/s (61 to 68 ft/s)
  spread 0.2 m/s (1 ft/s)

How far to trust it. Measured by the loggers, read by HPR Sim from their logs, not simulated, and
never averaged. A spread says how far apart the logs lie, not which is right: two boards can agree
and both be off by the day's air. The clocks are lined up by each log's liftoff; that the logs are
of one flight is your word, not checked. Each reading states the bound its error stayed within on
HPR Sim's synthetic flights. They cover rates from 500 to 0.5 samples a second, steps up to 10 m or
100 Pa, and air within 15 K of standard. A reading the log can't support is withheld, with the
reason. The top speed is derived from the heights, and withheld from Mach 0.8, where a barometer's
port may read the flow over the nose. For a record or a certification, the altimeter's own reading
is the one to log, and the range safety officer decides.
More: https://hpr.fusionspace.co/reading-a-flight-log.html
warning: log 1, readings, issue #701: the heights are the altitude the log's record holds, for most loggers the logger's own height column, and nothing here checks it against the height a logged pressure gives; public logs' height columns have read above their own pressure's height, and a pad reading taken off inside the logger can carry a step, so a height, speed or rate off the track may be off by more than its bound
warning: log 1, readings, issue #725: the 90% intervals and lower ends were fitted and judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder, runs on longer from sample to sample, or dips deeper at a charge can make an interval hold less than it says
warning: log 1, readings, issue #761: a charge's pressure transient that climbs into the track's top no faster than a coast can reads as the apogee, however high it stands; no synthetic logger writes one, so the apogee's height, its time, their bounds and the rates of descent measured from the apogee were never held against one
warning: log 1, readings, issue #774: the apogee time's bound counts the track's noise once where the other bounds count it at both ends, so it may be too narrow, and the mean descent rate's bound, which carries it, with it; it held on the synthetic flights it was tuned on
warning: log 1, readings, issue #805: the descent reads as one canopy's, and so does one under a drogue no faster than the walk's mark, 1.6 times the rate near the ground or 3 m/s more, whichever is more; if the rocket fell under a drogue first, the rate given is the whole descent's, higher than the main's own, and its bound may not reach the main's true rate
warning: log 1, readings, issue #872: the top speed's bound carries the barometer's port error at a wind tunnel's coefficient of 0.02; flight logs show steady port errors several times that, and on public flights with an accelerometer to check against, the barometer's top read high, on some by more than the bound holds
warning: log 1, readings, issue #958: the synthetic barometers the intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals of readings off a barometer isn't measured
warning: log 1, readings, issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate were fitted and checked on synthetic flights alone; no real flight with a truth taken apart from its log, such as a second logger's or a ground tracker's record, has checked them, and a real logger's port, noise or day's air may make them miss more often than they say. A warm day does: on the synthetic flights flown more than 10 K warmer than the standard atmosphere, above about 25 °C at sea level, the apogee's height, the top speed and the rates of descent lay above their intervals more often than 1 time in 5. Give hpr analyze the day's --temperature: without it their bounds allow for 15 K, about 30 °C at sea level, and a hotter day can pass even those
warning: log 1, readings, issue #1056: the apogee time's 90% interval is fitted over the synthetic loggers together and leans by logger; on the synthetic AltOS logs, whose sample rate drops at apogee, the truth lay later than the interval more often than 1 time in 20, and on another synthetic logger's earlier, so the interval may hold less than it says
warning: log 1, readings, issue #1062: the 90% intervals of liftoff, landing and the flight time are fitted over the synthetic loggers together and lean by logger; a logger's sample rate and step move each reading in ways one share of its bound doesn't follow, so on some loggers an interval holds less than it says
warning: log 1, readings, issue #1070: the top acceleration's 90% interval is fitted over the two synthetic loggers with an accelerometer together and leans by logger; on the synthetic AltOS logs the truth lay above it more often than 1 time in 10, the flattering side for a load, and on the 500 Hz inertial logs never outside it. Burnout's interval, a clipped top's lower end and a burnout floor's lower end lean too, so on some loggers or designs each holds less than it says
warning: log 1, readings, issue #1281: a barometer's port error reads the top speed high and a vented bay's lag reads it low, and which of the two a log's climb shows hasn't been read on the logs that read low in the climb; which way this top speed leans isn't known. A logger that smooths its heights before it logs them reads it low too, and no log says it was smoothed
warning: log 1, readings, issue #1299: the synthetic flights the intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, an interval was judged on samples up to ten times as dense as its file's, and how that moves it isn't measured
warning: log 1, readings, issue #1301: the bounds take the barometer's gain error as 0.25% of the pressure's change from the pad, a reading of the MS5607 datasheet's band for a sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or hotter sensor the sheet's band is wider than the bounds take, so the heights', the top speed's and the descent rates' bounds may be too narrow
warning: log 1, smoother, issue #725: the smoother's 90% intervals were judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say
warning: log 1, smoother, issue #958: the synthetic barometers the smoother's intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals isn't measured
warning: log 1, smoother, issue #981: the smoother's 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them, and a real logger's port, noise or charges may make them miss more often than they say
warning: log 1, smoother, issue #1041: with no trusted GNSS track across the flight's heights, the smoothed heights and speeds hold the day's air at a prior of 15 K either side of the standard atmosphere, which no measurement of launch days backs; on a day hotter than that the truth lies outside the interval, the heights and speeds reading too small, and on a colder day too large
warning: log 1, smoother, issue #1299: the synthetic flights the smoother's intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, the intervals were judged on samples up to ten times as dense as its file's, and how that moves them isn't measured
warning: log 1, smoother, issue #1950: the log may be a Blue Raven's, and the smoother de-weights its barometer for 0.5 s from each charge; on a public Blue Raven log the main charge's window ran from 47.80 to 48.30 s, and its pulse ran on past it, the barometer reading 1445.6 ft at 47.80 s, 4133.7 ft at 48.32 s and 1208.8 to 2247.3 ft from 48.84 to 49.20 s, so a charge's pressure can reach the smoothed heights and speeds near it; how long Blue Raven pulses last, and which way they move the track, isn't measured
warning: log 2, readings, issue #701: the heights are the altitude the log's record holds, for most loggers the logger's own height column, and nothing here checks it against the height a logged pressure gives; public logs' height columns have read above their own pressure's height, and a pad reading taken off inside the logger can carry a step, so a height, speed or rate off the track may be off by more than its bound
warning: log 2, readings, issue #725: the 90% intervals and lower ends were fitted and judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder, runs on longer from sample to sample, or dips deeper at a charge can make an interval hold less than it says
warning: log 2, readings, issue #761: a charge's pressure transient that climbs into the track's top no faster than a coast can reads as the apogee, however high it stands; no synthetic logger writes one, so the apogee's height, its time, their bounds and the rates of descent measured from the apogee were never held against one
warning: log 2, readings, issue #774: the apogee time's bound counts the track's noise once where the other bounds count it at both ends, so it may be too narrow, and the mean descent rate's bound, which carries it, with it; it held on the synthetic flights it was tuned on
warning: log 2, readings, issue #805: the descent reads as one canopy's, and so does one under a drogue no faster than the walk's mark, 1.6 times the rate near the ground or 3 m/s more, whichever is more; if the rocket fell under a drogue first, the rate given is the whole descent's, higher than the main's own, and its bound may not reach the main's true rate
warning: log 2, readings, issue #872: the top speed's bound carries the barometer's port error at a wind tunnel's coefficient of 0.02; flight logs show steady port errors several times that, and on public flights with an accelerometer to check against, the barometer's top read high, on some by more than the bound holds
warning: log 2, readings, issue #958: the synthetic barometers the intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals of readings off a barometer isn't measured
warning: log 2, readings, issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate were fitted and checked on synthetic flights alone; no real flight with a truth taken apart from its log, such as a second logger's or a ground tracker's record, has checked them, and a real logger's port, noise or day's air may make them miss more often than they say. A warm day does: on the synthetic flights flown more than 10 K warmer than the standard atmosphere, above about 25 °C at sea level, the apogee's height, the top speed and the rates of descent lay above their intervals more often than 1 time in 5. Give hpr analyze the day's --temperature: without it their bounds allow for 15 K, about 30 °C at sea level, and a hotter day can pass even those
warning: log 2, readings, issue #1056: the apogee time's 90% interval is fitted over the synthetic loggers together and leans by logger; on the synthetic AltOS logs, whose sample rate drops at apogee, the truth lay later than the interval more often than 1 time in 20, and on another synthetic logger's earlier, so the interval may hold less than it says
warning: log 2, readings, issue #1062: the 90% intervals of liftoff, landing and the flight time are fitted over the synthetic loggers together and lean by logger; a logger's sample rate and step move each reading in ways one share of its bound doesn't follow, so on some loggers an interval holds less than it says
warning: log 2, readings, issue #1070: the top acceleration's 90% interval is fitted over the two synthetic loggers with an accelerometer together and leans by logger; on the synthetic AltOS logs the truth lay above it more often than 1 time in 10, the flattering side for a load, and on the 500 Hz inertial logs never outside it. Burnout's interval, a clipped top's lower end and a burnout floor's lower end lean too, so on some loggers or designs each holds less than it says
warning: log 2, readings, issue #1281: a barometer's port error reads the top speed high and a vented bay's lag reads it low, and which of the two a log's climb shows hasn't been read on the logs that read low in the climb; which way this top speed leans isn't known. A logger that smooths its heights before it logs them reads it low too, and no log says it was smoothed
warning: log 2, readings, issue #1299: the synthetic flights the intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, an interval was judged on samples up to ten times as dense as its file's, and how that moves it isn't measured
warning: log 2, readings, issue #1301: the bounds take the barometer's gain error as 0.25% of the pressure's change from the pad, a reading of the MS5607 datasheet's band for a sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or hotter sensor the sheet's band is wider than the bounds take, so the heights', the top speed's and the descent rates' bounds may be too narrow
warning: log 2, smoother, issue #725: the smoother's 90% intervals were judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say
warning: log 2, smoother, issue #958: the synthetic barometers the smoother's intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals isn't measured
warning: log 2, smoother, issue #981: the smoother's 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them, and a real logger's port, noise or charges may make them miss more often than they say
warning: log 2, smoother, issue #1041: with no trusted GNSS track across the flight's heights, the smoothed heights and speeds hold the day's air at a prior of 15 K either side of the standard atmosphere, which no measurement of launch days backs; on a day hotter than that the truth lies outside the interval, the heights and speeds reading too small, and on a colder day too large
warning: log 2, smoother, issue #1299: the synthetic flights the smoother's intervals were judged on write a Blue Raven's barometer at 500 Hz, where a real one logs it at 50 Hz, and an Eggtimer's descent at 20 Hz, where a real one logs 2 Hz after nose-over by default; if this log is of either family, the intervals were judged on samples up to ten times as dense as its file's, and how that moves them isn't measured
warning: log 2, smoother, issue #1950: the log may be a Blue Raven's, and the smoother de-weights its barometer for 0.5 s from each charge; on a public Blue Raven log the main charge's window ran from 47.80 to 48.30 s, and its pulse ran on past it, the barometer reading 1445.6 ft at 47.80 s, 4133.7 ft at 48.32 s and 1208.8 to 2247.3 ft from 48.84 to 49.20 s, so a charge's pressure can reach the smoothed heights and speeds near it; how long Blue Raven pulses last, and which way they move the track, isn't measured
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>
```

<!-- cli: end -->

#### A ghost file

`--ghost FILE` also writes the logs' paths for a viewer, on one clock in a frame at the pad: `.json`,
`.czml` (Cesium) or `.gltf` (a 3D scene), by the file's extension. Give it again for another format.
`--pad LAT,LON[,HEIGHT]` states the pad, in degrees and meters; without it, the place comes from the
log's GNSS fixes. `--design ROCKET.ork` lays the design's simulated flight beside the logs, marked as
simulated. It takes `hpr sim`'s options for [the launch](#the-launch).
[Ghost files](format/ghost-files.md) says what each file holds and what it assumes where a log can't
say.

```bash
hpr analyze flight.csv \
  --ghost flight.czml \
  --ghost flight.gltf

hpr analyze flight.csv \
  --ghost flight.czml \
  --design rocket.ork \
  --rail-length 3 --wind 4
```

#### The day's air

A logger turns pressure into height by the standard atmosphere, so on a warm day its heights, and
the top speed and descent rate taken from them, read low: about 0.35% for each degree Celsius the
day is warmer than standard. `--temperature C` gives the air's temperature at the pad on the
launch day, in °C, measured in the shade. With it, the apogee height, the top speed and the mean
descent rate are printed again, corrected for the day's air, each with a 90% interval of its own.
The correction multiplies the log's heights by the pad's temperature over the standard
atmosphere's at the pad, both in kelvin. It is exact for air that cools 6.5 °C a kilometer, as
the standard does.

The intervals allow for the real air, which doesn't. They were fitted on synthetic flights with
the lapse measured on weather balloons' soundings and a thermometer off by up to 2 °C
([how far to trust them](physics/log-readings.md#with-the-days-air-given)). On a cold day the
corrected height may still read low, so its interval reaches well above it. On a day more than
15 K (27 °F) from standard, the output adds a line: `note: the intervals were fitted on days
within 15 K of standard; on this day, … K off, they are less sure than 90%`.

Five known issues bear on the corrected readings. After the readings, `hpr analyze` prints a
`warning:` line naming each one that applies, then a `help:` line with the issues' address: put a
warning's number where it says `<number>`. The readings' own warnings and the smoothed apogee's
come before them ([the readings'](physics/log-readings.md#warnings-that-name-an-issue),
[the smoother's](physics/smoother.md#its-warnings)). Those hold with `--temperature` or without:
the day's air you give corrects the readings, and the smoothed apogee still rests on its prior.
A warning withdraws no reading. It says what to trust less:

- [#1782](https://github.com/nrdptel/fusionspace-eridanus/issues/1782), on any reading corrected: no real flight has checked the intervals.
- [#1788](https://github.com/nrdptel/fusionspace-eridanus/issues/1788), on any reading corrected: the intervals allow a difference of up to
  2 °C between the temperature given and the pad's air, which may be too narrow for a weather
  station's temperature. And a logger that counts its pad as sea level, rather than as the
  pad's own pressure altitude, makes the corrected heights read high where the pad's pressure is
  below 1,013.25 hPa, the standard's at sea level, and low where it is above. The warning also
  names [#1942](https://github.com/nrdptel/fusionspace-eridanus/issues/1942): the turn to true
  height takes the standard's gravity at every latitude, so the corrected readings read low below
  about 45.5° latitude, by 0.04% at 40.8° N and 0.17% at 25° N, and high above, about 0.03% at
  49° N ([why](physics/log-readings.md#with-the-days-air-given)).
- [#1790](https://github.com/nrdptel/fusionspace-eridanus/issues/1790), on a corrected top speed: on a humid field the true speed may lie
  above its interval more often than the interval allows
  ([why](physics/log-readings.md#with-the-days-air-given)). The interval takes the air's
  moisture from nine dry stations' weather balloons. At 12 humid and coastal US stations, on
  days more than 10 K (18 °F) warmer than standard, midday balloons put a corrected speed 100 to
  500 m (328 to 1,640 ft) above the pad 0.4 to 0.5% of the speed lower against the truth than
  the dry stations' balloons do, in the mean and at the 5th
  [percentile](glossary.md#percentile). On a morning flight the gap is larger, and above 500 m
  (1,640 ft) it isn't sized. The warning also names
  [#1977](https://github.com/nrdptel/fusionspace-eridanus/issues/1977): with humid midday balloons
  drawn on the synthetic flights, the truth lay above the interval more often than 1 time in 20
  on days within 10 K (18 °F) of standard.
- [#1805](https://github.com/nrdptel/fusionspace-eridanus/issues/1805), on a corrected apogee or
  descent rate: both take the air's moisture from the same nine dry stations' balloons, and how
  far a humid field pulls a corrected height low isn't sized, so they may read low past their
  intervals. And a temperature given more than 2 °C off the pad's air can put a day colder than
  the intervals' coldest on the warm side of the
  [#1888](https://github.com/nrdptel/fusionspace-eridanus/issues/1888) cold-day line, with no
  cold-day warning.
- [#1888](https://github.com/nrdptel/fusionspace-eridanus/issues/1888), on a corrected apogee or descent rate, on a day whose temperature
  is more than 12.9 K (23.2 °F) under the standard's. The intervals are fitted on synthetic
  flights' days within 15 K (27 °F) of the standard's temperature. On a colder day the
  weather-balloon soundings put a corrected height lower still, so both may read low past their
  intervals. The line is at 12.9 K because a thermometer's error and the pad's pressure
  altitude may put a day given there past 15 K ([why](physics/log-readings.md#with-the-days-air-given)).

The JSON holds them in `known_air.issues`, each with its `issue` number, `message` and `url`
([what each one means](physics/log-readings.md#with-the-days-air-given)).

A corrected reading states no bound: its interval holds the truth about nine times in ten, not
every time. For a waiver's ceiling, compare the log's own apogee plus the bound printed beside
it (`within …`), not the corrected apogee or its interval. That holds on a day within 15 K of
standard. The RSO and the safety code decide.

What to give:

- `--temperature C`: the air in the shade at the pad, in °C.
- `--pressure HPA`, for a log with neither pressure nor an altitude above sea level, such as a
  PerfectFlite's or an Eggtimer's: the pressure at the pad itself, as a phone's barometer or a
  field weather station reads it. A weather report's pressure is reduced to sea level, so don't
  use it: for a high field it makes the corrected heights read low.

Where the log states a ground elevation, the pressure is checked against it before it is used.
A pressure whose height in the standard atmosphere is more than 500 m (1,640 ft) from that
elevation, on either side, is refused, with both heights in the message. That catches a
sea-level pressure typed for a high field: type the pad's own pressure instead. If the pressure
is right, the log's elevation is the wrong number, and the readings can't be corrected from a
pressure. The check
[doesn't catch everything](physics/log-readings.md#with-the-days-air-given). A sea-level
pressure for a low field can pass, and a log that states no elevation isn't checked.

The standard's temperature is taken at the pad's pressure altitude: the height the standard
atmosphere gives the pad's pressure, which isn't its surveyed height. It comes from the log's
pressure or its altitude above sea level, or else from `--pressure`. The JSON output holds the
corrected readings as `known_air`, `null` without `--temperature`.

<!-- cli: example `hpr analyze validation/fixtures/logs/synthetic-pnut.pf2 --temperature 27 --pressure 980` -->

```text,wrap
$ hpr analyze validation/fixtures/logs/synthetic-pnut.pf2 --temperature 27 --pressure 980
synthetic-pnut.pf2: PerfectFlite Pnut, serial 0, flight 1
984 samples, from 0.00 s to 49.15 s
readings from the logger's barometric altitude, sampled every 0.050 s in steps of 0.305 m, after a 0.30 s running median
4 channels: Altitude (altitude above ground), Velocity (speed), Temperature (F) (temperature), Voltage (voltage)
the logger states: apogee 390.4 m (1281 ft); ground elevation 182.9 m (600 ft) above sea level

liftoff           0.80 s, within 0.96 s, 90% interval 0.41 to 0.64 s
apogee            390.1 m (1280 ft) above the pad, within 31.9 m (105 ft), 90% interval 369.9 to 410.1 m (1213 to 1346 ft); at 10.28 s, within 0.88 s, 90% interval 10.08 to 10.57 s, 9.47 s after liftoff
                  highest sample 400.5 m (1314 ft) above the pad at 11.35 s, set aside by the median
top speed         78.3 m/s (256 ft/s), within 20.6 m/s (68 ft/s), 90% interval 72.8 to 82.8 m/s (239 to 272 ft/s), at 2.20 s, 71.9 m (236 ft) up: derived from the heights
landing           45.80 s, within 2.11 s, 90% interval 45.53 to 46.51 s; 35.52 s from apogee, at 11.0 m/s (36 ft/s) on average, within 2.1 m/s (7 ft/s), 90% interval 9.9 to 12.0 m/s (32 to 40 ft/s)
flight time       45.00 s, within 3.06 s, 90% interval 45.39 to 46.12 s
drogue descent    21.8 m/s (72 ft/s), within 2.2 m/s (8 ft/s), 90% interval 20.4 to 23.1 m/s (66 to 76 ft/s), from apogee at 10.28 s to the main's opening at 21.40 s, 390.1 m (1280 ft) to 148.4 m (487 ft) up; the mean rate from apogee: height lost over time taken, so the fall from rest there is included
main descent      6.0 m/s (20 ft/s), within 0.8 m/s (3 ft/s), 90% interval 5.5 to 6.5 m/s (18 to 22 ft/s), from the main's opening at 21.40 s, within 1.06 s, 90% interval 20.80 to 21.26 s, to landing at 45.80 s, 148.4 m (487 ft) to 2.1 m (7 ft) up
top acceleration  withheld: the log has no accelerometer; HPR Sim doesn't difference a height twice to make one, as its steps would read as spikes of many g
burnout           no sooner than 0.88 s: the top speed's time, 2.20 s (1.40 s after liftoff), less its bound, 1.32 s. Derived from the heights, burnout may have come later by any amount; 95% lower end 2.24 s
smoothed apogee   390.3 m (1281 ft), 90% interval 369.9 to 410.7 m (1213 to 1348 ft), at 10.25 s
health card       pad assumed: too little of it in the log; heights on the readings' zero, noise from the flight's scatter
                  barometer: 984 samples, 982 fused, 0 rejected, 2 not weighed, 0 resets; 100.0% inside the gate; mean NIS 0.0199; largest test ratio 0.0152 at 21.7 s, Mach 0.06
                  barometer de-weighted: charge 10.9–11.9 s
                  pass back: every step smoothed

with the day's air: the pad at 27.0 °C, 13.8 K over the standard's at its pressure altitude, 280.5 m (920 ft) (from --pressure); each height times 1.0483, then a 90% interval fitted with the air's errors drawn
apogee            409.0 m (1342 ft) above the pad, 90% interval 397.8 to 412.4 m (1305 to 1353 ft)
top speed         82.1 m/s (269 ft/s) up, 90% interval 77.9 to 83.3 m/s (255 to 274 ft/s)
descent rate      11.5 m/s (38 ft/s) mean, 90% interval 10.8 to 11.6 m/s (35 to 39 ft/s)

How far to trust it. Measured by the logger, read by HPR Sim from its log, not simulated. Each
reading states the bound its error stayed within on HPR Sim's synthetic flights. They cover rates
from 500 to 0.5 samples a second, steps up to 10 m or 100 Pa, and air within 15 K of standard. A
reading the log can't support is withheld, with the reason. The top speed is derived from the
heights, and withheld from Mach 0.8, where a barometer's port may read the flow over the nose. For a
record or a certification, the altimeter's own reading is the one to log, and the range safety
officer decides.
More: https://hpr.fusionspace.co/reading-a-flight-log.html
warning: readings, issue #701: the heights are the altitude the log's record holds, for most loggers the logger's own height column, and nothing here checks it against the height a logged pressure gives; public logs' height columns have read above their own pressure's height, and a pad reading taken off inside the logger can carry a step, so a height, speed or rate off the track may be off by more than its bound
warning: readings, issue #725: the 90% intervals and lower ends were fitted and judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder, runs on longer from sample to sample, or dips deeper at a charge can make an interval hold less than it says
warning: readings, issue #761: a charge's pressure transient that climbs into the track's top no faster than a coast can reads as the apogee, however high it stands; no synthetic logger writes one, so the apogee's height, its time, their bounds and the rates of descent measured from the apogee were never held against one
warning: readings, issue #774: the apogee time's bound counts the track's noise once where the other bounds count it at both ends, so it may be too narrow, and the mean descent rate's bound, which carries it, with it; it held on the synthetic flights it was tuned on
warning: readings, issue #779: the main's opening is read where the descent slows, and its bound takes the canopy as full the moment it opens; a real canopy takes time to stretch its lines and fill, so the main may have opened earlier than the bound allows, and higher
warning: readings, issue #872: the top speed's bound carries the barometer's port error at a wind tunnel's coefficient of 0.02; flight logs show steady port errors several times that, and on public flights with an accelerometer to check against, the barometer's top read high, on some by more than the bound holds
warning: readings, issue #876: the log holds less than 2 s before liftoff, or no liftoff was read to tell, and every synthetic log the bounds were tuned on and the intervals judged on starts 2 to 10 s before it; a shorter pad gives a poorer zero and a different start to the climb, so these bounds and intervals were never held to a log cut this close to launch
warning: readings, issue #958: the synthetic barometers the intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals of readings off a barometer isn't measured
warning: readings, issue #1052: the 90% intervals of liftoff, the apogee's height and time, the top speed, landing, the flight time and the mean descent rate were fitted and checked on synthetic flights alone; no real flight with a truth taken apart from its log, such as a second logger's or a ground tracker's record, has checked them, and a real logger's port, noise or day's air may make them miss more often than they say. A warm day does: on the synthetic flights flown more than 10 K warmer than the standard atmosphere, above about 25 °C at sea level, the apogee's height, the top speed and the rates of descent lay above their intervals more often than 1 time in 5. Give hpr analyze the day's --temperature: without it their bounds allow for 15 K, about 30 °C at sea level, and a hotter day can pass even those
warning: readings, issue #1056: the apogee time's 90% interval is fitted over the synthetic loggers together and leans by logger; on the synthetic AltOS logs, whose sample rate drops at apogee, the truth lay later than the interval more often than 1 time in 20, and on another synthetic logger's earlier, so the interval may hold less than it says
warning: readings, issue #1062: the 90% intervals of liftoff, landing and the flight time are fitted over the synthetic loggers together and lean by logger; a logger's sample rate and step move each reading in ways one share of its bound doesn't follow, so on some loggers an interval holds less than it says
warning: readings, issue #1070: the top acceleration's 90% interval is fitted over the two synthetic loggers with an accelerometer together and leans by logger; on the synthetic AltOS logs the truth lay above it more often than 1 time in 10, the flattering side for a load, and on the 500 Hz inertial logs never outside it. Burnout's interval, a clipped top's lower end and a burnout floor's lower end lean too, so on some loggers or designs each holds less than it says
warning: readings, issue #1281: a barometer's port error reads the top speed high and a vented bay's lag reads it low, and which of the two a log's climb shows hasn't been read on the logs that read low in the climb; which way this top speed leans isn't known. A logger that smooths its heights before it logs them reads it low too, and no log says it was smoothed
warning: readings, issue #1301: the bounds take the barometer's gain error as 0.25% of the pressure's change from the pad, a reading of the MS5607 datasheet's band for a sensor at 0 to 50 °C that the sheet doesn't state as a gain; for a colder or hotter sensor the sheet's band is wider than the bounds take, so the heights', the top speed's and the descent rates' bounds may be too narrow
warning: smoother, issue #725: the smoother's 90% intervals were judged on synthetic flights whose loggers' noise was drawn from datasheets and from a few public logs, and no synthetic log has been compared as a whole with real logs of its family; a real logger whose noise is louder or runs on longer from sample to sample can make them hold less than they say
warning: smoother, issue #876: the log holds less than 2 s before liftoff, and every synthetic log the smoother's intervals were judged on starts 2 to 10 s before it; a shorter pad gives a poorer zero for the barometer and the accelerometer, so the intervals were never held to a log cut this close to launch
warning: smoother, issue #958: the synthetic barometers the smoother's intervals were judged on draw a noise unlike real files'. A real Blue Raven holds each value for two rows over white noise at 25 Hz, the fast correlated term fitted to it is drawn on every synthetic logger, and about a quarter of real logs dip deeper at a charge than the synthetic pulse; how that moves the intervals isn't measured
warning: smoother, issue #981: the smoother's 90% intervals are checked on synthetic flights alone; no real flight with a truth taken apart from its log has checked them, and a real logger's port, noise or charges may make them miss more often than they say
warning: smoother, issue #1041: with no trusted GNSS track across the flight's heights, the smoothed heights and speeds hold the day's air at a prior of 15 K either side of the standard atmosphere, which no measurement of launch days backs; on a day hotter than that the truth lies outside the interval, the heights and speeds reading too small, and on a colder day too large
warning: day's air, issue #1782: the corrected readings' intervals are fitted on synthetic flights alone; no real flight has checked them
warning: day's air, issue #1788: the intervals take the temperature given to be within 2 K of the pad's air, which may be too narrow for a weather station's temperature; and a logger that takes its pad as sea level makes the corrected heights read high where the pad's pressure is below 1,013.25 hPa, and low where it is above. Beside it (#1942: the turn to geometric height takes the standard's gravity at every latitude), the corrected readings read low below about 45.5° latitude, by 0.04% at 40.8° N and 0.17% at 25° N, and high above, about 0.03% at 49° N
warning: day's air, issue #1790: the corrected top speed's interval takes the air's moisture from nine stations' soundings, none humid or coastal. On 12 humid and coastal stations' midday soundings, on days more than 10 K warmer than standard, a corrected speed 100 to 500 m above the pad reads 0.4 to 0.5% of the speed lower against the truth than on the nine stations', in the mean and at the 5th percentile, and more on a morning flight; higher up it isn't sized. So on a humid field the true speed may lie above the interval more often than the interval allows (#1977: with humid midday soundings drawn on the synthetic flights, the truth lay above it more often than 1 time in 20 on days within 10 K of standard)
warning: day's air, issue #1805: the corrected apogee and descent rate take the air's moisture from the same nine dry stations' soundings as the top speed, and how far humidity pulls a corrected height low isn't sized, so on a humid field they may read low past their intervals; and a temperature given more than 2 K off the pad's air can put a day colder than the intervals' coldest on the warm side of the cold-day warning's line, with no cold-day warning
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>
```

<!-- cli: end -->

#### A logger of your own

A logger of your own is read by a file you write for it, each JSON with a schema
([JSON output](#json-output)):

- `--print-mapping` prints what a table's header states, as a column mapping to edit, and reads
  nothing more. It's the same with `--json`, and not stamped with `tool`, so it reads back.
- `--mapping FILE` reads a table by its column mapping. The mapping can mark the column that is
  the barometric altitude above the pad as the primary track. `--sheet N` names the workbook's
  sheet the table is on, `.xlsx` or a bare `.xls`, from 0. A workbook of one sheet needs none.
- `--layout FILE` reads binary records, or the block of a serial console's capture the layout
  names, by a record layout. It takes no `--sheet`.
- `--fip-header FILE` reads a Featherweight Raven's FIP export that lost its header line when it
  was pasted into a workbook. It reads the export under the header line the file states
  ([below](#a-fip-export-below-no-header)). `--sheet N` picks the workbook's sheet, `.xlsx` or
  a bare `.xls`. With none, the workbook must have only one. The rows saved as text read too.
- `--record` prints the record the log reads into, every channel in SI units (degrees for
  angles), as one JSON document, in place of the readings.

A log is read by one of `--mapping`, `--layout` and `--fip-header`, never two. The JSON output's
`log` object names the file given, as `mapping`, `layout` or `fip_header`. A mapping or layout
that doesn't follow its schema is refused, exit code 1, naming the field by its JSON path, such as
`columns[1].unit`. One the log contradicts, such as a primary track on the clock's column,
is refused naming the column. [Reading your own logger](your-own-logger.md) works one invented
logger through each.

<a id="a-fip-export-below-no-header"></a>A FIP header file has two keys. `header` is the header
line the Featherweight Interface Program writes for an export of the same channels. It gives each
channel's `Time@` clock, its value and its `bILBA` status cell.

`pasted` lists the columns, counted from 1, that another table pasted over the export covers.
Leave it out when none are. A key the schema doesn't name is refused, naming it. For an invented
export of three channels, the first's clock and value covered by a pasted table, which leaves that
channel out:

```json
{
  "header": "Time@Axial Accel (Gs),Axial Accel (Gs),bILBA,Time@Baro (Atm),Baro (Atm),bILBA,Time@[Altitude (Baro-Ft-AGL)],[Altitude (Baro-Ft-AGL)],bILBA",
  "pasted": [1, 2]
}
```

A log read under a stated header is marked as one read by your own description, as a mapping's
is. Its readings are only as right as that header
([A FIP export pasted below no header](format/flight-logs.md#a-fip-export-pasted-below-no-header)).

### `hpr weather`

`hpr weather` writes down the air and the wind over a launch site, level by level from the ground
up. At each height it gives the pressure, temperature, humidity, and the wind's speed and the
[direction it blows from](glossary.md#wind-direction). That list of levels is a *profile* (a
[sounding](glossary.md#sounding), when a weather balloon measured it). It comes from one of five
sources:

| source | what it is | command |
|---|---|---|
| Open-Meteo | a free weather service's forecast, or its archive of past forecasts ([Launch-day weather](weather.md)) | `hpr weather open-meteo --latitude 32.99 --longitude -106.97 --time 2026-10-02T18:00Z` |
| University of Wyoming | a weather balloon's measurements, from the station's latest launch before yours ([Weather-balloon soundings](soundings.md)) | `hpr weather wyoming --station 72364 --time 2025-06-21T15:30Z` |
| GFS | NOAA's global forecast model, on a 0.25° grid, fetched or read from a whole file you download ([NOAA forecasts: GFS and RAP](nomads.md)) | `hpr weather gfs --latitude 32.99 --longitude -106.97 --cycle 2026-09-30T00Z --hour 18` |
| RAP | NOAA's 13 km (8.1 mi) forecast model over the contiguous U.S. and nearby Canada and Mexico ([NOAA forecasts: GFS and RAP](nomads.md)) | `hpr weather rap --latitude 32.99 --longitude -106.97 --cycle 2026-09-30T12Z --hour 6` |
| ERA5 | a [netCDF](glossary.md#netcdf) file you download from Europe's climate data service: the past weather, reconstructed ([ERA5 weather files](format/era5.md)) | `hpr weather era5 era5.nc --latitude 47.21 --longitude 9.00 --time 2020-02-22T13:00Z` |

`hpr sim --weather` flies a profile ([the profile file](#the-profile-file)). Each source's page
flies Calisto, RocketPy's example rocket, through the weather it fetched.

> **How far to trust it.** `hpr weather` runs each source's reader from the library and adds no
> physics of its own. Each reader is checked against the recorded answers on its source's page.
> Offline tests run the sources through `hpr weather` from saved answers.
>
> Each run writes the profile the library builds from the same bytes, to the last bit, and lists
> the same levels left out. Fetching online isn't tested automatically. It was run once by hand, on
> 30 September 2026, for all four online sources. On a network that inspects encrypted traffic,
> every fetch fails
> ([Fetching over HTTP](online-data.md#fetching-over-http)). How good a forecast is at your launch
> is not measured.

The tests in
[`crates/hpr-cli/tests/weather.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-cli/tests/weather.rs)
run the four online sources through `hpr weather` offline, from a saved answer and from the
cache. They run ERA5 from its file.

#### Asking for the weather

- **Times are UTC**, written `2025-06-21T15:30Z`: the date, a `T`, the hour and minutes, and a
  `Z` for UTC. Seconds are optional, and so are the minutes: `2026-09-30T00Z` is midnight. A
  time without its `Z` is refused, so local time can't be mistaken for UTC.
- **Open-Meteo** reads the forecast at `--time`, between the two hours around it. Add
  `--historical` for a launch already gone: that asks Open-Meteo's archive of past forecasts.
  `--model` names one of Open-Meteo's weather models, by the name its documentation gives. By
  default it picks one ([What the simulator asks for](weather.md#what-the-simulator-asks-for)).
- **Wyoming** takes the [station](glossary.md#station)'s number, such as station 72364 for Santa Teresa,
  New Mexico ([finding a station](soundings.md#what-the-simulator-asks-for)), and your launch `--time`. It
  fetches that station's latest sounding before the launch. Soundings are named for 00 and 12 UTC,
  and the balloon goes up about an hour before. The example's 12 UTC sounding left at 11:02.
  `--bufr` asks for the detailed version, a row every second or two of the climb.
- **GFS and RAP** take the [forecast run](glossary.md#forecast-run-cycle) and the hour. `--cycle` is
  when the run started, and `--hour` is how many hours after it the forecast is for. GFS runs every
  6 hours and RAP every hour. [What the simulator asks for](nomads.md#what-the-simulator-asks-for)
  lists the hours each run covers, and how long NOAA keeps them.
- **ERA5** reads a file you downloaded, at your site and time
  ([Getting a file](format/era5.md#getting-a-file)).

#### Online, offline, and saved answers

The first time you ask, `hpr weather` fetches the answer over HTTPS. It keeps a copy in the
simulator's cache folder ([Where the cache lives](online-data.md#where-the-cache-lives);
`HPR_CACHE_DIR` moves it). Ask again and it reads the copy while that is fresh
([How long a copy stays fresh](online-data.md#how-long-a-copy-stays-fresh)). If the network fails,
it falls back to an older copy, and the output says so. On a slow network it waits two minutes at
most ([At a launch site](online-data.md#at-a-launch-site)).

- `--offline` never goes online. It answers from the cache, fresh or not. With no copy it fails,
  with exit status 1, and names what it would have fetched.
- `--from FILE` reads an answer saved earlier and touches neither the network nor the cache. It
  reads Open-Meteo's JSON, the Wyoming archive's CSV, or a [GRIB2](glossary.md#grib2) file for GFS
  and RAP. For GFS and RAP, still give `--latitude` and `--longitude`. The file covers an area, and
  the site picks the point in it. For Open-Meteo and Wyoming, the file says where and when it's
  for. So the options that choose what to fetch are refused beside it: Open-Meteo's `--latitude`,
  `--longitude`, `--historical` and `--model`, and Wyoming's `--station`, `--time` and `--bufr`.
  Open-Meteo's `--time` stays, and must fall within the file's hours. A GRIB2 file is checked as a
  fetched one is. It must be on its model's grid, and when you give `--cycle` and `--hour`, it
  must be that run and hour. Check the first line of the output, which says where and when the
  profile is for.
- `--output FILE` (or `-o`) writes the profile as JSON, described below.

A fetch that takes more than a tenth of a second says so on standard error when that's a
terminal. It shows `waiting for nomads.ncep.noaa.gov, 1 s`, then, once the answer starts to
arrive, `fetching from nomads.ncep.noaa.gov: 48.2 kB so far, 2 s`. Each goes over the one before,
gone when the answer is in. `hpr motors fetch`, `hpr motors search` and `hpr sim` fetching a motor do the
same ([Fetching over HTTP](online-data.md#fetching-over-http)).

The simulator reads the small GRIB2 files that NOAA's download server, NOMADS, cuts out around a
site. It reads whole GFS files you download yourself too, which are packed more tightly
([A whole GFS file](nomads.md#a-whole-gfs-file)). The decoder also reads fields compressed as JPEG
2000 images, which RAP's whole files use. But no whole RAP file has been run through `hpr weather`
yet ([Files in JPEG 2000](nomads.md#files-in-jpeg-2000)).

#### An example

This reads a recorded answer from Open-Meteo's archive, for Spaceport America in New Mexico at 15:30
UTC on 21 June 2025. It writes the profile to `profile.json`. (The page's run writes into a scratch
folder, shown as `<the scratch folder>`; `hpr` prints the path you give it.)

<!-- cli: example `hpr weather open-meteo --time 2025-06-21T15:30Z --from crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json --output profile.json`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr weather open-meteo --time 2025-06-21T15:30Z --from crates/hpr-net/tests/fixtures/replay/open-meteo-historical.json --output profile.json
Open-Meteo at 32.99655° N, 106.96947° W, for 2025-06-21T15:30:00Z
Read from open-meteo-historical.json
Weather data by Open-Meteo.com (CC BY 4.0)

         height  pressure         temp  humidity       wind  from
     m MSL (ft)       hPa      °C (°F)         %  m/s (mph)   ° T
 1400.0  (4593)     859.5   29.6  (85)        18   3.3  (7)   162
 1482.0  (4862)     850.0   28.2  (83)        16   2.9  (6)   189
 2014.4  (6609)     800.0   23.4  (74)        16   2.8  (6)   225
 3160.6 (10369)     700.0   14.5  (58)        28   6.8 (15)   236
 4439.1 (14564)     600.0    3.3  (38)        60   9.8 (22)   219
 5894.6 (19339)     500.0   -7.0  (19)        70   9.9 (22)   200
 7604.0 (24948)     400.0  -17.1   (1)        34   8.3 (19)   218
 9712.0 (31864)     300.0  -31.5 (-25)         8   4.4 (10)   261
10981.7 (36029)     250.0  -41.2 (-42)         9  10.6 (24)   261
12465.1 (40896)     200.0  -52.2 (-62)        13   9.8 (22)   253
14276.4 (46838)     150.0  -64.8 (-85)        18   9.9 (22)   263
16716.8 (54845)     100.0  -70.8 (-95)        12   6.3 (14)   253
18863.9 (61889)      70.0  -66.2 (-87)         4   7.8 (17)   164
20940.5 (68703)      50.0  -60.0 (-76)         0   5.4 (12)   108
24212.5 (79437)      30.0  -54.0 (-65)         0   8.6 (19)   083

Left out: 5 levels
  below the ground, 5 levels: 1000 hPa, 975 hPa, 950 hPa, 925 hPa, 900 hPa

Profile written to <the scratch folder>/profile.json

How far to trust it. A weather model's forecast, not a measurement. HPR Sim's profile gives back
every level it keeps of Open-Meteo's answer to rounding error, checked on recorded answers; the
forecast itself is not yet checked here against measured winds or a flight's log. On launch day, go
by the latest forecast and the wind measured at the field; the range safety officer decides.
More: https://hpr.fusionspace.co/weather.html
```

<!-- cli: end -->

The first line says where and when the profile is for:

- for Open-Meteo, its model's [grid point](glossary.md#grid-point) nearest the site
- for GFS and RAP, the site itself, blended from the four grid points around it
- for Wyoming, where the balloon was released

The ground comes first: its height above sea level ([MSL](glossary.md#height-above-sea-level-msl))
and its pressure in hectopascals (hPa; 1,013 hPa is sea level's standard). Then come its temperature
and humidity, and the wind 10 m (33 ft) above it. Each pressure level above the ground follows.

The levels the model gives below the ground are listed as left out. Here the weather file's ground is at about
1,400 m (4,593 ft), and its pressure levels from 1,000 to 900 hPa lie beneath it. Where each value comes from, and why levels
are left out, is on the source's page.

A level no air on Earth has is listed as left out too, such as one with a wind of 18,882 m/s
(42,238 mph) in a damaged file. If the ground is like that, or half a forecast's
levels, `hpr weather` refuses the file and says why. It names the unit the numbers seem to be in when it
can tell ([the limits, and where they come from](physics/atmosphere.md#could-these-levels-be-air-on-earth)).
A sounding has [its own rules](soundings.md#how-the-answer-becomes-a-sounding).
What looks odd but is kept gets a `note:` line, and an entry in `notes` with `--json`: today, a
sounding that stops [inside its last row](soundings.md#how-the-answer-becomes-a-sounding).

#### The profile file

`--output` writes the profile in SI units, the way the library holds it. Its `levels` run from the
lowest up, each with:

| field | unit |
|---|---|
| `height_msl_m` | meters above sea level |
| `temperature_k` | kelvin |
| `pressure_pa` | pascals (100 Pa = 1 hPa) |
| `relative_humidity` | a fraction: `0.18` is a humidity of 18%; `null` for ERA5, which the simulator reads as dry air |
| `wind_speed_m_s` | meters per second |
| `wind_direction_from_rad` | radians clockwise from true north, where the wind comes from |

The file opens with a `tool` object naming the program that wrote it. Then comes `kind`, which
says what the figures are: `measured` for a balloon sounding, `forecast`, or `reanalysis` for ERA5.
Then comes `trust`, the note the printed result ends with, so a saved profile keeps how far to
trust it. Nothing checks or uses these three keys. The library reads past them, and reads a profile
saved before they were written too.

After them come the `levels` above, then `latitude_rad` and `longitude_rad`, the latitude and
longitude the profile was measured or forecast at, in radians (east positive). Last is
`wind_interpolation`, how the wind is blended between levels (`speed_direction`). A profile saved
by an older `hpr weather` has no `longitude_rad`, and still reads; an older `hpr`, which refuses a
key it doesn't know, refuses a profile that has one. The Rust library reads the file back as a
[`SoundingProfile`](api/hpr_atmos/profile/struct.SoundingProfile.html), with the same checks.
`hpr sim --weather FILE` flies it, from an `--elevation` within its levels, and refuses a profile
with no winds. The text output and `--json` give the same levels with the direction in degrees.

#### What the profile leaves out

- **Time between forecast hours**, for GFS and RAP: pick the run and hour nearest your launch.
  Open-Meteo and ERA5 blend the two hours around it; ERA5 blends its file's two times however far
  apart they are. A Wyoming sounding is the latest at or before the time asked for, which need
  not be the nearest. The saved profile keeps no time, so `hpr sim`, `hpr mc`, `hpr fit` and
  `hpr compare` warn on every flight in one that nothing checks it against the launch's
  ([issue #1263](https://github.com/nrdptel/fusionspace-eridanus/issues/1263)). Air from another
  hour may differ either way: cooler or windier air reads the apogee low, and calmer air the drift
  short. The warning shows whatever the hour.
- **The site's real ground.** A forecast's ground is its model's smoothed terrain, not your pad's
  height. An ERA5 file has no ground at all: its pressure levels start at 1,000 hPa, which can lie below a
  high site.
- **Humidity in ERA5.** The simulator doesn't read it yet, so ERA5's profile is dry air, and a
  flight in it warns ([issue #595](https://github.com/nrdptel/fusionspace-eridanus/issues/595),
  [the weather's warnings](VALIDATION.md#the-weather-warnings)): on a humid day the apogee reads
  low.
- **The wind near the ground.** Below the lowest level the profile's wind is held, and between
  levels it runs in straight lines, not the curve the real wind takes near the ground. A flight in
  it warns ([issue #890](https://github.com/nrdptel/fusionspace-eridanus/issues/890)), unless the
  table is calm or `hpr fit` flies its fitted wind instead; which way the drift errs isn't
  measured.
- **Above the top level**, the library carries the air on as the standard atmosphere and holds
  the top wind. Each source's page gives its top. GFS's and RAP's fetches reach about 31 km
  (19 mi) and 16 km (9.9 mi); a balloon sounding can end early; an ERA5 file's top is the highest
  level you asked for, about 5.6 km (3.5 mi) above sea level at 500 hPa, under many apogees. A
  flight that rises past the top prints a warning naming the profile's file, such as
  `warning: profile.json, the flight rose to 9000 m above sea level, 3400 m above the weather
  profile's highest level at 5600 m; above it, the end level's wind is held and ...` (the worked
  case below, as the library's test gives it). `hpr mc`
  gives its highest flight and counts how many went past. `hpr sim` checks the 1,000 scattered
  flights its [apogee's ranges](#the-apogees-ranges) come from too. The highest of them can
  rise past the top while the flight stays under it, so its warning can come alone. It says how
  many rose past, how high the highest went and how far past the top, and whether the flight
  itself stayed below. The run goes on; fetch or ask for levels that reach past your apogee to
  clear it.
- **How much the held wind can matter.** Where the real wind keeps its direction and grows with
  height above the top, as under a jet stream, the held wind is too weak: the drift there is too
  short, and the landing reads too far upwind, which for a flight that drifts downwind of the
  pad is too close to it. In
  [issue #1222](https://github.com/nrdptel/fusionspace-eridanus/issues/1222)'s worked case, a
  profile topped at 5.6 km (3.5 mi) above sea level under a jet stream, a flight to 9.0 km
  (5.6 mi) above sea level on a drogue falling at 25 m/s (82 ft/s) drifts about 1.3 km (0.81 mi)
  short on the way down to the top level alone; the climb adds more. That is one case, not a
  bound.
- **Numbers no air on Earth has.** A profile edited or made by hand can hold pressures in hPa,
  heights in feet or directions in degrees, where the file's names say Pa, m and rad. `hpr sim`,
  `hpr mc`, `hpr fit` and `hpr compare` hold its levels to the check the weather readers use
  ([the limits, and where they come from](physics/atmosphere.md#could-these-levels-be-air-on-earth)).
  They warn of the levels that fail, and name the unit the numbers seem to be in when they can tell.
  They also warn of a direction past a full turn. The check is for gross errors only, and the
  flight still goes on.
- **The site's distance from the profile.** `hpr sim` and `hpr mc` warn when the site given by
  `--latitude` and `--longitude` lies more than 100 km (62 mi) from where the profile was
  measured, along the ground. The distance is a judgment, not a measured limit. GFS, RAP and
  ERA5 profiles are interpolated to the site itself, and Open-Meteo answers for its model's grid
  point nearest the site, at most about 20 km (12 mi) away on a 0.25° grid. A balloon sounding
  is measured at its station, which may be farther. A profile without a longitude is compared by
  latitude alone.

## Scripting and shells

What a script or a shell gets from `hpr`: its JSON documents, its exit codes and its completion scripts.

### JSON output

With `--json`, a command prints exactly one [JSON](https://www.json.org) document on standard
output, and nothing on standard error. That holds when the command fails, too. What the text's
`warning:` and `note:` lines say is in the document's own fields instead, such as `hpr sim`'s
`notes`, `warnings`, `flags` and `issues`. Each document has a published [JSON Schema](https://json-schema.org), which
describes its fields and units:

| output | schema |
|---|---|
| `hpr sim` | [`sim.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/sim.schema.json) |
| `hpr motors list` | [`motors-list.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/motors-list.schema.json) |
| `hpr motors show` | [`motors-show.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/motors-show.schema.json) |
| `hpr motors search` | [`motors-search.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/motors-search.schema.json) |
| `hpr convert` | [`convert.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/convert.schema.json) |
| `hpr analyze` | [`analyze.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/analyze.schema.json) |
| `hpr analyze` with more than one log | [`analyze-together.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/analyze-together.schema.json) |
| `hpr analyze --record` | [`analyze-record.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/analyze-record.schema.json) |
| `hpr weather` | [`weather.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/weather.schema.json) |
| `hpr completions` | [`completions.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/completions.schema.json) |
| any failure | [`error.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/error.schema.json) |

Every document opens with the same `tool` object, the program that wrote it:
`{"name": "FusionSpace HPR", "version": "0.2.3", "designation": "FS-ACHERNAR \u00b7 SW \u00b7 TOOL 001"}`.
The text is ASCII, so the designation's middle dot `·` is written as its escape `\u00b7`. Every
JSON reader reads that back as the dot
([Exporting a flight](exporting-a-flight.md#which-program-wrote-a-file)). An error document's
`help` lists what to do about the failure, the lines the text output starts with `help:`. It's
empty when there's nothing to suggest.

The sidecar of a CSV recording ([Exporting the recording](#exporting-the-recording)) has its own
schema, [`sim-export-meta.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/sim-export-meta.schema.json).
Three files `hpr analyze` reads have schemas too, with no `tool`, as a person writes them:

- the column mapping, [`analyze-mapping.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/analyze-mapping.schema.json),
  which `--print-mapping` prints
- the record layout,
  [`analyze-layout.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/analyze-layout.schema.json)
- the FIP header,
  [`analyze-fip-header.schema.json`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/schema/cli/analyze-fip-header.schema.json)

Units are SI, and each field's name says its unit: `total_impulse_ns` is in newton-seconds and
`diameter_m` in meters. The exceptions say so in their names too:

- `hpr sim` gives angles in degrees (`latitude_deg`) and margins in calibers (`margin_cal`)
- `hpr weather` gives the wind's direction in degrees (`wind_from_deg`) and humidity as a fraction
  (`relative_humidity`, 0 to 1)
- `hpr motors list` keeps the catalog's millimeters (`diameter_mm`)
- `hpr motors search` keeps the site's millimeters and cents (`diameter_mm`, `unit_price_cents`)

Numbers aren't rounded, so a converted value can end in digits such as `0.0036000000000000003`. A
motor's figures carry no more precision than its curve file.

FusionSpace HPR is released but not yet at version 1.0, so the fields may still change. The schemas are published beside the
code, and a change to a document changes its schema in the same commit.

<!-- cli: example `hpr motors show I170G --json`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr motors show I170G --json
{
  "tool": {
    "name": "FusionSpace HPR",
    "version": "0.2.3",
    "designation": "FS-ACHERNAR \u00b7 SW \u00b7 TOOL 001"
  },
  "kind": "copied",
  "trust": "How far to trust it. Copied from ThrustCurve.org's curve file, downloaded October 28, 2026, not measured by HPR Sim: the size, masses and delays from the file's header, the impulse, thrusts and burn time from its curve, which can differ from the maker's rated figures. Each file is checked against ThrustCurve.org's figures and OpenRocket's reading of its impulse and peak thrust, not against the maker's data: checks of the file, not of the motor. The motor's printed data and its maker's instructions come first, and the range safety officer decides. More: https://hpr.fusionspace.co/pick-a-motor.html",
  "motors": [
    {
      "name": "I170G",
      "manufacturer": "AeroTech",
      "source": {
        "kind": "catalog",
        "format": "eng",
        "files": [
          {
            "simfile_id": "5f4294d20002e9000000076b",
            "page_url": "https://www.thrustcurve.org/simfiles/5f4294d20002e9000000076b/",
            "format": "eng",
            "measured_by": "certification_test",
            "license": "public_domain",
            "flown": true,
            "check": {
              "passes": false,
              "total_impulse_ns": {
                "file": 405.6075,
                "stated": 418.54
              },
              "average_thrust_n": {
                "file": 171.16639977905803,
                "stated": 171.78
              },
              "burn_time_s": {
                "file": 2.369667764955967,
                "stated": 2.4
              }
            }
          }
        ]
      },
      "diameter_m": 0.054,
      "length_m": 0.151,
      "propellant_mass_kg": 0.227,
      "loaded_mass_kg": 0.528,
      "total_impulse_ns": 405.6075,
      "impulse_class": "I",
      "curve_impulse_class": "I",
      "average_thrust_n": 171.16639977905803,
      "peak_thrust_n": 207.3,
      "burn_time_s": 2.369667764955967,
      "burn_start_s": 0.0069876404494382035,
      "burn_end_s": 2.376655405405405,
      "curve_end_s": 2.4,
      "delays": [
        {
          "kind": "seconds",
          "value": 10.0
        }
      ]
    }
  ],
  "warnings": [
    {
      "motor": "I170G",
      "line": null,
      "kind": "unusual",
      "message": "I170G's curve file 5f4294d20002e9000000076b is more than 1% from ThrustCurve.org's figures for it: total impulse -3.09%, burn time -1.26%"
    }
  ]
}
```

<!-- cli: end -->

A failure prints an error document. Its `kind` matches the exit status, and `milestone` is set
only for a command not available yet. Here `hpr sim --offline` refuses a copy of the test rocket
above whose motor is an invented one, without `--motor`, as neither the file, the bundled catalog nor
the cache holds a curve for it:

<!-- cli: example `hpr sim validation/fixtures/ork/guides/no-curve.ork --offline --json`, exits 1; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/guides/no-curve.ork --offline --json
{
  "tool": {
    "name": "FusionSpace HPR",
    "version": "0.2.3",
    "designation": "FS-ACHERNAR \u00b7 SW \u00b7 TOOL 001"
  },
  "error": {
    "kind": "input",
    "message": "configuration [Z9-INVENTED] can't be flown as the file has it. No thrust curve for Z9-INVENTED: no embedded curve, and no motor of that manufacturer and designation in the bundled catalog. Invented Z9-INVENTED is not in HPR Sim's cache of ThrustCurve.org, and the run is offline",
    "command": "sim",
    "milestone": null,
    "help": [
      "with a network connection, `hpr motors fetch --manufacturer Invented Z9-INVENTED` fetches it into the cache",
      "give a motor with --motor"
    ]
  }
}
$ echo $?
1
```

<!-- cli: end -->

One failure has a result to give: `hpr motors fetch` prints the motor it couldn't save, with exit status 1.
Its document is then the motor's, and `not_saved` says why.

### Exit codes

| Exit code | `kind` in JSON | meaning |
|--:|---|---|
| 0 | - | The command did what was asked. |
| 1 | `input` | An input was missing, unreadable or refused, such as a motor the catalog doesn't have. |
| 2 | `usage` | The command line was wrong: an unknown command or option, or a missing argument. |
| 3 | `not_available` | The command is registered, but the milestone that brings it hasn't come yet. |

`hpr --help` and `hpr --version` print text and exit with 0, even with `--json`.

### `hpr completions`

`hpr completions` writes a script that lets your shell complete `hpr`'s commands and options when
you press Tab. Save it where your shell looks for completions:

| shell | command |
|---|---|
| bash | `hpr completions bash > ~/.local/share/bash-completion/completions/hpr` |
| zsh | `hpr completions zsh > ~/.zfunc/_hpr`, with `fpath+=~/.zfunc` before `compinit` in `~/.zshrc` |
| fish | `hpr completions fish > ~/.config/fish/completions/hpr.fish` |
| PowerShell | `hpr completions powershell >> $PROFILE` |
| elvish | `hpr completions elvish >> ~/.config/elvish/rc.elv` |

## What it leaves out

- **Fin flutter.** No `hpr` command checks a fin for flutter or gives a flutter margin, though the
  drag's warnings say which way one would lean. Where they do, `hpr sim`, `hpr mc`, `hpr compare`
  and `hpr fit` note that a rocket's fins weren't checked. A Rust
  program can work out a fin's flutter speed ([When fins flutter](when-fins-flutter.md)).
- **Some unpowered separations, a dropped stage's accuracy, and a rocket `.json`'s parachutes.**
  `hpr sim` flies powered separations, one or several in turn. It flies a lone unpowered one
  before apogee only if the part that keeps the nose has a device open by then. A dropped stage
  flies as a point under its devices' drag, so its landing is rough. It flies a `.ork` file's
  parachutes and streamers, but a rocket's `.json` comes down with no recovery
  device ([what it doesn't fly yet](#what-hpr-sim-doesnt-fly-yet)).
- **Readings within bounds, with intervals.** `hpr analyze` gives each reading within a
  bound or withheld, on every layout it reads. Twelve readings give a 90% interval too, and a floor
  a lower end in its place ([The 90% intervals](physics/log-readings.md#the-90-intervals)), with
  [the smoother's](physics/smoother.md) apogee and health card. It gives no Mach number and takes no top
  acceleration from a board's three axes. It finds no deployment but the main's opening, from the
  descent's rate.
- **Only OpenRocket's design files and the HPR design format.** `hpr convert` and `hpr sim` read
  OpenRocket's `.ork` and the HPR design format's `.hpr` and `.hprz`, not RockSim's `.rkt` or
  RASAero's `.CDX1`
  ([how the formats compare](format/hpr.md#how-it-compares-with-other-design-formats)).
- **No validation check.** The validation cases and their reference results are files in the
  repository, not part of the tool. To re-run them, clone the repository and run
  `cargo xtask validate --check` ([what it checks](accuracy.md#the-census)).
- **RockSim is unchecked.** OpenRocket opens the files `hpr convert` writes
  ([evidence row G25](evidence.md#g25)); whether RockSim does isn't checked.
- **Stock from one site.** `hpr motors search` covers only what motor.fusionspace.co does
  ([what it leaves out](motor-stock.md#what-it-leaves-out)). It has no filter by total impulse or
  by reload case.
- **80 catalog motors can't fly by name.** The catalog has no curve file for them that
  reads ([the whole catalog](physics/motor.md#the-whole-catalog)). A motor newer than the
  catalog's October 28, 2026 capture needs its `.eng` or `.rse` file, or its curve
  [fetched from ThrustCurve.org](#motors-from-thrustcurveorg) into the cache. `hpr motors search`
  lists motors you can buy, not their curves.
- **Downloads for three systems** ([Running it](#running-it)). On other systems, `hpr` is built
  from source with Rust.
- **The text output is for people.** Its layout may change between versions. Scripts should read
  `--json`, whose schemas are published.
