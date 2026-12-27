//! What a `.ork` design holds that HPR Sim's design does not model, kept whole for an export to put
//! back: the `x-openrocket` extension.
//!
//! **What is kept.** Four kinds of thing, each with the path it was found at:
//!
//! - **Parts** HPR Sim does not read: every child of a `<subcomponents>` that the walk left out: a pod
//!   set or a parallel stage ([Loft lesson L66][l66]: Loft dropped them), a part HPR Sim cannot give a
//!   shape, or a tag it has never seen. A design with any is *reduced*: its rocket is not the whole
//!   of what the file describes ([`super::Design::is_reduced`]).
//! - **Sections** of the document HPR Sim does not read: every child of `<openrocket>` besides
//!   `<rocket>` and `<simulations>` (such as `<photostudio>` or `<docprefs>`), and every child of a
//!   stored `<simulation>` besides its name, simulator, calculator, conditions and flight data (such
//!   as a simulation `<extension>`).
//!
//! - **Tags** no reader asks for in an element HPR Sim does read (the rocket, a stage, a part, a
//!   stored simulation, and any tag inside those a reader did ask for), such as a part's
//!   `<appearance>`.
//! - **Attributes** no reader asks for on an element HPR Sim does read, such as a material's `group`.
//!
//! The readers record every tag and attribute they ask for while [`super::design`] reads, so one is
//! kept when nothing asked for it. One a reader asked for and then dropped or simplified (a rail
//! button's screw height, a drag override, a ring's count above one, a word with no reading) is
//! kept too, since the design does not hold what it says: an export writes it back in place of
//! what the design would, and reading that export warns of it again.
//!
//! **What is not.** The text of a second copy of a tag a reader takes once by name; its attributes
//! and unread children are kept. Everything is still in the document itself, which
//! [`super::OrkFile`] keeps whole ([ADR-051][adr-051]); [`super::export`] writes a design back out
//! from the design and these.
//!
//! **The path.** `openrocket/rocket/stage[0]/bodytube[1]/podset[0]` counts each part's step among
//! all its parent's `<subcomponents>` children, the way a warning's path does, since the order of
//! parts is where they stack. A section's step, and a tag's, marked `@` at any depth, counts only
//! among the parent's child elements of its own name: `openrocket/rocket/stage[0]/nosecone[0]/
//! @appearance[0]` is the nose cone's first `<appearance>`, wherever it stood among the other
//! tags. OpenRocket does not read meaning into the order of tags, and counting this way lets an
//! export put each one back without knowing that order ([ADR-109][adr-109]). A tag that belongs
//! to one configuration, by its `configid` attribute, names it in its step and counts only among
//! the tags of its name for that configuration: `…/parachute[0]/@deploymentconfiguration(b)[0]`
//! is the parachute's `<deploymentconfiguration>` for configuration `b`, wherever the file put it
//! among the other configurations', since an export writes them in the design's order of
//! configurations. A `configid` that is empty or holds a `/`, `(`, `)`, `[` or `]` is not named,
//! and its tag counts among the others of its name that name none. An attribute keeps the path
//! of the element it was on. [`element_at`] follows a path back.
//!
//! **The part, by its id.** A path says where something was in the file read, and a design
//! edited since can have other parts in those places: a part inserted before it, or one taken
//! out. So the extension also names each stage and part of the rocket that something kept lies
//! on or in, by the id the design gives it, with the path it was read at ([`Owner`]). An export
//! finds the part by that id wherever the design now has it, and puts what is kept back on that
//! part ([`super::export`]); what was kept on a part the design no longer has, or one now of
//! another kind, is left out with a warning rather than put on the part now in its place. The
//! deepest part a path passes through is the one a thing kept lies on. A document written
//! before this table was, with none, puts everything back by its path alone.
//!
//! [l66]: https://hpr.fusionspace.co/decisions-and-roadmap.html#l66
//! [adr-051]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-051-m31-split-and-the-ork-document-kept-whole-rather-than-interpreted-2026-09-20
//! [adr-109]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/DECISIONS.md#adr-109-m32-split-and-a-ork-written-from-the-design-2026-09-29

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::component::subcomponents;
use super::document::{Document, Element};
use super::reads::{self, Reads};

