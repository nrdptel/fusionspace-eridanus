//! The note `hpr sim` and `hpr mc` print when a motor's center of mass is taken at its
//! mid-length (#2132).
//!
//! A motor known only by its catalog data takes the *envelope default*
//! ([`SolidMotor::from_envelope`]): its propellant and its dry mass are each centered at half its
//! length, so its center of mass stays there, full or spent. No maker or certifier publishes a
//! measured motor center of mass. A parts model of commercial motors puts it aft of mid-length on
//! most families, so the static margin printed on the pad reads high, the flattering side; on a
//! full Cesaroni 75 or 98 mm case it sits forward, and the margin on the pad reads low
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
     commercial motors puts it aft on most (no measured center of mass turned up), so the margin \
     on the pad reads high. Its central values: 0.02 to 0.07 calibers high for full-length 54 to \
     98 mm motors on public kits, and 0.01 to 0.06 for AeroTech's standard 98 mm reloads. Its \
     enlarged nozzle reads 0.03 to 0.14, and a Cesaroni reload in a longer case 0.03 to 0.30. A \
     full Cesaroni 75 or 98 mm case reads 0 to 0.04 calibers low on the pad, but a spent Pro98 \
     one up to 0.09 high. Unpublished masses widen one motor's pad range to 0.06 low \
     through 0.16 high. https://hpr.fusionspace.co/physics/motor.html#which-way-the-mid-length-center-errs";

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

    /// A margin cell's central numbers: `0.068 (−0.061 to 0.160)` gives 0.068 (the sweep in
    /// brackets is [`sweep_numbers`]'s), `0.048 / 0.035` both, `0.10 to 0.15` both ends. A cell
    /// that gives none, or fewer than its `/`s say, fails: a typed dash must not drop a row.
    fn cell_numbers(cell: &str) -> Vec<f64> {
        let central = cell.split('(').next().unwrap_or(cell);
        let numbers: Vec<f64> = central
            .replace('−', "-")
            .split(['/', ' '])
            .filter_map(|word| word.trim().parse::<f64>().ok())
            .collect();
        let wanted = if central.contains(" to ") {
            2
        } else {
            central.matches('/').count() + 1
        };
        assert_eq!(numbers.len(), wanted, "the cell {cell:?}");
        numbers
    }

    /// The sweep in a cell's brackets: `0.068 (−0.061 to 0.160)` gives −0.061 and 0.160.
    fn sweep_numbers(cell: &str) -> Vec<f64> {
        cell.split_once('(')
            .map(|(_, sweep)| {
                sweep
                    .replace('−', "-")
                    .split([' ', ')'])
                    .filter_map(|word| word.parse::<f64>().ok())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// A table under `heading` in `note`: each body row's first cell, its pad cell and its
    /// burnout cell, found by the columns' heads (`Pad, caliber`, `Burnout, caliber`).
    fn margin_rows<'a>(note: &'a str, heading: &str) -> Vec<(&'a str, &'a str, &'a str)> {
        let section = note
            .split(heading)
            .nth(1)
            .unwrap_or_else(|| panic!("the note has a section {heading}"));
        let mut lines = section
            .lines()
            .skip_while(|line| !line.starts_with('|'))
            .take_while(|line| line.starts_with('|'));
        let cells = |line: &'a str| -> Vec<&'a str> {
            line.trim_matches('|').split('|').map(str::trim).collect()
        };
        let head = cells(lines.next().unwrap_or_default());
        let column = |name: &str| {
            head.iter()
                .position(|cell| cell.starts_with(name))
                .unwrap_or_else(|| panic!("{heading}: no column {name}: {head:?}"))
        };
        let (pad, burnout) = (column("Pad"), column("Burnout"));
        let rows: Vec<_> = lines
            .skip(1)
            .map(|line| {
                let row = cells(line);
                (row[0], row[pad], row[burnout])
            })
            .collect();
        assert!(rows.len() >= 7, "{heading}: {rows:?}");
        rows
    }

    /// `low to high` as the note prints a range of sizes: two decimals, a zero bare.
    fn range(values: &[f64]) -> String {
        let (low, high) = values
            .iter()
            .map(|value| value.abs())
            .fold((f64::INFINITY, 0.0_f64), |(low, high), value| {
                (low.min(value), high.max(value))
            });
        format!("{} to {}", print(low), print(high))
    }

    fn print(value: f64) -> String {
        match format!("{:.2}", value.abs()) {
            zero if zero == "0.00" => "0".to_owned(),
            other => other,
        }
    }

    /// The note's figures are the research notes' tables (#2132): the first note's §5 for
    /// full-length 54 to 98 mm motors, a reload in a longer case and the swept range, the hardware
    /// note's §4 for AeroTech's 98 mm families, Cesaroni's full Pro98 cases (low on the pad, high
    /// spent) and its spacers. The 75 mm half of the full-case claim is that note's summary, not
    /// its table. The solid-motor page and the your-own-rocket limits say the same ranges.
    #[test]
    fn the_ranges_are_the_research_notes_tables() {
        let loaded_spent = include_str!("../../../docs/research/motor-cg-loaded-and-spent.md");
        let hardware = include_str!("../../../docs/research/motor-hardware-masses-75-98.md");
        let (mut full_length, mut spacer, mut swept) = (Vec::new(), Vec::new(), Vec::new());
        for (row, pad, _) in margin_rows(loaded_spent, "## 5. What it moves in the margin") {
            if row.contains("spacer") || row.starts_with("The same") {
                spacer.extend(cell_numbers(pad));
            } else {
                full_length.extend(cell_numbers(pad));
            }
            swept.extend(sweep_numbers(pad));
        }
        let (mut standard, mut enlarged) = (Vec::new(), Vec::new());
        let (mut full_pad, mut full_spent) = (Vec::new(), Vec::new());
        for (row, pad, burnout) in margin_rows(hardware, "## 4. What it moves in the margin") {
            let values = cell_numbers(pad);
            if row.contains("enlarged") {
                enlarged.extend(values);
            } else if row.contains(" in a ") {
                spacer.extend(values);
            } else if row.starts_with("Pro98-6GXL") {
                full_pad.extend(values);
                full_spent.extend(cell_numbers(burnout));
            } else if ["L1300R", "M1939W", "N2000W"].contains(&row) {
                // The three standard 98 mm reloads (98/5120, 98/10240, 98/15360).
                standard.extend(values);
            } else {
                // The 75 mm L1520T is the first note's full-length row too.
                assert_eq!(row, "L1520T", "a row in no family");
            }
        }
        let high = [&full_length, &standard, &enlarged, &spacer];
        assert!(high.iter().all(|values| values.iter().all(|&v| v > 0.0)));
        assert!(full_pad.iter().all(|&value| value <= 0.0), "{full_pad:?}");
        let spent_high = full_spent.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let swept_low = swept.iter().copied().fold(f64::INFINITY, f64::min);
        let swept_high = swept.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(swept_low < 0.0 && spent_high > 0.0);
        let said = [
            format!(
                "{} calibers high for full-length 54 to 98 mm",
                range(&full_length)
            ),
            format!("{} for AeroTech's standard 98 mm reloads", range(&standard)),
            format!("enlarged nozzle reads {},", range(&enlarged)),
            format!("in a longer case {}.", range(&spacer)),
            format!("reads {} calibers low on the pad", range(&full_pad)),
            format!("up to {} high", print(spent_high)),
            format!(
                "{} low through {} high",
                print(swept_low),
                print(swept_high)
            ),
        ];
        assert_eq!(
            said,
            [
                "0.02 to 0.07 calibers high for full-length 54 to 98 mm",
                "0.01 to 0.06 for AeroTech's standard 98 mm reloads",
                "enlarged nozzle reads 0.03 to 0.14,",
                "in a longer case 0.03 to 0.30.",
                "reads 0 to 0.04 calibers low on the pad",
                "up to 0.09 high",
                "0.06 low through 0.16 high",
            ]
        );
        let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let note = flat(MID_LENGTH_NOTE);
        for phrase in &said {
            assert!(note.contains(phrase.as_str()), "the note: {phrase}");
        }
        // The pages say each range in caliber's singular, as the notes do, and which way it errs.
        let motor_page = flat(include_str!("../../../docs/physics/motor.md"));
        let limits = flat(include_str!("../../../docs/your-own-rocket.md"));
        let ranges = [
            (range(&full_length), "high"),
            (range(&standard), "high"),
            (range(&enlarged), "high"),
            (range(&spacer), "high"),
            (range(&full_pad), "low"),
        ];
        for page in [&motor_page, &limits] {
            for (range, way) in &ranges {
                let phrase = format!("{range} caliber {way}");
                assert!(page.contains(phrase.as_str()), "a page: {phrase}");
            }
        }
        for phrase in [
            format!("up to {} caliber high", print(spent_high)),
            format!(
                "from {} caliber low to {} caliber high",
                print(swept_low),
                print(swept_high)
            ),
        ] {
            assert!(
                motor_page.contains(phrase.as_str()),
                "the motor page: {phrase}"
            );
        }
    }
}
