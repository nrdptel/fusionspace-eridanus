//! Real flights: hpr against the altitude logs of RocketPy's example rockets, flown in the ERA5
//! weather of their day ([M2.3b][m2-3b], decision [ADR-082][adr-082]).
//!
//! Each [`RealFlight`] is a rocket RocketPy's documentation flies against its team's log. hpr flies
//! the same rocket (its design under `validation/designs/`, built from the example's inputs), on the
//! example's own thrust file with the example's burn options, from the example's rail and site, in
//! the ERA5 file the example reads, with hpr's own aerodynamics: the way a user would fly it. The
//! log is the reference.
//!
//! The logs, most of the thrust files and the full weather files carry their own terms, so they are
//! read from the pinned RocketPy checkout under the gitignored `refs/` and never committed. What is
//! committed is [`REPORT_JSON`] and [`REPORT_MD`]: per flight, the log's apogee and hpr's, the
//! apogee error, the altitude-trace RMS, and the SHA-256 of every file read. `cargo xtask
//! real-flights` writes them and `--check` flies them again; CI, which has no `refs/`, holds the
//! summary to the rows and the page to the data ([`RealFlightReport::check_consistent`]).
//!
//! What is compared, for each flight:
//!
//! - **Heights:** a barometric altimeter reads the standard atmosphere's altitude of the pressure
//!   it measures, less the pad's, not the height it climbed: on a warm day, less. So hpr's height
//!   is read the same way, from the ERA5 pressure at its center of mass, for a log whose
//!   [`Altimeter`] is barometric ([`Barometer`]), and taken as it is otherwise. Each
//!   log's height column is used as recorded.
//! - **Apogee:** the highest height in the log, read up to [`Log::until_s`] where the recovery's
//!   pressure transients would otherwise set it, against hpr's apogee read the same way. The error
//!   is hpr's less the log's, as a percentage of the log's.
//! - **Altitude-trace RMS:** the log's heights against hpr's over the ascent. The two clocks are
//!   aligned where each trace first reaches [`ALIGN_HEIGHT_M`], since a log's zero is its own
//!   (armed, launch detected, or power on) and not hpr's ignition. The RMS is over every log row from
//!   there until the first of the two apogees, hpr's heights linearly interpolated from a
//!   [`GRID_S`] grid of its dense output. The descent is not compared: its events (which parachute
//!   opened, when) are the team's, and one of these flights lost its main.
//!
//! Two diagnostic flights, not predictions, say where a miss may come from: the same flight on the
//! example's own drag, and where the example reshapes its thrust file, on the file as recorded.
//! Where a log keeps its pressure or the flight a satellite altitude, the report holds the
//! barometric reading against them. Each row carries the SHA-256 of its flight's entry in
//! [`FLIGHTS`], so CI sees an input change the report hasn't caught up with.
//!
//! The mean absolute apogee error is reported against the [`APOGEE_TARGET_PERCENT`] target of
//! `docs/VALIDATION.md`; it is a target, not a gate. A flight outside it is an outlier, and each
//! outlier carries its explanation in [`RealFlight::explanation`].
//!
//! [m2-3b]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-3b
//! [adr-082]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-082-real-flights-read-from-refs-compared-over-the-ascent-with-checked-explanations-2026-09-26

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use hpr_aero::DragTable;
pub use hpr_atmos::Barometer;
use hpr_atmos::{SoundingProfile, WindInterpolation};
use hpr_core::earth::Earth;
use hpr_core::geodesy::Geodetic;
use hpr_core::interp::{Extrapolation, Interpolation, Table1D};
use hpr_design::Rocket;
use hpr_io::era5::{Era5Profile, Era5Request, UtcTime};
use hpr_io::netcdf::NetCdf;
use hpr_sim::{
    Environment, EventKind, FlightMetrics, FlightSettings, FlightStep, Observer, Rail, SimError,
    Simulation,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::correction::{Correction, Variant};
use crate::predicted_first::ComparedPrediction;

/// The report, as data.
pub const REPORT_JSON: &str = "validation/reports/real-flights.json";

/// The report, as a page.
pub const REPORT_MD: &str = "validation/reports/real-flights.md";

/// What the real-flights page adds to [`ERA5_CREDIT`]: its three EuRoC 2022 flights read RocketPy's
/// EuRoC 2022 file as converted to the classic netCDF format (netCDF-3), since hpr's reader
/// refuses the netCDF-4 original; `validation/oracles/netcdf/euroc_2022.py` checks that the
/// conversion holds the file's geopotential, temperature and wind bit for bit.
pub const EUROC_2022_CONVERTED: &str = "EuRoC 2022's file is read as its classic-format (netCDF-3) \
     conversion, which holds the geopotential, temperature and wind of RocketPy's file bit for bit \
     (`validation/oracles/netcdf/euroc_2022.py`).";

/// The Copernicus attribution and the ERA5 citation that a page publishing results computed in
/// RocketPy's ERA5 files carries (#1095): the Copernicus license's credit lines, in the words the
/// guide's pages use for the same flights, and the dataset with its license, as
/// `THIRD-PARTY-NOTICES.md` names it. The real-flight and flight-residual reports print it under
/// *Sources*; the from-boost and public-predictions reports don't yet (#1481).
pub const ERA5_CREDIT: &str = "The ERA5 weather here is read from the files RocketPy's examples \
     read: generated using Copernicus Climate Change Service information 2026, \
     and contains modified Copernicus Climate Change Service information 2026. Neither the \
     European Commission nor ECMWF is responsible for any use that may be made of the Copernicus \
     information or data it contains. ERA5: Hersbach, H. et al. (2023), *ERA5 hourly data on \
     pressure levels from 1940 to present*, Copernicus Climate Change Service (C3S) Climate Data \
     Store (CDS), <https://doi.org/10.24381/cds.bd0915c6>, licensed CC BY 4.0 \
     (<https://creativecommons.org/licenses/by/4.0/>).";

/// The pinned RocketPy checkout the logs, thrust files and weather files are read from.
pub const ROCKETPY: &str = "refs/rocketpy";

/// The design fixture that records each example's own thrust file and burn options.
pub const MASS_FIXTURE: &str = "validation/fixtures/design/rocketpy-rocket-mass.json";

/// The target for the mean absolute apogee error, per cent (`docs/VALIDATION.md`, "Principles").
pub const APOGEE_TARGET_PERCENT: f64 = 5.0;

/// The height each trace's clock is aligned at, m above its start.
///
/// High enough to be past the pad's noise and the rail in every log here (the longest rail is
/// 12 m), low enough to be inside the first second of flight.
pub const ALIGN_HEIGHT_M: f64 = 30.0;

/// The spacing of hpr's heights the trace is compared against, s.
pub const GRID_S: f64 = 0.01;

/// How long hpr flies past the log's apogee before it stops, s: past any apogee within reach.
const PAST_APOGEE_S: f64 = 30.0;

/// Where a flight's altitude log is and how to read it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Log {
    /// The CSV file, under `refs/rocketpy/data/rockets/`.
    pub file: &'static str,
    /// Header lines before the first row.
    pub header_lines: usize,
    /// The column of time, s (zero-based).
    pub time_column: usize,
    /// The column of height above the pad (zero-based), used as recorded.
    pub height_column: usize,
    /// Meters per unit of the height column.
    pub meters_per_unit: f64,
    /// Rows after this time are not read, s: where the log stops recording the rocket's height,
    /// at an ejection charge's pressure transient past apogee or a corrupted end. The flight's
    /// [`RealFlight::note`] says which.
    pub until_s: Option<f64>,
    /// What measured the height, and so what of hpr's flight it is compared with.
    pub altimeter: Altimeter,
    /// The column of the pressure the height was read from, and pascals per unit, where the log
    /// keeps it: the report gives how far the height column is from the standard atmosphere's
    /// reading of it.
    pub pressure: Option<(usize, f64)>,
    /// The flight's satellite (GNSS) altitude, where it logged one: a geometric height to hold the
    /// barometric reading against.
    pub gnss: Option<Gnss>,
}

/// Where a flight's satellite altitude is and how to read it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gnss {
    /// The CSV file, under `refs/rocketpy/data/rockets/`.
    pub file: &'static str,
    /// Header lines before the first row.
    pub header_lines: usize,
    /// The column of time, s (zero-based).
    pub time_column: usize,
    /// The column of altitude (zero-based); its first row is the pad's.
    pub altitude_column: usize,
    /// Meters per unit of the altitude column.
    pub meters_per_unit: f64,
}

/// What a log's height is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Altimeter {
    /// A barometric altimeter's: the pressure's altitude in the standard atmosphere less the pad's
    /// ([`hpr_atmos::Ussa76::pressure_altitude_m`]). On a day warmer than the standard it reads
    /// less than the height climbed. hpr's is read the same way, from the ERA5 pressure at its
    /// center of mass.
    Barometric(&'static str),
    /// Taken as barometric, read as [`Altimeter::Barometric`], without evidence of how its height
    /// was made.
    AssumedBarometric(&'static str),
    /// A height above the pad in meters, compared with hpr's as it is.
    Height(&'static str),
}

/// The altimeter of a public flight compared with its log, by its id, and whether the flight was
/// predicted first: one of [`FLIGHTS`], or of [`crate::public_predictions::NEW_FLIGHTS`] or
/// [`crate::public_predictions::DESIGN_FILE_FLIGHTS`]. `None` for any other id.
#[must_use]
pub fn altimeter_of(id: &str) -> Option<(Altimeter, bool)> {
    use crate::public_predictions::{DESIGN_FILE_FLIGHTS, NEW_FLIGHTS};
    FLIGHTS
        .iter()
        .find(|flight| flight.id == id)
        .map(|flight| (flight.log.altimeter, false))
        .or_else(|| {
            NEW_FLIGHTS
                .iter()
                .find(|flight| flight.id == id)
                .map(|flight| (flight.reference.altimeter, true))
        })
        .or_else(|| {
            DESIGN_FILE_FLIGHTS
                .iter()
                .find(|flight| flight.id == id)
                .map(|flight| (flight.reference.altimeter, true))
        })
}

/// The ids of the public flights whose altimeter is [`Altimeter::AssumedBarometric`], in their
/// declarations' order: those predicted first when `predicted_first`, else those compared first.
#[must_use]
pub fn assumed_altimeters(predicted_first: bool) -> Vec<&'static str> {
    use crate::public_predictions::{DESIGN_FILE_FLIGHTS, NEW_FLIGHTS};
    let assumed = |altimeter: Altimeter| matches!(altimeter, Altimeter::AssumedBarometric(_));
    if predicted_first {
        NEW_FLIGHTS
            .iter()
            .filter(|flight| assumed(flight.reference.altimeter))
            .map(|flight| flight.id)
            .chain(
                DESIGN_FILE_FLIGHTS
                    .iter()
                    .filter(|flight| assumed(flight.reference.altimeter))
                    .map(|flight| flight.id),
            )
            .collect()
    } else {
        FLIGHTS
            .iter()
            .filter(|flight| assumed(flight.log.altimeter))
            .map(|flight| flight.id)
            .collect()
    }
}

impl Altimeter {
    /// The kind's name in the report.
    #[must_use]
    pub fn kind(self) -> &'static str {
        match self {
            Self::Barometric(_) => "barometric",
            Self::AssumedBarometric(_) => "barometric, assumed",
            Self::Height(_) => "height",
        }
    }

    /// Where the kind comes from, in words.
    #[must_use]
    pub fn evidence(self) -> &'static str {
        match self {
            Self::Barometric(text) | Self::AssumedBarometric(text) | Self::Height(text) => text,
        }
    }
}

/// The drag the example flies, as its notebook gives it: the second, diagnostic flight's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExampleDrag {
    /// One `C_D`, power off and on.
    Constant(f64),
    /// `(Mach, C_D)` knots, linear between and held outside; power on is `power_on_factor` times.
    Knots {
        /// The knots, in increasing Mach number.
        points: &'static [(f64, f64)],
        /// Power on, as a multiple of power off.
        power_on_factor: f64,
    },
    /// `(Mach, C_D)` CSV files under `refs/rocketpy/data/rockets/`, linear and held outside,
    /// optionally scaled so power off reads `C_D` at a Mach number.
    Files {
        /// The power-off curve.
        power_off: &'static str,
        /// The power-on curve.
        power_on: &'static str,
        /// `(Mach, C_D)` the power-off curve is scaled to pass through, with the power-on
        /// curve scaled by the same factor.
        scaled_to: Option<(f64, f64)>,
    },
}

/// Why a flight's apogee misses the log's by more than [`APOGEE_TARGET_PERCENT`]: a claim the
/// report's own numbers are checked against ([`RealFlightReport::check_consistent`]), so a change
/// that makes it false fails the check, with the words that argue it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Explanation {
    /// Within the target: nothing to explain.
    None,
    /// Consistent with hpr's drag: on the example's own drag the apogee is within the target, and
    /// on the thrust file as recorded, where there is that flight, it is not.
    Drag(&'static str),
    /// Consistent with the motor's impulse: on the thrust file as recorded, without the reshape
    /// the example applies, the apogee is within the target, and on the example's own drag it is
    /// not.
    Thrust(&'static str),
}

impl Explanation {
    /// The claim's name in the report, empty for none.
    #[must_use]
    pub fn kind(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Drag(_) => "drag",
            Self::Thrust(_) => "thrust",
        }
    }

    /// The words that argue it, empty for none.
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Drag(text) | Self::Thrust(text) => text,
        }
    }
}

/// One logged flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RealFlight {
    /// The flight's id in the report.
    pub id: &'static str,
    /// The rocket, the team and the event, in words.
    pub title: &'static str,
    /// The design flown, by file stem under `validation/designs/`, which is also its case name in
    /// [`MASS_FIXTURE`].
    pub design: &'static str,
    /// Where the example's site, weather, rail and log come from, in RocketPy 1.13.0's notebook.
    pub source: &'static str,
    /// The site: latitude and longitude, degrees, and elevation above sea level, m, as the example
    /// gives them.
    pub site: (f64, f64, f64),
    /// The ERA5 file, under `refs/rocketpy/data/weather/`.
    pub weather: &'static str,
    /// The launch time the example reads the weather at, UTC: year, month, day, hour.
    pub utc: (i32, u32, u32, u32),
    /// The rail: length, m; inclination from the horizontal and heading from north, degrees.
    pub rail: (f64, f64, f64),
    /// The log.
    pub log: Log,
    /// The example's own drag, flown on the example's radius as a diagnostic.
    pub example_drag: ExampleDrag,
    /// Where the example's drag comes from, in the notebook.
    pub example_drag_source: &'static str,
    /// What about this flight's inputs departs from its day, in words; empty when nothing does.
    pub note: &'static str,
    /// Why hpr's apogee misses the log's by more than [`APOGEE_TARGET_PERCENT`], when it does.
    pub explanation: Explanation,
}

/// The flights, in the order the report lists them.
///
/// Each site, time, rail and log is the example notebook's (`docs/examples/<name>_flight_sim.ipynb`
/// in RocketPy 1.13.0, cited per flight). A notebook that gives a time zone gives local time; the
/// UTC hour here is that time converted (Mountain Daylight Time is UTC−6, Western European Summer
/// Time UTC+1).
pub const FLIGHTS: [RealFlight; 7] = [
    RealFlight {
        id: "bella-lui",
        title: "Bella Lui, EPFL Rocket Team, 2020 (K828FJ)",
        design: "rocketpy-bella-lui",
        source: "bella_lui_flight_sim.ipynb:109-111 (rail), :139-153 (site, date), :761-765 (log)",
        site: (47.213476, 9.003336, 407.0),
        weather: "bella_lui_weather_data_ERA5.nc",
        utc: (2020, 2, 22, 13),
        rail: (4.2, 89.0, 45.0),
        log: Log {
            file: "EPFL_Bella_Lui/bella_lui_flight_data_filtered.csv",
            header_lines: 1,
            time_column: 2,
            height_column: 3,
            meters_per_unit: 1.0,
            until_s: None,
            altimeter: Altimeter::AssumedBarometric(
                "the team's own avionics, filtered by a method the example doesn't record: \
                 barometric assumed, as hobby altimeters are",
            ),
            pressure: None,
            gnss: None,
        },
        example_drag: ExampleDrag::Knots {
            points: &[
                (0.01, 0.51),
                (0.02, 0.46),
                (0.04, 0.43),
                (0.28, 0.43),
                (0.29, 0.44),
                (0.45, 0.44),
                (0.49, 0.46),
            ],
            power_on_factor: 1.0,
        },
        example_drag_source: "bella_lui_flight_sim.ipynb:94-95, :453-484 (power off and on, times 1)",
        note: "",
        explanation: Explanation::None,
    },
    RealFlight {
        id: "ndrt-2020",
        title: "NDRT 2020, Notre Dame Rocketry Team (L1395)",
        design: "rocketpy-ndrt-2020-nose-to-tail",
        source: "ndrt_2020_flight_sim.ipynb:115-117 (rail), :148-153 (site, date), :679-683 (log)",
        site: (41.775447, -86.572467, 206.0),
        weather: "ndrt_2020_weather_data_ERA5.nc",
        utc: (2020, 2, 23, 16),
        rail: (3.353, 90.0, 181.0),
        log: Log {
            file: "NDRT_2020/ndrt_2020_flight_data.csv",
            header_lines: 1,
            time_column: 3,
            height_column: 4,
            meters_per_unit: 0.3048,
            until_s: None,
            altimeter: Altimeter::Barometric(
                "a Featherweight Raven (RocketPy's tests/acceptance/test_ndrt_2020_rocket.py:190), \
                 a barometric altimeter, in feet above the pad",
            ),
            pressure: None,
            gnss: None,
        },
        example_drag: ExampleDrag::Constant(0.44),
        example_drag_source: "ndrt_2020_flight_sim.ipynb:91 and :316-317 (the drag coefficient, power off and on)",
        note: "",
        explanation: Explanation::Drag(
            "consistent with hpr's drag. On the example's own drag, a constant 0.44 the notebook \
             gives no source for, the apogee is within the target. hpr's own drag is lower, as the \
             predicted-mode comparison with RocketPy flying the same constant found (+9.4% in \
             apogee), and the design's fin edges and finish are placeholders, since the example \
             records none.",
        ),
    },
    RealFlight {
        id: "prometheus-2022",
        title: "Prometheus, Western Engineering, Spaceport America Cup 2022 (M1520)",
        design: "rocketpy-prometheus-2022-generic-motor",
        source: "prometheus_2022_flight_sim.ipynb:65-70 (site, date), :401-406 (rail), :508-526 \
                 (log)",
        site: (32.939377, -106.911986, 1401.0),
        weather: "spaceport_america_pressure_levels_2023_hourly.nc",
        utc: (2023, 6, 24, 15),
        rail: (5.18, 80.0, 75.0),
        log: Log {
            file: "prometheus/2022-06-24-serial-5115-flight-0001-TeleMetrum.csv",
            header_lines: 1,
            time_column: 4,
            height_column: 10,
            meters_per_unit: 1.0,
            until_s: Some(29.58),
            altimeter: Altimeter::Barometric(
                "an Altus Metrum TeleMetrum: its height column is the standard atmosphere's \
                 altitude of its pressure column less the first row's (the gap is below)",
            ),
            pressure: Some((8, 1.0)),
            gnss: Some(Gnss {
                file: "prometheus/2022-06-24-serial-5115-flight-0001-TeleMetrum.csv",
                header_lines: 1,
                time_column: 4,
                altitude_column: 21,
                meters_per_unit: 1.0,
            }),
        },
        example_drag: ExampleDrag::Knots {
            points: &[
                (0.15, 0.422),
                (0.45, 0.38),
                (0.77, 0.32),
                (0.82, 0.3),
                (0.88, 0.3),
                (0.94, 0.32),
                (0.99, 0.37),
                (1.04, 0.44),
                (1.24, 0.43),
                (1.33, 0.42),
                (1.49, 0.39),
            ],
            power_on_factor: 1.02,
        },
        example_drag_source: "prometheus_2022_flight_sim.ipynb:224-261 (`prometheus_cd_at_ma` from Mach 0.15, where it \
                              starts to change, and power on 1.02 times it)",
        note: "flown in the weather of 24 June 2023, a year after the flight, as RocketPy's example \
               flies it: RocketPy has no ERA5 file of the day. The log is read to 29.58 s: a \
               pressure transient then drops the reading 600 m and returns it 8 m above the \
               highest reading before",
        explanation: Explanation::Drag(
            "consistent with hpr's drag. On the example's own drag, the team's table from Mach \
             0.15, the apogee is within the target. The reading is built on weather a year off \
             the flight's day (the note). Against the satellite heights, hpr's conversion reads \
             1 to 2 points below the altimeter here and on Juno III, which flew in its own day's \
             weather, so the wrong day's share of the miss can't be told apart.",
        ),
    },
    RealFlight {
        id: "juno-iii",
        title: "Juno III, Projeto Jupiter, Spaceport America Cup 2023 (the team's motor)",
        design: "rocketpy-juno-iii",
        source: "juno3_flight_sim.ipynb:54-67 (site, date), :448-456 (rail), :543-553 (log)",
        site: (32.939377, -106.911986, 1480.0),
        weather: "spaceport_america_pressure_levels_2023_hourly.nc",
        utc: (2023, 6, 23, 23),
        rail: (5.2, 85.0, 105.0),
        log: Log {
            file: "juno3/cots_altimeter.csv",
            header_lines: 1,
            time_column: 0,
            height_column: 1,
            meters_per_unit: 1.0,
            until_s: Some(24.60),
            altimeter: Altimeter::Barometric(
                "a Missile Works RRC3 (juno3/README.txt:21): its height column is the standard \
                 atmosphere's altitude of its pressure column less the first row's (the gap is \
                 below)",
            ),
            pressure: Some((2, 100.0)),
            gnss: Some(Gnss {
                file: "juno3/cots_GNSS.csv",
                header_lines: 1,
                time_column: 0,
                altitude_column: 1,
                meters_per_unit: 0.3048,
            }),
        },
        example_drag: ExampleDrag::Files {
            power_off: "juno3/drag_curve.csv",
            power_on: "juno3/drag_curve.csv",
            scaled_to: Some((0.6, 0.38)),
        },
        example_drag_source: "juno3_flight_sim.ipynb:244-251, :356-359 (`drag_curve.csv`, scaled to 0.38 at Mach 0.6 \
                              \"from CFD analysis\")",
        note: "the log is read to 24.60 s, as it levels off: a pressure transient there dips the \
               reading by 94 m, then lifts it 62 m above the level within 0.3 s, to the 3213.4 m \
               the team reports as its apogee, and the record's last two rows are corrupt. At the cut the \
               log's own velocity column still reads 17.5 m/s up, so its apogee may be 10 m to \
               20 m low. The thrust file's last five points are negative (-6.8 to -47.3 N); hpr, \
               which refuses a negative thrust, reads them as zero, and RocketPy's flight holds \
               its thrust at zero too",
        explanation: Explanation::Thrust(
            "consistent with the motor's impulse. The notebook reshapes the team's own motor \
             curve (`mandioca_thrust_curve.csv`) to 5.8 s and 8800 N s, 4.9% less than the file; \
             on the file as recorded the apogee is within the target, and on the team's drag it \
             is not.",
        ),
    },
    RealFlight {
        id: "cavour",
        title: "Cavour, Politecnico di Torino, EuRoC 2023 (L995)",
        design: "rocketpy-cavour",
        source: "cavour_flight_sim.ipynb:125-132 (site, date), :314-315 (rail), :379-389 (log)",
        site: (39.388692, -8.287814, 150.0),
        weather: "euroc_2023_all_windows.nc",
        utc: (2023, 10, 13, 12),
        rail: (12.0, 84.0, 133.0),
        log: Log {
            file: "polito/altimeter_cavour.csv",
            header_lines: 1,
            time_column: 0,
            height_column: 1,
            meters_per_unit: 1.0,
            until_s: Some(23.6),
            altimeter: Altimeter::AssumedBarometric(
                "the CATS Vega EuRoC 2023 required, its radio telemetry: the Kalman filter's \
                 height from a barometer and an accelerometer, sent in whole meters cut toward \
                 zero (as matched on its sister flights' logs), with no pressure; barometric \
                 assumed",
            ),
            pressure: None,
            gnss: None,
        },
        example_drag: ExampleDrag::Files {
            power_off: "polito/drag_coefficient_power_off.csv",
            power_on: "polito/drag_coefficient_power_on.csv",
            scaled_to: None,
        },
        example_drag_source: "cavour_flight_sim.ipynb:250-251",
        note: "the log is read to 23.6 s, the first row the team's ground-station log tags \
               Drogue: past it, the radio telemetry's filtered height rises 8 m in 0.2 s, to \
               2789 m, faster than the rocket can climb and about 2 s before the drogue \
               channel's continuity is first lost (25.6 s); the coast's peak before it is 2785 m",
        explanation: Explanation::Drag(
            "consistent with hpr's drag. On the example's own curves, labeled RASAero II, the \
             apogee is within the target. hpr's drag is below them: at Mach 0.3, 4.7% below power \
             off and 4.6% below power on, a gap that grows to 19% at Mach 0.85 (the aerodynamics \
             page's comparison; its cause is open), and the design's fin edges are placeholders, since the example \
             records none.",
        ),
    },
    RealFlight {
        id: "genesis",
        title: "Genesis, EuRoC 2023 (L995)",
        design: "rocketpy-genesis",
        source: "genesis_flight_sim.ipynb:124-131 (site, date), :326-327 (rail), :391-406 (log)",
        site: (39.38895, -8.28837, 160.0),
        weather: "euroc_2023_all_windows.nc",
        utc: (2023, 10, 12, 13),
        rail: (12.0, 84.0, 133.0),
        log: Log {
            file: "genesis/flight_data_faraday.csv",
            header_lines: 1,
            time_column: 0,
            height_column: 1,
            meters_per_unit: 1.0,
            until_s: None,
            altimeter: Altimeter::AssumedBarometric(
                "a filtered estimate (`filtered_altitude_AGL`), probably the CATS Vega's \
                 barometer and accelerometer Kalman filter: barometric assumed",
            ),
            pressure: None,
            gnss: None,
        },
        example_drag: ExampleDrag::Files {
            power_off: "genesis/drag_coefficient_power_off.csv",
            power_on: "genesis/drag_coefficient_power_on.csv",
            scaled_to: None,
        },
        example_drag_source: "genesis_flight_sim.ipynb:241-242",
        note: "",
        explanation: Explanation::Drag(
            "consistent with hpr's drag. On the example's own curves the apogee is within the \
             target; the design's fin edges and finish are placeholders, since the example \
             records none.",
        ),
    },
    RealFlight {
        id: "lince",
        title: "Lince, EuRoC 2023 (M1101)",
        design: "rocketpy-lince",
        source: "lince_flight_sim.ipynb:123-129 (site, date), :432-437 (rail), :609-619 (log)",
        site: (39.3897, -8.288964, 158.0),
        weather: "euroc_2023_all_windows.nc",
        utc: (2023, 10, 12, 10),
        rail: (12.0, 84.0, 133.0),
        log: Log {
            file: "lince/main_data.csv",
            header_lines: 1,
            time_column: 0,
            height_column: 1,
            meters_per_unit: 1.0,
            until_s: Some(26.80),
            altimeter: Altimeter::AssumedBarometric(
                "a filtered estimate (`filtered_altitude_AGL`, as Genesis's) from a computer \
                 the example doesn't name: barometric assumed",
            ),
            pressure: None,
            gnss: None,
        },
        example_drag: ExampleDrag::Files {
            power_off: "lince/drag_coefficient_power_off.csv",
            power_on: "lince/drag_coefficient_power_on.csv",
            scaled_to: None,
        },
        example_drag_source: "lince_flight_sim.ipynb:240-241",
        note: "the log is read to 26.80 s: past it, as the recovery fires, the filtered height swings \
               by hundreds of meters, up to 3668.5 m; its highest reading before is the 3587 m \
               the team reports as its apogee",
        explanation: Explanation::None,
    },
];

