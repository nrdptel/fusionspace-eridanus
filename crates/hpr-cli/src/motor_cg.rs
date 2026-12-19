//! The note `hpr sim` and `hpr mc` print when a motor's center of mass is taken at its
//! mid-length (#2132).
//!
//! A motor known only by its catalog data takes the *envelope default*
//! ([`SolidMotor::from_envelope`]): its propellant and its dry mass are each centered at half its
//! length, so its center of mass stays there, full or spent. No maker or certifier publishes a
//! measured motor center of mass. A parts model of commercial motors puts it aft of mid-length on
//! most families, so the static margin printed on the pad reads high, the flattering side; on a
//! full Cesaroni 75 or 98 mm case it sits forward, and the margin reads low
//! ([where a COTS motor's center of mass sits][loaded-spent] §5, [the 75 and 98 mm
//! hardware][hardware] §4). Every figure is that model's (an inference), not a measurement. The
//! note says which way and how far; it changes no number.
//!
//! [loaded-spent]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/motor-cg-loaded-and-spent.md
//! [hardware]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/research/motor-hardware-masses-75-98.md

use hpr::hpr_design::MountedMotor;
use hpr::hpr_motor::{Propellant, SolidMotor};

/// What the note says. Its ranges are the two research notes' tables of the pad margin's error,
/// by motor family, rounded to a hundredth of a caliber; a test reads them from the tables.
pub(crate) const MID_LENGTH_NOTE: &str = "the static margin takes the motor's center of mass at \
     its mid-length, full or spent, as only its catalog data are known. A parts model of \
     commercial motors puts it aft (no motor's has been measured), so the margin on the pad reads \
     high: by 0.02 to 0.07 calibers for full-length 54 to 98 mm motors on public kits, 0.01 to \
     0.06 for AeroTech's standard 98 mm reloads, 0.03 to 0.14 with its enlarged nozzle, and 0.03 \
     to 0.30 for a Cesaroni reload in a longer case. A full Cesaroni 75 or 98 mm case reads 0 to \
     0.04 calibers low. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs";

/// Whether `motor` holds its center of mass at mid-length, as the envelope default lays it out:
/// a solid propellant column centered on its own length, and the dry mass centered at the same
/// station. Any other layout, a design's grains or a dry mass placed elsewhere, is the design's
/// own statement and gets no note.
pub(crate) fn at_mid_length(motor: &SolidMotor) -> bool {
    match motor.propellant() {
        Propellant::Column(column) => {
            column.inner_radius_m == 0.0
                && column.center_m == 0.5 * column.length_m
                && motor.dry().cg_m == column.center_m
        }
        _ => false,
    }
}

/// The note, when any motor flown holds its center of mass at mid-length.
pub(crate) fn note(motors: &[MountedMotor]) -> Option<String> {
    motors
        .iter()
        .any(|mounted| at_mid_length(&mounted.motor))
        .then(|| MID_LENGTH_NOTE.to_owned())
}

#[cfg(test)]
mod tests {
    use hpr::hpr_motor::{MassElement, PropellantColumn, ThrustCurve};

    use super::*;

    fn curve() -> ThrustCurve {
        ThrustCurve::new(vec![0.0, 0.1, 1.0, 1.2], vec![0.0, 500.0, 400.0, 0.0]).unwrap()
    }

    /// The envelope default is at mid-length; a dry mass moved aft, a cored column or BATES-like
    /// layouts a design states are not.
    #[test]
    fn only_the_envelope_default_is_at_mid_length() {
        let envelope = SolidMotor::from_envelope(curve(), 0.054, 0.4, 0.5, 1.2).unwrap();
        assert!(at_mid_length(&envelope));
        let column = PropellantColumn {
            mass_kg: 0.5,
            center_m: 0.2,
            outer_radius_m: 0.027,
            inner_radius_m: 0.0,
            length_m: 0.4,
        };
        let dry_aft = MassElement::thin_tube(0.7, 0.19, 0.027, 0.4);
        let moved = SolidMotor::new(curve(), Propellant::Column(column), dry_aft, None).unwrap();
        assert!(!at_mid_length(&moved));
        let cored = PropellantColumn {
            inner_radius_m: 0.01,
            ..column
        };
        let dry_mid = MassElement::thin_tube(0.7, 0.2, 0.027, 0.4);
        let cored = SolidMotor::new(curve(), Propellant::Column(cored), dry_mid, None).unwrap();
        assert!(!at_mid_length(&cored));
        let aft_column = PropellantColumn {
            center_m: 0.18,
            length_m: 0.36,
            ..column
        };
        let dry_column = MassElement::thin_tube(0.7, 0.18, 0.027, 0.4);
        let short =
            SolidMotor::new(curve(), Propellant::Column(aft_column), dry_column, None).unwrap();
        // Centered on its own (shorter) length, with the dry mass there too: still the default's
        // layout, its center of mass unmoved by the burn.
        assert!(at_mid_length(&short));
    }

