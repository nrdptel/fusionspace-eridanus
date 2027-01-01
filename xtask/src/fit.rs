//! `cargo xtask fit`: the fit's 90% intervals held to ADR-257's test on the synthetic flights, the
//! least-squares fit's (M7.3b, ADR-316) and the Bayesian option's beside them on the same fits
//! (M7.3c2, ADR-320): each parameter's three counts on sets A and B, its three probes, what the log
//! can tell of it, and every parameter on pure noise, by each method.
//!
//! The flights are flown and fitted on every core, each thread taking every `n`th index with a
//! [`Flyer`] of its own; a fit is the same however many came before it on its thread (the shared
//! tables change no number), so the report doesn't depend on the number of threads.
//!
//! For the same reason, on one platform, it doesn't depend on the number of machines either. CI
//! fits the flights in [`Part`]s, each on a machine of its own, and a last job puts the parts' fits
//! back together and checks them as one run would. The fits pass from job to job in CBOR, which
//! keeps every bit.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use hpr_flightdata::readings::interval::{Interval, Shares};
use hpr_forensics::synthetic::designs::DesignFiles;
use hpr_forensics::synthetic::fits::{
    self, ASKED, Asked, Check, FlightFit, Identification, Method, POSTERIOR_DRAWS, POSTERIOR_PILOT,
    known_gap,
};
use hpr_forensics::synthetic::intervals::{INSIDE_SHARE, Test};
use hpr_forensics::synthetic::smoothed::MISS_SHARE;
use hpr_forensics::synthetic::{Flyer, Set};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

mod halves;

pub const USAGE: &str =
    "  fit [--check]            Fit every flight of the synthetic sets A and B by least squares (
                           ADR-316) and the calibration set, draw each fit's posterior by the
                           Bayesian option (ADR-320), and write
                           validation/reports/fit-intervals.{json,md} and the slice,
                           fit-intervals.slice.json. --check writes nothing and fails unless the
                           fits reproduce all three. Either fails if a least-squares interval
                           fails ADR-257's test or a probe of it passes, but for the two known
                           gaps, set B's drag scale (ADR-368) and set A's wind toward the east
                           (ADR-495), which must fail on their lower tails alone; if by either
                           method a
                           scale isn't identified on set A or anything is identified on pure
                           noise, or if the calibration set doesn't give the library's shares.
                           The Bayesian option's counts and probes are held as committed but
                           break nothing until M7.3c4 (ADR-320 §8).
  fit [--check] --parts <dir>
                           The same, from the fits of every part in <dir> (--part, below) in place
                           of fitting, so that a run cut off loses only the parts not yet written.
                           Fails unless this same build of the program fitted them all, from the
                           design files as they stand, and they are parts 1 to n of one split and
                           fit each flight once.
  fit --page               Write the report's page again from the committed report, without a fit.
  fit --check --other-platform
                           The same rules, on a platform other than the one that wrote the report:
                           its counts may stand a few flights off, its figures and the shares a
                           few percent, and the slice is held in its words, its numbers aside,
                           a side that turns on rounding to either side its line gives (ADR-484).
  fit --slice [--other-platform [--part <k>/<n>]]
                           Fit only the slice, every 21st flight of each run, and hold it to the
                           committed slice, byte for byte or (--other-platform) in its words, and
                           to the report's rules for one fit; writes nothing. --part fits part k
                           of n of the slice's flights, every nth from the kth, held in words.
  fit --part <k>/<n> --out <dir>
                           Fit part k of n of those flights, every nth from the kth, and write
                           the fits to <dir>; checks nothing.
  fit --check --other-platform --parts <dir>
                           The check above, on the fits of every part in <dir>. Fails unless they
                           are parts 1 to n of one split, and fit each flight once.
  fit --calibrate [--fits <file>]
                           Fit the calibration set and print each parameter's shares, then the
                           shares of the flights whose heights fit within 1 m and of the rest,
                           with how many fits each is of. Writes nothing, or with --fits to
                           <file>, as CBOR, the pair the shares are fitted on: every fit of
                           the set, then its fits of flights with a track logger (the first
                           2,000's among them again).
  fit --halves <file> [--misfit <share>]
                           Read the calibration set's kept fits (--calibrate --fits) and try
                           rules for the shares on them alone (ADR-384 decision 4): fit each
                           rule's shares on the whole set and count them on its two halves, set
                           A's model's and set B's, as the report counts sets A and B, with a
                           chance that ranks the rules. Prints what fails and the chance for the
                           shares in force, the split by the residual and
                           splits by the misfit's share at each 5% of its fits, then the first
                           two in full; with --misfit, the split at <share> in full. Fits
                           nothing, writes nothing.
  fit --fits <a|b> <file>  Fit a test set's flights as the report does and write to <file>, as
                           CBOR, the fits it counts the drag, impulse and mass on, then the
                           fits of flights with a track logger, the wind's. Checks first that
                           <file> can be written, and refuses fewer than the 1,000 fits the
                           report counts. Read a set's kept fits only as ADR-384 decision 4
                           allows.
  fit --try <set> <count> [--track]
                           Fit a set's first flights, or with --track its first flights with a
                           track logger, print each parameter's shares and counts on them by both
                           methods, the posteriors' effective draws, and the seconds a fit takes;
                           writes nothing.";

/// The report's path under the repository, without its extension.
const REPORT: &str = "validation/reports/fit-intervals";
/// Flights with a track logger the shares are fitted on, from the calibration set.
const CALIBRATION_TRACK_FLIGHTS: u64 = 1_000;
/// Flights with a track logger the wind is counted on, from each test set. The wind's errors have
/// long tails, so a narrowed interval moves few flights: at 1,010 the probe narrowed to 0.8 came
/// out at the edge of its band on set B, and the bands are drawn tighter here for every count.
const TRACK_FLIGHTS: u64 = 1_500;
/// Flights counted on the drag, impulse and mass, from each test set: each with something to fit,
/// since a log that said nothing states its range whatever the fit does.
const COUNTED_FLIGHTS: usize = 1_000;
/// Flights fitted from each test set to find them, at the first of which about 82% have something
/// to fit (the report prints it).
const FIT_FLIGHTS: u64 = 1_300;
/// Flights of set A given pure noise in place of their logs.
const NOISE_FLIGHTS: u64 = 200;
/// Pure noise, each given in place of a log: what fills it, and its size, m.
const NOISES: [Noise; 7] = [
    // A sensor's size and a flight's, so that the reader may find a climb in it.
    Noise {
        how: Noisy::Log,
        size_m: 5.0,
        track_m: None,
    },
    Noise {
        how: Noisy::Log,
        size_m: 1_000.0,
        track_m: None,
    },
    // Past the reader, which turns those away: the fit itself, at sizes from a sensor's to a
    // flight's, of height alone and with a track of noise, which is what the wind listens to.
    Noise {
        how: Noisy::Bins,
        size_m: 5.0,
        track_m: None,
    },
    Noise {
        how: Noisy::Bins,
        size_m: 50.0,
        track_m: None,
    },
    Noise {
        how: Noisy::Bins,
        size_m: 1_000.0,
        track_m: None,
    },
    Noise {
        how: Noisy::Bins,
        size_m: 5.0,
        track_m: Some(5.0),
    },
    Noise {
        how: Noisy::Bins,
        size_m: 1_000.0,
        track_m: Some(5.0),
    },
];

/// What's given in place of a log.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Noise {
    how: Noisy,
    size_m: f64,
    track_m: Option<f64>,
}

/// How noise reaches a fit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Noisy {
    /// In place of a log's heights, through the reader.
    Log,
    /// As the bins the reader would have handed on.
    Bins,
}

/// Flights `indices` of `set`, or pure noise of `noise_size_m` in place of their logs, on every
/// core, in index order. Each thread takes the next flight left, since a fit with a posterior to
/// draw costs many times one with nothing to fit. The calibration set's fits draw no posterior: only
/// the least-squares shares are fitted there.
fn fit_set(
    set: Set,
    indices: &[u64],
    files: &DesignFiles,
    noise: Option<Noise>,
) -> Result<Vec<FlightFit>, String> {
    fit_set_with(set, indices, files, noise, 0.0)
}

/// [`fit_set`] with every height of a flight's own log a factor `1 + moved` higher first: 0 for
/// none, which changes no bit, or a change the size of rounding ([`ROUNDING`]). Noise given in
/// place of a log is left as it is.
fn fit_set_with(
    set: Set,
    indices: &[u64],
    files: &DesignFiles,
    noise: Option<Noise>,
    moved: f64,
) -> Result<Vec<FlightFit>, String> {
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let bayesian = set != Set::Calibration;
    let next = AtomicUsize::new(0);
    let results: Vec<Result<Vec<FlightFit>, String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                let next = &next;
                scope.spawn(move || -> Result<Vec<FlightFit>, String> {
                    let mut flyer = Flyer::new(files.clone());
                    let mut tables = BTreeMap::new();
                    let mut made = Vec::new();
                    while let Some(&index) = indices.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let flight = flyer
                            .flight(set, index)
                            .map_err(|e| format!("{set:?} flight {index}: {e}"))?;
                        let log = match noise {
                            Some(Noise {
                                how: Noisy::Bins,
                                size_m,
                                track_m,
                            }) => {
                                made.push(fits::fit_noise_bins(
                                    &flight,
                                    set,
                                    bayesian,
                                    size_m,
                                    track_m,
                                    files,
                                    &mut tables,
                                ));
                                continue;
                            }
                            Some(Noise {
                                how: Noisy::Log,
                                size_m,
                                ..
                            }) => fits::noise_log(&flight.log, size_m, set.seed(), index),
                            None => {
                                let mut log = flight.log.clone();
                                for height_m in &mut log.altitude_m {
                                    *height_m *= 1.0 + moved;
                                }
                                log
                            }
                        };
                        made.push(
                            fits::fit_log(&log, &flight, set, bayesian, files, &mut tables)
                                .map_err(|e| format!("{set:?} flight {index}: {e}"))?,
                        );
                    }
                    Ok(made)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err("a thread panicked".to_owned()))
            })
            .collect()
    });
    let mut flights = Vec::new();
    for result in results {
        flights.extend(result?);
    }
    flights.sort_by_key(|f| f.index);
    Ok(flights)
}

/// Flights `0..count`.
fn first(count: u64) -> Vec<u64> {
    (0..count).collect()
}

/// `set`'s first `flights` flights; the first `track_flights` of its flights with a track logger;
/// and those of the latter past the former, which are fitted on their own.
fn with_track(set: Set, flights: u64, track_flights: u64) -> (Vec<u64>, Vec<u64>, Vec<u64>) {
    let track = fits::track_flights(set, track_flights);
    let extra = track.iter().copied().filter(|k| *k >= flights).collect();
    (first(flights), track, extra)
}

/// The fits of `made` and `more` whose flights are in `track`, each once.
fn tracked(track: &[u64], made: &[FlightFit], more: &[FlightFit]) -> Vec<FlightFit> {
    made.iter()
        .chain(more)
        .filter(|f| track.contains(&f.index))
        .cloned()
        .collect()
}

/// `set`'s flights and the wind's flights with a track, fitted, each once.
fn fit_with_track(
    set: Set,
    flights: u64,
    track_flights: u64,
    files: &DesignFiles,
) -> Result<(Vec<FlightFit>, Vec<FlightFit>), String> {
    let (whole, track, extra) = with_track(set, flights, track_flights);
    let made = fit_set(set, &whole, files, None)?;
    let more = fit_set(set, &extra, files, None)?;
    let tracked = tracked(&track, &made, &more);
    Ok((made, tracked))
}

/// The fits of `fits` whose heights' residual lies within [`fits::RESIDUAL_SPLIT_M`], by `within`,
/// or at it and past it: the two classes the report counts apart, which the shares, one pair for
/// both, cover unequally (issue #1108). A fit with no residual is in neither.
fn of_residual(fits: &[FlightFit], within: bool) -> Vec<FlightFit> {
    fits.iter()
        .filter(|f| {
            f.rms_m
                .is_some_and(|rms_m| (rms_m < fits::RESIDUAL_SPLIT_M) == within)
        })
        .cloned()
        .collect()
}

/// Writes kept fits, a pair of runs, to `path` as CBOR: JSON has no NaN, and a fit's truth, misfit
/// or standard error may be one, so a JSON file couldn't be read back as fits (the parts are
/// written so too, [`write_part`]).
fn write_kept(path: &Path, first: &[FlightFit], second: &[FlightFit]) -> Result<(), String> {
    let mut bytes = Vec::new();
    ciborium::into_writer(&(first, second), &mut bytes).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// Whether kept fits can be written to `path`, tried before the fitting: it is opened to
/// append, so an existing file isn't emptied before the fits are made (writing them replaces it),
/// and a missing one is created empty.
fn writable(path: &Path) -> Result<(), String> {
    fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .map(drop)
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Kept fits written by [`write_kept`].
fn read_kept(path: &Path) -> Result<(Vec<FlightFit>, Vec<FlightFit>), String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    ciborium::from_reader(bytes.as_slice()).map_err(|e| format!("{}: {e}", path.display()))
}

/// One run of fits the report reads: flights `indices` of `set`, each fitted to its log, or to
/// `noise` in its place.
struct Run {
    set: Set,
    indices: Vec<u64>,
    noise: Option<Noise>,
}

/// The report's runs, in order: for set A and then set B, its first [`FIT_FLIGHTS`] flights, then
/// the wind's flights with a track past them; then set A's first [`NOISE_FLIGHTS`] given each of
/// [`NOISES`]; then the calibration set's flights and its flights with a track past them, which
/// the shares in force are held to.
fn runs() -> Vec<Run> {
    let mut runs = Vec::new();
    for set in [Set::A, Set::B] {
        let (whole, _, extra) = with_track(set, FIT_FLIGHTS, TRACK_FLIGHTS);
        for indices in [whole, extra] {
            runs.push(Run {
                set,
                indices,
                noise: None,
            });
        }
    }
    for given in NOISES {
        runs.push(Run {
            set: Set::A,
            indices: first(NOISE_FLIGHTS),
            noise: Some(given),
        });
    }
    let (whole, _, extra) = with_track(
        Set::Calibration,
        Set::Calibration.count(),
        CALIBRATION_TRACK_FLIGHTS,
    );
    for indices in [whole, extra] {
        runs.push(Run {
            set: Set::Calibration,
            indices,
            noise: None,
        });
    }
    runs
}

/// The runs past the report's: the calibration set's two.
const CALIBRATION_RUNS: usize = 2;

impl Run {
    /// Its name in the slice: its set's, and the noise given in place of its logs.
    fn name(&self) -> String {
        match self.noise {
            None => self.set.name().to_owned(),
            Some(Noise {
                how,
                size_m,
                track_m,
            }) => format!(
                "{} given noise of ±{size_m} m{} {}",
                self.set.name(),
                track_m.map_or(String::new(), |track_m| format!(
                    " and a track of ±{track_m} m"
                )),
                match how {
                    Noisy::Log => "in place of its log",
                    Noisy::Bins => "past the reader",
                }
            ),
        }
    }
}

/// Part `number` of `of` of the report's fits: every `of`th flight of each run, from its
/// `number`th (counted from 1). The parts of one split fit each flight once between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Part {
    number: usize,
    of: usize,
}

impl Part {
    /// Every flight, in one part.
    const WHOLE: Self = Self { number: 1, of: 1 };

    /// `k/n`, with `n` at least 1 and `k` from 1 to `n`.
    fn parse(text: &str) -> Result<Self, String> {
        let wrong = || format!("--part takes k/n, k from 1 to n, not {text}");
        let (number, of) = text.split_once('/').ok_or_else(wrong)?;
        let part = Self {
            number: number.parse().map_err(|_| wrong())?,
            of: of.parse().map_err(|_| wrong())?,
        };
        if part.number == 0 || part.number > part.of {
            return Err(wrong());
        }
        Ok(part)
    }

    /// This part's flights of a run.
    fn of_run(self, indices: &[u64]) -> Vec<u64> {
        indices
            .iter()
            .copied()
            .skip(self.number - 1)
            .step_by(self.of)
            .collect()
    }

    /// Part `self` of `outer`'s flights, as one part of a run: every `self.of`th of `outer`'s,
    /// from its `self.number`th, is every `outer.of * self.of`th flight of the run, from its
    /// `outer.number + (self.number - 1) * outer.of`th.
    /// Refuses a split too fine to count.
    fn within(self, outer: Self) -> Result<Self, String> {
        let number = (self.number - 1)
            .checked_mul(outer.of)
            .and_then(|n| n.checked_add(outer.number));
        match (number, outer.of.checked_mul(self.of)) {
            (Some(number), Some(of)) => Ok(Self { number, of }),
            _ => Err(format!(
                "--part {}/{} is too fine a split",
                self.number, self.of
            )),
        }
    }

    /// This part's file in `dir`.
    fn file(self, dir: &Path) -> PathBuf {
        dir.join(format!("fit-part-{}-of-{}.cbor", self.number, self.of))
    }
}

/// A part's fits, run by run in [`runs`]' order, as one CI job hands them to the next. CBOR keeps
/// each number's bits; JSON can't, as it has no NaN, and the misfit's cut counts NaNs.
#[derive(Debug, Serialize, Deserialize)]
struct PartFile {
    part: Part,
    /// What fitted the part ([`Maker`]); empty in a file from before it was kept.
    #[serde(default)]
    made_by: Maker,
    fits: Vec<Vec<FlightFit>>,
}

/// What makes fits: the program and the design files it flies, by one SHA-256 of both. Another
/// build of the program has another, and so do other design files.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Maker(String);

impl Maker {
    /// This program flying `files`. It reads the program's file as it stands on disk, which a build
    /// may replace while the program runs: take it before the fits, never after.
    fn of(files: &DesignFiles) -> Result<Self, String> {
        let path = std::env::current_exe().map_err(|e| format!("this program's path: {e}"))?;
        let program = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let designs = (0..).map_while(|design| files.json(design));
        let mut hasher = Sha256::new();
        for text in std::iter::once(program.as_slice()).chain(designs.map(str::as_bytes)) {
            // Each text's length first, so that no two lists of texts run together alike.
            hasher.update((text.len() as u64).to_le_bytes());
            hasher.update(text);
        }
        Ok(Self(hasher.finalize().iter().fold(
            String::new(),
            |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            },
        )))
    }
}

/// Whose parts [`fits_from_parts`] takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MadeBy<'a> {
    /// This maker's alone, the running program's. What comes of them is then what the program would
    /// make in one run, so it can be written as the report.
    Only(&'a Maker),
    /// Any maker's: CI builds the program on each part's machine. For a check with room for another
    /// platform, never for writing.
    Any,
}

