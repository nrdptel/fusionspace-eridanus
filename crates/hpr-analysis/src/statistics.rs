//! Summaries of a sample of numbers: the spread of a Monte Carlo run's apogees, say.
//!
//! A [`Distribution`] keeps every value, sorted, and the number of samples that were tried, so a
//! sample that failed or never gave a value (a flight with no apogee) is counted, not dropped:
//! its share is [`Distribution::missing`] of [`Distribution::attempted`], and a probability is
//! reported as the bounds those unknowns allow ([`Distribution::share_at_least`]).
//!
//! - **Mean and standard deviation** are taken on the values shifted by the smallest one, the
//!   standard deviation by the two-pass formula with `n − 1` (T. F. Chan, G. H. Golub and R. J.
//!   LeVeque, "Algorithms for computing the sample variance: analysis and recommendations", *The
//!   American Statistician* 37(3), 242–247, 1983, <https://doi.org/10.2307/2683386>). Shifting
//!   by a value of the sample keeps the sums small, and makes a sample of equal values give that
//!   value and a deviation of exactly zero.
//! - **Quantiles** are Hyndman and Fan's definition 7, linear between order statistics, the
//!   default of R and NumPy: with the values sorted `x₀ ≤ … ≤ xₙ₋₁` and `h = (n − 1) p`,
//!   `Q(p) = x⌊h⌋ + (h − ⌊h⌋)(x⌊h⌋₊₁ − x⌊h⌋)` (R. J. Hyndman and Y. Fan, "Sample quantiles in
//!   statistical packages", *The American Statistician* 50(4), 361–365, 1996,
//!   <https://doi.org/10.2307/2684934>).
//! - **Quantiles counting the missing runs** ([`Distribution::quantile_counting_missing`]) take
//!   the same definition over every run tried, `h = (N − 1) p` with `N` the runs tried, each run
//!   with no value placed past one end of the values (as `+∞` above the largest, or `−∞` below
//!   the smallest). That is the worst case the missing runs allow: if they all lie beyond that
//!   end, the quantile of every run tried is this one. Where the interpolation puts weight on a
//!   missing run the quantile is [`CountedQuantile::Unbounded`]: the runs that gave a value can't bound it.
//!
//! Every sum runs over the sorted values in order, so a summary is bit-for-bit the same however
//! the values were computed, in parallel or not.
//!
//! [`normal_quantile`] is the standard normal distribution's inverse, for a sample stratified by
//! probability.

use serde::{Deserialize, Serialize};

use crate::error::AnalysisError;

/// The numerator's and denominator's coefficients of AS 241's three rational functions, highest
/// power first, as the paper prints them to 20 digits; each denominator's constant term is 1.
#[expect(
    clippy::excessive_precision,
    reason = "the published digits, which round to the nearest f64"
)]
const CENTRAL: ([f64; 8], [f64; 7]) = (
    [
        2.509_080_928_730_122_672_7e3,
        3.343_057_558_358_812_810_5e4,
        6.726_577_092_700_870_085_3e4,
        4.592_195_393_154_987_145_7e4,
        1.373_169_376_550_946_112_5e4,
        1.971_590_950_306_551_442_7e3,
        1.331_416_678_917_843_774_5e2,
        3.387_132_872_796_366_608_0,
    ],
    [
        5.226_495_278_852_854_561_0e3,
        2.872_908_573_572_194_267_4e4,
        3.930_789_580_009_271_061_0e4,
        2.121_379_430_158_659_586_7e4,
        5.394_196_021_424_751_107_7e3,
        6.871_870_074_920_579_083_0e2,
        4.231_333_070_160_091_125_2e1,
    ],
);

/// AS 241's function for `√(−ln min(p, 1 − p))` from 1.6 to 5.
#[expect(
    clippy::excessive_precision,
    reason = "the published digits, which round to the nearest f64"
)]
const INTERMEDIATE: ([f64; 8], [f64; 7]) = (
    [
        7.745_450_142_783_414_076_40e-4,
        2.272_384_498_926_918_458_33e-2,
        2.417_807_251_774_506_117_70e-1,
        1.270_458_252_452_368_382_58,
        3.647_848_324_763_204_605_04,
        5.769_497_221_460_691_405_50,
        4.630_337_846_156_545_295_90,
        1.423_437_110_749_683_577_34,
    ],
    [
        1.050_750_071_644_416_843_24e-9,
        5.475_938_084_995_344_946_00e-4,
        1.519_866_656_361_645_719_66e-2,
        1.481_039_764_274_800_745_90e-1,
        6.897_673_349_851_000_045_50e-1,
        1.676_384_830_183_803_849_40,
        2.053_191_626_637_758_821_87,
    ],
);

/// AS 241's function for `√(−ln min(p, 1 − p))` past 5.
#[expect(
    clippy::excessive_precision,
    reason = "the published digits, which round to the nearest f64"
)]
const TAIL: ([f64; 8], [f64; 7]) = (
    [
        2.010_334_399_292_288_132_65e-7,
        2.711_555_568_743_487_578_15e-5,
        1.242_660_947_388_078_438_60e-3,
        2.653_218_952_657_612_309_30e-2,
        2.965_605_718_285_048_912_30e-1,
        1.784_826_539_917_291_335_80,
        5.463_784_911_164_114_369_90,
        6.657_904_643_501_103_777_20,
    ],
    [
        2.044_263_103_389_939_785_64e-15,
        1.421_511_758_316_445_888_70e-7,
        1.846_318_317_510_054_681_80e-5,
        7.868_691_311_456_132_591_00e-4,
        1.487_536_129_085_061_485_25e-2,
        1.369_298_809_227_358_053_10e-1,
        5.998_322_065_558_879_376_90e-1,
    ],
);

/// A rational function by Horner's rule: `numerator(r)/denominator(r)`, the denominator's
/// constant term 1.
fn rational((numerator, denominator): &([f64; 8], [f64; 7]), r: f64) -> f64 {
    let top = numerator.iter().fold(0.0, |acc, c| acc * r + c);
    let bottom = denominator.iter().fold(0.0, |acc, c| acc * r + c) * r + 1.0;
    top / bottom
}

