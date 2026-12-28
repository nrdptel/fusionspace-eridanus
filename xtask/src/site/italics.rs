//! The room a slanted letter needs after it in the site's equations (#892).
//!
//! An italic letter's ink can lean past the width the font gives it: the italic *V*'s by 0.186 em,
//! the *T*'s by 0.120. A math font lists how much room each such letter needs, its *italics
//! correction*, and the OpenType specification says where it goes
//! ([the `MATH` table](https://learn.microsoft.com/en-us/typography/opentype/spec/math),
//! *MathItalicsCorrectionInfo table*): after a run of slanted letters that something upright
//! follows, and before a letter's superscript.
//! [MathML Core](https://www.w3.org/TR/mathml-core/) (sections 3.3.1.2 and 3.4.1.3) asks a
//! browser for both. Chrome gives neither: it draws `$V^2$` with the 2 over the *V*'s arm, and an
//! inline `$V$` runs into the word after it. The site's font keeps its corrections; Chrome doesn't
//! use them there.
//!
//! So the build does. [`space`] takes a formula's MathML and puts an `<mspace>` as wide as the
//! correction:
//!
//! - before a letter's superscript, in a row with it, and not before its subscript, which tucks
//!   under the letter;
//! - after a letter that an operator, a bracket, an upright letter or the formula's end follows.
//!
//! Firefox adds the room itself, so there the site's stylesheet takes these spaces out by their
//! class. A letter that carries scripts stays in no row of its own, so that Firefox places them as
//! it would have without the spaces. One alone in a script or half a fraction takes a row.
//!
//! Only letters in an `mi` are read. Words in an `mtext`, upright, get no room; one that ends in
//! an *f* leans 0.05 em past its width.
//!
//! The corrections are read from the font file the site serves, compiled into this program, so
//! they can't fall behind it. The page check measures the drawn result in Chrome: a letter's
//! ink against its superscript's, and against the end of an inline formula.

use std::collections::HashMap;
use std::sync::LazyLock;

use roxmltree::Node;

/// The math font, as the site serves it.
const FONT: &[u8] = include_bytes!("../../../theme/fonts/NewCMMathSubset-Book.woff2");

/// The least correction worth a space, in em. This font sets a serif italic letter's correction
/// 0.028 em past its ink, so one whose correction is no more than that keeps its ink inside its own
/// width. (Some of its script capitals reach further than theirs; the guide uses none.)
const LEAST_EM: f64 = 0.0285;

/// What the font says about its slanted letters.
#[derive(Debug)]
struct Corrections {
    /// Each character's italics correction over [`LEAST_EM`], in em.
    by_char: HashMap<char, f64>,
    /// A superscript's size against its base's.
    script_scale: f64,
}

static CORRECTIONS: LazyLock<Result<Corrections, String>> = LazyLock::new(|| read(FONT));

/// `mathml`, one formula as math-core writes it, with room after its slanted letters.
pub(super) fn space(mathml: &str) -> Result<String, String> {
    let font = CORRECTIONS.as_ref().map_err(Clone::clone)?;
    let doc = roxmltree::Document::parse(mathml)
        .map_err(|err| format!("its MathML isn't well-formed: {err}"))?;
    Ok(font.element(doc.root_element(), mathml, false))
}

/// The elements that lay their children out in a row, one after another.
const ROWS: [&str; 7] = [
    "math", "mrow", "mstyle", "mtd", "msqrt", "mpadded", "mphantom",
];

fn tag<'a>(node: Node<'a, '_>) -> &'a str {
    node.tag_name().name()
}

fn children<'a, 'i>(node: Node<'a, 'i>) -> Vec<Node<'a, 'i>> {
    node.children().filter(Node::is_element).collect()
}

/// The class of every space added here, by which the stylesheet takes them out in a browser that
/// adds the room itself.
const CLASS: &str = "lean";

/// An `<mspace>` `em` wide.
fn mspace(em: f64) -> String {
    format!(
        "<mspace class=\"{CLASS}\" width=\"{}em\"/>",
        (em * 1000.0).round() / 1000.0
    )
}

