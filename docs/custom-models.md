# Models of your own

Replace one of HPR Sim's models with your own drag curve, wind profile or atmosphere, and fly a
rocket with it.

This page shows how to fly a model of your own in place of one of HPR Sim's. It can be a drag
model, a wind, or an atmosphere. You might have a drag curve from a wind tunnel, from another
program, or from your own flights. Or you might have a wind profile from a weather balloon that
none of the built-in winds fits.

The page runs two example programs and walks through them. It
follows on from [The builder](the-builder.md), and needs some Rust. From Python, a drag and a wind
can be plain functions ([Python](python.md#drag-and-wind-of-your-own)).

> **How far to trust it.** As far as your model, and no further than the simulator's other models.
> They still fly the rest of the rocket. Against real flights' logs, their apogees miss by more than
> the project's target ([Accuracy](accuracy.md)).
>
> - The simulator refuses a drag coefficient that's negative or not finite, and wind or air it
>   can't use. A refused drag names the coefficient and its value, but not the height. A refused
>   wind or air names the field and the height.
> - Nothing checks whether your model is right. The simulator can't know.
> - The drag curve and the wind on this page are invented. They aren't measurements of any rocket
>   or any day.

A test
([`a_drag_model_is_flown_in_place_of_hprs_drag`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/src/tests.rs))
pins two things. A model that returns the simulator's own drag flies the same flight, bit for
bit, as flying without one. A model that returns 0.5 at every speed flies, bit for bit, as a drag
table of 0.5 does.

Not every constant matches to the bit. A table interpolates between its rows, and that arithmetic
can round a constant to a neighboring number the computer can store. With 0.3 or 0.45, the two
flights' apogees agree to one part in ten billion, so they can differ in the eleventh digit. A
Python test pins this, with a drag function the simulator flies as a drag model
([`test_other_constants_fly_as_a_table_to_its_rounding`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-py/tests/test_models.py)).

## Which models you can replace

Each is a Rust [trait](https://doc.rust-lang.org/book/ch10-02-traits.html): a set of methods your
own type provides. Write the type, give it the method, and hand it over.

| Model | What your type gives | How to fly it |
|---|---|---|
| Drag, `DragModel` | The rocket's zero-lift [drag coefficient](glossary.md#drag-coefficient) at a flow | `Flight::builder(...).drag_model(model)` |
| Wind, `Wind` | The wind's velocity at a height | `Environment::with_wind(wind)` |
| Atmosphere, `Atmosphere` | The air's pressure, temperature, density, speed of sound and viscosity at a height | `Environment::with_atmosphere(air)` |

The zero-lift drag coefficient is the drag with the rocket pointed straight into the air, divided
by the [dynamic pressure](glossary.md#dynamic-pressure) and the rocket's
[reference area](glossary.md#reference-area). By default that's the area of a circle of the
rocket's largest body diameter. A drag model replaces that number and nothing else:

- At an [angle of attack](glossary.md#angle-of-attack), the simulator scales your number up and
  down with the angle as it scales its own ([Drag](physics/aero.md#drag)).
- The [normal force](glossary.md#normal-force),
  [center of pressure](glossary.md#center-of-pressure-cp), roll and damping stay the simulator's.
  So the [stability margin](glossary.md#stability-margin) a rocket reports doesn't change with the
  drag model.
- Recovery doesn't use it. Under a parachute the drag is the parachute's.
- A drag model is the whole stack's drag. So a flight with a powered separation refuses it at the
  separation ([Staging](physics/staging.md)).

A drag table read from another program's export replaces the same number. That's the flight
builder's `drag_table`, or `with_drag_table` on a simulation, which
[Getting started](getting-started.md#accuracy-of-these-numbers) uses. A drag model is the same
idea, with your code in place of the table. The last one set is the one flown.

One difference matters. A table can carry the diameter it was measured on, and the simulator
rescales it to the rocket's reference area. A negative coefficient is refused from either, where
the flight meets it. A table can give a negative one past its rows or between them if its curve
extrapolates linearly or bends.

**A model's number is not rescaled.** If your curve was measured on another
area, multiply it by your area over `query.reference_area_m2()` before returning it.

## A drag model

```bash
cargo run --example custom_drag -p fusionspace-hpr
```

This flies the rocket of [The builder](the-builder.md) three times on a Cesaroni H54, from a
vertical rail in calm air. It flies with the simulator's own drag, with that drag made a chosen 10%
higher, and with a drag curve of invented numbers. The parachute opens at apogee, so only the drag
changes from one flight to the next. Then it tries a curve that stops short of the rocket's speed.
It prints this:

<!-- quote: crates/hpr/examples/custom_drag.output.txt -->
```text
My 54 mm rocket on a 168H54-10A, from a 1.8 m vertical rail in calm air
Not yet validated: see the Accuracy page before trusting these numbers.

drag                  apogee  apogee at  top speed
                         (m)        (s)      (m/s)
hpr's own drag         1145.1      14.06        187
hpr's, 10% higher      1091.2      13.65        183
a curve (invented)     1146.5      13.99        188

A curve that ends at Mach 0.4 stops the flight: Mach number past the drag curve's last point, 0.40
```

What the lines say:

- The extra drag lowers the [apogee](glossary.md#apogee) by 53.9 m (177 ft), 4.7% below the flight
  without it, and reaches it 0.41 s sooner. Flying more drag than the simulator's own is a way to
  see how much a rougher finish, or an uncertain drag, could matter.
- The curve is invented. Its apogee and the simulator's agree within 2 m (7 ft) because of the
  numbers chosen. That says nothing about whether either is right. A curve from your own data
  would put your numbers here.
- The short curve refuses to guess past its last point. So the flight stops there and says why,
  instead of flying on made-up drag.

### The program

The program is
[`crates/hpr/examples/custom_drag.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/custom_drag.rs).
Each model is a type with one method, `zero_lift_drag`, which gets a `DragQuery` and returns the
coefficient:

- `query.mach()` is the [Mach number](glossary.md#mach-number).
- `query.conditions().thrusting` says whether a motor is burning. A burning motor fills the base of
  the rocket, so its drag is lower
  ([power-on and power-off drag](glossary.md#power-on-and-power-off-drag)). The example's curve
  has a column for each.
- `query.conditions().reynolds_per_m` is the [Reynolds number](glossary.md#reynolds-number) per
  meter, for a model that depends on it.
- `query.buildup()` is the simulator's own drag at that flow, what the flight would have used
  without the model. The model with more drag multiplies its `zero_lift_coefficient` by `1.1`.

The method returns a `Result`, so a model can refuse a question it can't answer. A refusal stops
the flight with its error, wrapped to say it came from the drag model. The short curve refuses
that way past Mach 0.4.

The integrator tries speeds a little past the flight's own as it works out each step. So a curve
that refuses past its end wants some margin beyond the top speed. A model is asked several times
every step of the flight, so it should be fast. It should also give the same answer to the same
question, since a flight is only as repeatable as its models. Whatever the drag model, a flight
stops at Mach 5, where the simulator's normal force ends.

## A wind model

```bash
cargo run --example custom_wind -p fusionspace-hpr
```

The simulator has steady, power-law, log-law and layered winds built in ([Wind](physics/wind.md)),
and they reach the flight through the same `Wind` trait. This example writes one of its own. Its
wind grows from 4 m/s (8.9 mph) at the ground to 10 m/s (22 mph) at a chosen 1,000 m (3,281 ft)
above it. On the way up it veers, turning clockwise, from the west (270°) to the north-west
(315°). Above that height it holds steady.

The example flies the same rocket in that wind and in a steady 4 m/s
(8.9 mph) west wind:

<!-- quote: crates/hpr/examples/custom_wind.output.txt -->
```text
My 54 mm rocket on a 168H54-10A, from a 1.8 m vertical rail
Not yet validated: see the Accuracy page before trusting these numbers.

wind                    apogee   landing east  landing south  descent
                           (m)            (m)            (m)    (m/s)
steady, from the west   1138.0            853              0      4.6
veering                 1135.7           1395            835      4.6
```

Both winds are the same at the ground, where a flier would measure them. Aloft, the veering wind is
stronger and comes from further north. So the rocket drifts further under its parachute, and to
the south-east rather than due east. The parachute's descent rate is the same in both.

The program is
[`crates/hpr/examples/custom_wind.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/examples/custom_wind.rs).
Its `Veering` type has one method, `wind`, which gets a height above mean sea level and returns a
`WindSample`. The sample holds the air's velocity as east, north and up components. It also says
whether the model had to extrapolate past its data (never, for this one).

A wind is asked by height above sea level, not above the ground, so the type keeps the ground's
elevation to measure from. `Environment::with_wind` flies it. The
[wind direction](glossary.md#wind-direction) is where the wind blows from, so a west wind moves the
air east.

The simulator refuses a wind velocity that isn't finite wherever it reads the wind. A wind that
returns a NaN (not a number) or an infinity stops the flight with a `SimError::Domain` error. Its
message names the wind and gives the height above sea level, in meters, where the wind was asked.

Take a test wind that turns to NaN above a threshold of 1,700 m (5,577 ft). The message reads
"height above sea level, m, at which the wind's velocity is not finite is outside its domain:".
The height of the first step to ask above the threshold follows it, so its digits depend on the
step.

This holds while climbing, under a canopy, and for bodies flown apart after a separation
([issue #237](https://github.com/nrdptel/fusionspace-eridanus/issues/237), the report that asked for it).
Tests pin each case: [`a_wind_that_is_not_finite_stops_the_flight` and
`a_wind_that_is_not_finite_under_a_canopy_stops_the_descent`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/src/tests.rs),
and
[`a_separated_body_refuses_a_wind_that_is_not_finite`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-sim/src/recovery.rs).
The simulator can't tell whether a finite wind is right. That's up to the model.

## An atmosphere

An atmosphere of your own works the same way, through `Environment::with_atmosphere`. The
simulator's own are the [standard atmosphere](glossary.md#standard-atmosphere) and a weather
balloon's [sounding](glossary.md#sounding) ([Atmosphere](physics/atmosphere.md)). There's no
example program for one of your own yet. An atmosphere's one method, `air`, gets a height above
mean sea level and returns an `AirSample`. The sample holds the air's temperature, pressure,
density, speed of sound and viscosity, and whether the model had to extrapolate past its data.

The simulator refuses air it can't use wherever it reads the air. Every field must be a finite
number. The temperature, speed of sound and viscosity must also be above zero. The density and
pressure may be zero, as in a vacuum, but not negative.

The simulator's standard atmosphere is the reason zero is allowed. Far above its 86 km (282,152 ft)
top, its pressure and density shrink to zero.

Air that breaks a rule stops the flight with a `SimError::Domain` error. Its message names the
field and gives the height above sea level, in meters, where the air was asked. If more than one
field is bad, the first in the order density, pressure, temperature, speed of sound, viscosity is
the one named.

Take a test atmosphere whose density turns to NaN above a threshold of 1,700 m (5,577 ft). The
message reads "height above sea level, m, at which the air's density is negative or not finite is
outside its domain:". The height of the first step to ask above the threshold follows it.

This holds while climbing, under a canopy, and for bodies flown apart after a separation
([issue #301](https://github.com/nrdptel/fusionspace-eridanus/issues/301), the report that asked for it).
Before, a density that was NaN or negative turned the drag off with no error. In the tests'
simulated flights, a rocket climbed about twice as high, and separated bodies landed at about
140 m/s (459 ft/s). Tests pin each case: [`air_the_flight_cannot_use_stops_the_climb` and
`air_the_flight_cannot_use_under_a_canopy_stops_the_descent`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr/src/tests.rs),
and
[`a_separated_body_refuses_air_it_cannot_use`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-sim/src/recovery.rs).
Another test checks that the simulator's own atmospheres pass, from 5 km (16,000 ft) below sea level to a
million kilometers up
([`the_check_on_the_air_takes_every_stock_atmosphere`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-sim/src/environment.rs)).

The simulator can't tell whether air that passes is right. That's up to the model.

## Where next

- The API reference's [`guide`](api/hpr/guide/index.html) module has a short chapter on this,
  [`custom_models`](api/hpr/guide/custom_models/index.html), with code that CI runs.
  [`hpr_aero::custom`](api/hpr_aero/custom/index.html) documents the drag trait.
- [The builder](the-builder.md) builds the rocket these examples fly.
- [Accuracy](accuracy.md) says how well the simulator's own models have been checked, which is what
  a model of your own replaces.
