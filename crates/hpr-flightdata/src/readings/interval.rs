//! The readings' 90% intervals ([ADR-257][adr-257] §1, [ADR-308][adr-308]).
//!
//! A reading's bound is the most its error can be, held on the tuning set; a 90% interval is
//! narrower, and says how far off the reading usually is. Each comes from the reading's own
//! bound: the interval runs from the reading less [`Shares::high`] of its bound to the reading
//! less [`Shares::low`] of it. The main's opening, where the split is earlier than the walk's
//! start, takes it about each of the two places, with the bound about one place
//! ([ADR-374][adr-374], the opening's bound over both places). Burnout, where its bound runs
//! on to where the thrust may have ended, takes its interval by the least, with the bound about that
//! alone, and runs it on to the same end. Its shares are of the bound as given, the wider ones among them. The
//! two shares are the 5% and 95% points of the reading's error as a share of its bound,
//! `(reading − truth)/bound`, measured on the synthetic flights' own calibration set (2,000
//! flights on a seed of their own, each flight's own logger's log) and
//! written here to three significant figures. The point from each end is the `⌊0.05 (n + 1)⌋`-th
//! of the `n` sorted shares, the split-conformal rank (V. Vovk, A. Gammerman and G. Shafer,
//! *Algorithmic Learning in a Random World*, Springer, 2005, ch. 2; J. Lei et al.,
//! "Distribution-free predictive inference for regression", *JASA* 113(523), 1094–1111, 2018).
//! `cargo xtask synthetic` fits them again and fails if they differ from the values here, then
//! holds the intervals to the coverage test of [ADR-257][adr-257], calibrated intervals, on the
//! two test sets.
//!
//! **How far to trust it.** Over flights drawn as the synthetic ones are, a reading's interval
//! holds the truth about 90% of the time and misses about 5% on each side. The 90% is over their
//! days, spread evenly within 15 K of the standard atmosphere, and the misses aren't: most of the
//! height's error is the day's air, so no height missed on a day within 10 K of standard, while over
//! a quarter of the days warmer than that read low enough to leave the truth above the interval, the
//! flattering side for a waiver (#1055). The top speed and the mean descent rate, taken from the
//! same height, miss the same way, the flattering side for a fin's margin and for how gentle the
//! descent was (#1061); for flights at or past the top speed's transonic mark, only its low
//! readings are given. Where the flyer gives the pad's temperature, [`super::known_air()`]
//! corrects those three for the day's air, with intervals of their own fitted band by band of the
//! day's air ([`KNOWN_AIR_APOGEE_HEIGHT_SHARES`] and its kin; the cold band's height and descent
//! rate, and the cold and middle bands' top speed, take their flattering end at [`wilks_rank`]); these intervals stay as they are. The times lean by logger: on the Eggtimer-like logs, which slow to 2 samples a second at
//! apogee, the apogee time's interval misses late about one time in ten (#1056), and liftoff, landing and the flight time
//! lean on others (#1062). The top acceleration's interval is fitted on the AltOS logs alone,
//! whose accelerometer's scale is off by up to 10%: wider than a closer part needs, and too narrow for one further off (#1070). The
//! canopies' rates miss as the height does, by the day's air. The top speed is tested only where
//! it is given, below [`super::TRANSONIC_SPEED_M_S`]. A real flight can lie outside what the sets draw, as a day more
//! than 15 K from standard does; its interval then says less than 90%. No real flight has yet
//! checked one (evidence row G34).
//!
//! **A floor** ([ADR-308][adr-308]) states only a lower end, the reading less its 95% share
//! of its bound ([`FloorShares`]), as its truth may lie any amount above it. A burnout from the
//! top speed's peak fits its share on its own floors. How far past a clip a top acceleration goes
//! is the design's, and no log says: a first fit on tops as flown put the lower end above the
//! reading, and one design whose tops only just passed the clip left 21 of 22 truths below it. So
//! its share is fitted on every top the reader can call clipped and the part may not have clipped:
//! from where a gain `s` high and the part's bias carry a top up to the reader's threshold, a
//! quarter g under the range, to `1/(1 − s)`, past which every part clips. A truth lies below the
//! lower end only on a top under the clip that the gain carried up to it; a top truly past the clip
//! lies above the reading. An apogee floor states none, nor a top whose burn
//! the log ends in: no synthetic set reads one (#1071).
//!
//! [adr-257]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0257-the-2026-10-13-review-calibrated-intervals-and-the-post-flight-comparison.md
//! [adr-308]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0308-m7-2e-in-four-the-intervals-by-reading-then-the-surfaces.md
//! [adr-374]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0374-the-mains-opening-bound-holds-the-split-and-the-walk.md

