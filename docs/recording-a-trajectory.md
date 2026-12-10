# Recording a trajectory

Record a whole flight in HPR Sim as a table of height, speed and position over time, for a
spreadsheet or plotting tool.

This page shows how to get a whole flight out of HPR Sim as a table of numbers over time. A
spreadsheet or a plotting tool reads it. It flies the rocket of [Getting started](getting-started.md)
again, in the same weather, and keeps its height, speed and position every 5 seconds. It needs the
first page's setup, and a little Rust.

> **How far to trust it.** A simulation, not validated
> ([the evidence register's row on real flights](evidence.md#g24)). These are the first flight's
> numbers, and [Accuracy of these numbers](getting-started.md#accuracy-of-these-numbers) on that
> page applies to them too.

## Run it

```bash
cargo run --example trajectory -p fusionspace-hpr-sim > trajectory.csv
```

This runs
[`crates/hpr-sim/examples/trajectory.rs`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-sim/examples/trajectory.rs)
and saves what it prints in `trajectory.csv`, a CSV (comma-separated values) file. The file starts
with a header line naming each column with its unit in brackets, then has one line per moment of
the flight. It holds this:

<!-- quote: crates/hpr-sim/examples/trajectory.output.txt -->
```text
time [s],height above ground [m],vertical speed [m/s],airspeed [m/s],cg east [m],cg north [m],cg up [m]
0.000,0.9,0.0,5.0,0.0,0.0,0.9
0.002,0.9,0.0,5.0,0.0,0.0,0.9
0.371,3.9,16.2,16.9,0.0,0.0,3.9
3.259,216.1,110.7,111.4,-7.1,0.0,216.1
5.000,391.1,90.5,91.2,-18.7,0.0,391.1
10.000,708.6,37.6,39.1,-49.3,0.0,708.6
13.834,780.0,0.0,10.1,-70.5,0.0,780.0
14.334,778.8,-4.6,10.8,-72.9,0.0,778.8
15.000,773.8,-10.3,13.5,-75.8,0.0,773.8
20.000,666.2,-26.4,26.5,-75.5,0.0,666.2
25.000,531.7,-27.0,27.0,-55.2,0.0,531.7
30.000,397.1,-26.8,26.8,-30.9,0.0,397.1
35.000,263.3,-26.7,26.7,-6.0,0.0,263.3
39.259,150.0,-26.5,26.5,15.3,0.0,150.0
40.000,130.3,-26.5,26.5,19.0,0.0,130.3
40.259,123.5,-26.5,26.5,20.3,0.0,123.5
45.000,89.2,-6.4,6.4,44.0,0.0,89.2
50.000,57.2,-6.4,6.4,69.0,0.0,57.2
55.000,25.2,-6.4,6.4,94.0,0.0,25.2
58.958,0.0,-6.4,6.4,113.8,0.0,0.0
```

Like the first flight's, this output is committed in
[`trajectory.output.txt`](https://github.com/nrdptel/fusionspace-eridanus/blob/main/crates/hpr-sim/examples/trajectory.output.txt).
CI runs the program on macOS, Windows and Linux and fails if it prints anything else.

This program rounds as it prints. To save a recording with every digit, as CSV or JSON, or the
flight path as a map, see [Exporting a flight](exporting-a-flight.md).

## Reading the table

| column | what it is | unit |
|---|---|---|
| `time [s]` | Time since the motor lit | s |
| `height above ground [m]` | The height of the [center of gravity](glossary.md#center-of-gravity-cg) above the launch pad | m |
| `vertical speed [m/s]` | How fast that height changes: positive going up, negative coming down | m/s |
| `airspeed [m/s]` | The rocket's speed through the air, which the wind adds to or takes from | m/s |
| `cg east [m]`, `cg north [m]`, `cg up [m]` | Where the center of gravity is: meters east, north and up of the pad, in the [launch frame](glossary.md#launch-frame-enu) | m |

The program's recorder and a JSON export call the same columns `time_s`, `height_above_ground_m`,
`vertical_speed_m_s`, `airspeed_m_s`, `cg_east_m`, `cg_north_m` and `cg_up_m`: underscores for
spaces, and the unit last. [The program](#the-program) turns each one into its header with
`export::csv_header`.

There's a row every 5 seconds, and one at every [event](glossary.md#event), at the moment it
happened:

| time (s) | event |
|--:|---|
| 0.002 | [liftoff](glossary.md#liftoff): the push up the rail first beats the weight, and the rocket starts to move |
| 0.371 | the rocket leaves the 3 m (9.8 ft) rail |
| 3.259 | burnout |
| 13.834 | apogee; the drogue's charge fires at the same moment, so it shares this row |
| 14.334 | the drogue opens, half a second later |
| 39.259 | the main's charge fires, as the rocket falls past 150 m (492 ft) |
| 40.259 | the main opens, a second later |
| 58.958 | landing |

What the numbers show:

- On the pad the airspeed is 5.0 m/s (11 mph) with the rocket standing still. That's the wind.
- The rocket climbs into the wind. The wind blows from the west, and off the rail a stable rocket
  turns its nose toward the wind it feels ([weathercocking](glossary.md#weathercocking)). So it
  drifts west: `cg east [m]` is −70.5 m (−231 ft) at apogee.
- Under the drogue alone it falls at about 27 m/s (89 ft/s), and the wind carries it east.
- The main slows it from 26.5 m/s (87 ft/s) to 6.4 m/s (21 ft/s) between the row where it opens
  (at 40.259 s) and the next (at 45.000 s).
- It lands at 6.4 m/s (21 ft/s), 113.8 m (373 ft) east of the pad.
- `cg north [m]` is not exactly zero, though there is no wind from the south. The Earth's rotation
  nudges a moving rocket sideways, to the right of its motion in the northern hemisphere
  ([Coriolis acceleration](glossary.md#coriolis-acceleration)). While the rocket moves west, that's
  north. In every row here the drift is under 5 cm (2 in), which the table rounds to zero.
- `cg up [m]` and `height above ground [m]` agree here, and don't in general. The launch frame is
  a flat plane, and the Earth curves away below it. So `cg up [m]` reads low far from the pad.

  On the ground 10 km (6.2 mi) from the pad, it's −7.8 m (−26 ft). At this landing, 113.8 m (373 ft)
  out, it's about 1 mm (0.04 in) low. For heights, use `height above ground [m]`.

## Record something else

The program below makes its recorder with
`Recorder::new(vec![Channel::Time, Channel::HeightAboveGround, ...], Some(5.0))`, and passes it to
`run`, which feeds it every step of the flight. Change either argument:

- The interval is `Some(5.0)`, a row every 5 s. `Some(0.1)` gives a smooth plot, about 600
  rows for this flight. `None` keeps a row at the end of every step the integrator takes, which is
  as fine as the flight was computed ([Time integration](physics/integration.md)).
- The channels are the columns. Others include the Mach number, the
  [angle of attack](glossary.md#angle-of-attack), the [dynamic pressure](glossary.md#dynamic-pressure),
  the thrust, the mass, the attitude and the rotation rates. The
  [`Channel` page](api/hpr_sim/recorder/enum.Channel.html) of the API reference lists every one
  with its unit, and `Channel::ALL` keeps them all.
- After the flight, `recorder.columns()` gives the column names, units included, and
  `recorder.rows()` gives one list of numbers per row, in the same order.

To save a file straight from Rust instead of printing, write the same lines to a
`std::fs::File`.

## The program

This is the whole program, line for line the file CI runs. Everything above the recorder is the
first flight's setup, which [Getting started](getting-started.md#the-program-step-by-step)
explains step by step.

<!-- quote: crates/hpr-sim/examples/trajectory.rs -->
```rust
//! A trajectory to plot: the flight of `first_flight.rs`, recorded every 5 s and at every event,
//! printed as CSV (comma-separated values), which a spreadsheet or a plotting tool reads.
//!
//! Run it from anywhere in the repository, and save what it prints to a file:
//!
//! ```text
//! cargo run --example trajectory -p fusionspace-hpr-sim > trajectory.csv
//! ```
//!
//! The documentation site's *Recording a trajectory* page (`docs/recording-a-trajectory.md`)
//! walks through it. What it prints is kept next to it in `trajectory.output.txt`, and CI checks
//! that the two still agree (`cargo xtask examples --check`).

#![allow(
    clippy::print_stdout,
    reason = "the project's lints forbid printing in library code, and this program exists to print"
)]

use std::error::Error;

use hpr_atmos::ConstantWind;
use hpr_core::geodesy::Geodetic;
use hpr_design::Rocket;
use hpr_sim::{
    CanopyType, Channel, Device, DeviceDrag, Environment, FlightSettings, Rail, Recorder,
    Simulation, Termination, Trigger, export,
};

fn main() -> Result<(), Box<dyn Error>> {
    // The first flight: Valetudo on a K400C, from a 3 m vertical rail in New Mexico, in 5 m/s of
    // wind from the west, with a drogue at apogee and a main at 150 m.
    let rocket: Rocket = serde_json::from_str(include_str!(
        "../../../validation/designs/rocketpy-valetudo.json"
    ))?;
    let site = Geodetic::from_degrees(32.99, -106.97, 1400.0)?;
    let environment =
        Environment::standard(site)?.with_wind(ConstantWind::new(5.0, 270_f64.to_radians())?);
    let simulation = Simulation::new(
        &rocket,
        "example",
        environment,
        Rail::vertical(3.0),
        FlightSettings::default(),
    )?
    .with_recovery(vec![
        Device::new(
            "drogue",
            DeviceDrag::canopy(CanopyType::FlatCircular, 0.6),
            Trigger::Apogee,
        )
        .with_lag_s(0.5),
        Device::new(
            "main",
            DeviceDrag::canopy(CanopyType::FlatCircular, 2.4),
            Trigger::Altitude {
                height_above_ground_m: 150.0,
            },
        )
        .with_lag_s(1.0),
    ])?;

    // What to keep, and how often: the time, the height above the pad, the vertical speed, the
    // airspeed and where the center of gravity is (meters east, north and up of the pad), every
    // 5 s. A recorder also keeps a row at every event, such as burnout or a parachute opening.
    // For a smooth plot, use `Some(0.1)`; `None` keeps a row at the end of every step.
    let mut recorder = Recorder::new(
        vec![
            Channel::Time,
            Channel::HeightAboveGround,
            Channel::VerticalSpeed,
            Channel::Airspeed,
            Channel::CgPosition,
        ],
        Some(5.0),
    )?;
    let flight = simulation.run(&mut recorder)?;
    if flight.termination != Termination::GroundHit {
        return Err(format!("the flight ended with {:?}", flight.termination).into());
    }

    // One header line with each column's name and unit, then one line per row: the time to
    // 0.001 s, the rest to 0.1.
    let header: Vec<String> = recorder
        .columns()
        .iter()
        .map(|column| export::csv_header(column))
        .collect();
    println!("{}", header.join(","));
    for row in recorder.rows() {
        let fields: Vec<String> = row
            .iter()
            .enumerate()
            .map(|(column, &value)| rounded(value, if column == 0 { 3 } else { 1 }))
            .collect();
        println!("{}", fields.join(","));
    }
    Ok(())
}

/// `value` to `decimals` places, without the minus sign of a value that rounds to zero. Some values
/// that are zero in principle come out a hair below it: the vertical speed at ignition and at
/// apogee, the landing height, which is found just below the ground, and the landing's `cg_up_m`,
/// under a millimeter below the pad's level because the ground curves away.
fn rounded(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    match text.strip_prefix('-') {
        Some(unsigned) if unsigned.chars().all(|c| c == '0' || c == '.') => unsigned.to_owned(),
        _ => text,
    }
}
```
