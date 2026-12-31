//! The rocket: its stages, the body components stacked in them, and the parts on and inside each
//! of those, written as [`super::super::component`] and [`super::super::attached`] read them.
//!
//! Each tag is the one those readers ask for, under its newest name, with the value the design
//! holds, so that reading the written rocket gives back the same rocket. Four things take more
//! than writing a number down.
//!
//! - **A reader that converts a value** is inverted so the value reads back bit for bit: an angle
//!   is degrees in the file and radians in the design, an ogive's shape parameter is the
//!   reciprocal of the design's radius ratio, and a rail button's offset is moved by its radius.
//!   [`preimage`] finds a number the reader turns into exactly the design's, the shortest decimal
//!   that does when there is one.
//! - **One design part can come from several tags**: a tube coupler, an engine block and an inner
//!   tube are all an inner tube; a bulkhead is a centering ring with no bore; a nose cone turned
//!   round is a transition to a point. The tag written is the one the file had, when what the
//!   design keeps of that file says so (a kept tag or attribute of the part names its path), and
//!   otherwise the plainest that reads back the same.
//! - **What the design keeps but does not model** is put back by [`super::kept`], at paths that
//!   count every part the file had. So each part here is written at the path it was read from:
//!   the kept parts' places among their siblings are left free for them.
//! - **What is kept on a part follows the part**, found by its id
//!   ([`super::super::OpenRocketExtension::owners`]), not by its place: a design edited since
//!   can hold another part where it was. Each kept thing's path is moved to where its part is
//!   written, and what was kept on a part the design no longer has, or one written as another
//!   kind of part, is left out with a warning rather than put on the part now in its place.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use hpr_design::fins::{FinCrossSection, FinPlanform, FinSet, TubeFinSet};
use hpr_design::parts::{
    BodyTube, CenteringRing, InnerTube, LaunchLug, NoseCone, Packing, PodSet, RailButton, Shoulder,
    Transition,
};
use hpr_design::shapes::NoseShape;
use hpr_design::solids::Wall;
use hpr_design::tree::{
    AutoDimension, Component, DragOverride, Overrides, Part, Position, ReferenceDiameter, Stage,
};
use hpr_design::{Density, Material};

use super::super::Design;
use super::super::attached::cluster_pattern;
use super::super::component::{
    overrides as read_overrides, stage_overrides as read_stage_overrides,
};
use super::super::document::Element;
use super::super::extensions::{Kept, KeptAttribute, OpenRocketExtension, part_steps, tag_key};
use super::super::left_out::{Around, Counted, Covered, Lean, NOTHING_DEPENDS, nothing_depends};
use super::super::motors::OrkMotor;
use super::super::value::finite;
use super::super::value::{Dimension, OVERRIDE_FLAGS, Values};
use super::super::warning::{Warning, WarningKind};
use super::xml::{self, Build as _};
use super::{motors, recovery};

/// The path of the rocket element, which every part's path starts with.
const ROCKET: &str = "openrocket/rocket";

/// The `<rocket>` element for `design`, and what the design keeps at the paths it goes back to
/// in it, for [`super::kept::splice`]: each thing kept on a part moved to where that part is
/// written, and neither what the design now states replaces nor what was kept on a part it no
/// longer has ([`Writer::rebased`]).
pub(super) fn rocket(
    design: &Design,
    warnings: &mut Vec<Warning>,
) -> (Element, OpenRocketExtension) {
    let mut writer = Writer::new(design, warnings);
    let rocket = writer.rocket();
    let kept = writer.rebased();
    (rocket, kept)
}

/// What is kept on one part, each in the order kept ([`Writer::held`]).
#[derive(Default)]
struct Held<'a> {
    /// The parts kept among its own.
    parts: Vec<&'a Kept>,
    /// The tags kept, in it or in a tag of it.
    tags: Vec<&'a Kept>,
    /// The attributes kept, on it or on a tag in it.
    attributes: Vec<&'a KeptAttribute>,
}

/// Where a part something kept lies on was written ([`Writer::placed`]).
enum Placed {
    /// At this path, as the tag it was read from.
    At(String),
    /// At this path, as another tag than it was read from, so what was kept on it is left out.
    Other {
        /// The path it was written at.
        at: String,
        /// The tag it was written as.
        name: String,
    },
}

/// Writes the rocket, knowing where the kept parts go and which part tags the file had.
struct Writer<'a> {
    /// The design written.
    design: &'a Design,
    /// What the design keeps of the file it was read from.
    kept: &'a OpenRocketExtension,
    /// For what is kept on no named part ([`Self::owners`]), as in a document written before the
    /// parts were named: the path of every element such a thing lies in or is, that is, the kept
    /// parts' own paths and every part above a kept part, tag or attribute. A part written at
    /// one of these is the tag its path names.
    known: BTreeSet<String>,
    /// The path each stage and part something kept lies on was read at, by its id
    /// ([`OpenRocketExtension::owners`]): the first, for an id named twice.
    owners: BTreeMap<&'a str, &'a str>,
    /// The id of the part read at each of those paths: the first, for a path named twice.
    owner_ids: BTreeMap<&'a str, &'a str>,
    /// Where each of those parts was written, by the path it was read at, once it has been.
    placed: BTreeMap<&'a str, Placed>,
    /// The path each part of [`Self::placed`] was read at, by the one it was written at as the tag
    /// it was read from.
    read_at: BTreeMap<String, &'a str>,
    /// What is kept, by the path, as read, of the part it lies on: a kept part under the part that
    /// held it, a tag or an attribute under the part its path's first tag step is in. Every part
    /// written looks up its own, so the time doesn't grow with the parts times what is kept.
    held: BTreeMap<&'a str, Held<'a>>,
    /// The parallel stages hung on each component, by its id, with their indices.
    hung: BTreeMap<&'a str, Vec<(usize, &'a Stage)>>,
    /// Each motor mount's motors, by its id ([`motors::by_mount`]).
    motors: BTreeMap<&'a str, Vec<(&'a str, &'a OrkMotor)>>,
    /// The order of the design's motor configurations, which each part's settings are written in.
    order: recovery::ConfigurationOrder<'a>,
    /// The paths of the kept tags that what the design states now replaces: a stage's center kept
    /// as written, and its flags, beside a mass, center or added mass the design was edited to
    /// state ([`Self::stage_overrides`]). They are not put back.
    superseded: BTreeSet<String>,
    /// Where what cannot be written so it reads back the same is said.
    warnings: &'a mut Vec<Warning>,
}

impl<'a> Writer<'a> {
    /// A writer for `design`, with every element path its kept items lie under.
    fn new(design: &'a Design, warnings: &'a mut Vec<Warning>) -> Self {
        let kept = &design.extensions.x_openrocket;
        let mut owners = BTreeMap::new();
        let mut owner_ids = BTreeMap::new();
        for owner in &kept.owners {
            owners.entry(owner.id.as_str()).or_insert(owner.at.as_str());
            owner_ids
                .entry(owner.at.as_str())
                .or_insert(owner.id.as_str());
        }
        let mut known = BTreeSet::new();
        let paths = kept
            .parts
            .iter()
            .chain(&kept.tags)
            .map(|kept| kept.at.as_str())
            .chain(kept.attributes.iter().map(|kept| kept.at.as_str()))
            .filter(|at| !part_steps(at).any(|step| owner_ids.contains_key(step)));
        for at in paths {
            let Some(rest) = at.strip_prefix(ROCKET).and_then(|r| r.strip_prefix('/')) else {
                continue;
            };
            let mut path = ROCKET.to_owned();
            for step in rest.split('/').take_while(|step| !step.starts_with('@')) {
                path.push('/');
                path.push_str(step);
                known.insert(path.clone());
            }
        }
        // The part a tag's or an attribute's path lies on is what comes before its first tag step.
        let part = |at: &'a str| at.split_once("/@").map_or(at, |(part, _)| part);
        let mut held: BTreeMap<&str, Held<'_>> = BTreeMap::new();
        for kept in &kept.parts {
            if let Some((above, _)) = kept.at.rsplit_once('/') {
                held.entry(above).or_default().parts.push(kept);
            }
        }
        for kept in &kept.tags {
            held.entry(part(&kept.at)).or_default().tags.push(kept);
        }
        for kept in &kept.attributes {
            held.entry(part(&kept.at))
                .or_default()
                .attributes
                .push(kept);
        }
        let mut hung: BTreeMap<&str, Vec<(usize, &Stage)>> = BTreeMap::new();
        for (index, stage) in design.rocket.stages.iter().enumerate() {
            if let Some(parallel) = &stage.parallel {
                hung.entry(parallel.on.as_str())
                    .or_default()
                    .push((index, stage));
            }
        }
        Self {
            design,
            kept,
            known,
            owners,
            owner_ids,
            placed: BTreeMap::new(),
            read_at: BTreeMap::new(),
            held,
            hung,
            motors: motors::by_mount(design),
            order: recovery::ConfigurationOrder::of(design),
            superseded: BTreeSet::new(),
            warnings,
        }
    }

    /// Records that the stage or part `id` is written at `at` as a `<name>`, so that what was
    /// kept on it follows it there ([`Self::written_at`]); as another tag than it was read from,
    /// what was kept on it is left out ([`Self::rebased`]). A part nothing kept lies on, or one
    /// whose id another part written before it had, records nothing; nor does one whose path
    /// [`Self::owners`] gives to another id first.
    fn place(&mut self, id: &str, at: &str, name: &str) {
        let Some(&read) = self.owners.get(id) else {
            return;
        };
        // A path two ids name, in a document edited by hand, is the first one's.
        if self.owner_ids.get(read).copied() != Some(id) {
            return;
        }
        if self.placed.contains_key(read) {
            return;
        }
        let placed = if read_tag(read) == Some(name) {
            self.read_at.insert(at.to_owned(), read);
            Placed::At(at.to_owned())
        } else {
            Placed::Other {
                at: at.to_owned(),
                name: name.to_owned(),
            }
        };
        self.placed.insert(read, placed);
    }