use serde::{Deserialize, Serialize};

/// A 90% interval on a reading: on the synthetic flights, the truth lay below [`Interval::low`]
/// about 5% of the time and above [`Interval::high`] about 5%.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Interval {
    /// Its lower end, in the reading's unit.
    pub low: f64,
    /// Its upper end, in the reading's unit.
    pub high: f64,
}

impl Interval {
    /// It widened by `by` each way, for an error that may lie either way and
    /// that the synthetic flights it was fitted on don't have: the pad's, on a short stay.
    pub(super) fn widened(self, by: f64) -> Self {
        Self {
            low: self.low - by,
            high: self.high + by,
        }
    }

    /// The interval stretched, where it falls short, to hold `low` and `high`: the ends of a gap in
    /// the log the truth may lie anywhere in, which the synthetic flights' logs don't have.
    pub(crate) fn reaching(self, low: f64, high: f64) -> Self {
        Self {
            low: self.low.min(low),
            high: self.high.max(high),
        }
    }
}

/// A reading's error, `(reading − truth)/bound`, at its 5% and 95% points on the calibration set.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Shares {
    /// The 5% point: an error lower than this is the truth above the interval.
    pub low: f64,
    /// The 95% point: an error higher than this is the truth below the interval.
    pub high: f64,
}

impl Shares {
    /// The part of a reading's `bound` its `stated` interval takes shares of, and how much further
    /// below and above the reading it reaches whole, for what the synthetic flights don't have: the
    /// pad's error, a gap in the log.
    ///
    /// These shares of the part `B` put the interval's ends at `reading − high · B − below` and
    /// `reading − low · B + above`, and the bound is `B + above`, `above` holding all of `below`. So
    /// `B = (bound − (stated.high − reading)) / (1 + low)`. A reading with neither keeps its bound, and
    /// one whose interval reaches all the bound holds it whole, with next to nothing for `B`.
    pub(crate) fn part_of(self, reading: f64, bound: f64, stated: Interval) -> (f64, f64, f64) {
        let part = (bound - (stated.high - reading)) / (1.0 + self.low);
        if part.is_nan() || part >= bound * (1.0 - 1e-9) {
            return (bound, 0.0, 0.0);
        }
        let part = part.max(1e-9 * bound);
        let below = (reading - self.high * part - stated.low).max(0.0);
        let above = (stated.high - reading + self.low * part).max(0.0);
        (part, below, above)
    }

    /// The 90% interval on `reading` with its `bound`: from `reading − high · bound` to
    /// `reading − low · bound`. `None` when either isn't finite, or the bound isn't positive.
    pub fn interval(self, reading: f64, bound: f64) -> Option<Interval> {
        let (low, high) = (reading - self.high * bound, reading - self.low * bound);
        (reading.is_finite() && bound.is_finite() && bound > 0.0 && low.is_finite())
            .then_some(Interval { low, high })
            .filter(|i| i.high.is_finite() && i.low <= i.high)
    }
}

/// A floor's error, `(reading − truth)/bound`, on the calibration set. A floor's truth may lie any
/// amount above it, so only its lower side is stated.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FloorShares {
    /// The 95% point: an error higher than this is the truth below the lower end.
    pub high: f64,
    /// The median: the lower end's standard error is measured to it.
    pub median: f64,
}

impl FloorShares {
    /// The lower end on `reading` with its `bound`, `reading − high · bound`. `None` when either
    /// isn't finite, or the bound isn't positive.
    pub fn lower_end(self, reading: f64, bound: f64) -> Option<f64> {
        let low = reading - self.high * bound;
        (reading.is_finite() && bound.is_finite() && bound > 0.0 && low.is_finite()).then_some(low)
    }

