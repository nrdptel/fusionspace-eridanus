//! The readings (M7.2b): every record the survey reads is read by `hpr_flightdata::readings`,
//! and each reading given or withheld is counted by family and by reason. Each reason has a
//! case: the corpus's first record withheld for it, by file id, or, where the corpus has none, an
//! invented sample committed under `validation/fixtures/logs/readings/`, which a test reads to
//! that reason with no `refs/` ([ADR-281][adr-281]).
//!
//! [adr-281]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0281-readings-on-every-logger.md

use std::collections::BTreeMap;

use hpr_flightdata::log::FlightLog;
use hpr_flightdata::readings::{self, Reading, Readings, Reason};
use serde::{Deserialize, Serialize};

/// The folder of the invented samples, under the repository.
pub(crate) const INVENTED_DIR: &str = "validation/fixtures/logs/readings";

/// The invented sample of each reason the corpus has no case of, and of [`Reason::LandsFaster`],
/// which a build without the corpus needs a case of too, by file name under [`INVENTED_DIR`]: a log
/// in a format the importer reads, or, for a record no reader can make, the record itself as JSON
/// (`.record.json`). The folder's `make.py` writes them.
pub(crate) const INVENTED: [(Reason, &str); 6] = [
    (Reason::BadRecord, "bad-record.record.json"),
    (Reason::FasterThanFreeFall, "faster-than-free-fall.csv"),
    (Reason::ImplausibleSpeed, "implausible-speed.csv"),
    (Reason::LandsFaster, "lands-faster.csv"),
    (Reason::StartsOffThePad, "starts-off-the-pad.csv"),
    (Reason::StepTooCoarse, "step-too-coarse.csv"),
];

/// The record an invented sample holds: the JSON of a `.record.json`, else the file read by the
/// importer.
pub(crate) fn invented_record(name: &str, bytes: &[u8]) -> Result<FlightLog, String> {
    if name.ends_with(".record.json") {
        serde_json::from_slice(bytes).map_err(|error| format!("{name}: {error}"))
    } else {
        hpr_flightdata::import::read(bytes).map_err(|error| format!("{name}: {error}"))
    }
}

/// The readings of every record of a family.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub(super) struct FamilyReadings {
    /// Records read: a file's, or each sheet's or recording's of a file that holds several.
    pub records: usize,
    /// Records by the height track their readings took (`barometer`, `pressure`,
    /// `altitude_channel`, `gnss`), or `none`.
    pub tracks: BTreeMap<String, usize>,
    /// Each reading, by its name: how many records gave it, and withheld it by reason.
    pub readings: BTreeMap<String, ReadingCounts>,
    /// What the smoother made of them.
    pub smoother: SmootherCounts,
}

/// What the smoother made of a family's records (M7.2e4, ADR-308).
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub(super) struct SmootherCounts {
    /// Smoothed, on the log's own pad.
    pub own_pad: usize,
    /// Smoothed, on an assumed pad.
    pub assumed_pad: usize,
    /// Of those on their own pad, with the smoothed apogee past the reading's bound.
    pub own_pad_past_bound: usize,
    /// Of those on an assumed pad, the same.
    pub assumed_pad_past_bound: usize,
    /// Records whose accelerometer was set aside.
    pub accelerometer_set_aside: usize,
    /// Records withheld, by reason.
    pub withheld: BTreeMap<String, usize>,
}

/// One reading's outcomes over a family's records.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub(super) struct ReadingCounts {
    /// Records that gave it.
    pub given: usize,
    /// Records that withheld it, by reason.
    pub withheld: BTreeMap<String, usize>,
}

/// A reason's case.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub(super) struct ReasonCase {
    /// The reason, as the readings name it.
    pub reason: String,
    /// Records the corpus withholds a reading of for it.
    pub records: usize,
    /// The first of their files by id, if any.
    pub first: Option<String>,
    /// The invented sample that stands in, where the corpus has none, under [`INVENTED_DIR`].
    pub invented: Option<String>,
}

