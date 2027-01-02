//! Pressure drag of a step in radius, and of a slope steep enough to be one.
//!
//! The air next to the skin is slowed by friction, in a turbulent boundary layer about 10 to 20 mm
//! thick a meter behind a rocket's tip. A switch band standing 0.5 mm proud, or one tube a few
//! tenths of a millimeter wider than the next, sits deep inside that slow air. Even a step taller
//! than the layer separates the flow ahead of it, and never meets the free stream as a flat face
//! does.
//!
//! **The measured law.** Gaudet and Winter (RAE TM Aero 1538, 1973, eq. 1 and its table, pp. 8–9)
//! weighed steps 1.27 to 3.81 mm tall, up to 5% of the layer, on balances in a tunnel's wall from
//! Mach 0.2 to 2.8. The drag on the step's own frontal area, over the local skin-friction
//! coefficient `c_f`, is a straight line in the logarithm of the step's height in wall units:
//!
//! ```text
//! C_D/c_f = C log₁₀ h⁺ + D,   h⁺ = h u_τ/ν   (u_τ and ν at the wall)
//! ```
//!
//! | Mach | forward `C`, `D` | rearward `C`, `D` |
//! |---|---|---|
//! | 0.2 | 60, −80 | 16, −6 |
//! | 0.8 | 60, −70 | 20, −13 |
//! | 1.4 | 80, −65 | 48, −18 |
//! | 2.2 | 80, −65 | 50, −30 |
//! | 2.8 | 80, −65 | 35, −12 |
//!
//! HPR Sim interpolates `C` and `D` linearly in Mach number and holds the ends. The report
//! measured nothing between Mach 0.8 and 1.4. Pallister's later tunnel tests did, and their rise comes
//! sooner than this straight line's: most of it by Mach 1.2 (`docs/research/transonic-excrescence-drag.md`,
//! §2). So a thin step reads low from about Mach 1.05 to 1.3. Where the line falls below nothing, at an `h⁺` of 2 to 22 by Mach number
//! and facing, the step drags nothing beyond the skin friction already counted. That zero is HPR
//! Sim's choice: the report expects the line to bend there, with no height below which a step is free
//! (p. 6).
//!
//! **One law at every height,** never more than the rule for a step clear of any layer: a flat
//! face's drag facing the flow ([`crate::nose_drag::PressureDragCurve::step`]) and the base drag
//! facing back ([`crate::drag::base_drag_coefficient`]). The report cites fences whose front face's
//! drag keeps rising with the same logarithm past the layer's whole thickness, about 50% above its
//! own steps (p. 6). The checks beyond 5% of the layer:
//!
//! - The pressure ahead of a step up several layers tall (NASA TR R-100, 1961, p. 11, Fig. 4), "essentially
//!   two-dimensional", collected there from other tests as an estimate of the step's: 0.41 to Mach 1,
//!   0.39 at 1.5, 0.36 at 2, 0.26 at 3. The law at three times the layer reads 2% under to 24% over
//!   them (the test `a_step_several_layers_tall`).
//! - Hopko's 5-inch (127 mm) rocket models, each flown with four laps 1.63 mm tall, 10% to 25% of
//!   the layer (NACA RM L52F09, 1952, Figs. 1 and 7). Facing forward they measured 0.41, 0.31 and 0.25 on
//!   the laps' own area at Mach 1.25, 1.55 and 2.0, and the law gives 0.30, 0.31 and 0.27. Facing back,
//!   0.23, 0.17 and 0.10 against 0.20, 0.16 and 0.13. The reading is good to about 0.03 (the test
//!   `hopkos_flown_laps`).
//!
//! Facing back faster than sound, the law itself passes the base rule from 2.5% to 7% of the layer
//! past Mach 1.4, so the cap reads up to 15% under it at 5% of the layer, the measured heights' top,
//! and more above.
//!
//! **A step behind a thin stem** is not a step in a wall, and up to Mach 1.2 it keeps the flat
//! face's drag. NASA TR R-100's configurations 113 and 114 (p. 126) are one flat face flown bare and
//! behind a cone-tipped stem 2.25 diameters long, 7/32 of its diameter wide where they meet. From Mach 0.6 to 1.2
//! the stem changes the drag by −0.06 to +0.22 on the base area. Faster, the stem's wake does shield
//! the face: at Mach 1.8 a stem of three diameters or more brings 1.4 down to 0.4 (Hoerner 1965,
//! p. 16-40, Fig. 57), where the law gives 0.53 to 0.58. So up to Mach 1.2 the flat face's drag comes
//! back in a straight line as the radius ahead falls from half the step's outer radius to 7/32 of it,
//! and that return fades out from Mach 1.2 to 1.6. The two lines are HPR Sim's choice.
//!
//! **A step down near the tail** is part base. The law was weighed on steps with a long wall behind
//! them, where the flow comes back to the skin. Nash, Quincey and Callinan (ARC R&M 3427, 1963, Fig. 33) measured how
//! far back: 6 step heights at Mach 0.4, 8 at 0.8, 11.4 at 0.975 and 4.2 at 1.1
//! ([`reattachment_heights`]). Behind a shorter stub, such as the end of a motor tube, the ring is open to the
//! wake. So its drag goes from the base's with no tube, in a straight line, to the law's at twice that length
//! ([`open_share`]). Twice is HPR Sim's choice, toward more drag behind a flat tail: from Mach 0.4 to 0.9 it keeps the
//! share above what the report's plates behind a blunt base left (Fig. 36; the test
//! `a_short_stub_keeps_more_of_the_base_than_a_measured_plate`). From just below Mach 1 to 1.1 most of the plates left more
//! than it keeps, so there it may read low. Behind a boattail the open share takes the boattail's relief. Where that leaves less than the law
//! gives, as behind one that narrows by much, the 2 leans toward less drag and a higher apogee (the test `behind_a_boattail_the_longer_share_is_the_lower_drag`).
//!
//! **A slope up** never drags more than a step as tall: the shoulder's own drag clear of the layer or
//! the law, whichever is less. Gaudet and Winter's chamfers (Fig. 8) kept 0.3 to 0.6 of the square
//! step's drag at 45° below Mach 1 and 0.8 to 0.9 past Mach 1.4, so a steep one still reads high
//! below Mach 1. **A slope down** takes part of a step's relief to a fineness ratio of ½ and none past
//! it.
//!
//! **The layer** is a smooth flat plate's from the body's front, as the law's own is:
//! `c_f = 0.036 Re_x^(−1/6)` (Hoerner, *Fluid-Dynamic Drag*, 1965, p. 2-5 eq. 28) falling with Mach
//! number at every speed as the buildup's own turbulent friction does past Mach 1 (Niskanen 2009 eq. 3.83), and the
//! wall at the temperature it takes with no heat crossing it, `T_w/T = 1 + 0.178 M²`.
//!
//! See [the guide](https://hpr.fusionspace.co/physics/aero.html#steps-in-radius) and
//! [ADR-490][adr-490], the decision on supersonic noses, thin steps and airfoil fins.
//!
//! ```
//! use hpr_aero::step_drag::{StepFacing, step_drag_factor};
//!
//! // A band 0.5 mm proud, 1 m behind the tip at 100 m/s near sea level (6.7 million per meter):
//! // 0.14 of the flat face's drag.
//! let factor = step_drag_factor(StepFacing::Forward, 0.5e-3, 1.0, 6.7e6, 0.3, 0.87)?;
//! assert!((factor - 0.14).abs() < 0.005);
//! # Ok::<(), hpr_aero::AeroError>(())
//! ```
//!
//! [adr-490]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0490-supersonic-drag-of-pointed-noses-thin-steps-and-airfoil-fins.md