/// `Φ⁻¹(p)`, the standard normal deviate with the share `p` of the distribution at or below it:
/// `−∞` at 0, `+∞` at 1, and NaN for a `p` outside `[0, 1]` or not a number.
///
/// It is M. J. Wichura's algorithm AS 241, "The Percentage Points of the Normal Distribution",
/// *Applied Statistics* 37(3), 477–484 (1988), <https://doi.org/10.2307/2347330>: its `PPND16`,
/// three rational functions of degree 7 (in `p − 1/2` near the middle, and in
/// `r = √(−ln min(p, 1 − p))` for the tails), accurate to about 1 part in 10¹⁶. The coefficients
/// were transcribed from the listing in CPython's `statistics` module (PSF License), which prints
/// the paper's 20 digits; the paper's own hash sums check the transcription. The library
/// code's one inverse (a test in `hpr-forensics` keeps a bisection of its own): the optimizer's
/// integer margin here and `hpr-validate`'s stratified samples both take it. It is not monotone
/// to the last bit: a step of `f64` up in `p` can lower it by a few steps, at the joins of its
/// three functions and elsewhere. No caller needs it finer than that.
#[must_use]
pub fn normal_quantile(p: f64) -> f64 {
    if !(0.0..=1.0).contains(&p) {
        return f64::NAN;
    }
    let q = p - 0.5;
    if q.abs() <= 0.425 {
        return q * rational(&CENTRAL, 0.180_625 - q * q);
    }
    let tail = if q < 0.0 { p } else { 1.0 - p };
    if tail == 0.0 {
        return if q < 0.0 {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let r = (-tail.ln()).sqrt();
    let x = if r <= 5.0 {
        rational(&INTERMEDIATE, r - 1.6)
    } else {
        rational(&TAIL, r - 5.0)
    };
    if q < 0.0 { -x } else { x }
}

/// The values a sample of runs gave, sorted, and how many runs were tried. It serializes as
/// those two, and reads back through [`Distribution::new`]'s checks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "DistributionData")]
pub struct Distribution {
    attempted: usize,
    sorted: Vec<f64>,
}

/// The serialized form of a [`Distribution`].
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DistributionData {
    attempted: usize,
    sorted: Vec<f64>,
}

impl TryFrom<DistributionData> for Distribution {
    type Error = AnalysisError;

    fn try_from(data: DistributionData) -> Result<Self, AnalysisError> {
        Self::new(data.sorted, data.attempted)
    }
}

/// The usual numbers of a [`Distribution`], for a report.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    /// The runs tried.
    pub attempted: usize,
    /// The runs that gave a value.
    pub count: usize,
    /// The most of all the runs the same scatter could give that may give no value, at
    /// [`SHARE_CONFIDENCE`]: the one-sided Clopper–Pearson upper bound on the runs without one
    /// ([`Share::high_bound`]); 1, the bound that claims nothing, with no runs tried.
    pub missing_up_to: f64,
    /// The mean, `None` with no values.
    pub mean: Option<f64>,
    /// The sample standard deviation (`n − 1`), `None` with fewer than two values.
    pub standard_deviation: Option<f64>,
    /// The smallest value.
    pub min: Option<f64>,
    /// The 5th percentile ([`Distribution::quantile`]).
    pub p05: Option<f64>,
    /// The median.
    pub p50: Option<f64>,
    /// The 95th percentile.
    pub p95: Option<f64>,
    /// The largest value.
    pub max: Option<f64>,
    /// The 5th percentile with every run that gave no value placed below the smallest value
    /// ([`Distribution::quantile_counting_missing`]); `None` when every run gave a value, as the
    /// 5th percentile is then `p05`.
    pub p05_counting_missing: Option<CountedQuantile>,
    /// The 95th percentile with every run that gave no value placed above the largest value;
    /// `None` when every run gave a value.
    pub p95_counting_missing: Option<CountedQuantile>,
    /// Wilks's one-sided 95/95 upper tolerance bound ([`Distribution::upper_95_95`]): the figure
    /// to plan an upper limit with, where `p95` is the sample's own percentile. `None` with
    /// fewer than 59 runs tried.
    pub upper_95_95: Option<CountedQuantile>,
    /// Wilks's one-sided 95/95 lower tolerance bound ([`Distribution::lower_95_95`]): the figure
    /// to hold a least value against, where `p05` is the sample's own percentile. `None` with
    /// fewer than 59 runs tried.
    pub lower_95_95: Option<CountedQuantile>,
}

/// Wilks's order `m` for a one-sided 95/95 tolerance bound on `attempted` runs: the largest with
/// `P(Binomial(n, 0.05) ≥ m) ≥ 0.95` ([`Distribution::upper_95_95`]). `None` under 59 runs, where
/// none holds.
fn wilks_order(attempted: usize) -> Option<usize> {
    let n = attempted as u64;
    let holds = |m: u64| binomial_at_least(m, n, 1.0 - SHARE_CONFIDENCE) >= SHARE_CONFIDENCE;
    if n == 0 || !holds(1) {
        return None;
    }
    // P(Binomial(n, 0.05) ≥ m) falls as m rises: the largest m that holds, by bisection between
    // one that holds and one that doesn't (none does past n).
    let (mut good, mut bad) = (1_u64, n + 1);
    while bad - good > 1 {
        let middle = good + (bad - good) / 2;
        if holds(middle) {
            good = middle;
        } else {
            bad = middle;
        }
    }
    // Cast: an order of at most `attempted`.
    Some(good as usize)
}

/// Which end of the values [`Distribution::quantile_counting_missing`] places the runs that gave
/// no value past.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissingEnd {
    /// Below the smallest value: the worst case for a low quantile, such as the 5th percentile.
    Below,
    /// Above the largest value: the worst case for a high quantile, such as the 95th percentile.
    Above,
}

/// A quantile that counts the runs that gave no value ([`Distribution::quantile_counting_missing`]).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CountedQuantile {
    /// The quantile, a value the runs gave or one between two of them.
    Value(f64),
    /// Too many runs gave no value for the rest to bound the quantile: its interpolation puts
    /// weight on a missing run.
    Unbounded,
}

/// Bounds on the share of all the runs tried whose value passed a test: `low` counts a run with
/// no value as failing it, `high` as passing. Those two are the sample's own shares; the true
/// share, of all the runs the same scatter could give, is bounded by `low_bound` and
/// `high_bound`, one-sided Clopper–Pearson bounds at [`SHARE_CONFIDENCE`] with each run that gave
/// no value on the unfavorable side of each. Each is one-sided: together they make a two-sided
/// interval at `2c − 1`, 90%.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Share {
    /// The runs with a value that passed, over every run tried.
    pub low: f64,
    /// The same, with every run that gave no value counted as passing.
    pub high: f64,
    /// The true share is at least this, at [`SHARE_CONFIDENCE`]: the one-sided Clopper–Pearson
    /// lower bound on the runs that passed, a run with no value counted as failing.
    pub low_bound: f64,
    /// The true share is at most this, at [`SHARE_CONFIDENCE`]: the one-sided Clopper–Pearson
    /// upper bound on the runs that passed, a run with no value counted as passing. With none
    /// passed and none missing it is `1 − (1 − c)^(1/n)`: 0.029513049… at 100 runs.
    pub high_bound: f64,
}

/// The confidence of each one-sided bound a [`Share`], [`Distribution::upper_95_95`] and
/// [`Distribution::lower_95_95`] give.
pub const SHARE_CONFIDENCE: f64 = 0.95;

impl Share {
    /// The share of `attempted` runs of which `passed` passed and `missing` gave no value, with
    /// its bounds. `None` with no runs, or with more passed and missing than runs.
    #[must_use]
    pub fn of(passed: usize, missing: usize, attempted: usize) -> Option<Self> {
        if attempted == 0
            || passed
                .checked_add(missing)
                .is_none_or(|counted| counted > attempted)
        {
            return None;
        }
        // Cast: counts far below 2⁵³.
        let (passed_f, attempted_f) = (passed as f64, attempted as f64);
        let (x, gone, n) = (passed as u64, missing as u64, attempted as u64);
        // A one-sided bound at c is one edge of the two-sided interval at 2c − 1.
        let two_sided = 2.0 * SHARE_CONFIDENCE - 1.0;
        Some(Self {
            low: passed_f / attempted_f,
            high: (passed + missing) as f64 / attempted_f,
            low_bound: clopper_pearson_lower(x, n, two_sided),
            high_bound: clopper_pearson_upper(x + gone, n, two_sided),
        })
    }
}

