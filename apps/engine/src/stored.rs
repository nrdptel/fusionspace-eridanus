//! The launch a file's own OpenRocket simulations were set to, where it isn't the one flown.

use hpr::hpr_io::ork::{LaunchConditions, StoredSimulation};
use schemars::JsonSchema;
use serde::Serialize;

use crate::flight::Launch;

/// What the file's own simulations set and this flight doesn't fly. The app flies its own launch,
/// and a shorter rail, a lean, a higher site or a wind each change what it shows: so it names them.
///
/// Each list holds every value the file stores, in its order, and is empty where all of them are
/// this flight's. They are compared as finely as `hpr sim` prints them. Which way a rod leans or a
/// wind blows isn't here: this flight's rail stands upright in calm air until the flight screen.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct OwnLaunch {
    /// Its rods' lengths, m.
    pub rod_length_m: Vec<f64>,
    /// How far its rods lean from upright, degrees.
    pub rod_lean_deg: Vec<f64>,
    /// Its sites' heights above sea level, m.
    pub elevation_m: Vec<f64>,
    /// Its winds, m/s: the strongest, for one given height by height.
    pub wind_speed_m_s: Vec<f64>,
}

impl OwnLaunch {
    /// What the simulations of `configuration` set, or all of them where none is of it, that
    /// `flown` doesn't: `None` where nothing differs, or where the file has no simulation.
    pub(crate) fn of(
        simulations: &[StoredSimulation],
        configuration: &str,
        flown: &Launch,
    ) -> Option<Self> {
        let all = || simulations.iter().filter_map(|run| run.conditions.as_ref());
        let of_it = |run: &&LaunchConditions| run.configuration.as_deref() == Some(configuration);
        let own: Vec<_> = all().filter(of_it).collect();
        let own = if own.is_empty() { all().collect() } else { own };
        let differing =
            |stored: fn(&LaunchConditions) -> Option<f64>, flown: f64, decimals: i32| {
                let step = 10_f64.powi(-decimals);
                let same = |a: f64, b: f64| ((a / step).round() - (b / step).round()).abs() < 0.5;
                let mut values: Vec<f64> = Vec::new();
                for value in own.iter().filter_map(|run| stored(run)) {
                    if !values.iter().any(|kept| same(*kept, value)) {
                        values.push(value);
                    }
                }
                if values.iter().all(|value| same(*value, flown)) {
                    values.clear();
                }
                values
            };
        let found = Self {
            rod_length_m: differing(|run| run.rod_length_m, flown.rail_length_m, 2),
            rod_lean_deg: differing(
                |run| run.rod_angle_rad.map(|angle| angle.to_degrees().abs()),
                90.0 - flown.inclination_deg,
                1,
            ),
            elevation_m: differing(|run| run.launch_altitude_m, flown.elevation_m, 0),
            wind_speed_m_s: differing(wind, flown.wind_speed_m_s, 1),
        };
        let lists = [
            &found.rod_length_m,
            &found.rod_lean_deg,
            &found.elevation_m,
            &found.wind_speed_m_s,
        ];
        lists.iter().any(|list| !list.is_empty()).then_some(found)
    }
}

/// The wind a simulation flew: its strongest level where it flew one given height by height, else
/// its average one.
fn wind(run: &LaunchConditions) -> Option<f64> {
    let by_height = run
        .wind_model
        .as_deref()
        .is_some_and(|model| !model.eq_ignore_ascii_case("average"));
    let strongest = run
        .wind_levels
        .iter()
        .filter_map(|level| level.speed_m_s)
        .reduce(f64::max);
    if by_height && strongest.is_some() {
        strongest
    } else {
        run.wind_speed_m_s
    }
}