    /// The lower end's standard error with `bound`, the same unit: `(high − median) · bound` over
    /// the standard normal's 95% point, as an interval's width over `2 × 1.645` is.
    pub fn standard_error(self, bound: f64) -> f64 {
        (self.high - self.median) * bound / Z_90
    }
}

/// The standard normal's 95% point: a 90% interval's half-width over its standard error.
pub const Z_90: f64 = 1.644_853_626_951_472_2;

/// The apogee height's shares of its bound (`Apogee::bound_m`), fitted on the calibration set.
pub const APOGEE_HEIGHT_SHARES: Shares = Shares {
    low: -0.626,
    high: 0.618,
};

/// The apogee time's shares of its bound (`Apogee::time_bound_s`), fitted on the calibration set.
pub const APOGEE_TIME_SHARES: Shares = Shares {
    low: -0.39,
    high: 0.218,
};

/// Liftoff's shares of its bound (`Liftoff::bound_s`), fitted on the calibration set.
pub const LIFTOFF_SHARES: Shares = Shares {
    low: 0.203,
    high: 0.481,
};

/// The top speed's shares of its bound (`MaxSpeed::bound_m_s`), fitted on the calibration set.
pub const TOP_SPEED_SHARES: Shares = Shares {
    low: -0.218,
    high: 0.271,
};

/// Landing's shares of its bound (`Landing::bound_s`), fitted on the calibration set.
pub const LANDING_SHARES: Shares = Shares {
    low: -0.302,
    high: 0.178,
};

/// The flight time's shares of its bound (`FlightTime::bound_s`), fitted on the calibration set.
pub const FLIGHT_TIME_SHARES: Shares = Shares {
    low: -0.366,
    high: -0.0614,
};

/// The mean descent rate's shares of its bound (`Landing::mean_descent_rate_bound_m_s`), fitted
/// on the calibration set.
pub const DESCENT_RATE_SHARES: Shares = Shares {
    low: -0.468,
    high: 0.474,
};

/// The top acceleration's shares of its bound (`MaxAcceleration::bound_m_s2`), where it isn't a
/// floor, fitted on the calibration set's AltOS-like logs. Their part's scale is off by up to 10%, the other synthetic
/// part's by up to 3%, and one bound serves both, so these hold what they state on the first and more on the second
/// ([ADR-483, the logs these are fitted on](https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0483-synthetic-loggers-written-like-their-families-files.md)).
pub const TOP_ACCELERATION_SHARES: Shares = Shares {
    low: -0.523,
    high: 0.555,
};

/// Burnout's shares of its bound (`Burnout::bound_s`), where it isn't a floor, fitted on the
/// calibration set.
pub const BURNOUT_SHARES: Shares = Shares {
    low: -0.292,
    high: -0.0226,
};

/// The drogue's rate's shares of its bound (`Descent::bound_m_s`), fitted on the calibration set.
pub const DROGUE_RATE_SHARES: Shares = Shares {
    low: -0.615,
    high: 0.592,
};

/// The main's opening's shares of its bound about one place, fitted on the calibration set. That
/// is `Opening::bound_s` where the split and the walk's start agree; where they differ, the
/// interval is taken about each ([ADR-374][adr-374], the opening's bound over both places).
///
/// [adr-374]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0374-the-mains-opening-bound-holds-the-split-and-the-walk.md
pub const MAIN_OPENING_SHARES: Shares = Shares {
    low: 0.126,
    high: 0.529,
};

/// The main's rate's shares of its bound (`Descent::bound_m_s`), fitted on the calibration set.
pub const MAIN_RATE_SHARES: Shares = Shares {
    low: -0.582,
    high: 0.575,
};

/// How far a day's air lies from standard at the edge between two bands of shares
/// ([`BandShares`]), K: the edges of the synthetic flights' and the soundings' bands. A day given
/// within [`KNOWN_AIR_EDGE_REACH_K`] of an edge takes from both bands (`BandShares::for_offset`).
pub const KNOWN_AIR_BAND_EDGE_K: f64 = 10.0;

