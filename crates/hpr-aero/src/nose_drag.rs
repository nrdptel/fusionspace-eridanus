//! Pressure drag of noses, shoulders and steps at every Mach number: Niskanen's semi-empirical
//! method (2009 §3.4.3, eq. 3.86–3.87, and appendix B), with Stoney's measured curves for the
//! shapes that have no closed form, and exact cone theory and the USAF DATCOM's chart of ogives
//! for the pointed ones faster than sound.
//!
//! A nose, or a shoulder (a transition that widens toward the tail), drags on its increase in area
//! with a coefficient `(C_D•)_p(M)` in three parts:
//!
//! - **At rest**, `(C_D•)_p,0 = 0.8 sin² φ` (eq. 3.86), with `φ` the joint angle at the aft end
//!   ([`crate::drag::joint_pressure_drag_coefficient`]): the separation drag of a joint that isn't
//!   smooth.
//! - **From a lower bound `M_L`**, appendix B's transonic and supersonic value `C_T(M)`, which
//!   depends on the shape and the fineness ratio `f = l/(d_aft − d_fore)` (a nose's length over
//!   its base diameter; a shoulder's length over its rise in diameter, so a cone and a conical
//!   shoulder of the same surface angle drag alike):
//!
//!   | shape | `C_T(M)` | `M_L` |
//!   |---|---|---|
//!   | a step (no length), a body's bare front face | the blunt cylinder, `0.85 q_stag/q` (eq. B.2) | 0.8 |
//!   | cone | eq. B.5–B.6 at Mach 1, the exact cone's from the join, Mach 1.2 for fineness 1.75 and up, a cubic between ([`cone_pressure_drag_coefficient`]) | 1 |
//!   | tangent ogive | the cone's at Mach 1, USAF DATCOM's chart from the same join, a cubic between | 1 |
//!   | secant ogive | the mean of the two weighted by `κ`, times `0.72 (κ − ½)² + 0.82` (eq. B.8) | 1 |
//!   | power series, parabolic series, Haack series | Stoney's fineness-3 curves, scaled to `f` by eq. B.9 | where the curves start |
//!   | elliptical | Hoerner's measured forebody drag below Mach 0.8, Stoney's ellipsoid scaled by eq. B.9 from Mach 1.2, a straight line between ([`ellipsoid_subsonic_pressure_drag`]; [ADR-173][adr-173], a blunt ellipsoid's measured drag) | 0 (its own curve throughout) |
//!
//! - **Between Mach 0 and `M_L`**, eq. 3.87: `a M^b + (C_D•)_p,0`, with `a` and `b` fitting the
//!   value and slope of `C_T` at `M_L` ([`subsonic_pressure_drag_coefficient`]).
//!
//! Niskanen p. 48 treats shoulders "similar to nose cones" at all speeds and calls the result
//! "somewhat dubious at supersonic velocities"; a step is a shoulder of zero length, fineness 0.
//! See [Drag through Mach 1][guide] in the guide and the decision records [ADR-028][adr-028] and,
//! for the pointed noses faster than sound, [ADR-490][adr-490].
//!
//! A 5:1 von Kármán nose at Mach 1.5, the guide's worked example: Stoney's 3:1 curve gives 0.0893,
//! scaled by eq. B.9 to 0.0407 on the base area, where a 5:1 cone drags 0.0494.
//!
//! ```
//! use hpr_aero::nose_drag::{PressureDragCurve, cone_pressure_drag_coefficient};
//! use hpr_design::NoseShape;
//!
//! let von_karman = PressureDragCurve::new(NoseShape::VON_KARMAN, 5.0, 0.0)?;
//! assert!((von_karman.coefficient(1.5)? - 0.0407).abs() < 5e-5);
//! assert!((cone_pressure_drag_coefficient(5.0, 1.5)? - 0.0494).abs() < 6e-5);
//! # Ok::<(), hpr_aero::AeroError>(())
//! ```
//!
//! [guide]: https://hpr.fusionspace.co/physics/aero.html#drag-through-mach-1
//! [adr-173]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0173-a-blunt-ellipsoid-s-subsonic-pressure-drag-from-hoerner.md
//! [adr-028]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-028-drag-through-mach-1-niskanens-appendix-b-stoneys-curves-and-the-arcas-robins-axial-force-2026-09-18
//! [adr-490]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md

use hpr_design::NoseShape;
use serde::Serialize;

use crate::drag::{
    SUBSONIC_MACH_LIMIT, check_mach_any, joint_pressure_drag_coefficient, stagnation_ratio,
};
use crate::error::{AeroError, check_dimension};

/// Where a pointed nose's supersonic method takes over from the cubic join, for a nose of fineness
/// ratio 1.75 or more: Mach 1.2, the least Mach number of its sources. A blunter one's is later
/// ([`pointed_nose_join_mach`]).
pub const CONE_SUPERSONIC_MACH: f64 = 1.2;

/// Where a cone's or an ogive's supersonic method takes over from the cubic that starts at Mach 1:
/// Mach 1.2 from fineness 1.75 up, rising in a straight line to Mach 1.5 at fineness 1. That is a
/// margin: the exact cone's shock, 26.6° steep there, holds on to its tip from about Mach 1.38
/// ([`crate::shock_expansion::cone_flow`] has no attached solution below it).
#[must_use]
pub fn pointed_nose_join_mach(fineness_ratio: f64) -> f64 {
    (1.5 - 0.4 * (fineness_ratio - 1.0)).clamp(CONE_SUPERSONIC_MACH, 1.5)
}

/// The ratio of specific heats of air in eq. B.5, `γ = 1.4`.
const GAMMA: f64 = 1.4;

/// `ln 4`, for eq. B.9's `log₄(f + 1)`.
const LN_4: f64 = std::f64::consts::LN_2 * 2.0;

/// The slope of the blunt cylinder's coefficient `0.85 q_stag/q` in Mach (eq. B.1–B.2
/// differentiated).
fn stagnation_drag_slope(mach: f64) -> f64 {
    0.85 * if mach < 1.0 {
        0.5 * mach + 0.1 * mach * mach * mach
    } else {
        let i = 1.0 / mach;
        let i3 = i * i * i;
        1.52 * i3 - 0.664 * i3 * i * i - 0.21 * i3 * i3 * i
    }
}

/// A cubic Hermite segment from `(x0, y0)` with slope `m0` to `(x1, y1)` with slope `m1`: the
/// value and the slope at `x`.
fn hermite(x0: f64, y0: f64, m0: f64, x1: f64, y1: f64, m1: f64, x: f64) -> (f64, f64) {
    let h = x1 - x0;
    let t = (x - x0) / h;
    let (t2, t3) = (t * t, t * t * t);
    let value = (2.0 * t3 - 3.0 * t2 + 1.0) * y0
        + (t3 - 2.0 * t2 + t) * h * m0
        + (3.0 * t2 - 2.0 * t3) * y1
        + (t3 - t2) * h * m1;
    let slope = ((6.0 * t2 - 6.0 * t) * y0 + (6.0 * t - 6.0 * t2) * y1) / h
        + (3.0 * t2 - 4.0 * t + 1.0) * m0
        + (3.0 * t2 - 2.0 * t) * m1;
    (value, slope)
}

/// Linear interpolation in `points`, `(x, y)` with `x` rising, held past both ends.
fn linear(points: &[(f64, f64)], x: f64) -> f64 {
    let i = points.partition_point(|&(node, _)| node <= x);
    match (i.checked_sub(1).map(|i| points[i]), points.get(i)) {
        (Some((x0, y0)), Some(&(x1, y1))) => y0 + (y1 - y0) * (x - x0) / (x1 - x0),
        (Some((_, y)), None) | (None, Some(&(_, y))) => y,
        // An empty table: none of this module's are.
        (None, None) => 0.0,
    }
}

/// The two entries of `nodes` that `x` lies between and the weight of the upper, held past both
/// ends.
fn bracket(nodes: &[f64], x: f64) -> (usize, usize, f64) {
    let last = nodes.len() - 1;
    let upper = nodes.partition_point(|&node| node <= x).clamp(1, last);
    let (a, b) = (nodes[upper - 1], nodes[upper]);
    (upper - 1, upper, ((x - a) / (b - a)).clamp(0.0, 1.0))
}

/// A sharp cone's wave drag on its base area faster than sound: the surface pressure coefficient of
/// the exact (Taylor–Maccoll) flow around it, uniform over a cone, from
/// [`crate::shock_expansion::cone_flow`] tabulated in [`pointed::CONE`]. Past fineness 40 it grows as
/// slender-body theory's does, `C (f² + ¼) = … + ½ ln f`.
///
/// Measured 3:1 cones agree: Stoney's in flight (NASA TR R-100, Fig. 12(a)) from Mach 1.2 to 1.9,
/// and NACA Report 1386 found its cone "closely estimated" by this theory plus laminar friction
/// (p. 13).
fn cone_supersonic(fineness_ratio: f64, mach: f64) -> f64 {
    let f = fineness_ratio.max(1.0);
    let past_join = mach - pointed_nose_join_mach(f);
    let (i, j, w) = bracket(&pointed::CONE_FINENESS, f);
    // The table is near linear in ln f.
    let (lo, hi) = (pointed::CONE_FINENESS[i], pointed::CONE_FINENESS[j]);
    let w = if w >= 1.0 {
        1.0
    } else {
        (f / lo).ln() / (hi / lo).ln()
    };
    let (m, n, v) = bracket(&pointed::CONE_PAST_JOIN, past_join);
    let row = |k: usize| pointed::CONE[k][m] + v * (pointed::CONE[k][n] - pointed::CONE[k][m]);
    let slender = 0.5
        * (f / pointed::CONE_FINENESS[pointed::CONE_FINENESS.len() - 1])
            .max(1.0)
            .ln();
    (row(i) + w * (row(j) - row(i)) + slender) / (f * f + 0.25)
}

/// A sharp tangent ogive's wave drag on its base area faster than sound: USAF DATCOM's chart of
/// ogive noses (AFWAL-TR-83-3048, §4.2.3.1 method 2, Fig. 4.2.3.1-61), which plots
/// `C (f² + ¼) K_N` against `β/f`, `β = √(M² − 1)`, with `K_N` from Fig. 4.2.3.1-63. "The chart for
/// ogive noses is based on references 18, 35, and 38 through 40. Slender-body theory and Newtonian
/// theory have also been used" (p. 4.2.3.1-11). From fineness 4 every nose is on the chart's
/// envelope past Mach 1.2; below it, a nose reads between the two fineness curves around it, at
/// its Mach number.
fn tangent_ogive_supersonic(fineness_ratio: f64, mach: f64) -> f64 {
    let f = fineness_ratio.max(1.0);
    let beta = (mach * mach - 1.0).max(0.0).sqrt();
    let abscissa = |f: f64| if beta <= f { beta / f } else { 2.0 - f / beta };
    let below_envelope = |k: usize| {
        let x = abscissa(pointed::OGIVE_FINENESS[k]);
        match pointed::OGIVE_CURVES.get(k) {
            Some(curve) if x < curve[curve.len() - 1].0 => {
                linear(curve, x) / linear(pointed::OGIVE_ENVELOPE, x)
            }
            _ => 1.0,
        }
    };
    let (i, j, w) = bracket(&pointed::OGIVE_FINENESS, f);
    let (lo, hi) = (below_envelope(i), below_envelope(j));
    let tip_deg = 2.0 * (0.5 / f).atan().to_degrees();
    linear(pointed::OGIVE_ENVELOPE, abscissa(f)) * (lo + w * (hi - lo))
        / ((f * f + 0.25) * linear(pointed::OGIVE_TIP_FACTOR, tip_deg))
}

/// The Mach step a pointed nose's supersonic slope is taken over: its tables are read to about
/// ±0.5%, so a slope between two neighboring points would carry the reading's noise into the cubic.
const POINTED_SLOPE_STEP: f64 = 0.05;

/// A cone's or an ogive's transonic and supersonic pressure drag on its base area, from Mach 1, and
/// its slope in Mach, for a fineness ratio of at least 1 and `κ` the tangent ogive's arc radius over
/// this nose's (0 for a cone, 1 for a tangent ogive):
///
/// ```text
/// C(1)  = B(κ) sin ε                                (eq. B.6)
/// C′(1) = B(κ) 4/(γ + 1) (1 − sin ε/2)              (eq. B.5)
/// C(M)  = B(κ) [(1 − κ) C_cone(M) + κ C_ogive(M)]   from the join
/// ```
///
/// with `ε` the half-angle of the cone of the same length and base (eq. B.3), `B(κ)` eq. B.8's
/// factor, and `C_cone` and `C_ogive` the exact cone's and DATCOM's tangent ogive's drag
/// ([ADR-490][adr-490]). Where the cone and the ogive drag alike this is eq. B.8 itself. Between
/// Mach 1 and the join ([`pointed_nose_join_mach`]), the cubic that meets both ends' values and
/// slopes ("polynomial interpolation", Niskanen 2009 p. 107).
///
/// [adr-490]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md
fn pointed_transonic(fineness_ratio: f64, kappa: f64, mach: f64) -> (f64, f64) {
    let factor = ogive_factor(kappa);
    let supersonic = |m: f64| {
        let cone = if kappa < 1.0 {
            cone_supersonic(fineness_ratio, m)
        } else {
            0.0
        };
        let ogive = if kappa > 0.0 {
            tangent_ogive_supersonic(fineness_ratio, m)
        } else {
            0.0
        };
        factor * ((1.0 - kappa) * cone + kappa * ogive)
    };
    let with_slope = |m: f64| {
        let c = supersonic(m);
        (
            c,
            (supersonic(m + POINTED_SLOPE_STEP) - c) / POINTED_SLOPE_STEP,
        )
    };
    let join = pointed_nose_join_mach(fineness_ratio);
    if mach >= join {
        return with_slope(mach);
    }
    let tan = 0.5 / fineness_ratio;
    let s = tan / (1.0 + tan * tan).sqrt();
    let slope_at_1 = 4.0 / (GAMMA + 1.0) * (1.0 - 0.5 * s);
    let (c, slope) = with_slope(join);
    hermite(1.0, factor * s, factor * slope_at_1, join, c, slope, mach)
}