/// `P(X ≥ x)` for `X ~ Binomial(n, p)`, summing the binomial terms of whichever tail is the
/// smaller, each from `ln C(n, k)` by the recurrence `ln C(n, k + 1) = ln C(n, k) + ln(n − k) −
/// ln(k + 1)`: `n` steps at most.
fn binomial_at_least(x: u64, n: u64, p: f64) -> f64 {
    if x == 0 {
        return 1.0;
    }
    if x > n || p <= 0.0 {
        return 0.0;
    }
    if p >= 1.0 {
        return 1.0;
    }
    let (lp, lq) = (p.ln(), (-p).ln_1p());
    // Cast: counts far below 2⁵³.
    let term = |k: u64, ln_choose: f64| (ln_choose + k as f64 * lp + (n - k) as f64 * lq).exp();
    let upper = x as f64 > n as f64 * p;
    let (mut ln_choose, mut sum) = (0.0_f64, 0.0_f64);
    for k in 0..=n {
        // The upper tail sums from x on; the lower one up to x, and stops there.
        if upper == (k >= x) {
            sum += term(k, ln_choose);
        } else if !upper {
            break;
        }
        if k < n {
            ln_choose += ((n - k) as f64).ln() - ((k + 1) as f64).ln();
        }
    }
    if upper {
        sum.min(1.0)
    } else {
        (1.0 - sum).max(0.0)
    }
}

/// The lower edge of the two-sided Clopper–Pearson interval on a binomial share, at `confidence`:
/// the `p` at which `P(X ≥ x) = (1 − confidence)/2`, by bisection to neighboring numbers; 0 when
/// `x` is 0 (C. J. Clopper and E. S. Pearson, "The use of confidence or fiducial limits
/// illustrated in the case of the binomial", *Biometrika* 26(4), 404–413, 1934). NaN when `x`
/// exceeds `n` or `confidence` isn't strictly between 0 and 1. One edge alone is a one-sided
/// bound at `(1 + confidence)/2`.
#[must_use]
pub fn clopper_pearson_lower(x: u64, n: u64, confidence: f64) -> f64 {
    if x > n || !(confidence > 0.0 && confidence < 1.0) {
        return f64::NAN;
    }
    if x == 0 {
        return 0.0;
    }
    let target = 0.5 * (1.0 - confidence);
    // Cast: counts far below 2⁵³. P(X ≥ x) rises with p, and at p = x/n it is near 1/2.
    let (mut lo, mut hi) = (0.0_f64, x as f64 / n as f64);
    loop {
        let middle = 0.5 * (lo + hi);
        if middle <= lo || middle >= hi {
            return hi;
        }
        if binomial_at_least(x, n, middle) < target {
            lo = middle;
        } else {
            hi = middle;
        }
    }
}

/// The upper edge of the two-sided Clopper–Pearson interval on a binomial share at `confidence`,
/// `1 −` the lower edge of the share of the other outcome; 1 when `x` is `n`. NaN where
/// [`clopper_pearson_lower`] is.
#[must_use]
pub fn clopper_pearson_upper(x: u64, n: u64, confidence: f64) -> f64 {
    if x > n {
        return f64::NAN;
    }
    1.0 - clopper_pearson_lower(n - x, n, confidence)
}

impl Distribution {
    /// The distribution of `values`, from `attempted` runs (those that gave no value make up the
    /// difference).
    ///
    /// # Errors
    ///
    /// - [`AnalysisError::Domain`] for a value that isn't finite.
    /// - [`AnalysisError::Count`] for more values than runs.
    pub fn new(values: Vec<f64>, attempted: usize) -> Result<Self, AnalysisError> {
        if values.len() > attempted {
            return Err(AnalysisError::Count {
                what: "values in a distribution, against the runs tried",
                count: values.len(),
                limit: attempted,
            });
        }
        if let Some(&bad) = values.iter().find(|v| !v.is_finite()) {
            return Err(AnalysisError::Domain {
                what: "value in a distribution",
                value: bad,
            });
        }
        let mut sorted = values;
        sorted.sort_by(f64::total_cmp);
        Ok(Self { attempted, sorted })
    }

    /// The runs tried.
    pub fn attempted(&self) -> usize {
        self.attempted
    }

    /// The runs that gave a value.
    pub fn count(&self) -> usize {
        self.sorted.len()
    }

    /// The runs that gave no value: failed, or without the quantity asked for.
    pub fn missing(&self) -> usize {
        self.attempted - self.sorted.len()
    }

    /// The values, smallest first.
    pub fn sorted(&self) -> &[f64] {
        &self.sorted
    }

    /// The smallest value, `None` with no values.
    pub fn min(&self) -> Option<f64> {
        self.sorted.first().copied()
    }

    /// The largest value, `None` with no values.
    pub fn max(&self) -> Option<f64> {
        self.sorted.last().copied()
    }

    /// The mean, `x₀ + Σ(xᵢ − x₀)/n` with `x₀` the smallest value; `None` with no values.
    pub fn mean(&self) -> Option<f64> {
        let shift = self.min()?;
        Some(shift + self.shifted_mean(shift))
    }

    /// The sample standard deviation, `√(Σ(dᵢ − d̄)²/(n − 1))` with `dᵢ = xᵢ − x₀`; `None` with
    /// fewer than two values.
    pub fn standard_deviation(&self) -> Option<f64> {
        if self.sorted.len() < 2 {
            return None;
        }
        let shift = self.min()?;
        let mean = self.shifted_mean(shift);
        let sum_squares: f64 = self
            .sorted
            .iter()
            .map(|&x| {
                let d = (x - shift) - mean;
                d * d
            })
            .sum();
        // Cast: a count of values is far below 2⁵³.
        Some((sum_squares / (self.sorted.len() - 1) as f64).sqrt())
    }

    /// The mean of the values less `shift`.
    fn shifted_mean(&self, shift: f64) -> f64 {
        let sum: f64 = self.sorted.iter().map(|&x| x - shift).sum();
        // Cast: a count of values is far below 2⁵³.
        sum / self.sorted.len() as f64
    }

    /// The `p` quantile by Hyndman and Fan's definition 7 (the module's docs); `None` with no
    /// values.
    ///
    /// # Errors
    ///
    /// [`AnalysisError::Domain`] for `p` outside `[0, 1]`.
    pub fn quantile(&self, p: f64) -> Result<Option<f64>, AnalysisError> {
        if !(0.0..=1.0).contains(&p) {
            return Err(AnalysisError::Domain {
                what: "quantile probability",
                value: p,
            });
        }
        let Some(&last) = self.sorted.last() else {
            return Ok(None);
        };
        // Cast: a count of values is far below 2⁵³, and `h` lies in `[0, n − 1]`.
        let h = (self.sorted.len() - 1) as f64 * p;
        let below = h.floor();
        let index = below as usize;
        let Some(&above) = self.sorted.get(index + 1) else {
            return Ok(Some(last));
        };
        let low = self.sorted[index];
        Ok(Some(low + (h - below) * (above - low)))
    }

