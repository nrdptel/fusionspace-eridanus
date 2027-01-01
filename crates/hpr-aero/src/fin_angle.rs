//! A fin set's normal force at any angle of attack: the USAF DATCOM's curve for a wing of low
//! aspect ratio, from 0° to 90°, through its stall, on a body.
//!
//! Barrowman's slope ([`crate::fins`]) holds near zero angle. As the angle grows a low-aspect-ratio
//! fin first lifts more than the slope says, because vortices form along its side edges, and then
//! stalls. The model here is a factor `g(α, M)` on the fin set's `C_Nα sin α`: 1 at zero angle, so
//! no zero-angle slope, center of pressure or static margin changes, above 1 on the way up and
//! falling past the stall.
//!
//! **One pair of fins alone.** The two fins of a pair, joined at their roots, are a wing of aspect
//! ratio `A = 2s²/S` (`s` one fin's span, `S` one fin's area). DATCOM section 4.1.3.3 (USAF
//! Stability and Control DATCOM, revised 1978, AFWAL-TR-83-3048, "Straight-Tapered Wings") writes
//! its normal force, on its own area, as
//!
//! `C_N′ = C_Nα sin 2α/2 + C_Nαα sin² α` (eq. 4.1.3.3-a),
//!
//! with `C_Nα` its slope at zero angle and `C_Nαα` a coefficient that changes with the angle:
//!
//! - up to the angle of maximum lift `α_CLmax`, `C_Nαα = (C_Nαα)_ref + ΔC_Nαα`, where
//!   `(C_Nαα)_ref` makes `C_N′ = C_Lmax/cos α_CLmax` at `α_CLmax` (eqs. 4.1.3.3-c and -d) and
//!   `ΔC_Nαα` is read from Fig. 4.1.3.3-55a against `tan α/tan α_CLmax` and
//!   `J = 0.3 (C₁ + 1)(A/β) cos Λ_LE [(C₁ + 1)(C₂ + 1) − ((C₂ + 1) A tan Λ_LE/7)³]` (eq. 4.1.3.3-e);
//! - past it, `C_Nαα = (C_Nαα)_ref + [C_N(90°) − (C_Nαα)_ref](1 − tan α_CLmax/tan α) +
//!   β² D C_Nα/2.3` (eq. 4.1.3.3-f), with `C_N(90°)` = 1.2 and `D` from the same figure.
//!
//! `C_Lmax` and `α_CLmax` are section 4.1.3.4's Method 3 for low aspect ratios (Figs. 4.1.3.4-23a
//! to -25b), from the pair's aspect ratio, taper `λ`, leading-edge sweep `Λ_LE` and how blunt its
//! leading edge is ([`leading_edge_bluntness`]). The slope `C_Nα` is HPR Sim's own for the fin,
//! which is DATCOM's equation at Mach 0.
//!
//! That method is for a pair no longer than `(C₁ + 1) A cos Λ_LE` = 4: past it a wing's stall is
//! its section's. HPR Sim gives a longer pair the curve of the longest the method takes, with the
//! same taper and sweep ([`FinPair::charted_aspect_ratio`]).
//!
//! Its charts are for symmetric sections at chord Reynolds numbers of about 1 to 10 million. A
//! hobby fin just off the rail flies at 0.1 to 0.5 million, where a wing of ordinary aspect
//! ratio stalls earlier; how much earlier a fin this short does isn't modeled.
//!
//! **On a body.** The body speeds the crossflow past a fin, which HPR Sim's slope counts as
//! `K_T(B)`. At an angle the fin meets the air at an equivalent angle of attack,
//!
//! `tan α_eq = K_T(B) tan α |sin Λ|`,
//!
//! with `Λ` the angle between the fin and the crossing air: the crossing speed `V sin α |sin Λ|`
//! square to the fin, sped up by `K_T(B)`, over the speed `V cos α` along it. So a fin on a body
//! stalls at a smaller angle than the same fin alone. The method of an equivalent angle for a
//! missile's fins is M. J. Hemsch and J. N. Nielsen's (J. Spacecraft and Rockets 20(4), 1983),
//! known here from its abstract; this form follows from the geometry. The air the fin meets has the
//! dynamic pressure of the part of the flow square to its span, `cos² α + sin² α sin² Λ` of the
//! whole, which leaves out the body's speeding of it: HPR Sim's own choice. The fin's force acts
//! square to it; its part in the plane of the flow is `|sin Λ|` of it.
//!
//! **A set of fins** of three or more takes the mean of that over roll, so it keeps the same force
//! at any roll, as its slope has it. The sum over four fins at one roll differs from the mean by up
//! to a tenth of it below 8° and about a quarter below 15°. Past the stall it can be half of it
//! less with two fins square to the crossing air, and 60% more with all four at 45° to it. A set of
//! one or two fins takes the factor of a fin square to the crossing air, where it carries the most.
//!
//! **Where it stands.** DATCOM's curve is for Mach numbers to 0.6. HPR Sim reads its Mach 0.6
//! charts to Mach 0.8, then lets the factor fall linearly back to 1 at Mach 1.2: its own choices,
//! though NASA's six fins on a body side with the second. At Mach 1.2 `sin α` misses the four wider
//! ones by 15%, and the factor kept at its Mach 0.8 value by 25%. How the model compares with fins
//! and finned rockets in wind tunnels is in `docs/physics/aero.md` and
//! `validation/reports/large-angles.md`.
//!
//! **Left out.** The fins' center of pressure stays at the quarter chord, though it moves aft as
//! a fin stalls. A set's roll angle, the vortices the nose sheds onto the fins, and the lift the
//! fins carry over to the body past its small-angle share are not modeled either. Cant and roll
//! damping keep their small-angle slopes. The nose's vortices, a low Reynolds number, a longer fin
//! than the charts take and a square edge that acts blunter than a sharp one each leave a real fin
//! with less force than this, so the model errs to a center of pressure too far aft there.

use std::f64::consts::{FRAC_PI_2, PI};

use hpr_design::FinCrossSection;
use serde::{Deserialize, Serialize};

use crate::error::AeroError;
use crate::fins::{FinGeometry, SUPERSONIC_START_MACH, TRANSONIC_START_MACH};

/// What a fin set's normal force does past small angles of attack.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum FinsAtAngle {
    /// DATCOM's curve for the fins, through their stall ([`crate::fin_angle`]).
    #[default]
    Datcom,
    /// The small-angle slope times `sin α` at every angle, with no stall: HPR Sim's rule until
    /// [M1.14e](https://hpr.fusionspace.co/decisions-and-roadmap.html#m1-14e), kept to reproduce
    /// earlier results.
    SinAlpha,
}

/// Taper ratios of [`TAPER_C1`] and [`TAPER_C2`].
const TAPERS: [f64; 12] = [0.0, 0.1, 0.2, 0.25, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0];
/// DATCOM's taper factor `C₁` (Fig. 4.1.3.4-24b).
const TAPER_C1: [f64; 12] = [
    0.0, 0.235, 0.48, 0.5, 0.488, 0.42, 0.305, 0.206, 0.131, 0.071, 0.031, 0.005,
];
/// DATCOM's taper factor `C₂` (Fig. 4.1.3.4-24b).
const TAPER_C2: [f64; 12] = [
    0.0, 0.236, 0.525, 0.697, 0.9, 1.077, 1.05, 1.0, 0.943, 0.895, 0.867, 0.845,
];

