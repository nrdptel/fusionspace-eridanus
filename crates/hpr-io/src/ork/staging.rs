//! When a `.ork` design's motors light and where its stack comes apart, in the terms HPR Sim's flight
//! takes ([M1.9c][m1-9c], decision [ADR-076][adr-076]).
//!
//! **Ignition.** Each motor's `<ignitionevent>` and `<ignitiondelay>` ([`Ignition`]) become an
//! [`hpr_design::Ignition`]. OpenRocket's words are measured by a committed probe (the
//! [`.ork` format page][format]):
//!
//! | the file says | HPR Sim lights the motor |
//! |---|---|
//! | `launch` plus `d` | at `t = d` |
//! | `automatic` plus `d`, in the bottom stage | at `t = d` |
//! | `automatic` plus `d`, in a stage above | as `ejectioncharge` |
//! | `ejectioncharge` plus `d` | `d` after the charge of the stage below's motor, which fires its ejection delay after its burn ends ([`hpr_motor::SolidMotor::charge_after_burnout_s`]) |
//! | `burnout` plus `d` | `d` after the stage below's first burnout |
//! | `never` | never ([`hpr_design::Ignition::Never`]) |
//! | `burnout` or `ejectioncharge`, in the bottom stage | never: it has no stage below |
//! | `ejectioncharge` or `automatic`, the stage below's motor plugged | never: that fires no charge |
//!
//! "The stage below" is the next stage aft. Its first burnout is its first motor's to burn out, by
//! each motor's ignition and curve, the first in the file on a tie, as OpenRocket 24.12 flies it
//! ([ADR-172][adr-172], `first_burnout.py`'s probe). For a charge its motors must sit in one mount (one tube
//! or one cluster): which of several fires first is not measured. A motor that never lights is carried
//! loaded, with no thrust, as OpenRocket 24.12 flies it ([M2.2e10][m2-2e10]), and so is one that
//! waits on it, which has no burnout or charge to wait on (inferred: no probe chains two). `unlit_motors.py` sets the booster of OpenRocket's two-stage example so
//! that it, or the sustainer waiting on its plugged charge, never lights: OpenRocket lights only
//! the other motor and loses only that one's propellant. A configuration is not flown when a
//! motor waits on a stage below that holds no motor, or on the charge of a stage below with
//! motors in more than one mount, or of a motor below that states no ejection delay, or has a
//! negative delay, or when no motor of it lights at all.
//!
//! **Separation.** A stage's `<separationevent>` says when it drops away from the stage ahead of
//! it. HPR Sim flies a separation, as a [`Staging`], when its time is known before the flight (a time
//! after launch, or a motor's burnout or ejection charge). When the part ahead of it still has a
//! motor to burn then, burning or due to light, that part is a sustainer, and HPR Sim flies it on
//! ([Staging][staging]). The motors of the part that drops away must have burned out by then, but
//! at a stage's own `burnout` (its first) under power: there the stage's other motors drop still
//! burning, as in OpenRocket, and the flight leaves their thrust out of the part's flight as a
//! point ([ADR-172][adr-172]). A motor behind still to light is refused either way.
//!
//! A separation at its own motor's burnout or ejection charge, when that motor never lights, never
//! comes, as in the probes, and is left out. One at the ignition of a motor that never lights, or
//! at launch (HPR Sim's flight fires a separation only once the rocket is off the rod), is not flown.
//!
//! A separation at `apogee` or at a height on the way down can only come at or after apogee, so the
//! climb is the whole stack's in both programs, as long as every motor is spent by then, and the
//! separation belongs to the descent, which HPR Sim's flights of a `.ork` do not fly yet (the decision
//! record on reading recovery, [ADR-056][adr-056]): it is left out, and the configuration flies
//! whole. Whether every motor is spent by apogee is known only once flown; `cargo xtask
//! ork-flights` checks it of every flight it reports. Any other separation with nothing ahead of
//! it left to burn, such as a payload's at the booster's ejection charge, is read when it is the
//! configuration's only one: HPR Sim's flight flies each part from it as a point with its devices'
//! drag alone (the decision record on separation, [ADR-014][adr-014]), so `hpr::ork::tumbling`
//! flies it only when the part keeping the nose has a device of its own open from the split
//! ([ADR-165][adr-165]). Beside another separation it is not flown, as each of several must hand
//! the flight on to a sustainer.
//!
//! **Flying it.** A configuration with a [`Staging`] is among the design's rocket configurations,
//! with each motor's ignition, but the separation is not part of it: flown without one, the stack
//! would carry its booster to the ground with the sustainer lit on it. `hpr::ork::separation` turns
//! a [`Staging`] into the flight's separation, and the example `ork_two_stage` in the `hpr` crate
//! flies one.
//!
//! [m1-9c]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m1-9c
//! [m2-2e10]: https://hpr.fusionspace.co/decisions-and-roadmap.html#m2-2e10
//! [adr-076]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-076-a-ork-files-ignitions-and-one-powered-separation-flown-against-openrocket-2026-09-25
//! [adr-056]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-056-a-ork-designs-recovery-and-separation-read-as-written-with-openrockets-words-measured-2026-09-21
//! [adr-014]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-014-separation-bodies-their-masses-and-their-descents-2026-09-17
//! [adr-165]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0165-an-unpowered-separation-in-hpr-sim.md
//! [adr-172]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0172-a-stage-s-first-burnout.md
//! [format]: https://hpr.fusionspace.co/format/ork.html#delays-and-ignition
//! [staging]: https://hpr.fusionspace.co/physics/staging.html

use std::collections::{BTreeMap, VecDeque};

