# A tour of HPR Sim

Fly a design file from HPR Sim's command line and Python, read the output, scatter the inputs, and
see how it did on real flights.

This tour is for a flier who has HPR Sim installed, or is deciding whether to install it. They
want to see in a few minutes what HPR Sim does with a design file. The tour shows what it prints,
how to read it, how to fly it from Python, and how far it has been from real flights. It flies the
small rocket the how-to guides use, then turns to a public flight that left a log. Each step links to
the page that covers it in full.

[HPR Sim](the-simulator.md) says what the simulator is and how to install it.

> **How far to trust it.** A test reads every number in this tour's text from a committed report.
> CI reruns its commands and its Python examples, and redraws its pictures from what they print.
> The guide rocket's flights are simulations, not measurements: it has no flight log.
>
> The tour ends on a public flight. It's one of 12 public logged flights, where HPR
> Sim's apogee missed by 8.8% on average without signs ([report][real-report]). Those flights check
> apogee alone. The tour gives ranges, not verdicts. The safety code and the range safety officer
> (the RSO) decide whether a rocket flies.

## Fly a design file

**`hpr sim` flies a design file from the launch rail to the ground and prints what happened.**
The tour's rocket is
[`validation/fixtures/ork/guides/level-1.ork`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/fixtures/ork/guides/level-1.ork),
a small rocket saved by OpenRocket with two motors to choose from.

Run the commands from a copy of the repository
(`git clone https://github.com/nrdptel/fusionspace-eridanus`). Or download the file from its page,
and put its path in place of the one shown. Its motors are in the catalog built into HPR Sim, so
it flies with no network. The picture shows the run as a terminal shows it, with four parts
marked:

![What `hpr sim` prints for the guide rocket, as a terminal shows it, with balloons A to D at the configuration line, the summary, the warnings and the table of events.](images/tour-sim.svg)

- **A, the configuration.** A design file can hold several motor configurations. With none
  named, `hpr sim` flies the file's default and says how to fly the others with `--config`.