/// Why a real flight could not be read, flown or reported.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RealFlightError {
    /// A file could not be read.
    #[error("{what} {path}: {source}")]
    Io {
        /// What was being read.
        what: &'static str,
        /// The file.
        path: String,
        /// The error.
        #[source]
        source: std::io::Error,
    },
    /// A file's content is not what the flight needs.
    #[error("{flight}: {what}")]
    Input {
        /// The flight.
        flight: String,
        /// What is wrong, in words.
        what: String,
    },
    /// hpr could not fly it.
    #[error("{flight}: {source}")]
    Sim {
        /// The flight.
        flight: String,
        /// The error.
        #[source]
        source: SimError,
    },
}

/// A file read and its SHA-256.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileRead {
    /// Its path, relative to the repository root.
    pub path: String,
    /// Its SHA-256, in hex.
    pub sha256: String,
}

/// One flight's result, as the report keeps it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlightRow {
    /// The flight's id.
    pub id: String,
    /// The rocket, team and event.
    pub title: String,
    /// The design flown.
    pub design: String,
    /// The notebook lines the inputs come from.
    pub source: String,
    /// The log, the thrust file, the weather file and the design, with their digests.
    pub files: Vec<FileRead>,
    /// The launch time the weather is read at, UTC, ISO 8601.
    pub weather_time_utc: String,
    /// The log's rows read.
    pub log_rows: usize,
    /// The time past which the log is not read, s ([`Log::until_s`]).
    pub log_until_s: Option<f64>,
    /// What measured the log's height ([`Altimeter::kind`]).
    pub altimeter: String,
    /// Where that comes from.
    pub altimeter_evidence: String,
    /// The log's apogee: its highest reading, m.
    pub log_apogee_m: f64,
    /// hpr's apogee as the log's altimeter would read it, m: above its center of mass's starting
    /// height, or for a barometric log, the pressure altitude of the ERA5 pressure there less the
    /// start's.
    pub hpr_apogee_m: f64,
    /// hpr's apogee above its center of mass's starting height, m, whatever the altimeter.
    pub hpr_height_apogee_m: f64,
    /// hpr's less the log's, per cent of the log's.
    pub apogee_error_percent: f64,
    /// The time from the alignment height to apogee in the log, s.
    pub log_time_to_apogee_s: f64,
    /// The same in hpr, s.
    pub hpr_time_to_apogee_s: f64,
    /// The RMS of hpr's heights less the log's over the ascent, m.
    pub trace_rms_m: f64,
    /// That RMS as a percentage of the log's apogee.
    pub trace_rms_percent: f64,
    /// hpr's largest Mach number over the flight compared, in the ERA5 air: what the accuracy
    /// census classes the flight's speed by (subsonic below 0.8, supersonic above 1.2).
    pub hpr_max_mach: f64,
    /// The log rows the RMS is over.
    pub trace_rows: usize,
    /// The thrust hpr flew, as a total impulse, N s.
    pub total_impulse_ns: f64,
    /// The impulse added by reading the thrust file's negative points as zero, N s.
    pub negative_thrust_zeroed_ns: f64,
    /// Where the example's drag comes from.
    pub example_drag_source: String,
    /// hpr's apogee on the example's drag, m.
    pub example_drag_apogee_m: f64,
    /// Its error against the log's, per cent.
    pub example_drag_apogee_error_percent: f64,
    /// Its trace RMS against the log's, m.
    pub example_drag_trace_rms_m: f64,
    /// For an example that reshapes its thrust file, the second diagnostic: the file flown as
    /// recorded.
    pub recorded_thrust: Option<RecordedThrust>,
    /// For a log that keeps its pressure: the largest gap between its height column and the
    /// standard atmosphere's reading of that pressure less the first row's, over the rows read, m.
    pub pressure_reading_max_m: Option<f64>,
    /// For a log that keeps its pressure: the same gap with its sign, the height column less the
    /// standard atmosphere's reading, at the first of those rows with the highest height, m.
    /// Negative where the altimeter's own formula reads below the standard's.
    pub pressure_reading_apogee_m: Option<f64>,
    /// For a flight that logged a satellite altitude: its highest above its first row, m.
    pub gnss_apogee_m: Option<f64>,
    /// The SHA-256 of the flight's entry in [`FLIGHTS`] as Rust's `Debug` prints it: every input
    /// the code gives it, so CI sees a changed one. `Debug` output may change with a Rust
    /// release; CI then flags every row, and `cargo xtask real-flights` rewrites them.
    pub inputs_sha256: String,
    /// What departs from the day, in words.
    pub note: String,
    /// What the explanation claims ([`Explanation::kind`]), empty when there is none.
    pub explanation_kind: String,
    /// Why the apogee misses by more than the target, when it does.
    pub explanation: String,
}

/// The flight on the thrust file as recorded, without the example's reshape.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecordedThrust {
    /// The total impulse flown, N s: the file's, negative points read as zero, clipped at the
    /// example's burn time where it gives one.
    pub impulse_ns: f64,
    /// hpr's apogee, read as the log's altimeter reads, m.
    pub apogee_m: f64,
    /// Its error against the log's, per cent.
    pub apogee_error_percent: f64,
}

/// The mean apogee errors over some of the report's flights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Means {
    /// The flights the means are over.
    pub flights: usize,
    /// The mean of their absolute apogee errors, per cent.
    pub mean_absolute_apogee_error_percent: f64,
    /// The mean of their apogee errors with their signs, per cent.
    pub mean_apogee_error_percent: f64,
}

impl Means {
    /// The means of `errors`, summed in their order; zeros over no flights.
    fn of(errors: impl Iterator<Item = f64>) -> Self {
        let (mut flights, mut absolute, mut signed) = (0_usize, 0.0, 0.0);
        for error in errors {
            flights += 1;
            absolute += error.abs();
            signed += error;
        }
        let n = flights.max(1) as f64;
        Self {
            flights,
            mean_absolute_apogee_error_percent: absolute / n,
            mean_apogee_error_percent: signed / n,
        }
    }
}

/// What the report sums up: over every flight, the seven compared as soon as they were flown
/// ([`RealFlightReport::flights`]) and the five predicted first
/// ([`RealFlightReport::predicted_first`]), unless a field says otherwise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    /// Flights compared.
    pub flights: usize,
    /// The mean of the absolute apogee errors, per cent.
    pub mean_absolute_apogee_error_percent: f64,
    /// The target it is reported against, per cent.
    pub target_percent: f64,
    /// Whether the mean is at or below the target.
    pub within_target: bool,
    /// The mean apogee error with its sign, per cent: a bias shows here.
    pub mean_apogee_error_percent: f64,
    /// The mean absolute apogee error were every log a height, not a barometric reading, per cent:
    /// how much the altimeters' readings matter.
    pub mean_absolute_height_apogee_error_percent: f64,
    /// The mean absolute apogee error with only the logs known to be barometric read so and the
    /// assumed ones as heights, per cent.
    pub mean_absolute_known_barometric_apogee_error_percent: f64,
    /// The flights whose apogee misses by more than the target.
    pub outliers: Vec<String>,
    /// The largest trace RMS as a percentage of its log's apogee, over the flights compared
    /// with a trace: [`RealFlightReport::flights`].
    pub max_trace_rms_percent: f64,
    /// The mean absolute apogee error on each example's own drag, per cent, over the flights
    /// that diagnostic is flown for: [`RealFlightReport::flights`].
    pub example_drag_mean_absolute_apogee_error_percent: f64,
    /// Over the flights compared as soon as they were flown ([`RealFlightReport::flights`]).
    pub compared_first: Means,
    /// Over the flights whose predictions were merged before their logs were compared
    /// ([`RealFlightReport::predicted_first`]).
    pub predicted_first: Means,
    /// Over the flights tagged, when their predictions were merged, as having every input
    /// traced to its record, as [the decision to predict first][adr-328] asks (its §1b). A
    /// flight compared first was compared before tags existed and carries none, so it is not
    /// counted here ([ADR-342][adr-342]).
    ///
    /// [adr-328]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0328-the-2026-11-08-review-twelve-public-flights-predictions-first.md
    /// [adr-342]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0342-the-errors-before-the-remaining-openrocket-parity-probes.md
    pub traced: Means,
    /// Over the flights flown in ERA5 weather: all but those flown as a stored simulation.
    pub era5_weather: Means,
    /// Over every flight with each revised prediction replaced by the one first merged; `None`
    /// when no prediction has been revised, and the means above are then the merged
    /// predictions' to the digit their page printed.
    pub on_merged_predictions: Option<Means>,
}

/// The real-flight report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RealFlightReport {
    /// What wrote it.
    pub generated_by: String,
    /// The alignment height, m.
    pub align_height_m: f64,
    /// The grid hpr's heights are kept on, s.
    pub grid_s: f64,
    /// Each flight compared as soon as it was flown, with its trace and its diagnostics.
    pub flights: Vec<FlightRow>,
    /// Each flight whose prediction was merged before its log was compared
    /// ([`crate::predicted_first`]).
    pub predicted_first: Vec<ComparedPrediction>,
    /// Each flight's comparison error and the numerical part of its validation uncertainty, the
    /// flights compared first and then those predicted first
    /// ([`crate::validation_uncertainty`]; [the decision that splits the validation
    /// uncertainty][adr-373]).
    ///
    /// [adr-373]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0373-m1-14b7-in-three-the-numerical-part-first.md
    pub validation_uncertainty: Vec<crate::validation_uncertainty::UncertaintyRow>,
    /// The summary, computed from the rows.
    pub summary: Summary,
}

/// The bytes of the file at `relative` under `root`, `what` naming why it is read.
///
/// # Errors
///
/// [`RealFlightError`] if it can't be read.
pub fn read_bytes(
    root: &Path,
    relative: &str,
    what: &'static str,
) -> Result<Vec<u8>, RealFlightError> {
    let path = root.join(relative);
    fs::read(&path).map_err(|source| RealFlightError::Io {
        what,
        path: path.display().to_string(),
        source,
    })
}

/// The SHA-256 of `bytes`, in lower-case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

/// Each row's `columns`, in file order: a row is split at commas and each column trimmed and
/// parsed, and a row where one doesn't parse as a finite number is skipped.
fn read_rows(text: &str, header_lines: usize, columns: &[usize]) -> Vec<Vec<f64>> {
    text.lines()
        .skip(header_lines)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split(',').map(str::trim).collect();
            columns
                .iter()
                .map(|&column| {
                    fields
                        .get(column)
                        .and_then(|field| field.parse::<f64>().ok())
                        .filter(|value| value.is_finite())
                })
                .collect::<Option<Vec<f64>>>()
        })
        .collect()
}

/// A log's rows as (time, height in meters), in file order.
///
/// Each row is split at commas and the two columns trimmed and parsed; a row where either doesn't
/// parse as a number is skipped (NDRT 2020's altitude columns end before its acceleration columns
/// do). Rows past [`Log::until_s`] are not read.
///
/// # Errors
///
/// [`RealFlightError::Input`] if fewer than two rows are read, or times decrease.
pub fn parse_log(id: &str, log: &Log, text: &str) -> Result<Vec<(f64, f64)>, RealFlightError> {
    let rows: Vec<(f64, f64)> = read_rows(
        text,
        log.header_lines,
        &[log.time_column, log.height_column],
    )
    .into_iter()
    .take_while(|row| log.until_s.is_none_or(|until| row[0] <= until))
    .map(|row| (row[0], row[1] * log.meters_per_unit))
    .collect();
    let input = |what: String| RealFlightError::Input {
        flight: id.to_owned(),
        what,
    };
    if rows.len() < 2 {
        return Err(input(format!(
            "the log {} has {} rows",
            log.file,
            rows.len()
        )));
    }
    if let Some(i) = rows.windows(2).position(|w| w[1].0 < w[0].0) {
        return Err(input(format!(
            "the log {}'s time goes back at row {}",
            log.file,
            i + 1
        )));
    }
    Ok(rows)
}

/// A thrust file as RocketPy 1.13.0 reads it, with the example's burn options.
///
/// - An `.eng` file (`Motor.import_eng`, rocketpy/motors/motor.py:1130-1150): `;` starts a
///   comment, the first line left is the description, and each later one gives a time and a
///   thrust; a `(0, 0)` point is put first. So a file whose first data line is `0 0` has that
///   line read as its description.
/// - A `.csv` file: every row a time and a thrust, nothing put first.
/// - `reshape` (`Motor.reshape_thrust_curve`, motor.py:937-960): times scaled to the burn time and
///   moved to start at zero, then thrusts scaled so the trapezoidal integral is the impulse.
/// - The burn time (`Motor.clip_thrust`, motor.py:985-1024): at most the last time; the points
///   strictly inside `(0, burn time)` kept, with the curve's linear value added at each end.
///
/// hpr's curve refuses a negative thrust, so any is read as zero, and the impulse this removes is
/// returned with the curve.
///
/// # Errors
///
/// [`RealFlightError::Input`] for a file with no points, a line that doesn't read, or times that
/// decrease.
pub fn parse_thrust(
    id: &str,
    name: &str,
    text: &str,
    burn_time_s: Option<f64>,
    reshape: Option<(f64, f64)>,
) -> Result<(Vec<(f64, f64)>, f64), RealFlightError> {
    let input = |what: String| RealFlightError::Input {
        flight: id.to_owned(),
        what,
    };
    let number = |field: &str| field.trim().parse::<f64>().ok();
    let mut points: Vec<(f64, f64)> = Vec::new();
    if name.ends_with(".eng") {
        points.push((0.0, 0.0));
        let mut described = false;
        for line in text.lines() {
            let line = line.split(';').next().unwrap_or_default();
            if line.trim().is_empty() {
                continue;
            }
            if !described {
                described = true;
                continue;
            }
            let mut fields = line.split_whitespace();
            match (
                fields.next().and_then(number),
                fields.next().and_then(number),
            ) {
                (Some(t), Some(f)) => points.push((t, f)),
                _ => return Err(input(format!("{name}: the line {line:?} doesn't read"))),
            }
        }
    } else {
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            let mut fields = line.split(',');
            match (
                fields.next().and_then(number),
                fields.next().and_then(number),
            ) {
                (Some(t), Some(f)) => points.push((t, f)),
                _ => return Err(input(format!("{name}: the line {line:?} doesn't read"))),
            }
        }
    }
    if points.len() < 2 || points.windows(2).any(|w| w[1].0 < w[0].0) {
        return Err(input(format!(
            "{name} has {} points or times that go back",
            points.len()
        )));
    }
    let integral = |points: &[(f64, f64)]| -> f64 {
        points
            .windows(2)
            .map(|w| 0.5 * (w[1].0 - w[0].0) * (w[0].1 + w[1].1))
            .sum()
    };
    let mut burn = burn_time_s;
    if let Some((burn_s, impulse_ns)) = reshape {
        let (first, last) = (points[0].0, points[points.len() - 1].0);
        let scale = burn_s / (last - first);
        let start = scale * first;
        let moved: Vec<(f64, f64)> = points
            .iter()
            .map(|&(t, f)| (scale * t - start, f))
            .collect();
        let factor = impulse_ns / integral(&moved);
        points = moved.into_iter().map(|(t, f)| (t, factor * f)).collect();
        burn = Some(burn_s);
    }
    let last = points[points.len() - 1].0;
    let first = points[0].0;
    let end = burn.map_or(last, |b| b.min(last));
    let at = |t: f64| -> f64 {
        // Linear, and zero outside, as RocketPy's Function with "zero" extrapolation.
        if t < first || t > last {
            return 0.0;
        }
        let i = points.partition_point(|p| p.0 <= t).max(1) - 1;
        let (t0, f0) = points[i];
        match points.get(i + 1) {
            Some(&(t1, f1)) if t1 > t0 => f0 + (f1 - f0) * (t - t0) / (t1 - t0),
            _ => f0,
        }
    };
    let begin = first.max(0.0);
    let mut clipped = vec![(begin, at(begin))];
    clipped.extend(points.iter().copied().filter(|p| p.0 > begin && p.0 < end));
    clipped.push((end, at(end)));
    let before = integral(&clipped);
    for point in &mut clipped {
        point.1 = point.1.max(0.0);
    }
    let removed = integral(&clipped) - before;
    Ok((clipped, removed))
}

/// The first time a trace reaches `height`, linearly interpolated between its rows.
fn crossing(rows: &[(f64, f64)], height: f64) -> Option<f64> {
    let i = rows.iter().position(|row| row.1 >= height)?;
    if i == 0 {
        return None;
    }
    let ((t0, h0), (t1, h1)) = (rows[i - 1], rows[i]);
    Some(t0 + (t1 - t0) * (height - h0) / (h1 - h0))
}

/// The trace's value at `t`, linearly interpolated; `None` outside it.
fn value_at(rows: &[(f64, f64)], t: f64) -> Option<f64> {
    let i = rows.partition_point(|row| row.0 <= t);
    if i == 0 || i > rows.len() {
        return None;
    }
    let (t0, h0) = rows[i - 1];
    match rows.get(i) {
        Some(&(t1, h1)) => Some(h0 + (h1 - h0) * (t - t0) / (t1 - t0)),
        None => (t == t0).then_some(h0),
    }
}

/// The highest row of a trace: its time and height.
fn highest(rows: &[(f64, f64)]) -> (f64, f64) {
    rows.iter()
        .copied()
        .fold((f64::NAN, f64::NEG_INFINITY), |best, row| {
            if row.1 > best.1 { row } else { best }
        })
}

/// What the trace comparison gives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TraceComparison {
    /// The log's time from the alignment height to its apogee, s.
    pub log_time_to_apogee_s: f64,
    /// hpr's, s.
    pub hpr_time_to_apogee_s: f64,
    /// The RMS of hpr's heights less the log's, m.
    pub rms_m: f64,
    /// The log rows it is over.
    pub rows: usize,
}

/// The ascent of `hpr` (time since ignition, height) against the log's, each aligned where it
/// first reaches [`ALIGN_HEIGHT_M`], over the log's rows from there to the first of the two
/// apogees.
///
/// `hpr_apogee_s` is hpr's apogee time from its own event, since its grid may miss the top.
///
/// # Errors
///
/// A message when a trace never reaches the alignment height or no row falls in the window.
pub fn compare_traces(
    log: &[(f64, f64)],
    hpr: &[(f64, f64)],
    hpr_apogee_s: f64,
) -> Result<TraceComparison, String> {
    let log_align = crossing(log, ALIGN_HEIGHT_M)
        .ok_or_else(|| format!("the log never rises through {ALIGN_HEIGHT_M} m"))?;
    let hpr_align = crossing(hpr, ALIGN_HEIGHT_M)
        .ok_or_else(|| format!("hpr never rises through {ALIGN_HEIGHT_M} m"))?;
    let (log_apogee_s, _) = highest(log);
    let log_time = log_apogee_s - log_align;
    let hpr_time = hpr_apogee_s - hpr_align;
    let window = log_time.min(hpr_time);
    let mut sum = 0.0;
    let mut rows = 0;
    for &(t, h) in log {
        let since = t - log_align;
        if !(0.0..=window).contains(&since) {
            continue;
        }
        let Some(ours) = value_at(hpr, hpr_align + since) else {
            return Err(format!("hpr has no height {since} s after its alignment"));
        };
        sum += (ours - h).powi(2);
        rows += 1;
    }
    if rows == 0 {
        return Err("no log row falls between the alignment and the first apogee".to_owned());
    }
    Ok(TraceComparison {
        log_time_to_apogee_s: log_time,
        hpr_time_to_apogee_s: hpr_time,
        rms_m: (sum / rows as f64).sqrt(),
        rows,
    })
}

/// The start of every accepted step of a flight, s: what [`steps_before`] counts.
#[derive(Debug, Default)]
pub(crate) struct StepStarts(Vec<f64>);

impl Observer for StepStarts {
    fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
        self.0.push(step.start_s());
        Ok(())
    }
}