/// How near a band's edge the day's air given may lie and still be a day of the neighboring
/// band, K: the pad thermometer's error the shares are fitted with, 2 K, and 0.1 K more for the
/// pad's pressure altitude, which sets the standard's temperature there (15 m of its lapse). A
/// day given as 9 K cold may be one 11 K cold, whose heights read lower than a middle day's.
pub const KNOWN_AIR_EDGE_REACH_K: f64 = 2.1;

/// How far from standard at the pad the days reach that the shares for a given day's air are
/// fitted and tested on, K: the synthetic flights' days, drawn evenly within it. A day farther
/// off takes its band's shares all the same, fitted on no day like it; a colder one warns
/// (`KnownAirIssue::ColdDay`).
pub const KNOWN_AIR_FITTED_DAYS_K: f64 = 15.0;

// `BandShares::for_offset` reaches one band either way: the reach must stay under the middle
// band's width, or a day could lie in a band it doesn't look at.
const _: () = assert!(KNOWN_AIR_EDGE_REACH_K < 2.0 * KNOWN_AIR_BAND_EDGE_K);

/// A corrected reading's shares for each band of the day's air: the real air's lapse
/// leaves a cold day's corrected heights low and a warm afternoon's high
/// (`docs/research/known-air-height-error.md`), so each band is fitted on its own days.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BandShares {
    /// Days more than [`KNOWN_AIR_BAND_EDGE_K`] colder than standard at the pad.
    pub cold: Shares,
    /// Days within [`KNOWN_AIR_BAND_EDGE_K`] of standard.
    pub middle: Shares,
    /// Days more than [`KNOWN_AIR_BAND_EDGE_K`] warmer.
    pub warm: Shares,
}

impl BandShares {
    /// The shares of the band a day `offset_k` off standard at the pad lies in.
    fn of_band(self, offset_k: f64) -> Shares {
        if offset_k < -KNOWN_AIR_BAND_EDGE_K {
            self.cold
        } else if offset_k > KNOWN_AIR_BAND_EDGE_K {
            self.warm
        } else {
            self.middle
        }
    }

    /// The shares for a day given as `offset_k` off standard at the pad: its band's, and within
    /// [`KNOWN_AIR_EDGE_REACH_K`] of a band's edge the lower of the two bands' low shares with
    /// the higher of their high ones. The thermometer can't tell which side of the edge the day
    /// lies on, so the interval there holds what either band's would: the day's own band's, for
    /// a thermometer within 2 K and a pad's pressure altitude within 15 m
    /// ([#1786](https://github.com/nrdptel/fusionspace-eridanus/issues/1786)).
    pub fn for_offset(self, offset_k: f64) -> Shares {
        let own = self.of_band(offset_k);
        [
            offset_k - KNOWN_AIR_EDGE_REACH_K,
            offset_k + KNOWN_AIR_EDGE_REACH_K,
        ]
        .into_iter()
        .map(|reached| self.of_band(reached))
        .fold(own, |held, other| Shares {
            low: held.low.min(other.low),
            high: held.high.max(other.high),
        })
    }
}

/// The apogee height's shares when the day's air is given ([`super::known_air()`]): fitted on the
/// calibration set's corrected heights, band by band of the day's air, with the flyer's
/// thermometer and the real air's lapse drawn ([ADR-409][adr-409]), as shares of the reading's
/// own bound scaled as the height is. The cold band's low share, past which the truth lies above
/// the interval, is the [`wilks_rank`]-th lowest of its band's shares, the 8th of 283, where the
/// other ends are the [`tail_rank`]-th, there the 14th ([ADR-416][adr-416]): on the 14th the
/// truth lay above the interval on 17 of sets A's and B's 292 cold days when the rank was chosen,
/// and on the 8th it lies above on 12.
///
/// [adr-409]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0409-the-intervals-on-a-given-days-air.md
/// [adr-416]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0416-the-cold-bands-flattering-end-at-wilkss-95-95-rank.md
pub const KNOWN_AIR_APOGEE_HEIGHT_SHARES: BandShares = BandShares {
    cold: Shares {
        low: -0.942,
        high: 0.0885,
    },
    middle: Shares {
        low: -0.373,
        high: 0.232,
    },
    warm: Shares {
        low: -0.0972,
        high: 0.33,
    },
};