use serde::{Deserialize, Serialize};

use crate::drag::check_mach_any;
use crate::error::{AeroError, check_dimension};

/// Which way a step in radius faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepFacing {
    /// Up in radius going aft: its face meets the flow.
    Forward,
    /// Down in radius going aft: its face looks at the tail.
    Rearward,
}

/// Gaudet and Winter's Mach numbers (RAE TM Aero 1538, p. 9).
const MACHS: [f64; 5] = [0.2, 0.8, 1.4, 2.2, 2.8];
/// Their `(C, D)` for a forward-facing step at each.
const FORWARD: [(f64, f64); 5] = [
    (60.0, -80.0),
    (60.0, -70.0),
    (80.0, -65.0),
    (80.0, -65.0),
    (80.0, -65.0),
];
/// Their `(C, D)` for a rearward-facing step at each.
const REARWARD: [(f64, f64); 5] = [
    (16.0, -6.0),
    (20.0, -13.0),
    (48.0, -18.0),
    (50.0, -30.0),
    (35.0, -12.0),
];

/// Gaudet and Winter's drag coefficient on the step's frontal area, from its height, the local
/// friction and the wall's state; 0 where their line falls below it.
fn wall_law(
    facing: StepFacing,
    height_m: f64,
    station_m: f64,
    reynolds_per_m: f64,
    mach: f64,
) -> f64 {
    let m2 = mach * mach;
    let friction =
        0.036 * (reynolds_per_m * station_m).powf(-1.0 / 6.0) / (1.0 + 0.15 * m2).powf(0.58);
    // At the wall the air is warmer by the recovery temperature, so thinner and more viscous:
    // u_τ = V √(c_f/2 · T_w/T) and ν_w = ν (T_w/T)^1.76.
    let wall_temperature_ratio = 1.0 + 0.178 * m2;
    let height_plus =
        height_m * reynolds_per_m * (0.5 * friction).sqrt() * wall_temperature_ratio.powf(-1.26);
    let table = match facing {
        StepFacing::Forward => &FORWARD,
        StepFacing::Rearward => &REARWARD,
    };
    let i = MACHS.partition_point(|&m| m <= mach).clamp(1, 4);
    let t = ((mach - MACHS[i - 1]) / (MACHS[i] - MACHS[i - 1])).clamp(0.0, 1.0);
    let c = table[i - 1].0 + t * (table[i].0 - table[i - 1].0);
    let d = table[i - 1].1 + t * (table[i].1 - table[i - 1].1);
    (friction * (c * height_plus.log10() + d)).max(0.0)
}

