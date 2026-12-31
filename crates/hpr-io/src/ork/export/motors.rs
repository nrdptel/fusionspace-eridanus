//! The motors: each configuration, and each mount's motors, ignition and overhang, written as
//! [`super::super::motors`] reads them.
//!
//! **Configurations.** Each configuration `<rocket>` declared is written back as a
//! `<motorconfiguration configid="…">`, with `default="true"` on the default and its `<name>` when
//! it has one. A configuration only a mount names was not declared, so it is not declared here
//! either: its motor alone brings it back, as it did.
//!
//! **Stage flags.** OpenRocket lists each stage in a configuration as `<stage number="…"
//! active="…">`. The reader reads the number of a stage switched off, `active="false"`, so each of
//! those is written from the design, in its order. The number of a stage that flies it does not
//! read, so the file's own is kept in the design's [`super::super::Extensions`] as an attribute of
//! the flag, by its place; such a flag is written back at that place with `active="true"` alone,
//! and [`super::kept`] puts its number back on it. A design with nothing kept, such as one built
//! in code, gets no such flags: OpenRocket flies every stage a configuration does not switch off.
//!
//! **Mounts.** A mount's `<motor>`s are written in the order of the design's configurations, each
//! followed by its `<ignitionconfiguration>`, as OpenRocket 24.12 writes them. The design keeps
//! when each motor ignites in each configuration, not the mount's own default, so every motor is
//! given an `<ignitionconfiguration>` stating both its event and its delay, and the mount's own
//! `<ignitionevent>` and `<ignitiondelay>` say what all of its motors share, or OpenRocket's
//! default (`automatic`, no delay) when they differ. This is Loft lesson L67's second part: Loft
//! wrote the ignition at the mount alone, so every configuration took the same one.
//!
//! **Delays.** A plugged motor is written `none`, which is what the reader reads as plugged, and
//! never `0`, which is a charge at burnout: Loft lesson L67's first part. A RASP file's `0`, zero
//! or plugged, is written `none` too, with a warning ([`warnings`]).
//!
//! **What the written file flies.** A design holds its motors twice: HPR Sim flies the rocket's
//! configurations, and the file is written from the motors the `.ork` was read with. A design
//! edited by hand can change one and not the other, so the reader's own steps are run on what the
//! file holds, and each configuration HPR Sim flies is compared with the one the file would be
//! read back as, motor by motor in every field HPR Sim flies; each difference is warned of
//! ([`warnings`], #1240).
//!
//! **Curves.** A motor names its curve by manufacturer, designation and digest; those are written
//! as read, so reading the file again with the same attachments and supplied curves finds the same
//! curve. Nothing is written about the curve itself.

use std::collections::{BTreeMap, BTreeSet};

use hpr_design::MountedMotor;
use hpr_design::tree::Component;
use hpr_motor::Delay;

use super::super::Design;
use super::super::document::Element;
use super::super::extensions::{Counter, configuration_key};
use super::super::motors::{
    Airframe, Curve, Ignition, MotorConfiguration, OrkMotor, flown, flyable, hung_on,
};
use super::super::warning::{Warning, WarningKind};
use super::xml::{self, Build as _};

/// The tags the rocket itself carries for its motors: one `<motorconfiguration>` per
/// configuration it declared.
pub(super) fn rocket(design: &Design) -> Vec<Element> {
    let mut seen = Counter::default();
    let kept = kept_in_configurations(design);
    design
        .motors
        .configurations
        .iter()
        .filter(|configuration| configuration.declared)
        .map(|configuration| {
            // The step of its `<motorconfiguration>` in a kept path, as the extension counts it.
            let key = configuration_key("motorconfiguration", &configuration.id);
            let index = seen.next(&key);
            let at = format!("openrocket/rocket/@{key}[{index}]");
            let inside = kept.get(at.as_str());
            let flying = flying_flags(design, inside, configuration.inactive_stages.len());
            motor_configuration(configuration, &flying)
        })
        .collect()
}

/// A declared configuration's `<motorconfiguration>`, with a flag that flies at each place in
/// `flying`.
fn motor_configuration(configuration: &MotorConfiguration, flying: &BTreeSet<usize>) -> Element {
    let mut element = xml::element("motorconfiguration");
    element.with_attribute("configid", configuration.id.clone());
    if configuration.default {
        element.with_attribute("default", "true");
    }
    if !configuration.name.is_empty() {
        element.leaf("name", configuration.name.clone());
    }
    for flag in stage_flags(&configuration.inactive_stages, flying) {
        let mut stage = xml::element("stage");
        match flag {
            Flag::Off(number) => {
                if let Some(number) = number {
                    stage.with_attribute("number", number.to_string());
                }
                stage.with_attribute("active", xml::flag(false));
            }
            Flag::On => {
                stage.with_attribute("active", xml::flag(true));
            }
        }
        element.push(stage);
    }
    element
}

/// A `<stage>` flag of a configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flag {
    /// A stage switched off, with its number (`None` where the file gave none).
    Off(Option<u32>),
    /// A stage that flies; its number, if it had one, is kept in the design's extensions.
    On,
}

/// What the design keeps inside one of the rocket's tags.
#[derive(Default)]
struct KeptInside {
    /// How many tags and attributes.
    count: usize,
    /// The places of the `<stage>`s in it whose number is kept.
    stages: Vec<usize>,
}

/// What the design keeps inside each of the rocket's own tags, by the tag's path: looked up by
/// each `<motorconfiguration>`, so that the time doesn't grow with the configurations times what
/// is kept.
fn kept_in_configurations(design: &Design) -> BTreeMap<&str, KeptInside> {
    let kept = &design.extensions.x_openrocket;
    let mut inside: BTreeMap<&str, KeptInside> = BTreeMap::new();
    let tags = kept.tags.iter().map(|kept| (kept.at.as_str(), false));
    let attributes = kept
        .attributes
        .iter()
        .map(|kept| (kept.at.as_str(), kept.name == "number"));
    for (at, number) in tags.chain(attributes) {
        let Some((_, rest)) = at
            .strip_prefix("openrocket/rocket/@")
            .and_then(|step| step.split_once('/'))
        else {
            continue;
        };
        let on = inside.entry(&at[..at.len() - rest.len() - 1]).or_default();
        on.count += 1;
        let stage = rest
            .strip_prefix("@stage[")
            .and_then(|rest| rest.strip_suffix(']')?.parse::<usize>().ok())
            .filter(|_| number);
        on.stages.extend(stage);
    }
    inside
}

/// The places among the `<stage>` flags of a `<motorconfiguration>`, which switches off `inactive`
/// stages, where the file had a flag whose number the design keeps, in `inside`: a stage that
/// flies.
///
/// A place is only believed as far as there could be flags to fill it: one for each stage
/// switched off, each thing kept in the configuration, and each stage the rocket has or keeps.
/// A design edited or built by hand could say `@stage[2000000]`; the number kept there then has
/// no place, and the splice warns of it, rather than two million flags being written.
fn flying_flags(design: &Design, inside: Option<&KeptInside>, inactive: usize) -> BTreeSet<usize> {
    let Some(inside) = inside else {
        return BTreeSet::new();
    };
    let most = inactive
        .saturating_add(inside.count)
        .saturating_add(design.rocket.stages.len())
        .saturating_add(design.extensions.x_openrocket.parts.len());
    inside
        .stages
        .iter()
        .copied()
        .filter(|&place| place < most)
        .collect()
}