/// The planform parameter `x = (C₁ + 1)(A/β) cos Λ_LE` of Figs. 4.1.3.4-23a and -25a.
const PLANFORM: [f64; 20] = [
    0.0, 0.1, 0.2, 0.3, 0.4, 0.6, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.6, 1.8, 2.0, 2.4, 2.8, 3.2,
    3.6,
];
/// The bluntness `Δy` of the curves of [`BASE_MAX_LIFT`] ([`leading_edge_bluntness`]); the last
/// holds for any blunter.
const BLUNTNESS: [f64; 6] = [0.0, 0.25, 0.5, 0.75, 1.0, 1.35];
/// The base maximum lift coefficient against [`PLANFORM`] for each of [`BLUNTNESS`] (Fig.
/// 4.1.3.4-23a). The figure stops drawing the two sharpest curves at `x` = 0.95 and 1.03; from there
/// HPR Sim lets their lead over the 0.5 curve fall to nothing at `x` = 1.4, a judgment, and
/// follows that curve, the sharpest drawn, past it. The 0.75 curve ends at 1.5 and the 1.35 curve
/// starts at 1.29: past the first HPR Sim takes the middle of its neighbors, and before the second the
/// curve the figure labels 1.0 or more. The curves start a little above `x` = 0, and the values there
/// carry them on. The figure is for a section thickest at or ahead of 35% of the chord; Fig. -23b, for
/// one thickest farther back, isn't used. The curves are held past `x` = 3.6, where they are nearly
/// level.
const BASE_MAX_LIFT: [[f64; 20]; 6] = [
    [
        0.9, 1.17, 1.375, 1.49, 1.567, 1.642, 1.647, 1.6015, 1.556, 1.454, 1.352, 1.26, 1.168,
        1.083, 1.019, 0.973, 0.915, 0.885, 0.858, 0.84,
    ],
    [
        0.77, 1.066, 1.275, 1.4, 1.477, 1.552, 1.562, 1.5325, 1.503, 1.416, 1.329, 1.2485, 1.168,
        1.083, 1.019, 0.973, 0.915, 0.885, 0.858, 0.84,
    ],
    [
        0.68, 0.985, 1.19, 1.306, 1.397, 1.467, 1.474, 1.437, 1.4, 1.337, 1.274, 1.221, 1.168,
        1.083, 1.019, 0.973, 0.915, 0.885, 0.858, 0.84,
    ],
    [
        0.61, 0.9, 1.1, 1.219, 1.3, 1.374, 1.388, 1.359, 1.33, 1.2785, 1.227, 1.1815, 1.136,
        1.0625, 1.0015, 0.9545, 0.8955, 0.864, 0.8405, 0.8255,
    ],
    [
        0.43, 0.82, 1.022, 1.125, 1.201, 1.292, 1.309, 1.2885, 1.268, 1.23, 1.192, 1.1525, 1.113,
        1.042, 0.984, 0.936, 0.876, 0.843, 0.823, 0.811,
    ],
    [
        0.43, 0.82, 1.022, 1.125, 1.201, 1.292, 1.309, 1.2885, 1.268, 1.23, 1.192, 1.143, 1.094,
        1.019, 0.96, 0.911, 0.852, 0.82, 0.802, 0.795,
    ],
];
/// The base angle of maximum lift, degrees, against [`PLANFORM`] (Fig. 4.1.3.4-25a).
const BASE_STALL_DEG: [f64; 20] = [
    35.0, 35.0, 35.0, 35.0, 35.0, 35.0, 35.0, 34.7, 34.0, 33.1, 32.1, 31.0, 30.0, 28.15, 26.6,
    25.3, 23.4, 22.2, 21.45, 21.1,
];

/// The largest `(C₁ + 1) A cos Λ_LE` DATCOM lets its method for low aspect ratios take, the far edge
/// of its borderline (section 4.1.3.4). Past it a wing's stall is its section's, by a method that
/// needs the section's own maximum lift.
const LONGEST_PLANFORM: f64 = 4.0;
/// The largest `(C₂ + 1) A tan Λ_LE` of [`LIFT_INCREMENT`] and [`STALL_INCREMENT_SWEPT`].
const MOST_SWEPT: f64 = 14.0;

/// The Mach numbers of [`LIFT_INCREMENT`] and [`STALL_INCREMENT_SWEPT`].
const CHART_MACHS: [f64; 3] = [0.2, 0.4, 0.6];
/// The increment of the maximum lift coefficient at `y = (C₂ + 1) A tan Λ_LE` = 0, 1 … 14, for each
/// of [`CHART_MACHS`] (Fig. 4.1.3.4-24a). The curves stop a little short of 14, and the values there
/// carry them on.
const LIFT_INCREMENT: [[f64; 15]; 3] = [
    [
        -0.108, -0.1, -0.077, -0.043, 0.0, 0.059, 0.119, 0.179, 0.238, 0.289, 0.334, 0.366, 0.355,
        0.307, 0.222,
    ],
    [
        -0.108, -0.1, -0.077, -0.043, 0.0, 0.055, 0.1, 0.153, 0.204, 0.253, 0.3, 0.328, 0.319,
        0.271, 0.193,
    ],
    [
        -0.108, -0.1, -0.077, -0.043, 0.0, 0.042, 0.082, 0.118, 0.153, 0.183, 0.211, 0.226, 0.204,
        0.154, 0.08,
    ],
];

/// The parameter `A cos Λ_LE [1 + (2λ)²]` of the curves of [`STALL_INCREMENT`].
const STALL_FAMILY: [f64; 10] = [0.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 30.0];
/// The increment of the angle of maximum lift, degrees, at `y` = 0, 0.5 … 4.5 for each of
/// [`STALL_FAMILY`] (Fig. 4.1.3.4-25b, left). The figure starts the curve of 30 past `y` = 0.5, and
/// the two values before that carry it on.
const STALL_INCREMENT: [[f64; 10]; 10] = [
    [9.95, 8.38, 6.87, 5.24, 3.87, 2.58, 1.47, 0.58, 0.08, 0.05],
    [8.7, 7.13, 5.47, 3.97, 2.52, 1.29, 0.35, -0.2, -0.5, 0.05],
    [7.5, 5.75, 4.0, 2.4, 1.05, -0.02, -0.65, -1.1, -0.75, 0.05],
    [
        5.4, 3.35, 1.47, -0.12, -1.37, -2.09, -2.37, -1.88, -0.75, 0.05,
    ],
    [
        3.15, 0.7, -1.42, -3.23, -4.25, -4.02, -2.95, -1.88, -0.75, 0.05,
    ],
    [
        0.4, -2.48, -4.68, -5.75, -5.18, -4.02, -2.95, -1.88, -0.75, 0.05,
    ],
    [
        -2.05, -4.87, -6.5, -6.1, -5.18, -4.02, -2.95, -1.88, -0.75, 0.05,
    ],
    [
        -3.2, -6.38, -7.0, -6.1, -5.18, -4.02, -2.95, -1.88, -0.75, 0.05,
    ],
    [
        -4.2, -6.93, -7.0, -6.1, -5.18, -4.02, -2.95, -1.88, -0.75, 0.05,
    ],
    [
        -8.0, -7.6, -7.0, -6.1, -5.18, -4.02, -2.95, -1.88, -0.75, 0.05,
    ],
];
/// `y` of [`STALL_INCREMENT_SWEPT`].
const SWEPT: [f64; 11] = [4.5, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0];
/// The increment of the angle of maximum lift, degrees, against [`SWEPT`] for each of
/// [`CHART_MACHS`] (Fig. 4.1.3.4-25b, right). The Mach 0.4 curve starts past `y` = 5, and its first
/// two values carry it back to the left figure's 4.5.
const STALL_INCREMENT_SWEPT: [[f64; 11]; 3] = [
    [
        0.05, 0.62, 1.45, 2.6, 3.97, 5.55, 7.3, 9.1, 11.0, 12.95, 14.95,
    ],
    [
        0.05, 0.3, 0.92, 1.9, 3.08, 4.55, 6.05, 7.65, 9.5, 11.4, 13.45,
    ],
    [0.05, 0.1, 0.33, 0.78, 1.35, 2.1, 3.08, 4.2, 5.5, 6.93, 8.45],
];

