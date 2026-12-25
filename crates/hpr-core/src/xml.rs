//! A bound on XML text from outside, checked before it is parsed.
//!
//! The parser these crates read XML with, `roxmltree`, compares each attribute of a tag with the
//! tag's attributes before it, to refuse a repeated one. It gives each
//! tag that declares a namespace its own list of every namespace in scope there, and before its
//! release 0.21.3 it compared that list with itself. And it searches that list for the namespace of
//! every tag, and of every attribute with a prefix. A file of 380 KB kept release 0.21.1 busy for
//! over 40 s: 3,000 namespaces declared at the root, and one more on each of 20,000 tags. One of
//! 8.2 MB took 18 s: 9,999 at the root, and 800,000 tags that declare none. [`crowded_tag`] adds
//! that work up from the text alone, so that a reader can refuse the file first.

/// The most comparisons of names [`crowded_tag`] lets a file ask for: 100 million of up to 64 bytes
/// each, about a second's work. Of the XML files and parts at hand that are checked (`.ork`, `.orc`,
/// `.rse`, KML, GPX and a workbook's parts other than its sheets, which are read as a stream), the
/// most crowded tag holds 30 attributes, no tag has over 10 different namespaces in scope, and none
/// asks for 200,000 comparisons.
pub const MAX_COMPARISONS: u64 = 100_000_000;

/// The most namespaces in scope whose search counts for nothing. Up to here the work grows with the
/// text alone, so a long file of ordinary tags is never refused for its length.
const FREE_NAMESPACES: usize = 64;

/// How many bytes of a name one comparison is counted for: a longer name counts once more for each
/// 64 bytes, as two names that differ only at the end are compared to there.
const COMPARED_BYTES: usize = 64;

/// What a reader says of a file [`crowded_tag`] refuses, after naming the line.
pub const CROWDED: &str = "holds so many attributes or namespaces, or such long ones, or the tags \
                           up to it do, that checking their names against each other would take \
                           far too long";

