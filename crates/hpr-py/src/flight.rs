//! `Environment` and `Flight`: where a rocket flies, and its flight.

use hpr::hpr_aero::DragTable as RustDragTable;
use hpr::hpr_atmos::Ussa76;
use hpr::hpr_core::earth::GravityModel;
use hpr::hpr_core::interp::{Extrapolation, Interpolation, Table1D};
use hpr::hpr_sim::{Channel, EnvelopeFlag, Recorder};
use numpy::{PyArray1, PyArrayMethods};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

use crate::models::{PythonDrag, PythonWind, Raised};
use crate::rocket::Rocket;
use crate::{error, key, to_python, warn_each};
use pyo3::{PyTraverseError, PyVisit};

/// Where a rocket flies: the launch site, the US Standard Atmosphere 1976, and a wind.
///
/// `Environment(latitude_deg, longitude_deg, elevation_m, *, wind_speed_m_s=0.0,
/// wind_from_deg=0.0, gravity="ellipsoidal", wind=None, temperature_c=None, pressure_hpa=None)`:
/// a launch site at `latitude_deg` and `longitude_deg`, `elevation_m` above sea level. Longitude
/// is positive east, so negative in the Americas. A longitude outside -180 to 180 is refused, as
/// `hpr sim` refuses it. The library would wrap it, so a slip such as `-1069.7` for `-106.97`
/// would put the site somewhere else.
///
/// By default there's no wind. `wind_speed_m_s` makes one blowing **from** `wind_from_deg`,
/// clockwise from true north, the same at every height. Or give a wind of your own, as a Python
/// function given as `wind`. It's called as `wind(height_m)`, with a height above sea level in m.
/// It returns the air's velocity `(east_m_s, north_m_s)`, the way the air moves: a west wind is
/// `(+speed, 0)`. An exception it raises stops the flight and is raised by `Flight`.
///
/// `gravity` says how gravity is found along the flight:
///
/// - `"ellipsoidal"`, the default: the full normal gravity vector at the rocket's position.
/// - `"vertical"`: normal gravity's exact size at the launch site's latitude and the rocket's
///   height, along the launch site's vertical.
/// - `"vertical_taylor"`: RocketPy's formula, a Taylor series in height along the vertical, for
///   like-for-like comparisons with RocketPy.
///
/// The air is the 1976 standard atmosphere at the site unless `temperature_c` or `pressure_hpa`
/// gives the pad's, as `hpr sim`'s `--temperature` and `--pressure` do. The standard is then
/// shifted to pass through them, either one the standard's where it isn't given. On a day warmer
/// than the standard at the site, the rocket can climb higher than the standard air's apogee.
/// From a 1,400 m field `hpr sim`'s 54 mm example climbs about 6.5% higher on a 35 °C day. A
/// temperature outside -90 to 60 °C is refused. So is a pressure more than 15% from the
/// standard's at the site. Such a pressure may be one reduced to sea level, as a weather report
/// gives it: give the station's own. The shift holds all the way up, which a real day's warmth
/// does not. Past 10 km above a warm pad, or 11 km above sea level, the air flown may be denser
/// than the day's. A flight that climbs there says so in `Flight.notes`.
#[pyclass(module = "fusionspace.hpr", frozen, skip_from_py_object)]
#[derive(Debug)]
pub struct Environment {
    environment: hpr::Environment,
    /// The height above sea level, m, above which no sounding backs the air flown, and the
    /// site's elevation above sea level, m: set for a pad given warmer than the standard's
    /// ([`checked_to_m`]).
    unchecked_above_m: Option<(f64, f64)>,
    /// A Python wind function, bound to each flight's own exception slot as the flight starts.
    wind: Option<Py<PyAny>>,
}

/// The largest longitude a site takes, degrees east or west, as `hpr sim`'s `--longitude`.
const MAX_LONGITUDE_DEG: f64 = 180.0;

/// The coldest and hottest air at a pad that `temperature_c` takes, °C, as `hpr sim`'s
/// `--temperature`: past the coldest and hottest air measured at the ground, −89.2 °C (Vostok,
/// 1983) and 56.7 °C (Death Valley, 1913), as the World Meteorological Organization's archive of
/// weather extremes lists them.
const TEMPERATURE_C: (f64, f64) = (-90.0, 60.0);

/// How far, as a fraction, `pressure_hpa` may lie from the standard atmosphere's pressure at the
/// site, as `hpr sim`'s `--pressure`: past the lowest and highest pressures measured reduced to
/// sea level, 870 hPa (Typhoon Tip, 1979) and 1,083.8 hPa (Agata, 1968), 14% under and 7% over
/// the standard's 1,013.25 hPa, as the World Meteorological Organization's archive lists them. A
/// pressure reduced to sea level lies about 18% over the standard's 856 hPa at a 1,400 m field.
const PRESSURE_FROM_STANDARD: f64 = 0.15;

/// How far above a field, m, balloon soundings have checked the standard shifted to its air, as
/// `hpr sim` takes it: on hot afternoons the shifted air stays thinner than the day's up to 10 km
/// above the field (`docs/research/hot-day-lapse-above-3km.md`).
const CHECKED_ABOVE_PAD_M: f64 = 10_000.0;