/// The character an `mi` draws last. One letter alone is drawn in math italic, unless it says
/// otherwise; a longer name is drawn upright, as written.
fn drawn(mi: Node) -> Option<char> {
    let text = mi.text()?.trim();
    let mut chars = text.chars();
    let first = chars.next()?;
    if chars.next().is_none() && mi.attribute("mathvariant") != Some("normal") {
        Some(italic(first))
    } else {
        text.chars().last()
    }
}

/// The math italic form of a letter, by MathML Core's *italic mappings* (its appendix C); a
/// character without one stays as it is.
fn italic(c: char) -> char {
    let shift = |from: char, to: u32| char::from_u32(to + u32::from(c) - u32::from(from));
    match c {
        'h' => Some('\u{210E}'),
        'A'..='Z' => shift('A', 0x1D434),
        'a'..='z' => shift('a', 0x1D44E),
        '\u{0131}' => Some('\u{1D6A4}'),
        '\u{0237}' => Some('\u{1D6A5}'),
        'Α'..='Ω' => shift('Α', 0x1D6E2),
        'α'..='ω' => shift('α', 0x1D6FC),
        '\u{03F4}' => Some('\u{1D6F3}'),
        '∇' => Some('\u{1D6FB}'),
        '∂' => Some('\u{1D715}'),
        'ϵ' => Some('\u{1D716}'),
        'ϑ' => Some('\u{1D717}'),
        'ϰ' => Some('\u{1D718}'),
        'ϕ' => Some('\u{1D719}'),
        'ϱ' => Some('\u{1D71A}'),
        'ϖ' => Some('\u{1D71B}'),
        _ => None,
    }
    .unwrap_or(c)
}

/// Whether a character is drawn slanted: Unicode's italic and bold italic mathematical letters,
/// serif and sans.
fn slanted(c: char) -> bool {
    matches!(u32::from(c),
        0x210E | 0x1D434..=0x1D49B | 0x1D608..=0x1D66F | 0x1D6A4..=0x1D6A5
        | 0x1D6E2..=0x1D755 | 0x1D790..=0x1D7C9)
}

/// Whether what stands first in `node` is a slanted letter, which leans as the one before it
/// does, so the two need no room between them.
fn leads_slanted(node: Node) -> bool {
    match tag(node) {
        "mi" => drawn(node).is_some_and(slanted),
        "mrow" | "mstyle" | "msub" | "msup" | "msubsup" | "mover" | "munder" | "munderover" => {
            children(node)
                .first()
                .is_some_and(|first| leads_slanted(*first))
        }
        _ => false,
    }
}

impl Corrections {
    /// The correction of the letter `node` ends with, in em, or 0: a letter's, or that of the
    /// last letter under an accent or over a line, one letter or a row.
    fn after(&self, node: Node) -> f64 {
        match tag(node) {
            "mi" => drawn(node)
                .and_then(|c| self.by_char.get(&c))
                .copied()
                .unwrap_or(0.0),
            "mover" | "munder" | "munderover" => children(node)
                .first()
                .map_or(0.0, |base| self.after_base(*base)),
            _ => 0.0,
        }
    }

    /// [`Corrections::after`] for a superscript's base, which can be a row: its last letter's.
    fn after_base(&self, base: Node) -> f64 {
        match tag(base) {
            "mrow" | "mstyle" => children(base)
                .last()
                .map_or(0.0, |last| self.after_base(*last)),
            _ => self.after(base),
        }
    }