    /// The `p` quantile of every run tried, each run that gave no value placed past `end` of the
    /// values (the module's docs); `None` with no runs tried. With no missing run it is
    /// [`Distribution::quantile`]'s value, bit for bit.
    ///
    /// The missing runs' worst case: a 95% value read over the runs that gave one alone sits
    /// below the 95% of every run tried if the missing runs lie above it, so the high quantile
    /// counts them [`MissingEnd::Above`] and the low one [`MissingEnd::Below`].
    ///
    /// # Errors
    ///
    /// [`AnalysisError::Domain`] for `p` outside `[0, 1]`.
    pub fn quantile_counting_missing(
        &self,
        p: f64,
        end: MissingEnd,
    ) -> Result<Option<CountedQuantile>, AnalysisError> {
        if !(0.0..=1.0).contains(&p) {
            return Err(AnalysisError::Domain {
                what: "quantile probability",
                value: p,
            });
        }
        if self.attempted == 0 {
            return Ok(None);
        }
        let missing = self.missing();
        // The `j`th of every run tried, smallest first: `None` for a missing run.
        let value = |j: usize| match end {
            MissingEnd::Above => self.sorted.get(j).copied(),
            MissingEnd::Below => j
                .checked_sub(missing)
                .and_then(|i| self.sorted.get(i).copied()),
        };
        // Cast: a count of runs is far below 2⁵³, and `h` lies in `[0, N − 1]`.
        let h = (self.attempted - 1) as f64 * p;
        let below = h.floor();
        let index = below as usize;
        let Some(low) = value(index) else {
            return Ok(Some(CountedQuantile::Unbounded));
        };
        if index + 1 == self.attempted {
            return Ok(Some(CountedQuantile::Value(low)));
        }
        match value(index + 1) {
            Some(above) => Ok(Some(CountedQuantile::Value(
                low + (h - below) * (above - low),
            ))),
            // `h` on a value: the missing run next to it carries no weight.
            None if h == below => Ok(Some(CountedQuantile::Value(low))),
            None => Ok(Some(CountedQuantile::Unbounded)),
        }
    }

    /// The range at `level` that the runs with no value could have left at its narrowest: from
    /// the `(1 − level)/2` quantile, each such run placed above the values, to the
    /// `(1 + level)/2` quantile, each placed below them
    /// ([`Distribution::quantile_counting_missing`]). A run that gave no value then never widens
    /// a range, whichever way it would have gone, so it can't help a range hold a value it is
    /// checked against. With none missing it is the plain range between the two quantiles
    /// ([`Distribution::quantile`]), bit for bit. `None` where an edge has no value or the edges
    /// cross: too many runs gave no value for a range.
    ///
    /// It is the range counted against logged flights ([the decision record][adr-386],
    /// decision 5): there a narrower range is the careful side. A range shown to a reader errs
    /// the other way, and is [`Distribution::widest_range`].
    ///
    /// [adr-386]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0386-m2-8-in-two-the-ranges-coverage-measured-first.md
    ///
    /// # Errors
    ///
    /// [`AnalysisError::Domain`] for a level outside `(0, 1)`.
    pub fn narrowest_range(&self, level: f64) -> Result<Option<(f64, f64)>, AnalysisError> {
        if !(level > 0.0 && level < 1.0) {
            return Err(AnalysisError::Domain {
                what: "level of a range",
                value: level,
            });
        }
        let low = self.quantile_counting_missing(0.5 * (1.0 - level), MissingEnd::Above)?;
        let high = self.quantile_counting_missing(0.5 * (1.0 + level), MissingEnd::Below)?;
        Ok(match (low, high) {
            (Some(CountedQuantile::Value(low)), Some(CountedQuantile::Value(high)))
                if low <= high =>
            {
                Some((low, high))
            }
            _ => None,
        })
    }

    /// The range at `level` that the runs with no value could have left at its widest: from the
    /// `(1 − level)/2` quantile, each such run placed below the values, to the `(1 + level)/2`
    /// quantile, each placed above them ([`Distribution::quantile_counting_missing`]). A run
    /// that gave no value then never narrows a range, whichever way it would have gone: the
    /// range lies around every range the missing runs' values could have given. With none
    /// missing it is the plain range between the two quantiles ([`Distribution::quantile`]),
    /// bit for bit, and so [`Distribution::narrowest_range`] too. `None` where an edge has no
    /// value: its quantile falls on a run that gave none, so nothing bounds it. For the 90%
    /// range that is once more than about 1 run in 20 gave no value. The quantiles' levels are
    /// computed as `0.5 × (1 ∓ level)`, a hair off the decimal (0.04999999999999999 for 5%), so
    /// an edge whose rank is a whole number, exactly on a missing run's neighbor, also has no
    /// value: the side that gives no range, never a tighter one.
    ///
    /// It is the range `hpr sim` prints for the apogee ([the decision record][adr-387],
    /// decision 1): a range a reader plans by must not look tighter than the runs allow.
    ///
    /// [adr-387]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0387-the-apogees-ranges-on-the-readout-and-the-plot.md
    ///
    /// # Errors
    ///
    /// [`AnalysisError::Domain`] for a level outside `(0, 1)`.
    pub fn widest_range(&self, level: f64) -> Result<Option<(f64, f64)>, AnalysisError> {
        if !(level > 0.0 && level < 1.0) {
            return Err(AnalysisError::Domain {
                what: "level of a range",
                value: level,
            });
        }
        let low = self.quantile_counting_missing(0.5 * (1.0 - level), MissingEnd::Below)?;
        let high = self.quantile_counting_missing(0.5 * (1.0 + level), MissingEnd::Above)?;
        Ok(match (low, high) {
            (Some(CountedQuantile::Value(low)), Some(CountedQuantile::Value(high))) => {
                Some((low, high))
            }
            _ => None,
        })
    }

    /// Bounds on the share of the runs tried whose value is at least `threshold` ([`Share`]);
    /// `None` with no runs tried, when there is no share to bound. An infinite threshold is
    /// allowed.
    ///
    /// # Errors
    ///
    /// [`AnalysisError::Domain`] for a threshold that is not a number.
    pub fn share_at_least(&self, threshold: f64) -> Result<Option<Share>, AnalysisError> {
        if threshold.is_nan() {
            return Err(AnalysisError::Domain {
                what: "threshold of a share",
                value: threshold,
            });
        }
        if self.attempted == 0 {
            return Ok(None);
        }
        let passed = self.sorted.len() - self.sorted.partition_point(|&x| x < threshold);
        Ok(Share::of(passed, self.missing(), self.attempted))
    }

    /// Wilks's one-sided 95/95 upper tolerance bound: a value that, with 95% confidence
    /// ([`SHARE_CONFIDENCE`]), at least 95% of all the runs the same scatter could give lie at or
    /// below. It is the `m`-th largest of the runs tried, with `m` the largest order for which
    /// `P(Binomial(n, 0.05) ≥ m) ≥ 0.95`: the `m`-th largest lies at or above the true 95th
    /// percentile exactly when at least `m` of the `n` runs do (S. S. Wilks, "Determination of
    /// sample sizes for setting tolerance limits", *Annals of Mathematical Statistics* 12(1),
    /// 91–96, 1941). At 100 runs `m` is 2, the second largest; it takes 59 runs for the largest
    /// to be one, and with fewer there is none (`None`). A run with no value is placed above the
    /// largest, the worst case for an upper bound, so with `m` or more of them the bound is
    /// [`CountedQuantile::Unbounded`].
    #[must_use]
    pub fn upper_95_95(&self) -> Option<CountedQuantile> {
        self.nth_from_the_end(wilks_order(self.attempted)?, MissingEnd::Above)
    }

    /// Wilks's one-sided 95/95 lower tolerance bound: a value that, with 95% confidence, at least
    /// 95% of all the runs the same scatter could give lie at or above. It is
    /// [`Distribution::upper_95_95`]'s mirror, the `m`-th smallest of the runs tried with the same
    /// `m`: the bound for a figure whose low side is the unsafe one, such as a stability margin. A
    /// run with no value is placed below the smallest, the worst case for a lower bound.
    #[must_use]
    pub fn lower_95_95(&self) -> Option<CountedQuantile> {
        self.nth_from_the_end(wilks_order(self.attempted)?, MissingEnd::Below)
    }