    /// What is kept on the part written at `at` ([`Self::written_at`]), each with the path of that
    /// part as it was read: at `at` itself, or at what `at` was before the part, or one it lies
    /// in, was moved there.
    fn held_at(&self, at: &str) -> Vec<(&'a str, &Held<'a>)> {
        let ends = at.match_indices('/').map(|(end, _)| end);
        let moved = ends.chain(std::iter::once(at.len())).filter_map(|end| {
            let read = self.read_at.get(&at[..end])?;
            Some(format!("{read}{}", &at[end..]))
        });
        let mut found: Vec<(&str, &Held<'_>)> = Vec::new();
        for read in moved.chain(std::iter::once(at.to_owned())) {
            let Some((&read, held)) = self.held.get_key_value(read.as_str()) else {
                continue;
            };
            if self.written_at(read).as_deref() == Some(at)
                && found.iter().all(|(other, _)| *other != read)
            {
                found.push((read, held));
            }
        }
        found
    }

    /// The path of the part a kept thing at `at` lies on, as it was read: the deepest part its
    /// path passes through that [`Self::owners`] names. `None` for one that lies on no named
    /// part: on the rocket itself, in the simulations, or in a document that names none.
    fn owner_of<'b>(&self, at: &'b str) -> Option<&'b str> {
        part_steps(at)
            .filter(|step| self.owner_ids.contains_key(step))
            .last()
    }

    /// Where something kept at `at`, as read, goes back in the written rocket: moved to where its
    /// part was written, or where it was, for one on no named part ([`Self::owner_of`]). `None`
    /// while its part has not been written, and for good when the design no longer has the part
    /// or it was written as another tag ([`Self::rebased`]).
    fn written_at<'b>(&self, at: &'b str) -> Option<Cow<'b, str>> {
        let Some(read) = self.owner_of(at) else {
            return Some(Cow::Borrowed(at));
        };
        match self.placed.get(read) {
            Some(Placed::At(written)) => {
                Some(Cow::Owned(format!("{written}{}", &at[read.len()..])))
            }
            _ => None,
        }
    }

    /// What the design keeps, at the paths it goes back to in the written rocket
    /// ([`Self::written_at`]), and neither the tags what the design now states replaces
    /// ([`Self::superseded`]) nor what was kept on a part not written as the tag it was read
    /// from. That is left out with a warning, one for each part, rather than put on another
    /// part: the design no longer has the part, by its id; it is written as another kind of
    /// part; or it is in the design but was not written.
    fn rebased(&mut self) -> OpenRocketExtension {
        let kept = self.kept;
        let mut out = OpenRocketExtension {
            sections: kept.sections.clone(),
            ..OpenRocketExtension::default()
        };
        // What is left out, by the path of the part it was kept on.
        let mut left: BTreeMap<&'a str, Vec<String>> = BTreeMap::new();
        let mut leave = |at: &'a str, what: String| {
            if let Some(owner) = part_steps(at)
                .filter(|step| self.owner_ids.contains_key(step))
                .last()
            {
                left.entry(owner).or_default().push(what);
            }
        };
        for part in &kept.parts {
            match self.written_at(&part.at) {
                Some(at) => out.parts.push(Kept {
                    at: at.into_owned(),
                    element: part.element.clone(),
                }),
                None => leave(&part.at, format!("`<{}>`", part.element.name)),
            }
        }
        for tag in kept
            .tags
            .iter()
            .filter(|tag| !self.superseded.contains(&tag.at))
        {
            match self.written_at(&tag.at) {
                Some(at) => out.tags.push(Kept {
                    at: at.into_owned(),
                    element: tag.element.clone(),
                }),
                None => leave(&tag.at, format!("`<{}>`", tag.element.name)),
            }
        }
        for attribute in &kept.attributes {
            match self.written_at(&attribute.at) {
                Some(at) => out.attributes.push(KeptAttribute {
                    at: at.into_owned(),
                    name: attribute.name.clone(),
                    value: attribute.value.clone(),
                }),
                None => leave(&attribute.at, format!("the attribute `{}`", attribute.name)),
            }
        }
        for (read, what) in left {
            let id = self.owner_ids.get(read).copied().unwrap_or_default();
            let was = read_tag(read).unwrap_or_default();
            let mut seen = BTreeSet::new();
            let named: Vec<&str> = what
                .iter()
                .map(String::as_str)
                .filter(|item| seen.insert(*item))
                .collect();
            let list = list_of(&named);
            let (at, why, instead) = match self.placed.get(read) {
                Some(Placed::Other { at, name }) => (
                    at.clone(),
                    format!(
                        "the part `{id}` is written as a `<{name}>` now, not the `<{was}>` it was \
                         read from"
                    ),
                    "on another kind of part",
                ),
                _ if holds_id(self.design, id) => (
                    read.to_owned(),
                    format!("the part `{id}`, read as a `<{was}>`, was not written"),
                    "elsewhere",
                ),
                _ => (
                    read.to_owned(),
                    format!(
                        "no part of the design has the id `{id}` that the file's `<{was}>` here \
                         was read with: it was taken out, or its id changed"
                    ),
                    "on the part now in its place",
                ),
            };
            self.warn(
                &at,
                format!(
                    "{why}. So what was kept from the file on it ({list}) was left out rather \
                     than put {instead}, and {}",
                    nothing_depends(what.len())
                ),
            );
        }
        out
    }

    /// Records that something in the design could not be written so it reads back the same.
    fn warn(&mut self, at: &str, message: impl Into<String>) {
        self.warnings
            .push(Warning::new(at, WarningKind::Dropped, message.into()));
    }

    /// The places among the parts of the element written at `parent` that `count` written parts
    /// take, in order: every place but the kept parts' ([`Self::written_at`]).
    fn places(&self, parent: &str, count: usize) -> Vec<usize> {
        let taken: BTreeSet<usize> = self
            .held_at(parent)
            .into_iter()
            .flat_map(|(_, held)| &held.parts)
            .filter_map(|part| {
                let (_, last) = part.at.rsplit_once('/')?;
                let (_, rest) = last.split_once('[')?;
                rest.strip_suffix(']')?.parse().ok()
            })
            .collect();
        (0..)
            .filter(|place| !taken.contains(place))
            .take(count)
            .collect()
    }

    /// Writes `id` as the `<tag>` element's `<id>`, at `at`, if it is a UUID, the only kind
    /// OpenRocket 24.12 opens a file with: it refuses the whole file over one that is not. Any
    /// other id is left out, and OpenRocket gives the part one of its own. The reader invents an
    /// id for a part that has none (`bodytube-3`), and reading the written file invents the same
    /// one again, since it counts the parts in the same order; nor is anything lost when the
    /// design keeps the file's own `<id>` there, as it does for a part whose id another part
    /// already had. Any other id left out is warned of: the part reads back under another.
    fn id(&mut self, element: &mut Element, at: &str, tag: &str, id: &str) {
        if is_uuid(id) {
            element.leaf("id", id.to_owned());
        } else if !invented(id, tag) && !self.keeps_tag(at, "id") {
            self.warn(
                at,
                format!(
                    "the id `{id}` is not a UUID, which OpenRocket 24.12 refuses a file over. \
                     It was left out, and the part will read back under another"
                ),
            );
        }
    }

    /// Whether what the design keeps holds a `<name>` tag of the element at `at` itself, one that
    /// goes back: not one the design now replaces ([`Self::superseded`]).
    fn keeps_tag(&self, at: &str, name: &str) -> bool {
        self.kept_tags(at, name)
            .any(|kept| !self.superseded.contains(&kept.at))
    }

    /// The `<name>` tags of the element written at `at` itself that the design keeps, found
    /// where they go back ([`Self::written_at`]).
    fn kept_tags(&self, at: &str, name: &str) -> impl Iterator<Item = &'a Kept> + use<'a> {
        let step = format!("/@{name}[");
        let found: Vec<&Kept> = self
            .held_at(at)
            .into_iter()
            .flat_map(|(read, held)| held.tags.iter().map(move |kept| (read, *kept)))
            .filter(|(read, kept)| {
                kept.at[read.len()..]
                    .strip_prefix(&step)
                    .is_some_and(|rest| !rest.contains('/'))
            })
            .map(|(_, kept)| kept)
            .collect();
        found.into_iter()
    }

    /// Whether what the design keeps, naming no part by its id, says the part at `place` in
    /// `parent` was a `<name>`.
    fn was(&self, parent: &str, place: usize, name: &str) -> bool {
        self.known.contains(&format!("{parent}/{name}[{place}]"))
    }

    /// Whether `component` was read from a `<name>`. When something kept lies on it or in it, its
    /// id names the tag it was read from ([`Self::owners`]); otherwise the design keeps something
    /// at that path in a document written before the parts were named, or its id is the one the
    /// reader invents for a `<name>` with none (`engineblock-7`).
    fn was_tag(&self, component: &Component, parent: &str, place: usize, name: &str) -> bool {
        match self.owners.get(component.id.as_str()) {
            Some(&read) => read_tag(read) == Some(name),
            None => self.was(parent, place, name) || invented(&component.id, name),
        }
    }

    /// The place among the parts of the element written at `parent` that the parallel stage
    /// `id` was read at, when its id says it was read among the parts of the one written there
    /// ([`Self::owners`]).
    fn read_place(&self, id: &str, parent: &str) -> Option<usize> {
        let read = *self.owners.get(id)?;
        let (above, last) = read.rsplit_once('/')?;
        let (name, rest) = last.split_once('[')?;
        // Its tube is named too, since the stage's path passes through it.
        let Some(Placed::At(written)) = self.placed.get(above) else {
            return None;
        };
        (name == "parallelstage" && written == parent)
            .then(|| rest.strip_suffix(']')?.parse().ok())
            .flatten()
    }

    /// The `<rocket>`: its name, how its reference diameter is chosen, the motors' tags, and its
    /// stages.
    fn rocket(&mut self) -> Element {
        let design = self.design;
        let rocket = &design.rocket;
        let mut element = xml::element("rocket");
        element.leaf("name", rocket.name.clone());
        match rocket.reference_diameter {
            ReferenceDiameter::Maximum {} => {
                element.leaf("referencetype", "maximum");
            }
            _ => self.warn(
                ROCKET,
                "a reference diameter chosen other than by the widest body component, which a \
                 `.ork` is read only as; OpenRocket's default, the widest, was written",
            ),
        }
        self.copies(&mut element, ROCKET);
        for tag in motors::rocket(design) {
            element.push(tag);
        }
        let mut stages = xml::element("subcomponents");
        // A parallel stage is written inside the body tube it hangs on ([`Self::parts`]).
        let axial: Vec<(usize, &Stage)> = rocket
            .stages
            .iter()
            .enumerate()
            .filter(|(_, stage)| stage.parallel.is_none())
            .collect();
        // A parallel stage is written with its tube: one that hangs on none of the axial stages'
        // body tubes is not written at all.
        let tubes: BTreeSet<&str> = axial
            .iter()
            .flat_map(|(_, stage)| &stage.components)
            .filter(|component| matches!(component.part, Part::BodyTube(_)))
            .map(|component| component.id.as_str())
            .collect();
        let places = self.places(ROCKET, axial.len());
        for ((index, stage), place) in axial.into_iter().zip(places) {
            let at = format!("{ROCKET}/stage[{place}]");
            stages.push(self.stage(index, stage, &at));
        }
        element.push(stages);
        for stage in &rocket.stages {
            if let Some(parallel) = &stage.parallel
                && !tubes.contains(parallel.on.as_str())
            {
                self.warn(
                    ROCKET,
                    format!(
                        "the parallel stage `{}` hangs on `{}`, which is no body tube of a stage \
                         on the axis, where a `.ork` holds one. It was left out of the written \
                         file, with the parts in it.{}",
                        stage.id,
                        parallel.on,
                        left_out_stage(stage)
                    ),
                );
            }
        }
        element
    }

    /// Stage `index`, at path `at`: its name, id and overrides, when it separates, and its body
    /// components.
    fn stage(&mut self, index: usize, stage: &Stage, at: &str) -> Element {
        let design = self.design;
        self.place(&stage.id, at, "stage");
        let mut element = xml::element("stage");
        element.leaf("name", stage.name.clone());
        self.id(&mut element, at, "stage", &stage.id);
        self.stage_overrides(&mut element, at, stage);
        self.copies(&mut element, at);
        for tag in recovery::stage(design, &self.order, index, stage) {
            element.push(tag);
        }
        let covered = Covered::default().within_stage(stage);
        let components = self.parts(at, &stage.components, Holder::Stack, Vec::new(), &covered);
        element.push(components);
        element
    }

    /// The `<subcomponents>` holding `components`, the parts of the element at `at`, and the
    /// parallel stages that hang on it, `hung` ([`Self::hung_on`]), after them or in the places
    /// they were read from. `covered` is what the overrides on that element and above it set for
    /// everything in it ([`Covered`]).
    fn parts(
        &mut self,
        at: &str,
        components: &[Component],
        holder: Holder,
        hung: Vec<(usize, &'a Stage)>,
        covered: &Covered,
    ) -> Element {
        let mut places = self.places(at, components.len() + hung.len());
        // The stages are written in the design's order, which OpenRocket numbers them by. One
        // something kept lies on or in, read among this tube's parts, goes back to the place it
        // was read at, found by its id, while those places stay in that order; what is kept
        // follows a stage wherever it is written ([`Self::place`]).
        let mut fixed: Vec<Option<usize>> = Vec::with_capacity(hung.len());
        let mut last: Option<usize> = None;
        for (_, stage) in &hung {
            let place = self
                .read_place(&stage.id, at)
                .filter(|place| places.contains(place) && last.is_none_or(|last| *place > last));
            last = place.or(last);
            fixed.push(place);
        }
        // The rest, and all of them in a document written before the parts were named: the
        // places parallel stages with something kept under them were read from, then places after
        // the tube's own parts, so they read back in the same order. Which stage held what is
        // kept is known only when each held something, or none did.
        let rest = fixed.iter().filter(|place| place.is_none()).count();
        let (kept, free): (Vec<usize>, Vec<usize>) = places
            .iter()
            .filter(|place| !fixed.contains(&Some(**place)))
            .partition(|&&place| self.was(at, place, "parallelstage"));
        if !kept.is_empty() && kept.len() != rest {
            self.warn(
                at,
                format!(
                    "{rest} parallel stages hang here and {} of their places hold something \
                     kept, which can't be matched to each stage. The stages were written in \
                     order, and what is kept may read back inside another",
                    kept.len()
                ),
            );
        }
        let stage_places = between(&fixed, &kept, &free).unwrap_or_else(|| {
            // Too few places between two stages found by their ids: every stage's place taken in
            // order, so the order still holds.
            let mut all: Vec<usize> = fixed.iter().flatten().copied().collect();
            all.extend(kept.iter().take(rest).copied());
            let more = rest - kept.len().min(rest);
            all.extend(free[free.len() - more..].iter().copied());
            all.sort_unstable();
            all
        });
        let taken: BTreeSet<usize> = stage_places.iter().copied().collect();
        places.retain(|place| !taken.contains(place));
        let mut written: Vec<(usize, Element)> = Vec::new();
        for ((index, stage), place) in hung.into_iter().zip(stage_places) {
            let path = format!("{at}/parallelstage[{place}]");
            written.push((place, self.parallel_stage(index, stage, &path)));
        }
        let mut element = xml::element("subcomponents");
        for ((index, component), place) in components.iter().enumerate().zip(places) {
            let name = self.tag(component, at, place);
            let path = format!("{at}/{name}[{place}]");
            let body = matches!(
                component.part,
                Part::NoseCone(_) | Part::BodyTube(_) | Part::Transition(_)
            );
            if body != (holder == Holder::Stack) {
                let (what, where_) = match holder {
                    Holder::Stack => ("a part that is not a body component", "a stage or a pod"),
                    Holder::Tube => ("a body component", "another part"),
                };
                // Read back, it's tallied with the tags the reader doesn't read where they're
                // written, by the same rule (`super::super::attached::children`). Only a body
                // component is warned of in a tube, and no ring takes its bore from one, so
                // nothing beside it is sized from it.
                let around = Around {
                    covered: covered.clone(),
                    places: holder == Holder::Tube && placed_after(components, index),
                    ..Around::default()
                };
                let lean = Lean::new(Counted::of_component(component), &around);
                self.warn(
                    &path,
                    format!(
                        "{what} sits in {where_}, where a `.ork` reader does not read one; it was \
                         written, and will read back left out.{}",
                        lean.sentence(!component.children.is_empty())
                    ),
                );
            }
            written.push((place, self.component(component, name, &path, covered)));
        }
        written.sort_by_key(|(place, _)| *place);
        for (_, part) in written {
            element.push(part);
        }
        element
    }

    /// The parallel stages that hang on the component `id`, with their indices.
    fn hung_on(&self, id: &str) -> Vec<(usize, &'a Stage)> {
        self.hung.get(id).cloned().unwrap_or_default()
    }

    /// Parallel stage `index`, at path `at`: its name, id and overrides, where its pods sit, when
    /// it separates, and its body components, the pod's stack.
    fn parallel_stage(&mut self, index: usize, stage: &Stage, at: &str) -> Element {
        let design = self.design;
        self.place(&stage.id, at, "parallelstage");
        let mut element = xml::element("parallelstage");
        element.leaf("name", stage.name.clone());
        self.id(&mut element, at, "parallelstage", &stage.id);
        if let Some(parallel) = &stage.parallel {
            axial_offset(&mut element, parallel.position);
            self.pod_set(&mut element, at, &parallel.pods);
        }
        self.stage_overrides(&mut element, at, stage);
        self.copies(&mut element, at);
        for tag in recovery::stage(design, &self.order, index, stage) {
            element.push(tag);
        }
        let covered = Covered::default().within_stage(stage);
        let components = self.parts(at, &stage.components, Holder::Stack, Vec::new(), &covered);
        element.push(components);
        element
    }

    /// The tag `component` is written as, at `place` among the parts of `parent`.
    fn tag(&self, component: &Component, parent: &str, place: usize) -> &'static str {
        let auto = |dimension| component.auto.contains(&dimension);
        match &component.part {
            Part::NoseCone(_) => "nosecone",
            Part::BodyTube(_) => "bodytube",
            Part::Transition(transition) => {
                if self.was_tag(component, parent, place, "nosecone")
                    && turned_nose(component, transition)
                {
                    "nosecone"
                } else {
                    "transition"
                }
            }
            Part::InnerTube(_) => {
                // An `innertube` reads an automatic outer radius as a fixed one, so one that is
                // automatic is written as a coupler, which keeps it.
                let automatic = auto(AutoDimension::OuterRadius);
                ["innertube", "tubecoupler", "engineblock"]
                    .into_iter()
                    .find(|name| {
                        self.was_tag(component, parent, place, name)
                            && !(*name == "innertube" && automatic)
                    })
                    .unwrap_or(if automatic {
                        "tubecoupler"
                    } else {
                        "innertube"
                    })
            }
            Part::CenteringRing(ring) => {
                let bulkhead = ring.inner_radius_m == 0.0 && !auto(AutoDimension::InnerRadius);
                if self.was_tag(component, parent, place, "centeringring") || !bulkhead {
                    "centeringring"
                } else {
                    "bulkhead"
                }
            }
            Part::FinSet(fins) => match fins.planform {
                FinPlanform::Elliptical { .. } => "ellipticalfinset",
                FinPlanform::Freeform { .. } => "freeformfinset",
                _ => "trapezoidfinset",
            },
            Part::TubeFinSet(_) => "tubefinset",
            Part::LaunchLug(_) => "launchlug",
            Part::RailButton(_) => "railbutton",
            Part::PodSet(_) => "podset",
            Part::Parachute(_) => "parachute",
            Part::Streamer(_) => "streamer",
            Part::ShockCord(_) => "shockcord",
            Part::MassComponent(_) => "masscomponent",
            // A kind added to `hpr-design` after this writer: `component` warns of it, and a mass
            // component is the tag that claims least about a part.
            _ => "masscomponent",
        }
    }

    /// The element for one component, everything on and inside it included.
    fn component(
        &mut self,
        component: &Component,
        name: &str,
        at: &str,
        covered: &Covered,
    ) -> Element {
        let design = self.design;
        self.place(&component.id, at, name);
        let mut element = xml::element(name);
        element.leaf("name", component.name.clone());
        self.id(&mut element, at, name, &component.id);
        let body = matches!(
            component.part,
            Part::NoseCone(_) | Part::BodyTube(_) | Part::Transition(_)
        );
        match (body, component.position) {
            (true, None) => {}
            (true, Some(_)) => self.warn(
                at,
                "a body component placed by an offset, where a `.ork` stacks them; the offset was \
                 left out",
            ),
            (false, Some(position)) => {
                let position = match &component.part {
                    Part::RailButton(button) => self.button_position(at, position, button),
                    _ => position,
                };
                axial_offset(&mut element, position);
            }
            (false, None) => self.warn(
                at,
                "a part with no position, which a `.ork` reader reads flush with its parent's \
                 forward end; none was written",
            ),
        }
        let covers = component.overrides_include_children;
        match &component.part {
            Part::NoseCone(nose) => self.nose_cone(&mut element, at, component, nose),
            Part::BodyTube(tube) => self.body_tube(&mut element, at, component, tube),
            Part::Transition(transition) if name == "nosecone" => {
                self.turned_nose_cone(&mut element, at, component, transition);
            }
            Part::Transition(transition) => {
                self.transition(&mut element, at, component, transition);
            }
            Part::InnerTube(tube) => self.inner_tube(&mut element, at, component, tube),
            Part::CenteringRing(ring) => self.ring(&mut element, at, component, ring, name),
            Part::FinSet(fins) => self.fin_set(&mut element, at, fins),
            Part::TubeFinSet(fins) => self.tube_fins(&mut element, at, component, fins),
            Part::LaunchLug(lug) => self.launch_lug(&mut element, at, lug),
            Part::RailButton(button) => self.rail_button(&mut element, at, button),
            Part::PodSet(pods) => self.pod_set(&mut element, at, pods),
            Part::MassComponent(mass) => {
                element.number("mass", mass.mass_kg);
                self.packing(&mut element, at, component, &mass.packing);
            }
            Part::Parachute(chute) => {
                element.number("diameter", chute.diameter_m);
                self.material(
                    &mut element,
                    at,
                    "material",
                    &chute.canopy_material,
                    "surface",
                );
                element
                    .leaf("linecount", chute.line_count.to_string())
                    .number("linelength", chute.line_length_m);
                self.material(
                    &mut element,
                    at,
                    "linematerial",
                    &chute.line_material,
                    "line",
                );
                self.packing(&mut element, at, component, &chute.packing);
            }
            Part::Streamer(streamer) => {
                element
                    .number("striplength", streamer.length_m)
                    .number("stripwidth", streamer.width_m);
                self.material(&mut element, at, "material", &streamer.material, "surface");
                self.packing(&mut element, at, component, &streamer.packing);
            }
            Part::ShockCord(cord) => {
                element.number("cordlength", cord.length_m);
                self.material(&mut element, at, "material", &cord.material, "line");
                self.packing(&mut element, at, component, &cord.packing);
            }
            other => {
                let kind = other.kind_name();
                self.warn(
                    at,
                    format!("a part of kind `{kind}`, which a `.ork` has no tag for; only its name was written"),
                );
            }
        }
        let covers_drag = component.drag_override.map(|drag| drag.include_children);
        // A pod set's override covers its pods whatever its flag says (`super::super::attached`),
        // so its kept `false` stands.
        let pods = matches!(component.part, Part::PodSet(_));
        self.flags_give_way(
            at,
            [
                component.overrides.mass_kg,
                component.overrides.cg_aft_m,
                component.drag_override.map(|drag| drag.coefficient),
            ],
            |values| {
                let (_, read, drag) = read_overrides(values);
                (pods || read == covers) && drag.map(|d| d.include_children) == covers_drag
            },
        );
        self.overrides(
            &mut element,
            at,
            &component.overrides,
            covers,
            component.drag_override,
        );
        self.finish(&mut element, at, component);
        self.copies(&mut element, at);
        if let Some(mount) = motors::mount(&self.motors, component) {
            element.push(mount);
        }
        for tag in recovery::device(design, &self.order, component) {
            element.push(tag);
        }
        let hung = match component.part {
            Part::BodyTube(_) => self.hung_on(&component.id),
            _ => Vec::new(),
        };
        if !component.children.is_empty() || !hung.is_empty() {
            let holder = if matches!(component.part, Part::PodSet(_)) {
                Holder::Stack
            } else {
                Holder::Tube
            };
            let covered = covered.within_component(component);
            let parts = self.parts(at, &component.children, holder, hung, &covered);
            element.push(parts);
        }
        element
    }

    /// A body tube's length, radius, wall and material.
    fn body_tube(
        &mut self,
        element: &mut Element,
        at: &str,
        component: &Component,
        tube: &BodyTube,
    ) {
        element.number("length", tube.length_m).leaf(
            "radius",
            dimension(component, AutoDimension::OuterRadius, tube.outer_radius_m),
        );
        // A wall as thick as the tube is the tube filled, which OpenRocket writes `filled`. With a
        // stated radius the number would read back the same; with an automatic one the reader
        // gives a filled tube the radius it cached, which is how a wall this thick came to be.
        if tube.thickness_m == tube.outer_radius_m && tube.outer_radius_m > 0.0 {
            element.leaf("thickness", "filled");
        } else {
            element.number("thickness", tube.thickness_m);
        }
        self.material(element, at, "material", &tube.material, "bulk");
    }

    /// A centering ring, or a bulkhead, which has no bore to write.
    fn ring(
        &mut self,
        element: &mut Element,
        at: &str,
        component: &Component,
        ring: &CenteringRing,
        name: &str,
    ) {
        element.number("length", ring.length_m).leaf(
            "outerradius",
            dimension(component, AutoDimension::OuterRadius, ring.outer_radius_m),
        );
        if name == "centeringring" {
            element.leaf(
                "innerradius",
                dimension(component, AutoDimension::InnerRadius, ring.inner_radius_m),
            );
        }
        self.material(element, at, "material", &ring.material, "bulk");
    }

    /// A nose cone's length, base radius, wall, shape, shoulder and material.
    fn nose_cone(
        &mut self,
        element: &mut Element,
        at: &str,
        component: &Component,
        nose: &NoseCone,
    ) {
        element.number("length", nose.length_m).leaf(
            "aftradius",
            dimension(component, AutoDimension::BaseRadius, nose.base_radius_m),
        );
        wall(element, nose.wall);
        self.shape(element, at, nose.shape);
        shoulder(
            element,
            component,
            "aft",
            nose.shoulder.as_ref(),
            AutoDimension::ShoulderRadius,
        );
        self.material(element, at, "material", &nose.material, "bulk");
        element.flag("isflipped", false);
    }

    /// A nose cone turned round, which the design holds as a transition from its base to a point.
    fn turned_nose_cone(
        &mut self,
        element: &mut Element,
        at: &str,
        component: &Component,
        transition: &Transition,
    ) {
        element.number("length", transition.length_m).leaf(
            "aftradius",
            dimension(
                component,
                AutoDimension::ForeRadius,
                transition.fore_radius_m,
            ),
        );
        wall(element, transition.wall);
        self.shape(element, at, transition.shape);
        shoulder(
            element,
            component,
            "aft",
            transition.fore_shoulder.as_ref(),
            AutoDimension::ForeShoulderRadius,
        );
        self.material(element, at, "material", &transition.material, "bulk");
        element.flag("isflipped", true);
    }

    /// A transition's length, two radii, wall, shape, clipping, shoulders and material.
    fn transition(
        &mut self,
        element: &mut Element,
        at: &str,
        component: &Component,
        transition: &Transition,
    ) {
        element
            .number("length", transition.length_m)
            .leaf(
                "foreradius",
                dimension(
                    component,
                    AutoDimension::ForeRadius,
                    transition.fore_radius_m,
                ),
            )
            .leaf(
                "aftradius",
                dimension(component, AutoDimension::AftRadius, transition.aft_radius_m),
            );
        wall(element, transition.wall);
        self.shape(element, at, transition.shape);
        element.flag("shapeclipped", transition.clipped);
        shoulder(
            element,
            component,
            "fore",
            transition.fore_shoulder.as_ref(),
            AutoDimension::ForeShoulderRadius,
        );
        shoulder(
            element,
            component,
            "aft",
            transition.aft_shoulder.as_ref(),
            AutoDimension::AftShoulderRadius,
        );
        self.material(element, at, "material", &transition.material, "bulk");
    }

    /// An inner tube, tube coupler or engine block: its length, radius, wall, place off the axis,
    /// material and cluster.
    fn inner_tube(
        &mut self,
        element: &mut Element,
        at: &str,
        component: &Component,
        tube: &InnerTube,
    ) {
        element
            .number("length", tube.length_m)
            .leaf(
                "outerradius",
                dimension(component, AutoDimension::OuterRadius, tube.outer_radius_m),
            )
            .number("thickness", tube.thickness_m)
            .number("radialposition", tube.radial_offset_m);
        // OpenRocket 24.12 reads an inner tube's roll angle only under its older name.
        self.older_angle(element, at, tube.angle_rad);
        self.material(element, at, "material", &tube.material, "bulk");
        if tube.cluster_m.is_empty() {
            return;
        }
        match cluster_written(tube) {
            Some((name, scale, rotation_deg)) => {
                element
                    .leaf("clusterconfiguration", name)
                    .number("clusterscale", scale)
                    .number("clusterrotation", rotation_deg);
            }
            None => self.warn(
                at,
                "a clustered tube whose places are not one of OpenRocket's patterns at any scale \
                 and rotation that reads back as the same places. It was written as one tube",
            ),
        }
    }

    /// A fin set: its count, roll angle, material, section, cant, fillet, outline and tab.
    fn fin_set(&mut self, element: &mut Element, at: &str, fins: &FinSet) {
        element
            .leaf("instancecount", fins.count.to_string())
            .number("radiusoffset", 0.0);
        self.angle(element, at, "angleoffset", fins.base_angle_rad);
        self.material(element, at, "material", &fins.material, "bulk");
        element.number("thickness", fins.thickness_m).leaf(
            "crosssection",
            match fins.cross_section {
                FinCrossSection::Rounded => "rounded",
                FinCrossSection::Airfoil => "airfoil",
                _ => "square",
            },
        );
        self.angle(element, at, "cant", fins.cant_rad);
        if let Some(fillet) = &fins.fillet {
            if fillet.radius_m > 0.0 {
                element.number("filletradius", fillet.radius_m);
                self.material(element, at, "filletmaterial", &fillet.material, "bulk");
            } else {
                self.warn(
                    at,
                    "a fin fillet of no radius, which reads back as none; it was left out",
                );
            }
        }
        match &fins.planform {
            FinPlanform::Trapezoidal {
                root_chord_m,
                tip_chord_m,
                span_m,
                sweep_m,
            } => {
                element
                    .number("rootchord", *root_chord_m)
                    .number("tipchord", *tip_chord_m)
                    .number("sweeplength", *sweep_m)
                    .number("height", *span_m);
            }
            FinPlanform::Elliptical {
                root_chord_m,
                span_m,
            } => {
                element
                    .number("rootchord", *root_chord_m)
                    .number("height", *span_m);
            }
            // A root that follows a nose cone or a transition is that body's surface, which
            // OpenRocket draws from the parent itself: the file holds the outline alone.
            FinPlanform::Freeform { points_m, .. } => {
                let mut points = xml::element("finpoints");
                for [x, h] in points_m {
                    let mut point = xml::element("point");
                    point
                        .with_attribute("x", xml::number(*x))
                        .with_attribute("y", xml::number(*h));
                    points.push(point);
                }
                element.push(points);
            }
            _ => self.warn(
                at,
                "a fin outline a `.ork` has no tag for; none was written",
            ),
        }
        if let Some(tab) = &fins.tab {
            if tab.height_m <= 0.0 || tab.length_m <= 0.0 {
                self.warn(
                    at,
                    "a fin tab of no height or length, which reads back as none; it was left out",
                );
                return;
            }
            let root_m = fins.planform.root_chord_m();
            // OpenRocket writes the tab's place twice, and what the design keeps of the second
            // copy says which end the file measured from. The kept copy is written back after
            // this one with the same number (`copies`), and the reader, as OpenRocket does,
            // applies the last, so the number is measured from the end the kept copy names, as
            // the reader measures it: `absolute` and `top` from the leading edge, as `front`.
            // Where no number reads back exactly, the nearest is written, which reads back off by
            // a rounding error, far under a micrometer; measured from the leading edge, the place
            // itself always does. The reader takes the end from the last copy's `relativeto`
            // alone, and so does this: a file that wrote three keeps the third's word.
            let from = self
                .held_at(at)
                .into_iter()
                .flat_map(|(read, held)| held.attributes.iter().map(move |kept| (read, *kept)))
                .filter(|(_, kept)| kept.name == "relativeto")
                .filter_map(|(read, kept)| {
                    let copy = kept.at[read.len()..].strip_prefix("/@tabposition[")?;
                    let index = copy.strip_suffix(']')?;
                    Some((index.parse::<usize>().ok()?, kept.value.as_str()))
                })
                .max_by_key(|(index, _)| *index)
                .map(|(_, word)| word);
            let base_m = root_m - tab.length_m;
            let measured = |from_m: f64| {
                preimage(tab.offset_m, tab.offset_m - from_m, |o| from_m + o)
                    .unwrap_or(tab.offset_m - from_m)
            };
            let (frame, offset_m) = match from {
                Some("middle" | "center") => ("center", measured(0.5 * base_m)),
                Some("bottom" | "end") => ("end", measured(base_m)),
                Some("after") => ("after", measured(root_m)),
                _ => ("front", tab.offset_m),
            };
            let mut position = xml::tag("tabposition", xml::number(offset_m));
            position.with_attribute("relativeto", frame);
            element
                .number("tabheight", tab.height_m)
                .number("tablength", tab.length_m)
                .push(position);
        }
    }

    /// A ring of tube fins: its count, roll angle, material, length, radius and wall.
    fn tube_fins(
        &mut self,
        element: &mut Element,
        at: &str,
        component: &Component,
        fins: &TubeFinSet,
    ) {
        element
            .leaf("instancecount", fins.count.to_string())
            .number("radiusoffset", 0.0);
        self.angle(element, at, "angleoffset", fins.base_angle_rad);
        self.material(element, at, "material", &fins.material, "bulk");
        element
            .number("length", fins.length_m)
            .leaf(
                "radius",
                dimension(component, AutoDimension::OuterRadius, fins.outer_radius_m),
            )
            .number("thickness", fins.thickness_m);
    }

    /// A launch lug or a row of them.
    fn launch_lug(&mut self, element: &mut Element, at: &str, lug: &LaunchLug) {
        element
            .leaf("instancecount", lug.count.to_string())
            .number("instanceseparation", lug.spacing_m);
        self.angle(element, at, "angleoffset", lug.angle_rad);
        self.material(element, at, "material", &lug.material, "bulk");
        element
            .number("radius", lug.outer_radius_m)
            .number("length", lug.length_m)
            .number("thickness", lug.thickness_m);
    }

    /// A rail button or a row of them. Its offset is [`Self::button_position`]'s.
    fn rail_button(&mut self, element: &mut Element, at: &str, button: &RailButton) {
        element
            .leaf("instancecount", button.count.to_string())
            .number("instanceseparation", button.spacing_m);
        self.angle(element, at, "angleoffset", button.angle_rad);
        self.material(element, at, "material", &button.material, "bulk");
        element
            .number("outerdiameter", button.outer_diameter_m)
            .number("innerdiameter", button.inner_diameter_m)
            .number("height", button.height_m)
            .number("baseheight", button.base_height_m)
            .number("flangeheight", button.flange_height_m)
            .number("screwheight", button.screw_height_m);
    }

    /// A pod set: its pods' distance from the axis is written as the distance itself
    /// (`method="free"`), which is the number the design holds, where any other method would be
    /// read back through the tube's and the pod's radii.
    fn pod_set(&mut self, element: &mut Element, at: &str, pods: &PodSet) {
        let mut offset = xml::tag("radiusoffset", xml::number(pods.radial_offset_m));
        offset.with_attribute("method", "free");
        element
            .leaf("instancecount", pods.count.to_string())
            .push(offset);
        self.angle(element, at, "angleoffset", pods.angle_rad);
    }

    /// How a mass component or recovery part is packed.
    fn packing(
        &mut self,
        element: &mut Element,
        at: &str,
        component: &Component,
        packing: &Packing,
    ) {
        element
            .number("packedlength", packing.length_m)
            .leaf(
                "packedradius",
                dimension(component, AutoDimension::PackedRadius, packing.radius_m),
            )
            .number("radialposition", packing.radial_offset_m);
        // OpenRocket 24.12 reads a packed part's roll angle only under its older name.
        self.older_angle(element, at, packing.angle_rad);
    }

    /// The roll angle of a part OpenRocket 24.12 reads it on only as `radialdirection`: an inner
    /// tube, coupler or engine block, a mass component or a recovery part.
    ///
    /// When what the design keeps holds an older name for the angle at `at` (the file gave it
    /// as `angleoffset` and, under `radialdirection` or `rotation`, as another angle, and the
    /// reader took `angleoffset`), the design's angle is written as `angleoffset` instead, and the
    /// kept older names go back beside it, so the file says what it said: reading the export takes
    /// the design's angle and warns of the other again, and OpenRocket reads the angle it read
    /// before. OpenRocket 24.12 writes no `angleoffset` on these parts, and warns that it ignores
    /// one, so it is written only then.
    fn older_angle(&mut self, element: &mut Element, at: &str, radians: f64) {
        let kept_older = ["radialdirection", "rotation"]
            .iter()
            .any(|name| self.keeps_tag(at, name));
        let name = if kept_older {
            "angleoffset"
        } else {
            "radialdirection"
        };
        self.angle(element, at, name, radians);
    }

    /// An angle in radians, written as the degrees a `.ork` reader turns into exactly it.
    fn angle(&mut self, element: &mut Element, at: &str, name: &str, radians: f64) {
        let degrees = preimage(radians, radians.to_degrees(), f64::to_radians).unwrap_or_else(|| {
            self.warn(
                at,
                format!("an angle of {radians} rad that no number of degrees reads back as exactly; the nearest was written"),
            );
            radians.to_degrees()
        });
        element.number(name, degrees);
    }

    /// Where a rail button's offset must say it is for the reader, which moves it by the button's
    /// radius and its row's length, to put it back where the design has it.
    fn button_position(&mut self, at: &str, position: Position, button: &RailButton) -> Position {
        let radius_m = 0.5 * button.outer_diameter_m;
        let row_m = button.spacing_m * f64::from(button.count.saturating_sub(1));
        let found = match position {
            Position::Top { aft_offset_m } => {
                preimage(aft_offset_m, aft_offset_m + radius_m, |a| a - radius_m)
                    .map(|aft_offset_m| Position::Top { aft_offset_m })
            }
            Position::Middle { aft_offset_m } => {
                preimage(aft_offset_m, aft_offset_m - 0.5 * row_m, |a| {
                    a + 0.5 * row_m
                })
                .map(|aft_offset_m| Position::Middle { aft_offset_m })
            }
            Position::Bottom { aft_offset_m } => {
                preimage(aft_offset_m, aft_offset_m - row_m - radius_m, |a| {
                    a + radius_m + row_m
                })
                .map(|aft_offset_m| Position::Bottom { aft_offset_m })
            }
            Position::After { aft_offset_m } => {
                preimage(aft_offset_m, aft_offset_m + radius_m, |a| a - radius_m)
                    .map(|aft_offset_m| Position::After { aft_offset_m })
            }
            Position::Absolute { station_m } => {
                preimage(station_m, station_m + radius_m, |a| a - radius_m)
                    .map(|station_m| Position::Absolute { station_m })
            }
        };
        found.unwrap_or_else(|| {
            self.warn(
                at,
                "a rail button whose offset no number reads back as exactly; the nearest was \
                 written",
            );
            position
        })
    }

    /// The profile's name and its parameter, as the reader reads them into `shape`.
    fn shape(&mut self, element: &mut Element, at: &str, shape: NoseShape) {
        match shape {
            NoseShape::Conical {} => {
                element.leaf("shape", "conical");
            }
            NoseShape::Elliptical {} => {
                element.leaf("shape", "ellipsoid");
            }
            // The reader takes the reciprocal of OpenRocket's parameter.
            NoseShape::Ogive { radius_ratio } => {
                let kappa = preimage(radius_ratio, 1.0 / radius_ratio, |kappa| 1.0 / kappa)
                    .unwrap_or_else(|| {
                        self.warn(
                            at,
                            format!("an ogive radius ratio of {radius_ratio} that no shape parameter reads back as exactly; the nearest was written"),
                        );
                        1.0 / radius_ratio
                    });
                element
                    .leaf("shape", "ogive")
                    .number("shapeparameter", kappa);
            }
            NoseShape::PowerSeries { exponent } => {
                element
                    .leaf("shape", "power")
                    .number("shapeparameter", exponent);
            }
            NoseShape::ParabolicSeries { parameter } => {
                element
                    .leaf("shape", "parabolic")
                    .number("shapeparameter", parameter);
            }
            NoseShape::Haack { parameter } => {
                element
                    .leaf("shape", "haack")
                    .number("shapeparameter", parameter);
            }
            _ => {
                self.warn(
                    at,
                    "a nose shape a `.ork` has no name for; a cone was written",
                );
                element.leaf("shape", "conical");
            }
        }
    }

    /// A material as `<name type="…" density="…">Name</name>`.
    fn material(
        &mut self,
        element: &mut Element,
        at: &str,
        name: &str,
        material: &Material,
        want: &str,
    ) {
        let (kind, density) = match material.density {
            Density::Bulk { kg_m3 } => ("bulk", kg_m3),
            Density::Surface { kg_m2 } => ("surface", kg_m2),
            Density::Line { kg_m } => ("line", kg_m),
        };
        if kind != want {
            self.warn(
                at,
                format!(
                    "the material `{}` has a {kind} density where the part needs a {want} one; \
                     it reads back as a {want} density of the same number",
                    material.name
                ),
            );
        }
        let mut tag = xml::tag(name, material.name.clone());
        tag.with_attribute("type", kind)
            .with_attribute("density", xml::number(density));
        element.push(tag);
    }

    /// Leaves out the override flags kept on the element at `at` ([`Self::superseded`]) once they say
    /// something else than the design does. `holds` reads them back as the reader will, beside the
    /// numbers the element is written with: its mass, center and drag coefficient. An unedited design's
    /// were read by the same functions, so its flags stay as the file wrote them.
    fn flags_give_way(
        &mut self,
        at: &str,
        [mass_kg, cg_aft_m, cd]: [Option<f64>; 3],
        holds: impl FnOnce(&mut Values<'_>) -> bool,
    ) {
        // In the file's order: where the older flag and a newer one disagree, the later wins (ADR-095).
        // Its own tags alone ([`Self::held`]), so the time doesn't grow with the parts times the tags.
        let flags: Vec<&Kept> = self
            .held_at(at)
            .into_iter()
            .flat_map(|(read, held)| held.tags.iter().map(move |kept| (read, *kept)))
            .filter(|(read, tag)| {
                OVERRIDE_FLAGS.contains(&tag.element.name.as_str())
                    && tag.at[read.len()..]
                        .rsplit_once('/')
                        .is_some_and(|(on, _)| on.is_empty())
            })
            .map(|(_, tag)| tag)
            .collect();
        if flags.is_empty() {
            return;
        }
        let mut probe = xml::element("overrides");
        probe
            .maybe_number("overridemass", mass_kg)
            .maybe_number("overridecg", cg_aft_m)
            .maybe_number("overridecd", cd);
        for flag in &flags {
            probe.push(flag.element.clone());
        }
        let mut unused = Vec::new();
        if !holds(&mut Values::new(&probe, at, &mut unused)) {
            self.superseded
                .extend(flags.iter().map(|flag| flag.at.clone()));
        }
    }

    /// The overrides and whether they cover the parts inside, as the reader puts them back
    /// together: the mass flag decides, unless only the center of gravity is overridden. The drag
    /// override, `drag`, has its own flag.
    ///
    /// Where the reader kept the file's flags as written, all together (flags that disagree, a
    /// flag written twice or unreadable, the single older flag beside a drag override), no flag is
    /// written: the kept ones go back as the file had them, and a flag written beside them that
    /// the file did not have would change what they say. Beside a stage's center kept as written,
    /// a drag flag saying the override doesn't cover the parts is left out: it reads back the same
    /// without the tag, and a written one would come back kept (#1434).
    fn overrides(
        &mut self,
        element: &mut Element,
        at: &str,
        overrides: &Overrides,
        covers: bool,
        drag: Option<DragOverride>,
    ) {
        element
            .maybe_number("overridemass", overrides.mass_kg)
            .maybe_number("overridecg", overrides.cg_aft_m)
            .maybe_number("overridecd", drag.map(|d| d.coefficient));
        let kept_flags = [
            "overridesubcomponents",
            "overridesubcomponentsmass",
            "overridesubcomponentscg",
            "overridesubcomponentscd",
        ]
        .iter()
        .any(|name| self.keeps_tag(at, name));
        if !kept_flags && (overrides.mass_kg.is_some() || (overrides.cg_aft_m.is_none() && covers))
        {
            element.flag("overridesubcomponentsmass", covers);
        }
        if !kept_flags && overrides.cg_aft_m.is_some() {
            element.flag("overridesubcomponentscg", covers);
        }
        // A center kept as written (a stage's that doesn't cover its parts, with no mass
        // override: `stage_overrides` in `super::super::component`) has every flag beside it kept
        // as written on the way back in, so a drag flag the file didn't have would come back kept
        // (#1434). Left out, the drag override reads as not covering the parts, as it was read.
        // One that covers them, as an edited design's can, is written all the same, since the
        // drag needs it.
        let center_kept = self.keeps_tag(at, "overridecg");
        if let (false, Some(drag)) = (kept_flags, drag)
            && (drag.include_children || !center_kept)
        {
            element.flag("overridesubcomponentscd", drag.include_children);
        }
        if let Some(message) = left_out_overrides(overrides) {
            self.warn(at, message);
        }
    }

    /// A stage's override tags, an axial stage's or a parallel stage's, as the reader reads them
    /// back (`stage_overrides` in `super::super::component`).
    ///
    /// An override is the whole stage's, so its flags say it covers the stage's parts. An added
    /// mass ([`hpr_design::AddedMass`]) is a mass override that doesn't cover them: with a
    /// station, beside a center of gravity override that doesn't either; with none, alone or
    /// beside the whole stage's center, whose flag says it covers the parts.
    ///
    /// A `.ork` has one mass tag and one center tag, so it can't say an added mass beside a
    /// whole-stage mass override, or an added mass's station beside a whole-stage center. The
    /// added mass is then left out, with a warning.
    ///
    /// The reader gives a stage whose override covers its parts the rule OpenRocket weighs it by,
    /// its parts left in place ([`hpr_design::StageOverrideRule::PartsInPlace`], ADR-340). A
    /// stage under the default rule with a mass or center override and no stated inertia is
    /// written all the same, with a warning that its inertia is then OpenRocket's.
    fn stage_overrides(&mut self, element: &mut Element, at: &str, stage: &Stage) {
        let whole = &stage.overrides;
        let drag = stage.drag_override;
        // A center the reader kept as a number covers none of the stage's parts and comes with
        // no mass override (`stage_overrides` in `super::super::component`), and every flag was
        // kept beside it. A design that now states the stage's mass, its center or an added mass
        // says what those tags said, so they give way to what is written here. Put back, they
        // would replace it, and the stage would read back with the file's old center, or with
        // its added mass at the old station (#1479). A center kept because it isn't a number
        // (`Values::number`) says nothing the design states unless the design states a center:
        // beside a mass alone it goes back as kept.
        let states_center = whole.cg_aft_m.is_some()
            || stage
                .added_mass
                .as_ref()
                .is_some_and(|added| added.cg_aft_m.is_some());
        let states = states_center || whole.mass_kg.is_some() || stage.added_mass.is_some();
        let gives_way =
            |kept: &Kept| states_center || (states && finite(kept.element.text().trim()).is_some());
        if self.kept_tags(at, "overridecg").any(gives_way) {
            let replaced: Vec<String> = std::iter::once("overridecg")
                .chain(OVERRIDE_FLAGS)
                .flat_map(|name| {
                    self.kept_tags(at, name)
                        .map(|kept| kept.at.clone())
                        .collect::<Vec<_>>()
                })
                .collect();
            self.superseded.extend(replaced);
        }
        if stage.override_rule.is_rescaled()
            && (whole.mass_kg.is_some() || whole.cg_aft_m.is_some())
            && whole.inertia.is_none()
        {
            self.warn(
                at,
                "a stage's overrides under HPR Sim's default rule, which rescales and moves the \
                 stage as one body. OpenRocket, and HPR Sim reading the file back, leave its parts \
                 in place: its mass and center are the same, and its inertia is its parts' about \
                 that center",
            );
        }
        let added = match stage.added_mass {
            Some(added)
                if whole.mass_kg.is_some()
                    || (added.cg_aft_m.is_some() && whole.cg_aft_m.is_some()) =>
            {
                self.warn(
                    at,
                    "a stage's added mass beside an override of the whole stage's mass, or its \
                     station beside one of the whole stage's center of gravity, which a `.ork` \
                     can't say together; the added mass was left out. Read back, the stage \
                     weighs what its override says, or the added mass less, and its center and \
                     inertia can move with that",
                );
                None
            }
            added => added,
        };
        let (mass_kg, cg_aft_m) = match added {
            Some(added) => (Some(added.mass_kg), added.cg_aft_m.or(whole.cg_aft_m)),
            None => (whole.mass_kg, whole.cg_aft_m),
        };
        self.flags_give_way(
            at,
            [mass_kg, cg_aft_m, drag.map(|d| d.coefficient)],
            |values| {
                let (read, read_added, read_drag) = read_stage_overrides(values);
                (read.mass_kg, read.cg_aft_m) == (whole.mass_kg, whole.cg_aft_m)
                    && read_added == added
                    && read_drag.map(|d| d.include_children) == drag.map(|d| d.include_children)
            },
        );
        let Some(added) = added else {
            self.overrides(element, at, whole, !whole.is_empty(), drag);
            return;
        };
        element
            .maybe_number("overridemass", Some(added.mass_kg))
            .maybe_number("overridecg", added.cg_aft_m.or(whole.cg_aft_m))
            .maybe_number("overridecd", drag.map(|d| d.coefficient));
        let kept_flags = OVERRIDE_FLAGS.iter().any(|name| self.keeps_tag(at, name));
        if !kept_flags {
            element.flag("overridesubcomponentsmass", false);
            if added.cg_aft_m.is_some() || whole.cg_aft_m.is_some() {
                element.flag("overridesubcomponentscg", added.cg_aft_m.is_none());
            }
            if let Some(drag) = drag {
                element.flag("overridesubcomponentscd", drag.include_children);
            }
        }
        if let Some(message) = left_out_overrides(whole) {
            self.warn(at, message);
        }
    }

    /// The finish, by the word the reader turns into its roughness.
    ///
    /// OpenRocket and HPR Sim's reader take an outside part with none as regular paint, 60 µm
    /// (`super::super::attached::finish`), so a part left at the design's default finish gets that
    /// default's word. A finish whose roughness is none of OpenRocket's five is left out, with a
    /// warning that OpenRocket will read the part as regular paint. A part inside the body has no
    /// finish in OpenRocket, so none is written for it, and one the design gives it is warned of.
    /// A finish word the design keeps from the file replaces the one written here
    /// ([`super::kept`]).
    /// The word is found by roughness, to within 1 pm, since a named finish's roughness is a
    /// product (`20.0 * 1e-6` is not `20e-6`).
    fn finish(&mut self, element: &mut Element, at: &str, component: &Component) {
        let outside = matches!(
            component.part,
            Part::NoseCone(_)
                | Part::BodyTube(_)
                | Part::Transition(_)
                | Part::FinSet(_)
                | Part::TubeFinSet(_)
                | Part::LaunchLug(_)
                | Part::RailButton(_)
        );
        if !outside {
            if component.finish.is_some() {
                self.warn(
                    at,
                    format!(
                        "a surface finish on a part inside the body, which has none in \
                         OpenRocket; it was left out, and {NOTHING_DEPENDS}"
                    ),
                );
            }
            return;
        }
        let finish = component.finish.unwrap_or_default();
        let roughness_m = finish.roughness_m().ok();
        let word = roughness_m.and_then(|roughness_m| {
            [
                ("rough", 500e-6),
                ("unfinished", 150e-6),
                ("normal", 60e-6),
                ("smooth", 20e-6),
                ("polished", 2e-6),
            ]
            .into_iter()
            .find_map(|(word, roughness)| {
                ((roughness - roughness_m).abs() <= 1e-12).then_some(word)
            })
        });
        match word {
            Some(word) => {
                element.leaf("finish", word);
            }
            None => self.warn(
                at,
                format!(
                    "a surface finish that is none of OpenRocket's five; it was left out, and the \
                     part reads back as regular paint (60 µm). {}",
                    friction_read_back(roughness_m)
                ),
            ),
        }
    }

    /// Writes a second copy of a tag where what the design keeps of the file lies in one: a tag
    /// OpenRocket writes twice, such as a fin tab's place, has its second copy's attributes kept,
    /// and they need it there to go back to. The copy carries the first one's text, as
    /// OpenRocket's does.
    ///
    /// A tag that belongs to one configuration is written once for it by its own writer, and is
    /// not copied. A count is only believed as far as there could be copies to fill: the tags
    /// written here and everything kept in this element, one copy each. A design edited or built
    /// by hand could say `@length[2000000]`; what is kept there then has no place, and the splice
    /// warns of it, rather than two million copies being written.
    fn copies(&self, element: &mut Element, at: &str) {
        let on = self.held_at(at);
        let tags = on
            .iter()
            .flat_map(|(read, held)| held.tags.iter().map(move |kept| (*read, &kept.at)));
        let attributes = on
            .iter()
            .flat_map(|(read, held)| held.attributes.iter().map(move |kept| (*read, &kept.at)));
        let paths: Vec<&str> = tags
            .chain(attributes)
            .filter(|(_, path)| !self.superseded.contains(*path))
            .filter_map(|(read, path)| path[read.len()..].strip_prefix("/@"))
            .collect();
        let most = element.elements().count().saturating_add(paths.len());
        let steps: Vec<(String, usize)> = paths
            .iter()
            .filter_map(|rest| {
                let step = rest.split('/').next()?;
                let (name, index) = step.split_once('[')?;
                Some((name.to_owned(), index.strip_suffix(']')?.parse().ok()?))
            })
            .filter(|(name, index)| !name.contains('(') && *index < most)
            .collect();
        // How many of each tag are written, and what the first says.
        let mut written: BTreeMap<String, (usize, String)> = BTreeMap::new();
        for child in element.elements() {
            written
                .entry(tag_key(child))
                .or_insert_with(|| (0, child.text()))
                .0 += 1;
        }
        for (name, index) in steps {
            let Some((have, text)) = written.get_mut(&name) else {
                continue;
            };
            while *have <= index {
                element.leaf(&name, text.clone());
                *have += 1;
            }
        }
    }
}

