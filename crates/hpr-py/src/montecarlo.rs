//! `MonteCarlo`: a rocket flown many times, as `hpr mc` flies it, each flight's inputs scattered
//! at random about the nominal flight's. The run's table reads as NumPy arrays.

use std::panic::resume_unwind;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

use hpr::hpr_analysis::montecarlo::{Dispersion, FailedAt, IdleScatter, MonteCarlo as Runner, Run};
use hpr::hpr_analysis::statistics::{CountedQuantile, Distribution, Share};
use hpr::hpr_analysis::table::{RunTable, Values};
use hpr::hpr_sim::FlightSummary;
use hpr::hpr_sim::issues::IssueWarning;
use hpr::issue_counts::{IssueCount, IssueTally};
use numpy::{PyArray1, PyArrayMethods};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use serde::Serialize;

use crate::flight::{DragTable, Environment, issue_warning_dicts, with_drag};
use crate::models::Raised;
use crate::rocket::Rocket;
use crate::{error, to_python};

/// The most flights a run takes, as `hpr mc --runs`: a run keeps every flight's summary, about a
/// kilobyte each, and 100,000 take minutes on a laptop.
const MAX_RUNS: u64 = 100_000;

/// How often a run looks for a Ctrl-C while its flights fly.
const LOOK: Duration = Duration::from_millis(100);

/// What [`fly`]'s thread rings when its flights are over.
///
/// It is a lock and a condition of the run's own. A channel would park the waiting thread, Python's
/// main one, on a semaphore the thread keeps for life, and macOS doesn't carry that over a `fork`:
/// the child's next run would crash.
#[derive(Default)]
struct Bell {
    rung: Mutex<bool>,
    ringing: Condvar,
}

impl Bell {
    /// Whether it has rung, once it has or `wait` is over.
    fn rings_within(&self, wait: Duration) -> bool {
        let rung = self.rung.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = self.ringing.wait_timeout_while(rung, wait, |rung| !*rung);
        *waited.unwrap_or_else(PoisonError::into_inner).0
    }
}

/// Rings its bell when dropped, so a thread that panics rings it too.
struct Ringer<'a>(&'a Bell);

impl Drop for Ringer<'_> {
    fn drop(&mut self) {
        *self.0.rung.lock().unwrap_or_else(PoisonError::into_inner) = true;
        self.0.ringing.notify_all();
    }
}

/// Flies samples `0..runs` of a run seeded with `seed`, as the library's `run_parallel` does, on
/// threads of its own, and counts the known issues each meets in `tally`. The library's are a process's, made once: after a `fork` the child has none
/// of them, and would wait for them forever.
///
/// This thread waits for them, and every [`LOOK`] lets Python act on a signal, which it does on its
/// main thread alone. Once one raises, or a Python function has, no flight not yet begun is flown: the
/// run ends as those in the air do. A signal's exception is returned, before any panic of a flight's,
/// and a function's is left in `raised` for the caller, who then drops the run.
#[expect(
    clippy::disallowed_types,
    reason = "this package isn't the pure core (ADR-001), and `scope.spawn` panics on a refused thread"
)]
fn fly(
    py: Python<'_>,
    runner: &Runner,
    tally: &IssueTally,
    seed: u64,
    runs: u64,
    raised: &Raised,
) -> PyResult<Run> {
    let pool = rayon::ThreadPoolBuilder::new().build().map_err(error)?;
    let stopped = AtomicBool::new(false);
    let sample = |index| {
        let go = !stopped.load(Ordering::Relaxed) && !raised.holds();
        go.then(|| tally.sample(runner, seed, index))
    };
    let landed = Bell::default();
    let samples = std::thread::scope(|scope| {
        // Not `scope.spawn`, which panics where the system refuses one thread more.
        let flying = std::thread::Builder::new()
            .spawn_scoped(scope, || {
                let _ringer = Ringer(&landed);
                pool.install(|| {
                    let flown = (0..runs).into_par_iter().map(sample);
                    flown.collect::<Option<Vec<_>>>()
                })
            })
            .map_err(error)?;
        let mut signal = None;
        // Python's lock is let go while waiting: a flight may be waiting for it, to call a function.
        while !py.detach(|| landed.rings_within(LOOK)) {
            if signal.is_none() {
                signal = py.check_signals().err();
                // Only the flights in the air are left to wait for.
                stopped.store(signal.is_some(), Ordering::Relaxed);
            }
        }
        // Joined here, for the scope's own wait would park this thread ([`Bell`]).
        let samples = py.detach(|| flying.join());
        signal.map_or_else(
            || Ok(samples.unwrap_or_else(|panic| resume_unwind(panic))),
            Err,
        )
    })?;
    Ok(Run {
        seed,
        samples: samples.unwrap_or_default(),
    })
}