    /// A pad-margin cell's numbers: `0.068 (−0.061 to 0.160)` gives 0.068 (the sweep in brackets
    /// is not a central value), `0.048 / 0.035` both, `0.10 to 0.15` both ends.
    fn cell_numbers(cell: &str) -> Vec<f64> {
        let central = cell.split('(').next().unwrap_or(cell);
        central
            .replace('−', "-")
            .split(['/', ' '])
            .filter_map(|word| word.trim().parse::<f64>().ok())
            .collect()
    }

    /// Each table row under `heading` in `note`: its first cell and its pad-margin cell.
    fn pad_rows<'a>(note: &'a str, heading: &str, pad_column: usize) -> Vec<(&'a str, Vec<f64>)> {
        let section = note
            .split(heading)
            .nth(1)
            .unwrap_or_else(|| panic!("the note has a section {heading}"));
        let rows: Vec<_> = section
            .lines()
            .skip_while(|line| !line.starts_with('|'))
            .take_while(|line| line.starts_with('|'))
            .skip(2)
            .map(|line| {
                let cells: Vec<&str> = line.trim_matches('|').split('|').collect();
                (cells[0].trim(), cell_numbers(cells[pad_column]))
            })
            .collect();
        assert!(rows.len() >= 7, "{heading}: {rows:?}");
        rows
    }

    /// `low to high` as the note prints a range: two decimals, a zero bare.
    fn range(values: &[f64]) -> String {
        let print = |value: f64| match format!("{:.2}", value.abs()) {
            zero if zero == "0.00" => "0".to_owned(),
            other => other,
        };
        let (low, high) = values
            .iter()
            .map(|value| value.abs())
            .fold((f64::INFINITY, 0.0_f64), |(low, high), value| {
                (low.min(value), high.max(value))
            });
        format!("{} to {}", print(low), print(high))
    }

    /// The note's ranges are the research notes' tables (#2132): the first note's §5 for
    /// full-length 54 to 98 mm motors and a reload in a longer case, the hardware note's §4 for
    /// AeroTech's 98 mm families, Cesaroni's full cases (which read low) and its spacers. The
    /// solid-motor page and the your-own-rocket limits say the same ranges.
    #[test]
    fn the_ranges_are_the_research_notes_tables() {
        let loaded_spent = include_str!("../../../docs/research/motor-cg-loaded-and-spent.md");
        let hardware = include_str!("../../../docs/research/motor-hardware-masses-75-98.md");
        let mut full_length = Vec::new();
        let mut spacer = Vec::new();
        for (row, pad) in pad_rows(loaded_spent, "## 5. What it moves in the margin", 1) {
            if row.contains("spacer") || row.starts_with("The same") {
                spacer.extend(pad);
            } else {
                full_length.extend(pad);
            }
        }
        let (mut standard, mut enlarged, mut cesaroni_full) = (Vec::new(), Vec::new(), Vec::new());
        for (row, pad) in pad_rows(hardware, "## 4. What it moves in the margin", 2) {
            if row.contains("enlarged") {
                enlarged.extend(pad);
            } else if row.contains(" in a ") {
                spacer.extend(pad);
            } else if row.starts_with("Pro98") {
                assert!(pad.iter().all(|&value| value <= 0.0), "{row}: reads low");
                cesaroni_full.extend(pad);
            } else {
                standard.extend(pad);
            }
        }
        let high = [&full_length, &standard, &enlarged, &spacer];
        assert!(high.iter().all(|values| values.iter().all(|&v| v > 0.0)));
        let said = [
            format!(
                "{} calibers for full-length 54 to 98 mm",
                range(&full_length)
            ),
            format!("{} for AeroTech's standard 98 mm reloads", range(&standard)),
            format!("{} with its enlarged nozzle", range(&enlarged)),
            format!("{} for a Cesaroni reload in a longer case", range(&spacer)),
            format!("{} calibers low", range(&cesaroni_full)),
        ];
        assert_eq!(
            said,
            [
                "0.02 to 0.07 calibers for full-length 54 to 98 mm",
                "0.01 to 0.06 for AeroTech's standard 98 mm reloads",
                "0.03 to 0.14 with its enlarged nozzle",
                "0.03 to 0.30 for a Cesaroni reload in a longer case",
                "0 to 0.04 calibers low",
            ]
        );
        let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let note = flat(MID_LENGTH_NOTE);
        for phrase in &said {
            assert!(note.contains(phrase.as_str()), "the note: {phrase}");
        }
        // The pages say each range in caliber's singular, as the notes do, and which way it errs.
        let pages = [
            flat(include_str!("../../../docs/physics/motor.md")),
            flat(include_str!("../../../docs/your-own-rocket.md")),
        ];
        let ranges = [
            (range(&full_length), "high"),
            (range(&standard), "high"),
            (range(&enlarged), "high"),
            (range(&spacer), "high"),
            (range(&cesaroni_full), "low"),
        ];
        for page in &pages {
            for (range, way) in &ranges {
                let phrase = format!("{range} caliber {way}");
                assert!(page.contains(phrase.as_str()), "a page: {phrase}");
            }
        }
    }
}
