# Pick a motor

Shortlist the motors that fit your rocket, fly it on each one, and choose an ejection delay, all
with `hpr` on the command line.

**This guide shortlists the motors that fit a rocket, flies it on each, and picks an ejection
delay, all with `hpr` on the command line.** It's for a flier choosing a motor for a design they
already have.

> **How far to trust it.** HPR Sim's flights here are estimates from a model. A motor's data, as
> `hpr motors show` says, is copied from its curve file, not measured. Against 60 logged flights of
> fliers' own designs, HPR Sim's apogee averaged 8.0% above the logged one. It was within 10% on
> 31 and read low on 15, by at most 20%.
>
> `hpr sim` gives these figures under each flight below. [Accuracy](accuracy.md) says how close it
> comes elsewhere. The outputs on this page are made by running each command, and CI checks that
> they still match what the `main` branch's `hpr` prints. The motor's printed data and your range
> safety officer have the last word.

The steps:

1. [List the motors that fit](#list-the-motors-that-fit).
2. [Fly the rocket on each](#fly-the-rocket-on-each).
3. [Compare them](#compare-them).
4. [Choose the delay](#choose-the-delay).
5. [Put the choice in your design](#put-the-choice-in-your-design).

The examples use the guides' own rocket,
[`level-1.ork`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/guides/level-1.ork),
with a 38 mm motor mount. [Fly your .ork](fly-your-ork.md) introduces it.

Release 0.1.0 bundles 32 motors, so of the six Loki motors listed below it has one, the H125-CT.
Its `hpr sim` doesn't print the warnings that the flight margin may read high from Mach 0.6 and
past Mach 0.8, which the flights below show. Install 0.2.3 to follow this page
([which version these pages describe](getting-started.md#which-version-these-pages-describe)).

## List the motors that fit

**Start from the mount's diameter: a motor's case must match it.** In OpenRocket, the motor mount
tube's inner diameter is the size. A 38 mm mount takes 38 mm motors. `hpr motors list` filters
the 1,004 motors built into the simulator by diameter, impulse class or maker. Here, Loki's 38 mm
H motors:

<!-- cli: example `hpr motors list --diameter 38 --class H --manufacturer Loki`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr motors list --diameter 38 --class H --manufacturer Loki
6 motors from ThrustCurve.org's solid motor catalog: every solid motor's record and every data file but a restricted one, captured October 28, 2026; size and delays from each motor's default file's header, the rest from its curve, or from ThrustCurve.org's record where no file of it is bundled.

designation  maker  class   diameter        length  impulse  average  burn  delays
                             mm (in)       mm (in)      N·s        N     s  s
H100-SF      Loki   H      38 (1.50)    178  (7.0)    200.9    104.4  1.92  5-8-10-13-17
H90-LR       Loki   H      38 (1.50)    178  (7.0)    237.1     93.4  2.54  5-8-10-14
H144-LW      Loki   H      38 (1.50)    178  (7.0)    239.2    153.3  1.56  5-8-10-13-17
H125-CT      Loki   H      38 (1.50)  177.8  (7.0)    241.7    125.0  1.93  8-18
H160-LB      Loki   H      38 (1.50)    178  (7.0)    255.4    177.8  1.44  7-9-12-15
H500-LW      Loki   H      38 (1.50)    292 (11.5)    319.8    517.5  0.62  5-7-9-12-15
```

<!-- cli: end -->

The figures are worked out from each motor's default ThrustCurve.org curve file, the curve
the simulator flies ([The bundled motors](physics/motor.md#the-bundled-motors)). The `delays` column
lists the ejection delays as the file's header writes them, in seconds from the burn's end. A `-` separates
the settings: `5-9-13` is 5, 9 and 13 s, and `8-18` is 8 and 18 s. The header can list fewer delays
than the maker sells, so check the motor's instructions. `P` (or `1000`) is a plugged motor with no
ejection charge.

A Level 1 certification flight uses an H or I motor (NAR and Tripoli's Level 1 rules;
[Check stability for a certification flight](stability-for-certification.md#what-the-rules-ask)
quotes them).

**Every solid motor ThrustCurve.org listed on October 28, 2026 is built in,** such as
`--motor H128W`, and the 924 with a curve file fly; the 80 with none are listed but can't. Most
of the 924 (685) fly with a warning: their curve file's total impulse, average thrust or burn time
is more than 1% off ThrustCurve.org's own figures for the motor
([the whole catalog](physics/motor.md#the-whole-catalog)). Check such a motor against its maker's
data. A name several makers use, such as `G80`, is refused with a name for each motor
([A name several makers share](cli.md#a-name-several-makers-share)). A newer motor's curve is fetched once online and kept
([Fetch a motor the simulator doesn't have](fly-your-ork.md#fetch-a-motor-the-simulator-doesnt-have)).
`hpr motors search` lists what vendors have in stock and at what price
([Motors you can buy](cli.md#motors-you-can-buy)). `hpr motors show` gives one motor's figures as
the simulator reads its curve:

<!-- cli: example `hpr motors show I175WS`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr motors show I175WS
I175WS (AeroTech), from the bundled catalog
  impulse class    I (320.01–640 N·s)
  total impulse    333.2 N·s
  average thrust   177.5 N measured; 175 N nominal, as the designation names it
  peak thrust      252.6 N
  burn time        1.88 s, from 0.023 s to 1.900 s (NFPA 1125, 5% of peak)
  propellant       WS, the maker's code for Super White Lightning, as ThrustCurve.org names it
  propellant mass  168.0 g (5.9 oz) of 348.0 g (12.3 oz) loaded
  casing           38 mm (1.50 in) across, 214 mm (8.4 in) long
  delays           5 s, 9 s, 13 s
  curve file       https://www.thrustcurve.org/simfiles/5f4294d20002e900000008bf/ (flown)
                   RASP (.eng), from a certification test, public domain
                   passes the 1% check: total impulse +0.05%, average thrust +0.57%, burn time -0.66%
  curve file       https://www.thrustcurve.org/simfiles/5f9245ad1bca580004171795/
                   RockSim (.rse), from a user, public domain
                   passes the 1% check: total impulse +0.05%, average thrust +0.57%, burn time -0.66%

How far to trust it. Copied from ThrustCurve.org's curve file, downloaded October 28, 2026, not
measured by HPR Sim: the size, masses and delays from the file's header, the impulse, thrusts and
burn time from its curve, which can differ from the maker's rated figures. Each file is checked
against ThrustCurve.org's figures and OpenRocket's reading of its impulse and peak thrust, not
against the maker's data: checks of the file, not of the motor. The motor's printed data and its
maker's instructions come first, and the range safety officer decides.
More: https://hpr.fusionspace.co/pick-a-motor.html
```

<!-- cli: end -->

## Fly the rocket on each

**`--motor` flies the design with another motor in its mount, and `--delay` sets that motor's
ejection delay.** Without `--delay`, the motor fires no charge. A parachute set to open on the
charge, as the guide rocket's is, then never opens. Give one of the motor's delays, in seconds, or
`P` for a plugged motor when your electronics fire the charges. The delay isn't part of the name:
`--motor H125-CT-10` is refused ([a name with its delay](cli.md#a-name-with-its-delay)). This flies the guide rocket on a
Loki H125, with a 10 s delay:

<!-- cli: example `hpr sim validation/fixtures/ork/guides/level-1.ork --motor H125-CT --delay 10`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/guides/level-1.ork --motor H125-CT --delay 10
Level 1 guide rocket (level-1.ork)
configuration 1 of 2: [H170M-10] with --motor H125-CT --delay 10
help: --config flies the others, by number or name: 2 [I175WS-9]
a simulated flight, not a measurement

static margin         1.53 calibers on the pad, 1.58 calibers off the rail; least in flight 1.58 calibers, at 0.17 s, before apogee
CG and CP             0.818 m (32.2 in) and 0.923 m (36.3 in) aft of the nose tip, off the rail; the CG from the parts as the file draws them
apogee                890.9 m (2923 ft) above the site at 11.26 s
apogee, 50% range     828.3 to 952.5 m (2717 to 3125 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     768.6 to 1080.7 m (2521 to 3546 ft); such a range held the logged apogee on 50 of 60 flights
rail exit speed       25.9 m/s (85 ft/s)
delay                 apogee 9.26 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end (#1813), with the charges held; the motor's delay is 10 s; its charge fires 0.74 s after apogee; the delay may fire 2.0 s short or long by NFPA 1125's tolerance for certification firings (flown delays leave it, most often early, #1830): climbing at 12.5 m/s (41 ft/s) with an airspeed of 12.5 m/s (41 ft/s) to 2.74 s after apogee (no speed for a fall with nothing open, which HPR Sim doesn't predict)
vertical descent      4.7 m/s (16 ft/s) at landing under `Parachute`

motor: 1 × H125-CT (from the bundled catalog, as of October 28, 2026) in `Motor mount tube`, lit at launch
recovery: `Parachute` at the ejection charge, 0.520 m² of drag area, opened at 11.95 s
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of vertical rail above its aft end, in calm air
note: the file's 1 recovery device flies as OpenRocket flies it. Each opens fully at its event, with the file's drag coefficient or OpenRocket's own. Once one opens, the rocket descends as a point under the open devices' drag alone
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: apogee's ranges, issue #1814: the counts of logged flights such a range held treat the 60 flights as independent, but flights of one design or one owner share their errors, so how often such a range holds is known less closely than the count reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen to 65.2% to 94.4% if the flights count as 30 independent ones
warning: apogee's ranges, issue #1815: the motors' burn time is scattered by 9.2%, the low end of the 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the ranges may read a little narrow; the apogee moves little with burn time at a fixed impulse, so they would widen only a little
warning: apogee's ranges, issue #1878: the mass without motors is scattered by 10.75%, from the quartiles of 24 rockets' design-file and as-built masses. A re-check of 23 gives 10.4% the same way, but a standard deviation of 13.6%. Of the masses drawn, 90% lie within 17.7% of the file's, but only 18 of the 23 rockets did, and 4 of the other 5 were heavier. So on this count the ranges may read narrow, mostly at the low edge
warning: drag, issue #68: base drag reads high from Mach 0.6 to 0.95 against bases measured with no rear sting, by up to 0.053 on the base area (#1812). Against MIL-HDBK-762 it reads high from Mach 0.9 to 1.2 (0.172 against 0.156 at Mach 0.9). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.63 at 1.5 s
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. This flight reaches Mach 0.63 at 1.5 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #667: no hobby rocket's base drag has been measured with its motor burning. HPR Sim keeps the drag the base has coasting. Against tests with a jet near the outside air's pressure, leaving its nozzle at up to Mach 3.5, that reads up to 0.07 off, either way, on the base area from Mach 0.6 to 0.9. From Mach 0.98 to 1.2 it reads from 0.13 low to 0.12 high, and from Mach 1.6 to 2.4, where every jet was cold, from 0.12 low to 0.09 high. It isn't checked slower than Mach 0.6. Where it reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. A jet at a higher pressure or from a faster nozzle can leave less base drag, and two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). Where it reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.63 at 1.5 s
warning: flight, issue #1813: a motor's ejection delay is timed from its thrust curve's last point. NFPA 1125 §7.8.4, and the certifiers with it, start it where the thrust falls below 5% of its peak. On this flight's motor that point comes 0.048 s before the curve's last. On the 924 catalog motors' curves the last point comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires that much late, and the optimum delay reads that much short. Where the charge fires near or before apogee, the deployment speed reads low, the side that flatters; well after it, high
warning: drag, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee and top speed then read low, the side that flatters a waiver. The flutter margin reads high. From below it the rail-exit speed reads high, the side that flatters. The apogee and top speed read high, the safe side for a waiver, if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: stability, issue #1290: on two wind-tunnel models at Mach 0.6 and 0.8, the center of pressure sat 0.19 to 1.01 calibers aft of the tunnel's at three of four points, as the report's curves read. Fitted over −3° to 4°, one of them sat about 0.25 aft at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 0.63 at 1.5 s
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift at apogee reads too near nominal: by 14 m to 76 m for a typical build and 56 m to 262 m at the limit, on two invented rockets off a vertical rail in calm air. That flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high for a typical build and 1.2% to 1.8% at the limit, the safe side for a waiver
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05, but for three points near Mach 0.7 to 0.8, which DRDC puts down to possible fin damage. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. DRDC's 2000 range fits of the Basic Finner go the other way: HPR Sim reads 40% and 46% above them near Mach 0.64 and 0.77. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.63 at 1.5 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.185%, while their top speeds agreed within 0.036%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.63 at 1.5 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

event                   time                 height                    speed
liftoff               0.02 s      0.4 m      (1 ft)     0.0 m/s     (0 ft/s)
rail exit             0.17 s      1.9 m      (6 ft)    25.9 m/s    (85 ft/s)
burnout               2.00 s    300.0 m    (984 ft)   196.4 m/s   (644 ft/s)
apogee               11.26 s    890.9 m   (2923 ft)     0.1 m/s     (0 ft/s)
charge               12.00 s    888.2 m   (2914 ft)     7.3 m/s    (24 ft/s)
deployment           12.00 s    888.2 m   (2914 ft)     7.3 m/s    (24 ft/s), airspeed 7.3 m/s (24 ft/s)
ground hit          197.61 s      0.0 m      (0 ft)     4.7 m/s    (16 ft/s)
(heights are the center of gravity's above the site; speeds are over the ground, and a deployment's
airspeed through the air)

top speed             213.4 m/s (701 ft/s) at 1.55 s
top Mach number       0.629
landing               0.6 m (2 ft) from the pad at 197.61 s, at 4.7 m/s (16 ft/s)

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

And on a harder-hitting I motor, a Loki I377, with the same delay:

<!-- cli: example `hpr sim validation/fixtures/ork/guides/level-1.ork --motor I377-CT --delay 10`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/guides/level-1.ork --motor I377-CT --delay 10
Level 1 guide rocket (level-1.ork)
configuration 1 of 2: [H170M-10] with --motor I377-CT --delay 10
help: --config flies the others, by number or name: 2 [I175WS-9]
a simulated flight, not a measurement

static margin         1.11 calibers on the pad, 1.17 calibers off the rail; least in flight 1.17 calibers, at 0.08 s, before apogee
CG and CP             0.845 m (33.3 in) and 0.923 m (36.3 in) aft of the nose tip, off the rail; the CG from the parts as the file draws them
apogee                1310.0 m (4298 ft) above the site at 12.00 s
apogee, 50% range     1218.0 to 1414.3 m (3996 to 4640 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     1118.7 to 1608.8 m (3670 to 5279 ft); such a range held the logged apogee on 50 of 60 flights
rail exit speed       42.3 m/s (138 ft/s)
delay                 apogee 10.94 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end (#1813), with the charges held; the motor's delay is 10 s; its charge fires 0.94 s before apogee; the delay may fire 2.0 s short or long by NFPA 1125's tolerance for certification firings (flown delays leave it, most often early, #1830): climbing at 30.0 m/s (99 ft/s) with an airspeed of 30.0 m/s (99 ft/s) to 1.06 s after apogee (no speed for a fall with nothing open, which HPR Sim doesn't predict)
vertical descent      5.0 m/s (17 ft/s) at landing under `Parachute`

motor: 1 × I377-CT (from the bundled catalog, as of October 28, 2026) in `Motor mount tube`, lit at launch
recovery: `Parachute` at the ejection charge, 0.520 m² of drag area, opened at 11.39 s
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of vertical rail above its aft end, in calm air
note: the file's 1 recovery device flies as OpenRocket flies it. Each opens fully at its event, with the file's drag coefficient or OpenRocket's own. Once one opens, the rocket descends as a point under the open devices' drag alone
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: design checks, the motor in `Motor mount tube` reaches 22.0 mm past the mount's forward end (configuration [H170M-10] with --motor I377-CT --delay 10). The mass, CG and margin are for the motor as drawn: where a ring or bulkhead closes the mount there, the real case sits that much further aft. At ignition the static margin is 1.11 calibers as drawn, and 0.93 with the case 22.0 mm further aft
warning: apogee's ranges, issue #1814: the counts of logged flights such a range held treat the 60 flights as independent, but flights of one design or one owner share their errors, so how often such a range holds is known less closely than the count reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen to 65.2% to 94.4% if the flights count as 30 independent ones
warning: apogee's ranges, issue #1815: the motors' burn time is scattered by 9.2%, the low end of the 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the ranges may read a little narrow; the apogee moves little with burn time at a fixed impulse, so they would widen only a little
warning: apogee's ranges, issue #1878: the mass without motors is scattered by 10.75%, from the quartiles of 24 rockets' design-file and as-built masses. A re-check of 23 gives 10.4% the same way, but a standard deviation of 13.6%. Of the masses drawn, 90% lie within 17.7% of the file's, but only 18 of the 23 rockets did, and 4 of the other 5 were heavier. So on this count the ranges may read narrow, mostly at the low edge
warning: drag, issue #67: a cone-like nose's or shoulder's pressure drag reads high from Mach 0.7 to 1.2 (about twice a measured cone's at Mach 0.85, 22% high at 1.1). On MIL-HDBK-762's 3:1 tangent ogive it gives 0.006 at Mach 0.7, where the handbook has 0. At Mach 0.9 it is about 9 times the handbook's 0.007 (#1828). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 1.08 at 1.1 s
warning: drag, issue #68: base drag reads high from Mach 0.6 to 0.95 against bases measured with no rear sting, by up to 0.053 on the base area (#1812). Against MIL-HDBK-762 it reads high from Mach 0.9 to 1.2 (0.172 against 0.156 at Mach 0.9). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. From Mach 1 to 1.25 the bases with no sting put it from 0.02 low to 0.05 high. Where it is low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. On Hart's measured free flight of a fin-stabilized body, HPR Sim's formulas worked by hand read the whole drag 7% to 23% high from Mach 0.8 to 1.2 (#635). What that does to a real flight's apogee is not yet sized (#709). This flight reaches Mach 1.08 at 1.1 s
warning: drag, issue #70: HPR Sim has no sharp-edged (double-wedge) or beveled fin section. If these fins are sharp or beveled, and drawn square or rounded, their drag reads high faster than sound: a beveled edge's leading-edge drag is 0.37 to 0.50 of the square rule from Mach 1.5 to 1.75 (#1826). Drawn as an airfoil, a fin's drag may read either way. Two tunnel models' thin double wedges read from 6% low to 48% high from Mach 1.2 to 3. One airfoil section reads 11% high at Mach 1.65 and 2% low at Mach 2.4, or 4% and 21% low given its own, sharper edge. Where a fin's drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. Where it reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. This flight reaches Mach 1.08 at 1.1 s
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Near Mach 1 and above, the drag a tunnel model's fins added measured about twice what the fins alone give, so the drag there reads low too. This flight reaches Mach 1.08 at 1.1 s
warning: drag, issue #1514: faster than sound, a square fin's trailing edge takes a rocket base's drag, 0.25/M. That reads 21% to 61% below two-dimensional bases measured from about Mach 1.3 to 3.1, and about 42% below the X-15's blunt fin at Mach 2.4 (#622 will size what that does to a whole rocket's drag). Near Mach 1.1, where two sources disagree, it reads about 46% to 68% below them. So the drag reads low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. This flight reaches Mach 1.08 at 1.1 s
warning: drag, issue #1513: faster than sound, HPR Sim's zero-lift drag of the Basic Finner, a measured finned body, read 7.0% high at Mach 1.08 against its free flights. Its wedge fins, which HPR Sim can't draw, took published figures, whose spread puts that from 12.6% low to 14.0% high. The cause is not found. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. From Mach 1.29 to 3.15 it read 7.5% to 22.8% low, so there the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. On RocketPy's Calisto on its 2018 fins, HPR Sim's drag read 10.1% below RASAero II's at Mach 1.05 and 5.1% to 14.9% below from Mach 1.2 to 2, a code's curve that no measurement checks (#678). This flight reaches Mach 1.08 at 1.1 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #667: no hobby rocket's base drag has been measured with its motor burning. HPR Sim keeps the drag the base has coasting. Against tests with a jet near the outside air's pressure, leaving its nozzle at up to Mach 3.5, that reads up to 0.07 off, either way, on the base area from Mach 0.6 to 0.9. From Mach 0.98 to 1.2 it reads from 0.13 low to 0.12 high, and from Mach 1.6 to 2.4, where every jet was cold, from 0.12 low to 0.09 high. It isn't checked slower than Mach 0.6. Where it reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. A jet at a higher pressure or from a faster nozzle can leave less base drag, and two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). Where it reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 1.08 at 1.1 s
warning: flight, issue #1813: a motor's ejection delay is timed from its thrust curve's last point. NFPA 1125 §7.8.4, and the certifiers with it, start it where the thrust falls below 5% of its peak. On this flight's motor that point comes 0.037 s before the curve's last. On the 924 catalog motors' curves the last point comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires that much late, and the optimum delay reads that much short. Where the charge fires near or before apogee, the deployment speed reads low, the side that flatters; well after it, high
warning: drag, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee and top speed then read low, the side that flatters a waiver. The flutter margin reads high. From below it the rail-exit speed reads high, the side that flatters. The apogee and top speed read high, the safe side for a waiver, if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: stability, issue #1290: on two wind-tunnel models at Mach 0.6 and 0.8, the center of pressure sat 0.19 to 1.01 calibers aft of the tunnel's at three of four points, as the report's curves read. Fitted over −3° to 4°, one of them sat about 0.25 aft at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 1.08 at 1.1 s
warning: stability, issue #1198: the center of pressure sat 0.76 to 1.41 calibers aft of a wind tunnel's on two models at Mach 0.9, so past Mach 0.8 the flight margin may read high. Three comparisons that would size this are not yet made in full, and a fourth gap is read by eye only. NASA's four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel from Mach 0.6 past Mach 1. HPR Sim's small-angle force is not yet scored against either. The Basic Finner is not scored from Mach 0.78 to 1. At Mach 1.08, just past it, HPR Sim's center of pressure sits forward of the measured one, the safe side (#619). On one fin planform, read by eye, the fins' lift rises faster from Mach 0.8 to 1 than in NACA TN 3671 and DATCOM (#1346). This flight reaches Mach 1.08 at 1.1 s
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift at apogee reads too near nominal: by 14 m to 76 m for a typical build and 56 m to 262 m at the limit, on two invented rockets off a vertical rail in calm air. That flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high for a typical build and 1.2% to 1.8% at the limit, the safe side for a waiver
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05, but for three points near Mach 0.7 to 0.8, which DRDC puts down to possible fin damage. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. DRDC's 2000 range fits of the Basic Finner go the other way: HPR Sim reads 40% and 46% above them near Mach 0.64 and 0.77. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. Near Mach 1 the sets disagree. On the Basic Finner from Mach 1.06 to 1.14, HPR Sim's reads 14% to 44% above DREV's fits. It reads up to 86% above BRL's 1955 rounds, leaving out one whose magnet had lost its field. Those are the side that flatters. It reads 22% to 41% below DRDC's fits, cause not found (#2136). This flight reaches Mach 1.08 at 1.1 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.185%, while their top speeds agreed within 0.036%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 1.08 at 1.1 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

event                   time                 height                    speed
liftoff               0.00 s      0.3 m      (1 ft)     0.0 m/s     (0 ft/s)
rail exit             0.08 s      1.8 m      (6 ft)    42.3 m/s   (138 ft/s)
burnout               1.43 s    380.0 m   (1247 ft)   328.3 m/s  (1077 ft/s)
charge               11.43 s   1308.0 m   (4291 ft)     9.2 m/s    (31 ft/s)
deployment           11.43 s   1308.0 m   (4291 ft)     9.2 m/s    (31 ft/s), airspeed 9.2 m/s (31 ft/s)
apogee               12.00 s   1310.0 m   (4298 ft)     0.0 m/s     (0 ft/s)
ground hit          267.88 s      0.0 m      (0 ft)     5.0 m/s    (17 ft/s)
(heights are the center of gravity's above the site; speeds are over the ground, and a deployment's
airspeed through the air)

top speed             366.6 m/s (1203 ft/s) at 1.07 s
top Mach number       1.081
landing               0.8 m (3 ft) from the pad at 267.88 s, at 5.0 m/s (17 ft/s)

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

The `warning` says the I377's case reaches 22.0 mm (0.87 in) past the mount tube's forward end.
The 292 mm (11.5 in) case sits 10 mm (0.39 in) out of the back of the rocket's 260 mm (10 in)
mount tube. The simulator flies it as drawn. If a ring or bulkhead closes the mount's forward
end, the real case stops there and sits 22.0 mm (0.87 in) further aft. The warning gives the static
margin at ignition both ways, as drawn and moved aft. Moving the case aft moves the center of
gravity aft, so the second figure, 0.93 calibers, is the lower one. The simulator flies the first.
Whether the case fits the real rocket is for you to check.

`--motor` replaces the motor of the configuration flown. `--config` picks which of the file's
configurations it goes in, and `--mount` picks which mount, if the design has several.

## Compare them

**Read the same lines for each motor: margin, apogee, rail exit speed, delay and descent.**
Between the two flights above:

- The I377 climbs higher. If your field has a ceiling, its waiver sets it, not the simulator.
- The I377 leaves the rail much faster. The safety codes ask for a speed that ensures a stable
  flight but give no number. Competitions set their own, such as 25 m/s (82 ft/s) for
  the International Rocket Engineering Competition (IREC), which counts the speed `with one guide left`, printed under this one for a
  design with two or more guides
  ([Rail exit speed](stability-for-certification.md#rail-exit-speed) quotes them).
- The stability margin changes with the motor. A motor's mass sits behind the center of gravity.
  So a heavier motor moves the center of gravity aft, toward the center of pressure, and shrinks
  the margin. Check it with every motor you might fly
  ([Check stability for a certification flight](stability-for-certification.md)).
- The I377 takes the rocket past the speed of sound, Mach 1. The H125 stays well below it, and
  the H170M, at Mach 0.829, barely enters the range from Mach 0.8 to 1.2. In that range, HPR Sim's
  center of pressure is up to 2.41 calibers behind NASA's wind-tunnel data
  ([Known gaps](accuracy.md#known-gaps)). So its margin there reads high, and published guidance
  asks for a larger margin
  ([Compare with published guidance](stability-for-certification.md#compare-with-published-guidance)).

To fly a few more motors, change `--motor` and `--delay` and run it again. `--json` prints each
flight as data, for a script that tabulates many.

## Choose the delay

**The `delay` line's first figure is the time from the burn's end to apogee, with the charges held. A
delay near it fires the charge near apogee, where the rocket moves slowest.** The burn ends, and the
delay's clock starts, where the thrust falls to 5% of its peak ([where the delay
starts](physics/motor.md#delays)). The events table's `burnout` is the thrust curve's last point,
later than that by the motor's tail: 0.07 s on a typical motor, but 2.64 s on Cesaroni's I100
([motor tails](physics/motor.md#delays)). So the charge fires sooner than the `burnout` time plus the
delay, by that tail. The figure is taken from the same flight flown with no charge firing. A charge that
fires early opens the parachute while the rocket climbs, and the time to apogee would come out short. A
delay that is too short would then look nearly right. So the `delay` line's apogee can come later than
the `apogee` line's, which is the flight as flown. The gap is the climb an early parachute cost.
Releases before 0.3 count from the thrust curve's last point instead, so their figure is shorter by the
motor's tail.

The second figure is the delay you gave, and the third says how far from the held apogee the charge fires. In the events table,
the `charge` row gives the speed at that moment. The further the charge is from apogee, the faster
the rocket moves when the parachute comes out.

The last figures are a tolerance and the speeds at its short end and its long end. NFPA 1125, the
code commercial motors are certified to, lets a delay miss its label by 1.5 s or 20%, whichever is
greater, up to 3 s ([Choosing the numbers](monte-carlo.md#choosing-the-numbers)). It is the pass mark for
a motor type's certification firings, not a limit on the motor you fly. At each end the line gives the
vertical speed, up or down, and the airspeed. The load on an opening parachute follows the airspeed. A flight that leans, off a
tilted rail or into the wind, still moves sideways at its apogee, so the airspeed is the higher of the two,
often by far.

**Leave room past the band's short end: some flown delays leave the band, most of those early.**

- Of 69 logged field flights, 9 (13%, or 6.1% to 23.3% at 95% confidence) fired outside it, 7 of them early
  ([the delays read from flight logs](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/delay-offset-in-flight-logs.md)).
  Nearly all flew model motors, so this says little of high power.
- Of 40 motors of certified types that Tripoli Motor Testing timed, 12 fired outside it, 11 of them early
  ([its 2018 study](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/tmt-delay-study-2018.md)).
- 24 high-power certification firings ran a mean 1.03 s early
  ([motor delay spread](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/motor-delay-spread.md)).
- Near apogee each second changes the climb by about 9.8 m/s (32 ft/s), so an early charge meets a much
  faster rocket. In the H125 flight above, the band's short end, an 8 s delay, meets a climb of
  14.6 m/s (48 ft/s). A 7 s delay meets 25.0 m/s (82 ft/s), 2.9 times the
  [dynamic pressure](glossary.md#dynamic-pressure).

To see what scatter does to your rocket, give [`hpr mc`](cli.md#hpr-mc) a `--delay-sd`; the Rust library does
the same ([Monte Carlo dispersion](monte-carlo.md)). Run
`hpr mc my-rocket.ork --motor H125-CT --delay 10 --delay-sd 1.03`. This 1.03 s is a [standard
deviation](glossary.md#standard-deviation), of 30 logged flights' delays about their labels, 26 of them on
model motors. It isn't the mean above, though the figures match.

- The scatter is centered on the delay you give, so this run leaves out the early mean. As a share of
  the label, that mean was 9%. So run it again with a delay at least a tenth shorter, here `--delay 9`,
  and take the larger `95%` opening airspeed of the two runs.
- A long delay flown at its full length may run shorter still. Twelve firings of one motor's 14 s delay
  averaged 11.7 s ([the 2018 study](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/tmt-delay-study-2018.md)).
  Don't drill it for that, which would fire it sooner yet. For a 14 s delay, run `hpr mc` once more
  with `--delay 11.7`, to see how fast it would open.
- In the `opening airspeed` column, one flight in twenty opened faster than the `95%` row.
- That column also counts charges more than 1 s past apogee. Their speeds come from a fall the simulator
  doesn't predict
  ([Monte Carlo dispersion](monte-carlo.md)).

An end gets no speed where the flight with the charges held stops matching the one a charge
meets. That happens more than 1 s past apogee, where it falls tail first with nothing open, a fall
the simulator doesn't predict. It also happens after another parachute or streamer opens, such as
a drogue at apogee. The line says which. Compare the airspeed at the short end, with room past it, and
at the long end with your parachute's and harness's ratings.

In the H125 flight above, apogee comes 9.47 s after the burn ends, and the 10 s delay fires the
charge 0.53 s after apogee. A delay 2.0 s short fires it climbing at 14.6 m/s (48 ft/s). One 2.0 s
long fires it 2.53 s after apogee, in the fall the simulator gives no speed for. The H125 comes in delays of 8,
10, 12, 14 and 18 s, more than its file's header lists, so 10 s is the nearest. The simulator
flies any delay you give. Give one the maker sells, or one your motor's delay can be adjusted to.

A delay is a burning fuse, and real ones vary from motor to motor. `hpr sim` flies the stated
time exactly.

The guide rocket's own second configuration, `[I175WS-9]`, is an example where the set delay
fires before apogee:

<!-- cli: example `hpr sim validation/fixtures/ork/guides/level-1.ork --config 2`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/guides/level-1.ork --config 2
Level 1 guide rocket (level-1.ork)
configuration 2 of 2: [I175WS-9]
help: --config flies the others, by number or name: 1 [H170M-10]
a simulated flight, not a measurement

static margin         1.61 calibers on the pad, 1.67 calibers off the rail; least in flight 1.67 calibers, at 0.14 s, before apogee
CG and CP             0.813 m (32.0 in) and 0.923 m (36.3 in) aft of the nose tip, off the rail; the CG from the parts as the file draws them
apogee                1082.3 m (3551 ft) above the site at 11.44 s
apogee, 50% range     1004.2 to 1159.2 m (3294 to 3803 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     926.6 to 1303.7 m (3040 to 4278 ft); such a range held the logged apogee on 50 of 60 flights
rail exit speed       28.8 m/s (94 ft/s)
delay                 apogee 9.69 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end (#1813), with the charges held; the motor's delay is 9 s; its charge fires 0.69 s before apogee; the delay may fire 1.8 s short or long by NFPA 1125's tolerance for certification firings (flown delays leave it, most often early, #1830): climbing at 25.3 m/s (83 ft/s) with an airspeed of 25.3 m/s (83 ft/s) to 1.11 s after apogee (no speed for a fall with nothing open, which HPR Sim doesn't predict)
vertical descent      4.6 m/s (15 ft/s) at landing under `Parachute`

motor: 1 × I175WS (from the bundled catalog, as of October 28, 2026) in `Motor mount tube`, lit at launch
recovery: `Parachute` at the ejection charge, 0.520 m² of drag area, opened at 10.90 s
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of vertical rail above its aft end, in calm air
note: the file's 1 recovery device flies as OpenRocket flies it. Each opens fully at its event, with the file's drag coefficient or OpenRocket's own. Once one opens, the rocket descends as a point under the open devices' drag alone
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: apogee's ranges, issue #1814: the counts of logged flights such a range held treat the 60 flights as independent, but flights of one design or one owner share their errors, so how often such a range holds is known less closely than the count reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen to 65.2% to 94.4% if the flights count as 30 independent ones
warning: apogee's ranges, issue #1815: the motors' burn time is scattered by 9.2%, the low end of the 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the ranges may read a little narrow; the apogee moves little with burn time at a fixed impulse, so they would widen only a little
warning: apogee's ranges, issue #1878: the mass without motors is scattered by 10.75%, from the quartiles of 24 rockets' design-file and as-built masses. A re-check of 23 gives 10.4% the same way, but a standard deviation of 13.6%. Of the masses drawn, 90% lie within 17.7% of the file's, but only 18 of the 23 rockets did, and 4 of the other 5 were heavier. So on this count the ranges may read narrow, mostly at the low edge
warning: drag, issue #67: a cone-like nose's or shoulder's pressure drag reads high from Mach 0.7 to 1.2 (about twice a measured cone's at Mach 0.85, 22% high at 1.1). On MIL-HDBK-762's 3:1 tangent ogive it gives 0.006 at Mach 0.7, where the handbook has 0. At Mach 0.9 it is about 9 times the handbook's 0.007 (#1828). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.82 at 1.7 s
warning: drag, issue #68: base drag reads high from Mach 0.6 to 0.95 against bases measured with no rear sting, by up to 0.053 on the base area (#1812). Against MIL-HDBK-762 it reads high from Mach 0.9 to 1.2 (0.172 against 0.156 at Mach 0.9). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. On Hart's measured free flight of a fin-stabilized body, HPR Sim's formulas worked by hand read the whole drag 7% to 23% high from Mach 0.8 to 1.2 (#635). What that does to a real flight's apogee is not yet sized (#709). This flight reaches Mach 0.82 at 1.7 s
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Near Mach 1 and above, the drag a tunnel model's fins added measured about twice what the fins alone give, so the drag there reads low too. This flight reaches Mach 0.82 at 1.7 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #667: no hobby rocket's base drag has been measured with its motor burning. HPR Sim keeps the drag the base has coasting. Against tests with a jet near the outside air's pressure, leaving its nozzle at up to Mach 3.5, that reads up to 0.07 off, either way, on the base area from Mach 0.6 to 0.9. From Mach 0.98 to 1.2 it reads from 0.13 low to 0.12 high, and from Mach 1.6 to 2.4, where every jet was cold, from 0.12 low to 0.09 high. It isn't checked slower than Mach 0.6. Where it reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. A jet at a higher pressure or from a faster nozzle can leave less base drag, and two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). Where it reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.82 at 1.7 s
warning: flight, issue #1813: a motor's ejection delay is timed from its thrust curve's last point. NFPA 1125 §7.8.4, and the certifiers with it, start it where the thrust falls below 5% of its peak. On this flight's motor that point comes 0.070 s before the curve's last. On the 924 catalog motors' curves the last point comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires that much late, and the optimum delay reads that much short. Where the charge fires near or before apogee, the deployment speed reads low, the side that flatters; well after it, high
warning: drag, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee and top speed then read low, the side that flatters a waiver. The flutter margin reads high. From below it the rail-exit speed reads high, the side that flatters. The apogee and top speed read high, the safe side for a waiver, if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: stability, issue #1290: on two wind-tunnel models at Mach 0.6 and 0.8, the center of pressure sat 0.19 to 1.01 calibers aft of the tunnel's at three of four points, as the report's curves read. Fitted over −3° to 4°, one of them sat about 0.25 aft at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 0.82 at 1.7 s
warning: stability, issue #1198: the center of pressure sat 0.76 to 1.41 calibers aft of a wind tunnel's on two models at Mach 0.9, so past Mach 0.8 the flight margin may read high. Three comparisons that would size this are not yet made in full, and a fourth gap is read by eye only. NASA's four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel from Mach 0.6 past Mach 1. HPR Sim's small-angle force is not yet scored against either. The Basic Finner is not scored from Mach 0.78 to 1. At Mach 1.08, just past it, HPR Sim's center of pressure sits forward of the measured one, the safe side (#619). On one fin planform, read by eye, the fins' lift rises faster from Mach 0.8 to 1 than in NACA TN 3671 and DATCOM (#1346). This flight reaches Mach 0.82 at 1.7 s
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift at apogee reads too near nominal: by 14 m to 76 m for a typical build and 56 m to 262 m at the limit, on two invented rockets off a vertical rail in calm air. That flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high for a typical build and 1.2% to 1.8% at the limit, the safe side for a waiver
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05, but for three points near Mach 0.7 to 0.8, which DRDC puts down to possible fin damage. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. DRDC's 2000 range fits of the Basic Finner go the other way: HPR Sim reads 40% and 46% above them near Mach 0.64 and 0.77. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.82 at 1.7 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.185%, while their top speeds agreed within 0.036%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.82 at 1.7 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

event                   time                 height                    speed
liftoff               0.02 s      0.4 m      (1 ft)     0.0 m/s     (0 ft/s)
rail exit             0.14 s      1.9 m      (6 ft)    28.8 m/s    (94 ft/s)
burnout               1.97 s    380.6 m   (1249 ft)   255.4 m/s   (838 ft/s)
charge               10.97 s   1081.0 m   (3547 ft)     6.8 m/s    (23 ft/s)
deployment           10.97 s   1081.0 m   (3547 ft)     6.8 m/s    (23 ft/s), airspeed 6.8 m/s (23 ft/s)
apogee               11.44 s   1082.3 m   (3551 ft)     0.0 m/s     (0 ft/s)
ground hit          243.61 s      0.0 m      (0 ft)     4.6 m/s    (15 ft/s)
(heights are the center of gravity's above the site; speeds are over the ground, and a deployment's
airspeed through the air)

top speed             276.7 m/s (908 ft/s) at 1.74 s
top Mach number       0.816
landing               0.7 m (2 ft) from the pad at 243.61 s, at 4.6 m/s (15 ft/s)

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

## Put the choice in your design

**The simulator doesn't change your `.ork` file: set the motor and its delay in OpenRocket, save,
and fly the file again.** Without `--motor`, `hpr sim` flies the motors and delays the file holds,
as [Fly your .ork](fly-your-ork.md) shows. `hpr sim`'s `delay` line checks the delay you set.

## What it leaves out

- Each motor flies one thrust curve, ThrustCurve.org's, and its stated delay exactly. Real motors
  differ a little from their published curves.
- The simulator's design checks flag a motor wider than its mount. They warn on one longer than its
  tube, or that runs into an engine block, thrust ring or bulkhead the design draws inside the
  mount. They don't know a retainer or closure the design doesn't draw.
- A motor named with `--motor` narrower than its mount flies with no adapter. A note says so when
  it is more than 5% narrower; the adapter's mass is left out. A motor the file holds gets none.
- The simulator gives no verdict: it ranks nothing as safe or unsafe. The motor's printed data, the
  safety codes and your range safety officer decide.
