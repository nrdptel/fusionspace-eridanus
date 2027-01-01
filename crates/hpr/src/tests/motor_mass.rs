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

/// A wrong motor mass moves the apogee by which part of it is wrong, and by the rocket. On a light
/// rocket, with the propellant 29% of the liftoff mass, a heavy burnout mass reads the apogee high
/// and a light one low; on a heavy rocket, at 5%, the reverse. A heavy propellant mass at the right
/// burnout mass reads it low on both, and a light one high. So each warning of a mass off its record's gives each part's
/// side (`hpr_motor::catalog::file_mass_warnings`). Flown here: the propellant 5% light at the
/// right loaded mass, which is a heavy burnout mass; the loaded mass 10% off at the right
/// propellant; and the propellant 12% off at the right burnout mass. The motor page quotes these
/// figures.
#[test]
fn a_wrong_motor_mass_moves_the_apogee_by_the_rocket() {
    let (propellant, loaded) = (0.094_08, 0.201_6);
    // The ballast, kg, the propellant's share of the liftoff mass, and the change each error
    // makes, %.
    let burnout = loaded - propellant;
    let by_propellant = |factor: f64| h128(factor * propellant, burnout + factor * propellant);
    for (ballast, share, changes) in [
        (0.02, 0.286, [0.865, 2.114, -2.407, -0.814, 0.838]),
        (1.5, 0.052, [-0.232, -2.056, 2.112, -0.607, 0.614]),
    ] {
        let (right, flown_share) = flown(ballast, h128(propellant, loaded));
        assert!(
            (flown_share - share).abs() < 0.001,
            "{ballast} kg: the propellant is {flown_share:.4} of the liftoff mass"
        );
        let found = [
            h128(0.95 * propellant, loaded),
            h128(propellant, 1.1 * loaded),
            h128(propellant, 0.9 * loaded),
            by_propellant(1.12),
            by_propellant(0.88),
        ]
        .map(|motor| (flown(ballast, motor).0 / right - 1.0) * 100.0);
        for (change, expected) in found.iter().zip(changes) {
            assert!(
                (change - expected).abs() < 0.01,
                "{ballast} kg: {found:+.3?}%, not {changes:+.3?}%"
            );
        }
    }
}
