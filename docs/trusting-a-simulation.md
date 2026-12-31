# Trusting a simulation

A simulated apogee is an estimate: this guide shows how far off it has been on real flights, and
which way it errs.

This guide is for a flier who reads a simulated apogee to pick a motor, plan a waiver or a
field's ceiling, or set up a flight. It explains what a simulator can and can't know about a
flight, how big its misses have been, and which miss to plan for. It's the first of the guides in
*Rocketry explained*. They explain the physics behind the numbers HPR Sim prints.

> **How far to trust it.** A test reads every number in this guide's text from a committed report,
> and CI reruns the worked example's command. The reports set HPR Sim's apogees against 60 logged
> flights of fliers' own designs ([report][fixture-report]), and against 12 public flights
> ([report][real-report]). The second also compares the climb on some of them, the height through
> the ascent ([Accuracy](accuracy.md#real-flights)). No comparison here checks a top speed, a
> descent or a landing place against a real flight.
>
> The guide gives ranges, not verdicts. The safety code and the range safety officer (the RSO)
> decide whether a rocket flies.

## Two ways a simulation is wrong

A simulation can be wrong in what it's told and in how it works. The first is its inputs. They're
the design file's masses and balance point, the finish of the paint, the motor's real thrust, and
the day's wind and air. The second is its models: above all the drag, which a simulator estimates
from the rocket's shape instead of measuring it.

Scattering the inputs shows the first kind. HPR Sim's Monte Carlo command, `hpr mc`, flies the
rocket many times, each with its inputs drawn afresh, and prints the spread
([Monte Carlo dispersion](monte-carlo.md)). It can't show the second kind: a model that's wrong
the same way on every run moves every run together.

Only flights that really flew show the second kind. The comparisons below fly each rocket's design
in the day's weather and set its apogee against the altimeter's. So they measure both kinds at
once, and the altimeter's own error with them. The weather is the day's, but the masses and the
finish are the design file's, as most fliers' files are. And an altimeter reads the air's
pressure, not the height ([Reading a flight log](reading-a-flight-log.md)).

## How far off it has been

A miss is the simulated apogee less the logged one, as a share of the logged one. A positive miss
means the simulator said higher than the rocket flew:

$$
\text{miss} = \frac{\text{simulated} - \text{logged}}{\text{logged}}
$$

For example, the public flight of Cavour, Politecnico di Torino, EuRoC 2023 read 2,785 m
(9,137 ft) on its altimeter at the top. An altimeter riding HPR Sim's flight of its design would
have read 2,945.5 m (9,664 ft). The miss is (2,945.5 − 2,785) / 2,785 = +5.76%
([report][real-report]). EuRoC is the European Rocketry Challenge. On the public flights, both
sides of a miss are altimeter readings. Two open issues bear on this one, and the report lists
both. Cavour's altimeter is taken as barometric without evidence of how it made its height. If
it logged a height climbed instead (a true height above the pad, not a pressure turned into a
height), the miss moves by the gap between the two readings that day
([#674](https://github.com/nrdptel/fusionspace-eridanus/issues/674)). And no flight is yet held out from every choice made in building the model.
So a miss here may not be what a rocket the model has never seen would get, and which way it
would differ isn't measured ([#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676)).

Across 60 logged flights of fliers' own designs, HPR Sim's apogee averaged +8.0% above the logged
one ([report][fixture-report]). Each flight was flown as drawn in its day's air. Each logged
apogee there is the altimeter's reading turned into the height climbed in that day's air, so the
comparison leans on that conversion too. Without their signs, the misses averaged 12.1%, and 31
were within 10% either way. The figure counts them by size. No flight among them is held out
from every choice of model either ([#676](https://github.com/nrdptel/fusionspace-eridanus/issues/676)).

![A bar chart of HPR Sim's apogee misses on the logged flights: most bars stand right of zero, the shaded band holds the small misses either way, and the low side is marked as the side that flatters a ceiling.](images/trust-apogee-misses.svg)

The misses lean high: 45 of the 60 simulated apogees are above the logged one. And they spread
wide: the lowest read between 15% and 20% low, the highest past +30% high.

OpenRocket, flying the same files in each day's wind and the pad's air, averaged +6.7% above and
missed by 11.3% without signs ([report][fixture-report]). The two simulators agreed with each
other within 5% on 59 of the 60 flights. So most of the miss is one they share, and where it comes
from isn't pinned down. It could be in what both are given (the design file, the motor's curve,
the logged apogee they're scored against), or in models they have in common. A second simulator
checks how the first is coded, not what the two share.

The 12 public flights are university teams' rockets and one other rocket that flew twice
([report][real-report]), 10 of them flown in a [reanalysis](glossary.md#reanalysis) of their
days' weather, one of those in another year's. That rocket's two are flown as the
simulations stored in its design file, in standard air. HPR Sim's apogee missed them by 8.8% on
average without signs, from −29.16% to +10.39% one by one. With signs the misses averaged −4.6%,
low on 7 of the 12. The average without signs is still outside the project's own 5% target
([Accuracy](accuracy.md#real-flights)).

The note HPR Sim prints with every apogee quotes the 60, the larger set, and the one with the
larger miss without signs ([the trust note's decision record][adr-211]). On the low side, the one
that flatters a ceiling, it adds the public flights. They read low more often, and their lowest,
which the note gives too, read further low than any of the 60 logged flights.

## Which miss flatters

A miss can flatter or warn, and which one depends on the plan. For a waiver or a field's ceiling, a
simulated apogee below the real one flatters: the rocket climbs past the height that was planned
for. A simulated apogee above the real one mainly costs height. For a contest's lowest altitude,
or a motor picked to reach a height, the sides swap, and the high side flatters.

The figure marks the low side, and a test ties the mark to the sign of a miss. The figure's code
marks the bins of negative misses. And
[`a_low_simulated_apogee_is_a_negative_miss`][direction-test] holds that a simulated apogee below
the logged one makes a negative miss in the report's rows. Of the 60 flights, 15 read low, the
lowest of them between 15% and 20% low ([report][fixture-report]). A sample isn't a bound: a
rocket unlike these may miss by more.

HPR Sim flew those flights in each day's air from ERA5, a [reanalysis](glossary.md#reanalysis) of
the weather. Without `--weather`, `hpr sim` and `hpr mc` fly
[the standard atmosphere](physics/atmosphere.md#the-standard-atmosphere) instead. A day warmer
than it at the site, or at lower pressure, has thinner air. The real rocket then meets less drag
than the simulated one and can climb higher than a standard-air run's apogee: the side that
flatters a ceiling. The note under such a run says so.

With `--temperature` or `--pressure`, `hpr sim` and `hpr mc` fly the standard shifted to the
pad's air ([a hot or cold day](cli.md#a-hot-or-cold-day)). Shifted air still cools above the pad
at the standard's rate. Where the day's air aloft is warmer, as under a morning's
[inversion](glossary.md#inversion), the rocket can climb higher than the run's apogee too. The
note under a `--temperature` run says so.

The shift also holds all the way up, which a real day's warmth does not. A flight from a pad
warmer than the standard's can climb past what balloon soundings have checked of the shifted air.
That flight's apogee may then read low, and its note names the height.

`--weather` flies the day's air, from a profile [`hpr weather`](weather.md) writes. The report's
flights were flown that way, in ERA5's profiles. On a warm day a barometric altimeter also reads
below the height climbed, as the [atmosphere page](physics/atmosphere.md#the-standard-atmosphere)
works through.

Juno III, one of the public flights, shows what the low side looks like. An altimeter riding HPR Sim's flight of Juno III,
Projeto Jupiter, Spaceport America Cup 2023 would have read 2,976.7 m (9,766 ft) at the top. The
team's altimeter read 3,151.5 m (10,340 ft), a miss of −5.55% ([report][real-report]). The real
altimeter read 174.8 m (573 ft) higher than the simulated one, and its log ends just short of the
top. The report finds this miss consistent with the motor's impulse, as the example sets it.

So plan a ceiling with room above the simulated apogee. How much room is the flier's and the
RSO's call, and this guide has no number for it.

## The spread from the inputs

The guide's worked example is the small rocket the repository keeps for its how-to guides. It's
flown many times over, with its mass, its drag and its motor's impulse each scattered. The command
gives each scatter as one standard deviation, as a share of the value: `--mass-sd 0.02` for the
mass. The drag's scatter is a guessed spread around HPR Sim's own drag. It widens the runs, but it
can't show a drag that's wrong the same way on every run.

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

Read it in three parts. The table's `5%` and `95%` rows are
[percentiles](glossary.md#percentile): most runs fell between them, a few on either side. The
`95/95` line under it reaches past these runs to all the flights this scatter could give, at the
share and confidence its parentheses name. The first line's bound on the failed flights says how
many of all such flights could fail, even where none of these did
([the command line](cli.md#scattering-a-flight)). The landing distance is marked *not a prediction*
because two of the flights fell for more than a second before the parachute opened. The mark doesn't
touch the apogee.

Like the table, the `95/95` line holds only the scatter the command was given, not the model's
miss. So a ceiling needs room above it for that miss too. The note at the end gives the miss on
the 60 logged flights and the lowest of the public ones, the furthest low of both sets. This
guide has no number for that room ([which miss flatters](#which-miss-flatters)).

The warnings name the known model gaps that bear on this flight, each with the side it pushes the
numbers to. Here most say the drag may read high. If it does, the apogee reads low, the side
that flatters a ceiling. Some name the other side too, and
[#1019](https://github.com/nrdptel/fusionspace-eridanus/issues/1019) says the top Mach number may
read low.

The note at the end is the miss on real flights from the sections above, which the spread leaves
out. The rest is the flight's setup and its landing ([Monte Carlo dispersion](monte-carlo.md)).

The warnings don't settle which way this rocket will miss. Most push its apogee low, yet across
the 60 flights the misses leaned high on average. So causes not yet found can outweigh the known
ones. A warning says which way one known gap pushes, not which way the flight will miss.

The spread and the miss don't add as one range. The spread is this rocket's, from inputs the
command was told to scatter. The miss is a record of other rockets, and it already holds their
files' own input errors. Read the spread as how far the flight moves if the model is right and the
inputs are off by about the scatter given. Read the miss as how far files like this one have been
from the sky.

How often a spread alone holds a real flight has been counted once. Each of the flights above was
flown as a Monte Carlo run on a design file's spreads, wide ones. The run's 90% apogee range held
the logged apogee on 50 of the 60, and its 50% range on 18. Most misses were flights that ended
below the range, the same lean high as the miss above
([how often the ranges hold](accuracy.md#how-often-the-apogee-ranges-hold-the-logs)).
`hpr sim` prints those two ranges under its apogee with the counts beside them
([the apogee's ranges](cli.md#the-apogees-ranges)).

## What this guide leaves out

- It checks the apogee against real flights, and the public flights' report adds the climb on
  some of them ([Accuracy](accuracy.md#real-flights)). No comparison here checks a top speed, a
  descent, a drift or a landing place against one. Those are checked against other programs, which
  shows that HPR Sim computes what they compute, not that any of them matches the world
  ([Accuracy](accuracy.md)).
- It doesn't cover rockets unlike these. The flights are hobby and university rockets as their
  fliers drew them. A rocket much faster, much higher or of an odd shape sits outside them, and
  [Accuracy](accuracy.md) lists what each comparison covers.
- It doesn't give your own rocket's miss. A weighed rocket, its mass and balance point put in the
  file, removes one input error the logged flights carry. Only flying it and reading the altimeter
  measures the rest. [Reading a flight log](reading-a-flight-log.md) shows how to compare.

**Sources.** The logged flights are published by university rocketry teams, rocketry courses and
hobbyists.

The 12 public flights are those RocketPy's documentation flies against their teams'
logs, and the two flights of the Macie XL design in the MIT-licensed `rlhatcher/rocketry-files`
repository. The reanalysis is ERA5, generated using Copernicus Climate Change Service information 2026, and
contains modified Copernicus Climate Change Service information 2026. Neither the European
Commission nor ECMWF is responsible for any use made of it. The [report][fixture-report] gives the
full attribution and the ERA5 citations.

[fixture-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/fixture-flights.md
[real-report]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/reports/real-flights.md
[adr-211]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0211-how-far-to-trust-a-result.md
[direction-test]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/xtask/src/fixture_flights.rs
