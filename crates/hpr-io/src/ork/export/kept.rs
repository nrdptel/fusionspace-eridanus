//! Putting what HPR Sim keeps but does not model back where it was: the `x-openrocket` extension's
//! parts, sections, tags and attributes.
//!
//! A kept part goes back at its place among its parent's parts, since the order of parts is where
//! they stack. A section or a tag goes back as the next of its name in its parent (of its name
//! and configuration, for a tag that belongs to one), which is where its path's count says it was
//! ([`super::super::extensions`]); it is written before the parent's `<subcomponents>`, where
//! OpenRocket writes its tags, but for a catalog `<preset>`, which goes first, after the part's
//! name and id: OpenRocket applies a preset where it reads it, over the sizes read before. An
//! attribute goes back on its element.
//!
//! **What is kept wins over what is written.** A tag or attribute is kept when no reader asked for
//! it, or when a reader asked and then dropped or simplified what it says, so that the design
//! does not hold it: a ring's count above one, a word the reader has no meaning for. The writer
//! may still write a tag of that name from what the design holds instead (a count of one, a
//! square fin section), and that one is taken out, every copy of it, before the kept ones go
//! back, so the file says what it said before and says it once. A kept attribute likewise
//! replaces one the writer wrote.
//!
//! Something whose path no longer leads anywhere (its parent is not in the written document)
//! is left out with a warning rather than put somewhere it was not.
//!
//! **What is kept on a part follows the part.** The paths here are where things go back, not
//! where they were read: the rocket's writer moves what was kept on each part to where it wrote
//! that part, found by its id, and leaves out, with a warning, what was kept on a part the
//! design no longer has or now writes as another kind ([`super::rocket`]). So a part inserted or
//! taken out before it doesn't carry another part's tags onto the one now in its place (#1240).
//!
//! **What the design now states replaces what is kept.** A stage's center of gravity kept as
//! written, which covers none of its parts, and the flags kept beside it, are left out once the
//! design states the stage's mass, its center or an added mass (#1479): the written tags say it
//! now, and the kept ones would go back over them. The rocket's writer leaves them out too.
//!
//! **One pass.** What is kept is sorted by the element it goes back on, and the written document is
//! walked once, so the time grows with the size of the two and not with their product.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

use super::super::document::{Document, Element, Node};
use super::super::extensions::{Counter, Kept, KeptAttribute, OpenRocketExtension, tag_key};
use super::super::left_out::NOTHING_DEPENDS;
use super::super::warning::{Warning, WarningKind};
use super::xml::{Build as _, element};

/// A part's catalog preset: the one tag whose place OpenRocket reads meaning into.
const PRESET: &str = "preset";