use hpr_motor::Delay;
use serde::{Deserialize, Serialize};

use super::motors::{Ignition, IgnitionEvent, OrkMotor};
use super::recovery::{SeparationEvent, StageSeparation};

/// When a separation fires, in the terms of HPR Sim's flight triggers
/// (`hpr_sim::recovery::Trigger`, which this crate does not depend on).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum StagingTrigger {
    /// At a time after launch, s.
    Time {
        /// The time after launch, s.
        time_s: f64,
    },
    /// A delay after the burnout of the motor in a mount (the first tube's, for a cluster, whose
    /// tubes light together).
    Burnout {
        /// The mount's component id.
        mount: String,
        /// The delay after its burnout, s.
        delay_s: f64,
    },
}

/// A separation a configuration flies: where the stack comes apart and when. It is powered when
/// the part ahead of it has a motor burning or still to light then (the flight's test,
/// `hpr_sim::Separation::powered_at`), and otherwise the configuration's only separation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Staging {
    /// The last stage that stays with the nose; the stages after it drop away.
    pub after_stage: usize,
    /// When.
    pub trigger: StagingTrigger,
    /// When that is, s after launch: known before the flight.
    pub time_s: f64,
    /// Whether it may drop motors of its own stage still burning, as OpenRocket's first burnout of
    /// a stage drops the stage's other motors (the decision record on a stage's first burnout,
    /// [ADR-172][adr-172]): only a split under power timed from the burnout of one of the stage's
    /// mounts, with a motor lit in another, does. It says so even where they all burn out together
    /// by their curves, as a Monte Carlo draw stretches each mount's burn time by its own factor.
    /// The flight leaves the dropped thrust out of the dropped part's flight as a point.
    ///
    /// [adr-172]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0172-a-stage-s-first-burnout.md
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drops_burning: bool,
}

/// The indices of the motors in each of `stages` stages, in file order. A motor in no stage of the
/// rocket's is in none. Worked out once for a configuration, as every stage and motor asks.
fn motors_by_stage(motors: &[OrkMotor], stages: usize) -> Vec<Vec<usize>> {
    let mut by_stage = vec![Vec::new(); stages];
    for (index, motor) in motors.iter().enumerate() {
        if let Some(in_stage) = by_stage.get_mut(motor.stage) {
            in_stage.push(index);
        }
    }
    by_stage
}

/// The first motor in each mount, by its index.
fn first_in_mounts(motors: &[OrkMotor]) -> BTreeMap<&str, usize> {
    let mut first = BTreeMap::new();
    for (index, motor) in motors.iter().enumerate() {
        first.entry(motor.mount.as_str()).or_insert(index);
    }
    first
}

/// The first of stage `stage`'s motors, `in_stage`, where they all sit in one mount, `None` when it
/// holds none, or why there is no single such mount.
fn one_mount(
    motors: &[OrkMotor],
    in_stage: &[usize],
    stage: usize,
) -> Result<Option<usize>, String> {
    let Some(&first) = in_stage.first() else {
        return Ok(None);
    };
    // A mount holds one motor per configuration, so each other motor is another mount.
    let others = in_stage
        .iter()
        .filter(|&&i| motors[i].mount != motors[first].mount)
        .count();
    if others > 0 {
        return Err(format!(
            "stage {stage} holds motors in {} mounts, and which fires its charge first is not \
             measured",
            others + 1
        ));
    }
    Ok(Some(first))
}

/// The charge of a stage's motors, which lights the stage above: worked out once for a stage, as it
/// reads the motor's whole curve.
struct Charge {
    /// The motor whose charge it is ([`one_mount`]).
    mount: Result<Option<usize>, String>,
    /// How long after that motor's burnout it fires, s ([`charge_after_burnout_s`]); `None` for a
    /// motor with no delay in seconds.
    after_burnout_s: Option<Result<f64, String>>,
}

impl Charge {
    /// The charge of stage `stage`, whose motors are `in_stage`.
    fn of(motors: &[OrkMotor], in_stage: &[usize], stage: usize) -> Self {
        let mount = one_mount(motors, in_stage, stage);
        let motor = mount.as_ref().ok().and_then(|first| motors.get((*first)?));
        let after_burnout_s = motor.and_then(|motor| match motor.delay {
            Some(Delay::Seconds(charge_s)) => Some(charge_after_burnout_s(motor, charge_s)),
            _ => None,
        });
        Self {
            mount,
            after_burnout_s,
        }
    }
}