/// The most a design may keep of its source file that HPR Sim doesn't read
/// ([`OpenRocketExtension::count`]), to be written as a `.ork` ([`super::export::write`]) or in the
/// HPR design format.
///
/// Each takes from a few hundred bytes to a few kilobytes of memory while a file is written or read,
/// and a packed `.ork` of a few kilobytes can hold a million. Of 312 `.ork` designs at hand, the
/// one that keeps the most keeps 1,894.
pub const MAX_KEPT: usize = 50_000;

/// The extensions a `.ork` design carries, by namespace.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Extensions {
    /// What the design holds that HPR Sim does not model.
    #[serde(rename = "x-openrocket", default)]
    pub x_openrocket: OpenRocketExtension,
}

/// The `x-openrocket` extension: the parts and sections of a `.ork` that HPR Sim does not read, each
/// kept whole where it was.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct OpenRocketExtension {
    /// The parts HPR Sim does not read, in file order.
    #[serde(default)]
    pub parts: Vec<Kept>,
    /// The sections of the document HPR Sim does not read, in file order.
    #[serde(default)]
    pub sections: Vec<Kept>,
    /// The tags HPR Sim does not read in an element it does read (a part, a stage, the rocket, a
    /// stored simulation, or a tag inside any of those that a reader asked for), such as a part's
    /// `<appearance>`; and those a reader asked for and dropped or simplified, such as a ring's
    /// `<instancecount>` past one, which the design does not hold.
    #[serde(default)]
    pub tags: Vec<Kept>,
    /// The attributes HPR Sim does not read on an element it does read, such as a material's
    /// `group`, and those whose value a reader dropped, such as a material's declared `type` where
    /// the part needs another.
    #[serde(default)]
    pub attributes: Vec<KeptAttribute>,
    /// Each stage and part of the rocket that a kept part, tag or attribute lies on or in, by its
    /// id, with the path it was read at, in file order: what an export finds each kept thing's
    /// part by. Empty in a document written before it was kept, whose kept things go back by
    /// their paths alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub owners: Vec<Owner>,
}

impl OpenRocketExtension {
    /// How many elements, attributes and pieces of text are kept, those inside a kept element
    /// counted.
    pub fn count(&self) -> usize {
        let mut count = self.attributes.len();
        let kept = self.parts.iter().chain(&self.sections).chain(&self.tags);
        let mut stack: Vec<&Element> = kept.map(|kept| &kept.element).collect();
        count += stack.len();
        while let Some(element) = stack.pop() {
            // Every child, a piece of text as much as an element: each is a value of its own.
            count += element.attributes.len() + element.children.len();
            stack.extend(element.elements());
        }
        count
    }
}

/// A stage or part of the rocket that something kept lies on or in: its id in the design, and
/// the path it was read at ([`OpenRocketExtension::owners`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct Owner {
    /// The id of the stage or component, as the design holds it.
    pub id: String,
    /// The path it was read at; see [`element_at`]. Its last step names the tag it was read from.
    pub at: String,
}

/// An attribute kept, and the element it was on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct KeptAttribute {
    /// The path of the element it was on; see [`element_at`].
    pub at: String,
    /// Its name.
    pub name: String,
    /// Its value, as written.
    pub value: String,
}

/// An element kept whole, and where it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub struct Kept {
    /// Its path in the document; see [`element_at`].
    pub at: String,
    /// The element, with everything inside it.
    pub element: Element,
}

/// Everything in `document` that HPR Sim does not read, given the paths of the stages and components
/// the walk read, with their ids, and every tag and attribute the readers asked for.
pub(super) fn read(
    document: &Document,
    read: &BTreeMap<String, String>,
    asked: &Reads,
) -> OpenRocketExtension {
    let mut kept = OpenRocketExtension::default();
    let root = &document.root;
    // hpr reads the first `<rocket>` and the first `<simulations>`; a second is kept whole.
    let (mut rocket_seen, mut simulations_seen) = (false, false);
    let mut sections = Counter::default();
    for child in root.elements() {
        let index = sections.next(&child.name);
        match child.name.as_str() {
            "rocket" if !std::mem::replace(&mut rocket_seen, true) => {
                unasked(child, "openrocket/rocket", asked, &mut kept);
                for (index, part) in subcomponents(child).enumerate() {
                    let at = format!("openrocket/rocket/{}[{index}]", part.name);
                    parts(part, &at, read, asked, &mut kept);
                }
            }
            "simulations" if !std::mem::replace(&mut simulations_seen, true) => {
                // Anything beside the `<simulation>`s is kept, counted among its own name.
                let mut seen = Counter::default();
                for other in child.elements().filter(|e| e.name != "simulation") {
                    let index = seen.next(&other.name);
                    kept.sections.push(Kept {
                        at: format!("openrocket/simulations/{}[{index}]", other.name),
                        element: other.clone(),
                    });
                }
                for (index, simulation) in child.children_named("simulation").enumerate() {
                    let at = format!("openrocket/simulations/simulation[{index}]");
                    keep_attributes(simulation, &at, asked, &mut kept);
                    let mut seen = Counter::default();
                    for inside in simulation.elements() {
                        let index = seen.next(&inside.name);
                        let path = format!("{at}/{}[{index}]", inside.name);
                        if reads::asked(asked, simulation, &inside.name) {
                            unasked(inside, &path, asked, &mut kept);
                        } else {
                            kept.sections.push(Kept {
                                at: path,
                                element: inside.clone(),
                            });
                        }
                    }
                }
            }
            _ => kept.sections.push(Kept {
                at: format!("openrocket/{}[{index}]", child.name),
                element: child.clone(),
            }),
        }
    }
    kept.owners = owners(&kept, read);
    kept
}