/// What goes back on one element: the parts, the sections and tags, and the attributes, each with
/// its place among everything kept, so that what is lost is said in that order.
#[derive(Default)]
struct Held<'a> {
    parts: Vec<(usize, &'a Kept)>,
    tags: Vec<(usize, &'a Kept)>,
    attributes: Vec<(usize, &'a KeptAttribute)>,
}

/// What found no place in the document: its place among everything kept, its path, and what it is.
type Lost<'a> = Vec<(usize, &'a str, &'static str)>;

/// Which steps lead on from an element, by where it lies in the document.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Within {
    /// The rocket, a stage or a part: its tags by `@key[k]`, and the parts inside it by
    /// `name[k]`, counted among all of them.
    Part,
    /// A tag inside one: its tags alone.
    Tag,
    /// Anywhere else: its child elements by `name[k]`, or by `@key[k]`.
    Section,
}

/// Puts everything in `kept` back into `document`, and says what could not be. The paths are
/// those it goes back to: what was kept on a part already moved to where that part was written,
/// and what the design now states replaces already left out ([`super::rocket::rocket`]).
pub(super) fn splice(document: &mut Document, kept: &OpenRocketExtension) -> Vec<Warning> {
    let mut held: BTreeMap<&str, Held<'_>> = BTreeMap::new();
    let mut lost: Lost<'_> = Vec::new();
    let mut refused_ids = Vec::new();
    let tags = kept.sections.iter().chain(&kept.tags);
    let first_tag = kept.parts.len();
    let first_attribute = first_tag + kept.sections.len() + kept.tags.len();
    for (place, part) in kept.parts.iter().enumerate() {
        match split(&part.at) {
            Some((parent, _)) => held.entry(parent).or_default().parts.push((place, part)),
            None => lost.push((place, &part.at, "a part")),
        }
    }
    for (place, tag) in (first_tag..).zip(tags) {
        // A part's own id, kept when another part already had it: OpenRocket 24.12 refuses a
        // whole file over an id that is not a UUID, so such a one is not put back.
        if tag.element.name == "id" && !super::rocket::is_uuid(tag.element.text().trim()) {
            refused_ids.push(Warning::new(
                &tag.at,
                WarningKind::Dropped,
                format!(
                    "the file's id `{}` is not a UUID, which OpenRocket 24.12 refuses a file \
                     over. It was left out, and the part will read back under another",
                    tag.element.text().trim()
                ),
            ));
            continue;
        }
        match split(&tag.at) {
            Some((parent, _)) => held.entry(parent).or_default().tags.push((place, tag)),
            None => lost.push((place, &tag.at, "a tag")),
        }
    }
    for (place, attribute) in (first_attribute..).zip(&kept.attributes) {
        held.entry(&attribute.at)
            .or_default()
            .attributes
            .push((place, attribute));
    }

    put_back(
        &mut document.root,
        "openrocket",
        Within::Section,
        &mut held,
        &mut lost,
    );
    // What is left lies on an element that is not in the document.
    for on in held.into_values() {
        lost.extend(on.parts.iter().map(|&(k, part)| (k, &*part.at, "a part")));
        lost.extend(on.tags.iter().map(|&(k, tag)| (k, &*tag.at, "a tag")));
        lost.extend(
            on.attributes
                .iter()
                .map(|&(k, attribute)| (k, &*attribute.at, "an attribute")),
        );
    }
    lost.sort_unstable_by_key(|&(place, ..)| place);
    let mut warnings: Vec<Warning> = lost
        .into_iter()
        .map(|(_, at, what)| {
            Warning::new(
                at,
                WarningKind::Dropped,
                format!(
                    "{what} kept from the file has no place in the written design; it was left \
                     out, and {NOTHING_DEPENDS}"
                ),
            )
        })
        .collect();
    warnings.extend(refused_ids);
    warnings
}

/// Puts back what `held` has for the element written at `at`, then for each element inside it that
/// `held` has something for. The parts go in first: they are the steps of every other path.
fn put_back<'a>(
    element: &mut Element,
    at: &str,
    within: Within,
    held: &mut BTreeMap<&'a str, Held<'a>>,
    lost: &mut Lost<'a>,
) {
    if let Some(on) = held.remove(at) {
        insert_parts(element, on.parts, lost);
        insert_tags(element, on.tags, lost);
        for (_, attribute) in on.attributes {
            match element
                .attributes
                .iter_mut()
                .find(|(name, _)| *name == attribute.name)
            {
                Some((_, value)) => value.clone_from(&attribute.value),
                None => {
                    element.with_attribute(&attribute.name, attribute.value.clone());
                }
            }
        }
    }
    if !any_inside(held, at) {
        return;
    }
    let root = at == "openrocket";
    // Counted as the paths count: by name, by a tag's key, and the parts among themselves.
    let (mut named, mut tagged) = (Counter::default(), Counter::default());
    for child in &mut element.children {
        let Node::Element(child) = child else {
            continue;
        };
        if within == Within::Part && child.name == "subcomponents" {
            // The first alone: the writer writes one.
            if named.next("subcomponents") > 0 {
                continue;
            }
            let parts = child.children.iter_mut().filter_map(|part| match part {
                Node::Element(part) => Some(part),
                Node::Text { .. } => None,
            });
            for (index, part) in parts.enumerate() {
                let at = format!("{at}/{}[{index}]", part.name);
                put_back(part, &at, Within::Part, held, lost);
            }
            continue;
        }
        let key = tag_key(child);
        let tag_at = format!("{at}/@{key}[{}]", tagged.next(&key));
        put_back(child, &tag_at, Within::Tag, held, lost);
        if within != Within::Section {
            continue;
        }
        let index = named.next(&child.name);
        // `rocket` and `simulations` are the first of their name, and their step says no count.
        let (at, inside) = match child.name.as_str() {
            "rocket" if root && index == 0 => (format!("{at}/rocket"), Within::Part),
            "simulations" if root && index == 0 => (format!("{at}/simulations"), Within::Section),
            name => (format!("{at}/{name}[{index}]"), Within::Section),
        };
        put_back(child, &at, inside, held, lost);
    }
}

/// Whether `held` has something for an element inside the one at `at`.
fn any_inside(held: &BTreeMap<&str, Held<'_>>, at: &str) -> bool {
    let inside = format!("{at}/");
    held.range::<str, _>((Bound::Included(inside.as_str()), Bound::Unbounded))
        .next()
        .is_some_and(|(path, _)| path.starts_with(&inside))
}

/// A path's last step, and the path before it.
fn split(at: &str) -> Option<(&str, &str)> {
    at.rsplit_once('/')
}

/// A step's name and count: `bodytube[1]` gives `("bodytube", 1)`.
fn step(text: &str) -> Option<(&str, usize)> {
    let (name, rest) = text.split_once('[')?;
    let index = rest.strip_suffix(']')?.parse().ok()?;
    Some((name, index))
}

