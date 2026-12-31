# Check stability for a certification flight

Read HPR Sim's stability margin for a certification flight with every motor you might use, and see
where it can read high.

**This guide reads HPR Sim's stability numbers for a rocket you plan to fly for a certification.
It checks them with every motor you might use, and says how far to trust them.** It's for a flier
preparing a certification flight, and the rules it quotes are Level 1's. HPR Sim gives no verdict.
The safety codes ask *you* to check stability, and the range safety officer (RSO) and your
certifying member decide.

HPR Sim's margin as the rocket leaves the rail agrees with OpenRocket 24.12's to within 0.02
[calibers](glossary.md#caliber) on 41 of OpenRocket's 53 example flights. But the margin `hpr sim`
prints, computed at Mach 0, hasn't been checked against a measured rocket. On OpenRocket's two pod
examples it reads 0.070 to 0.076 calibers above OpenRocket's.

From Mach 0.6, HPR Sim's [flight margin](glossary.md#stability-margin), taken at the flight's own
speed, may read high too. On one of two models in NASA's wind
tunnel, it read 0.12 calibers high at Mach 0.6 and 0.91 at Mach 0.8. At Mach 0.9 it read high on
both, by 0.67 to 1.35 calibers ([accuracy of the margin](#accuracy-of-the-margin)). The outputs on
this page are made by running each command, and CI checks that they still match what the `main`
branch's `hpr` prints. The outputs below show the warnings that the flight margin may read high
from Mach 0.6 and past Mach 0.8, issues
[#1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290) and
[#1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198). Release 0.1.0's `hpr sim`
prints neither, so install 0.2.3 if you have it
([which version these pages describe](getting-started.md#which-version-these-pages-describe)).

> **How far to trust it.** A computed margin, within 0.02 calibers of OpenRocket's on 41 of 53
> examples. No measured rocket checks it at low speed. Both start from Barrowman's method, so
> agreement says they compute alike, not that either is right
> ([Accuracy](accuracy.md#the-census)).
>
> On four private designs it reads 0.0350 to 0.1108 calibers above OpenRocket's. Against one of two
> wind-tunnel models, the flight margin read 0.12 to 0.91 calibers high from Mach 0.6 to 0.8. At
> Mach 0.9 it read 0.67 to 1.35 high on both. That's the flattering side, so leave room near any
> limit. With tube fins, pods or freeform fins, check both programs' margins. Treat the smaller as
> the more cautious figure, not a bound.

The steps:

1. [Know what the rules ask](#what-the-rules-ask).
2. [Read the margin](#read-the-margin).
3. [Check every motor you might fly](#check-every-motor-you-might-fly).
4. [Compare with published guidance](#compare-with-published-guidance).
5. [Check the rail exit speed](#rail-exit-speed).
6. [Fly the rocket you built](#fly-the-rocket-you-built).

## What the rules ask

**The safety codes require a stability check, but name no margin.** The words below are the
organizations' own, read on October 4, 2026. Check their current pages before your flight. This is not
legal or regulatory advice.

- The NAR's [High Power Rocket Safety Code](https://nar.org/content.aspx?page_id=22&club_id=114127&module_id=669238)
  is quoted from its revision of August 2012. It says: "I will check the stability of my rocket
  before flight and will not fly it if it cannot be determined to be stable."
- Tripoli's [Unified Safety Code](https://www.tripoli.org/safetycode) is quoted from version 2,
  effective January 2026. In 7-1.2 it says: "Stability; the flier shall document the location of
  the center of pressure and be able to demonstrate the center of gravity."
- A Level 1 flight uses an H or I motor. The NAR's
  [Level 1 procedures](https://www.nar.org/Level1HPRCertificationProcedures) (revision of January
  1, 2022) say "at least one H or I impulse class motor". [Tripoli's](https://www.tripoli.org/Level1)
  say "a single certified H or I motor". Neither page states a margin.

In the NAR's procedures, the candidate may be asked about "the model's center of gravity and
center of pressure, methods used to determine model stability". The output of `hpr sim` gives both
points, as the rocket leaves the rail, and their separation. `--json` and `--export` give more.

## Read the margin

**The `static margin` line is the distance from the center of gravity back to the center of
pressure, in body diameters (calibers). It gives that three times: on the pad with the motor
loaded, as the rocket leaves the rail, and as its least value up to apogee or the first deployment,
whichever comes first.** A positive margin
turns the nose back into the oncoming air when the rocket is disturbed
([stability margin](glossary.md#stability-margin)). This flies the guides' own rocket,
[`level-1.ork`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/guides/level-1.ork),
on its default motor, an AeroTech H170M:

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

A caliber here is the rocket's widest body diameter, 66 mm (2.6 in). The margin off the rail is
1.69 calibers, so the center of pressure sits about 1.69 × 66 mm ≈ 112 mm (4.4 in) behind the
center of gravity. The `CG and CP` line gives the two points it came from as the rocket leaves the
rail, measured from the nose tip in meters and inches. They're 0.811 m (31.9 in) and 0.923 m
(36.3 in), 112 mm (4.4 in) apart. The line also says where the center of gravity comes from. Here
it is the parts as the file draws them, not a balance you measured
([fly the rocket you built](#fly-the-rocket-you-built)). A design can count its calibers in
another diameter: its nose's base, or one it gives. The margin line then names it, since a smaller
caliber reads every margin larger.

The first margin is the one on the pad, with the motor loaded: 1.63 calibers. The rail exit comes
0.12 s into the burn. By then propellant has burned, and the center of gravity has moved 4.4 mm
(0.17 in) forward. It sat 0.815 m (32.1 in) from the nose tip on the pad, and 0.811 m (31.9 in) at
the rail exit. So the margin there is 0.07 calibers larger; the printed figures, each rounded
down, differ by 0.06. A rule for the rocket on the pad asks
for the first figure ([published guidance](#compare-with-published-guidance)). Each margin is
rounded down to the hundredth, so one just short of a round number never prints as meeting it.

Two measurements check the figure, each with the motor in its own state. To check the margin on the
pad, balance the rocket loaded, motor in, as it stands on the pad. Compare where it balances with
the pad's center of gravity, `pad_stability.cg_station_m` in `--json`. Each millimeter the
balance point sits aft of it takes a millimeter off the distance to the center of pressure. To fly
your measurement instead, weigh and balance the rocket with the motor out and enter it as an
override ([fly the rocket you built](#fly-the-rocket-you-built)).

The simulator computes the static margin at Mach 0, with the air along the rocket's axis. The
margin grows as propellant burns and the center of gravity moves forward. So its least value in
flight is usually the one at the rail. The flight margin is the same quantity, worked out at the
flight's own Mach number instead of Mach 0. Where its least is lower, a `flight margin` line gives it under the static one; this
flight has none. `--json` always gives it (`min_flight_margin_cal`), and where each least value falls
([Flight metrics](physics/metrics.md#stability-margins)).

The output's warnings for [#1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290) and
[#1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198) are about that flight margin.
This flight passes Mach 0.8, so its flight margin may read high
([accuracy of the margin](#accuracy-of-the-margin)).

## Check every motor you might fly

**The margin depends on the motor, so check each one you might fly, with its delay.** A motor's
mass sits behind the center of gravity, so a heavier motor moves the center of gravity aft and
shrinks the margin. The guide rocket's second
configuration flies an I175WS:

<!-- cli: example `hpr sim validation/fixtures/ork/guides/level-1.ork --config 2`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/guides/level-1.ork --config 2
Level 1 guide rocket (level-1.ork)
configuration 2 of 2: [I175WS-9]
help: --config flies the others, by number or name: 1 [H170M-10]
a simulated flight, not a measurement

static margin         1.61 calibers on the pad, 1.67 calibers off the rail; least in flight 1.67 calibers, at 0.14 s, before apogee
CG and CP             0.813 m (32.0 in) and 0.923 m (36.3 in) aft of the nose tip, off the rail; the CG from the parts as the file draws them
apogee                1100.7 m (3611 ft) above the site at 11.48 s
apogee, 50% range     1023.1 to 1174.6 m (3356 to 3854 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     948.3 to 1313.1 m (3111 to 4308 ft); such a range held the logged apogee on 50 of 60 flights
rail exit speed       28.8 m/s (94 ft/s)
delay                 apogee 9.82 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end (#1813), with the charges held; the motor's delay is 9 s; its charge fires 0.82 s before apogee; the delay may fire 1.8 s short or long by NFPA 1125's tolerance for certification firings (flown delays leave it, most often early, #1830): climbing at 26.6 m/s (88 ft/s) with an airspeed of 26.6 m/s (88 ft/s) to falling at 9.6 m/s (32 ft/s) with an airspeed of 9.6 m/s (32 ft/s)
vertical descent      4.6 m/s (15 ft/s) at landing under `Parachute`

motor: 1 × I175WS (from the bundled catalog, as of October 28, 2026) in `Motor mount tube`, lit at launch
recovery: `Parachute` at the ejection charge, 0.520 m² of drag area, opened at 10.97 s
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of vertical rail above its aft end, in calm air
note: the file's 1 recovery device flies as OpenRocket flies it. Each opens fully at its event, with the file's drag coefficient or OpenRocket's own. Once one opens, the rocket descends as a point under the open devices' drag alone
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: apogee's ranges, issue #1814: the counts of logged flights such a range held treat the 60 flights as independent, but flights of one design or one owner share their errors, so how often such a range holds is known less closely than the count reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen to 65.2% to 94.4% if the flights count as 30 independent ones
warning: apogee's ranges, issue #1815: the motors' burn time is scattered by 9.2%, the low end of the 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the ranges may read a little narrow; the apogee moves little with burn time at a fixed impulse, so they would widen only a little
warning: apogee's ranges, issue #1878: the mass without motors is scattered by 10.75%, from the quartiles of 24 rockets' design-file and as-built masses. A re-check of 23 gives 10.4% the same way, but a standard deviation of 13.6%. Of the masses drawn, 90% lie within 17.7% of the file's, but only 18 of the 23 rockets did, and 4 of the other 5 were heavier. So on this count the ranges may read narrow, mostly at the low edge
warning: drag, issue #67: a cone-like nose's or shoulder's pressure drag reads high from Mach 0.7 (about twice a measured cone's at Mach 0.85, still +15% at 1.5). On MIL-HDBK-762's 3:1 tangent ogive HPR Sim gives 0.006 at Mach 0.7, where the handbook has 0. HPR Sim's nose drag is about 9 times the handbook's 0.007 at Mach 0.9, 3 times its value at Mach 1 and twice at 1.1 (#1828). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.83 at 1.8 s
warning: drag, issue #68: base drag reads high from Mach 0.6 to 1.2 (0.225 against a measured 0.156 at Mach 0.9). Against bases measured near zero angle of attack with no support behind them, the rule reads 0.024 to 0.101 high on the base area from Mach 0.6 to 0.9 (#1812). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. On Hart's measured free flight of a fin-stabilized body, HPR Sim's formulas worked by hand read the whole drag 19% to 38% high from Mach 0.8 to 1.2. It peaks at Mach 1.08, not 1.04 to 1.05 (#635). What that does to a real flight's apogee is not yet sized (#709). This flight reaches Mach 0.83 at 1.8 s
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Near Mach 1 and above, the drag a tunnel model's fins added measured about twice what the fins alone give, so the drag there reads low too. This flight reaches Mach 0.83 at 1.8 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high, by 0.024 at Mach 0.71 and 0.035 at 0.82 on a full-scale base, and by up to 0.101 on others up to Mach 0.9 (#68). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.83 at 1.8 s
warning: flight, issue #1813: a motor's ejection delay is timed from its thrust curve's last point. NFPA 1125 §7.8.4, and the certifiers with it, start it where the thrust falls below 5% of its peak. On this flight's motor that point comes 0.070 s before the curve's last. On the 924 catalog motors' curves the last point comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires that much late, and the optimum delay reads that much short. Where the charge fires near or before apogee, the deployment speed reads low, the side that flatters; well after it, high
warning: drag, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee and top speed then read low, the side that flatters a waiver. The flutter margin reads high. From below it the rail-exit speed reads high, the side that flatters. The apogee and top speed read high, the safe side for a waiver, if the motor burns out below the stand's height, and either way if not
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: stability, issue #1290: on one of two wind-tunnel models, the center of pressure sat 0.11 to 0.92 calibers aft of the tunnel's at Mach 0.6 and 0.8, as the report's curve reads; fitted over −3° to 4°, about 0.08 at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 0.83 at 1.8 s
warning: stability, issue #1198: the center of pressure sat 0.67 to 1.35 calibers aft of a wind tunnel's on two models at Mach 0.9, so past Mach 0.8 the flight margin may read high. Three comparisons that would size this are not yet made in full, and a fourth gap is read by eye only. NASA's four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel from Mach 0.6 past Mach 1. HPR Sim is not yet scored against either. The Basic Finner is not scored from Mach 0.78 to 1. At Mach 1.08, just past it, HPR Sim's center of pressure sits forward of the measured one, the safe side (#619). On one fin planform, read by eye, the fins' lift rises faster from Mach 0.8 to 1 than in NACA TN 3671 and DATCOM (#1346). This flight reaches Mach 0.83 at 1.8 s
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift at apogee reads too near nominal: by 14 m to 76 m for a typical build and 56 m to 262 m at the limit, on two invented rockets off a vertical rail in calm air. That flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high for a typical build and 1.2% to 1.8% at the limit, the safe side for a waiver
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05, but for three points near Mach 0.7 to 0.8, which DRDC puts down to possible fin damage. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. DRDC's 2000 range fits of the Basic Finner go the other way: HPR Sim reads 40% and 46% above them near Mach 0.64 and 0.77. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.83 at 1.8 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.83 at 1.8 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

event                   time                 height                    speed
liftoff               0.02 s      0.4 m      (1 ft)     0.0 m/s     (0 ft/s)
rail exit             0.14 s      1.9 m      (6 ft)    28.8 m/s    (94 ft/s)
burnout               1.97 s    385.2 m   (1264 ft)   260.5 m/s   (855 ft/s)
charge               10.97 s   1099.1 m   (3606 ft)     8.1 m/s    (27 ft/s)
deployment           10.97 s   1099.1 m   (3606 ft)     8.1 m/s    (27 ft/s), airspeed 8.1 m/s (27 ft/s)
apogee               11.48 s   1100.7 m   (3611 ft)     0.0 m/s     (0 ft/s)
ground hit          247.48 s      0.0 m      (0 ft)     4.6 m/s    (15 ft/s)
(heights are the center of gravity's above the site; speeds are over the ground, and a deployment's
airspeed through the air)

top speed             281.3 m/s (923 ft/s) at 1.75 s
top Mach number       0.830
landing               0.7 m (2 ft) from the pad at 247.48 s, at 4.6 m/s (15 ft/s)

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

`--motor` flies any other motor in the mount, and `--delay` sets its ejection delay
([Pick a motor](pick-a-motor.md#fly-the-rocket-on-each)). There, the heaviest motor tried, a Loki
I377, leaves the guide rocket the smallest margin of the motors flown. It also takes the rocket
past Mach 1, where the guidance below asks for more.

## Compare with published guidance

**Published rules of thumb set a lower bound of one caliber, and more for fast flights. These are
the sources' guidance, not the simulator's judgment.**

- James Barrowman devised the standard way to find the center of pressure. He wrote: "A good rule
  of thumb is to have the static margin equal to the largest diameter of the rocket". He also
  wrote: "Remember that one maximum body diameter is the smallest safe static margin". Both are in
  *Stability of a Model Rocket in Flight*, Centuri Technical Information Report TIR-30, 1970. It's
  reprinted in
  [this scanned compilation](https://www.nakka-rocketry.net/articles/Barrowman.NARAM-8.pdf),
  PDF pages 73 and 76.
- OpenRocket's user guide gives its recommendation on the page
  [Overrides and surface finish](https://openrocket.readthedocs.io/en/latest/user_guide/overrides_and_surface_finish.html).
  "The recommended stability margin for subsonic flights is not less than 1.0 caliber, and not
  less than 2.0 calibers for transonic and supersonic flights".
- NASA's [Student Launch handbook](https://www.nasa.gov/wp-content/uploads/2026/08/g-739882-2027-sli-handbook-508-aug5.pdf)
  for 2027 asks for "a minimum static stability margin of 2.0 while sitting on the pad". That is
  the first margin `hpr sim` prints, on the pad. On the guide rocket above it is 0.07 calibers
  below the margin off the rail, 0.06 between the printed figures.
- The International Rocket Engineering Competition's (IREC's) [design guide](https://www.esrarocket.org/s/2027-IREC-DTEG-REV-P1.pdf)
  (2027 REV P1, effective October 15, 2026) states its limits as a share of the rocket's length
  instead. Its section 10.2.1 (page 43) asks for a margin of at least 7.5% on a subsonic flight.
  The minimum rises to 10% if the flight is supersonic at any point. Both hold from launch through
  motor burnout. Section 10.3.1 (page 44) allows at most 18% at launch. The 2026 guide held the
  minimum longer, until the first recovery deployment. HPR Sim's least margin runs on past burnout
  to apogee or the first deployment, whichever comes first, so it can read below the guide's. From
  launch, the margin on the pad counts too. Hold the smallest of it, the least in flight and, where
  the output has one, the `flight margin` line's least against the minimum, each as a share of the length:
  the margin in calibers times the caliber's diameter, over the rocket's length.

Barrowman's and OpenRocket's guidance name no instant. The margin on the pad is usually the
smallest, as the burn moves the center of gravity forward. The least in flight can be smaller
where something else moves it, such as a separation, after which the sustainer's own margin counts.
Past Mach 2, a sustainer's margin at its own speed can be more than a caliber lower still
([Unstable at its own speed](physics/metrics.md#unstable-at-its-own-speed)).

**A large margin isn't free.** A very stable rocket turns into a crosswind as it leaves the rail
([weathercocking](glossary.md#weathercocking)), and so flies off the vertical.

## The rail and the build

Two checks beyond the margin: how fast the rocket leaves the rail, and the margin of the rocket as built.

### Rail exit speed

**The rocket must leave the rail fast enough to fly straight, and the codes name no figure.** The
NAR's code asks for "rigid guidance until the rocket has attained a speed that ensures a stable
flight". Tripoli's, in 7-3, asks for guidance "until it has reached the velocity necessary for
stable flight".

Competitions set numbers:

- IREC's guide (2027 REV P1) asks for at least 25 m/s (82 ft/s) in its section 5.3.1.
- EuRoC asks for more than 30 m/s (98.4 ft/s), in requirement EuRoC-LV-RQT-1100 of its
  [*System Requirements Document*](https://euroc.pt/wp-content/uploads/2026/05/PTS_EDU_EuRoC_ST_001928_SRD_v1.1.pdf)
  v1.1 (page 62).
- NASA's 2027 Student Launch handbook asks for 15.8 m/s (52 ft/s): requirement 2.14 for colleges
  and universities, 2.16 for middle and high schools.

**Hold a design with two or more guides to `with one guide left`, not to `rail exit speed`, for
IREC.** Its guide's section 5.3.2 counts the rail only to "the instant when only one rail button is
connected to the rail". `hpr sim` prints the speed there under the rail exit speed, and it is the
lower of the two: by about 10%, at a steady acceleration, on two buttons 0.9 m (3 ft) apart, the aft
one 0.3 m (1 ft) from the bottom, and a 5.2 m (17 ft) rail. Releases before 0.2.1 print only the higher
speed, `rail exit speed`. If your file draws no buttons, add them where the rocket has them, or the line
is missing.

EuRoC's RQT-1100 counts that instant too, for a rocket with two guides. With three, two of them
behind its center of gravity, it counts an earlier one, and this speed reads high.

**For a cluster, both printed speeds read high beside IREC's minimum.** Its section 5.3.5 holds a
cluster to the minimum on any single motor lit on the ground. `hpr sim` flies all the motors lit at
launch together.

NASA's handbook asks for its speed "at rail exit" and says no more about the instant. For a launch
tower, IREC counts the travel until the center of pressure has cleared it (section 5.3.4 of the
2027 guide, 5.3.3 of the 2026 one). HPR Sim takes a design with no guides to its aft end, so there its speed reads high.

The wind is why the speed matters. Just off the rail, a crosswind meets the rocket at an angle whose
tangent is the wind speed over the rocket's speed. That's about 8.6° at the guide rocket's 26.3 m/s
(86 ft/s) in a 4 m/s (8.9 mph) crosswind. The tangent is 4 / 26.3 = 0.152, and the angle whose
tangent is 0.152 is 8.6°.

The larger that [angle of attack](glossary.md#angle-of-attack), the further the rocket turns into
the wind. And the simulator's aerodynamics hold only at small angles. Both of its margins are taken
with the air along the axis, at no angle at all. A longer rail raises the exit speed.
`--rail-length` sets the length from the rocket's [aft end](physics/flight.md#the-aft-end) to the
rail's top. The aft end is the lowest point of any rigid part or nozzle, fin tips and motor mount included. So take off any
standoff the rocket sits on, and `--wind` sets the wind
([Fly your .ork](fly-your-ork.md#choose-the-configuration-and-the-launch)).

The speed `hpr sim` prints can read high. Beside a minimum, that's the flattering side, and it
makes the angle above read small. Each of these leans it high:

- HPR Sim's rail has no friction, and no option of `hpr sim` adds any.
- HPR Sim takes the speed as the aft-most [guide](glossary.md#rail-button-launch-lug-and-guide)
  passes the rail's top. On two guides, the rocket starts to pivot earlier, as the forward one
  leaves, at the lower speed printed `with one guide left` ([tip-off](glossary.md#tip-off), on by
  default). The guide rocket's file draws no rail buttons or lugs. So its speed is taken as its aft
  end passes the top, the longest travel, and `hpr sim` warns of it
  ([#1201](https://github.com/nrdptel/fusionspace-eridanus/issues/1201)).
- It's the speed of the center of mass, which also slides forward as propellant burns. So it reads
  a little higher than the airframe's ([Flight metrics](physics/metrics.md#heights)).

No measured launch checks this speed, only two other codes. HPR Sim's speed up the rail agrees
with RocketPy's and MAPLEAF's within 0.04%
([RocketPy](accuracy.md#whole-flights-against-rocketpy),
[MAPLEAF](accuracy.md#three-flights-against-mapleaf)). Neither checks where the guided travel
ends. Against RocketPy it's compared as the forward guide leaves, and MAPLEAF is handed HPR Sim's
own guided travel. So leave room above any minimum.

### Fly the rocket you built

**A design's center of gravity is a calculation. Your built rocket's is a measurement, and the
codes ask you to demonstrate it.** Weigh the finished rocket, ready to fly but without its motor,
and balance it to find its center of gravity. In OpenRocket, set that mass and center of gravity
as [overrides](glossary.md#override) on the stage, covering its parts. Save, and fly the file again
with `hpr sim`, which reads those overrides ([the `.ork` page](format/ork.md)).

Leave the motor out of the measurement. An override never covers a motor, in HPR Sim or
OpenRocket, and both add the motor's own mass. So a rocket weighed with its motor in would carry
it twice. The margin then rests on your rocket's measured mass, not the drawing's. The
`CG and CP` line says so: "the CG the file states", with the motor's added. Balancing it motor in
is the other check, of the margin on the pad (above, under the first flight).

<a id="how-far-to-trust-the-margin"></a>

## Accuracy of the margin

The margin's checks, case by case:

- A margin in calibers is only as good as its center of gravity: its error in calibers is the
  center of gravity's. Over 13 public designs whose builders measured the balance point, the
  design file's center of gravity sat a median 0.23 caliber from it. The built rocket balanced
  from 0.35 caliber forward of the file's center of gravity to 0.96 caliber aft of it. On the 5 of
  the 13 that balanced aft, the file's margin reads high
  ([the note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/cg-known-to.md#4-the-design-file-against-the-balance-point-13-pairs)).
  The `CG and CP` line says whether the center of gravity is the file's parts as drawn or one the
  file states. A stated one is a measurement if you entered one.
- A shoulder can't be built as drawn if it runs past the end of the body part it fits into. The
  same goes for one drawn through a ring, bulkhead or tube inside that part. Yet each part's mass
  flies where it is drawn. Either part may be the one drawn wrong, so a flight with one warns of
  [#1777](https://github.com/nrdptel/fusionspace-eridanus/issues/1777). Where the center of
  gravity comes from the parts, the margin may read high or low
  ([the stability warnings](VALIDATION.md#the-stability-warnings)).
- On OpenRocket's examples, HPR Sim's margin is within 0.02 calibers on 41 of 53 flights. For
  this comparison it's taken with the air along the rocket's axis, as OpenRocket's is. The margin
  `hpr sim` prints is the least over every direction the air can cross the rocket from. On a rocket
  with a fin set of one or two fins, that can be lower
  ([Flight metrics](physics/metrics.md#stability-margins)). This comparison is at the rail exit.
  The margin on the pad is the same model's at the loaded center of gravity; no comparison checks
  it on its own.
- On the three flights of the three-stage example, HPR Sim's margin is 0.039 to 0.058 calibers
  below OpenRocket's. As the rocket leaves the rail, HPR Sim's center of mass sits 0.043 to 0.062
  calibers further aft than OpenRocket's. OpenRocket's recorded mass reads light there
  ([#185](https://github.com/nrdptel/fusionspace-eridanus/issues/185)). That cause is not yet sized.
- On the tube-fin example, a rocket with tube fins, HPR Sim's margin is 1.08 calibers below
  OpenRocket's. HPR Sim gives 0.79 calibers to OpenRocket's 1.87 calibers. Neither program's margin has
  been checked against a tube-fin rocket in flight. The one weak measurement, a blower-jet test of
  four small models, can't tell them apart ([the note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/tube-fin-nar-reports.md#1-avecilla-stability-of-tube-fins-naram-39-1997-a-measured-cp)). Check such a design in both, and treat the smaller
  margin as the more cautious figure, not a bound. Placed where the longest ring measured puts its
  center, the tubes would give 0.29 calibers. A flight with tube fins on HPR Sim's own normal force,
  not a table of your own, warns of
  [#679](https://github.com/nrdptel/fusionspace-eridanus/issues/679), that its margin may read high
  or low ([the stability warnings](VALIDATION.md#the-stability-warnings)). On HPR Sim's own drag,
  not a drag table or model of your own, it warns of
  [#228](https://github.com/nrdptel/fusionspace-eridanus/issues/228), that its drag may read low
  ([the drag warnings](VALIDATION.md#the-drag-warnings)).
- On the five flights of the pods-and-winglets example, *Pods-\-airframes and winglets*, HPR Sim's
  margin is 0.071 to 0.076 calibers *above* OpenRocket's. That's the flattering side: HPR Sim calls
  the rocket more stable than OpenRocket does. Two causes are open. One is how the two programs
  count fins that interfere across sets
  ([#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325)). The other is the center of
  pressure of its kinked freeform wings
  ([#326](https://github.com/nrdptel/fusionspace-eridanus/issues/326)).

  A flight whose fin sets share a station, more than four fins between them, warns of #325. A
  flight with a freeform fin set warns of #326. On a design with pods or freeform fins, check the
  margin in both. Treat the smaller as the more cautious figure, not a bound. The three flights of
  *Pods-\-powered with recovery deployment* read 0.070 calibers above OpenRocket's too, cause not
  yet traced.
- A rocket with one fin set behind another, as a two-stage stack has, warns of
  [#730](https://github.com/nrdptel/fusionspace-eridanus/issues/730). Any other pair of fin or
  tube fin sets on one body does too, two tube fin sets beside each other included. Flat fin sets
  side by side on one stage are the exception. With more than four fins between them they warn of
  [#325](https://github.com/nrdptel/fusionspace-eridanus/issues/325) instead, and with four or
  fewer of neither. HPR Sim takes each set's normal force as if it flew alone, though the one
  behind flies in the other's [downwash](glossary.md#downwash).

  Hagerty measured a two-stage tunnel model at low speed in 1975. Its
  [normal-force slope](glossary.md#normal-force-slope), its sets summed as HPR Sim sums them, came
  to 36.6 per radian against 14.8 to 19.2 measured. The stock Estes kit's trailing edges are 5 in
  (127 mm) apart. On those stations the center of pressure sits 1.0 to 2.0
  [calibers](glossary.md#caliber) forward of the summed one, the range the warning prints. Near 0°,
  where the static margin is taken, it is 1.4 to 2.0. That the model was built to those stations
  is only of medium confidence. The report's sketch draws the trailing edges 4 in (102 mm) apart.
  That gives 0.9 to 1.7 calibers, and 1.2 to 1.7 near 0°
  ([the measurement](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hagerty-tunnel-lift.md#5-two-fin-sets-in-line),
  [the stations](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hagerty-full-paper.md)).
  In that arithmetic each 25.4 mm (1 in) between the sets adds 0.13 to 0.28 calibers.

  A wider gap can move it further. Take an invented stack with the same fins on both stages. Its
  gap from the upper set's trailing edges to the lower set's leading edges is 5.9 calibers. Grigsby measured fin sets in line in another tunnel at Mach 1.62 (NACA
  RM L51J15, 1952). His measured shares put that stack's center of pressure 1.2 to 4.0 calibers
  forward. That can leave a stack the sum calls stable by 1 to 2 calibers neutral or unstable
  ([the downwash note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/tandem-fin-downwash.md)). Nothing
  measures a tube fin set in another's downwash: tube fins count by analogy. No other subsonic
  measurement of two equal fin sets in line that gives a whole model's normal force was found. This
  page uses none between Mach 0.09 and 1.62. So on such a
  design the margin may read high by a caliber or more, perhaps several. A margin of 1 to 2
  calibers may be none. The range safety officer and the safety code decide whether it flies.

- HPR Sim takes the fins' lift with none carried over onto the body. On 39 of 42 configurations
  of OpenRocket's examples, adding that carryover would raise the margin, so leaving it out is the
  safe side. The carryover acts on the body beside a fin set's root, from its leading edge to about
  halfway back along it. On a fin with no taper, or whose leading edge isn't swept, it sits at the
  front on long, low strakes and near Mach 1. Lift added ahead of the center of pressure moves it
  forward. So where the rocket's center of pressure, at some speed it reaches, sits aft of that
  leading edge or of the fin set's own center of pressure, the set's carryover can lower the margin.
  The flight then warns of
  [#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020) on that fin set. Lift behind
  a fin set puts the center of pressure there: main fins behind canards, a booster's fins behind a
  sustainer's (the warning names the sustainer's), a flare or a widening tail. So can fins large
  against the body. The warning is per set, and the other fins' own carryover can outweigh
  it, so the margin may still read low where it warns. On the *Base drag hack* example, whose tail
  widens behind its fins, the carryover would lower the margin by 0.015 calibers acting at the
  fins' center of pressure, and by 0.054 calibers acting a quarter of the way back along their
  root chord
  ([the note](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/fin-body-interference.md#5-what-adding-it-would-move)).
  That is this project's own arithmetic, a sample and not a bound. The warning's own point, the
  root's leading edge, is further forward than either. The note doesn't work the margin out
  there, so by how much more it would fall is unknown. A fin set whose root runs past the aft end
  of the body it sits on warns too.

  On seeing [#1020, the fins' carryover](https://github.com/nrdptel/fusionspace-eridanus/issues/1020), read the printed margin as possibly high.
  Neither HPR Sim nor OpenRocket 24.12 counts the carryover, and no program this project
  compares with is known to. So keep the margin comfortably above your limit. On a stack whose
  sustainer's fins warn, HPR Sim can't say whether the booster's carryover outweighs theirs: it
  doesn't sum the sets. So the stack's margin may read high or low there; leave room for the
  high side.
- Faster than sound, past the speed where the body's supersonic method takes over (Mach 1.2 or
  later), a flight warns of [#680](https://github.com/nrdptel/fusionspace-eridanus/issues/680) for a conical [flare](glossary.md#flare), such as a
  two-stage rocket's interstage, and of [#681](https://github.com/nrdptel/fusionspace-eridanus/issues/681) for a boattail or a blunt nose tip, such as
  a von Kármán nose's (a [Haack series](glossary.md#haack-series), whose tip is blunt though it
  looks pointed). Each warning gives the measurements behind its part, few for both
  ([evidence rows G28](evidence.md#g28) and [G29](evidence.md#g29)), and says the margin may read
  high or low. Both bear on the margin in flight past that speed; the
  margin at Mach 0 is untouched.
  - [#680, a flare faster than sound](https://github.com/nrdptel/fusionspace-eridanus/issues/680): on the one measured flare, HPR Sim's normal-force
    slope reads 1.9% low to 13.4% high from Mach 1.9 to 2.96, and 51.5% and 50.4% high at 3.95
    and 4.63. Its center of pressure is within 0.05 calibers through Mach 2.96 and within about
    0.09 at 3.95.
  - [#681, a boattail or blunt tip faster than sound](https://github.com/nrdptel/fusionspace-eridanus/issues/681): a boattail takes Washington and
    Pettis's measured increment, within about 15% for the conical boattails of 4° to 9.5° it was
    measured on. One steeper than 16° takes the 16° reading, worth 0.67 to 1.35 calibers of
    center of pressure on one finless test body's 30° boattail. A blunt tip's
    [Newtonian cap](glossary.md#newtonian-cap) reads the body 1.2% low to 32.1% high on one
    sphere-cone, and 37.2% high at Mach 1.5 on the nose of the Arcas Robin, a sounding rocket
    measured in a NASA wind tunnel.

  On seeing either, leave room both ways near a limit that matters past Mach 1.2, and compare the
  margin there with another program's.

  A flare can also take the whole body off the supersonic method: one that isn't conical, or one
  with a boattail or a second flare behind it. That warns of its own issue past Mach 1.2. On the
  flared test rockets the code checks, it puts the center of pressure aft, so the flight margin
  reads high. With a slight boattail or second flare behind the flare it does so at every fin size
  tried, and without fins. On a 2° flare with fins 0.4 calibers in span, that move is 1.67 calibers at
  Mach 4 and zero angle of attack. HPR Sim takes its margins at that angle. Smaller fins move it
  further. A flare that isn't conical was tried with full-size fins only. A deep boattail behind the
  flare, and a flare behind a boattail, aren't sized. The static margin, taken at Mach 0, doesn't change ([#2127, a flare the
  method doesn't take](https://github.com/nrdptel/fusionspace-eridanus/issues/2127)).

  Any other body shape the method has no rule for takes the body off it too, such as a widening
  transition in place of a nose cone. It warns past Mach 1.2 too ([#2169, a shape the method has no rule
  for](https://github.com/nrdptel/fusionspace-eridanus/issues/2169)). On test rockets led by such a
  transition, the center of pressure moves aft with fins 0.56 and 1.11 calibers in span. The most is
  0.78 calibers at zero angle of attack, with the larger fins at Mach 4, the fastest tried. Without
  fins, on a pointed one, it moves forward at Mach 3. This size and the flare's are against the
  method itself, not a tunnel or a flight.

  Where the #2127 warning prints, don't rely on the flight margin past Mach 1.2: it probably reads too
  high. `hpr sim` also uses that margin to call a rocket unstable, so a rocket that is unstable at its
  flight speed may not be called unstable. If the flare sits behind a boattail, or has a deep boattail
  behind it, the margin can be off either way. Where the #2169 warning prints, it can also be off either way. On a leading transition
  with fins 0.56 or 1.11 calibers in span, it reads too high.
- A flight on a normal-force table of your own, flown through the Rust library's
  `FlightBuilder::normal_force_table`, drops HPR Sim's own normal-force warnings,
  [#1020](https://github.com/nrdptel/fusionspace-eridanus/issues/1020), [#680](https://github.com/nrdptel/fusionspace-eridanus/issues/680) and [#681](https://github.com/nrdptel/fusionspace-eridanus/issues/681) among them. It warns of [#672](https://github.com/nrdptel/fusionspace-eridanus/issues/672) in their place: one real RASAero II export has
  been flown, to Mach 0.75
  ([evidence row G19](evidence.md#g19); [the stability warnings](VALIDATION.md#the-stability-warnings)).
- On 35 flights of 11 private designs, HPR Sim's margin runs from 0.0166 calibers below
  OpenRocket's to 0.1108 above. Four designs read 0.0350 to 0.1108 calibers more stable in HPR Sim
  than in OpenRocket
  ([the private designs](format/ork.md#the-simulators-flights-of-the-private-designs)). None of
  the four has a measured cause yet. Two have no traced cause
  ([#172](https://github.com/nrdptel/fusionspace-eridanus/issues/172)). The other two have leads,
  one of them in [#186](https://github.com/nrdptel/fusionspace-eridanus/issues/186).

  A fifth, launched from a tilted rod, reads 0.0125 to 0.0366 calibers above
  OpenRocket's, most of it traced to the tilt.
  Reading more stable is the flattering side, so leave room for it near any limit.
- From Mach 0.6, HPR Sim's flight margin may read high, the flattering side. On one of NASA's two
  wind-tunnel models, its center of pressure sat 0.12 calibers aft of the tunnel's at Mach 0.6 and
  0.91 at 0.8. The warning `hpr sim` prints for it,
  [#1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290), rounds these outward, to
  0.11 to 0.92. Fitted on the tunnel's plotted points instead, the miss at Mach 0.8 depends on the
  angles. It's 0.87 calibers over −2° to 2° and about 0.08 over −3° to 4°. The tunnel has no
  slower point, so below Mach 0.6 the error is unmeasured.

  Past Mach 0.8 it can sit further aft. At Mach 0.9 it sat 0.67 to 1.35 calibers aft on both
  models, as the warning for
  [#1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198) says.
  Between Mach 0.8 and 1.2 it is up to 2.36 calibers behind NASA's wind-tunnel data
  ([Known gaps](accuracy.md#known-gaps)). Between those speeds, wherever it misses by more than
  half a caliber, it sits behind.

  So between Mach 0.8 and 1.2 the flight margin reads high
  ([Stability in flight](stability-in-flight.md#against-a-wind-tunnel) shows it against the
  tunnel). The static margin is computed at Mach 0, so it says nothing about the rocket's
  stability at those speeds. Use the transonic guidance [above](#compare-with-published-guidance).

### The warning on a two-stage design

The guide rocket with a booster added shows the warning: find its `issue #730` line among the
others. Its booster is a 0.40 m (15.7 in) tube of the same diameter, on an AeroTech H170M. A copy
of the sustainer's fins sits at its aft end. The sustainer's Cesaroni 141G78-15A lights as the
booster burns out, and the two part there. The fin sets' trailing edges are 0.40 m (15.7 in)
apart, about 6 calibers, twice the tunnel model's 3. The design is invented for this page, to show
the warning, not to fly. By the arithmetic above, its margin of 1.86 calibers off the rail may be
none.

<!-- cli: example `hpr sim validation/fixtures/ork/guides/two-stage.hpr`; written by `cargo xtask cli`; do not edit -->

```text,wrap
$ hpr sim validation/fixtures/ork/guides/two-stage.hpr
Two-stage guide rocket (two-stage.hpr)
configuration 1 of 1: [141G78-15A; H170M]
a simulated flight, not a measurement

static margin         1.77 calibers on the pad, 1.86 calibers off the rail; least in flight 1.86 calibers, at 0.15 s, before apogee
CG and CP             1.061 m (41.8 in) and 1.184 m (46.6 in) aft of the nose tip, off the rail; the CG from the parts as the file draws them
apogee                1320.6 m (4333 ft) above the site at 13.31 s
apogee, 50% range     1235.4 to 1407.2 m (4053 to 4617 ft); such a range held the logged apogee on 18 of 60 flights
apogee, 90% range     1146.7 to 1577.0 m (3762 to 5174 ft); such a range held the logged apogee on 50 of 60 flights
rail exit speed       21.5 m/s (70 ft/s)
delay                 apogee 9.32 s after burnout, timed from the thrust curve's last point, not NFPA 1125's burn end (#1813), with the charges held; 141G78-15A's delay is 10 s
vertical descent      4.4 m/s (15 ft/s) at landing under `Parachute`

motor: 1 × 141G78-15A (from the bundled catalog, as of October 28, 2026) in `Motor mount tube`, lit 0 s after the motor in `Booster motor mount` burns out
motor: 1 × H170M (from the bundled catalog, as of October 28, 2026) in `Booster motor mount`, lit at launch
recovery: `Parachute` at the ejection charge, 0.520 m² of drag area, opened at 13.99 s
recovery: `Booster, tumbling` on part 1 at the separation, 0.030 m² of drag area, opened at 2.14 s
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of vertical rail above its aft end, in calm air
note: the stack comes apart under power at 2.138 s: part 1, `Booster`, drops away, and the sustainer, part 0, flies on. Part 1 flies as a point with only its devices' drag, tumbling side-on from the split until a device of its own opens. A real booster flies nose-first for a while, so its peak and landing are rough, likely too low and too close to the pad. Its landing is not pinned on a map
note: each of the file's devices opens fully at its event, its part's own (a part's apogee is its own). It opens with the file's drag coefficient or OpenRocket's own. Once one opens, its part descends as a point under the open devices' drag alone
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the apogee's ranges scatter each stage's mass and each mount's motor on its own. An error they share, such as the same finish left out of every stage or motors of one lot, moves the apogee further than errors that partly cancel, so these ranges may be too narrow
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
warning: apogee's ranges, issue #1814: the counts of logged flights such a range held treat the 60 flights as independent, but flights of one design or one owner share their errors, so how often such a range holds is known less closely than the count reads. For the 90% range's 50 of 60, the 95% bounds of 71.47% to 91.71% widen to 65.2% to 94.4% if the flights count as 30 independent ones
warning: apogee's ranges, issue #1815: the motors' burn time is scattered by 9.2%, the low end of the 9.2% to 13.0% a flown motor's burn time can differ from its file's by, so the ranges may read a little narrow; the apogee moves little with burn time at a fixed impulse, so they would widen only a little
warning: apogee's ranges, issue #1878: the mass without motors is scattered by 10.75%, from the quartiles of 24 rockets' design-file and as-built masses. A re-check of 23 gives 10.4% the same way, but a standard deviation of 13.6%. Of the masses drawn, 90% lie within 17.7% of the file's, but only 18 of the 23 rockets did, and 4 of the other 5 were heavier. So on this count the ranges may read narrow, mostly at the low edge
warning: drag, issue #68: base drag reads high from Mach 0.6 to 1.2 (0.225 against a measured 0.156 at Mach 0.9). Against bases measured near zero angle of attack with no support behind them, the rule reads 0.024 to 0.101 high on the base area from Mach 0.6 to 0.9 (#1812). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.69 at 3.6 s
warning: drag, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. This flight reaches Mach 0.69 at 3.6 s
warning: drag, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high, by 0.024 at Mach 0.71 and 0.035 at 0.82 on a full-scale base, and by up to 0.101 on others up to Mach 0.9 (#68). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.69 at 3.6 s
warning: drag, issue #179: a booster dropped at a separation flies on as a point with only its devices' drag. A real one first coasts nose-first on its airframe's drag. As HPR Sim tumbles a design file's booster side-on from the split, its peak and drift likely read short. For a booster with nothing open at the split, see #354
warning: flight, issue #666: a booster, middle or parallel stage dropped at a separation flies on as a point, a mass under its own devices' drag alone. No log of a dropped part's flight has checked that flight. So its peak, its descent rate, and where and when it lands may each read high or low. #179 says which way its airframe's drag likely leans
warning: flight, issue #1813: a motor's ejection delay is timed from its thrust curve's last point. NFPA 1125 §7.8.4, and the certifiers with it, start it where the thrust falls below 5% of its peak. On this flight's motor that point comes 0.035 s before the curve's last. On the 924 catalog motors' curves the last point comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires that much late, and the optimum delay reads that much short. Where the charge fires near or before apogee, the deployment speed reads low, the side that flatters; well after it, high
warning: drag, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: flight, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee and top speed then read low, the side that flatters a waiver. The flutter margin reads high. From below it the rail-exit speed reads high, the side that flatters. The apogee and top speed read high, the safe side for a waiver, if the motor burns out below the stand's height, and either way if not
warning: stability, issue #730: a fin set behind another, as a booster's behind a sustainer's, takes its normal force as if alone, though it flies in the other's downwash. On a two-stage tunnel model at low speed, summing so gave the rocket a normal-force slope of 36.6 per radian against 14.8 to 19.2 measured. On the model's fin stations, that puts the center of pressure 1.0 to 2.0 calibers forward of the summed one. So the margin may read high by as much or more
warning: stability, issue #1020: HPR Sim takes a fin set's lift with none carried over onto the body. On 39 of the 42 configurations of OpenRocket's examples checked, that reads the margin low, the safe side. Lift behind the fins, or fins large against the body, can put the rocket's center of pressure aft of where a fin set's carryover acts. Adding the carryover then moves it forward. OpenRocket's Base drag hack example has a tail that widens behind its fins. There, acting at the fins' center of pressure, it lowers the margin 0.015 calibers; acting a quarter of the way back along their root chord, 0.054. That is this project's own arithmetic on one example, a sample and not a bound. A fin set whose root runs past its body's end, as that example's do, warns too. So the margin may read high. This flight reaches Mach 0.69 at 3.6 s
warning: stability, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: stability, issue #1290: on one of two wind-tunnel models, the center of pressure sat 0.11 to 0.92 calibers aft of the tunnel's at Mach 0.6 and 0.8, as the report's curve reads; fitted over −3° to 4°, about 0.08 at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 0.69 at 3.6 s
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift at apogee reads too near nominal: by 14 m to 76 m for a typical build and 56 m to 262 m at the limit, on two invented rockets off a vertical rail in calm air. That flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high for a typical build and 1.2% to 1.8% at the limit, the safe side for a waiver
warning: flight, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05, but for three points near Mach 0.7 to 0.8, which DRDC puts down to possible fin damage. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. DRDC's 2000 range fits of the Basic Finner go the other way: HPR Sim reads 40% and 46% above them near Mach 0.64 and 0.77. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.69 at 3.6 s
warning: flight, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.69 at 3.6 s
help: issues: https://github.com/nrdptel/fusionspace-eridanus/issues/<number>

event                   time                 height                    speed
liftoff               0.00 s      0.5 m      (2 ft)     0.0 m/s     (0 ft/s)
rail exit             0.15 s      2.0 m      (7 ft)    21.5 m/s    (70 ft/s)
ignition              2.14 s    290.6 m    (954 ft)   187.2 m/s   (614 ft/s)
separation            2.14 s    290.6 m    (954 ft)   187.2 m/s   (614 ft/s)
burnout               3.99 s    696.8 m   (2286 ft)   223.4 m/s   (733 ft/s)
apogee               13.31 s   1320.6 m   (4333 ft)     0.1 m/s     (0 ft/s)
charge               13.99 s   1318.3 m   (4325 ft)     6.7 m/s    (22 ft/s)
deployment           13.99 s   1318.3 m   (4325 ft)     6.7 m/s    (22 ft/s), airspeed 6.7 m/s (22 ft/s)
ground hit          306.18 s      0.0 m      (0 ft)     4.4 m/s    (15 ft/s)
(heights are the center of gravity's above the site; speeds are over the ground, and a deployment's
airspeed through the air)

top speed             233.1 m/s (765 ft/s) at 3.59 s
top Mach number       0.690
landing               1.1 m (4 ft) from the pad at 306.18 s, at 4.4 m/s (15 ft/s)
landing, part 1       0.0 m (0 ft) from the pad at 30.79 s, at 13.1 m/s (43 ft/s): rough, as it flew as a point with only its devices' drag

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