/// The `J` of each curve of [`RISE`].
const RISE_J: [f64; 12] = [
    -4.0, -2.0, -1.0, 0.0, 0.15, 0.25, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0,
];
/// `ΔC_Nαα` below the stall at `tan α/tan α_CLmax` = 0.2, 0.25 … 1.0 for each of [`RISE_J`]
/// (Fig. 4.1.3.3-55a, left), read at the tenths and at the corners where the curves of `J` 1.5 and
/// 2.5 leave their level stretch, and drawn straight between. The figure's curves start at 0.2,
/// and HPR Sim holds them below it; it draws three of them down to 0 at 1.0, and HPR Sim takes the
/// rest there too, as the coefficient's definition has it.
const RISE: [[f64; 17]; 12] = [
    [
        -1.01, -0.917, -0.824, -0.7425, -0.661, -0.5855, -0.51, -0.4485, -0.387, -0.333, -0.279,
        -0.2275, -0.176, -0.13, -0.084, -0.042, 0.0,
    ],
    [
        -0.419, -0.3795, -0.34, -0.3095, -0.279, -0.25, -0.221, -0.196, -0.171, -0.148, -0.125,
        -0.101, -0.077, -0.061, -0.045, -0.0225, 0.0,
    ],
    [
        -0.22, -0.1915, -0.163, -0.1435, -0.124, -0.107, -0.09, -0.074, -0.058, -0.0515, -0.045,
        -0.04, -0.035, -0.0275, -0.02, -0.01, 0.0,
    ],
    [
        0.19, 0.2075, 0.225, 0.229, 0.233, 0.2285, 0.224, 0.212, 0.2, 0.183, 0.166, 0.1435, 0.121,
        0.098, 0.075, 0.0375, 0.0,
    ],
    [
        0.583, 0.5795, 0.576, 0.558, 0.54, 0.5145, 0.489, 0.454, 0.419, 0.3715, 0.324, 0.2725,
        0.221, 0.173, 0.125, 0.0625, 0.0,
    ],
    [
        0.883, 0.8665, 0.85, 0.8185, 0.787, 0.7425, 0.698, 0.6455, 0.593, 0.5275, 0.462, 0.392,
        0.322, 0.251, 0.18, 0.09, 0.0,
    ],
    [
        1.11, 1.0915, 1.073, 1.0365, 1.0, 0.9435, 0.887, 0.818, 0.749, 0.6685, 0.588, 0.4985,
        0.409, 0.317, 0.225, 0.1125, 0.0,
    ],
    [
        1.615, 1.6175, 1.62, 1.62, 1.62, 1.5, 1.36, 1.2185, 1.077, 0.941, 0.805, 0.669, 0.533,
        0.399, 0.265, 0.1325, 0.0,
    ],
    [
        2.01, 2.01, 2.01, 2.01, 2.01, 2.01, 1.855, 1.6675, 1.48, 1.29, 1.1, 0.9185, 0.737, 0.556,
        0.375, 0.1875, 0.0,
    ],
    [
        2.37, 2.3725, 2.375, 2.3725, 2.37, 2.37, 2.37, 2.14, 1.91, 1.6725, 1.435, 1.1925, 0.95,
        0.715, 0.48, 0.24, 0.0,
    ],
    [
        2.64, 2.6425, 2.645, 2.645, 2.645, 2.6425, 2.64, 2.64, 2.36, 2.06, 1.76, 1.4625, 1.165,
        0.8775, 0.59, 0.295, 0.0,
    ],
    [
        2.84, 2.84, 2.84, 2.84, 2.84, 2.8375, 2.835, 2.8325, 2.83, 2.4725, 2.115, 1.7625, 1.41,
        1.0575, 0.705, 0.3525, 0.0,
    ],
];

/// `tan α_CLmax/tan α` of [`FALL`].
const FALL_AT: [f64; 15] = [
    0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0,
];
/// DATCOM's `D` past the stall (Fig. 4.1.3.3-55a, right).
const FALL: [f64; 15] = [
    0.0, -0.355, -0.72, -1.035, -1.275, -1.47, -1.54, -1.5, -1.405, -1.225, -0.965, -0.58, -0.245,
    -0.07, 0.0,
];

/// `C_N(90°)`, a flat wing broadside (Fig. 4.1.3.3-55b): the figure's level stretch, 1.19 to 1.24
/// for aspect ratios from 0.15 to 4, taken for every fin.
const BROADSIDE: f64 = 1.2;

/// The table's angles are this far apart, rad: 2°.
const ANGLE_STEP_RAD: f64 = PI / 90.0;
/// The table's angles: 0° to 90°.
const ANGLES: usize = 46;
/// The table's Mach numbers are this far apart: 0, 0.2 … 0.8.
const MACH_STEP: f64 = 0.2;
/// The table's Mach numbers.
const MACHS: usize = 5;
/// Fin angles, evenly spaced through a quarter turn, in the mean over roll.
const ROLLS: u32 = 8;

/// `ys` against the rising `xs`, linear between its points and held past its ends.
fn read(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    let last = xs.len() - 1;
    if x <= xs[0] {
        return ys[0];
    }
    // The first point past `x`; `last` for one past them all, or not a number.
    let above = xs[1..]
        .iter()
        .position(|&at| x < at)
        .map_or(last, |i| i + 1);
    let share = ((x - xs[above - 1]) / (xs[above] - xs[above - 1])).min(1.0);
    ys[above - 1] + share * (ys[above] - ys[above - 1])
}

/// `ys`, evenly spaced, `along` of the way from point `i` to the next: the cubic with the points'
/// central differences for slopes (Catmull and Rom's), and with a parabola's at the two ends.
fn cubic(ys: &[f64], i: usize, along: f64) -> f64 {
    let last = ys.len() - 1;
    let slope = |i: usize| {
        0.5 * if i == 0 {
            4.0 * ys[1] - 3.0 * ys[0] - ys[2]
        } else if i == last {
            3.0 * ys[last] - 4.0 * ys[last - 1] + ys[last - 2]
        } else {
            ys[i + 1] - ys[i - 1]
        }
    };
    let (rise, first, second) = (ys[i + 1] - ys[i], slope(i), slope(i + 1));
    let (square, cube) = (
        3.0 * rise - 2.0 * first - second,
        first + second - 2.0 * rise,
    );
    ys[i] + along * (first + along * (square + along * cube))
}

/// A chart's curves, one for each of `families`, read at `x` and between the two curves nearest
/// `family`; held past the first and last.
fn read_family<const N: usize>(
    families: &[f64],
    xs: &[f64],
    curves: &[[f64; N]],
    (family, x): (f64, f64),
) -> f64 {
    let last = families.len() - 1;
    let above = families[1..]
        .iter()
        .position(|&at| family < at)
        .map_or(last, |i| i + 1);
    let share =
        ((family - families[above - 1]) / (families[above] - families[above - 1])).clamp(0.0, 1.0);
    let (lo, hi) = (read(xs, &curves[above - 1], x), read(xs, &curves[above], x));
    lo + share * (hi - lo)
}