/// Eq. 3.87's fit below `M_L`: how the pressure drag rises from its value at rest to the
/// transonic method's value at `M_L`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fit {
    /// `a Mᵇ` added to the value at rest (eq. 3.87), held as `Δ (M/M_L)ᵇ`, which is the same with
    /// `a = Δ/M_Lᵇ` and stays within `[0, Δ]` where `M_Lᵇ` would underflow.
    Power {
        /// `Δ = C_T(M_L) − (C_D•)_p,0`, the rise.
        delta: f64,
        /// `b`.
        b: f64,
    },
    /// `Δ (M/M_L)²` added to the value at rest, where eq. 3.87 has no solution (HPR Sim's choice).
    Quadratic {
        /// `Δ = C_T(M_L) − (C_D•)_p,0`.
        delta: f64,
    },
}

impl Fit {
    /// Eq. 3.87's `a` and `b` from the rise `delta = C_T(M_L) − (C_D•)_p,0` and the slope
    /// `slope = C_T′(M_L)`: `b = C_T′(M_L) M_L/Δ`, `a = Δ/M_L^b`, so that `a M^b` meets both at
    /// `M_L`. The power meets Niskanen's conditions (non-decreasing, zero slope at rest) only for a
    /// rise with `b > 1`; otherwise the quadratic.
    fn new(delta: f64, slope: f64, mach_low: f64) -> Self {
        let b = slope * mach_low / delta;
        if delta > 0.0 && b > 1.0 {
            Self::Power { delta, b }
        } else {
            Self::Quadratic { delta }
        }
    }

    /// The fit's value and slope at `mach`, below `mach_low`, above the value at rest.
    fn eval(self, mach: f64, mach_low: f64) -> (f64, f64) {
        match self {
            Self::Power { delta, b } => {
                if mach == 0.0 {
                    // The slope at rest is never asked for (only at and above `M_L`).
                    (0.0, 0.0)
                } else {
                    let power = delta * (mach / mach_low).powf(b);
                    (power, b * power / mach)
                }
            }
            Self::Quadratic { delta } => {
                let t = mach / mach_low;
                (delta * t * t, 2.0 * delta * t / mach_low)
            }
        }
    }
}

/// Niskanen's eq. 3.87 between Mach 0 and the transonic method's lower bound `M_L`:
/// `(C_D•)_p = a M^b + (C_D•)_p,0`, with `a` and `b` "computed to fit the drag coefficient and
/// its derivative at the lower bound of the transonic method" (Niskanen 2009 p. 48):
/// `b = C_T′(M_L) M_L/Δ` and `a = Δ/M_L^b`, where `Δ = C_T(M_L) − (C_D•)_p,0`.
///
/// Niskanen assumes the curve "non-decreasing in the subsonic region" with zero slope at rest,
/// which needs `Δ > 0` and a positive slope (and `b > 1` for the zero slope). Where `Δ ≤ 0` or the
/// slope isn't positive, no `a M^b` meets both conditions, and HPR Sim uses `(C_D•)_p,0 + Δ (M/M_L)²`
/// instead: continuous in value, flat at rest, with a kink at `M_L` ([ADR-028][adr-028]). It
/// arises only for small coefficients: a joint that isn't smooth on a shape whose measured curve
/// is still near 0 at `M_L`.
///
/// [adr-028]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-028-drag-through-mach-1-niskanens-appendix-b-stoneys-curves-and-the-arcas-robins-axial-force-2026-09-18
///
/// `c_rest` is `(C_D•)_p,0`, `c_low` and `slope_low` the value and slope at `mach_low`.
///
/// # Errors
///
/// [`AeroError::Domain`] for a Mach number outside `[0, mach_low]`, a non-positive `mach_low` or
/// non-finite coefficients.
pub fn subsonic_pressure_drag_coefficient(
    c_rest: f64,
    c_low: f64,
    slope_low: f64,
    mach_low: f64,
    mach: f64,
) -> Result<f64, AeroError> {
    check_dimension("transonic lower bound", mach_low, false)?;
    for (what, value) in [
        ("pressure drag at rest", c_rest),
        ("pressure drag at the lower bound", c_low),
        ("pressure drag slope at the lower bound", slope_low),
    ] {
        if !value.is_finite() {
            return Err(AeroError::Domain { what, value });
        }
    }
    if !(0.0..=mach_low).contains(&mach) {
        return Err(AeroError::Domain {
            what: "Mach number below the transonic lower bound",
            value: mach,
        });
    }
    Ok(c_rest
        + Fit::new(c_low - c_rest, slope_low, mach_low)
            .eval(mach, mach_low)
            .0)
}

/// Whether a nose or shoulder of `shape` takes any of Niskanen's closed-form cone near Mach 1 (eq.
/// 3.87 up to Mach 1, eq. B.5–B.6 there, times eq. B.8 for an ogive) in its transonic pressure drag
/// ([`PressureDragCurve::new`]): a cone and an ogive wholly; a power series of exponent above ¾ and
/// a parabolic series of parameter below ½ in part, as they blend toward the 3:1 cone. That closed
/// form reads high against reference data from Mach 0.7 until the exact cone takes over at Mach 1.2
/// ([issue #67](https://github.com/nrdptel/fusionspace-eridanus/issues/67)), so a shape that takes it
/// carries that issue's warning.
#[must_use]
pub fn takes_cone_formula(shape: NoseShape) -> bool {
    match shape {
        NoseShape::Conical {} | NoseShape::Ogive { .. } => true,
        // A NaN parameter counts, so a broken number can't hide the warning.
        NoseShape::PowerSeries { exponent } => exponent.is_nan() || exponent > 0.75,
        NoseShape::ParabolicSeries { parameter } => parameter.is_nan() || parameter < 0.5,
        _ => false,
    }
}

/// The pressure drag of a cone nose of fineness ratio `f` (length over base diameter) at any
/// Mach number, on its base area (Niskanen 2009 eq. 3.86–3.87, B.3 and B.5–B.6, and the exact cone
/// faster than sound):
///
/// - below Mach 1, eq. 3.87 from `0.8 sin² ε` at rest to the transonic method at Mach 1;
/// - `sin ε` at Mach 1 (eq. B.6), with slope `4/(γ + 1) (1 − sin ε/2)` (eq. B.5);
/// - from the join ([`pointed_nose_join_mach`]: Mach 1.2 for fineness 1.75 and up), the surface
///   pressure coefficient of the exact (Taylor–Maccoll) flow around the cone, from a table of
///   [`crate::shock_expansion::cone_flow`]'s solutions: within 0.3% of them at fineness 3, 0.5% from
///   fineness 1.75 up and 1.3% below it;
/// - between, the cubic that meets both ends' values and slopes,
///
/// with the half-angle `ε` from `tan ε = 1/(2f)` (eq. B.3). The joint angle of a cone meeting its
/// tube is `ε`, so its value at rest is eq. 3.86's `0.8 sin² ε`. A 3:1 cone: 0.0216 at rest,
/// 0.1644 at Mach 1, 0.1387 at Mach 1.2, 0.0955 at Mach 2.
///
/// Below fineness 1 the closed form passes a flat face's drag as the cone flattens, so there HPR Sim
/// scales between a flat face at fineness 0 and this curve at fineness 1, as eq. B.9 does, from
/// Mach 0.8 ([`PressureDragCurve::new`]): a cone of fineness 0.5 gets 0.647 at Mach 1, not
/// `sin ε` = 0.707.
///
/// # Errors
///
/// [`AeroError::Domain`] for a non-positive or non-finite fineness ratio, or a negative or
/// non-finite Mach number.
pub fn cone_pressure_drag_coefficient(fineness_ratio: f64, mach: f64) -> Result<f64, AeroError> {
    check_dimension("cone fineness ratio", fineness_ratio, false)?;
    PressureDragCurve::new(
        NoseShape::Conical {},
        fineness_ratio,
        (0.5 / fineness_ratio).atan(),
    )?
    .coefficient(mach)
}

/// Eq. B.8's ratio of an ogive's pressure drag to that of the cone with the same length and base
/// diameter, at transonic and supersonic speeds: `0.72 (κ − ½)² + 0.82` (Niskanen 2009 p. 110),
/// with `κ = ρ_t/ρ` the tangent ogive's arc radius over the ogive's (0 for a cone, 1 for a tangent
/// ogive). It is 1 at both ends and 0.82 at `κ = ½`, after NAVWEPS Report 1488 p. 239: the best
/// ogive drags "consistently 18% less" than the cone at Mach 1.6 to 2.5 and fineness 2 to 3.5.
///
/// # Errors
///
/// [`AeroError::Domain`] for `κ` outside `[0, 1]`: a bulged secant ogive (`κ > 1`, arc radius
/// below the tangent ogive's) is outside the fit.
pub fn ogive_pressure_drag_factor(kappa: f64) -> Result<f64, AeroError> {
    if !(0.0..=1.0).contains(&kappa) {
        return Err(AeroError::Domain {
            what: "ogive κ (tangent-ogive radius over arc radius)",
            value: kappa,
        });
    }
    Ok(ogive_factor(kappa))
}

/// [`ogive_pressure_drag_factor`] for a checked `κ`.
fn ogive_factor(kappa: f64) -> f64 {
    let d = kappa - 0.5;
    0.72 * d * d + 0.82
}

/// Eq. B.9's fineness-ratio scaling, for shapes measured at fineness 3 (Niskanen 2009 p. 110):
///
/// ```text
/// (C_D•)_p = C₀ (C₃/C₀)^log₄(f + 1)
/// ```
///
/// the curve `a/(f + 1)^b` (eq. B.7) through the blunt cylinder `C₀` at fineness 0 (eq. B.2) and
/// the measured `C₃` at fineness 3. Stoney's report "suggests that the effects of fineness ratio
/// and Mach number may be separated" (p. 108).
///
/// # Errors
///
/// [`AeroError::Domain`] for a negative or non-finite `C₃` or fineness ratio, or a non-positive
/// `C₀`.
pub fn fineness_scaled_pressure_drag(
    c3: f64,
    c0: f64,
    fineness_ratio: f64,
) -> Result<f64, AeroError> {
    check_dimension("fineness-3 pressure drag", c3, true)?;
    check_dimension("blunt-cylinder pressure drag", c0, false)?;
    check_dimension("fineness ratio", fineness_ratio, true)?;
    Ok(c0 * (c3 / c0).powf((fineness_ratio + 1.0).ln() / LN_4))
}

/// The forebody pressure drag of a hemispherical head on a cylinder at low speed, on the
/// cylinder's area: 0.01 (Hoerner, *Fluid-Dynamic Drag*, 1965, p. 3-12, Fig. 20, "evaluated from
/// pressure distribution", from Rouse and McNown's water-tunnel heads; friction not included).
pub const HEMISPHERE_FOREBODY_PRESSURE_DRAG: f64 = 0.01;

/// The forebody pressure drag of the round head about one diameter long in the same figure:
/// −0.05, suction on the shoulder outweighing the stagnation pressure at the tip (Hoerner 1965
/// p. 3-12, Fig. 20). The figure prints no length; the head is drawn about one diameter long.
pub const ROUND_HEAD_FOREBODY_PRESSURE_DRAG: f64 = -0.05;

/// A hemisphere's fineness ratio `l/d`.
const HEMISPHERE_FINENESS: f64 = 0.5;

/// The round head's fineness ratio, as Hoerner's Fig. 20 draws it.
const ROUND_HEAD_FINENESS: f64 = 1.0;

/// An elliptical nose's (or shoulder's) pressure drag below Mach 0.8, on its increase in area,
/// interpolated in fineness between the forebody pressure drags Hoerner measured at low speed
/// (1965 p. 3-12, Fig. 20) ([ADR-173][adr-173], a blunt ellipsoid's measured drag):
///
/// - from the hemisphere (`f = ½`) on, the straight line through the hemisphere's 0.01 and the
///   round head's −0.05 at `f = 1`, held at 0 once it gets there (at `f = 7/12`): a head at least
///   that long is charged no pressure drag, as eq. 3.86 charges a tangent joint none;
/// - blunter, HPR Sim's interpolation (Fig. 20 measures no ellipsoid between): eq. B.9's form between
///   the flat face at `f = 0` (the blunt cylinder's `0.85 q_stag/q`, eq. B.2, at the same Mach
///   number) and the hemisphere's 0.01, `C₀ (0.01/C₀)^(ln(f + 1)/ln 1.5)`: a step at `f = 0`, the
///   hemisphere at `f = ½`.
///
/// From the hemisphere up the value holds unchanged to Mach 0.8, and blunter heads follow the flat
/// face's rise with Mach number; that is HPR Sim's assumption: the measurement is at low speed, and
/// the drag rise starts near the critical Mach number (the surface's first sonic point, about
/// 0.65 to 0.7 for a hemisphere by the Prandtl–Glauert rule). A 0.577-caliber ellipsoid gets
/// 0.0008, a ¼-caliber one 0.074 at Mach 0.
///
/// [adr-173]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0173-a-blunt-ellipsoid-s-subsonic-pressure-drag-from-hoerner.md
///
/// # Errors
///
/// [`AeroError::Domain`] for a non-positive or non-finite fineness ratio (a zero-length nose is a
/// flat face, [`PressureDragCurve::step`]), or a Mach number outside `[0, 0.8)`.
pub fn ellipsoid_subsonic_pressure_drag(fineness_ratio: f64, mach: f64) -> Result<f64, AeroError> {
    check_dimension("ellipsoid fineness ratio", fineness_ratio, false)?;
    if !(0.0..SUBSONIC_MACH_LIMIT).contains(&mach) {
        return Err(AeroError::Domain {
            what: "Mach number below 0.8 for an ellipsoid's measured pressure drag",
            value: mach,
        });
    }
    Ok(ellipsoid_low_speed(fineness_ratio, mach).0)
}

