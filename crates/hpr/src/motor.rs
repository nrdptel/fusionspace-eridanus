//! A solid rocket motor, ready to go in a rocket's motor tube.

use hpr_motor::{Catalog, Delay, MotorError, ParseWarning, SolidMotor, eng, rse};
use serde::Serialize;

use crate::error::{Error, non_negative, positive};

/// A commercial solid motor: its designation, its case's size, its thrust curve and masses, and
/// the delay of its ejection charge, if it has one.
///
/// Three ways to get one:
///
/// - [`Motor::from_catalog`]: a motor from the catalog built into HPR Sim, by its designation or
///   common name, with the catalog's size, masses and thrust curve.
/// - [`Motor::from_eng`]: a RASP `.eng` file's text, as ThrustCurve.org serves it, or
///   [`Motor::from_rse`]: a RockSim `.rse` file's.
/// - [`Motor::new`]: a [`SolidMotor`] you built with [`hpr_motor`], and its case's size.
///
/// ```
/// use hpr::Motor;
///
/// let motor = Motor::from_catalog("H54")?.with_delay_s(10.0)?;
/// assert_eq!(motor.designation(), "168H54-10A");
/// assert_eq!(motor.diameter_m(), 0.029);
/// # Ok::<(), hpr::Error>(())
/// ```
///
/// It serializes, for a record of what was flown, but doesn't deserialize: its constructors check
/// what goes in.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Motor {
    designation: String,
    diameter_m: f64,
    length_m: f64,
    motor: SolidMotor,
    delay: Option<Delay>,
    /// What building it warned of ([`Motor::warnings`]); left out of the record when there is
    /// none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    warnings: Vec<String>,
}

/// A motor file's warnings, each naming its line.
fn file_warnings(warnings: &[ParseWarning]) -> Vec<String> {
    warnings
        .iter()
        .map(|warning| format!("line {}: {}", warning.line, warning.message))
        .collect()
}

impl Motor {
    /// A motor of case diameter `diameter_m` and length `length_m`, called `designation`, with no
    /// ejection delay.
    ///
    /// # Errors
    ///
    /// [`Error::EmptyDesignation`] for an empty designation, and [`Error::Domain`] for a diameter
    /// or length that isn't finite and positive.
    pub fn new(
        designation: &str,
        motor: SolidMotor,
        diameter_m: f64,
        length_m: f64,
    ) -> Result<Self, Error> {
        if designation.trim().is_empty() {
            return Err(Error::EmptyDesignation);
        }
        Ok(Self {
            designation: designation.to_owned(),
            diameter_m: positive("motor diameter, m", diameter_m)?,
            length_m: positive("motor length, m", length_m)?,
            motor,
            delay: None,
            warnings: Vec::new(),
        })
    }

    /// The motor in HPR Sim's built-in catalog whose designation or common name is `name`, ignoring
    /// case, spaces and hyphens but for one between two digits (`"H54"`, `"168H54-10A"`, `"k 400"`;
    /// [`hpr_motor::catalog::same_motor_name`]), with its default thrust curve: a bundled file
    /// within 1% of ThrustCurve.org's stated figures where it has one
    /// ([`hpr_motor::catalog::CatalogMotor::default_curve`]). A failing file flies with its warning
    /// in [`Motor::warnings`], as `hpr sim --motor` prints it. Only motors with a bundled curve can
    /// fly: 924 of the catalog's 1,004, which `hpr motors list` lists ([motor page][motor-page]).
    /// The delay is not set, whatever the designation says: give it with [`Motor::with_delay_s`].
    ///
    /// [motor-page]: https://hpr.fusionspace.co/physics/motor.html
    ///
    /// # Errors
    ///
    /// - [`Error::NoSuchMotor`] if no motor matches.
    /// - [`Error::DelayInName`] if none matches, but some do without the delay the name ends with,
    ///   as `"G12-5"` does; each is listed by a name that finds it alone.
    /// - [`Error::NoCurve`] if the one motor that matches has no bundled curve.
    /// - [`Error::AmbiguousMotor`] if several motors match, with a curve or without, as a common
    ///   name can (`"I175"` matches two) and a name several makers use does (`"G80"`); each is
    ///   listed by a name that finds it alone: its designation, or its
    ///   maker's short name and its designation where makers share it (`"Estes C6"`).
    /// - [`Error::Motor`] if the catalog or the motor's curve can't be read (never, for the
    ///   bundled ones: their tests read them all).
    pub fn from_catalog(name: &str) -> Result<Self, Error> {
        Self::from_catalog_in(Catalog::bundled()?, name)
    }