/// How blunt a fin's leading edge is, DATCOM's `Δy`: the difference between its section's upper
/// surface heights at 6% and at 0.15% of the chord, in percent of the chord (DATCOM section
/// 2.2.1), for a fin of `thickness_ratio` `t/c`.
///
/// - A square edge has both heights at `t/2`, so `Δy` = 0, the same as a thin sharp edge: the air
///   leaves both at the edge.
/// - A rounded edge is a semicircle of radius `t/2`, then flat.
/// - An airfoil's is NACA's four-digit thickness (Abbott and von Doenhoff, eq. 6.2), `26.3 t/c`.
///
/// # Errors
///
/// [`AeroError::Unsupported`] for a cross-section this model doesn't know.
pub fn leading_edge_bluntness(
    section: FinCrossSection,
    thickness_ratio: f64,
) -> Result<f64, AeroError> {
    let t = thickness_ratio.max(0.0);
    let (near, far) = (0.0015, 0.06);
    let height = match section {
        FinCrossSection::Square => return Ok(0.0),
        FinCrossSection::Rounded => |x: f64, t: f64| {
            let radius = 0.5 * t;
            let x = x.min(radius);
            (x * (t - x)).sqrt()
        },
        FinCrossSection::Airfoil => |x: f64, t: f64| {
            5.0 * t
                * (0.2969 * x.sqrt() - 0.1260 * x - 0.3516 * x * x + 0.2843 * x.powi(3)
                    - 0.1015 * x.powi(4))
        },
        _ => {
            return Err(AeroError::Unsupported("this fin cross-section".to_owned()));
        }
    };
    Ok(100.0 * (height(far, t) - height(near, t)))
}

/// A pair of fins joined at their roots, as DATCOM's charts take it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[non_exhaustive]
pub struct FinPair {
    /// The pair's aspect ratio `A = 2s²/S`.
    pub aspect_ratio: f64,
    /// The taper ratio `λ`, tip chord over root chord: of the straight-tapered fin with the same
    /// span, area and mean aerodynamic chord, which is a trapezoid's own.
    pub taper: f64,
    /// The tangent of the leading edge's sweep, 0 for one swept forward.
    pub leading_edge_tangent: f64,
    /// How blunt the leading edge is, percent of the chord ([`leading_edge_bluntness`]).
    pub bluntness: f64,
    /// The fin itself, for its slope.
    #[serde(skip)]
    geometry: FinGeometry,
}

impl FinPair {
    /// The pair two fins of `geometry` make, `thickness_m` thick with cross-section `section`.
    ///
    /// # Errors
    ///
    /// As [`leading_edge_bluntness`].
    pub fn new(
        geometry: FinGeometry,
        section: FinCrossSection,
        thickness_m: f64,
    ) -> Result<Self, AeroError> {
        let (span, area) = (geometry.span_m, geometry.area_m2);
        Ok(Self {
            aspect_ratio: 2.0 * span * span / area,
            taper: equivalent_taper(geometry.mac_length_m * span / area),
            leading_edge_tangent: geometry.leading_edge_sweep_rad.tan().max(0.0),
            bluntness: leading_edge_bluntness(section, thickness_m / geometry.mac_length_m)?,
            geometry,
        })
    }

    /// The aspect ratio the charts are read at: the pair's own, or, for a longer one than DATCOM's
    /// method takes, the longest it does take with the same taper and sweep:
    /// `(C₁ + 1) A cos Λ_LE` = 4, or `(C₂ + 1) A tan Λ_LE` = 14 where the charts end first.
    #[must_use]
    pub fn charted_aspect_ratio(&self) -> f64 {
        let (c1, c2) = self.taper_factors();
        let cosine = 1.0 / self.leading_edge_tangent.hypot(1.0);
        let longest = LONGEST_PLANFORM / ((c1 + 1.0) * cosine);
        // Dividing by no sweep gives infinity, which limits nothing.
        let most_swept = MOST_SWEPT / ((c2 + 1.0) * self.leading_edge_tangent);
        self.aspect_ratio.min(longest).min(most_swept)
    }

    /// DATCOM's `C₁` and `C₂` for the pair's taper.
    fn taper_factors(&self) -> (f64, f64) {
        (
            read(&TAPERS, &TAPER_C1, self.taper),
            read(&TAPERS, &TAPER_C2, self.taper),
        )
    }

    /// The pair's normal force against its angle of attack at `mach`, held past 0.8; the charts
    /// are held past Mach 0.6 and before 0.2. For a pair longer than the charts take it is that of
    /// the pair at [`Self::charted_aspect_ratio`].
    #[must_use]
    pub fn curve(&self, mach: f64) -> PairCurve {
        let mach = mach.clamp(0.0, TRANSONIC_START_MACH);
        let beta = (1.0 - mach * mach).sqrt();
        let aspect_ratio = self.charted_aspect_ratio();
        let slope = if aspect_ratio < self.aspect_ratio {
            // The same edges and taper on a shorter span: the mid-chord's sweep differs from the
            // leading edge's by a tangent that goes as `1/A`.
            let edge = self.geometry.leading_edge_sweep_rad.tan();
            let middle = self.geometry.midchord_sweep_rad.tan();
            let middle = edge - (edge - middle) * self.aspect_ratio / aspect_ratio;
            let f = 0.5 * beta * aspect_ratio * middle.hypot(1.0);
            PI * aspect_ratio / (1.0 + f.hypot(1.0))
        } else {
            // On the pair's own area each fin of the pair has the slope of a fin on its own.
            self.geometry.slope_at(beta, self.geometry.area_m2)
        };
        let (c1, c2) = self.taper_factors();
        let cosine = 1.0 / self.leading_edge_tangent.hypot(1.0);
        let x = (c1 + 1.0) * aspect_ratio / beta * cosine;
        let y = (c2 + 1.0) * aspect_ratio * self.leading_edge_tangent;
        let base = read_family(&BLUNTNESS, &PLANFORM, &BASE_MAX_LIFT, (self.bluntness, x));
        let whole: [f64; 15] = std::array::from_fn(|i| i as f64);
        let max_lift = base + read_family(&CHART_MACHS, &whole, &LIFT_INCREMENT, (mach, y));
        let stall_increment = if y < SWEPT[0] {
            let family = aspect_ratio * cosine * (1.0 + 4.0 * self.taper * self.taper);
            let halves: [f64; 10] = std::array::from_fn(|i| 0.5 * i as f64);
            read_family(&STALL_FAMILY, &halves, &STALL_INCREMENT, (family, y))
        } else {
            read_family(&CHART_MACHS, &SWEPT, &STALL_INCREMENT_SWEPT, (mach, y))
        };
        let stall = (read(&PLANFORM, &BASE_STALL_DEG, x) + stall_increment).to_radians();
        let (sin, cos) = stall.sin_cos();
        let j = 0.3 * x * ((c1 + 1.0) * (c2 + 1.0) - (y / 7.0).powi(3));
        let ratios: [f64; 17] = std::array::from_fn(|i| 0.2 + 0.05 * i as f64);
        PairCurve {
            slope_per_rad: slope,
            max_lift_coefficient: max_lift,
            stall_angle_rad: stall,
            j,
            stall_tangent: sin / cos,
            at_stall: (max_lift / cos - slope * sin * cos) / (sin * sin),
            rise: std::array::from_fn(|i| read_family(&RISE_J, &ratios, &RISE, (j, ratios[i]))),
            fall: beta * beta * slope / 2.3,
        }
    }
}