/// The accepted steps that start before `time_s`: a flight's steps to its apogee, where those
/// after it can't move the apogee.
pub(crate) fn steps_before(starts: &StepStarts, time_s: f64) -> u64 {
    starts.0.iter().filter(|&&start| start < time_s).count() as u64
}

/// Keeps hpr's height above its start on a fixed grid of the dense output.
pub(crate) struct Heights {
    /// The next grid point's index: its time is `GRID_S` times it.
    pub(crate) next: u32,
    pub(crate) rows: Vec<(f64, f64)>,
}

impl Observer for Heights {
    fn step(&mut self, step: &dyn FlightStep) -> Result<(), SimError> {
        loop {
            let t = GRID_S * f64::from(self.next);
            if t > step.end_s() {
                return Ok(());
            }
            // Steps follow one another, so a grid time before this step's start was the last
            // step's end, already kept.
            if t >= step.start_s() {
                let sample = step.sample(t)?;
                self.rows.push((t, sample.height_above_ground_m));
            }
            self.next += 1;
        }
    }
}

/// The flight's case in [`MASS_FIXTURE`], the design fixture's record of the example.
fn fixture_case(root: &Path, flight: &RealFlight) -> Result<Value, RealFlightError> {
    fixture_case_of(root, flight.id, flight.design)
}

/// The case of the flight `id`, whose design is `design`, in [`MASS_FIXTURE`].
///
/// # Errors
///
/// [`RealFlightError`] if the fixture can't be read or has no such case.
pub(crate) fn fixture_case_of(
    root: &Path,
    id: &str,
    design: &str,
) -> Result<Value, RealFlightError> {
    let input = |what: String| RealFlightError::Input {
        flight: id.to_owned(),
        what,
    };
    let bytes = read_bytes(root, MASS_FIXTURE, "reading the design fixture")?;
    let mut fixture: Value = serde_json::from_slice(&bytes)
        .map_err(|error| input(format!("{MASS_FIXTURE}: {error}")))?;
    let name = design.trim_start_matches("rocketpy-");
    fixture
        .get_mut("cases")
        .and_then(Value::as_array_mut)
        .and_then(|cases| {
            cases
                .iter_mut()
                .find(|case| case["name"] == name)
                .map(Value::take)
        })
        .ok_or_else(|| input(format!("{MASS_FIXTURE} has no case {name}")))
}

/// The example's own thrust file, by its path from the repository root, with its burn time and
/// its reshape (a burn time and an impulse), each when the example gives one.
pub(crate) type ExampleThrust = (String, Option<f64>, Option<(f64, f64)>);

/// A file read, by its path from the repository root, and its bytes.
type ReadFile = (String, Vec<u8>);

/// The example's own thrust file and burn options, from [`MASS_FIXTURE`]'s record of the case.
pub fn example_thrust(root: &Path, flight: &RealFlight) -> Result<ExampleThrust, RealFlightError> {
    example_thrust_of(root, flight.id, flight.design)
}

/// [`example_thrust`] for the flight `id`, whose design is `design`.
///
/// # Errors
///
/// [`RealFlightError`] if the fixture has no such case or the file is not where it says.
pub(crate) fn example_thrust_of(
    root: &Path,
    id: &str,
    design: &str,
) -> Result<ExampleThrust, RealFlightError> {
    let input = |what: String| RealFlightError::Input {
        flight: id.to_owned(),
        what,
    };
    let case = fixture_case_of(root, id, design)?;
    let name = design.trim_start_matches("rocketpy-");
    let file = case["original_thrust_source"]
        .as_str()
        .ok_or_else(|| input(format!("{name} records no thrust file")))?;
    let options = &case["original_thrust_options"];
    let burn = options["burn_time"].as_f64();
    let reshape = match options["reshape_thrust_curve"].as_array() {
        Some(pair) => match (
            pair.first().and_then(Value::as_f64),
            pair.get(1).and_then(Value::as_f64),
        ) {
            (Some(time), Some(impulse)) => Some((time, impulse)),
            _ => {
                return Err(input(format!(
                    "{name}'s reshape is not a burn time and an impulse"
                )));
            }
        },
        None => None,
    };
    // A file the example keeps with its rocket is recorded by its path under RocketPy's `data/`.
    if file.contains('/') {
        let plain = Path::new(file)
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)));
        if !plain {
            return Err(input(format!(
                "{name}'s thrust file `{file}` is not a path under RocketPy's data"
            )));
        }
        let relative = format!("{ROCKETPY}/data/{file}");
        return if root.join(&relative).is_file() {
            Ok((relative, burn, reshape))
        } else {
            Err(input(format!("{relative} is not a file")))
        };
    }
    // Otherwise the fixture records the file's name; RocketPy keeps motors by maker.
    let motors = root.join(ROCKETPY).join("data/motors");
    let entries = fs::read_dir(&motors).map_err(|source| RealFlightError::Io {
        what: "listing RocketPy's motors",
        path: motors.display().to_string(),
        source,
    })?;
    let mut found: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path().join(file))
        .filter(|path| path.is_file())
        .collect();
    found.sort();
    match found.as_slice() {
        [path] => {
            let relative = path
                .strip_prefix(root)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/");
            Ok((relative, burn, reshape))
        }
        _ => Err(input(format!(
            "{file} is in {} of RocketPy's motor folders, not one",
            found.len()
        ))),
    }
}

/// A satellite log's apogee: its highest altitude above its first row, the pad's, m.
///
/// The first row must be within [`GNSS_PAD_TOLERANCE_M`] of the site's elevation (a receiver
/// without a fix reads far from it), and the apogee must be above the pad.
fn satellite_apogee_m(gnss: &Gnss, text: &str, site_elevation_m: f64) -> Result<f64, String> {
    let rows = read_rows(
        text,
        gnss.header_lines,
        &[gnss.time_column, gnss.altitude_column],
    );
    let pad = rows
        .first()
        .map(|row| row[1])
        .ok_or_else(|| format!("{} has no altitude", gnss.file))?;
    if pad == 0.0 || (pad * gnss.meters_per_unit - site_elevation_m).abs() > GNSS_PAD_TOLERANCE_M {
        return Err(format!(
            "{}'s first altitude, {} m, is not the site's {site_elevation_m} m",
            gnss.file,
            pad * gnss.meters_per_unit
        ));
    }
    let apogee_m = rows
        .iter()
        .map(|row| (row[1] - pad) * gnss.meters_per_unit)
        .fold(f64::NEG_INFINITY, f64::max);
    if apogee_m > 0.0 {
        Ok(apogee_m)
    } else {
        Err(format!("{} never rises above its first row", gnss.file))
    }
}

/// How far a satellite log's first altitude may be from the site's elevation, m. Juno III's pad
/// reads 83 m below the 1480 m its example gives, which Prometheus's example gives as 1401 m at
/// the same coordinates, so hpr flies Juno III from about 80 m above its real pad. A first
/// altitude of exactly zero, a receiver without a fix, is refused wherever the site is.
const GNSS_PAD_TOLERANCE_M: f64 = 150.0;

/// The gap between a log's height column and the standard atmosphere's reading of its pressure
/// column less that of the first row with one, over the rows up to [`Log::until_s`] whose time,
/// height and pressure all read, m: its largest size, and its signed value (the height column
/// less the reading) at the first of those rows with the highest height.
///
/// That row must be the log's apogee as [`parse_log`] and `highest` read it from the time and
/// height alone; a log whose apogee row has no pressure that reads is refused, so the signed gap
/// is always taken at the apogee the report compares.
fn pressure_reading_gap_m(
    log: &Log,
    column: usize,
    pascals_per_unit: f64,
    text: &str,
) -> Result<(f64, f64), String> {
    let standard = hpr_atmos::Ussa76::standard();
    let rows: Vec<Vec<f64>> = read_rows(
        text,
        log.header_lines,
        &[log.time_column, log.height_column, column],
    )
    .into_iter()
    .take_while(|row| log.until_s.is_none_or(|until| row[0] <= until))
    .collect();
    let altitude = |row: &[f64]| {
        standard
            .pressure_altitude_m(row[2] * pascals_per_unit)
            .map_err(|error| format!("{}: {error}", log.file))
    };
    let pad = altitude(
        rows.first()
            .ok_or_else(|| format!("{} has no pressure", log.file))?,
    )?;
    let gap =
        |row: &[f64]| Ok::<f64, String>(row[1] * log.meters_per_unit - (altitude(row)? - pad));
    let largest = rows.iter().try_fold(0.0_f64, |largest, row| {
        Ok::<f64, String>(largest.max(gap(row)?.abs()))
    })?;
    // The first row with the highest height, as `highest` picks the log's apogee.
    let top = rows
        .iter()
        .fold(None::<&Vec<f64>>, |best, row| match best {
            Some(best) if row[1] <= best[1] => Some(best),
            _ => Some(row),
        })
        .ok_or_else(|| format!("{} has no pressure", log.file))?;
    let heights = read_rows(
        text,
        log.header_lines,
        &[log.time_column, log.height_column],
    )
    .into_iter()
    .take_while(|row| log.until_s.is_none_or(|until| row[0] <= until))
    .map(|row| (row[0], row[1]))
    .collect::<Vec<_>>();
    let (apogee_s, apogee_height) = highest(&heights);
    if top[0].to_bits() != apogee_s.to_bits() || top[1].to_bits() != apogee_height.to_bits() {
        return Err(format!(
            "{}'s apogee row, at {apogee_s} s, has no pressure that reads; the highest row with \
             one is at {} s",
            log.file, top[0]
        ));
    }
    Ok((largest, gap(top)?))
}

/// One flight of hpr, as the log's altimeter would read it.
struct Flown {
    apogee_m: f64,
    height_apogee_m: f64,
    /// The height above the start at which the log's altimeter would read the log's apogee.
    log_height_m: f64,
    max_mach: f64,
    trace: TraceComparison,
    total_impulse_ns: f64,
    /// Whether the design has two or more guides at different stations.
    two_guides: bool,
    /// The integrator's accepted steps that start before hpr's apogee.
    steps_to_apogee: u64,
}

/// The design's rocket on the thrust `curve` read from `thrust_path`.
pub fn rocket_on_curve(
    flight: &RealFlight,
    design: &Value,
    design_path: &str,
    thrust_path: &str,
    curve: &[(f64, f64)],
) -> Result<Rocket, RealFlightError> {
    rocket_with_curve(flight.id, design, design_path, thrust_path, curve)
}

/// [`rocket_on_curve`] for the flight `id`.
///
/// # Errors
///
/// [`RealFlightError`] if the design has no motor or doesn't read with the curve.
pub(crate) fn rocket_with_curve(
    id: &str,
    design: &Value,
    design_path: &str,
    thrust_path: &str,
    curve: &[(f64, f64)],
) -> Result<Rocket, RealFlightError> {
    let input = |what: String| RealFlightError::Input {
        flight: id.to_owned(),
        what,
    };
    let mut design = design.clone();
    let motor = design
        .pointer_mut("/configurations/0/motors/0")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| input(format!("{design_path} has no motor")))?;
    let (times, thrusts): (Vec<f64>, Vec<f64>) = curve.iter().copied().unzip();
    motor.insert(
        "designation".to_owned(),
        Value::String(format!(
            "RocketPy's {}",
            thrust_path.rsplit('/').next().unwrap_or("")
        )),
    );
    motor
        .get_mut("motor")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| input(format!("{design_path}'s motor has no inputs")))?
        .insert(
            "curve".to_owned(),
            serde_json::json!({ "times_s": times, "thrusts_n": thrusts }),
        );
    serde_json::from_value(design)
        .map_err(|error| input(format!("{design_path} with a thrust file's curve: {error}")))
}

/// The flight's environment in its ERA5 file's air and wind, and that air alone.
pub fn launch_day(
    flight: &RealFlight,
    weather_path: &str,
    weather_bytes: &[u8],
) -> Result<(Environment, SoundingProfile), RealFlightError> {
    launch_day_at(
        flight.id,
        flight.site,
        flight.utc,
        weather_path,
        weather_bytes,
    )
}

/// [`launch_day`] for the flight `id` at `site` (latitude and longitude, degrees; elevation, m)
/// and the hour `utc` (year, month, day, hour).
///
/// # Errors
///
/// [`RealFlightError`] if the file doesn't read as ERA5 at that place and hour.
pub(crate) fn launch_day_at(
    id: &str,
    site: (f64, f64, f64),
    utc: (i32, u32, u32, u32),
    weather_path: &str,
    weather_bytes: &[u8],
) -> Result<(Environment, SoundingProfile), RealFlightError> {
    let input = |what: String| RealFlightError::Input {
        flight: id.to_owned(),
        what,
    };
    let sim = |source: SimError| RealFlightError::Sim {
        flight: id.to_owned(),
        source,
    };
    let file =
        NetCdf::parse(weather_bytes).map_err(|error| input(format!("{weather_path}: {error}")))?;
    let (year, month, day, hour) = utc;
    let time = UtcTime::from_civil(year, month, day, hour, 0, 0.0)
        .map_err(|error| input(error.to_string()))?;
    let (latitude_deg, longitude_deg, elevation_m) = site;
    let profile = Era5Profile::read(
        &file,
        Era5Request {
            latitude_deg,
            longitude_deg,
            time,
        },
    )
    .map_err(|error| input(format!("{weather_path}: {error}")))?;
    let sounding = profile
        .sounding(WindInterpolation::Components)
        .map_err(|error| input(format!("{weather_path}: {error}")))?;
    let wind = sounding
        .wind()
        .ok_or_else(|| input(format!("{weather_path} gives no wind")))?
        .clone();
    let site = Geodetic::from_degrees(latitude_deg, longitude_deg, elevation_m)
        .map_err(|error| sim(error.into()))?;
    let earth = Earth::wgs84(site).map_err(|error| sim(error.into()))?;
    let weather = sounding.clone();
    Ok((Environment::new(earth, sounding, wind), weather))
}

/// The flight's rail.
pub fn rail_of(flight: &RealFlight) -> Rail {
    rail_from(flight.rail)
}

/// A rail from its length, m, its inclination from the horizontal and its heading from north,
/// degrees.
pub(crate) fn rail_from(rail: (f64, f64, f64)) -> Rail {
    let (length_m, inclination_deg, heading_deg) = rail;
    Rail {
        length_m,
        azimuth_rad: heading_deg.to_radians(),
        elevation_rad: inclination_deg.to_radians(),
        roll_rad: 0.0,
        friction_coefficient: 0.0,
    }
}

/// Flies one flight and compares it with its log.
///
/// # Errors
///
/// [`RealFlightError`] if a file is missing or doesn't read, or hpr can't fly it.
pub fn fly(root: &Path, flight: &RealFlight) -> Result<FlightRow, RealFlightError> {
    match fly_with(root, flight, None)? {
        Flew::Row(row) => Ok(*row),
        Flew::Varied(_) => Err(RealFlightError::Input {
            flight: flight.id.to_owned(),
            what: "a flight with no variant came back as a varied one".to_owned(),
        }),
    }
}

/// What [`fly_with`] flew: the report's row, or a varied flight's apogee alone.
enum Flew {
    /// The row, with no variant.
    Row(Box<FlightRow>),
    /// A varied flight ([`Variant`]).
    Varied(Varied),
}

/// A flight flown as a [`Variant`] of its report's: its apogee, and whether its design has a
/// stretch on its last guide alone for the tip-off phase to fly.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Varied {
    /// The apogee as the log's altimeter would read it, m above the start.
    pub apogee_m: f64,
    /// Whether the design has two or more guides at different stations
    /// (`hpr_sim::Guides::next_guide_station_m`): a design with fewer flies the tip-off phase as
    /// it flies without it.
    pub two_guides: bool,
    /// The integrator's accepted steps that start before hpr's apogee: the steps that place it.
    pub steps_to_apogee: u64,
    /// The apogee as a height, m above the start: [`Varied::apogee_m`] before the altimeter
    /// reads it.
    pub height_apogee_m: f64,
    /// The height above the start, m, at which the log's altimeter would read the log's own
    /// apogee in the air the flight is flown in (`hpr_atmos::Barometer::height_m`): the log's
    /// apogee as a height, if that air is the day's. `None` for a flight flown without its log's
    /// apogee at hand.
    pub log_height_m: Option<f64>,
}

/// The apogee of [`fly`]'s flight with `correction` flown, m above the start, as the log's
/// altimeter would read it: every motor's impulse and the drag scaled ([`Correction`]), the log,
/// design, thrust file, rail and air as [`fly`] reads them. Only that flight is flown: not the one
/// on the example's drag table, nor the one on the recorded thrust.
///
/// # Errors
///
/// As [`fly`], and a scale the motors or the drag refuse.
pub fn fly_corrected(
    root: &Path,
    flight: &RealFlight,
    correction: Correction,
) -> Result<f64, RealFlightError> {
    fly_varied(root, flight, Variant::corrected(correction)).map(|varied| varied.apogee_m)
}

/// [`fly`]'s flight flown as `variant`, as [`fly_corrected`] flies a correction: its apogee as
/// the log's altimeter would read it and whether its design has two guides at different
/// stations. With [`Variant::TIP_OFF`] it is the report's flight itself, apogee for apogee.
///
/// # Errors
///
/// As [`fly`], and a scale the motors or the drag refuse.
pub fn fly_varied(
    root: &Path,
    flight: &RealFlight,
    variant: Variant,
) -> Result<Varied, RealFlightError> {
    match fly_with(root, flight, Some(variant))? {
        Flew::Varied(varied) => Ok(varied),
        Flew::Row(_) => Err(RealFlightError::Input {
            flight: flight.id.to_owned(),
            what: "a varied flight came back as the report's row".to_owned(),
        }),
    }
}

fn fly_with(
    root: &Path,
    flight: &RealFlight,
    variant: Option<Variant>,
) -> Result<Flew, RealFlightError> {
    let input = |what: String| RealFlightError::Input {
        flight: flight.id.to_owned(),
        what,
    };
    let sim = |source: SimError| RealFlightError::Sim {
        flight: flight.id.to_owned(),
        source,
    };
    let mut files = Vec::new();
    let mut read = |relative: String, what: &'static str| -> Result<Vec<u8>, RealFlightError> {
        let bytes = read_bytes(root, &relative, what)?;
        files.push(FileRead {
            sha256: sha256_hex(&bytes),
            path: relative,
        });
        Ok(bytes)
    };

    // The log.
    let log_path = format!("{ROCKETPY}/data/rockets/{}", flight.log.file);
    let log_bytes = read(log_path, "reading a flight log")?;
    let log_text = String::from_utf8_lossy(&log_bytes);
    let log = parse_log(flight.id, &flight.log, &log_text)?;
    let (log_apogee_s, log_apogee_m) = highest(&log);
    let pressure_reading = match flight.log.pressure {
        Some((column, pascals_per_unit)) => Some(
            pressure_reading_gap_m(&flight.log, column, pascals_per_unit, &log_text)
                .map_err(input)?,
        ),
        None => None,
    };
    let pressure_reading_max_m = pressure_reading.map(|(largest_m, _)| largest_m);
    let pressure_reading_apogee_m = pressure_reading.map(|(_, apogee_m)| apogee_m);
    let gnss_apogee_m = match flight.log.gnss {
        Some(gnss) => {
            let apogee_m = if gnss.file == flight.log.file {
                satellite_apogee_m(&gnss, &log_text, flight.site.2)
            } else {
                let path = format!("{ROCKETPY}/data/rockets/{}", gnss.file);
                let bytes = read(path, "reading a satellite log")?;
                satellite_apogee_m(&gnss, &String::from_utf8_lossy(&bytes), flight.site.2)
            };
            Some(apogee_m.map_err(input)?)
        }
        None => None,
    };

    // The design, with the example's own thrust, burn options and radius from the fixture.
    read(MASS_FIXTURE.to_owned(), "reading the design fixture")?;
    let (thrust_path, burn, reshape) = example_thrust(root, flight)?;
    let thrust_bytes = read(thrust_path.clone(), "reading a thrust file")?;
    let (curve, zeroed_ns) = parse_thrust(
        flight.id,
        &thrust_path,
        &String::from_utf8_lossy(&thrust_bytes),
        burn,
        reshape,
    )?;
    let design_path = format!("validation/designs/{}.json", flight.design);
    let design_bytes = read(design_path.clone(), "reading a design")?;
    let design: Value = serde_json::from_slice(&design_bytes)
        .map_err(|error| input(format!("{design_path}: {error}")))?;
    let with_thrust =
        |curve: &[(f64, f64)]| rocket_on_curve(flight, &design, &design_path, &thrust_path, curve);
    let rocket = with_thrust(&curve)?;
    // Where the example reshapes its thrust file, the file as recorded, for the diagnostic.
    let recorded = match reshape {
        Some(_) => Some(with_thrust(
            &parse_thrust(
                flight.id,
                &thrust_path,
                &String::from_utf8_lossy(&thrust_bytes),
                burn,
                None,
            )?
            .0,
        )?),
        None => None,
    };

    // The weather.
    let weather_path = format!("{ROCKETPY}/data/weather/{}", flight.weather);
    let weather_bytes = read(weather_path.clone(), "reading an ERA5 file")?;
    let (year, month, day, hour) = flight.utc;
    let (environment, weather) = launch_day(flight, &weather_path, &weather_bytes)?;
    let (_, _, elevation_m) = flight.site;
    // A flight of the input uncertainty: the air warmed and the wind moved once, for the flight
    // and for the altimeter that reads it, and the rail turned.
    let (environment, weather) = match variant.and_then(|variant| variant.inputs) {
        Some(draw) => draw
            .launch_day(environment, weather, elevation_m)
            .map_err(|error| input(format!("{weather_path}, with its inputs moved: {error}")))?,
        None => (environment, weather),
    };
    let rail = rail_of(flight);
    let rail = variant.map_or(rail, |variant| variant.rail(rail));
    let settings = FlightSettings {
        max_time_s: log_apogee_s + PAST_APOGEE_S,
        ..FlightSettings::default()
    };

    // The example's drag, on the example's radius (the design fixture's record of the rocket).
    let (table, drag_files) = example_drag_table(root, flight)?;
    for (relative, bytes) in drag_files {
        files.push(FileRead {
            sha256: sha256_hex(&bytes),
            path: relative,
        });
    }

    let fly_once = |rocket: &Rocket, table: Option<DragTable>| -> Result<Flown, RealFlightError> {
        let corrected = match variant {
            Some(variant) => variant
                .rocket(rocket)
                .map_err(|error| input(error.to_string()))?,
            None => None,
        };
        let rocket = corrected.as_ref().unwrap_or(rocket);
        let flown_in = match variant {
            Some(variant) => variant.environment(environment.clone()),
            None => environment.clone(),
        };
        let settings = match variant {
            Some(variant) => variant.settings(settings),
            None => settings,
        };
        let simulation =
            Simulation::new(rocket, "example", flown_in, rail, settings).map_err(sim)?;
        let simulation = match variant {
            Some(variant) => variant.simulation(simulation).map_err(sim)?,
            None => simulation,
        };
        let two_guides = simulation.guides().next_guide_station_m.is_some();
        let simulation = match table {
            Some(table) => simulation.with_drag_table(table),
            None => simulation,
        };
        let total_impulse_ns = simulation
            .assembly()
            .motors
            .iter()
            .map(|motor| motor.mounted.motor.curve().total_impulse_ns())
            .sum();
        let mut heights = Heights {
            next: 0,
            rows: Vec::new(),
        };
        let mut metrics = FlightMetrics::new();
        let mut starts = StepStarts::default();
        let result = simulation
            .run(&mut (&mut heights, (&mut metrics, &mut starts)))
            .map_err(sim)?;
        let max_mach = metrics
            .summary(&result, &environment)
            .map_err(sim)?
            .max_mach
            .ok_or_else(|| input("hpr's flight has no Mach number".to_owned()))?
            .value;
        let apogee = result
            .event(EventKind::Apogee)
            .ok_or_else(|| input("hpr's flight has no apogee".to_owned()))?
            .sample;
        let start_m = heights
            .rows
            .first()
            .map(|row| row.1)
            .ok_or_else(|| input("hpr's flight has no steps".to_owned()))?;
        // What the log's altimeter would read at a height above the site, above its start.
        let atmos = |error: hpr_atmos::AtmosError| input(format!("{weather_path}: {error}"));
        let barometer = Barometer::on_pad(&weather, elevation_m, start_m).map_err(atmos)?;
        let reading = |height_m: f64| -> Result<f64, RealFlightError> {
            match flight.log.altimeter {
                Altimeter::Height(_) => Ok(height_m - start_m),
                Altimeter::Barometric(_) | Altimeter::AssumedBarometric(_) => {
                    barometer.reading_m(height_m).map_err(atmos)
                }
            }
        };
        let hpr = heights
            .rows
            .iter()
            .map(|&(t, h)| Ok((t, reading(h)?)))
            .collect::<Result<Vec<(f64, f64)>, RealFlightError>>()?;
        let trace = compare_traces(&log, &hpr, apogee.time_s).map_err(input)?;
        // The height at which the same altimeter, in the same air, reads the log's apogee.
        let log_height_m = match flight.log.altimeter {
            Altimeter::Height(_) => log_apogee_m,
            Altimeter::Barometric(_) | Altimeter::AssumedBarometric(_) => {
                barometer.height_m(log_apogee_m).map_err(atmos)? - start_m
            }
        };
        Ok(Flown {
            apogee_m: reading(apogee.height_above_ground_m)?,
            height_apogee_m: apogee.height_above_ground_m - start_m,
            log_height_m,
            max_mach,
            trace,
            total_impulse_ns,
            two_guides,
            steps_to_apogee: steps_before(&starts, apogee.time_s),
        })
    };
    let own = fly_once(&rocket, None)?;
    if variant.is_some() {
        return Ok(Flew::Varied(Varied {
            apogee_m: own.apogee_m,
            two_guides: own.two_guides,
            steps_to_apogee: own.steps_to_apogee,
            height_apogee_m: own.height_apogee_m,
            log_height_m: Some(own.log_height_m),
        }));
    }
    let on_example_drag = fly_once(&rocket, Some(table))?;
    let on_recorded_thrust = recorded
        .as_ref()
        .map(|rocket| fly_once(rocket, None))
        .transpose()?;
    let (hpr_apogee_m, trace, total_impulse_ns) = (own.apogee_m, own.trace, own.total_impulse_ns);
    let (drag_apogee_m, drag_trace) = (on_example_drag.apogee_m, on_example_drag.trace);
    let error = |apogee_m: f64| percent_of(apogee_m, log_apogee_m);

    Ok(Flew::Row(Box::new(FlightRow {
        id: flight.id.to_owned(),
        title: flight.title.to_owned(),
        design: flight.design.to_owned(),
        source: flight.source.to_owned(),
        files,
        weather_time_utc: format!("{year:04}-{month:02}-{day:02}T{hour:02}:00Z"),
        log_rows: log.len(),
        log_until_s: flight.log.until_s,
        altimeter: flight.log.altimeter.kind().to_owned(),
        altimeter_evidence: flight.log.altimeter.evidence().to_owned(),
        log_apogee_m,
        hpr_apogee_m,
        hpr_height_apogee_m: own.height_apogee_m,
        apogee_error_percent: error(hpr_apogee_m),
        log_time_to_apogee_s: trace.log_time_to_apogee_s,
        hpr_time_to_apogee_s: trace.hpr_time_to_apogee_s,
        trace_rms_m: trace.rms_m,
        trace_rms_percent: 100.0 * trace.rms_m / log_apogee_m,
        hpr_max_mach: own.max_mach,
        trace_rows: trace.rows,
        total_impulse_ns,
        negative_thrust_zeroed_ns: zeroed_ns,
        example_drag_source: flight.example_drag_source.to_owned(),
        example_drag_apogee_m: drag_apogee_m,
        example_drag_apogee_error_percent: error(drag_apogee_m),
        example_drag_trace_rms_m: drag_trace.rms_m,
        recorded_thrust: on_recorded_thrust.map(|flown| RecordedThrust {
            impulse_ns: flown.total_impulse_ns,
            apogee_m: flown.apogee_m,
            apogee_error_percent: error(flown.apogee_m),
        }),
        pressure_reading_max_m,
        pressure_reading_apogee_m,
        gnss_apogee_m,
        inputs_sha256: sha256_hex(format!("{flight:?}").as_bytes()),
        note: flight.note.to_owned(),
        explanation_kind: flight.explanation.kind().to_owned(),
        explanation: flight.explanation.text().to_owned(),
    })))
}