/// The height above sea level, m, past which that check isn't taken to hold: the standard's first
/// layer ends 11 km up (`docs/research/hot-day-lapse-above-3km.md`, *What this suggests*).
const CHECKED_TO_MSL_M: f64 = 11_000.0;

/// The air a pad `elevation_m` above sea level flies, given its temperature, °C, and pressure,
/// hPa, either one the standard's where it isn't given: the 1976 standard shifted to pass through
/// both ([`Ussa76::anchored`]), with `hpr sim`'s refusals; none when neither is given. Its second
/// value is the height above sea level, m, above which no sounding backs the shifted air
/// ([`checked_to_m`]) when the pad is warmer than the standard's.
fn pad_air(
    temperature_c: Option<f64>,
    pressure_hpa: Option<f64>,
    elevation_m: f64,
) -> PyResult<Option<(Ussa76, Option<f64>)>> {
    if temperature_c.is_none() && pressure_hpa.is_none() {
        return Ok(None);
    }
    let standard = Ussa76::standard().sample(elevation_m).map_err(error)?.air;
    if let Some(celsius) = temperature_c
        && !(TEMPERATURE_C.0..=TEMPERATURE_C.1).contains(&celsius)
    {
        return Err(error(format!(
            "the pad's temperature is {celsius} °C; air at a pad lies between {} and {} °C",
            TEMPERATURE_C.0, TEMPERATURE_C.1
        )));
    }
    let standard_hpa = standard.pressure_pa / 100.0;
    if let Some(hpa) = pressure_hpa
        // Written so that a pressure that isn't a number is refused too.
        && !(-PRESSURE_FROM_STANDARD * standard_hpa..=PRESSURE_FROM_STANDARD * standard_hpa)
            .contains(&(hpa - standard_hpa))
    {
        return Err(error(format!(
            "the pad's pressure is {hpa} hPa; at a pad {elevation_m} m above sea level it lies \
             within {:.0}% of the standard atmosphere's {standard_hpa:.1} hPa there. Give the \
             station's own pressure, not one reduced to sea level as a weather report gives it",
            100.0 * PRESSURE_FROM_STANDARD
        )));
    }
    let kelvin = temperature_c.map_or(standard.temperature_k, |celsius| celsius + 273.15);
    let pascal = pressure_hpa.map_or(standard.pressure_pa, |hpa| hpa * 100.0);
    let air = Ussa76::anchored(elevation_m, kelvin, pascal).map_err(error)?;
    // The soundings are hot afternoons': a pad no warmer than the standard's gets no height.
    let unchecked = (kelvin > standard.temperature_k).then(|| checked_to_m(elevation_m));
    Ok(Some((air, unchecked)))
}

/// The height above sea level, m, up to which soundings back the standard shifted to a warm
/// pad's air, for a pad `elevation_m` above sea level: 10 km above the pad, or 11 km above sea
/// level if that is lower, as `hpr sim` takes it.
fn checked_to_m(elevation_m: f64) -> f64 {
    (elevation_m + CHECKED_ABOVE_PAD_M).min(CHECKED_TO_MSL_M)
}

#[pymethods]
impl Environment {
    #[new]
    #[pyo3(signature = (latitude_deg, longitude_deg, elevation_m, *, wind_speed_m_s = 0.0, wind_from_deg = 0.0, gravity = "ellipsoidal", wind = None, temperature_c = None, pressure_hpa = None))]
    #[expect(
        clippy::too_many_arguments,
        reason = "Python's keyword arguments, one per option of an environment"
    )]
    fn new(
        latitude_deg: f64,
        longitude_deg: f64,
        elevation_m: f64,
        wind_speed_m_s: f64,
        wind_from_deg: f64,
        gravity: &str,
        wind: Option<Py<PyAny>>,
        temperature_c: Option<f64>,
        pressure_hpa: Option<f64>,
    ) -> PyResult<Self> {
        // The library takes any finite longitude and wraps it, but past ±180° none is meant
        // (#1239): `hpr sim` refuses one, and so does this.
        if longitude_deg.is_nan() || longitude_deg.abs() > MAX_LONGITUDE_DEG {
            return Err(error(format!(
                "the site's longitude is {longitude_deg}°, and must be in degrees, from -180 to \
                 180, east positive and west negative"
            )));
        }
        let mut environment =
            hpr::Environment::new(latitude_deg, longitude_deg, elevation_m).map_err(error)?;
        let gravity = gravity_model(gravity)?;
        if gravity != GravityModel::default() {
            environment = environment.with_gravity(gravity).map_err(error)?;
        }
        if let Some(wind) = &wind {
            callable("wind", wind)?;
            if wind_speed_m_s != 0.0 || wind_from_deg != 0.0 {
                return Err(error(
                    "a wind function and a constant wind were both given; give one",
                ));
            }
        } else if wind_speed_m_s != 0.0 || wind_from_deg != 0.0 {
            environment = environment
                .with_constant_wind(wind_speed_m_s, wind_from_deg)
                .map_err(error)?;
        }
        let mut unchecked_above_m = None;
        if let Some((air, unchecked)) = pad_air(temperature_c, pressure_hpa, elevation_m)? {
            environment = environment.with_atmosphere(air);
            unchecked_above_m = unchecked.map(|above_m| (above_m, elevation_m));
        }
        Ok(Self {
            environment,
            unchecked_above_m,
            wind,
        })
    }

    /// The wind function, for Python's garbage collector: a function that holds this environment
    /// makes a cycle it can then find.
    fn __traverse__(&self, visit: PyVisit<'_>) -> Result<(), PyTraverseError> {
        if let Some(wind) = &self.wind {
            visit.call(wind)?;
        }
        Ok(())
    }

    fn __repr__(&self) -> String {
        let site = self.environment.sim().site();
        format!(
            "Environment(latitude_deg={}, longitude_deg={}, elevation_m={})",
            site.latitude_rad.to_degrees(),
            site.longitude_rad.to_degrees(),
            site.height_m
        )
    }
}