/// The taper ratio, 0 to 1, of a straight-tapered fin whose mean aerodynamic chord is `ratio`
/// times its mean chord: `ratio = (4/3)(1 + λ + λ²)/(1 + λ)²`, solved for `λ`. That is 1 for no
/// taper and 4/3 for a point; a ratio outside is held at the nearer.
fn equivalent_taper(ratio: f64) -> f64 {
    let rho = 0.75 * ratio;
    if rho >= 1.0 {
        return 0.0;
    }
    // λ + 1/λ = (2ρ − 1)/(1 − ρ), at least 2.
    let half = (0.5 * (2.0 * rho - 1.0) / (1.0 - rho)).max(1.0);
    1.0 / (half + (half * half - 1.0).sqrt())
}

/// One pair of fins' normal force against its angle of attack at one Mach number, off a body
/// ([`FinPair::curve`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[non_exhaustive]
pub struct PairCurve {
    /// The slope at zero angle, per radian, on the pair's own area.
    pub slope_per_rad: f64,
    /// The maximum lift coefficient `C_Lmax`.
    pub max_lift_coefficient: f64,
    /// The angle of maximum lift `α_CLmax`, rad.
    pub stall_angle_rad: f64,
    /// DATCOM's `J`, which picks the curve's shape below the stall.
    pub j: f64,
    stall_tangent: f64,
    /// `(C_Nαα)_ref`.
    at_stall: f64,
    /// `ΔC_Nαα` at `tan α/tan α_CLmax` = 0.2, 0.25 … 1.0.
    rise: [f64; 17],
    /// `β² C_Nα/2.3`, which `D` multiplies.
    fall: f64,
}

impl PairCurve {
    /// The pair's normal-force coefficient `C_N′`, on its own area, at `angle_rad` from 0 to 90°.
    #[must_use]
    pub fn coefficient(&self, angle_rad: f64) -> f64 {
        let (sin, cos) = angle_rad.sin_cos();
        self.at(sin, cos)
    }

    /// [`Self::coefficient`] from the angle's sine and cosine, both at least 0 but for rounding.
    fn at(&self, sin: f64, cos: f64) -> f64 {
        let crossed = if sin <= cos * self.stall_tangent {
            // `tan α/tan α_CLmax`, counted in the steps of 0.05 the rise is held at.
            let steps = (20.0 * sin / (cos * self.stall_tangent) - 4.0).clamp(0.0, 16.0);
            let below = (steps as usize).min(15);
            let share = steps - below as f64;
            self.at_stall + self.rise[below] + share * (self.rise[below + 1] - self.rise[below])
        } else {
            let past = (self.stall_tangent * cos / sin).max(0.0);
            self.at_stall
                + (BROADSIDE - self.at_stall) * (1.0 - past)
                + self.fall * read(&FALL_AT, &FALL, past)
        };
        self.slope_per_rad * sin * cos + crossed * sin * sin
    }
}

/// A fin set's factor `g(α, M)` on its small-angle slope times `sin α` ([`crate::fin_angle`]),
/// tabulated every 2° and every 0.2 of Mach number. Between angles a cubic joins the points with
/// no jump in its slope but at 90°, where the curve is its own mirror image, so a flight's
/// integrator keeps its order; between Mach numbers it is linear.
///
/// The table is within 1% of the sum it stands for on sets of four fins of ordinary shapes, and
/// within 2% on any the charts cover. A set of one or two fins has no mean over roll to smooth the
/// corner at the stall, where the table reads up to 6% high, 1% to 3% on ordinary shapes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FinAngleFactor {
    /// The pair of fins it was worked from.
    pub pair: FinPair,
    /// The factor at each angle, for each Mach number in turn.
    factors: Vec<f64>,
}

impl FinAngleFactor {
    /// The factor for a set of `count` fins like those of `pair`, on a body whose interference is
    /// `interference`, `K_T(B)`.
    #[must_use]
    pub fn new(pair: FinPair, interference: f64, count: u32) -> Self {
        let mut factors = Vec::with_capacity(MACHS * ANGLES);
        // `|sin Λ|` of the fins summed over: for three fins or more, those at the middles of
        // `ROLLS` equal parts of a quarter turn, whose `sin² Λ` averages exactly a half.
        let across: Vec<f64> = if count < 3 {
            vec![1.0]
        } else {
            (0..ROLLS)
                .map(|i| ((f64::from(i) + 0.5) * FRAC_PI_2 / f64::from(ROLLS)).sin())
                .collect()
        };
        let squares: f64 = across.iter().map(|across| across * across).sum();
        for m in 0..MACHS {
            let curve = pair.curve(m as f64 * MACH_STEP);
            factors.push(1.0);
            for a in 1..ANGLES {
                let (sin, cos) = (a as f64 * ANGLE_STEP_RAD).sin_cos();
                let sum: f64 = across
                    .iter()
                    .map(|across| {
                        let crossing = interference * sin * across;
                        let length = crossing.hypot(cos);
                        let pressure = cos * cos + (sin * across).powi(2);
                        across * pressure * curve.at(crossing / length, cos / length)
                    })
                    .sum();
                factors.push(sum / squares / (interference * curve.slope_per_rad * sin));
            }
        }
        Self { pair, factors }
    }

    /// The factor at `mach` and angle of attack `alpha_rad`, 0 to π: with the air from behind the
    /// fins it is that of the angle from the tail. It is 1 from Mach 1.2 up. A Mach number below 0
    /// is read as 0 and an angle outside its range as the nearer end; NaN gives NaN.
    #[must_use]
    pub fn at(&self, mach: f64, alpha_rad: f64) -> f64 {
        if mach.is_nan() || alpha_rad.is_nan() {
            return f64::NAN;
        }
        let weight =
            (SUPERSONIC_START_MACH - mach) / (SUPERSONIC_START_MACH - TRANSONIC_START_MACH);
        if weight <= 0.0 {
            return 1.0;
        }
        let angle = alpha_rad.min(PI - alpha_rad).max(0.0) / ANGLE_STEP_RAD;
        let a = (angle as usize).min(ANGLES - 2);
        let along = angle - a as f64;
        let mach = mach.clamp(0.0, TRANSONIC_START_MACH) / MACH_STEP;
        let m = (mach as usize).min(MACHS - 2);
        let up = mach - m as f64;
        let row = |m: usize| cubic(&self.factors[m * ANGLES..(m + 1) * ANGLES], a, along);
        let factor = row(m) + up * (row(m + 1) - row(m));
        1.0 + weight.min(1.0) * (factor - 1.0)
    }
}

#[cfg(test)]
mod tests {
    use hpr_design::FinPlanform;
    use proptest::prelude::*;

    use super::*;

    /// One fin of the pair of aspect ratio `a`, taper `taper` and leading-edge sweep
    /// `sweep_deg`, of unit span.
    fn fin(a: f64, taper: f64, sweep_deg: f64) -> FinGeometry {
        let root = 4.0 / (a * (1.0 + taper));
        FinGeometry::from_planform(&FinPlanform::Trapezoidal {
            root_chord_m: root,
            tip_chord_m: taper * root,
            span_m: 1.0,
            sweep_m: sweep_deg.to_radians().tan(),
        })
        .unwrap()
    }

    fn pair(a: f64, taper: f64, sweep_deg: f64, bluntness: f64) -> FinPair {
        FinPair {
            bluntness,
            ..FinPair::new(fin(a, taper, sweep_deg), FinCrossSection::Square, 0.01).unwrap()
        }
    }