/// The first row of each run of rows with the same Mach number, as `cargo xtask aero` reads
/// RocketPy's curves: Cavour's repeats 13 Mach numbers below 0.107, some with values 0.001 apart.
fn first_row_per_mach(rows: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    let mut kept: Vec<(f64, f64)> = Vec::with_capacity(rows.len());
    for row in rows {
        if kept.last().is_none_or(|last| last.0 != row.0) {
            kept.push(row);
        }
    }
    kept
}

/// The example's drag as a table on its radius, and the files it was read from.
fn example_drag_table(
    root: &Path,
    flight: &RealFlight,
) -> Result<(DragTable, Vec<ReadFile>), RealFlightError> {
    let input = |what: String| RealFlightError::Input {
        flight: flight.id.to_owned(),
        what,
    };
    let table = |points: Vec<(f64, f64)>| -> Result<Table1D, RealFlightError> {
        let (machs, coefficients): (Vec<f64>, Vec<f64>) = points.into_iter().unzip();
        Table1D::new(
            machs,
            coefficients,
            Interpolation::Linear,
            Extrapolation::Clamp,
        )
        .map_err(|error| input(format!("the example's drag: {error}")))
    };
    let mut files = Vec::new();
    let (power_off, power_on) = match flight.example_drag {
        ExampleDrag::Constant(cd) => (table(vec![(0.0, cd), (1.0, cd)])?, None),
        ExampleDrag::Knots {
            points,
            power_on_factor,
        } => (
            table(points.to_vec())?,
            Some(table(
                points
                    .iter()
                    .map(|&(mach, cd)| (mach, power_on_factor * cd))
                    .collect(),
            )?),
        ),
        ExampleDrag::Files {
            power_off,
            power_on,
            scaled_to,
        } => {
            let mut curves = Vec::new();
            for file in [power_off, power_on] {
                let relative = format!("{ROCKETPY}/data/rockets/{file}");
                let bytes = read_bytes(root, &relative, "reading a drag curve")?;
                let mut rows = Vec::new();
                for line in String::from_utf8_lossy(&bytes).lines() {
                    let mut fields = line.split(',').map(str::trim);
                    match (
                        fields.next().map(str::parse::<f64>),
                        fields.next().map(str::parse::<f64>),
                    ) {
                        (Some(Ok(mach)), Some(Ok(cd))) => rows.push((mach, cd)),
                        _ if line.trim().is_empty() => {}
                        _ => return Err(input(format!("{file}: the line {line:?} doesn't read"))),
                    }
                }
                curves.push(first_row_per_mach(rows));
                if power_on != power_off || files.is_empty() {
                    files.push((relative, bytes));
                }
            }
            let [off, on] = <[Vec<(f64, f64)>; 2]>::try_from(curves)
                .map_err(|_| input("two drag curves".to_owned()))?;
            let off_table = table(off.clone())?;
            let factor = match scaled_to {
                Some((mach, cd)) => {
                    cd / off_table
                        .eval(mach)
                        .map_err(|error| input(error.to_string()))?
                }
                None => 1.0,
            };
            let scale =
                |rows: Vec<(f64, f64)>| rows.into_iter().map(|(m, c)| (m, factor * c)).collect();
            (table(scale(off))?, Some(table(scale(on))?))
        }
    };
    let radius_m = example_radius_m(root, flight)?;
    Ok((
        DragTable::new(power_off, power_on)
            .with_reference_diameter_m(2.0 * radius_m)
            .map_err(|error| input(format!("the example's drag: {error}")))?,
        files,
    ))
}

/// The example rocket's radius, from [`MASS_FIXTURE`]'s record of it.
fn example_radius_m(root: &Path, flight: &RealFlight) -> Result<f64, RealFlightError> {
    let case = fixture_case(root, flight)?;
    case["rocket"]["radius"]
        .as_f64()
        .ok_or_else(|| RealFlightError::Input {
            flight: flight.id.to_owned(),
            what: format!("{MASS_FIXTURE} records no radius"),
        })
}

/// `value` less `reference`, per cent of `reference`.
fn percent_of(value: f64, reference: f64) -> f64 {
    100.0 * (value - reference) / reference
}

/// One flight's numbers as the summary takes them, whichever list it is in.
struct Scored<'a> {
    id: &'a str,
    altimeter: &'a str,
    log_apogee_m: f64,
    hpr_apogee_m: f64,
    hpr_height_apogee_m: f64,
    error_percent: f64,
    /// The merged prediction's error where the flight has one, else its own.
    merged_error_percent: f64,
    predicted_first: bool,
    traced: bool,
    era5_weather: bool,
}

/// The summary of `rows`, the flights compared first, and `predicted`, the flights predicted
/// first: the means over all of them in that order, and over each part.
#[must_use]
pub fn summarize(rows: &[FlightRow], predicted: &[ComparedPrediction]) -> Summary {
    let scored: Vec<Scored<'_>> = rows
        .iter()
        .map(|row| Scored {
            id: &row.id,
            altimeter: &row.altimeter,
            log_apogee_m: row.log_apogee_m,
            hpr_apogee_m: row.hpr_apogee_m,
            hpr_height_apogee_m: row.hpr_height_apogee_m,
            error_percent: row.apogee_error_percent,
            merged_error_percent: row.apogee_error_percent,
            predicted_first: false,
            // Compared before tags existed: it carries no tag, so it is in neither tagged
            // group (ADR-328 §1b: "as tagged"; ADR-342 decision 4).
            traced: false,
            era5_weather: true,
        })
        .chain(predicted.iter().map(|row| Scored {
            id: &row.id,
            altimeter: &row.altimeter,
            log_apogee_m: row.log_apogee_m,
            hpr_apogee_m: row.hpr_apogee_m,
            hpr_height_apogee_m: row.hpr_height_apogee_m,
            error_percent: row.apogee_error_percent,
            merged_error_percent: row.merged_apogee_error_percent,
            predicted_first: true,
            traced: row.all_inputs_traced,
            era5_weather: row.era5_weather,
        }))
        .collect();
    let n = scored.len().max(1) as f64;
    let seven = rows.len().max(1) as f64;
    let every = Means::of(scored.iter().map(|flight| flight.error_percent));
    let over = |keep: fn(&Scored<'_>) -> bool| {
        Means::of(
            scored
                .iter()
                .filter(|flight| keep(flight))
                .map(|flight| flight.error_percent),
        )
    };
    Summary {
        flights: scored.len(),
        mean_absolute_apogee_error_percent: every.mean_absolute_apogee_error_percent,
        target_percent: APOGEE_TARGET_PERCENT,
        within_target: every.mean_absolute_apogee_error_percent <= APOGEE_TARGET_PERCENT,
        mean_apogee_error_percent: every.mean_apogee_error_percent,
        mean_absolute_height_apogee_error_percent: scored
            .iter()
            .map(|flight| percent_of(flight.hpr_height_apogee_m, flight.log_apogee_m).abs())
            .sum::<f64>()
            / n,
        mean_absolute_known_barometric_apogee_error_percent: scored
            .iter()
            .map(|flight| {
                let apogee_m = if flight.altimeter == Altimeter::AssumedBarometric("").kind() {
                    flight.hpr_height_apogee_m
                } else {
                    flight.hpr_apogee_m
                };
                percent_of(apogee_m, flight.log_apogee_m).abs()
            })
            .sum::<f64>()
            / n,
        outliers: scored
            .iter()
            .filter(|flight| flight.error_percent.abs() > APOGEE_TARGET_PERCENT)
            .map(|flight| flight.id.to_owned())
            .collect(),
        max_trace_rms_percent: rows
            .iter()
            .map(|row| row.trace_rms_percent)
            .fold(0.0, f64::max),
        example_drag_mean_absolute_apogee_error_percent: rows
            .iter()
            .map(|row| row.example_drag_apogee_error_percent.abs())
            .sum::<f64>()
            / seven,
        compared_first: over(|flight| !flight.predicted_first),
        predicted_first: over(|flight| flight.predicted_first),
        traced: over(|flight| flight.traced),
        era5_weather: over(|flight| flight.era5_weather),
        on_merged_predictions: predicted
            .iter()
            .any(|row| row.revised_because.is_some())
            .then(|| Means::of(scored.iter().map(|flight| flight.merged_error_percent))),
    }
}

/// Flies every flight in [`FLIGHTS`], then the five predicted first
/// ([`crate::public_predictions::run`]), compares each of those with its log
/// ([`crate::predicted_first::compare`]) and builds the report.
///
/// A predicted flight that no longer flies as it was merged fails here unless
/// [`crate::public_predictions::REVISIONS`] keeps both numbers and says why.
///
/// # Errors
///
/// The first flight's [`RealFlightError`].
pub fn run(root: &Path) -> Result<RealFlightReport, RealFlightError> {
    let flights = FLIGHTS
        .iter()
        .map(|flight| fly(root, flight))
        .collect::<Result<Vec<_>, _>>()?;
    let predictions = crate::public_predictions::run(root)?;
    let input = |what: String| RealFlightError::Input {
        flight: "the predicted flights".to_owned(),
        what,
    };
    predictions
        .check_consistent(&predictions.to_markdown())
        .map_err(input)?;
    let committed = read_bytes(
        root,
        crate::public_predictions::PREDICTIONS_JSON,
        "reading the committed predictions",
    )?;
    let committed: crate::public_predictions::PredictionsReport =
        serde_json::from_slice(&committed).map_err(|error| {
            input(format!(
                "{}: {error}",
                crate::public_predictions::PREDICTIONS_JSON
            ))
        })?;
    let predicted_first = crate::predicted_first::compare(root, &predictions, &committed)?;
    let summary = summarize(&flights, &predicted_first);
    let validation_uncertainty =
        crate::validation_uncertainty::rows(root, &flights, &predicted_first)?;
    Ok(RealFlightReport {
        generated_by: "cargo xtask real-flights".to_owned(),
        align_height_m: ALIGN_HEIGHT_M,
        grid_s: GRID_S,
        flights,
        predicted_first,
        validation_uncertainty,
        summary,
    })
}

impl RealFlightReport {
    /// The open issues the page warns of ([`crate::known_issues`]), each on the flights whose
    /// numbers meet its condition: [#674] on the apogee error and trace RMS of each flight
    /// compared first whose altimeter is assumed, [#1403] on each predicted first whose
    /// altimeter is, [#676] on every apogee error, and [#1344] on the trace RMS of each flight
    /// compared first whose log is a barometer's, assumed or known.
    ///
    /// [#674]: crate::known_issues::ASSUMED_ALTIMETER
    /// [#1403]: crate::known_issues::ASSUMED_ALTIMETER_PREDICTED_FIRST
    /// [#676]: crate::known_issues::NOT_HELD_OUT
    /// [#1344]: crate::known_issues::PORT_AND_VENT
    #[must_use]
    pub fn known_issues(&self) -> Vec<crate::known_issues::Warning> {
        use crate::known_issues::{self as known, Warning};
        let assumed = Altimeter::AssumedBarometric("").kind();
        let barometric = [assumed, Altimeter::Barometric("").kind()];
        let ids = |ids: Vec<&str>| known::joined(&ids);
        let mut warnings = Vec::new();
        let compared_assumed: Vec<&str> = self
            .flights
            .iter()
            .filter(|row| row.altimeter == assumed)
            .map(|row| row.id.as_str())
            .collect();
        if !compared_assumed.is_empty() {
            warnings.push(Warning::new(
                known::ASSUMED_ALTIMETER,
                format!(
                    "{}: each one's apogee error and trace RMS, and every mean and largest \
                     value that includes them",
                    ids(compared_assumed)
                ),
            ));
        }
        let flown = self.flights.len() + self.predicted_first.len();
        if flown > 0 {
            warnings.push(Warning::new(
                known::NOT_HELD_OUT,
                format!("all {flown} flights' apogee errors, and every mean of them"),
            ));
        }
        let traced: Vec<&str> = self
            .flights
            .iter()
            .filter(|row| barometric.contains(&row.altimeter.as_str()))
            .map(|row| row.id.as_str())
            .collect();
        if !traced.is_empty() {
            warnings.push(Warning::new(
                known::PORT_AND_VENT,
                format!(
                    "{}: each one's trace RMS, on hpr's drag and on the example's, and the \
                     largest of them",
                    ids(traced)
                ),
            ));
        }
        let predicted_assumed: Vec<&str> = self
            .predicted_first
            .iter()
            .filter(|row| row.altimeter == assumed)
            .map(|row| row.id.as_str())
            .collect();
        if !predicted_assumed.is_empty() {
            warnings.push(Warning::new(
                known::ASSUMED_ALTIMETER_PREDICTED_FIRST,
                format!(
                    "{}: each one's apogee error, its merged prediction's, and every mean that \
                     includes it",
                    ids(predicted_assumed)
                ),
            ));
        }
        warnings
    }

    /// Whether the report holds together without the files it was flown from, as CI checks it:
    /// each row's percentages are its meters', the summary is the rows', every outlier among
    /// the flights compared first has an explanation that holds and no other of them has one,
    /// each predicted flight is the one merged or carries its revision
    /// ([`ComparedPrediction::check`]), and the page is this report's rendering.
    ///
    /// # Errors
    ///
    /// The first thing that doesn't hold, in words.
    pub fn check_consistent(&self, markdown: &str) -> Result<(), String> {
        if self.summary != summarize(&self.flights, &self.predicted_first) {
            return Err("the summary is not the rows'".to_owned());
        }
        crate::predicted_first::check_listed(&self.predicted_first)?;
        for row in &self.predicted_first {
            row.check(
                &crate::public_predictions::MERGED,
                &crate::public_predictions::REVISIONS,
            )
            .map_err(|what| format!("{}: {what}", row.id))?;
        }
        let same = crate::report::same_but_for_platform_rounding;
        for row in &self.flights {
            for (what, kept, derived) in [
                (
                    "apogee error",
                    row.apogee_error_percent,
                    percent_of(row.hpr_apogee_m, row.log_apogee_m),
                ),
                (
                    "apogee error on the example's drag",
                    row.example_drag_apogee_error_percent,
                    percent_of(row.example_drag_apogee_m, row.log_apogee_m),
                ),
                (
                    "trace RMS share",
                    row.trace_rms_percent,
                    100.0 * row.trace_rms_m / row.log_apogee_m,
                ),
                (
                    "apogee error on the recorded thrust",
                    row.recorded_thrust
                        .as_ref()
                        .map_or(0.0, |flown| flown.apogee_error_percent),
                    row.recorded_thrust
                        .as_ref()
                        .map_or(0.0, |flown| percent_of(flown.apogee_m, row.log_apogee_m)),
                ),
            ] {
                if !same(kept, derived) {
                    return Err(format!(
                        "{}: the {what} is {kept}, its meters give {derived}",
                        row.id
                    ));
                }
            }
            let outside = row.apogee_error_percent.abs() > APOGEE_TARGET_PERCENT;
            if outside == row.explanation.trim().is_empty() {
                return Err(format!(
                    "{}: {}",
                    row.id,
                    if outside {
                        "an outlier with no explanation"
                    } else {
                        "an explanation on a flight within the target"
                    }
                ));
            }
            let (own, example) = (
                row.apogee_error_percent,
                row.example_drag_apogee_error_percent,
            );
            let recorded = row
                .recorded_thrust
                .as_ref()
                .map(|flown| flown.apogee_error_percent);
            let holds = match row.explanation_kind.as_str() {
                "" => !outside,
                "drag" => {
                    example.abs() <= APOGEE_TARGET_PERCENT
                        && recorded.is_none_or(|error| error.abs() > APOGEE_TARGET_PERCENT)
                }
                "thrust" => {
                    recorded.is_some_and(|error| error.abs() <= APOGEE_TARGET_PERCENT)
                        && example.abs() > APOGEE_TARGET_PERCENT
                }
                kind => return Err(format!("{}: no explanation is called {kind:?}", row.id)),
            };
            if !holds {
                return Err(format!(
                    "{}: the explanation {:?} doesn't hold: {own:+.3}% on hpr's drag, \
                     {example:+.3}% on the example's, {recorded:?}% on the recorded thrust",
                    row.id, row.explanation_kind
                ));
            }
        }
        self.check_validation_uncertainty()?;
        if markdown != self.to_markdown() {
            return Err(format!("{REPORT_MD} is not {REPORT_JSON}'s rendering"));
        }
        Ok(())
    }

    /// Whether the validation uncertainty's rows are the flights', in order, each with its own
    /// row's comparison error and log apogee, its first run the row's own flight (the same
    /// apogee, and the same height for a flight compared first), its own numerical part, and
    /// its own data part: its altimeter's terms on its log's apogee, a pascal's height at its
    /// site, and its row's own formula gap ([`UncertaintyRow::holds`]).
    ///
    /// [`UncertaintyRow::holds`]: crate::validation_uncertainty::UncertaintyRow::holds
    fn check_validation_uncertainty(&self) -> Result<(), String> {
        let same = crate::report::same_but_for_platform_rounding;
        // Each flight compared first: its height, its site's elevation and its formula gap at
        // the log's apogee.
        let compared_first = |row: &FlightRow| {
            let site_m = FLIGHTS
                .iter()
                .find(|flight| flight.id == row.id)
                .map(|flight| flight.site.2);
            (
                row.hpr_height_apogee_m,
                site_m,
                row.pressure_reading_apogee_m,
            )
        };
        let errors = self
            .flights
            .iter()
            .map(|row| {
                (
                    &row.id,
                    row.hpr_apogee_m,
                    row.log_apogee_m,
                    compared_first(row),
                )
            })
            .chain(self.predicted_first.iter().map(|row| {
                (
                    &row.id,
                    row.hpr_apogee_m,
                    row.log_apogee_m,
                    (row.hpr_height_apogee_m, None, None),
                )
            }))
            .collect::<Vec<_>>();
        if errors.len() != self.validation_uncertainty.len() {
            return Err(format!(
                "{} flights, {} rows of the validation uncertainty",
                errors.len(),
                self.validation_uncertainty.len()
            ));
        }
        for ((id, hpr_m, log_m, first), row) in errors.into_iter().zip(&self.validation_uncertainty)
        {
            let error_m = hpr_m - log_m;
            if *id != row.id {
                return Err(format!(
                    "the validation uncertainty's row {} stands where {id} does",
                    row.id
                ));
            }
            if row.comparison_error_m != error_m {
                return Err(format!(
                    "{id}: the comparison error {} isn't its row's {error_m}",
                    row.comparison_error_m
                ));
            }
            if row.apogee_m != hpr_m {
                return Err(format!(
                    "{id}: the first run's apogee {} isn't the row's {hpr_m}: not the report's flight",
                    row.apogee_m
                ));
            }
            if !row.numerical_holds() {
                return Err(format!(
                    "{id}: the numerical part isn't its two apogees', or a number isn't finite"
                ));
            }
            if row.log_apogee_m != log_m {
                return Err(format!(
                    "{id}: the log's apogee {} isn't its row's {log_m}",
                    row.log_apogee_m
                ));
            }
            if !row.data.holds(id, row.log_apogee_m) {
                return Err(format!(
                    "{id}: the data part isn't its altimeter's on its log's apogee"
                ));
            }
            let (height_m, site_m, gap_m) = first;
            if row.height_apogee_m != height_m {
                return Err(format!(
                    "{id}: the apogee as a height {} isn't its row's: not the report's flight",
                    row.height_apogee_m
                ));
            }
            // A pascal's height is the standard atmosphere's at the flight's own site, at the
            // log's apogee and on the pad.
            let per_pascal =
                |committed: Option<f64>, above_m: f64, place: &str| match (committed, site_m) {
                    (None, _) => Ok(()),
                    (Some(committed), Some(site_m)) => {
                        match crate::data_uncertainty::meters_per_pascal(site_m, above_m) {
                            Ok(computed) if same(committed, computed) => Ok(()),
                            Ok(computed) => Err(format!(
                                "{id}: a pascal's height {place} {committed} isn't its site's \
                             {computed}"
                            )),
                            Err(error) => Err(format!("{id}: the standard atmosphere: {error}")),
                        }
                    }
                    (Some(_), None) => {
                        Err(format!("{id}: a pressure term on a flight with no site"))
                    }
                };
            per_pascal(row.data.meters_per_pascal, log_m, "at the apogee")?;
            per_pascal(row.data.pad_meters_per_pascal, 0.0, "on the pad")?;
            // The formula component is the row's own gap at the log's apogee, the same bits.
            let formula = row.data.formula_gap_m(id);
            if formula.is_some() && formula != gap_m {
                return Err(format!(
                    "{id}: the formula component {formula:?} isn't its row's gap {gap_m:?}"
                ));
            }
            if !row.input.holds(id) {
                return Err(format!(
                    "{id}: the input part isn't its flight's stated inputs', its seven parts' \
                     sum or the report's samples"
                ));
            }
            if row.validation_m != row.validation_of_parts_m() {
                return Err(format!(
                    "{id}: the validation uncertainty {:?} isn't its three parts' {:?}",
                    row.validation_m,
                    row.validation_of_parts_m()
                ));
            }
            if row.within != row.within_band() {
                return Err(format!(
                    "{id}: within the band is {:?}, and its error and uncertainty say {:?}",
                    row.within,
                    row.within_band()
                ));
            }
            if !row.holds() {
                return Err(format!("{id}: a number of its row isn't finite"));
            }
        }
        Ok(())
    }

