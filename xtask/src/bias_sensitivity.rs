//! What the private collection's apogee bias is sensitive to, and how it splits by the design
//! file's mass override (issue #479; the causes it tests are in `docs/research/apogee-bias.md`,
//! and ADR-428 moved the issue up).
//!
//! - **The runs.** `cargo xtask fixture-flights` flies each flight it compares with its log
//!   three more times, each with one input moved and the rest as the report flies it: every
//!   stage's mass without its motors times [`DRY_MASS_SCALE`], the zero-lift drag coefficient
//!   times [`DRAG_SCALE`], and every motor's total impulse times [`IMPULSE_SCALE`]. Each run is
//!   flown once. They are sensitivity runs, not a correction: no default of HPR Sim changes.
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
    /// weighing: the only place a file could say that its mass was weighed.
    pub says_weighed: bool,
    /// The parts that take a surface finish ([`OUTSIDE_TAGS`]).
    pub outside_parts: usize,
    /// Of those, the ones that state none: OpenRocket then flies regular paint.
    pub unstated_finish: usize,
    /// Of those, the ones that fly regular paint, OpenRocket's default: no finish stated, or
    /// `normal`, the word OpenRocket writes for a part whose finish was never changed. A file
    /// doesn't say which of these a builder chose.
    pub regular_paint: usize,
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