impl Environment {
    /// The library's environment, its wind function, if it has one, bound to `raised`: the slot
    /// of the flight or run that calls it.
    pub(crate) fn bound(&self, py: Python<'_>, raised: &Raised) -> hpr::Environment {
        match &self.wind {
            Some(wind) => self
                .environment
                .clone()
                .with_wind(PythonWind::new(wind.clone_ref(py), raised.clone())),
            None => self.environment.clone(),
        }
    }
}

/// `builder` with the drag given in place of HPR Sim's own: a `DragTable`, or a Python function bound
/// to `raised`; neither leaves HPR Sim's.
pub(crate) fn with_drag<'a>(
    builder: hpr::FlightBuilder<'a>,
    drag_table: Option<&DragTable>,
    drag: Option<Py<PyAny>>,
    raised: &Raised,
) -> PyResult<hpr::FlightBuilder<'a>> {
    if let Some(drag) = &drag {
        callable("drag", drag)?;
    }
    Ok(match (drag_table, drag) {
        (Some(_), Some(_)) => {
            return Err(error(
                "a drag table and a drag function were both given; give one",
            ));
        }
        (Some(drag_table), None) => builder.drag_table(drag_table.table.clone()),
        (None, Some(drag)) => builder.drag_model(PythonDrag::new(drag, raised.clone())),
        (None, None) => builder,
    })
}

/// Refuses a `what` function that can't be called, as it is given rather than mid-flight.
fn callable(what: &str, function: &Py<PyAny>) -> PyResult<()> {
    Python::attach(|py| {
        if function.bind(py).is_callable() {
            Ok(())
        } else {
            Err(error(format!("`{what}` isn't callable; give a function")))
        }
    })
}

/// A gravity model by its name: one of the library's `GravityModel`s that takes no number, read
/// through its `serde` name so the two can't drift apart.
fn gravity_model(name: &str) -> PyResult<GravityModel> {
    let refused = || {
        error(format!(
            "no gravity `{name}`: \"ellipsoidal\", \"vertical\" or \"vertical_taylor\""
        ))
    };
    if key(name) == "constant" {
        return Err(refused());
    }
    serde_json::from_value(serde_json::json!({ "kind": key(name) })).map_err(|_| refused())
}

/// A drag table's curve from `(mach, cd)` rows: linear between them, held at the ends.
fn curve(what: &str, rows: &[Vec<f64>]) -> PyResult<Table1D> {
    let table = rows_to_curve(what, rows)?;
    not_negative(what, &table)?;
    Ok(table)
}

/// Refuses a curve with a negative coefficient: drag that would push the rocket along.
fn not_negative(what: &str, curve: &Table1D) -> PyResult<()> {
    match curve.ys().iter().position(|value| *value < 0.0) {
        Some(index) => Err(error(format!(
            "{what}'s row {index} has a drag coefficient of {}, and it can't be negative",
            curve.ys()[index]
        ))),
        None => Ok(()),
    }
}

/// The rows as a curve, before its coefficients are checked.
fn rows_to_curve(what: &str, rows: &[Vec<f64>]) -> PyResult<Table1D> {
    let mut machs = Vec::with_capacity(rows.len());
    let mut coefficients = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let &[mach, coefficient] = row.as_slice() else {
            return Err(error(format!(
                "{what}'s row {index} has {} values, not two: (mach, cd)",
                row.len()
            )));
        };
        machs.push(mach);
        coefficients.push(coefficient);
    }
    Table1D::new(
        machs,
        coefficients,
        Interpolation::Linear,
        Extrapolation::Clamp,
    )
    .map_err(|problem| error(format!("{what}: {problem}")))
}

/// A zero-lift drag coefficient `C_D0` against Mach number, flown in place of HPR Sim's own drag
/// (`Flight(..., drag_table=...)`), as RocketPy's `power_off_drag` and `power_on_drag` are.
///
/// `DragTable(power_off, power_on=None, *, reference_diameter_m=None)`: each curve is a sequence
/// of `(mach, cd)` rows with Mach numbers that increase. It can be a list of pairs or a NumPy
/// array of two columns. The power-on curve is flown while a motor thrusts, and the power-off
/// curve the rest of the time. With no power-on curve, the power-off curve is flown all of the
/// time. Between rows the coefficient is interpolated linearly; past the ends it holds the end
/// values.
///
/// The coefficients are on the rocket's reference area, a circle of its largest body diameter.
/// If `reference_diameter_m` names another, they're rescaled by the ratio of the two areas. Only
/// the drag is replaced: the normal force, center of pressure and damping stay HPR Sim's.
///
/// `DragTable.from_csv(power_off, power_on=None, *, reference_diameter_m=None)` reads each curve
/// from a CSV file of two columns, Mach number and `C_D0`, under an optional header row, as
/// RocketPy's drag files are.
#[pyclass(module = "fusionspace.hpr", frozen, skip_from_py_object)]
#[derive(Debug)]
pub struct DragTable {
    table: RustDragTable,
}