/// The top speed's shares when the day's air is given, fitted as
/// [`KNOWN_AIR_APOGEE_HEIGHT_SHARES`] are, with the real air's error on a speed drawn at the
/// height the top speed is flown at, not at the apogee's
/// (`docs/research/known-air-speed-error.md`). The cold and middle bands' low shares, the flattering end, are
/// the [`wilks_rank`]-th lowest of their band's shares: the 1st of 81 and the 13th of 393. The other ends are the
/// [`tail_rank`]-th, there the 4th and the 19th ([ADR-416][adr-416]'s amendments). On the 4th and the 19th the truth lay above
/// the interval on 5 of sets A's and B's 85 readings and on 19 of their 365, more than 1 in 20.
///
/// [adr-416]: https://github.com/nrdptel/fusionspace-eridanus/blob/main/docs/decisions/0416-the-cold-bands-flattering-end-at-wilkss-95-95-rank.md
pub const KNOWN_AIR_TOP_SPEED_SHARES: BandShares = BandShares {
    cold: Shares {
        low: -0.355,
        high: 0.191,
    },
    middle: Shares {
        low: -0.0625,
        high: 0.166,
    },
    warm: Shares {
        low: -0.0513,
        high: 0.194,
    },
};

/// The mean descent rate's shares when the day's air is given, fitted as
/// [`KNOWN_AIR_APOGEE_HEIGHT_SHARES`] are, the cold band's low share at the [`wilks_rank`] too.
pub const KNOWN_AIR_DESCENT_RATE_SHARES: BandShares = BandShares {
    cold: Shares {
        low: -0.736,
        high: 0.0765,
    },
    middle: Shares {
        low: -0.303,
        high: 0.181,
    },
    warm: Shares {
        low: -0.0746,
        high: 0.263,
    },
};

/// A burnout floor's shares of its bound (`Burnout::bound_s`), fitted on the calibration set.
pub const BURNOUT_FLOOR_SHARES: FloorShares = FloorShares {
    high: -0.0411,
    median: -0.196,
};

/// A top acceleration floor's shares of its bound (`MaxAcceleration::bound_m_s2`), fitted on the
/// calibration set's flights with their accelerometers clipping at 8 g and their tops scaled to
/// anywhere the reader can call them clipped and the part may not have clipped: how far past a
/// clip a top goes depends on the design, and no log says.
pub const TOP_ACCELERATION_FLOOR_SHARES: FloorShares = FloorShares {
    high: 0.25,
    median: -0.129,
};

/// The rank from each end of `n` sorted shares that is the 5% or 95% point, `⌊0.05 (n + 1)⌋`,
/// counted from 1; at least 1.
pub fn tail_rank(n: usize) -> usize {
    ((n + 1) / 20).max(1)
}

/// The 5% and 95% points of `shares`, each the [`tail_rank`]-th from its end. `None` when there
/// are fewer than 20 shares or any isn't finite.
pub fn fit(shares: &[f64]) -> Option<Shares> {
    if shares.len() < 20 || shares.iter().any(|s| !s.is_finite()) {
        return None;
    }
    let mut sorted = shares.to_vec();
    sorted.sort_by(f64::total_cmp);
    let k = tail_rank(sorted.len());
    Some(Shares {
        low: sorted[k - 1],
        high: sorted[sorted.len() - k],
    })
}