/// A step's pressure drag over the drag `tall` the same step would have standing clear of the
/// boundary layer, from 0 to 1: Gaudet and Winter's law at any height, never more than `tall` (the
/// module docs).
///
/// `station_m` is the step's distance behind the body's front and `reynolds_per_m` the free
/// stream's `V/ν`. At a station of 0 there is no layer, and the factor is 1; standing still, nothing
/// moves the layer and the factor is 0.
///
/// # Errors
///
/// [`AeroError::Domain`] for a negative or non-finite height, station, Reynolds number, Mach number
/// or `tall`.
pub fn step_drag_factor(
    facing: StepFacing,
    height_m: f64,
    station_m: f64,
    reynolds_per_m: f64,
    mach: f64,
    tall: f64,
) -> Result<f64, AeroError> {
    check_dimension("step height", height_m, true)?;
    check_dimension("step station", station_m, true)?;
    check_dimension("Reynolds number per meter", reynolds_per_m, true)?;
    check_dimension("tall step's drag coefficient", tall, true)?;
    check_mach_any(mach)?;
    if station_m == 0.0 || tall == 0.0 {
        return Ok(1.0);
    }
    if height_m == 0.0 || reynolds_per_m == 0.0 {
        return Ok(0.0);
    }
    Ok(wall_law(facing, height_m, station_m, reynolds_per_m, mach).min(tall) / tall)
}

/// How much of a step a slope down of fineness ratio `l/(change in diameter)` still is: all of one
/// with no length, falling in a straight line to none at a fineness ratio of ½, a 45° slope.
///
/// It keeps a boattail continuous with the step it becomes as its length goes to zero, and leaves
/// the boattail rules, which know no layer, alone from 45° down. That is HPR Sim's choice, and it
/// leans high: Gaudet and Winter's 45° chamfer facing back drags about what the square step does
/// (Fig. 10).
pub(crate) fn step_likeness(fineness_ratio: f64) -> f64 {
    (1.0 - 2.0 * fineness_ratio).clamp(0.0, 1.0)
}

/// The least radius ahead of a step, over the step's outer radius, from which it is a step in a
/// wall: as tall as the radius ahead of it. HPR Sim's choice.
const STEP_RADIUS_RATIO: f64 = 0.5;
/// The stem ahead of NASA TR R-100's configuration 114 (p. 126), over the face's radius.
const STEM_RADIUS_RATIO: f64 = 7.0 / 32.0;
/// The Mach numbers between which a thin stem's wake comes to shield the face behind it: the end of
/// TR R-100's measurements and the start of Hoerner's Fig. 57 (1965, p. 16-40).
const STEM_SHIELDS_MACHS: (f64, f64) = (1.2, 1.6);

/// How much of a flat face a step up still is behind a stem of `radius_ratio`, the radius ahead over
/// the step's outer radius: none from ½ up or from Mach 1.6, all of one at 7/32 to Mach 1.2, and
/// straight lines between (the module docs).
fn flat_face_share(radius_ratio: f64, mach: f64) -> f64 {
    let thin = (STEP_RADIUS_RATIO - radius_ratio) / (STEP_RADIUS_RATIO - STEM_RADIUS_RATIO);
    let (from, to) = STEM_SHIELDS_MACHS;
    thin.clamp(0.0, 1.0) * ((to - mach) / (to - from)).clamp(0.0, 1.0)
}

