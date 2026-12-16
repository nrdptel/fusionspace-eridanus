//! Which way a motor's wrong masses move a flight's apogee (#1314).

use super::*;

/// The Aerotech H128W's curve file, its header's masses (kg) replaced by `propellant_kg` and
/// `loaded_kg`.
fn h128(propellant_kg: f64, loaded_kg: f64) -> Motor {
    let entry = hpr_motor::catalog::Catalog::bundled().unwrap();
    let entry = entry.find("H128W").next().unwrap();
    let (curve, text) = entry.default_curve_text().unwrap();
    assert!(curve.file.ends_with(".eng"));
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let header = lines
        .iter_mut()
        .find(|line| !line.starts_with(';'))
        .unwrap();
    let mut words: Vec<String> = header.split_whitespace().map(str::to_owned).collect();
    words[4] = propellant_kg.to_string();
    words[5] = loaded_kg.to_string();
    *header = words.join(" ");
    Motor::from_eng(&lines.join("\n")).unwrap()
}

/// The apogee, m, of a 41 mm rocket with `ballast_kg` in its nose, and the propellant's share of
/// its liftoff mass.
fn flown(ballast_kg: f64, motor: Motor) -> (f64, f64) {
    let propellant_kg = motor.solid_motor().propellant_initial_mass_kg();
    let mut rocket = Rocket::new("41 mm", 0.041).unwrap();
    rocket
        .add_nose(Nose::hollow(
            NoseShape::Ogive { radius_ratio: 1.0 },
            0.16,
            0.0015,
            material("abs").unwrap(),
        ))
        .unwrap()
        .add_tube(Tube::new(0.6, 0.0009, material("kraft_phenolic").unwrap()))
        .unwrap()
        .add_motor_tube(MotorTube::new(
            0.2,
            0.0295,
            0.0007,
            material("kraft_phenolic").unwrap(),
        ))
        .unwrap()
        .add_fins(Fins::new(
            3,
            trapezoid([0.07, 0.03, 0.045, 0.03]),
            0.002,
            material("birch_plywood").unwrap(),
        ))
        .unwrap()
        .add_mass(Mass::new(ballast_kg, Position::Top { aft_offset_m: 0.02 }).packed(0.1, 0.03))
        .unwrap()
        .set_motor(motor)
        .unwrap();
    let flight = Flight::builder(&rocket, &environment(), 2.0).fly().unwrap();
    let liftoff_kg = rocket.mass_properties(0.0).unwrap().mass_kg;
    (flight.apogee_m().unwrap(), propellant_kg / liftoff_kg)
}

/// A wrong motor mass moves the apogee either way, by the rocket: on a light one, with the
/// propellant 29% of the liftoff mass, a heavy burnout mass reads it high and a light
/// one low; on a heavy one, at 5%, the reverse. So no mass warning gives one side alone
/// (`hpr_motor::catalog::file_mass_warnings`). Each way of getting the burnout mass wrong is
/// flown: the propellant 5% light at the right loaded mass, and the loaded mass 10% off at the
/// right propellant. The motor page quotes these figures.
#[test]
fn a_wrong_motor_mass_moves_the_apogee_by_the_rocket() {
    let (propellant, loaded) = (0.094_08, 0.201_6);
    // The ballast, kg, the propellant's share of the liftoff mass, and the change each error
    // makes, %.
    for (ballast, share, light_propellant, heavy_motor, light_motor) in [
        (0.02, 0.286, 0.83, 1.93, -2.20),
        (1.5, 0.052, -0.23, -2.07, 2.13),
    ] {
        let (right, flown_share) = flown(ballast, h128(propellant, loaded));
        assert!(
            (flown_share - share).abs() < 0.001,
            "{ballast} kg: the propellant is {flown_share:.4} of the liftoff mass"
        );
        for (expected, motor) in [
            (light_propellant, h128(0.95 * propellant, loaded)),
            (heavy_motor, h128(propellant, 1.1 * loaded)),
            (light_motor, h128(propellant, 0.9 * loaded)),
        ] {
            let change = (flown(ballast, motor).0 / right - 1.0) * 100.0;
            assert!(
                (change - expected).abs() < 0.01,
                "{ballast} kg: {change:+.3}%, not {expected:+.2}%"
            );
        }
    }
}