/// The `<stage>` flags of a configuration that switches off `inactive` and had a flag that flies
/// at each place in `flying`.
///
/// Each flag that flies goes back at its place, so the number kept for it goes back on it; the
/// switched-off stages fill the other places in their order, keeping repeats and missing numbers,
/// since the reader keeps all three. A place before the last flying one that neither fills is a
/// flag that left no trace in the design, one that flies with no number: it is written as one.
fn stage_flags(inactive: &[Option<u32>], flying: &BTreeSet<usize>) -> Vec<Flag> {
    let mut off = inactive.iter();
    // `flying_flags` bounds every place well below `usize::MAX`; saturating says so anyway.
    let last = flying.last().map_or(0, |last| last.saturating_add(1));
    let mut flags = Vec::with_capacity(inactive.len() + flying.len());
    for place in 0.. {
        if flying.contains(&place) {
            flags.push(Flag::On);
        } else if let Some(&number) = off.next() {
            flags.push(Flag::Off(number));
        } else if place < last {
            flags.push(Flag::On);
        } else {
            break;
        }
    }
    flags
}

/// Each mount's motors by the mount's id, each with its configuration's id, in the design's order of
/// configurations: a configuration's first in the mount, as the reader keeps one motor per
/// configuration and mount. Read once for the whole file, so that writing the mounts doesn't take
/// time by the mounts times the configurations.
pub(super) fn by_mount(design: &Design) -> BTreeMap<&str, Vec<(&str, &OrkMotor)>> {
    let mut mounts: BTreeMap<&str, Vec<(&str, &OrkMotor)>> = BTreeMap::new();
    for configuration in &design.motors.configurations {
        let mut filled = BTreeSet::new();
        for motor in &configuration.motors {
            if filled.insert(motor.mount.as_str()) {
                mounts
                    .entry(&motor.mount)
                    .or_default()
                    .push((&configuration.id, motor));
            }
        }
    }
    mounts
}

/// The `<motormount>` of `component`, if it is a motor mount, with its motors of `by_mount`.
pub(super) fn mount(
    by_mount: &BTreeMap<&str, Vec<(&str, &OrkMotor)>>,
    component: &Component,
) -> Option<Element> {
    let spec = component.motor_mount.as_ref()?;
    let motors = by_mount
        .get(component.id.as_str())
        .map_or(&[][..], Vec::as_slice);
    let default = shared_ignition(motors);
    let mut element = xml::element("motormount");
    element
        .leaf("ignitionevent", default.event.as_str())
        .number("ignitiondelay", default.delay_s)
        .number("overhang", spec.overhang_m);
    for &(id, motor) in motors {
        element.push(self::motor(id, motor));
        let mut ignition = xml::element("ignitionconfiguration");
        ignition
            .with_attribute("configid", id)
            .leaf("ignitionevent", motor.ignition.event.as_str())
            .number("ignitiondelay", motor.ignition.delay_s);
        element.push(ignition);
    }
    Some(element)
}

/// The ignition every one of `motors` has, or OpenRocket's default when they differ or there are
/// none: the mount's own, which each configuration's `<ignitionconfiguration>` then states again.
fn shared_ignition(motors: &[(&str, &OrkMotor)]) -> Ignition {
    match motors.split_first() {
        Some(((_, first), rest)) if rest.iter().all(|(_, m)| m.ignition == first.ignition) => {
            first.ignition.clone()
        }
        _ => Ignition::default(),
    }
}

/// The `<motor>` of configuration `id`, in OpenRocket's order of tags.
fn motor(id: &str, motor: &OrkMotor) -> Element {
    let mut element = xml::element("motor");
    element.with_attribute("configid", id);
    if let Some(kind) = &motor.kind {
        element.leaf("type", kind.clone());
    }
    element.leaf("manufacturer", motor.manufacturer.clone());
    if let Some(digest) = &motor.digest {
        element.leaf("digest", digest.clone());
    }
    element
        .leaf("designation", motor.designation.clone())
        .maybe_number("diameter", motor.diameter_m)
        .maybe_number("length", motor.length_m);
    if let Some(delay) = motor.delay {
        element.leaf("delay", self::delay(delay));
    }
    element.maybe_number("nozzleexitdiameter", motor.nozzle_exit_diameter_m);
    element
}

/// A `<delay>`'s text: `none` for a plugged motor, the seconds for a charge.
///
/// A `.ork` never reads as [`Delay::ZeroOrPlugged`], which a RASP `.eng` file's `0` means and a
/// document can state; a design holding one is written `none`, plugged, which is what most such files mean
/// (`docs/format/eng.md`), rather than `0`, which a `.ork` reads as a charge at burnout. Any
/// setting that is not a number of seconds is written the same way: a `.ork` has no other word.
fn delay(delay: Delay) -> String {
    match delay {
        Delay::Seconds(seconds) => xml::number(seconds),
        _ => "none".to_owned(),
    }
}

