//! Ejection delays: the time from the burn's end to the ejection charge, or none for a plugged motor.
//!
//! Motor files and catalogs write a motor's available delays as one string. The RASP spec gives
//! "delays separated by dashes", with `0` for an ejection charge with no delay and `P` for plugged
//! (`docs/format/eng.md`). Real files also use commas, a trailing `P`, and `100` or `1000` as
//! plugged markers; checked against ThrustCurve.org's metadata, `100` and `1000` nearly always mean
//! plugged, and so does `0` more often than not (counts in `docs/format/eng.md` and `rse.md`). So
//! this reader:
//!
//! - splits on `-` and `,`, dropping empty pieces with a warning;
//! - reads `P` (either case), `100` and `1000` as [`Delay::Plugged`];
//! - reads `0` as [`Delay::ZeroOrPlugged`], with a warning, so that it can't become an ejection at
//!   burnout without a decision;
//! - reads other numbers as [`Delay::Seconds`].
//!
//! The raw string stays in the file model so writers reproduce it exactly; physics should prefer
//! the catalog's delays.

use serde::{Deserialize, Serialize};

use crate::text::{NOTHING_DEPENDS, WarningKind};

/// How a flight reads a listed delay of 0, and how to choose (#952): a motor file's delays are
/// never flown. `hpr::Motor::from_eng`, `from_rse` and `from_catalog` leave the delay unset, and
/// `hpr sim --motor` flies it so unless `--delay` sets it, so no motor charge fires, as for a
/// plugged motor: `hpr::ork::recovery` deploys no device on an ejection charge it doesn't have,
/// and a flight refuses a device set to fire on one (`hpr_sim::Trigger::MotorDelay`). A delay of
/// 0 s (`hpr sim --delay 0`, `Motor::with_delay_s(0.0)`, Python's `delay_s=0`) fires the charge
/// at burnout.
pub(crate) const ZERO_FLOWN: &str = "A motor file's delays aren't flown: with none chosen, no \
                                    motor charge fires, as if plugged. For a charge at burnout, \
                                    choose a delay of 0 (`hpr sim --delay 0`, or `delay_s=0` in \
                                    Python)";

/// The most warnings [`DelayList::parse`] writes out one by one; the rest are counted, at most one
/// more warning for each kind. Of the bundled catalog's 1,004 delay strings, the most pieces one has
/// is 11 and the most warnings one gives is 2 (`the_bounds_cut_no_catalog_delay_string` prints
/// them).
pub const MAX_DELAY_WARNINGS: usize = 8;

/// The most characters of a delay string, or of one piece of it, a warning quotes; a longer one
/// is cut, and the warning says how long it was. The longest of the bundled catalog's 1,004 delay
/// strings is 30 characters (`8-9-10-11-12-13-14-15-16-17-18`;
/// `the_bounds_cut_no_catalog_delay_string` prints it).
pub const MAX_QUOTED_CHARS: usize = 40;

/// `text` quoted as Rust's `{:?}` does, cut to [`MAX_QUOTED_CHARS`] characters with its length
/// in characters when it is longer.
fn shortened(text: &str) -> String {
    let count = text.chars().count();
    if count <= MAX_QUOTED_CHARS {
        format!("{text:?}")
    } else {
        let head: String = text.chars().take(MAX_QUOTED_CHARS).collect();
        format!("{head:?}… ({count} characters)")
    }
}

/// One available delay setting. Serialized with a `kind` tag and the seconds as `value`:
/// `{"kind":"seconds","value":6.0}`, `{"kind":"plugged"}`.
// Read back by hand, from exactly those objects ([`DelayVisitor`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
#[non_exhaustive]
#[serde(deny_unknown_fields)]
pub enum Delay {
    /// The ejection charge fires this many seconds after the burn ends, where the thrust last falls
    /// to 5% of its peak ([`crate::SolidMotor::burn_end_s`]), and no sooner than burnout: positive,
    /// or zero where a file says so plainly, as a `.ork` does for a charge at burnout
    /// (`hpr_io::ork`).
    Seconds(f64),
    /// No ejection charge: the forward closure is plugged.
    Plugged,
    /// A `0`: the RASP spec means an ejection charge at burnout, but most files mean plugged
    /// (`docs/format/eng.md`). The user or the catalog has to settle which.
    ZeroOrPlugged,
}