impl DragTable {
    fn with_reference(table: RustDragTable, reference_diameter_m: Option<f64>) -> PyResult<Self> {
        let table = match reference_diameter_m {
            Some(diameter_m) if diameter_m.is_finite() && diameter_m > 0.0 => table
                .with_reference_diameter_m(diameter_m)
                .map_err(|e| error(e.to_string()))?,
            Some(diameter_m) => {
                return Err(error(format!(
                    "the drag table's reference diameter is {diameter_m} m, and must be finite \
                     and positive"
                )));
            }
            None => table,
        };
        Ok(Self { table })
    }
}

#[pymethods]
impl DragTable {
    #[new]
    #[pyo3(signature = (power_off, power_on = None, *, reference_diameter_m = None))]
    fn new(
        power_off: Vec<Vec<f64>>,
        power_on: Option<Vec<Vec<f64>>>,
        reference_diameter_m: Option<f64>,
    ) -> PyResult<Self> {
        let power_off = curve("power_off", &power_off)?;
        let power_on = power_on.map(|rows| curve("power_on", &rows)).transpose()?;
        Self::with_reference(
            RustDragTable::new(power_off, power_on),
            reference_diameter_m,
        )
    }

    /// A table read from CSV files: `power_off`'s path, and optionally `power_on`'s.
    #[staticmethod]
    #[pyo3(signature = (power_off, power_on = None, *, reference_diameter_m = None))]
    fn from_csv(
        power_off: std::path::PathBuf,
        power_on: Option<std::path::PathBuf>,
        reference_diameter_m: Option<f64>,
    ) -> PyResult<Self> {
        // Each file read and checked alone, so an error names the file.
        let read = |path: &std::path::Path| {
            let named =
                |problem: &dyn std::fmt::Display| error(format!("{}: {problem}", path.display()));
            let text = std::fs::read_to_string(path).map_err(|problem| named(&problem))?;
            let curve = RustDragTable::from_csv(&text, None)
                .map_err(|problem| named(&problem))?
                .power_off;
            not_negative(&path.display().to_string(), &curve)?;
            Ok::<_, PyErr>(curve)
        };
        let off = read(&power_off)?;
        let on = power_on.as_deref().map(read).transpose()?;
        Self::with_reference(RustDragTable::new(off, on), reference_diameter_m)
    }

    /// `C_D0` at `mach`, from the power-on curve when `thrusting` and the table has one, on the
    /// table's own reference diameter.
    #[pyo3(signature = (mach, *, thrusting = false))]
    fn cd0(&self, mach: f64, thrusting: bool) -> PyResult<f64> {
        Ok(self.table.lookup(mach, thrusting).map_err(error)?.value)
    }

    /// Whether the table has a power-on curve.
    #[getter]
    fn has_power_on(&self) -> bool {
        self.table.power_on.is_some()
    }

    /// The diameter the coefficients are on, m; `None` for the rocket's own.
    #[getter]
    fn reference_diameter_m(&self) -> Option<f64> {
        self.table.reference_diameter_m
    }

    fn __repr__(&self) -> String {
        format!(
            "DragTable({} power-off rows{}, reference_diameter_m={})",
            self.table.power_off.xs().len(),
            self.table
                .power_on
                .as_ref()
                .map_or_else(String::new, |on| format!(
                    ", {} power-on rows",
                    on.xs().len()
                )),
            self.table
                .reference_diameter_m
                .map_or_else(|| "None".to_owned(), |diameter_m| diameter_m.to_string())
        )
    }
}

