//! How much the drag matters: the rocket of `first_flight.rs`, from the same rail in the same wind,
//! flown with hpr's own drag and then with the drag coefficients of two other sources for it. Then
//! hpr's own drag coefficient as designed and with the inputs of the rocket's OpenRocket file, and
//! the apogee with the motor's thrust corrected for the site's thinner air.
//!
//! ```text
//! cargo run --example drag_what_if -p fusionspace-hpr-sim
//! ```
//!
//! The *Getting started* and *Start here* pages (`docs/getting-started.md`, `docs/start-here.md`)
//! quote what it prints, which is kept in `drag_what_if.output.txt` and checked in CI
//! (`cargo xtask examples --check`).

#![allow(
    clippy::print_stdout,
    reason = "the project's lints forbid printing in library code, and this program exists to print"
)]

use std::error::Error;

use hpr_aero::{AeroModel, DragConditions, DragTable, Flow};
use hpr_atmos::{ConstantWind, Ussa76};
use hpr_core::geodesy::Geodetic;
use hpr_core::interp::{Extrapolation, Interpolation, Table1D};
use hpr_design::Rocket;
use hpr_sim::{Environment, EventKind, FlightSettings, Rail, Simulation};

/// The design as committed, as JSON, so the variants below can change its inputs.
const DESIGN: &str = include_str!("../../../validation/designs/rocketpy-valetudo.json");

/// The roughness of OpenRocket's "normal" finish, which the rocket's OpenRocket file gives every
/// part, m (OpenRocket's *regular paint*, 60 µm).
const NORMAL_FINISH_M: f64 = 60e-6;

/// Sea-level pressure in the standard atmosphere, Pa: the pressure a motor tested near sea level
/// is taken to have been fired in, when its curve is corrected for the site's air
/// (`docs/physics/motor.md`, *Thrust at altitude*).
const SEA_LEVEL_PRESSURE_PA: f64 = 101_325.0;

/// Every `finish` in `value`, at any depth, set to `finish`.
fn set_finishes(value: &mut serde_json::Value, finish: &serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, item) in map.iter_mut() {
                if key == "finish" {
                    *item = finish.clone();
                } else {
                    set_finishes(item, finish);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                set_finishes(item, finish);
            }
        }
        _ => {}
    }
}

/// The part with id `id` in `value`, at any depth.
fn part_with_id<'a>(
    value: &'a mut serde_json::Value,
    id: &str,
) -> Option<&'a mut serde_json::Value> {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("id").and_then(serde_json::Value::as_str) == Some(id) {
                return map.get_mut("part");
            }
            map.values_mut().find_map(|item| part_with_id(item, id))
        }
        serde_json::Value::Array(items) => items.iter_mut().find_map(|item| part_with_id(item, id)),
        _ => None,
    }
}

/// The rocket with the inputs of its OpenRocket file (`Valetudo_FINAL.ork`, from the RocketPy
/// paper's data) where the design differs: every part at the file's 60 µm finish, and in place
/// of the rail buttons the file's two launch lugs, each 30 mm long and 14 mm across, 120 mm apart,
/// at 30°. The fins are already the file's: 3 mm thick, with square edges. A lug longer than it
/// is wide drags as a solid one (`hpr_aero::drag::launch_lug_drag`), so the file's zero wall thickness
/// makes no difference to the drag.
fn with_the_files_inputs() -> Result<Rocket, Box<dyn Error>> {
    let mut design: serde_json::Value = serde_json::from_str(DESIGN)?;
    set_finishes(
        &mut design,
        &serde_json::json!({ "kind": "custom", "roughness_m": NORMAL_FINISH_M }),
    );
    *part_with_id(&mut design, "rail-buttons").ok_or("the design has no rail buttons")? = serde_json::json!({ "launch_lug": {
        "length_m": 0.03,
        "outer_radius_m": 0.007,
        "thickness_m": 0.0,
        "angle_rad": 30_f64.to_radians(),
        "count": 2,
        "spacing_m": 0.12,
        "material": { "name": "Cardboard", "density": { "kind": "bulk", "kg_m3": 680.0 } }
    }});
    Ok(serde_json::from_value(design)?)
}

