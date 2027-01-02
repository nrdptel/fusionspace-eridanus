//! Fin sets one behind another on one body: which set flies behind which, and the least share of
//! its own lift that a rear set has been measured to keep.
//!
//! [`crate::AeroModel`] gives each fin set the normal force it has alone on its body and adds the
//! sets up, as Barrowman's method does. A set behind another flies in its downwash, so it lifts
//! less than that. The sum's normal-force slope then reads high and its center of pressure aft: the
//! stability margin reads high, the flattering side
//! ([issue #730](https://github.com/nrdptel/fusionspace-eridanus/issues/730)).
//!
//! No published method is ready to size that loss below Mach 1 ([the decision][adr]). So HPR Sim
//! keeps the sum, and gives a **low end** beside it: the same sum with the rear set at a low
//! share of its lift, set from two wind-tunnel tests and theory ([`least_share`]). It is a low end, not a bound:
//! the measurements are few, and one share is used at every Mach number.
//!
//! **What was measured.** The share is `η = (C_Nα,both sets − C_Nα,front set) / C_Nα,rear set alone`
//! on the same body, near zero angle of attack. Grigsby measured each part. Hagerty flew no rear set
//! alone, so there the last term is Barrowman's:
//!
//! | Kind of pair | Measured `η` | Used | Source |
//! |---|--:|--:|---|
//! | In line, or any pair not named below | 0.039 to 0.59 | 0.03 | Hagerty, Mach 0.03 to 0.09; Grigsby, Mach 1.62 |
//! | Turned 45°, four and four | 0.61 to 0.87 | 0.30 | Grigsby |
//!
//! Grigsby's are worked out from the slopes of Table III of [NACA RM L51J15][g51] (1952), at both
//! rolls the table gives; Hagerty's 0.8 per radian of the rear set's 20.6 is [the project's
//! reading][h] of a 1975 tunnel report on a model rocket.
//!
//! In line, the share used is the least measured, rounded down. A turned pair was measured faster
//! than sound alone, and the one low-speed test lost far more lift than the theory for slender fins
//! says. So a turned pair, and a **rear set that spans wider** than the one ahead, keep what Jones's
//! slender-wing rule leaves them ([`TURNED_FLAT_SHEET_SHARE`], [`flat_sheet_share`]; [NACA Report
//! 835][j46]) less [`FLAT_SHEET_SHORTFALL`], the most a measured share fell under that rule. No
//! share was measured in line on a rear set over 1.17 times as wide as the set ahead.
//!
//! See [A fin set behind another][guide] in the guide.
//!
//! ```
//! use hpr_aero::fins_in_line::{FinSetShape, IN_LINE_SHARE, least_share};
//!
//! // A two-stage model's upper and booster fins, in line, the booster's a little wider.
//! let upper = FinSetShape {
//!     fins: Some(4),
//!     base_angle_rad: 0.0,
//!     semispan_m: 0.0778,
//!     body_radius_m: 0.0206,
//! };
//! let booster = FinSetShape { semispan_m: 0.0905, ..upper };
//! assert_eq!(least_share(&upper, &booster), IN_LINE_SHARE);
//! ```
//!
//! [adr]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0498-a-low-end-for-the-margin-of-fins-in-line.md
//! [g51]: https://ntrs.nasa.gov/citations/19930087120
//! [h]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/hagerty-tunnel-lift.md#5-two-fin-sets-in-line
//! [j46]: https://ntrs.nasa.gov/citations/19930091913
//! [guide]: https://hpr.fusionspace.co/physics/aero.html#a-fin-set-behind-another

use hpr_design::{Layout, Part, PlacedComponent};
use serde::Serialize;

/// How far two fin sets' roots may overlap along the axis and still count as touching end to end,
/// one behind the other, not side by side: 1 nm. Sets placed from different ends compute their
/// stations by different sums, so a touch can come out overlapping by a rounding error (about
/// 1e-16 m at a station near 1 m), seven orders of magnitude below this tolerance.
pub const FIN_SETS_TOUCH_M: f64 = 1e-9;

/// The least share of its own lift measured on a rear set in line with the one ahead, rounded
/// down: Hagerty's booster fins added as little as 0.8 per radian of the 20.6 Barrowman gives them
/// alone, 0.039 (Mach 0.03 to 0.09). Grigsby's least is 0.057, on rectangular fins at Mach 1.62;
/// pointed fins there kept 0.41 or more, but nothing says they do below Mach 1. Any pair no
/// measurement matches takes this one too.
///
/// Hagerty's slopes are fits to a graph read by eye, and that least share is 0.04 ± 0.08 (one standard
/// error): the booster's fins may have added nothing. A share of 0 takes 0.14 calibers more off
/// that model's margin.
pub const IN_LINE_SHARE: f64 = 0.03;