/// Whether `element`'s own `<comment>` mentions weighing.
fn mentions_weighing(element: &Element) -> bool {
    element
        .child("comment")
        .is_some_and(|comment| comment.text().to_lowercase().contains("weigh"))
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
    let mut facts = DesignFacts {
        widest: Widest::Nothing,
        says_weighed: mentions_weighing(rocket),
        outside_parts: 0,
        unstated_finish: 0,
        regular_paint: 0,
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
            facts.regular_paint += usize::from(finish.as_deref().is_none_or(|f| f == "normal"));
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
}

impl Run {
    /// The mean move per 1% of the moved input, signed: the collection's own elasticity.
    pub fn per_percent(&self) -> Option<f64> {
        self.mean_move_percent
            .map(|moved| moved / (100.0 * (self.scale - 1.0)))
    }

    /// The change in the moved input, per cent, that would take `mean_percent`, the report's
    /// own mean error, to zero were the apogee's mean move linear in it at this run's rate.
    pub fn to_zero_percent(&self, mean_percent: f64) -> Option<f64> {
        self.per_percent()
            .filter(|rate| *rate != 0.0)
            .map(|rate| -mean_percent / rate)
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
    /// Of the flights with a stage's override covering its parts, how many say in a comment on
    /// that stage or on the rocket that a mass was weighed; the rest can't be told apart from a
    /// catalog or drawn figure.
    pub stage_overrides_saying_weighed: usize,
    /// The flights with a stage's override covering its parts, and those without.
    pub by_stage_override: Vec<Group>,
    /// Those without, by an assembly's override and by parts' only or none.
    pub without_by_override: Vec<Group>,
    /// The flights by the run that moves their apogee most.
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
/// together or held back together ([`publishable`]).
fn partition(
    flights: &[&CollectionFlight],
    names: &[&str],
    of: impl Fn(&CollectionFlight) -> usize,
) -> Vec<Group> {
    let mut members: Vec<Vec<f64>> = vec![Vec::new(); names.len()];
    for flight in flights {
        members[of(flight)].push(flight.error_percent(flight.as_flown_m));
    }
    let counts: Vec<usize> = members.iter().map(Vec::len).collect();
    let published = publishable(&counts);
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
            .any(|v| !(v.is_finite() && *v > 0.0))
            {
                return Err("a collection flight's apogee is not a positive number".to_owned());
            }
        }
        let n = flights.len() as f64;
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
                Ok(Run {
                    name: (*name).to_owned(),
                    scale: *scale,
                    errors: rounded(Errors::of(&errors).ok_or("no errors")?),
                    mean_move_percent: (i > 0).then(|| round(moves / n)),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let every: Vec<&CollectionFlight> = flights.iter().collect();
        let by_stage_override = partition(
            &every,
            &[
                "a stage's override, covering its parts",
                "no stage's override covering its parts",
            ],
            |f| usize::from(f.facts.widest != Widest::Stage),
        );
        let without: Vec<&CollectionFlight> = flights
            .iter()
            .filter(|f| f.facts.widest != Widest::Stage)
            .collect();
        let without_by_override = partition(
            &without,
            &[
                "an assembly's override, covering its parts",
                "parts' overrides only, or none",
            ],
            |f| usize::from(f.facts.widest != Widest::Assembly),
        );
        let by_most_moved = partition(
            &every,
            &RUNS[1..].iter().map(|(name, _)| *name).collect::<Vec<_>>(),
            |f| {
                let moved = f.moved_m().map(|m| (m - f.as_flown_m).abs());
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
            stage_overrides_saying_weighed: flights
                .iter()
                .filter(|f| f.facts.widest == Widest::Stage && f.facts.says_weighed)
                .count(),
            by_stage_override,
            without_by_override,
            by_most_moved,
            pool,
        })
    }

    /// Holds the aggregate to itself: every partition sums to its set, each run's count to the
    /// flights, and the pool to the flights.
    pub(crate) fn check(&self, compared: usize) -> Result<(), String> {
        let sum = |groups: &[Group]| groups.iter().map(|g| g.flights).sum::<usize>();
        let stage = self
            .by_stage_override
            .first()
            .map_or(0, |group| group.flights);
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
                sum(&self.without_by_override) == self.flights - stage,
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
                self.stage_overrides_saying_weighed <= stage,
                "more stage overrides say they were weighed than there are",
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
             these flights. Two causes large enough to explain it are drag the component \
             buildup leaves out and an as-built mass above the design file's ([the research \
             note on the bias](../../docs/research/apogee-bias.md)). To size each on these \
             rockets, every flight compared is flown again with one input moved, each run \
             once, the rest as above: every stage's mass without its motors 5% higher, the \
             zero-lift drag coefficient 10% higher, and every motor's total impulse 3% lower \
             (its thrust and its propellant's mass both scaled, at its rated burn time). These \
             are sensitivity runs, not a correction: no default of HPR Sim changes. The move \
             is each flight's apogee less its apogee as the report flies it, over that apogee; \
             its rate is the mean move per 1% more of the input; and the last column is the \
             change in the input that would take the mean error of the report's own run to \
             zero, were the move linear in it at that rate: a straight-line reach, not a \
             fit.\n\n\
             | run | mean | mean absolute | the apogee's mean move | per 1% more of the input \
             | to take the mean to zero |\n|---|---:|---:|---:|---:|---:|\n",
        );
        let own = self.runs.first().map_or(0.0, |run| run.errors.mean_percent);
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
                run.to_zero_percent(own)
                    .map_or(String::new(), |z| format!("{z:+.1}%")),
            );
        }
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
             only. A file doesn't record whether a stage's mass was weighed or copied from a \
             catalog or a drawing: of the {stage} flights with such an override, {} say in a \
             comment on that stage or on the rocket that a mass was weighed, so the group holds \
             both kinds. If an as-built mass above the file's were the main cause of the bias, \
             the flights with no such override would read higher than the others by about the \
             gap [the as-built mass note](../../docs/research/as-built-mass-growth.md) expects; \
             if the bias holds on the flights with one, under-counted mass is not its main \
             cause.\n\n",
            self.stage_overrides_saying_weighed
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
            "\n### The bias by the run that moves the apogee most\n\nEach flight is put with the \
             run above that moves its apogee furthest either way.\n\n",
        );
        md.push_str(&groups_table(
            "the run that moves it most",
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
            ("parts' only", p.by_override[2], r.by_override[2]),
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
            "| of those, flying regular paint, OpenRocket's default (no finish, or `normal`) | \
             {} | {} |\n\nOpenRocket writes a finish for every outside part it saves, `normal` \
             where none was chosen, so a file can't tell a chosen regular paint from one left \
             at the default.",
            share(p),
            share(r)
        );
        md
    }

    /// What the split by a stage's override shows, in words from its own numbers: whether the
    /// bias holds on the flights with one, and how many of those the two pooled sources fly.
    fn reading(&self) -> String {
        let [with, without] = [0, 1].map(|i| self.by_stage_override.get(i));
        let (Some(with), Some(without)) = (with, without) else {
            return String::new();
        };
        let pooled = self.pool.pooled.by_override[Widest::Stage as usize];
        let mut md = String::new();
        if let (Some(w), Some(o)) = (with.errors, without.errors) {
            let holds = w.mean_percent > 0.0 && w.mean_percent >= o.mean_percent;
            let _ = write!(
                md,
                "\nThe flights with a stage's override read {:+.2}% on average and those \
                 without {:+.2}%: {}",
                w.mean_percent,
                o.mean_percent,
                if holds {
                    "the bias holds where a stage's mass is overridden, and is no smaller \
                     there, so by this test under-counted mass is not its main cause, though \
                     no file says its override was weighed."
                } else {
                    "the bias is smaller where a stage's mass is overridden, as under-counted \
                     mass would make it, though no file says its override was weighed."
                }
            );
        }
        let _ = writeln!(
            md,
            " Of the {} flights with a stage's override, {pooled} come from the two sources \
             pooled below, whose high errors [the research note on early \
             deployments](../../docs/research/early-deployment-bias.md) traces to their rockets \
             rather than their charges, so this split can't tell the override from the source.",
            with.flights
        );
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
            "\nA group of one to {} flights would give those flights' errors nearly alone, and \
             the others' would then follow by subtraction, so this split's errors are held \
             back; its counts stand.",
            BIN_FLOOR - 1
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
    }

    fn flight(source: &str, early: bool, widest: Widest, error_percent: f64) -> CollectionFlight {
        let logged_m = 1000.0;
        let as_flown_m = logged_m * (1.0 + error_percent / 100.0);
        CollectionFlight {
            design: format!("{source}-{widest:?}"),
            facts: DesignFacts {
                widest,
                says_weighed: false,
                outside_parts: 10,
                unstated_finish: 3,
                regular_paint: 5,
            },
            source: source.to_owned(),
            early,
            logged_m,
            as_flown_m,
            heavier_m: as_flown_m * 0.98,
            draggier_m: as_flown_m * 0.95,
            weaker_m: as_flown_m * 0.96,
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
        // The collection's mean here is (12.5 + 2 − 4) / 3 = +3.5%: 8.75% more mass would take
        // it to zero at −0.4 per 1%, as would 2.625% less impulse at +4/3.
        let own = aggregate.runs[0].errors.mean_percent;
        assert!((own - 3.5).abs() < 1e-9);
        assert!((mass.to_zero_percent(own).unwrap() - 8.75).abs() < 1e-6);
        assert!((impulse.to_zero_percent(own).unwrap() + 2.625).abs() < 1e-3);
        assert_eq!(aggregate.runs[0].to_zero_percent(own), None);
        // Everyone's drag run moves most.
        assert_eq!(aggregate.by_most_moved[1].flights, 18);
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
