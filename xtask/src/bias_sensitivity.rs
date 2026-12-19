//! What the private collection's apogee bias is sensitive to, and how it splits by the design
//! file's mass override (issue #479; the causes it tests are in `docs/research/apogee-bias.md`,
//! and ADR-428 moved the issue up).
//!
//! - **The runs.** `cargo xtask fixture-flights` flies each flight it compares with its log
//!   three more times, each with one input moved and the rest as the report flies it: every
//!   stage's mass without its motors times [`DRY_MASS_SCALE`], the zero-lift drag coefficient
//!   times [`DRAG_SCALE`], and every motor's total impulse times [`IMPULSE_SCALE`]. Each run is
//!   flown once. They are sensitivity runs, not a correction: no default of HPR Sim changes.
//! - **The finish runs (issue #585).** Each flight is flown twice more with every part's finish
//!   set to one of [`FINISHES`]: Hoerner's optimum paint-sprayed surface, 5 µm, and a polished
//!   one, 0.5 µm (Barrowman 1967 Table 4-1, after Hoerner 1965 p. 5-3). Automotive-type paint,
//!   gel coat and sanded fiberglass measured in published work convert to about 0.1 to 14 µm of
//!   sand-grain roughness at 2 to 6 times their Ra; coarse marine coatings and sanded wood read
//!   higher (`docs/research/hobby-finish-roughness.md`). Most of these designs' outside parts fly
//!   OpenRocket's regular paint, 60 µm, so these runs size what a truer finish would do to the
//!   bias. A finish changes skin friction alone. Each run's errors are split by a stage's
//!   override as the report's own are, so the gap between the two groups can be read at one
//!   finish.
//! - **The split.** Each flight's design file is sorted by its widest mass override
//!   ([`Widest`]), read as `scripts/collection-mass-overrides.py` reads it. A stage's override
//!   that covers its parts is the one a weighed rocket's mass would sit in, so the bias is split
//!   by whether the design has one.
//! - **The two sources.** Most of the flights flagged as deploying before apogee come from two
//!   sources (`docs/research/early-deployment-bias.md`). Their flights' designs, pooled, are
//!   counted by the same override and by how many outside parts state no finish, beside the
//!   other flights'.
//! - **What is published.** Aggregates only, as the collection's license allows: no flight is
//!   named or numbered, no source is named, and a group's errors are held back when its
//!   partition has a group of one to [`BIN_FLOOR`] − 1 flights, since its errors would then
//!   follow from the published ones by subtraction ([`publishable`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use hpr_design::Finish;
use hpr_io::ork::Element;
use serde::{Deserialize, Serialize};

use crate::tip_off_flights::{BIN_FLOOR, COLLECTION_DECIMALS, Errors};

/// Every stage's mass without its motors, over the design's, in the mass run: +5% (issue #479).
pub const DRY_MASS_SCALE: f64 = 1.05;
/// The zero-lift drag coefficient over HPR Sim's, in the drag run: ×1.1 (issue #479).
pub const DRAG_SCALE: f64 = 1.1;
/// Every motor's total impulse over its curve's, in the impulse run: −3% (issue #479).
pub const IMPULSE_SCALE: f64 = 0.97;
/// The sources pooled: the two with the most flights flagged as deploying before apogee.
pub const POOLED_SOURCES: usize = 2;
/// The finish runs (issue #585): every part's finish set to each in turn, with its name in the
/// report. Each is a row of Barrowman 1967 Table 4-1 ([`Finish`]).
pub const FINISHES: [(&str, Finish); 2] = [
    (
        "every part at 5 µm, an optimum paint-sprayed surface",
        Finish::OptimumPaint {},
    ),
    (
        "every part at 0.5 µm, a polished surface",
        Finish::Polished {},
    ),
];

/// The tags of the parts OpenRocket gives a surface finish: the outside of the airframe
/// (`hpr_io::ork`'s reader, `attached.rs`'s `finish`).
const OUTSIDE_TAGS: [&str; 9] = [
    "nosecone",
    "bodytube",
    "transition",
    "trapezoidfinset",
    "ellipticalfinset",
    "freeformfinset",
    "tubefinset",
    "launchlug",
    "railbutton",
];

/// The widest mass override in a design file, widest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Widest {
    /// A stage's, covering the stage's parts: where a weighed rocket's mass would be entered.
    Stage,
    /// Another part's, covering the parts inside it: a pod, or a tube with parts inside.
    Assembly,
    /// Parts' own masses only, or a stage's that doesn't cover its parts.
    Parts,
    /// No mass override at all.
    Nothing,
}

/// What a design file says about its mass and its finish, from its XML alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DesignFacts {
    /// The widest mass override.
    pub widest: Widest,
    /// Whether a comment on a stage whose override covers its parts, or on the rocket, mentions
    /// weighing (a word `weigh`, `weighed`, `weighing`, `weighs` or `weigh-in`): where a file
    /// would most likely say that its mass was weighed.
    pub says_weighed: bool,
    /// Whether every stage on the axis overrides its mass over its parts: the whole rocket's
    /// mass, motors aside.
    pub whole_rocket: bool,
    /// The parts that take a surface finish ([`OUTSIDE_TAGS`]).
    pub outside_parts: usize,
    /// Of those, the ones that state none: OpenRocket then flies regular paint.
    pub unstated_finish: usize,
    /// Of those, the ones that fly regular paint: no finish stated, `normal`, or a word the
    /// reader has no roughness for (`hpr_io::ork`'s `finish`), as OpenRocket flies each
    /// (`validation/oracles/openrocket/finish.py`).
    pub regular_paint: usize,
    /// Of those, the ones that state OpenRocket's polished finish, which the reader flies at
    /// 2 µm: rougher in the 5 µm finish run (issue #585).
    pub polished: usize,
}

/// Whether a component's mass override covers its parts: the later written of the flag for the
/// mass alone, `overridesubcomponentsmass`, and the older one for all three quantities,
/// `overridesubcomponents`, as OpenRocket 24.12 and `hpr_io::ork` read them (ADR-095).
fn covers(element: &Element) -> bool {
    let mut said = false;
    for child in element.elements() {
        if child.name == "overridesubcomponentsmass" || child.name == "overridesubcomponents" {
            said = child.text().trim() == "true";
        }
    }
    said
}

/// The finish words `hpr_io::ork`'s reader has a roughness for; any other flies regular paint.
const FINISH_WORDS: [&str; 5] = ["rough", "unfinished", "normal", "smooth", "polished"];

/// The words that mention weighing; `weight` is not one ("weight from the kit's catalog").
const WEIGHING_WORDS: [&str; 5] = ["weigh", "weighed", "weighing", "weighs", "weigh-in"];

/// Whether `element`'s own `<comment>` mentions weighing: one of [`WEIGHING_WORDS`], whole.
fn mentions_weighing(element: &Element) -> bool {
    element.child("comment").is_some_and(|comment| {
        comment
            .text()
            .to_lowercase()
            .split(|c: char| !(c.is_alphanumeric() || c == '-'))
            .any(|word| WEIGHING_WORDS.contains(&word))
    })
}

