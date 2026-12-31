# FusionSpace HPR

Here's a simulated flight, as [HPR Sim](https://hpr.fusionspace.co/) flies it: the how-to guides'
Level 1 rocket, an OpenRocket design, on an AeroTech H170M motor.

```text
$ hpr sim validation/fixtures/ork/guides/level-1.ork
apogee                1065.1 m (3494 ft) above the site at 11.62 s
rail exit speed       26.3 m/s (86 ft/s)
vertical descent      4.5 m/s (15 ft/s) at landing under `Parachute`
top speed             285.6 m/s (937 ft/s) at 1.73 s
```

Those are four lines of what it prints. [The whole readout](#install-and-first-flight) also gives
the apogee's 50% and 90% ranges, each with how many of 60 real flights such a range held, and a
warning for each known error the flight meets.

[FusionSpace HPR · Sim](https://hpr.fusionspace.co/) (called hpr-sim before release 0.1) flies a
hobby or high-power rocket from the rail to the ground. It tells you how far to trust the numbers
it gives. It's written in Rust, and you can use it from the command line, from Python or as a
library. It's open source and works offline, and I built it to fit inside other projects. It's
checked against independent simulators and real flights, and the results are published, misses
included.

[![vs RocketPy, same inputs: the gated metrics that pass](docs/images/census-badge.svg)](docs/accuracy.md#the-census) [![real flights: the mean apogee error against its target](docs/images/real-flights-badge.svg)](docs/accuracy.md#real-flights)

**Status:** version 0.2.3 is the latest release, and HPR Sim isn't ready to rely on yet. The plan
estimates when each next release may come, with room for work running long
([each release's estimate](https://hpr.fusionspace.co/plan.html#when-each-release-may-come)).
The documentation is at
<https://hpr.fusionspace.co/>: a searchable guide, with the API reference (rustdoc) beside it.

## What works today

This is what `main` does, which holds release 0.2.3 and any work since, and
[the changelog](CHANGELOG.md) says what each release holds. Every model cites its source and has tests.
[Start here](docs/start-here.md#what-works-today) lists each part with its page.

- It flies a rocket in six degrees of freedom (6-DOF), three of position and three of rotation,
  with its mass changing in flight. The aerodynamics run from subsonic to supersonic. The air is
  the standard atmosphere or a measured one, with winds that change with height. It covers
  staging, clusters and air starts, and recovery with drift.
- You build a rocket part by part, with OpenRocket's catalog of 3,449 makers' parts built in, or
  read it from a design file.
- It reads OpenRocket `.ork` designs whole and writes them back, and it has an open design format
  of its own (`.hpr`, `.hprz`). Motors come as `.eng` and `.rse` files: ThrustCurve.org's
  1,004 solid motors are bundled, the 924 with a curve file fly offline, and a newer one is
  fetched from there once.
- Online data is optional: weather (Open-Meteo's forecasts, weather-balloon soundings and NOAA's
  GFS and RAP forecast models), [a site's elevation](https://hpr.fusionspace.co/elevation.html) and
  [live motor stock and prices](https://hpr.fusionspace.co/motor-stock.html). The elevation is
  Open-Meteo's, or from a GeoTIFF terrain file of your own. Stock and prices come from
  [motor.fusionspace.co](https://motor.fusionspace.co), matched to ThrustCurve.org's thrust
  curves. Everything else works offline on macOS, Windows and Linux.
- The library runs [Monte Carlo dispersion](https://hpr.fusionspace.co/monte-carlo.html), seeded
  and reproducible, and [sensitivity analysis](https://hpr.fusionspace.co/sensitivity.html) by
  Morris screening and Sobol' indices. It also does
  [optimization](https://hpr.fusionspace.co/optimization.html) of design numbers and choices:
  CMA-ES, NSGA-II's trade-offs between goals, and EGO for slow models. `hpr mc` runs the Monte
  Carlo from the command line.
- `hpr analyze` reads a flight log on its own, with no design file. It uses the format's own reader,
  or a mapping or layout you write. From any logger's barometric altitude or pressure, it takes the
  liftoff, apogee, top speed and landing. Each one comes within a bound held on synthetic flights, or it's withheld
  with the reason.
- It exports flights as `.csv`, `.json`, `.parquet`, `.geojson` or `.kml`, and there's a Python
  package. A C interface and a WebAssembly package, not published yet, fly a rocket from C or
  JavaScript ([C and the browser](https://hpr.fusionspace.co/c-and-the-browser.html)).

**How far to trust it:** every figure is an estimate from a model, not a measurement, and never a
go/no-go verdict. Against 60 logged flights of fliers' own designs, the simulated apogee missed by
12.1% on average without signs (the mean absolute miss), outside the 5% target. On average it read high, by 8.0%. It
can err either way: from about Mach 0.8 the drag reads high, so a fast rocket's apogee reads low.
Plan a waiver or a field's ceiling with room above the simulated apogee
([Accuracy at a glance](#accuracy-at-a-glance) below). The motor's printed data and your range
safety officer (RSO) are authoritative.

The 60 flights' weather is ERA5, a reanalysis of past weather, generated using Copernicus Climate Change Service information
2026, and contains modified Copernicus Climate Change Service information 2026; neither the
European Commission nor ECMWF is responsible for any use made of it.

## What doesn't work yet

- Diagnosing what went wrong in a flight (`hpr diagnose`) refuses for now. Searching a design
  from the command line (`hpr optimize`) refuses too.
- RockSim, RASAero and RocketPy files; 3D flight replay; a web or mobile app. The desktop app's
  first window opens a design and flies it, and doesn't edit or plot yet
  ([The app](https://hpr.fusionspace.co/app.html)).
- Motors other than commercial solid ones: no hybrids, liquids or research motors before
  release 1.0.
- Effects a flight leaves out: gusts, a motor's thrust off its axis, and a parachute's opening
  shock. A turbulence model exists, but no flight uses it.
- Tip-off, the rocket pitching as it leaves the rail, is flown by default for a design with two or
  more rail guides at different stations along the body. It's held to another simulator's in
  still air, not yet in a crosswind, and no real flight checks it
  ([tip-off](docs/physics/flight.md#tip-off)).
- Accuracy: simulated apogees miss real flights' logged ones by more than the target (above).
  Drag past Mach 1 is lightly checked, and only small angles of attack are modeled.
  [Start here](docs/start-here.md#what-doesnt-work-yet) lists the gaps you're most likely to meet,
  and [the roadmap](docs/ROADMAP.md) the order of the work.

## Install and first flight

Release 0.2.3 has files for six systems: Linux on x86-64, Linux on 64-bit ARM, Macs with Apple
silicon, Intel Macs, Windows on x86-64 and Windows on ARM. Each way gives you the `hpr` command, the Python package
or the library:

- **The command line with Homebrew,** on a Mac or on Linux:
  `brew install nrdptel/tap/fusionspace-hpr`.
- **The command line with Scoop,** on Windows:
  `scoop bucket add fusionspace https://github.com/nrdptel/scoop-bucket` once, then
  `scoop install fusionspace/fusionspace-hpr`.
- **The command line by hand,** on any of the six: download your system's archive, such as
  `fusionspace-hpr-0.2.3-x86_64-unknown-linux-gnu.tar.gz`, from
  [the releases page](https://github.com/nrdptel/fusionspace-eridanus/releases), or, with Rust,
  run `cargo binstall fusionspace-hpr-cli@0.2.3` or
  `cargo install fusionspace-hpr-cli --version 0.2.3 --locked`.
- **Python,** on any of the six: `pip install fusionspace-hpr==0.2.3`, then
  `from fusionspace import hpr`.
- **A Rust program,** on any of the six: `cargo add fusionspace-hpr@0.2.3`, then `use hpr::…`.

[Install a release](https://hpr.fusionspace.co/getting-started.html#install-a-release) names each
system's files, and [the changelog](https://github.com/nrdptel/fusionspace-eridanus/blob/main/CHANGELOG.md) says
what each release does, how far to trust it, and its known gaps.

This README and the site describe the `main` branch, which may hold work done since release
0.2.3; the build below has it all
([which version these pages describe](https://hpr.fusionspace.co/getting-started.html#which-version-these-pages-describe)).
If you have an older release, install 0.2.3. Before it, `hpr analyze` could read an apogee too low, with no
warning, from a log whose barometer stops, from a logger that slows down before the top, or from an RRC3's
CSV file. And a motor named with its delay, such as `G12-5`, could fly another motor.
Before 0.2.2, `hpr analyze` could also read the apogee, the top speed, burnout or a descent rate wrong, with
no warning, from a log that misses part of the flight, as when a radio loses packets
([a gap in the heights](https://hpr.fusionspace.co/physics/log-readings.html#a-gap-in-the-heights)).
With no gap, 0.2.0 and 0.2.1 could read a descent too slow after a landing above the pad or from a logger
that slows as it lands, and burnout seconds late from a charge's jolt near the top.
Before 0.2.1, `hpr sim` prints only the speed as the last rail guide leaves. With two or more guides,
that reads above the speed some competitions' minimums count
([rail exit speed](https://hpr.fusionspace.co/stability-for-certification.html#rail-exit-speed)).
Release 0.1.0 also doesn't warn that the flight margin may read high from Mach 0.6 and past Mach 0.8
([#1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290),
[#1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198)).

To build it yourself instead, clone this repository. You need [Git](https://git-scm.com) and
[rustup](https://rustup.rs), Rust's installer. The first build fetches the pinned Rust version and
takes a few minutes.
[Getting started](https://hpr.fusionspace.co/getting-started.html#what-you-need) lists what
each operating system needs.

```bash
git clone https://github.com/nrdptel/fusionspace-eridanus
cd fusionspace-eridanus
cargo install --path crates/hpr-cli --locked
```

That puts `hpr` on your path. Fly the how-to guides' rocket, an OpenRocket design saved with an
AeroTech H170M:

<!-- cli: example `hpr sim validation/fixtures/ork/guides/level-1.ork`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/guides/level-1.ork
Level 1 guide rocket (level-1.ork)
configuration 1 of 2: [H170M-10]
help: --config flies the others, by number or name: 2 [I175WS-9]
a simulated flight, not a measurement

static margin         1.63 calibers on the pad, 1.69 calibers off the rail; least in flight 1.69 calibers, at 0.12 s, before apogee
CG and CP             0.811 m (31.9 in) and 0.923 m (36.3 in) aft of the nose tip, off the rail; the CG from the parts as the file draws them
apogee                1065.1 m (3494 ft) above the site at 11.62 s
apogee, 50% range     988.3 to 1139.4 m (3242 to 3738 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     915.9 to 1281.4 m (3005 to 4205 ft); such a range held the logged apogee on 50 of 60 flights
rail exit speed       26.3 m/s (86 ft/s)
delay                 apogee 9.48 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end (#1813), with the charges held; the motor's delay is 10 s; its charge fires 0.52 s after apogee; the delay may fire 2.0 s short or long by NFPA 1125's tolerance for certification firings (flown delays leave it, most often early, #1830): climbing at 14.7 m/s (49 ft/s) with an airspeed of 14.7 m/s (49 ft/s) to 2.52 s after apogee (no speed for a fall with nothing open, which HPR Sim doesn't predict)
vertical descent      4.5 m/s (15 ft/s) at landing under `Parachute`

motor: 1 × H170M (from the bundled catalog, as of October 28, 2026) in `Motor mount tube`, lit at launch
recovery: `Parachute` at the ejection charge, 0.520 m² of drag area, opened at 12.14 s
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of vertical rail above its aft end, in calm air
note: the file's 1 recovery device flies as OpenRocket flies it. Each opens fully at its event, with the file's drag coefficient or OpenRocket's own. Once one opens, the rocket descends as a point under the open devices' drag alone
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: apogee's ranges, issue #1814: the counts of logged flights such a range held treat the 60 flights as independent, but flights of one design or one owner share their errors, so how often such a range holds is known less closely than the count reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen to 65.2% to 94.4% if the flights count as 30 independent ones
warning: apogee's ranges, issue #1815: the motors' burn time is scattered by 9.2%, the low end of the 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the ranges may read a little narrow; the apogee moves little with burn time at a fixed impulse, so they would widen only a little
warning: apogee's ranges, issue #1878: the mass without motors is scattered by 10.75%, from the quartiles of 24 rockets' design-file and as-built masses. A re-check of 23 gives 10.4% the same way, but a standard deviation of 13.6%. Of the masses drawn, 90% lie within 17.7% of the file's, but only 18 of the 23 rockets did, and 4 of the other 5 were heavier. So on this count the ranges may read narrow, mostly at the low edge
warning: drag, issue #67: a cone-like nose's or shoulder's pressure drag reads high from Mach 0.7 (about twice a measured cone's at Mach 0.85, still +15% at 1.5). On MIL-HDBK-762's 3:1 tangent ogive HPR Sim gives 0.006 at Mach 0.7, where the handbook has 0. HPR Sim's nose drag is about 9 times the handbook's 0.007 at Mach 0.9, 3 times its value at Mach 1 and twice at 1.1 (#1828). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.84 at 1.7 s
warning: drag, issue #68: base drag reads high from Mach 0.6 to 1.2 (0.225 against a measured 0.156 at Mach 0.9). Against bases measured near zero angle of attack with no support behind them, the rule reads 0.024 to 0.101 high on the base area from Mach 0.6 to 0.9 (#1812). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. On Hart's measured free flight of a fin-stabilized body, HPR Sim's formulas worked by hand read the whole drag 19% to 38% high from Mach 0.8 to 1.2. It peaks at Mach 1.08, not 1.04 to 1.05 (#635). What that does to a real flight's apogee is not yet sized (#709). This flight reaches Mach 0.84 at 1.7 s
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Near Mach 1 and above, the drag a tunnel model's fins added measured about twice what the fins alone give, so the drag there reads low too. This flight reaches Mach 0.84 at 1.7 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high, by 0.024 at Mach 0.71 and 0.035 at 0.82 on a full-scale base, and by up to 0.101 on others up to Mach 0.9 (#68). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.84 at 1.7 s
warning: flight, issue #1813: a motor's ejection delay is timed from its thrust curve's last point. NFPA 1125 §7.8.4, and the certifiers with it, start it where the thrust falls below 5% of its peak. On this flight's motor that point comes 0.22 s before the curve's last. On the 924 catalog motors' curves the last point comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires that much late, and the optimum delay reads that much short. Where the charge fires near or before apogee, the deployment speed reads low, the side that flatters; well after it, high
warning: drag, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee and top speed then read low, the side that flatters a waiver. The flutter margin reads high. From below it the rail-exit speed reads high, the side that flatters. The apogee and top speed read high, the safe side for a waiver, if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: stability, issue #1290: on one of two wind-tunnel models, the center of pressure sat 0.11 to 0.92 calibers aft of the tunnel's at Mach 0.6 and 0.8, as the report's curve reads; fitted over −3° to 4°, about 0.08 at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 0.84 at 1.7 s
warning: stability, issue #1198: the center of pressure sat 0.67 to 1.35 calibers aft of a wind tunnel's on two models at Mach 0.9, so past Mach 0.8 the flight margin may read high. Three comparisons that would size this are not yet made in full, and a fourth gap is read by eye only. NASA's four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel from Mach 0.6 past Mach 1. HPR Sim is not yet scored against either. The Basic Finner is not scored from Mach 0.78 to 1. At Mach 1.08, just past it, HPR Sim's center of pressure sits forward of the measured one, the safe side (#619). On one fin planform, read by eye, the fins' lift rises faster from Mach 0.8 to 1 than in NACA TN 3671 and DATCOM (#1346). This flight reaches Mach 0.84 at 1.7 s
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift at apogee reads too near nominal: by 14 m to 76 m for a typical build and 56 m to 262 m at the limit, on two invented rockets off a vertical rail in calm air. That flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high for a typical build and 1.2% to 1.8% at the limit, the safe side for a waiver
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05, but for three points near Mach 0.7 to 0.8, which DRDC puts down to possible fin damage. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. DRDC's 2000 range fits of the Basic Finner go the other way: HPR Sim reads 40% and 46% above them near Mach 0.64 and 0.77. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.84 at 1.7 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.84 at 1.7 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

event                   time                 height                    speed
liftoff               0.00 s      0.4 m      (1 ft)     0.0 m/s     (0 ft/s)
rail exit             0.12 s      1.9 m      (6 ft)    26.3 m/s    (86 ft/s)
burnout               2.14 s    406.4 m   (1333 ft)   240.4 m/s   (789 ft/s)
apogee               11.62 s   1065.1 m   (3494 ft)     0.1 m/s     (0 ft/s)
charge               12.14 s   1063.7 m   (3490 ft)     5.1 m/s    (17 ft/s)
deployment           12.14 s   1063.7 m   (3490 ft)     5.1 m/s    (17 ft/s), airspeed 5.1 m/s (17 ft/s)
ground hit          245.78 s      0.0 m      (0 ft)     4.5 m/s    (15 ft/s)
(heights are the center of gravity's above the site; speeds are over the ground, and a deployment's
airspeed through the air)

top speed             285.6 m/s (937 ft/s) at 1.73 s
top Mach number       0.842
landing               0.7 m (2 ft) from the pad at 245.78 s, at 4.5 m/s (15 ft/s)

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

The `help:`, `note:` and `warning:` lines go to standard error and the flight alone to standard
output. So `> flight.txt` saves the flight and leaves them on the terminal. The static margin is
how far the center of pressure lies behind the center of gravity, in
[calibers](https://hpr.fusionspace.co/glossary.html#caliber), or body diameters. Then fly your own:
`hpr sim my-rocket.ork`. A motor HPR Sim doesn't carry is fetched from ThrustCurve.org once, then
flies offline. Three guides go further:
[Fly your .ork](https://hpr.fusionspace.co/fly-your-ork.html),
[Pick a motor](https://hpr.fusionspace.co/pick-a-motor.html) and
[Check stability for a certification flight](https://hpr.fusionspace.co/stability-for-certification.html).

## Accuracy at a glance

Here's what HPR Sim has been compared with, and how it came out. A "code-to-code" line says how
closely HPR Sim agrees with another simulator, not which of the two is right. Only the real
flights are measurements, and on those HPR Sim misses its target.

The table sums up the census: the numbers the validation reports hold HPR Sim to, counted once
each ([the census](docs/accuracy.md#the-census)). Each is also a check. CI (continuous
integration), the checks that run on every change, fails when one moves, better or worse, until the
change is accepted with a written reason. A gate fails the run when a number falls outside it, and
a target is reported but never fails it. CI flies the RocketPy comparisons again on every change.
The OpenRocket and real-flight ones need files CI doesn't have, so it holds their committed numbers.

<!-- census: written by `cargo xtask census --accept` from validation/reports/census.json; do not edit -->

| compared with | kind | held to | flights (speed) | result |
|---|---|---|---|---|
| [RocketPy 1.13.0](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): descents under a parachute | code-to-code, same inputs | gate: each metric's tolerance, 0.1% to 3% | 5 descents | 30 of 30 gated metrics pass |
| [RocketPy 1.13.0, patched](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): whole flights on the same drag | code-to-code, same inputs | gate: each metric's tolerance, 0.05% to 3% | 9 flights (8 subsonic, 1 transonic) | 142 of 142 gated metrics pass; apogee +0.04% to +1.21%; 11 not scored, each for a written reason |
| [RocketPy 1.13.0, patched](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): whole flights, each code on its own drag | code-to-code, each code's own drag | target: each metric's tolerance, 0.1% to 3%, reported, not enforced | 6 flights (5 subsonic, 1 transonic) | 75 of 102 metrics within target; apogee −7.28% to +10.30% |
| [OpenRocket 24.12](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): calm flights of OpenRocket's examples | code-to-code, each code's own model | no target; an apogee more than 5% off needs a written cause | 54 flights (53 subsonic, 1 transonic); 3 more not flown | apogee −37.93% to +13.80%; apogee within 5% on 45 of 53, largest speed within 5% on 50 of 53, margin within 0.2&nbsp;calibers on 52 of 53, launch mass within 1% on 54 of 54, mass at rod clearance within 1% on 50 of 54, center of mass at rod clearance within 0.2&nbsp;calibers on 54 of 54; 3 values withheld by the report |
| [OpenRocket 24.12](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): calm flights of the private designs | code-to-code, each code's own model | no target; an apogee more than 5% off needs a written cause | 35 flights (28 subsonic, 6 transonic, 1 supersonic); 2 more not flown | apogee −4.84% to +13.60%; apogee within 5% on 34 of 35, largest speed within 5% on 34 of 35, margin within 0.2&nbsp;calibers on 35 of 35, launch mass within 1% on 35 of 35, mass at rod clearance within 1% on 35 of 35, center of mass at rod clearance within 0.2&nbsp;calibers on 35 of 35 |
| [the public flights' altimeter logs](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/census.md): real flights | measured | target: mean absolute apogee error 5% | 12 flights (5 subsonic, 7 transonic) | mean absolute apogee error 8.8% (target 5%, missed); apogee −29.16% to +10.39%; apogee within 5% on 3 of 12, climb's RMS height error within 3% of apogee on 2 of 7 |

<!-- census: end -->

The census doesn't count 60 more real flights, from a private collection. On those, HPR Sim's
apogees are +8.0% above their logs on average and OpenRocket's +6.7%, both outside the 5% target
([private collection](docs/accuracy.md#real-flights-of-the-private-collection)).

OpenRocket has flown the 12 public flights too, and any other simulator can be scored on them by
the same rule ([the open benchmark](docs/benchmark.md)).

The census doesn't count three flights against MAPLEAF, a third open-source simulator, either:
subsonic, straight up in calm air. When both codes fly the same drag and gravity, their apogees
agree within 0.02&nbsp;m (0.07&nbsp;ft). With each code's own drag they differ by −0.22% to +7.63%.
Neither code is the truth: this compares the two, not either with a real flight
([MAPLEAF](docs/accuracy.md#three-flights-against-mapleaf)).

"Patched" means RocketPy 1.13.0 run with two fixes from RocketPy's own pull requests, which
correct the point it takes the burn's turning moments about
([why](docs/accuracy.md#whole-flights-against-rocketpy)).

## Python

`crates/hpr-py` builds `hpr`, a Python package over the library's builder. With it you build a
rocket part by part or read a design file, fly it, and get its recording as NumPy arrays.
`pip install fusionspace-hpr` installs it from PyPI, and
[Python](https://hpr.fusionspace.co/python.html) says how to build and use it.

## The command line

`hpr` is the command-line tool, and [The command line](https://hpr.fusionspace.co/cli.html)
shows each command's output. This table is generated from the commands the tool registers, so it
lists only what exists. A "not yet" command refuses, with exit status 3, until the milestone that
builds it.

<!-- cli: commands, written by `cargo xtask cli` from the registered commands; do not edit -->

| command | what it does | reads | prints | status |
|---|---|---|---|---|
| `hpr sim` | Fly a design (.ork, .hpr, .hprz or a rocket's .json) off a rail and print its flight; save its recording with `--export` | `.ork`, `.hpr` or `.hprz`, a rocket's `.json`, a motor from the bundled catalog, `.eng` or `.rse`, or fetched from ThrustCurve.org | text, JSON, a recording as `.csv`, `.json`, `.parquet`, `.geojson` or `.kml` | available ([how to use it](https://hpr.fusionspace.co/cli.html#hpr-sim)) |
| `hpr convert` | Convert a motor file between .eng and .rse, write a catalog motor as either, or convert a design between .ork, .hpr and .hprz | `.eng`, `.rse`, the bundled catalog, a design as `.ork`, `.hpr` or `.hprz` | `.eng` or `.rse`, `.ork`, `.hpr` or `.hprz`, text, JSON | available ([how to use it](https://hpr.fusionspace.co/cli.html#hpr-convert)) |
| `hpr motors` | Look up motors in the bundled catalog, read a .eng or .rse motor file, fetch a curve from ThrustCurve.org, or search vendors' stock and prices | `.eng`, `.rse`, the bundled catalog, motor.fusionspace.co's stock and prices, fetched or saved, ThrustCurve.org's curves, fetched and cached | text, JSON | available ([how to use it](https://hpr.fusionspace.co/cli.html#hpr-motors)) |
| `hpr weather` | Fetch a launch day's weather, or read a weather file, as a profile of air and wind | Open-Meteo, a University of Wyoming sounding, GFS or RAP, fetched or saved, a whole GFS file, an ERA5 `.nc` | text, JSON, a profile as `.json` | available ([how to use it](https://hpr.fusionspace.co/cli.html#hpr-weather)) |
| `hpr mc` | Fly a design many times with its inputs scattered at random, and print how its apogee and landing spread; save every flight with `--export` | what `hpr sim` reads: a design and its motor | text, JSON, every flight's draw and outcome as `.csv` | available ([how to use it](https://hpr.fusionspace.co/cli.html#hpr-mc)) |
| `hpr optimize` | Search a design's parameters for a goal | - | - | not yet: [M6.3](https://hpr.fusionspace.co/decisions-and-roadmap.html#m6-3) |
| `hpr compare` | Set a flight log against a simulation of it: how far the logged height and speed lie from the simulated, and each reading beside the simulation's | a flight log, as `hpr analyze` reads it, a design, its motor and the launch, as `hpr sim` reads them | text, JSON, a figure as `.svg`, with its data as `.csv` | available ([how to use it](https://hpr.fusionspace.co/cli.html#hpr-compare)) |
| `hpr fit` | Fit a design's simulation to its flight's log: the drag, impulse, wind and mass it points to, most with a 90% interval | a flight log, as `hpr analyze` reads it, a design, its motor and the launch, as `hpr sim` reads them | text, JSON | available ([how to use it](https://hpr.fusionspace.co/cli.html#hpr-fit)) |
| `hpr analyze` | Read a flight log and print its readings, with no design file | a flight log in any layout HPR Sim reads, by its own reader, more logs of one flight, side by side on one timeline, a workbook's sheet or a raw dump's recording, as chosen, another logger's table by a column mapping, binary records or a console capture by a record layout, a Raven FIP export below no header, by the header stated, for a ghost file, a design and its launch, as `hpr sim` reads them | text, JSON, a ghost file as `.json`, `.czml` or `.gltf` | available ([how to use it](https://hpr.fusionspace.co/cli.html#hpr-analyze)) |
| `hpr diagnose` | Diagnose what went wrong in a flight from its log | - | - | not yet: [M7.4](https://hpr.fusionspace.co/decisions-and-roadmap.html#m7-4) |
| `hpr completions` | Print a shell completion script for `hpr` | - | a bash, elvish, fish, powershell or zsh script, JSON | available ([how to use it](https://hpr.fusionspace.co/cli.html#hpr-completions)) |

<!-- cli: end -->

## Where the details are

[The documentation site](https://hpr.fusionspace.co/) has every page, and you can search it. The
same pages read here on GitHub:

- [Start here](docs/start-here.md) says what works, what doesn't and how far to trust it.
- [Getting started](docs/getting-started.md) flies a first rocket.
- [Accuracy](docs/accuracy.md) has every validation result.
- Each model's page gives its equations and sources.
- [The changelog](CHANGELOG.md) says what each release changed.
- [Getting involved](docs/getting-involved.md) finds a club, a youth program or a mentor, and says how to take part here.
  The [code of conduct](CODE_OF_CONDUCT.md) says [how to reach the maintainer in private](CODE_OF_CONDUCT.md#reporting-an-issue).

`cargo xtask site` builds the site on your machine.

## Building

The toolchain is pinned in `rust-toolchain.toml`, so [rustup](https://rustup.rs) installs the right
version on first use.

```bash
cargo test --workspace --all-features   # unit tests
cargo xtask wasm-check                  # the pure core builds for wasm32-unknown-unknown
cargo deny check                        # dependency licenses, advisories and sources
cargo xtask site                        # build the documentation site and check its links
```

`cargo test` also runs the design format's generated TypeScript and Python readers. So it needs
Node.js 22.18 or later and Python 3.11 or later on the path
([TypeScript and Python](docs/format/hpr.md#typescript-and-python)).

`cargo xtask site` needs mdBook 0.5: `cargo install mdbook --version 0.5.4 --locked` (the version
CI uses) or `brew install mdbook`. The site is built from `docs/` into `target/site`: open
`target/site/index.html`, or read [`docs/start-here.md`](docs/start-here.md) on GitHub.

Validation work uses a local reference library (other simulators, papers, motor data), pinned in
`validation/refs.lock.toml` and downloaded into the gitignored `refs/`. Fetching it needs `git`,
`curl` and [uv](https://docs.astral.sh/uv/); the OpenRocket oracle also needs Java 17+.

```bash
cargo xtask refs fetch    # fetch everything to its pinned state (safe to rerun)
cargo xtask refs verify   # re-hash everything against the pins
cargo xtask refs doctor   # which tools and oracles work on this machine
```

The workspace's crates live under `crates/`, and `docs/ARCHITECTURE.md` says what each one is for.
[The roadmap](docs/ROADMAP.md) lists the open work and [its archive](docs/roadmap-done.md) what's
done.

## Design

HPR Sim is part of FusionSpace, my family of rocketry tools. It follows FusionSpace's
[product system](https://github.com/nrdptel/fusionspace-design/blob/main/product/README.md): the
rules for how its tools look, word things and show how far to trust a result. The product system
is versioned apart from the brand system, which is at Rev C. HPR Sim pins the product system at
revision E, its December 21, 2026 commit `9e06699`, which adds the notice strip. It changes how HPR Sim presents numbers, not
how it computes them. [The decision record](docs/decisions/0164-the-fusionspace-product-system.md)
says what's adopted. The product system milestone ([M0.6](docs/decisions-and-roadmap.md#m0-6))
brought the site, the command line, the plot and the exports in line with it.

- The system's [principles](https://github.com/nrdptel/fusionspace-design/blob/main/product/principles.md)
  and [foundations](https://github.com/nrdptel/fusionspace-design/blob/main/product/foundations.md)
  apply to everything. On top of them, the command line follows
  [`cli.md`](https://github.com/nrdptel/fusionspace-design/blob/main/product/cli.md), the
  documentation site [`web.md`](https://github.com/nrdptel/fusionspace-design/blob/main/product/web.md),
  and numbers, plots and exports
  [`data.md`](https://github.com/nrdptel/fusionspace-design/blob/main/product/data.md).
- The site's theme and fonts and the command line's color styles are the system's files, copied in
  unchanged with their license lines ([third-party notices](THIRD-PARTY-NOTICES.md)). The plot,
  the site's figures and the badges above use its
  [`tokens/`](https://github.com/nrdptel/fusionspace-design/blob/main/product/tokens/) colors
  and its fonts, Cascadia Mono and Archivo, and no others. `cargo xtask figures` fails an SVG
  that doesn't ([the rules](docs/writing.md#figures-in-the-systems-colors-and-fonts)).
- The designation `FS-ACHERNAR · SW · TOOL 001` names HPR Sim like a part. Achernar is its
  internal name, one of the stars of project Eridanus, and then come software and tool 1
  ([the decision that named it](docs/decisions/0198-the-2026-10-07-project-eridanus.md)).
  `hpr --version`, the site's title block and every file HPR Sim writes show it beside the version.
  Files stamped with the earlier `FS · SW · TOOL 005` still read.
- Its [`review.md`](https://github.com/nrdptel/fusionspace-design/blob/main/product/review.md) checklist runs before each release.

## License

`FS-ACHERNAR · SW · TOOL 001` · version 0.2.3 · part of [FusionSpace](https://fusionspace.co).
Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option. The app's own code, under `apps/`, is the exception: it is source-available, under
[`FSL-1.1-ALv2`](apps/LICENSE.md). Third-party sources and their licenses are listed in
[THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

The FusionSpace name, its logo (four nose cones) and the banners in `.github/brand/` are mine, and
these licenses don't cover them (see fusionspace-design's
[`TRADEMARKS.md`](https://github.com/nrdptel/fusionspace-design/blob/main/TRADEMARKS.md)).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions. A contribution under `apps/` is taken under that folder's license
instead.