/// The warning for the overrides a `.ork` has no tag for, an off-axis center of gravity and an
/// inertia, and what each reads back as, or `None` when there are none. An axial center of
/// gravity is written (`overridecg`), so read back the center sits on the axis at that station;
/// without one, the reader works it out from the shapes, as it does the inertia, which a mass
/// override scales ([`Overrides::apply`]).
fn left_out_overrides(overrides: &Overrides) -> Option<String> {
    let center = overrides.cg_xy_m.map(|_| {
        if overrides.cg_aft_m.is_some() {
            "its center of gravity sits on the axis, at the station its override gives"
        } else {
            "its center of gravity is worked out from its shape, on the axis"
        }
    });
    let inertia = overrides
        .inertia
        .map(|_| "its inertia is worked out from its shape and mass");
    let what = match (center, inertia) {
        (Some(_), Some(_)) => "the center of gravity off the axis and of the inertia",
        (Some(_), None) => "the center of gravity off the axis",
        (None, Some(_)) => "the inertia",
        (None, None) => return None,
    };
    let back: Vec<&str> = center.into_iter().chain(inertia).collect();
    Some(format!(
        "an override of {what}, which a `.ork` has no tag for; it was left out. Read back, {}",
        back.join(", and ")
    ))
}

/// What follows a parallel stage left out of the written file: its parts go with it. Nothing on
/// the axis is placed from it, and no override on the axis covers it, as `hpr-design` places it
/// beside the tube ([`Covered`]).
fn left_out_stage(stage: &Stage) -> String {
    let counted = stage
        .components
        .iter()
        .map(Counted::of_component)
        .fold(Counted::NOTHING, std::ops::BitOr::bitor);
    Lean::new(counted, &Around::default()).sentence(true)
}