    /// As [`Motor::from_catalog`], in `catalog` rather than the built-in one: the motor whose
    /// designation or common name is `name`, with its default curve.
    ///
    /// # Errors
    ///
    /// As [`Motor::from_catalog`].
    pub fn from_catalog_in(catalog: &Catalog, name: &str) -> Result<Self, Error> {
        // Ambiguity is decided before curves: a shared name never flies the one maker's motor
        // that happens to have a curve.
        let matches = catalog.find(name).collect::<Vec<_>>();
        let entry = match matches[..] {
            [] => {
                return Err(match catalog.find_less_delay(name) {
                    Some((motors, delay)) => Error::DelayInName {
                        name: name.to_owned(),
                        delay: delay.to_owned(),
                        candidates: motors.iter().map(|entry| catalog.selector(entry)).collect(),
                    },
                    None => Error::NoSuchMotor(name.to_owned()),
                });
            }
            [entry] if entry.default_curve().is_none() => {
                return Err(Error::NoCurve(catalog.selector(entry)));
            }
            [entry] => entry,
            _ => {
                return Err(Error::AmbiguousMotor {
                    name: name.to_owned(),
                    candidates: matches
                        .iter()
                        .map(|entry| catalog.selector(entry))
                        .collect(),
                });
            }
        };
        let mut motor = Self::new(
            &entry.designation,
            entry.bundled_motor()?,
            entry.diameter_mm / 1000.0,
            entry.length_mm / 1000.0,
        )?;
        motor.warnings = entry
            .default_curve()
            .map(|curve| entry.flight_warnings(curve))
            .unwrap_or_default();
        Ok(motor)
    }

    /// The one motor in the text of a RASP `.eng` file, with the file's size, masses and thrust
    /// curve ([`SolidMotor::from_envelope`]). What the reader warned of, such as a curve that
    /// doesn't end at zero thrust or another entry that can't be read, is in [`Motor::warnings`].
    /// The file's list of delays is dropped (read the file with [`hpr_motor::eng::parse`] to see
    /// it): set the delay with [`Motor::with_delay_s`]. A `.eng` file doesn't say what kind of
    /// motor it holds, so a hybrid's file is read as a solid motor; HPR Sim models solid motors
    /// only.
    ///
    /// # Errors
    ///
    /// [`Error::Motor`] if the text isn't a motor file or its numbers don't make a motor, and
    /// [`Error::MotorCount`] if it holds more than one motor that can be read, or none.
    pub fn from_eng(text: &str) -> Result<Self, Error> {
        let parsed = eng::parse(text)?;
        let [entry] = &parsed.value.entries[..] else {
            return Err(Error::MotorCount(parsed.value.entries.len()));
        };
        let diameter_m = entry.diameter_mm / 1000.0;
        let length_m = entry.length_mm / 1000.0;
        let motor = SolidMotor::from_envelope(
            entry.thrust_curve()?,
            diameter_m,
            length_m,
            entry.propellant_mass_kg,
            entry.total_mass_kg,
        )?;
        let mut motor = Self::new(&entry.name, motor, diameter_m, length_m)?;
        motor.warnings = file_warnings(&parsed.warnings);
        Ok(motor)
    }