    /// DATCOM's own worked example (section 4.1.3.3, sample problem 1): a delta wing of aspect
    /// ratio 2, its leading edge swept 63.5°, `Δy` = 1.38, Mach 0.2. The printed values are at the
    /// printed angles.
    #[test]
    fn datcom_s_delta_wing_through_its_stall() {
        let pair = pair(2.0, 0.0, 63.435, 1.38);
        assert!((pair.aspect_ratio - 2.0).abs() < 1e-12);
        assert!(pair.taper < 1e-7, "{pair:?}");
        let curve = pair.curve(0.2);
        // HPR Sim's own slope, a flat plate's, is 0.9% above the one the example uses.
        assert!((curve.slope_per_rad - 2.30).abs() < 0.025, "{curve:?}");
        assert!(
            (curve.max_lift_coefficient - 1.29).abs() < 0.01,
            "{curve:?}"
        );
        assert!(
            (curve.stall_angle_rad.to_degrees() - 34.5).abs() < 0.2,
            "{curve:?}"
        );
        assert!((curve.j - 0.222).abs() < 0.01, "{curve:?}");
        for (angle_deg, printed) in [
            (5.0, 0.218),
            (10.0, 0.463),
            (15.0, 0.726),
            (20.0, 0.994),
            (25.0, 1.235),
            (30.0, 1.441),
            (34.5, 1.561),
            (37.0, 1.584),
            (40.0, 1.400),
            (45.0, 1.177),
            (50.0, 1.078),
            (60.0, 1.080),
            (70.0, 1.127),
            (90.0, 1.200),
        ] {
            let got = curve.coefficient(f64::to_radians(angle_deg));
            assert!(
                (got / printed - 1.0).abs() < 0.02,
                "{angle_deg}°: {got:.3} against {printed}"
            );
        }
    }

    /// DATCOM's worked example of the maximum lift of a low-aspect-ratio wing (section 4.1.3.4,
    /// Method 3): aspect ratio 1, taper 0.3, swept 45°, `Δy` past 1, Mach 0.6: `C_Lmax` = 1.04 at
    /// 34.3°.
    #[test]
    fn datcom_s_tapered_wing_s_maximum_lift() {
        let curve = pair(1.0, 0.3, 45.0, 1.35).curve(0.6);
        assert!(
            (curve.max_lift_coefficient - 1.04).abs() < 0.02,
            "{curve:?}"
        );
        assert!(
            (curve.stall_angle_rad.to_degrees() - 34.3).abs() < 0.5,
            "{curve:?}"
        );
    }

    /// Fins swept past the left-hand charts, `y = (C₂ + 1) A tan Λ_LE` past 4.5, worked by hand from
    /// the tables' values, one step of arithmetic at a time. Root 1, tip 0.5 and span 1, swept 45°:
    /// `A` = 8/3 and `y` = 2.05 × 8/3 = 5.467. At Mach 0.2, `x` = 1.305 × (8/3)(0.7071)/0.9798 =
    /// 2.511, so `C_Lmax` = 0.9066 + 0.0870 = 0.9936 at 23.066° + 1.007° = 24.073°. At Mach 0.6, `x` =
    /// 3.076: 0.8664 + 0.0607 = 0.9270 at 21.683° + 0.207° = 21.890°. Swept 60° with `A` = 2, `y` =
    /// 7.101: 1.2306 + 0.1850 = 1.4156 at 30.681° + 2.739° = 33.420°.
    #[test]
    fn swept_fins_read_the_charts_past_4_5() {
        for (a, sweep, mach, max_lift, stall_deg) in [
            (8.0 / 3.0, 45.0, 0.2, 0.9936, 24.073),
            (8.0 / 3.0, 45.0, 0.6, 0.9270, 21.890),
            (2.0, 60.0, 0.2, 1.4156, 33.420),
        ] {
            let curve = pair(a, 0.5, sweep, 0.0).curve(mach);
            assert!(
                (curve.max_lift_coefficient - max_lift).abs() < 1e-4,
                "{curve:?}"
            );
            assert!(
                (curve.stall_angle_rad.to_degrees() - stall_deg).abs() < 2e-3,
                "{curve:?}"
            );
        }
    }

    /// The worked example of `docs/physics/aero.md`: Cranfield's rocket with its 1.7 in fins, root
    /// 3.25 in and tip 1.55 in, swept 45° on a body 2.35 in across, in air at Mach 0.118.
    #[test]
    fn the_pages_worked_example() {
        let geometry = FinGeometry::from_planform(&FinPlanform::Trapezoidal {
            root_chord_m: 3.25,
            tip_chord_m: 1.55,
            span_m: 1.7,
            sweep_m: 1.7,
        })
        .unwrap();
        let pair = FinPair::new(geometry, FinCrossSection::Square, 0.1).unwrap();
        let interference: f64 = 1.0 + 1.175 / (1.7 + 1.175);
        assert!((pair.aspect_ratio - 1.42).abs() < 0.005 && (interference - 1.41).abs() < 0.005);
        let curve = pair.curve(0.118);
        assert!((curve.slope_per_rad - 1.96).abs() < 0.005, "{curve:?}");
        assert!((curve.max_lift_coefficient - 1.17).abs() < 0.005);
        assert!((curve.stall_angle_rad.to_degrees() - 31.1).abs() < 0.05);
        let factor = FinAngleFactor::new(pair, interference, 4);
        for (angle_deg, printed) in [(5.0, 1.18), (10.0, 1.33), (20.0, 1.36), (45.0, 0.64)] {
            let got = factor.at(0.118, f64::to_radians(angle_deg));
            assert!((got - printed).abs() < 0.006, "{angle_deg}°: {got}");
        }
    }

    /// A pair longer than DATCOM's low-aspect-ratio method takes is read as the longest it does,
    /// `(C₁ + 1) A cos Λ_LE` = 4 or `(C₂ + 1) A tan Λ_LE` = 14, with the same edges and taper. Read
    /// past those, the charts take the force of a pair of aspect ratio 9 to nothing at 56°.
    #[test]
    fn a_long_fin_takes_the_longest_charted_pair_s_curve() {
        // No sweep and no taper: `C₁` = 0.005, so 4/1.005.
        let long = pair(9.0, 1.0, 0.0, 0.0);
        assert!((long.charted_aspect_ratio() - 3.980).abs() < 0.001);
        // Taper 0.5, `C₁` = 0.305: 4/(1.305 cos 30°).
        let tapered = pair(8.0, 0.5, 30.0, 0.0);
        assert!((tapered.charted_aspect_ratio() - 3.539).abs() < 0.001);
        // Swept 70°, `C₂` = 1.05: 14/(2.05 tan 70°), less than the other's 8.96.
        let swept = pair(5.0, 0.5, 70.0, 0.0);
        assert!((swept.charted_aspect_ratio() - 2.486).abs() < 0.001);
        for (at, taper, sweep) in [(long, 1.0, 0.0), (tapered, 0.5, 30.0), (swept, 0.5, 70.0)] {
            let longest = pair(at.charted_aspect_ratio() - 1e-9, taper, sweep, 0.0);
            assert_eq!(longest.charted_aspect_ratio(), longest.aspect_ratio);
            for mach in [0.1, 0.8] {
                for angle in [0.05, 0.3, 0.6, 1.2] {
                    let (a, b) = (at.curve(mach), longest.curve(mach));
                    assert!((a.coefficient(angle) / b.coefficient(angle) - 1.0).abs() < 1e-6);
                }
            }
        }
        let factor = FinAngleFactor::new(pair(9.0, 0.3, 40.0, 0.0), 1.3, 4);
        let at_56 = factor.at(0.1, f64::to_radians(56.0));
        assert!(at_56 > 0.24, "{at_56}");
        // A fin the method covers is read as itself.
        assert_eq!(pair(3.0, 0.3, 30.0, 0.0).charted_aspect_ratio(), 3.0);
    }