/// What a `.ork` written from `design` flies or holds differently from what HPR Sim flies, each a
/// warning (#1240):
///
/// - **A second motor in one mount.** A `.ork` holds one motor a configuration and mount
///   ([`mount`]): the first is written and the rest are left out.
/// - **A delay of zero or plugged.** A document can state [`Delay::ZeroOrPlugged`], as a RASP
///   file's `0` means; it is written `none`, plugged ([`delay`]), so a device set to open on the
///   motor's charge never opens in OpenRocket. A charge at burnout needs a delay of 0 s.
/// - **A motor in no mount.** A motor is written only into the motor mount it names
///   ([`mount`]); one naming a part that is no motor mount of the rocket is left out.
/// - **A digest or a nozzle exit another curve has** ([`stale`]), as an edit that swaps a motor and
///   not its digest leaves.
/// - **The two lists of motors.** HPR Sim flies [`hpr_design::Rocket::configurations`]; the file
///   is written from [`super::super::Motors::configurations`]. Each configuration HPR Sim flies
///   is set beside the one the file would be read back as: the reader's own
///   [`flyable`] and [`flown`] run on what the file holds (its first motor in each mount, each in
///   the stage its mount is in), with the design's separations and an airframe read whole. A
///   configuration one list holds and the other doesn't, one the file's reader would not fly, or
///   a mount whose motor differs in any field HPR Sim flies (designation, thrust curve, case
///   size, ejection delay, ignition, failed tubes) is warned of. A design read from a `.ork` and
///   left unedited gets none: the reader built its flown list by the same two functions.
pub(super) fn warnings(design: &Design) -> Vec<Warning> {
    let mut warnings = Vec::new();
    let mut warn = |id: &str, message: String| {
        warnings.push(Warning::new(
            format!("configuration `{id}`"),
            WarningKind::Dropped,
            message,
        ));
    };
    // The stage each parallel stage hangs on, as the reader finds it.
    let hung_on = hung_on(&design.rocket);
    let mounts = mount_stages(&design.rocket);
    // What the file holds of each configuration: the first motor in each motor mount, each in its
    // mount's stage, which is all the reader reads back.
    let mut held: Vec<MotorConfiguration> = Vec::new();
    for configuration in &design.motors.configurations {
        let id = configuration.id.as_str();
        let mut file = configuration.clone();
        file.motors.clear();
        let mut firsts: BTreeMap<&str, &str> = BTreeMap::new();
        for motor in &configuration.motors {
            if let Some(first) = firsts.get(motor.mount.as_str()) {
                warn(
                    id,
                    format!(
                        "`motors.configurations` puts a second motor, `{}`, in mount `{}`; a \
                         `.ork` holds one motor a mount, so only the first, `{first}`, is \
                         written, and OpenRocket flies the mount with it alone",
                        motor.designation, motor.mount
                    ),
                );
                continue;
            }
            firsts.insert(&motor.mount, &motor.designation);
            let Some(&stage) = mounts.get(motor.mount.as_str()) else {
                warn(
                    id,
                    format!(
                        "`motors.configurations` puts `{}` in mount `{}`, which is no motor mount \
                         of the rocket, so the `.ork` leaves it out",
                        motor.designation, motor.mount
                    ),
                );
                continue;
            };
            if motor.delay == Some(Delay::ZeroOrPlugged) {
                warn(
                    id,
                    format!(
                        "`{}` in mount `{}` has an ejection delay of zero or plugged, as a RASP \
                         file's `0` can mean; a `.ork` has no word for it, so it is written \
                         `none`, plugged, and a device set to open on the motor's charge never \
                         opens in OpenRocket. For a charge at burnout, give a delay of 0 s in \
                         both `rocket.configurations` and `motors.configurations`",
                        motor.designation, motor.mount
                    ),
                );
            }
            if let Some(said) = stale(motor) {
                warn(id, said);
            }
            let mut motor = motor.clone();
            motor.stage = stage;
            file.motors.push(motor);
        }
        held.push(file);
    }
    // Looked up by id, the first of two alike, so that the time doesn't grow with the square of the
    // configurations.
    let mut held_by_id: BTreeMap<&str, &MotorConfiguration> = BTreeMap::new();
    for file in &held {
        held_by_id.entry(&file.id).or_insert(file);
    }
    let airframe = Airframe {
        incomplete: None,
        separations: &design.recovery.separations,
    };
    for flies in &design.rocket.configurations {
        let id = flies.id.as_str();
        let Some(&file) = held_by_id.get(id) else {
            warn(
                id,
                "HPR Sim flies this configuration, from `rocket.configurations`, but \
                 `motors.configurations`, which the `.ork` is written from, holds none of that \
                 id, so the file has no such configuration"
                    .to_owned(),
            );
            continue;
        };
        let read = match flyable(file, &hung_on, airframe) {
            Ok((lit, _)) => flown(file, lit),
            Err(out) => {
                warn(
                    id,
                    format!(
                        "HPR Sim flies this configuration, from `rocket.configurations`, but the \
                         `.ork` written from `motors.configurations` would not be flown when read \
                         again: {}",
                        out.message
                    ),
                );
                continue;
            }
        };
        // One motor a mount: `held` kept the first of each.
        let back_in: BTreeMap<&str, &MountedMotor> =
            read.motors.iter().map(|m| (m.mount.as_str(), m)).collect();
        for mounted in &flies.motors {
            let Some(&back) = back_in.get(mounted.mount.as_str()) else {
                warn(
                    id,
                    format!(
                        "HPR Sim flies `{}` in mount `{}`, from `rocket.configurations`, but \
                         `motors.configurations`, which the `.ork` is written from, puts no \
                         motor there",
                        mounted.designation, mounted.mount
                    ),
                );
                continue;
            };
            let differs = differences(mounted, back);
            if !differs.is_empty() {
                warn(
                    id,
                    format!(
                        "in mount `{}`, `rocket.configurations`, which HPR Sim flies, has `{}`, \
                         {}, which {}; `motors.configurations`, which the `.ork` is written \
                         from, has `{}`, {}, which {}. They differ in {}. Make the same edit in \
                         both lists; to fly another motor in the `.ork`, change it in OpenRocket \
                         and convert that `.ork` again",
                        mounted.mount,
                        mounted.designation,
                        said_delay(mounted.delay),
                        said_ignition(&mounted.ignition),
                        back.designation,
                        said_delay(back.delay),
                        said_ignition(&back.ignition),
                        differs.join(", "),
                    ),
                );
            }
        }
        let flown_in: BTreeSet<&str> = flies.motors.iter().map(|m| m.mount.as_str()).collect();
        for back in &read.motors {
            if !flown_in.contains(back.mount.as_str()) {
                warn(
                    id,
                    format!(
                        "the `.ork` is written from `motors.configurations` with `{}` in mount \
                         `{}`, where `rocket.configurations`, which HPR Sim flies, has no motor",
                        back.designation, back.mount
                    ),
                );
            }
        }
    }
    let flying: BTreeSet<&str> = design
        .rocket
        .configurations
        .iter()
        .map(|c| c.id.as_str())
        .collect();
    for written in &design.motors.configurations {
        let flies = flying.contains(written.id.as_str());
        if written.left_out.is_none() && !written.motors.is_empty() && !flies {
            warn(
                &written.id,
                "the `.ork` is written with this configuration and its motors, from \
                 `motors.configurations`, but `rocket.configurations`, which HPR Sim flies, \
                 holds none of that id"
                    .to_owned(),
            );
        }
    }
    warnings
}

/// The stage of each motor mount of `rocket` by its id, the one part [`mount`] writes a motor into:
/// the first stage's, for an id two mounts have.
fn mount_stages(rocket: &hpr_design::Rocket) -> BTreeMap<&str, usize> {
    fn hold<'a>(components: &'a [Component], stage: usize, mounts: &mut BTreeMap<&'a str, usize>) {
        for component in components {
            if component.motor_mount.is_some() {
                mounts.entry(&component.id).or_insert(stage);
            }
            hold(&component.children, stage, mounts);
        }
    }
    let mut mounts = BTreeMap::new();
    for (index, stage) in rocket.stages.iter().enumerate() {
        hold(&stage.components, index, &mut mounts);
    }
    mounts
}

/// What HPR Sim flies of `flies` that the motor read back, `back`, has differently, in words.
fn differences(flies: &MountedMotor, back: &MountedMotor) -> Vec<&'static str> {
    let mut differs = Vec::new();
    if flies.designation != back.designation {
        differs.push("its designation");
    }
    if flies.motor != back.motor {
        differs.push("its thrust curve or masses");
    }
    if flies.diameter_m != back.diameter_m || flies.length_m != back.length_m {
        differs.push("its case size");
    }
    if flies.delay != back.delay {
        differs.push("its ejection delay");
    }
    if flies.ignition != back.ignition {
        differs.push("when it lights");
    }
    if flies.failed_tubes != back.failed_tubes {
        differs.push("its failed tubes, which a `.ork` can't hold");
    }
    differs
}