/// Whether the part after `siblings[index]` is placed after it.
fn placed_after(siblings: &[Component], index: usize) -> bool {
    siblings
        .get(index + 1)
        .is_some_and(|next| matches!(next.position, Some(Position::After { .. })))
}

/// The paint the reader takes a part with no finish word as, m: OpenRocket's regular paint
/// (`super::super::attached::finish`).
const REGULAR_PAINT_M: f64 = 60e-6;

/// Which way a part's friction drag reads when a finish of `roughness_m` reads back as regular
/// paint ([`REGULAR_PAINT_M`]). The skin friction coefficient never falls as the roughness grows
/// (Niskanen 2009 eq. 3.81: the roughness-limited `0.032 (R_s/L)^0.2` rises with `R_s`, and
/// takes over from the smooth turbulent value at a Reynolds number that falls as `R_s` grows), so
/// a part smoother than the paint reads back rougher, its friction drag the same or higher, and
/// a rougher one the other way.
fn friction_read_back(roughness_m: Option<f64>) -> &'static str {
    match roughness_m {
        Some(roughness_m) if roughness_m < REGULAR_PAINT_M => {
            "That's rougher than the part was, so its friction drag can read high"
        }
        Some(roughness_m) if roughness_m > REGULAR_PAINT_M => {
            "That's smoother than the part was, so its friction drag can read low"
        }
        _ => "So its friction drag can read high or low",
    }
}

/// Which parts an element holds: the body components of a stage or a pod, or the parts on and
/// inside a body component or a tube.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Holder {
    /// A stage or a pod: nose cones, body tubes and transitions.
    Stack,
    /// A body component or an inner tube: everything else.
    Tube,
}

/// Whether `transition` is what the reader makes of a nose cone turned round: its aft end a
/// stated point, unclipped, with no aft shoulder.
fn turned_nose(component: &Component, transition: &Transition) -> bool {
    transition.aft_radius_m == 0.0
        && !component.auto.contains(&AutoDimension::AftRadius)
        && !transition.clipped
        && transition.aft_shoulder.is_none()
}

/// A nose cone's or transition's wall.
fn wall(element: &mut Element, wall: Wall) {
    match wall {
        Wall::Filled {} => {
            element.leaf("thickness", "filled");
        }
        Wall::Shell { thickness_m } => {
            element.number("thickness", thickness_m);
        }
    }
}

/// A shoulder at one end, when there is one.
fn shoulder(
    element: &mut Element,
    component: &Component,
    end: &str,
    shoulder: Option<&Shoulder>,
    which: AutoDimension,
) {
    let Some(shoulder) = shoulder else {
        return;
    };
    element
        .leaf(
            &format!("{end}shoulderradius"),
            dimension(component, which, shoulder.outer_radius_m),
        )
        .number(&format!("{end}shoulderlength"), shoulder.length_m)
        .number(&format!("{end}shoulderthickness"), shoulder.thickness_m);
    // The reader asks whether a shoulder is capped only when a cap could be there: a wall, and a
    // bore inside it when the radius is stated. Written otherwise, the tag would come back as one
    // the reader never asked for; and a cap there reads back as none whatever is written.
    let automatic = component.auto.contains(&which);
    if shoulder.thickness_m > 0.0 && (automatic || shoulder.thickness_m < shoulder.outer_radius_m) {
        element.flag(&format!("{end}shouldercapped"), shoulder.capped);
    }
}

/// Where a part sits along its parent, under the newer name with the end it is measured from.
fn axial_offset(element: &mut Element, position: Position) {
    let (method, value) = match position {
        Position::Top { aft_offset_m } => ("top", aft_offset_m),
        Position::Middle { aft_offset_m } => ("middle", aft_offset_m),
        Position::Bottom { aft_offset_m } => ("bottom", aft_offset_m),
        Position::After { aft_offset_m } => ("after", aft_offset_m),
        Position::Absolute { station_m } => ("absolute", station_m),
    };
    let mut tag = xml::tag("axialoffset", xml::number(value));
    tag.with_attribute("method", method);
    element.push(tag);
}

/// A dimension's text: the number, or `auto` with the number the reader reads back from it when
/// the component works it out for itself. A bare `auto` reads back as zero.
fn dimension(component: &Component, which: AutoDimension, value: f64) -> String {
    if !component.auto.contains(&which) {
        return xml::number(value);
    }
    let cached = (value.to_bits() != 0.0_f64.to_bits()).then_some(value);
    xml::dimension(Dimension::Automatic { cached })
}

/// The cluster pattern, scale and rotation in degrees that the reader turns into exactly `tube`'s
/// places, or `None` when there is none.
///
/// The reader puts pattern point `p` at `2 R s · Rot(θ − ρ) · p`. The scale `s` and rotation `ρ`
/// are estimated from the farthest point, and the shortest decimals near them tried until every
/// place comes back bit for bit.
fn cluster_written(tube: &InnerTube) -> Option<(&'static str, f64, f64)> {
    const NAMES: [&str; 13] = [
        "double", "3-row", "3-ring", "3-star", "4-row", "4-ring", "4-star", "5-ring", "5-star",
        "6-ring", "6-star", "9-grid", "9-star",
    ];
    let places = &tube.cluster_m;
    let (radius_m, angle_rad) = (tube.outer_radius_m, tube.angle_rad);
    let placed = |points: &[[f64; 2]], scale: f64, rotation_deg: f64| {
        let separation_m = 2.0 * radius_m * scale;
        let (sin, cos) = (angle_rad - rotation_deg.to_radians()).sin_cos();
        points.len() == places.len()
            && points.iter().zip(places).all(|(&[u, v], &[x, y])| {
                separation_m * (u * cos - v * sin) == x && separation_m * (u * sin + v * cos) == y
            })
    };
    for name in NAMES {
        let Some(points) = cluster_pattern(name) else {
            continue;
        };
        if points.len() != places.len() {
            continue;
        }
        if placed(&points, 1.0, 0.0) {
            return Some((name, 1.0, 0.0));
        }
        // The farthest point from the pattern's center says the most about both numbers.
        let Some(far) = (0..points.len()).max_by(|&a, &b| {
            let (pa, pb) = (points[a], points[b]);
            pa[0].hypot(pa[1]).total_cmp(&pb[0].hypot(pb[1]))
        }) else {
            continue;
        };
        let ([u, v], [x, y]) = (points[far], places[far]);
        let reach = u.hypot(v);
        if reach == 0.0 || radius_m == 0.0 {
            continue;
        }
        let scale = x.hypot(y) / reach / (2.0 * radius_m);
        let rotation_deg = (angle_rad - (y.atan2(x) - v.atan2(u))).to_degrees();
        for rotation_deg in [rotation_deg, rotation_deg - 360.0, rotation_deg + 360.0] {
            for scale_digits in 1..=17 {
                let scale = shortest(scale, scale_digits);
                for rotation_digits in 1..=17 {
                    let rotation_deg = shortest(rotation_deg, rotation_digits);
                    if placed(&points, scale, rotation_deg) {
                        return Some((name, scale, rotation_deg));
                    }
                }
            }
        }
    }
    None
}

/// `value` rounded to `digits` significant decimal digits.
fn shortest(value: f64, digits: usize) -> f64 {
    format!("{:.*e}", digits.saturating_sub(1), value)
        .parse()
        .unwrap_or(value)
}

/// A number the reader's conversion `read` turns into `target` bit for bit, near `guess`: the one
/// with the fewest significant digits when rounding `guess` finds one, and otherwise the nearest
/// found by stepping `guess` one unit in the last place at a time, up to 256 each way. `None` when
/// neither finds one, which a target the reader produced from some number in the first place
/// makes unlikely.
fn preimage(target: f64, guess: f64, read: impl Fn(f64) -> f64) -> Option<f64> {
    let hits = |x: f64| x.is_finite() && read(x).to_bits() == target.to_bits();
    if !guess.is_finite() {
        return None;
    }
    if let Some(found) = (1..=17)
        .map(|digits| shortest(guess, digits))
        .find(|x| hits(*x))
    {
        return Some(found);
    }
    let (mut up, mut down) = (guess, guess);
    for _ in 0..256 {
        up = up.next_up();
        if hits(up) {
            return Some(up);
        }
        down = down.next_down();
        if hits(down) {
            return Some(down);
        }
    }
    None
}

/// The places of the parallel stages hung on one tube, in the design's order: `fixed` gives
/// each stage's place found by its id, or none, rising; each run of stages with none takes places
/// between its neighbors', first those `kept` (where an older document's stages held something
/// kept), then the last of the `free` ones, rising. `None` when a run has too few places there.
fn between(fixed: &[Option<usize>], kept: &[usize], free: &[usize]) -> Option<Vec<usize>> {
    let mut placed: Vec<usize> = Vec::with_capacity(fixed.len());
    let mut index = 0;
    while index < fixed.len() {
        if let Some(place) = fixed[index] {
            placed.push(place);
            index += 1;
            continue;
        }
        let start = index;
        while index < fixed.len() && fixed[index].is_none() {
            index += 1;
        }
        let run = index - start;
        let (low, high) = (placed.last().copied(), fixed.get(index).copied().flatten());
        let within = |place: &usize| {
            low.is_none_or(|low| *place > low) && high.is_none_or(|high| *place < high)
        };
        let mut chosen: Vec<usize> = kept.iter().copied().filter(within).take(run).collect();
        let open: Vec<usize> = free.iter().copied().filter(within).collect();
        let more = run - chosen.len();
        chosen.extend(open.get(open.len().checked_sub(more)?..)?.iter().copied());
        chosen.sort_unstable();
        placed.extend(chosen);
    }
    Some(placed)
}

/// The tag a part read at path `at` was read from, its last step's name: `bodytube` for
/// `openrocket/rocket/stage[0]/bodytube[1]`.
fn read_tag(at: &str) -> Option<&str> {
    let last = at.rsplit('/').next()?;
    Some(last.split_once('[').map_or(last, |(name, _)| name))
}

/// Up to four names, joined for a sentence, and how many more there are.
fn list_of(names: &[&str]) -> String {
    const SHOWN: usize = 4;
    let shown = &names[..names.len().min(SHOWN)];
    let more = names.len() - shown.len();
    match (shown, more) {
        ([one], 0) => (*one).to_owned(),
        ([first, second], 0) => format!("{first} and {second}"),
        (_, 0) => {
            let (last, rest) = shown.split_last().unwrap_or((&"", &[]));
            format!("{}, and {last}", rest.join(", "))
        }
        _ => format!("{}, and {more} more", shown.join(", ")),
    }
}

/// Whether any stage or component of `design` has the id `id`.
fn holds_id(design: &Design, id: &str) -> bool {
    fn within(components: &[Component], id: &str) -> bool {
        components
            .iter()
            .any(|component| component.id == id || within(&component.children, id))
    }
    design
        .rocket
        .stages
        .iter()
        .any(|stage| stage.id == id || within(&stage.components, id))
}