/// A flight: `rocket` launched in `environment` from a rail `rail_length_m` long, flown to the
/// ground as soon as it is made.
///
/// `Flight(rocket, environment, rail_length_m, *, inclination_deg=90.0, heading_deg=0.0,
/// interval_s=None, drag_table=None, drag=None, tip_off=True)`: the rail is measured from the
/// rocket's aft end to the rail's top. It leans `inclination_deg` above the horizon (90 is
/// vertical) toward `heading_deg`, clockwise from true north.
///
/// A rocket with two or more rail guides tips off the rail: once the guide ahead of the last has
/// left, the rocket turns about its last guide until that one leaves too. With `tip_off=False`
/// the rocket is guided to its last guide and freed with no turn: set it to compare with
/// OpenRocket or RocketPy 1.13.0, which have no such phase. A rocket with fewer than two guides flies the same both ways.
///
/// The flight is recorded every `interval_s` seconds, at least 0.001 s, and at every event. With
/// no `interval_s`, it's recorded at every step of the integrator. The rocket is copied as the
/// flight starts, and a flight runs to its end: it can't be interrupted.
///
/// A `DragTable` given as `drag_table` is flown in place of HPR Sim's own drag. So is a Python
/// function given as `drag`, called as `drag(mach, thrusting)` with `thrusting` true while a motor
/// burns. It returns the rocket's zero-lift drag coefficient `C_D0` on the rocket's reference area.
///
/// An exception a function raises stops the flight, whether it's the drag's or the environment's
/// wind's. It does so even at a trial step the integrator would have retried shorter. `Flight`
/// raises it unchanged.
///
/// Heights are the rocket's center of gravity's, above the launch site. The rocket stands on the
/// rail at the start, so the first height isn't zero. Speeds are relative to the ground.
///
/// A parachute set to open at an altitude above the flight's apogee opens at the apogee. The
/// flight notes it, as `hpr sim` does, in `notes` and as a `UserWarning`. It notes a fall with no
/// parachute open the same way: that landing is not a prediction.
#[pyclass(module = "fusionspace.hpr", frozen, skip_from_py_object)]
#[derive(Debug)]
pub struct Flight {
    flight: hpr::Flight,
    /// What the flight's own numbers add: a fall with nothing open, each device set to open above
    /// its apogee, and warm air no sounding backs.
    notes: Vec<String>,
    /// The recording's column names, and each column's values.
    columns: Vec<String>,
    values: Vec<Vec<f64>>,
}

/// The shortest recording interval, s, as `hpr sim`'s: a shorter one fills memory with rows long
/// before it adds anything.
const MIN_INTERVAL_S: f64 = 0.001;