/// Each stage and part the walk read that something in `kept` lies on or in, in file order.
fn owners(kept: &OpenRocketExtension, read: &BTreeMap<String, String>) -> Vec<Owner> {
    let mut under: BTreeSet<&str> = BTreeSet::new();
    let paths = kept
        .parts
        .iter()
        .chain(&kept.tags)
        .map(|kept| kept.at.as_str())
        .chain(kept.attributes.iter().map(|kept| kept.at.as_str()));
    for at in paths {
        under.extend(part_steps(at).filter(|prefix| read.contains_key(*prefix)));
    }
    let mut owners: Vec<Owner> = under
        .into_iter()
        .filter_map(|at| {
            Some(Owner {
                id: read.get(at)?.clone(),
                at: at.to_owned(),
            })
        })
        .collect();
    // File order: a path's steps compared by place, which its text does not sort by (`[10]`
    // before `[2]`).
    owners.sort_by(|a, b| places(&a.at).cmp(&places(&b.at)));
    owners
}

/// The paths of the parts a path in the rocket passes through, its own included when it is one:
/// each prefix of it that ends at a step that is no tag's. `openrocket/rocket/stage[0]/
/// bodytube[1]/@appearance[0]` passes through `openrocket/rocket/stage[0]` and
/// `openrocket/rocket/stage[0]/bodytube[1]`. A path outside the rocket passes through none.
pub(crate) fn part_steps(at: &str) -> impl Iterator<Item = &str> {
    let inside = at.starts_with("openrocket/rocket/");
    at.match_indices('/')
        .map(|(end, _)| end)
        .chain(std::iter::once(at.len()))
        .skip(2)
        .filter(move |_| inside)
        .map_while(move |end| {
            let prefix = &at[..end];
            let last = prefix.rsplit('/').next().unwrap_or_default();
            (!last.starts_with('@')).then_some(prefix)
        })
}

/// A path's steps as places and names, for sorting paths in file order: a part's place counts
/// among all its siblings, so it comes first.
pub(super) fn places(at: &str) -> Vec<(usize, &str)> {
    at.split('/')
        .map(|step| match step.split_once('[') {
            Some((name, rest)) => (
                rest.trim_end_matches(']').parse().unwrap_or(usize::MAX),
                name,
            ),
            None => (0, step),
        })
        .collect()
}

/// Keeps the attributes of `element` no reader asked for, and each child tag no reader asked for,
/// looking inside the ones a reader did. The parts inside it are [`parts`]'s.
fn unasked(element: &Element, at: &str, asked: &Reads, kept: &mut OpenRocketExtension) {
    keep_attributes(element, at, asked, kept);
    let mut seen = Counter::default();
    for tag in element.elements() {
        let key = tag_key(tag);
        let index = seen.next(&key);
        if tag.name == "subcomponents" {
            continue;
        }
        let path = format!("{at}/@{key}[{index}]");
        if reads::asked(asked, element, &tag.name) {
            unasked(tag, &path, asked, kept);
        } else {
            kept.tags.push(Kept {
                at: path,
                element: tag.clone(),
            });
        }
    }
}

/// Keeps the attributes of `element` no reader asked for.
fn keep_attributes(element: &Element, at: &str, asked: &Reads, kept: &mut OpenRocketExtension) {
    for (name, value) in &element.attributes {
        if !reads::asked_attribute(asked, element, name) {
            kept.attributes.push(KeptAttribute {
                at: at.to_owned(),
                name: name.clone(),
                value: value.clone(),
            });
        }
    }
}