/// `part`'s fits, run by run in [`runs`]' order.
fn fit_runs(files: &DesignFiles, part: Part) -> Result<Vec<Vec<FlightFit>>, String> {
    runs()
        .iter()
        .map(|run| fit_set(run.set, &part.of_run(&run.indices), files, run.noise))
        .collect()
}

/// Writes `part`'s `fits`, made by `made_by`, to its file in `dir`, and returns the file's path.
fn write_part(
    dir: &Path,
    part: Part,
    made_by: Maker,
    fits: Vec<Vec<FlightFit>>,
) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let path = part.file(dir);
    let mut bytes = Vec::new();
    let file = PartFile {
        part,
        made_by,
        fits,
    };
    ciborium::into_writer(&file, &mut bytes).map_err(|e| e.to_string())?;
    fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

/// The report's fits from the part files (`*.cbor`) in `dir`, as [`fit_runs`] makes them in one
/// part. Refused unless the files are parts 1 to `n` of one split, each once, give back each run's
/// flights once each, and are `made_by`'s.
fn fits_from_parts(dir: &Path, made_by: MadeBy<'_>) -> Result<Vec<Vec<FlightFit>>, String> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.extension().is_some_and(|x| x == "cbor") {
            paths.push(path);
        }
    }
    paths.sort();
    let runs = runs();
    let flights: usize = runs.iter().map(|run| run.indices.len()).sum();
    let mut fits: Vec<Vec<FlightFit>> = vec![Vec::new(); runs.len()];
    let mut seen = BTreeSet::new();
    let mut split = None;
    for path in &paths {
        let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let file: PartFile = ciborium::from_reader(bytes.as_slice())
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if let MadeBy::Only(maker) = made_by
            && file.made_by != *maker
        {
            return Err(format!(
                "{}: fitted by another build of this program, or from other design files; fit the \
                 part again with this one",
                path.display()
            ));
        }
        let Part { number, of } = file.part;
        if of > flights {
            return Err(format!(
                "{}: a split in {of} parts, more than the report's {flights} flights",
                path.display()
            ));
        }
        let of_all = *split.get_or_insert(of);
        if of != of_all {
            return Err(format!(
                "{}: a part of {of}, where another file's is of {of_all}",
                path.display()
            ));
        }
        if number == 0 || number > of || !seen.insert(number) {
            return Err(format!(
                "{}: part {number} of {of}, out of range or there twice",
                path.display()
            ));
        }
        if file.fits.len() != runs.len() {
            return Err(format!(
                "{}: {} runs, where the report has {}",
                path.display(),
                file.fits.len(),
                runs.len()
            ));
        }
        for (all, mine) in fits.iter_mut().zip(file.fits) {
            all.extend(mine);
        }
    }
    let Some(of) = split else {
        return Err(format!("{}: no part files (*.cbor)", dir.display()));
    };
    let missing: Vec<usize> = (1..=of).filter(|n| !seen.contains(n)).collect();
    if !missing.is_empty() {
        return Err(format!("parts {missing:?} of {of} are missing"));
    }
    for (run, all) in runs.iter().zip(&mut fits) {
        all.sort_by_key(|f| f.index);
        let mut want = run.indices.clone();
        want.sort_unstable();
        if !all.iter().map(|f| f.index).eq(want.iter().copied()) {
            return Err(format!(
                "a run of set {:?}'s {} flights came back from the parts as {} fits, not each once",
                run.set,
                want.len(),
                all.len()
            ));
        }
    }
    Ok(fits)
}

/// A parameter's check on a set, for the report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct SetReport {
    set: Set,
    /// Flights counted, each with something to fit.
    flights: u64,
    /// The set's first flights that it took to find them.
    drawn: u64,
    /// Of those, the logs with nothing to fit, each parameter then as stated, and not counted.
    said_nothing: u64,
    /// Of those, the logs whose only height is a GNSS receiver's, from which the reader takes no
    /// apogee.
    said_nothing_gnss_alone: u64,
    /// Flights counted here or for the wind whose fit, or whose truth's fit, reached its step limit.
    not_converged: u64,
    /// The largest residual of any fit to a flight drawn or of the wind's, refused ones included, as a
    /// share of the spread of the heights read.
    largest_misfit: f64,
    /// The least-squares fit's checks.
    checks: Vec<Check>,
    /// The Bayesian option's, on the same flights.
    bayesian: Vec<Check>,
    /// What its draws came to.
    draws: Draws,
}

/// What the Bayesian option's draws came to on a set's flights counted here or for the wind, each
/// once.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Draws {
    /// Fits with a posterior drawn.
    posteriors: u64,
    /// Fits with something to fit and no posterior drawn.
    without: u64,
    /// Posteriors whose draws read fell short of `MIN_EFFECTIVE_DRAWS`.
    too_few: u64,
    /// The least of the posteriors' effective draws, their 10% point and their median.
    least_effective: f64,
    tenth_effective: f64,
    median_effective: f64,
    /// Draws made, the pilots' included, and of them those that failed.
    made: u64,
    failed: u64,
}

impl Draws {
    /// Over `fits`.
    fn of<'a>(fits: impl Iterator<Item = &'a FlightFit>) -> Self {
        let fits: Vec<&FlightFit> = fits.filter(|f| f.fitted).collect();
        let mut effective: Vec<f64> = fits
            .iter()
            .filter_map(|f| f.posterior.as_ref())
            .map(|p| p.effective_draws)
            .collect();
        effective.sort_by(f64::total_cmp);
        let at = |share: f64| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                clippy::cast_precision_loss,
                reason = "an index into a list of fits"
            )]
            let k = (share * effective.len() as f64) as usize;
            effective.get(k).copied().unwrap_or(f64::NAN)
        };
        Self {
            posteriors: effective.len() as u64,
            without: fits.iter().filter(|f| f.posterior.is_none()).count() as u64,
            too_few: fits
                .iter()
                .filter_map(|f| f.posterior.as_ref())
                .filter(|p| !p.enough)
                .count() as u64,
            least_effective: effective.first().copied().unwrap_or(f64::NAN),
            tenth_effective: at(0.1),
            median_effective: at(0.5),
            made: fits
                .iter()
                .filter_map(|f| f.posterior.as_ref())
                .map(|p| p.draws as u64)
                .sum(),
            failed: fits
                .iter()
                .filter_map(|f| f.posterior.as_ref())
                .map(|p| p.failed as u64)
                .sum(),
        }
    }
}

/// One size of noise's identification, for the report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct NoiseReport {
    how: Noisy,
    size_m: f64,
    track_m: Option<f64>,
    /// The least residual, as a share of the spread of the heights read, of those that came to one.
    smallest_misfit: Option<f64>,
    flights: u64,
    said_nothing: u64,
    /// The least-squares fit's.
    identified: BTreeMap<Asked, Identification>,
    /// The Bayesian option's.
    bayesian: BTreeMap<Asked, Identification>,
}

/// The committed report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Report {
    about: String,
    /// Each parameter's shares on a log of height alone, then one with a horizontal track.
    shares: BTreeMap<Asked, [Shares; 2]>,
    sets: Vec<SetReport>,
    noise: Vec<NoiseReport>,
}

fn three(x: f64) -> f64 {
    hpr_forensics::synthetic::intervals::three_figures(x)
}

/// How far apart two platforms' reports may stand: the same seeds fly with another math library,
/// so a flight near an interval's end can fall on its other side. Read on CI's Linux runner
/// against the report macOS wrote (ADR-316).
const OTHER_PLATFORM_FLIGHTS: u64 = 5;
/// The same for a figure that isn't a count, its share of the larger; the report's figures are held
/// to three, and a mean error sits near zero, hence the second, absolute allowance.
const OTHER_PLATFORM_SHARE: f64 = 0.05;
const OTHER_PLATFORM_ABSOLUTE: f64 = 0.002;

/// The failed draws another platform's set may stand off the committed set's: the failures of
/// the [`OTHER_PLATFORM_FLIGHTS`] posteriors among `fits` that failed most, and never less than
/// that many draws. A failed draw isn't an event of its own. A posterior's draws are made around
/// its flight's least-squares fit, and a draw fails where its flight can't be flown or its weight
/// isn't finite, so one posterior can fail many draws while most fail none. Another platform's
/// slightly different fit moves where the draws land, and so can move which fail. The room lets five
/// posteriors stand otherwise, as a count lets five flights (ADR-372; #1602: set B's flight 3328
/// failed 12 draws on macOS and 31 on Linux). The posteriors are those of the platform that makes
/// the report being checked, so a rise confined to five posteriors passes whatever its size.
fn failed_room<'a>(fits: impl Iterator<Item = &'a FlightFit>) -> u64 {
    let mut failed: Vec<u64> = fits
        .filter(|f| f.fitted)
        .filter_map(|f| f.posterior.as_ref())
        .map(|p| p.failed as u64)
        .collect();
    failed.sort_unstable_by(|a, b| b.cmp(a));
    let most: u64 = failed
        .iter()
        .take(usize::try_from(OTHER_PLATFORM_FLIGHTS).unwrap_or(usize::MAX))
        .sum();
    most.max(OTHER_PLATFORM_FLIGHTS)
}

/// What separates a report from the committed one.
#[derive(Default)]
struct Apart {
    differing: u64,
    most_flights: u64,
    /// The most a set's failed draws stand off, which [`Apart::failed_rooms`] holds.
    most_failed: u64,
    most_share: f64,
    broken: Vec<String>,
    /// Each set's room for its failed draws, in the report's order ([`failed_room`]); a set
    /// without one has the flights' room.
    failed_rooms: Vec<u64>,
}

impl Apart {
    fn walk(&mut self, at: &str, committed: &serde_json::Value, made: &serde_json::Value) {
        use serde_json::Value;
        match (committed, made) {
            (Value::Object(a), Value::Object(b)) => {
                if a.len() != b.len() {
                    self.broken.push(format!("{at}: its fields differ"));
                }
                for (key, value) in a {
                    match b.get(key) {
                        Some(other) => self.walk(&format!("{at}/{key}"), value, other),
                        None => self.broken.push(format!("{at}/{key}: not made")),
                    }
                }
            }
            (Value::Array(a), Value::Array(b)) => {
                if a.len() != b.len() {
                    self.broken.push(format!("{at}: its length differs"));
                }
                for (k, (value, other)) in a.iter().zip(b).enumerate() {
                    self.walk(&format!("{at}/{k}"), value, other);
                }
            }
            (Value::Number(a), Value::Number(b)) if a != b => {
                self.differing += 1;
                if let (Some(a), Some(b)) = (a.as_u64(), b.as_u64()) {
                    let flights = a.abs_diff(b);
                    // A posterior makes 500 draws, so the draws made, 500 for each posterior,
                    // may stand as many draws off as the posteriors may flights. A set's failed
                    // draws may stand off by its room, the failures of the five posteriors that
                    // failed most ([`failed_room`], ADR-372).
                    let failed_set = at
                        .strip_prefix("/sets/")
                        .and_then(|rest| rest.strip_suffix("/draws/failed"))
                        .and_then(|k| k.parse::<usize>().ok());
                    if failed_set.is_some() {
                        self.most_failed = self.most_failed.max(flights);
                    } else {
                        self.most_flights = self.most_flights.max(flights);
                    }
                    let allowed = if at.ends_with("/draws/made") {
                        OTHER_PLATFORM_FLIGHTS * (POSTERIOR_PILOT + POSTERIOR_DRAWS) as u64
                    } else if let Some(k) = failed_set {
                        self.failed_rooms
                            .get(k)
                            .copied()
                            .unwrap_or(OTHER_PLATFORM_FLIGHTS)
                    } else {
                        OTHER_PLATFORM_FLIGHTS
                    };
                    if flights > allowed {
                        self.broken.push(format!("{at}: {a} committed, {b} made"));
                    }
                } else if a.is_f64() != b.is_f64() {
                    self.broken.push(format!("{at}: a count against a figure"));
                } else {
                    let (a, b) = (
                        a.as_f64().unwrap_or(f64::NAN),
                        b.as_f64().unwrap_or(f64::NAN),
                    );
                    let apart = (a - b).abs();
                    let share = apart / a.abs().max(b.abs());
                    self.most_share = self.most_share.max(share);
                    if !(apart <= OTHER_PLATFORM_ABSOLUTE || share <= OTHER_PLATFORM_SHARE) {
                        self.broken.push(format!("{at}: {a} committed, {b} made"));
                    }
                }
            }
            _ if committed != made => self.broken.push(format!("{at}: not as committed")),
            _ => {}
        }
    }
}

/// The known gaps of `sets` ([`fits::KNOWN_GAPS`]) that have grown: a count below more than
/// `room` flights past the recorded one, by any flight on the platform that writes the report and
/// by more than the other platforms' room ([`OTHER_PLATFORM_FLIGHTS`]) elsewhere. `room` is 0
/// where the report is written or read as committed, and the other platforms' room where another
/// platform makes the fits.
fn grown_gaps(sets: &[SetReport], room: u64) -> Vec<String> {
    let mut grown = Vec::new();
    for set in sets {
        for check in &set.checks {
            let Some(recorded) = known_gap(set.set, check.asked) else {
                continue;
            };
            let below = check.test.counts.below;
            if below > recorded + room {
                grown.push(format!(
                    "{:?}, least squares, {}: {below} below, past the {recorded} recorded{}: the \
                     known gap has grown ({})",
                    set.set,
                    check.asked.name(),
                    if room == 0 {
                        String::new()
                    } else {
                        format!(" and the {room} another platform may stand off")
                    },
                    gap_record(check.asked).0
                ));
            }
        }
    }
    grown
}

/// The record of `asked`'s known gap ([`fits::KNOWN_GAPS`]): its name, and its file under
/// `docs/decisions`.
fn gap_record(asked: Asked) -> (&'static str, &'static str) {
    if asked == Asked::DragScale {
        (
            "ADR-368",
            "0368-the-fits-drag-interval-fails-set-bs-test-on-the-default-flight-recorded.md",
        )
    } else {
        (
            "ADR-495",
            "0495-the-fits-wind-toward-the-east-fails-set-as-test-recorded.md",
        )
    }
}

/// Whether `test` fails as a known gap does ([`fits::KNOWN_GAPS`]): the band on the share below lies
/// above 5%, and the bands on the share above and the share inside hold 5% and 90%.
fn fails_below_alone(test: &Test) -> bool {
    test.below.low > MISS_SHARE && test.above.holds(MISS_SHARE) && test.inside.holds(INSIDE_SHARE)
}

/// What doesn't come out as it must in `set`'s `checks` by `method`: a least-squares interval
/// failing ADR-257's test or a probe of it passing, and on set A a scale not identified by either
/// method. A least-squares interval among the [`fits::KNOWN_GAPS`] must fail as recorded instead;
/// on a platform whose counts may stand `room` flights off the recorded ones (0 on the one that
/// writes the report), it may also pass with its count below that near the recorded one. The
/// Bayesian option's counts and probes break nothing yet: they don't pass on either
/// set, and passing is M7.3c4's (ADR-320 §8). It reads each test's stored bands, worked out from
/// its counts when the report was made; `fit --slice` reads a committed report's so, and doesn't
/// work them out again.
fn check_problems(set: Set, method: Method, checks: &[Check], room: u64) -> Vec<String> {
    let mut broken = Vec::new();
    let name = method.name();
    let held = method == Method::LeastSquares;
    for check in checks {
        let c = check.test.counts;
        let recorded = known_gap(set, check.asked).filter(|_| held);
        let known = recorded.is_some();
        let near = check.test.passes() && recorded.is_some_and(|below| c.below + room >= below);
        if known && !fails_below_alone(&check.test) && !near {
            broken.push(format!(
                "{set:?}, {name}, {}: {} below, {} inside, {} above of {}: {} ({})",
                check.asked.name(),
                c.below,
                c.inside,
                c.above,
                c.given,
                if check.test.passes() {
                    "passes the test: take it off the known gaps"
                } else {
                    "fails the test past its lower tail, the known gap"
                },
                gap_record(check.asked).0
            ));
        }
        if held && !known && !check.test.passes() {
            broken.push(format!(
                "{set:?}, {name}, {}: {} below, {} inside, {} above of {}: fails the test",
                check.asked.name(),
                c.below,
                c.inside,
                c.above,
                c.given
            ));
        }
        for (probe, test) in &check.probes {
            let c = test.counts;
            if held && test.passes() {
                broken.push(format!(
                    "{set:?}, {name}, {}: the probe {} passes, {} below, {} inside, {} above of {}",
                    check.asked.name(),
                    probe.name(),
                    c.below,
                    c.inside,
                    c.above,
                    c.given
                ));
            }
        }
        if set == Set::A
            && matches!(check.asked, Asked::DragScale | Asked::ImpulseScale)
            && !check.identification.identified
        {
            broken.push(format!(
                "{name}, {}: not identified on set A, median {} against {} stated",
                check.asked.name(),
                check.identification.median_width,
                check.identification.stated_width
            ));
        }
    }
    broken
}

/// What doesn't come out as it must in a committed `report`, read from its stored bands, counts and
/// shares without a fit:
/// each set's [`check_problems`], too few flights counted, a log with nothing to fit that isn't a
/// GNSS receiver's alone, a residual past the misfit's cut, anything identified on pure noise, and
/// shares other than the library's.
fn report_problems(report: &Report) -> Vec<String> {
    let mut broken = grown_gaps(&report.sets, 0);
    for set in &report.sets {
        broken.extend(check_problems(
            set.set,
            Method::LeastSquares,
            &set.checks,
            0,
        ));
        broken.extend(check_problems(set.set, Method::Bayesian, &set.bayesian, 0));
        if set.flights < COUNTED_FLIGHTS as u64 {
            broken.push(format!(
                "{:?}: {} flights counted, under {COUNTED_FLIGHTS}",
                set.set, set.flights
            ));
        }
        if set.said_nothing_gnss_alone != set.said_nothing {
            broken.push(format!(
                "{:?}: {} logs had nothing to fit, {} of them a GNSS receiver's alone",
                set.set, set.said_nothing, set.said_nothing_gnss_alone
            ));
        }
        if set.largest_misfit.is_nan() || set.largest_misfit > hpr_forensics::fit::MISFIT_SHARE {
            broken.push(format!(
                "{:?}: a fit stands past the misfit's cut, {} of the spread",
                set.set, set.largest_misfit
            ));
        }
    }
    for noise in &report.noise {
        for (method, ids) in [
            (Method::LeastSquares, &noise.identified),
            (Method::Bayesian, &noise.bayesian),
        ] {
            for (asked, id) in ids {
                if id.identified {
                    broken.push(format!(
                        "{}, {}: identified on noise of ±{} m",
                        method.name(),
                        asked.name(),
                        noise.size_m
                    ));
                }
            }
        }
    }
    for asked in ASKED {
        let library = [fits::shares(asked, false), fits::shares(asked, true)];
        if report.shares.get(&asked) != Some(&library) {
            broken.push(format!(
                "{asked:?}: the report's shares aren't the library's, {library:?}"
            ));
        }
    }
    broken
}