- **B, the summary.** It gives the static margin in [calibers](glossary.md#caliber), the balance
  point ([CG](glossary.md#center-of-gravity-cg)) and the
  [center of pressure](glossary.md#center-of-pressure-cp), and the [apogee](glossary.md#apogee).
  Two lines under the apogee give its ranges: the heights it fell between in half, and in nine
  tenths, of the flights `hpr sim` flew again with the inputs scattered. Each ends with the count
  of logged flights such a range held ([the apogee's ranges](cli.md#the-apogees-ranges)).
  Then come the speed off the rail, the motor's delay against the time to apogee, and the descent
  rate. The line under the configuration says what the summary's numbers are: a simulated
  flight, not a measurement.
- **C, the warnings.** Each names a known gap in HPR Sim's models that bears on this flight. It
  also names the issue that tracks the gap, and which way the gap pushes the numbers. Here most
  say the drag may read high. If it does, the apogee reads low, the side that flatters a field's
  ceiling ([Trusting a simulation](trusting-a-simulation.md#which-miss-flatters)). Some name the
  other side too, and [#1019](https://github.com/nrdptel/fusionspace-eridanus/issues/1019) says the
  top Mach number may read low.
- **D, the events.** Liftoff, rail exit, burnout, apogee, the charge, the parachute's deployment
  and the ground hit, each with its time, height and speed.

The lines between B and C say what was flown: the motor, the recovery, and the launch. With no site
given, as here, that's a default: sea level on the equator, a vertical rail and calm air.

The same run as text, to copy or search:

<!-- cli: example `hpr sim validation/fixtures/ork/guides/level-1.ork` -->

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

[Fly your .ork](fly-your-ork.md) covers choosing the configuration, the site, the rail and the
wind. It also covers saving the flight to plot or to open in a spreadsheet.

## Scatter its inputs

**`hpr mc` flies the same file many times ([Monte Carlo](glossary.md#monte-carlo)), each flight's inputs drawn afresh, and prints how far
the apogee and the landing spread.** A design file's masses, its drag and its motor are each a
little off from the real rocket's. The command takes each scatter as one standard deviation, as a
share of the value. Here they're `--mass-sd 0.02` for the mass, `--drag-sd 0.05` for the drag
and `--impulse-sd 0.03` for the motor's impulse. `--seed 2026` makes the draws the same on every
run.

![What `hpr mc` prints for the guide rocket, as a terminal shows it, with balloons A to C at the table of spreads, the landing ellipse and the note on how far to trust it.](images/tour-mc.svg)

- **A, the spreads.** A column for each figure, the apogee first, its units under its name. Down
  each one: the nominal flight, then the runs' mean, their standard deviation, and their
  [percentiles](glossary.md#percentile). Most runs fell between the `5%` and `95%` rows.
- **B, the landing ellipses.** Each is drawn to hold its share of the landings if they
  scattered as a [normal spread](glossary.md#normal-distribution). The `flights inside` column
  counts how many did. The next-flight ellipse is the one to set against a field's edges
  ([landing ellipse](glossary.md#landing-ellipse)).

  In calm air, as here, the landings bunch within about a meter of the pad, not as a normal spread.
  So the counts and the shares differ. A wind (`--wind`) spreads them out. The last line under
  them says that two of the flights fell for more than a second before the parachute opened, so
  the ellipses are marked *not a prediction* ([the marks](cli.md#scattering-a-flight)).
- **C, how far to trust it.** The spread comes from the scatter the command was
  told to apply, not from errors in the models, which move every run together. This note gives
  the miss on real flights, which the spread leaves out.

The same run as text:

<!-- cli: example `hpr mc validation/fixtures/ork/guides/level-1.ork --runs 200 --seed 2026 --mass-sd 0.02 --drag-sd 0.05 --impulse-sd 0.03` -->

```text,wrap
$ hpr mc validation/fixtures/ork/guides/level-1.ork --runs 200 --seed 2026 --mass-sd 0.02 --drag-sd 0.05 --impulse-sd 0.03
Level 1 guide rocket (level-1.ork)
configuration 1 of 2: [H170M-10]
help: --config flies the others, by number or name: 2 [I175WS-9]

200 simulated flights, seed 2026: 0 failed, up to 1.5% of flights at 95%
                apogee  landing distance  opening shock  opening airspeed
            m AGL (ft)            m (ft)       m/s² (g)        m/s (ft/s)
nominal  1065.1 (3494)           0.7 (2)     11.6 (1.2)          5.1 (17)
mean     1072.4 (3519)           0.7 (2)     15.2 (1.6)          4.7 (16)
std dev    41.5  (136)           0.0 (0)      8.7 (0.9)          2.4  (8)
5%       1006.2 (3301)           0.7 (2)      9.8 (1.0)          0.8  (3)
median   1072.8 (3520)           0.7 (2)      9.8 (1.0)          4.7 (16)
95%      1137.3 (3731)           0.8 (3)     34.7 (3.6)          8.8 (29)
95/95 upper bounds (at least 95% of flights below, at 95% confidence; a flight that gave no
value counts above): apogee 1155.2 m (3790 ft); landing distance 0.9 m (3 ft); the landing
distance is not a prediction, as 2 of 200 flights had no recovery device open soon after apogee

static margin; the CG from the parts as the file draws them
         on the pad  off the rail  least in flight
           calibers      calibers         calibers
nominal        1.63          1.69             1.69
mean           1.63          1.69             1.69
std dev        0.05          0.05             0.05
5%             1.55          1.61             1.61
median         1.63          1.69             1.69
95%            1.70          1.77             1.77
95/95 lower bounds, calibers (at least 95% of flights above, at 95% confidence; a flight without
one counted below): on the pad 1.52; off the rail 1.59; least in flight 1.59

200 of 200 flights landed, centered 0.7 m (2 ft) west and 0.0 m (0 ft) north of the pad
0 didn't land, up to 1.5% of flights at 95%
landing ellipse                   semi-major            semi-minor  heading    flights inside
50%                             0.0 m (0 ft)          0.0 m (0 ft)   090° T   74.5% (≥ 68.4%)
95%                             0.1 m (0 ft)          0.0 m (0 ft)   090° T   98.0% (≥ 95.4%)
95%, the next flight            0.1 m (0 ft)          0.0 m (0 ft)   090° T   98.5% (≥ 95.4%)
(≥ …) is a lower bound on the share of all the flights this scatter could give, at about 95%,
each landing judged by the ellipse of the others, a failed flight counted outside
the ellipses are not a prediction, as 2 of 200 flights had no recovery device open soon after
apogee

motor: 1 × H170M (from the bundled catalog, as of October 28, 2026) in `Motor mount tube`, lit at launch
launched at 0.00000° N, 0.00000° E, 0 m (0 ft) above sea level, from 1.5 m (4.9 ft) of vertical rail above its aft end, in calm air
scattered, one standard deviation each: --mass-sd 0.02, --drag-sd 0.05, --impulse-sd 0.03
note: the file's 1 recovery device flies as OpenRocket flies it. Each opens fully at its event, with the file's drag coefficient or OpenRocket's own. Once one opens, the rocket descends as a point under the open devices' drag alone
note: the static margin takes the motor's center of mass at its mid-length, full or spent, as only its catalog data are known. A parts model of commercial motors puts it aft on most (no measured center of mass turned up), so the margin on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to 98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs
note: the fins are not checked for flutter: no flutter margin is given, and a flight's top speed may be past what they can take. How to check: https://hpr.fusionspace.co/when-fins-flutter.html
no flight raised these flags; each could still be up to 1.5% of flights at 95%: a margin below
zero under power; a pitching moment that turns it away under power, with no margin; faster than
any public flight HPR Sim has been checked against; above 15° angle of attack after the rail;
past Mach 2.5, the core band's top; past Mach 3.5, the envelope's top
warning: drag of the nominal flight and 200 of 200 scattered, issue #67: a cone-like nose's or shoulder's pressure drag reads high from Mach 0.7 (about twice a measured cone's at Mach 0.85, still +15% at 1.5). On MIL-HDBK-762's 3:1 tangent ogive HPR Sim gives 0.006 at Mach 0.7, where the handbook has 0. HPR Sim's nose drag is about 9 times the handbook's 0.007 at Mach 0.9, 3 times its value at Mach 1 and twice at 1.1 (#1828). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.84 at 1.7 s
warning: drag of the nominal flight and 200 of 200 scattered, issue #68: base drag reads high from Mach 0.6 to 1.2 (0.225 against a measured 0.156 at Mach 0.9). Against bases measured near zero angle of attack with no support behind them, the rule reads 0.024 to 0.101 high on the base area from Mach 0.6 to 0.9 (#1812). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. On Hart's measured free flight of a fin-stabilized body, HPR Sim's formulas worked by hand read the whole drag 19% to 38% high from Mach 0.8 to 1.2. It peaks at Mach 1.08, not 1.04 to 1.05 (#635). What that does to a real flight's apogee is not yet sized (#709). This flight reaches Mach 0.84 at 1.7 s
warning: drag of the nominal flight and 200 of 200 scattered, issue #858: a fin's edges take Niskanen's rules, which two-dimensional tests put off both ways (#614 sizes them against real flights). A square leading edge takes 0.85 of the stagnation pressure where tests measure about 0.4 to 0.75, and a round or airfoil one reads high near Mach 0.8. Where the drag reads high, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A square trailing edge takes 0.13 to 0.20 where tests measure 0.30 to 0.35, and no measurement backs a rounded one's half of that. Where the drag reads low, the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag of the nominal flight and 200 of 200 scattered, issue #69: the fin-body junction's drag is left out. Below Mach 0.8 it is small and favorable on thin fins, up to 5.7% of the drag. So leaving it out reads high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. The fins' friction is taken on the rocket's length; on their own chord it would be higher, 0.0045 against 0.0028 on a tunnel model (#484). So their drag may read low: the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Near Mach 1 and above, the drag a tunnel model's fins added measured about twice what the fins alone give, so the drag there reads low too. This flight reaches Mach 0.84 at 1.7 s
warning: drag of the nominal flight and 200 of 200 scattered, issue #18: skin friction is taken as fully turbulent; on a smooth surface a laminar run near the nose lowers it, by 3.6% on RocketPy's Calisto at Mach 0.3. The default finish, 20 µm, takes the fully rough friction above about 57 m/s on a 1 m rocket (#585). Most painted, gel-coated or sanded hobby finishes come to 0.1 to 14 µm of sand-grain roughness, which would raise the apogee roughly 3% to 8% on six probes. If this surface is that smooth, the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. A bare print's layer ridges can be rougher than its finish, so its friction reads low (#782): the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low
warning: drag of the nominal flight and 200 of 200 scattered, issue #913: below Mach 1, base drag takes Fleeman's rule, 0.12 + 0.13M². From Mach 0.06 to 0.30 it reads 0.017 to 0.040 low against four tests of flat bases held without a rear sting (a rear sting lowers the base drag measured). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Past Mach 0.5 it reads high, by 0.024 at Mach 0.71 and 0.035 at 0.82 on a full-scale base, and by up to 0.101 on others up to Mach 0.9 (#68). So the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. While a motor burns, its case's area comes off the base first. Tests with a jet near Mach 0.6 to 1.0 put the base drag left 0.11 to 0.21 low on a minimum-diameter rocket (#633). So the apogee and top speed read high, and where a fixed delay fires soon after apogee the deployment speed reads low. Two rockets flown with their motors burning measured a base thrust from Mach 0.8 to 1.8 (#667). So while a motor burns it may read high: the apogee, top speed and drift read low, and the flutter margin and largest dynamic pressure look better than they are. This flight reaches Mach 0.84 at 1.7 s
warning: flight of the nominal flight and 200 of 200 scattered, issue #1813: a motor's ejection delay is timed from its thrust curve's last point. NFPA 1125 §7.8.4, and the certifiers with it, start it where the thrust falls below 5% of its peak. On this flight's motor that point comes 0.22 s before the curve's last. On the 924 catalog motors' curves the last point comes a median 0.067 s later, up to 3.65 s. So a charge on the delay fires that much late, and the optimum delay reads that much short. Where the charge fires near or before apogee, the deployment speed reads low, the side that flatters; well after it, high
warning: drag of the nominal flight and 200 of 200 scattered, issue #741: a parachute flies one drag coefficient at every speed, where a real canopy's changes with its speed and its lines. Against the 0.75 to 0.80 of Knacke's table, his 45 in flat circular canopies read 0.83 to 0.97 at a main's 15 to 22 ft/s. On lines about as long as the canopy is wide, a main then falls slower than flown, so its descent time and drift read short. On lines 0.6 as long, at 20 to 22 ft/s, it falls faster, so its landing energy reads low. From 30 ft/s, as a drogue falls, solid flat and conical canopies read about 0.75 to 0.90, so a drogue's figure may err either way
warning: drag of the nominal flight and 200 of 200 scattered, issue #756: under an open device the descent leaves out the airframe's own drag. So the fall reads fast: the landing speed reads high, the safe side, and the descent time and a wind's drift read short, most under a small device such as a drogue. Logged descents have not yet sized it
warning: drag of the nominal flight and 200 of 200 scattered, issue #1038: the opening shock is flown with a device's whole drag area at once, the default, or growing over a filling time. No measured hobby opening checks either. Six public 500 Hz logs of hobby mains each give one airframe section's peak deceleration. As a mean over 50 ms it ran 0.49 to 2.65 times the opening-at-once figure, above it on four. On those four the opening shock reads low, the side that flatters a harness and its hardware. Two load-cell flights of one 72 in (1.83 m) main measured only 0.29 and 0.43 times that figure, so there it reads high. Don't size recovery hardware from it
warning: flight of the nominal flight and 200 of 200 scattered, issue #1264: a motor's thrust is flown as its curve was measured, at every air pressure, since no nozzle exit or no test-stand pressure is given, and motor files carry neither. In thinner air than at its test stand a motor pushes harder, by the drop in pressure times its exit area. From a site above that stand the apogee and top speed then read low, the side that flatters a waiver. The flutter margin reads high. From below it the rail-exit speed reads high, the side that flatters. The apogee and top speed read high, the safe side for a waiver, if the motor burns out below the stand's height, and either way if not
warning: stability of the nominal flight and 200 of 200 scattered, issue #172: the static margin read up to 0.1108 calibers above OpenRocket's on four private designs, cause unknown; this flight's may read high by as much
warning: stability of the nominal flight and 200 of 200 scattered, issue #1290: on one of two wind-tunnel models, the center of pressure sat 0.11 to 0.92 calibers aft of the tunnel's at Mach 0.6 and 0.8, as the report's curve reads; fitted over −3° to 4°, about 0.08 at 0.8. So from Mach 0.6 the flight margin may read high. This flight reaches Mach 0.84 at 1.7 s
warning: stability of the nominal flight and 194 of 200 scattered, up to 98.7% at 95%, issue #1198: the center of pressure sat 0.67 to 1.35 calibers aft of a wind tunnel's on two models at Mach 0.9, so past Mach 0.8 the flight margin may read high. Three comparisons that would size this are not yet made in full, and a fourth gap is read by eye only. NASA's four-fin body (#618) and Allen 2001's fin pairs (#710) were measured in a tunnel from Mach 0.6 past Mach 1. HPR Sim is not yet scored against either. The Basic Finner is not scored from Mach 0.78 to 1. At Mach 1.08, just past it, HPR Sim's center of pressure sits forward of the measured one, the safe side (#619). On one fin planform, read by eye, the fins' lift rises faster from Mach 0.8 to 1 than in NACA TN 3671 and DATCOM (#1346). This flight reaches Mach 0.84 at 1.7 s
warning: flight of the nominal flight and 200 of 200 scattered, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at
warning: flight of the nominal flight and 200 of 200 scattered, issue #2134: a built rocket's center of gravity sits a little off its axis, which no design file holds, and HPR Sim flies it on the axis. A research note infers 0.5 mm to 0.75 mm for a typical build, and 1.8 mm to 3.1 mm with every tolerance at its limit. No hobby offset is published, so these are assumed figures. In boost the offset turns the path as a thrust offset does, 2.0° to 4.4° per mm by burnout. So the drift at apogee reads too near nominal: by 14 m to 76 m for a typical build and 56 m to 262 m at the limit, on two invented rockets off a vertical rail in calm air. That flatters a range or a safety area. The mean apogee reads 0.07% to 0.13% high for a typical build and 1.2% to 1.8% at the limit, the safe side for a waiver
warning: flight of the nominal flight and 200 of 200 scattered, issue #2137: HPR Sim's pitch damping slows the rocket's swing about its path. It reads low against finned test bodies: 4% to 30% below Mach 0.97 on the wire and INCAS sets. On the Air Force Finner it reads 3% to 56% low, worst near Mach 1.05, but for three points near Mach 0.7 to 0.8, which DRDC puts down to possible fin damage. So a swing after a gust or the rail dies out slower than it would, the side that doesn't flatter its steadiness. DRDC's 2000 range fits of the Basic Finner go the other way: HPR Sim reads 40% and 46% above them near Mach 0.64 and 0.77. No committed comparison scores those sets yet, and how far the path and drift move isn't sized. This flight reaches Mach 0.84 at 1.7 s
warning: flight of the nominal flight and 200 of 200 scattered, issue #1521: the rotational equations take the launch frame as inertial, so the Earth's rate turns the flight only through the Coriolis force on its center of gravity. Where the air barely turns the rocket, its attitude relative to the ground may drift by about the Earth's rate, 0.0042°/s, and a tumbling body's rates by more. On NASA's tumbling brick, in no air, they differed by up to 0.016°/s in 30 s. No apogee, landing point or stability figure is known to move, and which way any would isn't known
warning: flight of the nominal flight and 200 of 200 scattered, issue #1019: the top Mach number read below RocketPy's on 8 of the 9 flights both fly on the same inputs, by up to 0.235%, while their top speeds agreed within 0.052%. The cause is not found, so this flight's may read low by as much or more. A flight just under a Mach number where a warning starts or turns, or where a validated band of speed ends, may be past it. This flight reaches Mach 0.84 at 1.7 s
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

[Monte Carlo dispersion](monte-carlo.md) covers the other scatters, the wind among them, and what
each statistic means. That page's example is the library's own program, which prints its
statistics as columns, the other way up from `hpr mc`.

## The same flight from Python

**The `fusionspace-hpr` package flies the same file from Python and hands the flight back as
numbers and [NumPy](https://numpy.org/) arrays.** Use them in a notebook, a plot or a script of
your own. `pip install fusionspace-hpr` installs it ([Python](python.md#install-it) covers the
rest).

This flies the guide rocket with its parachute, from the launch `hpr sim` used above. That's sea
level on the equator, a vertical rail of the same length, and calm air. Save it as `tour.py` and
run `python tour.py` from the root of a copy of the repository. Or put the downloaded file's path
in place of the one shown:

<!-- python: example -->

```python
from fusionspace import hpr

rocket = hpr.Rocket.from_file("validation/fixtures/ork/guides/level-1.ork", recovery=True)
site = hpr.Environment(0.0, 0.0, 0.0)
flight = hpr.Flight(rocket, site, 1.5)

print(rocket.name)
print(f"apogee           {flight.apogee_m:.1f} m at {flight.apogee_time_s:.2f} s")
print(f"rail exit speed  {flight.rail_exit_speed_m_s:.1f} m/s")
print(f"top speed        {flight.max_speed_m_s:.1f} m/s, Mach {flight.max_mach:.3f}")
landing = flight.landing
print(f"landing          {landing['distance_m']:.1f} m from the pad at {landing['time_s']:.2f} s")
for warning in flight.issue_warnings:
    print(f"warning: issue #{warning['issue']}, {warning['kind']}")

time = flight["time_s"]
fast = time[flight["mach"] > 0.8]
print(f"above Mach 0.8 from {fast[0]:.2f} s to {fast[-1]:.2f} s, in the recording")
```

```text
Level 1 guide rocket
apogee           1065.1 m at 11.62 s
rail exit speed  26.3 m/s
top speed        285.6 m/s, Mach 0.842
landing          0.7 m from the pad at 245.78 s
warning: issue #67, drag
warning: issue #68, drag
warning: issue #858, drag
warning: issue #69, drag
warning: issue #18, drag
warning: issue #913, drag
warning: issue #1813, flight
warning: issue #741, drag
warning: issue #756, drag
warning: issue #1038, drag
warning: issue #1264, flight
warning: issue #172, stability
warning: issue #1290, stability
warning: issue #1198, stability
warning: issue #1201, flight
warning: issue #2134, flight
warning: issue #2137, flight
warning: issue #1521, flight
warning: issue #1019, flight
above Mach 0.8 from 1.45 s to 1.89 s, in the recording
```

<!-- python: end -->

- `Rocket.from_file` reads the design and its motor configuration, the file's default as
  `hpr sim` flies it with none named. `recovery=True` flies the file's parachute; without it the
  rocket falls unslowed. This file reads cleanly, but many `.ork` configurations are refused for
  now ([A design from a file](python.md#a-design-from-a-file)).
- `Environment` takes the site's latitude and longitude in degrees and its elevation in meters.
  `Flight` takes the rocket, the site and the rail's length in meters, vertical unless told
  otherwise. It flies as soon as it's made.
- The numbers are the ones `hpr sim` printed above, from the same code.
  [A test](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-py/tests/test_docs.py)
  holds the apogee, the speeds, the landing and the warnings to that run. The warnings are its
  warnings as data: each a GitHub issue number, a kind, a message and a link.
- `flight["mach"]` and the rest are the recording: the flight's values at each recorded time, one
  NumPy array per column. The last lines find when the rocket flew faster than the Mach number in
  the code. It's the Mach number from which the warnings on the nose's and the base's drag say the
  drag reads high.

[Python](python.md) covers building a rocket part by part, Monte Carlo runs, and the recording's
columns.

## A real flight

The guide rocket has no log, so its numbers can't be checked against the sky. The public flights
in the [real-flights report][real-report] can. Most are university teams' rockets. HPR Sim flies
each of those in a [reanalysis](glossary.md#reanalysis) of the weather, its own day's for all but one,
and sets it against the team's altimeter.

The tour takes the middle one by a rule, not by choice. Of the 7 flights compared along their
whole climb, the one whose miss, without its sign, is the median is Cavour, Politecnico di Torino,
EuRoC 2023, the report's case *cavour*. EuRoC is the European Rocketry Challenge. If a rerun of
the report moves the middle, the tour moves to the new one.

Cavour's altimeter read 2,785.0 m (9,137 ft) at the top, 22.4 s after the rocket passed 30 m
(98 ft) on the way up. An altimeter riding HPR Sim's flight of its design would have read
2,945.5 m (9,664 ft), at 22.7 s. That's a miss of +5.76%, so HPR Sim read high. For a waiver or a
field's ceiling, a high reading mainly costs height: the rocket tops out below the height that
was planned for. A low reading is the side that flatters a ceiling.

The report puts the miss down to HPR Sim's drag: flown on the drag the team's example gives, the
apogee missed by −2.17% ([report][real-report]). The example records no fin edges, so the
design's are placeholders.

One flight says little alone, so here it is beside the rest. On the 12 public flights HPR Sim's
apogee missed by −29.16% to +10.39% one by one. It missed by 8.8% on average without signs, and
by −4.6% with them. The average without signs is outside the project's own 5% target
([Accuracy](accuracy.md#real-flights)).

On these flights the misses go both ways and lean low, 7 of the 12 that way. On 60 logged flights
of fliers' own designs they lean high, averaging +8.0% above the logged ones: no side can be
assumed.
[Trusting a simulation](trusting-a-simulation.md) sets the two beside each other and says which
miss to plan for.

**Sources.** The public flights are among those RocketPy's documentation flies against their teams'
logs, but for one rocket's two flights, which come from a public repository of designs and logs.
The reanalysis is ERA5, generated using Copernicus Climate Change Service information 2026, and
contains modified Copernicus Climate Change Service information 2026. Neither the European
Commission nor ECMWF is responsible for any use made of it. The
[logged flights' report][fixture-report] gives the full attribution and the ERA5 citations.

## Where next

- For your own rocket, start with [Fly your .ork](fly-your-ork.md). Then read
  [Check stability for a certification flight](stability-for-certification.md) and
  [Pick a motor](pick-a-motor.md).
- Every command and flag is in [The command line](cli.md).
- To work from Python or Rust, read [Python](python.md) and [Getting started](getting-started.md).
- Before you rely on a number, read [Trusting a simulation](trusting-a-simulation.md) and
  [Accuracy](accuracy.md).
- To see HPR Sim beside the other simulators, read
  [Compared with other simulators](simulator-compared.md).

[real-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md
[fixture-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md