    /// Whether `other`, a run of today, reproduces this committed report: the same flights, files,
    /// words and counts, and numbers the same but for the platform's last digits, for the
    /// flights compared first and the flights predicted first alike.
    ///
    /// # Errors
    ///
    /// The first difference, in words.
    pub fn reproduces(&self, other: &RealFlightReport) -> Result<(), String> {
        let same = crate::report::same_but_for_platform_rounding;
        let recorded = |row: &FlightRow, value: fn(&RecordedThrust) -> f64| {
            row.recorded_thrust.as_ref().map_or(0.0, value)
        };
        if self.flights.len() != other.flights.len() {
            return Err(format!(
                "{} flights committed, {} flown",
                self.flights.len(),
                other.flights.len()
            ));
        }
        for (a, b) in self.flights.iter().zip(&other.flights) {
            let differs = [
                ("id", a.id != b.id),
                ("title", a.title != b.title),
                ("design", a.design != b.design),
                ("source", a.source != b.source),
                ("files read or their digests", a.files != b.files),
                ("weather time", a.weather_time_utc != b.weather_time_utc),
                ("log rows", a.log_rows != b.log_rows),
                ("log cut", a.log_until_s != b.log_until_s),
                ("altimeter", a.altimeter != b.altimeter),
                (
                    "altimeter's evidence",
                    a.altimeter_evidence != b.altimeter_evidence,
                ),
                ("trace rows", a.trace_rows != b.trace_rows),
                ("note", a.note != b.note),
                (
                    "explanation's kind",
                    a.explanation_kind != b.explanation_kind,
                ),
                ("explanation", a.explanation != b.explanation),
                (
                    "example drag's source",
                    a.example_drag_source != b.example_drag_source,
                ),
                ("inputs", a.inputs_sha256 != b.inputs_sha256),
                (
                    "recorded-thrust flight",
                    a.recorded_thrust.is_some() != b.recorded_thrust.is_some(),
                ),
                (
                    "pressure column",
                    a.pressure_reading_max_m.is_some() != b.pressure_reading_max_m.is_some(),
                ),
                (
                    "satellite log",
                    a.gnss_apogee_m.is_some() != b.gnss_apogee_m.is_some(),
                ),
            ];
            if let Some((what, _)) = differs.iter().find(|(_, differ)| *differ) {
                return Err(format!("{}: the {what} differs", a.id));
            }
            for (what, x, y) in [
                ("log apogee", a.log_apogee_m, b.log_apogee_m),
                ("hpr apogee", a.hpr_apogee_m, b.hpr_apogee_m),
                (
                    "hpr apogee as a height",
                    a.hpr_height_apogee_m,
                    b.hpr_height_apogee_m,
                ),
                (
                    "apogee error",
                    a.apogee_error_percent,
                    b.apogee_error_percent,
                ),
                (
                    "log time to apogee",
                    a.log_time_to_apogee_s,
                    b.log_time_to_apogee_s,
                ),
                (
                    "hpr time to apogee",
                    a.hpr_time_to_apogee_s,
                    b.hpr_time_to_apogee_s,
                ),
                ("trace RMS", a.trace_rms_m, b.trace_rms_m),
                ("trace RMS share", a.trace_rms_percent, b.trace_rms_percent),
                ("hpr's largest Mach number", a.hpr_max_mach, b.hpr_max_mach),
                ("total impulse", a.total_impulse_ns, b.total_impulse_ns),
                (
                    "negative thrust zeroed",
                    a.negative_thrust_zeroed_ns,
                    b.negative_thrust_zeroed_ns,
                ),
                (
                    "apogee on the example's drag",
                    a.example_drag_apogee_m,
                    b.example_drag_apogee_m,
                ),
                (
                    "error on the example's drag",
                    a.example_drag_apogee_error_percent,
                    b.example_drag_apogee_error_percent,
                ),
                (
                    "trace RMS on the example's drag",
                    a.example_drag_trace_rms_m,
                    b.example_drag_trace_rms_m,
                ),
                (
                    "recorded thrust's impulse",
                    recorded(a, |flown| flown.impulse_ns),
                    recorded(b, |flown| flown.impulse_ns),
                ),
                (
                    "apogee on the recorded thrust",
                    recorded(a, |flown| flown.apogee_m),
                    recorded(b, |flown| flown.apogee_m),
                ),
                (
                    "error on the recorded thrust",
                    recorded(a, |flown| flown.apogee_error_percent),
                    recorded(b, |flown| flown.apogee_error_percent),
                ),
                (
                    "height column's gap from its pressure",
                    a.pressure_reading_max_m.unwrap_or(0.0),
                    b.pressure_reading_max_m.unwrap_or(0.0),
                ),
                (
                    "height column's gap from its pressure at the apogee",
                    a.pressure_reading_apogee_m.unwrap_or(0.0),
                    b.pressure_reading_apogee_m.unwrap_or(0.0),
                ),
                (
                    "satellite apogee",
                    a.gnss_apogee_m.unwrap_or(0.0),
                    b.gnss_apogee_m.unwrap_or(0.0),
                ),
            ] {
                if !same(x, y) {
                    return Err(format!("{}: the {what} is {x} committed, {y} flown", a.id));
                }
            }
        }
        if self.predicted_first.len() != other.predicted_first.len() {
            return Err(format!(
                "{} predicted flights committed, {} flown",
                self.predicted_first.len(),
                other.predicted_first.len()
            ));
        }
        for (a, b) in self.predicted_first.iter().zip(&other.predicted_first) {
            let shown = |row: &ComparedPrediction| {
                [&row.catalog_curve, &row.openrocket_stored].map(|shown| {
                    shown
                        .as_ref()
                        .map(|shown| (shown.what.clone(), shown.apogee_m))
                })
            };
            let (shown_a, shown_b) = (shown(a), shown(b));
            let differs = [
                ("id", a.id != b.id),
                ("title", a.title != b.title),
                ("altimeter", a.altimeter != b.altimeter),
                (
                    "altimeter's evidence",
                    a.altimeter_evidence != b.altimeter_evidence,
                ),
                ("air", a.era5_weather != b.era5_weather),
                ("design", a.design != b.design),
                ("weather", a.weather != b.weather),
                (
                    "catalog curve's impulse",
                    a.catalog_total_impulse_ns.is_some() != b.catalog_total_impulse_ns.is_some(),
                ),
                ("log", a.reference_log != b.reference_log),
                (
                    "log's digest",
                    a.reference_log_sha256 != b.reference_log_sha256,
                ),
                ("rule", a.reference_rule != b.reference_rule),
                ("log rows", a.log_rows != b.log_rows),
                ("merged prediction", a.merged_apogee_m != b.merged_apogee_m),
                (
                    "merged prediction as a height",
                    a.merged_height_apogee_m != b.merged_height_apogee_m,
                ),
                ("revision", a.revised_because != b.revised_because),
                ("traced tag", a.all_inputs_traced != b.all_inputs_traced),
                ("untraced list", a.untraced != b.untraced),
                (
                    "highest sample",
                    a.log_highest_sample_m.is_some() != b.log_highest_sample_m.is_some(),
                ),
                (
                    "numbers shown beside it",
                    shown_a.iter().zip(&shown_b).any(|(x, y)| match (x, y) {
                        (Some((what_x, _)), Some((what_y, _))) => what_x != what_y,
                        (None, None) => false,
                        _ => true,
                    }),
                ),
            ];
            if let Some((what, _)) = differs.iter().find(|(_, differ)| *differ) {
                return Err(format!("{}: the {what} differs", a.id));
            }
            let shown_apogee = |shown: &[Option<(String, f64)>; 2], index: usize| {
                shown[index].as_ref().map_or(0.0, |(_, apogee_m)| *apogee_m)
            };
            for (what, x, y) in [
                ("log apogee", a.log_apogee_m, b.log_apogee_m),
                (
                    "log's highest sample",
                    a.log_highest_sample_m.unwrap_or(0.0),
                    b.log_highest_sample_m.unwrap_or(0.0),
                ),
                ("hpr apogee", a.hpr_apogee_m, b.hpr_apogee_m),
                (
                    "hpr apogee as a height",
                    a.hpr_height_apogee_m,
                    b.hpr_height_apogee_m,
                ),
                (
                    "apogee error",
                    a.apogee_error_percent,
                    b.apogee_error_percent,
                ),
                (
                    "merged prediction's error",
                    a.merged_apogee_error_percent,
                    b.merged_apogee_error_percent,
                ),
                ("hpr's largest Mach number", a.hpr_max_mach, b.hpr_max_mach),
                ("impulse flown", a.total_impulse_ns, b.total_impulse_ns),
                (
                    "catalog curve's impulse",
                    a.catalog_total_impulse_ns.unwrap_or(0.0),
                    b.catalog_total_impulse_ns.unwrap_or(0.0),
                ),
                (
                    "catalog curve's apogee",
                    shown_apogee(&shown_a, 0),
                    shown_apogee(&shown_b, 0),
                ),
                (
                    "stored simulation's apogee",
                    shown_apogee(&shown_a, 1),
                    shown_apogee(&shown_b, 1),
                ),
            ] {
                if !same(x, y) {
                    return Err(format!("{}: the {what} is {x} committed, {y} flown", a.id));
                }
            }
        }
        if self.validation_uncertainty.len() != other.validation_uncertainty.len() {
            return Err(format!(
                "{} rows of the validation uncertainty committed, {} flown",
                self.validation_uncertainty.len(),
                other.validation_uncertainty.len()
            ));
        }
        for (a, b) in self
            .validation_uncertainty
            .iter()
            .zip(&other.validation_uncertainty)
        {
            if (&a.id, a.steps, a.steps_step_halved) != (&b.id, b.steps, b.steps_step_halved) {
                return Err(format!(
                    "{}: the validation uncertainty's row or its steps differ",
                    a.id
                ));
            }
            // The data part's words and shape; its figures follow, to the platform's digits.
            let shape = |row: &crate::validation_uncertainty::UncertaintyRow| {
                (
                    row.data.altimeter.clone(),
                    row.data.without.clone(),
                    row.data.data_m.is_some(),
                    row.data
                        .components
                        .iter()
                        .map(|each| (each.what.clone(), each.from.clone()))
                        .collect::<Vec<_>>(),
                )
            };
            if shape(a) != shape(b) {
                return Err(format!(
                    "{}: the data part's altimeter or components differ",
                    a.id
                ));
            }
            // The numerical part follows from the apogees and steps: held by them, each apogee to
            // the platform's last digits, and by the committed report's own check.
            for (what, x, y) in [
                (
                    "comparison error",
                    a.comparison_error_m,
                    b.comparison_error_m,
                ),
                ("apogee", a.apogee_m, b.apogee_m),
                (
                    "apogee with the step halved",
                    a.apogee_step_halved_m,
                    b.apogee_step_halved_m,
                ),
                ("log's apogee", a.log_apogee_m, b.log_apogee_m),
                ("apogee as a height", a.height_apogee_m, b.height_apogee_m),
                ("log's apogee as a height", a.log_height_m, b.log_height_m),
                (
                    "data part",
                    a.data.data_m.unwrap_or(0.0),
                    b.data.data_m.unwrap_or(0.0),
                ),
                ("input part", a.input.input_m, b.input.input_m),
                ("input part's mean", a.input.mean_m, b.input.mean_m),
                ("input part's local sum", a.input.local_m, b.input.local_m),
                (
                    "validation uncertainty",
                    a.validation_m.unwrap_or(0.0),
                    b.validation_m.unwrap_or(0.0),
                ),
            ] {
                if !same(x, y) {
                    return Err(format!("{}: the {what} is {x} committed, {y} flown", a.id));
                }
            }
            // The input part's flights: each number alone, and each hypercube's spread.
            let flights = |row: &crate::validation_uncertainty::UncertaintyRow| {
                row.input
                    .components
                    .iter()
                    .flat_map(|each| [each.sigma, each.low_m, each.high_m])
                    .chain(row.input.hypercubes_m.iter().copied())
                    .chain(row.input.hypercube_means_m.iter().copied())
                    .collect::<Vec<f64>>()
            };
            let (committed, flown) = (flights(a), flights(b));
            if committed.len() != flown.len()
                || (a.input.seed, a.input.samples) != (b.input.seed, b.input.samples)
                || (a.validation_m.is_some(), a.within) != (b.validation_m.is_some(), b.within)
            {
                return Err(format!(
                    "{}: the input part's flights, its samples or its band differ",
                    a.id
                ));
            }
            for (x, y) in committed.into_iter().zip(flown) {
                if !same(x, y) {
                    return Err(format!(
                        "{}: a flight of the input part is {x} committed, {y} flown",
                        a.id
                    ));
                }
            }
        }
        if (self.align_height_m, self.grid_s) != (other.align_height_m, other.grid_s)
            || self.generated_by != other.generated_by
        {
            return Err("the method differs".to_owned());
        }
        Ok(())
    }