/// What the design document under `root` (`<openrocket>`) says, read as
/// `scripts/collection-mass-overrides.py` reads it: every element under `<rocket>` with an
/// `<overridemass>` is a mass override; a stage's that covers its parts is [`Widest::Stage`],
/// another that covers them [`Widest::Assembly`], any other [`Widest::Parts`].
///
/// # Errors
///
/// A document with no `<rocket>`.
pub(crate) fn facts(root: &Element) -> Result<DesignFacts, String> {
    let rocket = root
        .child("rocket")
        .ok_or("the design document has no rocket")?;
    let stages: Vec<&Element> = rocket
        .child("subcomponents")
        .map(|parts| parts.children_named("stage").collect())
        .unwrap_or_default();
    let mut facts = DesignFacts {
        widest: Widest::Nothing,
        says_weighed: mentions_weighing(rocket),
        whole_rocket: !stages.is_empty()
            && stages
                .iter()
                .all(|stage| stage.child("overridemass").is_some() && covers(stage)),
        outside_parts: 0,
        unstated_finish: 0,
        regular_paint: 0,
        polished: 0,
    };
    let mut stack = vec![rocket];
    while let Some(element) = stack.pop() {
        if element.child("overridemass").is_some() {
            let kind = match (element.name == "stage", covers(element)) {
                (true, true) => {
                    facts.says_weighed |= mentions_weighing(element);
                    Widest::Stage
                }
                (false, true) => Widest::Assembly,
                (_, false) => Widest::Parts,
            };
            facts.widest = facts.widest.min(kind);
        }
        if OUTSIDE_TAGS.contains(&element.name.as_str()) {
            facts.outside_parts += 1;
            let finish = element.child("finish").map(|f| f.text().trim().to_owned());
            facts.unstated_finish += usize::from(finish.is_none());
            facts.regular_paint += usize::from(
                finish
                    .as_deref()
                    .is_none_or(|f| f == "normal" || !FINISH_WORDS.contains(&f)),
            );
            facts.polished += usize::from(finish.as_deref() == Some("polished"));
        }
        stack.extend(element.elements());
    }
    Ok(facts)
}

/// One flight the collection's report compares, kept on this machine: never written.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CollectionFlight {
    /// The SHA-256 of the design file's bytes, to count distinct designs.
    pub design: String,
    /// What the design file says.
    pub facts: DesignFacts,
    /// Who flew it, as the collection's catalog names the team or flier.
    pub source: String,
    /// Whether the manifest flags a deployment before apogee.
    pub early: bool,
    /// The logged apogee as a height climbed, m.
    pub logged_m: f64,
    /// The apogee as the report flies it, m climbed.
    pub as_flown_m: f64,
    /// With every stage's mass without its motors times [`DRY_MASS_SCALE`], m climbed.
    pub heavier_m: f64,
    /// With the zero-lift drag coefficient times [`DRAG_SCALE`], m climbed.
    pub draggier_m: f64,
    /// With every motor's total impulse times [`IMPULSE_SCALE`], m climbed.
    pub weaker_m: f64,
    /// With every part's finish each of [`FINISHES`], in its order, m climbed.
    pub smoother_m: [f64; FINISHES.len()],
}

impl CollectionFlight {
    fn error_percent(&self, apogee_m: f64) -> f64 {
        100.0 * (apogee_m - self.logged_m) / self.logged_m
    }

    /// The three runs' apogees, in [`RUNS`]' order after the first.
    fn moved_m(&self) -> [f64; 3] {
        [self.heavier_m, self.draggier_m, self.weaker_m]
    }
}

/// The four runs: their names and the scale of the input each moves, in the published order.
const RUNS: [(&str, f64); 4] = [
    ("as the report flies it", 1.0),
    ("dry mass +5%", DRY_MASS_SCALE),
    ("drag coefficient ×1.1", DRAG_SCALE),
    ("total impulse −3%", IMPULSE_SCALE),
];

/// One finish run over every flight compared (issue #585).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinishRun {
    /// The finish every part is given.
    pub name: String,
    /// Its roughness height, µm.
    pub roughness_um: f64,
    /// The errors against the logs, per cent.
    pub errors: Errors,
    /// The apogee's mean move from the report's own run, per cent of that run's apogee.
    pub mean_move_percent: f64,
    /// Its errors split as [`BiasSensitivity::by_stage_override`] splits the report's own:
    /// published or held back with it.
    pub by_stage_override: Vec<Group>,
}

/// One run over every flight compared.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run {
    /// What was moved.
    pub name: String,
    /// The moved input's scale; 1 for the report's own run.
    pub scale: f64,
    /// The errors against the logs, per cent.
    pub errors: Errors,
    /// The apogee's mean move from the report's own run, per cent of that run's apogee; none for
    /// the report's own run.
    pub mean_move_percent: Option<f64>,
    /// The change in the moved input, per cent, that would take the report's own mean error to
    /// zero, were the mean error linear in the input through the report's run and this one
    /// ([`to_zero_percent`]); none for the report's own run.
    pub to_zero_percent: Option<f64>,
}

/// The change in an input, per cent, that takes a mean error of `own_percent` to zero along the
/// straight line through it and `moved_percent`, the mean error with the input times `scale`:
/// $x_0 = -e_0 \cdot 100(s - 1) / (e_s - e_0)$. Both errors are per cent of the logged apogees,
/// so the line is drawn in the errors themselves, not in the apogee's move, which is per cent
/// of the simulated apogee and smaller by the factor $1 + e_0/100$. None when the run moves the
/// mean error none.
fn to_zero_percent(own_percent: f64, moved_percent: f64, scale: f64) -> Option<f64> {
    let change = moved_percent - own_percent;
    (change != 0.0).then(|| -own_percent * 100.0 * (scale - 1.0) / change)
}

impl Run {
    /// The mean move per 1% of the moved input, signed: the collection's own elasticity.
    pub fn per_percent(&self) -> Option<f64> {
        self.mean_move_percent
            .map(|moved| moved / (100.0 * (self.scale - 1.0)))
    }
}

/// A group of the flights compared: its count, and its errors where they may be published.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Group {
    /// What the group's flights share.
    pub name: String,
    /// How many flights.
    pub flights: usize,
    /// Their errors as the report flies them, per cent; none if held back ([`publishable`]) or
    /// for an empty group.
    pub errors: Option<Errors>,
}

/// The flights of some sources, counted by what their design files say.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Builds {
    /// The flights.
    pub flights: usize,
    /// Of those, the ones flagged as deploying before apogee.
    pub early: usize,
    /// The distinct design files they fly, by their bytes.
    pub designs: usize,
    /// The flights by their design's widest mass override, in [`Widest`]'s order: a stage's,
    /// an assembly's, parts' only, none.
    pub by_override: [usize; 4],
    /// The outside parts of the distinct designs.
    pub outside_parts: usize,
    /// Of those, the ones that state no finish.
    pub unstated_finish: usize,
    /// Of those, the ones that fly regular paint, OpenRocket's default ([`DesignFacts`]).
    pub regular_paint: usize,
    /// Of those, the ones that state the polished finish, 2 µm ([`DesignFacts`]).
    pub polished: usize,
}