/// The share Jones's slender-wing rule leaves a rear set turned 45° behind one of the same span,
/// four fins in each, on no body: 0.561, here rounded down. A body only raises it.
///
/// The front set's vortex sheet trails back flat, so the rear fins meet the front set's own
/// cross flow, that past a flat plate from −1 to 1 in units of the semispan: at `t` along a rear fin
/// its normal part is `w(t) = t √[(1/√(1 + t⁴) + 1/(1 + t⁴))/2]`, where the free stream's is `1/√2`.
/// By reciprocity a slender set's lift in any cross flow is the integral of that normal part over the
/// set's own loading, `√(1 − t²)`, so the share is `(4√2/π) ∫₀¹ w(t) √(1 − t²) dt`. A test integrates it.
///
/// Grigsby measured 0.61 or more on such pairs at Mach 1.62, near zero angle of attack.
pub const TURNED_FLAT_SHEET_SHARE: f64 = 0.56;

/// The most a measured share fell under Jones's flat-sheet share ([`flat_sheet_share`]), rounded
/// up: on Hagerty's model the rule leaves 0.289 and the least reading is 0.039, so 0.251. On
/// Grigsby's equal spans in line the rule leaves nothing, under every measured share.
pub const FLAT_SHEET_SHORTFALL: f64 = 0.26;

/// The share a rear set turned 45° is taken to keep: [`TURNED_FLAT_SHEET_SHARE`] less
/// [`FLAT_SHEET_SHORTFALL`], 0.30. That is half the least Grigsby measured on such a pair, 0.613,
/// because those were taken at Mach 1.62 alone and near zero angle of attack. Two of the pairs fell to
/// about 0.52 at 7° to 9° (NACA RM L52H05, 1952, Figs. 5 and 12, read by eye).
pub const TURNED_SHARE: f64 = TURNED_FLAT_SHEET_SHARE - FLAT_SHEET_SHORTFALL;

/// How far from 45° two sets of four may be turned and still count as Grigsby's turned pairs: 1°,
/// a drawing's rounding. Nothing was measured between 0° and 45°.
pub const TURNED_TOLERANCE_RAD: f64 = 1.0_f64.to_radians();

/// How far a rear set's semispan may fall short of the front set's and still count as Grigsby's
/// equal spans: a hundredth, a drawing's rounding. A set tucked further inside takes
/// [`IN_LINE_SHARE`].
pub const EQUAL_SPANS_TOLERANCE: f64 = 0.01;

/// What [`least_share`] reads of a fin set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FinSetShape {
    /// How many flat fins it has; `None` for tube fins, which no measurement here covers.
    pub fins: Option<u32>,
    /// The roll angle of its first fin, rad.
    pub base_angle_rad: f64,
    /// From the body's axis to a fin's tip, m: the body's radius plus the span.
    pub semispan_m: f64,
    /// The body's radius at the fins, m.
    pub body_radius_m: f64,
}

impl FinSetShape {
    /// The shape of `component`, or `None` if it is no fin or tube fin set or has no body radius.
    fn of(component: &PlacedComponent) -> Option<Self> {
        let body_radius_m = component.body_radius_m?;
        match &component.part {
            Part::FinSet(set) => Some(Self {
                fins: Some(set.count),
                base_angle_rad: set.base_angle_rad,
                semispan_m: body_radius_m + set.planform.span_m(),
                body_radius_m,
            }),
            Part::TubeFinSet(set) => Some(Self {
                fins: None,
                base_angle_rad: set.base_angle_rad,
                semispan_m: body_radius_m + 2.0 * set.outer_radius_m,
                body_radius_m,
            }),
            _ => None,
        }
    }

    /// `s (1 − r²/s²)`: a slender finned body's lift past the body's own goes as its square
    /// ([`flat_sheet_share`]).
    fn exposed_m(&self) -> f64 {
        self.semispan_m - self.body_radius_m * self.body_radius_m / self.semispan_m
    }
}