    /// The `order`-th value from one end, the largest first from [`MissingEnd::Above`], with the
    /// runs that gave none placed past that end. `order` is from 1 to the runs tried.
    fn nth_from_the_end(&self, order: usize, end: MissingEnd) -> Option<CountedQuantile> {
        let Some(place) = order.checked_sub(self.missing() + 1) else {
            return Some(CountedQuantile::Unbounded);
        };
        let value = match end {
            MissingEnd::Above => self.sorted.iter().rev().nth(place),
            MissingEnd::Below => self.sorted.get(place),
        };
        value.map(|&value| CountedQuantile::Value(value))
    }

    /// The usual numbers, for a report: [`Summary`].
    pub fn summary(&self) -> Summary {
        // The probabilities are in [0, 1].
        let quantile = |p: f64| self.quantile(p).ok().flatten();
        let counting_missing = |p: f64, end: MissingEnd| {
            if self.missing() == 0 {
                None
            } else {
                self.quantile_counting_missing(p, end).ok().flatten()
            }
        };
        Summary {
            attempted: self.attempted,
            count: self.count(),
            missing_up_to: Share::of(self.missing(), 0, self.attempted)
                .map_or(1.0, |share| share.high_bound),
            mean: self.mean(),
            standard_deviation: self.standard_deviation(),
            min: self.min(),
            p05: quantile(0.05),
            p50: quantile(0.5),
            p95: quantile(0.95),
            max: self.max(),
            p05_counting_missing: counting_missing(0.05, MissingEnd::Below),
            p95_counting_missing: counting_missing(0.95, MissingEnd::Above),
            upper_95_95: self.upper_95_95(),
            lower_95_95: self.lower_95_95(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// More passed and missing than runs is refused, even where their sum overflows a `usize`.
    #[test]
    fn a_share_refuses_counts_past_its_runs_without_overflowing() {
        assert_eq!(Share::of(usize::MAX, 1, 5), None);
        assert_eq!(Share::of(4, 2, 5), None);
        assert_eq!(Share::of(0, 0, 0), None);
        assert!(Share::of(3, 2, 5).is_some());
    }

    /// The one-sided 95% Clopper–Pearson bounds at 100 runs against exact values (the binomial
    /// sums in 40-digit arithmetic, mpmath, bisected): none of 100 is at most
    /// 1 − 0.05^(1/100) = 2.9513%; one of 100 at most 4.6560% and at least 0.05128%; four at most
    /// 8.9196%; 65 between 56.392% and 72.925%. A run with no value moves each bound to its
    /// unfavorable side: one passed and three missing is at most the four's 8.9196%.
    #[test]
    #[expect(
        clippy::excessive_precision,
        reason = "17 digits of each 40-digit reference, which round to the nearest f64"
    )]
    fn a_shares_bounds_at_a_hundred_runs_by_hand() {
        let share = |passed, missing| Share::of(passed, missing, 100).expect("a share");
        let close = |got: f64, exact: f64| (got - exact).abs() < 1e-12;
        let none = share(0, 0);
        assert_eq!((none.low, none.high, none.low_bound), (0.0, 0.0, 0.0));
        assert!(
            close(none.high_bound, 0.029_513_049_607_039_935),
            "{none:?}"
        );
        let one = share(1, 0);
        assert!(close(one.high_bound, 0.046_559_811_453_538_946), "{one:?}");
        assert!(close(one.low_bound, 0.000_512_801_416_262_292_1), "{one:?}");
        assert!(close(share(4, 0).high_bound, 0.089_196_250_158_879_886));
        let sixty_five = share(65, 0);
        assert!(close(sixty_five.low_bound, 0.563_916_359_180_062_84));
        assert!(close(sixty_five.high_bound, 0.729_245_538_188_444_45));
        let failed = share(1, 3);
        assert_eq!((failed.low, failed.high), (0.01, 0.04));
        assert_eq!(failed.low_bound, one.low_bound);
        assert_eq!(failed.high_bound, share(4, 0).high_bound);
        // All passed: at least 97.05%, the mirror of none.
        let all = share(100, 0);
        assert_eq!(all.high_bound, 1.0);
        assert!(
            close(all.low_bound, 1.0 - 0.029_513_049_607_039_935),
            "{all:?}"
        );
        assert_eq!(Share::of(1, 0, 0), None);
        assert_eq!(Share::of(60, 41, 100), None);
    }

    /// Wilks's order at 58, 59, 100 and 1,000 runs (none, the largest, the second, the 39th
    /// largest; mpmath's exact binomial sums), and the bound on a sample: the second largest of
    /// 100, moved down past each run with no value, unbounded with two of them.
    #[test]
    fn the_95_95_bound_takes_wilkss_order() {
        let ranks = |n: usize, missing: usize| {
            let values = (1..=n - missing).map(|i| i as f64).collect::<Vec<_>>();
            Distribution::new(values, n)
                .expect("a sample")
                .upper_95_95()
        };
        assert_eq!(ranks(58, 0), None);
        assert_eq!(ranks(59, 0), Some(CountedQuantile::Value(59.0)));
        assert_eq!(ranks(100, 0), Some(CountedQuantile::Value(99.0)));
        assert_eq!(ranks(1000, 0), Some(CountedQuantile::Value(962.0)));
        // One run with no value sits above the rest: the second largest of all is the largest
        // of the 99 values.
        assert_eq!(ranks(100, 1), Some(CountedQuantile::Value(99.0)));
        assert_eq!(ranks(100, 2), Some(CountedQuantile::Unbounded));
        assert_eq!(ranks(59, 1), Some(CountedQuantile::Unbounded));
        // The 95th percentile it stands beside is below it.
        let sample = Distribution::new((1..=100).map(f64::from).collect(), 100).expect("a sample");
        let p95 = sample.quantile(0.95).expect("in range").expect("values");
        assert!(p95 < 99.0, "{p95}");
    }

    /// The lower 95/95 bound, the side a stability margin needs: the smallest of 59 runs, as
    /// 0.95⁵⁹ = 0.0485 is the chance that none of them is in the lowest 5%, and none of 58, as
    /// 0.95⁵⁸ = 0.0510. The second smallest of 100 and the 39th of 1,000, as the upper bound's
    /// orders are. A run with no value counts below the rest. Before, a spread had only the upper
    /// bound, so nothing held a margin's low side at 95% confidence.
    #[test]
    fn the_lower_95_95_bound_mirrors_the_upper_one() {
        let bounds = |n: usize, missing: usize| {
            let values = (1..=n - missing).map(|i| i as f64).collect::<Vec<_>>();
            let sample = Distribution::new(values, n).expect("a sample");
            assert_eq!(sample.summary().lower_95_95, sample.lower_95_95());
            sample.lower_95_95()
        };
        assert_eq!(bounds(58, 0), None);
        assert_eq!(bounds(59, 0), Some(CountedQuantile::Value(1.0)));
        assert_eq!(bounds(100, 0), Some(CountedQuantile::Value(2.0)));
        assert_eq!(bounds(1000, 0), Some(CountedQuantile::Value(39.0)));
        assert_eq!(bounds(100, 1), Some(CountedQuantile::Value(1.0)));
        assert_eq!(bounds(100, 2), Some(CountedQuantile::Unbounded));
        assert_eq!(bounds(59, 1), Some(CountedQuantile::Unbounded));
        // It is below the 5th percentile it stands beside.
        let sample = Distribution::new((1..=100).map(f64::from).collect(), 100).expect("a sample");
        let p05 = sample.quantile(0.05).expect("in range").expect("values");
        assert!(p05 > 2.0, "{p05}");
    }

    /// The binomial tail by hand: `P(X ≥ 1)` of 100 at 0.05 is `1 − 0.95¹⁰⁰`, and both of its
    /// sums agree where they meet.
    #[test]
    fn the_binomial_tail_by_hand() {
        let at_least_one = binomial_at_least(1, 100, 0.05);
        assert!((at_least_one - (1.0 - 0.95_f64.powi(100))).abs() < 1e-14);
        assert_eq!(binomial_at_least(0, 100, 0.3), 1.0);
        assert_eq!(binomial_at_least(101, 100, 0.3), 0.0);
        // At the mean the sum switches tails; one either side still adds up.
        let (below, at, above) = (
            binomial_at_least(29, 100, 0.3),
            binomial_at_least(30, 100, 0.3),
            binomial_at_least(31, 100, 0.3),
        );
        assert!(below > at && at > above, "{below} {at} {above}");
        assert!((at - 0.537_660_263_984_637_6).abs() < 1e-12, "{at}");
    }

    #[test]
    fn equal_values_give_their_value_and_no_spread() {
        // A sum of 0.1s divided by their count isn't 0.1 in floating point; shifted by the
        // smallest value, it is.
        let d = Distribution::new(vec![0.1; 7], 7).unwrap();
        assert_eq!(d.mean(), Some(0.1));
        assert_eq!(d.standard_deviation(), Some(0.0));
        assert_eq!(d.quantile(0.37).unwrap(), Some(0.1));
    }

    #[test]
    fn moments_and_quantiles_by_hand() {
        let d = Distribution::new(vec![4.0, 1.0, 3.0, 2.0], 6).unwrap();
        assert_eq!(d.sorted(), &[1.0, 2.0, 3.0, 4.0]);
        assert_eq!((d.count(), d.missing(), d.attempted()), (4, 2, 6));
        assert_eq!(d.mean(), Some(2.5));
        // Σ(x − 2.5)² = 5, over n − 1 = 3.
        assert_eq!(d.standard_deviation(), Some((5.0_f64 / 3.0).sqrt()));
        // h = 3p: p = 0.5 is halfway from 2 to 3; p = 0.9 is 0.7 of the way from 3 to 4. NumPy's
        // `np.quantile([1, 2, 3, 4], [0, 0.5, 0.9, 1])` gives the same: 1, 2.5, 3.7, 4.
        assert_eq!(d.quantile(0.0).unwrap(), Some(1.0));
        assert_eq!(d.quantile(0.5).unwrap(), Some(2.5));
        assert!((d.quantile(0.9).unwrap().unwrap() - 3.7).abs() < 1e-15);
        assert_eq!(d.quantile(1.0).unwrap(), Some(4.0));
        let summary = d.summary();
        assert_eq!((summary.min, summary.max), (Some(1.0), Some(4.0)));
        assert_eq!(summary.p50, Some(2.5));
    }

    #[test]
    fn a_share_is_bounded_by_the_runs_with_no_value() {
        // Two of six runs gave nothing: at least 2/6 and at most 4/6 reached 3.
        let d = Distribution::new(vec![1.0, 2.0, 3.0, 4.0], 6).unwrap();
        let share = d.share_at_least(3.0).unwrap().unwrap();
        assert_eq!((share.low, share.high), (2.0 / 6.0, 4.0 / 6.0));
        let all = Distribution::new(vec![1.0, 2.0], 2).unwrap();
        let share = all.share_at_least(1.0).unwrap().unwrap();
        assert_eq!((share.low, share.high), (1.0, 1.0));
        let share = all.share_at_least(f64::INFINITY).unwrap().unwrap();
        assert_eq!((share.low, share.high), (0.0, 0.0));
        let share = all.share_at_least(f64::NEG_INFINITY).unwrap().unwrap();
        assert_eq!((share.low, share.high), (1.0, 1.0));
        // No runs, no share; a threshold that isn't a number is refused.
        let none = Distribution::new(vec![], 0).unwrap();
        assert_eq!(none.share_at_least(1.0).unwrap(), None);
        assert!(matches!(
            all.share_at_least(f64::NAN),
            Err(AnalysisError::Domain {
                what: "threshold of a share",
                ..
            })
        ));
    }

    #[test]
    fn a_quantile_counting_the_missing_runs_by_hand() {
        // Four values of six runs. Above: the runs are 1, 2, 3, 4, +∞, +∞, and `h = 5p`.
        let d = Distribution::new(vec![4.0, 1.0, 3.0, 2.0], 6).unwrap();
        let above = |p| d.quantile_counting_missing(p, MissingEnd::Above).unwrap();
        let below = |p| d.quantile_counting_missing(p, MissingEnd::Below).unwrap();
        assert_eq!(above(0.0), Some(CountedQuantile::Value(1.0)));
        assert_eq!(above(0.5), Some(CountedQuantile::Value(3.5)));
        // h = 3.0 sits on the 4, the last value: the missing run after it has no weight.
        assert_eq!(above(0.6), Some(CountedQuantile::Value(4.0)));
        assert_eq!(above(0.65), Some(CountedQuantile::Unbounded));
        assert_eq!(above(0.95), Some(CountedQuantile::Unbounded));
        // Below: −∞, −∞, 1, 2, 3, 4.
        assert_eq!(below(0.5), Some(CountedQuantile::Value(1.5)));
        assert_eq!(below(0.4), Some(CountedQuantile::Value(1.0)));
        assert_eq!(below(0.35), Some(CountedQuantile::Unbounded));
        assert_eq!(below(0.05), Some(CountedQuantile::Unbounded));
        assert_eq!(below(1.0), Some(CountedQuantile::Value(4.0)));
        // Nothing tried, nothing to bound; every run missing, nothing bounded.
        let none = Distribution::new(vec![], 0).unwrap();
        assert_eq!(
            none.quantile_counting_missing(0.5, MissingEnd::Above)
                .unwrap(),
            None
        );
        let empty = Distribution::new(vec![], 3).unwrap();
        for end in [MissingEnd::Above, MissingEnd::Below] {
            assert_eq!(
                empty.quantile_counting_missing(0.0, end).unwrap(),
                Some(CountedQuantile::Unbounded)
            );
        }
        for p in [-0.1, 1.1, f64::NAN] {
            assert!(matches!(
                d.quantile_counting_missing(p, MissingEnd::Above),
                Err(AnalysisError::Domain { what: "quantile probability", value })
                    if value.to_bits() == p.to_bits()
            ));
        }
    }

    /// A range by hand, on 10, 20, 30, 40 and 50. With every run flown the 50% range runs from
    /// the 25% point, 20, to the 75% point, 40, and the 90% range from 12 to 48. With a sixth
    /// run that gave no value, the low edge places it above the values and the high edge below
    /// them, so each edge moves inward: 22.5 to 37.5, and 12.5 to 47.5. A run with no value
    /// never widens a range. Placing it the other way round would give 12.5 to 47.5 at 50%,
    /// which fails here.
    #[test]
    fn the_narrowest_range_by_hand_and_a_missing_run_never_widens_it() {
        let values = vec![10.0, 20.0, 30.0, 40.0, 50.0];
        let all = Distribution::new(values.clone(), 5).unwrap();
        assert_eq!(all.narrowest_range(0.5).unwrap(), Some((20.0, 40.0)));
        let (low, high) = all.narrowest_range(0.9).unwrap().unwrap();
        assert!((low - 12.0).abs() < 1e-12 && (high - 48.0).abs() < 1e-12);
        // With none missing it is the plain quantiles, bit for bit.
        for level in [0.5, 0.9] {
            assert_eq!(
                all.narrowest_range(level).unwrap(),
                all.quantile(0.5 * (1.0 - level))
                    .unwrap()
                    .zip(all.quantile(0.5 * (1.0 + level)).unwrap())
            );
        }
        let one_missing = Distribution::new(values, 6).unwrap();
        assert_eq!(
            one_missing.narrowest_range(0.5).unwrap(),
            Some((22.5, 37.5))
        );
        let (low, high) = one_missing.narrowest_range(0.9).unwrap().unwrap();
        assert!((low - 12.5).abs() < 1e-12 && (high - 47.5).abs() < 1e-12);
    }

    /// No range is given where an edge has no value (four of six runs missing) or where the
    /// edges cross (three of six: the low edge 22.5 over the high edge 17.5), and a level off
    /// `(0, 1)` is refused.
    #[test]
    fn too_many_missing_runs_leave_no_range() {
        let few = Distribution::new(vec![10.0, 20.0], 6).unwrap();
        assert_eq!(few.narrowest_range(0.5).unwrap(), None);
        let crossed = Distribution::new(vec![10.0, 20.0, 30.0], 6).unwrap();
        assert_eq!(crossed.narrowest_range(0.5).unwrap(), None);
        let none = Distribution::new(Vec::new(), 0).unwrap();
        assert_eq!(none.narrowest_range(0.9).unwrap(), None);
        for level in [0.0, 1.0, -0.5, f64::NAN] {
            assert!(matches!(
                crossed.narrowest_range(level),
                Err(AnalysisError::Domain {
                    what: "level of a range",
                    ..
                })
            ));
        }
    }

    /// The widest range by hand. On 10 to 50 with a sixth run that gave no value, the low edge
    /// places it below the values and the high edge above them: 12.5 to 47.5 at 50%, around
    /// the narrowest range's 22.5 to 37.5. On 1 to 30 with a 31st run missing, the 90% range
    /// runs from 1.5 to 29.5, around the narrowest's 2.5 to 28.5 and around the plain range of
    /// the 30 values, 2.45 to 28.55. A run with no value never narrows the widest range. With
    /// none missing the two are the plain quantiles, bit for bit.
    #[test]
    fn the_widest_range_by_hand_and_a_missing_run_never_narrows_it() {
        let values = vec![10.0, 20.0, 30.0, 40.0, 50.0];
        let all = Distribution::new(values.clone(), 5).unwrap();
        for level in [0.5, 0.9] {
            assert_eq!(
                all.widest_range(level).unwrap(),
                all.quantile(0.5 * (1.0 - level))
                    .unwrap()
                    .zip(all.quantile(0.5 * (1.0 + level)).unwrap())
            );
            assert_eq!(
                all.widest_range(level).unwrap(),
                all.narrowest_range(level).unwrap()
            );
        }
        let one_missing = Distribution::new(values, 6).unwrap();
        assert_eq!(one_missing.widest_range(0.5).unwrap(), Some((12.5, 47.5)));
        assert_eq!(
            one_missing.narrowest_range(0.5).unwrap(),
            Some((22.5, 37.5))
        );
        let thirty: Vec<f64> = (1..=30).map(f64::from).collect();
        let one_of_31 = Distribution::new(thirty.clone(), 31).unwrap();
        let near = |range: Option<(f64, f64)>, low: f64, high: f64| {
            let (a, b) = range.unwrap();
            assert!(
                (a - low).abs() < 1e-12 && (b - high).abs() < 1e-12,
                "{a} {b}"
            );
        };
        near(one_of_31.widest_range(0.9).unwrap(), 1.5, 29.5);
        near(one_of_31.narrowest_range(0.9).unwrap(), 2.5, 28.5);
        // The widest range lies around the plain range of the values that are there.
        let flown = Distribution::new(thirty, 30).unwrap();
        near(flown.widest_range(0.9).unwrap(), 2.45, 28.55);
    }

    /// No widest range where an edge falls on a run that gave no value: one of six at 90% (the
    /// 5% point lies between the missing run and 10), two of 32 at 90%, four of six at 50%;
    /// none with no runs; and a level off `(0, 1)` is refused.
    #[test]
    fn an_edge_on_a_missing_run_leaves_no_widest_range() {
        let one_of_six = Distribution::new(vec![10.0, 20.0, 30.0, 40.0, 50.0], 6).unwrap();
        assert_eq!(one_of_six.widest_range(0.9).unwrap(), None);
        let two_of_32 = Distribution::new((1..=30).map(f64::from).collect(), 32).unwrap();
        assert_eq!(two_of_32.widest_range(0.9).unwrap(), None);
        assert!(two_of_32.widest_range(0.5).unwrap().is_some());
        let few = Distribution::new(vec![10.0, 20.0], 6).unwrap();
        assert_eq!(few.widest_range(0.5).unwrap(), None);
        let none = Distribution::new(Vec::new(), 0).unwrap();
        assert_eq!(none.widest_range(0.9).unwrap(), None);
        for level in [0.0, 1.0, -0.5, f64::NAN] {
            assert!(matches!(
                few.widest_range(level),
                Err(AnalysisError::Domain {
                    what: "level of a range",
                    ..
                })
            ));
        }
    }

    #[test]
    fn with_no_missing_run_it_is_the_quantile_bit_for_bit() {
        let values: Vec<f64> = (0..37)
            .map(|i| f64::from(i).mul_add(0.37, 1.0).sin())
            .collect();
        let d = Distribution::new(values, 37).unwrap();
        for step in 0..=200 {
            let p = f64::from(step) / 200.0;
            let plain = d.quantile(p).unwrap().unwrap();
            for end in [MissingEnd::Above, MissingEnd::Below] {
                assert_eq!(
                    d.quantile_counting_missing(p, end).unwrap(),
                    Some(CountedQuantile::Value(plain)),
                    "p = {p}"
                );
            }
        }
        // The summary leaves the counting quantiles out when nothing is missing.
        let summary = d.summary();
        assert_eq!(summary.p05_counting_missing, None);
        assert_eq!(summary.p95_counting_missing, None);
    }

    #[test]
    fn the_missing_runs_widen_each_tail_toward_its_own_end() {
        // 1 to 20 from 21 runs. Over the 20 values the 95th percentile is 19.05 and the 5th
        // 1.95. Counting the missing run past each end gives the worst case: higher at the top
        // (h = 20 × 0.95 = 19, the 20), lower at the bottom (h = 1, the 1).
        let d = Distribution::new((1..=20).map(f64::from).collect(), 21).unwrap();
        let summary = d.summary();
        assert!((summary.p95.unwrap() - 19.05).abs() < 1e-12);
        assert!((summary.p05.unwrap() - 1.95).abs() < 1e-12);
        assert_eq!(
            summary.p95_counting_missing,
            Some(CountedQuantile::Value(20.0))
        );
        assert_eq!(
            summary.p05_counting_missing,
            Some(CountedQuantile::Value(1.0))
        );
        // Two missing of 21: the top's interpolation reaches a missing run, and so does the
        // bottom's.
        let d = Distribution::new((1..=19).map(f64::from).collect(), 21).unwrap();
        let summary = d.summary();
        assert_eq!(
            summary.p95_counting_missing,
            Some(CountedQuantile::Unbounded)
        );
        assert_eq!(
            summary.p05_counting_missing,
            Some(CountedQuantile::Unbounded)
        );
    }

    #[test]
    fn a_bound_serializes_as_a_value_or_unbounded() {
        assert_eq!(
            serde_json::to_string(&CountedQuantile::Value(2.5)).unwrap(),
            r#"{"value":2.5}"#
        );
        assert_eq!(
            serde_json::to_string(&CountedQuantile::Unbounded).unwrap(),
            r#""unbounded""#
        );
    }

    #[test]
    fn empty_and_single_samples() {
        let empty = Distribution::new(vec![], 3).unwrap();
        assert_eq!(empty.mean(), None);
        assert_eq!(empty.quantile(0.5).unwrap(), None);
        assert_eq!(empty.missing(), 3);
        let one = Distribution::new(vec![2.0], 1).unwrap();
        assert_eq!(one.mean(), Some(2.0));
        assert_eq!(one.standard_deviation(), None);
        assert_eq!(one.quantile(0.3).unwrap(), Some(2.0));
    }

    #[test]
    fn a_distribution_reads_back_through_its_checks() {
        let d = Distribution::new(vec![3.0, 1.0, 2.0], 4).unwrap();
        let json = serde_json::to_string(&d).unwrap();
        assert_eq!(json, r#"{"attempted":4,"sorted":[1.0,2.0,3.0]}"#);
        assert_eq!(serde_json::from_str::<Distribution>(&json).unwrap(), d);
        // Unsorted values are sorted on the way in; more values than runs are refused.
        let unsorted: Distribution =
            serde_json::from_str(r#"{"attempted":3,"sorted":[3.0,1.0,2.0]}"#).unwrap();
        assert_eq!(unsorted.sorted(), &[1.0, 2.0, 3.0]);
        let error = serde_json::from_str::<Distribution>(r#"{"attempted":1,"sorted":[3.0,1.0]}"#)
            .unwrap_err();
        assert!(error.to_string().contains("more than 1"), "{error}");
    }

    #[test]
    fn bad_inputs_are_refused() {
        assert!(matches!(
            Distribution::new(vec![1.0, f64::NAN], 2),
            Err(AnalysisError::Domain { what: "value in a distribution", value }) if value.is_nan()
        ));
        assert!(matches!(
            Distribution::new(vec![1.0, 2.0], 1),
            Err(AnalysisError::Count {
                count: 2,
                limit: 1,
                ..
            })
        ));
        let d = Distribution::new(vec![1.0], 1).unwrap();
        for p in [-0.1, 1.1, f64::NAN] {
            assert!(matches!(
                d.quantile(p),
                Err(AnalysisError::Domain { what: "quantile probability", value })
                    if value.to_bits() == p.to_bits()
            ));
        }
    }

    /// The paper's "hash sums", printed to check a transcription: each function's 15
    /// coefficients written as `d.ddd… × 10ᵏ`, their mantissas `d.ddd…` added (the denominator's
    /// constant 1 left out): 55.8831928806149014439, 49.3320650330161028904 and
    /// 47.5258331754928967163.
    #[test]
    #[expect(
        clippy::excessive_precision,
        reason = "the published hash sums, which round to the nearest f64"
    )]
    fn coefficients_match_the_papers_hash_sums() {
        let mantissa = |c: &f64| c / 10f64.powf(c.log10().floor());
        let sum = |(top, bottom): &([f64; 8], [f64; 7])| {
            top.iter().map(mantissa).sum::<f64>() + bottom.iter().map(mantissa).sum::<f64>()
        };
        for (function, hash) in [
            (&CENTRAL, 55.883_192_880_614_901_443_9),
            (&INTERMEDIATE, 49.332_065_033_016_102_890_4),
            (&TAIL, 47.525_833_175_492_896_716_3),
        ] {
            let got = sum(function);
            assert!((got - hash).abs() <= 1e-15 * hash, "{got} against {hash}");
        }
    }

    /// Quantiles to 17 digits, in 50-digit arithmetic (mpmath's `√2 erfinv(2p − 1)`, or
    /// `findroot` on `ncdf` for 10⁻¹⁰⁰ and 10⁻³⁰⁰) at the `f64` nearest each `p`; within 2 parts in 10¹⁵,
    /// a few rounding steps.
    #[test]
    #[expect(
        clippy::excessive_precision,
        reason = "17 digits of each 50-digit reference, which round to the nearest f64"
    )]
    fn known_quantiles() {
        for (p, x) in [
            (0.5, 0.0),
            (0.975, 1.959_963_984_540_053_9),
            (0.025, -1.959_963_984_540_054_2),
            (0.841_344_746_068_542_9, 0.999_999_999_999_999_9),
            (1e-10, -6.361_340_902_404_056_2),
            (1e-100, -21.273_453_560_965_324),
            (1e-300, -37.047_096_299_361_199),
            (0.999, 3.090_232_306_167_813_3),
        ] {
            let got = normal_quantile(p);
            assert!(
                (got - x).abs() <= 2e-15 * x.abs().max(1.0),
                "Φ⁻¹({p}) = {got}, not {x}"
            );
        }
        assert_eq!(normal_quantile(0.0), f64::NEG_INFINITY);
        assert_eq!(normal_quantile(1.0), f64::INFINITY);
        assert!(
            normal_quantile(-1e-300).is_nan()
                && normal_quantile(1.5).is_nan()
                && normal_quantile(f64::NAN).is_nan()
        );
    }