    /// `node` written again with the room its letters need. `open` leaves off the room after its
    /// last letter, for the base of a script, which places its scripts itself.
    fn element(&self, node: Node, source: &str, open: bool) -> String {
        let whole = &source[node.range()];
        let inner = children(node);
        let (Some(first), Some(last)) = (inner.first(), inner.last()) else {
            return whole.to_owned();
        };
        let mut out = source[node.range().start..first.range().start].to_owned();
        let name = tag(node);
        // A root or a cell holds its last letter's room itself: its scripts see only a row's.
        let open = open && matches!(name, "mrow" | "mstyle");
        for (i, &child) in inner.iter().enumerate() {
            match name {
                _ if ROWS.contains(&name) => {
                    // The room after the last letter of a base belongs to its scripts, however
                    // deep in rows the letter stands.
                    let ends = i + 1 == inner.len();
                    out.push_str(&self.element(child, source, open && ends));
                    let room = match inner.get(i + 1) {
                        Some(&next) => !leads_slanted(next),
                        None => !open,
                    };
                    if room && self.after(child) > 0.0 {
                        out.push_str(&mspace(self.after(child)));
                    }
                }
                // The base as it stands: a subscript stays under its letter, and a superscript
                // brings the room itself (below).
                "msub" | "msup" | "msubsup" if i == 0 => {
                    out.push_str(&self.element(child, source, true));
                }
                "msup" | "msubsup" if i + 1 == inner.len() && self.after_base(inner[0]) > 0.0 => {
                    // The space is the superscript's own, so its em is the smaller one.
                    let lead = mspace(self.after_base(inner[0]) / self.script_scale);
                    let script = unspaced(self.alone(child, source), tag(child));
                    out.push_str(&format!("<mrow>{lead}{script}</mrow>"));
                }
                "msub" | "msup" | "msubsup" | "mfrac" | "mroot" => {
                    out.push_str(&self.alone(child, source));
                }
                // An accent's or a line's letters, whose room goes after the whole of it.
                "mover" | "munder" | "munderover" if i == 0 => {
                    out.push_str(&self.element(child, source, true));
                }
                // A sum's limits, a table's rows.
                _ => out.push_str(&self.element(child, source, false)),
            }
        }
        out.push_str(&source[last.range().end..node.range().end]);
        out
    }

    /// A child that is a whole script, or half a fraction: a letter alone there takes its room in
    /// a row of its own, as the parent holds a fixed number of children.
    fn alone(&self, node: Node, source: &str) -> String {
        let written = self.element(node, source, false);
        let em = self.after(node);
        if em > 0.0 {
            format!("<mrow>{written}{}</mrow>", mspace(em))
        } else {
            written
        }
    }
}

/// An operator moved into a row, `<mo>*</mo>` say, would take an operator's space on each side,
/// which it doesn't as a script: written with none, unless it says.
fn unspaced(written: String, tag: &str) -> String {
    if tag == "mo" && !written.contains("lspace") && !written.contains("rspace") {
        written.replacen("<mo", "<mo lspace=\"0\" rspace=\"0\"", 1)
    } else {
        written
    }
}

/// Reads the corrections from a WOFF2 font file.
fn read(woff2: &[u8]) -> Result<Corrections, String> {
    let tables = Tables::unpack(woff2)?;
    let head = tables.get("head")?;
    let em = u16_at(head, 18).filter(|em| *em > 0);
    let em = f64::from(em.ok_or("the math font's head table gives no size")?);
    let (scale, values) = corrections(tables.get("MATH")?)
        .ok_or("the math font's MATH table has no italics corrections this can read")?;
    let glyphs = Glyphs::of(tables.get("cmap")?)
        .ok_or("the math font's cmap table has no list of characters this can read")?;
    // The letters a formula is written in: Latin, Greek, the letterlike symbols and the
    // mathematical alphabets.
    let letters = ('A'..='\u{24F}')
        .chain('\u{370}'..='\u{3FF}')
        .chain('\u{2100}'..='\u{214F}')
        .chain('\u{1D400}'..='\u{1D7FF}')
        .filter(|c| c.is_alphabetic());
    let by_char: HashMap<char, f64> = letters
        .filter_map(|c| {
            let value = f64::from(*values.get(&glyphs.glyph(c)?)?) / em;
            (value > LEAST_EM).then_some((c, value))
        })
        .collect();
    if by_char.is_empty() || scale <= 0 {
        return Err("the math font's MATH table gives no letter a correction".to_owned());
    }
    Ok(Corrections {
        by_char,
        script_scale: f64::from(scale) / 100.0,
    })
}