/// The share of its own lift that `rear` keeps behind `front` when the front set's vortex sheet
/// trails back flat: `1 − [s_f (1 − τ_f²)]² / [s_r (1 − τ_r²)]²`, with `s` each set's semispan from
/// the axis and `τ = r/s` its body's radius over it, and 0 for a rear set no wider.
///
/// This is Jones's rule for slender wings, whose "sections behind the section of maximum width
/// develop no lift" (NACA Report 835, 1946, summary), put on a finned body: the slope of a slender
/// body with fins, past the body's own, is `2π s² (1 − r²/s²)²` on unit area, so a rear set adds
/// only its growth over the front set's. It reads high on Hagerty's model
/// ([`FLAT_SHEET_SHORTFALL`]), so it is never used alone.
///
/// In that theory it is exact for four fins behind four in line, and high by at most 0.03 for three to
/// eight behind no more, in line or turned, on a body up to 0.7 of the front set's reach. With fewer
/// behind than ahead it can be high by more (0.56 against 0.52 for three fins behind six, half as wide
/// again, on no body), so [`least_share`] doesn't use it there.
#[must_use]
pub fn flat_sheet_share(front: &FinSetShape, rear: &FinSetShape) -> f64 {
    let ratio = front.exposed_m() / rear.exposed_m();
    let share = 1.0 - ratio * ratio;
    // Written so a NaN shape keeps nothing.
    if share > 0.0 { share } else { 0.0 }
}

/// The share of its own lift that a set of `rear`'s kind behind one of `front`'s is taken to keep at
/// the low end, in `[0.03, 1)` ([the module's table](self)).
///
/// [`TURNED_SHARE`] needs what Grigsby measured: four flat fins in each set, a turn of 45°
/// ([`TURNED_TOLERANCE_RAD`]) and a rear set at least as wide as the front one
/// ([`EQUAL_SPANS_TOLERANCE`]). A wider rear set takes [`flat_sheet_share`] less
/// [`FLAT_SHEET_SHORTFALL`] where that is more. That needs flat fins in each set and no fewer behind than
/// ahead ([`flat_sheet_share`] says why). Every other pair takes [`IN_LINE_SHARE`].
///
/// This knows of one set ahead. With more, [`least_shares`] counts all their fins.
#[must_use]
pub fn least_share(front: &FinSetShape, rear: &FinSetShape) -> f64 {
    share_behind(front, rear, front.fins)
}

/// [`least_share`], with `fins_ahead` the fins of every set ahead of `rear` counted together
/// ([`angles_ahead`]), `None` with tube fins among them.
fn share_behind(front: &FinSetShape, rear: &FinSetShape, fins_ahead: Option<u32>) -> f64 {
    let (Some(ahead), Some(behind), Some(fins_ahead)) = (front.fins, rear.fins, fins_ahead) else {
        return IN_LINE_SHARE;
    };
    let as_wide = rear.semispan_m >= (1.0 - EQUAL_SPANS_TOLERANCE) * front.semispan_m;
    // Four fins repeat every 90°, so the turn between two sets is taken within a quarter turn.
    let quarter = std::f64::consts::FRAC_PI_2;
    let turn_rad = (rear.base_angle_rad - front.base_angle_rad).rem_euclid(quarter);
    let turned = (turn_rad - 0.5 * quarter).abs() <= TURNED_TOLERANCE_RAD;
    let kind = if ahead == 4 && behind == 4 && as_wide && turned {
        TURNED_SHARE
    } else {
        IN_LINE_SHARE
    };
    if behind >= fins_ahead {
        kind.max(flat_sheet_share(front, rear) - FLAT_SHEET_SHORTFALL)
    } else {
        kind
    }
}

/// At how many angles round the body the fins of `ahead` stand, or `None` with tube fins among
/// them. Fins of two sets within [`TURNED_TOLERANCE_RAD`] of each other stand at one angle. So six
/// fins count as six whether they are drawn as one set or as two sets of three turned 60° apart, and three sets of
/// three in line count as three. A NaN angle counts as its own, the cautious side.
fn angles_ahead(ahead: &[FinSetShape]) -> Option<u32> {
    let turn = std::f64::consts::TAU;
    let mut angles: Vec<f64> = Vec::new();
    for set in ahead {
        let fins = set.fins?;
        for fin in 0..fins {
            let angle = set.base_angle_rad + turn * f64::from(fin) / f64::from(fins);
            let met = angles.iter().any(|other| {
                let apart = (angle - other).rem_euclid(turn);
                apart.min(turn - apart) <= TURNED_TOLERANCE_RAD
            });
            if !met {
                angles.push(angle);
            }
        }
    }
    u32::try_from(angles.len()).ok()
}

/// A fin set or tube fin set behind another on its body, with the share of its own lift it is taken to
/// keep at the low end.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct RearFinSet {
    /// The rear set's id.
    pub id: String,
    /// The id of the set ahead of it: with more than one ahead, the one that gives the least share.
    pub behind: String,
    /// The rear set's index among [`crate::AeroModel::components`].
    pub component: usize,
    /// The least share of its own lift ([`least_share`]).
    pub least_share: f64,
}