/// The rank from an end of `n` sorted shares that holds the 5% point with 95% confidence,
/// counted from 1: Wilks's order for a one-sided 95/95 tolerance bound, the largest `m` with
/// `P(Binomial(n, 0.05) ≥ m) ≥ 0.95` (S. S. Wilks, "Determination of sample sizes for setting
/// tolerance limits", *Annals of Mathematical Statistics* 12(1), 91–96, 1941). The `m`-th share
/// from an end lies at or past the true 5% point exactly when at least `m` of the `n` shares do,
/// so with 95% confidence over the flights the shares were fitted on, no more than 5% of such
/// flights lie past it. The [`tail_rank`]-th holds 5% only on average over those draws: on 283
/// flights it is the 14th and this is the 8th. `None` below 59 shares, where no rank holds it.
/// `hpr mc`'s 95/95 bound takes the same order. It sums about `n / 20` terms, so its time
/// grows with `n`: give it a count of shares held, not an arbitrary number.
pub fn wilks_rank(n: usize) -> Option<usize> {
    // ln of P(X = j) for X ~ Binomial(n, 0.05), from j = 0 by the ratio of neighboring terms;
    // the rank is how many leading terms sum to no more than 0.05, P(X ≤ m − 1) ≤ 0.05.
    let (ln_p, ln_q) = (0.05_f64.ln(), 0.95_f64.ln());
    // Cast: counts far below 2⁵³.
    let mut ln_term = n as f64 * ln_q;
    let (mut below, mut rank) = (0.0_f64, 0_usize);
    while rank <= n {
        below += ln_term.exp();
        if below > 0.05 {
            break;
        }
        ln_term += ((n - rank) as f64).ln() - ((rank + 1) as f64).ln() + ln_p - ln_q;
        rank += 1;
    }
    (rank > 0).then_some(rank)
}

/// The shares for a reading whose low share is its flattering end, the one past which the truth
/// lies above the interval: the low share the [`wilks_rank`]-th from the bottom, the high share
/// the [`tail_rank`]-th from the top as [`fit`] takes it. `None` when there are fewer than 59
/// shares or any isn't finite.
pub fn fit_low_95_95(shares: &[f64]) -> Option<Shares> {
    if shares.iter().any(|s| !s.is_finite()) {
        return None;
    }
    let held = wilks_rank(shares.len())?;
    let mut sorted = shares.to_vec();
    sorted.sort_by(f64::total_cmp);
    Some(Shares {
        low: sorted[held - 1],
        high: sorted[sorted.len() - tail_rank(sorted.len())],
    })
}