/// Each of `motors`' ignition in HPR Sim's terms, in their order, given the stage each stage hangs on
/// (`None` for a stage on the axis, [`hpr_design::ParallelStage`]); or, for each, why HPR Sim can't
/// light it as the file says ([`ignition`]).
///
/// A motor lit at the stage below's `burnout` waits on that stage's first burnout, as OpenRocket
/// 24.12 flies it ([ADR-172][adr-172], `first_burnout.py`'s probe): the first of its motors to
/// burn out, each at its ignition plus its curve's burn time, the first in the file on a tie (no
/// probe sets one). A stage in one mount needs no curve for it: its motor is its own first. With
/// none of a stage's motors lit, the first in the file stands for them: its burnout never comes
/// ([`never_lit`]). A motor waits only on stages further aft, so one pass from the tail forward
/// settles every stage's first burnout before any motor waits on it, each motor once.
///
/// [adr-172]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0172-a-stage-s-first-burnout.md
pub(super) fn ignitions(
    motors: &[OrkMotor],
    hung_on: &[Option<usize>],
) -> Vec<Result<hpr_design::Ignition, String>> {
    // Every motor is in one stage, so each entry is written below.
    let mut lit: Vec<Result<hpr_design::Ignition, String>> =
        vec![Ok(hpr_design::Ignition::Never); motors.len()];
    // Each motor's burnout, s after launch: `None` when it never lights.
    let mut out_s: Vec<Result<Option<f64>, String>> = vec![Ok(None); motors.len()];
    // Each stage's first burnout, by the motor's index: `None` when it holds no motor.
    let mut firsts: Vec<Result<Option<usize>, String>> = vec![Ok(None); hung_on.len()];
    let by_stage = motors_by_stage(motors, hung_on.len());
    let in_mounts = first_in_mounts(motors);
    let charges: Vec<Charge> = by_stage
        .iter()
        .enumerate()
        .map(|(stage, in_stage)| Charge::of(motors, in_stage, stage))
        .collect();
    for (stage, in_stage) in by_stage.iter().enumerate().rev() {
        for &i in in_stage {
            lit[i] = ignition(&motors[i], motors, hung_on, &firsts, &charges);
            let lit_s = match &lit[i] {
                Ok(hpr_design::Ignition::Launch) => Ok(Some(0.0)),
                Ok(hpr_design::Ignition::Time { time_s }) => Ok(Some(*time_s)),
                Ok(hpr_design::Ignition::Burnout { mount, delay_s }) => in_mounts
                    .get(mount.as_str())
                    .ok_or_else(|| format!("no motor sits in mount `{mount}`"))
                    .and_then(|&waited| out_s[waited].clone())
                    .map(|waited_s| waited_s.map(|waited_s| waited_s + delay_s)),
                Ok(hpr_design::Ignition::Never) => Ok(None),
                Ok(_) => Err(format!(
                    "{} lights at an event HPR Sim can't time",
                    motors[i].designation
                )),
                Err(why) => Err(why.clone()),
            };
            out_s[i] = lit_s.and_then(|lit_s| {
                lit_s
                    .map(|lit_s| burn_s(&motors[i]).map(|burn_s| lit_s + burn_s))
                    .transpose()
            });
        }
        let Some(&first) = in_stage.first() else {
            continue;
        };
        firsts[stage] = if in_stage
            .iter()
            .all(|&i| motors[i].mount == motors[first].mount)
        {
            Ok(Some(first))
        } else {
            in_stage
                .iter()
                .try_fold(None, |earliest: Option<(f64, usize)>, &i| {
                    Ok(match out_s[i].clone()? {
                        Some(at_s) if earliest.is_none_or(|(least_s, _)| at_s < least_s) => {
                            Some((at_s, i))
                        }
                        _ => earliest,
                    })
                })
                .map(|earliest| Some(earliest.map_or(first, |(_, i)| i)))
        };
    }
    // A motor in no stage of the rocket's waits on none of its stages.
    for i in (0..motors.len()).filter(|&i| motors[i].stage >= hung_on.len()) {
        lit[i] = ignition(&motors[i], motors, hung_on, &firsts, &charges);
    }
    lit
}

/// `delay_s`, or why it can't be flown: a delay is a time after its event.
fn delay(delay_s: f64, what: &str) -> Result<f64, String> {
    if delay_s.is_finite() && delay_s >= 0.0 {
        Ok(delay_s)
    } else {
        Err(format!(
            "its {what} delay, {delay_s} s, is not a time after its event"
        ))
    }
}

/// When `motor` lights in HPR Sim's terms, given every motor of its configuration, the stage each
/// stage hangs on (`None` for a stage on the axis, [`hpr_design::ParallelStage`]), the first
/// burnout of each stage aft of `motor`'s ([`ignitions`]) and each stage's [`Charge`]; or why HPR
/// Sim can't light it as the file says.
///
/// The stage below is the next stage on the axis: a parallel stage is beside its stage, not below
/// it. A motor in a parallel stage lights `automatic`ally as one in the stage it hangs on does, at
/// launch when that is the bottom stage, as OpenRocket 24.12 lights its parallel-booster
/// example's E12s with the core's I115W (`validation/fixtures/ork/openrocket-flights.json`); at
/// the stage below's events it is not lit (ADR-171).
fn ignition(
    motor: &OrkMotor,
    motors: &[OrkMotor],
    hung_on: &[Option<usize>],
    firsts: &[Result<Option<usize>, String>],
    charges: &[Charge],
) -> Result<hpr_design::Ignition, String> {
    let Ignition { event, delay_s } = &motor.ignition;
    let delay_s = delay(*delay_s, "ignition")?;
    let at = |time_s: f64| {
        if time_s == 0.0 {
            hpr_design::Ignition::Launch
        } else {
            hpr_design::Ignition::Time { time_s }
        }
    };
    let axial = |stage: usize| hung_on.get(stage).is_some_and(Option::is_none);
    let last_stage = (0..hung_on.len()).rev().find(|&stage| axial(stage));
    let carrier = hung_on.get(motor.stage).copied().flatten();
    if let Some(carrier) = carrier {
        return match event {
            IgnitionEvent::Launch => Ok(at(delay_s)),
            IgnitionEvent::Automatic if Some(carrier) == last_stage => Ok(at(delay_s)),
            IgnitionEvent::Never => Ok(hpr_design::Ignition::Never),
            IgnitionEvent::Other(word) => Err(format!("its ignition event `{word}` is not known")),
            _ => Err(format!(
                "it lights at `{}` in a parallel stage, which HPR Sim has no reading for",
                event.as_str()
            )),
        };
    }
    // The stage below's motor, or `None` in the bottom stage, which has no stage below: its event
    // never comes, and OpenRocket flies the motor unlit. Its first burnout's for a `burnout`,
    // its one mount's for a charge.
    let below = |at_burnout: bool| -> Result<Option<&OrkMotor>, String> {
        let Some(below) =
            (motor.stage.saturating_add(1)..hung_on.len()).find(|&stage| axial(stage))
        else {
            return Ok(None);
        };
        let first = if at_burnout {
            firsts.get(below).cloned()
        } else {
            charges.get(below).map(|charge| charge.mount.clone())
        };
        first
            .unwrap_or(Ok(None))?
            .and_then(|first| motors.get(first))
            .ok_or_else(|| {
                format!(
                    "it lights at `{}` of the stage below, and stage {below} holds no motor",
                    event.as_str(),
                )
            })
            .map(Some)
    };
    let ejection = || -> Result<hpr_design::Ignition, String> {
        let Some(below) = below(false)? else {
            return Ok(hpr_design::Ignition::Never);
        };
        let after_burnout_s = charges
            .get(below.stage)
            .and_then(|c| c.after_burnout_s.clone());
        match (&below.delay, after_burnout_s) {
            (_, Some(charge_s)) => Ok(hpr_design::Ignition::Burnout {
                mount: below.mount.clone(),
                delay_s: charge_s? + delay_s,
            }),
            // Plugged: no charge fires, and OpenRocket flies the motor unlit.
            (Some(Delay::Plugged), None) => Ok(hpr_design::Ignition::Never),
            _ => Err(format!(
                "it lights at the ejection charge of {} in the stage below, which states no \
                 delay",
                below.designation
            )),
        }
    };
    match event {
        IgnitionEvent::Launch => Ok(at(delay_s)),
        IgnitionEvent::Automatic if Some(motor.stage) == last_stage => Ok(at(delay_s)),
        IgnitionEvent::Automatic | IgnitionEvent::EjectionCharge => ejection(),
        IgnitionEvent::Burnout => Ok(below(true)?.map_or(hpr_design::Ignition::Never, |below| {
            hpr_design::Ignition::Burnout {
                mount: below.mount.clone(),
                delay_s,
            }
        })),
        IgnitionEvent::Never => Ok(hpr_design::Ignition::Never),
        IgnitionEvent::Other(word) => Err(format!("its ignition event `{word}` is not known")),
    }
}