/// [`ellipsoid_subsonic_pressure_drag`]'s value and slope in Mach, for a positive fineness ratio
/// and a Mach number from 0 to 0.8 (the join above Mach 0.8 starts from its value at 0.8).
fn ellipsoid_low_speed(fineness_ratio: f64, mach: f64) -> (f64, f64) {
    if fineness_ratio >= HEMISPHERE_FINENESS {
        let along =
            (fineness_ratio - HEMISPHERE_FINENESS) / (ROUND_HEAD_FINENESS - HEMISPHERE_FINENESS);
        let line = HEMISPHERE_FOREBODY_PRESSURE_DRAG
            + along * (ROUND_HEAD_FOREBODY_PRESSURE_DRAG - HEMISPHERE_FOREBODY_PRESSURE_DRAG);
        return (line.max(0.0), 0.0);
    }
    let (c0, c0_slope) = Reference::Blunt.value_and_slope(mach);
    let exponent = (fineness_ratio + 1.0).ln() / (1.0 + HEMISPHERE_FINENESS).ln();
    let c = c0 * (HEMISPHERE_FOREBODY_PRESSURE_DRAG / c0).powf(exponent);
    (c, c * (1.0 - exponent) * c0_slope / c0)
}

/// A nose shape Stoney measured at fineness 3 (NASA TR R-100, 1961, Figure 12, printed p. 16),
/// whose pressure-drag curve HPR Sim carries as digitized points.
///
/// Niskanen 2009 p. 108 names these nine; HPR Sim's shapes between them are interpolated in their
/// parameter ([`PressureDragCurve::new`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub enum StoneyNose {
    /// Power series `x^¼`.
    PowerQuarter,
    /// Power series `x^½`.
    PowerHalf,
    /// Power series `x^¾`.
    PowerThreeQuarters,
    /// Half (`K′ = ½`) parabola.
    ParabolaHalf,
    /// Three-quarter (`K′ = ¾`) parabola.
    ParabolaThreeQuarters,
    /// Full (`K′ = 1`) parabola.
    Parabola,
    /// Ellipsoid (HPR Sim's elliptical nose).
    Ellipsoid,
    /// L-V Haack (`C = ⅓`).
    LvHaack,
    /// Von Kármán (LD-Haack, `C = 0`).
    VonKarman,
}

impl StoneyNose {
    /// Every curve.
    pub const ALL: &'static [Self] = &[
        Self::PowerQuarter,
        Self::PowerHalf,
        Self::PowerThreeQuarters,
        Self::ParabolaHalf,
        Self::ParabolaThreeQuarters,
        Self::Parabola,
        Self::Ellipsoid,
        Self::LvHaack,
        Self::VonKarman,
    ];

    /// The digitized points `(M, C_D,N)`, in increasing Mach number: the nose's pressure drag on
    /// its base area at fineness 3.
    pub fn points(self) -> &'static [(f64, f64)] {
        match self {
            Self::PowerQuarter => stoney::POWER_QUARTER,
            Self::PowerHalf => stoney::POWER_HALF,
            Self::PowerThreeQuarters => stoney::POWER_THREE_QUARTERS,
            Self::ParabolaHalf => stoney::PARABOLA_HALF,
            Self::ParabolaThreeQuarters => stoney::PARABOLA_THREE_QUARTERS,
            Self::Parabola => stoney::PARABOLA,
            Self::Ellipsoid => stoney::ELLIPSOID,
            Self::LvHaack => stoney::LV_HAACK,
            Self::VonKarman => stoney::VON_KARMAN,
        }
    }

    /// Where the points were read: Figure 12's panel and the curve.
    pub fn source(self) -> &'static str {
        match self {
            Self::PowerQuarter => stoney::POWER_QUARTER_SOURCE,
            Self::PowerHalf => stoney::POWER_HALF_SOURCE,
            Self::PowerThreeQuarters => stoney::POWER_THREE_QUARTERS_SOURCE,
            Self::ParabolaHalf => stoney::PARABOLA_HALF_SOURCE,
            Self::ParabolaThreeQuarters => stoney::PARABOLA_THREE_QUARTERS_SOURCE,
            Self::Parabola => stoney::PARABOLA_SOURCE,
            Self::Ellipsoid => stoney::ELLIPSOID_SOURCE,
            Self::LvHaack => stoney::LV_HAACK_SOURCE,
            Self::VonKarman => stoney::VON_KARMAN_SOURCE,
        }
    }

    /// The first Mach number of the curve.
    pub fn first_mach(self) -> f64 {
        self.points()[0].0
    }

    /// The pressure drag at fineness 3 and `mach`, on the base area, and its slope in Mach:
    /// linear between the points, the right-hand slope at a point, and the last value held past
    /// the last point (slope 0). A curve that starts after Mach 0.8 (the x^¼ and the ellipsoid,
    /// from 1.2) is joined by a straight line to 0 at Mach 0.8, where every smooth 3:1 nose of
    /// panel (a) reads 0 (ADR-028); nothing is asked below Mach 0.8. An elliptical nose doesn't use
    /// this line: it joins its scaled curve at Mach 1.2 from its measured value at Mach 0.8
    /// (ADR-173).
    fn value_and_slope(self, mach: f64) -> (f64, f64) {
        let points = self.points();
        let (first, last) = (points[0], points[points.len() - 1]);
        if mach < first.0 {
            if first.0 > SUBSONIC_MACH_LIMIT && mach >= SUBSONIC_MACH_LIMIT {
                let slope = first.1 / (first.0 - SUBSONIC_MACH_LIMIT);
                return (slope * (mach - SUBSONIC_MACH_LIMIT), slope);
            }
            return (
                if first.0 > SUBSONIC_MACH_LIMIT {
                    0.0
                } else {
                    first.1
                },
                0.0,
            );
        }
        if mach >= last.0 {
            return (last.1, 0.0);
        }
        // The segment [i, i + 1] that holds `mach`, with `mach` at or past point `i`: the first
        // point is at or below `mach` (checked above, and every caller checks the Mach number is
        // finite), so the partition point is at least 1.
        let i = points.partition_point(|p| p.0 <= mach) - 1;
        let ((m0, c0), (m1, c1)) = (points[i], points[i + 1]);
        let slope = (c1 - c0) / (m1 - m0);
        (c0 + slope * (mach - m0), slope)
    }
}

/// A reference curve that eq. B.9's scaling and the interpolation between shapes run between.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Reference {
    /// The blunt cylinder (fineness 0, and a power series of exponent 0): eq. B.2.
    Blunt,
    /// A cone or an ogive of `fineness_ratio`, its whole curve: eq. 3.87 from `rest` below Mach 1,
    /// [`pointed_transonic`] above.
    Cone {
        /// The fineness ratio.
        fineness_ratio: f64,
        /// The tangent ogive's arc radius over this nose's: 0 for a cone, 1 for a tangent ogive.
        kappa: f64,
        /// The value at rest.
        rest: f64,
    },
    /// Stoney's measured curve at fineness 3.
    Stoney(StoneyNose),
}

impl Reference {
    /// The 3:1 cone, an end of the power and parabolic series' interpolations, at rest
    /// `0.8 sin² ε` with `sin ε = 1/√37` (`tan ε = 1/6`).
    const CONE_3: Self = Self::Cone {
        fineness_ratio: 3.0,
        kappa: 0.0,
        rest: 0.8 / 37.0,
    };

    fn value_and_slope(self, mach: f64) -> (f64, f64) {
        match self {
            Self::Blunt => (0.85 * stagnation_ratio(mach), stagnation_drag_slope(mach)),
            Self::Cone {
                fineness_ratio,
                kappa,
                rest,
            } => PressureDragCurve::from_transonic(
                rest,
                Transonic::Pointed {
                    fineness_ratio,
                    kappa,
                },
                1.0,
            )
            .value_and_slope(mach),
            Self::Stoney(nose) => nose.value_and_slope(mach),
        }
    }
}

/// A transonic and supersonic method, from its lower bound `M_L` up.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Transonic {
    /// The blunt cylinder, `0.85 q_stag/q` (eq. B.2).
    Blunt,
    /// A cone or an ogive ([`pointed_transonic`]).
    Pointed {
        /// The fineness ratio, at least 1.
        fineness_ratio: f64,
        /// The tangent ogive's arc radius over this nose's: 0 for a cone, 1 for a tangent ogive.
        kappa: f64,
    },
    /// Reference curves, interpolated in the shape's parameter and scaled from their fineness
    /// `f_ref` to the shape's `f` by eq. B.9.
    Scaled {
        /// The curve at the lower parameter.
        lower: Reference,
        /// The curve at the upper parameter.
        upper: Reference,
        /// The weight of `upper`, in `[0, 1]`.
        weight: f64,
        /// `ln(f + 1)/ln(f_ref + 1)`: `log₄(f + 1)` for Stoney's fineness 3.
        exponent: f64,
    },
    /// An ellipsoid at every Mach number: Hoerner's measured value below Mach 0.8
    /// ([`ellipsoid_subsonic_pressure_drag`]), Stoney's curve scaled by eq. B.9 from its first
    /// point, Mach 1.2, and a straight line between (ADR-173).
    Ellipsoid {
        /// The fineness ratio.
        fineness_ratio: f64,
        /// Eq. 3.86's value at rest from the joint angle, the least below Mach 0.8.
        rest: f64,
    },
}

impl Transonic {
    fn value_and_slope(self, mach: f64) -> (f64, f64) {
        match self {
            Self::Blunt => Reference::Blunt.value_and_slope(mach),
            Self::Pointed {
                fineness_ratio,
                kappa,
            } => pointed_transonic(fineness_ratio, kappa, mach),
            Self::Scaled {
                lower,
                upper,
                weight,
                exponent,
            } => {
                let (lo, lo_slope) = lower.value_and_slope(mach);
                let (hi, hi_slope) = upper.value_and_slope(mach);
                let c3 = lo + weight * (hi - lo);
                let c3_slope = lo_slope + weight * (hi_slope - lo_slope);
                let (c0, c0_slope) = Reference::Blunt.value_and_slope(mach);
                if c3 <= 0.0 {
                    return (0.0, 0.0);
                }
                let c = c0 * (c3 / c0).powf(exponent);
                (
                    c,
                    c * ((1.0 - exponent) * c0_slope / c0 + exponent * c3_slope / c3),
                )
            }
            Self::Ellipsoid {
                fineness_ratio,
                rest,
            } => {
                let low_speed = |mach: f64| {
                    let (c, slope) = ellipsoid_low_speed(fineness_ratio, mach);
                    if rest > c { (rest, 0.0) } else { (c, slope) }
                };
                if mach < SUBSONIC_MACH_LIMIT {
                    return low_speed(mach);
                }
                let stoney = Reference::Stoney(StoneyNose::Ellipsoid);
                let measured = Self::Scaled {
                    lower: stoney,
                    upper: stoney,
                    weight: 0.0,
                    exponent: (fineness_ratio + 1.0).ln() / LN_4,
                };
                let first = StoneyNose::Ellipsoid.first_mach();
                if mach >= first {
                    return measured.value_and_slope(mach);
                }
                // Neither source measures between Mach 0.8 and Stoney's first point: a straight
                // line, after eq. B.9's scaling rather than before, so the drag doesn't rise from
                // Mach 0.8 with an infinite slope (ADR-173).
                let low = low_speed(SUBSONIC_MACH_LIMIT).0;
                let slope =
                    (measured.value_and_slope(first).0 - low) / (first - SUBSONIC_MACH_LIMIT);
                (low + slope * (mach - SUBSONIC_MACH_LIMIT), slope)
            }
        }
    }
}

/// A nose's, shoulder's or step's pressure-drag coefficient against Mach number, on its increase
/// in area: the value at rest, eq. 3.87's fit, and appendix B's transonic method from `M_L`
/// (the module docs). It serializes what it was built from, not its internals.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PressureDragCurve {
    /// The nose or shoulder shape; `None` for a step or a bare front face.
    shape: Option<NoseShape>,
    /// The fineness ratio `l/(d_aft − d_fore)`; 0 for a step.
    fineness_ratio: f64,
    /// The value at rest: `(C_D•)_p,0`, eq. 3.86's, or an ellipsoid's measured value where that
    /// is more.
    rest: f64,
    /// `M_L`, where the transonic method starts.
    mach_low: f64,
    /// Eq. 3.87's fit below `M_L`.
    #[serde(skip)]
    fit: Fit,
    /// The transonic method.
    #[serde(skip)]
    transonic: Transonic,
}

impl PressureDragCurve {
    /// The curve from its value at rest, its transonic method and `M_L`. With `M_L` 0 the method
    /// covers every Mach number, and the value at rest is its own.
    fn from_transonic(rest: f64, transonic: Transonic, mach_low: f64) -> Self {
        let (c_low, slope_low) = transonic.value_and_slope(mach_low);
        let rest = if mach_low == 0.0 { c_low } else { rest };
        Self {
            shape: None,
            fineness_ratio: 0.0,
            rest,
            mach_low,
            fit: Fit::new(c_low - rest, slope_low, mach_low),
            transonic,
        }
    }

    /// A step up in radius, or a body's bare front face: a flat face, the blunt cylinder's
    /// `0.85 q_stag/q` at every Mach number (eq. B.1–B.2), 0.85 at rest. Eq. 3.86 "does not take
    /// into account the effect of extremely blunt nose cones (length less than half of the
    /// diameter)" (Niskanen 2009 p. 47), and a step has no length.
    pub fn step() -> Self {
        Self::from_transonic(0.0, Transonic::Blunt, 0.0)
    }