/// A floor's 95% point, the [`tail_rank`]-th from the top, and its median. `None` when there are
/// fewer than 20 shares or any isn't finite.
pub fn fit_floor(shares: &[f64]) -> Option<FloorShares> {
    if shares.len() < 20 || shares.iter().any(|s| !s.is_finite()) {
        return None;
    }
    let mut sorted = shares.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    Some(FloorShares {
        high: sorted[n - tail_rank(n)],
        median: 0.5 * (sorted[(n - 1) / 2] + sorted[n / 2]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three bands whose ends differ, each neighbor wider on one side.
    const BANDS: BandShares = BandShares {
        cold: Shares {
            low: -0.9,
            high: 0.1,
        },
        middle: Shares {
            low: -0.4,
            high: 0.2,
        },
        warm: Shares {
            low: -0.1,
            high: 0.3,
        },
    };

    /// A bound's part that an interval takes shares of comes back out of the two, with what the
    /// interval holds whole beside them: the pad's error both ways, and a gap's height above.
    #[test]
    fn an_intervals_part_of_the_bound_comes_back_out_of_it() {
        for shares in [APOGEE_HEIGHT_SHARES, LIFTOFF_SHARES, DESCENT_RATE_SHARES] {
            for (part, pad, gap) in [(30.0, 0.0, 0.0), (30.0, 9.0, 0.0), (0.8, 0.2, 25.0)] {
                let stated = shares.interval(400.0, part).unwrap().widened(pad);
                let stated = Interval {
                    high: stated.high + gap,
                    ..stated
                };
                let (got, below, above) = shares.part_of(400.0, part + pad + gap, stated);
                assert!((got - part).abs() < 1e-9, "{part} {pad} {gap}: {got}");
                assert!((below - pad).abs() < 1e-9 && (above - pad - gap).abs() < 1e-9);
            }
            // A top past the end of its coast by 12 m reaches that much further each way.
            let stated = shares.interval(400.0, 30.0).unwrap().widened(12.0);
            let (got, below, above) = shares.part_of(400.0, 42.0, stated);
            assert!((got - 30.0).abs() < 1e-9 && (below - 12.0).abs() < 1e-9);
            assert!((above - 12.0).abs() < 1e-9, "{above}");
            let plain = shares.interval(400.0, 30.0).unwrap();
            assert_eq!(shares.part_of(400.0, 30.0, plain), (30.0, 0.0, 0.0));
            // One that reaches as far as the bound, and past the reading's own shares below.
            let whole = plain.reaching(400.0, 700.0);
            let (part, below, above) = shares.part_of(400.0, 300.0, whole);
            assert!(
                part < 1e-6 && (above - 300.0).abs() < 1e-6,
                "{part} {above}"
            );
            assert!((400.0 - below - whole.low).abs() < 1e-6, "{below}");
        }
    }

    /// Away from a band's edge a day takes its band's shares; within the thermometer's reach of
    /// one it takes the lower of the two bands' low shares and the higher of their high ones.
    /// The reach is 2.1 K: a day given as 12 K cold may be one 10 K cold, a middle day, and one
    /// given as 8 K cold may be one colder than 10 K.
    #[test]
    fn a_day_near_a_bands_edge_takes_the_wider_of_the_two_bands_ends() {
        let over_cold_edge = Shares {
            low: -0.9,
            high: 0.2,
        };
        let over_warm_edge = Shares {
            low: -0.4,
            high: 0.3,
        };
        for (offset_k, expected) in [
            (-15.0, BANDS.cold),
            (-12.2, BANDS.cold),
            (-12.0, over_cold_edge),
            (-10.5, over_cold_edge),
            (-10.0, over_cold_edge),
            (-9.0, over_cold_edge),
            (-8.0, over_cold_edge),
            (-7.8, BANDS.middle),
            (0.0, BANDS.middle),
            (7.8, BANDS.middle),
            (8.0, over_warm_edge),
            (10.0, over_warm_edge),
            (11.0, over_warm_edge),
            (12.0, over_warm_edge),
            (12.2, BANDS.warm),
            (15.0, BANDS.warm),
        ] {
            assert_eq!(BANDS.for_offset(offset_k), expected, "{offset_k}");
        }
        // No offset read: the middle band's, as before.
        assert_eq!(BANDS.for_offset(f64::NAN), BANDS.middle);
    }

    /// Which way the edge rule errs: whatever the error of the offset given within the reach, the
    /// shares a day is given hold its own band's, so its interval is never the narrower one. A
    /// rule that took the given offset's band alone gives a day 10.5 K cold, read as 9.5 K
    /// cold, the middle band's low share: the truth then lies above its interval too often.
    #[test]
    fn the_shares_given_hold_the_days_own_bands_whatever_the_thermometer_reads() {
        let mut checked = 0;
        for day in -150..=150 {
            let day_k = f64::from(day) / 10.0;
            let own = BANDS.of_band(day_k);
            // The thermometer's 2 K in tenths, and just inside the reach either way.
            let errors = (-20..=20).map(|tenths| f64::from(tenths) / 10.0);
            for error_k in errors.chain([-2.09, 2.09]) {
                assert!(error_k.abs() < KNOWN_AIR_EDGE_REACH_K);
                let given = BANDS.for_offset(day_k + error_k);
                assert!(
                    given.low <= own.low && given.high >= own.high,
                    "{day_k} {error_k}"
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 301 * 43);
        // The case the old rule failed.
        assert_eq!(BANDS.of_band(-9.5), BANDS.middle);
        assert_eq!(BANDS.for_offset(-9.5).low, BANDS.cold.low);
    }

    /// Wilks's order at the sizes `hpr mc`'s own test pins (58 none, 59 the first, 100 the
    /// second, 1,000 the 39th) and at the day's-air bands' sizes, each from exact integer sums of
    /// `C(n, j) 19^(n − j)` against `20^n / 20`; and where the order steps, 92 to 93 and 123 to
    /// 124.
    #[test]
    fn the_wilks_rank_is_the_95_95_order() {
        for (n, rank) in [
            (0, None),
            (58, None),
            (59, Some(1)),
            (81, Some(1)),
            (92, Some(1)),
            (93, Some(2)),
            (96, Some(2)),
            (100, Some(2)),
            (123, Some(2)),
            (124, Some(3)),
            (260, Some(8)),
            (283, Some(8)),
            (384, Some(12)),
            (393, Some(13)),
            (1000, Some(39)),
            (1095, Some(43)),
            (2000, Some(84)),
        ] {
            assert_eq!(wilks_rank(n), rank, "{n}");
        }
    }

    /// Which way the 95/95 share errs: it is never nearer the middle than the split-conformal
    /// one, so the interval it gives is never the narrower on the flattering side; the high
    /// share is [`fit`]'s own.
    #[test]
    fn the_95_95_low_share_lies_at_or_below_the_conformal_one() {
        for n in 59..=3000 {
            let held = wilks_rank(n).unwrap();
            assert!((1..=tail_rank(n)).contains(&held), "{n}");
        }
        // Ranks of their own: 283 shares, the 8th lowest against the 14th, the 14th highest.
        let shares: Vec<f64> = (1..=283).rev().map(f64::from).collect();
        let held = fit_low_95_95(&shares).unwrap();
        let conformal = fit(&shares).unwrap();
        assert_eq!((held.low, held.high), (8.0, 270.0));
        assert_eq!((conformal.low, conformal.high), (14.0, 270.0));
        // Too few to hold the point, or a share that isn't a number: none.
        assert_eq!(fit_low_95_95(&shares[..58]), None);
        assert!(fit_low_95_95(&shares[..59]).is_some());
        let mut broken = shares.clone();
        broken[7] = f64::NAN;
        assert_eq!(fit_low_95_95(&broken), None);
    }

    #[test]
    fn the_interval_runs_from_the_high_share_to_the_low_one() {
        let shares = Shares {
            low: -0.2,
            high: 0.5,
        };
        // An error of +0.5 bound means the truth sits 0.5 bound below the reading: the low end.
        let i = shares.interval(100.0, 10.0).unwrap();
        assert_eq!((i.low, i.high), (95.0, 102.0));
        assert!(shares.interval(100.0, 0.0).is_none());
        assert!(shares.interval(100.0, -1.0).is_none());
        assert!(shares.interval(f64::NAN, 1.0).is_none());
        assert!(shares.interval(100.0, f64::INFINITY).is_none());
        // Shares that cross give no interval.
        let crossed = Shares {
            low: 0.5,
            high: -0.2,
        };
        assert!(crossed.interval(100.0, 10.0).is_none());
    }

    #[test]
    fn a_floors_lower_end_and_standard_error_come_from_its_shares() {
        let shares = FloorShares {
            high: -0.05,
            median: -0.2,
        };
        // An error of −0.05 bound leaves the truth above the reading: the lower end lies above it.
        assert_eq!(shares.lower_end(100.0, 10.0), Some(100.5));
        let se = shares.standard_error(10.0);
        assert!((se - 1.5 / Z_90).abs() < 1e-12, "{se}");
        assert!(shares.lower_end(100.0, 0.0).is_none());
        assert!(shares.lower_end(100.0, -1.0).is_none());
        assert!(shares.lower_end(f64::NAN, 1.0).is_none());
        assert!(shares.lower_end(100.0, f64::INFINITY).is_none());
    }

    #[test]
    fn the_floor_fit_takes_the_top_rank_and_the_median() {
        let shares: Vec<f64> = (0..2000).map(|k| ((k * 7919) % 2000) as f64).collect();
        let fitted = fit_floor(&shares).unwrap();
        assert_eq!((fitted.high, fitted.median), (1900.0, 999.5));
        assert!(fit_floor(&shares[..19]).is_none());
        let mut bad = shares.clone();
        bad[7] = f64::NAN;
        assert!(fit_floor(&bad).is_none());
    }

    #[test]
    fn the_fit_takes_the_conformal_rank_from_each_end() {
        // 0, 1, …, 1999 shuffled: n = 2000, ⌊0.05 · 2001⌋ = 100, so the 100th from each end.
        let shares: Vec<f64> = (0..2000).map(|k| ((k * 7919) % 2000) as f64).collect();
        assert_eq!(tail_rank(2000), 100);
        let fitted = fit(&shares).unwrap();
        assert_eq!((fitted.low, fitted.high), (99.0, 1900.0));
        assert_eq!(tail_rank(19), 1);
        assert_eq!(tail_rank(39), 2);
        assert!(fit(&shares[..19]).is_none());
        let mut bad = shares.clone();
        bad[7] = f64::NAN;
        assert!(fit(&bad).is_none());
    }
}