    /// `C_N′ = C_Lmax/cos α_CLmax` at the angle of maximum lift, from both sides (eq. 4.1.3.3-c),
    /// and 1.2 broadside.
    #[test]
    fn the_curve_meets_its_maximum_lift_and_its_broadside_value() {
        for (a, taper, sweep) in [(1.33, 0.5, 45.0), (3.0, 0.3, 30.0), (4.0, 0.4, 20.0)] {
            for mach in [0.0, 0.3, 0.8] {
                let curve = pair(a, taper, sweep, 0.0).curve(mach);
                let stall = curve.stall_angle_rad;
                let want = curve.max_lift_coefficient / stall.cos();
                for angle in [stall - 1e-9, stall, stall + 1e-9] {
                    let got = curve.coefficient(angle);
                    assert!((got / want - 1.0).abs() < 1e-6, "{got} {want}");
                }
                assert!((curve.coefficient(FRAC_PI_2) - 1.2).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn a_leading_edge_s_bluntness_by_its_section() {
        let at = |section, t| leading_edge_bluntness(section, t).unwrap();
        // A square edge is as sharp as a thin one: both its heights are the full half thickness.
        assert_eq!(at(FinCrossSection::Square, 0.05), 0.0);
        // DATCOM's NACA four-digit wings: 26 times the thickness ratio (Fig. 2.2.1-8's slope).
        assert!((at(FinCrossSection::Airfoil, 0.05) - 0.05 * 26.3).abs() < 0.01);
        // A 3% fin's rounded edge, by hand: the half thickness 1.5% less
        // √(0.15% × (3% − 0.15%)) = 0.654%.
        assert!((at(FinCrossSection::Rounded, 0.03) - 0.846).abs() < 0.001);
        // A fin so thick that the rounding runs past 6% of the chord.
        assert!((at(FinCrossSection::Rounded, 0.2) - 7.440).abs() < 0.001);
        assert_eq!(at(FinCrossSection::Rounded, -0.01), 0.0);
        // A pair takes its thickness over its mean aerodynamic chord: 6 cm on 2 m is 3%.
        let square = FinGeometry::from_planform(&FinPlanform::Trapezoidal {
            root_chord_m: 2.0,
            tip_chord_m: 2.0,
            span_m: 1.0,
            sweep_m: 0.0,
        })
        .unwrap();
        let pair = FinPair::new(square, FinCrossSection::Rounded, 0.06).unwrap();
        assert!((pair.bluntness - 0.846).abs() < 0.001, "{pair:?}");
    }

    #[test]
    fn a_trapezoid_keeps_its_own_taper_and_an_ellipse_takes_about_a_third() {
        for taper in [0.0, 0.2, 0.5, 0.9, 1.0] {
            let got = pair(2.0, taper, 30.0, 0.0).taper;
            assert!((got - taper).abs() < 1e-7, "{got} {taper}");
        }
        // A tip longer than the root reads as its mirror.
        assert!((pair(2.0, 2.0, 0.0, 0.0).taper - 0.5).abs() < 1e-9);
        let ellipse = FinGeometry::from_planform(&FinPlanform::Elliptical {
            root_chord_m: 0.1,
            span_m: 0.05,
        })
        .unwrap();
        let ellipse = FinPair::new(ellipse, FinCrossSection::Square, 0.003).unwrap();
        assert!((ellipse.taper - 0.340).abs() < 0.001, "{ellipse:?}");
    }

    /// The factor is 1 at no angle, from ahead or behind, and from Mach 1.2 up; it is the
    /// tabulated curve's at Mach 0.8 and half as far from 1 at Mach 1.
    #[test]
    fn the_factor_is_one_at_no_angle_and_past_mach_1_2() {
        let factor = FinAngleFactor::new(pair(1.5, 0.4, 45.0, 0.8), 1.3, 4);
        for mach in [0.0, 0.3, 0.8, 1.0, 1.19] {
            assert_eq!(factor.at(mach, 0.0), 1.0);
            assert_eq!(factor.at(mach, PI), 1.0);
            for angle in [0.1, 0.7, 1.5] {
                let (ahead, behind) = (factor.at(mach, angle), factor.at(mach, PI - angle));
                assert!((ahead - behind).abs() < 1e-12);
            }
        }
        for angle in [0.1, 0.7, 1.5] {
            assert_eq!(factor.at(1.2, angle), 1.0);
            assert_eq!(factor.at(3.0, angle), 1.0);
            let (whole, half) = (factor.at(0.8, angle), factor.at(1.0, angle));
            assert!((half - 1.0 - 0.5 * (whole - 1.0)).abs() < 1e-12);
        }
        // Out of its range it takes the nearer end, and it doesn't hide a broken number.
        assert_eq!(factor.at(-0.5, 0.7), factor.at(0.0, 0.7));
        assert_eq!(factor.at(0.3, -0.1), 1.0);
        assert_eq!(factor.at(0.3, PI + 0.1), 1.0);
        for (mach, angle) in [(f64::NAN, 0.7), (0.3, f64::NAN), (2.0, f64::NAN)] {
            assert!(factor.at(mach, angle).is_nan());
        }
        // It rises before the stall and falls past it.
        assert!(factor.at(0.3, 0.17) > 1.2);
        assert!(factor.at(0.3, 0.9) < factor.at(0.3, 0.4) - 0.3);
    }

    /// The table against the sum it stands for, worked at the odd angles, as far as can be from its
    /// own even ones: within 1% of it for three fins or four of hobby shapes, and within 3% for two,
    /// which have no mean over roll to smooth the corner at the stall.
    #[test]
    fn the_table_is_fine_enough() {
        for (a, taper, sweep) in [(1.33, 0.5, 45.0), (2.0, 0.4, 35.0), (3.0, 0.3, 30.0)] {
            let (pair, interference) = (pair(a, taper, sweep, 0.5), 1.35);
            for (count, rolls, bound) in [(4, 500, 0.01), (3, 500, 0.01), (2, 1, 0.03)] {
                let factor = FinAngleFactor::new(pair, interference, count);
                for mach in [0.1, 0.3, 0.5, 0.7, 0.8] {
                    let curve = pair.curve(mach);
                    for angle_deg in (1..90).step_by(2) {
                        let (sin, cos) = f64::from(angle_deg).to_radians().sin_cos();
                        let (mut sum, mut squares) = (0.0, 0.0);
                        for i in 0..rolls {
                            let across = if count == 2 {
                                1.0
                            } else {
                                ((f64::from(i) + 0.5) * FRAC_PI_2 / f64::from(rolls)).sin()
                            };
                            let angle = (interference * sin * across / cos).atan();
                            let pressure = cos * cos + (sin * across).powi(2);
                            sum += across * pressure * curve.coefficient(angle);
                            squares += across * across;
                        }
                        let want = sum / squares / (interference * curve.slope_per_rad * sin);
                        let got = factor.at(mach, f64::from(angle_deg).to_radians());
                        assert!(
                            (got / want - 1.0).abs() < bound,
                            "{count} of A {a}, Mach {mach}, {angle_deg}°: {got} against {want}"
                        );
                    }
                }
            }
        }
    }

    /// The factor passes through its table, and its slope has no jump at the table's angles but the
    /// last, 90°: a jump there cost a flight's integrator its order.
    #[test]
    fn the_factor_s_slope_has_no_jump() {
        let factor = FinAngleFactor::new(pair(1.5, 0.4, 45.0, 0.8), 1.3, 4);
        let row = &factor.factors[2 * ANGLES..3 * ANGLES];
        let mut widest_corner = 0.0_f64;
        for a in 1..ANGLES - 1 {
            let at = |steps: f64| factor.at(0.4, (a as f64 + steps) * ANGLE_STEP_RAD);
            assert!((at(0.0) - row[a]).abs() < 1e-12);
            let (behind, ahead) = ((at(0.0) - at(-1e-4)) / 1e-4, (at(1e-4) - at(0.0)) / 1e-4);
            assert!(
                (ahead - behind).abs() < 1e-4,
                "{}°: {behind} {ahead}",
                2 * a
            );
            widest_corner = widest_corner.max((row[a + 1] - 2.0 * row[a] + row[a - 1]).abs());
        }
        // Straight lines between the same points would have turned by this much a step.
        assert!(widest_corner > 0.01, "{widest_corner}");
    }

    /// The mean and the root-mean-square of each column of `errors`, within 1.
    fn assert_mean_and_scatter<const N: usize>(
        errors: &[[f64; N]],
        means: [f64; N],
        scatters: [f64; N],
    ) {
        let n = errors.len() as f64;
        for i in 0..N {
            let mean = errors.iter().map(|error| error[i]).sum::<f64>() / n;
            let scatter = (errors.iter().map(|error| error[i].powi(2)).sum::<f64>() / n).sqrt();
            assert!(
                (mean - means[i]).abs() < 1.0 && (scatter - scatters[i]).abs() < 1.0,
                "column {i}: {mean:.1}, {scatter:.1} against {means:?}, {scatters:?}"
            );
        }
    }

    /// NASA's six fins on a body, one pair square to the crossing air (TM-2001-210652): the load on
    /// a fin over its own small-angle slope times `sin α`, which is what the factor stands for.
    /// Mean errors from about 5° to 25°, percent, with the factor and with `sin α` alone. A flight uses
    /// HPR Sim's own slope, not the fin's measured one, so at Mach 0.6 they are pinned with that too.
    ///
    /// - The four pairs of aspect ratio 1.33 to 3: the factor's scatter is about half that of
    ///   `sin α` at Mach 0.6 and 0.9, and with HPR Sim's own slopes at Mach 0.6. At Mach 1.2 it is 1;
    ///   held at its Mach 0.8 value it would scatter by 25% there against 15%, which is why it fades.
    /// - The two of 0.67 and 1 gain less than the charts say, at every Mach number: the factor
    ///   reads 42% high at Mach 0.6 where `sin α` reads 28% low. Cranfield's rocket, whose pairs are
    ///   0.59 to 1.42, sides with the charts (`docs/physics/aero.md`), so they are kept.
    #[test]
    fn six_fins_on_a_body_at_angle() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../validation/fixtures/aero/fins-on-body-at-angle.json"
        ))
        .unwrap();
        let f = |value: &serde_json::Value| value.as_f64().unwrap();
        let (radius, root) = (f(&fixture["body_radius_in"]), f(&fixture["root_chord_in"]));
        let bluntness = f(&fixture["leading_edge_bluntness"]["value"]);
        let mut errors = std::collections::BTreeMap::<(bool, u32), Vec<[f64; 3]>>::new();
        let mut flown = std::collections::BTreeMap::<bool, Vec<[f64; 2]>>::new();
        for fin in fixture["fins"].as_array().unwrap() {
            let (taper, span) = (f(&fin["taper"]), f(&fin["span_in"]));
            let geometry = FinGeometry::from_planform(&FinPlanform::Trapezoidal {
                root_chord_m: root,
                tip_chord_m: taper * root,
                span_m: span,
                sweep_m: (1.0 - taper) * root,
            })
            .unwrap();
            let pair = FinPair {
                bluntness,
                ..FinPair::new(geometry, FinCrossSection::Square, 0.0).unwrap()
            };
            let interference = 1.0 + radius / (span + radius);
            let factor = FinAngleFactor::new(pair, interference, 2);
            for run in fin["runs"].as_array().unwrap() {
                let mach = f(&run["mach"]);
                let points: Vec<(f64, f64)> = run["points"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|point| (f(&point[0]).to_radians(), f(&point[1])))
                    .collect();
                let (near, far): (Vec<_>, Vec<_>) =
                    points.iter().partition(|point| point.0.to_degrees() < 5.0);
                let slope = near.iter().map(|(a, c)| a.sin() * c).sum::<f64>()
                    / near.iter().map(|(a, _)| a.sin().powi(2)).sum::<f64>();
                for (alpha, load) in far {
                    if mach < 0.8 {
                        let own = interference
                            * geometry.single_fin_slope(geometry.area_m2, mach).unwrap()
                            * alpha.sin()
                            / load;
                        flown
                            .entry(pair.aspect_ratio < 1.01)
                            .or_default()
                            .push([factor.at(mach, alpha), 1.0].map(|g| 100.0 * (g * own - 1.0)));
                    }
                    let line = slope * alpha.sin() / load;
                    errors
                        .entry((pair.aspect_ratio < 1.01, (10.0 * mach).round() as u32))
                        .or_default()
                        .push(
                            [factor.at(mach, alpha), 1.0, factor.at(mach.min(0.8), alpha)].map(
                                // Shipped, `sin α` alone, and the factor never faded.
                                |g| 100.0 * (g * line - 1.0),
                            ),
                        );
                }
            }
        }
        for ((low, tenths), means, spreads) in [
            ((false, 6), [1.0, -3.0, 1.0], [11.0, 21.0, 11.0]),
            ((false, 9), [-2.0, 1.0, -4.0], [12.0, 19.0, 14.0]),
            ((false, 12), [-8.0, -8.0, -9.0], [15.0, 15.0, 25.0]),
            ((true, 6), [42.0, -28.0, 42.0], [43.0, 29.0, 43.0]),
            ((true, 9), [27.0, -27.0, 45.0], [28.0, 29.0, 46.0]),
            ((true, 12), [-15.0, -15.0, 71.0], [17.0, 17.0, 75.0]),
        ] {
            assert_mean_and_scatter(&errors[&(low, tenths)], means, spreads);
        }
        assert_mean_and_scatter(&flown[&false], [11.0, 9.0], [15.0, 30.0]);
        assert_mean_and_scatter(&flown[&true], [34.0, -31.0], [35.0, 34.0]);
    }

    proptest! {
        /// Any fin's factor is a positive number at any angle, and changes by no jump between
        /// angles a hundredth of a degree apart.
        #[test]
        fn any_fin_s_factor_is_positive_and_continuous(
            a in 0.2..14.0_f64,
            taper in 0.0..2.0_f64,
            sweep in -30.0..75.0_f64,
            bluntness in 0.0..3.0_f64,
            interference in 1.0..2.0_f64,
            count in 1..9_u32,
            mach in 0.0..1.3_f64,
            angle in 0.0..PI,
        ) {
            let factor = FinAngleFactor::new(pair(a, taper, sweep, bluntness), interference, count);
            let here = factor.at(mach, angle);
            prop_assert!(here.is_finite() && here > 0.0, "{here}");
            let near = factor.at(mach, (angle + 1.7e-4).min(PI));
            prop_assert!((near - here).abs() < 0.02, "{here} {near}");
        }
    }
}