/// The set's report, with what doesn't come out as it must ([`check_problems`], by each method,
/// with its `room`).
fn set_report(
    set: Set,
    fits_made: &[FlightFit],
    tracked: &[FlightFit],
    room: u64,
) -> (SetReport, Vec<String>) {
    let mut broken = Vec::new();
    let by = |method: Method| -> Vec<Check> {
        ASKED
            .iter()
            .map(|&asked| {
                let on = if asked.stated_on_height_alone() {
                    fits_made
                } else {
                    tracked
                };
                fits::check_by(method, asked, on)
            })
            .collect()
    };
    let (checks, bayesian) = (by(Method::LeastSquares), by(Method::Bayesian));
    broken.extend(check_problems(set, Method::LeastSquares, &checks, room));
    broken.extend(check_problems(set, Method::Bayesian, &bayesian, room));
    (
        SetReport {
            set,
            flights: fits_made.len() as u64,
            drawn: 0,
            said_nothing: 0,
            said_nothing_gnss_alone: 0,
            not_converged: 0,
            largest_misfit: 0.0,
            checks,
            bayesian,
            draws: Draws::of(std::iter::empty()),
        },
        broken,
    )
}

/// Rounds a report's real numbers to three figures, so that its text moves only with a result.
fn rounded(mut report: Report) -> Report {
    for set in &mut report.sets {
        set.largest_misfit = three(set.largest_misfit);
        for check in set.checks.iter_mut().chain(&mut set.bayesian) {
            check.mean_error = three(check.mean_error);
            let id = &mut check.identification;
            id.median_width = three(id.median_width);
            id.stated_width = three(id.stated_width);
        }
        let draws = &mut set.draws;
        draws.least_effective = three(draws.least_effective);
        draws.tenth_effective = three(draws.tenth_effective);
        draws.median_effective = three(draws.median_effective);
    }
    for noise in &mut report.noise {
        noise.smallest_misfit = noise.smallest_misfit.map(three);
        for id in noise
            .identified
            .values_mut()
            .chain(noise.bayesian.values_mut())
        {
            id.median_width = three(id.median_width);
            id.stated_width = three(id.stated_width);
        }
    }
    report
}

/// A table of `checks`' counts, probes and identification.
fn counts_table(out: &mut String, checks: &[Check]) {
    let _ = writeln!(
        out,
        "| Parameter | Below | Inside | Above | Test | Narrowed, widened, shifted | Mean error | \
         Median width / stated | Identified |\n|---|---:|---:|---:|---|---|---:|---:|---|"
    );
    for c in checks {
        let probes: Vec<&str> = c
            .probes
            .values()
            .map(|t| if t.passes() { "passes" } else { "fails" })
            .collect();
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {} | {} / {} | {} |",
            c.asked.name(),
            c.test.counts.below,
            c.test.counts.inside,
            c.test.counts.above,
            if c.test.passes() { "passes" } else { "fails" },
            probes.join(", "),
            c.mean_error,
            c.identification.median_width,
            c.identification.stated_width,
            if c.identification.identified {
                "yes"
            } else {
                "no"
            }
        );
    }
}

/// A table of `checks`' counts by design.
fn design_table(out: &mut String, checks: &[Check]) {
    let names: Vec<String> = checks
        .first()
        .map(|c| c.by_design.keys().cloned().collect())
        .unwrap_or_default();
    let header: Vec<&str> = checks.iter().map(|c| c.asked.name()).collect();
    let _ = writeln!(out, "| Design | {} |", header.join(" | "));
    let _ = writeln!(out, "|---|{}", "---:|".repeat(checks.len()));
    for name in &names {
        let cells: Vec<String> = checks
            .iter()
            .map(|c| {
                let d = c.by_design.get(name).copied().unwrap_or_default();
                format!("{} / {} / {}", d.below, d.inside, d.above)
            })
            .collect();
        let _ = writeln!(out, "| {name} | {} |", cells.join(" | "));
    }
}

/// The report's page.
fn page(report: &Report) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# The fit's 90% intervals: least squares and Bayesian\n\n{}\n\nWritten by `cargo xtask fit`. \
         How to read it: [the fit's page](../../docs/physics/flight-fit.md).\n",
        report.about
    );
    for set in &report.sets {
        let _ = writeln!(
            out,
            "## Set {:?}: {} flights counted\n\nOf its first {}, {} had nothing to fit and aren't \
             counted, {} of them logs whose only height is a GNSS receiver's, from which the reader \
             takes no apogee. A wind is counted on the {} of {TRACK_FLIGHTS} flights of the logger \
             with a track, some past these, fitted with a track read. Of the flights counted here or \
             for the wind, {} reached the fit's step limit. The largest residual of any of them is {} \
             of the spread of the heights read; past {} a fit says nothing.\n\n### Least squares\n",
            set.set,
            set.flights,
            set.drawn,
            set.said_nothing,
            set.said_nothing_gnss_alone,
            set.checks
                .iter()
                .find(|c| c.asked == Asked::WindEast)
                .map_or(0, |c| c.test.counts.given),
            set.not_converged,
            set.largest_misfit,
            hpr_forensics::fit::MISFIT_SHARE,
        );
        counts_table(&mut out, &set.checks);
        for check in &set.checks {
            if known_gap(set.set, check.asked).is_some() {
                let (record, file) = gap_record(check.asked);
                let _ = writeln!(
                    out,
                    "\nThe interval on the {} fails the test on this set, and is recorded as failing: \
                     more of its truths lie below it than the 5% a 90% interval allows. Its other \
                     two counts hold. Why it stands, and what tracks it: \
                     [{record}](../../docs/decisions/{file}).",
                    // The wind's name carries its unit, for a table's column.
                    check.asked.name().trim_end_matches(", m/s")
                );
            }
        }
        let _ = writeln!(out, "\nBy design (below / inside / above):\n");
        design_table(&mut out, &set.checks);
        let header: Vec<&str> = set.checks.iter().map(|c| c.asked.name()).collect();
        let _ = writeln!(
            out,
            "\nBy how well the flight's heights fit (below / inside / above):\n"
        );
        let _ = writeln!(out, "| Residual | {} |", header.join(" | "));
        let _ = writeln!(out, "|---|{}", "---:|".repeat(set.checks.len()));
        for name in ["heights fit within 1 m", "heights fit to 1 m or worse"] {
            let cells: Vec<String> = set
                .checks
                .iter()
                .map(|c| {
                    let d = c.by_residual.get(name).copied().unwrap_or_default();
                    format!("{} / {} / {}", d.below, d.inside, d.above)
                })
                .collect();
            let _ = writeln!(out, "| {name} | {} |", cells.join(" | "));
        }
        let d = set.draws;
        let _ = writeln!(
            out,
            "\n### Bayesian\n\nThe posterior's 5% and 95% points, as they come. Of the {} flights \
             counted here or for the wind with a posterior drawn, {} fell short of {} effective draws; \
             their effective draws run from {}, with a 10% point of {} and a median of {}. Of the {} \
             draws made, the pilots' included, {} failed; {} flights with something to fit have no \
             posterior.\n",
            d.posteriors,
            d.too_few,
            hpr_forensics::posterior::MIN_EFFECTIVE_DRAWS,
            d.least_effective,
            d.tenth_effective,
            d.median_effective,
            d.made,
            d.failed,
            d.without
        );
        counts_table(&mut out, &set.bayesian);
        let _ = writeln!(out, "\nBy design (below / inside / above):\n");
        design_table(&mut out, &set.bayesian);
        let _ = writeln!(out);
    }
    let _ = writeln!(
        out,
        "## Pure noise in place of the log\n\nThe smallest residual is that of the fits that came to \
         one, a share of the spread of the heights read; past {} a log says nothing.\n\n| Height noise \
         | Track noise | Reaches | Flights | With nothing to fit | Smallest residual | Parameter | \
         Median width / stated, least squares | Identified | Median width / stated, Bayesian | \
         Identified |\n|---:|---:|---|---:|---:|---:|---|---:|---|---:|---|",
        hpr_forensics::fit::MISFIT_SHARE
    );
    let yes = |id: &Identification| if id.identified { "yes" } else { "no" };
    for noise in &report.noise {
        for (asked, id) in &noise.identified {
            let Some(bayes) = noise.bayesian.get(asked) else {
                continue;
            };
            let _ = writeln!(
                out,
                "| ±{} m | {} | {} | {} | {} | {} | {} | {} / {} | {} | {} / {} | {} |",
                noise.size_m,
                noise
                    .track_m
                    .map_or("none".to_owned(), |track_m| format!("±{track_m} m")),
                match noise.how {
                    Noisy::Log => "the reader",
                    Noisy::Bins => "the fit",
                },
                noise.flights,
                noise.said_nothing,
                noise
                    .smallest_misfit
                    .map_or("none".to_owned(), |share| share.to_string()),
                asked.name(),
                id.median_width,
                id.stated_width,
                yes(id),
                bayes.median_width,
                bayes.stated_width,
                yes(bayes)
            );
        }
    }
    out
}

/// The report from the fits of its runs, in [`runs`]' order, with what doesn't come out as it must
/// and each set's room for its failed draws on another platform ([`failed_room`]). `room` is how
/// many flights a count may stand off the recorded one ([`check_problems`]).
fn report_of(
    made_runs: &[Vec<FlightFit>],
    room: u64,
) -> Result<(Report, Vec<String>, Vec<u64>), String> {
    let wrong = || {
        format!(
            "{} runs of fits, where the report reads {}",
            made_runs.len(),
            4 + NOISES.len() + CALIBRATION_RUNS
        )
    };
    let mut run = made_runs.iter();
    let mut broken = Vec::new();
    let mut sets = Vec::new();
    let mut failed_rooms = Vec::new();
    for set in [Set::A, Set::B] {
        let (Some(made), Some(more)) = (run.next(), run.next()) else {
            return Err(wrong());
        };
        let tracked = tracked(&fits::track_flights(set, TRACK_FLIGHTS), made, more);
        let fitted = made.iter().filter(|f| f.fitted).count();
        if fitted < COUNTED_FLIGHTS {
            broken.push(format!(
                "{set:?}: {fitted} of {} flights have something to fit, under {COUNTED_FLIGHTS}",
                made.len()
            ));
        }
        let counted: Vec<FlightFit> = made
            .iter()
            .filter(|f| f.fitted)
            .take(COUNTED_FLIGHTS)
            .cloned()
            .collect();
        let (mut report, problems) = set_report(set, &counted, &tracked, room);
        report.drawn = counted.last().map_or(0, |f| f.index + 1);
        report.said_nothing = made
            .iter()
            .filter(|f| !f.fitted && f.index < report.drawn)
            .count() as u64;
        // A flight among both the counted and the wind's is one flight.
        let stopped: std::collections::BTreeSet<u64> = counted
            .iter()
            .chain(&tracked)
            .filter(|f| f.fitted && !f.converged)
            .map(|f| f.index)
            .collect();
        report.not_converged = stopped.len() as u64;
        // The flights counted and the wind's, each once.
        let mut seen = BTreeSet::new();
        let drawn: Vec<&FlightFit> = counted
            .iter()
            .chain(&tracked)
            .filter(|f| seen.insert(f.index))
            .collect();
        report.draws = Draws::of(drawn.iter().copied());
        failed_rooms.push(failed_room(drawn.iter().copied()));
        report.said_nothing_gnss_alone = made
            .iter()
            .filter(|f| !f.fitted && f.index < report.drawn)
            .filter(|f| {
                hpr_forensics::synthetic::draw(set, f.index).logger.profile
                    == hpr_forensics::synthetic::logger::Profile::GnssTracker
            })
            .count() as u64;
        // The pages say every log refused is one of these; a refusal of another kind is news.
        if report.said_nothing_gnss_alone != report.said_nothing {
            broken.push(format!(
                "{set:?}: {} logs had nothing to fit, {} of them a GNSS receiver's alone",
                report.said_nothing, report.said_nothing_gnss_alone
            ));
        }
        // Over every flight a fit came to, those it then refused included, so that a flight the
        // misfit's cut drops can't leave the counts unseen.
        let misfits: Vec<f64> = made
            .iter()
            .filter(|f| f.index < report.drawn)
            .chain(&tracked)
            .filter_map(|f| f.misfit_share)
            .collect();
        report.largest_misfit = misfits.iter().copied().fold(0.0, f64::max);
        let cut = misfits
            .iter()
            .filter(|share| share.is_nan() || **share > hpr_forensics::fit::MISFIT_SHARE)
            .count();
        if cut > 0 {
            broken.push(format!(
                "{set:?}: {cut} flights' fits stand past the misfit's cut, and aren't counted"
            ));
        }
        sets.push(report);
        broken.extend(problems);
    }
    let mut noise = Vec::new();
    for given in NOISES {
        let Some(made) = run.next() else {
            return Err(wrong());
        };
        let Noise {
            how,
            size_m,
            track_m,
        } = given;
        let by = |method: Method| -> BTreeMap<Asked, Identification> {
            ASKED
                .iter()
                .map(|&asked| (asked, Identification::by(method, asked, made)))
                .collect()
        };
        let (identified, bayesian) = (by(Method::LeastSquares), by(Method::Bayesian));
        for (method, ids) in [
            (Method::LeastSquares, &identified),
            (Method::Bayesian, &bayesian),
        ] {
            for (asked, id) in ids {
                if id.identified {
                    broken.push(format!(
                        "{}, {}: identified on noise of ±{size_m} m, median {} against {} stated",
                        method.name(),
                        asked.name(),
                        id.median_width,
                        id.stated_width
                    ));
                }
            }
        }
        noise.push(NoiseReport {
            how,
            size_m,
            track_m,
            smallest_misfit: made
                .iter()
                .filter_map(|f| f.misfit_share)
                .filter(|share| share.is_finite())
                .min_by(f64::total_cmp),
            flights: made.len() as u64,
            said_nothing: made.iter().filter(|f| !f.fitted).count() as u64,
            identified,
            bayesian,
        });
    }
    // The calibration set's runs, which [`shares_problems`] reads.
    if run.count() != CALIBRATION_RUNS {
        return Err(wrong());
    }
    Ok((
        rounded(Report {
            about: "On sets A and B of the synthetic flights, each parameter's 90% interval is held \
                    to three counts, each with a two-sided 99.9% Clopper–Pearson band: the two tails' \
                    bands must hold 5% and the inside's 90%. The least-squares fit's intervals take \
                    shares fitted on the calibration set; the Bayesian option's are its posterior's \
                    5% and 95% points as they come, on the same flights."
                .to_owned(),
            shares: ASKED
                .iter()
                .map(|&a| (a, [fits::shares(a, false), fits::shares(a, true)]))
                .collect(),
            sets,
            noise,
        }),
        broken,
        failed_rooms,
    ))
}

/// The fit's slice (M0.16a2, ADR-149 amended): part 1 of 21 of every run, its 1st, 22nd, 43rd
/// fit and on, as the synthetic flights and two logs take every 21st flight. A fit is the same
/// whatever its thread or part fitted before it (`a_fit_is_the_same_whatever_its_thread_fitted_
/// before`, one of set A's flights fitted alone and after another), so the slice's fits are the
/// whole run's at the same places: the slice a whole run writes, `fit --slice` makes again byte
/// for byte.
const SLICE: Part = Part { number: 1, of: 21 };

/// The slice's `about` line.
const SLICE_ABOUT: &str = "The fit's slice (M0.16a2, ADR-149 amended): every 21st fit of each run, \
                           from the first, what it came to and each parameter's interval, by least \
                           squares and, where the fit drew a posterior, by the Bayesian option \
                           (ADR-320), written by `cargo run --profile report-check -p xtask -- \
                           fit`; `fit --slice` holds it. A side that turns when the log's heights \
                           move by 1e-12 of themselves is given with the side it turns to \
                           (ADR-484).";

/// Where `truth` falls against `interval`, as the report counts it: a truth that isn't a number
/// misses on both sides, and a fit that states no interval is counted as missing on both.
fn side(interval: Option<Interval>, truth: f64) -> &'static str {
    let Some(interval) = interval else {
        return "no interval";
    };
    let below = truth.is_nan() || truth < interval.low;
    let above = truth.is_nan() || truth > interval.high;
    match (below, above) {
        (true, true) => "both",
        (true, false) => "below",
        (false, true) => "above",
        (false, false) => "inside",
    }
}

/// How a fit's line in the slice starts where the fit left a second answer in the wind past its
/// scan's reach ([`hpr_forensics::fit::PastScan`]).
const SECOND_ANSWER: &str = "a second answer past the wind scan's reach";