impl<'de> Deserialize<'de> for Delay {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(DelayVisitor)
    }
}

/// Reads a [`Delay`] from exactly the objects its JSON Schema takes: a `value` beside `plugged` or
/// `zero_or_plugged`, even `null`, is refused, as is a `[kind, value]` array. serde's derived
/// reader for an adjacently tagged enum takes both.
struct DelayVisitor;

impl<'de> serde::de::Visitor<'de> for DelayVisitor {
    type Value = Delay;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a delay: an object with a \"kind\", and a \"value\" for \"seconds\"")
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Delay, A::Error> {
        use serde::de::Error;
        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum Key {
            Kind,
            Value,
        }
        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum Kind {
            Seconds,
            Plugged,
            ZeroOrPlugged,
        }
        // The value can come before the kind, so it is read as a number or `null` and judged once
        // both are in: `Some(None)` is a `"value": null`.
        let (mut kind, mut value): (Option<Kind>, Option<Option<f64>>) = (None, None);
        while let Some(key) = map.next_key::<Key>()? {
            match key {
                Key::Kind if kind.is_some() => return Err(A::Error::duplicate_field("kind")),
                Key::Kind => kind = Some(map.next_value()?),
                Key::Value if value.is_some() => return Err(A::Error::duplicate_field("value")),
                Key::Value => value = Some(map.next_value()?),
            }
        }
        match (kind, value) {
            (None, _) => Err(A::Error::missing_field("kind")),
            (Some(Kind::Seconds), Some(Some(seconds))) => Ok(Delay::Seconds(seconds)),
            (Some(Kind::Seconds), Some(None)) => Err(A::Error::invalid_type(
                serde::de::Unexpected::Unit,
                &"the seconds, a number",
            )),
            (Some(Kind::Seconds), None) => Err(A::Error::missing_field("value")),
            (Some(Kind::Plugged | Kind::ZeroOrPlugged), Some(_)) => Err(A::Error::custom(
                "a \"value\" is given, which only a \"seconds\" delay has",
            )),
            (Some(Kind::Plugged), None) => Ok(Delay::Plugged),
            (Some(Kind::ZeroOrPlugged), None) => Ok(Delay::ZeroOrPlugged),
        }
    }
}

/// A delay string read into settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DelayList {
    /// The settings in the order written (some files list them longest first).
    pub delays: Vec<Delay>,
    /// Problems found while reading: an empty or unreadable piece ([`WarningKind::Dropped`], and
    /// left out of `delays`), or an ambiguous `0` ([`WarningKind::Unusual`], kept as
    /// [`Delay::ZeroOrPlugged`]).
    pub warnings: Vec<DelayWarning>,
}

/// A problem found while reading a delay string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DelayWarning {
    /// Whether a piece was left out.
    pub kind: WarningKind,
    /// What was found.
    pub message: String,
}