    /// The report as a page.
    #[must_use]
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        let s = &self.summary;
        let _ = writeln!(out, "# hpr against the logs of real flights\n");
        let _ = writeln!(
            out,
            "Written by `{}` ([M2.3b][m2-3b], decision [ADR-082][adr-082]; the flights \
             predicted first: [M2.3d2][m2-3d2], decisions [ADR-328][adr-328] and \
             [ADR-342][adr-342]). How it is done, and what it means, is on the [documentation \
             site][site].\n\n\
             - **What is flown:** {} of the rockets RocketPy's documentation flies against their \
             teams' altitude logs. hpr flies each with its own aerodynamics, on the example's \
             own thrust file, from the example's rail and site, in the ERA5 weather the example \
             reads. The log is the reference. They were compared as soon as they were flown.\n\
             - **Predicted first:** {} more public flights, each predicted in a pull request \
             merged before its log was compared ([the predictions][predictions], which give \
             their inputs). Their rows are in [their own section](#predicted-before-they-were-compared); \
             the summary counts all {}.\n\
             - **Heights:** a barometric altimeter reads the standard atmosphere's altitude of \
             the pressure it measures, less the pad's. hpr's height is read the same way, from \
             the pressure of the air it flew in at its center of mass, less the start's. Each \
             log of the flights compared first is read up to its apogee, stopping before the \
             recovery's pressure transients; each predicted flight's is read by the rule merged \
             with its prediction.\n\
             - **Trace RMS:** over the ascent, both clocks aligned where the trace first \
             reaches {} m, until the first of the two apogees. Only the flights compared first \
             have one.\n\
             - **Files:** the logs, thrust files and weather files are read from the pinned \
             checkouts and never committed; each one's SHA-256 is in the JSON, the predicted \
             flights' inputs' in the predictions' JSON.\n",
            self.generated_by,
            self.flights.len(),
            self.predicted_first.len(),
            s.flights,
            fmt_number(self.align_height_m, 0)
        );
        let _ = writeln!(
            out,
            "[m2-3b]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-3b\n\
             [adr-082]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-082-real-flights-read-from-refs-compared-over-the-ascent-with-checked-explanations-2026-09-26\n\
             [m2-3d2]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-3d2\n\
             [adr-328]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0328-the-2026-11-08-review-twelve-public-flights-predictions-first.md\n\
             [adr-342]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0342-the-errors-before-the-remaining-openrocket-parity-probes.md\n\
             [predictions]: public-predictions.md\n\
             [site]: https://hpr.fusionspace.co/accuracy.html#real-flights\n"
        );
        let _ = writeln!(out, "## Summary\n");
        let means = |means: &Means| {
            format!(
                "mean absolute apogee error {}%, with its sign {}%",
                fmt_number(means.mean_absolute_apogee_error_percent, 2),
                fmt_signed(means.mean_apogee_error_percent, 2)
            )
        };
        let _ = writeln!(
            out,
            "- Flights: {}: {} compared as soon as they were flown, {} predicted first.\n\
             - Mean absolute apogee error: {}% against a target of {}%: {}.\n\
             - Mean apogee error with its sign: {}%.\n\
             - Over the {} compared first: {}.\n\
             - Over the {} predicted first: {}.\n\
             - Over the {} tagged, with their predictions, as having every input traced: {}. \
             The flights compared first were compared before tags existed and carry none, so \
             they are not counted here.\n\
             - Over the {} flown in ERA5 weather: {}.\n\
             - {}\n\
             - Mean absolute apogee error were every \
             log a height, not a barometric reading: {}%.\n- Mean absolute apogee error with \
             only the logs known to be barometric read so, the assumed ones as heights: {}%.\n\
             - Largest trace RMS, over the {} compared first: {}% of its log's apogee.\n\
             - Outside the target: {}.\n- On \
             each example's own drag, the diagnostic flight, over the {} compared first: mean \
             absolute apogee error {}%.\n",
            s.flights,
            s.compared_first.flights,
            s.predicted_first.flights,
            fmt_number(s.mean_absolute_apogee_error_percent, 2),
            fmt_number(s.target_percent, 0),
            if s.within_target {
                "within target"
            } else {
                "outside target"
            },
            fmt_signed(s.mean_apogee_error_percent, 2),
            s.compared_first.flights,
            means(&s.compared_first),
            s.predicted_first.flights,
            means(&s.predicted_first),
            s.traced.flights,
            means(&s.traced),
            s.era5_weather.flights,
            means(&s.era5_weather),
            s.on_merged_predictions.as_ref().map_or_else(
                || {
                    format!(
                        "No merged prediction has been revised: each predicted flight's apogee \
                         today is within {} m of its merged prediction.",
                        crate::public_predictions::MERGED_WITHIN_M
                    )
                },
                |merged| {
                    format!(
                        "On the predictions as first merged, each revised one put back: {}.",
                        means(merged)
                    )
                }
            ),
            fmt_number(s.mean_absolute_height_apogee_error_percent, 2),
            fmt_number(s.mean_absolute_known_barometric_apogee_error_percent, 2),
            s.compared_first.flights,
            fmt_number(s.max_trace_rms_percent, 2),
            if s.outliers.is_empty() {
                "none".to_owned()
            } else {
                s.outliers.join(", ")
            },
            s.compared_first.flights,
            fmt_number(s.example_drag_mean_absolute_apogee_error_percent, 2)
        );
        out.push_str(&crate::known_issues::section(&self.known_issues()));
        let _ = writeln!(out, "## Flights compared first\n");
        let _ = writeln!(
            out,
            "| flight | altimeter | log apogee (m) | hpr apogee (m) | apogee error | hpr apogee \
             as a height (m) | log time to apogee (s) | hpr time to apogee (s) | trace RMS (m) | \
             trace RMS (% of apogee) | rows | hpr's largest Mach |"
        );
        let _ = writeln!(
            out,
            "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
        );
        for row in &self.flights {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {}% | {} | {} | {} | {} | {}% | {} | {} |",
                row.title,
                row.altimeter,
                fmt_number(row.log_apogee_m, 1),
                fmt_number(row.hpr_apogee_m, 1),
                fmt_signed(row.apogee_error_percent, 2),
                fmt_number(row.hpr_height_apogee_m, 1),
                fmt_number(row.log_time_to_apogee_s, 2),
                fmt_number(row.hpr_time_to_apogee_s, 2),
                fmt_number(row.trace_rms_m, 1),
                fmt_number(row.trace_rms_percent, 2),
                row.trace_rows,
                fmt_number(row.hpr_max_mach, 3)
            );
        }
        let _ = writeln!(out);
        self.predicted_first_section(&mut out);
        let _ = writeln!(out, "## On each example's own drag\n");
        let _ = writeln!(
            out,
            "A diagnostic, not a prediction, flown for the flights compared first: the same \
             flight with hpr's zero-lift drag replaced \
             by the drag the example's notebook specifies (a team's estimate: a table, a curve \
             from RASAero II or CFD, or a constant), on the example's radius. hpr's normal force \
             is its own in both. Where the error falls within the target, the miss is consistent \
             with hpr's drag; where it doesn't, it is elsewhere. The teams' drags are estimates \
             too, and one may have been tuned to its flight.\n"
        );
        let _ = writeln!(
            out,
            "| flight | example's drag | apogee (m) | apogee error | trace RMS (m) |"
        );
        let _ = writeln!(out, "|---|---|---:|---:|---:|");
        for row in &self.flights {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {}% | {} |",
                row.title,
                row.example_drag_source,
                fmt_number(row.example_drag_apogee_m, 1),
                fmt_signed(row.example_drag_apogee_error_percent, 2),
                fmt_number(row.example_drag_trace_rms_m, 1)
            );
        }
        let _ = writeln!(out);
        if self.flights.iter().any(|row| row.recorded_thrust.is_some()) {
            let _ = writeln!(out, "## On the thrust file as recorded\n");
            let _ = writeln!(
                out,
                "A second diagnostic, where an example reshapes its thrust file to a burn time and \
                 a total impulse: the same flight on the file as recorded (negative points read as \
                 zero), on hpr's own drag. Where the error falls within the target and the \
                 example's drag doesn't bring it there, the miss is consistent with the impulse \
                 the example sets.\n"
            );
            let _ = writeln!(
                out,
                "| flight | impulse as recorded (N s) | impulse reshaped (N s) | apogee (m) | apogee \
                 error |"
            );
            let _ = writeln!(out, "|---|---:|---:|---:|---:|");
            for row in &self.flights {
                if let Some(flown) = &row.recorded_thrust {
                    let _ = writeln!(
                        out,
                        "| {} | {} | {} | {} | {}% |",
                        row.title,
                        fmt_number(flown.impulse_ns, 1),
                        fmt_number(row.total_impulse_ns, 1),
                        fmt_number(flown.apogee_m, 1),
                        fmt_signed(flown.apogee_error_percent, 2)
                    );
                }
            }
            let _ = writeln!(out);
        }
        if self
            .flights
            .iter()
            .any(|row| row.pressure_reading_max_m.is_some() || row.gnss_apogee_m.is_some())
        {
            let _ = writeln!(
                out,
                "## Against the logs' own pressure and satellite heights\n"
            );
            let _ = writeln!(
                out,
                "Where a log keeps the pressure its height was read from, the height column's \
                 largest gap from the standard atmosphere's reading of that pressure shows how the \
                 altimeter reads. Where the flight logged a satellite (GNSS) altitude, its apogee \
                 above the pad is a geometric height: the log's barometric apogee over it is what \
                 the day's air did to the reading, beside what hpr's conversion does to its own \
                 apogee.\n"
            );
            let _ = writeln!(
                out,
                "| flight | height against its pressure (largest gap, m) | satellite apogee (m) | \
                 log apogee over it | hpr's reading over its height |"
            );
            let _ = writeln!(out, "|---|---:|---:|---:|---:|");
            let or_none = |value: Option<String>| value.unwrap_or_else(|| "n/a".to_owned());
            for row in self
                .flights
                .iter()
                .filter(|row| row.pressure_reading_max_m.is_some() || row.gnss_apogee_m.is_some())
            {
                let _ = writeln!(
                    out,
                    "| {} | {} | {} | {} | {} |",
                    row.title,
                    or_none(row.pressure_reading_max_m.map(|gap| fmt_number(gap, 3))),
                    or_none(row.gnss_apogee_m.map(|apogee| fmt_number(apogee, 1))),
                    or_none(
                        row.gnss_apogee_m
                            .map(|apogee| fmt_number(row.log_apogee_m / apogee, 3))
                    ),
                    fmt_number(row.hpr_apogee_m / row.hpr_height_apogee_m, 3)
                );
            }
            let _ = writeln!(out);
        }
        let _ = writeln!(
            out,
            "## Each flight's inputs\n\nThe flights compared first; a predicted flight's inputs \
             are in [the predictions][predictions].\n"
        );
        for row in &self.flights {
            let _ = writeln!(
                out,
                "- **{}** (`{}`): weather at {}; inputs from RocketPy 1.13.0's {}; altimeter: \
                 {}; total impulse flown {} N s{}.{}{}",
                row.title,
                row.design,
                row.weather_time_utc,
                row.source,
                row.altimeter_evidence,
                fmt_number(row.total_impulse_ns, 1),
                if row.negative_thrust_zeroed_ns == 0.0 {
                    String::new()
                } else {
                    format!(
                        ", {} N s of it from reading the file's negative thrust as zero",
                        fmt_number(row.negative_thrust_zeroed_ns, 2)
                    )
                },
                if row.note.is_empty() {
                    String::new()
                } else {
                    format!(" Note: {}.", row.note)
                },
                if row.explanation.is_empty() {
                    String::new()
                } else {
                    format!(
                        " Outside the target ({}): {}",
                        row.explanation_kind, row.explanation
                    )
                }
            );
        }
        self.validation_uncertainty_section(&mut out);
        let _ = write!(
            out,
            "\n## Sources\n\n{ERA5_CREDIT} {EUROC_2022_CONVERTED}\n"
        );
        out
    }

    /// The page's section on the numerical part of each flight's validation uncertainty: its
    /// comparison error, its two runs and their numerical part, and the sentence that gives the
    /// largest numerical part and the fewest times a flight's own goes into its error.
    fn validation_uncertainty_section(&self, out: &mut String) {
        let rows = &self.validation_uncertainty;
        let _ = writeln!(out, "\n## How much of each error the integrator could be\n");
        let _ = writeln!(
            out,
            "After ASME V&V 20, a standard for putting an uncertainty on a comparison of a \
             simulation with a measurement ([M1.14b16][m1-14b16], decision [ADR-373][adr-373]):\n\n\
             - **E**, the comparison error, is hpr's apogee less the log's.\n\
             - E is the model's own error plus three others: from the integrator, from the \
             inputs and from the log. Each of the three has a standard uncertainty, and while \
             they are independent the validation uncertainty u_val is their root sum of \
             squares.\n\
             - **u_num**, the integrator's part, is what this section gives. Each flight is \
             flown twice more: as the report flies it, and with the adaptive stepper's \
             tolerances divided by 32. The stepper's step goes as its tolerance to the power \
             1/5, so the second run takes about twice the steps; r is the measured ratio, the \
             second run's steps to apogee over the first's. E is the first run's, the coarser, \
             so its index is Roache's grid convergence index for the coarser of two runs, \
             3·|difference|·r⁴/(r⁴ − 1). That is a band of about 95%, about two standard \
             deviations, so u_num is half of it.\n\
             - The data part, the log's own apogee uncertainty, is the next section's \
             ([M1.14b17][m1-14b17]). The input part and the band, E ± 2·u_val, are the two \
             sections after it ([M1.14b18][m1-14b18]).\n\n\
             How far to trust it: u_num measures what a finer step changes, not the models, the \
             inputs or the logs. The order 4 is assumed, the dense output's formal order; the \
             flights' own order isn't measured, and a lower one would make the index larger.\n"
        );
        let _ = writeln!(
            out,
            "| flight | E (m) | apogee (m) | steps (report's run) | apogee, tolerances ÷ 32 (m) | steps (finer run) | r | u_num (mm) |"
        );
        let _ = writeln!(out, "|---|---:|---:|---:|---:|---:|---:|---:|");
        for row in rows {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} | {} | {} |",
                row.id,
                fmt_number(row.comparison_error_m, 1),
                fmt_number(row.apogee_m, 6),
                row.steps,
                fmt_number(row.apogee_step_halved_m, 6),
                row.steps_step_halved,
                row.refinement_ratio()
                    .map_or_else(|| "none".to_owned(), |r| fmt_number(r, 2)),
                fmt_number(row.numerical_m * 1e3, 4),
            );
        }
        let _ = writeln!(out, "\n{}\n", Self::smallest_share(rows));
        Self::data_uncertainty_section(rows, out);
        Self::input_uncertainty_section(rows, out);
        Self::band_section(rows, out);
        let _ = writeln!(
            out,
            "[m1-14b16]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m1-14b16\n\
             [m1-14b17]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m1-14b17\n\
             [m1-14b18]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m1-14b18\n\
             [adr-373]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/\
             0373-m1-14b7-in-three-the-numerical-part-first.md\n\
             [adr-375]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/\
             0375-m1-14b17-the-logs-part-of-a-real-flights-validation-uncertainty.md\n\
             [adr-376]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/\
             0376-m1-14b18-the-inputs-part-and-the-band.md\n\
             [vv20]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/\
             validation-uncertainty-vv20.md\n\
             [descent-wind]: descent-wind.md\n\
             [sigmas]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/\
             dispersion-sigmas.md\n\
             [era5-air]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/\
             era5-surface-temperature.md\n\
             [as-built]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/\
             as-built-mass-growth.md\n\
             [two-altimeters]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/\
             research/dual-altimeter-spread.md\n\
             [height-formulas]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/\
             research/altimeter-height-formulas.md\n\
             [vega-height]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/\
             research/cats-vega-height.md"
        );
    }

    /// The page's section on the data part: each log apogee's correction and standard
    /// uncertainty and their components, each with its source; the flights whose altimeter has no
    /// published accuracy; and the barometer's conversion, measured in both readings.
    fn data_uncertainty_section(
        rows: &[crate::validation_uncertainty::UncertaintyRow],
        out: &mut String,
    ) {
        let _ = writeln!(out, "## How much of each error the log could be\n");
        let _ = writeln!(
            out,
            "This section puts a correction and a standard uncertainty, the data part u_D, on \
             each log's own apogee, so that the band, below, can say how much of E the log could \
             explain ([M1.14b17][m1-14b17], decision [ADR-375][adr-375]). It uses published \
             figures for a kind of altimeter or its pressure sensor; they are not calibrations \
             of the units that flew.\n\n\
             - **What is uncertain.** The report takes both apogees as barometric readings: the \
             1976 standard atmosphere's altitude of the pressure at the apogee, less that of the \
             pressure on the pad. u_D is the uncertainty of the log's reading as that quantity. \
             The flights' table, above, says which logs name their altimeter and which are \
             taken as barometric; Genesis's and Lince's logs are read here as a CATS Vega's, \
             from their files ([the note][vega-height]).\n\
             - **Its components** are the pressure sensor's published error, its noise, the step \
             the log keeps, the gap between the altimeter's own height formula and the 1976 \
             standard's, and what the log's filter or this report's cut does where that is \
             measured. Each is a standard uncertainty in meters, taken as independent of the \
             others, and u_D is their root sum of squares.\n\
             - **Corrections.** Where something is known to make a log read low or high, the \
             log's apogee is corrected by that effect's mean, and only its spread stays in u_D. \
             The table gives each correction in brackets beside its component, their sum, and E \
             against the corrected log: E less the correction. A correction is signed: it is \
             what is added to the log's apogee. The report's own errors, above, stay on the \
             logs as logged.\n\
             - **The rules** are the *Guide to the expression of uncertainty in measurement*'s \
             (JCGM 100:2008). Bounds of ±a give a/√3 (4.3.7). A recognized effect of known sign \
             is corrected, not left in the uncertainty (3.2.4): for a log's error equally likely \
             anywhere from lo to hi, the correction is −(lo + hi)/2, and (hi − lo)/√12 stays \
             (F.2.4.5, with 4.3.7). A value kept in steps of δ gives δ/√12 (F.2.2.1). A maker's \
             \"typical\" figure has no rule in the guide; it is taken as one standard deviation, \
             the larger of the two readings it allows.\n\
             - **Pressure to height.** A pascal is 1/(ρ·g₀) of height, the standard \
             atmosphere's hydrostatic equation, with ρ its density there. The table gives it \
             twice: first at the apogee (the site's elevation plus the log's apogee), then on \
             the pad.\n\
             - **The zero on the pad.** A reading is the standard altitude of the pressure at \
             the apogee less that of the pressure on the pad. An error the same in pascals at \
             both would cancel if a pascal were the same height at both, but a pascal is more \
             height in the thinner air at the apogee. So the sensor's error on the pad leaves \
             its size times the difference between a pascal's height at the apogee and on the \
             pad: the \"pad offset\" component. The \"sensor\" component is how far the error may \
             have changed between the zero and the apogee.\n\n\
             Left out, for want of a published figure: the lag of a vented bay and its ports, a \
             bay outside 0 to 50 °C, the sensor's drift with age and with its supply voltage, \
             the pad sample's own noise and step, how far noise lifts the highest of many \
             samples on the two logs with a noise component, and whether a PerfectFlite takes \
             its pad as sea level ([the note][height-formulas]).\n\n\
             Which way the choices lean: a larger u_D makes a wider band later, which an error \
             fits inside more easily. Three choices lean it large. A \"typical\" figure is \
             taken as one standard deviation, the larger of the two readings it allows. The \
             Raven's one figure is used both for its error on the pad and for that error's \
             change since the zero: larger than using it once, though not the largest \
             reading, since as independent bounds on the two pressures it would give more. \
             Prometheus's noise is the sensor's at its noisiest setting, as the altimeter's \
             isn't published. One leans small: the sensor sheet's band after an autozero is \
             taken for the change since the altimeter's own zero on the pad, \
             which the sheet doesn't describe; its band with no autozero is twice as wide \
             ([ADR-375][adr-375] leaves this open). Against all of that, two altimeters flown \
             on one rocket differ by 0.39% at the median over 60 published flights, taking the \
             widest pair where a flight has three. Counting one pair a flight instead, and \
             taking a unit's errors as normal, one unit's standard deviation is about 0.34%: \
             0.26 to 0.41% by which pair a flight with three units counts, and about 0.25 to \
             0.65% in 95% of 4,000 redraws of the 60 flights ([the note][two-altimeters]). \
             The sentence under the table counts the flights whose u_D is a smaller share of \
             the apogee than 0.34%, and how that count moves across both ranges, each end \
             taken as far out as its rounding allows.\n"
        );
        let _ = writeln!(
            out,
            "| flight | altimeter | log apogee (m) | a pascal's height (m): at the apogee, on the pad | \
             components, with corrections in brackets (m) | correction (m) | u_D (m) | u_D, share \
             of the apogee | E corrected (m) | \\|E corrected\\| over u_D |"
        );
        let _ = writeln!(out, "|---|---|---:|---:|---|---:|---:|---:|---:|---:|");
        let or_none = |value: Option<f64>| {
            value.map_or_else(|| "none".to_owned(), |per_pascal| fmt_number(per_pascal, 4))
        };
        for row in rows {
            let (Some(data_m), Some(correction_m), Some(corrected_m)) = (
                row.data.data_m,
                row.data.correction_m,
                row.corrected_error_m(),
            ) else {
                continue;
            };
            let components = row
                .data
                .components
                .iter()
                .map(|each| {
                    if each.correction_m == 0.0 {
                        format!("{} {}", each.what, fmt_number(each.standard_m, 2))
                    } else {
                        format!(
                            "{} {} ({})",
                            each.what,
                            fmt_number(each.standard_m, 2),
                            fmt_signed(each.correction_m, 2)
                        )
                    }
                })
                .collect::<Vec<_>>()
                .join("; ");
            let _ = writeln!(
                out,
                "| {} | {} | {} | {}, {} | {} | {} | {} | {}% | {} | {} |",
                row.id,
                row.data.altimeter,
                fmt_number(row.log_apogee_m, 1),
                or_none(row.data.meters_per_pascal),
                or_none(row.data.pad_meters_per_pascal),
                components,
                fmt_signed(correction_m, 2),
                fmt_number(data_m, 2),
                fmt_number(100.0 * data_m / row.log_apogee_m, 2),
                fmt_number(corrected_m, 1),
                fmt_number(corrected_m.abs() / data_m, 1),
            );
        }
        let _ = writeln!(out, "\n{}\n", Self::smallest_data_share(rows));
        let _ = writeln!(out, "Where each component's figure is stated:\n");
        // Each source once, in the order the table first uses it, with the flights it serves.
        let mut sources: Vec<(&str, &str, Vec<&str>)> = Vec::new();
        for row in rows {
            for each in &row.data.components {
                match sources
                    .iter_mut()
                    .find(|(what, from, _)| (*what, *from) == (&*each.what, &*each.from))
                {
                    Some((_, _, flights)) => flights.push(&row.id),
                    None => sources.push((&each.what, &each.from, vec![&row.id])),
                }
            }
        }
        for (what, from, flights) in sources {
            let flights = flights
                .iter()
                .map(|id| format!("`{id}`"))
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(out, "- **{what}** ({flights}): {from}.");
        }
        let _ = writeln!(out, "\nNo published accuracy, so no u_D and no band:\n");
        for row in rows.iter().filter(|row| row.data.data_m.is_none()) {
            let _ = writeln!(
                out,
                "- `{}` ({}): {}.",
                row.id, row.data.altimeter, row.data.without
            );
        }
        let _ = writeln!(
            out,
            "\n### The barometer's conversion, in both readings\n\n\
             The standard atmosphere isn't the day's air, so a barometric reading isn't the \
             height climbed. That difference, the conversion, is not in u_D, because it is in \
             both readings: hpr's apogee is read through the same standard atmosphere, from the \
             pressure of the air it is flown in. The table measures it on each flight:\n\n\
             - **In hpr's reading:** hpr's apogee as the altimeter would read it, less its \
             height.\n\
             - **In the log's:** the log's apogee, less the height at which the same altimeter, \
             in the same air, would read it.\n\
             - **E as heights:** hpr's height less the log's, E with neither side read through \
             the barometer. The conversion grows with the height, so two apogees E apart don't \
             carry quite the same one, and E as heights differs from E by the difference. That \
             difference is E itself counted in the day's air instead of the standard's: a \
             share of E, not an error of the log or of hpr, and in meters it can be larger than \
             u_D. As a share of the apogee, which is how this report scores a flight, the two \
             are nearly the same number.\n"
        );
        let _ = writeln!(
            out,
            "| flight | conversion in hpr's reading (m) | in the log's (m) | E (m) | E, share of \
             the log's apogee | E as heights (m) | E as heights, share of the log's height |"
        );
        let _ = writeln!(out, "|---|---:|---:|---:|---:|---:|---:|");
        for row in rows {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {}% | {} | {}% |",
                row.id,
                fmt_number(row.conversion_m(), 2),
                fmt_number(row.log_conversion_m(), 2),
                fmt_number(row.comparison_error_m, 1),
                fmt_signed(100.0 * row.error_share(), 2),
                fmt_number(row.height_error_m(), 1),
                fmt_signed(100.0 * row.height_error_share(), 2),
            );
        }
        let _ = writeln!(out, "\n{}\n", Self::conversion_sentence(rows));
        let _ = writeln!(
            out,
            "What isn't in both readings is the air's own error. The log's altimeter read the \
             day's real air; \
             hpr's reads the air the flight is flown in, a reanalysis or the standard \
             atmosphere. Where they differ, hpr's reading moves and the log's doesn't: by about \
             0.35% of the reading for each kelvin of the air column ([the \
             note][height-formulas]). That is an input's uncertainty: the air is one of the \
             five inputs of the next section.\n"
        );
    }

    /// The page's section on the input part: each flight's five inputs moved alone and drawn
    /// together, the sentence that compares the two methods, and where each input's standard
    /// uncertainty is stated.
    pub(crate) fn input_uncertainty_section(
        rows: &[crate::validation_uncertainty::UncertaintyRow],
        out: &mut String,
    ) {
        use crate::input_uncertainty::{HYPERCUBES, SAMPLES, SAMPLES_EACH, stated};
        let _ = writeln!(out, "## How much of each error the inputs could be\n");
        let _ = writeln!(
            out,
            "The third part, u_input, is how far a flight's apogee moves over what isn't known \
             of its inputs ([M1.14b18][m1-14b18], decision [ADR-376][adr-376]). hpr flies each \
             flight on its example's stated mass, thrust curve, rail and weather file. None of \
             those is exact, and E carries their errors with the model's own.\n\n\
             - **Five inputs are moved:** the mass without motors, each motor's total impulse, \
             the wind, the rail's angle and the temperature of the air. The drag is not one of \
             them: it is the model this report tests. The impulse's factor scales a motor's \
             thrust and its propellant's mass together, as more or less of the same \
             propellant would.\n\
             - **Each has a standard uncertainty,** listed under the tables with its source. \
             Most are figures for a kind of input, not for this flight's own: no team here \
             published a measured uncertainty for its rocket, and the ones that hobby and \
             student sources print are nearly all assumed ([the survey][sigmas]).\n\
             - **Alone.** Each input is moved one standard uncertainty down and one up, the \
             rest held. Half the difference of the two apogees is that input's part: positive \
             where more of the input flies higher. The wind and the rail have two parts each, \
             one an axis. The root sum of squares of the seven is the local estimate of u_input, \
             one of the two ways V&V 20 gives ([the note][vv20]).\n\
             - **Together.** Each flight is flown {SAMPLES} times more with all seven numbers \
             drawn at once from normal distributions: the standard's other way. The draws are \
             {HYPERCUBES} Latin hypercubes of {SAMPLES_EACH} flights, which cut each input's \
             distribution into {SAMPLES_EACH} equal shares and fly every share once. u_input is \
             the standard deviation of the {SAMPLES} apogees. The table also gives each \
             hypercube's own spread: how far the two stand apart is how well the sample knows \
             its answer.\n\
             - **The air is drawn once.** A column ΔT warmer keeps its pressure on the pad and \
             its layers grow thicker. The flight is flown in that air, and the altimeter that \
             reads hpr's apogee reads the same air: the reading falls by about 0.35% a kelvin \
             while the height climbed rises a little in the thinner air.\n\
             - **A check.** Flown with nothing moved, each flight gives the report's own apogee \
             to the last bit, or the report is refused.\n"
        );
        let _ = writeln!(
            out,
            "How far to trust it: u_input is as good as the five figures put in, and a larger \
             u_input makes a wider band, which an error fits inside more easily.\n\n\
             - **Smaller readings taken.** The teams' masses are taken as weighed; a mass that \
             is a design figure would spread like the design file's row, about twenty times \
             wider. The impulse takes the floor of its range: 2.5% is the figure only if all \
             of the scatter between two tests of a motor is the test stand's. The range runs \
             to 3.56% if each test fired one motor, and to 5.03% if each figure is the mean of \
             three. Its \
             factor carries the propellant's mass with the thrust; more thrust from the same \
             propellant would move the apogee more. ERA5's wind takes the daytime figure; this \
             project's own comparison of ERA5 with flights' GPS descents stands further apart \
             than that, the canopy's own motion included ([the report][descent-wind]). ERA5's \
             air takes the lower end of 0.9 to 1.35 K. The band's section says what the \
             impulse's two higher figures do to the count.\n\
             - **Larger readings taken.** Air and wind that aren't the day's get bounds wide \
             enough for any day, on Prometheus too, whose weather file is of the same date a \
             year later and is likely nearer its day than that. The rail takes 1° across its \
             heading as well as along it, where the sources give 1° to 5° of heading, a \
             smaller turn on a rail near the vertical. An error in the wind or the air is \
             taken as the same at every height, which moves an apogee more than one that \
             changes with height.\n\
             - **Borrowed.** Three flights' thrust curves are their teams' own or of no stated \
             origin, and take the commercial motors' figure for want of one.\n\
             - **Left out,** each of which would add to u_input: the burn time at a fixed \
             impulse, the center of mass, a thrust or fin misalignment, the rail's length and \
             friction, the pad's pressure and the site's elevation. The inputs are drawn \
             independently.\n\
             - **Not corrected.** Four known effects have a sign and are left in E. hpr flies \
             ERA5's air dry, which reads 0.08% to 0.65% low ([the note][era5-air], §4). \
             Andromeda's and Juno III's thrust files stand off their motors' catalog or \
             recorded impulse, as the sections above say. A rocket as built is heavier than \
             its design file, by a median 7.4% of the dry mass ([the note][as-built]), so a \
             flight on a design file's mass is flown light and reads high from that cause. \
             The 10.75% such a mass takes here was measured about that median, and the draws \
             are centered on the file's value: the median is left in E. The band's section \
             says which call rests on it.\n"
        );
        let _ = writeln!(
            out,
            "Each number alone, half the difference of its two apogees (m), and the root sum \
             of squares of the seven:\n\n\
             | flight | mass | impulse | wind east | wind north | rail up | rail across | air \
             | root sum of squares |"
        );
        let _ = writeln!(out, "|---|---:|---:|---:|---:|---:|---:|---:|---:|");
        let seven = crate::input_uncertainty::Drawn::ALL.len();
        for row in rows {
            let components = &row.input.components;
            // A row read back from a report of another shape keeps the table's columns and
            // says what it holds, never a row of the wrong width.
            let halves = if components.len() == seven {
                components
                    .iter()
                    .map(|each| fmt_signed(each.half_difference_m(), 1))
                    .collect::<Vec<_>>()
                    .join(" | ")
            } else {
                let mut cells = vec!["not read".to_owned(); seven];
                cells[0] = format!("{} numbers, not {seven}", components.len());
                cells.join(" | ")
            };
            let _ = writeln!(
                out,
                "| {} | {halves} | {} |",
                row.id,
                fmt_number(row.input.local_m, 1),
            );
        }
        let _ = writeln!(
            out,
            "\nAll seven drawn together, {SAMPLES} flights:\n\n\
             | flight | each hypercube's spread (m) | u_input (m) | u_input, share of the \
             apogee | mean of the {SAMPLES} less the report's apogee (m) |"
        );
        let _ = writeln!(out, "|---|---:|---:|---:|---:|");
        for row in rows {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {}% | {} |",
                row.id,
                row.input
                    .hypercubes_m
                    .iter()
                    .map(|each| fmt_number(*each, 1))
                    .collect::<Vec<_>>()
                    .join(", "),
                fmt_number(row.input.input_m, 1),
                fmt_number(100.0 * row.input.input_m / row.apogee_m, 2),
                fmt_signed(row.input.mean_m - row.apogee_m, 1),
            );
        }
        let _ = writeln!(out, "\n{}\n", Self::input_sentence(rows));
        let _ = writeln!(out, "Where each input's standard uncertainty is stated:\n");
        // Each input's distinct figures, in the order flights first take them.
        let mut said: Vec<(
            &'static str,
            String,
            crate::input_uncertainty::Stated,
            Vec<&str>,
        )> = Vec::new();
        for row in rows {
            let Some(inputs) = stated(&row.id) else {
                continue;
            };
            for (name, which, figure) in inputs.each() {
                match said
                    .iter_mut()
                    .find(|(each, _, known, _)| *each == name && *known == figure)
                {
                    Some((.., flights)) => flights.push(&row.id),
                    None => said.push((name, which.written(figure.sigma), figure, vec![&row.id])),
                }
            }
        }
        for name in ["mass", "impulse", "wind", "rail", "air"] {
            for (_, written, figure, flights) in said.iter().filter(|(each, ..)| *each == name) {
                let flights = flights
                    .iter()
                    .map(|id| format!("`{id}`"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = writeln!(
                    out,
                    "- **{name}, {written}** ({flights}): {}. Source: {}.",
                    figure.basis,
                    Self::with_links(figure.from)
                );
            }
        }
        let _ = writeln!(out);
    }

    /// The sentence under the input part's table: the largest u_input in meters and as a share,
    /// on how many flights the impulse's part is the largest of the seven, and how far the
    /// local estimate and the two hypercubes stand from u_input, each rounded up so that "at
    /// most" stays true.
    pub(crate) fn input_sentence(rows: &[crate::validation_uncertainty::UncertaintyRow]) -> String {
        let share =
            |row: &crate::validation_uncertainty::UncertaintyRow| row.input.input_m / row.apogee_m;
        let (Some(largest), Some(largest_share)) = (
            rows.iter()
                .max_by(|a, b| a.input.input_m.total_cmp(&b.input.input_m)),
            rows.iter().max_by(|a, b| share(a).total_cmp(&share(b))),
        ) else {
            return "No flight has an input part.".to_owned();
        };
        let impulse_largest = rows
            .iter()
            .filter(|row| {
                let size = |at: usize| {
                    row.input
                        .components
                        .get(at)
                        .map_or(0.0, |each| each.half_difference_m().abs())
                };
                (0..row.input.components.len()).all(|at| size(1) >= size(at))
            })
            .count();
        // How far a figure stands from u_input, as a share of u_input.
        let apart = |row: &crate::validation_uncertainty::UncertaintyRow, other_m: f64| {
            if row.input.input_m > 0.0 {
                100.0 * (other_m - row.input.input_m).abs() / row.input.input_m
            } else {
                0.0
            }
        };
        let local =
            |row: &crate::validation_uncertainty::UncertaintyRow| apart(row, row.input.local_m);
        let cubes = |row: &crate::validation_uncertainty::UncertaintyRow| {
            row.input
                .hypercubes_m
                .iter()
                .map(|each| apart(row, *each))
                .fold(0.0, f64::max)
        };
        let furthest = |by: &dyn Fn(&crate::validation_uncertainty::UncertaintyRow) -> f64| {
            rows.iter()
                .max_by(|a, b| by(a).total_cmp(&by(b)))
                .map_or((0.0, ""), |row| (by(row), row.id.as_str()))
        };
        // "At most" rounds up, so that each bound stays true.
        let up = |percent: f64| fmt_number((percent * 10.0).ceil() / 10.0, 1);
        let (local_most, local_id) = furthest(&local);
        let (cubes_most, cubes_id) = furthest(&cubes);
        // How far the samples' mean lies under the report's apogee, and what the seven inputs'
        // own bends sum to on the flight where that is furthest.
        let under =
            |row: &crate::validation_uncertainty::UncertaintyRow| row.apogee_m - row.input.mean_m;
        let below = rows.iter().filter(|row| under(row) > 0.0).count();
        let mean = rows
            .iter()
            .max_by(|a, b| under(a).total_cmp(&under(b)))
            .filter(|row| under(row) > 0.0)
            .map_or_else(
                || {
                    format!(
                        "The samples' mean lies below the report's apogee on none of the {} \
                         flights.",
                        rows.len()
                    )
                },
                |row| {
                    let bends_m: f64 = row
                        .input
                        .components
                        .iter()
                        .map(|each| each.bend_m(row.apogee_m))
                        .sum();
                    format!(
                        "The samples' mean lies below the report's apogee on {below} of the {} \
                         flights, by at most {} m ({}). There the seven inputs' own bends, each \
                         the mean of an input's two flights alone less the report's apogee, \
                         sum to {} m. The band is about E on the report's own flight, not about \
                         the mean of the samples.",
                        rows.len(),
                        fmt_number((under(row) * 10.0).ceil() / 10.0, 1),
                        row.id,
                        fmt_signed(bends_m, 1),
                    )
                },
            );
        format!(
            "The largest u_input is {} m ({}); as a share of the apogee the largest is {}% ({}). \
             On {impulse_largest} of the {} flights the impulse's part is the largest of the \
             seven. The seven parts' root sum of squares stands at most {}% from u_input \
             ({local_id}), and a hypercube's own spread at most {}% from it ({cubes_id}). {mean}",
            fmt_number(largest.input.input_m, 1),
            largest.id,
            fmt_number(100.0 * share(largest_share), 2),
            largest_share.id,
            rows.len(),
            up(local_most),
            up(cubes_most),
        )
    }

    /// `text` with each path under `docs/` that ends in `.md` made a link to the file in the
    /// repository, so that a source named in a table of the code reaches its note in one click.
    pub(crate) fn with_links(text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = rest.find("docs/") {
            // A path starts the text or follows a space or a bracket: not the middle of a URL
            // or of another word. The character before it may already be written out, where a
            // skipped `docs/` ends right before this one.
            let starts = rest[..at]
                .chars()
                .next_back()
                .or_else(|| out.chars().next_back())
                .is_none_or(|before| before == ' ' || before == '(');
            if !starts {
                out.push_str(&rest[..at + 5]);
                rest = &rest[at + 5..];
                continue;
            }
            let path_len = rest[at..]
                .find(|c: char| !(c.is_ascii_alphanumeric() || "/-_.".contains(c)))
                .unwrap_or(rest.len() - at);
            let path = rest[at..at + path_len].trim_end_matches('.');
            out.push_str(&rest[..at]);
            if path.ends_with(".md") {
                let _ = write!(
                    out,
                    "[{path}](https://github.com/nrdptel/fusionspace-eridanus/blob/main/{path})"
                );
            } else {
                out.push_str(path);
            }
            rest = &rest[at + path.len()..];
        }
        out.push_str(rest);
        out
    }

    /// The page's section on the band: each flight's three parts, its validation uncertainty,
    /// and whether its error against the corrected log lies within twice it, with the count
    /// and how to read it.
    fn band_section(rows: &[crate::validation_uncertainty::UncertaintyRow], out: &mut String) {
        let k = crate::validation_uncertainty::COVERAGE_K;
        let _ = writeln!(
            out,
            "## The band: each error against its validation uncertainty\n"
        );
        let _ = writeln!(
            out,
            "The validation uncertainty u_val is the root sum of squares of the three parts, \
             √(u_num² + u_input² + u_D²), and the band is {k} times it either side of zero \
             ([M1.14b18][m1-14b18], decision [ADR-376][adr-376]). The error it is held against \
             is E against the corrected log, from the section on the logs.\n\n\
             - **Inside the band,** the integrator, the inputs and the log could between them \
             account for the whole error. The model's own error is then known only to be \
             smaller than |E| + {k}·u_val, and its sign isn't known. That is not a pass: it \
             says this comparison can't see the model's error through its inputs.\n\
             - **Outside it,** the three parts can't account for the error. What is left has \
             the sign of E and a size between |E| − {k}·u_val and |E| + {k}·u_val. It is the \
             model's error together with whatever the section above leaves out of u_input or \
             leaves uncorrected in E, and it is only as firm as the inputs' figures: the \
             sentence under the table says which calls change at the impulse's two higher \
             figures.\n\
             - **Meeting the band is not the aim.** A larger uncertainty always meets it, so a \
             count of flights inside rewards knowing less. What the band is for is the size \
             and sign of the model's error where it can be told (Eça, Dowding and Roache 2020, \
             p. 5; [the note][vv20]).\n\
             - **The factor {k}** takes the three parts' errors as roughly normal, for a band of \
             about 95%.\n\
             - **A flight with no u_D has no u_val** and no band: its log's part isn't known, \
             and without it the root sum of squares would be too small.\n"
        );
        let _ = writeln!(
            out,
            "| flight | E corrected (m) | u_num (m) | u_input (m) | u_D (m) | u_val (m) | \
             {k}·u_val (m) | \\|E corrected\\| over u_val | within {k}·u_val |"
        );
        let _ = writeln!(out, "|---|---:|---:|---:|---:|---:|---:|---:|---|");
        for row in rows {
            let parts = (
                row.corrected_error_m(),
                row.data.data_m,
                row.validation_m,
                row.within,
            );
            let (Some(corrected_m), Some(data_m), Some(validation_m), Some(within)) = parts else {
                let _ = writeln!(
                    out,
                    "| {} | none | {} | {} | none | none | none | none | no band |",
                    row.id,
                    fmt_number(row.numerical_m, 4),
                    fmt_number(row.input.input_m, 1),
                );
                continue;
            };
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                row.id,
                fmt_signed(corrected_m, 1),
                fmt_number(row.numerical_m, 4),
                fmt_number(row.input.input_m, 1),
                fmt_number(data_m, 2),
                fmt_number(validation_m, 1),
                fmt_number(k * validation_m, 1),
                if validation_m > 0.0 {
                    fmt_number(corrected_m.abs() / validation_m, 2)
                } else {
                    "none".to_owned()
                },
                if within { "yes" } else { "no" },
            );
        }
        let _ = writeln!(out, "\n{}\n", Self::band_sentence(rows));
    }

    /// The validation uncertainty a row would have with its impulse's standard uncertainty at
    /// `impulse_sigma` in place of its own, by the parts alone: the impulse's half difference
    /// scaled by the ratio of the two, the seven parts' root sum of squares taken again, and
    /// u_input scaled by the ratio of the new sum to the old. `None` for a row with no band.
    pub(crate) fn validation_at_impulse_m(
        row: &crate::validation_uncertainty::UncertaintyRow,
        impulse_sigma: f64,
    ) -> Option<f64> {
        let data_m = row.data.data_m?;
        let impulse = row.input.components.get(1)?;
        let scaled = if impulse.sigma > 0.0 && row.input.local_m > 0.0 {
            let half_m = impulse.half_difference_m();
            let grown_m = half_m * impulse_sigma / impulse.sigma;
            let local_m = (row.input.local_m * row.input.local_m - half_m * half_m
                + grown_m * grown_m)
                .max(0.0)
                .sqrt();
            row.input.input_m * local_m / row.input.local_m
        } else {
            row.input.input_m
        };
        Some(crate::validation_uncertainty::validation_uncertainty_m(
            row.numerical_m,
            scaled,
            data_m,
        ))
    }

    /// The sentences under the band's table: how many flights with a band lie within it and
    /// which, how many lie outside with hpr high and with hpr low, how many have no band, and
    /// what the count would be with the impulse's standard uncertainty at each top of its range
    /// ([`Self::validation_at_impulse_m`]), which flights lie outside at all three figures, and
    /// what it would be with a rocket's growth as built taken out of the flights on a design
    /// file's mass ([`Self::error_as_built_m`]).
    pub(crate) fn band_sentence(rows: &[crate::validation_uncertainty::UncertaintyRow]) -> String {
        let k = crate::validation_uncertainty::COVERAGE_K;
        let banded = rows
            .iter()
            .filter_map(|row| Some((row, row.corrected_error_m()?, row.within?)))
            .collect::<Vec<_>>();
        let without = rows.len() - banded.len();
        if banded.is_empty() {
            return format!(
                "No flight has a band: none of the {} has a u_D.",
                rows.len()
            );
        }
        let named = |pick: &dyn Fn(f64, bool) -> bool| {
            let ids = banded
                .iter()
                .filter(|(_, corrected_m, within)| pick(*corrected_m, *within))
                .map(|(row, ..)| row.id.as_str())
                .collect::<Vec<_>>();
            let list = if ids.is_empty() {
                String::new()
            } else {
                format!(" ({})", ids.join(", "))
            };
            (ids.len(), list)
        };
        let (inside, inside_ids) = named(&|_, within| within);
        let (high, high_ids) = named(&|corrected_m, within| !within && corrected_m > 0.0);
        let (low, low_ids) = named(&|corrected_m, within| !within && corrected_m <= 0.0);
        let other = crate::input_uncertainty::IMPULSE_OTHER_END;
        let listed = |ids: &[&str]| {
            if ids.is_empty() {
                String::new()
            } else {
                format!(" ({})", ids.join(", "))
            }
        };
        let three = crate::input_uncertainty::IMPULSE_MEAN_OF_THREE_END;
        let within_at = |impulse_sigma: f64| {
            banded
                .iter()
                .filter(|(row, corrected_m, _)| {
                    Self::validation_at_impulse_m(row, impulse_sigma)
                        .is_some_and(|validation_m| corrected_m.abs() <= k * validation_m)
                })
                .map(|(row, ..)| row.id.as_str())
                .collect::<Vec<_>>()
        };
        let at_other = within_at(other);
        let at_three = within_at(three);
        let outside_all = banded
            .iter()
            .filter(|(row, _, within)| {
                !within
                    && !at_other.contains(&row.id.as_str())
                    && !at_three.contains(&row.id.as_str())
            })
            .map(|(row, ..)| row.id.as_str())
            .collect::<Vec<_>>();
        // The flights on a design file's mass, with the median growth of a rocket as built
        // taken out of the error.
        let grown = banded
            .iter()
            .filter_map(|(row, _, _)| Some((row, Self::error_as_built_m(row)?)))
            .collect::<Vec<_>>();
        let as_built = if grown.is_empty() {
            String::new()
        } else {
            let within_as_built = banded
                .iter()
                .filter(|(row, corrected_m, _)| {
                    let error_m = Self::error_as_built_m(row).unwrap_or(*corrected_m);
                    row.validation_m
                        .is_some_and(|validation_m| error_m.abs() <= k * validation_m)
                })
                .map(|(row, ..)| row.id.as_str())
                .collect::<Vec<_>>();
            format!(
                " The other way: with a rocket's median growth as built, {}% of the mass \
                 without motors, taken out of each flight on a design file's mass, by the \
                 mass's flight alone, the errors would be {}, and at the figures used {} of \
                 the {} would lie within{}.",
                fmt_number(100.0 * crate::input_uncertainty::AS_BUILT_GROWTH, 1),
                grown
                    .iter()
                    .map(|(row, error_m)| format!("{} m ({})", fmt_signed(*error_m, 1), row.id))
                    .collect::<Vec<_>>()
                    .join(" and "),
                within_as_built.len(),
                banded.len(),
                listed(&within_as_built),
            )
        };
        format!(
            "Of the {} flights with a band, the corrected |E| is within {k}·u_val on {inside}\
             {inside_ids} and outside it on {}: hpr high on {high}{high_ids}, hpr low on {low}\
             {low_ids}. No u_D and so no band on {without} of the {} flights. The count moves \
             with the inputs' figures. With the impulse's standard uncertainty at {}%, the \
             top of its range if each certification test fired one motor, the seven parts put \
             {} of the {} within{}. At {}%, the top if each test's figure is the mean of three \
             motors, they put {} of the {} within{}. Outside at all three figures: {}{}.\
             {as_built}",
            banded.len(),
            high + low,
            rows.len(),
            fmt_number(100.0 * other, 2),
            at_other.len(),
            banded.len(),
            listed(&at_other),
            fmt_number(100.0 * three, 2),
            at_three.len(),
            banded.len(),
            listed(&at_three),
            outside_all.len(),
            listed(&outside_all),
        )
    }

    /// The error against the corrected log that a flight on a design file's mass would have
    /// with the median growth of a rocket as built taken out, m: the corrected error plus the
    /// apogee's change for that much more mass, taken along the line from the report's flight
    /// to the flight with one standard uncertainty more mass. `None` for a flight whose mass
    /// isn't a design file's, or with no band.
    pub(crate) fn error_as_built_m(
        row: &crate::validation_uncertainty::UncertaintyRow,
    ) -> Option<f64> {
        let inputs = crate::input_uncertainty::stated(&row.id)?;
        if !inputs.mass_is_a_design_files() {
            return None;
        }
        let corrected_m = row.corrected_error_m()?;
        let mass = row.input.components.first()?;
        (mass.sigma > 0.0).then(|| {
            corrected_m
                + (mass.high_m - row.apogee_m) * crate::input_uncertainty::AS_BUILT_GROWTH
                    / mass.sigma
        })
    }

    /// Which way the corrections move E, a sentence that starts with a space: away from zero
    /// where the corrected |E| is larger than |E| as logged, toward it where smaller. A
    /// correction that leaves |E| as it was, or an E that isn't finite, is in neither list. Empty when both are.
    fn corrections_lean(
        with_part: &[(
            &crate::validation_uncertainty::UncertaintyRow,
            f64,
            f64,
            f64,
        )],
    ) -> String {
        let (mut away, mut toward) = (Vec::new(), Vec::new());
        for (row, _, correction_m, corrected_m) in with_part {
            let (after, before) = (corrected_m.abs(), row.comparison_error_m.abs());
            if *correction_m == 0.0 || !after.is_finite() || !before.is_finite() {
                continue;
            }
            if after > before {
                away.push(row.id.as_str());
            } else if after < before {
                toward.push(row.id.as_str());
            }
        }
        let listed = |ids: &[&str]| match ids {
            [] => String::new(),
            [one] => (*one).to_owned(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        };
        match (away.is_empty(), toward.is_empty()) {
            (true, true) => String::new(),
            (false, true) => format!(
                " The corrections move E away from zero on {}.",
                listed(&away)
            ),
            (true, false) => format!(
                " The corrections move E toward zero on {}.",
                listed(&toward)
            ),
            (false, false) => format!(
                " The corrections move E away from zero on {} and toward it on {}.",
                listed(&away),
                listed(&toward)
            ),
        }
    }

    /// The sentence under the data part's table: how many flights have a u_D, the largest u_D
    /// and correction, how many are under the two-altimeter figure and how that count moves
    /// across the figure's two ranges (each end widened by [`TWO_ALTIMETERS_ROUNDING`]; it says
    /// these flights can't settle whether u_D is too small only where at most half are under the
    /// resampled range's low end and at least half under its high end), how many have a u_D of
    /// zero (and so no ratio), and the fewest times a flight's own u_D above zero goes into its
    /// corrected |E|, rounded down as [`Self::smallest_share`] rounds. It says the log's part
    /// can't account for the errors only where every corrected |E| is at least
    /// [`COVERAGE_K`](crate::validation_uncertainty::COVERAGE_K) times its u_D, the band's own
    /// factor.
    pub(crate) fn smallest_data_share(
        rows: &[crate::validation_uncertainty::UncertaintyRow],
    ) -> String {
        let with_part = rows
            .iter()
            .filter_map(|row| {
                Some((
                    row,
                    row.data.data_m?,
                    row.data.correction_m?,
                    row.corrected_error_m()?,
                ))
            })
            .collect::<Vec<_>>();
        let Some((largest, largest_m, ..)) =
            with_part.iter().max_by(|a, b| a.1.total_cmp(&b.1)).copied()
        else {
            return "No flight's altimeter has a published accuracy.".to_owned();
        };
        let without = rows.len() - with_part.len();
        let counted = format!(
            "{} of the {} flights have a u_D; {without} have none.",
            with_part.len(),
            rows.len()
        );
        let largest = format!(
            "The largest u_D is {} m ({}).",
            fmt_number(largest_m, 2),
            largest.id
        );
        let corrected = with_part
            .iter()
            .max_by(|a, b| a.2.abs().total_cmp(&b.2.abs()))
            .filter(|(_, _, correction_m, _)| *correction_m != 0.0)
            .map_or_else(
                || "No log is corrected.".to_owned(),
                |(row, _, correction_m, _)| {
                    format!(
                        "The largest correction is {} m ({}).",
                        fmt_signed(*correction_m, 2),
                        row.id
                    )
                },
            );
        let under_share = |share: f64| {
            with_part
                .iter()
                .filter(|(row, data_m, ..)| *data_m < share * row.log_apogee_m.abs())
                .count()
        };
        // A range's ends are the note's, to two decimals: count each as far out as that allows.
        let counts = |(low, high): (f64, f64)| {
            (
                under_share(low - TWO_ALTIMETERS_ROUNDING),
                under_share(high + TWO_ALTIMETERS_ROUNDING),
            )
        };
        let span = |(fewest, most): (usize, usize)| {
            if fewest == most {
                format!("{fewest}")
            } else {
                format!("{fewest} to {most}")
            }
        };
        let resampled = counts(TWO_ALTIMETERS_RESAMPLED);
        // Unsettled: even the low end leaves no more than half under, and even the high end
        // leaves no more than half over.
        let unsettled = 2 * resampled.0 <= with_part.len() && 2 * resampled.1 >= with_part.len();
        let under = format!(
            "On {} of the {} flights with a u_D, it is under {}% of the log's apogee, the \
             two-altimeter figure. Taking each end of a range as far out as its rounding allows, \
             the count is {} by which pair a flight with three units counts ({}% to {}%) and {} \
             across the resampled range ({}% to {}%){}",
            under_share(TWO_ALTIMETERS_PER_UNIT),
            with_part.len(),
            fmt_number(100.0 * TWO_ALTIMETERS_PER_UNIT, 2),
            span(counts(TWO_ALTIMETERS_BY_PAIR)),
            fmt_number(100.0 * TWO_ALTIMETERS_BY_PAIR.0, 2),
            fmt_number(100.0 * TWO_ALTIMETERS_BY_PAIR.1, 2),
            span(resampled),
            fmt_number(100.0 * TWO_ALTIMETERS_RESAMPLED.0, 2),
            fmt_number(100.0 * TWO_ALTIMETERS_RESAMPLED.1, 2),
            if unsettled {
                ", so these flights can't settle whether u_D is too small."
            } else {
                "."
            },
        );
        let opening = format!(
            "{counted} {largest} {corrected}{} {under}",
            Self::corrections_lean(&with_part)
        );
        let fewest = with_part
            .iter()
            .filter(|(_, data_m, _, corrected_m)| *data_m > 0.0 && corrected_m.is_finite())
            .map(|(row, data_m, _, corrected_m)| (corrected_m.abs() / data_m, &row.id))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let zero = with_part
            .iter()
            .filter(|(_, data_m, ..)| *data_m == 0.0)
            .count();
        let opening = match zero {
            0 => opening,
            1 => format!("{opening} One flight has a u_D of zero, so it has no ratio."),
            _ => format!("{opening} {zero} flights have a u_D of zero, so they have no ratio."),
        };
        match fewest {
            Some((times, id)) if times >= 1.0 => {
                let each = format!(
                    "Every flight with a u_D above zero has a corrected |E| at least {} times \
                     its own u_D; the fewest times is on {id}.",
                    Self::rounded_down(times)
                );
                if times >= crate::validation_uncertainty::COVERAGE_K {
                    format!(
                        "{opening} {each} So the log's part can't account for any of these \
                         errors either."
                    )
                } else {
                    format!("{opening} {each}")
                }
            }
            Some((_, id)) => {
                format!("{opening} On {id}, u_D is larger than the corrected |E|.")
            }
            None => opening,
        }
    }

    /// The sentence under the conversion's table: its largest size in a reading, the most it
    /// leaves in any flight's E, in meters and as a share, both rounded up so that "at most"
    /// stays true, and on how many flights with a u_D the meters exceed it.
    pub(crate) fn conversion_sentence(
        rows: &[crate::validation_uncertainty::UncertaintyRow],
    ) -> String {
        let size = |row: &crate::validation_uncertainty::UncertaintyRow| {
            row.conversion_m().abs().max(row.log_conversion_m().abs())
        };
        let left = |row: &crate::validation_uncertainty::UncertaintyRow| {
            (row.comparison_error_m - row.height_error_m()).abs()
        };
        let points = |row: &crate::validation_uncertainty::UncertaintyRow| {
            100.0 * (row.error_share() - row.height_error_share()).abs()
        };
        let (Some(largest), Some(most_left), Some(most_points)) = (
            rows.iter().max_by(|a, b| size(a).total_cmp(&size(b))),
            rows.iter().max_by(|a, b| left(a).total_cmp(&left(b))),
            rows.iter().max_by(|a, b| points(a).total_cmp(&points(b))),
        ) else {
            return "No flight has a conversion.".to_owned();
        };
        // "At most" rounds up, so that each bound stays true.
        let at_most_m = (left(most_left) * 10.0).ceil() / 10.0;
        let at_most = (points(most_points) * 100.0).ceil() / 100.0;
        let with_part = rows.iter().filter(|row| row.data.data_m.is_some()).count();
        let over = rows
            .iter()
            .filter(|row| row.data.data_m.is_some_and(|data_m| left(row) > data_m))
            .count();
        format!(
            "The conversion is as large as {} m in a reading ({}). E as heights differs from E \
             by at most {} m ({}), and as a share of the apogee by at most {} points ({}). In \
             meters that difference is larger than u_D on {over} of the {with_part} flights with \
             one.",
            fmt_number(size(largest), 1),
            largest.id,
            fmt_number(at_most_m, 1),
            most_left.id,
            fmt_number(at_most, 2),
            most_points.id,
        )
    }

    /// A count of times of at least 1, rounded down to two significant figures so that "at
    /// least N times" stays true, its digits grouped in threes from four digits. Integer
    /// arithmetic alone after the floor.
    fn rounded_down(times: f64) -> String {
        // `times` is at least 1 here and far under 2^64 for any apogee in meters.
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a finite ratio of at least 1, floored"
        )]
        let whole = times.floor() as u64;
        let mut scale = 1;
        while whole / scale >= 100 {
            scale *= 10;
        }
        let digits = (whole / scale * scale).to_string();
        // Grouped in threes from four digits, as the site's pages write numbers.
        let mut grouped = String::new();
        for (at, digit) in digits.chars().enumerate() {
            if at > 0 && digits.len() > 3 && (digits.len() - at).is_multiple_of(3) {
                grouped.push(',');
            }
            grouped.push(digit);
        }
        grouped
    }

    /// The sentence under the numerical part's table: the largest u_num, and the fewest times a
    /// flight's own u_num goes into its |E|, rounded down to two significant figures so that "at
    /// least N times" stays true. Integer arithmetic alone after one division, so every
    /// platform writes the same words.
    pub(crate) fn smallest_share(rows: &[crate::validation_uncertainty::UncertaintyRow]) -> String {
        let Some(largest) = rows
            .iter()
            .max_by(|a, b| a.numerical_m.total_cmp(&b.numerical_m))
        else {
            return "No flight has a numerical part.".to_owned();
        };
        let fewest = rows
            .iter()
            .filter(|row| row.numerical_m > 0.0 && row.comparison_error_m.is_finite())
            .map(|row| (row.comparison_error_m.abs() / row.numerical_m, &row.id))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((times, id)) = fewest else {
            return "Every flight's u_num is zero: its two runs gave the same apogee.".to_owned();
        };
        if times < 1.0 {
            return format!(
                "The largest u_num is {} mm ({}). On {id}, u_num is larger than |E|.",
                fmt_number(largest.numerical_m * 1e3, 4),
                largest.id
            );
        }
        let grouped = Self::rounded_down(times);
        format!(
            "The largest u_num is {} mm ({}). Every flight's |E| is at least {grouped} times its \
             own u_num; the fewest times is on {id}.",
            fmt_number(largest.numerical_m * 1e3, 4),
            largest.id
        )
    }

    /// The page's section on the flights predicted first: each merged prediction beside its
    /// log's apogee and its error, the numbers shown beside them and never counted, and each
    /// flight's log, rule and tags.
    fn predicted_first_section(&self, out: &mut String) {
        if self.predicted_first.is_empty() {
            return;
        }
        let _ = writeln!(out, "## Predicted before they were compared\n");
        let _ = writeln!(
            out,
            "Each of these flights' predictions was merged before its log was read as numbers \
             ([the predictions][predictions]). The merged prediction is the number that pull \
             request printed; hpr's apogee today is what `{}` flies now, and the error counted \
             is today's. A merged prediction is never edited: one that changed is revised \
             beside it, with the reason, and both errors are given. The log's apogee is read by \
             the rule merged with the prediction. No explanation is claimed for a miss here: the \
             two diagnostics below are not flown for these flights, and what each record leaves \
             untraced was written down with the prediction.\n",
            self.generated_by
        );
        let _ = writeln!(
            out,
            "| flight | altimeter | log apogee (m) | merged prediction (m) | hpr apogee today (m) \
             | apogee error | merged prediction's error | every input traced | hpr apogee as a \
             height (m) | log rows | hpr's largest Mach | impulse flown (N s) |"
        );
        let _ = writeln!(
            out,
            "|---|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|"
        );
        for row in &self.predicted_first {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {}% | {}% | {} | {} | {} | {} | {} |",
                row.title,
                row.altimeter,
                fmt_number(row.log_apogee_m, 1),
                fmt_number(row.merged_apogee_m, 1),
                fmt_number(row.hpr_apogee_m, 1),
                fmt_signed(row.apogee_error_percent, 2),
                fmt_signed(row.merged_apogee_error_percent, 2),
                if row.all_inputs_traced {
                    "yes"
                } else {
                    "no: not traced"
                },
                fmt_number(row.hpr_height_apogee_m, 1),
                row.log_rows,
                fmt_number(row.hpr_max_mach, 3),
                fmt_number(row.total_impulse_ns, 1)
            );
        }
        let _ = writeln!(out);
        let shown: Vec<(&ComparedPrediction, &crate::predicted_first::ShownOnly)> = self
            .predicted_first
            .iter()
            .flat_map(|row| {
                [&row.catalog_curve, &row.openrocket_stored]
                    .into_iter()
                    .flatten()
                    .map(move |shown| (row, shown))
            })
            .collect();
        if !shown.is_empty() {
            let _ = writeln!(
                out,
                "Shown beside them and never counted in a mean:\n\n\
                 | flight | what | apogee (m) | error against the log |\n|---|---|---:|---:|"
            );
            for (row, shown) in shown {
                let _ = writeln!(
                    out,
                    "| {} | {} | {} | {}% |",
                    row.title,
                    shown.what,
                    fmt_number(shown.apogee_m, 1),
                    fmt_signed(shown.apogee_error_percent, 2)
                );
            }
            let _ = writeln!(out);
        }
        for row in &self.predicted_first {
            let _ = writeln!(
                out,
                "- **{}** (`{}`): {}, flown in {}, on {} N s of impulse{}. The log is `{}`, {} rows. \
                 Its apogee is read as {}.{}{} {}",
                row.title,
                row.id,
                row.design,
                row.weather,
                fmt_number(row.total_impulse_ns, 1),
                row.catalog_total_impulse_ns
                    .map_or(String::new(), |catalog| {
                        format!(
                            ", {}% against the {} N s of the catalog's curve shown above",
                            fmt_signed(percent_of(row.total_impulse_ns, catalog), 1),
                            fmt_number(catalog, 1)
                        )
                    }),
                row.reference_log,
                row.log_rows,
                row.reference_rule,
                row.log_highest_sample_m.map_or(String::new(), |highest| {
                    format!(
                        " Its highest sample is {} m, {} m from that apogee: shown, not compared.",
                        fmt_number(highest, 1),
                        fmt_signed(highest - row.log_apogee_m, 1)
                    )
                }),
                row.revised_because
                    .as_ref()
                    .map_or(String::new(), |because| format!(
                        " Revised, because {}.",
                        because.trim_end_matches('.')
                    )),
                if row.untraced.is_empty() {
                    "Every input is traced to its record.".to_owned()
                } else {
                    format!("Not traced: {}.", row.untraced.join("; "))
                }
            );
        }
        let _ = writeln!(out);
    }
}