#[pymethods]
impl Flight {
    #[new]
    #[pyo3(signature = (rocket, environment, rail_length_m, *, inclination_deg = 90.0, heading_deg = 0.0, interval_s = None, drag_table = None, drag = None, tip_off = true))]
    #[expect(
        clippy::too_many_arguments,
        reason = "Python's keyword arguments, one per option of a flight"
    )]
    fn new(
        py: Python<'_>,
        rocket: &Bound<'_, Rocket>,
        environment: &Environment,
        rail_length_m: f64,
        inclination_deg: f64,
        heading_deg: f64,
        interval_s: Option<f64>,
        drag_table: Option<&DragTable>,
        drag: Option<Py<PyAny>>,
        tip_off: bool,
    ) -> PyResult<Self> {
        if let Some(interval_s) = interval_s
            && (interval_s.is_nan() || interval_s < MIN_INTERVAL_S)
        {
            return Err(error(format!(
                "the recording's interval is {interval_s} s, and must be at least \
                 {MIN_INTERVAL_S} s"
            )));
        }
        let mut recorder = Recorder::new(Channel::ALL.to_vec(), interval_s).map_err(error)?;
        // A copy, so the rocket isn't held borrowed while the flight runs without the GIL.
        let (rocket, file_devices) = {
            let held = rocket.borrow();
            (held.rocket.clone(), held.file_devices)
        };
        // One slot for this flight's functions: its drag and its environment's wind.
        let raised = Raised::default();
        let environment_held = environment;
        let environment = environment.bound(py, &raised);
        let builder = hpr::Flight::builder(&rocket, &environment, rail_length_m)
            .inclination_deg(inclination_deg)
            .heading_deg(heading_deg)
            .tip_off(tip_off);
        let builder = with_drag(builder, drag_table, drag, &raised)?;
        // The flight holds the GIL only while a Python function runs, so other Python threads run
        // while it flies.
        let flown = py.detach(|| builder.fly_with(&mut recorder));
        // A function's exception is raised in place of the library's error, or of a flight the
        // library finished anyway: the exception stopped this flight's functions.
        if let Some(raised) = raised.take() {
            return Err(raised);
        }
        let flight = flown.map_err(error)?;
        let mut notes: Vec<String> = flight.fall_note(rocket.recovery()).into_iter().collect();
        notes.extend(above_apogee(&rocket, file_devices, &flight));
        notes.extend(unbacked_air(environment_held, &flight));
        warn_each(py, &notes)?;
        let columns = recorder.columns();
        let rows = recorder.rows();
        let values = (0..columns.len())
            .map(|index| {
                rows.iter()
                    .map(|row| row.get(index).copied().unwrap_or(f64::NAN))
                    .collect()
            })
            .collect();
        Ok(Self {
            flight,
            notes,
            columns,
            values,
        })
    }

    /// What the flight's own numbers add, one line each. `Flight` raises each as a `UserWarning`
    /// too, and an empty list means none holds:
    ///
    /// - The rocket fell from its apogee with no parachute open, to the ground or for more than
    ///   1 s. Its landing is then not a prediction.
    /// - A parachute set to open at an altitude above the apogee opened at the apogee.
    /// - A flight from a warm pad climbs higher than any sounding backs its air.
    #[getter]
    fn notes(&self) -> Vec<String> {
        self.notes.clone()
    }

    /// The apogee, m above the launch site; `None` if the flight has none.
    #[getter]
    fn apogee_m(&self) -> Option<f64> {
        self.flight.apogee_m()
    }

    /// The time of the apogee after launch, s.
    #[getter]
    fn apogee_time_s(&self) -> Option<f64> {
        self.flight.apogee_time_s()
    }

    /// The top speed, m/s.
    #[getter]
    fn max_speed_m_s(&self) -> Option<f64> {
        self.flight.max_speed_m_s()
    }

    /// The top Mach number.
    #[getter]
    fn max_mach(&self) -> Option<f64> {
        self.flight.max_mach()
    }

    /// The speed as the last rail guide left the rail, m/s, or the aft end with no guides.
    #[getter]
    fn rail_exit_speed_m_s(&self) -> Option<f64> {
        self.flight.rail_exit_speed_m_s()
    }

    /// The speed as the guide ahead of the last one left the rail, m/s: with one guide left the
    /// rocket is first free to turn. IREC's minimum speed counts that instant, and so does EuRoC's with
    /// two guides; with more, EuRoC's can come earlier, and this speed then reads high for it.
    /// `None` with fewer than two guides at different stations, with tip-off turned off, and for a
    /// rocket that never got that far.
    #[getter]
    fn tip_off_speed_m_s(&self) -> Option<f64> {
        self.flight.tip_off_speed_m_s()
    }

    /// Where and how it landed, as a dictionary; `None` if it didn't land. The dictionary holds
    /// `time_s`, `latitude_deg`, `longitude_deg`, `east_m` and `north_m` of the pad, `distance_m`,
    /// `ground_hit_speed_m_s` and `descent_rate_m_s`. Its `body` is the separated body it is
    /// about: `None`, the rocket itself, for a flight with no separation. Under a parachute the time,
    /// the drift and the speeds rest on one drag coefficient at every speed. That can read the drift
    /// short, or on short lines the landing speed low (issue 741). Of a rocket that falls with no
    /// parachute open these are not a prediction: `notes` says so.
    #[getter]
    fn landing<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_python(py, &self.flight.landing())
    }

    /// The known errors in HPR Sim's drag, stability or flight path this flight meets. An empty
    /// list for a flight that meets none. Each is a dictionary of:
    ///
    /// - `issue`, its number on GitHub.
    /// - `kind`: `"drag"`, `"stability"` or `"flight"`.
    /// - `url`.
    /// - `max_mach`, the flight's top Mach number, with its `time_s`.
    /// - `parts`, the ids of the parts whose shape meets the issue's condition.
    /// - `message`, saying which way its numbers lean.
    ///
    /// The drag issues are 18, 67, 68, 69, 70, 72, 73, 228, 667, 858, 870, 1513, 1514, 1572
    /// and 1984. Issues 179 and 354 are a separated part's drag. The descent's, 741, 756, 1038,
    /// 1165 and 2133, are of kind drag too. The stability issues are 64, 87, 120, 121, 172, 325,
    /// 326, 672, 679, 680, 681, 730, 1020, 1198, 1290, 1777, 2127, 2139, 2140 and 2169. The flight issues
    /// are 8, 106, 213, 219,
    /// 1424 and 1432, on the flight's path, whose signs depend on the case, and 1019, on the top
    /// Mach number. Issues 666 and 673, a dropped part's flight and a pushed piece's path, are of
    /// kind flight too. So are 1264, a streamer past its fit or a motor's curve flown as measured,
    /// and 2073. Issue 2073 says the rail-exit speed reads high where a stand in thinner air than
    /// sea level's measured the curve. Issue 1201 is of kind flight too, a rail-exit speed that
    /// reads high because the design has no rail button or launch lug. Issues 670, 1236 and
    /// 1538 are of kind flight too, on its path. They are a sustainer unstable after the split, a
    /// motor lit after the apogee, and a steep angle just off the rail. Issues 595 and 890, the
    /// weather's, are of kind flight too: air from a profile with no humidity, and a wind from a
    /// table. A flight flown here meets neither: it flies no weather profile or wind table, and a
    /// wind given as a function is no table. Issues 1033 and 1348 are of kind flight too: the roll
    /// damping that canted fins spin against. So is 1521, the Earth's rate left out of the turning.
    /// So are 2137, the pitch damping, and 2134 and 2135, a built rocket's center of gravity off
    /// its axis and a tilted rail's guide play. So is 2124, a motor lit falling with no apogee before
    /// it.
    ///
    /// Some messages name another issue on the same condition. Issue 18's names 585 and 782, 68's
    /// names 635, 709 and 1812, and 69's names 484. Issue 67's names 1828, 70's names 1826, 72's
    /// names 1827, and 1201's names 2114. Issue 228's names 767, and 679's names 228, 234 and 767. Issue 858's
    /// names 614. Issue 1198's names 618, 619, 710 and 1346. Issue 219's
    /// names 668, 1513's names 678, and 1514's names 622. Issue 1033's
    /// names 2138, 1348's names 2080, 1424's names 2078, and 2137's names 2136 past Mach 1.
    ///
    /// `parts` is empty for what every rocket has: base drag (68 and 667), friction (18) and the
    /// whole drag faster than sound (1513). It's empty for 8, 121, 172, 179, 219, 354, 595, 666,
    /// 670, 672, 673, 890, 1019, 1198, 1201, 1290, 1521, 1538, 2134, 2135, 2137 and 2169 too. So is it
    /// for the descent's and the motor's: 741, 756, 1038, 1165, 2133, 1264 and 2073. For 1236 and
    /// 2124 it names the mounts of the motors lit late. For 1033 and 1348 it names the canted fin
    /// sets, for 2127 the flare, and for 2139 and 2140 the nose.
    #[getter]
    fn issue_warnings<'py>(&self, py: Python<'py>) -> PyResult<Vec<Bound<'py, PyDict>>> {
        issue_warning_dicts(py, self.flight.issue_warnings())
    }

    /// Where the flight's numbers deserve less trust. An empty list for a flight that raises none.
    /// Each is a dictionary of:
    ///
    /// - `flag`: `"unstable_under_power"`, `"unstable_without_margin"`,
    ///   `"beyond_validated_range"`, `"high_angle_of_attack"`, `"outside_core_band"` or
    ///   `"beyond_envelope"`.
    /// - `low_end`, the low end of the margin in `value`. It's for `"unstable_under_power"` on a rocket
    ///   with one fin set behind another, where `value` reads high: read it first. `None` for the rest.
    /// - `value`, the peak that raised it. It's a stability margin in calibers, a pitch-moment slope
    ///   per radian, a Mach number or an angle of attack in radians.
    /// - `time_s` and `height_above_ground_m`, the peak's.
    /// - `message`, saying what it means.
    #[getter]
    fn envelope_flags<'py>(&self, py: Python<'py>) -> PyResult<Vec<Bound<'py, PyDict>>> {
        envelope_flag_dicts(py, &self.flight.envelope_flags())
    }

    /// Every metric of the flight, as a dictionary: apogee, peaks, stability margins and
    /// landings, as `hpr_sim::metrics::FlightSummary` writes them in JSON.
    #[getter]
    fn summary<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_python(py, self.flight.summary())
    }

    /// The flight's events in order, each a dictionary of:
    ///
    /// - `kind`: `"liftoff"`, `"rail_exit"`, `"burnout"`, `"apogee"`, `"deployment"`,
    ///   `"ground_hit"` and others.
    /// - `index`, of the device or motor it is about; `None` for none.
    /// - `time_s`, after launch.
    /// - `sample`, the flight's state then, as `hpr_sim::Sample` writes it in JSON. Its `cg_enu_m`
    ///   is the center of gravity east, north and up of the pad, m.
    #[getter]
    fn events<'py>(&self, py: Python<'py>) -> PyResult<Vec<Bound<'py, PyDict>>> {
        self.flight
            .result()
            .events
            .iter()
            .map(|event| {
                let (kind, index) = match serde_json::to_value(event.kind).map_err(error)? {
                    serde_json::Value::String(kind) => (kind, None),
                    serde_json::Value::Object(map) => match map.into_iter().next() {
                        Some((kind, index)) => (kind, index.as_u64()),
                        None => return Err(error("an event with no kind")),
                    },
                    other => return Err(error(format!("an event written as {other}"))),
                };
                let dict = PyDict::new(py);
                dict.set_item("kind", kind)?;
                dict.set_item("index", index)?;
                dict.set_item("time_s", event.sample.time_s)?;
                dict.set_item("sample", to_python(py, &event.sample)?)?;
                Ok(dict)
            })
            .collect()
    }

    /// The recording's column names, each with its unit: `time_s`, `height_above_ground_m`,
    /// `position_east_m`, `airspeed_m_s`, `mach`, `thrust_n`, `mass_kg` and the rest.
    #[getter]
    fn columns(&self) -> Vec<String> {
        self.columns.clone()
    }

    /// The recording, one NumPy array per column, by name.
    #[getter]
    fn series<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let series = PyDict::new(py);
        for (index, name) in self.columns.iter().enumerate() {
            series.set_item(name, self.column(py, index))?;
        }
        Ok(series)
    }

    /// Whether the recording has a column called `name`: `"mach" in flight`.
    fn __contains__(&self, name: &str) -> bool {
        self.columns.iter().any(|column| column == name)
    }

    /// The recording's column names, as `columns`: with `flight[name]`, a flight reads as a
    /// dictionary of arrays.
    fn keys(&self) -> Vec<String> {
        self.columns.clone()
    }

    /// The recording's column names, one by one: `for name in flight`.
    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        PyList::new(py, &self.columns)?
            .try_iter()
            .map(Bound::into_any)
    }

    /// The number of columns in the recording.
    fn __len__(&self) -> usize {
        self.columns.len()
    }

    /// One column of the recording as a NumPy array: `flight["height_above_ground_m"]`.
    fn __getitem__<'py>(&self, py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyArray1<f64>>> {
        let index = self
            .columns
            .iter()
            .position(|column| column == name)
            .ok_or_else(|| {
                pyo3::exceptions::PyKeyError::new_err(format!(
                    "no column `{name}`; Flight.columns lists them"
                ))
            })?;
        Ok(self.column(py, index))
    }

    /// The flight as JSON text, as the Rust `hpr::Flight` writes it: its result, its summary and
    /// its issue warnings (`issue_warnings`). The result holds its events, how it ended and the
    /// integrator's work.
    fn to_json(&self) -> PyResult<String> {
        serde_json::to_string(&self.flight).map_err(error)
    }

    fn __repr__(&self) -> String {
        match self.flight.apogee_m() {
            Some(apogee_m) => format!("Flight(apogee_m={apogee_m:.1})"),
            None => "Flight(no apogee)".to_owned(),
        }
    }
}