/// One fit's lines in the slice: what the fit came to, then each parameter's value, standard
/// error, truth and error over its standard error, with where its truth fell against the interval
/// the report counts, or "not counted" where the report counts none (a log with nothing to fit, or
/// a wind without a track). A fit of the calibration set, `calibration`, has neither: its errors
/// are what the shares are fitted on, so some sit on an interval's end by construction, where a
/// side would turn on a platform's last digits and say nothing the report counts. Then the
/// second answer in the wind the fit left past its scan's reach, where it said one. Then the
/// Bayesian option's posterior, where the fit drew one (ADR-320): its draws, and each parameter's
/// 5% and 95% points and median, with where its truth fell against them where the report counts
/// it.
fn slice_lines(fit: &FlightFit, calibration: bool) -> Vec<String> {
    use crate::slice::{figures, share};
    let design = hpr_forensics::synthetic::designs::DESIGNS
        .get(fit.design)
        .map_or("an unknown design", |design| design.name);
    let mut made = vec![format!(
        "fit: {}, {}, {}, {}, {}, {} flown, {design}",
        if fit.fitted {
            "fitted"
        } else {
            "nothing to fit"
        },
        if fit.drift {
            "with a track"
        } else {
            "height alone"
        },
        if fit.converged {
            "converged"
        } else {
            "at its step limit"
        },
        fit.misfit_share
            .map_or("no residual".to_owned(), |misfit| format!(
                "residual {} of the spread",
                share(misfit)
            )),
        fit.rms_m
            .map_or("no residual RMS".to_owned(), |rms_m| format!(
                "residual RMS {} m",
                figures(rms_m)
            )),
        fit.flown,
    )];
    for (&asked, c) in ASKED.iter().zip(&fit.compared) {
        let counted = fit.fitted && (fit.drift || asked.stated_on_height_alone());
        let outcome = if calibration {
            String::new()
        } else if counted {
            // The shares the report's counts use on a log with something to fit.
            let interval = fits::shares(asked, fit.drift).interval(c.value, c.standard_error);
            format!(", {}", side(interval, c.truth))
        } else {
            ", not counted".to_owned()
        };
        made.push(format!(
            "{}: {} ± {}, truth {}, share {}{outcome}",
            asked.name(),
            figures(c.value),
            figures(c.standard_error),
            figures(c.truth),
            share(c.share()),
        ));
    }
    // Said only by a fit that left one (ADR-382 §7), so that every other fit's lines stand as
    // they were.
    if let Some(past) = &fit.past_scan {
        made.push(format!(
            "{SECOND_ANSWER}: {} m/s toward the east, {} toward the north, misfit {} against {}",
            figures(past.wind_east_m_s),
            figures(past.wind_north_m_s),
            figures(past.chi2),
            figures(past.standing_chi2),
        ));
    }
    let Some(posterior) = &fit.posterior else {
        if fit.fitted && !calibration {
            made.push("posterior: none drawn".to_owned());
        }
        return made;
    };
    made.push(format!(
        "posterior: {} effective of the {} draws read, {} made, {} failed, {}",
        figures(posterior.effective_draws),
        POSTERIOR_DRAWS,
        posterior.draws,
        posterior.failed,
        if posterior.enough {
            "enough"
        } else {
            "too few effective"
        }
    ));
    for (&asked, c) in ASKED.iter().zip(&fit.compared) {
        let [low, median, high] = posterior.quantiles[asked.index()];
        let counted = fit.fitted && (fit.drift || asked.stated_on_height_alone());
        let outcome = if counted {
            let interval = fits::interval_of(Method::Bayesian, fit, asked);
            format!(", {}", side(interval, c.truth))
        } else {
            ", not counted".to_owned()
        };
        made.push(format!(
            "{}, Bayesian: {} to {}, median {}{outcome}",
            asked.name(),
            figures(low),
            figures(high),
            figures(median),
        ));
    }
    made
}

/// What breaks the rules the report holds each of its fits to ([`report_of`]), for one fit of
/// sets A and B: a fit among the flights drawn, or one of the wind's, whose residual stands past
/// the misfit's cut or isn't a number; and a log among the flights drawn with nothing to fit that
/// isn't a GNSS receiver's alone. `drawn` is the set's flights drawn, `track` the wind's flights.
/// The runs of noise and the calibration set have no rule of their own for one fit.
fn slice_rules(set: Set, fit: &FlightFit, drawn: u64, track: &[u64]) -> Vec<String> {
    let mut broken = Vec::new();
    let among_drawn = fit.index < drawn;
    if (among_drawn || track.contains(&fit.index))
        && fit
            .misfit_share
            .is_some_and(|share| share.is_nan() || share > hpr_forensics::fit::MISFIT_SHARE)
    {
        broken.push(format!(
            "{set:?} flight {}: its fit stands past the misfit's cut, {:?} of the spread",
            fit.index, fit.misfit_share
        ));
    }
    if among_drawn
        && !fit.fitted
        && hpr_forensics::synthetic::draw(set, fit.index)
            .logger
            .profile
            != hpr_forensics::synthetic::logger::Profile::GnssTracker
    {
        broken.push(format!(
            "{set:?} flight {}: had nothing to fit, and its log isn't a GNSS receiver's alone",
            fit.index
        ));
    }
    broken
}

/// The slice of `made_runs`, the fits of [`runs`] in order, the whole run's or [`SLICE`]'s part:
/// each run's fits at the slice's places, with what breaks [`slice_rules`]. `drawn` is sets A's and
/// B's flights drawn, as a report gives them.
fn slice_of(
    made_runs: &[Vec<FlightFit>],
    drawn: &[(Set, u64)],
) -> Result<(crate::slice::Slice, Vec<String>), String> {
    slice_part_of(made_runs, drawn, Part::WHOLE)
}

/// [`slice_of`] for `part` of the slice: each run's fits at that part's places of the slice's.
fn slice_part_of(
    made_runs: &[Vec<FlightFit>],
    drawn: &[(Set, u64)],
    part: Part,
) -> Result<(crate::slice::Slice, Vec<String>), String> {
    let runs = runs();
    if made_runs.len() != runs.len() {
        return Err(format!(
            "{} runs of fits, where the slice reads {}",
            made_runs.len(),
            runs.len()
        ));
    }
    let mut flights = Vec::new();
    let mut broken = Vec::new();
    for (run, made) in runs.iter().zip(made_runs) {
        let places: BTreeSet<u64> = part
            .of_run(&SLICE.of_run(&run.indices))
            .into_iter()
            .collect();
        let in_slice: Vec<&FlightFit> = made.iter().filter(|f| places.contains(&f.index)).collect();
        if in_slice.len() != places.len() {
            return Err(format!(
                "{}: {} of the slice's {} flights fitted",
                run.name(),
                in_slice.len(),
                places.len()
            ));
        }
        let ruled = drawn
            .iter()
            .find(|(set, _)| *set == run.set)
            .filter(|_| run.noise.is_none())
            .map(|&(set, drawn)| (drawn, fits::track_flights(set, TRACK_FLIGHTS)));
        for fit in in_slice {
            if let Some((drawn, track)) = &ruled {
                broken.extend(slice_rules(run.set, fit, *drawn, track));
            }
            flights.push(crate::slice::Flight {
                set: run.name(),
                index: fit.index,
                made: slice_lines(fit, run.set == Set::Calibration),
            });
        }
    }
    Ok((
        crate::slice::Slice {
            about: SLICE_ABOUT.to_owned(),
            every: SLICE.of as u64,
            flights,
        },
        broken,
    ))
}

/// The set and index of each flight at `part`'s places of the slice, in every run.
fn part_places(part: Part) -> BTreeSet<(String, u64)> {
    runs()
        .iter()
        .flat_map(|run| {
            part.of_run(&SLICE.of_run(&run.indices))
                .into_iter()
                .map(move |index| (run.name(), index))
        })
        .collect()
}

/// Sets A's and B's flights drawn, as `report` gives them.
fn drawn_of(report: &Report) -> Vec<(Set, u64)> {
    report.sets.iter().map(|s| (s.set, s.drawn)).collect()
}

/// What separates the shares the calibration set's fits, the last of `made_runs`, give from the
/// library's: any difference at their three figures, `exact`, on the platform that wrote them;
/// elsewhere one past [`Apart`]'s rule for a figure, as the same seeds fly with another math
/// library.
fn shares_problems(made_runs: &[Vec<FlightFit>], exact: bool) -> Vec<String> {
    let [.., made, more] = made_runs else {
        return vec!["no calibration runs among the fits".to_owned()];
    };
    let tracked = tracked(
        &fits::track_flights(Set::Calibration, CALIBRATION_TRACK_FLIGHTS),
        made,
        more,
    );
    let mut broken = Vec::new();
    let mut most = 0.0_f64;
    for asked in ASKED {
        for (drift, on) in [(false, made.as_slice()), (true, tracked.as_slice())] {
            let in_force = fits::shares(asked, drift);
            let Some(got) = fits::fitted(asked, drift, on) else {
                broken.push(format!(
                    "{asked:?}, track {drift}: too few flights to fit its shares, or one that isn't \
                     a number"
                ));
                continue;
            };
            for (a, b) in [(got.low, in_force.low), (got.high, in_force.high)] {
                most = most.max((three(a) - b).abs());
            }
            if !shares_hold(got, in_force, exact) {
                broken.push(format!(
                    "{asked:?}, track {drift}: the shares fit {} and {}; the library has {} and {}",
                    got.low, got.high, in_force.low, in_force.high
                ));
            }
        }
    }
    println!(
        "fit: the calibration set's shares stand at most {most:.3} from the library's, at three \
         figures"
    );
    broken
}

/// Whether the shares `got` hold the library's `in_force`: at their three figures, `exact`; else
/// each within [`Apart`]'s rule for a figure.
fn shares_hold(got: Shares, in_force: Shares, exact: bool) -> bool {
    let (low, high) = (three(got.low), three(got.high));
    if exact {
        return (low, high) == (in_force.low, in_force.high);
    }
    let near = |a: f64, b: f64| {
        let apart = (a - b).abs();
        apart <= OTHER_PLATFORM_ABSOLUTE || apart / a.abs().max(b.abs()) <= OTHER_PLATFORM_SHARE
    };
    near(low, in_force.low) && near(high, in_force.high)
}

/// How many of the fits in one comparison of the slice, a part of it or the whole, may stop
/// otherwise on another platform than on the one that wrote it: converged here and at its step
/// limit there, or the other way (ADR-369). Such a fit may be wandering in a flat valley, where
/// a math library's last digits decide which comes first; that isn't measured. One is what was
/// measured, a flight of set B on both of CI's Linux runners, and it is inside the room the report's own
/// count of such fits has ([`OTHER_PLATFORM_FLIGHTS`]). A second in one comparison fails it.
const OTHER_PLATFORM_STOPS: usize = 1;

/// A fit's first slice line with its stop written one way, so that two lines apart only in
/// "converged" against "at its step limit" read the same.
fn stop_aside(line: &str) -> String {
    line.replacen(", at its step limit, ", ", converged, ", 1)
}

/// On another platform: the flights of `made` whose fit stopped otherwise than the committed
/// slice at `path` says, their first lines the same in every other word
/// ([`crate::slice::words`]). Each such flight's first line is set to the committed one, so that
/// the comparison in words that follows holds everything else about it, and each is named in
/// what comes back first. Past [`OTHER_PLATFORM_STOPS`] of them, the second thing back says so.
fn other_platform_stops(path: &Path, made: &mut crate::slice::Slice) -> (Vec<String>, Vec<String>) {
    let Some(committed) = committed_slice(path) else {
        return (Vec::new(), Vec::new());
    };
    let mut stops = Vec::new();
    for flight in &mut made.flights {
        let Some(there) = committed
            .flights
            .iter()
            .find(|f| (f.set.as_str(), f.index) == (flight.set.as_str(), flight.index))
        else {
            continue;
        };
        let (Some(here), Some(there)) = (flight.made.first_mut(), there.made.first()) else {
            continue;
        };
        let (a, b) = (crate::slice::words(here), crate::slice::words(there));
        if a != b && stop_aside(&a) == stop_aside(&b) {
            stops.push(format!(
                "{} flight {}: its fit stops otherwise here than where the slice was written",
                flight.set, flight.index
            ));
            here.clone_from(there);
        }
    }
    let broken = if stops.len() > OTHER_PLATFORM_STOPS {
        vec![format!(
            "{} fits of the slice stop otherwise here than where it was written, past the \
             {OTHER_PLATFORM_STOPS} another platform may (ADR-369):\n{}",
            stops.len(),
            stops.join("\n")
        )]
    } else {
        Vec::new()
    };
    (stops, broken)
}

/// The share of itself every height of a log is moved by, up and then down, to find the sides that
/// turn on rounding: far under what a logger can say, 1 nm on a kilometer, and enough to stand in
/// for another platform's math library. It turned both of the sides that CI's Windows runners
/// turned (ADR-484).
const ROUNDING: f64 = 1e-12;

/// The most flights of the slice whose sides may turn on rounding (ADR-484): two is what was
/// measured. A third is a finding to look into, not a line to mark.
const ROUNDING_FLIGHTS: usize = 2;

/// Between the sides of a line whose side turns on rounding.
const OR: &str = " or ";

/// A slice line cut before the side, or sides, its truth falls on, and those sides, the one the
/// slice was written with first; `None` for a line that says no side.
fn sides(line: &str) -> Option<(&str, Vec<&str>)> {
    let (head, tail) = line.rsplit_once(", ")?;
    let sides: Vec<&str> = tail.split(OR).collect();
    sides
        .iter()
        .all(|side| ["below", "inside", "above", "both", "no interval"].contains(side))
        .then_some((head, sides))
}

/// Whether a line's side turns on rounding: it gives more than one.
fn turns(line: &str) -> bool {
    sides(line).is_some_and(|(_, sides)| sides.len() > 1)
}

/// The flights of `slice` with a side that turns on rounding.
fn turning(slice: &crate::slice::Slice) -> BTreeSet<(String, u64)> {
    slice
        .flights
        .iter()
        .filter(|f| f.made.iter().any(|line| turns(line)))
        .map(|f| (f.set.clone(), f.index))
        .collect()
}