/// A Monte Carlo run, flown as soon as it is made: `rocket` flown `runs` times from the same rail
/// in `environment`. Each flight's inputs are drawn at random about the nominal flight's.
///
/// `MonteCarlo(rocket, environment, rail_length_m, *, runs=100, seed=0, inclination_deg=90.0,
/// heading_deg=0.0, drag_table=None, drag=None, tip_off=True, mass_sd_fraction=0.0, cg_sd_m=0.0,
/// drag_sd_fraction=0.0, impulse_sd_fraction=0.0, burn_time_sd_fraction=0.0, delay_sd_s=0.0,
/// wind_sd_fraction=0.0, wind_from_sd_deg=0.0, inclination_sd_deg=0.0, heading_sd_deg=0.0,
/// deployment_lag_sd_s=0.0, cg_lateral_sd_m=0.0, thrust_tilt_sd_deg=0.0, thrust_offset_sd_m=0.0,
/// fin_angle_sd_deg=0.0)`: the rocket, the environment and the rail as `Flight` takes them.
/// The keyword arguments after `tip_off` are standard deviations, one for each input the run
/// scatters, each 0 (not scattered) unless given. They're `hpr mc`'s options, with the same names
/// as its JSON output:
///
/// - each stage's mass without motors, and each motor's impulse and burn time, as fractions of
///   their nominal values (0.02 is 2%).
/// - the rocket's drag coefficient and the wind's speed, also as fractions.
/// - each stage's center of mass, m.
/// - each motor's ejection delay and each parachute's lag after its trigger, s.
/// - the wind's direction and the rail's angle and heading, degrees.
/// - each stage's center of mass off the axis and each motor's thrust line at its nozzle, m, and
///   each motor's thrust angle to the axis, degrees. Each is one direction's: two are drawn, across
///   the axis at right angles.
/// - each flat fin's angle to the airframe, degrees, about its set's cant. A pod's fins and tube
///   fins take none.
///
/// Each input is drawn from a normal distribution about its nominal value, independently. The
/// guide's Monte Carlo page says what each does and where to find numbers for them. A
/// `UserWarning` is issued for each one given that the run knows changes no flight:
/// `wind_sd_fraction` or `wind_from_sd_deg` when the environment's wind is calm at every height (a
/// wind function is never taken as calm), `delay_sd_s` when no recovery device or separation
/// fires on a motor's timed ejection delay, `deployment_lag_sd_s` when no recovery device deploys,
/// and `fin_angle_sd_deg` when the airframe has no flat fins. The warnings come once the run has
/// flown.
///
/// The run is the Rust library's `MonteCarlo::run`, its flights spread over threads of its own. There
/// are as many as the machine runs at once, unless `RAYON_NUM_THREADS` says otherwise. Ctrl-C stops
/// a run made on Python's main thread, once the flights being computed have finished. It raises
/// `KeyboardInterrupt`, with no results. A flight's draws depend only on the seed, its index and the
/// inputs. So the same seed, rocket and options fly the same flights, bit for bit, on one platform,
/// on any number of threads. `hpr mc` built the same way (both release builds) flies them too.
///
/// A flight that fails is counted (`failed`, `failures`) and kept in the table, never dropped. It
/// fails when its draw is impossible (such as a negative mass) or its flight stops with an error.
///
/// The run reads as a dictionary of NumPy arrays: `run["apogee_m"]`. Each array is a column of
/// `hpr mc --export`'s table, one value per flight in index order. `columns` lists them: what each
/// flight drew and what it came to. A number is a `float64` array, NaN where a flight has none (a
/// failed flight, or a peak its flight didn't reach). `index` is a `uint64` array. `outcome`,
/// `failed_at`, `reason`, `termination`, `margin_low_end` and `flags` are arrays of strings, empty
/// where a flight has none. A failed flight's `flags` is empty too, since what it would have raised isn't known.
/// Leave out the flights whose `outcome` is `failed` before taking a share of `flags`, or count
/// each as raising it for the most the share could be.
///
/// A drag function or a wind function is called from the run's threads, one call at a time. An
/// exception one raises stops the flights still to fly, and is raised here. The calls come in no
/// set order, so a run repeats bit for bit only with a function whose answer depends on its
/// arguments alone.
#[pyclass(module = "fusionspace.hpr", frozen, skip_from_py_object)]
#[derive(Debug)]
pub struct MonteCarlo {
    runs: u64,
    seed: u64,
    /// Each option's name and its standard deviation, as given.
    given: Vec<(&'static str, f64)>,
    /// The nominal flight's metrics.
    nominal: FlightSummary,
    /// The known issues the nominal flight meets, as `hpr mc` warns of them.
    issue_warnings: Vec<IssueWarning>,
    /// The known issues any flight meets, and how many do, as `hpr mc` counts them.
    issue_counts: Vec<IssueCount>,
    /// The failed flights, grouped by where they failed and why.
    failures: Vec<Failure>,
    failed: usize,
    table: RunTable,
}

/// The flights of a run that failed in one place for one reason, as `hpr mc`'s JSON gives them.
#[derive(Debug, Serialize)]
struct Failure {
    /// Making the flight's inputs from its draw, or flying them.
    at: FailedAt,
    /// The error.
    reason: String,
    /// How many flights failed so.
    count: usize,
    /// The most of all the flights the same scatter could give that may fail so, at 95%
    /// confidence: the one-sided Clopper–Pearson upper bound on `count` of the flights tried.
    up_to: f64,
    /// The first one's index: its row in the table.
    first_index: u64,
}

#[pymethods]
impl MonteCarlo {
    #[new]
    #[pyo3(signature = (
        rocket, environment, rail_length_m, *, runs = 100, seed = 0, inclination_deg = 90.0,
        heading_deg = 0.0, drag_table = None, drag = None, tip_off = true,
        mass_sd_fraction = 0.0, cg_sd_m = 0.0,
        drag_sd_fraction = 0.0, impulse_sd_fraction = 0.0, burn_time_sd_fraction = 0.0,
        delay_sd_s = 0.0, wind_sd_fraction = 0.0, wind_from_sd_deg = 0.0,
        inclination_sd_deg = 0.0, heading_sd_deg = 0.0, deployment_lag_sd_s = 0.0,
        cg_lateral_sd_m = 0.0, thrust_tilt_sd_deg = 0.0, thrust_offset_sd_m = 0.0,
        fin_angle_sd_deg = 0.0
    ))]
    #[expect(
        clippy::too_many_arguments,
        reason = "Python's keyword arguments, one per option of a flight and per dispersion"
    )]
    fn new(
        py: Python<'_>,
        rocket: &Bound<'_, Rocket>,
        environment: &Environment,
        rail_length_m: f64,
        runs: u64,
        seed: u64,
        inclination_deg: f64,
        heading_deg: f64,
        drag_table: Option<&DragTable>,
        drag: Option<Py<PyAny>>,
        tip_off: bool,
        mass_sd_fraction: f64,
        cg_sd_m: f64,
        drag_sd_fraction: f64,
        impulse_sd_fraction: f64,
        burn_time_sd_fraction: f64,
        delay_sd_s: f64,
        wind_sd_fraction: f64,
        wind_from_sd_deg: f64,
        inclination_sd_deg: f64,
        heading_sd_deg: f64,
        deployment_lag_sd_s: f64,
        cg_lateral_sd_m: f64,
        thrust_tilt_sd_deg: f64,
        thrust_offset_sd_m: f64,
        fin_angle_sd_deg: f64,
    ) -> PyResult<Self> {
        if !(1..=MAX_RUNS).contains(&runs) {
            return Err(error(format!(
                "runs={runs}: a run flies 1 to {MAX_RUNS} flights"
            )));
        }
        let given = vec![
            ("mass_sd_fraction", mass_sd_fraction),
            ("cg_sd_m", cg_sd_m),
            ("drag_sd_fraction", drag_sd_fraction),
            ("impulse_sd_fraction", impulse_sd_fraction),
            ("burn_time_sd_fraction", burn_time_sd_fraction),
            ("delay_sd_s", delay_sd_s),
            ("wind_sd_fraction", wind_sd_fraction),
            ("wind_from_sd_deg", wind_from_sd_deg),
            ("inclination_sd_deg", inclination_sd_deg),
            ("heading_sd_deg", heading_sd_deg),
            ("deployment_lag_sd_s", deployment_lag_sd_s),
            ("cg_lateral_sd_m", cg_lateral_sd_m),
            ("thrust_tilt_sd_deg", thrust_tilt_sd_deg),
            ("thrust_offset_sd_m", thrust_offset_sd_m),
            ("fin_angle_sd_deg", fin_angle_sd_deg),
        ];
        for (name, value) in &given {
            if !(value.is_finite() && *value >= 0.0) {
                return Err(error(format!(
                    "{name}={value}: a standard deviation is a finite number, at least 0"
                )));
            }
        }
        // The library's dispersion, the angles in radians, as `hpr mc` makes it.
        let dispersion = Dispersion {
            dry_mass_sd_fraction: mass_sd_fraction,
            cg_sd_m,
            drag_sd_fraction,
            impulse_sd_fraction,
            burn_time_sd_fraction,
            ejection_delay_sd_s: delay_sd_s,
            wind_speed_sd_fraction: wind_sd_fraction,
            wind_heading_sd_rad: wind_from_sd_deg.to_radians(),
            rail_elevation_sd_rad: inclination_sd_deg.to_radians(),
            rail_azimuth_sd_rad: heading_sd_deg.to_radians(),
            deployment_lag_sd_s,
            cg_lateral_sd_m,
            thrust_tilt_sd_rad: thrust_tilt_sd_deg.to_radians(),
            thrust_offset_sd_m,
            fin_incidence_sd_rad: fin_angle_sd_deg.to_radians(),
        };
        // A copy, so the rocket isn't held borrowed while the run flies without the GIL.
        let rocket = rocket.borrow().rocket.clone();
        // One slot for the run's functions, in every flight: the first exception stops the rest.
        let raised = Raised::default();
        let environment = environment.bound(py, &raised);
        let builder = hpr::Flight::builder(&rocket, &environment, rail_length_m)
            .inclination_deg(inclination_deg)
            .heading_deg(heading_deg)
            .tip_off(tip_off);
        let builder = with_drag(builder, drag_table, drag, &raised)?;
        // The nominal flight first, as `hpr mc` flies it: a rocket that can't fly at all is
        // refused with the library's error, not counted as `runs` failed flights.
        let ready = py.detach(|| {
            let nominal = builder.fly().map_err(|refused| refused.to_string())?;
            let inputs = builder.inputs().map_err(|refused| refused.to_string())?;
            let runner = Runner::new(inputs, dispersion).map_err(|refused| refused.to_string())?;
            let idle = runner.idle_scatters();
            Ok::<_, String>((nominal, runner, idle))
        });
        if let Some(raised) = raised.take() {
            return Err(raised);
        }
        let (nominal, runner, idle) = ready.map_err(error)?;
        let tally = IssueTally::default();
        let run = fly(py, &runner, &tally, seed, runs, &raised)?;
        if let Some(raised) = raised.take() {
            return Err(raised);
        }
        let issue_counts = tally.counts(nominal.issue_warnings(), &run);
        // Each scatter given that the run knows changes no flight, as a `UserWarning` (issue
        // #1220).
        let category = py.get_type::<pyo3::exceptions::PyUserWarning>();
        let calm =
            "the wind is calm at every height, and a calm wind scaled or turned is still calm";
        for scatter in idle {
            let (name, value, why) = match scatter {
                IdleScatter::EjectionDelay => (
                    "delay_sd_s",
                    delay_sd_s,
                    "no recovery device or separation fires on a motor's timed ejection delay",
                ),
                IdleScatter::WindSpeed => ("wind_sd_fraction", wind_sd_fraction, calm),
                IdleScatter::WindHeading => ("wind_from_sd_deg", wind_from_sd_deg, calm),
                IdleScatter::DeploymentLag => (
                    "deployment_lag_sd_s",
                    deployment_lag_sd_s,
                    "no recovery device deploys, so no lag is drawn",
                ),
                IdleScatter::FinIncidence => (
                    "fin_angle_sd_deg",
                    fin_angle_sd_deg,
                    "the airframe has no flat fins, and a pod's fins and tube fins take no angle",
                ),
            };
            let message =
                std::ffi::CString::new(format!("{name}={value:?} changes no flight: {why}"))
                    .map_err(error)?;
            PyErr::warn(py, &category, &message, 1)?;
        }
        Ok(Self {
            runs,
            seed,
            given,
            nominal: nominal.summary().clone(),
            issue_warnings: nominal.issue_warnings().to_vec(),
            issue_counts,
            failures: failures(&run),
            failed: run.failed().count(),
            table: RunTable::new(&run),
        })
    }

    /// How many flights the run flew, failed ones included.
    #[getter]
    fn runs(&self) -> u64 {
        self.runs
    }

    /// The run's seed.
    #[getter]
    fn seed(&self) -> u64 {
        self.seed
    }

    /// How many flights failed.
    #[getter]
    fn failed(&self) -> usize {
        self.failed
    }

    /// How many flights ran without an error: `runs` less `failed`. One that never left the rail
    /// is among them: its `termination` is `no_liftoff` or `stalled_on_rail`, and it has no apogee.
    #[getter]
    fn flown(&self) -> usize {
        self.table.rows() - self.failed
    }

    /// The failed flights, grouped by where they failed and why, as `hpr mc`'s JSON lists them.
    /// Each group is one dictionary, of:
    ///
    /// - `at`: `"inputs"`, making the flight's inputs from its draw, or `"flight"`, flying them.
    /// - `reason`, the first such flight's error, and `count`. Flights whose errors differ only in
    ///   a value they state, such as the mass each drew, are in one group.
    /// - `up_to`, the most of all the flights the same scatter could give that may fail so, at
    ///   95% confidence (the one-sided Clopper–Pearson upper bound on `count` of the flights).
    /// - `first_index`, the first such flight's row in the table.
    #[getter]
    fn failures<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_python(py, &self.failures)
    }

    /// Each standard deviation the run was given, by its argument's name, 0 for one not
    /// scattered.
    #[getter]
    fn dispersion<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let dispersion = PyDict::new(py);
        for (name, value) in &self.given {
            dispersion.set_item(name, value)?;
        }
        Ok(dispersion)
    }

    /// The nominal flight's summary, every input at its nominal value, as `Flight.summary` gives
    /// it.
    #[getter]
    fn nominal<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        to_python(py, &self.nominal)
    }

    /// The known issues the nominal flight meets, each a dictionary as `Flight.issue_warnings`
    /// gives it, and an empty list for a flight that meets none. A scattered flight can meet others,
    /// as one that passes a speed the nominal flight stays under does: `issue_counts` has them all.
    #[getter]
    fn issue_warnings<'py>(&self, py: Python<'py>) -> PyResult<Vec<Bound<'py, PyDict>>> {
        issue_warning_dicts(py, &self.issue_warnings)
    }

    /// The known issues the nominal flight or any scattered flight meets, as `hpr mc` warns of
    /// them. The nominal flight's come first, then the rest by the first flight that meets each.
    /// Each is a dictionary as `Flight.issue_warnings` gives it. Its figures are the nominal
    /// flight's, or flight `first_flight`'s where the nominal one doesn't meet it. Five more keys
    /// say how often it is met:
    ///
    /// - `nominal`, whether the nominal flight meets it.
    /// - `flights`, how many scattered flights that flew to the ground meet it.
    /// - `failed`, how many failed, or couldn't be asked for their issues: each may have met it.
    /// - `up_to`, the largest share of the flights this scatter could give that may meet it, at 95%
    ///   confidence. It is the one-sided Clopper–Pearson upper bound on `flights` and `failed` together.
    /// - `first_flight`, the row in the table of the first scattered flight that meets it, or `None`
    ///   where none does.
    ///
    /// Issue 1264 can be here twice, for a streamer past its drag's fit and for a motor's curve
    /// flown as measured, each counted on its own.
    #[getter]
    fn issue_counts<'py>(&self, py: Python<'py>) -> PyResult<Vec<Bound<'py, PyDict>>> {
        let warnings: Vec<IssueWarning> = self
            .issue_counts
            .iter()
            .map(|count| count.warning.clone())
            .collect();
        let dicts = issue_warning_dicts(py, &warnings)?;
        for (dict, count) in dicts.iter().zip(&self.issue_counts) {
            dict.set_item("nominal", count.nominal)?;
            dict.set_item("flights", count.flights)?;
            dict.set_item("failed", count.unread)?;
            dict.set_item("up_to", count.up_to)?;
            dict.set_item("first_flight", count.first_flight)?;
        }
        Ok(dicts)
    }

    /// The table's column names, in `hpr mc --export`'s order. First come `index`, `outcome`,
    /// `failed_at` and `reason`. Then come what each flight drew, such as `drag_scale`,
    /// `stage_1_dry_mass_scale` and `motor_1_impulse_scale`. Last comes what it came to, such as
    /// `apogee_m`, `landing_distance_m` and `flags`.
    #[getter]
    fn columns(&self) -> Vec<String> {
        self.names()
    }

    /// Whether the table has a column called `name`: `"apogee_m" in run`.
    fn __contains__(&self, name: &str) -> bool {
        self.table.column(name).is_some()
    }

    /// The column names, as `columns`: with `run[name]`, a run reads as a dictionary of arrays.
    fn keys(&self) -> Vec<String> {
        self.names()
    }

    /// The column names, one by one: `for name in run`.
    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        PyList::new(py, self.names())?
            .try_iter()
            .map(Bound::into_any)
    }

    /// The number of columns.
    fn __len__(&self) -> usize {
        self.table.columns().len()
    }

    /// One column as a new, read-only NumPy array, one value per flight: `run["apogee_m"]`.
    fn __getitem__<'py>(&self, py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
        let column = self.table.column(name).ok_or_else(|| {
            pyo3::exceptions::PyKeyError::new_err(format!(
                "no column `{name}`; MonteCarlo.columns lists them"
            ))
        })?;
        let array = match &column.values {
            Values::Integers(values) => {
                let array = PyArray1::from_slice(py, values);
                array.readwrite().make_nonwriteable();
                array.into_any()
            }
            Values::Numbers(values) => {
                let values: Vec<f64> = values.iter().map(|v| v.unwrap_or(f64::NAN)).collect();
                let array = PyArray1::from_vec(py, values);
                array.readwrite().make_nonwriteable();
                array.into_any()
            }
            Values::Text(values) => {
                let array = py
                    .import("numpy")?
                    .call_method1("array", (values.clone(),))?;
                array.getattr("flags")?.setattr("writeable", false)?;
                array
            }
        };
        Ok(array)
    }

    /// How a number column spreads over the run, as `hpr mc --json` gives the apogee's and the
    /// landing distance's: a dictionary of `attempted` (the flights tried), `count` (those with
    /// a value), `mean`, `standard_deviation` (`n - 1`), `min`, `p05`, `p50`, `p95` and `max`,
    /// over the flights with a value; each `None` when too few flights have one.
    /// `missing_up_to` is the most of all the flights the same scatter could give that may have no
    /// value, at 95% confidence (the one-sided Clopper–Pearson upper bound).
    ///
    /// A failed flight, or one without the figure, is left out of those but not forgotten.
    /// `p05_counting_missing` and `p95_counting_missing` are the 5th and 95th percentiles of
    /// every flight tried, each flight with no value placed past that end: the worst case the
    /// missing flights allow. They are `-inf` and `inf` when too many have no value for the rest
    /// to bound them, and `None` when every flight has one. NumPy's `nanpercentile` drops the
    /// missing flights instead, so it reads each tail short if they would have fallen beyond it.
    ///
    /// `upper_95_95` is Wilks's one-sided 95/95 upper tolerance bound: at 95% confidence, at least
    /// 95% of the flights this scatter could give lie at or below it. It is one of the run's largest
    /// values, the largest at 59 to 92 flights and the second largest at 93 to 123. A flight with
    /// no value counts as above it, so it is `inf` when too many have none, and `None` under 59
    /// flights, the fewest that give the bound. `lower_95_95` is the same on the low side, the bound
    /// for a stability margin. There a flight with no value counts as below it, so it is `-inf` when
    /// too many have none.
    fn spread<'py>(&self, py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyDict>> {
        let column = self.table.column(name).ok_or_else(|| {
            pyo3::exceptions::PyKeyError::new_err(format!(
                "no column `{name}`; MonteCarlo.columns lists them"
            ))
        })?;
        let Values::Numbers(values) = &column.values else {
            return Err(pyo3::exceptions::PyTypeError::new_err(format!(
                "`{name}` isn't a column of numbers"
            )));
        };
        let distribution =
            Distribution::new(values.iter().flatten().copied().collect(), values.len())
                .map_err(error)?;
        let summary = distribution.summary();
        let tail = |bound: Option<CountedQuantile>, end: f64| match bound {
            Some(CountedQuantile::Value(value)) => Some(value),
            Some(CountedQuantile::Unbounded) => Some(end),
            None => None,
        };
        let dict = PyDict::new(py);
        dict.set_item("attempted", summary.attempted)?;
        dict.set_item("count", summary.count)?;
        dict.set_item("missing_up_to", summary.missing_up_to)?;
        dict.set_item("mean", summary.mean)?;
        dict.set_item("standard_deviation", summary.standard_deviation)?;
        dict.set_item("min", summary.min)?;
        dict.set_item("p05", summary.p05)?;
        dict.set_item("p50", summary.p50)?;
        dict.set_item("p95", summary.p95)?;
        dict.set_item("max", summary.max)?;
        dict.set_item(
            "p05_counting_missing",
            tail(summary.p05_counting_missing, f64::NEG_INFINITY),
        )?;
        dict.set_item(
            "p95_counting_missing",
            tail(summary.p95_counting_missing, f64::INFINITY),
        )?;
        dict.set_item("upper_95_95", tail(summary.upper_95_95, f64::INFINITY))?;
        dict.set_item("lower_95_95", tail(summary.lower_95_95, f64::NEG_INFINITY))?;
        Ok(dict)
    }

    /// The table as CSV text, the bytes `hpr mc --export` writes for the same run. A header gives
    /// the columns in words, with their units in brackets: `apogee [m]` for `run["apogee_m"]`.
    /// Then comes one line per flight. Each number is in the shortest form that reads back to the
    /// same bits, and a missing one is an empty cell.
    ///
    /// The bytes match for a rocket read with `Rocket.from_file(..., recovery=True)`. `hpr mc`
    /// flies the file's recovery devices, and a rocket read without `recovery=True` flies none of
    /// them. Its table then has no column for their deployment lags, and its landings differ.
    fn to_csv(&self) -> PyResult<String> {
        self.table.csv().map_err(error)
    }

    fn __repr__(&self) -> String {
        format!(
            "MonteCarlo(runs={}, seed={}, failed={})",
            self.runs, self.seed, self.failed
        )
    }
}

impl MonteCarlo {
    fn names(&self) -> Vec<String> {
        self.table
            .columns()
            .iter()
            .map(|column| column.name.clone())
            .collect()
    }
}

/// The one-sided 95% Clopper–Pearson upper bound on `count` of `tried` flights, as `hpr mc` gives
/// it: 1, the bound that claims nothing, when no flight was tried.
fn upper_bound(count: usize, tried: usize) -> f64 {
    Share::of(count, 0, tried).map_or(1.0, |share| share.high_bound)
}

/// `run`'s failed flights, grouped by cause, in the order each first failed.
fn failures(run: &Run) -> Vec<Failure> {
    let tried = run.samples.len();
    run.failure_causes()
        .into_iter()
        .map(|cause| Failure {
            at: cause.at,
            reason: cause.reason,
            count: cause.count,
            up_to: upper_bound(cause.count, tried),
            first_index: cause.first_index,
        })
        .collect()
}