/// The big-endian number `at` bytes into a table.
fn u16_at(table: &[u8], at: usize) -> Option<u16> {
    let bytes = table.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

/// [`u16_at`], signed: the format's `int16` and `FWORD`.
fn i16_at(table: &[u8], at: usize) -> Option<i16> {
    u16_at(table, at).map(u16::cast_signed)
}

/// [`u16_at`], four bytes long.
fn u32_at(table: &[u8], at: usize) -> Option<u32> {
    let high = u32::from(u16_at(table, at)?);
    Some(high << 16 | u32::from(u16_at(table, at.checked_add(2)?)?))
}

/// The part of a table that the 16-bit offset `at` bytes into it points to; an offset of 0 says
/// the part isn't there.
fn part(table: &[u8], at: usize) -> Option<&[u8]> {
    let offset = usize::from(u16_at(table, at)?);
    (offset > 0).then(|| table.get(offset..))?
}

/// A superscript's size against its base's, in percent, and each glyph's italics correction in the
/// font's units, from [the `MATH` table](https://learn.microsoft.com/en-us/typography/opentype/spec/math)
/// (*MATH Header*, *MathConstants*, *MathGlyphInfo* and *MathItalicsCorrectionInfo*).
fn corrections(math: &[u8]) -> Option<(i16, HashMap<u32, i16>)> {
    let scale = i16_at(part(math, 4)?, 0)?;
    let info = part(part(math, 6)?, 0)?;
    let glyphs = covered(part(info, 0)?)?;
    if glyphs.len() != usize::from(u16_at(info, 2)?) {
        return None;
    }
    let values = glyphs.into_iter().enumerate();
    let values = values.map(|(i, glyph)| Some((u32::from(glyph), i16_at(info, 4 + 4 * i)?)));
    Some((scale, values.collect::<Option<_>>()?))
}

/// The glyphs a [coverage table](https://learn.microsoft.com/en-us/typography/opentype/spec/chapter2#coverage-table)
/// lists, in its order.
fn covered(table: &[u8]) -> Option<Vec<u16>> {
    let count = usize::from(u16_at(table, 2)?);
    match u16_at(table, 0)? {
        1 => (0..count).map(|i| u16_at(table, 4 + 2 * i)).collect(),
        2 => {
            let mut glyphs = Vec::new();
            for i in 0..count {
                let (from, to) = (u16_at(table, 4 + 6 * i)?, u16_at(table, 6 + 6 * i)?);
                // Ranges come in the order of their glyphs, so a damaged one can't grow the list.
                if from > to || glyphs.last().is_some_and(|last| *last >= from) {
                    return None;
                }
                glyphs.extend(from..=to);
            }
            Some(glyphs)
        }
        _ => None,
    }
}

/// The glyph each character is drawn with, from [the `cmap` table](https://learn.microsoft.com/en-us/typography/opentype/spec/cmap):
/// its subtable of format 12, the one that reaches the mathematical alphabets past U+FFFF.
struct Glyphs {
    /// The first and last character of each run, and the first one's glyph.
    runs: Vec<(u32, u32, u32)>,
}

impl Glyphs {
    fn of(cmap: &[u8]) -> Option<Glyphs> {
        let table = (0..usize::from(u16_at(cmap, 2)?)).find_map(|i| {
            let table = cmap.get(usize::try_from(u32_at(cmap, 8 + 8 * i)?).ok()?..)?;
            (u16_at(table, 0)? == 12).then_some(table)
        })?;
        let count = usize::try_from(u32_at(table, 12)?).ok()?;
        // Read before it is counted on: a run is 12 bytes of the table.
        let runs = table.get(16..count.checked_mul(12)?.checked_add(16)?)?;
        let runs = runs.as_chunks::<12>().0.iter();
        let runs = runs.map(|run| Some((u32_at(run, 0)?, u32_at(run, 4)?, u32_at(run, 8)?)));
        Some(Glyphs {
            runs: runs.collect::<Option<_>>()?,
        })
    }

    fn glyph(&self, c: char) -> Option<u32> {
        let c = u32::from(c);
        let run = self.runs.iter().find(|run| (run.0..=run.1).contains(&c))?;
        run.2.checked_add(c - run.0)
    }
}

/// A WOFF2 file's tables ([the format](https://www.w3.org/TR/WOFF2/), sections 4 and 5).
struct Tables {
    /// Every table's bytes, one after another.
    bytes: Vec<u8>,
    /// Each table's tag, and its place in `bytes`.
    places: Vec<(String, std::ops::Range<usize>)>,
}

impl Tables {
    /// The tables of the format's list of known tags that this reads, by their numbers there.
    const KNOWN: [(u8, &'static str); 3] = [(0, "cmap"), (1, "head"), (31, "MATH")];

    fn unpack(file: &[u8]) -> Result<Tables, String> {
        let short = || "the math font's file ends early".to_owned();
        if file.get(..4) != Some(b"wOF2") {
            return Err("the math font isn't a WOFF2 file".to_owned());
        }
        let count = file.get(12..14).ok_or_else(short)?;
        let count = u16::from_be_bytes([count[0], count[1]]);
        let mut at = 48;
        let mut places = Vec::new();
        let mut end = 0;
        for _ in 0..count {
            let flags = *file.get(at).ok_or_else(short)?;
            at += 1;
            let (known, transform) = (flags & 0x3F, flags >> 6);
            let tag = if known == 0x3F {
                let tag = file.get(at..at + 4).ok_or_else(short)?;
                at += 4;
                String::from_utf8_lossy(tag).into_owned()
            } else {
                Self::KNOWN
                    .iter()
                    .find(|(number, _)| *number == known)
                    .map_or_else(
                        || format!("known table {known}"),
                        |(_, tag)| (*tag).to_owned(),
                    )
            };
            let mut length = base_128(file, &mut at).ok_or_else(short)?;
            // `glyf` and `loca`, 10 and 11, are transformed unless they say otherwise (3); any
            // other table only if it says so. A transformed table gives its length again.
            let transformed = match known {
                10 | 11 => transform != 3,
                _ => transform != 0,
            };
            if transformed {
                length = base_128(file, &mut at).ok_or_else(short)?;
            }
            let start = end;
            end = usize::checked_add(end, length).ok_or_else(short)?;
            places.push((tag, start..end));
        }
        let mut bytes = Vec::new();
        let mut packed = file.get(at..).ok_or_else(short)?;
        brotli_decompressor::BrotliDecompress(&mut packed, &mut bytes)
            .map_err(|err| format!("the math font's tables don't unpack: {err}"))?;
        if bytes.len() != end {
            return Err(format!(
                "the math font's tables are {} bytes, not the {end} its directory says",
                bytes.len()
            ));
        }
        Ok(Tables { bytes, places })
    }

    fn get(&self, tag: &str) -> Result<&[u8], String> {
        self.places
            .iter()
            .find(|(name, _)| name == tag)
            .and_then(|(_, place)| self.bytes.get(place.clone()))
            .ok_or_else(|| format!("the math font has no {tag} table"))
    }
}

/// A number written seven bits to a byte, the high bit set on all but the last.
fn base_128(file: &[u8], at: &mut usize) -> Option<usize> {
    let mut value = 0_usize;
    for _ in 0..5 {
        let byte = *file.get(*at)?;
        *at += 1;
        value = value << 7 | usize::from(byte & 0x7F);
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [`space`]'s answer with the class left off each space, once it's sure each has it.
    fn spaced(mathml: &str) -> String {
        let spaced = space(mathml).unwrap_or_else(|err| panic!("{err}"));
        let marked = format!("<mspace class=\"{CLASS}\" ");
        assert_eq!(
            spaced.matches("<mspace").count(),
            spaced.matches(&marked).count(),
            "{spaced}"
        );
        spaced.replace(&marked, "<mspace ")
    }

    #[test]
    fn firefox_which_adds_the_room_itself_gets_none_of_these_spaces() {
        let css = include_str!("../../../theme/hpr.css");
        let rule =
            format!("@supports (-moz-appearance: none) {{ mspace.{CLASS} {{ display: none; }} }}");
        assert!(css.contains(&rule), "theme/hpr.css holds `{rule}`");
    }

    #[test]
    fn the_corrections_are_the_font_s() {
        let font = read(FONT).expect("the committed font reads");
        // Read apart from this code, from the font's MATH table with fontTools 4.60.2.
        for (letter, em) in [
            ('V', 0.214),
            ('T', 0.148),
            ('F', 0.134),
            ('N', 0.106),
            ('f', 0.09),
        ] {
            assert_eq!(font.by_char.get(&italic(letter)), Some(&em), "{letter}");
        }
        assert_eq!(
            font.by_char.get(&'\u{1D47D}'),
            Some(&0.235),
            "bold italic V"
        );
        assert_eq!(
            font.by_char.get(&'f'),
            Some(&0.079),
            "an upright f leans too"
        );
        // An italic d's is 0.024 em: its ink stays inside its own width.
        assert_eq!(font.by_char.get(&italic('d')), None);
        assert_eq!(font.script_scale, 0.7);
    }

    #[test]
    fn the_font_s_tables_are_read_whole() {
        let tables = Tables::unpack(FONT).expect("the committed font unpacks");
        // fontTools 4.60.2 counts 406 corrections in this file too.
        let (scale, values) = corrections(tables.get("MATH").unwrap()).expect("a MATH table");
        assert_eq!((scale, values.len()), (70, 406));
        let glyphs = Glyphs::of(tables.get("cmap").unwrap()).expect("a list of characters");
        let v = glyphs.glyph(italic('V')).expect("an italic V");
        assert_eq!(values.get(&v), Some(&214));
        assert_eq!(glyphs.glyph('\u{10FFFF}'), None);
        // A table cut at any of its first 4,000 bytes is refused or read short, never a panic.
        for tag in ["MATH", "cmap"] {
            let table = tables.get(tag).unwrap();
            for end in 0..table.len().min(4000) {
                let _ = (corrections(&table[..end]), Glyphs::of(&table[..end]));
            }
        }
    }

    #[test]
    fn a_coverage_table_lists_glyphs_or_ranges_of_them() {
        let words = |words: &[u16]| -> Vec<u8> {
            words.iter().flat_map(|word| word.to_be_bytes()).collect()
        };
        assert_eq!(covered(&words(&[1, 3, 4, 7, 9])), Some(vec![4, 7, 9]));
        assert_eq!(
            covered(&words(&[2, 2, 4, 6, 0, 9, 9, 3])),
            Some(vec![4, 5, 6, 9])
        );
        for damaged in [
            &[1, 3, 4, 7][..],         // ends early
            &[2, 1, 6, 4, 0],          // a range that ends before it starts
            &[2, 2, 4, 6, 0, 6, 9, 3], // two that overlap
            &[3, 1, 4],                // a format there isn't
        ] {
            assert_eq!(covered(&words(damaged)), None, "{damaged:?}");
        }
    }

    #[test]
    fn a_superscript_clears_a_letter_that_leans() {
        assert_eq!(
            spaced("<math><msup><mi>V</mi><mn>2</mn></msup></math>"),
            "<math><msup><mi>V</mi><mrow><mspace width=\"0.306em\"/><mn>2</mn></mrow></msup></math>"
        );
        // One that doesn't lean past its width, and one upright by its attribute.
        for same in [
            "<math><msup><mi>x</mi><mn>2</mn></msup></math>",
            "<math><msup><mi mathvariant=\"normal\">V</mi><mn>2</mn></msup></math>",
            "<math><msup><mn>10</mn><mn>2</mn></msup></math>",
        ] {
            assert_eq!(spaced(same), same);
        }
    }

    #[test]
    fn a_subscript_stays_under_the_letter_and_its_superscript_moves() {
        // 0.214 em of the base's size is 0.306 of the superscript's, at 0.7 of it.
        assert_eq!(
            spaced("<math><msubsup><mi>V</mi><mn>0</mn><mn>2</mn></msubsup></math>"),
            "<math><msubsup><mi>V</mi><mn>0</mn><mrow><mspace width=\"0.306em\"/><mn>2</mn></mrow>\
             </msubsup></math>"
        );
        // A base two rows deep takes its room once.
        assert_eq!(
            spaced(
                "<math><msup><mrow><mn>2</mn><mrow><mi>V</mi></mrow></mrow><mn>2</mn></msup></math>"
            ),
            "<math><msup><mrow><mn>2</mn><mrow><mi>V</mi></mrow></mrow>\
             <mrow><mspace width=\"0.306em\"/><mn>2</mn></mrow></msup></math>"
        );
        // Under a root the room is the root's, with a script on it or not.
        assert_eq!(
            spaced("<math><msup><msqrt><mi>V</mi></msqrt><mn>2</mn></msup></math>"),
            "<math><msup><msqrt><mi>V</mi><mspace width=\"0.214em\"/></msqrt><mn>2</mn></msup></math>"
        );
        let subscript = "<math><msub><mi>V</mi><mn>0</mn></msub><mo>=</mo><mn>1</mn></math>";
        assert_eq!(spaced(subscript), subscript);
        // A script that is an operator keeps the space it has as one: none.
        assert!(
            spaced("<math><msubsup><mi>V</mi><mn>0</mn><mo>∗</mo></msubsup></math>")
                .contains("<mo lspace=\"0\" rspace=\"0\">∗</mo>")
        );
    }

    #[test]
    fn a_letter_that_leans_clears_what_is_upright_after_it() {
        let room = "<mspace width=\"0.214em\"/>";
        // The formula's end, a bracket, an operator, an upright name.
        assert_eq!(
            spaced("<math><mi>V</mi></math>"),
            format!("<math><mi>V</mi>{room}</math>")
        );
        for next in [
            "<mo stretchy=\"false\">)</mo>",
            "<mo>=</mo><mn>1</mn>",
            "<mi>ref</mi><mn>1</mn>",
        ] {
            assert_eq!(
                spaced(&format!("<math><mi>V</mi>{next}</math>")),
                format!("<math><mi>V</mi>{room}{next}</math>")
                    .replace("<mi>ref</mi>", "<mi>ref</mi><mspace width=\"0.079em\"/>")
            );
        }
        // Another slanted letter leans the same way, whatever scripts it carries.
        for next in ["<mi>x</mi>", "<msub><mi>x</mi><mn>0</mn></msub>"] {
            let same = format!("<math><mi>V</mi>{next}</math>");
            assert_eq!(spaced(&same), same);
        }
    }

    #[test]
    fn a_letter_alone_in_a_script_or_a_fraction_takes_a_row() {
        assert_eq!(
            spaced("<math><msub><mi>x</mi><mi>N</mi></msub></math>"),
            "<math><msub><mi>x</mi><mrow><mi>N</mi><mspace width=\"0.106em\"/></mrow></msub></math>"
        );
        let half = spaced("<math><mfrac><mi>T</mi><mi>m</mi></mfrac></math>");
        assert_eq!(
            half,
            "<math><mfrac><mrow><mi>T</mi><mspace width=\"0.148em\"/></mrow><mi>m</mi></mfrac></math>"
        );
    }

    #[test]
    fn a_row_or_an_accent_carries_its_last_letter_s_room_once() {
        // The accent stays centered over its letter; the room goes after both.
        assert_eq!(
            spaced("<math><mover accent=\"true\"><mi>V</mi><mo>˙</mo></mover></math>"),
            "<math><mover accent=\"true\"><mi>V</mi><mo>˙</mo></mover><mspace width=\"0.214em\"/></math>"
        );
        // A row under a bar, and a letter over a line: after the whole, alone or as a base.
        let letters = "<mrow><mi>M</mi><mi>V</mi></mrow><mo>‾</mo>";
        let room = "<mspace width=\"0.214em\"/>";
        for marked in [
            format!("<mover>{letters}</mover>"),
            "<munder><mi>V</mi><mo>_</mo></munder>".to_owned(),
        ] {
            assert_eq!(
                spaced(&format!("<math>{marked}</math>")),
                format!("<math>{marked}{room}</math>")
            );
            assert_eq!(
                spaced(&format!("<math><msup>{marked}<mn>2</mn></msup></math>")),
                format!(
                    "<math><msup>{marked}<mrow><mspace width=\"0.306em\"/><mn>2</mn></mrow></msup></math>"
                )
            );
        }
        // A sum's sign has none, whatever its limits.
        let sum = "<math><munder><mo>∑</mo><mi>i</mi></munder><mi>x</mi></math>";
        assert_eq!(spaced(sum), sum);
        // A row under a superscript: once, not once inside and once outside.
        let row = "<math><msup><mrow><mn>2</mn><mi>V</mi></mrow><mn>2</mn></msup></math>";
        assert_eq!(spaced(row).matches("<mspace").count(), 1, "{}", spaced(row));
    }

    #[test]
    fn a_damaged_font_is_an_error_and_not_a_panic() {
        assert!(read(b"not a font").is_err());
        for end in [4, 13, 30, 48, 60, 90, 2000, FONT.len() / 2] {
            assert!(read(&FONT[..end]).is_err(), "cut at {end} bytes");
        }
    }
}