/// What is wrong with a slice that has more such flights than [`ROUNDING_FLIGHTS`].
fn too_many_turn(slice: &crate::slice::Slice) -> Option<String> {
    let turning = turning(slice);
    (turning.len() > ROUNDING_FLIGHTS).then(|| {
        format!(
            "{} flights of the slice have a side that turns on rounding, past the \
             {ROUNDING_FLIGHTS} it may hold (ADR-484): {}",
            turning.len(),
            turning
                .iter()
                .map(|(set, index)| format!("{set} flight {index}"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    })
}

/// Marks each line of `slice` whose side is another in `moved`, the same flight's lines from its
/// heights moved by [`ROUNDING`]: "inside or above", its own side first. Lines are paired by what
/// they are of, as a flight may say a second answer in one fit and not in the other.
fn mark_turns(slice: &mut crate::slice::Slice, moved: &[crate::slice::Flight]) {
    let of = |line: &str| line.split(": ").next().unwrap_or_default().to_owned();
    for flight in &mut slice.flights {
        for line in &mut flight.made {
            let Some((_, mut own)) = sides(line) else {
                continue;
            };
            let first = own.len();
            for other in moved
                .iter()
                .filter(|f| (f.set.as_str(), f.index) == (flight.set.as_str(), flight.index))
                .flat_map(|f| &f.made)
                .filter(|other| of(other) == of(line))
            {
                for side in sides(other).map_or(Vec::new(), |(_, sides)| sides) {
                    if !own.contains(&side) {
                        own.push(side);
                    }
                }
            }
            let more: String = own[first..]
                .iter()
                .map(|side| format!("{OR}{side}"))
                .collect();
            line.push_str(&more);
        }
    }
}

/// The lines of sets A's and B's flights of the slice that `wanted` takes, each fitted again with
/// its heights moved by [`ROUNDING`], up and then down.
fn moved_by_rounding(
    files: &DesignFiles,
    wanted: impl Fn(&(String, u64)) -> bool,
) -> Result<Vec<crate::slice::Flight>, String> {
    let mut flights = Vec::new();
    for run in runs()
        .iter()
        .filter(|run| run.noise.is_none() && run.set != Set::Calibration)
    {
        let indices: Vec<u64> = SLICE
            .of_run(&run.indices)
            .into_iter()
            .filter(|&index| wanted(&(run.name(), index)))
            .collect();
        for moved in [ROUNDING, -ROUNDING] {
            for fit in fit_set_with(run.set, &indices, files, None, moved)? {
                flights.push(crate::slice::Flight {
                    set: run.name(),
                    index: fit.index,
                    made: slice_lines(&fit, false),
                });
            }
        }
    }
    Ok(flights)
}

/// The committed slice at `path`; `None` where it can't be read, which the comparison that follows
/// says.
fn committed_slice(path: &Path) -> Option<crate::slice::Slice> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// On another platform: each line of `made` whose side is one of those the committed slice at
/// `path` gives a line that turns on rounding (ADR-484). It is given the committed line's sides, so
/// that the comparison in words that follows holds the rest of it, and is named in what comes back
/// where its side isn't the one written first.
fn other_platform_sides(path: &Path, made: &mut crate::slice::Slice) -> Vec<String> {
    let Some(committed) = committed_slice(path) else {
        return Vec::new();
    };
    let mut turned = Vec::new();
    for flight in &mut made.flights {
        let Some(there) = committed
            .flights
            .iter()
            .find(|f| (f.set.as_str(), f.index) == (flight.set.as_str(), flight.index))
        else {
            continue;
        };
        for (here, there) in flight.made.iter_mut().zip(&there.made) {
            let (Some((head, own)), Some((_, given))) = (sides(here), sides(there)) else {
                continue;
            };
            let [side] = own[..] else { continue };
            if given.len() < 2 || !given.contains(&side) {
                continue;
            }
            if side != given[0] {
                turned.push(format!(
                    "{} flight {}: a truth falls {side} here, one of the sides its line gives: \
                     {there}",
                    flight.set, flight.index
                ));
            }
            *here = format!("{head}, {}", given.join(OR));
        }
    }
    turned
}

/// `--check --other-platform`: the report `made_runs` make, held to the committed report by
/// [`Apart`]'s rules, the shares by its rule for a figure, and the slice in its words.
fn other_platform(root: &Path, made_runs: &[Vec<FlightFit>]) -> Result<(), String> {
    let (report, mut broken, failed_rooms) = report_of(made_runs, OTHER_PLATFORM_FLIGHTS)?;
    broken.extend(grown_gaps(&report.sets, OTHER_PLATFORM_FLIGHTS));
    broken.extend(shares_problems(made_runs, false));
    let json_path = root.join(format!("{REPORT}.json"));
    let committed =
        fs::read_to_string(&json_path).map_err(|e| format!("{}: {e}", json_path.display()))?;
    let committed: serde_json::Value =
        serde_json::from_str(&committed).map_err(|e| e.to_string())?;
    let made = serde_json::to_value(&report).map_err(|e| e.to_string())?;
    let mut apart = Apart {
        failed_rooms,
        ..Apart::default()
    };
    apart.walk("", &committed, &made);
    println!(
        "fit: {} numbers differ from the committed report, by at most {} flights and {:.2}%; a \
         set's failed draws by at most {}, where they may stand off by {:?} (ADR-372)",
        apart.differing,
        apart.most_flights,
        100.0 * apart.most_share,
        apart.most_failed,
        apart.failed_rooms
    );
    broken.extend(apart.broken);
    let (mut slice, _) = slice_of(made_runs, &drawn_of(&report))?;
    let slice_path = root.join(format!("{REPORT}.slice.json"));
    let (stops, past) = other_platform_stops(&slice_path, &mut slice);
    for stop in &stops {
        println!("fit: {stop} (ADR-369)");
    }
    broken.extend(past);
    for side in other_platform_sides(&slice_path, &mut slice) {
        println!("fit: {side} (ADR-484)");
    }
    broken.extend(too_many_turn(&slice));
    broken.extend(crate::slice::compare(
        &slice_path,
        &slice,
        crate::slice::Held::Words,
    ));
    if !broken.is_empty() {
        return Err(format!(
            "the fit's intervals don't come out as they must:\n{}",
            broken.join("\n")
        ));
    }
    println!(
        "fit: by least squares every parameter passes on sets A and B but the two known gaps, set \
         B's drag scale (ADR-368) and set A's wind toward the east (ADR-495), and every probe \
         fails; the \
         Bayesian option's counts stand within the other-platform room of the committed ones; the \
         calibration set gives the library's shares, and the slice's {} fits hold \
         {REPORT}.slice.json {}",
        slice.flights.len(),
        crate::slice::held_text(crate::slice::Held::Words)
    );
    Ok(())
}

/// `fit --slice`: the slice's fits made again, `part` of them, held to the committed slice as
/// `held` says and to the report's rules for one fit; the committed report read, and its page
/// rendered from it. A part less than the whole is held in words to the committed slice's flights
/// at its places (CI splits a slow platform's slice so; the gate fits it whole, byte for byte).
fn check_slice(
    root: &Path,
    files: &DesignFiles,
    held: crate::slice::Held,
    part: Part,
) -> Result<(), String> {
    let json_path = root.join(format!("{REPORT}.json"));
    let page_path = root.join(format!("{REPORT}.md"));
    let committed =
        fs::read_to_string(&json_path).map_err(|e| format!("{}: {e}", json_path.display()))?;
    let report: Report =
        serde_json::from_str(&committed).map_err(|e| format!("{}: {e}", json_path.display()))?;
    let mut problems = Vec::new();
    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n";
    if committed.replace("\r\n", "\n") != json {
        problems.push(format!(
            "{} doesn't read and write back unchanged",
            json_path.display()
        ));
    }
    match fs::read_to_string(&page_path) {
        Ok(text) if text.replace("\r\n", "\n") == page(&report) => {}
        Ok(_) => problems.push(format!(
            "{} isn't what {} renders",
            page_path.display(),
            json_path.display()
        )),
        Err(e) => problems.push(format!("{}: {e}", page_path.display())),
    }
    let start = Instant::now();
    let made = fit_runs(files, part.within(SLICE)?)?;
    let (mut slice, mut broken) = slice_part_of(&made, &drawn_of(&report), part)?;
    broken.extend(report_problems(&report));
    let slice_path = root.join(format!("{REPORT}.slice.json"));
    // The build that writes the slice holds it byte for byte; any other holds it in words, and
    // there one fit may stop otherwise (ADR-369).
    if held == crate::slice::Held::Words || part != Part::WHOLE {
        let (stops, past) = other_platform_stops(&slice_path, &mut slice);
        for stop in &stops {
            println!("fit: {stop} (ADR-369)");
        }
        problems.extend(past);
        for side in other_platform_sides(&slice_path, &mut slice) {
            println!("fit: {side} (ADR-484)");
        }
    } else if let Some(committed) = committed_slice(&slice_path) {
        // The flights marked as turning on rounding are shown to turn again; whether another
        // does too is asked when the slice is written.
        let marked = turning(&committed);
        mark_turns(
            &mut slice,
            &moved_by_rounding(files, |flight| marked.contains(flight))?,
        );
    }
    broken.extend(committed_slice(&slice_path).and_then(|s| too_many_turn(&s)));
    problems.extend(if part == Part::WHOLE {
        crate::slice::compare(&slice_path, &slice, held)
    } else {
        crate::slice::compare_part(&slice_path, &slice, &part_places(part))
    });
    let mut text = Vec::new();
    if !broken.is_empty() {
        text.push(format!(
            "the fit's slice or its committed report breaks the report's rules; writing them again \
             won't mend it:\n{}",
            broken.join("\n")
        ));
    }
    if !problems.is_empty() {
        text.push(format!(
            "the fit's slice doesn't hold; run `cargo run --profile report-check -p xtask -- fit` \
             and commit what it writes if the change is meant:\n{}",
            problems.join("\n")
        ));
    }
    if !text.is_empty() {
        return Err(text.join("\n"));
    }
    let which = if part == Part::WHOLE {
        String::new()
    } else {
        format!(" (part {} of {})", part.number, part.of)
    };
    println!(
        "fit: the slice's {} fits{which}, made in {:.0} s, reproduce {REPORT}.slice.json {} and \
         keep the report's rules for one fit; {REPORT}.json reads, renders {REPORT}.md, keeps the \
         report's rules by its counts and holds the library's shares",
        slice.flights.len(),
        start.elapsed().as_secs_f64(),
        crate::slice::held_text(held)
    );
    Ok(())
}

pub fn run(args: &[String]) -> Result<(), String> {
    let root = crate::designs::root()?;
    let files = crate::synthetic::design_files(&root)?;
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["--calibrate"] | ["--calibrate", "--fits", _] => {
            if let Some(path) = args.get(2) {
                writable(Path::new(path))?;
            }
            let (made, tracked) = fit_with_track(
                Set::Calibration,
                Set::Calibration.count(),
                CALIBRATION_TRACK_FLIGHTS,
                &files,
            )?;
            if let Some(path) = args.get(2) {
                write_kept(Path::new(path), &made, &tracked)?;
            }
            for asked in ASKED {
                println!(
                    "{asked:?}: height {:?}, track {:?}",
                    fits::fitted(asked, false, &made),
                    fits::fitted(asked, true, &tracked)
                );
                for (class, within) in [
                    ("heights fit within 1 m", true),
                    ("heights fit to 1 m or worse", false),
                ] {
                    let (height, track) =
                        (of_residual(&made, within), of_residual(&tracked, within));
                    println!(
                        "  {class}: height {:?} of {} fits, track {:?} of {} fits",
                        fits::fitted(asked, false, &height),
                        height.iter().filter(|f| f.fitted && !f.drift).count(),
                        fits::fitted(asked, true, &track),
                        track.iter().filter(|f| f.fitted && f.drift).count()
                    );
                }
            }
            Ok(())
        }
        ["--halves", path] | ["--halves", path, "--misfit", _] => {
            let (made, tracked) = read_kept(Path::new(path))?;
            let track = fits::track_flights(Set::Calibration, CALIBRATION_TRACK_FLIGHTS);
            if made.len() != Set::Calibration.count() as usize
                || tracked.iter().map(|f| f.index).ne(track.iter().copied())
                || made
                    .iter()
                    .map(|f| f.index)
                    .ne(first(Set::Calibration.count()))
            {
                return Err(format!(
                    "{path}: not the calibration set's kept fits (`fit --calibrate --fits`)"
                ));
            }
            if let Some(share) = args.get(3) {
                let share: f64 = share
                    .parse()
                    .ok()
                    .filter(|s: &f64| s.is_finite() && *s > 0.0)
                    .ok_or("--misfit takes a share above 0")?;
                let tried = halves::tried(halves::Rule::MisfitShare(share), &made, &tracked);
                print!("{}", halves::table(&tried));
                let (chance, each) = halves::pass_chance(&tried);
                println!("chance both sets pass {chance:.3}");
                for (name, c) in each {
                    println!("  {name}: {c:.3}");
                }
                return Ok(());
            }
            let twentieths: Vec<f64> = (1..20).map(|k| f64::from(k) / 20.0).collect();
            let points = halves::misfit_quantiles(&made, &tracked, &twentieths);
            println!("the misfit's share at each 5% of its fits: {points:?}");
            let rules = [halves::Rule::InForce, halves::Rule::Residual]
                .into_iter()
                .chain(points.iter().map(|&p| halves::Rule::MisfitShare(p)));
            for rule in rules {
                let tried = halves::tried(rule, &made, &tracked);
                let failing = halves::failures(&tried);
                let (chance, each) = halves::pass_chance(&tried);
                let least: Vec<String> = each
                    .iter()
                    .filter(|(_, c)| *c < 0.9)
                    .map(|(name, c)| format!("{name} {c:.3}"))
                    .collect();
                println!(
                    "{}: {} failing; chance both sets pass {chance:.3}; under 0.9: {}",
                    rule.name(),
                    failing.len(),
                    least.join(", ")
                );
                for line in failing {
                    println!("  {line}");
                }
            }
            for rule in [halves::Rule::InForce, halves::Rule::Residual] {
                print!("{}", halves::table(&halves::tried(rule, &made, &tracked)));
            }
            Ok(())
        }
        ["--fits", set, path] => {
            let set = match set {
                "a" => Set::A,
                "b" => Set::B,
                other => return Err(format!("--fits takes a or b, not {other}")),
            };
            writable(Path::new(path))?;
            let (made, tracked) = fit_with_track(set, FIT_FLIGHTS, TRACK_FLIGHTS, &files)?;
            let counted: Vec<FlightFit> = made
                .iter()
                .filter(|f| f.fitted)
                .take(COUNTED_FLIGHTS)
                .cloned()
                .collect();
            // The report counts the first 1,000 fits with something to fit: fewer, and these
            // aren't the fits it counts.
            if counted.len() < COUNTED_FLIGHTS {
                return Err(format!(
                    "{set:?}: only {} of {FIT_FLIGHTS} flights had something to fit, short of the \
                     {COUNTED_FLIGHTS} the report counts",
                    counted.len()
                ));
            }
            write_kept(Path::new(path), &counted, &tracked)
        }
        ["--try", set, count] | ["--try", set, count, "--track"] => {
            let tracked = args.len() == 4;
            let set = match set {
                "a" => Set::A,
                "b" => Set::B,
                "calibration" => Set::Calibration,
                other => return Err(format!("--try takes a, b or calibration, not {other}")),
            };
            let count: u64 = count.parse().map_err(|_| "--try takes a count")?;
            let start = Instant::now();
            let indices = if tracked {
                fits::track_flights(set, count)
            } else {
                first(count)
            };
            let made = fit_set(set, &indices, &files, None)?;
            let seconds = start.elapsed().as_secs_f64();
            let flown: u64 = made.iter().map(|f| f.flown).sum();
            println!(
                "{} fits in {seconds:.1} s wall; {:.1} flights flown a fit; {} with nothing to fit",
                made.len(),
                flown as f64 / made.len().max(1) as f64,
                made.iter().filter(|f| !f.fitted).count()
            );
            for asked in ASKED {
                let check = fits::check(asked, &made);
                let c = check.test.counts;
                println!(
                    "{:32} shares, height {:?}, track {:?}; as stated {}/{}/{}; mean error {:.4}; median width {:.4} of {:.4}",
                    asked.name(),
                    fits::fitted(asked, false, &made),
                    fits::fitted(asked, true, &made),
                    c.below,
                    c.inside,
                    c.above,
                    check.mean_error,
                    check.identification.median_width,
                    check.identification.stated_width
                );
                let bayes = fits::check_by(Method::Bayesian, asked, &made);
                let c = bayes.test.counts;
                println!(
                    "{:32} Bayesian {}/{}/{}; mean error {:.4}; median width {:.4}; by drift {:?}",
                    "",
                    c.below,
                    c.inside,
                    c.above,
                    bayes.mean_error,
                    bayes.identification.median_width,
                    bayes.by_drift
                );
            }
            let mut effective: Vec<f64> = made
                .iter()
                .filter_map(|f| f.posterior.as_ref())
                .map(|p| p.effective_draws)
                .collect();
            effective.sort_by(f64::total_cmp);
            let failed: usize = made
                .iter()
                .filter_map(|f| f.posterior.as_ref())
                .map(|p| p.failed)
                .sum();
            println!(
                "posteriors {}; too few effective {}; effective draws least {:?}, 10% {:?}, median {:?}; failed draws {failed}; fitted without a posterior {}",
                effective.len(),
                made.iter()
                    .filter_map(|f| f.posterior.as_ref())
                    .filter(|p| !p.enough)
                    .count(),
                effective.first(),
                effective.get(effective.len() / 10),
                effective.get(effective.len() / 2),
                made.iter()
                    .filter(|f| f.fitted && f.posterior.is_none())
                    .count()
            );
            Ok(())
        }
        ["--part", part, "--out", dir] => {
            let part = Part::parse(part)?;
            let start = Instant::now();
            // Before the fits: a build that replaces the program while they run must not sign them.
            let made_by = Maker::of(&files)?;
            let fits = fit_runs(&files, part)?;
            let count: usize = fits.iter().map(Vec::len).sum();
            let path = write_part(Path::new(dir), part, made_by, fits)?;
            println!(
                "fit: part {} of {}, {count} fits in {:.0} s, written to {}",
                part.number,
                part.of,
                start.elapsed().as_secs_f64(),
                path.display()
            );
            Ok(())
        }
        ["--slice"] => check_slice(&root, &files, crate::slice::Held::Exact, Part::WHOLE),
        ["--slice", "--other-platform"] => {
            check_slice(&root, &files, crate::slice::Held::Words, Part::WHOLE)
        }
        ["--slice", "--other-platform", "--part", part] => {
            check_slice(&root, &files, crate::slice::Held::Words, Part::parse(part)?)
        }
        ["--page"] => {
            let json = fs::read_to_string(root.join(format!("{REPORT}.json")))
                .map_err(|e| format!("{REPORT}.json: {e}"))?;
            let report: Report = serde_json::from_str(&json).map_err(|e| e.to_string())?;
            fs::write(root.join(format!("{REPORT}.md")), page(&report))
                .map_err(|e| e.to_string())?;
            println!("fit: {REPORT}.md written from the committed report");
            Ok(())
        }
        ["--check", "--other-platform"] => other_platform(&root, &fit_runs(&files, Part::WHOLE)?),
        ["--check", "--other-platform", "--parts", dir] => {
            other_platform(&root, &fits_from_parts(Path::new(dir), MadeBy::Any)?)
        }
        [] | ["--check"] | ["--parts", _] | ["--check", "--parts", _] => {
            let check = args.first().is_some_and(|arg| arg == "--check");
            let made_runs = match args {
                [.., parts, dir] if parts == "--parts" => {
                    fits_from_parts(Path::new(dir), MadeBy::Only(&Maker::of(&files)?))?
                }
                _ => fit_runs(&files, Part::WHOLE)?,
            };
            let (report, mut broken, _) = report_of(&made_runs, 0)?;
            broken.extend(grown_gaps(&report.sets, 0));
            broken.extend(shares_problems(&made_runs, true));
            let (mut slice, _) = slice_of(&made_runs, &drawn_of(&report))?;
            mark_turns(&mut slice, &moved_by_rounding(&files, |_| true)?);
            broken.extend(too_many_turn(&slice));
            let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())? + "\n";
            let text = page(&report);
            let json_path = root.join(format!("{REPORT}.json"));
            let page_path = root.join(format!("{REPORT}.md"));
            let slice_path = root.join(format!("{REPORT}.slice.json"));
            if check {
                let committed = fs::read_to_string(&json_path)
                    .map_err(|e| format!("{}: {e}", json_path.display()))?;
                let committed_page = fs::read_to_string(&page_path)
                    .map_err(|e| format!("{}: {e}", page_path.display()))?;
                if committed != json || committed_page != text {
                    broken.push(format!(
                        "{REPORT}.{{json,md}} don't reproduce: run `cargo run --profile \
                         report-check -p xtask -- fit`"
                    ));
                }
                // This is the platform and build that write the report, so the slice is held
                // byte for byte.
                broken.extend(crate::slice::compare(
                    &slice_path,
                    &slice,
                    crate::slice::Held::Exact,
                ));
            } else {
                fs::write(&json_path, json).map_err(|e| e.to_string())?;
                fs::write(&page_path, text).map_err(|e| e.to_string())?;
                fs::write(&slice_path, crate::slice::json(&slice)?).map_err(|e| e.to_string())?;
            }
            if !broken.is_empty() {
                return Err(format!(
                    "the fit's intervals don't come out as they must:\n{}",
                    broken.join("\n")
                ));
            }
            println!(
                "fit: by least squares every parameter passes on sets A and B but set B's drag \
                 scale (ADR-368) and set A's wind toward the east (ADR-495), which fail on their \
                 lower tails as recorded, and every probe \
                 fails; the Bayesian option's counts {}; the calibration set gives the library's \
                 shares; the slice's {} fits {}",
                if check {
                    "reproduce the committed report"
                } else {
                    "are written"
                },
                slice.flights.len(),
                if check {
                    "reproduce it byte for byte"
                } else {
                    "written"
                }
            );
            Ok(())
        }
        _ => Err(format!("unknown arguments\n\n{USAGE}")),
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test stops at the failure (clippy.toml)"
)]
mod tests {
    use super::*;
    use hpr_forensics::synthetic::fits::KNOWN_GAPS;
    use hpr_forensics::synthetic::logger::Profile;

    fn files() -> DesignFiles {
        crate::synthetic::design_files(&crate::designs::root().unwrap()).unwrap()
    }

    /// A made-up fit of flight `index`, for the parts' bookkeeping: nothing is flown.
    pub(super) fn a_fit(index: u64) -> FlightFit {
        let compared = fits::Compared {
            value: 1.0,
            standard_error: 0.5,
            truth: 0.75,
        };
        FlightFit {
            index,
            design: 0,
            fitted: true,
            drift: false,
            converged: true,
            misfit_share: Some(0.01),
            compared: [compared; ASKED.len()],
            rms_m: Some(1.5),
            flown: 70,
            past_scan: None,
            posterior: None,
        }
    }

    /// The maker the made-up parts name.
    fn maker() -> Maker {
        Maker("made up".into())
    }

    /// Writes part `part` of the report's runs as made-up fits, leaving flight `skip` out. Each
    /// fit's `design` is its run's place in [`runs`], so a run put back in another's place shows.
    fn write_made_up(dir: &Path, part: Part, skip: Option<u64>) {
        let fits = runs()
            .iter()
            .enumerate()
            .map(|(place, run)| {
                part.of_run(&run.indices)
                    .into_iter()
                    .filter(|index| Some(*index) != skip)
                    .map(|index| FlightFit {
                        design: place,
                        ..a_fit(index)
                    })
                    .collect()
            })
            .collect();
        write_part(dir, part, maker(), fits).unwrap();
    }

    /// A fit is the same whatever its thread fitted before it, to the bit: the flyer and the
    /// shared tables change no number. So, on one platform, dividing the flights among threads,
    /// parts or machines changes no fit.
    #[test]
    fn a_fit_is_the_same_whatever_its_thread_fitted_before() {
        let files = files();
        let in_turn = |indices: &[u64]| -> Vec<Vec<u8>> {
            let mut flyer = Flyer::new(files.clone());
            let mut tables = BTreeMap::new();
            indices
                .iter()
                .map(|&index| {
                    let flight = flyer.flight(Set::A, index).unwrap();
                    let fit =
                        fits::fit_log(&flight.log, &flight, Set::A, false, &files, &mut tables)
                            .unwrap();
                    assert!(fit.fitted, "flight {index}");
                    let mut bytes = Vec::new();
                    ciborium::into_writer(&fit, &mut bytes).unwrap();
                    bytes
                })
                .collect()
        };
        let track = fits::track_flights(Set::A, 2);
        let after = in_turn(&[track[1], track[0]]);
        let alone = in_turn(&[track[0]]);
        assert_eq!(after[1], alone[0]);
    }

    /// The parts of a split fit each flight of each run once between them, however many there are.
    #[test]
    fn the_parts_of_a_split_fit_each_flight_once() {
        let runs = runs();
        assert_eq!(runs.len(), 4 + NOISES.len() + CALIBRATION_RUNS);
        for run in &runs {
            for of in [1, 2, 3, 8, 13] {
                let mut all: Vec<u64> = (1..=of)
                    .flat_map(|number| Part { number, of }.of_run(&run.indices))
                    .collect();
                all.sort_unstable();
                let mut want = run.indices.clone();
                want.sort_unstable();
                assert_eq!(all, want, "{:?}, {of} parts", run.set);
            }
        }
        assert_eq!(Part::parse("3/8"), Ok(Part { number: 3, of: 8 }));
        for wrong in [
            "0/8",
            "9/8",
            "1/0",
            "8",
            "",
            "a/8",
            "1/8/2",
            "-1/8",
            " 1/8",
            "1/99999999999999999999",
        ] {
            assert!(Part::parse(wrong).is_err(), "{wrong}");
        }
    }

    /// A part's file gives back each number to the bit: a NaN, an infinity, a negative zero and a
    /// subnormal number among them, which JSON would lose or refuse.
    #[test]
    fn a_part_file_keeps_every_number_to_the_bit() {
        let mut fit = a_fit(7);
        fit.misfit_share = Some(f64::NAN);
        fit.rms_m = Some(-0.0);
        fit.compared[0] = fits::Compared {
            value: f64::INFINITY,
            standard_error: f64::MIN_POSITIVE / 3.0,
            truth: 0.1 + 0.2,
        };
        let dir = tempfile::tempdir().unwrap();
        let path = write_part(dir.path(), Part::WHOLE, maker(), vec![vec![fit.clone()]]).unwrap();
        let back: PartFile = ciborium::from_reader(fs::read(path).unwrap().as_slice()).unwrap();
        let got = &back.fits[0][0];
        assert_eq!(got.misfit_share.unwrap().to_bits(), f64::NAN.to_bits());
        assert_eq!(got.rms_m.unwrap().to_bits(), (-0.0_f64).to_bits());
        let bits = |c: &fits::Compared| {
            [
                c.value.to_bits(),
                c.standard_error.to_bits(),
                c.truth.to_bits(),
            ]
        };
        for (got, want) in got.compared.iter().zip(&fit.compared) {
            assert_eq!(bits(got), bits(want));
        }
        assert_eq!(back.part, Part::WHOLE);
    }

    /// The report is never written from another maker's fits: one part of three from another, or
    /// from before a part named its own, is refused. CI's check, whose parts come from one build a
    /// machine, takes them.
    #[test]
    fn only_one_makers_parts_can_make_the_report() {
        /// A part's file from before it named its maker.
        #[derive(Serialize)]
        struct Unnamed {
            part: Part,
            fits: Vec<Vec<FlightFit>>,
        }
        for named in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            for number in 1..=3 {
                write_made_up(dir.path(), Part { number, of: 3 }, None);
            }
            assert!(fits_from_parts(dir.path(), MadeBy::Only(&maker())).is_ok());
            let path = Part { number: 2, of: 3 }.file(dir.path());
            let PartFile { part, fits, .. } =
                ciborium::from_reader(fs::read(&path).unwrap().as_slice()).unwrap();
            if named {
                write_part(dir.path(), part, Maker("another".into()), fits).unwrap();
            } else {
                let mut bytes = Vec::new();
                ciborium::into_writer(&Unnamed { part, fits }, &mut bytes).unwrap();
                fs::write(&path, bytes).unwrap();
            }
            let error = fits_from_parts(dir.path(), MadeBy::Only(&maker())).unwrap_err();
            assert!(error.contains("fit-part-2-of-3.cbor"), "{error}");
            assert!(error.contains("another build"), "{error}");
            assert!(fits_from_parts(dir.path(), MadeBy::Any).is_ok());
        }
    }

    /// The command itself holds the parts to the running program: made-up parts, whole but
    /// another maker's, are refused before anything is counted. Writing the report takes its
    /// parts by the same line.
    #[test]
    fn the_command_refuses_another_makers_parts() {
        let dir = tempfile::tempdir().unwrap();
        write_made_up(dir.path(), Part::WHOLE, None);
        let parts = dir.path().to_str().unwrap().to_owned();
        let error = run(&["--check".into(), "--parts".into(), parts]).unwrap_err();
        assert!(error.contains("another build"), "{error}");
    }

    /// One design file changed by one byte makes another maker, and the same files the same one.
    #[test]
    fn other_design_files_make_another_maker() {
        let texts: Vec<String> = (0..)
            .map_while(|k| files().json(k).map(str::to_owned))
            .collect();
        let this = Maker::of(&files()).unwrap();
        assert_eq!(this, Maker::of(&files()).unwrap());
        for design in 0..texts.len() {
            let mut texts = texts.clone();
            texts[design].push(' ');
            let changed = DesignFiles::new(texts).unwrap();
            assert_ne!(this, Maker::of(&changed).unwrap(), "design {design}");
        }
    }

    /// Parts come back as the runs' flights in order, or not at all: a part missing, a part there
    /// twice, parts of two splits, and a flight left out are each refused.
    #[test]
    fn parts_come_back_whole_or_not_at_all() {
        let runs = runs();
        let whole = tempfile::tempdir().unwrap();
        for number in 1..=3 {
            write_made_up(whole.path(), Part { number, of: 3 }, None);
        }
        let fits = fits_from_parts(whole.path(), MadeBy::Only(&maker())).unwrap();
        assert_eq!(fits.len(), runs.len());
        for (place, (run, got)) in runs.iter().zip(&fits).enumerate() {
            assert!(got.iter().map(|f| f.index).eq(run.indices.iter().copied()));
            assert!(got.iter().all(|f| f.design == place), "run {place}");
        }

        let refused = |dir: &tempfile::TempDir, what: &str| {
            let error = fits_from_parts(dir.path(), MadeBy::Only(&maker())).unwrap_err();
            assert!(error.contains(what), "{error}");
        };
        let missing = tempfile::tempdir().unwrap();
        for number in [1, 3] {
            write_made_up(missing.path(), Part { number, of: 3 }, None);
        }
        refused(&missing, "parts [2] of 3 are missing");

        let twice = tempfile::tempdir().unwrap();
        for number in 1..=2 {
            write_made_up(twice.path(), Part { number, of: 2 }, None);
        }
        fs::copy(
            Part { number: 1, of: 2 }.file(twice.path()),
            twice.path().join("again.cbor"),
        )
        .unwrap();
        refused(&twice, "there twice");

        let past = tempfile::tempdir().unwrap();
        for number in 1..=4 {
            write_made_up(past.path(), Part { number, of: 3 }, None);
        }
        refused(&past, "out of range");

        let too_many = tempfile::tempdir().unwrap();
        write_made_up(
            too_many.path(),
            Part {
                number: 1,
                of: usize::MAX,
            },
            None,
        );
        refused(&too_many, "more than the report's");

        let runs_short = tempfile::tempdir().unwrap();
        write_part(runs_short.path(), Part::WHOLE, maker(), vec![Vec::new()]).unwrap();
        refused(&runs_short, "1 runs, where the report has");

        let two_splits = tempfile::tempdir().unwrap();
        for number in 1..=2 {
            write_made_up(two_splits.path(), Part { number, of: 2 }, None);
        }
        write_made_up(two_splits.path(), Part { number: 3, of: 3 }, None);
        refused(&two_splits, "where another file's is of");

        let short = tempfile::tempdir().unwrap();
        for number in 1..=3 {
            write_made_up(short.path(), Part { number, of: 3 }, Some(5));
        }
        refused(&short, "not each once");

        refused(&tempfile::tempdir().unwrap(), "no part files");

        let broken = tempfile::tempdir().unwrap();
        write_made_up(broken.path(), Part::WHOLE, None);
        let path = Part::WHOLE.file(broken.path());
        let bytes = fs::read(&path).unwrap();
        fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
        refused(&broken, "fit-part-1-of-1.cbor");
    }

    /// Runs the fit's whole road on real flights: each parameter's error within a few of its
    /// standard errors, on both models, and a track that speaks to the wind where height doesn't.
    #[test]
    fn a_flight_comes_back_within_its_errors_and_a_track_speaks_to_the_wind() {
        let files = files();
        let track = fits::track_flights(Set::A, 1)[0];
        let height = (0..)
            .find(|k| {
                hpr_forensics::synthetic::draw(Set::A, *k).logger.profile == Profile::PerfectFlite
            })
            .unwrap();
        let made = fit_set(Set::A, &[track, height], &files, None).unwrap();
        let (with_track, alone) = if made[0].index == track {
            (&made[0], &made[1])
        } else {
            (&made[1], &made[0])
        };
        for fit in [with_track, alone] {
            assert!(fit.fitted);
            for (compared, asked) in fit.compared.iter().zip(ASKED) {
                assert!(compared.share().abs() < 5.0, "{asked:?}: {compared:?}");
            }
        }
        let wind = ASKED.iter().position(|a| *a == Asked::WindEast).unwrap();
        assert!(
            with_track.compared[wind].standard_error < 1.0,
            "{with_track:?}"
        );
        assert!(alone.compared[wind].standard_error > 2.0, "{alone:?}");
    }

    /// Noise past the reader leaves every parameter at about its stated range's width, and the
    /// reader turns away noise in place of a log.
    #[test]
    fn noise_tells_a_fit_nothing() {
        let files = files();
        let bins = fit_set(
            Set::A,
            &first(2),
            &files,
            Some(Noise {
                how: Noisy::Bins,
                size_m: 1_000.0,
                track_m: Some(5.0),
            }),
        )
        .unwrap();
        let log = fit_set(
            Set::A,
            &first(2),
            &files,
            Some(Noise {
                how: Noisy::Log,
                size_m: 5.0,
                track_m: None,
            }),
        )
        .unwrap();
        assert!(bins.iter().all(|f| !f.fitted));
        assert!(log.iter().all(|f| !f.fitted));
        for asked in ASKED {
            assert!(!Identification::of(asked, &bins).identified, "{asked:?}");
            assert!(!Identification::of(asked, &log).identified, "{asked:?}");
        }
    }

    /// The fit on a flight of another model comes back with the truth its noise-free fit gives.
    #[test]
    fn a_flight_of_another_model_has_a_truth_from_its_noise_free_fit() {
        let files = files();
        let made = fit_set(Set::B, &first(2), &files, None).unwrap();
        for fit in made.iter().filter(|f| f.fitted) {
            let drag = fit.compared[0];
            assert!(
                drag.truth.is_finite() && drag.share().abs() < 5.0,
                "{drag:?}"
            );
        }
    }

    /// Two platforms' reports may stand a few flights apart, no more, and nothing else may change.
    #[test]
    fn another_platform_stands_a_few_flights_off_at_most() {
        use serde_json::json;
        let apart = |a: serde_json::Value, b: serde_json::Value| {
            let mut apart = Apart::default();
            apart.walk("", &a, &b);
            apart
        };
        let within = apart(
            json!({"below": 50, "width": 0.112, "name": "drag"}),
            json!({"below": 45, "width": 0.113, "name": "drag"}),
        );
        assert!(within.broken.is_empty(), "{:?}", within.broken);
        assert_eq!((within.differing, within.most_flights), (2, 5));
        assert!(
            !apart(json!({"below": 50}), json!({"below": 44}))
                .broken
                .is_empty()
        );
        assert!(
            !apart(json!({"width": 0.1}), json!({"width": 0.2}))
                .broken
                .is_empty()
        );
        assert!(
            !apart(json!({"name": "a"}), json!({"name": "b"}))
                .broken
                .is_empty()
        );
        assert!(!apart(json!({"a": 1}), json!({"b": 1})).broken.is_empty());
        assert!(
            !apart(json!({"n": 100}), json!({"n": 104.0}))
                .broken
                .is_empty()
        );
        assert!(!apart(json!([1, 2]), json!([1])).broken.is_empty());
        // The draws made may stand five posteriors' 500 draws off, no more.
        let made = |made: u64| {
            apart(
                json!({"draws": {"made": 1_138_000_u64}}),
                json!({"draws": {"made": made}}),
            )
            .broken
        };
        assert!(made(1_140_500).is_empty(), "{:?}", made(1_140_500));
        assert!(made(1_135_500).is_empty(), "{:?}", made(1_135_500));
        assert!(!made(1_140_501).is_empty());
        assert!(!made(1_135_499).is_empty());
        // The failed draws stand only the flights' five off, not five posteriors' draws.
        let failed = |failed: u64| {
            apart(
                json!({"draws": {"failed": 124}}),
                json!({"draws": {"failed": failed}}),
            )
            .broken
        };
        assert!(failed(129).is_empty(), "{:?}", failed(129));
        assert!(failed(119).is_empty(), "{:?}", failed(119));
        assert!(!failed(130).is_empty());
        assert!(!failed(118).is_empty());
        assert!(!failed(624).is_empty());
        // A set's failed draws stand off by its own room, its five posteriors' that failed most
        // (ADR-372): set B's 281 against Linux's 298, in a room of 68; past it, it fails.
        let set_failed = |rooms: Vec<u64>, failed: u64| {
            let mut apart = Apart {
                failed_rooms: rooms,
                ..Apart::default()
            };
            apart.walk(
                "",
                &json!({"sets": [{"draws": {"failed": 170}}, {"draws": {"failed": 281}}]}),
                &json!({"sets": [{"draws": {"failed": 170}}, {"draws": {"failed": failed}}]}),
            );
            apart.broken
        };
        assert!(set_failed(vec![17, 68], 298).is_empty());
        assert!(set_failed(vec![17, 68], 349).is_empty());
        assert!(set_failed(vec![17, 68], 213).is_empty());
        assert!(!set_failed(vec![17, 68], 350).is_empty());
        assert!(!set_failed(vec![17, 68], 212).is_empty());
        // Without a room for the set, the flights' five.
        assert!(!set_failed(vec![17], 298).is_empty());
        assert!(set_failed(vec![17], 286).is_empty());
        // The room is the failed draws' alone: a set's other counts keep the flights' five.
        let mut apart = Apart {
            failed_rooms: vec![17, 68],
            ..Apart::default()
        };
        apart.walk(
            "",
            &json!({"sets": [{"draws": {"posteriors": 2276}}, {"draws": {"posteriors": 2296}, "not_converged": 6}]}),
            &json!({"sets": [{"draws": {"posteriors": 2276}}, {"draws": {"posteriors": 2302}, "not_converged": 12}]}),
        );
        assert_eq!(apart.broken.len(), 2, "{:?}", apart.broken);
        assert_eq!((apart.most_flights, apart.most_failed), (6, 0));
    }

    /// A set's room for its failed draws is the failures of its five posteriors that failed most,
    /// never less than five draws; a fit without a posterior, or with nothing to fit, adds nothing.
    #[test]
    fn the_failed_draws_room_is_five_posteriors_failures() {
        let fit = |failed: Option<usize>, fitted: bool| FlightFit {
            fitted,
            posterior: failed.map(|failed| hpr_forensics::posterior::Posterior {
                quantiles: [[0.9, 1.0, 1.1]; hpr_forensics::fit::FLOWN],
                effective_draws: 4.0,
                draws: 500,
                failed,
                enough: false,
            }),
            ..a_fit(0)
        };
        let fits = [
            fit(Some(31), true),
            fit(Some(16), true),
            fit(Some(7), true),
            fit(Some(7), true),
            fit(Some(7), true),
            fit(Some(6), true),
            fit(Some(40), false),
            fit(None, true),
        ];
        assert_eq!(failed_room(fits.iter()), 68);
        assert_eq!(failed_room(fits[..1].iter()), 31);
        assert_eq!(failed_room([fit(Some(1), true)].iter()), 5);
        assert_eq!(failed_room(std::iter::empty()), 5);
    }

    /// The worked example on the fit's page is this flight's. Its count of simulated flights is
    /// held to the nearest ten, as the platforms fly between 256 and 259 of them
    /// (ADR-495); every other number is held as printed.
    #[test]
    fn the_pages_worked_example_is_a_real_flights() {
        let files = files();
        let made = fit_set(Set::A, &[83], &files, None).unwrap();
        let page = std::fs::read_to_string(
            crate::designs::root()
                .unwrap()
                .join("docs/physics/flight-fit.md"),
        )
        .unwrap();
        assert!(page.contains("Calisto"));
        let rms_m = made[0].rms_m.unwrap();
        let quoted = format!(
            "{rms_m:.2} m ({:.1} ft), in about {} simulated flights",
            rms_m / 0.3048,
            (made[0].flown + 5) / 10 * 10
        );
        assert!(
            hpr_forensics::synthetic::designs::DESIGNS[made[0].design]
                .name
                .contains("calisto")
        );
        let mut missing = Vec::new();
        if !page.contains(&quoted) {
            missing.push(quoted);
        }
        for (compared, asked) in made[0].compared.iter().zip(ASKED) {
            let shares = fits::shares(asked, made[0].drift);
            let interval = shares
                .interval(compared.value, compared.standard_error)
                .unwrap();
            let decimals = if matches!(asked, Asked::WindEast | Asked::WindNorth) {
                2
            } else {
                3
            };
            let row = format!(
                "| {} | {:.d$} | {:.d$} to {:.d$} | {:.d$} |",
                asked.name(),
                compared.value,
                interval.low,
                interval.high,
                compared.truth,
                d = decimals
            )
            .replace('-', "\u{2212}");
            if !page.contains(&row) {
                missing.push(row);
            }
        }
        assert!(missing.is_empty(), "the page lacks {missing:#?}");
    }

    /// How often a fit says a second answer past the wind scan's reach, and how often that
    /// answer is the wrong one, on the committed slice ([ADR-382] §7, counted again on [ADR-483]'s logs): 1 of its
    /// 187 fits of a track, and it is wrong. The report's true wind for it lies within the scan's
    /// reach and within 1 m/s of the fit's own answer, and the answer left lies more than 3 m/s
    /// from it. The slice can't show an answer left that is right: two of its fits of a track have
    /// a true wind past the reach, and each fit's own answer is that wind, to within 1 m/s.
    /// The answer left being the flight's own is the command's test of flights in 12.5 and
    /// 13 m/s. `fit --slice` makes the slice again on every platform, so the lines stand for
    /// today's fit.
    ///
    /// [ADR-382]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0382-the-fits-wind-scan-on-a-log-with-a-track.md
    /// [ADR-483]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0483-synthetic-loggers-written-like-their-families-files.md
    #[test]
    fn the_slice_says_a_second_answer_twice_and_both_are_wrong() {
        let path = crate::designs::root()
            .unwrap()
            .join(format!("{REPORT}.slice.json"));
        let slice: crate::slice::Slice =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let tracks = slice
            .flights
            .iter()
            .filter(|flight| flight.made[0].contains(", with a track, "))
            .count();
        // A line's numbers, in order.
        let numbers = |line: &str| -> Vec<f64> {
            line.split([' ', ','])
                .filter_map(|word| word.parse().ok())
                .collect()
        };
        // A flight's line of one wind: its value, its standard error and its truth.
        let wind = |flight: &crate::slice::Flight, asked: Asked| {
            let line = flight
                .made
                .iter()
                .find(|line| line.starts_with(&format!("{}: ", asked.name())))
                .unwrap();
            numbers(line)
        };
        let reach = hpr_forensics::fit::wind_scan_reach_m_s();
        // The fits of a track whose true wind lies past the scan's reach: each one's own answer is
        // that wind, so none leaves a second.
        let past: Vec<(&str, u64)> = slice
            .flights
            .iter()
            .filter(|flight| flight.made[0].contains(", with a track, "))
            .filter_map(|flight| {
                let (east, north) = (
                    wind(flight, Asked::WindEast),
                    wind(flight, Asked::WindNorth),
                );
                (east[2].hypot(north[2]) >= reach).then(|| {
                    let off = (east[0] - east[2]).hypot(north[0] - north[2]);
                    assert!(off < 1.0, "{} flight {}: {off}", flight.set, flight.index);
                    assert!(
                        !flight
                            .made
                            .iter()
                            .any(|line| line.starts_with(SECOND_ANSWER)),
                        "{} flight {}",
                        flight.set,
                        flight.index
                    );
                    (flight.set.as_str(), flight.index)
                })
            })
            .collect();
        assert_eq!(past, [("b", 5198)]);
        let said: Vec<(&str, u64, Vec<f64>, Vec<f64>)> = slice
            .flights
            .iter()
            .filter_map(|flight| {
                let second = flight
                    .made
                    .iter()
                    .find(|line| line.starts_with(SECOND_ANSWER))?;
                let (east, north) = (
                    wind(flight, Asked::WindEast),
                    wind(flight, Asked::WindNorth),
                );
                // Fitted and true, each toward the east and the north.
                Some((
                    flight.set.as_str(),
                    flight.index,
                    vec![east[0], north[0], east[2], north[2]],
                    numbers(second),
                ))
            })
            .collect();
        assert_eq!((tracks, said.len()), (187, 2), "{said:?}");
        assert_eq!(
            said.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>(),
            [("b", 14569), ("b", 29063)]
        );
        for (set, index, fitted, second) in &said {
            let case = format!("{set} flight {index}: {fitted:?}, {second:?}");
            let (fitted_wind, truth) = ((fitted[0], fitted[1]), (fitted[2], fitted[3]));
            let (left, chi2, standing_chi2) = ((second[0], second[1]), second[2], second[3]);
            let apart = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1);
            assert!(left.0.hypot(left.1) > reach, "{case}");
            assert!(chi2 < standing_chi2, "{case}");
            assert!(truth.0.hypot(truth.1) < reach, "{case}");
            assert!(apart(fitted_wind, truth) < 1.0, "{case}");
            assert!(apart(left, truth) > 3.0, "{case}");
        }
    }

    /// A check counts the wind only where a track speaks to it. The log of height alone is a PerfectFlite's, as an
    /// RRC3's pad may lie further off than a fit takes.
    #[test]
    fn the_wind_is_counted_on_a_track_alone() {
        let files = files();
        let track = fits::track_flights(Set::A, 1)[0];
        let height = (0..)
            .find(|k| {
                hpr_forensics::synthetic::draw(Set::A, *k).logger.profile == Profile::PerfectFlite
            })
            .unwrap();
        let made = fit_set(Set::A, &[track, height], &files, None).unwrap();
        assert_eq!(fits::check(Asked::WindEast, &made).test.counts.given, 1);
        assert_eq!(fits::check(Asked::DragScale, &made).test.counts.given, 2);
    }

    /// The slice is part 1 of 21 of every run, 472 of the 9,815 fits: 62 of each test set's first
    /// 1,300 flights and 69 of the wind's flights past them, 10 of each run of noise, 96 of the
    /// calibration set's 2,000 (both of its models, half and half) and 44 of its wind's flights
    /// past them; each named once.
    #[test]
    fn the_slice_takes_every_21st_fit_of_each_run() {
        assert_eq!(SLICE, Part { number: 1, of: 21 });
        let runs = runs();
        let counts: Vec<usize> = runs
            .iter()
            .map(|run| SLICE.of_run(&run.indices).len())
            .collect();
        let fits: Vec<usize> = runs.iter().map(|run| run.indices.len()).collect();
        assert_eq!(counts[..4], [62, 69, 62, 69]);
        assert!(
            counts[4..4 + NOISES.len()].iter().all(|&n| n == 10),
            "{counts:?}"
        );
        assert_eq!(counts[4 + NOISES.len()..], [96, 44]);
        assert_eq!(counts.iter().sum::<usize>(), 472);
        assert_eq!(fits[..4], [1_300, 1_445, 1_300, 1_447]);
        assert_eq!(fits[4 + NOISES.len()..], [2_000, 923]);
        assert_eq!(fits.iter().sum::<usize>(), 9_815);
        let calibration = SLICE.of_run(&runs[4 + NOISES.len()].indices);
        let odd = calibration.iter().filter(|index| *index % 2 == 1).count();
        assert_eq!(odd * 2, calibration.len());
        let mut names = BTreeSet::new();
        for run in &runs {
            for index in SLICE.of_run(&run.indices) {
                assert!(names.insert((run.name(), index)), "{} {index}", run.name());
            }
        }
    }

    /// Made-up fits of the slice's places in every run, as [`fit_runs`] gives them.
    fn made_up_slice_runs() -> Vec<Vec<FlightFit>> {
        runs()
            .iter()
            .map(|run| SLICE.of_run(&run.indices).into_iter().map(a_fit).collect())
            .collect()
    }

    /// On another platform one fit of a comparison may stop otherwise than the committed slice
    /// says, and no other word of it may differ; a second such fit fails the comparison
    /// (ADR-369).
    #[test]
    fn another_platform_may_stop_one_fit_otherwise_and_no_more() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("slice.json");
        let line = |stop: &str, side: &str| {
            vec![
                format!(
                    "fit: fitted, with a track, {stop}, residual 0.001 of the spread, 767 flown"
                ),
                format!("drag scale: 0.791 ± 0.019, truth 0.822, share -1.624, {side}"),
            ]
        };
        let flight = |index: u64, stop: &str, side: &str| crate::slice::Flight {
            set: "b".to_owned(),
            index,
            made: line(stop, side),
        };
        let slice = |flights: Vec<crate::slice::Flight>| crate::slice::Slice {
            about: "made up".to_owned(),
            every: 21,
            flights,
        };
        let committed = slice(vec![
            flight(21, "at its step limit", "above"),
            flight(42, "converged", "inside"),
        ]);
        fs::write(&path, crate::slice::json(&committed).unwrap()).unwrap();
        let words = crate::slice::Held::Words;
        // One fit stops otherwise, its numbers moved too: named, allowed, and the rest holds.
        let mut one = committed.clone();
        one.flights[0].made[0] =
            "fit: fitted, with a track, converged, residual 0.002 of the spread, 203 flown".into();
        assert!(crate::slice::compare(&path, &one, words).is_some());
        let (stops, past) = other_platform_stops(&path, &mut one);
        assert_eq!(
            stops,
            ["b flight 21: its fit stops otherwise here than where the slice was written"]
        );
        assert_eq!(past, Vec::<String>::new());
        assert_eq!(crate::slice::compare(&path, &one, words), None);
        // Its truth on another side as well: the stop is set aside, the side still fails.
        let mut side = committed.clone();
        side.flights[0] = flight(21, "converged", "inside");
        let (stops, past) = other_platform_stops(&path, &mut side);
        assert_eq!((stops.len(), past.len()), (1, 0));
        let problem = crate::slice::compare(&path, &side, words).unwrap();
        assert!(problem.contains("b flight 21"), "{problem}");
        // Another word of the first line: not a stop set aside, and the comparison fails.
        let mut other = committed.clone();
        other.flights[0].made[0] = other.flights[0].made[0].replace("with a track", "height alone");
        assert_eq!(
            other_platform_stops(&path, &mut other).0,
            Vec::<String>::new()
        );
        assert!(crate::slice::compare(&path, &other, words).is_some());
        // Two fits stop otherwise: past the one allowed.
        let mut two = committed.clone();
        two.flights[0] = flight(21, "converged", "above");
        two.flights[1] = flight(42, "at its step limit", "inside");
        let (stops, past) = other_platform_stops(&path, &mut two);
        assert_eq!(stops.len(), 2);
        assert!(
            past[0].contains("2 fits of the slice stop otherwise"),
            "{past:?}"
        );
        assert_eq!(OTHER_PLATFORM_STOPS, 1);
    }

    /// A line whose side turns on rounding gives both, its own first: another platform may make
    /// either and nothing else, no other line may turn, and a slice with a third such flight fails
    /// (ADR-484).
    #[test]
    fn a_side_that_turns_on_rounding_is_marked_and_no_other_side_may_turn() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("slice.json");
        let flight = |index: u64, side: &str, bayesian: &str| crate::slice::Flight {
            set: "a".to_owned(),
            index,
            made: vec![
                "fit: fitted, with a track, converged, residual 0.001 of the spread".to_owned(),
                format!("drag scale: 0.791 ± 0.019, truth 0.822, share -1.624, {side}"),
                "mass scale: 1 ± 0.01, truth 1, share 0, not counted".to_owned(),
                format!("drag scale, Bayesian: 0.8 to 0.9, median 0.85, {bayesian}"),
            ],
        };
        let slice = |flights: Vec<crate::slice::Flight>| crate::slice::Slice {
            about: "made up".to_owned(),
            every: 21,
            flights,
        };
        let mut written = slice(vec![
            flight(21, "inside", "inside"),
            flight(42, "below", "above"),
        ]);
        let plain = written.clone();
        // Moved up nothing turns, moved down one side does; another flight's lines mark nothing.
        let moved = [
            flight(21, "inside", "inside"),
            flight(42, "below", "above"),
            flight(21, "above", "inside"),
            flight(63, "below", "below"),
        ];
        mark_turns(&mut written, &moved);
        assert!(written.flights[0].made[1].ends_with(", share -1.624, inside or above"));
        assert_eq!(turning(&written), BTreeSet::from([("a".to_owned(), 21)]));
        assert_eq!(written.flights[1], plain.flights[1]);
        assert_eq!(written.flights[0].made[2..], plain.flights[0].made[2..]);
        // Marked again it stays as it is.
        let once = written.clone();
        mark_turns(&mut written, &moved);
        assert_eq!(written, once);
        fs::write(&path, crate::slice::json(&written).unwrap()).unwrap();
        let words = crate::slice::Held::Words;
        let held = |made: &crate::slice::Slice| {
            let mut made = made.clone();
            let turned = other_platform_sides(&path, &mut made);
            (turned, crate::slice::compare(&path, &made, words))
        };
        // The side written first, then the other, named.
        assert_eq!(held(&plain), (Vec::new(), None));
        let mut above = plain.clone();
        above.flights[0] = flight(21, "above", "inside");
        let (turned, problem) = held(&above);
        assert_eq!((turned.len(), problem), (1, None));
        assert!(
            turned[0].contains("a flight 21: a truth falls above here"),
            "{turned:?}"
        );
        // A side the line doesn't give, another line of the flight, and another flight each fail.
        for (at, other) in [
            (0, flight(21, "below", "inside")),
            (0, flight(21, "both", "inside")),
            (0, flight(21, "no interval", "inside")),
            (0, flight(21, "inside", "above")),
            (1, flight(42, "inside", "above")),
        ] {
            let mut made = plain.clone();
            made.flights[at] = other;
            let (turned, problem) = held(&made);
            assert_eq!(turned, Vec::<String>::new());
            assert!(problem.is_some(), "{:?}", made.flights[at]);
        }
        // The build that writes the slice holds the mark itself: a slice without it differs, as
        // does one marked where nothing turns.
        let exact = crate::slice::Held::Exact;
        assert_eq!(crate::slice::compare(&path, &written, exact), None);
        assert!(crate::slice::compare(&path, &plain, exact).is_some());
        // Two flights may turn, a third fails.
        let many = |count: u64| {
            let flights = (1..=count).map(|i| flight(21 * i, "inside or above", "inside"));
            slice(flights.collect())
        };
        assert_eq!(too_many_turn(&many(2)), None);
        let problem = too_many_turn(&many(3)).unwrap();
        assert!(problem.contains("3 flights"), "{problem}");
        assert!(problem.contains("a flight 63"), "{problem}");
        assert_eq!((ROUNDING, ROUNDING_FLIGHTS), (1e-12, 2));
    }

    /// One fit changed writes other lines, in its numbers or its words, and a slice holding it
    /// fails, naming that flight alone; made again unchanged, it writes the same lines.
    #[test]
    fn one_changed_fit_writes_other_lines_and_fails_the_slice() {
        let fit = a_fit(21);
        let lines = slice_lines(&fit, false);
        assert_eq!(lines.len(), 2 + ASKED.len(), "{lines:?}");
        assert_eq!(lines[1 + ASKED.len()], "posterior: none drawn");
        assert_eq!(slice_lines(&fit.clone(), false), lines);
        assert!(lines[1].ends_with(", inside"), "{lines:?}");
        let words = |lines: &[String]| -> Vec<String> {
            lines.iter().map(|l| crate::slice::words(l)).collect()
        };
        // A value moved a little: a number moves, no word.
        let mut nudged = fit.clone();
        nudged.compared[0].value += 0.01;
        let moved = slice_lines(&nudged, false);
        assert_ne!(moved[1], lines[1]);
        assert_eq!(words(&moved), words(&lines));
        // Its truth past the interval, a fit that stopped at its step limit, a log with nothing to
        // fit: each a word.
        let mut past = fit.clone();
        past.compared[0].truth = 10.0;
        assert!(slice_lines(&past, false)[1].ends_with(", above"));
        let mut stopped = fit.clone();
        stopped.converged = false;
        assert_ne!(words(&slice_lines(&stopped, false))[0], words(&lines)[0]);
        let mut nothing = fit.clone();
        nothing.fitted = false;
        assert!(
            slice_lines(&nothing, false)[1..]
                .iter()
                .all(|l| l.ends_with(", not counted"))
        );
        // The wind is counted only with a track.
        assert!(lines[3].ends_with(", not counted"), "{lines:?}");
        let mut tracked = fit.clone();
        tracked.drift = true;
        assert!(!slice_lines(&tracked, false)[3].ends_with(", not counted"));
        // A posterior drawn: its draws, then each parameter's 5% and 95% points and median, with
        // its truth's side where the report counts it. Its numbers move no word; enough effective
        // draws or too few, and a truth past its 95% point, are words.
        let mut drawn_one = fit.clone();
        drawn_one.posterior = Some(hpr_forensics::posterior::Posterior {
            quantiles: [[0.5, 1.0, 1.5]; hpr_forensics::fit::FLOWN],
            effective_draws: 150.0,
            draws: 500,
            failed: 2,
            enough: true,
        });
        let posterior = slice_lines(&drawn_one, false);
        assert_eq!(posterior.len(), 2 + 2 * ASKED.len(), "{posterior:?}");
        assert_eq!(posterior[..=ASKED.len()], lines[..=ASKED.len()]);
        assert_eq!(
            posterior[1 + ASKED.len()],
            "posterior: 150 effective of the 400 draws read, 500 made, 2 failed, enough"
        );
        let bayesian = &posterior[2 + ASKED.len()..];
        assert_eq!(
            bayesian[0],
            format!(
                "{}, Bayesian: 0.5 to 1.5, median 1, inside",
                ASKED[0].name()
            )
        );
        // The wind, without a track, isn't counted by either method.
        assert!(bayesian[2].ends_with(", not counted"), "{bayesian:?}");
        let mut fewer = drawn_one.clone();
        if let Some(p) = fewer.posterior.as_mut() {
            p.effective_draws = 140.0;
        }
        let fewer_lines = slice_lines(&fewer, false);
        assert_ne!(fewer_lines, posterior);
        assert_eq!(words(&fewer_lines), words(&posterior));
        if let Some(p) = fewer.posterior.as_mut() {
            p.enough = false;
        }
        assert_ne!(words(&slice_lines(&fewer, false)), words(&posterior));
        // Past the posterior's 95% point, 1.5, and inside the least-squares interval, 1.56.
        let mut past = drawn_one.clone();
        past.compared[0].truth = 1.55;
        let past = slice_lines(&past, false);
        assert!(past[2 + ASKED.len()].ends_with(", above"), "{past:?}");
        assert!(past[1].ends_with(", inside"), "{past:?}");
        // A calibration fit draws no posterior, and says nothing of one.
        assert_eq!(slice_lines(&fit, true).len(), 1 + ASKED.len());

        // A calibration fit's lines carry its numbers alone: its errors make the shares.
        let calibration = slice_lines(&fit, true);
        assert_eq!(calibration[0], lines[0]);
        for (line, sided) in calibration[1..].iter().zip(&lines[1..]) {
            assert!(sided.starts_with(line.as_str()), "{line} / {sided}");
            assert!(
                line.ends_with(&format!("share {}", crate::slice::share(0.5))),
                "{line}"
            );
        }

        let drawn = [(Set::A, 1_219), (Set::B, 1_219)];
        let committed = made_up_slice_runs();
        let (slice, broken) = slice_of(&committed, &drawn).unwrap();
        assert_eq!(broken, Vec::<String>::new());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fit-intervals.slice.json");
        fs::write(&path, crate::slice::json(&slice).unwrap()).unwrap();
        for held in [crate::slice::Held::Exact, crate::slice::Held::Words] {
            let (again, _) = slice_of(&made_up_slice_runs(), &drawn).unwrap();
            assert_eq!(crate::slice::compare(&path, &again, held), None);
        }
        let mut changed = committed.clone();
        changed[2][3].compared[1].truth = -10.0;
        let (made, _) = slice_of(&changed, &drawn).unwrap();
        for held in [crate::slice::Held::Exact, crate::slice::Held::Words] {
            let problem = crate::slice::compare(&path, &made, held).unwrap();
            assert!(problem.contains("(1 differences)"), "{problem}");
            assert!(problem.contains("b flight 63 differs"), "{problem}");
        }
        // A fit missing from a run is refused, not passed over.
        let mut short = committed;
        short[0].pop();
        assert!(
            slice_of(&short, &drawn)
                .unwrap_err()
                .contains("61 of the slice's 62")
        );
    }

    /// The slice's parts (a slow platform's split in CI, M0.16a3): part k of n of the slice is the
    /// run's fits at those places of the slice's, the parts fit each of the slice's fits once, and
    /// each holds the committed slice's fits at its places in words, failing on one changed fit
    /// and on one fitted off its places.
    #[test]
    fn the_slices_parts_fit_it_once_and_each_holds_its_fits() {
        for run in runs() {
            for of in 1..=SLICE.of {
                for number in 1..=of {
                    let part = Part { number, of };
                    assert_eq!(
                        part.within(SLICE).unwrap().of_run(&run.indices),
                        part.of_run(&SLICE.of_run(&run.indices)),
                        "{} part {number}/{of}",
                        run.name()
                    );
                }
            }
        }
        let drawn = [(Set::A, 1_219), (Set::B, 1_219)];
        let whole = made_up_slice_runs();
        let (slice, _) = slice_of(&whole, &drawn).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fit-intervals.slice.json");
        fs::write(&path, crate::slice::json(&slice).unwrap()).unwrap();
        // A part's fits as `fit_runs` gives them: the whole's at the part's places.
        let fits_of = |part: Part, runs_made: &[Vec<FlightFit>]| -> Vec<Vec<FlightFit>> {
            runs()
                .iter()
                .zip(runs_made)
                .map(|(run, made)| {
                    let at: BTreeSet<u64> = part
                        .within(SLICE)
                        .unwrap()
                        .of_run(&run.indices)
                        .into_iter()
                        .collect();
                    made.iter()
                        .filter(|f| at.contains(&f.index))
                        .cloned()
                        .collect()
                })
                .collect()
        };
        let mut seen = Vec::new();
        for number in 1..=2 {
            let part = Part { number, of: 2 };
            let (made, broken) = slice_part_of(&fits_of(part, &whole), &drawn, part).unwrap();
            assert_eq!(broken, Vec::<String>::new());
            assert_eq!(
                crate::slice::compare_part(&path, &made, &part_places(part)),
                None
            );
            seen.extend(made.flights.iter().map(|f| (f.set.clone(), f.index)));
        }
        let mut all: Vec<_> = slice
            .flights
            .iter()
            .map(|f| (f.set.clone(), f.index))
            .collect();
        all.sort();
        seen.sort();
        assert_eq!(seen, all);
        // Set b's fit 63, the slice's fourth place in its run, is part 2's.
        let part = Part { number: 2, of: 2 };
        let mut changed = whole.clone();
        changed[2][3].compared[1].truth = -10.0;
        let (made, _) = slice_part_of(&fits_of(part, &changed), &drawn, part).unwrap();
        let problem = crate::slice::compare_part(&path, &made, &part_places(part)).unwrap();
        assert!(problem.contains("(1 differences)"), "{problem}");
        assert!(problem.contains("b flight 63 differs"), "{problem}");
        // Part 1's fits held to part 2's places: each is off them.
        let first = Part { number: 1, of: 2 };
        let (made, _) = slice_part_of(&fits_of(first, &whole), &drawn, first).unwrap();
        let problem = crate::slice::compare_part(&path, &made, &part_places(part)).unwrap();
        assert!(
            problem.contains("flight 0: made, but not in this part"),
            "{problem}"
        );
        // A split too fine to count is refused, not wrapped.
        assert!(
            Part {
                number: 1,
                of: usize::MAX
            }
            .within(SLICE)
            .is_err()
        );
        let last = Part {
            number: usize::MAX,
            of: usize::MAX,
        };
        assert!(last.within(SLICE).is_err());
        // A part missing one of its fits is refused.
        let mut short = fits_of(part, &whole);
        short[0].pop();
        assert!(slice_part_of(&short, &drawn, part).is_err());
    }

    /// Each rule the report holds a fit to names the fit that breaks it, among the flights drawn
    /// or the wind's, and only there.
    #[test]
    fn the_rules_for_one_fit_name_it() {
        let track = fits::track_flights(Set::A, 3);
        let mut misfit = a_fit(5);
        misfit.misfit_share = Some(0.2);
        let broken = slice_rules(Set::A, &misfit, 1_000, &track);
        assert!(broken[0].contains("A flight 5: its fit stands past the misfit's cut"));
        misfit.misfit_share = Some(f64::NAN);
        assert_eq!(slice_rules(Set::A, &misfit, 1_000, &track).len(), 1);
        misfit.index = 1_100;
        assert!(slice_rules(Set::A, &misfit, 1_000, &track).is_empty());
        misfit.index = track[2];
        assert_eq!(slice_rules(Set::A, &misfit, 0, &track).len(), 1);
        let logger = |index: u64| hpr_forensics::synthetic::draw(Set::A, index).logger.profile;
        let gnss = (0..).find(|&k| logger(k) == Profile::GnssTracker).unwrap();
        let other = (0..).find(|&k| logger(k) != Profile::GnssTracker).unwrap();
        for (index, rules) in [(gnss, 0), (other, 1)] {
            let mut nothing = a_fit(index);
            nothing.fitted = false;
            let broken = slice_rules(Set::A, &nothing, 1_000, &[]);
            assert_eq!(broken.len(), rules, "{index}: {broken:?}");
            assert!(slice_rules(Set::A, &nothing, index, &[]).is_empty());
        }
        // The slice holds its fits of sets A and B to the rules, and none of the others.
        let drawn = [(Set::A, 1_219), (Set::B, 1_219)];
        let mut made = made_up_slice_runs();
        for run in [0, 4, 4 + NOISES.len()] {
            made[run][1].misfit_share = Some(0.2);
        }
        let (_, broken) = slice_of(&made, &drawn).unwrap();
        assert_eq!(broken.len(), 1, "{broken:?}");
        assert!(broken[0].starts_with("A flight 21: "), "{broken:?}");
    }

    /// `--calibrate`'s classes split at 1 m, which is the worse class's, as the report's counts
    /// by residual do (ADR-384); a fit with no residual is in neither.
    #[test]
    fn the_residual_classes_split_at_one_meter() {
        let with = |index: u64, rms_m: Option<f64>| FlightFit {
            rms_m,
            ..a_fit(index)
        };
        let made = [
            with(0, Some(0.2)),
            with(1, Some(0.999)),
            with(2, Some(fits::RESIDUAL_SPLIT_M)),
            with(3, Some(4.0)),
            with(4, None),
        ];
        let indices = |fits: Vec<FlightFit>| fits.iter().map(|f| f.index).collect::<Vec<_>>();
        assert_eq!(indices(of_residual(&made, true)), [0, 1]);
        assert_eq!(indices(of_residual(&made, false)), [2, 3]);
        // The classes' printed names say 1 m.
        assert_eq!(fits::RESIDUAL_SPLIT_M, 1.0);
    }

    /// A path for kept fits is tried before the fitting: an existing file is left as it is, a missing
    /// one is created empty, and one that can't be written is refused.
    #[test]
    fn kept_fits_need_a_writable_path_and_keep_an_old_file_until_written() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("old.cbor");
        fs::write(&old, b"kept").unwrap();
        writable(&old).unwrap();
        assert_eq!(fs::read(&old).unwrap(), b"kept");
        let new = dir.path().join("new.cbor");
        writable(&new).unwrap();
        assert_eq!(fs::read(&new).unwrap(), b"");
        assert!(writable(&dir.path().join("no such directory").join("kept.cbor")).is_err());
    }

    /// Kept fits read back as they were written, a NaN truth and misfit among them, which JSON
    /// would have written as nothing.
    #[test]
    fn kept_fits_read_back_whole() {
        let mut said_nothing = a_fit(3);
        said_nothing.fitted = false;
        said_nothing.misfit_share = Some(f64::NAN);
        said_nothing.compared[0].truth = f64::NAN;
        said_nothing.compared[1].standard_error = f64::INFINITY;
        let first = vec![a_fit(1), said_nothing];
        let second = vec![a_fit(2)];
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("kept.cbor");
        write_kept(&path, &first, &second).unwrap();
        let (got_first, got_second) = read_kept(&path).unwrap();
        assert_eq!(got_second, second);
        assert_eq!(got_first[0], first[0]);
        let got = &got_first[1];
        assert!(got.misfit_share.unwrap().is_nan());
        assert!(got.compared[0].truth.is_nan());
        assert_eq!(got.compared[1].standard_error, f64::INFINITY);
        assert_eq!(got.index, 3);
        assert!(!got.fitted);
    }

    /// The shares hold the library's at their three figures where they were written, and within a
    /// few percent elsewhere; NaN holds nowhere.
    #[test]
    fn the_shares_hold_exactly_here_and_nearly_elsewhere() {
        let library = Shares {
            low: -1.27,
            high: 1.43,
        };
        let at = |low, high| Shares { low, high };
        assert!(shares_hold(at(-1.2704, 1.4296), library, true));
        assert!(!shares_hold(at(-1.276, 1.43), library, true));
        assert!(shares_hold(at(-1.31, 1.40), library, false));
        assert!(!shares_hold(at(-1.27, 1.52), library, false));
        assert!(!shares_hold(at(f64::NAN, 1.43), library, false));
        assert!(!shares_hold(at(f64::NAN, 1.43), library, true));
        // Near zero the absolute 0.002 holds where 5% wouldn't.
        let small = Shares {
            low: -0.01,
            high: 1.43,
        };
        assert!(shares_hold(at(-0.0115, 1.43), small, false));
        assert!(!shares_hold(at(-0.0125, 1.43), small, false));
    }

    /// The committed report keeps its own rules, read from its stored bands, counts and shares, and
    /// fails them when a test (counts and bands), a noise's identification or a share is written
    /// otherwise.
    #[test]
    fn the_committed_report_keeps_its_rules_by_its_counts() {
        let root = crate::designs::root().unwrap();
        let text = fs::read_to_string(root.join(format!("{REPORT}.json"))).unwrap();
        let report: Report = serde_json::from_str(&text).unwrap();
        assert_eq!(report_problems(&report), Vec::<String>::new());
        let fails = |change: &dyn Fn(&mut Report), what: &str| {
            let mut changed = report.clone();
            change(&mut changed);
            let broken = report_problems(&changed);
            assert!(
                broken.iter().any(|b| b.contains(what)),
                "{what}: {broken:?}"
            );
        };
        fails(
            &|r| {
                let mut c = r.sets[0].checks[0].test.counts;
                c.inside -= 60;
                c.below += 60;
                r.sets[0].checks[0].test = Test::of(c);
            },
            "A, least squares, drag scale: ",
        );
        // The two known gaps, set B's drag scale (ADR-368) and set A's wind toward the east
        // (ADR-495), must fail on their lower tails alone. Passing breaks the rules, and so does
        // failing on the upper tail too; another parameter failing as one does breaks them as any
        // failure would.
        fn drag_b(r: &mut Report) -> &mut Check {
            assert_eq!(r.sets[1].set, Set::B);
            let check = &mut r.sets[1].checks[0];
            assert_eq!(check.asked, Asked::DragScale);
            check
        }
        let known = report.sets[1].checks[0].test;
        let wind = report.sets[0].checks[2].test;
        assert_eq!(
            KNOWN_GAPS.map(|gap| (gap.set, gap.asked, gap.below, gap.given)),
            [
                (Set::A, Asked::WindEast, 106, 1_500),
                (Set::B, Asked::DragScale, 75, 1_000)
            ]
        );
        assert_eq!((known.counts.below, known.counts.given), (75, 1_000));
        assert_eq!((wind.counts.below, wind.counts.given), (106, 1_500));
        assert!(!wind.passes() && fails_below_alone(&wind), "{wind:?}");
        // One fewer below on set B, or two on set A, passes, so the entry would leave the list on
        // the platform that writes the report. Another platform may stand 5 flights off the recorded count, passing
        // or not, and no further.
        let eased = |set: usize, check: usize, fewer: u64, room: u64| {
            let mut checks = vec![report.sets[set].checks[check].clone()];
            let mut c = checks[0].test.counts;
            c.below -= fewer;
            c.inside += fewer;
            checks[0].test = Test::of(c);
            assert!(checks[0].test.passes(), "{c:?}");
            check_problems(report.sets[set].set, Method::LeastSquares, &checks, room)
        };
        for (set, check, first) in [(0, 2, 2), (1, 0, 1)] {
            assert_eq!(eased(set, check, first, 0).len(), 1);
            for fewer in first..=OTHER_PLATFORM_FLIGHTS {
                assert_eq!(
                    eased(set, check, fewer, OTHER_PLATFORM_FLIGHTS),
                    Vec::<String>::new()
                );
            }
            let past = OTHER_PLATFORM_FLIGHTS + 1;
            assert_eq!(eased(set, check, past, OTHER_PLATFORM_FLIGHTS).len(), 1);
        }
        // One more below than recorded is a gap that grew, on the platform that writes the
        // report; another platform may stand 5 flights off, and no further.
        let grown = |more: u64, room: u64| {
            let mut r = report.clone();
            let mut c = drag_b(&mut r).test.counts;
            c.inside -= more;
            c.below += more;
            drag_b(&mut r).test = Test::of(c);
            assert!(fails_below_alone(&drag_b(&mut r).test), "{c:?}");
            grown_gaps(&r.sets, room)
        };
        assert_eq!(grown(0, 0), Vec::<String>::new());
        assert_eq!(grown(5, OTHER_PLATFORM_FLIGHTS), Vec::<String>::new());
        assert_eq!(
            grown(6, OTHER_PLATFORM_FLIGHTS),
            [
                "B, least squares, drag scale: 81 below, past the 75 recorded and the 5 another \
              platform may stand off: the known gap has grown (ADR-368)"
            ]
        );
        fails(
            &|r| {
                let mut c = drag_b(r).test.counts;
                c.inside -= 1;
                c.below += 1;
                drag_b(r).test = Test::of(c);
            },
            "B, least squares, drag scale: 76 below, past the 75 recorded: the known gap has grown",
        );
        assert!(!known.passes() && fails_below_alone(&known), "{known:?}");
        fails(
            &|r| {
                let passing = r.sets[0].checks[0].test;
                drag_b(r).test = passing;
            },
            "B, least squares, drag scale: 48 below, 881 inside, 71 above of 1000: passes the test: \
             take it off the known gaps",
        );
        fails(
            &|r| {
                let mut c = drag_b(r).test.counts;
                c.inside -= 60;
                c.above += 60;
                drag_b(r).test = Test::of(c);
            },
            "B, least squares, drag scale: 75 below, 822 inside, 103 above of 1000: fails the test \
             past its lower tail",
        );
        fails(
            &|r| {
                let failing = r.sets[1].checks[0].test;
                r.sets[1].checks[1].test = failing;
            },
            "B, least squares, impulse scale: 75 below, 882 inside, 43 above of 1000: fails the test",
        );
        fails(
            &|r| {
                let failing = r.sets[1].checks[0].test;
                r.sets[0].checks[0].test = failing;
            },
            "A, least squares, drag scale: 75 below, 882 inside, 43 above of 1000: fails the test",
        );
        // The Bayesian option's counts and probes break nothing until M7.3c4 (ADR-320 §8); its
        // identification does, on set A and on noise.
        let mut bayesian_failing = report.clone();
        let passing = bayesian_failing.sets[0].checks[0].test;
        let bayes = &mut bayesian_failing.sets[0].bayesian[0];
        let mut c = bayes.test.counts;
        c.inside = c.inside.saturating_sub(60);
        c.below += 60;
        bayes.test = Test::of(c);
        for test in bayes.probes.values_mut() {
            *test = passing;
        }
        assert_eq!(report_problems(&bayesian_failing), Vec::<String>::new());
        fails(
            &|r| r.sets[0].bayesian[1].identification.identified = false,
            "Bayesian, impulse scale: not identified on set A",
        );
        fails(
            &|r| {
                let id = r.noise[0].bayesian.values_mut().next().unwrap();
                id.identified = true;
            },
            "Bayesian, drag scale: identified on noise",
        );
        fails(
            &|r| {
                let passing = r.sets[1].checks[1].test;
                let test = r.sets[1].checks[1].probes.values_mut().next().unwrap();
                *test = passing;
            },
            "the probe",
        );
        fails(
            &|r| r.sets[0].checks[0].identification.identified = false,
            "not identified on set A",
        );
        fails(&|r| r.sets[1].said_nothing += 1, "a GNSS receiver's alone");
        fails(&|r| r.sets[0].largest_misfit = f64::NAN, "the misfit's cut");
        fails(
            &|r| {
                let id = r.noise[0].identified.values_mut().next().unwrap();
                id.identified = true;
            },
            "identified on noise",
        );
        fails(
            &|r| r.shares.get_mut(&Asked::DragScale).unwrap()[0].high = 1.44,
            "the report's shares aren't the library's",
        );
    }

    /// The gate fits the slice whole in place of the whole fit, and the night fits the whole. A pull
    /// request fits the slice on every platform, in parts: `ci_layout`'s tests hold that.
    #[test]
    fn the_gate_checks_the_fits_slice_and_the_night_the_whole() {
        let root = crate::designs::root().unwrap();
        let ci = fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
        let ci = ci.replace("\r\n", "\n");
        // The night fits the whole, the calibration set among it, and holds the slice in words.
        assert!(ci.contains("-- fit --check --other-platform --parts target/fit-parts\n"));
        let gate = fs::read_to_string(root.join("scripts/gate.sh")).unwrap();
        let step = gate
            .lines()
            .find(|line| line.trim_start().starts_with("validate) echo"))
            .unwrap();
        assert!(
            step.contains("--profile report-check -- fit --slice && "),
            "{step}"
        );
        assert!(!step.contains("fit --check"), "{step}");
        assert!(!step.contains("--other-platform"), "{step}");
    }
}