/// The records whose track falls before the climb (#1101), their top speed withheld as
/// `disturbed_pad` and their apogee read, whose files state an apogee: for each candidate for the
/// pad, the largest difference by size, signed, of the apogee read from it less the stated one,
/// m. Aggregates only: the sample logs include a private collection (ADR-151).
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub(super) struct DisturbedPads {
    /// How many records.
    pub records: usize,
    /// The reading's own pad: the samples resting before the fall, or the logger's zero.
    pub reading_m: Option<f64>,
    /// The log's first sample.
    pub first_sample_m: Option<f64>,
    /// The fall's end, the lowest sample before apogee.
    pub fall_end_m: Option<f64>,
}

/// The largest of `values` by size, keeping its sign; `None` if there are none.
fn largest(values: impl Iterator<Item = f64>) -> Option<f64> {
    values.fold(None, |most: Option<f64>, value| match most {
        Some(most) if most.abs() >= value.abs() => Some(most),
        _ => Some(value),
    })
}

/// The readings over the corpus.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub(super) struct Survey {
    /// By family.
    pub families: BTreeMap<String, FamilyReadings>,
    /// Every reason, in the order the readings declare them.
    pub reasons: Vec<ReasonCase>,
    /// The disturbed pads whose files state an apogee.
    pub disturbed_pads: DisturbedPads,
}

/// The survey being gathered.
#[derive(Default)]
pub(super) struct Gathering {
    families: BTreeMap<String, FamilyReadings>,
    cases: BTreeMap<Reason, (usize, String)>,
    /// Each disturbed pad's differences from its stated apogee: the reading's, the first
    /// sample's and the fall's end's, m.
    disturbed_pads: Vec<[f64; 3]>,
}

