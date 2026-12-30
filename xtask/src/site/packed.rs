//! The search index as the site serves it: packed small, with the script that unpacks it (#1522,
//! ADR-481).
//!
//! mdBook's `searchindex.js` holds a tree with a node for each letter of each word, most of whose
//! nodes hold nothing, beside every section's text. [`pack`] writes the same index as lists and
//! numbers:
//!
//! - **The text.** Every word of the guide once, the commonest first, and each section as its
//!   words' places in that list.
//! - **The words a search looks up.** Each field's stems, sorted, each written as how many letters
//!   it shares with the one before and the rest of it; and the sections that use it, as steps from
//!   one to the next, with how often.
//!
//! `search-unpack.js`, at the head of the file, turns them back into the object mdBook's script
//! loads, so that script, and every search, stays as it was. Nothing is left out:
//! [`super::searched`] unpacks the file in Chrome and compares the whole object with the index
//! that was packed.
//!
//! A number is written in base 30 with 90 characters that need no escape in a JavaScript string:
//! the first 60 end a number, the other 30 say that another digit follows.

use std::collections::{BTreeMap, HashMap};

use serde_json::{Map, Value, json};

use super::search::{FIELDS, shortened};

/// The script that unpacks the index, as [`pack`] puts it at the head of the file.
const UNPACK: &str = include_str!("search-unpack.js");

/// The digits: ASCII's printable characters but the space and the four a string would escape or
/// that read as something else in one (`"`, `'`, `\`, `` ` ``).
const DIGITS: &str =
    "!#$%&()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_abcdefghijklmnopqrstuvwxyz{|}~";
/// The digits that end a number, and those that carry on.
const ENDS: usize = 60;
const CARRIES: usize = 30;

/// `root`, mdBook's index with its postings rebuilt, as the file the site serves.
pub(super) fn pack(root: &Value) -> Result<String, String> {
    let sections = list(root, "/doc_urls")?.len();
    let docs = object(root, "/index/documentStore/docs")?;
    let mut titles = Vec::with_capacity(sections);
    let mut crumbs = Vec::with_capacity(sections);
    let mut bodies = Vec::with_capacity(sections);
    for section in 0..sections {
        let doc = docs
            .get(&section.to_string())
            .ok_or_else(|| format!("the search index stores no text for section {section}"))?;
        let text = |field: &str| {
            doc.get(field)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("the search index's section {section} has no `{field}`"))
        };
        titles.push(text("title")?);
        crumbs.push(text("breadcrumbs")?);
        bodies.push(text("body")?);
    }
    let (words, texts) = pack_texts(&bodies);
    let mut stems = Map::new();
    let mut uses = Map::new();
    for field in FIELDS {
        let node = root
            .pointer(&format!("/index/index/{field}/root"))
            .ok_or_else(|| format!("the search index has no `{field}` postings"))?;
        let (list, numbers) = pack_field(node)?;
        stems.insert(field.to_owned(), list.into());
        uses.insert(field.to_owned(), numbers.into());
    }
    // What is small stays as it was: the options, and the index's own settings.
    let mut rest = root.as_object().cloned().unwrap_or_default();
    let mut index = rest
        .remove("index")
        .and_then(|index| index.as_object().cloned())
        .ok_or("the search index has no `index`")?;
    index.remove("index");
    let store = index.remove("documentStore").unwrap_or_default();
    let packed = json!({
        "digits": DIGITS, "words": words, "texts": texts, "titles": titles, "crumbs": crumbs,
        "stems": stems, "uses": uses, "rest": rest, "index": index, "save": store["save"],
    });
    let json = serde_json::to_string(&packed)
        .map_err(|err| format!("could not write the packed search index: {err}"))?;
    Ok(format!(
        "window.search = Object.assign(window.search, ({})(JSON.parse('{}')));\n",
        script(UNPACK),
        super::search::escape(&json)
    ))
}

/// The unpacking script without its comment lines and indents, as every reader who searches
/// downloads it.
fn script(source: &str) -> String {
    let lines: Vec<&str> = source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .collect();
    lines.join("\n")
}

/// The sections' texts as a list of their words, the commonest first, and each text as its words'
/// places in it, from 1, with 0 at each line's end. A word is what stands between two spaces,
/// however written, nothing included, so any text comes back whole.
fn pack_texts(bodies: &[&str]) -> (String, String) {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for word in bodies
        .iter()
        .flat_map(|body| body.split('\n'))
        .flat_map(|line| line.split(' '))
    {
        *counts.entry(word).or_default() += 1;
    }
    let mut words: Vec<(&str, usize)> = counts.into_iter().collect();
    // Words as common as each other stay in their own order, so the file is the same every time.
    words.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    let places: HashMap<&str, usize> = words
        .iter()
        .enumerate()
        .map(|(place, &(word, _))| (word, place + 1))
        .collect();
    let texts: Vec<String> = bodies
        .iter()
        .map(|body| {
            let mut out = String::new();
            for (i, line) in body.split('\n').enumerate() {
                if i > 0 {
                    number(0, &mut out);
                }
                for word in line.split(' ') {
                    number(places[word], &mut out);
                }
            }
            out
        })
        .collect();
    let words: Vec<&str> = words.into_iter().map(|(word, _)| word).collect();
    (words.join(" "), texts.join(" "))
}