impl Builds {
    fn of<'a>(flights: impl Iterator<Item = &'a CollectionFlight>) -> Self {
        let mut builds = Self::default();
        let mut designs = BTreeSet::new();
        for flight in flights {
            builds.flights += 1;
            builds.early += usize::from(flight.early);
            builds.by_override[flight.facts.widest as usize] += 1;
            if designs.insert(flight.design.as_str()) {
                builds.outside_parts += flight.facts.outside_parts;
                builds.unstated_finish += flight.facts.unstated_finish;
                builds.regular_paint += flight.facts.regular_paint;
                builds.polished += flight.facts.polished;
            }
        }
        builds.designs = designs.len();
        builds
    }
}

/// The two sources' flights, pooled, beside the other flights'.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pool {
    /// The sources pooled.
    pub sources: usize,
    /// Their flights.
    pub pooled: Builds,
    /// The other flights compared.
    pub rest: Builds,
}

/// The aggregate the collection's report publishes (issue #479).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BiasSensitivity {
    /// The flights compared with their logs.
    pub flights: usize,
    /// The report's own run, then each input moved.
    pub runs: Vec<Run>,
    /// The finish runs, in [`FINISHES`]' order (issue #585).
    pub finish_runs: Vec<FinishRun>,
    /// Of the flights with a stage's override covering its parts, how many say in a comment on
    /// that stage or on the rocket that a mass was weighed; the rest can't be told apart from a
    /// catalog or drawn figure.
    pub stage_overrides_saying_weighed: usize,
    /// Of the flights with a stage's override covering its parts, how many override every
    /// stage on the axis that way: the whole rocket's mass, motors aside.
    pub stage_overrides_whole_rocket: usize,
    /// The flights with a stage's override covering its parts, and those without.
    pub by_stage_override: Vec<Group>,
    /// Those without, by an assembly's override and by parts' only or none.
    pub without_by_override: Vec<Group>,
    /// The flights by the input whose 1% moves their apogee most.
    pub by_most_moved: Vec<Group>,
    /// The two sources' flights, pooled.
    pub pool: Pool,
}

/// Whether the groups of a partition of a published set may each publish their errors: every
/// group empty or of at least [`BIN_FLOOR`] flights. A group of one to four would give those
/// flights' errors nearly alone, and with the others published, the last group's follow from
/// the set's by subtraction, so all are held back together.
fn publishable(counts: &[usize]) -> bool {
    counts.iter().all(|&n| n == 0 || n >= BIN_FLOOR)
}

/// Whether a partition's errors are published: every group with a flight has them.
fn published(groups: &[Group]) -> bool {
    groups.iter().all(|g| g.flights == 0 || g.errors.is_some())
}

fn round(value: f64) -> f64 {
    let scale = 10f64.powi(COLLECTION_DECIMALS);
    (value * scale).round() / scale
}

fn rounded(errors: Errors) -> Errors {
    Errors {
        mean_absolute_percent: round(errors.mean_absolute_percent),
        mean_percent: round(errors.mean_percent),
    }
}

/// The groups of `flights` that `of` sorts each into, named by `names`, their errors published
/// together or held back together ([`publishable`]). `flights` is a published set or a group of
/// another partition; `parent_published` says whether that group's errors are published, and if
/// not these are held back too, since a group of a held-back group follows from its siblings'
/// and the whole set's.
fn partition(
    flights: &[&CollectionFlight],
    names: &[&str],
    parent_published: bool,
    of: impl Fn(&CollectionFlight) -> usize,
) -> Vec<Group> {
    partition_of(flights, names, parent_published, of, |f| f.as_flown_m)
}

/// [`partition`] of the errors of the apogee `apogee` gives each flight: a finish run's.
fn partition_of(
    flights: &[&CollectionFlight],
    names: &[&str],
    parent_published: bool,
    of: impl Fn(&CollectionFlight) -> usize,
    apogee: impl Fn(&CollectionFlight) -> f64,
) -> Vec<Group> {
    let mut members: Vec<Vec<f64>> = vec![Vec::new(); names.len()];
    for flight in flights {
        members[of(flight)].push(flight.error_percent(apogee(flight)));
    }
    let counts: Vec<usize> = members.iter().map(Vec::len).collect();
    let published = parent_published && publishable(&counts);
    names
        .iter()
        .zip(&members)
        .map(|(name, errors)| Group {
            name: (*name).to_owned(),
            flights: errors.len(),
            errors: if published {
                Errors::of(errors).map(rounded)
            } else {
                None
            },
        })
        .collect()
}

/// The sources pooled: the [`POOLED_SOURCES`] with the most flights flagged early among
/// `flights`, each with at least one.
///
/// # Errors
///
/// Fewer such sources, or a tie for the last place, which no rule here settles.
fn pooled_sources(flights: &[CollectionFlight]) -> Result<BTreeSet<&str>, String> {
    let mut early: BTreeMap<&str, usize> = BTreeMap::new();
    for flight in flights.iter().filter(|f| f.early) {
        *early.entry(flight.source.as_str()).or_default() += 1;
    }
    let mut ranked: Vec<(&str, usize)> = early.into_iter().collect();
    ranked.sort_by_key(|&(_, early)| std::cmp::Reverse(early));
    if ranked.len() < POOLED_SOURCES {
        return Err(format!(
            "fewer than {POOLED_SOURCES} sources have a flight flagged early"
        ));
    }
    if ranked
        .get(POOLED_SOURCES)
        .is_some_and(|next| next.1 == ranked[POOLED_SOURCES - 1].1)
    {
        return Err(format!(
            "sources tie for the last of the {POOLED_SOURCES} places by flights flagged early"
        ));
    }
    Ok(ranked
        .into_iter()
        .take(POOLED_SOURCES)
        .map(|(source, _)| source)
        .collect())
}