impl Flight {
    /// Column `index` as a new, read-only NumPy array.
    fn column<'py>(&self, py: Python<'py>, index: usize) -> Bound<'py, PyArray1<f64>> {
        let array = PyArray1::from_slice(py, self.values.get(index).map_or(&[], Vec::as_slice));
        // The recording is the flight's record: the arrays Python gets are read-only copies.
        array.readwrite().make_nonwriteable();
        array
    }
}

/// A note for each of `rocket`'s devices set to open at an altitude above `flight`'s apogee,
/// which opens at the apogee instead (#1239), in `hpr sim`'s words less its height in feet. Its
/// first `file_devices` are its design file's, which OpenRocket's flight of the file never opens,
/// as `hpr sim`'s note says too. A flight from Python flies its stages as one stack, so every
/// device is on body 0, whose apogee is the flight's; one on another body isn't judged here.
fn above_apogee(rocket: &hpr::Rocket, file_devices: usize, flight: &hpr::Flight) -> Vec<String> {
    let Some(apogee_m) = flight.apogee_m() else {
        return Vec::new();
    };
    rocket
        .recovery()
        .iter()
        .enumerate()
        .filter(|(_, device)| device.body == 0)
        .filter_map(|(index, device)| match device.trigger {
            hpr::Trigger::Altitude {
                height_above_ground_m,
            } if height_above_ground_m > apogee_m => Some(format!(
                "`{}` is set to open {height_above_ground_m} m above the site, above the apogee, \
                 so it opened at apogee. {}{ABOVE_APOGEE}",
                device.name,
                if index < file_devices {
                    "OpenRocket's flight of such a file never opens it. "
                } else {
                    ""
                }
            )),
            _ => None,
        })
        .collect()
}