/// A reason's code, as the JSON names it.
pub(crate) fn code(reason: Reason) -> String {
    serde_json::to_value(reason)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Every reading of `read`, by name, with why it was withheld if it was.
pub(crate) fn outcomes(read: &Readings) -> [(&'static str, Option<Reason>); 9] {
    fn reason<T>(reading: &Reading<T>) -> Option<Reason> {
        reading.reason()
    }
    [
        ("liftoff", reason(&read.liftoff)),
        ("apogee", reason(&read.apogee)),
        ("max_speed", reason(&read.max_speed)),
        ("landing", reason(&read.landing)),
        ("flight_time", reason(&read.flight_time)),
        ("max_acceleration", reason(&read.max_acceleration)),
        ("burnout", reason(&read.burnout)),
        ("drogue_descent", reason(&read.drogue_descent)),
        ("main_descent", reason(&read.main_descent)),
    ]
}

/// The survey's two tables of readings, each a title and its readings by name and heading: the
/// height track's, then the accelerometer's and the canopies', so neither runs wider than a page.
const TABLES: [(&str, &[(&str, &str)]); 2] = [
    (
        "The height track's readings",
        &[
            ("liftoff", "Liftoff"),
            ("apogee", "Apogee"),
            ("max_speed", "Top speed"),
            ("landing", "Landing"),
            ("flight_time", "Flight time"),
        ],
    ),
    (
        "The accelerometer's readings and the canopies'",
        &[
            ("max_acceleration", "Top acceleration"),
            ("burnout", "Burnout"),
            ("drogue_descent", "Drogue descent"),
            ("main_descent", "Main descent"),
        ],
    ),
];

impl Gathering {
    /// Reads `log`, a record of file `id` of `family`, and counts its readings.
    pub(super) fn add(&mut self, family: &str, id: &str, log: &FlightLog) {
        let read = readings::read(log);
        if read.max_speed.reason() == Some(Reason::DisturbedPad)
            && let (Some(stated), Some(apogee), Some((time, heights))) = (
                log.stated.apogee_m,
                read.apogee.value(),
                readings::height_track(log),
            )
        {
            let before = time.partition_point(|t| *t < apogee.time_s);
            let finite = || heights[..before].iter().copied().filter(|h| h.is_finite());
            if let (Some(first), Some(lowest)) = (finite().next(), finite().reduce(f64::min)) {
                self.disturbed_pads.push([
                    apogee.height_m - stated,
                    apogee.altitude_m - first - stated,
                    apogee.altitude_m - lowest - stated,
                ]);
            }
        }
        let row = self.families.entry(family.to_owned()).or_default();
        row.records += 1;
        let track = read.source.map_or_else(
            || "none".to_owned(),
            |source| {
                serde_json::to_value(source)
                    .ok()
                    .and_then(|value| value.as_str().map(str::to_owned))
                    .unwrap_or_default()
            },
        );
        *row.tracks.entry(track).or_default() += 1;
        let smoother = &mut row.smoother;
        match hpr_flightdata::smoother::smooth_with(
            log,
            &read,
            hpr_flightdata::smoother::Options::default(),
        ) {
            Ok(smoothed) => {
                let health = smoothed.health;
                if health.assumed_pad {
                    smoother.assumed_pad += 1;
                    smoother.assumed_pad_past_bound +=
                        usize::from(health.apogee_past_reading_bound);
                } else {
                    smoother.own_pad += 1;
                    smoother.own_pad_past_bound += usize::from(health.apogee_past_reading_bound);
                }
                smoother.accelerometer_set_aside += usize::from(health.accelerometer_set_aside);
            }
            Err(withheld) => {
                let reason = serde_json::to_value(withheld.reason)
                    .ok()
                    .and_then(|value| value.as_str().map(str::to_owned))
                    .unwrap_or_default();
                *smoother.withheld.entry(reason).or_default() += 1;
            }
        }
        let mut reasons = Vec::new();
        for (name, reason) in outcomes(&read) {
            let counts = row.readings.entry(name.to_owned()).or_default();
            match reason {
                None => counts.given += 1,
                Some(reason) => {
                    *counts.withheld.entry(code(reason)).or_default() += 1;
                    if !reasons.contains(&reason) {
                        reasons.push(reason);
                    }
                }
            }
        }
        for reason in reasons {
            let case = self
                .cases
                .entry(reason)
                .or_insert_with(|| (0, id.to_owned()));
            case.0 += 1;
            if id < case.1.as_str() {
                id.clone_into(&mut case.1);
            }
        }
    }

    /// The survey, each reason with its case.
    pub(super) fn finish(self) -> Survey {
        let rows = &self.disturbed_pads;
        let disturbed_pads = DisturbedPads {
            records: rows.len(),
            reading_m: largest(rows.iter().map(|row| row[0])),
            first_sample_m: largest(rows.iter().map(|row| row[1])),
            fall_end_m: largest(rows.iter().map(|row| row[2])),
        };
        let reasons = Reason::ALL
            .iter()
            .map(|&reason| {
                let (records, first) = self
                    .cases
                    .get(&reason)
                    .map_or((0, None), |(n, id)| (*n, Some(id.clone())));
                let invented = (records == 0)
                    .then(|| {
                        INVENTED
                            .iter()
                            .find(|(r, _)| *r == reason)
                            .map(|(_, file)| (*file).to_owned())
                    })
                    .flatten();
                ReasonCase {
                    reason: code(reason),
                    records,
                    first,
                    invented,
                }
            })
            .collect();
        Survey {
            families: self.families,
            reasons,
            disturbed_pads,
        }
    }
}

/// Each reason with neither a case in the corpus nor an invented sample that reads to it, as the
/// survey's unread lines: the done-when asks for a case of every reason. Each invented sample the
/// survey lists is read from under `root` and must withhold a reading for its reason.
pub(super) fn unread(survey: &Survey, root: &std::path::Path) -> Vec<String> {
    let mut unread = Vec::new();
    for case in survey.reasons.iter().filter(|case| case.records == 0) {
        let Some(name) = &case.invented else {
            unread.push(format!(
                "  the readings' reason `{}` has no case in the corpus and no invented sample: \
                 add one under {INVENTED_DIR} and to `INVENTED`",
                case.reason
            ));
            continue;
        };
        let read = std::fs::read(root.join(INVENTED_DIR).join(name))
            .map_err(|error| format!("{name}: {error}"))
            .and_then(|bytes| invented_record(name, &bytes));
        let reasons = match read {
            Ok(log) => outcomes(&readings::read(&log)).map(|(_, reason)| reason.map(code)),
            Err(error) => {
                unread.push(format!("  the invented sample {error}"));
                continue;
            }
        };
        if !reasons.contains(&Some(case.reason.clone())) {
            unread.push(format!(
                "  the invented sample {name} doesn't withhold a reading for `{}`",
                case.reason
            ));
        }
    }
    unread
}

/// The page's section on the smoother: how much of the corpus it smooths, and on which pad.
fn smoother_section(survey: &Survey) -> String {
    let mut out = String::from(
        "\n### The smoother\n\n\
         Every record again, through `hpr_flightdata::smoother` (M7.2e4, ADR-308): smoothed on its \
         own pad or an assumed one, how many of each have a smoothed apogee past the reading's \
         bound, whose accelerometer was set aside, and those withheld. None of this holds a \
         smoothed height to a truth.\n\n\
         | Family | Own pad | Past the bound | Assumed pad | Past the bound | Accelerometer set \
         aside | Withheld |\n|---|---:|---:|---:|---:|---:|---|\n",
    );
    let mut total = SmootherCounts::default();
    let row = |name: &str, c: &SmootherCounts| {
        let withheld: Vec<String> = c
            .withheld
            .iter()
            .map(|(reason, n)| format!("{n} `{reason}`"))
            .collect();
        format!(
            "| {name} | {} | {} | {} | {} | {} | {} |\n",
            c.own_pad,
            c.own_pad_past_bound,
            c.assumed_pad,
            c.assumed_pad_past_bound,
            c.accelerometer_set_aside,
            if withheld.is_empty() {
                "none".to_owned()
            } else {
                withheld.join(", ")
            }
        )
    };
    for (family, readings) in &survey.families {
        let c = &readings.smoother;
        out += &row(family, c);
        total.own_pad += c.own_pad;
        total.own_pad_past_bound += c.own_pad_past_bound;
        total.assumed_pad += c.assumed_pad;
        total.assumed_pad_past_bound += c.assumed_pad_past_bound;
        total.accelerometer_set_aside += c.accelerometer_set_aside;
        for (reason, n) in &c.withheld {
            *total.withheld.entry(reason.clone()).or_default() += n;
        }
    }
    out += &row("**Every family**", &total);
    out
}

/// The page's section on the readings.
pub(super) fn markdown(survey: &Survey) -> String {
    let mut out = String::from(
        "\n## Readings\n\n\
         Every record read, taken by `hpr_flightdata::readings` (M7.2b, M7.2c): for each family, \
         its records by the height track the readings took, then each reading given, and \
         withheld by reason. A file that holds several records, a workbook's sheets or a dump's \
         recordings, counts each.\n",
    );
    let cell = |counts: Option<&ReadingCounts>| {
        let Some(counts) = counts else {
            return "none".to_owned();
        };
        let mut parts = vec![format!("{} given", counts.given)];
        parts.extend(
            counts
                .withheld
                .iter()
                .map(|(reason, n)| format!("{n} `{reason}`")),
        );
        parts.join(", ")
    };
    for (title, readings) in TABLES {
        out += &format!("\n### {title}\n\n| Family | Records |");
        if title == TABLES[0].0 {
            out += " Tracks |";
        }
        for (_, heading) in readings {
            out += &format!(" {heading} |");
        }
        out += "\n|---|---:|";
        if title == TABLES[0].0 {
            out += "---|";
        }
        for _ in readings {
            out += "---|";
        }
        out += "\n";
        for (family, row) in &survey.families {
            out += &format!("| {family} | {} |", row.records);
            if title == TABLES[0].0 {
                let tracks: Vec<String> = row
                    .tracks
                    .iter()
                    .map(|(track, n)| format!("{n} {track}"))
                    .collect();
                out += &format!(" {} |", tracks.join(", "));
            }
            for (name, _) in readings {
                out += &format!(" {} |", cell(row.readings.get(*name)));
            }
            out += "\n";
        }
    }
    out += &format!(
        "\nEach reason with its case: the records the corpus withholds a reading of for it, and \
         the first of their files by id; where the corpus has none, the invented sample under \
         `{INVENTED_DIR}` that a test reads to it.\n\n\
         | Reason | Records | First file | Invented sample |\n|---|---:|---|---|\n"
    );
    for case in &survey.reasons {
        out += &format!(
            "| `{}` | {} | {} | {} |\n",
            case.reason,
            case.records,
            case.first
                .as_deref()
                .map_or("none".to_owned(), |id| format!("`{id}`")),
            case.invented
                .as_deref()
                .map_or("none".to_owned(), |file| format!("`{file}`")),
        );
    }
    out += &disturbed_pad_section(survey);
    out += &smoother_section(survey);
    out
}

/// The page's section on disturbed pads against the apogees their files state (#1101).
fn disturbed_pad_section(survey: &Survey) -> String {
    let pads = &survey.disturbed_pads;
    let cell = |value: Option<f64>| value.map_or("none".to_owned(), |v| format!("{v:+.1}"));
    format!(
        "\n### Disturbed pads against stated apogees\n\n\
         The records whose top speed is withheld as `disturbed_pad`, their apogee read, and whose \
         files state an apogee: for each candidate for the pad, the largest difference by size \
         of the apogee read from it less the stated apogee, m. The reading's own pad is the \
         samples resting before the fall, or the logger's zero where too few rest; the others \
         take the log's first sample, or the fall's end, the lowest sample before apogee. \
         Aggregates only, as the sample logs include a private collection.\n\n\
         | Records | Reading, m | First sample, m | Fall's end, m |\n|---:|---:|---:|---:|\n\
         | {} | {} | {} | {} |\n",
        pads.records,
        cell(pads.reading_m),
        cell(pads.first_sample_m),
        cell(pads.fall_end_m)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(INVENTED_DIR)
    }

    /// Each invented sample, read with no `refs/`, withholds a reading for its reason, so the
    /// survey's case for it is a real one.
    #[test]
    fn each_invented_sample_reads_to_its_reason() {
        for (reason, name) in INVENTED {
            let bytes = std::fs::read(folder().join(name)).unwrap();
            let log = invented_record(name, &bytes).unwrap();
            let read = readings::read(&log);
            let reasons: Vec<Option<Reason>> = outcomes(&read).iter().map(|(_, r)| *r).collect();
            assert!(reasons.contains(&Some(reason)), "{name}: {reasons:?}");
        }
    }

    /// The folder holds the samples `INVENTED` lists and the script that writes them, nothing
    /// else, and no reason twice.
    #[test]
    fn the_folder_holds_what_invented_lists() {
        let mut found: Vec<String> = std::fs::read_dir(folder())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name != "make.py")
            .collect();
        found.sort();
        let mut listed: Vec<String> = INVENTED
            .iter()
            .map(|(_, name)| (*name).to_owned())
            .collect();
        listed.sort();
        assert_eq!(found, listed);
        let mut reasons: Vec<Reason> = INVENTED.iter().map(|(reason, _)| *reason).collect();
        reasons.sort();
        reasons.dedup();
        assert_eq!(reasons.len(), INVENTED.len());
    }
}