    /// The curve of a nose or shoulder of `shape`, fineness ratio `f = l/(d_aft − d_fore)` and
    /// joint angle `joint_angle_rad` at its aft end (eq. 3.86's `φ`).
    ///
    /// - A cone takes eq. B.5–B.6 at Mach 1 and the exact cone's drag from the join
    ///   ([`pointed_nose_join_mach`]), and its value at rest from `φ` (for a cone nose, `φ = ε`).
    /// - A tangent ogive takes the cone's value at Mach 1 and USAF DATCOM's chart from the join; a
    ///   secant one the mean of the two weighted by `κ`, the reciprocal of its radius ratio, times
    ///   eq. B.8's factor.
    /// - An ellipsoid takes Hoerner's measured forebody pressure drag below Mach 0.8
    ///   ([`ellipsoid_subsonic_pressure_drag`]), or eq. 3.86's value at rest where that is more,
    ///   Stoney's ellipsoid scaled by eq. B.9 from its first point, Mach 1.2, and a straight line
    ///   between ([ADR-173][adr-173], a blunt ellipsoid's measured drag).
    /// - The other shapes interpolate Stoney's fineness-3 curves linearly in their parameter, then
    ///   scale by eq. B.9 (Niskanen p. 108: "If data for a particular parameter value is missing,
    ///   interpolate"). A power series `xⁿ` runs through the blunt cylinder (`n = 0`), `x^¼`, `x^½`,
    ///   `x^¾` and the 3:1 cone (`n = 1`); a parabolic series through the cone (`K′ = 0`) and the
    ///   `½`, `¾` and full parabolas; a Haack series between von Kármán (`C = 0`) and L-V Haack
    ///   (`C = ⅓`). `M_L` is the first Mach number both ends' curves have.
    ///
    /// Cones and ogives below fineness 1 scale by eq. B.9's form between a flat face at fineness 0
    /// and their closed form at fineness 1, from Mach 0.8, because the closed form passes a flat
    /// face's drag as the cone flattens. A zero fineness ratio is a step:
    /// [`PressureDragCurve::step`] whatever the shape.
    ///
    /// # Errors
    ///
    /// [`AeroError::Domain`] for a negative or non-finite fineness ratio, a joint angle outside
    /// `[0, π/2]`, or a power-series exponent, parabolic parameter or Haack parameter outside
    /// `[0, 1]`, `[0, 1]` or `[0, ⅓]`; [`AeroError::Unsupported`] for an ogive whose radius ratio
    /// isn't a finite number of at least 1 (a bulged secant ogive has one below 1) or a Haack series
    /// above `C = ⅓`, where no data reaches, and for a shape this model doesn't know.
    ///
    /// [adr-173]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0173-a-blunt-ellipsoid-s-subsonic-pressure-drag-from-hoerner.md
    pub fn new(
        shape: NoseShape,
        fineness_ratio: f64,
        joint_angle_rad: f64,
    ) -> Result<Self, AeroError> {
        let mut curve = Self::build(shape, fineness_ratio, joint_angle_rad)?;
        if fineness_ratio > 0.0 {
            curve.shape = Some(shape);
            curve.fineness_ratio = fineness_ratio;
        }
        Ok(curve)
    }

    /// [`PressureDragCurve::new`]'s curve, before it records its inputs.
    fn build(
        shape: NoseShape,
        fineness_ratio: f64,
        joint_angle_rad: f64,
    ) -> Result<Self, AeroError> {
        check_dimension("fineness ratio", fineness_ratio, true)?;
        let rest = joint_pressure_drag_coefficient(joint_angle_rad)?;
        if fineness_ratio == 0.0 {
            return Ok(Self::step());
        }
        let interpolated = |lower: Reference, upper: Reference, weight: f64| {
            let transonic = Transonic::Scaled {
                lower,
                upper,
                weight,
                exponent: (fineness_ratio + 1.0).ln() / LN_4,
            };
            Ok(Self::from_transonic(rest, transonic, SUBSONIC_MACH_LIMIT))
        };
        // Cones and ogives: the closed form from fineness 1; below it, at every Mach number,
        // eq. B.9's form between the flat face and the whole curve at fineness 1, since eq. B.6
        // passes the flat face as the cone flattens (ADR-028).
        let pointed = |kappa: f64| {
            if fineness_ratio >= 1.0 {
                Ok(Self::from_transonic(
                    rest,
                    Transonic::Pointed {
                        fineness_ratio,
                        kappa,
                    },
                    1.0,
                ))
            } else {
                let transonic = Transonic::Scaled {
                    lower: Reference::Blunt,
                    upper: Reference::Cone {
                        fineness_ratio: 1.0,
                        kappa,
                        rest,
                    },
                    weight: 1.0,
                    exponent: (fineness_ratio + 1.0).ln() / std::f64::consts::LN_2,
                };
                Ok(Self::from_transonic(rest, transonic, 0.0))
            }
        };
        use Reference::{Blunt, Stoney};
        let cone_3 = Reference::CONE_3;
        match shape {
            NoseShape::Conical {} => pointed(0.0),
            NoseShape::Ogive { radius_ratio } => {
                if !(radius_ratio.is_finite() && radius_ratio >= 1.0) {
                    return Err(AeroError::Unsupported(format!(
                        "an ogive of radius ratio {radius_ratio}, not at least 1 (below 1 is a \
                         bulged secant ogive). Niskanen's eq. B.8 runs only from the cone to the \
                         tangent ogive"
                    )));
                }
                pointed(1.0 / radius_ratio)
            }
            NoseShape::Elliptical {} => Ok(Self::from_transonic(
                rest,
                Transonic::Ellipsoid {
                    fineness_ratio,
                    rest,
                },
                0.0,
            )),
            NoseShape::PowerSeries { exponent: n } => {
                let (lower, upper, low, high) = if n < 0.25 {
                    (Blunt, Stoney(StoneyNose::PowerQuarter), 0.0, 0.25)
                } else if n < 0.5 {
                    (
                        Stoney(StoneyNose::PowerQuarter),
                        Stoney(StoneyNose::PowerHalf),
                        0.25,
                        0.5,
                    )
                } else if n < 0.75 {
                    (
                        Stoney(StoneyNose::PowerHalf),
                        Stoney(StoneyNose::PowerThreeQuarters),
                        0.5,
                        0.75,
                    )
                } else {
                    (Stoney(StoneyNose::PowerThreeQuarters), cone_3, 0.75, 1.0)
                };
                check_parameter("power series exponent", n, 0.0, 1.0)?;
                interpolated(lower, upper, (n - low) / (high - low))
            }
            NoseShape::ParabolicSeries { parameter: k } => {
                let (lower, upper, low, high) = if k < 0.5 {
                    (cone_3, Stoney(StoneyNose::ParabolaHalf), 0.0, 0.5)
                } else if k < 0.75 {
                    (
                        Stoney(StoneyNose::ParabolaHalf),
                        Stoney(StoneyNose::ParabolaThreeQuarters),
                        0.5,
                        0.75,
                    )
                } else {
                    (
                        Stoney(StoneyNose::ParabolaThreeQuarters),
                        Stoney(StoneyNose::Parabola),
                        0.75,
                        1.0,
                    )
                };
                check_parameter("parabolic series parameter", k, 0.0, 1.0)?;
                interpolated(lower, upper, (k - low) / (high - low))
            }
            NoseShape::Haack { parameter: c } => {
                if c > 1.0 / 3.0 {
                    return Err(AeroError::Unsupported(format!(
                        "a Haack series nose of C = {c}, above the L-V Haack's 1/3: Stoney's data \
                         stops there (Niskanen 2009 p. 103)"
                    )));
                }
                check_parameter("Haack series parameter", c, 0.0, 1.0 / 3.0)?;
                interpolated(
                    Stoney(StoneyNose::VonKarman),
                    Stoney(StoneyNose::LvHaack),
                    3.0 * c,
                )
            }
            // A new shape needs a pressure-drag decision.
            _ => Err(AeroError::Unsupported(
                "this nose shape (no transonic pressure-drag method)".to_owned(),
            )),
        }
    }

    /// The value at rest: eq. 3.86's `0.8 sin² φ`, or for an ellipsoid, Hoerner's measured value
    /// where it is more ([ADR-173][adr-173], a blunt ellipsoid's measured drag).
    ///
    /// [adr-173]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0173-a-blunt-ellipsoid-s-subsonic-pressure-drag-from-hoerner.md
    pub fn rest_coefficient(&self) -> f64 {
        self.rest
    }

    /// `M_L`, where appendix B's transonic method takes over from eq. 3.87; 0 for an ellipsoid,
    /// whose own curve covers every Mach number.
    pub fn transonic_lower_bound(&self) -> f64 {
        self.mach_low
    }

    /// The coefficient at `mach`, on the increase in area.
    ///
    /// # Errors
    ///
    /// [`AeroError::Domain`] for a negative or non-finite Mach number.
    pub fn coefficient(&self, mach: f64) -> Result<f64, AeroError> {
        check_mach_any(mach)?;
        Ok(self.value_and_slope(mach).0)
    }

    /// The value and slope at a checked Mach number.
    fn value_and_slope(&self, mach: f64) -> (f64, f64) {
        if mach < self.mach_low {
            let (value, slope) = self.fit.eval(mach, self.mach_low);
            (self.rest + value, slope)
        } else {
            self.transonic.value_and_slope(mach)
        }
    }
}

/// Checks a shape parameter against `[low, high]`.
fn check_parameter(what: &'static str, value: f64, low: f64, high: f64) -> Result<(), AeroError> {
    if (low..=high).contains(&value) {
        Ok(())
    } else {
        Err(AeroError::Domain { what, value })
    }
}

/// A cone's and a tangent ogive's supersonic pressure drag, as tables.
#[rustfmt::skip]
mod pointed {
    /// [`CONE`]'s rows: the cone's fineness ratio, length over base diameter.
    pub(super) const CONE_FINENESS: [f64; 14] = [1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0, 7.0, 10.0, 15.0, 25.0, 40.0];
    /// [`CONE`]'s columns: the Mach number less the row's join ([`super::pointed_nose_join_mach`]).
    pub(super) const CONE_PAST_JOIN: [f64; 18] = [0.0, 0.05, 0.1, 0.15, 0.2, 0.3, 0.4, 0.5, 0.65, 0.8, 1.05, 1.3, 1.55, 1.8, 2.3, 2.8, 3.3, 3.8];
    /// `C_p (f² + ¼)`, `C_p` the surface pressure coefficient of [`crate::shock_expansion::cone_flow`]
    /// (Taylor and Maccoll's exact cone, as in NACA Report 1135), which the test
    /// `the_cone_table_is_the_exact_cones` works out again.
    #[expect(
        clippy::approx_constant,
        reason = "1.4142 is a tabulated cone's drag times f² + ¼, not √2"
    )]
    pub(super) const CONE: [[f64; 18]; 14] = [
        [0.7976, 0.7698, 0.7480, 0.7301, 0.7149, 0.6903, 0.6711, 0.6556, 0.6371, 0.6225, 0.6042, 0.5907, 0.5804, 0.5724, 0.5608, 0.5529, 0.5472, 0.5431],
        [0.8716, 0.8386, 0.8122, 0.7903, 0.7717, 0.7413, 0.7174, 0.6978, 0.6743, 0.6557, 0.6320, 0.6144, 0.6009, 0.5902, 0.5746, 0.5639, 0.5562, 0.5505],
        [0.9808, 0.9338, 0.8977, 0.8684, 0.8439, 0.8045, 0.7739, 0.7490, 0.7191, 0.6955, 0.6654, 0.6430, 0.6257, 0.6119, 0.5916, 0.5776, 0.5674, 0.5598],
        [1.1450, 1.0635, 1.0079, 0.9657, 0.9318, 0.8792, 0.8395, 0.8078, 0.7703, 0.7408, 0.7034, 0.6755, 0.6539, 0.6367, 0.6112, 0.5935, 0.5806, 0.5708],
        [1.1630, 1.0926, 1.0412, 1.0008, 0.9676, 0.9150, 0.8744, 0.8416, 0.8022, 0.7709, 0.7305, 0.7000, 0.6762, 0.6570, 0.6281, 0.6077, 0.5927, 0.5813],
        [1.2214, 1.1584, 1.1099, 1.0705, 1.0373, 0.9836, 0.9411, 0.9063, 0.8636, 0.8291, 0.7838, 0.7488, 0.7208, 0.6980, 0.6630, 0.6377, 0.6186, 0.6039],
        [1.2831, 1.2225, 1.1747, 1.1353, 1.1017, 1.0466, 1.0026, 0.9659, 0.9207, 0.8836, 0.8343, 0.7957, 0.7644, 0.7385, 0.6982, 0.6684, 0.6456, 0.6278],
        [1.3955, 1.3362, 1.2884, 1.2483, 1.2138, 1.1565, 1.1099, 1.0707, 1.0217, 0.9810, 0.9259, 0.8819, 0.8456, 0.8150, 0.7663, 0.7292, 0.7001, 0.6768],
        [1.4909, 1.4317, 1.3835, 1.3428, 1.3075, 1.2486, 1.2003, 1.1594, 1.1078, 1.0647, 1.0057, 0.9580, 0.9182, 0.8843, 0.8295, 0.7870, 0.7529, 0.7252],
        [1.6434, 1.5838, 1.5349, 1.4933, 1.4570, 1.3959, 1.3455, 1.3025, 1.2478, 1.2016, 1.1377, 1.0854, 1.0412, 1.0031, 0.9404, 0.8905, 0.8496, 0.8155],
        [1.8121, 1.7520, 1.7023, 1.6600, 1.6229, 1.5602, 1.5080, 1.4633, 1.4061, 1.3575, 1.2898, 1.2337, 1.1859, 1.1443, 1.0749, 1.0186, 0.9717, 0.9319],
        [2.0088, 1.9482, 1.8980, 1.8550, 1.8173, 1.7533, 1.6998, 1.6538, 1.5947, 1.5442, 1.4733, 1.4142, 1.3635, 1.3190, 1.2439, 1.1822, 1.1301, 1.0852],
        [2.2606, 2.1996, 2.1490, 2.1055, 2.0673, 2.0023, 1.9479, 1.9009, 1.8403, 1.7884, 1.7151, 1.6536, 1.6005, 1.5537, 1.4739, 1.4077, 1.3510, 1.3017],
        [2.4941, 2.4329, 2.3820, 2.3384, 2.3000, 2.2345, 2.1796, 2.1321, 2.0708, 2.0181, 1.9437, 1.8809, 1.8265, 1.7785, 1.6962, 1.6274, 1.5683, 1.5164],
    ];

    /// [`OGIVE_CURVES`]' fineness ratios, and 4, from where every nose is on the envelope.
    pub(super) const OGIVE_FINENESS: [f64; 6] = [1.0, 1.5, 2.0, 2.5, 3.0, 4.0];
    /// USAF DATCOM Fig. 4.2.3.1-61 (AFWAL-TR-83-3048, p. 4.2.3.1-61), the envelope of its curves:
    /// `C (f² + ¼) K_N` against `β/f` to 1, then `2 − f/β` to 2 (`f/β` falling to 0). Read by pixel
    /// from a 300-dpi scan, each point between the grid's own lines, to ±0.003.
    pub(super) const OGIVE_ENVELOPE: &[(f64, f64)] = &[(0.0, 1.17), (0.05, 1.150), (0.08, 1.137), (0.15, 1.104), (0.18, 1.092), (0.25, 1.062), (0.28, 1.050), (0.35, 1.025), (0.38, 1.012), (0.45, 0.992), (0.48, 0.983), (0.55, 0.961), (0.58, 0.952), (0.65, 0.933), (0.68, 0.925), (0.75, 0.908), (0.78, 0.900), (0.85, 0.883), (0.88, 0.877), (0.95, 0.862), (0.98, 0.853), (1.05, 0.837), (1.08, 0.831), (1.15, 0.815), (1.18, 0.809), (1.25, 0.797), (1.28, 0.788), (1.35, 0.772), (1.38, 0.764), (1.45, 0.746), (1.48, 0.738), (1.55, 0.718), (1.58, 0.710), (1.65, 0.688), (1.68, 0.679), (1.75, 0.663), (1.78, 0.655), (1.85, 0.647), (1.88, 0.641), (1.95, 0.633), (2.0, 0.630)];
    /// The same chart's curves for fineness 1, 1.5, 2, 2.5 and 3, each from Mach 1.2 or below to
    /// where it joins the envelope.
    pub(super) const OGIVE_CURVES: [&[(f64, f64)]; 5] = [
        &[(0.25, 0.284), (0.35, 0.336), (0.45, 0.398), (0.55, 0.459), (0.65, 0.513), (0.75, 0.559), (0.85, 0.597), (0.95, 0.626), (1.05, 0.648), (1.15, 0.664), (1.25, 0.674), (1.35, 0.676), (1.45, 0.673), (1.55, 0.669), (1.65, 0.663), (1.78, 0.655)],
        &[(0.25, 0.494), (0.35, 0.619), (0.45, 0.723), (0.55, 0.788), (0.65, 0.821), (0.75, 0.832), (0.85, 0.834), (0.95, 0.832), (1.05, 0.825), (1.15, 0.815)],
        &[(0.18, 0.605), (0.25, 0.746), (0.35, 0.876), (0.45, 0.930), (0.55, 0.944), (0.6, 0.946)],
        &[(0.15, 0.784), (0.18, 0.851), (0.25, 0.947), (0.28, 0.975), (0.35, 1.004), (0.38, 1.012)],
        &[(0.15, 0.970), (0.18, 1.007), (0.25, 1.049), (0.28, 1.050)],
    ];
    /// DATCOM Fig. 4.2.3.1-63: `K_N` against the ogive's tip half-angle in degrees, to ±0.003.
    /// Newtonian theory's own ratio, which the figure defines it as, agrees within 0.005.
    pub(super) const OGIVE_TIP_FACTOR: &[(f64, f64)] = &[(0.0, 1.0), (10.0, 1.004), (20.0, 1.016), (30.0, 1.036), (40.0, 1.063), (50.0, 1.101), (60.0, 1.148)];
}