/// A note when `flight`, flown from a pad given warmer than the standard's, climbs past the
/// height above sea level up to which soundings back the shifted air, in `hpr sim`'s words: the
/// shift holds all the way up, so the air flown above that height may be denser than the day's,
/// and the apogee read low, the side that flatters a ceiling (decision record ADR-188,
/// `docs/research/hot-day-lapse-above-3km.md`).
fn unbacked_air(environment: &Environment, flight: &hpr::Flight) -> Option<String> {
    let (above_m, elevation_m) = environment.unchecked_above_m?;
    let top_m = elevation_m + flight.apogee_m()?;
    (top_m > above_m).then(|| {
        format!(
            "the air is the standard atmosphere shifted to the pad's. Above {above_m:.0} m above \
             sea level, which this flight reaches, no sounding backs the shifted air: the shift \
             holds all the way up, which a real day's warmth does not, so the air flown there may \
             be denser than the day's, and the rocket can then climb higher than this apogee"
        )
    })
}

/// What an altimeter does with a main set above its apogee, where its maker says, as `hpr sim`
/// gives it: the Altus Metrum manual, v1.9.22.2, §12.6.1 (printed p. 39), and the Jolly Logic
/// Chute Release's guide (`docs/research/altimeter-deploy-logic.md` §3).
const ABOVE_APOGEE: &str = "An Altus Metrum altimeter fires its main 2 s after its apogee charge \
                            in that case, and a Jolly Logic Chute Release lets go at once; other \
                            makers' manuals don't say";

/// Each envelope flag as a dictionary, as `Flight.envelope_flags` gives it: its `flag`, `value`,
/// `time_s`, `height_above_ground_m` and `message`.
pub(crate) fn envelope_flag_dicts<'py>(
    py: Python<'py>,
    flags: &[EnvelopeFlag],
) -> PyResult<Vec<Bound<'py, PyDict>>> {
    flags
        .iter()
        .map(|flag| {
            let peak = flag.peak();
            let dict = PyDict::new(py);
            let low_end = match flag {
                EnvelopeFlag::UnstableUnderPower { low_end, .. } => *low_end,
                _ => None,
            };
            dict.set_item("flag", flag.name())?;
            dict.set_item("low_end", to_python(py, &low_end)?)?;
            dict.set_item("value", peak.value)?;
            dict.set_item("time_s", peak.time_s)?;
            dict.set_item("height_above_ground_m", peak.height_above_ground_m)?;
            dict.set_item("message", flag.message())?;
            Ok(dict)
        })
        .collect()
}

/// Each known issue's warning as a dictionary, as `Flight.issue_warnings` gives it: its `issue`,
/// `kind`, `url`, `max_mach`, `time_s`, `parts` and `message`.
pub(crate) fn issue_warning_dicts<'py>(
    py: Python<'py>,
    warnings: &[hpr::hpr_sim::issues::IssueWarning],
) -> PyResult<Vec<Bound<'py, PyDict>>> {
    warnings
        .iter()
        .map(|warning| {
            let dict = PyDict::new(py);
            dict.set_item("issue", warning.number())?;
            dict.set_item("kind", warning.issue.kind().name())?;
            dict.set_item("url", warning.issue.url())?;
            dict.set_item("max_mach", warning.max_mach.value)?;
            dict.set_item("time_s", warning.max_mach.time_s)?;
            dict.set_item("parts", warning.parts.clone())?;
            dict.set_item("message", warning.message())?;
            Ok(dict)
        })
        .collect()
}
