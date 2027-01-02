# The builder

Describe your own rocket part by part with the `hpr` crate's builder, add a motor, and fly it from a
rail.

This page shows the shortest way to fly a rocket of your own with HPR Sim. The `hpr`
[crate](glossary.md#crate) has four types for it: `Environment`, `Motor`, `Rocket` and `Flight`.
Add it with `cargo add fusionspace-hpr`. Your code then says `use hpr::…`. That adds release
0.2.3, the latest, and this page describes the `main` branch, which may hold changes made since
([which version these pages describe](getting-started.md#which-version-these-pages-describe)).

You describe the rocket part by part from the nose back, put a motor in it, and fly it from a
rail. The page runs four example programs and walks through them. It needs the setup from
[Getting started](getting-started.md), and some Rust.

> **How far to trust it.** The builder adds no physics. It writes the same
> [design tree](physics/design.md) that [Your own rocket](your-own-rocket.md) writes by hand, and
> flies it with the same simulation.
>
> A test builds that page's rocket with the builder and flies it. The mass properties and the whole
> flight come out the same, bit for bit
> ([`the_builder_makes_the_rocket_own_rocket_builds_by_hand`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/src/tests.rs)).
> So what that page says about trusting its numbers holds here.
>
> The masses come from each part's shape and a published density. So glue, paint and hardware are
> missing until you weigh the parts. This rocket has never been flown for real, so no flight
> checks it. Where it lands in a wind is the least certain number of all.

On two of RocketPy's example rockets, HPR Sim's drift and RocketPy's differ by 5 to 17%
([Getting started](getting-started.md#accuracy-of-these-numbers) explains why).

## The first example

Run the first example, then read its program part by part.

### Run it

```bash
cargo run --example build_and_fly -p fusionspace-hpr
```

This builds the small rocket of [Your own rocket](your-own-rocket.md). Its airframe is 54 mm (2.1 in)
inside and 56.3 mm (2.2 in) outside, and it takes 29 mm motors. It weighs the rocket, and finds its
[center of gravity](glossary.md#center-of-gravity-cg) (CG), its
[center of pressure](glossary.md#center-of-pressure-cp) (CP) and its
[stability margin](glossary.md#stability-margin).

Then it flies the rocket on a Cesaroni H54 from a rail leaning into a light wind. Its parachute
opens at the motor's [ejection delay](glossary.md#ejection-delay). It prints this:

<!-- quote: crates/hpr/examples/build_and_fly.output.txt -->
```text
My 54 mm rocket on a 168H54-10A
Not yet validated: see the Accuracy page before trusting these numbers.

                                 liftoff     spent
mass (kg)                          0.675     0.579
center of gravity (m from nose)    0.671     0.610
center of pressure (m from nose)   0.779     0.779
stability margin (calibers)         1.92      2.99

From a 1.8 m rail leaning 5° west, in 5 m/s of wind from the west:
Rail exit:  21.7 m/s
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at (https://github.com/nrdptel/fusionspace-eridanus/issues/1201)
Apogee:     1062.0 m above the pad, at 13.34 s, 303 m west of it
Top speed:  183 m/s (Mach 0.55)
Landing:    811 m east of the pad, at 4.6 m/s, at 236.8 s
```

What the lines say:

- Between liftoff and spent, the rocket loses 96 g of propellant as the motor burns. That moves the
  CG 6 cm (2.4 in) forward, and the margin grows from 1.92 to 2.99 [calibers](glossary.md#caliber).
- The CP is worked out by [Barrowman's method](glossary.md#barrowmans-method) at
  [Mach](glossary.md#mach-number) 0.3, a typical subsonic speed, with the air straight along the
  rocket. It depends on the shape alone, so it doesn't move as the motor burns.
- The [rail exit](glossary.md#rail-exit-and-rail-exit-velocity) speed is how fast the rocket
  leaves the rail. The design has no rail button or launch lug, so the warning under it says the
  speed is taken where the aft end passes the rail's top, an upper bound. The rail leans 5° west,
  into the wind. The rocket turns further into the wind as
  it climbs, a rocket's usual [weathercocking](glossary.md#weathercocking). The lean and the turn
  together carry it 303 m (994 ft) west of the pad by [apogee](glossary.md#apogee). Under the
  parachute the wind carries it back, to land 811 m (2,661 ft) east of the pad.
- Heights are the height of the rocket's CG above the launch site. The CG starts above the
  ground, sitting on the rail, so the apogee includes that starting height.

### The program

The program is
[`crates/hpr/examples/build_and_fly.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/build_and_fly.rs).
It takes four steps: the motor, the rocket, the weighing and the flight.

#### The motor

`Motor::from_catalog("H54")` takes a motor from the catalog built into the simulator. It finds the
motor by its designation, such as `168H54-10A`, or by its common name, the short form such as
`H54`. It ignores case, spaces and hyphens, except a space or hyphen between two digits. A leading
maker name narrows it (`Estes C6`). It
finds any of the 924 bundled motors with a thrust curve; `hpr motors list` lists them
([Solid motors](physics/motor.md#the-whole-catalog)). A name that matches two motors, as `I175`
does, is refused rather than guessed, with a name listed that finds each alone; so is a name
several makers use, such as `G80`
([A name several makers share](cli.md#a-name-several-makers-share)).

685 of the 924 motors with a curve fly a file that is more than 1% from ThrustCurve.org's figures
for it ([the whole catalog](physics/motor.md#the-whole-catalog)). Such a motor still flies, and
`warnings()` lists what `hpr sim --motor` would print: each failing figure and each failing
[mass check](physics/motor.md#the-whole-catalog). The library prints nothing itself. Check such a file against the
maker's data.

The delay is never read from the name. A name such as `G12-5` is refused with the
motors it could mean
([a name with its delay](cli.md#a-name-with-its-delay)). `with_delay_s(10.0)` sets it, and a parachute opened
by the motor's charge needs it. `Motor::from_eng` reads the text of a
[RASP `.eng` file](format/eng.md), such as one downloaded from ThrustCurve.org, instead. Then
`warnings()` lists what the reader found odd in the file, each with its line.

#### The rocket

`Rocket::new(name, diameter_m)` starts an empty rocket with an outer body diameter. Then each
`add_` call adds one part and returns the rocket, so the calls chain. Body parts stack from the
nose tip in the order you add them. The parts that go inside or on the airframe attach to the last
body tube you added:

| part | what it is | where it goes |
|---|---|---|
| `Nose::hollow`, `Nose::solid` | A nose cone of a shape and length, and its wall. `with_shoulder` adds the sleeve that fits inside the tube behind; `with_capped_shoulder` closes the sleeve's aft end with a disc | First, at the tip. Its base takes the rocket's diameter |
| `Tube::new` | A body tube of a length and a wall. `with_diameter_m` gives it another diameter | Behind the last body part, at its diameter |
| `Transition::conical` | A cone to a new diameter at its aft end: a [boattail](glossary.md#boattail), or a step up or down in the airframe | Behind the last body part, starting at its diameter |
| `Fins::new` | A set of identical fins of a shape (`FinPlanform`, which names each dimension), square-edged unless `with_cross_section` says otherwise | On the last tube, flush with its aft end unless `at` places them |
| `MotorTube::new` | The tube the motor goes in: its length, bore and wall | In the last tube, flush with its aft end unless `at` places it |
| `Mass::new` | Anything else inside: a recovery bay, an altimeter, ballast | In the last tube, where its position puts it |

A position (`Position`) is measured along the tube the part is on:

- `Top` places the part's fore end a distance aft of the tube's.
- `Bottom` measures the part's aft end from the tube's aft end.
- `Middle` measures its middle from the tube's middle.
- `After` places its fore end behind the part before it.
- `Absolute` measures its fore end from the nose tip.

So a `Mass` given a size with `packed` has its center half that length from the end its position
names. One placed by its `Middle` has its center at the point itself. In the example, the
recovery bay is packed 15 cm (5.9 in) long, its top 7 cm (2.8 in) down the tube. That moves the
rocket's CG at liftoff 22 mm (0.87 in) aft of where a point mass at the top puts it.

Every part names its material, and every hollow part its wall. `material("abs")` finds one of the
built-in materials, each with the source of its density. The [mass page](physics/mass.md) explains
how the masses are found. I gave the builder no default material or wall, because each would be a
guess at your rocket's mass.

The defaults it does have change the drag, not the mass. Fins have square edges, and every outer
surface has the design's default finish, mass-production paint. The finish sets the friction of
the air on it ([Drag](physics/aero.md#drag)). The builder can't change the finish yet.

`set_motor` puts the motor in the motor tube, lit at launch. `add_parachute` adds a recovery
device. Here it's a 90 cm (35 in) flat parachute opened by the ejection charge of motor number 0,
the first, `Trigger::MotorDelay { motor: 0 }`.

A device adds drag, not mass. The parachute's mass is in the 200 g recovery bay. The [recovery
page](physics/recovery.md) explains the devices and what opens them.

#### Weighing it

`mass_properties(t)` gives the mass, CG and inertia `t` seconds after launch.
`margin(t, mach)` gives the CP and the margin, and `static_margin_cal(t, mach)` the margin alone. With one
fin set behind another the margin reads high. `static_margin_cal` then gives its low end, and `margin`
holds both ([A fin set behind another](physics/aero.md#a-fin-set-behind-another)).
Weighing runs the same checks on the design as a flight does, so a motor wider than its tube is
refused by both.

The CG is in the [body frame](glossary.md#body-frame), whose $z$ axis points to the nose. So a
point 0.671 m (26.4 in) behind the nose tip is at $z = -0.671$. The CP is a station, meters aft
of the tip. So the example prints it as it comes, and the CG with its sign turned.

#### Flying it

`Environment::new(latitude, longitude, elevation)` is the launch site, in degrees north, degrees
east (so the Americas are negative) and meters. It has the
[standard atmosphere](glossary.md#standard-atmosphere) and no wind.
`with_constant_wind(5.0, 270.0)` adds 5 m/s (11 mph) blowing from 270°, the west. The elevation is
taken both as the height above sea level, where the air is read, and as the height above the
[ellipsoid](glossary.md#ellipsoidal-height).

`Flight::builder(&rocket, &environment, 1.8)` sets up a flight from a vertical 1.8 m (5.9 ft) rail.
`inclination_deg` is the rail's angle above the horizon: 90 is vertical, and 85 leans 5° off it.
OpenRocket measures its launch rod angle from the vertical instead, so its 5° is 85 here.
`heading_deg` is the way the rail leans, clockwise from true north (add the
[declination](physics/magnetic.md) to a compass reading). A wind's direction is where it
comes from, so a rail leaning into a west wind has both at 270.

`fly()` flies the rocket to the ground. The flight's `apogee_m`, `max_speed_m_s`,
`rail_exit_speed_m_s` and `landing` are the numbers most asked for. A competition's least speed off
the rail may count an earlier moment, with one rail guide left: that is `tip_off_speed_m_s`
([which one to use](stability-for-certification.md#rail-exit-speed)). It is `None`
without two guides at different stations. `summary()` has every metric
the [metrics page](physics/metrics.md) describes.

## Motors, fins and parts

Three more examples: choosing a motor, sizing the fins, and building the rocket from a maker's parts.

### Which motor

The second example flies the same rocket on three of the simulator's 29 mm motors: an F15, an F52C
and an H54. It flies from a vertical rail, and the parachute opens at apogee whatever the delay:

```bash
cargo run --example motor_choice -p fusionspace-hpr
```

<!-- quote: crates/hpr/examples/motor_choice.output.txt -->
```text
My 54 mm rocket from a 1.8 m vertical rail, in 5 m/s of wind from the west
Not yet validated: see the Accuracy page before trusting these numbers.

motor        liftoff  margin  rail exit   apogee  top speed  best delay
               (kg)   (cal)     (m/s)      (m)     (m/s)        (s)
F15            0.569    3.00       10.0    194.4         55         4.4
F52C           0.548    3.32       18.5    426.6        106         7.9
168H54-10A     0.675    1.92       21.7   1093.0        183        10.6
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at (https://github.com/nrdptel/fusionspace-eridanus/issues/1201)
```

`set_motor` swaps the motor in the tube, so one rocket flies on all three. The H54 reaches
1,090 m (3,580 ft) here, from a vertical rail in the wind. The same rocket reaches 1,110 m
(3,640 ft) on [Your own rocket](your-own-rocket.md), from a vertical rail in calm air. It reaches
1,060 m (3,480 ft) at the top of this page, from a leaning rail. The parachutes open at different
times too: here at apogee, there at the motor's charge.

The best delay is the time from the burn's end to apogee, so the charge fires at the top. A motor's
[delay starts](physics/motor.md#delays) where its thrust falls to 5% of its peak: 3.13 s after ignition
for the H54. In the table's flight the H54 reaches apogee 10.6 s after that, 0.6 s past the 10 s delay
that motor's designation names. So on the leaning rail at the top of this page, a different flight, its
10 s delay fires at 13.13 s. That's 0.2 s before its apogee there, and the open canopy cuts the climb short.

The F52 reaches apogee 7.9 s after its burn ends. The F15 leaves the rail at only 10 m/s (33 ft/s), the
slowest of the three. A slow rocket's fins have the least air to steer with.

### Sizing fins

The third example builds the same rocket with fins of five spans. A fin's span is its height from
the body tube to its tip. The example flies each from a vertical rail, in calm air and in 5 m/s
(11 mph) of wind from the west. The parachute opens at apogee here, not at the motor's charge, so
the charge doesn't cut the climb short:

```bash
cargo run --example fin_sizing -p fusionspace-hpr
```

<!-- quote: crates/hpr/examples/fin_sizing.output.txt -->
```text
My 54 mm rocket on an H54, fins of five spans, in calm air and a 5 m/s west wind
Not yet validated: see the Accuracy page before trusting these numbers.

fin span  liftoff  margin   apogee (m)       in the wind: drift (m)
    (mm)     (kg)   (cal)   calm   wind   apogee upwind  landing downwind
      25    0.666   -2.11   too little margin to fly
      35    0.671    0.33   too little margin to fly
      45    0.675    1.92   1108   1093             148               996
      55    0.680    2.97   1089   1072             167               951
      65    0.684    3.67   1072   1052             179               915
```

Because a rocket is a value built by a function, a design study is a loop. The example's
`rocket(span_m)` builds the rocket with fins of that span, and the loop weighs and flies each.

- The margin, at liftoff and at Mach 0.3, grows fast with the span. It goes from −2.11 calibers, a
  CP ahead of the CG, to 3.67 calibers. The usual rule of thumb asks for at least one caliber
  ([stability margin](glossary.md#stability-margin)). So the program doesn't fly the two smallest.
  The example's own fins are the 45 mm (1.8 in) ones.
- Bigger fins cost height. In calm air the apogee with the 65 mm (2.6 in) fins is 36 m (118 ft)
  lower than with the 45 mm (1.8 in) ones. That's their drag and their extra mass, about 9 g.

  In the wind they lose 41 m (135 ft), since they also turn the rocket further into it. The apogee
  drift shows the extra turn. With the 45 mm (1.8 in) fins it's 148 m (486 ft) upwind. With the
  65 mm (2.6 in) fins it's 179 m (587 ft).
- The landing is closer with bigger fins. It comes 81 m (266 ft) closer from the 45 mm (1.8 in)
  fins to the 65 mm (2.6 in). The parachute opens further upwind, and lower, so it drifts for less
  time.

### Parts from a catalog

A rocket can also be built from a maker's parts, as sold, from a parts catalog. HPR Sim bundles
the one OpenRocket ships: 3,449 parts from Estes, LOC Precision and 14 more makers. It reads
them as the [`.orc` page](format/orc.md) explains. The fourth example finds LOC Precision's 2.56 in
(65 mm) airframe parts in the catalog by maker and part number. It builds the rocket from them and
flies it on an AeroTech H170:

```bash
cargo run --example catalog_rocket -p fusionspace-hpr
```

<!-- quote: crates/hpr/examples/catalog_rocket.output.txt -->
```text
LOC 2.56 in from the catalog, with motor H170M
Not yet validated: see the Accuracy page before trusting these numbers.

part                                     mass (g)
LOC Precision PNC-2.56                       87.7
LOC Precision BT-2.56                       120.0
LOC Precision BT-1.52, MMT-1.52              43.6
LOC Precision CR-2.56-38mm                    4.2
LOC Precision CR-2.56-38mm                    4.2
fins                                         99.7
LOC Precision LP-36-2022                     70.7
structure                                   430.1

At liftoff: 0.760 kg, center of gravity 0.728 m from the nose,
stability margin 1.07 calibers at Mach 0.3.

Rail exit:  30.0 m/s
warning: flight, issue #1201: the design has no rail button or launch lug. So the rail exit is taken where its aft end passes the rail's top, as from a tower, the longest travel the rail allows. On a rail or a rod the rocket leaves when its last guide does, forward of its aft end. So, while it still speeds up on the rail, the rail-exit speed is an upper bound and reads high, the side that flatters (#2114). Add the guides to the design for the speed it leaves at (https://github.com/nrdptel/fusionspace-eridanus/issues/1201)
Apogee:     1102.2 m above the pad, at 11.65 s
Top speed:  299 m/s (Mach 0.89)
Landing:    at 4.6 m/s, at 247.1 s
```

Each part is named by its maker and its part number, as the design keeps it. LOC's numbers say
what the part is and its size in inches:

- `PNC-2.56` is a plastic nose cone for the 2.56 in (65 mm) tube.
- `BT-2.56` is the body tube.
- `MMT-1.52` is the 1.52 in (38 mm) motor tube.
- `CR-2.56-38mm` is a centering ring between the two.
- `LP-36-2022` is a 36 in (91 cm) parachute.

*Structure* is all the parts together, without the motor.

> **How far to trust it.** These masses are worked out from each part's shape and density. Nearly
> every part weighs what OpenRocket 24.12 weighs when it builds the same catalog part. Each such
> part's mass is within 0.1% of OpenRocket's, and its center of mass within 0.1% of its length.
> The few exceptions are counted in
> [The masses against OpenRocket](#the-masses-against-openrocket) below.
>
> One is deliberate, and this nose has it. Its [shoulder](glossary.md#shoulder), the short tube
> that slides into the body, has the nose's own plastic wall here and weighs nothing in
> OpenRocket. OpenRocket weighs the nose at 61.5 g; here it weighs 87.7 g, 26.1 g of it the
> shoulder. The shoulder's share of the structure is 6%.


Nothing checks the flight itself: the note at the top of this page applies. The top speed is
Mach 0.89, close to the speed of sound. There drag rises steeply and is least certain
([Drag through Mach 1](physics/aero.md#drag-through-mach-1)). The
[stability margin](glossary.md#stability-margin), 1.07 [calibers](glossary.md#caliber), is
taken at Mach 0.3, about 100 m/s (328 ft/s). That's more than three times the speed the rocket
leaves the rail at.

On a flight this fast, the margin itself may read high, the side that flatters
([Accuracy of the margin](stability-for-certification.md#accuracy-of-the-margin)). On one of
NASA's two wind-tunnel models, HPR Sim's [flight margin](glossary.md#stability-margin), the margin
at the speed the rocket is flying, read high from Mach 0.6. At Mach 0.9 it read high on both: its
center of pressure sat 0.76 to 1.41 calibers aft of the tunnel's. This flight reaches Mach 0.89.
The example prints the margin only at Mach 0.3, below the tunnel's slowest point, so there the
error is unmeasured.

OpenRocket's user guide asks for more margin at these speeds
([published guidance](stability-for-certification.md#compare-with-published-guidance)). It
recommends a margin of at least 2.0 calibers for a [transonic](glossary.md#transonic-and-supersonic)
flight, against 1.0 caliber for a subsonic one. This rocket's margin of 1.07 calibers is under the
transonic figure. `hpr sim` warns of both errors on such a flight, as
[#1290](https://github.com/nrdptel/fusionspace-eridanus/issues/1290) from Mach 0.6 and
[#1198](https://github.com/nrdptel/fusionspace-eridanus/issues/1198) past Mach 0.8. This example
prints neither, but `flight.issue_warnings()` holds both, with any other known error the flight
meets.

The program is
[`catalog_rocket.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/catalog_rocket.rs).
Its steps:

- **Find the part.** `hpr::hpr_io::orc::bundled().find("LOC Precision", "PNC-2.56")` returns the
  parts with that maker and number. Use the maker's name as the file writes it ("LOC
  Precision", where OpenRocket shows "LOC/Precision").
- **Make the builder's part from it.** `Nose::from_catalog(part)`, `Tube::from_catalog`,
  `Transition::from_catalog` and `MotorTube::from_catalog` (a body tube used as the motor tube)
  take the catalog's sizes, material and density. A catalog nose or transition states its own
  diameters. So the tube behind it takes the nose's diameter, not the one given to
  `Rocket::new`.
- **Cut a tube.** Catalog tubes are sold long (LOC's motor tube is 34 in). `with_length_m`
  cuts one to length, and its mass follows.
- **Fittings.** A *fitting* is a part that goes in or on the last body tube. It can be a coupler,
  an engine block, a centering ring, a bulkhead, a launch lug, or a packed parachute or streamer.
  `Fitting::from_catalog(part)` makes one from a catalog part, and `Rocket::add_fitting` adds
  it, flush with the tube's aft end unless `at` places it. `Fitting::centering_ring`,
  `bulkhead`, `coupler` and `launch_lug` make one to your own sizes.
- **A parachute is two things.** As a fitting it is its weight: canopy and shroud lines, at its
  place in the tube. Its drag is a recovery device, as in the first example. The example gives
  that device the catalog's diameter.
- **The fins** are made by hand: the catalog has none.

229 of the 3,449 parts state their mass in the catalog, and each weighs that mass. The builder
sets the part's density so that the part, as the catalog sizes it, weighs the stated mass. The
material's name gains ", density set by the part's stated mass". A part changed afterwards, such
as a tube cut shorter, keeps that density, so its mass follows the change.

OpenRocket gives a rigid part its stated mass the same way. It gives a parachute its stated mass
as an [override](glossary.md#override), which comes to the same for a parachute left as it is. It
ignores a streamer's.

#### What the catalog leaves unsaid

A catalog leaves some sizes out. The builder fills each one in the way OpenRocket 24.12 does
when it builds the part. The one exception is a hollow part's shoulder. The shapes are explained
in [Shapes](physics/shapes.md):

| Left unsaid | The builder's choice | OpenRocket's |
|---|---|---|
| An ogive's shape | tangent | the same |
| A parabola's parameter $K'$ | 1 | the same |
| A Haack series' $C$ | 0, the von Kármán | the same |
| A power series' exponent | ½ | the same |
| Whether a transition is clipped | yes for elliptical, Haack and power series | the same |
| A filled part's shoulder | solid | the same |
| A parachute's line material, when the file names none or one it doesn't define | weightless lines | the same |
| **A hollow part's shoulder wall** | **the part's own wall** | **zero: it weighs nothing** |

A *clipped* transition is cut from a whole nose cone, rather than stretched from one
([Shapes](physics/shapes.md)).

A molded plastic nose cone's shoulder is a tube of the same plastic, so a shoulder that weighs
nothing would be wrong. The catalog's stated masses agree. Of the hollow parts with a shoulder,
74 state their mass. On 46 of them, the file's density weighs nearer the stated mass with
the shoulder's wall than without it. The median ratio of the stated mass to the mass the file's
density weighs is 0.97 with the wall and 1.30 without it.

#### The masses against OpenRocket

[`tests/catalog_openrocket.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/tests/catalog_openrocket.rs)
builds every part in the catalog with the builder. It holds each part's mass and center of mass
to what OpenRocket builds from it. OpenRocket is run as an [oracle](glossary.md#oracle), and
[`orc_built.py`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/validation/oracles/openrocket/orc_built.py)
records what it builds. I set the tolerances before measuring. Every part is in one row:

| Parts | Count | Allowed | Largest difference found |
|---|--:|---|---|
| Tubes, couplers, rings, bulkheads, lugs, parachutes, streamers | 2,230 | 1e-12 of the mass; center 1e-12 of the length | under 1e-14 of the mass, or under 9e-10 where it is stated in ounces (below); center under 1e-13 of the length |
| Filled nose cones and transitions | 1,029 | 1e-3 of the mass; center 1e-3 of the length | under 3e-4 of the mass, or under 9e-10 in ounces; center under 7e-5 of the length |
| Hollow nose cones and transitions, shoulders taken out | 181 | the same | under 7e-4 of the mass, or under 9e-10 in ounces; center just under 1e-3 of the length |
| Hollow elliptical nose cones whose walls differ | 4 | counted | up to 0.5% heavier here; center up to 2e-3 of the length |
| A streamer that states its mass | 1 | counted | HPR Sim weighs the stated mass; OpenRocket ignores it |
| Refused by the builder | 4 | counted | OpenRocket weighs each as nothing |
| **All** | **3,449** | | |

Where the masses differ, the test checks each cause:

- OpenRocket's volumes are close, not exact. Even a cone, whose volume has a formula, differs a
  little. The test holds HPR Sim's 85 filled cones to that formula, so the difference is
  OpenRocket's.
- A hollow part's shoulders are taken out of HPR Sim's mass and center. Each is worked out on its
  own as a tube of the part's wall. That leaves the body, which is what OpenRocket weighs.
- The two programs' walls differ. HPR Sim's wall is every point within its thickness of the outer
  surface. OpenRocket's masses follow a wall measured across each
  [station](glossary.md#station) instead. That wall's inner radius is $r - t\sqrt{1 + r'^2}$
  ($r$ the radius, $t$ the thickness, $r'$ the slope). The test works out both on its own.

  All 185 hollow parts' OpenRocket centers agree with the station-wise wall to 2e-4 of the
  length. Their masses agree to 3e-4, on the 111 that state no mass (a stated mass is
  OpenRocket's whatever the wall). HPR Sim's 113 hollow conical, tangent-ogive and elliptical nose
  cones agree with integrals of its own wall, in volume and center, to 1e-9. The other 72 hollow
  parts (Haack and parabolic noses, and transitions) have no such integral. They're checked only
  against OpenRocket, within the tolerance.

  The two walls differ most on short, blunt nose cones. Four elliptical ones fall outside the
  tolerance. Three are up to 0.5% heavier here, their centers up to 2e-3 of their length apart.
  The fourth, which states its mass, differs by its center alone, just past the tolerance.
- 185 parts of every kind state their mass in ounces, a different 185 from the hollow parts above.
  Their masses differ by OpenRocket's rounded ounce, under 9e-10 of the mass.
- Of the 4 refused parts, one nose cone names a material its file doesn't define. Three tubes or
  rings have a bore no narrower than their outside.

The test compares mass and center of mass, not the moments of inertia. What it checks is each part
as the catalog describes it. A catalog's sizes and densities are the makers' or the
database's, and none was weighed here. Glue, paint and hardware are still missing: weigh the
finished parts when you can.

## Limits and next steps

Where the builder stops, what it refuses, and where to go from here.

### Beyond the builder

The builder covers a single-stage rocket with one motor. Two ways lead further, both into the
crates the builder is made of.

- **Change the design.** A rocket's `design()` is its [design tree](physics/design.md), which a
  [design file](glossary.md#design-file) holds. Clone it, and add what the builder can't with the
  `hpr_design` crate (a cluster, pods, rail buttons, a stage). Then make a rocket of it with
  `Rocket::from_design(tree, configuration)`, which names the configuration, the motors, to fly.
  `from_design` also takes a design file, or an OpenRocket file read as the
  [`.ork` page](format/ork.md) shows.

  A second stage also needs a separation, which the flight builder's `separation` takes, and a
  recovery device on each part it makes. For a `.ork`, `hpr::ork::separated_recovery` puts the
  file's own devices on their parts, as `hpr sim` does ([Separation](cli.md#separation)). The
  [`ork_two_stage` example](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/ork_two_stage.rs)
  flies one, building its simulation with `Simulation::new` rather than through the builder.
- **Change the flight.** A flight builder's `simulation()` hands over the simulation `fly()` would
  run. The `motor_choice` example passes it to `hpr_sim::metrics::optimum_delays`. The
  simulation's methods add a separation, events of your own, or moving or released masses.

  A drag model of your own, or another program's drag table, needs no detour. The flight builder's
  `drag_model` and `drag_table` take them ([Models of your own](custom-models.md)).

  `run(&mut ())` flies the simulation, with no observer watching. A flight flown that way returns the
  simulation's own result, without the builder's `Flight` methods. `hpr_sim::FlightMetrics` gives
  the same metrics ([Flight metrics](physics/metrics.md)).

### What it refuses

Each part's numbers are checked when the part is added. That catches a negative length, a NaN, a
zero diameter, zero fins, or a shape parameter out of range. The error names the number, such as
`tube diameter, m is 0, but it must be finite and above 0`. Most of a fin's numbers and shape
parameters come without a bound. A part in an order the tree can't take is checked when it's added, too.
That's fins before any tube, a second motor tube, or a nose behind a tube.

The launch site and wind are checked when they're given, and the rail when the flight is set up. A
design that comes in whole through `from_design` is checked before it flies.

Tests try each of these checks and pin which check refuses it
([`parts_out_of_order_are_refused`, `degenerate_designs_error_or_stay_finite`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/src/tests.rs)).
One rocket in them has no fins at all. It flies, tumbling, to finite numbers. That test belongs to
a [Loft lesson](glossary.md#loft-lesson), the one
[on degenerate designs](decisions-and-roadmap.md#l95).

A catalog part is refused when the builder can't make it as the catalog describes it:

- a part of another kind than the `from_catalog` it's given (a body tube given to
  `Nose::from_catalog`);
- a material its file names but doesn't define;
- a shape the builder doesn't have;
- a nose cone or transition the file neither fills nor gives a wall thickness;
- a tube or ring whose bore is no narrower than its outside;
- a part stating a mass with no volume to give it.

The error names the part by maker, number and file. `Rocket::add_fitting` also refuses a fitting
before any body tube, and a part that isn't a fitting.

### What it can't do yet

- The builder makes one stage with one motor. Clusters, staging and pods go through the design, as
  above. The [staging page](physics/staging.md) explains how they fly.
- Rail buttons go through the design. Without them the rocket leaves the rail when its aft end
  passes the rail's top. A launch lug is a fitting (above), with its drag. Without one, a lug's
  drag is missing. With one, the rocket leaves the rail when the lug's aft edge passes the rail's
  top.
- The builder can't change the finish. Every surface is painted, as above.

### Where next

- [Models of your own](custom-models.md) flies a drag model and a wind of your own in the
  simulator's place.
- The API reference's [`guide`](api/hpr/guide/index.html) module is this page's walk-through in
  five short chapters, each with code that CI runs.
- [The API reference](api.md) documents every method, starting at the `hpr` crate.
- [Your own rocket](your-own-rocket.md) builds the same rocket without the builder, and shows
  every field a part has.
- [Recording a trajectory](recording-a-trajectory.md) keeps the flight's path: pass a recorder to
  `fly_with` instead of calling `fly`.