/// What one altimeter's apogee is off by, as a share of it, if two flown on one rocket err alike,
/// independently and normally: 0.34%, the reading `docs/research/dual-altimeter-spread.md` (§5)
/// takes from one pair a flight over its 60 published flights, a pair drawn at random from a
/// flight with three units (one pair's median gap is 0.954 standard deviations of one unit).
/// The data part's makers' figures are set beside it, not replaced by it.
pub(crate) const TWO_ALTIMETERS_PER_UNIT: f64 = 0.0034;

/// [`TWO_ALTIMETERS_PER_UNIT`]'s range by which pair each flight with three units counts, as a
/// share of the apogee: 0.26% to 0.41% (§5 of the same note).
pub(crate) const TWO_ALTIMETERS_BY_PAIR: (f64, f64) = (0.0026, 0.0041);

/// [`TWO_ALTIMETERS_PER_UNIT`]'s 95% range from resampling the note's 60 flights, as a share of
/// the apogee: about 0.25% to 0.65% (§5 of the same note).
pub(crate) const TWO_ALTIMETERS_RESAMPLED: (f64, f64) = (0.0025, 0.0065);

/// Half the last digit the note gives the two ranges' ends to, as a share of the apogee: 0.005
/// points. A log can sit nearer an end than its rounding, so the report counts each end this far
/// outward, the widest the note's figures allow.
pub(crate) const TWO_ALTIMETERS_ROUNDING: f64 = 0.000_05;