/// A motor's ejection delay in words, for a warning.
fn said_delay(delay: Option<Delay>) -> String {
    match delay {
        Some(Delay::Seconds(seconds)) => format!("ejection delay {} s", xml::number(seconds)),
        Some(Delay::Plugged) => "plugged".to_owned(),
        Some(Delay::ZeroOrPlugged) => "ejection delay zero or plugged".to_owned(),
        None => "no ejection delay given".to_owned(),
        Some(other) => format!("ejection delay {other:?}"),
    }
}

/// A time to the millisecond, s: one worked out from an ejection charge has as many digits as the
/// motor's thrust curve gives it.
fn to_ms(time_s: f64) -> f64 {
    (time_s * 1e3).round() / 1e3
}

/// When a motor lights, in words, for a warning.
fn said_ignition(ignition: &hpr_design::Ignition) -> String {
    match ignition {
        hpr_design::Ignition::Launch => "lights at launch".to_owned(),
        hpr_design::Ignition::Time { time_s } => format!("lights at {} s", xml::number(*time_s)),
        hpr_design::Ignition::Burnout { mount, delay_s } => {
            format!(
                "lights {} s after mount `{mount}` burns out",
                xml::number(to_ms(*delay_s))
            )
        }
        hpr_design::Ignition::Separation { delay_s } => format!(
            "lights {} s after its stage separates",
            xml::number(to_ms(*delay_s))
        ),
        hpr_design::Ignition::Never => "never lights".to_owned(),
        other => format!("lights {other:?}"),
    }
}

/// What `motor`'s tags say of its thrust curve that the curve it holds doesn't, or `None`: the
/// digest, OpenRocket's key for the curve, and the nozzle exit's diameter. The `.ork` is written
/// with the tags, so it reads back with another curve or nozzle than the design flies. A digest
/// in no table of the catalog's files can't be told from a right one.
fn stale(motor: &OrkMotor) -> Option<String> {
    let another = |digest: &str| match &motor.curve {
        Curve::Embedded { entry, .. } => *entry != format!("thrustcurves/{digest}.rse"),
        Curve::Supplied { digest: own, .. } => own != digest,
        Curve::Catalog { simfile_id, .. } => {
            let files = hpr_motor::openrocket_curves::files_for(digest);
            !files.is_empty() && !files.contains(simfile_id)
        }
        Curve::Unresolved { .. } => false,
    };
    // The digest first: another curve's nozzle may differ too.
    if let Some(digest) = motor.digest.as_deref().filter(|digest| another(digest)) {
        return Some(format!(
            "`{}` in mount `{}` keeps the digest `{digest}`, which names another thrust curve than \
             the one it holds. The `.ork` is written with it, so a program that finds a curve by \
             its digest flies the other one. Change the digest too, or take it out",
            motor.designation, motor.mount
        ));
    }
    let stated_m = motor.nozzle_exit_diameter_m.filter(|d| 0.5 * d > 0.0);
    let flown_m = motor
        .curve
        .motor()?
        .nozzle()
        .map(|nozzle| 2.0 * nozzle.exit_radius_m);
    (flown_m != stated_m).then(|| {
        format!(
            "`{}` in mount `{}` has another nozzle exit in its thrust curve than its \
             `nozzle_exit_diameter_m`, which the `.ork` is written with",
            motor.designation, motor.mount
        )
    })
}

#[cfg(test)]
pub(super) mod tests {
    //! Each hook's tags put in place of the ones the file was read from, and the file read again:
    //! the motors, the recovery and the rocket come back the same. The designs are invented.

    use hpr_design::tree::Component;

    use super::super::super::document::{Document, Element, Node};
    use super::super::super::extensions::tag_key;
    use super::super::super::motors::{CaseSize, Curve, IgnitionEvent, SuppliedCurves};
    use super::super::super::{Design, OrkFile, design_with, read};
    use super::super::recovery::{self, ConfigurationOrder};
    use super::*;

    /// The tags a parachute's or streamer's deployment and drag are read from.
    const RECOVERY_TAGS: [&str; 5] = [
        "cd",
        "deployevent",
        "deployaltitude",
        "deploydelay",
        "deploymentconfiguration",
    ];

    /// The tags a stage's separation is read from.
    const SEPARATION_TAGS: [&str; 4] = [
        "separationevent",
        "separationaltitude",
        "separationdelay",
        "separationconfiguration",
    ];