/// Whether `id` is one the reader invents for a `<tag>` with no id of its own: the tag, a hyphen
/// and the part's count (`bodytube-3`).
fn invented(id: &str, tag: &str) -> bool {
    id.strip_prefix(tag)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|count| !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether `text` is a UUID as OpenRocket writes one: 8, 4, 4, 4 and 12 hexadecimal digits,
/// joined by hyphens.
pub(super) fn is_uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    groups.len() == 5
        && groups.iter().zip([8, 4, 4, 4, 12]).all(|(group, length)| {
            group.len() == length && group.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
}

#[cfg(test)]
pub(super) mod tests {
    use hpr_design::{AddedMass, Finish, StageOverrideRule};

    use super::super::super::{Design, design, read};
    use super::super::document;
    use super::*;

    /// A design read from `xml`, written out, and read back: the design, the one read back, the
    /// written text, and the export's warnings.
    fn round_trip(xml: &str) -> (Design, Design, String, Vec<Warning>) {
        let xml = uuids(xml);
        let file = read(xml.as_bytes()).expect("the test design reads").value;
        let original = design(&file).value;
        let written = document(&original);
        let text = written.value.to_xml();
        let file = read(text.as_bytes())
            .expect("the written design reads")
            .value;
        let back = design(&file).value;
        (original, back, text, written.warnings)
    }

    /// `xml` with each `<id>name</id>` made a UUID, as OpenRocket writes ids: the export leaves
    /// any other id out, since OpenRocket will not open a file holding one ([`id`]). The same name
    /// always gives the same UUID, so the tests can name their parts.
    pub(in super::super) fn uuids(xml: &str) -> String {
        let mut out = String::with_capacity(xml.len());
        let mut rest = xml;
        while let Some(start) = rest.find("<id>") {
            let (before, after) = rest.split_at(start + "<id>".len());
            out.push_str(before);
            let end = after.find("</id>").unwrap_or(after.len());
            let name = &after[..end];
            if is_uuid(name) {
                out.push_str(name);
            } else {
                // FNV-1a: a fixed hash, so the UUID is the same on every run.
                let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                    (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
                });
                out.push_str(&format!(
                    "{:08x}-0000-4000-8000-{:012x}",
                    hash >> 32,
                    hash & 0xffff_ffff_ffff
                ));
            }
            rest = &after[end..];
        }
        out.push_str(rest);
        out
    }

    /// `xml`'s design reads back the same, with nothing warned of, and is written the same again.
    fn same(xml: &str) -> String {
        let (original, back, text, warnings) = round_trip(xml);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(back, original, "{text}");
        assert_eq!(document(&back).value.to_xml(), text);
        text
    }

    /// A document holding one stage of `parts`, with nothing in it hpr keeps unread.
    fn rocket_of(parts: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Probe</name><referencetype>maximum</referencetype>
    <subcomponents><stage><name>Sustainer</name><id>sustainer</id><subcomponents>{parts}
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#
        )
    }

    /// A body tube 50 mm in radius holding `parts`, after a nose cone.
    fn tube_of(parts: &str) -> String {
        rocket_of(&format!(
            r#"
      <nosecone><name>Nose</name><id>nose</id>
        <material type="bulk" density="1000.0">Invented plastic</material>
        <length>0.25</length><thickness>0.002</thickness><shape>conical</shape>
        <aftradius>auto</aftradius></nosecone>
      <bodytube><name>Tube</name><id>tube</id>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.8</length><thickness>0.0015</thickness><radius>0.05</radius>
        <subcomponents>{parts}</subcomponents></bodytube>"#
        ))
    }

    /// A finish that reads back as regular paint says which way the friction drag leans: up
    /// for a smoother finish, down for a rougher one, either way when its roughness can't be
    /// read (#952). The `hpr` crate's tests pin the drag itself.
    #[test]
    fn a_finish_read_back_as_paint_says_which_way_the_friction_leans() {
        assert!(friction_read_back(Some(20e-6)).ends_with("can read high"));
        assert!(friction_read_back(Some(100e-6)).ends_with("can read low"));
        assert!(friction_read_back(None).ends_with("can read high or low"));
        let tube = |finish: Finish| {
            let (mut built, _, _, _) = round_trip(&tube_of(""));
            built.rocket.stages[0].components[1].finish = Some(finish);
            document(&built).warnings
        };
        let rougher = tube(Finish::Custom {
            roughness_m: 100e-6,
        });
        assert!(
            rougher
                .iter()
                .any(|w| w.message.ends_with("its friction drag can read low")),
            "{rougher:?}"
        );
    }

    /// A part left at the design's default finish, 20 µm, is written as `smooth`, so the file flies
    /// as the design does: OpenRocket and the reader take an outside part with no `<finish>` as
    /// regular paint, 60 µm (#216). A part inside the body is given none, and one the design gives
    /// it is warned of. A finish that is none of OpenRocket's five is left out, and the warning says
    /// how OpenRocket will read the part. Each named finish whose roughness is one of the five is
    /// written with that word.
    #[test]
    fn a_part_at_the_default_finish_is_written_with_its_word() {
        let (mut built, _, _, _) = round_trip(&tube_of(
            r#"
          <innertube><name>Mount</name><id>mount</id><axialoffset method="bottom">0.0</axialoffset>
            <length>0.2</length><outerradius>0.0127</outerradius><thickness>0.0005</thickness>
          </innertube>
          <launchlug><name>Lug</name><id>lug</id><axialoffset method="top">0.2</axialoffset>
            <length>0.03</length><radius>0.005</radius><thickness>0.001</thickness></launchlug>"#,
        ));
        let components = &mut built.rocket.stages[0].components;
        components[0].finish = None;
        components[1].finish = None;
        for child in &mut components[1].children {
            child.finish = match child.part {
                Part::LaunchLug(_) => Some(Finish::OptimumPaint {}),
                _ => Some(Finish::MassProductionPaint {}),
            };
        }
        let written = document(&built);
        let text = written.value.to_xml();
        assert_eq!(text.matches("<finish>smooth</finish>").count(), 2, "{text}");
        assert_eq!(text.matches("<finish>").count(), 2, "{text}");
        let messages: Vec<&str> = written
            .warnings
            .iter()
            .map(|w| w.message.as_str())
            .collect();
        assert_eq!(messages.len(), 2, "{messages:?}");
        assert!(
            messages
                .iter()
                .any(|m| m.contains("the part reads back as regular paint (60 µm)")),
            "{messages:?}"
        );
        // Smoother than the paint, so read back it's rougher, and its friction drag can only
        // rise (#952).
        assert!(
            messages.iter().any(|m| m.ends_with(
                "That's rougher than the part was, so its friction drag can \
                                      read high"
            )),
            "{messages:?}"
        );
        assert!(
            messages.iter().any(|m| m.contains("inside the body")),
            "{messages:?}"
        );
        // Each named finish on one of OpenRocket's five roughnesses gets that word.
        for (finish, word) in [
            (Finish::RawWood {}, "rough"),
            (Finish::DipGalvanized {}, "unfinished"),
            (Finish::MassProductionPaint {}, "smooth"),
            (Finish::SheetMetal {}, "polished"),
        ] {
            let mut named = built.clone();
            named.rocket.stages[0].components[0].finish = Some(finish);
            let text = document(&named).value.to_xml();
            let nose = &text[text.find("<nosecone>").unwrap()..text.find("</nosecone>").unwrap()];
            assert!(
                nose.contains(&format!("<finish>{word}</finish>")),
                "{finish:?}: {nose}"
            );
        }
        let file = read(text.as_bytes())
            .expect("the written design reads")
            .value;
        let back = design(&file).value;
        let components = &back.rocket.stages[0].components;
        for body in &components[..2] {
            let roughness_m = body.finish.expect("a finish").roughness_m().unwrap();
            assert!(
                (roughness_m - 20e-6).abs() <= 1e-12,
                "{}: {roughness_m}",
                body.id
            );
        }
        for child in &components[1].children {
            let expected = match child.part {
                Part::LaunchLug(_) => Some(Finish::Custom { roughness_m: 60e-6 }),
                _ => None,
            };
            assert_eq!(child.finish, expected, "{}", child.id);
        }
    }

    /// The spine: every shape, walls stated, filled and left out, shoulders capped and not,
    /// automatic radii with and without a cached number, finishes, and overrides.
    #[test]
    fn the_body_components_round_trip() {
        let text = same(&rocket_of(
            r#"
      <nosecone><name>Nose</name><id>nose</id><finish>polished</finish>
        <overridemass>0.3</overridemass><overridecg>0.12</overridecg>
        <overridesubcomponentsmass>true</overridesubcomponentsmass>
        <overridesubcomponentscg>true</overridesubcomponentscg>
        <material type="bulk" density="1250.0">Invented plastic</material>
        <length>0.2</length><thickness>0.0015</thickness>
        <shape>ogive</shape><shapeparameter>0.7</shapeparameter>
        <aftradius>auto 0.03</aftradius><aftshoulderradius>auto</aftshoulderradius>
        <aftshoulderlength>0.04</aftshoulderlength><aftshoulderthickness>0.0015</aftshoulderthickness>
        <aftshouldercapped>true</aftshouldercapped><isflipped>false</isflipped></nosecone>
      <bodytube><name>Upper</name><id>upper</id><finish>smooth</finish>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.5</length><thickness>0.0012</thickness><radius>0.03</radius></bodytube>
      <transition><name>Taper</name><id>taper</id><finish>rough</finish>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.06</length><thickness>0.002</thickness><shape>haack</shape>
        <shapeparameter>0.3333333333333333</shapeparameter><shapeclipped>false</shapeclipped>
        <foreradius>auto</foreradius><aftradius>0.025</aftradius>
        <foreshoulderradius>0.0285</foreshoulderradius><foreshoulderlength>0.03</foreshoulderlength>
        <foreshoulderthickness>0.001</foreshoulderthickness><foreshouldercapped>true</foreshouldercapped>
        <aftshoulderradius>0.0235</aftshoulderradius><aftshoulderlength>0.02</aftshoulderlength>
        <aftshoulderthickness>0.001</aftshoulderthickness><aftshouldercapped>false</aftshouldercapped>
      </transition>
      <bodytube><name>Lower</name><id>lower</id><finish>unfinished</finish>
        <overridesubcomponentsmass>true</overridesubcomponentsmass>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.4</length><radius>auto 0.025</radius></bodytube>
      <bodytube><name>Solid</name><id>solid</id><finish>normal</finish>
        <material type="bulk" density="700.0">Invented wood</material>
        <length>0.05</length><thickness>filled</thickness><radius>0.025</radius></bodytube>
      <transition><name>Boat tail</name><id>tail</id>
        <material type="bulk" density="1250.0">Invented plastic</material>
        <length>0.05</length><thickness>filled</thickness><shape>power</shape>
        <shapeparameter>0.5</shapeparameter><foreradius>0.025</foreradius>
        <aftradius>0.018</aftradius></transition>
      <nosecone><name>Tail cone</name><id>tailcone</id>
        <material type="bulk" density="1250.0">Invented plastic</material>
        <length>0.04</length><thickness>0.001</thickness><shape>parabolic</shape>
        <shapeparameter>0.75</shapeparameter><aftradius>0.018</aftradius>
        <isflipped>true</isflipped></nosecone>"#,
        ));
        assert!(text.contains("<thickness>filled</thickness>"), "{text}");
        assert!(
            text.contains("<shapeparameter>0.7</shapeparameter>"),
            "{text}"
        );
    }

    /// A shoulder's cap is asked for only where a cap could be, so where it could not the tag is
    /// left for what the design keeps of the file, not written: a shoulder whose wall fills it.
    #[test]
    fn a_shoulder_cap_is_written_only_where_it_is_read() {
        let text = same(&rocket_of(
            r#"
      <nosecone><name>Nose</name><id>nose</id>
        <length>0.2</length><thickness>0.002</thickness><shape>conical</shape>
        <aftradius>0.03</aftradius><aftshoulderradius>0.028</aftshoulderradius>
        <aftshoulderlength>0.04</aftshoulderlength><aftshoulderthickness>0.028</aftshoulderthickness>
        </nosecone>"#,
        ));
        assert!(!text.contains("shouldercapped"), "{text}");
    }

    /// A stage's override covers everything inside it, and a second stage's parts count from
    /// their own stage.
    #[test]
    fn stages_and_their_overrides_round_trip() {
        same(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Two stages</name><referencetype>maximum</referencetype>
    <subcomponents>
      <stage><name>Sustainer</name><id>upper-stage</id>
        <overridemass>1.25</overridemass><overridecg>0.4</overridecg>
        <overridesubcomponentsmass>true</overridesubcomponentsmass>
        <overridesubcomponentscg>true</overridesubcomponentscg>
        <subcomponents>
          <nosecone><name>Nose</name><id>nose</id><length>0.2</length><thickness>0.002</thickness>
            <shape>ellipsoid</shape><aftradius>0.02</aftradius></nosecone>
          <bodytube><name>Tube</name><id>tube</id><length>0.4</length><thickness>0.001</thickness>
            <radius>auto</radius></bodytube>
        </subcomponents></stage>
      <stage><name>Booster</name><id>booster</id><overridecg>0.2</overridecg>
        <overridesubcomponentscg>true</overridesubcomponentscg>
        <subcomponents>
          <bodytube><name>Tube</name><id>booster-tube</id><length>0.3</length>
            <thickness>0.001</thickness><radius>0.02</radius></bodytube>
        </subcomponents></stage>
    </subcomponents></rocket>
</openrocket>"#,
        );
    }

    /// A stage's center override that doesn't cover its parts, beside a drag override, neither
    /// with a flag, on a stage on the axis and on a parallel one, reads back as the same design:
    /// the reader keeps the center as written, and the export adds no drag flag that the read-back
    /// would keep beside it (#1434). Edited to cover the parts, the drag override keeps its flag.
    #[test]
    fn a_stage_center_beside_a_drag_override_with_no_flags_reads_back_the_same() {
        let overrides = "<overridecg>0.2</overridecg><overridecd>0.5</overridecd>";
        let axial = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Probe</name><referencetype>maximum</referencetype>
    <subcomponents><stage><name>Sustainer</name><id>sustainer</id>{overrides}<subcomponents>
      <bodytube><name>Tube</name><id>tube</id>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.8</length><thickness>0.0015</thickness><radius>0.05</radius></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#
        );
        let parallel = tube_of(&format!(
            r#"
          <parallelstage><name>Boosters</name><id>boosters</id>{overrides}
            <instancecount>2</instancecount><radiusoffset method="free">0.07</radiusoffset>
            <axialoffset method="bottom">0.0</axialoffset>
            <subcomponents>
              <bodytube><name>Booster</name><id>booster</id>
                <material type="bulk" density="700.0">Invented paper</material>
                <length>0.3</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>
            </subcomponents></parallelstage>"#
        ));
        for (what, xml) in [("on the axis", axial), ("parallel", parallel)] {
            let (original, back, text, _) = round_trip(&xml);
            let stage = original
                .rocket
                .stages
                .iter()
                .find(|stage| stage.drag_override.is_some())
                .unwrap_or_else(|| panic!("{what}: a stage with a drag override"));
            assert_eq!(
                stage
                    .drag_override
                    .map(|d| (d.coefficient, d.include_children)),
                Some((0.5, false)),
                "{what}"
            );
            assert!(
                !text.contains("<overridesubcomponentscd>"),
                "{what}: {text}"
            );
            assert_eq!(back, original, "{what}: {text}");
            assert_eq!(document(&back).value.to_xml(), text, "{what}");
            // Edited to cover the parts, the drag override is written with its flag, and reads
            // back covering them.
            let mut edited = original.clone();
            for stage in &mut edited.rocket.stages {
                if let Some(drag) = stage.drag_override.as_mut() {
                    drag.include_children = true;
                }
            }
            let text = document(&edited).value.to_xml();
            assert_eq!(
                text.matches("<overridesubcomponentscd>true</overridesubcomponentscd>")
                    .count(),
                1,
                "{what}: {text}"
            );
            let file = read(text.as_bytes())
                .expect("the edited design reads")
                .value;
            let back = design(&file).value;
            assert!(
                back.rocket
                    .stages
                    .iter()
                    .filter_map(|stage| stage.drag_override)
                    .all(|drag| drag.include_children),
                "{what}: {text}"
            );
        }
    }

    /// Every part inside a body tube: a coupler whose radius is the tube's bore with a bulkhead in
    /// it, a motor tube in a cluster, rings with automatic radii, and the packed parts, one of
    /// them off the axis and with a center-of-gravity override alone.
    #[test]
    fn the_parts_inside_round_trip() {
        let text = same(&tube_of(
            r#"
          <tubecoupler><name>Coupler</name><id>coupler</id>
            <axialoffset method="bottom">0.05</axialoffset>
            <material type="bulk" density="700.0">Invented paper</material>
            <length>0.1</length><outerradius>auto</outerradius><thickness>0.002</thickness>
            <subcomponents>
              <bulkhead><name>Bulkhead</name><id>bulkhead</id>
                <axialoffset method="top">0.0</axialoffset>
                <material type="bulk" density="600.0">Invented plywood</material>
                <length>0.006</length><outerradius>auto 0.0465</outerradius></bulkhead>
            </subcomponents></tubecoupler>
          <innertube><name>Motor tube</name><id>mmt</id>
            <axialoffset method="bottom">0.01</axialoffset>
            <material type="bulk" density="700.0">Invented paper</material>
            <length>0.2</length><outerradius>0.0127</outerradius><thickness>0.0005</thickness>
            <radialposition>0.0</radialposition><angleoffset>30.0</angleoffset>
            <clusterconfiguration>4-ring</clusterconfiguration><clusterscale>1.1</clusterscale>
            <clusterrotation>15.0</clusterrotation></innertube>
          <centeringring><name>Ring</name><id>ring</id>
            <axialoffset method="bottom">-0.01</axialoffset>
            <material type="bulk" density="600.0">Invented plywood</material>
            <length>0.005</length><outerradius>auto</outerradius><innerradius>auto 0.0127</innerradius>
            </centeringring>
          <centeringring><name>Stated ring</name><id>ring-2</id>
            <axialoffset method="middle">0.0</axialoffset>
            <material type="bulk" density="600.0">Invented plywood</material>
            <length>0.005</length><outerradius>0.0485</outerradius><innerradius>0.01</innerradius>
            </centeringring>
          <parachute><name>Main</name><id>main</id>
            <axialoffset method="top">0.02</axialoffset>
            <packedlength>0.08</packedlength><packedradius>auto</packedradius>
            <radialposition>0.0</radialposition><angleoffset>0.0</angleoffset>
            <material type="surface" density="0.067">Invented nylon</material>
            <diameter>0.9</diameter><linecount>8</linecount><linelength>0.8</linelength>
            <linematerial type="line" density="0.0023">Invented line</linematerial></parachute>
          <streamer><name>Streamer</name><id>streamer</id>
            <axialoffset method="after">0.01</axialoffset>
            <packedlength>0.03</packedlength><packedradius>0.02</packedradius>
            <radialposition>0.0</radialposition><angleoffset>0.0</angleoffset>
            <material type="surface" density="0.05">Invented film</material>
            <striplength>1.2</striplength><stripwidth>0.05</stripwidth></streamer>
          <shockcord><name>Cord</name><id>cord</id>
            <axialoffset method="absolute">0.5</axialoffset>
            <packedlength>0.04</packedlength><packedradius>0.015</packedradius>
            <radialposition>0.0</radialposition><angleoffset>0.0</angleoffset>
            <material type="line" density="0.01">Invented nylon strap</material>
            <cordlength>2.5</cordlength></shockcord>
          <masscomponent><name>Altimeter</name><id>altimeter</id>
            <axialoffset method="top">0.1</axialoffset>
            <overridecg>0.01</overridecg><overridesubcomponentscg>true</overridesubcomponentscg>
            <packedlength>0.03</packedlength><packedradius>0.01</packedradius>
            <radialposition>0.02</radialposition><angleoffset>119.99999999999999</angleoffset>
            <mass>0.05</mass></masscomponent>"#,
        ));
        for tag in [
            "<tubecoupler>",
            "<innertube>",
            "<bulkhead>",
            "<centeringring>",
        ] {
            assert!(text.contains(tag), "{tag}: {text}");
        }
        assert!(text.contains("<clusterconfiguration>4-ring</clusterconfiguration>"));
    }

    /// Every part on a body tube: each fin outline, with tabs measured from the front, a fillet
    /// and a cant; tube fins of an automatic radius; a row of lugs; rail buttons measured from
    /// each end; and a pod set, placed from the tube's surface in the file and written as the
    /// distance it is.
    #[test]
    fn the_parts_outside_round_trip() {
        let text = same(&tube_of(
            r#"
          <trapezoidfinset><name>Fins</name><id>fins</id>
            <instancecount>3</instancecount><fincount>3</fincount><radiusoffset>0.0</radiusoffset>
            <angleoffset>0.0</angleoffset><rotation>0.0</rotation>
            <axialoffset method="bottom">0.0</axialoffset><position type="bottom">0.0</position>
            <material type="bulk" density="600.0">Invented plywood</material>
            <thickness>0.003</thickness><crosssection>airfoil</crosssection><cant>1.5</cant>
            <tabheight>0.01</tabheight><tablength>0.05</tablength>
            <tabposition relativeto="center">0.004</tabposition>
            <filletradius>0.005</filletradius>
            <filletmaterial type="bulk" density="1100.0">Invented epoxy</filletmaterial>
            <rootchord>0.12</rootchord><tipchord>0.05</tipchord><sweeplength>0.06</sweeplength>
            <height>0.08</height></trapezoidfinset>
          <ellipticalfinset><name>Canards</name><id>canards</id>
            <instancecount>4</instancecount><angleoffset>45.0</angleoffset>
            <axialoffset method="top">0.1</axialoffset>
            <material type="bulk" density="600.0">Invented plywood</material>
            <thickness>0.002</thickness><crosssection>rounded</crosssection>
            <tabheight>0.005</tabheight><tablength>0.02</tablength>
            <tabposition relativeto="end">-0.01</tabposition>
            <rootchord>0.06</rootchord><height>0.03</height></ellipticalfinset>
          <freeformfinset><name>Strakes</name><id>strakes</id>
            <instancecount>2</instancecount><angleoffset>90.0</angleoffset>
            <axialoffset method="middle">0.0</axialoffset>
            <material type="bulk" density="600.0">Invented plywood</material>
            <thickness>0.002</thickness><crosssection>square</crosssection><cant>-0.25</cant>
            <finpoints><point x="0.0" y="0.0"/><point x="0.03" y="0.02"/>
              <point x="0.1" y="0.02"/><point x="0.12" y="0.0"/></finpoints></freeformfinset>
          <tubefinset><name>Tube fins</name><id>tube-fins</id>
            <instancecount>6</instancecount><angleoffset>10.0</angleoffset>
            <axialoffset method="bottom">-0.02</axialoffset>
            <material type="bulk" density="700.0">Invented paper</material>
            <length>0.08</length><radius>auto</radius><thickness>0.0008</thickness></tubefinset>
          <launchlug><name>Lugs</name><id>lugs</id>
            <instancecount>2</instancecount><instanceseparation>0.1</instanceseparation>
            <angleoffset>45.0</angleoffset><axialoffset method="middle">0.02</axialoffset>
            <material type="bulk" density="700.0">Invented paper</material>
            <radius>0.004</radius><length>0.03</length><thickness>0.0005</thickness></launchlug>
          <railbutton><name>Buttons</name><id>buttons</id>
            <instancecount>2</instancecount><instanceseparation>0.3</instanceseparation>
            <angleoffset>180.0</angleoffset><axialoffset method="bottom">-0.05</axialoffset>
            <material type="bulk" density="1400.0">Invented acetal</material>
            <outerdiameter>0.0102</outerdiameter><innerdiameter>0.0062</innerdiameter>
            <height>0.0071</height><baseheight>0.0015</baseheight>
            <flangeheight>0.0016</flangeheight></railbutton>
          <railbutton><name>Top button</name><id>button-top</id>
            <axialoffset method="top">0.123</axialoffset>
            <outerdiameter>0.0102</outerdiameter><innerdiameter>0.0062</innerdiameter>
            <height>0.0071</height><baseheight>0.0015</baseheight>
            <flangeheight>0.0016</flangeheight></railbutton>
          <railbutton><name>Middle button</name><id>button-middle</id>
            <instancecount>3</instancecount><instanceseparation>0.07</instanceseparation>
            <axialoffset method="middle">0.011</axialoffset>
            <outerdiameter>0.0102</outerdiameter><innerdiameter>0.0062</innerdiameter>
            <height>0.0071</height><baseheight>0.0015</baseheight>
            <flangeheight>0.0016</flangeheight></railbutton>
          <railbutton><name>Placed button</name><id>button-absolute</id>
            <axialoffset method="absolute">0.777</axialoffset>
            <outerdiameter>0.0102</outerdiameter><innerdiameter>0.0062</innerdiameter>
            <height>0.0071</height><baseheight>0.0015</baseheight>
            <flangeheight>0.0016</flangeheight></railbutton>
          <podset><name>Pods</name><id>pods</id>
            <instancecount>2</instancecount><radiusoffset method="surface">0.0</radiusoffset>
            <angleoffset>90.0</angleoffset><axialoffset method="top">0.1</axialoffset>
            <subcomponents>
              <bodytube><name>Pod</name><id>pod</id>
                <material type="bulk" density="700.0">Invented paper</material>
                <length>0.15</length><thickness>0.001</thickness><radius>0.012</radius></bodytube>
            </subcomponents></podset>"#,
        ));
        assert!(text.contains(r#"<radiusoffset method="free">"#), "{text}");
        // With nothing kept to say which end the file measured a tab from, it is the front.
        assert_eq!(text.matches(r#"relativeto="front""#).count(), 2, "{text}");
    }

    /// What the design keeps of the file goes back where it was, and says which tag a part was
    /// written as: a part hpr does not read keeps its place among the parts it stood between;
    /// a nose cone turned round and an engine block come back as themselves, not as the
    /// transition and inner tube the design holds; a fin tab's second place is written for its
    /// kept frame to go back on, and the first is measured from that same end.
    #[test]
    fn what_the_design_keeps_goes_back_where_it_was() {
        let text = same(&rocket_of(
            r#"
      <bodytube><name>Tube</name><id>tube</id>
        <length>0.8</length><thickness>0.0015</thickness><radius>0.05</radius>
        <subcomponents>
          <masscomponent><name>First</name><id>first</id>
            <axialoffset method="top">0.1</axialoffset><mass>0.01</mass>
            <appearance><paint red="255" green="0" blue="0"/></appearance></masscomponent>
          <parallelstage><name>Booster</name><id>kept</id></parallelstage>
          <engineblock><name>Block</name><id>block</id>
            <axialoffset method="top">0.3</axialoffset>
            <material type="bulk" density="700.0" group="PaperProducts">Invented paper</material>
            <length>0.005</length><outerradius>0.019</outerradius><thickness>0.004</thickness>
            </engineblock>
          <trapezoidfinset><name>Fins</name><id>fins</id>
            <instancecount>3</instancecount><radiusoffset method="surface">0.0</radiusoffset>
            <angleoffset method="relative">0.0</angleoffset>
            <axialoffset method="bottom">0.0</axialoffset><thickness>0.003</thickness>
            <tabheight>0.01</tabheight><tablength>0.05</tablength>
            <tabposition relativeto="center">0.004</tabposition>
            <tabposition relativeto="middle">0.004</tabposition>
            <rootchord>0.12</rootchord><tipchord>0.05</tipchord><sweeplength>0.06</sweeplength>
            <height>0.08</height></trapezoidfinset>
          <masscomponent><name>Second</name><id>second</id>
            <axialoffset method="top">0.2</axialoffset><mass>0.02</mass>
            <appearance><paint red="0" green="0" blue="255"/></appearance></masscomponent>
        </subcomponents></bodytube>
      <nosecone><name>Tail cone</name><id>tailcone</id>
        <material type="bulk" density="1250.0" group="Plastics">Invented plastic</material>
        <length>0.04</length><thickness>0.001</thickness><shape>conical</shape>
        <aftradius>0.05</aftradius><isflipped>true</isflipped></nosecone>"#,
        ));
        let first = text.find("<name>First</name>").expect("the first part");
        let kept = text.find("<parallelstage>").expect("the kept part");
        let second = text.find("<name>Second</name>").expect("the second part");
        assert!(first < kept && kept < second, "{text}");
        assert_eq!(text.matches("<appearance>").count(), 2, "{text}");
        assert!(text.contains("<engineblock>"), "{text}");
        assert!(text.contains("<isflipped>true</isflipped>"), "{text}");
        assert!(text.contains(r#"<tabposition relativeto="center">0.004</tabposition>"#));
        assert!(text.contains(r#"<tabposition relativeto="middle">0.004</tabposition>"#));
    }

    /// A fin tab whose file writes its place twice, as OpenRocket 24.12 saves one, goes back with
    /// its second word, and the number is measured from the end that word names: read back by its
    /// last copy, as OpenRocket reads it, the tab is where the design puts it, moved or not
    /// (#1067). A file that writes three goes back by its third.
    #[test]
    fn a_tab_placed_twice_reads_back_where_the_design_puts_it() {
        fn tab(built: &mut Design) -> &mut hpr_design::fins::FinTab {
            let Part::FinSet(fins) = &mut built.rocket.stages[0].components[1].children[0].part
            else {
                panic!("not a fin set");
            };
            fins.tab.as_mut().expect("a tab")
        }
        let copies: [(&[&str], &str); 6] = [
            (&["front", "top"], "0.004"),
            (&["center", "middle"], "0.004"),
            (&["end", "bottom"], "-0.01"),
            (&["center", "absolute"], "0.004"),
            (&["front", "after"], "-0.08"),
            (&["front", "middle", "bottom"], "-0.01"),
        ];
        for (words, number) in copies {
            let second = words[words.len() - 1];
            let places: String = words
                .iter()
                .map(|word| format!(r#"<tabposition relativeto="{word}">{number}</tabposition>"#))
                .collect();
            let xml = uuids(&tube_of(&format!(
                r#"
          <trapezoidfinset><name>Fins</name><id>fins</id>
            <instancecount>3</instancecount><axialoffset method="bottom">0.0</axialoffset>
            <thickness>0.003</thickness>
            <tabheight>0.01</tabheight><tablength>0.05</tablength>
            {places}
            <rootchord>0.12</rootchord><tipchord>0.05</tipchord><sweeplength>0.06</sweeplength>
            <height>0.08</height></trapezoidfinset>"#
            )));
            let file = read(xml.as_bytes()).expect("the test design reads").value;
            let read_in = design(&file);
            assert!(
                read_in.warnings.is_empty(),
                "{second}: {:?}",
                read_in.warnings
            );
            let mut built = read_in.value;
            for moved_m in [None, Some(0.0213)] {
                if let Some(moved_m) = moved_m {
                    tab(&mut built).offset_m = moved_m;
                }
                let written = document(&built);
                assert!(
                    written.warnings.is_empty(),
                    "{second}: {:?}",
                    written.warnings
                );
                let text = written.value.to_xml();
                assert_eq!(text.matches("<tabposition").count(), words.len(), "{text}");
                let last = text.rfind("<tabposition").expect("a place");
                assert!(
                    text[last..].starts_with(&format!(r#"<tabposition relativeto="{second}">"#)),
                    "{text}"
                );
                let file = read(text.as_bytes())
                    .expect("the written design reads")
                    .value;
                let mut back = design(&file).value;
                assert_eq!(
                    tab(&mut back).offset_m.to_bits(),
                    tab(&mut built).offset_m.to_bits(),
                    "{second}, moved to {moved_m:?}: {text}"
                );
            }
        }
    }

    /// Each of OpenRocket's cluster patterns, turned and scaled, is written as a pattern, scale
    /// and rotation that read back to the same places.
    #[test]
    fn every_cluster_reads_back_to_the_same_places() {
        let patterns = [
            "double", "3-row", "3-ring", "3-star", "4-row", "4-ring", "4-star", "5-ring", "5-star",
            "6-ring", "6-star", "9-grid", "9-star",
        ];
        for (k, name) in (0_u32..).zip(patterns) {
            let k = f64::from(k);
            let (scale, rotation, angle) = (1.0 + 0.05 * k, 7.5 * k - 20.0, 12.0 * k);
            same(&tube_of(&format!(
                r#"
          <innertube><name>Cluster</name><id>cluster</id>
            <axialoffset method="bottom">0.0</axialoffset>
            <length>0.2</length><outerradius>0.0095</outerradius><thickness>0.0005</thickness>
            <radialposition>0.0</radialposition><angleoffset>{angle}</angleoffset>
            <clusterconfiguration>{name}</clusterconfiguration><clusterscale>{scale}</clusterscale>
            <clusterrotation>{rotation}</clusterrotation></innertube>"#
            )));
        }
    }

    /// An angle in radians is written as degrees that read back as exactly it, a whole-degree
    /// angle as the whole number, including one read from float dust.
    #[test]
    fn angles_read_back_to_the_same_bits() {
        for degrees in [
            0.0,
            -0.0,
            1.5,
            -3.98,
            19.0,
            45.0,
            90.0,
            119.999_999_999_999_99,
            120.0,
            180.0,
            359.9,
            1e-9,
            7200.25,
        ] {
            let radians = f64::to_radians(degrees);
            let written = preimage(radians, radians.to_degrees(), f64::to_radians)
                .expect("an angle the reader made has degrees");
            assert_eq!(
                written.to_radians().to_bits(),
                radians.to_bits(),
                "{degrees}"
            );
        }
        let right = 90.0_f64.to_radians();
        assert_eq!(
            preimage(right, right.to_degrees(), f64::to_radians),
            Some(90.0)
        );
    }

    /// The ogive's radius ratio is the reciprocal of the file's parameter; the parameter written
    /// reads back as the ratio exactly.
    #[test]
    fn ogive_parameters_read_back_to_the_same_bits() {
        for kappa in [
            1.0,
            0.7,
            0.3,
            0.123_456_789,
            0.999_999_999_999,
            1e-6,
            0.1 + 0.2,
        ] {
            let ratio = 1.0 / kappa;
            let written = preimage(ratio, 1.0 / ratio, |k| 1.0 / k).expect("a parameter");
            assert_eq!((1.0 / written).to_bits(), ratio.to_bits(), "{kappa}");
        }
    }

    /// What a design holds that a `.ork` cannot say is warned of rather than written wrong.
    #[test]
    fn what_a_ork_cannot_say_is_warned_of() {
        let xml = rocket_of(
            r#"
      <bodytube><name>Tube</name><id>tube</id><finish>normal</finish><length>0.3</length>
        <thickness>0.001</thickness><radius>0.02</radius></bodytube>"#,
        );
        let file = read(uuids(&xml).as_bytes()).expect("reads").value;
        let mut original = design(&file).value;
        let tube = &mut original.rocket.stages[0].components[0];
        tube.finish = Some(Finish::Custom { roughness_m: 33e-6 });
        tube.overrides.cg_xy_m = Some([0.001, 0.0]);
        original.rocket.reference_diameter = ReferenceDiameter::NoseBase {};
        let warnings = document(&original).warnings;
        assert_eq!(warnings.len(), 3, "{warnings:?}");
        assert!(warnings.iter().all(|w| w.kind == WarningKind::Dropped));
    }

    /// The overrides a `.ork` has no tag for say what each reads back as (#952): an off-axis
    /// center beside an axial one keeps the axial station, on the axis; without one the center is
    /// the shape's; an inertia is the shape's and mass's. Read back, the axial override is there.
    #[test]
    fn an_override_left_out_says_what_it_reads_back_as() {
        let both = Overrides {
            cg_aft_m: Some(0.1),
            cg_xy_m: Some([0.001, 0.0]),
            ..Overrides::default()
        };
        assert_eq!(
            left_out_overrides(&both).as_deref(),
            Some(
                "an override of the center of gravity off the axis, which a `.ork` has no tag \
                 for; it was left out. Read back, its center of gravity sits on the axis, at the \
                 station its override gives"
            )
        );
        let inertia = Some(hpr_design::tree::InertiaOverride::axisymmetric(1e-4, 1e-3));
        let off = Overrides {
            cg_xy_m: Some([0.001, 0.0]),
            inertia,
            ..Overrides::default()
        };
        assert_eq!(
            left_out_overrides(&off).as_deref(),
            Some(
                "an override of the center of gravity off the axis and of the inertia, which a \
                 `.ork` has no tag for; it was left out. Read back, its center of gravity is \
                 worked out from its shape, on the axis, and its inertia is worked out from its \
                 shape and mass"
            )
        );
        assert_eq!(left_out_overrides(&Overrides::default()), None);

        let xml = rocket_of(
            r#"
      <bodytube><name>Tube</name><id>tube</id><length>0.3</length>
        <thickness>0.001</thickness><radius>0.02</radius></bodytube>"#,
        );
        let file = read(uuids(&xml).as_bytes()).expect("reads").value;
        let mut original = design(&file).value;
        original.rocket.stages[0].components[0].overrides = both;
        let written = document(&original);
        assert!(
            written
                .warnings
                .iter()
                .any(|w| w.message.ends_with("at the station its override gives")),
            "{:?}",
            written.warnings
        );
        let back = design(
            &read(written.value.to_xml().as_bytes())
                .expect("reads back")
                .value,
        )
        .value;
        let overrides = back.rocket.stages[0].components[0].overrides;
        assert_eq!((overrides.cg_aft_m, overrides.cg_xy_m), (Some(0.1), None));
    }

    /// A part written where a `.ork` reader doesn't read one says what leaving it out does, by
    /// what it and the parts inside it carry, and the reader's tally of it, read back, says the
    /// same (#952): a lug in a stage, a fin set in a stage, and a body tube holding a mass and then
    /// a parachute inside another tube, at its end and ahead of a part placed after it. The mass
    /// comes first so that a warning that took only the first part inside would lose the canopy.
    #[test]
    fn a_part_written_where_it_reads_back_left_out_says_the_same_lean_both_ways() {
        let xml = rocket_of(
            r#"
      <nosecone><name>Nose</name><id>nose</id>
        <material type="bulk" density="1000.0">Invented plastic</material>
        <length>0.25</length><thickness>0.002</thickness><shape>conical</shape>
        <aftradius>0.05</aftradius></nosecone>
      <bodytube><name>Tube</name><id>tube</id>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.8</length><thickness>0.0015</thickness><radius>0.05</radius>
        <subcomponents>
          <launchlug><name>Lug</name><id>lug</id><axialoffset method="top">0.1</axialoffset>
            <material type="bulk" density="1200.0">Invented plastic</material>
            <radius>0.004</radius><thickness>0.0005</thickness><length>0.05</length></launchlug>
          <trapezoidfinset><name>Fins</name><id>fins</id><fincount>3</fincount>
            <axialoffset method="bottom">0.0</axialoffset>
            <rootchord>0.1</rootchord><tipchord>0.05</tipchord><height>0.08</height>
            <sweeplength>0.05</sweeplength><thickness>0.003</thickness></trapezoidfinset>
        </subcomponents></bodytube>
      <bodytube><name>Bay</name><id>bay</id>
        <material type="bulk" density="700.0">Invented paper</material>
        <length>0.3</length><thickness>0.0015</thickness><radius>0.05</radius>
        <subcomponents>
          <masscomponent><name>Weight</name><id>weight</id><mass>0.05</mass>
            <axialoffset method="top">0.0</axialoffset><packedlength>0.02</packedlength>
            <packedradius>0.01</packedradius></masscomponent>
          <parachute><name>Chute</name><id>chute</id><axialoffset method="top">0.0</axialoffset>
            <packedlength>0.05</packedlength><packedradius>0.03</packedradius><cd>auto</cd>
            <material type="surface" density="0.067">Invented nylon</material>
            <deployevent>apogee</deployevent><diameter>0.6</diameter></parachute>
        </subcomponents></bodytube>"#,
        );
        let file = read(uuids(&xml).as_bytes()).expect("reads").value;
        let original = design(&file).value;
        let lug = " Its mass and drag aren't counted, so the mass and drag read low. The stability \
                   margin reads high for a part aft of the center of gravity, low for one ahead";
        let fins = " Its mass, drag and lift aren't counted, so the mass and drag read low. The \
                    stability margin can read high or low";
        let bay = " Their mass, drag, lift and drag under canopy aren't counted, so the mass and \
                   drag read low. The descent rate reads high if one of them opens in flight, low \
                   if none does. The stability margin can read high or low";
        // Ahead of a part placed after it, which moves when it goes.
        let ahead = " Their mass, drag, lift and drag under canopy aren't counted, so the mass and \
                     drag read low. The descent rate reads high if one of them opens in flight, \
                     low if none does. The stability margin can read high or low, as parts placed \
                     after it move too";
        for (moved, tail) in [
            ("lug", lug),
            ("fins", fins),
            ("bay", bay),
            ("bay ahead", ahead),
        ] {
            let mut moving = original.clone();
            let stage = &mut moving.rocket.stages[0];
            if moved == "bay" {
                let bay = stage.components.remove(2);
                stage.components[1].children.push(bay);
            } else if moved == "bay ahead" {
                let bay = stage.components.remove(2);
                let tube = &mut stage.components[1];
                tube.children.insert(0, bay);
                tube.children[1].position = Some(Position::After { aft_offset_m: 0.0 });
            } else {
                let tube = &mut stage.components[1];
                let at = tube
                    .children
                    .iter()
                    .position(|c| c.name.eq_ignore_ascii_case(moved));
                let part = tube.children.remove(at.expect("the part"));
                stage.components.push(part);
            }
            let written = document(&moving);
            let said: Vec<&str> = written
                .warnings
                .iter()
                .map(|w| w.message.as_str())
                .filter(|m| m.contains("will read back left out"))
                .collect();
            assert_eq!(said.len(), 1, "{moved}: {:?}", written.warnings);
            assert!(said[0].ends_with(tail), "{moved}: {}", said[0]);
            let back = design(
                &read(written.value.to_xml().as_bytes())
                    .expect("reads back")
                    .value,
            );
            let tally: Vec<&str> = back
                .warnings
                .iter()
                .map(|w| w.message.as_str())
                .filter(|m| m.contains("tags HPR Sim does not read"))
                .collect();
            assert_eq!(tally.len(), 1, "{moved}: {:?}", back.warnings);
            assert!(tally[0].ends_with(tail), "{moved}: {}", tally[0]);
        }
    }

    /// A parallel stage hung on a part that is no body tube is left out of the written file, and
    /// says what all its parts carried (#952): a tube, then a bay with a parachute, so that a
    /// warning that took only the first part would lose the canopy.
    #[test]
    fn a_parallel_stage_left_out_of_the_file_says_what_its_parts_carried() {
        let xml = tube_of(
            r#"
          <parallelstage><name>Boosters</name><id>boosters</id>
            <instancecount>2</instancecount><radiusoffset method="free">0.07</radiusoffset>
            <axialoffset method="bottom">0.0</axialoffset>
            <subcomponents>
              <bodytube><name>Booster</name><id>booster</id>
                <material type="bulk" density="700.0">Invented paper</material>
                <length>0.3</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>
              <bodytube><name>Booster bay</name><id>booster-bay</id>
                <material type="bulk" density="700.0">Invented paper</material>
                <length>0.1</length><thickness>0.001</thickness><radius>0.02</radius>
                <subcomponents>
                  <parachute><name>Booster chute</name><id>booster-chute</id>
                    <axialoffset method="top">0.0</axialoffset><packedlength>0.03</packedlength>
                    <packedradius>0.015</packedradius><cd>auto</cd>
                    <material type="surface" density="0.067">Invented nylon</material>
                    <deployevent>apogee</deployevent><diameter>0.3</diameter></parachute>
                </subcomponents></bodytube>
            </subcomponents></parallelstage>"#,
        );
        let file = read(uuids(&xml).as_bytes()).expect("reads").value;
        let mut original = design(&file).value;
        let nose = original.rocket.stages[0].components[0].id.clone();
        let parallel = original.rocket.stages[1]
            .parallel
            .as_mut()
            .expect("a parallel stage");
        parallel.on = nose;
        let warnings = document(&original).warnings;
        assert!(
            warnings.iter().any(|w| w.message.ends_with(
                "It was left out of the written file, with the parts in it. Their mass, drag, \
                 lift and drag under canopy aren't counted, so the mass and drag read low. The \
                 descent rate reads high if one of them opens in flight, low if none does. The \
                 stability margin can read high or low"
            )),
            "{warnings:?}"
        );
    }

    /// Text the written file must hold, and how many times.
    type Holds<'a> = [(&'a str, usize)];

    /// `xml` read, written and read back, where the reader drops or simplifies a value: the
    /// reader warns of it (with `warning` in the message, when there is one), the design and every
    /// warning come back the same, the written text holds each of `tags` exactly the number of
    /// times given, as the file wrote it, and it is written the same again. Returns the design and
    /// the text.
    fn kept_as_written(xml: &str, warning: Option<&str>, tags: &Holds<'_>) -> (Design, String) {
        let xml = uuids(xml);
        let file = read(xml.as_bytes()).expect("the test design reads").value;
        let original = design(&file);
        match warning {
            Some(warning) => assert!(
                original
                    .warnings
                    .iter()
                    .any(|w| w.message.contains(warning)),
                "`{warning}` not in {:?}",
                original.warnings
            ),
            None => assert!(original.warnings.is_empty(), "{:?}", original.warnings),
        }
        let written = document(&original.value);
        assert!(written.warnings.is_empty(), "{:?}", written.warnings);
        let text = written.value.to_xml();
        let file = read(text.as_bytes())
            .expect("the written design reads")
            .value;
        let back = design(&file);
        assert_eq!(back.value, original.value, "{text}");
        assert_eq!(back.warnings, original.warnings, "{text}");
        for (tag, times) in tags {
            assert_eq!(text.matches(tag).count(), *times, "{tag} in {text}");
        }
        assert_eq!(document(&back.value).value.to_xml(), text);
        (original.value, text)
    }

    /// A body tube 50 mm in radius holding `parts` and a motor for configuration `c1`, which the
    /// rocket declares: a rocket that flies unless its airframe was not read as written.
    fn flying_tube_of(parts: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<openrocket version="1.10" creator="OpenRocket 24.12">
  <rocket><name>Probe</name><referencetype>maximum</referencetype>
    <motorconfiguration configid="c1" default="true"><name>F15</name></motorconfiguration>
    <subcomponents><stage><name>Sustainer</name><id>sustainer</id><subcomponents>
      <nosecone><name>Nose</name><id>nose</id>
        <length>0.25</length><thickness>0.002</thickness><shape>conical</shape>
        <aftradius>auto</aftradius></nosecone>
      <bodytube><name>Tube</name><id>tube</id>
        <length>0.8</length><thickness>0.0015</thickness><radius>0.05</radius>
        <motormount><ignitionevent>automatic</ignitionevent><ignitiondelay>0.0</ignitiondelay>
          <overhang>0.005</overhang>
          <motor configid="c1"><type>single</type><manufacturer>Estes</manufacturer>
            <designation>F15</designation><diameter>0.029</diameter><length>0.114</length>
            <delay>4.0</delay></motor></motormount>
        <subcomponents>{parts}</subcomponents></bodytube>
    </subcomponents></stage></subcomponents></rocket>
</openrocket>"#
        )
    }

    /// A rail button's screw head is the design's (ADR-168): the export writes the height the
    /// design holds, so the screw reads back as the original's, OpenRocket reads the screw it
    /// had, and the rocket's configurations fly with or without one.
    #[test]
    fn a_rail_buttons_screw_height_is_written_back() {
        let button = |screw: &str| {
            format!(
                r#"
          <railbutton><name>Button</name><id>button</id>
            <axialoffset method="top">0.2</axialoffset>
            <outerdiameter>0.0102</outerdiameter><innerdiameter>0.0062</innerdiameter>
            <height>0.0071</height><baseheight>0.0015</baseheight>
            <flangeheight>0.0016</flangeheight>{screw}</railbutton>"#
            )
        };
        let (flown, _) = kept_as_written(&flying_tube_of(&button("")), None, &[]);
        assert!(flown.motors.configurations[0].left_out.is_none());
        let (screwed, _) = kept_as_written(
            &flying_tube_of(&button("<screwheight>0.004</screwheight>")),
            None,
            &[("<screwheight>0.004</screwheight>", 1)],
        );
        assert!(screwed.motors.configurations[0].left_out.is_none());
        let screws: Vec<f64> = screwed.rocket.stages[0].components[1]
            .children
            .iter()
            .filter_map(|child| match &child.part {
                Part::RailButton(button) => Some(button.screw_height_m),
                _ => None,
            })
            .collect();
        assert_eq!(screws, [0.004]);
        // A screw of no height is written as one, in the writer's own form.
        kept_as_written(
            &flying_tube_of(&button("<screwheight>0.0</screwheight>")),
            None,
            &[("<screwheight>0</screwheight>", 1)],
        );
    }

    /// Each value a reader drops or simplifies, with a warning, is written back as the file had
    /// it, once, in place of what the writer would write from the design.
    #[test]
    fn a_value_the_reader_drops_is_written_back() {
        let lug = |inside: &str| {
            tube_of(&format!(
                r#"
          <launchlug><name>Lug</name><id>lug</id>
            <axialoffset method="top">0.1</axialoffset>{inside}
            <radius>0.004</radius><length>0.03</length><thickness>0.0005</thickness></launchlug>"#
            ))
        };
        let ring = |inside: &str| {
            tube_of(&format!(
                r#"
          <centeringring><name>Ring</name><id>ring</id>
            <axialoffset method="bottom">0.0</axialoffset>{inside}
            <length>0.005</length><outerradius>0.0485</outerradius><innerradius>0.01</innerradius>
            </centeringring>"#
            ))
        };
        let fins = |inside: &str| {
            tube_of(&format!(
                r#"
          <trapezoidfinset><name>Fins</name><id>fins</id>
            <instancecount>3</instancecount><axialoffset method="bottom">0.0</axialoffset>
            <thickness>0.003</thickness>{inside}
            <rootchord>0.12</rootchord><tipchord>0.05</tipchord><sweeplength>0.06</sweeplength>
            <height>0.08</height></trapezoidfinset>"#
            ))
        };
        let nose = |inside: &str| {
            rocket_of(&format!(
                r#"
      <nosecone><name>Nose</name><id>nose</id>
        <length>0.2</length><aftradius>0.03</aftradius>{inside}</nosecone>"#
            ))
        };
        let inner = |inside: &str| {
            tube_of(&format!(
                r#"
          <innertube><name>Motor tube</name><id>mmt</id>
            <axialoffset method="bottom">0.0</axialoffset>
            <length>0.2</length><outerradius>0.0127</outerradius><thickness>0.0005</thickness>
            <radialposition>0.01</radialposition>{inside}</innertube>"#
            ))
        };
        let mass = |inside: &str| {
            tube_of(&format!(
                r#"
          <masscomponent><name>Altimeter</name><id>altimeter</id>
            <axialoffset method="top">0.1</axialoffset>
            <packedlength>0.03</packedlength><packedradius>0.01</packedradius>
            <radialposition>0.02</radialposition>{inside}<mass>0.05</mass></masscomponent>"#
            ))
        };
        let cases: [(String, &str, &Holds<'_>); 26] = [
            (
                ring(
                    "<instancecount>3</instancecount><instanceseparation>0.02</instanceseparation>",
                ),
                "a row of more than one ring",
                &[
                    ("<instancecount>3</instancecount>", 1),
                    ("<instancecount>", 1),
                ],
            ),
            (
                ring("<radialposition>0.01</radialposition>"),
                "off the body axis",
                &[("<radialposition>0.01</radialposition>", 1)],
            ),
            (
                fins(r#"<radiusoffset method="surface">0.01</radiusoffset>"#),
                "standing off the body",
                &[
                    (r#"<radiusoffset method="surface">0.01</radiusoffset>"#, 1),
                    ("<radiusoffset", 1),
                ],
            ),
            (
                fins("<crosssection>wedge</crosssection>"),
                "not a fin section",
                &[
                    ("<crosssection>wedge</crosssection>", 1),
                    ("<crosssection>", 1),
                ],
            ),
            (
                fins(
                    r#"<tabheight>0.01</tabheight><tablength>0.05</tablength>
            <tabposition relativeto="nowhere">0.01</tabposition>"#,
                ),
                "a fin tab measured from `nowhere`",
                &[
                    (r#"<tabposition relativeto="nowhere">0.01</tabposition>"#, 1),
                    ("<tabposition", 1),
                ],
            ),
            (
                fins("<cant>steep</cant>"),
                "not a number",
                &[("<cant>steep</cant>", 1), ("<cant>", 1)],
            ),
            (
                tube_of(
                    r#"
          <tubefinset><name>Tube fins</name><id>tube-fins</id>
            <instancecount>12</instancecount><axialoffset method="bottom">0.0</axialoffset>
            <length>0.08</length><radius>0.01</radius><thickness>0.0008</thickness></tubefinset>"#,
                ),
                "a tube fin set of 12 tubes",
                &[
                    ("<instancecount>12</instancecount>", 1),
                    ("<instancecount>", 1),
                ],
            ),
            (
                tube_of(
                    r#"
          <innertube><name>Motor tube</name><id>mmt</id>
            <axialoffset method="bottom">0.0</axialoffset>
            <length>0.2</length><outerradius>0.0127</outerradius><thickness>0.0005</thickness>
            <clusterconfiguration>7-flower</clusterconfiguration></innertube>"#,
                ),
                "not one of OpenRocket's cluster patterns",
                &[("<clusterconfiguration>7-flower</clusterconfiguration>", 1)],
            ),
            (
                lug("<finish>mirror</finish>"),
                "not a surface finish",
                // The lug's word goes back alone. The nose and the tube state none, so they were
                // read as regular paint and are written so (#216).
                &[
                    ("<finish>mirror</finish>", 1),
                    ("<finish>normal</finish>", 2),
                    ("<finish>", 3),
                ],
            ),
            (
                lug(r#"<position type="top">0.2</position>"#),
                "two names for one value",
                &[
                    (r#"<position type="top">0.2</position>"#, 1),
                    (r#"<axialoffset method="top">0.1</axialoffset>"#, 1),
                ],
            ),
            (
                lug("<angleoffset>30.0</angleoffset><radialdirection>60.0</radialdirection>"),
                "two names for one angle",
                &[
                    ("<radialdirection>60.0</radialdirection>", 1),
                    ("<angleoffset>30", 1),
                ],
            ),
            // On an inner tube and a packed part, OpenRocket 24.12 reads the angle only as
            // `radialdirection`, which the export writes the design's angle under; when the file
            // gave another angle under an older name, that one is kept and goes back, and the
            // design's angle is written as `angleoffset`, which the reader takes again.
            (
                inner("<angleoffset>30.0</angleoffset><radialdirection>45.0</radialdirection>"),
                "two names for one angle",
                &[
                    ("<radialdirection>45.0</radialdirection>", 1),
                    ("<radialdirection>", 1),
                    ("<angleoffset>30", 1),
                ],
            ),
            (
                inner("<angleoffset>30.0</angleoffset><rotation>45.0</rotation>"),
                "two names for one angle",
                &[
                    ("<rotation>45.0</rotation>", 1),
                    ("<angleoffset>30", 1),
                    ("<radialdirection>", 0),
                ],
            ),
            (
                mass("<angleoffset>30.0</angleoffset><radialdirection>45.0</radialdirection>"),
                "two names for one angle",
                &[
                    ("<radialdirection>45.0</radialdirection>", 1),
                    ("<radialdirection>", 1),
                    ("<angleoffset>30", 1),
                ],
            ),
            (
                lug(r#"<material type="surface" density="0.5">Invented felt</material>"#),
                "is declared `surface`",
                &[(
                    r#"<material type="surface" density="0.5">Invented felt</material>"#,
                    1,
                )],
            ),
            (
                lug(r#"<material type="bulk" density="heavy">Invented lead</material>"#),
                "states no density",
                &[(
                    r#"<material type="bulk" density="heavy">Invented lead</material>"#,
                    1,
                )],
            ),
            (
                lug(
                    r#"<overridemass>0.02</overridemass><overridecg>0.01</overridecg>
            <overridesubcomponentsmass>true</overridesubcomponentsmass>
            <overridesubcomponentscg>false</overridesubcomponentscg>"#,
                ),
                "does not agree",
                &[
                    (
                        "<overridesubcomponentsmass>true</overridesubcomponentsmass>",
                        1,
                    ),
                    (
                        "<overridesubcomponentscg>false</overridesubcomponentscg>",
                        1,
                    ),
                    ("<overridesubcomponentscg>", 1),
                ],
            ),
            // Both overridden and only the mass flag stated: the missing flag reads as `false`,
            // which disagrees, so the flags are kept, and none is written beside them.
            (
                lug(
                    r#"<overridemass>0.02</overridemass><overridecg>0.01</overridecg>
            <overridesubcomponentsmass>true</overridesubcomponentsmass>"#,
                ),
                "does not agree",
                &[
                    (
                        "<overridesubcomponentsmass>true</overridesubcomponentsmass>",
                        1,
                    ),
                    ("<overridesubcomponentsmass>", 1),
                    ("<overridesubcomponentscg>", 0),
                ],
            ),
            (
                lug(r#"<overridemass>0.02</overridemass>
            <overridesubcomponentsmass>true</overridesubcomponentsmass>
            <overridesubcomponentsmass>false</overridesubcomponentsmass>"#),
                "written 2 times",
                &[
                    (
                        "<overridesubcomponentsmass>true</overridesubcomponentsmass>",
                        1,
                    ),
                    (
                        "<overridesubcomponentsmass>false</overridesubcomponentsmass>",
                        1,
                    ),
                ],
            ),
            (
                lug(r#"<axialoffset method="sideways">0.1</axialoffset>"#).replacen(
                    r#"<axialoffset method="top">0.1</axialoffset>"#,
                    "",
                    1,
                ),
                "measured from `sideways`",
                &[
                    (r#"<axialoffset method="sideways">0.1</axialoffset>"#, 1),
                    ("<axialoffset", 1),
                ],
            ),
            (
                nose("<thickness>-0.001</thickness><shape>conical</shape>"),
                "is no wall",
                &[("<thickness>-0.001</thickness>", 1), ("<thickness>", 1)],
            ),
            (
                nose(
                    "<thickness>0.002</thickness><shape>conical</shape>
        <aftshoulderradius>0.028</aftshoulderradius><aftshoulderlength>0.04</aftshoulderlength>
        <aftshoulderthickness>-0.001</aftshoulderthickness>",
                ),
                "shoulder's wall",
                &[("<aftshoulderthickness>-0.001</aftshoulderthickness>", 1)],
            ),
            (
                nose(
                    "<thickness>0.002</thickness><shape>bulbous</shape><shapeparameter>0.5</shapeparameter>",
                ),
                "not a shape this reader knows",
                &[
                    ("<shape>bulbous</shape>", 1),
                    ("<shapeparameter>0.5</shapeparameter>", 1),
                    ("<shape>", 1),
                ],
            ),
            (
                nose("<thickness>0.002</thickness><shape>power</shape>"),
                "states no shape parameter",
                &[("<shape>power</shape>", 1), ("<shape>", 1)],
            ),
            (
                rocket_of(
                    r#"
      <bodytube><name>Tube</name><id>00000000-0000-4000-8000-00000000000a</id>
        <length>0.3</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>
      <bodytube><name>Tube</name><id>00000000-0000-4000-8000-00000000000a</id>
        <length>0.3</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>"#,
                ),
                "already the id of another component",
                &[("<id>00000000-0000-4000-8000-00000000000a</id>", 2)],
            ),
            (
                rocket_of(
                    r#"
      <bodytube><name>Tube</name><id>tube</id><length>0.3</length><thickness>0.001</thickness>
        <radius>0.02</radius></bodytube>"#,
                )
                .replace(
                    "<referencetype>maximum</referencetype>",
                    "<referencetype>nosecone</referencetype>",
                ),
                "a reference diameter chosen by `nosecone`",
                &[
                    ("<referencetype>nosecone</referencetype>", 1),
                    ("<referencetype>", 1),
                ],
            ),
        ];
        for (xml, warning, tags) in &cases {
            kept_as_written(xml, Some(warning), tags);
        }
    }

    /// A stage's override that doesn't cover the stage's parts is read as OpenRocket 24.12 weighs
    /// it (ADR-335) and raises no warning, so the reader doesn't hold the design back: a mass is
    /// added to the parts ([`AddedMass`]), at the station of a center of gravity override that
    /// doesn't cover them either; a center of gravity override that covers them is the whole
    /// stage's; one alone that doesn't changes nothing, and is kept as the file wrote it. Written,
    /// an added mass says the same again with the per-quantity flags, and each case reads back as
    /// the same design. A stage's mass override alone that covers its parts, or a drag override
    /// alone, is read and written as before.
    #[test]
    fn a_stage_override_not_covering_its_parts_is_read_and_written_back() {
        let stage = |tags: &str| {
            tube_of("").replacen(
                "<id>sustainer</id>",
                &format!("<id>sustainer</id>{tags}"),
                1,
            )
        };
        let added = |mass_kg, cg_aft_m| Some(AddedMass { mass_kg, cg_aft_m });
        let whole = |mass_kg, cg_aft_m| Overrides {
            mass_kg,
            cg_aft_m,
            ..Overrides::default()
        };
        const MASS: &str = "<overridemass>2.5</overridemass>";
        const CENTER: &str = "<overridecg>0.4</overridecg>";
        const MASS_FALSE: &str = "<overridesubcomponentsmass>false</overridesubcomponentsmass>";
        const MASS_TRUE: &str = "<overridesubcomponentsmass>true</overridesubcomponentsmass>";
        const CENTER_FALSE: &str = "<overridesubcomponentscg>false</overridesubcomponentscg>";
        const CENTER_TRUE: &str = "<overridesubcomponentscg>true</overridesubcomponentscg>";
        type Case<'a> = (String, Option<AddedMass>, Overrides, &'a Holds<'a>);
        let cases: [Case<'_>; 10] = [
            // The mass alone: its flag false, not written, or the single older flag saying false.
            (
                stage(&format!("{MASS}{MASS_FALSE}")),
                added(2.5, None),
                whole(None, None),
                &[(MASS, 1), (MASS_FALSE, 1), ("<overridesubcomponentscg>", 0)],
            ),
            (
                stage(MASS),
                added(2.5, None),
                whole(None, None),
                &[(MASS, 1), (MASS_FALSE, 1)],
            ),
            (
                stage(&format!(
                    "<overridesubcomponents>false</overridesubcomponents>{MASS}"
                )),
                added(2.5, None),
                whole(None, None),
                &[(MASS, 1), (MASS_FALSE, 1), ("<overridesubcomponents>", 0)],
            ),
            // The center alone changes nothing: left out, and kept as written.
            (
                stage(&format!("{CENTER}{CENTER_FALSE}")),
                None,
                whole(None, None),
                &[
                    (CENTER, 1),
                    (CENTER_FALSE, 1),
                    ("<overridesubcomponentsmass>", 0),
                ],
            ),
            (
                stage(CENTER),
                None,
                whole(None, None),
                &[(CENTER, 1), ("<overridesubcomponents", 0)],
            ),
            // Both, neither covering the parts: the mass sits at the center's station.
            (
                stage(&format!("{MASS}{CENTER}{MASS_FALSE}{CENTER_FALSE}")),
                added(2.5, Some(0.4)),
                whole(None, None),
                &[(MASS, 1), (CENTER, 1), (MASS_FALSE, 1), (CENTER_FALSE, 1)],
            ),
            (
                stage(&format!("{MASS}{CENTER}")),
                added(2.5, Some(0.4)),
                whole(None, None),
                &[(MASS, 1), (CENTER, 1), (MASS_FALSE, 1), (CENTER_FALSE, 1)],
            ),
            // The mass added, under a center that covers the parts and the mass together.
            (
                stage(&format!("{MASS}{CENTER}{MASS_FALSE}{CENTER_TRUE}")),
                added(2.5, None),
                whole(None, Some(0.4)),
                &[(MASS, 1), (CENTER, 1), (MASS_FALSE, 1), (CENTER_TRUE, 1)],
            ),
            // A mass that covers the parts beside a center that doesn't weighs as both covering
            // them do, and is written so.
            (
                stage(&format!("{MASS}{CENTER}{MASS_TRUE}{CENTER_FALSE}")),
                None,
                whole(Some(2.5), Some(0.4)),
                &[(MASS, 1), (CENTER, 1), (MASS_TRUE, 1), (CENTER_TRUE, 1)],
            ),
            // A drag override beside it is still read, and its flag written back once.
            (
                stage(&format!(
                    "{MASS}{MASS_FALSE}<overridecd>0.5</overridecd>\
                     <overridesubcomponentscd>true</overridesubcomponentscd>"
                )),
                added(2.5, None),
                whole(None, None),
                &[
                    (MASS_FALSE, 1),
                    ("<overridesubcomponentscd>true</overridesubcomponentscd>", 1),
                    ("<overridecd>", 1),
                ],
            ),
        ];
        for (xml, added, whole, tags) in &cases {
            let (read, text) = kept_as_written(xml, None, tags);
            let stage = &read.rocket.stages[0];
            assert_eq!(stage.added_mass, *added, "{text}");
            assert_eq!(stage.overrides, *whole, "{text}");
        }
        // A flag that says neither is warned of where it is read, which holds the design back,
        // and is written back as the file had it.
        let (unreadable, _) = kept_as_written(
            &stage(&format!(
                "{MASS}<overridesubcomponentsmass>maybe</overridesubcomponentsmass>"
            )),
            Some("neither true nor false"),
            &[
                (MASS, 1),
                (
                    "<overridesubcomponentsmass>maybe</overridesubcomponentsmass>",
                    1,
                ),
                ("<overridesubcomponentsmass>", 1),
            ],
        );
        assert_eq!(unreadable.rocket.stages[0].added_mass, added(2.5, None));
        // What a `.ork` can't say: an added mass beside a whole-stage mass, or a station beside a
        // whole-stage center. The added mass is left out, with a warning.
        let (mut design, _) = kept_as_written(&cases[5].0, None, &[]);
        design.rocket.stages[0].override_rule = StageOverrideRule::PartsInPlace;
        for overrides in [whole(Some(3.0), None), whole(None, Some(0.2))] {
            design.rocket.stages[0].overrides = overrides;
            let written = document(&design);
            assert_eq!(written.warnings.len(), 1, "{:?}", written.warnings);
            assert!(
                written.warnings[0]
                    .message
                    .contains("which a `.ork` can't say together"),
                "{:?}",
                written.warnings
            );
            let text = written.value.to_xml();
            assert_eq!(text.matches(MASS).count(), 0, "{text}");
            assert_eq!(text.matches(MASS_FALSE).count(), 0, "{text}");
            assert_eq!(text.matches(CENTER_FALSE).count(), 0, "{text}");
        }
        // Covering its parts, or a drag override alone: read, flown and written as before.
        let (covering, _) = kept_as_written(
            &stage(
                "<overridemass>2.0</overridemass>\
                 <overridesubcomponentsmass>true</overridesubcomponentsmass>",
            ),
            None,
            &[(
                "<overridesubcomponentsmass>true</overridesubcomponentsmass>",
                1,
            )],
        );
        assert_eq!(covering.rocket.stages[0].overrides.mass_kg, Some(2.0));
        // Read with its parts in place, as OpenRocket weighs it (ADR-340), and written with no
        // warning. Under the default rule its inertia would change on the way: warned of.
        assert_eq!(
            covering.rocket.stages[0].override_rule,
            StageOverrideRule::PartsInPlace
        );
        assert!(document(&covering).warnings.is_empty());
        let mut rescaled = covering.clone();
        rescaled.rocket.stages[0].override_rule = StageOverrideRule::Rescaled;
        let warnings = document(&rescaled).warnings;
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(
            warnings[0].message.contains("HPR Sim's default rule"),
            "{warnings:?}"
        );
        // A stated inertia is left out with its own warning, under either rule.
        rescaled.rocket.stages[0].overrides.inertia =
            Some(hpr_design::InertiaOverride::axisymmetric(0.01, 0.2));
        let warnings = document(&rescaled).warnings;
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].message.contains("the inertia"), "{warnings:?}");
        kept_as_written(
            &stage(
                "<overridecd>0.5</overridecd>\
                 <overridesubcomponentscd>false</overridesubcomponentscd>",
            ),
            None,
            &[(
                "<overridesubcomponentscd>false</overridesubcomponentscd>",
                1,
            )],
        );
    }

    /// A parallel stage's overrides are read as an axial stage's are, row by row, as OpenRocket
    /// 24.12 weighs them (ADR-341), with no warning: a mass that doesn't cover its parts is the
    /// parallel stage's added mass ([`AddedMass`]), at the station of a center that doesn't cover
    /// them either; a center that covers them is the whole stage's; a center alone that doesn't
    /// changes nothing and is kept as the file wrote it. A stage with an override that covers
    /// its parts is weighed with its parts in place. Written, each says the same again with the
    /// per-quantity flags and reads back as the same design.
    #[test]
    fn a_parallel_stages_override_not_covering_its_parts_is_read_and_written_back() {
        let boosters = |tags: &str| {
            tube_of(&format!(
                r#"
          <parallelstage><name>Boosters</name><id>boosters</id>{tags}
            <instancecount>2</instancecount><radiusoffset method="free">0.07</radiusoffset>
            <axialoffset method="bottom">0.0</axialoffset>
            <subcomponents>
              <bodytube><name>Booster</name><id>booster</id>
                <material type="bulk" density="700.0">Invented paper</material>
                <length>0.3</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>
            </subcomponents></parallelstage>"#
            ))
        };
        let added = |mass_kg, cg_aft_m| Some(AddedMass { mass_kg, cg_aft_m });
        let whole = |mass_kg, cg_aft_m| Overrides {
            mass_kg,
            cg_aft_m,
            ..Overrides::default()
        };
        const MASS: &str = "<overridemass>2.5</overridemass>";
        const CENTER: &str = "<overridecg>0.1</overridecg>";
        const MASS_FALSE: &str = "<overridesubcomponentsmass>false</overridesubcomponentsmass>";
        const MASS_TRUE: &str = "<overridesubcomponentsmass>true</overridesubcomponentsmass>";
        const CENTER_FALSE: &str = "<overridesubcomponentscg>false</overridesubcomponentscg>";
        const CENTER_TRUE: &str = "<overridesubcomponentscg>true</overridesubcomponentscg>";
        type Case<'a> = (String, Option<AddedMass>, Overrides, &'a Holds<'a>);
        let cases: [Case<'_>; 10] = [
            // The mass alone: its flag false, not written, or the single older flag saying false.
            (
                boosters(&format!("{MASS}{MASS_FALSE}")),
                added(2.5, None),
                whole(None, None),
                &[(MASS, 1), (MASS_FALSE, 1), ("<overridesubcomponentscg>", 0)],
            ),
            (
                boosters(MASS),
                added(2.5, None),
                whole(None, None),
                &[(MASS, 1), (MASS_FALSE, 1)],
            ),
            (
                boosters(&format!(
                    "<overridesubcomponents>false</overridesubcomponents>{MASS}"
                )),
                added(2.5, None),
                whole(None, None),
                &[(MASS, 1), (MASS_FALSE, 1), ("<overridesubcomponents>", 0)],
            ),
            // The center alone changes nothing: left out, and kept as written.
            (
                boosters(&format!("{CENTER}{CENTER_FALSE}")),
                None,
                whole(None, None),
                &[
                    (CENTER, 1),
                    (CENTER_FALSE, 1),
                    ("<overridesubcomponentsmass>", 0),
                ],
            ),
            // Both, neither covering the parts: the mass sits at the center's station.
            (
                boosters(&format!("{MASS}{CENTER}{MASS_FALSE}{CENTER_FALSE}")),
                added(2.5, Some(0.1)),
                whole(None, None),
                &[(MASS, 1), (CENTER, 1), (MASS_FALSE, 1), (CENTER_FALSE, 1)],
            ),
            (
                boosters(&format!("{MASS}{CENTER}")),
                added(2.5, Some(0.1)),
                whole(None, None),
                &[(MASS, 1), (CENTER, 1), (MASS_FALSE, 1), (CENTER_FALSE, 1)],
            ),
            // The mass added, under a center that covers the parts and the mass together.
            (
                boosters(&format!("{MASS}{CENTER}{MASS_FALSE}{CENTER_TRUE}")),
                added(2.5, None),
                whole(None, Some(0.1)),
                &[(MASS, 1), (CENTER, 1), (MASS_FALSE, 1), (CENTER_TRUE, 1)],
            ),
            // A mass that covers the parts beside a center that doesn't weighs as both covering
            // them do, and is written so.
            (
                boosters(&format!("{MASS}{CENTER}{MASS_TRUE}{CENTER_FALSE}")),
                None,
                whole(Some(2.5), Some(0.1)),
                &[(MASS, 1), (CENTER, 1), (MASS_TRUE, 1), (CENTER_TRUE, 1)],
            ),
            // Covering its parts: the whole stage's, as before.
            (
                boosters(&format!("{MASS}{MASS_TRUE}")),
                None,
                whole(Some(2.5), None),
                &[(MASS, 1), (MASS_TRUE, 1)],
            ),
            (
                boosters(&format!("{CENTER}{CENTER_TRUE}")),
                None,
                whole(None, Some(0.1)),
                &[(CENTER, 1), (CENTER_TRUE, 1)],
            ),
        ];
        for (xml, added, whole, tags) in &cases {
            let (read, text) = kept_as_written(xml, None, tags);
            assert_eq!(read.rocket.stages.len(), 2, "{text}");
            let stage = &read.rocket.stages[1];
            assert!(stage.parallel.is_some(), "{text}");
            assert_eq!(stage.added_mass, *added, "{text}");
            assert_eq!(stage.overrides, *whole, "{text}");
            // Its parts stay in place under an override that covers them, as OpenRocket weighs
            // a parallel stage; with none, the rule changes nothing and is the default.
            let rule = if whole.is_empty() {
                StageOverrideRule::Rescaled
            } else {
                StageOverrideRule::PartsInPlace
            };
            assert_eq!(stage.override_rule, rule, "{text}");
            assert_eq!(read.rocket.stages[0].added_mass, None, "{text}");
            read.rocket.layout().expect("the design lays out");
        }
        // The tags are written inside the parallel stage, not on the stage it hangs on.
        let (_, text) = kept_as_written(&cases[4].0, None, &[]);
        let inside = text.find("<parallelstage>").expect("the parallel stage");
        assert!(text.find(MASS).expect("the mass") > inside, "{text}");
        // What a `.ork` can't say is left out with a warning, as on an axial stage.
        let (mut design, _) = kept_as_written(&cases[4].0, None, &[]);
        design.rocket.stages[1].override_rule = StageOverrideRule::PartsInPlace;
        design.rocket.stages[1].overrides = whole(Some(3.0), None);
        let written = document(&design);
        assert_eq!(written.warnings.len(), 1, "{:?}", written.warnings);
        assert!(
            written.warnings[0]
                .message
                .contains("which a `.ork` can't say together"),
            "{:?}",
            written.warnings
        );
        assert_eq!(written.value.to_xml().matches(MASS).count(), 0);
        // A parallel stage read with an override that covers its parts keeps its rule through
        // the file (above: each case reads back as the same design). One under the default
        // rule would come back with its parts in place, and so another inertia: warned of, as
        // on an axial stage (#1423).
        let (mut rescaled, _) = kept_as_written(&cases[8].0, None, &[]);
        assert_eq!(
            rescaled.rocket.stages[1].override_rule,
            StageOverrideRule::PartsInPlace
        );
        rescaled.rocket.stages[1].override_rule = StageOverrideRule::Rescaled;
        let warnings = document(&rescaled).warnings;
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(
            warnings[0].message.contains("HPR Sim's default rule"),
            "{warnings:?}"
        );
    }

    /// A drag override is written from the design, with its own flag and no warning (ADR-167);
    /// beside the single older flag, which covers drag too, the flags are all kept in the order
    /// that says which wins.
    #[test]
    fn a_drag_override_is_written_back() {
        let lug = |inside: &str| {
            tube_of(&format!(
                r#"
          <launchlug><name>Lug</name><id>lug</id>
            <axialoffset method="top">0.1</axialoffset>{inside}
            <radius>0.004</radius><length>0.03</length><thickness>0.0005</thickness></launchlug>"#
            ))
        };
        kept_as_written(
            &lug(
                "<overridecd>0.0</overridecd><overridesubcomponentscd>false</overridesubcomponentscd>",
            ),
            None,
            &[
                ("<overridecd>0</overridecd>", 1),
                (
                    "<overridesubcomponentscd>false</overridesubcomponentscd>",
                    1,
                ),
            ],
        );
        let (_, text) = kept_as_written(
            &lug(
                "<overridesubcomponents>true</overridesubcomponents><overridemass>0.02</overridemass>
            <overridecd>0.4</overridecd><overridesubcomponentsmass>false</overridesubcomponentsmass>",
            ),
            None,
            &[
                ("<overridecd>0.4</overridecd>", 1),
                ("<overridesubcomponents>true</overridesubcomponents>", 1),
                ("<overridesubcomponentsmass>false</overridesubcomponentsmass>", 1),
                ("<overridesubcomponentsmass>", 1),
            ],
        );
        let older = text
            .find("<overridesubcomponents>")
            .expect("the older flag");
        let newer = text
            .find("<overridesubcomponentsmass>")
            .expect("the mass flag");
        assert!(older < newer, "{text}");
    }

    /// A part's drag override reaches the design with its own flag, and the single older flag
    /// covers drag too, as OpenRocket 24.12 reads it (ADR-095, ADR-167).
    #[test]
    fn a_drag_override_is_read_into_the_design() {
        let lug = |inside: &str| {
            tube_of(&format!(
                r#"
          <launchlug><name>Lug</name><id>lug</id>
            <axialoffset method="top">0.1</axialoffset>{inside}
            <radius>0.004</radius><length>0.03</length><thickness>0.0005</thickness></launchlug>"#
            ))
        };
        // The ids are made UUIDs on the way in; the name is kept.
        fn find(components: &[Component], name: &str) -> Option<DragOverride> {
            components.iter().find_map(|c| {
                if c.name == name {
                    Some(c.drag_override)
                } else {
                    Some(find(&c.children, name)).filter(Option::is_some)
                }
                .flatten()
            })
        }
        for (inside, want) in [
            (
                "<overridecd>0.0</overridecd><overridesubcomponentscd>false</overridesubcomponentscd>",
                Some((0.0, false)),
            ),
            (
                "<overridecd>0.5</overridecd><overridesubcomponentscd>true</overridesubcomponentscd>",
                Some((0.5, true)),
            ),
            (
                "<overridesubcomponents>true</overridesubcomponents><overridecd>0.4</overridecd>",
                Some((0.4, true)),
            ),
            ("<overridecd>0.4</overridecd>", Some((0.4, false))),
            (
                "<overridesubcomponentscd>true</overridesubcomponentscd>",
                None,
            ),
        ] {
            let (design, _) = kept_as_written(&lug(inside), None, &[]);
            let got = find(&design.rocket.stages[0].components, "Lug")
                .map(|d| (d.coefficient, d.include_children));
            assert_eq!(got, want, "{inside}");
        }
    }

    /// A pod set placed by a method the reader does not know, and one whose override does not
    /// cover its pods, are written back as the file had them.
    #[test]
    fn a_pod_sets_dropped_values_are_written_back() {
        let pods = |inside: &str| {
            tube_of(&format!(
                r#"
          <podset><name>Pods</name><id>pods</id>
            <instancecount>2</instancecount><axialoffset method="top">0.1</axialoffset>{inside}
            <subcomponents>
              <bodytube><name>Pod</name><id>pod</id>
                <length>0.15</length><thickness>0.001</thickness><radius>0.012</radius></bodytube>
            </subcomponents></podset>"#
            ))
        };
        kept_as_written(
            &pods(r#"<radiusoffset method="elsewhere">0.01</radiusoffset>"#),
            Some("measured by `elsewhere`"),
            &[
                (r#"<radiusoffset method="elsewhere">0.01</radiusoffset>"#, 1),
                ("<radiusoffset", 1),
            ],
        );
        kept_as_written(
            &pods(
                r#"<radiusoffset method="free">0.07</radiusoffset><overridemass>0.2</overridemass>
            <overridesubcomponentsmass>false</overridesubcomponentsmass>"#,
            ),
            Some("does not cover its pods"),
            &[
                (
                    "<overridesubcomponentsmass>false</overridesubcomponentsmass>",
                    1,
                ),
                ("<overridesubcomponentsmass>", 1),
            ],
        );
    }

    /// Parallel stages are written back inside the tube they hang on, in their order, the first
    /// between the tube's own parts where it was read, each with its pods' place, its separation
    /// and its body components; the design reads back the same, and is written the same again.
    #[test]
    fn parallel_stages_round_trip_inside_their_tube() {
        let stage = |id: &str, place: &str, event: &str| {
            format!(
                r#"
          <parallelstage><name>{id}</name><id>{id}</id>
            <instancecount>2</instancecount><radiusoffset method="free">0.07</radiusoffset>
            <angleoffset method="relative">45.0</angleoffset>{place}
            <separationevent>{event}</separationevent><separationdelay>0.5</separationdelay>
            <subcomponents>
              <nosecone><name>{id} nose</name><id>{id}-nose</id>
                <material type="bulk" density="1000.0">Invented plastic</material>
                <length>0.05</length><thickness>0.002</thickness><shape>conical</shape>
                <aftradius>0.02</aftradius></nosecone>
              <bodytube><name>{id} tube</name><id>{id}-tube</id>
                <material type="bulk" density="700.0">Invented paper</material>
                <length>0.3</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>
            </subcomponents></parallelstage>"#
            )
        };
        let lug = r#"
          <launchlug><name>Lug</name><id>lug</id><axialoffset method="top">0.1</axialoffset>
            <material type="bulk" density="1200.0">Invented plastic</material>
            <radius>0.004</radius><thickness>0.0005</thickness><length>0.05</length></launchlug>"#;
        let xml = tube_of(&format!(
            "{lug}{}{}",
            stage(
                "boosters",
                r#"<axialoffset method="bottom">0.0</axialoffset>"#,
                "burnout"
            ),
            stage(
                "more",
                r#"<axialoffset method="top">0.1</axialoffset>"#,
                "ejection"
            ),
        ));
        let text = same(&xml);
        let (original, ..) = round_trip(&xml);
        let stages = &original.rocket.stages;
        assert_eq!(stages.len(), 3);
        let tube = &stages[0].components[1].id;
        for (stage, name) in stages[1..].iter().zip(["boosters", "more"]) {
            assert_eq!(stage.name, name);
            let parallel = stage.parallel.as_ref().expect("a parallel stage");
            assert_eq!(&parallel.on, tube);
            assert_eq!(parallel.pods.count, 2);
            assert_eq!(parallel.pods.radial_offset_m, 0.07);
            assert_eq!(stage.components.len(), 2);
        }
        assert_eq!(original.recovery.separations.len(), 2);
        // Inside the tube, after the lug, in order.
        let (lug_at, first, second) = (
            text.find("<launchlug>").unwrap(),
            text.find("<name>boosters</name>").unwrap(),
            text.find("<name>more</name>").unwrap(),
        );
        assert!(lug_at < first && first < second, "{text}");
        assert_eq!(text.matches("<parallelstage>").count(), 2, "{text}");
        assert_eq!(text.matches("<stage>").count(), 1, "{text}");
        assert!(
            text.contains("<separationevent>burnout</separationevent>"),
            "{text}"
        );
    }

    /// What a parallel stage keeps goes back inside it when every stage on the tube keeps
    /// something; when only some do, which stage held it is not known, so the stages are written in
    /// order and the writer says so. A parallel stage on no body tube of an axial stage is not
    /// written, and the writer says so.
    #[test]
    fn a_parallel_stages_kept_parts_and_its_place() {
        let stage = |id: &str, kept: &str| {
            format!(
                r#"
          <parallelstage><name>{id}</name><id>{id}</id>
            <instancecount>2</instancecount><radiusoffset method="free">0.07</radiusoffset>
            <axialoffset method="bottom">0.0</axialoffset>
            <subcomponents>
              <bodytube><name>{id} tube</name><id>{id}-tube</id>
                <material type="bulk" density="700.0">Invented paper</material>
                <length>0.3</length><thickness>0.001</thickness><radius>0.02</radius></bodytube>
              {kept}
            </subcomponents></parallelstage>"#
            )
        };
        let order = |text: &str| {
            let (first, second) = (
                text.find("<name>first</name>").unwrap(),
                text.find("<name>second</name>").unwrap(),
            );
            assert!(first < second, "{text}");
        };
        // Each keeps something: each gets its own back.
        let both = tube_of(&format!(
            "{}{}",
            stage("first", "<mystery>one</mystery>"),
            stage("second", "<mystery>two</mystery>")
        ));
        let text = same(&both);
        order(&text);
        let one = text.find("<mystery>one</mystery>").unwrap();
        let second = text.find("<name>second</name>").unwrap();
        assert!(one < second, "{text}");
        assert!(
            text.find("<mystery>two</mystery>").unwrap() > second,
            "{text}"
        );
        // Only the second keeps something: its id finds the place it was read at, so the order
        // holds and what it kept goes back inside it, with no warning (#1240).
        let some = tube_of(&format!(
            "{}{}",
            stage("first", ""),
            stage("second", "<mystery>two</mystery>")
        ));
        let text = same(&some);
        order(&text);
        assert!(
            text.find("<mystery>two</mystery>").unwrap()
                > text.find("<name>second</name>").unwrap(),
            "{text}"
        );
        // A document written before the parts were named by id finds the places by path alone:
        // the order holds, and the writer warns that it can't tell which stage held what.
        let (mut original, ..) = round_trip(&some);
        original.extensions.x_openrocket.owners.clear();
        let written = document(&original);
        let text = written.value.to_xml();
        order(&text);
        let back = design(
            &read(text.as_bytes())
                .expect("the written design reads")
                .value,
        )
        .value;
        let names = |design: &Design| -> Vec<String> {
            design
                .rocket
                .stages
                .iter()
                .map(|s| s.name.clone())
                .collect()
        };
        assert_eq!(names(&back), names(&original));
        assert!(
            written
                .warnings
                .iter()
                .any(|w| w.message.contains("can't be matched to each stage")),
            "{:?}",
            written.warnings
        );
        // The stages swapped in the design: written in the design's order, which OpenRocket
        // numbers them by, each with what it kept inside it, with no warning.
        let (mut swapped, ..) = round_trip(&both);
        swapped.rocket.stages.swap(1, 2);
        let written = document(&swapped);
        assert!(written.warnings.is_empty(), "{:?}", written.warnings);
        let text = written.value.to_xml();
        let back = design(
            &read(text.as_bytes())
                .expect("the written design reads")
                .value,
        )
        .value;
        assert_eq!(names(&back), names(&swapped), "{text}");
        assert_eq!(back.rocket, swapped.rocket, "{text}");
        let at = |needle: &str| text.find(needle).unwrap();
        assert!(
            at("<name>second</name>") < at("<mystery>two</mystery>"),
            "{text}"
        );
        assert!(
            at("<mystery>two</mystery>") < at("<name>first</name>"),
            "{text}"
        );
        assert!(
            at("<name>first</name>") < at("<mystery>one</mystery>"),
            "{text}"
        );
        // Only the second keeps something, and a part of the tube's own follows the stages: read
        // and written again, the file holds them as it did.
        let mount = r#"
          <innertube><name>Mount</name><id>mount</id>
            <axialoffset method="bottom">0.0</axialoffset>
            <material type="bulk" density="700.0">Invented paper</material>
            <length>0.2</length><outerradius>0.0127</outerradius><thickness>0.0005</thickness>
            </innertube>"#;
        let after = tube_of(&format!(
            "{}{}{mount}",
            stage("first", ""),
            stage("second", "<mystery>two</mystery>")
        ));
        let text = same(&after);
        order(&text);
        assert!(text.find("</parallelstage>").unwrap() < text.find("<name>Mount</name>").unwrap());
        // On the nose cone: not written, and said, and what it kept is left out, and said.
        let (mut original, ..) = round_trip(&both);
        original.rocket.stages[2].parallel.as_mut().unwrap().on = "nose".to_owned();
        let written = document(&original);
        let text = written.value.to_xml();
        assert!(!text.contains("<name>second</name>"), "{text}");
        assert!(!text.contains("<mystery>two</mystery>"), "{text}");
        assert!(
            written
                .warnings
                .iter()
                .any(|w| w.message.contains("hangs on `nose`, which is no body tube")),
            "{:?}",
            written.warnings
        );
        assert!(
            written
                .warnings
                .iter()
                .any(|w| w.kind == WarningKind::Dropped
                    && w.message
                        .contains("read as a `<parallelstage>`, was not written")
                    && w.message.contains("(`<mystery>`)")),
            "{:?}",
            written.warnings
        );
    }

    /// A motor's delay that is neither `none` nor a number, and a recovery device's empty
    /// deployment event, are written back as the file had them.
    #[test]
    fn a_motors_and_a_recoverys_dropped_values_are_written_back() {
        let delayed = flying_tube_of("").replace("<delay>4.0</delay>", "<delay>soon</delay>");
        kept_as_written(
            &delayed,
            Some("neither `none` nor a delay"),
            &[("<delay>soon</delay>", 1), ("<delay>", 1)],
        );
        let (_, text) = kept_as_written(
            &tube_of(
                r#"
          <parachute><name>Main</name><id>main</id>
            <axialoffset method="top">0.02</axialoffset>
            <packedlength>0.08</packedlength><packedradius>0.02</packedradius>
            <diameter>0.9</diameter><linecount>8</linecount><linelength>0.8</linelength>
            <deployevent></deployevent></parachute>"#,
            ),
            Some("`deployevent` is empty"),
            &[],
        );
        assert_eq!(text.matches("<deployevent").count(), 1, "{text}");
    }
}