/// Stoney's curves, read from NASA TR R-100 (1961), Figure 12 ("Pressure drag of noses of
/// fineness ratio 3"), printed p. 16 (PDF p. 20): `(M, C_D,N)`, the nose's pressure drag on its
/// base area, at the faired line's center (600-dpi render, each panel's grid calibrated locally;
/// 2026-09-18, M1.8b1). Panel (a), Stoney's flight models, for the seven shapes it has; panel (b),
/// the wind tunnel of his ref. 30, for the x^¼ and the ellipsoid, which begin at Mach 1.2 there.
/// A curve ends at its last visible point, and [`super::StoneyNose`] holds its end value past it.
/// Configuration numbers are Stoney's (Fig. 9's key, PDF p. 19).
#[rustfmt::skip]
mod stoney {
    /// Stoney 1961, Fig. 12(a), flight models: x^3/4, configuration 61. The faired line runs from Mach 0.80 to its end at 1.967, leaving zero at Mach 0.870, peak 0.1185 at 1.057. Read to +-0.0015 (at most +-0.0048).
    pub(super) const POWER_THREE_QUARTERS: &[(f64, f64)] = &[(0.8, 0.0), (0.85, 0.0), (0.87, 0.0), (0.9, 0.0131), (0.95, 0.0375), (1.0, 0.0848), (1.05, 0.1185), (1.057, 0.1185), (1.1, 0.1095), (1.15, 0.1089), (1.2, 0.109), (1.25, 0.1032), (1.3, 0.1001), (1.4, 0.097), (1.5, 0.0932), (1.6, 0.09), (1.8, 0.0847), (1.967, 0.0789)];
    pub(super) const POWER_THREE_QUARTERS_SOURCE: &str = "Stoney 1961, Fig. 12(a), flight models: x^3/4, configuration 61. The faired line runs from Mach 0.80 to its end at 1.967, leaving zero at Mach 0.870, peak 0.1185 at 1.057. Read to +-0.0015 (at most +-0.0048)";
    /// Stoney 1961, Fig. 12(a), flight models: x^1/2, configuration 63. The faired line runs from Mach 0.80 to its end at 1.941, leaving zero at Mach 0.934. Read to +-0.0014 (at most +-0.0023).
    pub(super) const POWER_HALF: &[(f64, f64)] = &[(0.8, 0.0), (0.85, 0.0), (0.9, 0.0), (0.934, 0.0), (0.95, 0.0069), (1.0, 0.046), (1.05, 0.0597), (1.1, 0.0573), (1.15, 0.0675), (1.2, 0.08), (1.25, 0.0853), (1.3, 0.0851), (1.4, 0.0847), (1.5, 0.0856), (1.6, 0.086), (1.8, 0.0885), (1.941, 0.0898)];
    pub(super) const POWER_HALF_SOURCE: &str = "Stoney 1961, Fig. 12(a), flight models: x^1/2, configuration 63. The faired line runs from Mach 0.80 to its end at 1.941, leaving zero at Mach 0.934. Read to +-0.0014 (at most +-0.0023)";
    /// Stoney 1961, Fig. 12(a), flight models: parabola, configuration 59. The faired line runs from Mach 0.80 to its end at 1.975, leaving zero at Mach 0.952, peak 0.1162 at 1.165. Read to +-0.0016 (at most +-0.0046).
    pub(super) const PARABOLA: &[(f64, f64)] = &[(0.8, 0.0), (0.85, 0.0), (0.9, 0.0), (0.95, 0.0), (0.952, 0.0), (1.0, 0.037), (1.05, 0.0898), (1.1, 0.1073), (1.15, 0.1149), (1.165, 0.1162), (1.2, 0.1161), (1.25, 0.1145), (1.3, 0.1134), (1.4, 0.1103), (1.5, 0.1078), (1.6, 0.1067), (1.8, 0.1062), (1.975, 0.1073)];
    pub(super) const PARABOLA_SOURCE: &str = "Stoney 1961, Fig. 12(a), flight models: parabola, configuration 59. The faired line runs from Mach 0.80 to its end at 1.975, leaving zero at Mach 0.952, peak 0.1162 at 1.165. Read to +-0.0016 (at most +-0.0046)";
    /// Stoney 1961, Fig. 12(a), flight models: 3/4 parabola, configuration 62. The faired line runs from Mach 0.80 to its end at 1.968, leaving zero at Mach 0.902, peak 0.1078 at 1.136. Read to +-0.0016 (at most +-0.0035).
    pub(super) const PARABOLA_THREE_QUARTERS: &[(f64, f64)] = &[(0.8, 0.0), (0.85, 0.0), (0.9, 0.0), (0.902, 0.0), (0.95, 0.0182), (1.0, 0.069), (1.05, 0.0889), (1.1, 0.1049), (1.136, 0.1078), (1.15, 0.1072), (1.2, 0.1036), (1.25, 0.0997), (1.3, 0.0932), (1.4, 0.0861), (1.5, 0.082), (1.6, 0.0817), (1.8, 0.0797), (1.968, 0.0814)];
    pub(super) const PARABOLA_THREE_QUARTERS_SOURCE: &str = "Stoney 1961, Fig. 12(a), flight models: 3/4 parabola, configuration 62. The faired line runs from Mach 0.80 to its end at 1.968, leaving zero at Mach 0.902, peak 0.1078 at 1.136. Read to +-0.0016 (at most +-0.0035)";
    /// Stoney 1961, Fig. 12(a), flight models: 1/2 parabola, configuration 57. The faired line runs from Mach 0.80 to its end at 1.968, leaving zero at Mach 0.817, peak 0.1247 at 1.081. Read to +-0.0016 (at most +-0.003).
    pub(super) const PARABOLA_HALF: &[(f64, f64)] = &[(0.8, 0.0), (0.817, 0.0), (0.85, 0.0057), (0.9, 0.0155), (0.95, 0.0403), (1.0, 0.094), (1.05, 0.1231), (1.081, 0.1247), (1.1, 0.1235), (1.15, 0.1149), (1.2, 0.1139), (1.25, 0.1068), (1.3, 0.1009), (1.4, 0.0936), (1.5, 0.0877), (1.6, 0.0854), (1.8, 0.0854), (1.968, 0.0864)];
    pub(super) const PARABOLA_HALF_SOURCE: &str = "Stoney 1961, Fig. 12(a), flight models: 1/2 parabola, configuration 57. The faired line runs from Mach 0.80 to its end at 1.968, leaving zero at Mach 0.817, peak 0.1247 at 1.081. Read to +-0.0016 (at most +-0.003)";
    /// Stoney 1961, Fig. 12(a), flight models: Von Karman, configuration 58. The faired line runs from Mach 0.80 to its end at 1.994, leaving zero at Mach 0.915, peak 0.0898 at 1.553. Read to +-0.0014 (at most +-0.0022).
    pub(super) const VON_KARMAN: &[(f64, f64)] = &[(0.8, 0.0), (0.85, 0.0), (0.9, 0.0), (0.915, 0.0), (0.95, 0.0077), (1.0, 0.0253), (1.05, 0.0581), (1.1, 0.0694), (1.15, 0.0734), (1.2, 0.0758), (1.25, 0.0779), (1.3, 0.0825), (1.4, 0.0879), (1.5, 0.0893), (1.553, 0.0898), (1.6, 0.0898), (1.8, 0.0869), (1.994, 0.0794)];
    pub(super) const VON_KARMAN_SOURCE: &str = "Stoney 1961, Fig. 12(a), flight models: Von Karman, configuration 58. The faired line runs from Mach 0.80 to its end at 1.994, leaving zero at Mach 0.915, peak 0.0898 at 1.553. Read to +-0.0014 (at most +-0.0022)";
    /// Stoney 1961, Fig. 12(a), flight models: L-V Haack, configuration 60. The faired line runs from Mach 0.80 to its end at 1.977, leaving zero at Mach 0.915, peak 0.1172 at 1.617. Read to +-0.0014 (at most +-0.0022).
    pub(super) const LV_HAACK: &[(f64, f64)] = &[(0.8, 0.0), (0.85, 0.0), (0.9, 0.0), (0.915, 0.0), (0.95, 0.0077), (1.0, 0.0253), (1.05, 0.065), (1.1, 0.0847), (1.15, 0.095), (1.2, 0.1002), (1.25, 0.1028), (1.3, 0.107), (1.4, 0.1135), (1.5, 0.1156), (1.6, 0.117), (1.617, 0.1172), (1.8, 0.1155), (1.977, 0.1115)];
    pub(super) const LV_HAACK_SOURCE: &str = "Stoney 1961, Fig. 12(a), flight models: L-V Haack, configuration 60. The faired line runs from Mach 0.80 to its end at 1.977, leaving zero at Mach 0.915, peak 0.1172 at 1.617. Read to +-0.0014 (at most +-0.0022)";
    /// Stoney 1961, Fig. 12(b), wind tunnel (Stoney's ref. 30): x^1/4. The faired line runs from Mach 1.20 to its end at 3.587. Read to +-0.0014 (at most +-0.003).
    pub(super) const POWER_QUARTER: &[(f64, f64)] = &[(1.2, 0.141), (1.25, 0.148), (1.3, 0.1558), (1.4, 0.1689), (1.5, 0.1809), (1.6, 0.1894), (1.8, 0.2051), (2.0, 0.2165), (2.4, 0.2331), (2.8, 0.2441), (3.2, 0.248), (3.587, 0.2491)];
    pub(super) const POWER_QUARTER_SOURCE: &str = "Stoney 1961, Fig. 12(b), wind tunnel (Stoney's ref. 30): x^1/4. The faired line runs from Mach 1.20 to its end at 3.587. Read to +-0.0014 (at most +-0.003)";
    /// Stoney 1961, Fig. 12(b), wind tunnel (Stoney's ref. 30): ellipsoid. The faired line runs from Mach 1.20 to its end at 3.587. Read to +-0.0014 (at most +-0.004).
    pub(super) const ELLIPSOID: &[(f64, f64)] = &[(1.2, 0.111), (1.25, 0.1298), (1.3, 0.14), (1.4, 0.1478), (1.5, 0.1509), (1.6, 0.1523), (1.8, 0.1552), (2.0, 0.1576), (2.4, 0.1601), (2.8, 0.1601), (3.2, 0.16), (3.587, 0.158)];
    pub(super) const ELLIPSOID_SOURCE: &str = "Stoney 1961, Fig. 12(b), wind tunnel (Stoney's ref. 30): ellipsoid. The faired line runs from Mach 1.20 to its end at 3.587. Read to +-0.0014 (at most +-0.004)";
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(got: f64, want: f64, rel: f64, what: &str) {
        let err = ((got - want) / want).abs();
        assert!(
            err <= rel,
            "{what}: got {got}, want {want}, rel err {err:e}"
        );
    }