impl DelayList {
    /// Reads a delay string such as `6-10-14`, `5,8,11`, `P`, `6-10-14-P` or `1000`. Any number
    /// equal to 100 or 1000 (`1000.` too) is a plugged marker.
    ///
    /// A file's delay string is someone else's text, so the warnings are bounded: each quotes at
    /// most [`MAX_QUOTED_CHARS`] characters of the string or a piece, and past
    /// [`MAX_DELAY_WARNINGS`] the rest are counted, one more warning for each kind, instead of
    /// written. (Each warning once quoted the whole string, so a string of n dashes gave n
    /// warnings of n bytes each, memory and time as n², #1234.)
    pub fn parse(raw: &str) -> Self {
        let mut delays = Vec::new();
        let mut warnings = Vec::new();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Self { delays, warnings };
        }
        let quoted = shortened(raw);
        // The pieces past the cap, counted by kind: left out, and 0s kept as zero-or-plugged.
        let (mut more_dropped, mut more_zeros) = (0usize, 0usize);
        let mut warn = |kind: WarningKind, message: &dyn Fn() -> String| {
            if warnings.len() < MAX_DELAY_WARNINGS {
                warnings.push(DelayWarning {
                    kind,
                    message: message(),
                });
            } else if kind == WarningKind::Dropped {
                more_dropped += 1;
            } else {
                more_zeros += 1;
            }
        };
        for piece in trimmed.split(['-', ',']) {
            let piece = piece.trim();
            match piece {
                "" => warn(WarningKind::Dropped, &|| {
                    format!("an empty delay in {quoted} was left out, and {NOTHING_DEPENDS}")
                }),
                "P" | "p" => delays.push(Delay::Plugged),
                _ => match piece.parse::<f64>() {
                    Ok(marker) if marker == 100.0 || marker == 1000.0 => {
                        delays.push(Delay::Plugged)
                    }
                    Ok(0.0) => {
                        warn(WarningKind::Unusual, &|| {
                            format!(
                                "delay 0 in {quoted} is ambiguous: the RASP spec means an \
                                 ejection charge at burnout, but files mostly mean plugged. \
                                 {ZERO_FLOWN}"
                            )
                        });
                        delays.push(Delay::ZeroOrPlugged);
                    }
                    Ok(seconds) if seconds.is_finite() && seconds > 0.0 => {
                        delays.push(Delay::Seconds(seconds));
                    }
                    _ => warn(WarningKind::Dropped, &|| {
                        format!(
                            "unreadable delay {} in {quoted} was left out, and {NOTHING_DEPENDS}",
                            shortened(piece)
                        )
                    }),
                },
            }
        }
        if more_dropped > 0 {
            warnings.push(DelayWarning {
                kind: WarningKind::Dropped,
                message: format!(
                    "{more_dropped} more empty or unreadable delays in {quoted} were left out, \
                     and {NOTHING_DEPENDS}"
                ),
            });
        }
        if more_zeros > 0 {
            warnings.push(DelayWarning {
                kind: WarningKind::Unusual,
                message: format!(
                    "{more_zeros} more delays of 0 in {quoted} are ambiguous: the RASP spec means \
                     an ejection charge at burnout, but files mostly mean plugged. {ZERO_FLOWN}"
                ),
            });
        }
        Self { delays, warnings }
    }

    /// Whether any setting is plugged ([`Delay::Plugged`]; an ambiguous `0` doesn't count).
    pub fn has_plugged(&self) -> bool {
        self.delays.contains(&Delay::Plugged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_lists_and_markers() {
        let list = DelayList::parse("6-10-14");
        assert_eq!(
            list.delays,
            [
                Delay::Seconds(6.0),
                Delay::Seconds(10.0),
                Delay::Seconds(14.0)
            ]
        );
        assert!(list.warnings.is_empty());
        assert_eq!(DelayList::parse("P").delays, [Delay::Plugged]);
        assert_eq!(DelayList::parse("1000.").delays, [Delay::Plugged]);
        assert_eq!(DelayList::parse("100.0").delays, [Delay::Plugged]);
        assert_eq!(DelayList::parse(" p ").delays, [Delay::Plugged]);
        assert_eq!(
            DelayList::parse("10,14,1000").delays,
            [Delay::Seconds(10.0), Delay::Seconds(14.0), Delay::Plugged]
        );
        assert!(DelayList::parse("").delays.is_empty());
        assert!(!DelayList::parse("6").has_plugged());
    }

    #[test]
    fn serde_form_is_tagged() {
        let delays = [Delay::Seconds(6.0), Delay::Plugged, Delay::ZeroOrPlugged];
        let json = serde_json::to_string(&delays).unwrap();
        assert_eq!(
            json,
            r#"[{"kind":"seconds","value":6.0},{"kind":"plugged"},{"kind":"zero_or_plugged"}]"#
        );
        assert_eq!(serde_json::from_str::<Vec<Delay>>(&json).unwrap(), delays);
        // The value may come first.
        assert_eq!(
            serde_json::from_str::<Delay>(r#"{"value":4.5,"kind":"seconds"}"#).unwrap(),
            Delay::Seconds(4.5)
        );
    }

    /// Only the objects the JSON Schema takes are read (issue #253): serde's derived reader took
    /// `"value": null` beside a unit kind, and a `[kind, value]` array.
    #[test]
    fn serde_form_is_read_as_the_schema_says() {
        let refused = |json: &str| serde_json::from_str::<Delay>(json).unwrap_err().to_string();
        for json in [
            r#"{"kind":"plugged","value":null}"#,
            r#"{"kind":"zero_or_plugged","value":null}"#,
            r#"{"value":3.0,"kind":"plugged"}"#,
        ] {
            assert!(
                refused(json).contains("which only a \"seconds\" delay has"),
                "{json}: {}",
                refused(json)
            );
        }
        assert!(refused(r#"{"kind":"seconds","value":null}"#).contains("the seconds, a number"));
        assert!(refused(r#"{"kind":"seconds"}"#).contains("missing field `value`"));
        assert!(refused(r#"{"value":3.0}"#).contains("missing field `kind`"));
        assert!(
            refused(r#"{"kind":"plugged","kind":"plugged"}"#).contains("duplicate field `kind`")
        );
        assert!(
            refused(r#"{"kind":"seconds","value":1.0,"value":2.0}"#)
                .contains("duplicate field `value`")
        );
        assert!(refused(r#"{"kind":"plugged","x":0}"#).contains("unknown variant `x`"));
        assert!(refused(r#"{"kind":"later"}"#).contains("unknown variant `later`"));
        assert!(refused(r#"["plugged"]"#).contains("invalid type: sequence"));
        assert!(refused(r#"["seconds", 6.0]"#).contains("invalid type: sequence"));
    }

    /// A listed 0 reads as [`Delay::ZeroOrPlugged`], and its warning says how a flight takes it,
    /// with no charge until a delay is chosen, and how to choose a charge at burnout (#952). The
    /// `hpr` crate's tests pin that flight.
    #[test]
    fn a_delay_of_0_says_how_it_is_flown_and_how_to_choose() {
        let list = DelayList::parse("0-6");
        assert_eq!(list.delays, [Delay::ZeroOrPlugged, Delay::Seconds(6.0)]);
        let [warning] = &list.warnings[..] else {
            panic!("one warning: {:?}", list.warnings);
        };
        assert_eq!(warning.kind, WarningKind::Unusual);
        assert_eq!(
            warning.message,
            "delay 0 in \"0-6\" is ambiguous: the RASP spec means an ejection charge at burnout, \
             but files mostly mean plugged. A motor file's delays aren't flown: with none \
             chosen, no motor charge fires, as if plugged. For a charge at burnout, choose a \
             delay of 0 (`hpr sim --delay 0`, or `delay_s=0` in Python)"
        );
    }

    #[test]
    fn malformed_pieces_are_dropped_with_warnings() {
        let list = DelayList::parse("4-7-10,");
        assert_eq!(list.delays.len(), 3);
        assert_eq!(list.warnings.len(), 1);
        let list = DelayList::parse("1-3--4");
        assert_eq!(list.delays.len(), 3);
        assert_eq!(list.warnings.len(), 1);
        let list = DelayList::parse("-");
        assert!(list.delays.is_empty());
        assert_eq!(list.warnings.len(), 2);
        let list = DelayList::parse("S-M-L");
        assert!(list.delays.is_empty());
        assert_eq!(list.warnings.len(), 3);
        let list = DelayList::parse("0");
        assert_eq!(list.delays, [Delay::ZeroOrPlugged]);
        assert!(!list.has_plugged());
        assert_eq!(list.warnings.len(), 1);
        assert_eq!(list.warnings[0].kind, WarningKind::Unusual);
        assert_eq!(DelayList::parse("0.0-6").delays[0], Delay::ZeroOrPlugged);
        assert_eq!(DelayList::parse("x").warnings[0].kind, WarningKind::Dropped);
    }

    /// The bounds cut no delay string in the bundled catalog: the longest is quoted whole, and
    /// none gives more warnings than are written out one by one. It prints what the bounds'
    /// doc comments quote.
    #[test]
    fn the_bounds_cut_no_catalog_delay_string() {
        let catalog = crate::catalog::Catalog::bundled().unwrap();
        let strings: Vec<&str> = catalog
            .motors
            .iter()
            .filter_map(|motor| motor.delays.as_deref())
            .collect();
        let longest = strings.iter().map(|s| s.chars().count()).max().unwrap();
        let pieces = strings
            .iter()
            .map(|s| s.trim().split(['-', ',']).count())
            .max()
            .unwrap();
        let warnings = strings
            .iter()
            .map(|s| DelayList::parse(s).warnings.len())
            .max()
            .unwrap();
        println!(
            "{} delay strings: the longest {longest} characters, the most pieces {pieces}, the \
             most warnings {warnings}",
            strings.len()
        );
        assert!(longest <= MAX_QUOTED_CHARS, "{longest}");
        assert!(warnings < MAX_DELAY_WARNINGS, "{warnings}");
    }

    /// A hostile delay string can't make its warnings grow as its length squared (#1234): they
    /// are at most [`MAX_DELAY_WARNINGS`] and one count for each kind, each quoting a cut string.
    #[test]
    fn a_long_delay_string_gives_bounded_warnings() {
        let total = |list: &DelayList| list.warnings.iter().map(|w| w.message.len()).sum::<usize>();
        // 100,000 dashes: 100,001 empty pieces, once 100,001 warnings of 100 KB each (10 GB).
        let dashes = DelayList::parse(&"-".repeat(100_000));
        assert!(dashes.delays.is_empty());
        assert_eq!(dashes.warnings.len(), MAX_DELAY_WARNINGS + 1);
        let last = dashes.warnings.last().unwrap();
        assert_eq!(last.kind, WarningKind::Dropped);
        assert!(
            last.message.starts_with(&format!(
                "{} more empty or unreadable delays in ",
                100_001 - MAX_DELAY_WARNINGS
            )),
            "{}",
            last.message
        );
        assert!(
            last.message.contains("… (100000 characters)"),
            "{}",
            last.message
        );
        assert!(total(&dashes) < 4_000, "{}", total(&dashes));
        // 0s and unreadable pieces, mixed: each kind past the cap is counted on its own.
        let mixed = DelayList::parse(&"0-x-".repeat(50_000));
        assert_eq!(mixed.delays.len(), 50_000);
        assert_eq!(mixed.warnings.len(), MAX_DELAY_WARNINGS + 2);
        let [.., dropped, zeros] = &mixed.warnings[..] else {
            unreachable!("ten warnings")
        };
        // 50,000 `x`s and the trailing empty piece are dropped, the 50,000 0s unusual; the first
        // eight warnings are four of each.
        assert!(
            dropped.message.starts_with("49997 more empty"),
            "{}",
            dropped.message
        );
        assert_eq!(zeros.kind, WarningKind::Unusual);
        assert!(
            zeros.message.starts_with("49996 more delays of 0"),
            "{}",
            zeros.message
        );
        assert!(total(&mixed) < 6_000, "{}", total(&mixed));
        // One long unreadable piece is quoted cut, as the string is.
        let long = DelayList::parse(&"y".repeat(100_000));
        let [warning] = &long.warnings[..] else {
            panic!("one warning: {:?}", long.warnings)
        };
        assert_eq!(warning.message.matches("… (100000 characters)").count(), 2);
        assert!(warning.message.len() < 400, "{}", warning.message);
        // A string at the quoting limit is quoted whole.
        let at_limit = format!("{}-", "1".repeat(MAX_QUOTED_CHARS - 1));
        assert_eq!(
            DelayList::parse(&at_limit).warnings[0].message,
            format!("an empty delay in {at_limit:?} was left out, and {NOTHING_DEPENDS}")
        );
    }
}