/// How long `motor` burns, s.
fn burn_s(motor: &OrkMotor) -> Result<f64, String> {
    motor
        .curve
        .motor()
        .map(hpr_motor::SolidMotor::burnout_time_s)
        .ok_or_else(|| format!("{} has no thrust curve", motor.designation))
}

/// How long after `motor`'s burnout its ejection charge fires, s, for a delay of `charge_s`: a
/// delay runs from the burn's end, not the curve's last point
/// ([`hpr_motor::SolidMotor::charge_after_burnout_s`]). It is the curve's as the file has it: where
/// a dispersion stretches a motor's burn, a recovery device's charge moves with the stretched
/// tail and a stage's split or ignition by this one, apart by the tail times the stretch, 6 ms
/// at the catalog's median tail and a 9.2% stretch.
fn charge_after_burnout_s(motor: &OrkMotor, charge_s: f64) -> Result<f64, String> {
    let charge_s = delay(charge_s, "ejection")?;
    motor
        .curve
        .motor()
        .map(|curve| curve.charge_after_burnout_s(charge_s))
        .ok_or_else(|| format!("{} has no thrust curve", motor.designation))
}

/// When each of `motors` lights, s after launch, given their ignitions `lit` in the same order:
/// `None` for one that never lights ([`never_lit`]). Every other one is known before the flight: a
/// `.ork` lights a motor at a time, or at the burnout of a motor in the stage below, whose time is
/// known in turn.
fn ignition_times_s(
    motors: &[OrkMotor],
    lit: &[hpr_design::Ignition],
    burns_s: &[f64],
) -> Result<Vec<Option<f64>>, String> {
    let mounts: Vec<&str> = motors.iter().map(|motor| motor.mount.as_str()).collect();
    settle_times_s(&mounts, lit, burns_s)
}

/// [`ignition_times_s`] over the motors' mounts, `mounts`, in the same order as `lit` and
/// `burns_s`.
///
/// The times settle in the order the motors light one another: those lit at a time go into a
/// queue, and each one taken from it lights the motors waiting on its burnout, which join the
/// queue in turn. A motor lit by a mount's burnout waits on the mount's first motor, as OpenRocket
/// gives a mount one motor in a configuration. Each motor joins the queue at most once, so the cost
/// is linear in the motors but for the lookups by mount, `n log n`; the passes this replaced, one
/// for each link of a chain, each looking through every motor for the mount, cost `n³` on a long
/// chain (#1237).
fn settle_times_s(
    mounts: &[&str],
    lit: &[hpr_design::Ignition],
    burns_s: &[f64],
) -> Result<Vec<Option<f64>>, String> {
    let never = never_lit_in(mounts, lit);
    let mut times: Vec<Option<f64>> = vec![None; mounts.len()];
    let mut first: BTreeMap<&str, usize> = BTreeMap::new();
    for (index, mount) in mounts.iter().enumerate() {
        first.entry(mount).or_insert(index);
    }
    // The motors waiting on each motor's burnout, and the queue of motors whose time is known.
    let mut waiting: Vec<Vec<usize>> = vec![Vec::new(); mounts.len()];
    let mut queue = VecDeque::new();
    for index in 0..mounts.len() {
        if never[index] {
            continue;
        }
        match &lit[index] {
            hpr_design::Ignition::Launch => {
                times[index] = Some(0.0);
                queue.push_back(index);
            }
            hpr_design::Ignition::Time { time_s } => {
                times[index] = Some(*time_s);
                queue.push_back(index);
            }
            hpr_design::Ignition::Burnout { mount, .. } => {
                if let Some(&at) = first.get(mount.as_str()) {
                    waiting[at].push(index);
                }
            }
            _ => {}
        }
    }
    while let Some(at) = queue.pop_front() {
        let Some(time) = times[at] else {
            continue;
        };
        for index in std::mem::take(&mut waiting[at]) {
            if let hpr_design::Ignition::Burnout { delay_s, .. } = &lit[index]
                && times[index].is_none()
            {
                times[index] = Some(time + burns_s[at] + delay_s);
                queue.push_back(index);
            }
        }
    }
    if (0..mounts.len()).any(|index| times[index].is_none() && !never[index]) {
        return Err("a motor's ignition waits on one whose time is not known".to_owned());
    }
    Ok(times)
}