/// Puts parts back among the parts of `parent`, each at the place its path's last step counts.
fn insert_parts<'a>(parent: &mut Element, parts: Vec<(usize, &'a Kept)>, lost: &mut Lost<'a>) {
    let mut placed: Vec<(usize, usize, &Kept)> = Vec::with_capacity(parts.len());
    for (order, part) in parts {
        match split(&part.at).and_then(|(_, last)| step(last)) {
            Some((name, index)) if name == part.element.name => placed.push((index, order, part)),
            _ => lost.push((order, &part.at, "a part")),
        }
    }
    if placed.is_empty() {
        return;
    }
    placed.sort_by_key(|&(index, ..)| index);
    let holder = parent
        .children
        .iter_mut()
        .find_map(|child| match child {
            Node::Element(e) if e.name == "subcomponents" => Some(e),
            _ => None,
        })
        .map(|holder| &mut holder.children);
    let mut none = Vec::new();
    let has_holder = holder.is_some();
    let children = holder.unwrap_or(&mut none);
    let mut written = std::mem::take(children).into_iter().peekable();
    // The place among the element children, whatever text sits between them.
    let mut count = 0;
    for (index, order, part) in placed {
        while let Some(child) =
            written.next_if(|child| count < index || matches!(child, Node::Text { .. }))
        {
            count += usize::from(matches!(child, Node::Element(_)));
            children.push(child);
        }
        if count < index {
            lost.push((order, &part.at, "a part"));
            continue;
        }
        children.push(Node::Element(part.element.clone()));
        count += 1;
    }
    children.extend(written);
    if !has_holder && !none.is_empty() {
        let mut holder = element("subcomponents");
        holder.children = none;
        parent.push(holder);
    }
}

/// Puts sections and tags back in `parent`, each as the next of its name: the next of its name and
/// configuration, for a tag that belongs to one.
fn insert_tags<'a>(parent: &mut Element, tags: Vec<(usize, &'a Kept)>, lost: &mut Lost<'a>) {
    if tags.is_empty() {
        return;
    }
    // How many of each name, and of each tag's key, the element holds.
    let (mut named, mut tagged) = (BTreeMap::new(), BTreeMap::new());
    for child in parent.elements() {
        *named.entry(child.name.clone()).or_insert(0) += 1;
        *tagged.entry(tag_key(child)).or_insert(0) += 1;
    }
    // The names and the keys whose written copies the kept ones replace.
    let (mut names, mut keys) = (BTreeSet::new(), BTreeSet::new());
    let (mut presets, mut others) = (Vec::new(), Vec::new());
    for (order, tag) in tags {
        let last = split(&tag.at).map_or("", |(_, last)| last);
        // A section's step counts among its name alone.
        let (last, key, counts, replaced) = match last.strip_prefix('@') {
            Some(last) => (last, tag_key(&tag.element), &mut tagged, &mut keys),
            None => (last, tag.element.name.clone(), &mut named, &mut names),
        };
        let Some(index) = step(last).and_then(|(name, index)| (name == key).then_some(index))
        else {
            lost.push((order, &tag.at, "a tag"));
            continue;
        };
        let count = counts.entry(key.clone()).or_insert(0);
        // Every copy of a name is kept or none is, so the first kept copy takes the place of what
        // the writer wrote of that name (and configuration).
        if index == 0 && replaced.insert(key) {
            *count = 0;
        }
        // Its count says how many of its key came before it, and they have all been put back by
        // now: the extension lists them in document order.
        if *count != index {
            lost.push((order, &tag.at, "a tag"));
            continue;
        }
        *count += 1;
        let to = if tag.element.name == PRESET {
            &mut presets
        } else {
            &mut others
        };
        to.push(Node::Element(tag.element.clone()));
    }
    if !(names.is_empty() && keys.is_empty()) {
        parent.children.retain(|child| match child {
            Node::Element(e) => !(names.contains(&e.name) || keys.contains(&tag_key(e))),
            Node::Text { .. } => true,
        });
    }
    let is = |child: &Node, wanted: &dyn Fn(&str) -> bool| matches!(child, Node::Element(e) if wanted(&e.name));
    let end = parent.children.len();
    let place = parent
        .children
        .iter()
        .position(|child| is(child, &|name| name == "subcomponents"))
        .unwrap_or(end);
    parent.children.splice(place..place, others);
    // OpenRocket applies a catalog preset where it reads the tag, over the sizes and material
    // read before it: after the part's own, the catalog's would replace them. So it goes after the
    // part's name and id, and after any preset already there.
    let end = parent.children.len();
    let place = match parent
        .children
        .iter()
        .rposition(|child| is(child, &|name| name == PRESET))
    {
        Some(last) => last + 1,
        None => parent
            .children
            .iter()
            .position(|child| is(child, &|name| name != "name" && name != "id"))
            .unwrap_or(end),
    };
    parent.children.splice(place..place, presets);
}