/// Keeps `element` whole if the walk did not read it, or looks inside it if it did: at what no
/// reader asked for in it, and at the parts inside it.
fn parts(
    element: &Element,
    at: &str,
    read: &BTreeMap<String, String>,
    asked: &Reads,
    kept: &mut OpenRocketExtension,
) {
    if !read.contains_key(at) {
        kept.parts.push(Kept {
            at: at.to_owned(),
            element: element.clone(),
        });
        return;
    }
    unasked(element, at, asked, kept);
    for (index, child) in subcomponents(element).enumerate() {
        parts(
            child,
            &format!("{at}/{}[{index}]", child.name),
            read,
            asked,
            kept,
        );
    }
}

/// The element of `document` at `at`, a path as [`Kept::at`] writes it, or `None` when the path
/// does not lead to an element of the name it gives.
pub fn element_at<'a>(document: &'a Document, at: &str) -> Option<&'a Element> {
    let mut steps = at.split('/');
    if steps.next() != Some("openrocket") {
        return None;
    }
    let root = &document.root;
    let step = |text: &str| -> Option<(String, usize)> {
        let (name, rest) = text.split_once('[')?;
        let index = rest.strip_suffix(']')?.parse().ok()?;
        Some((name.to_owned(), index))
    };
    // A tag step, `@name[k]` or `@name(configid)[k]`: the k-th child element with that key.
    let tag = |here: &'a Element, text: &str| -> Option<&'a Element> {
        let (key, index) = step(text.strip_prefix('@')?)?;
        here.elements()
            .filter(|child| tag_key(child) == key)
            .nth(index)
    };
    match steps.next()? {
        "rocket" => {
            let mut here = root.child("rocket")?;
            let mut in_tags = false;
            for text in steps {
                // Only tags follow a tag.
                if text.starts_with('@') {
                    in_tags = true;
                    here = tag(here, text)?;
                } else if in_tags {
                    return None;
                } else {
                    let (name, index) = step(text)?;
                    here = subcomponents(here)
                        .nth(index)
                        .filter(|child| child.name == name)?;
                }
            }
            Some(here)
        }
        "simulations" => {
            let (name, index) = step(steps.next()?)?;
            let simulation = root
                .child("simulations")?
                .children_named(&name)
                .nth(index)?;
            let Some(text) = steps.next() else {
                return Some(simulation);
            };
            let (name, index) = step(text)?;
            let mut here = simulation.children_named(&name).nth(index)?;
            for text in steps {
                here = tag(here, text)?;
            }
            Some(here)
        }
        text => {
            let (name, index) = step(text)?;
            let section = root.children_named(&name).nth(index)?;
            steps.next().is_none().then_some(section)
        }
    }
}

/// The key a tag's step names it by, which it counts among: its name, and, when it belongs to one
/// configuration, that configuration's id in brackets, `deploymentconfiguration(b)`. The id is
/// left out when it is empty or holds a character a path gives meaning to, `/`, `(`, `)`, `[` or
/// `]`, so that the path still reads back.
///
/// The attribute is looked up directly rather than through [`Element::attribute`], so a path is
/// never a read that [`reads`] records; the extension is read after the recording has stopped in
/// any case ([`super::design`]).
pub(crate) fn tag_key(element: &Element) -> String {
    match element
        .attributes
        .iter()
        .find(|(name, _)| name == "configid")
    {
        // The readers trim a configuration's id, and the writers write it trimmed.
        Some((_, configid)) => configuration_key(&element.name, configid.trim()),
        None => element.name.clone(),
    }
}

/// The key of the tag step for a `<name>` of configuration `configid`, as [`tag_key`] gives it
/// for such an element.
pub(crate) fn configuration_key(name: &str, configid: &str) -> String {
    if configid.is_empty() || configid.contains(['/', '(', ')', '[', ']']) {
        name.to_owned()
    } else {
        format!("{name}({configid})")
    }
}

/// Counts the child elements met so far by name, for a step that counts among its own name.
#[derive(Default)]
pub(super) struct Counter(std::collections::BTreeMap<String, usize>);

impl Counter {
    /// How many elements called `name` came before this one; counts this one.
    pub(super) fn next(&mut self, name: &str) -> usize {
        let count = self.0.entry(name.to_owned()).or_default();
        let index = *count;
        *count += 1;
        index
    }
}