/// `lit`, the ignitions of `motors` in the same order, with each motor that never lights
/// ([`never_lit`]) written as [`hpr_design::Ignition::Never`]; or why the configuration can't be
/// flown: no motor of it lights.
pub(super) fn never_when_waiting_on_never(
    motors: &[OrkMotor],
    lit: Vec<hpr_design::Ignition>,
) -> Result<Vec<hpr_design::Ignition>, String> {
    let never = never_lit(motors, &lit);
    if never.iter().all(|&never| never) {
        return Err("no motor of it ever lights, so the rocket would not leave the pad".to_owned());
    }
    Ok(lit
        .into_iter()
        .zip(never)
        .map(|(ignition, never)| {
            if never {
                hpr_design::Ignition::Never
            } else {
                ignition
            }
        })
        .collect())
}

/// Whether each of `motors`, lit by `lit` in the same order, never lights: it is set so
/// ([`hpr_design::Ignition::Never`]), or lit by the burnout of a mount whose motors never light,
/// as HPR Sim's flight lights it.
fn never_lit(motors: &[OrkMotor], lit: &[hpr_design::Ignition]) -> Vec<bool> {
    let mounts: Vec<&str> = motors.iter().map(|motor| motor.mount.as_str()).collect();
    never_lit_in(&mounts, lit)
}

/// [`never_lit`] over the motors' mounts, `mounts`, in the same order as `lit`.
///
/// Each motor found never to light goes into a queue; taking it counts down its mount's motors
/// that may still light, and a mount with none left makes the motors waiting on its burnout never
/// light too. A burnout of a mount holding no motor never comes. Each motor joins the queue at
/// most once: `n log n` in the motors, where the passes this replaced cost `n³` on a long chain
/// (#1237).
fn never_lit_in(mounts: &[&str], lit: &[hpr_design::Ignition]) -> Vec<bool> {
    let mut never: Vec<bool> = lit
        .iter()
        .map(|ignition| *ignition == hpr_design::Ignition::Never)
        .collect();
    let mut lighting: BTreeMap<&str, usize> = BTreeMap::new();
    for mount in mounts {
        *lighting.entry(mount).or_default() += 1;
    }
    let mut waiting: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut queue = VecDeque::new();
    for index in 0..mounts.len() {
        if never[index] {
            queue.push_back(index);
        } else if let hpr_design::Ignition::Burnout { mount, .. } = &lit[index] {
            if lighting.contains_key(mount.as_str()) {
                waiting.entry(mount.as_str()).or_default().push(index);
            } else {
                never[index] = true;
                queue.push_back(index);
            }
        }
    }
    while let Some(index) = queue.pop_front() {
        let mount = mounts[index];
        let Some(left) = lighting.get_mut(mount) else {
            continue;
        };
        // Each motor joins the queue once, so a mount counts down once for each of its motors.
        *left = left.saturating_sub(1);
        if *left == 0 {
            for waiter in waiting.remove(mount).unwrap_or_default() {
                if !never[waiter] {
                    never[waiter] = true;
                    queue.push_back(waiter);
                }
            }
        }
    }
    never
}

/// The ignition of the motors in `stage` as a separation's trigger `delay_s` after it, when they
/// light together at a time or a burnout.
fn lit_at(
    lit: &[hpr_design::Ignition],
    in_stage: &[usize],
    stage: usize,
    delay_s: f64,
    what: &str,
) -> Result<StagingTrigger, String> {
    let mut ignitions = in_stage.iter().map(|&i| &lit[i]);
    let Some(first) = ignitions.next() else {
        return Err(format!(
            "it separates at {what}'s ignition, and stage {stage} holds no motor"
        ));
    };
    if ignitions.any(|other| other != first) {
        return Err(format!(
            "it separates at {what}'s ignition, and stage {stage}'s motors light at different times"
        ));
    }
    match first {
        hpr_design::Ignition::Launch => Ok(StagingTrigger::Time { time_s: delay_s }),
        hpr_design::Ignition::Time { time_s } => Ok(StagingTrigger::Time {
            time_s: time_s + delay_s,
        }),
        hpr_design::Ignition::Burnout {
            mount,
            delay_s: after_s,
        } => Ok(StagingTrigger::Burnout {
            mount: mount.clone(),
            delay_s: after_s + delay_s,
        }),
        hpr_design::Ignition::Never => Err(format!(
            "it separates at {what}'s ignition, which never comes"
        )),
        // The `.ork` reading never gives one, and a separation timed from the ignition that a
        // separation causes could never fire.
        _ => Err(format!(
            "it separates at {what}'s ignition, which waits on a separation"
        )),
    }
}