/// The pairs of fin or tube fin sets that fly one behind the other, as `(rear, front)` indices into
/// [`Layout::components`].
///
/// One rule: every pair of sets on one airframe or pod set counts, except two fin sets on one stage
/// whose roots overlap along the axis by more than a touch ([`FIN_SETS_TOUCH_M`]). Those sit side
/// by side, at one station
/// ([issue #325](https://github.com/nrdptel/fusionspace-eridanus/issues/325)). So sets touching end
/// to end count, as do a booster's fins beside or behind a sustainer's and a tube fin set beside
/// any other. A NaN station counts, the cautious side. Sets on different pod sets, or a pod's
/// beside the airframe's, are not counted: the measurements are of sets in line on one body.
///
/// The rear set of a pair is the one whose root's middle lies further aft; at one station, or with
/// a NaN one, the later in the layout, the lower stage's.
#[must_use]
pub fn pairs_in_line(layout: &Layout) -> Vec<(usize, usize)> {
    let fin_sets: Vec<(usize, &PlacedComponent)> = layout
        .components
        .iter()
        .enumerate()
        .filter(|(_, component)| matches!(component.part, Part::FinSet(_) | Part::TubeFinSet(_)))
        .collect();
    let mut pairs = Vec::new();
    for (at, (i, a)) in fin_sets.iter().enumerate() {
        for (j, b) in &fin_sets[at + 1..] {
            // Two fin sets on one stage whose roots overlap by more than a touch; a NaN station
            // makes this false, so the pair counts.
            let side_by_side = a.stage == b.stage
                && matches!(a.part, Part::FinSet(_))
                && matches!(b.part, Part::FinSet(_))
                && a.aft_station_m() - b.fore_station_m > FIN_SETS_TOUCH_M
                && b.aft_station_m() - a.fore_station_m > FIN_SETS_TOUCH_M;
            if side_by_side || layout.pod_set_of(*i) != layout.pod_set_of(*j) {
                continue;
            }
            let middle_m = |c: &PlacedComponent| c.fore_station_m + 0.5 * c.length_m;
            pairs.push(if middle_m(a) > middle_m(b) {
                (*i, *j)
            } else {
                (*j, *i)
            });
        }
    }
    pairs
}

