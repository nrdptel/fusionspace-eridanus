//! Atmosphere and wind models: the US Standard Atmosphere 1976, ISA offsets, custom soundings, wind
//! profiles and turbulence.
//!
//! Three pages of the guide cover this crate: [Atmosphere][guide-atmosphere], [Wind][guide-wind]
//! and [Turbulence][guide-turbulence]. They give the models, their sources, how well they are
//! validated and what they leave out.
//!
//! [guide-atmosphere]: https://hpr.fusionspace.co/physics/atmosphere.html
//! [guide-wind]: https://hpr.fusionspace.co/physics/wind.html
//! [guide-turbulence]: https://hpr.fusionspace.co/physics/turbulence.html
//!
//! - [`ussa76`]: the 1976 standard from −5 to 86 km, with temperature offsets and launch-site
//!   anchoring.
//! - [`moist`]: saturation vapor pressure and humid-air density and speed of sound.
//! - [`profile`]: atmospheres from soundings and forecasts, and WMO geopotential heights.
//! - [`mod@column`]: whether levels read from a file could be one column of the Earth's air.
//! - [`wind`]: constant, power-law, logarithmic and layered mean winds.
//! - [`dryden`]: seeded Dryden turbulence.
//!
//! Every model is queried with **geometric height above mean sea level**; the flight engine
//! converts from its ellipsoidal heights first. Samples report whether a model extrapolated.

pub mod air;
pub mod barometer;
pub mod column;
pub mod dryden;
pub mod error;
pub mod moist;
pub mod profile;
pub mod ussa76;
pub mod wind;

pub use air::{AirSample, AirState, Atmosphere, AtmosphereModel};
pub use barometer::Barometer;
pub use dryden::{DrydenGenerator, DrydenParameters, GustField, GustSample, TurbulenceSeverity};
pub use error::AtmosError;
pub use profile::{SoundingLevel, SoundingProfile};
pub use ussa76::Ussa76;
pub use wind::{
    ConstantWind, DirectionTurn, LayeredWind, LogLawWind, PowerLawWind, Wind, WindInterpolation,
    WindLevel, WindModel, WindSample,
};