pub(crate) fn fmt_number(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}")
}

fn fmt_signed(value: f64, decimals: usize) -> String {
    format!("{value:+.decimals$}")
}

#[cfg(test)]
mod tests {
    use hpr_atmos::Ussa76;

    use super::*;

    const ENG: &str = "; a comment\nK1 54 579 6 1.4 2.2 AT\n 0.1 100 ; peak\n 0.5 50\n 1.0 0\n";

    /// Cavour's log (RocketPy's `polito/altimeter_cavour.csv`, MIT) is the CATS Vega's radio
    /// telemetry. Its rows around apogee, as the file has them: the coast peaks at 2,785 m at
    /// 23.1 to 23.2 s, the row at 23.6 s is the first the ground station tags Drogue, and the
    /// 2,787 m and 2,789 m after it are a jump in the filter's height the rocket can't fly, about
    /// 2 s before the drogue channel's continuity is first lost (#818). The record reads the log to that event, so its
    /// apogee is the coast's.
    #[test]
    fn cavours_log_is_read_to_its_apogee_event() {
        let excerpt = "ts,altitude[m],velocity[m/s],latitude,longitude\n\
                       22.9,2784,3,39.3841,-8.2913\n23.0,2784,2,39.3841,-8.2913\n\
                       23.1,2785,1,39.3841,-8.2913\n23.2,2785,0,39.3841,-8.2913\n\
                       23.4,2784,-2,39.3841,-8.2913\n23.6,2781,-5,39.3841,-8.2913\n\
                       23.7,2787,0,39.3841,-8.2913\n23.8,2789,2,39.3841,-8.2913\n\
                       24.0,2785,-2,39.3841,-8.2913\n";
        let cavour = FLIGHTS
            .iter()
            .find(|flight| flight.id == "cavour")
            .expect("Cavour is a listed flight");
        let rows = parse_log(cavour.id, &cavour.log, excerpt).unwrap();
        assert_eq!(rows.last().copied(), Some((23.6, 2781.0)));
        assert_eq!(highest(&rows), (23.1, 2785.0));
    }

    /// In the standard atmosphere a barometric altimeter reads the geopotential height climbed.
    /// On a day 20 K warmer at every height, with the same sea-level pressure, each pressure's
    /// geopotential height in the troposphere is `(T₀ + ΔT) / T₀` times the standard's, so the
    /// altimeter reads exactly `T₀ / (T₀ + ΔT)` = 288.15 / 308.15 of the height climbed.
    #[test]
    fn a_barometer_reads_the_standard_atmospheres_altitude() {
        let climbed = hpr_atmos::ussa76::geopotential_from_geometric_m(4400.0).unwrap()
            - hpr_atmos::ussa76::geopotential_from_geometric_m(1401.0).unwrap();
        let standard = Ussa76::standard();
        let barometer = Barometer::on_pad(&standard, 1400.0, 1.0).unwrap();
        let reading = barometer.reading_m(3000.0).unwrap();
        assert!((reading - climbed).abs() < 1e-6, "{reading} vs {climbed}");
        assert_eq!(barometer.reading_m(1.0).unwrap(), 0.0);

        let warm = Ussa76::with_offset(20.0, 101_325.0).unwrap();
        let reading = Barometer::on_pad(&warm, 1400.0, 1.0)
            .unwrap()
            .reading_m(3000.0)
            .unwrap();
        let expected = climbed * 288.15 / 308.15;
        assert!(
            (reading - expected).abs() < 1e-9 * climbed,
            "{reading} vs {expected}"
        );
    }

    /// The inverse: on the same warm day, a reading of `288.15 / 308.15` of the geopotential
    /// height climbed from a pad 1400 m up is 3000 m climbed, and on the standard day a reading of
    /// the geopotential height climbed is the geometric height. A warm day's reading turns into
    /// more height than it says, a cold day's into less; and readings below the site's own, not
    /// finite, or past 100 km are refused by name.
    #[test]
    fn a_barometers_reading_turns_back_into_height() {
        let geopotential = |m: f64| hpr_atmos::ussa76::geopotential_from_geometric_m(m).unwrap();
        let climbed = geopotential(4400.0) - geopotential(1400.0);
        let standard = Ussa76::standard();
        let barometer = Barometer::on_pad(&standard, 1400.0, 0.0).unwrap();
        let height = barometer.height_m(climbed).unwrap();
        assert!((height - 3000.0).abs() < 1e-6, "{height}");
        assert_eq!(barometer.height_m(0.0).unwrap(), 0.0);

        let warm = Ussa76::with_offset(20.0, 101_325.0).unwrap();
        let barometer = Barometer::on_pad(&warm, 1400.0, 0.0).unwrap();
        let height = barometer.height_m(climbed * 288.15 / 308.15).unwrap();
        assert!((height - 3000.0).abs() < 1e-6, "{height}");
        let reading = 2500.0;
        assert!(barometer.height_m(reading).unwrap() > reading);
        let round_trip = barometer.reading_m(barometer.height_m(reading).unwrap());
        assert!((round_trip.unwrap() - reading).abs() < 1e-9 * reading);

        let cold = Ussa76::with_offset(-20.0, 101_325.0).unwrap();
        let barometer = Barometer::on_pad(&cold, 1400.0, 0.0).unwrap();
        assert!(barometer.height_m(reading).unwrap() < reading);

        for refused in [-10.0, f64::NAN, f64::INFINITY, 1.0e6] {
            match barometer.height_m(refused) {
                Err(hpr_atmos::AtmosError::Domain { what, .. }) => {
                    assert_eq!(what, "barometric reading", "{refused}");
                }
                other => panic!("{refused}: {other:?}"),
            }
        }
    }

    /// The pressure gap against the standard's troposphere in closed form,
    /// `p = 101325 Pa (1 − L H / T₀)^(g₀′ M₀ / (R* L))`, on a pad 1400 m up and a height column
    /// in feet: a height 5 m off its pressure's reading less the pad's gives a 5 m gap, a row
    /// whose pressure doesn't read is skipped, and rows past the cut don't count. A log whose
    /// apogee row is one of the skipped rows is refused, so the signed gap is the apogee's.
    #[test]
    fn a_height_column_is_held_to_its_pressure() {
        let pressure_hpa = |h: f64| {
            1013.25 * (1.0 - 0.0065 * h / 288.15).powf(9.806_65 * 28.9644 / (8314.32 * 0.0065))
        };
        let feet = |m: f64| m / 0.3048;
        let text = format!(
            "t,h,p\n0,0,{}\n1,{},{}\n2,{},{}\n3,{},x\n4,9999,{}\n",
            pressure_hpa(1400.0),
            feet(1000.0),
            pressure_hpa(2400.0),
            feet(2005.0),
            pressure_hpa(3400.0),
            feet(1500.0),
            pressure_hpa(1400.0)
        );
        let log = Log {
            file: "x.csv",
            header_lines: 1,
            time_column: 0,
            height_column: 1,
            meters_per_unit: 0.3048,
            until_s: Some(3.5),
            altimeter: Altimeter::Barometric(""),
            pressure: Some((2, 100.0)),
            gnss: None,
        };
        let (largest, at_apogee) = pressure_reading_gap_m(&log, 2, 100.0, &text).unwrap();
        assert!((largest - 5.0).abs() < 1e-6, "{largest}");
        // The highest row read is the third, 5 m above its pressure's reading: the sign is kept.
        assert!((at_apogee - 5.0).abs() < 1e-6, "{at_apogee}");
        assert!(pressure_reading_gap_m(&log, 2, 100.0, "t,h,p\n").is_err());
        // The same log with its apogee on the row whose pressure doesn't read.
        let higher = text.replacen(&format!("3,{},x", feet(1500.0)), "3,9999,x", 1);
        assert_ne!(higher, text);
        let refused = pressure_reading_gap_m(&log, 2, 100.0, &higher).unwrap_err();
        assert!(
            refused.contains("apogee row, at 3 s, has no pressure"),
            "{refused}"
        );
        // A height column 10 m above its pressure's reading on the way up and 3 m below it at
        // the top: the largest gap is the first, the apogee's the second, with its sign.
        let text = format!(
            "t,h,p\n0,0,{}\n1,{},{}\n2,{},{}\n",
            pressure_hpa(1400.0),
            feet(1010.0),
            pressure_hpa(2400.0),
            feet(1997.0),
            pressure_hpa(3400.0),
        );
        let (largest, at_apogee) = pressure_reading_gap_m(&log, 2, 100.0, &text).unwrap();
        assert!((largest - 10.0).abs() < 1e-6, "{largest}");
        assert!((at_apogee + 3.0).abs() < 1e-6, "{at_apogee}");
    }

    /// A satellite apogee is above the first row, in the file's units; a first row far from the
    /// site, or a log that never climbs, is refused.
    #[test]
    fn a_satellite_apogee_is_above_its_first_row() {
        let gnss = Gnss {
            file: "g.csv",
            header_lines: 1,
            time_column: 0,
            altitude_column: 1,
            meters_per_unit: 0.3048,
        };
        let text = "t,alt\n0,4600\n1,5100\n2,5600\n3,5400\n";
        let apogee = satellite_apogee_m(&gnss, text, 1400.0).unwrap();
        assert!((apogee - 304.8).abs() < 1e-9, "{apogee}");
        assert!(satellite_apogee_m(&gnss, text, 0.0).is_err());
        assert!(satellite_apogee_m(&gnss, "t,alt\n0,4600\n1,4600\n", 1400.0).is_err());
        assert!(satellite_apogee_m(&gnss, "t,alt\n", 1400.0).is_err());
        assert!(satellite_apogee_m(&gnss, "t,alt\n0,0\n1,500\n", 100.0).is_err());
    }

    #[test]
    fn an_eng_file_reads_as_rocketpy_reads_it() {
        let (points, removed) = parse_thrust("t", "a.eng", ENG, None, None).unwrap();
        assert_eq!(
            points,
            vec![(0.0, 0.0), (0.1, 100.0), (0.5, 50.0), (1.0, 0.0)]
        );
        assert_eq!(removed, 0.0);
        // A first data line of `0 0` is the description, as in RocketPy's `import_eng`.
        let headless = "0 0\n0.003 281.69\n1.0 0\n";
        let (points, _) = parse_thrust("t", "b.eng", headless, None, None).unwrap();
        assert_eq!(points, vec![(0.0, 0.0), (0.003, 281.69), (1.0, 0.0)]);
    }

    #[test]
    fn a_burn_time_clips_with_the_curves_value_at_the_end() {
        let (points, _) = parse_thrust("t", "a.eng", ENG, Some(0.3), None).unwrap();
        assert_eq!(points, vec![(0.0, 0.0), (0.1, 100.0), (0.3, 75.0)]);
        // Past the last time, the last time.
        let (points, _) = parse_thrust("t", "a.eng", ENG, Some(2.0), None).unwrap();
        assert_eq!(points.last(), Some(&(1.0, 0.0)));
    }

    #[test]
    fn a_reshape_scales_time_then_thrust_to_the_impulse() {
        let csv = "0,10\n1,10\n2,-2\n";
        let (points, removed) = parse_thrust("t", "a.csv", csv, None, Some((4.0, 90.0))).unwrap();
        // Times double; the trapezoid of (0,10),(2,10),(4,-2) is 20 + 8 = 28, so thrusts scale
        // by 90/28, and the negative end is read as zero, which adds its negative share back.
        let k = 90.0 / 28.0;
        assert_eq!(points[0], (0.0, 10.0 * k));
        assert_eq!(points[1], (2.0, 10.0 * k));
        assert_eq!(points[2], (4.0, 0.0));
        assert!((removed - (0.5 * 2.0 * 10.0 * k - 0.5 * 2.0 * (10.0 - 2.0) * k)).abs() < 1e-12);
    }

    #[test]
    fn a_log_skips_rows_that_do_not_read_and_stops_at_its_end() {
        let log = Log {
            file: "x.csv",
            header_lines: 1,
            time_column: 0,
            height_column: 1,
            meters_per_unit: 0.3048,
            until_s: Some(2.0),
            altimeter: Altimeter::Barometric(""),
            pressure: None,
            gnss: None,
        };
        let text = "t,h\n0,0\n1, 100\n1.5,\n2,200\n3,9999\n";
        let rows = parse_log("t", &log, text).unwrap();
        assert_eq!(rows, vec![(0.0, 0.0), (1.0, 30.48), (2.0, 60.96)]);
    }

    #[test]
    fn traces_align_at_the_height_and_compare_to_the_first_apogee() {
        // The log is hpr's trace three seconds later: aligned at 30 m, the RMS is zero whatever
        // the clocks, and it runs to the log's apogee, hpr's being later.
        let rise = |t: f64| 100.0 * t * t;
        let hpr: Vec<(f64, f64)> = (0..=1200)
            .map(|i| 0.01 * f64::from(i))
            .map(|t| (t, rise(t)))
            .collect();
        let log: Vec<(f64, f64)> = (0..=1000)
            .map(|i| 0.01 * f64::from(i))
            .map(|t| (t + 3.0, rise(t)))
            .collect();
        let got = compare_traces(&log, &hpr, 12.0).unwrap();
        assert!(got.rms_m < 1e-9, "{got:?}");
        let align = 30.0_f64.sqrt() / 10.0;
        assert!(
            (got.log_time_to_apogee_s - (10.0 - align)).abs() < 1e-3,
            "{got:?}"
        );
        assert!(
            (got.hpr_time_to_apogee_s - (12.0 - align)).abs() < 1e-3,
            "{got:?}"
        );
        // Every log row from the crossing (between 0.54 and 0.55 s) to its apogee.
        assert_eq!(got.rows, 1000 - 55 + 1);
        // Heights 10 m higher after the crossing give an RMS of 10 m.
        let higher: Vec<(f64, f64)> = log
            .iter()
            .map(|&(t, h)| (t, if h > 40.0 { h + 10.0 } else { h }))
            .collect();
        let got = compare_traces(&higher, &hpr, 12.0).unwrap();
        assert!(got.rms_m > 9.9 && got.rms_m <= 10.0, "{got:?}");
    }

    #[test]
    fn the_flights_take_their_thrust_from_the_design_fixtures_record() {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../validation/fixtures/design/rocketpy-rocket-mass.json"
        ))
        .unwrap();
        for flight in &FLIGHTS {
            let name = flight.design.trim_start_matches("rocketpy-");
            let case = fixture["cases"]
                .as_array()
                .unwrap()
                .iter()
                .find(|case| case["name"] == name)
                .unwrap_or_else(|| panic!("{} has no fixture case", flight.id));
            assert!(case["original_thrust_source"].is_string(), "{}", flight.id);
        }
    }
}