    /// The shapes that take the cone's closed form, at the ends of the series' blends: a power
    /// series of exponent 1 and a parabolic series of parameter 0 are the cone itself, and a hair
    /// inside each blend still draws on it.
    #[test]
    fn the_cone_formula_reaches_into_the_series_blends() {
        let at = |shape: NoseShape| PressureDragCurve::new(shape, 3.0, 0.0).unwrap();
        let cone = at(NoseShape::Conical {}).coefficient(1.1).unwrap();
        for shape in [
            NoseShape::PowerSeries { exponent: 1.0 },
            NoseShape::ParabolicSeries { parameter: 0.0 },
        ] {
            assert!(takes_cone_formula(shape));
            close(
                at(shape).coefficient(1.1).unwrap(),
                cone,
                1e-12,
                "a cone by another name",
            );
        }
        let above = |x: f64| f64::from_bits(x.to_bits() + 1);
        let below = |x: f64| f64::from_bits(x.to_bits() - 1);
        for (shape, takes) in [
            (NoseShape::PowerSeries { exponent: 0.75 }, false),
            (
                NoseShape::PowerSeries {
                    exponent: above(0.75),
                },
                true,
            ),
            (NoseShape::ParabolicSeries { parameter: 0.5 }, false),
            (
                NoseShape::ParabolicSeries {
                    parameter: below(0.5),
                },
                true,
            ),
            (NoseShape::PowerSeries { exponent: f64::NAN }, true),
            (NoseShape::Conical {}, true),
            (NoseShape::TANGENT_OGIVE, true),
            (NoseShape::VON_KARMAN, false),
            (
                NoseShape::Haack {
                    parameter: 1.0 / 3.0,
                },
                false,
            ),
            (NoseShape::Elliptical {}, false),
        ] {
            assert_eq!(takes_cone_formula(shape), takes, "{shape:?}");
        }
    }

    /// A 3:1 cone by hand: eq. 3.86–3.87 below Mach 1, eq. B.5–B.6 at Mach 1, the exact cone's
    /// surface pressure from Mach 1.2, and the cubic between, meeting both ends.
    #[test]
    fn a_cone_runs_from_appendix_b_to_the_exact_cone() {
        let s = 1.0 / 37f64.sqrt();
        let rest = 0.8 * s * s;
        let slope_at_1 = 4.0 / 2.4 * (1.0 - 0.5 * s);
        let cone = |m: f64| cone_pressure_drag_coefficient(3.0, m).unwrap();
        close(cone(0.0), rest, 1e-15, "at rest, 0.8 sin² ε");
        close(rest, 0.021_621_6, 1e-5, "0.0216");
        close(cone(1.0), s, 1e-15, "eq. B.6 at Mach 1");
        close(cone(1.2), 1.2831 / 9.25, 1e-12, "the table's first cell");
        // Between the table's points too, within 0.3%.
        for m in [1.2, 1.33, 1.5, 1.62, 2.0, 2.77, 3.0, 4.3, 4.99] {
            close(cone(m), exact_cone(3.0, m) / 9.25, 3e-3, "the exact cone");
        }
        close(cone(2.0), 0.0955, 5e-4, "0.0955 at Mach 2");
        // Eq. 3.87 below Mach 1: b = C′(1)/(C(1) − C₀), a = C(1) − C₀.
        let b = slope_at_1 / (s - rest);
        close(b, 10.714, 1e-4, "b");
        for m in [0.3, 0.6, 0.9, 0.99] {
            close(
                cone(m),
                rest + (s - rest) * f64::powf(m, b),
                1e-13,
                "eq. 3.87",
            );
        }
        let curve =
            PressureDragCurve::new(NoseShape::Conical {}, 3.0, (1.0 / 6f64).atan()).unwrap();
        let c = |m: f64| curve.coefficient(m).unwrap();
        let h = 1e-7;
        for (what, got) in [
            ("below", (c(1.0) - c(1.0 - h)) / h),
            ("above", (c(1.0 + h) - c(1.0)) / h),
        ] {
            close(got, slope_at_1, 1e-5, what);
        }
        let first_step = (c(1.25) - c(1.2)) / 0.05;
        close(
            (c(1.2) - c(1.2 - h)) / h,
            first_step,
            1e-4,
            "slope into the join",
        );
        for join in [1.0, 1.2] {
            assert!(
                (c(join - 1e-12) - c(join)).abs() < 1e-11,
                "value at Mach {join}"
            );
        }
        assert_eq!(curve.transonic_lower_bound(), 1.0);
        close(curve.rest_coefficient(), rest, 1e-15, "rest");
    }

    /// Between the table's fineness ratios and Mach numbers the cone is within 0.5% of the exact
    /// one's drag from fineness 1.75 up, past the last of 40 too, where it grows as slender-body
    /// theory does; below 1.75, within 1.3%, the most just past the join.
    #[test]
    fn cones_between_the_tables_rows_are_the_exact_cones() {
        for f in [
            1.1, 1.4, 1.6, 1.9, 2.2, 2.7, 3.5, 4.5, 6.0, 8.0, 12.0, 20.0, 50.0,
        ] {
            let rel = if f < 1.75 { 0.013 } else { 0.005 };
            for m in [1.23, 1.27, 1.45, 1.5, 1.8, 2.4, 3.3, 4.9] {
                if m < pointed_nose_join_mach(f) {
                    continue;
                }
                let want = exact_cone(f, m) / (f * f + 0.25);
                let got = cone_pressure_drag_coefficient(f, m).unwrap();
                close(got, want, rel, &format!("fineness {f} at Mach {m}"));
            }
        }
    }

    /// A tangent ogive reads DATCOM's chart, by hand at one point: fineness 3 at Mach 1.5 is
    /// `β/f` = 0.3727, 1.0151 on the envelope, tip 18.92° so `K_N` = 1.0147, over 9.25: 0.1082.
    /// Against the measured noses it was drawn to be held to
    /// (`docs/research/ogive-wave-drag.md`), it is nearer than the cone rule it replaces, eq. B.4,
    /// wherever that read 5% or more high.
    #[test]
    fn a_tangent_ogive_reads_datcoms_chart() {
        let ogive = |f: f64, m: f64| {
            PressureDragCurve::new(NoseShape::TANGENT_OGIVE, f, 0.0)
                .unwrap()
                .coefficient(m)
                .unwrap()
        };
        close(ogive(3.0, 1.5), 0.108_2, 1e-3, "fineness 3 at Mach 1.5");
        let b4 = |f: f64, m: f64| {
            let s2 = 0.25 / (f * f + 0.25);
            2.1 * s2 + 0.5 * (s2 / (m * m - 1.0)).sqrt()
        };
        for (f, m, measured, error) in [
            (2.93, 1.44, 0.110, 0.037),
            (2.93, 1.99, 0.103, 0.028),
            (3.0, 1.98, 0.107_5, -0.053),
            (5.75, 1.98, 0.030, 0.041),
        ] {
            let got = ogive(f, m) / measured - 1.0;
            assert!((got - error).abs() < 0.002, "{f} at Mach {m}: {got:+.4}");
            let old = b4(f, m) / measured - 1.0;
            assert!(
                old < 0.05 || got.abs() < old,
                "{f} at Mach {m}: {old:+.3} before"
            );
        }
        // Pinned at fineness 2, 3, 4, 5 and 7.
        for (f, at_1_5, at_2, at_3) in [
            (2.0, 0.2153, 0.2006, 0.1790),
            (3.0, 0.1082, 0.1015, 0.0920),
            (4.0, 0.0640, 0.0608, 0.0560),
            (5.0, 0.0423, 0.0404, 0.0376),
            (7.0, 0.0223, 0.0215, 0.0203),
        ] {
            for (m, want) in [(1.5, at_1_5), (2.0, at_2), (3.0, at_3)] {
                close(
                    ogive(f, m),
                    want,
                    5e-3,
                    &format!("fineness {f} at Mach {m}"),
                );
            }
        }
    }

    /// DATCOM's `K_N` is Newtonian theory's: a slender tangent ogive's `C (f² + ¼)` over this one's.
    #[test]
    fn datcoms_tip_factor_is_newtonian_theorys() {
        let scaled = |f: f64| {
            let (radius, n) = (f * f + 0.25, 4000);
            let sum: f64 = (0..n)
                .map(|i| {
                    let from_shoulder = f * (1.0 - (f64::from(i) + 0.5) / f64::from(n));
                    let run = (radius * radius - from_shoulder * from_shoulder).sqrt();
                    let (r, slope) = (run - radius + 0.5, from_shoulder / run);
                    2.0 * slope * slope / (1.0 + slope * slope) * 8.0 * r * slope
                })
                .sum();
            sum * f / f64::from(n) * (f * f + 0.25)
        };
        for f in [1.0f64, 1.5, 2.0, 3.0, 5.0] {
            let tip_deg = 2.0 * (0.5 / f).atan().to_degrees();
            let chart = linear(pointed::OGIVE_TIP_FACTOR, tip_deg);
            close(
                chart,
                scaled(60.0) / scaled(f),
                5e-3,
                &format!("K_N at fineness {f}"),
            );
        }
    }

    /// `C_p (f² + ¼)` on a cone of fineness `f` at `mach`, from the exact flow.
    fn exact_cone(f: f64, mach: f64) -> f64 {
        let flow = crate::shock_expansion::cone_flow(mach, (0.5 / f).atan()).unwrap();
        (flow.surface_pressure_ratio - 1.0) / (0.5 * GAMMA * mach * mach) * (f * f + 0.25)
    }

    /// The committed cone table is the exact cone's, to its four decimals.
    #[test]
    fn the_cone_table_is_the_exact_cones() {
        let mut wrong = 0;
        for (&f, row) in pointed::CONE_FINENESS.iter().zip(&pointed::CONE) {
            let exact: Vec<f64> = pointed::CONE_PAST_JOIN
                .iter()
                .map(|past| exact_cone(f, pointed_nose_join_mach(f) + past))
                .collect();
            let cells: Vec<String> = exact.iter().map(|g| format!("{g:.4}")).collect();
            println!("        [{}],", cells.join(", "));
            wrong += exact
                .iter()
                .zip(row)
                .filter(|(e, r)| (*e - *r).abs() > 6e-5)
                .count();
        }
        assert_eq!(
            wrong, 0,
            "cells off the exact cone's; the rows above are its"
        );
    }

    /// Eq. B.8: 1 for a cone and a tangent ogive, 0.82 at `κ = ½`; outside `[0, 1]` refused, and a
    /// bulged ogive refused where the model is built. Past the join, an ogive between them is the
    /// factor times their mean weighted by `κ`; at Mach 1, where they agree, eq. B.8 itself.
    #[test]
    fn an_ogive_lies_between_the_cone_and_the_tangent_ogive_by_eq_b8() {
        assert_eq!(ogive_pressure_drag_factor(0.0).unwrap(), 1.0);
        assert_eq!(ogive_pressure_drag_factor(1.0).unwrap(), 1.0);
        close(
            ogive_pressure_drag_factor(0.5).unwrap(),
            0.82,
            1e-15,
            "κ = ½",
        );
        for bad in [-0.1, 1.01, f64::NAN] {
            assert!(ogive_pressure_drag_factor(bad).is_err(), "{bad}");
        }
        let curve = |shape: NoseShape| PressureDragCurve::new(shape, 4.0, 0.0).unwrap();
        let cone = curve(NoseShape::Conical {});
        let tangent = curve(NoseShape::TANGENT_OGIVE);
        let secant = curve(NoseShape::Ogive { radius_ratio: 2.0 });
        for m in [1.0, 1.2, 1.5, 2.0, 4.0] {
            let at = |curve: &PressureDragCurve| curve.coefficient(m).unwrap();
            let mean = 0.5 * (at(&cone) + at(&tangent));
            close(at(&secant), 0.82 * mean, 1e-13, "κ = ½");
        }
        close(
            tangent.coefficient(1.0).unwrap(),
            cone.coefficient(1.0).unwrap(),
            1e-15,
            "at Mach 1 the two agree",
        );
        // With a smooth joint, nothing at rest.
        assert_eq!(tangent.coefficient(0.0).unwrap(), 0.0);
        let bulged = PressureDragCurve::new(NoseShape::Ogive { radius_ratio: 0.8 }, 4.0, 0.1);
        assert!(
            matches!(bulged, Err(AeroError::Unsupported(_))),
            "{bulged:?}"
        );
    }