/// The separations configuration `id` flies, in the order they fire (from the tail
/// forward), none when it flies none, or why HPR Sim can't fly its stages as the file says. `motors`
/// are its motors and `lit` their ignitions, in order; `stages` is the count of the rocket's
/// stages.
pub(super) fn staging(
    id: &str,
    motors: &[OrkMotor],
    lit: &[hpr_design::Ignition],
    separations: &[StageSeparation],
    hung_on: &[Option<usize>],
) -> Result<Vec<Staging>, String> {
    let stages = hung_on.len();
    let never = never_lit(motors, lit);
    // A stage's own motors, when it holds some and none of them ever lights: a separation at
    // their burnout or ejection charge never comes, and OpenRocket keeps the stage on. A
    // parallel stage holding none keeps on too: OpenRocket 24.12 flies its parallel-booster
    // example's `[I115W-10; None]` with the boosters on to the ground (ADR-171).
    let by_stage = motors_by_stage(motors, stages);
    let unlit = |stage: usize| {
        let own = &by_stage[stage];
        let parallel = hung_on.get(stage).is_some_and(Option::is_some);
        (parallel || !own.is_empty()) && own.iter().all(|&i| never[i])
    };
    // Each stage's separation, the first of two: looked up, as every configuration asks for every
    // stage's.
    let mut of_stage: Vec<Option<&StageSeparation>> = vec![None; stages];
    for separation in separations {
        if let Some(first @ None) = of_stage.get_mut(separation.stage) {
            *first = Some(separation);
        }
    }
    let mut active = Vec::new();
    for (stage, separation) in of_stage.into_iter().enumerate().skip(1) {
        let setting = separation.map(|s| s.separation_in(id));
        match setting.and_then(|s| s.event.as_ref().map(|event| (event, s))) {
            Some((SeparationEvent::Never, _)) => {}
            Some((SeparationEvent::Burnout | SeparationEvent::Ejection, _)) if unlit(stage) => {}
            Some((event, setting)) => active.push((stage, event, setting)),
            None => return Err(format!("stage {stage} states no separation event")),
        }
    }
    let late = |event: &SeparationEvent| {
        matches!(
            event,
            SeparationEvent::Apogee | SeparationEvent::AltitudeDescending
        )
    };
    if let [(_, event, _)] = active.as_slice()
        && late(event)
    {
        // At or after apogee: the climb is the whole stack's, and the descent is not flown. That
        // assumes every motor is spent by apogee, which `cargo xtask ork-flights` checks of each
        // flight.
        return Ok(Vec::new());
    }
    if active.len() > 1
        && let Some((stage, ..)) = active.iter().find(|(_, event, _)| late(event))
    {
        return Err(format!(
            "{} stages separate, stage {stage} at or after apogee, and HPR Sim flies more than one \
             separation only under power",
            active.len()
        ));
    }
    let clock = Clock::of(motors, lit);
    // From the tail forward, as the stack drops them; each must come no earlier than the one
    // behind it, which holds its stages on until then.
    let mut flown: Vec<Staging> = Vec::with_capacity(active.len());
    for &(stage, event, setting) in active.iter().rev() {
        // The stage above a parallel stage is no stage: it hangs beside one.
        if hung_on.get(stage).is_some_and(Option::is_some)
            && matches!(event, SeparationEvent::UpperIgnition)
        {
            return Err(format!(
                "stage {stage}, a parallel stage, separates at `{}`, which HPR Sim has no reading for",
                event.as_str()
            ));
        }
        let clock = (&clock, by_stage.as_slice());
        let staging = separation(
            motors,
            lit,
            clock,
            (stage, active.len() == 1),
            event,
            setting,
        )?;
        if let Some(behind) = flown.last()
            && staging.time_s < behind.time_s
        {
            return Err(format!(
                "stage {stage} separates at {} s, before stage {} behind it does at {} s, while \
                 that stage still holds it",
                staging.time_s,
                behind.after_stage + 1,
                behind.time_s
            ));
        }
        flown.push(staging);
    }
    Ok(flown)
}

/// When a configuration's motors light and how long they burn: worked out once, as every
/// separation asks.
struct Clock<'a> {
    /// Each motor's burn time, s, and when it lights, s after launch (`None` when it never does);
    /// or why they aren't known.
    times: Result<MotorTimes, String>,
    /// The first motor in each mount.
    in_mounts: BTreeMap<&'a str, usize>,
}

/// Each motor's burn time, s, and when it lights, s after launch.
struct MotorTimes {
    burns_s: Vec<f64>,
    lit_s: Vec<Option<f64>>,
}

impl<'a> Clock<'a> {
    /// The clock of `motors`, lit by `lit` in the same order.
    fn of(motors: &'a [OrkMotor], lit: &[hpr_design::Ignition]) -> Self {
        let burns_s = motors.iter().map(burn_s).collect::<Result<Vec<_>, _>>();
        let times = burns_s.and_then(|burns_s| {
            ignition_times_s(motors, lit, &burns_s).map(|lit_s| MotorTimes { burns_s, lit_s })
        });
        Self {
            times,
            in_mounts: first_in_mounts(motors),
        }
    }
}