    /// Mirrored about 1/2 exactly, for the `p` that `1 − (1 − p)` rounds to; rising on a grid of
    /// 20,001 points from 0 to 1, which crosses the central function's joins at `p` = 0.075 and
    /// 0.925 (not to the last bit: see [`normal_quantile`]); rising across the tail's join at
    /// `r` = 5, near `p` = 1.4·10⁻¹¹; and finite at the smallest positive number.
    #[test]
    fn the_normal_quantile_is_mirrored_and_rises_on_a_grid() {
        for p in [
            1e-100,
            1e-12,
            0.005,
            0.015,
            0.075,
            0.2,
            0.25,
            0.495,
            0.5 - 1e-15,
        ] {
            assert!(normal_quantile(p) < 0.0, "{p}");
            // 1 − (1 − p) is the share the upper call's tail sees, so the two agree exactly.
            assert_eq!(
                normal_quantile(1.0 - p),
                -normal_quantile(1.0 - (1.0 - p)),
                "{p}"
            );
        }
        let mut last = f64::NEG_INFINITY;
        for step in 0..=20_000 {
            let x = normal_quantile(f64::from(step) / 20_000.0);
            assert!(x >= last, "{step}");
            last = x;
        }
        let r5 = (-25.0_f64).exp();
        let (below, above) = (
            normal_quantile(r5 * 0.999_999),
            normal_quantile(r5 * 1.000_001),
        );
        assert!(below < above, "{below} {above}");
        assert!(normal_quantile(f64::MIN_POSITIVE).is_finite());
    }
}