/// How far behind a rearward step the flow comes back to the wall, in step heights, against Mach number:
/// Nash, Quincey and Callinan's oil-flow points on a two-dimensional step (ARC R&M 3427, 1963,
/// Fig. 33, p. 52), read to about 0.1, with the two points at Mach 0.4 and at 1.1 averaged.
const REATTACHMENT: [(f64, f64); 12] = [
    (0.4, 6.0),
    (0.6, 6.5),
    (0.7, 7.0),
    (0.8, 8.0),
    (0.9, 9.7),
    (0.925, 10.7),
    (0.95, 11.2),
    (0.975, 11.4),
    (1.0, 8.6),
    (1.025, 6.0),
    (1.05, 4.8),
    (1.1, 4.2),
];

/// The most of the curve's reattachment lengths, over the step's height.
const LONGEST_REATTACHMENT: f64 = 11.4;

/// The least of them, at Mach 1.1.
const SHORTEST_REATTACHMENT: f64 = 4.2;

/// How many reattachment lengths of wall a step down needs behind it to be a step in a wall and no
/// part of the base ([`open_share`]): HPR Sim's choice, toward more drag behind a flat tail.
const WALL_REATTACHMENTS: f64 = 2.0;

/// The distance behind a rearward step at which the flow comes back to the wall, over the step's
/// height: Nash, Quincey and Callinan's points (ARC R&M 3427, 1963, Fig. 33) joined by straight lines and held at
/// the ends.
///
/// It is two-dimensional. Around a body the flow comes back sooner: 3.5 to 4.0 step heights from Mach 0.48 to 0.79
/// behind a step on a cylinder (Saile, Kühl and Gülhan 2019, in
/// `docs/research/brake-wake-finite-width-decay.md` §5). So a ring counted by this length reads as
/// base for longer.
///
/// # Errors
///
/// [`AeroError::Domain`] for a negative or non-finite Mach number.
pub fn reattachment_heights(mach: f64) -> Result<f64, AeroError> {
    check_mach_any(mach)?;
    let i = REATTACHMENT
        .partition_point(|&(m, _)| m <= mach)
        .clamp(1, REATTACHMENT.len() - 1);
    let ((m0, l0), (m1, l1)) = (REATTACHMENT[i - 1], REATTACHMENT[i]);
    Ok(l0 + ((mach - m0) / (m1 - m0)).clamp(0.0, 1.0) * (l1 - l0))
}

/// The heights of wall behind a step at which its ring may be part base no longer at the Mach number where the
/// flow comes back soonest, 1.1.
pub(crate) const SOONEST_CLOSED_HEIGHTS: f64 = WALL_REATTACHMENTS * SHORTEST_REATTACHMENT;

/// How much of a step down's ring is still part of the body's base, with `wall_heights` of body behind
/// it, its length over the step's height: all of it with none, falling in a straight line to nothing at twice
/// [`reattachment_heights`] (the module docs).
///
/// # Errors
///
/// [`AeroError::Domain`] for a negative or non-finite number of heights or Mach number.
pub fn open_share(wall_heights: f64, mach: f64) -> Result<f64, AeroError> {
    check_dimension("step heights of body behind the step", wall_heights, true)?;
    let closed = WALL_REATTACHMENTS * reattachment_heights(mach)?;
    Ok((1.0 - wall_heights / closed).max(0.0))
}

/// Whether a step down with `wall_heights` behind it is part base at any Mach number ([`open_share`]).
pub(crate) fn may_be_open(wall_heights: f64) -> bool {
    wall_heights < WALL_REATTACHMENTS * LONGEST_REATTACHMENT
}

/// The heights of wall that `length_m` of a straight part adds behind a corner of radius `corner_m`, its own
/// radius going from `radii_m.0` to `radii_m.1`: `∫ dx/(corner − r)`, each bit of length over how deep it lies below
/// the corner. No end of them where the part reaches the corner's radius: the flow is back on it.
///
/// So behind two drops in a row the wall counts against the whole drop, and a hairline one ahead of
/// a tall one closes at once and leaves the tall one alone.
pub(crate) fn wall_heights(corner_m: f64, radii_m: (f64, f64), length_m: f64) -> f64 {
    let (fore, aft) = (corner_m - radii_m.0, corner_m - radii_m.1);
    if fore <= 0.0 || aft <= 0.0 {
        return f64::INFINITY;
    }
    let change = aft / fore - 1.0;
    let mean = if change == 0.0 {
        1.0
    } else {
        change.ln_1p() / change
    };
    length_m / fore * mean
}

/// A change in radius on a body, and where it stands in the body's boundary layer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LayerStep {
    /// Which way it faces.
    pub facing: StepFacing,
    /// Its change in radius, m.
    pub height_m: f64,
    /// The body's radius at its fore end, m.
    pub fore_radius_m: f64,
    /// Its fore end's distance behind the body's front, m.
    pub station_m: f64,
    /// Its length over its change in diameter: 0 for a step, which has no length.
    pub fineness_ratio: f64,
}