/// The rocket with its motor's thrust corrected for the air it flies in, as if the curve had been
/// measured at sea level.
fn with_a_sea_level_test() -> Result<Rocket, Box<dyn Error>> {
    let mut design: serde_json::Value = serde_json::from_str(DESIGN)?;
    let mut nozzles = 0;
    for configuration in design["configurations"]
        .as_array_mut()
        .ok_or("the design has no configurations")?
    {
        for motor in configuration["motors"]
            .as_array_mut()
            .ok_or("a configuration has no motors")?
        {
            let nozzle = &mut motor["motor"]["nozzle"];
            if nozzle.is_object() {
                nozzle["reference_pressure_pa"] = serde_json::json!(SEA_LEVEL_PRESSURE_PA);
                nozzles += 1;
            }
        }
    }
    if nozzles == 0 {
        return Err("the design's motor has no nozzle".into());
    }
    Ok(serde_json::from_value(design)?)
}

/// The rocket's drag coefficient at Mach 0.3 with the motor burnt out, at the Reynolds number of
/// sea-level air in the standard atmosphere, as `validation/fixtures/aero/rocketpy-drag-curves.json`
/// takes it.
fn drag_coefficient_at_mach_0_3(rocket: &Rocket) -> Result<f64, Box<dyn Error>> {
    let mach = 0.3;
    let air = Ussa76::standard().sample(0.0)?.air;
    let reynolds_per_m = mach * air.speed_of_sound_m_s / air.kinematic_viscosity_m2_s();
    let model = AeroModel::new(&rocket.layout()?)?;
    let drag = model.drag(
        &Flow::axial(mach),
        &DragConditions::coasting(reynolds_per_m),
    )?;
    Ok(drag.zero_lift_coefficient)
}

fn main() -> Result<(), Box<dyn Error>> {
    let rocket: Rocket = serde_json::from_str(DESIGN)?;
    let site = Geodetic::from_degrees(32.99, -106.97, 1400.0)?;
    let environment =
        Environment::standard(site)?.with_wind(ConstantWind::new(5.0, 270_f64.to_radians())?);

    // The height of the apogee above the pad, m, with hpr's own drag or with `drag` in its place.
    let apogee_m = |rocket: &Rocket, drag: Option<DragTable>| -> Result<f64, Box<dyn Error>> {
        let mut simulation = Simulation::new(
            rocket,
            "example",
            environment.clone(),
            Rail::vertical(3.0),
            FlightSettings::default(),
        )?;
        if let Some(table) = drag {
            simulation = simulation.with_drag_table(table);
        }
        let flight = simulation.run(&mut ())?;
        let apogee = flight
            .event(EventKind::Apogee)
            .ok_or("the flight has no apogee")?;
        Ok(apogee.sample.height_above_ground_m)
    };

    println!("Valetudo's apogee under three drag models, from a 3 m rail in 5 m/s of wind");
    println!();
    println!("drag coefficient                             apogee (m)");
    println!(
        "{:<44} {:>9.1}",
        "hpr's own, from the design",
        apogee_m(&rocket, None)?
    );
    // A drag table gives the drag coefficient against Mach number, in place of hpr's own. Each of
    // these holds one source's value at Mach 0.3 at every Mach number (this flight peaks at
    // Mach 0.36), with the motor burning or not. hpr's own drag varies with Mach number and is
    // lower while the motor burns, but that matters little here: flown the same way, as a
    // constant table, hpr's own value at Mach 0.3 (0.5566, motor off) gives an apogee 0.5 m
    // lower than its own drag does. So the gaps below come almost entirely from the drag values.
    for (drag_coefficient, source) in [
        (0.728, "the rocket's OpenRocket file"),
        (1.05, "RocketPy's example curve"),
    ] {
        let table = Table1D::new(
            vec![0.0, 1.0],
            vec![drag_coefficient, drag_coefficient],
            Interpolation::Linear,
            Extrapolation::Clamp,
        )?;
        println!(
            "{:<44} {:>9.1}",
            format!("{drag_coefficient}, from {source}"),
            apogee_m(&rocket, Some(DragTable::new(table, None)))?
        );
    }

    println!();
    println!("hpr's own drag coefficient at Mach 0.3, motor burnt out, in sea-level air");
    println!();
    println!(
        "{:<52} {:>7.4}",
        "as designed: rail buttons, a mirror finish (0 µm)",
        drag_coefficient_at_mach_0_3(&rocket)?
    );
    println!(
        "{:<52} {:>7.4}",
        "with the OpenRocket file's two lugs and 60 µm finish",
        drag_coefficient_at_mach_0_3(&with_the_files_inputs()?)?
    );

    println!();
    println!("With the thrust corrected for the site's air, as if tested at sea level");
    println!();
    println!(
        "{:<44} {:>9.1}",
        "apogee (m), hpr's own drag",
        apogee_m(&with_a_sea_level_test()?, None)?
    );
    Ok(())
}