    /// The one motor in the text of a RockSim `.rse` file, with the file's size, masses (grams,
    /// converted) and thrust curve ([`SolidMotor::from_envelope`]). As with [`Motor::from_eng`],
    /// what the reader warned of is in [`Motor::warnings`]; its delays and the center-of-gravity
    /// column some files carry are dropped (read the file with [`hpr_motor::rse::parse`] to see
    /// them). A hybrid, which the file's `Type` names, is refused: HPR Sim models solid motors
    /// only.
    ///
    /// # Errors
    ///
    /// [`Error::Motor`] if the text isn't a motor file, its numbers don't make a motor, or it is a
    /// hybrid; [`Error::MotorCount`] if it holds more than one motor that can be read.
    pub fn from_rse(text: &str) -> Result<Self, Error> {
        let parsed = rse::parse(text)?;
        let [engine] = &parsed.value.engines[..] else {
            return Err(Error::MotorCount(parsed.value.engines.len()));
        };
        if engine
            .motor_type
            .as_deref()
            .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("hybrid"))
        {
            return Err(Error::Motor(MotorError::Inconsistent(format!(
                "{} is a hybrid; HPR Sim models solid motors only",
                engine.code
            ))));
        }
        let diameter_m = engine.diameter_mm / 1000.0;
        let length_m = engine.length_mm / 1000.0;
        let motor = SolidMotor::from_envelope(
            engine.thrust_curve()?,
            diameter_m,
            length_m,
            engine.propellant_mass_g / 1000.0,
            engine.initial_mass_g / 1000.0,
        )?;
        let mut motor = Self::new(&engine.code, motor, diameter_m, length_m)?;
        motor.warnings = file_warnings(&parsed.warnings);
        Ok(motor)
    }

    /// The same motor with an ejection charge `delay_s` seconds after its burn ends, where its thrust
    /// falls to 5% of its peak, as NFPA 1125 counts a delay.
    ///
    /// # Errors
    ///
    /// [`Error::Domain`] for a delay that is negative or not finite.
    pub fn with_delay_s(mut self, delay_s: f64) -> Result<Self, Error> {
        self.delay = Some(Delay::Seconds(non_negative("motor delay, s", delay_s)?));
        Ok(self)
    }

    /// The same motor with `delay` as its ejection delay: a time, or a plugged motor
    /// ([`Delay::Plugged`]), which has no ejection charge.
    ///
    /// # Errors
    ///
    /// [`Error::Domain`] for a time that is negative or not finite.
    pub fn with_delay(mut self, delay: Delay) -> Result<Self, Error> {
        if let Delay::Seconds(delay_s) = delay {
            non_negative("motor delay, s", delay_s)?;
        }
        self.delay = Some(delay);
        Ok(self)
    }

    /// The designation, such as `168H54-10A`.
    #[must_use]
    pub fn designation(&self) -> &str {
        &self.designation
    }

    /// The case's outer diameter, m.
    #[must_use]
    pub fn diameter_m(&self) -> f64 {
        self.diameter_m
    }

    /// The case's length, m.
    #[must_use]
    pub fn length_m(&self) -> f64 {
        self.length_m
    }

    /// The ejection delay, if one is set.
    #[must_use]
    pub fn delay(&self) -> Option<Delay> {
        self.delay
    }

    /// The motor model: thrust curve, propellant and case masses.
    #[must_use]
    pub fn solid_motor(&self) -> &SolidMotor {
        &self.motor
    }

    /// What building the motor warned of. A catalog motor ([`Motor::from_catalog`]) carries its
    /// default curve file's warnings ([`hpr_motor::catalog::CatalogMotor::flight_warnings`]): a
    /// file more than 1% from ThrustCurve.org's figures for it, each failing figure's gap named,
    /// a propellant mass more than 5% lighter than the record's, a loaded mass more than 5% from
    /// the record's or a burnout mass more than 5% from the record's burnout mass, and a
    /// propellant share outside the records' span. A motor from a file ([`Motor::from_eng`],
    /// [`Motor::from_rse`]) carries what the file's reader warned of, each naming its line. One
    /// built with [`Motor::new`] has none. Setting the delay keeps them.
    #[must_use]
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }
}