/// A field's tree of letters as its stems and their uses.
fn pack_field(root: &Value) -> Result<(String, String), String> {
    let mut stems: BTreeMap<Vec<char>, Vec<(usize, usize)>> = BTreeMap::new();
    gather(root, &mut Vec::new(), &mut stems)?;
    // The unpacking script would read one empty stem in it, not none.
    if stems.is_empty() {
        return Err("a field of the search index has no words, which the site can't pack".into());
    }
    let mut list = Vec::with_capacity(stems.len());
    let mut uses = String::new();
    let mut before: &[char] = &[];
    for (stem, sections) in &stems {
        let shared = stem.iter().zip(before).take_while(|(a, b)| a == b).count();
        // One digit says how many, so 89 at most. mdBook leaves out words over 80 bytes.
        if shared >= DIGITS.len() {
            return Err(format!(
                "two of the search index's stems share their first {shared} letters, more than \
                 the site can pack"
            ));
        }
        let mut entry = String::from(digit(shared));
        entry.extend(&stem[shared..]);
        list.push(entry);
        before = stem;
        number(sections.len(), &mut uses);
        let mut next = 0;
        for &(section, count) in sections {
            let again = usize::from(count > 1);
            number((section - next) * 2 + again, &mut uses);
            if count > 1 {
                number(count - 2, &mut uses);
            }
            next = section + 1;
        }
    }
    Ok((list.join(" "), uses))
}

/// Every stem under a node of the tree, with the sections that use it in order and its count in
/// each.
fn gather(
    node: &Value,
    stem: &mut Vec<char>,
    stems: &mut BTreeMap<Vec<char>, Vec<(usize, usize)>>,
) -> Result<(), String> {
    let odd = |what: &str| format!("the search index's tree has {what}, which the site can't pack");
    let map = node
        .as_object()
        .ok_or_else(|| odd("a node with no letters"))?;
    for (key, child) in map {
        match key.as_str() {
            "df" => {}
            "docs" => {
                let mut sections = Vec::new();
                for (section, posting) in child.as_object().ok_or_else(|| odd("no sections"))? {
                    let section = section
                        .parse()
                        .map_err(|_| odd("a section with no number"))?;
                    let weight = posting["tf"].as_f64().ok_or_else(|| odd("no weight"))?;
                    let count = (weight * weight).round();
                    // The unpacking script works the weight out again from the count.
                    if count < 1.0 || shortened(count.sqrt()) != posting["tf"] {
                        return Err(odd("a weight that isn't a count's square root"));
                    }
                    sections.push((section, count as usize));
                }
                sections.sort_unstable();
                if !sections.is_empty() {
                    if stem.is_empty() || stem.contains(&' ') {
                        return Err(odd("a stem with a space in it, or none"));
                    }
                    stems.insert(stem.clone(), sections);
                }
            }
            letter => {
                let mut letters = letter.chars();
                let (Some(one), None) = (letters.next(), letters.next()) else {
                    return Err(odd("a node of more than one letter"));
                };
                stem.push(one);
                gather(child, stem, stems)?;
                stem.pop();
            }
        }
    }
    Ok(())
}

fn digit(value: usize) -> char {
    char::from(DIGITS.as_bytes()[value])
}

/// Writes `value` after `out`'s numbers, its smallest digit first.
fn number(mut value: usize, out: &mut String) {
    while value >= ENDS {
        value -= ENDS;
        out.push(digit(ENDS + value % CARRIES));
        value /= CARRIES;
    }
    out.push(digit(value));
}

fn list<'a>(root: &'a Value, at: &str) -> Result<&'a Vec<Value>, String> {
    root.pointer(at)
        .and_then(Value::as_array)
        .ok_or_else(|| format!("the search index has no list at `{at}`"))
}