impl BiasSensitivity {
    /// The aggregate of `flights`.
    ///
    /// # Errors
    ///
    /// No flights, an apogee that isn't a positive finite number, or no clear two sources to
    /// pool ([`pooled_sources`]).
    pub(crate) fn of(flights: &[CollectionFlight]) -> Result<Self, String> {
        if flights.is_empty() {
            return Err("no flight was compared".to_owned());
        }
        for f in flights {
            if [
                f.logged_m,
                f.as_flown_m,
                f.heavier_m,
                f.draggier_m,
                f.weaker_m,
            ]
            .iter()
            .chain(&f.smoother_m)
            .any(|v| !(v.is_finite() && *v > 0.0))
            {
                return Err("a collection flight's apogee is not a positive number".to_owned());
            }
        }
        let n = flights.len() as f64;
        let own: Vec<f64> = flights
            .iter()
            .map(|f| f.error_percent(f.as_flown_m))
            .collect();
        let own_mean = Errors::of(&own).ok_or("no errors")?.mean_percent;
        let runs = RUNS
            .iter()
            .enumerate()
            .map(|(i, (name, scale))| {
                let apogee = |f: &CollectionFlight| {
                    if i == 0 {
                        f.as_flown_m
                    } else {
                        f.moved_m()[i - 1]
                    }
                };
                let errors: Vec<f64> = flights.iter().map(|f| f.error_percent(apogee(f))).collect();
                let moves = flights.iter().fold(0.0, |sum, f| {
                    sum + 100.0 * (apogee(f) - f.as_flown_m) / f.as_flown_m
                });
                let errors = Errors::of(&errors).ok_or("no errors")?;
                Ok(Run {
                    name: (*name).to_owned(),
                    scale: *scale,
                    errors: rounded(errors),
                    mean_move_percent: (i > 0).then(|| round(moves / n)),
                    to_zero_percent: if i == 0 {
                        None
                    } else {
                        to_zero_percent(own_mean, errors.mean_percent, *scale).map(round)
                    },
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let every: Vec<&CollectionFlight> = flights.iter().collect();
        let stage_names = [
            "a stage's override, covering its parts",
            "no stage's override covering its parts",
        ];
        let by_stage = |f: &CollectionFlight| usize::from(f.facts.widest != Widest::Stage);
        let by_stage_override = partition(&every, &stage_names, true, by_stage);
        let finish_runs = FINISHES
            .iter()
            .enumerate()
            .map(|(i, (name, finish))| {
                let errors: Vec<f64> = flights
                    .iter()
                    .map(|f| f.error_percent(f.smoother_m[i]))
                    .collect();
                let moves = flights.iter().fold(0.0, |sum, f| {
                    sum + 100.0 * (f.smoother_m[i] - f.as_flown_m) / f.as_flown_m
                });
                Ok(FinishRun {
                    name: (*name).to_owned(),
                    roughness_um: finish.roughness_m().map_err(|e| e.to_string())? * 1e6,
                    errors: rounded(Errors::of(&errors).ok_or("no errors")?),
                    mean_move_percent: round(moves / n),
                    by_stage_override: partition_of(&every, &stage_names, true, by_stage, |f| {
                        f.smoother_m[i]
                    }),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let stage_published = published(&by_stage_override);
        let without: Vec<&CollectionFlight> = flights
            .iter()
            .filter(|f| f.facts.widest != Widest::Stage)
            .collect();
        let without_by_override = partition(
            &without,
            &[
                "an assembly's override, covering its parts",
                "parts' overrides only (or a stage's not covering its parts), or none",
            ],
            stage_published,
            |f| usize::from(f.facts.widest != Widest::Assembly),
        );
        let by_most_moved = partition(
            &every,
            &["dry mass", "drag coefficient", "total impulse"],
            true,
            |f| {
                // Each run's move per 1% of its input, either way: the flight's sensitivity to
                // that input, not to the step the run took.
                let moved = f
                    .moved_m()
                    .iter()
                    .zip(&RUNS[1..])
                    .map(|(m, (_, scale))| {
                        ((m - f.as_flown_m) / f.as_flown_m / (scale - 1.0)).abs()
                    })
                    .collect::<Vec<f64>>();
                // The first of the largest, in the runs' order: a tie to the bit goes to mass.
                (0..moved.len()).fold(0, |best, i| if moved[i] > moved[best] { i } else { best })
            },
        );
        let sources = pooled_sources(flights)?;
        let pool = Pool {
            sources: sources.len(),
            pooled: Builds::of(
                flights
                    .iter()
                    .filter(|f| sources.contains(f.source.as_str())),
            ),
            rest: Builds::of(
                flights
                    .iter()
                    .filter(|f| !sources.contains(f.source.as_str())),
            ),
        };
        Ok(Self {
            flights: flights.len(),
            runs,
            finish_runs,
            stage_overrides_saying_weighed: flights
                .iter()
                .filter(|f| f.facts.widest == Widest::Stage && f.facts.says_weighed)
                .count(),
            stage_overrides_whole_rocket: flights
                .iter()
                .filter(|f| f.facts.widest == Widest::Stage && f.facts.whole_rocket)
                .count(),
            by_stage_override,
            without_by_override,
            by_most_moved,
            pool,
        })
    }

    /// Holds the aggregate to itself: its four runs, every partition summing to its set, the
    /// pool to the flights and to the split, and every published group large enough, inside a
    /// published parent ([`publishable`]).
    pub(crate) fn check(&self, compared: usize) -> Result<(), String> {
        let sum = |groups: &[Group]| groups.iter().map(|g| g.flights).sum::<usize>();
        let stage = self
            .by_stage_override
            .first()
            .map_or(0, |group| group.flights);
        let any_published = |groups: &[Group]| groups.iter().any(|g| g.errors.is_some());
        let small = |groups: &[Group]| {
            groups
                .iter()
                .any(|g| g.errors.is_some() && g.flights < BIN_FLOOR)
        };
        let (p, r) = (&self.pool.pooled, &self.pool.rest);
        let checks = [
            (
                self.flights == compared,
                "its flights aren't the flights compared",
            ),
            (self.runs.len() == RUNS.len(), "it hasn't four runs"),
            (
                sum(&self.by_stage_override) == self.flights,
                "the split by a stage's override doesn't add up",
            ),
            (
                self.flights.checked_sub(stage) == Some(sum(&self.without_by_override)),
                "the flights without a stage's override don't add up",
            ),
            (
                sum(&self.by_most_moved) == self.flights,
                "the split by the run that moves most doesn't add up",
            ),
            (
                self.pool.pooled.flights + self.pool.rest.flights == self.flights,
                "the pooled and other flights don't add up",
            ),
            (
                self.stage_overrides_saying_weighed <= stage
                    && self.stage_overrides_whole_rocket <= stage,
                "more stage overrides say they were weighed, or cover the rocket, than there are",
            ),
            (
                self.pool.sources == POOLED_SOURCES,
                "the pool hasn't two sources",
            ),
            (
                p.by_override.iter().sum::<usize>() == p.flights
                    && r.by_override.iter().sum::<usize>() == r.flights
                    && p.by_override[0] + r.by_override[0] == stage,
                "the pool's overrides don't add up to its flights or to the split",
            ),
            (
                !small(&self.by_stage_override)
                    && !small(&self.without_by_override)
                    && !small(&self.by_most_moved),
                "a published group has fewer flights than may be published",
            ),
            (
                !any_published(&self.without_by_override) || published(&self.by_stage_override),
                "a split of a held-back group is published",
            ),
            (
                self.finish_runs.len() == FINISHES.len()
                    && self.finish_runs.iter().all(|run| {
                        run.by_stage_override.len() == self.by_stage_override.len()
                            && run
                                .by_stage_override
                                .iter()
                                .zip(&self.by_stage_override)
                                .all(|(a, b)| {
                                    a.flights == b.flights
                                        && a.errors.is_some() == b.errors.is_some()
                                })
                    }),
                "the finish runs aren't two, or their split isn't the report's own",
            ),
        ];
        match checks.iter().find(|(holds, _)| !holds) {
            Some((_, why)) => Err(format!("the bias's sensitivity: {why}")),
            None => Ok(()),
        }
    }

    /// Its section of the collection's report.
    pub(crate) fn markdown(&self) -> String {
        let mut md = String::from(
            "\n## What the bias is sensitive to (issue #479)\n\nHPR Sim's apogees run high on \
             these flights. Two causes that could be that large are drag the component buildup \
             leaves out and an as-built mass above the design file's ([the research note on \
             the bias](../../docs/research/apogee-bias.md)). To size each on these rockets, \
             every flight compared is flown again with one input moved, each run once, the rest \
             as above: every stage's mass without its motors 5% higher, the zero-lift drag \
             coefficient 10% higher, and every motor's total impulse 3% lower (its thrust and \
             its propellant's mass both scaled, its burn time kept). These are sensitivity \
             runs, not a correction: no default of HPR Sim changes. The move is each flight's \
             apogee less its apogee as the report flies it, over that apogee; its rate is the \
             mean move per 1% more of the input. The last column is the change in the input \
             that would take the mean error of the report's own run to zero, on the straight \
             line through that run's mean error and this one's: a reach, not a fit. It is drawn \
             in the errors, which are per cent of the logged apogee, so it is not the mean \
             error over the rate, which is per cent of HPR Sim's.\n\n\
             | run | mean | mean absolute | the apogee's mean move | per 1% more of the input \
             | to take the mean to zero |\n|---|---:|---:|---:|---:|---:|\n",
        );
        for run in &self.runs {
            let _ = writeln!(
                md,
                "| {} | {:+.2}% | {:.2}% | {} | {} | {} |",
                run.name,
                run.errors.mean_percent,
                run.errors.mean_absolute_percent,
                run.mean_move_percent
                    .map_or(String::new(), |m| format!("{m:+.2}%")),
                run.per_percent()
                    .map_or(String::new(), |r| format!("{r:+.3}%")),
                run.to_zero_percent
                    .map_or(String::new(), |z| format!("{z:+.1}%")),
            );
        }
        md.push_str(&self.finish_markdown());
        let stage = self
            .by_stage_override
            .first()
            .map_or(0, |group| group.flights);
        let _ = write!(
            md,
            "\n### The bias by the design's mass override\n\nEach flight's design file is \
             sorted by its widest mass override, as `scripts/collection-mass-overrides.py` \
             reads it: a stage's that covers its parts (OpenRocket's guides advise one to match \
             a weighed rocket), another part's that covers the parts inside it, or parts' own \
             only. Of the {stage} flights with a stage's override, {} override every stage of \
             their design that way, the whole rocket's mass but its motors. A file doesn't \
             record whether such a mass was weighed or copied from a catalog or a drawing: of \
             the {stage}, {} say so in a comment on that stage or on the rocket (a word such as \
             \"weighed\"), and the other {} can't be classed either way. If an as-built mass \
             above the file's were the main cause of the bias, and these overrides weighed \
             masses, the flights with no such override would read higher than the others by \
             about the gap [the as-built mass note](../../docs/research/as-built-mass-growth.md) \
             expects; if the bias held on the flights with one, under-counted mass would not \
             be its main cause.\n\n",
            self.stage_overrides_whole_rocket,
            self.stage_overrides_saying_weighed,
            stage - self.stage_overrides_saying_weighed.min(stage),
        );
        md.push_str(&groups_table(
            "the design's widest mass override",
            &self.by_stage_override,
        ));
        md.push_str(&self.reading());
        md.push_str(
            "\nThe flights with no stage's override covering its parts, by their widest:\n\n",
        );
        md.push_str(&groups_table(
            "the design's widest mass override",
            &self.without_by_override,
        ));
        md.push_str(
            "\n### The bias by the input it is most sensitive to\n\nEach flight is put with the \
             input whose 1% moves its apogee furthest either way: its run's move over the \
             run's step, so that the steps' sizes don't decide.\n\n",
        );
        md.push_str(&groups_table(
            "the input it is most sensitive to",
            &self.by_most_moved,
        ));
        let (p, r) = (&self.pool.pooled, &self.pool.rest);
        let _ = write!(
            md,
            "\n### The two sources with the most early deployments\n\nMost of the flights \
             flagged as deploying before apogee come from two sources, teams or fliers ([the \
             research note on early deployments](../../docs/research/early-deployment-bias.md)). \
             Their flights are counted here pooled, never by source, beside the other flights \
             compared: by their design's widest mass override, and by how many outside parts \
             (nose, body tubes, transitions, fins, lugs and rail buttons) of their distinct \
             designs state no surface finish or fly regular paint, the finish OpenRocket and \
             HPR Sim give a part that states none.\n\n| | the {} sources pooled | the other \
             flights |\n|---|---:|---:|\n",
            self.pool.sources
        );
        let rows: [(&str, usize, usize); 9] = [
            ("flights", p.flights, r.flights),
            ("of those, flagged early", p.early, r.early),
            ("distinct designs", p.designs, r.designs),
            (
                "flights whose widest override is a stage's, covering its parts",
                p.by_override[0],
                r.by_override[0],
            ),
            (
                "an assembly's, covering its parts",
                p.by_override[1],
                r.by_override[1],
            ),
            (
                "parts' only (or a stage's not covering its parts)",
                p.by_override[2],
                r.by_override[2],
            ),
            ("none", p.by_override[3], r.by_override[3]),
            (
                "outside parts of the distinct designs",
                p.outside_parts,
                r.outside_parts,
            ),
            (
                "of those, stating no finish",
                p.unstated_finish,
                r.unstated_finish,
            ),
        ];
        for (name, pooled, rest) in rows {
            let _ = writeln!(md, "| {name} | {pooled} | {rest} |");
        }
        let share = |b: &Builds| {
            if b.outside_parts == 0 {
                format!("{}", b.regular_paint)
            } else {
                format!(
                    "{} ({:.0}%)",
                    b.regular_paint,
                    100.0 * b.regular_paint as f64 / b.outside_parts as f64
                )
            }
        };
        let _ = writeln!(
            md,
            "| of those, flying regular paint (no finish, `normal`, or a word HPR Sim's reader \
             doesn't know) | {} | {} |\n\nOpenRocket flies regular paint, 60 µm, on a part \
             that states no finish or a word it doesn't know, as HPR Sim's reader does \
             (`validation/oracles/openrocket/finish.py`). A file doesn't say whether a part's \
             `normal` was chosen.",
            share(p),
            share(r)
        );
        md
    }

    /// What the split by a stage's override shows, in words from its own numbers: which way the
    /// bias differs between the groups, what that would say were the overrides weighed masses,
    /// how many files say they are, and how many of the flights the two pooled sources fly.
    fn reading(&self) -> String {
        let [with, without] = [0, 1].map(|i| self.by_stage_override.get(i));
        let (Some(with), Some(without)) = (with, without) else {
            return String::new();
        };
        let mut md = String::new();
        if let (Some(w), Some(o)) = (with.errors, without.errors) {
            let holds = w.mean_percent > 0.0 && w.mean_percent >= o.mean_percent;
            let weighed = self.stage_overrides_saying_weighed;
            let _ = write!(
                md,
                "\nThe flights with a stage's override read {:+.2}% on average and those \
                 without {:+.2}%. Were the overrides weighed masses, {}. {}",
                w.mean_percent,
                o.mean_percent,
                if holds {
                    "the bias holding where a stage's mass is overridden, and no smaller there, \
                     would rule out under-counted mass as its main cause"
                } else {
                    "the bias being smaller where a stage's mass is overridden would point to \
                     under-counted mass"
                },
                if weighed == with.flights {
                    format!("Every one of the {weighed} files says so.")
                } else {
                    format!(
                        "But {weighed} of the {} files say so, so the split can't settle it \
                         alone.",
                        with.flights
                    )
                }
            );
        }
        let pooled = self.pool.pooled.by_override[Widest::Stage as usize];
        if pooled > 0 {
            let _ = write!(
                md,
                " And {pooled} of the {} flights with a stage's override come from the two \
                 sources pooled below, whose high errors [the research note on early \
                 deployments](../../docs/research/early-deployment-bias.md) traces to their \
                 rockets rather than their charges, so the split can't tell the override from \
                 the source either.",
                with.flights
            );
        }
        md.push('\n');
        md
    }
}

impl BiasSensitivity {
    /// The finish runs' subsection (issue #585).
    fn finish_markdown(&self) -> String {
        let (p, r) = (&self.pool.pooled, &self.pool.rest);
        let mut md = format!(
            "\n### One smooth finish on every part (issue #585)\n\nOf the {} outside parts of \
             the distinct designs these flights fly, {} carry OpenRocket's regular paint, 60 µm, \
             which the `.ork` reader also gives a part that states no finish, and {} its \
             polished finish, which the reader flies at 2 µm. Automotive-type paint, gel coat and \
             sanded fiberglass measured in published work convert to about 0.1 to 14 µm of \
             sand-grain roughness at 2 to 6 times their Ra; coarse marine coatings and sanded wood \
             read higher ([the research note on hobby \
             finishes](../../docs/research/hobby-finish-roughness.md)). To size what \
             a truer finish would do, every flight compared is flown twice more with every part \
             at one finish, each run once, the rest as above: Hoerner's optimum paint-sprayed \
             surface, 5 µm, and a polished one, 0.5 µm (Barrowman 1967 Table 4-1). The 5 µm run \
             makes the parts at 2 µm rougher. A finish changes the skin friction alone. These are \
             sensitivity runs, not a correction: no default of HPR Sim changes, and no flight's \
             own finish is known to be 5 or 0.5 µm.\n\n\
             | run | mean | mean absolute | the apogee's mean move |\n|---|---:|---:|---:|\n",
            p.outside_parts + r.outside_parts,
            p.regular_paint + r.regular_paint,
            p.polished + r.polished,
        );
        if let Some(own) = self.runs.first() {
            let _ = writeln!(
                md,
                "| {} | {:+.2}% | {:.2}% |  |",
                own.name, own.errors.mean_percent, own.errors.mean_absolute_percent
            );
        }
        for run in &self.finish_runs {
            let _ = writeln!(
                md,
                "| {} | {:+.2}% | {:.2}% | {:+.2}% |",
                run.name,
                run.errors.mean_percent,
                run.errors.mean_absolute_percent,
                run.mean_move_percent
            );
        }
        md.push_str(
            "\nEach run's errors split by the design's widest mass override, as the next \
             subsection splits the report's own:\n\n",
        );
        let mut columns = String::from("| the design's widest mass override | flights |");
        let mut rule = String::from("|---|---:|");
        for name in std::iter::once("as the report flies it")
            .chain(self.finish_runs.iter().map(|run| run.name.as_str()))
        {
            let _ = write!(columns, " {name}, mean |");
            rule.push_str("---:|");
        }
        let _ = writeln!(md, "{columns}\n{rule}");
        for (i, group) in self.by_stage_override.iter().enumerate() {
            let mut row = format!("| {} | {} |", group.name, group.flights);
            for errors in std::iter::once(group.errors).chain(
                self.finish_runs
                    .iter()
                    .map(|run| run.by_stage_override.get(i).and_then(|g| g.errors)),
            ) {
                match errors {
                    Some(e) => {
                        let _ = write!(row, " {:+.2}% |", e.mean_percent);
                    }
                    None => row.push_str(" held back |"),
                }
            }
            let _ = writeln!(md, "{row}");
        }
        md
    }
}

/// A table of `groups`: each one's count, and its errors or why they're not given.
fn groups_table(what: &str, groups: &[Group]) -> String {
    let mut md = format!("| {what} | flights | mean | mean absolute |\n|---|---:|---:|---:|\n");
    for group in groups {
        let (mean, absolute) = match (&group.errors, group.flights) {
            (Some(e), _) => (
                format!("{:+.2}%", e.mean_percent),
                format!("{:.2}%", e.mean_absolute_percent),
            ),
            (None, 0) => (String::new(), String::new()),
            (None, _) => ("held back".to_owned(), "held back".to_owned()),
        };
        let _ = writeln!(
            md,
            "| {} | {} | {mean} | {absolute} |",
            group.name, group.flights
        );
    }
    if groups.iter().any(|g| g.errors.is_none() && g.flights > 0) {
        let _ = writeln!(
            md,
            "\nThis split's errors are held back, its counts given: a group of fewer than {} \
             flights, in it or in the split it divides, would give those flights' errors nearly \
             alone, or let them follow from the other groups' by subtraction.",
            BIN_FLOOR
        );
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(stage: &str) -> DesignFacts {
        let text = format!(
            "<openrocket version=\"1.9\" creator=\"test\"><rocket><subcomponents>{stage}\
             </subcomponents></rocket></openrocket>"
        );
        let document = hpr_io::ork::Document::parse(&text).unwrap().value;
        facts(&document.root).unwrap()
    }

    /// The rules of `scripts/collection-mass-overrides.py`'s own check, case for case.
    #[test]
    fn the_widest_override_is_read_as_the_script_reads_it() {
        let mass = "<overridemass>1</overridemass>";
        let each_true = "<overridesubcomponentsmass>true</overridesubcomponentsmass>";
        let each_false = "<overridesubcomponentsmass>false</overridesubcomponentsmass>";
        let all_true = "<overridesubcomponents>true</overridesubcomponents>";
        let cases = [
            (format!("<stage>{mass}{each_true}</stage>"), Widest::Stage),
            (format!("<stage>{mass}{all_true}</stage>"), Widest::Stage),
            (
                format!("<stage>{mass}{all_true}{each_false}</stage>"),
                Widest::Parts,
            ),
            (
                format!("<stage>{mass}{each_false}{all_true}</stage>"),
                Widest::Stage,
            ),
            (
                format!("<stage><bodytube>{mass}{all_true}</bodytube></stage>"),
                Widest::Assembly,
            ),
            (
                format!("<stage><bodytube>{mass}</bodytube></stage>"),
                Widest::Parts,
            ),
            ("<stage><bodytube/></stage>".to_owned(), Widest::Nothing),
            (
                format!(
                    "<stage><bodytube>{mass}</bodytube></stage><stage>{mass}{each_true}</stage>"
                ),
                Widest::Stage,
            ),
        ];
        for (stage, widest) in cases {
            assert_eq!(read(&stage).widest, widest, "{stage}");
        }
    }

    #[test]
    fn outside_parts_and_their_unstated_finishes_are_counted() {
        let facts = read(
            "<stage><nosecone><finish>smooth</finish></nosecone><bodytube><subcomponents>\
             <trapezoidfinset/><innertube/><railbutton><finish>normal</finish></railbutton>\
             </subcomponents></bodytube></stage>",
        );
        // The fin set and the body tube state none; the rail button is at the default word.
        assert_eq!(
            (
                facts.outside_parts,
                facts.unstated_finish,
                facts.regular_paint
            ),
            (4, 2, 3)
        );
    }

    #[test]
    fn only_a_comment_on_an_overriding_stage_or_the_rocket_says_weighed() {
        let mass = "<overridemass>1</overridemass><overridesubcomponentsmass>true\
                    </overridesubcomponentsmass>";
        let said = read(&format!(
            "<stage>{mass}<comment>Weighed at the field</comment></stage>"
        ));
        assert!(said.says_weighed);
        let elsewhere = read(&format!(
            "<stage>{mass}<bodytube><comment>weighed</comment></bodytube></stage>"
        ));
        assert!(!elsewhere.says_weighed);
        let silent = read(&format!("<stage>{mass}<comment>kit</comment></stage>"));
        assert!(!silent.says_weighed);
        // A weight isn't a weighing: "weight from the kit's catalog" is the figure, not a scale.
        let weight = read(&format!(
            "<stage>{mass}<comment>Weight from the kit's catalog</comment></stage>"
        ));
        assert!(!weight.says_weighed);
        let weigh_in = read(&format!(
            "<stage>{mass}<comment>Mass at weigh-in</comment></stage>"
        ));
        assert!(weigh_in.says_weighed);
    }

    #[test]
    fn the_whole_rocket_is_every_stage_on_the_axis_overridden_over_its_parts() {
        let mass = "<overridemass>1</overridemass><overridesubcomponentsmass>true\
                    </overridesubcomponentsmass>";
        assert!(read(&format!("<stage>{mass}</stage>")).whole_rocket);
        assert!(read(&format!("<stage>{mass}</stage><stage>{mass}</stage>")).whole_rocket);
        let one_of_two = read(&format!("<stage>{mass}</stage><stage><bodytube/></stage>"));
        assert_eq!(one_of_two.widest, Widest::Stage);
        assert!(!one_of_two.whole_rocket);
        let not_covering = read("<stage><overridemass>1</overridemass></stage>");
        assert!(!not_covering.whole_rocket);
        assert!(!read("<stage><bodytube/></stage>").whole_rocket);
    }

    #[test]
    fn a_word_the_reader_does_not_know_flies_regular_paint() {
        let facts = read(
            "<stage><nosecone><finish>optimum</finish></nosecone><bodytube><finish>polished\
             </finish></bodytube></stage>",
        );
        assert_eq!((facts.outside_parts, facts.regular_paint), (2, 1));
    }

    fn flight(source: &str, early: bool, widest: Widest, error_percent: f64) -> CollectionFlight {
        let logged_m = 1000.0;
        let as_flown_m = logged_m * (1.0 + error_percent / 100.0);
        CollectionFlight {
            design: format!("{source}-{widest:?}"),
            facts: DesignFacts {
                widest,
                says_weighed: false,
                whole_rocket: widest == Widest::Stage,
                outside_parts: 10,
                unstated_finish: 3,
                regular_paint: 5,
                polished: 1,
            },
            source: source.to_owned(),
            early,
            logged_m,
            as_flown_m,
            heavier_m: as_flown_m * 0.98,
            draggier_m: as_flown_m * 0.95,
            weaker_m: as_flown_m * 0.96,
            smoother_m: [as_flown_m * 1.03, as_flown_m * 1.05],
        }
    }

    fn collection() -> Vec<CollectionFlight> {
        let mut flights = Vec::new();
        for i in 0..6 {
            flights.push(flight("a", true, Widest::Stage, 10.0 + f64::from(i)));
            flights.push(flight("b", i < 4, Widest::Parts, 2.0));
            flights.push(flight("c", i < 2, Widest::Assembly, -4.0));
        }
        flights
    }

    #[test]
    fn the_runs_give_their_errors_moves_and_rates() {
        let aggregate = BiasSensitivity::of(&collection()).unwrap();
        aggregate.check(18).unwrap();
        assert_eq!(aggregate.runs[0].mean_move_percent, None);
        let mass = &aggregate.runs[1];
        assert!((mass.mean_move_percent.unwrap() + 2.0).abs() < 1e-9);
        assert!((mass.per_percent().unwrap() + 0.4).abs() < 1e-9);
        let impulse = &aggregate.runs[3];
        assert!((impulse.per_percent().unwrap() - 4.0 / 3.0).abs() < 1e-3);
        // The collection's mean error is (12.5 + 2 − 4) / 3 = +3.5%. Every apogee times 0.98
        // gives a mean error of 0.98 × 103.5 − 100 = +1.43%, so the line through (0, 3.5) and
        // (5, 1.43) reaches zero at 5 × 3.5 / 2.07 = 8.4541% more mass; times 0.96 gives
        // −0.64%, so the impulse line reaches zero at −3 × 3.5 / 4.14 = −2.5362%. The rate in
        // the apogee's own terms, −0.4 per 1%, would give 8.75%: the error moves faster.
        let own = aggregate.runs[0].errors.mean_percent;
        assert!((own - 3.5).abs() < 1e-9);
        assert!((mass.errors.mean_percent - 1.43).abs() < 1e-9);
        assert!((mass.to_zero_percent.unwrap() - 8.4541).abs() < 1e-9);
        assert!((impulse.to_zero_percent.unwrap() + 2.5362).abs() < 1e-9);
        assert_eq!(aggregate.runs[0].to_zero_percent, None);
        // Per 1% of its input, every flight here moves most with the impulse: 4/3 against 0.4
        // for mass and 0.5 for drag.
        assert_eq!(aggregate.by_most_moved[2].flights, 18);
    }

    /// The finish runs (issue #585), worked by hand on the test collection. Its flights read
    /// 10 to 15% high with a stage's override (mean 12.5%), 2% high with parts' overrides and 4%
    /// low with an assembly's, six of each; every apogee rises 3% at 5 µm and 5% at 0.5 µm.
    #[test]
    fn the_finish_runs_give_their_errors_moves_and_split() {
        let aggregate = BiasSensitivity::of(&collection()).unwrap();
        aggregate.check(18).unwrap();
        let group = |name: &str, flights, mean, absolute| Group {
            name: name.to_owned(),
            flights,
            errors: Some(Errors {
                mean_absolute_percent: absolute,
                mean_percent: mean,
            }),
        };
        let (stage, rest) = (
            "a stage's override, covering its parts",
            "no stage's override covering its parts",
        );
        // At 5 µm: 1.03 × 112.5 − 100 = 15.875 with a stage's override; 1.03 × 102 − 100 = 5.06
        // and 1.03 × 96 − 100 = −1.12 without, mean 1.97 and absolute (5.06 + 1.12) / 2 = 3.09.
        // The whole: mean 1.03 × 103.5 − 100 = 6.605, absolute (15.875 + 5.06 + 1.12) / 3 =
        // 7.3517.
        let paint = FinishRun {
            name: FINISHES[0].0.to_owned(),
            roughness_um: 5.0,
            errors: Errors {
                mean_absolute_percent: 7.3517,
                mean_percent: 6.605,
            },
            mean_move_percent: 3.0,
            by_stage_override: vec![group(stage, 6, 15.875, 15.875), group(rest, 12, 1.97, 3.09)],
        };
        // At 0.5 µm every error is positive: 18.125, 7.1 and 0.8, mean and absolute 8.675;
        // without a stage's override (7.1 + 0.8) / 2 = 3.95.
        let polished = FinishRun {
            name: FINISHES[1].0.to_owned(),
            roughness_um: 0.5,
            errors: Errors {
                mean_absolute_percent: 8.675,
                mean_percent: 8.675,
            },
            mean_move_percent: 5.0,
            by_stage_override: vec![group(stage, 6, 18.125, 18.125), group(rest, 12, 3.95, 3.95)],
        };
        let close = |a: &FinishRun, b: &FinishRun| {
            let near = |x: f64, y: f64| (x - y).abs() < 1e-9;
            a.name == b.name
                && near(a.roughness_um, b.roughness_um)
                && near(a.errors.mean_percent, b.errors.mean_percent)
                && near(
                    a.errors.mean_absolute_percent,
                    b.errors.mean_absolute_percent,
                )
                && near(a.mean_move_percent, b.mean_move_percent)
                && a.by_stage_override.len() == b.by_stage_override.len()
                && a.by_stage_override
                    .iter()
                    .zip(&b.by_stage_override)
                    .all(|(g, h)| {
                        let (e, f) = (g.errors.unwrap(), h.errors.unwrap());
                        g.name == h.name
                            && g.flights == h.flights
                            && near(e.mean_percent, f.mean_percent)
                            && near(e.mean_absolute_percent, f.mean_absolute_percent)
                    })
        };
        assert_eq!(aggregate.finish_runs.len(), 2);
        assert!(
            close(&aggregate.finish_runs[0], &paint),
            "{:#?}",
            aggregate.finish_runs[0]
        );
        assert!(
            close(&aggregate.finish_runs[1], &polished),
            "{:#?}",
            aggregate.finish_runs[1]
        );
        let md = aggregate.markdown();
        assert!(
            md.contains(
                "| every part at 5 µm, an optimum paint-sprayed surface | +6.61% | 7.35% | +3.00% |"
            ),
            "{md}"
        );
        assert!(
            md.contains(
                "| a stage's override, covering its parts | 6 | +12.50% | +15.88% | +18.12% |"
            ),
            "{md}"
        );
        // The check refuses a finish run whose split isn't the report's own, or a run missing.
        let mut split = aggregate.clone();
        split.finish_runs[1].by_stage_override[0].flights += 1;
        assert!(split.check(18).unwrap_err().contains("finish runs"));
        let mut held = aggregate.clone();
        held.finish_runs[0].by_stage_override[1].errors = None;
        assert!(held.check(18).unwrap_err().contains("finish runs"));
        let mut missing = aggregate;
        missing.finish_runs.pop();
        assert!(missing.check(18).unwrap_err().contains("finish runs"));
    }

    #[test]
    fn each_flight_goes_with_the_input_whose_one_percent_moves_it_most() {
        let mut flights = collection();
        // A heavier flight's apogee falls 10% for 5% more mass, 2 per 1%; a draggier one's 30%
        // for 10% more drag, 3 per 1%: each beats the impulse's 4/3.
        for f in flights.iter_mut().take(5) {
            f.heavier_m = f.as_flown_m * 0.90;
        }
        for f in flights.iter_mut().skip(5).take(6) {
            f.draggier_m = f.as_flown_m * 0.70;
        }
        let aggregate = BiasSensitivity::of(&flights).unwrap();
        aggregate.check(18).unwrap();
        let counts: Vec<usize> = aggregate.by_most_moved.iter().map(|g| g.flights).collect();
        assert_eq!(counts, [5, 6, 7]);
        // Five in a group is enough to publish its errors.
        assert!(aggregate.by_most_moved.iter().all(|g| g.errors.is_some()));
    }

    #[test]
    fn the_split_publishes_groups_together_or_holds_them_back_together() {
        let aggregate = BiasSensitivity::of(&collection()).unwrap();
        let stage = &aggregate.by_stage_override;
        assert_eq!((stage[0].flights, stage[1].flights), (6, 12));
        assert!((stage[0].errors.unwrap().mean_percent - 12.5).abs() < 1e-9);
        assert!((stage[1].errors.unwrap().mean_percent + 1.0).abs() < 1e-9);
        assert!(
            aggregate
                .without_by_override
                .iter()
                .all(|g| g.errors.is_some())
        );
        assert!(!aggregate.markdown().contains("held back"));
        // Four flights with an assembly's override hold back both groups without a stage's,
        // and leave the split by a stage's override, whose groups are large enough, published.
        let mut few = collection();
        let mut dropped = 0;
        few.retain(|f| {
            let drop = f.facts.widest == Widest::Assembly && !f.early && dropped < 2;
            dropped += usize::from(drop);
            !drop
        });
        let held = BiasSensitivity::of(&few).unwrap();
        held.check(16).unwrap();
        let without = &held.without_by_override;
        assert_eq!((without[0].flights, without[1].flights), (4, 6));
        assert!(without.iter().all(|g| g.errors.is_none()));
        assert!(held.by_stage_override.iter().all(|g| g.errors.is_some()));
        assert!(held.markdown().contains("held back"));
    }

    #[test]
    fn a_split_of_a_held_back_group_is_held_back_too() {
        // 3 with a stage's override hold back the split by it; the 6 and 51 without would each
        // be large enough, but with the whole set's errors published, theirs would give the
        // 3's by subtraction.
        let mut flights = Vec::new();
        for i in 0..60 {
            let (source, widest) = match i {
                0..3 => ("a", Widest::Stage),
                3..9 => ("b", Widest::Assembly),
                _ => ("c", Widest::Parts),
            };
            flights.push(flight(source, i < 13, widest, f64::from(i % 7)));
        }
        let aggregate = BiasSensitivity::of(&flights).unwrap();
        aggregate.check(60).unwrap();
        let counts = |groups: &[Group]| groups.iter().map(|g| g.flights).collect::<Vec<_>>();
        assert_eq!(counts(&aggregate.by_stage_override), [3, 57]);
        assert_eq!(counts(&aggregate.without_by_override), [6, 51]);
        assert!(
            aggregate
                .by_stage_override
                .iter()
                .all(|g| g.errors.is_none())
        );
        assert!(
            aggregate
                .without_by_override
                .iter()
                .all(|g| g.errors.is_none())
        );
        // The check refuses the split published anyway.
        let mut leaky = aggregate.clone();
        leaky.without_by_override[0].errors = Some(Errors {
            mean_absolute_percent: 1.0,
            mean_percent: 1.0,
        });
        assert!(leaky.check(60).unwrap_err().contains("held-back"));
        // And a group of fewer than five published.
        let mut small = aggregate;
        small.by_stage_override[0].errors = small.by_stage_override[1].errors.or(Some(Errors {
            mean_absolute_percent: 1.0,
            mean_percent: 1.0,
        }));
        assert!(small.check(60).unwrap_err().contains("fewer flights"));
    }

    #[test]
    fn the_pool_takes_the_two_sources_with_most_early_flights_and_refuses_a_tie() {
        let aggregate = BiasSensitivity::of(&collection()).unwrap();
        let pool = &aggregate.pool;
        assert_eq!((pool.pooled.flights, pool.pooled.early), (12, 10));
        assert_eq!((pool.rest.flights, pool.rest.early), (6, 2));
        assert_eq!(pool.pooled.by_override, [6, 0, 6, 0]);
        assert_eq!(pool.rest.by_override, [0, 6, 0, 0]);
        // Each source flies one design here: its parts are counted once, not per flight.
        assert_eq!((pool.pooled.designs, pool.pooled.outside_parts), (2, 20));
        assert_eq!(
            (pool.pooled.unstated_finish, pool.pooled.regular_paint),
            (6, 10)
        );
        let mut tied = collection();
        tied.push(flight("c", true, Widest::Assembly, -4.0));
        tied.push(flight("c", true, Widest::Assembly, -4.0));
        assert!(BiasSensitivity::of(&tied).unwrap_err().contains("tie"));
    }
}