/// Each fin or tube fin set of `layout` behind another ([`pairs_in_line`]), in the layout's order,
/// as `(rear, front, share)`: their indices into [`Layout::components`] and the least of the
/// [`least_share`]s its pairs give, `front` being the set that gives it. A wider rear set takes the
/// flat-sheet share only with no fewer fins than stand ahead of it in all the sets together, each
/// angle counted once.
#[must_use]
pub fn least_shares(layout: &Layout) -> Vec<(usize, usize, f64)> {
    let pairs = pairs_in_line(layout);
    let mut shares = Vec::new();
    for (index, rear) in layout.components.iter().enumerate() {
        let ahead: Vec<FinSetShape> = pairs
            .iter()
            .filter(|(behind, _)| *behind == index)
            .filter_map(|(_, front)| layout.components.get(*front).and_then(FinSetShape::of))
            .collect();
        let fins_ahead = angles_ahead(&ahead);
        let least = pairs
            .iter()
            .filter(|(behind, _)| *behind == index)
            .map(|(_, front)| {
                let ahead = layout.components.get(*front).and_then(FinSetShape::of);
                let share = match (ahead, FinSetShape::of(rear)) {
                    (Some(front), Some(rear)) => share_behind(&front, &rear, fins_ahead),
                    // No body radius to measure the spans by.
                    _ => IN_LINE_SHARE,
                };
                (index, *front, share)
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        shares.extend(least);
    }
    shares
}

/// The rear sets of `layout` as the model names them ([`least_shares`]). `first_fin_set` and
/// `first_tube_fin_set` are where the fin sets and the tube fin sets begin among the model's
/// components, each in the layout's order.
pub(crate) fn rear_fin_sets(
    layout: &Layout,
    first_fin_set: usize,
    first_tube_fin_set: usize,
) -> Vec<RearFinSet> {
    let shares = least_shares(layout);
    let (mut next_fin_set, mut next_tube_fin_set) = (first_fin_set, first_tube_fin_set);
    let mut rear_sets = Vec::new();
    for (index, component) in layout.components.iter().enumerate() {
        let next = match component.part {
            Part::FinSet(_) => &mut next_fin_set,
            Part::TubeFinSet(_) => &mut next_tube_fin_set,
            _ => continue,
        };
        let at = *next;
        *next += 1;
        if let Some((_, front, least_share)) = shares.iter().find(|(rear, _, _)| *rear == index) {
            rear_sets.push(RearFinSet {
                id: component.id.clone(),
                behind: layout.components[*front].id.clone(),
                component: at,
                least_share: *least_share,
            });
        }
    }
    rear_sets
}

#[cfg(test)]
mod tests {
    use hpr_design::{Component, FinPlanform, PodSet, Position, Rocket, TubeFinSet};
    use proptest::prelude::*;

    use super::*;
    use crate::testing::{
        body_part, committed_design, component, fin_set, finned_rocket, material,
    };
    use crate::{AeroModel, Flow};

    /// Four rectangular fins in line on Grigsby's body: 1.00 in from the axis to a tip, on a radius
    /// of 0.35 in.
    const RECTANGULAR: FinSetShape = FinSetShape {
        fins: Some(4),
        base_angle_rad: 0.0,
        semispan_m: 0.0254,
        body_radius_m: 0.35 * 0.0254,
    };

    fn turned(shape: FinSetShape, by_deg: f64) -> FinSetShape {
        FinSetShape {
            base_angle_rad: shape.base_angle_rad + by_deg.to_radians(),
            ..shape
        }
    }

    /// No share is over the least Hagerty or Grigsby measured on its kind of pair, worked out here again
    /// from Table III's slopes per degree (NACA RM L51J15, printed pp. 11-12).
    #[test]
    fn no_share_is_over_the_least_measured_on_its_kind() {
        let share = |both: f64, front: f64, rear: f64| (both - front) / (rear - 0.0410);
        // Hagerty: 0.8 of the 20.6 per radian the booster's fins have alone.
        let least_in_line = 0.8 / 20.6;
        assert!(IN_LINE_SHARE <= least_in_line && least_in_line - IN_LINE_SHARE < 0.01);
        // Grigsby's least in line, `BW3F⁰T2` at 45° of roll, is over it.
        assert!(share(0.3080, 0.2965, 0.2425) > least_in_line);
        // Grigsby's least turned, `BW3F⁴⁵T2` at 45° of roll: twice the share used.
        let least_turned = share(0.4200, 0.2965, 0.2425);
        assert!((least_turned - 0.613).abs() < 5e-4, "{least_turned}");
        assert!((TURNED_SHARE - 0.30).abs() < 1e-12);
        assert!(2.0 * TURNED_SHARE < least_turned);
        assert_eq!(least_share(&RECTANGULAR, &RECTANGULAR), IN_LINE_SHARE);
        assert_eq!(
            least_share(&RECTANGULAR, &turned(RECTANGULAR, 45.0)),
            TURNED_SHARE
        );
    }

    /// Jones's rule on a turned pair of one span, `(4√2/π) ∫₀¹ w(t) √(1 − t²) dt`, by the midpoint rule
    /// over `t = sin θ`.
    #[test]
    fn the_turned_flat_sheet_share_is_its_integral_rounded_down() {
        let steps = 2_000_u32;
        let step = std::f64::consts::FRAC_PI_2 / f64::from(steps);
        let integral: f64 = (0..steps)
            .map(|k| {
                let theta = (f64::from(k) + 0.5) * step;
                let (t, chord) = theta.sin_cos();
                let fourth = 1.0 + t.powi(4);
                let normal = t * (0.5 * (1.0 / fourth.sqrt() + 1.0 / fourth)).sqrt();
                normal * chord * chord * step
            })
            .sum();
        let share = 4.0 * std::f64::consts::SQRT_2 / std::f64::consts::PI * integral;
        assert!((share - 0.5611).abs() < 5e-5, "{share}");
        assert!(TURNED_FLAT_SHEET_SHARE <= share && share - TURNED_FLAT_SHEET_SHARE < 0.01);
    }

    /// A pair takes the larger share only where it was measured: anything else takes the least of
    /// all, 0.03.
    #[test]
    fn a_pair_nothing_was_measured_on_takes_the_least_share() {
        let least = |front: FinSetShape, rear: FinSetShape| least_share(&front, &rear);
        let three = FinSetShape {
            fins: Some(3),
            ..RECTANGULAR
        };
        let tubes = FinSetShape {
            fins: None,
            ..RECTANGULAR
        };
        for by_deg in [0.0, 45.0, 60.0] {
            for (front, rear) in [
                (three, three),
                (three, RECTANGULAR),
                (RECTANGULAR, three),
                (tubes, RECTANGULAR),
                (RECTANGULAR, tubes),
            ] {
                assert_eq!(least(front, turned(rear, by_deg)), IN_LINE_SHARE);
            }
        }
        // Four fins repeat every quarter turn, either way round, and 45° is met within a degree.
        for by_deg in [45.0, 135.0, -45.0, 44.5, 45.5] {
            assert_eq!(
                least(RECTANGULAR, turned(RECTANGULAR, by_deg)),
                TURNED_SHARE
            );
        }
        for by_deg in [0.0, 22.5, 43.5, 46.5, 90.0] {
            assert_eq!(
                least(RECTANGULAR, turned(RECTANGULAR, by_deg)),
                IN_LINE_SHARE
            );
        }
        // A turned rear set tucked inside the front one's span wasn't either.
        let narrow = FinSetShape {
            semispan_m: 0.9 * RECTANGULAR.semispan_m,
            ..turned(RECTANGULAR, 45.0)
        };
        assert_eq!(least(RECTANGULAR, narrow), IN_LINE_SHARE);
        // Nor any shape that is not a number.
        let unknown = FinSetShape {
            semispan_m: f64::NAN,
            ..turned(RECTANGULAR, 45.0)
        };
        assert_eq!(least(RECTANGULAR, unknown), IN_LINE_SHARE);
        assert_eq!(least(unknown, turned(RECTANGULAR, 45.0)), IN_LINE_SHARE);
    }

    /// A rear set twice as wide keeps more only when both sets are flat and it has no fewer fins:
    /// behind more fins than its own, or a tube fin set, the rule can read high.
    #[test]
    fn a_wider_set_of_fewer_fins_takes_the_least_share() {
        let with = |fins: Option<u32>, wider: f64| FinSetShape {
            fins,
            semispan_m: wider * RECTANGULAR.semispan_m,
            ..RECTANGULAR
        };
        let share = |ahead, behind| least_share(&with(ahead, 1.0), &with(behind, 2.0));
        for (ahead, behind) in [(3, 3), (3, 4), (4, 6), (2, 3), (6, 6)] {
            assert!(share(Some(ahead), Some(behind)) > 0.4, "{ahead}, {behind}");
        }
        for (ahead, behind) in [(4, 3), (6, 3), (6, 4), (3, 2)] {
            assert_eq!(share(Some(ahead), Some(behind)), IN_LINE_SHARE);
        }
        assert_eq!(share(None, Some(4)), IN_LINE_SHARE);
        assert_eq!(share(Some(4), None), IN_LINE_SHARE);
        assert_eq!(share(None, None), IN_LINE_SHARE);
    }

    /// Hagerty's fins on the 1.625 in body: 2.25 in ahead and 2.75 in behind. The flat-sheet rule
    /// leaves 0.289, and the least reading is 0.8 of 20.6 per radian: 0.251 under it, inside the
    /// shortfall taken. So the model keeps the in-line share, and a rear set much wider keeps more.
    #[test]
    fn a_wider_rear_set_keeps_the_flat_sheets_share_less_hagertys_shortfall() {
        let set = |span_in: f64| FinSetShape {
            semispan_m: (0.8125 + span_in) * 0.0254,
            body_radius_m: 0.8125 * 0.0254,
            ..RECTANGULAR
        };
        let (upper, booster) = (set(2.25), set(2.75));
        // [s_f (1 − τ_f²)]² / [s_r (1 − τ_r²)]² with s_f = 3.0625 in and s_r = 3.5625 in.
        let exposed = |s: f64| s - 0.8125 * 0.8125 / s;
        let left = 1.0 - (exposed(3.0625) / exposed(3.5625)).powi(2);
        assert!((flat_sheet_share(&upper, &booster) - left).abs() < 1e-12);
        assert!((left - 0.2894).abs() < 5e-5, "{left}");
        let shortfall = left - 0.8 / 20.6;
        assert!(
            shortfall <= FLAT_SHEET_SHORTFALL && FLAT_SHEET_SHORTFALL - shortfall < 0.01,
            "{shortfall}"
        );
        assert_eq!(least_share(&upper, &booster), IN_LINE_SHARE);

        // A rear set of twice the front's exposed reach keeps three quarters by the rule.
        let wide = set(6.0);
        let kept = least_share(&upper, &wide);
        assert!((kept - (flat_sheet_share(&upper, &wide) - FLAT_SHEET_SHORTFALL)).abs() < 1e-12);
        assert!(kept > 0.4 && kept < 1.0, "{kept}");
        assert_eq!(flat_sheet_share(&wide, &upper), 0.0);
    }

    proptest! {
        /// Whatever the shapes, the share is from the least measured one up to 1, and a wider rear
        /// set never keeps less.
        #[test]
        fn the_share_stays_between_the_least_measured_and_one(
            fins in prop::option::of(1_u32..9),
            by_deg in -360.0_f64..360.0,
            front_span in 0.0_f64..10.0,
            rear_span in 0.0_f64..10.0,
            wider in 1.0_f64..3.0,
        ) {
            let radius = 1.0;
            let front = FinSetShape {
                fins, base_angle_rad: 0.0, semispan_m: radius + front_span, body_radius_m: radius,
            };
            let rear = FinSetShape { semispan_m: radius + rear_span, ..turned(front, by_deg) };
            let share = least_share(&front, &rear);
            prop_assert!((IN_LINE_SHARE..1.0).contains(&share), "{share}");
            let wide = FinSetShape { semispan_m: wider * rear.semispan_m, ..rear };
            prop_assert!(least_share(&front, &wide) >= share);
        }
    }

    /// [`finned_rocket`]'s 0.3 m tail tube with a second set of the same fins `forward_m` ahead of
    /// the first one's root.
    fn tandem(count: u32, forward_m: f64) -> Rocket {
        let mut rocket = finned_rocket(count);
        let tail = rocket.stages[0].components.last_mut().unwrap();
        let mut front: Component = tail.children[0].clone();
        front.id = "front".to_owned();
        front.position = Some(Position::Bottom {
            aft_offset_m: -forward_m,
        });
        // Listed after the rear set, so that the order drawn is not the order flown.
        tail.children.push(front);
        rocket
    }

    fn names(layout: &Layout, pairs: &[(usize, usize)]) -> Vec<(String, String)> {
        let id = |index: usize| layout.components[index].id.clone();
        pairs
            .iter()
            .map(|(rear, front)| (id(*rear), id(*front)))
            .collect()
    }

    #[test]
    fn the_rear_set_is_the_one_further_aft_however_they_are_listed() {
        let fins_behind_front = [("fins".to_owned(), "front".to_owned())];
        // Roots of 0.12 m: apart, then touching end to end.
        for forward_m in [0.15, 0.12] {
            let layout = tandem(4, forward_m).layout().unwrap();
            assert_eq!(names(&layout, &pairs_in_line(&layout)), fins_behind_front);
        }
        // Overlapping on one stage they sit side by side, #325's case and not this one.
        let layout = tandem(4, 0.119).layout().unwrap();
        assert!(pairs_in_line(&layout).is_empty());
        assert!(least_shares(&layout).is_empty());
        // One set alone flies behind nothing.
        assert!(pairs_in_line(&finned_rocket(4).layout().unwrap()).is_empty());
    }

    /// Of three sets in line the last flies behind two and takes the least of its shares.
    #[test]
    fn each_rear_set_takes_the_least_of_its_shares() {
        let mut rocket = tandem(4, 0.15);
        let tail = rocket.stages[0].components.last_mut().unwrap();
        let mut middle = tail.children[0].clone();
        middle.id = "middle".to_owned();
        middle.position = Some(Position::Bottom {
            aft_offset_m: -0.13,
        });
        if let Part::FinSet(set) = &mut middle.part {
            set.base_angle_rad = std::f64::consts::FRAC_PI_4;
        }
        // Move the front set clear of the middle one.
        tail.children[1].position = Some(Position::Bottom {
            aft_offset_m: -0.26,
        });
        tail.children.push(middle);
        let layout = rocket.layout().unwrap();
        let named: Vec<(String, String, f64)> = least_shares(&layout)
            .into_iter()
            .map(|(rear, front, share)| {
                let id = |index: usize| layout.components[index].id.clone();
                (id(rear), id(front), share)
            })
            .collect();
        assert_eq!(
            named,
            [
                // In line with the front set, though 45° from the middle one.
                ("fins".to_owned(), "front".to_owned(), IN_LINE_SHARE),
                ("middle".to_owned(), "front".to_owned(), TURNED_SHARE),
            ]
        );
    }

    /// Six fins ahead count as six drawn as one set of six, or as two sets of three turned 60° apart,
    /// at one station or one behind the other. So three fins twice as wide behind them keep the least
    /// share. Behind two sets of three in line they keep the flat sheet's, as behind one.
    #[test]
    fn the_fins_ahead_are_counted_together() {
        let share = |sets: &[(u32, f64, f64)]| {
            let mut rocket = tandem(3, 0.15);
            let tail = rocket.stages[0].components.last_mut().unwrap();
            let drawn = tail.children.pop().unwrap();
            if let Part::FinSet(set) = &mut tail.children[0].part
                && let FinPlanform::Trapezoidal { span_m, .. } = &mut set.planform
            {
                *span_m *= 3.0;
            }
            for (index, (count, turned_deg, forward_m)) in sets.iter().enumerate() {
                let mut front = drawn.clone();
                front.id = format!("front-{index}");
                front.position = Some(Position::Bottom {
                    aft_offset_m: -forward_m,
                });
                if let Part::FinSet(set) = &mut front.part {
                    set.count = *count;
                    set.base_angle_rad += turned_deg.to_radians();
                }
                tail.children.push(front);
            }
            least_shares(&rocket.layout().unwrap())
                .into_iter()
                .find(|(rear, _, _)| rocket.layout().unwrap().components[*rear].id == "fins")
                .unwrap()
                .2
        };
        let alone = share(&[(3, 0.0, 0.14)]);
        assert!(alone > 0.1, "{alone}");
        // Six fins: one set, two at a station, and two one behind the other.
        assert_eq!(share(&[(6, 0.0, 0.14)]), IN_LINE_SHARE);
        assert_eq!(share(&[(3, 0.0, 0.14), (3, 60.0, 0.14)]), IN_LINE_SHARE);
        assert_eq!(share(&[(3, 0.0, 0.14), (3, 60.0, 0.17)]), IN_LINE_SHARE);
        // Three in line with three stand at three angles, a whole turn or a rounding apart too.
        for turned_deg in [0.0, 120.0, 360.0, -0.5] {
            assert_eq!(share(&[(3, 0.0, 0.14), (3, turned_deg, 0.14)]), alone);
        }
    }

    /// The model names the same component the layout does: the one whose center of pressure lies at
    /// the rear set's fins.
    #[test]
    fn the_model_names_the_rear_sets_own_component() {
        let model = AeroModel::new(&tandem(4, 0.15).layout().unwrap()).unwrap();
        let [rear] = model.rear_fin_sets() else {
            panic!("{:?}", model.rear_fin_sets())
        };
        assert_eq!((rear.id.as_str(), rear.behind.as_str()), ("fins", "front"));
        assert_eq!(rear.least_share, IN_LINE_SHARE);
        let stations: Vec<f64> = (0..model.components(&Flow::axial(0.3)).unwrap().len())
            .map(|index| model.component_station_m(index, 0.3).unwrap())
            .collect();
        let aftmost = stations.iter().copied().fold(f64::MIN, f64::max);
        assert_eq!(stations[rear.component], aftmost);
        // A rocket with one fin set names none.
        for design in ["rocketpy-valetudo.json", "range-basic-finner.json"] {
            let layout = committed_design(design).layout().unwrap();
            assert!(AeroModel::new(&layout).unwrap().rear_fin_sets().is_empty());
        }
    }

    /// The component named is the rear set's own whatever else the rocket carries: here winglets on
    /// two pods, listed ahead of the airframe's fins, and tube fins at the foot, behind both sets.
    #[test]
    fn the_rear_sets_component_is_its_own_beside_pods_and_tube_fins() {
        let mut rocket = tandem(4, 0.20);
        let mut phantom = component("phantom", body_part(0.0, 0.0, 0.0), None);
        phantom.children = vec![component(
            "winglets",
            fin_set(
                2,
                FinPlanform::Trapezoidal {
                    root_chord_m: 0.06,
                    tip_chord_m: 0.03,
                    span_m: 0.04,
                    sweep_m: 0.02,
                },
            ),
            Some(Position::Top { aft_offset_m: 0.0 }),
        )];
        let mut pods = component(
            "pods",
            Part::PodSet(PodSet {
                count: 2,
                radial_offset_m: 0.05,
                angle_rad: 0.0,
            }),
            Some(Position::Top { aft_offset_m: 0.3 }),
        );
        pods.children = vec![phantom];
        rocket.stages[0].components[1].children.push(pods);
        let tail = rocket.stages[0].components.last_mut().unwrap();
        // The fins end 0.04 m short of the foot, clear of the tubes.
        tail.children[0].position = Some(Position::Bottom {
            aft_offset_m: -0.04,
        });
        tail.children.push(component(
            "tubes",
            Part::TubeFinSet(TubeFinSet {
                count: 6,
                length_m: 0.03,
                outer_radius_m: 0.022,
                thickness_m: 0.0005,
                base_angle_rad: 0.0,
                material: material(),
            }),
            Some(Position::Bottom { aft_offset_m: 0.0 }),
        ));
        let layout = rocket.layout().unwrap();
        let model = AeroModel::new(&layout).unwrap();
        let mut rear: Vec<&str> = Vec::new();
        for set in model.rear_fin_sets() {
            rear.push(&set.id);
            let placed = layout.components.iter().find(|c| c.id == set.id).unwrap();
            let station_m = model.component_station_m(set.component, 0.3).unwrap();
            assert!(
                placed.fore_station_m < station_m && station_m < placed.aft_station_m(),
                "{set:?} at {station_m} m: {placed:?}"
            );
        }
        rear.sort_unstable();
        assert_eq!(rear, ["fins", "tubes"]);
    }
}
