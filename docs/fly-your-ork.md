# Fly your .ork

Fly a rocket designed in OpenRocket with `hpr sim` from the command line, and learn to read the
numbers it prints.

**This guide flies a rocket you designed in [OpenRocket](glossary.md#openrocket) with `hpr sim`,
from the command line, and says how to read what it prints.** It's for a flier who has a `.ork`
file and wants a second simulator's view of it.

> **How far to trust it.** Every flight here is a model's estimate, not a measurement. Against 60
> logged flights of fliers' own designs, HPR Sim's apogee averaged 8.0% above the logged one. It
> was within 10% on 31 and read low on 15, by at most 20%. `hpr sim` says so under each result
> below.
>
> [Accuracy](accuracy.md) says how close HPR Sim comes to OpenRocket and to real flights, and its
> summary sits at the top of the
> [README](https://github.com/nrdptel/fusionspace-eridanus#accuracy-at-a-glance). The outputs on
> this page are made by running each command, and CI checks that they still match what the `main`
> branch's `hpr` prints. Log your altimeter's reading; the range safety officer (RSO) decides.

The steps:

1. [Fly the file as it is](#fly-the-file-as-it-is).
2. [Choose the configuration and the launch](#choose-the-configuration-and-the-launch).
3. [Fetch a motor the simulator doesn't have](#fetch-a-motor-the-simulator-doesnt-have).
4. [Plot it, or save the numbers](#plot-it-or-save-the-numbers).
5. [When the simulator refuses](#when-the-simulator-refuses).
6. [When your margin differs from OpenRocket's](#when-your-margin-differs-from-openrockets).

You need `hpr` installed: the README's
[Install and first flight](https://github.com/nrdptel/fusionspace-eridanus#install-and-first-flight)
installs a release or builds it from the repository. The outputs below are the `main` branch's,
which may hold changes made since release 0.2.3
([which version these pages describe](getting-started.md#which-version-these-pages-describe)).
Release 0.1.0 prints no apogee ranges, and doesn't warn that the flight margin may read high from
Mach 0.6 and past Mach 0.8, so install 0.2.3 if you have it.

The examples fly the guides' own rocket,
[`validation/fixtures/ork/guides/level-1.ork`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/guides/level-1.ork).
It's a 66 mm (2.6 in), 0.82 kg rocket with a 38 mm motor mount and one parachute on the motor's
ejection charge. It's saved with two motors, an AeroTech H170M and an I175WS. OpenRocket 24.12 opens
it. Run the commands from a copy of the repository, or put your own file's path in its place.

## Fly the file as it is

**`hpr sim` with the file's name flies its default configuration, with the motors, delays and
parachutes the file holds.** The guide rocket's motors are in the catalog built into the simulator, so
it flies with no network:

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

The lines under the configuration are the ones to read first. Each height and speed is in SI,
with feet or feet per second in parentheses:

- `static margin` is how far the [center of pressure](glossary.md#center-of-pressure-cp) sits
  behind the [center of gravity](glossary.md#center-of-gravity-cg), in body diameters
  ([calibers](glossary.md#caliber)). The line gives it as the rocket leaves the rail, and its
  least value before apogee. A rocket with a fin set of one or two fins has a different margin
  for each direction the air crosses it. `hpr sim` prints the least
  ([Flight metrics](physics/metrics.md#stability-margins)). [Check stability for a certification flight](stability-for-certification.md)
  says how to use it.
- `CG and CP` gives where the center of gravity and the center of pressure sit as the rocket
  leaves the rail, measured from the nose tip. They're the two points the margin comes from.
- `apogee` is the highest point of the center of gravity, above the launch site.
- `apogee, 50% range` and `apogee, 90% range` say between which heights the apogee fell in half,
  and in nine tenths, of 1,000 more flights with the inputs scattered. Each ends with how many of
  60 logged flights such a range held: 18 for the 50% range, which is too few, and 50 for the
  90% range ([the apogee's ranges](cli.md#the-apogees-ranges)).
- `rail exit speed` is the speed as the rocket leaves the rail. The slower it is, the more a
  crosswind tips the rocket just after. The guide rocket's file draws no rail buttons or lugs, so
  its speed is taken as its aft end leaves the rail: an upper bound, as the warning on issue
  [#1201](https://github.com/nrdptel/fusionspace-eridanus/issues/1201) says. A design with two or
  more guides gets a second line, `with one guide left`: the slower speed some competitions'
  minimums count ([which to use](stability-for-certification.md#rail-exit-speed)).
- `delay` gives the coast from burnout to apogee, with the charges held, beside the delay the
  file sets. Here the H170M's 10 s charge fires about half a second after apogee. The line ends
  with how far the delay may fire short or long, and the speed at either end where the simulator
  predicts one.
  [Pick a motor](pick-a-motor.md#choose-the-delay) says how to choose one.
- `vertical descent` is how fast the rocket comes down under its open parachutes, without the wind's
  drift.

The `recovery` line names each parachute, when it opened and its drag area. The events table
gives each event's time, height and speed. The `note` says how the parachute is flown: it opens
fully at once, as OpenRocket's does. [The command line](cli.md#flying-a-design) explains every
line, and any `warning` you may see.

## Choose the configuration and the launch

**`--config` picks another of the file's configurations, by its number, its name or its motors.**
The output's second and third lines list them. A configuration the file leaves unnamed is called
by its motors and delays in brackets. So the guide rocket's second is `[I175WS-9]`, and
`--config 2`, `--config I175WS-9` and `--config i175ws-9` all fly it.

**`hpr sim` doesn't fly the launch conditions saved with the file's simulations: give them as
options.** A note names a stored site elevation, rod or wind that differs from the flight. Without them, the rocket flies from a 1.5 m (4.9 ft) vertical rail at sea level, at
0° N, 0° E, in calm air. Set the site's elevation for every real field: air thins with height, and
a rocket climbs higher from a high one. `--rail-length` runs from the rocket's aft end to the
rail's top: from its fin tips if they reach past the tube. So take a standoff or blast deflector
the rocket sits on off the rail's length as sold. This flies the second configuration from a field
1,400 m (4,593 ft) up. The rail's top is 2.4 m (7.9 ft) above the rocket's aft end, the rail is
tilted 5° toward the west, and a 4 m/s (8.9 mph) wind blows from the west:

<!-- cli: example `hpr sim validation/fixtures/ork/guides/level-1.ork --config 2 --elevation 1400 --rail-length 2.4 --inclination 85 --heading 270 --wind 4 --wind-from 270`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/guides/level-1.ork --config 2 --elevation 1400 --rail-length 2.4 --inclination 85 --heading 270 --wind 4 --wind-from 270
Level 1 guide rocket (level-1.ork)
configuration 2 of 2: [I175WS-9]
help: --config flies the others, by number or name: 1 [H170M-10]
a simulated flight, not a measurement

static margin         1.61 calibers on the pad, 1.69 calibers off the rail; least in flight 1.69 calibers, at 0.17 s, before apogee
CG and CP             0.811 m (31.9 in) and 0.923 m (36.3 in) aft of the nose tip, off the rail; the CG from the parts as the file draws them
apogee                1174.3 m (3853 ft) above the site at 11.51 s
apogee, 50% range     1093.5 to 1248.9 m (3587 to 4098 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     1014.8 to 1390.8 m (3329 to 4563 ft); such a range held the logged apogee on 50 of 60 flights
rail exit speed       36.8 m/s (120 ft/s)
delay                 apogee 10.42 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end (#1813), with the charges held; the motor's delay is 9 s; its charge fires 1.42 s before apogee; the delay may fire 1.8 s short or long by NFPA 1125's tolerance for certification firings (flown delays leave it, most often early, #1830): climbing at 32.5 m/s (107 ft/s) with an airspeed of 34.8 m/s (115 ft/s) to falling at 3.4 m/s (12 ft/s) with an airspeed of 11.2 m/s (37 ft/s)
vertical descent      4.9 m/s (16 ft/s) at landing under `Parachute`

motor: 1 × I175WS (from the bundled catalog, as of October 28, 2026) in `Motor mount tube`, lit at launch
recovery: `Parachute` at the ejection charge, 0.520 m² of drag area, opened at 10.97 s
launched at 0.00000° N, 0.00000° E, 1400 m (4593 ft) above sea level, from 2.4 m (7.9 ft) of rail above its aft end, 85° above the horizon, leaning toward 270° T, in a 4 m/s (9 mph) wind from 270° T, the same at every height
note: the file's 1 recovery device flies as OpenRocket flies it. Each opens fully at its event, with the file's drag coefficient or OpenRocket's own. Once one opens, the rocket descends as a point under the open devices' drag alone
note: the wind is flown at one speed at every height, but by day it blows harder aloft than at the field. Measured over open land, a handheld reading near 2 m (6.6 ft) flown so puts a dual-deploy descent's drift 34% to 51% short from noon to 5 p.m. From 9 to 10 a.m. it is 49% to 59% short. A 10 m (33 ft) reading, as airports report, puts it 22% to 37% short from noon to 5 p.m. These are the sites' medians from April to September, with 3 m/s (7 mph) or more at 10 m (33 ft). --weather flies a forecast's or a sounding's winds by height, as hpr weather writes them
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: apogee's ranges, issue #1814: the counts of logged flights such a range held treat the 60 flights as independent, but flights of one design or one owner share their errors, so how often such a range holds is known less closely than the count reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen to 65.2% to 94.4% if the flights count as 30 independent ones
warning: apogee's ranges, issue #1815: the motors' burn time is scattered by 9.2%, the low end of the 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the ranges may read a little narrow; the apogee moves little with burn time at a fixed impulse, so they would widen only a little
warning: apogee's ranges, issue #1878: the mass without motors is scattered by 10.75%, from the quartiles of 24 rockets' design-file and as-built masses. A re-check of 23 gives 10.4% the same way, but a standard deviation of 13.6%. Of the masses drawn, 90% lie within 17.7% of the file's, but only 18 of the 23 rockets did, and 4 of the other 5 were heavier. So on this count the ranges may read narrow, mostly at the low edge
warning: drag, issue #67: a cone-like nose's or shoulder's pressure drag reads high from Mach 0.7 (about twice a measured cone's at Mach 0.85, still +15% at 1.5). On MIL-HDBK-762's 3:1 tangent ogive HPR Sim gives 0.006 at Mach 0.7, where the handbook has 0. HPR Sim's nose drag is about 9 times the handbook's 0.007 at Mach 0.9, 3 times its value at Mach 1 and twice at 1.1 (#1828). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.87 at 1.8 s
warning: drag, issue #68: base drag reads high from Mach 0.6 to 1.2 (0.225 against a measured 0.156 at Mach 0.9). Against bases measured near zero angle of attack with no support behind them, the rule reads 0.024 to 0.101 high on the base area from Mach 0.6 to 0.9 (#1812). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. On Hart's measured free flight of a fin-stabilized body, HPR Sim's formulas worked by hand read the whole drag 19% to 38% high from Mach 0.8 to 1.2. It peaks at Mach 1.08, not 1.04 to 1.05 (#635). What that does to a real flight's apogee is not yet sized (#709). This flight reaches Mach 0.87 at 1.8 s
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Near Mach 1 and above, the drag a tunnel model's fins added measured about twice what the fins alone give, so the drag there reads low too. This flight reaches Mach 0.87 at 1.8 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high, by 0.024 at Mach 0.71 and 0.035 at 0.82 on a full-scale base, and by up to 0.101 on others up to Mach 0.9 (#68). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.87 at 1.8 s
warning: flight, issue #1813: a motor's ejection delay is timed from its thrust curve's last point. NFPA 1125 §7.8.4, and the certifiers with it, start it where the thrust falls below 5% of its peak. On this flight's motor that point comes 0.070 s before the curve's last. On the 924 catalog motors' curves the last point comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires that much late, and the optimum delay reads that much short. Where the charge fires near or before apogee, the deployment speed reads low, the side that flatters; well after it, high
warning: drag, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee and top speed then read low, the side that flatters a waiver. The flutter margin reads high. From below it the rail-exit speed reads high, the side that flatters. The apogee and top speed read high, the safe side for a waiver, if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: stability, issue #1290: on one of two wind-tunnel models, the center of pressure sat 0.11 to 0.92 calibers aft of the tunnel's at Mach 0.6 and 0.8, as the report's curve reads; fitted over −3° to 4°, about 0.08 at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 0.87 at 1.8 s
warning: stability, issue #1198: the center of pressure sat 0.67 to 1.35 calibers aft of a wind tunnel's on two models at Mach 0.9, so past Mach 0.8 the flight margin may read high. Three comparisons that would size this are not yet made in full, and a fourth gap is read by eye only. NASA's four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel from Mach 0.6 past Mach 1. HPR Sim is not yet scored against either. The Basic Finner is not scored from Mach 0.78 to 1. At Mach 1.08, just past it, HPR Sim's center of pressure sits forward of the measured one, the safe side (#619). On one fin planform, read by eye, the fins' lift rises faster from Mach 0.8 to 1 than in NACA TN 3671 and DATCOM (#1346). This flight reaches Mach 0.87 at 1.8 s
warning: flight, issue #1538: the rocket meets the air at 6.1° at 0.17 s, within 1 s of leaving the rail, as a crosswind turns it. HPR Sim's normal force at such angles is in question. On RocketPy's thirteen example designs, HPR Sim's is 1.23 to 2.71 times RocketPy's at 9.7° to 25.6°. A body alone measured at Mach 0.12 needs a quarter to a half of HPR Sim's body lift from 5° to 17°. Nothing measured on a whole hobby rocket says which is nearer, so how fast it weathercocks, its path and its drift may read high or low
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift at apogee reads too near nominal: by 14 m to 76 m for a typical build and 56 m to 262 m at the limit, on two invented rockets off a vertical rail in calm air. That flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high for a typical build and 1.2% to 1.8% at the limit, the safe side for a waiver
warning: flight, issue #2135: the rocket leaves a tilted rail with no play in its guides and no motion of the launcher. In missile tests those set the turn off the rail, 0 to 3.5 times the turn from gravity's pivot alone. On rigid hobby clamps a sketch gives up to 0.4° and 1.0°/s more down range. So the turn off the rail reads low, and the landing point may lie farther from the pad than flown. A landing area drawn from it is too small, the side that flatters. A soft mount's share is unbounded
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05, but for three points near Mach 0.7 to 0.8, which DRDC puts down to possible fin damage. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. DRDC's 2000 range fits of the Basic Finner go the other way: HPR Sim reads 40% and 46% above them near Mach 0.64 and 0.77. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.87 at 1.8 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.87 at 1.8 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

event                   time                 height                    speed
liftoff               0.02 s      0.4 m      (1 ft)     0.0 m/s     (0 ft/s)
rail exit             0.17 s      2.8 m      (9 ft)    36.8 m/s   (120 ft/s)
burnout               1.97 s    389.9 m   (1279 ft)   271.2 m/s   (890 ft/s)
charge               10.97 s   1172.0 m   (3845 ft)    15.4 m/s    (51 ft/s)
deployment           10.97 s   1172.0 m   (3845 ft)    15.4 m/s    (51 ft/s), airspeed 17.7 m/s (58 ft/s)
apogee               11.51 s   1174.3 m   (3853 ft)     1.0 m/s     (3 ft/s)
ground hit          246.17 s      0.0 m      (0 ft)     6.4 m/s    (21 ft/s)
(heights are the center of gravity's above the site; speeds are over the ground, and a deployment's
airspeed through the air)

top speed             291.0 m/s (955 ft/s) at 1.75 s
top Mach number       0.874
landing               755.8 m (2480 ft) from the pad at 246.17 s, at 6.4 m/s (21 ft/s)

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

`--inclination` is the rail's angle above the horizon, so 85 is 5° off vertical. OpenRocket gives
the same rail as 5°, from the vertical. `--heading 270` leans it toward the west, into the wind.
The wind is the same at every height. [The launch](cli.md#the-launch) lists every option and its default.

## Fetch a motor the simulator doesn't have

**A motor outside the simulator's catalog is fetched from
[ThrustCurve.org](glossary.md#thrustcurveorg) the first time you fly it. Then it's kept in the
simulator's cache, so it flies offline after.** A `.ork` names its motor but rarely carries its
[thrust curve](glossary.md#thrust-curve). The catalog holds ThrustCurve.org's solid motors, but not
one newer than it, or one ThrustCurve.org lists without a curve file. With no network, and no copy
in the cache, `hpr sim` refuses and prints the command that fetches it. This test rocket names an
invented motor, which no catalog holds:

<!-- cli: example `hpr sim validation/fixtures/ork/guides/no-curve.ork --offline`, exits 1; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/guides/no-curve.ork --offline
error: configuration [Z9-INVENTED] can't be flown as the file has it. No thrust curve for Z9-INVENTED: no embedded curve, and no motor of that manufacturer and designation in the bundled catalog. Invented Z9-INVENTED is not in HPR Sim's cache of ThrustCurve.org, and the run is offline
help: with a network connection, `hpr motors fetch --manufacturer Invented Z9-INVENTED` fetches it into the cache
help: give a motor with --motor
$ echo $?
1
```

<!-- cli: end -->

Run that command once with a network connection, or fly the file once online:

```text
hpr motors fetch --manufacturer Invented Z9-INVENTED
```

The curve is ThrustCurve's, found by the file's manufacturer and designation. For the motors of
OpenRocket's own example designs, HPR Sim knows which file holds the curve OpenRocket flies, and
takes it. For any other motor, the file may not be the one OpenRocket flies.

A note under the flight names the curve file, who measured it, and which of the two it is. [Motors
from ThrustCurve.org](cli.md#motors-from-thrustcurveorg) says how the simulator picks one. If you
have the motor's `.eng` or `.rse` file, fly it with `--motor`:
`hpr sim my-rocket.ork --motor my-motor.eng`.

## Plot it, or save the numbers

**`--plot` draws the flight as a picture; `--export` saves every number.**

```text
hpr sim validation/fixtures/ork/guides/level-1.ork --plot level-1.svg --export level-1.csv
```

The plot is one fixed figure: altitude, speed and acceleration against time, each event marked.
An SVG opens in any web browser; [Plotting the flight](cli.md#plotting-the-flight) shows one.

Beside it, `level-1.plot.csv` holds the numbers the figure draws. The
export holds every quantity the simulator tracks, every 0.01 s. The file's extension picks the
format (`.csv`, `.json`, `.parquet`, `.geojson` or `.kml`).
[Exporting a flight](exporting-a-flight.md) says what each column means. `--json` prints the
summary itself as data, for a script to read.

## When the simulator refuses

**`hpr sim` refuses, with the reason, rather than fly something other than your design.** The
common reasons, and what to do:

| it says | what to do |
|---|---|
| no thrust curve for the motor, and the run is offline | fetch it once online, as [above](#fetch-a-motor-the-simulator-doesnt-have), or give a motor file with `--motor` |
| the design's checks found errors | each error names the parts, such as a motor wider than its mount. Fix the design; or, to fly it anyway, add `--accept-design-errors`, and the flight's notes list the errors |
| a part the simulator couldn't read exactly as written | The simulator flies only what it reads exactly. The message names the part; the [`.ork` page](format/ork.md) lists what it reads |
| a stage that separates, a second motor lit in flight | powered separations fly without `--motor`, one or several in turn, as on a three-stage rocket ([Separation](cli.md#separation)); with `--motor`, drop the option to fly the file's own motors. A payload dropped with nothing left to burn flies when its own parachute opens at the split; one that would coast with no drag first is refused: set one of the payload's devices to open at "Lower stage separation" with no delay ([a payload's split](decisions-and-roadmap.md#m4-5g3)) |
| it can't tell which configuration to fly | the file has several and no default: name one with `--config` |
| a parallel stage hangs on the core's tube, "whose stage carries an added mass with no station" | the core has a mass override with the *override for all subcomponents* box unticked, and boosters beside it. Say where that mass is: add a center of gravity override on the core with the box unticked too, or untick the one it has ([why](#boosters-added-mass)) |

Warnings aren't refusals. A `warning:` line flags something the design's checks found unusual
but buildable, such as a motor longer than its mount tube. The flight goes on. Warnings,
notes and `help:` lines go to standard error, so `hpr sim rocket.ork > flight.txt` saves the
flight alone and leaves them on the terminal.

**A stage that weighs more than its parts.** If your stage has a mass override with OpenRocket's
*override for all subcomponents* box unticked, OpenRocket adds that mass to what the parts weigh,
and so does the simulator. It used to refuse such a stage. Boosters strapped beside the core
(a [parallel stage](glossary.md#parallel-stage)) are read the same way. Their stage's added
mass is one mass for the set, and it drops with them.

Where a stage's override has that box
ticked, the simulator leaves the stage's parts where they are, as OpenRocket does, and its mass,
center and inertia match OpenRocket's on the [probe designs](glossary.md#probe-design) of one
stage with no motor aboard. With the override on the lower of two stages, or with a motor aboard
and a center override beside an added mass, OpenRocket takes the parts about the whole rocket's
center rather than the stage's, and the simulator doesn't. On the probes that show it, the
rocket's inertia across the axis is from 1.6% under to 4.95% over OpenRocket's (the 1.6% worked
by hand from OpenRocket's own output), and another rocket's can differ more
([what a stage's added mass leaves out](physics/design.md#a-stages-added-mass-leaves-out)).
Neither tool's inertia is measured on a flying rocket, so where a ticked override states the
stage's mass or center, `hpr sim` prints a `warning: flight, issue #1424:` line saying the apogee and
the drift may read low or high
([#1424](https://github.com/nrdptel/fusionspace-eridanus/issues/1424)).

Where the ticked override is on boosters strapped beside the core, the boosters' own mass,
center and inertia match OpenRocket's on the probes. The whole rocket's inertia across the
axis doesn't. The override adds less to it than it does in OpenRocket, by 0.070% to 4.673% of
OpenRocket's inertia for that rocket.
[M2.3d14, the rocket's inertia beside a parallel stage's covering override](decisions-and-roadmap.md#m2-3d14),
is to close that where an unticked override is beside the ticked one. Where every override
is ticked, no work is planned yet
([#1432](https://github.com/nrdptel/fusionspace-eridanus/issues/1432)). Either way, a ticked
mass or center override on the boosters' stage prints a `warning: flight, issue #1432:` line.

<a id="boosters-added-mass"></a>**A core with boosters and an unticked mass override.** It is
refused unless a center override with the box unticked is beside the mass. The message says a
parallel stage hangs on a tube "whose stage carries an added mass with no station".
With no center override, OpenRocket puts that mass at the center of the core and its
boosters together, so it moves when the boosters drop. The simulator's stage keeps one center. Add a center of gravity override on the core with the box unticked,
and the mass has a fixed place. It is a [station](glossary.md#station) measured from the
core's forward end. The design then flies with a ring of two or more boosters. Three were
measured against OpenRocket. One booster alone, off the axis, is still refused. Flying the
mass with no center override that has the box unticked, or beside a single booster off the
axis, is open work:
[M2.3d11, the stage a parallel stage hangs on](decisions-and-roadmap.md#m2-3d11).
An unticked mass override of zero adds nothing, so neither refusal applies to it.

Matching OpenRocket isn't matching your rocket. Where a ticked override sets the stage's mass,
both put the mass the parts miss at the stage's center, where it adds no inertia. If that mass
is really spread along the stage, as its parts are, the true inertia is higher by about the
ratio of the override's mass to the parts' (5 times for a 2 kg override on 0.40 kg of parts),
and more if it sits farther out
([A stage's rule](physics/design.md#overrides)).

A few more cases are still refused. One is a ticked override on a stage that carries boosters.
Another is an unticked mass override on a stage whose parts weigh nothing, with no unticked
center override beside it. The third is a
flight that moves a mass, releases one, or parts through a stage with an added mass.
[A stage's mass and center of gravity overrides](format/ork.md#a-stages-mass-and-center-of-gravity-overrides)
lists each.

### When your margin differs from OpenRocket's

<a id="a-weighed-tube"></a>**One cause is a tube you weighed.** Suppose a body tube has a mass
override with *override for all subcomponents* ticked, and no center of gravity override. The simulator
keeps the center the parts in the tube lay out. OpenRocket puts the whole mass at the tube's own
middle, wherever the parts sit. So the two can agree on the weight and differ on the center of gravity
and the stability margin, by 2.5 [calibers](glossary.md#caliber) on one invented rocket. The simulator's
margin is the smaller of the two where the parts sit aft, and the larger where they sit forward.

If the tube weighed more than its drawn parts, neither program knows where the extra is. HPR Sim
spreads it as the parts sit. Extra weight that is really further aft makes the margin read high.
Take an invented rocket whose tube weighs 20% over its drawn parts. If that extra sits 50 mm (2.0 in)
from the tube's aft end, the margin reads 1.2 calibers high. `hpr sim` prints no warning of this.

Balancing settles it, with the motor out either way: both programs add the motor's own mass.

- **The tube you weighed, with everything in it.** Enter its center of gravity beside its mass. It
  is measured from the tube's own front end, not from the nose's tip.
- **The whole rocket, if it has one stage.** Enter its mass and its center of gravity on the stage. That
  one is measured from the nose's tip
  ([fly the rocket you built](stability-for-certification.md#fly-the-rocket-you-built)).

**Tick *override for all subcomponents* for both the mass and the center.** On a stage, an unticked mass is
added to what the parts weigh, so the margin can read high, and nothing warns of it. On a tube, a center left unticked beside a ticked mass is refused. With both ticked, both
programs use your figures ([a worked example](physics/mass.md#a-weighed-tube)).

## What it leaves out

- The launch conditions in your file. Give them as options,
  [above](#choose-the-configuration-and-the-launch).
- Real weather, unless you pass [`--weather`](cli.md#the-profile-file). By default it flies one
  wind at every height in the [standard atmosphere](glossary.md#standard-atmosphere), or in the
  standard shifted to the pad's air with `--temperature` or `--pressure`
  ([a hot or cold day](cli.md#a-hot-or-cold-day)). `--weather FILE` flies the profile
  `hpr weather` writes.
- The fins' flutter. `hpr sim` gives no flutter margin, and says so where one of its
  warnings speaks of it. This rocket's top speed is past the flutter speed worked out for its fins
  ([When fins flutter](when-fins-flutter.md)).
- A fall with no parachute open. The landing is then marked "not a prediction"
  ([the landing](cli.md#the-landing)).
- A verdict. The simulator prints estimates. Whether a rocket is fit to fly is for you, the
  motor's printed data and your range safety officer to decide.