/// The separation at the boundary ahead of stage `stage` on `event`, or why HPR Sim can't fly it as
/// the file says. `clock` holds the motors' times, with each stage's motors. `alone` says it is the configuration's only one: only then may it come with
/// nothing ahead of it left to burn.
fn separation(
    motors: &[OrkMotor],
    lit: &[hpr_design::Ignition],
    (clock, by_stage): (&Clock<'_>, &[Vec<usize>]),
    (stage, alone): (usize, bool),
    event: &SeparationEvent,
    setting: &super::recovery::Separation,
) -> Result<Staging, String> {
    let delay_s = delay(setting.delay_s.unwrap_or(0.0), "separation")?;
    let own_motors = by_stage[stage].as_slice();
    let own = || {
        one_mount(motors, own_motors, stage)?
            .map(|first| &motors[first])
            .ok_or_else(|| format!("stage {stage} separates at its own motor, and holds none"))
    };
    let MotorTimes {
        burns_s,
        lit_s: times_s,
    } = clock.times.as_ref().map_err(Clone::clone)?;
    // The stage's first burnout (ADR-172): its lit motors' earliest, the first in the file on a
    // tie; `staging` lets through only a stage with a motor that lights.
    let first_out = || {
        if own_motors.is_empty() {
            return Err(format!(
                "stage {stage} separates at its own motor, and holds none"
            ));
        }
        own_motors
            .iter()
            .filter_map(|&i| times_s[i].map(|lit_s| (lit_s + burns_s[i], i)))
            .fold(
                None,
                |earliest: Option<(f64, usize)>, (out_s, i)| match earliest {
                    Some((least_s, _)) if least_s <= out_s => earliest,
                    _ => Some((out_s, i)),
                },
            )
            .map(|(_, i)| &motors[i])
            .ok_or_else(|| format!("stage {stage} separates at its own motor, and none lights"))
    };
    let trigger = match event {
        SeparationEvent::Apogee | SeparationEvent::AltitudeDescending => {
            return Err(format!(
                "stage {stage} separates at or after apogee, beside another separation"
            ));
        }
        SeparationEvent::Launch => StagingTrigger::Time { time_s: delay_s },
        SeparationEvent::Ignition => lit_at(lit, own_motors, stage, delay_s, "its own motor")?,
        SeparationEvent::UpperIgnition => {
            let above = by_stage[stage - 1].as_slice();
            lit_at(lit, above, stage - 1, delay_s, "the stage above")?
        }
        SeparationEvent::Burnout => StagingTrigger::Burnout {
            mount: first_out()?.mount.clone(),
            delay_s,
        },
        SeparationEvent::Ejection => {
            let own = own()?;
            match own.delay {
                Some(Delay::Seconds(charge_s)) => StagingTrigger::Burnout {
                    mount: own.mount.clone(),
                    delay_s: charge_after_burnout_s(own, charge_s)? + delay_s,
                },
                _ => {
                    return Err(format!(
                        "stage {stage} separates at the ejection charge of {}, which has none \
                         (plugged, or no delay given)",
                        own.designation
                    ));
                }
            }
        }
        SeparationEvent::AltitudeAscending => {
            return Err(format!(
                "stage {stage} separates at a height on the way up, which HPR Sim has no trigger for"
            ));
        }
        _ => {
            return Err(format!(
                "stage {stage} separates at `{}`, which HPR Sim has no trigger for",
                event.as_str()
            ));
        }
    };
    let time_s = match &trigger {
        StagingTrigger::Time { time_s } => *time_s,
        StagingTrigger::Burnout { mount, delay_s } => {
            let at = *clock
                .in_mounts
                .get(mount.as_str())
                .ok_or_else(|| format!("no motor sits in mount `{mount}`"))?;
            // The stage's motors light (`unlit` let through no other), so the time is known.
            let lit_s = times_s[at]
                .ok_or_else(|| format!("stage {stage} separates at a motor that never lights"))?;
            lit_s + burns_s[at] + delay_s
        }
    };
    // hpr's test, when the separation fires: the part ahead has a motor burning or still to
    // light, and the part behind has none (flight.rs). A motor that never lights does neither.
    let burning =
        |index: usize| times_s[index].is_some_and(|lit_s| lit_s + burns_s[index] > time_s);
    // With nothing ahead of it left to burn, the flight flies every part as a point with its
    // devices' drag alone from the split (ADR-014), which hands no sustainer on to another.
    let powered = (0..motors.len()).any(|i| motors[i].stage < stage && burning(i));
    if !alone && !powered {
        return Err(format!(
            "stage {stage} separates at {time_s} s with no motor ahead of it left to burn, beside \
             another separation. HPR Sim flies more than one separation only under power"
        ));
    }
    // At its stage's first burnout under power, the stage's other motors may still burn, as
    // OpenRocket's stage drops them there: the flight drops them burning, their thrust left out
    // of the part's descent (ADR-172). Each must have lit before the split; none still to light,
    // none in another stage, and none at any other split.
    let at_first_burnout = powered && matches!(event, SeparationEvent::Burnout);
    let dropped_burning =
        |i: usize, lit_s: f64| at_first_burnout && motors[i].stage == stage && lit_s < time_s;
    if let Some((behind, lit_s)) = (0..motors.len())
        .filter(|&i| motors[i].stage >= stage && burning(i))
        .filter_map(|i| times_s[i].map(|lit_s| (i, lit_s)))
        .find(|&(i, lit_s)| !dropped_burning(i, lit_s))
    {
        return Err(format!(
            "stage {stage} separates at {time_s} s, while {} behind it burns until {} s",
            motors[behind].designation,
            lit_s + burns_s[behind]
        ));
    }
    // hpr's flight fires a separation only once the rocket is off the rod (flight.rs), so one at
    // launch would come late.
    if time_s <= 0.0 {
        return Err(format!(
            "stage {stage} separates at launch, on the pad, where HPR Sim's flight fires no separation"
        ));
    }
    // It may drop them whenever it is timed from the burnout of one of the stage's mounts and
    // another lights a motor, not only when one burns past the split by the curves. Each mount's
    // burn time is drawn on its own in a Monte Carlo run, so two alike burn out together in no
    // sample, and the flight would refuse every one whose other motor is the later. A split at
    // the ignition above is so timed too where that waits on this stage's burnout.
    let drops_burning = match &trigger {
        StagingTrigger::Burnout { mount, .. } if powered => {
            own_motors.iter().any(|&i| motors[i].mount == *mount)
                && own_motors
                    .iter()
                    .any(|&i| motors[i].mount != *mount && times_s[i].is_some())
        }
        _ => false,
    };
    Ok(Staging {
        after_stage: stage - 1,
        trigger,
        time_s,
        drops_burning,
    })
}

#[cfg(test)]
mod tests {
    use hpr_design::Ignition;
    use proptest::prelude::*;

    use super::*;

    /// [`never_lit_in`] as it was before #1237: a pass for each motor, each looking through
    /// every motor for the mount a motor waits on. Kept to show the queue gives the same answer.
    fn never_lit_by_passes(mounts: &[&str], lit: &[Ignition]) -> Vec<bool> {
        let mut never: Vec<bool> = lit
            .iter()
            .map(|ignition| *ignition == Ignition::Never)
            .collect();
        for _ in 0..mounts.len() {
            let mut changed = false;
            for index in 0..mounts.len() {
                if never[index] {
                    continue;
                }
                if let Ignition::Burnout { mount, .. } = &lit[index] {
                    let mut in_mount = (0..mounts.len()).filter(|&i| mounts[i] == mount);
                    if in_mount.all(|i| never[i]) {
                        never[index] = true;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        never
    }

    /// [`settle_times_s`] as it was before #1237, on [`never_lit_by_passes`].
    fn settle_times_s_by_passes(
        mounts: &[&str],
        lit: &[Ignition],
        burns_s: &[f64],
    ) -> Result<Vec<Option<f64>>, String> {
        let never = never_lit_by_passes(mounts, lit);
        let mut times: Vec<Option<f64>> = vec![None; mounts.len()];
        for _ in 0..mounts.len() {
            let mut settled = false;
            for index in 0..mounts.len() {
                if times[index].is_some() || never[index] {
                    continue;
                }
                let time = match &lit[index] {
                    Ignition::Launch => Some(0.0),
                    Ignition::Time { time_s } => Some(*time_s),
                    Ignition::Burnout { mount, delay_s } => mounts
                        .iter()
                        .position(|m| *m == mount)
                        .and_then(|at| times[at].map(|time| time + burns_s[at] + delay_s)),
                    _ => None,
                };
                if time.is_some() {
                    times[index] = time;
                    settled = true;
                }
            }
            if !settled {
                break;
            }
        }
        if (0..mounts.len()).any(|index| times[index].is_none() && !never[index]) {
            return Err("a motor's ignition waits on one whose time is not known".to_owned());
        }
        Ok(times)
    }

    fn any_ignition(mounts: usize) -> impl Strategy<Value = Ignition> {
        prop_oneof![
            Just(Ignition::Launch),
            (0.0..5.0_f64).prop_map(|time_s| Ignition::Time { time_s }),
            (0..mounts + 1, 0.0..3.0_f64).prop_map(|(k, delay_s)| Ignition::Burnout {
                mount: format!("m{k}"),
                delay_s,
            }),
            Just(Ignition::Never),
        ]
    }

    proptest! {
        /// The queues give what the passes before #1237 gave, bit for bit: mounts of one or more
        /// motors, chains, cycles, burnouts of a mount holding no motor, and motors set never to
        /// light.
        #[test]
        fn the_queues_settle_as_the_passes_did(
            motors in (1..9_usize).prop_flat_map(|n| prop::collection::vec(
                (0..n.div_ceil(2), any_ignition(n.div_ceil(2)), 0.5..4.0_f64),
                n,
            )),
        ) {
            let names: Vec<String> = motors.iter().map(|(k, _, _)| format!("m{k}")).collect();
            let mounts: Vec<&str> = names.iter().map(String::as_str).collect();
            let lit: Vec<Ignition> = motors.iter().map(|(_, lit, _)| lit.clone()).collect();
            let burns_s: Vec<f64> = motors.iter().map(|(_, _, burn_s)| *burn_s).collect();
            prop_assert_eq!(never_lit_in(&mounts, &lit), never_lit_by_passes(&mounts, &lit));
            prop_assert_eq!(
                settle_times_s(&mounts, &lit, &burns_s),
                settle_times_s_by_passes(&mounts, &lit, &burns_s)
            );
        }
    }

    /// A chain of 4,096 motors, each lit 0.5 s after the burnout of the next and the last at
    /// launch, settles, each at the sum of the burns and delays after it; and a chain that ends
    /// on a motor never lit never lights. The passes before #1237 took a time cubic in its length.
    #[test]
    fn a_long_chain_settles() {
        let n = hpr_design::config::MAX_MOTORS;
        let names: Vec<String> = (0..n).map(|k| format!("m{k}")).collect();
        let mounts: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut lit: Vec<Ignition> = (0..n)
            .map(|k| Ignition::Burnout {
                mount: format!("m{}", k + 1),
                delay_s: 0.5,
            })
            .collect();
        lit[n - 1] = Ignition::Launch;
        let burns_s = vec![1.25; n];
        let times = settle_times_s(&mounts, &lit, &burns_s).unwrap();
        let mut want_s = 0.0;
        for k in (0..n).rev() {
            assert_eq!(times[k], Some(want_s), "motor {k}");
            want_s = want_s + 1.25 + 0.5;
        }
        lit[n - 1] = Ignition::Never;
        assert!(never_lit_in(&mounts, &lit).iter().all(|&never| never));
    }
}