/// The 1-based line of the tag at which the parser would pass [`MAX_COMPARISONS`], comparing the
/// names of attributes and namespaces; `None` if it wouldn't.
///
/// A tag of `a` attributes takes `a²/2` comparisons. Two more counts go by `n`, the namespaces in
/// scope there, its own and those of the elements it lies in. A tag that declares one is charged
/// `n²/2`. Every tag is charged `n` for its own name and for each attribute's, where `n` is over
/// 64. A name counts once for each 64 bytes of it and once more, a namespace's by its prefix and
/// its address together. That is at least the work of the parser's releases 0.21.1 and 0.21.3, and
/// far over the memory their lists take.
///
/// Attributes and namespaces are counted exactly in well-formed XML: comments, CDATA sections,
/// processing instructions and declarations are skipped, and a `>` or `=` inside a quoted value is
/// part of the value. In malformed text they are up to the fault, where the parser stops.
#[must_use]
pub fn crowded_tag(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let half_square = |count: usize| {
        // A count of parts of a text in memory: below 2⁶⁴, and its square is held at that.
        let count = count as u64;
        count.saturating_mul(count) / 2
    };
    let past = |from: usize, needle: &[u8]| {
        bytes[from..]
            .windows(needle.len())
            .position(|window| window == needle)
            .map_or(bytes.len(), |at| from + at + needle.len())
    };
    // How often a name of so many bytes counts.
    let weight = |bytes: usize| 1 + bytes / COMPARED_BYTES;
    let mut comparisons = 0_u64;
    // The namespaces in scope in each open element.
    let mut scopes: Vec<usize> = Vec::new();
    let mut index = 0;
    while let Some(offset) = bytes[index..].iter().position(|&byte| byte == b'<') {
        let start = index + offset;
        let rest = &bytes[start..];
        if rest.starts_with(b"<!--") {
            index = past(start + 4, b"-->");
        } else if rest.starts_with(b"<![CDATA[") {
            index = past(start + 9, b"]]>");
        } else if rest.starts_with(b"<?") {
            index = past(start + 2, b"?>");
        } else if rest.starts_with(b"</") {
            scopes.pop();
            index = past(start + 2, b">");
        } else if rest.starts_with(b"<!") {
            index = past(start + 2, b">");
        } else {
            let mut attributes = 0;
            let mut declared = 0;
            let mut name_from = start + 1;
            let mut value_from = start + 1;
            // The bytes of the name of the namespace whose address is being read.
            let mut namespace: Option<usize> = None;
            let mut quote = None;
            let mut end = bytes.len();
            for (at, &byte) in bytes.iter().enumerate().skip(start + 1) {
                match (quote, byte) {
                    (None, b'"' | b'\'') => {
                        quote = Some(byte);
                        value_from = at + 1;
                    }
                    (Some(open), _) if byte == open => {
                        if let Some(name) = namespace.take() {
                            declared += weight(name + at - value_from);
                        }
                        quote = None;
                        name_from = at + 1;
                    }
                    (Some(_), _) => {}
                    (None, b'=') => {
                        let name = bytes[name_from..at].trim_ascii();
                        attributes += weight(name.len());
                        namespace =
                            (name == b"xmlns" || name.starts_with(b"xmlns:")).then_some(name.len());
                    }
                    (None, b'>') => {
                        end = at;
                        break;
                    }
                    // The first blank ends the tag's own name.
                    (None, _) if name_from == start + 1 && byte.is_ascii_whitespace() => {
                        name_from = at;
                    }
                    (None, _) => {}
                }
            }
            let in_scope = scopes.last().copied().unwrap_or(0) + declared;
            comparisons = comparisons.saturating_add(half_square(attributes));
            if declared > 0 {
                comparisons = comparisons.saturating_add(half_square(in_scope));
            }
            if in_scope > FREE_NAMESPACES {
                // Both are counts of parts of a text in memory.
                let searched = (attributes as u64 + 1).saturating_mul(in_scope as u64);
                comparisons = comparisons.saturating_add(searched);
            }
            if comparisons > MAX_COMPARISONS {
                let lines = bytes[..start].iter().filter(|&&byte| byte == b'\n').count();
                return Some(lines + 1);
            }
            if bytes[end - 1] != b'/' {
                scopes.push(in_scope);
            }
            index = (end + 1).min(bytes.len());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `count` attributes, or namespace declarations with the prefix `xmlns:`.
    fn named(prefix: &str, count: usize) -> String {
        (0..count)
            .map(|index| format!(" {prefix}a{index}=\"\""))
            .collect()
    }

    #[test]
    fn a_tag_of_many_attributes_is_crowded_at_the_square_of_their_count() {
        // 14,142² / 2 is 99,998,082, and 14,143² / 2 is 100,012,224.
        let tag = |count: usize| format!("<a>\n\n<b{}/></a>", named("", count));
        assert_eq!(crowded_tag(&tag(14_142)), None);
        assert_eq!(crowded_tag(&tag(14_143)), Some(3));
        // Two tags of 10,000 ask for 50 million each, a third for 50 million more.
        let several = |tags: usize| format!("<a>{}</a>", tag(10_000).repeat(tags));
        assert_eq!(crowded_tag(&several(2)), None);
        assert_eq!(crowded_tag(&several(3)), Some(7));
    }

    #[test]
    fn a_declaration_counts_every_namespace_in_scope() {
        // The root's 1,000 ask for 500,000 comparisons as attributes, as many as namespaces, and
        // 1,001,000 to find the names' own: 2,001,000. Each inner tag declares one more, so asks
        // for 501,000 and 2 × 1,001 to find its own: 503,002. The 195th passes 100 million.
        let root = named("xmlns:", 1_000);
        let tags =
            |root: &str, inner: &str, count: usize| format!("<a{root}>{}</a>", inner.repeat(count));
        assert_eq!(crowded_tag(&tags(&root, "\n<b xmlns='u'/>", 194)), None);
        assert_eq!(
            crowded_tag(&tags(&root, "\n<b xmlns='u'/>", 300)),
            Some(196)
        );
        // A tag that declares none asks for 1,000 for its name and as many for its attribute's: the
        // 49,000th passes.
        assert_eq!(crowded_tag(&tags(&root, "\n<b c='u'></b>", 48_999)), None);
        assert_eq!(
            crowded_tag(&tags(&root, "\n<b c='u'></b>", 60_000)),
            Some(49_001)
        );
        // With 64 in scope, a long file of such tags passes; with one more, it doesn't.
        let few = |count: usize| tags(&named("xmlns:", count), "<b c='u'/>", 800_000);
        assert_eq!(crowded_tag(&few(64)), None);
        assert_eq!(crowded_tag(&few(65)), Some(1));
        // One closed is out of scope for those after it.
        let beside = format!("<a>{}</a>", format!("<b{root}></b>").repeat(45));
        assert_eq!(crowded_tag(&beside), None);
        let within = format!("{}{}", format!("<b{root}>").repeat(45), "</b>".repeat(45));
        assert_eq!(crowded_tag(&within), Some(1));
    }

    /// Names that differ only at the end are compared to there, so a long one counts for more: an
    /// attribute's, and a namespace's address, which the parser compares for two attributes of one
    /// name under two prefixes.
    #[test]
    fn a_long_name_counts_for_its_length() {
        // 640 bytes count 11 times: 1,000 such names ask for 11,000² / 2, or 60.5 million.
        let long = |count: usize| -> String {
            let names = (0..count).map(|index| format!(" {}{index:04}=''", "a".repeat(636)));
            format!("<a\n{}/>", names.collect::<String>())
        };
        assert_eq!(crowded_tag(&long(1_000)), None);
        assert_eq!(crowded_tag(&long(2_000)), Some(1));
        // Two addresses of 64,000 bytes, 1,001 each: the root asks for 2,010,010, and each tag in
        // it for 3 × 2,002 and 2. The 16,310th passes 100 million.
        let address = "u".repeat(63_999);
        let twins = |count: usize| {
            let tags = "\n<b p:a='' q:a=''/>".repeat(count);
            format!("<a xmlns:p='{address}v' xmlns:q='{address}w'>{tags}</a>")
        };
        assert_eq!(crowded_tag(&twins(16_309)), None);
        assert_eq!(crowded_tag(&twins(16_400)), Some(16_311));
    }

    #[test]
    fn only_a_tags_own_attributes_count() {
        let many = named("", 20_000);
        for text in [
            format!("<a><!-- <b{many}/> --></a>"),
            format!("<a><![CDATA[<b{many}/>]]></a>"),
            format!("<?b{many}?><a/>"),
            format!("<a>{many}</a>"),
            format!("<a b='{}'/>", "c=d > e=f ".repeat(20_000)),
            String::new(),
            "<".to_owned(),
            "<a".to_owned(),
            "<a b='".to_owned(),
            "</a></a><b>".to_owned(),
            "<!-- unclosed".to_owned(),
        ] {
            assert_eq!(crowded_tag(&text), None, "{}", &text[..text.len().min(40)]);
        }
        // `xmlns` is a declaration by its whole name, however it is spaced.
        let spaced = "<b xmlns = 'u'  xmlns:c\t=\n\"v\" xmlnsd='w'>";
        let deep = spaced.repeat(1_200);
        // Two a tag, each tag in the one before: Σ (2k)²/2 + 3²/2, and 4 × 2k from the 33rd tag on,
        // passes 100 million at k = 529.
        assert!(crowded_tag(&deep).is_some());
        assert_eq!(crowded_tag(&spaced.repeat(529)), Some(529));
        assert_eq!(crowded_tag(&spaced.repeat(528)), None);
    }
}