    /// A motor swapped by hand in both lists of motors under the digest it was read with is warned of:
    /// the `.ork` names the old thrust curve, and a program that finds one by its digest flies it.
    #[test]
    fn a_motor_swapped_in_both_lists_under_the_old_digest_is_warned_of() {
        let mut curves = supplied();
        let thrust =
            hpr_motor::ThrustCurve::new(vec![0.0, 0.05, 1.0, 1.1], vec![0.0, 40.0, 40.0, 0.0])
                .unwrap();
        let old = hpr_motor::SolidMotor::from_envelope(thrust, 0.029, 0.114, 0.025, 0.1).unwrap();
        let case = CaseSize {
            diameter_m: 0.029,
            length_m: 0.114,
        };
        curves.insert("feedf00d", case, old).unwrap();
        let xml = two_stage().replace(
            "<designation>F15</designation>",
            "<digest>feedf00d</digest><designation>F15</designation>",
        );
        let (original, _, _) = round_trip(&xml, &curves);
        assert!(warnings(&original).is_empty(), "{:?}", warnings(&original));
        let new = original
            .motors
            .configurations
            .iter()
            .flat_map(|c| &c.motors)
            .find(|m| m.designation == "G80X")
            .unwrap()
            .clone();
        let mut swapped = original.clone();
        let flies = &mut swapped.rocket.configurations[0];
        let (id, mount) = (flies.id.clone(), flies.motors[0].mount.clone());
        flies.motors[0].designation.clone_from(&new.designation);
        flies.motors[0].motor = new.curve.motor().unwrap().clone();
        (flies.motors[0].diameter_m, flies.motors[0].length_m) = (0.029, 0.124);
        let file = swapped
            .motors
            .configurations
            .iter_mut()
            .find(|c| c.id == id)
            .unwrap();
        let written = file.motors.iter_mut().find(|m| m.mount == mount).unwrap();
        written.designation.clone_from(&new.designation);
        written.curve = new.curve.clone();
        (written.diameter_m, written.length_m) = (new.diameter_m, new.length_m);
        let said = warnings(&swapped);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0].message.contains("keeps the digest `feedf00d`"),
            "{said:?}"
        );
    }

    /// Each kind of curve is held to the digest its motor states, and any to its nozzle exit. A
    /// digest in no table can't be told from a right one, and a motor with no curve says nothing.
    #[test]
    fn a_curve_is_held_to_its_motors_digest_and_nozzle_exit() {
        let (original, _, _) = round_trip(&two_stage(), &supplied());
        let motor = original
            .motors
            .configurations
            .iter()
            .flat_map(|c| &c.motors)
            .find(|m| m.designation == "G80X")
            .unwrap();
        let flown = Box::new(motor.curve.motor().unwrap().clone());
        let said = |digest: Option<&str>, curve: Curve, exit_m: Option<f64>| {
            let mut motor = motor.clone();
            motor.digest = digest.map(str::to_owned);
            motor.curve = curve;
            motor.nozzle_exit_diameter_m = exit_m;
            stale(&motor)
        };
        let embedded = || Curve::Embedded {
            entry: "thrustcurves/0a1b2c3d.rse".to_owned(),
            motor: flown.clone(),
        };
        assert_eq!(said(Some("0a1b2c3d"), embedded(), None), None);
        assert_eq!(said(None, embedded(), None), None);
        let another = said(Some("feedf00d"), embedded(), None).unwrap();
        assert!(another.contains("keeps the digest `feedf00d`"), "{another}");
        // The first entry of the committed table: the Ellis Mountain J330's file.
        let (digest, file) = (
            "000ea56772964127875b73391fc1892d",
            "5f4294d20002e900000000ad",
        );
        let catalog = |simfile_id: &str| Curve::Catalog {
            motor_id: "a motor's".to_owned(),
            simfile_id: simfile_id.to_owned(),
            motor: flown.clone(),
        };
        assert_eq!(said(Some(digest), catalog(file), None), None);
        assert!(said(Some(digest), catalog("another file's"), None).is_some());
        assert_eq!(said(Some("in no table"), catalog(file), None), None);
        // This curve has no nozzle, so a stated exit is another's.
        let nozzle = said(Some("0a1b2c3d"), embedded(), Some(0.012)).unwrap();
        assert!(nozzle.contains("another nozzle exit"), "{nozzle}");
        // Another curve's digest is told first.
        let both = said(Some("feedf00d"), embedded(), Some(0.012)).unwrap();
        assert!(both.contains("keeps the digest `feedf00d`"), "{both}");
        assert_eq!(said(Some("0a1b2c3d"), embedded(), Some(0.0)), None);
        // One with a nozzle is held to its exit's diameter, twice the radius the curve keeps.
        let with_nozzle = || Curve::Embedded {
            entry: "thrustcurves/0a1b2c3d.rse".to_owned(),
            motor: Box::new(
                (*flown)
                    .clone()
                    .with_nozzle(hpr_motor::Nozzle {
                        exit_radius_m: 0.006,
                        throat_radius_m: None,
                        reference_pressure_pa: None,
                    })
                    .unwrap(),
            ),
        };
        assert_eq!(said(Some("0a1b2c3d"), with_nozzle(), Some(0.012)), None);
        for exit_m in [None, Some(0.006), Some(0.024)] {
            assert!(said(Some("0a1b2c3d"), with_nozzle(), exit_m).is_some());
        }
        let none = Curve::Unresolved {
            why: crate::ork::NoCurve::NotFound,
            reason: "none".to_owned(),
        };
        assert_eq!(said(Some("feedf00d"), none, Some(0.012)), None);
    }

    /// The component with id `id` anywhere in `design`'s rocket.
    pub(in super::super) fn component<'a>(design: &'a Design, id: &str) -> &'a Component {
        find(design, id).expect("the component is in the rocket")
    }

    /// The component with id `id` anywhere in `design`'s rocket, if there is one.
    fn find<'a>(design: &'a Design, id: &str) -> Option<&'a Component> {
        fn among<'a>(components: &'a [Component], id: &str) -> Option<&'a Component> {
            components.iter().find_map(|c| {
                if c.id == id {
                    Some(c)
                } else {
                    among(&c.children, id)
                }
            })
        }
        design
            .rocket
            .stages
            .iter()
            .find_map(|stage| among(&stage.components, id))
    }

    /// The component `element` was read as, by its `<id>`, or `None` for a part the rocket does
    /// not hold, such as one inside a pod, whose tags stay as they were.
    fn read_as<'a>(design: &'a Design, element: &Element) -> Option<&'a Component> {
        find(design, element.child("id")?.text().trim())
    }

    /// Takes `element`'s children called one of `names` out, and returns where the first of them
    /// was (the end when there was none).
    fn without(element: &mut Element, names: &[&str]) -> usize {
        let named =
            |child: &Node| matches!(child, Node::Element(e) if names.contains(&e.name.as_str()));
        let first = element.children.iter().position(named);
        element.children.retain(|child| !named(child));
        first.unwrap_or(element.children.len())
    }

    /// Puts `tags` into `element` at child `at`.
    fn insert(element: &mut Element, at: usize, tags: Vec<Element>) {
        element
            .children
            .splice(at..at, tags.into_iter().map(Node::Element));
    }

    /// Replaces, under `element`, every tag the motors and recovery readers read with what the
    /// hooks write for `design`. `stage` counts the stages met so far.
    fn splice(design: &Design, element: &mut Element, stage: &mut usize) {
        match element.name.as_str() {
            "rocket" => {
                let at = without(element, &["motorconfiguration"]);
                insert(element, at, rocket(design));
            }
            "stage" => {
                let index = *stage;
                *stage += 1;
                let written = design
                    .rocket
                    .stages
                    .get(index)
                    .map(|s| recovery::stage(design, &ConfigurationOrder::of(design), index, s))
                    .unwrap_or_default();
                let at = without(element, &SEPARATION_TAGS);
                insert(element, at, written);
            }
            "parachute" | "streamer" => {
                if let Some(part) = read_as(design, element) {
                    let written = recovery::device(design, &ConfigurationOrder::of(design), part);
                    let at = without(element, &RECOVERY_TAGS);
                    insert(element, at, written);
                }
            }
            _ => {}
        }
        if element.child("motormount").is_some()
            && let Some(part) = read_as(design, element)
        {
            let written = mount(&by_mount(design), part);
            let at = without(element, &["motormount"]);
            insert(element, at, written.into_iter().collect());
        }
        for child in &mut element.children {
            // A configuration's `<stage>` flags are not stages.
            if let Node::Element(child) = child
                && child.name != "motorconfiguration"
            {
                splice(design, child, stage);
            }
        }
    }

    /// Puts each stage flag's kept number back on the flag at its place, as the export's splicing
    /// of what was kept does. Everything else kept is still in the document, which the hooks' tags
    /// are spliced into rather than written from nothing.
    fn numbers_back(design: &Design, root: &mut Element) {
        for attribute in &design.extensions.x_openrocket.attributes {
            // `…/@motorconfiguration(id)[k]/@stage[f]`, or with no id where the file named none.
            let Some((key, configuration, flag)) = attribute
                .at
                .strip_prefix("openrocket/rocket/@")
                .and_then(|rest| rest.split_once("]/@stage["))
                .and_then(|(step, flag)| {
                    let (key, configuration) = step.split_once('[')?;
                    Some((key, configuration, flag))
                })
                .filter(|(key, _, _)| {
                    *key == "motorconfiguration" || key.starts_with("motorconfiguration(")
                })
            else {
                continue;
            };
            let (Ok(configuration), Some(Ok(flag))) = (
                configuration.parse::<usize>(),
                flag.strip_suffix(']').map(str::parse::<usize>),
            ) else {
                continue;
            };
            let on = nth(root, "rocket", 0)
                .and_then(|rocket| {
                    rocket
                        .children
                        .iter_mut()
                        .filter_map(|child| match child {
                            Node::Element(e) if tag_key(e) == key => Some(e),
                            _ => None,
                        })
                        .nth(configuration)
                })
                .and_then(|element| nth(element, "stage", flag));
            if let Some(on) = on
                && on
                    .attributes
                    .iter()
                    .all(|(name, _)| *name != attribute.name)
            {
                on.with_attribute(&attribute.name, attribute.value.clone());
            }
        }
    }

    /// The `n`-th child of `element` called `name`.
    fn nth<'a>(element: &'a mut Element, name: &str, n: usize) -> Option<&'a mut Element> {
        element
            .children
            .iter_mut()
            .filter_map(|child| match child {
                Node::Element(e) if e.name == name => Some(e),
                _ => None,
            })
            .nth(n)
    }

    /// Reads `xml` with `supplied`, puts every hook's tags in place of the file's own, and reads
    /// it again; returns both designs and the spliced file's text.
    pub(in super::super) fn round_trip(
        xml: &str,
        supplied: &SuppliedCurves,
    ) -> (Design, Design, String) {
        let mut file: OrkFile = read(xml.as_bytes()).expect("a readable design").value;
        let original = design_with(&file, supplied).value;
        splice(&original, &mut file.document.root, &mut 0);
        numbers_back(&original, &mut file.document.root);
        let text = file.document.to_xml();
        let again = design_with(&read(text.as_bytes()).expect("readable").value, supplied).value;
        (original, again, text)
    }

    /// `element` as XML text, to look for what was written.
    pub(in super::super) fn text(element: &Element) -> String {
        let mut root = xml::element("x");
        root.push(element.clone());
        let whole = Document {
            version: super::super::SCHEMA,
            creator: None,
            root,
        }
        .to_xml();
        let start = whole.find("<x version=\"1.10\">").expect("the wrapper") + 18;
        let end = whole.rfind("</x>").expect("the wrapper's end");
        whole[start..end].trim().to_owned()
    }

    /// Asserts `again` is `original`, naming the first line of their JSON that differs.
    pub(in super::super) fn assert_same<T: serde::Serialize + PartialEq>(original: &T, again: &T) {
        if original == again {
            return;
        }
        let json = |value: &T| serde_json::to_string_pretty(value).expect("serializable");
        let (was, is) = (json(original), json(again));
        let line = was
            .lines()
            .zip(is.lines())
            .enumerate()
            .find(|(_, (a, b))| a != b)
            .map(|(n, (a, b))| format!("line {n}: `{a}` became `{b}`"))
            .unwrap_or_else(|| "a different length".to_owned());
        panic!("read back differently at {line}");
    }

    /// A synthetic motor no catalog lists, for a curve supplied by digest.
    fn synthetic() -> hpr_motor::SolidMotor {
        let thrust =
            hpr_motor::ThrustCurve::new(vec![0.0, 0.05, 1.0, 1.1], vec![0.0, 80.0, 80.0, 0.0])
                .expect("a valid curve");
        hpr_motor::SolidMotor::from_envelope(thrust, 0.029, 0.124, 0.05, 0.14)
            .expect("a valid motor")
    }

    /// An Estes F15 for configuration `config`, with `delay` as its `<delay>`.
    fn f15(config: &str, delay: &str) -> String {
        format!(
            "<motor configid='{config}'><type>single</type><manufacturer>Estes</manufacturer>\
             <designation>F15</designation><diameter>0.029</diameter><length>0.114</length>\
             <delay>{delay}</delay></motor>"
        )
    }

    /// An invented two-stage design: a sustainer mount with a motor in five configurations, each
    /// lit its own way, one of them declared nowhere, one flying a supplied curve and one with no
    /// curve at all; a booster with a clustered mount and a mount in its body tube; a parachute
    /// with its drag left to OpenRocket and its deployment changed for two configurations; a
    /// streamer with a stated drag; and a booster that separates one way by default and two
    /// others per configuration.
    pub(in super::super) fn two_stage() -> String {
        let sustainer_mount = format!(
            "<ignitionevent>ejectioncharge</ignitionevent><ignitiondelay>0.25</ignitiondelay>\
             <overhang>0.0125</overhang>{}\
             <ignitionconfiguration configid='a'><ignitionevent>burnout</ignitionevent>\
             </ignitionconfiguration>{}\
             <ignitionconfiguration configid='b'><ignitionevent>launch</ignitionevent>\
             <ignitiondelay>1.5</ignitiondelay></ignitionconfiguration>{}\
             <motor configid='d'><type>reload</type><manufacturer>Nobody</manufacturer>\
             <digest>0a1b2c3d</digest><designation>G80X</designation><diameter>0.029</diameter>\
             <length>0.124</length><delay>7</delay></motor>\
             <motor configid='e'><manufacturer>Nobody</manufacturer><digest>feedface</digest>\
             <designation>Z9</designation><delay>none</delay></motor>",
            f15("a", "none"),
            f15("b", "4"),
            f15("c", "0.0"),
        );
        let booster_cluster = format!(
            "<ignitionevent>launch</ignitionevent><overhang>0.003</overhang>{}{}",
            f15("a", "3"),
            f15("b", "none")
        );
        let booster_body = format!(
            "<overhang>0.0</overhang><ignitionevent>never</ignitionevent>{}",
            f15("c", "none")
        );
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Invented</name>
    <motorconfiguration configid="a" default="true"><name>Pair</name>
      <stage number="0" active="true"/><stage number="1" active="true"/></motorconfiguration>
    <motorconfiguration configid="b"/>
    <motorconfiguration configid="c"><stage number="1" active="false"/></motorconfiguration>
    <motorconfiguration configid="e"><name>Unknown motor</name></motorconfiguration>
    <subcomponents>
      <stage><name>Sustainer</name><id>upper</id><subcomponents>
        <nosecone><name>Nose</name><id>nose</id>
          <material type="bulk" density="1000.0">Plastic</material>
          <length>0.15</length><thickness>0.002</thickness><shape>ogive</shape>
          <aftradius>0.02</aftradius></nosecone>
        <bodytube><name>Body</name><id>upper-body</id>
          <material type="bulk" density="680.0">Cardboard</material>
          <length>0.5</length><thickness>0.001</thickness><radius>0.02</radius>
          <subcomponents>
            <innertube><name>Mount</name><id>upper-mmt</id>
              <material type='bulk' density='680.0'>Cardboard</material>
              <axialoffset method='bottom'>0.0</axialoffset><length>0.2</length>
              <outerradius>0.0152</outerradius><thickness>0.0005</thickness>
              <motormount>{sustainer_mount}</motormount></innertube>
            <parachute><name>Main</name><id>main</id>
              <axialoffset method='top'>0.05</axialoffset><packedlength>0.05</packedlength>
              <packedradius>0.01</packedradius><cd>auto</cd>
              <material type='surface' density='0.067'>Ripstop nylon</material>
              <deployevent>apogee</deployevent><deploydelay>1.0</deploydelay>
              <deploymentconfiguration configid='b'><deployevent>altitude</deployevent>
                <deployaltitude>152.4</deployaltitude></deploymentconfiguration>
              <deploymentconfiguration configid='a'><deploydelay>2</deploydelay>
                </deploymentconfiguration>
              <diameter>0.6</diameter><linecount>6</linecount><linelength>0.5</linelength>
              <linematerial type='line' density='0.0018'>Elastic cord</linematerial></parachute>
            <streamer><name>Streamer</name><id>streamer</id>
              <axialoffset method='top'>0.1</axialoffset><packedlength>0.04</packedlength>
              <packedradius>0.01</packedradius><cd>0.45</cd>
              <material type='surface' density='0.067'>Ripstop nylon</material>
              <deployevent>ejection</deployevent><deployaltitude>200.0</deployaltitude>
              <deploydelay>0.0</deploydelay>
              <striplength>1.2</striplength><stripwidth>0.08</stripwidth></streamer>
          </subcomponents></bodytube>
      </subcomponents></stage>
      <stage><name>Booster</name><id>lower</id>
        <separationevent>burnout</separationevent><separationdelay>0.25</separationdelay>
        <separationconfiguration configid="a"><separationevent>ejection</separationevent>
          </separationconfiguration>
        <separationconfiguration configid="c"><separationevent>altitudeascending</separationevent>
          <separationaltitude>300.5</separationaltitude></separationconfiguration>
        <subcomponents>
        <bodytube><name>Booster body</name><id>lower-body</id>
          <material type="bulk" density="680.0">Cardboard</material>
          <length>0.3</length><thickness>0.001</thickness><radius>0.02</radius>
          <motormount>{booster_body}</motormount>
          <subcomponents>
            <innertube><name>Cluster</name><id>cluster-mmt</id>
              <material type='bulk' density='680.0'>Cardboard</material>
              <axialoffset method='bottom'>0.0</axialoffset><length>0.2</length>
              <outerradius>0.0152</outerradius><thickness>0.0005</thickness>
              <clusterconfiguration>3-ring</clusterconfiguration>
              <motormount>{booster_cluster}</motormount></innertube>
          </subcomponents></bodytube>
      </subcomponents></stage>
    </subcomponents></rocket>
</openrocket>"#
        )
    }

    /// The curves supplied for the invented design: one for the `G80X`'s digest.
    pub(in super::super) fn supplied() -> SuppliedCurves {
        let mut supplied = SuppliedCurves::new("the test's curves");
        supplied
            .insert(
                "0a1b2c3d",
                CaseSize {
                    diameter_m: 0.029,
                    length_m: 0.124,
                },
                synthetic(),
            )
            .expect("a valid case");
        supplied
    }

    /// #1240: a `.ork` written from a design whose two lists of motors disagree, or that holds what
    /// a `.ork` can't, is warned of, each case once but the motor in no mount, which gives two; an
    /// unedited design is not.
    #[test]
    fn a_design_whose_written_motors_differ_from_what_flies_is_warned_of() {
        let (original, _, _) = round_trip(&two_stage(), &supplied());
        assert!(warnings(&original).is_empty(), "{:?}", warnings(&original));
        let flown = &original.rocket.configurations[0];
        let (id, mount) = (flown.id.clone(), flown.motors[0].mount.clone());
        let at = format!("configuration `{id}`");
        let said = |design: &Design| -> Vec<String> {
            warnings(design)
                .into_iter()
                .map(|w| format!("{}: {}", w.at, w.message))
                .collect()
        };
        let only = |design: &Design, wanted: &[&str]| {
            let said = said(design);
            assert_eq!(said.len(), 1, "{said:?}");
            assert!(said[0].starts_with(&format!("{at}: ")), "{said:?}");
            for wanted in wanted {
                assert!(said[0].contains(wanted), "{wanted}: {said:?}");
            }
            // Through the writer itself, as `hpr convert` writes the file: the same one warning.
            let written: Vec<_> = super::super::document(design)
                .warnings
                .into_iter()
                .filter(|w| w.at == at)
                .collect();
            assert_eq!(written.len(), 1, "{written:?}");
            assert!(written[0].message.contains(wanted[0]), "{written:?}");
        };
        fn written_of<'a>(design: &'a mut Design, id: &str) -> &'a mut MotorConfiguration {
            design
                .motors
                .configurations
                .iter_mut()
                .find(|c| c.id == id)
                .unwrap()
        }

        // A delay changed where HPR Sim flies it, and not in the motors the file is written from.
        let mut delayed = original.clone();
        delayed.rocket.configurations[0].motors[0].delay = Some(Delay::Seconds(8.0));
        only(
            &delayed,
            &[
                &format!("in mount `{mount}`, `rocket.configurations`, which HPR Sim flies"),
                "ejection delay 8 s",
                "They differ in its ejection delay.",
            ],
        );
        // The motor's name changed in the other list.
        let mut renamed = original.clone();
        written_of(&mut renamed, &id).motors[0].designation = "K185W".to_owned();
        only(
            &renamed,
            &["has `K185W`", "They differ in its designation."],
        );
        // The thrust curve changed where HPR Sim flies it, under the same name.
        let other = original
            .motors
            .configurations
            .iter()
            .flat_map(|c| &c.motors)
            .filter_map(|m| m.curve.motor())
            .find(|m| **m != flown.motors[0].motor)
            .expect("a second curve")
            .clone();
        let mut recurved = original.clone();
        recurved.rocket.configurations[0].motors[0].motor = other;
        only(&recurved, &["They differ in its thrust curve or masses."]);
        // The case resized where HPR Sim flies it.
        let mut resized = original.clone();
        resized.rocket.configurations[0].motors[0].diameter_m *= 2.0;
        only(&resized, &["They differ in its case size."]);
        // A motor-out study: a `.ork` lights every tube.
        let mut failed = original.clone();
        failed.rocket.configurations[0].motors[0].failed_tubes = vec![0];
        only(&failed, &["They differ in its failed tubes"]);
        // Its ignition changed where HPR Sim flies it.
        let mut timed = original.clone();
        timed.rocket.configurations[0].motors[0].ignition =
            hpr_design::Ignition::Time { time_s: 2.0 };
        only(
            &timed,
            &["which lights at 2 s", "They differ in when it lights."],
        );
        // A configuration HPR Sim flies that the file won't hold, and one it holds HPR Sim won't fly.
        let mut missing = original.clone();
        missing.motors.configurations.retain(|c| c.id != id);
        only(
            &missing,
            &["holds none of that id, so the file has no such"],
        );
        let mut extra = original.clone();
        extra.rocket.configurations.remove(0);
        only(
            &extra,
            &["`rocket.configurations`, which HPR Sim flies, holds none"],
        );
        // One the file holds, but whose reader would not fly it: a stage switched off.
        let mut off = original.clone();
        written_of(&mut off, &id).inactive_stages = vec![Some(1)];
        only(
            &off,
            &["would not be flown when read again: it flies without stage"],
        );
        // A motor HPR Sim flies that the file won't hold, and one the file holds HPR Sim won't fly:
        // the upper stage's, so the booster still flies alone.
        let mut fewer = original.clone();
        written_of(&mut fewer, &id)
            .motors
            .retain(|m| m.mount != mount);
        only(
            &fewer,
            &[&format!("in mount `{mount}`"), "puts no motor there"],
        );
        let mut unflown = original.clone();
        unflown.rocket.configurations[0]
            .motors
            .retain(|m| m.mount != mount);
        only(
            &unflown,
            &[&format!("in mount `{mount}`, where"), "has no motor"],
        );
        // The booster's left out instead: the upper stage, lit at its burnout, can't be lit.
        let booster = flown.motors.last().unwrap().mount.clone();
        let mut unlit = original.clone();
        written_of(&mut unlit, &id)
            .motors
            .retain(|m| m.mount != booster);
        only(
            &unlit,
            &[
                "would not be flown when read again",
                "can't be lit as written",
            ],
        );

        // A second motor in one mount: the file holds the first alone.
        let mut doubled = original.clone();
        let written = written_of(&mut doubled, &id);
        let mut second = written.motors[0].clone();
        second.designation = "K185W".to_owned();
        written.motors.push(second);
        only(&doubled, &["puts a second motor, `K185W`, in mount"]);
        // A delay of zero or plugged, in both lists alike, is written plugged.
        let mut zero = original.clone();
        zero.rocket.configurations[0].motors[0].delay = Some(Delay::ZeroOrPlugged);
        let written = written_of(&mut zero, &id);
        let first = written
            .motors
            .iter_mut()
            .find(|m| m.mount == mount)
            .unwrap();
        first.delay = Some(Delay::ZeroOrPlugged);
        only(&zero, &["has an ejection delay of zero or plugged"]);
        // A motor in a part that is no motor mount is left out, so the mount HPR Sim flies is
        // empty in the file.
        let mut ghost = original.clone();
        let written = written_of(&mut ghost, &id);
        let first = written
            .motors
            .iter_mut()
            .find(|m| m.mount == mount)
            .unwrap();
        first.mount = "ghost".to_owned();
        let said_ghost = said(&ghost);
        assert_eq!(said_ghost.len(), 2, "{said_ghost:?}");
        assert!(
            said_ghost[0].contains("mount `ghost`, which is no motor mount of the rocket"),
            "{said_ghost:?}"
        );
        assert!(
            said_ghost[1].contains(&format!("in mount `{mount}`"))
                && said_ghost[1].contains("puts no motor there"),
            "{said_ghost:?}"
        );
        // The stage a motor states is never read: the reader finds it from the mount, so even one
        // past every stage is neither warned of nor a crash.
        let mut staged = original.clone();
        for motor in &mut written_of(&mut staged, &id).motors {
            motor.stage = usize::MAX;
        }
        assert!(warnings(&staged).is_empty(), "{:?}", warnings(&staged));
    }

    /// Every configuration, each mount's motors, their ignitions per configuration, a plugged
    /// delay, a charge at burnout, a configuration only a mount names, a switched-off stage, a
    /// cluster, a motor with no curve and one whose curve its digest supplies all read back the
    /// same from what the hooks write.
    #[test]
    fn the_motors_read_back_the_same() {
        let (original, again, _) = round_trip(&two_stage(), &supplied());
        let ids: Vec<&str> = original
            .motors
            .configurations
            .iter()
            .map(|c| c.id.as_str())
            .collect();
        assert_eq!(ids, ["a", "b", "c", "e", "d"], "the design is as meant");
        assert!(
            original.motors.configurations[4]
                .motors
                .iter()
                .any(|m| matches!(m.curve, Curve::Supplied { .. })),
            "the supplied curve is used"
        );
        let flown: Vec<&str> = original
            .rocket
            .configurations
            .iter()
            .map(|c| c.id.as_str())
            .collect();
        // Two configurations fly, so the rocket's own configurations are compared too.
        assert_eq!(flown, ["a", "b"]);
        assert_same(&original.motors, &again.motors);
        assert_same(&original.rocket, &again.rocket);
        assert_same(&original.recovery, &again.recovery);
        // The numbers of the stages that fly were kept, and go back on the flags written for them.
        assert_same(&original.extensions, &again.extensions);
        assert_same(&original, &again);
    }

    /// Loft lesson L67: a plugged motor is written `none`, not `0`; each configuration's ignition
    /// is written in that configuration; and the mount's own default is what its motors share, or
    /// OpenRocket's when they differ.
    #[test]
    fn plugged_delays_and_ignitions_are_written_per_configuration() {
        let file = read(two_stage().as_bytes()).expect("readable").value;
        let design = design_with(&file, &supplied()).value;
        let upper =
            text(&mount(&by_mount(&design), component(&design, "upper-mmt")).expect("a mount"));
        let compact: String = upper.split_whitespace().collect();
        assert!(compact.contains("<delay>none</delay>"), "{upper}");
        assert!(compact.contains("<delay>0</delay>"), "{upper}");
        for (config, event, delay) in [
            ("a", "burnout", "0.25"),
            ("b", "launch", "1.5"),
            ("c", "ejectioncharge", "0.25"),
            ("d", "ejectioncharge", "0.25"),
        ] {
            let written = format!(
                "<ignitionconfigurationconfigid=\"{config}\">\
                 <ignitionevent>{event}</ignitionevent><ignitiondelay>{delay}</ignitiondelay>\
                 </ignitionconfiguration>"
            );
            assert!(compact.contains(&written), "{config}: {upper}");
        }
        assert!(
            compact.contains("<ignitionevent>automatic</ignitionevent>"),
            "{upper}"
        );

        // Every motor in the booster's body lights the same way, so that is the mount's own.
        let body =
            text(&mount(&by_mount(&design), component(&design, "lower-body")).expect("a mount"));
        assert!(
            body.contains("<ignitionevent>never</ignitionevent>"),
            "{body}"
        );
        // A tube that holds no motor writes no mount.
        assert!(mount(&by_mount(&design), component(&design, "upper-body")).is_none());
    }

    /// The stage flags put each flying one back at its place and fill the others with what was
    /// switched off, in its order and with its gaps; a place before the last flying one that
    /// neither fills is a flag that flies.
    #[test]
    fn stage_flags_keep_every_place() {
        use Flag::{Off, On};
        let places = |places: &[usize]| places.iter().copied().collect::<BTreeSet<_>>();
        assert_eq!(
            stage_flags(&[Some(1)], &places(&[0, 2])),
            [On, Off(Some(1)), On]
        );
        assert_eq!(
            stage_flags(&[Some(2), None, Some(0), Some(2)], &places(&[1])),
            [Off(Some(2)), On, Off(None), Off(Some(0)), Off(Some(2))]
        );
        assert_eq!(
            stage_flags(&[Some(0)], &places(&[3])),
            [Off(Some(0)), On, On, On]
        );
        assert_eq!(stage_flags(&[], &places(&[])), []);
    }

    /// A switched-off stage with no number, repeated numbers and an ignition event hpr does not
    /// know all read back as they were read.
    #[test]
    fn unusual_flags_and_events_are_written_as_read() {
        let xml = two_stage()
            .replace(
                r#"<stage number="1" active="false"/>"#,
                r#"<stage number="1" active="false"/><stage active="false"/>
                   <stage number="1" active="false"/><stage number="x" active="false"/>"#,
            )
            .replace(
                "<ignitionevent>burnout</ignitionevent>",
                "<ignitionevent>whenever</ignitionevent>",
            );
        let (original, again, _) = round_trip(&xml, &supplied());
        assert_eq!(
            original.motors.configurations[0].motors[0].ignition.event,
            IgnitionEvent::Other("whenever".to_owned())
        );
        assert_eq!(
            original.motors.configurations[2].inactive_stages,
            [Some(1), None, Some(1), None]
        );
        assert_same(&original.motors, &again.motors);
        assert_same(&original.rocket, &again.rocket);
    }
}