    /// Eq. B.9 passes through the blunt cylinder at fineness 0 and the measured value at 3.
    #[test]
    fn eq_b9_runs_from_the_blunt_cylinder_to_fineness_3() {
        let (c3, c0) = (0.08, 1.4);
        close(
            fineness_scaled_pressure_drag(c3, c0, 3.0).unwrap(),
            c3,
            1e-15,
            "f = 3",
        );
        close(
            fineness_scaled_pressure_drag(c3, c0, 0.0).unwrap(),
            c0,
            1e-15,
            "f = 0",
        );
        let mut previous = c0;
        for f in [0.5, 1.0, 2.0, 3.0, 5.0, 10.0] {
            let c = fineness_scaled_pressure_drag(c3, c0, f).unwrap();
            assert!(c < previous, "falls with fineness: {c} at {f}");
            previous = c;
        }
        // a/(f + 1)^b through both (eq. B.7).
        let b = (c0 / c3).ln() / 4f64.ln();
        close(
            fineness_scaled_pressure_drag(c3, c0, 5.0).unwrap(),
            c0 / 6f64.powf(b),
            1e-14,
            "eq. B.7",
        );
        assert_eq!(fineness_scaled_pressure_drag(0.0, c0, 2.0).unwrap(), 0.0);
        for (c3, c0, f) in [(-0.01, 1.0, 3.0), (0.1, 0.0, 3.0), (0.1, 1.0, -1.0)] {
            assert!(fineness_scaled_pressure_drag(c3, c0, f).is_err());
        }
    }

    /// Eq. 3.87 meets the transonic value and slope at `M_L`; where it can't (no rise, or a
    /// falling curve), the quadratic meets the value.
    #[test]
    fn eq_3_87_meets_the_lower_bound() {
        let (rest, low, slope, m_l) = (0.02, 0.16, 1.5, 1.0);
        let fit = |m: f64| subsonic_pressure_drag_coefficient(rest, low, slope, m_l, m).unwrap();
        assert_eq!(fit(0.0), rest);
        close(fit(m_l), low, 1e-15, "value at M_L");
        close(
            (fit(m_l) - fit(m_l - 1e-7)) / 1e-7,
            slope,
            1e-5,
            "slope at M_L",
        );
        // No rise: the quadratic, from the value at rest to the value at M_L.
        let no_rise =
            |m: f64| subsonic_pressure_drag_coefficient(0.01, 0.005, 0.3, 0.8, m).unwrap();
        close(no_rise(0.4), 0.01 - 0.005 * 0.25, 1e-15, "quadratic");
        close(no_rise(0.8), 0.005, 1e-15, "quadratic at M_L");
        // Falling: the same.
        let falling = |m: f64| subsonic_pressure_drag_coefficient(0.0, 0.1, -0.2, 0.8, m).unwrap();
        close(falling(0.4), 0.025, 1e-15, "falling");
        for bad in [-0.1, 0.81, f64::NAN] {
            assert!(subsonic_pressure_drag_coefficient(rest, low, slope, 0.8, bad).is_err());
        }
        assert!(subsonic_pressure_drag_coefficient(rest, f64::NAN, slope, 0.8, 0.5).is_err());
        assert!(subsonic_pressure_drag_coefficient(rest, low, slope, 0.0, 0.0).is_err());
    }

    /// A step: the flat face, the blunt cylinder's `0.85 q_stag/q` at every Mach number (eq.
    /// B.1–B.2), 0.85 at rest, with its published jump at Mach 1.
    #[test]
    fn a_step_rises_to_the_blunt_cylinder() {
        let step = PressureDragCurve::step();
        let blunt = |m: f64| stagnation_drag_coefficient_for_test(m);
        assert_eq!(step.coefficient(0.0).unwrap(), 0.85);
        assert_eq!(step.rest_coefficient(), 0.85);
        close(
            step.coefficient(0.8).unwrap(),
            0.994_704,
            1e-12,
            "0.85 × 1.17024",
        );
        close(
            step.coefficient(0.3).unwrap(),
            0.85 * (1.0 + 0.0225 + 0.0081 / 40.0),
            1e-15,
            "0.3",
        );
        for m in [0.1, 0.5, 0.9, 0.999, 1.0, 2.0, 4.9] {
            close(
                step.coefficient(m).unwrap(),
                blunt(m),
                1e-15,
                "blunt cylinder",
            );
        }
        let mut previous = 0.85;
        for m in [0.1, 0.3, 0.5, 0.7, 0.8] {
            let c = step.coefficient(m).unwrap();
            assert!(c > previous, "rises: {c} at Mach {m}");
            previous = c;
        }
        // A zero-length shoulder of any shape is the step.
        for shape in [
            NoseShape::Conical {},
            NoseShape::VON_KARMAN,
            NoseShape::Elliptical {},
        ] {
            assert_eq!(
                PressureDragCurve::new(shape, 0.0, std::f64::consts::FRAC_PI_2).unwrap(),
                step
            );
        }
    }

    fn stagnation_drag_coefficient_for_test(mach: f64) -> f64 {
        crate::drag::stagnation_drag_coefficient(mach).unwrap()
    }

    /// Loft lesson L15 through Mach 1: a cone or ogive shoulder tends to the step as it shortens,
    /// and its blend below fineness 1 meets the closed form at 1.
    #[test]
    fn short_cones_tend_to_the_step_and_meet_the_closed_form_at_fineness_1() {
        let step = PressureDragCurve::step();
        for shape in [NoseShape::Conical {}, NoseShape::TANGENT_OGIVE] {
            let at = |f: f64| {
                let joint = (0.5 / f).atan();
                PressureDragCurve::new(shape, f, joint).unwrap()
            };
            for m in [0.0, 0.3, 0.79, 0.8, 0.95, 1.0, 1.2, 2.0, 4.9] {
                let near_zero = at(1e-9).coefficient(m).unwrap();
                close(near_zero, step.coefficient(m).unwrap(), 1e-7, "f → 0");
                let below = at(1.0 - 1e-10).coefficient(m).unwrap();
                let at_1 = at(1.0).coefficient(m).unwrap();
                close(below, at_1, 1e-8, "f → 1 from below");
            }
        }
    }

    /// Refusals: a Haack series past L-V Haack, shape parameters and fineness out of range, and
    /// a Mach number that isn't one.
    #[test]
    fn out_of_range_shapes_are_refused() {
        let haack = PressureDragCurve::new(NoseShape::Haack { parameter: 0.5 }, 3.0, 0.0);
        assert!(matches!(haack, Err(AeroError::Unsupported(_))), "{haack:?}");
        for (shape, f, joint) in [
            (NoseShape::Conical {}, -1.0, 0.1),
            (NoseShape::Conical {}, f64::NAN, 0.1),
            (NoseShape::Conical {}, 3.0, 2.0),
            (NoseShape::PowerSeries { exponent: 1.5 }, 3.0, 0.1),
            (NoseShape::ParabolicSeries { parameter: -0.1 }, 3.0, 0.1),
            (NoseShape::Haack { parameter: -0.1 }, 3.0, 0.0),
        ] {
            assert!(
                PressureDragCurve::new(shape, f, joint).is_err(),
                "{shape:?} {f} {joint}"
            );
        }
        let cone = PressureDragCurve::new(NoseShape::Conical {}, 3.0, 0.1).unwrap();
        for bad in [-0.1, f64::NAN, f64::INFINITY] {
            assert!(cone.coefficient(bad).is_err());
        }
        assert!(cone_pressure_drag_coefficient(0.0, 1.0).is_err());
    }

    /// Stoney's curves as carried: increasing Mach, non-negative, panel (a)'s from Mach 0.8 and
    /// panel (b)'s from 1.2; each shape at fineness 3 is its curve from `M_L` (eq. B.9 is the
    /// identity there), its end value held past its last point; shapes between measured ones
    /// interpolate, and the series' ends are the 3:1 cone and the blunt cylinder.
    #[test]
    fn stoney_curves_are_read_as_published() {
        for nose in StoneyNose::ALL {
            let points = nose.points();
            assert!(points.windows(2).all(|w| w[0].0 < w[1].0), "{nose:?}");
            assert!(points.iter().all(|p| p.1 >= 0.0 && p.1 < 0.3), "{nose:?}");
            let first = match nose {
                StoneyNose::PowerQuarter | StoneyNose::Ellipsoid => 1.2,
                _ => 0.8,
            };
            assert_eq!(nose.first_mach(), first, "{nose:?}");
            assert!(
                nose.source().starts_with("Stoney 1961, Fig. 12"),
                "{nose:?}"
            );
        }
        let at_3 = |shape: NoseShape| PressureDragCurve::new(shape, 3.0, 0.0).unwrap();
        let vk = at_3(NoseShape::VON_KARMAN);
        for &(m, c) in StoneyNose::VonKarman.points() {
            close(
                vk.coefficient(m).unwrap() + 1e-300,
                c + 1e-300,
                1e-12,
                "von Kármán",
            );
        }
        let (last_m, last_c) = *StoneyNose::VonKarman.points().last().unwrap();
        assert!(last_m < 2.0);
        close(
            vk.coefficient(4.0).unwrap(),
            last_c,
            1e-12,
            "held past the end",
        );
        close(
            vk.coefficient(1.5).unwrap(),
            0.0893,
            1e-12,
            "0.0893 at Mach 1.5",
        );
        let lv = at_3(NoseShape::LV_HAACK);
        close(
            lv.coefficient(1.5).unwrap(),
            0.1156,
            1e-12,
            "L-V Haack at 1.5",
        );
        let between = at_3(NoseShape::Haack {
            parameter: 1.0 / 6.0,
        });
        close(
            between.coefficient(1.5).unwrap(),
            0.5 * (0.0893 + 0.1156),
            1e-12,
            "C = 1/6",
        );
        // The series' ends: a power series of exponent 1 and a parabolic series of 0 are the 3:1
        // cone from Mach 0.8; exponent 0 would be the blunt cylinder.
        let cone = PressureDragCurve::new(NoseShape::Conical {}, 3.0, (1.0 / 6f64).atan()).unwrap();
        for shape in [
            NoseShape::PowerSeries { exponent: 1.0 },
            NoseShape::ParabolicSeries { parameter: 0.0 },
        ] {
            for m in [0.8, 0.9, 1.0, 1.2, 2.0, 4.0] {
                close(
                    at_3(shape).coefficient(m).unwrap(),
                    cone.coefficient(m).unwrap(),
                    1e-12,
                    "the 3:1 cone",
                );
            }
        }
        let blunt_ish = PressureDragCurve::new(NoseShape::PowerSeries { exponent: 0.05 }, 3.0, 0.0)
            .unwrap()
            .coefficient(2.0)
            .unwrap();
        let x_quarter = at_3(NoseShape::PowerSeries { exponent: 0.25 })
            .coefficient(2.0)
            .unwrap();
        close(x_quarter, 0.2165, 1e-12, "x^¼ at Mach 2");
        close(
            blunt_ish,
            0.8 * stagnation_drag_coefficient_for_test(2.0) + 0.2 * 0.2165,
            1e-12,
            "a fifth of the way from the blunt cylinder",
        );
        // The x^¼ and the ellipsoid start at Mach 1.2: a straight line joins them to 0 at Mach
        // 0.8, where the other smooth 3:1 noses read 0, so every Stoney shape starts at 0.8.
        // The line's slope holds from Mach 0.8 itself, where eq. 3.87 is fitted (physics re-check).
        let (at_08, slope) = StoneyNose::PowerQuarter.value_and_slope(0.8);
        assert_eq!(at_08, 0.0);
        close(slope, 0.141 / 0.4, 1e-12, "the line's slope at Mach 0.8");
        let ellipse = at_3(NoseShape::Elliptical {});
        // The ellipsoid's own curve covers every Mach number (ADR-173).
        assert_eq!(ellipse.transonic_lower_bound(), 0.0);
        assert_eq!(vk.transonic_lower_bound(), 0.8);
        assert_eq!(ellipse.coefficient(0.6).unwrap(), 0.0);
        assert_eq!(ellipse.coefficient(0.8).unwrap(), 0.0);
        close(
            ellipse.coefficient(1.0).unwrap(),
            0.5 * 0.111,
            1e-12,
            "halfway up the line",
        );
        close(
            ellipse.coefficient(1.2).unwrap(),
            0.111,
            1e-12,
            "its first point",
        );
    }