fn object<'a>(root: &'a Value, at: &str) -> Result<&'a Map<String, Value>, String> {
    root.pointer(at)
        .and_then(Value::as_object)
        .ok_or_else(|| format!("the search index has no object at `{at}`"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tree with `stems` and, for each, its sections and counts.
    fn tree(stems: &[(&str, &[(usize, u32)])]) -> Value {
        let mut root = json!({ "df": 0, "docs": {} });
        for (stem, sections) in stems {
            let mut node = &mut root;
            for letter in stem.chars() {
                node = &mut node[letter.to_string()];
                if node.is_null() {
                    *node = json!({ "df": 0, "docs": {} });
                }
            }
            node["df"] = json!(sections.len());
            for &(section, count) in *sections {
                node["docs"][section.to_string()] =
                    json!({ "tf": shortened(f64::from(count).sqrt()) });
            }
        }
        root
    }

    fn written(value: usize) -> String {
        let mut out = String::new();
        number(value, &mut out);
        out
    }

    /// The numbers in `text`, read as `search-unpack.js` reads them.
    fn read(text: &str) -> Vec<usize> {
        let (mut out, mut sum, mut worth) = (Vec::new(), 0, 1);
        for c in text.chars() {
            let digit = DIGITS.find(c).unwrap();
            sum += digit * worth;
            if digit < ENDS {
                out.push(sum);
                (sum, worth) = (0, 1);
            } else {
                worth *= CARRIES;
            }
        }
        out
    }

    #[test]
    fn the_digits_are_ninety_that_a_script_s_string_needs_no_escape_for() {
        let distinct: std::collections::BTreeSet<char> = DIGITS.chars().collect();
        assert_eq!((DIGITS.len(), distinct.len()), (90, 90));
        assert_eq!(ENDS + CARRIES, 90);
        assert!(
            DIGITS
                .chars()
                .all(|c| c.is_ascii_graphic() && !"\"'\\`".contains(c))
        );
    }

    #[test]
    fn numbers_take_one_digit_up_to_59_and_read_back() {
        assert_eq!(
            (written(0), written(1), written(59)),
            ("!".into(), "#".into(), "_".into())
        );
        // 60 is 60 + 0 × 30 and 61 is 61 + 0 × 30: the first digit carries on, the second ends.
        assert_eq!(
            (written(60), written(61), written(90)),
            ("a!".into(), "b!".into(), "a#".into())
        );
        let mut all = String::new();
        let values: Vec<usize> = (0..5000).chain([1_000_000, 123_456_789]).collect();
        for &value in &values {
            number(value, &mut all);
        }
        assert_eq!(read(&all), values);
    }

    #[test]
    fn a_text_is_its_words_places_with_the_commonest_first() {
        // `b` three times, `a` twice; the double space holds an empty word, once.
        let (words, texts) = pack_texts(&["b a  b", "a\nb", ""]);
        // Two empty words: the double space's and the empty text's. As common as `a`, so first.
        assert_eq!(words, "b  a");
        let numbers: Vec<Vec<usize>> = texts.split(' ').map(read).collect();
        assert_eq!(numbers, [vec![1, 3, 2, 1], vec![3, 0, 1], vec![2]]);
    }

    #[test]
    fn stems_share_their_starts_and_sections_are_steps() {
        let node = tree(&[
            ("fin", &[(0, 1), (3, 2), (4, 5)]),
            ("fine", &[(7, 1)]),
            ("drag", &[(2, 1)]),
            ("fr\u{e9}", &[(1, 1)]),
        ]);
        let (stems, uses) = pack_field(&node).unwrap();
        // How many letters each shares with the one before (`!` 0, `#` 1, `%` 3), then the rest.
        assert_eq!(stems, "!drag !fin %e #r\u{e9}");
        assert_eq!(
            read(&uses),
            [
                1, 4, // drag: section 2, once
                3, 0, 5, 0, 1, 3, // fin: 0 once; 3, two past the next, twice; 4, five times
                1, 14, // fine: 7
                1, 2, // fré: 1
            ]
        );
    }

    #[test]
    fn what_the_site_could_not_unpack_is_refused() {
        let refused = |node: &Value| pack_field(node).unwrap_err();
        let mut node = tree(&[("a", &[(0, 2)])]);
        assert!(pack_field(&node).is_ok());
        node["a"]["docs"]["0"]["tf"] = json!(1.5);
        assert!(refused(&node).contains("a count's square root"));
        node["a"]["docs"] = json!({ "x": { "tf": 1 } });
        assert!(refused(&node).contains("a section with no number"));
        assert!(refused(&tree(&[("a b", &[(0, 1)])])).contains("a space in it"));
        assert!(refused(&tree(&[("", &[(0, 1)])])).contains("or none"));
        assert!(refused(&tree(&[])).contains("has no words"));
        assert!(refused(&json!({ "ab": { "docs": {} } })).contains("more than one letter"));
        let (long, longer) = ("x".repeat(89), "x".repeat(90));
        assert!(pack_field(&tree(&[(&long, &[(0, 1)]), (&longer, &[(0, 1)])])).is_ok());
        let longest = "x".repeat(91);
        assert!(
            refused(&tree(&[(&longer, &[(0, 1)]), (&longest, &[(0, 1)])]))
                .contains("share their first 90 letters")
        );
    }

    #[test]
    fn the_unpacking_script_ships_without_its_comments() {
        let short = script(UNPACK);
        assert!(short.starts_with("function unpack(packed) {"), "{short}");
        assert!(
            short
                .lines()
                .all(|line| !line.starts_with("//") && line == line.trim())
        );
        assert!(short.contains("while (read.more()) {"));
    }
}