impl LayerStep {
    /// What the boundary layer leaves of its pressure drag, `tall` clear of the layer:
    /// [`step_drag_factor`]'s share, less for a slope down by how much of a step it is
    /// ([`step_likeness`]) and for a step up behind a thin stem by how much of a flat face it is
    /// ([`flat_face_share`]). Of a step down, the share `open.0` near the tail is base instead, and
    /// drags `open.1` of `tall` ([`open_share`]); `(0, 1)` for a step with a wall behind it.
    pub(crate) fn factor(
        &self,
        reynolds_per_m: f64,
        mach: f64,
        tall: f64,
        open: (f64, f64),
    ) -> Result<f64, AeroError> {
        let relief = match self.facing {
            StepFacing::Forward => {
                1.0 - flat_face_share(
                    self.fore_radius_m / (self.fore_radius_m + self.height_m),
                    mach,
                )
            }
            StepFacing::Rearward => step_likeness(self.fineness_ratio),
        };
        if relief == 0.0 {
            return Ok(1.0);
        }
        let step = step_drag_factor(
            self.facing,
            self.height_m,
            self.station_m,
            reynolds_per_m,
            mach,
            tall,
        )?;
        let step = match self.facing {
            StepFacing::Forward => step,
            StepFacing::Rearward => open.0 * open.1 + (1.0 - open.0) * step,
        };
        Ok(1.0 - relief * (1.0 - step))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drag::{base_drag_coefficient, stagnation_drag_coefficient};

    /// Sea-level air: speed of sound and kinematic viscosity (1976 standard atmosphere).
    fn per_m(mach: f64) -> f64 {
        mach * 340.294 / 1.4607e-5
    }

    /// The thickness of a turbulent boundary layer `station_m` behind a body's front, in meters:
    /// `0.154 x Re_x^(−1/7)` (Hoerner 1965 p. 2-3 eq. 9), at `reynolds_per_m = V/ν`. About 16 mm a
    /// meter back at 100 m/s.
    fn boundary_layer_thickness_m(station_m: f64, reynolds_per_m: f64) -> f64 {
        0.154 * station_m * (station_m * reynolds_per_m).powf(-1.0 / 7.0)
    }

    fn drag(facing: StepFacing, h: f64, x: f64, mach: f64) -> f64 {
        let tall = match facing {
            StepFacing::Forward => stagnation_drag_coefficient(mach).unwrap(),
            StepFacing::Rearward => base_drag_coefficient(mach).unwrap(),
        };
        tall * step_drag_factor(facing, h, x, per_m(mach), mach, tall).unwrap()
    }

    /// Issue #864's own case, a step up of 0.5 mm a meter behind the tip: between Hoerner's outer
    /// law, `0.30 (h/δ)^⅓` on free-stream pressure (his 0.75 times his step's 0.40; 1965 pp. 5-6 and
    /// 5-7), and 1.65 times it, and far below the flat face's drag.
    #[test]
    fn a_half_millimeter_step_drags_by_the_measured_laws() {
        for (mach, want) in [(0.3, 0.122), (0.8, 0.158)] {
            let got = drag(StepFacing::Forward, 0.5e-3, 1.0, mach);
            assert!((got - want).abs() < 0.001, "Mach {mach}: {got:.4}");
            let ratio = 0.5e-3 / boundary_layer_thickness_m(1.0, per_m(mach));
            let hoerner = 0.30 * ratio.cbrt();
            assert!(
                (hoerner..1.65 * hoerner).contains(&got),
                "{got} against {hoerner}"
            );
            assert!(got < 0.2 * stagnation_drag_coefficient(mach).unwrap());
        }
        // Facing back, Hoerner's 0.18 (h/δ)^⅓ (p. 3-21): the two laws agree within 26%.
        let got = drag(StepFacing::Rearward, 0.5e-3, 1.0, 0.8);
        let hoerner = 0.18 * (0.5e-3 / boundary_layer_thickness_m(1.0, per_m(0.8))).cbrt();
        assert!(
            (got / hoerner - 1.0).abs() < 0.26,
            "{got} against {hoerner}"
        );
    }

    /// Worked by hand at Mach 1.4, where the table needs no interpolation: `x` = 1 m, 1 mm forward.
    #[test]
    fn the_wall_law_by_hand() {
        let re = per_m(1.4);
        let c_f = 0.036 * f64::powf(re, -1.0 / 6.0) / f64::powf(1.0 + 0.15 * 1.96, 0.58);
        let warm: f64 = 1.0 + 0.178 * 1.96;
        let h_plus = 1e-3 * re * (c_f / 2.0 * warm).sqrt() / warm.powf(1.76);
        let want = c_f * (80.0 * h_plus.log10() - 65.0);
        let got = wall_law(StepFacing::Forward, 1e-3, 1.0, re, 1.4);
        assert!((got / want - 1.0).abs() < 1e-12, "{got} against {want}");
    }

    /// A step up "several times the boundary-layer thickness" tall against the pressures Stoney
    /// gives for one (NASA TR R-100, p. 11 and Fig. 4), at three times the layer a meter back.
    #[test]
    fn a_step_several_layers_tall() {
        for (mach, stoney, error) in [
            (0.3, 0.41, 0.05),
            (0.8, 0.41, -0.02),
            (1.0, 0.41, 0.07),
            (1.5, 0.39, 0.24),
            (2.0, 0.36, 0.14),
            (2.5, 0.31, 0.12),
            (3.0, 0.26, 0.14),
        ] {
            let height = 3.0 * boundary_layer_thickness_m(1.0, per_m(mach));
            let got = drag(StepFacing::Forward, height, 1.0, mach) / stoney - 1.0;
            assert!((got - error).abs() < 0.015, "Mach {mach}: {got:+.3}");
        }
    }

    /// Hopko's flown laps, four 0.064 in (1.63 mm) tall at 18.5, 29.0, 39.5 and 50.22 in from the
    /// nose (Fig. 1), on their own area: facing forward, 26% low at Mach 1.25, inside the gap in the
    /// tunnel's Mach numbers, and within 6% past it; facing back, within 0.04.
    #[test]
    fn hopkos_flown_laps() {
        use StepFacing::{Forward, Rearward};
        for (facing, mach, measured, error) in [
            (Forward, 1.25, 0.41, -0.107),
            (Forward, 1.55, 0.31, -0.004),
            (Forward, 2.0, 0.25, 0.015),
            (Rearward, 1.25, 0.23, -0.035),
            (Rearward, 1.55, 0.17, -0.009),
            (Rearward, 2.0, 0.10, 0.025),
        ] {
            let laps = [18.5, 29.0, 39.5, 50.22]
                .map(|inches| drag(facing, 0.064 * 0.0254, inches * 0.0254, mach));
            let got = laps.iter().sum::<f64>() / 4.0 - measured;
            assert!(
                (got - error).abs() < 0.002,
                "{facing:?} at Mach {mach}: {got:+.4}"
            );
        }
    }

    /// Continuous in height through the layer's thickness and where the cap takes over, never
    /// falling as the step grows, from nothing in the sublayer to no more than the tall step's drag.
    #[test]
    fn a_step_grows_into_the_free_stream_without_a_jump() {
        for facing in [StepFacing::Forward, StepFacing::Rearward] {
            for mach in [0.1, 0.3, 0.8, 1.0, 1.4, 2.0, 2.8, 4.5] {
                let delta = boundary_layer_thickness_m(1.0, per_m(mach));
                let tall = match facing {
                    StepFacing::Forward => stagnation_drag_coefficient(mach).unwrap(),
                    StepFacing::Rearward => base_drag_coefficient(mach).unwrap(),
                };
                let at =
                    |h: f64| step_drag_factor(facing, h, 1.0, per_m(mach), mach, tall).unwrap();
                assert_eq!(at(0.0), 0.0);
                let jump = at(delta * (1.0 + 1e-9)) - at(delta * (1.0 - 1e-9));
                assert!(jump.abs() < 1e-7, "{facing:?} at Mach {mach}: {jump:e}");
                // Each height 0.1% over the last, from 1 µm to 100 km.
                let mut last = 0.0;
                for i in 0..=25_500 {
                    let now = at(1e-6 * 1.001_f64.powi(i));
                    assert!(
                        (last..=1.0).contains(&now) && now - last < 1e-3,
                        "{facing:?} at Mach {mach}: {last} to {now}"
                    );
                    last = now;
                }
                // The base rule caps a step down at every Mach number; past Mach 1.4 the flat face's
                // rule lies above any step up this side of 100 km.
                assert_eq!(
                    last == 1.0,
                    facing == StepFacing::Rearward || mach <= 1.4,
                    "{facing:?} at Mach {mach}: {last}"
                );
            }
        }
        // No layer at the front.
        assert_eq!(
            step_drag_factor(StepFacing::Forward, 1e-3, 0.0, 1e6, 0.3, 0.87).unwrap(),
            1.0
        );
        assert!(step_drag_factor(StepFacing::Forward, -1e-3, 1.0, 1e6, 0.3, 0.87).is_err());
        assert!(step_drag_factor(StepFacing::Forward, 1e-3, 1.0, f64::NAN, 0.3, 0.87).is_err());
    }

    /// A slope up drags what it does clear of the layer or what a step as tall does, whichever is
    /// less, so chamfering a band never costs drag; a slope down goes from a step's share at no
    /// length to its own whole drag at 45°.
    #[test]
    fn a_slope_never_drags_more_than_a_step_as_tall() {
        let slope = |facing, fineness_ratio| LayerStep {
            facing,
            height_m: 0.5e-3,
            fore_radius_m: 0.049,
            station_m: 1.0,
            fineness_ratio,
        };
        let re = per_m(0.3);
        let step = drag(StepFacing::Forward, 0.5e-3, 1.0, 0.3);
        // A 45° chamfer's own drag is 0.8 sin² 45° = 0.40 at rest; a gentle shoulder's 0.02.
        let chamfer = slope(StepFacing::Forward, 0.5)
            .factor(re, 0.3, 0.4, (0.0, 1.0))
            .unwrap();
        assert!((0.4 * chamfer / step - 1.0).abs() < 1e-12, "{chamfer}");
        let gentle = slope(StepFacing::Forward, 2.0)
            .factor(re, 0.3, 0.02, (0.0, 1.0))
            .unwrap();
        assert_eq!(gentle, 1.0);
        let down = |fineness| {
            slope(StepFacing::Rearward, fineness)
                .factor(re, 0.3, 0.13, (0.0, 1.0))
                .unwrap()
        };
        let bare = step_drag_factor(StepFacing::Rearward, 0.5e-3, 1.0, re, 0.3, 0.13).unwrap();
        assert!(bare < 0.6, "{bare}");
        assert_eq!((down(0.0), down(0.5), down(3.0)), (bare, 1.0, 1.0));
        assert!((down(0.25) - 0.5 * (1.0 + bare)).abs() < 1e-12);
    }

    /// The reattachment length against Nash's Fig. 33, and what it makes of a stub: all base with
    /// none, half at one length, a step in a wall from two.
    #[test]
    fn a_ring_is_base_until_the_flow_comes_back_to_the_wall() {
        for (mach, heights) in [
            (0.0, 6.0),
            (0.4, 6.0),
            (0.5, 6.25),
            (0.8, 8.0),
            (0.975, 11.4),
            (1.1, 4.2),
            (3.0, 4.2),
        ] {
            let got = reattachment_heights(mach).unwrap();
            assert!((got - heights).abs() < 1e-12, "Mach {mach}: {got}");
            let share = |reattachments: f64| open_share(heights * reattachments, mach).unwrap();
            assert_eq!((share(0.0), share(2.0), share(5.0)), (1.0, 0.0, 0.0));
            assert!((share(1.0) - 0.5).abs() < 1e-12);
        }
        let longest = REATTACHMENT.iter().fold(0.0, |a: f64, (_, l)| a.max(*l));
        let shortest = REATTACHMENT.iter().fold(99.0, |a: f64, (_, l)| a.min(*l));
        assert_eq!(
            (longest, shortest),
            (LONGEST_REATTACHMENT, SHORTEST_REATTACHMENT)
        );
        assert!(may_be_open(0.0) && !may_be_open(22.8) && !may_be_open(f64::INFINITY));
        assert!(open_share(-1.0, 0.5).is_err() && open_share(f64::NAN, 0.5).is_err());
        assert!(reattachment_heights(-0.1).is_err());
    }

    /// The wall behind a corner, in heights: a tube's length over its depth, a cone's integral by hand
    /// (`ln 2` from half the corner's radius down to none), the same whole or in parts, and no end of it where
    /// the body comes back up to the corner.
    #[test]
    fn a_wall_counts_by_its_depth_below_the_corner() {
        let tube = wall_heights(0.05, (0.03, 0.03), 0.04);
        assert!((tube - 2.0).abs() < 1e-12, "{tube}");
        let cone = wall_heights(1.0, (0.5, 0.0), 0.5);
        assert!((cone - 2.0_f64.ln()).abs() < 1e-12, "{cone}");
        let parts = wall_heights(1.0, (0.5, 0.2), 0.3) + wall_heights(1.0, (0.2, 0.0), 0.2);
        assert!((parts - cone).abs() < 1e-12, "{parts}");
        let near = wall_heights(1.0, (0.5, 0.5 + 1e-12), 0.5);
        assert!((near - 1.0).abs() < 1e-9, "{near}");
        for radii in [(0.5, 1.0), (1.0, 0.5), (1.2, 1.2)] {
            assert_eq!(wall_heights(1.0, radii, 0.0), f64::INFINITY);
        }
    }

    /// The side it errs on. Nash, Quincey and Callinan put plates of 1, 2, 4 and 6 step heights behind a blunt base
    /// (Fig. 36, read to about 0.02 in C_p): each took the base's suction down toward the step's
    /// with a long wall. From Mach 0.4 to 0.9 the share HPR Sim keeps is more than any plate left, so the drag errs
    /// high and the apogee low. A straight line to one reattachment length, not two, would read under some.
    /// At Mach 1 it turns: three plates left more than it keeps, two of them more suction than the bare base, so there the
    /// drag may read low.
    #[test]
    fn a_short_stub_keeps_more_of_the_base_than_a_measured_plate() {
        // Mach number, −C_p of the bare base and of the step, then with each plate.
        let figure = [
            (0.4, 0.62, 0.19, [0.48, 0.33, 0.34, 0.26]),
            (0.6, 0.66, 0.21, [0.50, 0.37, 0.375, 0.295]),
            (0.8, 0.75, 0.23, [0.54, 0.43, 0.44, 0.34]),
            (0.9, 0.72, 0.25, [0.62, 0.50, 0.535, 0.42]),
            (1.0, 0.78, 0.505, [0.80, 0.87, 0.73, 0.66]),
        ];
        let mut under_one = 0;
        for (mach, bare, step, plates) in figure {
            let mut over = 0;
            for (heights, plate) in [1.0, 2.0, 4.0, 6.0].into_iter().zip(plates) {
                let left = (plate - step) / (bare - step);
                let kept = open_share(heights, mach).unwrap();
                over += usize::from(kept > left);
                let once = 1.0 - heights / reattachment_heights(mach).unwrap();
                under_one += usize::from(mach < 1.0 && once < left);
            }
            assert_eq!(over, if mach < 1.0 { 4 } else { 1 }, "Mach {mach}");
        }
        assert!(under_one >= 3, "{under_one}");
    }

    /// A flat face behind a thin stem keeps its whole drag to Mach 1.2, as NASA TR R-100's
    /// configurations 113 and 114 did (p. 126), and takes the law from Mach 1.6, near the 0.4 that
    /// Hoerner's Fig. 57 (p. 16-40) gives a 1.5 in (38 mm) face behind a long stem at Mach 1.8. A step no taller
    /// than the radius ahead of it takes the law at every speed.
    #[test]
    fn a_step_behind_a_thin_stem_keeps_a_flat_faces_drag_to_mach_1_2() {
        let drag_behind = |ratio: f64, outer_m: f64, station_m: f64, mach: f64| {
            let tall = stagnation_drag_coefficient(mach).unwrap();
            let step = LayerStep {
                facing: StepFacing::Forward,
                height_m: outer_m * (1.0 - ratio),
                fore_radius_m: outer_m * ratio,
                station_m,
                fineness_ratio: 0.0,
            };
            tall * step.factor(per_m(mach), mach, tall, (0.0, 1.0)).unwrap()
        };
        // Configuration 114 against 113: the difference the stem makes, on the base area (1.2
        // face diameters across), put on the face less the stem.
        let ring = 1.0 - STEM_RADIUS_RATIO * STEM_RADIUS_RATIO;
        for (mach, stem_adds) in [
            (0.6, -0.06),
            (0.7, -0.05),
            (0.9, 0.19),
            (0.95, 0.22),
            (1.1, 0.11),
        ] {
            let face = stagnation_drag_coefficient(mach).unwrap();
            let measured = (face + stem_adds * 1.44) / ring;
            let got = drag_behind(STEM_RADIUS_RATIO, 0.0127, 0.0572, mach);
            assert!((got - face).abs() < 1e-12, "Mach {mach}: {got}");
            let miss = got / measured - 1.0;
            assert!((-0.28..0.06).contains(&miss), "Mach {mach}: {miss:+.3}");
        }
        for diameters in [3.0, 4.0, 5.0] {
            let got = drag_behind(0.2, 0.01905, diameters * 0.0381, 1.8);
            assert!((0.4..0.6).contains(&got), "{got}");
        }
        let law = drag(StepFacing::Forward, 0.02, 1.0, 0.8);
        assert!((drag_behind(0.6, 0.05, 1.0, 0.8) - law).abs() < 1e-12);
        // A 29 mm tube into a 98 mm one, between the two.
        let mixed = drag_behind(29.0 / 98.0, 0.049, 0.3, 0.3);
        assert!((0.70..0.85).contains(&mixed), "{mixed}");
    }
}