    /// ADR-173: an ellipsoid below Mach 0.8 is Hoerner's measured forebody pressure drag (1965
    /// p. 3-12, Fig. 20): the hemisphere's 0.01, the round head's −0.05 at one diameter, the line
    /// between held at 0, and eq. B.9's form from the flat face to the hemisphere. *Base drag
    /// hack*'s 0.577-caliber nose gets 0.0008, not the 0.064 of OpenRocket at Mach 0.3.
    #[test]
    fn a_blunt_ellipsoid_takes_hoerners_measured_forebody_drag() {
        assert_eq!(HEMISPHERE_FOREBODY_PRESSURE_DRAG, 0.01);
        assert_eq!(ROUND_HEAD_FOREBODY_PRESSURE_DRAG, -0.05);
        let at = |f: f64, m: f64| {
            PressureDragCurve::new(NoseShape::Elliptical {}, f, 0.0)
                .unwrap()
                .coefficient(m)
                .unwrap()
        };
        for m in [0.0, 0.1, 0.3, 0.5, 0.79] {
            // The hemisphere is the measurement, at every Mach number below 0.8.
            close(at(0.5, m), 0.01, 1e-12, "hemisphere");
            close(
                ellipsoid_subsonic_pressure_drag(0.5, m).unwrap(),
                0.01,
                1e-12,
                "hemisphere, by the function",
            );
            // Between the hemisphere and the round head, on the line; past 7/12, 0.
            close(at(0.577, m), 0.01 - 0.12 * 0.077, 1e-9, "0.577 calibers");
            assert_eq!(at(7.0 / 12.0 + 1e-9, m), 0.0);
            assert_eq!(at(1.0, m), 0.0, "the round head's −0.05 is held at 0");
            assert_eq!(ellipsoid_subsonic_pressure_drag(1.0, m).unwrap(), 0.0);
            assert_eq!(at(3.0, m), 0.0);
            // Blunter than a hemisphere: eq. B.9's form from the flat face at the same Mach number.
            let c0 = stagnation_drag_coefficient_for_test(m);
            let e = 1.25f64.ln() / 1.5f64.ln();
            close(at(0.25, m), c0 * (0.01 / c0).powf(e), 1e-12, "¼ caliber");
        }
        close(at(0.25, 0.0), 0.0737, 2e-3, "¼ caliber at rest");
        // By hand at Mach 0.5: q_stag/q = 1 + 0.25/4 + 0.0625/40, 0.85 of it 0.90445; to the
        // power ln 1.25/ln 1.5 = 0.55034 between it and 0.01.
        close(at(0.25, 0.5), 0.075807, 2e-5, "¼ caliber at Mach 0.5");
        // A joint that isn't smooth keeps eq. 3.86's 0.8 sin² φ where that is more: 0.0699 at
        // φ = 0.3 against nothing measured at fineness 1, and against 0.0737 measured at ¼.
        let joint = |f: f64, m: f64| {
            PressureDragCurve::new(NoseShape::Elliptical {}, f, 0.3)
                .unwrap()
                .coefficient(m)
                .unwrap()
        };
        let rest_03 = 0.8 * 0.3f64.sin().powi(2);
        for m in [0.0, 0.5, 0.79] {
            close(
                joint(1.0, m),
                rest_03,
                1e-12,
                "eq. 3.86 over nothing measured",
            );
            close(
                joint(0.25, m),
                at(0.25, m),
                1e-12,
                "the measurement over eq. 3.86",
            );
        }
        let rest = PressureDragCurve::new(NoseShape::Elliptical {}, 0.25, 0.0).unwrap();
        close(
            rest.rest_coefficient(),
            at(0.25, 0.0),
            1e-15,
            "the value at rest",
        );
        // Towards a flat face, the step's drag; at the hemisphere, the line's, from both sides.
        let step = PressureDragCurve::step();
        for m in [0.0, 0.4, 0.79] {
            let flat = step.coefficient(m).unwrap();
            close(at(1e-9, m), flat, 1e-6, "towards a flat face");
            close(
                at(0.5 - 1e-9, m),
                at(0.5 + 1e-9, m),
                1e-6,
                "at the hemisphere",
            );
        }
        // The function refuses what it doesn't cover.
        for (f, m) in [
            (0.0, 0.3),
            (-0.1, 0.3),
            (0.5, 0.8),
            (0.5, -0.1),
            (f64::NAN, 0.3),
        ] {
            assert!(
                ellipsoid_subsonic_pressure_drag(f, m).is_err(),
                "{f} at {m}"
            );
        }
    }

    /// ADR-173: from Mach 0.8 an ellipsoid rises in a straight line to Stoney's curve scaled by
    /// eq. B.9 at its first point, Mach 1.2, so its slope is finite at Mach 0.8 (it was infinite,
    /// `(M − 0.8)^log₄(f + 1)`, below fineness 3). At fineness 3 the line is the one before.
    #[test]
    fn an_ellipsoid_rises_from_mach_08_in_a_straight_line() {
        for f in [0.1, 0.25, 0.5, 0.577, 1.0, 2.0, 3.0, 6.0] {
            let curve = PressureDragCurve::new(NoseShape::Elliptical {}, f, 0.0).unwrap();
            let c = |m: f64| curve.coefficient(m).unwrap();
            let (low, high) = (c(0.8), c(1.2));
            let scaled =
                fineness_scaled_pressure_drag(0.111, stagnation_drag_coefficient_for_test(1.2), f)
                    .unwrap();
            close(high, scaled, 1e-9, "Stoney's first point, scaled");
            let near = |got: f64, want: f64, what: &str| {
                assert!(
                    (got - want).abs() <= 1e-9,
                    "{what} at fineness {f}: {got} {want}"
                );
            };
            near(c(0.8 - 1e-12), low, "continuous at Mach 0.8");
            near(c(1.2 - 1e-12), high, "continuous at Mach 1.2");
            for t in [0.25, 0.5, 0.75] {
                near(c(0.8 + 0.4 * t), low + t * (high - low), "the line");
            }
            let (_, slope) = curve.value_and_slope(0.8);
            close(
                slope,
                (high - low) / 0.4,
                1e-9,
                "a finite slope at Mach 0.8",
            );
        }
        let three = PressureDragCurve::new(NoseShape::Elliptical {}, 3.0, 0.0).unwrap();
        close(
            three.coefficient(1.0).unwrap(),
            0.5 * 0.111,
            1e-12,
            "fineness 3 halfway",
        );
    }

    /// The guide's worked example (`docs/physics/aero.md`, *Drag through Mach 1*): at Mach 1.5 a
    /// 5:1 von Kármán nose drags 0.0407 on its base area, eq. B.9 from Stoney's 3:1 value 0.0893
    /// and the blunt cylinder's 1.3074 with the exponent `log₄ 6`; the exact 5:1 cone 0.0494.
    #[test]
    fn the_guides_worked_example() {
        let blunt = PressureDragCurve::step().coefficient(1.5).unwrap();
        close(blunt, 1.3074, 1e-4, "the blunt cylinder at Mach 1.5");
        let exponent = 6f64.ln() / 4f64.ln();
        close(exponent, 1.2925, 1e-4, "log₄ 6");
        let by_hand = blunt * (0.0893 / blunt).powf(exponent);
        let vk = PressureDragCurve::new(NoseShape::VON_KARMAN, 5.0, 0.0).unwrap();
        close(
            vk.coefficient(1.5).unwrap(),
            by_hand,
            1e-12,
            "5:1 von Kármán",
        );
        close(by_hand, 0.0407, 1e-3, "0.0407");
        let cone = cone_pressure_drag_coefficient(5.0, 1.5).unwrap();
        close(cone, 0.0494, 2e-3, "5:1 cone");
    }

    /// The 3:1 cone (eq. 3.87 below Mach 1, eq. B.5–B.6 there, the cubic, and the exact cone from
    /// Mach 1.2) against Stoney's measured 3:1 cone, configuration 56 of Figure 12(a) (read with the
    /// other curves, to ±0.0014): high through the rise, +87% at Mach 0.8 and +105% at 0.85, +49% at
    /// Mach 1 and +22% at 1.1; from Mach 1.2 on within 1% to Mach 1.5 and 5% low at the curve's end,
    /// 1.94. Eq. B.4, which the exact cone replaced, read +45% at Mach 1.2, +15% at 1.5 and +4% at
    /// the end. Documented in `docs/physics/aero.md`; the ogives inherit the rise.
    #[test]
    fn the_cone_against_stoneys_measured_cone() {
        let stoney = [
            (0.8, 0.0186, 0.865),
            (0.85, 0.0228, 1.046),
            (0.9, 0.0366, 0.852),
            (0.95, 0.0673, 0.546),
            (1.0, 0.1102, 0.492),
            (1.1, 0.1580, 0.222),
            (1.2, 0.1378, 0.007),
            (1.5, 0.1136, -0.004),
            (1.8, 0.1044, -0.031),
            (1.937, 0.1022, -0.049),
        ];
        for (m, measured, error) in stoney {
            let hpr = cone_pressure_drag_coefficient(3.0, m).unwrap();
            let got = hpr / measured - 1.0;
            assert!(
                (got - error).abs() < 0.001,
                "Mach {m}: {got:+.4}, recorded {error:+.3}"
            );
        }
    }

    /// Code review: eq. 3.87's `a = Δ/M_Lᵇ` overflowed where `Δ` is small and `b` huge, and gave
    /// NaN below `M_L`. An x^0.868229375 nose at 3:1 with its own joint angle has `Δ` near 0; the
    /// curve now stays finite and between the value at rest and `C_T(M_L)` below `M_L`.
    #[test]
    fn eq_3_87_stays_finite_when_the_rise_is_tiny() {
        for n in [0.868229375, 0.8675, 0.869, 0.8695] {
            let joint = (n / 6.0f64).atan();
            let curve =
                PressureDragCurve::new(NoseShape::PowerSeries { exponent: n }, 3.0, joint).unwrap();
            let rest = curve.rest_coefficient();
            let at_l = curve.coefficient(curve.transonic_lower_bound()).unwrap();
            for m in [0.0, 0.1, 0.3, 0.5, 0.79, 0.8, 1.0, 1.1, 1.19, 1.5] {
                let c = curve.coefficient(m).unwrap();
                assert!(c.is_finite(), "n = {n}, Mach {m}: {c}");
                if m < curve.transonic_lower_bound() {
                    assert!(c >= rest.min(at_l) - 1e-15 && c <= rest.max(at_l) + 1e-15);
                }
            }
        }
        let tiny = subsonic_pressure_drag_coefficient(0.01, 0.01 + 1e-12, 1.0, 0.8, 0.5).unwrap();
        close(tiny, 0.01, 1e-9, "a rise of 1e-12");
    }

    /// Below fineness 1 a cone scales between a flat face and its fineness-1 closed form: at
    /// fineness 0.5 and Mach 1, 0.647 where `sin ε` would give 0.707.
    #[test]
    fn a_stubby_cone_takes_the_blend() {
        let c = cone_pressure_drag_coefficient(0.5, 1.0).unwrap();
        close(c, 0.647, 1e-3, "fineness 0.5 at Mach 1");
        // At rest the blend sits above eq. 3.86's 0.8 sin² ε = 0.400 (physics re-check).
        close(
            cone_pressure_drag_coefficient(0.5, 0.0).unwrap(),
            0.547,
            1e-3,
            "at rest",
        );
        assert!(
            c < std::f64::consts::FRAC_1_SQRT_2 - 0.05,
            "below sin ε = sin 45°"
        );
    }

    /// Physics review: a near-flat power series (x^0.05) has almost nothing at rest by eq. 3.86,
    /// which leaves bluntness out (Niskanen p. 47), and nearly the flat face's drag at Mach 0.8.
    /// No `a Mᵇ` with `b > 1` joins them, so the curve rises as `Δ (M/M_L)²`, flat at rest.
    #[test]
    fn a_near_flat_nose_rises_from_rest_without_a_jump() {
        let n = 0.05;
        let curve = PressureDragCurve::new(
            NoseShape::PowerSeries { exponent: n },
            3.0,
            (n / 6.0).atan(),
        )
        .unwrap();
        let rest = curve.rest_coefficient();
        let at_08 = curve.coefficient(0.8).unwrap();
        for m in [0.01, 0.1, 0.3, 0.6] {
            let want = rest + (at_08 - rest) * (m / 0.8) * (m / 0.8);
            close(curve.coefficient(m).unwrap(), want, 1e-12, "quadratic");
        }
        assert!(curve.coefficient(0.01).unwrap() < 1e-3);
        close(
            at_08,
            0.7958,
            1e-3,
            "0.80 at Mach 0.8, near the flat face's 0.9947",
        );
    }

    proptest::proptest! {
        /// Every shape at any fineness and joint angle gives a finite, non-negative coefficient
        /// from rest to Mach 5, and nothing jumps at `M_L`.
        #[test]
        fn every_shape_is_finite_and_non_negative(
            which in 0usize..6,
            parameter in 0.0f64..=1.0,
            fineness in 0.0f64..12.0,
            joint in 0.0f64..=std::f64::consts::FRAC_PI_2,
            mach in 0.0f64..5.0,
        ) {
            let shape = match which {
                0 => NoseShape::Conical {},
                1 => NoseShape::Ogive { radius_ratio: 1.0 + 10.0 * parameter },
                2 => NoseShape::Elliptical {},
                3 => NoseShape::PowerSeries { exponent: 0.05 + 0.95 * parameter },
                4 => NoseShape::ParabolicSeries { parameter },
                _ => NoseShape::Haack { parameter: parameter / 3.0 },
            };
            let curve = PressureDragCurve::new(shape, fineness, joint).unwrap();
            let c = curve.coefficient(mach).unwrap();
            proptest::prop_assert!(c.is_finite() && c >= 0.0, "{c}");
            let m_l = curve.transonic_lower_bound();
            // An ellipsoid's own curve joins at Mach 0.8 and 1.2 instead (ADR-173).
            let joins: &[f64] = if which == 2 { &[0.8, 1.2] } else { &[m_l] };
            for &join in joins {
                let below = curve.coefficient(join * (1.0 - 1e-12)).unwrap();
                let at = curve.coefficient(join).unwrap();
                proptest::prop_assert!((below - at).abs() <= 1e-9 * (1.0 + at), "{below} {at}");
            }
        }

        /// Physics review: the drag is continuous in the shape's parameter, across the measured
        /// shapes where the interpolation changes its ends (x^¼, x^½, x^¾; the ½ and ¾
        /// parabolas), at every Mach number.
        #[test]
        fn continuous_in_the_shape_parameter(
            which in 0usize..3,
            knot in 0usize..3,
            fineness in 0.5f64..8.0,
            mach in 0.0f64..5.0,
        ) {
            let shape = |p: f64| match which {
                0 => NoseShape::PowerSeries { exponent: p },
                1 => NoseShape::ParabolicSeries { parameter: p },
                _ => NoseShape::Haack { parameter: p / 3.0 },
            };
            let p = [0.25, 0.5, 0.75][knot];
            let at = |p: f64| {
                PressureDragCurve::new(shape(p), fineness, 0.0)
                    .unwrap()
                    .coefficient(mach)
                    .unwrap()
            };
            // Eq. B.9 raises the fineness-3 value to `log₄(f + 1)`, below 1 under fineness 3, so
            // the drag is continuous but steep where that value is near 0: the gap across the knot
            // shrinks with the step, and is small at a step of 1e-12 (a jump, like the 0.05 the
            // review found at n = ½, would not shrink).
            let gap = |step: f64| (at(p - step) - at(p + step)).abs();
            let (wide, narrow) = (gap(1e-6), gap(1e-12));
            // From fineness 1 the exponent is at least ½, and the gap at 1e-12 at most about 1e-6.
            let bound = if fineness >= 1.0 { 1e-4 } else { 0.01 };
            proptest::prop_assert!(
                narrow <= wide + 1e-12 && narrow <= bound,
                "{shape:?} at Mach {mach}: gaps {wide} and {narrow}",
                shape = shape(p)
            );
        }
    }
}
